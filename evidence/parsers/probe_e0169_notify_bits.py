#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0169_notify_bits.py——E-0169 F-NOTIF CControl 通知面残项探针（取证窗己，2026-11-12）。

消费：
  evidence/raw/out-20261112014413-e0169a-notify-apbv.json   11 体批解+槽67汇编+5 xrefs
  evidence/raw/out-20261112015450-e0169b-resolve-m0ag.json  94 resolve→65 含函数
  evidence/raw/out-20261112015556-e0169c-callers-zb6n.json  61 调用方含函数批解
  evidence/raw/out-20261112020010-e0169d-item-ctor-9i2h.json CListBoxItem ctor xrefs+域B清除器体
  evidence/raw/out-20261112020056-e0169e-item-hosts-bhl2.json 3 resolve
  evidence/raw/out-20261112020137-e0169f-rowbuild-eo16.json 2 体
零桥读档（库内既有 raw，subject 逐份核哈希）：
  out-20261110135508-e71a-slots6061-ux30.json   槽60/61 基体+CListBoxWar3 覆写（E-0074）
  out-20261111050458-e101a-eventsrc-mgft.json   槽66 基体+槽67 基体（E-0101）
  out-20261111084900-e108c-btnfam-ay3a.json     Button/TextButton/CheckBox 覆写体（E-0108）
  out-20261111084901-e108d-popupedit-yqlf.json  PopupMenu/EditBox 覆写体（E-0108）
本地零桥：Game.dll 活档 vtable 槽值直读 + 调用站立即数提取 + +0x224/+0x228 disp32 写站扫描。

产出：evidence/summaries/e0169-notify-bits.txt（自足）。双跑须同 sha256（无时间戳、UTF-8/LF）。
"""
import hashlib
import json
import os
import re
import struct
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
RAW = os.path.join(ROOT, 'evidence', 'raw')
SUMM = os.path.join(ROOT, 'evidence', 'summaries', 'e0169-notify-bits.txt')
GAME_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = 0
FAIL = 0
LOG = []


def chk(name, cond, extra=''):
    global PASS, FAIL
    if cond:
        PASS += 1
        LOG.append('[ok] ' + name + ((' :: ' + extra) if extra else ''))
    else:
        FAIL += 1
        LOG.append('[FAIL] ' + name + ((' :: ' + extra) if extra else ''))
        print('[FAIL]', name, extra)


# ── 本地 PE 直读 ─────────────────────────────────────────────
DATA = open(GAME, 'rb').read()
chk('Game.dll sha256 == e04d1716…', hashlib.sha256(DATA).hexdigest() == GAME_SHA)
PE = struct.unpack_from('<I', DATA, 0x3c)[0]
NSEC = struct.unpack_from('<H', DATA, PE + 6)[0]
OPT = struct.unpack_from('<H', DATA, PE + 20)[0]
IB = struct.unpack_from('<I', DATA, PE + 24 + 28)[0]
SECS = []
for i in range(NSEC):
    off = PE + 24 + OPT + i * 40
    nm = DATA[off:off + 8].rstrip(b'\0').decode()
    vsz, va, rsz, ro = struct.unpack_from('<IIII', DATA, off + 8)
    SECS.append((nm, va, vsz, ro, rsz))
TEXT = [s for s in SECS if s[0] == '.text'][0]


def va2off(va):
    rva = va - IB
    for nm, v, vsz, ro, rsz in SECS:
        if v <= rva < v + max(vsz, rsz):
            return ro + (rva - v)
    return None


def rd_dword(va):
    o = va2off(va)
    return struct.unpack_from('<I', DATA, o)[0] if o is not None else None


# ── vtable 槽值断言（活档直读） ───────────────────────────────
VTSLOTS = {
    ('CControl主', 0x6f95cbf4): {59: 0x6f0ad930, 60: 0x6f0befd0, 61: 0x6f0bf010,
                                 66: 0x6f0bf4f0, 67: 0x6f0a95f0},
    ('CControl次', 0x6f95cd08): {60: 0x6f0c0190, 66: 0x6f0bce10, 67: 0x6f0c0d90},
    ('CListBoxWar3主', 0x6f976390): {60: 0x6f298bb0, 61: 0x6f0bf010, 66: 0x6f0bf4f0,
                                     67: 0x6f0a95f0, 72: 0x6f28df10, 74: 0x6f28d830,
                                     85: 0x6f28d060, 86: 0x6f28be80, 87: 0x6f28be60,
                                     88: 0x6f28c0c0, 90: 0x6f2a0e80},
    ('CListBoxWar3次', 0x6f976510): {4: 0x6f0bce10, 60: 0x6f0befa0, 61: 0x6f09bb50,
                                     66: 0x6f09aa20, 67: 0x6f099a50},
    ('CGlueButtonWar3主', 0x6f975d40): {60: 0x6f0befd0, 66: 0x6f0aadd0},
    ('CGlueCheckBoxWar3主', 0x6f977a44): {60: 0x6f0befd0, 66: 0x6f0ac700},
    ('CGlueTextButtonWar3主', 0x6f975e7c): {60: 0x6f0b22d0, 66: 0x6f0b2480},
    ('CGluePopupMenuWar3主', 0x6f975fb8): {60: 0x6f0b3f20, 66: 0x6f0b4230},
    ('CGlueEditBoxWar3主', 0x6f9760f4): {60: 0x6f0afc90, 66: 0x6f0b0a70},
}
for (nm, vt), slots in VTSLOTS.items():
    for n, exp in slots.items():
        got = rd_dword(vt + 4 * n)
        chk('vt %s slot%d == 0x%x' % (nm, n, exp), got == exp, 'got %s' % (hex(got) if got else None))


# ── raw 加载与 subject 钉哈希 ─────────────────────────────────
RAWS = {
    'a': 'out-20261112014413-e0169a-notify-apbv.json',
    'b': 'out-20261112015450-e0169b-resolve-m0ag.json',
    'c': 'out-20261112015556-e0169c-callers-zb6n.json',
    'd': 'out-20261112020010-e0169d-item-ctor-9i2h.json',
    'e': 'out-20261112020056-e0169e-item-hosts-bhl2.json',
    'f': 'out-20261112020137-e0169f-rowbuild-eo16.json',
    'e71a': 'out-20261110135508-e71a-slots6061-ux30.json',
    'e101a': 'out-20261111050458-e101a-eventsrc-mgft.json',
    'e108c': 'out-20261111084900-e108c-btnfam-ay3a.json',
    'e108d': 'out-20261111084901-e108d-popupedit-yqlf.json',
}
DOC = {}
for k, fn in RAWS.items():
    p = os.path.join(RAW, fn)
    d = json.load(open(p, encoding='utf-8', errors='replace'))
    DOC[k] = d
    n = 0
    for r in d.get('results', []):
        sc = r.get('result', {}).get('structuredContent', {})
        if not isinstance(sc, dict):
            continue
        sub = sc.get('subject', {})
        if sub.get('digest', {}).get('sha256') != GAME_SHA:
            chk('raw %s result subject 钉 Game.dll' % k, False, json.dumps(sub)[:80])
        n += 1
    chk('raw %s loaded (%d results, subject 全钉)' % (k, n), n > 0)


def bodies(key):
    out = {}
    for r in DOC[key].get('results', []):
        sc = r.get('result', {}).get('structuredContent', {})
        nr = sc.get('normalized_result') if isinstance(sc, dict) else None
        if isinstance(nr, dict):
            for it in nr.get('items', []):
                if it.get('status') == 'ok' and it.get('pseudocode'):
                    out[it['address']] = it['pseudocode']
    return out


B_A = bodies('a')
B_C = bodies('c')
B_F = bodies('f')
chk('e0169a 11 体全 ok', len(B_A) == 11, 'got %d' % len(B_A))
chk('e0169c 61 体全 ok', len(B_C) == 61, 'got %d' % len(B_C))
chk('e0169f 2 体全 ok', len(B_F) == 2, 'got %d' % len(B_F))


def asm_of(key, want):
    for r in DOC[key].get('results', []):
        if r['call'].get('args', {}).get('procedure') == want and r['call']['tool'] == 'procedure_assembly':
            return r['result']['structuredContent']['normalized_result']
    return None


def pseudo_of(key, want):
    for r in DOC[key].get('results', []):
        if r['call'].get('args', {}).get('procedure') == want and r['call']['tool'] == 'procedure_pseudo_code':
            nr = r['result']['structuredContent']['normalized_result']
            return nr.get('pseudocode') if isinstance(nr, dict) else str(nr)
    return None


def xrefs_of(key, want):
    for r in DOC[key].get('results', []):
        if r['call'].get('tool') == 'xrefs' and r['call']['args'].get('address') == want:
            return r['result']['structuredContent']['normalized_result']
    return None


# ── 事实① 槽67 基体汇编：双分支立即数均为 1 ──────────────────
A67 = asm_of('a', '0x6f0a95f0')
chk('槽67 基体汇编在档', isinstance(A67, str))
if A67:
    chk('槽67 param!=0 → MOV [EBP+8],1; JMP 0x6f0be2d0', 'MOV dword ptr [EBP + 0x8], 0x1' in A67 and 'JMP 0x6f0be2d0' in A67)
    chk('槽67 param==0 → JMP 0x6f0bf2f0（同置 1）', A67.count('0x1\n') >= 1 and 'JMP 0x6f0bf2f0' in A67 and A67.count('MOV dword ptr [EBP + 0x8], 0x1') == 2)

# ── 事实② 四原语公式（setter/clearer×域A/域B + 双谓词） ─────
P_BF2F0 = B_A.get('0x6f0bf2f0', '')
chk('FUN_6f0bf2f0=域A清除器：in_ECX[0x75]/[0x76] + ~param_1 + vt+0xf0',
    'in_ECX[0x75]' in P_BF2F0 and 'in_ECX[0x76]' in P_BF2F0 and '~param_1' in P_BF2F0 and '0xf0' in P_BF2F0)
P_BF320 = pseudo_of('d', '0x6f0bf320') or ''
chk('FUN_6f0bf320=域B清除器：in_ECX[0x73]/[0x74] + ~param_1 + vt+0xf4',
    'in_ECX[0x73]' in P_BF320 and 'in_ECX[0x74]' in P_BF320 and '~param_1' in P_BF320 and '0xf4' in P_BF320)
P_BE380 = B_A.get('0x6f0be380', '')
chk('FUN_6f0be380=域B谓词：(+0x1cc & p)==p（e0163「写传播」勘误）',
    '0x1cc' in P_BE380 and ') == param_1' in P_BE380)
P_BE4F0 = B_A.get('0x6f0be4f0', '')
chk('FUN_6f0be4f0=槽60 中段：FUN_6f0566d0(0x40090068) 查观察者→DAT_6fb664c4→vt+0x10 fire',
    '0x40090068' in P_BE4F0 and 'DAT_6fb664c4' in P_BE4F0 and '0x10' in P_BE4F0)

# ── 事实③ 次表=CSimpleTexture 接口 ───────────────────────────
P_C0090 = B_A.get('0x6f0c0090', '')
chk('FUN_6f0c0090=SetTexture：释旧(+0x84)→Ordinal_507 intern("CSimpleRender.cpp",0x77)→+0x84/+0x88',
    'CSimpleRender.cpp' in P_C0090 and '0x84' in P_C0090 and '0x88' in P_C0090 and 'Ordinal_507' in P_C0090 and 'Ordinal_403' in P_C0090)
P_BFEA0 = B_C.get('0x6f0bfea0', '')
chk('FUN_6f0bfea0=CSimpleTexture 析构（vftable 名直证）+FUN_6f0c0090(0,this+0x88)',
    'CSimpleTexture::vftable' in P_BFEA0 and 'FUN_6f0c0090' in P_BFEA0)
P_C0190 = bodies('e71a').get('0x6f0c0190', '')
chk('次表槽60 FUN_6f0c0190 体在档（e71a 读档引用）', 'FUN_6f0c0090' in P_C0190)
P_96610 = B_C.get('0x6f096610', '')
chk('FUN_6f096610=SetupFrame.cpp:0x63f 装配体消费 FUN_6f0c0090(name,param)',
    'SetupFrame.cpp' in P_96610 and '0x63f' in P_96610 and 'FUN_6f0c0090' in P_96610)

# ── 事实④ +0x224/+0x228 行帧数组构造侧 ───────────────────────
P_CTOR = B_C.get('0x6f288a90', '')
chk('FUN_6f288a90=CListBoxWar3 ctor：CListBoxWar3::vftable+次表、+0x1e8/+0x1ec 哨兵、[0x89]/[0x8a] 清零、[0x8c]=0x3ca3d70a',
    'CListBoxWar3::vftable' in P_CTOR and 'in_ECX[0x89] = 0' in P_CTOR and 'in_ECX[0x8a] = 0' in P_CTOR and '0x3ca3d70a' in P_CTOR)
P_LAYOUT = B_C.get('0x6f28df10', '')
chk('FUN_6f28df10=槽72 行帧数组（重）构建：in_ECX[0x89] 计数/[0x8a] 数组、FUN_6f29c320 扩容、vt+0x128 工厂、vt+0xd0 显/vt+0xd8 卸、[0x84]=1',
    'in_ECX[0x89]' in P_LAYOUT and 'in_ECX[0x8a]' in P_LAYOUT and 'FUN_6f29c320' in P_LAYOUT
    and '0x128' in P_LAYOUT and '0xd8' in P_LAYOUT and 'in_ECX[0x84] = 1' in P_LAYOUT)
P_LBI = B_C.get('0x6f0ac870', '')
chk('FUN_6f0ac870=CListBoxItem ctor（vftable 名直证）+FUN_6f0be300(0x111)',
    'CListBoxItem::vftable' in P_LBI and 'FUN_6f0be300(0x111)' in P_LBI)
XD_ITEM = xrefs_of('d', '0x6f0ac870')
chk('CListBoxItem ctor xrefs=3 {0x6f08eb56,0x6f0ad29a,0x6f0b2fc4}', sorted(XD_ITEM) == ['0x6f08eb56', '0x6f0ad29a', '0x6f0b2fc4'])
P_FACTORY = B_F.get('0x6f08eb00', '')
chk('FUN_6f08eb00=FrameDef.cpp:0x4b LISTBOXITEM 工厂（0x250B→CListBoxItem ctor）',
    'FrameDef.cpp' in P_FACTORY and '0x4b' in P_FACTORY and 'FUN_6f0ac870' in P_FACTORY)
P_MENUADD = B_F.get('0x6f0b2f70', '')
chk('FUN_6f0b2f70=CMenu.cpp:0x34 AddItem（0x250B→CListBoxItem ctor→FUN_6f0b3000）',
    'CMenu.cpp' in P_MENUADD and '0x34' in P_MENUADD and 'FUN_6f0ac870' in P_MENUADD)
P_CLBINS = B_C.get('0x6f0ad240', '')
chk('FUN_6f0ad240=CListBox.cpp:0x6b InsertItem（他族数组对 +0x1e8 计数/+0x1ec 数组/+0x1e4 容量/+0x1f0 页、0x400e0064/65 双注册）',
    'CListBox.cpp' in P_CLBINS and 'FUN_6f0ac870' in P_CLBINS and '0x400e0064' in P_CLBINS and '0x400e0065' in P_CLBINS
    and '0x1e8' in P_CLBINS and '0x1ec' in P_CLBINS)

# ── 事实⑤ 域A 位语义锚（写侧） ───────────────────────────────
P_95350 = B_C.get('0x6f095350', '')
chk('FUN_6f095350=SetVisible(v,prop)：谓词 0x20→set/clear 0x20（域A bit5=可见位）',
    'FUN_6f0be360(0x20)' in P_95350 and 'FUN_6f0be2d0(0x20)' in P_95350 and 'FUN_6f0bf2f0(0x20)' in P_95350)
P_BEAC0 = B_C.get('0x6f0beac0', '')
P_BEB10 = B_C.get('0x6f0beb10', '')
chk('FUN_6f0beac0=MouseEnter：set 域A 0x10 + fire 0x40090066 载荷1', 'FUN_6f0be2d0(0x10)' in P_BEAC0 and '0x40090066' in P_BEAC0 and '_DAT_6fb664fc = 1' in P_BEAC0)
chk('FUN_6f0beb10=MouseLeave：clear 域A 0x10 + fire 0x40090066 载荷0', 'FUN_6f0bf2f0(0x10)' in P_BEB10 and '0x40090066' in P_BEB10 and '_DAT_6fb664fc = 0' in P_BEB10)
P_BEC20 = B_C.get('0x6f0bec20', '')
chk('FUN_6f0bec20=命中/按下：域B(8)/域B(0x80)/域A(1)/域A(2) 门 → set 域A(4)（按下位）',
    'FUN_6f0be380(8)' in P_BEC20 and 'FUN_6f0be380(0x80)' in P_BEC20 and 'FUN_6f0be360(1)' in P_BEC20 and 'FUN_6f0be2d0(4)' in P_BEC20)
P_BEDF0 = B_C.get('0x6f0bedf0', '')
chk('FUN_6f0bedf0=抬起/点击链：clear 域A(8)/(4)→高亮(0x10)+焦点(1)→vt+0xec(槽59)→FUN_6f0be3a0',
    'FUN_6f0bf2f0(8)' in P_BEDF0 and 'FUN_6f0bf2f0(4)' in P_BEDF0 and 'FUN_6f0be360(0x10)' in P_BEDF0 and '0xec' in P_BEDF0 and 'FUN_6f0be3a0' in P_BEDF0)
P_BF060 = B_C.get('0x6f0bf060', '')
chk('FUN_6f0bf060=观察者挂接器：param 对→set 域B(8)+vt[2](0x40090067)；摘→FUN_6f056e00(0x40090067)→无观察者 clear 域B(8)',
    'FUN_6f0be300(8)' in P_BF060 and '0x40090067' in P_BF060 and 'FUN_6f0bf320(8)' in P_BF060 and 'FUN_6f056e00' in P_BF060)
for a, tag, filetag in (('0x6f0aae90', 'CSlider', 'CSlider.cpp'), ('0x6f0ab630', 'CScrollBar', 'CScrollBar.cpp'),
                        ('0x6f0b12e0', 'CRadioGroup', '')):
    p = B_C.get(a, '')
    ok = ('%s::vftable' % tag) in p and (not filetag or filetag in p)
    chk('FUN_%s ctor=%s（vftable+域B 初始位）' % (a[2:], tag), ok)

# ── 事实⑥ 域B 位锚（ctor/装配初始位 + 装配链 FDF 旗标→域位） ──
P_93E40 = B_C.get('0x6f093e40', '')
chk('FUN_6f093e40=装配链：FDF 旗标字(+0x18c)&0x200/0x400 → 域B 0x200/0x400 条件置/清（FUN_6f0bf320 域B 清除器消费直证）',
    '0x18c' in P_93E40 and 'FUN_6f0bf320(0x200)' in P_93E40 and 'FUN_6f0be300(0x200)' in P_93E40 and 'FUN_6f0bf320(0x400)' in P_93E40)
P_93730 = B_C.get('0x6f093730', '')
chk('FUN_6f093730=装配链：FDF 旗标字(+0x190) 非零→set 域A(0x20)（E-0085 TextFrame +0x190 面接线）',
    '400' in P_93730 and 'FUN_6f0be2d0(0x20)' in P_93730)
P_AE140A = asm_of('d', '0x6f0ae140')
chk('FUN_6f0ae140=域A bit1 公共包装（双分支立即数 2，槽67 bit0 版的同构件）',
    isinstance(A67, str) and A67.count('MOV dword ptr [EBP + 0x8], 0x1') == 2 and
    P_AE140A.count('MOV dword ptr [EBP + 0x8], 0x2') == 2 and 'JMP 0x6f0be2d0' in P_AE140A and 'JMP 0x6f0bf2f0' in P_AE140A)

# ── 调用站立即数全量提取（零桥） ─────────────────────────────
XR = {}
for tgt in ('0x6f0be2d0', '0x6f0be300', '0x6f0be380', '0x6f0bf2f0', '0x6f0c0090'):
    lst = xrefs_of('a', tgt)
    chk('xrefs %s 在档 n=%d' % (tgt, len(lst)), isinstance(lst, list) and len(lst) > 0)
    XR[tgt] = [int(x, 16) for x in lst]
chk('xrefs 规模 97/225/25/97/3', [len(XR[t]) for t in ('0x6f0be2d0', '0x6f0be300', '0x6f0be380', '0x6f0bf2f0', '0x6f0c0090')] == [97, 225, 25, 97, 3])


def is_ecxload(b):
    if not b:
        return True
    if len(b) == 2 and b[0] == 0x8b and 0xc4 <= b[1] <= 0xcf:
        return True
    if len(b) == 3 and b[0] in (0x8b, 0x8d) and b[1] in (0x4e, 0x8e, 0x0e, 0x4d, 0x8d, 0x0d):
        return True
    if len(b) == 6 and b[0] in (0x8b, 0x8d) and b[1] in (0x8e, 0x8d, 0x0e):
        return True
    return False


def imm_at(site):
    o = va2off(site)
    if o is None:
        return None, 'nomap'
    pre = DATA[o - 24:o]
    n = len(pre)
    for i in range(n - 1, max(n - 13, -1), -1):
        if pre[i] == 0x6a and i + 2 <= n:
            if is_ecxload(pre[i + 2:]):
                return struct.unpack('<b', pre[i + 1:i + 2])[0], 'push8'
        if pre[i] == 0x68 and i + 5 <= n:
            if is_ecxload(pre[i + 5:]):
                return struct.unpack('<I', pre[i + 1:i + 5])[0], 'push32'
    for i in range(n - 8, -1, -1):
        if pre[i] == 0xc7 and pre[i + 1] == 0x45 and pre[i + 2] == 0x08:
            return struct.unpack('<I', pre[i + 3:i + 7])[0], 'movEbp8'
    return None, 'late'


HIST = defaultdict(list)
LATE = defaultdict(list)
for tgt, sites in XR.items():
    for s in sites:
        v, how = imm_at(s)
        if v is None:
            LATE[tgt].append(s)
        else:
            HIST[(tgt, v)].append(s)
chk('域A set 位值域 {1,2,4,8,0x10,0x20,0x40}', sorted(set(v for (t, v) in HIST if t == '0x6f0be2d0')) == [1, 2, 4, 8, 0x10, 0x20, 0x40])
chk('域B set 位值域 {0,2,4,8,0x20,0x60,0x80,0x111,0x200,0x202,0x400}',
    sorted(set(v for (t, v) in HIST if t == '0x6f0be300')) == [0, 2, 4, 8, 0x20, 0x60, 0x80, 0x111, 0x200, 0x202, 0x400])
chk('域A clear 位值域 {1,2,4,8,0x10,0x20}', sorted(set(v for (t, v) in HIST if t == '0x6f0bf2f0')) == [1, 2, 4, 8, 0x10, 0x20])
chk('域B 谓词 位值域 {1,0x10,0x20,0x40,0x80,0x100,0x200}', sorted(set(v for (t, v) in HIST if t == '0x6f0be380')) == [1, 0x10, 0x20, 0x40, 0x80, 0x100, 0x200])
chk('域A bit5(0x20) 写侧占绝对多数（set≥80/clear≥82）',
    len(HIST[('0x6f0be2d0', 0x20)]) >= 80 and len(HIST[('0x6f0bf2f0', 0x20)]) >= 82)
chk('域B bit7(0x80) 写侧最多（≥130）', len(HIST[('0x6f0be300', 0x80)]) >= 130)
chk('late 站如实记（不构成位证据）：2d0=4/300=67/380=12/bf2f0=3/c0090=1',
    [len(LATE[t]) for t in ('0x6f0be2d0', '0x6f0be300', '0x6f0be380', '0x6f0bf2f0', '0x6f0c0090')] == [4, 67, 12, 3, 1])

# ── 消费侧：覆写体 delta 位测试（读档 e108c/e108d/e71a/e101a） ──
E71 = bodies('e71a')
E101 = bodies('e101a')
chk('e71a 槽60 基体 delta&1 焦点门', '(param_1 & 1)' in E71.get('0x6f0befd0', ''))
chk('e71a CListBoxWar3 覆写 delta&1→+0x224/+0x228 遍历 vt+0x10c', '0x224' in E71.get('0x6f298bb0', '') and '0x228' in E71.get('0x6f298bb0', '') and '0x10c' in E71.get('0x6f298bb0', ''))
chk('e101a 槽66 基体在档（FUN_6f0bf4f0）', 'FUN_6f0be380' in E101.get('0x6f0bf4f0', ''))
E108 = dict(bodies('e108c'))
E108.update(bodies('e108d'))
CONS = {}
for a in ('0x6f0b22d0', '0x6f0b3f20', '0x6f0afc90', '0x6f0aadd0', '0x6f0ac700', '0x6f0b2480', '0x6f0b4230', '0x6f0b0a70'):
    p = E108.get(a, '')
    tests = sorted(set(re.findall(r'param_1 & (0x[0-9a-f]+|\d+)', p)))
    preds = sorted(set(re.findall(r'FUN_6f0(?:be360|be380)\((0x[0-9a-f]+|\d+)\)', p)))
    CONS[a] = (tests, preds)
chk('TextButton 槽60 测 delta&4；EditBox 槽60 测 delta&0x40',
    CONS['0x6f0b22d0'][0] == ['4'] and CONS['0x6f0afc90'][0] == ['0x40'])
chk('Button 槽66 谓词 {1,2,4,0x10,0x200}；CheckBox 槽66 谓词 {1,2,4,0x20}',
    CONS['0x6f0aadd0'][1] == ['0x10', '0x200', '1', '2', '4'] and CONS['0x6f0ac700'][1] == ['0x20', '1', '2', '4'])

# ── +0x224/+0x228 disp32 写站扫描（构造侧定位，零桥） ────────
GM = {0x86, 0x87, 0x8e, 0x8f, 0x96, 0x97, 0x9e, 0x9f, 0xa6, 0xa7, 0xae, 0xaf, 0xb6, 0xb7, 0xbe, 0xbf}
GO = {0x89, 0x8b, 0x8d, 0x39, 0x3b, 0x01, 0x03, 0x29, 0x2b, 0x0b, 0x33, 0x85, 0xff, 0xc7, 0x8a, 0x88, 0x80, 0x83, 0x81, 0xc6, 0xf6, 0xfe, 0xf7, 0x69, 0x6b}
W224 = []
W228 = []
tlo, thi = TEXT[3], TEXT[3] + TEXT[4]
for disp, sink in ((0x224, W224), (0x228, W228)):
    pat = struct.pack('<I', disp)
    i = tlo
    while True:
        i = DATA.find(pat, i, thi)
        if i < 0:
            break
        if DATA[i - 1] in GM and DATA[i - 2] in GO:
            va = IB + TEXT[1] + (i - tlo)
            sink.append((va, DATA[i - 2], DATA[i - 1]))
        i += 1
CTOR_SITES_224 = [v for v, _, _ in W224 if 0x6f288a90 <= v < 0x6f288d00]
CTOR_SITES_228 = [v for v, _, _ in W228 if 0x6f288a90 <= v < 0x6f288d00]
chk('CListBoxWar3 ctor 区内 +0x224/+0x228 写站在档（零初始化）', CTOR_SITES_224 and CTOR_SITES_228,
    '%s / %s' % ([hex(x) for x in CTOR_SITES_224], [hex(x) for x in CTOR_SITES_228]))
chk('槽72 FUN_6f28df10 区内 +0x228 读站在档', any(0x6f28df10 <= v < 0x6f28e700 for v, _, _ in W228))
# e0163 槽73 记值复核（本刀活档直读 0x6f291980）
chk('CListBoxWar3 槽73 活档=0x6f291980（e0163 记 0x6f2919a0——勘误候选归待编排回填）', rd_dword(0x6f976390 + 4 * 73) == 0x6f291980)
chk('CListBoxWar3 槽68/76/77/78 与 e0163 同值互证', all(
    rd_dword(0x6f976390 + 4 * n) == v for n, v in ((68, 0x6f298740), (76, 0x6f28ec50), (77, 0x6f29c7e0), (78, 0x6f29c840))))

# ── 摘要产出（自足） ─────────────────────────────────────────
def fmt_sites(lst, n=6):
    return ','.join(hex(x) for x in sorted(lst)[:n]) + ('…(n=%d)' % len(lst) if len(lst) > n else '')


lines = []
W = lines.append
W('# E-0169 F-NOTIF CControl 通知面残项：域A/域B 逐位语义 + 次表薄件 + +0x224/+0x228 构造侧 + 槽67 语义（摘要自足版')
W('# 探针 probe_e0169_notify_bits.py；断言 %d 过 %d 挂）' % (PASS + FAIL, FAIL))
W('')
W('目标：Game.dll sha256 %s（6 份新 raw subject 逐份钉哈希 + 探针内置门）。' % GAME_SHA)
W('投递：job-e0169a/b/c/d/e/f（a=11体+槽67汇编+5xrefs；b=94 resolve→65 含函数；c=61 体；d=xrefs+3 体+汇编；e=3 resolve；f=2 体）。')
W('读档引用（不重证）：e71a（E-0074 槽60/61 六体）、e101a（E-0101 槽66/67 基体）、e108c/e108d（E-0108 覆写体）、E-0163（槽68/73/76/77/78、FUN_6f0be360 谓词、e70c raw）、')
W('fdf::fields MASK_FACES[17]/MASK_SETTERS[58]（E-0085 事实④/E-0100 事实②——FDF 旗标字产品面，见事实⑥）。')
W('')
W('## 1. 四原语定案（域A/域B 双字对 + 槽60/61 尾跳）')
W('')
W('布局：+0x1cc 域B当前 / +0x1d0 域B粘滞 / +0x1d4 域A当前 / +0x1d8 域A粘滞（in_ECX[0x73]/[0x74]/[0x75]/[0x76]，FUN_6f0bf320/FUN_6f0bf2f0 体直证）。')
W('')
W('```')
W('域A set    FUN_6f0be2d0(p): new = (+0x1d4 | +0x1d8 | p) → +0x1d4；变则尾跳 vt[60]（delta=new^old）（E-0074 零桥汇编，本刀位表消费）')
W('域A clear  FUN_6f0bf2f0(p): new = (~p & +0x1d4 | +0x1d8) → +0x1d4；变则尾跳 vt[60]        ← e0169a 体')
W('域B set    FUN_6f0be300(p): 同形作用于 +0x1cc/+0x1d0；变则尾跳 vt[61]                      （E-0074 + 本刀）')
W('域B clear  FUN_6f0bf320(p): new = (~p & +0x1cc | +0x1d0) → +0x1cc；变则尾跳 vt[61]        ← e0169d 体（新锚）')
W('域A 谓词   FUN_6f0be360(p): ((+0x1d4 & p) == p)                                            （E-0163 e70c 体，引用）')
W('域B 谓词   FUN_6f0be380(p): ((+0x1cc & p) == p)                                            ← e0169a 体（e0163「写传播」勘误：实为读谓词）')
W('```')
W('')
W('粘滞字（+0x1d0/+0x1d8）在 set/clear 两路恒被 OR 回——被粘滞位置位后不可经 clear 途径摘除（粘滞位写入方未取证，沿留）。')
W('')
W('## 2. 槽60 基体中段 FUN_6f0be4f0（新锚）：类别键 0x40090068 fire')
W('')
W('```')
W('FUN_6f0be4f0():  iVar1 = FUN_6f0566d0(0x40090068);   // 观察者表查询（E-0133 walk 前置查询体同族）')
W('                  if (iVar1 != 0) { DAT_6fb664c4 = 0x40090068; }')
W('                  this->vt[4](&PTR_vftable_6fb664bc); // 槽4 fire（E-0101/E-0102 fire 链）')
W('```')
W('静态事件件族：6fb664bc(键 0x40090068)/6fb664ec(键 0x40090066，载荷 _DAT_6fb664fc=1/0)。槽60 通知链 = 焦点位处理 → 0x40090068 fire → 尾跳槽66。')
W('')
W('## 3. 域A 位表（+0x1d4，写侧全库立即数普查 97 set 站 + 97 clear 站）')
W('')
W('| 位 | 写侧 n(set/clear) | 语义锚（含函数体证据） |')
W('|---|---|---|')
W('| bit0 1 | 3/2 + 槽67 基体 | 焦点位（E-0074 三线钉死）；槽67 基体 FUN_6f0a95f0=bit0 公共包装：param≠0→FUN_6f0be2d0(1)/param=0→FUN_6f0bf2f0(1)（汇编立即数直证，双分支同置 1）——**槽67 语义名=焦点位传播器**（父焦点态→子项 set/clear bit0） |')
W('| bit1 2 | 6/5 | active/激活显示态：FUN_6f0bec00/10=set/clear(2) 微件对；FUN_6f0ae140=bit1 公共包装（汇编双分支立即数 2）；鼠标按下获焦路径 set（FUN_6f0bec20）；失活体 FUN_6f0beba0 clear |')
W('| bit2 4 | 1/2 | 按下（pressed）位：FUN_6f0bec20 命中路径 set(4)、FUN_6f0bedf0 抬起 clear(4)；TextButton 槽60 测 delta&4（消费侧） |')
W('| bit3 8 | 1/1 | 按住跟踪（armed）位：FUN_6f0bedb0 命中门=域B(8)∧域A(8)；FUN_6f0bedf0 抬起 clear(8) |')
W('| bit4 0x10 | 1/1 | 高亮/鼠标悬停位：FUN_6f0beac0=MouseEnter（set 0x10+fire 0x40090066 载荷1+FUN_6f09b830 光标/背景子件 52/53 显示）；FUN_6f0beb10=MouseLeave（clear+载荷0） |')
W('| bit5 0x20 | 80/82 | **可见位**：FUN_6f095350=SetVisible(v,prop)（谓词→set/clear 0x20）；FUN_6f093730 装配链 FDF 旗标字 +0x190 非零→set 0x20；EditBox 槽60 测 delta&0x40 相邻位族（见域B） |')
W('| bit6 0x40 | 1/0 | EditBox 带内部位：FUN_6f0b0660 set(0x40)（0x6f0b0xxx=CEditBox 成员带） |')
W('| bit7+ | 0 | 无写站（粘滞字路径未取证） |')
W('')
W('late 站（立即数不可及，不构成位证据）：2d0×4 {0x6f0b2418(TextButton 槽60 内),0x6f0bde98,0x6f3b9c6e,0x6f3b9c8b}；bf2f0×3。')
W('')
W('## 4. 域B 位表（+0x1cc，写侧 225 set 站；clear 走 FUN_6f0bf320，写站含于 set 站普查中的成对函数）')
W('')
W('| 位 | 写侧 n | 语义锚 |')
W('|---|---|---|')
W('| bit0 0 | 1 | FUN_6f0bddc0(CButtonFrame 基 ctor 带) push 0（无变化不通知，构造期触达） |')
W('| bit1 2 | 5 | CScrollBar ctor 初始位（FUN_6f0ab630 set(2)/(4)/(0x80)）；FUN_6f0ab6ee/0x6f0ab785 成对（条件置） |')
W('| bit2 4 | 6 | 同上 CScrollBar 族；0x6f0ab6fb/0x6f0ab792 成对 |')
W('| bit3 8 | 1 | 观察者挂接位：FUN_6f0bf060 挂 0x40090067 观察者 set(8)/摘尽 clear(8)（vt[2] 注册三参 E-0101 机制） |')
W('| bit4 0x10 | （clear 侧） | FUN_6f0ad240(CListBox InsertItem)/FUN_6f0b2f70(CMenu AddItem)→FUN_6f0b3000 clear(0x10)+set(0x200)——行插入态门 |')
W('| bit5 0x20 | 3 | FUN_6f092c50 装配体 this+0x170 非零→set(0x20)（E-0101 槽66 0x20→卸载 +0x1bc/+0x1c0 消费位） |')
W('| bit5+6 0x60 | 1 | FUN_6f293890（0x6f293 带组合位） |')
W('| bit7 0x80 | 133 | **模态/锁定位**：FUN_6f0bec20/0x6f0beed0 焦点获取阻断门（域B(0x80) 置位则不抢焦点）；CSlider/CScrollBar ctor 初始位；全域阻断消费（谓词 4 站） |')
W('| bit8 0x100 | （谓词侧 2 站） | FUN_6f0acd20（CListBoxItem 带谓词）+0x6f0b3f80/0x6f0b41a0（PopupMenu 带）——写站未及（late/组合位） |')
W('| bit9 0x200 | 5 | 装配链位：FUN_6f093e40 FDF 旗标字(+0x18c)&0x200 条件 set/clear；CRadioGroup ctor/CListBox InsertItem set(0x200) |')
W('| bit10 0x400 | 1 | FUN_6f093e40 FDF 旗标字(+0x18c)&0x400 条件 set/clear；FUN_6f095170 公共包装（param→set/clear(0x400)） |')
W('| 组合 0x111 | 1 | CListBoxItem ctor（FUN_6f0ac870）初始位 {0,4,8} |')
W('| 组合 0x202 | 1 | CSlider ctor 初始位 {1,9} |')
W('')
W('域B 谓词消费（FUN_6f0be380 25 站）：{1}×2、{0x10}、{0x20}（槽66 基体内）、{0x40}（槽66 基体内）、{0x80}×4、{0x100}×2、{0x200}×4（含 FUN_6f0b1d40/0x6f0b4800 滚动带）。')
W('late 站：300×67（大装配体多路复用）、380×12。全部站表见本档详情档；含函数 65 体落 e0169c raw。')
W('')
W('## 5. 消费侧位测试（覆写体，读档 e71a/e101a/e108c/e108d）')
W('')
W('| 体 | delta 位测 | 谓词消费 |')
W('|---|---|---|')
W('| 槽60 基体 FUN_6f0befd0 | &1 | 域A(1)（FUN_6f0be360） |')
W('| CListBoxWar3 槽60 FUN_6f298bb0 | &1 | —（+0x224/+0x228 遍历 vt[67]） |')
W('| TextButton 槽60 0x6f0b22d0 | &4 | 域A {1,2,4} |')
W('| PopupMenu 槽60 0x6f0b3f20 | — | 域A {1} |')
W('| EditBox 槽60 0x6f0afc90 | &0x40 | 域A {1,0x20}、域B {0x40} |')
W('| 槽66 基体 FUN_6f0bf4f0 | — | 域B {0x10,0x40,0x20}（E-0101 可见性传播三支，引用） |')
W('| Button 槽66 0x6f0aadd0 | — | 域A {1,2,4,0x10}、域B {0x200} |')
W('| CheckBox 槽66 0x6f0ac700 | — | 域A {1,2,4,0x20} |')
W('| PopupMenu 槽66 0x6f0b4230 | — | 域A {1} |')
W('| EditBox 槽66 0x6f0b0a70 | — | 域A {2,0x20} |')
W('| 槽61 基体 FUN_6f0bf010 | — | 纯转发槽66（E-0074） |')
W('')
W('**槽66/67 重绘/脏标嫌疑终裁**：槽66 基体=可见性传播（E-0101 定案）；控件族槽66 覆写=状态位驱动的重布局/重绘反应面（Button 谓词 1/2/4/0x10/0x200=焦点/激活/按下/高亮/装配位驱动重绘；EditBox=文本布局/滚动 E-0108）；槽67 基体=焦点位传播器（本刀）。')
W('"重绘/脏标"非独立槽语义——反应面挂接在槽66 覆写上，脏标本体为 CListBoxWar3+0x210（E-0163 槽68/本刀槽90 SetData/槽72 构建尾段三写点互证）。')
W('')
W('## 6. FDF 旗标字→域位接线（对合 fdf::fields MASK 面，读档引用）')
W('')
W('装配链消费侧三体：FUN_6f093730（+0x190 非零→域A set 0x20；E-0085 TextFrame/EDITBOX 面 flag_off=0x190 接线）、')
W('FUN_6f093e40（+0x18c 的 0x200/0x400 →域B 0x200/0x400 条件置清）、FUN_6f092c50（+0x170/+0x174/+0x178 分层→域B 0x20+FUN_6f0be5a0 装配、FUN_6f09ef40 名字查子帧链）。')
W('FDF 侧旗标字契约=MASK_FACES[17]（+0x50/+0x190/+0x104…）产品面（fdf::fields，E-0085 事实④/E-0100 事实②）；本刀只证 +0x18c/+0x190 两字的运行时消费端，其余面消费端沿留。')
W('')
W('## 7. 次表薄件定案（F3：次表=CSimpleTexture 接口）')
W('')
W('```')
W('FUN_6f0c0090(name,param)=CSimpleTexture::SetTexture：')
W('  if (+0x84) { FUN_6f0c90d0(); Ordinal_403(+0x84,"CSimpleRender.cpp",0x73,0); +0x84=0; }   // 释旧 RCString')
W('  if (name && *name) { +0x84=Ordinal_507(name,"CSimpleRender.cpp",0x77); +0x88=param; FUN_6f0c9060(param); }')
W('```')
W('+0x84=纹理名 RCString 句柄、+0x88=纹理参数（次表宿主=this+0xb4 起的 CSimpleTexture 子接口，E-0004b/E-0055 双槽布局）。')
W('次表槽60 FUN_6f0c0190=SetTexture(0,+0x88)=卸载；FUN_6f0bfea0=CSimpleTexture 析构（vftable 名直证，同调卸载）；')
W('三调用方：0x6f0966cb（FUN_6f096610=SetupFrame.cpp:0x63f 装配体，名非空真安装）、0x6f0bfee9（析构带释旧）、0x6f0c0198（次表槽60 体）。')
W('次表槽61=0x6fa6ff14 越界读（次表短于 61 槽，E-0074 表尾现象沿承）。CControl次 槽66=0x6f0bce10 矩形 getter（+0x44..50 四浮点/+0x54 有效门=E-0140 CLayoutFace 同构）；次槽67=0x6f0c0d90 尺度 setter（+0x60 尺度、ε=2.3841858e-07、FUN_6f0bd7e0 装配、+0x8c 非零→0x80 缓冲文本更新 FUN_6f0c0b40；尾 FUN_6f771125=CRT 栈 cookie 校验——E-0127 未决「FUN_6f771125 语义」附带收口候选）。')
W('CListBoxWar3次：槽66=0x6f09aa20 空桩(return 0)、槽67=0x6f099a50=DAT_6fbb9e04/0x6fbb9e0c 全局对 getter（8B 拷贝）。')
W('')
W('## 8. +0x224/+0x228 行帧数组构造侧（F4）')
W('')
W('```')
W('CListBoxWar3 ctor FUN_6f288a90（CListBoxWar3::vftable 主/次双写；基 ctor FUN_6f0bddc0=CControl 级）:')
W('  +0x1e8/+0x1ec 侵入链头哨兵初始化；+0x1f0..+0x1fc 清零（+0x1f8=-1）；+0x200..0x20c=0x3c570a3d(0.0125f×4)')
W('  +0x210=0；+0x224=0；+0x228=0；+0x230=0x3ca3d70a(0.02f 行距——E-0163 槽78 同字段互证)')
W('')
W('槽72 FUN_6f28df10=行帧数组（重）构建体：')
W('  次表 vt+0x10（=0x6f0bce10 矩形 getter）取列表矩形 → 行高算式（+0x80..+0x83/+0x8c/+0x8d）→ 目标行数（FUN_6f7712e0 float→int64 CRT 转换，E-0100 事实②）')
W('  目标>计数: FUN_6f29c320(目标)（数组扩容）+ 新槽清零；目标<计数: 逐超出行 vt[54](+0xd8)(1) 卸载（E-0101 槽54 同）→槽置零→FUN_6f29c320 收缩')
W('  逐行: 槽空→行帧=this->vt[74](+0x128)（行帧工厂，主表 slot74=FUN_6f28d830）→FUN_6f29a8f0(3)/FUN_6f29a950(4)/FUN_6f0bf290(5)（事件接线族，E-0070 FUN_6f29aa70/9a980 同带）→vt[73](+0x124)→FUN_6f0bea20 挂接')
W('        →FUN_6f0bd7c0/bd960/bd8a0 锚点装配（E-0140 装配族）→行帧 vt[52](+0xd0) 显示')
W('  尾：+0x210=1（脏标）')
W('```')
W('行帧类=CListBoxItem（FUN_6f0ac870 ctor，vftable 名直证；域B 初始 0x111）：创建点恰 3：FUN_6f08eb00（FrameDef.cpp:0x4b 工厂=LISTBOXITEM 类型注册）、')
W('FUN_6f0ad240（CListBox.cpp:0x6b InsertItem——CListBox 另族数组对 +0x1e8 计数/+0x1ec 数组/+0x1e4 容量/+0x1f0 页大小、FUN_6f0ad490 页算/FUN_6f0addc0 扩容、0x400e0064/0x400e0065 新类别键双注册）、')
W('FUN_6f0b2f70（CMenu.cpp:0x34 AddItem）。CListBoxWar3 槽60 覆写遍历的 +0x224 计数/+0x228 数组=槽72 惰性构建的行帧数组（焦点联动消费者 E-0074 定案的闭合）。')
W('数据面槽位（活档直读）：slot85=FUN_6f28d060（vt[83](-1,0) 全不选薄壳）、slot86=FUN_6f28be80 真插入/87=FUN_6f28be60（E-0160）、slot88=FUN_6f28c0c0（CListBoxDataWar3 0x48B 构造+串拷→vt[86]）、slot90=FUN_6f2a0e80（SetData：+0x1e8 链步进到行→node+0xc 引用转移（旧 +4--→0 自删/新 +4++）→+0x210=1）。')
W('')
W('## 9. 对 e0074 未决处置表')
W('')
W('| 未决 | 处置 |')
W('|---|---|')
W('| ① 槽66/67 基实现与语义名 | **闭合**：槽66=E-0101 可见性传播（引用）+ 本刀覆写面位测试表（重绘反应面定性）；槽67=焦点位传播器（bit0 set/clear 公共包装，汇编立即数直证） |')
W('| ② 域A bit1..31 | **闭合**：位表见 §3（bit0-6 全锚定，bit7+ 无写站） |')
W('| ③ 域B 位域差异 | **闭合**：位表见 §4 + 四原语对定案（域B 有独立清除器 FUN_6f0bf320——新锚） |')
W('| ④ 次表薄件 | **闭合**：FUN_6f0bf2f0=域A 清除器；FUN_6f0c0090=CSimpleTexture::SetTexture（§7） |')
W('| ⑤ +0x88 与子项数组构造侧 | **闭合**：+0x88=CSimpleTexture 纹理参数；+0x224/+0x228=槽72 行帧数组（§8） |')
W('')
W('## 10. 新未决（沿留）')
W('')
W('1. 粘滞字 +0x1d0/+0x1d8 的写入方（谁置粘滞位）未取证——late 站 67 处含大装配体多路复用形态。')
W('2. 域B bit8(0x100)/bit5(0x10) 独立写站未及（消费侧已锚：CListBoxItem/PopupMenu 滚动带）。')
W('3. FUN_6f0c9060/FUN_6f0c90d0/FUN_6f0c0b40/FUN_6f09b830 内部（SetTexture 后处理对/文本更新体，薄件级）。')
W('4. FUN_6f29c320（行帧数组扩容体）内部与 FUN_6f0c11e0；槽74 行帧工厂 FUN_6f28d830 体。')
W('5. 0x40090067/0x40090068/0x400e0064/0x400e0065 四新类别键的注册面全景（本刀只锚 fire/挂接点；归 E-0102 类别键家族增补刀）。')
W('6. 勘误候选两条归「待编排回填」：e0163 FUN_6f0be380「写传播」→实为域B 读谓词；e0163 槽73 记 0x6f2919a0→活档直读 0x6f291980。')
W('')
W('## 11. 复现')
W('')
W('`python -I evidence/parsers/probe_e0169_notify_bits.py`（双跑同 sha256；本摘要无时间戳）。')
W('桥投递：node D:/tools/rea-snapshots/rea-job.mjs evidence/jobs/job-e0169{a..f}-*.json。')
W('断言 %d/%d PASS。' % (PASS, PASS + FAIL))

body = '\n'.join(LOG) + '\n\n' + '\n'.join(lines) + '\n'
open(SUMM, 'w', encoding='utf-8', newline='\n').write(body)
print('PASS=%d FAIL=%d' % (PASS, FAIL))
print('summary ->', SUMM)
print('sha256', hashlib.sha256(body.encode('utf-8')).hexdigest())
sys.exit(1 if FAIL else 0)
