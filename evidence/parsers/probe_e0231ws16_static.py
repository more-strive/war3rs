#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""probe_e0231ws16_static.py — WSIM-EV5 对局线纯取证窗（E-0231 增补 WS16–WS20 / E-0267 增补 c）

静态自检探针：读 evidence/raw/ 六件 WSIM-EV5 raw，逐面断言钉值；--write 生成确定性摘要
（evidence/summaries/e0231-ws16-static.txt，LF 归一）。双跑同哈希纪律。

面归属：
  WS16 ① FUN_6f042b10 除32位门展开＋rect→格域链 asm 级（原「clamp 公式组」正名）
  WS17 ② 重建体 FUN_6f035f30 双宿主（AGILE_DATA 析构体 / 增量冲刷壳）冲刷触发语境
  WS18 ③ 'lga+' 对象解析链六体（037350/108280/0f96d0/0f9680/047290/02ec70）
  WS19 ④ comp 池 tag 键对 0x3e202062/0x3e70726a 消费面（桩表定谳）
  WS20 ⑤ 重臂族四体字节级同构（机械对拍）

期望值来源：raw 内 Ghidra asm/pseudo 与 read_bytes 字节（不取自任何产品实现）；
语义锚引用在档 E-0250G（地图矩形 Booty Bay 四角）、E-0327 C7.4/C7.5（emu 站）、
E-0314（逆变换）、TIMER-EV3（软减语义 EM2）。

用法：
  python -I evidence/parsers/probe_e0231ws16_static.py            # 自检
  python -I evidence/parsers/probe_e0231ws16_static.py --write    # 自检+写摘要
  python -I evidence/parsers/probe_e0231ws16_static.py --check    # 自检+与摘要比哈希
"""
import hashlib
import json
import os
import struct
import sys

RAW = "evidence/raw"
SUMMARY = "evidence/summaries/e0231-ws16-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAW_FILES = [
    "out-20261211023638-ws16-a-rect-origin-cf0n.json",
    "out-20261211023822-ws16-b-flushcallers-iiso.json",
    "out-20261211023823-ws16-c-lgachain-7ksg.json",
    "out-20261211023933-ws16-d-rearm-zc2g.json",
    "out-20261211025516-ws16-e-followup-3xzz.json",
    "out-20261211025609-ws16-f-unktag-sx4b.json",
    "out-20261211030338-ws16-g-ispoint-952o.json",
]

_checks = [0, 0]  # pass, fail
_lines = []


def check(label, cond, detail=""):
    if cond:
        _checks[0] += 1
    else:
        _checks[1] += 1
        _lines.append("FAIL %s %s" % (label, detail))


def out(line):
    _lines.append(line)


def load_raw(name):
    d = json.load(open(os.path.join(RAW, name), encoding="utf-8"))
    calls = []
    for r in d["results"]:
        call = r["call"]
        res = r["result"]
        sc = res.get("structuredContent", {})
        text = None
        for c in res.get("content", []):
            if c.get("type") == "text":
                text = c["text"]
        try:
            payload = json.loads(text) if text else None
        except Exception:
            payload = None
        digest = sc.get("subject", {}).get("digest", {}).get("sha256")
        calls.append({"tool": call.get("tool") or call.get("name"),
                      "args": call.get("args"), "payload": payload, "digest": digest})
    return calls


def items_of(payload):
    """flatten batch_decompile payload into procedure items"""
    found = []

    def rec(o):
        if isinstance(o, dict):
            if "procedure" in o and "pseudocode" in o:
                found.append(o)
            for v in o.values():
                rec(v)
        elif isinstance(o, list):
            for v in o:
                rec(v)

    rec(payload)
    return found


def get_body(calls, tool, address):
    for c in calls:
        if c["tool"] != tool:
            continue
        if tool == "batch_decompile":
            for it in items_of(c["payload"]):
                if str(it["procedure"].get("address", "")).lower() == address.lower():
                    return it.get("pseudocode", ""), it["procedure"]
        elif tool == "procedure_assembly":
            nr = c["payload"]["normalized_result"]
            if nr.startswith(address):
                return nr, None
        elif tool == "read_bytes":
            nr = c["payload"]["normalized_result"]
            if isinstance(nr, str):
                nr = json.loads(nr)
            if int(nr["address"], 16) == int(address, 16):
                return bytes.fromhex(nr["bytes_hex"]), nr
        elif tool in ("procedure_callers", "xrefs", "procedure_info", "resolve_containing_procedure"):
            params = c["payload"].get("parameters", {})
            if address is not None:
                pv = str(params.get("procedure", params.get("address", "")))
                if pv.lower() != address.lower():
                    continue
            nr = c["payload"].get("normalized_result")
            if isinstance(nr, str):
                nr = json.loads(nr)
            return nr, params
    return None, None


# ---------------------------------------------------------------- S0 subjects
def s0_subjects():
    for name in RAW_FILES:
        path = os.path.join(RAW, name)
        blob = open(path, "rb").read()
        sha = hashlib.sha256(blob).hexdigest()
        out("S0 raw %s sha256=%s bytes=%d" % (name, sha, len(blob)))
        calls = load_raw(name)
        for c in calls:
            if c["payload"] is None or (isinstance(c["payload"], dict) and "error" in c["payload"]):
                # by-design error responses (e.g. procedure_callers on the
                # non-procedure stub 0x6f1004c0) carry no subject envelope
                out("S0 skip error-response call %s/%s" % (name, c["tool"]))
                continue
            check("S0.subject %s/%s" % (name, c["tool"]),
                  c["digest"] == GAME_DLL_SHA, "got %r" % (c["digest"],))
    return {name: load_raw(name) for name in RAW_FILES}


# ------------------------------------------------------- S1 WS16-1 rect chain
M32 = 0xFFFFFFFF


def sar31(x):
    return -1 if (x >> 31) & 1 else 0


def div32_gate_bits(v):
    s = (v + 0xFD000000) & M32
    t = s ^ v
    m = (~sar31(t)) & M32
    return (m & ((v + 0xFD800000) & M32))


def fbits(f):
    return struct.unpack("<I", struct.pack("<f", f))[0]


def f32(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def s1_rect_chain(raws):
    a = raws[RAW_FILES[0]]

    asm, _ = get_body(a, "procedure_assembly", "0x6f042b10")
    check("S1.asm6f042b10", asm is not None and asm.startswith("0x6f042b10: PUSH EBP"))

    pins = [
        ("0x6f042b16: MOV EAX, [0x6fbb82bc]", "mgr 指针槽装载"),
        ("0x6f042b20: ADD EAX, 0x6c", "originX 基址"),
        ("0x6f042b24: MOV EDI, dword ptr [ECX + 0x20]", "region->0x20 句柄"),
        ("0x6f042b2b: LEA EDX, [ESI + 0xc]", "rect.maxX"),
        ("0x6f042b2e: MOV EBX, dword ptr [EDI + 0x2c]", "空间mgr=[entry+0x2c]"),
        ("0x6f042b31: CALL 0x6f0528b0", "soft_sub #1 maxX-originX"),
        ("0x6f042b39: LEA EDX, [ESI + 0x8]", "rect.maxY"),
        ("0x6f042b5f: CALL 0x6f0528b0", "soft_sub #2 maxY-originY"),
        ("0x6f042b67: LEA EDX, [ESI + 0x4]", "rect.minX"),
        ("0x6f042b8d: CALL 0x6f0528b0", "soft_sub #3 minX-originX"),
        ("0x6f042b95: MOV EDX, ESI", "rect.minY(+0x0)"),
        ("0x6f042bba: CALL 0x6f0528b0", "soft_sub #4 minY-originY"),
        ("0x6f042bf5: CALL 0x6f041c60", "量化体 ECX=[entry+0x2c]"),
        ("0x6f042bfd: NEG EAX", "flag NEG"),
        ("0x6f042bff: SBB EAX, EAX", "flag SBB"),
        ("0x6f042c01: AND EAX, 0x1000000", "enter 位"),
        ("0x6f042c0e: CALL 0x6f0fa0c0", "逐格写站"),
        ("0x6f042c19: RET 0x8", "ret 0x8"),
    ]
    for needle, why in pins:
        check("S1.pin %s" % needle, needle in asm, "missing (%s)" % why)
    # div32 gate block byte-order (0x6f042b3c..0x6f042b4e)
    gate = ("0x6f042b3c: LEA ECX, [EAX + 0xfd000000]\n"
            "0x6f042b42: XOR ECX, EAX\n"
            "0x6f042b44: ADD EAX, 0xfd800000\n"
            "0x6f042b49: SAR ECX, 0x1f\n"
            "0x6f042b4c: NOT ECX\n"
            "0x6f042b4e: AND ECX, EAX")
    check("S1.gate-block", gate in asm, "div32 gate block not verbatim")
    # four mgr origin loads in order 6c,70,6c,70
    order = [l.split(": ")[1] for l in asm.splitlines() if "ADD EAX, 0x6c" in l or "ADD EAX, 0x70" in l]
    check("S1.origin-order", order == ["ADD EAX, 0x6c", "ADD EAX, 0x70", "ADD EAX, 0x6c", "ADD EAX, 0x70"],
          "got %r" % order)

    asm2, _ = get_body(a, "procedure_assembly", "0x6f041c60")
    for needle in ["0x6f041cbd: LEA ECX, [EDI + 0x1]", "0x6f041cca: INC ECX",
                   "0x6f041cc1: MOV dword ptr [EDX + 0x8], ECX",
                   "0x6f041cc7: MOV dword ptr [EDX + 0x4], ESI",
                   "0x6f041ccc: MOV dword ptr [EDX], EAX",
                   "0x6f041cd0: MOV dword ptr [EDX + 0xc], ECX",
                   "0x6f041c72: CALL 0x6f053a90", "0x6f041c79: CALL 0x6f052f30",
                   "0x6f041cd7: RET 0x8"]:
        check("S1.pin %s" % needle, needle in asm2, "FUN_6f041c60 station")

    # IsPointInRegion containing function = FUN_6f042830 (0x6f042840 = SEH
    # prologue interior station; native wrapper targets 0x6f042830, job G)
    asm3, _ = get_body(a, "procedure_assembly", "0x6f042830")
    for needle in ["0x6f042830: PUSH EBP", "0x6f04285a: MOV EAX, [0x6fbb82bc]", "0x6f042865: ADD EAX, 0x6c",
                   "0x6f042879: LEA EDX, [EAX + 0xfd800000]",
                   "0x6f042887: ADD EAX, 0x70",
                   "0x6f0428d3: MOV EDI, dword ptr [EBX + 0x2c]",
                   "0x6f0428f7: CALL 0x6f053a90", "0x6f042927: CALL 0x6f0f9550"]:
        check("S1.pin %s" % needle, needle in asm3, "IsPointInRegion station (E-0327 emu station 0x6f042879)")
    g = raws[RAW_FILES[6]]
    asm_g, _ = get_body(g, "procedure_assembly", "0x6f1e8270")
    for needle in ["0x6f1e8276: CALL 0x6f1d12d0", "0x6f1e8289: CALL 0x6f042830", "0x6f1e828f: RET"]:
        check("S1.pin wrapper %s" % needle, needle in asm_g, "IsPointInRegion native wrapper")

    bd, _ = get_body(a, "batch_decompile", "0x6f03d790")
    for needle in ["(local_c & 0x7f800000) != 0) & 0x2800000) + local_c",
                   "(uStack_10 & 0x7f800000) != 0) & 0x2800000) + uStack_10",
                   "FUN_6f0529d0(DAT_6fbb82bc + 0x70)", "FUN_6f0529d0(DAT_6fbb82bc + 0x6c)",
                   "uVar1 = DAT_6fbb81d4"]:
        check("S1.pin 6f03d790 %s" % needle[:40], needle in bd, "逆变换站")

    # mechanical recompute: div32 bit gate == f32 division on valid domain,
    # zero below bits-threshold, degenerate on Inf/NaN (engine-true shape)
    n = 0
    for f in [1.0, 2.0, 32.0, 640.0, 0.03125, 24576.0, 12288.0, 12345.678, 1e30,
              8388608.0, 50331648.0, 1e-30, 5.8e-37,
              -1.0, -32.0, -12544.0, -6400.0, -12032.0, -5888.0, -1e30]:
        check("S1.gate==div32 %r" % f, div32_gate_bits(fbits(f)) == fbits(f / 32.0))
        n += 1
    for f in [0.0, 1e-40, 1e-38, f32(0x01000000), f32(0x02800000), f32(0x02FFFFFF)]:
        check("S1.gate==0 %r" % f, div32_gate_bits(fbits(f)) == 0, "got %08x" % div32_gate_bits(fbits(f)))
        n += 1
    check("S1.gate +0", div32_gate_bits(0x00000000) == 0)
    check("S1.gate -0", div32_gate_bits(0x80000000) == 0)
    check("S1.gate boundary", div32_gate_bits(0x03000000) == fbits(f32(0x03000000) / 32.0))
    check("S1.gate Inf", div32_gate_bits(0x7F800000) == 0x7D000000)
    check("S1.gate -Inf", div32_gate_bits(0xFF800000) == 0xFD000000)
    check("S1.gate NaN", div32_gate_bits(0x7FC00000) == 0x7D400000)
    n += 5
    # inverse op (FUN_6f03d790 / E-0314): bits + 0x02800000 when exp!=0 == *32
    for f in [1.0, 32.0, -12544.0, 24576.0, 0.03125, 1e30]:
        v = fbits(f)
        exp = (v >> 23) & 0xFF
        check("S1.mul32 %r" % f,
              ((v + (0x2800000 if exp != 0 else 0)) & M32) == fbits(f * 32.0))
        n += 1
    check("S1.mul32 zero", ((0 + 0) & M32) == 0)
    n += 1
    out("S1 mechanical vectors=%d" % n)

    # chain anchors (E-0327 C7.4 / E-0250G Booty Bay), recomputed here
    import math

    def quant(edge, origin):
        # soft_sub in f32 domain: f32(edge) - f32(origin), then div32 gate, floor
        d = struct.unpack("<f", struct.pack("<f", f32(fbits(edge)) - f32(fbits(origin))))[0]
        g = f32(div32_gate_bits(fbits(d)))
        return int(math.floor(g))

    minx = quant(0.0, 0.0); maxx = quant(64.0, 0.0)
    miny = quant(0.0, 0.0); maxy = quant(32.0, 0.0)
    check("S1.chain C7.4 3x2", ((maxx + 1 - minx), (maxy + 1 - miny)) == (3, 2),
          "cols=%d rows=%d" % (maxx + 1 - minx, maxy + 1 - miny))
    check("S1.chain bb.xmin", quant(-12544.0, -12544.0) == 0)
    check("S1.chain bb.xmax", quant(12032.0, -12544.0) == 768)
    check("S1.chain bb.ymin", quant(-6400.0, -6400.0) == 0)
    check("S1.chain bb.ymax", quant(5888.0, -6400.0) == 384)
    check("S1.chain bb.xclamp", quant(12000.0, -12544.0) == 767)
    check("S1.chain bb.yclamp", quant(5856.0, -6400.0) == 383)
    out("S1 chain anchors: E-0327 C7.4 [0,64]x[0,32]->3x2; E-0250G Booty Bay 0/768/384/767/383")


# ------------------------------------------------ S2 WS17 flush caller hosts
def s2_flush_hosts(raws):
    b = raws[RAW_FILES[1]]
    found = items_of(b[0]["payload"])
    by_addr = {str(it["procedure"].get("address")): it["pseudocode"] for it in found}

    d = by_addr.get("0x6f02e180", "")
    for needle in ["*in_ECX = AGILE_DATA::vftable", "FUN_6f035f30(0,0)",
                   "s__PAVAgileAgentQuery___6fb7a8c0", "s__E_6fb7a8b4",
                   "FUN_6f02de50()"]:
        check("S2.pin 6f02e180 %s" % needle[:36], needle in d, "AGILE_DATA 析构体")
    info1, _ = get_body(b, "procedure_info", "0x6f02e180")
    check("S2.info 6f02e180", info1["body"]["total_bytes"] == 138 and info1["body"]["ranges"][0]["end"] == "0x6f02e209",
          "body bytes")
    c1, _ = get_body(b, "procedure_callers", "0x6f02e180")
    check("S2.callers 6f02e180", c1 == ["0x6f02ec70"], "got %r" % (c1,))

    d = by_addr.get("0x6f030ac0", "")
    for needle in ["DAT_6fbb82bc != 0", "FUN_6f035f30(1,in_ECX)"]:
        check("S2.pin 6f030ac0 %s" % needle, needle in d, "增量冲刷壳")
    info2, _ = get_body(b, "procedure_info", "0x6f030ac0")
    check("S2.info 6f030ac0", info2["body"]["total_bytes"] == 21 and info2["body"]["ranges"][0]["end"] == "0x6f030ad4",
          "body bytes")
    c2, _ = get_body(b, "procedure_callers", "0x6f030ac0")
    check("S2.callers 6f030ac0", c2 == ["0x6f1c1f20"], "got %r" % (c2,))

    # job E: deleting destructor wrapper + its (empty) direct callers
    e = raws[RAW_FILES[4]]
    found = items_of(e[0]["payload"])
    by_addr_e = {str(it["procedure"].get("address")): it["pseudocode"] for it in found}
    d = by_addr_e.get("0x6f02ec70", "")
    for needle in ["FUN_6f02e180()", "(param_1 & 1) != 0", "Ordinal_403()"]:
        check("S2.pin 6f02ec70 %s" % needle, needle in d, "标量删除析构器")
    c3, _ = get_body(e, "procedure_callers", "0x6f02ec70")
    check("S2.callers 6f02ec70", c3 == [], "vt 虚调进入（零直接站）got %r" % (c3,))
    out("S2 flush-host census: 6f02e180=AGILE_DATA dtor(full,0,0) <- 6f02ec70(vt deleting dtor); "
        "6f030ac0=incr shell(1,ECX) <- 6f1c1f20 session-orchestration")


# ------------------------------------------------------------ S3 WS18 lga chain
def s3_lga_chain(raws):
    c = raws[RAW_FILES[2]]
    found = items_of(c[0]["payload"])
    by_addr = {str(it["procedure"].get("address")): it["pseudocode"] for it in found}

    d = by_addr.get("0x6f037350", "")
    for needle in ["DAT_6fbe40a8 + 0x3c", "DAT_6fbe40a8 + 0x2c", "DAT_6fbe40a8 + 0x1c",
                   "DAT_6fbe40a8 + 0xc", "+ in_ECX * 8", "iVar1 != -2",
                   "iVar1 + 0x18) == in_EDX"]:
        check("S3.pin 6f037350 %s" % needle[:30], needle in d, "双表句柄解析器")

    d = by_addr.get("0x6f108280", "")
    check("S3.pin 6f108280 getter", "in_ECX + 0x238" in d, "[ECX+0x238]")
    c1, _ = get_body(c, "procedure_callers", "0x6f108280")
    want = ["0x6f02f680", "0x6f042790", "0x6f047290", "0x6f10b490", "0x6f11c150"]
    check("S3.callers 6f108280", sorted(c1 or []) == sorted(want), "got %r" % (c1,))

    d = by_addr.get("0x6f0f96d0", "")
    for needle in ["FUN_6f0f9680(param_1,param_2)", "+ 0x40) = *(uint *)(iVar1 + 0x40) | 0x10000000"]:
        check("S3.pin 6f0f96d0 %s" % needle[:40], needle in d, "旗置位包装")
    c2, _ = get_body(c, "procedure_callers", "0x6f0f96d0")
    check("S3.callers 6f0f96d0", sorted(c2 or []) == ["0x6f042790", "0x6f047290"], "got %r" % (c2,))

    e = raws[RAW_FILES[4]]
    found_e = items_of(e[0]["payload"])
    by_addr_e = {str(it["procedure"].get("address")): it["pseudocode"] for it in found_e}

    d = by_addr_e.get("0x6f0f9680", "")
    for needle in ["FUN_6f0f8610(1)", "param_2 + 0x2c) = in_ECX", "param_2 + 0x1c) = 0xffffffff",
                   "param_2 + 0x20) = 0xffffffff", "param_2 + 0x24) = 0xffffffff",
                   "param_2 + 0x28) = 0xffffffff", "param_2 + 0x30) = param_1"]:
        check("S3.pin 6f0f9680 %s" % needle[:36], needle in d, "CSiRequest 模板装填")
    c4, _ = get_body(e, "procedure_callers", "0x6f0f9680")
    check("S3.callers 6f0f9680", sorted(c4 or []) == ["0x6f0f96d0", "0x6f10b490"], "got %r" % (c4,))

    d = by_addr_e.get("0x6f047290", "")
    for needle in ["0x2b61676c", "FUN_6f108280()", "FUN_6f0fa240()", "FUN_6f046aa0(param_2)",
                   "FUN_6f046f10(uVar5)", "FUN_6f0f96d0(local_8,0)",
                   "& 0xffffff | *(uint *)(iVar3 + 0x34) & 0xff000000 | 0x1000000"]:
        check("S3.pin 6f047290 %s" % needle[:40], needle in d, "区域槽重排体")
    f = raws[RAW_FILES[5]]
    c5, _ = get_body(f, "procedure_callers", "0x6f047290")
    check("S3.callers 6f047290", sorted(c5 or []) == ["0x6f046870", "0x6f6360d0"], "got %r" % (c5,))
    x5, _ = get_body(f, "xrefs", "0x6f047290")
    check("S3.xrefs 6f047290", sorted(x5 or []) == ["0x6f046930", "0x6f63633c"], "got %r" % (x5,))

    # resolve_containing_procedure for the stub address
    r1, _ = get_body(e, "resolve_containing_procedure", None)
    check("S3.stub not_in_procedure",
          r1 is not None and r1.get("found") is False and r1.get("reason") == "not_in_procedure",
          "got %r" % (r1,))
    out("S3 lga-chain census: 6f037350 dual-table resolver; 6f108280=[obj+0x238] getter x5; "
        "6f0f96d0 wrapper |=0x10000000 x2; 6f0f9680 CSiRequest fill+pool x2; "
        "6f047290 slot-rebuild x2; 6f02ec70 scalar-deleting dtor (vt only)")


# -------------------------------------------------- S4 WS19 tag pair stub table
def s4_tag_stub(raws):
    f = raws[RAW_FILES[5]]
    data, nr = get_body(f, "read_bytes", "0x6f100400")
    check("S4.read 512B", data is not None and len(data) == 512, "len=%r" % (len(data) if data else None,))

    # stub at 0x6f1004c0: mov dword [ecx+0xc],0x3e202062 ; mov dword [ecx+0x10],0x3e70726a ; ret
    off = 0x6f1004c0 - 0x6f100400
    stub = data[off:off + 15]
    want = bytes.fromhex("c7410c6220203ec741106a72703ec3")
    check("S4.stub-bytes 6f1004c0", stub == want, "got %s" % stub.hex())
    # neighbor stubs (key-pair setter table, int3 separated)
    off_b = 0x6f1004b0 - 0x6f100400
    check("S4.stub-neighbor 6f1004b0", data[off_b:off_b + 15] == bytes.fromhex("c7410c616d615ec74110616d615ec3"),
          "0x5e616d61 x2")
    off_d = 0x6f1004d0 - 0x6f100400
    check("S4.stub-neighbor 6f1004d0", data[off_d:off_d + 15].hex() == "c7410c" + "61705e6c" + "c74110" + "61705e6c" + "c3",
          "got %s" % data[off_d:off_d + 15].hex())
    # int3 padding between stubs
    check("S4.int3 6f1004bf", data[0x6f1004bf - 0x6f100400] == 0xCC)
    check("S4.int3 6f1004cf", data[0x6f1004cf - 0x6f100400] == 0xCC)
    check("S4.int3 6f1004df", data[0x6f1004df - 0x6f100400] == 0xCC)
    # count key-pair stubs within the dumped window
    n_stub = 0
    i = 0
    while i + 15 <= len(data):
        if (data[i] == 0xC7 and data[i + 1] == 0x41 and data[i + 2] == 0x0C
                and data[i + 7] == 0xC7 and data[i + 8] == 0x41 and data[i + 9] == 0x10
                and data[i + 14] == 0xC3):
            n_stub += 1
            i += 15
        else:
            i += 1
    check("S4.stub-count>=14", n_stub >= 14, "window stubs=%d" % n_stub)
    out("S4 stub window [0x6f100400,0x6f100600): %d key-pair setter stubs (int3-separated); "
        "0x6f1004c0 = ('b  >','jrp>')" % n_stub)


# --------------------------------------------------- S5 WS20 re-arm isomorphism
def _decode_iso(addr, data, md):
    seq = []
    calls = []
    for ins in md.disasm(data, addr):
        ops = ins.op_str
        if ins.mnemonic in ("call", "jmp") or ins.mnemonic.startswith("j"):
            parts = ops.split()
            if parts and parts[-1].startswith("0x"):
                tgt = int(parts[-1], 16)
                inside = addr <= tgt < addr + len(data)
                ops = " ".join(parts[:-1] + ["<LOCAL>" if inside else parts[-1]])
        if ins.mnemonic == "call":
            calls.append(ins.op_str)
        seq.append(ins.mnemonic + " " + ops)
        if ins.mnemonic.startswith("ret"):
            break
    return seq, calls


def s5_rearm_iso(raws):
    import capstone
    d = raws[RAW_FILES[3]]
    bodies = {}
    infos = {}
    for cc in d:
        if cc["tool"] == "read_bytes":
            nr = cc["payload"]["normalized_result"]
            if isinstance(nr, str):
                nr = json.loads(nr)
            bodies[int(nr["address"], 16)] = bytes.fromhex(nr["bytes_hex"])
        elif cc["tool"] == "procedure_info":
            nr = cc["payload"].get("normalized_result")
            if isinstance(nr, str):
                nr = json.loads(nr)
            infos[int(nr["entrypoint"], 16)] = nr

    want = {0x6F034F90, 0x6F034FD0, 0x6F035010, 0x6F035050}
    check("S5.bodies", set(bodies) == want, "got %r" % sorted(hex(a) for a in bodies))
    for a, nr in infos.items():
        check("S5.info %s" % hex(a), nr["body"]["available"] is True, "body ranges")

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    decoded = {a: _decode_iso(a, data, md) for a, data in sorted(bodies.items())}
    ref = 0x6F034F90
    ref_seq, _ = decoded[ref]
    check("S5.instr-count", all(len(s) == 30 for s, _ in decoded.values()),
          "counts=%r" % [len(s) for s, _ in decoded.values()])
    for a in sorted(decoded):
        if a == ref:
            continue
        check("S5.iso %s==%s" % (hex(a), hex(ref)), decoded[a][0] == ref_seq)
    for a, (_, calls) in decoded.items():
        check("S5.callee %s" % hex(a), calls == ["0x6f0528b0"], "got %r" % (calls,))

    # pseudocode pins (per-body, identical shape)
    for it in items_of(d[0]["payload"]):
        pc = it["pseudocode"]
        addr = str(it["procedure"].get("address"))
        for needle in ["1 < *(uint *)(in_ECX + 0x20)", "*(int *)(in_ECX + 0x10) + uVar3 * 4",
                       "FUN_6f0528b0(in_ECX + 0x48)", "*(undefined4 *)(iVar1 + 4) = *puVar2",
                       "in_ECX + 0x44) = *(int *)(in_ECX + 0x44) + 1"]:
            check("S5.pin %s %s" % (addr, needle[:30]), needle in pc, "重臂体形")
    out("S5 re-arm family 6f034f90/6f034fd0/6f035010/6f035050: 30-instruction isomorphic; "
        "sole call = FUN_6f0528b0 (soft_sub) at matching site; data[1..count) due -= [heap+0x48]")


# ------------------------------------------------------------------ main
def main():
    argv = sys.argv[1:]
    write = "--write" in argv
    do_check = "--check" in argv

    for name in RAW_FILES:
        if not os.path.exists(os.path.join(RAW, name)):
            print("MISSING RAW:", name)
            return 2

    out("WSIM-EV5 probe_e0231ws16_static — E-0231 WS16-WS20 / E-0267 增补 c (2026-12-11)")
    out("target Game.dll sha256=%s" % GAME_DLL_SHA)
    raws = s0_subjects()
    s1_rect_chain(raws)
    s2_flush_hosts(raws)
    s3_lga_chain(raws)
    s4_tag_stub(raws)
    s5_rearm_iso(raws)

    total, failed = _checks
    out("TOTAL pass=%d fail=%d" % (total, failed))
    text = "\n".join(_lines) + "\n"
    sys.stdout.buffer.write(text.encode("utf-8"))
    if failed:
        return 1

    if write:
        body = text.replace("\r\n", "\n").encode("utf-8")
        with open(SUMMARY, "wb") as fh:
            fh.write(body)
        print("SUMMARY WRITTEN %s sha256=%s" % (SUMMARY, hashlib.sha256(body).hexdigest()))
    elif do_check:
        body = text.replace("\r\n", "\n").encode("utf-8")
        want = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        got = hashlib.sha256(body).hexdigest()
        print("CHECK %s" % ("OK" if want == got else "MISMATCH want=%s got=%s" % (want, got)))
        return 0 if want == got else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
