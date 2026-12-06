# TURBOTBOT White-Label Manager - Quick Start Guide

## 🚀 Getting Started in 5 Minutes

This guide will help you get up and running with the TURBOTBOT White-Label Manager quickly and easily.

## 1. Installation & Setup

### Prerequisites
- Node.js 16+ (for CLI tool)
- Modern web browser (for dashboard)
- API server running on `http://localhost:8080`

### Quick Setup
```bash
# Clone the repository
git clone <repository-url>
cd woody-weed-bot

# Install dependencies
npm install

# Start the development server
npm run dev
```

## 2. Choose Your Interface

### Option 1: Web Dashboard (Recommended for Beginners)
```bash
# Open the dashboard in your browser
open whitelabel_dashboard.html
```

### Option 2: CLI Tool (Recommended for Developers)
```bash
# Interactive mode
node whitelabel_cli.mjs

# Direct commands
node whitelabel_cli.mjs create
node whitelabel_cli.mjs list
```

### Option 3: JavaScript API (Recommended for Integration)
```javascript
import { WhiteLabelManager } from './whitelabel_manager.js';

const manager = new WhiteLabelManager();
await manager.loadBrands();
```

## 3. Create Your First Brand

### Using Web Dashboard
1. Open `whitelabel_dashboard.html`
2. Click "Create Brand" button
3. Fill in the brand details:
   - **Name**: Your brand name
   - **Description**: Brief description
   - **Colors**: Primary and secondary colors
   - **Template**: Choose from available templates
4. Click "Create Brand"

### Using CLI
```bash
node whitelabel_cli.mjs create
```

Follow the interactive prompts to create your brand.

### Using JavaScript API
```javascript
const brandData = {
  name: "My Awesome Brand",
  description: "A beautiful branded instance",
  primary_color: "#6366f1",
  secondary_color: "#8b5cf6",
  template_id: "modern-template"
};

await manager.createBrand(brandData);
```

## 4. Customize Your Brand

### Template Selection
Choose from three pre-built templates:
- **Modern**: Clean, contemporary design
- **Classic**: Traditional, professional design
- **Minimal**: Simple, focused design

### Customization Options
```javascript
const customBrand = {
  name: "My Custom Brand",
  primary_color: "#ff6b6b",
  secondary_color: "#4ecdc4",
  custom_css: `
    .brand-header {
      background: linear-gradient(135deg, #ff6b6b, #4ecdc4);
    }
  `,
  config: {
    analytics: true,
    caching: true,
    social_links: {
      facebook: "https://facebook.com/mybrand",
      twitter: "https://twitter.com/mybrand"
    }
  }
};
```

## 5. Deploy Your Brand

### Web Dashboard Deployment
1. Select your brand from the list
2. Click "Deploy Brand"
3. Choose environment:
   - **Development**: For testing
   - **Staging**: For review
   - **Production**: For live use
4. Configure domain and settings
5. Click "Deploy Now"

### CLI Deployment
```bash
node whitelabel_cli.mjs deploy 123
```

Replace `123` with your brand ID.

## 6. Monitor & Manage

### Dashboard Features
- **Real-time monitoring** of brand deployments
- **Analytics dashboard** with usage statistics
- **Asset management** for images and files
- **Configuration backup** and restore

### CLI Commands
```bash
# List all brands
node whitelabel_cli.mjs list

# Show brand details
node whitelabel_cli.mjs show 123

# Update brand
node whitelabel_cli.mjs update 123

# Delete brand
node whitelabel_cli.mjs delete 123

# Manage assets
node whitelabel_cli.mjs assets

# Manage configuration
node whitelabel_cli.mjs config
```

## 7. Templates & Customization

### Available Templates
1. **Modern Template**
   - Clean, contemporary design
   - Responsive layout
   - Dark mode support
   - Customizable colors

2. **Classic Template**
   - Traditional, professional design
   - Timeless elegance
   - Business-oriented
   - Formal layout

3. **Minimal Template**
   - Ultra-clean design
   - Focus on content
   - Maximum readability
   - Accessibility-first

### Custom CSS Example
```css
/* Custom brand styles */
.brand-header {
  background: linear-gradient(135deg, var(--primary), var(--secondary));
  color: white;
  padding: 2rem;
  border-radius: 12px;
}

.brand-button {
  background: var(--primary);
  color: white;
  padding: 12px 24px;
  border-radius: 8px;
  border: none;
  cursor: pointer;
  transition: all 0.3s ease;
}

.brand-button:hover {
  background: var(--primary-dark);
  transform: translateY(-2px);
}
```

## 8. Configuration Management

### Environment Variables
```bash
# API Configuration
export WHITELABEL_API_URL=http://localhost:8080/api/v1/whitelabel
export WHITELABEL_API_TOKEN=your_token_here

# File Upload
export WHITELABEL_MAX_FILE_SIZE=10485760
export WHITELABEL_ALLOWED_TYPES=image/*,.pdf,.doc,.docx
```

### Configuration File
Create `whitelabel.config.json`:
```json
{
  "api": {
    "baseUrl": "http://localhost:8080/api/v1/whitelabel",
    "timeout": 30000
  },
  "upload": {
    "maxFileSize": 10485760,
    "allowedTypes": ["image/*", ".pdf", ".doc", ".docx"]
  },
  "deployment": {
    "defaultEnv": "development",
    "sslAutoRenew": true
  }
}
```

## 9. Troubleshooting

### Common Issues

**Dashboard Not Loading**
```bash
# Check API server
curl http://localhost:8080/api/v1/whitelabel/health

# Clear browser cache
# Close and reopen Mini App
```

**CLI Authentication Issues**
```bash
# Set API token
export WHITELABEL_API_TOKEN=your_token_here

# Test connection
node whitelabel_cli.mjs list
```

**File Upload Problems**
```bash
# Check file size
ls -lh yourfile.jpg

# Verify file type
file yourfile.jpg
```

### Debug Mode
```bash
# Enable debug logging
export DEBUG=true
node whitelabel_cli.mjs create
```

## 10. Next Steps

### Advanced Features
- **Multi-brand management**
- **Environment-specific deployments**
- **Custom template creation**
- **Integration with analytics**
- **SSL certificate management**

### Learning Resources
- [Full Documentation](./README_whitelabel.md)
- [API Reference](./docs/api.md)
- [Template Development Guide](./docs/templates.md)
- [CLI Usage Guide](./docs/cli.md)

### Community & Support
- **Discord**: [TURBOTBOT Community Server](https://discord.gg/turbobot)
- **GitHub**: [Issues and Discussions](https://github.com/turbobot/whitelabel)
- **Email**: support@turbobot.com

---

**Congratulations! You're now ready to create and manage beautiful white-label brands with TURBOTBOT! 🎉**