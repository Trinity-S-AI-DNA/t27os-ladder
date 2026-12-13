# B1 / Binary-Weight Track — Alignment with Lamb Labs

This document records how the B1 / binary-weight track in `t27-lamb-labs`
aligns with Lamb Labs' thesis: **binary and ternary weights hardcoded into
silicon** for fast, low-power AI inference.

## Lamb Labs thesis (from YC S26 launch)

- Custom AI inference chips that hardcode model architecture into silicon.
- Target: 20,000+ tok/s, 63x higher intelligence per watt vs GPU.
- Fully local and private, no subscriptions, no API costs.
- Core insight: GPUs burn most inference energy moving data, not computing.
  LLM/VLM inference is memory-bound — fetching a weight costs ~100–1000x the
  energy of the arithmetic.
- Solution: build model and chip together; aggressive quantization; weights
  on-chip where the compute is.

## How this repo addresses it

| Lamb Labs need | This repo's answer | Status |
|----------------|--------------------|--------|
| Binary/ternary weights in silicon | TNF ternary track + B1 binary track | Ternary: DONE; B1: PREPARED |
| Automated hardware generation | `.t27` → Verilog via `t27c gen` | WORKING |
| Bit-exact verification | Conformance tiers A–B3, golden models | PASS (263/263) |
| Open-source toolchain | yosys + nextpnr-xilinx + prjxray → `.bit` (no Vivado) | `.bit` GENERATED |
| Weight storage on-chip | BRAM/ROM init from `.t27` spec | PLANNED |
| Deterministic inference | Bit-exact spec → RTL → bitstream | IN_PROGRESS |

## B1 delivery milestones

| Milestone | Target | Status |
|-----------|--------|--------|
| B1 format defined | `w ∈ {-1, +1}`, 1 bit/weight | DONE |
| B1 golden model | `b1/golden/b1_reference.py` | DONE |
| B1 `.t27` spec compiles | `b1/specs/b1_dot_product_256.t27` | IN_PROGRESS |
| B1 Verilog generated | `t27c gen --backend verilog` | PENDING |
| B1 Icarus bit-exact match | golden model == RTL simulation | PENDING |
| B1 yosys synthesis | `synth_xilinx` on Artix-7 | PENDING |
| B1 nextpnr PnR | `nextpnr-xilinx` on xc7a200tfbg484-2 | PENDING |
| B1 `.bit` from own PnR | `fasm2frames` → `xc7frames2bit` | PENDING |
| B1 board smoke | AX7203 via openFPGALoader | PENDING |

## Honest status

B1 is **PREPARED**, not **PROVEN**. The spec, golden model, and test structure
exist; end-to-end verification (spec → Verilog → simulation → synthesis →
bitstream) is not yet complete. No board-level evidence exists for B1.

## Meeting narrative (15 min)

> "I have a ternary track already, and I'm adding a first-class binary-weight
> track because your thesis is binary *and* ternary weights hardcoded into
> silicon. My first B1 deliverable is a bit-exact 256-weight dot-product
> kernel: binary weights, int8 activations, int16 accumulator, generated from
> one `.t27` source into Verilog and a C reference. The repo proves the
> methodology on ternary (263/263 conformance, `.bit` without Vivado); B1
> applies the same method to your binary-weight thesis."
