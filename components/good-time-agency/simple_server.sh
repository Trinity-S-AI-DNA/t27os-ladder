#!/bin/bash

# Simple debug server that bypasses Telegram token issues
echo "🔧 DEBUG MODE: Starting Woody Weed Bot debug server"
echo "🔧 DEBUG MODE: No Telegram API integration - bot will not receive updates"
echo "🔧 DEBUG MODE: Web interface available at http://localhost:8095"

# Create a simple HTTP server with Python
python3 -m http.server 8095 --bind 0.0.0.0 --directory /opt/woody-weed-bot