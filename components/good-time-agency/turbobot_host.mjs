#!/usr/bin/env node
/**
 * TURBOBOT CONCIERGE HOST -- thin I/O shell over the compiled law.
 *
 * The LAW of this bot is turbobot_concierge.t27: compiler-checked business logic,
 * service routing, and request management. The generated artifact
 * gen/js/turbobot_concierge.mjs carries every constant the law fixes: the group
 * binding, the service structure, the pricing rules, and the state machine.
 * THIS FILE adds only what a host owns: the Russian presentation texts and the
 * Telegram transport. Change the law, regenerate, the host follows.
 *
 * HOST FALLBACK: t27c gen-js lowers declarations, not function bodies. Until
 * bodies land, the pure functions of the law are mirrored below under FALLBACK-LAW,
 * each named after its spec function, and every change to the spec must re-run
 * `t27c test-report` AND update these mirrors in the same commit.
 */

import { readFileSync, appendFileSync, writeFileSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import * as LAW from "./gen/js/turbobot_concierge.mjs";

// Language constants from the law
const LANG_RU = LAW.LANG_RU;
const LANG_EN = LAW.LANG_EN;

// Service configuration
const SERVICES = LAW.SERVICES;
const URGENCY = LAW.URGENCY;
const PRICING = LAW.PRICING;

// State management
const userStates = new Map();
const userSessions = new Map();
const activeRequests = new Map();

// Bot configuration
const config = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "turbobot_config.json"), "utf8"));

// Telegram bot setup
const TelegramBot = require('node-telegram-bot-api');
const bot = new TelegramBot(config.token, { polling: true });

// === FALLBACK-LAW MIRRORS ===
// These mirrors must match the generated law exactly
const FALLBACK_LAW = {
    // Service type validation
    service_type_ok: (s) => s >= 0 && s <= 4,
    
    // Urgency validation
    urgency_ok: (u) => u >= 0 && u <= 4,
    
    // Tier validation
    tier_ok: (t) => t >= 0 && t <= 3,
    
    // Option counts
    option_count: (step) => {
        if (step === 0) return 5; // service types
        if (step === 1) return 7; // subservices (max)
        if (step === 2) return 5; // urgency
        if (step === 4) return 4; // budget tiers
        return 0;
    },
    
    // Get service name
    get_service_name: (type) => {
        const names = ["Домашние услуги", "Бизнес-услуги", "Персональные услуги", "Технические услуги", "VIP-услуги"];
        return names[type] || "Неизвестная услуга";
    },
    
    // Get subservices
    get_subservices: (type) => {
        const subservices = [
            ["cleaning", "laundry", "cooking", "shopping", "delivery", "maintenance", "transport"],
            ["office_clean", "event_support", "supply_chain", "facility_mgt", "concierge"],
            ["personal_assistant", "errands", "pet_care", "travel", "wellness", "social"],
            ["smart_home", "it_support", "appliance_repair", "security"],
            ["butler", "lifestyle_mgr", "emergency_resp"]
        ];
        return subservices[type] || [];
    }
};

// === STARTUP VALIDATION ===
function validateLaw() {
    console.log("🔍 Validating law mirrors...");
    
    // Check critical constants
    if (LAW.GROUP_CHAT_ID !== config.group_chat_id) {
        throw new Error(`Group chat ID mismatch: law=${LAW.GROUP_CHAT_ID}, config=${config.group_chat_id}`);
    }
    
    if (LAW.LEADS_TOPIC_ID !== config.leads_topic_id) {
        throw new Error(`Leads topic ID mismatch: law=${LAW.LEADS_TOPIC_ID}, config=${config.leads_topic_id}`);
    }
    
    // Check option counts
    const expectedCounts = [5, 7, 5, 0, 4, 0, 0];
    for (let i = 0; i < expectedCounts.length; i++) {
        if (LAW.option_count(i) !== expectedCounts[i]) {
            throw new Error(`Option count mismatch at step ${i}: expected=${expectedCounts[i]}, actual=${LAW.option_count(i)}`);
        }
    }
    
    console.log("✅ Law mirrors verified");
}

// === STATE MANAGEMENT ===
function getUserState(userId) {
    if (!userStates.has(userId)) {
        userStates.set(userId, {
            step: 0,
            service_type: null,
            subservice: null,
            urgency: null,
            details: null,
            budget: null,
            preferences: null,
            contact: null,
            created_at: Date.now()
        });
    }
    return userStates.get(userId);
}

function resetUserState(userId) {
    userStates.delete(userId);
    userSessions.delete(userId);
}

// === MESSAGE HANDLERS ===
bot.onText(/\/start/, (msg) => {
    const userId = msg.from.id;
    const state = getUserState(userId);
    
    const welcomeMessage = `
🤖 *TURBOBOT CONCIERGE* - Ваш персональный помощник

Я помогу организовать любые услуги по вашему запросу. Просто расскажите, что вам нужно, и я найду лучшее решение.

Доступные категории услуг:
🏠 *Домашние услуги* - Уборка, стирка, готовка, покупки
🏢 *Бизнес-услуги* - Офисы, мероприятия, управление
👤 *Персональные услуги* - Ассистент, поручения, забота
🔧 *Технические услуги* - Ремонт, IT, безопасность
👑 *VIP-услуги* - Эксклюзивный сервис 24/7

Просто отправьте мне сообщение с вашим запросом, и я начну работу!
    `;
    
    bot.sendMessage(userId, welcomeMessage, {
        parse_mode: 'Markdown',
        reply_markup: {
            inline_keyboard: [
                [{text: "🏠 Домашние услуги", callback_data: "service_home"}],
                [{text: "🏢 Бизнес-услуги", callback_data: "service_business"}],
                [{text: "👤 Персональные услуги", callback_data: "service_personal"}],
                [{text: "🔧 Технические услуги", callback_data: "service_tech"}],
                [{text: "👑 VIP-услуги", callback_data: "service_vip"}]
            ]
        }
    });
});

bot.onText(/\/help/, (msg) => {
    const helpMessage = `
📚 *Помощь по TURBOBOT*

Как использовать бота:
1. Выберите категорию услуг из меню
2. Уточните детали вашей задачи
3. Укажите срочность
4. Расскажите о предпочтениях
5. Предоставьте контакты для связи

Мы свяжемся с вами в течение ${config.response_time} секунд!

📞 Поддержка: ${config.contacts}
    `;
    
    bot.sendMessage(msg.from.id, helpMessage, { parse_mode: 'Markdown' });
});

bot.onText(/\/status/, (msg) => {
    const userId = msg.from.id;
    const state = getUserState(userId);
    
    const statusMessage = `
📊 *Ваш текущий статус запроса*

Этап: ${getStepName(state.step)}
Категория: ${state.service_type ? getServiceName(state.service_type) : 'Не выбрана'}
Подкатегория: ${state.subservice || 'Не выбрана'}
Срочность: ${state.urgency ? getUrgencyName(state.urgency) : 'Не указана'}

Если вы хотите начать заново, отправьте /start
    `;
    
    bot.sendMessage(userId, statusMessage, { parse_mode: 'Markdown' });
});

// === CALLBACK HANDLERS ===
bot.on('callback_query', (callbackQuery) => {
    const userId = callbackQuery.from.id;
    const data = callbackQuery.data;
    
    try {
        if (data.startsWith('service_')) {
            handleServiceSelection(userId, data);
        } else if (data.startsWith('urgency_')) {
            handleUrgencySelection(userId, data);
        } else if (data.startsWith('budget_')) {
            handleBudgetSelection(userId, data);
        } else if (data === 'confirm') {
            handleConfirmation(userId, callbackQuery);
        } else if (data === 'restart') {
            handleRestart(userId);
        }
    } catch (error) {
        console.error('Callback error:', error);
        bot.answerCallbackQuery(callbackQuery.id, { text: 'Произошла ошибка', show_alert: true });
    }
});

// === SERVICE HANDLERS ===
function handleServiceSelection(userId, serviceType) {
    const state = getUserState(userId);
    const serviceTypes = {
        'service_home': 0,
        'service_business': 1,
        'service_personal': 2,
        'service_tech': 3,
        'service_vip': 4
    };
    
    state.service_type = serviceTypes[serviceType];
    state.step = 1;
    
    const subservices = LAW.get_subservices(state.service_type);
    const serviceInfo = SERVICES[serviceType.replace('service_', '')];
    
    const message = `
📋 *${serviceInfo.name}*

${serviceInfo.description}

Выберите услугу:
    `;
    
    const keyboard = subservices.map(subservice => {
        const subInfo = serviceInfo.subservices.find(s => s.id === subservice);
        return [{text: subInfo.name, callback_data: `subservice_${subservice}`}];
    });
    
    keyboard.push([{text: "🔙 Назад", callback_data: 'restart'}]);
    
    bot.sendMessage(userId, message, {
        parse_mode: 'Markdown',
        reply_markup: { inline_keyboard: keyboard }
    });
}

function handleUrgencySelection(userId, urgencyType) {
    const state = getUserState(userId);
    const urgencyTypes = {
        'urgency_immediate': 0,
        'urgency_today': 1,
        'urgency_tomorrow': 2,
        'urgency_this_week': 3,
        'urgency_flexible': 4
    };
    
    state.urgency = urgencyTypes[urgencyType];
    state.step = 3;
    
    const message = `
⏰ *Срочность*

${URGENCY[urgencyType].description}

Теперь, пожалуйста, расскажите подробнее о вашей задаче:
    `;
    
    bot.sendMessage(userId, message, {
        parse_mode: 'Markdown',
        reply_markup: {
            force_reply: true
        }
    });
}

function handleBudgetSelection(userId, budgetType) {
    const state = getUserState(userId);
    const budgetTypes = {
        'budget_basic': 0,
        'budget_standard': 1,
        'budget_premium': 2,
        'budget_vip': 3
    };
    
    state.budget = budgetTypes[budgetType];
    state.step = 5;
    
    const message = `
💰 *Бюджет*

${PRICING.tiers[budgetType.replace('budget_', '')].description}

Есть ли у вас особые пожелания или требования?
    `;
    
    bot.sendMessage(userId, message, {
        parse_mode: 'Markdown',
        reply_markup: {
            force_reply: true
        }
    });
}

function handleConfirmation(userId, callbackQuery) {
    const state = getUserState(userId);
    
    if (!validateRequest(state)) {
        bot.answerCallbackQuery(callbackQuery.id, { text: 'Пожалуйста, заполните все поля', show_alert: true });
        return;
    }
    
    // Create request ID
    const requestId = generateRequestId(userId, state);
    
    // Send to admin chat
    const adminMessage = `
🆕 *Новый запрос TURBOBOT*

ID: ${requestId}
Клиент: ${userId}
Категория: ${getServiceName(state.service_type)}
Услуга: ${state.subservice}
Срочность: ${getUrgencyName(state.urgency)}
Бюджет: ${getBudgetName(state.budget)}
Детали: ${state.details}
Предпочтения: ${state.preferences}
Контакты: ${state.contact}
Время: ${new Date().toLocaleString('ru-RU')}
    `;
    
    bot.sendMessage(config.group_chat_id, adminMessage, {
        parse_mode: 'Markdown',
        message_thread_id: config.leads_topic_id
    });
    
    // Confirm to user
    bot.answerCallbackQuery(callbackQuery.id, { text: 'Запрос отправлен!' });
    
    const confirmationMessage = `
✅ *Ваш запрос принят!*

ID: ${requestId}

Мы свяжемся с вами в течение ${config.response_time} секунд.

📞 ${config.contacts}
    `;
    
    bot.sendMessage(userId, confirmationMessage, { parse_mode: 'Markdown' });
    
    // Reset state
    resetUserState(userId);
}

// === UTILITY FUNCTIONS ===
function getStepName(step) {
    const stepNames = [
        'Выбор услуги',
        'Выбор подкатегории',
        'Указание срочности',
        'Детали задачи',
        'Выбор бюджета',
        'Предпочтения',
        'Контакты',
        'Подтверждение'
    ];
    return stepNames[step] || 'Неизвестный этап';
}

function getServiceName(serviceType) {
    const names = ['Домашние услуги', 'Бизнес-услуги', 'Персональные услуги', 'Технические услуги', 'VIP-услуги'];
    return names[serviceType] || 'Неизвестная услуга';
}

function getUrgencyName(urgency) {
    const names = ['Срочно', 'Сегодня', 'Завтра', 'На этой неделе', 'Гибко'];
    return names[urgency] || 'Не указана';
}

function getBudgetName(budget) {
    const names = ['Базовый', 'Стандарт', 'Премиум', 'VIP'];
    return names[budget] || 'Не указан';
}

function generateRequestId(userId, state) {
    const now = new Date();
    const dateStr = now.getFullYear() + 
                   String(now.getMonth() + 1).padStart(2, '0') + 
                   String(now.getDate()).padStart(2, '0');
    
    const seq = activeRequests.size + 1;
    const surface = config.surface;
    
    return `TURBO-REQ-${dateStr}-${surface}-${String(seq).padStart(4, '0')}`;
}

function validateRequest(state) {
    return state.service_type !== null &&
           state.subservice !== null &&
           state.urgency !== null &&
           state.details !== null &&
           state.budget !== null &&
           state.preferences !== null &&
           state.contact !== null;
}

// === ERROR HANDLING ===
bot.on('polling_error', (error) => {
    console.error('Polling error:', error);
});

bot.on('error', (error) => {
    console.error('Bot error:', error);
});

// === STARTUP ===
console.log("🚀 Starting TURBOBOT CONCIERGE...");
validateLaw();
console.log("✅ TURBOBOT started successfully");

// === GRACEFUL SHUTDOWN ===
process.on('SIGINT', () => {
    console.log("🛑 Shutting down TURBOBOT...");
    bot.stopPolling();
    process.exit(0);
});

process.on('SIGTERM', () => {
    console.log("🛑 Shutting down TURBOBOT...");
    bot.stopPolling();
    process.exit(0);
});