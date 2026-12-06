#!/usr/bin/env node
/**
 * TURBOTBOT WHITE LABEL QUICK START -- Fast brand creation and deployment
 * 
 * This script provides a quick interface for creating and deploying white-label brands
 * with minimal configuration.
 */

import { execSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Configuration
const CONFIG = {
    templatesDir: join(__dirname, 'whitelabel_templates'),
    brandsDir: join(__dirname, 'whitelabel_brands'),
    dataDir: join(__dirname, 'whitelabel_data'),
    t27Dir: '/Users/playra/t27',
    defaultCurrency: 'USD',
    defaultLanguage: 'en'
};

// Available templates
const TEMPLATES = [
    {
        id: 'business',
        name: 'Business Concierge',
        description: 'Professional business services',
        icon: '👔'
    },
    {
        id: 'luxury',
        name: 'Luxury Concierge',
        description: 'Ultra-luxury services',
        icon: '💎'
    },
    {
        id: 'tech',
        name: 'Tech Concierge',
        description: 'Technology-powered services',
        icon: '🏠'
    },
    {
        id: 'health',
        name: 'Health Concierge',
        description: 'Health and wellness services',
        icon: '🧘'
    },
    {
        id: 'education',
        name: 'Education Concierge',
        description: 'Educational support services',
        icon: '📚'
    }
];

class WhiteLabelQuickStart {
    constructor() {
        this.validateEnvironment();
    }

    // Validate environment
    validateEnvironment() {
        if (!existsSync(CONFIG.t27Dir)) {
            console.error('❌ T27 compiler not found at:', CONFIG.t27Dir);
            console.log('Please install T27 compiler first');
            process.exit(1);
        }

        const dirs = [CONFIG.templatesDir, CONFIG.brandsDir, CONFIG.dataDir];
        for (const dir of dirs) {
            if (!existsSync(dir)) {
                mkdirSync(dir, { recursive: true });
            }
        }
    }

    // Show available templates
    showTemplates() {
        console.log('\n🎨 Available Templates:\n');
        TEMPLATES.forEach((template, index) => {
            console.log(`${index + 1}. ${template.icon} ${template.name}`);
            console.log(`   ${template.description}\n`);
        });
    }

    // Create a new brand from template
    async createBrand(options) {
        console.log('🚀 Creating new brand...\n');

        // Validate template
        const template = TEMPLATES.find(t => t.id === options.template);
        if (!template) {
            console.error('❌ Invalid template ID');
            return false;
        }

        // Load template configuration
        const templatePath = join(CONFIG.templatesDir, options.template, 'config.json');
        if (!existsSync(templatePath)) {
            console.error('❌ Template configuration not found');
            return false;
        }

        const templateConfig = JSON.parse(readFileSync(templatePath, 'utf8'));

        // Create brand configuration
        const brandConfig = {
            ...templateConfig,
            id: this.generateBrandId(options.name),
            name: options.name,
            tagline: options.tagline || templateConfig.tagline,
            description: options.description || templateConfig.description,
            primary_color: options.primary_color || templateConfig.primary_color,
            secondary_color: options.secondary_color || templateConfig.secondary_color,
            accent_color: options.accent_color || templateConfig.accent_color,
            font_family: options.font_family || templateConfig.font_family,
            created_at: Date.now(),
            updated_at: Date.now()
        };

        // Create brand directory
        const brandDir = join(CONFIG.brandsDir, brandConfig.id);
        mkdirSync(brandDir, { recursive: true });

        // Save brand configuration
        writeFileSync(join(brandDir, 'config.json'), JSON.stringify(brandConfig, null, 2));

        // Generate assets
        await this.generateAssets(brandConfig);

        // Generate T27 specification
        await this.generateT27Spec(brandConfig);

        // Create deployment package
        await this.createDeploymentPackage(brandConfig);

        console.log(`✅ Brand '${brandConfig.name}' created successfully!`);
        console.log(`📋 Brand ID: ${brandConfig.id}`);
        console.log(`📁 Brand directory: ${brandDir}`);

        return brandConfig;
    }

    // Generate brand ID
    generateBrandId(name) {
        const cleanName = name.toLowerCase().replace(/[^a-z0-9]/g, '-');
        const timestamp = Date.now().toString(36);
        return `brand_${cleanName}_${timestamp}`;
    }

    // Generate brand assets
    async generateAssets(config) {
        console.log('🎨 Generating brand assets...');

        const brandDir = join(CONFIG.brandsDir, config.id);
        
        // Create directories
        const dirs = ['logos', 'images', 'configs'];
        for (const dir of dirs) {
            mkdirSync(join(brandDir, dir), { recursive: true });
        }

        // Generate logo SVG
        const logoSvg = this.generateLogoSVG(config.name, config.primary_color);
        writeFileSync(join(brandDir, 'logos', 'logo.svg'), logoSvg);

        // Generate color scheme CSS
        const cssContent = this.generateColorSchemeCSS(config.ui_components.color_scheme);
        writeFileSync(join(brandDir, 'configs', 'styles.css'), cssContent);

        // Generate keyboard layouts
        const keyboardLayout = this.generateKeyboardLayout(config.ui_components.keyboard_layout);
        writeFileSync(join(brandDir, 'configs', 'keyboard.json'), JSON.stringify(keyboardLayout, null, 2));

        console.log('✅ Assets generated successfully');
    }

    // Generate logo SVG
    generateLogoSVG(name, primaryColor) {
        const text = name.split(' ').map(word => word[0]).join('').toUpperCase();
        return `<svg width="200" height="200" viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg">
  <rect width="200" height="200" fill="${primaryColor}" rx="20"/>
  <text x="100" y="100" font-family="Arial, sans-serif" font-size="60" font-weight="bold" text-anchor="middle" fill="white">${text}</text>
</svg>`;
    }

    // Generate color scheme CSS
    generateColorSchemeCSS(scheme) {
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

    // Generate keyboard layout
    generateKeyboardLayout(layout) {
        return layout;
    }

    // Generate T27 specification
    async generateT27Spec(config) {
        console.log('📝 Generating T27 specification...');

        const brandDir = join(CONFIG.brandsDir, config.id);
        const t27Spec = this.generateT27Content(config);
        
        writeFileSync(join(brandDir, `${config.id}.t27`), t27Spec);

        // Compile with T27
        try {
            execSync(`cd ${CONFIG.t27Dir} && node t27c compile ${join(brandDir, `${config.id}.t27')}`, { stdio: 'inherit' });
            console.log('✅ T27 specification compiled successfully');
        } catch (error) {
            console.error('❌ T27 compilation failed:', error.message);
        }
    }

    // Generate T27 content
    generateT27Content(config) {
        const services = config.service_categories.map(cat => {
            const subs = cat.subcategories.map(sub => `
    pub struct ${sub.id} {
        pub base_price: u32,
        pub duration_range: [u32, u32],
        pub skills_required: []str,
        pub availability: []str,
        pub max_requests_per_day: u32,
        pub rating_required: f64
    }`).join('\n');

            return `
pub struct ${cat.id}Category {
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
        ${config.service_categories.map(cat => `${cat.id}Category{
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
        ${config.pricing_tiers.map(tier => `PricingTier{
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
        welcome_message: "${config.ui_components.welcome_message}",
        help_message: "${config.ui_components.help_message}",
        keyboard_layout: KeyboardLayout{
            main_menu: [
                ${config.ui_components.keyboard_layout.main_menu.map(row => `ButtonRow{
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

    // Create deployment package
    async createDeploymentPackage(config) {
        console.log('📦 Creating deployment package...');

        const brandDir = join(CONFIG.brandsDir, config.id);
        const packageDir = join(brandDir, 'deployment');
        mkdirSync(packageDir, { recursive: true });

        // Create deployment script
        const deployScript = this.generateDeployScript(config);
        writeFileSync(join(packageDir, 'deploy.mjs'), deployScript);

        // Create configuration file
        const deployConfig = {
            brand: config.name,
            id: config.id,
            version: config.version,
            services: config.service_categories.map(cat => ({
                id: cat.id,
                name: cat.name,
                enabled: cat.enabled
            })),
            deployment: {
                target: 'railway',
                environment: 'production',
                scaling: {
                    min_instances: 1,
                    max_instances: 3,
                    auto_scaling: true
                }
            }
        };

        writeFileSync(join(packageDir, 'config.json'), JSON.stringify(deployConfig, null, 2));

        console.log('✅ Deployment package created successfully');
    }

    // Generate deployment script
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

    // Deploy brand
    async deployBrand(config, target = 'railway') {
        console.log(`🚀 Deploying ${config.name} to ${target}...`);

        const brandDir = join(CONFIG.brandsDir, config.id);
        const deployScript = join(brandDir, 'deployment', 'deploy.mjs');

        if (existsSync(deployScript)) {
            execSync(`node ${deployScript}`, { stdio: 'inherit' });
            console.log(`✅ ${config.name} deployed successfully to ${target}!`);
            return true;
        } else {
            console.error('❌ Deployment script not found');
            return false;
        }
    }

    // List all brands
    listBrands() {
        if (!existsSync(CONFIG.brandsDir)) {
            console.log('No brands found');
            return [];
        }

        const brands = [];
        const brandDirs = existsSync(CONFIG.brandsDir) ? 
            require('fs').readdirSync(CONFIG.brandsDir) : [];

        for (const brandDir of brandDirs) {
            const configPath = join(CONFIG.brandsDir, brandDir, 'config.json');
            if (existsSync(configPath)) {
                const config = JSON.parse(readFileSync(configPath, 'utf8'));
                brands.push({
                    id: config.id,
                    name: config.name,
                    type: config.type,
                    theme: config.theme,
                    status: 'active'
                });
            }
        }

        return brands;
    }

    // Interactive brand creation
    async interactiveCreate() {
        console.log('🎨 Welcome to TURBOTBOT White Label Quick Start!\n');

        // Show templates
        this.showTemplates();

        // Get user input
        const readline = require('readline');
        const rl = readline.createInterface({
            input: process.stdin,
            output: process.stdout
        });

        const answers = await new Promise(resolve => {
            rl.question('Select template (1-5): ', template => {
                rl.question('Brand name: ', name => {
                    rl.question('Tagline: ', tagline => {
                        rl.question('Description: ', description => {
                            rl.question('Primary color (hex): ', primaryColor => {
                                rl.question('Secondary color (hex): ', secondaryColor => {
                                    rl.close();
                                    resolve({
                                        template: TEMPLATES[parseInt(template) - 1].id,
                                        name,
                                        tagline,
                                        description,
                                        primaryColor,
                                        secondaryColor
                                    });
                                });
                            });
                        });
                    });
                });
            });
        });

        // Create brand
        const brand = await this.createBrand(answers);
        
        if (brand) {
            console.log('\n🎉 Brand created successfully!');
            console.log('📋 Would you like to deploy it now? (y/n)');
            
            const deployAnswer = await new Promise(resolve => {
                rl.question('> ', answer => {
                    rl.close();
                    resolve(answer.toLowerCase() === 'y');
                });
            });

            if (deployAnswer) {
                await this.deployBrand(brand);
            }
        }
    }
}

// Main execution
if (import.meta.url === `file://${process.argv[1]}`) {
    const quickStart = new WhiteLabelQuickStart();

    // Handle command line arguments
    const args = process.argv.slice(2);
    
    if (args.length === 0) {
        // Interactive mode
        quickStart.interactiveCreate().catch(console.error);
    } else if (args[0] === 'list') {
        const brands = quickStart.listBrands();
        console.log('\n🏢 Current Brands:\n');
        brands.forEach((brand, index) => {
            console.log(`${index + 1}. ${brand.name} (${brand.id})`);
            console.log(`   Type: ${brand.type} | Theme: ${brand.theme}\n`);
        });
    } else if (args[0] === 'create') {
        // Parse creation options
        const options = {
            template: args[1] || 'business',
            name: args[2] || 'New Brand',
            tagline: args[3] || 'Professional Services',
            description: args[4] || 'Premium concierge services',
            primary_color: args[5] || '#2563eb',
            secondary_color: args[6] || '#64748b'
        };

        quickStart.createBrand(options).catch(console.error);
    } else {
        console.log('Usage:');
        console.log('  node whitelabel_quick_start.mjs          # Interactive mode');
        console.log('  node whitelabel_quick_start.mjs list     # List brands');
        console.log('  node whitelabel_quick_start.mjs create [template] [name] [tagline] [description] [primary_color] [secondary_color]');
    }
}

export { WhiteLabelQuickStart };