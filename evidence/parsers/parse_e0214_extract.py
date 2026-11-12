# parse_e0214_extract.py v2 (2026-11-12, E-0214 录像 .w3g 链取证窗)
# 从 REA out-*.json 定点提取 results[].result.structuredContent.normalized_result。
# 用法: python -I parse_e0214_extract.py <out.json> [tool_index ...]
import json, sys

def get_pseudo(nr):
    for k in ('pseudocode', 'pseudo_code', 'decompiled', 'text', 'code'):
        if isinstance(nr, dict) and nr.get(k):
            return nr[k]
    return None

def main():
    path = sys.argv[1]
    idxs = [int(x) for x in sys.argv[2:]] if len(sys.argv) > 2 else None
    d = json.load(open(path, encoding='utf-8'))
    results = d.get('results', [])
    for i, r in enumerate(results):
        if idxs is not None and i not in idxs:
            continue
        call = r.get('call', {})
        tool = call.get('tool')
        args = call.get('args', {})
        print('=' * 20, f'[{i}] {tool} {json.dumps(args)}', '=' * 20)
        res = r.get('result')
        if isinstance(res, dict) and res.get('content'):
            # 兼容 MCP content 形
            for c in res['content']:
                t = c.get('text', '')
                try:
                    j = json.loads(t)
                    nr = j.get('normalized_result', j)
                except Exception:
                    print(t[:3000]); continue
                p = get_pseudo(nr)
                if p: print(p)
                else: print(json.dumps(nr, ensure_ascii=False)[:3000])
            continue
        if isinstance(res, dict):
            if res.get('isError') or r.get('isError'):
                print('!! isError', json.dumps(res)[:400]); continue
            nr = res.get('normalized_result')
            p = get_pseudo(nr)
            if p:
                print(p)
            elif nr is not None:
                s = json.dumps(nr, ensure_ascii=False)
                if len(s) > 5000:
                    print('TRUNCATED:', s[:5000], f'...(+{len(s)-5000}B)')
                else:
                    print(s)
            else:
                s = json.dumps(res, ensure_ascii=False)
                print('NO-NR:', s[:1500])

main()
