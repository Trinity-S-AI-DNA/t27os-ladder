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

## Архитектура на Mac (с 2026-12-22: фронт-прокси)

```
DSH / opencode / agents
   │
   └── t27-ladder / auto provider → :4000 (OpenTrace proxy, полный трейс)
          │
          └── upstream: ladder-reallm head :3133
                 ├── nvidia → direct (sendTraceEvent → trace.db)
                 ├── zen    → direct (sendTraceEvent)
                 ├── reallm → https://reallm.reactotron.ru (direct, с 2026-12-22)
                 └── fallback → :3134 (ladder-buffer) → :3131 (ladder-native)

OpenTrace proxy: :4000 → upstream http://127.0.0.1:3133
OpenTrace dashboard: :8080 → reads ~/.trace/trace.db
```

**Инвариант против петли:** прокси `:4000` указывает на голову ладдера `:3133`,
поэтому ни один ранг головы не имеет права ссылаться обратно на `:4000`.
До 2026-12-22 ранг reallm ходил через `:4000` (REALLM_URL в
`~/.t27os/bin/ladder-reallm.mjs`); при перевороте прокси «лицом к агентам» это
стало бы бесконечным циклом, поэтому REALLM_URL переведён на прямой
`https://reallm.reactotron.ru/v1/chat/completions`.

Атрибуция агентов: OpenTrace поглощает заголовок `x-trace-agent` и **не**
пересылает его upstream, поэтому в строках самого прокси (`uuid`-id) стоит
реальный агент (`dsh`, `opencode`, …), а в `evt-`-строках головы ладдера —
её локальный дефолт. Источник атрибуции — строки прокси.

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
  bind         = "127.0.0.1"
  upstream     = "http://127.0.0.1:3133"   # фронт-прокси → голова ладдера
  retention_days = 30                       # диск Mac тесен; на VPS тоже 30
  redact_fields  = ["messages"]             # тела промптов не хранятся в trace.db

# Маршруты [[start.routes]] в 0.3.8 не работают (см. «Ограничения») — не использовать.
# Ключ db_path не существует (удалён после ревью 2026-12-21).

[serve]
  port = 8080
```

Ключи `retention_days` и `redact_fields` должны стоять именно в секции `[start]`:
если написать их после `[[start.routes]]`, TOML отнесёт их к последнему роуту,
и глобально они действовать не будут (ошибка в конфиге до 2026-12-22).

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
# прокси отвечает: 200 = поднят (auth не настроен, слушает только 127.0.0.1)
curl -s -m 3 http://127.0.0.1:4000/_trace/health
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

### DSH / клиенты ладдера (с 2026-12-22 — через фронт-прокси)

Клиент указывает `baseURL: http://127.0.0.1:4000/v1` — вызов попадает в
дашборд целиком (запрос, ответ, токены, стоимость), затем прокси передаёт его
голове ладдера `:3133`, которая ведёт ротацию бесплатных рангов.

- DSH: провайдеры `t27-ladder` и `auto` в
  `t27kit/t27-ladder-godmode-v1.0.0/dsh/t27-godmode.patch.yml` (каноническая
  копия — `dsh/t27-godmode.patch.yml` в этом репозитории) указывают на
  `http://127.0.0.1:4000/v1` и несут `headers: { x-trace-agent: dsh }`.
  Дефолтная модель DSH — `auto/auto` (ротация всех бесплатных рангов).
- opencode: провайдер `t27-ladder` в `~/.config/opencode/opencode.json` —
  `baseURL: http://127.0.0.1:4000/v1`, `headers: { x-trace-agent: opencode }`,
  дефолт `"model": "t27-ladder/auto"`.

Заголовок `x-trace-agent` прокси поглощает (в upstream не передаёт), поэтому
голова ладдера в своих `evt-`-строках агента не видит — это ожидаемо.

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
| `~/.config/trace/config.toml` | Конфиг прокси (порт, upstream, retention, redact) |
| `~/.config/opencode/opencode.json` | Конфиг opencode (провайдеры, baseURL, заголовки) |
| `~/t27kit/t27-ladder-godmode-v1.0.0/dsh/t27-godmode.patch.yml` | DSH провайдеры (t27-ladder, auto → :4000) |
| `~/.t27os/bin/ladder-reallm.mjs` | Голова ладдера (ранги; reallm — прямой https с 2026-12-22) |
