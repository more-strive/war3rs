#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-CMDBAR-EV6 探针（battle 台账 R427·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（--write 双跑同哈希）。

消费面＝R426 沿留①②（P4 sink 体/FUN_6f363400＋P5 四面板）：

  ①FUN_6f363400（139B）＝**有序状态表插入定谳**：FUN_6f364ef0(0,1) 容量保证
    （count [this+0x1c]+delta>[this+0x18] 容量→经 [this+0x14] 重分配）→
    count-1>1 时二分查找环（FUN_6f364f80 比较器·条目 24B 步距·基 [this+0xc]·
    edi 折半 [esi+esi*2]*8 寻址）→命中条目 24B 后移（movdqu×2）→尾段新条目
    写入 [base+24*idx]（源 [ebp+8..0x20]＝**栈参 24B 即条目本体**）→
    **ret 0x18（callee 清 24B）**。sink 全局对象布局＝{+0xc 条目基/+0x14
    重分配锚/+0x18 容量/+0x1c 计数}。
  ②sink 引用站谱：0x6fbe64fc 恰 10 站（8∈总控＋FUN_6f8db570 析构桩域＋
    0x6f947b90 thunk）；0x6fbe64dc 恰 12 站（9∈总控＋FUN_6f8db570＋
    0x6f947bb0）——读写全落总控/析构带＝全局 UI 状态表对象定谳。
  ③**FUN_6f8db570＝sink 族析构薄桩带**（0x6f8db5xx 多桩：清 0x6fbe644c 旗位
    &~2/&~4/&~0x40 各桩＋`mov ecx,0x6fbe642c/0x6fbe6450/0x6fbe6470; jmp
    FUN_6f35fd80`＝sink 族成员析构委托）——sink 族＝{0x6fbe642c..0x6fbe64fc}
    连续对象带（E-0333 EV6 ③「0x6fbe644c/642c/6450/6470 惰建缓冲」join）。
  ④P5 定谳＝**[CGameUI+0x288] 面板脏计数 inc/dec 对**：FUN_6f359d40 20B
    （`xor edx,edx; xor ecx,ecx; call FUN_6f34f3a0; test; je; inc [eax+0x288];
    ret`）与 FUN_6f358930 20B（同形 dec）＝四面板块各配 inc+dec＋域函数
    FUN_6f2762b0/6f2760d0/6f276210/6f276170（146-152B·SEH 0x6f8cd6xx 断言带）
    ——总控 P5＝四面板块（域函数体逐句＝沿留）。
  ⑤装配驱动链闭合候选：选中/拾取→总控→P4 agent 获取→FUN_6f363400 sink 表
    插入→P5 [CGameUI+0x288] 脏计数→UI 帧消费（InfoPanel/CommandBar 重算）
    ＝R411 未决⑤ 主问的驱动链形（帧侧消费体＝沿留）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys, os, io, struct, hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
os.chdir(r"E:\MigratedData\WorkCode\CodeGame\war3rs")
GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'e0333-cmdbar-ev6.txt')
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

TEXT_VA = 0x6F001000
for sva, vsz, raw, rsz in secs:
    if sva == TEXT_VA:
        TEXT_BLOB = data[raw:raw + rsz]; break

say('== S1 FUN_6f363400 有序表插入 ==')
pin(0x6F363400, 10, '558bec51576a016a0089', 'FUN_6f363400 头 10B（push edi;push 1;push 0; mov [ebp-4],ecx）')
call_pin(0x6F36340C, 0x6F364EF0, '容量保证 FUN_6f364ef0(0,1)')
pin(0x6F363414, 8, '8b781c4f83ff01', '计数读 [eax+0x1c] 7B 前缀（mov edi,[eax+0x1c]; dec edi; cmp 1）') if False else pin(0x6F363414, 8, '8b781c4f83ff0176', '计数读 [eax+0x1c]; dec edi; cmp edi,1; jbe（8B 全形）')
pin(0x6F363432, 5, 'e8491b0000', '二分比较器 FUN_6f364f80 站')
pin(0x6F363446, 8, 'f30f6f0419f30f7f', '条目 24B 后移 movdqu 对（源 [ecx+ebx]/目 [ecx+eax*8]）')
pin(0x6F363488, 3, 'c21800', '尾 ret 0x18（callee 清 24B＝条目栈参定谳）')

say('== S2 FUN_6f364ef0 容量体 ==')
pin(0x6F364EF0, 10, '558bec56578b7d0c8bf1', '容量体头 10B（delta=[ebp+0xc]; this=esi）')
pin(0x6F364F0E, 3, '8d0439', 'lea eax,[ecx+edi]＝count+delta')
pin(0x6F364F11, 2, '3bc2', 'cmp eax,edx（容量门）')
pin(0x6F364F04, 2, 'c208', '零 delta 早退 ret 8')

say('== S3 sink 引用站谱 ==')
def imm_sites(g):
    needle = struct.pack('<I', g)
    out = []
    j = TEXT_BLOB.find(needle)
    while j >= 0:
        out.append(TEXT_VA + j)
        j = TEXT_BLOB.find(needle, j + 1)
    return out
s1 = imm_sites(0x6FBE64FC)
s2 = imm_sites(0x6FBE64DC)
check(len(s1) == 10, f'sink 0x6fbe64fc .text 站数 = {len(s1)}（10）')
check(len(s2) == 12, f'sink 0x6fbe64dc .text 站数 = {len(s2)}（12）')
n_ctl = sum(1 for v in s1 + s2 if 0x6F3655D0 <= v < 0x6F366A54)
n_stub = sum(1 for v in s1 + s2 if 0x6F8DB570 <= v < 0x6F8DB640 or 0x6F947B90 <= v < 0x6F947BC0)
check(n_ctl == 16, f'站落总控体内 = {n_ctl}（16）')
check(n_stub == 6, f'站落析构桩/thunk 带 = {n_stub}（6）')

say('== S4 FUN_6f8db570 析构薄桩带 ==')
pin(0x6F8DB570, 4, 'a14c64be', '桩1 mov eax,[0x6fbe644c]')
pin(0x6F8DB578, 6, 'a34c64be6fc3', '桩1 写回 [0x6fbe644c]; ret')
pin(0x6F8DB57E, 5, 'b92c64be6f', '桩2 mov ecx,0x6fbe642c（sink 族成员）')
pin(0x6F8DB583, 5, 'e9f847a8ff', '桩2 jmp 尾桩（0x6f8db580+5+rel→realloc 面）')
pin(0x6F8DB5AE, 5, 'b97064be6f', '桩3 mov ecx,0x6fbe6470')
pin(0x6F8DB5B3, 5, 'e9c847a8ff', '桩3 jmp 尾桩（同形）')

say('== S5 P5 脏计数对 ==')
pin(0x6F359D40, 20, '33d233c9e85756ffff85c07406ff8088020000c3', 'FUN_6f359d40 全 20B（inc 对全形）')
call_pin(0x6F359D44, 0x6F34F3A0, 'inc 对 CGameUI getter')
pin(0x6F359D4D, 6, 'ff8088020000', 'inc [eax+0x288]')
pin(0x6F358930, 20, '33d233c9e8676affff85c07406ff8888020000c3', 'FUN_6f358930 全 20B（dec 对全形）')
pin(0x6F35893D, 6, 'ff88' + '88020000', 'dec [eax+0x288]')
for f, seh in ((0x6F2762B0, '08d68c6f'), (0x6F2760D0, '78d58c6f'),
               (0x6F276210, 'd8d58c6f'), (0x6F276170, 'a8d58c6f')):
    pin(f, 10, '558bec6aff68' + seh, f'P5 域函数 FUN_{f:08x} 头 10B（SEH 0x6f8cd5xx 各异）')

say('')
say(f'SUMMARY PASS={PASS} FAIL={FAIL} TOTAL={PASS+FAIL}')
say(f'Game.dll sha256={sha}')
say('BATTLE-CMDBAR-EV6 零桥 capstone 探针（R427）')

if WRITE:
    os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
    open(SUMMARY_PATH, 'wb').write(('\n'.join(LINES) + '\n').encode('utf-8'))
    print(f'WRITE {SUMMARY_PATH} sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
elif CHECK:
    same = ('\n'.join(LINES) + '\n').encode('utf-8') == open(SUMMARY_PATH, 'rb').read()
    print(f'CHECK same={same} sha256={hashlib.sha256(open(SUMMARY_PATH,"rb").read()).hexdigest()}')
    sys.exit(0 if same else 1)
