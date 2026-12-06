#!/usr/bin/env node
/**
 * TURBOBOT MIGRATION SCRIPT - Automatic migration from Woody Weed Bot
 * 
 * This script automatically migrates from Woody Weed Bot to TURBOBOT
 * while preserving existing data and functionality.
 */

import { execSync, spawn } from 'node:child_process';
import { readFileSync, writeFileSync, existsSync, copyFileSync, mkdirSync } from 'node:fs';
import { join, dirname, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TurboBotDeployer } from './DEPLOYMENT_SCRIPT.mjs';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Configuration
const CONFIG = {
    repo: '/Users/playra/woody-weed-bot',
    backupDir: '/Users/playra/woody-weed-bot-backup',
    t27Dir: '/Users/playra/t27',
    configPath: join(__dirname, 'turbobot_config.json'),
    specPath: join(__dirname, 'turbobot_concierge.t27'),
    orchestrationPath: join(__dirname, 'turbobot_orchestration.t27'),
    hostPath: join(__dirname, 'turbobot_host.mjs'),
    oldConfigPath: join(__dirname, 'config.json'),
    oldHostPath: join(__dirname, 'bot_host.mjs'),
    genDir: join(__dirname, 'gen/js'),
    deployTarget: process.env.DEPLOY_TARGET || 'local',
    environment: process.env.NODE_ENV || 'production'
};

// Migration states
const MIGRATION_STATES = {
    IDLE: 'idle',
    BACKUP: 'backup',
    PREPARING: 'preparing',
    MIGRATING: 'migrating',
    TESTING: 'testing',
    COMPLETED: 'completed',
    FAILED: 'failed'
};

class TurboBotMigrator {
    constructor() {
        this.state = MIGRATION_STATES.IDLE;
        this.errors = [];
        this.logs = [];
        this.backupCreated = false;
        this.migrationPlan = [];
    }

    log(message, level = 'info') {
        const timestamp = new Date().toISOString();
        const logEntry = `[${timestamp}] ${level.toUpperCase()}: ${message}`;
        this.logs.push(logEntry);
        console.log(logEntry);
    }

    error(message) {
        this.errors.push(message);
        this.log(message, 'error');
    }

    async runCommand(command, options = {}) {
        try {
            this.log(`Running: ${command}`);
            const result = execSync(command, {
                encoding: 'utf8',
                stdio: 'pipe',
                ...options
            });
            this.log(`Command succeeded: ${command}`);
            return result;
        } catch (error) {
            this.error(`Command failed: ${command} - ${error.message}`);
            throw error;
        }
    }

    async createBackup() {
        this.state = MIGRATION_STATES.BACKUP;
        this.log('Creating backup of current system...');

        try {
            // Create backup directory
            if (!existsSync(CONFIG.backupDir)) {
                mkdirSync(CONFIG.backupDir, { recursive: true });
            }

            // Backup current configuration
            if (existsSync(CONFIG.oldConfigPath)) {
                copyFileSync(CONFIG.oldConfigPath, join(CONFIG.backupDir, 'config.json'));
            }

            // Backup current bot host
            if (existsSync(CONFIG.oldHostPath)) {
                copyFileSync(CONFIG.oldHostPath, join(CONFIG.backupDir, 'bot_host.mjs'));
            }

            // Backup current data
            const dataDirs = ['data', 'uploads', 'logs'];
            for (const dir of dataDirs) {
                const srcDir = join(__dirname, dir);
                if (existsSync(srcDir)) {
                    const destDir = join(CONFIG.backupDir, dir);
                    mkdirSync(destDir, { recursive: true });
                    
                    // Copy files (simplified - in production use rsync)
                    const { readdirSync, copyFileSync } = await import('node:fs');
                    const files = readdirSync(srcDir);
                    for (const file of files) {
                        copyFileSync(join(srcDir, file), join(destDir, file));
                    }
                }
            }

            // Backup git repository
            this.runCommand(`git clone ${CONFIG.repo} ${join(CONFIG.backupDir, 'repo')}`);

            this.backupCreated = true;
            this.log('Backup created successfully');
        } catch (error) {
            this.error(`Backup creation failed: ${error.message}`);
            throw error;
        }
    }

    async prepareMigration() {
        this.state = MIGRATION_STATES.PREPARING;
        this.log('Preparing migration...');

        try {
            // Check if backup exists
            if (!this.backupCreated) {
                await this.createBackup();
            }

            // Check if TURBOBOT files exist
            const requiredFiles = [
                CONFIG.configPath,
                CONFIG.specPath,
                CONFIG.orchestrationPath,
                CONFIG.hostPath
            ];

            for (const file of requiredFiles) {
                if (!existsSync(file)) {
                    throw new Error(`Required file not found: ${file}`);
                }
            }

            // Generate migration plan
            this.migrationPlan = [
                { step: 1, description: 'Stop current Woody Weed Bot service', action: this.stopOldService.bind(this) },
                { step: 2, description: 'Update configuration with legacy data', action: this.updateConfiguration.bind(this) },
                { step: 3, description: 'Generate TURBOBOT artifacts', action: this.generateArtifacts.bind(this) },
                { step: 4, description: 'Deploy TURBOBOT service', action: this.deployTurboBot.bind(this) },
                { step: 5, description: 'Test TURBOBOT functionality', action: this.testTurboBot.bind(this) },
                { step: 6, description: 'Update documentation and links', action: this.updateDocumentation.bind(this) }
            ];

            this.log('Migration preparation completed');
        } catch (error) {
            this.error(`Migration preparation failed: ${error.message}`);
            throw error;
        }
    }

    async stopOldService() {
        this.log('Stopping current Woody Weed Bot service...');

        try {
            // Stop systemd service if running
            try {
                this.runCommand('sudo systemctl stop woody-weed-bot');
                this.runCommand('sudo systemctl disable woody-weed-bot');
            } catch (error) {
                this.log('Old service not running or not found');
            }

            // Stop any running processes
            this.runCommand('pkill -f bot_host.mjs');

            this.log('Old service stopped successfully');
        } catch (error) {
            this.error(`Failed to stop old service: ${error.message}`);
            throw error;
        }
    }

    async updateConfiguration() {
        this.log('Updating configuration with legacy data...');

        try {
            // Read old configuration
            let oldConfig = {};
            if (existsSync(CONFIG.oldConfigPath)) {
                oldConfig = JSON.parse(readFileSync(CONFIG.oldConfigPath, 'utf8'));
            }

            // Read new configuration
            const newConfig = JSON.parse(readFileSync(CONFIG.configPath, 'utf8'));

            // Migrate relevant data
            if (oldConfig.token) {
                newConfig.token = oldConfig.token;
            }

            if (oldConfig.group_chat_id) {
                newConfig.group_chat_id = oldConfig.group_chat_id;
            }

            if (oldConfig.leads_topic_id) {
                newConfig.leads_topic_id = oldConfig.leads_topic_id;
            }

            if (oldConfig.owner_id) {
                newConfig.owner_id = oldConfig.owner_id;
            }

            // Add migration metadata
            newConfig.migration = {
                from: 'woody-weed-bot',
                to: 'turbobot-concierge',
                timestamp: Date.now(),
                backup_location: CONFIG.backupDir
            };

            // Write updated configuration
            writeFileSync(CONFIG.configPath, JSON.stringify(newConfig, null, 2));

            this.log('Configuration updated successfully');
        } catch (error) {
            this.error(`Configuration update failed: ${error.message}`);
            throw error;
        }
    }

    async generateArtifacts() {
        this.log('Generating TURBOBOT artifacts...');

        try {
            const t27cPath = join(CONFIG.t27Dir, 'bootstrap/target/release/t27c');
            
            // Generate JavaScript artifacts
            this.runCommand(`${t27cPath} gen-js ${CONFIG.specPath} -o ${join(CONFIG.genDir, 'turbobot_concierge.mjs')}`);
            this.runCommand(`${t27cPath} gen-js ${CONFIG.orchestrationPath} -o ${join(CONFIG.genDir, 'turbobot_orchestration.mjs')}`);
            
            // Run tests
            this.runCommand(`${t27cPath} test-report ${CONFIG.specPath}`);
            this.runCommand(`${t27cPath} test-report ${CONFIG.orchestrationPath}`);

            this.log('Artifacts generated successfully');
        } catch (error) {
            this.error(`Artifact generation failed: ${error.message}`);
            throw error;
        }
    }

    async deployTurboBot() {
        this.log('Deploying TURBOBOT service...');

        try {
            const deployer = new TurboBotDeployer();
            deployer.deployTarget = CONFIG.deployTarget;
            
            const result = await deployer.deploy();
            
            if (!result.success) {
                throw new Error(`Deployment failed: ${result.error}`);
            }

            this.log('TURBOBOT deployed successfully');
        } catch (error) {
            this.error(`TURBOBOT deployment failed: ${error.message}`);
            throw error;
        }
    }

    async testTurboBot() {
        this.log('Testing TURBOBOT functionality...');

        try {
            // Test basic functionality
            const deployer = new TurboBotDeployer();
            await deployer.test();

            // Test Telegram integration
            const config = JSON.parse(readFileSync(CONFIG.configPath, 'utf8'));
            if (!config.token) {
                throw new Error('No Telegram token configured');
            }

            // Test generated files
            const requiredFiles = [
                join(CONFIG.genDir, 'turbobot_concierge.mjs'),
                join(CONFIG.genDir, 'turbobot_orchestration.mjs')
            ];

            for (const file of requiredFiles) {
                if (!existsSync(file)) {
                    throw new Error(`Required file not found: ${file}`);
                }
            }

            this.log('TURBOTBOT tests passed successfully');
        } catch (error) {
            this.error(`TURBOTBOT testing failed: ${error.message}`);
            throw error;
        }
    }

    async updateDocumentation() {
        this.log('Updating documentation...');

        try {
            // Create migration report
            const migrationReport = {
                migration_date: new Date().toISOString(),
                from_version: 'woody-weed-bot',
                to_version: 'turbobot-concierge',
                backup_location: CONFIG.backupDir,
                services_migrated: [
                    'Telegram bot integration',
                    'Configuration management',
                    'Data storage',
                    'Monitoring and logging'
                ],
                new_features: [
                    'Expanded service categories',
                    'AI-powered service matching',
                    'Enhanced monitoring system',
                    'Improved user experience'
                ],
                breaking_changes: [
                    'Service offerings changed from weed sales to concierge services',
                    'Pricing model updated',
                    'User interface redesigned'
                ]
            };

            writeFileSync(join(__dirname, 'migration_report.json'), JSON.stringify(migrationReport, null, 2));

            // Update README
            const readmeContent = `# TURBOTBOT CONCIERGE

> 🚀 **Your personal concierge service premium-class**

This is the new TURBOTBOT service, replacing the previous Woody Weed Bot with a comprehensive concierge platform.

## 🔄 Migration Information

This project was automatically migrated from Woody Weed Bot to TURBOTBOT on ${new Date().toISOString()}.

### Migration Details
- **From**: Woody Weed Bot (weed sales)
- **To**: TURBOTBOT Concierge (premium services)
- **Backup Location**: ${CONFIG.backupDir}
- **Migration Date**: ${new Date().toISOString()}

## 🚀 Quick Start

\`\`\`bash
# Quick deployment
node QUICK_START.mjs deploy

# Check status
node QUICK_START.mjs status

# Start monitoring
node QUICK_START.mjs monitor
\`\`\`

## 📋 Services

### Available Categories
- 🏠 **Домашние услуги** - Уборка, стирка, готовка, покупки
- 🏢 **Бизнес-услуги** - Офисы, мероприятия, управление
- 👤 **Персональные услуги** - Ассистент, поручения, забота
- 🔧 **Технические услуги** - Ремонт, IT, безопасность
- 👑 **VIP-услуги** - Эксклюзивный сервис 24/7

### Features
- 🤖 AI-powered service matching
- 📊 Real-time monitoring and analytics
- 🔒 Secure and private
- 🌎 Multi-city support
- 💎 Premium quality guarantee

## 📞 Support

For support, please contact the TURBOTBOT team through the Telegram bot.

---

*This project is part of the TRINITY S³AI ecosystem.*
`;

            writeFileSync(join(__dirname, 'README.md'), readmeContent);

            this.log('Documentation updated successfully');
        } catch (error) {
            this.error(`Documentation update failed: ${error.message}`);
            throw error;
        }
    }

    async migrate() {
        try {
            await this.createBackup();
            await this.prepareMigration();
            
            this.state = MIGRATION_STATES.MIGRATING;
            this.log('Starting migration process...');

            // Execute migration plan
            for (const step of this.migrationPlan) {
                this.log(`Executing step ${step.step}: ${step.description}`);
                await step.action();
            }

            this.state = MIGRATION_STATES.COMPLETED;
            this.log('🎉 Migration completed successfully!');
            
            return {
                success: true,
                state: this.state,
                backupLocation: CONFIG.backupDir,
                logs: this.logs,
                errors: this.errors
            };
        } catch (error) {
            this.state = MIGRATION_STATES.FAILED;
            this.error(`Migration failed: ${error.message}`);
            
            return {
                success: false,
                state: this.state,
                error: error.message,
                backupLocation: CONFIG.backupDir,
                logs: this.logs,
                errors: this.errors
            };
        }
    }

    async rollback() {
        this.log('🔄 Rolling back migration...');

        try {
            // Restore from backup
            if (existsSync(CONFIG.backupDir)) {
                // Restore configuration
                if (existsSync(join(CONFIG.backupDir, 'config.json'))) {
                    copyFileSync(join(CONFIG.backupDir, 'config.json'), CONFIG.oldConfigPath);
                }

                // Restore bot host
                if (existsSync(join(CONFIG.backupDir, 'bot_host.mjs'))) {
                    copyFileSync(join(CONFIG.backupDir, 'bot_host.mjs'), CONFIG.oldHostPath);
                }

                // Restore data
                const dataDirs = ['data', 'uploads', 'logs'];
                for (const dir of dataDirs) {
                    const srcDir = join(CONFIG.backupDir, dir);
                    if (existsSync(srcDir)) {
                        const destDir = join(__dirname, dir);
                        if (!existsSync(destDir)) {
                            mkdirSync(destDir, { recursive: true });
                        }
                        
                        const { readdirSync, copyFileSync } = await import('node:fs');
                        const files = readdirSync(srcDir);
                        for (const file of files) {
                            copyFileSync(join(srcDir, file), join(destDir, file));
                        }
                    }
                }
            }

            // Stop TURBOTBOT
            try {
                this.runCommand('sudo systemctl stop turbobot');
                this.runCommand('sudo systemctl disable turbobot');
            } catch (error) {
                this.log('TURBOTBOT service not found');
            }

            // Restore Woody Weed Bot service
            this.runCommand('sudo systemctl start woody-weed-bot');
            this.runCommand('sudo systemctl enable woody-weed-bot');

            this.log('Rollback completed successfully');
        } catch (error) {
            this.error(`Rollback failed: ${error.message}`);
            throw error;
        }
    }

    getStatus() {
        return {
            state: this.state,
            backupCreated: this.backupCreated,
            migrationPlan: this.migrationPlan,
            logs: this.logs,
            errors: this.errors,
            timestamp: new Date().toISOString()
        };
    }
}

// Main execution
if (import.meta.url === `file://${process.argv[1]}`) {
    const migrator = new TurboBotMigrator();
    
    // Parse command line arguments
    const args = process.argv.slice(2);
    const command = args[0] || 'migrate';
    
    switch (command) {
        case 'migrate':
            migrator.migrate().then(result => {
                if (result.success) {
                    console.log('\n🎉 Migration completed successfully!');
                    console.log(`📁 Backup location: ${result.backupLocation}`);
                    console.log('🚀 TURBOTBOT is now ready to use!');
                    console.log('\nNext steps:');
                    console.log('1. Test the bot: node QUICK_START.mjs test');
                    console.log('2. Start monitoring: node QUICK_START.mjs monitor');
                    console.log('3. Check status: node QUICK_START.mjs status');
                } else {
                    console.error('\n❌ Migration failed:', result.error);
                    console.log('💡 Try running the migration again or check the logs.');
                }
                process.exit(result.success ? 0 : 1);
            }).catch(error => {
                console.error('Migration failed:', error);
                process.exit(1);
            });
            break;
            
        case 'rollback':
            migrator.rollback().then(() => {
                console.log('\n🔄 Rollback completed successfully!');
                console.log('Woody Weed Bot has been restored.');
                process.exit(0);
            }).catch(error => {
                console.error('Rollback failed:', error);
                process.exit(1);
            });
            break;
            
        case 'status':
            migrator.getStatus().then(status => {
                console.log(JSON.stringify(status, null, 2));
                process.exit(0);
            });
            break;
            
        default:
            console.error('Unknown command:', command);
            console.log('Available commands: migrate, rollback, status');
            process.exit(1);
    }
}

export { TurboBotMigrator, CONFIG, MIGRATION_STATES };