# Диагностика ладдера (3131/3133/3134)

## Цепочка портов

| Порт | Сервис | Назначение |
|------|--------|------------|
| 3131 | `ladder-native` | Основной ладдер (macOS arm64 бинарник) |
| 3133 | `ladder-reallm` | Голова ладдера: NVIDIA → Zen → RealLM, fallback на 3134 |
| 3134 | `ladder-buffer` | Буфер очереди запросов к ladder-native |
| 3080 | DSH web | Веб-интерфейс DSH (не экспортирует `/health`) |

## Быстрая проверка (выполнять на Mac)

```bash
# 1. Проверить слушающие порты
lsof -nP -iTCP -sTCP:LISTEN | grep -E '3131|3133|3134|3080'

# 2. Проверить /health на голове ладдера
curl -s -m 3 http://127.0.0.1:3133/health

# 3. Проверить /health на буфере
curl -s -m 3 http://127.0.0.1:3134/health

# 4. Проверить /health на основном ладдере
curl -s -m 3 http://127.0.0.1:3131/health

# 5. Тестовый запрос через голову ладдера
curl -s -m 15 -o /dev/null -w "%{http_code}\n" -X POST http://127.0.0.1:3133/v1/chat/completions \
  -H 'content-type: application/json' \
  -d '{"model":"auto","messages":[{"role":"user","content":"ping"}],"max_tokens":1}'
```

## Что означают поля в `/health` (3133)

| Поле | Значение | Тревога если |
|------|----------|--------------|
| `ok` | Сервис запущен | `false` или отсутствует |
| `inFlight` | Количество запросов в обработке | Равно или близко к `concurrency` (16) при отсутствии запросов — утечка |
| `concurrency` | Максимум параллельных запросов | Должен быть 16 (был 4 до исправления) |
| `breaker.*.openUntil` | Время окончания охлаждения провайдера | Не `null` — провайдер в охлаждении |
| `stats.accepted` | Всего принято запросов | Растёт при нагрузке |
| `stats.refused` | Всего отказов | Растёт — проблемы с провайдерами |
| `stats.fallbacks` | Переходы в буфер | Растёт — прямые провайдеры отказывают |
| `uptimeMs` | Время работы с последнего перезапуска | Малое значение — недавний перезапуск |

## Диагностика 503 queue_unavailable

503 означает, что буфер (:3134) или ladder-native (:3131) не могут принять запрос. Причины:

1. **Нижние ступени не отвечают:** `:3134` или `:3131` не запущены.
2. **Залипший счётчик `inFlight`:** счётчик ушёл в отрицательные значения или застрял на максимуме. Исправлено в спеке `agent-provider-chain.t27` (строгое увеличение/уменьшение).
3. **Недавний перезапуск:** процесс поднялся без ключей из Keychain или без нижних ступеней.

## Логи ладдера (взять из plist)

```bash
# Найти путь к логам из plist
cat ~/Library/LaunchAgents/ai.t27.ladder-reallm.plist | grep -E 'StandardOutPath|StandardErrorPath'

# Последние строки лога головы ладдера
tail -50 ~/.t27os/ladder-reallm.log

# Последние строки лога буфера
tail -50 ~/.t27os/ladder-buffer.log

# Последние строки лога основного ладдера
tail -50 ~/.t27os/ladder.log
```

## Перезапуск ладдера (только после диагностики)

```bash
# Остановить
launchctl bootout gui/$(id -u)/ai.t27.ladder-reallm

# Запустить
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder-reallm.plist

# Проверить
curl -s -m 3 http://127.0.0.1:3133/health
```

## Правило для 503 (в спеке)

Функция `chain_handle_503_queue_unavailable()` в `specs/provider/agent-provider-chain.t27`:
- Немедленный переход к следующему провайдеру
- Без ожидания (no backoff)
- Без изменения breaker (soft fail для раунда)
- Не повторять ту же ступень
