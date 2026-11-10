// 批量提取 spool/out-*.json: 伪代码 items + references/ locations 摘要
import fs from 'node:fs';

const files = process.argv.slice(2);
for (const file of files) {
  const doc = JSON.parse(fs.readFileSync(file, 'utf8'));
  console.log(`########## ${file} ##########`);
  for (const r of doc.results ?? []) {
    const t = (r.result?.content ?? []).map((c) => c.text ?? '').join('\n');
    const label = `${r.call.tool} ${JSON.stringify(r.call.args)}`;
    try {
      const j = JSON.parse(t);
      const nr = j.normalized_result ?? {};
      if (nr.items) {
        for (const it of nr.items) {
          console.log(`===== ${label} :: ${it.address} ${it.procedure?.name ?? ''} =====`);
          if (it.pseudocode) console.log(it.pseudocode.trim());
          else console.log('(no pseudocode)');
          console.log();
        }
      } else if (nr.references) {
        console.log(`===== ${label} :: ${nr.references.length} refs =====`);
        for (const ref of nr.references) {
          const from = ref.from ?? ref.source ?? ref.site ?? JSON.stringify(ref).slice(0, 120);
          console.log(`  ${JSON.stringify(ref).slice(0, 200)}`);
        }
        console.log();
      } else {
        console.log(`===== ${label} :: keys=${Object.keys(nr).join(',')} =====`);
        console.log(t.slice(0, 600));
        console.log();
      }
    } catch (e) {
      console.log(`===== ${label} :: PARSE FAIL =====`);
      console.log(t.slice(0, 600));
      console.log();
    }
  }
}
