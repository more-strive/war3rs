# -*- coding: utf-8 -*-
# e0299-parse.py — e0299 raw 三发通用解析（content[].text JSON 单源）
# 用法: python -I e0299-parse.py <raw.json> [grep-key]
import json, sys

path = sys.argv[1]
d = json.load(open(path, encoding='utf-8'))
norm = d.get('normalized_result') or d
for c in norm.get('content', []):
    if c.get('type') != 'text':
        continue
    try:
        payload = json.loads(c['text'])
    except Exception:
        print(c['text'][:500])
        continue
    tool = payload.get('tool') or payload.get('operation') or '?'
    r = payload.get('result') or payload
    # resolve_containing_procedure
    if 'procedure' in payload or 'containing' in str(tool):
        print(json.dumps(r, ensure_ascii=False)[:300])
    else:
        keys = list(r.keys()) if isinstance(r, dict) else type(r)
        print('TOOL', tool, 'keys=', keys)
        s = json.dumps(r, ensure_ascii=False)
        print(s[:1500])
