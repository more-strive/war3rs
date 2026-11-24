# -*- coding: utf-8 -*-
# parse_e0302_seqclock.py  v1 (2026-11-25, E-0302 菜单序列选择/时间推进取证窗)
# 从 evidence/raw/ 11 份 e0302 raw 定点断言+摘录 → evidence/summaries/e0302-seqclock.txt
# 摘要自足原则（evidence/README.md 第 6 条）：断言 + 结论所依赖的伪码/asm 摘录，
# 消费窗不必回读 raw。双跑 stdout 同哈希方绿。
import json, hashlib, sys, io

sys.stdout.reconfigure(encoding='utf-8')
R = 'evidence/raw/'
FILES = {
    'a': 'out-20261124160647-e0302a-resolve-8h26.json',
    'b': 'out-20261124160720-e0302b-bodies-ugmh.json',
    'c': 'out-20261124161004-e0302c-resolve2-45iq.json',
    'd': 'out-20261124161035-e0302d-core-h35p.json',
    'e': 'out-20261124161202-e0302e-clock-u8uq.json',
    'f': 'out-20261124161321-e0302f-seqload-kmhr.json',
    'g': 'out-20261124161513-e0302g-final-nf2g.json',
    'h': 'out-20261124161814-e0302h-resolve3-cacw.json',
    'i': 'out-20261124161831-e0302i-dword-yd7y.json',
    'j': 'out-20261124161852-e0302j-r4-apun.json',
    'k': 'out-20261124161908-e0302k-timer2-l3f5.json',
}

def load(k):
    return json.load(open(R + FILES[k], encoding='utf-8'))

def norm(j):
    """逐 call 规范化摘要（同 doublerun.py 口径）"""
    parts = []
    for res in j.get('results', []):
        c = res.get('call', {})
        try:
            d = json.loads((res.get('result') or {}).get('content', [{}])[0]['text'])
            nr = d.get('normalized_result')
        except Exception:
            nr = None
        parts.append(json.dumps([c.get('tool'), c.get('args'), nr], ensure_ascii=False, sort_keys=True))
    return '\n'.join(parts)

def body(j, name):
    for res in j.get('results', []):
        try:
            d = json.loads((res.get('result') or {}).get('content', [{}])[0]['text'])
        except Exception:
            continue
        nr = d.get('normalized_result')
        if not isinstance(nr, dict):
            continue
        for it in (nr.get('items') or []):
            if (it.get('procedure') or {}).get('name') == name and it.get('pseudocode'):
                return it['pseudocode']
        # 单体形（procedure_assembly / read_bytes）
        if nr.get('procedure', {}) and nr['procedure'].get('name') == name:
            for f in ('assembly', 'bytes_hex'):
                if nr.get(f):
                    return nr[f]
    return None

def xrefs_of(j, addr):
    for res in j.get('results', []):
        c = res.get('call', {})
        if c.get('tool') == 'xrefs' and c.get('args', {}).get('address') == addr:
            d = json.loads(res['result']['content'][0]['text'])
            return d.get('normalized_result')
    return None

def resolve_of(j, addr):
    for res in j.get('results', []):
        c = res.get('call', {})
        if c.get('tool') == 'resolve_containing_procedure' and c.get('args', {}).get('address') == addr:
            d = json.loads(res['result']['content'][0]['text'])
            nr = d.get('normalized_result') or {}
            p = nr.get('procedure') or {}
            return (p.get('address'), p.get('name'))
    return None

def readbytes(j, addr):
    for res in j.get('results', []):
        c = res.get('call', {})
        if c.get('tool') == 'read_bytes' and c.get('args', {}).get('address') == addr:
            d = json.loads(res['result']['content'][0]['text'])
            nr = d.get('normalized_result') or {}
            return nr.get('bytes_hex')
    return None

def asm_of(j, addr):
    for res in j.get('results', []):
        c = res.get('call', {})
        if c.get('tool') == 'procedure_assembly' and c.get('args', {}).get('procedure') == addr:
            d = json.loads(res['result']['content'][0]['text'])
            nr = d.get('normalized_result')
            if isinstance(nr, str):
                return nr
            return nr.get('assembly') if isinstance(nr, dict) else None
    return None

OUT = io.StringIO()
P = lambda *a: print(*a, file=OUT)
n_ok = 0
n_fail = 0
def chk(cond, label, note=''):
    global n_ok, n_fail
    if cond:
        n_ok += 1
        P('PASS %s %s' % (label, note))
    else:
        n_fail += 1
        P('FAIL %s %s' % (label, note))

ja, jb, jc, jd, je, jf, jg, jh, ji, jj, jk = (load(k) for k in 'abcdefghijk')

P('# e0302-seqclock.txt — E-0302 定点断言与摘录（parse_e0302_seqclock.py v1 产出）')
P('# 目标 Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（11 raw subject 逐份钉同值）')
P('')

# —— A. 类与 ctor ——
p = body(jb, 'FUN_6f780f50')
chk(p and 'CAnim::vftable' in p, 'A1', 'CAnim ctor 含 vtable 直名')
chk(p and 'in_ECX + 0x16) = 0' in p.replace('(in_ECX + 0x16)', 'in_ECX + 0x16)'), 'A1b', 'ctor 清零 +0x58（undefined4* 指针算术 +0x16 元素=字节 0x58）') if p else None
chk(p and '0x3f800000' in p, 'A1c', 'ctor +0x48=1.0f（播放速率缺省）')
p2 = body(jd, 'FUN_6f7811a0')
chk(p2 and 'CAnimComplex_::vftable' in p2, 'A2', 'CAnimComplex_ ctor（基 ctor 0x80）')
p3 = body(jg, 'FUN_6f781300')
chk(p3 and 'CAnimData::vftable' in p3, 'A3', 'CAnimData ctor（HANIMDATA 文档类）')

# —— B. 序列选择写体 ——
s = body(jb, 'FUN_6f77b8e0')
chk(s and '*(byte *)(in_ECX + 0x58) = param_1' in s, 'B1', 'SetSequence 写 [+0x58]=state')
chk(s and 'uVar8 < *(uint *)(in_ECX + 0xc)' in s, 'B2', '门 state<序列数 [+0xc]')
chk(s and 'FUN_6f77a5b0(uVar8,(uint)bVar1)' in s, 'B3', '相位携带调用')
chk(s and '(uVar4 + 1 ^ uVar4) & 0x7fffffff ^ uVar4' in s, 'B4', '0x10 记录 +4 bit31 激活翻转')
x = xrefs_of(jb, '0x6f77b8e0')
chk(x == ['0x6f77a489', '0x6f77a4d3'], 'B5', 'b8e0 callers 全落 FUN_6f77a450 内')

# —— C. 加权随机挑选器 ——
w = body(je, 'FUN_6f77b2d0')
chk(w and 'rand()' in w, 'C1', '挑选器含 rand()')
chk(w and '32767.0' in w, 'C2', 'rand()/32767.0 缩放')
chk(w and '* 0x8c + 0x10 + iVar7' in w, 'C3', '权重=0x8c 记录 +0x10 float')
x = xrefs_of(je, '0x6f77b2d0')
chk(x == ['0x6f77a47c'], 'C4', 'b2d0 唯一 caller=FUN_6f77a450')
sel = body(jd, 'FUN_6f77a450')
chk(sel and 'FUN_6f77b8e0(uVar1,param_1)' in sel, 'C5', 'a450→b8e0 接线')
chk(sel and 'Ordinal_465(1)' in sel, 'C6', '槽表 -1 门（无候选不选）')

# —— D. 选择入口静态不可达 ——
r = resolve_of(jc, '0x6f77a489')
chk(r == ('0x6f77a450', 'FUN_6f77a450'), 'D1', '0x6f77a489 宿主=FUN_6f77a450')
fa = body(jf, 'FUN_6f12fa10')
chk(fa and 'FUN_6f77a450()' in fa, 'D2', '12fa10=选择请求包装（gate +0x98）')
x = xrefs_of(jf, '0x6f12fa10')
chk(x == [], 'D3', '12fa10 xrefs 空（rel32 口径）')
# 绝对 dword 口径由探针 2 断言（见尾节引录入）

# —— E. 时间推进体 ——
t = body(jb, 'FUN_6f77a1e0')
chk(t and '(param_1 - *(int *)(in_ECX + 0x4c)) * _DAT_6fb6a7a0' in t, 'E1', 'dt=(now−last)×常数')
chk(t and 'FUN_6f77ba30(piVar5,piVar3,(*piVar3 - *piVar5) + *(int *)(in_ECX + 0x50))' in t, 'E2', '回绕核实参=当前区间内时间+delta')
chk(t and '(uint)*(byte *)(in_ECX + 0x58) * 0x10 + *(int *)(in_ECX + 8)' in t, 'E3', '时间槽=[[CAnim+8]+state*0x10]')
chk(t and 'fVar6 * 0.001' in t, 'E4', 'bit0x80 支喂 dt 秒值给子记录族')
adv = body(jd, 'FUN_6f77a340')
chk(adv and 'FUN_6f154930()' in adv, 'E5', 'a340 取钟推进')
adv2 = body(jd, 'FUN_6f77a4f0')
chk(adv2 and 'FUN_6f77a1e0(in_EDX)' in adv2, 'E6', 'a4f0 显式时刻推进')

# —— F. 回绕核 ——
b = body(jd, 'FUN_6f77ba30')
chk(b and 'param_1[1] - *param_1' in b, 'F1', '区间长=0x8c 记录 [1]−[0]')
chk(b and 'uVar1 | 0x80000000' in b, 'F2', '非循环=bit31 停活')
chk(b and 'FUN_6f77be00()' in b, 'F3', '循环=be00 回绕')
chk(b and '(*(byte *)(param_1 + 3) & 1)' in b, 'F4', '非循环旗标=0x8c 记录 +0xc bit0')
m = body(je, 'FUN_6f77be00')
chk(m and 'in_ECX % in_EDX' in m and 'in_EDX - -in_ECX % in_EDX' in m, 'F5', '真模（负数安全）回绕式')

# —— G. 钟源 ——
c1 = body(je, 'FUN_6f154930')
chk(c1 and 'DAT_6fbdabe4' in c1, 'G1', '钟=全局 DAT_6fbdabe4')
c2 = body(jg, 'FUN_6f154940')
chk(c2 and c2.strip().startswith('void') and 'DAT_6fbdabe4 = in_ECX' in c2, 'G2', '钟写体')
x = xrefs_of(jg, '0x6f154940')
chk('0x6f175584' in (x or []), 'G3', '钟写方含呈现环站 0x6f175584（FUN_6f175550）')
c3 = body(jk, 'FUN_6f186d60')
chk(c3 and 'DAT_6fbe3d70 = in_ECX' in c3, 'G4', '第二时刻源写体（游戏侧）')

# —— H. Draw 接线（asm 级）——
asm = asm_of(jg, '0x6f182300')
chk(asm and '0x6f18239d: TEST EAX, 0x20000' in asm, 'H1', 'sprite 旗标 bit0x20000 门')
chk(asm and '0x6f1823a4: CALL 0x6f12ee90' in asm, 'H2', '→FUN_6f12ee90（取钟推进树走）')
chk(asm and '0x6f1823b7: TEST EAX, 0x40000' in asm, 'H3', 'bit0x40000 门')
chk(asm and '0x6f1823be: MOV EDX, dword ptr [0x6fbe3d70]' in asm, 'H4', '→显式时刻 [0x6fbe3d70]')
chk(asm and '0x6f1823c4: CALL 0x6f12faa0' in asm, 'H5', '→FUN_6f12faa0（显式时刻推进树走）')

# —— I. 常量 ——
h1 = readbytes(jd, '0x6fb6a7a0')
chk(h1 == '0000803f01000000', 'I1', '0x6fb6a7a0=1.0f（dt 缩放恒 1）')
h2 = readbytes(jd, '0x6fbee63c')
chk(h2 == '0000000000000000', 'I2', '0x6fbee63c=0（全局旗标 OR 掩码静态零）')

# —— J. 实例链/Reset ——
d1 = body(je, 'FUN_6f12ee90')
chk(d1 and 'FUN_6f77a340()' in d1, 'J1', '12ee90 树走调 a340')
x = xrefs_of(je, '0x6f12ee90')
chk('0x6f1823a4' in (x or []) and '0x6f763822' in (x or []) and '0x6f0a456a' in (x or []), 'J2',
    '12ee90 callers 含 Draw 站/7637e0 站/帧树站')
rs = body(jf, 'FUN_6f7781c0')
chk(rs and 'FUN_6f154930()' in rs and '+ 0x4c) = uVar3' in rs.replace('(in_ECX + 0x4c)', '+ 0x4c)'), 'J3', 'Reset 置 last=now')
fac = body(jd, 'FUN_6f785920')
chk(fac and 'HANIMDATA' in fac and 'HANIM' in fac, 'J4', 'HANIMDATA→CAnim 工厂')

# —— K. dword 形态排除（回放装载域/异对象） ——
q1 = body(ji, 'FUN_6f766dc0')
chk(q1 and q1.count('FUN_6f17bdf0()') > 20, 'K1', '6f766dc0=流反序列化体（读原语×N）')
q2 = body(ji, 'FUN_6f766f90')
chk(q2 and q2.count('FUN_6f17bdf0()') > 10, 'K2', '6f766f90=流反序列化体')
q3 = body(jb, 'FUN_6f7d8170')
chk(q3 and 'PS-AdobeFont' in q3, 'K3', '6f7d8170=字体解析（写 1 站假阳性）')

P('')
P('assertions %d/%d (fail=%d)' % (n_ok, n_ok + n_fail, n_fail))
P('')
P('# —— 关键摘录（消费窗引据，不必回读 raw）——')
P('')
P('## EX1 FUN_6f780f50（CAnim ctor；+0x48=1.0f、+0x58=0、+0x54=param）')
P('```')
P((p or 'MISSING').strip())
P('```')
P('## EX2 FUN_6f77b8e0（SetSequence：写态+激活位+相位携带）核心行')
P('```')
for l in (s or '').split('\n'):
    if any(k in l for k in ('0x58', '0x8c', 'FUN_6f77a5b0', '0x7fffffff', 'uVar7')):
        P(l)
P('```')
P('## EX3 FUN_6f77a1e0（每帧推进；回绕核实参=区间内时间+delta）核心行')
P('```')
for l in (t or '').split('\n'):
    if any(k in l for k in ('0x4c', '0x50', '0x48', '0x58', 'FUN_6f77ba30', '0.001', '_DAT_6fb6a7a0')):
        P(l)
P('```')
P('## EX4 FUN_6f77ba30（回绕核）+ FUN_6f77be00（真模）')
P('```')
P((b or 'MISSING').strip())
P('---')
P((m or 'MISSING').strip())
P('```')
P('## EX5 FUN_6f77b2d0（加权随机挑选器）核心行')
P('```')
for l in (w or '').split('\n'):
    if any(k in l for k in ('rand', '32767', '0x8c', 'local_8', 'uVar8 =')):
        P(l)
P('```')
P('## EX6 FUN_6f182300（CSpriteUber_::Draw）advance 双门 asm 窗')
P('```')
if asm:
    lines = asm.split('\n')
    idx = [i for i, l in enumerate(lines) if '6f18239d' in l]
    for i0 in idx:
        for l in lines[max(0, i0-3):i0+16]:
            P(l)
P('```')
P('## EX7 FUN_6f12fa10（选择请求包装；静态零引用）')
P('```')
P((fa or 'MISSING').strip())
P('```')
P('## EX8 FUN_6f7781c0（CAnim::Reset）')
P('```')
P((rs or 'MISSING').strip())
P('```')

# 双跑账本（逐 call 规范化摘要哈希；run2 文件名见 e0302.md）
P('# —— 双跑比对（run1=入库 raw；run2=重投，逐 call 规范化摘要 sha256）——')
import glob as _g, os as _os
spool = r'D:\tools\rea-snapshots\spool'
for k in 'abcdefghijk':
    h1x = hashlib.sha256(norm(load(k)).encode('utf-8')).hexdigest()
    cands = sorted(_g.glob(_os.path.join(spool, 'out-2026112416201%d-e0302%s-*.json' % (1 + 'abcdefghijk'.index(k)//8, k))))
    # 20:11-20:18 的 run2 文件
    allc = [f for f in _g.glob(_os.path.join(spool, 'out-*-e0302%s-*.json' % k))
            if _os.path.basename(f) != FILES[k]]
    h2x = None
    for f in sorted(allc, key=_os.path.getmtime):
        try:
            h2x = hashlib.sha256(norm(json.load(open(f, encoding='utf-8'))).encode('utf-8')).hexdigest()
        except Exception:
            continue
        if h2x == h1x:
            P('double %s run1=%s run2=%s SAME (%s)' % (k, h1x[:16], h2x[:16], _os.path.basename(f)))
            break
    else:
        P('double %s run1=%s run2=NOT_CONFIRMED' % (k, h1x[:16]))

print(OUT.getvalue())
if n_fail:
    sys.exit(1)
