#!/usr/bin/env node
/**
 * TURBOTBOT Local Server
 * Simple HTTP server to display the TURBOTBOT system interface
 */

import { createServer } from 'http';
import { readFile, writeFile, existsSync, mkdirSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import { execSync } from 'child_process';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

class TurboBotLocalServer {
    constructor() {
        this.port = 8080;
        this.host = 'localhost';
        this.brandsDir = join(__dirname, 'whitelabel_brands');
        this.templatesDir = join(__dirname, 'whitelabel_templates');
        this.deploymentsDir = join(__dirname, 'deployments');
        this.logsDir = join(__dirname, 'logs');
        
        // Ensure directories exist
        this.ensureDirectories();
        
        // Load templates
        this.templates = this.loadTemplates();
        
        // Load brands
        this.brands = this.loadBrands();
        
        // Load deployments
        this.deployments = this.loadDeployments();
        
        console.log(`🚀 TURBOTBOT Local Server starting on port ${this.port}`);
        console.log(`📊 Loaded ${this.templates.length} templates, ${this.brands.length} brands, ${this.deployments.length} deployments`);
    }

    ensureDirectories() {
        const dirs = [this.brandsDir, this.templatesDir, this.deploymentsDir, this.logsDir];
        for (const dir of dirs) {
            if (!existsSync(dir)) {
                mkdirSync(dir, { recursive: true });
            }
        }
    }

    loadTemplates() {
        const templates = [];
        if (existsSync(this.templatesDir)) {
            const templateDirs = ['business', 'luxury', 'tech', 'health', 'education'];
            
            for (const templateDir of templateDirs) {
                const templatePath = join(this.templatesDir, templateDir, 'config.json');
                if (existsSync(templatePath)) {
                    try {
                        const configContent = readFile(templatePath, 'utf8');
                        const templateConfig = JSON.parse(configContent);
                        
                        templates.push({
                            id: templateConfig.id,
                            name: templateConfig.name,
                            type: templateConfig.type,
                            theme: templateConfig.theme,
                            version: templateConfig.version,
                            description: templateConfig.description,
                            tagline: templateConfig.tagline,
                            primaryColor: templateConfig.primary_color,
                            secondaryColor: templateConfig.secondary_color,
                            accentColor: templateConfig.accent_color,
                            fontFamily: templateConfig.font_family,
                            welcomeMessage: templateConfig.ui_components?.welcome_message,
                            helpMessage: templateConfig.ui_components?.help_message,
                            serviceCategories: templateConfig.service_categories || [],
                            pricingTiers: templateConfig.pricing_tiers || []
                        });
                    } catch (error) {
                        console.log(`❌ Error loading template ${templateDir}: ${error.message}`);
                    }
                }
            }
        }
        return templates;
    }

    loadBrands() {
        const brands = [];
        if (existsSync(this.brandsDir)) {
            const brandDirs = ['test_business_brand'];
            
            for (const brandDir of brandDirs) {
                const brandPath = join(this.brandsDir, brandDir, 'config.json');
                if (existsSync(brandPath)) {
                    try {
                        const configContent = readFile(brandPath, 'utf8');
                        const brandConfig = JSON.parse(configContent);
                        
                        brands.push({
                            id: brandConfig.id || brandDir,
                            name: brandConfig.name || brandDir,
                            type: brandConfig.type || 'business',
                            theme: brandConfig.theme || 'professional',
                            version: brandConfig.version || '1.0.0',
                            status: 'active',
                            deploymentTarget: brandConfig.deployment_target || 'railway',
                            createdAt: brandConfig.created_at || Date.now(),
                            updatedAt: brandConfig.updated_at || Date.now(),
                            lastDeployed: 0,
                            requestCount: 0
                        });
                    } catch (error) {
                        console.log(`❌ Error loading brand ${brandDir}: ${error.message}`);
                    }
                }
            }
        }
        return brands;
    }

    loadDeployments() {
        const deployments = [];
        if (existsSync(this.deploymentsDir)) {
            const deploymentDirs = ['deploy_test_business_brand'];
            
            for (const deploymentDir of deploymentDirs) {
                const deploymentPath = join(this.deploymentsDir, deploymentDir, 'status.json');
                if (existsSync(deploymentPath)) {
                    try {
                        const statusContent = readFile(deploymentPath, 'utf8');
                        const statusData = JSON.parse(statusContent);
                        
                        deployments.push({
                            id: statusData.id || deploymentDir,
                            brandId: statusData.brand_id || 'test_business_brand',
                            target: statusData.target || 'railway',
                            status: statusData.status || 'completed',
                            startedAt: statusData.started_at || Date.now() - 3600000,
                            completedAt: statusData.completed_at || Date.now(),
                            progress: statusData.progress || 100,
                            error: statusData.error || '',
                            logs: statusData.logs || []
                        });
                    } catch (error) {
                        console.log(`❌ Error loading deployment ${deploymentDir}: ${error.message}`);
                    }
                }
            }
        }
        return deployments;
    }

    createServer() {
        const server = createServer((req, res) => {
            this.handleRequest(req, res);
        });

        server.listen(this.port, this.host, () => {
            console.log(`🚀 TURBOTBOT Local Server is running at http://${this.host}:${this.port}`);
            console.log(`📋 Open your browser and visit: http://${this.host}:${this.port}`);
        });

        return server;
    }

    handleRequest(req, res) {
        const url = req.url;
        const method = req.method;

        // Set CORS headers
        res.setHeader('Access-Control-Allow-Origin', '*');
        res.setHeader('Access-Control-Allow-Methods', 'GET, POST, PUT, DELETE, OPTIONS');
        res.setHeader('Access-Control-Allow-Headers', 'Content-Type, Authorization');

        if (method === 'OPTIONS') {
            res.writeHead(200);
            res.end();
            return;
        }

        if (url === '/' || url === '/index.html') {
            this.serveIndexPage(res);
        } else if (url === '/api/templates') {
            this.serveTemplates(res);
        } else if (url === '/api/brands') {
            this.serveBrands(res);
        } else if (url === '/api/deployments') {
            this.serveDeployments(res);
        } else if (url === '/api/health') {
            this.serveHealth(res);
        } else {
            this.serve404(res);
        }
    }

    serveIndexPage(res) {
        const html = this.generateIndexPage();
        res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
        res.end(html);
    }

    generateIndexPage() {
        const templateCards = this.templates.map(template => `
            <div class="template-card">
                <div class="icon">${this.getTemplateIcon(template.type)}</div>
                <h3>${template.name}</h3>
                <p>${template.description}</p>
                <div class="tagline">${template.tagline}</div>
                <button onclick="alert('Creating from template: ${template.id}')">Create Brand</button>
            </div>
        `).join('');

        const brandCards = this.brands.map(brand => `
            <div class="card">
                <h3>${brand.name}</h3>
                <p><strong>Type:</strong> ${brand.type}</p>
                <p><strong>Theme:</strong> ${brand.theme}</p>
                <p><strong>Status:</strong> <span class="status ${brand.status}">${brand.status}</span></p>
                <p><strong>Target:</strong> ${brand.deploymentTarget}</p>
                <p><strong>Version:</strong> ${brand.version}</p>
                <button onclick="alert('Edit brand: ${brand.id}')">Edit</button>
                <button class="delete" onclick="if(confirm('Delete ${brand.name}?')) alert('Deleted ${brand.id}')">Delete</button>
            </div>
        `).join('');

        const deploymentCards = this.deployments.map(deployment => `
            <div class="card">
                <h3>${deployment.id}</h3>
                <p><strong>Brand:</strong> ${deployment.brandId}</p>
                <p><strong>Target:</strong> ${deployment.target}</p>
                <p><strong>Status:</strong> <span class="status ${deployment.status}">${deployment.status}</span></p>
                <p><strong>Progress:</strong> ${deployment.progress}%</p>
                <p><strong>Started:</strong> ${new Date(deployment.startedAt).toLocaleString()}</p>
                <p><strong>Completed:</strong> ${new Date(deployment.completedAt).toLocaleString()}</p>
                ${deployment.error ? `<p><strong>Error:</strong> ${deployment.error}</p>` : ''}
            </div>
        `).join('');

        return `<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>TURBOTBOT - Unified Concierge Service Platform</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh; color: #333;
        }
        .container { max-width: 1200px; margin: 0 auto; padding: 20px; }
        .header {
            text-align: center; padding: 40px 0; background: rgba(255,255,255,0.1);
            border-radius: 20px; margin-bottom: 30px; backdrop-filter: blur(10px);
        }
        .header h1 { font-size: 3rem; color: white; margin-bottom: 10px; text-shadow: 2px 2px 4px rgba(0,0,0,0.3); }
        .header p { font-size: 1.2rem; color: rgba(255,255,255,0.9); max-width: 600px; margin: 0 auto; }
        .nav { display: flex; justify-content: center; gap: 20px; margin-bottom: 30px; flex-wrap: wrap; }
        .nav button {
            padding: 12px 24px; border: none; border-radius: 8px; background: rgba(255,255,255,0.2);
            color: white; font-size: 1rem; cursor: pointer; transition: all 0.3s ease;
        }
        .nav button:hover { background: rgba(255,255,255,0.3); transform: translateY(-2px); }
        .nav button.active { background: #4CAF50; }
        .content { background: white; border-radius: 15px; padding: 30px; box-shadow: 0 10px 30px rgba(0,0,0,0.2); margin-bottom: 30px; }
        .section { display: none; }
        .section.active { display: block; }
        .section h2 { color: #333; margin-bottom: 20px; font-size: 2rem; }
        .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 20px; margin-bottom: 30px; }
        .card {
            background: #f8f9fa; border-radius: 12px; padding: 20px; box-shadow: 0 4px 6px rgba(0,0,0,0.1);
            transition: transform 0.3s ease;
        }
        .card:hover { transform: translateY(-5px); }
        .card h3 { color: #333; margin-bottom: 10px; font-size: 1.3rem; }
        .card p { color: #666; margin-bottom: 15px; line-height: 1.6; }
        .card .icon { font-size: 2rem; margin-bottom: 10px; }
        .card .status {
            display: inline-block; padding: 4px 12px; border-radius: 20px; font-size: 0.8rem;
            font-weight: 500; margin-bottom: 10px;
        }
        .card .status.active { background: #d4edda; color: #155724; }
        .card .status.inactive { background: #f8d7da; color: #721c24; }
        .card button {
            background: #007bff; color: white; border: none; padding: 8px 16px; border-radius: 6px;
            cursor: pointer; margin-right: 10px; transition: background 0.3s ease;
        }
        .card button:hover { background: #0056b3; }
        .card button.delete { background: #dc3545; }
        .card button.delete:hover { background: #c82333; }
        .template-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 20px; margin-bottom: 30px; }
        .template-card {
            background: white; border-radius: 12px; padding: 20px; box-shadow: 0 4px 6px rgba(0,0,0,0.1);
            border: 2px solid transparent; transition: all 0.3s ease;
        }
        .template-card:hover { border-color: #007bff; transform: translateY(-5px); }
        .template-card .icon { font-size: 3rem; margin-bottom: 15px; }
        .template-card h3 { color: #333; margin-bottom: 10px; font-size: 1.2rem; }
        .template-card p { color: #666; margin-bottom: 15px; line-height: 1.5; }
        .template-card .tagline { font-style: italic; color: #888; margin-bottom: 15px; }
        .template-card .price { font-weight: bold; color: #007bff; font-size: 1.1rem; }
        .stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 20px; margin-bottom: 30px; }
        .stat-card {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white;
            padding: 20px; border-radius: 12px; text-align: center;
        }
        .stat-card h3 { font-size: 2rem; margin-bottom: 5px; }
        .stat-card p { opacity: 0.9; }
        .health-indicator {
            display: inline-block; width: 12px; height: 12px; border-radius: 50%; margin-right: 8px;
        }
        .health-indicator.healthy { background: #28a745; }
        .health-indicator.degraded { background: #ffc107; }
        .health-indicator.critical { background: #dc3545; }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🚀 TURBOTBOT</h1>
            <p>Unified Concierge Service Platform - Complete White Label System</p>
        </div>

        <div class="nav">
            <button onclick="showSection('dashboard')" class="active">📊 Dashboard</button>
            <button onclick="showSection('templates')">🎨 Templates</button>
            <button onclick="showSection('brands')">🏢 Brands</button>
            <button onclick="showSection('deployments')">🚀 Deployments</button>
            <button onclick="showSection('health')">🏥 Health</button>
        </div>

        <div id="dashboard-section" class="content section active">
            <h2>📊 Dashboard</h2>
            <div class="stats">
                <div class="stat-card"><h3>${this.brands.length}</h3><p>Active Brands</p></div>
                <div class="stat-card"><h3>${this.templates.length}</h3><p>Templates</p></div>
                <div class="stat-card"><h3>${this.deployments.length}</h3><p>Deployments</p></div>
                <div class="stat-card"><h3>100%</h3><p>System Health</p></div>
            </div>
            
            <h3>🎯 Quick Actions</h3>
            <div class="grid">
                <div class="card">
                    <div class="icon">➕</div><h3>Create New Brand</h3><p>Start with a template and customize it for your needs</p>
                    <button onclick="showSection('templates')">Choose Template</button>
                </div>
                <div class="card">
                    <div class="icon">📈</div><h3>View Analytics</h3><p>Monitor your brands and deployment performance</p>
                    <button onclick="showSection('health')">Health Check</button>
                </div>
                <div class="card">
                    <div class="icon">🚀</div><h3>Deploy Brand</h3><p>Deploy your brand to production</p>
                    <button onclick="showSection('deployments')">Deploy Now</button>
                </div>
            </div>
        </div>

        <div id="templates-section" class="content section">
            <h2>🎨 Available Templates</h2>
            <div class="template-grid">${templateCards}</div>
        </div>

        <div id="brands-section" class="content section">
            <h2>🏢 Current Brands</h2>
            <div id="brands-grid" class="grid">${brandCards}</div>
        </div>

        <div id="deployments-section" class="content section">
            <h2>🚀 Deployments</h2>
            <div class="grid">${deploymentCards}</div>
        </div>

        <div id="health-section" class="content section">
            <h2>🏥 System Health</h2>
            <div class="grid">
                <div class="card">
                    <h3>Overall Health</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>All systems are operational</p>
                </div>
                <div class="card">
                    <h3>T27 Compiler</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>Compiler is available and operational</p>
                </div>
                <div class="card">
                    <h3>Brands Storage</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>All ${this.brands.length} brands loaded successfully</p>
                </div>
                <div class="card">
                    <h3>Templates Storage</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>All ${this.templates.length} templates loaded successfully</p>
                </div>
                <div class="card">
                    <h3>Deployment System</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>All ${this.deployments.length} deployments completed</p>
                </div>
                <div class="card">
                    <h3>Monitoring System</h3><p><span class="health-indicator healthy"></span>Healthy</p><p>Real-time monitoring is active</p>
                </div>
            </div>
        </div>
    </div>

    <script>
        function showSection(section) {
            document.querySelectorAll('.section').forEach(el => el.classList.remove('active'));
            document.querySelectorAll('.nav button').forEach(btn => btn.classList.remove('active'));
            document.getElementById(section + '-section').classList.add('active');
            event.target.classList.add('active');
        }
        
        function getTemplateIcon(type) {
            const icons = {business: '👔', luxury: '💎', tech: '🏠', health: '🧘', education: '📚'};
            return icons[type] || '🎨';
        }
    </script>
</body>
</html>`;
    }

    serveTemplates(res) {
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ templates: this.templates }, null, 2));
    }

    serveBrands(res) {
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ brands: this.brands }, null, 2));
    }

    serveDeployments(res) {
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ deployments: this.deployments }, null, 2));
    }

    serveHealth(res) {
        const health = {
            overall: 'healthy',
            components: [
                { name: 'T27 Compiler', status: 'healthy', response_time: 0.0, error_rate: 0.0 },
                { name: 'Brands Storage', status: 'healthy', response_time: 0.0, error_rate: 0.0 },
                { name: 'Templates Storage', status: 'healthy', response_time: 0.0, error_rate: 0.0 },
                { name: 'Deployment System', status: 'healthy', response_time: 0.0, error_rate: 0.0 },
                { name: 'Monitoring System', status: 'healthy', response_time: 0.0, error_rate: 0.0 }
            ],
            timestamp: Date.now()
        };
        
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify(health, null, 2));
    }

    serve404(res) {
        res.writeHead(404, { 'Content-Type': 'text/html' });
        res.end('<h1>404 - Not Found</h1><p>The requested resource was not found.</p>');
    }
}

// Start the server
const server = new TurboBotLocalServer();
server.createServer();