#!/usr/bin/env python3
"""
b1_reference.py — Python golden model for b1_dot_product_256.

Computes the dot product of 256 binary weights with 256 int8 activations.

Weight encoding: packed 8 per byte, LSB first.
  bit i of weight byte w → weight w[i], where 0 → -1 and 1 → +1.

Activation encoding: one int8 (two's complement) byte per activation,
256 activation bytes total.

Accumulator: int16. Range check: 256 * 127 = 32512 (fits in int16,
max positive 32767); 256 * -128 = -32768 (fits exactly in int16 min).
No saturation in the golden model — the RTL should match this exactly,
including wraparound semantics if the accumulator overflows.

Usage:
    python3 b1_reference.py <weight_bytes_hex> <activation_bytes_hex>
    # or read from stdin: weight_hex activation_hex
"""

import sys


def wbit(w: int, i: int) -> int:
    """Convert packed binary weight bit to signed value: 0 → -1, 1 → +1."""
    return 1 if (w >> i) & 1 else -1


def abyte(a: int) -> int:
    """Convert unsigned byte to signed int8 (two's complement)."""
    return a - 256 if a >= 128 else a


def sext16(v: int) -> int:
    """Sign-extend 16-bit value to Python int."""
    v &= 0xFFFF
    return v - 65536 if v >= 32768 else v


def b1_dot_product_256(weights: bytes, activations: bytes) -> int:
    """
    Compute the bit-exact B1 dot product.

    Args:
        weights: 32 bytes, 8 packed binary weights per byte.
        activations: 256 bytes, one int8 per activation.

    Returns:
        int16 accumulator (sign-extended).
    """
    assert len(weights) == 32, f"Expected 32 weight bytes, got {len(weights)}"
    assert len(activations) == 256, f"Expected 256 activation bytes, got {len(activations)}"

    acc = 0
    for j in range(256):
        w_byte = weights[j // 8]
        w_bit = (w_byte >> (j % 8)) & 1
        w_val = wbit(w_byte, j % 8)
        a_val = abyte(activations[j])
        acc += w_val * a_val

    return sext16(acc)


def main():
    if len(sys.argv) == 2 and sys.argv[1] == "--selftest":
        # Self-test: 4 directed vectors from b1/tests/test_b1_dot_product.v
        all_ones = b"\xff" * 32          # all weights +1
        all_zeros = b"\x00" * 32         # all weights -1
        alternating = b"\xaa" * 32       # alternating weights
        all_pos = b"\x01" * 256          # all activations +1
        all_neg = b"\xff" * 256          # all activations -1 (int8)

        cases = [
            (all_ones, all_pos, 256, "all weights +1, all acts +1"),
            (all_zeros, all_pos, -256, "all weights -1, all acts +1"),
            (alternating, all_pos, 0, "alternating weights, all acts +1"),
            (all_ones, all_neg, -256, "all weights +1, all acts -1"),
        ]

        passed = 0
        failed = 0
        for weights, activations, expected, label in cases:
            result = b1_dot_product_256(weights, activations)
            if result == expected:
                print(f"PASS  {label}: {result} (expected {expected})")
                passed += 1
            else:
                print(f"FAIL  {label}: {result} (expected {expected})")
                failed += 1

        print(f"\nB1 golden model self-test: {passed} passed, {failed} failed")
        if failed:
            sys.exit(1)
        return

    if len(sys.argv) == 3:
        weights_hex = sys.argv[1]
        activations_hex = sys.argv[2]
    else:
        line = sys.stdin.readline().strip()
        if not line:
            print("Usage: python3 b1_reference.py <weight_hex> <activation_hex>", file=sys.stderr)
            sys.exit(1)
        parts = line.split()
        weights_hex, activations_hex = parts[0], parts[1]

    weights = bytes.fromhex(weights_hex)
    activations = bytes.fromhex(activations_hex)

    result = b1_dot_product_256(weights, activations)
    print(f"{result:04x}")  # 4 hex digits, int16


if __name__ == "__main__":
    main()
