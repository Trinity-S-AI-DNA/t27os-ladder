# t27-ladder

**t27-ladder** — T27 Ladder DSH configuration with auto mode, hardware verification evidence, and local build artifacts.

**Repository:** https://github.com/gHashTag/t27-ladder
**Branch:** `restore-godmesh-specs`
**Status:** Local build, hardware-verified, auto mode enabled

---

## Quick Reference

| Component | Status |
|-----------|--------|
| **T27 Ladder** | ✅ Auto mode on 127.0.0.1:3131 |
| **DSH Web UI** | ✅ http://127.0.0.1:3080 |
| **M5 Enhanced Heartbeat** | ✅ PROGRAMMED_VERIFIED |
| **JTAG** | ✅ CONNECTED (idcode 0x3636093) |
| **UART** | ✅ VERIFIED (0x55 @ 160000 baud) |
| **LED Rates** | ✅ 1.5 Hz, 3.0 Hz, 6.0 Hz (FFT verified) |
| **M4 DDR3** | ❌ BLOCKED (empty SODIMM socket) |
| **License** | MIT |

---

## Configuration

### T27 Ladder (port 3131)

```yaml
# ~/.dsh/profiles/web/cordis.patch.yml
t27-ladder:
  displayName: T27 Ladder
  apiKeyEnv: T27_LADDER_API_KEY
  api: openai-completions
  baseURL: http://127.0.0.1:3131/v1
  streamIdleTimeoutMs: 3600000  # ✅ 1 hour
  timeoutMs: 3600000            # ✅ 1 hour HTTP timeout
  models:
    - id: glm-5.3-flash
    - id: glm-4.7-flash
    - id: glm-4.5-flash
    - id: gemma4:31b-cloud
```

### Auto Mode

```yaml
auto:
  displayName: AUTO (all free rotation)
  apiKeyEnv: T27_LADDER_API_KEY
  api: openai-completions
  baseURL: http://127.0.0.1:3131/v1
  streamIdleTimeoutMs: 3600000
  timeoutMs: 3600000
  models:
    - id: auto  # Walks enabled free rungs
```

### Agent Default Model

```yaml
- id: agent-default-model
  config:
    provider: t27-ladder
    model: glm-5.3-flash
```

---

## Hardware Verification

| Check | Result | Details |
|-------|--------|---------|
| JTAG connected | ✅ | Artix-7 XC7A200T, idcode 0x3636093 |
| UART 0x55 @ 160000 baud | ✅ | Continuous stream verified |
| LED blink rates | ✅ | D5=1.5Hz, D6=3.0Hz, D7=6.0Hz (FFT FFT) |
| Clock 200 MHz diff | ✅ | R4/T4 DIFF_SSTL15 |
| M5 bitstream | ✅ | Programmed and verified |
| M4 DDR3 | ❌ | Empty 204-pin SODIMM socket — requires module |

**Bitstream SHA256 hashes:**
- `m5_diag.bit` — d4dcd64969349dc19d6cdd9e7dd0afb01aaa3088d1b6f24b1a64e5c7fe296c24
- `m5_clock_test_fixed.bit` — 2e2fa87b8d1a5cb0f1ee97683ea1a256a6c589b3107f5f052532a3d62074eccb
- `ddr3_test.bit` — 4c45f995662ad7222235db53222160a133c0086380f601565456e3f11f5c8900

---

## Evidence

- `evidence/board_photos/` — 355 files, board inspection images
- `evidence/led_frames/` — 36 frames, LED rate FFT analysis
- `evidence/ddr3_test.log` — M4 DDR3 test logs
- `evidence/dsh_inventory.md` — Provider inventory (t27-ladder, ollama, NVIDIA, Z.AI)
- `acceptance_report.json` — Full verification state
- `M5_VERIFICATION_STATUS_ROUND*.md` — Verification history

---

## Building

### M5 Diagnostic Bitstream

```bash
# Requires OpenXC7 toolchain
source /opt/openxc7/export.sh
python3 m5_fpga_build/build.py \
  --source m5_clock_test.v \
  --xdc m5_clock_test.xdc \
  --device xc7a200tfbg484-2 \
  --output m5_diag.bit
```

### B1 Binary-Weight Track

```bash
cd b1/
python3 t27c_lite.py gen-verilog specs/b1_dot_product_256.t27
make b1-check  # golden model + Icarus conformance (4/4 PASS)
```

### GitHub Actions

```bash
gh workflow run m5_diagnostic_build.yml
```

---

## Security

⚠️ **This is a public repository.** While no actual credential values are committed, the following are referenced by env-var name only:

- `T27_LADDER_API_KEY` — T27 Ladder API key environment variable
- `DSH_ZAI_KEY` — Z.AI key
- `NVIDIA_API_KEY` — NVIDIA free tier key
- `DEEPSEEK_API_KEY` — DeepSeek API key

All values are masked as `***REDACTED***` in documentation. **Do not share this repo with untrusted parties without reviewing the evidence files.**

---

## Milestones (t27-lamb-labs context)

| Milestone | Status | Notes |
|-----------|--------|-------|
| M0 — Lab foundation | DONE | CI green, repo synced, 43 BLOCKED specs as known issues |
| M1 — Ternary numeric core | CORE_COMPLETE/COVERAGE_COMPLETE | 70 specs/ternary/ compile (0 failures), conformance pack passes |
| M2 — Bit-exact hardware pipeline | PIPELINE_OPERATIONAL/CANONICAL_SET_4_OF_N_COMPLETE | yosys + iverilog for all 4 canonical designs |
| M3 — FPGA implementation | VIVADO_ELIMINATION_MODE/OPEN_SOURCE_END_TO_END_BUILD | Vivado-free stack viable via trinity-fpga |
| M4 — Tapeout readiness | NOT_STARTED | Depends on M3 |
| M5 — Silicon-facing release | NOT_STARTED | Depends on M4 |

---

## License

MIT — see `LICENSE` file.

---

**Last Updated:** 2026-12-13
**Repository Owner:** gHashTag
**Related:** `t27-lamb-labs` (Trinity-S-AI-DNA / t27 / FPGA workflows)
