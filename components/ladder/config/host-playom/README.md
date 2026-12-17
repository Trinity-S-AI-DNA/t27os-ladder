# host-playom — живые LaunchAgents Mac «playom»

Снимок живых настроек `~/Library/LaunchAgents` на 2026-12-18.
Все сервисы под launchd (`KeepAlive`), поэтому после `kill` перезапускаются сами.

| Плист | Сервис | Что делает |
|---|---|---|
| `ai.t27.ladder.plist` | ladder-native (:3131) | однопоточный upstream к nvidia, 20–130 с на запрос |
| `ai.t27.ladder-buffer.plist` | ladder-buffer (:3133) | буфер очереди (cap 64), upstream → :3131; клики сюда |
| `ai.t27.dsh.plist` | DSH (:3080) | `dsh --profile web`, держит пул соединений к :3133 |
| `ai.t27.t27-lagger.plist` | t27-lagger | хук-лаггер |
| `ai.t27.zen.plist` | opencode-zen-facade | фасад zen |
| `ai.t27.os-server.plist` | t27os-pty | OS-сервер |
| `ai.t27.queen.tick.plist` | queen.tick | тик планировщика |
| `com.t27.phi-loop-heartbeat.plist` | phi-loop-heartbeat | heartbeat |

Пути в файлах машинно-специфичны (`/Users/playom/...`). Шаблон с плейсхолдерами —
в `../ai.t27.ladder.plist`, не путать.

## Кнопка сброса очереди (проверено 2026-12-18)

Когда буфер забит (`queueDepth` 60+/64, всё ловит 429 `queue_overflow`),
мусорные запросы из зацикленных сессий сами не выйдут. Сброс:

```
kill $(pgrep -f ladder-buffer.mjs)
```

launchd поднимает чистый буфер за ~3 с, очередь пустая. Не убивать
ladder-native — он работает, просто медленный. Проверка без нагрузки на провайдера:

```
curl -s --max-time 5 http://127.0.0.1:3133/health
```

`completed` должен расти, `rejected` — стоять на нуле.

## Урок инцидента 2026-12-18

Очередь 64/64 держали не «много агентов», а мёртвые запросы зациклившихся
сессий + повторы OpenCode (5/5). Однопоточный upstream пропускает ~2–3
запроса/мин, поэтому параллельные watch'и и циклы забивают буфер за минуты.
Правило: один запрос за раз, никаких фоновых циклов в :3133.
