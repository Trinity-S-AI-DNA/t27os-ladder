# B1 Status Ledger — `t27-lamb-labs` binary-weight track

Status: **PREPARED** (not PROVEN)

| Item | Status | Evidence |
|------|--------|----------|
| B1 weight format | DEFINED | `w ∈ {-1, +1}`, 1 bit per weight |
| B1 golden model | PASSED | `b1/golden/b1_reference.py` (dot-product), `b1/golden/b1_matvec_reference.py` (matvec), `b1/golden/b1_linear_reference.py` (linear layer), `b1/golden/b1_classifier_reference.py` (classifier) |
| B1 `.t27` spec | PASSED | `b1/specs/b1_dot_product_256.t27`, `b1/specs/b1_matvec_256x64.t27`, `b1/specs/b1_linear_32x64.t27`, `b1/specs/b1_classifier_64_32_8.t27` (interface documented; full lowering awaits .t27 array/loop support) |
| B1 Verilog generation | PASSED | `t27c gen-verilog` (dot-product); hand-written RTL matching specs (matvec, linear layer, classifier, pending .t27 lowering) |
| B1 Icarus bit-exact test | PASSED | dot-product 4/4; matvec 9/9; linear 12/12; classifier 12/12 vs golden models |
| B1 yosys synthesis | PENDING | `synth_xilinx` on Artix-7 |
| B1 nextpnr-xilinx PnR | PENDING | `nextpnr-xilinx` on xc7a200tfbg484-2 |
| B1 `.bit` from own PnR | PENDING | `fasm2frames` → `xc7frames2bit` |
| B1 board smoke | PENDING | AX7203 via openFPGALoader |

No false PROVEN claims. Ternary TNF track is untouched and remains at
COVERAGE_COMPLETE. B1 is a separate, additive track.
