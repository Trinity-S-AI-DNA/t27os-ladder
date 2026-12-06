# Makefile for T27Lagger
# Usage: make -f .t27os/t27-lagger.mk {start|stop|status|logs|test}

LAGGER_DIR = $(HOME)/.t27os
LAGGER_LOG = $(LAGGER_DIR)/t27-lagger.log
LAGGER_PID = $(LAGGER_DIR)/t27-lagger.pid
LAGGER_PORT = 3132

.PHONY: start stop status logs test monitor clean

## start: Запустить T27Lagger
start:
	@echo "Starting T27Lagger on port $(LAGGER_PORT)..."
	@if [ -f "$(LAGGER_PID)" ] && kill -0 $$(cat "$(LAGGER_PID)") 2>/dev/null; then \
		echo "T27Lagger already running with PID $$(cat "$(LAGGER_PID)")"; \
		exit 1; \
	fi
	nohup node $(LAGGER_DIR)/bin/t27-lagger.mjs > $(LAGGER_LOG) 2>&1 &
	@echo $$! > $(LAGGER_PID)
	@sleep 1
	@if kill -0 $$(cat "$(LAGGER_PID)") 2>/dev/null; then \
		echo "T27Lagger started with PID $$(cat "$(LAGGER_PID)")"; \
	else \
		echo "Failed to start T27Lagger. Check $(LAGGER_LOG)"; \
		exit 1; \
	fi

## stop: Остановить T27Lagger
stop:
	@if [ -f "$(LAGGER_PID)" ]; then \
		if kill -0 $$(cat "$(LAGGER_PID)") 2>/dev/null; then \
			kill $$(cat "$(LAGGER_PID)"); \
			echo "T27Lagger stopped"; \
		else \
			echo "T27Lagger was not running"; \
		fi; \
		rm -f "$(LAGGER_PID)"; \
	else \
		echo "No PID file found"; \
	fi

## status: Проверить статус T27Lagger
status:
	@if [ -f "$(LAGGER_PID)" ] && kill -0 $$(cat "$(LAGGER_PID)") 2>/dev/null; then \
		echo "✓ T27Lagger is running (PID $$(cat "$(LAGGER_PID)"), port $(LAGGER_PORT))"; \
		curl -s http://127.0.0.1:$(LAGGER_PORT)/health | head -100; \
	else \
		echo "✗ T27Lagger is not running"; \
	fi

## logs: Показать логи T27Lagger
logs:
	@if [ -f "$(LAGGER_LOG)" ]; then \
		tail -50 "$(LAGGER_LOG)"; \
	else \
		echo "No log file found"; \
	fi

## monitor: Мониторинг активных задач
monitor:
	@echo "=== T27OS Active Task Monitor ==="
	@echo "Current time: $$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
	@echo ""
	@echo "--- Ladder status ---"
	@curl -s http://127.0.0.1:3131/health 2>/dev/null || echo "ladder not responding"
	@echo ""
	@echo "--- Lagger status ---"
	@curl -s http://127.0.0.1:$(LAGGER_PORT)/health 2>/dev/null || echo "lagger not responding"
	@echo ""
	@echo "--- Recent ladder activity ---"
	@tail -10 "$(LAGGER_DIR)/ladder.log" 2>/dev/null || echo "No ladder.log"
	@echo ""
	@echo "--- Recent lagger activity ---"
	@tail -10 "$(LAGGER_LOG)" 2>/dev/null || echo "No t27-lagger.log"

## test: Тестировать T27Lagger
test:
	@echo "Testing T27Lagger endpoints..."
	@curl -s http://127.0.0.1:$(LAGGER_PORT)/health | head -20
	@echo ""
	@curl -s http://127.0.0.1:$(LAGGER_PORT)/v1/models | head -20

## cost-analysis: Проанализировать расходы моделей
cost-analysis:
	@echo "=== Model Cost Analysis ==="
	@echo "Free models (always preferred):"
	@echo "  - glm-5.3-flash (z.ai pool): \$0.00"
	@echo "  - glm-4.7-flash (z.ai pool): \$0.00"
	@echo "  - glm-4.5-flash (z.ai pool): \$0.00"
	@echo "  - gemma4:31b-cloud (ollama): \$0.00"
	@echo ""
	@echo "Paid models (only when free fail):"
	@echo "  - deepseek-chat: \$0.00027 input, \$0.0011 output per 1K tokens"
	@echo "  - openrouter: varies by model"

## compare: Сравнить ladder vs lagger
compare:
	@echo "=== Ladder vs Lagger Comparison ==="
	@echo "Current ladder rungs: 3 (z.ai, ollama, deepseek)"
	@echo "  - Issue: deepseek is tried second, costs money when free options fail"
	@echo ""
	@echo "T27Lagger rungs: 2 (free-first, paid-fallback)"
	@echo "  - Free models: z.ai pool, ollama"
	@echo "  - Paid model: deepseek-chat (only when free fails)"
	@echo ""
	@echo "Recommendation: Replace ladder.mjs with t27-lagger.mjs"

## help: Show this help
help:
	@echo "T27Lagger - Cost-optimized model router"
	@echo "Usage: make -f .t27os/t27-lagger.mk {start|stop|status|logs|monitor|test}"
	@echo ""
	@grep '^##' $(MAKEFILE_LIST) | sed 's/:.*//;s/^/  /'