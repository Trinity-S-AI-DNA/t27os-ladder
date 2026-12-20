# T27OS Ladder release Makefile.
# Цель: релиз поднимает все сервисы сам, с одной команды `make up`.
# Все сервисы слушают только на 127.0.0.1. Ключи читаются из
# ~/.t27-vault/llm.env (или из VAULT_ENV_PATH), никогда не пишутся в логи.
#
# Требуется owner GO перед запуском (AUTONOMY.md §9: install agent-cli).
# Ничего не коммитит, не пушит, не мержит без GO.

SHELL := /usr/bin/env bash
VAULT_ENV_PATH ?= ${HOME}/.t27-vault/llm.env
REPO_ROOT := $(shell pwd)

OPENTRACE_PORT := 4000
HEAD_PORT := 3133
WATCHDOG_PORT := 3135
LADDER_PORT := 3131

.PHONY: up down health check release-check release-check-local setup-opentrace npm-install help

help:
	@echo "T27OS Ladder release targets:"
	@echo "  make up           - поднять все сервисы (требует OpenTrace на :4000)"
	@echo "  make down         - остановить все сервисы"
	@echo "  make health       - проверить /health у каждого сервиса"
	@echo "  make release-check - приёмочный тест релиза (.t27 specs, vault, ladder-native)"
	@echo "  make release-check-local - приёмочный тест для локальной установки"
	@echo "  make setup-opentrace - проверить и запустить OpenTrace"
	@echo "  make npm-install - установить npm зависимости (opentrace)"
	@echo "  make help         - эта справка"

# --- Запуск всех сервисов ---

up: setup-opentrace release-check-local
	@echo "==> make up: запуск сервисов T27OS Ladder"
	@bash scripts/up.sh $(VAULT_ENV_PATH)

setup-opentrace:
	@echo "==> setup-opentrace: проверка и запуск OpenTrace"
	@bash scripts/setup-opentrace.sh

release-check-local:
	@echo "==> release-check-local: приёмочный тест для локальной установки"
	@if ! curl -s -f "http://127.0.0.1:$(OPENTRACE_PORT)/" >/dev/null 2>&1; then \
		echo "ERROR: OpenTrace not responding on port $(OPENTRACE_PORT)"; \
		echo "Run: make setup-opentrace"; \
		exit 1; \
	fi
	@echo "✓ OpenTrace responding on port $(OPENTRACE_PORT)"
	@bash scripts/release-check.sh $(VAULT_ENV_PATH)

release-check: scripts/release-check.sh
	@echo "==> release-check: приёмочный тест релиза"
	@bash scripts/release-check.sh $(VAULT_ENV_PATH)

npm-install:
	@echo "==> npm-install: установка npm зависимостей"
	@npm install

down:
	@echo "==> make down: остановка сервисов T27OS Ladder"
	@bash scripts/down.sh

health:
	@echo "==> make health: проверка /health"
	@bash scripts/health-check.sh $(VAULT_ENV_PATH)
