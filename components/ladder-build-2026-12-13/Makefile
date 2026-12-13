# t27-lamb-labs — one-command DX over the lab's acceptance gates.
#
# Every target is host-verifiable (iverilog/yosys/python3/t27c on PATH).
# Board-side work (Vivado Tcl, Kria probes) stays manual by design: see EXECUTE_NOW.md.
# Targets never write inside the tracked tree (logs go to /tmp, synth outputs to a
# /tmp stack root) so `make regress` G5 tree-drift stays meaningful.

SHELL := /bin/bash
DATE := $(shell date +%Y%m%d_%H%M%S)
STACK_TMP := /tmp/fpga_stack_$(DATE)

.PHONY: help regress verilog conformance verify test-reports stack-synth stack-bestimate fpga-open-all b1-check clean

help:
	@echo "make regress       - all 5 acceptance gates G1-G5 (log -> /tmp, verdict tail)"
	@echo "make verilog       - t27c_lite.py: .t27 spec -> Verilog, bit-exact, yosys clean"
	@echo "make conformance   - conformance pack (Tier A RTL, Tier B golden, Tier B2 dot27)"
	@echo "make verify        - portfolio acceptance rules (verify_portfolio.py)"
	@echo "make test-reports  - t27c test-report over every specs/**/*.t27"
	@echo "make stack-synth   - yosys synth_xilinx over fpga/stack rtl (counter, fir4) in /tmp"
	@echo "make stack-bestimate - bit-estimate over stack results (commit with manifest refresh)"
	@echo "make fpga-open-all - full open-source FPGA pipeline (.t27 -> yosys -> nextpnr -> fasm -> bitstream -> manifest). /tmp stack root; evidence + manifest updated"
	@echo "make b1-check      - B1 one-command reproduction: golden model + spec check + Verilog gen + Icarus conformance"
	@echo "make clean         - remove /tmp scratch roots created by this Makefile"

regress:
	OUT=/tmp/regress_$(DATE).log bash scripts/regress_all.sh
	@echo "--- verdict ---"
	@grep -E "G[0-9]+: (PASS|FAIL)|REGRESSION" /tmp/regress_$(DATE).log

verilog:
	python3 t27c_lite.py

conformance:
	python3 conformance/run_conformance.py

verify:
	python3 scripts/verify_portfolio.py

test-reports:
	@set -euo pipefail; fail=0; n=0; \\
	while IFS= read -r -d '' f; do n=$$((n+1)); \\
	  if ! timeout 90 t27c test-report "$$f" >/tmp/t27c_report_$$(basename $$f).log 2>&1; then \\
	    fail=$$((fail+1)); echo "FAIL ($$?) $$f"; else \\
	    echo "PASS $$f"; fi; \\
	done < <(find specs -name '*.t27' -print0); \\
	echo "test-reports: $$((n-fail))/$$n specs green"; [ $$fail -eq 0 ]

stack-synth:
	@rm -rf $(STACK_TMP) && mkdir -p $(STACK_TMP)
	@cp -r fpga/stack/rtl fpga/stack/scripts $(STACK_TMP)/
	@bash fpga/stack/scripts/run_stack.sh $(STACK_TMP) $(CURDIR)/fpga/stack/rtl/counter.v counter
	@bash fpga/stack/scripts/run_stack.sh $(STACK_TMP) $(CURDIR)/fpga/stack/rtl/fir4.v fir4
	@echo "results in $(STACK_TMP)/results (untracked scratch, not repo evidence)"

stack-bestimate:
	t27c gen specs/fpga/bestimate_stat.t27 > /tmp/bestimate_stat.zig
	zig build-exe /tmp/bestimate_stat.zig -lc -femit-bin=/tmp/bestimate_stat
	@for f in fpga/stack/results/*.stat; do \\
	  /tmp/bestimate_stat < "$$f" > "$${f%.stat}.bestimate.json"; \\
	  echo "$$f -> $$(cat $${f%.stat}.bestimate.json)"; \\
	done
	@echo "evidence updated in fpga/stack/results/ (commit with manifest refresh)"

fpga-open-all:
	bash scripts/fpga_open_all.sh

b1-check:
	@set -euo pipefail; \
	echo "=== B1 dot-product golden model self-test ==="; \
	python3 b1/golden/b1_reference.py --selftest; \
	echo "=== B1 dot-product t27c spec check ==="; \
	t27c check b1/specs/b1_dot_product_256.t27; \
	echo "=== B1 dot-product Verilog generation ==="; \
	mkdir -p /tmp/b1_check; \
	t27c gen-verilog b1/specs/b1_dot_product_256.t27 > /tmp/b1_check/b1_dot_product_256.sv; \
	echo "=== B1 dot-product Icarus conformance ==="; \
	iverilog -g2012 -o /tmp/b1_check/b1_test /tmp/b1_check/b1_dot_product_256.sv b1/tests/test_b1_dot_product.v; \
	vvp /tmp/b1_check/b1_test; \
	echo "=== B1 matvec golden model self-test ==="; \
	python3 b1/golden/b1_matvec_reference.py --selftest; \
	echo "=== B1 matvec t27c spec check ==="; \
	t27c check b1/specs/b1_matvec_256x64.t27; \
	echo "=== B1 matvec Icarus conformance ==="; \
	iverilog -g2012 -o /tmp/b1_check/b1_matvec_test b1/rtl/dot64.v b1/rtl/b1_matvec_256x64.v b1/tests/test_b1_matvec.v; \
	vvp /tmp/b1_check/b1_matvec_test; \
	echo "=== B1 linear golden model self-test ==="; \
	python3 b1/golden/b1_linear_reference.py --selftest; \
	echo "=== B1 linear t27c spec check ==="; \
	t27c check b1/specs/b1_linear_32x64.t27; \
	echo "=== B1 linear Icarus conformance ==="; \
	iverilog -g2012 -o /tmp/b1_check/b1_linear_test b1/rtl/dot64.v b1/rtl/b1_linear_32x64.v b1/tests/test_b1_linear.v; \
	vvp /tmp/b1_check/b1_linear_test; \
	echo "=== B1 classifier golden model self-test ==="; \
	python3 b1/golden/b1_classifier_reference.py --selftest; \
	echo "=== B1 classifier t27c spec check ==="; \
	t27c check b1/specs/b1_classifier_64_32_8.t27; \
	echo "=== B1 classifier Icarus conformance ==="; \
	iverilog -g2012 -o /tmp/b1_check/b1_classifier_test b1/rtl/dot64.v b1/rtl/dot32.v b1/rtl/b1_linear_32x64.v b1/rtl/b1_classifier_64_32_8.v b1/tests/test_b1_classifier.v; \
	vvp /tmp/b1_check/b1_classifier_test; \
	echo "=== B1 CHECK COMPLETE ===";

clean:
	rm -rf /tmp/fpga_stack_* /tmp/regress_*.log /tmp/t27c_report_*.log
