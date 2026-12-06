#!/usr/bin/env node
/**
 * TURBOTBOT White Label Manager CLI
 * Command-line interface for brand creation and management
 */

import { existsSync, readFileSync, writeFileSync, mkdirSync, readdirSync, statSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

class WhiteLabelCLI {
    constructor() {
        this.templatesDir = join(__dirname, 'whitelabel_templates');
        this.brandsDir = join(__dirname, 'whitelabel_brands');
        this.dataDir = join(__dirname, 'whitelabel_data');
        this.t27Dir = '/Users/playra/t27';
        this.config = {
            version: '1.0.0',
            templatesDir: this.templatesDir,
            brandsDir: this.brandsDir,
            dataDir: this.dataDir,
            t27Dir: this.t27Dir,
            defaultCurrency: 'USD',
            defaultLanguage: 'en'
        };
    }

    async init() {
        console.log('🎨 Initializing TURBOTBOT White Label Manager...');
        
        // Check environment
        if (!this.checkEnvironment()) {
            console.log('❌ Environment validation failed');
            process.exit(1);
        }

        // Create directories
        this.createDirectories();

        // Load templates
        this.templates = this.loadTemplates();
        console.log(`✅ Found ${this.templates.length} templates`);
    }

    checkEnvironment() {
        if (!existsSync(this.t27Dir)) {
            console.log(`❌ T27 compiler not found at: ${this.t27Dir}`);
            return false;
        }

        const requiredDirs = [this.templatesDir, this.brandsDir, this.dataDir];
        for (const dir of requiredDirs) {
            if (!existsSync(dir)) {
                console.log(`❌ Directory not found: ${dir}`);
                return false;
            }
        }

        return true;
    }

    createDirectories() {
        const dirs = [this.dataDir, join(this.dataDir, 'temp')];
        for (const dir of dirs) {
            if (!existsSync(dir)) {
                mkdirSync(dir, { recursive: true });
                console.log(`📁 Created directory: ${dir}`);
            }
        }
    }

    loadTemplates() {
        const templates = [];
        if (existsSync(this.templatesDir)) {
            const templateDirs = readdirSync(this.templatesDir);
            for (const templateDir of templateDirs) {
                const templatePath = join(this.templatesDir, templateDir);
                if (statSync(templatePath).isDirectory()) {
                    const summary = this.loadTemplateSummary(templateDir);
                    templates.push(summary);
                }
            }
        }
        return templates;
    }

    loadTemplateSummary(templateDir) {
        const templatePath = join(this.templatesDir, templateDir);
        const configPath = join(templatePath, 'config.json');
        const previewPath = join(templatePath, 'preview.png');

        const hasPreview = existsSync(previewPath);

        if (existsSync(configPath)) {
            const configContent = readFileSync(configPath, 'utf8');
            const templateConfig = JSON.parse(configContent);

            return {
                id: templateConfig.id,
                name: templateConfig.name,
                type: templateConfig.type,
                theme: templateConfig.theme,
                version: templateConfig.version,
                hasPreview: hasPreview,
                description: templateConfig.description,
                tagline: templateConfig.tagline
            };
        }

        return {
            id: templateDir,
            name: templateDir,
            type: 'unknown',
            theme: 'default',
            version: '1.0.0',
            hasPreview: hasPreview,
            description: 'Unknown template',
            tagline: ''
        };
    }

    async run() {
        await this.init();

        const args = process.argv.slice(2);
        
        if (args.length === 0) {
            await this.interactiveMode();
        } else {
            await this.commandMode(args);
        }
    }

    async interactiveMode() {
        console.log('\n🎨 Welcome to TURBOTBOT White Label Manager!\n');

        // Show available templates
        this.showTemplates();

        // Get user input
        const brandData = await this.getUserInput();

        // Create brand
        const result = await this.createBrandFromTemplate(brandData);

        if (result.success) {
            console.log('\n✅ Brand created successfully!');
            console.log(`📋 Brand ID: ${result.brandId}`);
            console.log(`📁 Brand directory: ${join(this.brandsDir, result.brandId)}`);

            // Ask for deployment
            const deploy = await this.confirm('\n🚀 Would you like to deploy it now? (y/n)');
            if (deploy) {
                const deployResult = await this.deployBrand(result.brandId, brandData.deploymentTarget);
                if (deployResult.success) {
                    console.log(`✅ Brand deployed successfully to ${brandData.deploymentTarget}!`);
                } else {
                    console.log(`❌ Deployment failed: ${deployResult.error}`);
                }
            }
        } else {
            console.log(`❌ Brand creation failed: ${result.error}`);
        }
    }

    showTemplates() {
        console.log('\n🎨 Available Templates:\n');
        
        for (let i = 0; i < this.templates.length; i++) {
            const template = this.templates[i];
            const icon = this.getTemplateIcon(template.type);
            console.log(`${i + 1}. ${icon} ${template.name}`);
            console.log(`   ${template.description}`);
            console.log(`   Tagline: ${template.tagline}`);
            if (template.hasPreview) {
                console.log(`   📸 Preview: Available`);
            } else {
                console.log(`   📸 Preview: Not available`);
            }
            console.log('');
        }
    }

    getTemplateIcon(type) {
        const icons = {
            business: '👔',
            luxury: '💎',
            tech: '🏠',
            health: '🧘',
            education: '📚'
        };
        return icons[type] || '🎨';
    }

    async getUserInput() {
        const brandData = {
            selectedTemplate: '',
            brandName: '',
            brandTagline: '',
            brandDescription: '',
            primaryColor: '#2563eb',
            secondaryColor: '#64748b',
            deploymentTarget: 'railway'
        };

        // Get template selection
        const templateIndex = await this.askNumber(`Select template (1-${this.templates.length}): `) - 1;
        brandData.selectedTemplate = this.templates[templateIndex].id;

        // Get brand details
        brandData.brandName = await this.ask('Brand name: ');
        brandData.brandTagline = await this.ask('Tagline: ');
        brandData.brandDescription = await this.ask('Description: ');
        brandData.primaryColor = await this.ask('Primary color (hex): ', '#2563eb');
        brandData.secondaryColor = await this.ask('Secondary color (hex): ', '#64748b');
        brandData.deploymentTarget = await this.ask('Deployment target (local/railway/vps/aws/gcp/azure): ', 'railway');

        return brandData;
    }

    async ask(question, defaultValue = '') {
        return new Promise((resolve) => {
            const readline = require('readline').createInterface({
                input: process.stdin,
                output: process.stdout
            });

            const fullQuestion = defaultValue ? `${question} [${defaultValue}]: ` : `${question}: `;
            
            readline.question(fullQuestion, (answer) => {
                readline.close();
                resolve(answer || defaultValue);
            });
        });
    }

    async askNumber(question) {
        const answer = await this.ask(question);
        return parseInt(answer) || 1;
    }

    async confirm(question) {
        const answer = await this.ask(question);
        return answer.toLowerCase() === 'y';
    }

    async createBrandFromTemplate(brandData) {
        console.log('\n🚀 Creating new brand...');

        // Load template configuration
        const template = this.loadTemplate(brandData.selectedTemplate);
        if (!template) {
            return { success: false, error: 'Template not found' };
        }

        // Create brand configuration
        const brandConfig = this.createBrandConfig(template, brandData);

        // Generate brand ID
        const brandId = this.generateBrandId(brandData.brandName);

        // Create brand directory
        const brandDir = join(this.brandsDir, brandId);
        mkdirSync(brandDir, { recursive: true });

        // Save brand configuration
        const configPath = join(brandDir, 'config.json');
        writeFileSync(configPath, JSON.stringify(brandConfig, null, 2));

        // Generate assets
        this.generateBrandAssets(brandId, brandConfig);

        // Generate T27 specification
        this.generateT27Spec(brandId, brandConfig);

        // Create deployment package
        this.createDeploymentPackage(brandId, brandConfig);

        return { success: true, brandId };
    }

    loadTemplate(templateId) {
        const templatePath = join(this.templatesDir, templateId);
        const configPath = join(templatePath, 'config.json');

        if (existsSync(configPath)) {
            const configContent = readFileSync(configPath, 'utf8');
            return JSON.parse(configContent);
        }

        return null;
    }

    createBrandConfig(templateConfig, brandData) {
        const brandConfig = { ...templateConfig };
        
        brandConfig.id = '';
        brandConfig.name = brandData.brandName;
        brandConfig.tagline = brandData.brandTagline;
        brandConfig.description = brandData.brandDescription;
        brandConfig.primaryColor = brandData.primaryColor;
        brandConfig.secondaryColor = brandData.secondaryColor;
        brandConfig.createdAt = Date.now();
        brandConfig.updatedAt = Date.now();

        return brandConfig;
    }

    generateBrandAssets(brandId, config) {
        console.log('\n🎨 Generating brand assets...');

        const brandDir = join(this.brandsDir, brandId);

        // Create directories
        const dirs = ['logos', 'images', 'configs'];
        for (const dir of dirs) {
            const assetDir = join(brandDir, dir);
            if (!existsSync(assetDir)) {
                mkdirSync(assetDir, { recursive: true });
            }
        }

        // Generate logo SVG
        const logoSvg = this.generateLogoSvg(config.name, config.primaryColor);
        const logoPath = join(brandDir, 'logos', 'logo.svg');
        writeFileSync(logoPath, logoSvg);

        // Generate color scheme CSS
        const cssContent = this.generateColorSchemeCss(config.uiComponents.colorScheme);
        const cssPath = join(brandDir, 'configs', 'styles.css');
        writeFileSync(cssPath, cssContent);

        // Generate keyboard layouts
        const keyboardLayout = this.generateKeyboardLayout(config.uiComponents.keyboardLayout);
        const keyboardPath = join(brandDir, 'configs', 'keyboard.json');
        writeFileSync(keyboardPath, JSON.stringify(keyboardLayout, null, 2));

        console.log('✅ Assets generated successfully');
    }

    generateLogoSvg(name, primaryColor) {
        const text = name.split(' ').map(word => word[0]).join('').toUpperCase();
        return `<svg width="200" height="200" viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg">
  <rect width="200" height="200" fill="${primaryColor}" rx="20"/>
  <text x="100" y="100" font-family="Arial, sans-serif" font-size="60" font-weight="bold" text-anchor="middle" fill="white">${text}</text>
</svg>`;
    }

    generateColorSchemeCss(scheme) {
        return `:root {
  --primary-color: ${scheme.primary};
  --secondary-color: ${scheme.secondary};
  --accent-color: ${scheme.accent};
  --background-color: ${scheme.background};
  --text-color: ${scheme.text};
  --success-color: ${scheme.success};
  --warning-color: ${scheme.warning};
  --danger-color: ${scheme.danger};
}

body {
  background-color: var(--background-color);
  color: var(--text-color);
}

.btn-primary {
  background-color: var(--primary-color);
}

.btn-secondary {
  background-color: var(--secondary-color);
}

.accent-text {
  color: var(--accent-color);
}`;
    }

    generateKeyboardLayout(layout) {
        return layout;
    }

    generateT27Spec(brandId, config) {
        console.log('\n📝 Generating T27 specification...');

        const brandDir = join(this.brandsDir, brandId);
        const t27Spec = this.generateT27Content(config);

        const t27Path = join(brandDir, `${brandId}.t27`);
        writeFileSync(t27Path, t27Spec);

        // Compile with T27
        try {
            const { execSync } = require('child_process');
            execSync(`cd ${this.t27Dir} && node t27c compile ${t27Path}`);
            console.log('✅ T27 specification compiled successfully');
        } catch (error) {
            console.log(`❌ T27 compilation failed: ${error.message}`);
        }
    }

    generateT27Content(config) {
        const services = config.serviceCategories.map(cat => {
            const subs = cat.subcategories.map(sub => `
    pub struct ${sub.id} {
        pub base_price: u32,
        pub duration_range: [u32, u32],
        pub skills_required: []str,
        pub availability: []str,
        pub max_requests_per_day: u32,
        pub rating_required: f64
    }`).join('\n');

            return `\npub struct ${cat.id}Category {
    pub name: str,
    pub icon: str,
    pub description: str,
    pub enabled: bool,
    pub order: u32,
    pub subcategories: []${cat.id}SubCategory
}
${subs}
pub struct ${cat.id}SubCategory {
    pub id: str,
    pub name: str,
    pub description: str,
    pub base_price: u32,
    pub duration_range: [u32, u32],
    pub skills_required: []str,
    pub availability: []str,
    pub max_requests_per_day: u32,
    pub rating_required: f64
}`;
        }).join('\n');

        return `// SPDX-License-Identifier: Apache-2.0
// ${config.name} - TURBOTBOT White Label Specification
// Generated on ${new Date().toISOString()}

module ${config.name.replace(/\s+/g, '')};

${services}

pub struct BrandConfig {
    pub id: str,
    pub name: str,
    pub tagline: str,
    pub description: str,
    pub primary_color: str,
    pub secondary_color: str,
    pub accent_color: str,
    pub font_family: str,
    pub service_categories: []ServiceCategory,
    pub pricing_tiers: []PricingTier,
    pub ui_components: UIComponents
}

pub struct ServiceCategory {
    pub id: str,
    pub name: str,
    pub icon: str,
    pub description: str,
    pub enabled: bool,
    pub order: u32,
    pub subcategories: []SubCategory
}

pub struct SubCategory {
    pub id: str,
    pub name: str,
    pub description: str,
    pub base_price: u32,
    pub duration_range: [u32, u32],
    pub skills_required: []str,
    pub availability: []str,
    pub max_requests_per_day: u32,
    pub rating_required: f64
}

pub struct PricingTier {
    pub id: str,
    pub name: str,
    pub description: str,
    pub multiplier: f64,
    pub features: []str,
    pub support_level: str,
    pub response_time: u32
}

pub struct UIComponents {
    pub welcome_message: str,
    pub help_message: str,
    pub keyboard_layout: KeyboardLayout
}

pub struct KeyboardLayout {
    pub main_menu: []ButtonRow
}

pub struct ButtonRow {
    pub buttons: []Button
}

pub struct Button {
    pub text: str,
    pub callback_data: str
}

// Brand configuration
pub const BRAND_CONFIG: BrandConfig = BrandConfig{
    id: "${config.id}",
    name: "${config.name}",
    tagline: "${config.tagline}",
    description: "${config.description}",
    primary_color: "${config.primary_color}",
    secondary_color: "${config.secondary_color}",
    accent_color: "${config.accent_color}",
    font_family: "${config.font_family}",
    service_categories: [
        ${config.serviceCategories.map(cat => `${cat.id}Category{
            name: "${cat.name}",
            icon: "${cat.icon}",
            description: "${cat.description}",
            enabled: ${cat.enabled},
            order: ${cat.order},
            subcategories: [
                ${cat.subcategories.map(sub => `${cat.id}SubCategory{
                    id: "${sub.id}",
                    name: "${sub.name}",
                    description: "${sub.description}",
                    base_price: ${sub.base_price},
                    duration_range: [${sub.duration_range[0]}, ${sub.duration_range[1]}],
                    skills_required: [${sub.skills_required.map(s => `"${s}"`).join(', ')}],
                    availability: [${sub.availability.map(a => `"${a}"`).join(', ')}],
                    max_requests_per_day: ${sub.max_requests_per_day},
                    rating_required: ${sub.rating_required}
                }`).join(',\n                ')}
            ]
        }`).join(',\n        ')}
    ],
    pricing_tiers: [
        ${config.pricingTiers.map(tier => `PricingTier{
            id: "${tier.id}",
            name: "${tier.name}",
            description: "${tier.description}",
            multiplier: ${tier.multiplier},
            features: [${tier.features.map(f => `"${f}"`).join(', ')}],
            support_level: "${tier.support_level}",
            response_time: ${tier.response_time}
        }`).join(',\n        ')}
    ],
    ui_components: UIComponents{
        welcome_message: "${config.uiComponents.welcome_message}",
        help_message: "${config.uiComponents.help_message}",
        keyboard_layout: KeyboardLayout{
            main_menu: [
                ${config.uiComponents.keyboardLayout.main_menu.map(row => `ButtonRow{
                    buttons: [
                        ${row.buttons.map(btn => `Button{
                            text: "${btn.text}",
                            callback_data: "${btn.callback_data}"
                        }`).join(',\n                        ')}
                    ]
                }`).join(',\n                ')}
            ]
        }
    }
};

// Tests
brand_creation {
    assert BRAND_CONFIG.name != "";
    assert BRAND_CONFIG.id != "";
    assert BRAND_CONFIG.service_categories.length > 0;
    assert BRAND_CONFIG.pricing_tiers.length > 0;
}`;
    }

    createDeploymentPackage(brandId, config) {
        console.log('\n📦 Creating deployment package...');

        const brandDir = join(this.brandsDir, brandId);
        const packageDir = join(brandDir, 'deployment');
        mkdirSync(packageDir, { recursive: true });

        // Create deployment script
        const deployScript = this.generateDeployScript(config);
        const deployPath = join(packageDir, 'deploy.mjs');
        writeFileSync(deployPath, deployScript);

        // Create configuration file
        const deployConfig = {
            brand: config.name,
            id: config.id,
            version: config.version,
            services: config.serviceCategories.map(cat => ({
                id: cat.id,
                name: cat.name,
                enabled: cat.enabled
            })),
            deployment: {
                target: 'railway',
                environment: 'production',
                scaling: {
                    minInstances: 1,
                    maxInstances: 3,
                    autoScaling: true
                }
            }
        };

        const configPath = join(packageDir, 'config.json');
        writeFileSync(configPath, JSON.stringify(deployConfig, null, 2));

        console.log('✅ Deployment package created successfully');
    }

    generateDeployScript(config) {
        return `#!/usr/bin/env node
/**
 * Deployment script for ${config.name}
 */

import { execSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

console.log('🚀 Deploying ${config.name}...');

// Check Railway CLI
if (!existsSync('./node_modules/.bin/railway')) {
    console.log('📦 Installing Railway CLI...');
    execSync('npm install -g @railway/cli');
}

// Deploy to Railway
console.log('🚀 Deploying to Railway...');
execSync('railway deploy', { stdio: 'inherit' });

console.log('✅ Deployment completed successfully!');
console.log('📋 Your brand is now live at: https://${config.id.toLowerCase().replace(/\s+/g, '-')}.railway.app');
`;
    }

    async deployBrand(brandId, target) {
        console.log(`\n🚀 Deploying ${brandId} to ${target}...`);

        const brandDir = join(this.brandsDir, brandId);
        const deployScript = join(brandDir, 'deployment', 'deploy.mjs');

        if (existsSync(deployScript)) {
            const { execSync } = require('child_process');
            execSync(`node ${deployScript}`);
            console.log(`✅ ${brandId} deployed successfully to ${target}!`);
            return { success: true, message: 'Deployment completed' };
        } else {
            console.log('❌ Deployment script not found');
            return { success: false, error: 'Deployment script not found' };
        }
    }

    async commandMode(args) {
        if (args[0] === 'list') {
            await this.listBrands();
        } else if (args[0] === 'create') {
            await this.createBrandCommand(args.slice(1));
        } else {
            console.log('❌ Unknown command. Available commands: list, create');
        }
    }

    async listBrands() {
        console.log('\n🏢 Current Brands:\n');

        const brands = this.loadBrands();
        for (let i = 0; i < brands.length; i++) {
            const brand = brands[i];
            console.log(`${i + 1}. ${brand.name} (${brand.id})`);
            console.log(`   Type: ${brand.type} | Theme: ${brand.theme} | Status: ${brand.status}`);
            console.log('');
        }

        console.log(`📋 Listed ${brands.length} brands`);
    }

    loadBrands() {
        const brands = [];
        if (existsSync(this.brandsDir)) {
            const brandDirs = readdirSync(this.brandsDir);
            for (const brandDir of brandDirs) {
                const summary = this.loadBrandSummary(brandDir);
                brands.push(summary);
            }
        }
        return brands;
    }

    loadBrandSummary(brandDir) {
        const brandPath = join(this.brandsDir, brandDir);
        const configPath = join(brandPath, 'config.json');

        if (existsSync(configPath)) {
            const configContent = readFileSync(configPath, 'utf8');
            const brandConfig = JSON.parse(configContent);

            return {
                id: brandConfig.id,
                name: brandConfig.name,
                type: brandConfig.type,
                theme: brandConfig.theme,
                version: brandConfig.version,
                createdAt: brandConfig.createdAt,
                updatedAt: brandConfig.updatedAt,
                status: 'active'
            };
        }

        return {
            id: brandDir,
            name: brandDir,
            type: 'unknown',
            theme: 'default',
            version: '1.0.0',
            createdAt: 0,
            updatedAt: 0,
            status: 'unknown'
        };
    }

    async createBrandCommand(args) {
        const options = this.parseCreationOptions(args);
        const result = await this.createBrandFromTemplate(options);

        if (result.success) {
            console.log(`✅ Brand created: ${result.brandId}`);
        } else {
            console.log(`❌ Brand creation failed: ${result.error}`);
        }
    }

    parseCreationOptions(args) {
        const options = {
            selectedTemplate: 'business',
            brandName: 'New Brand',
            brandTagline: 'Professional Services',
            brandDescription: 'Premium concierge services',
            primaryColor: '#2563eb',
            secondaryColor: '#64748b',
            deploymentTarget: 'railway'
        };

        // Parse command line arguments
        for (let i = 0; i < args.length; i++) {
            switch (args[i]) {
                case '--template':
                    if (i + 1 < args.length) {
                        options.selectedTemplate = args[i + 1];
                        i++;
                    }
                    break;
                case '--name':
                    if (i + 1 < args.length) {
                        options.brandName = args[i + 1];
                        i++;
                    }
                    break;
                case '--tagline':
                    if (i + 1 < args.length) {
                        options.brandTagline = args[i + 1];
                        i++;
                    }
                    break;
                case '--description':
                    if (i + 1 < args.length) {
                        options.brandDescription = args[i + 1];
                        i++;
                    }
                    break;
                case '--primary-color':
                    if (i + 1 < args.length) {
                        options.primaryColor = args[i + 1];
                        i++;
                    }
                    break;
                case '--secondary-color':
                    if (i + 1 < args.length) {
                        options.secondaryColor = args[i + 1];
                        i++;
                    }
                    break;
                case '--target':
                    if (i + 1 < args.length) {
                        options.deploymentTarget = args[i + 1];
                        i++;
                    }
                    break;
            }
        }

        return options;
    }

    generateSessionId() {
        const timestamp = Date.now().toString(36);
        const random = Math.random().toString(36).substring(2, 9);
        return `session_${timestamp}_${random}`;
    }

    generateBrandId(name) {
        const cleanName = this.cleanString(name);
        const timestamp = Date.now().toString(36);
        return `brand_${cleanName}_${timestamp}`;
    }

    cleanString(input) {
        let result = '';
        for (let i = 0; i < input.length; i++) {
            const c = input[i];
            if (/[a-zA-Z0-9]/.test(c)) {
                result += c;
            } else {
                result += '-';
            }
        }
        return result.toLowerCase();
    }
}

// Run the CLI
const cli = new WhiteLabelCLI();
cli.run().catch(console.error);