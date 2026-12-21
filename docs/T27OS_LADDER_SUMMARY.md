# T27OS Ladder — сводка работ (2026-12-20)

## Что сделано

### 1. Диагностика и исправление ладдера (3131/3133/3134)

| Проблема | Решение | Статус |
|----------|---------|--------|
| `concurrency = 4` — все слоты застревали на медленных вызовах | Увеличено до `REALLM_CONCURRENCY=16` через launchd | ✅ |
| `RETRY_BASE_MS`/`RETRY_CAP_MS` не объявлены — `ReferenceError` при 429 | Добавлены константы (2с база, 30с потолок) | ✅ |
| `execFileSync` не импортирован — ключи не читались из Keychain | Добавлен импорт `execFileSync` + `fs` | ✅ |
| `readKey` молча глотал ошибки Keychain | Добавлено логирование причины (без значения ключа) | ✅ |
| `readKey` использовал `require('fs')` в ESM — не работает | Заменено на статический импорт `fs` | ✅ |
| `forwardToFallback` использовал `keepAlive: true` — `ECONNRESET` | Изменено на `keepAlive: false` | ✅ |
| Серверная сторона keep-alive 5с — клиент закрывал раньше | `server.keepAliveTimeout = 65000` | ✅ |
| `undici keepAliveMaxTimeout 10s` — сокет умирал посреди ответа | Увеличено до `60000` | ✅ |
| `ReferenceError: res is not defined` в `tryProvider` | Исправлено на пустой обработчик | ✅ |
| `try/finally` без `catch` — процесс умирал на отказе fallback | Добавлен `catch` с одним повтором на свежем соединении | ✅ |
| `inFlight` утекал при busy-проверке | `inFlight--` перед `forwardToFallback` | ✅ |
| `acquireLadderNativeSlot()` rejection не ловился | `try/catch` вокруг получения слота | ✅ |

### 2. Спека `agent-provider-chain.t27`

Создана в `specs/provider/agent-provider-chain.t27`:

| Раздел | Содержание |
|--------|------------|
| Константы | `KEY_POOL_SIZE = 8`, `KEY_RATE_LIMIT_SAFE_PER_MIN = 35`, `KEY_COOLDOWN_ON_429_MS = 60000`, `KEY_MIN_INTERVAL_MS = 1714` |
| Типы | `KeyState`, `KeyRecord`, `BreakerRecord`, `ChainResult` |
| Функции ротации ключей | `key_select_next`, `key_record_429`, `key_record_success`, `key_reset_minute_counters` |
| Функции цепочки | `breaker_is_open`, `breaker_record_failure`, `breaker_record_success`, `chain_handle_429`, `chain_handle_503_queue_unavailable`, `chain_handle_permanent_failure`, `chain_handle_success` |
| Функции in-flight | `chain_is_at_capacity`, `chain_inflight_inc`, `chain_inflight_dec` |
| Функции слотов ладдера | `ladder_slot_acquire_now`, `ladder_slot_enqueue`, `ladder_slot_grant`, `ladder_slot_release` |
| Тесты | 8 тестов (включая 5 новых для ключей) |
| Инварианты | 4 инварианта (in-flight, breaker, ключи) |
| Бенчмарки | 2 бенчмарка (breaker_check, inflight, key_select_next) |

### 3. Ключи NVIDIA (все 8 живые, проверены через API)

| Аккаунт | Последние 4 | SHA-256 (первые 12) | Источник |
|---------|-------------|---------------------|----------|
| `nvidia` | `-4dN` | `b708c03eb648` | Keychain Mac |
| `nvidia-1` | `rUA2` | `f718602aca38` | t27-vps |
| `nvidia-2` | `5N9k` | `27605c0089bf` | t27-vps |
| `nvidia-3` | `RKjP` | `e6cd699324d7` | t27-vps |
| `nvidia-4` | `yVZL` | `e0b13e80a2d4` | llm.env |
| `nvidia-5` | `DndO` | `736ad49e9ad7` | llm.env |
| `nvidia-6` | `S0Dr` | `b1083d396aa9` | llm.env (новый) |
| `nvidia-7` | `gClv` | `c5354425881f` | llm.env (новый) |

### 4. PR и коммиты

| Репозиторий | PR | Статус |
|-------------|----|--------|
| `t27os-ladder` #13 | §10 в AGENTS.md + specs/provider/agent-provider-chain.t27 | Замержен в main |
| `t27-ecsm-core` #6 | §10 в AGENTS.md | Замержен в main |
| `t27-agents-harness` #5 | §10 в AGENTS.md | Замержен в main |
| `t27` #14452 | §7 в AGENTS.md | Закрыт (не тот репозиторий) |

### 5. Что требует дальнейших действий

| Задача | Статус | Требуется |
|--------|--------|-----------|
| Сборка `t27c` на fornex | GO дан | Выполнить на fornex (см. docs/T27C_BUILD_FORNEX.md) |
| Генерация `.logic.ts` из specs/provider/agent-provider-chain.t27 | Не начато | После сборки t27c |
| Подключение `.logic.ts` в адаптер `ladder-reallm.mjs` | Не начато | После генерации .logic.ts |
| Прогон `check-t27-specs.mjs` | Не начато | После подключения .logic.ts |
| Откат коммита `9af027b` в `t27os-ladder` | revert коммит `8be21d4` создан локально | Открыть revert-PR, слить после ревью |
| Защита `main` в GitHub | Не включена | Включить require PR + Include administrators |
| Проверка `~/.t27-vault` на fornex | Скопировано, права не проверены | SSH на fornex временно недоступен |
| Таблица `users` бота | Не проверена | Нет доступа к боевой БД |

### 6. Файлы документации

| Файл | Содержание |
|------|------------|
| `docs/NVIDIA_KEY_POOL.md` | Описание пула из 8 ключей, правила, условия использования |
| `docs/LADDER_DIAGNOSTICS.md` | Диагностика портов 3131/3133/3134/3080, /health, логи, 503 |
| `docs/T27C_BUILD_FORNEX.md` | Инструкция по сборке t27c на fornex |
| `docs/T27OS_LADDER_SUMMARY.md` | Эта сводка работ |
