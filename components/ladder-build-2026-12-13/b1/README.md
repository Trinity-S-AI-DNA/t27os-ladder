# B1 / Binary-Weight Track — Lamb Labs Alignment

This directory adds a **first-class binary-weight track** to `t27-lamb-labs`,
aligned with Lamb Labs' thesis: binary and ternary weights hardcoded into silicon.

## Scope

| Item | Status |
|------|--------|
| B1 weight format | `w ∈ {-1, +1}`, 1 bit per weight |
| B1 compiler (`t27c` support) | NOT_IMPLEMENTED |
| B1 golden model | PREPARED (`b1/golden/b1_reference.py`) |
| B1 Verilog datapath | IN_PROGRESS (`b1_dot_product_256.t27` → `t27c gen --backend verilog`) |
| B1 FPGA synthesis | NOT_IMPLEMENTED |
| B1 PnR (nextpnr-xilinx) | NOT_IMPLEMENTED |
| B1 board smoke | NOT_IMPLEMENTED |

## First target

**`b1_dot_product_256`**: bit-exact 256-weight binary dot-product kernel.

- Inputs: 256 binary weights (packed 8 per byte, bit = 1 → +1, bit = 0 → −1)
- Activations: int8 (one byte per activation)
- Output: int16 accumulator
- Verification: bit-exact against `b1/golden/b1_reference.py` via Icarus Verilog
- Target device: Artix-7 XC7A200T-2 (ALINX AX7203)

## Relationship to ternary track

This is a **separate track** from the ternary `TNF` path (`specs/ternary/`).
The ternary track remains unchanged. B1 exists because Lamb Labs targets
**binary *and* ternary** weights hardcoded into silicon — this repo now
demonstrates the same spec-first, bit-exact methodology for both.

## Files

| Path | Purpose |
|------|---------|
| `b1/specs/b1_dot_product_256.t27` | Spec-first source for the B1 dot-product kernel |
| `b1/golden/b1_reference.py` | Python golden model (bit-exact reference) |
| `b1/tests/test_b1_dot_product.py` | Icarus Verilog testbench driver |
| `b1/rtl/b1_mac.sv` | Hand-written SystemVerilog (reference only, not generated) |
| `b1/evidence/B1_STATUS.md` | Status ledger (PREPARED, not PROVEN) |
| `b1/docs/LAMB_LABS_ALIGNMENT.md` | Alignment notes with Lamb Labs' thesis |

## Commands

```bash
# Compile .t27 spec to Verilog
t27c gen --backend verilog b1/specs/b1_dot_product_256.t27

# Run Python golden model
python3 b1/golden/b1_reference.py

# Run Icarus Verilog bit-exact comparison
python3 b1/tests/test_b1_dot_product.py

# Synthesize with yosys (Artix-7)
yosys -p "synth_xilinx -top b1_dot_product_256" gen/verilog/b1_dot_product_256.v
```
