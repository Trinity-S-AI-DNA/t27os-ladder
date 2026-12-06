# TURBOTBOT White Label Templates

## Overview

This directory contains pre-configured white-label templates for TURBOTBOT concierge services. Each template is designed for specific market segments and includes complete brand configurations, service categories, pricing tiers, and UI components.

## Available Templates

### 1. Business Concierge (`business/`)
- **Theme**: Professional corporate
- **Primary Color**: Blue (#2563eb)
- **Secondary Color**: Gray (#64748b)
- **Accent Color**: Green (#10b981)
- **Font**: Inter, sans-serif
- **Services**: Office services, Administrative support, Executive tasks, Client relations
- **Pricing Tiers**: Basic, Premium, Executive
- **Ideal For**: Corporate clients, business professionals, office management

### 2. Luxury Concierge (`luxury/`)
- **Theme**: Premium high-end
- **Primary Color**: Gold (#d4af37)
- **Secondary Color**: Dark blue (#2c3e50)
- **Accent Color**: Red (#e74c3c)
- **Font**: Playfair Display, serif
- **Services**: Lifestyle management, Exclusive experiences, Personal shopping, Global travel
- **Pricing Tiers**: Elite, Royal, Imperial
- **Ideal For**: High-net-worth individuals, luxury market, exclusive services

### 3. Tech Concierge (`tech/`)
- **Theme**: Modern technology
- **Primary Color**: Cyan (#00d4ff)
- **Secondary Color**: Purple (#6b46c1)
- **Accent Color**: Green (#10b981)
- **Font**: SF Pro Display, sans-serif
- **Services**: Digital services, Mobile solutions, Web development, AI integration
- **Pricing Tiers**: Startup, Growth, Enterprise
- **Ideal For**: Tech companies, startups, digital services

### 4. Health Concierge (`health/`)
- **Theme**: Wellness healthcare
- **Primary Color**: Green (#10b981)
- **Secondary Color**: Dark green (#059669)
- **Accent Color**: Amber (#f59e0b)
- **Font**: Lato, sans-serif
- **Services**: Wellness programs, Fitness training, Nutrition services, Mental health
- **Pricing Tiers**: Basic, Premium, Elite
- **Ideal For**: Healthcare providers, wellness centers, fitness industry

### 5. Education Concierge (`education/`)
- **Theme**: Learning academy
- **Primary Color**: Indigo (#6366f1)
- **Secondary Color**: Deep indigo (#4f46e5)
- **Accent Color**: Amber (#f59e0b)
- **Font**: Merriweather, serif
- **Services**: Academic support, Test preparation, Online learning, Tutoring
- **Pricing Tiers**: Student, Scholar, Master
- **Ideal For**: Educational institutions, tutoring services, test prep centers

## Template Structure

Each template directory contains:

### `config.json`
Complete brand configuration including:
- Brand identity (name, tagline, description)
- Color scheme and typography
- Service categories and subcategories
- Pricing tiers and features
- UI components and keyboard layouts

### `preview.png`
Visual preview of the template design (if available)

### Generated Assets
When a brand is created from a template, the following assets are automatically generated:
- **Logos**: SVG logo based on brand name and colors
- **CSS**: Complete color scheme and styling
- **Keyboard layouts**: Telegram keyboard configurations
- **T27 specifications**: Compiled specifications for the brand

## Usage

### Via Web Dashboard
1. Open `whitelabel_dashboard.html` in a browser
2. Select "Create New Brand"
3. Choose a template from the available options
4. Customize brand details, colors, and services
5. Deploy to your preferred platform

### Via CLI
```bash
# Interactive mode
node whitelabel_manager_cli.mjs

# Create brand from template
node whitelabel_manager_cli.mjs create --template business --name "My Business"

# List existing brands
node whitelabel_manager_cli.mjs list
```

### Via API
```javascript
import { WhiteLabelManager } from './whitelabel_manager.js';

const manager = new WhiteLabelManager();
await manager.loadTemplates();
await manager.createBrand(templateId, brandData);
```

## Customization

### Brand Identity
- Modify `name`, `tagline`, and `description` in config.json
- Update colors in the color scheme section
- Change font family for typography preferences

### Services
- Add, remove, or modify service categories
- Customize subcategories with specific pricing and requirements
- Adjust availability and skill requirements

### Pricing
- Define multiple pricing tiers
- Set multipliers for different service levels
- Configure support levels and response times

### UI Components
- Customize welcome and help messages
- Modify keyboard layouts for Telegram
- Adjust button text and callback data

## Deployment

Each template includes a deployment package with:
- Railway configuration for easy deployment
- Docker setup for containerization
- Environment-specific configurations
- Scaling and monitoring settings

### Railway Deployment
```bash
# Navigate to brand directory
cd /path/to/brand/deployment

# Deploy to Railway
railway deploy
```

### Local Development
```bash
# Install dependencies
npm install

# Start development server
npm run dev
```

## Brand Management

### Update Existing Brands
```javascript
// Load existing brand
const brand = await manager.loadBrand(brandId);

// Apply updates
const updates = {
    name: 'New Brand Name',
    tagline: 'New Tagline'
};
await manager.updateBrand(brandId, updates);
```

### Deploy Brands
```javascript
// Deploy to specific platform
const result = await manager.deployBrand(brandId, 'railway');
if (result.success) {
    console.log('Brand deployed successfully');
}
```

### Monitor Performance
```javascript
// Get brand analytics
const analytics = await manager.getBrandAnalytics(brandId);
console.log('Active requests:', analytics.activeRequests);
console.log('Satisfaction score:', analytics.satisfactionScore);
```

## Best Practices

1. **Consistency**: Maintain consistent branding across all touchpoints
2. **Scalability**: Design services that can scale with demand
3. **Quality**: Set appropriate rating requirements for service providers
4. **Flexibility**: Configure services to accommodate different client needs
5. **Performance**: Monitor response times and optimize service delivery

## Troubleshooting

### Common Issues

**Template not found**
- Check that the template directory exists
- Verify template ID matches directory name
- Ensure config.json is properly formatted

**Deployment failures**
- Verify Railway CLI is installed and authenticated
- Check that all required dependencies are installed
- Review deployment script for syntax errors

**Asset generation errors**
- Ensure T27 compiler is available
- Check file permissions for asset directories
- Verify color format (hex values)

### Support

For issues with specific templates:
1. Check the template's config.json for syntax errors
2. Verify all required fields are present
3. Review generated assets for completeness
4. Test deployment with a simple test brand

## Contributing

To add new templates:
1. Create a new directory in `/whitelabel_templates/`
2. Add a comprehensive config.json with all required fields
3. Include a preview.png if available
4. Test the template with the CLI and web dashboard
5. Update this README with the new template

## License

All templates are licensed under the Apache 2.0 License. See the main project license for details.