# T27 Local Build — Setup & Usage Guide

**Repository:** https://github.com/gHashTag/t27-local-build
**Build Date:** 2026-12-13
**Status:** Local build artifacts with DSH auto mode

---

## Quick Start

### 1. DSH Web UI (http://127.0.0.1:3080)

This is your primary interface for:
- **Auto Mode** — T27 Ladder with free model rotation
- **Model Selection** — GLM-5.3-flash, GLM-4.7-flash, GLM-4.5-flash, Gemma 4 31B
- **Agent Loop** — Multi-agent orchestration
- **Subagent** — Delegated task execution

### 2. T27 Ladder Configuration

The ladder runs on **127.0.0.1:3131** with free-tier rungs:

| Provider | Model ID | Notes |
|----------|----------|-------|
| t27-ladder | glm-5.3-flash | Primary free rung |
| t27-ladder | glm-4.7-flash | Secondary free rung |
| t27-ladder | glm-4.5-flash | Tertiary free rung |
| ollama | gemma4:31b-cloud | Local Mac, free plan |
| nvidia | minimax-m3.1-flash | NVIDIA free tier |
| zai | glm-4.5-flash | Z.AI free pool |

### 3. Hardware Status

| Component | Status | Details |
|-----------|--------|---------|
| M5 Enhanced Heartbeat | ✅ PROGRAMMED_VERIFIED | 27-bit counter with LEDs & UART |
| JTAG | ✅ CONNECTED | Artix-7 XC7A200T, idcode 0x3636093 |
| UART | ✅ VERIFIED | 0x55 @ 160000 baud (CP2102N) |
| Clock | ✅ VERIFIED | 200 MHz differential on R4/T4 |
| M4 DDR3 | ❌ BLOCKED | Empty 204-pin SODIMM socket |

**LED Blink Rates** (m5_diag.bit):
- D5/B13: 1.5 Hz (~2.98 Hz toggle)
- D6/C13: 3.0 Hz (~6.0 Hz toggle)
- D7/D14: 6.0 Hz (~11.96 Hz toggle)

---

## Installation

### Prerequisites

1. **DSH Web UI** (requires `launchd ai.t27.dsh` on macOS)
   ```bash
   # Start DSH
   brew services start ai.t27.dsh
   # Access at http://127.0.0.1:3080
   ```

2. **T27 Ladder API Key**
   - Set `T27_LADDER_API_KEY` in `~/.dsh/.credentials.yaml`
   - Example: `DSH_ZAI_KEY=***REDACTED***` (env-var ref only)

3. **Toolchain** (for local builds, optional)
   - OpenXC7 toolchain (yosys, nextpnr-xilinx, bbasm)
   - Python 3.10+
   - numpy, pyyaml

### Installation Steps

```bash
# 1. Clone the repository
git clone https://github.com/gHashTag/t27-local-build.git
cd t27-local-build

# 2. Set up DSH credentials (env-var refs only)
echo "T27_LADDER_API_KEY=***REDACTED***" >> ~/.dsh/.credentials.yaml
echo "DSH_ZAI_KEY=***REDACTED***" >> ~/.dsh/.credentials.yaml

# 3. Test DSH Web UI
open http://127.0.0.1:3080

# 4. Verify T27 Ladder (curl test)
curl http://127.0.0.1:3131/v1/models \
  -H "Authorization: Bearer $T27_LADDER_API_KEY"
```

---

## Configuration

### DSH Profile (`~/.dsh/profiles/web/cordis.patch.yml`)

The `web` profile is configured for **auto mode**:

```yaml
- id: llm-pi-ai
  config:
    providers:
      t27-ladder:
        displayName: T27 Ladder
        baseURL: http://127.0.0.1:3131/v1
        timeoutMs: 3600000  # 1 hour
        models:
          - id: glm-5.3-flash
          - id: glm-4.7-flash
          - id: glm-4.5-flash
          - id: gemma4:31b-cloud
      auto:
        displayName: AUTO (all free rotation)
        baseURL: http://127.0.0.1:3131/v1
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

### Subagent Model Selection

```yaml
- id: subagent-model-selection-settings
  config:
    allowedModels:
      - provider: t27-ladder
        model: glm-4.7-flash
      - provider: t27-ladder
        model: glm-4.5-flash
      - provider: t27-ladder
        model: gemma4:31b-cloud
```

---

## Building

### M5 Diagnostic Bitstream

```bash
# Build with OpenXC7 toolchain
source /opt/openxc7/export.sh
python3 m5_fpga_build/build.py \
  --source m5_clock_test.v \
  --xdc m5_clock_test.xdc \
  --device xc7a200tfbg484-2 \
  --chipdb $PRJXRAY_DB_DIR/xc7a200tfbg484-2.bin \
  --output m5_diag.bit
```

### B1 Binary-Weight Track

```bash
cd b1/

# Compile spec to Verilog
python3 t27c_lite.py gen-verilog specs/b1_dot_product_256.t27

# Run Icarus tests
iverilog -g2012 -o testbench tb_b1_dot_product_256.v golden_b1_dot_product_256.v
vvp testbench
```

### GitHub Actions

The repository includes workflows:
- `.github/workflows/m5_diagnostic_build.yml` — Automated M5 build & verification
- `.github/workflows/regress.yml` — Regression testing

Run manually:
```bash
gh workflow run m5_diagnostic_build.yml
```

---

## Hardware Programming

### JTAG Programming (Digilent HS2)

```bash
openfpgaloader -c digilent_hs2 -m SRAM -b m5_diag.bit
```

### Verifying Programmed Bitstream

```bash
# Check idcode
openfpgaloader -c digilent_hs2 -d

# Read user1 register (for SRAM)
openfpgaloader -c digilent_hs2 -s USER1 -r user1.log
```

### UART Monitoring

```bash
# Monitor UART (N15 /dev/cu.usbserial-1130)
cat /dev/cu.usbserial-1130 | hexdump -C

# Expected: continuous 0x55 stream at 160000 baud
```

---

## Model Selection

### Choosing a Model in DSH

1. **Auto Mode** (`auto`):
   - Walks enabled free rungs
   - Uses `T27_LADDER_API_KEY`
   - Fails closed if all rungs fail

2. **T27 Ladder** (`t27-ladder`):
   - Direct ladder access
   - Select specific rung (glm-5.3-flash, glm-4.7-flash, etc.)

3. **Ollama** (`ollama`):
   - Local Mac inference
   - Model: `gemma4:31b-cloud`

4. **NVIDIA** (`nvidia`):
   - NVIDIA free tier
   - Models: `minimaxai/minimax-m3.1-flash`, `nvidia/nemotron-3.5-lightning-30b-a3b`

5. **Z.AI** (`zai`):
   - Z.AI coding endpoint
   - Models: `glm-4.5-flash`, `glm-4.7-flash`, `glm-5.3-flash`, `glm-4.5-air`

### API Usage Example

```bash
# Auto mode
curl http://127.0.0.1:3131/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $T27_LADDER_API_KEY" \
  -d '{
    "model": "auto",
    "messages": [{"role": "user", "content": "Hello from T27 Ladder!"}]
  }'

# Specific rung
curl http://127.0.0.1:3131/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $T27_LADDER_API_KEY" \
  -d '{
    "model": "glm-5.3-flash",
    "messages": [{"role": "user", "content": "Hello from T27 Ladder!"}]
  }'
```

---

## Evidence & Verification

### Hardware Evidence

- **Board Photos**: `evidence/board_photos/` (355 files, 30s video analysis)
- **LED Frames**: `evidence/led_frames/` (36 frames, FFT analysis)
- **Bitstream SHA256**: `acceptance_report.json` → `bitstream_files.*.bit.sha256`

### Accepted Artifacts

- `m5_clock_test_fixed.bit` — 2e2fa87b8d1a5cb0f1ee97683ea1a256a6c589b3107f5f052532a3d62074eccb
- `m5_diag.bit` — d4dcd64969349dc19d6cdd9e7dd0afb01aaa3088d1b6f24b1a64e5c7fe296c24
- `ddr3_test.bit` — 4c45f995662ad7222235db53222160a133c0086380f601565456e3f11f5c8900

### Verification Checklist

1. ✅ JTAG connected (idcode 0x3636093)
2. ✅ UART 0x55 @ 160000 baud continuous
3. ✅ LED blink rates match 27-bit counter (1.5/3.0/6.0 Hz)
4. ✅ Clock 200 MHz on R4/T4 (DIFF_SSTL15)
5. ⚠️ M4 DDR3 — EMPTY SODIMM socket (requires DDR3 module)

---

## Troubleshooting

### DSH Web UI Not Loading

```bash
# Check DSH process
ps aux | grep dsh

# Check logs
tail -f ~/.dsh/logs/dsh-web.log

# Restart DSH
brew services restart ai.t27.dsh
```

### T27 Ladder Timeout

```bash
# Check ladder status
curl -v http://127.0.0.1:3131/v1/models \
  -H "Authorization: Bearer $T27_LADDER_API_KEY"

# Check streamIdleTimeoutMs (should be 3600000ms = 1 hour)
grep -A 5 "streamIdleTimeoutMs" ~/.dsh/profiles/web/cordis.patch.yml
```

### FPGA Build Failures

```bash
# Check chipdb
ls -lh build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin
sha256sum build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin

# Run chipdb test
/opt/openxc7/bin/chipdb build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin --test

# Verify nextpnr-xilinx
nextpnr-xilinx --version
```

### JTAG Not Connecting

```bash
# Check device connection
ls /dev/cu.usbserial-*

# Try different programmer
openfpgaloader -c ftdi -m SRAM -b m5_diag.bit

# Check firmware version
openfpgaloader --version
```

---

## Maintenance

### Rotate API Keys

```bash
# Z.AI key rotation
~/bin/dsh-zai-rotate.mjs

# This updates ~/.dsh/.credentials.yaml in-place (no restart needed)
```

### Update Toolchain

```bash
cd /tmp
git clone --depth 1 https://github.com/openXC7/toolchain-installer.git
cd toolchain-installer
./toolchain-sources-builder.sh all
```

### Backup Evidence

```bash
# Backup entire evidence directory
tar -czf evidence_backup_$(date +%Y%m%d).tar.gz evidence/

# Upload to remote (w3070 or fornex)
scp evidence_backup_*.tar.gz w3070:~/t27/
```

---

## Resources

- **DSH Web UI**: http://127.0.0.1:3080
- **T27 Ladder**: http://127.0.0.1:3131/v1
- **OpenCode Zen**: http://127.0.0.1:3132
- **ALINX AX7203 Manual**: `AX7203_User_Manual.pdf`
- **Docker**: `Dockerfile.fpga` (FPGA build on Linux)

---

## License

See `LICENSE` file for details.

---

**Last Updated:** 2026-12-13
**Repository Owner:** gHashTag
**Status:** Local build, hardware-verified, auto mode enabled
