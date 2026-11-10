// 从 spool/out-*.json 提取指定地址的伪代码文本。
// 用法: node extract.mjs <outFile> [addr1 addr2 ...]   无 addr 则列出包含的地址
import fs from 'node:fs';

const file = process.argv[2];
const addrs = process.argv.slice(3);
const doc = JSON.parse(fs.readFileSync(file, 'utf8'));

for (const r of doc.results ?? []) {
  const text = (r.result?.content ?? []).map((c) => c.text ?? '').join('\n');
  const label = `${r.call.tool} ${JSON.stringify(r.call.args)}`;
  if (addrs.length === 0) {
    console.log(`--- ${label} :: ${text.length} chars ---`);
    continue;
  }
  const hit = addrs.some((a) => label.includes(a));
  if (hit) {
    console.log(`===== ${label} =====`);
    console.log(text);
    console.log();
  }
}
