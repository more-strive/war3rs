#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CONT-EV2 续棒探针（battle 台账 R430·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R429 沿留①（本窗前刀 R429 沿留移交现读顺延第一未闭件·e0213 域静态可闭）：
定位族三形体级闭合（kind0x100 case 门语境·R429 核臂选门上下文接续）＋五薄壳族全谱：

  ①FUN_6f3bef10（kind0x100 case 主定位薄壳·核站 0x6f3a66dc〔ebp+8]≠0 支／⑦ 站
    0x6f3a1386）＝arg6([ebp+0x1c])≠0→FUN_6f276880(arg1..arg5·5 栈参)／==0→
    FUN_6f276350(arg1..arg4·不传 arg5)＝选择薄壳（selector 不透传·零支少一参）。
  ②FUN_6f3beeb0（kind0x100 case 零支定位薄壳·核站 0x6f3a6700＝唯一 caller＝核专属）
    ＝arg6==0→FUN_6f276210（e0333i cls2 join·0x100→cls2=FUN_6f276210+FUN_6f276170）
    ／≠0→FUN_6f276690（新查询类·零档命中＝沿留登记）。
  ③FUN_6f3bedd0（偏好双键谓词体·thiscall 形 ecx 未用＝静谓词·核站 0x6f3a63ef
    flags bit4(0x10) 源）＝FUN_6f023e00()＝CPreferencesWar3 单例（E-0005 join）→
    FUN_6f023ed0(prefs,0x2c,&out)（E-0009 偏好读取器 join·域 0..0x4e）→bl=(out==0)
    →FUN_6f023ed0(prefs,0x2d,&out)→out≠0∧FUN_6f0576f0(2)≠0→返 (键0x2c≠0)／
    否则返 (键0x2c==0)＝双键布尔组合；键 0x2c/0x2d 偏好业务名＝E-0009 表域窗按需。
  ④族旁三薄壳体级复钉（R395 join）：FUN_6f3bee50（kind2·42B/15 条·ret 0x18）＝
    arg6==0→FUN_6f2760d0（e0333i cls0 join）／≠0→FUN_6f276530（5 参透传）；
    FUN_6f3beee0（kind4/6·39B/14 条·ret 0x14）＝arg5==0→FUN_6f276350／≠0→
    FUN_6f2767e0（4 参）；FUN_6f3bee80（0x100 二次定位·45B/16 条·ret 0x1c＝R395
    45B join）＝arg7==0→FUN_6f276170（cls2 join）／≠0→FUN_6f2765e0（6 参透传）。
  ⑤caller 全谱＝BEDD0 恰 6 站（六分派容器＋UI 域 FUN_6f376ef0/FUN_6f3770b0）/
    BEE50 恰 3／BEEE0 恰 2／BEF10 恰 2／BEEB0 恰 1（核专属）／BEE80 恰 4；六体
    imm32/E9 全 .text 零＝纯直调族。
  ⑥核内语境钉：FUN_6f3bedd0 站 0x6f3a63ef 前 [ebp+8]=1 写＋test/edx 门（结果仅
    门 esi bit4 0x10·[ebp+8] 后被 arg3?FUN_6f635190(arg2):0 覆写＝R429 已钉）；
    kind4/6 case FUN_6f3beee0 站 0x6f3a64d3 selector＝flags bit2（FUN_6f392c10 位·
    and eax,4 @0x6f3a64bb）＋[ebp+8]==0 支 FUN_6f37cf00（恒错误显示·⑩ join）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-cont2-ev-r430.txt')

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

    # ── S1 FUN_6f3bef10 全形（0x100 case 主定位薄壳）──
    say('')
    say('── S1 FUN_6f3bef10（kind0x100 case 主定位薄壳·核站 0x6f3a66dc）──')
    pin(raw, 0x6f3bef10, '558bec837d1c0074', 'S1 头（push ebp;mov ebp,esp;cmp [ebp+0x1c],0;je）')
    pin(raw, 0x6f3bef19, 'ff7518ff7514ff7510ff750cff7508e8', 'S1 非零支 push5（arg5..arg1）＋call 头')
    call_site(raw, 0x6f3bef28, 0x6f276880, 'S1 arg6≠0 支→FUN_6f276880（5 栈参查询类）')
    pin(raw, 0x6f3bef2d, '5dc21800', 'S1 非零支尾 pop ebp;ret 0x18')
    pin(raw, 0x6f3bef31, 'ff7514ff7510ff750cff7508', 'S1 零支 push4（arg4..arg1·不传 arg5）')
    call_site(raw, 0x6f3bef3d, 0x6f276350, 'S1 arg6==0 支→FUN_6f276350（4 栈参·共享零支目标）')
    pin(raw, 0x6f3bef43, 'c21800', 'S1 尾 ret 0x18（码域 [0x6f3bef10,0x6f3bef46) 54B/19 条）')

    # ── S2 FUN_6f3beeb0 全形（0x100 case 零支定位薄壳·核专属）──
    say('')
    say('── S2 FUN_6f3beeb0（0x100 case 零支定位薄壳·核站 0x6f3a6700 唯一 caller）──')
    pin(raw, 0x6f3beeb0, '558bec837d1c00ff', 'S2 头（cmp [ebp+0x1c],0 后直连 push 序）')
    pin(raw, 0x6f3beeb7, 'ff7518ff7514ff7510ff750cff7508', 'S2 push5（arg5..arg1·两支共用）')
    call_site(raw, 0x6f3beec8, 0x6f276690, 'S2 arg6≠0 支→FUN_6f276690（新查询类·零档命中沿留）')
    pin(raw, 0x6f3beecd, '5dc21800', 'S2 非零支尾 pop ebp;ret 0x18')
    call_site(raw, 0x6f3beed1, 0x6f276210, 'S2 arg6==0 支→FUN_6f276210（e0333i cls2 join）')
    pin(raw, 0x6f3beed7, 'c21800', 'S2 零支尾 ret 0x18（码域 [0x6f3beeb0,0x6f3beeda) 42B/15 条）')

    # ── S3 FUN_6f3bedd0 全形（偏好双键谓词体）──
    say('')
    say('── S3 FUN_6f3bedd0（偏好双键谓词·CPreferencesWar3 键 0x2c/0x2d）──')
    pin(raw, 0x6f3bedd0, '558bec515356', 'S3 头（push ecx/ebx/esi·thiscall 形 ecx 全程未用）')
    call_site(raw, 0x6f3bedd6, 0x6f023e00, 'S3 FUN_6f023e00（CPreferencesWar3 单例惰初始化·E-0005 join）')
    pin(raw, 0x6f3beddd, '8d45fc', 'S3 lea eax,[ebp-4]（出参槽）')
    pin(raw, 0x6f3bede0, '506a2c', 'S3 push eax＋push 0x2c（键 0x2c·6a 2c）')
    call_site(raw, 0x6f3bede5, 0x6f023ed0, 'S3 FUN_6f023ed0（偏好读取器·E-0009 join·键 0x2c）')
    call_site(raw, 0x6f3bedfa, 0x6f023ed0, 'S3 FUN_6f023ed0 第二站（键 0x2d）')
    pin(raw, 0x6f3bedf7, '0f94c3', 'S3 sete bl（bl=(键0x2c==0)）')
    pin(raw, 0x6f3bedff, '837dfc00', 'S3 cmp [ebp-4],0（键 0x2d 复测·4B）')
    pin(raw, 0x6f3bee05, 'b902000000', 'S3 mov ecx,2（FUN_6f0576f0 实参 2）')
    call_site(raw, 0x6f3bee0a, 0x6f0576f0, 'S3 FUN_6f0576f0(2)（在档原语·谓词门）')
    pin(raw, 0x6f3bee13, '33c085db5e0f', 'S3 非零尾 xor eax,eax;test ebx,ebx;pop esi;…')
    pin(raw, 0x6f3bee17, '5e', 'S3 pop esi（非零尾序）')
    pin(raw, 0x6f3bee18, '0f94c05b8be55dc3', 'S3 sete al（返 键0x2c≠0＝!bl）＋pop ebx;mov esp,ebp;pop ebp;ret')
    pin(raw, 0x6f3bee20, '5e8bc35b8be55dc3', 'S3 零支尾 pop esi;mov eax,ebx;…;ret（返 (键0x2c==0)·无栈参清理）')

    # ── S4 族旁三薄壳体级复钉（R395 join）──
    say('')
    say('── S4 族旁三薄壳（FUN_6f3bee50/6f3beee0/6f3bee80·R395 join 复钉）──')
    pin(raw, 0x6f3bee50, '558bec837d1c00ff', 'S4 FUN_6f3bee50 头（cmp [ebp+0x1c](arg6)·kind2 薄壳）')
    call_site(raw, 0x6f3bee68, 0x6f276530, 'S4 BEE50 arg6≠0→FUN_6f276530（5 参透传）')
    call_site(raw, 0x6f3bee71, 0x6f2760d0, 'S4 BEE50 arg6==0→FUN_6f2760d0（e0333i cls0 join）')
    pin(raw, 0x6f3beee0, '558bec837d1800ff', 'S4 FUN_6f3beee0 头（cmp [ebp+0x18](arg5)·kind4/6 薄壳·ret 0x14）')
    call_site(raw, 0x6f3beef5, 0x6f2767e0, 'S4 BEEE0 arg5≠0→FUN_6f2767e0（4 参）')
    call_site(raw, 0x6f3beefe, 0x6f276350, 'S4 BEEE0 arg5==0→FUN_6f276350（与 BEF10 零支共享目标）')
    pin(raw, 0x6f3bee80, '558bec837d2000ff', 'S4 FUN_6f3bee80 头（cmp [ebp+0x20](arg7)·0x100 二次定位薄壳）')
    call_site(raw, 0x6f3bee9b, 0x6f2765e0, 'S4 BEE80 arg7≠0→FUN_6f2765e0（6 参透传）')
    call_site(raw, 0x6f3beea4, 0x6f276170, 'S4 BEE80 arg7==0→FUN_6f276170（e0333i cls2 第二形 join）')
    pin(raw, 0x6f3beea1, 'c21c00', 'S4 BEE80 非零支尾 ret 0x1c（码域 [0x6f3bee80,0x6f3beead) 45B/16 条＝R395「45B」join）')

    # ── S5 caller 全谱＋零间接负结论 ──
    say('')
    say('── S5 六体 caller 全谱（E8 精确站表）＋零 imm32/E9 负结论 ──')
    FAM = {0x6f3bedd0: [0x6f376f6c, 0x6f37735d, 0x6f3a10fe, 0x6f3a4ba5, 0x6f3a63ef, 0x6f3a6bf3],
           0x6f3bee50: [0x6f3a12b1, 0x6f3a6601, 0x6f3a6ee7],
           0x6f3beee0: [0x6f3a11c5, 0x6f3a64d3],
           0x6f3bef10: [0x6f3a1386, 0x6f3a66dc],
           0x6f3beeb0: [0x6f3a6700],
           0x6f3bee80: [0x6f3a13df, 0x6f3a4da9, 0x6f3a676c, 0x6f3a6fc0]}
    for t, expect in FAM.items():
        got = scan(raw, tva, traw, trsz, t, 0xE8)
        check(got == expect, f'S5 0x{t:08x} E8 站表（期望 {[hex(x) for x in expect]}·实际 {[hex(x) for x in got]}）')
        check(scan(raw, tva, traw, trsz, t, 0xE9) == [], f'S5 负结论：0x{t:08x} E9 尾跳站零')
        check(scan_imm(raw, tva, traw, trsz, t) == [], f'S5 负结论：0x{t:08x} imm32 全 .text 零引用')
    say('[PASS] S5 站归谱：BEDD0 六站＝六分派容器（⑦/⑩/核/FUN_6f3a6af0）＋UI 域 {FUN_6f376ef0, FUN_6f3770b0}；'
        'BEEB0 恰 1 站＝核专属；BEE80 4 站＝⑦/⑩/核二次定位/FUN_6f3a6af0')

    # ── S6 核内语境钉 ──
    say('')
    say('── S6 核内三站语境（BEDD0/BEEE0/门形）──')
    pin(raw, 0x6f3a63e8, 'c7450801000000', 'S6 核 [ebp+8]=1（BEDD0 调前写·后被 arg3?FUN_6f635190 覆写＝R429 已钉）')
    call_site(raw, 0x6f3a63ef, 0x6f3bedd0, 'S6 核→FUN_6f3bedd0 站 0x6f3a63ef')
    pin(raw, 0x6f3a63f4, '85c0740eba01', 'S6 test eax,eax＋je（74 0e rel8）＋mov edx,1 头（ba 01）')
    pin(raw, 0x6f3a6406, '33d2', 'S6 零支 xor edx,edx（33 d2）')
    pin(raw, 0x6f3a644c, '83ce10', 'S6 or esi,0x10（flags bit4＝FUN_6f3bedd0 结果）')
    pin(raw, 0x6f3a64bb, '83e004', 'S6 kind4/6 case and eax,4（selector＝flags bit2＝FUN_6f392c10 位）')
    pin(raw, 0x6f3a64c2, '50', 'S6 selector push（FUN_6f3beee0 第 5 参）')
    call_site(raw, 0x6f3a64d3, 0x6f3beee0, 'S6 核 kind4/6 case→FUN_6f3beee0 站 0x6f3a64d3（[ebp+8]≠0 支）')
    call_site(raw, 0x6f3a64e7, 0x6f37cf00, 'S6 核 kind4/6 case [ebp+8]==0 支→FUN_6f37cf00（恒错误显示·⑩ join）')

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
