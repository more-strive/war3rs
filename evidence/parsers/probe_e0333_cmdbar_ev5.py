#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV5 探针（battle 台账 R426·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（--write 双跑同哈希）。

消费面＝R425 沿留①（总控 1403 条逐段·第一刀＝分相位骨架＋P4 段转录）：

  ①总控 FUN_6f3655d0 体界定谳＝[0x6f3655d0,0x6f366a54) 5252B/1403 条（int3 封）。
  ②分相位骨架（call 站全谱 100 站聚类七相位）：
    P1 头段 [55d0,b7b)：FUN_6f1c3330（玩家槽访问器·E-0209 join）站 0x6f365614→
    FUN_6f2725e0→{FUN_6f35e510,FUN_6f0caea0,FUN_6f77121f}×3 三连块→
    FUN_6f770280→sqrt FUN_6f771f7a 0x6f3658df→FUN_6f76d940→地形采样
    FUN_6f76fab0 站 0x6f365a97（CAM-EV3 ⑤ 采样器 join）。
    P2 [b7b,f45)：{FUN_6f0cacd0,FUN_6f36a930,FUN_6f0caea0,FUN_6f362680,
    FUN_6f185a60,FUN_6f185bd0,FUN_6f0cac40}×3 块。
    P3 [f45,616a)：{FUN_6f35e570,FUN_6f364ef0,FUN_6f77121f}×4 四连块。
    P4 [616a,6440)＝unit/ability 域段＝**引用计数 agent 获取×3＋全局 UI 状态
    槽写入**：FUN_6f214d20→[esp+0x30] 对象→call [vt+0x1c] getter→
    FUN_6f02fbf0 型签门×4（站 0x6f3661a3/234/2d4/…）→命中 esi=obj+[obj+4]++
    →FUN_6f363400(sink,24B 栈结构 [esp+0x1c..0x44])＝**全局 UI 状态槽写入**
    （sink 全局 0x6fbe64fc 站 0x6f3661d1/0x6fbe64dc 站 0x6f366286）→
    dec [obj+4]→call [vt] release；FUN_6f6bd090/6f634dd0 getter；gs 链
    [0x6fbe4238]→[gs+0x34]→test byte [+0x24],1 雾旗读站 0x6f366262..6e；
    FUN_6f30e9a0 门。
    P5 [6440,659)：{FUN_6f359d40,FUN_6f276xxx,FUN_6f358930}×4 四面板块。
    P6 [659,764)：FUN_6f362790→{FUN_6f36a9a0,FUN_6f364ef0}×4。
    P7 [764,a54)：FUN_6f76e630→FUN_6f34f3a0（CGameUI getter）0x6f366989→
    FUN_6f0e2df0→FUN_6f350a70→FUN_6f0a19d0→**自递归站 0x6f366a3d**。
  ③自递归定谳＝站 0x6f366a3d（E8→0x6f3655d0）＝R425「E8 caller 恰 1」站址钉。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys, os, io, struct, hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
os.chdir(r"E:\MigratedData\WorkCode\CodeGame\war3rs")
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev5.txt')
WRITE = '--write' in sys.argv
CHECK = '--check' in sys.argv
PASS = FAIL = 0
LINES = []

def say(m):
    LINES.append(m); print(m)

def check(c, m):
    global PASS, FAIL
    if c: PASS += 1; say(f'[PASS] {m}')
    else: FAIL += 1; say(f'[FAIL] {m}')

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
            if off >= rsz: return b'\x00' * n
            return data[raw + off:raw + off + n]
    return None

def pin(va, n, expect, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect, f'{label} @0x{va:08x}')

def call_target(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]

def call_pin(va, t, label):
    b = rd(va, 5)
    check(b[0] == 0xE8 and call_target(va) == t, f'{label} @0x{va:08x} -> 0x{call_target(va):08x}')

say('== S1 体界与相位锚 ==')
pin(0x6F366A46, 4, '5dc21400', '体尾 pop ebp; ret 0x14（栈参 20B=5 栈参定谳）')
check(rd(0x6F366A54, 1) == b'\xcc', '体界尾 0x6f366a54=cc（5252B/1403 条封）')
call_pin(0x6F365614, 0x6F1C3330, 'P1 玩家槽访问器 FUN_6f1c3330')
call_pin(0x6F3658DF, 0x6F771F7A, 'P1 sqrt FUN_6f771f7a')
call_pin(0x6F365A97, 0x6F76FAB0, 'P1 地形采样 FUN_6f76fab0（CAM-EV3 ⑤ join）')

say('== S2 P4 unit/ability 段 ==')
call_pin(0x6F36618B, 0x6F214D20, 'P4 agent getter1 FUN_6f214d20')
pin(0x6F36619A, 5, '8b521cffd2', 'P4 mov edx,[edx+0x1c]; call edx getter（站1）')
call_pin(0x6F3661A3, 0x6F02FBF0, 'P4 型签门 站1')
pin(0x6F3661D1, 5, 'b9fc64be6f', 'P4 sink1 mov ecx,0x6fbe64fc')
call_pin(0x6F3661E7, 0x6F363400, 'P4 状态槽写入 FUN_6f363400（sink1）')
call_pin(0x6F36621C, 0x6F6BD090, 'P4 getter2 FUN_6f6bd090')
pin(0x6F366286, 5, 'b9dc64be6f', 'P4 sink2 mov ecx,0x6fbe64dc')
call_pin(0x6F36629C, 0x6F363400, 'P4 状态槽写入 FUN_6f363400（sink2）')
call_pin(0x6F3662BC, 0x6F634DD0, 'P4 getter3 FUN_6f634dd0')
call_pin(0x6F366259, 0x6F30E9A0, 'P4 UI 门 FUN_6f30e9a0')
pin(0x6F366262, 5, 'a13842be6f', 'P4 gs 链 mov eax,[0x6fbe4238]')
pin(0x6F366267, 7, '8b4034f6402401', 'P4 mov eax,[eax+0x34]; test byte [eax+0x24],1')
pin(0x6F366204, 2, 'ff10', 'P4 release call [vt] 站')

say('== S3 P7 尾段与自递归 ==')
call_pin(0x6F366989, 0x6F34F3A0, 'P7 CGameUI getter')
call_pin(0x6F366A3D, 0x6F3655D0, '自递归站 0x6f366a3d（R425 恰 1 站址钉）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAR-EV5 零桥 capstone 探针（R426）')

if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE {SUMMARY_PATH} sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same} sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
    sys.exit(0 if same else 1)
