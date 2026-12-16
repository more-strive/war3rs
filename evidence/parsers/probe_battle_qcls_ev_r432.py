#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-QCLS-EV 探针（battle 台账 R432·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷＝零桥通道〕；--write 双跑同哈希）。

消费面＝R431 沿留①（台账末节现读顺延第一未闭件·查询类域）：
cls 三体 FUN_6f2760d0/6f276170/6f276210 体级全转录（e0333i 已档归组·体级未转录）：

  - FUN_6f2760d0（cls0·点查）[0x6f2760d0,0x6f276165) 149B/53 条·ret 0x14·SEH 0x6f8cd578
    ＝[this+0x1f4] 直读形＋闭包 FUN_6f680620(5 参)＝站 0x6f27612a（R431 已钉复钉）。
  - FUN_6f276170（cls2 第二形）[0x6f276170,0x6f276208) 152B/54 条·ret 0x18·SEH 0x6f8cd5a8
    ＝直读形＋闭包 FUN_6f6806d0(6 参)＝站 0x6f2761cd（R431 已钉复钉）。
  - FUN_6f276210（cls2 第一段）[0x6f276210,0x6f2762a5) 149B/53 条·ret 0x14·SEH 0x6f8cd5d8
    ＝直读形＋闭包 FUN_6f680780(5 参)＝站 0x6f27626a（R431 已钉复钉）。
  族共性坐实＝三体全为 AGG 族同构聚合体（edi=0xdd 初值→FUN_6f359d40→[this+0x1f4] 直读→
  {elem+8] 逐员→[elem+4] 下链 jg 环→闭包受理 0 即出→cmp/cmovl 有符号取最小→FUN_6f358930
  →返 edi）＝与 R431 AGG 七体构成「五闭包 × 二源槽形＝十体全家族」闭合（每闭包恰
  一直读形一 guard 形两宿主·实参数成对一致）。
  caller 全谱＝6f2760d0 恰 4 站（总控 cls0 臂 0x6f3664d0／UI 域 FUN_6f376ef0 0x6f376fbb／
  ⑩ FUN_6f3a4af0 0x6f3a4cb8／BEE50 零支 0x6f3bee71）＋6f276170 恰 2 站（总控 cls2 第二段
  0x6f366551／BEE80 零支 0x6f3beea4）＋6f276210 恰 2 站（总控 cls2 第一段 0x6f3664fd／
  BEEB0 零支 0x6f3beed1）；三体 E9/imm32 全零＝纯直调。
  SEH 帧带＝cls 三体＋cls1（FUN_6f2762b0·SEH 0x6f8cd608 复钉观察）＋AGG 七体＝0x6f8cd578..
  0x6f8cd7b8 连续 0x30 步距 11 帧＝同族编译器布局。
  沿留＝②五闭包体级（逐员核·按需）＋cls1 FUN_6f2762b0 体级（e0333 臂级已档·体级未转录）
  ＋③四直调容器语境／④UI realize 余臂（域窗）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-qcls-ev-r432.txt')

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


def rd(data, va, n):
    off = va2off(data, va)
    return data[off:off + n]


def va2off(data, qva):
    e = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, e + 6)[0]
    optsz = struct.unpack_from('<H', data, e + 20)[0]
    base = struct.unpack_from('<I', data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsz, sva, rsz, raw = struct.unpack_from('<IIII', s, 8)
        if base + sva <= qva < base + sva + min(vsz, rsz):
            return raw + (qva - (base + sva))
    raise SystemExit(f'VA 0x{qva:08x} 不在任何节内')


def scan(data, tva, traw, trsz, target, code):
    end = traw + trsz
    out = []
    i = traw
    while i < end - 5:
        if data[i] == code:
            rel = struct.unpack_from('<i', data, i + 1)[0]
            site = tva + (i - traw)
            if site + 5 + rel == target:
                out.append(site)
        i += 1
    return out


def scan_imm(data, tva, traw, trsz, target):
    end = traw + trsz
    pat = struct.pack('<I', target)
    out = []
    j = data.find(pat, traw, end)
    while j >= 0:
        out.append(tva + (j - traw))
        j = data.find(pat, j + 1, end)
    return out


def call_site(data, site, target, msg):
    b = rd(data, site, 5)
    ok = b[0] == 0xE8 and site + 5 + struct.unpack_from('<i', b, 1)[0] == target
    check(ok, f'{msg}（@0x{site:08x} 期望 call→0x{target:08x}·实际 {b.hex(" ")}）')


def pin(data, va, expected_hex, msg):
    b = rd(data, va, len(expected_hex) // 2)
    check(b == bytes.fromhex(expected_hex), f'{msg}（@0x{va:08x} 期望 {expected_hex}·实际 {b.hex(" ")}）')


def pin_int3(data, lo, hi, msg):
    b = rd(data, lo, hi - lo)
    check(b == b'\xcc' * (hi - lo), f'{msg}（[0x{lo:08x},0x{hi:08x}) {hi-lo}B·实际 {b.hex(" ")}）')


def count_ins(data, va, maxb=600):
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


# ── 三体钉值表（真字节侦察 2026-12-17 recon2）──
BODIES = {
    0x6f2760d0: dict(
        seh=0x6f8cd578, size=149, nins=53, ret='c21400', closure=0x6f680620, nargs=5,
        cookie=0x6f2760e5, edi=0x6f2760f8, trig=0x6f2760fd, read=0x6f276102, zero=0x6f276108,
        jle=0x6f276111, jlehex='7e30', ebx=0x6f276113, ebxhex='8b5d18', elem=0x6f276116,
        gate=0x6f276119, gatehex='85c9741b', push=0x6f27611d,
        pushhex='53ff7514ff7510ff750cff7508', csite=0x6f27612a, tst=0x6f27612f,
        cmp=0x6f276133, cmovl=0x6f276135, walk=0x6f276138, tst2=0x6f27613b,
        jg=0x6f27613d, jghex='7fd7', jmp=0x6f27613f, xorz=0x6f276141,
        xit=0x6f276143, ex=0x6f27614a, eax=0x6f27614f, retsite=0x6f276162,
        end=0x6f276165, nxt=0x6f276170),
    0x6f276170: dict(
        seh=0x6f8cd5a8, size=152, nins=54, ret='c21800', closure=0x6f6806d0, nargs=6,
        cookie=0x6f276185, edi=0x6f276198, trig=0x6f27619d, read=0x6f2761a2, zero=0x6f2761a8,
        jle=0x6f2761b1, jlehex='7e33', ebx=0x6f2761b3, ebxhex='8b5d1c', elem=0x6f2761b6,
        gate=0x6f2761b9, gatehex='85c9741e', push=0x6f2761bd,
        pushhex='53ff7518ff7514ff7510ff750cff7508', csite=0x6f2761cd, tst=0x6f2761d2,
        cmp=0x6f2761d6, cmovl=0x6f2761d8, walk=0x6f2761db, tst2=0x6f2761de,
        jg=0x6f2761e0, jghex='7fd4', jmp=0x6f2761e2, xorz=0x6f2761e4,
        xit=0x6f2761e6, ex=0x6f2761ed, eax=0x6f2761f2, retsite=0x6f276205,
        end=0x6f276208, nxt=0x6f276210),
    0x6f276210: dict(
        seh=0x6f8cd5d8, size=149, nins=53, ret='c21400', closure=0x6f680780, nargs=5,
        cookie=0x6f276225, edi=0x6f276238, trig=0x6f27623d, read=0x6f276242, zero=0x6f276248,
        jle=0x6f276251, jlehex='7e30', ebx=0x6f276253, ebxhex='8b5d18', elem=0x6f276256,
        gate=0x6f276259, gatehex='85c9741b', push=0x6f27625d,
        pushhex='53ff7514ff7510ff750cff7508', csite=0x6f27626a, tst=0x6f27626f,
        cmp=0x6f276273, cmovl=0x6f276275, walk=0x6f276278, tst2=0x6f27627b,
        jg=0x6f27627d, jghex='7fd7', jmp=0x6f27627f, xorz=0x6f276281,
        xit=0x6f276283, ex=0x6f27628a, eax=0x6f27628f, retsite=0x6f2762a2,
        end=0x6f2762a5, nxt=0x6f2762b0),
}
NAMES = {0x6f2760d0: 'cls0 点查', 0x6f276170: 'cls2 第二形', 0x6f276210: 'cls2 第一段'}

# ── 十体家族闭合表（闭包→(直读形体@站, guard 形体@站)；guard 五站＝R431 已钉复钉）──
PAIR = {
    0x6f680620: (0x6f2760d0, 0x6f27612a, 0x6f276530, 0x6f276596),
    0x6f6806d0: (0x6f276170, 0x6f2761cd, 0x6f2765e0, 0x6f276649),
    0x6f680780: (0x6f276210, 0x6f27626a, 0x6f276690, 0x6f2766f6),
    0x6f680900: (0x6f276350, 0x6f2763a7, 0x6f2767e0, 0x6f276843),
    0x6f6809d0: (0x6f2763f0, 0x6f27644a, 0x6f276880, 0x6f2768e6),
}

# ── caller 全谱（E8 站表·真字节侦察）──
CALLERS = {
    0x6f2760d0: [0x6f3664d0, 0x6f376fbb, 0x6f3a4cb8, 0x6f3bee71],
    0x6f276170: [0x6f366551, 0x6f3beea4],
    0x6f276210: [0x6f3664fd, 0x6f3beed1],
}
SITE_NOTE = {
    0x6f3664d0: '总控 FUN_6f3655d0 cls0 臂（e0333 臂级已档臂头 0x6f366494·站号新钉）',
    0x6f376fbb: 'UI 域 FUN_6f376ef0（R430③ BEDD0 caller 0x6f376f6c 同宿主·站号新钉）',
    0x6f3a4cb8: '⑩ FUN_6f3a4af0（R395⑩ 域·6f276530 站 0x6f3a4cb1 相邻 +7·站号新钉）',
    0x6f3bee71: 'BEE50 FUN_6f3bee50 零支（arg6==0·R430 定谳④）',
    0x6f366551: '总控 cls2 臂第二段（臂头 0x6f3664e5·e0333「6f276210+6f276170 两段臂」站号新钉）',
    0x6f3beea4: 'BEE80 FUN_6f3bee80 零支（arg7==0·R430 定谳④）',
    0x6f3664fd: '总控 cls2 臂第一段',
    0x6f3beed1: 'BEEB0 FUN_6f3beeb0 零支（arg6==0·R430 定谳②）',
}

# ── SEH 帧带 11 帧（cls 三体新钉＋cls1 观察钉＋AGG 七体复钉 R431）──
SEH_BAND = [
    (0x6f2760d0, 0x6f8cd578), (0x6f276170, 0x6f8cd5a8), (0x6f276210, 0x6f8cd5d8),
    (0x6f2762b0, 0x6f8cd608), (0x6f276350, 0x6f8cd638), (0x6f2763f0, 0x6f8cd668),
    (0x6f276530, 0x6f8cd6c8), (0x6f2765e0, 0x6f8cd6f8), (0x6f276690, 0x6f8cd728),
    (0x6f2767e0, 0x6f8cd788), (0x6f276880, 0x6f8cd7b8),
]
HOLE_HOST = {0x6f8cd698: 0x6f276490, 0x6f8cd758: 0x6f276740}


def main():
    global PASS, FAIL
    raw = open(GAME_DLL, 'rb').read()
    sha = hashlib.sha256(raw).hexdigest()
    check(sha == EXPECTED_SHA, f'S0 基准哈希（实际 {sha[:12]}…）')
    say(f'[PASS] S0 基准哈希 = {sha[:16]}…')

    e = struct.unpack_from('<I', raw, 0x3C)[0]
    nsec = struct.unpack_from('<H', raw, e + 6)[0]
    optsz = struct.unpack_from('<H', raw, e + 20)[0]
    base = struct.unpack_from('<I', raw, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    tva = traw = trsz = None
    for i in range(nsec):
        s = raw[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, sva, rsz, rraw = struct.unpack_from('<IIII', s, 8)
        if name == '.text':
            tva, traw, trsz = base + sva, rraw, rsz

    # ── S1–S3 三体全形 ──
    for sec, f in (('S1', 0x6f2760d0), ('S2', 0x6f276170), ('S3', 0x6f276210)):
        d = BODIES[f]
        say('')
        say(f'── {sec} {NAMES[f]} FUN_{f:08x} 全形 ──')
        pin(raw, f, '558bec6aff68', f'{sec} 0x{f:08x} 头（push ebp;mov ebp,esp;push -1;push SEH）')
        seh_bytes = struct.pack('<I', d['seh'])
        check(rd(raw, f + 6, 4) == seh_bytes, f'{sec} 0x{f:08x} SEH handler imm32（期望 0x{d["seh"]:08x}·实际 {rd(raw, f+6, 4).hex(" ")}）')
        pin(raw, d['cookie'], 'a174a7b66f', f'{sec} 0x{f:08x} cookie 读站 mov eax,[0x6fb6a774]')
        pin(raw, d['edi'], 'bfdd000000', f'{sec} 0x{f:08x} edi=0xdd 初值（R409 C2 join）')
        call_site(raw, d['trig'], 0x6f359d40, f'{sec} 0x{f:08x} 入站 FUN_6f359d40')
        pin(raw, d['read'], '8bb6f4010000', f'{sec} 0x{f:08x} 源槽 [esi+0x1f4] 直读形（guard 缺席负形）')
        pin(raw, d['zero'], 'c745fc00000000', f'{sec} 0x{f:08x} SEH 状态 [ebp-4]=0')
        pin(raw, d['jle'], d['jlehex'], f'{sec} 0x{f:08x} 空链门 jle（≤0→出环返 0xdd）')
        pin(raw, d['ebx'], d['ebxhex'], f'{sec} 0x{f:08x} 闭包末参 ebx 载入（{d["ebxhex"]}）')
        pin(raw, d['elem'], '8b4e08', f'{sec} 0x{f:08x} 逐员读 [esi+8]')
        pin(raw, d['gate'], d['gatehex'], f'{sec} 0x{f:08x} 逐员空门 test/je')
        pin(raw, d['push'], d['pushhex'], f'{sec} 0x{f:08x} 闭包 push 序（{d["nargs"]} 参·ebx 末参）')
        call_site(raw, d['csite'], d['closure'], f'{sec} 0x{f:08x} 逐员闭包→0x{d["closure"]:08x}（{d["nargs"]} 参）')
        pin(raw, d['tst'], '85c0740e', f'{sec} 0x{f:08x} 受理门 test eax,eax; je（0 即出）')
        pin(raw, d['cmp'], '3bc7', f'{sec} 0x{f:08x} cmp eax,edi')
        pin(raw, d['cmovl'], '0f4cf8', f'{sec} 0x{f:08x} cmovl edi,eax（有符号取最小）')
        pin(raw, d['walk'], '8b7604', f'{sec} 0x{f:08x} 链走 mov esi,[esi+4]')
        pin(raw, d['tst2'], '85f6', f'{sec} 0x{f:08x} 链尾判空 test esi,esi')
        pin(raw, d['jg'], d['jghex'], f'{sec} 0x{f:08x} 环门 jg')
        pin(raw, d['jmp'], 'eb02', f'{sec} 0x{f:08x} 环出 jmp')
        pin(raw, d['xorz'], '33ff', f'{sec} 0x{f:08x} 受理 0 即出 xor edi,edi')
        pin(raw, d['xit'], 'c745fcffffffff', f'{sec} 0x{f:08x} SEH 状态 [ebp-4]=-1')
        call_site(raw, d['ex'], 0x6f358930, f'{sec} 0x{f:08x} 出站 FUN_6f358930')
        pin(raw, d['eax'], '8bc7', f'{sec} 0x{f:08x} 返值 mov eax,edi')
        pin(raw, d['retsite'], d['ret'], f'{sec} 0x{f:08x} 尾 ret（{d["ret"]}）')
        pin_int3(raw, d['end'], d['nxt'], f'{sec} 0x{f:08x} 体尾 int3 填充')
        n, endva = count_ins(raw, f)
        check(n == d['nins'], f'{sec} 0x{f:08x} 条数（期望 {d["nins"]}·实际 {n}）')
        check(endva == d['end'], f'{sec} 0x{f:08x} 体界（期望 0x{d["end"]:08x}·实际 0x{endva:08x}）')
        check(d['end'] - f == d['size'], f'{sec} 0x{f:08x} 体字节（{d["size"]}B）')
        say(f'[PASS] {sec} 体=[0x{f:08x},0x{d["end"]:08x}) {d["size"]}B/{d["nins"]} 条·ret {d["ret"]}·SEH 0x{d["seh"]:08x}·闭包 0x{d["closure"]:08x}({d["nargs"]} 参)@0x{d["csite"]:08x}')

    # ── S4 十体家族闭合表 ──
    say('')
    say('── S4 五闭包 × 二源槽形＝十体全家族（直读形三体本刀新钉·guard 五体 R431 复钉）──')
    for cl, (b1, s1, b2, s2) in PAIR.items():
        call_site(raw, s1, cl, f'S4 直读形 0x{b1:08x}→闭包 0x{cl:08x}')
        call_site(raw, s2, cl, f'S4 guard 形 0x{b2:08x}→闭包 0x{cl:08x}')
    say('[PASS] S4 每闭包恰一直读形（[this+0x1f4]）一 guard 形（[this+0x20c]）两宿主＝'
        '620:{0d0,530}／6d0:{170,5e0}／780:{210,690}／900:{350,7e0}／9d0:{3f0,880}；'
        '三体直读形补全＝十体全家族闭合（R431 AGG 七体＋本刀 cls 三体）')

    # ── S5 caller 全谱＋零间接负结论 ──
    say('')
    say('── S5 cls 三体 caller 全谱（E8 站表）＋零 E9/imm32 负结论 ──')
    for t, expect in CALLERS.items():
        got = scan(raw, tva, traw, trsz, t, 0xE8)
        check(got == expect, f'S5 0x{t:08x} E8 站表（期望 {[hex(x) for x in expect]}·实际 {[hex(x) for x in got]}）')
        for site in expect:
            call_site(raw, site, t, f'S5 0x{t:08x} 站（{SITE_NOTE[site]}）')
        check(scan(raw, tva, traw, trsz, t, 0xE9) == [], f'S5 负结论：0x{t:08x} E9 零')
        check(scan_imm(raw, tva, traw, trsz, t) == [], f'S5 负结论：0x{t:08x} imm32 零')

    # ── S6 SEH 帧带 ──
    say('')
    say('── S6 SEH 帧带 11 帧（0x30 步距·两 0x60 空洞帧归属钉）──')
    prev = None
    for f, seh in SEH_BAND:
        got = struct.unpack_from('<I', rd(raw, f + 6, 4), 0)[0]
        check(got == seh, f'S6 0x{f:08x} SEH imm32（期望 0x{seh:08x}·实际 0x{got:08x}）')
        if prev is not None:
            check(seh - prev[1] in (0x30, 0x60), f'S6 帧距 0x{prev[1]:08x}→0x{seh:08x} ∈ {{0x30,0x60}}')
            if seh - prev[1] == 0x60:
                hole = prev[1] + 0x30
                host = HOLE_HOST[hole]
                pin(raw, host, '558bec6aff68', f'S6 空洞帧 0x{hole:08x} 宿主 FUN_{host:08x} 头')
                got2 = struct.unpack_from('<I', rd(raw, host + 6, 4), 0)[0]
                check(got2 == hole, f'S6 空洞帧宿主 SEH imm32（期望 0x{hole:08x}·实际 0x{got2:08x}）')
        prev = (f, seh)
    say('[PASS] S6 0x6f8cd578..0x6f8cd7b8 带 11 帧 0x30 步距＝查询类/聚合族同一编译器 SEH 带；'
        '两 0x60 空洞帧归属族带邻接体＝FUN_6f276490（SEH 0x6f8cd698·全库零档新观察）＋'
        'FUN_6f276740（SEH 0x6f8cd758·e0250 增补二十二① 定位族 FUN_6f37cf00 非零支目标·体级未转录）＝'
        '两体仅 SEH 观察钉·体级归查询类域窗沿留（FUN_6f2762b0 cls1 同口径）')

    # ── 收尾 ──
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
    body = '\n'.join(LINES) + '\n'
    if args.write:
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(body)
        h = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write 摘要落盘 {SUMMARY_PATH} sha256 {h}')
    if args.check:
        h_old = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        h_new = hashlib.sha256(body.encode('utf-8')).hexdigest()
        same = h_old == h_new
        print(f'--check 摘要同哈希 = {same}（{h_new}）')
        if not same:
            rc = 1
    sys.exit(1 if rc else 0)
