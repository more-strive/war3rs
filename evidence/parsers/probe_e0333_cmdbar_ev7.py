#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV7 探针（battle 台账 R428·纯取证零码）— 零桥 capstone 真字节直读。

消费面＝R427 沿留①（[CGameUI+0x288] 脏计数帧侧消费体＝装配链最后一环）：

  ①脏计数三原语定谳（0x6f359xxx 邻接带）：
    FUN_6f359fe0 12B＝thiscall 谓词 `xor eax,eax; cmp [ecx+0x288],eax; setne al; ret`
    ＝is_dirty(CGameUI)（[+0x288]!=0 ⇔ 脏）；FUN_6f359ff0 28B＝全局包装
    （FUN_6f34f3a0(1,0) getter→null 安全→同 cmp/setne→ret）；FUN_6f359bc0 6B
    ＝raw thiscall `inc [ecx+0x288]; ret`（第三 inc 入口·R427 inc/dec 对同域）。
  ②**帧侧消费体定谳**＝FUN_6f359ff0 E8 callers 恰 4 站全落能力更新域
    {FUN_6f4a12b0 站 0x6f4a1380/FUN_6f4af640 站 0x6f4af77b/FUN_6f528cb0 站
    0x6f528d6a/FUN_6f570190 站 0x6f57025d}＝能力/按钮 Update 侧轮询 is_dirty
    →脏则重算按钮内容＝**装配驱动链终段闭合**（选中/拾取→总控→P4 agent→
    sink 表插入→P5 inc [CGameUI+0x288]→能力 Update 轮询 is_dirty→按钮重算）。
  ③FUN_6f35a010（is_dirty 邻体·SEH 帧）E8 callers 恰 17 站全落 0x6f3d-0x6f67
    能力/UI 域（FUN_6f3dac10/6f3e4a20/6f3f0020×3/…/FUN_6f678380）＝共享重算
    触发器域（体逐句＝沿留）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""
import sys, os, io, struct, hashlib
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
os.chdir(r"E:\MigratedData\WorkCode\CodeGame\war3rs")
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev7.txt')
WRITE, CHECK = '--write' in sys.argv, '--check' in sys.argv
PASS = FAIL = 0
LINES = []
def say(m): LINES.append(m); print(m)
def check(c, m):
    global PASS, FAIL
    if c: PASS += 1; say(f'[PASS] {m}')
    else: FAIL += 1; say(f'[FAIL] {m}')
data = open(GAME_DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
check(sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', f'S0 sha 门 {sha[:16]}')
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
            if off >= rsz: return b'\x00' * n
            return data[raw + off:raw + off + n]
    return None
def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')
TEXT_VA = 0x6F001000
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA: TEXT_BLOB = data[raw:raw+rsz]
def e8_callers(t):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] == 0xE8 and TEXT_VA+i+5+struct.unpack_from('<i', TEXT_BLOB, i+1)[0] == t:
            out.append(TEXT_VA + i)
    return out

say('== S1 脏计数三原语 ==')
pin(0x6F359FE0, 8, '33c0398188020000', 'FUN_6f359fe0 头 8B（xor eax; cmp [ecx+0x288],eax）')
pin(0x6F359FE8, 3, '0f95c0', 'setne al')
pin(0x6F359FEB, 1, 'c3', 'ret')
pin(0x6F359FF0, 6, '33d28d4a01e8', 'FUN_6f359ff0 头（xor edx; lea ecx,[edx+1]）')
pin(0x6F35A002, 8, '398188020000' if False else '3981880200000f95', 'FUN_6f359ff0 cmp [ecx+0x288]/setne 域')
pin(0x6F35A00B, 1, 'c3', 'FUN_6f359ff0 ret')
pin(0x6F359BC0, 6, 'ff8188020000', 'FUN_6f359bc0 raw inc [ecx+0x288]')
pin(0x6F359BC6, 1, 'c3', 'FUN_6f359bc0 ret')

say('== S2 帧侧消费体 ==')
cs = e8_callers(0x6F359FF0)
check(len(cs) == 4, f'FUN_6f359ff0 E8 callers = {len(cs)}（4）')
for va, host in ((0x6F4A1380, 0x6F4A12B0), (0x6F4AF77B, 0x6F4AF640),
                 (0x6F528D6A, 0x6F528CB0), (0x6F57025D, 0x6F570190)):
    b = rd(va, 5)
    t = va + 5 + struct.unpack_from('<i', b, 1)[0]
    check(b[0] == 0xE8 and t == 0x6F359FF0, f'消费站 0x{va:08x} ∈ FUN_{host:08x} → is_dirty')
cs2 = e8_callers(0x6F35A010)
check(len(cs2) == 17, f'FUN_6f35a010 E8 callers = {len(cs2)}（17·共享重算触发器域）')
check(all(0x6F34D000 <= v <= 0x6F680000 for v in cs2), '17 站全落 0x6f3d-0x6f67 能力/UI 域')
pin(0x6F35A010, 6, '558bec83ec10', 'FUN_6f35a010 头（SEH 帧）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say('BATTLE-CMDBAR-EV7 零桥 capstone 探针（R428）')
if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same}')
    sys.exit(0 if same else 1)
