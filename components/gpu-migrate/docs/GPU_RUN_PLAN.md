# GPU Run Plan — w3070 (2× RTX 3070 Laptop)

**Status:** BLOCKED — awaiting Zig transfer + post-Zig validation
**DSH GPU Provider:** OFF (do not enable)
**Owner:** gHashTag (Dmitrii Vasilev)

---

## Current Blockers

| Blocker | Detail | Resolution |
|---------|--------|------------|
| Zig 0.16.0 not on host | Copying at ~0.5 MB/min, ~90 min remaining | Wait for transfer completion |
| IGLA GF16 kernel | `ptx-run` only supports ternary_gemm_s8, hslm_dx_s8, hslm_dw_s8 — no GF16 kernel ID or host data path | M5/#10933 gap — separate engineering work |
| Qwen llama.cpp | OOM at current config (quant/context unknown) | Fallback ladder required |
| No model server | ollama/vllm/llama-server/docker not installed | Install after quant/context chosen |

---

## What Works (Validated 2026-11-20)

- SSH access: `ssh -o BatchMode=yes w3070 '...'` ✅
- nvidia-smi: `/usr/lib/wsl/lib/nvidia-smi` ✅
- 2× RTX 3070 16 GB visible ✅
- Driver 591.59, CUDA 13.1 ✅
- PTX emission for GF16 dot4 (spec parses, tests written) ⏳
- ptxas target sm_86 (RTX 3070) ⏳

---

## GPU Workload Categories

### 1. IGLA Kernels (Native PTX)
| Kernel | Status | Blocked By |
|--------|--------|------------|
| ternary_gemm_s8 | ✅ `ptx-run` supports | — |
| hslm_dx_s8 | ✅ `ptx-run` supports | — |
| hslm_dw_s8 | ✅ `ptx-run` supports | — |
| **gf16_dot4** | ❌ **No GPU path** | M5/#10933 — `ptx-run` lacks GF16 support |

**Action:** Do NOT attempt to run GF16 on GPU until M5/#10933 is resolved. CPU golden in `gf16_dot4_ptx.t27` is the reference.

### 2. LLM Inference (llama.cpp / vLLM / ollama)
| Model | Config | Status |
|-------|--------|--------|
| Qwen (unknown size) | Unknown quant/context | ❌ OOM |
| Any model | Not yet chosen | ⏳ Blocked |

**Fallback Ladder (from w3070-access skill):**
1. Reduce context: 4k → 2k → 1k
2. Reduce quantization: Q4_K_M → Q3_K_M → Q2_K
3. Single-GPU only (disable multi-GPU)
4. Offload layers to CPU (`-ngl` / `--gpu-layers`)
5. Smaller model: 7B → 3B → 1.5B
6. **STOP** — do not run server until working config validated

### 3. Custom CUDA / PTX Workloads
- `nvcc` available on host (via Terminal tab)
- `cmake`, `cargo build` via Terminal tab
- Must bind `127.0.0.1` only for any server

---

## Model Server Bring-Up Procedure (Future)

**Prerequisite:** Post-Zig checklist ✅ GO

### Step 1: Choose Model + Quant + Context
- Document choice in `~/t27os/evidence/model/CHOICE.md`
- Format:
  ```markdown
  Model: <name> (e.g., Qwen2.5-7B-Instruct)
  Quant: <quant> (e.g., Q4_K_M)
  Context: <n> (e.g., 2048)
  GPU Layers: <n> (e.g., 35 for single 3070)
  Multi-GPU: false
  ```

### Step 2: Install Server
```bash
# On host (via Terminal tab)
# Option A: llama.cpp server
git clone https://github.com/ggerganov/llama.cpp && cd llama.cpp && make LLAMA_CUBLAS=1 -j
# Option B: ollama (if preferred)
curl -fsSL https://ollama.com/install.sh | sh
# Option C: vLLM (needs more VRAM)
pip install vllm
```

### Step 3: Test Load
```bash
# Start server on 127.0.0.1:8080 (or similar)
# Test with curl / python client
# Verify no OOM, measure latency
```

### Step 4: Validate + Record
- [ ] No OOM in 10+ requests
- [ ] Latency acceptable
- [ ] Memory usage < 15 GB per GPU (leave headroom)
- [ ] Record config in evidence/model/

### Step 5: DSH Integration (if owner approves)
- Add to `provider-inventory` skill
- Enable DSH GPU provider
- Document in issue/PR with `Closes #N`

---

## Evidence Tracking

| File | Purpose |
|------|---------|
| `evidence/model/CHOICE.md` | Selected model/quant/context |
| `evidence/model/OOM_logs/` | Failed attempts (for learning) |
| `evidence/model/server_config/` | Working server configs |
| `evidence/model/benchmarks/` | Latency/throughput measurements |

---

## Decision Gates

| Gate | Condition | Action |
|------|-----------|--------|
| **Zig Ready** | Zig 0.16.0 on host | Run post-Zig checklist |
| **PTX Valid** | ptxas sm_86 ✅, tests pass | GF16 PTX ready for M5 |
| **Model Config** | Working quant/context chosen | Install server |
| **Server Stable** | 10+ requests no OOM | Enable DSH (owner approval) |
| **M5 Complete** | `ptx-run` supports GF16 | Run IGLA GF16 on GPU |

---

## What NOT to Claim

- ❌ "IGLA deployed on GPU" — only 3/4 kernels run, GF16 blocked by M5
- ❌ "Model server running" — none installed, Qwen OOM
- ❌ "DSH GPU provider working" — explicitly OFF
- ❌ "GPU fully utilized" — only smoke probes run so far

---

## Next Actions (Priority Order)

1. **Wait for Zig transfer** (~90 min from 07:37)
2. **Run post-Zig checklist** (immediately after)
3. **Record PTX evidence** (hashes, ptxas log)
4. **File M5/#10933 follow-up** for GF16 `ptx-run` support
5. **Model selection** (separate issue, owner decision)
6. **Do NOT start model server** until quant/context chosen

---

**φ² + 1/φ² = 3 | TRINITY**