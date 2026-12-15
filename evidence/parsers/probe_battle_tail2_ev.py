#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-TAIL2-EV R403 探针（battle 台账 R403·纯取证零码）
— 零桥真字节直读 Game.dll（零 REA job〔桥冷＝驱动未运行〕；--write 双跑同哈希）。

消费面＝CALLEEBATCH-EV R402 沿留移交（R403 起）①（②顺带不强制·本窗带两小件）：
  ① populate 体语义＝FUN_6f6a74c0（27 项注册体全转录·slot [0x6fbed144]）＋
     FUN_6f6a6f50（64 项·e0332 §② 全表在档＝命中即引·本窗机械重提 64 三元组
     (id,词,站) 全等对拍·零重取）＋ 0x6f713b20 深层体（249B 站级全形＝
     'ReplaceableTextures\\Shadows\\' 前缀/名字两跳 Storm 串拷贝→this+0x29c 容器
     查 FUN_6f732d80→miss 臂插 FUN_6f72c070＋FUN_6f72f200 记录装载体→尾贴印
     FUN_6f713920·cookie check FUN_6f771125·ret 0xc）＋ FUN_6f6bc900 构造体
     （R398 全形在档·head 复钉 join·R402 定谳⑤ create 链构造初始化位）＋
     FUN_6f17a710 句柄解析体（e0278 P 复钉在档 31 条·种子/LUT 双站字节复核 join；
     FUN_6f6a67a0 桶查 call 站 0x6f6a67ac 脚本算靶；「句柄解析」读法精化候选＝
     HASHKEY_4CC 哈希核〔键=dword id 的 4CC 哈希值〕·登记不翻原文）。
  ②（顺带）[0x6fb59478]＝0x7f7fffff FLT_MAX 常量槽（e0250:328 在档·dword 复钉）；
     'orp^' 域＝Ipse 十六支 kind 前缀族（e0278 G 表 orp/{ler,sop,hbp,ucp,glf,knl}
     在档·引用即闭·业务语义维持 e0211:183 沿留）。
join 注记＝0x6f713b20 业务名（阴影纹理装载）与 callers 恰 3 在档（e0264:41）；
  'ReplaceableTextures\\Shadows\\' 前缀在档（e0229:528/e0249:76/e0264:111·本窗体内
  imm32+串字节复核）；纹理缓存对 FUN_6f732d80/FUN_6f72c070 在档（e0229:528）；
  FUN_6f713920 唯一 caller=FUN_6f713b20 在档（e0264:41·本窗站级复钉）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-tail2-ev-20261216.txt')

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


def rd_raw(va, n):
    """File-visible bytes only (BSS zero-fill region returns b'')."""
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + vsz:
            off = va - sva
            if off >= rsz:
                return b''
            return DATA[raw + off:raw + off + n]
    return b''


def cstr(va, cap=64):
    s = rd_raw(va, cap)
    if not s:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def u32(va):
    b = rd_raw(va, 4)
    return struct.unpack_from('<I', b, 0)[0] if len(b) == 4 else None


def s32(x):
    return x - 0x100000000 if x >= 0x80000000 else x


def pin(va, n, expect_hex, label):
    got = rd_raw(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "BSS/None"}')


def pin_u32(va, expect, label):
    got = u32(va)
    check(got == expect, f'{label} @0x{va:08x} dword = {hex(got) if got is not None else "BSS/None"}')


def pin_call(va, expect_target, label):
    """E8 rel32 站靶解析断言（脚本计算·口算禁令）。"""
    b = rd_raw(va, 5)
    ok = len(b) == 5 and b[0] == 0xE8
    tgt = va + 5 + s32(struct.unpack_from('<I', b, 1)[0]) if ok else None
    check(ok and tgt == expect_target,
          f'{label} @0x{va:08x} rel32 -> {hex(tgt) if tgt is not None else "BSS/None"} (期望 {hex(expect_target)})')


def scan_calls(start, end):
    """[start,end) 内 E8 普查→(站, 靶) 列表（脚本算靶）。"""
    out = []
    b = rd_raw(start, end - start)
    for i in range(len(b) - 5):
        if b[i] == 0xE8:
            st = start + i
            out.append((st, st + 5 + s32(struct.unpack_from('<I', b, i + 1)[0])))
    return out


def scan_registrations(start, end):
    """注册体机械解析：{mov ecx,[m32](8B0D) / mov edx,imm32(BA) / push imm8|imm32(6A|68) /
    call rel32(E8)} 四 token 任意序成组；遇他字节即停。返 (记录列表, 停止 va)。"""
    regs = []
    va = start
    acc = {}
    while va < end:
        b = rd_raw(va, 2)
        if b[:2] == b'\x8b\x0d':
            acc['slot'] = u32(va + 2)
            va += 6
            continue
        if b[:1] == b'\xba':
            acc['strva'] = u32(va + 1)
            va += 5
            continue
        if b[:1] == b'\x6a':
            acc['id'] = struct.unpack_from('<b', rd_raw(va + 1, 1), 0)[0] & 0xFFFFFFFF
            va += 2
            continue
        if b[:1] == b'\x68':
            acc['id'] = u32(va + 1)
            va += 5
            continue
        if b[:1] == b'\xe8':
            if not {'slot', 'strva', 'id'} <= set(acc):
                break
            tgt = va + 5 + s32(struct.unpack_from('<I', rd_raw(va + 1, 4), 0)[0])
            regs.append({'call_st': va, 'slot': acc['slot'], 'strva': acc['strva'],
                         'id': acc['id'], 'target': tgt, 'word': cstr(acc['strva'])})
            acc = {}
            va += 5
            continue
        break
    return regs, va


# e0332 §②〔2026-12-13 in 档〕64 三元组 (id, 词, 登记站=call 站)——本窗机械重提对拍基线
E0332_TABLE = [
    (0x00, 'birth', 0x6f6a6f6f), (0x20, 'severe', 0x6f6a72c0),
    (0x01, 'death', 0x6f6a6f96), (0x21, 'critical', 0x6f6a70a4),
    (0x02, 'decay', 0x6f6a6fa8), (0x22, 'complete', 0x6f6a7092),
    (0x03, 'dissipate', 0x6f6a6fba), (0x23, 'gold', 0x6f6a71b2),
    (0x04, 'stand', 0x6f6a7014), (0x24, 'lumber', 0x6f6a721e),
    (0x05, 'walk', 0x6f6a7026), (0x25, 'work', 0x6f6a73aa),
    (0x06, 'attack', 0x6f6a6f5d), (0x26, 'talk', 0x6f6a732c),
    (0x07, 'morph', 0x6f6a6fcc), (0x27, 'first', 0x6f6a716a),
    (0x08, 'sleep', 0x6f6a6ff0), (0x28, 'second', 0x6f6a72ae),
    (0x09, 'spell', 0x6f6a7002), (0x29, 'third', 0x6f6a733e),
    (0x0a, 'portrait', 0x6f6a6fde), (0x2a, 'fourth', 0x6f6a71a0),
    (0x0b, 'alternate', 0x6f6a7038), (0x2b, 'fifth', 0x6f6a7146),
    (0x0c, 'alternateex', 0x6f6a704a), (0x2c, 'one', 0x6f6a7266),
    (0x0d, 'looping', 0x6f6a720c), (0x2d, 'two', 0x6f6a7374),
    (0x0e, 'slam', 0x6f6a72d2), (0x2e, 'three', 0x6f6a7350),
    (0x0f, 'throw', 0x6f6a7362), (0x2f, 'four', 0x6f6a718e),
    (0x10, 'spiked', 0x6f6a72f6), (0x30, 'five', 0x6f6a717c),
    (0x11, 'fast', 0x6f6a70fe), (0x31, 'small', 0x6f6a72e4),
    (0x12, 'spin', 0x6f6a7308), (0x32, 'medium', 0x6f6a7230),
    (0x13, 'ready', 0x6f6a728a), (0x33, 'large', 0x6f6a71d6),
    (0x14, 'channel', 0x6f6a7080), (0x34, 'upgrade', 0x6f6a73ce),
    (0x15, 'defend', 0x6f6a70b6), (0x35, 'drain', 0x6f6a70c8),
    (0x16, 'victory', 0x6f6a7398), (0x36, 'fill', 0x6f6a7110),
    (0x17, 'turn', 0x6f6a7386), (0x37, 'chain', 0x6f6a706e),
    (0x18, 'left', 0x6f6a71e8), (0x38, 'eattree', 0x6f6a70da),
    (0x19, 'right', 0x6f6a729c), (0x39, 'puke', 0x6f6a7278),
    (0x1a, 'fire', 0x6f6a7158), (0x3a, 'flail', 0x6f6a7122),
    (0x1b, 'flesh', 0x6f6a7134), (0x3b, 'off', 0x6f6a7254),
    (0x1c, 'hit', 0x6f6a71c4), (0x3c, 'swim', 0x6f6a731a),
    (0x1d, 'wounded', 0x6f6a73bc), (0x3d, 'entangle', 0x6f6a70ec),
    (0x1e, 'light', 0x6f6a71fa), (0x3e, 'berserk', 0x6f6a705c),
    (0x1f, 'moderate', 0x6f6a7242), (0x80000000, 'cinematic', 0x6f6a6f84),
]


def main():
    say('== BATTLE-TAIL2-EV R403 摘要（真字节直读·零桥）==')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    say('')
    say('## S1 populate 家族三体（R402 沿留①·FUN_6f6a74c0 全转录新面＋FUN_6f6a6f50 e0332 join）')
    pin(0x6f6a7730, 10, 'a140d1be6f85c07519b9', 'S1 FUN_6f6a7730 head（[0x6fbed140] 惰建访问器·三件套补钉）')
    pin(0x6f6a7760, 10, 'a144d1be6f85c07519b9', 'S1 FUN_6f6a7760 head（[0x6fbed144]·R401 在档复钉）')
    pin(0x6f6a7700, 10, 'a148d1be6f85c07519b9', 'S1 FUN_6f6a7700 head（[0x6fbed148]·R401 在档复钉）')
    for tva, slot in ((0x6f6a7739, 0x6fbed140), (0x6f6a7769, 0x6fbed144), (0x6f6a7709, 0x6fbed148)):
        pin(tva, 5, 'b950a5956f', f'S1 taker[{slot:#x}] 工厂 ecx=0x6f95a550')
    for cst, tgt, tag in ((None, 0x6f6a73e0, 'taker30 populate'), (0x6f6a7778, 0x6f6a74c0, 'taker60 populate'),
                          (0x6f6a7718, 0x6f6a6f50, 'taker00 populate')):
        if cst is None:
            hits = [st for st, t in scan_calls(0x6f6a7730, 0x6f6a7770) if t == 0x6f6a73e0]
            check(len(hits) == 1, f'S1 FUN_6f6a7730→FUN_6f6a73e0 populate call 恰 1 站 0x{hits[0]:08x}' if hits
                  else 'S1 FUN_6f6a7730 populate call 零命中')
            if hits:
                pin_call(hits[0], 0x6f6a73e0, 'S1 ' + tag)
        else:
            pin_call(cst, tgt, 'S1 ' + tag)

    say('')
    say('## S1a FUN_6f6a6f50＝[0x6fbed148] 注册体 64 项（e0332 §② 全表三元组全等对拍·零重取）')
    pin(0x6f6a6f50, 12, '8b0d48d1be6fbac0ca9a6f6a', 'S1a FUN_6f6a6f50 head（mov ecx,[0x6fbed148]; mov edx,0x6f9acac0("attack"); push 6）')
    regs50, stop50 = scan_registrations(0x6f6a6f50, 0x6f6a7710)
    check(len(regs50) == 64, f'S1a FUN_6f6a6f50 注册 {len(regs50)} 项（期望 64·e0332 S2.1）')
    check(all(r['slot'] == 0x6fbed148 for r in regs50), 'S1a 全 64 项 slot=[0x6fbed148]')
    check(all(r['target'] == 0x6f18e490 for r in regs50), 'S1a 全 64 项 call 0x6f18e490（枚举注册形·e0264:581 join）')
    ids50 = [r['id'] for r in regs50]
    check(len(set(ids50)) == len(ids50), 'S1a 64 个 id 两两不同（e0332 S2.2）')
    check(all(r['word'] for r in regs50), 'S1a 全 64 项串可读（edx imm32→cstr）')
    pin(0x6f6a73d3, 4, 'c3cccccc', 'S1a extent 尾 ret+int3（e0332「止于 0x6f6a73d3 ret」复钉）')
    mine = sorted((r['id'], r['word'], r['call_st']) for r in regs50)
    ref = sorted(E0332_TABLE)
    check(mine == ref, 'S1a 机械重提 64 三元组 (id,词,站) 与 e0332 §② 全表全等（命中即引·字节级对拍闭）')
    say('  S1a 定谳＝FUN_6f6a6f50＝[0x6fbed148] AnimAttach 动画标签词表注册体（64 项·四 token 任意序'
        '注册形·整数值 id 0x00..0x3e＋0x80000000(cinematic)·全部 call 0x6f18e490）；与 e0332 §② 全表'
        '三元组零差＝join 闭（业务名维持 e0332「单位动画标签词表」＋e0279「AnimAttach 取表器」族名）。')

    say('')
    say('## S1b FUN_6f6a74c0＝[0x6fbed144] 注册体 27 项（R402 沿留① 主新面·全转录）')
    pin(0x6f6a74c0, 12, '8b0d44d1be6fbad803a56f68', 'S1b FUN_6f6a74c0 head（mov ecx,[0x6fbed144]; mov edx,0x6fa503d8("chest"); push 0x63686573）')
    regs74, stop74 = scan_registrations(0x6f6a74c0, 0x6f6a7710)
    check(len(regs74) == 27, f'S1b FUN_6f6a74c0 注册 {len(regs74)} 项（期望 27）')
    check(all(r['slot'] == 0x6fbed144 for r in regs74), 'S1b 全 27 项 slot=[0x6fbed144]')
    check(all(r['target'] == 0x6f18e490 for r in regs74), 'S1b 全 27 项 call 0x6f18e490')
    ids74 = [r['id'] for r in regs74]
    check(len(set(ids74)) == len(ids74), 'S1b 27 个 id 两两不同')
    pin(0x6f6a76f7, 4, 'c3cccccc', 'S1b extent 尾 ret+int3（extent [0x6f6a74c0,0x6f6a76f8)）')
    rule74 = all(r['id'] == int.from_bytes(r['word'].replace('bone_', '').encode()[:4].ljust(4, b'\x00'), 'big')
                 for r in regs74 if r['word'])
    check(rule74, 'S1b id 规则＝词去 bone_ 前缀后前 4 字符 BE 打包（27 项全符）')
    tab74 = ', '.join(f"({r['id']:#010x},'{r['word']}')" for r in regs74)
    say(f'  S1b 全表（机械读出 27 项）＝[{tab74}]')
    say('  S1b 定谳＝FUN_6f6a74c0＝[0x6fbed144] AnimSub 挂接点/变体词表注册体（27 项：chest/feet/foot/'
        'hand/head/origin/overhead/sprite/weapon/alternate/left/right/mount/rear/smart/first..sixth/'
        'small/medium/large/gold/rallypoint/eattree·id=词前 4 字符 BE 打包·全部 call 0x6f18e490）；'
        '业务名读法＝e0279「AnimSub 取表器」族名＋词面（挂接点/序数/尺寸/变体词族）＝登记 derived 读法。')

    say('')
    say('## S1c FUN_6f6a73e0＝[0x6fbed140] 注册体 10 项（顺带·三件套族闭合）')
    pin(0x6f6a73e0, 12, '8b0d40d1be6fba9c03a56f68', 'S1c FUN_6f6a73e0 head（mov ecx,[0x6fbed140]; mov edx,0x6fa5039c("bone_chest"); push 0x63686573）')
    regs3e, stop3e = scan_registrations(0x6f6a73e0, 0x6f6a7710)
    check(len(regs3e) == 10, f'S1c FUN_6f6a73e0 注册 {len(regs3e)} 项（期望 10）')
    check(all(r['slot'] == 0x6fbed140 for r in regs3e), 'S1c 全 10 项 slot=[0x6fbed140]')
    check(all(r['target'] == 0x6f18e490 for r in regs3e), 'S1c 全 10 项 call 0x6f18e490')
    ids3e = [r['id'] for r in regs3e]
    check(len(set(ids3e)) == len(ids3e), 'S1c 10 个 id 两两不同')
    pin(0x6f6a74b2, 4, 'c3cccccc', 'S1c extent 尾 ret+int3（extent [0x6f6a73e0,0x6f6a74b3)）')
    rule3e = all(r['id'] == int.from_bytes(r['word'].replace('bone_', '').encode()[:4].ljust(4, b'\x00'), 'big')
                 for r in regs3e if r['word'])
    check(rule3e, 'S1c id 规则＝词去 bone_ 前缀后前 4 字符 BE 打包（10 项全符）')
    tab3e = ', '.join(f"({r['id']:#010x},'{r['word']}')" for r in regs3e)
    say(f'  S1c 全表（机械读出 10 项）＝[{tab3e}]')
    say('  S1c 定谳＝FUN_6f6a73e0＝[0x6fbed140] AnimKind bone_ 骨骼变体词表注册体（10 项：bone_chest/'
        'bone_foot/bone_hand/bone_head/bone_turret＋alternate/left/right/mount/smart）；三件套族闭合＝'
        '三槽 {[0x6fbed140]/[0x6fbed144]/[0x6fbed148]} ×三填充体 {6f6a73e0/6f6a74c0/6f6a6f50} ×三取用器 '
        '{FUN_6f6a7730/6f6a7760/6f6a7700}＝e0264:168/e0279:158 在档结构·本窗字节级三面全转录收口。')

    say('')
    say('## S2 0x6f713b20 深层体（R402 沿留①·extent [0x6f713b20,0x6f713c19) 249B 站级全形）')
    pin(0x6f713b20, 16, '558bec81ec0c010000a174a7b66f33c5',
        'S2 head（push ebp; mov ebp,esp; sub esp,0x10c; mov eax,[0x6fb6a774]; xor eax,esp）＝SEH cookie '
        'DAT_6fb6a774（E0281-REG-EV 同 cookie 槽 join）')
    pin(0x6f713b33, 12, '8b450c53568b75088bd95768',
        'S2 参装载（mov eax,[ebp+0xc]=arg2 暂存; push ebx/esi; mov esi,[ebp+8]=arg1 名串; mov ebx,ecx=this; push edi）')
    pin(0x6f713b3e, 5, '68ffffff7f', 'S2 push 0x7fffffff（Storm 串容量常量·两次拷贝同参）')
    pin(0x6f713b43, 6, '8985f4feffff', 'S2 mov [ebp-0x10c],eax（arg2 存局）')
    pin_u32(0x6f713b50, 0x6fa5919c, 'S2 前缀串 imm32=0x6fa5919c（push 0x6fa5919c 站 0x6f713b4f）')
    check(cstr(0x6fa5919c) == 'ReplaceableTextures\\Shadows\\',
          f'S2 前缀串 0x6fa5919c = {cstr(0x6fa5919c)!r}（e0229:528/e0249:76/e0264:111 在档·体内 imm32+串字节复核）')
    pin(0x6f713b54, 2, '50e8', 'S2 push eax(&buf [ebp-0x108]) ＋ call')
    pin_call(0x6f713b55, 0x6f120634, 'S2 串拷贝①（buf←前缀）')
    pin(0x6f120634, 6, 'ff2580e6946f', 'S2 thunk① jmp [0x6f94e680]')
    pin_u32(0x6f94e680, 0x800001f5, 'S2 IAT[0x6f94e680]=0x800001f5＝按序号导入 Storm.dll!Ordinal_501')
    pin(0x6f713b5f, 8, '568d85f8feffff50', 'S2 push esi(名串); lea eax,[ebp-0x108]; push eax')
    pin_call(0x6f713b67, 0x6f12063a, 'S2 串拷贝②（buf←buf+名·两跳拼出全路径）')
    pin(0x6f12063a, 6, 'ff2584e6946f', 'S2 thunk② jmp [0x6f94e684]')
    pin_u32(0x6f94e684, 0x800001f7, 'S2 IAT[0x6f94e684]=0x800001f7＝Storm.dll!Ordinal_503')
    pin(0x6f713b6c, 13, '8d8df8feffff518d8b9c020000', 'S2 lea ecx,[ebp-0x108]; push ecx; lea ecx,[ebx+0x29c]（this+0x29c 缓存容器）')
    pin_call(0x6f713b79, 0x6f732d80, 'S2 缓存查（FUN_6f732d80·e0229:528 纹理缓存在档名·ecx=容器）')
    pin(0x6f713b80, 4, '85ff756e', 'S2 test edi,edi; jne +0x6e（命中臂直跳 0x6f713bf2 尾段）')
    pin(0x6f713b84, 13, '8d85f8feffff50e804cba0ff57', 'S2 miss 臂：lea eax,buf; push eax; call thunk③; push edi')
    pin_call(0x6f713b8b, 0x6f120694, 'S2 miss 串处理 thunk③')
    pin(0x6f120694, 6, 'ff25c0e6946f', 'S2 thunk③ jmp [0x6f94e6c0]')
    pin_u32(0x6f94e6c0, 0x8000024e, 'S2 IAT[0x6f94e6c0]=0x8000024e＝Storm.dll!Ordinal_590')
    pin(0x6f713b90, 17, '578bf08d8b9c0200005756e8d08401008b',
        'S2 push edi(0); mov esi,eax(名串); lea ecx,[ebx+0x29c]; push edi; push esi ＋ call')
    pin_call(0x6f713b9b, 0x6f72c070, 'S2 缓存插（FUN_6f72c070·e0229:528 在档名·(名串,0,0)）')
    pin(0x6f713ba0, 17, '8bf88d8df8feffff89378b47143bc1742f',
        'S2 miss 记录段：mov edi,eax; lea ecx,buf; mov [edi],esi（记录+0=名串）; mov eax,[edi+0x14]; '
        'cmp eax,ecx; je +0x2f（中段值语义站级登记·+0x14 对 buf 址比较语义沿留）')
    pin(0x6f713bb1, 22, '85c074126a0068d70a000068fc18956f50e807caa0ff',
        'S2 断言对①：test eax; je; push 0; push 0xad7; push 0x6f9518fc; push eax; call')
    check((cstr(0x6f9518fc) or '').endswith('Storm\\H\\stpl.h'),
          f'S2 断言串 0x6f9518fc = {cstr(0x6f9518fc)!r}（0xad7=stpl.h 行 2775·Storm 调试断言宏）')
    pin(0x6f713bc7, 14, '68d80a000068fc18956f8d85f8fe', 'S2 断言对②：push 0xad8; push 0x6f9518fc; lea eax,buf…')
    pin(0x6f713bdd, 3, '894714', 'S2 mov [edi+0x14],eax（记录+0x14 写站）')
    pin(0x6f713be0, 13, '8d47188bcb508d85f8feffff50', 'S2 je 臂：lea eax,[edi+0x18]; mov ecx,ebx; push eax; lea eax,buf; push eax')
    pin_call(0x6f713bed, 0x6f72f200, 'S2 miss 记录装载体（FUN_6f72f200(buf,[edi+0x18])·业务名沿留）')
    pin(0x6f713bf2, 15, 'ff75108d47188bcbffb5f4feffff50',
        'S2 尾段（命中臂汇入）：push [ebp+0x10]=arg3; lea eax,[edi+0x18]=影图槽; mov ecx,ebx=this; '
        'push [ebp-0x10c]=arg2; push eax')
    pin_call(0x6f713c01, 0x6f713920, 'S2 尾贴印 FUN_6f713920（唯一 caller join e0264:41·this=ebx·(影图槽,arg2,arg3)）')
    pin(0x6f713c06, 19, '8b4dfc5f5e33cd5be812d505008be55dc20c00',
        'S2 epi：mov ecx,[ebp-4]; pop edi/esi; xor ecx,ebp; pop ebx; call __security_check_cookie; '
        'mov esp,ebp; pop ebp; ret 0xc（3 栈参自清）')
    pin_call(0x6f713c0e, 0x6f771125, 'S2 cookie check＝FUN_6f771125（R391 EDGE-PUMP3-EV __security_check_cookie join）')
    pin(0x6f713c19, 4, 'cccccccc', 'S2 extent 尾 int3（extent [0x6f713b20,0x6f713c19)·249B）')
    census = scan_calls(0x6f713b20, 0x6f713c19)
    census_tgts = sorted(t for _, t in census)
    expect_tgts = sorted([0x6f120634, 0x6f12063a, 0x6f732d80, 0x6f120694, 0x6f72c070,
                          0x6f1205ce, 0x6f120688, 0x6f72f200, 0x6f713920, 0x6f771125])
    check(census_tgts == expect_tgts,
          f'S2 全体 call 普查恰 {len(census)} 站靶集全符（{[hex(t) for t in census_tgts]}）')
    say('  S2 定谳＝0x6f713b20＝阴影纹理装载体（thiscall ebx=影 ctx·(arg1 名串,arg2,arg3) ret 0xc）：'
        'Storm 串两跳拼路径（thunk① Ordinal_501 buf←"ReplaceableTextures\\Shadows\\"／thunk② Ordinal_503 '
        'buf←buf+名）→[ebx+0x29c] 容器 FUN_6f732d80 查→命中臂直跳尾段／miss 臂 thunk③(Ordinal_590) 处理'
        '名串→FUN_6f72c070(名串,0,0) 缓存插→记录 {+0 名串,+0x14 断言对 (stpl.h 2775/2776) 与写站,+0x18 '
        '影图槽}→FUN_6f72f200(buf,[edi+0x18]) 记录装载→尾 FUN_6f713920(影图槽,arg2,arg3) 贴印→cookie '
        'check FUN_6f771125→ret 0xc。R402 链 join＝FUN_6f76d720 效果施加共享原语第二跳即本体＝CGhostImage '
        'structureShadow/持有挂接效果施加终端（世界渲染带 caller 0x6f76d720 e0264:41 在档）。')

    say('')
    say('## S3 FUN_6f17a710 句柄解析体（e0278 P 复钉在档 31 条·本窗字节复核 join）')
    pin(0x6f17a710, 16, '538b1956beed7fed7f57bfeeeeeeee85',
        'S3 head（push ebx; mov ebx,[ecx]; push esi; mov esi,0x7fed7fed; push edi; mov edi,0xeeeeeeee; test）')
    pin_u32(0x6f17a715, 0x7fed7fed, 'S3 种子① 0x7fed7fed（e0278「种子 0x7fed7fed/0xeeeeeeee」join）')
    pin_u32(0x6f17a71b, 0xeeeeeeee, 'S3 种子② 0xeeeeeeee（双种子 join）')
    pin_u32(0x6f17a738, 0x6f964420, 'S3 LUT 站① 0x6f964420（e0278「LUT 0x6f964420 双站复钉」join）')
    pin_u32(0x6f17a73f, 0x6f964420, 'S3 LUT 站② 0x6f964420（恰双站·join）')
    pin(0x6f17a75c, 4, 'c3cccccc', 'S3 extent 尾 ret+int3（extent [0x6f17a710,0x6f17a75d)）')
    pin_call(0x6f6a67ac, 0x6f17a710, 'S3 FUN_6f6a67a0 桶查 hash call 站（R402「句柄解析」站·脚本算靶）')
    pin_call(0x6f6a67f3, 0x6f0516f0, 'S3 FUN_6f6a67a0 TRef 读原语站（R402 已钉复钉）')
    say('  S3 定谳＝FUN_6f17a710＝HASHKEY_4CC 哈希核（ecx=&键 dword→返 4CC 哈希·e0278 P 九件在档 31 条'
        '·种子双＋LUT 0x6f964420 双站字节复核全符）；FUN_6f6a67a0 双键桶查的「句柄解析」＝对 dword 句柄 id '
        '取 4CC 哈希作桶键（非另义解析）＝R402「句柄解析·体级沿留」读法精化候选（登记不翻原文）。')

    say('')
    say('## S4 FUN_6f6bc900 构造体（R398 全形在档·head 复钉 join）')
    pin(0x6f6bc900, 8, '558bec6aff68f803', 'S4 head（push ebp; mov ebp,esp; push -1; push 0x3f8…·SEH）'
        '＝R398「ctor 209B·thiscall 零栈参·SEH」全形在档引用·R402 定谳⑤ create 链构造初始化位 join')

    say('')
    say('## S5 ②顺带件：[0x6fb59478] 值域＋\'orp^\' 域 join')
    pin_u32(0x6fb59478, 0x7f7fffff, 'S5 [0x6fb59478]=0x7f7fffff＝FLT_MAX 常量槽（e0250:328 在档·dword 复钉）')
    say('  S5 定谳＝[0x6fb59478] 值域＝FLT_MAX（0x7f7fffff）常量槽闭（\'orp^\'/\'sop`\' 观测记录 +0xc '
        '缺省阈值与 CPoPos 构造缺省、运动域阈值对同源·e0250:328/e0264:320 join）；\'orp^\' 域＝Ipse 十六支 '
        'kind 前缀族（e0278 G 表 orp/{ler→0x6f0fb6b0, sop→0x6f0fb590, hbp→0x6f0fb5c0, ucp→0x6f0fb5f0, '
        'glf→0x6f0fb4a0, knl→0x6f0fb4d0} 在档·引用即闭）＝「观测/上报 kind 前缀域」读法成立（业务语义仍'
        '维持 e0211:183 沿留·静态可证边界不变）。')

    say('')
    say('== 统计 ==')
    say(f'PASS={PASS} FAIL={FAIL}')
    return FAIL


if __name__ == '__main__':
    rc = main()
    if '--write' in sys.argv:
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write('\n'.join(LINES) + '\n')
        digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH}')
        print(f'sha256 = {digest}')
    if '--check' in sys.argv:
        digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--check summary sha256 = {digest}')
    sys.exit(1 if rc else 0)
