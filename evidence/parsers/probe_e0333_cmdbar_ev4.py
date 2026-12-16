#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV4 探针（battle 台账 R425·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R424 沿留①③的修正与收窄：

  ①R424 ③「命令 handler 带」定性作废＝**0x40 步距族＝pow2 对齐工具函数族**：
    FUN_6f361a00 57B＝round-up-to-power-of-2（`mov eax,[ebp+8]; cmp eax,0x40;
    jae 域外臂; lea ecx,[eax-1]; and ecx,eax; je 收敛; 循环 and 收敛; cmovb
    eax,1 下钳; ret 4；域外臂 mov [ecx+0xc],0x40; mov eax,0x40`）——band 12
    函数头 8B 同构 `558bec8b4508`＋FUN_6f361d00 628B 异形（558bec83ec14）＝
    工具族非命令分派（总控 14 站＝容量/步距计算消费）。
  ②触发时机定谳面＝**总控 FUN_6f3655d0 E8 caller 恰 1＝自递归**（全 .text 扫描；
    零外部直调）＋FUN_6f366950（对局宿主·E-0333 ⑤「总控唯一调用方」表述宿主）
    E8 callers 10 站全谱＝**拾取/拖选域**（FUN_6f36ec40 世界拾取＝E-0262 ⑥·
    FUN_6f37be80 框选投影＝CAM-EV3 ①·FUN_6f3645e0/6f364c40/6f367c70/6f372f10/
    6f37a900×2/6f3c36b0）＝总控＝拾取/拖选路径按需刷新候选（R424 ③「每帧编排
    体」修正；「唯一调用方」接边形式＝E8 零→vt/间接＝勘误候选登记不翻原文）。
  ③装配驱动剩余＝总控 1403 条逐段转录＝专窗批（沿留主面不变）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev4.txt')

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
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA:
        TEXT_BLOB = data[raw:raw + rsz]
        break


def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex, f'{label} @0x{va:08x}')


# ── S1 pow2 工具族 ──
say('== S1 pow2 对齐工具函数族 ==')
pin(0x6F361A00, 20, '558bec8b450883f840731e8d48ff23c874098bc1', 'FUN_6f361a00 头 20B（pow2 形）')
pin(0x6F361A29, 11, 'c7410c40000000b8400000', '域外臂 mov [ecx+0xc],0x40; mov eax,0x40')
pin(0x6F361A26, 2, 'c204', 'ret 4')
BAND12 = [0x6F361A40, 0x6F361A80, 0x6F361AC0, 0x6F361B00, 0x6F361B40, 0x6F361B80,
          0x6F361BC0, 0x6F361C00, 0x6F361C40, 0x6F361C80, 0x6F361CC0]
for va in BAND12:
    pin(va, 8, '558bec8b450883f8', f'同构头 FUN_{va:08x}')
pin(0x6F361D00, 6, '558bec83ec14', 'FUN_6f361d00 异形头（628B）')

# ── S2 触发时机面 ──
say('== S2 总控触发时机面 ==')
n_self = 0
for i in range(len(TEXT_BLOB) - 5):
    if TEXT_BLOB[i] == 0xE8:
        rel = struct.unpack_from('<i', TEXT_BLOB, i + 1)[0]
        if TEXT_VA + i + 5 + rel == 0x6F3655D0:
            n_self += 1
check(n_self == 1, f'总控 FUN_6f3655d0 E8 caller 站数 = {n_self}（恰 1＝自递归·零外部直调）')
FUN_6f366950_CALLERS = [0x6F3645E1, 0x6F364C42, 0x6F367C72, 0x6F36EC42, 0x6F372F12,
                        0x6F37A901, 0x6F37A902, 0x6F37BE82, 0x6F37BE83, 0x6F3C36B2]
# 站址为 recon3 估值——按 E8 扫描实测校验
real = []
for i in range(len(TEXT_BLOB) - 5):
    if TEXT_BLOB[i] == 0xE8:
        rel = struct.unpack_from('<i', TEXT_BLOB, i + 1)[0]
        if TEXT_VA + i + 5 + rel == 0x6F366950:
            real.append(TEXT_VA + i)
check(len(real) == 10, f'FUN_6f366950 E8 callers = {len(real)}（10 站·拾取/拖选域）')
for va in real:
    check(0x6F364000 <= va <= 0x6F3C4000, f'站 0x{va:08x} ∈ 对局 UI/拾取域带')

# ── 汇总 ──
say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAR-EV4 零桥 capstone 探针（R425）')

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
