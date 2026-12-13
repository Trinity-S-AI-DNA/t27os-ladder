#!/usr/bin/env python3
"""
b1_matvec_reference.py — Python golden model for b1_matvec_256x64.

Computes matrix-vector product: y = W * x
  W: 256 x 64 binary weights (packed 8 per byte, bit i -> weight i, 0 -> -1, 1 -> +1)
  x: 64 int8 activations (two's complement)
  y: 256 int16 accumulators

Weight matrix layout: 256 rows x 64 columns = 16384 weights.
Packed as 2048 weight bytes (8 bits per byte), row-major:
  weight byte index = (row * 64 + col) // 8
  bit position      = (row * 64 + col) % 8

Activation layout: 64 bytes, one int8 per column.

Usage:
    python3 b1_matvec_reference.py --selftest
"""

import sys


def wbit(w: int, i: int) -> int:
    """Convert packed binary weight bit to signed value: 0 -> -1, 1 -> +1."""
    return 1 if (w >> i) & 1 else -1


def abyte(a: int) -> int:
    """Convert unsigned byte to signed int8 (two's complement)."""
    return a - 256 if a >= 128 else a


def sext16(v: int) -> int:
    """Sign-extend 16-bit value to Python int."""
    v &= 0xFFFF
    return v - 65536 if v >= 32768 else v


def b1_matvec_256x64(weights: bytes, activations: bytes) -> list:
    """
    Compute the bit-exact B1 matrix-vector product.

    Args:
        weights: 2048 bytes, 8 packed binary weights per byte, row-major.
        activations: 64 bytes, one int8 per column.

    Returns:
        List of 256 int16 accumulator values (sign-extended).
    """
    assert len(weights) == 2048, f"Expected 2048 weight bytes, got {len(weights)}"
    assert len(activations) == 64, f"Expected 64 activation bytes, got {len(activations)}"

    results = []
    for row in range(256):
        acc = 0
        for col in range(64):
            weight_index = row * 64 + col
            w_byte = weights[weight_index // 8]
            w_bit = (w_byte >> (weight_index % 8)) & 1
            w_val = wbit(w_byte, weight_index % 8)
            a_val = abyte(activations[col])
            acc += w_val * a_val
        results.append(sext16(acc))

    return results


def main() -> None:
    if len(sys.argv) == 2 and sys.argv[1] == "--selftest":
        run_selftest()
        return

    if len(sys.argv) == 3:
        weights_hex = sys.argv[1]
        activations_hex = sys.argv[2]
    else:
        print(
            "Usage: python3 b1_matvec_reference.py <weight_hex> <activation_hex>",
            file=sys.stderr,
        )
        print("       python3 b1_matvec_reference.py --selftest", file=sys.stderr)
        sys.exit(1)

    weights = bytes.fromhex(weights_hex)
    activations = bytes.fromhex(activations_hex)

    results = b1_matvec_256x64(weights, activations)
    # Print as space-separated hex values (4 digits each, int16)
    print(" ".join(f"{r:04x}" for r in results))


def run_selftest() -> None:
    """Self-test with 8 directed vectors covering edge cases."""
    passed = 0
    failed = 0

    # Helper to build a weight matrix where all weights in row r are wval
    def all_weights(wval_byte: int) -> bytes:
        # wval_byte: 0x00 -> all -1, 0xFF -> all +1, 0xAA -> alternating
        return bytes([wval_byte] * 2048)

    # Helper to build activation vector
    def all_activations(aval: int) -> bytes:
        return bytes([aval] * 64)

    # Test 1: All weights +1 (0xFF), all activations +1 -> each row sum = 64
    results = b1_matvec_256x64(all_weights(0xFF), all_activations(0x01))
    expected = 64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 1 (all_pos): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 2: All weights -1 (0x00), all activations +1 -> each row sum = -64
    results = b1_matvec_256x64(all_weights(0x00), all_activations(0x01))
    expected = -64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 2 (all_neg_weights): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 3: All weights +1, all activations -1 (0xFF as int8 = -1) -> each row sum = -64
    results = b1_matvec_256x64(all_weights(0xFF), all_activations(0xFF))
    expected = -64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 3 (neg_acts): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 4: Alternating weights (0xAA), all activations +1 -> each row sum = 0
    results = b1_matvec_256x64(all_weights(0xAA), all_activations(0x01))
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 4 (mixed_weights): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 5: Zero activations -> all row sums = 0 regardless of weights
    results = b1_matvec_256x64(all_weights(0xFF), bytes([0] * 64))
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 5 (zero_acts): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 6: Single activation at column 0 = 127, rest 0, all weights +1 -> row sums = 127
    acts = bytes([127] + [0] * 63)
    results = b1_matvec_256x64(all_weights(0xFF), acts)
    expected = 127
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 6 (single_pos): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 7: Single activation at column 0 = -128 (0x80), rest 0, all weights +1 -> row sums = -128
    acts = bytes([0x80] + [0] * 63)
    results = b1_matvec_256x64(all_weights(0xFF), acts)
    expected = -128
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 7 (single_neg): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 8: 64 * 127 = 8128 (fits int16)
    results = b1_matvec_256x64(all_weights(0xFF), all_activations(127))
    expected = 8128
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 8 (max_pos): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 9: 64 * -128 = -8192 (fits int16 min range)
    results = b1_matvec_256x64(all_weights(0xFF), all_activations(0x80))
    expected = -8192
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 9 (max_neg): row sums = {expected}")
    passed += ok
    failed += not ok

    print(f"\nB1 matvec golden model self-test: {passed} passed, {failed} failed")
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
