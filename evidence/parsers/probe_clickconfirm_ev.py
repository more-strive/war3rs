#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CLICKCONFIRM-EV R399 探针（battle 台账 R399·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷〕；--write 双跑同哈希）。

消费面＝battle 台账 R398 沿留移交（R399 起）①②：
  ① 点击确认总装体宿主起点与全形：FUN_6f67a2e0＝CUnit vt slot101（0x6fa4a704+0x194
     唯一 .rdata 引用·零 E8 caller 纯虚槽面）·extent [0x6f67a2e0,0x6f67a71f) 三 ret 0x14
     （0x6f67a6e4/0x6f67a70c/0x6f67a71c）＋CC 垫 0x6f67a71f；39 站/33 目标。六 callee
     业务名＝FUN_6f35df10（CNetCommandCheatCritter 0xa0021 栈装配发送体·42 连击彩蛋）/
     FUN_6f359940（CGameUI 选中单位借出委派薄包装·单例门→FUN_6f355080）/
     FUN_6f66e310（[CUnit+0x5c] bit25=0x2000000 谓词）/FUN_6f66ecd0（bit26=0x4000000
     谓词·同构仅位异·前门 FUN_6f66ea60＝bit16+arg/byte0-bit7/bit27 精化门·e0240:117
     「logging 门」同体在档）/FUN_6f33b410（e0333 在档「列点击音」·5B thunk→FUN_6f33bc20）/
     FUN_6f33b330（e0279 在档「ConstructingBuilding+种族」·字节复核 0x6f989d00→FUN_6f3255d0）。
  ② 0x6f043ff0＝RefMini 引用对迷你转储体（e0313 在档名·字节复核："[RefMini]" 标签
     ＋"    t[%u] b[%u]" 格式打印 {[this+0],[this+4]} 句柄对·e0313 Rope 转储族
     IRRIIFFFII 之 R）＝CGhostImage slot17 `add ecx,0x20; pop ebp; jmp` 尾跳真身
     ＝+0x20 子对象 RefMini 成员转储槽（ctor 字段带 {+0x20/+0x24=-1 句柄对} 吻合）
     ——R398「共享释放尾跳」称谓=翻正候选；0x6f055c90＝CObserver 构造原语（E-0106/
     E-0055/E-0021 在档名·12B {vt 0x6f95651c,+4=0,+8=0} 字节复核符）＝CGhostImage
     ctor 双 call（this＋+0x14 子对象）＝两者均 CObserver 域。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'clickconfirm-ev-20261216.txt')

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
    return data, secs, pe_off, opt_sz


DATA, SECS, PE_OFF, OPT_SZ = load_pe(GAME_DLL)


def rd(va, n):
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            off = raw + (va - sva)
            return DATA[off:off + n]
    return None


def cstr(va, cap=64):
    s = rd(va, cap)
    if s is None:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def rel32(va, opcode_at, size):
    """rel32 branch: opcode_at=opcode byte va, size=total insn len."""
    b = rd(va, size)
    rel = struct.unpack_from('<i', b, size - 4)[0]
    return va + size + rel


def imm32(va):
    return struct.unpack_from('<I', rd(va, 4), 0)[0]


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "OOB"}')


def pin_imm32(va, expect, label):
    got = imm32(va)
    check(got == expect, f'{label} @0x{va:08x} imm32 = 0x{got:08x}')


def pin_rel32(va, opcode_at, size, expect, label):
    got = rel32(va, opcode_at, size)
    check(got == expect, f'{label} @0x{va:08x} -> 0x{got:08x}')


def pin_u32(va, expect, label):
    got = struct.unpack_from('<I', rd(va, 4), 0)[0]
    check(got == expect, f'{label} @0x{va:08x} dword = 0x{got:08x}')


def main():
    say('== CLICKCONFIRM-EV R399 摘要（真字节直读·零桥）==')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    say('')
    say('## S1 宿主起点与全形：FUN_6f67a2e0＝CUnit vt slot101')
    pin(0x6f67a2e0, 16, '558bec83ec38837d08005356578bf974',
        'S1 总装体 prologue（55 8b ec 83 ec 38; cmp [ebp+8],0; push ebx/esi/edi; mov edi,ecx）')
    pin_u32(0x6fa4a704 + 0x194, 0x6f67a2e0,
            'S1 CUnit vt 0x6fa4a704+0x194 slot101 = FUN_6f67a2e0（唯一 .rdata 引用）')
    pin(0x6f67a6e4, 3, 'c21400', 'S1 ret 0x14 #1（@0x6f67a6e4）')
    pin(0x6f67a70c, 3, 'c21400', 'S1 ret 0x14 #2（@0x6f67a70c）')
    pin(0x6f67a71c, 3, 'c21400', 'S1 ret 0x14 #3（@0x6f67a71c）')
    pin(0x6f67a71f, 1, 'cc', 'S1 体尾 int3 垫（@0x6f67a71f）')
    pin(0x6f67a345, 6, '8d77440f94c1', 'S1 lea esi,[edi+0x44]（own 选圈记录槽）')
    pin(0x6f67a352, 6, '8db778020000', 'S1 lea esi,[edi+0x278]（other 选圈记录槽）')
    pin(0x6f67a36c, 6, '3b0500a1a46f', 'S1 cmp eax,[0x6fa4a100]（选圈记录 vt 型门）')
    pin(0x6f67a69b, 7, 'f7475c00000800', 'S1 test [edi+0x5c],0x80000（bit19·计数门 #1）')
    pin(0x6f67a6ef, 7, 'f7475c00000800', 'S1 test [edi+0x5c],0x80000（bit19 #2）')
    pin(0x6f67a6af, 3, '83f82a', 'S1 cmp eax,0x2a（42 连击门）')
    pin(0x6f67a6bb, 7, '833d84c2be6f03', 'S1 cmp [0x6fbec284],3（Pissed 门）')
    pin(0x6f67a6d8, 6, 'ff909c010000', 'S1 call [vt+0x19c]（CUnit slot103 尾调）')
    pin(0x6f67a656, 6, '3b05709eb66f', 'S1 cmp eax,[0x6fb69e70]（句柄哨兵 A）')
    pin(0x6f67a653, 3, '8b470c', 'S1 mov eax,[edi+0xc]（CAgent 基句柄对 +0xc）')
    say('  S1 全形序段＝[ebp+8]≠0 门→FUN_6f34f3a0(1,0) CGameUI 单例（WSIM-EV19 在档）'
        '→[CGameUI+0x2a0]≠0→ebx 旗→[0x6fbe4238]→word+0x28→FUN_6f1c3330（E-0210 惰建在档）'
        '→FUN_6f272c50 thunk（add ecx,0x1e8→0x6f272bc0）→[ebp-0x14]＝同单位门旗；'
        '[ebp+0x18]=-1→本机玩家 word[ctx+0x28] 替换；选圈记录段＝FUN_6f02a2f0 配置×2 fmul'
        '→vt+0x108(slot66)→vt+0xb8(slot46=E-0250 位置 getter 在档)→FUN_6f03b720（e0264 在档）'
        '→FUN_6f76d5f0 建记录→FUN_6f336c30/6f336c50（[unit+0x30]）→FUN_6f76f4e0/6f76f520'
        '→FUN_6f76f910（E-0264 增补四在档「按旗显隐设体」）→FUN_6f668890→vt+0xec(slot59)'
        '→FUN_6f322cb0→FUN_6f02a260 名字串比较×2（0x6f989524/0x6f989534/0x6f989540）→'
        '[ebp+8] own 臂 FUN_6f3f8250→FUN_6f46f440 GetOrAdd（E-0250 在档）→FUN_6f417b90/'
        'FUN_6f3fcbb0 ebx 分臂→[ebp+0x14] vt+0x1d0/0x1d4(slot116/117)(player,0)→'
        'FUN_6f039860([registry+0xf0] 单元解析·E-0213 勘正在档)→FUN_6f359b30→'
        'FUN_6f1ccf30（WSIM-W25 两槽谓词对在档）→FUN_6f66ea60(unit,1)→FUN_6f3f8140→'
        'FUN_6f46f440→FUN_6f3dce30→FUN_6f5c6040→FUN_6f46f440→FUN_6f3f8340→FUN_6f46f440 三连'
        '→尾段三支（S2）')

    say('')
    say('## S2 尾段三支与六 callee')
    pin(0x6f67a669, 5, 'e822d8ffff', 'S2 call FUN_6f677e90 #1（复位·R398 在档名）')
    pin_rel32(0x6f67a669, 0x6f67a669, 5, 0x6f677e90, 'S2 复位调用目标')
    pin(0x6f67a680, 5, 'e8bbf2cdff', 'S2 call FUN_6f359940（ecx=0 空借出臂）')
    pin_rel32(0x6f67a680, 0x6f67a680, 5, 0x6f359940, 'S2 委派调用目标')
    pin(0x6f67a687, 5, 'e8843cffff', 'S2 call FUN_6f66e310（bit25 谓词）')
    pin(0x6f67a692, 5, 'e83946ffff', 'S2 call FUN_6f66ecd0（bit26 谓词）')
    pin(0x6f67a6b6, 5, 'e85538ceff', 'S2 call FUN_6f35df10（42 击彩蛋发送体）')
    pin_rel32(0x6f67a6b6, 0x6f67a6b6, 5, 0x6f35df10, 'S2 彩蛋发送体目标')
    pin(0x6f67a6c6, 5, 'e8d58fffff', 'S2 call FUN_6f6736a0（Pissed 支·R398 在档名）')
    pin(0x6f67a701, 5, 'e80a0dccff', 'S2 call FUN_6f33b410（副支点击音）')
    pin(0x6f67a711, 5, 'e81a0cccff', 'S2 call FUN_6f33b330（ConstructingBuilding 臂）')

    say('')
    say('## S3 六 callee 体级')
    pin(0x6f35df10, 8, '558bec6aff6838ae',
        'S3 FUN_6f35df10 prologue（SEH）')
    pin(0x6f35df40, 3, 'c745dc', 'S3 栈记录 +8=0xa0021 imm 写头（C7 45 DC）')
    pin_imm32(0x6f35df43, 0x000a0021, 'S3 栈记录命令码 0xa0021（=CheatCritter·e0210-commands 表 1 TD 0x6fb8bfdc）')
    pin_imm32(0x6f35df51, 2, 'S3 栈记录 +0x10=2（e0210 布局「+0x10=2 或 CDataStore*」）')
    pin(0x6f35df55, 5, '66c745e821', 'S3 word[+0x14]=0x21 子码（e0210 布局 byte+0x14）')
    pin_imm32(0x6f35df5e, 0x6f986ecc, 'S3 栈记录 vt=0x6f986ecc')
    pin(0x6f35df62, 3, '8b410c', 'S3 mov eax,[ecx+0xc]（CAgent 基句柄对载荷源）')
    pin_rel32(0x6f35df78, 0x6f35df78, 5, 0x6f35a390, 'S3 提交臂 FUN_6f35a390')
    pin(0x6f35a390, 8, '568bf18b0d3842be', 'S3 FUN_6f35a390 head（[0x6fbe4238] 惰建臂）')
    pin_rel32(0x6f35a3a8, 0x6f35a3a8, 5, 0x6f2735e0, 'S3 realize 体 FUN_6f2735e0（R396 在档名）')
    pin(0x6f35a3af, 4, '33d25ee9', 'S3 xor edx,edx; pop esi; jmp（尾续 0x6f35a860）')
    pin(0x6f359940, 12, '568bf133d233c9e8545affff', 'S3 FUN_6f359940 全 12B（CGameUI 借出委派薄包装）')
    pin_rel32(0x6f359953, 0x6f359953, 5, 0x6f355080, 'S3 委派目标 FUN_6f355080')
    pin(0x6f3550ae, 6, '8b8ef4030000', 'S3 mov ecx,[CGameUI+0x3f4]')
    pin(0x6f3550b6, 6, 'ff9010010000', 'S3 call [vt+0x110]（CGameUI+0x3f4 对象 slot68 派发）')
    pin_rel32(0x6f3550a9, 0x6f3550a9, 5, 0x6f1b9690, 'S3 CAgentPtr<CUnit> 借出体 FUN_6f1b9690（R398 在档名）')
    pin(0x6f66e310, 10, '566a018bf1e846070000', 'S3 FUN_6f66e310 head（push 1; FUN_6f66ea60 前门）')
    pin(0x6f66e31e, 7, 'f7465c00000002', 'S3 test [unit+0x5c],0x2000000（bit25）')
    pin(0x6f66ecd0, 10, '566a018bf1e886fdffff', 'S3 FUN_6f66ecd0 head（同构）')
    pin(0x6f66ecde, 7, 'f7465c00000004', 'S3 test [unit+0x5c],0x4000000（bit26）')
    pin(0x6f66ea60, 9, '558bec8b415ca90000', 'S3 FUN_6f66ea60 head（+0x5c 位基门）')
    pin(0x6f66ea63, 6, '8b415ca90000', 'S3 mov eax,[ecx+0x5c]; test eax,0x10000（bit16 基旗）')
    pin(0x6f66ea77, 5, 'a900000008', 'S3 test eax,0x8000000（bit27 精化）')
    pin(0x6f33b410, 10, 'b97c7b976fe906080000', 'S3 FUN_6f33b410 5B thunk（ecx=0x6f977b7c→FUN_6f33bc20）')
    pin_rel32(0x6f33b415, 0x6f33b415, 5, 0x6f33bc20, 'S3 thunk 目标 FUN_6f33bc20（e0333 SS 族在档）')
    pin(0x6f33b330, 8, '558bec81ec9c0000', 'S3 FUN_6f33b330 prologue（0x9c 栈帧）')
    pin_imm32(0x6f33b37b, 0x6f989d00, 'S3 音名串 0x6f989d00')
    check(cstr(0x6f989d00) == 'ConstructingBuilding',
          f"S3 串 @0x6f989d00 = {cstr(0x6f989d00)!r}（e0279 在档名）")
    pin_rel32(0x6f33b37f, 0x6f33b37f, 5, 0x6f3255d0, 'S3 FUN_6f3255d0(名,种) 组装体')
    pin_rel32(0x6f33b356, 0x6f33b356, 5, 0x6f668e40, 'S3 race 取值体 FUN_6f668e40（[unit+0x30] 域）')

    say('')
    say('## S4 ②0x6f043ff0＝RefMini（e0313 在档）·0x6f055c90＝CObserver 构造（在档字节复核）')
    pin(0x6f043ff0, 16, '558bec5668e42a956fff75088bf1e8ed', 'S4 RefMini prologue（push [0x6f952ae4] 标签）')
    pin_imm32(0x6f043ff5, 0x6f952ae4, 'S4 标签串址 0x6f952ae4')
    check(cstr(0x6f952ae4) == '[RefMini]', f'S4 串 = {cstr(0x6f952ae4)!r}')
    pin_imm32(0x6f044009, 0x6f952af0, 'S4 格式串址 0x6f952af0')
    check(cstr(0x6f952af0) == '    t[%u] b[%u]', f'S4 串 = {cstr(0x6f952af0)!r}')
    pin(0x6f044003, 3, 'ff7604', 'S4 push [esi+4]（句柄对 {+0,+4} 域）')
    pin(0x6f04401a, 3, 'c20400', 'S4 ret 4')
    pin(0x6f055c90, 12, 'c74104000000008bc1c7011c', 'S4 CObserver ctor 12B（{vt,+4=0,+8=0}·E-0106/E-0055 在档）')
    pin_u32(0x6f95651c, 0x6f031fb0, 'S4 CObserver vt 0x6f95651c slot0=0x6f031fb0（共享 Release 族）')
    pin(0x6f6bccb0, 12, '558bec83c1205de9347398ff', 'S4 CGhostImage slot17 尾跳壳（add ecx,0x20; pop ebp; jmp）')
    pin_rel32(0x6f6bccb7, 0x6f6bccb7, 5, 0x6f043ff0, 'S4 slot17 尾跳目标=0x6f043ff0 RefMini（R398 修正在·「共享释放尾跳」称谓翻正候选）')
    pin_u32(0x6fa50c78 + 0x44, 0x6f6bccb0, 'S4 CGhostImage vt slot17 表项=0x6f6bccb0')

    say('')
    say('## S5 位锚注记（归 E-0318/E-0340 域窗定谳）')
    say('  [CUnit+0x5c] 位族在库锚：bit19=0x80000∈e0340 FUN_6f653220 morph 体写入位族'
        ' {0x1000/0x200/0x20000000/0x10000/0x80000/0x100}；bit16=0x10000 同族；'
        'bit21=IsUnitPaused（e0318 T12）；bit13=0x2000 exploded（e0318 T11）；'
        'bit30=IsUnitIllusion（e0318）；bit25=0x2000000 语境=e0240:117「FUN_6f66ea60(1)∧'
        '+0x2000000 位·1=跳护甲+护甲类恒 4」；本档语境=bit25/26→ConstructingBuilding 音反馈、'
        'bit19→42 连击 CheatCritter 彩蛋门。位业务名定谳沿留域窗。')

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
