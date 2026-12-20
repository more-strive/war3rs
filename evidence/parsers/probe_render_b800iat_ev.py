# -*- coding: utf-8 -*-
# R286 探针（RENDER-B800IAT-EV·probe_render_b800iat_ev.py）：R284 节沿留移交②兑现（＋⑦兑现）
# ＝0x6f15b800 own-body 逐句（extent 新钉 200B/76 ret_cc＋全 SEQ＋census E8 恰 2/E9 恰 2 异形
#   甄别〔0x6f15ba3d 真尾跳站·0x6f15b970 cc 墙内字节巧合伪站机读判据〕＋机械解＝28B 双链
#   元素逐元素双链摘链＋块释放调度体〔tag 0x6fb80ac0＝R278 chunkB tag join〕）＋⑦IAT 序号
#   系统名对表＝纯 PE 导出表解析机读〔语料 Storm.dll sha f8f519cf… base=101 六序号
#   {#401/#403/#405/#461/#501/#569} 全 named=False＝纯序号导出无名称可解＝R275 桩带角色词
#   承消费形态学既档；SysWOW64/ws2_32.dll（32 位·sha c86f1a38…）三序号
#   {#3=closesocket/#23=socket/#111=WSAGetLastError} 名称机读解出＋System32（64 位对照）
#   三序号名称恒等＝跨位宽恒等机读〕
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-b800iat-ev-r286/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_unreg5_ev.py ast 提取），
#   零手抄；--write 双跑＋--check 复跑同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-b800iat-ev.txt")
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


def parse_exports(path, targets):
    raw = open(path, "rb").read()
    out = {"sha256": hashlib.sha256(raw).hexdigest(), "size": len(raw)}
    e_lfanew = struct.unpack_from("<I", raw, 0x3C)[0]
    machine = struct.unpack_from("<H", raw, e_lfanew + 4)[0]
    out["machine"] = "0x%04x" % machine
    opt = e_lfanew + 0x18
    magic = struct.unpack_from("<H", raw, opt)[0]
    ddir = opt + (0x60 if magic == 0x10B else 0x70)
    exp_rva, _ = struct.unpack_from("<II", raw, ddir)
    nsec = struct.unpack_from("<H", raw, e_lfanew + 6)[0]
    opt_size = struct.unpack_from("<H", raw, e_lfanew + 20)[0]
    sec0 = e_lfanew + 24 + opt_size
    sections = []
    for i in range(nsec):
        sb = raw[sec0 + i * 40: sec0 + (i + 1) * 40]
        vsize, sva, rsize, roff = struct.unpack_from("<IIII", sb, 8)
        sections.append((sva, vsize, roff, rsize))

    def r2o(rva):
        for sva, vsize, roff, rsize in sections:
            if sva <= rva < sva + max(vsize, rsize):
                return roff + (rva - sva)
        return None

    eo = r2o(exp_rva)
    _, ts, _, _, name_rva, ord_base, nfuncs, nnames, af_rva, an_rva, ano_rva = \
        struct.unpack_from("<IIHHIIIIIII", raw, eo)
    out["export_name"] = raw[r2o(name_rva):].split(b"\x00")[0].decode("ascii", "replace")
    out["base"] = ord_base
    out["nfuncs"] = nfuncs
    out["nnames"] = nnames
    out["time_stamp"] = "0x%08x" % ts
    name_map = {}
    ao = r2o(an_rva)
    boo = r2o(ano_rva)
    for i in range(nnames):
        nrva = struct.unpack_from("<I", raw, ao + i * 4)[0]
        nm = raw[r2o(nrva):].split(b"\x00")[0].decode("ascii", "replace")
        oidx = struct.unpack_from("<H", raw, boo + i * 2)[0]
        name_map[ord_base + oidx] = nm
    fno = r2o(af_rva)
    tg = {}
    for n in targets:
        idx = n - ord_base
        ent = {"in_range": 0 <= idx < nfuncs}
        if not ent["in_range"]:
            tg[str(n)] = ent
            continue
        if ent["in_range"]:
            frva = struct.unpack_from("<I", raw, fno + idx * 4)[0]
            ent["func_rva"] = "0x%x" % frva
            ent["name"] = name_map.get(n)
            ent["named"] = n in name_map
        tg[str(n)] = ent
    out["targets"] = tg
    return out


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'JOIN_R284': {'ebc0': {'start': '0x6f15ebc0', 'end': '0x6f15ec1b', 'size': 91, 'insns_n': 36, 'form': 'ret_cc', 'sha256': 'f3e324baa20d3fdaff42c291efd732e535357687ed851b5961edc3055655a280', 'pre_cc': 10, 'post_cc': 5}, 'ebc0_out_b800': [{'off': '0x41', 'm': 'call', 'tgt': '0x6f15b800', 'internal': False}], 'iat7': {'0x6f94e74c': {'res': ['Storm.dll', '#569'], 'in_storm_band': True, 'prev_slot': '0x6f94e748', 'prev_res': ['Storm.dll', '#461']}, '0x6f94e680': {'res': ['Storm.dll', '#501'], 'in_storm_band': True, 'prev_slot': '0x6f94e67c', 'prev_res': ['Storm.dll', '#405']}, '0x6f94e280': {'res': ['KERNEL32.dll', 'EnterCriticalSection'], 'in_storm_band': False, 'prev_slot': '0x6f94e27c', 'prev_res': ['KERNEL32.dll', 'LocalFree']}, '0x6f94e284': {'res': ['KERNEL32.dll', 'LeaveCriticalSection'], 'in_storm_band': False, 'prev_slot': '0x6f94e280', 'prev_res': ['KERNEL32.dll', 'EnterCriticalSection']}, '0x6f94e90c': {'res': ['WS2_32.dll', '#3'], 'in_storm_band': False, 'prev_slot': '0x6f94e908', 'prev_res': None}, '0x6f94e950': {'res': ['WS2_32.dll', '#23'], 'in_storm_band': False, 'prev_slot': '0x6f94e94c', 'prev_res': ['WS2_32.dll', '#21']}, '0x6f94e968': {'res': ['WS2_32.dll', '#111'], 'in_storm_band': False, 'prev_slot': '0x6f94e964', 'prev_res': ['WS2_32.dll', '#112']}}}, 'B800': {'start': '0x6f15b800', 'end': '0x6f15b8c8', 'size': 200, 'insns_n': 76, 'form': 'ret_cc', 'sha256': 'bb74edd0039bb61a68fd41464b352c3121c7a17c098513468556fa65261ee954', 'pre_cc': 9, 'prev_tail3': 'cccccc', 'post_cc': 8, 'next_head8': '558bec518bc15733', 'head8': '558bec83ec088bc1', 'head16': '558bec83ec088bc15733ff8945f83978'}, 'SEQ': [{'off': '0x0', 'va': '0x6f15b800', 'bytes': '55', 'm': 'push', 'ops': 'ebp'}, {'off': '0x1', 'va': '0x6f15b801', 'bytes': '8bec', 'm': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'va': '0x6f15b803', 'bytes': '83ec08', 'm': 'sub', 'ops': 'esp, 8'}, {'off': '0x6', 'va': '0x6f15b806', 'bytes': '8bc1', 'm': 'mov', 'ops': 'eax, ecx'}, {'off': '0x8', 'va': '0x6f15b808', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x9', 'va': '0x6f15b809', 'bytes': '33ff', 'm': 'xor', 'ops': 'edi, edi'}, {'off': '0xb', 'va': '0x6f15b80b', 'bytes': '8945f8', 'm': 'mov', 'ops': 'dword ptr [ebp - 8], eax'}, {'off': '0xe', 'va': '0x6f15b80e', 'bytes': '397804', 'm': 'cmp', 'ops': 'dword ptr [eax + 4], edi'}, {'off': '0x11', 'va': '0x6f15b811', 'bytes': '0f8696000000', 'm': 'jbe', 'ops': '0x6f15b8ad'}, {'off': '0x17', 'va': '0x6f15b817', 'bytes': '53', 'm': 'push', 'ops': 'ebx'}, {'off': '0x18', 'va': '0x6f15b818', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x19', 'va': '0x6f15b819', 'bytes': '33db', 'm': 'xor', 'ops': 'ebx, ebx'}, {'off': '0x1b', 'va': '0x6f15b81b', 'bytes': 'eb03', 'm': 'jmp', 'ops': '0x6f15b820'}, {'off': '0x1d', 'va': '0x6f15b81d', 'bytes': '8d4900', 'm': 'lea', 'ops': 'ecx, [ecx]'}, {'off': '0x20', 'va': '0x6f15b820', 'bytes': '8b7008', 'm': 'mov', 'ops': 'esi, dword ptr [eax + 8]'}, {'off': '0x23', 'va': '0x6f15b823', 'bytes': '8d530c', 'm': 'lea', 'ops': 'edx, [ebx + 0xc]'}, {'off': '0x26', 'va': '0x6f15b826', 'bytes': '03d6', 'm': 'add', 'ops': 'edx, esi'}, {'off': '0x28', 'va': '0x6f15b828', 'bytes': '8b02', 'm': 'mov', 'ops': 'eax, dword ptr [edx]'}, {'off': '0x2a', 'va': '0x6f15b82a', 'bytes': '8945fc', 'm': 'mov', 'ops': 'dword ptr [ebp - 4], eax'}, {'off': '0x2d', 'va': '0x6f15b82d', 'bytes': '85c0', 'm': 'test', 'ops': 'eax, eax'}, {'off': '0x2f', 'va': '0x6f15b82f', 'bytes': '7434', 'm': 'je', 'ops': '0x6f15b865'}, {'off': '0x31', 'va': '0x6f15b831', 'bytes': '8b4a04', 'm': 'mov', 'ops': 'ecx, dword ptr [edx + 4]'}, {'off': '0x34', 'va': '0x6f15b834', 'bytes': '85c9', 'm': 'test', 'ops': 'ecx, ecx'}, {'off': '0x36', 'va': '0x6f15b836', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15b83c'}, {'off': '0x38', 'va': '0x6f15b838', 'bytes': 'f7d1', 'm': 'not', 'ops': 'ecx'}, {'off': '0x3a', 'va': '0x6f15b83a', 'bytes': 'eb12', 'm': 'jmp', 'ops': '0x6f15b84e'}, {'off': '0x3c', 'va': '0x6f15b83c', 'bytes': '8bc2', 'm': 'mov', 'ops': 'eax, edx'}, {'off': '0x3e', 'va': '0x6f15b83e', 'bytes': '8b55fc', 'm': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0x41', 'va': '0x6f15b841', 'bytes': '2b4204', 'm': 'sub', 'ops': 'eax, dword ptr [edx + 4]'}, {'off': '0x44', 'va': '0x6f15b844', 'bytes': '8d530c', 'm': 'lea', 'ops': 'edx, [ebx + 0xc]'}, {'off': '0x47', 'va': '0x6f15b847', 'bytes': '03c8', 'm': 'add', 'ops': 'ecx, eax'}, {'off': '0x49', 'va': '0x6f15b849', 'bytes': '8b45fc', 'm': 'mov', 'ops': 'eax, dword ptr [ebp - 4]'}, {'off': '0x4c', 'va': '0x6f15b84c', 'bytes': '03d6', 'm': 'add', 'ops': 'edx, esi'}, {'off': '0x4e', 'va': '0x6f15b84e', 'bytes': '8901', 'm': 'mov', 'ops': 'dword ptr [ecx], eax'}, {'off': '0x50', 'va': '0x6f15b850', 'bytes': '8b0a', 'm': 'mov', 'ops': 'ecx, dword ptr [edx]'}, {'off': '0x52', 'va': '0x6f15b852', 'bytes': '8b4204', 'm': 'mov', 'ops': 'eax, dword ptr [edx + 4]'}, {'off': '0x55', 'va': '0x6f15b855', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x58', 'va': '0x6f15b858', 'bytes': 'c70200000000', 'm': 'mov', 'ops': 'dword ptr [edx], 0'}, {'off': '0x5e', 'va': '0x6f15b85e', 'bytes': 'c7420400000000', 'm': 'mov', 'ops': 'dword ptr [edx + 4], 0'}, {'off': '0x65', 'va': '0x6f15b865', 'bytes': '8d041e', 'm': 'lea', 'ops': 'eax, [esi + ebx]'}, {'off': '0x68', 'va': '0x6f15b868', 'bytes': '8b7004', 'm': 'mov', 'ops': 'esi, dword ptr [eax + 4]'}, {'off': '0x6b', 'va': '0x6f15b86b', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x6d', 'va': '0x6f15b86d', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15b89b'}, {'off': '0x6f', 'va': '0x6f15b86f', 'bytes': '8b5008', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 8]'}, {'off': '0x72', 'va': '0x6f15b872', 'bytes': '85d2', 'm': 'test', 'ops': 'edx, edx'}, {'off': '0x74', 'va': '0x6f15b874', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15b87a'}, {'off': '0x76', 'va': '0x6f15b876', 'bytes': 'f7d2', 'm': 'not', 'ops': 'edx'}, {'off': '0x78', 'va': '0x6f15b878', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15b882'}, {'off': '0x7a', 'va': '0x6f15b87a', 'bytes': '8d4804', 'm': 'lea', 'ops': 'ecx, [eax + 4]'}, {'off': '0x7d', 'va': '0x6f15b87d', 'bytes': '2b4e04', 'm': 'sub', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0x80', 'va': '0x6f15b880', 'bytes': '03d1', 'm': 'add', 'ops': 'edx, ecx'}, {'off': '0x82', 'va': '0x6f15b882', 'bytes': '8932', 'm': 'mov', 'ops': 'dword ptr [edx], esi'}, {'off': '0x84', 'va': '0x6f15b884', 'bytes': '8b5004', 'm': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x87', 'va': '0x6f15b887', 'bytes': '8b4808', 'm': 'mov', 'ops': 'ecx, dword ptr [eax + 8]'}, {'off': '0x8a', 'va': '0x6f15b88a', 'bytes': '894a04', 'm': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x8d', 'va': '0x6f15b88d', 'bytes': 'c7400400000000', 'm': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x94', 'va': '0x6f15b894', 'bytes': 'c7400800000000', 'm': 'mov', 'ops': 'dword ptr [eax + 8], 0'}, {'off': '0x9b', 'va': '0x6f15b89b', 'bytes': '8b45f8', 'm': 'mov', 'ops': 'eax, dword ptr [ebp - 8]'}, {'off': '0x9e', 'va': '0x6f15b89e', 'bytes': '47', 'm': 'inc', 'ops': 'edi'}, {'off': '0x9f', 'va': '0x6f15b89f', 'bytes': '83c31c', 'm': 'add', 'ops': 'ebx, 0x1c'}, {'off': '0xa2', 'va': '0x6f15b8a2', 'bytes': '3b7804', 'm': 'cmp', 'ops': 'edi, dword ptr [eax + 4]'}, {'off': '0xa5', 'va': '0x6f15b8a5', 'bytes': '0f8275ffffff', 'm': 'jb', 'ops': '0x6f15b820'}, {'off': '0xab', 'va': '0x6f15b8ab', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0xac', 'va': '0x6f15b8ac', 'bytes': '5b', 'm': 'pop', 'ops': 'ebx'}, {'off': '0xad', 'va': '0x6f15b8ad', 'bytes': '8b4008', 'm': 'mov', 'ops': 'eax, dword ptr [eax + 8]'}, {'off': '0xb0', 'va': '0x6f15b8b0', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0xb1', 'va': '0x6f15b8b1', 'bytes': '85c0', 'm': 'test', 'ops': 'eax, eax'}, {'off': '0xb3', 'va': '0x6f15b8b3', 'bytes': '740f', 'm': 'je', 'ops': '0x6f15b8c4'}, {'off': '0xb5', 'va': '0x6f15b8b5', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0xb7', 'va': '0x6f15b8b7', 'bytes': '6afe', 'm': 'push', 'ops': '-2'}, {'off': '0xb9', 'va': '0x6f15b8b9', 'bytes': '68c00ab86f', 'm': 'push', 'ops': '0x6fb80ac0'}, {'off': '0xbe', 'va': '0x6f15b8be', 'bytes': '50', 'm': 'push', 'ops': 'eax'}, {'off': '0xbf', 'va': '0x6f15b8bf', 'bytes': 'e80a4dfcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0xc4', 'va': '0x6f15b8c4', 'bytes': '8be5', 'm': 'mov', 'ops': 'esp, ebp'}, {'off': '0xc6', 'va': '0x6f15b8c6', 'bytes': '5d', 'm': 'pop', 'ops': 'ebp'}, {'off': '0xc7', 'va': '0x6f15b8c7', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], 'CEN': {'e8': ['0x6f15d15c', '0x6f15ec01'], 'e9': ['0x6f15b970', '0x6f15ba3d'], 'dw': []}, 'CEN_CTX': {'0x6f15d15c': {'chan': 'e8', 'in_ebc0': False, 'before12': '000000c74614000000008bce', 'after6': 'f64508017413', 'prev': None}, '0x6f15ec01': {'chan': 'e8', 'in_ebc0': True, 'before12': '000000c74614000000008bce', 'after6': '6a006afe6888', 'prev': {'va': '0x6f15ebff', 'm': 'mov', 'ops': 'ecx, esi', 'bytes': '8bce'}}, '0x6f15b970': {'chan': 'e9', 'in_ebc0': False, 'before12': 'fcffc3cccccccccccccccccc', 'after6': 'cccccccccccc', 'prev': None}, '0x6f15ba3d': {'chan': 'e9', 'in_ebc0': False, 'before12': '00c74314000000005f8bcb5b', 'after6': 'cccccccccccc', 'prev': None}}, 'OUT': [{'off': '0x11', 'm': 'jbe', 'tgt': '0x6f15b8ad', 'internal': True}, {'off': '0x1b', 'm': 'jmp', 'tgt': '0x6f15b820', 'internal': True}, {'off': '0x2f', 'm': 'je', 'tgt': '0x6f15b865', 'internal': True}, {'off': '0x36', 'm': 'jg', 'tgt': '0x6f15b83c', 'internal': True}, {'off': '0x3a', 'm': 'jmp', 'tgt': '0x6f15b84e', 'internal': True}, {'off': '0x6d', 'm': 'je', 'tgt': '0x6f15b89b', 'internal': True}, {'off': '0x74', 'm': 'jg', 'tgt': '0x6f15b87a', 'internal': True}, {'off': '0x78', 'm': 'jmp', 'tgt': '0x6f15b882', 'internal': True}, {'off': '0xa5', 'm': 'jb', 'tgt': '0x6f15b820', 'internal': True}, {'off': '0xb3', 'm': 'je', 'tgt': '0x6f15b8c4', 'internal': True}, {'off': '0xbf', 'm': 'call', 'tgt': '0x6f1205ce', 'internal': False}], 'INDIRECT': [], 'IAT_RESOLVE': {'Storm.dll': {'path': 'D:\\code\\GameCode\\war3rs\\testdata\\WarcraftIIIFrozenThrone\\Storm.dll', 'sha256': 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb', 'size': 334312, 'machine': '0x014c', 'export_name': 'Storm.dll', 'base': 101, 'nfuncs': 814, 'nnames': 54, 'time_stamp': '0x56bd0e34', 'name_map_total': 54, 'targets': {'401': {'in_range': True, 'func_rva': '0x2b830', 'forwarder_rva': None, 'name': None, 'named': False}, '403': {'in_range': True, 'func_rva': '0x2be40', 'forwarder_rva': None, 'name': None, 'named': False}, '405': {'in_range': True, 'func_rva': '0x2c8b0', 'forwarder_rva': None, 'name': None, 'named': False}, '461': {'in_range': True, 'func_rva': '0x1c790', 'forwarder_rva': None, 'name': None, 'named': False}, '501': {'in_range': True, 'func_rva': '0x3a6c0', 'forwarder_rva': None, 'name': None, 'named': False}, '569': {'in_range': True, 'func_rva': '0x3a5e0', 'forwarder_rva': None, 'name': None, 'named': False}}}, 'ws2_32_SysWOW64': {'path': 'C:\\Windows\\SysWOW64\\ws2_32.dll', 'sha256': 'c86f1a38ea11a6c9ddf3afb9f449591612e95a4ec26e3b9a37dc8ee449ac45fd', 'size': 438784, 'machine': '0x014c', 'export_name': 'WS2_32.dll', 'base': 1, 'nfuncs': 500, 'nnames': 181, 'time_stamp': '0x78146730', 'name_map_total': 181, 'targets': {'3': {'in_range': True, 'func_rva': '0x100a0', 'forwarder_rva': None, 'name': 'closesocket', 'named': True}, '23': {'in_range': True, 'func_rva': '0xfb00', 'forwarder_rva': None, 'name': 'socket', 'named': True}, '111': {'in_range': True, 'func_rva': '0x19e60', 'forwarder_rva': None, 'name': 'WSAGetLastError', 'named': True}}}, 'ws2_32_System32': {'path': 'C:\\Windows\\System32\\ws2_32.dll', 'sha256': '6ace654983133a117277e790766251e1afafc480888d1071377debbe8dc00f65', 'size': 549424, 'machine': '0x8664', 'export_name': 'WS2_32.dll', 'base': 1, 'nfuncs': 500, 'nnames': 196, 'time_stamp': '0xaf026eb9', 'name_map_total': 196, 'targets': {'3': {'in_range': True, 'func_rva': '0x205b0', 'forwarder_rva': None, 'name': 'closesocket', 'named': True}, '23': {'in_range': True, 'func_rva': '0x8ee0', 'forwarder_rva': None, 'name': 'socket', 'named': True}, '111': {'in_range': True, 'func_rva': '0x28c60', 'forwarder_rva': None, 'name': 'WSAGetLastError', 'named': True}}}}}

STORM_ORDS = [401, 403, 405, 461, 501, 569]
WS2_ORDS = [3, 23, 111]
B800 = '0x6f15b800'

live, insns, subs = pin_canon(int(B800, 16))
live_seq = [{"off": "0x%x" % o, "va": "0x%08x" % (int(B800, 16) + o), "bytes": b,
             "m": m, "ops": ops} for (o, b, m, ops) in insns]
c = census(int(B800, 16))
live_cen = {"e8": ["0x%08x" % s for s in c["e8"]],
            "e9": ["0x%08x" % s for s in c["e9"]],
            "dw": [{"sec": x["sec"], "va": x["va"], "file": x["file"]} for x in c["dw"]]}

REPO_STORM = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
WOW64_WS2 = r"C:\Windows\SysWOW64\ws2_32.dll"
SYS64_WS2 = r"C:\Windows\System32\ws2_32.dll"
live_storm = parse_exports(REPO_STORM, STORM_ORDS)
live_wow = parse_exports(WOW64_WS2, WS2_ORDS)
live_sys = parse_exports(SYS64_WS2, WS2_ORDS)


FIELDS = ("end", "size", "insns_n", "form", "sha256", "pre_cc", "prev_tail3",
          "post_cc", "next_head8", "head8", "head16")

# ================= S0 基线＋join 基 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])
A("[S0b] join 基 live（R284 PIN·ebc0 extent＋出站 b800 call 行）")
ej = PIN["JOIN_R284"]["ebc0"]
le, _, _ = pin_canon(int(ej["start"], 16))
oke = all(le[f] == ej[f] for f in ("end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc"))
check(oke, "S0b ebc0 extent join")
A("  ebc0 [%s,%s) %dB/%d %s live %s" % (ej["start"], ej["end"], ej["size"],
                                        ej["insns_n"], ej["form"], "JOIN284" if oke else "DRIFT"))
for f in PIN["JOIN_R284"]["ebc0_out_b800"]:
    va = int(ej["start"], 16)
    hit = None
    while va < int(ej["end"], 16):
        ins = next(md.disasm(rb(va, 16), va))
        if "0x%x" % (va - int(ej["start"], 16)) == f["off"] and ins.mnemonic == f["m"] \
                and ins.op_str == f["tgt"]:
            hit = True
        va += ins.size
    check(bool(hit), "S0b b800 call row")
    A("  ebc0 内 call 0x6f15b800 off=%s live SEQ 行恒等（R284 出站靶 join）" % f["off"])

# ================= S1 b800 extent 新钉 =================
A("[S1] 0x6f15b800 extent 新钉（live==PIN·全库 extent/SEQ 零在档空洞成立）")
lb = live
hp = PIN["B800"]
ok = all(lb[f] == hp[f] for f in FIELDS)
check(ok, "S1 extent")
A("  %s %4dB %3d insns form=%-7s sha=%s… pre=%d post=%d %s" %
  (B800, lb["size"], lb["insns_n"], lb["form"], lb["sha256"][:8],
   lb["pre_cc"], lb["post_cc"], "PIN==LIVE" if ok else "DRIFT"))

# ================= S2 全 SEQ =================
A("[S2] 全 SEQ 机械清单（live==PIN 全行恒等）")
same = len(live_seq) == len(PIN["SEQ"]) and all(
    a["off"] == b["off"] and a["bytes"] == b["bytes"] and a["m"] == b["m"] and a["ops"] == b["ops"]
    for a, b in zip(live_seq, PIN["SEQ"]))
check(same, "S2 seq")
A("  %d 条全行恒等（off/bytes/mnemonic/operands）" % len(live_seq))

# ================= S3 census 三通道＋站窗＋E9 异形甄别 =================
A("[S3] census 三通道（E8 恰 2·E9 恰 2·dw 0）")
okc = live_cen["e8"] == PIN["CEN"]["e8"] and live_cen["e9"] == PIN["CEN"]["e9"] \
    and len(live_cen["dw"]) == len(PIN["CEN"]["dw"])
check(okc, "S3 census")
A("  e8=%s | e9=%s | dw=0" % (PIN["CEN"]["e8"], PIN["CEN"]["e9"]))
A("[S3b] caller 站窗机读（12B before/6B after 全站）")
for sk, w in PIN["CEN_CTX"].items():
    site = int(sk, 16)
    okb = rb(site - 12, 12).hex() == w["before12"] and rb(site + 5, 6).hex() == w["after6"]
    check(okb, "S3b ctx %s" % sk)
    if w["in_ebc0"]:
        A("  站 %s ∈ ebc0 own call join（prev=%s %s＝off 0x3f）" %
          (sk, w["prev"]["m"], w["prev"]["ops"]))
    else:
        A("  站 %s before12=%s after6=%s" % (sk, w["before12"], w["after6"]))
A("[S3c] E9 两站异形机读甄别")
s970 = int("0x6f15b970", 16)
pre1_970 = rb(s970 - 1, 1)[0] == 0xCC
post_970 = all(x == 0xCC for x in rb(s970 + 5, 6))
wall_970 = sum(1 for x in rb(s970 - 12, 12) if x == 0xCC)
check(pre1_970 and post_970 and wall_970 >= 8, "S3c wall-pseudo 0x6f15b970")
A("  0x6f15b970＝**cc 墙内字节巧合伪站**（站前 1B cc＋after6 全 cc＋before12 含 %d 个 cc＝非指令流站·census 线性扫描假阳甄别）" % wall_970)
s3d = int("0x6f15ba3d", 16)
pre1_3d = rb(s3d - 1, 1)[0]
not_wall_3d = pre1_3d != 0xCC
check(not_wall_3d, "S3c tail-jmp 0x6f15ba3d")
A("  0x6f15ba3d＝**真尾跳站**（站前 1B=0x%02x≠cc＝真代码流尾段 pop ebx 后 jmp 0x6f15b800＝尾跳复用形 R281 bae0 同谱·宿主域窗沿留）" % pre1_3d)

# ================= S4 出站 flows＋typed-free tag =================
A("[S4] 出站 callee join 面（live 复算）")
start = int(B800, 16)
end = int(PIN["B800"]["end"], 16)
flows = []
for ins in live_seq:
    if ins["m"] in ("call", "jmp", "je", "jne", "jg", "jl", "ja", "jb", "jae", "jbe",
                    "js", "jns", "jle", "jge", "jno", "jo", "jz", "jnz") and ins["ops"].startswith("0x"):
        tgt = int(ins["ops"], 16)
        flows.append({"off": ins["off"], "m": ins["m"], "tgt": "0x%08x" % tgt,
                      "internal": start <= tgt < end})
check(flows == PIN["OUT"], "S4 flows")
check(len([f for f in flows if f["m"] == "call" and not f["internal"]]) == 1, "S4 one out call")
A("  唯一出站 call 0x6f1205ce＝Storm!#403 typed free 既档（R277/R278/e0053）live join")
s_tag = [x for x in live_seq if x["m"] == "push" and "0x6fb80ac0" in x["ops"]]
check(len(s_tag) == 1, "S4 tag")
A("  typed free 四参形 {push 0; push -2; push 0x6fb80ac0; push obj}＝R278 band7b chunkB 既档 tag join 机读")
check(all(x["m"] != "call" or "[" not in x["ops"] for x in live_seq), "S4 no indirect")
A("  零间接 call 机读")

# ================= S5 ⑦IAT 序号系统名对表 =================
A("[S5] ⑦IAT 序号系统名对表（纯 PE 导出表解析机读·零启动零 attach）")
for key, live_exp, targets in (("Storm.dll", live_storm, STORM_ORDS),
                               ("ws2_32_SysWOW64", live_wow, WS2_ORDS),
                               ("ws2_32_System32", live_sys, WS2_ORDS)):
    pj = PIN["IAT_RESOLVE"][key]
    for f in ("sha256", "machine", "export_name", "base", "nfuncs", "nnames"):
        check(live_exp[f] == pj[f], "S5 %s %s" % (key, f))
    for n in targets:
        lt = live_exp["targets"][str(n)]
        pt = pj["targets"][str(n)]
        check(lt["in_range"] == pt["in_range"], "S5 %s #%d range" % (key, n))
        check(lt.get("name") == pt.get("name"), "S5 %s #%d name" % (key, n))
        check(lt.get("named") == pt.get("named"), "S5 %s #%d named" % (key, n))
        check(lt.get("func_rva") == pt.get("func_rva"), "S5 %s #%d rva" % (key, n))
        print("    #%d in_range=%s rva=%s named=%s name=%s" % (n, lt["in_range"], lt.get("func_rva"), lt["named"], lt.get("name")))
A("  Storm.dll（语料）六序号 {#401/#403/#405/#461/#501/#569} 全 named=False＝**纯序号导出无名称可解**（R275 桩带角色词承消费形态学既档不重开）")
A("  SysWOW64/ws2_32.dll（32 位）三序号 {#3=closesocket/#23=socket/#111=WSAGetLastError} 名称机读解出")
A("  System32/ws2_32.dll（64 位对照）三序号名称恒等＝跨位宽恒等机读")
A("  R282 1250 句柄域生命周期三槽 {0x6f94e90c/#3→closesocket·0x6f94e950/#23→socket·0x6f94e968/#111→WSAGetLastError} 通道名就此机械定谳（系统 DLL 导出表解析·域词不猜边界收敛）")
check(PIN["IAT_RESOLVE"]["Storm.dll"]["base"] == 101 and PIN["IAT_RESOLVE"]["Storm.dll"]["nfuncs"] == 814,
      "S5 storm meta")
A("  Storm.dll base=101/nfuncs=814/nnames=54 机读；ws2_32 base=1/nfuncs=500 机读")

# ================= S6 机械解钉值抽验 =================
A("[S6] 机械解钉值抽验（机读形·live）")
def seq_at(off):
    for s in live_seq:
        if s["off"] == "0x%x" % off:
            return s
    return None
s = seq_at(0xe)
check(s and s["m"] == "cmp" and "[eax + 4]" in s["ops"], "S6 count gate")
s = seq_at(0x20)
check(s and s["m"] == "mov" and "[eax + 8]" in s["ops"], "S6 block base")
s = seq_at(0x23)
check(s and s["m"] == "lea" and "0xc" in s["ops"], "S6 stride 0xc base")
s = seq_at(0x9f)
check(s and s["m"] == "add" and "0x1c" in s["ops"], "S6 stride 0x1c")
A("  count 门 [eax+4]／块基 [eax+8] 每圈重读／元素 stride 0x1c＝28B 机读")
s = seq_at(0x28)
check(s and s["m"] == "mov" and "[edx]" in s["ops"], "S6 chain1")
s = seq_at(0x68)
check(s and s["m"] == "mov" and "[eax + 4]" in s["ops"], "S6 chain2")
A("  每元素双链组 {+0xc 域链}＋{+4/+8 域链} 四步×2 摘链回填机读（off 0x28/0x68 两段）")
s = seq_at(0xad)
check(s and s["m"] == "mov" and "[eax + 8]" in s["ops"], "S6 tail base")
A("  循环外单次块释放调度（tag 0x6fb80ac0）＝块内元素数组排空后 free 机读")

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
