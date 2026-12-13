#!/usr/bin/env python3
"""
b1_linear_reference.py — Python golden model for B1 linear layer.

Computes: y = activation(W * x + b)

  W: 32 x 64 binary weights {-1, +1} (packed 8 per byte, bit i -> weight i, 0 -> -1, 1 -> +1)
  x: 64 int8 activations (two's complement)
  b: 32 int16 biases
  y: 32 int16 outputs after activation

Weight matrix layout: 32 rows x 64 columns = 2048 weights.
Packed as 256 weight bytes (8 bits per byte), row-major:
  weight byte index = (row * 64 + col) // 8
  bit position      = (row * 64 + col) % 8

Activation layout: 64 bytes, one int8 per column.
Bias layout: 64 bytes (32 int16 values, little-endian).

Activation options:
  - 'none'   : raw int16 accumulator (Wx + b)
  - 'relu'   : max(0, Wx + b)
  - 'clamp8' : clamp to int8 range [-128, 127]

Usage:
    python3 b1_linear_reference.py --selftest
    python3 b1_linear_reference.py <weight_hex> <activation_hex> <bias_hex> <activation_mode>
"""

import json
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


def clamp8(v: int) -> int:
    """Clamp int16 value to int8 range."""
    return max(-128, min(127, v))


def relu16(v: int) -> int:
    """ReLU activation on int16 value."""
    return max(0, v)


def b1_linear_32x64(weights: bytes, activations: bytes, biases: bytes,
                    activation: str = "none") -> list:
    """
    Compute B1 linear layer: y = activation(W * x + b).

    Args:
        weights: 256 bytes, 8 packed binary weights per byte, row-major.
        activations: 64 bytes, one int8 per column.
        biases: 64 bytes, 32 little-endian int16 values.
        activation: 'none', 'relu', or 'clamp8'.

    Returns:
        List of 32 int16 output values (sign-extended).
    """
    assert len(weights) == 256, f"Expected 256 weight bytes, got {len(weights)}"
    assert len(activations) == 64, f"Expected 64 activation bytes, got {len(activations)}"
    assert len(biases) == 64, f"Expected 64 bias bytes (32 int16), got {len(biases)}"
    assert activation in ("none", "relu", "clamp8"), f"Unknown activation: {activation}"

    # Decode biases: 32 little-endian int16 values
    bias_values = []
    for i in range(32):
        lo = biases[i * 2]
        hi = biases[i * 2 + 1]
        bias_values.append(sext16((hi << 8) | lo))

    results = []
    for row in range(32):
        acc = bias_values[row]  # Start with bias
        for col in range(64):
            weight_index = row * 64 + col
            w_byte = weights[weight_index // 8]
            w_bit = (w_byte >> (weight_index % 8)) & 1
            w_val = wbit(w_byte, weight_index % 8)
            a_val = abyte(activations[col])
            acc += w_val * a_val

        # Apply activation
        if activation == "relu":
            acc = relu16(acc)
        elif activation == "clamp8":
            acc = clamp8(acc)

        results.append(sext16(acc))

    return results


def main() -> None:
    if len(sys.argv) == 2 and sys.argv[1] == "--selftest":
        run_selftest()
        return

    if len(sys.argv) == 5:
        weights_hex = sys.argv[1]
        activations_hex = sys.argv[2]
        biases_hex = sys.argv[3]
        activation_mode = sys.argv[4]
    else:
        print(
            "Usage: python3 b1_linear_reference.py "
            "<weight_hex> <activation_hex> <bias_hex> <activation_mode>",
            file=sys.stderr,
        )
        print(
            "       python3 b1_linear_reference.py --selftest",
            file=sys.stderr,
        )
        sys.exit(1)

    weights = bytes.fromhex(weights_hex)
    activations = bytes.fromhex(activations_hex)
    biases = bytes.fromhex(biases_hex)

    results = b1_linear_32x64(weights, activations, biases, activation_mode)
    print(" ".join(f"{r:04x}" for r in results))


def run_selftest() -> None:
    """Self-test with 12 directed vectors covering edge cases."""
    passed = 0
    failed = 0

    def all_weights(wval_byte: int) -> bytes:
        return bytes([wval_byte] * 256)

    def all_activations(aval: int) -> bytes:
        return bytes([aval] * 64)

    def all_biases(bval: int) -> bytes:
        # 32 little-endian int16 values, all equal to bval
        lo = bval & 0xFF
        hi = (bval >> 8) & 0xFF
        return bytes([lo, hi] * 32)

    # Test 1: All weights +1 (0xFF), all activations +1, bias 0, none → 64
    results = b1_linear_32x64(all_weights(0xFF), all_activations(0x01),
                              all_biases(0), "none")
    expected = 64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 1 (all_pos_none): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 2: All weights -1 (0x00), all activations +1, bias 0, none → -64
    results = b1_linear_32x64(all_weights(0x00), all_activations(0x01),
                              all_biases(0), "none")
    expected = -64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 2 (all_neg_w_none): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 3: All weights +1, all activations -1, bias 0, none → -64
    results = b1_linear_32x64(all_weights(0xFF), all_activations(0xFF),
                              all_biases(0), "none")
    expected = -64
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 3 (neg_acts_none): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 4: Alternating weights (0xAA), all activations +1, bias 0, none → 0
    results = b1_linear_32x64(all_weights(0xAA), all_activations(0x01),
                              all_biases(0), "none")
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 4 (mixed_w_none): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 5: Zero activations → row sums = bias (0)
    results = b1_linear_32x64(all_weights(0xFF), bytes([0] * 64),
                              all_biases(0), "none")
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 5 (zero_acts): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 6: Bias only (all weights 0, activations 0, bias 10) → 10
    results = b1_linear_32x64(bytes([0] * 256), bytes([0] * 64),
                              all_biases(10), "none")
    expected = 10
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 6 (bias_only): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 7: Single activation col 0 = 127, all weights +1, bias 0 → 127
    acts = bytes([127] + [0] * 63)
    results = b1_linear_32x64(all_weights(0xFF), acts, all_biases(0), "none")
    expected = 127
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 7 (single_pos): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 8: Single activation col 0 = -128, all weights +1, bias 0 → -128
    acts = bytes([0x80] + [0] * 63)
    results = b1_linear_32x64(all_weights(0xFF), acts, all_biases(0), "none")
    expected = -128
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 8 (single_neg): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 9: Max positive: all weights +1, all acts 127, bias 0 → 8128
    results = b1_linear_32x64(all_weights(0xFF), all_activations(127),
                              all_biases(0), "none")
    expected = 64 * 127  # 8128
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 9 (max_pos): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 10: Max negative: all weights +1, all acts -128, bias 0 → -8192
    results = b1_linear_32x64(all_weights(0xFF), all_activations(0x80),
                              all_biases(0), "none")
    expected = 64 * -128  # -8192
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 10 (max_neg): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 11: ReLU activation: mixed positive/negative → clamp negatives to 0
    weights = all_weights(0xFF)  # all weights +1
    # alternating 5 (0x05) and -5 (0xFB as int8)
    act_bytes = []
    for k in range(64):
        val = 5 if k % 2 == 0 else -5
        act_bytes.append(val & 0xFF)
    acts = bytes(act_bytes)
    results = b1_linear_32x64(weights, acts, all_biases(0), "relu")
    # Each row: 32*5 + 32*(-5) = 0, ReLU(0) = 0
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 11 (relu_zero_sum): row sums = {expected}")
    passed += ok
    failed += not ok

    # Test 12: Clamp8: all weights +1, all acts 127, bias 0 → clamp(8128) = 127
    results = b1_linear_32x64(all_weights(0xFF), all_activations(127),
                              all_biases(0), "clamp8")
    expected = 127
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 12 (clamp8_sat): row sums = {expected}")
    passed += ok
    failed += not ok

    print(f"\nB1 linear golden model self-test: {passed} passed, {failed} failed")
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
