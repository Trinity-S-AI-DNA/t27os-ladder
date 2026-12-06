# AGENTS.md — Good Time Agency

Контекст для AI-агентов, работающих с этим проектом. Сохраняет "боль", чтобы не повторять одни и те же ошибки.

> **СТАТУС (решение владельца, 2026-12-05): основной бот этого проекта — `good-time-agency`, НЕ `woody-weed-bot`.**
>
> - Идентичность: package `good-time-agency`, бины `good-time-agency` / `good-time-agency-server`; `/api/ping` и `/health` отвечают `service: "good-time-agency"`. Lib-target `woody_weed_bot` — техническое имя сборки (40+ `use`, RUST_LOG-фильтр, Trunk target), не бренд.
> - Репозиторий `woody-weed-bot` сохранён в GitHub 2026-12-05: ветка `chore/repo-hygiene` @ `10eb96a` (github.com:gHashTag/woody-weed-bot, финальный коммит `chore(archive): preserve final working state before local cleanup`) + 9 архивных веток `archive/*` (все rescue/dirty/lane-снепшоты, список удалённых веток сверен с GitHub 2026-12-05). Локальная копия удалена 2026-12-05 (решение владельца: «сохрани в github … локально удали»). Вне гита сохранены пользовательские аплоады/скриншоты и restore-заметки: `/Users/playra/wwb-uploads-preserved-2026-12-05` (`uploads/`, `screenshots/`, `restore/RESTORE_NOTES.md`). Остались локально только: git-bundle `/Users/playra/woody-weed-bot-backup-20261108T025704.bundle` и каталог-сирота `/Users/playra/woody-weed-bot-restore` (без `.git`, контент = main @ `c5b25c2`, полностью содержится в GitHub `main`).
> - ⚠️ СЕКРЕТ СГОРЕЛ: токен бота `@WoodySelectBot` лежал открытым текстом в `RESTORE_NOTES.md` и тем самым попал на GitHub (ветка `archive/rescue-presale-dirty-restore-20261129`, blob `9ac9e8e`). Токен считать скомпрометированным: при следующем использовании бота — пересоздать токен в BotFather.
> - Railway удалён (`/health` → 404 "Application not found") — не использовать.
> - Реальный деплой: `rsync dist/` → `givel-vps:/opt/good-time-agency/dist/` (без `--delete`), затем `systemctl is-active caddy givel-leadbot`.
> - Все упоминания ниже `woody-weed-bot`, Railway, TURBOTBOT, `/opt/woody-weed-bot`, `woody-weed-bot.service` — исторический легаси, не текущее состояние.

## Стек
- **Backend**: Axum + tokio-postgres + SQLx migrations
- **Frontend**: Dioxus 0.6 WASM, собирается Trunk
- **Deploy**: VPS — `rsync dist/` → `givel-vps:/opt/good-time-agency/dist/` (без `--delete`), systemd `givel-leadbot.service` + Caddy. Railway удалён (устарело); Dockerfile multi-stage — musl-сборка
- **Auth**: Telegram initData HMAC ИЛИ `X-Admin-Token` password fallback
- **Storage**: `/data/uploads/` (Railway volume), отдаётся как `/uploads/`

---

## 🖥️ Доступ к VPS (клиентская инфраструктура)

**VPS `130.17.9.230` (Fornex, "Igor's box")** — PRIMARY: systemd `givel-leadbot.service` + `watchdog.timer`, surface=VPS.

В `~/.ssh/config` уже добавлен хост:

```
Host givel-vps
    HostName 130.17.9.230
    User root
    IdentityFile ~/.ssh/id_ed25519
    IdentitiesOnly yes
    StrictHostKeyChecking no
    Port 22
```

Вход:
```bash
ssh givel-vps
# или напрямую:
ssh root@130.17.9.230 -i ~/.ssh/id_ed25519
```

Если `id_ed25519` не подходит — попробовать другие ключи из `~/.ssh/` (`zomro`, `zomro-prod`, `zomro-stage`, `elestio_key`, `id_rsa`) либо уточнить у Игоря, какой открытый ключ добавлен на этот VPS в панели Fornex.

Ключи бота живут в `/Users/playra/givel-leadbot/config.json` на этом Маке; на VPS бот уже развёрнут (systemd `givel-leadbot.service`). Ключи на VPS подхватываются из того же `config.json`, который кидается при деплое (по старой информации — `tar-over-ssh`).

---

## 🔥 Проблемы и решения (Lessons Learned)

### 1. CSP блокирует WASM — `EvalError: unsafe-eval`

**Симптом:** Чёрный/пустой экран, в консоли `Refused to evaluate a string as JavaScript`.

**Причина:** Dioxus 0.6 генерирует JS, который использует `new Function()` для динамического eval. CSP директива `'wasm-unsafe-eval'` разрешает eval **только внутри WASM**, но не `new Function()` в JS-шиме.

**Решение:** В `main.rs` добавить `'unsafe-eval'` в `script-src`:
```rust
"script-src 'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval';"
```

**Урок:** `'wasm-unsafe-eval' ≠ 'unsafe-eval'`. Для Dioxus нужны оба.

---

### 2. Admin auth fallback — initData есть, но user не в admin_ids

**Симптом:** Пользователь в Telegram WebApp, но видит "Доступ закрыт", хотя знает пароль.

**Причина:** `check_admin_access` сначала проверял initData, видел что user не в `admin_ids`, и **сразу возвращал** `is_admin: false`, не давая fallback на пароль.

**Решение:** Если initData валиден, но user не в `admin_ids`, **не возвращать** `false`, а "проваливаться" (fall through) к проверке `X-Admin-Token`:
```rust
if is_admin {
    return Ok(Json(json!({ "is_admin": true, "telegram_id": user.id })));
}
// FALL THROUGH to password check instead of returning false
```

**Урок:** Fallback должен быть единым — initData ИЛИ пароль. Нельзя возвращать отказ до проверки второго метода.

---

### 3. `X-Admin-Token` не передавался в PUT/POST запросах

**Симптом:** Сохранение в админке молча не работает, 401 Unauthorized.

**Причина:** После ввода пароля `admin_token()` читал `wwb_admin_token` из localStorage, но 31 запрос (PUT/POST/DELETE) в `admin_screen.rs` не добавляли `.header("X-Admin-Token", admin_token())`.

**Решение:** Добавить `X-Admin-Token` header ко **всем** защищённым запросам:
```rust
.header("X-Telegram-Init-Data", init_data.read().clone())
.header("X-Admin-Token", admin_token())
.header("X-Admin-Telegram-Id", telegram_id.to_string())
```

**Урок:** Если есть fallback auth, он должен быть везде. Проверяй ВСЕ HTTP-запросы в файле.

---

### 4. `on_saved` вызывался до ответа сервера

**Симптом:** Карточка редактирования закрывалась, но изменения не сохранялись.

**Причина:** `on_saved.call(())` вызывался сразу после `send().await`, не дожидаясь `status().is_success()`.

**Решение:** Переместить `on_saved` внутрь `if success`:
```rust
let success = match res { Ok(r) => r.status().is_success(), Err(_) => false };
if success {
    on_saved.call(());
    status.set("✅ Сохранено".into());
} else {
    status.set("❌ Не сохранено".into());
}
```

**Урок:** Никогда не закрывай UI до подтверждения от сервера. Оптимистичный UI — только для отображения, не для навигации.

---

### 5. Dioxus 0.6 Signal reactivity — child не может обновить parent Signal

**Симптом:** Поле ввода в компоненте-ребёнке не обновляет значение в родителе.

**Причина:** В Dioxus 0.6 `Signal`, переданный как prop в `#[component]`, нельзя надёжно обновлять из `spawn(async move)` внутри child.

**Решение:** Передавать `String` + `EventHandler<String>` вместо `Signal`:
```rust
#[component]
fn VideoUpload(video_url: String, on_change: EventHandler<String>) -> Element {
    // child вызывает on_change.call(new_url)
}
// parent хранит Signal и обновляет его в коллбеке
```

**Урок:** В Dioxus 0.6: родитель владеет Signal, ребёнок шлёт события. Не передавай `Signal` как prop для мутаций из async.

---

### 6. `use_telegram_id()` возвращает 0 вне Telegram WebApp

**Симптом:** В браузере (не WebApp) `tg: 0`, `ID: 0`, `check_admin` шлёт `telegram_id=0`.

**Причина:** `use_telegram_id()` читает `window.Telegram.WebApp.initDataUnsafe.user.id`. В обычном браузере Telegram WebApp не инициализирован — возвращает `None` → `unwrap_or(0)`.

**Решение:** Добавить fallback-хук `use_telegram_id_or_admin()`:
1. Сначала пытается `use_telegram_id()`
2. Если None — читает `wwb_admin_telegram_id` из `localStorage`
3. `AccessDeniedScreen` теперь спрашивает ID при логине по паролю
4. После успешного логина сохраняет ID в `localStorage`

**Урок:** Не предполагай, что Mini App всегда открыта в Telegram. Админка должна работать и в обычном браузере.

---

### 7. Кэширование WASM — обновления не применяются

**Симптом:** После деплоя новый код не работает, старые баги остаются.

**Причина:** Telegram Mini App (и браузер) агрессивно кэширует WASM/JS. Railway отдаёт `Cache-Control: no-store`, но это не помогает для assets с хэшем в имени, если HTML закэширован.

**Решение:** После каждого обновления WASM **полностью закрыть** Mini App (смахнуть из recent apps) и открыть заново. В браузере — Hard Refresh (Cmd+Shift+R).

**Урок:** Никогда не тестируй WASM-обновления через обычный F5. Только полный рестарт.

---

### 8. `js_escape` — компиляция падает на `s.replace('\', ...)`

**Симптом:** `cargo check` падает с ошибкой парсинга на строке `s.replace('\', ...)`.

**Причина:** Rust `char` литерал `\` — это escape для обратного слэша. Нельзя написать `\` в одинарных кавычках как один символ.

**Решение:**
```rust
// НЕПРАВИЛЬНО: s.replace('\', "\\") — не компилируется
// ПРАВИЛЬНО:
s.replace('\\', "\\\\")
```

**Урок:** В Rust char `\` пишется как `'\\'`. Всегда компилируй после правок в string-escape функциях.

---

### 9. Сборка фризится — `.cargo-lock` deadlock

**Симптом:** `cargo build` или `trunk build` висит бесконечно.

**Причина:** Процесс cargo держит `.cargo-lock` в target, следующий запуск блокируется.

**Решение:**
```bash
pkill cargo; rm -f target/.cargo-lock; rm -rf target/tmp
```

**Урок:** Если сборка зависла >2 минуты — убивай процессы и чисти lock.

---

### 10. Railway CLI недоступен — deploy только через GitHub

**Симптом:** `railway up` таймаутится на `backboard.railway.com`.

**Причина:** Railway CLI заблокирован в текущей сети.

**Решение:** Push в main → Railway автодеплой. Никакой CLI не нужен.

**Урок:** Не трать время на CLI. Git push = deploy.

---

### 11. Пустой/чёрный экран в Mini App — редирект `?v=4` ломал первый рендер

**Симптом:** Белый/пустой экран в Telegram (чаще macOS Telegram / iOS WKWebView). Диагностика: `Blank screen detected · no [WASM] steps logged · Steps reached: none`, при этом `Telegram.WebApp` и `initData` присутствуют. Не выполнился даже Step 1 в `lib.rs::run()`.

**Причина:** SPA-handler в `main.rs` на первый запрос без `v=4` отдавал `303 Redirect` на `<path>?v=4` (хак кэш-бастинга). Внутри WebView редирект теряет URL-фрагмент `#tgWebAppData=…` и срывает начальный кадр — итоговый документ загружается так, что WASM вообще не стартует.

**Решение:** SPA-handler теперь отдаёт `index.html` НАПРЯМУЮ (без редиректа) с `Cache-Control: no-store`. Кэш-бастинг уже обеспечен хешами в именах ассетов (Trunk) + `no-store` на HTML.

**Урок:** НИКОГДА не делай HTTP-редирект на начальной загрузке Mini App — редирект теряет `#tgWebAppData`. Кэш бьётся хешами файлов и `no-store`, а не редиректом.

---

### 12. Картинок нет в Mini App после переезда на VPS — папка `assets/` пуста

**Симптом:** В боте `@WoodySelectBot` Mini App открывается, но товарные картинки, игровые спрайты и 멤버-карточки не отображаются (белые квадраты / пустые карточки). Прямой `curl` на `/assets/*.webp` может показывать 200, а в TMA картинок нет.

**Причина:** Сервер на VPS (`130.17.9.230`, Fornex) раздаёт статику из `/opt/woody-weed-bot/assets/` (`ServeDir::new("assets")` в `main.rs`). База данных хранит ссылки на картинки как относительные пути `/assets/Super-Boof.webp`, `/assets/Black-Mamba.webp` и т.п. При переносе на новый хост папка `assets/` не скопировалась — была пуста (0 файлов). Локально в гите файлы отслеживаются (`git ls-files assets/` = 139 файлов), но в рабочей дереве были удалены (`git status` показывает ` D`).

**Диагностика (выполнять в этом порядке):**
1. `ls /opt/woody-weed-bot/assets/ | wc -l` — на VPS должно быть 97+ файлов. Если 0 — картинок нет физически.
2. `curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:8081/assets/Super-Boof.webp?v=2` — должно быть `200`.
3. Открыть `https://<WEB_APP_URL>/menu` в Browser OS neo и сделать snapshot — в дереве доступности должны быть элементы `image "BANANA FRITTER"`, `image "SUPER BOOF"` и т.д.
4. `systemctl status woody-weed-bot.service` — сервис должен быть `active`.

**Решение:**
```bash
# Локально: восстановить assets из гита
cd /Users/playra/woody-weed-bot
git restore assets/
ls assets/ | wc -l   # должно быть 97+

# Скопировать на VPS
rsync -av --delete assets/ givel-vps:/opt/woody-weed-bot/assets/
ssh givel-vps "ls /opt/woody-weed-bot/assets/ | wc -l"

# Перезапустить сервис
ssh givel-vps "systemctl restart woody-weed-bot.service && systemctl is-active woody-weed-bot.service"
```

**Кэш Telegram WebApp:** После восстановления картинок Mini App может по-прежнему их не показывать из-за агрессивного кэша Telegram (см. урок №7). Пользователю нужно **полностью закрыть Mini App** (смахнуть из recent apps) и открыть заново, либо очистить кэш Telegram.

**Урок:** `assets/` — не dev-скрач, а обязательная часть продакшена. При переезде на новый хост синхронизировать `assets/` вместе с репозиторием. trycloudflare (`WEB_APP_URL`) — временный туннель, его URL меняется; для продакшена нужен постоянный домен.

---

## 🧬 Spec-first pricing (t27 пилот, 2026-11-03)

Расчёт корзинных сумм — **одна исполняемая спецификация** на ~/t27:

- **Спека-источник истины:** `~/t27/specs/woody/woody_pricing.t27` — `line_total`, `apply_pct_discount`, `subtotals_match`, `strain_only_mismatch` + 13 тестов (`t27c test` = 13/13).
- **Генерация:** `t27c gen-rust specs/woody/woody_pricing.t27 > src/api/gen_pricing.rs` (не редактировать руками!).
- **Интеграция:** `src/api/orders.rs::check_strain_subtotal` вызывает `api::gen_pricing::{line_total, strain_only_mismatch}` вместо ручной арифметики.
- **Seal-gate (воспроизводимость):** `t27c seal --verify specs/woody/woody_pricing.t27` → все хэши (zig/verilog/c/rust) MATCH, файл `.trinity/seals/woody_WoodyPricing.json`. Если хэши разошлись — генерат или спека менялись незаметно: deploy стоп.
- **Важно:** gen-rust эмитит только декларации — тесты выполняются `t27c test` (Zig/Verilog-выходы), генерат не читать как «verified».
- **Честная граница:** это качество/надёжность (spec = документация = тесты = код), НЕ ускорение рантайма — узкое место бота сеть/IO.

Чеклист изменения прайсинга: править `woody_pricing.t27` → `t27c test` (13/13) → `gen-rust` → `src/api/gen_pricing.rs` → `cargo test --lib -- api::orders` → `seal --save` → деплой.

---

## Чеклист перед деплоем

- [ ] `cargo check --features backend` проходит
- [ ] `cargo check --target wasm32-unknown-unknown` проходит
- [ ] `trunk build --release` проходит
- [ ] Все HTTP-запросы в `admin_screen.rs` имеют `.header("X-Admin-Token", admin_token())`
- [ ] CSP содержит `'unsafe-eval'`
- [ ] `check_admin_access` не возвращает `false` раньше fallback
- [ ] `on_saved` вызывается только внутри `if success`
- [ ] `use_telegram_id_or_admin` используется вместо `use_telegram_id` в админке
- [ ] После rsync-деплоя `dist/` на `givel-vps:/opt/good-time-agency/dist/` (push в git деплой НЕ запускает — remote нет): сообщить пользователю про полный рестарт Mini App
- [ ] SPA-маршруты отдают `index.html` напрямую (без `303`-редиректа на `?v=4`)

## Own language first

When this project publishes something about itself, it publishes in **this
project's own language and format** -- not translated into somebody else's.

Owner's rule, 2026-09-20: stop writing in other people's languages, we have our
own.

This bites on any file whose only reason to exist is that an outside tool
expects that shape: `llms.txt`, `agents.json`, `ai.txt`, `.well-known/*.json`,
A2A agent cards, `ai-plugin` manifests, OpenAPI stubs, JSON-LD blocks, a README
that restates a spec. The reflex is to write four of them in four foreign
formats, and the reflex is wrong: a project whose claim is "here is a language
worth writing" and which then describes itself in three of other people's
formats has published three documents that are not true of it.

**The move:** find the address the outside world already fetches, then serve our
own language at it. `/llms.txt` at t27.ai **is** a t27 module -- `llms.txt`
requires nothing but text, and every prose line of a `.t27` file is a `;`
comment, so it stays readable to anything that cannot compile it.

**Three qualifications, so the rule stays honest:**

- A format a resolver genuinely parses -- a sitemap, `package.json`, a lockfile
  -- is machinery, not a description. **Generate** it from our own source; never
  hand-write it into a second home for the truth.
- Code against someone else's API uses their types. Prose for a human who has
  never heard of the project uses that human's language.
- If a format demands a claim we cannot back, **publish nothing**. An A2A card
  with no A2A server behind it is a false claim, and a missing file is more
  honest than a lying one.

The test: *is this file the project speaking about itself?* If yes, it speaks
our language. If it is plumbing, it speaks the plumbing's.

**Worked example, compiler-checked rather than asserted:** in `gHashTag/trinity`,
`apps/website/public/t27/files/specs/catalog/onboarding.t27` generates
`/llms.txt` and `/agents.t27` byte-identically, gated in CI as
`check:onboarding`. The generator evaluates the spec's own `test` blocks --
`typecheck.ok` stays true for `assert 1 > 2`, so a compiler saying "this parses"
is not a compiler saying "this is true" -- and re-compiles the rendered document
before writing it.

**The full rule lives in exactly one place: the `own-language-first` skill**
(`~/.claude/skills/own-language-first/SKILL.md`). It carries the consent gate for
documents addressed to other people's agents, the six negative controls, and the
`;`-alone-on-a-line trap that silently discards a `module` declaration. This
section is a pointer, not a copy -- the recorded defect in this codebase family
is the hand-copied rule that only two of its three homes knew about.
