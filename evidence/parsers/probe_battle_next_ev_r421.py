#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-NEXT-EV R421 探针（battle 台账 R421·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R409 沿留移交 ④⑤（三度照录接转 R415⑦/R416⑥/R417④·R418 只兑现产品接线
部分·R419 移交清单未复述＝未被消费未闭·明标「＝取证窗按需」）：

  ④码→音效标签逐码键控＝FUN_6f34fc10 命令错误提示体 switch 字节级补钉：
    extent [0x6f34fc10,0x6f34fd2b) 283B（R394「283B 码」对合）·门 [CGameUI+0x1ac]
    ==0 直退 @0x6f34fc1b→文本 FUN_6f353620(码) @0x6f34fc2e（空/空串直退两门）→
    键=码−3·cmp 0xce·ja 域外→byte 索引表 @0x6f34fd54（207B·码 0x03..0xd1）→
    dword 跳表 @0x6f34fd2c（10 项·紧随体尾 0x6f34fd2b 之后）。八臂码值逐码全闭：
    0x03→NoFoodSound（0x6f98d678·ebx=1·edi=1·显示参←第3参+clamp）/0x08→
    NoGoldSound（0x6f98d684）/0x09→NoLumberSound（0x6f98d690）/0x11→
    InventoryFullSound（0x6f98d6ac）/0xd1→NoManaSound（0x6f98d6a0）＝五臂
    bc60（FUN_6f33bc60(键,[ebp+0xc])·edi=1 尾 0x6f34fd1d）/0x43→OffBlightUndead
    （0x6f98d6d0）/0x4d→CantRootNightElf（0x6f98d6e0）＝两臂 bc20
    （FUN_6f33bc20(键)·edi=0 尾 0x6f34fd0c＝e0279:91 动态站 join）/0x44·0x47→
    CantPlaceSound（0x6f98d6c0·bc60）/0x5a·0x5b→仅显示参（ebx=1·esi=0 无音效·
    显示参←第2参+clamp）/其余 196 码＋域外→default（无音效→FUN_6f33b4f0
    InterfaceError·显示参=0）。显示参 clamp 门 @0x6f34fcaf（∈[1,6] 保留·否则
    [0x6fbe4238]→word[+0x28]→FUN_6f1c3330→[+0x260] 玩家域覆写）。R394 流级
    账与 R395「0x57→无音效支」负结论字节级复证。
  ⑤光标 RGB 表 id9..17 字节补钉＝0x6f98dc24（3B×18·R395/R396 表基 join）：
    静态全 18 项字节钉（id0..7 四色周期×2·id8=ff0a20 在档 join；**id9..id17＝
    九项全 ffffff**＝本刀新钉·R409 C5「ERROR_TINTS_OPEN」就此闭合）；消费体
    FUN_6f36d1a0（extent [0x6f36d1a0,0x6f36d22e)·47 条）＝仅 id==8 走玩家色支
    （cmp edx,8 @0x6f36d1d2→FUN_6f3266b0 玩家色链·R396「id8→玩家色」语境
    join·本窗不重证），其余 id 全走静态表字节读（movzx byte[edx*3+0x6f98dc24]
    @0x6f36d1ed 三站装配 0xFFFFFFrrggbb）→FUN_6f18ebc0 封装（edx=5）＝
    **id9..17 静态项＝运行期真读源**（非死数据）。R409 沿留⑤语「十项」＝笔误
    （18−9 钉＝9 项未钉）勘正候选登记。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-next-ev-r421.txt')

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
        say(f'[PASS] {msg}')
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


def load_pe(path):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
    img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        o = pe_off + 24 + opt_sz + i * 40
        vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
        secs.append((img_base + rva, vsz, raw, rsz))
    return data, secs


DATA, SECS = load_pe(GAME_DLL)


def rd(va, n):
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            off = va - sva
            if off >= rsz:
                return b'\x00' * n
            return DATA[raw + off:raw + off + n]
    return None


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "OOB"}')


def call_target(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]


def call_pin(va, expect_target, label):
    b = rd(va, 5)
    check(b[0] == 0xE8 and call_target(va) == expect_target,
          f'{label} @0x{va:08x} -> 0x{call_target(va):08x}')


def census_imm32(va):
    pat = struct.pack('<I', va)
    hits = []
    i = 0
    while True:
        i = DATA.find(pat, i)
        if i < 0:
            break
        for sva, vsz, raw, rsz in SECS:
            if raw <= i < raw + rsz:
                hits.append(sva + (i - raw))
        i += 1
    return hits


def disasm_until_ret(start, limit=0x400):
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    off = None
    for sva, vsz, raw, rsz in SECS:
        if sva <= start < sva + rsz:
            off = raw + (start - sva)
            break
    assert off is not None, f'VA {start:#x} 不在节 raw 内'
    code = DATA[off:off + limit]
    insns = []
    last = start
    for ins in md.disasm(code, start):
        insns.append(ins)
        last = ins.address + ins.size
        if ins.mnemonic == 'ret':
            nxt = rd(last, 2)
            if nxt and nxt[0] == 0xCC:
                break
    return insns, last


def main():
    # ── S0 基准哈希门 ──
    say('== S0 基准哈希 ==')
    h = hashlib.sha256(open(GAME_DLL, 'rb').read()).hexdigest()
    check(h == EXPECTED_SHA, f'S0 Game.dll sha256 = {h[:8]}…{h[-4:]}')

    # ── S1 光标 RGB 表 0x6f98dc24（3B×18）＋消费体 FUN_6f36d1a0 ──
    say('== S1 光标 RGB 着色表 0x6f98dc24（R409 沿留⑤闭合） ==')
    pin(0x6f98dc24, 54,
        'ffffff'
        'ffff00'
        'ff0000'
        '00ff00'
        'ffffff'
        'ffff00'
        'ff0000'
        '00ff00'
        'ff0a20'
        + 'ffffff' * 9,
        'S1 全表 54B（id0..7 四色周期×2 + id8=ff0a20 破周期 + id9..17 九项全 ffffff 新钉）')
    tint = rd(0x6f98dc24, 54)
    for i in range(18):
        e = tint[i * 3:(i + 1) * 3].hex()
        if i < 9:
            check(e in ('ffffff', 'ffff00', 'ff0000', '00ff00', 'ff0a20'),
                  f'S1 id{i} = {e}（在档 join 项）')
        else:
            check(e == 'ffffff', f'S1 id{i} = {e}（本刀新钉·ERROR_TINTS_OPEN 闭合）')
    # 消费体 FUN_6f36d1a0：仅 id8 走玩家色支，其余 id 走静态表字节读
    ins1, last1 = disasm_until_ret(0x6f36d1a0)
    check(last1 == 0x6f36d22e and (last1 - 0x6f36d1a0) == 142 and len(ins1) == 47,
          f'S1 FUN_6f36d1a0 extent=[0x6f36d1a0,0x{last1:08x}) bytes={last1-0x6f36d1a0} insns={len(ins1)}（142B/47）')
    pin(0x6f36d1a0, 9, '558bec5133d2578bf9', 'S1 head（push ebp/mov ebp,esp/push ecx/xor edx,edx/push edi/mov edi,ecx）')
    pin(0x6f36d1cc, 6, '8b97ac010000', 'S1 cursor id 读 mov edx,[edi+0x1ac]')
    pin(0x6f36d1d2, 3, '83fa08', 'S1 id8 门 cmp edx,8 @0x6f36d1d2（仅 id==8 走玩家色支）')
    pin(0x6f36d1d5, 2, '7516', 'S1 jne 0x6f36d1ed（其余 id → 静态表支）')
    pin(0x6f36d1d7, 6, '8b0d3842be6f', 'S1 玩家色支 mov ecx,[0x6fbe4238]')
    call_pin(0x6f36d1e1, 0x6f3266b0, 'S1 玩家色链 FUN_6f3266b0（R396「id8→玩家色」语境 join·本窗不重证）')
    pin(0x6f36d1ed, 8, '0fb68c5224dc986f', 'S1 静态读 movzx ecx,byte[edx*3+0x6f98dc24]')
    pin(0x6f36d1f5, 8, '0fb6845225dc986f', 'S1 静态读 movzx eax,byte[edx*3+0x6f98dc25]')
    pin(0x6f36d1fd, 6, '81c900ffffff', 'S1 装配 or ecx,0xffffff00（0xFFFFFFrrggbb 形）')
    pin(0x6f36d208, 8, '0fb6845226dc986f', 'S1 静态读 movzx eax,byte[edx*3+0x6f98dc26]')
    call_pin(0x6f36d223, 0x6f18ebc0, 'S1 封装 FUN_6f18ebc0（edx=5）')
    hits_tint = census_imm32(0x6f98dc24)
    check(hits_tint == [0x6f36d1f1],
          f'S1 表基 imm32 0x6f98dc24 站全谱 = {[hex(x) for x in hits_tint]}（唯一站＝首 movzx 操作数 @0x6f36d1f1；另两条 movzx 引 +1/+2 字节址 0x6f98dc25/26 不落基址普查）')

    # ── S2 FUN_6f34fc10 体级结构（extent/门/查表结构）──
    say('== S2 FUN_6f34fc10 命令错误提示体结构（R409 沿留④） ==')
    pin(0x6f34fc10, 11, '558bec83ec088bc18945f8', 'S2 head（push ebp/mov ebp,esp/sub esp,8/mov eax,ecx/mov [ebp-8],eax）')
    pin(0x6f34fc1b, 7, '83b8ac01000000', 'S2 门 cmp dword [CGameUI+0x1ac],0 @0x6f34fc1b')
    pin(0x6f34fc22, 6, '0f84fd000000', 'S2 je 0x6f34fd25（门清直退）')
    call_pin(0x6f34fc2e, 0x6f353620, 'S2 文本 FUN_6f353620(码)')
    pin(0x6f34fc44, 2, '3818', 'S2 空串门 cmp byte [eax],bl')
    pin(0x6f34fc4f, 3, '83c0fd', 'S2 键=码−3 add eax,-3')
    pin(0x6f34fc52, 5, '3dce000000', 'S2 cmp eax,0xce（入域 0x03..0xd1·207 项）')
    pin(0x6f34fc57, 6, '0f8783000000', 'S2 ja 0x6f34fce0（域外→default）')
    pin(0x6f34fc5d, 7, '0fb68054fd346f', 'S2 byte 索引表读 movzx eax,byte[eax+0x6f34fd54]')
    pin(0x6f34fc64, 7, 'ff24852cfd346f', 'S2 dword 跳表跳 jmp dword [eax*4+0x6f34fd2c]')
    # 体尾与 extent
    pin(0x6f34fd03, 3, 'c20c00', 'S2 尾 A ret 0xc @0x6f34fd03（default/无音效路）')
    pin(0x6f34fd17, 3, 'c20c00', 'S2 尾 B ret 0xc @0x6f34fd17（bc20 路）')
    pin(0x6f34fd28, 3, 'c20c00', 'S2 尾 C ret 0xc @0x6f34fd28（bc60 路）')
    pin(0x6f34fd2b, 1, '90', 'S2 体尾后 nop 垫 @0x6f34fd2b（体界对合 283B）')

    # ── S3 八臂码值：跳表＋串对象＋调用尾 ──
    say('== S3 两级跳表＋八音效串对象＋调用尾 ==')
    pin(0x6f34fd2c, 40,
        '6bfc346f' '7ffc346f' '86fc346f' '94fc346f' 'd4fc346f'
        'a2fc346f' 'dbfc346f' '9bfc346f' '8dfc346f' 'e0fc346f',
        'S3 dword 跳表 10 项全钉（idx0..9）')
    bt_expect = (
        '00' + '09' * 4 + '01' + '02' + '09' * 7 + '03' + '09' * 49   # 偏移 0..63（码 0x03..0x42）
        + '04' + '05' + '09' * 2 + '05' + '09' * 5 + '06' + '09' * 5   # 偏移 64..79（码 0x43..0x52）
        + '09' * 7 + '07' + '07' + '09' * 117 + '08'                   # 偏移 80..206（码 0x53..0xd1）
    )
    pin(0x6f34fd54, 207, bt_expect, 'S3 byte 索引表 207B 全钉（键=码−3·值 0..9）')
    arm_pins = [
        (0x6f34fc73, 'be78d6986f', 0x6f98d678, 'NoFoodSound'),
        (0x6f34fc7f, 'be84d6986f', 0x6f98d684, 'NoGoldSound'),
        (0x6f34fc86, 'be90d6986f', 0x6f98d690, 'NoLumberSound'),
        (0x6f34fc8d, 'bea0d6986f', 0x6f98d6a0, 'NoManaSound'),
        (0x6f34fc94, 'beacd6986f', 0x6f98d6ac, 'InventoryFullSound'),
        (0x6f34fca2, 'bec0d6986f', 0x6f98d6c0, 'CantPlaceSound'),
        (0x6f34fcd4, 'bed0d6986f', 0x6f98d6d0, 'OffBlightUndead'),
        (0x6f34fcdb, 'bee0d6986f', 0x6f98d6e0, 'CantRootNightElf'),
    ]
    for va, eb, sva, name in arm_pins:
        pin(va, 5, eb, f'S3 {name} 臂 mov esi,0x{sva:08x}')
    # 串对象字节钉（含零终结长度）
    str_lens = {'NoFoodSound': 11, 'NoGoldSound': 11, 'NoLumberSound': 13, 'NoManaSound': 11,
                'InventoryFullSound': 18, 'CantPlaceSound': 14, 'OffBlightUndead': 15, 'CantRootNightElf': 16}
    for va, _eb, sva, name in arm_pins:
        n = str_lens[name]
        got = rd(sva, n + 1)
        ok = got is not None and got[:n] == name.encode('ascii') and got[n] == 0
        check(ok, f'S3 串 {name!r} @0x{sva:08x} len={n} +NUL = {got.hex() if got else "OOB"}')
    # 调用尾
    call_pin(0x6f34fd0c, 0x6f33bc20, 'S3 bc20 路 FUN_6f33bc20(键)（e0279:91 动态站 join）')
    call_pin(0x6f34fd1d, 0x6f33bc60, 'S3 bc60 路 FUN_6f33bc60(键,[ebp+0xc])')
    call_pin(0x6f34fcf8, 0x6f33b4f0, 'S3 无音效支 InterfaceError FUN_6f33b4f0')
    call_pin(0x6f34fcef, 0x6f350700, 'S3 显示 FUN_6f350700(CGameUI,文本,显示参)')
    call_pin(0x6f34fcc4, 0x6f1c3330, 'S3 clamp 玩家域解析 FUN_6f1c3330')
    pin(0x6f34fd08, 2, '85ff', 'S3 edi 分派 test edi,edi')
    pin(0x6f34fd0a, 2, '750e', 'S3 jne 0x6f34fd1a（edi=1→bc60 路）')
    pin(0x6f34fd1a, 3, '8b550c', 'S3 bc60 参 mov edx,[ebp+0xc]（arg2 槽原样·非 clamp 显示参）')
    pin(0x6f34fce7, 4, '0f45450c', 'S3 显示参 cmovne eax,[ebp+0xc]（ebx=1 才取槽值）')
    pin(0x6f34fcaf, 3, '83f801', 'S3 clamp cmp eax,1')
    pin(0x6f34fcb2, 2, '7205', 'S3 jb 0x6f34fcb9（<1→玩家域）')
    pin(0x6f34fcb4, 3, '83f806', 'S3 clamp cmp eax,6')
    pin(0x6f34fcb7, 2, '7627', 'S3 jbe 0x6f34fce0（∈[1,6] 保留）')
    pin(0x6f34fcb9, 6, '8b0d3842be6f', 'S3 玩家域 mov ecx,[0x6fbe4238]')
    pin(0x6f34fcc9, 6, '8b8060020000', 'S3 mov eax,[eax+0x260]')
    pin(0x6f34fc6b, 3, '8b4510', 'S3 NoFoodSound 臂取第 3 参 mov eax,[ebp+0x10]')
    pin(0x6f34fc78, 3, '89450c', 'S3 第 3 参替换 [ebp+0xc]')
    pin(0x6f34fc9b, 5, 'bb01000000', 'S3 仅显示参臂 ebx=1（0x5a/0x5b·esi=0 无音效）')
    pin(0x6f34fca0, 2, 'eb0a', 'S3 仅显示参臂 jmp 0x6f34fcac（显示参=第 2 参 clamp）')
    pin(0x6f34fca7, 5, 'bf01000000', 'S3 edi=1 汇合桩（bc60 形臂共用）')
    # imm32 全文件普查（臂站唯一性＝预期操作数站必在）
    arm_operand = {0x6f98d678: 0x6f34fc74, 0x6f98d684: 0x6f34fc80, 0x6f98d690: 0x6f34fc87,
                   0x6f98d6a0: 0x6f34fc8e, 0x6f98d6ac: 0x6f34fc95, 0x6f98d6c0: 0x6f34fca3,
                   0x6f98d6d0: 0x6f34fcd5, 0x6f98d6e0: 0x6f34fcdc}
    for _va, _eb, sva, name in arm_pins:
        hits = census_imm32(sva)
        in_text = [x for x in hits if 0x6f001000 <= x < 0x6f001000 + 0x94d000]
        check(arm_operand[sva] in in_text,
              f'S3 {name} 串基 imm32 .text 站 = {[hex(x) for x in in_text]}（预期 0x{arm_operand[sva]:08x} 在谱·全文件 {len(hits)} 站）')

    # ── S4 逐码键控闭合（byte 表×跳表解码）──
    say('== S4 逐码→音效标签键控全闭 ==')
    bt = rd(0x6f34fd54, 207)
    jt = [struct.unpack_from('<I', rd(0x6f34fd2c + i * 4, 4), 0)[0] for i in range(10)]
    arm_str = {0x6f34fc6b: 'NoFoodSound', 0x6f34fc7f: 'NoGoldSound', 0x6f34fc86: 'NoLumberSound',
               0x6f34fc94: 'InventoryFullSound', 0x6f34fcd4: 'OffBlightUndead',
               0x6f34fca2: 'CantPlaceSound', 0x6f34fcdb: 'CantRootNightElf',
               0x6f34fc9b: None, 0x6f34fc8d: 'NoManaSound', 0x6f34fce0: None}
    check(set(bt) <= set(range(10)) and max(bt) == 9,
          f'S4 byte 表值域 = {sorted(set(bt))}（≤ jt 10 项界）')
    expect_map = {
        0x03: ('NoFoodSound', 0x6f34fc6b), 0x08: ('NoGoldSound', 0x6f34fc7f),
        0x09: ('NoLumberSound', 0x6f34fc86), 0x11: ('InventoryFullSound', 0x6f34fc94),
        0x43: ('OffBlightUndead', 0x6f34fcd4), 0x44: ('CantPlaceSound', 0x6f34fca2),
        0x47: ('CantPlaceSound', 0x6f34fca2), 0x4d: ('CantRootNightElf', 0x6f34fcdb),
        0x5a: (None, 0x6f34fc9b), 0x5b: (None, 0x6f34fc9b),
        0xd1: ('NoManaSound', 0x6f34fc8d),
    }
    got_map = {}
    for code, idx in zip(range(0x03, 0x03 + 207), bt):
        tgt = jt[idx]
        got_map[code] = (arm_str.get(tgt, '??'), tgt)
    for code, (name, tgt) in expect_map.items():
        gname, gtgt = got_map[code]
        check(gname == name and gtgt == tgt,
              f'S4 码 0x{code:02x} → idx{bt[code-3]} → 0x{gtgt:08x} → {gname or "仅显示参/无音效"}'
              f'（期望 {name or "仅显示参"}·0x{tgt:08x}）')
    defaults = [c for c, (n, _t) in got_map.items() if c not in expect_map and _t == 0x6f34fce0]
    check(len(defaults) == 196,
          f'S4 default 臂（0x6f34fce0·InterfaceError 无音效）码数 = {len(defaults)}（域内 207−11 特码）')
    check(got_map[0x57] == (None, 0x6f34fce0) and got_map[0x04] == (None, 0x6f34fce0)
          and got_map[0x07] == (None, 0x6f34fce0),
          'S4 负结论复证：0x57/0x04/0x07 → default 无音效（R395「0x57 无音效支」字节级 join）')
    # 域外码（>0xd1 或 <0x03）ja 直落 default
    pin(0x6f34fc52, 5, '3dce000000', 'S4 域外复证 cmp eax,0xce（0xdd−3=0xda>0xce→ja）')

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
