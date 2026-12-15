#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CTARGET-TAIL-EV R396 沿留 ①③④ 清账探针（battle 台账 R398·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（无 REA job〔桥冷〕；--write 双跑同哈希）。

消费面＝battle 台账 R396 沿留移交（R397 起）①③④（②容量受限只做骨架级沿留）：
  ③ 0xa0010 UnitOrderBasic 发送体（0x6f69ffa0→FUN_6f699f10）caller 面与 ret 4 调用清理语义：
     E8 恰 1 站 0x6f3ae52a∈FUN_6f3ae4e0（52B·ret 0x10·订单 flags 位组装薄包装）；发送体
     ret 4＝stdcall callee 自清 1 栈参（flags dword）；FUN_6f699f10 E8 恰 1 站＝发送核专属。
  ④ FUN_6f33d980（门体）/FUN_6f677e90（提交原语域）业务名：
     FUN_6f33d980＝ack 语音全局节流门（[0x6fbe5ef4/efc] 全局节流表桶链查询＋GetTickCount 对
     [节点+0x18] 比较）；FUN_6f677e90＝点击会话节流状态复位原语（清 [0x6fbec284/88] 两轮转
     计数＋[0x6fb69e70/74] 两句柄对哨兵）；附三新体 FUN_6f6736a0/0x6f673710/0x6f673770＝
     Pissed/Ready/What 三后缀支（FUN_6f33bcb0 edx=1/4/0）。
  ① CGhostImage（'+wgh'）字段业务名全表（类布局专项）：
     ctor FUN_6f6bc900 全形（基 vt 0x6f950bd0→换装 0x6fa50c78）＝字段带 +0xc..+0x60 逐槽；
     vt 0x6fa50c78 全 26 槽（表尾 slot26 非 .text）；slot7='hgw+' 0x2b776768 类型 id getter、
     slot13=[+0x2c] 模型释放、slot17=尾跳 0x6f053ff0、slot22=返回 slot25 表项址、slot25=
     0x6f684743（中段地址＝mov [ecx+0x3d8],0 尾段折叠入口）；
     **勘误候选（域归属混淆）**＝R395 沿留③把 [+0x48] bit10/bit8、[+0x60] bit0、[+0x280]
     bit0x400、[+0x20] bit1·0x1000 与 vt+0xf0/+0x100/+0x13c/+0x190 并入 CGhostImage 名下，
     字节级回溯＝⑧臂 h_vt 站宿主=FUN_6f1b9690（CAgentPtr<CUnit> 借出体·'u3w+' 门）＝CUnit
     域（CUnit vt 槽 60/64/79/100＋表界 slot118 在档对合；+0x280 旗字=R119 在档），非
     CGhostImage（其 vt 26 槽表 +0x68 尾无这些槽；ctor 布局 +0x60 尾）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'ctarget-tail-ev-20261216.txt')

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


# ---------------------------------------------------------------- PE 装载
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


def e8_target(va):
    b = rd(va, 5)
    assert b[0] == 0xE8, f'not E8 at {va:#x}'
    rel = struct.unpack_from('<i', b, 1)[0]
    return va + 5 + rel


def imm32(va):
    return struct.unpack_from('<I', rd(va, 4), 0)[0]


# ---------------------------------------------------------------- 钉与断言
def pin(va, n, expect_hex, label):
    got = rd(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "OOB"}')


def call_pin(va, expect_target, label):
    got = rd(va, 5)
    tgt = e8_target(va)
    check(got[0] == 0xE8 and tgt == expect_target,
          f'{label} @0x{va:08x} -> 0x{tgt:08x}')


def scan_e8(target):
    """全 .text E8 直接调用扫描，返回 [站址]"""
    hits = []
    for sva, vsz, raw, rsz in SECS:
        if not (0x6f001000 <= sva < 0x6f100000):
            continue
        blob = DATA[raw:raw + rsz]
        tb = target
        for i in range(len(blob) - 5):
            if blob[i] == 0xE8:
                rel = struct.unpack_from('<i', blob, i + 1)[0]
                va = sva + i
                if va + 5 + rel == tb:
                    hits.append(va)
    return hits


def scan_imm32(val):
    hits = []
    v = struct.pack('<I', val)
    for sva, vsz, raw, rsz in SECS:
        if not (0x6f001000 <= sva < 0x6f100000):
            continue
        blob = DATA[raw:raw + rsz]
        pos = 0
        while True:
            i = blob.find(v, pos)
            if i < 0:
                break
            hits.append(sva + i)
            pos = i + 1
    return hits


def iat_name(iat_va):
    """IAT 表项→'dll!name'（导入表解析）"""
    imp_rva = struct.unpack_from('<I', DATA, PE_OFF + 24 + 104)[0]
    # .text 节 rva=0x1000 → img_base = sva - rva
    img_base = None
    for sva, vsz, raw, rsz in SECS:
        if sva == 0x6f001000:
            img_base = sva - 0x1000
            break
    imp_va = img_base + imp_rva
    o = None
    for sva, vsz, raw, rsz in SECS:
        if sva <= imp_va < sva + max(vsz, rsz):
            o = raw + (imp_va - sva)
            break
    i = 0
    while True:
        oft, tds, fc, name_rva, fthunk = struct.unpack_from('<IIIII', DATA, o + i * 20)
        if name_rva == 0:
            return None
        dll = cstr(img_base + name_rva)
        tva = oft if oft else fthunk
        to = None
        for sva, vsz, raw, rsz in SECS:
            if sva <= img_base + tva < sva + max(vsz, rsz):
                to = raw + (img_base + tva - sva)
                break
        j = 0
        while True:
            t = struct.unpack_from('<I', DATA, to + j * 4)[0]
            if t == 0:
                break
            if img_base + fthunk + j * 4 == iat_va:
                if t & 0x80000000:
                    return f'{dll}!Ordinal_{t & 0x7fffffff}'
                return f'{dll}!{cstr(img_base + t + 2)}'
            j += 1
        i += 1


def vt_slot(base, slot):
    return imm32(base + slot * 4)


# ================================================================ 主流程
def main():
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')
    say('CTARGET-TAIL-EV R396 沿留 ①③④ 清账探针（battle 台账 R398·纯取证零码）')
    say('基准哈希 Game.dll ' + EXPECTED_SHA[:16] + '…；零桥 capstone＋真字节直读；双跑同哈希口径。')
    say('账目＝docs/evidence/e0213.md 增补 CTARGET-TAIL-EV R398＋battle 台账 R398 节＋'
        'docs/tracks/tr-battle.md 前沿行 R398；消费面与勘误候选全文见 e0213 增补段。')

    say('')
    say('## S1 面③ 0xa0010 UnitOrderBasic 发送体 caller 面与 ret 4 调用清理语义')
    hits = scan_e8(0x6f69ffa0)
    check(hits == [0x6f3ae52a], f'S1 发送体 0x6f69ffa0 E8 恰 1 站 = {[hex(h) for h in hits]}')
    pin(0x6f69ffa0, 16, '558bec6aff6878de926f64a100000000', 'S1 发送体 SEH 序言 @0x6f69ffa0')
    pin(0x6f69ffcc, 7, 'c745d410000a00', 'S1 记录+8 码=0xa0010 站（UnitOrderBasic·E-0210 名源）')
    pin(0x6f69ffe1, 6, '66c745e01000', 'S1 记录+0x14 word 子码 0x10 站')
    pin(0x6f69ffe7, 7, 'c745cc7c6d986f', 'S1 记录+0 vt 0x6f986d7c 站')
    call_pin(0x6f6a0028, 0x6f1c3330, 'S1 call FUN_6f1c3330（库内 246 caller 原语）')
    call_pin(0x6f6a0032, 0x6f2735e0, 'S1 call FUN_6f2735e0（realize 体·第二参=0）')
    call_pin(0x6f6a003c, 0x6f699f10, 'S1 call FUN_6f699f10（发送核）')
    pin(0x6f6a004f, 3, 'c20400', 'S1 发送体 ret 4 @0x6f6a004f（stdcall callee 自清 1 栈参）')
    check(scan_e8(0x6f699f10) == [0x6f6a003c],
          f'S1 发送核 FUN_6f699f10 E8 恰 1 站 = {[hex(h) for h in scan_e8(0x6f699f10)]}')
    say('  S1 发送体栈记录布局=[ebp-0x34] 起：+0 vt 0x6f986d7c/+8=0xa0010/+0xc=0/+0x10=2/'
        '+0x14 word 0x10/+0x18 word[ebp+8](flags 低 word)/+0x1c=ecx(发送者)/+0x20=[edx+0xc]或-1/'
        '+0x24=[edx+0x10]或-1；word[[0x6fbe4238]+0x28] push→FUN_6f1c3330→[eax+0x34]→ecx')
    say('  S1 唯一 caller FUN_6f3ae4e0＝订单 flags 位组装薄包装：')
    pin(0x6f3ae4e0, 8, '558bec8b55148bc2', 'S1 caller 序言（无 SEH·52B）')
    pin(0x6f3ae4ee, 8, 'd1e8c1ee0283e001', 'S1 位组装 [ebp+0x14] bit1→eax')
    pin(0x6f3ae4f6, 6, '83e60183e201', 'S1 位组装 bit2→esi·bit1→eax 收尾')
    pin(0x6f3ae503, 12, 'c1e80303f625000100000bf0', 'S1 位组装 [ebp+0x10] bit11→0x100 位段（含 add esi,esi 翻倍站）')
    pin(0x6f3ae511, 11, 'c1e810c1e91283e0200bf0', 'S1 位组装 [ebp+0x10] bit21→0x20·bit20→4 位段')
    pin(0x6f3ae529, 1, '56', 'S1 push esi（flags 栈参）站')
    call_pin(0x6f3ae52a, 0x6f69ffa0, 'S1 caller→发送体唯一站')
    pin(0x6f3ae52f, 5, '5e5dc21000', 'S1 caller 尾 pop esi/pop ebp/ret 0x10（无 add esp＝ret 4 callee 自清实证）')
    say('  S1 ret 4 语义定谳＝发送体 stdcall 1 栈参（flags dword·callee 自清）；caller FUN_6f3ae4e0'
        ' ret 0x10＝4 栈参（[ebp+8] 发送者记录指针/+0xc 句柄对源 edx/+0x10/+0x14 两 flags 源 dword）')

    say('')
    say('## S2 面④ FUN_6f33d980 门体／FUN_6f677e90 复位原语／三后缀支／点击确认总装尾段')
    say('  S2 FUN_6f33d980（67B·[0x6f33d980,0x6f33d9c3)·真体界=尾 CC 前 ret）＝ack 语音全局节流门')
    pin(0x6f33d980, 16, 'a1fc5ebe6f5683f8ff742323c18d1440', 'S2 门体头段（mov eax,[0x6fbe5efc];push esi;cmp -1;je;and eax,ecx）')
    pin(0x6f33d990, 5, 'a1f45ebe6f', 'S2 门体表基读站 mov eax,[0x6fbe5ef4]')
    pin(0x6f33d995, 4, '8b749008', 'S2 门体桶首读 mov esi,[eax+edx*4+8]')
    pin(0x6f33d9a0, 2, '390e', 'S2 链走查头 cmp [esi],ecx')
    pin(0x6f33d9a6, 4, '8b743004', 'S2 链推进 mov esi,[eax+esi+4]')
    call_pin(0x6f33d9b5, 0x6f154d30, 'S2 门体 GetTickCount thunk 调用站')
    pin(0x6f33d9ba, 3, '394618', 'S2 节流比较 cmp [esi+0x18],eax（tick>=[esi+0x18]→门关返 1）')
    pin(0x6f33d9bf, 2, '33c0', 'S2 门开返 0（xor eax,eax @0x6f33d9bf）')
    pin(0x6f33d9ae, 5, 'b801000000', 'S2 门关返 1（mov eax,1 早退）')
    check(iat_name(0x6f94e1d8) == 'KERNEL32.dll!GetTickCount',
          f'S2 FUN_6f154d30 IAT 解析 = {iat_name(0x6f94e1d8)}（门体时间源）')
    pin(0x6f154d30, 6, 'ff25d8e1946f', 'S2 FUN_6f154d30 = jmp [0x6f94e1d8]（IAT thunk）')
    say('  S2 门语义＝[0x6fbe5efc]==-1→门关返 1；(键&ecx) 桶链查 [0x6fbe5ef4] 表；未命中→返 1；'
        '命中→GetTickCount()<=[节点+0x18]→返 1（节流未过）；>→返 0（门开）')
    say('  S2 FUN_6f677e90（41B·[0x6f677e90,0x6f677eb9)）＝点击会话节流状态复位原语')
    pin(0x6f677e90, 41, 'c70584c2be6f00000000c70588c2be6f00000000c705709eb66fffffffffc705749eb66fffffffffc3',
        'S2 复位原语全 41B（清 [0x6fbec284]/[0x6fbec288] 两轮转计数＋[0x6fb69e70]/[0x6fb69e74] 两句柄对哨兵）')
    pin(0x6f66b440, 7, 'ff0584c2be6fc3', 'S2 FUN_6f66b440（6B 微体）＝inc [0x6fbec284] 轮转计数自增原语')
    h33 = scan_e8(0x6f33d980)
    check(h33 == [0x6f6735d0, 0x6f673650, 0x6f6736a9, 0x6f673719, 0x6f673779, 0x6f6737d0],
          f'S2 门体 E8 恰 6 站 = {[hex(h) for h in h33]}')
    h77 = scan_e8(0x6f677e90)
    check(h77 == [0x6f379215, 0x6f379bfe, 0x6f6735c9, 0x6f673620, 0x6f673649, 0x6f6737c9, 0x6f67a669, 0x6f67a6fc],
          f'S2 复位原语 E8 恰 8 站 = {[hex(h) for h in h77]}')
    say('  S2 三后缀支（FUN_6f33bcb0 edx=后缀·表 {0=What,1=Pissed,2=Yes,3=YesAttack,4=Ready,5=Warcry}）：')
    pin(0x6f6736a0, 8, '558bec83ec10568b', 'S2 FUN_6f6736a0（Pissed 支·104B）序言')
    pin(0x6f6736c3, 5, 'ba01000000', 'S2 Pissed 支 edx=1 站')
    pin(0x6f6736c9, 5, 'a184c2be6f', 'S2 Pissed 支 a4=[0x6fbec284] 读站')
    pin(0x6f6736d2, 3, '83c0fd', 'S2 Pissed 支 add eax,-3 站')
    pin(0x6f6736f9, 7, 'c70584c2be6f00', 'S2 Pissed 支返 -1/3 时清 [0x6fbec284]=0 站')
    call_pin(0x6f6736ef, 0x6f66b440, 'S2 Pissed 支返非 {-1,2,3}→inc 计数站')
    pin(0x6f673710, 8, '558bec83ec0c578b', 'S2 FUN_6f673710（Ready 支·91B）序言')
    pin(0x6f673732, 3, 'ff5064', 'S2 Ready 支 call [eax+0x64]＝CUnit vt slot25（0x6f6688d0·名/串原语）站')
    call_pin(0x6f673738, 0x6f1cce70, 'S2 Ready 支 FUN_6f1cce70（CGameState 名表查询）站')
    pin(0x6f673759, 5, 'ba04000000', 'S2 Ready 支 edx=4 站')
    pin(0x6f673770, 8, '558bec83ec0c568b', 'S2 FUN_6f673770（What 支·80B）序言')
    pin(0x6f673799, 2, '33d2', 'S2 What 支 edx=0 站')
    call_pin(0x6f6737a8, 0x6f66b440, 'S2 What 支返非 2→inc 计数站')
    say('  S2 点击确认总装体尾段（0x6f67a640..0x6f67a71f 区段·宿主起点异形序言沿留）＝'
        '句柄对哨兵缓存＋连续点击计数→Pissed/What 挑选：')
    pin(0x6f67a656, 6, '3b05709eb66f', 'S2 尾段 [edi+0xc] vs [0x6fb69e70] 哨兵 cmp 站')
    pin(0x6f67a661, 6, '3b05749eb66f', 'S2 尾段 [edi+0x10] vs [0x6fb69e74] 哨兵 cmp 站')
    call_pin(0x6f67a669, 0x6f677e90, 'S2 尾段换对象→复位站一')
    pin(0x6f67a671, 5, 'a3709eb66f', 'S2 尾段哨兵写站一 mov [0x6fb69e70],eax')
    pin(0x6f67a6a4, 8, 'a188c2be6f40a388', 'S2 尾段 [0x6fbec288] inc 站（连续点击计数·>=0x2a→FUN_6f35df10）')
    pin(0x6f67a6bb, 7, '833d84c2be6f03', 'S2 尾段 cmp [0x6fbec284],3 门站（>=3 才播 Pissed）')
    call_pin(0x6f67a6c6, 0x6f6736a0, 'S2 尾段 Pissed 支调用站')
    pin(0x6f67a6d8, 6, 'ff909c010000', 'S2 尾段 vt+0x19c（slot103）尾调站')
    pin(0x6f67a6e4, 3, 'c21400', 'S2 尾段 ret 0x14（5 栈参 stdcall）')
    call_pin(0x6f67a6fc, 0x6f677e90, 'S2 尾段空选回落→复位站二')
    say('  S2 FUN_6f67a720（69B·ret 4）＝\'lga+\' AGILE 记录取值体：')
    pin(0x6f67a73e, 7, '81780c6c67612b', "S2 'lga+' tag 门站 cmp [eax+0xc],0x2b61676c")
    pin(0x6f67a74f, 3, '89462c', "S2 'lga+' 记录 [ecx+0x14]/[ecx+0x18]→出参 +0x2c/+0x30 写站")
    g284 = scan_imm32(0x6fbec284)
    g288 = scan_imm32(0x6fbec288)
    g70 = scan_imm32(0x6fb69e70)
    g74 = scan_imm32(0x6fb69e74)
    check(g284 == [0x6f66b442, 0x6f6736ca, 0x6f6736fb, 0x6f677e92, 0x6f67a6bd, 0x6f67a6cd],
          f'S2 [0x6fbec284] 全引擎 6 站 = {[hex(h) for h in g284]}')
    check(g288 == [0x6f677e9c, 0x6f67a6a5, 0x6f67a6ab],
          f'S2 [0x6fbec288] 全引擎 3 站 = {[hex(h) for h in g288]}')
    check(g70 == [0x6f677ea6, 0x6f67a658, 0x6f67a672],
          f'S2 [0x6fb69e70] 全引擎 3 站 = {[hex(h) for h in g70]}')
    check(g74 == [0x6f677eb0, 0x6f67a663, 0x6f67a67a],
          f'S2 [0x6fb69e74] 全引擎 3 站 = {[hex(h) for h in g74]}')

    say('')
    say('## S3 面① CGhostImage（\'+wgh\'）类布局专项')
    say('  S3 vt 0x6fa50c78 全 26 槽逐值断言（表尾 slot26 非 .text）：')
    vt_expect = [0x6f0218c0, 0x6f6bca70, 0x6f056af0, 0x6f021bb0, 0x6f0562e0, 0x6f056300,
                 0x6f038eb0, 0x6f6bd100, 0x6f6bcd20, 0x6f6bcc70, 0x6f6bcca0, 0x6f038bb0,
                 0x6f038ba0, 0x6f6bcf00, 0x6f6bda60, 0x6f6bd4a0, 0x6f6bd850, 0x6f6bccb0,
                 0x6f6bdb70, 0x6f6bd690, 0x6f039300, 0x6f038da0, 0x6f6bd0a0, 0x6f6bcd80,
                 0x6f6bd110, 0x6f684743]
    for i, v in enumerate(vt_expect):
        check(vt_slot(0x6fa50c78, i) == v, f'S3 vt slot{i:2d} (+{i*4:#04x}) = {v:#010x}')
    check(not (0x6f000000 <= imm32(0x6fa50c78 + 26 * 4) < 0x6f900000),
          f'S3 表尾 slot26 = {imm32(0x6fa50c78 + 26*4):#010x} 非 .text（26 槽表 +0x68 尾定谳）')
    say('  S3 ctor FUN_6f6bc900（209B·thiscall·[0x6f6bc900,0x6f6bc9d1)）全形：')
    pin(0x6f6bc900, 8, '558bec6aff68f803', 'S3 ctor SEH 序言')
    call_pin(0x6f6bc92a, 0x6f055c90, 'S3 ctor 基构造 call 一（this）')
    pin(0x6f6bc939, 6, 'c707d00b956f', 'S3 ctor 基阶段 [this]=0x6f950bd0（CControl 基 vt）站')
    pin(0x6f6bc93f, 6, 'c7470cffffff', 'S3 ctor [this+0xc]=-1 站')
    call_pin(0x6f6bc94d, 0x6f055c90, 'S3 ctor 子对象 [this+0x14] 构造 call 二')
    pin(0x6f6bc952, 3, 'ff4718', 'S3 ctor inc [this+0x18]（引用计数）站')
    pin(0x6f6bc957, 6, 'c707780ca56f', 'S3 ctor 换装 [this]=0x6fa50c78（CGhostImage vt）站')
    pin(0x6f6bc96b, 6, 'c74720ffffff', 'S3 ctor [this+0x20]=-1 站')
    pin(0x6f6bc979, 6, 'c7472c000000', 'S3 ctor [this+0x2c]=0（模型路径槽·e0279 回调域）站')
    pin(0x6f6bc995, 7, 'c74730ecb2986f', 'S3 ctor [this+0x30]=0x6f98b2ec（次级接口静态 vt 表项·slot0=0x6f031fb0 Release 型）站')
    pin(0x6f6bc9b2, 6, 'c74744ffffff', 'S3 ctor [this+0x44]=-1（句柄槽·e0300 克隆链写站域）站')
    pin(0x6f6bc99c, 3, '894748', 'S3 ctor [this+0x48]=0（word·低 8 位槽号域·e0279）站')
    pin(0x6f6bc9b9, 6, 'c74760ffffff', 'S3 ctor [this+0x60]=-1 站（ctor 布局尾=+0x60）')
    pin(0x6f6bc9d0, 1, 'c3', 'S3 ctor ret（无栈参）')
    say('  S3 ctor 字段带定谳＝+0xc/+0x10=-1 对、+0x14 子对象、+0x18 引用计数、+0x20/-1 +0x24/-1、'
        '+0x28=0、+0x2c=0 模型路径、+0x30=次级 vt 表项、+0x34=0、+0x38/-1 +0x3c/-1 +0x40/-1、'
        '+0x44/-1 句柄、word+0x48=0 槽号域、word+0x4c=0、+0x50=0 +0x54=0、+0x60/-1（布局尾）')
    say('  S3 特征槽体级：')
    pin(0x6f6bd100, 6, 'b86867772bc3', "S3 slot7 (0x6f6bd100)＝mov eax,0x2b776768;ret＝'hgw+' 类型 id getter")
    pin(0x6f6bd090, 6, 'b86867772bc3', "S3 FUN_6f6bd090（4CC getter）＝同 'hgw+' id（Agile 注册表轴）")
    pin(0x6f6bcf00, 16, '568bf18b4e2c85c9740ce8912299ffc7', 'S3 slot13 (0x6f6bcf00)＝[esi+0x2c] 模型指针判空→释放→置 0（模型资源释放体）')
    rel = struct.unpack_from('<i', rd(0x6f6bccb8, 4), 0)[0]
    check(rd(0x6f6bccb0, 7) == bytes.fromhex('558bec83c1205d') and rd(0x6f6bccb7, 1) == bytes([0xE9])
          and 0x6f6bccbc + rel == 0x6f043ff0,
          f'S3 slot17 (0x6f6bccb0)＝add ecx,0x20;pop ebp;jmp 0x{0x6f6bccbc + rel:08x}（共享释放尾跳）')
    pin(0x6f6bd0a0, 6, 'b8dc0ca56fc3', 'S3 slot22 (0x6f6bd0a0)＝mov eax,0x6fa50cdc;ret＝返回 slot25 表项址')
    check(imm32(0x6fa50cdc) == 0x6f684743, 'S3 [0x6fa50cdc]=slot25 表项值=0x6f684743（自洽）')
    pin(0x6f684743, 2, '0000', 'S3 slot25 值=0x6f684743＝折叠清零带中段 00 字节（非入口伪影·该带=连续 mov dword [ecx+0x3d8/e0/…],0 序列·0x6f684745 起 mov [ecx+0x3d8],0）')
    pin(0x6f684745, 7, 'c781d803000000', 'S3 slot25 区真指令 mov [ecx+0x3d8],0 @0x6f684745')
    say('  S3 双借出体同构异型（CAgentPtr 借出链）：')
    pin(0x6f1fdadf, 5, 'e8acf54b00', "S3 FUN_6f1fdaa0 call FUN_6f6bd090（'hgw+' id 源）站")
    pin(0x6f1fdaea, 3, 'ff521c', 'S3 FUN_6f1fdaa0 句柄记录 vt slot7 解析站')
    call_pin(0x6f1fdaf1, 0x6f02fbf0, 'S3 FUN_6f1fdaa0 is-a 门站（FUN_6f02fbf0·R397 同族）')
    pin(0x6f1b96cf, 5, 'e89cdd4a00', "S3 FUN_6f1b9690 call FUN_6f667470（'u3w+' CUnit id 源·e0279 在档）站")
    pin(0x6f1b96da, 3, 'ff521c', 'S3 FUN_6f1b9690 句柄记录 vt slot7 解析站（同构）')
    call_pin(0x6f1b96e1, 0x6f02fbf0, 'S3 FUN_6f1b9690 is-a 门站（同构）')
    say('  S3 域归属勘误候选定谳（R395 沿留③字段表）：')
    check(vt_slot(0x6fa4a704, 60) == 0x6f66e550, 'S3 CUnit vt slot60 (+0xf0) = 0x6f66e550（⑧臂 [h_vt+0xf0] 宿主）')
    check(vt_slot(0x6fa4a704, 64) == 0x6f6515f0, 'S3 CUnit vt slot64 (+0x100) = 0x6f6515f0（⑧臂 [h_vt+0x100] 宿主）')
    check(vt_slot(0x6fa4a704, 79) == 0x6f671fc0, 'S3 CUnit vt slot79 (+0x13c) = 0x6f671fc0（死亡位取值器·E-0340/R119 在档对合）')
    check(vt_slot(0x6fa4a704, 100) == 0x6f6740d0, 'S3 CUnit vt slot100 (+0x190) = 0x6f6740d0（⑦⑧臂 [h_vt+0x190] 宿主）')
    check(not (0x6f000000 <= imm32(0x6fa4a704 + 118 * 4) < 0x6f900000),
          f'S3 CUnit 表界 slot118 = {imm32(0x6fa4a704 + 118*4):#010x} 非 .text（118 槽·WSIM-EV17④ 在档对合）')
    pin(0x6f3a5ff3, 6, 'ff97f0000000', 'S3 ⑧臂 [h_vt+0xf0](1) 调用站（h=FUN_6f1b9690 出参＝CUnit）')
    pin(0x6f3a6008, 6, 'ff9700010000', 'S3 ⑧臂 [h_vt+0x100](0,4|2b) 调用站')
    pin(0x6f3a6023, 6, 'ff903c010000', 'S3 ⑧臂 [h_vt+0x13c] 调用站（CUnit slot79 死亡位取值器域）')
    pin(0x6f3a6054, 6, 'ff9090010000', 'S3 ⑧臂 [h_vt+0x190](1,1) 调用站')
    pin(0x6f38f94c, 6, 'ff9090010000', 'S3 ⑦臂 FUN_6f38f890 内 [vt+0x190](0,0) 调用站')
    pin(0x6f3a1741, 4, '837a2000', 'S3 ⑨臂 [o2+0x20]==0 门站（o2=FUN_6f1fdaa0 出参＝CGhostImage 或 NULL）')
    pin(0x6f3a17b2, 4, '66854848', 'S3 ⑨臂 word[o2+0x48] bit10/bit8 test 站（CGhostImage 域·ctor word+0x48 布局对合）')
    pin(0x6f3a1831, 4, '0fb74048', 'S3 ⑨臂 word[o2+0x48] movzx 站')
    say('  S3 勘误候选定谳＝[+0x48] bit10/bit8（⑨臂 o2=CGhostImage 域·ctor word+0x48）、'
        'vt+0xf0/+0x100/+0x13c/+0x190（⑧臂 h=CUnit 域·CUnit vt 槽 60/64/79/100）；'
        '[+0x60] bit0／[+0x280] bit0x400／[+0x20] bit1·0x1000 原始臂站属 CUnit 域（R119 +0x280 旗字在档）'
        '——R395 沿留③把这组字段并入「CGhostImage 全表」＝域归属混淆候选（CGhostImage vt 26 槽 +0x68 尾、'
        'ctor 布局 +0x60 尾均无 +0xf0/+0x100/+0x13c/+0x190 槽位）')

    say('')
    say('## S4 顺带② FUN_6f2735e0 骨架级（1453B 全转录沿留·容量受限）')
    pin(0x6f2735e0, 16, '558bec6aff6877d38c6f64a100000000', 'S4 realize 体 SEH 序言（前窗已钉复核）')
    check(cstr(0x6f974f70) == 'Realizing %s for player %d', f'S4 串 @0x6f974f70 = {cstr(0x6f974f70)!r}')
    pin(0x6f6a0032, 5, 'e8a935bdff', 'S4 发送体 realize 调用站（第二参=0）复核')
    say('  S4 骨架级＝头段 push 串→FUN_6f273290(1,·)＋读 [this+0x1ac]＋六发送体共用（R396 在档）；'
        '1453B 逐指令全转录沿留（首间隙界·尾后非 CC 垫）')

    say('')
    say(f'== 统计 ==')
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
