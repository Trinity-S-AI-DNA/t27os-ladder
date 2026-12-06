#!/usr/bin/env node
/**
 * TURBOBOT CONCIERGE HOST (ENGLISH) -- thin I/O shell over the compiled law.
 *
 * The LAW of this bot is turbobot_concierge_en.t27: compiler-checked business logic,
 * service routing, and request management. The generated artifact
 * gen/js/turbobot_concierge_en.mjs carries every constant the law fixes: the group
 * binding, the service structure, the pricing rules, and the state machine.
 * THIS FILE adds only what a host owns: the English presentation texts and the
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
import * as LAW from "./gen/js/turbobot_concierge_en.mjs";

// Language constants from the law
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
const config = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "turbobot_config_en.json"), "utf8"));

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
        const names = ["Home Services", "Business Services", "Personal Services", "Technical Services", "VIP Services"];
        return names[type] || "Unknown Service";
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
🤖 *TURBOBOT CONCIERGE* - Your Personal Assistant

I help organize any service you need. Just tell me what you need and I'll find the best solution.

Available service categories:
🏠 *Home Services* - Cleaning, laundry, cooking, shopping
🏢 *Business Services* - Offices, events, management
👤 *Personal Services* - Assistant, errands, care
🔧 *Technical Services* - Repair, IT, security
👑 *VIP Services* - Exclusive 24/7 service

Just send me a message with your request and I'll get started!
    `;
    
    bot.sendMessage(userId, welcomeMessage, {
        parse_mode: 'Markdown',
        reply_markup: {
            inline_keyboard: [
                [{text: "🏠 Home Services", callback_data: "service_home"}],
                [{text: "🏢 Business Services", callback_data: "service_business"}],
                [{text: "👤 Personal Services", callback_data: "service_personal"}],
                [{text: "🔧 Technical Services", callback_data: "service_tech"}],
                [{text: "👑 VIP Services", callback_data: "service_vip"}]
            ]
        }
    });
});

bot.onText(/\/help/, (msg) => {
    const helpMessage = `
📚 *TURBOTBOT Help*

How to use the bot:
1. Select a service category from the menu
2. Specify the details of your task
3. Indicate urgency level
4. Tell us about your preferences
5. Provide contact information for follow-up

We'll contact you within ${config.response_time} seconds!

📞 Support: ${config.contacts}
    `;
    
    bot.sendMessage(msg.from.id, helpMessage, { parse_mode: 'Markdown' });
});

bot.onText(/\/status/, (msg) => {
    const userId = msg.from.id;
    const state = getUserState(userId);
    
    const statusMessage = `
📊 *Your Current Request Status*

Step: ${getStepName(state.step)}
Category: ${state.service_type ? getServiceName(state.service_type) : 'Not selected'}
Subcategory: ${state.subservice || 'Not selected'}
Urgency: ${state.urgency ? getUrgencyName(state.urgency) : 'Not specified'}

If you want to start over, send /start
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
        bot.answerCallbackQuery(callbackQuery.id, { text: 'An error occurred', show_alert: true });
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

Select a service:
    `;
    
    const keyboard = subservices.map(subservice => {
        const subInfo = serviceInfo.subservices.find(s => s.id === subservice);
        return [{text: subInfo.name, callback_data: `subservice_${subservice}`}];
    });
    
    keyboard.push([{text: "🔙 Back", callback_data: 'restart'}]);
    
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
⏰ *Urgency*

${URGENCY[urgencyType].description}

Now, please tell us more about your task:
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
💰 *Budget*

${PRICING.tiers[budgetType.replace('budget_', '')].description}

Do you have any special requirements or preferences?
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
        bot.answerCallbackQuery(callbackQuery.id, { text: 'Please fill in all fields', show_alert: true });
        return;
    }
    
    // Create request ID
    const requestId = generateRequestId(userId, state);
    
    // Send to admin chat
    const adminMessage = `
🆕 *New TURBOTBOT Request*

ID: ${requestId}
Client: ${userId}
Category: ${getServiceName(state.service_type)}
Service: ${state.subservice}
Urgency: ${getUrgencyName(state.urgency)}
Budget: ${getBudgetName(state.budget)}
Details: ${state.details}
Preferences: ${state.preferences}
Contacts: ${state.contact}
Time: ${new Date().toLocaleString('en-US')}
    `;
    
    bot.sendMessage(config.group_chat_id, adminMessage, {
        parse_mode: 'Markdown',
        message_thread_id: config.leads_topic_id
    });
    
    // Confirm to user
    bot.answerCallbackQuery(callbackQuery.id, { text: 'Request submitted!' });
    
    const confirmationMessage = `
✅ *Your request has been accepted!*

ID: ${requestId}

We'll contact you within ${config.response_time} seconds.

📞 ${config.contacts}
    `;
    
    bot.sendMessage(userId, confirmationMessage, { parse_mode: 'Markdown' });
    
    // Reset state
    resetUserState(userId);
}

// === UTILITY FUNCTIONS ===
function getStepName(step) {
    const stepNames = [
        'Service Selection',
        'Subservice Selection',
        'Urgency Level',
        'Task Details',
        'Budget Selection',
        'Preferences',
        'Contact Information',
        'Confirmation'
    ];
    return stepNames[step] || 'Unknown Step';
}

function getServiceName(serviceType) {
    const names = ['Home Services', 'Business Services', 'Personal Services', 'Technical Services', 'VIP Services'];
    return names[serviceType] || 'Unknown Service';
}

function getUrgencyName(urgency) {
    const names = ['Immediate', 'Today', 'Tomorrow', 'This Week', 'Flexible'];
    return names[urgency] || 'Not Specified';
}

function getBudgetName(budget) {
    const names = ['Basic', 'Standard', 'Premium', 'VIP'];
    return names[budget] || 'Not Specified';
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
console.log("🚀 Starting TURBOTBOT CONCIERGE...");
validateLaw();
console.log("✅ TURBOTBOT started successfully");

// === GRACEFUL SHUTDOWN ===
process.on('SIGINT', () => {
    console.log("🛑 Shutting down TURBOTBOT...");
    bot.stopPolling();
    process.exit(0);
});

process.on('SIGTERM', () => {
    console.log("🛑 Shutting down TURBOTBOT...");
    bot.stopPolling();
    process.exit(0);
});