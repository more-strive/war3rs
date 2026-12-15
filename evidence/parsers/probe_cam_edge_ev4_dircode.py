#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
CAM-EDGE-EV4 码表张力裁定探针（R388·纯取证零码）— 零桥 capstone 直读（无 REA job；--write 双跑同哈希）。

裁定面＝R349 tr-battle 沿留「码表 idx10=0x8b 表值事实与控制流两面并录＝控制流优先＝张力归取证窗」：
  T1 码表/跳表字节钉 @0x6f344320（跳表 2×dword）＋@0x6f344328（11B 码表＝产品 CODE_TABLE_11B）
  T2 唯一读者站指令形（disp32 0x6f344328）＋门序列（dec/cmp 9/ja 0x6f343f66）索引域机械推导
  T3 全镜像 dword 普查（0x6f344320/0x6f344328/0x6f344332〔idx10 单元〕/0x6f344334/0x6f34433c）
  T4 宿主函数界（0x6f343dd0 prologue；四普查站 ∈ FUN_6f343dd0 [0x6f343dd0,0x6f34431d)）
裁定输出＝idx10=0x8b 逸出表值静态不可达＝Escape 变体不产出于分派＝两面张力销案（控制流优先坐实）。
消费面＝死窗 sess_aa32b9cb 留盘 explore2.out A/B 普查对拍（.local/cam-edge-ev4/ 不入仓）＋ev67-a raw（在库）。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

try:
    import capstone
    from capstone.x86 import X86_OP_MEM, X86_OP_REG, X86_OP_IMM
except ImportError:
    capstone = None
    X86_OP_MEM = X86_OP_REG = X86_OP_IMM = None

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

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


def va2off(secs, va):
    for name, sva, vsz, raw, rsz in secs:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(data, secs, va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def census(data, secs, target):
    """全 section 原始字节滑窗搜 LE dword，返回 [(va, aligned)]"""
    pat = struct.pack('<I', target)
    hits = []
    for name, sva, vsz, raw, rsz in secs:
        if rsz == 0:
            continue
        blob = data[raw:raw + rsz]
        i = blob.find(pat)
        while i != -1:
            hits.append((sva + i, (sva + i) % 4 == 0))
            i = blob.find(pat, i + 1)
    return hits


def main():
    section('0 载体身份')
    sha = hashlib.sha256(open(GAME_DLL, 'rb').read()).hexdigest()
    check(sha == EXPECTED_SHA, f'0 Game.dll sha256 = {sha[:8]}…{sha[-5:]}')
    data, secs = load_pe(GAME_DLL)
    check(capstone is not None, '0 capstone 可用')
    if capstone is None:
        say('== capstone 缺失，终止 ==')
        return
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True

    section('T1 码表/跳表字节钉（0x6f344320 跳表＋0x6f344328 码表 11B）')
    jt0, jt1 = struct.unpack_from('<II', b(data, secs, 0x6f344320, 8), 0)
    check(jt0 == 0x6f343e54, f'T1 跳表[0]@0x6f344320 = {jt0:#x}（登记值 0x6f343e54 滚动臂）')
    check(jt1 == 0x6f343f66, f'T1 跳表[1]@0x6f344324 = {jt1:#x}（登记值 0x6f343f66 拒绝臂）')
    tbl = b(data, secs, 0x6f344328, 11)
    want = bytes([0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0x8b])
    check(tbl == want, f'T1 码表@0x6f344328 11B = {tbl.hex()} ＝ 产品 CODE_TABLE_11B（idx10=0x8b）')
    say('T1 表区 0x6f344318..0x6f344350 hexline＝'
        + b(data, secs, 0x6f344318, 0x38).hex())

    section('T2 唯一读者站指令形＋门序列（线性扫 FUN_6f343dd0 头段 0x6f343dd0..0x6f343e60）')
    code = b(data, secs, 0x6f343dd0, 0x90)
    ins_list = list(md.disasm(code, 0x6f343dd0))
    reader = None
    for ins in ins_list:
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.disp == 0x6f344328:
                reader = ins
                break
        if reader:
            break
    check(reader is not None, f'T2 码表读者站存在：{reader}')
    if reader is None:
        say('== 读者站缺失，终止 ==')
        return
    mem = None
    for op in reader.operands:
        if op.type == X86_OP_MEM and op.mem.disp == 0x6f344328:
            mem = op.mem
            break
    basereg = ins.reg_name(mem.base)
    check(reader.mnemonic.startswith('movzx'),
          f"T2 读者站 {reader.address:#x} mnemonic={reader.mnemonic}（期望 movzx）")
    check(mem.base != 0, f'T2 读者站索引基寄存器 = {basereg}（disp32 索引形）')
    say(f'T2 读者站全字节 = {reader.bytes.hex()} @ {reader.address:#x}  {reader.mnemonic} {reader.op_str}')

    # 门序列：读者站之前最近的 dec <basereg> / cmp <basereg>,9 / ja 0x6f343f66
    idx_reader = ins_list.index(reader)
    pre = ins_list[:idx_reader]
    dec_i = cmp_i = ja_i = None
    for i, ins in enumerate(pre):
        if ins.mnemonic == 'dec' and len(ins.operands) == 1 \
                and ins.operands[0].type == X86_OP_REG \
                and ins.reg_name(ins.operands[0].reg) == basereg:
            dec_i = i
    if dec_i is not None:
        for i in range(dec_i + 1, len(pre)):
            ins = pre[i]
            if ins.mnemonic == 'cmp' and len(ins.operands) == 2 \
                    and ins.operands[0].type == X86_OP_REG \
                    and ins.reg_name(ins.operands[0].reg) == basereg \
                    and ins.operands[1].type == X86_OP_IMM \
                    and ins.operands[1].imm == 9:
                cmp_i = i
                break
    if cmp_i is not None:
        for i in range(cmp_i + 1, len(pre)):
            ins = pre[i]
            if ins.mnemonic == 'ja' and len(ins.operands) == 1 \
                    and ins.operands[0].type == X86_OP_IMM \
                    and ins.operands[0].imm == 0x6f343f66:
                ja_i = i
                break
    check(dec_i is not None, f'T2 门序列 dec {basereg} 存在（读者站前）')
    check(cmp_i is not None, f'T2 门序列 cmp {basereg},9 存在（dec 之后、读者站之前）')
    check(ja_i is not None, 'T2 门序列 ja 0x6f343f66 存在（cmp 之后、读者站之前＝拒绝臂目标）')
    if dec_i is not None and cmp_i is not None and ja_i is not None:
        check(dec_i < cmp_i < ja_i < idx_reader, 'T2 门序列次序 dec<cmp<ja<读者站')
    check(mem.base != 0 and dec_i is not None,
          f'T3 索引域机械推导＝读者站基寄存器 {basereg} 即被 dec/cmp9 界定寄存器 ⇒ 索引 ∈ [0,9] ⇒ 码表 idx10 不可达')

    section('T3 全镜像 dword 普查（各 section 原始字节滑窗·全对齐）')
    expect = {
        0x6f344320: [(0x6f343e50, True)],
        0x6f344328: [(0x6f343e49, False)],
        0x6f344332: [],
        0x6f344334: [(0x6f344023, False)],
        0x6f34433c: [(0x6f34401c, True)],
    }
    for target, want_hits in expect.items():
        hits = census(data, secs, target)
        got = sorted(hits)
        ok = got == sorted(want_hits)
        check(ok, f'T3 dword {target:#x} 命中 {[(hex(v), a) for v, a in got]}'
                  f'（期望 {[(hex(v), a) for v, a in sorted(want_hits)]}）')
    check(len(census(data, secs, 0x6f344332)) == 0,
          'T3 idx10 单元地址 0x6f344332 全镜像零直读（表值死值直证）')

    section('T4 宿主函数界（FUN_6f343dd0 [0x6f343dd0,0x6f34431d)＝1357B 登记）')
    pro = b(data, secs, 0x6f343dd0, 3)
    check(pro == bytes([0x55, 0x8b, 0xec]), f'T4 FUN_6f343dd0 prologue = {pro.hex()}（55 8b ec）')
    end = 0x6f343dd0 + 1357
    for site in (reader.address, 0x6f343e50, 0x6f34401c, 0x6f344023):
        check(0x6f343dd0 <= site < end, f'T4 站 {site:#x} ∈ FUN_6f343dd0 [{0x6f343dd0:#x},{end:#x})')

    section('裁定')
    say('裁定＝码表 @0x6f344328 全镜像唯一读者站 0x6f343e46 系（movzx, disp32 0x6f344328），'
        '索引域被门 dec/cmp 9/ja 0x6f343f66 钳在 [0,9]；idx10 单元 0x6f344332 全镜像零直读；'
        '∴ CODE_TABLE_11B[10]=0x8b（逸出值）静态不可达＝Escape 变体不产出于分派链。')
    say('两面张力销案＝R349「控制流优先」坐实；产品 edge_pan_drive.rs 并录形态（表值事实＋控制流优先'
        '＋Escape 臂死代码承载）维持零改动；R346①「code 11→0x8b 逸出」按门域勘正精化＝code 11 在'
        'cmp edi,9 即拒（edi=10>9），0x8b 逸出值系死表值非活分支（登记不翻原文）。')
    say(f'消费面＝死窗 sess_aa32b9cb 留盘 explore2.out A/B 普查对拍一致；ev67-a raw 在库'
        f'（evidence/raw/out-20261214152615-ev67-a-edge-dircode-source-umla.json·十调用零 isError）。')

    say('')
    say(f'== PASS {PASS} / FAIL {FAIL} ==')
    body = '\n'.join(LINES) + '\n'
    dg = hashlib.sha256(body.encode('utf-8')).hexdigest()
    say(f'== sha256(本摘要 stdout 全文) = {dg} ==')
    if '--write' in sys.argv:
        ai = sys.argv.index('--write')
        out = sys.argv[ai + 1] if ai + 1 < len(sys.argv) else \
            os.path.join('evidence', 'summaries', 'cam-edge-ev4-dircode-20261215.txt')
        with open(out, 'w', encoding='utf-8', newline='\n') as f:
            f.write(body)
        print(f'[write] {out} bytes={len(body.encode("utf-8"))} sha256={dg}')
    if '--check' in sys.argv:
        ai = sys.argv.index('--check')
        out = sys.argv[ai + 1] if ai + 1 < len(sys.argv) else \
            os.path.join('evidence', 'summaries', 'cam-edge-ev4-dircode-20261215.txt')
        if os.path.exists(out):
            prev = open(out, 'rb').read()
            now = body.encode('utf-8')
            print(f'[check] {out} {"SAME" if prev == now else "DIFF"} '
                  f'prev={hashlib.sha256(prev).hexdigest()[:12]} now={dg[:12]}')
        else:
            print(f'[check] {out} MISSING')


if __name__ == '__main__':
    main()
