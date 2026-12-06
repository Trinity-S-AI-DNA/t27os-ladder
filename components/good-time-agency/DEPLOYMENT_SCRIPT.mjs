#!/usr/bin/env node
/**
 * TURBOTBOT Deployment Script
 * Automated deployment system for TURBOTBOT white-label brands
 */

import { existsSync, readFileSync, writeFileSync, mkdirSync, readdirSync, statSync, copyFileSync } from 'fs';
import { join, dirname, relative } from 'path';
import { fileURLToPath } from 'url';
import { execSync } from 'child_process';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

class TurboBotDeployment {
    constructor() {
        this.projectRoot = __dirname;
        this.brandsDir = join(this.projectRoot, 'whitelabel_brands');
        this.templatesDir = join(this.projectRoot, 'whitelabel_templates');
        this.deploymentsDir = join(this.projectRoot, 'deployments');
        this.monitoringDir = join(this.projectRoot, 'monitoring');
        this.logsDir = join(this.projectRoot, 'logs');
        this.t27Dir = '/Users/playra/t27';
        this.config = {
            version: '1.0.0',
            brandsDir: this.brandsDir,
            templatesDir: this.templatesDir,
            deploymentsDir: this.deploymentsDir,
            monitoringDir: this.monitoringDir,
            logsDir: this.logsDir,
            t27Dir: this.t27Dir,
            supportedTargets: ['local', 'railway', 'vps', 'aws', 'gcp', 'azure'],
            defaultTarget: 'railway'
        };
    }

    async init() {
        console.log('🚀 Initializing TURBOTBOT Deployment System...');
        
        // Validate environment
        if (!this.validateEnvironment()) {
            console.log('❌ Environment validation failed');
            process.exit(1);
        }

        // Create directories
        this.createDirectories();

        // Load existing brands
        this.brands = this.loadBrands();
        console.log(`✅ Loaded ${this.brands.length} brands`);

        // Load templates
        this.templates = this.loadTemplates();
        console.log(`✅ Loaded ${this.templates.length} templates`);

        // Load deployment status
        this.deployments = this.loadDeployments();
        console.log(`✅ Loaded ${this.deployments.length} deployments`);
    }

    validateEnvironment() {
        // Check T27 compiler
        if (!existsSync(this.t27Dir)) {
            console.log(`❌ T27 compiler not found at: ${this.t27Dir}`);
            return false;
        }

        // Check required directories
        const requiredDirs = [this.brandsDir, this.templatesDir, this.deploymentsDir, this.monitoringDir, this.logsDir];
        for (const dir of requiredDirs) {
            if (!existsSync(dir)) {
                console.log(`❌ Directory not found: ${dir}`);
                return false;
            }
        }

        return true;
    }

    createDirectories() {
        const dirs = [this.deploymentsDir, this.monitoringDir, this.logsDir];
        for (const dir of dirs) {
            if (!existsSync(dir)) {
                mkdirSync(dir, { recursive: true });
                console.log(`📁 Created directory: ${dir}`);
            }
        }
    }

    loadBrands() {
        const brands = [];
        if (existsSync(this.brandsDir)) {
            const brandDirs = readdirSync(this.brandsDir);
            for (const brandDir of brandDirs) {
                const brandPath = join(this.brandsDir, brandDir);
                if (statSync(brandPath).isDirectory()) {
                    const summary = this.loadBrandSummary(brandDir);
                    brands.push(summary);
                }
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
                status: 'active',
                deploymentTarget: brandConfig.deployment_target || 'railway',
                createdAt: brandConfig.created_at,
                updatedAt: brandConfig.updated_at,
                lastDeployed: 0,
                requestCount: 0
            };
        }

        return {
            id: brandDir,
            name: brandDir,
            type: 'unknown',
            theme: 'default',
            version: '1.0.0',
            status: 'unknown',
            deploymentTarget: 'railway',
            createdAt: 0,
            updatedAt: 0,
            lastDeployed: 0,
            requestCount: 0
        };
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

    loadDeployments() {
        const deployments = [];
        if (existsSync(this.deploymentsDir)) {
            const deploymentDirs = readdirSync(this.deploymentsDir);
            for (const deploymentDir of deploymentDirs) {
                const deploymentPath = join(this.deploymentsDir, deploymentDir);
                if (statSync(deploymentPath).isDirectory()) {
                    const status = this.loadDeploymentStatus(deploymentDir);
                    deployments.push(status);
                }
            }
        }
        return deployments;
    }

    loadDeploymentStatus(deploymentDir) {
        const deploymentPath = join(this.deploymentsDir, deploymentDir);
        const statusPath = join(deploymentPath, 'status.json');

        if (existsSync(statusPath)) {
            const statusContent = readFileSync(statusPath, 'utf8');
            const statusData = JSON.parse(statusContent);

            return {
                id: statusData.id,
                brandId: statusData.brand_id,
                target: statusData.target,
                status: statusData.status,
                startedAt: statusData.started_at,
                completedAt: statusData.completed_at,
                progress: statusData.progress,
                error: statusData.error,
                logs: statusData.logs
            };
        }

        return {
            id: deploymentDir,
            brandId: 'unknown',
            target: 'unknown',
            status: 'unknown',
            startedAt: 0,
            completedAt: 0,
            progress: 0,
            error: '',
            logs: []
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
        console.log('\n🚀 Welcome to TURBOTBOT Deployment System!\n');

        // Show options
        console.log('1. Deploy all brands');
        console.log('2. Deploy specific brand');
        console.log('3. Create new brand and deploy');
        console.log('4. List brands');
        console.log('5. List deployments');
        console.log('6. Monitor deployments');
        console.log('7. Exit');

        const choice = await this.ask('\nSelect option (1-7): ');
        
        switch (choice) {
            case '1':
                await this.deployAllBrands();
                break;
            case '2':
                await this.deploySpecificBrand();
                break;
            case '3':
                await this.createNewBrandAndDeploy();
                break;
            case '4':
                await this.listBrands();
                break;
            case '5':
                await this.listDeployments();
                break;
            case '6':
                await this.monitorDeployments();
                break;
            case '7':
                console.log('👋 Goodbye!');
                process.exit(0);
            default:
                console.log('❌ Invalid option');
                await this.interactiveMode();
        }
    }

    async deployAllBrands() {
        console.log('\n🚀 Deploying all brands...');
        
        if (this.brands.length === 0) {
            console.log('❌ No brands found');
            return;
        }

        for (const brand of this.brands) {
            console.log(`\n📋 Deploying ${brand.name}...`);
            const result = await this.deployBrand(brand.id, brand.deploymentTarget);
            if (result.success) {
                console.log(`✅ ${brand.name} deployed successfully`);
            } else {
                console.log(`❌ ${brand.name} deployment failed: ${result.error}`);
            }
        }

        console.log('\n🎉 All deployment tasks completed!');
    }

    async deploySpecificBrand() {
        console.log('\n📋 Available brands:\n');
        
        for (let i = 0; i < this.brands.length; i++) {
            const brand = this.brands[i];
            console.log(`${i + 1}. ${brand.name} (${brand.id})`);
            console.log(`   Type: ${brand.type} | Theme: ${brand.theme} | Target: ${brand.deploymentTarget}`);
            console.log('');
        }

        const brandIndex = await this.askNumber('Select brand to deploy: ') - 1;
        const brand = this.brands[brandIndex];
        
        if (!brand) {
            console.log('❌ Invalid brand selection');
            return;
        }

        console.log(`\n🚀 Deploying ${brand.name}...`);
        const result = await this.deployBrand(brand.id, brand.deploymentTarget);
        
        if (result.success) {
            console.log(`✅ ${brand.name} deployed successfully`);
        } else {
            console.log(`❌ ${brand.name} deployment failed: ${result.error}`);
        }
    }

    async createNewBrandAndDeploy() {
        console.log('\n🎨 Create new brand and deploy...');
        
        // Show available templates
        console.log('\n🎨 Available templates:\n');
        for (let i = 0; i < this.templates.length; i++) {
            const template = this.templates[i];
            const icon = this.getTemplateIcon(template.type);
            console.log(`${i + 1}. ${icon} ${template.name}`);
            console.log(`   ${template.description}`);
            console.log(`   Tagline: ${template.tagline}`);
            console.log('');
        }

        // Get user input
        const templateIndex = await this.askNumber('Select template: ') - 1;
        const template = this.templates[templateIndex];
        
        const brandName = await this.ask('Brand name: ');
        const brandTagline = await this.ask('Tagline: ');
        const brandDescription = await this.ask('Description: ');
        const primaryColor = await this.ask('Primary color (hex): ', '#2563eb');
        const secondaryColor = await this.ask('Secondary color (hex): ', '#64748b');
        const deploymentTarget = await this.ask('Deployment target: ', 'railway');

        // Create brand
        const brandData = {
            selectedTemplate: template.id,
            brandName,
            brandTagline,
            brandDescription,
            primaryColor,
            secondaryColor,
            deploymentTarget
        };

        const result = await this.createBrand(brandData);
        
        if (result.success) {
            console.log(`\n✅ Brand ${result.brandId} created successfully!`);
            
            // Deploy brand
            console.log('\n🚀 Deploying brand...');
            const deployResult = await this.deployBrand(result.brandId, deploymentTarget);
            
            if (deployResult.success) {
                console.log(`✅ Brand deployed successfully to ${deploymentTarget}!`);
            } else {
                console.log(`❌ Brand deployment failed: ${deployResult.error}`);
            }
        } else {
            console.log(`❌ Brand creation failed: ${result.error}`);
        }
    }

    async listBrands() {
        console.log('\n🏢 Current brands:\n');
        
        for (let i = 0; i < this.brands.length; i++) {
            const brand = this.brands[i];
            console.log(`${i + 1}. ${brand.name} (${brand.id})`);
            console.log(`   Type: ${brand.type} | Theme: ${brand.theme} | Status: ${brand.status}`);
            console.log(`   Target: ${brand.deploymentTarget} | Created: ${new Date(brand.createdAt).toLocaleDateString()}`);
            console.log('');
        }

        console.log(`📋 Listed ${this.brands.length} brands`);
    }

    async listDeployments() {
        console.log('\n🚀 Current deployments:\n');
        
        for (let i = 0; i < this.deployments.length; i++) {
            const deployment = this.deployments[i];
            console.log(`${i + 1}. ${deployment.id}`);
            console.log(`   Brand: ${deployment.brandId} | Target: ${deployment.target}`);
            console.log(`   Status: ${deployment.status} | Progress: ${deployment.progress}%`);
            if (deployment.error) {
                console.log(`   Error: ${deployment.error}`);
            }
            console.log('');
        }

        console.log(`📋 Listed ${this.deployments.length} deployments`);
    }

    async monitorDeployments() {
        console.log('\n📊 Monitoring deployments...\n');
        
        const activeDeployments = this.deployments.filter(d => d.status === 'running');
        
        if (activeDeployments.length === 0) {
            console.log('✅ No active deployments');
            return;
        }

        console.log(`🚀 ${activeDeployments.length} active deployments:\n`);
        
        for (const deployment of activeDeployments) {
            console.log(`📋 ${deployment.id}`);
            console.log(`   Brand: ${deployment.brandId}`);
            console.log(`   Target: ${deployment.target}`);
            console.log(`   Started: ${new Date(deployment.startedAt).toLocaleString()}`);
            console.log(`   Progress: ${deployment.progress}%`);
            
            // Simulate progress update
            deployment.progress = Math.min(deployment.progress + 10, 100);
            if (deployment.progress >= 100) {
                deployment.status = 'completed';
                deployment.completedAt = Date.now();
            }
            
            console.log('');
        }

        console.log('🎉 Monitoring complete!');
    }

    async deployBrand(brandId, target) {
        console.log(`\n🚀 Deploying ${brandId} to ${target}...`);

        // Create deployment directory
        const deploymentId = this.generateDeploymentId(brandId);
        const deploymentDir = join(this.deploymentsDir, deploymentId);
        mkdirSync(deploymentDir, { recursive: true });

        // Create deployment status
        const deploymentStatus = {
            id: deploymentId,
            brandId: brandId,
            target: target,
            status: 'running',
            startedAt: Date.now(),
            completedAt: 0,
            progress: 0,
            error: '',
            logs: []
        };

        // Save deployment status
        const statusPath = join(deploymentDir, 'status.json');
        writeFileSync(statusPath, JSON.stringify(deploymentStatus, null, 2));

        try {
            // Execute deployment based on target
            const result = await this.executeTargetDeployment(deploymentStatus);
            
            if (result.success) {
                deploymentStatus.status = 'completed';
                deploymentStatus.completedAt = Date.now();
                deploymentStatus.progress = 100;
                console.log(`✅ ${brandId} deployed successfully to ${target}!`);
            } else {
                deploymentStatus.status = 'failed';
                deploymentStatus.error = result.error;
                console.log(`❌ ${brandId} deployment failed: ${result.error}`);
            }
        } catch (error) {
            deploymentStatus.status = 'failed';
            deploymentStatus.error = error.message;
            console.log(`❌ ${brandId} deployment failed: ${error.message}`);
        }

        // Update deployment status
        writeFileSync(statusPath, JSON.stringify(deploymentStatus, null, 2));

        return { success: deploymentStatus.status === 'completed', error: deploymentStatus.error };
    }

    async executeTargetDeployment(deploymentStatus) {
        const brandDir = join(this.brandsDir, deploymentStatus.brandId);
        const deployScript = join(brandDir, 'deployment', 'deploy.mjs');

        if (existsSync(deployScript)) {
            // Simulate deployment progress
            for (let i = 0; i <= 100; i += 20) {
                deploymentStatus.progress = i;
                const statusPath = join(this.deploymentsDir, deploymentStatus.id, 'status.json');
                writeFileSync(statusPath, JSON.stringify(deploymentStatus, null, 2));
                
                if (i < 100) {
                    await new Promise(resolve => setTimeout(resolve, 500));
                }
            }

            // Execute deployment script
            execSync(`node ${deployScript}`, { stdio: 'inherit' });
            
            return { success: true, message: 'Deployment completed' };
        } else {
            return { success: false, error: 'Deployment script not found' };
        }
    }

    async createBrand(brandData) {
        console.log('\n🎨 Creating new brand...');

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
        brandConfig.deployment_target = brandData.deploymentTarget;

        return brandConfig;
    }

    generateBrandAssets(brandId, config) {
        console.log('\n🎨 Generating brand assets...');

        const brandDir = join(this.brandsDir, brandId);

        // Create directories
        const dirs = ['logos', 'images', 'configs', 'deployment'];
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
        const cssContent = this.generateColorSchemeCss(config.ui_components.color_scheme);
        const cssPath = join(brandDir, 'configs', 'styles.css');
        writeFileSync(cssPath, cssContent);

        // Generate keyboard layouts
        const keyboardLayout = this.generateKeyboardLayout(config.ui_components.keyboard_layout);
        const keyboardPath = join(brandDir, 'configs', 'keyboard.json');
        writeFileSync(keyboardPath, JSON.stringify(keyboardLayout, null, 2));

        // Generate deployment script
        const deployScript = this.generateDeployScript(config);
        const deployPath = join(brandDir, 'deployment', 'deploy.mjs');
        writeFileSync(deployPath, deployScript);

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

// Install dependencies
console.log('📦 Installing dependencies...');
execSync('npm install', { stdio: 'inherit' });

// Deploy to Railway
console.log('🚀 Deploying to Railway...');
execSync('railway deploy', { stdio: 'inherit' });

console.log('✅ Deployment completed successfully!');
console.log('📋 Your brand is now live at: https://${config.id.toLowerCase().replace(/\s+/g, '-')}.railway.app');
`;
    }

    async commandMode(args) {
        if (args[0] === 'deploy-all') {
            await this.deployAllBrands();
        } else if (args[0] === 'deploy') {
            if (args.length < 2) {
                console.log('❌ Usage: deploy <brand-id>');
                return;
            }
            const brandId = args[1];
            const target = args[2] || this.config.defaultTarget;
            const result = await this.deployBrand(brandId, target);
            if (result.success) {
                console.log(`✅ Brand deployed successfully`);
            } else {
                console.log(`❌ Brand deployment failed: ${result.error}`);
            }
        } else if (args[0] === 'list-brands') {
            await this.listBrands();
        } else if (args[0] === 'list-deployments') {
            await this.listDeployments();
        } else if (args[0] === 'monitor') {
            await this.monitorDeployments();
        } else {
            console.log('❌ Unknown command. Available commands: deploy-all, deploy, list-brands, list-deployments, monitor');
        }
    }

    generateDeploymentId(brandId) {
        const timestamp = Date.now().toString(36);
        const random = Math.random().toString(36).substring(2, 9);
        return `deploy_${brandId}_${timestamp}_${random}`;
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
}

// Run the deployment system
const deployment = new TurboBotDeployment();
deployment.run().catch(console.error);