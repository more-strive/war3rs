#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""E-0100 E-0085 尾部收口探针（原拟 E-0097，让号顺延）：确定性解析 4 份 e97 raw，产出摘要并机读断言。

命名注记：本脚本与摘要随号改名 e97→e0100（E-0058 先例）；job/raw 文件名
（e97a-d）按 spool 互查纪律保留原前缀，投递配方见 evidence/jobs/job-e97*.json。。

零桥输入（事实复用来源，另行登记在摘要头部）：
- evidence/raw/out-20261111014819-e85c-attr-callee3-ls2n.json（COLRD 0x6f087fa0 体）
- evidence/raw/out-20261110142152-e82b-attr83-pxg4.json（COLRD 调用方 0x6f0880f0 体，E-0083 在库）
- evidence/raw/out-20261111014729-e85a-attr-callee1-ugih.json（fdc0/fbc0 体，E-0085 在库）
- evidence/raw/out-20261111014738-e85b-attr-callee2-aim1.json 与 e85c（七 ENUMTBL 体）
本刀新取证：evidence/raw/out-20261111033505-e97a-tail1-h0iv.json
           evidence/raw/out-20261111034104-e97b-tail2-h7ly.json
           evidence/raw/out-20261111034529-e97c-tail3-y1r5.json
           evidence/raw/out-20261111034754-e97d-tail4-dly7.json
用法：python -I probe_e0097_value_tail.py（仓库根运行）；输出 summaries/e0097-value-tail.txt
"""
import json, struct, sys, io, hashlib, os

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
os.chdir(REPO)
OUT = 'evidence/summaries/e0100-value-tail.txt'
buf = io.StringIO()
W = buf.write
fails = []

def check(name, cond, detail=''):
    tag = 'PASS' if cond else 'FAIL'
    if not cond:
        fails.append(name)
    W('[%s] %s%s\n' % (tag, name, (' :: ' + detail) if detail else ''))

def load(path):
    d = json.load(open(path, encoding='utf-8'))
    out = []
    for r in d.get('results', []):
        j = None
        for c in r.get('result', {}).get('content', []):
            try:
                j = json.loads(c['text']); break
            except Exception:
                pass
        out.append((r['call'], j))
    return out

def find_body(j, addr):
    found = []
    def walk(o):
        if isinstance(o, dict):
            if o.get('address') == addr and o.get('pseudocode'):
                found.append(o)
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)
    walk(j)
    return found[0]['pseudocode'].replace('\r\n', '\n') if found else None

def find_asm(j):
    nr = j.get('normalized_result')
    return nr if isinstance(nr, str) else json.dumps(nr, ensure_ascii=False)

# ---------- e97a ----------
a = load('evidence/raw/out-20261111033505-e97a-tail1-h0iv.json')
bodies = {}
tbl = {}
pool = None
short = None
for call, j in a:
    if call['tool'] == 'batch_decompile':
        for addr in ('0x6f07f910', '0x6f07fa50', '0x6f07fa80', '0x6f7712e0', '0x6f062180', '0x6f06ada0'):
            b = find_body(j, addr)
            if b:
                bodies[addr] = b
    elif call['tool'] == 'procedure_assembly':
        tbl['fbc0_asm'] = find_asm(j)
    elif call['tool'] == 'read_bytes':
        nr = j['normalized_result']
        tbl[int(nr['address'], 16)] = bytes.fromhex(nr['bytes_hex'])
pool = tbl.pop(0x6f957d00)
short = tbl.pop(0x6fbb9aa8)

check('e97a 六体全得', all(x in bodies for x in
      ('0x6f07f910', '0x6f07fa50', '0x6f07fa80', '0x6f7712e0', '0x6f062180', '0x6f06ada0')),
      ','.join(sorted(bodies)))
check('fbc0=取缓冲桩汇编', tbl['fbc0_asm'].strip() == '0x6f07fbc0: MOV EAX, 0x6fbb99a0\n0x6f07fbc5: RET',
      tbl['fbc0_asm'].strip().replace('\n', ' | '))

# 事实① RD_RAW 终局
f910 = bodies['0x6f07f910']
check('① f910: 0x100 独占 + fdc0/faa0 错误面',
      'if (param_1 == 0x100)' in f910 and 'FUN_6f07fdc0' in f910 and 'FUN_6f07faa0' in f910)
# ② fa50/fa80/6f7712e0
fa50 = bodies['0x6f07fa50']
check('② fa50: EOF 文面 + 解析态 |=1',
      'Unexpected end of file' in fa50 and 'in_ECX[2] = in_ECX[2] | 1' in fa50)
fa80 = bodies['0x6f07fa80']
check('② fa80 = fdc0+faa0 薄包装', 'FUN_6f07fdc0' in fa80 and 'FUN_6f07faa0' in fa80)
clamp = bodies['0x6f7712e0']
check('② 6f7712e0 = CRT 魔数转换体（0x433 + 精度路径 6f77147d）',
      '0x433' in clamp and 'FUN_6f77147d' in clamp)
# ⑦ 构造器/编排器
ctor = bodies['0x6f062180']
check('⑦ 0x60 语句对象构造器：+8 清零 + 语句对象 +0x24/+0x28',
      'in_ECX + 8) = 0' in ctor and 'in_ECX + 0x24) = 0' in ctor and 'in_ECX + 0x28) = 0' in ctor)
check('⑦ 0x6f06ada0 = IncludeFile 解析环（Storm279 + 词法器 + 语句派发）',
      'Ordinal_279' in bodies['0x6f06ada0'] and 'FUN_6f06d6d0' in bodies['0x6f06ada0']
      and 'FUN_6f0655a0' in bodies['0x6f06ada0'])

# 七表字节
def u32(b, off):
    return struct.unpack_from('<I', b, off)[0]
mfs = tbl[0x6f959c40]
pairs_mfs = [(u32(mfs, 4 + i * 8), u32(mfs, 8 + i * 8)) for i in range(3)]
check('⑤ MessageFrameStyle 表 {值,token} 3 对', pairs_mfs == [(0, 0x1a8), (1, 0x1a9), (2, 0x1aa)],
      repr(pairs_mfs))
jh = tbl[0x6fb661cc]
pairs_jh = [(u32(jh, 4 + i * 8), u32(jh, 8 + i * 8)) for i in range(3)]
check('⑤ FontJustificationH 表 {token,值} 3 对', pairs_jh == [(0x178, 0), (0x179, 1), (0x17a, 2)],
      repr(pairs_jh))
jv = None  # JustV 完整表在 e97b 补读（0x6fb661e8，24B），e97a 的 44B 只盖两对
li = tbl[0x6f959fb4]
pairs_li = [(u32(li, 4 + i * 8), u32(li, 8 + i * 8)) for i in range(2)]
check('⑤ ListBoxItem 特值表 {token,值}：0x198→-2/0x199→-1',
      pairs_li == [(0x198, 0xfffffffe), (0x199, 0xffffffff)], repr(pairs_li))
check('⑤ 短 token 表 DAT_6fbb9aa8 静态映像全零（512B，E-0071 同型）',
      len(short) == 512 and short == b'\x00' * 512)
pool_ok = pool.find(b'SIMPLECHECKBOX\x00') == 0x6f957e28 - 0x6f957d00
check('④ SIMPLECHECKBOX@0x6f957e28（fdc0 基址 B）', pool_ok)

# ---------- e97b ----------
b = load('evidence/raw/out-20261111034104-e97b-tail2-h7ly.json')
bodies2 = {}
xref_buf = None
slots_raw = None
name_tails = {}
for call, j in b:
    if call['tool'] == 'batch_decompile':
        for addr in ('0x6f0655a0', '0x6f0785b0'):
            x = find_body(j, addr)
            if x:
                bodies2[addr] = x
    elif call['tool'] == 'xrefs':
        nr = j.get('normalized_result')
        if isinstance(nr, list):
            if 'xref_buf' not in tbl:
                tbl['xref_buf'] = nr
                xref_buf = nr
    elif call['tool'] == 'read_bytes':
        nr = j['normalized_result']
        addr = int(nr['address'], 16)
        if addr == 0x6f958634:
            slots_raw = bytes.fromhex(nr['bytes_hex'])
        else:
            name_tails[addr] = bytes.fromhex(nr['bytes_hex'])
check('派发器/属性环体全得', sorted(bodies2) == ['0x6f0655a0', '0x6f0785b0'])
if 0x6fb661e8 in name_tails:
    jv = name_tails[0x6fb661e8]
    pairs_jv = [(u32(jv, i * 8), u32(jv, 4 + i * 8)) for i in range(3)]
    check('⑤ FontJustificationV 表 3 对（e97b 补齐第三对）',
          pairs_jv == [(0x175, 0), (0x176, 1), (0x177, 2)], repr(pairs_jv))
check('③ xrefs(DAT_6fbb99a0) = [0x6f07fbc0, 0x6f07fcd6]', tbl['xref_buf'] == ['0x6f07fbc0', '0x6f07fcd6'],
      repr(tbl['xref_buf']))

slots = []
for i in range(0, len(slots_raw), 8):
    tok = 0x100 + i // 8
    v, w = struct.unpack_from('<II', slots_raw, i)
    slots.append((tok, v, w))
check('④ 槽表 235 槽（0x100..0x1ea）', len(slots) == 235)
check('④ 槽表 {名指针, token+1}：0x100..0x1e9 全部 +1',
      all(w == t + 1 for t, v, w in slots if t <= 0x1e9))
check('④ 末槽 0x1ea 无 +1 位（+4 起为名字串池）', slots[-1][2] != 0x1eb)
check('④ 基址恒等式 B+tok*8+0xc@0x1ea = 字典尾', 0x6f957e28 + 0x1ea * 8 + 0xc == 0x6f958d84)

# ---------- e97c ----------
c = load('evidence/raw/out-20261111034529-e97c-tail3-y1r5.json')
fcd0 = None
asm880 = None
names_blob = None
for call, j in c:
    if call['tool'] == 'batch_decompile':
        fcd0 = find_body(j, '0x6f07fcd0')
    elif call['tool'] == 'procedure_assembly':
        asm880 = find_asm(j)
    elif call['tool'] == 'read_bytes':
        nr = j['normalized_result']
        names_blob = bytes.fromhex(nr['bytes_hex'])
check('③ fcd0 = Ordinal_501(DAT_6fbb99a0)（strncpy 族填缓存）',
      fcd0 is not None and 'Ordinal_501(&DAT_6fbb99a0)' in fcd0)
check('⑦ 0x6f0880f0 汇编：ECX=参数块指针（LEA ECX,[EBP-0xc]）且门控槽显式置 0',
      asm880 is not None and 'LEA ECX, [EBP + -0xc]' in asm880
      and 'MOV dword ptr [EBP + -0x4], 0x0' in asm880 and 'CALL 0x6f087fa0' in asm880)
strings = {}
i = 0
while i < len(names_blob):
    e = names_blob.find(b'\x00', i)
    if e < 0:
        e = len(names_blob)
    if e > i:
        strings[0x6f958d88 + i] = names_blob[i:e].decode('ascii', 'replace')
    i = e + 1

# ---------- e97d ----------
dd = load('evidence/raw/out-20261111034754-e97d-tail4-dly7.json')
xref_colrd = None
xref_fcd0 = None
tail2 = {}
for call, j in dd:
    if call['tool'] == 'xrefs':
        nr = j.get('normalized_result')
        if xref_colrd is None:
            xref_colrd = nr
        else:
            xref_fcd0 = nr
    elif call['tool'] == 'read_bytes':
        nr = j['normalized_result']
        tail2[int(nr['address'], 16)] = bytes.fromhex(nr['bytes_hex'])
check('⑦ xrefs(COLRD) 唯一调用点 0x6f088125', xref_colrd == ['0x6f088125'], repr(xref_colrd))
check('③ xrefs(fcd0) 唯一调用方 0x6f0669f4 ∈ 装载编排器 0x6f066980',
      xref_fcd0 == ['0x6f0669f4'], repr(xref_fcd0))
for addr, bts in tail2.items():
    i = 0
    while i < len(bts):
        e = bts.find(b'\x00', i)
        if e < 0:
            e = len(bts)
        if e > i:
            strings[addr + i] = bts[i:e].decode('ascii', 'replace')
        i = e + 1

rows = [(t, strings.get(v)) for t, v, w in slots]
resolved = sum(1 for t, n in rows if n)
check('⑥ token 名 235/235 全解析', resolved == 235, '%d/235' % resolved)

# ---------- 摘要 ----------
W('=' * 72 + '\n')
W('E-0097 FDF 值语义尾部收口（E-0085 未决①②③④⑤⑥⑦）— 机读摘要\n')
W('目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a\n')
W('零桥复用来源：e85a/fdc0+fbc0 体、e85b/c+ENUMTBL 体与 COLRD 体、e82b+COLRD 调用方体（见脚本头注）\n')
W('新取证：job-e97a..e97d 四批（地址/字节查询，零行为推断；批次见 evidence/jobs/）\n\n')
W('## ① RD_RAW 终局 FUN_6f07f910\n')
W('  (token==0x100) → 返回 *param_3（无类型约束原始值）；否则 TokenName(fdc0)+faa0 报错返 0。\n')
W('  语义：RD_RAW 仅接受整型字面量 token 0x100（与 E-0086 事实⑤ strtol→0x100 闭环）。\n\n')
W('## ② 闭包外层错误面与转换体\n')
W('  fa50 = EOF 错误面："Error (%s:%d): Unexpected end of file\\n"，置解析态 in_ECX[2]|=1。\n')
W('  fa80 = fdc0(名)+faa0(expected 文面) 薄包装（f860 不等分支出口）。\n')
W('  FUN_6f7712e0 = CRT 风格 float→int64 转换体（0x433 魔数移位、向零取整；不可达块=NaN/溢出\n')
W('  路径调 FUN_6f77147d）。ARGB 包式字节 = C 强转截断语义。\n\n')
W('## ③ ERRLIC 前缀链\n')
W('  DAT_6fbb99a0 = 当前文件名静态缓存。装载编排器 FUN_6f066980 @0x6f0669f4 经 FUN_6f07fcd0\n')
W('  （Ordinal_501 strncpy 族）每解析档填充一次；FUN_6f07fbc0 = 5 字节取桩（MOV EAX,0x6fbb99a0;\n')
W('  RET）；错误文 "(%s//%d)" 的 %s=缓存、%d=错误点行号（变参传入）。\n\n')
W('## ④⑤ token 名表与枚举表\n')
W('  fdc0: tok<0x100 → DAT_6fbb9aa8+tok*2（静态映像 512B 全零，运行时填充面未取证，E-0071 同型）；\n')
W('  tok>0x1ea 钳 0x1ea；否则 *(B+tok*8+0xc)，B=SIMPLECHECKBOX@0x6f957e28。\n')
W('  槽表 = E-0079 字典 0x6f958634 同址：0x100..0x1e9 共 234 槽 {名指针, token+1}（E-0079\n')
W('  「字典列值=token+1」成因：8B 槽第二字段即 token+1）；末槽 0x1ea 仅 {名指针}，+4 起为名字串池。\n')
W('  枚举表（值↔token，未中返回值见括号）：\n')
W('    0x6f0812d0 t5/MessageFrameStyle/0x1a6：{值,token} 3 对 0→0x1a8/1→0x1a9/2→0x1aa（未中 -1）\n')
W('    0x6f081900 t6/FontJustificationH/0x170：{token,值} 0x178→0/0x179→1/0x17a→2（未中 -1；索引→旗标 1/2/4 由 handler MASK_SET1 完成）\n')
W('    0x6f0819d0 t6/FontJustificationV/0x171：0x175→0/0x176→1/0x177→2（未中 -1；旗标 8/0x10/0x20 同上）\n')
W('    0x6f088c60 t16/ListBoxItem/0x197：0x198(ADDEND)→-2/0x199(ADDBEGINNING)→-1（未中 0）\n')
W('    0x6f08a1e0 t17/TextMode/0x1d3：NONE→0/TOOLTIPONLY→1/PERMANENT→2（名查表 Ordinal_508）\n')
W('    0x6f08a6e0 t18/HighlightAlphaMode/0x184：DISABLE→0/ALPHAKEY→1/BLEND→2/ADD→3/MODULATE→4/MODULATE2X→5\n')
W('      （六名全表；E-0085 Sprite AlphaMode 内联前四名同源，DAT_6f958078="ADD" 表级互证）\n')
W('    0x6f08a7a0 t18/HighlightType/0x182：OUTLINE→1/SHADE→2/FILETEXTURE→3\n\n')
W('## ⑥ 块域语句 token 定名（fdc0 槽表 235/235）\n')
W('    0x11d=AlphaMode 0x11e=Anchor 0x121..0x12e=Backdrop{Background,TileBackground,BackgroundInsets,\n')
W('    CornerFile,CornerFlags,CornerSize,BackgroundSize,LeftFile,TopFile,RightFile,BottomFile,HalfSides,\n')
W('    BlendAll,EdgeFile} 0x144=Color 0x163=File 0x1dc/0x1dd=UseTexture/UseString 0x1ea=Unknown\n')
W('    字面量伪 token：0x100=Literal Long 0x101=Literal Float 0x102=Literal String；运算符与关键字名\n')
W('    全表 235 行见文件尾 dump。\n\n')
W('## ⑦ COLRD 门控位 *(paramblock+8)&1\n')
W('  COLRD FUN_6f087fa0：读 R,G,B 浮点 + 探测非\',\'消费第 4 值（缺省 1.0f）→ 写 param_2 四元组；\n')
W('  ECX=调用方栈上参数块 {+0 EDX 入参, +4 栈参, +8 门控位}；门控置位→读值不写、返 0。\n')
W('  唯一调用点 0x6f088125（fnA 0x6f0880f0，SelectedColor 0x19e/FocusColor 0x19f 共体）：\n')
W('  LEA ECX,[EBP-0xc] + MOV dword ptr [EBP-0x4],0x0 —— 门控恒 0，抑制路径本构建不可达（防御位）。\n')
W('  语句对象构造器 0x6f062180（0x60B：+8 清零、三 RCString、+0x24 值/+0x28 名/+0x2c…/+0x30=0x3ccccccd）\n')
W('  与 IncludeFile 解析环 0x6f06ada0（Storm279 开档→词法器 6f06d6d0→语句派发 6f0655a0 循环）均无\n')
W('  +8 写——闭包 152 体 +1 处（FUN_6f051310 RCString 句柄本体）外零命中。\n\n')
W('## 未决留开\n')
W('  - E-0085 未决⑧：三套位掩码对象与 E-0053 拷贝集/RTTI 布局对齐（写码窗对齐作业，非取证）。\n')
W('  - DAT_6fbb9aa8 短 token 表运行时填充方（<0x100 域，本构建静态零）。\n\n')
W('## 断言结果：%d 项 FAIL\n' % len(fails))
if fails:
    for f in fails:
        W('  FAIL: %s\n' % f)
W('\n## token→名全表（235 行，tok name tok+1）\n')
for (t, v, w), (t2, n) in zip(slots, rows):
    W('0x%03x %s 0x%x\n' % (t, n if n else '<UNRESOLVED>', w))

text = buf.getvalue()
with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
    fh.write(text)
h = hashlib.sha256(text.encode('utf-8')).hexdigest()
print('summary written:', OUT)
print('sha256:', h)
print('FAILs:', fails if fails else 'none')
sys.exit(1 if fails else 0)
