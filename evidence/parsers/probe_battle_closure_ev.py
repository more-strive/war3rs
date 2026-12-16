#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CLOSURE-EV 探针（battle 台账 R438·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷＝零桥通道〕；--write 双跑同哈希）。

消费面＝battle 台账 R437 沿留移交①「七闭包体级（FUN_6f680540/6f680830 入列·逐员核·按需）」（R431② 起六度照录接转）：
查库对账＝七体并非零档「闭包」——五体在 E-0310 Q4 清账摘要已具名并全文汇编、且已落码：
  Unit_CanIssueImm@0x6f680540／Unit_CanIssuePt@0x6f680620／Unit_CanIssueWidgetPt@0x6f6806d0／
  Unit_CanIssueWidgetTgt@0x6f680780／Unit_CanIssueTgt@0x6f680830
  （evidence/summaries/e0310-e0309-e0308-e0247-closure.txt §2 指针表＋`### …` 体节；docs/evidence/e0310.md:124-126·287-295·
  事实六表；源码 spell/issue_core.rs:116-125·spell/orders.rs:9-15·unit_orders.rs:142-175·game_input/order_error.rs）
  → 引用即闭零重证（本探针 S1 把在档五体的 sha256／体界／尾形与体节地址序同 Game.dll 现字节机械对拍）。
真缺口＝未具名两体 FUN_6f680900／FUN_6f6809d0 的体级＋族表正名：

  - **七体＝CUnit 侧 CanIssue 包装族·逐员调 CAbility 虚槽 147..153 七连槽**（vt+0x24c/0x250/0x254/0x258/0x25c/0x260/0x264·
    尾常量 3）：147=FUN_6f6809d0（未名·5 栈参·ret 0x14）／148=FUN_6f680900（未名·4 栈参·ret 0x10）／149=CanIssueWidgetPt
    （6 栈参·ret 0x18）／150=CanIssueWidgetTgt（5·0x14）／151=CanIssuePt（5·0x14）／152=CanIssueTgt（4·0x10）／
    153=CanIssueImm（3·0xc·另含 0xd0004/0xd0005 特判）＝每体遍历 [unit+0x1dc] 能力引用对链（FUN_6f044150 解析）→
    能力 vt+0xa0() 返值与第三栈参比对（不等→0xdd）→逐员虚调 (arg1,arg2,…,3)→非零取最小／零→三重门
    （[abil+0x40]>0→0xdd；[+0x3c]>0∨[+0x44]>0→0xb9）→任一全过即返 0，链尽返最小错误码（0xdd 初值）。
  - **同形互异字节面**：FUN_6f680900 与 Unit_CanIssueTgt 同为 206B/70 条，互异 4 字节＝逐员虚槽位移低字节（0x50↔0x60）＋
    两处 FUN_6f044150 call rel32 位置差；FUN_6f6809d0 与 Unit_CanIssuePt／CanIssueWidgetTgt 同为 173B/66 条，
    互异 5 字节同理（0x4c↔0x5c／0x58）＝**未名两体即具名孪生体的换槽变体**（206B 形含 0xdc 旗写 [0x6fbec278]；
    173B 形无）。
  - caller 谱复钉（R431②／R433②同值·E9/imm32 全零）＝540 恰 7／620 恰 17／6d0 恰 6／780 恰 5／830 恰 14／
    **900 恰 4 {0x6f2763a7∈FUN_6f276350／0x6f276843∈FUN_6f2767e0／0x6f69df2e∈FUN_6f69deb0／0x6f69e0de∈FUN_6f69e060}／
    9d0 恰 2 {0x6f27644a∈FUN_6f2763f0／0x6f2768e6∈FUN_6f276880}**；单元域两站实参＝
    FUN_6f680900(ecx=unit; [evt+0x1c], byte[evt+0x15], [rec+0x40], &[rec+0xc])（e0261:192 键 0x14/0x15 内层体语境）。
转录口径＝在档对拍＋族参数机械抽取＋两新体逐站全覆盖平铺（tile 由生成器自 capstone 线性流机械产出·零手抄）
＋整体字节 sha256 锚＋capstone 条数/体界复核。零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-closure-ev-r438.txt')
CLOSURE_SUMMARY = os.path.join('evidence', 'summaries', 'e0310-e0309-e0308-e0247-closure.txt')
ISSUE_CORE_PATH = os.path.join('crates', 'war3', 'src', 'world_runtime', 'spell', 'issue_core.rs')

PASS = 0
FAIL = 0
LINES = []



def say(msg):
    LINES.append(msg)
    print(msg)


def check(cond, msg):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


SECS = []  # (name, va, vsize, raw, rsize)


def load_sections(data):
    e = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, e + 6)[0]
    optsz = struct.unpack_from('<H', data, e + 20)[0]
    base = struct.unpack_from('<I', data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, sva, rsz, raw = struct.unpack_from('<IIII', s, 8)
        SECS.append((name, base + sva, vsz, raw, rsz))


def va2off(data, qva):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= qva < sva + min(vsz, rsz):
            return raw + (qva - sva)
    raise SystemExit(f'VA 0x{qva:08x} 不在任何节内')


def rd(data, va, n):
    off = va2off(data, va)
    return data[off:off + n]


def rd32(data, va):
    return struct.unpack('<I', rd(data, va, 4))[0]


def text_sec():
    for s in SECS:
        if s[0] == '.text':
            return s
    raise SystemExit('no .text')


def scan_rel(data, code, target):
    name, tva, vsz, raw, rsz = text_sec()
    end = raw + rsz
    out = []
    i = raw
    while i < end - 5:
        if data[i] == code:
            rel = struct.unpack_from('<i', data, i + 1)[0]
            site = tva + (i - raw)
            if site + 5 + rel == target:
                out.append(site)
        i += 1
    return out


def scan_imm(data, target):
    pat = struct.pack('<I', target)
    out = []
    for name, sva, vsz, raw, rsz in SECS:
        j = data.find(pat, raw, raw + rsz)
        while j >= 0:
            out.append((name, sva + (j - raw)))
            j = data.find(pat, j + 1, raw + rsz)
    return out


def pin(data, va, expected_hex, msg):
    b = rd(data, va, len(expected_hex) // 2)
    check(b == bytes.fromhex(expected_hex), f'{msg}（@0x{va:08x} 期望 {expected_hex}·实际 {b.hex()}）')


def pin_int3(data, lo, hi, msg):
    b = rd(data, lo, hi - lo)
    check(b == b'\xcc' * (hi - lo), f'{msg}（[0x{lo:08x},0x{hi:08x}) 实际 {b.hex()}）')


def count_ins(data, va, maxb=0x8000):
    import capstone
    off = va2off(data, va)
    code = data[off:off + maxb]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    n = 0
    end = None
    for i in md.disasm(code, va):
        n += 1
        end = i.address + i.size
        if i.mnemonic == 'ret':
            nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return n, end


def tile(data, lo, hi, items, sec):
    """逐站全覆盖平铺：items 按地址序 (va, kind, payload[, note])；kind ∈ p/c/e/j。
    p＝字节钉；c＝E8 call→payload 目标；e＝E9 jmp→目标；j＝(opcode_hex, 目标) 相对跳。
    每项长度推进游标，末尾游标须恰等于 hi（零空洞零重叠）。"""
    cur = lo
    for it in items:
        va, kind, payload = it[0], it[1], it[2]
        note = it[3] if len(it) > 3 else ''
        if va != cur:
            check(False, f'{sec} 平铺断链（游标 0x{cur:08x}≠项址 0x{va:08x}）')
            return
        if kind == 'p':
            ln = len(payload) // 2
            pin(data, va, payload, f'{sec} {note or "字节钉"}')
        elif kind == 'c':
            ln = 5
            b = rd(data, va, 5)
            ok = b[0] == 0xE8 and va + 5 + struct.unpack_from('<i', b, 1)[0] == payload
            check(ok, f'{sec} call→0x{payload:08x} {note}（实际 {b.hex()}）')
        elif kind == 'e':
            ln = 5
            b = rd(data, va, 5)
            ok = b[0] == 0xE9 and va + 5 + struct.unpack_from('<i', b, 1)[0] == payload
            check(ok, f'{sec} jmp→0x{payload:08x} {note}（实际 {b.hex()}）')
        elif kind == 'j':
            op, target = payload
            ln = len(op) // 2 + (4 if len(op) == 4 else 1)
            b = rd(data, va, ln)
            rel = struct.unpack_from('<b' if ln - len(op) // 2 == 1 else '<i', bytes(b[len(op) // 2:]), 0)[0]
            ok = b[:len(op) // 2].hex() == op and va + ln + rel == target
            check(ok, f'{sec} 相对跳 {op}→0x{target:08x} {note}（实际 {b.hex()}）')
        else:
            raise SystemExit(f'bad kind {kind}')
        cur += ln
    check(cur == hi, f'{sec} 平铺收口（游标 0x{cur:08x} 应＝0x{hi:08x}）')


def sha_pin(data, lo, hi, sha, msg):
    got = hashlib.sha256(rd(data, lo, hi - lo)).hexdigest()
    check(got == sha, f'{msg} 整体字节 sha256（期望 {sha[:16]}…·实际 {got[:16]}…）')


def body(data, sec, lo, hi, nins, seh, pad, sha, items, ret_hex, nxt=None):
    say('')
    say(f'── {sec} FUN_{lo:08x} 全形（逐站平铺）──')
    sha_pin(data, lo, hi, sha, f'{sec} FUN_{lo:08x}')
    tile(data, lo, hi, items, sec)
    if seh is None:
        check(rd(data, lo + 3, 3) != b'\x6a\xff\x68', f'{sec} 无 SEH 序言形（非 6a ff 68）')
    else:
        check(rd32(data, lo + 6) == seh, f'{sec} SEH imm32（期望 0x{seh:08x}·实际 0x{rd32(data, lo + 6):08x}）')
    n, endva = count_ins(data, lo)
    check(n == nins, f'{sec} 条数（期望 {nins}·实际 {n}）')
    check(endva == hi, f'{sec} 体界（期望 0x{hi:08x}·实际 0x{endva:08x}）')
    check(rd(data, hi - len(ret_hex) // 2, len(ret_hex) // 2).hex() == ret_hex, f'{sec} 尾 {ret_hex}')
    if nxt is not None:
        pin_int3(data, hi, nxt, f'{sec} 体尾 int3 填充')
        pin(data, nxt, '558bec', f'{sec} 邻体头 0x{nxt:08x}')
    else:
        pin_int3(data, hi, hi + pad, f'{sec} 体尾 int3 填充')
    calls = [(it[0], it[2]) for it in items if it[1] == 'c']
    say(f'[PASS] {sec} 体=[0x{lo:08x},0x{hi:08x}) {hi - lo}B/{nins} 条·尾 {ret_hex}'
        + (f'·SEH 0x{seh:08x}' if seh else '·无 SEH')
        + f'·E8 站 {len(calls)}＝' + ' '.join(f'{a - lo:03x}→{t:08x}' for a, t in calls))
    return calls


def cstr(data, va, n=160):
    off = va2off(data, va)
    return data[off:off + n].split(b'\0')[0]


def rtti_name(data, vt):
    """vtable 基 → [vt-4]=COL → COL+0xC=TypeDescriptor → +8 名串（gameui.rs:21 同读法）。"""
    col = rd32(data, vt - 4)
    td = rd32(data, col + 0xC)
    return cstr(data, td + 8, 160).decode('ascii', 'replace')


def vt_home(data, slot_va):
    """.rdata 槽地址回溯 vtable 基：自槽址逐 dword 向回，首个使 [p]=COL→COL+0xC→名串 .?A 成立的 p，vtable 基＝p+4。"""
    p = slot_va
    while p >= slot_va - 0x2000:
        try:
            nm = rtti_name(data, p + 4)
        except SystemExit:
            nm = ''
        if nm.startswith('.?A'):
            return p + 4, (slot_va - p - 4) // 4, nm
        p -= 4
    raise SystemExit(f'vtable base not found for 0x{slot_va:08x}')


def call_target(data, va):
    return va + 5 + struct.unpack('<i', rd(data, va + 1, 4))[0]


def census(data, sec, target, e8_expect, label):
    e8 = scan_rel(data, 0xE8, target)
    e9 = scan_rel(data, 0xE9, target)
    imm = scan_imm(data, target)
    check(e8 == e8_expect, f'{sec} {label} E8 caller 谱（期望 {len(e8_expect)} 站·实际 {len(e8)}）')
    check(e9 == [], f'{sec} {label} E9 尾跳站零（实际 {len(e9)}）')
    check(imm == [], f'{sec} {label} imm32 引用零（实际 {imm}）')
    return e8




FAM = [0x6f680540, 0x6f680620, 0x6f6806d0, 0x6f680780, 0x6f680830, 0x6f680900, 0x6f6809d0]
FAMNAME = {0x6f680540: 'Unit_CanIssueImm', 0x6f680620: 'Unit_CanIssuePt', 0x6f6806d0: 'Unit_CanIssueWidgetPt', 0x6f680780: 'Unit_CanIssueWidgetTgt', 0x6f680830: 'Unit_CanIssueTgt', 0x6f680900: '', 0x6f6809d0: ''}
STATION_HOSTS = [(0x6f2763a7, 0x6f276350), (0x6f276843, 0x6f2767e0), (0x6f69df2e, 0x6f69deb0), (0x6f69e0de, 0x6f69e060), (0x6f27644a, 0x6f2763f0), (0x6f2768e6, 0x6f276880)]
SPECS2 = {
    0x6f680900: dict(hi=0x6f6809ce, nins=70, seh=None, pad=2, nxt=0x6f6809d0, ret='c21000', sha='97cf639482b69ad6da837ed45604323a72550a8d93ba22ea883f5f3d1367e588'),
    0x6f6809d0: dict(hi=0x6f680a7d, nins=66, seh=None, pad=3, nxt=0x6f680a80, ret='c21400', sha='7975abab6bc845432806f5c4a1641584e68c1ceb90cc30c1f25dfcd6246c5184'),
}
TILES2 = {
    0x6f680900: [  # FUN_6f680900
        (0x6f680900, 'p', '55'),
        (0x6f680901, 'p', '8bec'),
        (0x6f680903, 'p', '8b81e0010000', 'eax=[unit+0x1e0]'),
        (0x6f680909, 'p', '81c1dc010000', 'add ecx,0x1dc（能力引用对首槽址）'),
        (0x6f68090f, 'p', '53'),
        (0x6f680910, 'p', '56'),
        (0x6f680911, 'p', '57'),
        (0x6f680912, 'p', '2301', 'and eax,[ecx]（引用对与）'),
        (0x6f680914, 'p', 'bfdd000000', 'edi=0xdd（初值·未识别）'),
        (0x6f680919, 'p', '83f8ff', 'cmp eax,-1'),
        (0x6f68091c, 'j', ('0f84', 1869089212), 'je 全空→返 0xdd'),
        (0x6f680922, 'c', 1862549840, '引用对解析 FUN_6f044150（→能力记录）'),
        (0x6f680927, 'p', '8bf0'),
        (0x6f680929, 'p', '85f6'),
        (0x6f68092b, 'j', ('0f84', 1869089212), 'je 空→返 edi'),
        (0x6f680931, 'p', '8b5d10', 'ebx=arg3（[ebp+0x10]·比对基值）'),
        (0x6f680934, 'p', '8b06'),
        (0x6f680936, 'p', '8bce'),
        (0x6f680938, 'p', 'ff90a0000000', 'call [vt+0xa0]（槽 40）'),
        (0x6f68093e, 'p', '3bd8', 'cmp ebx,eax'),
        (0x6f680940, 'j', ('74', 1869089097), 'je 相等→续'),
        (0x6f680942, 'p', 'b8dd000000', 'mov eax,0xdd'),
        (0x6f680947, 'j', ('eb', 1869089179)),
        (0x6f680949, 'p', '8b06'),
        (0x6f68094b, 'p', '8bce'),
        (0x6f68094d, 'p', '6a03', 'push 3（类型码）'),
        (0x6f68094f, 'p', 'ff7514', 'push arg4'),
        (0x6f680952, 'p', 'ff750c', 'push arg2'),
        (0x6f680955, 'p', 'ff7508', 'push arg1'),
        (0x6f680958, 'p', 'ff9050020000', 'call [vt+0x250]（槽 148·逐员核）'),
        (0x6f68095e, 'p', '85c0', 'test eax,eax'),
        (0x6f680960, 'j', ('74', 1869089149), 'je 零→过三重门'),
        (0x6f680962, 'p', '8b0d78c2be6f', 'ecx=[0x6fbec278]'),
        (0x6f680968, 'p', '3ddc000000', 'cmp eax,0xdc'),
        (0x6f68096d, 'p', 'ba01000000', 'edx=1'),
        (0x6f680972, 'p', '0f44ca', 'cmove ecx,edx（返 0xdc→旗置 1）'),
        (0x6f680975, 'p', '890d78c2be6f', 'mov [0x6fbec278],ecx（旗写）'),
        (0x6f68097b, 'j', ('eb', 1869089179)),
        (0x6f68097d, 'p', '837e4000', 'cmp [esi+0x40],0（三重门①）'),
        (0x6f680981, 'j', ('7e', 1869089162), 'jle'),
        (0x6f680983, 'p', 'b8dd000000', 'mov eax,0xdd'),
        (0x6f680988, 'j', ('eb', 1869089179)),
        (0x6f68098a, 'p', '837e3c00', 'cmp [esi+0x3c],0（门②）'),
        (0x6f68098e, 'j', ('7f', 1869089174), 'jg →0xb9'),
        (0x6f680990, 'p', '837e4400', 'cmp [esi+0x44],0（门③）'),
        (0x6f680994, 'j', ('7e', 1869089221), 'jle →全过返 0'),
        (0x6f680996, 'p', 'b8b9000000', 'mov eax,0xb9'),
        (0x6f68099b, 'p', '3bc7', 'cmp eax,edi'),
        (0x6f68099d, 'p', '8d4e24'),
        (0x6f6809a0, 'p', '0f4cf8', 'cmovl edi,eax（有符号取最小）'),
        (0x6f6809a3, 'p', '8b4104', 'eax=[ecx+4]'),
        (0x6f6809a6, 'p', '2301', 'and eax,[ecx]'),
        (0x6f6809a8, 'p', '83f8ff', 'cmp eax,-1'),
        (0x6f6809ab, 'j', ('74', 1869089212), 'je 链尾→返 edi'),
        (0x6f6809ad, 'c', 1862549840, '下一员解析 FUN_6f044150'),
        (0x6f6809b2, 'p', '8bf0'),
        (0x6f6809b4, 'p', '85f6'),
        (0x6f6809b6, 'j', ('0f85', 1869089076), 'jne 下一员'),
        (0x6f6809bc, 'p', '8bc7', 'mov eax,edi'),
        (0x6f6809be, 'p', '5f'),
        (0x6f6809bf, 'p', '5e'),
        (0x6f6809c0, 'p', '5b'),
        (0x6f6809c1, 'p', '5d'),
        (0x6f6809c2, 'p', 'c21000', 'ret 0x10（返最小错误码）'),
        (0x6f6809c5, 'p', '5f', '全过尾：返 0'),
        (0x6f6809c6, 'p', '5e'),
        (0x6f6809c7, 'p', '33c0'),
        (0x6f6809c9, 'p', '5b'),
        (0x6f6809ca, 'p', '5d'),
        (0x6f6809cb, 'p', 'c21000', 'ret 0x10'),
    ],
    0x6f6809d0: [  # FUN_6f6809d0
        (0x6f6809d0, 'p', '55'),
        (0x6f6809d1, 'p', '8bec'),
        (0x6f6809d3, 'p', '8b81e0010000', 'eax=[unit+0x1e0]'),
        (0x6f6809d9, 'p', '81c1dc010000', 'add ecx,0x1dc（能力引用对首槽址）'),
        (0x6f6809df, 'p', '53'),
        (0x6f6809e0, 'p', '56'),
        (0x6f6809e1, 'p', '57'),
        (0x6f6809e2, 'p', '2301', 'and eax,[ecx]（引用对与）'),
        (0x6f6809e4, 'p', 'bfdd000000', 'edi=0xdd（初值·未识别）'),
        (0x6f6809e9, 'p', '83f8ff', 'cmp eax,-1'),
        (0x6f6809ec, 'j', ('74', 1869089387), 'je 全空→返 0xdd'),
        (0x6f6809ee, 'c', 1862549840, '引用对解析 FUN_6f044150（→能力记录）'),
        (0x6f6809f3, 'p', '8bf0'),
        (0x6f6809f5, 'p', '85f6'),
        (0x6f6809f7, 'j', ('74', 1869089387), 'je 空→返 edi'),
        (0x6f6809f9, 'p', '8b5d10', 'ebx=arg3（[ebp+0x10]·比对基值）'),
        (0x6f6809fc, 'p', '8d642400', 'lea esp,[esp]（栈基恢复惯用形·无语义）'),
        (0x6f680a00, 'p', '8b06'),
        (0x6f680a02, 'p', '8bce'),
        (0x6f680a04, 'p', 'ff90a0000000', 'call [vt+0xa0]（槽 40）'),
        (0x6f680a0a, 'p', '3bd8', 'cmp ebx,eax'),
        (0x6f680a0c, 'j', ('74', 1869089301), 'je 相等→续'),
        (0x6f680a0e, 'p', 'b8dd000000', 'mov eax,0xdd'),
        (0x6f680a13, 'j', ('eb', 1869089358)),
        (0x6f680a15, 'p', '8b06'),
        (0x6f680a17, 'p', '8bce'),
        (0x6f680a19, 'p', '6a03', 'push 3（类型码）'),
        (0x6f680a1b, 'p', 'ff7518', 'push arg5'),
        (0x6f680a1e, 'p', 'ff7514', 'push arg4'),
        (0x6f680a21, 'p', 'ff750c', 'push arg2'),
        (0x6f680a24, 'p', 'ff7508', 'push arg1'),
        (0x6f680a27, 'p', 'ff904c020000', 'call [vt+0x24c]（槽 147·逐员核）'),
        (0x6f680a2d, 'p', '85c0', 'test eax,eax'),
        (0x6f680a2f, 'j', ('75', 1869089358), 'jne 非零→取最小'),
        (0x6f680a31, 'p', '394640', 'cmp [esi+0x40],eax（三重门①·eax=0）'),
        (0x6f680a34, 'j', ('7e', 1869089341), 'jle'),
        (0x6f680a36, 'p', 'b8dd000000', 'mov eax,0xdd'),
        (0x6f680a3b, 'j', ('eb', 1869089358)),
        (0x6f680a3d, 'p', '837e3c00', 'cmp [esi+0x3c],0（门②）'),
        (0x6f680a41, 'j', ('7f', 1869089353), 'jg →0xb9'),
        (0x6f680a43, 'p', '837e4400', 'cmp [esi+0x44],0（门③）'),
        (0x6f680a47, 'j', ('7e', 1869089396), 'jle →全过返 0'),
        (0x6f680a49, 'p', 'b8b9000000', 'mov eax,0xb9'),
        (0x6f680a4e, 'p', '3bc7', 'cmp eax,edi'),
        (0x6f680a50, 'p', '8d4e24'),
        (0x6f680a53, 'p', '0f4cf8', 'cmovl edi,eax（有符号取最小）'),
        (0x6f680a56, 'p', '8b4104', 'eax=[ecx+4]'),
        (0x6f680a59, 'p', '2301', 'and eax,[ecx]'),
        (0x6f680a5b, 'p', '83f8ff', 'cmp eax,-1'),
        (0x6f680a5e, 'j', ('74', 1869089387), 'je 链尾→返 edi'),
        (0x6f680a60, 'c', 1862549840, '下一员解析 FUN_6f044150'),
        (0x6f680a65, 'p', '8bf0'),
        (0x6f680a67, 'p', '85f6'),
        (0x6f680a69, 'j', ('75', 1869089280), 'jne 下一员'),
        (0x6f680a6b, 'p', '8bc7', 'mov eax,edi'),
        (0x6f680a6d, 'p', '5f'),
        (0x6f680a6e, 'p', '5e'),
        (0x6f680a6f, 'p', '5b'),
        (0x6f680a70, 'p', '5d'),
        (0x6f680a71, 'p', 'c21400', 'ret 0x14（返最小错误码）'),
        (0x6f680a74, 'p', '5f', '全过尾：返 0'),
        (0x6f680a75, 'p', '5e'),
        (0x6f680a76, 'p', '33c0'),
        (0x6f680a78, 'p', '5b'),
        (0x6f680a79, 'p', '5d'),
        (0x6f680a7a, 'p', 'c21400', 'ret 0x14'),
    ],
}
CALLERS7 = {
    0x6f680540: [0x6f1e90df, 0x6f216415, 0x6f276094, 0x6f2764f0, 0x6f54416b, 0x6f69b960, 0x6f69c130],
    0x6f680620: [0x6f1e9041, 0x6f1e9501, 0x6f1e958a, 0x6f1e95d3, 0x6f1e97bd, 0x6f21655f, 0x6f216688, 0x6f27612a, 0x6f276596, 0x6f5eb266, 0x6f5f2d70, 0x6f636ca0, 0x6f65236f, 0x6f69d1bc, 0x6f69df58, 0x6f69e10c, 0x6f69e7ec],
    0x6f6806d0: [0x6f1e917a, 0x6f1e92a4, 0x6f2164a0, 0x6f2761cd, 0x6f276649, 0x6f69cf6d],
    0x6f680780: [0x6f1e923b, 0x6f216475, 0x6f27626a, 0x6f2766f6, 0x6f69cee7],
    0x6f680830: [0x6f1e9795, 0x6f1e981c, 0x6f1e985d, 0x6f21662f, 0x6f216709, 0x6f276307, 0x6f2767a3, 0x6f3a1b9a, 0x6f5657bf, 0x6f5e73f4, 0x6f5eb2de, 0x6f5f2d4b, 0x6f69b77e, 0x6f69d147],
    0x6f680900: [0x6f2763a7, 0x6f276843, 0x6f69df2e, 0x6f69e0de],
    0x6f6809d0: [0x6f27644a, 0x6f2768e6],
}
WINDOWS2 = [
    (0x6f69df1d, 0x6f69df33, [
        (0x6f69df1d, 'p', '8d430c', 'lea eax,[rec+0xc]（rec=ebx·目标记录）'),
        (0x6f69df20, 'p', '8bce', 'ecx=unit（esi）'),
        (0x6f69df22, 'p', '50', 'push &[rec+0xc]'),
        (0x6f69df23, 'p', 'ff7340', 'push [rec+0x40]'),
        (0x6f69df26, 'p', '0fb64715', 'movzx eax,byte[evt+0x15]（evt=edi·槽）'),
        (0x6f69df2a, 'p', '50', 'push 槽'),
        (0x6f69df2b, 'p', 'ff771c', 'push [evt+0x1c]（订单 id）'),
        (0x6f69df2e, 'c', 1869089024, 'call FUN_6f680900（键 0x15 内层体站）'),
    ], 'S6a 站 0x6f69df2e 窗（FUN_6f69deb0）'),
    (0x6f69e0cd, 0x6f69e0e3, [
        (0x6f69e0cd, 'p', '8d430c', 'lea eax,[rec+0xc]（rec=ebx·目标记录）'),
        (0x6f69e0d0, 'p', '8bce', 'ecx=unit（esi）'),
        (0x6f69e0d2, 'p', '50', 'push &[rec+0xc]'),
        (0x6f69e0d3, 'p', 'ff7340', 'push [rec+0x40]'),
        (0x6f69e0d6, 'p', '0fb64715', 'movzx eax,byte[evt+0x15]（evt=edi·槽）'),
        (0x6f69e0da, 'p', '50', 'push 槽'),
        (0x6f69e0db, 'p', 'ff771c', 'push [evt+0x1c]（订单 id）'),
        (0x6f69e0de, 'c', 1869089024, 'call FUN_6f680900（键 0x14 内层体站）'),
    ], 'S6b 站 0x6f69e0de 窗（FUN_6f69e060）'),
]
FAMPIN = {
    0x6f680540: (0x6f680616, 214, 80, 'ret 0xc', 612, '3', 2),
    0x6f680620: (0x6f6806cd, 173, 66, 'ret 0x14', 604, '3', 4),
    0x6f6806d0: (0x6f680780, 176, 66, 'ret 0x18', 596, '3', 5),
    0x6f680780: (0x6f68082d, 173, 66, 'ret 0x14', 600, '3', 4),
    0x6f680830: (0x6f6808fe, 206, 70, 'ret 0x10', 608, '3', 3),
    0x6f680900: (0x6f6809ce, 206, 70, 'ret 0x10', 592, '3', 3),
    0x6f6809d0: (0x6f680a7d, 173, 66, 'ret 0x14', 588, '3', 4),
}
DIFFPIN = [
    ((0x6f680900, 0x6f680830), [35, 90, 174, 175]),
    ((0x6f6809d0, 0x6f680620), [31, 32, 89, 145, 146]),
    ((0x6f6809d0, 0x6f680780), [31, 32, 89, 145, 146]),
    ((0x6f680620, 0x6f680780), [31, 32, 89, 145, 146]),
]


def is_pad_boundary(data, p):
    off = text_sec()[3]
    d = data
    if d[off + p - 1] != 0xCC:
        return False
    return d[off + p - 2] in (0xCC, 0xC3, 0xEB) or d[off + p - 4] == 0xC2 or d[off + p - 5] == 0xE9


def entry_of(data, site):
    """站址宿主入口＝最近填充边界回扫：自 site 向回取最近的 is_pad_boundary(p)（.text 相对偏移），
    且 p→site 线性流恰对齐、中段无「ret 后随填充边界」。无序言体同样适用。"""
    import capstone
    name, tva, vsz, raw, rsz = text_sec()
    o = site - tva
    p = o
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    while p > o - 0x8000 and p > 0:
        if is_pad_boundary(data, p):
            ins = list(md.disasm(data[raw + p:raw + o], tva + p))
            if ins and ins[-1].address + ins[-1].size == site:
                ok = True
                for it in ins[:-1]:
                    if it.mnemonic == 'ret' and is_pad_boundary(data, it.address + it.size - tva + 1):
                        ok = False
                        break
                if ok:
                    return tva + p
        p -= 1
    return None


def fam_params(data, lo):
    """族参数机械抽取：体界/尺寸/条数/ret 形/逐员虚槽/尾常量/其前栈参个数。"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    n, end = count_ins(data, lo)
    ins = list(md.disasm(rd(data, lo, end - lo), lo))
    rets = sorted({('ret ' + i.op_str).strip() for i in ins if i.mnemonic == 'ret'})
    vslot = None
    const = None
    argc = 0
    seen = False
    for i in ins:
        if i.mnemonic == 'call' and i.op_str == 'dword ptr [eax + 0xa0]':
            seen = True
        elif seen:
            if i.mnemonic == 'push':
                if const is None:
                    const = i.op_str
                else:
                    argc += 1
            elif i.mnemonic == 'call' and i.op_str.startswith('dword ptr [eax + 0x'):
                vslot = int(i.op_str[len('dword ptr [eax + 0x'):-1], 16)
                break
    return dict(hi=end, size=end - lo, nins=n, ret=rets[0] if len(rets) == 1 else rets, vslot=vslot, const=const, argc=argc)


def call_rel_sites(data, lo, size, target):
    """体内 E8 rel32 → target 的站址集合（体相对偏移）。"""
    out = set()
    i = 0
    while i < size - 5:
        if rd(data, lo + i, 1) == b'\xe8' and lo + i + 5 + struct.unpack('<i', rd(data, lo + i + 1, 4))[0] == target:
            out.update((i + 1, i + 2, i + 3, i + 4))
        i += 1
    return out


def main():
    global PASS, FAIL
    with open(GAME_DLL, 'rb') as f:
        raw = f.read()
    say('BATTLE-CLOSURE-EV（battle 台账 R438）＝R437 沿留①清账＝七闭包正名（CUnit CanIssue 族·能力虚槽 147..153）'
        '＋FUN_6f680900/6809d0 体级')
    got = hashlib.sha256(raw).hexdigest()
    check(got == EXPECTED_SHA, f'S0 基准哈希 Game.dll（期望 {EXPECTED_SHA}·实际 {got}）')
    load_sections(raw)
    say(f'[PASS] S0 基准哈希 = {EXPECTED_SHA[:16]}…')

    # ── S1 在档五体机械对拍（E-0310 Q4 清账摘要 ↔ Game.dll 现字节）──
    say('')
    say('── S1 在档五体机械对拍（e0310-e0309-e0308-e0247-closure.txt §2 指针表＋体节地址序）──')
    import re
    with open(CLOSURE_SUMMARY, 'r', encoding='utf-8') as f:
        ctxt = f.read()
    rows = re.findall(r'^  (0x[0-9a-f]{8}) (Unit_CanIssue\w+) +size=(\d+) +tail=([0-9a-f]+) +(ret [0-9a-fx]+)? *sha256=([0-9a-f]{64})$',
                      ctxt, re.M)
    check(len(rows) == 5, f'S1 §2 表 Unit_CanIssue* 行数（期望 5·实际 {len(rows)}）')
    check(ctxt.find('e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a') != -1, 'S1 摘要 Game.dll 身份行同哈希')
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    for addr, name, size, tail, ret, sha in rows:
        lo = int(addr, 16)
        n, end = count_ins(raw, lo)
        check(end - lo == int(size), f'S1 {name} 体界（期望 {size}B·实际 {end - lo}B）')
        sha_pin(raw, lo, end, sha, f'S1 {name}')
        ins = list(md.disasm(rd(raw, lo, end - lo), lo))
        check(ins[-1].bytes.hex() == tail, f'S1 {name} 尾形（期望 {tail}·实际 {ins[-1].bytes.hex()}）')
        check(('ret ' + ins[-1].op_str).strip() == (ret or '').strip(), f'S1 {name} ret 形（期望 {ret}·实际 ret {ins[-1].op_str}）')
        hdr = f'### {addr} {name} [{addr},0x{end:08x}) {size}B'
        check(hdr in ctxt, f'S1 {name} 体节头「{hdr}」在档')
        pos = ctxt.find(hdr)
        addrs = []
        if pos != -1:
            for ln in ctxt[pos + len(hdr):].split('\n')[1:]:
                m = re.match(r'^0x([0-9a-f]{8}): ', ln)
                if not m:
                    break
                addrs.append(int(m.group(1), 16))
        check(addrs == [i.address for i in ins], f'S1 {name} 体节地址序＝现字节线性流地址序（{len(ins)} 条）')
        say(f'[PASS] S1 {name}@{addr}＝{size}B/{len(ins)} 条·尾 {tail}·sha256 {sha[:16]}…·体节地址序逐条对合')

    # ── S2 族表 ──
    say('')
    say('── S2 七体族参数机械抽取（CUnit CanIssue 族·逐员虚槽＝CAbility vt 槽号）──')
    fp = {lo: fam_params(raw, lo) for lo in FAM}
    for lo in FAM:
        p = fp[lo]
        q = FAMPIN[lo]
        check((p['hi'], p['size'], p['nins'], p['ret'], p['vslot'], p['const'], p['argc']) == q,
              f'S2 族参数 0x{lo:08x}（期望 {q}·实际 {(p["hi"], p["size"], p["nins"], p["ret"], p["vslot"], p["const"], p["argc"])}）')
        check(rd(raw, lo, 3) != b'\x6a\xff\x68', f'S2 0x{lo:08x} 无 SEH 序言形')
    slots = sorted(fp[lo]['vslot'] // 4 for lo in FAM)
    check(slots == list(range(147, 154)), f'S2 七体虚槽号＝147..153 七连槽（实际 {slots}）')
    for lo in FAM:
        p = fp[lo]
        say(f"  {FAMNAME[lo] or '(未名)':<22} 0x{lo:08x} [0x{lo:08x},0x{p['hi']:08x}) {p['size']}B/{p['nins']} 条·{p['ret']}"
            f"·能力虚槽 {p['vslot'] // 4}(vt+0x{p['vslot']:x})·逐员实参 (…,{p['const']}) 前置栈参 {p['argc']}")
    say('[PASS] S2 七体＝147=FUN_6f6809d0／148=FUN_6f680900／149=Unit_CanIssueWidgetPt／150=Unit_CanIssueWidgetTgt／'
        '151=Unit_CanIssuePt／152=Unit_CanIssueTgt／153=Unit_CanIssueImm（尾常量 3·SEH 全无）')

    # ── S3 同形互异字节面 ──
    say('')
    say('── S3 同形互异字节面（孪生体仅换逐员虚槽）──')
    for (a, b), expect in DIFFPIN:
        ba, bb = rd(raw, a, fp[a]['size']), rd(raw, b, fp[b]['size'])
        diff = sorted(i for i in range(min(len(ba), len(bb))) if ba[i] != bb[i]) if len(ba) == len(bb) else None
        check(diff == expect, f'S3 0x{a:08x}↔0x{b:08x} 互异偏移（期望 {expect}·实际 {diff}）')
        if diff is None:
            continue
        rel = call_rel_sites(raw, a, fp[a]['size'], 0x6f044150) & call_rel_sites(raw, b, fp[b]['size'], 0x6f044150)
        voff = fp[a]['vslot'] & 0xff
        vpos = [i for i in diff if ba[i] == voff]
        check(len(vpos) == 1 and bb[vpos[0]] == (fp[b]['vslot'] & 0xff) and rd(raw, a + vpos[0] - 2, 2).hex() == 'ff90'
              and rd(raw, b + vpos[0] - 2, 2).hex() == 'ff90', f'S3 0x{a:08x}↔0x{b:08x} 换槽字节（ff90 位移低字节）')
        rest = [i for i in diff if i not in vpos]
        check(all(i in rel for i in rest), f'S3 0x{a:08x}↔0x{b:08x} 余互异字节全在 FUN_6f044150 call rel32 内（{rest}）')
        say(f'[PASS] S3 0x{a:08x}↔0x{b:08x}＝互异 {len(diff)} 字节：换槽 1（0x{voff:02x}→0x{fp[b]["vslot"] & 0xff:02x}）'
            f'＋FUN_6f044150 rel32 位置差 {len(rest)}')

    # ── S4 两新体全形 ──
    for lo, sec in ((0x6f680900, 'S4a'), (0x6f6809d0, 'S4b')):
        spec = SPECS2[lo]
        body(raw, sec, lo, spec['hi'], spec['nins'], spec['seh'], spec['pad'], spec['sha'], TILES2[lo], spec['ret'], spec['nxt'])
    say('[PASS] S4 FUN_6f680900＝Unit_CanIssueTgt 换槽形（206B/70 条·ret 0x10·逐员 vt+0x250·含 0xdc 旗写 [0x6fbec278]）；'
        'FUN_6f6809d0＝Unit_CanIssuePt 换槽形（173B/66 条·ret 0x14·逐员 vt+0x24c·无旗写）')

    # ── S5 caller 谱 ──
    say('')
    say('── S5 七体 caller 全谱（E8／E9／imm32）──')
    for lo, cnt in zip(FAM, (7, 17, 6, 5, 14, 4, 2)):
        e8 = census(raw, 'S5', lo, CALLERS7[lo], FAMNAME[lo] or f'FUN_{lo:08x}')
        check(len(e8) == cnt, f'S5 0x{lo:08x} E8 站数（R431②/R433② 同值·期望 {cnt}·实际 {len(e8)}）')
        say(f'  0x{lo:08x} {FAMNAME[lo] or "(未名)":<22} E8 恰 {len(e8)} 站＝' + ' '.join(f'{s:08x}' for s in e8))

    # ── S6 站窗与宿主 ──
    say('')
    say('── S6 单元域两站实参窗＋六站宿主入口（最近填充边界回扫）──')
    for lo, hi, items, sec in WINDOWS2:
        tile(raw, lo, hi, items, sec)
    for site, host in STATION_HOSTS:
        got_host = entry_of(raw, site)
        check(got_host == host, f'S6 站 0x{site:08x} 宿主（期望 0x{host:08x}·实际 {got_host and hex(got_host)}）')
    say('[PASS] S6 FUN_6f680900 单元域两站 0x6f69df2e∈FUN_6f69deb0／0x6f69e0de∈FUN_6f69e060（e0261:192 键 0x15／0x14 内层体）'
        '＝实参 push &[rec+0xc]·push [rec+0x40]·push byte[evt+0x15]·push [evt+0x1c]·ecx=unit；'
        '查询类四站 0x6f2763a7∈FUN_6f276350／0x6f276843∈FUN_6f2767e0（900）·0x6f27644a∈FUN_6f2763f0／0x6f2768e6∈FUN_6f276880（9d0）')

    # ── S7 源码侧在库正名 join ──
    with open(ISSUE_CORE_PATH, 'r', encoding='utf-8') as f:
        ic = f.read()
    for tok in ('/// `Unit_CanIssuePt@0x6f680620`。', '/// `Unit_CanIssueTgt@0x6f680830`。', '/// `Unit_CanIssueImm@0x6f680540`。',
                '/// `Unit_CanIssueWidgetPt@0x6f6806d0`。', '/// `Unit_CanIssueWidgetTgt@0x6f680780`。'):
        check(tok in ic, f'S7 spell/issue_core.rs 在库名 join「{tok}」')
    check('0x6f680900' not in ic and '0x6f6809d0' not in ic and '6f680900' not in ic and '6f6809d0' not in ic,
          'S7 spell/issue_core.rs 零引用未名两体（真缺口坐实）')
    say('[PASS] S7 在库正名 join＝spell/issue_core.rs:116-125 五名在码；未名两体 0x6f680900/0x6f6809d0 源码零引用')

    say('')
    say(f'总计：{PASS} PASS / {FAIL} FAIL')
    return FAIL


if __name__ == '__main__':
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument('--write', action='store_true', help='写摘要文件')
    ap.add_argument('--check', action='store_true', help='复跑并核对摘要同哈希')
    args = ap.parse_args()

    rc = main()
    body_txt = '\n'.join(LINES) + '\n'
    if args.write:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(body_txt)
        h = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write 摘要落盘 {SUMMARY_PATH} sha256 {h}')
    if args.check:
        h_old = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        h_new = hashlib.sha256(body_txt.encode('utf-8')).hexdigest()
        same = h_old == h_new
        print(f'--check 摘要同哈希 = {same}（{h_new}）')
        if not same:
            rc = 1
    sys.exit(1 if rc else 0)
