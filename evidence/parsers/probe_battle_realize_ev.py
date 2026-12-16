#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-REALIZE-EV 探针（battle 台账 R407·纯取证零码）
— 零桥 capstone＋真字节直读 Game.dll（零 REA job；--write 双跑同哈希）。

任务面＝battle 台账 R406 沿留移交（R407 起）②③：
  ②选集 realize 域五 callee 体级全转录＝FUN_6f64c5a0／FUN_6f358af0／FUN_6f274ae0／
    FUN_6f274c30＋FUN_6f635190（R406 11 靶表第五件·沿留行四名外补齐「五」计数）。
    其中 FUN_6f64c5a0＝e0250 增补二十七/二十九在档（70B·0x6f64c5b8 +0x88 站·
    0x6f64c5ce FUN_6f218eb0 caller 站）＝join 复核钉不重转录。
  ③FUN_6f72f200 业务名定谳＝阴影图装载＋1 位 alpha 掩码生成体（唯一 caller
    0x6f713bed∈FUN_6f713b20 阴影纹理装载体·e0229:528 join）。

沿留①（FUN_6f674250×4 站宿主语义＋0x6fbe4f10 全局写方）与⑤（FUN_6f6a2380＝
e0279 域窗）不取；⑥⑦照录原样接转。

配方注记：钉值一律 dump 真字节复制（n/hex 配比坑·R402 七笔先例）；rel32 call 靶
capstone 绝对靶断言（口算禁令·R401 S10 配方）；E8 census 全段脚本扫描；宿主归属
序言回扫脚本化（55 8b ec 线性落点验证）；BSS 越界读按 rsz 界返空（R401 S9 配方）。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-realize-ev-20261216.txt')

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


def cstr(va, cap=96):
    s = rd_raw(va, cap)
    if not s:
        return None
    z = s.find(b'\x00')
    return s[:z].decode('ascii', 'replace')


def pin(va, n, expect_hex, label):
    got = rd_raw(va, n)
    check(got is not None and len(got) == n and got.hex() == expect_hex,
          f'{label} @0x{va:08x} n={n} = {got.hex() if got else "BSS/None"}')


def pin_call(va, expect_target, label):
    """E8 rel32 站靶解析断言（capstone 绝对靶·口算禁令）。"""
    b = rd_raw(va, 5)
    ok = len(b) == 5 and b[0] == 0xE8
    tgt = va + 5 + (struct.unpack_from('<i', b, 1)[0]) if ok else None
    check(ok and tgt == expect_target,
          f'{label} @0x{va:08x} rel32 -> {hex(tgt) if tgt is not None else "BSS/None"} (期望 {hex(expect_target)})')


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_body(va, cap_bytes=0x2000, cap_insns=800):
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


def body_extent(va):
    """返回 (不含 int3 条数, extent_end)。"""
    insns = disasm_body(va)
    real = [i for i in insns if i.mnemonic != 'int3']
    end = real[-1].address + real[-1].size if real else va
    return len(real), end


def e8_census(target):
    """全 .text（及全部已映射 raw 段）E8 rel32 普查：返回命中站列表。"""
    hits = []
    for sva, vsz, raw, rsz in SECS:
        code = DATA[raw:raw + rsz]
        n = len(code)
        for i in range(n - 4):
            if code[i] == 0xE8:
                rel = struct.unpack_from('<i', code, i + 1)[0]
                if sva + i + 5 + rel == target:
                    hits.append(sva + i)
    return hits


def backscan_host(va, window=0x600):
    """从 va 向前回扫 55 8b ec 序言，线性反汇编验证 va 落在体界内。"""
    code = rd_raw(va - window, window)
    base = va - window
    cands = []
    for i in range(len(code) - 3):
        if code[i:i + 3] == b'\x55\x8b\xec':
            cands.append(base + i)
    for c in reversed(cands):
        insns = disasm_body(c, cap_bytes=window + 0x40, cap_insns=2000)
        addrs = {ins.address for ins in insns}
        if va in addrs:
            return c
    return None


def main():
    say('== BATTLE-REALIZE-EV R407 摘要（真字节直读·零桥 capstone）==')
    say('任务面＝R406 沿留②（选集 realize 域五 callee 体级：6f64c5a0 join＋6f358af0/'
        '6f274ae0/6f274c30/6f635190 新转录）＋③（FUN_6f72f200 业务名定谳）；'
        '沿留①⑤不取⑥⑦照录接转')
    check(hashlib.sha256(DATA).hexdigest() == EXPECTED_SHA,
          f'Game.dll sha256 = {EXPECTED_SHA}')

    # ------------------------------------------------------------------
    say('')
    say('## S1 FUN_6f358af0 全形（12 条微体·extent [0x6f358af0,0x6f358b0b)）')
    pin(0x6f358af0, 8, '568bf133d233c9e8', 'S1 head push esi/mov esi,ecx/xor edx/xor ecx')
    pin_call(0x6f358af7, 0x6f34f3a0, 'S1 call FUN_6f34f3a0 (CGameUI 单例惰建 getter·E-0177/E-0213 join·(0,0) 参形)')
    pin(0x6f358afc, 2, '85c0', 'S1 test eax,eax')
    pin(0x6f358afe, 2, '7408', 'S1 je 0x6f358b08')
    pin(0x6f358b00, 1, '56', 'S1 push esi (arg=ecx 原参)')
    pin(0x6f358b01, 2, '8bc8', 'S1 mov ecx,eax (this=CGameUI)')
    pin_call(0x6f358b03, 0x6f34ed00, 'S1 call FUN_6f34ed00')
    pin(0x6f358b08, 2, '5ec3', 'S1 pop esi/ret')
    pin(0x6f358b0a, 1, 'cc', 'S1 int3')
    n1, e1 = body_extent(0x6f358af0)
    check(n1 == 12 and e1 == 0x6f358b0a, f'S1 extent 条数={n1} end={hex(e1)} (期望 12/0x6f358b0a·26B)')
    got = rd_raw(0x6f358b10, 4)
    check(got.hex() == '558bec56', f'S1 邻函数头 @0x6f358b10 = {got.hex()} (期望 558bec56·尾垫 int3 b0a..b0f)')
    # FUN_6f34ed00 全形（24 条·CGameUI thiscall ret 4·在局门控展示引用清理）
    pin_call(0x6f34ed06, 0x6f30e9a0, 'S1b FUN_6f34ed00 call FUN_6f30e9a0 (在局门·e0213:182 join)')
    pin(0x6f34ed0d, 2, '7529', 'S1b jne 0x6f34ed38（在局即返＝非在局面才执行）')
    pin(0x6f34ed10, 6, '8bbe20020000', 'S1b mov edi,[esi+0x220] (CGameUI+0x220 帧域)')
    pin_call(0x6f34ed19, 0x6f350bb0, 'S1b call FUN_6f350bb0 (帧校验)')
    pin(0x6f34ed22, 3, '8b470c', 'S1b mov eax,[edi+0xc]')
    pin(0x6f34ed25, 6, '8b8094010000', 'S1b mov eax,[eax+0x194] (+0x194 展示记录字段)')
    pin(0x6f34ed2b, 3, '3b4508', 'S1b cmp eax,[ebp+8] (==arg 命中)')
    pin_call(0x6f34ed32, 0x6f356e50, 'S1b call FUN_6f356e50 (回正常对局 UI·e0177/e0209 join)')
    pin(0x6f34ed3a, 3, 'c20400', 'S1b ret 4')
    n, e = body_extent(0x6f34ed00)
    check(n == 24, f'S1b FUN_6f34ed00 条数={n} (期望 24)')

    # ------------------------------------------------------------------
    say('')
    say('## S2 FUN_6f274ae0 全形（114 条·extent [0x6f274ae0,0x6f274c29)·ret 8）')
    say('  业务名＝异步子组移除体（fmt 串双录坐实）＝CSelectionWar3 [this+0x200] 子组链'
        '按粗匹配查找成员→FUN_6f326ba0 日志→链摘除→组计数--→空组二次日志→光标命中'
        '则 FUN_6f2758f0 重置')
    pin(0x6f274ae0, 7, '558bec83ec1453', 'S2 head (frame/ebx=arg1/esi=ecx this)')
    pin(0x6f274af0, 2, '85db', 'S2 test ebx,ebx (arg1 空门)')
    pin(0x6f274af5, 2, '33c0', 'S2 xor eax,eax (返 0 臂)')
    pin(0x6f274afb, 3, 'c20800', 'S2 ret 8 (空参出口)')
    pin_call(0x6f274b00, 0x6f66e6a0, 'S2 call FUN_6f66e6a0 (单位门→[ebp-0xc])')
    pin(0x6f274b08, 3, '8b4330', 'S2 mov eax,[ebx+0x30] ([arg1+0x30] 存 [ebp-0x10])')
    pin(0x6f274b0e, 6, '8d8600020000', 'S2 lea eax,[esi+0x200] (子组链容器)')
    pin(0x6f274b14, 3, '8b7004', 'S2 mov esi,[eax+4] (=[this+0x204] 头节点)')
    pin(0x6f274b23, 6, '0f8ef4000000', 'S2 jle 0x6f274c1d (链空跳尾)')
    pin(0x6f274b30, 2, '6a00', 'S2 push 0 (索引 0＝子组首单位)')
    pin(0x6f274b32, 3, '8d4e08', 'S2 lea ecx,[esi+8] (节点+8 子组对象)')
    pin_call(0x6f274b35, 0x6f272910, 'S2 call FUN_6f272910 (子组按索引取单位)')
    pin(0x6f274b3a, 4, '837df400', 'S2 cmp [ebp-0xc],0 (单位门)')
    pin(0x6f274b40, 2, '3bc3', 'S2 cmp eax,ebx (首单位==arg1 身份匹配)')
    pin(0x6f274b44, 4, '837d0c00', 'S2 cmp [ebp+0xc],0 (arg2)')
    pin(0x6f274b4d, 3, '394830', 'S2 cmp [eax+0x30],ecx (首单位+0x30 比对)')
    pin(0x6f274b59, 3, 'ff5008', 'S2 call [eax+8] (子组对象 vt+8 slot2 虚调精确匹配·arg=arg1)')
    pin(0x6f274b65, 3, '0f45c6', 'S2 cmovne eax,esi (walk next＝[节点+4])')
    pin(0x6f274b88, 2, '33d2', 'S2 xor edx,edx (移除日志语境)')
    pin(0x6f274b8a, 3, '8b4b30', 'S2 mov ecx,[ebx+0x30]')
    pin(0x6f274b94, 6, 'ffb0ac010000', 'S2 push [eax+0x1ac] (this+0x1ac)')
    pin(0x6f274b9a, 3, 'ff7310', 'S2 push [ebx+0x10]')
    pin(0x6f274b9d, 3, 'ff730c', 'S2 push [ebx+0xc]')
    pin_call(0x6f274ba0, 0x6f326ba0, 'S2 call FUN_6f326ba0 (R401 join「Sync remove dead」日志原语·#1)')
    pin(0x6f274ba6, 5, '68d84d976f', 'S2 push 0x6f974dd8 (fmt1)')
    pin_call(0x6f274bad, 0x6f273290, 'S2 call FUN_6f273290 (日志桩)')
    pin(0x6f274bb9, 4, '837e1800', 'S2 cmp [esi+0x18],0 (子组对象+0x10 单位数)')
    pin(0x6f274bc8, 6, '39870c020000', 'S2 cmp [edi+0x20c],eax (光标==子组?)')
    pin(0x6f274bd4, 3, '0f94c3', 'S2 sete bl')
    pin_call(0x6f274bd7, 0x6f271de0, 'S2 call FUN_6f271de0 (链摘除·ecx=&this+0x1fc)')
    pin(0x6f274bdc, 6, 'ff8f08020000', 'S2 dec [edi+0x208] (组计数--)')
    pin_call(0x6f274bfc, 0x6f326ba0, 'S2 call FUN_6f326ba0 (日志原语·#2·新组计数入参)')
    pin(0x6f274c02, 5, '68104e976f', 'S2 push 0x6f974e10 (fmt2)')
    pin_call(0x6f274c09, 0x6f273290, 'S2 call FUN_6f273290 (日志桩)')
    pin_call(0x6f274c17, 0x6f2758f0, 'S2 call FUN_6f2758f0 (光标重置·bl 门)')
    pin(0x6f274c1d, 3, '8b45fc', 'S2 mov eax,[ebp-4] (结果 0/1)')
    pin(0x6f274c25, 3, 'c20800', 'S2 ret 8')
    pin(0x6f274c28, 1, 'cc', 'S2 int3')
    n2, e2 = body_extent(0x6f274ae0)
    check(n2 == 114 and e2 == 0x6f274c28, f'S2 extent 条数={n2} end={hex(e2)} (期望 114/0x6f274c28·328B)')
    say('  S2 字符串/TD：')
    check(cstr(0x6f974dd8) == 'Async remove %-20s %x:%x from subgroup for player %d',
          f"S2 fmt1 @0x6f974dd8 = {cstr(0x6f974dd8)!r}")
    check(cstr(0x6f974e10) == 'Async remove empty subgroup %s %x:%x for player %d (subcount: %d)',
          f"S2 fmt2 @0x6f974e10 = {cstr(0x6f974e10)!r}")
    check(cstr(0x6fb88790) == '.?AUCSubgroupListNode@@',
          f'S2 TD 释放名 @0x6fb88790 = {cstr(0x6fb88790)} (CSubgroupListNode·R406 UnitListNode 0x6fb88774 兄弟)')
    check(cstr(0x6f974c2c) == 'CSelectionWar3.cpp', f'S2 源串 @0x6f974c2c = {cstr(0x6f974c2c)!r}')
    # 配套体
    pin(0x6f273290, 1, 'c3', 'S2c FUN_6f273290 = ret 桩（单条）')
    check(rd_raw(0x6f273291, 1).hex() == 'cc', 'S2c FUN_6f273290 尾 int3')
    pin(0x6f2758f0, 6, '8b8104020000', 'S2d FUN_6f2758f0 mov eax,[ecx+0x204]')
    pin(0x6f275901, 3, '83c008', 'S2d add eax,8 (首节点+8=首子组对象)')
    pin(0x6f275904, 6, '89810c020000', 'S2d mov [ecx+0x20c],eax (光标写站)')
    pin(0x6f27590a, 6, '3915104fbe6f', 'S2d cmp [0x6fbe4f10],edx (全局门·R406 沿留① 同址)')
    pin(0x6f275912, 5, '68b2060000', 'S2d push 0x6b2 (断言行 1714)')
    pin(0x6f275917, 5, 'ba2c4c976f', 'S2d mov edx,0x6f974c2c (CSelectionWar3.cpp)')
    pin_call(0x6f27591e, 0x6f358c30, 'S2d call FUN_6f358c30 (断言日志·R406 join)')
    pin(0x6f272910, 4, '558bec56', 'S2e FUN_6f272910 head')
    pin(0x6f272917, 3, '3b7110', 'S2e cmp esi,[ecx+0x10] (索引越界门＝子组对象+0x10 单位数)')
    pin(0x6f27291a, 2, '733c', 'S2e jae +0x3c')
    pin(0x6f27291e, 3, '8d7908', 'S2e lea edi,[ecx+8]')
    pin(0x6f272923, 3, '8b4f04', 'S2e mov ecx,[edi+4] (链头＝[子组+0xc])')
    pin(0x6f272930, 2, '3bd6', 'S2e cmp edx,esi (索引命中)')
    pin(0x6f27294c, 3, '8b5908', 'S2e mov ebx,[ecx+8] (命中＝链节点+8 单位)')
    pin(0x6f272958, 2, '33c0', 'S2e xor eax,eax (越界返 0)')
    # FUN_6f271de0（56 条·SEH·带标记 next 双链摘除＋CSubgroupListNode 释放）
    pin(0x6f271de0, 3, '558bec', 'S2f FUN_6f271de0 head')
    pin(0x6f271de3, 2, '6aff', 'S2f push -1 (SEH)')
    pin(0x6f271df3, 5, 'a174a7b66f', 'S2f cookie DAT_6fb6a774')
    pin(0x6f271e0d, 3, '8d4104', 'S2f lea eax,[ecx+4] (node==0→表头)')
    pin(0x6f271e20, 5, 'e8cbd5ffff', 'S2f call (下站解析)')
    call_6f26f3f0 = 0x6f271e20 + 5 + struct.unpack('<i', rd_raw(0x6f271e21, 4))[0]
    check(call_6f26f3f0 == 0x6f26f3f0, f'S2f rel32 -> {hex(call_6f26f3f0)} (期望 0x6f26f3f0·子组单位链清空体)')
    pin(0x6f271e30, 2, '7f04', 'S2f jg +4 (next 带标记)')
    pin(0x6f271e32, 2, 'f7d1', 'S2f not ecx (负值=尾标记按位取反)')
    pin(0x6f271e47, 6, 'c70600000000', 'S2f mov [esi],0 (prev 清)')
    pin(0x6f271e58, 5, '689087b86f', 'S2f push 0x6fb88790 (TD CSubgroupListNode)')
    pin(0x6f271e56, 2, '6afe', 'S2f push -2')
    pin_call(0x6f271e5e, 0x6f1205ce, 'S2f call 0x6f1205ce (Ordinal_403 释放 thunk·R406 join 同族)')

    # ------------------------------------------------------------------
    say('')
    say('## S3 FUN_6f274c30 全形（14 条·extent [0x6f274c30,0x6f274c57)·ret 4）')
    say('  业务名＝AGILE 记录命中释放体＝arg==[this+0x1e4] 命中→FUN_6f2718f0 释放→返 1')
    pin(0x6f274c30, 6, '558bec8b4508', 'S3 head (eax=arg)')
    pin(0x6f274c36, 2, '85c0', 'S3 test eax,eax')
    pin(0x6f274c3a, 6, '3b81e4010000', 'S3 cmp eax,[ecx+0x1e4] (AGILE 记录槽·R406 段二同槽)')
    pin_call(0x6f274c42, 0x6f2718f0, 'S3 call FUN_6f2718f0 (命中释放)')
    pin(0x6f274c47, 5, 'b801000000', 'S3 mov eax,1')
    pin(0x6f274c4d, 3, 'c20400', 'S3 ret 4 (命中出口)')
    pin(0x6f274c50, 2, '33c0', 'S3 xor eax,eax')
    pin(0x6f274c53, 3, 'c20400', 'S3 ret 4 (未命中出口)')
    pin(0x6f274c56, 1, 'cc', 'S3 int3')
    n3, e3 = body_extent(0x6f274c30)
    check(n3 == 14 and e3 == 0x6f274c56, f'S3 extent 条数={n3} end={hex(e3)} (期望 14/0x6f274c56·38B)')
    # FUN_6f2718f0（22 条·AGILE 记录释放：vt slot101 通知＋引用计数析构＋槽清零）
    pin(0x6f2718f0, 1, '56', 'S3b FUN_6f2718f0 push esi')
    pin(0x6f2718f1, 2, '8bf1', 'S3b mov esi,ecx')
    pin(0x6f2718f3, 6, '8b8ee4010000', 'S3b mov ecx,[esi+0x1e4]')
    pin(0x6f2718ff, 2, '6aff', 'S3b push -1')
    pin(0x6f271901, 2, '6a01', 'S3b push 1')
    pin(0x6f271909, 6, 'ff9094010000', 'S3b call [eax+0x194] (vt slot101 通知 (0,0,1,1,-1))')
    pin(0x6f271919, 3, 'ff4904', 'S3b dec [ecx+4] (记录引用计数--)')
    pin(0x6f271920, 2, 'ff10', 'S3b call [eax] (计数 0→vt[0] 析构)')
    pin(0x6f271922, 10, 'c786e401000000000000', 'S3b mov [esi+0x1e4],0 (槽清零)')
    pin(0x6f27192c, 1, '5e', 'S3b pop esi')
    pin(0x6f27192d, 1, 'c3', 'S3b ret')

    # ------------------------------------------------------------------
    say('')
    say('## S4 FUN_6f635190 全形（14 条微门·extent [0x6f635190,0x6f6351bb)·bare ret）')
    say('  业务名＝单位活门复合谓词＝[unit+0x2e] bit15 置位 ∧（非在局 ∨ [CGameState+0x34]'
        '+0x24 bit0 清）→1；否则 0＝R406 段一「活门」宿主')
    pin(0x6f635190, 5, 'b800800000', 'S4 mov eax,0x8000 (bit15)')
    pin(0x6f635195, 4, '6685412e', 'S4 test word [ecx+0x2e],ax')
    pin(0x6f635199, 2, '741d', 'S4 je 0x6f6351b8 (bit15 清→0)')
    pin_call(0x6f63519b, 0x6f30e9a0, 'S4 call FUN_6f30e9a0 (在局门·e0213:182 join)')
    pin(0x6f6351a2, 2, '740e', 'S4 je 0x6f6351b2 (非在局→1)')
    pin(0x6f6351a4, 5, 'a13842be6f', 'S4 mov eax,[0x6fbe4238] (CGameState 单例·e0257 增补七 join)')
    pin(0x6f6351a9, 3, '8b4034', 'S4 mov eax,[eax+0x34]')
    pin(0x6f6351ac, 4, 'f6402401', 'S4 test byte [eax+0x24],1')
    pin(0x6f6351b0, 2, '7506', 'S4 jne 0x6f6351b8 (bit 置→0)')
    pin(0x6f6351b2, 5, 'b801000000', 'S4 mov eax,1')
    pin(0x6f6351b8, 2, '33c0', 'S4 xor eax,eax')
    pin(0x6f6351ba, 1, 'c3', 'S4 ret')
    n4, e4 = body_extent(0x6f635190)
    check(n4 == 14 and e4 == 0x6f6351bb, f'S4 extent 条数={n4} end={hex(e4)} (期望 14/0x6f6351bb)')
    pin_call(0x6f271463, 0x6f635190, 'S4 走查站#1 @0x6f271463 ∈ FUN_6f271290 段一 (R406 join)')
    pin_call(0x6f271585, 0x6f635190, 'S4 走查站#2 @0x6f271585 ∈ FUN_6f271290 (R406 join)')

    # ------------------------------------------------------------------
    say('')
    say('## S5 FUN_6f64c5a0 join 复核（e0250 增补二十七/二十九在档·70B·不重转录）')
    n5, e5 = body_extent(0x6f64c5a0)
    check(n5 == 26 and e5 == 0x6f64c5e6, f'S5 extent 条数={n5} end={hex(e5)} (期望 26/0x6f64c5e6＝70B·e0250「70B」)')
    pin(0x6f64c5a0, 4, '558bec56', 'S5 head')
    pin(0x6f64c5b2, 6, '8d8e88000000', 'S5 lea ecx,[esi+0x88] (e0250:1746 「0x6f64c5b8∈FUN_6f64c5a0 70B」同站)')
    pin_call(0x6f64c5b8, 0x6f039860, 'S5 call FUN_6f039860 (+0x88 位选读)')
    pin_call(0x6f64c5ce, 0x6f218eb0, 'S5 call FUN_6f218eb0 (e0250:1802 caller 站 0x6f64c5ce join)')
    pin(0x6f64c5e3, 3, 'c20400', 'S5 ret 4 (尾)')

    # ------------------------------------------------------------------
    say('')
    say('## S6 FUN_6f72f200 全形（108 条·extent [0x6f72f200,0x6f72f33f)·ret 8·SEH）')
    say('  业务名定谳＝阴影图装载＋1 位 alpha 掩码生成体：FUN_6f6f0640 名字解析'
        '（E-0046 join 拼 .tga/.blp→FUN_6f6f0260 双格式装载）→记录 {+0 宽,+4 高}→'
        '掩码缓冲按对齐扩容（FUN_6f031430 取整/FUN_6f0355e0 扩容 {+0x10 cap,+0x14 用量,+0x18 指针}）'
        '→逐像素：BGRA[+3] alpha>0x80→掩码字节 0xFF 否则 0（sbb 极性）·索引＝源行'
        ' (height-1-y)×width+x→输出行 y·BGRA[+2]>0 记录 {+8 最右 x,+0xc 最下 y}'
        '→尾段 CImVector 像素缓冲 Ordinal_403 释放（TD .?AVCImVector@NTempest@@·'
        'Storm stpl.h 家族 e0176:10 join）；唯一 caller＝0x6f713bed∈FUN_6f713b20 '
        '阴影纹理装载体（e0229:528 join）')
    pin(0x6f72f200, 10, '558bec6aff68a82d936f', 'S6 head (SEH scope 0x6f932da8)')
    pin(0x6f72f217, 5, 'a174a7b66f', 'S6 cookie DAT_6fb6a774 (宿主 0x6f713b20 同 cookie 槽 join)')
    pin(0x6f72f228, 3, '8b750c', 'S6 mov esi,[ebp+0xc] (arg2=影图槽记录)')
    pin(0x6f72f240, 6, 'c70600000000', 'S6 mov [esi],0 (记录清零 ×4 站 240/46/4d/54)')
    pin(0x6f72f246, 7, 'c7460400000000', 'S6 mov [esi+4],0')
    pin(0x6f72f24d, 7, 'c7460800000000', 'S6 mov [esi+8],0')
    pin(0x6f72f254, 7, 'c7460c00000000', 'S6 mov [esi+0xc],0')
    pin(0x6f72f262, 3, '8b4d08', 'S6 mov ecx,[ebp+8] (arg1=路径 buf)')
    pin(0x6f72f268, 1, '50', 'S6 push eax (&[ebp-0x24] 像素描述出参)')
    pin(0x6f72f273, 1, '50', 'S6 push eax (&[ebp-0x14] 高出参)')
    pin(0x6f72f274, 3, '8d55f0', 'S6 lea edx,[ebp-0x10] (宽出参)')
    pin_call(0x6f72f277, 0x6f6f0640, 'S6 call FUN_6f6f0640 (名字解析→装载·E-0046 join)')
    pin(0x6f72f27e, 6, '0f8490000000', 'S6 je 0x6f72f314 (装载败→尾)')
    pin(0x6f72f28a, 2, '8906', 'S6 mov [esi],eax (记录+0=宽)')
    pin(0x6f72f28f, 3, '894604', 'S6 mov [esi+4],eax (记录+4=高)')
    pin(0x6f72f287, 3, '8b5de0', 'S6 mov ebx,[ebp-0x20] (图像字节数)')
    pin(0x6f72f292, 3, '3b5e14', 'S6 cmp ebx,[esi+0x14] (用量门)')
    pin(0x6f72f297, 3, '3b5e10', 'S6 cmp ebx,[esi+0x10] (容量门)')
    pin(0x6f72f29c, 3, '8b461c', 'S6 mov eax,[esi+0x1c] (对齐值·沿用)')
    pin_call(0x6f72f2aa, 0x6f031430, 'S6 call FUN_6f031430 (对齐取整)')
    pin(0x6f72f2b6, 3, 'f7750c', 'S6 div [ebp+0xc] (需求按对齐取整)')
    pin_call(0x6f72f2c8, 0x6f0355e0, 'S6 call FUN_6f0355e0 (掩码缓冲扩容·容器=&[esi+0x10])')
    pin(0x6f72f2cd, 3, '895e14', 'S6 mov [esi+0x14],ebx (用量=需求字节)')
    pin(0x6f72f2d5, 2, '7e3d', 'S6 jle 0x6f72f314 (高≤0→尾)')
    pin(0x6f72f2db, 2, '7e31', 'S6 jle 0x6f72f30e (宽≤0→尾)')
    pin(0x6f72f2e0, 3, '8b4604', 'S6 mov eax,[esi+4] (高)')
    pin(0x6f72f2e6, 2, '2bc3', 'S6 sub eax,ebx (行翻转：源行=高-1-y)')
    pin(0x6f72f2e9, 3, '0faf06', 'S6 imul eax,[esi] (×宽)')
    pin(0x6f72f2ee, 5, '807c810200', 'S6 cmp byte [ecx+eax*4+2],0 (BGRA[+2] 非零门)')
    pin(0x6f72f2f5, 3, '897e08', 'S6 mov [esi+8],edi (最右非零 x)')
    pin(0x6f72f2f8, 3, '895e0c', 'S6 mov [esi+0xc],ebx (最下非零 y)')
    pin(0x6f72f2fb, 2, 'b280', 'S6 mov dl,0x80 (alpha 门)')
    pin(0x6f72f2fd, 4, '3a548103', 'S6 cmp dl,byte [ecx+eax*4+3] (BGRA[+3])')
    pin(0x6f72f304, 2, '1ad2', 'S6 sbb dl,dl (alpha>0x80→0xFF 否则 0)')
    pin(0x6f72f307, 3, '881408', 'S6 mov byte [eax+ecx],dl (掩码写·基=[esi+0x18])')
    pin(0x6f72f31b, 2, '6a00', 'S6 push 0')
    pin(0x6f72f31d, 2, '6afe', 'S6 push -2')
    pin(0x6f72f31f, 5, '68ecdfb76f', 'S6 push 0x6fb7dfec (TD)')
    pin_call(0x6f72f325, 0x6f1205ce, 'S6 call 0x6f1205ce (Ordinal_403 像素缓冲释放 thunk)')
    pin(0x6f72f33b, 3, 'c20800', 'S6 ret 8')
    pin(0x6f72f33e, 1, 'cc', 'S6 int3')
    n6, e6 = body_extent(0x6f72f200)
    check(n6 == 108 and e6 == 0x6f72f33e, f'S6 extent 条数={n6} end={hex(e6)} (期望 108/0x6f72f33e·318B)')
    say('  S6 TD/标签/配套体：')
    check(cstr(0x6fb7dfec) == '.?AVCImVector@NTempest@@',
          f'S6 TD 名 @0x6fb7dfec = {cstr(0x6fb7dfec)} (CImVector·Storm stpl.h 家族 e0176:10 join)')
    pin(0x6fb7dfe4, 8, '9caaa56f00000000', 'S6 TD 结构头 {vftable 0x6fa5aa9c, spare 0}')
    pin(0x6f031436, 5, '3d00010000', 'S6a FUN_6f031430 cmp eax,0x100')
    pin(0x6f03145b, 7, 'c7410c00010000', 'S6a mov [ecx+0xc],0x100 (≥0x100 对齐钳＝[记录+0x1c]=0x100)')
    pin(0x6f0355f9, 2, '893e', 'S6b FUN_6f0355e0 mov [esi],edi (容器+0=容量)')
    pin(0x6f0355ef, 5, '68b4a8b76f', 'S6b push 0x6fb7a8b4 (分配器标签)')
    pin(0x6fb7a8b4, 3, '2e4500', 'S6b 标签字节 \'.E\' (短标签形·非 RTTI 长名形)')
    pin_call(0x6f0355fb, 0x6f12062e, 'S6b call 0x6f12062e (realloc thunk)')
    pin(0x6f03561f, 3, '397d08', 'S6b cmp [ebp+8],edi (min(旧用量,新容量) 拷贝门)')
    pin_call(0x6f03564b, 0x6f1205ce, 'S6b call 0x6f1205ce (旧缓冲释放)')
    pin(0x6f6f0640, 9, '558bec81ec10010000', 'S6c FUN_6f6f0640 head (E-0046 在档 join·不重转录)')
    pin(0x6f6f0649, 5, 'a174a7b66f', 'S6c cookie DAT_6fb6a774 (同槽三连)')

    # ------------------------------------------------------------------
    say('')
    say('## S7 caller 谱（E8 全段脚本普查＋序言回扫宿主归属）＋ realize 走查三站 join')
    targets = {0x6f358af0: 5, 0x6f274ae0: 3, 0x6f274c30: 3, 0x6f72f200: 1}
    host_expect = {
        0x6f358af0: {0x6f27133b: 0x6f271290, 0x6f274cf9: 0x6f274c60,
                     0x6f656db3: 0x6f656da0, 0x6f66ac4b: 0x6f66abd0,
                     0x6f67b909: 0x6f67b5b0},
        0x6f274ae0: {0x6f271361: 0x6f271290, 0x6f2743eb: 0x6f274330,
                     0x6f274e04: 0x6f274c60},
        0x6f274c30: {0x6f2715a2: 0x6f271290, 0x6f63d2f8: 0x6f63d2c0,
                     0x6f6a3d3a: 0x6f6a3bb0},
        0x6f72f200: {0x6f713bed: 0x6f713b20},
    }
    for t, expect_n in targets.items():
        hits = e8_census(t)
        check(sorted(hits) == sorted(host_expect[t].keys()),
              f'S7 FUN_{t:08x} E8 census 恰 {expect_n} 站 = ' + ' '.join(f'{h:#x}' for h in hits))
    for t, stations in host_expect.items():
        for site, host in stations.items():
            pin_call(site, t, f'S7 站 0x{site:08x} call 0x{t:08x}')
            h = backscan_host(site)
            check(h == host, f'S7 宿主回扫 0x{site:08x} ∈ FUN_{h:08x} (期望 FUN_{host:08x})')
    say('  S7 宿主语境注记：FUN_6f271290＝选集 realize 双链走查体（R406 join·本窗三体'
        '即其段一/段二 callee 面）；FUN_6f274c60（154 条·ret 0x10）＝死链 [this+0x1f4]'
        '查 arg1 记录→arg4≠0 时 vt slot101 (0,0,1,arg3,arg2) 通知→移除臂（两站调本窗'
        '两体）＝「死单位记录移除（带可选通知）」宿主；FUN_6f656da0＝死亡处理器'
        '（e0264:51 join）；FUN_6f67b5b0＝SetUnitOwner（R139 join）；FUN_6f66abd0'
        '（50 条）/FUN_6f63d2c0（45 条）/FUN_6f6a3bb0（167 条）＝宿主语义未析沿留')

    # ------------------------------------------------------------------
    say('')
    say(f'== 总计：{PASS} PASS / {FAIL} FAIL ==')
    if FAIL:
        say('!! 存在 FAIL——钉值与真字节不符，禁落库')
    return FAIL


if __name__ == '__main__':
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument('--write', action='store_true', help='写摘要文件')
    ap.add_argument('--check', action='store_true', help='与已写摘要比对（同哈希）')
    args = ap.parse_args()

    rc = main()

    blob = '\n'.join(LINES) + '\n'
    if args.write:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(blob)
        h = hashlib.sha256(blob.encode('utf-8')).hexdigest()
        print(f'[write] {SUMMARY_PATH} sha256 {h}')
    if args.check:
        old = open(SUMMARY_PATH, encoding='utf-8').read() if os.path.exists(SUMMARY_PATH) else ''
        same = old == blob
        h = hashlib.sha256(blob.encode('utf-8')).hexdigest()
        print(f'[check] same={same} sha256 {h}')
    sys.exit(1 if rc else 0)
