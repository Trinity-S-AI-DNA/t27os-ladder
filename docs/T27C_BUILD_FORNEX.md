# Сборка t27c компилятора на fornex

## Обзор

Сборка компилятора `t27c` из исходников Rust на сервере fornex (`symbiotic-team2`). Требуется для генерации `.logic.ts` из спецификаций `.t27` (включая `specs/provider/agent-provider-chain.t27`).

## Предварительные условия

- Доступ к fornex через `ssh symbiotic-team2`
- 260 ГБ свободного места на fornex
- Нет прав `sudo` — установка только в домашний каталог

## Этап 1: Проверить окружение на fornex

```bash
ssh symbiotic-team2

# Проверить cargo/rust
cargo --version || echo "Rust не установлен"

# Если нет — установить rustup в домашний каталог (без sudo)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source $HOME/.cargo/env
cargo --version
```

## Этап 2: Клонировать репозиторий и зафиксировать SHA

```bash
mkdir -p ~/t27c-build && cd ~/t27c-build

# Клонировать настоящий репозиторий (не битую копию .wt/)
git clone --depth=50 https://github.com/Trinity-S-AI-DNA/t27.git t27-src
cd t27-src

# Зафиксировать SHA исходников вне дерева исходников
git rev-parse HEAD > ~/t27c-build/build-sha.txt
cat ~/t27c-build/build-sha.txt

# Убедиться, что мы на правильной ветке
git branch --show-current
```

## Этап 3: Собрать t27c в фоне

```bash
# Определить путь к манифесту (может не быть в корне)
ls Cargo.toml 2>/dev/null || find . -name "Cargo.toml" -maxdepth 3 | head -5

# Собрать в фоне с журналом (долгая команда, не ждать в сессии)
nohup cargo build --release --locked > ~/t27c-build/build.log 2>&1 &
echo "Сборка запущена, PID: $!"

# Проверить статус в отдельной сессии
ssh symbiotic-team2 'tail -f ~/t27c-build/build.log'
```

## Этап 4: Проверить собранный бинарник

```bash
# Проверить наличие бинарника
ls -la ~/t27c-build/t27-src/target/release/t27c

# Получить SHA-256
sha256sum ~/t27c-build/t27-src/target/release/t27c

# Проверить версию
~/t27c-build/t27-src/target/release/t27c --help | head -20
```

## Этап 5: Сгенерировать .logic.ts из specs/provider/agent-provider-chain.t27

```bash
# Скомпилировать спеку в .logic.ts (путь к t27c может отличаться)
~/t27c-build/t27-src/target/release/t27c \
  --spec specs/provider/agent-provider-chain.t27 \
  --output specs/provider/agent-provider-chain.logic.ts \
  --target ts

# Проверить генерацию
ls -la specs/provider/agent-provider-chain.logic.ts
```

## Этап 6: Прогнать проверку спецификаций

```bash
# Найти скрипт проверки
find . -name "check-t27-specs*" -o -name "*specs*check*" | head -5

# Запустить проверку (если скрипт существует)
# Пример: node scripts/check-t27-specs.mjs specs/provider/agent-provider-chain.t27
```

## Примечания

- Сборка занимает длительное время — выполнять в фоне (`nohup`)
- Журнал сборки: `~/t27c-build/build.log`
- SHA-256 бинарника сохранить в отчёте
- Исходники брать из `Trinity-S-AI-DNA/t27`, не из битого симлинка `.wt/target/release/t27c`
- Не устанавливать в систему, не использовать `sudo`
