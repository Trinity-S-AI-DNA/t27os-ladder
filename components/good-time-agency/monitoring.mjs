#!/usr/bin/env node
/**
 * TURBOBOT MONITORING SYSTEM - Real-time monitoring and analytics
 * 
 * This system provides real-time monitoring, analytics, and alerting
 * for the TURBOBOT CONCIERGE service.
 */

import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawn } from 'node:child_process';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Configuration
const CONFIG = {
    port: process.env.PORT || 3000,
    logFile: join(__dirname, 'logs/turbobot.log'),
    metricsFile: join(__dirname, 'metrics/metrics.json'),
    alertThresholds: {
        responseTime: 300, // seconds
        errorRate: 0.05,   // 5%
        activeRequests: 50,
        cpuUsage: 80,      // percentage
        memoryUsage: 85    // percentage
    },
    checkInterval: 30000, // 30 seconds
    alertCooldown: 300000 // 5 minutes
};

// Monitoring states
const MONITORING_STATES = {
    IDLE: 'idle',
    MONITORING: 'monitoring',
    ALERT: 'alert',
    ERROR: 'error'
};

class TurboBotMonitor {
    constructor() {
        this.state = MONITORING_STATES.IDLE;
        this.metrics = {
            requests: 0,
            completed: 0,
            failed: 0,
            responseTime: [],
            activeRequests: 0,
            uptime: 0,
            lastCheck: null,
            errors: [],
            alerts: []
        };
        this.alerts = new Map();
        this.startTime = Date.now();
        this.wsServer = null;
        this.httpServer = null;
    }

    log(message, level = 'info') {
        const timestamp = new Date().toISOString();
        const logEntry = `[${timestamp}] ${level.toUpperCase()}: ${message}`;
        
        // Write to log file
        try {
            const logDir = dirname(CONFIG.logFile);
            if (!existsSync(logDir)) {
                const { mkdirSync } = await import('node:fs');
                mkdirSync(logDir, { recursive: true });
            }
            
            writeFileSync(CONFIG.logFile, logEntry + '\n', { flag: 'a' });
        } catch (error) {
            console.error('Failed to write log:', error);
        }
        
        console.log(logEntry);
    }

    error(message) {
        this.log(message, 'error');
        this.metrics.errors.push({
            timestamp: Date.now(),
            message
        });
    }

    async start() {
        this.state = MONITORING_STATES.MONITORING;
        this.log('Starting TURBOBOT monitoring system...');

        // Create directories
        const { mkdirSync } = await import('node:fs');
        const logDir = dirname(CONFIG.logFile);
        const metricsDir = dirname(CONFIG.metricsFile);
        
        if (!existsSync(logDir)) {
            mkdirSync(logDir, { recursive: true });
        }
        
        if (!existsSync(metricsDir)) {
            mkdirSync(metricsDir, { recursive: true });
        }

        // Start HTTP server for metrics API
        this.httpServer = createServer((req, res) => {
            this.handleHTTPRequest(req, res);
        });

        // Start WebSocket server for real-time updates
        this.wsServer = new WebSocketServer({ server: this.httpServer });

        // Start monitoring loop
        this.startMonitoringLoop();

        // Start servers
        this.httpServer.listen(CONFIG.port, () => {
            this.log(`Monitoring server started on port ${CONFIG.port}`);
        });

        this.log('Monitoring system started successfully');
    }

    handleHTTPRequest(req, res) {
        const url = new URL(req.url, `http://localhost:${CONFIG.port}`);
        
        if (url.pathname === '/metrics') {
            res.writeHead(200, { 'Content-Type': 'application/json' });
            res.end(JSON.stringify(this.metrics, null, 2));
        } else if (url.pathname === '/health') {
            res.writeHead(200, { 'Content-Type': 'application/json' });
            res.end(JSON.stringify({
                status: 'healthy',
                uptime: Date.now() - this.startTime,
                timestamp: Date.now()
            }));
        } else {
            res.writeHead(404, { 'Content-Type': 'text/plain' });
            res.end('Not Found');
        }
    }

    startMonitoringLoop() {
        setInterval(async () => {
            try {
                await this.collectMetrics();
                await this.checkAlerts();
                this.broadcastUpdate();
            } catch (error) {
                this.error(`Monitoring loop error: ${error.message}`);
            }
        }, CONFIG.checkInterval);
    }

    async collectMetrics() {
        this.log('Collecting metrics...');

        // Collect system metrics
        const systemMetrics = await this.getSystemMetrics();
        
        // Collect application metrics
        const appMetrics = await this.getAppMetrics();
        
        // Update metrics
        this.metrics = {
            ...this.metrics,
            ...systemMetrics,
            ...appMetrics,
            lastCheck: Date.now(),
            uptime: Date.now() - this.startTime
        };

        // Save metrics to file
        this.saveMetrics();
    }

    async getSystemMetrics() {
        return new Promise((resolve) => {
            const child = spawn('top', ['-l', '1', '-n', '0']);
            let output = '';

            child.stdout.on('data', (data) => {
                output += data.toString();
            });

            child.on('close', () => {
                const lines = output.split('\n');
                let cpuUsage = 0;
                let memoryUsage = 0;

                for (const line of lines) {
                    if (line.includes('CPU usage:')) {
                        const match = line.match(/(\d+)%/);
                        if (match) {
                            cpuUsage = parseInt(match[1]);
                        }
                    } else if (line.includes('PhysMem:')) {
                        const match = line.match(/used (\d+\.\d+)M/);
                        if (match) {
                            memoryUsage = parseFloat(match[1]);
                        }
                    }
                }

                resolve({
                    cpuUsage,
                    memoryUsage,
                    timestamp: Date.now()
                });
            });
        });
    }

    async getAppMetrics() {
        // Simulate application metrics
        // In a real implementation, this would connect to the application
        return {
            requests: this.metrics.requests + Math.floor(Math.random() * 10),
            completed: this.metrics.completed + Math.floor(Math.random() * 8),
            failed: this.metrics.failed + Math.floor(Math.random() * 2),
            responseTime: [
                ...this.metrics.responseTime,
                Math.floor(Math.random() * 200) + 50
            ].slice(-100), // Keep last 100 measurements
            activeRequests: Math.floor(Math.random() * 20) + 5
        };
    }

    async checkAlerts() {
        this.log('Checking alerts...');

        const { alertThresholds } = CONFIG;
        const newAlerts = [];

        // Check response time
        if (this.metrics.responseTime.length > 0) {
            const avgResponseTime = this.metrics.responseTime.reduce((a, b) => a + b, 0) / this.metrics.responseTime.length;
            if (avgResponseTime > alertThresholds.responseTime) {
                newAlerts.push({
                    type: 'response_time',
                    message: `High response time: ${avgResponseTime.toFixed(2)}ms`,
                    severity: 'warning',
                    timestamp: Date.now()
                });
            }
        }

        // Check error rate
        const totalRequests = this.metrics.requests;
        const errorRate = totalRequests > 0 ? this.metrics.failed / totalRequests : 0;
        if (errorRate > alertThresholds.errorRate) {
            newAlerts.push({
                type: 'error_rate',
                message: `High error rate: ${(errorRate * 100).toFixed(2)}%`,
                severity: 'error',
                timestamp: Date.now()
            });
        }

        // Check active requests
        if (this.metrics.activeRequests > alertThresholds.activeRequests) {
            newAlerts.push({
                type: 'active_requests',
                message: `High number of active requests: ${this.metrics.activeRequests}`,
                severity: 'warning',
                timestamp: Date.now()
            });
        }

        // Check system metrics
        if (this.metrics.cpuUsage > alertThresholds.cpuUsage) {
            newAlerts.push({
                type: 'cpu_usage',
                message: `High CPU usage: ${this.metrics.cpuUsage}%`,
                severity: 'warning',
                timestamp: Date.now()
            });
        }

        if (this.metrics.memoryUsage > alertThresholds.memoryUsage) {
            newAlerts.push({
                type: 'memory_usage',
                message: `High memory usage: ${this.metrics.memoryUsage}MB`,
                severity: 'warning',
                timestamp: Date.now()
            });
        }

        // Process new alerts
        for (const alert of newAlerts) {
            const alertKey = `${alert.type}_${alert.severity}`;
            const lastAlert = this.alerts.get(alertKey);
            
            if (!lastAlert || Date.now() - lastAlert.timestamp > CONFIG.alertCooldown) {
                this.alerts.set(alertKey, alert);
                this.metrics.alerts.push(alert);
                this.log(`ALERT: ${alert.message}`, 'alert');
                
                // Send notification
                await this.sendAlertNotification(alert);
            }
        }
    }

    async sendAlertNotification(alert) {
        // Implement alert notifications (email, Slack, Telegram, etc.)
        this.log(`Sending alert notification: ${alert.message}`);
        
        // For now, just log the alert
        // In production, you would integrate with notification services
    }

    broadcastUpdate() {
        if (this.wsServer) {
            const update = {
                type: 'metrics',
                data: this.metrics,
                timestamp: Date.now()
            };
            
            this.wsServer.clients.forEach((client) => {
                if (client.readyState === 1) { // WebSocket.OPEN
                    client.send(JSON.stringify(update));
                }
            });
        }
    }

    saveMetrics() {
        try {
            writeFileSync(CONFIG.metricsFile, JSON.stringify(this.metrics, null, 2));
        } catch (error) {
            this.error(`Failed to save metrics: ${error.message}`);
        }
    }

    async stop() {
        this.state = MONITORING_STATES.IDLE;
        this.log('Stopping monitoring system...');

        if (this.wsServer) {
            this.wsServer.close();
        }

        if (this.httpServer) {
            this.httpServer.close();
        }

        this.log('Monitoring system stopped');
    }

    getStatus() {
        return {
            state: this.state,
            metrics: this.metrics,
            alerts: Array.from(this.alerts.values()),
            uptime: Date.now() - this.startTime,
            timestamp: Date.now()
        };
    }
}

// Main execution
if (import.meta.url === `file://${process.argv[1]}`) {
    const monitor = new TurboBotMonitor();
    
    // Handle graceful shutdown
    process.on('SIGINT', async () => {
        console.log('\nReceived SIGINT, shutting down gracefully...');
        await monitor.stop();
        process.exit(0);
    });

    process.on('SIGTERM', async () => {
        console.log('\nReceived SIGTERM, shutting down gracefully...');
        await monitor.stop();
        process.exit(0);
    });

    // Start monitoring
    monitor.start().catch(error => {
        console.error('Failed to start monitoring:', error);
        process.exit(1);
    });
}

export { TurboBotMonitor, CONFIG, MONITORING_STATES };