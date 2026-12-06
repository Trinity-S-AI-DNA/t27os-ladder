#!/usr/bin/env node
/**
 * TURBOTBOT WHITE LABEL MANAGER -- Universal customization system
 * 
 * This tool provides a complete interface for creating, managing, and deploying
 * white-label versions of TURBOTBOT with custom branding, services, and configuration.
 */

import { readFileSync, writeFileSync, existsSync, mkdirSync, copyFileSync, readdirSync, statSync } from 'node:fs';
import { execSync, spawn } from 'node:child_process';
import { join, dirname, basename, extname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';
import { createHash } from 'node:crypto';
import { TurboBotDeployer } from './DEPLOYMENT_SCRIPT.mjs';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Configuration
const CONFIG = {
    port: process.env.PORT || 8080,
    dataDir: join(__dirname, 'whitelabel_data'),
    templatesDir: join(__dirname, 'whitelabel_templates'),
    brandsDir: join(__dirname, 'whitelabel_brands'),
    uploadsDir: join(__dirname, 'whitelabel_uploads'),
    tempDir: join(__dirname, 'whitelabel_temp'),
    t27Dir: '/Users/playra/t27',
    maxFileSize: 10 * 1024 * 1024, // 10MB
    allowedImageTypes: ['.png', '.jpg', '.jpeg', '.svg', '.webp'],
    allowedConfigTypes: ['.json', '.t27', '.mjs'],
    deploymentTargets: ['local', 'railway', 'vps', 'aws', 'gcp', 'azure'],
    themes: ['business', 'luxury', 'tech', 'health', 'education'],
    defaultCurrency: 'USD',
    defaultLanguage: 'en'
};

// White label manager class
class WhiteLabelManager {
    constructor() {
        this.brands = new Map();
        this.templates = new Map();
        this.sessions = new Map();
        this.wsServer = null;
        this.httpServer = null;
        this.loadBrands();
        this.loadTemplates();
    }

    // Initialize the manager
    async init() {
        this.createDirectories();
        this.startHTTPServer();
        this.startWebSocketServer();
        this.startCleanupTimer();
    }

    // Create required directories
    createDirectories() {
        const dirs = [CONFIG.dataDir, CONFIG.templatesDir, CONFIG.brandsDir, CONFIG.uploadsDir, CONFIG.tempDir];
        for (const dir of dirs) {
            if (!existsSync(dir)) {
                mkdirSync(dir, { recursive: true });
            }
        }
    }

    // Load existing brands
    loadBrands() {
        try {
            if (existsSync(CONFIG.brandsDir)) {
                const brandDirs = readdirSync(CONFIG.brandsDir);
                for (const brandDir of brandDirs) {
                    const brandPath = join(CONFIG.brandsDir, brandDir);
                    if (statSync(brandPath).isDirectory()) {
                        this.loadBrand(brandDir);
                    }
                }
            }
        } catch (error) {
            console.error('Error loading brands:', error);
        }
    }

    // Load a single brand
    loadBrand(brandId) {
        try {
            const brandConfigPath = join(CONFIG.brandsDir, brandId, 'config.json');
            if (existsSync(brandConfigPath)) {
                const config = JSON.parse(readFileSync(brandConfigPath, 'utf8'));
                this.brands.set(brandId, {
                    id: brandId,
                    config: config,
                    assets: this.loadBrandAssets(brandId),
                    status: 'loaded'
                });
            }
        } catch (error) {
            console.error(`Error loading brand ${brandId}:`, error);
        }
    }

    // Load brand assets
    loadBrandAssets(brandId) {
        const assets = {
            logos: [],
            images: [],
            configs: []
        };

        const brandDir = join(CONFIG.brandsDir, brandId);
        if (existsSync(brandDir)) {
            const assetDirs = ['logos', 'images', 'configs'];
            for (const assetDir of assetDirs) {
                const dirPath = join(brandDir, assetDir);
                if (existsSync(dirPath)) {
                    const files = readdirSync(dirPath);
                    for (const file of files) {
                        const filePath = join(dirPath, file);
                        if (statSync(filePath).isFile()) {
                            assets[assetDir.slice(0, -1)].push({
                                name: file,
                                path: filePath,
                                size: statSync(filePath).size,
                                type: extname(file).toLowerCase()
                            });
                        }
                    }
                }
            }
        }

        return assets;
    }

    // Load templates
    loadTemplates() {
        try {
            if (existsSync(CONFIG.templatesDir)) {
                const templateDirs = readdirSync(CONFIG.templatesDir);
                for (const templateDir of templateDirs) {
                    const templatePath = join(CONFIG.templatesDir, templateDir);
                    if (statSync(templatePath).isDirectory()) {
                        this.loadTemplate(templateDir);
                    }
                }
            }
        } catch (error) {
            console.error('Error loading templates:', error);
        }
    }

    // Load a single template
    loadTemplate(templateId) {
        try {
            const templateConfigPath = join(CONFIG.templatesDir, templateId, 'config.json');
            if (existsSync(templateConfigPath)) {
                const config = JSON.parse(readFileSync(templateConfigPath, 'utf8'));
                this.templates.set(templateId, {
                    id: templateId,
                    config: config,
                    preview: this.loadTemplatePreview(templateId)
                });
            }
        } catch (error) {
            console.error(`Error loading template ${templateId}:`, error);
        }
    }

    // Load template preview
    loadTemplatePreview(templateId) {
        const previewPath = join(CONFIG.templatesDir, templateId, 'preview.png');
        if (existsSync(previewPath)) {
            return {
                hasPreview: true,
                path: previewPath,
                url: `/templates/${templateId}/preview.png`
            };
        }
        return { hasPreview: false };
    }

    // Start HTTP server
    startHTTPServer() {
        this.httpServer = createServer((req, res) => {
            this.handleHTTPRequest(req, res);
        });

        this.httpServer.listen(CONFIG.port, () => {
            console.log(`White Label Manager started on port ${CONFIG.port}`);
        });
    }

    // Handle HTTP requests
    handleHTTPRequest(req, res) {
        const url = new URL(req.url, `http://localhost:${CONFIG.port}`);
        
        if (url.pathname === '/api/brands') {
            this.handleBrandsAPI(req, res);
        } else if (url.pathname === '/api/templates') {
            this.handleTemplatesAPI(req, res);
        } else if (url.pathname.startsWith('/api/brands/')) {
            this.handleBrandAPI(req, res, url.pathname);
        } else if (url.pathname.startsWith('/upload/')) {
            this.handleUpload(req, res, url.pathname);
        } else if (url.pathname.startsWith('/templates/')) {
            this.handleTemplateServe(req, res, url.pathname);
        } else if (url.pathname === '/dashboard') {
            this.handleDashboard(req, res);
        } else {
            this.handleStaticFile(req, res);
        }
    }

    // Handle brands API
    handleBrandsAPI(req, res) {
        const brands = Array.from(this.brands.values()).map(brand => ({
            id: brand.id,
            name: brand.config.name,
            type: brand.config.type,
            theme: brand.config.theme,
            version: brand.config.version,
            status: brand.status,
            created_at: brand.config.created_at,
            updated_at: brand.config.updated_at
        }));

        this.sendJSONResponse(res, 200, { brands, count: brands.length });
    }

    // Handle templates API
    handleTemplatesAPI(req, res) {
        const templates = Array.from(this.templates.values()).map(template => ({
            id: template.id,
            name: template.config.name,
            type: template.config.type,
            theme: template.config.theme,
            version: template.config.version,
            hasPreview: template.preview.hasPreview,
            description: template.config.description,
            tagline: template.config.tagline
        }));

        this.sendJSONResponse(res, 200, { templates, count: templates.length });
    }

    // Handle brand API
    handleBrandAPI(req, res, pathname) {
        const brandId = pathname.split('/').pop();
        const brand = this.brands.get(brandId);

        if (!brand) {
            this.sendJSONResponse(res, 404, { error: 'Brand not found' });
            return;
        }

        if (req.method === 'GET') {
            this.sendJSONResponse(res, 200, brand);
        } else if (req.method === 'POST') {
            this.handleBrandUpdate(req, res, brandId);
        } else if (req.method === 'DELETE') {
            this.handleBrandDelete(req, res, brandId);
        }
    }

    // Handle brand update
    async handleBrandUpdate(req, res, brandId) {
        try {
            const body = await this.getRequestBody(req);
            const updates = JSON.parse(body);
            
            const brand = this.brands.get(brandId);
            if (!brand) {
                this.sendJSONResponse(res, 404, { error: 'Brand not found' });
                return;
            }

            // Update brand config
            Object.assign(brand.config, updates);
            brand.config.updated_at = Date.now();

            // Save updated config
            writeFileSync(
                join(CONFIG.brandsDir, brandId, 'config.json'),
                JSON.stringify(brand.config, null, 2)
            );

            // Broadcast update to connected clients
            this.broadcastUpdate('brand_updated', { brandId, config: brand.config });

            this.sendJSONResponse(res, 200, { success: true, brand: brand });
        } catch (error) {
            this.sendJSONResponse(res, 500, { error: error.message });
        }
    }

    // Handle brand delete
    async handleBrandDelete(req, res, brandId) {
        try {
            const brand = this.brands.get(brandId);
            if (!brand) {
                this.sendJSONResponse(res, 404, { error: 'Brand not found' });
                return;
            }

            // Archive brand data
            const archivePath = join(CONFIG.dataDir, 'archives', `${brandId}_${Date.now()}.tar.gz`);
            execSync(`tar -czf ${archivePath} -C ${CONFIG.brandsDir} ${brandId}`);

            // Remove brand directory
            execSync(`rm -rf ${join(CONFIG.brandsDir, brandId)}`);

            // Remove from memory
            this.brands.delete(brandId);

            // Broadcast update
            this.broadcastUpdate('brand_deleted', { brandId });

            this.sendJSONResponse(res, 200, { success: true });
        } catch (error) {
            this.sendJSONResponse(res, 500, { error: error.message });
        }
    }

    // Handle file upload
    async handleUpload(req, res, pathname) {
        try {
            const uploadType = pathname.split('/')[2];
            const brandId = pathname.split('/')[3];
            const filename = pathname.split('/').pop();

            if (!this.brands.has(brandId)) {
                this.sendJSONResponse(res, 404, { error: 'Brand not found' });
                return;
            }

            const uploadPath = join(CONFIG.uploadsDir, uploadType, brandId);
            mkdirSync(uploadPath, { recursive: true });

            const filePath = join(uploadPath, filename);
            
            // Save uploaded file
            const fileData = await this.getRequestBody(req);
            writeFileSync(filePath, fileData);

            // Update brand assets
            const brand = this.brands.get(brandId);
            brand.assets[uploadType + 's'].push({
                name: filename,
                path: filePath,
                size: statSync(filePath).size,
                type: extname(filename).toLowerCase()
            });

            this.broadcastUpdate('asset_uploaded', { brandId, uploadType, filename });

            this.sendJSONResponse(res, 200, { success: true, path: filePath });
        } catch (error) {
            this.sendJSONResponse(res, 500, { error: error.message });
        }
    }

    // Handle template serving
    handleTemplateServe(req, res, pathname) {
        const templateId = pathname.split('/')[2];
        const template = this.templates.get(templateId);

        if (!template) {
            this.sendJSONResponse(res, 404, { error: 'Template not found' });
            return;
        }

        const filePath = join(CONFIG.templatesDir, templateId, pathname.split('/').pop());
        
        if (existsSync(filePath)) {
            this.sendFileResponse(res, filePath);
        } else {
            this.sendJSONResponse(res, 404, { error: 'File not found' });
        }
    }

    // Handle dashboard
    handleDashboard(req, res) {
        const dashboardHTML = `
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>TURBOTBOT White Label Manager</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #f8fafc; }
        .container { max-width: 1200px; margin: 0 auto; padding: 20px; }
        .header { background: white; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); margin-bottom: 20px; }
        .nav { display: flex; gap: 20px; margin-bottom: 20px; }
        .nav button { padding: 10px 20px; border: none; border-radius: 6px; background: #3b82f6; color: white; cursor: pointer; }
        .nav button:hover { background: #2563eb; }
        .nav button.active { background: #1d4ed8; }
        .content { background: white; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }
        .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 20px; }
        .card { border: 1px solid #e5e7eb; border-radius: 8px; padding: 20px; transition: all 0.2s; }
        .card:hover { box-shadow: 0 4px 12px rgba(0,0,0,0.1); }
        .card h3 { margin-bottom: 10px; color: #1f2937; }
        .card p { color: #6b7280; margin-bottom: 15px; }
        .card button { width: 100%; padding: 8px 16px; border: none; border-radius: 6px; background: #10b981; color: white; cursor: pointer; }
        .card button:hover { background: #059669; }
        .card button.delete { background: #ef4444; }
        .card button.delete:hover { background: #dc2626; }
        .modal { display: none; position: fixed; top: 0; left: 0; width: 100%; height: 100%; background: rgba(0,0,0,0.5); z-index: 1000; }
        .modal-content { background: white; margin: 50px auto; padding: 20px; width: 90%; max-width: 600px; border-radius: 8px; }
        .modal-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; }
        .modal-header h2 { margin: 0; }
        .close { font-size: 24px; cursor: pointer; }
        .form-group { margin-bottom: 15px; }
        .form-group label { display: block; margin-bottom: 5px; font-weight: 500; }
        .form-group input, .form-group select, .form-group textarea { width: 100%; padding: 8px 12px; border: 1px solid #d1d5db; border-radius: 6px; }
        .form-group textarea { resize: vertical; min-height: 100px; }
        .form-actions { display: flex; gap: 10px; justify-content: flex-end; }
        .form-actions button { padding: 10px 20px; border: none; border-radius: 6px; cursor: pointer; }
        .btn-primary { background: #3b82f6; color: white; }
        .btn-primary:hover { background: #2563eb; }
        .btn-secondary { background: #6b7280; color: white; }
        .btn-secondary:hover { background: #4b5563; }
        .status { padding: 4px 8px; border-radius: 4px; font-size: 12px; font-weight: 500; }
        .status.active { background: #d1fae5; color: #065f46; }
        .status.inactive { background: #fee2e2; color: #991b1b; }
        .loading { text-align: center; padding: 40px; }
        .spinner { border: 4px solid #f3f4f6; border-top: 4px solid #3b82f6; border-radius: 50%; width: 40px; height: 40px; animation: spin 1s linear infinite; margin: 0 auto; }
        @keyframes spin { 0% { transform: rotate(0deg); } 100% { transform: rotate(360deg); } }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>TURBOTBOT White Label Manager</h1>
            <div class="nav">
                <button class="active" onclick="showSection('brands')">Brands</button>
                <button onclick="showSection('templates')">Templates</button>
                <button onclick="showSection('create')">Create Brand</button>
            </div>
        </div>

        <div id="brands-section" class="content">
            <h2>Brands</h2>
            <div id="brands-grid" class="grid">
                <div class="loading">
                    <div class="spinner"></div>
                    <p>Loading brands...</p>
                </div>
            </div>
        </div>

        <div id="templates-section" class="content" style="display: none;">
            <h2>Templates</h2>
            <div id="templates-grid" class="grid">
                <div class="loading">
                    <div class="spinner"></div>
                    <p>Loading templates...</p>
                </div>
            </div>
        </div>

        <div id="create-section" class="content" style="display: none;">
            <h2>Create New Brand</h2>
            <form id="create-brand-form">
                <div class="form-group">
                    <label for="brand-name">Brand Name</label>
                    <input type="text" id="brand-name" required>
                </div>
                <div class="form-group">
                    <label for="brand-type">Brand Type</label>
                    <select id="brand-type" required>
                        <option value="business">Business</option>
                        <option value="luxury">Luxury</option>
                        <option value="tech">Technology</option>
                        <option value="health">Health & Wellness</option>
                        <option value="education">Education</option>
                    </select>
                </div>
                <div class="form-group">
                    <label for="brand-theme">Theme</label>
                    <select id="brand-theme" required>
                        <option value="business">Business</option>
                        <option value="luxury">Luxury</option>
                        <option value="tech">Technology</option>
                        <option value="health">Health & Wellness</option>
                        <option value="education">Education</option>
                    </select>
                </div>
                <div class="form-group">
                    <label for="brand-tagline">Tagline</label>
                    <input type="text" id="brand-tagline" required>
                </div>
                <div class="form-group">
                    <label for="brand-description">Description</label>
                    <textarea id="brand-description" required></textarea>
                </div>
                <div class="form-actions">
                    <button type="button" class="btn-secondary" onclick="showSection('brands')">Cancel</button>
                    <button type="submit" class="btn-primary">Create Brand</button>
                </div>
            </form>
        </div>
    </div>

    <!-- Brand Edit Modal -->
    <div id="edit-modal" class="modal">
        <div class="modal-content">
            <div class="modal-header">
                <h2>Edit Brand</h2>
                <span class="close" onclick="closeModal()">&times;</span>
            </div>
            <form id="edit-brand-form">
                <div class="form-group">
                    <label for="edit-brand-name">Brand Name</label>
                    <input type="text" id="edit-brand-name" required>
                </div>
                <div class="form-group">
                    <label for="edit-brand-tagline">Tagline</label>
                    <input type="text" id="edit-brand-tagline" required>
                </div>
                <div class="form-group">
                    <label for="edit-brand-description">Description</label>
                    <textarea id="edit-brand-description" required></textarea>
                </div>
                <div class="form-actions">
                    <button type="button" class="btn-secondary" onclick="closeModal()">Cancel</button>
                    <button type="submit" class="btn-primary">Save Changes</button>
                </div>
            </form>
        </div>
    </div>

    <script>
        let currentEditingBrand = null;
        let ws = null;

        // Initialize WebSocket connection
        function initWebSocket() {
            ws = new WebSocket('ws://localhost:8080');
            ws.onmessage = function(event) {
                const data = JSON.parse(event.data);
                if (data.type === 'brand_updated') {
                    loadBrands();
                } else if (data.type === 'brand_deleted') {
                    loadBrands();
                }
            };
        }

        // Show section
        function showSection(section) {
            document.querySelectorAll('.content').forEach(el => el.style.display = 'none');
            document.getElementById(section + '-section').style.display = 'block';
            
            document.querySelectorAll('.nav button').forEach(btn => btn.classList.remove('active'));
            event.target.classList.add('active');
            
            if (section === 'brands') {
                loadBrands();
            } else if (section === 'templates') {
                loadTemplates();
            }
        }

        // Load brands
        async function loadBrands() {
            try {
                const response = await fetch('/api/brands');
                const data = await response.json();
                const grid = document.getElementById('brands-grid');
                
                grid.innerHTML = data.brands.map(brand => `
                    <div class="card">
                        <h3>${brand.name}</h3>
                        <p><strong>Type:</strong> ${brand.type}</p>
                        <p><strong>Theme:</strong> ${brand.theme}</p>
                        <p><strong>Status:</strong> <span class="status ${brand.status}">${brand.status}</span></p>
                        <p><strong>Version:</strong> ${brand.version}</p>
                        <button onclick="editBrand('${brand.id}')">Edit</button>
                        <button class="delete" onclick="deleteBrand('${brand.id}')">Delete</button>
                    </div>
                `).join('');
            } catch (error) {
                console.error('Error loading brands:', error);
            }
        }

        // Load templates
        async function loadTemplates() {
            try {
                const response = await fetch('/api/templates');
                const data = await response.json();
                const grid = document.getElementById('templates-grid');
                
                grid.innerHTML = data.templates.map(template => `
                    <div class="card">
                        <h3>${template.name}</h3>
                        <p><strong>Type:</strong> ${template.type}</p>
                        <p><strong>Theme:</strong> ${template.theme}</p>
                        <p><strong>Description:</strong> ${template.description}</p>
                        <p><strong>Tagline:</strong> ${template.tagline}</p>
                        ${template.hasPreview ? '<p><strong>Preview:</strong> Available</p>' : '<p><strong>Preview:</strong> Not available</p>'}
                        <button onclick="createFromTemplate('${template.id}')">Create from Template</button>
                    </div>
                `).join('');
            } catch (error) {
                console.error('Error loading templates:', error);
            }
        }

        // Edit brand
        function editBrand(brandId) {
            currentEditingBrand = brandId;
            // Load brand data and populate form
            fetch(\`/api/brands/\${brandId}\`)
                .then(response => response.json())
                .then(data => {
                    document.getElementById('edit-brand-name').value = data.config.name;
                    document.getElementById('edit-brand-tagline').value = data.config.tagline;
                    document.getElementById('edit-brand-description').value = data.config.description;
                    document.getElementById('edit-modal').style.display = 'block';
                });
        }

        // Delete brand
        async function deleteBrand(brandId) {
            if (confirm('Are you sure you want to delete this brand?')) {
                try {
                    const response = await fetch(\`/api/brands/\${brandId}\`, {
                        method: 'DELETE'
                    });
                    const data = await response.json();
                    if (data.success) {
                        loadBrands();
                    } else {
                        alert('Error deleting brand: ' + data.error);
                    }
                } catch (error) {
                    alert('Error deleting brand: ' + error.message);
                }
            }
        }

        // Create from template
        function createFromTemplate(templateId) {
            alert('Creating from template: ' + templateId);
            // Implement template-based brand creation
        }

        // Close modal
        function closeModal() {
            document.getElementById('edit-modal').style.display = 'none';
            currentEditingBrand = null;
        }

        // Handle create brand form
        document.getElementById('create-brand-form').addEventListener('submit', async function(e) {
            e.preventDefault();
            
            const formData = {
                name: document.getElementById('brand-name').value,
                type: document.getElementById('brand-type').value,
                theme: document.getElementById('brand-theme').value,
                tagline: document.getElementById('brand-tagline').value,
                description: document.getElementById('brand-description').value,
                version: '1.0.0',
                created_at: Date.now(),
                updated_at: Date.now()
            };
            
            try {
                const response = await fetch('/api/brands', {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json'
                    },
                    body: JSON.stringify(formData)
                });
                
                const data = await response.json();
                if (data.success) {
                    showSection('brands');
                    loadBrands();
                } else {
                    alert('Error creating brand: ' + data.error);
                }
            } catch (error) {
                alert('Error creating brand: ' + error.message);
            }
        });

        // Handle edit brand form
        document.getElementById('edit-brand-form').addEventListener('submit', async function(e) {
            e.preventDefault();
            
            const formData = {
                name: document.getElementById('edit-brand-name').value,
                tagline: document.getElementById('edit-brand-tagline').value,
                description: document.getElementById('edit-brand-description').value,
                updated_at: Date.now()
            };
            
            try {
                const response = await fetch(\`/api/brands/\${currentEditingBrand}\`, {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json'
                    },
                    body: JSON.stringify(formData)
                });
                
                const data = await response.json();
                if (data.success) {
                    closeModal();
                    loadBrands();
                } else {
                    alert('Error updating brand: ' + data.error);
                }
            } catch (error) {
                alert('Error updating brand: ' + error.message);
            }
        });

        // Initialize on load
        document.addEventListener('DOMContentLoaded', function() {
            initWebSocket();
            showSection('brands');
        });
    </script>
</body>
</html>
        `;

        res.writeHead(200, { 'Content-Type': 'text/html' });
        res.end(dashboardHTML);
    }

    // Handle static file serving
    handleStaticFile(req, res) {
        const filePath = join(__dirname, 'public', req.url);
        
        if (existsSync(filePath)) {
            this.sendFileResponse(res, filePath);
        } else {
            res.writeHead(404, { 'Content-Type': 'text/plain' });
            res.end('Not Found');
        }
    }

    // Send JSON response
    sendJSONResponse(res, statusCode, data) {
        res.writeHead(statusCode, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify(data, null, 2));
    }

    // Send file response
    sendFileResponse(res, filePath) {
        const stats = statSync(filePath);
        const ext = extname(filePath).toLowerCase();
        
        const mimeTypes = {
            '.html': 'text/html',
            '.css': 'text/css',
            '.js': 'application/javascript',
            '.json': 'application/json',
            '.png': 'image/png',
            '.jpg': 'image/jpeg',
            '.jpeg': 'image/jpeg',
            '.svg': 'image/svg+xml',
            '.webp': 'image/webp'
        };

        const mimeType = mimeTypes[ext] || 'application/octet-stream';
        
        res.writeHead(200, {
            'Content-Type': mimeType,
            'Content-Length': stats.size
        });
        
        const fileStream = readFileSync(filePath);
        res.end(fileStream);
    }

    // Get request body
    getRequestBody(req) {
        return new Promise((resolve, reject) => {
            let body = '';
            req.on('data', chunk => {
                body += chunk.toString();
            });
            req.on('end', () => {
                resolve(body);
            });
            req.on('error', reject);
        });
    }

    // Start WebSocket server
    startWebSocketServer() {
        this.wsServer = new WebSocketServer({ server: this.httpServer });
        
        this.wsServer.on('connection', (ws) => {
            const clientId = this.generateClientId();
            this.sessions.set(clientId, ws);
            
            ws.on('message', (message) => {
                try {
                    const data = JSON.parse(message);
                    this.handleWebSocketMessage(clientId, data, ws);
                } catch (error) {
                    console.error('WebSocket message error:', error);
                }
            });
            
            ws.on('close', () => {
                this.sessions.delete(clientId);
            });
            
            // Send welcome message
            ws.send(JSON.stringify({
                type: 'connected',
                clientId: clientId,
                timestamp: Date.now()
            }));
        });
    }

    // Handle WebSocket messages
    handleWebSocketMessage(clientId, data, ws) {
        switch (data.type) {
            case 'subscribe':
                ws.subscriptions = data.channels || [];
                break;
            case 'brand_request':
                this.handleBrandWebSocketRequest(clientId, data, ws);
                break;
            case 'template_request':
                this.handleTemplateWebSocketRequest(clientId, data, ws);
                break;
            default:
                console.log('Unknown WebSocket message type:', data.type);
        }
    }

    // Handle brand WebSocket request
    handleBrandWebSocketRequest(clientId, data, ws) {
        const brandId = data.brandId;
        const brand = this.brands.get(brandId);
        
        if (brand) {
            ws.send(JSON.stringify({
                type: 'brand_data',
                brandId: brandId,
                data: brand
            }));
        } else {
            ws.send(JSON.stringify({
                type: 'error',
                message: 'Brand not found'
            }));
        }
    }

    // Handle template WebSocket request
    handleTemplateWebSocketRequest(clientId, data, ws) {
        const templateId = data.templateId;
        const template = this.templates.get(templateId);
        
        if (template) {
            ws.send(JSON.stringify({
                type: 'template_data',
                templateId: templateId,
                data: template
            }));
        } else {
            ws.send(JSON.stringify({
                type: 'error',
                message: 'Template not found'
            }));
        }
    }

    // Broadcast update to all connected clients
    broadcastUpdate(type, data) {
        const message = JSON.stringify({
            type: type,
            data: data,
            timestamp: Date.now()
        });
        
        this.sessions.forEach((ws) => {
            if (ws.readyState === 1) { // WebSocket.OPEN
                ws.send(message);
            }
        });
    }

    // Generate client ID
    generateClientId() {
        return 'client_' + Math.random().toString(36).substr(2, 9);
    }

    // Start cleanup timer
    startCleanupTimer() {
        setInterval(() => {
            this.cleanupTempFiles();
        }, 3600000); // Clean up every hour
    }

    // Clean up temporary files
    cleanupTempFiles() {
        try {
            if (existsSync(CONFIG.tempDir)) {
                const files = readdirSync(CONFIG.tempDir);
                const now = Date.now();
                
                for (const file of files) {
                    const filePath = join(CONFIG.tempDir, file);
                    const stats = statSync(filePath);
                    
                    if (now - stats.mtime.getTime() > 3600000) { // Older than 1 hour
                        execSync(`rm ${filePath}`);
                    }
                }
            }
        } catch (error) {
            console.error('Error cleaning up temp files:', error);
        }
    }

    // Create brand from template
    async createBrandFromTemplate(templateId, brandData) {
        try {
            const template = this.templates.get(templateId);
            if (!template) {
                throw new Error('Template not found');
            }

            // Generate brand ID
            const brandId = this.generateBrandId(brandData.name);
            
            // Create brand directory
            const brandDir = join(CONFIG.brandsDir, brandId);
            mkdirSync(brandDir, { recursive: true });

            // Copy template files
            execSync(`cp -r ${join(CONFIG.templatesDir, templateId)}/* ${brandDir}/`);

            // Update brand configuration
            const config = { ...template.config, ...brandData };
            config.id = brandId;
            config.created_at = Date.now();
            config.updated_at = Date.now();

            // Save brand config
            writeFileSync(join(brandDir, 'config.json'), JSON.stringify(config, null, 2));

            // Load brand into memory
            this.loadBrand(brandId);

            // Generate assets
            await this.generateBrandAssets(brandId, config);

            return { success: true, brandId: brandId };
        } catch (error) {
            return { success: false, error: error.message };
        }
    }

    // Generate brand ID
    generateBrandId(name) {
        const cleanName = name.toLowerCase().replace(/[^a-z0-9]/g, '-');
        const hash = createHash('md5').update(cleanName + Date.now()).digest('hex').substr(0, 8);
        return `brand_${cleanName}_${hash}`;
    }

    // Generate brand assets
    async generateBrandAssets(brandId, config) {
        const brandDir = join(CONFIG.brandsDir, brandId);
        
        // Generate logo variations
        const logoDir = join(brandDir, 'logos');
        mkdirSync(logoDir, { recursive: true });
        
        // Create placeholder logo if none exists
        if (!existsSync(join(brandDir, 'logo.png'))) {
            const svgLogo = this.generateLogoSVG(config.name, config.primary_color);
            writeFileSync(join(logoDir, 'logo.svg'), svgLogo);
        }

        // Generate color scheme CSS
        const cssContent = this.generateColorSchemeCSS(config.ui_components.color_scheme);
        writeFileSync(join(brandDir, 'styles.css'), cssContent);

        // Generate configuration files
        this.generateConfigFiles(brandId, config);
    }

    // Generate logo SVG
    generateLogoSVG(name, primaryColor) {
        const text = name.split(' ').map(word => word[0]).join('').toUpperCase();
        return `
<svg width="200" height="200" viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg">
  <rect width="200" height="200" fill="${primaryColor}" rx="20"/>
  <text x="100" y="100" font-family="Arial, sans-serif" font-size="60" font-weight="bold" text-anchor="middle" fill="white">${text}</text>
</svg>
        `;
    }

    // Generate color scheme CSS
    generateColorSchemeCSS(scheme) `
:root {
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
}
    `;

    // Generate configuration files
    generateConfigFiles(brandId, config) {
        const brandDir = join(CONFIG.brandsDir, brandId);
        
        // Generate deployment configuration
        const deployConfig = {
            brand: config.name,
            version: config.version,
            services: config.service_categories.map(cat => ({
                id: cat.id,
                name: cat.name,
                enabled: cat.enabled
            })),
            integrations: config.integrations,
            deployment: config.deployment
        };
        
        writeFileSync(join(brandDir, 'deploy.json'), JSON.stringify(deployConfig, null, 2));
        
        // Generate monitoring configuration
        const monitorConfig = {
            brand: config.name,
            metrics: config.monitoring.metrics,
            alerts: config.monitoring.alerts,
            logging: config.monitoring.logging
        };
        
        writeFileSync(join(brandDir, 'monitor.json'), JSON.stringify(monitorConfig, null, 2));
    }

    // Get status
    getStatus() {
        return {
            brands: this.brands.size,
            templates: this.templates.size,
            sessions: this.sessions.size,
            uptime: process.uptime(),
            memory: process.memoryUsage(),
            timestamp: Date.now()
        };
    }
}

// Main execution
if (import.meta.url === `file://${process.argv[1]}`) {
    const manager = new WhiteLabelManager();
    
    // Handle graceful shutdown
    process.on('SIGINT', () => {
        console.log('\nReceived SIGINT, shutting down gracefully...');
        if (manager.wsServer) {
            manager.wsServer.close();
        }
        if (manager.httpServer) {
            manager.httpServer.close();
        }
        process.exit(0);
    });

    process.on('SIGTERM', () => {
        console.log('\nReceived SIGTERM, shutting down gracefully...');
        if (manager.wsServer) {
            manager.wsServer.close();
        }
        if (manager.httpServer) {
            manager.httpServer.close();
        }
        process.exit(0);
    });

    // Start manager
    manager.init().catch(error => {
        console.error('Failed to start White Label Manager:', error);
        process.exit(1);
    });
}

export { WhiteLabelManager, CONFIG };