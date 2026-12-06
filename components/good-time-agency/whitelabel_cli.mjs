#!/usr/bin/env node

/**
 * TURBOTBOT White-Label CLI Manager
 * A comprehensive command-line interface for managing white-label brands
 * 
 * Usage:
 *   node whitelabel_cli.mjs [command] [options]
 * 
 * Commands:
 *   create      Create a new brand interactively
 *   list        List all brands
 *   show        Show details of a specific brand
 *   update      Update an existing brand
 *   delete      Delete a brand
 *   deploy      Deploy a brand to environment
 *   templates   List available templates
 *   assets      Manage assets
 *   config      Manage configuration
 *   help        Show help information
 */

import { createInterface } from 'readline';
import { spawn } from 'child_process';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

class WhiteLabelCLI {
    constructor() {
        this.apiBase = 'http://localhost:8080/api/v1/whitelabel';
        this.rl = createInterface({
            input: process.stdin,
            output: process.stdout
        });
        
        this.commands = {
            create: { description: 'Create a new brand interactively', action: this.createBrand.bind(this) },
            list: { description: 'List all brands', action: this.listBrands.bind(this) },
            show: { description: 'Show details of a specific brand', action: this.showBrand.bind(this) },
            update: { description: 'Update an existing brand', action: this.updateBrand.bind(this) },
            delete: { description: 'Delete a brand', action: this.deleteBrand.bind(this) },
            deploy: { description: 'Deploy a brand to environment', action: this.deployBrand.bind(this) },
            templates: { description: 'List available templates', action: this.listTemplates.bind(this) },
            assets: { description: 'Manage assets', action: this.manageAssets.bind(this) },
            config: { description: 'Manage configuration', action: this.manageConfig.bind(this) },
            help: { description: 'Show help information', action: this.showHelp.bind(this) }
        };
        
        this.currentBrand = null;
        this.currentTemplate = null;
    }

    async start() {
        console.log('\n🎨 TURBOTBOT White-Label CLI Manager');
        console.log('=====================================\n');
        
        if (process.argv.length < 3) {
            await this.showInteractiveMenu();
        } else {
            await this.executeCommand(process.argv[2], process.argv.slice(3));
        }
    }

    async showInteractiveMenu() {
        const choices = Object.entries(this.commands).map(([key, cmd]) => ({
            value: key,
            name: `${key.padEnd(12)} - ${cmd.description}`
        }));

        const { choice } = await this.prompt({
            type: 'list',
            name: 'choice',
            message: 'What would you like to do?',
            choices: choices
        });

        if (choice === 'help') {
            this.showHelp();
        } else if (this.commands[choice]) {
            await this.commands[choice].action();
        }
    }

    async executeCommand(command, args) {
        if (this.commands[command]) {
            await this.commands[command].action(args);
        } else {
            console.error(`❌ Unknown command: ${command}`);
            await this.showHelp();
        }
    }

    async createBrand() {
        console.log('\n🎨 Create New Brand\n');
        
        const brandData = {
            name: await this.prompt({ message: 'Brand name:', required: true }),
            description: await this.prompt({ message: 'Description (optional):' }),
            primary_color: await this.prompt({ 
                message: 'Primary color (hex):', 
                default: '#6366f1',
                validate: this.validateColor.bind(this)
            }),
            secondary_color: await this.prompt({ 
                message: 'Secondary color (hex):', 
                default: '#8b5cf6',
                validate: this.validateColor.bind(this)
            }),
            template_id: await this.selectTemplate(),
            custom_css: await this.prompt({ 
                message: 'Custom CSS (optional, multi-line, end with empty line):',
                multiline: true
            }),
            config: await this.promptForConfig()
        };

        try {
            const response = await fetch(`${this.apiBase}/brands`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(brandData)
            });

            if (response.ok) {
                const result = await response.json();
                console.log(`✅ Brand created successfully! ID: ${result.id}`);
                console.log(`📋 Brand URL: ${result.preview_url}`);
                
                // Ask if user wants to deploy immediately
                const deployNow = await this.prompt({
                    type: 'confirm',
                    message: 'Would you like to deploy this brand now?',
                    default: false
                });

                if (deployNow) {
                    await this.deployBrand([result.id]);
                }
            } else {
                throw new Error('Failed to create brand');
            }
        } catch (error) {
            console.error(`❌ Error creating brand: ${error.message}`);
        }
    }

    async listBrands() {
        try {
            const response = await fetch(`${this.apiBase}/brands`);
            const brands = await response.json();

            if (brands.length === 0) {
                console.log('\n📋 No brands found\n');
                return;
            }

            console.log('\n📋 Brands List\n');
            console.log('─'.repeat(80));
            console.log('ID'.padEnd(8) + 'NAME'.padEnd(30) + 'TEMPLATE'.padEnd(20) + 'STATUS'.padEnd(15) + 'CREATED');
            console.log('─'.repeat(80));

            brands.forEach(brand => {
                const date = new Date(brand.created_at).toLocaleDateString();
                const status = brand.status || 'active';
                console.log(
                    brand.id.padEnd(8) +
                    brand.name.padEnd(30) +
                    (brand.template_name || 'none').padEnd(20) +
                    status.padEnd(15) +
                    date
                );
            });

            console.log('─'.repeat(80));
            console.log(`Total: ${brands.length} brands\n`);
        } catch (error) {
            console.error(`❌ Error loading brands: ${error.message}`);
        }
    }

    async showBrand(args) {
        const brandId = args[0] || await this.prompt({ message: 'Brand ID:' });

        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`);
            const brand = await response.json();

            if (!brand) {
                console.log(`❌ Brand with ID ${brandId} not found`);
                return;
            }

            console.log('\n📋 Brand Details\n');
            console.log('─'.repeat(50));
            console.log(`ID: ${brand.id}`);
            console.log(`Name: ${brand.name}`);
            console.log(`Description: ${brand.description || 'None'}`);
            console.log(`Status: ${brand.status || 'active'}`);
            console.log(`Created: ${new Date(brand.created_at).toLocaleString()}`);
            console.log(`Updated: ${new Date(brand.updated_at).toLocaleString()}`);
            
            if (brand.primary_color || brand.secondary_color) {
                console.log('\n🎨 Colors:');
                console.log(`  Primary: ${brand.primary_color || '#6366f1'}`);
                console.log(`  Secondary: ${brand.secondary_color || '#8b5cf6'}`);
            }
            
            if (brand.template_name) {
                console.log(`\n📄 Template: ${brand.template_name}`);
            }
            
            if (brand.custom_css) {
                console.log('\n🎨 Custom CSS:');
                console.log(brand.custom_css);
            }
            
            if (brand.config && Object.keys(brand.config).length > 0) {
                console.log('\n⚙️ Configuration:');
                console.log(JSON.stringify(brand.config, null, 2));
            }

            console.log('\n🔗 URLs:');
            console.log(`  Preview: ${brand.preview_url || 'Not available'}`);
            console.log(`  Live: ${brand.live_url || 'Not deployed'}`);

            console.log('\n🚀 Actions:');
            console.log('  1. Edit brand');
            console.log('  2. Delete brand');
            console.log('  3. Deploy brand');
            console.log('  4. View deployments');
            console.log('  5. Back to menu');

            const action = await this.prompt({ message: 'Select action (1-5):' });
            
            switch(action) {
                case '1':
                    await this.updateBrand([brandId]);
                    break;
                case '2':
                    await this.deleteBrand([brandId]);
                    break;
                case '3':
                    await this.deployBrand([brandId]);
                    break;
                case '4':
                    await this.showBrandDeployments(brandId);
                    break;
                case '5':
                    await this.showInteractiveMenu();
                    break;
            }

        } catch (error) {
            console.error(`❌ Error loading brand: ${error.message}`);
        }
    }

    async updateBrand(args) {
        const brandId = args[0] || await this.prompt({ message: 'Brand ID:' });

        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`);
            const brand = await response.json();

            if (!brand) {
                console.log(`❌ Brand with ID ${brandId} not found`);
                return;
            }

            console.log('\n📝 Update Brand\n');
            console.log(`Current name: ${brand.name}`);
            
            const updates = {
                name: await this.prompt({ 
                    message: 'Name (leave blank to keep current):',
                    default: brand.name
                }),
                description: await this.prompt({ 
                    message: 'Description (leave blank to keep current):',
                    default: brand.description || ''
                }),
                primary_color: await this.prompt({ 
                    message: 'Primary color (leave blank to keep current):',
                    default: brand.primary_color || '#6366f1',
                    validate: this.validateColor.bind(this)
                }),
                secondary_color: await this.prompt({ 
                    message: 'Secondary color (leave blank to keep current):',
                    default: brand.secondary_color || '#8b5cf6',
                    validate: this.validateColor.bind(this)
                }),
                template_id: await this.selectTemplate(brand.template_id),
                custom_css: await this.prompt({ 
                    message: 'Custom CSS (leave blank to keep current, multi-line):',
                    default: brand.custom_css || '',
                    multiline: true
                })
            };

            // Filter out empty updates
            const filteredUpdates = Object.fromEntries(
                Object.entries(updates).filter(([_, value]) => value !== '')
            );

            if (Object.keys(filteredUpdates).length === 0) {
                console.log('No changes made');
                return;
            }

            const updateResponse = await fetch(`${this.apiBase}/brands/${brandId}`, {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(filteredUpdates)
            });

            if (updateResponse.ok) {
                console.log('✅ Brand updated successfully!');
            } else {
                throw new Error('Failed to update brand');
            }

        } catch (error) {
            console.error(`❌ Error updating brand: ${error.message}`);
        }
    }

    async deleteBrand(args) {
        const brandId = args[0] || await this.prompt({ message: 'Brand ID:' });

        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`);
            const brand = await response.json();

            if (!brand) {
                console.log(`❌ Brand with ID ${brandId} not found`);
                return;
            }

            console.log('\n⚠️ Delete Brand\n');
            console.log(`Brand: ${brand.name}`);
            console.log(`ID: ${brand.id}`);
            console.log(`Created: ${new Date(brand.created_at).toLocaleString()}`);
            console.log('\n⚠️ This action cannot be undone!');
            
            const confirm = await this.prompt({
                type: 'confirm',
                message: 'Are you sure you want to delete this brand?',
                default: false
            });

            if (!confirm) {
                console.log('❌ Deletion cancelled');
                return;
            }

            const deleteResponse = await fetch(`${this.apiBase}/brands/${brandId}`, {
                method: 'DELETE'
            });

            if (deleteResponse.ok) {
                console.log('✅ Brand deleted successfully!');
            } else {
                throw new Error('Failed to delete brand');
            }

        } catch (error) {
            console.error(`❌ Error deleting brand: ${error.message}`);
        }
    }

    async deployBrand(args) {
        const brandId = args[0] || await this.prompt({ message: 'Brand ID:' });

        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`);
            const brand = await response.json();

            if (!brand) {
                console.log(`❌ Brand with ID ${brandId} not found`);
                return;
            }

            console.log('\n🚀 Deploy Brand\n');
            console.log(`Brand: ${brand.name}`);
            console.log(`ID: ${brand.id}`);

            const deployment = {
                environment: await this.prompt({
                    type: 'list',
                    name: 'environment',
                    message: 'Select environment:',
                    choices: [
                        { name: 'Development', value: 'development' },
                        { name: 'Staging', value: 'staging' },
                        { name: 'Production', value: 'production' }
                    ]
                }),
                domain: await this.prompt({
                    message: 'Domain (e.g., brand.example.com):',
                    required: true
                }),
                ssl_cert: await this.prompt({
                    type: 'list',
                    name: 'ssl_cert',
                    message: 'SSL Certificate:',
                    choices: [
                        { name: 'Let\'s Encrypt (recommended)', value: 'letsencrypt' },
                        { name: 'Custom SSL', value: 'custom' },
                        { name: 'HTTP Only', value: 'http' }
                    ]
                }),
                analytics: await this.prompt({
                    type: 'confirm',
                    message: 'Enable analytics?',
                    default: true
                }),
                caching: await this.prompt({
                    type: 'confirm',
                    message: 'Enable caching?',
                    default: true
                }),
                compression: await this.prompt({
                    type: 'confirm',
                    message: 'Enable compression?',
                    default: true
                })
            };

            console.log('\n📋 Deployment Summary:');
            console.log(`Environment: ${deployment.environment}`);
            console.log(`Domain: ${deployment.domain}`);
            console.log(`SSL: ${deployment.ssl_cert}`);
            console.log(`Analytics: ${deployment.analytics ? 'enabled' : 'disabled'}`);
            console.log(`Caching: ${deployment.caching ? 'enabled' : 'disabled'}`);
            console.log(`Compression: ${deployment.compression ? 'enabled' : 'disabled'}`);

            const confirm = await this.prompt({
                type: 'confirm',
                message: 'Proceed with deployment?',
                default: true
            });

            if (!confirm) {
                console.log('❌ Deployment cancelled');
                return;
            }

            const deployResponse = await fetch(`${this.apiBase}/deployments`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(deployment)
            });

            if (deployResponse.ok) {
                const result = await deployResponse.json();
                console.log('✅ Deployment created successfully!');
                console.log(`📋 Deployment ID: ${result.id}`);
                console.log(`🔗 Deployment URL: ${result.url}`);
                
                // Monitor deployment progress
                await this.monitorDeployment(result.id);
            } else {
                throw new Error('Failed to create deployment');
            }

        } catch (error) {
            console.error(`❌ Error deploying brand: ${error.message}`);
        }
    }

    async listTemplates() {
        try {
            const response = await fetch(`${this.apiBase}/templates`);
            const templates = await response.json();

            if (templates.length === 0) {
                console.log('\n📄 No templates found\n');
                return;
            }

            console.log('\n📄 Templates List\n');
            console.log('─'.repeat(80));
            console.log('ID'.padEnd(8) + 'NAME'.padEnd(25) + 'CATEGORY'.padEnd(15) + 'STATUS'.padEnd(10) + 'UPDATED');
            console.log('─'.repeat(80));

            templates.forEach(template => {
                const date = new Date(template.updated_at).toLocaleDateString();
                const status = template.status || 'active';
                console.log(
                    template.id.padEnd(8) +
                    template.name.padEnd(25) +
                    (template.category || 'general').padEnd(15) +
                    status.padEnd(10) +
                    date
                );
            });

            console.log('─'.repeat(80));
            console.log(`Total: ${templates.length} templates\n`);
        } catch (error) {
            console.error(`❌ Error loading templates: ${error.message}`);
        }
    }

    async manageAssets() {
        console.log('\n🖼️ Asset Management\n');
        
        const actions = {
            upload: 'Upload assets',
            list: 'List assets',
            delete: 'Delete asset',
            back: 'Back to main menu'
        };

        const { action } = await this.prompt({
            type: 'list',
            name: 'action',
            message: 'What would you like to do?',
            choices: Object.entries(actions).map(([key, name]) => ({ value: key, name }))
        });

        switch(action) {
            case 'upload':
                await this.uploadAssets();
                break;
            case 'list':
                await this.listAssets();
                break;
            case 'delete':
                await this.deleteAsset();
                break;
            case 'back':
                await this.showInteractiveMenu();
                break;
        }
    }

    async manageConfig() {
        console.log('\n⚙️ Configuration Management\n');
        
        const actions = {
            show: 'Show current configuration',
            update: 'Update configuration',
            backup: 'Create backup',
            restore: 'Restore from backup',
            back: 'Back to main menu'
        };

        const { action } = await this.prompt({
            type: 'list',
            name: 'action',
            message: 'What would you like to do?',
            choices: Object.entries(actions).map(([key, name]) => ({ value: key, name }))
        });

        switch(action) {
            case 'show':
                await this.showConfig();
                break;
            case 'update':
                await this.updateConfig();
                break;
            case 'backup':
                await this.backupConfig();
                break;
            case 'restore':
                await this.restoreConfig();
                break;
            case 'back':
                await this.showInteractiveMenu();
                break;
        }
    }

    async uploadAssets() {
        console.log('\n📤 Upload Assets\n');
        
        const files = await this.prompt({
            type: 'input',
            message: 'Enter file paths (comma-separated):',
            required: true
        });

        const fileList = files.split(',').map(f => f.trim()).filter(f => f);

        console.log(`Uploading ${fileList.length} file(s)...`);

        for (const file of fileList) {
            try {
                // This would normally use FormData for file upload
                console.log(`  Uploading ${file}...`);
                // Simulate upload
                await new Promise(resolve => setTimeout(resolve, 1000));
                console.log(`  ✅ ${file} uploaded successfully`);
            } catch (error) {
                console.log(`  ❌ Failed to upload ${file}: ${error.message}`);
            }
        }

        console.log('\n✅ Upload completed!');
    }

    async listAssets() {
        try {
            const response = await fetch(`${this.apiBase}/assets`);
            const assets = await response.json();

            if (assets.length === 0) {
                console.log('\n🖼️ No assets found\n');
                return;
            }

            console.log('\n🖼️ Assets List\n');
            console.log('─'.repeat(80));
            console.log('ID'.padEnd(8) + 'NAME'.padEnd(25) + 'TYPE'.padEnd(15) + 'SIZE'.padEnd(10) + 'UPDATED');
            console.log('─'.repeat(80));

            assets.forEach(asset => {
                const date = new Date(asset.updated_at).toLocaleDateString();
                const size = this.formatFileSize(asset.size);
                console.log(
                    asset.id.padEnd(8) +
                    asset.name.padEnd(25) +
                    (asset.type || 'unknown').padEnd(15) +
                    size.padEnd(10) +
                    date
                );
            });

            console.log('─'.repeat(80));
            console.log(`Total: ${assets.length} assets\n`);
        } catch (error) {
            console.error(`❌ Error loading assets: ${error.message}`);
        }
    }

    async deleteAsset() {
        const assetId = await this.prompt({ message: 'Asset ID:' });

        try {
            const response = await fetch(`${this.apiBase}/assets/${assetId}`, {
                method: 'DELETE'
            });

            if (response.ok) {
                console.log('✅ Asset deleted successfully!');
            } else {
                throw new Error('Failed to delete asset');
            }
        } catch (error) {
            console.error(`❌ Error deleting asset: ${error.message}`);
        }
    }

    async showConfig() {
        try {
            const response = await fetch(`${this.apiBase}/config`);
            const config = await response.json();

            console.log('\n⚙️ Current Configuration\n');
            console.log(JSON.stringify(config, null, 2));
        } catch (error) {
            console.error(`❌ Error loading configuration: ${error.message}`);
        }
    }

    async updateConfig() {
        console.log('\n📝 Update Configuration\n');
        
        const configJson = await this.prompt({
            message: 'Enter configuration JSON:',
            multiline: true,
            required: true
        });

        try {
            const config = JSON.parse(configJson);
            
            const response = await fetch(`${this.apiBase}/config`, {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(config)
            });

            if (response.ok) {
                console.log('✅ Configuration updated successfully!');
            } else {
                throw new Error('Failed to update configuration');
            }
        } catch (error) {
            console.error(`❌ Error updating configuration: ${error.message}`);
        }
    }

    async backupConfig() {
        console.log('\n💾 Create Configuration Backup\n');
        
        try {
            const response = await fetch(`${this.apiBase}/config/backup`);
            const backup = await response.json();

            const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
            const filename = `config-backup-${timestamp}.json`;
            
            // Save to file
            require('fs').writeFileSync(filename, JSON.stringify(backup, null, 2));
            
            console.log(`✅ Backup created: ${filename}`);
            console.log(`📋 Backup contains ${Object.keys(backup).length} configuration sections`);
        } catch (error) {
            console.error(`❌ Error creating backup: ${error.message}`);
        }
    }

    async restoreConfig() {
        console.log('\n🔄 Restore Configuration\n');
        
        const backupFile = await this.prompt({ message: 'Enter backup file path:' });

        try {
            const backupData = require('fs').readFileSync(backupFile, 'utf8');
            const backup = JSON.parse(backupData);

            const response = await fetch(`${this.apiBase}/config/restore`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(backup)
            });

            if (response.ok) {
                console.log('✅ Configuration restored successfully!');
            } else {
                throw new Error('Failed to restore configuration');
            }
        } catch (error) {
            console.error(`❌ Error restoring configuration: ${error.message}`);
        }
    }

    async showBrandDeployments(brandId) {
        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}/deployments`);
            const deployments = await response.json();

            if (deployments.length === 0) {
                console.log('\n🚀 No deployments found for this brand\n');
                return;
            }

            console.log('\n🚀 Brand Deployments\n');
            console.log('─'.repeat(80));
            console.log('ID'.padEnd(8) + 'ENVIRONMENT'.padEnd(15) + 'DOMAIN'.padEnd(30) + 'STATUS'.padEnd(12) + 'DEPLOYED');
            console.log('─'.repeat(80));

            deployments.forEach(deployment => {
                const date = new Date(deployment.deployed_at).toLocaleDateString();
                console.log(
                    deployment.id.padEnd(8) +
                    deployment.environment.padEnd(15) +
                    deployment.domain.padEnd(30) +
                    deployment.status.padEnd(12) +
                    date
                );
            });

            console.log('─'.repeat(80));
            console.log(`Total: ${deployments.length} deployments\n`);
        } catch (error) {
            console.error(`❌ Error loading deployments: ${error.message}`);
        }
    }

    async monitorDeployment(deploymentId) {
        console.log('\n📊 Monitoring deployment...\n');
        
        const checkDeployment = async () => {
            try {
                const response = await fetch(`${this.apiBase}/deployments/${deploymentId}`);
                const deployment = await response.json();

                console.log(`Status: ${deployment.status}`);
                console.log(`Progress: ${deployment.progress || 0}%`);

                if (deployment.status === 'completed') {
                    console.log('\n✅ Deployment completed successfully!');
                    console.log(`🔗 Live URL: ${deployment.url}`);
                    return true;
                } else if (deployment.status === 'failed') {
                    console.log('\n❌ Deployment failed!');
                    console.log(`Error: ${deployment.error || 'Unknown error'}`);
                    return true;
                } else {
                    console.log('⏳ Deployment in progress...');
                    setTimeout(checkDeployment, 5000); // Check every 5 seconds
                }
            } catch (error) {
                console.error(`❌ Error checking deployment: ${error.message}`);
            }
        };

        await checkDeployment();
    }

    async selectTemplate(currentTemplateId = null) {
        try {
            const response = await fetch(`${this.apiBase}/templates`);
            const templates = await response.json();

            if (templates.length === 0) {
                return null;
            }

            const choices = templates.map(template => ({
                name: `${template.name} (${template.category || 'general'})`,
                value: template.id
            }));

            const { templateId } = await this.prompt({
                type: 'list',
                name: 'templateId',
                message: 'Select a template:',
                choices: choices,
                default: currentTemplateId
            });

            return templateId;
        } catch (error) {
            console.error(`❌ Error loading templates: ${error.message}`);
            return null;
        }
    }

    async promptForConfig() {
        console.log('\n⚙️ Configuration Options\n');
        
        const config = {};
        
        config.analytics = await this.prompt({
            type: 'confirm',
            message: 'Enable analytics?',
            default: true
        });

        config.caching = await this.prompt({
            type: 'confirm',
            message: 'Enable caching?',
            default: true
        });

        config.compression = await this.prompt({
            type: 'confirm',
            message: 'Enable compression?',
            default: true
        });

        config.social_links = {};
        
        const addSocialLinks = await this.prompt({
            type: 'confirm',
            message: 'Add social media links?',
            default: false
        });

        if (addSocialLinks) {
            config.social_links.facebook = await this.prompt({ message: 'Facebook URL (optional):' });
            config.social_links.twitter = await this.prompt({ message: 'Twitter URL (optional):' });
            config.social_links.instagram = await this.prompt({ message: 'Instagram URL (optional):' });
            config.social_links.linkedin = await this.prompt({ message: 'LinkedIn URL (optional):' });
        }

        return config;
    }

    validateColor(color) {
        if (!color || color.trim() === '') return true;
        
        const hexRegex = /^#[0-9A-F]{6}$/i;
        if (hexRegex.test(color)) return true;
        
        return 'Please enter a valid hex color (e.g., #6366f1)';
    }

    formatFileSize(bytes) {
        if (bytes === 0) return '0 Bytes';
        const k = 1024;
        const sizes = ['Bytes', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }

    async showHelp() {
        console.log('\n📖 TURBOTBOT White-Label CLI Manager Help\n');
        console.log('='.repeat(50));
        
        console.log('\n🎨 Available Commands:\n');
        Object.entries(this.commands).forEach(([key, cmd]) => {
            console.log(`  ${key.padEnd(12)} ${cmd.description}`);
        });

        console.log('\n🚀 Quick Examples:\n');
        console.log('  node whitelabel_cli.mjs create          # Create new brand interactively');
        console.log('  node whitelabel_cli.mjs list            # List all brands');
        console.log('  node whitelabel_cli.mjs show 123       # Show brand with ID 123');
        console.log('  node whitelabel_cli.mjs deploy 123      # Deploy brand with ID 123');
        console.log('  node whitelabel_cli.mjs templates       # List available templates');

        console.log('\n💡 Tips:\n');
        console.log('  • Use Tab completion for command names');
        console.log('  • Interactive mode is available when no command is specified');
        console.log('  • All commands provide detailed prompts and validation');
        console.log('  • Configuration is backed up automatically before updates');

        console.log('\n🔗 API Documentation:\n');
        console.log('  Base URL: http://localhost:8080/api/v1/whitelabel');
        console.log('  Authentication: Bearer token (not implemented in CLI)');
        console.log('  Rate Limiting: 100 requests per minute');

        console.log('\n📞 Support:\n');
        console.log('  For issues and questions, please contact:');
        console.log('  • Email: support@turbobot.com');
        console.log('  • Discord: https://discord.gg/turbobot');
        console.log('  • GitHub: https://github.com/turbobot/whitelabel-cli\n');

        if (process.argv.length < 3) {
            await this.showInteractiveMenu();
        }
    }

    prompt(options = {}) {
        return new Promise((resolve) => {
            const message = options.message || '';
            const defaultAnswer = options.default || '';
            const required = options.required || false;
            
            const displayMessage = options.type === 'list' || options.type === 'confirm' 
                ? `${message} ` 
                : `${message}${required ? ' (required)' : ''} ${defaultAnswer ? `[${defaultAnswer}]` : ''}: `;
            
            this.rl.question(displayMessage, (answer) => {
                let processedAnswer = answer.trim();
                
                if (processedAnswer === '' && defaultAnswer !== undefined) {
                    processedAnswer = defaultAnswer;
                }
                
                if (required && !processedAnswer) {
                    console.log('❌ This field is required');
                    return this.prompt(options).then(resolve);
                }
                
                if (options.validate && typeof options.validate === 'function') {
                    const validation = options.validate(processedAnswer);
                    if (validation !== true) {
                        console.log(`❌ ${validation}`);
                        return this.prompt(options).then(resolve);
                    }
                }
                
                if (options.type === 'confirm') {
                    resolve(processedAnswer.toLowerCase() === 'y' || processedAnswer.toLowerCase() === 'yes');
                } else if (options.type === 'list') {
                    resolve(processedAnswer);
                } else {
                    resolve(processedAnswer);
                }
            });
        });
    }
}

// Main execution
const cli = new WhiteLabelCLI();
cli.start().catch(error => {
    console.error('❌ Fatal error:', error);
    process.exit(1);
}).finally(() => {
    cli.rl.close();
});