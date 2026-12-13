# AGENTS — Trinity S³AI / t27

This file is the **repository entry point** for humans and coding agents. It summarizes **where law lives** and **how to work safely** in this tree.

---

## 0. Hardware Session Memory (MANDATORY FIRST READ)

| Order | File | Role |
|------:|------|------|
| 0 | [`skills/hardware-session.md`](skills/hardware-session.md) | **Hardware facts + permissions**. Every agent MUST read this before any hardware question. A question answered there is forbidden. After every hardware action, append: `YYYY-MM-DD HH:MM — <command> — <result> — <evidence>`. |

## 1. Read first (constitutional stack)

| Order | File | Role |
|------:|------|------|
| 1 | [`SOUL.md`](SOUL.md) | **Canonical** constitution (language policy, TDD mandate, validation). |
| 2 | [`docs/nona-03-manifest/SOUL.md`](docs/nona-03-manifest/SOUL.md) | Expanded reference; if it conflicts with root `SOUL.md`, **root wins**. |
| 3 | [`docs/T27-CONSTITUTION.md`](docs/T27-CONSTITUTION.md) | **SSOT-MATH**, **LANG-EN**, **DOCS-TREE** (where `docs/` files may live). |
| 4 | [`TASK.md`](TASK.md) + [`docs/coordination/TASK_PROTOCOL.md`](docs/coordination/TASK_PROTOCOL.md) | Multi-agent coordination, locks, anchor issue. |
| 5 | [`OWNERS.md`](OWNERS.md) | Domain ownership; each major directory may have its own `OWNERS.md`. |

Supporting: [`CONTRIBUTING.md`](CONTRIBUTING.md), [`SECURITY.md`](SECURITY.md), [`architecture/ADR-004-language-policy.md`](architecture/ADR-004-language-policy.md).

---

## 2. Agent model (27-letter alphabet)

- **Documentation map:** [`docs/README.md`](docs/README.md) — where first-party docs live (`agents/`, `coordination/`, `nona-01..03/`, `clara/`).
- **Full alphabet and roles:** [`docs/agents/AGENTS_ALPHABET.md`](docs/agents/AGENTS_ALPHABET.md) — canon for T, N, P, C, B, etc.
- **Operational agent specs (e.g. watchdogs, schemas):** [`docs/agents/AGENTS.md`](docs/agents/AGENTS.md) — complements the alphabet; not a second constitution.

Use **domain directories**, not “one folder per agent.” Primary contact for a path is the **Primary** listed in the nearest `OWNERS.md`.

---

## 3. Non-negotiables for changes

1. **Specs are source of truth** — behavior belongs in `.t27` / `.tri`; generated `gen/` output is not hand-edited (except documented exceptions).
2. **TDD inside specs** — new or changed specs need `test`, `invariant`, and/or `bench` where SOUL requires it.
3. **English + ASCII** — first-party Markdown and source comments per **LANG-EN** and **ADR-004**; grandfathered paths only in [`docs/.legacy-non-english-docs`](docs/.legacy-non-english-docs).
4. **No new Python on the verification critical path** — see **SSOT-MATH** and [`docs/nona-02-organism/TZ-T27-001-NO-PYTHON-CRITICAL-PATH.md`](docs/nona-02-organism/TZ-T27-001-NO-PYTHON-CRITICAL-PATH.md).
5. **Issue gate** — PRs should link issues (`Closes #N`) where project policy requires it.
6. **Ring / gold work** — follow [`docs/nona-01-foundation/GOLDEN-RINGS-CANON.md`](docs/nona-01-foundation/GOLDEN-RINGS-CANON.md) for parser/compiler/spec changes; compiler seal path: `bootstrap/stage0/FROZEN_HASH`.

---

## 4. Layout reminders (after repo hygiene refactors)

- **Core:** `specs/`, `compiler/`, `bootstrap/`, `gen/`, `conformance/`, `tests/`.
- **Non-core services & tooling:** `contrib/backend/`, `contrib/portable-claude-setup/`.
- **Vendored / datasets / upstream:** `external/` (e.g. OpenCode submodule, `external/kaggle/`).

---

## 5. Law Reference

The seven **Invariant Laws (L1–L8)** are defined in [`docs/T27-CONSTITUTION.md`](docs/T27-CONSTITUTION.md#2--invariant-laws-never-change-without-constitutional-amendment):

| Law | Name | Legacy alias | Summary |
|-----|------|-------------|---------|
| **L1** | TRACEABILITY | ISSUE-GATE | No code merged without `Closes #N` |
| **L2** | GENERATION | NO-HAND-EDIT-GEN | Files under `gen/` are generated; edit specs instead |
| **L3** | PURITY | SOUL-ASCII | Source files must be ASCII-only with English identifiers |
| **L4** | TESTABILITY | TDD-MANDATE | Every `.t27` spec must contain `test`/`invariant`/`bench` |
| **L5** | IDENTITY | PHI-IDENTITY | φ² = φ + 1; φ² + φ⁻² = 3; IEEE f64 checks use tolerance |
| **L6** | CEILING | TRINITY-SACRED | `FORMAT-SPEC-001.json` + `gf16.t27` are numeric SSOT |
| **L7** | UNITY | NO-NEW-SHELL | No new `*.sh` on critical path; use `tri`/`t27c` |

**Law Priority:** L1 > L2 > L3 > L4 > L5 > L6 > L7 > L8 (Asimov-style hierarchy)

---

## 6. Disk hygiene (обязательно)

1. Перед любой сборкой, генерацией chipdb или P&R выполнить:
   df -h /System/Volumes/Data
   Если свободно < 10 GB — остановиться и очистить место, не продолжать.
2. Удалять промежуточные файлы сразу после использования:
   .bba, .frames, .fasm, старые .bit (кроме текущего и ddr3_test.bit).
3. Не хранить больше одной копии chipdb (.bin). .bba удалять после сборки .bin.
   Текущий chipdb: `build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin` (SHA256: 4f45ff80add7a6e3afbfb7b2a912366cd8e5ff7b03fac065f18f76b157399d05, 60.8 MB, passes `nextpnr-xilinx --chipdb ... --test` with exit 0).
4. Не удалять: evidence/, acceptance_report.json, jtag*.log, uart*.log,
   текущий chipdb, исходники.
5. После каждого раунда записывать свободное место в лог:
   `echo "$(date '+%F %T') free=${free}GB" >> evidence/disk_log.txt`
6. При ENOSPC: прекратить запись, проверить целостность последних файлов
   (размер + shasum -a 256), и только потом продолжать.
7. Не запускать docker prune и не удалять каталоги вне ~/t27 без
   явного разрешения пользователя. Агенты не очищают системные кэши
   (`~/Library/Caches/*`, `~/.claude`, `~/.hermes`, `~/.npm`, `~/Library/pnpm`), 
   это делает владелец по мере необходимости (рекомендуется раз в неделю).

## 7. Cursor / automation

- Rule file: [`.cursor/rules/t27-ssot-math.mdc`](.cursor/rules/t27-ssot-math.mdc) — keep in sync with **SSOT-MATH** and this entry point.

---

**φ² + 1/φ² = 3 | TRINITY**

---

## 8. Milestones (GitHub — source of truth for roadmap status)

**Work through GitHub milestones, not ad-hoc status files.** All t27-lamb-labs work is tracked as milestones on GitHub:

**URL:** https://github.com/gHashTag/t27-lamb-labs/milestones

| Milestone | Number | Status | What it covers |
|---|---|---|---|
| M0 — Lab foundation | #1 | DONE | CI green (Run #11, all G1–G5 pass), repo synced (HEAD `f3e7efd`), B-ESTIMATE reporter on `.t27` (5/5 tests), 4 evidence JSON, docs complete, 43 BLOCKED specs classified as known issues, backup on VPS |
| M1 — Ternary numeric core | #2 | CORE_COMPLETE / COVERAGE_COMPLETE | t27c_lite compiles `.t27` → Verilog, G2 green, bit-exactness proven (117/117 dot27, 344/344 stream, 69/69 comb). **All 70 specs/ternary/ compile (0 failures)**, conformance pack passes (29/29 + 10/10 + 50/50 + 174/174). M1 complete. |
| M2 — Bit-exact hardware pipeline | #3 | PIPELINE_OPERATIONAL, CANONICAL_SET_4_OF_N_COMPLETE | yosys synth_xilinx (Artix-7) + iverilog simulation work for all 4 canonical designs. Bit-exact pre/post-synthesis verification complete for all designs with hashed evidence JSON. Canonical set defined: counter, fir4, dot27_top, comb_ternary_dot_top. |
| M3 — FPGA implementation | #4 | VIVADO_ELIMINATION_MODE / OPEN_SOURCE_END_TO_END_BUILD | Vivado-free stack works end-to-end. AX7203 XDC created. Vivado eliminated as dependency — Path A (open-source FPGA flow) viable via trinity-fpga (yosys + nextpnr-xilinx, 31 patches upstream, 72 cells proven on Artix-7 XC7A200T). nextpnr-xilinx xc7a200t: PARTIAL (prjxray DB has part). prjxray: FEASIBLE (xc7a200tfbg484-2 database exists). Hardware smoke scripts ready. Bitstream generation pending prjxray tool build. |
| M4 — Tapeout readiness | #5 | NOT_STARTED | Depends on M3 |
| M5 — Silicon-facing release | #6 | NOT_STARTED | Depends on M4 |

### How to update milestones

1. **Check current state:** `gh api repos/gHashTag/t27-lamb-labs/milestones`
2. **Update description (honest status):** `gh api -X PATCH repos/gHashTag/t27-lamb-labs/milestones/<N> -f description="..."`
3. **Never close without owner approval** — milestone state changes require explicit owner GO
4. **Link issues to milestones** when creating PRs: `gh issue edit <N> --milestone <title>`

### Milestone honesty rules

- **M0 = DONE** only when CI/evidence/documentation are stable and green
- **M1 = DONE** only when `.t27` → Verilog is complete, tested, and conformance-gated (conformance pack passes with one command)
- **M2 = DONE** only when every canonical design is bit-exact through synthesis and simulation, with hashed artifacts
- **M3 = DONE** only when board constraints + implementation path + hardware smoke evidence exist
- **No fake PASS.** No MEASURED without hardware. No bitstream claim without real artifact.
- **Vivado remains an external boundary** — blocked for bitstream/programming only; the Vivado-free stack (spec → t27c → Verilog → yosys → iverilog → evidence) works without it

---

## 9. Lamb Labs / T27 / FPGA Experience

This section documents the accumulated FPGA/T27 experience from the Lamb Labs collaboration.

### Board Detection
- Board: ALINX AX7203, Artix-7 XC7A200T
- JTAG busdev: 1:2
- IDCODE: 0x3636093

### yosys `read_verilog` Fix
- **Problem**: `sources.extend(tops.iter().cloned())` added top module name as file path, causing "File `VerifiedBenchBoards' not found" error
- **Fix 1**: Removed `sources.extend(tops.iter().cloned())` — `sources` now contains only actual .v file paths
- **Fix 2**: Added `hierarchy -top {top_name}` before `proc;` in yosys `-p` script
- Result: yosys stage passes (rc=0) after rebuild; JSON backend succeeds

### Resume Contract Verification
- Status: **NOT PROVEN**
- External Python harness (`external_harness/run_resume_contract.py`) completed verification
- `.t27` test functions contain only vacuous `assert true` assertions
- Cannot achieve PROVEN status with `.t27` tests alone
- Resume proof requires: model weights, Adam optimizer state, full RNG state (625 elements), step/epoch, exact loss trajectory
- `random.setstate()` requires full tuple state, not truncated slice (`rng_state[:7]` insufficient)
- Full RNG state: 625 elements required
- t27b API integration needed for PROVEN status

### DOOM Status
- M3 HDMI test pattern: complete/verify board evidence
- M4 DDR3 P&R: blocked without toolchain (no `nextpnr-xilinx` on macOS; requires Vivado, f4pfa Docker, or Linux CI)
- M7 playable DOOM: not achieved

### 8 Critical Lessons Summary
1. Never claim PROVEN from `assert true` patterns
2. Checkpoint save/load ≠ deterministic resume
3. Board detection ≠ implementation
4. XDC ≠ Place & Route
5. Do not mark DOOM complete without hardware evidence
6. Resume contract: NOT PROVEN status
7. Vacuous test invalidation — all files in `evidence/resume_vacuous/` marked INVALID
8. Known-good synthesis/board path
9. yosys `read_verilog` requires actual .v file paths, not module names

### Remote Remotes
- `lamb-labs` (gHashTag/t27-lamb-labs)
- `dmitrii-f-t27`
- `fork-dmitrii`
- Plus several others

### Preserved Evidence
- `evidence/resume_vacuous/` — files marked INVALID; must not be overwritten during repository sync
- README.md must show NOT PROVEN status

---

## 10. B1 Binary-Weight Track

B1 is a separate binary-weight track, complementary to the ternary TNF track. It
does not replace TNF.

### Purpose

Binary weights hardcoded into silicon, aligned with Lamb Labs' hardcoded-AI-model
thesis:

- weights: `-1` or `+1`
- storage: one bit per weight
- activations: int8 in the current kernel
- accumulator: int16 in the current kernel
- verification: bit-exact comparison with the Python golden model

### Current target

`b1/specs/b1_dot_product_256.t27` — 256 binary weights, int8 activations,
int16 accumulator, Icarus testbench, Python golden reference.

### Current status

| Component | Status |
|---|---|
| B1 weight format | PREPARED |
| B1 golden model | PASSED (`b1/golden/b1_reference.py`) |
| B1 `.t27` spec | PASSED (`b1/specs/b1_dot_product_256.t27` compiles) |
| B1 Verilog generation | PASSED (`t27c gen-verilog` → synthesizable RTL) |
| B1 Icarus conformance | PASSED, 4/4 |
| B1 FPGA synthesis | PREPARED |
| B1 PnR | BLOCKED |
| B1 own bitstream | BLOCKED |
| B1 board smoke | NOT_STARTED |

B1 is **SIMULATION_READY**, not **PROVEN**. No board-level evidence exists for B1.

## 11. Evidence vocabulary

| Status | Meaning |
|---|---|
| PREPARED | Artifact or plan exists, but is not independently verified |
| READY | Local checks pass, but hardware or external validation remains |
| PASSED | A defined test or conformance check passed |
| PROVEN | Reproducible evidence exists for the exact claimed boundary |
| ACHIEVED | End-to-end objective completed with durable evidence |
| BLOCKED | Work cannot continue without an external dependency or decision |
| NOT_STARTED | Work has not begun |

## 12. ChipDB / PnR blocker

**WORKING CHIPDB CONFIRMED (local)**: `build/fpga/openxc7/chipdb/xc7a200tfbg484-2.bin` (SHA256: `4f45ff80add7a6e3afbfb7b2a912366cd8e5ff7b03fac065f18f76b157399d05`, 60.8 MB) passes `nextpnr-xilinx --chipdb ... --test` with exit 0 (verified 2026-12-12).

**Separate artifact (stale, do not use)**: A 331 MB `.bin` produced by `bbasm` (hash: `3f05e8b4f9f9d4538f190d684b6cc38d62451f44f5a61c7e5262761ad4d96517`) from a 978 MB `.bba` (hash: `21b90d5d8e262ac3effd1fd0b72ffb050a25c0743f48eff86d289e17d7982b7e`) fails integrity validation:
- `chipdb --test` reports: `Assert wire==wire2` in `archcheck.cc:48`
- `nextpnr-xilinx` fails during packing with: `spec_bel != BelId()` in `pins.cc:669`
- Likely cause: version/patch mismatch between `bbaexport.py`, `bbasm`, and the installed `nextpnr-xilinx` build

Do not retry blind PnR runs with the 331 MB artifact until the chipdb integrity issue is resolved.

### Required unblock (for the 331 MB artifact)

1. A compatible `nextpnr-xilinx` build on `w3070`, with the same openXC7/prjxray database and patches used to generate the `.bba`.
2. A prebuilt Linux x86_64 `nextpnr-xilinx` binary compatible with the current `.bba` format.
3. A compiler toolchain on `w3070`: `gcc`, `g++`, `make`, and `cmake`.
4. A separate Linux build host with network access and enough disk space.

### Unblocked path (when available for 331 MB artifact)

```text
bbaexport -> .bba
bbasm -> valid .bin
chipdb --test -> PASS
nextpnr-xilinx -> PnR
fasm2frames -> frames
xc7frames2bit -> own .bit
```

**Current working flow**: Use the 60.8 MB working chipdb (SHA256: 4f45ff80...) for local PnR builds.

## 13. Non-negotiable rules (B1 / repository scope)

1. Never claim `PROVEN`, `PASSED`, or `ACHIEVED` without reproducible evidence.
2. Never overwrite or delete a live `dist`, chipdb, bitstream, or evidence artifact.
3. Never store secrets, tokens, private keys, or credential values in the repository.
4. Never modify unrelated projects sharing the same host.
5. Never present a generated bitstream as proof of a design-specific PnR flow.
6. Prefer additive changes: add a new block, module, target, or evidence file.
7. Keep ternary and B1 tracks separate; do not merge their evidence claims.
8. Run tests before committing compiler, RTL, spec, or evidence changes.
9. Record blockers with the exact failing command, error, artifact hash, and next action.
10. Do not deploy to production or program hardware without explicit owner approval.

## 14. Commit discipline

Use small, topic-scoped commits:

- `b1: add golden model and Icarus conformance`
- `b1: add .t27 spec and Verilog generation evidence`
- `docs: record chipdb integrity blocker`
- `chore: add MIT license`

Do not mix unrelated compiler, FPGA, documentation, and infrastructure changes
in one commit.

## 15. Owner gates

Explicit owner approval is required for:

- GitHub repository creation or push
- production deployment
- hardware programming
- changes to shared VPS configuration
- deletion or replacement of durable artifacts
- changes affecting other tenants or projects

---

## 16. Reporting rule — Hardware facts first

Before writing any status report, **read `HARDWARE_FACTS.md` and `acceptance_report.json`**. Values in these files have priority over memory or previous reports. Do not re-report stale states.

---

## 17. Mesh: координация агентов (2026-12-13)

### Сеть
- Узлы: mac, w3070 (win11-3070, WSL2), fornex. Связь только через Tailscale (MagicDNS), порты наружу не открывать.
- DSH слушает только 127.0.0.1. Доступ с других устройств только через SSH-туннель.

### Присутствие
- Каждый агент раз в минуту обновляет `mesh/agents/<имя>.t27`: узел, состояние (WORKING/IDLE/BLOCKED/DONE), текущая задача, причина блокировки, время последнего сигнала, возможности.
- Запись старше 5 минут = агент недоступен.

### Задачи
- Задача лежит в `mesh/tasks/<id>.t27`. Агент помечает её своим именем и делает push ДО начала работы. При конфликте уступает тот, кто запушил позже.
- Задачи с физическими действиями (прошивка SRAM, USB, кабели) содержат `requires_owner_go: true` и выполняются только после явного GO владельца.

### Факты
- В общий журнал пишется только результат команды с выводом и хешем (sha256sum, df, ls /dev/cu.*). Пересказ без вывода запрещён.
- Каждая запись: источник, время (из системных часов), статус «измерено» или «заявлено».
- Противоречие между файлами = статус UNRESOLVED в обоих, пока нет проверки.

### Секреты
- Токены DSH, ключи и пароли не пишутся ни в .t27, ни в отчёты, ни в чат. Токены маскируются в выводе.
- Вход на VPS только по ключу; root-вход отключается после проверки обычного пользователя.

### Запреты
- Не менять `master` напрямую: работа в ветке, слияние только после проверки владельцем.
- Не перезаписывать ChipDB и битстримы без бэкапа и слова владельца.


