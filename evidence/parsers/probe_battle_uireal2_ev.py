#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
BATTLE-UIREAL2-EV 探针（battle 台账 R435·纯取证零码）
— 接棒判死窗 BATTLE-UIREAL-EV（sess_f53efeb0·零落库）留盘件 probe_battle_uireal_ev.py 复核合格接手完善：
  机械面（tile 逐站钉值/体界/sha/caller 表）原样保留＋标注按在档正名勘正＋接棒补钉 S5b/S6b/S8d/S8e/S10。
— 零桥 capstone＋真字节直读 Game.dll（零 REA job〔桥冷＝驱动未运行·零桥通道〕；--write 双跑同哈希）。

消费面＝R433 沿留⑤（R429④ 四度照录接转）「UI 域 realize 余臂三体 FUN_6f376020/6f375100/6f377960 体级」
＋沿留③「四直调容器语境＋本刀站宿主语境面」：

  - 分派体 FUN_6f3752c0（R394/R429 在档·本刀码域逐站平铺）＝头门 FUN_6f272380 零→返 0／FUN_6f651530 零→返 0／
    arg6|=FUN_6f392c10(this)；kind=arg3&0x3ff：bit0→FUN_6f375ea0（返 1 即返）→&0x280→FUN_6f376020（返 1 即返）
    →&0x18→FUN_6f375100（直返）→kind−2 两级跳表 {2,4,6,0x100}→FUN_6f377a50／0x20→FUN_6f377960／其余返 0。
    实参＝0x280 臂六栈参原样透传（arg6 取或后值）／0x18 臂 (arg2,arg3,arg4)／0x20 臂 (arg1,arg2,arg4,arg6)；
    arg2＝订单 id（e0213:320 调用形 join：FUN_6f3752c0(this,[rec+4],订单 id,[rec+0x10],0,ctx,光标信息)）。
  - FUN_6f376020（0x280 臂）[0x6f376020,0x6f37616d) 333B/113 条·ret 0x18·无 SEH
    ＝sel=[player+0x34]→ui=FUN_6f398520→btn=FUN_6f398950([ui+0x3c8],arg1,arg2)→三位旗字
    {bit1=(arg3&0x02000200)!=0；bit0=(arg3&0x02000200)==0∧FUN_6f0576f0(0)!=0；bit2=selector!=0}
    →selector=(btn?[btn+0x5b8]:arg6)∧(arg6!=0∨(arg3&0x400)==0)
    →计数包裹 FUN_6f359d40/FUN_6f358930（inc/dec [CGameUI+0x288]）内 selector?FUN_6f276740(sel;arg2,槽,arg4,arg5)
    :FUN_6f2762b0(同 4 参)→r!=0＝FUN_6f34fc10 命令错误提示返 0
    ／r==0＝FUN_6f3ae810(this;arg2,arg4,arg5,arg3,旗字) 发送体返 1。
  - FUN_6f375100（0x18 臂）[0x6f375100,0x6f375216) 278B/93 条·ret 0xc·SEH 0x6f8dc420
    ＝unit=FUN_6f2725e0(sel)→帧域=[ui+0x220]→FUN_6f6687d0(unit,arg1,&out) 引用对链匹配→out->vt[0x244]
    (arg1,槽,1)→r!=0＝错误提示／r==0＝FUN_6f3c3360(帧域,arg3)→FUN_6f3c4390 双字段 setter＋
    FUN_6f3c33e0(帧域;arg1,arg2,unit,out) CBuildMode slot3 事件处理体＋FUN_6f356ac0(ui,帧域,1) 模态菜单切换
    →out 引用释放→恒返 1。
  - FUN_6f377960（0x20 臂）[0x6f377960,0x6f377a4f) 239B/81 条·ret 0x10·无 SEH
    ＝selector=(arg2!=0xd00c6〔OrderId unroot·ORDER_TABLE〕)∧(btn?[btn+0x5b8]:arg4)
    →计数包裹内 selector?FUN_6f276490(sel;arg2,槽,arg3):FUN_6f276040(同 3 参)→r!=0＝错误提示返 0
    ／r==0＝FUN_6f3b4e60(命令栏,arg2)＋FUN_6f3599f0(0) 脏标 返 1（本臂零发送体调用）。
  - caller 站复核＝三臂各恰 1 个 E8 站、全在分派体 FUN_6f3752c0（0x6f375358/0x6f375385/0x6f3753d8）
    ·E9/imm32 全零；发送体 FUN_6f3ae810 E8 恰 3 站（FUN_6f376020／FUN_6f3770b0／FUN_6f3a1aa0）。
  - 容器语境面＝UI 域四容器全挂 CSelectMode slot3 路由器 FUN_6f3756a0（vt 0x6f98e0ec·本刀全形）：
    FUN_6f375810＝0x1a0065 臂（左键确认事件）；事件域三体挂 CTargetMode slot3 跳表 FUN_6f3a09b0
    （vt 0x6f98be80）：0x1a0066→FUN_6f3a5e40·0x1a0067→FUN_6f3a1620·0x10064→FUN_6f3a4af0；
    FUN_6f3770b0 两入口＝薄壳 FUN_6f376eb0（←FUN_6f377400＝路由器 0x1a0064 臂）＋FUN_6f39a0e0
    （this=[CGameUI+0x214] 帧·arg2==4 支）；FUN_6f376ef0＝点坐标 smart 预检体（6 caller 全在路由器臂）；
    [0x6fa4a614]=0xd0003（smart）12 站 4 宿主；FUN_6f376e40 静态零引用（E8/E9/imm32 三通道）。
标注勘正（死窗自拟名→在档正名）＝「锁/解锁」→计数包裹（e0333i）／「CBuildMode 注册体」→slot3 事件处理体
（e0313:929）／「迭代取物·能力链借出体」→引用对链匹配体（链员类型未证）／「ctx 装配」→光标信息读法体。
转录口径＝逐站全覆盖平铺（pins/calls/jccs 按地址序首尾相接覆盖整个码域·零空洞零重叠）
＋整体字节 sha256 锚＋capstone 条数/体界复核。零 War3.exe 启动/attach 零运行期探针 零视觉判读
零 unicorn/执行台 零 REA job。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'battle-uireal2-ev-r435.txt')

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
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


SECS = []  # (name, va, vsize, raw, rsize)


def load_sections(data):
    e = struct.unpack_from('<I', data, 0x3C)[0]
    nsec = struct.unpack_from('<H', data, e + 6)[0]
    optsz = struct.unpack_from('<H', data, e + 20)[0]
    base = struct.unpack_from('<I', data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, sva, rsz, raw = struct.unpack_from('<IIII', s, 8)
        SECS.append((name, base + sva, vsz, raw, rsz))


def va2off(data, qva):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= qva < sva + min(vsz, rsz):
            return raw + (qva - sva)
    raise SystemExit(f'VA 0x{qva:08x} 不在任何节内')


def sec_name(qva):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= qva < sva + max(vsz, rsz):
            return name
    return None


def rd(data, va, n):
    off = va2off(data, va)
    return data[off:off + n]


def rd32(data, va):
    return struct.unpack('<I', rd(data, va, 4))[0]


def text_sec():
    for s in SECS:
        if s[0] == '.text':
            return s
    raise SystemExit('no .text')


def scan_rel(data, code, target):
    name, tva, vsz, raw, rsz = text_sec()
    end = raw + rsz
    out = []
    i = raw
    while i < end - 5:
        if data[i] == code:
            rel = struct.unpack_from('<i', data, i + 1)[0]
            site = tva + (i - raw)
            if site + 5 + rel == target:
                out.append(site)
        i += 1
    return out


def scan_imm(data, target):
    pat = struct.pack('<I', target)
    out = []
    for name, sva, vsz, raw, rsz in SECS:
        j = data.find(pat, raw, raw + rsz)
        while j >= 0:
            out.append((name, sva + (j - raw)))
            j = data.find(pat, j + 1, raw + rsz)
    return out


def pin(data, va, expected_hex, msg):
    b = rd(data, va, len(expected_hex) // 2)
    check(b == bytes.fromhex(expected_hex), f'{msg}（@0x{va:08x} 期望 {expected_hex}·实际 {b.hex()}）')


def pin_int3(data, lo, hi, msg):
    b = rd(data, lo, hi - lo)
    check(b == b'\xcc' * (hi - lo), f'{msg}（[0x{lo:08x},0x{hi:08x}) 实际 {b.hex()}）')


def count_ins(data, va, maxb=0x8000):
    import capstone
    off = va2off(data, va)
    code = data[off:off + maxb]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    n = 0
    end = None
    for i in md.disasm(code, va):
        n += 1
        end = i.address + i.size
        if i.mnemonic == 'ret':
            nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return n, end


def tile(data, lo, hi, items, sec):
    """逐站全覆盖平铺：items 按地址序 (va, kind, payload[, note])；kind ∈ p/c/j/e/x。

    p＝字节钉；c＝E8 call→payload 目标；e＝E9 jmp→目标；j＝(opcode_hex, 目标) 相对跳；
    x＝(mnemonic, 目标) 相对跳（opcode 由 capstone 读出·用于 0f8x 形）。每项长度推进游标，
    末尾游标须恰等于 hi（零空洞零重叠）。
    """
    cur = lo
    for it in items:
        va, kind, payload = it[0], it[1], it[2]
        note = it[3] if len(it) > 3 else ''
        if va != cur:
            check(False, f'{sec} 平铺断链（游标 0x{cur:08x}≠项址 0x{va:08x}）')
            return
        if kind == 'p':
            ln = len(payload) // 2
            pin(data, va, payload, f'{sec} {note or "字节钉"}')
        elif kind == 'c':
            ln = 5
            b = rd(data, va, 5)
            ok = b[0] == 0xE8 and va + 5 + struct.unpack_from('<i', b, 1)[0] == payload
            check(ok, f'{sec} call→0x{payload:08x} {note}（实际 {b.hex()}）')
        elif kind == 'e':
            ln = 5
            b = rd(data, va, 5)
            ok = b[0] == 0xE9 and va + 5 + struct.unpack_from('<i', b, 1)[0] == payload
            check(ok, f'{sec} jmp→0x{payload:08x} {note}（实际 {b.hex()}）')
        elif kind == 'j':
            op, target = payload
            ln = len(op) // 2 + (4 if len(op) == 4 else 1)
            b = rd(data, va, ln)
            rel = struct.unpack_from('<b' if ln - len(op) // 2 == 1 else '<i', bytes(b[len(op) // 2:]), 0)[0]
            ok = b[:len(op) // 2].hex() == op and va + ln + rel == target
            check(ok, f'{sec} 相对跳 {op}→0x{target:08x} {note}（实际 {b.hex()}）')
        elif kind == 'x':
            mn, target = payload
            import capstone
            off = va2off(data, va)
            md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
            md.detail = True
            i = next(md.disasm(data[off:off + 8], va))
            ln = i.size
            ok = i.mnemonic == mn and i.operands and i.op_str.startswith('0x') and int(i.op_str, 16) == target
            check(ok, f'{sec} 相对跳 {mn}→0x{target:08x} {note}（实际 {i.mnemonic} {i.op_str}）')
        else:
            raise SystemExit(f'bad kind {kind}')
        cur += ln
    check(cur == hi, f'{sec} 平铺收口（游标 0x{cur:08x} 应＝0x{hi:08x}）')


def sha_pin(data, lo, hi, sha, msg):
    got = hashlib.sha256(rd(data, lo, hi - lo)).hexdigest()
    check(got == sha, f'{msg} 整体字节 sha256（期望 {sha[:16]}…·实际 {got[:16]}…）')


def body(data, sec, lo, hi, nins, seh, nxt, sha, items, ret_hex):
    say('')
    say(f'── {sec} FUN_{lo:08x} 全形（逐站平铺）──')
    sha_pin(data, lo, hi, sha, f'{sec} FUN_{lo:08x}')
    tile(data, lo, hi, items, sec)
    if seh is None:
        check(rd(data, lo, 3) == b'\x55\x8b\xec' and rd(data, lo + 3, 1) != b'\x6a', f'{sec} 无 SEH 序言形')
    else:
        check(rd32(data, lo + 6) == seh, f'{sec} SEH imm32（期望 0x{seh:08x}·实际 0x{rd32(data, lo + 6):08x}）')
    n, endva = count_ins(data, lo)
    check(n == nins, f'{sec} 条数（期望 {nins}·实际 {n}）')
    check(endva == hi, f'{sec} 体界（期望 0x{hi:08x}·实际 0x{endva:08x}）')
    check(rd(data, hi - len(ret_hex) // 2, len(ret_hex) // 2).hex() == ret_hex, f'{sec} 尾 {ret_hex}')
    pin_int3(data, hi, nxt, f'{sec} 体尾 int3 填充')
    pin(data, nxt, '558bec', f'{sec} 邻体头 0x{nxt:08x}')
    calls = [(it[0], it[2]) for it in items if it[1] == 'c']
    say(f'[PASS] {sec} 体=[0x{lo:08x},0x{hi:08x}) {hi - lo}B/{nins} 条·尾 {ret_hex}'
        + (f'·SEH 0x{seh:08x}' if seh else '·无 SEH')
        + f'·E8 站 {len(calls)}＝' + ' '.join(f'{a - lo:03x}→{t:08x}' for a, t in calls))


# ── S1 FUN_6f376020（0x280 臂）──
I_6020 = [
    (0x6f376020, 'p', '558bec83ec10', '序言（无 SEH）'),
    (0x6f376026, 'p', '538bd9', 'push ebx; mov ebx,ecx（this）'),
    (0x6f376029, 'p', '8b0d3842be6f', 'mov ecx,[0x6fbe4238]（CGameState）'),
    (0x6f37602f, 'p', '5657', 'push esi; push edi'),
    (0x6f376031, 'p', '895df0', '[ebp-0x10]=this'),
    (0x6f376034, 'p', '0fb7412850', 'movzx eax,word[ecx+0x28]（本机槽）; push eax'),
    (0x6f376039, 'c', 0x6f1c3330, '槽表取器'),
    (0x6f37603e, 'p', '8bcb', 'mov ecx,ebx'),
    (0x6f376040, 'p', '8b40348945fc', 'mov eax,[eax+0x34]（选集容器）; [ebp-4]=eax'),
    (0x6f376046, 'c', 0x6f398520, 'CGameUI 取器'),
    (0x6f37604b, 'p', 'ff750c8945f4ff7508', 'push arg2; [ebp-0xc]=CGameUI; push arg1'),
    (0x6f376054, 'p', '8b88c8030000', 'mov ecx,[eax+0x3c8]（命令栏）'),
    (0x6f37605a, 'c', 0x6f398950, '查按钮'),
    (0x6f37605f, 'p', '8b5d108bf0', 'ebx=arg3; esi=btn'),
    (0x6f376064, 'p', 'f7c300020002', 'test ebx,0x02000200'),
    (0x6f37606a, 'j', ('75', 0x6f376087), 'jne'),
    (0x6f37606c, 'p', '33c9c745f800000000', 'xor ecx,ecx; [ebp-8]=0'),
    (0x6f376075, 'c', 0x6f0576f0, '模态窗查询(0)'),
    (0x6f37607a, 'p', '85c07410', 'test eax,eax; je'),
    (0x6f37607e, 'p', 'c7450801000000eb0e', '[ebp+8]=1（arg1 槽覆写）; jmp'),
    (0x6f376087, 'p', 'c745f801000000', '[ebp-8]=1'),
    (0x6f37608e, 'p', 'c7450800000000', '[ebp+8]=0'),
    (0x6f376095, 'p', '8b451c85f67408', 'eax=arg6; test esi,esi; je'),
    (0x6f37609c, 'p', '8bb6b8050000eb02', 'esi=[btn+0x5b8]; jmp'),
    (0x6f3760a4, 'p', '8bf0', 'esi=arg6'),
    (0x6f3760a6, 'p', '85c07404', 'test eax,eax（arg6）; je'),
    (0x6f3760aa, 'p', '33c9eb08', 'xor ecx,ecx; jmp'),
    (0x6f3760ae, 'p', '8bcb81e100040000', 'mov ecx,ebx; and ecx,0x400'),
    (0x6f3760b6, 'p', '33c085c90f94c023f0', 'xor eax,eax; test ecx,ecx; sete al; and esi,eax（selector）'),
    (0x6f3760bf, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3760c4, 'p', 'a13842be6f', 'mov eax,[0x6fbe4238]'),
    (0x6f3760c9, 'p', '8b7d188b5d148b4dfc0fb74028', 'edi=arg5; ebx=arg4; ecx=选集容器; eax=槽'),
    (0x6f3760d6, 'p', '5753508b450c50', 'push arg5; push arg4; push 槽; push arg2'),
    (0x6f3760dd, 'p', '85f67407', 'test esi,esi; je'),
    (0x6f3760e1, 'c', 0x6f276740, 'selector!=0→guard 形'),
    (0x6f3760e6, 'j', ('eb', 0x6f3760ed), 'jmp'),
    (0x6f3760e8, 'c', 0x6f2762b0, 'selector==0→cls1 直读形'),
    (0x6f3760ed, 'p', '894518', '[ebp+0x18]=r'),
    (0x6f3760f0, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
    (0x6f3760f5, 'p', '837d18007436', 'cmp [ebp+0x18],0; je'),
    (0x6f3760fb, 'p', '8b4dfc', 'mov ecx,[ebp-4]（选集容器）'),
    (0x6f3760fe, 'c', 0x6f272380, '主选单位 [+0x1e0]'),
    (0x6f376103, 'p', '8bf08bce', 'esi=unit; mov ecx,esi'),
    (0x6f376107, 'c', 0x6f668890, '归属取器'),
    (0x6f37610c, 'p', '8b4e30ffb060020000', 'mov ecx,[esi+0x30]; push [owner+0x260]'),
    (0x6f376115, 'c', 0x6f668e40, '种族取器（ret 无清理）'),
    (0x6f37611a, 'p', '8b4df450ff7518', 'mov ecx,[ebp-0xc]（CGameUI）; push 种族; push r'),
    (0x6f376121, 'c', 0x6f34fc10, '命令错误提示（ret 0xc）'),
    (0x6f376126, 'p', '5f5e33c05b8be55dc21800', '错误尾：返 0'),
    (0x6f376131, 'p', '33c9b801000000394d080f45c8', '旗 bit0=([ebp+8]!=0)'),
    (0x6f37613e, 'p', '85f6740383c904', '旗 bit2=(selector!=0)'),
    (0x6f376145, 'p', '837df800740383c902', '旗 bit1=([ebp-8]!=0)'),
    (0x6f37614e, 'p', '51ff75108b4df05753ff750c', 'push 旗; push arg3; ecx=this; push arg5; push arg4; push arg2'),
    (0x6f37615a, 'c', 0x6f3ae810, '发送体（ret 0x14）'),
    (0x6f37615f, 'p', '5f5eb8010000005b8be55dc21800', '发送尾：返 1'),
]

# ── S2 FUN_6f375100（0x18 臂）──
I_5100 = [
    (0x6f375100, 'p', '558bec6aff6820c48d6f', '序言+SEH 0x6f8dc420'),
    (0x6f37510a, 'p', '64a1000000005083ec10535657', 'fs:[0] 入栈; sub esp,0x10; push ebx/esi/edi'),
    (0x6f375117, 'p', 'a174a7b66f33c5508d45f464a300000000', 'cookie 0x6fb6a774; SEH 链安装'),
    (0x6f375128, 'p', '8bc18945e4', 'mov eax,ecx; [ebp-0x1c]=this'),
    (0x6f37512d, 'c', 0x6f398520, 'CGameUI 取器'),
    (0x6f375132, 'p', '8b353842be6f8bd88bce895de8', 'esi=CGameState; ebx=CGameUI; [ebp-0x18]=CGameUI'),
    (0x6f37513f, 'p', '0fb7562852', 'movzx edx,word[esi+0x28]; push edx'),
    (0x6f375144, 'c', 0x6f1c3330, '槽表取器'),
    (0x6f375149, 'p', '8b4834', 'mov ecx,[eax+0x34]（选集容器）'),
    (0x6f37514c, 'c', 0x6f2725e0, '选集首单位取器（[sel+0x20c] 链·e0213:321 unit= 读法 join）'),
    (0x6f375151, 'p', '8b9b200200008bf8', 'ebx=[CGameUI+0x220]; edi=unit'),
    (0x6f375159, 'p', '0fb746288945ecc745f0000000008b7508', '[ebp-0x14]=槽; [ebp-0x10]=0; esi=arg1'),
    (0x6f37516a, 'p', '8d45f050568bcf', 'push &[ebp-0x10]; push arg1; ecx=unit'),
    (0x6f375171, 'p', 'c745fc01000000', '[ebp-4]=1'),
    (0x6f375178, 'c', 0x6f6687d0, 'unit+0x1dc 引用对链逐员匹配体（vt+0x21c(arg1) 谓词＋is-a 门·ret 8）'),
    (0x6f37517d, 'p', '8b4df085c9', 'ecx=out; test ecx,ecx'),
    (0x6f375182, 'j', ('74', 0x6f3751e9), 'je'),
    (0x6f375184, 'p', '8b016a01ff75ec56', 'eax=[out]; push 1; push 槽; push arg1'),
    (0x6f37518c, 'p', 'ff9044020000', 'call [eax+0x244]（间接）'),
    (0x6f375192, 'p', '8bf085f6', 'esi=r; test esi,esi'),
    (0x6f375196, 'j', ('74', 0x6f3751b9), 'je'),
    (0x6f375198, 'p', '8bcf', 'mov ecx,edi'),
    (0x6f37519a, 'c', 0x6f668890, '归属取器'),
    (0x6f37519f, 'p', '8b4f30ffb060020000', 'mov ecx,[edi+0x30]; push [owner+0x260]'),
    (0x6f3751a8, 'c', 0x6f668e40, '种族取器'),
    (0x6f3751ad, 'p', '8b4de85056', 'mov ecx,[ebp-0x18]; push 种族; push r'),
    (0x6f3751b2, 'c', 0x6f34fc10, '命令错误提示'),
    (0x6f3751b7, 'j', ('eb', 0x6f3751e6), 'jmp'),
    (0x6f3751b9, 'p', 'ff75108bcb', 'push arg3; ecx=ebx'),
    (0x6f3751be, 'c', 0x6f3c3360, '尾跳薄壳→FUN_6f3c4390（this=[this+0xc]）'),
    (0x6f3751c3, 'p', 'ff75f08bcb57ff750cff7508', 'push out; ecx=ebx; push unit; push arg2; push arg1'),
    (0x6f3751cf, 'c', 0x6f3c33e0, 'CBuildMode slot3 事件处理体（e0313:929 join·ret 0x10）'),
    (0x6f3751d4, 'p', '8b4de46a0153', 'mov ecx,this; push 1; push ebx'),
    (0x6f3751da, 'c', 0x6f398520, 'CGameUI 取器（实参归 FUN_6f356ac0）'),
    (0x6f3751df, 'p', '8bc8', 'mov ecx,eax'),
    (0x6f3751e1, 'c', 0x6f356ac0, '模态切换体（ret 8）'),
    (0x6f3751e6, 'p', '8b4df0', 'mov ecx,[ebp-0x10]'),
    (0x6f3751e9, 'p', 'c745fcffffffff85c97409', '[ebp-4]=-1; test ecx,ecx; je'),
    (0x6f3751f4, 'p', 'ff4904', 'dec [ecx+4]'),
    (0x6f3751f7, 'j', ('75', 0x6f3751fd), 'jne'),
    (0x6f3751f9, 'p', '8b01ff10', 'mov eax,[ecx]; call [eax]（释放）'),
    (0x6f3751fd, 'p', 'b8010000008b4df464890d00000000595f5e5b8be55dc20c00', '返 1 尾+SEH 链复原'),
]

# ── S3 FUN_6f377960（0x20 臂）──
I_7960 = [
    (0x6f377960, 'p', '558bec83ec10568bf1', '序言（无 SEH）; push esi; mov esi,ecx'),
    (0x6f377969, 'p', '8b0d3842be6f57', 'mov ecx,[0x6fbe4238]; push edi'),
    (0x6f377970, 'p', '0fb7412850', 'movzx eax,word[ecx+0x28]; push eax'),
    (0x6f377975, 'c', 0x6f1c3330, '槽表取器'),
    (0x6f37797a, 'p', '8bce8b7834897df8', 'mov ecx,esi; edi=选集容器; [ebp-8]=edi'),
    (0x6f377982, 'c', 0x6f398520, 'CGameUI 取器'),
    (0x6f377987, 'p', '8bce8b80c80300008945f0', 'mov ecx,esi; [ebp-0x10]=[CGameUI+0x3c8]（命令栏）'),
    (0x6f377992, 'p', 'a13842be6f0fb740288945fc', 'mov eax,[0x6fbe4238]; movzx 槽; [ebp-4]=槽'),
    (0x6f37799e, 'c', 0x6f398520, 'CGameUI 取器'),
    (0x6f3779a3, 'p', '8b750c56ff7508', 'esi=arg2; push arg2; push arg1'),
    (0x6f3779aa, 'p', '8b88c80300008945f4', 'mov ecx,[eax+0x3c8]; [ebp-0xc]=CGameUI'),
    (0x6f3779b3, 'c', 0x6f398950, '查按钮'),
    (0x6f3779b8, 'p', '85c0', 'test eax,eax'),
    (0x6f3779ba, 'j', ('74', 0x6f3779c4), 'je'),
    (0x6f3779bc, 'p', '8b80b8050000', 'mov eax,[eax+0x5b8]'),
    (0x6f3779c2, 'j', ('eb', 0x6f3779c7), 'jmp'),
    (0x6f3779c4, 'p', '8b4514', 'mov eax,arg4'),
    (0x6f3779c7, 'p', '5333db', 'push ebx; xor ebx,ebx'),
    (0x6f3779ca, 'p', '3b3584a6a46f0f95c323d8', 'cmp esi,[0x6fa4a684]; setne bl; and ebx,eax（selector）'),
    (0x6f3779d5, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3779da, 'p', '85db8bcf5b', 'test ebx,ebx; mov ecx,edi; pop ebx'),
    (0x6f3779df, 'p', 'ff7510ff75fc56', 'push arg3; push 槽; push arg2'),
    (0x6f3779e6, 'j', ('74', 0x6f3779ef), 'je'),
    (0x6f3779e8, 'c', 0x6f276490, 'selector!=0→guard 形'),
    (0x6f3779ed, 'j', ('eb', 0x6f3779f4), 'jmp'),
    (0x6f3779ef, 'c', 0x6f276040, 'selector==0→直读形'),
    (0x6f3779f4, 'p', '8bf8', 'mov edi,eax'),
    (0x6f3779f6, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
    (0x6f3779fb, 'p', '85ff', 'test edi,edi'),
    (0x6f3779fd, 'j', ('74', 0x6f377a32), 'je'),
    (0x6f3779ff, 'p', '8b4df8', 'mov ecx,[ebp-8]（选集容器）'),
    (0x6f377a02, 'c', 0x6f272380, '主选单位'),
    (0x6f377a07, 'p', '8bf08bce', 'esi=unit; mov ecx,esi'),
    (0x6f377a0b, 'c', 0x6f668890, '归属取器'),
    (0x6f377a10, 'p', '8b4e30ffb060020000', 'mov ecx,[esi+0x30]; push [owner+0x260]'),
    (0x6f377a19, 'c', 0x6f668e40, '种族取器'),
    (0x6f377a1e, 'p', '8b4df45057', 'mov ecx,[ebp-0xc]; push 种族; push r'),
    (0x6f377a23, 'c', 0x6f34fc10, '命令错误提示'),
    (0x6f377a28, 'p', '5f33c05e8be55dc21000', '错误尾：返 0'),
    (0x6f377a32, 'p', '8b4df056', 'mov ecx,[ebp-0x10]（命令栏）; push arg2'),
    (0x6f377a36, 'c', 0x6f3b4e60, '命令栏侧体（e0333:299 肖像总调度二站之一·ret 4）'),
    (0x6f377a3b, 'p', '33c9', 'xor ecx,ecx'),
    (0x6f377a3d, 'c', 0x6f3599f0, 'CGameUI 取器→FUN_6f354fc0(CGameUI,0) 脏标（E-0255 join）'),
    (0x6f377a42, 'p', '5fb8010000005e8be55dc21000', '受理尾：返 1'),
]

# ── S4 分派体 FUN_6f3752c0 码域逐站平铺（caller 站复核）──
I_52C0 = [
    (0x6f3752c0, 'p', '558bec51568bf1', '序言; esi=this'),
    (0x6f3752c7, 'p', '8b0d3842be6f', 'mov ecx,[0x6fbe4238]'),
    (0x6f3752cd, 'p', '0fb7412850', 'movzx 槽; push'),
    (0x6f3752d2, 'c', 0x6f1c3330, '槽表取器'),
    (0x6f3752d7, 'p', '8b4834', 'mov ecx,[eax+0x34]'),
    (0x6f3752da, 'c', 0x6f272380, '主选单位'),
    (0x6f3752df, 'p', '85c0', 'test eax,eax'),
    (0x6f3752e1, 'j', ('75', 0x6f3752ec), 'jne'),
    (0x6f3752e3, 'p', '33c05e8be55dc21800', '返 0 尾（选集头门）'),
    (0x6f3752ec, 'p', '8bc8', 'mov ecx,eax'),
    (0x6f3752ee, 'c', 0x6f651530, '第二头门'),
    (0x6f3752f3, 'p', '85c0', 'test eax,eax'),
    (0x6f3752f5, 'j', ('74', 0x6f3752e3), 'je'),
    (0x6f3752f7, 'p', '53578bce', 'push ebx; push edi; mov ecx,esi'),
    (0x6f3752fb, 'c', 0x6f392c10, '位 OR 源'),
    (0x6f375300, 'p', '8b4d108bd98b551c', 'ecx=arg3; ebx=ecx; edx=arg6'),
    (0x6f375308, 'p', '81e3ff030000', 'and ebx,0x3ff（kind）'),
    (0x6f37530e, 'p', '8b7d140bd08b450c89551c', 'edi=arg4; or edx,eax; eax=arg2; arg6 槽回写'),
    (0x6f375319, 'p', 'c745fc00000000', '[ebp-4]=0'),
    (0x6f375320, 'p', 'f6c301', 'test bl,1'),
    (0x6f375323, 'j', ('74', 0x6f375344), 'je'),
    (0x6f375325, 'p', '52575150', 'push arg6; push arg4; push arg3; push arg2'),
    (0x6f375329, 'p', 'ff7508', 'push arg1'),
    (0x6f37532c, 'p', '8bce', 'mov ecx,esi'),
    (0x6f37532e, 'c', 0x6f375ea0, 'bit0 臂（R429⑥-b）'),
    (0x6f375333, 'p', '8945fc', '[ebp-4]=eax'),
    (0x6f375336, 'p', '83f801', 'cmp eax,1'),
    (0x6f375339, 'j', ('74', 0x6f375367), 'je'),
    (0x6f37533b, 'p', '8b450c8b4d108b551c', 'eax=arg2; ecx=arg3; edx=arg6'),
    (0x6f375344, 'p', 'f7c380020000', 'test ebx,0x280'),
    (0x6f37534a, 'j', ('74', 0x6f37535f), 'je'),
    (0x6f37534c, 'p', '52ff7518575150ff75088bce', '0x280 臂 push 序（arg6,arg5,arg4,arg3,arg2,arg1）; mov ecx,esi'),
    (0x6f375358, 'c', 0x6f376020, '0x280 臂'),
    (0x6f37535d, 'j', ('eb', 0x6f375362), 'jmp'),
    (0x6f37535f, 'p', '8b45fc', 'mov eax,[ebp-4]'),
    (0x6f375362, 'p', '83f801', 'cmp eax,1'),
    (0x6f375365, 'j', ('75', 0x6f375375), 'jne'),
    (0x6f375367, 'p', '5f5bb8010000005e8be55dc21800', '返 1 尾'),
    (0x6f375375, 'p', 'f6c318', 'test bl,0x18'),
    (0x6f375378, 'j', ('74', 0x6f375393), 'je'),
    (0x6f37537a, 'p', '8b45108bce57508b450c50', '0x18 臂实参（arg3,arg4,arg2）; mov ecx,esi'),
    (0x6f375385, 'c', 0x6f375100, '0x18 臂'),
    (0x6f37538a, 'p', '5f5b5e8be55dc21800', '0x18 臂尾（透传返值）'),
    (0x6f375393, 'p', '83c3fe81fbfe000000', 'add ebx,-2; cmp ebx,0xfe'),
    (0x6f37539c, 'j', ('77', 0x6f3753e6), 'ja'),
    (0x6f37539e, 'p', '0fb6830054376f', 'movzx eax,byte[ebx+0x6f375400]'),
    (0x6f3753a5, 'p', 'ff2485f453376f', 'jmp [eax*4+0x6f3753f4]'),
    (0x6f3753ac, 'p', 'ff75188b45108bce57508b450c50ff7508', 'case0 实参（arg5,arg3,arg4,arg2,arg1）; mov ecx,esi'),
    (0x6f3753bd, 'c', 0x6f377a50, 'case0'),
    (0x6f3753c2, 'p', '5f5b5e8be55dc21800', 'case0 尾'),
    (0x6f3753cb, 'p', 'ff751c8b450c8bce5750ff7508', 'case1 实参（arg6,arg2,arg4,arg1）; mov ecx,esi'),
    (0x6f3753d8, 'c', 0x6f377960, 'case1＝0x20 臂'),
    (0x6f3753dd, 'p', '5f5b5e8be55dc21800', 'case1 尾'),
    (0x6f3753e6, 'p', '5f5b33c05e8be55dc21800', 'case2 返 0 尾'),
    (0x6f3753f1, 'p', '8d4900', '对齐垫'),
]

# ── S8 事件跳表宿主 FUN_6f3a09b0 码域平铺（CTargetMode vt+0xc）──
J_9B0 = [
    (0x6f3a09b0, 'p', '558bec', '序言'),
    (0x6f3a09b3, 'p', '8b55088b4208', 'edx=arg1; eax=[edx+8]（事件 id）'),
    (0x6f3a09b9, 'p', '3d64001a00', 'cmp eax,0x1a0064'),
    (0x6f3a09be, 'j', ('77', 0x6f3a0a1d), 'ja'),
    (0x6f3a09c0, 'j', ('74', 0x6f3a0a14), 'je'),
    (0x6f3a09c2, 'p', '3d65000300', 'cmp eax,0x30065'),
    (0x6f3a09c7, 'j', ('77', 0x6f3a09f8), 'ja'),
    (0x6f3a09c9, 'j', ('74', 0x6f3a09ef), 'je'),
    (0x6f3a09cb, 'p', '3d64000100', 'cmp eax,0x10064'),
    (0x6f3a09d0, 'j', ('74', 0x6f3a09e6), 'je'),
    (0x6f3a09d2, 'p', '3d64000300', 'cmp eax,0x30064'),
    (0x6f3a09d7, 'x', ('jne', 0x6f3a0a6b), 'jne→缺省'),
    (0x6f3a09dd, 'p', '8955085d', '[ebp+8]=edx; pop ebp'),
    (0x6f3a09e1, 'e', 0x6f39f3e0, '0x30064'),
    (0x6f3a09e6, 'p', '8955085d', ''),
    (0x6f3a09ea, 'e', 0x6f3a4af0, '0x10064'),
    (0x6f3a09ef, 'p', '8955085d', ''),
    (0x6f3a09f3, 'e', 0x6f3a1aa0, '0x30065'),
    (0x6f3a09f8, 'p', '2d64000500', 'sub eax,0x50064'),
    (0x6f3a09fd, 'j', ('74', 0x6f3a0a0b), 'je'),
    (0x6f3a09ff, 'p', '48', 'dec eax'),
    (0x6f3a0a00, 'j', ('75', 0x6f3a0a6b), 'jne'),
    (0x6f3a0a02, 'p', '8955085d', ''),
    (0x6f3a0a06, 'e', 0x6f3a1920, '0x50065'),
    (0x6f3a0a0b, 'p', '8955085d', ''),
    (0x6f3a0a0f, 'e', 0x6f3a5530, '0x50064'),
    (0x6f3a0a14, 'p', '8955085d', ''),
    (0x6f3a0a18, 'e', 0x6f3a5e20, '0x1a0064'),
    (0x6f3a0a1d, 'p', '3d64000640', 'cmp eax,0x40060064'),
    (0x6f3a0a22, 'j', ('77', 0x6f3a0a64), 'ja'),
    (0x6f3a0a24, 'j', ('74', 0x6f3a0a5b), 'je'),
    (0x6f3a0a26, 'p', '2d65001a0083f803', 'sub eax,0x1a0065; cmp eax,3'),
    (0x6f3a0a2e, 'j', ('77', 0x6f3a0a6b), 'ja'),
    (0x6f3a0a30, 'p', 'ff2485800a3a6f', 'jmp [eax*4+0x6f3a0a80]'),
    (0x6f3a0a37, 'p', '8955085d', ''),
    (0x6f3a0a3b, 'e', 0x6f3a0fd0, '0x1a0065'),
    (0x6f3a0a40, 'p', '8955085d', ''),
    (0x6f3a0a44, 'e', 0x6f3a6af0, '0x1a0068'),
    (0x6f3a0a49, 'p', '8955085d', ''),
    (0x6f3a0a4d, 'e', 0x6f3a5e40, '0x1a0066'),
    (0x6f3a0a52, 'p', '8955085d', ''),
    (0x6f3a0a56, 'e', 0x6f3a1620, '0x1a0067'),
    (0x6f3a0a5b, 'p', '8955085d', ''),
    (0x6f3a0a5f, 'e', 0x6f3a1f30, '0x40060064'),
    (0x6f3a0a64, 'p', '3d66000640', 'cmp eax,0x40060066'),
    (0x6f3a0a69, 'j', ('74', 0x6f3a0a74), 'je'),
    (0x6f3a0a6b, 'p', '8955085d', ''),
    (0x6f3a0a6f, 'e', 0x6f3a0250, '缺省'),
    (0x6f3a0a74, 'p', '8955085d', ''),
    (0x6f3a0a78, 'e', 0x6f3a20a0, '0x40060066'),
    (0x6f3a0a7d, 'p', '8d4900', '对齐垫'),
]

# ── S8 两薄壳（FUN_6f376ef0 的 kind 语境）──
I_EB0 = [
    (0x6f376eb0, 'p', '558bec', '序言'),
    (0x6f376eb3, 'p', '8b45088b503085d2', 'eax=arg1; edx=[arg1+0x30]; test edx,edx'),
    (0x6f376ebb, 'j', ('74', 0x6f376ec8), 'je'),
    (0x6f376ebd, 'p', '5052', 'push arg1; push edx'),
    (0x6f376ebf, 'c', 0x6f3770b0, '有目标形'),
    (0x6f376ec4, 'p', '5dc20400', 'pop ebp; ret 4'),
    (0x6f376ec8, 'p', 'f30f10402083ec08', 'movss xmm0,[eax+0x20]; sub esp,8'),
    (0x6f376ed0, 'p', 'f30f11442404', 'movss [esp+4],xmm0'),
    (0x6f376ed6, 'p', 'f30f10401c', 'movss xmm0,[eax+0x1c]'),
    (0x6f376edb, 'p', 'f30f110424', 'movss [esp],xmm0'),
    (0x6f376ee0, 'c', 0x6f376ef0, '无目标形（点坐标）'),
    (0x6f376ee5, 'p', '5dc20400', 'pop ebp; ret 4'),
]
I_E40 = [
    (0x6f376e40, 'p', '558bec', '序言'),
    (0x6f376e43, 'p', '8b45088b501083fa04', 'eax=arg1; edx=[arg1+0x10]; cmp edx,4'),
    (0x6f376e4c, 'j', ('75', 0x6f376e6f), 'jne'),
    (0x6f376e4e, 'p', 'f30f10401883ec08', 'movss xmm0,[eax+0x18]; sub esp,8'),
    (0x6f376e56, 'p', 'f30f11442404', 'movss [esp+4],xmm0'),
    (0x6f376e5c, 'p', 'f30f104014', 'movss xmm0,[eax+0x14]'),
    (0x6f376e61, 'p', 'f30f110424', 'movss [esp],xmm0'),
    (0x6f376e66, 'c', 0x6f376ef0, 'kind4→点坐标预检'),
    (0x6f376e6b, 'p', '5dc20400', 'pop ebp; ret 4'),
    (0x6f376e6f, 'p', '83fa01', 'cmp edx,1'),
    (0x6f376e72, 'j', ('75', 0x6f376ea1), 'jne'),
    (0x6f376e74, 'p', 'f30f10401883ec08', 'movss xmm0,[eax+0x18]; sub esp,8'),
    (0x6f376e7c, 'p', 'f30f11442404', 'movss [esp+4],xmm0'),
    (0x6f376e82, 'p', 'f30f104014', 'movss xmm0,[eax+0x14]'),
    (0x6f376e87, 'p', 'f30f110424', 'movss [esp],xmm0'),
    (0x6f376e8c, 'c', 0x6f398520, 'CGameUI 取器'),
    (0x6f376e91, 'p', '8bc8', 'mov ecx,eax'),
    (0x6f376e93, 'c', 0x6f34daa0, 'kind1→PanCameraTo'),
    (0x6f376e98, 'p', 'b8010000005dc20400', 'mov eax,1; pop ebp; ret 4'),
    (0x6f376ea1, 'p', '33c05dc20400', 'xor eax,eax; pop ebp; ret 4'),
]

# ── S8 六宿主查询类直调站窗口 ──
W_5810 = [
    (0x6f3758f4, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3758f9, 'p', '8b4df0', 'ecx=选集容器'),
    (0x6f3758fc, 'p', '8d45c0', 'lea eax,[ebp-0x40]（快照）'),
    (0x6f3758ff, 'p', '506a00ff75e8', 'push &快照; push 0; push 槽'),
    (0x6f375905, 'p', 'ff3514a6a46f', 'push [0x6fa4a614]（smart）'),
    (0x6f37590b, 'c', 0x6f276350, '聚合体直调'),
    (0x6f375910, 'p', '8945f0', 'r→[ebp-0x10]'),
    (0x6f375913, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
]
W_70B0 = [
    (0x6f3771b5, 'p', '837de800', 'cmp [ebp-0x18],0'),
    (0x6f3771b9, 'p', '8b4dec', 'ecx=选集容器'),
    (0x6f3771bc, 'j', ('74', 0x6f3771d2), 'je'),
    (0x6f3771be, 'p', '8d45b4506a0057', 'lea eax,[ebp-0x4c]; push eax; push 0; push edi（槽）'),
    (0x6f3771c5, 'p', 'ff3514a6a46f', 'push smart'),
    (0x6f3771cb, 'c', 0x6f276350, '聚合体直调（[ebp-0x18]!=0 支）'),
    (0x6f3771d0, 'j', ('eb', 0x6f3771e3), 'jmp'),
    (0x6f3771d2, 'p', 'ff75f06a0057', 'push [ebp-0x10]; push 0; push edi'),
    (0x6f3771d8, 'p', 'ff3514a6a46f', 'push smart'),
    (0x6f3771de, 'c', 0x6f2762b0, 'cls1 直读形'),
    (0x6f3771e3, 'p', '8bf8', 'edi=r'),
    (0x6f3771e5, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
]
W_1620 = [
    (0x6f3a17e2, 'p', '837de000', 'cmp [ebp-0x20],0'),
    (0x6f3a17e6, 'x', ('je', 0x6f3a18ac), 'je'),
    (0x6f3a17ec, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3a17f1, 'p', '8d45b88bcb50', 'lea eax,[ebp-0x48]; mov ecx,ebx; push eax'),
    (0x6f3a17f7, 'c', 0x6f399560, '光标信息读法体（e0213:288/320 join）'),
    (0x6f3a17fc, 'p', '8b4ddc5056ff7310', 'ecx=[ebp-0x24]; push eax; push esi; push [ebx+0x10]'),
    (0x6f3a1804, 'c', 0x6f276350, '聚合体直调'),
    (0x6f3a1809, 'p', '8bf0', 'esi=r'),
    (0x6f3a180b, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
    (0x6f3a1810, 'p', '85f6', 'test esi,esi'),
]
W_5E40 = [
    (0x6f3a5f82, 'p', '837dd800', 'cmp [ebp-0x28],0'),
    (0x6f3a5f86, 'j', ('74', 0x6f3a5fe0), 'je'),
    (0x6f3a5f88, 'p', 'ff75f08d4db8', 'push [ebp-0x10]; lea ecx,[ebp-0x48]'),
    (0x6f3a5f8e, 'c', 0x6f685560, '快照'),
    (0x6f3a5f93, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3a5f98, 'p', '8bcf85f6', 'mov ecx,edi; test esi,esi'),
    (0x6f3a5f9c, 'j', ('74', 0x6f3a5fb8), 'je'),
    (0x6f3a5f9e, 'p', '8d45b850', 'lea eax,[ebp-0x48]; push eax'),
    (0x6f3a5fa2, 'c', 0x6f399560, '光标信息读法体（e0213:288/320 join）'),
    (0x6f3a5fa7, 'p', '8b4ddc50ff75e8ff7710', 'ecx=[ebp-0x24]; push eax; push [ebp-0x18]; push [edi+0x10]'),
    (0x6f3a5fb1, 'c', 0x6f276350, '聚合体直调（esi!=0 支）'),
    (0x6f3a5fb6, 'j', ('eb', 0x6f3a5fcf), 'jmp'),
    (0x6f3a5fb8, 'p', 'ff75f0', 'push [ebp-0x10]'),
    (0x6f3a5fbb, 'c', 0x6f399560, '光标信息读法体（e0213:288/320 join）'),
    (0x6f3a5fc0, 'p', '8b4ddc50ff75e8ff7710', 'ecx=[ebp-0x24]; push eax; push [ebp-0x18]; push [edi+0x10]'),
    (0x6f3a5fca, 'c', 0x6f2762b0, 'cls1 直读形'),
    (0x6f3a5fcf, 'p', '8bf0', 'esi=r'),
    (0x6f3a5fd1, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
    (0x6f3a5fd6, 'p', '33c0', 'xor eax,eax'),
]
W_6EF0 = [
    (0x6f376f85, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f376f8a, 'p', 'f30f10450c', 'movss xmm0,[ebp+0xc]（y）'),
    (0x6f376f8f, 'p', '8d4df8', 'lea ecx,[ebp-8]'),
    (0x6f376f92, 'p', 'a13842be6f51', 'mov eax,[0x6fbe4238]; push ecx'),
    (0x6f376f98, 'p', 'f30f1145f8', 'movss [ebp-8],xmm0'),
    (0x6f376f9d, 'p', '8d4df0', 'lea ecx,[ebp-0x10]'),
    (0x6f376fa0, 'p', 'f30f10450851', 'movss xmm0,[ebp+8]（x）; push ecx'),
    (0x6f376fa6, 'p', '8b4dec', 'mov ecx,[ebp-0x14]（选集容器）'),
    (0x6f376fa9, 'p', 'f30f1145f0', 'movss [ebp-0x10],xmm0'),
    (0x6f376fae, 'p', '0fb740286a0050', 'movzx 槽; push 0; push 槽'),
    (0x6f376fb5, 'p', 'ff3514a6a46f', 'push smart'),
    (0x6f376fbb, 'c', 0x6f2760d0, 'cls0 点查（五参形）'),
    (0x6f376fc0, 'p', '8945f8', 'r→[ebp-8]'),
    (0x6f376fc3, 'c', 0x6f358930, '计数包裹 −1（dec [CGameUI+0x288]）'),
    (0x6f376fc8, 'p', '837df800', 'cmp [ebp-8],0'),
]
W_4AF0 = [
    (0x6f3a4c76, 'c', 0x6f359d40, '计数包裹 +1（inc [CGameUI+0x288]）'),
    (0x6f3a4c7b, 'p', '8b75088d55e48b4dec52', 'esi=arg1; lea edx,[ebp-0x1c]; ecx=[ebp-0x14]; push edx'),
    (0x6f3a4c85, 'p', '8d55e0', 'lea edx,[ebp-0x20]'),
    (0x6f3a4c88, 'p', 'f30f104618', 'movss xmm0,[esi+0x18]'),
    (0x6f3a4c8d, 'p', '0fb74128', 'movzx eax,word[ecx+0x28]（槽）'),
    (0x6f3a4c91, 'p', '8b4f10', 'mov ecx,[edi+0x10]'),
    (0x6f3a4c94, 'p', 'f30f1145e4', 'movss [ebp-0x1c],xmm0'),
    (0x6f3a4c99, 'p', 'f30f104614', 'movss xmm0,[esi+0x14]'),
    (0x6f3a4c9e, 'p', 'f30f1145e0', 'movss [ebp-0x20],xmm0'),
    (0x6f3a4ca3, 'p', '52ff75fc5051', 'push &y; push [ebp-4]; push 槽; push ecx'),
    (0x6f3a4ca9, 'p', '8b4df0', 'mov ecx,[ebp-0x10]（选集容器）'),
    (0x6f3a4cac, 'p', 'f6c304', 'test bl,4'),
    (0x6f3a4caf, 'j', ('74', 0x6f3a4cb8), 'je'),
    (0x6f3a4cb1, 'c', 0x6f276530, 'bl bit2≠0→guard 形（五参）'),
    (0x6f3a4cb6, 'j', ('eb', 0x6f3a4cbd), 'jmp'),
    (0x6f3a4cb8, 'c', 0x6f2760d0, 'bl bit2==0→cls0 点查（四参）'),
]

# ── S5 callee ret 形对合（站:字节）──
RET_PINS = [
    (0x6f3ae87d, 'c21400'), (0x6f398998, 'c20800'), (0x6f3989ab, 'c20800'),
    (0x6f668838, 'c20800'), (0x6f66887e, 'c20800'), (0x6f3c43b6, 'c20400'), (0x6f3c43c4, 'c20400'),
    (0x6f3c3479, 'c21000'), (0x6f3b4e8f, 'c20400'), (0x6f3b4ebb, 'c20400'), (0x6f3b4fad, 'c20400'),
    (0x6f356bde, 'c20800'), (0x6f356be7, 'c20800'), (0x6f1c333b, 'c20400'),
    (0x6f05774e, 'c3'), (0x6f05777f, 'c3'), (0x6f057786, 'c3'), (0x6f359a09, 'c3'),
    (0x6f66889e, 'c3'), (0x6f6688b0, 'c3'), (0x6f668e8f, 'c3'), (0x6f668e9b, 'c3'),
    (0x6f2725ec, 'c3'), (0x6f2725f4, 'c3'), (0x6f272386, 'c3'),
    (0x6f34fd03, 'c20c00'), (0x6f34fd17, 'c20c00'), (0x6f34fd28, 'c20c00'),
    (0x6f2760cc, 'c20c00'), (0x6f2763df, 'c21000'), (0x6f2765ce, 'c21400'),
    (0x6f27633f, 'c21000'), (0x6f276528, 'c20c00'), (0x6f2767db, 'c21000'), (0x6f276162, 'c21400'),
]

# ── S8 宿主体界表：va→(体末, 条数, SEH|None) ──
HOSTS = [
    (0x6f375810, 0x6f375a54, 183, 0x6f8dc448), (0x6f3770b0, 0x6f3773f7, 268, 0x6f8dc570),
    (0x6f3a1620, 0x6f3a191c, 253, 0x6f8e06f0), (0x6f3a5e40, 0x6f3a6297, 367, 0x6f8e0930),
    (0x6f376ef0, 0x6f3770a1, 136, None), (0x6f3a4af0, 0x6f3a4fde, 467, None),
    (0x6f3756a0, 0x6f375808, 150, None), (0x6f376d70, 0x6f376e3d, 67, None),
    (0x6f377b90, 0x6f377c75, 80, None), (0x6f377400, 0x6f3775be, 155, None),
    (0x6f39a0e0, 0x6f39a4b7, 315, 0x6f8e03f8),
]

# ── S8 六宿主内「选集容器＝player->[0x34]」派生站（读站, 存站）──
SEL_SITES = [
    (0x6f3758a4, '8b4034', 0x6f3758a9, '8945f0'), (0x6f37716e, '8b4034', 0x6f377173, '8945ec'),
    (0x6f3a16f6, '8b4034', 0x6f3a16f9, '8945dc'), (0x6f3a5ed5, '8b4034', 0x6f3a5ed8, '8945dc'),
    (0x6f376f27, '8b7034', 0x6f376f2c, '8975ec'), (0x6f3a4b1f, '8b7034', 0x6f3a4b24, '8975f0'),
]

# ── caller 谱：目标→(E8 站, E9 站)──
CALLERS = {
    0x6f376020: ([0x6f375358], []), 0x6f375100: ([0x6f375385], []), 0x6f377960: ([0x6f3753d8], []),
    0x6f375810: ([0x6f3757ad], []), 0x6f3770b0: ([0x6f376ebf, 0x6f39a316], []),
    0x6f3a1620: ([], [0x6f3a0a56]), 0x6f3a5e40: ([], [0x6f3a0a4d]),
    0x6f376ef0: ([0x6f37587c, 0x6f376d9b, 0x6f376e66, 0x6f376ee0, 0x6f37722e, 0x6f377bc1], []),
    0x6f3a4af0: ([], [0x6f3a09ea]), 0x6f376eb0: ([0x6f377434], []), 0x6f376e40: ([], []),
    0x6f3ae810: ([0x6f37615a, 0x6f3773c0, 0x6f3a1bbd], []),
}
IMM_CALLERS = {
    0x6f3756a0: [('.rdata', 0x6f98e0f8)], 0x6f3a09b0: [('.rdata', 0x6f98be8c)],
}


def main():
    global PASS, FAIL
    raw = open(GAME_DLL, 'rb').read()
    load_sections(raw)
    sha = hashlib.sha256(raw).hexdigest()
    check(sha == EXPECTED_SHA, f'S0 基准哈希（实际 {sha[:12]}…）')
    say(f'[PASS] S0 基准哈希 = {sha[:16]}…')

    # ── S1–S3 三臂全形 ──
    body(raw, 'S1', 0x6f376020, 0x6f37616d, 113, None, 0x6f376170,
         '927f0182cd46597f73649a72d230ffe74162def9185303786421838d560e507d', I_6020, 'c21800')
    body(raw, 'S2', 0x6f375100, 0x6f375216, 93, 0x6f8dc420, 0x6f375220,
         '0743f427d73d21f20e6332c0775e5db420e09a984a53d38b981363829f7aaa8a', I_5100, 'c20c00')
    body(raw, 'S3', 0x6f377960, 0x6f377a4f, 81, None, 0x6f377a50,
         'c7637f9b7b7837703096271bf9e58a1539a9ca2da1edc8c932a083db9bf4efc0', I_7960, 'c21000')

    # ── S4 分派体 caller 站复核 ──
    say('')
    say('── S4 分派体 FUN_6f3752c0 码域逐站平铺（三臂调用站＋实参编组＋两级跳表）──')
    sha_pin(raw, 0x6f3752c0, 0x6f3753f4, '9a96d8df2a74cc1af946a1533b7ada818d590463c5483f7e826d2395d50bb0d9',
            'S4 码域 [0x6f3752c0,0x6f3753f4)')
    tile(raw, 0x6f3752c0, 0x6f3753f4, I_52C0, 'S4')
    jt = struct.unpack('<III', rd(raw, 0x6f3753f4, 12))
    check(jt == (0x6f3753ac, 0x6f3753cb, 0x6f3753e6), f'S4 跳表 @0x6f3753f4（实际 {[hex(x) for x in jt]}）')
    tb = rd(raw, 0x6f375400, 256)
    zeros = [i for i in range(255) if tb[i] == 0]
    ones = [i for i in range(255) if tb[i] == 1]
    check(zeros == [0, 2, 4, 254], f'S4 byte 表值 0 集（kind 2/4/6/0x100→case0·实际 {zeros}）')
    check(ones == [30], f'S4 byte 表值 1 集（kind 0x20→case1·实际 {ones}）')
    check(all(tb[i] == 2 for i in range(255) if i not in (0, 2, 4, 30, 254)) and tb[255] == 0xCC,
          'S4 byte 表其余 250 项值 2＋尾 CC 垫')
    sha_pin(raw, 0x6f375400, 0x6f3754ff, 'a4771d6c31946864662b072fc592379d467e3a9b91b34dbdd428b3af799d7f27', 'S4 byte 表')
    say('[PASS] S4 门序＝bit0→FUN_6f375ea0（返 1 即返）→&0x280→FUN_6f376020（返 1 即返）→&0x18→'
        'FUN_6f375100（直返）→kind−2 两级跳表 {2,4,6,0x100}→FUN_6f377a50／0x20→FUN_6f377960／其余返 0；'
        '实参＝0x280 臂六栈参原样透传／0x18 臂 (arg2,arg3,arg4)／0x20 臂 (arg1,arg2,arg4,arg6)')

    # ── S5 caller 谱＋callee ret 对合 ──
    say('')
    say('── S5 三臂 caller 全谱（零 E9/imm32）＋callee ret 形对合 ──')
    for t, (e8, e9) in CALLERS.items():
        g8 = scan_rel(raw, 0xE8, t)
        g9 = scan_rel(raw, 0xE9, t)
        check(g8 == e8, f'S5 0x{t:08x} E8 站表（期望 {[hex(x) for x in e8]}·实际 {[hex(x) for x in g8]}）')
        check(g9 == e9, f'S5 0x{t:08x} E9 站表（期望 {[hex(x) for x in e9]}·实际 {[hex(x) for x in g9]}）')
        gi = scan_imm(raw, t)
        check(gi == [], f'S5 负结论：0x{t:08x} imm32 全镜像零（实际 {gi}）')
    for t, imms in IMM_CALLERS.items():
        check(scan_rel(raw, 0xE8, t) == [] and scan_rel(raw, 0xE9, t) == [], f'S8 0x{t:08x} E8/E9 零')
        gi = scan_imm(raw, t)
        check(gi == imms, f'S8 0x{t:08x} imm32（期望 {imms}·实际 {gi}）')
    for va, hx in RET_PINS:
        pin(raw, va, hx, 'S5 callee ret 形')
    say('[PASS] S5 三臂各恰 1 个 E8 站、全在 FUN_6f3752c0（核专属臂）；E9/imm32 全零；'
        'callee ret 形对合＝FUN_6f3ae810 ret 0x14↔5 push／FUN_6f3c33e0 ret 0x10↔4 push／'
        'FUN_6f398950·6f6687d0·6f356ac0 ret 8↔2／FUN_6f3c3360 尾跳薄壳→FUN_6f3c4390 ret 4↔1／'
        'FUN_6f3b4e60 ret 4↔1／FUN_6f1c3330 ret 4↔1／'
        'FUN_6f34fc10 ret 0xc↔显式 2 push＋遗留 1 槽')

    # ── S6 常量槽 ──
    say('')
    say('── S6 常量槽 join（.rdata 订单 id 字面量槽）──')
    check(sec_name(0x6fa4a684) == '.rdata' and rd32(raw, 0x6fa4a684) == 0x000D00C6,
          f'S6 [0x6fa4a684]（实际 0x{rd32(raw, 0x6fa4a684):08x}·节 {sec_name(0x6fa4a684)}）')
    check(scan_imm(raw, 0x6fa4a684) == [('.text', 0x6f3779cc)], f'S6 unroot 槽全镜像站（实际 {scan_imm(raw, 0x6fa4a684)}）')
    check(sec_name(0x6fa4a614) == '.rdata' and rd32(raw, 0x6fa4a614) == 0x000D0003,
          f'S6 [0x6fa4a614]（实际 0x{rd32(raw, 0x6fa4a614):08x}·节 {sec_name(0x6fa4a614)}）')
    neigh = struct.unpack('<6I', rd(raw, 0x6fa4a610, 24))
    check(neigh == (0xD004F, 0xD0003, 0xD0020, 0xD001A, 0xD001B, 0xD001C), f'S6 0x6fa4a610 邻表（实际 {[hex(x) for x in neigh]}）')
    smart = scan_imm(raw, 0x6fa4a614)
    smart_expect = [('.text', 0x6f1c803a), ('.text', 0x6f375907), ('.text', 0x6f37596f), ('.text', 0x6f3759df),
                    ('.text', 0x6f376fb7), ('.text', 0x6f377069), ('.text', 0x6f3771c7), ('.text', 0x6f3771da),
                    ('.text', 0x6f377286), ('.text', 0x6f37729b), ('.text', 0x6f3773aa), ('.text', 0x6f3773bc)]
    check(smart == smart_expect, f'S6 smart 槽全镜像 12 站（实际 {smart}）')
    say('[PASS] S6 [0x6fa4a684]=0x000d00c6（OrderId unroot·E-0310 Q4 静态表＝order_table.rs）全镜像恰 1 站 0x6f3779cc＝'
        'FUN_6f377960 cmp esi,[0x6fa4a684]；[0x6fa4a614]=0x000d0003（OrderId smart·E-0250 事实K 沿留⑬）'
        '全镜像 12 站 4 宿主＝FUN_6f1c7fe0×1／FUN_6f375810×3／FUN_6f376ef0×2／FUN_6f3770b0×6')

    # ── S7 错误路径同构＋CGameUI 取器＋计数包裹对 ──
    say('')
    say('── S7 错误路径三臂同构＋FUN_6f398520 取器薄壳＋计数包裹对 ──')
    pin(raw, 0x6f376107, 'e884272f008b4e30ffb060020000', 'S7 0x280 臂 错误段（call 归属; mov ecx,[esi+0x30]; push [owner+0x260]）')
    pin(raw, 0x6f37519a, 'e8f1362f008b4f30ffb060020000', 'S7 0x18 臂 错误段')
    pin(raw, 0x6f377a0b, 'e8800e2f008b4e30ffb060020000', 'S7 0x20 臂 错误段')
    pin(raw, 0x6f668e40, '558bec51', 'S7 FUN_6f668e40 入口 push ecx 形（caller 清栈·ret 无 imm）')
    pin(raw, 0x6f398520, '33d28d4a01', 'S7 FUN_6f398520 取器薄壳（xor edx,edx; lea ecx,[edx+1]）')
    b = rd(raw, 0x6f398525, 5)
    check(b[0] == 0xE9 and 0x6f398525 + 5 + struct.unpack_from('<i', b, 1)[0] == 0x6f34f3a0, 'S7 尾跳→FUN_6f34f3a0')
    sha_pin(raw, 0x6f398520, 0x6f39852a, '172dc68f7404ba39f6bee489645e053d9c3f4774c7c617fb4b9685c0165cb443', 'S7 FUN_6f398520')
    pin(raw, 0x6f34f3a0, '558bec6aff6871a08d6f', 'S7 FUN_6f34f3a0 序言+SEH')
    pin(raw, 0x6f34f3c6, '8bf2', 'S7 mov esi,edx')
    pin(raw, 0x6f34f3c8, 'a15063be6f', 'S7 mov eax,[0x6fbe6350]（CGameUI 全局槽）')
    pin(raw, 0x6f34f3cd, '85c07536', 'S7 非空直取门')
    pin(raw, 0x6f34f3d1, '85c97432', 'S7 ecx!=0 才建门')
    pin(raw, 0x6f34f3d5, '5068af1a000068f8c4986f6854040000', 'S7 建体实参（push 0; 0x1aaf; 名 0x6f98c4f8; 0x454）')
    pin(raw, 0x6f34f407, '33d28bc885f60f45ca', 'S7 cmovne ecx,edx（edx!=0＝释放清槽）')
    pin(raw, 0x6f34f410, '890d5063be6f', 'S7 槽回写')
    pin(raw, 0x6f34f425, 'c3', 'S7 ret 无栈清理')
    pin(raw, 0x6f359d40, '33d233c9e85756ffff85c07406ff8088020000c3', 'S7 计数包裹 FUN_6f359d40（inc [CGameUI+0x288]）')
    pin(raw, 0x6f358930, '33d233c9e8676affff85c07406ff8888020000c3', 'S7 计数包裹 FUN_6f358930（dec [CGameUI+0x288]）')
    say('[PASS] S7 错误路径三臂同构＝归属取器→push [owner+0x260]→种族取器（ret 无清理·槽遗留）→'
        'push 种族; push r→命令错误提示 ret 0xc（第三栈参＝遗留槽·无独立 push 站）；'
        'FUN_6f398520＝CGameUI 取器薄壳（尾跳 FUN_6f34f3a0(1,0) 惰建门·[0x6fbe6350]）')

    # ── S7b 零档 callee 观察钉 ──
    say('')
    say('── S7b 零档 callee 观察钉（FUN_6f3c3360 尾跳薄壳／FUN_6f6687d0 引用对链匹配体）──')
    tile(raw, 0x6f3c3360, 0x6f3c336c, [
        (0x6f3c3360, 'p', '558bec8b490c5d', 'push ebp; mov ebp,esp; mov ecx,[ecx+0xc]; pop ebp'),
        (0x6f3c3367, 'e', 0x6f3c4390, '尾跳'),
    ], 'S7b FUN_6f3c3360')
    pin_int3(raw, 0x6f3c336c, 0x6f3c3370, 'S7b FUN_6f3c3360 体尾 int3')
    pin(raw, 0x6f3c4390, '558bec8b450885c07405', 'S7b FUN_6f3c4390 头（arg1==0 直取门）')
    n, endva = count_ins(raw, 0x6f3c4390)
    check(n == 18 and endva == 0x6f3c43c7, f'S7b FUN_6f3c4390 体界/条数（实际 0x{endva:08x}/{n}）')
    pin(raw, 0x6f6687d0, '558bec8b81e001000081c1dc0100005657', 'S7b FUN_6f6687d0 头（[unit+0x1e0]&[unit+0x1dc] 引用对）')
    tile(raw, 0x6f6687e1, 0x6f6687ed, [
        (0x6f6687e1, 'p', '230183f8ff', 'and eax,[ecx]; cmp eax,-1'),
        (0x6f6687e6, 'j', ('74', 0x6f66881d), 'je（引用对==−1→空出）'),
        (0x6f6687e8, 'c', 0x6f044150, '引用解析'),
    ], 'S7b FUN_6f6687d0')
    pin(raw, 0x6f6687fa, '57ff901c020000', 'S7b 逐员 call [vt+0x21c](arg1)')
    pin(raw, 0x6f668805, '8b46288d4e24230183f8ff', 'S7b 链走 [esi+0x28]&[esi+0x24]')
    pin(raw, 0x6f66883b, '53', 'S7b 命中段 push ebx')
    tile(raw, 0x6f66883c, 0x6f66884a, [
        (0x6f66883c, 'c', 0x6f3f7ed0, '类描述符取'),
        (0x6f668841, 'p', '8b168bce8bf8', 'mov edx,[esi]; mov ecx,esi; mov edi,eax'),
        (0x6f668847, 'p', 'ff521c', 'call [vt+0x1c]'),
    ], 'S7b 命中段')
    pin(raw, 0x6f66884a, '8bd78bc8', 'S7b mov edx,edi; mov ecx,eax')
    pin(raw, 0x6f66884e, 'e89d739cff', 'S7b call 0x6f02fbf0（is-a 原语）')
    pin(raw, 0x6f668858, 'f7df1bff', 'S7b neg edi; sbb edi,edi（命中→−1 掩码）')
    pin(raw, 0x6f668875, 'ff4604893b', 'S7b inc [esi+4]; [out]=edi')
    pin(raw, 0x6f66887a, '5b5f5e5dc20800', 'S7b FUN_6f6687d0 尾 ret 8')
    n, endva = count_ins(raw, 0x6f6687d0)
    check(n == 74 and endva == 0x6f668881, f'S7b FUN_6f6687d0 体界/条数（实际 0x{endva:08x}/{n}）')
    pin_int3(raw, 0x6f668881, 0x6f668890, 'S7b FUN_6f6687d0 体尾 int3')
    say('[PASS] S7b FUN_6f3c3360＝12B/5 条尾跳薄壳（this=[this+0xc]→FUN_6f3c4390·55B/18 条·ret 4）；'
        'FUN_6f6687d0＝177B/74 条·ret 8＝unit 引用对 [unit+0x1e0]&[unit+0x1dc]→FUN_6f044150 解析→'
        '链逐员 call [vt+0x21c](arg1)→命中→FUN_6f3f7ed0+[vt+0x1c]→is-a 原语 FUN_6f02fbf0→out（'
        '引用计数 inc [esi+4]）·未命中→out 清零释放')

    # ── S8 容器语境面 ──
    say('')
    say('── S8 容器语境面＝宿主体界＋查询类直调站窗口＋选集容器派生站 ──')
    for lo, hi, nins, seh in HOSTS:
        n, endva = count_ins(raw, lo)
        check(n == nins and endva == hi, f'S8 宿主 0x{lo:08x} 体界/条数（期望 0x{hi:08x}/{nins}·实际 0x{endva:08x}/{n}）')
        if seh is not None:
            check(rd32(raw, lo + 6) == seh, f'S8 宿主 0x{lo:08x} SEH（期望 0x{seh:08x}）')
        say(f'[PASS] S8 宿主 0x{lo:08x}=[0x{lo:08x},0x{hi:08x}) {hi - lo}B/{nins} 条' + (f'·SEH 0x{seh:08x}' if seh else ''))
    tile(raw, 0x6f3758f4, 0x6f375918, W_5810, 'S8 FUN_6f375810 窗')
    tile(raw, 0x6f3771b5, 0x6f3771ea, W_70B0, 'S8 FUN_6f3770b0 窗')
    tile(raw, 0x6f3a17e2, 0x6f3a1812, W_1620, 'S8 FUN_6f3a1620 窗')
    tile(raw, 0x6f3a5f82, 0x6f3a5fd8, W_5E40, 'S8 FUN_6f3a5e40 窗')
    tile(raw, 0x6f376f85, 0x6f376fcc, W_6EF0, 'S8 FUN_6f376ef0 窗')
    tile(raw, 0x6f3a4c76, 0x6f3a4cbd, W_4AF0, 'S8 FUN_6f3a4af0 窗')
    for rva, rhx, sva, shx in SEL_SITES:
        pin(raw, rva, rhx, 'S8 选集容器派生读站')
        pin(raw, sva, shx, 'S8 选集容器派生存站')
    body(raw, 'S8a', 0x6f376eb0, 0x6f376ee9, 19, None, 0x6f376ef0,
         'edd152c8bfe4d56d46050c09d851474122bb7eab91431c85815db2fea40329c9', I_EB0, 'c20400')
    body(raw, 'S8b', 0x6f376e40, 0x6f376ea7, 30, None, 0x6f376eb0,
         'b6b2e3103f2e25581205573ce4fb548e0f206475ec2ed7c147a9429d0c58600d', I_E40, 'c20400')
    sha_pin(raw, 0x6f3a09b0, 0x6f3a0a90, '7af7e790b018cbb0915df9fe42a3bdad029b6e681a5eb6bedc6c10b5718982c5', 'S8 FUN_6f3a09b0 码域+表')
    tile(raw, 0x6f3a09b0, 0x6f3a0a80, J_9B0, 'S8c')
    jt2 = struct.unpack('<4I', rd(raw, 0x6f3a0a80, 16))
    check(jt2 == (0x6f3a0a37, 0x6f3a0a49, 0x6f3a0a52, 0x6f3a0a40), f'S8c 跳表 @0x6f3a0a80（实际 {[hex(x) for x in jt2]}）')

    # ── S9 RTTI 容器身份 ──
    say('')
    say('── S9 RTTI 容器身份（CSelectMode / CTargetMode vtable slot3）──')
    for vt, col, td, name, slot3, slotva in (
            (0x6f98e0ec, 0x6fa87248, 0x6fb8dd80, b'.?AVCSelectMode@@', 0x6f3756a0, 0x6f98e0f8),
            (0x6f98be80, 0x6fa867f0, 0x6fb8d648, b'.?AVCTargetMode@@', 0x6f3a09b0, 0x6f98be8c)):
        check(rd32(raw, vt - 4) == col, f'S9 vt 0x{vt:08x} COL（实际 0x{rd32(raw, vt - 4):08x}）')
        sig, off, cd, tdp, chd = struct.unpack('<5I', rd(raw, col, 20))
        check(sig == 0 and off == 0 and cd == 0 and tdp == td, f'S9 COL 0x{col:08x}{{sig,offset,cd,TD}}')
        got = rd(raw, td + 8, 40).split(b'\0')[0]
        check(got == name, f'S9 TD 类名（期望 {name!r}·实际 {got!r}）')
        check(rd32(raw, vt + 0xc) == slot3 and slotva == vt + 0xc, f'S9 vt 0x{vt:08x}+0xc＝0x{slot3:08x}')
    check(rd32(raw, 0x6f98bea4) == 0x6f38c070, 'S9 CTargetMode vt+0x24（slot9 进场回调·在档 join）')
    check(rd32(raw, 0x6f98bea8) == 0x6f390c40, 'S9 CTargetMode vt+0x28（slot10 注销·在档 join）')
    check(rd32(raw, 0x6f98e110) == 0x6f372590, 'S9 CSelectMode vt+0x24（slot9 激活回调·在档 join）')
    say('[PASS] S9 vtable 0x6f98e0ec＝.?AVCSelectMode@@（vt+0xc=FUN_6f3756a0 slot3 事件路由器·'
        '.rdata 恰 1 站 0x6f98e0f8）／vtable 0x6f98be80＝.?AVCTargetMode@@（vt+0xc=FUN_6f3a09b0 slot3 '
        '事件跳表·.rdata 恰 1 站 0x6f98be8c）；slot9/slot10 与在档 join 对合')

    # ── S5b 接棒补钉 caller 谱（发送体／零档 callee／直读形 040·两通道独立复扫同值后入钉）──
    say('')
    say('── S5b 接棒补钉 caller 谱（发送体 FUN_6f3ae810／零档 callee／直读形 FUN_6f276040）──')
    for t, e8 in ((0x6f3ae810, [0x6f37615a, 0x6f3773c0, 0x6f3a1bbd]), (0x6f6687d0, [0x6f375178]),
                  (0x6f3c3360, [0x6f3751be]), (0x6f276040, [0x6f375f6b, 0x6f3779ef, 0x6f377af0, 0x6f37ceeb])):
        g8 = scan_rel(raw, 0xE8, t)
        check(g8 == e8, f'S5b 0x{t:08x} E8 站表（期望 {[hex(x) for x in e8]}·实际 {[hex(x) for x in g8]}）')
        check(scan_rel(raw, 0xE9, t) == [] and scan_imm(raw, t) == [],
              f'S5b 0x{t:08x} E9/imm32 全镜像零（实际 {[hex(x) for x in scan_rel(raw, 0xE9, t)]}／{scan_imm(raw, t)}）')
    check(scan_rel(raw, 0xE9, 0x6f3c4390) == [0x6f3c3367] and scan_rel(raw, 0xE8, 0x6f3c4390) == []
          and scan_imm(raw, 0x6f3c4390) == [], 'S5b FUN_6f3c4390 仅薄壳尾跳 1 站·零 E8/imm32')
    say('[PASS] S5b FUN_6f3ae810 E8 恰 3 站＝{0x6f37615a∈FUN_6f376020（本刀 0x280 臂）／0x6f3773c0∈FUN_6f3770b0'
        '（四直调容器之一）／0x6f3a1bbd∈FUN_6f3a1aa0（R394 ④ 掉落单模式在档）}；FUN_6f6687d0 恰 1 站 0x6f375178'
        '（0x18 臂专属）／FUN_6f3c3360 恰 1 站 0x6f3751be（0x18 臂专属）／FUN_6f3c4390 仅 E9 0x6f3c3367（薄壳专属）'
        '／FUN_6f276040 E8 恰 4 站＝{FUN_6f375ea0 0x6f375f6b／FUN_6f377960 0x6f3779ef／FUN_6f377a50 0x6f377af0'
        '／薄壳 FUN_6f37ced0 0x6f37ceeb}；六体 E9/imm32 全零')

    # ── S6b 订单名表 join（E-0310 Q4 静态表＝仓库单源 ORDER_TABLE 机械解析·非手抄）──
    say('')
    say('── S6b 订单名表 join（ORDER_TABLE 机械解析·E-0310 Q4 静态表）──')
    import re
    src = open(os.path.join('crates', 'war3', 'src', 'world_runtime', 'spell', 'order_table.rs'),
               'r', encoding='utf-8').read()
    tbl = {}
    for nm, hx in re.findall(r'\("([A-Za-z0-9_]+)",\s*0x([0-9A-Fa-f]+)\)', src):
        tbl.setdefault(int(hx, 16), []).append(nm)
    for oid, nm in ((0xD00C6, 'unroot'), (0xD004F, 'unload'), (0xD001A, 'build'),
                    (0xD001B, 'humanbuild'), (0xD001C, 'orcbuild')):
        check(tbl.get(oid) == [nm], f'S6b 0x{oid:08x}→{nm}（实际 {tbl.get(oid)}）')
    check(0xD0003 not in tbl and 0xD0020 not in tbl,
          f'S6b 0xd0003/0xd0020 静态表外（实际 {0xD0003 in tbl}／{0xD0020 in tbl}）')
    say('[PASS] S6b [0x6fa4a684]=0xd00c6→unroot（order_table.rs 静态表唯一对）；0x6fa4a610 邻表六槽名＝'
        '{0xd004f unload／0xd0003 表外（smart·e0250:1488 单独注册 join）／0xd0020 表外（名未证）／'
        '0xd001a build／0xd001b humanbuild／0xd001c orcbuild}')

    # ── S8d CSelectMode slot3 事件路由器 FUN_6f3756a0 全形（逐站平铺·接棒补转录）──
    R_56A0 = [
        (0x6f3756a0, 'p', '558bec568bf1', '序言; esi=this（CSelectMode）'),
        (0x6f3756a6, 'p', '33c9', 'xor ecx,ecx'),
        (0x6f3756a8, 'c', 0x6f30df40, '前置门（ecx=0）'),
        (0x6f3756ad, 'p', '3cff', 'cmp al,0xff'),
        (0x6f3756af, 'j', ('74', 0x6f3756bb), 'al==0xff 过门'),
        (0x6f3756b1, 'p', 'b8010000005e5dc20400', '拒支：返 1'),
        (0x6f3756bb, 'p', '8b4d088b41083d6e000500', 'ecx=arg1; eax=[arg1+8]（事件 id）; cmp 0x5006e'),
        (0x6f3756c6, 'j', ('0f87', 0x6f375765), 'ja→高段'),
        (0x6f3756cc, 'j', ('0f84', 0x6f375758), 'je→0x5006e 臂'),
        (0x6f3756d2, 'p', '3d64000300', 'cmp eax,0x30064'),
        (0x6f3756d7, 'j', ('77', 0x6f37570a), 'ja'),
        (0x6f3756d9, 'j', ('74', 0x6f3756fd), 'je→0x30064 臂'),
        (0x6f3756db, 'p', '2d64000100', 'sub eax,0x10064'),
        (0x6f3756e0, 'j', ('74', 0x6f3756f0), 'je→0x10064 臂'),
        (0x6f3756e2, 'p', '48', 'dec eax（0x10065→缺省）'),
        (0x6f3756e3, 'p', '518bce', '缺省臂: push ecx; mov ecx,esi'),
        (0x6f3756e6, 'c', 0x6f3a0250, '缺省臂（拖拽处理·e0333:104）'),
        (0x6f3756eb, 'p', '5e5dc20400', 'pop esi; pop ebp; ret 4'),
        (0x6f3756f0, 'p', '518bce', ''),
        (0x6f3756f3, 'c', 0x6f376d70, '0x10064 臂（PanCameraTo 宿主·e0333:104）'),
        (0x6f3756f8, 'p', '5e5dc20400', ''),
        (0x6f3756fd, 'p', '518bce', ''),
        (0x6f375700, 'c', 0x6f375500, '0x30064 臂（FUN_6f3752c0 六容器之一·R429）'),
        (0x6f375705, 'p', '5e5dc20400', ''),
        (0x6f37570a, 'p', '3d67000300', 'cmp eax,0x30067'),
        (0x6f37570f, 'j', ('77', 0x6f375744), 'ja'),
        (0x6f375711, 'j', ('74', 0x6f375737), 'je→0x30067 臂'),
        (0x6f375713, 'p', '2d65000300', 'sub eax,0x30065'),
        (0x6f375718, 'j', ('74', 0x6f37572a), 'je→0x30065 臂'),
        (0x6f37571a, 'p', '48', 'dec eax（0x30066）'),
        (0x6f37571b, 'j', ('75', 0x6f3756e3), 'jne→缺省'),
        (0x6f37571d, 'p', '518bce', ''),
        (0x6f375720, 'c', 0x6f377c80, '0x30066 臂'),
        (0x6f375725, 'p', '5e5dc20400', ''),
        (0x6f37572a, 'p', '518bce', ''),
        (0x6f37572d, 'c', 0x6f376170, '0x30065 臂（FUN_6f3752c0 六容器之一·R429）'),
        (0x6f375732, 'p', '5e5dc20400', ''),
        (0x6f375737, 'p', '518bce', ''),
        (0x6f37573a, 'c', 0x6f375220, '0x30067 臂'),
        (0x6f37573f, 'p', '5e5dc20400', ''),
        (0x6f375744, 'p', '3d65000500', 'cmp eax,0x50065'),
        (0x6f375749, 'j', ('75', 0x6f3756e3), 'jne→缺省'),
        (0x6f37574b, 'p', '518bce', ''),
        (0x6f37574e, 'c', 0x6f375ca0, '0x50065 臂（→FUN_6f379120·e0335:23）'),
        (0x6f375753, 'p', '5e5dc20400', ''),
        (0x6f375758, 'p', '518bce', ''),
        (0x6f37575b, 'c', 0x6f377cf0, '0x5006e 臂（FUN_6f3752c0 六容器之一·R429）'),
        (0x6f375760, 'p', '5e5dc20400', ''),
        (0x6f375765, 'p', '3d64000640', 'cmp eax,0x40060064（键事件·E-0262 事实① 站）'),
        (0x6f37576a, 'j', ('77', 0x6f3757d1), 'ja'),
        (0x6f37576c, 'j', ('74', 0x6f3757c4), 'je→0x40060064 臂'),
        (0x6f37576e, 'p', '2d64001a00', 'sub eax,0x1a0064'),
        (0x6f375773, 'p', '83f804', 'cmp eax,4'),
        (0x6f375776, 'j', ('0f87', 0x6f3756e3), 'ja→缺省'),
        (0x6f37577c, 'p', 'ff2485ec57376f', 'jmp [eax*4+0x6f3757ec]'),
        (0x6f375783, 'p', '518bce', ''),
        (0x6f375786, 'c', 0x6f3775c0, '表[2]＝0x1a0066 臂'),
        (0x6f37578b, 'p', '5e5dc20400', ''),
        (0x6f375790, 'p', '518bce', ''),
        (0x6f375793, 'c', 0x6f375a60, '表[3]＝0x1a0067 臂'),
        (0x6f375798, 'p', '5e5dc20400', ''),
        (0x6f37579d, 'p', '518bce', ''),
        (0x6f3757a0, 'c', 0x6f377400, '表[0]＝0x1a0064 臂（单击选入/移除双臂·e0340:587）'),
        (0x6f3757a5, 'p', '5e5dc20400', ''),
        (0x6f3757aa, 'p', '518bce', ''),
        (0x6f3757ad, 'c', 0x6f375810, '表[1]＝0x1a0065 臂（左键确认事件·R395⑦ 同事件 id）'),
        (0x6f3757b2, 'p', '5e5dc20400', ''),
        (0x6f3757b7, 'p', '518bce', ''),
        (0x6f3757ba, 'c', 0x6f377b90, '表[4]＝0x1a0068 臂（取消链三分臂·e0340:587）'),
        (0x6f3757bf, 'p', '5e5dc20400', ''),
        (0x6f3757c4, 'p', '518bce', ''),
        (0x6f3757c7, 'c', 0x6f376360, '0x40060064 臂'),
        (0x6f3757cc, 'p', '5e5dc20400', ''),
        (0x6f3757d1, 'p', '3d66000640', 'cmp eax,0x40060066'),
        (0x6f3757d6, 'j', ('0f85', 0x6f3756e3), 'jne→缺省'),
        (0x6f3757dc, 'p', '518bce', ''),
        (0x6f3757df, 'c', 0x6f376c60, '0x40060066 臂'),
        (0x6f3757e4, 'p', '5e5dc20400', ''),
        (0x6f3757e9, 'p', '8d4900', '对齐垫'),
        (0x6f3757ec, 'p', '9d57376faa57376f8357376f9057376fb757376f', '跳表 5 项 @0x6f3757ec（键 0x1a0064..0x1a0068）'),
        (0x6f375800, 'p', 'b801000000c20400', '尾：mov eax,1; ret 4'),
    ]
    body(raw, 'S8d', 0x6f3756a0, 0x6f375808, 150, None, 0x6f375810,
         '8dd52e9c27d3aa941af91f63f64c360b5d00cb45975df4cc78a35967fde0fa2f', R_56A0, 'c20400')
    jt3 = struct.unpack('<5I', rd(raw, 0x6f3757ec, 20))
    check(jt3 == (0x6f37579d, 0x6f3757aa, 0x6f375783, 0x6f375790, 0x6f3757b7),
          f'S8d 跳表 @0x6f3757ec（实际 {[hex(x) for x in jt3]}）')
    sha_pin(raw, 0x6f3756a0, 0x6f3757ec, '8fb3bbd025ae42670b0816be238e4c7e42c4fdd723e848c6ae4a09a8b10e66e5', 'S8d 码域（表前）')
    say('[PASS] S8d 路由全表＝前置门 FUN_6f30df40(0) 返 al==0xff 才分发（否则返 1）；事件 id=[arg1+8]＝'
        '{0x10064→FUN_6f376d70／0x30064→FUN_6f375500／0x30065→FUN_6f376170／0x30066→FUN_6f377c80／'
        '0x30067→FUN_6f375220／0x50065→FUN_6f375ca0／0x5006e→FUN_6f377cf0／0x40060064→FUN_6f376360／'
        '0x40060066→FUN_6f376c60／0x1a0064..0x1a0068 跳表→{FUN_6f377400,FUN_6f375810,FUN_6f3775c0,'
        'FUN_6f375a60,FUN_6f377b90}／其余→缺省臂 FUN_6f3a0250}＝**FUN_6f375810＝0x1a0065 臂**＝'
        'e0335:45「0x40060064 站→FUN_6f375ca0」读法与字节相抵（FUN_6f375ca0←0x50065 臂·勘正候选）')

    # ── S8e FUN_6f39a0e0 语境（CGameUI+0x210/+0x214 双帧校验·分派核与 FUN_6f3770b0 两站）──
    say('')
    say('── S8e FUN_6f39a0e0 语境（[CGameUI+0x210]/[+0x214] 双帧校验·分派核站＋FUN_6f3770b0 站）──')
    sha_pin(raw, 0x6f39a0e0, 0x6f39a4b7, 'e4ca56ca73f5f8c3f110e7fae7f9eebd5dd3c942c19f734fea42a94670dd8192',
            'S8e FUN_6f39a0e0 整体')
    pin(raw, 0x6f39a0e0, '558bec6aff68f8038e6f', 'S8e 序言+SEH 0x6f8e03f8')
    pin(raw, 0x6f39a10b, '83b97c010000000f8455030000', 'S8e [this+0x17c]==0→尾')
    pin(raw, 0x6f39a14e, '33c981780c6c67612b0f94c1', "S8e 'lga+' 门（R407/CBuildMode 同形）")
    pin(raw, 0x6f39a173, 'f7465c00010000', 'S8e test [rec+0x5c],0x100 门')
    tile(raw, 0x6f39a18e, 0x6f39a1ad, [
        (0x6f39a18e, 'p', '8b8310020000', 'eax=[CGameUI+0x210]'),
        (0x6f39a194, 'p', '8bbb14020000', 'edi=[CGameUI+0x214]'),
        (0x6f39a19a, 'p', '508945ec', 'push; [ebp-0x14]=[CGameUI+0x210]'),
        (0x6f39a19e, 'c', 0x6f350bb0, '帧校验（R407 join）'),
        (0x6f39a1a3, 'p', '578bcb8bf0', 'push edi; ecx=CGameUI; esi=校验结果'),
        (0x6f39a1a8, 'c', 0x6f350bb0, '帧校验（+0x214）'),
    ], 'S8e 双帧校验窗')
    tile(raw, 0x6f39a1b5, 0x6f39a1e0, [
        (0x6f39a1b5, 'p', '8b4508f6402001', 'eax=rec; test byte[rec+0x20],1'),
        (0x6f39a1bc, 'j', ('74', 0x6f39a1e0), 'je→分派核站'),
        (0x6f39a1be, 'p', '6a008b405c8bcb', 'push 0; eax=[rec+0x5c]; ecx=CGameUI'),
        (0x6f39a1c5, 'p', '24100fb6c0', 'and al,0x10; movzx eax,al'),
        (0x6f39a1ca, 'p', 'f7d86a001bc0', 'neg eax; push 0; sbb eax,eax'),
        (0x6f39a1d0, 'p', '05aa00000050', 'add eax,0xaa; push eax（bit4 置→0xa9／否则 0xaa）'),
        (0x6f39a1d6, 'c', 0x6f34fc10, '命令错误提示'),
        (0x6f39a1db, 'e', 0x6f39a454, 'jmp 尾'),
    ], 'S8e 错误码支（0xa9/0xaa·R247 join）')
    tile(raw, 0x6f39a1e0, 0x6f39a1f8, [
        (0x6f39a1e0, 'p', '8b550c85d2', 'edx=arg2; test edx,edx'),
        (0x6f39a1e5, 'j', ('74', 0x6f39a1f8), 'je→刷新支'),
        (0x6f39a1e7, 'p', '8b4dec6a005250', 'ecx=[ebp-0x14]（[CGameUI+0x210] 帧）; push 0; push arg2; push rec'),
        (0x6f39a1ee, 'c', 0x6f3a62a0, '分派核（R429 新站复钉）'),
        (0x6f39a1f3, 'e', 0x6f39a454, 'jmp 尾'),
    ], 'S8e 分派核站窗')
    tile(raw, 0x6f39a2fa, 0x6f39a31b, [
        (0x6f39a2fa, 'p', '837d0c04', 'cmp arg2,4'),
        (0x6f39a2fe, 'j', ('0f85', 0x6f39a1ff), 'jne→刷新支'),
        (0x6f39a304, 'p', '8b45086a00', 'eax=rec; push 0'),
        (0x6f39a309, 'p', 'f6402001', 'test byte[rec+0x20],1'),
        (0x6f39a30d, 'j', ('0f85', 0x6f39a1c0), 'jne→错误码支'),
        (0x6f39a313, 'p', '508bcf', 'push rec; ecx=[CGameUI+0x214] 帧'),
        (0x6f39a316, 'c', 0x6f3770b0, '→容器（this=[CGameUI+0x214] 帧·(rec,0)）'),
    ], 'S8e FUN_6f3770b0 站窗')
    say('[PASS] S8e FUN_6f39a0e0（983B/315 条·SEH 0x6f8e03f8）＝[this+0x17c] 门→rec 句柄解出＋lga+ 门＋'
        '[rec+0x5c]&0x100 门→[CGameUI+0x210]/[+0x214] 双帧经 FUN_6f350bb0 校验→'
        '+0x210 帧有效：byte[rec+0x20]&1→错误码 0xa9/0xaa 支／arg2≠0→FUN_6f3a62a0(帧,rec,arg2,0)／'
        '否则刷新支；+0x210 帧空支：arg2==4∧byte[rec+0x20]&1==0→**FUN_6f3770b0(ecx=[CGameUI+0x214] 帧; rec,0)'
        '＝该容器本站 this＝[CGameUI+0x214] 帧对象**（另一入口 FUN_6f376eb0 不设 ecx）')

    # ── S10 标注依据钉（读法所依 callee 字节面）──
    say('')
    say('── S10 标注依据钉（读法所依 callee 字节面）──')
    pin(raw, 0x6f272380, '8b81e0010000c3', 'S10 主选单位取器 [sel+0x1e0]')
    pin(raw, 0x6f2725e0, '8b890c02000085c9750333c0c36a00e81c030000c3', 'S10 选集首单位取器（[sel+0x20c] 链·空→0）')
    pin(raw, 0x6f668890, '568b353842be6f85f6750433c05ec38b01ff90ec000000508bcee881aab5ff5ec3',
         'S10 归属取器（vt+0xec→FUN_6f1c3330）')
    pin(raw, 0x6f3599f0, '568bf133d233c9e8a459ffff85c07408568bc8e8b8b5ffff5ec3',
         'S10 脏标体（CGameUI 取器→FUN_6f354fc0(CGameUI,0)）')
    pin(raw, 0x6f356ac0, '558bec53568bf1578b86fc03000083b8dc01000000750b', 'S10 模态菜单切换体头')
    pin(raw, 0x6f356ae2, '8b8eb40100008d9eb4010000', 'S10 当前模态菜单槽 [CGameUI+0x1b4]（e0177:31 join）')
    pin(raw, 0x6f356be1, '893b', 'S10 槽回写 [CGameUI+0x1b4]=新菜单')
    sha_pin(raw, 0x6f3ae810, 0x6f3ae86a, '8cdf94d238e3967273bf8e4fccb5a05dd88bda35078873b02598bd77245bf369',
            'S10 发送体位组装段')
    pin(raw, 0x6f3ae86a, '8b4d080bf28b550c56ff7510e8e5172f005e5dc21400', 'S10 发送体尾调 FUN_6f6a0060（ret 0x14）')
    pin(raw, 0x6f3c4390, '558bec8b450885c074058b500ceb0383caff89917401000085c0740d8b40108981780100005dc20400'
         'c78178010000ffffffff5dc20400', 'S10 双字段 setter 全体（+0x174/+0x178）')
    pin(raw, 0x6f3c33e0, '558bec568b75145756ff75108bf9ff750cff75088b4f0ce8e40f0000',
         'S10 CBuildMode slot3 头段（四参转发 FUN_6f3c43e0）')
    pin(raw, 0x6f3c3426, '33c981780c6c67612b0f44c8', "S10 CBuildMode 'lga+' 门")
    pin(raw, 0x6f3c3443, '576866001a006866001a00', 'S10 事件 0x1a0066 双推（激活通知）')
    say('[PASS] S10 读法所依 callee 字节面 15 钉')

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
    body_txt = '\n'.join(LINES) + '\n'
    if args.write:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(body_txt)
        h = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        print(f'--write 摘要落盘 {SUMMARY_PATH} sha256 {h}')
    if args.check:
        h_old = hashlib.sha256(open(SUMMARY_PATH, 'rb').read()).hexdigest()
        h_new = hashlib.sha256(body_txt.encode('utf-8')).hexdigest()
        same = h_old == h_new
        print(f'--check 摘要同哈希 = {same}（{h_new}）')
        if not same:
            rc = 1
    sys.exit(1 if rc else 0)
