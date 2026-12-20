# -*- coding: utf-8 -*-
# R272 探针（RENDER-BAND12-EV·probe_render_band12_ev.py）：R265 沿留移交③主面取证
# ＝体带 [0x6f165250,0x6f165660) 12 件候选体逐件 extent＋序言识别＋边界 cc 链机械钉（同构族带归并
#   如实登记）＋重点 323B cc_wall 未闭合体 0x6f165460（120 条·R264 沿留③谱系）全 SEQ＋census 三通道
#   ＋IAT 槽谱（取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band12-ev-r272/
#   recon2→facts2.json→gen_probe·join 常量自 R265/R266/R268 在档探针 ast 提取），零手抄；
#   --write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-band12-ev.txt")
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


def r32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def off2va(off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def sec_of(va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return name
    return None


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


def body_walk_canon(start, cap=4000):
    """在档 canonical 规则（probe_render_v717_ev.py body_walk 同谱）：
    头撞 cc＝cc_wall 停；ret 且尾随 cc＝retN_cc 闭合停；ret 无 cc 尾＝紧邻续走（记录子界）。"""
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
            if rb(nxt, 1) == b"\xcc":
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
    prev_tail = rb(start - pre_cc - 3, 3).hex() if pre_cc >= 3 else rb(start - 3, 3).hex()
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": prev_tail,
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
    return {"e8": ["0x%08x" % v for v in e8], "e9": ["0x%08x" % v for v in e9], "dw": dw}


def host_candidate(site):
    """站宿主候选启发式：向找最近 wall>=2 cc 链，其后首字节＝候选体起点（非定谳）。"""
    o = va2off(secs, site)
    run = 0
    back = 0
    wall = 0
    start = None
    while back < 0x8000:
        if o - 1 - back < 0:
            break
        b0 = data[o - 1 - back]
        if b0 == 0xCC:
            run += 1
        else:
            if run >= 2:
                start = o - back
                wall = run
                break
            run = 0
        back += 1
    if start is None:
        return None
    va_s = tva + (start - troff)
    return {"cand_start": "0x%08x" % va_s, "wall": wall,
            "head8": data[start:start + 8].hex(), "back_dist": site - va_s}


def station_window(site, before=12, after=6):
    s = site - before
    return {"before_hex": rb(s, before).hex(), "after_hex": rb(site + 5, after).hex(),
            "before_at": "0x%08x" % s}


def enrich_dw(dw):
    """dw 槽位邻域读回（recon2 同谱·minus5 逆序/plus5 顺序）。"""
    for d in dw:
        if d.get("va"):
            v = int(d["va"], 16)
            d["ctx_slots"] = {"minus5": ["0x%08x" % r32(v - 4 * k) for k in range(5, 0, -1)],
                              "plus5": ["0x%08x" % r32(v + 4 * k) for k in range(1, 6)]}


def import_slots():
    res = {}
    e0 = struct.unpack_from("<I", data, 0x3C)[0]
    dd = e0 + 0x18 + 0x60
    drva = struct.unpack_from("<I", data, dd + 8)[0]
    while True:
        d = rb(base + drva, 20)
        if len(d) < 20 or d[:12] == b"\0" * 12:
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", d)
        dllb = rb(base + name_rva, 48)
        dll = dllb[:dllb.find(b"\0")].decode("ascii", "replace")
        if oft == 0:
            oft = ft
        k = 0
        while True:
            v = r32(base + oft + 4 * k)
            if not v:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0xFFFF)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            res["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    return res


def ws2_32_ordinal_names():
    """本机系统 ws2_32.dll（SysWOW64 32 位副本·与 Game.dll 位宽一致）静态导出表序号名解析。"""
    root = os.environ.get("SystemRoot", r"C:\Windows")
    p = os.path.join(root, "SysWOW64", "ws2_32.dll")
    wd = open(p, "rb").read()
    pe = struct.unpack_from("<I", wd, 0x3C)[0]
    nsec = struct.unpack_from("<H", wd, pe + 6)[0]
    opt_size = struct.unpack_from("<H", wd, pe + 20)[0]
    magic = struct.unpack_from("<H", wd, pe + 24)[0]
    dd_off = pe + 24 + (96 if magic == 0x10B else 112)
    exp_rva = struct.unpack_from("<I", wd, dd_off)[0]

    def r2o(rva):
        s0 = pe + 24 + opt_size
        for i in range(nsec):
            h = s0 + 40 * i
            vsz, va, rsz, roff = struct.unpack_from("<IIII", wd, h + 8)
            if va <= rva < va + max(vsz, rsz):
                return roff + (rva - va)
        return None

    eo = r2o(exp_rva)
    nname = struct.unpack_from("<I", wd, eo + 24)[0]
    wbase = struct.unpack_from("<I", wd, eo + 16)[0]
    aofn = r2o(struct.unpack_from("<I", wd, eo + 32)[0])
    aono = r2o(struct.unpack_from("<I", wd, eo + 36)[0])
    res = {}
    for i in range(nname):
        ordn = struct.unpack_from("<H", wd, aono + 2 * i)[0] + wbase
        nrva = struct.unpack_from("<I", wd, aofn + 4 * i)[0]
        no = r2o(nrva)
        res.setdefault(ordn, wd[no:wd.find(b"\0", no)].decode("ascii", "replace"))
    return res


def decode_rows(start, n):
    o = va2off(secs, start)
    rows = []
    for i in md.disasm(data[o:o + n], start):
        rows.append(["0x%x" % (i.address - start), i.bytes.hex(), i.mnemonic, i.op_str])
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'FRONT': {'lo': '0x6f165250', 'hi': '0x6f165660', 'byte_at_lo': '55', 'back_cc': 1, 'prev_tail6': 'e55dc20400cc', 'before_lo_16': '51e888b3fbff5f5e5b8be55dc20400cc', 'tail_cc_at_hi': 11, 'prev_tail3_at_hi': 'cccccc'}, 'LAYOUT': [{'start': '0x6f165250', 'end': '0x6f165294', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha8': 'd494ca2f', 'pre_cc': 1, 'post_cc': 12, 'subs': 0}, {'start': '0x6f1652a0', 'end': '0x6f1652e4', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha8': '14cd25b9', 'pre_cc': 12, 'post_cc': 12, 'subs': 0}, {'start': '0x6f1652f0', 'end': '0x6f165334', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha8': '3def3171', 'pre_cc': 12, 'post_cc': 12, 'subs': 0}, {'start': '0x6f165340', 'end': '0x6f16535a', 'size': 26, 'insns_n': 11, 'form': 'ret4_cc', 'sha8': '4fc7accb', 'pre_cc': 12, 'post_cc': 6, 'subs': 0}, {'start': '0x6f165360', 'end': '0x6f165366', 'size': 6, 'insns_n': 3, 'form': 'ret_cc', 'sha8': '27f9df80', 'pre_cc': 6, 'post_cc': 10, 'subs': 0}, {'start': '0x6f165370', 'end': '0x6f16538d', 'size': 29, 'insns_n': 5, 'form': 'ret_cc', 'sha8': '3bb31ef9', 'pre_cc': 10, 'post_cc': 3, 'subs': 0}, {'start': '0x6f165390', 'end': '0x6f1653ad', 'size': 29, 'insns_n': 5, 'form': 'ret_cc', 'sha8': '3bb31ef9', 'pre_cc': 3, 'post_cc': 3, 'subs': 0}, {'start': '0x6f1653b0', 'end': '0x6f1653cd', 'size': 29, 'insns_n': 5, 'form': 'ret_cc', 'sha8': '86d3020a', 'pre_cc': 3, 'post_cc': 3, 'subs': 0}, {'start': '0x6f1653d0', 'end': '0x6f1653f5', 'size': 37, 'insns_n': 19, 'form': 'ret8_cc', 'sha8': '7c85db43', 'pre_cc': 3, 'post_cc': 11, 'subs': 1}, {'start': '0x6f165400', 'end': '0x6f165425', 'size': 37, 'insns_n': 19, 'form': 'ret8_cc', 'sha8': '7c85db43', 'pre_cc': 11, 'post_cc': 11, 'subs': 1}, {'start': '0x6f165430', 'end': '0x6f165455', 'size': 37, 'insns_n': 19, 'form': 'ret8_cc', 'sha8': '7c85db43', 'pre_cc': 11, 'post_cc': 11, 'subs': 1}, {'start': '0x6f165460', 'end': '0x6f1655a3', 'size': 323, 'insns_n': 120, 'form': 'cc_wall', 'sha8': '0361067e', 'pre_cc': 11, 'post_cc': 13, 'subs': 2}, {'start': '0x6f1655b0', 'end': '0x6f1655b3', 'size': 3, 'insns_n': 1, 'form': 'ret8_cc', 'sha8': '1d108946', 'pre_cc': 13, 'post_cc': 13, 'subs': 0}, {'start': '0x6f1655c0', 'end': '0x6f1655c3', 'size': 3, 'insns_n': 1, 'form': 'ret8_cc', 'sha8': '1d108946', 'pre_cc': 13, 'post_cc': 13, 'subs': 0}, {'start': '0x6f1655d0', 'end': '0x6f1655d3', 'size': 3, 'insns_n': 1, 'form': 'ret8_cc', 'sha8': '1d108946', 'pre_cc': 13, 'post_cc': 13, 'subs': 0}, {'start': '0x6f1655e0', 'end': '0x6f1655e3', 'size': 3, 'insns_n': 1, 'form': 'ret8_cc', 'sha8': '1d108946', 'pre_cc': 13, 'post_cc': 13, 'subs': 0}, {'start': '0x6f1655f0', 'end': '0x6f1655f3', 'size': 3, 'insns_n': 1, 'form': 'ret8_cc', 'sha8': '1d108946', 'pre_cc': 13, 'post_cc': 13, 'subs': 0}, {'start': '0x6f165600', 'end': '0x6f165621', 'size': 33, 'insns_n': 13, 'form': 'ret8_cc', 'sha8': '98679e67', 'pre_cc': 13, 'post_cc': 15, 'subs': 1}, {'start': '0x6f165630', 'end': '0x6f165655', 'size': 37, 'insns_n': 16, 'form': 'ret8_cc', 'sha8': 'c388503a', 'pre_cc': 15, 'post_cc': 11, 'subs': 1}], 'FAMS': [{'size': 68, 'insns_n': 32, 'sha256': 'd494ca2f40e6e55ebb145a11081a2207bf27d10ae30e863ad2fcb23fa45bf397', 'count': 1, 'starts': ['0x6f165250'], 'bytes_hex': '558bec568b7508578bf90377043b37762d837d0c00741f8b4f0c85c9750a568bcfe81a96ffff8bc833d28bc6f7f185d2'}, {'size': 68, 'insns_n': 32, 'sha256': '14cd25b9da950cc6161c532ff09afb98ff2d258c5c09a25871e02458dd3de236', 'count': 1, 'starts': ['0x6f1652a0'], 'bytes_hex': '558bec568b7508578bf90377043b37762d837d0c00741f8b4f0c85c9750a568bcfe80a96ffff8bc833d28bc6f7f185d2'}, {'size': 68, 'insns_n': 32, 'sha256': '3def3171c9d66cf81b223a3f3e4f85d2a185993ce4098e803fce3a6526af65a2', 'count': 1, 'starts': ['0x6f1652f0'], 'bytes_hex': '558bec568b7508578bf90377043b37762d837d0c00741f8b4f0c85c9750a568bcfe8fa95ffff8bc833d28bc6f7f185d2'}, {'size': 26, 'insns_n': 11, 'sha256': '4fc7accb34dbe9411e4dce78a31175e758f3bb4d4a284a50b4e4a57a43a0893b', 'count': 1, 'starts': ['0x6f165340'], 'bytes_hex': '558bec8b41040345083b0176098945085de9eafbffff5dc20400'}, {'size': 6, 'insns_n': 3, 'sha256': '27f9df80f2df23afdc6c5cbe6c3ebec9883b0575f31f31c1838871662d5da3a3', 'count': 1, 'starts': ['0x6f165360'], 'bytes_hex': '8b012b4104c3'}, {'size': 29, 'insns_n': 5, 'sha256': '3bb31ef98d8e31b16b272760750f2c99d94c5a6ec136b358067c60ad5689340e', 'count': 2, 'starts': ['0x6f165370', '0x6f165390'], 'bytes_hex': 'c7410400000000c7410800000000c7410c00000000c7411000000000c3'}, {'size': 29, 'insns_n': 5, 'sha256': '86d3020aa7287d5f1bc7f0cda05e098b0aa45cd92d8fa9f981d174469841485d', 'count': 1, 'starts': ['0x6f1653b0'], 'bytes_hex': 'c7410400000000c7410800000000c7410c00000000c7411007000000c3'}, {'size': 37, 'insns_n': 19, 'sha256': '7c85db437e92ec18118131e1609a7f6c146c15bff5c6ad107322c4332a399bcd', 'count': 3, 'starts': ['0x6f1653d0', '0x6f165400', '0x6f165430'], 'bytes_hex': '558bec8b4d0833d2568b750c8bc1f7f685d2740a2bf28d040e5e5dc208008bc15e5dc20800'}, {'size': 323, 'insns_n': 120, 'sha256': '0361067e6e35e4eb0a8a9dea04721809226b59152bd5eab9a73a861ebff2b738', 'count': 1, 'starts': ['0x6f165460'], 'bytes_hex': '558bec83ec0c694508e803000033d253568b750c8bd9c1ee0646f7f6578bf08d7b04b883de1b43f7e6c1ea1269cae803'}, {'size': 3, 'insns_n': 1, 'sha256': '1d10894625976bca9d8906f3ecf1e766b94e9219ec3bf1c30e02feea5e18e45a', 'count': 5, 'starts': ['0x6f1655b0', '0x6f1655c0', '0x6f1655d0', '0x6f1655e0', '0x6f1655f0'], 'bytes_hex': 'c20800'}, {'size': 33, 'insns_n': 13, 'sha256': '98679e6754b0fa36b0626887588b1f99ede5948290813a8e63628a9db4df2277', 'count': 1, 'starts': ['0x6f165600'], 'bytes_hex': '558bec8b450c85c07509e841a6ffff5dc2080083f8017505e893a6ffff5dc20800'}, {'size': 37, 'insns_n': 16, 'sha256': 'c388503ac0ab3282ccb5d0959bd81caa24abe4b56ba21cb18e1a04089ea764fd', 'count': 1, 'starts': ['0x6f165630'], 'bytes_hex': '558bec8b450c83f801750c8b01ff7508ff50145dc2080083f80275058b01ff50105dc20800'}], 'FDIFF': [{'size': 68, 'insns_n': 32, 'starts': ['0x6f165250', '0x6f1652a0', '0x6f1652f0'], 'shas': ['d494ca2f40e6', '14cd25b9da95', '3def3171c9d6'], 'byte_diffs': [{'vs': '0x6f1652a0', 'n_diff': 2, 'first_offs': [34, 58], 'ctx_hex': [['0x22', 'cfe81a96ff', 'cfe80a96ff'], ['0x3a', 'cfe832fcff', 'cfe862fcff']]}, {'vs': '0x6f1652f0', 'n_diff': 4, 'first_offs': [34, 35, 58, 59], 'ctx_hex': [['0x22', 'cfe81a96ff', 'cfe8fa95ff'], ['0x23', 'e81a96ffff', 'e8fa95ffff'], ['0x3a', 'cfe832fcff', 'cfe8e2fdff'], ['0x3b', 'e832fcffff', 'e8e2fdffff']]}]}, {'size': 29, 'insns_n': 5, 'starts': ['0x6f165370', '0x6f165390', '0x6f1653b0'], 'shas': ['3bb31ef98d8e', '3bb31ef98d8e', '86d3020aa728'], 'byte_diffs': [{'vs': '0x6f165390', 'n_diff': 0, 'first_offs': [], 'ctx_hex': []}, {'vs': '0x6f1653b0', 'n_diff': 1, 'first_offs': [24], 'ctx_hex': [['0x18', '4110000000', '4110070000']]}]}], 'SEQ29': [['0x0', 'c7410400000000', 'mov', 'dword ptr [ecx + 4], 0'], ['0x7', 'c7410800000000', 'mov', 'dword ptr [ecx + 8], 0'], ['0xe', 'c7410c00000000', 'mov', 'dword ptr [ecx + 0xc], 0'], ['0x15', 'c7411000000000', 'mov', 'dword ptr [ecx + 0x10], 0'], ['0x1c', 'c3', 'ret', '']], 'SEQ29_B0': [['0x0', 'c7410400000000', 'mov', 'dword ptr [ecx + 4], 0'], ['0x7', 'c7410800000000', 'mov', 'dword ptr [ecx + 8], 0'], ['0xe', 'c7410c00000000', 'mov', 'dword ptr [ecx + 0xc], 0'], ['0x15', 'c7411007000000', 'mov', 'dword ptr [ecx + 0x10], 7'], ['0x1c', 'c3', 'ret', '']], 'SEQ37': [['0x0', '55', 'push', 'ebp'], ['0x1', '8bec', 'mov', 'ebp, esp'], ['0x3', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'], ['0x6', '33d2', 'xor', 'edx, edx'], ['0x8', '56', 'push', 'esi'], ['0x9', '8b750c', 'mov', 'esi, dword ptr [ebp + 0xc]'], ['0xc', '8bc1', 'mov', 'eax, ecx'], ['0xe', 'f7f6', 'div', 'esi'], ['0x10', '85d2', 'test', 'edx, edx'], ['0x12', '740a', 'je', '0x6f1653ee'], ['0x14', '2bf2', 'sub', 'esi, edx'], ['0x16', '8d040e', 'lea', 'eax, [esi + ecx]'], ['0x19', '5e', 'pop', 'esi'], ['0x1a', '5d', 'pop', 'ebp'], ['0x1b', 'c20800', 'ret', '8'], ['0x1e', '8bc1', 'mov', 'eax, ecx'], ['0x20', '5e', 'pop', 'esi'], ['0x21', '5d', 'pop', 'ebp'], ['0x22', 'c20800', 'ret', '8']], 'SEQ3': [['0x0', 'c20800', 'ret', '8']], 'FOCUS': {'start': '0x6f165460', 'end': '0x6f1655a3', 'size': 323, 'insns_n': 120, 'form': 'cc_wall', 'sha256': '0361067e6e35e4eb0a8a9dea04721809226b59152bd5eab9a73a861ebff2b738', 'pre_cc': 11, 'prev_tail3': 'c20800', 'post_cc': 13, 'next_head8': 'c20800cccccccccc', 'head8': '558bec83ec0c6945', 'head16': '558bec83ec0c694508e803000033d253'}, 'FOCUS_SUBS': [{'off': '0xb2', 'va': '0x6f165512', 'form': 'ret8_nocc', 'next_head8': '85c0747a33c0be02'}, {'off': '0x13e', 'va': '0x6f16559e', 'form': 'ret8_nocc', 'next_head8': '8b750cebc1cccccc'}], 'FOCUS_SEQ': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '83ec0c', 'mn': 'sub', 'ops': 'esp, 0xc'}, {'off': '0x6', 'bytes': '694508e8030000', 'mn': 'imul', 'ops': 'eax, dword ptr [ebp + 8], 0x3e8'}, {'off': '0xd', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0xf', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x10', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x11', 'bytes': '8b750c', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 0xc]'}, {'off': '0x14', 'bytes': '8bd9', 'mn': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x16', 'bytes': 'c1ee06', 'mn': 'shr', 'ops': 'esi, 6'}, {'off': '0x19', 'bytes': '46', 'mn': 'inc', 'ops': 'esi'}, {'off': '0x1a', 'bytes': 'f7f6', 'mn': 'div', 'ops': 'esi'}, {'off': '0x1c', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x1d', 'bytes': '8bf0', 'mn': 'mov', 'ops': 'esi, eax'}, {'off': '0x1f', 'bytes': '8d7b04', 'mn': 'lea', 'ops': 'edi, [ebx + 4]'}, {'off': '0x22', 'bytes': 'b883de1b43', 'mn': 'mov', 'ops': 'eax, 0x431bde83'}, {'off': '0x27', 'bytes': 'f7e6', 'mn': 'mul', 'ops': 'esi'}, {'off': '0x29', 'bytes': 'c1ea12', 'mn': 'shr', 'ops': 'edx, 0x12'}, {'off': '0x2c', 'bytes': '69cae8030000', 'mn': 'imul', 'ops': 'ecx, edx, 0x3e8'}, {'off': '0x32', 'bytes': '8955f4', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0xc], edx'}, {'off': '0x35', 'bytes': '8b930c020000', 'mn': 'mov', 'ops': 'edx, dword ptr [ebx + 0x20c]'}, {'off': '0x3b', 'bytes': '8bc2', 'mn': 'mov', 'ops': 'eax, edx'}, {'off': '0x3d', 'bytes': '2bf1', 'mn': 'sub', 'ops': 'esi, ecx'}, {'off': '0x3f', 'bytes': '8b8b08010000', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebx + 0x108]'}, {'off': '0x45', 'bytes': '3bca', 'mn': 'cmp', 'ops': 'ecx, edx'}, {'off': '0x47', 'bytes': '8975f8', 'mn': 'mov', 'ops': 'dword ptr [ebp - 8], esi'}, {'off': '0x4a', 'bytes': '8b37', 'mn': 'mov', 'ops': 'esi, dword ptr [edi]'}, {'off': '0x4c', 'bytes': '0f47c1', 'mn': 'cmova', 'ops': 'eax, ecx'}, {'off': '0x4f', 'bytes': '3bf0', 'mn': 'cmp', 'ops': 'esi, eax'}, {'off': '0x51', 'bytes': '7605', 'mn': 'jbe', 'ops': '0x6f1654b8'}, {'off': '0x53', 'bytes': '89750c', 'mn': 'mov', 'ops': 'dword ptr [ebp + 0xc], esi'}, {'off': '0x56', 'bytes': 'eb0a', 'mn': 'jmp', 'ops': '0x6f1654c2', 'target': '0x6f1654c2', 'in_extent': True}, {'off': '0x58', 'bytes': '3bca', 'mn': 'cmp', 'ops': 'ecx, edx'}, {'off': '0x5a', 'bytes': '8bc2', 'mn': 'mov', 'ops': 'eax, edx'}, {'off': '0x5c', 'bytes': '0f47c1', 'mn': 'cmova', 'ops': 'eax, ecx'}, {'off': '0x5f', 'bytes': '89450c', 'mn': 'mov', 'ops': 'dword ptr [ebp + 0xc], eax'}, {'off': '0x62', 'bytes': '33f6', 'mn': 'xor', 'ops': 'esi, esi'}, {'off': '0x64', 'bytes': 'c745fc00000000', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], 0'}, {'off': '0x6b', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x6d', 'bytes': '8d830c020000', 'mn': 'lea', 'ops': 'eax, [ebx + 0x20c]'}, {'off': '0x73', 'bytes': '0f45f0', 'mn': 'cmovne', 'ops': 'esi, eax'}, {'off': '0x76', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0x78', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x7a', 'bytes': '8d8308010000', 'mn': 'lea', 'ops': 'eax, [ebx + 0x108]'}, {'off': '0x80', 'bytes': '0f45d0', 'mn': 'cmovne', 'ops': 'edx, eax'}, {'off': '0x83', 'bytes': '33c9', 'mn': 'xor', 'ops': 'ecx, ecx'}, {'off': '0x85', 'bytes': '390f', 'mn': 'cmp', 'ops': 'dword ptr [edi], ecx'}, {'off': '0x87', 'bytes': '8d45f4', 'mn': 'lea', 'ops': 'eax, [ebp - 0xc]'}, {'off': '0x8a', 'bytes': '0f45cf', 'mn': 'cmovne', 'ops': 'ecx, edi'}, {'off': '0x8d', 'bytes': '837d0800', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 8], 0'}, {'off': '0x91', 'bytes': '0f4445fc', 'mn': 'cmove', 'ops': 'eax, dword ptr [ebp - 4]'}, {'off': '0x95', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x96', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x97', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0x98', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x99', 'bytes': 'ff750c', 'mn': 'push', 'ops': 'dword ptr [ebp + 0xc]'}, {'off': '0x9c', 'bytes': 'ff1540e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e940]', 'iat_slot': '0x6f94e940', 'iat_name': 'WS2_32.dll!#18'}, {'off': '0xa2', 'bytes': '83f8ff', 'mn': 'cmp', 'ops': 'eax, -1'}, {'off': '0xa5', 'bytes': '750b', 'mn': 'jne', 'ops': '0x6f165512'}, {'off': '0xa7', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0xa8', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0xa9', 'bytes': '33c0', 'mn': 'xor', 'ops': 'eax, eax'}, {'off': '0xab', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0xac', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0xae', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xaf', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}, {'off': '0xb2', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0xb4', 'bytes': '747a', 'mn': 'je', 'ops': '0x6f165590'}, {'off': '0xb6', 'bytes': '33c0', 'mn': 'xor', 'ops': 'eax, eax'}, {'off': '0xb8', 'bytes': 'be02000000', 'mn': 'mov', 'ops': 'esi, 2'}, {'off': '0xbd', 'bytes': '894508', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], eax'}, {'off': '0xc0', 'bytes': '89750c', 'mn': 'mov', 'ops': 'dword ptr [ebp + 0xc], esi'}, {'off': '0xc3', 'bytes': '833f00', 'mn': 'cmp', 'ops': 'dword ptr [edi], 0'}, {'off': '0xc6', 'bytes': '7650', 'mn': 'jbe', 'ops': '0x6f165578'}, {'off': '0xc8', 'bytes': 'ff0f', 'mn': 'dec', 'ops': 'dword ptr [edi]'}, {'off': '0xca', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0xcc', 'bytes': '03c6', 'mn': 'add', 'ops': 'eax, esi'}, {'off': '0xce', 'bytes': '8b1483', 'mn': 'mov', 'ops': 'edx, dword ptr [ebx + eax*4]'}, {'off': '0xd1', 'bytes': '8b8334030000', 'mn': 'mov', 'ops': 'eax, dword ptr [ebx + 0x334]'}, {'off': '0xd7', 'bytes': '83f8ff', 'mn': 'cmp', 'ops': 'eax, -1'}, {'off': '0xda', 'bytes': '7426', 'mn': 'je', 'ops': '0x6f165562'}, {'off': '0xdc', 'bytes': '23c2', 'mn': 'and', 'ops': 'eax, edx'}, {'off': '0xde', 'bytes': '8d0c40', 'mn': 'lea', 'ops': 'ecx, [eax + eax*2]'}, {'off': '0xe1', 'bytes': '8b832c030000', 'mn': 'mov', 'ops': 'eax, dword ptr [ebx + 0x32c]'}, {'off': '0xe7', 'bytes': '8d3488', 'mn': 'lea', 'ops': 'esi, [eax + ecx*4]'}, {'off': '0xea', 'bytes': '8b4608', 'mn': 'mov', 'ops': 'eax, dword ptr [esi + 8]'}, {'off': '0xed', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0xef', 'bytes': '7e0e', 'mn': 'jle', 'ops': '0x6f16555f'}, {'off': '0xf1', 'bytes': '3910', 'mn': 'cmp', 'ops': 'dword ptr [eax], edx'}, {'off': '0xf3', 'bytes': '7449', 'mn': 'je', 'ops': '0x6f16559e'}, {'off': '0xf5', 'bytes': '8b0e', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi]'}, {'off': '0xf7', 'bytes': '8b440104', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx + eax + 4]'}, {'off': '0xfb', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0xfd', 'bytes': '7ff2', 'mn': 'jg', 'ops': '0x6f165551'}, {'off': '0xff', 'bytes': '8b750c', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 0xc]'}, {'off': '0x102', 'bytes': '33c0', 'mn': 'xor', 'ops': 'eax, eax'}, {'off': '0x104', 'bytes': '8b4818', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 0x18]'}, {'off': '0x107', 'bytes': 'ff7508', 'mn': 'push', 'ops': 'dword ptr [ebp + 8]'}, {'off': '0x10a', 'bytes': 'ff33', 'mn': 'push', 'ops': 'dword ptr [ebx]'}, {'off': '0x10c', 'bytes': '8b01', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx]'}, {'off': '0x10e', 'bytes': 'ff10', 'mn': 'call', 'ops': 'dword ptr [eax]'}, {'off': '0x110', 'bytes': '833f00', 'mn': 'cmp', 'ops': 'dword ptr [edi], 0'}, {'off': '0x113', 'bytes': '77b3', 'mn': 'ja', 'ops': '0x6f165528'}, {'off': '0x115', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x118', 'bytes': '83c641', 'mn': 'add', 'ops': 'esi, 0x41'}, {'off': '0x11b', 'bytes': '40', 'mn': 'inc', 'ops': 'eax'}, {'off': '0x11c', 'bytes': '81c704010000', 'mn': 'add', 'ops': 'edi, 0x104'}, {'off': '0x122', 'bytes': '894508', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], eax'}, {'off': '0x125', 'bytes': '89750c', 'mn': 'mov', 'ops': 'dword ptr [ebp + 0xc], esi'}, {'off': '0x128', 'bytes': '81fec5000000', 'mn': 'cmp', 'ops': 'esi, 0xc5'}, {'off': '0x12e', 'bytes': '7293', 'mn': 'jb', 'ops': '0x6f165523'}, {'off': '0x130', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x131', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x132', 'bytes': 'b801000000', 'mn': 'mov', 'ops': 'eax, 1'}, {'off': '0x137', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x138', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x13a', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x13b', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}, {'off': '0x13e', 'bytes': '8b750c', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 0xc]'}, {'off': '0x141', 'bytes': 'ebc1', 'mn': 'jmp', 'ops': '0x6f165564', 'target': '0x6f165564', 'in_extent': True}], 'FOCUS_CENSUS': {'e8': ['0x6f15e5e7', '0x6f162be1', '0x6f1660dd', '0x6f167244'], 'e9': [], 'dw': []}, 'STATIONS': [{'site': '0x6f15e5e7', 'win': {'before_hex': 'ff740e536a648d8d9cfcffff', 'after_hex': 'c645fc008b8d', 'before_at': '0x6f15e5db'}, 'host_cand': {'cand_start': '0x6f15df3d', 'wall': 3, 'head8': 'cccccc558bec6aff', 'back_dist': 1706}}, {'site': '0x6f162be1', 'win': {'before_hex': '5368e80300008d8d9cfcffff', 'after_hex': '833d3035be6f', 'before_at': '0x6f162bd5'}, 'host_cand': {'cand_start': '0x6f162a4a', 'wall': 6, 'head8': 'cccccccccccc558b', 'back_dist': 407}}, {'site': '0x6f1660dd', 'win': {'before_hex': 'fcffff8d8d9cfcffff506a64', 'after_hex': 'c645fc008b8d', 'before_at': '0x6f1660d1'}, 'host_cand': {'cand_start': '0x6f165d35', 'wall': 11, 'head8': 'cccccccccccccccc', 'back_dist': 936}}, {'site': '0x6f167244', 'win': {'before_hex': '6feb0e566a648d8d9cfcffff', 'after_hex': 'c645fc008b8d', 'before_at': '0x6f167238'}, 'host_cand': {'cand_start': '0x6f166fd2', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 626}}], 'FF15': [{'off': '0x9c', 'bytes': 'ff1540e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e940]', 'iat_slot': '0x6f94e940', 'iat_name': 'WS2_32.dll!#18'}], 'INDIRECT': [{'off': '0x10e', 'bytes': 'ff10', 'mn': 'call', 'ops': 'dword ptr [eax]'}], 'CAND_CENSUS': {'0x6f165370': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f165390': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f1653b0': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f1653d0': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f165400': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f165430': {'e8': [], 'e9': [], 'dw': [], 'ctx': {}}, '0x6f1655b0': {'e8': [], 'e9': [], 'dw': ['0x6f963804', '0x6f963838', '0x6f96386c'], 'ctx': {'0x6f963804': {'minus5': ['0x6f1657a0', '0x6f165b70', '0x6f165c40', '0x6f165bb0', '0x6fa7352c'], 'plus5': ['0x6f161d70', '0x6f15db20', '0x6f771134', '0x6f15d3a0', '0x6f1611c0']}, '0x6f963838': {'minus5': ['0x6f15f5a0', '0x6f15edf0', '0x6f771134', '0x6f771134', '0x6fa7357c'], 'plus5': ['0x6f161d70', '0x6f15db20', '0x6f15ee40', '0x6f15d4e0', '0x6f1611c0']}, '0x6f96386c': {'minus5': ['0x6f15f5a0', '0x6f15edf0', '0x6f166300', '0x6f1661d0', '0x6fa735d0'], 'plus5': ['0x6f161d70', '0x6f15db20', '0x6f15ef10', '0x6f15d860', '0x6f1611c0']}}}, '0x6f1655c0': {'e8': [], 'e9': [], 'dw': ['0x6f963a0c'], 'ctx': {'0x6f963a0c': {'minus5': ['0x6f15dbb0', '0x6f15d920', '0x6f1606a0', '0x6f15f3b0', '0x6fa738b4'], 'plus5': ['0x6f161d80', '0x6f15db30', '0x6f15d3d0', '0x6f160620', '0x6f15f2b0']}}}, '0x6f1655d0': {'e8': [], 'e9': [], 'dw': ['0x6f963918'], 'ctx': {'0x6f963918': {'minus5': ['0x6f165c50', '0x6f165bc0', '0x6f771134', '0x6f771134', '0x6fa736cc'], 'plus5': ['0x6f161dd0', '0x6f15db40', '0x6f15ef50', '0x6f15d510', '0x6f1611d0']}}}, '0x6f1655e0': {'e8': [], 'e9': [], 'dw': ['0x6f9637c4'], 'ctx': {'0x6f9637c4': {'minus5': ['0x6f771134', '0x6f165b70', '0x6f165c40', '0x6f165bb0', '0x6fa734d8'], 'plus5': ['0x6f161d90', '0x6f15db50', '0x6f15ee90', '0x6f15d540', '0x6f1611e0']}}}, '0x6f1655f0': {'e8': [], 'e9': [], 'dw': ['0x6f9639d4'], 'ctx': {'0x6f9639d4': {'minus5': ['0x6f771134', '0x6f15d660', '0x6f771134', '0x6f771134', '0x6fa73814'], 'plus5': ['0x6f161dc0', '0x6f15db60', '0x6f15d570', '0x6f160660', '0x6f15f2c0']}}}, '0x6f165460': {'e8': ['0x6f15e5e7', '0x6f162be1', '0x6f1660dd', '0x6f167244'], 'e9': [], 'dw': [], 'ctx': {}}}, 'JO': {'B': {'start': '0x6f165700', 'end': '0x6f165793', 'size': 147, 'insns_n': 43, 'form': 'ret8_cc', 'sha256': '6ded414c8a79563e34bc09f9c0faa11cd373b5be46a3f74c32562f6da071093e', 'pre_cc': 0, 'prev_tail3': 'c20800', 'post_cc': 13, 'next_head8': '558bec837d0c0056', 'head8': '558bec81ece00500', 'head16': '558bec81ece0050000a174a7b66f33c5'}, 'V7A0': {'start': '0x6f1657a0', 'end': '0x6f1657f1', 'size': 81, 'insns_n': 31, 'form': 'ret8_cc', 'sha256': '06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31', 'pre_cc': 13, 'prev_tail3': 'c20800', 'post_cc': 15, 'next_head8': '558bec51568bf157', 'head8': '558bec837d0c0056', 'head16': '558bec837d0c00568bf174408b466057'}, 'B800': {'start': '0x6f165800', 'end': '0x6f1658ae', 'size': 174, 'insns_n': 77, 'form': 'ret8_cc', 'sha256': '9cfc2ef9c2255193fd1a251708940a3ed1d1c5d463bf0588a0369aa5e71d0470', 'pre_cc': 15, 'prev_tail3': 'c20800', 'post_cc': 2, 'next_head8': '558bec8b4514538b', 'head8': '558bec51568bf157', 'head16': '558bec51568bf1578d7e4457ff1580e2'}, 'B920': {'start': '0x6f15f920', 'end': '0x6f15f953', 'size': 51, 'insns_n': 16, 'form': 'ret4_cc', 'sha256': '536f875db489d55ed3e2f920cfb216bf61e32cb6679a1b429ba0cfb67450c70f', 'pre_cc': 3, 'prev_tail3': 'c20400', 'post_cc': 13, 'next_head8': '0fb64110c3cccccc', 'head8': '558bec837904ff8b', 'head16': '558bec837904ff8b45087417f30f6f41'}, 'STUB_B70': {'start': '0x6f165b70', 'size': 3, 'bytes': 'c20400', 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99'}, 'STUB_BB0': {'start': '0x6f165bb0', 'size': 3, 'bytes': 'c20400', 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99'}, 'STUB_C40': {'start': '0x6f165c40', 'size': 5, 'bytes': '33c0c20400', 'sha256': '5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855'}}, 'SW': {'0x6f9637d0': '0x6f15ee90', '0x6f9637d4': '0x6f15d540', '0x6f9637d8': '0x6f1611e0', '0x6f9637dc': '0x6f160080', '0x6f9637e0': '0x6f15f850', '0x6f9637e4': '0x6f15f670', '0x6f9637e8': '0x6f15edd0', '0x6f9637ec': '0x6f161df0', '0x6f9637f0': '0x6f1657a0', '0x6f9637f4': '0x6f165b70', '0x6f9637f8': '0x6f165c40', '0x6f9637fc': '0x6f165bb0', '0x6f963800': '0x6fa7352c', '0x6f963804': '0x6f1655b0', '0x6f963808': '0x6f161d70', '0x6f96380c': '0x6f15db20'}, 'TB': {'0x6f9638fc': {'minus5': ['0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30'], 'plus5': ['0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f771134', '0x6f771134']}, '0x6f963944': {'minus5': ['0x6f160040', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30'], 'plus5': ['0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166370', '0x6f166220']}, '0x6f96398c': {'minus5': ['0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30'], 'plus5': ['0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166450', '0x6f1662f0']}}, 'SD': {'0x6f9637b4': '0x6f165b70', '0x6f9637b8': '0x6f165c40', '0x6f9637bc': '0x6f165bb0', '0x6f9637f4': '0x6f165b70', '0x6f9637f8': '0x6f165c40', '0x6f9637fc': '0x6f165bb0'}, 'W32_18': 'select', 'J_A': {'start': '0x6f165660', 'end': '0x6f165700', 'size': 160, 'form': 'ret8_cc', 'sha256': 'f9992fb62e59e8fb54ce0fe14ab70f5d4beb4e9c56f27ed862af1635bc4d8ba1', 'pre3': 'cccccc', 'insns_n': 61}, 'J_B': {'start': '0x6f165700', 'end': '0x6f165793', 'size': 147, 'form': 'ret8_cc', 'sha256': '6ded414c8a79563e34bc09f9c0faa11cd373b5be46a3f74c32562f6da071093e', 'pre3': 'c20800', 'ccwall': 13, 'next3': '558bec', 'next_body': '0x6f1657a0', 'insns_n': 43}, 'J_920': {'start': '0x6f15f920', 'end': '0x6f15f953', 'size': 51, 'form': 'ret4_cc', 'sha256': '536f875db489d55ed3e2f920cfb216bf61e32cb6679a1b429ba0cfb67450c70f', 'insns_n': 16}, 'J_V7A0': {'start': '0x6f1657a0', 'end': '0x6f1657f1', 'size': 81, 'form': 'ret8_cc', 'sha256': '06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31', 'insns_n': 31, 'head7': '558bec837d0c00', 'epi_va': '0x6f1657ec', 'epi_bytes': '5e5dc20800', 'pre_cc_from': '0x6f165793', 'pre_cc_n': 13, 'post_cc_n': 15, 'next_body_cand': '0x6f165800', 'next_body_head8': '558bec51568bf157', 'b_head7': '558bec81ece005', 'seq': '6f1657a0|55|push|ebp\n6f1657a1|8bec|mov|ebp, esp\n6f1657a3|837d0c00|cmp|dword ptr [ebp + 0xc], 0\n6f1657a7|56|push|esi\n6f1657a8|8bf1|mov|esi, ecx\n6f1657aa|7440|je|0x6f1657ec\n6f1657ac|8b4660|mov|eax, dword ptr [esi + 0x60]\n6f1657af|57|push|edi\n6f1657b0|83c028|add|eax, 0x28\n6f1657b3|50|push|eax\n6f1657b4|ff1580e2946f|call|dword ptr [0x6f94e280]\n6f1657ba|8b7e68|mov|edi, dword ptr [esi + 0x68]\n6f1657bd|85ff|test|edi, edi\n6f1657bf|740d|je|0x6f1657ce\n6f1657c1|ff750c|push|dword ptr [ebp + 0xc]\n6f1657c4|8bcf|mov|ecx, edi\n6f1657c6|ff7508|push|dword ptr [ebp + 8]\n6f1657c9|e872adffff|call|0x6f160540\n6f1657ce|8b4660|mov|eax, dword ptr [esi + 0x60]\n6f1657d1|83c028|add|eax, 0x28\n6f1657d4|50|push|eax\n6f1657d5|ff1584e2946f|call|dword ptr [0x6f94e284]\n6f1657db|85ff|test|edi, edi\n6f1657dd|5f|pop|edi\n6f1657de|740c|je|0x6f1657ec\n6f1657e0|8b4660|mov|eax, dword ptr [esi + 0x60]\n6f1657e3|ff7024|push|dword ptr [eax + 0x24]\n6f1657e6|ff1558e1946f|call|dword ptr [0x6f94e158]\n6f1657ec|5e|pop|esi\n6f1657ed|5d|pop|ebp\n6f1657ee|c20800|ret|8'}, 'J_800': {'start': '0x6f165800', 'end': '0x6f1658ae', 'size': 174, 'form': 'ret8_cc', 'sha256': '9cfc2ef9c2255193fd1a251708940a3ed1d1c5d463bf0588a0369aa5e71d0470', 'insns_n': 77, 'head8': '558bec51568bf157', 'prev_tail3': 'c20800', 'pre_cc_n': 15, 'post_cc_n': 2, 'next_cand': '0x6f1658b0', 'next_head8': '558bec8b4514538b', 'epi_fast_va': '0x6f165821', 'epi_fast_bytes': '5f5e8be55dc20800', 'send_site': '0x6f165849', 'send_slot': '0x6f94e944', 'werr_site': '0x6f165863', 'werr_slot': '0x6f94e968', 'werr_code': '0x2733', 'enter_site': '0x6f16580c', 'leave_fast_site': '0x6f16581b', 'leave_main_site': '0x6f165878', 'c2d00_site': '0x6f16588e', 'c2d00': '0x6f162d00', 'vt24_site': '0x6f165874', 'vt3c_site': '0x6f1658a2', 'seq': '6f165800|55|push|ebp\n6f165801|8bec|mov|ebp, esp\n6f165803|51|push|ecx\n6f165804|56|push|esi\n6f165805|8bf1|mov|esi, ecx\n6f165807|57|push|edi\n6f165808|8d7e44|lea|edi, [esi + 0x44]\n6f16580b|57|push|edi\n6f16580c|ff1580e2946f|call|dword ptr [0x6f94e280]\n6f165812|8b4e04|mov|ecx, dword ptr [esi + 4]\n6f165815|83f9ff|cmp|ecx, -1\n6f165818|750f|jne|0x6f165829\n6f16581a|57|push|edi\n6f16581b|ff1584e2946f|call|dword ptr [0x6f94e284]\n6f165821|5f|pop|edi\n6f165822|5e|pop|esi\n6f165823|8be5|mov|esp, ebp\n6f165825|5d|pop|ebp\n6f165826|c20800|ret|8\n6f165829|8b4670|mov|eax, dword ptr [esi + 0x70]\n6f16582c|33d2|xor|edx, edx\n6f16582e|85c0|test|eax, eax\n6f165830|53|push|ebx\n6f165831|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]\n6f165834|0f4ec2|cmovle|eax, edx\n6f165837|85c0|test|eax, eax\n6f165839|0f95c2|setne|dl\n6f16583c|8955fc|mov|dword ptr [ebp - 4], edx\n6f16583f|85d2|test|edx, edx\n6f165841|7544|jne|0x6f165887\n6f165843|52|push|edx\n6f165844|53|push|ebx\n6f165845|ff7508|push|dword ptr [ebp + 8]\n6f165848|51|push|ecx\n6f165849|ff1544e9946f|call|dword ptr [0x6f94e944]\n6f16584f|8bc8|mov|ecx, eax\n6f165851|83f9ff|cmp|ecx, -1\n6f165854|740d|je|0x6f165863\n6f165856|3bcb|cmp|ecx, ebx\n6f165858|7d1d|jge|0x6f165877\n6f16585a|8b4508|mov|eax, dword ptr [ebp + 8]\n6f16585d|03c1|add|eax, ecx\n6f16585f|2bd9|sub|ebx, ecx\n6f165861|eb27|jmp|0x6f16588a\n6f165863|ff1568e9946f|call|dword ptr [0x6f94e968]\n6f165869|3d33270000|cmp|eax, 0x2733\n6f16586e|7417|je|0x6f165887\n6f165870|8b06|mov|eax, dword ptr [esi]\n6f165872|8bce|mov|ecx, esi\n6f165874|ff5024|call|dword ptr [eax + 0x24]\n6f165877|57|push|edi\n6f165878|ff1584e2946f|call|dword ptr [0x6f94e284]\n6f16587e|5b|pop|ebx\n6f16587f|5f|pop|edi\n6f165880|5e|pop|esi\n6f165881|8be5|mov|esp, ebp\n6f165883|5d|pop|ebp\n6f165884|c20800|ret|8\n6f165887|8b4508|mov|eax, dword ptr [ebp + 8]\n6f16588a|53|push|ebx\n6f16588b|50|push|eax\n6f16588c|8bce|mov|ecx, esi\n6f16588e|e86dd4ffff|call|0x6f162d00\n6f165893|837dfc00|cmp|dword ptr [ebp - 4], 0\n6f165897|75de|jne|0x6f165877\n6f165899|85c0|test|eax, eax\n6f16589b|74da|je|0x6f165877\n6f16589d|8b16|mov|edx, dword ptr [esi]\n6f16589f|8bce|mov|ecx, esi\n6f1658a1|50|push|eax\n6f1658a2|ff523c|call|dword ptr [edx + 0x3c]\n6f1658a5|5b|pop|ebx\n6f1658a6|5f|pop|edi\n6f1658a7|5e|pop|esi\n6f1658a8|8be5|mov|esp, ebp\n6f1658aa|5d|pop|ebp\n6f1658ab|c20800|ret|8'}, 'J_B70': {'start': '0x6f165b70', 'end': '0x6f165b73', 'size': 3, 'form': 'ret4_cc', 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99', 'insns_n': 1, 'prev_tail3': 'c20400', 'pre_cc_n': 10, 'post_cc_n': 13, 'next_cand': '0x6f165b80', 'next_head8': '558bec33c0394508', 'seq': '6f165b70|c20400|ret|4'}, 'J_BB0': {'start': '0x6f165bb0', 'end': '0x6f165bb3', 'size': 3, 'form': 'ret4_cc', 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99', 'insns_n': 1, 'prev_tail3': 'c20400', 'pre_cc_n': 11, 'post_cc_n': 13, 'next_cand': '0x6f165bc0', 'next_head8': '558bec8b45086a04', 'seq': '6f165bb0|c20400|ret|4'}, 'J_C40': {'start': '0x6f165c40', 'end': '0x6f165c45', 'size': 5, 'form': 'ret4_cc', 'sha256': '5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855', 'insns_n': 2, 'prev_tail3': 'c20400', 'pre_cc_n': 13, 'post_cc_n': 11, 'next_cand': '0x6f165c50', 'next_head8': '558bec56578b7d08', 'seq': '6f165c40|33c0|xor|eax, eax\n6f165c42|c20400|ret|4'}, 'J_SLOT_WIN': {'0x6f9637d0': '0x6f15ee90:.text', '0x6f9637d4': '0x6f15d540:.text', '0x6f9637d8': '0x6f1611e0:.text', '0x6f9637dc': '0x6f160080:.text', '0x6f9637e0': '0x6f15f850:.text', '0x6f9637e4': '0x6f15f670:.text', '0x6f9637e8': '0x6f15edd0:.text', '0x6f9637ec': '0x6f161df0:.text', '0x6f9637f0': '0x6f1657a0:.text', '0x6f9637f4': '0x6f165b70:.text', '0x6f9637f8': '0x6f165c40:.text', '0x6f9637fc': '0x6f165bb0:.text', '0x6f963800': '0x6fa7352c:.rdata', '0x6f963804': '0x6f1655b0:.text', '0x6f963808': '0x6f161d70:.text', '0x6f96380c': '0x6f15db20:.text'}, 'J_SLOT_ROWS': {'0x6f9638f8': ['0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0'], '0x6f963940': ['0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0'], '0x6f963988': ['0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0']}, 'J_STUB_DUO': {'0x6f9637b4': '0x6f165b70', '0x6f9637b8': '0x6f165c40', '0x6f9637bc': '0x6f165bb0'}, 'J_W32': {'#17': 'recvfrom', '#19': 'send', '#111': 'WSAGetLastError', '#1': 'accept', '#3': 'closesocket', '#6': 'getsockname'}, 'J_IAT_KNOWN': {'0x6f94e280': 'KERNEL32.dll!EnterCriticalSection', '0x6f94e284': 'KERNEL32.dll!LeaveCriticalSection'}, 'J_IAT_266': {'0x6f94e280': 'KERNEL32.dll!EnterCriticalSection', '0x6f94e284': 'KERNEL32.dll!LeaveCriticalSection', '0x6f94e158': 'KERNEL32.dll!SetEvent'}, 'ST723': {'site': '0x6f165723', 'off_in_B': '0x23', 'before_hex': '568bf175668d8528faffff50', 'after_hex': '8d8520faffffc78520faffff'}}

    # ---- J0 基线 ----
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 == 在档基线")
    check(sha == PIN["BASE"]["sha256"], "Game.dll sha256 == PIN.BASE")

    # ---- B0 带 Front/Tail 边界 ----
    F = PIN["FRONT"]
    lo = int(F["lo"], 16)
    hi = int(F["hi"], 16)
    check("%02x" % data[va2off(secs, lo)] == F["byte_at_lo"] == "55", "带 lo 首字节 55（序言直落）")
    check(cc_run_back(lo) == F["back_cc"] == 1, "带 lo back_cc=1")
    check(rb(lo - 6, 6).hex() == F["prev_tail6"] == "e55dc20400cc", "带 lo prev_tail6")
    check(cc_run_back(hi) == F["tail_cc_at_hi"] == 11, "带 hi pre cc 墙 11B")
    check(rb(hi - 3, 3).hex() == F["prev_tail3_at_hi"] == "cccccc", "带 hi prev_tail3 cccccc")

    # ---- L1..L19 canonical 布局 19 件逐件恒等 ----
    live_layout = {}
    va = lo
    while va < hi:
        p, _, _ = pin_canon(va)
        live_layout[p["start"]] = p
        nxt = int(p["end"], 16) + p["post_cc"]
        if nxt <= va:
            break
        va = nxt
    check(len(live_layout) == len(PIN["LAYOUT"]) == 19, "canonical extent 计数 19")
    for row in PIN["LAYOUT"]:
        lp = live_layout.get(row["start"])
        ok = lp is not None and all(lp[k] == row[k] for k in
                                    ("end", "size", "insns_n", "form",
                                     "pre_cc", "post_cc"))
        ok = ok and lp["sha256"][:8] == row["sha8"]
        check(ok, "layout %s 逐字段恒等" % row["start"])

    # ---- FAM 族归并（12 件候选体谱系） ----
    fams = {}
    for p in live_layout.values():
        fams.setdefault((p["size"], p["insns_n"], p["sha256"]), []).append(p["start"])
    exp_fams = {}
    for f in PIN["FAMS"]:
        exp_fams.setdefault((f["size"], f["insns_n"], f["sha256"]), []).extend(f["starts"])
    check(fams == exp_fams, "族归并分组恒等（size/insns/sha）")
    fam37 = [f for f in PIN["FAMS"] if f["size"] == 37 and f["count"] == 3]
    fam3 = [f for f in PIN["FAMS"] if f["size"] == 3 and f["count"] == 5]
    check(len(fam37) == 1 and fam37[0]["count"] == 3, "37B 同 sha 族 x3")
    check(len(fam3) == 1 and fam3[0]["count"] == 5, "3B 同 sha stub 族 x5")
    fam29_same = [f for f in PIN["FAMS"] if f["size"] == 29 and f["count"] == 2]
    fam29_var = [f for f in PIN["FAMS"] if f["size"] == 29 and f["count"] == 1]
    check(len(fam29_same) == 1 and len(fam29_var) == 1, "29B 族＝2 同 sha＋1 变体（如实归并）")
    # 12 件候选体清单恒等
    cands12 = sorted(["0x%08x" % v for v in (0x6F165370, 0x6F165390, 0x6F1653B0,
                                             0x6F1653D0, 0x6F165400, 0x6F165430,
                                             0x6F1655B0, 0x6F1655C0, 0x6F1655D0,
                                             0x6F1655E0, 0x6F1655F0, 0x6F165460)])
    check(set(live_layout.keys()) >= set(cands12), "12 件候选体全在 canonical 布局")

    # ---- 族 SEQ（小族逐句） ----
    check(decode_rows(0x6F165370, 29) == PIN["SEQ29"], "29B SEQ 370 五条恒等")
    check(decode_rows(0x6F1653B0, 29) == PIN["SEQ29_B0"], "29B 变体 SEQ 3b0 五条恒等")
    check(decode_rows(0x6F1653D0, 37) == PIN["SEQ37"], "37B SEQ 3d0 十九条恒等")
    check(decode_rows(0x6F1655B0, 3) == PIN["SEQ3"], "3B stub SEQ c20800 恒等")
    check(rb(0x6F165390, 29) == rb(0x6F165370, 29), "29B 390 字节恒等 370")
    for s in (0x6F1655C0, 0x6F1655D0, 0x6F1655E0, 0x6F1655F0):
        check(rb(s, 3) == rb(0x6F1655B0, 3), "stub %s 字节恒等 5b0" % ("0x%08x" % s))
    for s in (0x6F165400, 0x6F165430):
        check(rb(s, 37) == rb(0x6F1653D0, 37), "37B %s 字节恒等 3d0" % ("0x%08x" % s))

    # ---- FOCUS 0x6f165460 323B/120 条 cc_wall 未闭合体 ----
    IATS = import_slots()
    fp, finsns, fsubs = pin_canon(0x6F165460)
    PF = PIN["FOCUS"]
    check(fp == PF, "focus extent PIN 逐字段恒等（323B/120/cc_wall/sha/边界）")
    live_subs = [{"off": s["off"], "va": s["va"], "form": s["form"],
                  "next_head8": s["next_head8"]} for s in fsubs]
    check(live_subs == PIN["FOCUS_SUBS"], "focus 两处 ret8_nocc 子界恒等")
    f_end = int(PF["end"], 16)
    seq_live = []
    for off, bhx, mn, ops in finsns:
        row = {"off": "0x%x" % off, "bytes": bhx, "mn": mn, "ops": ops}
        if bhx.startswith("ff15"):
            slot = int.from_bytes(bytes.fromhex(bhx[4:]), "little")
            row["iat_slot"] = "0x%08x" % slot
            row["iat_name"] = IATS.get("0x%08x" % slot)
        if mn in ("call", "jmp") and ops.startswith("0x"):
            tgt = int(ops, 16)
            row["target"] = "0x%08x" % tgt
            row["in_extent"] = 0x6F165460 <= tgt < f_end
        seq_live.append(row)
    check(seq_live == PIN["FOCUS_SEQ"], "focus 全 120 条 SEQ 逐条恒等")

    # ---- FOCUS census 三通道＋站窗＋宿主候选 ----
    fc = census(0x6F165460)
    enrich_dw(fc["dw"])
    PC = PIN["FOCUS_CENSUS"]
    check(fc["e8"] == PC["e8"] and len(PC["e8"]) == 4, "focus E8 恰 4 站恒等")
    check(fc["e9"] == PC["e9"] == [], "focus E9 全零")
    check([d.get("va") for d in fc["dw"]] == PC["dw"] == [], "focus dw 全零")
    for st in PIN["STATIONS"]:
        site = int(st["site"], 16)
        w = station_window(site)
        hc = host_candidate(site)
        check(w == st["win"], "站窗 %s before/after 逐位恒等" % st["site"])
        check(hc == st["host_cand"], "宿主候选 %s 恒等（候选非定谳）" % st["site"])

    # ---- FOCUS IAT 槽谱＋间接通道 ----
    ff15 = [row for row in seq_live if "iat_slot" in row]
    indirect = [{"off": row["off"], "bytes": row["bytes"], "mn": row["mn"], "ops": row["ops"]}
                for row in seq_live
                if row["mn"] == "call" and "iat_slot" not in row
                and not row["ops"].startswith("0x")]
    check(ff15 == PIN["FF15"] and len(ff15) == 1, "ff15 恰 1 槽恒等")
    check(ff15[0]["iat_slot"] == "0x6f94e940", "IAT 槽 0x6f94e940")
    check(ff15[0]["iat_name"] == "WS2_32.dll!#18", "IAT 名 WS2_32.dll!#18")
    W32 = ws2_32_ordinal_names()
    check(W32.get(18) == PIN["W32_18"] == "select", "ws2_32 #18=select（SysWOW64 导出表机读）")
    for k, v in PIN["J_W32"].items():
        n = int(k[1:])
        check(W32.get(n) == v, "ws2_32 %s=%s join 恒等" % (k, v))
    check(indirect == PIN["INDIRECT"] and len(indirect) == 1, "间接 call 恰 1（call [eax]）")

    # ---- 十二件 census（全表） ----
    for k, exp in PIN["CAND_CENSUS"].items():
        s = int(k, 16)
        cc = census(s)
        enrich_dw(cc["dw"])
        got = {"e8": cc["e8"], "e9": cc["e9"], "dw": [d.get("va") for d in cc["dw"]],
               "ctx": {d["va"]: d.get("ctx_slots") for d in cc["dw"] if d.get("va")}}
        check(got == exp, "census %s 三通道＋槽邻域恒等" % k)

    # ---- join live 复验 ----
    # A/B 固定 extent（R265 既钉·紧邻带固定界对拍）
    JA, JB = PIN["J_A"], PIN["J_B"]
    ablob = rb(int(JA["start"], 16), JA["size"])
    check(hashlib.sha256(ablob).hexdigest() == JA["sha256"], "R265 A sha live 恒等")
    check(len(list(md.disasm(ablob, int(JA["start"], 16)))) == JA["insns_n"], "R265 A 61 条 live")
    check(ablob[-3:].hex() == "c20800", "R265 A 尾 ret 8")
    check(rb(int(JA["start"], 16) - 3, 3).hex() == JA["pre3"], "R265 A pre3")
    check(rb(int(JA["end"], 16), 3).hex() == "558bec", "R265 A 紧邻 B 序言")
    bblob = rb(int(JB["start"], 16), JB["size"])
    check(hashlib.sha256(bblob).hexdigest() == JB["sha256"], "R265 B sha live 恒等")
    check(len(list(md.disasm(bblob, int(JB["start"], 16)))) == JB["insns_n"], "R265 B 43 条 live")
    check(rb(int(JB["start"], 16) - 3, 3).hex() == JB["pre3"] == "c20800", "R265 B pre3=c20800")
    check(cc_run_fwd(int(JB["end"], 16)) == JB["ccwall"] == 13, "R265 B 尾后 cc13")
    check(rb(int(JB["end"], 16) + 13, 3).hex() == JB["next3"] == "558bec", "R265 B 次体序言")
    # walk 四重（V7A0/B800/B920）
    for tag, jk in (("V7A0", "J_V7A0"), ("B800", "J_800"), ("B920", "J_920")):
        j = PIN[jk]
        p, _, _ = pin_canon(int(j["start"], 16))
        same = all(p[k] == j.get(k) for k in ("end", "size", "insns_n", "form", "sha256"))
        check(same, "join %s walk 四重恒等" % tag)
    # stub 三件（R268 既钉）
    for tag, jk, sz in (("b70", "J_B70", 3), ("bb0", "J_BB0", 3), ("c40", "J_C40", 5)):
        j = PIN[jk]
        blob = rb(int(j["start"], 16), sz)
        check(hashlib.sha256(blob).hexdigest() == j["sha256"], "join stub %s sha 恒等" % tag)
    # R266 槽窗 16 槽
    sw_live = {}
    for k in PIN["J_SLOT_WIN"]:
        v = int(k, 16)
        sw_live[k] = "%s:%s" % ("0x%08x" % r32(v), sec_of(r32(v)))
    check(sw_live == PIN["J_SLOT_WIN"], "R266 槽窗 16 槽读回恒等")
    check({k: int(v.split(":")[0], 16) for k, v in PIN["J_SLOT_WIN"].items()} ==
          {k: int(v, 16) for k, v in PIN["SW"].items()}, "R266 槽窗与本窗机读互证")
    # R268 三表 5 槽行（键=行首槽）
    for k, row in PIN["J_SLOT_ROWS"].items():
        base_v = int(k, 16)
        live_row = ["0x%08x" % r32(base_v + 4 * i) for i in range(5)]
        check(live_row == row, "R268 三表行 %s 恒等" % k)
    # R268 stub 双表组
    for k, v in PIN["J_STUB_DUO"].items():
        check("0x%08x" % r32(int(k, 16)) == v, "R268 stub 双表槽 %s 恒等" % k)
    # R264 站窗 join（0x6f165723 before/after）
    st = PIN["ST723"]
    site = int(st["site"], 16)
    check(rb(site - 12, 12).hex() == st["before_hex"], "R264 ST723 before 12B join")
    check(rb(site + 5, 12).hex() == st["after_hex"], "R264 ST723 after 12B join")

    # ---- 摘要 ----
    L = PIN["LAYOUT"]
    f29_same = [f for f in PIN["FAMS"] if f["size"] == 29 and f["count"] == 2][0]["sha256"][:8]
    f29_var = [f for f in PIN["FAMS"] if f["size"] == 29 and f["count"] == 1][0]["sha256"][:8]
    f37 = [f for f in PIN["FAMS"] if f["size"] == 37][0]["sha256"][:8]
    f3 = [f for f in PIN["FAMS"] if f["size"] == 3][0]["sha256"][:8]
    A("R272 探针（RENDER-BAND12-EV·probe_render_band12_ev.py）：R265 沿留移交③主面取证")
    A("＝体带 [0x6f165250,0x6f165660) 12 件候选体逐件 extent＋序言识别＋边界 cc 链机械钉（同构族带归并"
      "如实登记）＋重点 323B cc_wall 未闭合体 0x6f165460（120 条·R264 沿留③谱系）全 SEQ＋census 三通道"
      "＋IAT 槽谱（取证窗·零桥 capstone＋PE 直读·零新 REA job）")
    A("＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band12-ev-r272/"
      "recon2→facts2.json→gen_probe·join 常量自 R265/R266/R268 在档探针 ast 提取），零手抄；"
      "--write 双跑＋--check 复跑同哈希。")
    A("[带] canonical 布局机械钉（规则＝在档 v717 body_walk 同谱：头撞 cc＝cc_wall 停·ret 尾随 cc 闭合停·"
      "ret 无 cc 尾＝紧邻续走记子界）＝带 0x410B 内 canonical extent %d 件：" % len(L))
    A("  带 Front＝0x6f165250 首字节 55（序言直落）·back_cc 恰 1·prev_tail6 e55dc20400cc"
      "（前体尾 ret 8＋cc1 形）；带 Tail＝0x6f165660＝函数A 起点·pre cc 墙 11B（prev_tail3 cccccc）"
      "＝R265 既钉 live join。")
    A("  12 件候选体（R265 沿留③枚举谱系）＝①29B thiscall 四域清零原语 x3 {0x6f165370/390/3b0}"
      "＝[s,s+0x1d) 29B/5 条 ret_cc＝mov [ecx+4],0/+8/+c/+10 四连清零→ret；370/390 同 sha %s…"
      "（字节恒等）·3b0 sha %s…＝唯一差 off 0x18 imm32 0→7（[ecx+0x10]=7 变体·单字节机读差）"
      % (f29_same, f29_var))
    A("  ＝②37B thiscall 双参对齐运算原语 x3 {0x6f1653d0/400/430}＝[s,s+0x25) 37B/19 条 ret8_cc 同 sha "
      + f37 +
      "…＝紧邻 30B 主臂（eax=arg1·div arg2·余!=0→esi=arg2−余·eax=esi+arg1 ret 8）＋7B 零余臂"
      "（eax=arg1 ret 8）合 extent（canonical 紧邻续走形·sub 界 off 0x1e ret8_nocc）；"
      "＝③3B stub x5 {0x6f1655b0–5f0}＝c20800 ret 8 单条·同 sha " + f3 +
      "…·步进恒 0x10·cc13 隔；＝④323B cc_wall 未闭合体 0x6f165460（主面）。"
      "序言识别＝①c741 形无帧 thiscall·② 55/8bec 帧·③ 3B 裸 ret。")
    A("[主面＝0x6f165460 own-body 323B/120 条 cc_wall 未闭合全 SEQ] extent PIN＝"
      "[0x6f165460,0x6f1655a3) 323B/120 条 form cc_wall sha " + PIN["FOCUS"]["sha256"][:12] +
      "…＝pre cc 墙 11B（prev_tail3 c20800＝37B 件尾 ret 8）／post cc 13B→次体 0x6f1655b0 stub"
      "＝未闭合读法承 R264/R265（323B/120 条与在档沿留行逐项恒等·本窗逐位复钉）；内含两处 ret8_nocc"
      " 子界＝{off 0xb2→0x6f165512（next head 85c0747a33c0be02）·off 0x13e→0x6f16559e"
      "（next head 8b750cebc1）}＝三段紧邻续走合 extent（chunk1 调用臂/chunk2 遍历臂/chunk3 共享续块）"
      "＝canonical 规则机械形。")
    A("机械解＝chunk1（off 0x00–0xb1）＝thiscall 双参 select 包装：imul 0x3e8（*1000）＋魔数 0x431bde83"
      " 倒数除法（mul/shr 0x12）＝毫秒超时换算域→[ebx+0x20c]/[ebx+0x108] 域读 cmov 选择→组 fd_set"
      " 五栈参 {ecx,edx,esi,eax,[ebp+0xc]}→call [0x6f94e940]＝WS2_32!#18 select→cmp eax,-1＝错误臂"
      "（mov esp,ebp 复位形 epilogue·xor eax,eax·ret 8 返 0）；chunk2（off 0xb2–0x13d）＝成功臂"
      " fd_set 三组遍历（esi=2 起·组步进 0x41·结构步进 edi+=0x104＝4+64x4 FD_SETSIZE 64 形·循环界"
      " esi<0xc5）＝[ebx+0x334]!=-1 门→and 掩码→[ebx+0x32c] 表基 lea 索引→[entry+8] 计数→"
      "[entry+idx+4] 值比对（cmp [eax],edx·je off 0x13e 共享续块）→call dword ptr [eax]"
      "（off 0x10e·表 slot0 间接分发）→esi+=0x41/edi+=0x104 循环→出口 epilogue eax=1 ret 8"
      "（0x6f165590 同靶＝select==0 je 汇合）；chunk3（off 0x13e–0x142）＝mov esi,[ebp+0xc]/"
      "jmp 0x6f165564＝循环续块＝域语义不猜（[ebx+0x32c]/[ebx+0x334] 表域写方沿留域窗）"
      "＝体内跳转靶逐点核全在 extent。")
    A("census 三通道＝E8 恰 4 站 {" + "/".join(PIN["FOCUS_CENSUS"]["e8"]) +
      "}＋E9 0＋dw 0＝站窗 before/after 逐站机读（before 尾族 6a 64 8d 8d 9c fc ff ff＝push 0x64/"
      "lea ecx,[ebp-0x364]·0x6f162be1 站 imm 0x3e8 变体·after 统一 c645fc00 mov byte [ebp-4],0）"
      "＝调用形同族；宿主候选启发式（wall>=2 cc 链首字节·候选非定谳）＝{" +
      "/".join(st["host_cand"]["cand_start"] + " wall%d" % st["host_cand"]["wall"]
               for st in PIN["STATIONS"]) + "}。")
    A("IAT 槽谱＝体内 ff15 恰 1 槽 0x6f94e940＝WS2_32.dll!#18（import_slots 机读＋本机 SysWOW64 "
      "ws2_32.dll 静态导出表序号名＝select·辅助定性机读）＋R265/R268 既钉 #1/#3/#6/#17/#19/#111 "
      "逐点恒等 join＋间接通道 call [eax] off 0x10e（表 slot0·非 IAT·运行期归属未证沿留）。")
    A("[census 十二件全表]＝29B 三件 E8/E9/dw 全零＋37B 三件全零＋323B 主面 E8 恰 4（见上）＋"
      "3B 五件 dw 通道＝{0x6f1655b0→{0x6f963804/0x6f963838/0x6f96386c}（步进 0x34 三连槽新表组）·"
      "0x6f1655c0→0x6f963a0c·0x6f1655d0→0x6f963918·0x6f1655e0→0x6f9637c4·0x6f1655f0→0x6f9639d4}"
      "＝.rdata 函数指针表间接通道族带形（R265 A/B·R266 7a0·R268 stub 同谱）；5b0 槽 0x6f963804∈"
      "R266 槽窗 16 槽既钉 join。带内清单外七件（机械 extent 登记不展开）＝68B x3 {250/2a0/2f0}"
      "（容量增长包装·两 E8 靶逐件异址·sha 互异）＋26B 340＋6B 360＋33B 600（dw 0x6f963960）＋"
      "37B 630（dw 0x6f9639f0）。")
    A("[join＝live 复验零漂移]＝R265 函数A [0x6f165660,0x6f165700) 160B/61 条 sha f9992fb6…"
      "（固定 extent 对拍·尾 c20800＋next 558bec＋pre3 cccccc==带 Tail cc 墙）＋函数B "
      "[0x6f165700,0x6f165793) 147B/43 条 sha 6ded414c…（pre3 c20800＋尾后 cc13）＋R266 PIN_MAIN "
      "[0x6f1657a0,0x6f1657f1) 81B/31 条 sha 06aab8db…（walk 四重）＋R268 PIN_MAIN "
      "[0x6f165800,0x6f1658ae) 174B/77 条 sha 9cfc2ef9…（walk 四重）＋R264 0x6f15f920 51B/16 条 "
      "sha 536f875d…（walk 四重）＋stub 三件 b70/bb0/c40 sha 逐位恒等＋R266 槽窗 16 槽读回恒等＋"
      "R268 三表 5 槽行＋stub 双表组逐位 join＋R264 ST723 站窗双 join＝骨架引用即闭。")
    A("验证＝探针 evidence/parsers/probe_render_band12_ev.py %d/%d SELF-CHECK ALL PASS＝--write 双跑"
      "＋--check 复跑同哈希（摘要 evidence/summaries/render-band12-ev.txt 纯 LF）。"
      % (len(CHECKS), len(CHECKS)))
    A("沿留移交（R273 起·按需域窗）＝①.rdata 函数指针表形域窗（本面新钉 0x34 步进三连槽组＋3B 五件"
      "单槽表位并入 R265/R266/R268 ①清单·表头/RTTI/类名承原样·另刀）＝②0x6f165460 域语义深读"
      "（[ebx+0x32c]/[ebx+0x334] 表域写方＋call [eax] slot0 分发运行期归属＝他机）＝③E8 四站宿主域窗"
      "（宿主候选启发式四件非定谳·逐句另刀）＝④带内清单外七件 own-body 逐句（68B x3 容量增长包装"
      "两 E8 靶逐件异址等·按需域窗）＝⑤29B/37B 原语族消费面归容（域窗）＝R265/R266/R268 沿留余项"
      "承原样＝**R265 沿留移交③就此闭合（12 件候选体 extent＋序言＋边界 cc 链＋族归并＋0x6f165460 "
      "120 条全 SEQ＋census＋IAT 谱落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕。")

    text = NL.join(OUT) + NL
    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
