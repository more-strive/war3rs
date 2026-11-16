# ev-booltype-20261116 窗：从在库 raw 定点提取目标函数体（batch_decompile items / procedure_pseudo_code 字符串两形）
# 用法：python -I ev_booltype_20261116_extract.py <raw.json> <addr-substr> ...
import json
import sys


def iter_payloads(d):
    for r in d.get('results', []):
        call = r.get('call', {})
        tool = call.get('tool', '?')
        args = call.get('args', {})
        res = r.get('result') or {}
        sc = res.get('structuredContent') or {}
        nr = sc.get('normalized_result')
        yield tool, args, nr
        for t in res.get('content') or []:
            if isinstance(t, dict) and 'text' in t:
                try:
                    j = json.loads(t['text'])
                except Exception:
                    continue
                if isinstance(j, dict):
                    yield tool, args, j


def main():
    path = sys.argv[1]
    wants = sys.argv[2:]
    d = json.load(open(path, encoding='utf-8'))
    for tool, args, nr in iter_payloads(d):
        if not isinstance(nr, dict):
            continue
        items = nr.get('items')
        if isinstance(items, list):
            for it in items:
                a = str(it.get('address', ''))
                for w in wants:
                    if w.lower() in a.lower():
                        proc = it.get('procedure') or {}
                        pc = it.get('pseudocode') or proc.get('pseudocode')
                        status = it.get('status') or proc.get('status')
                        print(f'##### {a} status={status} tool={tool}')
                        print((pc or '(no pseudocode)')[:4000])
                        print()
        else:
            a = str(args.get('procedure') or args.get('address') or '')
            for w in wants:
                if w.lower() in a.lower():
                    pc = nr if isinstance(nr, str) else json.dumps(nr, ensure_ascii=False)
                    print(f'##### {a} tool={tool}')
                    print(pc[:4000])
                    print()


if __name__ == '__main__':
    main()
