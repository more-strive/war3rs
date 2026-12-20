# -*- coding: utf-8 -*-
# R284 探针（RENDER-UNREG5-EV·probe_render_unreg5_ev.py）：R282 节沿留移交⑤兑现（＋余力⑥）
# ＝五件未登记靶 own-body 域窗＝三函数靶 {0x6f15ebc0/0x6f15ea90/0x6f167a20} own-body extent
#   新钉＋全 SEQ 116 条＋census E8 恰 3×3（各含 bae0 own call join 站＋2 新站）＋机械解
#   〔ebc0/ea90 域驱动排空＋Storm!#403 typed-free 循环（tag 0x6fb80b88/0x6fb80ac0＝R278
#   chunkB tag 既档 join）·67a20＝1678c0 同模板逐尾槽排空变体〕＋两垫带靶
#   {0x6f120634/0x6f12075a} 桩甄别＝ff25 6B 尾跳桩 Storm!#501/#569 非函数头（R277 band7b
#   勘正先例同谱·#569 e0172 既档 join 逐位合）＋census {#501 全域 872 站/#569 14 站}＋
#   0x6f160c66/0x6f160c84 ∈ 160bf0 extent＝R281 垫带两靶通道机读闭合＋余力⑥＝涉槽 IAT
#   域分区谱七槽机读（Storm 域 [0x6f94e590,0x6f94e754) R275 既档 join）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-unreg5-ev-r284/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_host15_ev.py/
#   probe_render_bandhost_ev.py ast 提取），零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-unreg5-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tname, tva, tvsz, troff, trsz = TEXT
TB = data[troff:troff + trsz]

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def off2va(off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def cc_run_fwd(va, cap=512):
    b = rb(va, cap)
    n = 0
    while n < len(b) and b[n] == 0xCC:
        n += 1
    return n


def cc_run_back(va, cap=512):
    o = va2off(secs, va)
    n = 0
    while n < cap and o - 1 - n >= 0 and data[o - 1 - n] == 0xCC:
        n += 1
    return n


def body_walk_canon(start, cap=8000):
    va = start
    insns = []
    subs = []
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, subs, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == bytes([0xCC]):
                return insns, subs, nxt, "ret%s_cc" % ins.op_str
            subs.append({"off": "0x%x" % (nxt - start), "va": "0x%08x" % nxt,
                         "form": "ret%s_nocc" % ins.op_str, "next_head8": rb(nxt, 8).hex()})
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, subs, va, "too_long"


def pin_canon(start):
    pre_cc = cc_run_back(start)
    insns, subs, end, form = body_walk_canon(start)
    post_cc = cc_run_fwd(end)
    size = end - start
    blob = rb(start, size)
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": rb(start - 3, 3).hex(),
        "post_cc": post_cc, "next_head8": rb(end + post_cc, 8).hex(),
        "head8": rb(start, 8).hex(), "head16": rb(start, 16).hex(),
    }, insns, subs


def census(target):
    e8, e9 = [], []
    for i in range(len(TB) - 4):
        if TB[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + rel == target:
                (e8 if TB[i] == 0xE8 else e9).append(tva + i)
    dw = []
    pat = struct.pack("<I", target)
    j = data.find(pat)
    while j >= 0:
        sec, va = off2va(j)
        dw.append({"sec": sec, "va": ("0x%08x" % va) if va else None, "file": j})
        j = data.find(pat, j + 1)
    return {"e8": e8, "e9": e9, "dw": dw}


def parse_imports():
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    opt = e_lfanew + 0x18
    magic = struct.unpack_from("<H", data, opt)[0]
    ddir = opt + (0x60 if magic == 0x10B else 0x70)
    imp_rva, _ = struct.unpack_from("<II", data, ddir + 8)
    image_base = struct.unpack_from("<I", data, opt + 28)[0]
    iat = {}
    fo = va2off(secs, image_base + imp_rva)
    idx = 0
    while True:
        oft, ts, fc, name_rva, fthunk = struct.unpack_from("<IIIII", data, fo + idx * 20)
        if oft == 0 and name_rva == 0 and fthunk == 0:
            break
        dll = data[va2off(secs, image_base + name_rva):].split(b"\x00")[0].decode("ascii", "replace")
        tva = fthunk if fthunk else oft
        j = 0
        while True:
            thunk = struct.unpack_from("<I", data, va2off(secs, image_base + tva) + j * 4)[0]
            if thunk == 0:
                break
            slot_va = image_base + tva + j * 4
            if thunk & 0x80000000:
                iat[slot_va] = (dll, "#" + str(thunk & 0x7FFFFFFF))
            else:
                no = va2off(secs, image_base + thunk)
                nm = data[no + 2:].split(b"\x00")[0].decode("ascii", "replace")
                iat[slot_va] = (dll, nm)
            j += 1
        idx += 1
    return iat, image_base


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'JOIN_R282': {'bae0': {'start': '0x6f15bae0', 'end': '0x6f15bb82', 'size': 162, 'insns_n': 53, 'form': 'cc_wall', 'sha256': '677b78cea5d9db79387e8f0ca6a2a5b258330add46f99f672809052afe57b7f9', 'pre_cc': 0, 'prev_tail3': 'e55dc3', 'post_cc': 14, 'next_head8': '8bd1568b3285f674', 'head8': '5356578bf98d4f38', 'head16': '5356578bf98d4f38c7071437966fe8cd'}, 'bae0_out': [{'off': '0xe', 'm': 'call', 'tgt': '0x6f15ebc0', 'internal': False}, {'off': '0x16', 'm': 'call', 'tgt': '0x6f15ea90', 'internal': False}, {'off': '0x25', 'm': 'call', 'tgt': '0x6f167a20', 'internal': False}], 'r282_iat5': {'0x6f94e280': ['KERNEL32.dll', 'EnterCriticalSection'], '0x6f94e284': ['KERNEL32.dll', 'LeaveCriticalSection'], '0x6f94e90c': ['WS2_32.dll', '#3'], '0x6f94e950': ['WS2_32.dll', '#23'], '0x6f94e968': ['WS2_32.dll', '#111']}}, 'JOIN_R281_BODY160': {'start': '0x6f160bf0', 'end': '0x6f160ebd', 'size': 717, 'insns_n': 188, 'form': 'ret4_cc', 'sha256': '1ee6b0efbf2fb2bdb211db34d2fdd8064df683e968ee159572471a680418a4ba'}, 'FUNCS': {'0x6f15ebc0': {'start': '0x6f15ebc0', 'end': '0x6f15ec1b', 'size': 91, 'insns_n': 36, 'form': 'ret_cc', 'sha256': 'f3e324baa20d3fdaff42c291efd732e535357687ed851b5961edc3055655a280', 'pre_cc': 10, 'prev_tail3': 'cccccc', 'post_cc': 5, 'next_head8': '558bec515356578b', 'head8': '5356578bd98b7308', 'head16': '5356578bd98b730885f67e4b8b7e1085'}, '0x6f15ea90': {'start': '0x6f15ea90', 'end': '0x6f15eb17', 'size': 135, 'insns_n': 51, 'form': 'ret_cc', 'sha256': 'd9a7e380f3002c1398d97b1912156e51f71d77cacc49313088ae9b86570bee66', 'pre_cc': 2, 'prev_tail3': 'c3cccc', 'post_cc': 9, 'next_head8': '56578bf98b770885', 'head8': '5356578bd98b4308', 'head16': '5356578bd98b430885c07e778b780c85'}, '0x6f167a20': {'start': '0x6f167a20', 'end': '0x6f167a63', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'prev_tail3': 'cccccc', 'post_cc': 13, 'next_head8': '56578bf98b570885', 'head8': '56578bf98b570885', 'head16': '56578bf98b570885d27e358b0703c28b'}}, 'SEQ': {'0x6f15ebc0': [{'off': '0x0', 'va': '0x6f15ebc0', 'bytes': '53', 'm': 'push', 'ops': 'ebx'}, {'off': '0x1', 'va': '0x6f15ebc1', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x2', 'va': '0x6f15ebc2', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x3', 'va': '0x6f15ebc3', 'bytes': '8bd9', 'm': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x5', 'va': '0x6f15ebc5', 'bytes': '8b7308', 'm': 'mov', 'ops': 'esi, dword ptr [ebx + 8]'}, {'off': '0x8', 'va': '0x6f15ebc8', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0xa', 'va': '0x6f15ebca', 'bytes': '7e4b', 'm': 'jle', 'ops': '0x6f15ec17'}, {'off': '0xc', 'va': '0x6f15ebcc', 'bytes': '8b7e10', 'm': 'mov', 'ops': 'edi, dword ptr [esi + 0x10]'}, {'off': '0xf', 'va': '0x6f15ebcf', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0x11', 'va': '0x6f15ebd1', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15ebff'}, {'off': '0x13', 'va': '0x6f15ebd3', 'bytes': '8b4e14', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x14]'}, {'off': '0x16', 'va': '0x6f15ebd6', 'bytes': '85c9', 'm': 'test', 'ops': 'ecx, ecx'}, {'off': '0x18', 'va': '0x6f15ebd8', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15ebde'}, {'off': '0x1a', 'va': '0x6f15ebda', 'bytes': 'f7d1', 'm': 'not', 'ops': 'ecx'}, {'off': '0x1c', 'va': '0x6f15ebdc', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15ebe6'}, {'off': '0x1e', 'va': '0x6f15ebde', 'bytes': '8d4610', 'm': 'lea', 'ops': 'eax, [esi + 0x10]'}, {'off': '0x21', 'va': '0x6f15ebe1', 'bytes': '2b4704', 'm': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x24', 'va': '0x6f15ebe4', 'bytes': '03c8', 'm': 'add', 'ops': 'ecx, eax'}, {'off': '0x26', 'va': '0x6f15ebe6', 'bytes': '8939', 'm': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0x28', 'va': '0x6f15ebe8', 'bytes': '8b4e10', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x10]'}, {'off': '0x2b', 'va': '0x6f15ebeb', 'bytes': '8b4614', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x14]'}, {'off': '0x2e', 'va': '0x6f15ebee', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x31', 'va': '0x6f15ebf1', 'bytes': 'c7461000000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x10], 0'}, {'off': '0x38', 'va': '0x6f15ebf8', 'bytes': 'c7461400000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x14], 0'}, {'off': '0x3f', 'va': '0x6f15ebff', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x41', 'va': '0x6f15ec01', 'bytes': 'e8facbffff', 'm': 'call', 'ops': '0x6f15b800'}, {'off': '0x46', 'va': '0x6f15ec06', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x48', 'va': '0x6f15ec08', 'bytes': '6afe', 'm': 'push', 'ops': '-2'}, {'off': '0x4a', 'va': '0x6f15ec0a', 'bytes': '68880bb86f', 'm': 'push', 'ops': '0x6fb80b88'}, {'off': '0x4f', 'va': '0x6f15ec0f', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x50', 'va': '0x6f15ec10', 'bytes': 'e8b919fcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x55', 'va': '0x6f15ec15', 'bytes': 'ebae', 'm': 'jmp', 'ops': '0x6f15ebc5'}, {'off': '0x57', 'va': '0x6f15ec17', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x58', 'va': '0x6f15ec18', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x59', 'va': '0x6f15ec19', 'bytes': '5b', 'm': 'pop', 'ops': 'ebx'}, {'off': '0x5a', 'va': '0x6f15ec1a', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f15ea90': [{'off': '0x0', 'va': '0x6f15ea90', 'bytes': '53', 'm': 'push', 'ops': 'ebx'}, {'off': '0x1', 'va': '0x6f15ea91', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x2', 'va': '0x6f15ea92', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x3', 'va': '0x6f15ea93', 'bytes': '8bd9', 'm': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x5', 'va': '0x6f15ea95', 'bytes': '8b4308', 'm': 'mov', 'ops': 'eax, dword ptr [ebx + 8]'}, {'off': '0x8', 'va': '0x6f15ea98', 'bytes': '85c0', 'm': 'test', 'ops': 'eax, eax'}, {'off': '0xa', 'va': '0x6f15ea9a', 'bytes': '7e77', 'm': 'jle', 'ops': '0x6f15eb13'}, {'off': '0xc', 'va': '0x6f15ea9c', 'bytes': '8b780c', 'm': 'mov', 'ops': 'edi, dword ptr [eax + 0xc]'}, {'off': '0xf', 'va': '0x6f15ea9f', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0x11', 'va': '0x6f15eaa1', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15eacf'}, {'off': '0x13', 'va': '0x6f15eaa3', 'bytes': '8b5010', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 0x10]'}, {'off': '0x16', 'va': '0x6f15eaa6', 'bytes': '85d2', 'm': 'test', 'ops': 'edx, edx'}, {'off': '0x18', 'va': '0x6f15eaa8', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15eaae'}, {'off': '0x1a', 'va': '0x6f15eaaa', 'bytes': 'f7d2', 'm': 'not', 'ops': 'edx'}, {'off': '0x1c', 'va': '0x6f15eaac', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15eab6'}, {'off': '0x1e', 'va': '0x6f15eaae', 'bytes': '8d480c', 'm': 'lea', 'ops': 'ecx, [eax + 0xc]'}, {'off': '0x21', 'va': '0x6f15eab1', 'bytes': '2b4f04', 'm': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x24', 'va': '0x6f15eab4', 'bytes': '03d1', 'm': 'add', 'ops': 'edx, ecx'}, {'off': '0x26', 'va': '0x6f15eab6', 'bytes': '893a', 'm': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x28', 'va': '0x6f15eab8', 'bytes': '8b500c', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 0xc]'}, {'off': '0x2b', 'va': '0x6f15eabb', 'bytes': '8b4810', 'm': 'mov', 'ops': 'ecx, dword ptr [eax + 0x10]'}, {'off': '0x2e', 'va': '0x6f15eabe', 'bytes': '894a04', 'm': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x31', 'va': '0x6f15eac1', 'bytes': 'c7400c00000000', 'm': 'mov', 'ops': 'dword ptr [eax + 0xc], 0'}, {'off': '0x38', 'va': '0x6f15eac8', 'bytes': 'c7401000000000', 'm': 'mov', 'ops': 'dword ptr [eax + 0x10], 0'}, {'off': '0x3f', 'va': '0x6f15eacf', 'bytes': '8b7804', 'm': 'mov', 'ops': 'edi, dword ptr [eax + 4]'}, {'off': '0x42', 'va': '0x6f15ead2', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0x44', 'va': '0x6f15ead4', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15eb02'}, {'off': '0x46', 'va': '0x6f15ead6', 'bytes': '8b5008', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 8]'}, {'off': '0x49', 'va': '0x6f15ead9', 'bytes': '85d2', 'm': 'test', 'ops': 'edx, edx'}, {'off': '0x4b', 'va': '0x6f15eadb', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15eae1'}, {'off': '0x4d', 'va': '0x6f15eadd', 'bytes': 'f7d2', 'm': 'not', 'ops': 'edx'}, {'off': '0x4f', 'va': '0x6f15eadf', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15eae9'}, {'off': '0x51', 'va': '0x6f15eae1', 'bytes': '8d4804', 'm': 'lea', 'ops': 'ecx, [eax + 4]'}, {'off': '0x54', 'va': '0x6f15eae4', 'bytes': '2b4f04', 'm': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x57', 'va': '0x6f15eae7', 'bytes': '03d1', 'm': 'add', 'ops': 'edx, ecx'}, {'off': '0x59', 'va': '0x6f15eae9', 'bytes': '893a', 'm': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x5b', 'va': '0x6f15eaeb', 'bytes': '8b5004', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x5e', 'va': '0x6f15eaee', 'bytes': '8b4808', 'm': 'mov', 'ops': 'ecx, dword ptr [eax + 8]'}, {'off': '0x61', 'va': '0x6f15eaf1', 'bytes': '894a04', 'm': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x64', 'va': '0x6f15eaf4', 'bytes': 'c7400400000000', 'm': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x6b', 'va': '0x6f15eafb', 'bytes': 'c7400800000000', 'm': 'mov', 'ops': 'dword ptr [eax + 8], 0'}, {'off': '0x72', 'va': '0x6f15eb02', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x74', 'va': '0x6f15eb04', 'bytes': '6afe', 'm': 'push', 'ops': '-2'}, {'off': '0x76', 'va': '0x6f15eb06', 'bytes': '68c00ab86f', 'm': 'push', 'ops': '0x6fb80ac0'}, {'off': '0x7b', 'va': '0x6f15eb0b', 'bytes': '50', 'm': 'push', 'ops': 'eax'}, {'off': '0x7c', 'va': '0x6f15eb0c', 'bytes': 'e8bd1afcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x81', 'va': '0x6f15eb11', 'bytes': 'eb82', 'm': 'jmp', 'ops': '0x6f15ea95'}, {'off': '0x83', 'va': '0x6f15eb13', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x84', 'va': '0x6f15eb14', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x85', 'va': '0x6f15eb15', 'bytes': '5b', 'm': 'pop', 'ops': 'ebx'}, {'off': '0x86', 'va': '0x6f15eb16', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f167a20': [{'off': '0x0', 'va': '0x6f167a20', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'va': '0x6f167a21', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x2', 'va': '0x6f167a22', 'bytes': '8bf9', 'm': 'mov', 'ops': 'edi, ecx'}, {'off': '0x4', 'va': '0x6f167a24', 'bytes': '8b5708', 'm': 'mov', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x7', 'va': '0x6f167a27', 'bytes': '85d2', 'm': 'test', 'ops': 'edx, edx'}, {'off': '0x9', 'va': '0x6f167a29', 'bytes': '7e35', 'm': 'jle', 'ops': '0x6f167a60'}, {'off': '0xb', 'va': '0x6f167a2b', 'bytes': '8b07', 'm': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0xd', 'va': '0x6f167a2d', 'bytes': '03c2', 'm': 'add', 'ops': 'eax, edx'}, {'off': '0xf', 'va': '0x6f167a2f', 'bytes': '8b30', 'm': 'mov', 'ops': 'esi, dword ptr [eax]'}, {'off': '0x11', 'va': '0x6f167a31', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x13', 'va': '0x6f167a33', 'bytes': '74ef', 'm': 'je', 'ops': '0x6f167a24'}, {'off': '0x15', 'va': '0x6f167a35', 'bytes': '8b5004', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x18', 'va': '0x6f167a38', 'bytes': '85d2', 'm': 'test', 'ops': 'edx, edx'}, {'off': '0x1a', 'va': '0x6f167a3a', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f167a40'}, {'off': '0x1c', 'va': '0x6f167a3c', 'bytes': 'f7d2', 'm': 'not', 'ops': 'edx'}, {'off': '0x1e', 'va': '0x6f167a3e', 'bytes': 'eb07', 'm': 'jmp', 'ops': '0x6f167a47'}, {'off': '0x20', 'va': '0x6f167a40', 'bytes': '8bc8', 'm': 'mov', 'ops': 'ecx, eax'}, {'off': '0x22', 'va': '0x6f167a42', 'bytes': '2b4e04', 'm': 'sub', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0x25', 'va': '0x6f167a45', 'bytes': '03d1', 'm': 'add', 'ops': 'edx, ecx'}, {'off': '0x27', 'va': '0x6f167a47', 'bytes': '8932', 'm': 'mov', 'ops': 'dword ptr [edx], esi'}, {'off': '0x29', 'va': '0x6f167a49', 'bytes': '8b10', 'm': 'mov', 'ops': 'edx, dword ptr [eax]'}, {'off': '0x2b', 'va': '0x6f167a4b', 'bytes': '8b4804', 'm': 'mov', 'ops': 'ecx, dword ptr [eax + 4]'}, {'off': '0x2e', 'va': '0x6f167a4e', 'bytes': '894a04', 'm': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x31', 'va': '0x6f167a51', 'bytes': 'c70000000000', 'm': 'mov', 'ops': 'dword ptr [eax], 0'}, {'off': '0x37', 'va': '0x6f167a57', 'bytes': 'c7400400000000', 'm': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x3e', 'va': '0x6f167a5e', 'bytes': 'ebc4', 'm': 'jmp', 'ops': '0x6f167a24'}, {'off': '0x40', 'va': '0x6f167a60', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x41', 'va': '0x6f167a61', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x42', 'va': '0x6f167a62', 'bytes': 'c3', 'm': 'ret', 'ops': ''}]}, 'CEN': {'0x6f15ebc0': {'e8': ['0x6f15baee', '0x6f16036d', '0x6f160486'], 'e9': [], 'dw': []}, '0x6f15ea90': {'e8': ['0x6f15baf6', '0x6f160375', '0x6f16048e'], 'e9': [], 'dw': []}, '0x6f167a20': {'e8': ['0x6f15b723', '0x6f15bb05', '0x6f15c153'], 'e9': [], 'dw': []}}, 'CEN_CTX': {'0x6f15ebc0': {'0x6f15baee': {'chan': 'e8', 'in_bae0': True, 'before12': '578bf98d4f38c7071437966f', 'after6': '8d4f28e8952f', 'prev': {'va': '0x6f15bae8', 'm': 'mov', 'ops': 'dword ptr [edi], 0x6f963714', 'bytes': 'c7071437966f'}}, '0x6f16036d': {'chan': 'e8', 'in_bae0': False, 'before12': '6a008bf1e8f61200008d4e38', 'after6': '8d4e28e816e7', 'prev': None}, '0x6f160486': {'chan': 'e8', 'in_bae0': False, 'before12': '946f8be55dc3568bf18d4e38', 'after6': '8d4e28e8fde5', 'prev': None}}, '0x6f15ea90': {'0x6f15baf6': {'chan': 'e8', 'in_bae0': True, 'before12': '1437966fe8cd3000008d4f28', 'after6': '8d4f38c74734', 'prev': {'va': '0x6f15baf3', 'm': 'lea', 'ops': 'ecx, [edi + 0x28]', 'bytes': '8d4f28'}}, '0x6f160375': {'chan': 'e8', 'in_bae0': False, 'before12': '008d4e38e84ee8ffff8d4e28', 'after6': 'c74634100000', 'prev': None}, '0x6f16048e': {'chan': 'e8', 'in_bae0': False, 'before12': 'f18d4e38e835e7ffff8d4e28', 'after6': 'c74634100000', 'prev': None}}, '0x6f167a20': {'0x6f15b723': {'chan': 'e8', 'in_bae0': False, 'before12': '000000005ec3cccccc568bf1', 'after6': '8b560485d274', 'prev': None}, '0x6f15bb05': {'chan': 'e8', 'in_bae0': True, 'before12': '00008d4f38c7473410000000', 'after6': '8b573c85d274', 'prev': {'va': '0x6f15bafe', 'm': 'mov', 'ops': 'dword ptr [edi + 0x34], 0x10', 'bytes': 'c7473410000000'}}, '0x6f15c153': {'chan': 'e8', 'in_bae0': False, 'before12': '000000005ec3cccccc568bf1', 'after6': '8b560485d274', 'prev': None}}}, 'OUT': {'0x6f15ebc0': {'flows': [{'off': '0xa', 'm': 'jle', 'tgt': '0x6f15ec17', 'internal': True}, {'off': '0x11', 'm': 'je', 'tgt': '0x6f15ebff', 'internal': True}, {'off': '0x18', 'm': 'jg', 'tgt': '0x6f15ebde', 'internal': True}, {'off': '0x1c', 'm': 'jmp', 'tgt': '0x6f15ebe6', 'internal': True}, {'off': '0x41', 'm': 'call', 'tgt': '0x6f15b800', 'internal': False}, {'off': '0x50', 'm': 'call', 'tgt': '0x6f1205ce', 'internal': False}, {'off': '0x55', 'm': 'jmp', 'tgt': '0x6f15ebc5', 'internal': True}], 'indirect': []}, '0x6f15ea90': {'flows': [{'off': '0xa', 'm': 'jle', 'tgt': '0x6f15eb13', 'internal': True}, {'off': '0x11', 'm': 'je', 'tgt': '0x6f15eacf', 'internal': True}, {'off': '0x18', 'm': 'jg', 'tgt': '0x6f15eaae', 'internal': True}, {'off': '0x1c', 'm': 'jmp', 'tgt': '0x6f15eab6', 'internal': True}, {'off': '0x44', 'm': 'je', 'tgt': '0x6f15eb02', 'internal': True}, {'off': '0x4b', 'm': 'jg', 'tgt': '0x6f15eae1', 'internal': True}, {'off': '0x4f', 'm': 'jmp', 'tgt': '0x6f15eae9', 'internal': True}, {'off': '0x7c', 'm': 'call', 'tgt': '0x6f1205ce', 'internal': False}, {'off': '0x81', 'm': 'jmp', 'tgt': '0x6f15ea95', 'internal': True}], 'indirect': []}, '0x6f167a20': {'flows': [{'off': '0x9', 'm': 'jle', 'tgt': '0x6f167a60', 'internal': True}, {'off': '0x13', 'm': 'je', 'tgt': '0x6f167a24', 'internal': True}, {'off': '0x1a', 'm': 'jg', 'tgt': '0x6f167a40', 'internal': True}, {'off': '0x1e', 'm': 'jmp', 'tgt': '0x6f167a47', 'internal': True}, {'off': '0x3e', 'm': 'jmp', 'tgt': '0x6f167a24', 'internal': True}], 'indirect': []}}, 'STUBS': {'0x6f120634': {'va': '0x6f120634', 'head8': 'ff2580e6946fff25', 'bytes16': 'ff2580e6946fff2584e6946fff2588e6', 'is_ff25': True, 'slot': '0x6f94e680', 'slot_res': ['Storm.dll', '#501'], 'neigh6': {'-6': 'ff257ce6946f', '+6': 'ff2584e6946f', '-12': 'ff2578e6946f', '+12': 'ff2588e6946f'}, 'pre2': '946f', 'post2': 'ff25', 'section': '.text'}, '0x6f12075a': {'va': '0x6f12075a', 'head8': 'ff254ce7946fc601', 'bytes16': 'ff254ce7946fc601008bc1c3cccccccc', 'is_ff25': True, 'slot': '0x6f94e74c', 'slot_res': ['Storm.dll', '#569'], 'neigh6': {'-6': 'ff2548e7946f', '+6': 'c601008bc1c3', '-12': 'ff2544e7946f', '+12': 'cccccccccccc'}, 'pre2': '946f', 'post2': 'c601', 'section': '.text'}}, 'STUB_CEN': {'0x6f120634': {'e8': ['0x6f023cec', '0x6f023eb9', '0x6f024c67', '0x6f0255c7', '0x6f02598a', '0x6f03a90c', '0x6f049146', '0x6f0491f5', '0x6f0493a6', '0x6f049401', '0x6f049618', '0x6f04a9b3', '0x6f04f77a', '0x6f051187', '0x6f051690', '0x6f0558da', '0x6f060c66', '0x6f060f14', '0x6f06b3ee', '0x6f0742f8', '0x6f0745e9', '0x6f074b6a', '0x6f074eca', '0x6f079fd3', '0x6f07c042', '0x6f07c30d', '0x6f07cfe5', '0x6f07eedf', '0x6f07f05f', '0x6f07fcdb', '0x6f080be3', '0x6f085a86', '0x6f089907', '0x6f08a74e', '0x6f08a78e', '0x6f08aa88', '0x6f08b111', '0x6f08bdeb', '0x6f090b4f', '0x6f0a4b8f', '0x6f0a4bec', '0x6f0a4c29', '0x6f0a6b27', '0x6f0a6b76', '0x6f0a6bad', '0x6f0a6e0c', '0x6f0a9a06', '0x6f0aa170', '0x6f0aee7f', '0x6f0b0486', '0x6f0b062f', '0x6f0b66ad', '0x6f0b6726', '0x6f0c0e2b', '0x6f0c1066', '0x6f0c10c3', '0x6f0c126b', '0x6f0c1322', '0x6f0c135b', '0x6f0da681', '0x6f0e950b', '0x6f0e9538', '0x6f12078c', '0x6f129761', '0x6f12bef0', '0x6f13f217', '0x6f146d33', '0x6f148385', '0x6f14d4c5', '0x6f14d9de', '0x6f14dc92', '0x6f1500a1', '0x6f151da0', '0x6f153eeb', '0x6f153fe6', '0x6f153ff8', '0x6f15407e', '0x6f15408c', '0x6f1540c4', '0x6f154149', '0x6f1544c2', '0x6f154576', '0x6f154596', '0x6f154f19', '0x6f1559c1', '0x6f155dde', '0x6f15647b', '0x6f15664a', '0x6f1567bc', '0x6f1568c4', '0x6f1569c5', '0x6f156a23', '0x6f156b9b', '0x6f159cf5', '0x6f15daaa', '0x6f15dad5', '0x6f160a62', '0x6f160c84', '0x6f1644ed', '0x6f168233', '0x6f1682b1', '0x6f16831a', '0x6f16f0f5', '0x6f17518e', '0x6f175b02', '0x6f179393', '0x6f17bdd5', '0x6f17bec5', '0x6f17c05b', '0x6f17c081', '0x6f189a15', '0x6f18afd3', '0x6f193c81', '0x6f193e37', '0x6f19418a', '0x6f1976ff', '0x6f197955', '0x6f1b8f9c', '0x6f1b978c', '0x6f1b97bf', '0x6f1b97ec', '0x6f1c10e9', '0x6f1c110c', '0x6f1c1129', '0x6f1c29b8', '0x6f1c29f8', '0x6f1c2c58', '0x6f1c72db', '0x6f1c73e9', '0x6f1c7436', '0x6f1c748c', '0x6f1cb4f6', '0x6f1dbac4', '0x6f1e0360', '0x6f1e25dd', '0x6f1e261a', '0x6f1e26fc', '0x6f1f096c', '0x6f1f8411', '0x6f1fd09c', '0x6f1fd16c', '0x6f1fd22c', '0x6f1fd2ec', '0x6f1fd3ac', '0x6f1fd47c', '0x6f1fd59c', '0x6f20017c', '0x6f20018a', '0x6f20dc18', '0x6f20e290', '0x6f20e2a2', '0x6f20e35b', '0x6f20f082', '0x6f2149df', '0x6f214b4e', '0x6f21549e', '0x6f2154f8', '0x6f21f162', '0x6f21f174', '0x6f22944c', '0x6f22f745', '0x6f2507ef', '0x6f25080f', '0x6f250f7c', '0x6f25275f', '0x6f252971', '0x6f252b16', '0x6f252b28', '0x6f252b3a', '0x6f252c06', '0x6f252c18', '0x6f252c2a', '0x6f252cf6', '0x6f252d08', '0x6f252d1a', '0x6f252de6', '0x6f252df8', '0x6f252e0a', '0x6f252ed6', '0x6f252ee8', '0x6f252efa', '0x6f252f84', '0x6f252f96', '0x6f252fa8', '0x6f253044', '0x6f253056', '0x6f253068', '0x6f253104', '0x6f253116', '0x6f253128', '0x6f2531cd', '0x6f2531df', '0x6f2531f1', '0x6f2532bd', '0x6f2532cf', '0x6f2532e1', '0x6f25c852', '0x6f25ee31', '0x6f25eec3', '0x6f27f5ec', '0x6f27f60c', '0x6f27f62c', '0x6f2800d9', '0x6f2812c9', '0x6f2830fb', '0x6f283486', '0x6f283697', '0x6f2836ab', '0x6f2836fc', '0x6f28370e', '0x6f283787', '0x6f2838b4', '0x6f2839fc', '0x6f283ac8', '0x6f283b48', '0x6f283f90', '0x6f283fd9', '0x6f284035', '0x6f285107', '0x6f285149', '0x6f2870fa', '0x6f287212', '0x6f2875ca', '0x6f2875dc', '0x6f2876f8', '0x6f287753', '0x6f289fbc', '0x6f28b1a8', '0x6f28b1bd', '0x6f28b1d5', '0x6f28b23d', '0x6f28b2d7', '0x6f28b2e9', '0x6f28b607', '0x6f28b754', '0x6f28b7eb', '0x6f28b928', '0x6f28bbcf', '0x6f28bc0e', '0x6f28bc26', '0x6f28bc61', '0x6f28bc79', '0x6f28bca6', '0x6f28bcbe', '0x6f28bd82', '0x6f28bd9a', '0x6f28c0fa', '0x6f28c28c', '0x6f28c2aa', '0x6f28c55a', '0x6f28c638', '0x6f28d449', '0x6f28da7b', '0x6f2910e8', '0x6f291105', '0x6f291117', '0x6f29138b', '0x6f291b75', '0x6f291bb5', '0x6f291e45', '0x6f2921b5', '0x6f2992b6', '0x6f299cb4', '0x6f29ad48', '0x6f29c87e', '0x6f29d089', '0x6f29d721', '0x6f29d890', '0x6f29e60e', '0x6f29ec27', '0x6f29ecc6', '0x6f29edc2', '0x6f29f0d2', '0x6f29fbdb', '0x6f29fc4e', '0x6f2a1004', '0x6f2a1541', '0x6f2a1b1f', '0x6f2a1c55', '0x6f2a1cd8', '0x6f2a1f7a', '0x6f2a237d', '0x6f2a247e', '0x6f2a24a5', '0x6f2a2502', '0x6f2a2676', '0x6f2aeb39', '0x6f2afa96', '0x6f2afbb3', '0x6f2b03d8', '0x6f2b0538', '0x6f2b092a', '0x6f2b0b57', '0x6f2b0d7a', '0x6f2b0f7d', '0x6f2b1ee2', '0x6f2b34cd', '0x6f2b3645', '0x6f2b366e', '0x6f2b3c1b', '0x6f2b50b7', '0x6f2b517b', '0x6f2b518e', '0x6f2b51e1', '0x6f2b51f4', '0x6f2b706b', '0x6f2bd7c5', '0x6f2c037c', '0x6f2c045f', '0x6f2c052a', '0x6f2c05b9', '0x6f2c063c', '0x6f2c1191', '0x6f2c11a4', '0x6f2c1486', '0x6f2c14c4', '0x6f2c1837', '0x6f2c1869', '0x6f2c2174', '0x6f2c31c8', '0x6f2c4cff', '0x6f2c5c38', '0x6f2c5d86', '0x6f2c94a8', '0x6f2c96dd', '0x6f2c9813', '0x6f2c9f9b', '0x6f2ca700', '0x6f2caadb', '0x6f2cb370', '0x6f2cb3bf', '0x6f2cb41b', '0x6f2cb690', '0x6f2cb6df', '0x6f2cb73b', '0x6f2cb9b0', '0x6f2cb9ff', '0x6f2cba5b', '0x6f2cbcd0', '0x6f2cbd1f', '0x6f2cbd7b', '0x6f2cbff0', '0x6f2cc03f', '0x6f2cc09b', '0x6f2cc310', '0x6f2cc35f', '0x6f2cc3bb', '0x6f2cc585', '0x6f2cc5b4', '0x6f2cc5c3', '0x6f2cf588', '0x6f2cf59d', '0x6f2cf5b2', '0x6f2cf5c1', '0x6f2d3579', '0x6f2d3765', '0x6f2d616d', '0x6f2d6770', '0x6f2d677f', '0x6f2d86e7', '0x6f2d8729', '0x6f2d87d7', '0x6f2d8819', '0x6f2d88c7', '0x6f2d8909', '0x6f2d89b7', '0x6f2d89f9', '0x6f2d8aa7', '0x6f2d8ae9', '0x6f2d8d7f', '0x6f2d905f', '0x6f2d91db', '0x6f2d92f1', '0x6f2d99b7', '0x6f2da1a1', '0x6f2da30d', '0x6f2da5eb', '0x6f2da929', '0x6f2db984', '0x6f2dc325', '0x6f2dc4a8', '0x6f2ddab9', '0x6f2deb05', '0x6f2df0d1', '0x6f2e0a45', '0x6f2e500c', '0x6f2e5d54', '0x6f2e74df', '0x6f2e8121', '0x6f2ea3e4', '0x6f2ea527', '0x6f2eadc0', '0x6f2eadd9', '0x6f2eadf0', '0x6f2eafb3', '0x6f2eafcd', '0x6f2eafec', '0x6f2eb674', '0x6f2eb690', '0x6f2eb6a7', '0x6f2eb77d', '0x6f2eb799', '0x6f2eb7b0', '0x6f2eb9a4', '0x6f2eb9c3', '0x6f2eb9e5', '0x6f2ebaf1', '0x6f2ebb0b', '0x6f2ebb1d', '0x6f2edcd7', '0x6f2ee133', '0x6f2f113a', '0x6f2f11d6', '0x6f2f1863', '0x6f2f2140', '0x6f2f25bb', '0x6f2f2ce3', '0x6f2f30c6', '0x6f2f311d', '0x6f30e68a', '0x6f30e777', '0x6f30e78e', '0x6f311b41', '0x6f312358', '0x6f31239f', '0x6f31326c', '0x6f3132f9', '0x6f3134a7', '0x6f313514', '0x6f31ef0a', '0x6f31f2d6', '0x6f324484', '0x6f329bc3', '0x6f32a651', '0x6f332334', '0x6f332823', '0x6f332852', '0x6f33afb8', '0x6f33affe', '0x6f33b3a7', '0x6f33b6ba', '0x6f33b73e', '0x6f33b843', '0x6f33ce76', '0x6f33dca2', '0x6f34c35f', '0x6f34dfd9', '0x6f34e39c', '0x6f35177c', '0x6f38cac9', '0x6f38d0fd', '0x6f390628', '0x6f392ce7', '0x6f3977c2', '0x6f397886', '0x6f39794a', '0x6f397a11', '0x6f39855b', '0x6f3985f8', '0x6f39965e', '0x6f39f6a0', '0x6f39f6ef', '0x6f39f74b', '0x6f3a5b6a', '0x6f3a9af4', '0x6f3ab747', '0x6f3aca4f', '0x6f3aca65', '0x6f3aca7e', '0x6f3aed1e', '0x6f3aed4b', '0x6f3af261', '0x6f3af29e', '0x6f3af2d1', '0x6f3afe2c', '0x6f3b10d6', '0x6f3b10f7', '0x6f3b1111', '0x6f3b11df', '0x6f3b11fe', '0x6f3b466e', '0x6f3b469b', '0x6f3b46bc', '0x6f3b4717', '0x6f3b47b1', '0x6f3b66a2', '0x6f3b673b', '0x6f3b681d', '0x6f3b6955', '0x6f3b789c', '0x6f3b78df', '0x6f3b79bc', '0x6f3b79ff', '0x6f3b7bca', '0x6f3b7ce6', '0x6f3b7e03', '0x6f3b8509', '0x6f3baefa', '0x6f3bd6f5', '0x6f50a80a', '0x6f50b596', '0x6f62d072', '0x6f66bd1d', '0x6f66bd2f', '0x6f6998e4', '0x6f6a2681', '0x6f6a275a', '0x6f6a33e2', '0x6f6c0731', '0x6f6c0752', '0x6f6c5491', '0x6f6c58ed', '0x6f6c5961', '0x6f6c5a43', '0x6f6c5a57', '0x6f6c5b4e', '0x6f6c5c21', '0x6f6c5c35', '0x6f6c5c7b', '0x6f6c5d17', '0x6f6c5e11', '0x6f6c5fd4', '0x6f6c6010', '0x6f6c83f3', '0x6f6c8d51', '0x6f6c92a6', '0x6f6c9c4d', '0x6f6c9fc6', '0x6f6c9fea', '0x6f6ca8a6', '0x6f6ca8c1', '0x6f6cad56', '0x6f6cadc6', '0x6f6cade1', '0x6f6caefe', '0x6f6caffc', '0x6f6ccede', '0x6f6cd6b1', '0x6f6cd6fc', '0x6f6cd72c', '0x6f6cd79a', '0x6f6cd7ca', '0x6f6cf82a', '0x6f6d0378', '0x6f6d0949', '0x6f6d0d04', '0x6f6d128c', '0x6f6d1612', '0x6f6d18bc', '0x6f6d5c59', '0x6f6d7a8a', '0x6f6d7a9b', '0x6f6d7bca', '0x6f6d7bdb', '0x6f6d7d87', '0x6f6d7ddd', '0x6f6d7e99', '0x6f6d7eec', '0x6f6d8151', '0x6f6d8601', '0x6f6d87a1', '0x6f6d88ba', '0x6f6d8baf', '0x6f6d8fe6', '0x6f6d9004', '0x6f6d913b', '0x6f6da5e1', '0x6f6da5f9', '0x6f6daa38', '0x6f6dde9d', '0x6f6de1d9', '0x6f6de1ec', '0x6f6de1ff', '0x6f6de212', '0x6f6de225', '0x6f6de238', '0x6f6e2dd7', '0x6f6e2e2d', '0x6f6e2efb', '0x6f6e2f4e', '0x6f6e47f1', '0x6f6e4b0e', '0x6f6e4b5d', '0x6f6e541e', '0x6f6e6294', '0x6f6e62f1', '0x6f6e63a3', '0x6f6e7bc1', '0x6f6e80e4', '0x6f6e80f0', '0x6f6e8404', '0x6f6e8496', '0x6f6e860b', '0x6f6e8648', '0x6f6e9156', '0x6f6e91ac', '0x6f6e91dc', '0x6f6e922c', '0x6f6e93f5', '0x6f6eb986', '0x6f6ebc05', '0x6f6ec5e0', '0x6f6ef550', '0x6f6ef5a7', '0x6f6f0677', '0x6f6f06ce', '0x6f6f0d07', '0x6f6f0d40', '0x6f6f2039', '0x6f6f21c2', '0x6f6f253a', '0x6f6f25dc', '0x6f6f2663', '0x6f6f5b66', '0x6f6f5c98', '0x6f6fc311', '0x6f6fc39f', '0x6f6fd8df', '0x6f6fe75d', '0x6f6fe7c7', '0x6f6fea2e', '0x6f6fea87', '0x6f6fff28', '0x6f7002f7', '0x6f700380', '0x6f7003d4', '0x6f70042f', '0x6f7008c7', '0x6f700917', '0x6f70163b', '0x6f70164d', '0x6f701704', '0x6f701716', '0x6f701853', '0x6f70191d', '0x6f7019ae', '0x6f701a23', '0x6f701ef4', '0x6f702213', '0x6f702907', '0x6f70294e', '0x6f702a13', '0x6f702d8b', '0x6f702ddb', '0x6f70313a', '0x6f7031d5', '0x6f703358', '0x6f70386e', '0x6f703970', '0x6f703e02', '0x6f703fb6', '0x6f704043', '0x6f704065', '0x6f704793', '0x6f7058b9', '0x6f70593e', '0x6f705a04', '0x6f705b9d', '0x6f705baf', '0x6f706866', '0x6f708296', '0x6f709c45', '0x6f709c82', '0x6f709ceb', '0x6f70a00e', '0x6f70a097', '0x6f70a0ab', '0x6f713b55', '0x6f72666c', '0x6f726a20', '0x6f72f373', '0x6f72f3cc', '0x6f73ca4f', '0x6f73ca7d', '0x6f743450', '0x6f753370', '0x6f758dc9', '0x6f758e11', '0x6f75c805', '0x6f75f74b', '0x6f75f87f', '0x6f75f88d', '0x6f761547', '0x6f761592', '0x6f7615a1', '0x6f762920', '0x6f762db7', '0x6f762e3c', '0x6f762ea2', '0x6f7632a9', '0x6f7632b8', '0x6f76333d', '0x6f76334d', '0x6f7633d9', '0x6f7633e8', '0x6f7647d9', '0x6f76c4ff', '0x6f76e0d2', '0x6f76e2fe', '0x6f76e34e', '0x6f76e370', '0x6f76e39b', '0x6f76e9d5', '0x6f76eb77', '0x6f76ebaf', '0x6f76ec3a', '0x6f785c9a', '0x6f785cda', '0x6f785d1a', '0x6f785d5a', '0x6f785da3', '0x6f785e0a', '0x6f785e4a', '0x6f785e8a', '0x6f7a861c', '0x6f7a863f', '0x6f7a865f', '0x6f7a867f', '0x6f7a9c53', '0x6f7ab9d7', '0x6f7abb84', '0x6f7abc5f', '0x6f7abfce', '0x6f7ac0fe', '0x6f7ac12b', '0x6f7ac225', '0x6f7ac37f', '0x6f7ac588', '0x6f7ac665', '0x6f7ac72f', '0x6f7ac815', '0x6f7ac8f5', '0x6f7ac9c8', '0x6f7ad899', '0x6f7ad8bc', '0x6f7ad8dc', '0x6f7ad8fc', '0x6f7adaca', '0x6f7ae1a7', '0x6f7ae1bd', '0x6f7ae2d5', '0x6f7ae423', '0x6f7ae91e', '0x6f7ae935', '0x6f7afa87', '0x6f7afa9b', '0x6f7afaab', '0x6f7aff02', '0x6f7affeb', '0x6f7b065b', '0x6f7b132f', '0x6f7b27fa', '0x6f7b2808', '0x6f7b6b79', '0x6f7b6b8b', '0x6f7b728d', '0x6f7b7358', '0x6f7b736e', '0x6f7b737e', '0x6f7b7646', '0x6f7b7658', '0x6f7b7664', '0x6f7b76cf', '0x6f7b7928', '0x6f7b79ea', '0x6f7b79fc', '0x6f7b7a7b', '0x6f7b7b63', '0x6f7b7b75', '0x6f7b8b79', '0x6f7b8cf7', '0x6f7b8dd5', '0x6f7b8f13', '0x6f7b8f4e', '0x6f7b9a5f', '0x6f7b9a76', '0x6f7b9a8d', '0x6f7b9b67', '0x6f7b9b7e', '0x6f7b9cb6', '0x6f7b9ccd', '0x6f7b9e3d', '0x6f7ba31d', '0x6f7bac08', '0x6f7bb422', '0x6f7bb436', '0x6f7bb44d', '0x6f7bb96c', '0x6f7bbc6c', '0x6f7bc878', '0x6f7bcc9e', '0x6f7bccd0', '0x6f7bcd11', '0x6f7bcf8a', '0x6f7bcfa5', '0x6f7bd084', '0x6f7bd09f', '0x6f7be408', '0x6f7be699', '0x6f7bfa76', '0x6f7bff89', '0x6f81a454', '0x6f81aa71', '0x6f81aba4', '0x6f81dd50', '0x6f82041f', '0x6f820cbe', '0x6f820e7f', '0x6f821352', '0x6f82249d', '0x6f822899', '0x6f82507b', '0x6f825c81', '0x6f825ec6', '0x6f82640b', '0x6f8266c3', '0x6f826a62', '0x6f832890', '0x6f8340fc', '0x6f83729f', '0x6f83902c', '0x6f8392df', '0x6f83c121', '0x6f83c29a', '0x6f83c632', '0x6f83fda4', '0x6f83fdb7', '0x6f83fe23', '0x6f83fe36', '0x6f83fea2', '0x6f83feb5', '0x6f842311', '0x6f842324', '0x6f84233f', '0x6f8424cf', '0x6f84729e', '0x6f8472ae', '0x6f8475c3', '0x6f8475d2', '0x6f8477c9', '0x6f847e67', '0x6f848f24', '0x6f849481', '0x6f84f18b', '0x6f84f27b', '0x6f84f39a', '0x6f84f40f', '0x6f84f6b8', '0x6f84f81c', '0x6f84f91b', '0x6f84fd0b', '0x6f8502ce', '0x6f8502e0', '0x6f8503ff', '0x6f850b6d', '0x6f851a6b', '0x6f851ae3', '0x6f851f51', '0x6f851f65', '0x6f851f79', '0x6f85ba60', '0x6f85ba77', '0x6f85cf57', '0x6f85fa2d', '0x6f85fa7c', '0x6f8760cb', '0x6f87616e', '0x6f87e734', '0x6f87e745', '0x6f87eb24', '0x6f89acb9', '0x6f89d749'], 'e9': [], 'dw': []}, '0x6f12075a': {'e8': ['0x6f0e92f6', '0x6f0e9309', '0x6f1559ca', '0x6f155c63', '0x6f1564a0', '0x6f1564c6', '0x6f160c66', '0x6f18c2a5', '0x6f2ca6e1', '0x6f2cc5cc', '0x6f2d3557', '0x6f2dda97', '0x6f7aff0c', '0x6f7aff1d'], 'e9': [], 'dw': []}}, 'IAT_DOMAIN': {'0x6f94e74c': {'res': ['Storm.dll', '#569'], 'in_storm_band': True, 'prev_slot': '0x6f94e748', 'prev_res': ['Storm.dll', '#461']}, '0x6f94e680': {'res': ['Storm.dll', '#501'], 'in_storm_band': True, 'prev_slot': '0x6f94e67c', 'prev_res': ['Storm.dll', '#405']}, '0x6f94e280': {'res': ['KERNEL32.dll', 'EnterCriticalSection'], 'in_storm_band': False, 'prev_slot': '0x6f94e27c', 'prev_res': ['KERNEL32.dll', 'LocalFree']}, '0x6f94e284': {'res': ['KERNEL32.dll', 'LeaveCriticalSection'], 'in_storm_band': False, 'prev_slot': '0x6f94e280', 'prev_res': ['KERNEL32.dll', 'EnterCriticalSection']}, '0x6f94e90c': {'res': ['WS2_32.dll', '#3'], 'in_storm_band': False, 'prev_slot': '0x6f94e908', 'prev_res': None}, '0x6f94e950': {'res': ['WS2_32.dll', '#23'], 'in_storm_band': False, 'prev_slot': '0x6f94e94c', 'prev_res': ['WS2_32.dll', '#21']}, '0x6f94e968': {'res': ['WS2_32.dll', '#111'], 'in_storm_band': False, 'prev_slot': '0x6f94e964', 'prev_res': ['WS2_32.dll', '#112']}}, 'JOIN_R280_1678C0': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'post_cc': 13}}

ORDER = ['0x6f15ebc0', '0x6f15ea90', '0x6f167a20']
STUBS = ['0x6f120634', '0x6f12075a']

live_pin = {}
live_seq = {}
live_cen = {}
for key in ORDER:
    start = int(key, 16)
    live_pin[key], insns, subs = pin_canon(start)
    live_seq[key] = [{"off": "0x%x" % o, "va": "0x%08x" % (start + o), "bytes": b,
                      "m": m, "ops": ops} for (o, b, m, ops) in insns]
    c = census(start)
    live_cen[key] = {"e8": ["0x%08x" % s for s in c["e8"]],
                     "e9": ["0x%08x" % s for s in c["e9"]],
                     "dw": [{"sec": d["sec"], "va": d["va"], "file": d["file"]} for d in c["dw"]]}

IAT, _IB = parse_imports()

live_stub_cen = {}
for key in STUBS:
    c = census(int(key, 16))
    live_stub_cen[key] = {"e8": ["0x%08x" % s for s in c["e8"]],
                          "e9": ["0x%08x" % s for s in c["e9"]],
                          "dw": [{"sec": d["sec"], "va": d["va"], "file": d["file"]} for d in c["dw"]]}


FIELDS = ("end", "size", "insns_n", "form", "sha256", "pre_cc", "prev_tail3",
          "post_cc", "next_head8", "head8", "head16")

# ================= S0 基线＋join 基 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])
A("[S0b] join 基 live（R282 PIN·bae0 extent＋三出站 call＋IAT 五槽）")
bj = PIN["JOIN_R282"]["bae0"]
bs = int(bj["start"], 16)
lb, _, _ = pin_canon(bs)
okb = all(lb[f] == bj[f] for f in FIELDS)
check(okb, "S0b bae0 extent join")
A("  bae0 [%s,%s) %dB/%d %s live %s" % (bj["start"], bj["end"], bj["size"], bj["insns_n"],
                                        bj["form"], "JOIN282" if okb else "DRIFT"))
for f in PIN["JOIN_R282"]["bae0_out"]:
    row = None
    for s in live_seq["0x6f15ebc0"][:0] or []:
        pass
    # 在 bae0 SEQ 里核 off==f.off 且 ops==f.ops
    bseq = []
    va = bs
    while va < int(bj["end"], 16):
        ins = next(md.disasm(rb(va, 16), va))
        bseq.append({"off": "0x%x" % (va - bs), "m": ins.mnemonic,
                     "ops": ins.op_str, "bytes": ins.bytes.hex()})
        va += ins.size
    hit = [r for r in bseq if r["off"] == f["off"] and r["m"] == f["m"] and r["ops"] == f["tgt"]]
    check(bool(hit), "S0b bae0_out %s" % f)
    A("  bae0 out call off=%s -> %s live SEQ 行恒等" % (f["off"], f["tgt"]))
A("  R282 IAT 五槽解名 PIN 承载（S6 复验）")

# ================= S1 三函数靶 extent 新钉 =================
A("[S1] 三函数靶 extent 新钉（live==PIN 自洽·extent 全库零在档空洞成立）")
for key in ORDER:
    lp = live_pin[key]
    hp = PIN["FUNCS"][key]
    ok = all(lp[f] == hp[f] for f in FIELDS)
    check(ok, "S1 %s extent" % key)
    A("  %s %4dB %3d insns form=%-7s sha=%s… pre=%d post=%d %s" %
      (key, lp["size"], lp["insns_n"], lp["form"], lp["sha256"][:8],
       lp["pre_cc"], lp["post_cc"], "PIN==LIVE" if ok else "DRIFT"))

# ================= S1b 克隆体对定谳（67a20 ↔ 1678c0 R280 既档 join） =================
A("[S1b] 0x6f167a20 ↔ 0x6f1678c0 克隆体对机械定谳（R280 PIN join）")
r28178 = PIN["JOIN_R280_1678C0"]
lp67 = live_pin["0x6f167a20"]
okc = all(lp67[f] == r28178[f] for f in ("size", "insns_n", "form", "sha256", "pre_cc", "post_cc"))
check(okc, "S1b clone fields join")
a67 = rb(int(r28178["start"], 16), r28178["size"])
b67 = rb(int("0x6f167a20", 16), lp67["size"])
diff67 = [i for i in range(min(len(a67), len(b67))) if a67[i] != b67[i]]
check(len(diff67) == 0, "S1b byte-diff zero")
check(hashlib.sha256(b67).hexdigest() == r28178["sha256"], "S1b sha equal")
A("  67a20 与 1678c0 既档 extent 逐字段恒等 {67B/29 ret_cc sha e298824f… pre13 post13}＝R280 PIN join")
A("  67B 逐字节 diff 恰 0＝**逐字节克隆体对**（同 sha 机读定谳·b6a0/c010 diff 2 字节同构族对之上的 diff 0 形·成因域词不猜）")

# ================= S2 全 SEQ =================
A("[S2] 全 SEQ 机械清单（逐件 live==PIN 全行恒等）")
tot = 0
for key in ORDER:
    ls = live_seq[key]
    ps = PIN["SEQ"][key]
    same = len(ls) == len(ps) and all(
        a["off"] == b["off"] and a["bytes"] == b["bytes"] and a["m"] == b["m"] and a["ops"] == b["ops"]
        for a, b in zip(ls, ps))
    check(same, "S2 %s seq" % key)
    tot += len(ls)
    A("  %s %3d 条全行恒等" % (key, len(ls)))
check(tot == 116, "S2 total 116")
A("  合计 %d 条（36+51+29）" % tot)

# ================= S3 census 三通道＋bae0 join 站窗 =================
A("[S3] census 三通道（E8 恰 3×3·E9/dw 全零）")
for key in ORDER:
    lc = live_cen[key]
    pc = PIN["CEN"][key]
    ok = lc["e8"] == pc["e8"] and lc["e9"] == pc["e9"] and len(lc["dw"]) == len(pc["dw"])
    check(ok, "S3 %s census" % key)
    check(len(pc["e8"]) == 3 and not pc["e9"] and not pc["dw"], "S3 %s shape" % key)
    A("  %s e8=%s | e9=0 | dw=0" % (key, pc["e8"]))
A("[S3b] caller 站窗（bae0 own call join 站＋新站邻域）")
n_join = 0
for key in ORDER:
    for sk, w in PIN["CEN_CTX"][key].items():
        site = int(sk, 16)
        okb = rb(site - 12, 12).hex() == w["before12"] and rb(site + 5, 6).hex() == w["after6"]
        check(okb, "S3b ctx %s" % sk)
        if w["in_bae0"]:
            n_join += 1
            check(w["prev"] is not None, "S3b prev %s" % sk)
            A("  %s 站 %s ∈ bae0 own call join（prev=%s %s·off %s）" %
              (key, sk, w["prev"]["m"], w["prev"]["ops"], w["prev"]["va"]))
        else:
            A("  %s 站 %s 新宿主域（before12=%s after6=%s·登记不展开）" %
              (key, sk, w["before12"], w["after6"]))
check(n_join == 3, "S3b 3 join sites")
A("  bae0 own call join 3/3 站（off 0xe/0x16/0x25 逐站对合 R281 记录）")

# ================= S4 出站 callee＋typed-free tag =================
A("[S4] 出站 callee join 面")
for key in ORDER:
    start = int(key, 16)
    end = int(PIN["FUNCS"][key]["end"], 16)
    flows = []
    for ins in live_seq[key]:
        if ins["m"] in ("call", "jmp", "je", "jne", "jg", "jl", "ja", "jb", "jae", "jbe",
                        "js", "jns", "jle", "jge", "jno", "jo", "jz", "jnz") and ins["ops"].startswith("0x"):
            tgt = int(ins["ops"], 16)
            flows.append({"off": ins["off"], "m": ins["m"], "tgt": "0x%08x" % tgt,
                          "internal": start <= tgt < end})
    check(flows == PIN["OUT"][key]["flows"], "S4 flows %s" % key)
    calls = sorted({f["tgt"] for f in flows if f["m"] == "call" and not f["internal"]})
    A("  %s 出站 call 靶 %s" % (key, calls))
A("  既档靶 join {0x6f1205ce Storm!#403 typed free·R277/R278/e0053} live")
A("  新登记靶 0x6f15b800（ebc0 内 call·extent 未钉登记不展开域窗沿留）")
A("[S4b] typed-free 四参形 tag 机读（三 tag 值）")
def seq_find(key, m, needle):
    return [s for s in live_seq[key] if s["m"] == m and needle in s["ops"]]
s = seq_find("0x6f15ebc0", "push", "0x6fb80b88")
check(len(s) == 1, "S4b tag ebc0")
s2 = seq_find("0x6f15ea90", "push", "0x6fb80ac0")
check(len(s2) == 1, "S4b tag ea90")
s3 = seq_find("0x6f15ebc0", "call", "0x6f1205ce")
check(len(s3) == 1, "S4b free call ebc0")
s4 = seq_find("0x6f15ea90", "call", "0x6f1205ce")
check(len(s4) == 1, "S4b free call ea90")
A("  ebc0 tag 0x6fb80b88／ea90 tag 0x6fb80ac0＝R278 band7b chunkB 既档 tag join 机读")
A("  四参形 {push 0; push -2; push tag; push obj; call 0x6f1205ce} 两件逐行 live（R278 #403 {0,tag,-2,old} 同谱）")
A("  67a20 零出站 call＝纯排空体（jle 退/je·jmp 循环头机读）")

# ================= S5 垫带桩甄别两件 =================
A("[S5] 垫带靶桩甄别（ff25 6B 尾跳桩·非函数头·R277 band7b 勘正先例同谱）")
for key in STUBS:
    va = int(key, 16)
    st = PIN["STUBS"][key]
    b6 = rb(va, 6)
    check(b6[:2] == b"\xff\x25", "S5 %s ff25 head" % key)
    check(b6.hex() == st["head8"][:12], "S5 %s head6" % key)
    slot = struct.unpack_from("<I", b6, 2)[0]
    check("0x%08x" % slot == st["slot"], "S5 %s slot" % key)
    got = IAT.get(slot)
    check(got == tuple(st["slot_res"]), "S5 %s slot res" % key)
    A("  %s = jmp dword ptr [%s]＝%s!%s 6B 尾跳桩（pre2=%s post2=%s·非函数头甄别）" %
      (key, st["slot"], st["slot_res"][0], st["slot_res"][1], st["pre2"], st["post2"]))
    prev_stub = rb(va - 6, 6)[:2] == b"\xff\x25"
    check(prev_stub, "S5 %s -6B stub member" % key)
    nxt6 = rb(va + 6, 6)
    nxt_head = rb(va + 6, 8).hex()
    nxt_is_stub = nxt6[:2] == b"\xff\x25"
    tail_body = None
    if not nxt_is_stub:
        # R275 尾真身 join 点探测：桩带末桩后 12B 内找 0x6f120766 既档 join 点
        tail_body = rb(va + 12, 8).hex()
    A("    -6B 邻居 ff25＝桩带成员（R275 52 桩 6B 步距谱同域）；+6B 邻居 %s＝%s（head8=%s%s）" %
      (nxt6[:2].hex(), "ff25 桩" if nxt_is_stub else "非桩＝桩带边界形",
       nxt_head,
       "；+12B head8=%s＝0x%08x（R275 尾真身 0x6f120766 既档 join 点邻域机读）" % (tail_body, va + 12)
       if tail_body is not None else ""))
A("[S5b] 两桩 census 计数＋160bf0 通道机读")
for key in STUBS:
    lc = live_stub_cen[key]
    pc = PIN["STUB_CEN"][key]
    check(lc["e8"] == pc["e8"] and lc["e9"] == pc["e9"], "S5b %s census" % key)
    A("  %s（%s!%s）E8 站数 %d（逐站清单落 PIN·全域调用形 R275 桩带域同谱·逐站不展开承 R275 域窗）" %
      (key, PIN["STUBS"][key]["slot_res"][0], PIN["STUBS"][key]["slot_res"][1], len(pc["e8"])))
s160 = int(PIN["JOIN_R281_BODY160"]["start"], 16)
e160 = int(PIN["JOIN_R281_BODY160"]["end"], 16)
l160, _, _ = pin_canon(s160)
ok160 = l160["sha256"] == PIN["JOIN_R281_BODY160"]["sha256"]
check(ok160, "S5b 160bf0 extent join")
in_160 = [s for s in PIN["STUB_CEN"]["0x6f12075a"]["e8"] + PIN["STUB_CEN"]["0x6f120634"]["e8"]
          if s160 <= int(s, 16) < e160]
check(sorted(in_160) == ["0x6f160c66", "0x6f160c84"], "S5b 160bf0 channel sites")
A("  160bf0 extent live join（sha %s…）＝垫带两靶通道站 {0x6f160c66→#569·0x6f160c84→#501} ∈ extent 机读闭合＝R281 余力②垫带两靶通道面就此定谳" %
  PIN["JOIN_R281_BODY160"]["sha256"][:8])
A("  0x6f12075a＝e0172 既档 join（e0172-loadflag：jmp [0x6f94e74c]→Ordinal_569 逐位合）")

# ================= S6 余力⑥：IAT 槽域分区谱 =================
A("[S6] 余力⑥＝涉槽 IAT 域分区谱（七槽机读·PE 导入表链 live）")
STORM_LO, STORM_HI = 0x6F94E590, 0x6F94E754
for sk in sorted(PIN["IAT_DOMAIN"], key=lambda x: int(x, 16)):
    w = PIN["IAT_DOMAIN"][sk]
    sv = int(sk, 16)
    got = IAT.get(sv)
    check(got == tuple(w["res"]) if w["res"] else got is None, "S6 %s res" % sk)
    band = STORM_LO <= sv < STORM_HI
    check(band == w["in_storm_band"], "S6 %s band" % sk)
    prev_got = IAT.get(sv - 4)
    check((list(prev_got) if prev_got else None) == w["prev_res"], "S6 %s prev" % sk)
    A("  %s -> %s storm_band=%s prev_slot=%s" %
      (sk, w["res"], band, w["prev_res"]))
check(all(PIN["IAT_DOMAIN"][k]["in_storm_band"] for k in ("0x6f94e680", "0x6f94e74c")), "S6 storm pair")
check(not any(PIN["IAT_DOMAIN"][k]["in_storm_band"] for k in PIN["JOIN_R282"]["r282_iat5"]), "S6 r282 five out-of-band")
A("  Storm 域 [0x6f94e590,0x6f94e754)（R275 既档）两桩槽内 {#501/#569}＋prev 槽 {#461/#405} 机读")
A("  R282 五槽 {0x6f94e280/284 KERNEL32 命名导入·0x6f94e90c/950/968 WS2_32 序号域} 域外机读（0x6f94e90c prev 无解析＝导入段分段洞机读事实）")
A("  序号导入名只登记序号·域词不猜（系统 API 名对表＝域窗沿留）")

# ================= S7 机械解钉值抽验 =================
A("[S7] 机械解钉值抽验（机读形·live）")
def seq_at(key, off):
    for s in live_seq[key]:
        if s["off"] == "0x%x" % off:
            return s
    return None
s = seq_at("0x6f15ebc0", 0x5)
check(s and s["m"] == "mov" and "[ebx + 8]" in s["ops"], "S7 ebc0 count")
s = seq_at("0x6f15ea90", 0x5)
check(s and s["m"] == "mov" and "[ebx + 8]" in s["ops"], "S7 ea90 count")
s = seq_at("0x6f167a20", 0x4)
check(s and s["m"] == "mov" and "[edi + 8]" in s["ops"], "S7 67a20 count")
A("  三件循环头 count 域 {+8} 机读（域驱动 while 形·R280 1678c0 同模板谱）")
s = seq_at("0x6f15ebc0", 0x55)
check(s and s["m"] == "jmp" and s["ops"] == "0x6f15ebc5", "S7 ebc0 loop jmp")
s = seq_at("0x6f15ea90", 0x81)
check(s and s["m"] == "jmp" and s["ops"] == "0x6f15ea95", "S7 ea90 loop jmp")
s = seq_at("0x6f167a20", 0x3e)
check(s and s["m"] == "jmp" and s["ops"] == "0x6f167a24", "S7 67a20 loop jmp")
A("  三件尾 jmp 回循环头＝count 逐圈重读形机读（0x6f15ebc5/0x6f15ea95/0x6f167a24）")
s = seq_at("0x6f15ebc0", 0x41)
check(s and s["m"] == "call" and s["ops"] == "0x6f15b800", "S7 ebc0 b800")
A("  ebc0 中段 call 0x6f15b800（新登记靶）off 0x41 机读；ea90/67a20 零中间 call 机读")
s = seq_at("0x6f167a20", 0xb)
check(s and s["m"] == "mov" and "[edi]" in s["ops"], "S7 67a20 base")
s = seq_at("0x6f167a20", 0xd)
check(s and s["m"] == "add" and "edx" in s["ops"], "S7 67a20 add")
A("  67a20 块基 [edi]＋尾槽址 eax=[edi]+edx（1678c0 循环头同构机读·off 0xb/0xd）")
s = seq_at("0x6f15ea90", 0x3f)
check(s and s["m"] == "mov" and "[eax + 4]" in s["ops"], "S7 ea90 chain2")
A("  ea90 双链组 {+0xc/+0x10}＋{+4/+8} 四步×2 机读（off 0xc/0x3f 两段）")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
