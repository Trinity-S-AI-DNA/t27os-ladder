const { T27LadderMCPServer } = require('./ladder-server');

async function testLadder() {
  console.log('🧪 Testing T27 Ladder MCP System...');
  
  const config = require('./config.json');
  const server = new T27LadderMCPServer(config);
  
  // Wait for server to be ready
  await new Promise(resolve => server.on('ready', resolve));
  
  console.log('✅ Server ready, testing providers...');
  
  // Test getting models
  try {
    const models = await server.getModels();
    console.log(`📋 Available models: ${models.data.length}`);
    
    // Test chat completion
    const testMessage = [
      { role: 'user', content: 'Hello! This is a test message from T27 Ladder.' }
    ];
    
    const result = await server.chatCompletion(testMessage, 'claude-3-5-haiku-20241022', {
      max_tokens: 50
    });
    
    console.log('✅ Chat completion successful!');
    console.log(`🤖 Response: ${result.choices[0].message.content}`);
    
  } catch (error) {
    console.error('❌ Test failed:', error.message);
  }
  
  server.stop();
}

testLadder().catch(console.error);
