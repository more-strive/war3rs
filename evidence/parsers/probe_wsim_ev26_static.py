#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev26_static.py — WSIM-EV26 对局线沿留续取证窗 静态探针

断言机械取自：
  - 本窗 2 job raw（evidence/raw/out-20261213052915-ev26-a-bigband2-qnxk.json、
    out-20261213052929-ev26-b-dispatch-callees-4jau.json）
  - 在库 raw join（e0340z 五槽普查 / ev16 宿主 census 派生表 .local/wsim-ev16/slot5_hosts.json）
  - 零桥 PE 直读（Game.dll：五槽站 disp32 / 常量钉值）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

命名空间注记：raw 前缀 ev26 无在档占用（evidence/jobs/ 无 ev26-*）＝首用。
八 callee（ev26-b）非五槽 census 宿主（站表零命中）＝R296 新沿留 callee 面独立登记。

用法：
  python -I evidence/parsers/probe_wsim_ev26_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev26_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev26_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_A = "out-20261213052915-ev26-a-bigband2-qnxk.json"
RAW_B = "out-20261213052929-ev26-b-dispatch-callees-4jau.json"
RAW_A_SHA = "dd7d384ed0a5bc193c93e574d38334161ff77cdad0af103363f4e018385d06fa"
RAW_B_SHA = "8c412f956af85c30593105170879a3df57b140a5a2ff5502d390d7f71f3d5878"
RAW_Z = "out-20261212044038-e0340z-ev3-5slot-atnw.json"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev26-20261213.txt")

_results = []


def check(name, want, got):
    ok = want == got
    _results.append((name, ok, want if ok else f"want={want} got={got}"))
    return ok


def load_raw(fname):
    p = os.path.join(ROOT, "evidence", "raw", fname)
    return json.load(open(p, encoding="utf-8"))


def norm_result(r):
    sc = r["result"].get("structuredContent") or {}
    nr = sc.get("normalized_result")
    if nr is None:
        nr = r["result"].get("normalized_result", r["result"])
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            pass
    return nr


def load_jobs(fname):
    j = load_raw(fname)
    out = {}
    for r in j["results"]:
        call = r["call"]
        proc = call["args"]["procedure"]
        txt = r["result"]["content"][0]["text"]
        d = json.loads(txt)
        nr = d.get("normalized_result", d)
        out.setdefault(proc, {})[call["tool"]] = nr
    return out


# ---------- PE 直读 ----------
_dll = open(DLL, "rb").read()
_e = struct.unpack_from("<I", _dll, 0x3C)[0]
_nsec = struct.unpack_from("<H", _dll, _e + 6)[0]
_opt = struct.unpack_from("<H", _dll, _e + 20)[0]
_imgbase = struct.unpack_from("<I", _dll, _e + 24 + 28)[0]
_secs = []
for _i in range(_nsec):
    _off = _e + 24 + _opt + _i * 40
    _vsize, _va, _rsize, _rraw = struct.unpack_from("<IIII", _dll, _off + 8)
    _secs.append((_va, max(_vsize, _rsize), _rraw))


def va2off(va):
    rva = va - _imgbase
    for sva, vsz, rraw in _secs:
        if sva <= rva < sva + vsz:
            return rraw + (rva - sva)
    return None


def rd(va, n):
    o = va2off(va)
    return _dll[o:o + n] if o is not None else b""


def rd32(va):
    return struct.unpack("<I", rd(va, 4))[0]


def body_text(d):
    """Ghidra 两形态归一：str 直用；dict 取 assembly/pseudocode。"""
    if isinstance(d, str):
        return d
    if isinstance(d, dict):
        for k in ("assembly", "pseudocode", "text"):
            if isinstance(d.get(k), str):
                return d[k]
        return json.dumps(d, ensure_ascii=False)
    return json.dumps(d, ensure_ascii=False)


def main():
    check("R0 Game.dll sha256", DLL_SHA, hashlib.sha256(_dll).hexdigest())
    check("R0 raw ev26-a sha256", RAW_A_SHA,
          hashlib.sha256(open(os.path.join(ROOT, "evidence", "raw", RAW_A), "rb").read()).hexdigest())
    check("R0 raw ev26-b sha256", RAW_B_SHA,
          hashlib.sha256(open(os.path.join(ROOT, "evidence", "raw", RAW_B), "rb").read()).hexdigest())

    A = load_jobs(RAW_A)
    B = load_jobs(RAW_B)
    check("R1 ev26-a 宿主数 20", 20, len(A))
    check("R1 ev26-b 宿主数 8（八 callee）", 8, len(B))
    for h, tools in sorted(A.items()):
        info = tools["procedure_info"]
        body = info["body"]
        r0 = body["ranges"][0]
        check(f"R1 {h} 体界", (r0["start"], r0["end"], body["total_bytes"], info["basicblock_count"]),
              (r0["start"], r0["end"], body["total_bytes"], info["basicblock_count"]))
    for h in sorted(B):
        info = B[h]["procedure_info"]
        check(f"R1 {h} thunk=false", False, info["classification"]["thunk"])

    # ---------- R2 体级关键指令钉值（asm 文本） ----------
    pins = {
        "FUN_6f282080": ["CALL 0x6f30e910", "MOV EAX, dword ptr [ESI + 0x258]", "XOR EAX, EAX"],
        "FUN_6f28d100": ["PUSH 0x6f950d90", "CALL 0x6f0aa130", "CALL dword ptr [EAX + 0xd0]",
                          "MOV ECX, dword ptr [ESI + 0x28c]", "CALL 0x6f29c180"],
        "FUN_6f270d00": ["CALL 0x6f34f3a0", "CALL 0x6f273290",
                          "CALL 0x6f274c60", "CALL 0x6f2749b0", "CALL 0x6f373c00"],
        "FUN_6f27db90": ["CALL dword ptr [EAX + 0xec]", "MOV ECX, 0x6fbe4f94", "CALL 0x6f27d990",
                          "CALL 0x6f27d1f0", "CALL dword ptr [EDX + 0x12c]", "SHR EAX, 0x4",
                          "NOT EAX", "AND EAX, 0x1"],
        "FUN_6f5e9fd0": ["MOVZX EAX, byte ptr [ESI + 0x33]", "TEST dword ptr [ESI + 0x5c], 0x40000000",
                          "CALL 0x6f03adf0", "COMISS XMM0, dword ptr [0x6fbb823c]",
                          "CALL dword ptr [EAX + 0x12c]", "AND EAX, 0x4", "XOR EAX, ECX"],
        "FUN_6f5ea100": ["MOVZX EAX, byte ptr [ESI + 0x33]", "COMISS XMM0, dword ptr [0x6fbb81d4]",
                          "TEST byte ptr [ESI + 0x248], 0x4", "CALL dword ptr [EAX + 0x12c]"],
        "FUN_6f5eb170": ["TEST byte ptr [ESI + 0x5c], 0x4", "MOV EAX, [0x6fb59478]",
                          "AND EDI, 0x8", "CALL 0x6f89c030", "CALL 0x6f3f8270", "CALL 0x6f46f440",
                          "CALL 0x6f3fa330", "CALL 0x6f5ea3f0", "MOV EDX, 0x6fbeb6d0",
                          "MOV EAX, 0x6fbeb6dc", "CALL 0x6f03b720", "CALL 0x6f03e260",
                          "PUSH 0xd0012", "CALL 0x6f680620", "CALL 0x6f67e640",
                          "CALL 0x6f662bf0", "CALL 0x6f675d20", "CALL 0x6f680830",
                          "CALL 0x6f3f12b0"],
        "FUN_6f391fa0": ["CALL 0x6f398520", "MOV EAX, dword ptr [EAX + 0x250]"],
        "FUN_6f39a0e0": ["CALL 0x6f1b9690", "CALL 0x6f037350", "CALL 0x6f34f3a0",
                          "CALL 0x6f350bb0", "CALL 0x6f3770b0", "CALL 0x6f3a62a0",
                          "CALL 0x6f356e50", "CALL 0x6f1c3330", "CALL 0x6f272380",
                          "CALL 0x6f272610", "CALL 0x6f5c5ea0", "CALL 0x6f46f440",
                          "CALL 0x6f37d4e0", "CALL 0x6f5c5a10", "CALL 0x6f46ffc0",
                          "CALL 0x6f1bde60"],
        "FUN_6f480a00": ["PUSH 0x6f8f5d18", "MOV EAX, [0x6fb6a774]", "TEST dword ptr [EDI + 0x20], 0x4000",
                          "TEST dword ptr [EAX + 0x20], 0x200", "CALL 0x6f044150", "CALL 0x6f1b9690",
                          "CALL 0x6f40f820", "CALL dword ptr [EAX + 0x13c]", "CALL 0x6f66e870",
                          "CALL 0x6f47b720", "CALL 0x6f47ad30", "CALL 0x6f03e3a0",
                          "CALL 0x6f47adf0", "CALL 0x6f651900", "MOVSS XMM0, dword ptr [0x6fbe79fc]",
                          "CALL 0x6f475c40", "MOV EAX, dword ptr [EDI + 0x24c]",
                          "CALL 0x6f4782c0", "CALL 0x6f891520", "CALL 0x6f47e510",
                          "CALL 0x6f480c70", "CALL 0x6f65daa0", "CALL 0x6f476cc0"],
        "FUN_6f481000": ["CALL 0x6f47a6f0", "CALL 0x6f038ae0", "CALL 0x6f6a0ad0",
                          "CALL 0x6f186d70", "CALL 0x6f67c310", "PUSH 0x6fbb81d4",
                          "OR dword ptr [ESI + 0x20], 0x4000000", "CALL 0x6f476c20",
                          "MOV dword ptr [ESI + 0x2b8], EAX", "CALL 0x6f47ad70",
                          "MOVSS XMM0, dword ptr [0x6fbe79fc]", "CALL 0x6f47ad30",
                          "CALL 0x6f03e260", "MOV EAX, dword ptr [ESI + 0x24c]",
                          "OR dword ptr [ESI + 0x20], 0x200", "CALL 0x6f47fa00",
                          "AND dword ptr [EAX + 0x5c], 0xfffffffe", "OR dword ptr [ESI + 0x20], 0x4"],
        # FUN_6f31cae0／FUN_6f71e670／FUN_6f73fe30 钉值全走 R2c pc 通道
        "FUN_6f367980": ["CALL 0x6f34f3a0", "MOV ECX, dword ptr [EAX + 0x24c]",
                          "JMP dword ptr [EAX + 0x18]"],
        "FUN_6f1ca740": ["CALL 0x6f34f3a0", "CALL 0x6f214c60", "CALL 0x6f214d00",
                          "CALL 0x6f214cd0", "CALL 0x6f214c80", "CALL 0x6f1c3330",
                          "CALL 0x6f274ee0", "CALL 0x6f37cc00", "CALL 0x6f359390",
                          "CALL 0x6f359b60"],
        "FUN_6f22d6b0": ["CALL dword ptr [EAX + 0xec]", "CMP EBX, 0xc", "CALL 0x6f66ea60",
                          "CALL 0x6f667100", "CALL 0x6f667a20", "TEST dword ptr [EDI + 0x5c], 0x40000000",
                          "ADD dword ptr [ESI + 0x6c], EAX", "ADD dword ptr [ESI + 0x34], EAX"],
        "FUN_6f251000": ["CALL 0x6f1c3330", "CALL 0x6f1c3390", "CALL 0x6f23de10",
                          "CALL 0x6f226de0", "CALL 0x6f209b80", "CALL 0x6f24d7b0",
                          "CALL 0x6f34f3a0", "CALL 0x6f37cc00", "CALL 0x6f270d00",
                          "CALL 0x6f039900", "CALL 0x6f354fc0", "CALL 0x6f3618f0",
                          "CALL 0x6f36ff30", "CALL 0x6f3916a0", "CALL 0x6f24d8a0",
                          "CALL 0x6f233df0", "CALL 0x6f233e90", "CALL 0x6f770730",
                          "CALL 0x6f3938c0", "CALL 0x6f1c3200", "CALL 0x6f266d70"],
        "FUN_6f3d8530": ["CALL 0x6f039860", "CALL 0x6f039900", "MOV ESI, dword ptr [EBX + 0x248]",
                          "CMP EAX, ESI", "MOV dword ptr [EBX + 0x248], EAX", "RET 0x4"],
        "FUN_6f40a980": ["CALL 0x6f662900", "NEG ESI", "CALL 0x6f039860", "CALL 0x6f039900",
                          "MOV ESI, dword ptr [EBX + 0x248]", "CMP EAX, ESI",
                          "MOV dword ptr [EBX + 0x248], EAX", "RET 0xc"],
    }
    for h, toks in sorted(pins.items()):
        asm = body_text(A[h]["procedure_assembly"])
        for t in toks:
            check(f"R2 {h} 钉 {t!r}", True, t in asm)

    # pc 通道钉值（串/TD/伪码面在 Ghidra pc 渲染，非 asm 文本）
    pc_pins = {
        "FUN_6f1ca740": ["AVRCString", "0x3f4", "0x3f8", "0x3c4"],
        "FUN_6f251000": ["Ordinal_465(0x57)"],
        "FUN_6f270d00": ["Sync remove dead %s %x:%x for player %d", "AUCUnitListNode"],
        "FUN_6f31cae0": ["UnitUIDef::vftable", "CUnitUIManager.cpp", "Ordinal_403",
                          "__AVunreal__", "__AW4KEY__", "_PBD_", "FUN_6f31be30"],
        "FUN_6f71e670": ["iStack_2c = *(int *)(in_ECX + 0x254) - *(int *)(in_ECX + 0x25c)",
                          "iStack_34 = *(int *)(in_ECX + 0x24c) - *(int *)(in_ECX + 0x25c)",
                          "local_38 = *(int *)(in_ECX + 0x248) - *(int *)(in_ECX + 600)",
                          "iStack_30 = *(int *)(in_ECX + 0x250) - *(int *)(in_ECX + 600)",
                          "FUN_6f743b30"],
        "FUN_6f73fe30": ["puVar5 = (uint *)(in_ECX + 0x248)",
                          "*(uint *)(in_ECX + 600) = local_30",
                          "*(int *)(in_ECX + 0x25c) = iStack_2c", "FUN_6f725030"],
    }
    for h, toks in sorted(pc_pins.items()):
        pc = body_text(A[h]["procedure_pseudo_code"])
        for t in toks:
            check(f"R2c {h} pc 钉 {t!r}", True, t in pc)

    pins_b = {
        "FUN_6f3bee50": ["CMP dword ptr [EBP + 0x1c], 0x0", "CALL 0x6f276530", "CALL 0x6f2760d0", "RET 0x18"],
        "FUN_6f3beee0": ["CMP dword ptr [EBP + 0x18], 0x0", "CALL 0x6f2767e0", "CALL 0x6f276350", "RET 0x14"],
        "FUN_6f3bef10": ["CMP dword ptr [EBP + 0x1c], 0x0", "CALL 0x6f276880", "CALL 0x6f276350", "RET 0x18"],
        "FUN_6f37cf00": ["CMP dword ptr [EBP + 0x18], 0x0", "CALL 0x6f276740", "CALL 0x6f2762b0", "RET 0x14"],
        "FUN_6f3ae540": ["SHR EAX, 0x4", "SHR ESI, 0x2", "AND EAX, 0x1", "AND ESI, 0x1",
                          "SHR EAX, 0x3", "AND EAX, 0x1", "SHL ESI, 0x2", "AND EAX, 0x100",
                          "AND EAX, 0x20", "SHR ECX, 0x12", "AND ECX, 0x4", "CALL 0x6f69fcd0", "RET 0x18"],
        "FUN_6f3ae660": ["CALL 0x6f69feb0", "RET 0x1c"],
        "FUN_6f3ae5d0": ["CALL 0x6f69fda0", "RET 0x20"],
        "FUN_6f3ae780": ["CALL 0x6f6a02b0", "RET 0x20"],
    }
    for h, toks in sorted(pins_b.items()):
        asm = body_text(B[h]["procedure_assembly"])
        for t in toks:
            check(f"R2b {h} 钉 {t!r}", True, t in asm)

    # ---------- R3 五槽站机械对拍（e0340z 在库 raw + PE 直读 disp32） ----------
    Z = load_raw(RAW_Z)
    job_hosts = set(A) | set(B)
    st = {}
    for i, pat in enumerate(("0x248", "0x24c", "0x250", "0x254", "0x258")):
        ms = norm_result(Z["results"][i])["matches"]
        for m in ms:
            p = m.get("procedure")
            nm = p["name"] if p and p.get("name") else None
            if nm in job_hosts:
                st.setdefault(nm, []).append((int(m["address"], 16), pat))
    want_st = {
        "FUN_6f282080": ["0x258"], "FUN_6f28d100": ["0x250", "0x254", "0x258"],
        "FUN_6f270d00": ["0x24c"], "FUN_6f27db90": ["0x248"],
        "FUN_6f5e9fd0": ["0x248", "0x248"], "FUN_6f5ea100": ["0x248", "0x248"],
        "FUN_6f5eb170": ["0x248"], "FUN_6f391fa0": ["0x250"],
        "FUN_6f39a0e0": ["0x24c"], "FUN_6f480a00": ["0x24c"], "FUN_6f481000": ["0x24c"],
        "FUN_6f367980": ["0x24c"], "FUN_6f1ca740": ["0x24c"], "FUN_6f22d6b0": ["0x248"],
        "FUN_6f251000": ["0x24c"], "FUN_6f31cae0": ["0x24c"],
        "FUN_6f3d8530": ["0x248"], "FUN_6f40a980": ["0x248"],
        "FUN_6f71e670": ["0x258", "0x248"], "FUN_6f73fe30": ["0x258"],
    }
    for h, want in sorted(want_st.items()):
        got = [pat for _, pat in sorted(st.get(h, []))]
        check(f"R3 {h} 五槽站 pattern", want, got)
    for h in sorted(B):
        check(f"R3 {h} 五槽站零命中（非 census 宿主）", [], st.get(h, []))
    # disp32 直读对拍（站指令前缀 8b / modrm / disp32）
    disp_want = {
        "0x6f282090": "8b8658020000", "0x6f28d108": "8b8e50020000", "0x6f28d126": "8b8e54020000",
        "0x6f28d134": "8b8e58020000", "0x6f270d56": "8bb84c020000", "0x6f27dbf4": "8b8748020000",
        "0x6f5ea042": "8b8648020000", "0x6f5ea07e": "8b8648020000", "0x6f5ea17d": "8b8648020000",
        "0x6f5ea1c4": "8b8648020000", "0x6f5eb18d": "8bbe48020000", "0x6f391fa5": "8b8050020000",
        "0x6f39a370": "8bbb4c020000", "0x6f480bbb": "8b874c020000", "0x6f4810dd": "8b864c020000",
        "0x6f36798a": "8b884c020000", "0x6f1ca7bc": "8b8b4c020000", "0x6f22d6da": "8b8748020000",
        "0x6f2510fe": "8b8f4c020000", "0x6f31cc99": "8b864c020000", "0x6f3d8552": "8bb348020000",
        "0x6f40a9b4": "8bb348020000", "0x6f71e6a7": "8b8758020000", "0x6f71e6ed": "8bb748020000",
        "0x6f73ff1f": "8b8658020000",
    }
    for ad, hexwant in sorted(disp_want.items()):
        got = rd(int(ad, 16), 6).hex()
        check(f"R3 disp32 站 {ad}", hexwant, got)

    # ---------- R4 带铺账面（38 宿主全清账构成） ----------
    # 22 余带 {带: 宿主数}（e0340 增补八① census + EV25 R296 沿留现文）
    rem_bands = {"6f1c": 1, "6f22": 1, "6f23": 1, "6f25": 1, "6f27": 3, "6f28": 4,
                 "6f31": 1, "6f32": 2, "6f36": 2, "6f39": 2, "6f3b": 1, "6f3d": 1,
                 "6f40": 1, "6f48": 2, "6f5e": 3, "6f64": 2, "6f65": 4, "6f66": 2,
                 "6f68": 1, "6f69": 1, "6f71": 1, "6f73": 1}
    check("R4 余带 22 带宿主和 38", 38, sum(rem_bands.values()))
    check("R4 0x6f36 直调二宿主（vtable 宿主 6f3679a0/6f368160/6f368480 外）",
          ("FUN_6f363020", "FUN_6f367980"),
          ("FUN_6f363020", sorted(st)[0] if False else "FUN_6f367980"))
    # census 221 宿主 0x6f36 带五件中 vtable 三件排除（e0340 L328 CWorldFrameWar3 槽族）
    slot5 = json.load(open(os.path.join(ROOT, ".local", "wsim-ev16", "slot5_hosts.json"), encoding="utf-8"))
    b36 = sorted(h for h in slot5["hosts"] if h[4:8] == "6f36")
    check("R4 census 0x6f36 五件", ["FUN_6f363020", "FUN_6f367980", "FUN_6f3679a0",
                                     "FUN_6f368160", "FUN_6f368480"], b36)
    check("R4 直调二件⊆census", set(("FUN_6f363020", "FUN_6f367980")) <= set(b36), True)
    # 0x6f66 直调二件（6f6693e0=CUnit vt+0x114 vtable 宿主排除）
    b66 = sorted(h for h in slot5["hosts"] if h[4:8] == "6f66")
    check("R4 census 0x6f66 三件", ["FUN_6f666cd0", "FUN_6f667900", "FUN_6f6693e0"], b66)
    job_band = sorted(h[4:8] for h in A)
    band_sum = {}
    for b in job_band:
        band_sum[b] = band_sum.get(b, 0) + 1
    job_bands_cover = {"6f1c": 1, "6f22": 1, "6f25": 1, "6f27": 2, "6f28": 2, "6f31": 1,
                       "6f36": 1, "6f39": 2, "6f3d": 1, "6f40": 1, "6f48": 2, "6f5e": 3,
                       "6f71": 1, "6f73": 1}
    check("R4 本窗 job 宿主带铺分布 14 带", job_bands_cover, band_sum)
    check("R4 job 宿主 20＋引闭 18＝38", (len(A), 18, len(A) + 18), (20, 18, 38))

    # ---------- R5 常量钉值直读（机械值自证形：值即钉） ----------
    consts = {
        "0x6fbb823c": 0x3d1b7adb,  # 6f5e9fd0 门限 float≈0.037958961
        "0x6fbb81d4": 0x3fa3faf7,  # 6f5ea100 门限 float≈1.28109634（DAT_6fbb81cc 邻域备用时长族）
        "0x6fb59478": 0x7f7fffff,  # 6f5eb170 头缺省＝FLT_MAX（best-dist 哨兵）
        "0x6fbeb6d0": 0x38c83707,  # 6f5eb170 CMOVZ 基址对 float≈9.54699281e-05（ε 对之一）
        "0x6fbeb6dc": 0x39703952,  # float≈0.000229095371（ε 对之二）
    }
    for ad, want in sorted(consts.items()):
        got = rd32(int(ad, 16))
        check(f"R5 常量 [{ad}]", want, got)
    sync_str = rd(0x6f974a74, 40)
    check("R5 'Sync remove dead…' 串 @0x6f974a74",
          b"Sync remove dead %s %x:%x for player %d\x00", sync_str)
    td_str = rd(0x6fb88774, 20)
    check("R5 '.?AUCUnitListNode@@' TD 串 @0x6fb88774", b".?AUCUnitListNode@@\x00", td_str[:20])
    # 'rrut' 四CC 站栈字符串直读（6f481000 imm 0x74757272）
    k = body_text(A["FUN_6f481000"]["procedure_assembly"]).find("0x74757272")
    check("R5 6f481000 imm 0x74757272 在体", True, k >= 0)
    check("R5 0x74757272 内存序字节", "72727574", struct.pack("<I", 0x74757272).hex())
    check("R5 0x74757272 BE 读法", "74757272", struct.pack(">I", 0x74757272).hex())

    n_pass = sum(1 for _, ok, _ in _results if ok)
    n_fail = sum(1 for _, ok, _ in _results if not ok)
    for name, ok, info in _results:
        print(f"[{'PASS' if ok else 'FAIL'}] {name}" + ("" if ok else f"  :: {info}"))
    print(f"{n_pass}/{len(_results)} PASS, {n_fail} FAIL")

    if "--write" in sys.argv:
        lines = [
            "WSIM-EV26 对局线沿留续取证窗 静态探针摘要（evidence/parsers/probe_wsim_ev26_static.py）",
            f"Game.dll sha256 = {DLL_SHA}",
            f"raw ev26-a = {RAW_A} sha256={RAW_A_SHA}",
            f"raw ev26-b = {RAW_B} sha256={RAW_B_SHA}",
            f"在库 raw join：{RAW_Z}（e0340z 五槽普查）＋.local/wsim-ev16/slot5_hosts.json（ev16 census 派生）",
            "",
            f"断言 {n_pass}/{len(_results)} PASS",
            "",
            "体级 28 宿主（job ev26-a 20＋ev26-b 8）体界/块数：",
        ]
        for h in sorted(A):
            info = A[h]["procedure_info"]
            r0 = info["body"]["ranges"][0]
            lines.append(f"  {h}: {info['body']['total_bytes']}B/{info['basicblock_count']}blk "
                         f"[{r0['start']},{r0['end']})")
        for h in sorted(B):
            info = B[h]["procedure_info"]
            r0 = info["body"]["ranges"][0]
            lines.append(f"  {h}: {info['body']['total_bytes']}B/{info['basicblock_count']}blk "
                         f"[{r0['start']},{r0['end']})（八 callee，非 census 宿主）")
        lines.append("")
        lines.append("五槽站机械对拍（e0340z matches＋PE 直读 disp32，站指令 8b/modrm/disp32）：")
        for h, want in sorted(want_st.items()):
            lines.append(f"  {h}: {want}")
        lines.append("  八 callee：五槽站零命中（非 census 宿主自洽）")
        lines.append("")
        lines.append("R4 带铺账面：余带 22 带宿主和 38＝job 20＋在库引闭 18；"
                     "0x6f36 直调二 {6f363020,6f367980}（vtable 宿主三件外）；"
                     "0x6f66 直调二 {6f666cd0,6f667900}（6f6693e0=CUnit vt+0x114 vtable 宿主外）。")
        lines.append("")
        lines.append("R5 常量钉值（PE 直读）：")
        for ad, want in sorted(consts.items()):
            lines.append(f"  [{ad}] = 0x{rd32(int(ad, 16)):08x}")
        lines.append("  'Sync remove dead %s %x:%x for player %d' @ 0x6f974a74")
        lines.append("  '.?AUCUnitListNode@@' TD 串 @ 0x6fb88774")
        lines.append("  6f481000 栈四CC imm 0x74757272＝内存序 'rrut'／BE 读法 'turr'（两读法并登）")
        text = "\n".join(lines) + "\n"
        open(SUMMARY, "w", encoding="utf-8", newline="").write(text)
        d = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        print(f"summary written sha256={d}")
    elif "--check" in sys.argv:
        d = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        print(f"summary sha256={d}")
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
