# OpenTrace — установка и запуск на любом хосте

OpenTrace — локальная прокси-надстройка над LLM-вызовами. Захватывает каждый запрос
(провайдер, модель, статус, latency, TTFB, тела) в SQLite-базу и открывает
веб-дашборд на `:8080`. Прокси-порт `:4000`, upstream задаётся конфигом.

## Зачем

- Веб-дашборд `http://localhost:8080/` показывает все вызовы агентов с
  колонками: провайдер, модель, агент (`agent_name`), статус, latency, TTFB.
- Без OpenTrace нельзя увидеть, какие вызовы делает opencode, DSH и другие
  агенты — они ходят напрямую к провайдерам мимо любого наблюдения.
- В `t27os-ladder` интегрирован с головой ладдера (:3133): каждый вызов через
  голову записывается в трейс-БД функцией `sendTraceEvent` (provider, model,
  status, latency, `agent_name` из заголовка `x-trace-agent`).

## Архитектура на Mac (как сейчас работает)

```
DSH / opencode / agents
   │
   ├── t27-ladder provider → :3133 (ladder-reallm head)
   │      ├── nvidia → direct (traced via sendTraceEvent)
   │      ├── zen    → direct (traced via sendTraceEvent)
   │      └── reallm → :4000 (OpenTrace proxy, traced by proxy)
   │
   └── fallback → :3134 (ladder-buffer) → :3131 (ladder-native)
                                            └── zai rung (traced via ladder log)

OpenTrace proxy: :4000 → upstream (reallm.reactotron.ru)
OpenTrace dashboard: :8080 → reads ~/.trace/trace.db
```

## Установка на новый хост (fornex / VPS / другой Mac)

### 1. Получить нативный бинарник OpenTrace (Rust, не Node.js)

OpenTrace — это Rust-проект `jmamda/OpenTrace` (бинарник `trace`): самодостаточный
исполняемый файл, **Mach-O на macOS и ELF на Linux**. Node.js для работы не нужен
(в более ранней версии этого документа была ошибка про сборку из
`Trinity-S-AI-DNA/t27` — это неверно; источник — `jmamda/OpenTrace`). Бинарник
архитектурно-зависим и в git **не коммитится**: положите его в
`servers/opentrace/trace` на каждом хосте.

Варианты получения (node/cargo нужны один раз, чтобы скачать/собрать; в рантайме
бинарник работает автономно, без node):

```bash
# A) платформенный npm-пакет — под архитектуру хоста:
#    macOS arm64  @opentraceai/trace-darwin-arm64
#    Linux x86_64 @opentraceai/trace-linux-x64
#    Linux arm64  @opentraceai/trace-linux-arm64
#    macOS Intel  @opentraceai/trace-darwin-x64
npm pack @opentraceai/trace-linux-x64        # <- заменить под архитектуру хоста
tar -xzf opentraceai-trace-linux-x64-*.tgz
mkdir -p servers/opentrace
cp package/bin/trace servers/opentrace/trace && chmod +x servers/opentrace/trace

# B) готовый файл из релизов: https://github.com/jmamda/OpenTrace/releases
# C) собрать из исходников без Node: cargo build --release в jmamda/OpenTrace

# Проверка автономности (ожидается Mach-O или ELF; node не требуется):
file servers/opentrace/trace
shasum -a 256 servers/opentrace/trace        # Linux: sha256sum
env -i ./servers/opentrace/trace --help
```

Запуск — через `scripts/setup-opentrace.sh`: он стартует `servers/opentrace/trace`
напрямую через launchd (macOS) или systemd --user (Linux), без node/npm в рантайме.

### 2. Написать конфиг

Файл `~/.config/trace/config.toml`:

```toml
[start]
  port         = 4000
  upstream     = "https://reallm.reactotron.ru"   # или другой upstream
  db_path      = "~/.trace/trace.db"
  retention_days = 90

# Опциональные маршруты по префиксу пути (для разных провайдеров через один порт)
# [routes]
#   "/v1/nvidia" = "https://integrate.api.nvidia.com/v1"
#   "/v1/zen"    = "https://opencode.ai/zen/v1"

[serve]
  port = 8080
```

### 3. Запустить прокси и дашборд

Штатный путь — `scripts/setup-opentrace.sh` из корня репозитория: он пишет конфиг
(если нет), создаёт launchd-агенты (macOS) или systemd --user юниты (Linux),
стартует `servers/opentrace/trace` напрямую и проверяет :4000/:8080 через
lsof+curl. В рантайме node/npm не используются.

Вручную (если автозапуск не нужен):

```bash
./servers/opentrace/trace start    # прокси на :4000
./servers/opentrace/trace serve    # дашборд на :8080 (читает trace.db, не проксирует)
```

### 4. Проверить

```bash
# порт слушает
lsof -nP -iTCP:4000 -sTCP:LISTEN            # Linux: ss -ltn | grep :4000
# прокси отвечает: 401 = поднят и ждёт auth, 000 = не поднят
curl -s -m 3 -o /dev/null -w "%{http_code}\n" http://127.0.0.1:4000/v1/models
curl -s -m 3 -o /dev/null -w "%{http_code}\n" http://127.0.0.1:8080/
```

### Другой хост / VPS (без репозитория)

На хосте без чекаута репозитория (например, fornex) бинарник кладут в
`~/.local/bin/trace`, а юниты systemd --user ссылаются на него по `%h/.local/bin/trace`
(пример ниже). Берите **тот же платформенный бинарник, что и для этой ОС/архитектуры**
(Linux x86_64 → `@opentraceai/trace-linux-x64`), а не копию с Mac. Если порт дашборда
(8080) занят другим сервисом (на fornex его держит nginx), поменяйте `[serve] port`
в конфиге — например, на 8081.

## Контрольные суммы бинарников (v0.3.8)

Проверяйте скачанный/перенесённый бинарник по этим хешам (схема как с
`ladder-native` — файл из проверенного источника, а не копия из чата):

| Платформа   | Пакет                              | SHA-256 |
|-------------|------------------------------------|---------|
| macOS arm64 | `@opentraceai/trace-darwin-arm64`  | `bb5dfb7bcada97af7b1e8b00333139fc717f33f4e72d37bc5dd1b4856b14f1e6` |
| Linux x86_64| `@opentraceai/trace-linux-x64`     | `d1a7b7d989fa40ff176e9f9aa94f5982a85c75b2c53028031456394437950944` |

```bash
shasum -a 256 servers/opentrace/trace    # macOS
sha256sum ~/.local/bin/trace             # Linux
```

## Как направить клиентов через OpenTrace

### DSH / клиенты ладдера

DSH уже ходит через голову ладдера (:3133), которая сама пишет события в трейс-БД.
Клиенту достаточно добавить заголовок `x-trace-agent: <имя агента>`:

```
x-trace-agent: dsh
x-trace-agent: opencode
x-trace-agent: hermes
```

В `~/.config/opencode/opencode.json` для провайдера:

```json
{
  "provider": {
    "t27-ladder": {
      "options": {
        "baseURL": "http://127.0.0.1:3133/v1",
        "headers": { "x-trace-agent": "opencode" }
      }
    }
  }
}
```

### Прямые вызовы провайдеров (мимо ладдера)

Если агент вызывает провайдера напрямую, направьте его на OpenTrace `:4000`
и задайте заголовок. OpenTrace запишет вызов и перенаправит на upstream.

Для OpenAI-совместимого провайдера:

```
baseURL: http://127.0.0.1:4000/v1
Authorization: Bearer <ключ провайдера>
x-trace-agent: <имя агента>
```

## Ограничения

- Маршруты `/v1/nvidia` и `/v1/zen` в релизном бинарнике OpenTrace (0.3.8)
  не работают — измерено 2026-12-20, `GET /v1/nvidia/models` → 404.
  Используйте bare `/v1` с одним upstream или отдельные экземпляры на других портах.
- Подписка/OAuth (`/connect`) не поддерживает подмену `baseURL` — такие вызовы
  не попадут в трейс.
- Сеть: `PrivateNetwork=yes` в sandbox без CAP_NET_ADMIN не проверен.
  Сетевая изоляция пока на уровне файрвола/белого списка, не внутри песочницы.

## systemd --user unit для fornex

Файл `~/.config/systemd/user/opentrace.service`:

```ini
[Unit]
Description=OpenTrace LLM proxy :4000
After=network.target

[Service]
Type=simple
ExecStart=%h/.local/bin/trace start
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=default.target
```

Файл `~/.config/systemd/user/opentrace-ui.service`:

```ini
[Unit]
Description=OpenTrace dashboard :8080
After=opentrace.service

[Service]
Type=simple
ExecStart=%h/.local/bin/trace serve
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
```

Включить:

```bash
systemctl --user daemon-reload
systemctl --user enable --now opentrace.service opentrace-ui.service
systemctl --user status opentrace.service
```

## Проверка, что всё видно

1. Сделать один запрос через opencode или DSH.
2. Найти строку в OpenTrace:
   ```bash
   trace query | head -10
   ```
3. Сравнить число запросов клиента и записей за минуту.
4. Проверить колонку `agent` — там должно быть имя агента из `x-trace-agent`,
   а не дефолтное `DSH`.

## Файлы

| Путь | Назначение |
|------|------------|
| `~/.trace/trace.db` | SQLite база захваченных вызовов |
| `~/.config/trace/config.toml` | Конфиг прокси (порт, upstream, маршруты) |
| `~/.config/opencode/opencode.json` | Конфиг opencode (провайдеры, baseURL, заголовки) |
| `~/.dsh/profiles/web/cordis.patch.yml` | DSH провайдеры (t27-ladder → :3133) |
