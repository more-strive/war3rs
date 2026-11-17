# -*- coding: utf-8 -*-
# E-0260 对局鼠标带（E-0244 未决⑥ 46 站）+选择域+命令构造链 探针
# v1: job a（普查+选择域首批锚）。纪律：解析 content[].text 内 JSON→normalized_result；
#     空/isError 除显式 EXPECTED_INVALID 外即抛；subject.digest 逐份断言 Game.dll 哈希。
# 用法: python -I evidence/parsers/probe_e0260_sel.py <out.json...>
# dump: evidence/parsers/_dump/e0260/<addr>.c（伪码体级留档，供地址索引检索）
import json, sys, os, hashlib

TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
DUMP_DIR = os.path.join(os.path.dirname(__file__), '_dump', 'e0260')
# job a 已知 invalid（search_strings 不收 limit 参——schema 不合，改投 job b）
EXPECTED_INVALID = [
    ('search_strings', {'pattern': 'SelectionCircle', 'mode': 'literal', 'limit': 50}),
]

def unwrap(result):
    if isinstance(result, dict) and 'content' in result:
        return json.loads(''.join(c.get('text','') for c in result['content'] if c.get('type')=='text'))
    raise RuntimeError('unexpected result container')

def norm(inner):
    return inner.get('normalized_result') if isinstance(inner, dict) else inner

def main(paths):
    import io
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', newline='\n')
    os.makedirs(DUMP_DIR, exist_ok=True)
    lines = ['# E-0260 job-a 解析探针输出', f'# target sha256={TARGET_SHA}']
    subj_ok = subj_bad = invalid = 0
    stations = []   # (站址, 宿主址, 宿主名)
    for p in paths:
        top = json.load(open(p, 'r', encoding='utf-8'))
        for i, item in enumerate(top['results']):
            call = item.get('call', {})
            tool = call.get('tool', f'#{i}')
            args = call.get('args', {})
            res = item.get('result')
            # expected-invalid 判定
            if res is None or (isinstance(res, dict) and res.get('isError')):
                if (tool, args) in EXPECTED_INVALID:
                    invalid += 1
                    lines.append(f'== [{i}] {tool} {json.dumps(args,ensure_ascii=False)} == EXPECTED-INVALID(ok)')
                    continue
                raise RuntimeError(f'{p}[{i}] {tool} isError/empty')
            inner = unwrap(res)
            subj = inner.get('subject', {})
            dig = (subj.get('digest') or {}).get('sha256', '')
            if dig == TARGET_SHA:
                subj_ok += 1
            else:
                subj_bad += 1
                lines.append(f'!! [{i}] {tool} subject sha256={dig}')
            nr = norm(inner)
            lines.append(f'== [{i}] {tool} {json.dumps(args, ensure_ascii=False)}')
            if tool == 'search_bytes':
                ms = nr.get('matches', [])
                lines.append(f'matches={len(ms)} complete={nr.get("complete")}')
                if args.get('pattern') == '64 00 06 40':
                    for m in ms:
                        proc = m.get('procedure') or {}
                        stations.append((m['address'], proc.get('address'), proc.get('name'), m.get('file_offset')))
                else:
                    for m in ms:
                        proc = m.get('procedure') or {}
                        lines.append(f'  match {m["address"]} -> {proc.get("address","?")} {proc.get("name","(data)")}')
            elif tool == 'search_strings':
                strs = nr if isinstance(nr, list) else (nr.get('strings') or nr.get('matches') or [])
                lines.append(f'strings={len(strs)}')
                for s in strs[:20]:
                    lines.append(f'  {json.dumps(s, ensure_ascii=False)[:200]}')
            elif tool == 'procedure_pseudo_code':
                addr = str(args.get('procedure'))
                if isinstance(nr, str):
                    body = nr
                else:
                    body = nr.get('pseudocode') or nr.get('pseudo_code') or ''
                if not body:
                    body = json.dumps(nr, ensure_ascii=False)
                with open(os.path.join(DUMP_DIR, f'{addr}.c'), 'w', encoding='utf-8', newline='\n') as f:
                    f.write(body)
                lines.append(f'body={len(body)}B -> _dump/e0260/{addr}.c')
            elif tool == 'procedure_callers':
                cs = nr if isinstance(nr, list) else (nr.get('callers') or [])
                lines.append(f'callers={len(cs)}: ' + ', '.join(
                    f"{c.get('address')}({(c.get('procedure') or {}).get('name','?') if isinstance(c,dict) else c})" if isinstance(c, dict) else str(c)
                    for c in cs))
            else:
                lines.append(json.dumps(nr, ensure_ascii=False)[:2000])
    if stations:
        lines.append('')
        lines.append(f'## 0x40060064 站点表（{len(stations)} 站）')
        for a, haddr, hname, off in stations:
            lines.append(f'  {a}  ->  {haddr} {hname}  (off {off})')
    lines.append('')
    lines.append(f'## 断言: subject_ok={subj_ok} subject_bad={subj_bad} expected_invalid={invalid}')
    if subj_bad:
        raise RuntimeError('subject digest mismatch')
    for p in paths:
        lines.append(f'## sha256({os.path.basename(p)}) = {hashlib.sha256(open(p,"rb").read()).hexdigest()}')
    print('\n'.join(lines))

if __name__ == '__main__':
    main(sys.argv[1:])
