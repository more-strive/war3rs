#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-AGG040-EV 探针（battle 台账 R439·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷＝零桥通道〕；--write 双跑同哈希）。

消费面＝battle 台账 R438 沿留移交（R437 沿留②④原样接转件）：
  ②「FUN_6f276040 体级（族带第四邻接体·观察级在档·caller 谱已补）」＋④「新薄壳 FUN_6f37ced0 体级（定位族第五薄壳观察）」。
查库对账＝两体在档仅观察级钉（R433②/④ 头·SEH·初值·闭包站；R435③ caller 谱）→体级为真缺口；R431/R432/R4323/R438 已把
查询类/聚合族铺成「七闭包（Unit_CanIssue 族·能力虚槽 147..153）×二源槽形」→本刀以族谱机械表收口：

  - **FUN_6f276040** [0x6f276040,0x6f2760cf) 143B/51 条·SEH 0x6f8cd548·ret 0xc（3 栈参）＝[this+0x1f4] 直读形聚合体·
    闭包 **Unit_CanIssueImm@0x6f680540（能力虚槽 153）**（站 0x6f276094·三 push {arg3,arg2,arg1}）＝族共性骨架
    （edi=0xdd→计数包裹 FUN_6f359d40→[this+0x1f4] 链走 {[elem+8] 逐员非空→闭包→返 0 即出 xor edi,edi／
    有符号 cmovl 取最小→[elem+4] 下链·jg 环}→[ebp-4]=-1→FUN_6f358930→返 edi）；E8 caller 恰 4 站
    {0x6f375f6b∈FUN_6f375ea0／0x6f3779ef∈FUN_6f377960／0x6f377af0∈FUN_6f377a50／0x6f37ceeb∈FUN_6f37ced0}·E9/imm32 零。
  - **FUN_6f37ced0** [0x6f37ced0,0x6f37cef4) 36B/13 条·无 SEH·ret 0x10（4 栈参）＝选择薄壳：`cmp [ebp+0x14],0`（selector＝
    末栈参）→三 push {arg3,arg2,arg1}→selector==0→FUN_6f276040（直读形）／≠0→FUN_6f276490（guard 形）＝**静态零引用体**
    （E8/E9/imm32 三通道全零·同 R435⑧ FUN_6f376e40 形）；邻体 FUN_6f37cf00（在档·E-0250 增补二十二）E8 恰 3 站复钉。
  - **族谱全表（机械）**＝聚合体 14 体＝七闭包 × {直读形 [this+0x1f4]／guard 形 [this+0x20c]}：
    153:{040,490}／151:{0d0,530}／149:{170,5e0}／150:{210,690}／152:{2b0,740}／148:{350,7e0}／147:{3f0,880}；
    SEH 作用域址按体地址序＝0x6f8cd548..0x6f8cd7b8 步距 0x30 十四帧；选择薄壳 7 体（cmp [ebp+disp],0→je 零支·ret 0x10..0x1c）＝
    6f37ced0{040,490}·6f3bee50{0d0,530}·6f3bee80{170,5e0}·6f3beeb0{210,690}·6f37cf00{2b0,740}·6f3beee0{350,7e0}
    ＝六体各取一对孪生；FUN_6f3bef10{350,880}＝混对（零支 350→槽 148·非零支 880→槽 147）＝槽 147 直读形 FUN_6f2763f0
    零直调（R431 负结论）的族谱成因。
转录口径＝族参数机械抽取＋两新体逐站全覆盖平铺（tile 由生成器自 capstone 线性流机械产出·零手抄）＋整体字节 sha256 锚。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-agg040-ev-r439.txt')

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




SPECS3 = {
    0x6f276040: dict(hi=0x6f2760cf, nins=51, seh=0x6f8cd548, pad=1, nxt=0x6f2760d0, ret='c20c00', sha='86618e172be02c8271e73048bbd4a93569a17d4d16946942b623db0274d0a5f1'),
    0x6f37ced0: dict(hi=0x6f37cef4, nins=13, seh=None, pad=12, nxt=0x6f37cf00, ret='c21000', sha='97c8933013533d1986b25a5e24db36a923c9f1c4553c7abc373a8c752765ea90'),
}
TILES3 = {
    0x6f276040: [  # FUN_6f276040
        (0x6f276040, 'p', '55'),
        (0x6f276041, 'p', '8bec'),
        (0x6f276043, 'p', '6aff', '序言 push -1（SEH）'),
        (0x6f276045, 'p', '6848d58c6f', 'SEH 作用域址 0x6f8cd548'),
        (0x6f27604a, 'p', '64a100000000'),
        (0x6f276050, 'p', '50'),
        (0x6f276051, 'p', '51'),
        (0x6f276052, 'p', '53'),
        (0x6f276053, 'p', '56'),
        (0x6f276054, 'p', '57'),
        (0x6f276055, 'p', 'a174a7b66f', 'cookie 0x6fb6a774'),
        (0x6f27605a, 'p', '33c5'),
        (0x6f27605c, 'p', '50'),
        (0x6f27605d, 'p', '8d45f4'),
        (0x6f276060, 'p', '64a300000000'),
        (0x6f276066, 'p', '8bf1', 'esi=this'),
        (0x6f276068, 'p', 'bfdd000000', 'edi=0xdd（初值·未识别）'),
        (0x6f27606d, 'c', 1865784640, '计数包裹 +1（inc [CGameUI+0x288]）'),
        (0x6f276072, 'p', '8bb6f4010000', 'esi=[this+0x1f4]（直读形源槽）'),
        (0x6f276078, 'p', 'c745fc00000000', '[ebp-4]=0'),
        (0x6f27607f, 'p', '85f6', 'test esi,esi'),
        (0x6f276081, 'j', ('7e', 1864851629), 'jle 空链→保持 0xdd'),
        (0x6f276083, 'p', '8b5d10', 'ebx=arg3（[ebp+0x10]）'),
        (0x6f276086, 'p', '8b4e08', 'ecx=[esi+8]（逐员）'),
        (0x6f276089, 'p', '85c9', 'test ecx,ecx'),
        (0x6f27608b, 'j', ('74', 1864851618), 'je 空员→下链'),
        (0x6f27608d, 'p', '53', 'push ebx（arg3）'),
        (0x6f27608e, 'p', 'ff750c', 'push arg2'),
        (0x6f276091, 'p', 'ff7508', 'push arg1'),
        (0x6f276094, 'c', 1869088064, 'call Unit_CanIssueImm@0x6f680540（能力虚槽 153·闭包站）'),
        (0x6f276099, 'p', '85c0', 'test eax,eax'),
        (0x6f27609b, 'j', ('74', 1864851627), 'je 返 0 即出'),
        (0x6f27609d, 'p', '3bc7', 'cmp eax,edi'),
        (0x6f27609f, 'p', '0f4cf8', 'cmovl edi,eax（有符号取最小）'),
        (0x6f2760a2, 'p', '8b7604', 'esi=[esi+4]（下链）'),
        (0x6f2760a5, 'p', '85f6', 'test esi,esi'),
        (0x6f2760a7, 'j', ('7f', 1864851590), 'jg 环'),
        (0x6f2760a9, 'j', ('eb', 1864851629)),
        (0x6f2760ab, 'p', '33ff', 'xor edi,edi（受理即出）'),
        (0x6f2760ad, 'p', 'c745fcffffffff', '[ebp-4]=-1'),
        (0x6f2760b4, 'c', 1865779504, '计数包裹 −1（dec）'),
        (0x6f2760b9, 'p', '8bc7', 'mov eax,edi'),
        (0x6f2760bb, 'p', '8b4df4'),
        (0x6f2760be, 'p', '64890d00000000', 'SEH 链复原'),
        (0x6f2760c5, 'p', '59'),
        (0x6f2760c6, 'p', '5f'),
        (0x6f2760c7, 'p', '5e'),
        (0x6f2760c8, 'p', '5b'),
        (0x6f2760c9, 'p', '8be5'),
        (0x6f2760cb, 'p', '5d'),
        (0x6f2760cc, 'p', 'c20c00', 'ret 0xc（返最小错误码）'),
    ],
    0x6f37ced0: [  # FUN_6f37ced0
        (0x6f37ced0, 'p', '55'),
        (0x6f37ced1, 'p', '8bec'),
        (0x6f37ced3, 'p', '837d1400', 'cmp arg4（[ebp+0x14]）,0（selector）'),
        (0x6f37ced7, 'p', 'ff7510', 'push arg3'),
        (0x6f37ceda, 'p', 'ff750c', 'push arg2'),
        (0x6f37cedd, 'p', 'ff7508', 'push arg1'),
        (0x6f37cee0, 'j', ('74', 1865928427), 'je selector==0→直读形'),
        (0x6f37cee2, 'c', 1864852624, 'call FUN_6f276490（guard 形·三参）'),
        (0x6f37cee7, 'p', '5d'),
        (0x6f37cee8, 'p', 'c21000', 'ret 0x10'),
        (0x6f37ceeb, 'c', 1864851520, 'call FUN_6f276040（直读形·三参）'),
        (0x6f37cef0, 'p', '5d'),
        (0x6f37cef1, 'p', 'c21000', 'ret 0x10'),
    ],
}
CALLERS3 = {
    0x6f276040: [0x6f375f6b, 0x6f3779ef, 0x6f377af0, 0x6f37ceeb],
    0x6f37ced0: [],
    0x6f37cf00: [0x6f3a4c45, 0x6f3a64e7, 0x6f3a6e65],
}
AGG14 = [0x6f276040, 0x6f2760d0, 0x6f276170, 0x6f276210, 0x6f2762b0, 0x6f276350, 0x6f2763f0, 0x6f276490, 0x6f276530, 0x6f2765e0, 0x6f276690, 0x6f276740, 0x6f2767e0, 0x6f276880]
SHELL7 = [0x6f37ced0, 0x6f3bee50, 0x6f3bee80, 0x6f3beeb0, 0x6f3beee0, 0x6f3bef10, 0x6f37cf00]
CLOSURE_SLOT = {0x6f680540: 153, 0x6f680620: 151, 0x6f6806d0: 149, 0x6f680780: 150, 0x6f680830: 152, 0x6f680900: 148, 0x6f6809d0: 147}
AGGPIN = {
    0x6f276040: (0x6f2760cf, 143, 51, 0x6f8cd548, '1f4', 0x6f680540, 0x6f276094, 3, 'ret 0xc'),
    0x6f2760d0: (0x6f276165, 149, 53, 0x6f8cd578, '1f4', 0x6f680620, 0x6f27612a, 5, 'ret 0x14'),
    0x6f276170: (0x6f276208, 152, 54, 0x6f8cd5a8, '1f4', 0x6f6806d0, 0x6f2761cd, 6, 'ret 0x18'),
    0x6f276210: (0x6f2762a5, 149, 53, 0x6f8cd5d8, '1f4', 0x6f680780, 0x6f27626a, 5, 'ret 0x14'),
    0x6f2762b0: (0x6f276342, 146, 52, 0x6f8cd608, '1f4', 0x6f680830, 0x6f276307, 4, 'ret 0x10'),
    0x6f276350: (0x6f2763e2, 146, 52, 0x6f8cd638, '1f4', 0x6f680900, 0x6f2763a7, 4, 'ret 0x10'),
    0x6f2763f0: (0x6f276485, 149, 53, 0x6f8cd668, '1f4', 0x6f6809d0, 0x6f27644a, 5, 'ret 0x14'),
    0x6f276490: (0x6f27652b, 155, 54, 0x6f8cd698, '20c', 0x6f680540, 0x6f2764f0, 3, 'ret 0xc'),
    0x6f276530: (0x6f2765d1, 161, 56, 0x6f8cd6c8, '20c', 0x6f680620, 0x6f276596, 5, 'ret 0x14'),
    0x6f2765e0: (0x6f276684, 164, 57, 0x6f8cd6f8, '20c', 0x6f6806d0, 0x6f276649, 6, 'ret 0x18'),
    0x6f276690: (0x6f276731, 161, 56, 0x6f8cd728, '20c', 0x6f680780, 0x6f2766f6, 5, 'ret 0x14'),
    0x6f276740: (0x6f2767de, 158, 55, 0x6f8cd758, '20c', 0x6f680830, 0x6f2767a3, 4, 'ret 0x10'),
    0x6f2767e0: (0x6f27687e, 158, 55, 0x6f8cd788, '20c', 0x6f680900, 0x6f276843, 4, 'ret 0x10'),
    0x6f276880: (0x6f276921, 161, 56, 0x6f8cd7b8, '20c', 0x6f6809d0, 0x6f2768e6, 5, 'ret 0x14'),
}
SHELLPIN = {
    0x6f37ced0: (0x6f37cef4, 36, 13, '97c8933013533d1986b25a5e24db36a923c9f1c4553c7abc373a8c752765ea90', 20, 'ret 0x10', 0x6f276490, 0x6f276040, 0x6f37ceeb, 0x6f37ceeb),
    0x6f3bee50: (0x6f3bee7a, 42, 15, '0720fcf035c8e16f724954e1e83d82cd1fbab7ed39bef83efb494898c6179c1e', 28, 'ret 0x18', 0x6f276530, 0x6f2760d0, 0x6f3bee71, 0x6f3bee71),
    0x6f3bee80: (0x6f3beead, 45, 16, '900f3b8cb10a171f0a3587d4e1131c103ab239be9bf7a5ff1527adf66be6bd90', 32, 'ret 0x1c', 0x6f2765e0, 0x6f276170, 0x6f3beea4, 0x6f3beea4),
    0x6f3beeb0: (0x6f3beeda, 42, 15, 'a7cf4ec73c0e47f77d62048994032a8fb97f88244c64f4d760cdf78b6be7983e', 28, 'ret 0x18', 0x6f276690, 0x6f276210, 0x6f3beed1, 0x6f3beed1),
    0x6f3beee0: (0x6f3bef07, 39, 14, '7db24a88157656ddec5a2b544c248325222e313ed3036c3f76946808eae99ba0', 24, 'ret 0x14', 0x6f2767e0, 0x6f276350, 0x6f3beefe, 0x6f3beefe),
    0x6f3bef10: (0x6f3bef46, 54, 19, 'cc6d8ef07b67f8725189b8bdf9aafad9a189bba5e3d477a698a2a67e220deaaa', 28, 'ret 0x18', 0x6f276880, 0x6f276350, 0x6f3bef31, 0x6f3bef3d),
    0x6f37cf00: (0x6f37cf27, 39, 14, 'e7c9037d3fb6e11e884b9cbaa2a7894a4dc62585f9a82a7fa5b042d5f3fed18a', 24, 'ret 0x14', 0x6f276740, 0x6f2762b0, 0x6f37cf1e, 0x6f37cf1e),
}
AGGPAIR = {
    0x6f680540: (0x6f276040, 0x6f276490),
    0x6f680620: (0x6f2760d0, 0x6f276530),
    0x6f6806d0: (0x6f276170, 0x6f2765e0),
    0x6f680780: (0x6f276210, 0x6f276690),
    0x6f680830: (0x6f2762b0, 0x6f276740),
    0x6f680900: (0x6f276350, 0x6f2767e0),
    0x6f6809d0: (0x6f2763f0, 0x6f276880),
}


def nearest_prologue_entry(data, site):
    """站址宿主入口＝最近 16 字节对齐的 `55 8b ec` 序言回扫（.text 函数入口在本镜像恒 16 对齐）。
    不采「前一字节 0xCC」填充边界法：call rel32 编码内可含 0xCC 字节（伪边界）、相邻函数可无填充（漏边界）。
    无序言体（如 0x6f6347f0 `56 8bf1`）不适用＝例外登记。"""
    q = site & ~15
    while q > site - 0x8000 and q > 0:
        if rd(data, q, 3) == b'\x55\x8b\xec':
            return q
        q -= 16
    return None


def linear_reaches(data, entry, site):
    """entry→site 线性反汇编须恰对齐于站址。"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    ins = list(md.disasm(rd(data, entry, site - entry), entry))
    return bool(ins) and ins[-1].address + ins[-1].size == site


EXPECT_HOSTS3 = [  # (站, 在档宿主入口, 在档码域上界)——R429⑥-b／R435①③④ 在档体界
    (0x6f375f6b, 0x6f375ea0, 0x6f376015), (0x6f3779ef, 0x6f377960, 0x6f377a4f), (0x6f377af0, 0x6f377a50, 0x6f377b87),
    (0x6f37ceeb, 0x6f37ced0, 0x6f37cef4), (0x6f3a4c45, 0x6f3a4af0, 0x6f3a4fde), (0x6f3a64e7, 0x6f3a62a0, 0x6f3a6a67),
    (0x6f3a6e65, 0x6f3a6af0, 0x6f3a7098),
]


def agg_params(data, lo):
    """聚合体参数机械抽取：体界/条数/SEH 作用域址/源槽形/闭包与站/闭包前连 push 数/ret 形。"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    n, end = count_ins(data, lo)
    b = rd(data, lo, end - lo)
    seh = rd32(data, lo + 6) if rd(data, lo + 3, 3) == b'\x6a\xff\x68' else None
    src = '1f4' if b.count(bytes.fromhex('f4010000')) == 1 and b.count(bytes.fromhex('0c020000')) == 0 else (
        '20c' if b.count(bytes.fromhex('0c020000')) == 2 and b.count(bytes.fromhex('f4010000')) == 0 else '?')
    ins = list(md.disasm(b, lo))
    closure = csite = None
    nargs = 0
    for k, i in enumerate(ins):
        if i.mnemonic == 'call' and i.bytes[0] == 0xE8 and 0x6f680540 <= call_target(data, i.address) < 0x6f680a80:
            closure, csite = call_target(data, i.address), i.address
            j = k - 1
            while j >= 0 and ins[j].mnemonic == 'push':
                nargs += 1
                j -= 1
            break
    return dict(hi=end, size=end - lo, nins=n, seh=seh, src=src, closure=closure, csite=csite, nargs=nargs,
                ret='ret ' + ins[-1].op_str)


def shell_params(data, lo):
    """选择薄壳参数机械抽取：体界/条数/sha/cmp 栈位移/ret 形/非零支与零支目标（je 落点＝零支 call 站）。"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    n, end = count_ins(data, lo)
    ins = list(md.disasm(rd(data, lo, end - lo), lo))
    disp = None
    for i in ins:
        if i.mnemonic == 'cmp' and i.op_str.startswith('dword ptr [ebp + 0x') and i.op_str.endswith('], 0'):
            disp = int(i.op_str[len('dword ptr [ebp + 0x'):-len('], 0')], 16)
            break
    calls = [i for i in ins if i.mnemonic == 'call' and i.bytes[0] == 0xE8]
    jes = [i for i in ins if i.mnemonic == 'je']
    rets = sorted({'ret ' + i.op_str for i in ins if i.mnemonic == 'ret'})
    return dict(hi=end, size=end - lo, nins=n, sha=hashlib.sha256(rd(data, lo, end - lo)).hexdigest(), disp=disp,
                ret=rets[0] if len(rets) == 1 else rets,
                t_nz=call_target(data, calls[0].address) if calls else None, nz_site=calls[0].address if calls else None,
                t_z=call_target(data, calls[1].address) if len(calls) > 1 else None,
                je_to=jes[0].operands[0].imm if jes else None, z_site=calls[1].address if len(calls) > 1 else None)


def main():
    global PASS, FAIL
    with open(GAME_DLL, 'rb') as f:
        raw = f.read()
    say('BATTLE-AGG040-EV（battle 台账 R439）＝R438 沿留②④清账＝FUN_6f276040 体级＋FUN_6f37ced0 体级＋查询类/聚合族族谱机械表')
    got = hashlib.sha256(raw).hexdigest()
    check(got == EXPECTED_SHA, f'S0 基准哈希 Game.dll（期望 {EXPECTED_SHA}·实际 {got}）')
    load_sections(raw)
    say(f'[PASS] S0 基准哈希 = {EXPECTED_SHA[:16]}…')

    # ── S1 FUN_6f276040 全形 ──
    spec = SPECS3[0x6f276040]
    body(raw, 'S1', 0x6f276040, spec['hi'], spec['nins'], spec['seh'], spec['pad'], spec['sha'], TILES3[0x6f276040],
         spec['ret'], spec['nxt'])
    e8 = census(raw, 'S1', 0x6f276040, CALLERS3[0x6f276040], '直读形聚合体')
    check(len(e8) == 4, f'S1 E8 站数（R435③ 同值·期望 4·实际 {len(e8)}）')
    for site, host, end in EXPECT_HOSTS3[:4]:
        got_host = nearest_prologue_entry(raw, site)
        check(got_host == host and host % 16 == 0 and linear_reaches(raw, host, site) and host <= site < end,
              f'S1 站 0x{site:08x} 宿主（在档期望 0x{host:08x}·码域上界 0x{end:08x}·最近对齐序言回扫 {got_host and hex(got_host)}）')
    say('[PASS] S1 FUN_6f276040＝[this+0x1f4] 直读形聚合体·闭包 Unit_CanIssueImm@0x6f680540（能力虚槽 153·站 0x6f276094·'
        '三 push {arg3,arg2,arg1}）·ret 0xc；caller 恰 4 站＝0x6f375f6b∈FUN_6f375ea0／0x6f3779ef∈FUN_6f377960／'
        '0x6f377af0∈FUN_6f377a50／0x6f37ceeb∈FUN_6f37ced0；E9/imm32 零')

    # ── S2 FUN_6f37ced0 全形＋静态零引用＋邻体 ──
    spec = SPECS3[0x6f37ced0]
    body(raw, 'S2', 0x6f37ced0, spec['hi'], spec['nins'], spec['seh'], spec['pad'], spec['sha'], TILES3[0x6f37ced0],
         spec['ret'], spec['nxt'])
    census(raw, 'S2', 0x6f37ced0, [], '薄壳')
    check(scan_imm(raw, 0x6f37ced0) == [], 'S2 FUN_6f37ced0 imm32 全文件零引用（静态零引用·三通道）')
    pin_int3(raw, 0x6f37cef4, 0x6f37cf00, 'S2 [0x6f37cef4,0x6f37cf00) CC×12 填充')
    sh = shell_params(raw, 0x6f37cf00)
    check((sh['hi'], sh['size'], sh['nins'], sh['disp'], sh['ret'], sh['t_nz'], sh['t_z']) ==
          (0x6f37cf27, 0x27, 14, 0x18, 'ret 0x14', 0x6f276740, 0x6f2762b0), f'S2 邻体 FUN_6f37cf00 族参数（实际 {sh}）')
    census(raw, 'S2', 0x6f37cf00, CALLERS3[0x6f37cf00], '邻体薄壳 FUN_6f37cf00')
    for site, host, end in EXPECT_HOSTS3[4:]:
        got_host = nearest_prologue_entry(raw, site)
        check(got_host == host and host % 16 == 0 and linear_reaches(raw, host, site) and host <= site < end,
              f'S2 站 0x{site:08x} 宿主（在档期望 0x{host:08x}·码域上界 0x{end:08x}·最近对齐序言回扫 {got_host and hex(got_host)}）')
    say('[PASS] S2 FUN_6f37ced0＝选择薄壳（cmp [ebp+0x14],0→三 push→selector==0→FUN_6f276040／≠0→FUN_6f276490·ret 0x10）'
        '＝**静态零引用体**（E8/E9/imm32 三通道全零）；邻体 FUN_6f37cf00 [0x6f37cf00,0x6f37cf27) 39B/14 条 ret 0x14'
        '（[ebp+0x18]→{740,2b0}）E8 恰 3 站复钉')

    # ── S3 族谱全表 ──
    say('')
    say('── S3 族谱机械表＝聚合体 14 体（七闭包×二源槽形）＋选择薄壳 7 体 ──')
    ap = {lo: agg_params(raw, lo) for lo in AGG14}
    for lo in AGG14:
        p = ap[lo]
        q = AGGPIN[lo]
        check((p['hi'], p['size'], p['nins'], p['seh'], p['src'], p['closure'], p['csite'], p['nargs'], p['ret']) == q,
              f'S3 聚合体 0x{lo:08x} 参数（期望 {q}·实际 {tuple(p.values())}）')
        say(f"  AGG 0x{lo:08x} [{lo:#x},0x{p['hi']:08x}) {p['size']}B/{p['nins']} 条·{p['ret']}·SEH 0x{p['seh']:08x}·"
            f"源 [{'this+0x1f4] 直读' if p['src'] == '1f4' else '[this+0x20c] guard'}·闭包 0x{p['closure']:08x}"
            f"（能力虚槽 {CLOSURE_SLOT[p['closure']]}）@0x{p['csite']:08x}·闭包前连 push {p['nargs']}")
    sehs = [ap[lo]['seh'] for lo in AGG14]
    check(sehs == [0x6f8cd548 + 0x30 * k for k in range(14)], f'S3 SEH 作用域址带（期望 0x6f8cd548..0x6f8cd7b8 步距 0x30·实际 {[hex(s) for s in sehs]}）')
    pairs = {}
    for lo in AGG14:
        p = ap[lo]
        pairs.setdefault(p['closure'], {})[p['src']] = lo
    check({c: (v.get('1f4'), v.get('20c')) for c, v in pairs.items()} == AGGPAIR,
          f'S3 七闭包×二源槽形配对（期望 {AGGPAIR}·实际 {pairs}）')
    check(all(len(v) == 2 for v in pairs.values()), 'S3 每闭包恰一直读形一 guard 形')
    sp = {lo: shell_params(raw, lo) for lo in SHELL7}
    mixed = []
    for lo in SHELL7:
        p = sp[lo]
        q = SHELLPIN[lo]
        check((p['hi'], p['size'], p['nins'], p['sha'], p['disp'], p['ret'], p['t_nz'], p['t_z'], p['je_to'], p['z_site']) == q,
              f'S3 薄壳 0x{lo:08x} 参数（期望 {q}·实际 {tuple(p.values())}）')
        check(p['nz_site'] < p['je_to'] <= p['z_site'],
              f'S3 薄壳 0x{lo:08x} je 落点在零支内（非零支 call 站之后·零支 call 站之前或恰其站）')
        check(p['t_z'] in AGG14 and p['t_nz'] in AGG14 and ap[p['t_z']]['src'] == '1f4' and ap[p['t_nz']]['src'] == '20c',
              f'S3 薄壳 0x{lo:08x} 两支＝{{直读形, guard 形}}')
        if ap[p['t_z']]['closure'] != ap[p['t_nz']]['closure']:
            mixed.append((lo, CLOSURE_SLOT[ap[p['t_z']]['closure']], CLOSURE_SLOT[ap[p['t_nz']]['closure']]))
        say(f"  SHELL 0x{lo:08x} [{lo:#x},0x{p['hi']:08x}) {p['size']}B/{p['nins']} 条·{p['ret']}·cmp [ebp+0x{p['disp']:x}],0"
            f"→零支 0x{p['t_z']:08x}／非零支 0x{p['t_nz']:08x}·sha256 {p['sha'][:16]}…")
    check(mixed == [(0x6f3bef10, 148, 147)], f'S3 混对薄壳恰 FUN_6f3bef10（零支→槽 148·非零支→槽 147·实际 {mixed}）')
    check(ap[0x6f276040]['closure'] == 0x6f680540 and ap[0x6f276490]['closure'] == 0x6f680540
          and sp[0x6f37ced0]['t_z'] == 0x6f276040 and sp[0x6f37ced0]['t_nz'] == 0x6f276490,
          'S3 {FUN_6f276040,FUN_6f276490}＝槽 153 Unit_CanIssueImm 对＝薄壳 FUN_6f37ced0 两支')
    check(scan_rel(raw, 0xE8, 0x6f2763f0) == [] and scan_rel(raw, 0xE9, 0x6f2763f0) == [] and scan_imm(raw, 0x6f2763f0) == [],
          'S3 槽 147 直读形 FUN_6f2763f0 三通道零引用（R431 负结论复钉）')
    say('[PASS] S3 族谱＝153:{040,490}／151:{0d0,530}／149:{170,5e0}／150:{210,690}／152:{2b0,740}／148:{350,7e0}／'
        '147:{3f0,880}；SEH 带 14 帧；薄壳七体六孪生一混对（FUN_6f3bef10{350,880}）')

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
