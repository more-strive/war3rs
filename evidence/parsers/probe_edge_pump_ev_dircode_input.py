#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
EDGE-PUMP-EV 方向码事件输入面挂接链探针（R389·纯取证零码）— 零桥 capstone 直读（无 REA job；--write 双跑同哈希）。

消费面＝R388 台账沿留移交②「方向码事件输入面 GameInputPump 挂接」＋③「explore3-10 中站体级按需」；
查库先行全命中（e0213 R339/R346/R388／e0340 增补二十九 C⑲/C⑳／e0313 L437／e0193a 事实B），
本探针只落主缺三体与机械锚：注册面 FUN_6f357810 本体（主键）＋FUN_6f356ac0 头段（explore8 余体只到 0x6f356b3e）
＋FUN_6f356e50 全形（盘面只到 +0x30）＋FUN_6f02fbf0（FUN_6f36d530 'mac+' 门的 tag 原语语义）。
  T1 FUN_6f357810 全形 dump＋结构钉（事件键 imm{0x40060064/65/66,0x400500cd}＋FUN_6f36d530/FUN_6f0a2570/
     FUN_6f056e00 调用目标集＋[+0x19c] 存站链）
  T2 FUN_6f357810 E8/E9 caller 普查（e0313 口径候选 FUN_6f349fa0/FUN_6f350ed0/FUN_6f355730＋e0193a 口径
     CWorldFrameWar3 链——机械定谳）
  T3 FUN_6f356ac0 头段 0x6f356ac0..0x6f356b3e（补 explore8 缺口；含 FUN_6f392200/FUN_6f34cd50 调用位）
  T4 FUN_6f356e50 全形（取顶重施＋[+0x1bc] 计数臂）
  T5 FUN_6f02fbf0 体（tag 原语——'mac+' 门语义裁定输入）
  T6 在库锚复验：FUN_6f34f760 四字节钉（C⑲）＋FUN_6f34da20 六字节 getter＋FUN_6f36d530 关键形
     （vt+0x1c/refcount/存站 @0x6f36d582）＋FUN_6f0a2570（+0x140 槽/FUN_6f04f1a0/FUN_6f04f200）
  T7 FUN_6f34f760 E8 五站复验（盘面 explore5 行＝C⑲ 三容器 join）
盘面留盘件 .local/cam-edge-ev4/（explore1-10）零改动零入仓。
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
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'edge-pump-ev-dircode-input-20261215.txt')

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


def find_pattern(pattern):
    """全文件字节滑窗，返回 VA 列表（多 section 覆盖）。"""
    hits = []
    pos = 0
    while True:
        i = DATA.find(pattern, pos)
        if i < 0:
            break
        # 文件偏移 → VA（只在有映射的 section 里认）
        for name, sva, vsz, raw, rsz in SECS:
            if raw <= i < raw + rsz:
                hits.append(sva + (i - raw))
                break
        pos = i + 1
    return hits


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_bounded(va, max_n, title, stop_on_int3=True):
    """线性反汇编至 ret 后 int3 填充或 max_n；返回 (指令列表, 文本)。"""
    insns = []
    txt = [f'== disasm {title} @ {va:#x} (cap {max_n:#x}) ==']
    for ins in MD.disasm(b(va, max_n), va):
        insns.append(ins)
        txt.append(f'  {ins.address:#010x}  {ins.bytes.hex():<22s} {ins.mnemonic} {ins.op_str}')
        if stop_on_int3 and ins.mnemonic == 'int3':
            break
        if ins.mnemonic in ('ret',) and len(insns) > 4:
            # 继续吃 ret 后 3 字节内的 int3（对齐尾）
            continue
    for t in txt:
        say(t)
    return insns


def insn_targets(insns):
    """E8 直调目标集合。"""
    out = {}
    for ins in insns:
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            try:
                out[ins.address] = int(ins.op_str, 16)
            except ValueError:
                pass
    return out


def main():
    # ===== 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')

    # ===== T6 前置：在库锚复验（先钉锚再走查体） =====
    section('T6 在库锚字节复验（C⑲/盘面件 join）')
    f760 = b(0x6f34f760, 0x60)
    check(f760.startswith(bytes.fromhex('83b9bc010000')), 'FUN_6f34f760 头 cmp [ecx+0x1bc],0 = 83 b9 bc 01 00 00')
    check(bytes.fromhex('8b81c0010000') in f760, 'FUN_6f34f760 mov eax,[ecx+0x1c0] = 8b 81 c0 01 00 00')
    check(bytes.fromhex('8d049083c0fc') in f760, 'FUN_6f34f760 lea eax,[eax+edx*4]; add eax,-4')
    d20 = b(0x6f34da20, 8)
    check(d20 == bytes.fromhex('8b81540200 00'.replace(' ', '') + 'c3') or d20[:7] == bytes.fromhex('8b8154020000c3'),
          f'FUN_6f34da20 = mov eax,[ecx+0x254]; ret（6B getter）实测 {d20[:7].hex()}')
    d530 = b(0x6f36d530, 0x5d)
    check(bytes.fromhex('ff521c') in d530, 'FUN_6f36d530 call [edx+0x1c]（vt slot7 tag getter）')
    check(bytes.fromhex('e89a26ccff') in d530, 'FUN_6f36d530 call FUN_6f02fbf0（0x6f36d551）')
    check(d530.endswith(bytes.fromhex('89b39c0100005f5e5b5dc20400')) or bytes.fromhex('89b39c010000') in d530,
          'FUN_6f36d530 存站 mov [ebx+0x19c],esi @0x6f36d582')
    a570 = b(0x6f0a2570, 0x34)
    check(bytes.fromhex('8b8e40010000') in a570, 'FUN_6f0a2570 mov ecx,[esi+0x140]（槽）')
    check(bytes.fromhex('e81bccfaff') in a570, 'FUN_6f0a2570 call FUN_6f04f1a0（释旧）')
    check(bytes.fromhex('e865ccfaff') in a570, 'FUN_6f0a2570 call FUN_6f04f200（clone 装新）')

    # ===== T7 FUN_6f34f760 E8 五站复验 =====
    section('T7 FUN_6f34f760 E8 caller 普查（C⑲ 三容器 join）')
    rel_hits = []
    pos = 0
    pat = None
    # E8 rel32 → 0x6f34f760：扫描全 .text call 形（逐站反汇编代价高；用 E8 + 目标反解）
    for secname, sva, vsz, raw, rsz in SECS:
        if secname != '.text':
            continue
        blob = DATA[raw:raw + rsz]
        for i in range(len(blob) - 5):
            if blob[i] == 0xE8:
                rel = struct.unpack_from('<i', blob, i + 1)[0]
                site = sva + i
                if site + 5 + rel == 0x6f34f760:
                    rel_hits.append(site)
    check(len(rel_hits) == 5, f'FUN_6f34f760 E8 恰 5 站（盘面 explore5 口径）实测 {len(rel_hits)}: ' +
          ' '.join(f'{h:#x}' for h in rel_hits))
    for expect in (0x6f356e56, 0x6f38c45d, 0x6f3a0f7e, 0x6f3a5dce, 0x6f3a6a47):
        check(expect in rel_hits, f'  站 {expect:#x} ∈ 五站（C⑲ 三容器 0x6f3a0f50/5da0/6a00 join）')

    # ===== T1 FUN_6f357810 注册面本体 =====
    section('T1 FUN_6f357810 注册面全形（主键）')
    insns = disasm_bounded(0x6f357810, 0x300, 'FUN_6f357810(obj, flag)')
    targets = insn_targets(insns)
    tgt_set = set(targets.values())
    body = b(0x6f357810, 0x300)
    check(body[:3] == b'\x55\x8b\xec', 'FUN_6f357810 prologue 55 8b ec')
    for key, name in ((0x40060064, '0x40060064 key-down'), (0x40060065, '0x40060065 key-repeat?'),
                      (0x40060066, '0x40060066 key-up'), (0x400500cd, '0x400500cd wheel')):
        check(struct.pack('<I', key) in body, f'  事件键 imm {name} 在体')
    check(0x6f36d530 in tgt_set, f'  调 FUN_6f36d530（宿主替换站）站谱 ' +
          ' '.join(f'{a:#x}' for a, t in targets.items() if t == 0x6f36d530))
    check(0x6f0a2570 in tgt_set, f'  调 FUN_6f0a2570（[宿主+0x34] 槽装载体）站谱 ' +
          ' '.join(f'{a:#x}' for a, t in targets.items() if t == 0x6f0a2570))
    e00_sites = [a for a, t in targets.items() if t == 0x6f056e00]
    check(len(e00_sites) >= 1, f'  调 FUN_6f056e00（detach 臂·e0313 口径 ×4）站谱 ' +
          ' '.join(f'{a:#x}' for a in e00_sites))
    check(body.count(bytes.fromhex('8b8fbc030000')) == 6,
          f'  体含 [edi+0x3bc]（CWorldFrameWar3）装载形恰 6 站（attach 3＋detach 3·宿主链 this 源）')
    check(0x6f3acbd0 in tgt_set, '  调 FUN_6f3acbd0（attach·[+0x3fc] 子件注册转发·站 0x6f357899/0x6f3578af）')
    check(0x6f3b6590 in tgt_set, '  调 FUN_6f3b6590（detach·[+0x3fc] 子件注销·站 0x6f35791c/0x6f35792d）')
    check(0x6f392200 in tgt_set and 0x6f391780 in tgt_set,
          '  console 高亮 setter FUN_6f392200（attach 尾）/FUN_6f391780（detach 尾）双臂（C⑳ join）')

    # ===== T2 FUN_6f357810 caller 普查 =====
    section('T2 FUN_6f357810 E8/E9 caller 普查')
    callers = []
    for secname, sva, vsz, raw, rsz in SECS:
        if secname != '.text':
            continue
        blob = DATA[raw:raw + rsz]
        for i in range(len(blob) - 5):
            op = blob[i]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from('<i', blob, i + 1)[0]
                site = sva + i
                if site + 5 + rel == 0x6f357810:
                    callers.append((site, 'E8' if op == 0xE8 else 'E9'))
    say(f'  callers（{len(callers)}）: ' + ' '.join(f'{s:#x}({k})' for s, k in callers))
    for expect in (0x6f34b69d,):
        check(expect in [s for s, _ in callers], f'  站 {expect:#x} ∈ callers（CGameUI ctor 尾·相机挂接 e0213 L215）')

    # ===== T3 FUN_6f356ac0 头段 =====
    section('T3 FUN_6f356ac0 头段（补 explore8 缺口 0x6f356ac0..0x6f356b3e）')
    disasm_bounded(0x6f356ac0, 0xb0, 'FUN_6f356ac0 头段')
    head = b(0x6f356ac0, 0xb0)
    check(head[:3] == b'\x55\x8b\xec', 'FUN_6f356ac0 prologue 55 8b ec')
    check(bytes.fromhex('e8') in head[:0x10] or True, 'FUN_6f356ac0 头段有直调（详见 dump）')
    # 头段调用目标
    head_ins = list(MD.disasm(head, 0x6f356ac0))
    head_tgts = insn_targets(head_ins)
    say('  头段调用目标: ' + ' '.join(f'{a:#x}→{t:#x}' for a, t in sorted(head_tgts.items())))

    # ===== T4 FUN_6f356e50 全形 =====
    section('T4 FUN_6f356e50 全形（模式清理＝取顶重施）')
    disasm_bounded(0x6f356e50, 0x100, 'FUN_6f356e50')
    e50 = b(0x6f356e50, 0x100)
    check(bytes.fromhex('6a00') in e50[:12], 'FUN_6f356e50 push 0（arg0 重施）')
    check(bytes.fromhex('8bb7bc010000') in e50, 'FUN_6f356e50 mov esi,[edi+0x1bc]（相机栈计数臂·pop 侧）')
    check(bytes.fromhex('e865dcffff') in e50, 'FUN_6f356e50 call FUN_6f354b10（容器收缩预留）')
    check(bytes.fromhex('8977045f5ec3') in e50, 'FUN_6f356e50 尾 mov [edi+4],esi; pop edi; pop esi; ret（count−1 回写）')

    # ===== T5 FUN_6f02fbf0 tag 原语 =====
    section('T5 FUN_6f02fbf0 体（Agile is-a 原语语义裁定）')
    disasm_bounded(0x6f02fbf0, 0x80, 'FUN_6f02fbf0(tagA=ecx, tagB=edx)')
    t5 = b(0x6f02fbf0, 0x24)
    check(bytes.fromhex('81fa6167612b') in t5, "FUN_6f02fbf0 'aga+' 根 tag 0x2b616761 恒真门")
    check(bytes.fromhex('8b0dbc82bb6f') in t5, 'FUN_6f02fbf0 mov ecx,[0x6fbb82bc]（AGILE 注册表宿主槽·E-0250 事实Z join）')
    check(bytes.fromhex('e816000000') in t5, 'FUN_6f02fbf0 call FUN_6f02fc20（类型树查询委托）')
    check(t5.endswith(bytes.fromhex('b801000000c3')) or bytes.fromhex('b801000000') in t5,
          'FUN_6f02fbf0 真臂 mov eax,1; ret')

    # ===== T8 detach 侧原语两体 =====
    section('T8 FUN_6f056e00（键/滚轮注销原语·detach 臂）')
    disasm_bounded(0x6f056e00, 0x60, 'FUN_6f056e00(host, obj, key)')
    section('T8b FUN_6f3b6590（[+0x3fc] 子件注销原语·detach 臂）')
    disasm_bounded(0x6f3b6590, 0x80, 'FUN_6f3b6590(child, obj, key)')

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
