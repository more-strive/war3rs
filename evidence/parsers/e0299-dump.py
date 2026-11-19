# -*- coding: utf-8 -*-
# e0299-dump.py — 通用 raw 条目转储：找 address/pseudocode 或 assembly
# 用法: python -I e0299-dump.py <raw.json> [only-address]
import json, sys

path = sys.argv[1]
only = sys.argv[2] if len(sys.argv) > 2 else None
d = json.load(open(path, encoding='utf-8'))
norm = d.get('normalized_result') or d
items = []
def walk(o):
    if isinstance(o, dict):
        if 'address' in o and ('pseudocode' in o or 'assembly' in o):
            items.append(o)
        for v in o.values():
            walk(v)
    elif isinstance(o, list):
        for v in o:
            walk(v)
walk(norm)
for it in items:
    a = it.get('address')
    if only and a != only:
        continue
    pc = it.get('pseudocode') or it.get('assembly') or ''
    print('=' * 20, a, 'len', len(pc))
    print(pc)
