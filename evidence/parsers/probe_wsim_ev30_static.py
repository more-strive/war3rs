#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev30_static.py — WSIM-EV30 对局线沿留续取证窗 R315 静态探针

断言机械取自：
  - 本窗 6 job raw（evidence/raw/out-20261213122828-ev30b-a-upgrade-oxmz.json 8 调用 /
    out-20261213122830-ev30b-b-ownresolve-7yvv.json 3 调用 /
    out-20261213122833-ev30b-c-herotail-dm1i.json 5 调用 /
    out-20261213122834-ev30b-d-vision-b75l.json 5 调用 /
    out-20261213123423-ev30b-e-followup-jeud.json 9 调用 /
    out-20261213124535-ev30b-f-attrib-j3n5.json 14 调用，全零 isError）
  - 在库 raw join（ev29-b：FUN_6f691190 procedure_info length=59；ev28 '691190_HEAD'/'691190_VT'/
    'E5A_FOREIGN'/'BB0_RET' 钉族）
  - 零桥 PE 直读＋capstone（字节钉/rel32 解码/E8+E9 census/+0x88 slot 式读法普查/指令序列对拍）
  - 目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev30_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev30_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev30_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import capstone

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_A = "out-20261213122828-ev30b-a-upgrade-oxmz.json"
RAW_B = "out-20261213122830-ev30b-b-ownresolve-7yvv.json"
RAW_C = "out-20261213122833-ev30b-c-herotail-dm1i.json"
RAW_D = "out-20261213122834-ev30b-d-vision-b75l.json"
RAW_E = "out-20261213123423-ev30b-e-followup-jeud.json"
RAW_F = "out-20261213124535-ev30b-f-attrib-j3n5.json"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev30-20261213.txt")

# ---- 本窗 5 job raw 归一化结果缓存（load_raw_results 建地址/工具键 dict，防序配对）----
_RAWS = {}
_CALLS = {}   # (jobkey, tool, argtoken) -> normalized_result dict
_res = []

RAWCOUNTS = {"a": 8, "b": 3, "c": 5, "d": 5, "e": 9, "f": 14}
RAWFILES = {"a": RAW_A, "b": RAW_B, "c": RAW_C, "d": RAW_D, "e": RAW_E, "f": RAW_F}
RAW_V29B = "out-20261213101556-ev29-b-2d0owners-mk6x.json"  # 在库 join（FUN_6f691190 procedure_info）


def check(name, want, got):
    ok = want == got
    _res.append((name, ok, want if ok else f"want={want} got={got}"))
    return ok


def get_text(res):
    out = []
    c = res.get("content")
    if isinstance(c, list):
        for x in c:
            out.append(x.get("text", "") if isinstance(x, dict) else str(x))
    elif isinstance(c, str):
        out.append(c)
    return "\n".join(out)


def load_raws():
    for k, name in list(RAWFILES.items()) + [("v29b", RAW_V29B)]:
        d = json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))
        if k in RAWCOUNTS:
            _RAWS[k] = d
        for r in d["results"]:
            c = r.get("call", {})
            a = c.get("args", {})
            nr = {}
            txt = get_text(r.get("result", {}))
            if txt.strip():
                top = json.loads(txt)
                nr = top.get("normalized_result", {})
                if not isinstance(nr, dict):
                    nr = {"_raw": nr}
            key = (k, c.get("tool", ""), str(a.get("procedure") or a.get("address")))
            _CALLS[key] = nr


def raw_callers(k, proc):
    nr = _CALLS.get((k, "procedure_callers", proc), {})
    v = nr.get("_raw", nr)
    return v if isinstance(v, list) else []


def raw_info(k, proc):
    return _CALLS.get((k, "procedure_info", proc), {})


def raw_asm(k, proc):
    return _CALLS.get((k, "procedure_assembly", proc), {}).get("_raw", "")


def raw_pseudo(k, proc):
    return _CALLS.get((k, "procedure_pseudo_code", proc), {}).get("_raw", "")


def raw_resolve(k, addr):
    return _CALLS.get((k, "resolve_containing_procedure", addr), {})


# ---- 零桥 PE 直读 ----
def pe_init():
    data = open(DLL, "rb").read()
    h = hashlib.sha256(data).hexdigest()
    assert h == DLL_SHA, h
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    opt = struct.unpack_from("<H", data, e + 20)[0]
    imgbase = struct.unpack_from("<I", data, e + 24 + 28)[0]
    sec0 = e + 24 + opt
    secs = []
    for i in range(nsec):
        off = sec0 + i * 40
        vsize, va, rsize, rraw = struct.unpack_from("<IIII", data, off + 8)
        secs.append((va, vsize, rraw, rsize))

    def read(va, n):
        rva = va - imgbase
        for sva, vs, rraw, rs in secs:
            if sva <= rva < sva + max(vs, rs):
                o = rraw + (rva - sva)
                return data[o:o + n]
        return b""

    return data, read, imgbase, secs


DATA, READ, IMGBASE, SECS = pe_init()
TSEC = max(SECS, key=lambda s: s[1])
TVA, TVS, TRAW, TRS = TSEC
TB = READ(IMGBASE + TVA, TRS)
TB_START = IMGBASE + TVA

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def u32(va):
    return struct.unpack("<I", READ(va, 4))[0]


def e8_target(readfn, va):
    b = readfn(va, 5)
    assert b[0] in (0xE8, 0xE9), b.hex()
    rel = struct.unpack("<i", b[1:5])[0]
    return va + 5 + rel


def census_e8e9(target):
    """全 .text E8+E9 站普查（目标绝对地址）→ 站址列表"""
    hits = []
    i = 0
    while True:
        i = TB.find(b"\xe8", i)
        if i < 0:
            break
        if i + 5 <= len(TB):
            rel = struct.unpack("<i", TB[i + 1:i + 5])[0]
            if TB_START + i + 5 + rel == target:
                hits.append(TB_START + i)
        i += 1
    i = 0
    while True:
        i = TB.find(b"\xe9", i)
        if i < 0:
            break
        if i + 5 <= len(TB):
            rel = struct.unpack("<i", TB[i + 1:i + 5])[0]
            if TB_START + i + 5 + rel == target:
                hits.append(("jmp", TB_START + i))
        i += 1
    return hits


def seq_assert(base, n, expect):
    """capstone 逐指令对拍：[(mnemonic, op_str), ...]"""
    b = READ(base, n)
    ins = list(MD.disasm(b, base))
    got = [(x.mnemonic, x.op_str) for x in ins]
    ok = got == expect
    _res.append(("seq@%s" % hex(base), ok, "len want=%d got=%d head=%s" % (len(expect), len(got), got[:4]) if not ok else "ok"))
    return ok


# ================= 断言体 =================

def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    load_raws()
    n = 0

    # ---- S0 raw 存在/计数/零 isError ----
    for k in ("a", "b", "c", "d", "e"):
        n += 1; check("S0%s %s 存在" % (k, RAWFILES[k][:24]), True, os.path.exists(os.path.join(ROOT, "evidence", "raw", RAWFILES[k])))
    for k, wantc in RAWCOUNTS.items():
        n += 1; check("S1%s %s 调用数" % (k, k), wantc, len(_RAWS[k]["results"]))
    errs = []
    for k in RAWCOUNTS:
        for r in _RAWS[k]["results"]:
            res = r.get("result", {})
            if isinstance(res, dict) and res.get("isError"):
                errs.append((k, r.get("call", {}).get("tool")))
    n += 1; check("S1z 全 job 零 isError", [], errs)

    # ---- S2 ② 0x6f248e5a 归属体 resolve ----
    r = raw_resolve("b", "0x6f248e5a")
    p = r.get("procedure") or {}
    n += 1; check("S2a resolve 0x6f248e5a → FUN_6f248de0", "FUN_6f248de0", p.get("name"))
    body = p.get("body") or {}
    n += 1; check("S2b FUN_6f248de0 体区间 [0x6f248de0,0x6f248e6d)",
                  [{"start": "0x6f248de0", "end": "0x6f248e6d"}], body.get("ranges"))
    n += 1; check("S2c FUN_6f248de0 体长 142", 142, body.get("total_bytes"))
    n += 1; check("S2d 非连续 False", False, body.get("non_contiguous"))
    cls = (p.get("classification") or {})
    n += 1; check("S2e 非 thunk", False, cls.get("thunk"))
    # 0x6f248e5a ∈ 体内
    n += 1; check("S2f 0x6f248e5a ∈ [de0,e6d)", True, 0x6F248DE0 <= 0x6F248E5A < 0x6F248E6D)

    # b_01 read_bytes 192B 双通道（PE 直读 == raw hex）
    rb = _CALLS.get(("b", "read_bytes", "0x6f248dd0"), {})
    n += 1; check("S2g read_bytes 192B 返回齐", 192, rb.get("returned_bytes"))
    n += 1; check("S2h PE 直读 == raw hex", rb.get("bytes_hex"), READ(0x6F248DD0, 192).hex())

    # 字节钉（零桥 PE 直读双通道）
    PINS2 = [
        ("S2i BB0 尾 POP EBP;RET4 @0x6f248dd0", 0x6F248DD0, "5dc20400"),
        ("S2j 12×0xCC padding @0x6f248dd4", 0x6F248DD4, "cc" * 12),
        ("S2k FUN_6f248de0 头钉 @0x6f248de0", 0x6F248DE0, "558bec6aff6839878c6f64a100000000"),
        ("S2l cookie 基 imm @0x6f248df5", 0x6F248DF5, "a174a7b66f"),
        ("S2m EDX=0x6f248b20 回调指针 @0x6f248e4e", 0x6F248E4E, "ba208b246f"),
        ("S2n SEH 尾声全钉（EV28 E5A_FOREIGN 扩形）@0x6f248e5a", 0x6F248E5A,
         "8bc68b4df464890d00000000595e8be55dc20400"),
        ("S2o 回调体头钉 @0x6f248b20", 0x6F248B20, "568b7130578bfa85f6750b"),
    ]
    for name, va, hx in PINS2:
        n += 1; check(name, hx, READ(va, len(hx) // 2).hex())
    n += 1; check("S2p CALL@0x6f248e49 → 0x6f50b1d0", 0x6F50B1D0, e8_target(READ, 0x6F248E49))
    n += 1; check("S2q CALL@0x6f248e55 → 0x6f02f230", 0x6F02F230, e8_target(READ, 0x6F248E55))
    n += 1; check("S2r FUN_6f248de0 callers == {FUN_6f23de30}", ["0x6f23de30"], raw_callers("e", "FUN_6f248de0"))
    n += 1; check("S2s resolve 0x6f248b20 not_in_procedure（Ghidra 目录缺函观察）",
                  {"found": False, "procedure": None, "reason": "not_in_procedure"},
                  {kk: raw_resolve("e", "0x6f248b20").get(kk) for kk in ("found", "procedure", "reason")})

    # ---- S3 ① FUN_6f681700/FUN_6f689700 深体 ----
    i = raw_info("a", "FUN_6f681700")
    n += 1; check("S3a FUN_6f681700 len 98", 98, i.get("length"))
    n += 1; check("S3b FUN_6f681700 体区间", [{"start": "0x6f681700", "end": "0x6f681761"}],
                  (i.get("body") or {}).get("ranges"))
    i = raw_info("a", "FUN_6f689700")
    n += 1; check("S3c FUN_6f689700 len 271", 271, i.get("length"))
    n += 1; check("S3d FUN_6f689700 体区间", [{"start": "0x6f689700", "end": "0x6f68980e"}],
                  (i.get("body") or {}).get("ranges"))
    PINS3 = [
        ("S3e 1700 头钉 PUSH ESI;PUSH EDI;MOV EDI,ECX", 0x6F681700, "56578bf9"),
        ("S3f MOV ECX,0xd（manager id 硬编码）", 0x6F681704, "b90d000000"),
        ("S3g PUSH 0x6f9ac978（Data.h 串站）", 0x6F681712, "6878c99a6f"),
        ("S3h PUSH 0x108（CUpgradeDatabase 对象尺寸）", 0x6F681717, "6808010000"),
        ("S3i vt imm 写入 0x6fa4e600", 0x6F68173C, "c70000e6a46f"),
        ("S3j 9700 头钉＋cookie 基", 0x6F689700, "558bec83ec20a174a7b66f"),
        ("S3k 9700 RET 0x4 @0x6f6897f8", 0x6F6897F8, "c20400"),
        ("S3l 9700 RET 0x4 @0x6f68980c", 0x6F68980C, "c20400"),
        ("S3m PUSH 5 @0x6f689762（格串窗）", 0x6F689762, "6a05"),
    ]
    for name, va, hx in PINS3:
        n += 1; check(name, hx, READ(va, len(hx) // 2).hex())
    n += 1; check("S3n CALL@0x6f681709 → FUN_6f04efb0", 0x6F04EFB0, e8_target(READ, 0x6F681709))
    n += 1; check("S3o CALL@0x6f68171e → 0x6f120628（Ordinal_401 thunk）", 0x6F120628, e8_target(READ, 0x6F68171E))
    n += 1; check("S3p Data.h 串直读", True, READ(0x6F9AC978, 24).startswith(b"d:\\buildserver"))
    # 6f689700 E8 目标序列（capstone 全函数）
    fb = READ(0x6F689700, 271)
    e8s = []
    for x in MD.disasm(fb, 0x6F689700):
        if x.mnemonic == "call" and x.op_str.startswith("0x"):
            e8s.append((hex(x.address), int(x.op_str, 16)))
    WANT_E8S = [
        (0x6F68971F, 0x6F17BFA0), (0x6F68972A, 0x6F691210), (0x6F689758, 0x6F17BC80),
        (0x6F689766, 0x6F17BDA0), (0x6F68976E, 0x6F04F160), (0x6F689775, 0x6F68ED20),
        (0x6F68977F, 0x6F68B810), (0x6F68978C, 0x6F6ACE60), (0x6F68979A, 0x6F6994C0),
        (0x6F6897A1, 0x6F668DE0), (0x6F6897B0, 0x6F699520), (0x6F6897BE, 0x6F695B00),
        (0x6F6897CC, 0x6F17BC40), (0x6F6897F0, 0x6F771125), (0x6F689804, 0x6F771125),
    ]
    n += 1; check("S3q FUN_6f689700 E8 站序列", [(hex(a), t) for a, t in WANT_E8S], e8s)
    n += 1; check("S3r FUN_6f681700 callers == {FUN_6f691190}", ["0x6f691190"], raw_callers("a", "FUN_6f681700"))
    n += 1; check("S3s FUN_6f689700 callers == {FUN_6f6ad460}", ["0x6f6ad460"], raw_callers("a", "FUN_6f689700"))
    n += 1; check("S3t E8 census → FUN_6f681700 == {0x6f6911ab}", [0x6F6911AB], census_e8e9(0x6F681700))
    n += 1; check("S3u E8 census → FUN_6f689700 == {0x6f6ad46b}", [0x6F6AD46B], census_e8e9(0x6F689700))
    # FUN_6f691190 59B（ev29-b raw join + 本窗 zone 直读；勘正「27B」）
    i = raw_info("v29b", "FUN_6f691190")
    n += 1; check("S3v FUN_6f691190 len 59（ev29-b raw join）", 59, i.get("length"))
    n += 1; check("S3w FUN_6f691190 体区间 [0x6f691190,0x6f6911ca)",
                  [{"start": "0x6f691190", "end": "0x6f6911ca"}], (i.get("body") or {}).get("ranges"))
    zone = READ(0x6F691190, 59)
    n += 1; check("S3x 691190 zone 头 10B（EV28 '691190_HEAD' join）", "b90d000000e816de9bff", zone[:10].hex())
    n += 1; check("S3y 691190 zone 串站（EV28 '691190_VT' join）@0x6f6911b4",
                  "b90ce6a46f", zone[0x6F6911B4 - 0x6F691190:0x6F6911B4 - 0x6F691190 + 5].hex())

    # ---- S4 ③ FUN_6f23e570/FUN_6f24d5e0 字节级 ----
    i = raw_info("c", "FUN_6f23e570")
    n += 1; check("S4a FUN_6f23e570 len 43", 43, i.get("length"))
    n += 1; check("S4b FUN_6f23e570 体区间", [{"start": "0x6f23e570", "end": "0x6f23e59a"}],
                  (i.get("body") or {}).get("ranges"))
    full3570 = (b"\x56\x8b\xf1\x83\xbe\x30\x03\x00\x00\x00\x75\x17"
                + b"\xe8" + struct.pack("<i", 0x6F24D5E0 - 0x6F23E581)
                + b"\x89\x86\x2c\x03\x00\x00\xc7\x86\x30\x03\x00\x00\x01\x00\x00\x00\x5e\xc3"
                + b"\x8b\x86\x2c\x03\x00\x00\x5e\xc3")
    n += 1; check("S4c FUN_6f23e570 43B 全体直读", full3570.hex(), READ(0x6F23E570, 43).hex())
    i = raw_info("c", "FUN_6f24d5e0")
    n += 1; check("S4d FUN_6f24d5e0 len 46", 46, i.get("length"))
    n += 1; check("S4e FUN_6f24d5e0 体区间", [{"start": "0x6f24d5e0", "end": "0x6f24d60d"}],
                  (i.get("body") or {}).get("ranges"))
    full5e0 = (b"\x55\x8b\xec\x51\x0f\xb6\x41\x30\x6a\x1f\x6a\x06\x50\x6a\x18\x8d\x45\xfc"
               b"\xc7\x45\xfc\x00\x00\x00\x00\x50\x68" + struct.pack("<I", 0x6F24D610)
               + b"\xe8" + struct.pack("<i", 0x6F661060 - 0x6F24D604)
               + b"\x8b\x45\xfc\x83\xc4\x18\x8b\xe5\x5d\xc3")
    n += 1; check("S4f FUN_6f24d5e0 46B 全体直读", full5e0.hex(), READ(0x6F24D5E0, 46).hex())
    n += 1; check("S4g CALL@0x6f24d5ff → FUN_6f661060", 0x6F661060, e8_target(READ, 0x6F24D5FF))
    n += 1; check("S4h FUN_6f23e570 callers == {0x6f1da970,0x6f24bee0,0x6f2b5d60}",
                  ["0x6f1da970", "0x6f24bee0", "0x6f2b5d60"], raw_callers("c", "FUN_6f23e570"))
    ce = census_e8e9(0x6F24D5E0)
    ce_e8 = sorted(x for x in ce if not isinstance(x, tuple))
    ce_jmp = [x for x in ce if isinstance(x, tuple)]
    n += 1; check("S4i census → FUN_6f24d5e0 站集", {"e8": ["0x6f23e57c", "0x6f3a5747"], "jmp": ["0x6f1e5b54"]},
                  {"e8": [hex(x) for x in ce_e8], "jmp": [hex(x[1]) for x in ce_jmp]})
    n += 1; check("S4j census → FUN_6f24d610 零直调（回调仅指针传递）", [], census_e8e9(0x6F24D610))
    n += 1; check("S4k PUSH 回调指针 @0x6f24d5fa", "6810d6246f", READ(0x6F24D5FA, 5).hex())
    # FUN_6f24d610 三门/XP 链钉
    PINS4 = [
        ("S4l 610 头钉", 0x6F24D610, "558bec5156 8bf1578bfa".replace(" ", "")),
        ("S4m [+0x5c]&0x40000000 门 @0x6f24d61a", 0x6F24D61A, "f7465c00000040"),
        ("S4n byte33 'A'..'Z' 门 MOVZX @0x6f24d636", 0x6F24D636, "0fb64e33"),
        ("S4o CMP ECX,0x19 @0x6f24d642", 0x6F24D642, "83f919"),
        ("S4p XP 链 [ESI+0x1f0] @0x6f24d650", 0x6F24D650, "8b86f0010000"),
        ("S4q XP 链 [+0x8c] @0x6f24d65a", 0x6F24D65A, "8b908c000000"),
    ]
    for name, va, hx in PINS4:
        n += 1; check(name, hx, READ(va, len(hx) // 2).hex())
    # followup resolve 四 caller 容器身份
    for addr, name, ln, end in [("0x6f24bee0", "FUN_6f24bee0", 282, "0x6f24bff9"),
                                ("0x6f1e3d90", "FUN_6f1e3d90", 456, "0x6f1e3f57"),
                                ("0x6f2c2790", "FUN_6f2c2790", 1115, "0x6f2c2bea"),
                                ("0x6f30db70", "FUN_6f30db70", 760, "0x6f30de67")]:
        rr = raw_resolve("e", addr)
        p = rr.get("procedure") or {}
        n += 1; check("S4r resolve %s → %s" % (addr, name), name, p.get("name"))
        n += 1; check("S4s %s 体长 %d" % (name, ln), ln, (p.get("body") or {}).get("total_bytes"))

    # ---- S5 ④⑤ 视野槽面 ----
    i = raw_info("d", "FUN_6f215590")
    n += 1; check("S5a FUN_6f215590 len 11", 11, i.get("length"))
    full5590 = b"\x81\xc1\xc8\x00\x00\x00\xe9" + struct.pack("<i", 0x6F039860 - 0x6F21559B)
    n += 1; check("S5b FUN_6f215590 11B 全体直读（ADD ECX,0xC8; JMP FUN_6f039860）",
                  full5590.hex(), READ(0x6F215590, 11).hex())
    # 头环指令序列对拍 [0x6f233ea4, 0x6f233ee3)
    EXPECT_LOOP = [
        ("push", "edi"), ("mov", "ecx, ebx"), ("call", "0x6f1c3330"), ("mov", "esi, eax"),
        ("mov", "ecx, esi"), ("call", "0x6f23de10"), ("lea", "ecx, [eax + 0x88]"),
        ("call", "0x6f039860"), ("mov", "ecx, esi"), ("mov", "word ptr [edi*2 + 0x6fbe47bc], ax"),
        ("call", "0x6f23de10"), ("mov", "ecx, eax"), ("call", "0x6f215590"),
        ("or", "word ptr [edi*2 + 0x6fbe47bc], ax"), ("inc", "edi"), ("cmp", "edi, 0x10"),
        ("jb", "0x6f233ea4"),
    ]
    seq_assert(0x6F233EA4, 0x40, EXPECT_LOOP)
    n += 1; check("S5d LEA ECX,[EAX+0x88] @0x6f233eb5", "8d8888000000", READ(0x6F233EB5, 6).hex())
    i = raw_info("d", "FUN_6f233e90")
    n += 1; check("S5e FUN_6f233e90 len 1299", 1299, i.get("length"))
    n += 1; check("S5f FUN_6f233e90 体区间", [{"start": "0x6f233e90", "end": "0x6f2343a2"}],
                  (i.get("body") or {}).get("ranges"))
    # census：type9 wrapper callers
    ce = census_e8e9(0x6F215590)
    n += 1; check("S5g census → FUN_6f215590 == 5 站", 5, len(ce))
    n += 1; check("S5h census 站集", ["0x6f233ed1", "0x6f234502", "0x6f2346b6", "0x6f24d8cf", "0x6f64e7b9"],
                  sorted(hex(x[1] if isinstance(x, tuple) else x) for x in ce))
    # census：slot 式 +0x88 读法（lea/add 后 16B 内 CALL 6f039860）
    WANT_88 = {
        "8d88": [0x6F233EB5, 0x6F2344EB, 0x6F23469F, 0x6F24D807, 0x6F3AA9E0, 0x6F64E79B, 0x6F6527E3],
        "8d89": [0x6F24D8BE, 0x6F38DCFB],
        "81c1": [0x6F248AF3, 0x6F3B2AF8],
        "8d8e": [0x6F64C5B2],
        "8d8f": [0x6F65AA5F],
    }
    PATS = {"8d88": bytes([0x8D, 0x88, 0x88, 0, 0, 0]), "8d89": bytes([0x8D, 0x89, 0x88, 0, 0, 0]),
            "81c1": bytes([0x81, 0xC1, 0x88, 0, 0, 0]), "8d8e": bytes([0x8D, 0x8E, 0x88, 0, 0, 0]),
            "8d8f": bytes([0x8D, 0x8F, 0x88, 0, 0, 0])}
    for tag, pat in PATS.items():
        hits = []
        i = 0
        while True:
            i = TB.find(pat, i)
            if i < 0:
                break
            site = TB_START + i
            win = TB[i:i + 26]
            for j in range(len(win) - 5):
                if win[j] == 0xE8:
                    rel = struct.unpack("<i", win[j + 1:j + 5])[0]
                    if site + j + 5 + rel == 0x6F039860:
                        hits.append(site)
            i += 1
        n += 1; check("S5i slot+0x88 读法 census[%s]" % tag, [hex(x) for x in WANT_88[tag]],
                      [hex(x) for x in hits])
    # FUN_6f50b1d0 creator census（计数登记）
    ce = census_e8e9(0x6F50B1D0)
    n += 1; check("S5j FUN_6f50b1d0 E8 census 计数 16", 16, len(ce))

    # ---- S6 ev30b-f 归属 resolve＋专用谓词 ----
    ATTRIB = [
        ("0x6f24d807", "FUN_6f24d7b0", 225), ("0x6f24d8be", "FUN_6f24d8a0", 135),
        ("0x6f2344eb", "FUN_6f234420", 504), ("0x6f234502", "FUN_6f234420", 504),
        ("0x6f23469f", "FUN_6f234620", 233), ("0x6f2346b6", "FUN_6f234620", 233),
        ("0x6f64e79b", "FUN_6f64e750", 134), ("0x6f64c5b8", "FUN_6f64c5a0", 70),
        ("0x6f6527e3", "FUN_6f6527b0", 137), ("0x6f65aa65", "FUN_6f65aa20", 184),
        ("0x6f3aa9e0", "FUN_6f3aa8e0", 2203), ("0x6f38dcfb", "FUN_6f38dbf0", 685),
        ("0x6f3b2af8", "FUN_6f3b2950", 615), ("0x6f248af3", "FUN_6f248af0", 36),
    ]
    for addr, name, ln in ATTRIB:
        p = (raw_resolve("f", addr).get("procedure") or {})
        n += 1; check("S6a resolve %s → %s" % (addr, name), name, p.get("name"))
        n += 1; check("S6b %s 体长 %d" % (name, ln), ln, (p.get("body") or {}).get("total_bytes"))
    FULL_AF0 = "558bec81c188000000e8620ddfff8b4d08ba01000000d3e223c2f7d81bc0f7d85dc20400"
    n += 1; check("S6c FUN_6f248af0 36B 全体直读（专用 type5 位选谓词）", FULL_AF0, READ(0x6F248AF0, 36).hex())
    n += 1; check("S6d FUN_6f248af0 E8/E9 census 零直调", [], census_e8e9(0x6F248AF0))
    ce = census_e8e9(0x6F24D7B0)
    n += 1; check("S6e FUN_6f24d7b0 census == 5 站（SetPlayerAlliance join 0x6f1f60a1）",
                  ["0x6f1f60a1", "0x6f23ddbd", "0x6f24c04d", "0x6f24cf61", "0x6f2510e2"],
                  sorted(hex(x) for x in ce))
    ce = census_e8e9(0x6F24D8A0)
    ce_e8 = sorted(x for x in ce if not isinstance(x, tuple))
    ce_jmp = [x for x in ce if isinstance(x, tuple)]
    n += 1; check("S6f FUN_6f24d8a0 census == 8 E8 站＋1 jmp（SetPlayerAlliance join 0x6f1f609a/0x6f1f610b）",
                  {"e8": ["0x6f1c102c", "0x6f1ca640", "0x6f1f609a", "0x6f23ddac", "0x6f24c03c",
                          "0x6f25116d", "0x6f280445", "0x6f2826bd"], "jmp": ["0x6f1f610b"]},
                  {"e8": [hex(x) for x in ce_e8], "jmp": [hex(x[1]) for x in ce_jmp]})

    # ---- 汇总 ----
    total = len(_res)
    bad = [x for x in _res if not x[1]]
    for name, ok, info in _res:
        print(("PASS" if ok else "FAIL"), name, "" if ok else info)
    print("汇总：%d/%d PASS" % (total - len(bad), total))
    if mode == "--write":
        lines = ["WSIM-EV30 静态探针（R315 对局线沿留续取证窗）——目标 Game.dll sha256=" + DLL_SHA, "",
                 "## 汇总：%d/%d PASS" % (total - len(bad), total)]
        for name, ok, info in _res:
            lines.append(("PASS " if ok else "FAIL ") + name + ("" if ok else "  " + str(info)))
        body = "\n".join(lines) + "\n"
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(body)
        print("摘要已写：", SUMMARY)
    elif mode == "--check":
        import hashlib as _h
        want = _h.sha256(open(SUMMARY, "rb").read()).hexdigest()
        lines = ["WSIM-EV30 静态探针（R315 对局线沿留续取证窗）——目标 Game.dll sha256=" + DLL_SHA, "",
                 "## 汇总：%d/%d PASS" % (total - len(bad), total)]
        for name, ok, info in _res:
            lines.append(("PASS " if ok else "FAIL ") + name + ("" if ok else "  " + str(info)))
        body = "\n".join(lines) + "\n"
        got = _h.sha256(body.encode("utf-8")).hexdigest()
        print("check：摘要 sha256 want=%s got=%s" % (want, got))
        assert want == got, "摘要哈希不一致（重跑 --write 刷新）"
        print("check OK")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
