#!/usr/bin/env python
# probe_e0210_extract.py v1 (2026-11-12, E-0210 面2 单位选择与操作命令域)
# 从在库 raw（E-0178 job-c：out-20261112031256-e0178-c-netcmd-kx0i.json）定点提取
# 命令泵 FUN_6f3086a0 全文 + 打包对 0x6f24dc70/0x6f24dde0 + 发送对 0x6f252400/0x6f252560
# + 消费对 0x6f2fa030/0x6f2fa110 + 序列化 0x6f3137f0/0x6f313830/0x6f310e40 + 会话查 0x6f037350
# ——零新取证（库复用，evidence/README.md 第7条）。运行：python -I probe_e0210_extract.py
import json, hashlib, sys, re, os

RAWS = [os.path.join(os.path.dirname(__file__), '..', 'raw',
                     'out-20261112031256-e0178-c-netcmd-kx0i.json'),
        os.path.join(os.path.dirname(__file__), '..', 'raw',
                     'out-20261112032310-e0178-d-followup-izgu.json')]
OUT = os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0210-reuse-e0178.txt')
TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

WANT = ['0x6f3086a0', '0x6f252400', '0x6f252560', '0x6f24dc70', '0x6f24dde0',
        '0x6f2fa030', '0x6f2fa110', '0x6f30ada0', '0x6f3137f0', '0x6f313830',
        '0x6f310e40', '0x6f037350', '0x6f250a20', '0x6f2509f0']

def main():
    lines = ['# E-0210 库复用提取：E-0178 raw job-c(job-d)（命令泵/打包/发送/消费/序列化带全文）',
             '# 目标 Game.dll sha256 ' + TARGET_SHA]
    got = {}
    for RAW in RAWS:
        raw = open(RAW, 'rb').read()
        print('[sha256]', os.path.basename(RAW), hashlib.sha256(raw).hexdigest())
        lines.append('# raw ' + os.path.basename(RAW) + ' sha256 ' + hashlib.sha256(raw).hexdigest())
        d = json.loads(raw.decode('utf-8'))
        for res in d['results']:
            call = res.get('call', {})
            tool = call.get('tool', '?')
            proc = str(call.get('args', {}).get('procedure', ''))
            rc = res.get('result') or {}
            texts = [c.get('text', '') for c in (rc.get('content') or [])]
            txt = '\n'.join(texts)
            try:
                j = json.loads(txt)
                nr = j.get('normalized_result')
                lines.append(f'== {tool} {proc} ==')
                if isinstance(nr, str) and tool == 'procedure_pseudo_code':
                    got.setdefault(proc, {})['pseudo'] = nr
                    lines.append(f'[pseudocode len={len(nr)}]')
                    lines.append(nr.replace('\r\n', '\n'))
                elif isinstance(nr, list) and tool == 'procedure_callers':
                    got.setdefault(proc, {})['callers'] = nr
                    lines.append('[callers] ' + json.dumps(nr))
                elif isinstance(nr, dict):
                    lines.append('[normalized_result keys] ' + ', '.join(sorted(nr.keys())))
                lines.append('')
            except Exception as e:
                lines.append(f'== {tool} {proc} == [text not json: {e}]'); lines.append('')
    out = '\n'.join(lines)
    open(OUT, 'w', encoding='utf-8', newline='\n').write(out)
    print('[written]', OUT, len(out), 'chars')
    ok = 0
    for w in WANT:
        p = got.get(w, {}).get('pseudo')
        if p: ok += 1
        else: print('[MISS pseudocode]', w)
    print(f'[assert] {ok}/{len(WANT)} 目标体伪码在案')
    pump = got.get('0x6f3086a0', {}).get('pseudo', '')
    print('[assert] 泵伪码长度', len(pump))
    for probe in ['6f2fa030', '6f2fa110', 'switch', '6f30c590', '6f30ada0', '6f1c3330']:
        print(f'[probe] 泵体含 {probe}:', pump.count(probe))
    return 0 if ok == len(WANT) else 1

if __name__ == '__main__':
    sys.exit(main())
