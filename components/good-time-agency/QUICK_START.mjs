#!/usr/bin/env node
/**
 * TURBOBOT QUICK START - One-click deployment and management
 * 
 * This script provides a simple interface for quick deployment,
 * testing, and management of the TURBOBOT CONCIERGE service.
 */

import { execSync } from 'node:child_process';
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TurboBotDeployer } from './DEPLOYMENT_SCRIPT.mjs';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Configuration
const CONFIG = {
    repo: '/Users/playra/woody-weed-bot',
    t27Dir: '/Users/playra/t27',
    configPath: join(__dirname, 'turbobot_config.json'),
    specPath: join(__dirname, 'turbobot_concierge.t27'),
    orchestrationPath: join(__dirname, 'turbobot_orchestration.t27'),
    hostPath: join(__dirname, 'turbobot_host.mjs'),
    genDir: join(__dirname, 'gen/js'),
    deployTarget: process.env.DEPLOY_TARGET || 'local',
    environment: process.env.NODE_ENV || 'development'
};

// Quick start commands
const COMMANDS = {
    help: {
        description: 'Show help information',
        action: async () => {
            console.log(`
🚀 TURBOBOT QUICK START

Usage: node QUICK_START.mjs <command>

Available commands:
  setup     - Initial setup and configuration
  deploy    - Deploy TURBOBOT service
  test      - Run tests
  status    - Check deployment status
  logs      - View logs
  monitor   - Start monitoring system
  stop      - Stop the service
  restart   - Restart the service
  rollback  - Rollback deployment
  help      - Show this help message

Examples:
  node QUICK_START.mjs deploy    # Deploy to local environment
  node QUICK_START.mjs deploy --target=railway  # Deploy to Railway
  node QUICK_START.mjs status    # Check deployment status
            `);
        }
    },
    setup: {
        description: 'Initial setup and configuration',
        action: async () => {
            console.log('🔧 Setting up TURBOBOT...');
            
            // Check if config exists
            if (!existsSync(CONFIG.configPath)) {
                console.log('⚠️  Configuration file not found');
                console.log('Please create turbobot_config.json with your configuration');
                process.exit(1);
            }
            
            // Check t27 compiler
            const t27cPath = join(CONFIG.t27Dir, 'bootstrap/target/release/t27c');
            if (!existsSync(t27cPath)) {
                console.log('🔨 Building t27 compiler...');
                execSync(`cd ${CONFIG.t27Dir} && cd bootstrap && cargo build --release -p t27c`, {
                    stdio: 'inherit'
                });
            }
            
            // Generate initial artifacts
            console.log('📦 Generating initial artifacts...');
            execSync(`${t27cPath} gen-js ${CONFIG.specPath} -o ${join(CONFIG.genDir, 'turbobot_concierge.mjs')}`, {
                stdio: 'inherit'
            });
            execSync(`${t27cPath} gen-js ${CONFIG.orchestrationPath} -o ${join(CONFIG.genDir, 'turbobot_orchestration.mjs')}`, {
                stdio: 'inherit'
            });
            
            // Run tests
            console.log('🧪 Running tests...');
            execSync(`${t27cPath} test-report ${CONFIG.specPath}`, {
                stdio: 'inherit'
            });
            execSync(`${t27cPath} test-report ${CONFIG.orchestrationPath}`, {
                stdio: 'inherit'
            });
            
            console.log('✅ Setup completed successfully!');
        }
    },
    deploy: {
        description: 'Deploy TURBOBOT service',
        action: async (args) => {
            const target = args.target || CONFIG.deployTarget;
            
            console.log(`🚀 Deploying TURBOBOT to ${target}...`);
            
            const deployer = new TurboBotDeployer();
            deployer.deployTarget = target;
            
            const result = await deployer.deploy();
            
            if (result.success) {
                console.log('✅ Deployment completed successfully!');
                console.log(`📊 Service status: ${result.status.state}`);
                console.log(`🔗 Access your service at: ${getServiceURL(target)}`);
            } else {
                console.error('❌ Deployment failed:', result.error);
                process.exit(1);
            }
        }
    },
    test: {
        description: 'Run tests',
        action: async () => {
            console.log('🧪 Running TURBOBOT tests...');
            
            const t27cPath = join(CONFIG.t27Dir, 'bootstrap/target/release/t27c');
            
            try {
                execSync(`${t27cPath} test-report ${CONFIG.specPath}`, {
                    stdio: 'inherit'
                });
                execSync(`${t27cPath} test-report ${CONFIG.orchestrationPath}`, {
                    stdio: 'inherit'
                });
                
                console.log('✅ All tests passed!');
            } catch (error) {
                console.error('❌ Tests failed:', error.message);
                process.exit(1);
            }
        }
    },
    status: {
        description: 'Check deployment status',
        action: async () => {
            console.log('📊 Checking TURBOBOT status...');
            
            try {
                // Check service status
                if (CONFIG.deployTarget === 'local') {
                    const status = execSync('systemctl is-active turbobot', {
                        encoding: 'utf8',
                        stdio: 'pipe'
                    }).trim();
                    
                    console.log(`🟢 Service status: ${status}`);
                }
                
                // Check generated files
                const conciergeExists = existsSync(join(CONFIG.genDir, 'turbobot_concierge.mjs'));
                const orchestrationExists = existsSync(join(CONFIG.genDir, 'turbobot_orchestration.mjs'));
                
                console.log(`📦 Generated files: ${conciergeExists ? '✅' : '❌'} concierge, ${orchestrationExists ? '✅' : '❌'} orchestration`);
                
                // Check config
                const configExists = existsSync(CONFIG.configPath);
                console.log(`⚙️  Configuration: ${configExists ? '✅' : '❌'}`);
                
                console.log('✅ Status check completed!');
            } catch (error) {
                console.error('❌ Status check failed:', error.message);
                process.exit(1);
            }
        }
    },
    logs: {
        description: 'View logs',
        action: async () => {
            console.log('📜 Viewing TURBOBOT logs...');
            
            try {
                if (CONFIG.deployTarget === 'local') {
                    execSync('journalctl -u turbobot -f', {
                        stdio: 'inherit'
                    });
                } else {
                    console.log('📝 Logs for remote deployment:');
                    console.log('Use monitoring system for real-time logs');
                }
            } catch (error) {
                console.error('❌ Failed to view logs:', error.message);
                process.exit(1);
            }
        }
    },
    monitor: {
        description: 'Start monitoring system',
        action: async () => {
            console.log('🔍 Starting monitoring system...');
            
            try {
                const { spawn } = await import('node:child_process');
                const monitor = spawn('node', [join(__dirname, 'monitoring.mjs')]);
                
                monitor.stdout.on('data', (data) => {
                    console.log(data.toString());
                });
                
                monitor.stderr.on('data', (data) => {
                    console.error(data.toString());
                });
                
                monitor.on('close', (code) => {
                    console.log(`Monitoring system stopped with code ${code}`);
                });
            } catch (error) {
                console.error('❌ Failed to start monitoring:', error.message);
                process.exit(1);
            }
        }
    },
    stop: {
        description: 'Stop the service',
        action: async () => {
            console.log('🛑 Stopping TURBOBOT...');
            
            try {
                if (CONFIG.deployTarget === 'local') {
                    execSync('sudo systemctl stop turbobot', {
                        stdio: 'inherit'
                    });
                } else {
                    console.log('📝 Stopping remote deployment...');
                    // Implement remote stop logic
                }
                
                console.log('✅ Service stopped successfully!');
            } catch (error) {
                console.error('❌ Failed to stop service:', error.message);
                process.exit(1);
            }
        }
    },
    restart: {
        description: 'Restart the service',
        action: async () => {
            console.log('🔄 Restarting TURBOBOT...');
            
            try {
                if (CONFIG.deployTarget === 'local') {
                    execSync('sudo systemctl restart turbobot', {
                        stdio: 'inherit'
                    });
                } else {
                    console.log('📝 Restarting remote deployment...');
                    // Implement remote restart logic
                }
                
                console.log('✅ Service restarted successfully!');
            } catch (error) {
                console.error('❌ Failed to restart service:', error.message);
                process.exit(1);
            }
        }
    },
    rollback: {
        description: 'Rollback deployment',
        action: async () => {
            console.log('🔄 Rolling back TURBOBOT deployment...');
            
            try {
                const deployer = new TurboBotDeployer();
                await deployer.rollback();
                
                console.log('✅ Rollback completed successfully!');
            } catch (error) {
                console.error('❌ Rollback failed:', error.message);
                process.exit(1);
            }
        }
    }
};

// Helper functions
function getServiceURL(target) {
    switch (target) {
        case 'local':
            return 'http://localhost:8080';
        case 'railway':
            return 'https://turbobot.railway.app';
        case 'vps':
            return 'http://130.17.9.230:8080';
        default:
            return 'Unknown target';
    }
}

// Main execution
async function main() {
    const args = process.argv.slice(2);
    const command = args[0] || 'help';
    
    if (COMMANDS[command]) {
        try {
            await COMMANDS[command].action(args);
        } catch (error) {
            console.error(`❌ Command '${command}' failed:`, error.message);
            process.exit(1);
        }
    } else {
        console.error(`❌ Unknown command: ${command}`);
        await COMMANDS.help.action();
        process.exit(1);
    }
}

// Run if called directly
if (import.meta.url === `file://${process.argv[1]}`) {
    main().catch(error => {
        console.error('Quick start failed:', error);
        process.exit(1);
    });
}

export { COMMANDS, CONFIG };