#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV3 探针（battle 台账 R424·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝R423 沿留①（装配链终裁·锚面推进）：

  ①CCommandBar ctor FUN_6f37fc80 全形（396B）＝基构造 FUN_6f0ba4d0(parent)→
    vt 装载站 0x6f37fcc3（mov [ebx],0x6f990030）→子对象 ctor FUN_6f37e2d0
    ([this+0x160])/FUN_6f37e350([this+0x188])→[+0x1b0]=1→锚面族
    FUN_6f0bd960(0x3e32b021)/FUN_6f0bd7c0(0x3e041894)/FUN_6f0bd8a0(8,parent,8,
    0xbbf1a9fc,0x3b03126f,1)→**12 格循环（esi 0..3×edi 0..2＝4×3 十二键）**：
    alloc 0x1b8（tag=0x6f9900a0＝PDB 串地址）站 0x6f37fd83→CCommandButton ctor
    FUN_6f37fe10 站 0x6f37fd9b→[btn+0x90]=0→call [btn vt+0x64]→FUN_6f0ba730
    (1,parent,edi,1) 挂父→循环界 cmp edi,3/cmp esi,4→尾 FUN_6f30e9a0()==0 门→
    FUN_6f090a60(名串 0x6f98b7fc) 惰建代理→[this+0x15c]。
  ②CCommandButton ctor＝FUN_6f37fe10（vt 装载站 0x6f37fe4c＝mov [esi],0x6f98f6a8；
    基 ctor FUN_6f383ea0(bar) 站 0x6f37fe3c→[+0x188/+0x18c/+0x190]=0/
    +0x1a4=1.0f/+0x1b4=0）＝**0x1b8 格对象＝CCommandButton 实例定谳**
    （R421 helper「[button+0x190] 域」结构对合；上轮 imm32 扫假零＝变量遮蔽 bug）。
  ③总控 FUN_6f3655d0 E8 域目标谱＝**0x6f361a00..0x6f361d00 每 0x40 步距命令
    handler 带**（14+ 函数·各 1-4 站）＋FUN_6f34f3a0（CGameUI getter）×14＋
    相机 eye/target getter FUN_6f343150/6f3431c0＝总控＝每帧选择面板/命令卡
    编排（1403 条逐段转录＝沿留·本窗钉带谱）。
  ④FUN_6f364d50 123B（拾取形·E8 零＝vt 承载）：FUN_6f03ea40([edi+0x30],out)→
    sar÷2×2→FUN_6f6bd490→[esi+0x178]→FUN_6f1bff40 四出参→test ax→
    jne FUN_6f6bdba0(eax)/else call [eax+0x5c]（slot23）。
  ⑤负：FUN_6f364d50 E8 callers=0；mov [reg+0x190],reg disp32 形全 .text=0
    （bar↔button 链接非直写形＝经 ctor/挂父链）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev3.txt')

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


def call_target(va):
    b = rd(va, 5)
    return va + 5 + struct.unpack_from('<i', b, 1)[0]


def call_pin(va, expect_target, label):
    b = rd(va, 5)
    check(b[0] == 0xE8 and call_target(va) == expect_target,
          f'{label} @0x{va:08x} -> 0x{call_target(va):08x}')


# ── S1 CCommandBar ctor 全形 ──
say('== S1 CCommandBar ctor FUN_6f37fc80 全形 ==')
pin(0x6F37FC80, 10, '558bec6aff68e3cf8d6f', 'ctor 头（SEH 0x6f8dcfe3）')
call_pin(0x6F37FCB1, 0x6F0BA4D0, '基构造 FUN_6f0ba4d0')
pin(0x6F37FCC3, 6, 'c7033000996f', 'vt 装载站 mov [ebx],0x6f990030')
call_pin(0x6F37FCD3, 0x6F37E2D0, '子对象 ctor FUN_6f37e2d0([this+0x160])')
call_pin(0x6F37FCDE, 0x6F37E350, '子对象 ctor FUN_6f37e350([this+0x188])')
pin(0x6F37FCE3, 10, 'c783b001000001000000', '[this+0x1b0]=1（10B 全形）')
pin(0x6F37FD29, 4, '21b0323e', '锚面族常数 0x3e32b021')
pin(0x6F37FD38, 4, '9418043e', '锚面族常数 0x3e041894')
pin(0x6F37FD4C, 4, '6f12033b', '锚面族常数 0x3b03126f')
call_pin(0x6F37FD5C, 0x6F0BD8A0, '锚面族 FUN_6f0bd8a0')
pin(0x6F37FD74, 5, '686c010000', '格分配行号 0x16c push')
pin(0x6F37FD79, 5, '68a000996f', '格分配 tag=0x6f9900a0（PDB 串地址）')
pin(0x6F37FD7E, 5, '68b8010000', '格分配 size 0x1b8 push（首参）')
call_pin(0x6F37FD83, 0x6F120628, '格分配器 0x6f120628')
call_pin(0x6F37FD9B, 0x6F37FE10, 'CCommandButton ctor 站')
pin(0x6F37FDAE, 10, 'c7869000000000000000', '[btn+0x90]=0（disp32 10B）')
call_pin(0x6F37FDC5, 0x6F0BA730, '挂父 FUN_6f0ba730')
pin(0x6F37FDCB, 3, '83ff03', '内环界 cmp edi,3')
pin(0x6F37FDD4, 3, '83fe04', '外环界 cmp esi,4')
call_pin(0x6F37FDD9, 0x6F30E9A0, '尾门 FUN_6f30e9a0')
pin(0x6F37FDE6, 5, 'b9fcb7986f', '惰建名串 0x6f98b7fc（mov ecx,imm）')
call_pin(0x6F37FDEB, 0x6F090A60, '惰建代理 FUN_6f090a60')
pin(0x6F37FE09, 3, 'c20400', 'ctor 尾 ret 4')

# ── S2 CCommandButton ctor ──
say('== S2 CCommandButton ctor FUN_6f37fe10 ==')
pin(0x6F37FE10, 10, '558bec6aff6819d08d6f', 'btn ctor 头 10B（SEH 0x6f8dd019）')
call_pin(0x6F37FE3C, 0x6F383EA0, '基构造 FUN_6f383ea0(bar)')
pin(0x6F37FE4C, 6, 'c706a8f6986f', 'vt 装载站 mov [esi],0x6f98f6a8')
pin(0x6F37FE52, 6, 'c78688010000', '[+0x188]=0')
pin(0x6F37FE66, 6, 'c78690010000', '[+0x190]=0')
pin(0x6F37FE70, 6, 'c786a4010000', '[+0x1a4] 域首')
pin(0x6F37FE76, 4, '0000803f', '[+0x1a4]=1.0f')

# ── S3 总控 handler 带 ──
say('== S3 总控 0x6f361a00..d00 命令 handler 带 ==')
BAND = [0x6F361A00, 0x6F361A40, 0x6F361A80, 0x6F361AC0, 0x6F361B00, 0x6F361B40,
        0x6F361B80, 0x6F361BC0, 0x6F361C00, 0x6F361C40, 0x6F361C80, 0x6F361CC0]
for va in BAND:
    head = rd(va, 2)
    nxt = rd(va + 0x40, 2)
    check(head[0] in (0x55, 0x8B, 0x56, 0x53) and nxt[0] in (0x55, 0x8B, 0x56, 0x53),
          f'带函数 FUN_{va:08x} 头 {head.hex()}/+0x40 {nxt.hex()}（0x40 步距带形）')
call_pin(0x6F36C3C8, 0x6F02A260, '总控→0x6f02a260（抽站）')
call_pin(0x6F366BAB, 0x6F02A2F0, '总控→0x6f02a2f0（抽站）')
call_pin(0x6F34ABFE, 0x6F37FC80, 'CGameUI ctor→CCommandBar ctor（R423 复钉）')

# ── S4 FUN_6f364d50 拾取形 ──
say('== S4 FUN_6f364d50 ==')
pin(0x6F364D50, 10, '558bec83ec1056578bf9', '头 10B')
call_pin(0x6F364D71, 0x6F03EA40, '容器查询 FUN_6f03ea40')
call_pin(0x6F364D9B, 0x6F1BFF40, '四出参 FUN_6f1bff40')
pin(0x6F364DAA, 5, '8b07ff505c', 'mov eax,[edi]; call [eax+0x5c]')
call_pin(0x6F364DBB, 0x6F6BDBA0, '命中支 FUN_6f6bdba0')

# ── S5 负结论 ──
say('== S5 负结论 ==')
def e8_callers(target):
    callers = []
    for i in range(len(TEXT_BLOB) - 5):
        if TEXT_BLOB[i] == 0xE8:
            rel = struct.unpack_from('<i', TEXT_BLOB, i + 1)[0]
            if TEXT_VA + i + 5 + rel == target:
                callers.append(TEXT_VA + i)
    return callers
check(len(e8_callers(0x6F364D50)) == 0, 'FUN_6f364d50 E8 callers=0（vt 承载）')
n190 = 0
for i in range(len(TEXT_BLOB) - 6):
    if (TEXT_BLOB[i] == 0x89 and 0x90 <= TEXT_BLOB[i+1] <= 0x97 and TEXT_BLOB[i+1] != 0x94
            and struct.unpack_from('<i', TEXT_BLOB, i + 2)[0] == 0x190):
        n190 += 1
check(n190 == 0, f'mov [reg+0x190],reg disp32 全 .text = {n190}（零＝链接非直写形）')

# ── 汇总 ──
say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAR-EV3 零桥 capstone 探针（R424）')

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
