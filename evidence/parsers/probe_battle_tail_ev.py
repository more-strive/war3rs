#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-TAIL-EV 探针（battle 台账 R406·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷〕；--write 双跑同哈希）。

窗史注记：本窗＝调度原派 BATTLE-TAIL-EV（sess_3ad03c51）＝接棒窗 BATTLE-TAIL2-EV
开工对账所称「前身窗判死（死于查库期零提交）」之窗——实际续跑收口。任务面（R402
沿留 ①②③④）已被 BATTLE-TAIL2-EV R403（b5164e27·populate 三体＋0x6f713b20 站级
全形＋核销五件）＋R404（4d06f707·[0x6fbed120/128] 核销）同面消费＝逐项对合一致
（FUN_6f6a74c0 27 项挂点域·0x6f713b20 extent/call 靶·核销五件）＝本探针 S1/S2/S3/
S5 为独立复核钉（与 probe_battle_tail2_ev.py 并存归档·AUDIO-ALERT/ALERT2 两探针
先例），R406 落库增量＝S4 FUN_6f271290 体级（358 条全转录＋11 call 靶全表＝
BATTLE-TAIL2-EV R404 沿留① 半边·另一半 FUN_6f275d90＝e0269:56 job b 在档核销
join·S5）。本窗同时执行订正笔（445b3924 陈旧基静默回滚恢复·见台账 R406 节）。

原消费面＝CALLEEBATCH-EV R402 沿留 ①②③④：
  ① populate 体语义＋0x6f713b20 深层体＋FUN_6f6bc900 构造体＋FUN_6f17a710 句柄解析体
     — S1（FUN_6f6a74c0 27 项挂点域）＝R403 定谳① 同面复核；S3（0x6f713b20 80 条）
       ＝R403 定谳② 同面复核；S2/S5 核销件＝R403 定谳③ 同面复核。
  ② 'orp^' 域业务语义＝e0211:183 边界维持；[0x6fb59478]＝FLT_MAX 位型 0x7f7fffff
     字节复核（S5）＝R403「②顺带」同面。
  ③ FUN_6f271290 体级（358 条·S4）＝R406 落库增量；FUN_6f275d90 核销（S5）。
  ④ [0x6fbed120]/[0x6fbed128]＝e0279 ev29-a/c/d 在档＝S5 注记 join（R404 已核销）。
  ⑤ R398 沿留⑦照录＝运行期件不取。

配方注记：注册体形态机械读出配方沿 e0332 S2.1（mov ecx,[表]/mov edx,串/push id/
call FUN_6f18e490 四联重复·余形即外）；rel32 call 靶全部 capstone 绝对靶断言（口算
禁令·R401 S10 配方）；pin n/hex 从 dump 真字节复制（n/hex 长度配比坑·R402 七笔
先例）；BSS 越界读假值坑沿 rd_raw 按 rsz 界返回空（R401 S9 配方）；哈希模型对拍＝
纯 python 按转录指令逐步实现＋真字节 LUT（非 unicorn·零内存风险），六组期望值取
e0257 在档 uc_emu32 真字节向量。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

import capstone

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-tail-ev-20261216.txt')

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


def rd_raw(va, n):
    """File-visible bytes only (BSS zero-fill region returns b'')."""
    for sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + vsz:
            off = va - sva
            if off >= rsz:
                return b''
            return DATA[raw + off:raw + off + n]
    return b''


def cstr(va, cap=64):
    s = rd_raw(va, cap)
    if not s:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def pin(va, n, expect_hex, label):
    got = rd_raw(va, n)
    check(got is not None and got.hex() == expect_hex,
          f'{label} @0x{va:08x} = {got.hex() if got else "BSS/None"}')


def pin_u32(va, expect, label):
    b = rd_raw(va, 4)
    got = struct.unpack_from('<I', b, 0)[0] if len(b) == 4 else None
    check(got == expect, f'{label} @0x{va:08x} dword = {hex(got) if got is not None else "BSS/None"}')


def pin_call(va, expect_target, label):
    """E8 rel32 站靶解析断言（capstone 绝对靶·口算禁令）。"""
    b = rd_raw(va, 5)
    ok = len(b) == 5 and b[0] == 0xE8
    tgt = va + 5 + (struct.unpack_from('<i', b, 1)[0]) if ok else None
    check(ok and tgt == expect_target,
          f'{label} @0x{va:08x} rel32 -> {hex(tgt) if tgt is not None else "BSS/None"} (期望 {hex(expect_target)})')


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_body(va, cap_bytes=8000, cap_insns=600):
    """线性反汇编到首个 int3（函数尾填充）或上限。返回指令列表。"""
    code = rd_raw(va, cap_bytes)
    out = []
    for ins in MD.disasm(code, va):
        out.append(ins)
        if ins.mnemonic == 'int3':
            break
        if len(out) >= cap_insns:
            break
    return out


def call_target(ins):
    if ins.mnemonic != 'call':
        return None
    try:
        return int(ins.op_str, 16)
    except ValueError:
        return None


# FUN_6f17a710 哈希模型（按 S2 转录指令逐步实现·真字节 LUT）＝e0257 增补七
# 在档六组 uc_emu32 真字节向量的机械对拍器（BE fourCC 输入）。
LUT_VA = 0x6f964420
LUT_BYTE_HEX_16 = [  # LE 存储字节序（真字节·dump 复制）
    '0c3daa98', '9eca7bf6', '4ca86cc4', '45d8c92a',
    'ddf11c9a', '8e145064', '3d211685', 'bf2b88c0',
    '9c2a0cf1', '13f07c9d', '5e5f84cd', '37d84b1d',
    '9af65510', 'cd7da8a6', '9e8d2d31', 'ec1c5a64',
]


def hash4cc(v, lut):
    mask = 0xffffffff
    seed1, seed2 = 0x7fed7fed, 0xeeeeeeee
    while v:
        b = v & 0xff
        v >>= 8
        seed1 = (seed1 + seed2) & mask                       # add esi,edi
        seed1 ^= (lut[b >> 4] - lut[b & 0xf]) & mask         # mov ecx,LUT[hi];sub ecx,LUT[lo];xor esi,ecx
        seed2 = (seed1 + ((seed2 << 5) & mask) + b + seed2 + 3) & mask  # shl ecx,5;add ecx,edx;add ecx,edi;lea edi,[esi+3];add edi,ecx
    return seed1


def main():
    say('== BATTLE-TAIL-EV R406 摘要（真字节直读·零桥 capstone）==')
    say('窗史＝本窗为 BATTLE-TAIL2-EV 前身（sess_3ad03c51·被调度判死实况续跑收口）；任务面 R402 沿留 ①②③④ '
        '已被 BATTLE-TAIL2-EV R403/R404 同面消费（对合一致）＝S1/S2/S3/S5 为独立复核钉并存归档；'
        'R406 落库增量＝S4 FUN_6f271290 体级（358 条＝R404 沿留① 半边）＋S5 FUN_6f275d90 核销 join '
        '（e0269:56 在档＝沿留① 另半边）；⑤ R398⑦照录＝运行期件不取')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    # ------------------------------------------------------------------
    say('')
    say('## S1 FUN_6f6a74c0 注册体全表（27 项挂点域首录＝R402 沿留① 增量）')
    pin(0x6f6a74c0, 6, '8b0d44d1be6f', 'S1 head mov ecx,[0x6fbed144]')
    pin(0x6f6a74c6, 5, 'bad803a56f', 'S1 首对 mov edx,0x6fa503d8')
    pin(0x6f6a74cb, 5, '6873656863', 'S1 首对 push id=0x63686573')
    pin_call(0x6f6a74d0, 0x6f18e490, 'S1 首对 call FUN_6f18e490')
    insns = disasm_body(0x6f6a74c0)
    pairs = []
    pending_edx = pending_push = None
    foreign = []
    ret_va = None
    for ins in insns:
        m, o = ins.mnemonic, ins.op_str
        if m == 'mov' and o == 'ecx, dword ptr [0x6fbed144]':
            continue
        elif m == 'mov' and o.startswith('edx, 0x'):
            pending_edx = int(o.split(', ')[1], 16)
        elif m == 'push' and o.startswith('0x'):
            pending_push = int(o, 16)
        elif m == 'call':
            t = call_target(ins)
            if t == 0x6f18e490:
                pairs.append((pending_edx, pending_push))
                pending_edx = pending_push = None
            else:
                foreign.append((ins.address, f'call {hex(t) if t else o}'))
        elif m == 'ret':
            ret_va = ins.address
        elif m == 'int3':
            pass  # 尾填充（extent 断言覆盖）
        else:
            foreign.append((ins.address, f'{m} {o}'))
    check(ret_va == 0x6f6a76f7, f'S1 ret 站 = {hex(ret_va) if ret_va else "None"} (期望 0x6f6a76f7)')
    check(len(insns) == 110 and insns[-1].address == 0x6f6a76f8 and insns[-1].mnemonic == 'int3',
          f'S1 extent = {len(insns)} 条·尾 int3@{hex(insns[-1].address)} (期望 110 条＝27×4+ret+尾 int3·int3@0x6f6a76f8)')
    check(len(pairs) == 27, f'S1 注册对数 = {len(pairs)} (期望 27)')
    check(len(foreign) == 0, f'S1 形态纯净（注册四联×27+ret 外外指令 = {foreign if foreign else 0}）')
    for i, (sp, pid) in enumerate(pairs):
        ch = bytes([pid & 0xff, (pid >> 8) & 0xff, (pid >> 16) & 0xff, (pid >> 24) & 0xff])
        nm = cstr(sp)
        say(f'  [{i:02d}] id=0x{pid:08x} BE\'{ch.decode("ascii", "replace")}\' ptr=0x{sp:08x} "{nm}"')
    say('  S1 定谳＝FUN_6f6a74c0（extent [0x6f6a74c0,0x6f6a76f8)·0x238 体）＝[0x6fbed144] '
        '注册表 populate 体：mov ecx,[0x6fbed144]; mov edx,<名串>; push <BE fourCC id>; '
        'call FUN_6f18e490 四联重复 27 次、止于 ret（形态纯净＝余零外指令·e0332 S2.1 配方）；'
        '27 项全表首录＝挂点域（chest/feet/foot/hand/head/origin/overhead/sprite/weapon/'
        'alternate/left/right/mount/rear/smart/first/second/third/fourth/fifth/sixth/small/'
        'medium/large/gold/rallypoint/eattree——attachment/挂点名词域）＝e0264:168 三件惰性 '
        'getter（AnimKind/AnimSub/AnimAttach→[0x6fbed140/144/148]）中 AnimSub 臂填充体；'
        '[0x6fbed144]＝e0279 ev29 管理对象 0x6fbed104 域平行子表（0x6fbed104+0x40＝+0x1c 桶基'
        '同构族·沿 e0264:168 三表连形）＝R402 沿留④ 表归属域 join；id＝名串前 4 字符 BE '
        'fourCC 惯形（+ply=0x2b706c79 同族·e0340/E-0319⑤）——业务名＝挂点（attachment '
        'point）名→id 注册域（AnimSub）')

    # ------------------------------------------------------------------
    say('')
    say('## S2 FUN_6f17a710 核销复核＋在档六组对拍向量模型复跑（R402 沿留①d 查库销案）')
    pin(0x6f17a710, 10, '538b1956beed7fed7f57', 'S2 head（push ebx;mov ebx,[ecx];push esi;mov esi,0x7fed7fed;push edi）')
    pin(0x6f17a75c, 1, 'c3', 'S2 ret @0x6f17a75c')
    for i, hx in enumerate(LUT_BYTE_HEX_16):
        pin(LUT_VA + i * 4, 4, hx, f'S2 LUT[{i}] (LE 存储序)')
    lut = list(struct.unpack('<16I', rd_raw(LUT_VA, 64)))
    vectors = [("'hfoo'", 0x68666f6f, 0xa526b637), ("'Hpal'", 0x4870616c, 0xfb0c865b),
               ("'ewsp'", 0x65777370, 0xe9f5c761), ("'uaco'", 0x7561636f, 0x48e5d3df),
               ("'Abgm'", 0x4162676d, 0x3d6b4db1), ('0', 0, 0x7fed7fed)]
    for name, vin, exp in vectors:
        got = hash4cc(vin, lut)
        check(got == exp,
              f'S2 模型对拍 {name} -> 0x{got:08x} (e0257 在档 0x{exp:08x})')
    ins2 = disasm_body(0x6f17a710)
    check(len(ins2) == 32 and ins2[-2].mnemonic == 'ret' and ins2[-1].mnemonic == 'int3'
          and ins2[-1].address == 0x6f17a75d,
          f'S2 体 31 条+尾 int3@{hex(ins2[-1].address)}（e0340④「31 条/77B」join＝76B 指令+1B int3）')
    say('  S2 定谳＝FUN_6f17a710＝HASHKEY_4CC::Hash fourCC 哈希核（31 条/77B·seed1=0x7fed7fed/'
        'seed2=0xeeeeeeee·逐字节自 [ecx] dword 低字节起移位取 b，循环体 seed1+=seed2→'
        'seed1^=LUT[b>>4]−LUT[b&0xf]→seed2=seed1+((seed2<<5)+b+seed2)+3，返 seed1；LUT 16 项 '
        '@0x6f964420 全钉）＝**核销 join**：e0257 增补七（16 项 LUT 全录＋uc_emu32 六组真字节'
        '向量对拍＋产品单源 attack_tail_slots::hash_4cc）＋e0340④（HASHKEY_4CC::Hash）＋'
        'e0278 复钉三档在档——本窗字节级复核（head/LUT/ret）＋按转录指令的纯 python 模型对在档'
        '六组向量 6/6 逐位一致＝转录与在档对拍双重成立；R402 沿留①d「体级沿留」＝沿留清单惯性'
        '照录（查库即闭）')

    # ------------------------------------------------------------------
    say('')
    say('## S3 0x6f713b20 阴影装载体全转录（80 条＝R402 沿留① 增量）')
    pin(0x6f713b20, 19, '558bec81ec0c010000a174a7b66f33c58945fc',
        'S3 head（SEH cookie 0x6fb6a774·0x10c 栈帧）')
    pin(0x6f713b3e, 5, '68ffffff7f', 'S3 push 0x7fffffff（容量界参）')
    pin(0x6f713b4f, 5, '689c91a56f', 'S3 push 0x6fa5919c（前缀串）')
    pin(0x6f713baa, 7, '8b47143bc1742f', 'S3 miss 臂 mov eax,[edi+0x14];cmp eax,ecx;je +0x2f')
    pin_call(0x6f713b55, 0x6f120634, 'S3 call CRT thunk 0x6f120634')
    pin_call(0x6f713b67, 0x6f12063a, 'S3 call CRT thunk 0x6f12063a')
    pin_call(0x6f713b79, 0x6f732d80, 'S3 call FUN_6f732d80（纹理缓存查·e0229:528 在档名）')
    pin_call(0x6f713b8b, 0x6f120694, 'S3 call CRT thunk 0x6f120694')
    pin_call(0x6f713b9b, 0x6f72c070, 'S3 call FUN_6f72c070（纹理缓存装·e0229:528 在档名）')
    pin_call(0x6f713bc2, 0x6f1205ce, 'S3 call Ordinal_403 thunk 0x6f1205ce')
    pin_call(0x6f713bd8, 0x6f120688, 'S3 call CRT thunk 0x6f120688')
    pin_call(0x6f713bed, 0x6f72f200, 'S3 call FUN_6f72f200')
    pin_call(0x6f713c01, 0x6f713920, 'S3 call FUN_6f713920（阴影贴印体·e0229/e0264 在档名）')
    pin_call(0x6f713c0e, 0x6f771125, 'S3 call FUN_6f771125（__security_check_cookie·R391 在档）')
    s29 = rd_raw(0x6fa5919c, 29)
    check(s29 == b'ReplaceableTextures\\Shadows\\\x00',
          f'S3 前缀串 0x6fa5919c = {s29!r} (期望 ReplaceableTextures\\Shadows\\+NUL)')
    ins3 = disasm_body(0x6f713b20)
    check(len(ins3) == 80 and ins3[-1].mnemonic == 'int3' and ins3[-1].address == 0x6f713c19,
          f'S3 extent = {len(ins3)} 条·尾 int3@{hex(ins3[-1].address)} (期望 80 条·int3@0x6f713c19)')
    for ins in ins3:
        t = call_target(ins)
        tag = f'  ; -> 0x{t:08x}' if t else ''
        say(f'  {ins.address:#08x}: {ins.bytes.hex():<20} {ins.mnemonic} {ins.op_str}{tag}')
    say('  S3 定谳＝FUN_6f713b20（extent [0x6f713b20,0x6f713c1a)·80 条·thiscall＋栈参(名,rec+0xc)'
        '·SEH cookie）＝阴影装载+贴印驱动体全形：拼串头（(0x7fffffff,0x6fa5919c="ReplaceableTextures'
        '\\Shadows\\")→CRT thunk 0x6f120634/0x6f12063a 拼名入 [ebp-0x108]）→[ebx+0x29c] 容器'
        'FUN_6f732d80 缓存查（e0229:528「前缀+名→纹理缓存」字节级坐实）→命中臂（[edi+0x14]=='
        '&[ebp-0x108] 名相等→[edi] 域操作）→miss 臂 FUN_6f72c070 装载（e0229 在档名·[edi]=esi/'
        '[edi+0x14]=串）→FUN_6f72f200→尾调 FUN_6f713920 贴印体（e0264:41「唯一 caller」join）'
        '→__security_check_cookie（FUN_6f771125·R391 EDGE-PUMP3-EV 定谳 join）＝R402 沿留①'
        '「0x6f713b20 深层体级沿留」闭；R401 效果双通道 0x6f76d720 第二跳同体（贴印族·e0279:1011 '
        'join 全对合）')

    # ------------------------------------------------------------------
    say('')
    say('## S4 FUN_6f271290 体级全转录（358 条＝R402 沿留③ 增量）')
    pin(0x6f271290, 20, '558bec6aff6808d08c6f64a1000000005083ec24',
        'S4 head（SEH·0x6f8cd008 handler·0x24 栈帧）')
    pin(0x6f2712a7, 7, 'a174a7b66f33c5', 'S4 mov eax,[0x6fb6a774];xor eax,ebp（cookie）')
    pin(0x6f2712bd, 5, 'a13842be6f', 'S4 mov eax,[0x6fbe4238]')
    pin(0x6f2712c2, 4, '0fb74028', 'S4 movzx eax,word[eax+0x28]（R401 S6「[0x6fbe4238]+word+0x28」字节级坐实）')
    pin_call(0x6f2712c9, 0x6f272380, 'S4 call FUN_6f272380（取记录·R401 S5 join）')
    pin(0x6f271309, 6, '8b15a840be6f', 'S4 mov edx,[0x6fbe40a8]（AGILE 句柄双表基·e0264:320/e0211:1159 在档）')
    pin(0x6f271325, 4, '833cc8fe', 'S4 cmp dword[eax+ecx*8],-2（-2 已销门·stride 8）')
    pin(0x6f27149a, 5, '687487b86f', 'S4 push 0x6fb88774（TD s___AUCUnitListNode·e0250:1690 同串族）')
    pin(0x6f271670, 7, '81790c6c67612b', "S4 cmp dword[ecx+0xc],0x2b61676c（'agl' 门）")
    pin_call(0x6f2714a0, 0x6f1205ce, 'S4 call Ordinal_403 thunk 0x6f1205ce（链摘除释放）')
    pin_call(0x6f2715f9, 0x6f2754b0, 'S4 call FUN_6f2754b0（R401 S5「\'lag+\' 门」宿主 join）')
    pin_call(0x6f27160d, 0x6f3599f0, 'S4 call FUN_6f3599f0（CGameUI 门·e0245:79 join）')
    scpp = cstr(0x6f974c2c)
    check(scpp == 'CSelectionWar3.cpp',
          f'S4 业务源串 0x6f974c2c = "{scpp}" (期望 CSelectionWar3.cpp)')
    ins4 = disasm_body(0x6f271290)
    tgt_count = {}
    for ins in ins4:
        t = call_target(ins)
        if t:
            tgt_count.setdefault(t, []).append(ins.address)
    expect_targets = {
        0x6f272380: 1, 0x6f64c5a0: 1, 0x6f358af0: 1, 0x6f274ae0: 1,
        0x6f635190: 2, 0x6f1205ce: 1, 0x6f358c30: 1, 0x6f274c30: 1,
        0x6f2754b0: 1, 0x6f3599f0: 1, 0x6f674250: 4,
    }
    got_targets = {t: len(s) for t, s in tgt_count.items()}
    check(got_targets == expect_targets,
          f'S4 call 靶集合 = { {hex(k): v for k, v in got_targets.items()} } '
          f'(期望 { {hex(k): v for k, v in expect_targets.items()} })')
    check(len(ins4) == 358 and ins4[-1].mnemonic == 'int3' and ins4[-1].address == 0x6f2716fe,
          f'S4 extent = {len(ins4)} 条·尾 int3@{hex(ins4[-1].address)} (期望 358 条·int3@0x6f2716fe)')
    for ins in ins4:
        t = call_target(ins)
        tag = f'  ; -> 0x{t:08x}' if t else ''
        say(f'  {ins.address:#08x}: {ins.bytes.hex():<20} {ins.mnemonic} {ins.op_str}{tag}')
    say('  S4 定谳＝FUN_6f271290（extent [0x6f271290,0x6f271700)·358 条·thiscall·SEH 0x6f8cd008）'
        '＝**CSelectionWar3 选集 realize 记录双链走查体**（R401 S6「SEH realize 族配套体」体级闭）：'
        '头段（[0x6fbe4238]+0x28 word 取值→[ebp-0x10]·FUN_6f272380 取记录→[ebp-0x2c]）→'
        '**段一 [this+0x1f4] 单链死清**（esi 链计数≤0 跳段二；逐节点 edi=[esi+8]→FUN_6f64c5a0'
        '→[edi+0xc] 句柄→[0x6fbe40a8] 双表解析（低路径 [edx+0x1c] 界+[/0xc] 表 stride 8/−2 已销门'
        '·bit31 高路径 [edx+0x3c] 界+[/0x2c] 表）→vt+0x100(slot64) 虚调 (0,4) 活门＋FUN_6f635190 '
        '门→不活臂＝链摘除（前驱重链+[/4] 清零+Ordinal_403(节点,TD s___AUCUnitListNode 0x6fb88774,'
        '−2,0) 释放 thunk 0x6f1205ce·e0250:1690 同族）+FUN_6f274c30＋脏旗 [ebp-0x1c]=1）→脏旗臂 '
        '（[ebp-0x1c]≠0∧[0x6fbe4f10]==0→FUN_6f358c30("CSelectionWar3.cpp"@0x6f974c2c,0x4ba)）'
        '→**段二 [this+0x1e4] AGILE 记录匹配走查**（[ebx+0x1e4]→[+0xc] 句柄→同双表解析→'
        '[+0xc]==0x2b61676c（\'agl\' 门·sete/cmovne）∧[esi+0x18]==[edi+0x10] cmove 匹配→'
        'FUN_6f2754b0（\'lag+\' 门宿主·R401 S5 join）→FUN_6f3599f0（CGameUI 门·e0245:79）条件臂）'
        '→尾段 FUN_6f674250×4 站（0x6f27169d/aa/be/cb 连续调用族）→fs:[0] 恢复 ret；'
        '头段 [0x6fbe4238]+word+0x28 与 R401 S6 在档读数字节级同站（0x6f2712bd/c2）')
    for t in sorted(tgt_count):
        sites = ', '.join(hex(s) for s in tgt_count[t])
        say(f'  S4 call 0x{t:08x} <- [{sites}]')

    # ------------------------------------------------------------------
    say('')
    say('## S5 核销 join 复钉（R402 沿留①②③ 查库已闭件）')
    pin_u32(0x6fb59478, 0x7f7fffff,
            'S5 [0x6fb59478] = FLT_MAX 常量槽（位型 0x7f7fffff＝IEEE754 单精度最大有限值·'
            'e0264:320「FLT_MAX，E-0250 钉值同址」在档读数吻合·本窗字节复核；'
            'e0231:1804 远 due 门/e0328:127 R2SW inf 判别同槽三域使用面 join）')
    pin(0x6f275d90, 10, '558bec6aff6819d58c6f',
        'S5 FUN_6f275d90 head（e0269:56 job b「快照收集」体在档·e0211:1159「调用时快照」'
        'e0250:189 三档 join·复钉＝核销）')
    pin(0x6f6bc900, 10, '558bec6aff68f803936f',
        'S5 FUN_6f6bc900 head（R398 ctor 全形在档 [0x6f6bc900,0x6f6bc9d1)·复钉＝核销）')
    say('  S5 定谳＝三件核销 join：FUN_6f6bc900（R398 CTARGET-TAIL-EV ctor 全形）／FUN_6f275d90'
        '（e0269:56 job b 快照体·组代理 [ECX+0xc] 成员链→动态数组+引用计数++）／[0x6fb59478]'
        '（FLT_MAX 0x7f800000 常量槽·e0264:320 钉值在档）＝R402 沿留② 值域半边闭（\'orp^\' 业务'
        '语义半边维持 e0211:183 边界不扩面）；**沿留④ [0x6fbed120]/[0x6fbed128] 表归属域与写方**'
        '＝e0279 ev29-a/c/d 全闭在档（replaceable 注册域完整模块带·管理对象 0x6fbed104 布局 '
        '{+0 vtable 0x6fa50184,+0x1c 桶基=DAT_6fbed120,+0x24 掩码=DAT_6fbed128}·全 .text 34 站'
        '全读形/33 站掩码读形/零直写站＝写侧经管理对象基址间接·GetOrAdd 核 FUN_6f6a4ce0 callers='
        '{FUN_6f6a2380,FUN_6f6a57b0}）＝本窗零重取核销（R402 效果双通道 FUN_6f6a67a0 桶查即此'
        '表＝两档同域 join；FUN_6f6a74c0 populate 的 [0x6fbed144]＝同管理对象域平行子表族）')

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
