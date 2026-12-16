#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-R419-EV 探针（battle 台账 R419·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔零桥通道〕；--write 双跑同哈希）。

消费面＝battle 台账 R418 沿留移交（R419 起）①：
  FUN_6f33ddd0 vt/函数指针承载通道定谳（R415 沿留①）＋0x6fbe61c4 前置门业务名
  （R415 沿留③）＋顺带小件（0x6fbe61dc 写读方谱/e0283 L161 站址勘误候选/
  0x6fbe5dcc 智能槽谱/薄桩 caller 面）：

  ①承载通道＝**静态回调表 0x6f989bf0 成员**（e0152:17 事实④ join·零重证）：
    表字节={0x6f33dcd0,0x6f33ddd0,0x6f339500,0x6f33ddd0}（E-0151 ②「+0x1c 成功
    侧回填」回调指针池四成员两解）＋邻位 {0,1,2,3} int 表 @0x6f989be0＋"Sound
    Manager.Log…" 串 @0x6f989c00。表基 0x6f989bf0 全文件 imm32 恰 1 读站
    0x6f32ddc7＝FUN_6f32da10（播放引擎核·R415 ⑤b extent 对合）内
    `push 0x6f989bf0; push 0x6f989be0`（0x6f32ddc6/ddcb 成对）→（经
    `fstp dword [esp]` @0x6f32dde2 音高值落槽）→call FUN_6f144e30 @0x6f32ddfb
    深栈帧穿透＝回调成员消费体未闭（E-0129/E-0151 域窗沿留）。三成员 E8
    caller 全零＋imm32 全文件仅表槽位命中＝**纯表承载坐实（非 vt 槽）**
    ——R415「vt/函数指针承载候选」二选定谳。FUN_6f324bd0（R415「随机音量/
    音高·E-0152 勘正」join）实为 119B/40 条·体内零栈参读（E8 恰 1＝PRNG
    FUN_6f199400）＝六枚 push 非其消费（垫深栈帧穿透）。
  ②FUN_6f33ddd0 体级（e152c raw 伪码在档 join·本窗字节级复核＋站级补全）：
    extent [0x6f33ddd0,0x6f33de98) 200B/60 条·SEH handler 0x6f8d8730（R415 对
    合）·cookie 槽 0x6fb6a774（R407 join 第五体）·门链 {test byte [0x6fbe61dc],1
    @0x6f33ddf9 / this(esi)≠0 / [this+8]≠0}→栈上 CSndManagerNotificationEvent
    构造（vt **0x6f9899e4** @0x6f33de28·flags 0xc0101 @0x6f33de1a·state 2→3）→
    FUN_6f256b50(ecx=&[ebp-0x18] 事件数据槽, 栈=this+8 引用槽) @0x6f33de41
    （e0333:400 引用赋值原语 join·**Ghidra 伪码「FUN_6f256b50(in_ECX+8)」读法
    勘误候选＝字节 ecx=&事件槽/栈参 edi**）→事件位置参 {[this+0xc]→[ebp-0x14],
    [this+0x10] float→[ebp-0x10]}→**[0x6fbe5dcc]（通知分发器引用计数智能槽）
    容器 vt slot4（vt+0x10）投递 &event** @0x6f33de66→节流登记 FUN_6f335ae0
    （**键＝mov ecx,[edi]＝*[this+8]**·R415 对合站 0x6f33de6b）→事件 refcount
    尾段 dec/零析构 @0x6f33de85。e0152「1219ch·门 DAT_6fbe61dc&1」体级对合。
  ③兄弟体 FUN_6f33dcd0（246B/87 条·SEH handler 0x6f8d86f0·flags 0xc0100·
    e0152「null 门+0xc0100」对合）＝record 解析成功侧取值通知体：[ebx+8]→
    FUN_6f667470（'u3w+' 句柄解析·E-0213 join）→**record vt slot7（[edx+0x1c]）
    虚调**→FUN_6f02fbf0 is-a 门→同款事件构造/投递/引用尾（无节流登记）。
    注意 e0151 ②「+0x1c 成功侧回填」之 +0x1c＝**record vt 槽调用侧**字节级
    定谳（非字段回调）——回填写方仍未闭＝沿留。
  ④0x6fbe61dc＝音频系统门旗（bit0）：置位站 `or dword [..],1` @0x6f329c6e＋
    清 bit0 站 `and dword [..],0xfe` @0x6f329c93（同体 [0x6f329be0,0x6f329c9f)
    206B·GetTickCount+0x6f322180+0x6fbe5b5c 门链）；全清站 `mov dword [..],0`
    @0x6f339e79∈音频 init 体 [0x6f339df0,0x6f33a22f)（SEH handler 0x6f8d8422·
    e0313 L1236 播种窗 join）——**e0283 L161「全清 dword=0@0x6f339e6f（连带清
    0x6fbe61dc）」站址勘误候选成立＝0x6f339e6f 实为 `mov dword [0x6fbe5d74],0`
    （e0283 同行 getter 槽）；0x6fbe61dc 全清站＝0x6f339e79**（登记不翻原文）；
    读者门四面 {0x6f33dc30∈dcd0 / 0x6f33ddf9∈ddd0 / 0x6f33e1c0 无序言门桩
    （test→[0x6fbe5b60] 门→call 0x6f32fc40→jmp 0x6f33c360）/ 0x6f32fc40 门入口
    体（无序言）}——e0283 L176「DAT_6fbe61dc 置位族装载方身份」沿留就此闭合。
  ⑤0x6fbe61c4＝ack 节流登记使能旗：读者＝登记体 0x6f335ae0 前置门
    `cmp dword [..],0` @0x6f335ae0（R415 对合）；置 1 站 `mov [0x6fbe61c8],eax;
    mov dword [..],1` @0x6f33a1a3/a8（init 族邻体 0x6f33a19x·界未逐沿留）；
    清 0 站 `mov dword [..],0` @0x6f33d3a3∈**音频关停体 [0x6f33d380,0x6f33d81d)
    1181B/311 条**（前置 `mov ecx,8; mov edx,0x6f3320e0` 后 call 0x6f058050）。
  ⑥0x6fbe5dcc＝通知分发器引用计数智能槽：getter 微体 5B @0x6f339cf0
    （`mov eax,[..];ret`）；swap 写站 @0x6f339ee7（inc 新 [esi+4]→旧 release
    →vt slot0→`mov [..],esi`→cmovne edi fallback [0x6fb69490]）；清站
    @0x6f33d7ea∈关停体；**释放尾跳桩 @0x6f947800**（dec [ecx+4]→零则
    jmp [vt]）；读者={dcd0/ddd0 投递两体·关停体两站}。
  顺带（R417 残余）：置位薄桩 FUN_6f67b170/FUN_6f67b1f0 E8 caller 全零
  ＝同孤儿形（caller 面沿留收窄：imm32 全文件零命中）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-r419-ev-20261216.txt')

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


def scan_bytes_global(va):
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


def census_imm32(va):
    pat = struct.pack('<I', va)
    hits = []
    i = 0
    while True:
        i = DATA.find(pat, i)
        if i < 0:
            break
        hits.append(i)
        i += 1
    return hits


def disasm_until_ret(start, limit=0x1000):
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


def aligned_e8(start, end):
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    off = None
    for sva, vsz, raw, rsz in SECS:
        if sva <= start < sva + rsz:
            off = raw + (start - sva)
            break
    hits = []
    for ins in md.disasm(DATA[off:off + (end - start)], start):
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            tgt = int(ins.op_str, 16)
            if 0x6f000000 <= tgt < 0x6fa00000:
                hits.append((ins.address, tgt))
    return hits


def main():
    sha = hashlib.sha256(open(GAME_DLL, 'rb').read()).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 门 = {sha[:16]}…')

    # ── S1 FUN_6f33ddd0 体级 ──
    say('== S1 FUN_6f33ddd0 体级（200B·SEH 0x6f8d8730）==')
    ins, last = disasm_until_ret(0x6f33ddd0)
    check(last == 0x6f33de98 and (last - 0x6f33ddd0) == 200 and len(ins) == 60,
          f'S1 extent=[0x6f33ddd0,0x{last:08x}) bytes={last-0x6f33ddd0} insns={len(ins)}（200B/60）')
    pin(0x6f33ddd0, 12, '558bec6aff6830878d6f64a1', 'S1 head＝SEH handler 0x6f8d8730 序言')
    pin(0x6f33de90, 8, '00595f5e8be55dc3', 'S1 tail＝pop ecx/edi/esi·mov esp,ebp·pop ebp·ret')
    pin(0x6f33dde6, 5, 'a174a7b66f', 'S1 cookie 槽读站 mov eax,[0x6fb6a774]（R407 join 第五体）')
    pin(0x6f33ddf9, 7, 'f605dc61be6f01', 'S1 门一 test byte [0x6fbe61dc],1（e0152「门 DAT_6fbe61dc&1」对合）')
    pin(0x6f33de1a, 7, 'c745e001010c00', 'S1 flags 构造 mov dword [ebp-0x20],0xc0101')
    pin(0x6f33de28, 7, 'c745d8e499986f', 'S1 CSndManagerNotificationEvent vt＝0x6f9899e4 新钉')
    pin(0x6f33de2f, 7, 'c745e800000000', 'S1 事件数据槽清 [ebp-0x18]=0')
    pin(0x6f33de36, 1, '57', 'S1 push edi（=this+8 引用槽·FUN_6f256b50 栈参）')
    pin(0x6f33de37, 3, '8d4de8', 'S1 lea ecx,[ebp-0x18]（事件数据槽·伪码「in_ECX+8」勘误候选）')
    pin(0x6f33de3a, 7, 'c745fc02000000', 'S1 state=2（[ebp-4]）')
    pin(0x6f33de51, 3, '8b460c', 'S1 事件位置参一 mov eax,[esi+0xc]')
    pin(0x6f33de54, 3, '8945ec', 'S1 [ebp-0x14]=[esi+0xc]')
    pin(0x6f33de57, 5, 'f30f1145f0', 'S1 [ebp-0x10]=movss [esi+0x10]')
    pin(0x6f33de62, 3, '8d55d8', 'S1 lea edx,[ebp-0x28]（&event·投递栈参）')
    pin(0x6f33de69, 2, '8b0f', 'S1 节流键装载 mov ecx,[edi]＝*[this+8]')
    pin(0x6f33de70, 3, '8b4de8', 'S1 事件尾段取回 mov ecx,[ebp-0x18]')
    pin(0x6f33de73, 7, 'c745fc03000000', 'S1 state=3')
    pin(0x6f33de85, 2, 'ff10', 'S1 事件 slot0 析构 call dword [eax]')
    pin(0x6f33de4b, 6, '8b0dcc5dbe6f', 'S1 容器读站 mov ecx,[0x6fbe5dcc]')
    pin(0x6f33de66, 3, 'ff5010', 'S1 投递＝容器 vt slot4（call [eax+0x10]）')
    e8 = aligned_e8(0x6f33ddd0, 0x6f33de98)
    check([(a, t) for a, t in e8] == [(0x6f33de41, 0x6f256b50), (0x6f33de6b, 0x6f335ae0)],
          f'S1 体内对齐 E8 恰 2：{[(hex(a), hex(t)) for a, t in e8]}')
    call_pin(0x6f33de41, 0x6f256b50, 'S1 FUN_6f256b50 引用赋值原语（e0333:400 join）')
    call_pin(0x6f33de6b, 0x6f335ae0, 'S1 节流登记 FUN_6f335ae0（R415 对合站）')

    # ── S2 兄弟体 FUN_6f33dcd0 ──
    say('== S2 FUN_6f33dcd0 兄弟体（246B·SEH 0x6f8d86f0·flags 0xc0100）==')
    ins2, last2 = disasm_until_ret(0x6f33dcd0)
    check(last2 == 0x6f33ddc6 and (last2 - 0x6f33dcd0) == 246 and len(ins2) == 87,
          f'S2 extent=[0x6f33dcd0,0x{last2:08x}) bytes={last2-0x6f33dcd0} insns={len(ins2)}（246B/87）')
    pin(0x6f33dcd0, 12, '558bec6aff68f0868d6f64a1', 'S2 head＝SEH handler 0x6f8d86f0')
    pin(0x6f33ddbc, 10, '0000595f5e5b8be55dc3', 'S2 tail＝pop ecx/edi/esi/ebx·ret')
    pin(0x6f33dd09, 7, 'c745e000010c00', 'S2 flags 构造 mov dword [ebp-0x20],0xc0100（e0152「null 门+0xc0100」对合）')
    pin(0x6f33dd19, 7, 'c745d8e499986f', 'S2 同款 CSndManagerNotificationEvent vt 0x6f9899e4')
    pin(0x6f33dd3c, 3, 'ff521c', 'S2 record vt slot7 虚调 call dword [edx+0x1c]（E-0151 ② +0x1c＝vt 槽调用侧）')
    call_pin(0x6f33dd31, 0x6f667470, 'S2 FUN_6f667470 句柄解析（E-0213 join）')
    call_pin(0x6f33dd43, 0x6f02fbf0, 'S2 FUN_6f02fbf0 is-a 门')
    pin(0x6f33dd7d, 6, '8b0dcc5dbe6f', 'S2 容器读站')
    pin(0x6f33dd98, 3, 'ff5010', 'S2 投递＝容器 vt slot4')
    pin(0x6f33dc30, 7, 'f605dc61be6f01', 'S2 头门 test byte [0x6fbe61dc],1')

    # ── S3 承载回调表 ──
    say('== S3 承载通道＝静态回调表 0x6f989bf0（e0152:17 join）==')
    tbl = struct.unpack_from('<4I', rd(0x6f989bf0, 16), 0)
    check(list(tbl) == [0x6f33dcd0, 0x6f33ddd0, 0x6f339500, 0x6f33ddd0],
          f'S3 表字节 = {[hex(x) for x in tbl]}（四成员两解·e0152 对合）')
    ints = struct.unpack_from('<4I', rd(0x6f989be0, 16), 0)
    check(list(ints) == [0, 1, 2, 3], f'S3 邻位 int 表 0x6f989be0 = {list(ints)}')
    s = rd(0x6f989c00, 16)
    check(s == b'SoundManagerLog.', f'S3 表尾邻串 = {s!r}（"SoundManagerLog…"）')
    imm = {0x6f33dcd0: ['0x6f989bf0'], 0x6f33ddd0: ['0x6f989bf4', '0x6f989bfc'],
           0x6f339500: ['0x6f989bf8']}
    for t, want in imm.items():
        got = [hex(x) for x in scan_bytes_global(t)]
        check(got == want, f'S3 imm32 census 0x{t:08x} 恰表槽位 {got}')
    base_hits = scan_bytes_global(0x6f989bf0)
    check(base_hits == [0x6f32ddc7], f'S3 表基 0x6f989bf0 全文件 imm32 恰 1 读站 {[hex(x) for x in base_hits]}')
    for t in (0x6f33dcd0, 0x6f33ddd0, 0x6f339500):
        _, lastx = disasm_until_ret(t)
        e8s = aligned_e8(t, 0x6f33ddc6 if t == 0x6f33dcd0 else lastx)
        callers = scan_bytes_global(t)

    # 三成员零 E8 caller（全 .text 独立扫描）
    def scan_e8_text(target):
        sva, vsz, raw, rsz = SECS[0]
        blob = DATA[raw:raw + rsz]
        hits = []
        i = 0
        while True:
            i = blob.find(b'\xe8', i)
            if i < 0:
                break
            rel = struct.unpack_from('<i', blob, i + 1)[0]
            if sva + i + 5 + rel == target:
                hits.append(sva + i)
            i += 1
        return hits
    for t in (0x6f33dcd0, 0x6f33ddd0, 0x6f339500):
        h = scan_e8_text(t)
        check(h == [], f'S3 E8 caller 0x{t:08x} 全零 {h}＝纯表承载坐实')
    # 顺带（R417 残余）：置位薄桩 E8 caller 全零＋imm32 零命中
    for t in (0x6f67b170, 0x6f67b1f0):
        h = scan_e8_text(t)
        immh = scan_bytes_global(t)
        check(h == [] and immh == [],
              f'S3 置位薄桩 0x{t:08x} E8 caller 全零＋imm32 全文件零命中 {h}/{immh}（caller 面收窄沿留）')

    # ── S4 表消费链（FUN_6f32da10 内穿透）──
    say('== S4 表消费链＝FUN_6f32da10 push 对→FUN_6f324bd0（不读）→FUN_6f144e30 深栈帧 ==')
    pin(0x6f32ddc6, 5, '68f09b986f', 'S4 push 0x6f989bf0（回调表）')
    pin(0x6f32ddcb, 5, '68e09b986f', 'S4 push 0x6f989be0（{0,1,2,3} int 表）')
    call_pin(0x6f32ddd9, 0x6f324bd0, 'S4 call FUN_6f324bd0（随机音高核·E-0152 勘正 join）')
    pin(0x6f32dde2, 3, 'd91c24', 'S4 fstp dword [esp]（音高值落首参槽）')
    call_pin(0x6f32ddfb, 0x6f144e30, 'S4 call FUN_6f144e30（提交核·E-0129 join）＝表穿透终端')

    # ── S5 FUN_6f324bd0 体级（119B·栈参不读）──
    say('== S5 FUN_6f324bd0 随机音高核（119B/40·E8 恰 1＝PRNG）==')
    ins5, last5 = disasm_until_ret(0x6f324bd0)
    check(last5 == 0x6f324c47 and (last5 - 0x6f324bd0) == 119 and len(ins5) == 40,
          f'S5 extent=[0x6f324bd0,0x{last5:08x}) bytes={last5-0x6f324bd0} insns={len(ins5)}（119B/40·E-0152 勘正容量对合）')
    pin(0x6f324bd0, 12, '558bec51568bf1f746400010', 'S5 head＝test dword [esi+0x40],0x1000 门')
    e85 = aligned_e8(0x6f324bd0, 0x6f324c47)
    check(e85 == [(0x6f324bed, 0x6f199400)], f'S5 体内对齐 E8 恰 1＝PRNG {[(hex(a), hex(t)) for a, t in e85]}')
    check(not any('[ebp + 8]' in f'{i.mnemonic} {i.op_str}' or '[ebp + 0xc]' in f'{i.mnemonic} {i.op_str}'
                  or '[ebp + 0x10]' in f'{i.mnemonic} {i.op_str}' or '[ebp + 0x14]' in f'{i.mnemonic} {i.op_str}'
                  or '[ebp + 0x18]' in f'{i.mnemonic} {i.op_str}' or '[ebp + 0x1c]' in f'{i.mnemonic} {i.op_str}'
                  for i in ins5), 'S5 全体零 [ebp+0x8..0x1c] 栈参读＝六枚 push 非其消费（垫帧穿透定谳）')

    # ── S6 0x6fbe61dc 门旗谱 ──
    say('== S6 0x6fbe61dc＝音频系统门旗（bit0）写读方谱 ==')
    pin(0x6f329c6e, 7, '830ddc61be6f01', 'S6 置位站 or dword [0x6fbe61dc],1 @体 [0x6f329be0,0x6f329c9f)')
    pin(0x6f329c93, 7, '8325dc61be6ffe', 'S6 清 bit0 站 and dword [0x6fbe61dc],0xfe（同体对）')
    pin(0x6f339e6f, 10, 'c705745dbe6f00000000', 'S6 勘误候选钉：0x6f339e6f 实为 mov dword [0x6fbe5d74],0（e0283 L161 站址）')
    pin(0x6f339e79, 10, 'c705dc61be6f00000000', 'S6 全清站 0x6f339e79＝mov dword [0x6fbe61dc],0（e0313 L1236 播种窗 join）')
    pin(0x6f339e83, 5, 'e8a8aee1ff', 'S6 全清站后接 GetTickCount（call 0x6f154d30·e0313 join）')
    pin(0x6f33e1c0, 7, 'f605dc61be6f01', 'S6 读者门三＝无序言门桩 0x6f33e1c0')
    pin(0x6f32fc40, 7, 'f605dc61be6f01', 'S6 读者门四＝门入口体 0x6f32fc40（0x6f33e1c0 桩 call 靶）')
    pin(0x6f33dc30, 7, 'f605dc61be6f01', 'S6 读者门一∈FUN_6f33dcd0 头门')
    pin(0x6f33ddf9, 7, 'f605dc61be6f01', 'S6 读者门二∈FUN_6f33ddd0 头门')

    # ── S7 0x6fbe61c4 使能旗谱 ──
    say('== S7 0x6fbe61c4＝ack 节流登记使能旗 ==')
    pin(0x6f335ae0, 8, '833dc461be6f0057', 'S7 读者＝登记体 0x6f335ae0 前置门 cmp dword [..],0（R415 对合）')
    pin(0x6f33a1a3, 5, 'a3c861be6f', 'S7 置 1 前置 mov [0x6fbe61c8],eax（init 族邻体 0x6f33a19x）')
    pin(0x6f33a1a8, 10, 'c705c461be6f01000000', 'S7 置 1 站 mov dword [0x6fbe61c4],1')
    pin(0x6f33d3a2, 10, 'c705c461be6f00000000', 'S7 清 0 站 @0x6f33d3a3（disp32）∈关停体 [0x6f33d380,0x6f33d81d)')

    # ── S8 0x6fbe5dcc 分发器智能槽谱 ──
    say('== S8 0x6fbe5dcc＝通知分发器引用计数智能槽 ==')
    pin(0x6f339cf0, 6, 'a1cc5dbe6fc3', 'S8 getter 微体 5B（mov eax,[..];ret）')
    pin(0x6f339ee7, 6, '8935cc5dbe6f', 'S8 swap 写站 mov [..],esi（inc 新/旧 release/vt slot0 序）')
    pin(0x6f33d7ea, 10, 'c705cc5dbe6f00000000', 'S8 清站 @0x6f33d7eb（disp32）∈关停体')
    pin(0x6f947800, 18, '8b0dcc5dbe6f85c97409ff490475048b01ff', 'S8 释放尾跳桩 @0x6f947800（dec→零则 jmp [vt]）')

    # ── S9 CSndManagerNotificationEvent vt ──
    say('== S9 CSndManagerNotificationEvent vt 0x6f9899e4 ==')
    slots = [struct.unpack_from('<I', rd(0x6f9899e4 + i * 4, 4), 0)[0] for i in range(8)]
    check(slots == [0x6f031fb0, 0x6f31e820, 0x6fa86454, 0x6f31d7e0, 0x6f31fe90, 0x6f78a3c0, 0x6f78a670, 0x6f78a470],
          f'S9 vt 8 槽 = {[hex(x) for x in slots]}（slot0=Release 族/slot2=非 .text 沿留标注）')
    col = struct.unpack_from('<I', rd(0x6f9899e0, 4), 0)[0]
    check(col == 0x6fa86404, f'S9 前邻位 COL 0x6f9899e0 = {hex(col)}（前邻 vt 表尾）')

    # ── S10 FUN_6f144e30 界与 +0x1c 候选 ──
    say('== S10 FUN_6f144e30 提交核（494B·回填体候选沿留）==')
    ins10, last10 = disasm_until_ret(0x6f144e30)
    check(last10 == 0x6f14501e and (last10 - 0x6f144e30) == 494 and len(ins10) == 154,
          f'S10 extent=[0x6f144e30,0x{last10:08x}) bytes={last10-0x6f144e30} insns={len(ins10)}（494B/154）')
    pin(0x6f144e30, 10, '558bec51568bf28bd18b', 'S10 head')
    pin(0x6f144e4d, 3, '894d1c', 'S10 唯一 [ebp+0x1c] 写＝mov [ebp+0x1c],ecx（arg6 槽覆写·非回调回填）')

    # ── S11 音频 init 体锚 ──
    say('== S11 音频 init 体（SEH 0x6f8d8422）==')
    pin(0x6f339df0, 11, '558bec6aff6822848d6f64', 'S11 head＝SEH handler 0x6f8d8422（cc-scan 界 0x6f339df0 起真身）')
    ins11, last11 = disasm_until_ret(0x6f339df0)
    check(last11 == 0x6f33a22f, f'S11 extent 尾=0x{last11:08x}（[0x6f339df0,0x6f33a22f)·1119B 级）')
    ins12, last12 = disasm_until_ret(0x6f33d380)
    check(last12 == 0x6f33d81d and (last12 - 0x6f33d380) == 1181,
          f'S11 关停体 extent=[0x6f33d380,0x{last12:08x}) bytes={last12-0x6f33d380}（1181B/{len(ins12)} 条）')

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
