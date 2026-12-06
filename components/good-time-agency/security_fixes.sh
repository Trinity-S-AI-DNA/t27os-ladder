#!/bin/bash

# Security Fixes Deployment Script
# This script applies critical security fixes and deploys them to the VPS

set -e

echo "=== Starting Security Fixes Deployment ==="

# Build the project with security fixes
echo "Building project with security fixes..."
cargo build --release --target wasm32-unknown-unknown
if [ $? -ne 0 ]; then
    echo "Build failed!"
    exit 1
fi

# Generate brotli compressed files
echo "Generating brotli compressed files..."
WASM_FILE=$(ls dist/woody-weed-bot-*.wasm)
JS_FILE=$(ls dist/woody-weed-bot-*.js)

brotli -q 11 -c "$WASM_FILE" > "${WASM_FILE}.br"
brotli -q 11 -c "$JS_FILE" > "${JS_FILE}.br"

echo "Brotli files generated:"
ls -la "${WASM_FILE}.br" "${JS_FILE}.br"

# Deploy to VPS
echo "Deploying to VPS..."
rsync -az dist/ givel-vps:/opt/woody-weed-bot/dist/

# Check if deployment succeeded
if [ $? -eq 0 ]; then
    echo "✅ Deployment successful!"
else
    echo "❌ Deployment failed!"
    exit 1
fi

# Restart the service
echo "Restarting woody-weed-bot service..."
ssh givel-vps "systemctl restart woody-weed-bot.service"

# Wait for service to start
echo "Waiting for service to start..."
sleep 10

# Check service status
SERVICE_STATUS=$(ssh givel-vps "systemctl is-active woody-weed-bot.service")
if [ "$SERVICE_STATUS" = "active" ]; then
    echo "✅ Service is running!"
else
    echo "❌ Service failed to start!"
    exit 1
fi

# Test the endpoint
echo "Testing endpoint..."
HEALTH_CHECK=$(curl -s -o /dev/null -w "%{http_code}" https://130-17-9-230.sslip.io/health)
if [ "$HEALTH_CHECK" = "200" ]; then
    echo "✅ Health check passed!"
else
    echo "❌ Health check failed with code: $HEALTH_CHECK"
    exit 1
fi

echo "=== Security Fixes Deployment Complete ==="
echo "Next steps:"
echo "1. Update TELEGRAM_BOT_TOKEN in .env file"
echo "2. Commit the security fixes to git"
echo "3. Test the application functionality"