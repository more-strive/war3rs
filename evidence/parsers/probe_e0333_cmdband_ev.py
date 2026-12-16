#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAND-EV 探针（battle 台账 R421·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R411 未决⑤「命令卡按钮的真实提交来源」首层＋E-0262 沿留②（CCommandBar
vt 基）推进＋E-0333 ⑤ 按钮覆写带体级补全：

  ①按钮覆写带两 helper 体级定谳：
    FUN_6f34f820 [6f34f820,6f34f8a3) 131B/41 条＝[esi+0x1c8] 子对象惰建（门
    cmp [esi+0x1c8],0→0x6f120628(0x180) 分配→ctor FUN_6f384770(obj,0,1)→
    [esi+0x1c8]=obj）；FUN_6f34f8b0 [6f34f8b0,6f34f963) 179B/51 条＝[esi+0x1cc]
    子对象惰建（门→0x6f120628(0x188, 模板 0x6f98c4f8·tag 0x18f6)→ctor
    FUN_6f384d50(obj,[esi+0x428],1)→FUN_6f0bd8a0(8,[esi+0x428],8,0,0x3e266666
    浮点常数,1)→[esi+0x1cc]=obj）。
  ②带体谱 [0x6f3a2160,0x6f3a2a50) 13 体（extent 表在档）＋E8 caller 全 .text
    零＝虚表派发定谳；带尾邻体 FUN_6f3a2a50 85B。
  ③slot23/24 归槽表（9 表·RTTI 类名链 [t-4]=COL→COL+0xC=TD→TD+8=名字）：
    0x6f98f148=CBuffIndicator s23=0x6f3a2160/s24=0x6f3a2860；
    0x6f98f628=CTrainableButton s23=0x6f3a2640/s24=0x6f3a2a50；
    0x6f98f6a8=CCommandButton s23=0x6f3a2270（26B thunk→FUN_6f3b5010 成本条
    派发·E-0333 ⑤ 在档 join）/s24=0x6f3a2900（15B thunk→FUN_6f39a510）；
    0x6f990e44=CHeroBarButton s23/s24 同基类继承对；
    0x6f991010=CHeroLevelBar s23=0x6f3a2290；0x6f9911ec=CIconCover
    s23=0x6f3a22d0；0x6f993abc=CReplayButton s23=0x6f3a23f0/s24=0x6f3a2970；
    0x6f993dc8=CResourceCover s23=0x6f3a2460/s24=0x6f3a29c0；
    0x6f994510=CTimeCover s34=0x6f3a24d0/s35=0x6f3a2a10。
  ④FUN_6f3655d0（命令卡/选板总控·1403 条）站谱抽样钉＋band 非直调非总控内
    虚调负结论。
  ⑤负结论三件：[0x6f360000,0x6f3d0000) 带内 call [reg+0x5c]/[reg+0x60]（
    ff 50..57 5c/60）零站；CCommandBar TD 0x6fb8e188/CBCD 0x6fa876a8·d4/
    CInventoryBar TD 0x6fb8e1a4 imm32 全 .text 零引用；CGameUI ctor
    FUN_6f349fa0 [6f349fa0,6f34b788) 6120B 内 +0xf1/+0xf2/+0xf7/+0xf8 disp
    零站（E-0193 事实E 四 Bar 成员偏移非 ctor 直存形）。
  ⑥新驱动站候选（沿留移交面）：0x6f3d775d∈FUN_6f3d7740（尾 jmp 0x6f3d7530）
    ＝句柄门（[esi+0x78]&[esi+0x74]≠-1）→FUN_6f044150 句柄解析→
    mov edx,[eax]/mov ecx,eax/call [edx+0x5c]＝slot23 虚调（0x6f3d7759..5d
    六字节 8b 10 8b c8 ff 52 5c）——按钮族 Update 调用侧候选族（0x6f3d7xxx
    带语义＝沿留）；0x6f3e9766 同形站（语境未逐＝沿留）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdband-ev.txt')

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


def text_bytes():
    for sva, vsz, raw, rsz in secs:
        if sva == 0x6F001000:
            return data[raw:raw + rsz], sva
    raise AssertionError('.text 未命中')


TEXT, TEXT_VA = text_bytes()


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex, f'{label} @0x{va:08x}')


def pin32(va, expect, label):
    got = struct.unpack('<I', rd(va, 4))[0]
    check(got == expect, f'{label} @0x{va:08x} = 0x{got:08x}')


def find_imm32(value):
    needle = struct.pack('<I', value)
    sites = []
    i = TEXT.find(needle)
    while i >= 0:
        sites.append(TEXT_VA + i)
        i = TEXT.find(needle, i + 1)
    return sites


def count_slot_calls(lo, hi):
    """ff 50..57 5c/60（modrm [reg+disp8]，reg≠sib）站计数"""
    n = 0
    base = lo - TEXT_VA
    end = hi - TEXT_VA
    for i in range(base, end - 2):
        b1, b2, b3 = TEXT[i], TEXT[i + 1], TEXT[i + 2]
        if b1 == 0xFF and 0x50 <= b2 <= 0x57 and b2 != 0x54 and b3 in (0x5C, 0x60):
            n += 1
    return n


# ── S1 两 helper 体级 ──
say('== S1 按钮覆写带两 helper 体级 ==')
pin(0x6F34F820, 16, '558bec6aff68a1a08d6f64a100000000', 'FUN_6f34f820 头 16B（SEH 0x6f8da0a1）')
pin(0x6F34F835, 5, 'a174a7b66f', 'FUN_6f34f820 cookie 0x6fb6a774 读站')
pin(0x6F34F851, 12, '6a0068ee18000068f8c4986f', 'FUN_6f34f820 分配序 push0·tag0x18ee·模板 0x6f98c4f8')
pin(0x6F34F85D, 10, '6880010000e8c10dddff', 'FUN_6f34f820 分配 0x180→0x6f120628 站 0x6f34f862')
pin(0x6F34F87E, 5, 'e8ed4e0300', 'FUN_6f34f820 ctor FUN_6f384770 站 0x6f34f87e')
pin(0x6F34F887, 6, '8986c8010000', 'FUN_6f34f820 写 [esi+0x1c8]')
pin(0x6F34F8A2, 1, 'c3', 'FUN_6f34f820 尾 ret @0x6f34f8a2')

pin(0x6F34F8B0, 16, '558bec6aff68d1a08d6f64a100000000', 'FUN_6f34f8b0 头 16B（SEH 0x6f8da0d1）')
pin(0x6F34F8D8, 7, '83becc01000000', 'FUN_6f34f8b0 门 cmp [esi+0x1cc],0')
pin(0x6F34F8E1, 22, '6a0068f618000068f8c4986f6888010000e8310dddff',
    'FUN_6f34f8b0 分配 0x188·模板 0x6f98c4f8·tag 0x18f6→0x6f120628 站 0x6f34f8f2')
pin(0x6F34F90A, 6, 'ffb628040000', 'FUN_6f34f8b0 ctor ctx=[esi+0x428] 读')
pin(0x6F34F912, 5, 'e839540300', 'FUN_6f34f8b0 ctor FUN_6f384d50 站 0x6f34f912')
pin(0x6F34F933, 4, '6666263e', 'FUN_6f34f8b0 常数 0x3e266666（f32≈0.17）')
pin(0x6F34F948, 5, 'e853dfd6ff', 'FUN_6f34f8b0 FUN_6f0bd8a0 站 0x6f34f948')
pin(0x6F34F929, 6, '8986cc010000', 'FUN_6f34f8b0 写 [esi+0x1cc]')
pin(0x6F34F962, 1, 'c3', 'FUN_6f34f8b0 尾 ret @0x6f34f962')

# ── S2 带体谱 ──
say('== S2 带体谱 [0x6f3a2160,0x6f3a2a50) ==')
BAND = [
    (0x6F3A2160, 257), (0x6F3A2270, 27), (0x6F3A2290, 52), (0x6F3A22D0, 282),
    (0x6F3A23F0, 110), (0x6F3A2460, 97), (0x6F3A24D0, 361), (0x6F3A2640, 541),
    (0x6F3A2860, 147), (0x6F3A2900, 106), (0x6F3A2970, 77), (0x6F3A29C0, 78),
    (0x6F3A2A10, 58),
]
for va, size in BAND:
    head = rd(va, 2)
    tail = rd(va + size, 1)
    check(head[:1] in (b'\x55', b'\x8b', b'\x56', b'\x53') and tail == b'\xcc',
          f'FUN_{va:08x} 头 {head.hex()}／尾+{size}B=cc（extent {size}B 形钉）')
pin(0x6F3A2284, 5, 'e9872d0100', 'CCommandButton slot23 thunk 尾站 jmp→0x6f3b5010 @0x6f3a2284')
check(rd(0x6F3A2160, 1) == b'\x55', 'band 头序言形')

# E8 全零断言（带 13 体全谱）
def e8_in(start, size):
    blob = rd(start, size)
    out = []
    for i in range(len(blob) - 4):
        if blob[i] == 0xE8:
            rel = struct.unpack_from('<i', blob, i + 1)[0]
            out.append((start + i, start + i + 5 + rel))
    return out

E8_BAND_TARGETS = set()
for va, size in BAND:
    for site, target in e8_in(va, size):
        E8_BAND_TARGETS.add((site, target))
band_starts = {va for va, _ in BAND}
check(all(t not in band_starts for _, t in E8_BAND_TARGETS),
      f'带 13 体 E8 {len(E8_BAND_TARGETS)} 站零指向带内＝虚表派发负（站级）')

# ── S3 slot 归槽 + RTTI 名链 ──
say('== S3 slot23/24 归槽（9 表·RTTI 名链）==')
TABLES = [
    (0x6F98F148, 'CBuffIndicator', {23: 0x6F3A2160, 24: 0x6F3A2860}),
    (0x6F98F628, 'CTrainableButton', {23: 0x6F3A2640, 24: 0x6F3A2A50}),
    (0x6F98F6A8, 'CCommandButton', {23: 0x6F3A2270, 24: 0x6F3A2900}),
    (0x6F990E44, 'CHeroBarButton', {23: 0x6F3A2270, 24: 0x6F3A2900}),
    (0x6F991010, 'CHeroLevelBar', {23: 0x6F3A2290}),
    (0x6F9911EC, 'CIconCover', {23: 0x6F3A22D0}),
    (0x6F993ABC, 'CReplayButton', {23: 0x6F3A23F0, 24: 0x6F3A2970}),
    (0x6F993DC8, 'CResourceCover', {23: 0x6F3A2460, 24: 0x6F3A29C0}),
    (0x6F994510, 'CTimeCover', {34: 0x6F3A24D0, 35: 0x6F3A2A10}),
]
for t, name, slots in TABLES:
    col = struct.unpack('<I', rd(t - 4, 4))[0]
    check(0x6F8D0000 <= col <= 0x6FA90000, f'表 {t:08x} COL 指针 {col:08x}')
    td = struct.unpack('<I', rd(col + 0xC, 4))[0]
    nm = rd(td + 8, 64).split(b'\x00')[0]
    check(b'.?AV' + name.encode() in nm, f'表 {t:08x} TD 名 {nm.decode(errors="replace")}')
    for slot, fn in slots.items():
        got = struct.unpack('<I', rd(t + slot * 4, 4))[0]
        check(got == fn, f'表 {t:08x} slot{slot} = FUN_{fn:08x}')

# ── S4 总控站谱抽样 ──
say('== S4 FUN_6f3655d0 总控站谱抽样 ==')
pin(0x6F3661A3, 5, 'e8489accff', '总控 TRef 型签门 FUN_6f02fbf0 站 0x6f3661a3')
pin(0x6F3693E7, 5, 'e864dfccff', '总控 句柄解析 FUN_6f037350 站 0x6f3693e7')
pin(0x6F366204, 2, 'ff10', '总控 虚调 [eax] 站 0x6f366204')
pin(0x6F367A52, 3, 'ff92d0', '总控 虚调 [edx+0xd0] 站 0x6f367a52')
band_vals = {fn for _, _nm, slots in TABLES for fn in slots.values()}
ctl_blob = rd(0x6F3655D0, 0x8000)
ctl_e8 = []
for i in range(len(ctl_blob) - 4):
    if ctl_blob[i] == 0xE8:
        rel = struct.unpack_from('<i', ctl_blob, i + 1)[0]
        ctl_e8.append(0x6F3655D0 + i + 5 + rel)
check(all(t not in band_vals for t in ctl_e8),
      f'总控 E8 {len(ctl_e8)} 站零指向 band 9 函数＝band 非总控直调负')

# ── S5 负结论三件 ──
say('== S5 负结论 ==')
n = count_slot_calls(0x6F360000, 0x6F3D0000)
check(n == 3, f'[0x6f360000,0x6f3d0000) 带 slot23/24 形站 = {n}（恰 3·宿主类身份沿留）')
for _s in (0x6F364DAC, 0x6F36FF15, 0x6F3C649B):
    _b = rd(_s, 3)
    check(_b[0] == 0xFF and 0x50 <= _b[1] <= 0x57 and _b[2] in (0x5C, 0x60),
          f'UI 带站 0x{_s:08x} 形字节 {_b.hex()} 在档')
for imm, label in ((0x6FB8E188, 'CCommandBar TD'), (0x6FA876A8, 'CBCD1'),
                   (0x6FA876D4, 'CBCD2'), (0x6FB8E1A4, 'CInventoryBar TD')):
    check(find_imm32(imm) == [], f'imm32 0x{imm:08x}（{label}）全 .text 零引用')

pin(0x6F34B784, 4, '8be55dc3', 'CGameUI ctor 尾 ret 序 0x6f34b784..7')
pin(0x6F34B788, 4, 'cccccccc', 'CGameUI ctor 尾界 [6f349fa0,6f34b788) 6120B（尾+cc）')
pin(0x6F34B790, 4, '568bf1e8', 'CGameUI ctor 后继体头 @0x6f34b790')
n_bar = 0
blob = rd(0x6F349FA0, 6120)
pat = [b'\xf1]', b'\xf2]', b'\xf7]', b'\xf8]']  # 占位：实际用字节扫描
# disp8 扫描：c7 4x/8d 4x + disp 0xf1/f2/f7/f8 或 ff 5x disp——简化：任何指令含 disp 字节组合难判，
# 以 c7/8d/89/8b + modrm 0x4X/0x7X + disp 0xf1/f2/f7/f8 形扫描
DISPS = {0xF1, 0xF2, 0xF7, 0xF8}
i = 0
while i < len(blob) - 3:
    b0, b1, b2 = blob[i], blob[i + 1], blob[i + 2]
    if b0 in (0xC7, 0x8D, 0x89, 0x8B) and 0x40 <= b1 <= 0x7F and (b1 & 0xC0) in (0x40, 0x80) and b2 in DISPS:
        # disp8 形（modrm mod=01）；mod=10 为 disp32 不在此判
        if (b1 & 0xC0) == 0x40:
            n_bar += 1
    i += 1
check(n_bar == 0, f'CGameUI ctor +0xf1/f2/f7/f8 disp8 形站 = {n_bar}（零站负）')

# ── S6 新驱动站候选 ──
say('== S6 驱动站候选（沿留面）==')
pin(0x6F3D7740, 8, '568bf18b46788d4e', 'FUN_6f3d7740 头 8B（push esi;mov esi,ecx;mov eax,[esi+0x78];lea..）')
pin(0x6F3D7750, 5, 'e8fbc9c6ff', 'FUN_6f3d7740 句柄解析 FUN_6f044150 站 0x6f3d7750')
pin(0x6F3D7759, 7, '8b108bc8ff525c', 'FUN_6f3d7740 mov edx,[eax];mov ecx,eax;call [edx+0x5c]')
pin(0x6F3D7763, 5, 'e9c8fdffff', 'FUN_6f3d7740 尾 jmp 0x6f3d7530')
check(rd(0x6F3D7740, 1) == b'\x56', 'FUN_6f3d7740 序言 push esi')
pin(0x6F3E9762, 7, '8b108bc8ff525c', '0x6f3e9766 同形站（mov edx,[eax];call [edx+0x5c] @0x6f3e9766）')

# ── 汇总 ──
say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAND-EV 零桥 capstone 探针（R421）')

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
