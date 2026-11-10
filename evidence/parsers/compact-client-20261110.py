import json,pathlib
for p in pathlib.Path('D:/tools/rea-snapshots/spool').glob('out-*client*.json'):
 print('\nFILE',p.name)
 for r in json.loads(p.read_text(encoding='utf-8-sig')).get('results',[]):
  for c in r.get('result',{}).get('content',[]):
   if c.get('type')!='text': continue
   o=json.loads(c['text']); nr=o.get('normalized_result',o.get('result')); print(r['call'],json.dumps(nr,ensure_ascii=False)[:10000])
