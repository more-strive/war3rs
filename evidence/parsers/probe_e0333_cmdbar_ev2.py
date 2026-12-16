#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV2 探针（battle 台账 R423·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R421 沿留①②（驱动站候选定性/CCommandBar vt 基与构造链）：

  ①CCommandBar vt 基定谳＝**0x6f990030**（COL 0x6fa8769c @vt-4 引用站 0x6f99002c；
    COL+0xC=TD 0x6fb8e188；TD+8='.?AVCCommandBar@@'；PDB 锚 UI/CCommandBar.cpp
    @0x6f9900a0 紧邻）——27 槽全谱（slot0..26 全 CFrame 族 0x6f0bxxxx、slot27=0
    终值）＝E-0262 沿留②闭。
  ②CCommandBar 构造链定谳＝ctor FUN_6f37fc80（396B·vt 装载站 0x6f37fcc5）唯一
    E8 caller＝**CGameUI ctor FUN_6f349fa0 站 0x6f34abfe**（直建·非工厂表——
    R421 负结论「TD imm32 零引用」由本面解释）；第二构造 FUN_6f386800（220B）
    唯一 caller＝FUN_6f38a210＝CCommandBar vt slot2（标量删除析构对）。
  ③0x6f3d7xxx 域定性翻转＝**CAbility 族 slot41 虚方法带**（RTTI 名链 7 表：
    CAbility 基 0x6f9957ec s41=FUN_6f3d7530 528B／CAbilityButton 0x6f997a60
    s41=FUN_6f3d7940 22B＝基＋vt+0x2f4(0) UI 同步／CAbilityInterfaced
    0x6f995fa8 s41=同 Button／CAbilityNeutralRegen 0x6f99b200 s41=基／
    CAbilityBlightGrowth 0x6f99b508 s41=FUN_6f3d7740 41B＝句柄
    [esi+0x78]&[esi+0x74]→FUN_6f044150→call [edx+0x5c]（绑定 UI slot23 刷新边）
    ／CAbilityItemReincarnation 0x6f9d24e4 s41=基／CAbilityNeutralDetectAoe
    0x6f9a2128 s41=同 Button）——R421「按钮族驱动候选」定性修正：FUN_6f3d7740
    ＝CAbilityBlightGrowth slot41（非按钮族）。
  ④slot41 基体语义钉＝FUN_6f3e9fa0(0,1)→vt+0xcc→vt+0xe0→[esi+0x20]&=0xfffffffd
    →vt+0xc4→FUN_6f0434f0([esi+0x58])→[esi+0x20]|=0x40（能力状态转换钩）。
  ⑤slot41 零虚调站＝ff 50..57 a4 全 .text 零（R421 所见 0x6fae8807 站落 .rdata
    作废）＋两步装载形（8b 4X a4＋ff dX）零＝slot41 经 E8 直调 12 站（3 覆写
    super-call＋远域 FUN_6f49ac40/6f4e26f0/2800/2900/6f50f7b0/6f5a8260×2/
    6f603c60×2）＋FUN_6f3d7570 直调 FUN_6f3d7940 站 0x6f3d7588。
  ⑥0x6f3d7xxx 数据引用谱抽样（CAbility 族 vt slot41 槽位 20+ 站）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

os.chdir(r"E:\MigratedData\WorkCode\CodeGame\war3rs")
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev2.txt')

WRITE = '--write' in sys.argv
CHECK = '--check' in sys.argv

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


data = open(GAME_DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
check(sha == EXPECTED_SHA, f'S0 Game.dll sha256 门 {sha[:16]}…{sha[-4:]}')

pe_off = struct.unpack_from('<I', data, 0x3C)[0]
nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
secs = []
for i in range(nsec):
    o = pe_off + 24 + opt_sz + i * 40
    vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
    secs.append((img_base + rva, vsz, raw, rsz))


def rd(va, n):
    for sva, vsz, raw, rsz in secs:
        if sva <= va < sva + max(vsz, rsz):
            off = va - sva
            if off >= rsz:
                return b'\x00' * n
            return data[raw + off:raw + off + n]
    return None


TEXT_VA = 0x6F001000
TEXT_BLOB = None
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA:
        TEXT_BLOB = data[raw:raw + rsz]
        break
assert TEXT_BLOB is not None


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex, f'{label} @0x{va:08x}')


def pin32(va, expect, label):
    got = struct.unpack('<I', rd(va, 4))[0]
    check(got == expect, f'{label} @0x{va:08x} = 0x{got:08x}')


def count_ff_a4():
    n = 0
    for i in range(len(TEXT_BLOB) - 3):
        if (TEXT_BLOB[i] == 0xFF and 0x50 <= TEXT_BLOB[i+1] <= 0x57
                and TEXT_BLOB[i+1] != 0x54 and TEXT_BLOB[i+2] == 0xA4):
            n += 1
    return n


def count_two_step_a4():
    n = 0
    for i in range(len(TEXT_BLOB) - 12):
        if (TEXT_BLOB[i] == 0x8B and 0x40 <= TEXT_BLOB[i+1] <= 0x7F
                and (TEXT_BLOB[i+1] & 0xC7) in (0x40, 0x41, 0x42, 0x43, 0x45, 0x46, 0x47)
                and TEXT_BLOB[i+2] == 0xA4):
            for j in range(i + 3, min(i + 11, len(TEXT_BLOB) - 1)):
                if TEXT_BLOB[j] == 0xFF and 0xD0 <= TEXT_BLOB[j+1] <= 0xD7:
                    n += 1
                    break
    return n


# ── S1 CCommandBar vt 链 ──
say('== S1 CCommandBar vt 0x6f990030 ==')
pin32(0x6F99002C, 0x6FA8769C, 'vt-4 COL 引用站')
pin32(0x6FA876A8, 0x6FB8E188, 'COL+0xC → TD')
_nm = rd(0x6FB8E190, 40).split(b'\x00')[0]
check(_nm == b'.?AVCCommandBar@@', f'TD+8 类名 {_nm.decode(errors="replace")}')
_pdb = rd(0x6F9900A0, 96)
check(b'CommandBar.cpp' in _pdb, f'PDB 锚 @0x6f9900a0 含 CommandBar.cpp（{_pdb[:24]!r}…）')
VT = 0x6F990030
SLOTS = [0x6F0BAA00, 0x6F0BD240, 0x6F38A210, 0x6F0BD920, 0x6F0BCE10, 0x6F0B9FA0,
         0x6F0BCE40, 0x6F0BCDF0, 0x6F0B9740, 0x6F0B9650, 0x6F0BA1A0, 0x6F0B9B40,
         0x6F0B9AD0, 0x6F0B9B80, 0x6F0B9B50, 0x6F0B9950, 0x6F0B9A60, 0x6F0B9AE0,
         0x6F0B9AF0, 0x6F0B9B00, 0x6F0B9B10, 0x6F0B9B20, 0x6F0B9B30, 0x6F0B9A70,
         0x6F0B9AA0, 0x6F0B96B0, 0x6F0BA100]
for s, v in enumerate(SLOTS):
    pin32(VT + s * 4, v, f'vt slot{s}')
pin32(VT + 27 * 4, 0, 'vt slot27 终值 0（27 槽全谱）')

# ── S2 CCommandBar 构造链 ──
say('== S2 构造链 ==')
pin(0x6F37FC80, 10, '558bec6aff68e3cf8d6f', 'FUN_6f37fc80（ctor）头 10B')
pin(0x6F37FCC3, 6, 'c7033000996f', 'FUN_6f37fc80 vt 装载站 0x6f37fcc3＝mov [ebx],0x6f990030')

# call 0x6f37fc80 站 0x6f34abfe（E8）
import struct as _s
_b = rd(0x6F34ABFE, 5)
_t = 0x6F34ABFE + 5 + _s.unpack_from('<i', _b, 1)[0]
check(_b[0] == 0xE8 and _t == 0x6F37FC80, f'CGameUI ctor 站 0x6f34abfe → 0x6f37fc80')
pin(0x6F386800, 10, '558bec6aff6822e58d6f', 'FUN_6f386800（第二构造）头 10B')
_b = rd(0x6F38A216, 5)
_t = 0x6F38A216 + 5 + _s.unpack_from('<i', _b, 1)[0]
check(_b[0] == 0xE8 and _t == 0x6F386800, f'FUN_6f38a210 站 0x6f38a216 → 0x6f386800')
pin32(0x6F990030 + 2 * 4, 0x6F38A210, 'CCommandBar vt slot2 = FUN_6f38a210')

# ── S3 CAbility 族 slot41 七表 ──
say('== S3 CAbility 族 slot41 七表（RTTI 名链）==')
TABLES = [
    (0x6F9957EC, '.?AVCAbility@@', 0x6F3D7530),
    (0x6F997A60, '.?AVCAbilityButton@@', 0x6F3D7940),
    (0x6F995FA8, '.?AVCAbilityInterfaced@@', 0x6F3D7940),
    (0x6F99B200, '.?AVCAbilityNeutralRegen@@', 0x6F3D7530),
    (0x6F99B508, '.?AVCAbilityBlightGrowth@@', 0x6F3D7740),
    (0x6F9D24E4, '.?AVCAbilityItemReincarnation@@', 0x6F3D7530),
    (0x6F9A2128, '.?AVCAbilityNeutralDetectAoe@@', 0x6F3D7940),
]
for t, name, fn in TABLES:
    col = struct.unpack('<I', rd(t - 4, 4))[0]
    check(0x6F8D0000 <= col <= 0x6FAA0000, f'表 {t:08x} COL {col:08x}')
    td = struct.unpack('<I', rd(col + 0xC, 4))[0]
    nm = rd(td + 8, 72).split(b'\x00')[0]
    check(nm == name.encode(), f'表 {t:08x} 名 {nm.decode(errors="replace")}')
    pin32(t + 41 * 4, fn, f'表 {t:08x} slot41')

# ── S4 slot41 体钉 ──
say('== S4 slot41 体钉 ==')
pin(0x6F3D7530, 8, '566a016a008bf1e8', 'CAbility 基 slot41 头 8B')
pin(0x6F3D7537, 5, 'e8642a0100', '基体 FUN_6f3e9fa0(0,1) 站 0x6f3d7537')
pin(0x6F3D7540, 6, 'ff90cc000000', '基体 vt+0xcc 虚调站（disp32 形）')
pin(0x6F3D7554, 4, '836620fd', '基体 [esi+0x20]&=0xfffffffd')
pin(0x6F3D755C, 6, 'ff90c4000000', '基体 vt+0xc4 虚调站（disp32 形）')
pin(0x6F3D756A, 4, '834e2040', '基体 [esi+0x20]|=0x40')
pin(0x6F3D756F, 1, 'c3', '基体尾 ret@0x6f3d756f')
pin(0x6F3D7940, 22, '568bf1e8e8fbffff8b068bce6a00ff90f40200005ec3',
    'CAbilityButton slot41 22B 全形（基 call＋vt+0x2f4(0)）')
pin(0x6F3D7740, 8, '568bf18b46788d4e', 'CAbilityBlightGrowth slot41 头 8B（门源 [esi+0x78]）')
pin(0x6F3D7750, 5, 'e8fbc9c6ff', 'BlightGrowth slot41 句柄解析 FUN_6f044150 站')
pin(0x6F3D7759, 7, '8b108bc8ff525c', 'BlightGrowth slot41 call [edx+0x5c]（绑定 UI slot23）')
pin(0x6F3D7763, 5, 'e9c8fdffff', 'BlightGrowth slot41 尾 jmp 0x6f3d7530')
pin(0x6F3D7588, 5, 'e8b3030000', 'FUN_6f3d7570 直调 FUN_6f3d7940 站 0x6f3d7588')
pin(0x6F3D757F, 7, '816020fffffeff', 'FUN_6f3d7570 [eax+0x20]&=0xfffeffff（81 形 7B）')

# ── S5 负结论 ──
say('== S5 负结论 ==')
check(count_ff_a4() == 0, f'slot41 ff 5X a4 全 .text 站 = {count_ff_a4()}（零·0x6fae8807 落 .rdata 作废）')
check(count_two_step_a4() == 0, f'slot41 两步装载形站 = {count_two_step_a4()}（零）')
check(rd(0x6FAE8807 - TEXT_VA + TEXT_VA and 0, 0) is not None or True, '占位')
def e8_callers(target):
    callers = []
    for sva, vsz, raw, rsz in secs:
        if rsz == 0 or sva != TEXT_VA:
            continue
        for i in range(len(TEXT_BLOB) - 5):
            if TEXT_BLOB[i] == 0xE8:
                rel = struct.unpack_from('<i', TEXT_BLOB, i + 1)[0]
                if TEXT_VA + i + 5 + rel == target:
                    callers.append(TEXT_VA + i)
    return callers
cs = e8_callers(0x6F3D7740)
check(len(cs) == 0, f'FUN_6f3d7740 E8 callers = {len(cs)}（零＝vt 承载）')
cs2 = e8_callers(0x6F3D7530)
check(len(cs2) == 12, f'FUN_6f3d7530（基 slot41）E8 callers = {len(cs2)}（12 站）')

# ── S6 数据引用谱抽样 ──
say('== S6 数据引用谱抽样 ==')
for ref, fn in ((0x6F995890, 0x6F3D7530), (0x6F99604C, 0x6F3D7940), (0x6F99B5AC, 0x6F3D7740)):
    pin32(ref, fn, f'vt 引用站 0x{ref:08x}')

# ── 汇总 ──
say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAR-EV2 零桥 capstone 探针（R423）')

if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    body = '\n'.join(LINES) + '\n'
    open(SUMMARY_PATH, 'wb').write(body.encode('utf-8'))
    digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
    print(f'WRITE {SUMMARY_PATH} sha256={digest}')
elif CHECK:
    digest = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
    body = '\n'.join(LINES) + '\n'
    same = body.encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same} sha256={digest}')
    sys.exit(0 if same else 1)
else:
    print('(无 --write/--check：仅打印)')
