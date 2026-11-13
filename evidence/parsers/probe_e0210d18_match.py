#!/usr/bin/env python
# probe_e0210d18_match.py v1 (2026-11-13, E-0210 刀18 发送侧逐体归型·配对分析)
# 输入：job-d/job1 发送体伪码 + job2 序列化助手伪码 + job-e 收侧读域体伪码 + 表2 case→读体映射
# 产出：
#  1) 每发送体：模板三 E8（写字节/序列化助手/发送）分解+体内 imm32 0xa0000|xx 面板
#  2) 每序列化助手：对象偏移+写原语序（profile）
#  3) 每读域体：对象偏移+读原语序（profile）
#  4) pack shim 指向配对：发送体→序列化助手→(profile 对合)→读体→case→命令码
# 运行：python -I probe_e0210d18_match.py <worktree根> <输出摘要路径>
import sys, struct, hashlib, json, os, re

# 表2 case→读域体（e0210-commands.txt 表2 全 64 shim + 内联 4；转录）
CASE_READ = {
    0x01: 0x6f3136b0, 0x02: 0x6f313700, 0x03: 0x6f313680, 0x04: 0x6f3136a0,
    0x05: 0x6f313690, 0x07: 0x6f3136f0,
    0x10: 0x6f314070, 0x11: 0x6f314190, 0x12: 0x6f3140e0, 0x13: 0x6f3140b0,
    0x14: 0x6f314140, 0x15: 0x6f314110, 0x16: 0x6f314250, 0x17: 0x6f314000,
    0x18: 0x6f3141d0, 0x19: 0x6f3141f0, 0x1a: 0x6f3141c0, 0x1b: 0x6f314220,
    0x1c: 0x6f313fa0, 0x1d: 0x6f313f80, 0x1e: 0x6f313fd0,
    0x20: 0x6f3147c0, 0x21: 0x6f3147d0, 0x22: 0x6f3147f0, 0x23: 0x6f314800,
    0x24: 0x6f314810, 0x25: 0x6f314820, 0x26: 0x6f314830, 0x27: 0x6f314840,
    0x28: 0x6f314860, 0x29: 0x6f314880, 0x2a: 0x6f314890, 0x2b: 0x6f3148a0,
    0x2c: 0x6f3148d0, 0x2d: 0x6f3148e0, 0x2e: 0x6f314900, 0x2f: 0x6f314910,
    0x30: 0x6f314920, 0x31: 0x6f314930, 0x32: 0x6f314940,
    0x50: 0x6f314b00, 0x51: 0x6f314b20,
    0x60: 0x6f313870, 0x61: 0x6f3138b0, 0x62: 0x6f3138c0, 0x63: 0x6f313b10,
    0x64: 0x6f313ad0, 0x65: 0x6f313af0, 0x66: 0x6f3138f0, 0x67: 0x6f313900,
    0x68: 0x6f3137b0,
    0x6b: 0x6f3139f0, 0x6c: 0x6f313a10, 0x6d: 0x6f3139d0, 0x6e: 0x6f313a90,
    0x70: 0x6f313990, 0x71: 0x6f3139a0, 0x72: 0x6f313980, 0x73: 0x6f3139c0,
    0x75: 0x6f3137e0, 0x84: 0x6f314c90, 0x85: 0x6f314c80,
}
READ_PRIMS = {0x6f04d3b0: 'byte', 0x6f04d420: 'word', 0x6f04d4f0: 'dword', 0x6f0527b0: 'float'}

SEND_BODIES = [
    0x6f24d990, 0x6f24db00, 0x6f24dc70, 0x6f24dde0, 0x6f24df50, 0x6f24e0c0,
    0x6f24e230, 0x6f24e3a0, 0x6f24e510, 0x6f24e680, 0x6f24e7f0, 0x6f24e960,
    0x6f24ead0, 0x6f24ec40, 0x6f24edb0, 0x6f24ef10, 0x6f24f080, 0x6f24f1f0,
    0x6f24f360, 0x6f24f4d0, 0x6f24f630, 0x6f24f7a0, 0x6f24f910, 0x6f24fa80,
    0x6f27df60,
    0x6f3490f0, 0x6f349260, 0x6f3493d0, 0x6f349540, 0x6f3496b0,
    0x6f35a6f0, 0x6f35a860, 0x6f35a9d0, 0x6f35ab40, 0x6f35acb0, 0x6f35ae20,
    0x6f35af90, 0x6f35b100, 0x6f35b270, 0x6f35b3e0, 0x6f35b550, 0x6f35b6c0,
    0x6f35b830, 0x6f35b9a0, 0x6f35bb10, 0x6f35bc80, 0x6f35bdf0, 0x6f35bf60,
    0x6f35c0d0,
    0x6f37cf50, 0x6f37d0c0, 0x6f37d230,
    0x6f699950, 0x6f699ac0, 0x6f699c30, 0x6f699da0, 0x6f699f10, 0x6f69a080,
    0x6f69a1f0, 0x6f69a360, 0x6f69a4d0, 0x6f69a640, 0x6f69a7b0, 0x6f69a920,
    0x6f69aa90, 0x6f69ac00, 0x6f69ad70,
]

def band_of(b):
    if 0x6f24d990 <= b <= 0x6f24fa80:
        return '打包带'
    if b == 0x6f27df60:
        return 'ESC恢复带'
    if 0x6f349000 <= b < 0x6f34a000:
        return '0x6f349带'
    if 0x6f35a000 <= b < 0x6f35c100:
        return '0x6f35a带'
    if 0x6f37c000 <= b < 0x6f37e000:
        return '0x6f37c带'
    if 0x6f699000 <= b < 0x6f69b000:
        return '0x6f699带'
    return '?'

def load_pseudos(path):
    """job JSON → {body_va: pseudocode}"""
    d = json.load(open(path, encoding='utf-8'))
    out = {}
    for r in d['results']:
        inner = json.loads(r['result']['content'][0]['text'])
        nr = inner.get('normalized_result')
        proc = inner.get('parameters', {}).get('procedure')
        if isinstance(nr, str) and 'FUN_' in nr:
            out[int(proc, 16)] = nr
        elif isinstance(nr, dict) and 'items' in nr:
            for it in nr['items']:
                if it.get('status') == 'ok' and it.get('pseudocode'):
                    out[int(it['address'], 16)] = it['pseudocode']
    return out

def profile_from_pseudo(pc):
    """伪码→有序 profile：[(callee, obj_off_or_None, arg_note)]"""
    seq = []
    for m in re.finditer(r'(FUN_6f[0-9a-f]+)\s*\(((?:[^()]|\([^()]*\))*)\)', pc):
        callee = int(m.group(1)[4:], 16)
        args = m.group(2).strip()
        seq.append((callee, args))
    return seq

def ser_profile(pc):
    """序列化助手伪码→[(写原语, 对象偏移)]：write prim(callee) + 实参含 obj 基址+disp（含解引用式）"""
    seq = []
    for callee, args in profile_from_pseudo(pc):
        m = re.search(r'(?:in_ECX|in_EDX|in_EAX|param_1)\s*\+\s*(0x[0-9a-f]+)', args)
        off = int(m.group(1), 16) if m else None
        seq.append((callee, off))
    return seq

def read_profile(pc):
    """读域体伪码→[(读原语, 对象偏移)]：read prim(callee) + 实参 obj+disp"""
    seq = []
    for callee, args in profile_from_pseudo(pc):
        m = re.search(r'(?:in_EDX|in_ECX|param_1)\s*\+\s*(0x[0-9a-f]+)', args)
        off = int(m.group(1), 16) if m else None
        seq.append((callee, off))
    return seq

def main():
    root = sys.argv[1]
    outp = sys.argv[2]
    raw = os.path.join(root, 'evidence', 'raw')
    jobd = os.path.join(raw, 'out-20261112084103-e0210-d-sendentries-4cex.json')
    job1 = os.path.join(raw, 'out-20261113023430-e0210d18-send1-cem9.json')
    job2 = os.path.join(raw, 'out-20261113023850-e0210d18-serializers-akpp.json')
    jobe = os.path.join(raw, 'out-20261112084330-e0210-e-readers-kg7w.json')
    for p in (jobd, job1, job2, jobe):
        data = open(p, 'rb').read()
        assert hashlib.sha256(data).hexdigest()
    # 目标哈希核（每份 raw subject.digest）
    for p in (jobd, job1, job2, jobe):
        s = open(p, encoding='utf-8').read()
        assert 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a' in s, p

    bodies = {}
    bodies.update(load_pseudos(jobd))
    bodies.update(load_pseudos(job1))
    sers = load_pseudos(job2)
    readers = load_pseudos(jobe)

    lines = []
    lines.append('# E-0210 刀18 发送侧逐体归型配对分析')
    lines.append('# 输入=job-d/job1(67 发送体伪码)+job2(65 序列化助手)+job-e(65 读域体)；目标 sha256 e04d1716603c…')

    # 1. 每发送体：序列化助手 E8 + 体内 imm32/写原语面板
    lines.append('[1] 67 发送体：序列化助手 + 体内写原语调用序')
    body_ser = {}
    for b in SEND_BODIES:
        pc = bodies.get(b)
        if not pc:
            lines.append(f'  体 {b:#x}: 无伪码（job1/d 缺）')
            continue
        # 模板原语集
        prims = {0x6f2522a0, 0x6f2521a0, 0x6f04dfa0, 0x6f04de90, 0x6f30f1b0, 0x6f771125}
        callees = [c for c, _ in profile_from_pseudo(pc)]
        ser = None
        others = []
        for c in callees:
            if c in prims:
                continue
            if ser is None and 0x6f300000 <= c < 0x6f320000:
                ser = c
            else:
                others.append(c)
        body_ser[b] = ser
        # 体内 imm32 0xa0000|xx（数字字面量）
        imm = sorted(set(int(x, 16) for x in re.findall(r'0x0*[0-9a-f]{6,8}', pc)
                         if int(x, 16) >> 16 == 0x000a and (int(x, 16) & 0xffff) != 0))
        ser_s = f'{ser:#x}' if ser else '无'
        oth = ' '.join(hex(o) for o in others) if others else ''
        imm_s = ' '.join(f'{v:#x}' for v in imm) if imm else ''
        lines.append(f'  体 {b:#x} [{band_of(b)}]: 助手={ser_s}' + (f' 其他E8={oth}' if oth else '') + (f' 码面={imm_s}' if imm else ''))

    # 2. 每序列化助手 profile
    lines.append('[2] 序列化助手 profile（写原语,对象偏移 序）')
    ser_prof = {}
    for va, pc in sorted(sers.items()):
        prof = ser_profile(pc)
        # 只保留写原语类调用（0x6f04dxxx/6f04exxx/6f05xxxx 域）
        filt = [(c, o) for c, o in prof if 0x6f04d000 <= c < 0x6f054000]
        ser_prof[va] = filt
        ps = ' '.join(f'{c:#x}@{o if o is not None else "?"}' for c, o in filt)
        lines.append(f'  助手 {va:#x}: {ps}')

    # 3. 每读域体 profile（case 映射）
    lines.append('[3] 读域体 profile（读原语,对象偏移 序；case→读体=表2）')
    rd_prof = {}
    for case, va in sorted(CASE_READ.items()):
        pc = readers.get(va)
        if not pc:
            lines.append(f'  case {case:#04x} 读体 {va:#x}: 无伪码')
            continue
        prof = read_profile(pc)
        filt = [(c, o) for c, o in prof if c in READ_PRIMS]
        rd_prof[case] = (va, filt)
        ps = ' '.join(f'{READ_PRIMS[c]}@{o if o is not None else "?"}' for c, o in filt)
        lines.append(f'  case {case:#04x} 读体 {va:#x}: {ps}')

    # 4. 配对：写原语↔读原语（byte↔byte/dword↔dword/float↔float/word↔word），体序一致
    #    写原语 VA 表：byte=6f04dfa0、dword=6f04e1d0（刀8 定案）；word/float=job2 体内新面
    lines.append('[4] pack shim 指向配对（写 profile ↔ 读 profile 对合→case→码）')
    pair = {}
    for b in SEND_BODIES:
        ser = body_ser.get(b)
        if ser is None or ser not in ser_prof:
            continue
        wprof = ser_prof[ser]
        # 写原语→读原语名
        wn = []
        for c, o in wprof:
            if c == 0x6f04dfa0:
                wn.append(('byte', o))
            elif c == 0x6f04e1d0:
                wn.append(('dword', o))
            else:
                wn.append((hex(c), o))
        hits = []
        for case, (va, rprof) in rd_prof.items():
            rn = [(READ_PRIMS[c], o) for c, o in rprof]
            # 序列等长+型序一致（对象偏移不作硬条件——读体经 param 传基址，偏移序对合软证）
            if len(wn) == len(rn) and all(w[0] == r[0] for w, r in zip(wn, rn)):
                hits.append((case, va))
        pair[b] = hits
        ws = ' '.join(f'{w[0]}@{w[1] if w[1] is not None else "?"}' for w in wn)
        hs = ','.join(f'{c:#04x}({va:#x})' for c, va in hits) if hits else '无型序匹配'
        lines.append(f'  体 {b:#x}: 写序[{ws}] → 候选 case: {hs}')

    out = '\n'.join(lines)
    open(outp, 'w', encoding='utf-8', newline='\n').write(out)
    print('[written]', outp, len(out), 'chars')
    print(f'[assert] 发送体伪码 {sum(1 for b in SEND_BODIES if b in bodies)}/67；助手伪码 {len(sers)}；读体伪码 {len(readers)}')
    return 0

if __name__ == '__main__':
    sys.exit(main())
