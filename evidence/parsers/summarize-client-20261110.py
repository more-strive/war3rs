import json,pathlib
root=pathlib.Path('D:/tools/rea-snapshots/spool')
for pat in ['out-*client-rewrite*','out-*client-contracts*','out-*client-mapping*']:
 for p in root.glob(pat):
  d=json.loads(p.read_text(encoding='utf-8-sig'))
  print('\nFILE',p.name)
  for r in d.get('results',[]):
   print('CALL',r['call'])
   for c in r.get('result',{}).get('content',[]):
    if c.get('type')=='text':
     obj=json.loads(c['text']); print('KEYS',list(obj)); out=p.with_suffix('.'+r['call']['tool']+'.txt'); out.write_text(json.dumps(obj,ensure_ascii=False,indent=2),encoding='utf-8'); print('PARSED',out)
     if r['call']['tool'] in ('xrefs','procedure_references'):print(json.dumps(obj.get('result',obj),ensure_ascii=False)[:10500])
