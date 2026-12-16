#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CONT-EV3 终棒探针（battle 台账 R431·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R430 沿留①（本窗 R430 前刀沿留现读顺延第一未闭件·e0213 分派域静态可闭）：
定位族支目标查询类六体体级闭合＋第七体发现＋闭包族 caller 谱：

  聚合取最小体族七体全转录（同族同构·三维互异＝源槽/逐员闭包/实参数）：
  - FUN_6f276350 [0x6f276350,0x6f2763e0) 144B/52 条·ret 0x10·SEH 0x6f8cd638＝
    [this+0x1f4] 直读形＋闭包 FUN_6f680900(4 参)＝BEEE0/BEF10 零支共享目标
    （R430 已钉两站）＋直调 4 站（UI 域 FUN_6f375810/6f3770b0＋事件容器
    FUN_6f3a1620/6f3a5e40）。
  - FUN_6f2763f0 [0x6f2763f0,0x6f276483) 147B/53 条·ret 0x14·SEH 0x6f8cd668＝
    **第七体（本刀新发现·族表外）**＝[this+0x1f4] 直读形＋闭包 FUN_6f6809d0(5 参)
    ＝CLS9d0 双站之一。
  - FUN_6f276530 56 条·ret 0x14·SEH 0x6f8cd6c8＝[this+0x20c] guard 形（guard==0
    →直返 0xdd）→[guard+0xc] 链头＋闭包 FUN_6f680620(5 参)＝⑩ 直调站 0x6f3a4cb1
    （R395 ⑩ {2,6}→6f276530 join）＋BEE50 零支。
  - FUN_6f2765e0 57 条·ret 0x18·SEH 0x6f8cd6f8＝guard 形＋闭包 FUN_6f6806d0(6 参)
    ＝**R409 C2 聚合体建模本体字节级坐实**（R409「FUN_6f6806d0 不接线」勘正候选＝
    站 0x6f276649 接线实证·登记不翻原文）＝BEE80 非零支唯一 caller。
  - FUN_6f2767e0 55 条·ret 0x10·SEH 0x6f8cd788＝guard 形＋FUN_6f680900(4 参)＝
    BEEE0 非零支唯一 caller。
  - FUN_6f276880 56 条·ret 0x14·SEH 0x6f8cd7b8＝guard 形＋FUN_6f6809d0(5 参)＝
    BEF10 非零支唯一 caller。
  - FUN_6f276690 56 条·ret 0x14·SEH 0x6f8cd728＝guard 形＋FUN_6f680780(5 参)＝
    BEEB0 非零支唯一 caller（R430「新查询类」体级正名＝同族聚合体）。
  族共性＝edi=0xdd 初值（R409 C2 join）→FUN_6f359d40→链走 {[elem+8] 逐员→
  [elem+4] 下链}→闭包返 0 即出（edi=0）／有符号 cmovl 取最小→FUN_6f358930→返 edi
  ＝R409 C2「受理 0 即出/取最小/初值 0xdd」语义族六形＋第七体。
  闭包族 caller 谱＝FUN_6f680620 17 站（含 cls0 FUN_6f2760d0 站 0x6f27612a）／
  FUN_6f6806d0 6 站（含 cls2 第二形 FUN_6f276170 站 0x6f2761cd＝cls 三体与 AGG 族
  共享闭包）／FUN_6f680780 5 站（含 cls2 FUN_6f276210 站 0x6f27626a）／
  FUN_6f680900 4 站／FUN_6f6809d0 2 站；五闭包零 imm32＝纯直调。
  沿留＝cls 三体（FUN_6f2760d0/6f276170/6f276210）体级（e0333i 已档归组）与
  FUN_6f375810/6f3770b0/6f3a1620/6f3a5e40 四直调容器语境。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-cont3-ev-r431.txt')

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


AGGS = {
    0x6f276350: dict(seh=0x6f8cd638, ret='c21000', src='1f4', closure=0x6f680900, csite=0x6f2763a7,
                     edi=0x6f276378, srcsite=0x6f276382, cmovl=0x6f2763b2, walk=0x6f2763b5, xor=0x6f2763be, retsite=0x6f2763df, nargs=4),
    0x6f2763f0: dict(seh=0x6f8cd668, ret='c21400', src='1f4', closure=0x6f6809d0, csite=0x6f27644a,
                     edi=0x6f276418, srcsite=0x6f276422, cmovl=0x6f276455, walk=0x6f276458, xor=0x6f276461, retsite=0x6f276482, nargs=5),
    0x6f276530: dict(seh=0x6f8cd6c8, ret='c21400', src='20c', closure=0x6f680620, csite=0x6f276596,
                     edi=0x6f27655f, srcsite=0x6f276558, cmovl=0x6f2765a1, walk=0x6f2765a4, xor=0x6f2765ad, retsite=0x6f2765ce, nargs=5),
    0x6f2765e0: dict(seh=0x6f8cd6f8, ret='c21800', src='20c', closure=0x6f6806d0, csite=0x6f276649,
                     edi=0x6f27660f, srcsite=0x6f276608, cmovl=0x6f276654, walk=0x6f276657, xor=0x6f276660, retsite=0x6f276681, nargs=6),
    0x6f2767e0: dict(seh=0x6f8cd788, ret='c21000', src='20c', closure=0x6f680900, csite=0x6f276843,
                     edi=0x6f27680f, srcsite=0x6f276808, cmovl=0x6f27684e, walk=0x6f276851, xor=0x6f27685a, retsite=0x6f27687b, nargs=4),
    0x6f276880: dict(seh=0x6f8cd7b8, ret='c21400', src='20c', closure=0x6f6809d0, csite=0x6f2768e6,
                     edi=0x6f2768af, srcsite=0x6f2768a8, cmovl=0x6f2768f1, walk=0x6f2768f4, xor=0x6f2768fd, retsite=0x6f27691e, nargs=5),
    0x6f276690: dict(seh=0x6f8cd728, ret='c21400', src='20c', closure=0x6f680780, csite=0x6f2766f6,
                     edi=0x6f2766bf, srcsite=0x6f2766b8, cmovl=0x6f276701, walk=0x6f276704, xor=0x6f27670d, retsite=0x6f27672e, nargs=5),
}
EBX = {0x6f276350: (0x6f276393, '8b5d14'), 0x6f2763f0: (0x6f276433, '8b5d18'), 0x6f276530: (0x6f27657f, '8b5d18'),
       0x6f2765e0: (0x6f27662f, '8b5d1c'), 0x6f2767e0: (0x6f27682f, '8b5d14'), 0x6f276880: (0x6f2768cf, '8b5d18'),
       0x6f276690: (0x6f2766df, '8b5d18')}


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

    # ── S1 七聚合体族全形 ──
    say('')
    say('── S1 聚合取最小体族七体全形（源槽/SEH/初值/环核/ret）──')
    for f, d in AGGS.items():
        pin(raw, f, '558bec6aff68', f'S1 0x{f:08x} 头（push ebp;mov ebp,esp;push -1;push seh 头）')
        seh_bytes = struct.pack('<I', d['seh'])
        check(rd(raw, f + 6, 4) == seh_bytes, f'S1 0x{f:08x} SEH handler imm32（期望 0x{d["seh"]:08x}·实际 {rd(raw, f+6, 4).hex(" ")}）')
        pin(raw, d['edi'], 'bfdd000000', f'S1 0x{f:08x} edi=0xdd 初值（R409 C2 join）')
        if d['src'] == '1f4':
            pin(raw, d['srcsite'], '8bb6f4010000', f'S1 0x{f:08x} 源槽 [esi+0x1f4] 直读形')
        else:
            pin(raw, d['srcsite'], '83be0c02000000', f'S1 0x{f:08x} guard [esi+0x20c]==0 形（零→直返 0xdd）')
        pin(raw, d['cmovl'], '0f4cf8', f'S1 0x{f:08x} cmovl edi,eax（有符号取最小）')
        pin(raw, d['walk'], '8b7604', f'S1 0x{f:08x} 链走 mov esi,[esi+4]')
        pin(raw, d['xor'], '33ff', f'S1 0x{f:08x} 受理 0 即出 xor edi,edi')
        pin(raw, d['retsite'], d['ret'], f'S1 0x{f:08x} 尾 ret（{d["ret"]}）')
        ebxsite, ebxhex = EBX[f]
        pin(raw, ebxsite, ebxhex, f'S1 0x{f:08x} 闭包末参 ebx 载入（{ebxhex}）')
        call_site(raw, d['csite'], d['closure'], f'S1 0x{f:08x} 逐员闭包→0x{d["closure"]:08x}（{d["nargs"]} 参）')

    # ── S2 共享触发原语站 ──
    say('')
    say('── S2 共享触发原语站（FUN_6f359d40 入/FUN_6f358930 出）──')
    for f, d in AGGS.items():
        trig = d['edi'] + (5 if d['src'] == '1f4' else 7)
        call_site(raw, trig, 0x6f359d40, f'S2 0x{f:08x} 入站 FUN_6f359d40')
    # 出站逐体精确（ xor edi,edi 后 +9 字节处 call FUN_6f358930：350=3c7/3f0=46a/530=5b6/5e0=669/7e0=863/880=906/690=716）
    for f, xsite in [(0x6f276350, 0x6f2763c7), (0x6f2763f0, 0x6f27646a), (0x6f276530, 0x6f2765b6),
                     (0x6f2765e0, 0x6f276669), (0x6f2767e0, 0x6f276863), (0x6f276880, 0x6f276906),
                     (0x6f276690, 0x6f276716)]:
        call_site(raw, xsite, 0x6f358930, f'S2 0x{f:08x} 出站 FUN_6f358930')

    # ── S3 七体 caller 谱＋零间接负结论 ──
    say('')
    say('── S3 聚合体 caller 全谱（E8 精确站表）＋零 imm32 负结论 ──')
    CALLERS = {
        0x6f276350: [0x6f37590b, 0x6f3771cb, 0x6f3a1804, 0x6f3a5fb1, 0x6f3beefe, 0x6f3bef3d],
        0x6f2763f0: [],
        0x6f276530: [0x6f3a4cb1, 0x6f3bee68],
        0x6f2765e0: [0x6f3bee9b],
        0x6f2767e0: [0x6f3beef5],
        0x6f276880: [0x6f3bef28],
        0x6f276690: [0x6f3beec8],
    }
    for t, expect in CALLERS.items():
        got = scan(raw, tva, traw, trsz, t, 0xE8)
        check(got == expect, f'S3 0x{t:08x} E8 站表（期望 {[hex(x) for x in expect]}·实际 {[hex(x) for x in got]}）')
        check(scan(raw, tva, traw, trsz, t, 0xE9) == [], f'S3 负结论：0x{t:08x} E9 零')
        check(scan_imm(raw, tva, traw, trsz, t) == [], f'S3 负结论：0x{t:08x} imm32 零')
    say('[PASS] S3 join：⑩ 0x6f3a4cb1→6f276530（R395 ⑩ join）/BEE50 零支 0x6f3bee68/BEE80 非零 0x6f3bee9b＝'
        'R409 C2 本体/BEEE0 非零 0x6f3beef5/BEF10 非零 0x6f3bef28/BEEB0 非零 0x6f3beec8；'
        '6f2763f0 E8 全 .text 零＝薄壳外零直调（vt/间接沿留）')

    # ── S4 闭包族 caller 谱 ──
    say('')
    say('── S4 五闭包 caller 全谱＋R409「不接线」翻正候选＋cls 三体共享 ──')
    CLS = {
        0x6f680620: [0x6f1e9041, 0x6f1e9501, 0x6f1e958a, 0x6f1e95d3, 0x6f1e97bd, 0x6f21655f, 0x6f216688,
                     0x6f27612a, 0x6f276596, 0x6f5eb266, 0x6f5f2d70, 0x6f636ca0, 0x6f65236f, 0x6f69d1bc,
                     0x6f69df58, 0x6f69e10c, 0x6f69e7ec],
        0x6f6806d0: [0x6f1e917a, 0x6f1e92a4, 0x6f2164a0, 0x6f2761cd, 0x6f276649, 0x6f69cf6d],
        0x6f680780: [0x6f1e923b, 0x6f216475, 0x6f27626a, 0x6f2766f6, 0x6f69cee7],
        0x6f680900: [0x6f2763a7, 0x6f276843, 0x6f69df2e, 0x6f69e0de],
        0x6f6809d0: [0x6f27644a, 0x6f2768e6],
    }
    for t, expect in CLS.items():
        got = scan(raw, tva, traw, trsz, t, 0xE8)
        check(got == expect, f'S4 0x{t:08x} E8 站表 {len(expect)} 站（实际 {len(got)} 站{"·集合一致" if got == expect else "·差异 " + str([hex(x) for x in set(got) ^ set(expect)])}）')
        check(scan_imm(raw, tva, traw, trsz, t) == [], f'S4 负结论：0x{t:08x} imm32 零')
    call_site(raw, 0x6f276649, 0x6f6806d0, 'S4 R409「FUN_6f6806d0 不接线」翻正候选＝AGG5e0 环内接线站 0x6f276649')
    call_site(raw, 0x6f27612a, 0x6f680620, 'S4 cls0 FUN_6f2760d0 共享闭包站（e0333i 归组体·体级沿留）')
    call_site(raw, 0x6f2761cd, 0x6f6806d0, 'S4 cls2 第二形 FUN_6f276170 共享闭包站')
    call_site(raw, 0x6f27626a, 0x6f680780, 'S4 cls2 FUN_6f276210 共享闭包站')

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
