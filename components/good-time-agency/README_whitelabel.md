# TURBOTBOT White-Label Manager

A comprehensive white-label management system for TURBOTBOT that provides web dashboard, JavaScript API, and CLI tools for managing branded instances.

## 🎯 Overview

The White-Label Manager consists of three main components:

1. **Web Dashboard** (`whitelabel_dashboard.html`) - Full-featured web interface
2. **JavaScript Manager** (`whitelabel_manager.js`) - API and management functions
3. **CLI Tool** (`whitelabel_cli.mjs`) - Command-line interface

## 🚀 Quick Start

### 1. Web Dashboard

```bash
# Open the dashboard in your browser
open whitelabel_dashboard.html
```

### 2. CLI Tool

```bash
# Interactive mode
node whitelabel_cli.mjs

# Direct commands
node whitelabel_cli.mjs create
node whitelabel_cli.mjs list
node whitelabel_cli.mjs deploy 123
```

### 3. JavaScript API

```javascript
import { WhiteLabelManager } from './whitelabel_manager.js';

const manager = new WhiteLabelManager();
await manager.loadBrands();
await manager.createBrand(brandData);
```

## 📋 Features

### Web Dashboard Features

- **Brand Management**: Create, edit, delete, and preview brands
- **Template Selection**: Browse and apply pre-designed templates
- **Asset Management**: Upload and manage images, documents, and media
- **Live Preview**: Real-time preview of brand configurations
- **Deployment Options**: Deploy to development, staging, or production
- **Analytics Dashboard**: Track usage and performance metrics
- **Responsive Design**: Works on desktop and mobile devices

### CLI Features

- **Interactive Mode**: Guided brand creation and management
- **Batch Operations**: Create and manage multiple brands
- **Deployment Automation**: One-click deployment to environments
- **Configuration Management**: Backup and restore configurations
- **Asset Management**: Upload and organize assets
- **Template Management**: Browse and apply templates

### JavaScript API Features

- **Brand CRUD Operations**: Full brand lifecycle management
- **Template Integration**: Seamless template application
- **Asset Upload**: File upload with progress tracking
- **Real-time Updates**: WebSocket integration for live updates
- **Error Handling**: Comprehensive error handling and user feedback

## 🏗️ Architecture

### File Structure

```
woody-weed-bot/
├── whitelabel_dashboard.html      # Web dashboard interface
├── whitelabel_manager.js          # JavaScript API and functions
├── whitelabel_cli.mjs            # Command-line interface
├── README_whitelabel.md          # This documentation
└── assets/                       # Brand assets and templates
    ├── templates/
    │   ├── modern/
    │   ├── classic/
    │   └── minimal/
    └── uploads/
```

### API Endpoints

All API calls use the base URL: `/api/v1/whitelabel`

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/brands` | GET | List all brands |
| `/brands` | POST | Create new brand |
| `/brands/{id}` | GET | Get brand details |
| `/brands/{id}` | PUT | Update brand |
| `/brands/{id}` | DELETE | Delete brand |
| `/brands/{id}/preview` | GET | Generate brand preview |
| `/templates` | GET | List templates |
| `/assets` | GET | List assets |
| `/assets/upload` | POST | Upload assets |
| `/deployments` | GET | List deployments |
| `/deployments` | POST | Create deployment |
| `/deployments/{id}/execute` | POST | Execute deployment |

## 🎨 Brand Configuration

### Basic Brand Structure

```json
{
  "name": "My Brand",
  "description": "A beautiful branded instance",
  "primary_color": "#6366f1",
  "secondary_color": "#8b5cf6",
  "template_id": "template-123",
  "custom_css": "/* Custom CSS styles */",
  "config": {
    "analytics": true,
    "caching": true,
    "compression": true,
    "social_links": {
      "facebook": "https://facebook.com/mybrand",
      "twitter": "https://twitter.com/mybrand"
    }
  }
}
```

### Template Categories

- **Modern**: Clean, contemporary designs
- **Classic**: Traditional, professional styles
- **Minimal**: Simple, focused interfaces
- **Custom**: Fully custom designs

## 🚀 Deployment

### Environment Types

1. **Development**: Local testing and development
2. **Staging**: Pre-production testing
3. **Production**: Live customer-facing deployment

### Deployment Configuration

```json
{
  "environment": "production",
  "domain": "mybrand.example.com",
  "ssl_cert": "letsencrypt",
  "analytics": true,
  "caching": true,
  "compression": true
}
```

## 🔧 Configuration

### Environment Variables

```bash
# API Configuration
WHITELABEL_API_URL=http://localhost:8080/api/v1/whitelabel
WHITELABEL_API_TIMEOUT=30000

# File Upload
WHITELABEL_MAX_FILE_SIZE=10485760
WHITELABEL_ALLOWED_TYPES=image/*,.pdf,.doc,.docx

# Deployment
WHITELABEL_DEFAULT_ENV=development
WHITELABEL_SSL_AUTO_RENEW=true
```

### Configuration File

Create a `whitelabel.config.json` file:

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

## 📊 Monitoring and Analytics

### Dashboard Metrics

- **Total Brands**: Number of active brands
- **Active Templates**: Number of available templates
- **Deployments**: Total deployment count
- **Recent Activity**: Timeline of recent actions

### Analytics Events

```javascript
// Track brand creation
analytics.track('brand_created', {
  brand_id: brand.id,
  template_id: brand.template_id
});

// Track deployment
analytics.track('deployment_started', {
  brand_id: brand.id,
  environment: deployment.environment
});
```

## 🔒 Security

### Authentication

The system supports multiple authentication methods:

1. **Telegram WebApp initData**: For Mini App integration
2. **Admin Token**: For programmatic access
3. **API Key**: For server-to-server communication

### Security Features

- Input validation and sanitization
- File type restrictions
- Size limits for uploads
- SSL/TLS encryption
- Rate limiting
- CORS protection

## 🛠️ Development

### Setup Development Environment

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Run tests
npm test

# Build for production
npm run build
```

### Customization

#### Adding New Templates

1. Create template files in `assets/templates/`
2. Add template metadata to the database
3. Update template preview images
4. Test with sample brands

#### Extending the API

1. Add new endpoints to `src/api/routes.js`
2. Update TypeScript types in `src/types/`
3. Add tests in `tests/api/`
4. Update documentation

#### Styling Customization

- Modify CSS variables in `whitelabel_dashboard.html`
- Update color schemes in the JavaScript API
- Customize CLI colors and formatting

## 🚨 Troubleshooting

### Common Issues

**Dashboard Not Loading**
```bash
# Check API server status
curl http://localhost:8080/api/v1/whitelabel/health

# Clear browser cache
# Close and reopen the Mini App
```

**CLI Authentication Issues**
```bash
# Check API token
export WHITELABEL_API_TOKEN=your_token_here

# Test API connection
node whitelabel_cli.mjs list
```

**File Upload Problems**
```bash
# Check file size limits
ls -lh yourfile.jpg

# Verify file types
file yourfile.jpg
```

### Debug Mode

Enable debug logging:

```javascript
// JavaScript API
const manager = new WhiteLabelManager();
manager.debug = true;

// CLI
export DEBUG=true node whitelabel_cli.mjs create
```

## 📞 Support

### Documentation

- [API Documentation](./docs/api.md)
- [CLI Usage Guide](./docs/cli.md)
- [Web Dashboard Guide](./docs/dashboard.md)
- [Template Development](./docs/templates.md)

### Community

- **Discord**: [TURBOTBOT Community Server](https://discord.gg/turbobot)
- **GitHub**: [Issues and Discussions](https://github.com/turbobot/whitelabel)
- **Email**: support@turbobot.com

### Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🔄 Changelog

### v1.0.0 (2024-01-01)
- Initial release
- Web dashboard interface
- CLI tool
- JavaScript API
- Basic brand management
- Template system
- Deployment functionality

### v1.1.0 (2024-02-01)
- Enhanced analytics
- Improved error handling
- Additional template categories
- Performance optimizations

### v1.2.0 (2024-03-01)
- Multi-environment deployment
- Asset management system
- Configuration backup/restore
- Enhanced security features

---

**Made with ❤️ by TURBOTBOT Team**