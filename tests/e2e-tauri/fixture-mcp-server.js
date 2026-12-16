// A local stdio fixture from the previous GUI verification workflow.
const { createInterface } = require('node:readline');

const input = createInterface({ input: process.stdin });
input.on('line', (line) => {
  const { id, method, params } = JSON.parse(line);
  if (id === undefined) return;

  let result;
  switch (method) {
    case 'initialize':
      result = {
        protocolVersion: '2024-11-05',
        capabilities: { tools: {} },
        serverInfo: { name: 'fixture-mcp-server', version: '0.1' },
      };
      break;
    case 'tools/list':
      result = { tools: [{
        name: 'echo',
        description: 'Returns the supplied text',
        inputSchema: { type: 'object', properties: { text: { type: 'string' } }, required: ['text'] },
      }] };
      break;
    case 'tools/call':
      if (params.name === 'echo') {
        result = { content: [{ type: 'text', text: `echo: ${params.arguments.text}` }], isError: false };
      }
      break;
  }

  const response = result === undefined
    ? { error: { code: -32601, message: `Unsupported fixture request: ${method}` } }
    : { result };
  process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id, ...response }) + '\n');
});
