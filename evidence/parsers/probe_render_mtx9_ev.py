#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx9_ev.py — RENDER-MTX9-EV 窗零桥探针（worldrender 台账 w44 第 135 轮）。

任务面＝第 134 轮（RENDER-MTX8-EV）沿留②③（e0302 域件·同窗自任接续）：
  ②0x6f7863a0 全形（R133 五尾挂站＋R116 相机带站共六 caller 的薄壳）
  ③BIND 下游两体 0x6f786580／0x6f7860d0 体级＋其私有数组助手三体
    0x6f786890／0x6f7863c0／0x6f786aa0。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 70–72）：
  - 事实 70＝0x6f786580＝ID 查表体（ecx=this·edx=id → [[this+0x28]+id*4]·裸 ret 7B）；
    0x6f7860d0＝父子挂接体（ret 4）：父 ID==-1 → 子对象追加 this+0xa8 根表
    ｛+0 cap/+4 used/+8 base/+0xc gran·CAnimObj* 数组·内联扩容｝；否则查父
    （0x6f786580）返 0 即败（→R131 事实 62 报错串「parented to invalid object
    index」）→0x6f786890(&父+0xb4) 取槽→写子对象；R133「无参取柄」读法勘正。
  - 事实 71＝数组助手三体：0x6f7863c0＝缺省粒度（n<0x40 取 ≤n 的 2 幂·下限 1；
    n≥0x40 →gran=0x40）；0x6f786aa0＝reserve（#405 重分配→败则 #401→逐 dword
    搬移→#403 释放·tag 0x6fbb4d64 '.PAUCAnimObj@@'）；0x6f786890＝追加取槽。
  - 事实 72＝0x6f7863a0＝标量轨记录构造薄壳（第 4 壳）→浮点族构造体 #1
    0x6f780270(轨,目的记录,类型)；八成员同形（96 条/244B）仅源步 4 操作数异
    ｛8/0x10/0x14｝；构造体第 3 栈参＝类型开关（4→保持源/0→0/1→源值>1 钳为 1/其余保持
    →再映射 {0,1,3,2}）且 [数据段+0x1c]==0 不建 ⇒ R131 事实 61／R133 事实 64「步长」实为
    插值强制模式实参（遍历体预置 ebx∈{1,4}）＝勘误登记。
  - join＝绑定目标 +0x78/+0x7c 对＝相机带容器（FUN_6f7850b0 内联分配·步 0xdc）
    ＝R134「未入族对」销案。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用
扫描）；不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、
零 REA job。

运行：python -I evidence/parsers/probe_render_mtx9_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx9-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx9-ev/（gen_probe.py 钉值生成器＋probe_template.py）留盘不入仓。
钉值由 gen_probe.py 自字节派生，不手抄。
"""
import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx9-ev.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = []
FAILS = []
SUM = []


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


DATA = open(DLL, 'rb').read()
check('S0_dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA,
      hashlib.sha256(DATA).hexdigest())


def pe_sections(buf):
    e = struct.unpack_from('<I', buf, 0x3C)[0]
    nsec = struct.unpack_from('<H', buf, e + 6)[0]
    optsz = struct.unpack_from('<H', buf, e + 20)[0]
    base = struct.unpack_from('<I', buf, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = buf[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsize, va, rsize, raw = struct.unpack_from('<IIII', s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return secs


SECS = pe_sections(DATA)


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def cstr(va, n=64):
    b = rd(va, n)
    k = b.find(b'\0')
    return b[:k if k >= 0 else n]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes=16384):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def listing(entry):
    ins = disasm(entry)
    lines = ['0x%08x: %-20s %s %s' % (a, hx, m, o) for (a, sz, m, o, hx) in ins]
    return '\n'.join(lines), ins


def first_diff(a, b):
    la, lb = a.split('\n'), b.split('\n')
    for i in range(max(len(la), len(lb))):
        x = la[i] if i < len(la) else '<none>'
        y = lb[i] if i < len(lb) else '<none>'
        if x != y:
            return 'L%d cur[%s] pin[%s]' % (i + 1, x, y)
    return ''


def at(ins, addr):
    row = [i for i in ins if i[0] == addr]
    return row[0] if len(row) == 1 else None


def expect_pinned(entry, name, n, end):
    text, ins = listing(entry)
    e_end = entry + sum(i[1] for i in ins)
    check('%s_extent' % name, len(ins) == n and e_end == end,
          'ins=%d end=0x%x (want n=%d end=0x%x)' % (len(ins), e_end, n, end))
    ok = text == PIN.get(entry)
    check('%s_listing' % name, ok, 'first diff: %s' % first_diff(text, PIN.get(entry) or ''))
    return ins


def expect_bytes(ins, addr, hexstr, name):
    r = at(ins, addr)
    check(name, r is not None and r[4] == hexstr, r[4] if r else 'addr 0x%x not decoded' % addr)


def expect_ins(ins, addr, text, name):
    r = at(ins, addr)
    check(name, r is not None and ('%s %s' % (r[2], r[3])).strip() == text,
          ('%s %s' % (r[2], r[3])).strip() if r else 'addr 0x%x not decoded' % addr)


def expect_call(ins, addr, target, name):
    r = at(ins, addr)
    check(name, r is not None and r[2] == 'call' and r[3] == '0x%x' % target,
          ('%s %s' % (r[2], r[3])) if r else 'addr 0x%x not decoded' % addr)


def expect_pad(name, a, b):
    raw = rd(a, b - a)
    check(name, raw == b'\xcc' * (b - a), raw.hex())


TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def scan_rel32(target):
    hits = []
    for op in (b'\xe8', b'\xe9'):
        i = 0
        while True:
            j = TEXT.find(op, i)
            if j < 0 or j + 5 > len(TEXT):
                break
            rel = struct.unpack_from('<i', TEXT, j + 1)[0]
            frm = TEXT_VA + j
            if frm + 5 + rel == target:
                hits.append((frm, op[:1].hex()))
            i = j + 1
    return hits


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for buf, sva in ((TEXT, TEXT_VA), (RDATA, RDATA_VA), (DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
    return out


# ------------------------------------------------------------ pinned listings
PIN = {}
PIN[0x6f7863a0] = r'''0x6f7863a0: 55                   push ebp
0x6f7863a1: 8bec                 mov ebp, esp
0x6f7863a3: ff7510               push dword ptr [ebp + 0x10]
0x6f7863a6: ff7508               push dword ptr [ebp + 8]
0x6f7863a9: ff750c               push dword ptr [ebp + 0xc]
0x6f7863ac: e8bf9effff           call 0x6f780270
0x6f7863b1: 5d                   pop ebp
0x6f7863b2: c20c00               ret 0xc'''
PIN[0x6f786580] = r'''0x6f786580: 8b4128               mov eax, dword ptr [ecx + 0x28]
0x6f786583: 8b0490               mov eax, dword ptr [eax + edx*4]
0x6f786586: c3                   ret '''
PIN[0x6f7860d0] = r'''0x6f7860d0: 55                   push ebp
0x6f7860d1: 8bec                 mov ebp, esp
0x6f7860d3: 53                   push ebx
0x6f7860d4: 8bda                 mov ebx, edx
0x6f7860d6: 8b5508               mov edx, dword ptr [ebp + 8]
0x6f7860d9: 83faff               cmp edx, -1
0x6f7860dc: 7557                 jne 0x6f786135
0x6f7860de: 56                   push esi
0x6f7860df: 8bb1ac000000         mov esi, dword ptr [ecx + 0xac]
0x6f7860e5: 57                   push edi
0x6f7860e6: 8db9a8000000         lea edi, [ecx + 0xa8]
0x6f7860ec: 46                   inc esi
0x6f7860ed: 3b37                 cmp esi, dword ptr [edi]
0x6f7860ef: 7627                 jbe 0x6f786118
0x6f7860f1: 8b4f0c               mov ecx, dword ptr [edi + 0xc]
0x6f7860f4: 85c9                 test ecx, ecx
0x6f7860f6: 750a                 jne 0x6f786102
0x6f7860f8: 56                   push esi
0x6f7860f9: 8bcf                 mov ecx, edi
0x6f7860fb: e8c0020000           call 0x6f7863c0
0x6f786100: 8bc8                 mov ecx, eax
0x6f786102: 33d2                 xor edx, edx
0x6f786104: 8bc6                 mov eax, esi
0x6f786106: f7f1                 div ecx
0x6f786108: 85d2                 test edx, edx
0x6f78610a: 7404                 je 0x6f786110
0x6f78610c: 2bca                 sub ecx, edx
0x6f78610e: 03f1                 add esi, ecx
0x6f786110: 56                   push esi
0x6f786111: 8bcf                 mov ecx, edi
0x6f786113: e888090000           call 0x6f786aa0
0x6f786118: 8b4f04               mov ecx, dword ptr [edi + 4]
0x6f78611b: 8b4708               mov eax, dword ptr [edi + 8]
0x6f78611e: 8d1488               lea edx, [eax + ecx*4]
0x6f786121: 8d4101               lea eax, [ecx + 1]
0x6f786124: 894704               mov dword ptr [edi + 4], eax
0x6f786127: b801000000           mov eax, 1
0x6f78612c: 5f                   pop edi
0x6f78612d: 5e                   pop esi
0x6f78612e: 891a                 mov dword ptr [edx], ebx
0x6f786130: 5b                   pop ebx
0x6f786131: 5d                   pop ebp
0x6f786132: c20400               ret 4
0x6f786135: e846040000           call 0x6f786580
0x6f78613a: 85c0                 test eax, eax
0x6f78613c: 7505                 jne 0x6f786143
0x6f78613e: 5b                   pop ebx
0x6f78613f: 5d                   pop ebp
0x6f786140: c20400               ret 4
0x6f786143: 8d88b4000000         lea ecx, [eax + 0xb4]
0x6f786149: e842070000           call 0x6f786890
0x6f78614e: 8918                 mov dword ptr [eax], ebx
0x6f786150: b801000000           mov eax, 1
0x6f786155: 5b                   pop ebx
0x6f786156: 5d                   pop ebp
0x6f786157: c20400               ret 4'''
PIN[0x6f786890] = r'''0x6f786890: 56                   push esi
0x6f786891: 57                   push edi
0x6f786892: 8bf9                 mov edi, ecx
0x6f786894: 8b7704               mov esi, dword ptr [edi + 4]
0x6f786897: 46                   inc esi
0x6f786898: 3b37                 cmp esi, dword ptr [edi]
0x6f78689a: 7627                 jbe 0x6f7868c3
0x6f78689c: 8b4f0c               mov ecx, dword ptr [edi + 0xc]
0x6f78689f: 85c9                 test ecx, ecx
0x6f7868a1: 750a                 jne 0x6f7868ad
0x6f7868a3: 56                   push esi
0x6f7868a4: 8bcf                 mov ecx, edi
0x6f7868a6: e815fbffff           call 0x6f7863c0
0x6f7868ab: 8bc8                 mov ecx, eax
0x6f7868ad: 33d2                 xor edx, edx
0x6f7868af: 8bc6                 mov eax, esi
0x6f7868b1: f7f1                 div ecx
0x6f7868b3: 85d2                 test edx, edx
0x6f7868b5: 7404                 je 0x6f7868bb
0x6f7868b7: 2bca                 sub ecx, edx
0x6f7868b9: 03f1                 add esi, ecx
0x6f7868bb: 56                   push esi
0x6f7868bc: 8bcf                 mov ecx, edi
0x6f7868be: e8dd010000           call 0x6f786aa0
0x6f7868c3: 8b4f04               mov ecx, dword ptr [edi + 4]
0x6f7868c6: 8b4708               mov eax, dword ptr [edi + 8]
0x6f7868c9: 8d0488               lea eax, [eax + ecx*4]
0x6f7868cc: 41                   inc ecx
0x6f7868cd: 894f04               mov dword ptr [edi + 4], ecx
0x6f7868d0: 5f                   pop edi
0x6f7868d1: 5e                   pop esi
0x6f7868d2: c3                   ret '''
PIN[0x6f7863c0] = r'''0x6f7863c0: 55                   push ebp
0x6f7863c1: 8bec                 mov ebp, esp
0x6f7863c3: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f7863c6: 83f840               cmp eax, 0x40
0x6f7863c9: 731e                 jae 0x6f7863e9
0x6f7863cb: 8d48ff               lea ecx, [eax - 1]
0x6f7863ce: 23c8                 and ecx, eax
0x6f7863d0: 7409                 je 0x6f7863db
0x6f7863d2: 8bc1                 mov eax, ecx
0x6f7863d4: 8d48ff               lea ecx, [eax - 1]
0x6f7863d7: 23c8                 and ecx, eax
0x6f7863d9: 75f7                 jne 0x6f7863d2
0x6f7863db: b901000000           mov ecx, 1
0x6f7863e0: 3bc1                 cmp eax, ecx
0x6f7863e2: 0f42c1               cmovb eax, ecx
0x6f7863e5: 5d                   pop ebp
0x6f7863e6: c20400               ret 4
0x6f7863e9: c7410c40000000       mov dword ptr [ecx + 0xc], 0x40
0x6f7863f0: b840000000           mov eax, 0x40
0x6f7863f5: 5d                   pop ebp
0x6f7863f6: c20400               ret 4'''
PIN[0x6f786aa0] = r'''0x6f786aa0: 55                   push ebp
0x6f786aa1: 8bec                 mov ebp, esp
0x6f786aa3: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f786aa6: 53                   push ebx
0x6f786aa7: 56                   push esi
0x6f786aa8: 57                   push edi
0x6f786aa9: 6a10                 push 0x10
0x6f786aab: 6afe                 push -2
0x6f786aad: 8bd9                 mov ebx, ecx
0x6f786aaf: 8d348500000000       lea esi, [eax*4]
0x6f786ab6: 68644dbb6f           push 0x6fbb4d64
0x6f786abb: 56                   push esi
0x6f786abc: 8b7b08               mov edi, dword ptr [ebx + 8]
0x6f786abf: 57                   push edi
0x6f786ac0: 8903                 mov dword ptr [ebx], eax
0x6f786ac2: e8679b99ff           call 0x6f12062e
0x6f786ac7: 894308               mov dword ptr [ebx + 8], eax
0x6f786aca: 85c0                 test eax, eax
0x6f786acc: 754c                 jne 0x6f786b1a
0x6f786ace: 50                   push eax
0x6f786acf: 6afe                 push -2
0x6f786ad1: 68644dbb6f           push 0x6fbb4d64
0x6f786ad6: 56                   push esi
0x6f786ad7: e84c9b99ff           call 0x6f120628
0x6f786adc: 894308               mov dword ptr [ebx + 8], eax
0x6f786adf: 85ff                 test edi, edi
0x6f786ae1: 7437                 je 0x6f786b1a
0x6f786ae3: 8b7304               mov esi, dword ptr [ebx + 4]
0x6f786ae6: 397508               cmp dword ptr [ebp + 8], esi
0x6f786ae9: 0f427508             cmovb esi, dword ptr [ebp + 8]
0x6f786aed: 33c0                 xor eax, eax
0x6f786aef: 85f6                 test esi, esi
0x6f786af1: 7418                 je 0x6f786b0b
0x6f786af3: 8b5308               mov edx, dword ptr [ebx + 8]
0x6f786af6: 8d0c8500000000       lea ecx, [eax*4]
0x6f786afd: 03d1                 add edx, ecx
0x6f786aff: 7405                 je 0x6f786b06
0x6f786b01: 8b0c39               mov ecx, dword ptr [ecx + edi]
0x6f786b04: 890a                 mov dword ptr [edx], ecx
0x6f786b06: 40                   inc eax
0x6f786b07: 3bc6                 cmp eax, esi
0x6f786b09: 72e8                 jb 0x6f786af3
0x6f786b0b: 6a00                 push 0
0x6f786b0d: 6afe                 push -2
0x6f786b0f: 68644dbb6f           push 0x6fbb4d64
0x6f786b14: 57                   push edi
0x6f786b15: e8b49a99ff           call 0x6f1205ce
0x6f786b1a: 5f                   pop edi
0x6f786b1b: 5e                   pop esi
0x6f786b1c: 5b                   pop ebx
0x6f786b1d: 5d                   pop ebp
0x6f786b1e: c20400               ret 4'''
PIN[0x6f7860b0] = r'''0x6f7860b0: 55                   push ebp
0x6f7860b1: 8bec                 mov ebp, esp
0x6f7860b3: ff7510               push dword ptr [ebp + 0x10]
0x6f7860b6: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f7860b9: 0534010000           add eax, 0x134
0x6f7860be: 50                   push eax
0x6f7860bf: ff750c               push dword ptr [ebp + 0xc]
0x6f7860c2: e8a9a5ffff           call 0x6f780670
0x6f7860c7: 5d                   pop ebp
0x6f7860c8: c20c00               ret 0xc'''
PIN[0x6f780270] = r'''0x6f780270: 55                   push ebp
0x6f780271: 8bec                 mov ebp, esp
0x6f780273: 51                   push ecx
0x6f780274: 8b4d10               mov ecx, dword ptr [ebp + 0x10]
0x6f780277: 8955fc               mov dword ptr [ebp - 4], edx
0x6f78027a: 57                   push edi
0x6f78027b: 8b7d08               mov edi, dword ptr [ebp + 8]
0x6f78027e: 8b4710               mov eax, dword ptr [edi + 0x10]
0x6f780281: 83f904               cmp ecx, 4
0x6f780284: 7414                 je 0x6f78029a
0x6f780286: 83e900               sub ecx, 0
0x6f780289: 740d                 je 0x6f780298
0x6f78028b: 49                   dec ecx
0x6f78028c: 750c                 jne 0x6f78029a
0x6f78028e: 83f801               cmp eax, 1
0x6f780291: 7e07                 jle 0x6f78029a
0x6f780293: 8d4101               lea eax, [ecx + 1]
0x6f780296: eb02                 jmp 0x6f78029a
0x6f780298: 33c0                 xor eax, eax
0x6f78029a: 83e800               sub eax, 0
0x6f78029d: 741d                 je 0x6f7802bc
0x6f78029f: 48                   dec eax
0x6f7802a0: 7413                 je 0x6f7802b5
0x6f7802a2: 83e802               sub eax, 2
0x6f7802a5: 7407                 je 0x6f7802ae
0x6f7802a7: b902000000           mov ecx, 2
0x6f7802ac: eb10                 jmp 0x6f7802be
0x6f7802ae: b903000000           mov ecx, 3
0x6f7802b3: eb09                 jmp 0x6f7802be
0x6f7802b5: b901000000           mov ecx, 1
0x6f7802ba: eb02                 jmp 0x6f7802be
0x6f7802bc: 33c9                 xor ecx, ecx
0x6f7802be: 837f0400             cmp dword ptr [edi + 4], 0
0x6f7802c2: 894d08               mov dword ptr [ebp + 8], ecx
0x6f7802c5: 0f8492000000         je 0x6f78035d
0x6f7802cb: 837a1c00             cmp dword ptr [edx + 0x1c], 0
0x6f7802cf: 0f8488000000         je 0x6f78035d
0x6f7802d5: 8b4714               mov eax, dword ptr [edi + 0x14]
0x6f7802d8: 53                   push ebx
0x6f7802d9: 8b5d0c               mov ebx, dword ptr [ebp + 0xc]
0x6f7802dc: 56                   push esi
0x6f7802dd: 8b7708               mov esi, dword ptr [edi + 8]
0x6f7802e0: 894314               mov dword ptr [ebx + 0x14], eax
0x6f7802e3: 83f8ff               cmp eax, -1
0x6f7802e6: 7407                 je 0x6f7802ef
0x6f7802e8: 8b06                 mov eax, dword ptr [esi]
0x6f7802ea: 894510               mov dword ptr [ebp + 0x10], eax
0x6f7802ed: eb07                 jmp 0x6f7802f6
0x6f7802ef: c7451000000000       mov dword ptr [ebp + 0x10], 0
0x6f7802f6: 894b18               mov dword ptr [ebx + 0x18], ecx
0x6f7802f9: 8bcb                 mov ecx, ebx
0x6f7802fb: ff7704               push dword ptr [edi + 4]
0x6f7802fe: e82d890000           call 0x6f788c30
0x6f780303: 837d0802             cmp dword ptr [ebp + 8], 2
0x6f780307: 8b7f04               mov edi, dword ptr [edi + 4]
0x6f78030a: 7c26                 jl 0x6f780332
0x6f78030c: 85ff                 test edi, edi
0x6f78030e: 743d                 je 0x6f78034d
0x6f780310: 83c608               add esi, 8
0x6f780313: 8d4604               lea eax, [esi + 4]
0x6f780316: 8bcb                 mov ecx, ebx
0x6f780318: 50                   push eax
0x6f780319: 56                   push esi
0x6f78031a: 8d46fc               lea eax, [esi - 4]
0x6f78031d: 50                   push eax
0x6f78031e: 8b46f8               mov eax, dword ptr [esi - 8]
0x6f780321: 2b4510               sub eax, dword ptr [ebp + 0x10]
0x6f780324: 50                   push eax
0x6f780325: e8764b0000           call 0x6f784ea0
0x6f78032a: 83c610               add esi, 0x10
0x6f78032d: 4f                   dec edi
0x6f78032e: 75e3                 jne 0x6f780313
0x6f780330: eb1b                 jmp 0x6f78034d
0x6f780332: 85ff                 test edi, edi
0x6f780334: 7417                 je 0x6f78034d
0x6f780336: 8d4604               lea eax, [esi + 4]
0x6f780339: 8bcb                 mov ecx, ebx
0x6f78033b: 50                   push eax
0x6f78033c: 8b06                 mov eax, dword ptr [esi]
0x6f78033e: 2b4510               sub eax, dword ptr [ebp + 0x10]
0x6f780341: 50                   push eax
0x6f780342: e8994b0000           call 0x6f784ee0
0x6f780347: 8d7610               lea esi, [esi + 0x10]
0x6f78034a: 4f                   dec edi
0x6f78034b: 75e9                 jne 0x6f780336
0x6f78034d: 8b45fc               mov eax, dword ptr [ebp - 4]
0x6f780350: 8bcb                 mov ecx, ebx
0x6f780352: 83c018               add eax, 0x18
0x6f780355: 50                   push eax
0x6f780356: e8359d0000           call 0x6f78a090
0x6f78035b: 5e                   pop esi
0x6f78035c: 5b                   pop ebx
0x6f78035d: 5f                   pop edi
0x6f78035e: 8be5                 mov esp, ebp
0x6f780360: 5d                   pop ebp
0x6f780361: c20c00               ret 0xc'''

# --------------------------------------------- S1 0x6f7863a0 tail thin shell
ins = expect_pinned(0x6f7863a0, 'S1_shell', 8, 0x6f7863b5)
expect_ins(ins, 0x6f7863a3, 'push dword ptr [ebp + 0x10]', 'S1_push_type')
expect_ins(ins, 0x6f7863a6, 'push dword ptr [ebp + 8]', 'S1_push_dst')
expect_ins(ins, 0x6f7863a9, 'push dword ptr [ebp + 0xc]', 'S1_push_track')
expect_call(ins, 0x6f7863ac, 0x6f780270, 'S1_call_ctor1')
expect_ins(ins, 0x6f7863b2, 'ret 0xc', 'S1_ret_c')

# --------------------------------------------- S2 0x6f786580 ID table lookup
ins = expect_pinned(0x6f786580, 'S2_lookup', 3, 0x6f786587)
expect_bytes(ins, 0x6f786580, '8b4128', 'S2_table_28')
expect_bytes(ins, 0x6f786583, '8b0490', 'S2_index_edx4')
expect_ins(ins, 0x6f786586, 'ret', 'S2_bare_ret')

# --------------------------------------------- S3 0x6f7860d0 parent/child bind
ins = expect_pinned(0x6f7860d0, 'S3_bindapply', 56, 0x6f78615a)
expect_ins(ins, 0x6f7860d4, 'mov ebx, edx', 'S3_child_edx')
expect_ins(ins, 0x6f7860d6, 'mov edx, dword ptr [ebp + 8]', 'S3_parent_arg')
expect_ins(ins, 0x6f7860d9, 'cmp edx, -1', 'S3_parent_minus1')
expect_ins(ins, 0x6f7860dc, 'jne 0x6f786135', 'S3_jne_named_parent')
expect_ins(ins, 0x6f7860df, 'mov esi, dword ptr [ecx + 0xac]', 'S3_root_used_ac')
expect_bytes(ins, 0x6f7860e6, '8db9a8000000', 'S3_root_hdr_a8')
expect_ins(ins, 0x6f7860ec, 'inc esi', 'S3_used_plus1')
expect_bytes(ins, 0x6f7860ed, '3b37', 'S3_cmp_used_cap')
expect_ins(ins, 0x6f7860ef, 'jbe 0x6f786118', 'S3_jbe_no_grow')
expect_ins(ins, 0x6f7860f1, 'mov ecx, dword ptr [edi + 0xc]', 'S3_gran_read')
expect_ins(ins, 0x6f7860f6, 'jne 0x6f786102', 'S3_gran_set')
expect_call(ins, 0x6f7860fb, 0x6f7863c0, 'S3_call_default_gran')
expect_ins(ins, 0x6f786106, 'div ecx', 'S3_div_gran')
expect_ins(ins, 0x6f78610e, 'add esi, ecx', 'S3_round_up')
expect_call(ins, 0x6f786113, 0x6f786aa0, 'S3_call_reserve')
expect_ins(ins, 0x6f786118, 'mov ecx, dword ptr [edi + 4]', 'S3_used_read')
expect_ins(ins, 0x6f78611b, 'mov eax, dword ptr [edi + 8]', 'S3_base_read')
expect_bytes(ins, 0x6f78611e, '8d1488', 'S3_slot_addr')
expect_ins(ins, 0x6f786124, 'mov dword ptr [edi + 4], eax', 'S3_used_write')
expect_bytes(ins, 0x6f78612e, '891a', 'S3_store_child')
expect_ins(ins, 0x6f786132, 'ret 4', 'S3_ret_root')
expect_call(ins, 0x6f786135, 0x6f786580, 'S3_call_lookup_parent')
expect_ins(ins, 0x6f78613a, 'test eax, eax', 'S3_parent_null')
expect_ins(ins, 0x6f786140, 'ret 4', 'S3_ret_fail')
expect_bytes(ins, 0x6f786143, '8d88b4000000', 'S3_child_hdr_b4')
expect_call(ins, 0x6f786149, 0x6f786890, 'S3_call_append_slot')
expect_bytes(ins, 0x6f78614e, '8918', 'S3_store_into_slot')
expect_ins(ins, 0x6f786150, 'mov eax, 1', 'S3_success')
expect_ins(ins, 0x6f786157, 'ret 4', 'S3_ret_child')
check('S3_no_eax_clear_before_fail_ret', at(ins, 0x6f78613e)[2] == 'pop'
      and at(ins, 0x6f78613c)[2] == 'jne', 'fail path must reuse eax==0 from lookup')

# --------------------------------------------- S4 0x6f786890 append-return-slot
ins = expect_pinned(0x6f786890, 'S4_append', 32, 0x6f7868d3)
expect_call(ins, 0x6f7868a6, 0x6f7863c0, 'S4_call_default_gran')
expect_call(ins, 0x6f7868be, 0x6f786aa0, 'S4_call_reserve')
expect_bytes(ins, 0x6f7868c9, '8d0488', 'S4_slot_addr')
expect_bytes(ins, 0x6f7868cd, '894f04', 'S4_used_write')
expect_ins(ins, 0x6f7868d2, 'ret', 'S4_bare_ret')

# --------------------------------------------- S5 0x6f7863c0 default granularity
ins = expect_pinned(0x6f7863c0, 'S5_gran', 21, 0x6f7863f9)
expect_ins(ins, 0x6f7863c6, 'cmp eax, 0x40', 'S5_cmp_0x40')
expect_bytes(ins, 0x6f7863ce, '23c8', 'S5_and_pow2')
expect_bytes(ins, 0x6f7863e2, '0f42c1', 'S5_cmovb_min1')
expect_bytes(ins, 0x6f7863e9, 'c7410c40000000', 'S5_store_gran_0x40')
expect_ins(ins, 0x6f7863f0, 'mov eax, 0x40', 'S5_ret_0x40')


def model_gran(n):
    """Hand model of 0x6f7863c0 (returns (gran, stored))."""
    if n >= 0x40:
        return 0x40, True
    x = n
    while (x - 1) & x:
        x = (x - 1) & x
    return (x if x >= 1 else 1), False


def emu_gran(n):
    """Byte-faithful integer emulation of the instruction path (no x86 engine)."""
    eax = n
    if eax >= 0x40:
        return 0x40
    ecx = (eax - 1) & 0xffffffff
    ecx &= eax
    if ecx != 0:
        eax = ecx
        while True:
            ecx = (eax - 1) & 0xffffffff
            ecx &= eax
            if ecx == 0:
                break
            eax = ecx
    ecx = 1
    if eax < ecx:
        eax = ecx
    return eax


vec_ok = True
for n in (0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 100, 0x7fffffff):
    a, stored = model_gran(n)
    b = emu_gran(n)
    if a != b or stored != (n >= 0x40):
        vec_ok = False
check('S5_gran_model_vs_bytepath', vec_ok)

# --------------------------------------------- S6 0x6f786aa0 reserve
ins = expect_pinned(0x6f786aa0, 'S6_reserve', 52, 0x6f786b21)
expect_bytes(ins, 0x6f786aa9, '6a10', 'S6_push_0x10')
expect_bytes(ins, 0x6f786aab, '6afe', 'S6_push_m2')
expect_bytes(ins, 0x6f786aaf, '8d348500000000', 'S6_bytes_x4')
expect_bytes(ins, 0x6f786ab6, '68644dbb6f', 'S6_push_tag')
expect_bytes(ins, 0x6f786ac0, '8903', 'S6_cap_write')
expect_call(ins, 0x6f786ac2, 0x6f12062e, 'S6_call_405')
expect_bytes(ins, 0x6f786ac7, '894308', 'S6_base_write')
expect_call(ins, 0x6f786ad7, 0x6f120628, 'S6_call_401')
expect_ins(ins, 0x6f786ae6, 'cmp dword ptr [ebp + 8], esi', 'S6_cmp_new_old')
expect_bytes(ins, 0x6f786ae9, '0f427508', 'S6_cmovb_min')
expect_call(ins, 0x6f786b15, 0x6f1205ce, 'S6_call_403')
expect_ins(ins, 0x6f786b1e, 'ret 4', 'S6_ret4')

# --------------------------------------------- S7 float-family constructor
FAM = [(0x6f780270, 8), (0x6f780370, 8), (0x6f780470, 0x10), (0x6f780570, 8),
       (0x6f780670, 8), (0x6f780770, 0x14), (0x6f780870, 0x10), (0x6f780970, 0x10)]


def norm(ins):
    out = []
    for a, sz, m, o, hx in ins:
        if (m == 'call' or m[0] == 'j') and re.fullmatch(r'0x[0-9a-f]+', o):
            o = 'T'
        out.append((m, o, sz))
    return out


def stride_txt(s):
    return 'esi, %d' % s if s < 10 else 'esi, 0x%x' % s


ref = None
for va, stride in FAM:
    ins = disasm(va)
    end = va + sum(i[1] for i in ins)
    check('S7_member_0x%x_extent' % va, len(ins) == 96 and end == va + 0xf4,
          'ins=%d end=0x%x' % (len(ins), end))
    check('S7_member_0x%x_stride' % va, len(ins) > 58 and ins[58][2] == 'add'
          and ins[58][3] == stride_txt(stride),
          (ins[58][2] + ' ' + ins[58][3]) if len(ins) > 58 else 'short')
    n = norm(ins)
    if ref is None:
        ref = n
        ref_va = va
    else:
        d = sorted(set(k for k, (x, y) in enumerate(zip(ref, n)) if x != y))
        want = [] if stride == 8 else [58, 59, 63, 65, 69, 82]
        check('S7_member_0x%x_isomorphic_mod_stride' % va, len(n) == len(ref) and d == want,
              'diff idx=%s want %s' % (d, want))
ins = expect_pinned(0x6f780270, 'S7_ctor1', 96, 0x6f780364)
expect_ins(ins, 0x6f780274, 'mov ecx, dword ptr [ebp + 0x10]', 'S7_type_arg3')
expect_ins(ins, 0x6f78027b, 'mov edi, dword ptr [ebp + 8]', 'S7_track_arg1')
expect_ins(ins, 0x6f780281, 'cmp ecx, 4', 'S7_type_cmp4')
expect_ins(ins, 0x6f780286, 'sub ecx, 0', 'S7_type_sub0')
expect_ins(ins, 0x6f78028b, 'dec ecx', 'S7_type_dec1')
expect_ins(ins, 0x6f78028e, 'cmp eax, 1', 'S7_type1_cmp_src_1')
expect_ins(ins, 0x6f780291, 'jle 0x6f78029a', 'S7_type1_jle_keep')
expect_ins(ins, 0x6f780293, 'lea eax, [ecx + 1]', 'S7_type1_clamp_to_1')
expect_ins(ins, 0x6f7802a2, 'sub eax, 2', 'S7_remap_sub2')
expect_ins(ins, 0x6f7802cb, 'cmp dword ptr [edx + 0x1c], 0', 'S7_gate_dataseg_1c')
expect_bytes(ins, 0x6f7802f6, '894b18', 'S7_write_18_interp')
expect_ins(ins, 0x6f7802be, 'cmp dword ptr [edi + 4], 0', 'S7_gate_srckeys')

# --------------------------------------------- S8 thunks / IAT / tag
for name, th, iat, val in [('S8_403', 0x6f1205ce, 0x6f94e5c8, 0x80000193),
                           ('S8_401', 0x6f120628, 0x6f94e678, 0x80000191),
                           ('S8_405', 0x6f12062e, 0x6f94e67c, 0x80000195)]:
    raw = rd(th, 6)
    check('%s_thunk_0x%x' % (name, th), raw[:2] == b'\xff\x25' and struct.unpack('<I', raw[2:6])[0] == iat,
          raw.hex())
    check('%s_iat_0x%x' % (name, iat), struct.unpack('<I', rd(iat, 4))[0] == val,
          '0x%08x' % struct.unpack('<I', rd(iat, 4))[0])
check('S8_tag_canimobj', cstr(0x6fbb4d64) == b'.PAUCAnimObj@@', cstr(0x6fbb4d64))

# --------------------------------------------- S9 caller census
for tgt, sites in [(0x6f7863a0, [0x6f775379, 0x6f7756c5, 0x6f77582d, 0x6f775963, 0x6f775a82, 0x6f785155]),
                   (0x6f786580, [0x6f777086, 0x6f786135]),
                   (0x6f7860d0, [0x6f777092]),
                   (0x6f786890, [0x6f786149]),
                   (0x6f7863c0, [0x6f7860fb, 0x6f7868a6, 0x6f786cc1]),
                   (0x6f786aa0, [0x6f786113, 0x6f7868be, 0x6f786cd9])]:
    hits = scan_rel32(tgt)
    e8 = sorted(f for (f, op) in hits if op == 'e8')
    e9 = [f for (f, op) in hits if op == 'e9']
    check('S9_e8_0x%x' % tgt, e8 == sites, 'hits=%s' % ['0x%x' % f for f in e8])
    check('S9_e9_0x%x' % tgt, e9 == [], 'hits=%s' % ['0x%x' % f for f in e9])
    imm = scan_imm32(tgt)
    check('S9_imm32_0x%x' % tgt, imm == [], 'hits=%s' % ['0x%x' % a for a in imm])

# --------------------------------------------- S10 pads / boundaries
for name, a, b in [
    ('S10_pad_after_shell', 0x6f7863b5, 0x6f7863c0),
    ('S10_pad_after_gran', 0x6f7863f9, 0x6f786400),
    ('S10_pad_after_lookup', 0x6f786587, 0x6f786590),
    ('S10_pad_after_register', 0x6f7860ae, 0x6f7860b0),
    ('S10_pad_before_bindapply', 0x6f7860cb, 0x6f7860d0),
    ('S10_pad_after_bindapply', 0x6f78615a, 0x6f786160),
    ('S10_pad_after_append', 0x6f7868d3, 0x6f7868e0),
    ('S10_pad_after_reserve', 0x6f786b21, 0x6f786b30),
]:
    expect_pad(name, a, b)
w = expect_pinned(0x6f7860b0, 'S10_neighbor_wrap', 10, 0x6f7860cb)
expect_call(w, 0x6f7860c2, 0x6f780670, 'S10_neighbor_wrap_target')
check('S10_bindapply_ret_forms', [i[0] for i in disasm(0x6f7860d0) if i[2] == 'ret']
      == [0x6f786132, 0x6f786140, 0x6f786157], 'ret sites')
check('S10_gran_ret_forms', [i[0] for i in disasm(0x6f7863c0) if i[2] == 'ret']
      == [0x6f7863e6, 0x6f7863f6], 'ret sites')

# --------------------------------------------- S11 stride-vs-interp erratum chain
t = disasm(0x6f776010)
expect_bytes(t, 0x6f776016, 'f6450c04', 'S11_trav_test_flag_bit2')
expect_bytes(t, 0x6f77601f, 'bb04000000', 'S11_trav_ebx_4')
expect_bytes(t, 0x6f776025, 'bf01000000', 'S11_trav_edi_1')
expect_bytes(t, 0x6f77602d, '0f45df', 'S11_trav_cmovne_ebx_edi')
expect_bytes(t, 0x6f776042, '53', 'S11_trav_push_ebx_bone_site')
b = disasm(0x6f7753f0)
expect_ins(b, 0x6f775447, 'push dword ptr [ebp + 0x18]', 'S11_bone_push_arg5')
a = disasm(0x6f775b60)
expect_ins(a, 0x6f775bad, 'mov esi, dword ptr [ebp + 0x18]', 'S11_attach_arg5')
expect_ins(a, 0x6f775bb3, 'push esi', 'S11_attach_push_to_wrap')
w = disasm(0x6f786380)
expect_ins(w, 0x6f786383, 'push dword ptr [ebp + 0x10]', 'S11_wrap_push_arg3_to_ctor')
s = disasm(0x6f7863a0)
expect_ins(s, 0x6f7863a3, 'push dword ptr [ebp + 0x10]', 'S11_shell_push_arg3_to_ctor')

# --------------------------------------------- S12 camera-band join (+0x78/+0x7c)
c = disasm(0x6f7850b0)
expect_ins(c, 0x6f7850b6, 'mov eax, dword ptr [edx + 0x7c]', 'S12_cam_count_7c')
expect_bytes(c, 0x6f7850ba, '69d8dc000000', 'S12_cam_stride_0xdc')
expect_ins(c, 0x6f7850c9, 'add ebx, dword ptr [edx + 0x78]', 'S12_cam_base_78')
expect_ins(c, 0x6f7850cc, 'mov dword ptr [edx + 0x7c], eax', 'S12_cam_count_write')
expect_call(c, 0x6f785155, 0x6f7863a0, 'S12_cam_shell_call')

# --------------------------------------------- summary
SUM.append('probe_render_mtx9_ev.py — RENDER-MTX9-EV 零桥探针（w44 第 135 轮）')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 shell 6f7863a0 8insns ret0xc -> 6f780270(track,dst,type)')
SUM.append('S2 lookup 6f786580 3insns bare ret [[this+28]+id*4]')
SUM.append('S3 bindapply 6f7860d0 56insns ret4 root@this+a8 {cap,used,base,gran} | parent via lookup -> append &parent+b4')
SUM.append('S4 append 6f786890 32insns | S5 gran 6f7863c0 21insns pow2<=n min1 or 0x40 | S6 reserve 6f786aa0 52insns 405/401/403 tag PAUCAnimObj')
SUM.append('S7 float-family ctor x8 96insns 244B isomorphic mod 6 stride operands {idx 58,59,63,65,69,82} strides {8,10,14}; arg3 type switch; gate [dataseg+1c]')
SUM.append('S8 thunks 403/401/405 + tag .PAUCAnimObj@@')
SUM.append('S9 census 6 targets e8 {6,2,1,1,3,3} e9x0 imm32x0')
SUM.append('S10 pads x8 + neighbor wrap 6f7860b0 + ret forms')
SUM.append('S11 stride-vs-interp chain: trav ebx{4,1} -> bone arg5 -> attach arg5 -> wrap arg3 -> ctor arg3 type switch')
SUM.append('S12 camera-band container {base 78, count 7c, stride dc} at FUN_6f7850b0')
SUM.append('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))

text = '\n'.join(SUM) + '\n'
digest = hashlib.sha256(text.encode('utf-8')).hexdigest()

if '--write' in sys.argv:
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('summary written sha256 %s' % digest)
elif '--check' in sys.argv:
    d2 = hashlib.sha256(open(SUMMARY, 'rb').read()).hexdigest()
    check('summary_hash', d2 == digest, 'cur %s want %s' % (d2, digest))

print('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
for f_ in FAILS:
    print('FAIL: %s' % f_)

sys.exit(0 if not FAILS else 1)
