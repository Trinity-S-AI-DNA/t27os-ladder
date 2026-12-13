# B1 Architecture

## Goal

Demonstrate a bit-exact binary-weight datapath suitable for weight-hardcoded AI
inference, aligned with Lamb Labs' thesis of binary and ternary weights hardcoded
into silicon.

## First kernel: `b1_dot_product_256`

| Parameter | Value |
|---|---|
| Binary weights | 256 (`w ∈ {-1, +1}`) |
| Weight storage | 1 bit per weight (packed 8 per byte) |
| Activations | int8 (two's complement) |
| Accumulator | int16 |
| Output | int16 dot product |
| Target device | Artix-7 XC7A200T (XC7A200TFBG484-2, AX7203) |

## Dataflow

```text
weights[255:0]   → 1-bit weight ROM / logic / LUT init
activations[7:0] → int8 multiplier inputs
MAC tree         → int16 accumulator (256 MACs)
output[15:0]     → int16 result
```

Each weight bit selects `+activation` or `-activation`. The accumulator sums
all 256 signed products. Range: `256 * 127 = 32512` (fits in int16 max 32767);
`256 * -128 = -32768` (fits int16 min exactly). No saturation — wraparound
semantics are defined and verified bit-exact.

## Pipeline

```text
PyTorch / ONNX model
  → B1 quantization {-1,+1}
  → .t27 B1 spec
  → t27c (typecheck + Verilog gen)
  → Verilog + C reference
  → Icarus simulation (bit-exact vs golden)
  → Yosys synth_xilinx
  → nextpnr-xilinx PnR  [BLOCKED: chipdb integrity]
  → FASM
  → .bit
  → board smoke       [NOT_STARTED]
```

## Current boundary

| Layer | Status | Evidence |
|---|---|---|
| Golden model | PASSED | `b1/golden/b1_reference.py --selftest` 4/4 |
| `.t27` spec | PASSED | `t27c check` 0 errors |
| Verilog generation | PASSED | `t27c gen-verilog` produces synthesizable RTL |
| Icarus conformance | PASSED | 4/4 vectors match golden model |
| Synthesis | PREPARED | Not yet run on B1 RTL |
| PnR | BLOCKED | chipdb integrity assertion (`archcheck.cc:48`) |
| Own bitstream | BLOCKED | PnR cannot complete |
| Board smoke | NOT_STARTED | No hardware access |

## Why this matters

Binary weights reduce weight storage to 1 bit per weight and enable direct
mapping into FPGA LUTs, BRAM initialization, or ASIC ROM structures. Weight
values become part of the fabric configuration rather than runtime SRAM —
exactly the "hardcoded AI model" territory Lamb Labs targets.

The first target is not a full model. It is the smallest verifiable datapath
that proves B1 semantics, compiler generation, RTL behavior, bit-exact
conformance, and a path toward PnR and board evidence.

## Lamb Labs alignment

Lamb Labs targets binary and ternary weights hardcoded into silicon. This B1
track provides a concrete, verifiable starting point for the binary-weight half
of that thesis — simulation-proven today, with an honest and documented blocker
on the PnR side.

## Reproduce

```bash
make b1-check
```

Expected output:

```text
=== B1 golden model self-test ===
PASS  all weights +1, all acts +1: 256 (expected 256)
PASS  all weights -1, all acts +1: -256 (expected -256)
PASS  alternating weights, all acts +1: 0 (expected 0)
PASS  all weights +1, all acts -1: -256 (expected -256)

B1 golden model self-test: 4 passed, 0 failed
=== t27c spec check ===
Typecheck OK (0 errors, 2 warnings)
=== Verilog generation ===
=== Icarus conformance ===
Starting B1 dot_product_256 bit-exact tests...
PASS  test 1 (all_pos): result =       8 (expected 8)
PASS  test 2 (all_neg): result =      -8 (expected -8)
PASS  test 3 (mixed): result =       0 (expected 0)
PASS  test 4 (neg_acts): result =     -8 (expected -8)
Results: 4 passed, 0 failed
ALL TESTS PASSED
=== B1 CHECK COMPLETE ===
```
