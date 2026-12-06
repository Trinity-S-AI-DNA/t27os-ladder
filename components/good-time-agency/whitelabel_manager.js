// TURBOTBOT White-Label Manager
class WhiteLabelManager {
    constructor() {
        this.apiBase = '/api/v1/whitelabel';
        this.currentBrand = null;
        this.currentTemplate = null;
        this.init();
    }

    init() {
        this.setupEventListeners();
        this.loadDashboard();
        this.loadBrands();
        this.loadTemplates();
        this.loadAssets();
        this.loadDeployments();
    }

    setupEventListeners() {
        // Tab navigation
        document.querySelectorAll('[data-tab]').forEach(tab => {
            tab.addEventListener('click', (e) => {
                e.preventDefault();
                this.switchTab(e.target.dataset.tab);
            });
        });

        // File upload handlers
        const uploadArea = document.getElementById('upload-area');
        const fileInput = document.getElementById('asset-upload');

        uploadArea.addEventListener('click', () => fileInput.click());
        uploadArea.addEventListener('dragover', (e) => {
            e.preventDefault();
            uploadArea.classList.add('dragover');
        });
        uploadArea.addEventListener('dragleave', () => {
            uploadArea.classList.remove('dragover');
        });
        uploadArea.addEventListener('drop', (e) => {
            e.preventDefault();
            uploadArea.classList.remove('dragover');
            this.handleFileUpload(e.dataTransfer.files);
        });

        fileInput.addEventListener('change', (e) => {
            this.handleFileUpload(e.target.files);
        });

        // Form submissions
        document.getElementById('create-brand-form').addEventListener('submit', (e) => {
            e.preventDefault();
            this.createBrand();
        });

        document.getElementById('deployment-form').addEventListener('submit', (e) => {
            e.preventDefault();
            this.handleDeployment();
        });

        document.getElementById('deploy-form').addEventListener('submit', (e) => {
            e.preventDefault();
            this.executeDeployment();
        });
    }

    switchTab(tabName) {
        // Hide all tabs
        document.querySelectorAll('.tab-content').forEach(tab => {
            tab.style.display = 'none';
        });

        // Show selected tab
        document.getElementById(`${tabName}-tab`).style.display = 'block';

        // Update active nav link
        document.querySelectorAll('.nav-link').forEach(link => {
            link.classList.remove('active');
        });
        document.querySelector(`[data-tab="${tabName}"]`).classList.add('active');

        // Load tab-specific data
        switch(tabName) {
            case 'brands':
                this.loadBrands();
                break;
            case 'templates':
                this.loadTemplates();
                break;
            case 'assets':
                this.loadAssets();
                break;
            case 'deployment':
                this.loadDeployments();
                break;
        }
    }

    async loadDashboard() {
        try {
            const response = await fetch(`${this.apiBase}/dashboard`);
            const data = await response.json();
            
            document.getElementById('total-brands').textContent = data.total_brands || 0;
            document.getElementById('active-templates').textContent = data.active_templates || 0;
            document.getElementById('total-deployments').textContent = data.total_deployments || 0;
            
            this.renderRecentActivity(data.recent_activity || []);
        } catch (error) {
            this.showToast('Error loading dashboard', 'error');
        }
    }

    async loadBrands() {
        try {
            const response = await fetch(`${this.apiBase}/brands`);
            const brands = await response.json();
            
            const brandList = document.getElementById('brand-list');
            brandList.innerHTML = '';
            
            if (brands.length === 0) {
                brandList.innerHTML = '<div class="text-center text-muted py-4">No brands found</div>';
                return;
            }

            brands.forEach(brand => {
                const brandItem = document.createElement('div');
                brandItem.className = 'brand-item';
                brandItem.innerHTML = `
                    <div class="d-flex align-items-center">
                        <img src="${brand.logo || 'https://picsum.photos/seed/' + brand.id + '/50/50.jpg'}" 
                             alt="${brand.name}" class="brand-logo me-3">
                        <div>
                            <h6 class="mb-0">${brand.name}</h6>
                            <small class="text-muted">${brand.description || 'No description'}</small>
                        </div>
                    </div>
                `;
                brandItem.addEventListener('click', () => this.selectBrand(brand));
                brandList.appendChild(brandItem);
            });
        } catch (error) {
            this.showToast('Error loading brands', 'error');
        }
    }

    async loadTemplates() {
        try {
            const response = await fetch(`${this.apiBase}/templates`);
            const templates = await response.json();
            
            const templateGrid = document.getElementById('template-grid');
            templateGrid.innerHTML = '';
            
            if (templates.length === 0) {
                templateGrid.innerHTML = '<div class="text-center text-muted py-4">No templates found</div>';
                return;
            }

            templates.forEach(template => {
                const templateCard = document.createElement('div');
                templateCard.className = 'template-card';
                templateCard.innerHTML = `
                    <img src="${template.preview || 'https://picsum.photos/seed/' + template.id + '/300/200.jpg'}" 
                         alt="${template.name}" class="img-fluid mb-3">
                    <h5>${template.name}</h5>
                    <p class="text-muted">${template.description}</p>
                    <small class="text-muted">Category: ${template.category}</small>
                `;
                templateCard.addEventListener('click', () => this.selectTemplate(template));
                templateGrid.appendChild(templateCard);
            });
        } catch (error) {
            this.showToast('Error loading templates', 'error');
        }
    }

    async loadAssets() {
        try {
            const response = await fetch(`${this.apiBase}/assets`);
            const assets = await response.json();
            
            const recentAssets = document.getElementById('recent-assets');
            recentAssets.innerHTML = '';
            
            if (assets.length === 0) {
                recentAssets.innerHTML = '<div class="text-center text-muted py-4">No assets found</div>';
                return;
            }

            assets.slice(0, 5).forEach(asset => {
                const assetItem = document.createElement('div');
                assetItem.className = 'd-flex align-items-center mb-2';
                assetItem.innerHTML = `
                    <img src="${asset.url}" alt="${asset.name}" class="me-3" 
                         style="width: 40px; height: 40px; object-fit: cover; border-radius: 4px;">
                    <div class="flex-grow-1">
                        <small class="d-block">${asset.name}</small>
                        <small class="text-muted">${this.formatFileSize(asset.size)}</small>
                    </div>
                    <button class="btn btn-sm btn-outline-danger" onclick="whiteLabelManager.deleteAsset('${asset.id}')">
                        <i class="fas fa-trash"></i>
                    </button>
                `;
                recentAssets.appendChild(assetItem);
            });
        } catch (error) {
            this.showToast('Error loading assets', 'error');
        }
    }

    async loadDeployments() {
        try {
            const response = await fetch(`${this.apiBase}/deployments`);
            const deployments = await response.json();
            
            const deploymentList = document.getElementById('deployment-list');
            deploymentList.innerHTML = '';
            
            if (deployments.length === 0) {
                deploymentList.innerHTML = '<div class="text-center text-muted py-4">No deployments found</div>';
                return;
            }

            deployments.forEach(deployment => {
                const deploymentItem = document.createElement('div');
                deploymentItem.className = 'mb-3 p-3 border rounded';
                deploymentItem.innerHTML = `
                    <div class="d-flex justify-content-between align-items-start">
                        <div>
                            <h6 class="mb-1">${deployment.brand_name}</h6>
                            <small class="text-muted">${deployment.environment} • ${deployment.domain}</small>
                        </div>
                        <span class="badge ${this.getDeploymentStatusClass(deployment.status)}">
                            ${deployment.status}
                        </span>
                    </div>
                    <div class="mt-2">
                        <small class="text-muted">Deployed: ${new Date(deployment.deployed_at).toLocaleString()}</small>
                    </div>
                    <div class="mt-2">
                        <button class="btn btn-sm btn-outline-primary me-2" onclick="whiteLabelManager.viewDeployment('${deployment.id}')">
                            View
                        </button>
                        <button class="btn btn-sm btn-outline-danger" onclick="whiteLabelManager.deleteDeployment('${deployment.id}')">
                            Delete
                        </button>
                    </div>
                `;
                deploymentList.appendChild(deploymentItem);
            });
        } catch (error) {
            this.showToast('Error loading deployments', 'error');
        }
    }

    selectBrand(brand) {
        this.currentBrand = brand;
        
        // Update UI to show selected brand
        document.querySelectorAll('.brand-item').forEach(item => {
            item.classList.remove('active');
        });
        event.target.closest('.brand-item').classList.add('active');
        
        // Show brand details
        const brandDetails = document.getElementById('brand-details');
        brandDetails.innerHTML = `
            <div class="row">
                <div class="col-md-4">
                    <img src="${brand.logo || 'https://picsum.photos/seed/' + brand.id + '/200/200.jpg'}" 
                         alt="${brand.name}" class="img-fluid rounded mb-3">
                    <button class="btn btn-primary w-100 mb-2" onclick="whiteLabelManager.editBrand('${brand.id}')">
                        <i class="fas fa-edit me-2"></i>Edit Brand
                    </button>
                    <button class="btn btn-outline-primary w-100 mb-2" onclick="whiteLabelManager.previewBrand('${brand.id}')">
                        <i class="fas fa-eye me-2"></i>Preview
                    </button>
                    <button class="btn btn-outline-danger w-100" onclick="whiteLabelManager.deleteBrand('${brand.id}')">
                        <i class="fas fa-trash me-2"></i>Delete Brand
                    </button>
                </div>
                <div class="col-md-8">
                    <h4>${brand.name}</h4>
                    <p class="text-muted">${brand.description || 'No description'}</p>
                    
                    <div class="mb-3">
                        <h6>Brand Colors</h6>
                        <div class="d-flex align-items-center mb-2">
                            <span class="me-2">Primary:</span>
                            <div class="color-picker" style="background-color: ${brand.primary_color || '#6366f1'}"></div>
                            <span class="ms-2">${brand.primary_color || '#6366f1'}</span>
                        </div>
                        <div class="d-flex align-items-center">
                            <span class="me-2">Secondary:</span>
                            <div class="color-picker" style="background-color: ${brand.secondary_color || '#8b5cf6'}"></div>
                            <span class="ms-2">${brand.secondary_color || '#8b5cf6'}</span>
                        </div>
                    </div>
                    
                    <div class="mb-3">
                        <h6>Template</h6>
                        <p class="text-muted">${brand.template_name || 'No template selected'}</p>
                    </div>
                    
                    <div class="mb-3">
                        <h6>Configuration</h6>
                        <pre class="bg-light p-3 rounded"><code>${JSON.stringify(brand.config || {}, null, 2)}</code></pre>
                    </div>
                    
                    <div class="mb-3">
                        <h6>Custom CSS</h6>
                        <pre class="bg-light p-3 rounded"><code>${brand.custom_css || 'No custom CSS'}</code></pre>
                    </div>
                </div>
            </div>
        `;
    }

    selectTemplate(template) {
        this.currentTemplate = template;
        
        // Update UI to show selected template
        document.querySelectorAll('.template-card').forEach(card => {
            card.classList.remove('selected');
        });
        event.target.closest('.template-card').classList.add('selected');
        
        // Show template preview
        this.showTemplatePreview(template);
    }

    showTemplatePreview(template) {
        const previewContainer = document.getElementById('preview-container');
        previewContainer.innerHTML = `
            <div class="preview-header">
                <div class="d-flex align-items-center">
                    <img src="${template.preview || 'https://picsum.photos/seed/' + template.id + '/60/60.jpg'}" 
                         alt="${template.name}" class="brand-logo me-3">
                    <div>
                        <h4>${template.name}</h4>
                        <p class="mb-0">${template.description}</p>
                    </div>
                </div>
            </div>
            <div class="row">
                <div class="col-md-6">
                    <h5>Template Features</h5>
                    <ul>
                        ${template.features.map(feature => `<li>${feature}</li>`).join('')}
                    </ul>
                </div>
                <div class="col-md-6">
                    <h5>Template Configuration</h5>
                    <pre class="bg-light p-3 rounded"><code>${JSON.stringify(template.config || {}, null, 2)}</code></pre>
                </div>
            </div>
        `;
        
        // Show preview modal
        const modal = new bootstrap.Modal(document.getElementById('previewModal'));
        modal.show();
    }

    async handleFileUpload(files) {
        if (files.length === 0) return;
        
        const uploadProgress = document.getElementById('upload-progress');
        const progressFill = document.getElementById('progress-fill');
        const progressText = document.getElementById('progress-text');
        
        uploadProgress.style.display = 'block';
        
        const formData = new FormData();
        for (let file of files) {
            formData.append('assets[]', file);
        }
        
        try {
            const response = await fetch(`${this.apiBase}/assets/upload`, {
                method: 'POST',
                body: formData
            });
            
            if (response.ok) {
                this.showToast('Files uploaded successfully', 'success');
                this.loadAssets();
            } else {
                throw new Error('Upload failed');
            }
        } catch (error) {
            this.showToast('Error uploading files', 'error');
        } finally {
            uploadProgress.style.display = 'none';
            progressFill.style.width = '0%';
            progressText.textContent = 'Uploading...';
        }
    }

    async createBrand() {
        const form = document.getElementById('create-brand-form');
        const formData = new FormData(form);
        
        const brandData = {
            name: formData.get('name'),
            description: formData.get('description'),
            primary_color: formData.get('primary_color'),
            secondary_color: formData.get('secondary_color'),
            template_id: formData.get('template_id'),
            custom_css: formData.get('custom_css'),
            config: {}
        };
        
        try {
            const response = await fetch(`${this.apiBase}/brands`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(brandData)
            });
            
            if (response.ok) {
                this.showToast('Brand created successfully', 'success');
                bootstrap.Modal.getInstance(document.getElementById('createBrandModal')).hide();
                this.loadBrands();
                this.loadDashboard();
            } else {
                throw new Error('Failed to create brand');
            }
        } catch (error) {
            this.showToast('Error creating brand', 'error');
        }
    }

    async editBrand(brandId) {
        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`);
            const brand = await response.json();
            
            // Populate form with brand data
            document.getElementById('brand-name').value = brand.name;
            document.getElementById('brand-description').value = brand.description || '';
            document.getElementById('primary-color').value = brand.primary_color || '#6366f1';
            document.getElementById('secondary-color').value = brand.secondary_color || '#8b5cf6';
            document.getElementById('brand-css').value = brand.custom_css || '';
            
            // Show edit modal
            const modal = new bootstrap.Modal(document.getElementById('createBrandModal'));
            modal.show();
            
            // Update form handler for edit
            const form = document.getElementById('create-brand-form');
            form.onsubmit = async (e) => {
                e.preventDefault();
                await this.updateBrand(brandId);
            };
        } catch (error) {
            this.showToast('Error loading brand for editing', 'error');
        }
    }

    async updateBrand(brandId) {
        const form = document.getElementById('create-brand-form');
        const formData = new FormData(form);
        
        const brandData = {
            name: formData.get('name'),
            description: formData.get('description'),
            primary_color: formData.get('primary_color'),
            secondary_color: formData.get('secondary_color'),
            custom_css: formData.get('custom_css'),
            config: {}
        };
        
        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`, {
                method: 'PUT',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(brandData)
            });
            
            if (response.ok) {
                this.showToast('Brand updated successfully', 'success');
                bootstrap.Modal.getInstance(document.getElementById('createBrandModal')).hide();
                this.loadBrands();
                this.loadDashboard();
            } else {
                throw new Error('Failed to update brand');
            }
        } catch (error) {
            this.showToast('Error updating brand', 'error');
        }
    }

    async deleteBrand(brandId) {
        if (!confirm('Are you sure you want to delete this brand?')) return;
        
        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}`, {
                method: 'DELETE'
            });
            
            if (response.ok) {
                this.showToast('Brand deleted successfully', 'success');
                this.loadBrands();
                this.loadDashboard();
            } else {
                throw new Error('Failed to delete brand');
            }
        } catch (error) {
            this.showToast('Error deleting brand', 'error');
        }
    }

    async previewBrand(brandId) {
        try {
            const response = await fetch(`${this.apiBase}/brands/${brandId}/preview`);
            const previewData = await response.json();
            
            // Generate preview HTML
            const previewContainer = document.getElementById('preview-container');
            previewContainer.innerHTML = `
                <div class="preview-header" style="background: linear-gradient(135deg, ${previewData.primary_color}, ${previewData.secondary_color});">
                    <div class="d-flex align-items-center">
                        <img src="${previewData.logo || 'https://picsum.photos/seed/' + brandId + '/60/60.jpg'}" 
                             alt="${previewData.name}" class="brand-logo me-3">
                        <div>
                            <h4>${previewData.name}</h4>
                            <p class="mb-0">${previewData.description || ''}</p>
                        </div>
                    </div>
                </div>
                <div class="mt-4">
                    <h5>Brand Preview</h5>
                    <p>This is a preview of how your brand will look with the selected template.</p>
                    <div class="mt-3">
                        <h6>Custom Elements</h6>
                        <div class="row">
                            <div class="col-md-6">
                                <div class="card">
                                    <div class="card-body">
                                        <h6>Header</h6>
                                        <p class="text-muted">Custom header with brand colors</p>
                                    </div>
                                </div>
                            </div>
                            <div class="col-md-6">
                                <div class="card">
                                    <div class="card-body">
                                        <h6>Footer</h6>
                                        <p class="text-muted">Custom footer with brand information</p>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            `;
            
            // Show preview modal
            const modal = new bootstrap.Modal(document.getElementById('previewModal'));
            modal.show();
        } catch (error) {
            this.showToast('Error generating preview', 'error');
        }
    }

    async handleDeployment() {
        const form = document.getElementById('deployment-form');
        const formData = new FormData(form);
        
        const deploymentData = {
            environment: formData.get('environment'),
            domain: formData.get('domain'),
            ssl_cert: formData.get('ssl_cert'),
            config: JSON.parse(formData.get('config') || '{}')
        };
        
        try {
            const response = await fetch(`${this.apiBase}/deployments`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(deploymentData)
            });
            
            if (response.ok) {
                this.showToast('Deployment created successfully', 'success');
                form.reset();
                this.loadDeployments();
            } else {
                throw new Error('Failed to create deployment');
            }
        } catch (error) {
            this.showToast('Error creating deployment', 'error');
        }
    }

    async executeDeployment() {
        const form = document.getElementById('deploy-form');
        const formData = new FormData(form);
        
        const deploymentData = {
            brand_id: formData.get('brand_id'),
            environment: formData.get('environment'),
            domain: formData.get('domain'),
            analytics: formData.get('analytics') === 'on',
            caching: formData.get('caching') === 'on',
            compression: formData.get('compression') === 'on'
        };
        
        try {
            this.showToast('Starting deployment...', 'info');
            
            const response = await fetch(`${this.apiBase}/deployments/execute`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(deploymentData)
            });
            
            if (response.ok) {
                this.showToast('Deployment started successfully', 'success');
                bootstrap.Modal.getInstance(document.getElementById('deployModal')).hide();
                this.loadDeployments();
            } else {
                throw new Error('Failed to start deployment');
            }
        } catch (error) {
            this.showToast('Error starting deployment', 'error');
        }
    }

    async deleteAsset(assetId) {
        if (!confirm('Are you sure you want to delete this asset?')) return;
        
        try {
            const response = await fetch(`${this.apiBase}/assets/${assetId}`, {
                method: 'DELETE'
            });
            
            if (response.ok) {
                this.showToast('Asset deleted successfully', 'success');
                this.loadAssets();
            } else {
                throw new Error('Failed to delete asset');
            }
        } catch (error) {
            this.showToast('Error deleting asset', 'error');
        }
    }

    async deleteDeployment(deploymentId) {
        if (!confirm('Are you sure you want to delete this deployment?')) return;
        
        try {
            const response = await fetch(`${this.apiBase}/deployments/${deploymentId}`, {
                method: 'DELETE'
            });
            
            if (response.ok) {
                this.showToast('Deployment deleted successfully', 'success');
                this.loadDeployments();
            } else {
                throw new Error('Failed to delete deployment');
            }
        } catch (error) {
            this.showToast('Error deleting deployment', 'error');
        }
    }

    async viewDeployment(deploymentId) {
        try {
            const response = await fetch(`${this.apiBase}/deployments/${deploymentId}`);
            const deployment = await response.json();
            
            // Show deployment details in a new modal or tab
            this.showToast(`Viewing deployment: ${deployment.name}`, 'info');
        } catch (error) {
            this.showToast('Error loading deployment details', 'error');
        }
    }

    renderRecentActivity(activity) {
        const container = document.getElementById('recent-activity');
        
        if (activity.length === 0) {
            container.innerHTML = '<div class="text-center text-muted py-4"><i class="fas fa-chart-line fa-2x mb-2"></i><p>No recent activity</p></div>';
            return;
        }
        
        container.innerHTML = activity.map(item => `
            <div class="d-flex align-items-center mb-3">
                <div class="me-3">
                    <i class="fas fa-${this.getActivityIcon(item.type)} fa-lg text-${this.getActivityColor(item.type)}"></i>
                </div>
                <div class="flex-grow-1">
                    <h6 class="mb-0">${item.title}</h6>
                    <small class="text-muted">${new Date(item.timestamp).toLocaleString()}</small>
                </div>
                <span class="badge bg-${this.getActivityColor(item.type)}">${item.status}</span>
            </div>
        `).join('');
    }

    getActivityIcon(type) {
        const icons = {
            'brand_created': 'plus',
            'brand_updated': 'edit',
            'brand_deleted': 'trash',
            'template_applied': 'layer-group',
            'deployment_started': 'rocket',
            'deployment_completed': 'check-circle',
            'asset_uploaded': 'upload',
            'asset_deleted': 'trash'
        };
        return icons[type] || 'circle';
    }

    getActivityColor(type) {
        const colors = {
            'brand_created': 'success',
            'brand_updated': 'primary',
            'brand_deleted': 'danger',
            'template_applied': 'info',
            'deployment_started': 'warning',
            'deployment_completed': 'success',
            'asset_uploaded': 'primary',
            'asset_deleted': 'danger'
        };
        return colors[type] || 'secondary';
    }

    getDeploymentStatusClass(status) {
        const classes = {
            'pending': 'bg-warning',
            'in_progress': 'bg-info',
            'completed': 'bg-success',
            'failed': 'bg-danger',
            'cancelled': 'bg-secondary'
        };
        return classes[status] || 'bg-secondary';
    }

    formatFileSize(bytes) {
        if (bytes === 0) return '0 Bytes';
        const k = 1024;
        const sizes = ['Bytes', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }

    showToast(message, type = 'info') {
        const toastContainer = document.querySelector('.toast-container');
        const toastId = 'toast-' + Date.now();
        
        const toastHtml = `
            <div id="${toastId}" class="toast" role="alert" aria-live="assertive" aria-atomic="true">
                <div class="toast-header">
                    <i class="fas fa-${this.getToastIcon(type)} me-2 text-${type}"></i>
                    <strong class="me-auto">TURBOTBOT</strong>
                    <button type="button" class="btn-close" data-bs-dismiss="toast"></button>
                </div>
                <div class="toast-body">
                    ${message}
                </div>
            </div>
        `;
        
        toastContainer.insertAdjacentHTML('beforeend', toastHtml);
        
        const toastElement = document.getElementById(toastId);
        const toast = new bootstrap.Toast(toastElement);
        toast.show();
        
        // Remove toast element after it's hidden
        toastElement.addEventListener('hidden.bs.toast', () => {
            toastElement.remove();
        });
    }

    getToastIcon(type) {
        const icons = {
            'success': 'check-circle',
            'error': 'exclamation-triangle',
            'warning': 'exclamation-triangle',
            'info': 'info-circle'
        };
        return icons[type] || 'info-circle';
    }
}

// Initialize the WhiteLabelManager when the page loads
document.addEventListener('DOMContentLoaded', () => {
    window.whiteLabelManager = new WhiteLabelManager();
});

// Global functions for HTML onclick handlers
function showCreateBrandModal() {
    document.getElementById('create-brand-form').reset();
    const modal = new bootstrap.Modal(document.getElementById('createBrandModal'));
    modal.show();
}

function showCreateTemplateModal() {
    // Implementation for creating templates
    alert('Template creation functionality would be implemented here');
}

function showDeployModal() {
    const modal = new bootstrap.Modal(document.getElementById('deployModal'));
    modal.show();
}

function createBrand() {
    whiteLabelManager.createBrand();
}

function deployPreview() {
    whiteLabelManager.deployPreview();
}

function executeDeployment() {
    whiteLabelManager.executeDeployment();
}