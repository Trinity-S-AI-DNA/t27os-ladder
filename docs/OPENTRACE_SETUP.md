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

### 1. Установить OpenTrace CLI (Rust, не Node.js)

OpenTrace написан на Rust. Установить через `cargo`:

```bash
# Установить Rust, если ещё нет
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/bin/env"
cargo --version

# Клонировать и собрать OpenTrace из Trinity-S-AI-DNA/t27
git clone --depth=50 https://github.com/Trinity-S-AI-DNA/t27.git ~/t27c-build/t27-src
cd ~/t27c-build/t27-src
cargo build --release --locked -p opentrace

# Бинарник будет в target/release/trace
export PATH="$HOME/t27c-build/t27-src/target/release:$PATH"
trace --help
```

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

```bash
# Прокси на :4000
trace start

# Дашборд на :8080 (читает trace.db, не проксирует)
trace serve
```

Оба процесса можно оформить как `systemd --user` (fornex) или `launchd` (Mac).
Пример unit-файла для fornex ниже.

### 4. Проверить

```bash
curl -s -m 3 http://127.0.0.1:4000/_trace/api/health
curl -s -m 3 -o /dev/null -w "%{http_code}\n" http://127.0.0.1:8080/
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
