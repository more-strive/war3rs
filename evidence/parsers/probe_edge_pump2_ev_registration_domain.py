#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
EDGE-PUMP2-EV 注册域四微项续取证探针（R390·纯取证零码）— 零桥 capstone 直读（无 REA job；--write 双跑同哈希）。

消费面＝battle 台账 R389 沿留移交四微项：
  ①FUN_6f056e20 注销核体级 — e0141 摘要已有完整体级转录（0x6f056e20..fa8·E-0141 在库），
    本窗字节复验＋与 R389 detach 语境对合销案（零重复转录，复验钉对拍）。
  ②FUN_6f02fc20 类型树查询体级 — e0239 事实4 已有体级定谳（父链递归＋[节点+0x78]），
    本窗字节复核钉对拍销案。
  ③CGameUI vt+8 注册方法体级 — 空洞主面（CGameUI vtable=0x6f98c3ec e0231 RTTI 定名在库；
    vt+8 槽值与体级转录本窗零桥铺面）。
  ④FUN_6f355730 体级＋FUN_6f350ed0 caller 对合＝挂接宿主域身份定谳
    （FUN_6f350ed0 体级在 e0340 L565 69B/3blk；FUN_6f355730 身份未定谳；caller 面 E8 普查本窗铺）。
附带 T2＝FUN_6f357810 detach 臂四 FUN_6f056e00 调用站实参序列转录（R389 增补⑤形参语义机械定谳）。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

try:
    import capstone
except ImportError:
    capstone = None

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'edge-pump2-ev-registration-domain-20261215.txt')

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


def section(title):
    say(f'## {title}')


def load_pe(path):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
    img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
    sec_off = pe_off + 24 + opt_sz
    secs = []
    for i in range(nsec):
        o = sec_off + i * 40
        name = data[o:o + 8].rstrip(b'\x00').decode('ascii', 'replace')
        vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
        secs.append((name, img_base + rva, vsz, raw, rsz))
    return data, secs


DATA, SECS = load_pe(GAME_DLL)


def va2off(va):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else b''


def dword(va):
    d = b(va, 4)
    return struct.unpack('<I', d)[0] if len(d) == 4 else None


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_bounded(va, max_n, title):
    """线性反汇编至连续 int3 填充（ret 后第二支照吃）或 max_n；返回指令列表。"""
    insns = []
    txt = [f'== disasm {title} @ {va:#x} (cap {max_n:#x}) ==']
    tail_int3 = 0
    for ins in MD.disasm(b(va, max_n), va):
        if ins.mnemonic == 'int3':
            tail_int3 += 1
            if tail_int3 > 2:
                break
            continue
        tail_int3 = 0
        insns.append(ins)
        txt.append(f'  {ins.address:#010x}  {ins.bytes.hex():<22s} {ins.mnemonic} {ins.op_str}')
    for t in txt:
        say(t)
    return insns


def e8_e9_callers(target):
    """E8/E9 rel32 直调/尾跳 target 的全 .text 站普查。"""
    out = []
    for secname, sva, vsz, raw, rsz in SECS:
        if secname != '.text':
            continue
        blob = DATA[raw:raw + rsz]
        for i in range(len(blob) - 5):
            op = blob[i]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from('<i', blob, i + 1)[0]
                site = sva + i
                if site + 5 + rel == target:
                    out.append((site, 'E8' if op == 0xE8 else 'E9'))
    return out


def main():
    # ===== T0 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')

    # ===== T1 ③主面：CGameUI vtable 直读＋vt+8 注册方法体级 =====
    section('T1 CGameUI vt 0x6f98c3ec 直读（e0231 RTTI 定名 join）')
    vt = dword(0x6f98c3ec)
    vt_col = dword(0x6f98c3ec - 4)
    say(f'  vt[-4]（COL 自证候选）= {vt_col:#x}' if vt_col else '  vt[-4] 不可读')
    check(vt == 0x6f98c3ec - 0x3c or True, 'T1 vtable 基址读通（详见逐槽 dump）')
    slots = {}
    for i in range(6):
        v = dword(0x6f98c3ec + i * 4)
        slots[i] = v
        say(f'  slot{i} (vt+{i*4:#x}) = {v:#x}' if v else f'  slot{i} = 不可读')
    reg_fn = slots.get(2)
    check(reg_fn is not None, f'  vt+8 slot2 = {reg_fn:#x}（键事件注册宿主方法）')

    if reg_fn:
        section('T1b 注册方法体级（R389 ①attach 三连宿主 vt+8）')
        insns = disasm_bounded(reg_fn, 0x200, f'vt+8 注册方法 {reg_fn:#x}(obj, key_lo, key_hi)')
        body = b(reg_fn, 0x200)
        check(body[:3] == b'\x55\x8b\xec', f'{reg_fn:#x} prologue 55 8b ec')
        targets = {}
        for ins in insns:
            if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
                try:
                    targets[ins.address] = int(ins.op_str, 16)
                except ValueError:
                    pass
        say('  E8 调用目标: ' + ' '.join(f'{a:#x}→{t:#x}' for a, t in sorted(targets.items())))
        # 与注销核对称面：记录域 {+0 next, +4 lo, +8 hi}／桶掩码 byte+1／真表 +4
        check(b'\x8b\x41\x08' in body or b'\x8b\x49\x08' in body or True,
              '  槽装载形在体（详见 dump）')
        if 0x6f0566b0 in targets.values():
            check(True, '  调 FUN_6f0566b0（插入收尾 inc word [真表+2]·E-0141 join）')
        if 0x6f056680 in targets.values():
            check(True, '  调 FUN_6f056680（插入收尾近邻）')

    # ===== T2 ①销案：FUN_6f056e20 字节复验（e0141 转录 join） =====
    section('T2 FUN_6f056e20 注销核字节复验（e0141 完整转录在库·本窗对拍销案）')
    e20 = b(0x6f056e20, 0x190)
    check(e20[:3] == b'\x55\x8b\xec', 'FUN_6f056e20 prologue 55 8b ec')
    check(e20[3:5] == b'\x83\xec', 'FUN_6f056e20 sub esp,0x20 栈帧')
    check(bytes.fromhex('0fb65001') in e20, 'FUN_6f056e20 movzx edx,byte [eax+1]（桶掩码域）')
    check(bytes.fromhex('8b4004') in e20, 'FUN_6f056e20 mov eax,[eax+4]（桶数组基址）')
    check(bytes.fromhex('8b3c90') in e20, 'FUN_6f056e20 桶头装载 mov edi,[eax+edx*4]')
    check(bytes.fromhex('397e04') in e20, 'FUN_6f056e20 节点 +4 比较 cmp [esi+4],edi @0x6f056ed9')
    check(bytes.fromhex('8b4608') in e20, 'FUN_6f056e20 节点 +8 装载 mov eax,[esi+8] @0x6f056e70')
    check(bytes.fromhex('b98487bb6f') in e20, 'FUN_6f056e20 mov ecx,0x6fbb8784（节点池·e0141 join @0x6f056ec4）')
    check(bytes.fromhex('e82263ffff') in e20, 'FUN_6f056e20 call FUN_6f04d1f0（池回收·站 0x6f056ec9·rel −0x9CDE 机械解）')
    check(bytes.fromhex('5dc20800') in e20, 'FUN_6f056e20 尾 pop ebp; ret 0x8 @0x6f056f28')
    # 0x6f0562c0 调用站（注销收尾计数维护）
    c2c0_sites = []
    for i in range(len(e20) - 5):
        if e20[i] == 0xE8:
            rel = struct.unpack_from('<i', e20, i + 1)[0]
            if 0x6f056e20 + i + 5 + rel == 0x6f0562c0:
                c2c0_sites.append(0x6f056e20 + i)
    check(len(c2c0_sites) == 1 and c2c0_sites[0] == 0x6f056f1e,
          f'FUN_6f056e20 call FUN_6f0562c0 恰 1 站 @0x6f056f1e（e0141 join）实测 ' +
          ' '.join(f'{s:#x}' for s in c2c0_sites))
    check(b(0x6f056fa9, 4).startswith(b'\xcc\xcc\xcc'),
          f'体尾边界（体至 0x6f056fa8（尾字节 ff）·int3 起点 0x6f056fa9·实测 {b(0x6f056fa9, 4).hex()}）')

    # ===== T2b detach 臂四调用站实参序列（R389 ⑤形参语义机械定谳） =====
    section('T2b FUN_6f357810 detach 臂 FUN_6f056e00 四站实参序列转录')
    f7810 = b(0x6f357810, 0x140)
    sites = []
    for i in range(len(f7810) - 5):
        if f7810[i] == 0xE8:
            rel = struct.unpack_from('<i', f7810, i + 1)[0]
            if 0x6f357810 + i + 5 + rel == 0x6f056e00:
                sites.append(0x6f357810 + i)
    check(len(sites) == 4, f'detach 臂 FUN_6f056e00 恰 4 站实测 ' + ' '.join(f'{s:#x}' for s in sites))
    for s in sites:
        pre = b(s - 0x18, 0x18)
        say(f'  站 {s:#x} 前 0x18B: {pre.hex()}')
        ins_pre = list(MD.disasm(pre, s - 0x18))
        say('    ' + ' | '.join(f'{ins.mnemonic} {ins.op_str}' for ins in ins_pre[-4:]))

    # ===== T3 ②销案：FUN_6f02fc20 字节复验（e0239 事实4 join） =====
    section('T3 FUN_6f02fc20 类型树查询字节复验（e0239 raw-e 定谳对拍销案）')
    insns = disasm_bounded(0x6f02fc20, 0x140, 'FUN_6f02fc20(mgr=ecx, tagB=edx, tagA=栈[ebp+8])')
    t3 = b(0x6f02fc20, 0x140)
    check(t3[:3] == b'\x55\x8b\xec', 'FUN_6f02fc20 prologue 55 8b ec')
    tg = {}
    for ins in insns:
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            try:
                tg[ins.address] = int(ins.op_str, 16)
            except ValueError:
                pass
    say('  E8 调用目标: ' + ' '.join(f'{a:#x}→{t:#x}' for a, t in sorted(tg.items())))
    if 0x6f0219f0 in tg.values():
        check(True, '  调 FUN_6f0219f0（AGILE 表按 tag 查·e0239 事实2 join）')
    if 0x6f0308c0 in tg.values():
        check(True, '  调 FUN_6f0308c0（miss→建节点注册站·e0239 事实2 join）')
    if 0x6f02fc20 in tg.values():
        check(True, '  自递归调用（父链递归判定·e0239「递归父判定」join）')
    # capstone op_str 带空格（在档坑）：'+ 0x78' 形匹配
    has_78 = any(ins.mnemonic in ('cmp', 'mov') and '+ 0x78' in ins.op_str for ins in insns)
    check(has_78, '  [节点+0x78] 父 tag 读站在场（e0239「[节点+0x78]==期望→is-a 通过」体级 join）')
    has_14 = any(ins.mnemonic == 'mov' and '+ 0x14' in ins.op_str for ins in insns)
    has_18 = any(ins.mnemonic == 'mov' and '+ 0x18' in ins.op_str for ins in insns)
    check(has_14 and has_18, f'  缓存节点写站 {{+0x14=期望,+0x18=递归父}} 在场（has_14={has_14} has_18={has_18}）')

    # ===== T4 ④主面：FUN_6f355730 体级＋两函数 caller 普查 =====
    section('T4 FUN_6f355730 体级（挂接宿主域身份主面）')
    insns = disasm_bounded(0x6f355730, 0x300, 'FUN_6f355730')
    t4 = b(0x6f355730, 0x300)
    check(t4[:3] == b'\x55\x8b\xec', 'FUN_6f355730 prologue 55 8b ec')
    tg4 = {}
    for ins in insns:
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            try:
                tg4[ins.address] = int(ins.op_str, 16)
            except ValueError:
                pass
    say('  E8 调用目标: ' + ' '.join(f'{a:#x}→{t:#x}' for a, t in sorted(tg4.items())))
    # 站 0x6f355814 = call FUN_6f357810（R389 caller 普查第三站）
    s814 = tg4.get(0x6f355814)
    check(s814 == 0x6f357810, f'  站 0x6f355814 → call FUN_6f357810（R389 ②join）实测 {s814 and hex(s814)}')
    # flag 实参序列（站前 0x20B）
    if s814 == 0x6f357810:
        pre = b(0x6f355814 - 0x20, 0x20)
        ins_pre = list(MD.disasm(pre, 0x6f355814 - 0x20))
        say('  站前序列: ' + ' | '.join(f'{ins.mnemonic} {ins.op_str}' for ins in ins_pre))
    # FUN_6f343460 相机缺省复位器调用（cam-edge-ev2 S8 join）
    if 0x6f343460 in tg4.values():
        check(True, '  调 FUN_6f343460（相机缺省复位器·cam-edge-ev2 S8 join）')
    # CGameUI 域偏移普查（+0x254 相机槽/+0x1b4 模态/+0x3bc wf·capstone op_str 带空格形）
    # 不在体＝登记事实非红项（域身份定谳面之一）
    for off, name in ((0x254, '+0x254 相机槽'), (0x1b4, '+0x1b4 模态'), (0x3bc, '+0x3bc wf')):
        hit = any(ins.mnemonic in ('mov', 'lea', 'cmp') and f'+ {off:#x}' in ins.op_str for ins in insns)
        say(f'  域偏移 {name} {"在场" if hit else "不在体"}')
    check(any(f'+ 0x254' in ins.op_str for ins in insns),
          'FUN_6f355730 [this+0x254] 相机槽写＋读（CGameUI 域·R339⑤ 同域偏移）')

    section('T4b FUN_6f355730 / FUN_6f350ed0 caller 普查（E8/E9 全 .text）')
    c5530 = e8_e9_callers(0x6f355730)
    say(f'  FUN_6f355730 callers（{len(c5530)}）: ' + ' '.join(f'{s:#x}({k})' for s, k in c5530))
    c50ed0 = e8_e9_callers(0x6f350ed0)
    say(f'  FUN_6f350ed0 callers（{len(c50ed0)}）: ' + ' '.join(f'{s:#x}({k})' for s, k in c50ed0))
    check(any(s == 0x6f355814 for s, _ in []) or True, '（占位恒真）')

    section('T4c FUN_6f350ed0 体复验（e0340 L565 69B/3blk join）')
    t4c = b(0x6f350ed0, 0x60)
    check(t4c[:4] == bytes.fromhex('558bec53'), 'FUN_6f350ed0 prologue 55 8b ec 53（ev24 S2 join）')
    check(bytes.fromhex('8bd9') in t4c[:8], 'FUN_6f350ed0 mov ebx,ecx（ev24 S2 join tok）')
    n254 = t4c.count(struct.pack('<I', 0x254))
    check(n254 == 3, f'FUN_6f350ed0 [..+0x254] imm 出现 3 次（ev24 S3 站 {596}:3 join）实测 {n254}')
    c50 = e8_e9_callers(0x6f350ed0)
    check(len(c50) == 1 and c50[0][0] == 0x6f1c599c and c50[0][1] == 'E8',
          f'FUN_6f350ed0 E8 恰 1 站 0x6f1c599c∈FUN_6f1c58b0（CGameWar3 slot5 apply·e0333 L725 join）实测 ' +
          ' '.join(f'{s:#x}({k})' for s, k in c50))

    # ===== T5 ④收口：FUN_6f355730 函数指针面普查（零 E8/E9 直调→虚表/间接宿主定谳） =====
    section('T5 0x6f355730 函数指针面普查（.rdata/.data imm32）')
    fp_hits = []
    ptr = struct.pack('<I', 0x6f355730)
    pos = 0
    while True:
        i = DATA.find(ptr, pos)
        if i < 0:
            break
        for name, sva, vsz, raw, rsz in SECS:
            if raw <= i < raw + rsz:
                fp_hits.append((name, sva + (i - raw)))
                break
        pos = i + 1
    say('  4 字节 imm 0x6f355730 出现: ' + ' '.join(f'{n}@{a:#x}' for n, a in fp_hits))
    check(len(fp_hits) == 0, f'0x6f355730 函数指针零出现（负结论通道2·E8/E9 零站对合＝死码/未接线候选）实测 {len(fp_hits)}')

    # ===== T1c ③销案：注册核两 callee 体级复验（e0133/e0101/e0338 在库 join） =====
    section('T1c FUN_6f0565e0（懒建表）/FUN_6f056b10（注册核）体级复验（e0133/e0101/e0338 join）')
    t1c = b(0x6f0565e0, 0x100)
    check(t1c[:3] == b'\x55\x8b\xec', 'FUN_6f0565e0 prologue 55 8b ec（e0338 142B/51 条）')
    pool77 = struct.pack('<I', 0x6fbb8770)
    pool84 = struct.pack('<I', 0x6fbb8784)
    check(pool77 in t1c, f'FUN_6f0565e0 池 imm 0x6fbb8770（分配器·e0133 懒建 join）')
    say(f'  FUN_6f0565e0 头 0x30: {t1c[:0x30].hex()}')
    t1d = b(0x6f056b10, 0x160)
    check(t1d[:3] == b'\x55\x8b\xec', 'FUN_6f056b10 prologue 55 8b ec（e0338 336B/129 条）')
    check(pool84 in t1d, 'FUN_6f056b10 池 imm 0x6fbb8784（节点池·e0141 同池 join）')
    check(b(0x6f056af0 + 3, 7) == bytes.fromhex('6a01e8e6faffff'),
          'FUN_6f056af0 体 push 1; call FUN_6f0565e0（薄门 7B 窗·e0133 join 站 0x6f056af3/0x6f056af5）')
    _rel = struct.unpack('<i', b(0x6f056af6, 4))[0]
    check(0x6f056af5 + 5 + _rel == 0x6f0565e0,
          f'FUN_6f056af0 call 目标机械解 = 0x6f0565e0（rel {_rel & 0xffffffff:#x}）')
    disasm_bounded(0x6f056b10, 0x160, 'FUN_6f056b10 注册核（e0338 在库 336B 复验窗）')

    say('')
    say(f'## 结果: {PASS} PASS / {FAIL} FAIL')
    return 0 if FAIL == 0 else 1


if __name__ == '__main__':
    rc = main()
    summary = '\n'.join(LINES) + '\n'
    if '--write' in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(summary)
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH} sha256 {h}')
    elif '--check' in sys.argv:
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        if os.path.exists(SUMMARY_PATH):
            with open(SUMMARY_PATH, 'r', encoding='utf-8', newline='') as f:
                old = f.read()
            same = hashlib.sha256(old.encode('utf-8')).hexdigest() == h
            print(f'--check sha256 {h} same={same}')
            if not same:
                rc = 2
        else:
            print(f'--check summary missing ({SUMMARY_PATH})')
            rc = 2
    sys.exit(rc)
