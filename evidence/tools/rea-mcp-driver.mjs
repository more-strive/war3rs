// REA MCP stdio 常驻驱动（spool 模式）：服务器进程跨轮次存活，热会话零重复导入
// 用法: node rea-mcp-driver.mjs <spoolDir>
// spoolDir 内投 *.json 任务: {"calls":[{"tool":"...","args":{...}}...]} → 产出 out-<名>.json，任务移入 done\
// 投 {"stop":true} 任务 → 服务器退出
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const spool = process.argv[2];
const doneDir = path.join(spool, 'done');
fs.mkdirSync(doneDir, { recursive: true });

const NODE = 'D:\\dev\\nodejs\\node.exe';
const REA = 'D:\\dev\\nodejs\\node_global\\node_modules\\rea-agents\\scripts\\rea.mjs';
const child = spawn(NODE, [REA, 'mcp'], {
  env: {
    ...process.env,
    GHIDRA_INSTALL_DIR: 'D:\\tools\\ghidra_12.1.4_PUBLIC',
    JAVA_HOME: 'D:\\tools\\jdk-21.0.13+9',
    REA_GHIDRA_STARTUP_TIMEOUT_MS: '1800000',
  },
  stdio: ['pipe', 'pipe', 'pipe'],
});

let buf = '';
let nextId = 1;
const pending = new Map();

function send(obj) { child.stdin.write(JSON.stringify(obj) + '\n'); }
function request(method, params) {
  return new Promise((res) => {
    const id = nextId++;
    pending.set(id, res);
    send({ jsonrpc: '2.0', id, method, params });
  });
}

child.stdout.on('data', (d) => {
  buf += d.toString();
  let i;
  while ((i = buf.indexOf('\n')) >= 0) {
    const line = buf.slice(0, i);
    buf = buf.slice(i + 1);
    if (!line.trim()) continue;
    try {
      const msg = JSON.parse(line);
      if (msg.id !== undefined && pending.has(msg.id)) {
        pending.get(msg.id)(msg);
        pending.delete(msg.id);
      }
    } catch { /* 非 JSON 行忽略 */ }
  }
});
child.stderr.on('data', (d) => process.stderr.write('[srv] ' + d));
child.on('exit', (c) => { process.exitCode = 99; throw new Error('server exited: ' + c); });

const init = await request('initialize', {
  protocolVersion: '2024-11-05', capabilities: {},
  clientInfo: { name: 'rea-stdio-driver', version: '0.2.0' },
});
send({ jsonrpc: '2.0', method: 'notifications/initialized' });
console.log('DRIVER_READY server=' + JSON.stringify(init.result?.serverInfo ?? init.error));

// spool 循环：处理新任务文件
for (;;) {
  const jobs = fs.readdirSync(spool).filter((f) => f.endsWith('.json') && !f.startsWith('out-')).sort();
  for (const f of jobs) {
    const full = path.join(spool, f);
    let job;
    try { job = JSON.parse(fs.readFileSync(full, 'utf8')); } catch (e) {
      fs.renameSync(full, path.join(doneDir, f));
      fs.writeFileSync(path.join(spool, 'out-' + f), JSON.stringify({ error: 'bad job: ' + e.message }));
      continue;
    }
    if (job.stop) { console.log('DRIVER_STOP'); try { child.kill(); } catch {} process.exit(0); }
    const out = { started: new Date().toISOString(), results: [] };
    for (const c of job.calls ?? []) {
      const r = await request('tools/call', { name: c.tool, arguments: c.args ?? {} });
      out.results.push({ call: c, result: r.result ?? r.error });
    }
    out.finished = new Date().toISOString();
    fs.writeFileSync(path.join(spool, 'out-' + f), JSON.stringify(out, null, 1));
    fs.renameSync(full, path.join(doneDir, f));
    console.log('JOB_DONE ' + f);
  }
  await new Promise((r) => setTimeout(r, 400));
}
