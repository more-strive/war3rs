#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-SETTER-EV 探针（battle 台账 R437·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷＝驱动未运行·零桥通道〕；--write 双跑同哈希）。

消费面＝battle 台账 R435 沿留移交⑤「三 setter 与 FUN_6f377a50 下游（R429② 原样）」＋⑥「FUN_6f635190 参数面（R429③ 原样）」：

  - ①三 setter＝FUN_6f3b3a60（→+0x18/+0x1c）／FUN_6f3b3ac0（→+0x20/+0x24）／FUN_6f3b3a90（→+0x28/+0x2c）
    三体同构 46B/18 条·thiscall·ret 4（1 栈参源对象·可空）：this+{d,d+4} ← 源非空 ? {[源+0xc],[源+0x10]} : {-1,-1}
    （R429 观察钉只记每体首槽·本刀补齐＝每体写**两个 dword**·空支双 −1 与构造初值同值）；
    三体 E8 caller 各恰 1 站、全在 FUN_6f377a50；E9/imm32 全零。
  - ②FUN_6f377a50（UI 域 realize 分派体 FUN_6f3752c0 的 kind∈{2,4,6,0x100} 臂）[0x6f377a50,0x6f377b87) 311B/110 条·ret 0x14
    ＝5 栈参；E8 caller 恰 1 站 0x6f3753bd（分派体·五参 (arg1,arg2,arg3,arg4,arg5)）·E9/imm32 全零。
    形＝FindButton([CGameUI+0x3c8],arg1,arg2)→selector=btn?[btn+0x5b8]:0 ∧ bit10(arg3)==0→计数包裹内
    kind==0x100：selector?FUN_6f276740:FUN_6f2762b0（四参 arg2,槽,arg4,arg5）／否则 selector?FUN_6f276490:FUN_6f276040
    （三参 arg2,槽,arg4）→r!=0＝错误路径（主选单位→FUN_6f668e40 种族取器·**第三栈参恒 push 0**〔其余三臂为
    [owner+0x260]〕→FUN_6f34fc10）返 0／r==0＝成功路径：rec=[CGameUI+0x210]→[rec+0xc]=arg1·[rec+0x10]=arg2·
    [rec+0x14]=arg3→三 setter(arg1／arg5／主选单位 FUN_6f272380(sel))→**FUN_6f356ac0(CGameUI, rec, 1)**
    （输入处理器切换体·handler_stack.rs:28 join）→返 1。
  - ③this 身份链（R435「+0x210 帧」命名勘正候选的依据）＝CGameUI 构造体 FUN_6f349fa0（CGameUI.cpp 行 0x204..0x20a）
    逐行 new＋构造器＋槽存（存站后于 alloc）：行 0x204/尺寸 0x34/FUN_6f371a30→vt 0x6f98e0ec .?AVCSelectMode@@→
    [CGameUI+0x214]（存站 0x6f34b456）／**行 0x205/尺寸 0x38/FUN_6f34b7d0→vt 0x6f98be80 .?AVCTargetMode@@→
    [CGameUI+0x210]（存站 0x6f34b4ae）**／行 0x206/0xc→vt 0x6f98beb0 .?AVCDragSelectMode@@→+0x218／行 0x207/0xc→
    vt 0x6f98bee0 .?AVCDragScrollMode@@→+0x21c／行 0x208/0x14/FUN_6f3c29b0→vt 0x6f99556c→+0x220／行 0x209/0xc→
    vt 0x6f98bf10 .?AVCSignalMode@@→+0x224。
    **CTargetMode 构造器 FUN_6f34b7d0 全形 140B/35 条**＝基构造 FUN_6f055c90→vt←0x6f98be80→[this+0xc]=0·
    [this+0x10]=[0x6fa4a5d8]（＝0x000d0142 哨兵·layout_anchors.rs ABILITY_SENTINEL join·348 静态订单表外）·
    [this+0x14]=0·**[this+0x18..0x2c] 六 dword 全 −1**·[this+0x30]=0＝三 setter 所写六槽的构造初值＝空支 −1 同值。
  - ④下游读方（分发核 FUN_6f3a62a0·this＝[CGameUI+0x210]＝CTargetMode 实例·edi=this）＝push [edi+0x10]/[edi+0xc]
    →FindButton（与各臂 (arg1,arg2) 同形）／[edi+0x14]>>25&1／[edi+0x14]&0x3ff＝kind（R429「kind 切换」读法坐实为
    读回 CTargetMode 记录）；FUN_6f356ac0 全形 298B/101 条·ret 8·E8 恰 28 站（零 E9/imm32）＋handler_stack.rs 锚 join。
  - ⑤FUN_6f635190 参数面＝体 43B/14 条·裸 ret·零栈参·thiscall（ecx=this：word [this+0x2e]&0x8000 门→
    FUN_6f30e9a0 在局门→[[[0x6fbe4238]+0x34]+0x24]&1 门；R407/e0264 g1 在档·本刀复钉）；E8 恰 47 站·E9/imm32 全零
    ＝逐站 ecx 两级回溯（站→ecx 写方→其源寄存器/栈槽上一写方·站前零 call 间隔）；this＝CUnit 静态坐实＝
    **CUnit vt 槽 45(+0xb4)=FUN_6f67ff40 与槽 61(+0xf4)=FUN_6f662870 体首站 ecx=入口 this 直调**；入口 this 直传共 5 站
    （另 FUN_6f67fb00／FUN_6f6b8c00／无序言体 0x6f6347f0——后者＝55 8b ec 回扫盲区，其邻体 vt 槽 94(+0x178)=
    FUN_6f6347e0＝[this+0x40] 出参 getter·CWidget/CSelectable/CItem/CUnit/CCaptainAI 五类共享·非 FUN_6f635190 宿主）。
  - ⑥勘正候选（登记不翻原文·归各域窗裁定）＝(a) R429⑥「[ebp+0xc]=arg2=光标信息对象」——核内 [ebp+0xc] 入口为
    int 类型码（cmp esi,4／cmp esi,1），随后经换算体 FUN_6f1d5720(&[ebp+0xc],arg1)（型签门 FUN_6f02fbf0·引用计数持有）持有 arg1（事件记录对象）后
    槽复用，站 0x6f3a646a 的 ecx＝arg1 记录对象（非入口 arg2）；(b) R435「[CGameUI+0x210] 帧／[+0x214] 帧」→
    字节面＝CTargetMode／CSelectMode 实例（非帧）；(c) R429⑥「下游三体…纯字段 setter·this+0x18/0x20/0x28」→每体双槽。
转录口径＝逐站全覆盖平铺（tile 由生成器自 capstone 线性流机械产出·零手抄）＋整体字节 sha256 锚＋capstone 条数/体界复核。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-setter-ev-r437.txt')
ORDER_TABLE_PATH = os.path.join('crates', 'war3', 'src', 'world_runtime', 'spell', 'order_table.rs')
LAYOUT_ANCHORS_PATH = os.path.join('crates', 'war3', 'src', 'game_input', 'layout_anchors.rs')
HANDLER_STACK_PATH = os.path.join('crates', 'war3', 'src', 'game_input', 'handler_stack.rs')

PASS = 0
FAIL = 0
LINES = []

FIVE_CLASSES = ('.?AVCWidget@@', '.?AVCSelectable@@', '.?AVCItem@@', '.?AVCUnit@@', '.?AVCCaptainAI@@')
nm_unit = '.?AVCUnit@@'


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


SPECS = {
    0x6f3b3a60: dict(nins=18, seh=None, pad=2, nxt=0x6f3b3a90, ret='c20400', sha='d22c1381e024f9ffe43b2bb972dc79d418caf4054a81ef770edac1cf3d2049ab'),
    0x6f3b3ac0: dict(nins=18, seh=None, pad=2, nxt=0x6f3b3af0, ret='c20400', sha='f5f36c3370f9de399fa2aa4b20baf7a5c5ddf32b63803c4042839c25a6580fa3'),
    0x6f3b3a90: dict(nins=18, seh=None, pad=2, nxt=0x6f3b3ac0, ret='c20400', sha='be086212bb6ccfcce390ca48d4d40646577e801fa970a88e9ef8e33430c7a7fb'),
    0x6f377a50: dict(nins=110, seh=None, pad=9, nxt=0x6f377b90, ret='c21400', sha='a6830704374dc34d8562ed666efc60a56519a1167c2702719d6cf8c85aafa78c'),
    0x6f34b7d0: dict(nins=35, seh=0x6f8d9550, pad=4, nxt=None, ret='c3', sha='a152a8000137ce56bd4fb42efe9ed2707efdfbd4f8b93ec0f1f2c38b5fb6e2df'),
    0x6f356ac0: dict(nins=101, seh=None, pad=6, nxt=0x6f356bf0, ret='c20800', sha='41b8b831d40731d21d5bbd012106b359cc35917e356de3ee738a00ac1fe4723b'),
    0x6f635190: dict(nins=14, seh=None, pad=5, nxt=None, ret='c3', sha='bb763a49618d7929776a8915d32b3f54ee9034d7838ca65dc8ad215d553905fa'),
}


TILES = {
    0x6f3b3a60: [  # FUN_6f3b3a60
        (0x6f3b3a60, 'p', '55'),
        (0x6f3b3a61, 'p', '8bec'),
        (0x6f3b3a63, 'p', '8b4508', 'eax=源对象（可空）'),
        (0x6f3b3a66, 'p', '85c0'),
        (0x6f3b3a68, 'j', ('74', 1866152559), '空→−1 支'),
        (0x6f3b3a6a, 'p', '8b500c', 'edx=[源+0xc]（对·低）'),
        (0x6f3b3a6d, 'j', ('eb', 1866152562)),
        (0x6f3b3a6f, 'p', '83caff', 'edx=−1（空支）'),
        (0x6f3b3a72, 'p', '895118', '[this+0x18]=对·低'),
        (0x6f3b3a75, 'p', '85c0'),
        (0x6f3b3a77, 'j', ('74', 1866152579)),
        (0x6f3b3a79, 'p', '8b4010', 'eax=[源+0x10]（对·高）'),
        (0x6f3b3a7c, 'p', '89411c', '[this+0x1c]=对·高'),
        (0x6f3b3a7f, 'p', '5d'),
        (0x6f3b3a80, 'p', 'c20400', 'ret 4（1 栈参）'),
        (0x6f3b3a83, 'p', 'c7411cffffffff', '[this+0x1c]=−1（空支）'),
        (0x6f3b3a8a, 'p', '5d'),
        (0x6f3b3a8b, 'p', 'c20400'),
    ],
    0x6f3b3ac0: [  # FUN_6f3b3ac0
        (0x6f3b3ac0, 'p', '55'),
        (0x6f3b3ac1, 'p', '8bec'),
        (0x6f3b3ac3, 'p', '8b4508', 'eax=源对象（可空）'),
        (0x6f3b3ac6, 'p', '85c0'),
        (0x6f3b3ac8, 'j', ('74', 1866152655), '空→−1 支'),
        (0x6f3b3aca, 'p', '8b500c', 'edx=[源+0xc]（对·低）'),
        (0x6f3b3acd, 'j', ('eb', 1866152658)),
        (0x6f3b3acf, 'p', '83caff', 'edx=−1（空支）'),
        (0x6f3b3ad2, 'p', '895120', '[this+0x20]=对·低'),
        (0x6f3b3ad5, 'p', '85c0'),
        (0x6f3b3ad7, 'j', ('74', 1866152675)),
        (0x6f3b3ad9, 'p', '8b4010', 'eax=[源+0x10]（对·高）'),
        (0x6f3b3adc, 'p', '894124', '[this+0x24]=对·高'),
        (0x6f3b3adf, 'p', '5d'),
        (0x6f3b3ae0, 'p', 'c20400', 'ret 4（1 栈参）'),
        (0x6f3b3ae3, 'p', 'c74124ffffffff', '[this+0x24]=−1（空支）'),
        (0x6f3b3aea, 'p', '5d'),
        (0x6f3b3aeb, 'p', 'c20400'),
    ],
    0x6f3b3a90: [  # FUN_6f3b3a90
        (0x6f3b3a90, 'p', '55'),
        (0x6f3b3a91, 'p', '8bec'),
        (0x6f3b3a93, 'p', '8b4508', 'eax=源对象（可空）'),
        (0x6f3b3a96, 'p', '85c0'),
        (0x6f3b3a98, 'j', ('74', 1866152607), '空→−1 支'),
        (0x6f3b3a9a, 'p', '8b500c', 'edx=[源+0xc]（对·低）'),
        (0x6f3b3a9d, 'j', ('eb', 1866152610)),
        (0x6f3b3a9f, 'p', '83caff', 'edx=−1（空支）'),
        (0x6f3b3aa2, 'p', '895128', '[this+0x28]=对·低'),
        (0x6f3b3aa5, 'p', '85c0'),
        (0x6f3b3aa7, 'j', ('74', 1866152627)),
        (0x6f3b3aa9, 'p', '8b4010', 'eax=[源+0x10]（对·高）'),
        (0x6f3b3aac, 'p', '89412c', '[this+0x2c]=对·高'),
        (0x6f3b3aaf, 'p', '5d'),
        (0x6f3b3ab0, 'p', 'c20400', 'ret 4（1 栈参）'),
        (0x6f3b3ab3, 'p', 'c7412cffffffff', '[this+0x2c]=−1（空支）'),
        (0x6f3b3aba, 'p', '5d'),
        (0x6f3b3abb, 'p', 'c20400'),
    ],
    0x6f377a50: [  # FUN_6f377a50
        (0x6f377a50, 'p', '55'),
        (0x6f377a51, 'p', '8bec'),
        (0x6f377a53, 'p', '83ec08'),
        (0x6f377a56, 'p', '53'),
        (0x6f377a57, 'p', '56'),
        (0x6f377a58, 'p', '8bf1', 'esi=this'),
        (0x6f377a5a, 'p', '8b0d3842be6f', 'mov ecx,[0x6fbe4238]（CGameState）'),
        (0x6f377a60, 'p', '57'),
        (0x6f377a61, 'p', '8975fc'),
        (0x6f377a64, 'p', '0fb74128', 'movzx eax,word[ecx+0x28]（本机槽）'),
        (0x6f377a68, 'p', '50'),
        (0x6f377a69, 'c', 1864119088, '槽表取器'),
        (0x6f377a6e, 'p', '8bce'),
        (0x6f377a70, 'p', '8b5834', 'ebx=[eax+0x34]（选集容器）'),
        (0x6f377a73, 'c', 1866040608, 'CGameUI 取器'),
        (0x6f377a78, 'p', 'ff750c', 'push arg2'),
        (0x6f377a7b, 'p', '8945f8', '[ebp-8]=CGameUI'),
        (0x6f377a7e, 'p', 'ff7508', 'push arg1'),
        (0x6f377a81, 'p', '8b88c8030000', 'mov ecx,[eax+0x3c8]（命令栏）'),
        (0x6f377a87, 'c', 1866041680, '查按钮 FindButton'),
        (0x6f377a8c, 'p', '85c0'),
        (0x6f377a8e, 'j', ('74', 1865906840), 'btn==0→0'),
        (0x6f377a90, 'p', '8b80b8050000', 'eax=[btn+0x5b8]'),
        (0x6f377a96, 'j', ('eb', 1865906842)),
        (0x6f377a98, 'p', '33c0', 'xor eax,eax'),
        (0x6f377a9a, 'p', '8b7510', 'esi=arg3（旗字）'),
        (0x6f377a9d, 'p', 'c1ee0a', 'shr esi,0xa'),
        (0x6f377aa0, 'p', 'f7d6', 'not esi'),
        (0x6f377aa2, 'p', '23f0', 'and esi,eax'),
        (0x6f377aa4, 'p', '83e601', 'and esi,1（selector＝btn 槽∧bit10(arg3)==0）'),
        (0x6f377aa7, 'c', 1865784640, '计数包裹 +1'),
        (0x6f377aac, 'p', 'f7451000010000', 'test arg3,0x100'),
        (0x6f377ab3, 'p', 'a13842be6f', 'eax=[0x6fbe4238]'),
        (0x6f377ab8, 'p', '8b4d18', 'ecx=arg5'),
        (0x6f377abb, 'p', '8b7d14', 'edi=arg4'),
        (0x6f377abe, 'p', '0fb74028', 'movzx eax,word[eax+0x28]（槽）'),
        (0x6f377ac2, 'j', ('74', 1865906910), 'kind≠0x100 支'),
        (0x6f377ac4, 'p', '51', 'push ecx（arg5）'),
        (0x6f377ac5, 'p', '8bcb', 'mov ecx,ebx（选集容器）'),
        (0x6f377ac7, 'p', '57', 'push edi（arg4）'),
        (0x6f377ac8, 'p', '50', 'push eax（槽）'),
        (0x6f377ac9, 'p', 'ff750c', 'push arg2'),
        (0x6f377acc, 'p', '85f6', 'test esi,esi（selector）'),
        (0x6f377ace, 'j', ('74', 1865906903), 'selector==0 支'),
        (0x6f377ad0, 'c', 1864853312, 'selector≠0→guard 形 740（四参）'),
        (0x6f377ad5, 'j', ('eb', 1865906933)),
        (0x6f377ad7, 'c', 1864852144, 'selector==0→cls1 直读形 2b0（四参）'),
        (0x6f377adc, 'j', ('eb', 1865906933)),
        (0x6f377ade, 'p', '8bcb', 'mov ecx,ebx'),
        (0x6f377ae0, 'p', '57', 'push edi（arg4）'),
        (0x6f377ae1, 'p', '50', 'push eax（槽）'),
        (0x6f377ae2, 'p', 'ff750c', 'push arg2'),
        (0x6f377ae5, 'p', '85f6', 'test esi,esi（selector）'),
        (0x6f377ae7, 'j', ('74', 1865906928), 'selector==0 支'),
        (0x6f377ae9, 'c', 1864852624, 'selector≠0→guard 形 490（三参）'),
        (0x6f377aee, 'j', ('eb', 1865906933)),
        (0x6f377af0, 'c', 1864851520, 'selector==0→直读形 040（三参）'),
        (0x6f377af5, 'p', '8bf0', 'esi=r'),
        (0x6f377af7, 'c', 1865779504, '计数包裹 −1'),
        (0x6f377afc, 'p', '85f6'),
        (0x6f377afe, 'j', ('74', 1865906982), 'r==0→成功路径'),
        (0x6f377b00, 'p', '8bcb'),
        (0x6f377b02, 'c', 1864835968, '主选单位 [sel+0x1e0]'),
        (0x6f377b07, 'p', '6a00', 'push 0（第三栈参恒 0）'),
        (0x6f377b09, 'p', '8b4830', 'mov ecx,[eax+0x30]'),
        (0x6f377b0c, 'c', 1868992064, '种族取器'),
        (0x6f377b11, 'p', '8b4df8', 'mov ecx,[ebp-8]（CGameUI）'),
        (0x6f377b14, 'p', '50', 'push eax（种族）'),
        (0x6f377b15, 'p', '56', 'push esi（r）'),
        (0x6f377b16, 'c', 1865743376, '命令错误提示（ret 0xc）'),
        (0x6f377b1b, 'p', '5f'),
        (0x6f377b1c, 'p', '5e'),
        (0x6f377b1d, 'p', '33c0', 'xor eax,eax'),
        (0x6f377b1f, 'p', '5b'),
        (0x6f377b20, 'p', '8be5'),
        (0x6f377b22, 'p', '5d'),
        (0x6f377b23, 'p', 'c21400', 'ret 0x14（错误尾·返 0）'),
        (0x6f377b26, 'p', '8b4dfc', 'mov ecx,[ebp-4]（this）'),
        (0x6f377b29, 'c', 1866040608, 'CGameUI 取器'),
        (0x6f377b2e, 'p', '57', 'push edi（arg5·第二 setter 源）'),
        (0x6f377b2f, 'p', '8bb010020000', 'esi=[CGameUI+0x210]（CTargetMode 实例）'),
        (0x6f377b35, 'p', '8bce'),
        (0x6f377b37, 'p', '8b4508'),
        (0x6f377b3a, 'p', '89460c', '[esi+0xc]=arg1（目标对象）'),
        (0x6f377b3d, 'p', '8b450c'),
        (0x6f377b40, 'p', '894610', '[esi+0x10]=arg2（订单 id）'),
        (0x6f377b43, 'p', '8b4510'),
        (0x6f377b46, 'p', '894614', '[esi+0x14]=arg3（旗字）'),
        (0x6f377b49, 'c', 1866152544, 'setter①＋0x18/+0x1c←pair(arg1)'),
        (0x6f377b4e, 'p', 'ff7518', 'push arg5'),
        (0x6f377b51, 'p', '8bce'),
        (0x6f377b53, 'c', 1866152640, 'setter② +0x20/+0x24←pair(arg5)'),
        (0x6f377b58, 'p', '8bcb'),
        (0x6f377b5a, 'c', 1864835968, '主选单位'),
        (0x6f377b5f, 'p', '50', 'push eax'),
        (0x6f377b60, 'p', '8bce'),
        (0x6f377b62, 'c', 1866152592, 'setter③ +0x28/+0x2c←pair(主选单位)'),
        (0x6f377b67, 'p', '8b4dfc', 'mov ecx,[ebp-4]（this）'),
        (0x6f377b6a, 'p', '6a01', 'push 1'),
        (0x6f377b6c, 'p', '56', 'push esi（CTargetMode 实例）'),
        (0x6f377b6d, 'c', 1866040608, 'CGameUI 取器（实参归 FUN_6f356ac0）'),
        (0x6f377b72, 'p', '8bc8'),
        (0x6f377b74, 'c', 1865771712, '输入处理器切换 FUN_6f356ac0(CGameUI,CTargetMode,1)'),
        (0x6f377b79, 'p', '5f'),
        (0x6f377b7a, 'p', '5e'),
        (0x6f377b7b, 'p', 'b801000000', 'mov eax,1'),
        (0x6f377b80, 'p', '5b'),
        (0x6f377b81, 'p', '8be5'),
        (0x6f377b83, 'p', '5d'),
        (0x6f377b84, 'p', 'c21400', 'ret 0x14（成功尾·返 1）'),
    ],
    0x6f34b7d0: [  # FUN_6f34b7d0
        (0x6f34b7d0, 'p', '55'),
        (0x6f34b7d1, 'p', '8bec'),
        (0x6f34b7d3, 'p', '6aff'),
        (0x6f34b7d5, 'p', '6850958d6f'),
        (0x6f34b7da, 'p', '64a100000000'),
        (0x6f34b7e0, 'p', '50'),
        (0x6f34b7e1, 'p', '83ec08'),
        (0x6f34b7e4, 'p', '56'),
        (0x6f34b7e5, 'p', 'a174a7b66f'),
        (0x6f34b7ea, 'p', '33c5'),
        (0x6f34b7ec, 'p', '50'),
        (0x6f34b7ed, 'p', '8d45f4'),
        (0x6f34b7f0, 'p', '64a300000000'),
        (0x6f34b7f6, 'p', '8bf1'),
        (0x6f34b7f8, 'c', 1862622352, '基构造 FUN_6f055c90（vt 0x6f95651c·+4/+8 清零）'),
        (0x6f34b7fd, 'p', 'c70680be986f', 'vt←0x6f98be80（.?AVCTargetMode@@）'),
        (0x6f34b803, 'p', 'c7460c00000000', '[this+0xc]=0'),
        (0x6f34b80a, 'p', 'a1d8a5a46f', 'eax=[0x6fa4a5d8]（哨兵 0xd0142）'),
        (0x6f34b80f, 'p', '894610', '[this+0x10]=哨兵订单 id'),
        (0x6f34b812, 'p', 'c7461400000000', '[this+0x14]=0'),
        (0x6f34b819, 'p', 'c74618ffffffff', '[this+0x18]=−1'),
        (0x6f34b820, 'p', 'c7461cffffffff', '[this+0x1c]=−1'),
        (0x6f34b827, 'p', 'c74620ffffffff', '[this+0x20]=−1'),
        (0x6f34b82e, 'p', 'c74624ffffffff', '[this+0x24]=−1'),
        (0x6f34b835, 'p', 'c74628ffffffff', '[this+0x28]=−1'),
        (0x6f34b83c, 'p', 'c7462cffffffff', '[this+0x2c]=−1'),
        (0x6f34b843, 'p', 'c7463000000000', '[this+0x30]=0'),
        (0x6f34b84a, 'p', '8bc6'),
        (0x6f34b84c, 'p', '8b4df4'),
        (0x6f34b84f, 'p', '64890d00000000'),
        (0x6f34b856, 'p', '59'),
        (0x6f34b857, 'p', '5e'),
        (0x6f34b858, 'p', '8be5'),
        (0x6f34b85a, 'p', '5d'),
        (0x6f34b85b, 'p', 'c3', 'ret（裸）'),
    ],
    0x6f356ac0: [  # FUN_6f356ac0
        (0x6f356ac0, 'p', '55'),
        (0x6f356ac1, 'p', '8bec'),
        (0x6f356ac3, 'p', '53'),
        (0x6f356ac4, 'p', '56'),
        (0x6f356ac5, 'p', '8bf1'),
        (0x6f356ac7, 'p', '57'),
        (0x6f356ac8, 'p', '8b86fc030000', 'eax=[this+0x3fc]'),
        (0x6f356ace, 'p', '83b8dc01000000', 'cmp [eax+0x1dc],0'),
        (0x6f356ad5, 'j', ('75', 1865771746)),
        (0x6f356ad7, 'p', '6a00'),
        (0x6f356ad9, 'p', '6a00'),
        (0x6f356adb, 'p', '6a00'),
        (0x6f356add, 'c', 1862913184, 'FUN_6f09cca0(0,0,0)'),
        (0x6f356ae2, 'p', '8b8eb4010000', 'ecx=[this+0x1b4]（当前 handler）'),
        (0x6f356ae8, 'p', '8d9eb4010000', 'ebx=&[this+0x1b4]'),
        (0x6f356aee, 'p', '8b7d08', 'edi=arg1（新 handler）'),
        (0x6f356af1, 'p', '3bcf', 'cmp ecx,edi'),
        (0x6f356af3, 'j', ('0f84', 1865772003), '同 handler→直返'),
        (0x6f356af9, 'p', '85c9'),
        (0x6f356afb, 'j', ('74', 1865771854)),
        (0x6f356afd, 'p', '8b01'),
        (0x6f356aff, 'p', 'ff5018', 'call [旧 vt+0x18]（slot6）'),
        (0x6f356b02, 'p', '85c0'),
        (0x6f356b04, 'j', ('74', 1865771801)),
        (0x6f356b06, 'p', '85ff'),
        (0x6f356b08, 'j', ('74', 1865771797)),
        (0x6f356b0a, 'p', '8b07'),
        (0x6f356b0c, 'p', '8bcf'),
        (0x6f356b0e, 'p', 'ff5018', 'call [新 vt+0x18]（slot6）'),
        (0x6f356b11, 'p', '85c0'),
        (0x6f356b13, 'j', ('75', 1865771801)),
        (0x6f356b15, 'p', '6a00'),
        (0x6f356b17, 'j', ('eb', 1865771807)),
        (0x6f356b19, 'p', 'ffb654020000', 'push [this+0x254]'),
        (0x6f356b1f, 'p', '8b8e20040000'),
        (0x6f356b25, 'c', 1866015232, '音效 FUN_6f392200（[this+0x420]）'),
        (0x6f356b2a, 'p', '8b0b'),
        (0x6f356b2c, 'p', '8b01'),
        (0x6f356b2e, 'p', 'ff5028', 'call [旧 vt+0x28]（slot10 取消）'),
        (0x6f356b31, 'p', '837d0c00', 'cmp arg2,0'),
        (0x6f356b35, 'j', ('74', 1865771854)),
        (0x6f356b37, 'p', '8b0b'),
        (0x6f356b39, 'p', '8b01'),
        (0x6f356b3b, 'p', 'ff501c', 'call [旧 vt+0x1c]（slot7）'),
        (0x6f356b3e, 'p', '85c0'),
        (0x6f356b40, 'j', ('74', 1865771854)),
        (0x6f356b42, 'p', '53'),
        (0x6f356b43, 'p', '8d8eb8010000'),
        (0x6f356b49, 'c', 1865731408, '存档栈 push FUN_6f34cd50(&[this+0x1b8], &[this+0x1b4])'),
        (0x6f356b4e, 'p', '85ff'),
        (0x6f356b50, 'j', ('74', 1865771955)),
        (0x6f356b52, 'p', '8b07'),
        (0x6f356b54, 'p', '8bcf'),
        (0x6f356b56, 'p', 'ff5018', 'call [新 vt+0x18]（slot6）'),
        (0x6f356b59, 'p', '85c0'),
        (0x6f356b5b, 'j', ('74', 1865771955)),
        (0x6f356b5d, 'p', '8b07'),
        (0x6f356b5f, 'p', '8bcf'),
        (0x6f356b61, 'p', 'ff5020', 'call [新 vt+0x20]（slot8 输入接管）'),
        (0x6f356b64, 'p', '85c0'),
        (0x6f356b66, 'j', ('74', 1865771904)),
        (0x6f356b68, 'p', '8b8e54020000'),
        (0x6f356b6e, 'c', 1865690864, 'FUN_6f342ef0（[this+0x254]）'),
        (0x6f356b73, 'p', '8b8e54020000'),
        (0x6f356b79, 'p', '6a01'),
        (0x6f356b7b, 'c', 1865706080, 'FUN_6f346a60（[this+0x254],1）'),
        (0x6f356b80, 'p', '8b8efc030000', 'ecx=[this+0x3fc]'),
        (0x6f356b86, 'p', '83b9dc01000000', 'cmp [ecx+0x1dc],0'),
        (0x6f356b8d, 'j', ('74', 1865771942)),
        (0x6f356b8f, 'p', '3bbe30020000', 'cmp edi,[this+0x230]'),
        (0x6f356b95, 'j', ('74', 1865771942)),
        (0x6f356b97, 'p', '3bbe34020000', 'cmp edi,[this+0x234]'),
        (0x6f356b9d, 'j', ('74', 1865771942)),
        (0x6f356b9f, 'p', '6a00'),
        (0x6f356ba1, 'c', 1866014816, 'FUN_6f392060(0)'),
        (0x6f356ba6, 'p', '8b8e20040000'),
        (0x6f356bac, 'c', 1866012544, 'FUN_6f391780（[this+0x420]）'),
        (0x6f356bb1, 'j', ('eb', 1865771972)),
        (0x6f356bb3, 'p', 'ffb654020000', 'push [this+0x254]'),
        (0x6f356bb9, 'p', '8b8e20040000'),
        (0x6f356bbf, 'c', 1866015232, '音效 FUN_6f392200'),
        (0x6f356bc4, 'p', '85ff'),
        (0x6f356bc6, 'j', ('74', 1865772001)),
        (0x6f356bc8, 'p', '8b07'),
        (0x6f356bca, 'p', '8bcf'),
        (0x6f356bcc, 'p', 'ff5024', 'call [新 vt+0x24]（slot9）'),
        (0x6f356bcf, 'p', '85c0'),
        (0x6f356bd1, 'j', ('75', 1865772001)),
        (0x6f356bd3, 'p', '8bce'),
        (0x6f356bd5, 'c', 1865772624, '按存档栈顶恢复 FUN_6f356e50'),
        (0x6f356bda, 'p', '5f'),
        (0x6f356bdb, 'p', '5e'),
        (0x6f356bdc, 'p', '5b'),
        (0x6f356bdd, 'p', '5d'),
        (0x6f356bde, 'p', 'c20800'),
        (0x6f356be1, 'p', '893b', '[this+0x1b4]=edi（handler 写站）'),
        (0x6f356be3, 'p', '5f'),
        (0x6f356be4, 'p', '5e'),
        (0x6f356be5, 'p', '5b'),
        (0x6f356be6, 'p', '5d'),
        (0x6f356be7, 'p', 'c20800', 'ret 8'),
    ],
    0x6f635190: [  # FUN_6f635190
        (0x6f635190, 'p', 'b800800000', 'mov eax,0x8000'),
        (0x6f635195, 'p', '6685412e', 'test word [ecx+0x2e],ax（this+0x2e bit15）'),
        (0x6f635199, 'j', ('74', 1868779960), '清→返 0'),
        (0x6f63519b, 'c', 1865476512, '在局门 FUN_6f30e9a0'),
        (0x6f6351a0, 'p', '85c0'),
        (0x6f6351a2, 'j', ('74', 1868779954), '非在局→返 1'),
        (0x6f6351a4, 'p', 'a13842be6f', 'eax=[0x6fbe4238]（CGameState）'),
        (0x6f6351a9, 'p', '8b4034', 'eax=[eax+0x34]'),
        (0x6f6351ac, 'p', 'f6402401', 'test byte [eax+0x24],1'),
        (0x6f6351b0, 'j', ('75', 1868779960), '置→返 0'),
        (0x6f6351b2, 'p', 'b801000000', 'mov eax,1'),
        (0x6f6351b7, 'p', 'c3', 'ret（裸）'),
        (0x6f6351b8, 'p', '33c0', 'xor eax,eax'),
        (0x6f6351ba, 'p', 'c3', 'ret（裸）'),
    ],
}

PROV = [
    (0x6f271463, 0x6f271290, 0x6f271461, '8bcf', 0x6f271384, '0f4ef8'),
    (0x6f271585, 0x6f271290, 0x6f27157f, '8b8be4010000', None, None),
    (0x6f31fc94, 0x6f31fc10, 0x6f31fc83, '8bcf', 0x6f31fc32, '8bbe34010000'),
    (0x6f32389d, 0x6f3235c0, 0x6f32389b, '8bcf', 0x6f32381b, '5f'),
    (0x6f33bd84, 0x6f33bcb0, 0x6f33bd82, '8bcf', 0x6f33bd4f, '5f'),
    (0x6f361451, 0x6f3613d0, 0x6f36144f, '8bce', 0x6f3613d7, '8b7508'),
    (0x6f36161e, 0x6f361590, 0x6f36161c, '8bce', 0x6f3615ac, '8b7508'),
    (0x6f366357, 0x6f3655d0, 0x6f36634b, '8bce', 0x6f3662e4, '8bf7'),
    (0x6f36fc55, 0x6f36f950, 0x6f36fc53, '8bcf', 0x6f36fbe8, '5f'),
    (0x6f373039, 0x6f372f10, 0x6f373037, '8bcf', 0x6f372fe0, '8b7df0'),
    (0x6f3767d4, 0x6f376360, 0x6f3767d2, '8bcb', 0x6f376763, '8b1c98'),
    (0x6f377156, 0x6f3770b0, 0x6f377140, '8b4df0', None, None),
    (0x6f37773a, 0x6f3775c0, 0x6f37772c, '8b4d08', None, None),
    (0x6f37805f, 0x6f377fd0, 0x6f37805d, '8bcb', 0x6f377ffa, '8b5e08'),
    (0x6f37963b, 0x6f379560, 0x6f379639, '8bcf', 0x6f3795ee, '8b7d08'),
    (0x6f37a4b5, 0x6f37a400, 0x6f37a4b3, '8bce', 0x6f37a42b, '8bf1'),
    (0x6f37ac30, 0x6f37a900, 0x6f37ac2a, '8b8d2cffffff', None, None),
    (0x6f37acc6, 0x6f37a900, 0x6f37acc0, '8b8d1cffffff', None, None),
    (0x6f37addf, 0x6f37a900, 0x6f37add9, '8b8d1cffffff', None, None),
    (0x6f37ae76, 0x6f37a900, 0x6f37ae70, '8b8de0feffff', None, None),
    (0x6f37b3bf, 0x6f37a900, 0x6f37b3bd, '8bce', 0x6f37b2f3, '8b3499'),
    (0x6f37b89b, 0x6f37a900, 0x6f37b899, '8bcf', 0x6f37b7d8, '8b3cb8'),
    (0x6f37c230, 0x6f37be80, 0x6f37c22e, '8bce', 0x6f37c1ca, '8b3488'),
    (0x6f3a5f69, 0x6f3a5e40, 0x6f3a5f66, '8b4df0', None, None),
    (0x6f3a6036, 0x6f3a5e40, 0x6f3a602d, '8b4d08', None, None),
    (0x6f3a6170, 0x6f3a5e40, 0x6f3a6169, '8b4dec', None, None),
    (0x6f3a646a, 0x6f3a62a0, 0x6f3a6467, '8b4d0c', None, None),
    (0x6f3abc0a, 0x6f3abb40, 0x6f3abbfa, '8bcf', 0x6f3abb4a, '8bbe24010000'),
    (0x6f3bdc0e, 0x6f3bd740, 0x6f3bdc0c, '8bce', 0x6f3bda66, '8b3490'),
    (0x6f3c3148, 0x6f3c3080, 0x6f3c3146, '8bce', 0x6f3c3105, '8b7508'),
    (0x6f3c3296, 0x6f3c3210, 0x6f3c3294, '8bce', 0x6f3c3284, '8bf3'),
    (0x6f3c37d2, 0x6f3c36b0, 0x6f3c37c6, '8b4d08', None, None),
    (0x6f3d8b0c, 0x6f3d8ae0, 0x6f3d8b0a, '8bce', 0x6f3d8af1, '8bf1'),
    (0x6f49b9f3, 0x6f49b930, 0x6f49b9f1, '8bcf', 0x6f49b95d, '8bf8'),
    (0x6f49bbb3, 0x6f49baf0, 0x6f49bbb1, '8bcf', 0x6f49bb1d, '8bf8'),
    (0x6f4b0577, 0x6f4b0240, 0x6f4b0575, '8bcb', 0x6f4b0498, '8bd8'),
    (0x6f4cb9d5, 0x6f4cb960, 0x6f4cb9d1, '8bcb', 0x6f4cb97e, '5b'),
    (0x6f4d102f, 0x6f4d0c60, 0x6f4d102b, '8bcb', 0x6f4d0fbe, '5b'),
    (0x6f50720a, 0x6f5071d0, 0x6f507208, '8bce', 0x6f5071e8, '8bf2'),
    (0x6f573567, 0x6f573520, 0x6f573565, '8bce', 0x6f57354d, '8bf0'),
    (0x6f60edac, 0x6f60ec60, 0x6f60edaa, '8bce', 0x6f60eca8, '8bf0'),
    (0x6f6347f9, 0x6f6347f0, None, None, None, None),
    (0x6f662879, 0x6f662870, None, None, None, None),
    (0x6f67fb08, 0x6f67fb00, None, None, None, None),
    (0x6f67ff4b, 0x6f67ff40, None, None, None, None),
    (0x6f6a3be2, 0x6f6a3bb0, 0x6f6a3be0, '8bce', 0x6f6a3bc4, '8bf1'),
    (0x6f6b8c13, 0x6f6b8c00, None, None, None, None),
]


CALLERS_356AC0 = [0x6f34b6e2, 0x6f34e6f0, 0x6f34e750, 0x6f34ebf6, 0x6f34f2a5, 0x6f34f379, 0x6f352209, 0x6f352326, 0x6f3525d3, 0x6f352636, 0x6f3526e3, 0x6f352733, 0x6f353079, 0x6f356e5e, 0x6f35734a, 0x6f359434, 0x6f3594ed, 0x6f3751e1, 0x6f3768d5, 0x6f376d48, 0x6f377b74, 0x6f377c1a, 0x6f3a0b4f, 0x6f3a0b72, 0x6f3a0b95, 0x6f3a0bb8, 0x6f3a68bb, 0x6f3a706d]


CALLERS_1D5720 = [0x6f1d1830, 0x6f35e340, 0x6f364fc6, 0x6f364fd8, 0x6f36ed1a, 0x6f370085, 0x6f37073e, 0x6f3711f3, 0x6f374eca, 0x6f3770ff, 0x6f37766c, 0x6f3995fc, 0x6f3a5f03, 0x6f3a6341, 0x6f3e10d8, 0x6f3e51fc, 0x6f3f9c41, 0x6f404650, 0x6f419b17, 0x6f419b4c, 0x6f47b3d7, 0x6f4afc81, 0x6f5dd0de, 0x6f5e5aa9]

WINDOWS = {
    'S3': [
        (0x6f3753ac, 0x6f3753c2, [  # S3 分派体站窗
            (0x6f3753ac, 'p', 'ff7518', 'push arg5'),
            (0x6f3753af, 'p', '8b4510', 'eax=arg3'),
            (0x6f3753b2, 'p', '8bce', 'ecx=this'),
            (0x6f3753b4, 'p', '57', 'push edi（arg4）'),
            (0x6f3753b5, 'p', '50', 'push eax（arg3）'),
            (0x6f3753b6, 'p', '8b450c', 'eax=arg2'),
            (0x6f3753b9, 'p', '50', 'push eax（arg2）'),
            (0x6f3753ba, 'p', 'ff7508', 'push arg1'),
            (0x6f3753bd, 'c', 1865906768, 'call FUN_6f377a50（kind∈{2,4,6,0x100} 臂·ret 0x14）'),
        ], 'S3 分派体站窗'),
    ],
    'S4': [
        (0x6f34b3f6, 0x6f34b5f5, [  # S4 CGameUI 构造体行 0x204..0x20a 站窗
            (0x6f34b3f6, 'p', '6a00'),
            (0x6f34b3f8, 'p', '6804020000'),
            (0x6f34b3fd, 'p', '68f8c4986f'),
            (0x6f34b402, 'p', '6a34'),
            (0x6f34b404, 'c', 1863452200, 'alloc(0x34,"CGameUI.cpp",0x204,0)'),
            (0x6f34b409, 'p', '8985bcfeffff'),
            (0x6f34b40f, 'p', '8985b8feffff'),
            (0x6f34b415, 'p', 'c645fc32'),
            (0x6f34b419, 'p', '85c0'),
            (0x6f34b41b, 'j', ('74', 1865724968)),
            (0x6f34b41d, 'p', '8bc8'),
            (0x6f34b41f, 'c', 1865882160, '行 0x204 构造器 FUN_6f371a30（→CSelectMode）'),
            (0x6f34b424, 'p', '8bf0'),
            (0x6f34b426, 'j', ('eb', 1865724970)),
            (0x6f34b428, 'p', '33f6'),
            (0x6f34b42a, 'p', 'c645fc1e'),
            (0x6f34b42e, 'p', '85f6'),
            (0x6f34b430, 'j', ('74', 1865724981)),
            (0x6f34b432, 'p', 'ff4604', 'inc [esi+4]（引用计数）'),
            (0x6f34b435, 'p', '8b8f14020000', 'mov ecx,[edi+0x214]（旧值释放）'),
            (0x6f34b43b, 'p', '85c9'),
            (0x6f34b43d, 'j', ('74', 1865725000)),
            (0x6f34b43f, 'p', 'ff4904'),
            (0x6f34b442, 'j', ('75', 1865725000)),
            (0x6f34b444, 'p', '8b01', 'call [旧 vt+0]'),
            (0x6f34b446, 'p', 'ff10'),
            (0x6f34b448, 'p', '6a00'),
            (0x6f34b44a, 'p', '6805020000'),
            (0x6f34b44f, 'p', '68f8c4986f'),
            (0x6f34b454, 'p', '6a38'),
            (0x6f34b456, 'p', '89b714020000', '[CGameUI+0x214]←行 0x204 对象（存站）'),
            (0x6f34b45c, 'c', 1863452200, 'alloc(0x38,"CGameUI.cpp",0x205,0)'),
            (0x6f34b461, 'p', '8985bcfeffff'),
            (0x6f34b467, 'p', '8985b8feffff'),
            (0x6f34b46d, 'p', 'c645fc33'),
            (0x6f34b471, 'p', '85c0'),
            (0x6f34b473, 'j', ('74', 1865725056)),
            (0x6f34b475, 'p', '8bc8'),
            (0x6f34b477, 'c', 1865725904, '行 0x205 构造器 FUN_6f34b7d0（→CTargetMode）'),
            (0x6f34b47c, 'p', '8bf0'),
            (0x6f34b47e, 'j', ('eb', 1865725058)),
            (0x6f34b480, 'p', '33f6'),
            (0x6f34b482, 'p', 'c645fc1e'),
            (0x6f34b486, 'p', '85f6'),
            (0x6f34b488, 'j', ('74', 1865725069)),
            (0x6f34b48a, 'p', 'ff4604', 'inc [esi+4]'),
            (0x6f34b48d, 'p', '8b8f10020000', 'mov ecx,[edi+0x210]（旧值释放）'),
            (0x6f34b493, 'p', '85c9'),
            (0x6f34b495, 'j', ('74', 1865725088)),
            (0x6f34b497, 'p', 'ff4904'),
            (0x6f34b49a, 'j', ('75', 1865725088)),
            (0x6f34b49c, 'p', '8b01', 'call [旧 vt+0]'),
            (0x6f34b49e, 'p', 'ff10'),
            (0x6f34b4a0, 'p', '6a00'),
            (0x6f34b4a2, 'p', '6806020000'),
            (0x6f34b4a7, 'p', '68f8c4986f'),
            (0x6f34b4ac, 'p', '6a0c'),
            (0x6f34b4ae, 'p', '89b710020000', '[CGameUI+0x210]←行 0x205 对象（存站）'),
            (0x6f34b4b4, 'c', 1863452200, 'alloc(0xc,"CGameUI.cpp",0x206,0)'),
            (0x6f34b4b9, 'p', '8bf0'),
            (0x6f34b4bb, 'p', '89b5bcfeffff'),
            (0x6f34b4c1, 'p', '89b5b8feffff'),
            (0x6f34b4c7, 'p', 'c645fc34'),
            (0x6f34b4cb, 'p', '85f6'),
            (0x6f34b4cd, 'j', ('74', 1865725150)),
            (0x6f34b4cf, 'p', '8bce'),
            (0x6f34b4d1, 'c', 1862622352, '基构造 FUN_6f055c90'),
            (0x6f34b4d6, 'p', 'c706b0be986f', 'vt←0x6f98beb0（.?AVCDragSelectMode@@）'),
            (0x6f34b4dc, 'j', ('eb', 1865725152)),
            (0x6f34b4de, 'p', '33f6'),
            (0x6f34b4e0, 'p', '6a00'),
            (0x6f34b4e2, 'p', '6807020000'),
            (0x6f34b4e7, 'p', '68f8c4986f'),
            (0x6f34b4ec, 'p', '6a0c'),
            (0x6f34b4ee, 'p', '89b718020000', '[CGameUI+0x218]←行 0x206 对象（存站）'),
            (0x6f34b4f4, 'c', 1863452200, 'alloc(0xc,"CGameUI.cpp",0x207,0)'),
            (0x6f34b4f9, 'p', '8bf0'),
            (0x6f34b4fb, 'p', '89b5bcfeffff'),
            (0x6f34b501, 'p', '89b5b8feffff'),
            (0x6f34b507, 'p', 'c645fc35'),
            (0x6f34b50b, 'p', '85f6'),
            (0x6f34b50d, 'j', ('74', 1865725214)),
            (0x6f34b50f, 'p', '8bce'),
            (0x6f34b511, 'c', 1862622352, '基构造'),
            (0x6f34b516, 'p', 'c706e0be986f', 'vt←0x6f98bee0（.?AVCDragScrollMode@@）'),
            (0x6f34b51c, 'j', ('eb', 1865725216)),
            (0x6f34b51e, 'p', '33f6'),
            (0x6f34b520, 'p', '6a00'),
            (0x6f34b522, 'p', '6808020000'),
            (0x6f34b527, 'p', '68f8c4986f'),
            (0x6f34b52c, 'p', '6a14'),
            (0x6f34b52e, 'p', '89b71c020000', '[CGameUI+0x21c]←行 0x207 对象（存站）'),
            (0x6f34b534, 'c', 1863452200, 'alloc(0x14,"CGameUI.cpp",0x208,0)'),
            (0x6f34b539, 'p', '8985bcfeffff'),
            (0x6f34b53f, 'p', '8985b8feffff'),
            (0x6f34b545, 'p', 'c645fc36'),
            (0x6f34b549, 'p', '85c0'),
            (0x6f34b54b, 'j', ('74', 1865725278)),
            (0x6f34b54d, 'p', 'ffb7bc030000'),
            (0x6f34b553, 'p', '8bc8'),
            (0x6f34b555, 'c', 1866213808, '行 0x208 构造器 FUN_6f3c29b0([CGameUI+0x3bc])'),
            (0x6f34b55a, 'p', '8bf0'),
            (0x6f34b55c, 'j', ('eb', 1865725280)),
            (0x6f34b55e, 'p', '33f6'),
            (0x6f34b560, 'p', 'c645fc1e'),
            (0x6f34b564, 'p', '85f6'),
            (0x6f34b566, 'j', ('74', 1865725291)),
            (0x6f34b568, 'p', 'ff4604'),
            (0x6f34b56b, 'p', '8b8f20020000'),
            (0x6f34b571, 'p', '85c9'),
            (0x6f34b573, 'j', ('74', 1865725310)),
            (0x6f34b575, 'p', 'ff4904'),
            (0x6f34b578, 'j', ('75', 1865725310)),
            (0x6f34b57a, 'p', '8b01'),
            (0x6f34b57c, 'p', 'ff10'),
            (0x6f34b57e, 'p', '6a00'),
            (0x6f34b580, 'p', '6809020000'),
            (0x6f34b585, 'p', '68f8c4986f'),
            (0x6f34b58a, 'p', '6a0c'),
            (0x6f34b58c, 'p', '89b720020000', '[CGameUI+0x220]←行 0x208 对象（存站）'),
            (0x6f34b592, 'c', 1863452200, 'alloc(0xc,"CGameUI.cpp",0x209,0)'),
            (0x6f34b597, 'p', '8bf0'),
            (0x6f34b599, 'p', '89b5bcfeffff'),
            (0x6f34b59f, 'p', '89b5b8feffff'),
            (0x6f34b5a5, 'p', 'c645fc37'),
            (0x6f34b5a9, 'p', '85f6'),
            (0x6f34b5ab, 'j', ('74', 1865725372)),
            (0x6f34b5ad, 'p', '8bce'),
            (0x6f34b5af, 'c', 1862622352, '基构造'),
            (0x6f34b5b4, 'p', 'c70610bf986f', 'vt←0x6f98bf10（.?AVCSignalMode@@）'),
            (0x6f34b5ba, 'j', ('eb', 1865725374)),
            (0x6f34b5bc, 'p', '33f6'),
            (0x6f34b5be, 'p', 'c645fc1e'),
            (0x6f34b5c2, 'p', '85f6'),
            (0x6f34b5c4, 'j', ('74', 1865725385)),
            (0x6f34b5c6, 'p', 'ff4604'),
            (0x6f34b5c9, 'p', '8b8f24020000', 'mov ecx,[edi+0x224]（旧值释放）'),
            (0x6f34b5cf, 'p', '85c9'),
            (0x6f34b5d1, 'j', ('74', 1865725404)),
            (0x6f34b5d3, 'p', 'ff4904'),
            (0x6f34b5d6, 'j', ('75', 1865725404)),
            (0x6f34b5d8, 'p', '8b01'),
            (0x6f34b5da, 'p', 'ff10'),
            (0x6f34b5dc, 'p', '6a00'),
            (0x6f34b5de, 'p', '680a020000'),
            (0x6f34b5e3, 'p', '68f8c4986f'),
            (0x6f34b5e8, 'p', '6a10'),
            (0x6f34b5ea, 'p', '89b724020000', '[CGameUI+0x224]←行 0x209 对象（存站）'),
            (0x6f34b5f0, 'c', 1863452200, 'alloc(0x10,"CGameUI.cpp",0x20a,0)'),
        ], 'S4 CGameUI 构造体行 0x204..0x20a 站窗'),
        (0x6f371a5b, 0x6f371a8e, [  # S4 CSelectMode 构造器头段
            (0x6f371a5b, 'c', 1862622352, '基构造 FUN_6f055c90'),
            (0x6f371a60, 'p', 'c706ece0986f', 'vt←0x6f98e0ec（.?AVCSelectMode@@）'),
            (0x6f371a66, 'p', 'c7460cffffffff', '[this+0xc]=−1'),
            (0x6f371a6d, 'p', 'c7461000000000', '[this+0x10]=0'),
            (0x6f371a74, 'p', 'c745fc00000000'),
            (0x6f371a7b, 'p', 'c7461400000000', '[this+0x14]=0'),
            (0x6f371a82, 'p', '8d4e18', 'lea ecx,[esi+0x18]（子对象构造）'),
            (0x6f371a85, 'p', 'c645fc02'),
            (0x6f371a89, 'c', 1870398096, 'FUN_6f7c0290'),
        ], 'S4 CSelectMode 构造器头段'),
    ],
    'S6': [
        (0x6f3a62c8, 0x6f3a62ca, [  # S6a edi=this
            (0x6f3a62c8, 'p', '8bf9', 'edi=this（[CGameUI+0x210]＝CTargetMode 实例）'),
        ], 'S6a edi=this'),
        (0x6f3a6328, 0x6f3a6362, [  # S6b 槽复用段
            (0x6f3a6328, 'p', '8bcf', 'mov ecx,edi'),
            (0x6f3a632a, 'c', 1866044768, 'FUN_6f399560(this)'),
            (0x6f3a632f, 'p', '8945f0'),
            (0x6f3a6332, 'p', '83fe01', 'cmp esi,1（esi=入口 arg2 类型码）'),
            (0x6f3a6335, 'j', ('0f85', 1866098803)),
            (0x6f3a633b, 'p', 'ff7508', 'push arg1'),
            (0x6f3a633e, 'p', '8d4d0c', 'lea ecx,[ebp+0xc]（槽址）'),
            (0x6f3a6341, 'c', 1864193824, 'FUN_6f1d5720(&[ebp+0xc],arg1) 引用计数持有'),
            (0x6f3a6346, 'p', '8b4d0c', 'ecx=[ebp+0xc]（槽复用＝arg1 记录对象）'),
            (0x6f3a6349, 'p', 'c745fc00000000'),
            (0x6f3a6350, 'p', '85c9', 'test ecx,ecx'),
            (0x6f3a6352, 'j', ('0f84', 1866098759)),
            (0x6f3a6358, 'p', 'f6412004', 'test byte [ecx+0x20],4'),
            (0x6f3a635c, 'j', ('0f84', 1866098759)),
        ], 'S6b 槽复用段'),
        (0x6f3a6390, 0x6f3a63b0, [  # S6c FindButton 读回
            (0x6f3a6390, 'p', 'f30f7e00'),
            (0x6f3a6394, 'p', 'ff7710', 'push [edi+0x10]（记录·订单 id）'),
            (0x6f3a6397, 'p', '8b8bc8030000', 'mov ecx,[ebx+0x3c8]（命令栏）'),
            (0x6f3a639d, 'p', 'ff770c', 'push [edi+0xc]（记录·目标对象）'),
            (0x6f3a63a0, 'p', '660fd645bc'),
            (0x6f3a63a5, 'p', '8b4008'),
            (0x6f3a63a8, 'p', '8945c4'),
            (0x6f3a63ab, 'c', 1866041680, 'FindButton（与各臂 (arg1,arg2) 同形）'),
        ], 'S6c FindButton 读回'),
        (0x6f3a63c7, 0x6f3a63d3, [  # S6d 旗字 bit25
            (0x6f3a63c7, 'p', '8b4714', 'eax=[edi+0x14]（记录·旗字）'),
            (0x6f3a63ca, 'p', 'c1e819', 'shr eax,0x19'),
            (0x6f3a63cd, 'p', '83e001', 'and eax,1（bit25）'),
            (0x6f3a63d0, 'p', '8945e0'),
        ], 'S6d 旗字 bit25'),
        (0x6f3a6461, 0x6f3a647b, [  # S6e 门站＋槽复用
            (0x6f3a6461, 'p', '837d1000', 'cmp arg3,0'),
            (0x6f3a6465, 'j', ('74', 1866097780)),
            (0x6f3a6467, 'p', '8b4d0c', 'ecx=[ebp+0xc]（arg1 记录对象）'),
            (0x6f3a646a, 'c', 1868779920, 'call FUN_6f635190（this＝arg1 记录对象）'),
            (0x6f3a646f, 'p', '894508', '[ebp+8]=eax'),
            (0x6f3a6472, 'j', ('eb', 1866097787)),
            (0x6f3a6474, 'p', 'c7450800000000', '[ebp+8]=0'),
        ], 'S6e 门站＋槽复用'),
        (0x6f3a6486, 0x6f3a6491, [  # S6f kind 读回
            (0x6f3a6486, 'p', '8b4714', 'eax=[edi+0x14]（记录·旗字）'),
            (0x6f3a6489, 'p', '25ff030000', 'and eax,0x3ff（kind）'),
            (0x6f3a648e, 'p', '8945e0', '[ebp-0x20]=kind'),
        ], 'S6f kind 读回'),
    ],
    'S7c': [
        (0x6f67ff40, 0x6f67ff50, [  # S7c CUnit 槽 45 体首
            (0x6f67ff40, 'p', '55'),
            (0x6f67ff41, 'p', '8bec'),
            (0x6f67ff43, 'p', '83ec10'),
            (0x6f67ff46, 'p', '53'),
            (0x6f67ff47, 'p', '56'),
            (0x6f67ff48, 'p', '57'),
            (0x6f67ff49, 'p', '8bf9', 'edi=ecx（入口 this）'),
            (0x6f67ff4b, 'c', 1868779920, 'call FUN_6f635190（体首·this 直传）'),
        ], 'S7c CUnit 槽 45 体首'),
        (0x6f662870, 0x6f66287e, [  # S7c CUnit 槽 61 体首
            (0x6f662870, 'p', '55'),
            (0x6f662871, 'p', '8bec'),
            (0x6f662873, 'p', '51'),
            (0x6f662874, 'p', '53'),
            (0x6f662875, 'p', '56'),
            (0x6f662876, 'p', '57'),
            (0x6f662877, 'p', '8bf1', 'esi=ecx（入口 this）'),
            (0x6f662879, 'c', 1868779920, 'call FUN_6f635190（体首·this 直传）'),
        ], 'S7c CUnit 槽 61 体首'),
        (0x6f67fb00, 0x6f67fb0d, [  # S7c 入口 this 直传体 6f67fb00 头
            (0x6f67fb00, 'p', '55'),
            (0x6f67fb01, 'p', '8bec'),
            (0x6f67fb03, 'p', '51'),
            (0x6f67fb04, 'p', '53'),
            (0x6f67fb05, 'p', '56'),
            (0x6f67fb06, 'p', '8bf1', 'esi=ecx（入口 this）'),
            (0x6f67fb08, 'c', 1868779920, 'call FUN_6f635190（体首·this 直传）'),
        ], 'S7c 入口 this 直传体 6f67fb00 头'),
        (0x6f6b8c00, 0x6f6b8c18, [  # S7c 入口 this 直传体 6f6b8c00 头
            (0x6f6b8c00, 'p', '55'),
            (0x6f6b8c01, 'p', '8bec'),
            (0x6f6b8c03, 'p', '83ec4c'),
            (0x6f6b8c06, 'p', 'a174a7b66f'),
            (0x6f6b8c0b, 'p', '33c5'),
            (0x6f6b8c0d, 'p', '8945fc'),
            (0x6f6b8c10, 'p', '56'),
            (0x6f6b8c11, 'p', '8bf1', 'esi=ecx（入口 this）'),
            (0x6f6b8c13, 'c', 1868779920, 'call FUN_6f635190（this 直传）'),
        ], 'S7c 入口 this 直传体 6f6b8c00 头'),
        (0x6f6347e0, 0x6f6347ef, [  # S7c 邻体槽 94 getter 全体
            (0x6f6347e0, 'p', '55'),
            (0x6f6347e1, 'p', '8bec'),
            (0x6f6347e3, 'p', '8b4508', 'eax=arg（出参槽）'),
            (0x6f6347e6, 'p', '8b4940', 'ecx=[this+0x40]'),
            (0x6f6347e9, 'p', '8908', '[arg]=ecx（出参）'),
            (0x6f6347eb, 'p', '5d'),
            (0x6f6347ec, 'p', 'c20400', 'ret 4'),
        ], 'S7c 邻体槽 94 getter 全体'),
        (0x6f6347f0, 0x6f6347fe, [  # S7c 无序言体 6f6347f0 头
            (0x6f6347f0, 'p', '56'),
            (0x6f6347f1, 'p', '8bf1', 'esi=ecx（入口 this·无序言体）'),
            (0x6f6347f3, 'p', 'f6462020', 'test byte [esi+2],7'),
            (0x6f6347f7, 'j', ('75', 1868777504), 'jne'),
            (0x6f6347f9, 'c', 1868779920, 'call FUN_6f635190（this 直传）'),
        ], 'S7c 无序言体 6f6347f0 头'),
    ],
    'S8': [
        (0x6f3abbfa, 0x6f3abc17, [  # S8b slot28 站窗
            (0x6f3abbfa, 'p', '8bcf', 'mov ecx,edi（edi=[esi+0x124] 绑定引用）'),
            (0x6f3abbfc, 'p', 'c745ec00000000'),
            (0x6f3abc03, 'p', 'c745f000000000'),
            (0x6f3abc0a, 'c', 1868779920, 'call FUN_6f635190'),
            (0x6f3abc0f, 'p', '85c0', 'test eax,eax'),
            (0x6f3abc11, 'j', ('0f85', 1866120610), 'jne 隐藏尾 0x6f3abda2（非零→隐藏）'),
        ], 'S8b slot28 站窗'),
    ],
    'S9': [
        (0x6f1d5746, 0x6f1d5786, [  # S9 换算体头段
            (0x6f1d5746, 'p', '8bf9', 'edi=ecx（出参槽址）'),
            (0x6f1d5748, 'p', '897df0'),
            (0x6f1d574b, 'p', 'c70700000000', '[edi]=0（先清槽）'),
            (0x6f1d5751, 'p', '8b5d08', 'ebx=源对象'),
            (0x6f1d5754, 'p', 'c745fc00000000'),
            (0x6f1d575b, 'p', '85db', 'test ebx,ebx'),
            (0x6f1d575d, 'j', ('74', 1864193918), 'je（空源→槽保持 0）'),
            (0x6f1d575f, 'c', 1868778960, '标签取器 FUN_6f634dd0（mov eax,0x2b773377）'),
            (0x6f1d5764, 'p', '8b13'),
            (0x6f1d5766, 'p', '8bcb'),
            (0x6f1d5768, 'p', '8bf0'),
            (0x6f1d576a, 'p', 'ff521c', 'call [源 vt+0x1c]'),
            (0x6f1d576d, 'p', '8bd6'),
            (0x6f1d576f, 'p', '8bc8'),
            (0x6f1d5771, 'c', 1862466544, 'is-a 门 FUN_6f02fbf0'),
            (0x6f1d5776, 'p', '85c0', 'test eax,eax'),
            (0x6f1d5778, 'j', ('74', 1864193918)),
            (0x6f1d577a, 'p', '8bf3', 'esi=源（门过）'),
            (0x6f1d577c, 'j', ('eb', 1864193920)),
            (0x6f1d577e, 'p', '33f6', 'xor esi,esi（空源/门败）'),
            (0x6f1d5780, 'p', '8b0f', 'ecx=[edi]（旧值）'),
            (0x6f1d5782, 'p', '3bce', 'cmp ecx,esi'),
            (0x6f1d5784, 'j', ('74', 1864193952)),
        ], 'S9 换算体头段'),
    ],
}


def prov_of(data, entry, site):
    """站址 ecx 两级回溯：宿主入口线性反汇编至站址（须恰对齐）→取站前最近一条写 ecx 的指令 w1
    →其源为寄存器/栈槽时再取 w1 前最近一条写该寄存器/栈槽的指令 w2；并计 w1 与站之间的 call 数。
    返回 (w1_addr, w1_hex, w2_addr, w2_hex, calls_between, w1_text, w2_text)；入口 this 直传时前四项为 None；
    线性流不对齐返回 None。"""
    import capstone
    X86 = capstone.x86
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    ins = list(md.disasm(rd(data, entry, site - entry), entry))
    if not ins or ins[-1].address + ins[-1].size != site:
        return None

    def reg_id(name):
        return {'eax': X86.X86_REG_EAX, 'ecx': X86.X86_REG_ECX, 'edx': X86.X86_REG_EDX, 'ebx': X86.X86_REG_EBX,
                'esp': X86.X86_REG_ESP, 'ebp': X86.X86_REG_EBP, 'esi': X86.X86_REG_ESI, 'edi': X86.X86_REG_EDI}[name]

    def writer(k_from, reg=None, disp=None):
        for k in range(k_from, -1, -1):
            it = ins[k]
            if reg is not None:
                if it.mnemonic == 'call':
                    if reg == X86.X86_REG_EAX:
                        return it
                    continue
                try:
                    _, w = it.regs_access()
                except Exception:
                    w = []
                if reg in w:
                    return it
            else:
                for op in it.operands:
                    if (op.type == X86.X86_OP_MEM and op.mem.base == X86.X86_REG_EBP and op.mem.disp == disp
                            and op.mem.index == 0 and it.mnemonic in ('mov', 'lea', 'movzx', 'movsx')
                            and it.operands[0].type == X86.X86_OP_MEM):
                        return it
        return None

    k = len(ins) - 1
    w1 = writer(k, reg=X86.X86_REG_ECX)
    if w1 is None:
        return None, None, None, None, sum(1 for x in ins if x.mnemonic == 'call'), '入口 this（ecx 未改写）', None
    cb = sum(1 for x in ins if x.mnemonic == 'call' and w1.address < x.address < site)
    src = w1.op_str.split(',', 1)[1].strip() if ',' in w1.op_str else ''
    w2 = None
    if src in ('eax', 'ecx', 'edx', 'ebx', 'esi', 'edi'):
        w2 = writer(k - 1, reg=reg_id(src))
    elif src.startswith('dword ptr [ebp - '):
        w2 = writer(k - 1, disp=-int(src[len('dword ptr [ebp - '):-1], 16))
    return (w1.address, w1.bytes.hex(), None if w2 is None else w2.address, None if w2 is None else w2.bytes.hex(),
            cb, f'{w1.mnemonic} {w1.op_str}', None if w2 is None else f'{w2.mnemonic} {w2.op_str}')


def main():
    global PASS, FAIL
    with open(GAME_DLL, 'rb') as f:
        raw = f.read()
    say('BATTLE-SETTER-EV（battle 台账 R437）＝R435 沿留⑤⑥清账＝三 setter 与 FUN_6f377a50 下游＋FUN_6f635190 参数面')
    got = hashlib.sha256(raw).hexdigest()
    check(got == EXPECTED_SHA, f'S0 基准哈希 Game.dll（期望 {EXPECTED_SHA}·实际 {got}）')
    load_sections(raw)
    say(f'[PASS] S0 基准哈希 = {EXPECTED_SHA[:16]}…')

    # ── S1 三 setter ──
    for sec, lo, hi, disp in (('S1a', 0x6f3b3a60, 0x6f3b3a8e, 0x18), ('S1b', 0x6f3b3ac0, 0x6f3b3aee, 0x20),
                              ('S1c', 0x6f3b3a90, 0x6f3b3abe, 0x28)):
        spec = SPECS[lo]
        body(raw, sec, lo, hi, spec['nins'], spec['seh'], spec['pad'], spec['sha'], TILES[lo], spec['ret'], spec['nxt'])
        census(raw, sec, lo, [0x6f377b49 if lo == 0x6f3b3a60 else (0x6f377b53 if lo == 0x6f3b3ac0 else 0x6f377b62)],
               'setter')
    b60, b90, bc0 = rd(raw, 0x6f3b3a60, 46), rd(raw, 0x6f3b3a90, 46), rd(raw, 0x6f3b3ac0, 46)
    diff90 = [i for i in range(46) if b60[i] != b90[i]]
    diffc0 = [i for i in range(46) if b60[i] != bc0[i]]
    check(len(b60) == 46 and len(b90) == 46 and len(bc0) == 46, 'S1 三体各 46B')
    check(diff90 == [0x14, 0x1e, 0x25], f'S1 a60↔a90 仅三位移字节互异（实际 {diff90}）')
    check(diffc0 == [0x14, 0x1e, 0x25], f'S1 a60↔ac0 仅三位移字节互异（实际 {diffc0}）')
    check((b60[0x14], b60[0x1e], b60[0x25]) == (0x18, 0x1c, 0x1c), f'S1 a60 位移字节（实际 {(b60[0x14], b60[0x1e], b60[0x25])}）')
    check((b90[0x14], b90[0x1e], b90[0x25]) == (0x28, 0x2c, 0x2c), f'S1 a90 位移字节（实际 {(b90[0x14], b90[0x1e], b90[0x25])}）')
    check((bc0[0x14], bc0[0x1e], bc0[0x25]) == (0x20, 0x24, 0x24), f'S1 ac0 位移字节（实际 {(bc0[0x14], bc0[0x1e], bc0[0x25])}）')
    say('[PASS] S1 三 setter 同构＝46B/18 条·thiscall·ret 4·this+{d,d+4}←源非空?{[源+0xc],[源+0x10]}:{-1,-1}'
        '（{d,d+4}＝{0x18,0x1c}/{0x20,0x24}/{0x28,0x2c}）；E8 caller 各恰 1 站全在 FUN_6f377a50·E9/imm32 全零')

    # ── S2 FUN_6f377a50 ──
    spec = SPECS[0x6f377a50]
    calls = body(raw, 'S2', 0x6f377a50, 0x6f377b87, spec['nins'], spec['seh'], spec['pad'], spec['sha'],
                 TILES[0x6f377a50], spec['ret'], spec['nxt'])
    census(raw, 'S2', 0x6f377a50, [0x6f3753bd], '臂体')
    tg = dict(calls)
    for callee, form in ((0x6f276740, 'c21000'), (0x6f2762b0, 'c21000'), (0x6f276490, 'c20c00'), (0x6f276040, 'c20c00'),
                         (0x6f356ac0, 'c20800'), (0x6f668e40, 'c3'), (0x6f398950, 'c20800')):
        end = count_ins(raw, callee)[1]
        check(rd(raw, end - len(form) // 2, len(form) // 2).hex() == form,
              f'S2 callee ret 形对合 0x{callee:08x} 尾 {form}')
    pin(raw, 0x6f34fd03, 'c20c00', 'S2 callee ret 形对合 0x6f34fc10 命令错误提示 首个 ret 0xc（多 ret 体·三处 0x6f34fd03/fd17/fd28）')
    pin(raw, 0x6f398520, '33d28d4a01e9766efbff', 'S2 FUN_6f398520＝CGameUI 取器薄壳（xor edx,edx; lea ecx,[edx+1]; 尾跳 FUN_6f34f3a0·无 ret）')
    check([a for a, t in calls if t == 0x6f276740] == [0x6f377ad0] and [a for a, t in calls if t == 0x6f2762b0] == [0x6f377ad7]
          and [a for a, t in calls if t == 0x6f276490] == [0x6f377ae9] and [a for a, t in calls if t == 0x6f276040] == [0x6f377af0],
          'S2 四查询类站 {740@ad0, 2b0@ad7, 490@ae9, 040@af0}（R433 谱复钉）')
    say('[PASS] S2 FUN_6f377a50＝FindButton→selector=btn?[btn+0x5b8]:0 ∧ bit10(arg3)==0→计数包裹内 '
        'kind==0x100?{selector?740:2b0(四参)}:{selector?490:040(三参)}→r!=0 错误路径（push 0 第三参）返 0／'
        'r==0：[CGameUI+0x210] 记录 {+0xc=arg1,+0x10=arg2,+0x14=arg3}＋三 setter(arg1/arg5/主选单位)＋'
        'FUN_6f356ac0(CGameUI,记录,1) 返 1；E8 caller 恰 1 站 0x6f3753bd∈FUN_6f3752c0；callee ret 形 9 体对合')

    # ── S3 分派体站窗 ──
    say('')
    say('── S3 分派体 FUN_6f3752c0 臂调用站窗（五参编组）──')
    for lo, hi, items, sec in WINDOWS['S3']:
        tile(raw, lo, hi, items, sec)
    say('[PASS] S3 站 0x6f3753bd 实参＝push arg5([ebp+0x18])·push edi·push arg3·push arg2·push arg1·ecx=this'
        '（五栈参 (arg1,arg2,arg3,arg4=edi,arg5)·ret 0x14 对合）')

    # ── S4 this 身份链 ──
    say('')
    say('── S4 this 身份链＝CGameUI 构造体行 0x204..0x209＋CTargetMode 构造器＋RTTI ──')
    for lo, hi, items, sec in WINDOWS['S4']:
        tile(raw, lo, hi, items, sec)
    spec = SPECS[0x6f34b7d0]
    body(raw, 'S4b', 0x6f34b7d0, 0x6f34b85c, spec['nins'], spec['seh'], spec['pad'], spec['sha'],
         TILES[0x6f34b7d0], spec['ret'], spec['nxt'])
    census(raw, 'S4b', 0x6f34b7d0, [0x6f34b477], 'CTargetMode 构造器')
    for vt, nm in ((0x6f98be80, '.?AVCTargetMode@@'), (0x6f98e0ec, '.?AVCSelectMode@@'), (0x6f98beb0, '.?AVCDragSelectMode@@'),
                   (0x6f98bee0, '.?AVCDragScrollMode@@'), (0x6f98bf10, '.?AVCSignalMode@@'), (0x6fa4a704, '.?AVCUnit@@')):
        got_nm = rtti_name(raw, vt)
        check(got_nm == nm, f'S4 RTTI vt 0x{vt:08x}（期望 {nm}·实际 {got_nm}）')
    check(rd32(raw, 0x6fa4a5d8) == 0x000d0142, 'S4 哨兵 [0x6fa4a5d8]=0x000d0142')
    with open(ORDER_TABLE_PATH, 'r', encoding='utf-8') as f:
        import re
        tbl = re.findall(r'\("([^"]+)",\s*0x([0-9A-Fa-f]{8})\)', f.read())
    check(len(tbl) == 348, f'S4 ORDER_TABLE 条数（期望 348·实际 {len(tbl)}）')
    hit = [n for n, v in tbl if int(v, 16) == 0x000d0142]
    ctl = {n: v for n, v in tbl if int(v, 16) in (0x000d00c6, 0x000d0003)}
    check(hit == [] and ctl.get('unroot', '').upper() == '000D00C6' and 'smart' not in ctl,
          f'S4 ORDER_TABLE 机械 join（0xd0142 表外·unroot 对照在表·smart 表外＝实际 hit={hit} ctl={ctl}）')
    with open(LAYOUT_ANCHORS_PATH, 'r', encoding='utf-8') as f:
        la = f.read()
    check('pub const ABILITY_SENTINEL: u32 = 0xd0142;' in la, 'S4 layout_anchors.rs ABILITY_SENTINEL=0xd0142 join')
    say('[PASS] S4 [CGameUI+0x210]＝行 0x205 alloc(0x38)→构造器 FUN_6f34b7d0→vt 0x6f98be80 .?AVCTargetMode@@'
        '（存站 0x6f34b4ae）；[+0x214]＝行 0x204 alloc(0x34)→FUN_6f371a30→vt 0x6f98e0ec CSelectMode（存站 0x6f34b456）；'
        '+0x218 CDragSelectMode／+0x21c CDragScrollMode／+0x220 FUN_6f3c29b0→vt 0x6f99556c／+0x224 CSignalMode；'
        'CTargetMode 构造初值＝+0xc=0·+0x10=[0x6fa4a5d8]=0xd0142 哨兵（348 静态订单表外）·+0x14=0·'
        '+0x18..+0x2c 六 dword=−1·+0x30=0；构造器 E8 caller 恰 1 站 0x6f34b477')

    # ── S5 下游 FUN_6f356ac0 ──
    spec = SPECS[0x6f356ac0]
    body(raw, 'S5', 0x6f356ac0, 0x6f356bea, spec['nins'], spec['seh'], spec['pad'], spec['sha'],
         TILES[0x6f356ac0], spec['ret'], spec['nxt'])
    census(raw, 'S5', 0x6f356ac0, CALLERS_356AC0, '切换体')
    with open(HANDLER_STACK_PATH, 'r', encoding='utf-8') as f:
        hs = f.read()
    for tok in ('pub const CGAMEUI_HANDLER_FIELD: u32 = 0x1b4;', 'pub const FN_HANDLER_SWITCH: u32 = 0x6f35_6ac0;',
                'pub const SWITCH_WRITE_SITE: u32 = 0x6f35_6be1;', 'pub const SWITCH_EBX_SITE: u32 = 0x6f35_6ae8;',
                'pub const FN_RESTORE_TOP: u32 = 0x6f35_6e50;', 'pub const FN_ARCHIVE_PUSH: u32 = 0x6f34_cd50;',
                'pub const FN_SWITCH_SOUND: u32 = 0x6f39_2200;'):
        check(tok in hs, f'S5 handler_stack.rs 锚 join「{tok}」')
    say('[PASS] S5 FUN_6f356ac0＝输入处理器切换体（handler_stack.rs:28 join·E-0177 别名「模态菜单切换体」）'
        f'298B/101 条·ret 8·E8 恰 {len(CALLERS_356AC0)} 站（含 FUN_6f377a50 站 0x6f377b74·FUN_6f375100 站 0x6f3751e1）·零 E9/imm32')

    # ── S6 下游读方（分发核）──
    say('')
    say('── S6 分发核 FUN_6f3a62a0 读回 CTargetMode 记录（this=edi）──')
    for lo, hi, items, sec in WINDOWS['S6']:
        tile(raw, lo, hi, items, sec)
    say('[PASS] S6 分派核 edi=this（mov edi,ecx @0x6f3a62c8）→FindButton([CGameUI+0x3c8], [edi+0xc], [edi+0x10])'
        '（与各臂 (arg1,arg2) 同形）／[edi+0x14]>>25&1 @0x6f3a63c7／[edi+0x14]&0x3ff＝kind @0x6f3a6486'
        '＝R429「kind 切换＝[edi+0x14]&0x3ff」读法坐实为读回 CTargetMode 记录')

    # ── S7 FUN_6f635190 参数面 ──
    spec = SPECS[0x6f635190]
    body(raw, 'S7', 0x6f635190, 0x6f6351bb, spec['nins'], spec['seh'], spec['pad'], spec['sha'],
         TILES[0x6f635190], spec['ret'], spec['nxt'])
    e8 = census(raw, 'S7', 0x6f635190, [p[0] for p in PROV], '门')
    say(f'[PASS] S7 E8 恰 {len(e8)} 站＝' + ' '.join(f'{s:08x}' for s in e8))
    say('')
    say('── S7b 逐站 ecx 两级回溯（站·宿主入口·ecx 写方·源上一写方·站前 call 间隔）──')
    for site, entry, w1a, w1h, w2a, w2h in PROV:
        got = prov_of(raw, entry, site)
        check(got is not None and got[0] == w1a and got[1] == w1h and got[2] == w2a and got[3] == w2h and got[4] == 0,
              f'S7b 站 0x{site:08x} ecx 回溯（期望 ({w1a and hex(w1a)}, {w1h}, {w2a and hex(w2a)}, {w2h}, 0)·实际 {got}）')
        if got is None:
            continue
        t1 = f'[{got[0]:08x}] {got[5]}' if got[0] is not None else '入口 this（ecx 未改写）'
        t2 = f' ← [{got[2]:08x}] {got[6]}' if got[2] is not None else ''
        say(f'  {site:08x} 宿主≈{entry:08x} (+0x{site - entry:x})  ecx←{t1}{t2}')
    for slot, fn, off in ((0x6fa4a7b8, 0x6f67ff40, 0xb), (0x6fa4a7f8, 0x6f662870, 0x9)):
        check(rd32(raw, slot) == fn, f'S7c CUnit vt 槽 0x{slot:08x}＝0x{fn:08x}')
        vb, idx, cn = vt_home(raw, slot)
        check(vb == 0x6fa4a704 and cn == nm_unit, f'S7c 槽 0x{slot:08x} 归属（期望 {nm_unit}·实际 {cn}）')
        check(rd(raw, fn, 3) == b'\x55\x8b\xec' and rd(raw, fn + off, 1) == b'\xe8' and call_target(raw, fn + off) == 0x6f635190
              and b'\xe8' not in rd(raw, fn + 3, off - 3), f'S7c 0x{fn:08x} 体首 call（+0x{off:x}）＝FUN_6f635190')
    for lo, hi, items, sec in WINDOWS['S7c']:
        tile(raw, lo, hi, items, sec)
    say(f'[PASS] S7c CUnit vt 槽 45(+0xb4)=FUN_6f67ff40·槽 61(+0xf4)=FUN_6f662870＝体首站 ecx=入口 this 直调 FUN_6f635190')
    names = []
    for slot in (0x6fa4a0c4, 0x6fa4a290, 0x6fa4a464, 0x6fa4a87c, 0x6fa6a9ac):
        check(rd32(raw, slot) == 0x6f6347e0, f'S7c 槽 0x{slot:08x}＝FUN_6f6347e0')
        vb, idx, cn = vt_home(raw, slot)
        check(idx == 94 and cn in FIVE_CLASSES, f'S7c 槽 94 归属（期望五类·实际 {cn} 槽 {idx}）')
        names.append(f'{cn}.vt=0x{vb:08x}')
    check(scan_rel(raw, 0xE8, 0x6f6347e0) == [] and scan_rel(raw, 0xE9, 0x6f6347e0) == [],
          'S7c FUN_6f6347e0 E8/E9 直调零')
    check(scan_imm(raw, 0x6f6347e0) == [('.rdata', s) for s in (0x6fa4a0c4, 0x6fa4a290, 0x6fa4a464, 0x6fa4a87c, 0x6fa6a9ac)],
          f'S7c FUN_6f6347e0 imm32 引用恰五 vtable 槽（实际 {scan_imm(raw, 0x6f6347e0)}）')
    say('[PASS] S7c 邻体 vt 槽 94(+0x178)＝FUN_6f6347e0＝[this+0x40] 出参 getter（15B/7 条·ret 4·零 E8/E9）＝'
        + '／'.join(names) + ' 五类共享（非 FUN_6f635190 宿主）')
    check(rd(raw, 0x6f6347ef, 1) == b'\xcc' and rd(raw, 0x6f6347f0, 3).hex() == '568bf1'
          and call_target(raw, 0x6f6347f9) == 0x6f635190 and b'\xe8' not in rd(raw, 0x6f6347f0, 9),
          'S7c 站 0x6f6347f9 宿主＝后继无序言体 0x6f6347f0（56 8bf1…·esi=ecx→入口 this 直传）')
    check([p for p in PROV if p[0] == 0x6f6347f9] == [(0x6f6347f9, 0x6f6347f0, None, None, None, None)],
          'S7c PROV 表 0x6f6347f9 行＝(入口 0x6f6347f0·入口 this)')
    say('[PASS] S7c 站 0x6f6347f9 属 FUN_6f6347e0 之后继无序言体 0x6f6347f0（非 6f6347e0 本体·55 8b ec 回扫盲区）')
    for fn, off, n8, n9 in ((0x6f67fb00, 0x8, 10, 1), (0x6f6b8c00, 0x13, 6, 0)):
        check(rd(raw, fn, 3) == b'\x55\x8b\xec' and rd(raw, fn + off, 1) == b'\xe8'
              and call_target(raw, fn + off) == 0x6f635190 and b'\xe8' not in rd(raw, fn + 3, off - 3),
              f'S7c 入口 this 直传体 0x{fn:08x}（call 站 +0x{off:x}）')
        e8n, e9n = scan_rel(raw, 0xE8, fn), scan_rel(raw, 0xE9, fn)
        check(len(e8n) == n8 and len(e9n) == n9 and scan_imm(raw, fn) == [],
              f'S7c 0x{fn:08x} 引用谱（期望 E8 {n8}/E9 {n9}/imm32 0·实际 {len(e8n)}/{len(e9n)}/{len(scan_imm(raw, fn))}）')
    say('[PASS] S7c 入口 this 直传另两体＝FUN_6f67fb00（站 +0x8·E8 10/E9 1）／FUN_6f6b8c00（站 +0x13·E8 6）')

    # ── S8 邻接体负结论 ──
    census(raw, 'S8', 0x6f3b3950, [], '邻体 +0x5a8 setter')
    census(raw, 'S8', 0x6f3b3b70, [0x6f1f47e9], '邻体 +0x3c setter')
    census(raw, 'S8', 0x6f3b3af0, [0x6f52f7e4, 0x6f52f83b, 0x6f52f890, 0x6f54196b, 0x6f54d753], '邻体引用对 setter（is-a 门）')
    check(rd(raw, 0x6f3b3a60 - 10, 10).hex() == '008be55dc3cccccccccc', 'S8 三 setter 带前邻体尾（…mov esp,ebp; pop ebp; ret 0xc＋CC×8）')
    check(rd(raw, 0x6f3b3b64, 12).hex() == 'cccccccccccccccccccccccc', 'S8 带尾 CC×12（[0x6f3b3af0,0x6f3b3b64) 后）')
    for lo, hi, items, sec in WINDOWS['S8']:
        tile(raw, lo, hi, items, sec)
    say('[PASS] S8b COccupUI slot28 站 0x6f3abc0a（R435/e0264 g1 语境复钉）＝mov ecx,edi（edi=[esi+0x124] 绑定引用）'
        '→call FUN_6f635190→test eax,eax→jne 隐藏尾 0x6f3abda2＝非零→隐藏支（e0264 D 节读法一致）')
    say('[PASS] S8 邻接体非 setter 族＝FUN_6f3b3950（+0x5a8·E8 零）／FUN_6f3b3b70（+0x3c←[arg]·E8 恰 1 站 0x6f1f47e9 域外）／'
        'FUN_6f3b3af0（引用对 +0x18/+0x1c 带 is-a 门·E8 恰 5 站全在 0x6f52f–0x6f54d 带）')

    # ── S9 勘正候选依据 ──
    say('')
    say('── S9 勘正候选依据（核内 [ebp+0xc] 槽复用＝换算体 FUN_6f1d5720）──')
    for lo, hi, items, sec in WINDOWS['S9']:
        tile(raw, lo, hi, items, sec)
    census(raw, 'S9', 0x6f1d5720, CALLERS_1D5720, '换算体')
    say('[PASS] S9 核内 [ebp+0xc] 入口＝int 类型码（cmp esi,4／cmp esi,1）→FUN_6f1d5720(&[ebp+0xc],arg1)'
        f'（[edi]=0 先清槽→源非空→标签取器 FUN_6f634dd0（mov eax,0x2b773377）→call [源 vt+0x1c]→is-a 门 FUN_6f02fbf0→'
        f'门过 esi=源否则 0→旧值释放→inc [源+4]→落槽＝带型签门的引用计数持有·E8 恰 {len(CALLERS_1D5720)} 站含核内站 0x6f3a6341）'
        '→槽复用为 arg1 记录对象的持有槽→站 0x6f3a646a ecx=[ebp+0xc]＝arg1 记录对象（非入口 arg2）')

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
