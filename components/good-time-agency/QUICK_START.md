# 🚀 TURBOBOT QUICK START

Добро пожаловать в TURBOBOT - единую платформу консьерж-услуг премиум-класса!

## 🎯 Что такое TURBOBOT?

TURBOBOT - это единая консьерж-платформа, объединяющая все наши наработки в один мощный продукт. Вместо продажи травки мы предоставляем профессиональные услуги:

- 🏠 **Домашние услуги** - уборка, стирка, готовка, покупки
- 🏢 **Бизнес-услуги** - офисы, мероприятия, управление  
- 👤 **Персональные услуги** - ассистент, поручения, забота
- 🔧 **Технические услуги** - ремонт, IT, безопасность
- 👑 **VIP-услуги** - эксклюзивный сервис 24/7

## 🚀 Быстрый старт за 5 минут

### Шаг 1: Клонирование и настройка

```bash
# Клонируем репозиторий
git clone <repository-url>
cd woody-weed-bot

# Запускаем быструю настройку
node QUICK_START.mjs setup
```

### Шаг 2: Развертывание

```bash
# Развертываем на локальной машине
node QUICK_START.mjs deploy

# Или на Railway
node QUICK_START.mjs deploy --target=railway

# Или на VPS
node QUICK_START.mjs deploy --target=vps
```

### Шаг 3: Проверка статуса

```bash
# Проверяем статус развертывания
node QUICK_START.mjs status

# Запускаем мониторинг
node QUICK_START.mjs monitor
```

## 📋 Доступные команды

### Основные команды
```bash
node QUICK_START.mjs help          # Показать справку
node QUICK_START.mjs setup        # Начальная настройка
node QUICK_START.mjs deploy       # Развернуть сервис
node QUICK_START.mjs test         # Запустить тесты
node QUICK_START.mjs status       # Проверить статус
```

### Управление сервисом
```bash
node QUICK_START.mjs start        # Запустить сервис
node QUICK_START.mjs stop         # Остановить сервис
node QUICK_START.mjs restart      # Перезапустить сервис
node QUICK_START.mjs rollback     # Откатить изменения
```

### Мониторинг и логи
```bash
node QUICK_START.mjs monitor      # Запустить мониторинг
node QUICK_START.mjs logs         # Просмотреть логи
node QUICK_START.mjs metrics      # Показать метрики
```

## ⚙️ Конфигурация

### Файл конфигурации: `turbobot_config.json`

```json
{
  "token": "YOUR_TELEGRAM_BOT_TOKEN",
  "group_chat_id": -1003577990907,
  "leads_topic_id": 19,
  "surface": "MAC",
  "owner_id": 144022504,
  "ai": {
    "enabled": true,
    "keys": ["YOUR_AI_KEYS"],
    "models": ["glm-5.3-flash", "glm-4.7-flash"]
  },
  "services": {
    "home": {
      "name": "Домашние услуги",
      "subservices": [
        {"id": "cleaning", "name": "Глубокая уборка", "base_price": 2500}
      ]
    }
  }
}
```

### Получение Telegram токена

1. Найдите в Telegram пользователя @BotFather
2. Отправьте команду `/newbot`
3. Следуйте инструкциям для создания бота
4. Сохраните полученный токен в конфигурации

## 🏗️ Архитектура системы

### Компоненты TURBOBOT

1. **Ядро (.t27 спецификации)**
   - `turbobot_concierge.t27` - Основной закон: опрос, валидация, бизнес-логика
   - `turbobot_orchestration.t27` - Оркестрация: управление поставщиками, ценообразование

2. **Хост-система**
   - `turbobot_host.mjs` - Telegram-интерфейс + бизнес-логика
   - `gen/js/` - Сгенерированные артефакты .t27 спецификаций

3. **Система развертывания**
   - `DEPLOYMENT_SCRIPT.mjs` - Автоматизированное развертывание
   - `QUICK_START.mjs` - Быстрый старт и управление

4. **Мониторинг**
   - `monitoring.mjs` - Система мониторинга и аналитики
   - Автоматические уведомления и метрики

### Технологический стек

- **Бэкенд**: Node.js + Telegram Bot API
- **Спецификации**: t27 (TRINITY S³AI)
- **Развертывание**: Docker, Railway, VPS
- **Мониторинг**: WebSocket, real-time metrics
- **AI-интеграция**: z.ai API

## 🚀 Быстрый старт для разработчиков

### 1. Установка зависимостей

```bash
npm install
npm install -g node-telegram-bot-api
```

### 2. Настройка окружения

```bash
# Клонируем t27 репозиторий
git clone https://github.com/gHashTag/t27.git ~/t27
cd ~/t27/bootstrap
cargo build --release -p t27c
```

### 3. Генерация артефактов

```bash
# Генерируем JavaScript из .t27 спецификаций
~/t27/bootstrap/target/release/t27c gen-js turbobot_concierge.t27 -o gen/js/turbobot_concierge.mjs
~/t27/bootstrap/target/release/t27c gen-js turbobot_orchestration.t27 -o gen/js/turbobot_orchestration.mjs
```

### 4. Тестирование

```bash
# Запускаем тесты
~/t27/bootstrap/target/release/t27c test-report turbobot_concierge.t27
~/t27/bootstrap/target/release/t27c test-report turbobot_orchestration.t27
```

## 🔧 Настройка для разных сред

### Локальная разработка

```bash
# Запуск в режиме разработки
NODE_ENV=development node turbobot_host.mjs
```

### Продакшен

```bash
# Systemd сервис
sudo systemctl start turbobot
sudo systemctl enable turbobot

# Мониторинг
node monitoring.mjs
```

### Railway (облачная платформа)

```bash
# Автоматическое развертывание
railway login
railway deploy

# Мониторинг Railway
railway logs --follow
```

### VPS (виртуальный приватный сервер)

```bash
# Копирование на VPS
scp -r . root@130.17.9.230:/opt/turbobot/

# Настройка на VPS
ssh root@130.17.9.230
cd /opt/turbobot
npm install
systemctl start turbobot
```

## 📊 Мониторинг и метрики

### Real-time мониторинг

```bash
# Запуск системы мониторинга
node monitoring.mjs

# Доступ к метрикам
curl http://localhost:3000/metrics

# Проверка здоровья
curl http://localhost:3000/health
```

### Веб-интерфейс мониторинга

Откройте в браузере: `http://localhost:3000`

### Метрики

- **Запросы**: Количество обработанных запросов
- **Время отклика**: Среднее время обработки
- **Активные запросы**: Текущая нагрузка
- **Ошибки**: Количество ошибок
- **Система**: CPU, память, диск

## 🚨 Уведомления и оповещения

Система автоматически отправляет уведомления при:
- Высоком времени отклика (> 300 секунд)
- Высоком проценте ошибок (> 5%)
- Большом количестве активных запросов (> 50)
- Высоком использовании CPU (> 80%)
- Высоком использовании памяти (> 85%)

## 🛠️ Отладка и troubleshooting

### Проблемы с развертыванием

1. **CI ошибка**: `No 'Closes #N' found in PR title/body`
   ```bash
   node QUICK_START.mjs ci-fix <issue-number>
   ```

2. **NOW ошибка**: `NOW.md date is too old`
   ```bash
   node QUICK_START.mjs now-update "<title>"
   ```

3. **Сборка ошибка**: `module conflict`
   ```bash
   # Убедитесь, что используете модульный компилятор
   cd ~/t27/bootstrap/src/compiler/
   ```

### Проблемы с Telegram ботом

1. **Нет доступа к боту**
   - Проверьте токен в конфигурации
   - Убедитесь, что бот запущен
   - Проверьте сетевое подключение

2. **Бот не отвечает**
   - Проверьте логи: `node QUICK_START.mjs logs`
   - Перезапустите сервис: `node QUICK_START.mjs restart`

### Проблемы с AI

1. **AI не работает**
   - Проверьте ключи в конфигурации
   - Убедитесь, что баланс на счете
   - Проверьте доступность API

## 📈 Масштабирование

### Горизонтальное масштабирование

```bash
# Запуск нескольких экземпляров
docker-compose up -d --scale bot=3

# Балансировка нагрузки
nginx -c nginx.conf
```

### Вертикальное масштабирование

- Увеличение AI-мощности
- Расширение географии покрытия
- Добавление новых сервисов

## 🔒 Безопасность

### Защита данных

- Шифрование персональных данных
- Аутентификация пользователей
- Аудит доступа

### Бизнес-безопасность

- Валидация запросов
- Проверка платежеспособности
- Страхование ответственности

## 📞 Поддержка

### Техническая поддержка

- 24/7 мониторинг
- Автоматическая перезагрузка
- Резервные системы

### Клиентская поддержка

- Быстрый отклик
- Прозрачное ценообразование
- Гарантия качества

## 🎯 Ключевые преимущества

1. **Единая платформа** - Все услуги в одном месте
2. **Профессиональный подход** - Премиум-класс сервиса
3. **Масштабируемость** - Легкое расширение и развитие
4. **Интеллектуальная маршрутизация** - Оптимальное распределение ресурсов
5. **Полная автоматизация** - Минимальное человеческое вмешательство
6. **Совместимость** - Интеграция с существующими системами

## 🚀 Готово!

Теперь у вас есть полная система TURBOBOT, готовая к работе:

```bash
node QUICK_START.mjs deploy
```

**TURBOBOT - Ваш персональный консьерж-сервис премиум-класса!** 🎉

---

*Последнее обновление: 2026-11-06*  
*Версия: 1.0.0*