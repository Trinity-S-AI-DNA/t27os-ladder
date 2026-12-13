#!/usr/bin/env python3
"""
b1_classifier_reference.py — Python golden model for B1 tiny classifier.

Architecture: 64 -> 32 -> 8
  Layer 1: 64 int8 features x 32x64 B1 weights + int16 bias + ReLU -> 32 int16
  Layer 2: 32 int16 features x 8x32 B1 weights + int16 bias -> 8 int16 class scores

Weight encoding: packed 8 per byte, bit i -> weight i, 0 -> -1, 1 -> +1.
Layer 1 weights: 32 rows x 64 cols = 2048 weights = 256 bytes, row-major.
Layer 2 weights: 8 rows x 32 cols = 256 weights = 32 bytes, row-major.

Usage:
    python3 b1_classifier_reference.py --selftest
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


def relu16(v: int) -> int:
    """ReLU activation on int16 value."""
    return max(0, v)


def decode_biases(biases: bytes, count: int) -> list:
    """Decode count little-endian int16 values from 2*count bytes."""
    values = []
    for i in range(count):
        lo = biases[i * 2]
        hi = biases[i * 2 + 1]
        values.append(sext16((hi << 8) | lo))
    return values


def linear_layer(weights: bytes, activations: bytes, biases: list,
                 n_rows: int, n_cols: int) -> list:
    """
    Compute B1 linear layer: y = W * x + b.

    Args:
        weights: n_rows * n_cols / 8 packed weight bytes, row-major.
        activations: n_cols int8 bytes.
        biases: n_rows int16 values.
        n_rows: number of output rows.
        n_cols: number of input columns.

    Returns:
        List of n_rows int16 values.
    """
    expected_weight_bytes = n_rows * n_cols // 8
    assert len(weights) == expected_weight_bytes, \
        f"Expected {expected_weight_bytes} weight bytes, got {len(weights)}"
    assert len(activations) == n_cols, \
        f"Expected {n_cols} activation bytes, got {len(activations)}"
    assert len(biases) == n_rows, \
        f"Expected {n_rows} bias values, got {len(biases)}"

    results = []
    for row in range(n_rows):
        acc = biases[row]
        for col in range(n_cols):
            weight_index = row * n_cols + col
            w_byte = weights[weight_index // 8]
            w_bit = (w_byte >> (weight_index % 8)) & 1
            w_val = wbit(w_byte, weight_index % 8)
            a_val = abyte(activations[col])
            acc += w_val * a_val
        results.append(sext16(acc))

    return results


def b1_classifier_64_32_8(weights1: bytes, activations: bytes, biases1: bytes,
                          weights2: bytes, biases2: bytes) -> list:
    """
    Compute B1 tiny classifier: 64 -> 32 -> 8.

    Args:
        weights1: 256 bytes (32x64 B1 weights, layer 1).
        activations: 64 bytes (int8 input features).
        biases1: 64 bytes (32 int16 biases, layer 1).
        weights2: 32 bytes (8x32 B1 weights, layer 2).
        biases2: 16 bytes (8 int16 biases, layer 2).

    Returns:
        List of 8 int16 class scores.
    """
    # Decode layer 1 biases
    bias1_values = decode_biases(biases1, 32)

    # Layer 1: 64 -> 32, then ReLU
    layer1_raw = linear_layer(weights1, activations, bias1_values, 32, 64)
    layer1 = [relu16(v) for v in layer1_raw]

    # Encode layer 1 output as bytes for layer 2 input
    # Each int16 value is stored as 2 bytes LE
    layer1_bytes = bytearray()
    for v in layer1:
        v16 = v & 0xFFFF
        layer1_bytes.append(v16 & 0xFF)
        layer1_bytes.append((v16 >> 8) & 0xFF)

    # Decode layer 2 biases
    bias2_values = decode_biases(bytes(layer1_bytes), 0)  # placeholder, replaced below
    bias2_values = decode_biases(biases2, 8)

    # Layer 2: 32 -> 8
    # Layer 1 output is int16, but layer 2 expects int8 activations.
    # We clamp each int16 to int8 range before feeding to layer 2.
    layer1_int8 = bytes([max(-128, min(127, v)) & 0xFF for v in layer1])

    layer2 = linear_layer(weights2, layer1_int8, bias2_values, 8, 32)

    return layer2


def main() -> None:
    if len(sys.argv) == 2 and sys.argv[1] == "--selftest":
        run_selftest()
        return

    print("Usage: python3 b1_classifier_reference.py --selftest", file=sys.stderr)
    sys.exit(1)


def run_selftest() -> None:
    """Self-test with directed vectors."""
    passed = 0
    failed = 0

    def all_weights(wval_byte: int, n_bytes: int) -> bytes:
        return bytes([wval_byte] * n_bytes)

    def all_activations(aval: int, n: int) -> bytes:
        return bytes([aval] * n)

    def all_biases(bval: int, n: int) -> bytes:
        lo = bval & 0xFF
        hi = (bval >> 8) & 0xFF
        return bytes([lo, hi] * n)

    # Test 1: All weights +1, all activations +1, all biases 0
    # Layer 1: each row = 64 * 1 * 1 = 64, ReLU(64) = 64
    # Layer 2: each row = 32 * 1 * 64 = 2048
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x01, 64)
    b1 = all_biases(0, 32)
    w2 = all_weights(0xFF, 32)
    b2 = all_biases(0, 8)
    results = b1_classifier_64_32_8(w1, x, b1, w2, b2)
    expected = 2048
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 1 (all_pos): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 2: All weights -1 (layer 1), all activations +1, biases 0
    # Layer 1: each row = 64 * -1 * 1 = -64, ReLU(-64) = 0
    # Layer 2: each row = 32 * 1 * 0 = 0
    w1 = all_weights(0x00, 256)
    results = b1_classifier_64_32_8(w1, x, b1, w2, b2)
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 2 (all_neg_w1): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 3: All zeros -> all zeros
    w1 = bytes([0] * 256)
    x = bytes([0] * 64)
    b1 = all_biases(0, 32)
    w2 = bytes([0] * 32)
    b2 = all_biases(0, 8)
    results = b1_classifier_64_32_8(w1, x, b1, w2, b2)
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 3 (all_zero): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 4: Single feature = 127, all weights +1, biases 0
    # Layer 1: each row = 127 (only col 0 contributes), ReLU(127) = 127
    # Layer 2: each row = sum of 127 over 32 cols = 4064
    w1 = all_weights(0xFF, 256)
    x = bytes([127] + [0] * 63)
    b1 = all_biases(0, 32)
    w2 = all_weights(0xFF, 32)
    b2 = all_biases(0, 8)
    results = b1_classifier_64_32_8(w1, x, b1, w2, b2)
    expected = 32 * 127  # 4064
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 4 (single_feature): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 5: Layer 1 bias shifts output
    # All weights +1, all acts +1, bias 10 -> layer1 = 74, ReLU(74) = 74
    # Layer 2: each row = 32 * 1 * 74 = 2368
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x01, 64)
    b1 = all_biases(10, 32)
    w2 = all_weights(0xFF, 32)
    b2 = all_biases(0, 8)
    results = b1_classifier_64_32_8(w1, x, b1, w2, b2)
    expected = 32 * 74  # 2368
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 5 (bias_shift): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 6: ReLU in layer 1: mixed pos/neg activations clamp negatives
    # All weights +1, acts alternate 5/-5 -> layer1 row sum = 32*5 + 32*(-5) = 0, ReLU(0) = 0
    # Layer 2: all weights +1 -> each row = 32 * 1 * 0 = 0
    w1 = all_weights(0xFF, 256)
    act_bytes = []
    for k in range(64):
        act_bytes.append(5 if k % 2 == 0 else (-5 & 0xFF))
    x = bytes(act_bytes)
    results = b1_classifier_64_32_8(w1, x, all_biases(0, 32), w2, b2)
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 6 (relu_layer1): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 7: Negative activations in layer 1
    # All weights +1, all acts -1 (0xFF) -> layer1 = 64 * -1 = -64, ReLU(-64) = 0
    # Layer 2: each row = 0
    w1 = all_weights(0xFF, 256)
    x = all_activations(0xFF, 64)  # 0xFF = -1 as int8
    results = b1_classifier_64_32_8(w1, x, all_biases(0, 32), w2, b2)
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 7 (neg_acts_layer1): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 8: Layer 2 with mixed weights (alternating 0xAA)
    # Layer 1: all weights +1, all acts +1 -> layer1 = 64, ReLU(64) = 64
    # Layer 2: alternating weights -> half +64, half -64 = 0
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x01, 64)
    b1 = all_biases(0, 32)
    w2 = all_weights(0xAA, 32)  # alternating
    results = b1_classifier_64_32_8(w1, x, b1, w2, all_biases(0, 8))
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 8 (mixed_w_layer2): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 9: Layer 1 overflow boundary: all weights +1, all acts 127 -> 8128
    # Layer 1: each row = 64 * 127 = 8128, ReLU(8128) = 8128, clamped to int8 = 127
    # Layer 2: all weights +1 -> each row = 32 * 127 = 4064
    w1 = all_weights(0xFF, 256)
    x = all_activations(127, 64)
    w2 = all_weights(0xFF, 32)
    results = b1_classifier_64_32_8(w1, x, all_biases(0, 32), w2, all_biases(0, 8))
    expected = 4064
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 9 (layer1_overflow_clamp): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 10: Different bias per row in layer 1
    # Bias row i = i*10. All weights +1, all acts +1 -> layer1_raw = 64 + i*10
    # ReLU -> same. Layer 1 int8: rows 0-6 fit (64..124), rows 7-31 clamp to 127
    # Layer 2: all weights +1 -> sum = 64+74+84+94+104+114+124 + 25*127 = 3833
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x01, 64)
    b1_bytes = bytearray()
    for i in range(32):
        val = i * 10
        b1_bytes.append(val & 0xFF)
        b1_bytes.append((val >> 8) & 0xFF)
    results = b1_classifier_64_32_8(w1, x, bytes(b1_bytes), w2, all_biases(0, 8))
    expected = 3833
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 10 (per_row_bias): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 11: Negative bias in layer 2
    # Layer 1: all weights +1, all acts +1 -> layer1 = 64
    # Layer 2: all weights +1, bias -100 -> each row = 32*64 + (-100) = 2048 - 100 = 1948
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x01, 64)
    results = b1_classifier_64_32_8(w1, x, all_biases(0, 32), w2, all_biases(-100, 8))
    expected = 1948
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 11 (neg_bias_layer2): class scores = {expected}")
    passed += ok
    failed += not ok

    # Test 12: Zero input activations -> all zeros through both layers
    w1 = all_weights(0xFF, 256)
    x = all_activations(0x00, 64)
    w2 = all_weights(0xAA, 32)  # any weights, all activations are 0
    results = b1_classifier_64_32_8(w1, x, all_biases(0, 32), w2, all_biases(0, 8))
    expected = 0
    ok = all(r == expected for r in results)
    print(f"{'PASS' if ok else 'FAIL'}  test 12 (zero_input): class scores = {expected}")
    passed += ok
    failed += not ok

    print(f"\nB1 classifier golden model self-test: {passed} passed, {failed} failed")
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
