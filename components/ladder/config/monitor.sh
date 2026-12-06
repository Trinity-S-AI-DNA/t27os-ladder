#!/bin/bash

# T27 Ladder Health Monitor
# Run this as a cron job to monitor provider health

LOG_FILE="$HOME/.config/t27-ladder/health.log"
DATE=$(date '+%Y-%m-%d %H:%M:%S')

echo "[$DATE] Starting health check..." >> $LOG_FILE

# Check if service is running
if ! pgrep -f "t27-ladder" > /dev/null; then
    echo "[$DATE] ❌ T27 Ladder service not running, attempting to restart..." >> $LOG_FILE
    launchctl load ~/Library/LaunchAgents/t27-ladder.plist
fi

# Test primary provider connectivity
curl -s -f http://127.0.0.1:8082/v1/models > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo "[$DATE] ✅ Primary provider (localhost:8082) is healthy" >> $LOG_FILE
else
    echo "[$DATE] ❌ Primary provider (localhost:8082) is down" >> $LOG_FILE
fi

# Test backup provider
curl -s -f http://127.0.0.1:49374/api/v1/health > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo "[$DATE] ✅ Backup provider (localhost:49374) is healthy" >> $LOG_FILE
else
    echo "[$DATE] ⚠️  Backup provider (localhost:49374) is down" >> $LOG_FILE
fi

# Check ladder service logs
if [ -f "$HOME/.config/t27-ladder/ladder.log" ]; then
    echo "[$DATE] 📊 Recent ladder service activity:" >> $LOG_FILE
    tail -5 "$HOME/.config/t27-ladder/ladder.log" >> $LOG_FILE
fi

echo "[$DATE] Health check completed" >> $LOG_FILE
echo "---" >> $LOG_FILE
