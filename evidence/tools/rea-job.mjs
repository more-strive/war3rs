// REA 一条命令入口：任何窗口都能复用同一个热 Ghidra 会话，冷启动只在真正没人跑时发生一次。
//
// 用法:
//   node rea-job.mjs --status                     看驱动/桥是否活着
//   node rea-job.mjs --warm                       确保驱动已起（冷启动约 10 分钟，后台跑）
//   node rea-job.mjs job.json                     投任务，等结果，打印紧凑摘要
//   node rea-job.mjs --calls '[{"tool":"xrefs","args":{"address":"0x6f381bf0"}}]'
//   node rea-job.mjs job.json --raw               打印完整 JSON（默认只给摘要+落盘路径）
//   node rea-job.mjs --stop                       停驱动（下次要再付冷启动）
//
// 设计: 驱动进程脱离本会话存活（detached + unref），spool 目录做队列；
// 任务串行执行，输出落 out-<名>.json，大输出用 grep 定点读，别整份贴进上下文。
import { spawn, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const spool = path.join(here, 'spool');
const doneDir = path.join(spool, 'done');
const pidFile = path.join(here, 'driver.pid');
const logFile = path.join(here, 'driver.log');
const driverScript = path.join(here, 'rea-mcp-driver.mjs');

fs.mkdirSync(doneDir, { recursive: true });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

function driverPid() {
  try {
    const pid = Number(fs.readFileSync(pidFile, 'utf8').trim());
    return Number.isFinite(pid) && pid > 0 && alive(pid) ? pid : null;
  } catch {
    return null;
  }
}

// REA 要求 node >= 22.23.4；宿主 agent 自带的 node 可能更旧（如 WorkBuddy 22.22.2），
// 所以驱动一律钉到可用运行时，不继承调用方的 process.execPath。
const NODE_CANDIDATES = [
  process.env.REA_NODE,
  'D:\\dev\\nodejs\\node.exe',
  'D:\\Program Files\\nodejs\\node.exe',
].filter(Boolean);

function driverNode() {
  for (const p of NODE_CANDIDATES) {
    try {
      if (fs.statSync(p).isFile()) return p;
    } catch {
      /* next */
    }
  }
  return process.execPath;
}

function startDriver() {
  const out = fs.openSync(logFile, 'a');
  const child = spawn(driverNode(), [driverScript, spool], {
    detached: true,
    stdio: ['ignore', out, out],
    windowsHide: true,
  });
  child.unref();
  fs.writeFileSync(pidFile, String(child.pid));
  return child.pid;
}

function jobName(tag) {
  const stamp = new Date().toISOString().replace(/[-:T.Z]/g, '').slice(0, 14);
  const rand = Math.random().toString(36).slice(2, 6);
  return `${stamp}-${tag}-${rand}.json`;
}

function submit(calls, tag = 'job') {
  const name = jobName(tag);
  fs.writeFileSync(path.join(spool, name), JSON.stringify({ calls }, null, 1));
  return name;
}

// 驱动处理完会把任务文件搬进 done\，这里只在还留着时补搬。
function retire(name) {
  const job = path.join(spool, name);
  if (fs.existsSync(job)) fs.renameSync(job, path.join(doneDir, name));
}

async function waitFor(name, timeoutSec) {
  const out = path.join(spool, 'out-' + name);
  const deadline = Date.now() + timeoutSec * 1000;
  while (Date.now() < deadline) {
    if (fs.existsSync(out)) return JSON.parse(fs.readFileSync(out, 'utf8'));
    await sleep(500);
  }
  return null;
}

// 驱动在跑但桥已死时，任务会挂住；用 8 秒 ping 判活，不活就重起。
// 注意 pid 文件可能不存在（驱动被手工拉起过），所以无 pid 时也先 ping。
async function ensureDriver({ force = false } = {}) {
  const existing = driverPid();
  if (existing && !force) return { pid: existing, warm: true };
  if (!force) {
    const name = submit([{ tool: 'search_strings', args: { pattern: 'CInventoryBar', mode: 'regex' } }], 'ping');
    const res = await waitFor(name, 8);
    if (res && res.results?.length) {
      retire(name);
      return { pid: existing, warm: true };
    }
  }
  const pid = startDriver();
  return { pid, warm: false };
}

function summarize(res, rawFile) {
  const lines = [];
  for (const r of res.results ?? []) {
    const payload = JSON.stringify(r.result ?? null);
    const text = (r.result?.content ?? []).map((c) => c.text ?? '').join('\n');
    lines.push(`- ${r.call.tool}  ${payload.length} B`);
    const preview = text.replace(/\s+/g, ' ').slice(0, 300);
    if (preview) lines.push(`  ${preview}${text.length > 300 ? ' …' : ''}`);
  }
  const started = res.started ? new Date(res.started) : null;
  const finished = res.finished ? new Date(res.finished) : null;
  const ms = started && finished ? finished - started : null;
  return [
    `调用 ${res.results?.length ?? 0} 个${ms === null ? '' : `，耗时 ${ms} ms`}`,
    ...lines,
    `完整结果: ${rawFile}`,
  ].join('\n');
}

const argv = process.argv.slice(2);
const flag = (f) => argv.includes(f);
const raw = flag('--raw');

if (flag('--stop')) {
  fs.writeFileSync(path.join(spool, jobName('stop')), JSON.stringify({ stop: true }));
  console.log('已投递停止指令，驱动将退出（下次使用需重新冷启动）');
  process.exit(0);
}

if (flag('--status')) {
  const pid = driverPid();
  let warm = false;
  const probe = submit([{ tool: 'search_strings', args: { pattern: 'CInventoryBar', mode: 'regex' } }], 'status');
  const res = await waitFor(probe, 6);
  if (res?.results?.length) {
    warm = true;
    retire(probe);
  }
  const pending = fs.readdirSync(spool).filter((f) => f.endsWith('.json') && !f.startsWith('out-'));
  console.log(`驱动: ${pid ? `运行中 pid=${pid}` : warm ? '运行中（无 pid 文件，手工拉起）' : '未运行'}`);
  const n = driverNode();
  let nv = '?';
  try {
    nv = execFileSync(n, ['-v'], { encoding: 'utf8' }).trim();
  } catch {
    /* ignore */
  }
  console.log(`Ghidra 桥: ${warm ? '热（探针秒级返回）' : '冷（下次任务需导入约 9–10 分钟）'}`);
  console.log(`驱动运行时: ${n} (${nv})${nv < 'v22.23.4' ? '  ⚠ 低于 REA 要求的 22.23.4' : ''}`);
  console.log(`队列中任务: ${pending.length}`);
  process.exit(0);
}

if (flag('--warm')) {
  const { pid, warm } = await ensureDriver();
  console.log(warm ? `已热: pid=${pid}（本次探针秒级返回）` : `冷启动已后台拉起: pid=${pid}，导入分析约 9–10 分钟`);
  process.exit(0);
}

let calls;
let tag = 'job';
const inlineArg = argv.find((a) => a.startsWith('--calls='))?.slice('--calls='.length)
  ?? (flag('--calls') ? argv[argv.indexOf('--calls') + 1] : null);
if (inlineArg) {
  calls = JSON.parse(inlineArg);
} else {
  const jobPath = argv.find((a) => !a.startsWith('--'));
  if (!jobPath) {
    console.error('用法: node rea-job.mjs <job.json> | --calls=<json> | --status | --warm | --stop');
    process.exit(2);
  }
  const job = JSON.parse(fs.readFileSync(jobPath, 'utf8'));
  calls = job.calls;
  tag = path.basename(jobPath, '.json').replace(/^job-/, '');
}

const timeoutIdx = argv.indexOf('--timeout');
const timeoutSec = timeoutIdx >= 0 ? Number(argv[timeoutIdx + 1]) : 1800;

const { pid, warm } = await ensureDriver();
if (!warm) console.log(`[冷启动] 驱动 pid=${pid}，首次导入约 9–10 分钟，日志 ${logFile}`);

const name = submit(calls, tag);
const res = await waitFor(name, timeoutSec);
if (!res) {
  console.error(`超时 ${timeoutSec}s：任务仍在队列（${name}），可稍后读 ${path.join(spool, 'out-' + name)}`);
  process.exit(1);
}
retire(name);

const rawFile = path.join(spool, 'out-' + name);
if (raw) {
  console.log(JSON.stringify(res, null, 1));
} else {
  console.log(summarize(res, rawFile));
}
