const { Server } = require('mcp');
const { EventEmitter } = require('events');

class T27LadderMCPServer extends EventEmitter {
  constructor(config) {
    super();
    this.config = config;
    this.providers = this.setupProviders();
    this.currentProvider = 0;
    this.healthStatus = new Map();
    this.rotationTimer = null;
    this.healthCheckTimer = null;
    
    this.start();
  }

  setupProviders() {
    return this.config.providers.map((provider, index) => ({
      ...provider,
      id: index,
      failures: 0,
      lastSuccess: Date.now(),
      lastFailure: 0,
      isActive: true
    }));
  }

  start() {
    console.log('🔧 T27 Ladder MCP Server starting...');
    this.startHealthChecks();
    this.startRotation();
    this.emit('ready');
  }

  async startHealthChecks() {
    this.healthCheckTimer = setInterval(async () => {
      for (const provider of this.providers) {
        await this.checkProviderHealth(provider);
      }
    }, this.config.monitoring.health_check_interval * 1000);
  }

  async checkProviderHealth(provider) {
    try {
      const startTime = Date.now();
      const response = await fetch(`${provider.endpoint}${provider.health_check}`, {
        headers: {
          'Authorization': provider.auth,
          'Content-Type': 'application/json'
        },
        timeout: 10000
      });
      
      const latency = Date.now() - startTime;
      
      if (response.ok) {
        this.handleProviderSuccess(provider, latency);
      } else {
        this.handleProviderFailure(provider, `HTTP ${response.status}`);
      }
    } catch (error) {
      this.handleProviderFailure(provider, error.message);
    }
  }

  handleProviderSuccess(provider, latency) {
    provider.failures = 0;
    provider.lastSuccess = Date.now();
    provider.latency = latency;
    
    if (!this.healthStatus.get(provider.id)?.healthy) {
      console.log(`✅ Provider ${provider.name} is healthy (latency: ${latency}ms)`);
      this.healthStatus.set(provider.id, { healthy: true, lastCheck: Date.now() });
    }
  }

  handleProviderFailure(provider, error) {
    provider.failures++;
    provider.lastFailure = Date.now();
    provider.error = error;
    
    console.log(`❌ Provider ${provider.name} failed (${provider.failures}/${provider.max_failures}): ${error}`);
    
    if (provider.failures >= provider.max_failures) {
      provider.isActive = false;
      console.log(`🚫 Provider ${provider.name} deactivated due to too many failures`);
      this.emit('provider-failed', provider);
    }
    
    this.healthStatus.set(provider.id, { 
      healthy: false, 
      lastCheck: Date.now(),
      error: error 
    });
  }

  startRotation() {
    if (this.config.rotation.enabled) {
      this.rotationTimer = setInterval(() => {
        this.rotateProvider();
      }, this.config.rotation.interval_seconds * 1000);
    }
  }

  async rotateProvider() {
    const activeProviders = this.providers.filter(p => p.isActive);
    
    if (activeProviders.length === 0) {
      console.error('❌ No active providers available!');
      return;
    }

    // Find next healthy provider in rotation
    let nextProvider = this.findNextHealthyProvider();
    
    if (nextProvider) {
      console.log(`🔄 Rotating to provider: ${nextProvider.name}`);
      this.currentProvider = nextProvider.id;
      this.emit('rotation', nextProvider);
    }
  }

  findNextHealthyProvider() {
    const activeProviders = this.providers.filter(p => p.isActive);
    
    // Sort by priority and round-robin
    activeProviders.sort((a, b) => {
      if (a.priority !== b.priority) {
        return a.priority - b.priority;
      }
      // Round-robin based on last success time
      return a.lastSuccess - b.lastSuccess;
    });

    // Filter healthy providers
    const healthyProviders = activeProviders.filter(p => 
      this.healthStatus.get(p.id)?.healthy
    );

    if (healthyProviders.length > 0) {
      return healthyProviders[0];
    }
    
    // If no healthy providers, return the least failed one
    return activeProviders.reduce((best, current) => 
      current.failures < best.failures ? current : best
    );
  }

  async getProvider() {
    const activeProviders = this.providers.filter(p => p.isActive);
    
    if (activeProviders.length === 0) {
      throw new Error('No providers available');
    }

    // Current provider or fallback to first active
    const current = this.providers[this.currentProvider];
    const provider = current.isActive ? current : activeProviders[0];
    
    return provider;
  }

  async chatCompletion(messages, model, options = {}) {
    const provider = await this.getProvider();
    
    console.log(`🎯 Using provider: ${provider.name} for model: ${model}`);
    
    const payload = {
      model: model,
      messages: messages,
      ...options
    };

    try {
      const response = await fetch(`${provider.endpoint}/v1/chat/completions`, {
        method: 'POST',
        headers: {
          'Authorization': provider.auth,
          'Content-Type': 'application/json'
        },
        body: JSON.stringify(payload),
        timeout: 30000
      });

      if (!response.ok) {
        throw new Error(`Provider ${provider.name} returned ${response.status}`);
      }

      const result = await response.json();
      this.handleProviderSuccess(provider);
      
      return result;
    } catch (error) {
      this.handleProviderFailure(provider, error.message);
      
      // Try next provider
      const nextProvider = this.findNextHealthyProvider();
      if (nextProvider && nextProvider.id !== provider.id) {
        console.log(`🔄 Retrying with next provider: ${nextProvider.name}`);
        return this.chatCompletion(messages, model, options);
      }
      
      throw error;
    }
  }

  async getModels() {
    const provider = await this.getProvider();
    
    try {
      const response = await fetch(`${provider.endpoint}/v1/models`, {
        headers: {
          'Authorization': provider.auth,
          'Content-Type': 'application/json'
        },
        timeout: 10000
      });

      if (!response.ok) {
        throw new Error(`Failed to get models: ${response.status}`);
      }

      return await response.json();
    } catch (error) {
      this.handleProviderFailure(provider, error.message);
      throw error;
    }
  }

  stop() {
    if (this.healthCheckTimer) {
      clearInterval(this.healthCheckTimer);
    }
    if (this.rotationTimer) {
      clearInterval(this.rotationTimer);
    }
    console.log('🛑 T27 Ladder MCP Server stopped');
  }
}

// Start the server
if (require.main === module) {
  const config = require('./config.json');
  const server = new T27LadderMCPServer(config);
  
  process.on('SIGINT', () => {
    server.stop();
    process.exit(0);
  });
  
  process.on('SIGTERM', () => {
    server.stop();
    process.exit(0);
  });
}

module.exports = { T27LadderMCPServer };
