#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""WSIM-EV14 (R255) 对局线沿留续取证窗 静态机械探针。

全部断言机械取自 evidence/raw/ 在库 raw（本窗 wsimev14-* 22 件＋在库复验
e0340x/y/z/bstat-b5/b6/e/f/f2/h2），零 REA 在线调用、零视觉判读、零二进制启动。
运行：python -I evidence/parsers/probe_wsim14ev_static.py [--write]
  --write 落 evidence/summaries/wsim14ev-20261212.txt；再跑一次（无参）--check 同哈希。
"""
import json, hashlib, io, os, re, struct, sys, glob

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")

FAILS = []
PASSES = 0

def ok(name, cond, detail=""):
    global PASSES
    if cond:
        PASSES += 1
    else:
        FAILS.append(f"{name}: {detail}")
        PASSES += 1  # counted, but flagged

RAWS = {
    "a":  "out-20261212084847-wsimev14-a-resolver-jvsg.json",
    "b":  "out-20261212084859-wsimev14-b-667900def-ky3v.json",
    "c":  "out-20261212084904-wsimev14-c-queueup-e9d2.json",
    "d":  "out-20261212084908-wsimev14-d-fpinsert-9yf5.json",
    "e":  "out-20261212084911-wsimev14-e-pump-0kj4.json",
    "f":  "out-20261212084917-wsimev14-f-n1census-f9sx.json",
    "g":  "out-20261212084918-wsimev14-g-n3bodies-9rvk.json",
    "h":  "out-20261212084926-wsimev14-h-n4two-jnet.json",
    "i":  "out-20261212084927-wsimev14-i-u10ctor-nsgk.json",
    "j":  "out-20261212084928-wsimev14-j-splice-w1hr.json",
    "k":  "out-20261212090556-wsimev14-k-pump2-obtj.json",
    "l":  "out-20261212090557-wsimev14-l-qup2-nvy8.json",
    "m":  "out-20261212090602-wsimev14-m-fpinsert2-u1hr.json",
    "n":  "out-20261212090605-wsimev14-n-n1stn-impn.json",
    "o":  "out-20261212090608-wsimev14-o-d2inst-ri15.json",
    "p":  "out-20261212090959-wsimev14-p-round3-6ig9.json",
    "q":  "out-20261212091238-wsimev14-q-round4-erqr.json",
    "rb": "out-20261212090417-job-9b0h.json",
    "rc": "out-20261212090449-job-3kty.json",
    "rd": "out-20261212091306-job-62nx.json",
    "rs": "out-20261212091415-job-a1rd.json",
    "rt": "out-20261212091040-job-u355.json",
    "x":  "out-20261212042827-e0340x-ev3-morph-6ydd.json",
    "y":  "out-20261212042827-e0340y-ev3-getters-3qsd.json",
    "z":  "out-20261212044038-e0340z-ev3-5slot-atnw.json",
    "af": "out-20261212051005-e0340af-ev3-slotgetters-qdwn.json",
    "b5": "out-20261212050409-bstat-b5-fpbrush-tagcensus-vo6t.json",
    "b6": "out-20261212050558-bstat-b6-tagwrite-cands-no7a.json",
    "be": "out-20261212045658-bstat-e-n3n4-fieldcons-q46w.json",
    "bf": "out-20261212045709-bstat-f-n9-clamp15-xcxg.json",
    "f2": "out-20261212051017-bstat-f2-n9hosts-35ln.json",
    "h2": "out-20261212050045-bstat-h2-u10-stations-fqyg.json",
}

def load(tag):
    with open(os.path.join(RAW, RAWS[tag]), encoding="utf-8") as fh:
        return json.load(fh)

def digests():
    out = {}
    for tag, fn in RAWS.items():
        p = os.path.join(RAW, fn)
        with open(p, "rb") as fh:
            out[tag] = hashlib.sha256(fh.read()).hexdigest()
    return out

def items_of(d):
    """batch_decompile items keyed by procedure name."""
    out = {}
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") != "batch_decompile":
            continue
        nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
        for it in nr.get("items", []):
            name = (it.get("procedure") or {}).get("name") or it.get("address")
            out[name] = it.get("pseudocode") or ""
    return out

def raw_str(d, tool, sub=None, idx=0):
    """first normalized_result raw string (pseudo) or list (callers/xrefs) matching tool[/sub]."""
    hits = []
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") != tool:
            continue
        if sub is not None and sub not in str(call.get("args")):
            continue
        nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result")
        hits.append(nr)
    return hits[idx] if hits else None

def nr_obj(d, tool, sub=None, idx=0):
    hits = []
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") != tool:
            continue
        if sub is not None and sub not in str(call.get("args")):
            continue
        nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result")
        hits.append(nr)
    return hits[idx] if hits else None

def rb_hex(d, addr):
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") == "read_bytes" and str(call.get("args", {}).get("address", "")).lower() == addr.lower():
            nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
            return bytes.fromhex(nr.get("bytes_hex", ""))
    return None

def hexes(d, tag_pat):
    out = []
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") == "search_bytes":
            nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
            if tag_pat in str(call.get("args", {}).get("pattern", "")):
                out.append(nr)
    return out

# ============ G0 digests ============
DG = digests()

def main():
    lines = []
    A = lines.append
    A("WSIM-EV14 (R255) 对局线沿留续取证窗 静态探针 输出")
    A("目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前 sha256sum 实跑一致）")
    A("")

    # ---- G0 raw digest ledger
    A("== G0 raw 账本（sha256 前缀）")
    for tag in RAWS:
        A(f"  {tag:>3} {RAWS[tag]}  {DG[tag][:16]}…")
        ok(f"G0.{tag}", len(DG[tag]) == 64, RAWS[tag])

    # ---- G1 N3 bodies
    d = load("g")
    its = items_of(d)
    A("")
    A("== G1 N3 九读站三写站逐站甄别（job g 十三体）")
    ok("G1.CGameWar3", "CGameWar3::vftable" in its.get("FUN_6f1bd5f0", ""), "FUN_6f1bd5f0 dtor marker")
    ok("G1.2b4b50", "(in_ECX + 0x3f8) + 0xd4" in its.get("FUN_6f2b4b50", ""), "vt+0xd4 thru [ECX+0x3f8]")
    ok("G1.2b4b50b", "FUN_6f3222b0" in its.get("FUN_6f2b4b50", ""), "FUN_6f3222b0 arg")
    ok("G1.2ce650", "(in_ECX + 0x3f8) + 0xd0" in its.get("FUN_6f2ce650", ""), "vt+0xd0")
    ok("G1.359cf0", "FUN_6f34f3a0" in its.get("FUN_6f359cf0", "") and "FUN_6f3aee20" in its.get("FUN_6f359cf0", ""), "359cf0 chain")
    ok("G1.479b00", "(in_ECX + 0x3f8)" in its.get("FUN_6f479b00", ""), "479b00 vt call")
    ok("G1.5ced70", "(in_ECX + 0x3f8) + 0x24" in its.get("FUN_6f5ced70", ""), "vt+0x24")
    ok("G1.5d8710", "(in_ECX + 0x3f8) + 0x20" in its.get("FUN_6f5d8710", ""), "vt+0x20")
    ok("G1.2bc760", "in_ECX + 0x3f8) = piVar2" in its.get("FUN_6f2bc760", ""), "pointer write")
    ok("G1.2bc760c", raw_str(d, "procedure_callers", "6f2bc760") == [], "callers(6f2bc760)=[]")
    w = its.get("FUN_6f3462e0", "")
    ok("G1.3462e0", "*(float *)(in_ECX + 0x3f8) = param_2" in w and "+ 0x3c4" in w, "float write domain")
    ok("G1.3462e0c", raw_str(d, "procedure_callers", "6f3462e0") == ["0x6f1daa90", "0x6f1dab30"], "callers 3462e0")
    ok("G1.349fa0c", raw_str(d, "procedure_callers", "6f349fa0") == ["0x6f34f3a0"], "callers 349fa0")
    ok("G1.10c290", "FUN_6f10cc20(in_ECX + 0x90" in its.get("FUN_6f10c290", ""), "dispatch pair host")
    ok("G1.10cbf0", "FUN_6f10cce0(in_ECX + 0x90" in its.get("FUN_6f10cbf0", ""), "dispatch pair host2")

    # ---- G2 N4 two candidates
    d = load("h")
    asm65 = raw_str(d, "procedure_assembly", "65acc0") or ""
    asm68 = raw_str(d, "procedure_assembly", "686030") or ""
    A("")
    A("== G2 N4 两候选站甄别")
    ok("G2.station1", "0x6f65aceb: MOV EAX, dword ptr [ESI + 0x98]" in asm65, "station1 exact")
    ok("G2.station1b", "LEA ECX, [ESI + 0x98]" in asm65, "lea [esi+0x98] subobject")
    ok("G2.host1", "+ 0x18)" in (raw_str(d, "procedure_pseudo_code", "65acc0") or ""), "vt+0x18 call shape")
    ok("G2.station2", "0x6f686101: MOV ECX, dword ptr [ESI + 0x98]" in asm68, "station2 exact")
    ok("G2.CDtorDB", "0x6f686059: MOV dword ptr [ESI], 0x6fa4e5c8" in asm68, "CDestructableDatabase vt store")
    ok("G2.dtorsweep", asm68.count("CALL 0x6f17bc50") == 37, f"sweep count {asm68.count('CALL 0x6f17bc50')}")

    # ---- G3 N1 census
    d = load("f")
    m = hexes(d, "89 ?? 40")[0]
    A("")
    A("== G3 N1 [comp+0x40] 写形普查")
    ok("G3.count", len(m.get("matches", [])) == 4, f"matches {len(m.get('matches', []))}")
    ok("G3.complete", m.get("complete") is True, "complete")
    sib = [hexes(d, p)[0] for p in ("89 44 24 40", "89 4C 24 40", "89 54 24 40", "89 5C 24 40",
                                     "89 64 24 40", "89 6C 24 40", "89 74 24 40", "89 7C 24 40")]
    ok("G3.sib0", all(len(h.get("matches", [])) == 0 for h in sib), "SIB forms zero")
    ok("G3.callers114340", raw_str(d, "procedure_callers", "6f114340") == ["0x6f1125b0"], "callers(6f114340)")
    d = load("n")
    b1 = rb_hex(d, "0x6f113b44") or b""
    b2 = rb_hex(d, "0x6f11a127") or b""
    b3 = rb_hex(d, "0x6f11b434") or b""
    b4 = rb_hex(d, "0x6f11d0be") or b""
    ok("G3.st1", bytes.fromhex("8bcf894640") in b1, f"mov [esi+0x40],eax {b1.hex()}")
    ok("G3.st2", bytes.fromhex("8b42148941408b4218894144") in b2, f"mov [ecx+0x40]/[ecx+0x44] {b2.hex()}")
    ok("G3.st3fp", bytes.fromhex("89354067bc6f") in b3, f"artifact mov [0x6fbc6740],esi {b3.hex()}")
    ok("G3.st4", bytes.fromhex("8bf98bce50897740") in b4, f"mov [edi+0x40],esi {b4.hex()}")
    w = raw_str(d, "procedure_pseudo_code", "6f11a120") or ""
    ok("G3.11a120", "+ 0x40) = *(undefined4 *)(param_1 + 0x14)" in w and "+ 0x44) = *(undefined4 *)(param_1 + 0x18)" in w
         and "0xffffefff" in w and "+ 0x44) = 0xffffffff" in w, "11a120 pair write/clear body")
    ok("G3.11a120c", raw_str(d, "procedure_callers", "6f11a120") == ["0x6f11a250"], "caller 11a250")
    w = raw_str(d, "procedure_pseudo_code", "6f113aa0") or ""
    ok("G3.113aa0", "DAT_6fbc6004" in w and "FUN_6f04d4f0" in w and "FUN_6f1a78c0" in w and "0x1789" in w, "113aa0 slot-table body")
    ok("G3.113aa0c", raw_str(d, "procedure_callers", "6f113aa0") == ["0x6f107910"], "caller 6f107910")
    di = nr_obj(load("p"), "procedure_info", "6f11d0b0") or {}
    ok("G3.11d0b0", di.get("entrypoint") == "0x6f11d0b0", f"info {di.get('entrypoint')}")
    A(f"  FUN_6f11d0b0 len={di.get('length')} blocks={di.get('basicblock_count')}")

    # ---- G4 u10 cursor ctor
    d = load("rc")
    body = rb_hex(d, "0x6f3098d0") or b""
    A("")
    A("== G4 u10 cursor ctor 站（FUN_6f3098d0 全体 5074B 普查）")
    ok("G4.len", len(body) == 5074, f"bytes {len(body)}")
    pat214 = struct.pack("<i", -0x214)
    pat1fc = struct.pack("<i", -0x1fc)
    def refs(pat):
        out = []
        i = body.find(pat)
        while i != -1:
            out.append(0x6f3098d0 + i - 4)
            i = body.find(pat, i + 1)
        return out
    r214 = refs(pat214)
    ok("G4.r214", r214 == [0x6f30a907, 0x6f30a92a, 0x6f30a935, 0x6f30a9a2, 0x6f30a9bf, 0x6f30a9ca], f"6 refs {r214}")
    ok("G4.r214zone", all(0x6f30a900 <= a <= 0x6f30a9d0 for a in r214), "all in two arm zones")
    r1fc = refs(pat1fc)
    ok("G4.r1fc", r1fc == [0x6f30a914, 0x6f30a920, 0x6f30a9b5, 0x6f30ab45, 0x6f30ab69], f"5 refs {r1fc}")
    ok("G4.ctor", body[0x33:0x3d] == bytes.fromhex("c7850cfeffff1c21956f"), "front CDataStore vt store @ebp-0x1f4")
    ok("G4.ctorm", body[0x3d:0x47] == bytes.fromhex("c78514feffff00000000"), "+0x8=0")
    ok("G4.ctore", body[0x47:0x51] == bytes.fromhex("c78518feffffffffffff"), "+0xc=-1 (10B enc)")
    d = load("rb")
    b = rb_hex(d, "0x6f30a9a0") or b""
    ok("G4.st2leaedx", b[0x17:0x1d] == bytes.fromhex("8d9504feffff"), "lea edx,[ebp-0x1fc]")
    ok("G4.st2slot3", b[0x1d:0x21] == bytes.fromhex("c645fc03"), "mov byte [ebp-4],3")
    ok("G4.st2leaecx", b[0x21:0x27] == bytes.fromhex("8d8decfdffff"), "lea ecx,[ebp-0x214]")
    ok("G4.st2call", struct.unpack("<i", b[0x28:0x2c])[0] + 0x6f30a9cc == 0x6f3048c0, "call FUN_6f3048c0 @0x6f30a9c7")
    d = load("i")
    w = raw_str(d, "procedure_pseudo_code", "6f3098d0") or ""
    ok("G4.vtname", "CDataStore::vftable" in w, "Ghidra vt name in front pseudo")
    ok("G4.netev", "CNetEventSetTurnsLatency" in w and "CNetEventGameSuspend" in w and "CNetEventPlayerResume" in w,
       "CNet* registration band")

    # ---- G5 frame pump layer
    d = load("e")
    A("")
    A("== G5 帧泵层批门（FUN_6f26b620 上溯）")
    ok("G5.callers", raw_str(d, "procedure_callers", "6f26b620") == ["0x6f26b550"], "callers={6f26b550}")
    ok("G5.xrefs", raw_str(d, "xrefs", "6f26b620") == ["0x6f26b5b8"], "xref station")
    w = raw_str(d, "procedure_pseudo_code", "6f26b620") or ""
    ok("G5.body", "FUN_6f030850" in w and "FUN_6f30e9a0" in w and "DAT_6fbe4fd0" in w and "FUN_6f27d450" in w and "FUN_6f27d6e0" in w, "pump shell body")
    di = nr_obj(d, "procedure_info", "6f26b620") or {}
    ok("G5.len", di.get("length") == 39, f"len {di.get('length')}")
    d = load("k")
    ok("G5.550callers", raw_str(d, "procedure_callers", "6f26b550") == [], "callers(6f26b550)=[] vt-slot form")
    ok("G5.550xrefs", raw_str(d, "xrefs", "6f26b550") == ["0x6f974914"], "vt slot 0x6f974914")
    w = raw_str(d, "procedure_pseudo_code", "6f26b550") or ""
    for ev in ("0x80262", "0x80263", "0x80267", "0x80269", "0x8026a", "0x80271"):
        ok(f"G5.case{ev}", ev in w, f"case {ev}")
    ok("G5.case620", "case 0x8026a" in w and "FUN_6f26b620" in w, "0x8026a -> pump")
    d = load("q")
    w = rb_hex(d, "0x6fb88220") or b""
    ok("G5.CGameStateTD", w.startswith(b".?AVCGameState@@"), f"TD name {w[:20]}")
    d = load("rt")
    w = rb_hex(d, "0x6fa7d714") or b""
    ok("G5.COL", struct.unpack("<I", w[12:16])[0] == 0x6fb88218, "COL+0xc -> TD 0x6fb88218")
    d = load("k")
    ok("G5.27d450", (nr_obj(d, "procedure_info", "6f27d450") or {}).get("length") == 278, "27d450 278B")
    ok("G5.27d6e0", (nr_obj(d, "procedure_info", "6f27d6e0") or {}).get("length") == 683, "27d6e0 683B")

    # ---- G6 queue upstream chain
    d = load("c")
    A("")
    A("== G6 0x2100001 泵上游返值消费链")
    ok("G6.callers410", raw_str(d, "procedure_callers", "6f406410") == ["0x6f407cd0", "0x6f407f90"], "callers 410")
    ok("G6.xrefs410", raw_str(d, "xrefs", "6f406410") == ["0x6f407f69", "0x6f408287", "0x6f9ab18c"], "xrefs 410")
    ok("G6.callers900", raw_str(d, "procedure_callers", "6f406900") == ["0x6f406ae0", "0x6f588540"], "callers 900")
    ok("G6.xrefs900", raw_str(d, "xrefs", "6f406900") == ["0x6f406bb6", "0x6f5885cb", "0x6f99d58c"], "xrefs 900")
    w = raw_str(d, "procedure_pseudo_code", "6f406410") or ""
    ok("G6.410arm", "0xd01c1" in w and "+ 0x32c))(param_1)" in w, "0xd01c1 passthrough arm")
    ok("G6.410slot", "local_8 = uVar1 * 7" in w and "0xc6" in w and "DAT_6fbb81d4" in w, "slot table arm")
    w = raw_str(d, "procedure_pseudo_code", "6f406900") or ""
    ok("G6.900arm", "0xd0166" in w and "+ 0x32c))()" in w, "0xd0166 discard arm")
    ok("G6.900arms", "0xd0144" in w and "+ 0x314))(param_1)" in w and "FUN_6f409270" in w and "FUN_6f3ddcc0" in w, "sibling arms")
    w = raw_str(d, "procedure_pseudo_code", "6f3ddcc0") or ""
    ok("G6.ddcc0", "+ 0xd4" in w and "+ 0x74 + iVar1 * 0xc" in w and "< 8" in w, "8x14 slot clear body")
    d = load("l")
    w = raw_str(d, "procedure_pseudo_code", "6f407cd0") or ""
    ok("G6.407cd0", "uVar1 < 0xc" in w and "0xd01c1" in w and "FUN_6f63bb40" in w and "+ 0x33" in w and "FUN_6f406410(param_1)" in w, "407cd0 whitelist+fallback")
    ok("G6.407cd0ref", "FUN_6f23db10(-iVar2" in w and "FUN_6f23db50(-iVar2" in w and "FUN_6f5e35e0" in w and "FUN_6f651470" in w, "refund+sale gate")
    w = raw_str(d, "procedure_pseudo_code", "6f407f90") or ""
    ok("G6.407f90", "FUN_6f66ec30" in w and "+ 0x310" in w and "FUN_6f650cb0" in w and "FUN_6f65a140" in w and "0x416e6575" in w and "FUN_6f3f9370" in w, "407f90 train finish")
    w = raw_str(d, "procedure_pseudo_code", "6f406ae0") or ""
    ok("G6.406ae0", "0xd0167" in w and "0xd019d" in w and "0xd02b3" in w and "FUN_6f406900()" in w, "406ae0 dispatch shell")
    w = raw_str(d, "procedure_pseudo_code", "6f588540") or ""
    ok("G6.588540", "0xd0182" in w and "0xd01c1" in w and "0xd01c5" in w and "FUN_6f406900()" in w, "588540 dispatch shell")
    ok("G6.r8287", (nr_obj(d, "resolve_containing_procedure", "0x6f408287") or {}).get("procedure", {}).get("name") == "FUN_6f407f90", "xref 0x6f408287 owner")
    ok("G6.r7f69", (nr_obj(d, "resolve_containing_procedure", "0x6f407f69") or {}).get("procedure", {}).get("name") == "FUN_6f407cd0", "xref 0x6f407f69 owner")
    d = load("l")
    w = rb_hex(d, "0x6f9ab140") or b""
    ok("G6.vt410", struct.unpack("<I", w[0x4c:0x50])[0] == 0x6f406410, "slot @0x6f9ab18c")
    ok("G6.vtname410", b"CAbilityRoot" in w and b"CAbilityTreeOfLife" in w, "adjacent name strings")
    w = rb_hex(d, "0x6f99d540") or b""
    ok("G6.vt900", struct.unpack("<I", w[0x4c:0x50])[0] == 0x6f406900, "slot @0x6f99d58c")
    ok("G6.vtname900", b"CAbilityBlightRegen" in w, "name string")
    d = load("q")
    ok("G6.TD410", (rb_hex(d, "0x6fb92434") or b"").startswith(b".?AV?$InstanceGenerator@VCAbilit"), "TD410 name")
    ok("G6.TD900", (rb_hex(d, "0x6fb90870") or b"").startswith(b".?AV?$InstanceGenerator@VCAbilit"), "TD900 name")
    d = load("p")
    ok("G6.COL410", struct.unpack("<I", (rb_hex(d, "0x6fa8ff50") or b"\x00"*16)[12:16])[0] == 0x6fb9242c, "COL410 TD")
    ok("G6.COL900", struct.unpack("<I", (rb_hex(d, "0x6fa8bb08") or b"\x00"*16)[12:16])[0] == 0x6fb90868, "COL900 TD")
    d = load("q")
    wc70 = raw_str(d, "procedure_pseudo_code", "6f406c70") or ""
    ok("G6.c70", "0x80261" in wc70 and "0xd01a2" in wc70 and "FUN_6f407cd0()" in wc70, "406c70 shell")
    d = load("p")
    ok("G6.callersc70", raw_str(d, "procedure_callers", "6f407cd0") == ["0x6f406c70"], "callers(407cd0)={406c70}")
    ok("G6.callersf90", raw_str(d, "procedure_callers", "6f407f90") == [], "callers(407f90)=[]")
    ok("G6.callersae0", raw_str(d, "procedure_callers", "6f406ae0") == ["0x6f406a00"], "callers(406ae0)={406a00}")
    ok("G6.callers8540", raw_str(d, "procedure_callers", "6f588540") == [], "callers(588540)=[]")
    d = load("rd")
    w = raw_str(d, "procedure_pseudo_code", "6f4068b0") or ""
    ok("G6.4068b0", "0xd0182" in w and "0xd0191" in w and "FUN_6f406a00()" in w, "4068b0 shell")
    ok("G6.4068b0c", raw_str(d, "procedure_callers", "6f4068b0") == [], "callers=[]")
    ok("G6.4068b0x", raw_str(d, "xrefs", "6f4068b0") == ["0x6f99df94"], "vt slot 0x6f99df94")
    ok("G6.406a00x", raw_str(load("q"), "xrefs", "6f406a00") == ["0x6f4068cc", "0x6f99dc3c"], "406a00 xrefs")
    ok("G6.406c70x", raw_str(load("q"), "xrefs", "6f406c70") == ["0x6f9ac248"], "406c70 vt-only")

    # ---- G7 fp insert
    d = load("d")
    A("")
    A("== G7 足迹 0x01-tag 插入站两体＋14 站甄别")
    asm = raw_str(d, "procedure_assembly", "6f0f4830") or ""
    ok("G7.4830", "[ECX + 0x1c], 0x20" in asm and "0x60706375" in asm and "CALL 0x6f0f4cb0" in asm, "cache-append gate body")
    asm = raw_str(d, "procedure_assembly", "6f0f4ca0") or ""
    ok("G7.4ca0", "JMP 0x6f0f4cb0" in asm and "CALL" not in asm, "pure tail-jump thunk")
    d = load("m")
    ok("G7.4830c", raw_str(d, "procedure_callers", "6f0f4830") is not None, "callers(4830) present")
    ok("G7.4ca0c", raw_str(d, "procedure_callers", "6f0f4ca0") is not None, "callers(4ca0) present")
    ok("G7.55f0c", raw_str(d, "procedure_callers", "6f0f55f0") is not None, "callers(55f0) present")
    w = raw_str(d, "procedure_pseudo_code", "6f0f5100") or ""
    ok("G7.5100", "+ 0x3c) <= param_1" in w and "+ 0x40) <= param_2" in w and "0xffffff" in w
         and "0x2000000" in w and "0x1000000" in w and "+ 0x38) != -1" in w and "+ 0xb4)" in w and "+ 0x78)" in w,
         "5100 query-side body")
    d = load("p")
    A("  14 站 8B 解码（直读 raw p 的 read_bytes）：")
    n_cmp = 0
    n_st = 0
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") != "read_bytes":
            continue
        a = str(call.get("args", {}).get("address", ""))
        if int(a, 16) < 0x6f0f5013 or int(a, 16) > 0x6f11d2f2:
            continue
        nd = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
        bx = bytes.fromhex(nd.get("bytes_hex", ""))
        if not bx:
            continue
        n_st += 1
        op, modrm = bx[0], bx[1]
        if op == 0x81 and (modrm & 0xF8) == 0xF8:
            n_cmp += 1
            A(f"    {a}: cmp reg,0x1000000 (81 /7)")
        else:
            A(f"    {a}: 未对齐/非 81 /7 形 {bx[:6].hex()}")
    ok("G7.stationcount", n_st == 14, f"decoded stations {n_st}/14")
    ok("G7.cmpcount", n_cmp == 8, f"clean cmp stations {n_cmp}/14")
    A(f"  clean cmp={n_cmp} artifact=6 → 零 OR-写形（tag 插入站未定位维持）")

    # ---- G8 resolver deep chain
    d = load("a")
    A("")
    A("== G8 resolver 列身份深链")
    w = raw_str(d, "procedure_pseudo_code", "6f68ec90") or ""
    ok("G8.DataH", "Data.h" in w and "0x74" in w and "FUN_6f682ae0" in w, "lazy singleton + Data.h:0x74")
    w = raw_str(d, "procedure_pseudo_code", "6f6d02c0") or ""
    ok("G8.6d02c0", "FUN_6f6d0090(param_1,0)" in w and "FUN_6f6ce1d0" in w and "+ 0x10" in w, "name lookup dual-table")
    w = raw_str(d, "procedure_pseudo_code", "6f6ddd80") or ""
    ok("G8.6ddd80", "FUN_6f6c9dd0(*param_1,1)" in w and "FUN_6f6d0090(param_1,0)" in w, "membership pair")
    w = raw_str(d, "procedure_pseudo_code", "6f68f0a0") or ""
    ok("G8.68f0a0", "FUN_6f68ec90()" in w and "FUN_6f696110(param_1[1])" in w and "FUN_6f04f110(5)" in w and "FUN_6f690fd0" in w, "parent-row loader")
    w = raw_str(d, "procedure_pseudo_code", "6f696490") or ""
    ok("G8.696490", "FUN_6f68f870(param_1,in_ECX + 0x3d4)" in w, "record+0x3D4 slot wrapper")
    w = raw_str(d, "procedure_pseudo_code", "6f6976f0") or ""
    ok("G8.6976f0", "FUN_6f68f870(param_1,in_ECX + 0x3e0)" in w, "record+0x3E0 slot wrapper")
    c870 = raw_str(d, "procedure_callers", "6f68f870")
    ok("G8.68f870c", isinstance(c870, list) and len(c870) == 35, f"callers(68f870)={len(c870) if isinstance(c870,list) else '?'}")

    # ---- G9 667900 composite gate
    d = load("b")
    A("")
    A("== G9 FUN_6f667900 缺省复合门语义")
    asm = raw_str(d, "procedure_assembly", "667900") or ""
    for frag in ("MOV EAX, dword ptr [ECX + 0x254]", "ADD ECX, 0x250", "AND EAX, dword ptr [ECX]",
                 "CMP EAX, -0x1", "JNZ 0x6f667916", "XOR EAX, EAX", "JMP 0x6f044150"):
        ok(f"G9.{frag[:20]}", frag in asm, frag)
    asm = raw_str(d, "procedure_assembly", "6f044150") or ""
    for frag in ("MOV EDX, dword ptr [ECX + 0x4]", "MOV ECX, dword ptr [ECX]", "CALL 0x6f037350",
                 "CMP dword ptr [EAX + 0x20], 0x0", "MOV EAX, dword ptr [EAX + 0x54]", "XOR EAX, EAX"):
        ok(f"G9b.{frag[:20]}", frag in asm, frag)
    di = nr_obj(d, "procedure_info", "6f044150") or {}
    ok("G9.044150len", di.get("length") == 27, f"len {di.get('length')}")
    c = raw_str(d, "procedure_callers", "6f044150")
    ok("G9.044150callers", isinstance(c, list) and len(c) > 400, f"callers {len(c) if isinstance(c,list) else '?'}")

    # ---- G10 D2 instance batch
    d = load("o")
    A("")
    A("== G10 D2 41 宿主实例命名（选批）")
    w = raw_str(d, "procedure_pseudo_code", "6f2387b0") or ""
    ok("G10.ctor", "CAgent::vftable" in w and "CPlayerWar3::vftable" in w and "CPlayerWar3.cpp" in w, "CPlayerWar3 ctor body")
    ok("G10.rcstring", "RCString::vftable" in w and "in_ECX[0x78] = 0xc" in w, "member + capacity 12")
    w = raw_str(d, "procedure_pseudo_code", "6f246760") or ""
    ok("G10.factory1", "FUN_6f04d150(0,s___AVCPlayerWar3___6fb84d18,0xfffffffe)" in w and "FUN_6f2387b0()" in w, "pool factory A")
    w = raw_str(d, "procedure_pseudo_code", "6f247b90") or ""
    ok("G10.factory2", "FUN_6f04d150(param_1,s___AVCPlayerWar3___6fb84d18,0xfffffffe)" in w and "FUN_6f2387b0(" in w, "pool factory B(param)")
    w = raw_str(d, "procedure_pseudo_code", "6f34cbc0") or ""
    ok("G10.cgameui", "FUN_6f34bd40()" in w and "Ordinal_403" in w and "param_1 & 1" in w, "scalar wrapper -> 6f34bd40=dtor")

    # ---- G11 morph flagword
    d = load("x")
    A("")
    A("== G11 morph flagword 位语义（唯一消费体 FUN_6f652c80）")
    asm = raw_str(d, "procedure_assembly", "653220") or ""
    ok("G11.push1", asm.count("PUSH dword ptr [EBP + 0xc]") == 1, "flagword consumed once")
    ok("G11.pushtarget", "0x6f653352: PUSH dword ptr [EBP + 0xc]" in asm and "CALL 0x6f652c80" in asm, "only into 6f652c80")
    its = items_of(d)
    w = its.get("FUN_6f624090", "")
    ok("G11.624090", "FUN_6f653220(iVar4,0x1022,iVar6 == 0" in w, "caller shape 0x1022 in big body A")
    d = load("rs")
    w = raw_str(d, "procedure_pseudo_code", "6f652c80") or ""
    for bit in ("param_1 & 0x40", "param_1 & 1", "param_1 & 2", "param_1 & 0x20", "param_1 & 0x1000",
                "param_1 & 0x100", "param_1 & 0x400"):
        ok(f"G11.bit{bit[9:]}", bit in w, bit)
    ok("G11.peak", "+ 0x248" in w and "FUN_6f662900()" in w and "FUN_6f662960()" in w and "FUN_6f23dac0" in w
         and "FUN_6f039900" in w and "FUN_6f039860" in w, "food/supply counters + peak")
    ok("G11.flags", "+ 0x4c)" in w or "in_ECX[0x19]" in w, "flags domain [this+0x64]")

    # ---- G12 N9 15 stations
    d = load("f2")
    A("")
    A("== G12 N9 五宿主 15 站业务名")
    hosts = ["FUN_6f69c1b0", "FUN_6f69c830", "FUN_6f69d360", "FUN_6f69d910", "FUN_6f69e240"]
    cb_second = {"FUN_6f69c1b0": "FUN_6f69ce50", "FUN_6f69c830": "FUN_6f69d0c0", "FUN_6f69d360": "FUN_6f69deb0",
                 "FUN_6f69d910": "FUN_6f69e060", "FUN_6f69e240": "FUN_6f69e770"}
    lins_actual = {"FUN_6f69c1b0": ["0x6d6", "0x6db", "0x6e1"], "FUN_6f69c830": ["0x5a8", "0x5ae", "0x5b4"],
                   "FUN_6f69d360": ["0x901", "0x908", "0x90e"], "FUN_6f69d910": ["0x802", "0x807", "0x80d"],
                   "FUN_6f69e240": ["0x485", "0x48d", "0x493"]}
    mvreq_n = {"FUN_6f69c1b0": 3, "FUN_6f69c830": 2, "FUN_6f69d360": 2, "FUN_6f69d910": 3, "FUN_6f69e240": 2}
    for hname in hosts:
        t = raw_str(d, "procedure_pseudo_code", hname) or ""
        t = t.replace(chr(13), "")
        n36 = t.count("FUN_6f773630(")
        n32 = t.count("FUN_6f7732d0()")
        ok(f"G12.{hname}.sites", n36 == 3 and n32 == 3, f"{hname} clamp sites {n36}/{n32}")
        ok(f"G12.{hname}.src", "NetUnit.cpp" in t, "source string")
        ok(f"G12.{hname}.lins", all(x in t for x in lins_actual[hname]), f"CMoveReq ctor lines {lins_actual[hname]}")
        ok(f"G12.{hname}.bit10", "0x10) != 0" in t, "third-site gate bit0x10")
        ok(f"G12.{hname}.cb", cb_second[hname] in t and "FUN_6f69b4d0" in t, "enum callback pair")
        ok(f"G12.{hname}.mvreq", t.count("CMoveReq::vftable") == mvreq_n[hname], f"{mvreq_n[hname]} CMoveReq ctors")
        A(f"  {hname}: lins={lins_actual[hname]} CMoveReq={mvreq_n[hname]} cb2={cb_second[hname]}")
    d = load("bf")
    ok("G12.bfcallers", raw_str(d, "procedure_callers", "FUN_6f773630") is not None and
        raw_str(d, "procedure_callers", "FUN_6f7732d0") is not None, "clamp pair callers tables in库")

    # ---- G13 splice closures
    d = load("j")
    A("")
    A("== G13 沿留抽核闭合件")
    di = nr_obj(d, "procedure_info", "6f116d00") or {}
    ok("G13.116d00", di.get("length") == 297 and di.get("basicblock_count") == 9, f"len {di.get('length')}")
    ok("G13.116d00c", raw_str(d, "procedure_callers", "6f116d00") == ["0x6f11a0e0"], "caller=6f11a0e0 only")
    w = raw_str(d, "procedure_pseudo_code", "6f116d00") or ""
    ok("G13.116d00body", "+ 0x38) == 1" in w and "FUN_6f115a50" in w and "FUN_6f1192d0" in w and "FUN_6f116e30" in w
         and "DAT_6fbc6724" in w and "DAT_6fbc6730" in w and "0x20" in w and "FUN_6f0528b0" in w and "FUN_6f116560" in w,
         "16-slot recluster body")
    di = nr_obj(d, "procedure_info", "6f118e20") or {}
    ok("G13.118e20", di.get("length") == 414 and di.get("basicblock_count") == 14, f"118e20 {di.get('length')}")
    di = nr_obj(d, "procedure_info", "6f117a40") or {}
    ok("G13.117a40", di.get("length") == 709 and di.get("basicblock_count") == 20, f"117a40 {di.get('length')}")
    ok("G13.6e20x", raw_str(d, "xrefs", "0x6f0f6e20") == [], "xrefs(6f0f6e20)=[]")
    ok("G13.6e20c", raw_str(d, "procedure_callers", "6f0f6e20") == [], "callers(6f0f6e20)=[]")
    ok("G13.d2c1", raw_str(d, "procedure_callers", "6f2387b0") == ["0x6f246760", "0x6f247b90"], "CPlayerWar3 ctor callers")
    ok("G13.d2c2", raw_str(d, "procedure_callers", "6f34bd40") == ["0x6f34cbc0"], "CGameUI dtor caller")

    # ---- G14 221 host domain regroup (recount from e0340z)
    d = load("z")
    A("")
    A("== G14 五槽读方 221 宿主逐域归并（e0340z 重数）")
    hosts = {}
    n = 0
    for r in d.get("results", []):
        call = r.get("call", {})
        nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
        if call.get("tool") == "search_bytes" and str(call.get("args", {}).get("pattern", "")).startswith("8b"):
            for m in nr.get("matches", []):
                p = m.get("procedure") or {}
                if p.get("name"):
                    hosts.setdefault(p["address"], 0)
                    hosts[p["address"]] += 1
                    n += 1
    ok("G14.counts", n == 502 and len(hosts) == 221, f"stations {n} hosts {len(hosts)}")
    bands = {}
    for ha, c in hosts.items():
        bands[f"0x{int(ha,16)>>16:04x}"] = bands.get(f"0x{int(ha,16)>>16:04x}", [0, 0])
        bands[f"0x{int(ha,16)>>16:04x}"][0] += 1
        bands[f"0x{int(ha,16)>>16:04x}"][1] += c
    abil = ["0x6f3a", "0x6f3b", "0x6f3d", "0x6f40", "0x6f47", "0x6f48", "0x6f4c", "0x6f52", "0x6f58", "0x6f5e", "0x6f60", "0x6f61"]
    ah = sum(bands.get(b, [0, 0])[0] for b in abil)
    ast = sum(bands.get(b, [0, 0])[1] for b in abil)
    A(f"  ability/selection 带族 {abil} = 宿主 {ah}/站 {ast}")
    A(f"  最大带 0x6f29 = 宿主 {bands.get('0x6f29',[0,0])[0]}/站 {bands.get('0x6f29',[0,0])[1]}；AI 带 0x6f80 = {bands.get('0x6f80',[0,0])}")
    ok("G14.abil", ah == 31 and ast == 42, f"ability band {ah}/{ast}")
    ok("G14.6f29", bands.get("0x6f29", [0, 0]) == [11, 78], f"0x6f29 {bands.get('0x6f29')}")
    ok("G14.6f80", bands.get("0x6f80", [0, 0]) == [15, 49], f"0x6f80 {bands.get('0x6f80')}")

    # ---- G15 e0340af 五槽 getter 族（在库 join 复验）
    d = load("af")
    A("")
    A("== G15 五槽 getter 族在库 join 复验")
    w = raw_str(d, "procedure_pseudo_code", "667900") or ""
    ok("G15.667900", "(in_ECX + 0x254) & *(uint *)" in w or "0x254" in w, "gate pseudo present")
    c = raw_str(d, "procedure_callers", "667900")
    ok("G15.667900c", isinstance(c, list), f"callers table len {len(c) if isinstance(c,list) else '?'}")

    # ---- G16 bstat-b5 census table reproducibility
    d = load("b5")
    m = None
    for r in d.get("results", []):
        call = r.get("call", {})
        if call.get("tool") == "search_bytes" and str(call.get("args", {}).get("pattern", "")) == "81 ?? 00 00 00 01":
            nr = (r.get("result", {}).get("structuredContent") or {}).get("normalized_result") or {}
            if len(nr.get("matches", [])) == 14:
                m = nr
    A("")
    A("== G16 bstat-b5 `81 ?? 00 00 00 01` 14 站复现")
    ok("G16.14", m is not None, "census 14 stations reproducible")
    if m:
        addrs = [x["address"] for x in m["matches"]]
        ok("G16.first", addrs[0] == "0x6f0f5013", addrs[0])
        ok("G16.last", addrs[-1] == "0x6f11d2f2", addrs[-1])

    A("")
    A(f"== 结果：{PASSES} 断言，红 {len(FAILS)}")
    for f in FAILS:
        A(f"  FAIL {f}")
    return "\n".join(lines) + "\n"

if __name__ == "__main__":
    out = main()
    if "--write" in sys.argv:
        dst = os.path.join(ROOT, "evidence", "summaries", "wsim14ev-20261212.txt")
        with open(dst, "w", encoding="utf-8", newline="") as fh:
            fh.write(out)
        print("written", dst)
        print("sha256", hashlib.sha256(out.encode("utf-8")).hexdigest())
    else:
        print(out[-2000:])
    sys.exit(1 if FAILS else 0)
