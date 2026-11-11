#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0129 音频查找/播放静态消费面——确定性探针（本地 PE + REA raw 双源）。

输入：
  本地 PE：Game.dll / War3.exe / Storm.dll / Mss32.dll（testdata/WarcraftIIIFrozenThrone/）。
  REA raw：e129a（消费链 10 体+callers）/ e129b（二环 11 体）/ e129c（三环 6 体）/
           e129d（18 调用方解析）/ e129e（3 包装体）+ e124a（FUN_6f324ad0 在库复用）+
           tii1（E-0001 War3.exe 导入面在库互证）。
断言：目标哈希、mss32 导入 110/110 与名集同一性、IAT 引用分布双二进制逐函数一致、
      零死导入、导出成员关系、消费链指纹（转发/门位/字符串/Ordinal/3D 裁剪），
      共 44 项，任一失败即非零退出。
输出：evidence/summaries/e0129-audio.txt（UTF-8/LF，确定性排序，双跑同哈希）。
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "e0129-audio.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
MSS32_SHA = "1f9a83f42de0e7899a7f6772e5cbad6ed10c16cc5f15246c8d80b9f4fe25fc4a"

RAW_E129A = "out-20261111094729-e129a-audio-chain-thde.json"
RAW_E129B = "out-20261111094928-e129b-audio-inner-hbcq.json"
RAW_E129C = "out-20261111095043-e129c-audio-core-x9r4.json"
RAW_E129D = "out-20261111095654-e129d-ail-callers-a1ip.json"
RAW_E129E = "out-20261111095735-e129e-ail-wrappers-kjal.json"
RAW_E124A = "out-20261111090820-e124a-modelcinematic-namereg-wl1u.json"
RAW_TII1 = "out-20261110015409-job-tii1.json"

AIL_SITES = [
    ("_AIL_startup@0", 1, "0x6f142412"),
    ("_AIL_shutdown@0", 1, "0x6f145c62"),
    ("_AIL_open_digital_driver@16", 1, "0x6f14244a"),
    ("_AIL_close_digital_driver@4", 2, "0x6f142422"),
    ("_AIL_set_redist_directory@4", 1, "0x6f142407"),
    ("_AIL_mem_free_lock@4", 4, "0x6f141c01"),
    ("_AIL_last_error@0", 4, "0x6f1425b5"),
    ("_AIL_allocate_sample_handle@4", 1, "0x6f16ec69"),
    ("_AIL_set_named_sample_file@20", 3, "0x6f141da9"),
    ("_AIL_start_sample@4", 1, "0x6f1718c1"),
    ("_AIL_stop_sample@4", 1, "0x6f1712ec"),
    ("_AIL_set_sample_volume@8", 2, "0x6f1712e0"),
    ("_AIL_register_EOS_callback@8", 3, "0x6f1718a0"),
    ("_AIL_open_stream@12", 1, "0x6f16f3b7"),
    ("_AIL_allocate_3D_sample_handle@4", 1, "0x6f16edf9"),
    ("_AIL_set_3D_position@16", 3, "0x6f145545"),
    ("_AIL_set_3D_sample_obstruction@8", 3, "0x6f16cddf"),
    ("_AIL_decompress_ASI@24", 1, "0x6f168fdb"),
]

STORM_ORDS = [401, 501, 504, 507, 508, 509, 548, 578, 590]

checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256_file(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


# ---------- PE ----------

def pe_parse(path):
    b = Path(path).read_bytes()
    e = struct.unpack_from("<I", b, 0x3C)[0]
    assert b[e:e + 4] == b"PE\x00\x00", path
    coff = e + 4
    nsec = struct.unpack_from("<H", b, coff + 2)[0]
    optsz = struct.unpack_from("<H", b, coff + 16)[0]
    opt = coff + 20
    assert struct.unpack_from("<H", b, opt)[0] == 0x10B, path
    imgbase = struct.unpack_from("<I", b, opt + 28)[0]
    dd = opt + 96
    exp_rva = struct.unpack_from("<II", b, dd)[0]
    imp_rva = struct.unpack_from("<II", b, dd + 8)[0]
    secs = []
    so = opt + optsz
    for _ in range(nsec):
        nm = "".join(chr(c) for c in b[so:so + 8] if 32 <= c < 127).strip()
        vs, va, rs, rp = struct.unpack_from("<IIII", b, so + 8)
        ch = struct.unpack_from("<I", b, so + 36)[0]
        secs.append((nm, va, vs, rp, rs, ch))
        so += 40
    return {"b": b, "imgbase": imgbase, "secs": secs,
            "exp_rva": exp_rva, "imp_rva": imp_rva}


def rva_off(pe, rva):
    for nm, va, vs, rp, rs, ch in pe["secs"]:
        if va <= rva < va + max(vs, rs):
            return rp + (rva - va)
    return None


def cstr(b, off):
    end = off
    while b[end] != 0:
        end += 1
    return b[off:end].decode("ascii", "replace")


def imports_of(pe, dll_lower):
    b = pe["b"]
    o = rva_off(pe, pe["imp_rva"])
    k = 0
    out = []
    while True:
        oft, ts, fw, nm_rva, ft = struct.unpack_from("<IIIII", b, o + 20 * k)
        if nm_rva == 0:
            break
        dll = cstr(b, rva_off(pe, nm_rva)).lower()
        k += 1
        if dll != dll_lower:
            continue
        base = oft if oft else ft
        io_ = rva_off(pe, base)
        fo = rva_off(pe, ft)
        i = 0
        while True:
            v = struct.unpack_from("<I", b, io_ + 4 * i)[0]
            if v == 0:
                break
            if v & 0x80000000:
                nm = "ord%d" % (v & 0xFFFF)
            else:
                nm = cstr(b, rva_off(pe, v & 0x7FFFFFFF) + 2)
            out.append((nm, pe["imgbase"] + ft + 4 * i))
            i += 1
        break
    return out


def iat_refs(pe, iat_va):
    """返回 (FF15 调用点 VA 列表, FF25 计数, 其他计) 于可执行段。"""
    b = pe["b"]
    pat = struct.pack("<I", iat_va)
    calls = []
    jmp = 0
    oth = 0
    for nm, va, vs, rp, rs, ch in pe["secs"]:
        if ch & 0x60000000 != 0x60000000:
            continue
        data = b[rp:rp + rs]
        idx = data.find(pat)
        while idx != -1:
            pre = data[idx - 2:idx]
            if pre == b"\xff\x15":
                calls.append(pe["imgbase"] + va + idx - 2)
            elif pre == b"\xff\x25":
                jmp += 1
            else:
                oth += 1
            idx = data.find(pat, idx + 1)
    return calls, jmp, oth


def exports_of(pe):
    b = pe["b"]
    o = rva_off(pe, pe["exp_rva"])
    if o is None:
        return None, {}
    exp_base, nfun, nnames = struct.unpack_from("<III", b, o + 16)
    anames = struct.unpack_from("<I", b, o + 32)[0]
    aord = struct.unpack_from("<I", b, o + 36)[0]
    names = {}
    no = rva_off(pe, anames)
    oo = rva_off(pe, aord)
    for i in range(nnames):
        po = rva_off(pe, struct.unpack_from("<I", b, no + 4 * i)[0])
        names[exp_base + struct.unpack_from("<H", b, oo + 2 * i)[0]] = cstr(b, po)
    return exp_base, names


def storm_export_names(path, ords):
    pe = pe_parse(path)
    exp_base, names = exports_of(pe)
    out = {}
    for n in ords:
        idx = n - exp_base
        out[n] = names.get(idx)
    return exp_base, out


def fam(name):
    core = name[len("_AIL_"):].split("@")[0]
    if any(k in core for k in ("DLS", "XMIDI", "MIDI", "sequence")):
        return "B-seq-midi-dls"
    if "stream" in core:
        return "C-stream"
    if core.endswith("callback"):
        return "H-callback"
    if "3D" in core and "sample" not in core:
        return "D-3d-provider-listener-pose"
    if "3D_sample" in core:
        return "E-3d-sample"
    if core.startswith(("decompress", "WAV_info", "file_type")) or core == "set_file_callbacks":
        return "G-decode-file"
    if "sample" in core:
        return "F-2d-sample"
    return "A-system-device-mem"


# ---------- raw ----------

def load_raw(fname):
    return json.loads((RAW / fname).read_text(encoding="utf-8"))


def raw_sha(fname):
    return sha256_file(RAW / fname)


def calls_of(doc):
    return [(r["call"]["tool"], json.dumps(r["call"].get("args"), sort_keys=True),
             json.loads(r["result"]["content"][0]["text"])) for r in doc["results"]]


def batch_items(doc, tool="batch_decompile"):
    items = []
    evids = []
    subj = None
    for toolname, _, inner in calls_of(doc):
        if toolname != tool:
            continue
        if subj is None:
            subj = inner.get("subject", {}).get("digest", {}).get("sha256")
        ev = inner.get("evidence_id")
        if ev:
            evids.append(ev)
        nr = inner.get("normalized_result") or {}
        for it in nr.get("items", []):
            items.append(it)
    return items, evids, subj


# ---------- 主流程 ----------

def main():
    out_lines = []
    W = out_lines.append

    # 0 身份
    game = pe_parse(BASE / "Game.dll")
    war3 = pe_parse(BASE / "War3.exe")
    gsha = sha256_file(BASE / "Game.dll")
    wsha = sha256_file(BASE / "War3.exe")
    ssha = sha256_file(BASE / "Storm.dll")
    msha = sha256_file(BASE / "Mss32.dll")
    ck("sha256 Game.dll", gsha == GAME_SHA, gsha)
    ck("sha256 War3.exe", wsha == WAR3_SHA, wsha)
    ck("sha256 Storm.dll", ssha == STORM_SHA, ssha)
    ck("sha256 Mss32.dll", msha == MSS32_SHA, msha)

    gmss = imports_of(game, "mss32.dll")
    wmss = imports_of(war3, "mss32.dll")
    ck("Game.dll mss32 导入数=110", len(gmss) == 110, str(len(gmss)))
    ck("War3.exe mss32 导入数=110", len(wmss) == 110, str(len(wmss)))
    gnames = [n for n, _ in gmss]
    wnames = [n for n, _ in wmss]
    ck("双二进制 mss32 名集同一", set(gnames) == set(wnames),
       "delta=%s" % sorted(set(gnames) ^ set(wnames)))

    tii = load_raw(RAW_TII1)
    tii_text = json.dumps(tii, ensure_ascii=False)
    tii_ail = set(re.findall(r"_AIL_[A-Za-z0-9_@]+", tii_text))
    ck("E-0001 raw AIL 名集==War3.exe 本地解析", tii_ail == set(wnames),
       "raw=%d local=%d" % (len(tii_ail), len(wnames)))

    grefs = {}
    wrefs = {}
    gcall_total = 0
    wcall_total = 0
    for name, iat in gmss:
        c, j, t = iat_refs(game, iat)
        grefs[name] = (c, j, t)
        gcall_total += len(c)
    for name, iat in wmss:
        c, j, t = iat_refs(war3, iat)
        wrefs[name] = (c, j, t)
        wcall_total += len(c)
    same_dist = all(
        (len(grefs[n][0]), grefs[n][1], grefs[n][2]) ==
        (len(wrefs[n][0]), wrefs[n][1], wrefs[n][2]) for n in gnames)
    ck("逐函数 IAT 引用分布双二进制一致", same_dist,
       "Game FF15=%d War3 FF15=%d" % (gcall_total, wcall_total))
    gdead = sorted(n for n, (c, j, t) in grefs.items() if len(c) + j + t == 0)
    ck("零死导入（全部有 FF25 thunk 转发）", len(gdead) == 0, "dead=%s" % gdead)
    ck("每 IAT 槽恰 1 处 FF25（Game.dll）",
       all(grefs[n][1] == 1 for n in gnames),
       "jmp!=1: %s" % [n for n in gnames if grefs[n][1] != 1])
    ck("每 IAT 槽恰 1 处 FF25（War3.exe）",
       all(wrefs[n][1] == 1 for n in wnames),
       "jmp!=1: %s" % [n for n in wnames if wrefs[n][1] != 1])
    ck("FF15 总数=184（双二进制）",
       gcall_total == 184 and wcall_total == 184,
       "G=%d W=%d" % (gcall_total, wcall_total))
    g_ncall = sorted(n for n, (c, j, t) in grefs.items() if len(c) == 0)
    ck("FF15=0 恰为 {DLS_open, enumerate_3D_providers}",
       g_ncall == sorted(["_AIL_DLS_open@28", "_AIL_enumerate_3D_providers@12"]),
       str(g_ncall))
    g_oth = sorted(n for n, (c, j, t) in grefs.items() if t > 0)
    ck("VA 字节杂命中恰 5 例",
       g_oth == sorted(["_AIL_DLS_open@28", "_AIL_enumerate_3D_providers@12",
                        "_AIL_end_3D_sample@4", "_AIL_end_sample@4",
                        "_AIL_end_sequence@4"]),
       str(g_oth))

    mb = pe_parse(BASE / "Mss32.dll")
    exp_base, mnames = exports_of(mb)
    mimp = set(gnames)
    missing = sorted(mimp - set(mnames.values()))
    ck("Game.dll mss32 导入名⊆Mss32.dll 具名导出", not missing,
       "exp_base=%d nnames=%d missing=%s" % (exp_base, len(mnames), missing))

    sexp_base, sordnames = storm_export_names(BASE / "Storm.dll", STORM_ORDS)
    ck("Storm.dll 解析 base 合理", sexp_base in (1, 101), str(sexp_base))

    # 1 消费链体（e129a）
    a_items, a_evs, a_subj = batch_items(load_raw(RAW_E129A))
    ck("e129a subject=Game.dll", a_subj == GAME_SHA, str(a_subj))
    ck("e129a 体数=10", len(a_items) == 10, str(len(a_items)))
    abody = {}
    for it in a_items:
        addr = it.get("address")
        pc = it.get("pseudocode") or ""
        abody[addr] = pc
        ck("e129a 体非空@%s" % addr, len(pc) > 40, "%dB" % len(pc))
    for addr, syms in {
        "0x6f33b500": ["FUN_6f33bc20"],
        "0x6f33bc20": ["master sounds disabled, aborting", "DAT_6fb694a4", "FUN_6f32da10"],
        "0x6f33b540": ["Ordinal_578", "%s_V%d", "FUN_6f324ad0", "Ordinal_504",
                       "FUN_6f33ce60", "FUN_6f31f030", "DAT_6fbe5f7c", "FUN_6f33b670"],
        "0x6f33d870": ["FUN_6f33d940", "FUN_6f33a300", "DAT_6fbe5b60"],
        "0x6f2afb60": ["Ordinal_508", "Ordinal_501", "FUN_6f2edb00", "DAT_6fbe5494"],
        "0x6f2c2720": ["FUN_6f33e550", "FUN_6f324ad0", "FUN_6f186a90", "FUN_6f186590"],
        "0x6f3392c0": ["FUN_6f326230", "DAT_6fbe5d88"],
        "0x6f29b6b0": ["FUN_6f3225f0", "FUN_6f02a2f0", "DAT_6fb662e8"],
        "0x6f3225f0": ["FUN_6f33e070", "FUN_6f154da0", "FUN_6f7c0480"],
        "0x6f33b210": ["FUN_6f3329f0", "FUN_6f33b890"],
    }.items():
        miss = [s for s in syms if s not in abody.get(addr, "")]
        ck("指纹@%s" % addr, not miss, "miss=%s" % miss)

    # 2 二环（e129b）
    b_items, b_evs, b_subj = batch_items(load_raw(RAW_E129B))
    ck("e129b subject=Game.dll", b_subj == GAME_SHA, str(b_subj))
    ck("e129b 体数=11", len(b_items) == 11, str(len(b_items)))
    bbody = {it.get("address"): (it.get("pseudocode") or "") for it in b_items}
    for addr, syms in {
        "0x6f33b670": ["Ordinal_501", "Ordinal_509", "FUN_6f33b770", "DAT_6fbe5c70"],
        "0x6f32da10": ["sound cutoff at %g", "FUN_6f144e30", "FUN_6f324bd0",
                       "master sounds disabled, aborting"],
        "0x6f2edb00": ["FUN_6f339670", "FUN_6f33ba00"],
        "0x6f33ce60": ["Music", "Ordinal_501", "FUN_6f320590"],
        "0x6f31f030": ["Ordinal_507", "DAT_6fbe5f7c"],
        "0x6f33e070": ["FUN_6f09ca50", "FUN_6f32e050"],
        "0x6f33b890": ["FUN_6f32da10", "DAT_6fb694a4"],
        "0x6f33d940": ["FUN_6f32f200"],
        "0x6f33a300": ["FUN_6f144c10", "FUN_6f04f1a0"],
        "0x6f3329f0": ["param_1"],
        "0x6f33e550": ["FUN_6f18e390", "FUN_6f3351a0"],
    }.items():
        miss = [s for s in syms if s not in bbody.get(addr, "")]
        ck("指纹二环@%s" % addr, not miss, "miss=%s" % miss)

    # 3 三环（e129c）
    c_items, c_evs, c_subj = batch_items(load_raw(RAW_E129C))
    ck("e129c subject=Game.dll", c_subj == GAME_SHA, str(c_subj))
    ck("e129c 体数=6", len(c_items) == 6, str(len(c_items)))
    cbody = {it.get("address"): (it.get("pseudocode") or "") for it in c_items}
    ck("三环零直呼 AIL（引擎核心走 HSOUND 虚槽/表）",
       all("_AIL_" not in pc for pc in cbody.values()),
       "ail_hits=%s" % [a for a, pc in cbody.items() if "_AIL_" in pc])
    for addr, syms in {
        "0x6f144e30": ["HSOUND", "All sounds disabled, ignoring play request for sound %s",
                       "FUN_6f16f0d0", "FUN_6f171ba0"],
        "0x6f33b770": ["FUN_6f33d870", "FUN_6f1445d0", "Ordinal_501", "DAT_6fbe5b5c"],
        "0x6f33ba00": ["FUN_6f32f200", "has 0 volume", "FUN_6f145020"],
        "0x6f32f200": ["DAT_6f988670", "DAT_6f988338"],
        "0x6f339670": ["HLOOPINGSOUND", "Ordinal_401", "_AUMASTERSOUNDENTRY_",
                       "FUN_6f3327a0", "Bad file name"],
        "0x6f324bd0": ["0x3f800000"],
    }.items():
        miss = [s for s in syms if s not in cbody.get(addr, "")]
        ck("指纹三环@%s" % addr, not miss, "miss=%s" % miss)

    # 4 包装层（e129d + e129e）
    ddoc = load_raw(RAW_E129D)
    dmap = {}
    for toolname, _, inner in calls_of(ddoc):
        if toolname != "resolve_containing_procedure":
            continue
        nr = inner.get("normalized_result") or {}
        proc = (nr.get("procedure") or {})
        ent = proc.get("address") or proc.get("entrypoint")
        dmap[str(nr.get("query_address"))] = str(ent)
    dres = [dmap.get(s, "?") for _, _, s in AIL_SITES]
    ck("e129d 解析数=18", len(dres) == 18, str(len(dres)))
    ck("e129d 全部命中", all(v != "None" and v != "?" for v in dres), str(dres))
    dsubj = None
    for _, _, inner in calls_of(ddoc):
        dsubj = inner.get("subject", {}).get("digest", {}).get("sha256")
        break
    ck("e129d subject=Game.dll", dsubj == GAME_SHA, str(dsubj))

    e_items, e_evs, e_subj = batch_items(load_raw(RAW_E129E))
    ck("e129e subject=Game.dll", e_subj == GAME_SHA, str(e_subj))
    ck("e129e 体数=3", len(e_items) == 3, str(len(e_items)))
    ebody = {it.get("address"): (it.get("pseudocode") or "") for it in e_items}
    for addr, syms in {
        "0x6f1423c0": ["_AIL_startup", "_AIL_open_digital_driver",
                       "cannot open Miles digital sound driver",
                       "_AIL_set_file_callbacks", "_AIL_mem_use_malloc"],
        "0x6f171750": ["_AIL_set_named_sample_file", "22050Hz",
                       "_AIL_register_EOS_callback", "_AIL_start_sample",
                       "_AIL_resume_sample", "_AIL_set_sample_loop_count"],
        "0x6f16f390": ["_AIL_open_stream", "0x60000"],
    }.items():
        miss = [s for s in syms if s not in ebody.get(addr, "")]
        ck("指纹包装@%s" % addr, not miss, "miss=%s" % miss)
    ail_in_wrappers = {}
    for a, pc in list(ebody.items()) + list(bbody.items()):
        for nm in re.findall(r"_AIL_[A-Za-z0-9_@]+", pc):
            ail_in_wrappers.setdefault(a, set()).add(nm)

    # 5 在库复用：e124a 的 FUN_6f324ad0
    edoc = load_raw(RAW_E124A)
    resolver_body = None
    resolver_callers = None
    for toolname, args, inner in calls_of(edoc):
        if toolname == "procedure_pseudo_code" and json.loads(args).get("procedure") == "0x6f324ad0":
            resolver_body = inner.get("normalized_result")
        if toolname == "procedure_callers" and json.loads(args).get("procedure") == "0x6f324ad0":
            resolver_callers = inner.get("normalized_result")
    ck("e124a FUN_6f324ad0 体在库", bool(resolver_body), "%s" % (len(resolver_body) if resolver_body else 0))
    ck("e124a FUN_6f324ad0 callers 在库", isinstance(resolver_callers, list),
       "n=%s" % (len(resolver_callers) if isinstance(resolver_callers, list) else "?"))

    # 6 callers 消费面（e129a 附带 10 组 procedure_callers）
    caller_lists = []
    idx = 0
    for toolname, args, inner in calls_of(load_raw(RAW_E129A)):
        if toolname == "procedure_callers":
            nr = inner.get("normalized_result")
            tgt = json.loads(args).get("procedure")
            caller_lists.append((tgt, nr if isinstance(nr, list) else []))
    ck("e129a callers 组数=9", len(caller_lists) == 9, str(len(caller_lists)))
    ck("callers(0x6f33b540) 含 SetScreen 0x6f2e6520",
       any("0x6f2e6520" == a for a in dict(caller_lists).get("0x6f33b540", [])),
       str(dict(caller_lists).get("0x6f33b540")))

    ok = [c for c in checks if c[0]]
    bad = [c for c in checks if not c[0]]

    # ---------- 输出 ----------
    W("# E-0129 音频查找/播放静态消费面——摘要（probe_e0129_audio.py 产出，确定性双跑同哈希）")
    W("")
    W("== 0 身份与输入 ==")
    W("Game.dll sha256 %s（13,187,048B）" % gsha)
    W("War3.exe  sha256 %s" % wsha)
    W("Storm.dll sha256 %s；Mss32.dll sha256 %s" % (ssha, msha))
    W("Mss32.dll 导出面：Base=%d 具名=%d（本机 testdata 原版档，仅作导入名成员对照）"
      % (exp_base, len(mnames)))
    for f in (RAW_E129A, RAW_E129B, RAW_E129C, RAW_E129D, RAW_E129E):
        W("raw %s sha256 %s" % (f, raw_sha(f)[:64]))
    W("在库复用：raw %s（E-0001 War3.exe 导入面）/ raw %s（E-0124a FUN_6f324ad0）"
      % (RAW_TII1, RAW_E124A))
    W("共享桥会话：Ghidra 12.1.4，五批 job 全部 subject=Game.dll %s…" % GAME_SHA[:8])
    W("")
    W("== 1 mss32 导入面（本地 PE 解析，零桥） ==")
    W("Game.dll 与 War3.exe 各按名导入 mss32.dll 110 函数；名集完全同一（delta=空）。")
    W("IAT 引用扫描（仅可执行段，模式=IAT 槽 VA 前缀 FF15/FF25/其他）：")
    W("  Game.dll FF15 直呼=%d，War3.exe FF15 直呼=%d，逐函数 (call,jmp,other) 分布完全一致。"
      % (gcall_total, wcall_total))
    W("  每个 IAT 槽恰有 1 处 FF25 jmp [_AIL_xxx]（MSVC __imp 转发 thunk）；dead=0，零死导入。")
    W("  2 个函数无 FF15 直呼、仅经 thunk：DLS_open@28、enumerate_3D_providers@12。")
    W("结论：War3.exe 与 Game.dll 各含一份同一『音频包装模块』静态拷贝（184 个调用点逐一同分布）。")
    W("分族计数（Game.dll == War3.exe，同分布）：")
    famc = {}
    for n in gnames:
        famc.setdefault(fam(n), []).append(n)
    for k in sorted(famc):
        W("  %-24s %3d 个" % (k, len(famc[k])))
    W("")
    W("== 2 消费链逐环（e129a/b/c 三批 27 体） ==")
    W("环1 查找：FUN_6f33b500 点击音=纯转发 FUN_6f33bc20（体 67B）。")
    W("  FUN_6f33bc20：门 DAT_6fb694a4 bit3(master)|ECX -> PTR_PTR_6fb69490 虚槽+0xc 断言；")
    W("    bit8 -> FUN_6f32da10(0,0,0,0,0,0)（点击音=全零参播一线）。")
    W("  屏乐：SetScreen FUN_6f2e6520 描述符音频索引 -> %s_V%d -> FUN_6f324ad0 柄（E-0008 锚）")
    W("    -> FUN_6f33b540(0xffffffff,0,0)。")
    W("环2 加载（屏乐变体枚举）：FUN_6f33b540：ECX=0 直通 FUN_6f33b670；再 %s_V%d -> FUN_6f324ad0")
    W("    （失败回退原柄）-> FUN_6f33ce60（FUN_6f320590 + Ordinal_501(\"Music\"@0x6fb69510)")
    W("    设枚举域）-> Ordinal_504(柄,buf,0x104,&DAT_6f989ecc,0) find-first 循环 -> FUN_6f31f030")
    W("    收集（DAT_6fbe5f7c 计数/DAT_6fbe5f78 容量/Ordinal_507）-> DAT_6fbe5f7c==0 退出；")
    W("    param_1<0 取 FUN_6f199400 随机 % DAT_6fbe5f7c，否则模选 -> FUN_6f33b670(变体播)。")
    W("环3 播放（音乐）：FUN_6f33b670：清挂起句柄 DAT_6fbe61d0/cc -> gate DAT_6fb694a4 bit9+")
    W("    DAT_6fb6949c -> FUN_6f33b770（FUN_6f1445d0 建乐轨 + Ordinal_501 载名）。")
    W("播放（引擎核）：FUN_6f32da10（5,828B）：master 门 -> FUN_6f3262e0 系统对象 -> 距离裁剪")
    W("    （听者 _DAT_6fbe61b0/b8 与源 +0xc/+0x10/+0x14 的三维距离平方 vs 上限 +0x50，")
    W("    \"sound cutoff at %%g, current distance at %%g, aborting\"）-> FUN_6f3327a0 拼文件名 ->")
    W("    优先级 +0x38(+flags&0x400 加 +0x70) -> FUN_6f324bd0 随机音量扰动（±(1-2x) 插值）->")
    W("    FUN_6f144e30 提交。**3D 位置音存在**（距离裁剪+3D 样本 API 族 25 个导入）。")
    W("环3.5 引擎核 FUN_6f144e30（0x6f14xxx 模块）：DAT_6fbda534 槽上限 -> HSOUND 分配 ->")
    W("    FUN_6f16f0d0 提交 -> FUN_6f171ba0 收尾；全局禁音 -> \"All sounds disabled, ignoring\"。")
    W("环4 停止：FUN_6f33d870（音乐全停）：DAT_6fbe5b60 门 -> FUN_6f33d940+FUN_6f33a300 清零 ->")
    W("    FUN_6f32b170 -> 三全局句柄 0x6fbe61cc/61d0/5b5c 逐个释放；FUN_6f33d940 ->")
    W("    FUN_6f32f200(4,1)/(3,1) 按类停；FUN_6f32f200 -> 虚槽+0x18 + 类表 DAT_6f988670/")
    W("    DAT_6f988338 判可达。")
    W("环5 循环帧：FUN_6f2afb60：DAT_6fbe5494 bit0 置清 -> Ordinal_508 查询 -> 有旧柄")
    W("    FUN_6f2b4880+Ordinal_501 释放 -> FUN_6f2edb00(0x7fffffff)：懒建 DAT_6fbe5490=")
    W("    FUN_6f339670(1,0,6,6,flags|0x408,0)（HLOOPINGSOUND 分配 + Ordinal_401 0x1d4）->")
    W("    FUN_6f33ba00 启动（音量 0 -> \"Sound: %%s has 0 volume.\"）。")
    W("环6 音量/静音入口：Options OK=FUN_6f29b6b0：清离场旗标 bit0(DAT_6fb662e8) ->")
    W("    this+0x180=tag -> FUN_6f7c0c20(0) -> 偏好 FUN_6f02a2f0(0) ->")
    W("    FUN_6f3225f0(this+0x17c,音量float,this,0x13)（tag 0x14 变体见 E-0120 事实②）。")
    W("    FUN_6f3225f0：双门（柄/音量非 0）-> 状态机 this+0x34(2=忙拒,0/1=FUN_6f33e070 收尾)")
    W("    -> 存 {+0x3c 回调obj, +0x38 柄, +0x2c 音量, +0x40 tag, +0x28 时间 FUN_6f154da0}")
    W("    -> FUN_6f7c0480 注册。FUN_6f33e070：state0->FUN_6f09ca50(0xff,0)/state1->(0,0)")
    W("    -> FUN_6f32e050 -> 回调虚槽+0xc + tag 存 DAT_6fb69680。")
    W("环7 SND 资产装载（魔数分派回调 FUN_6f765130 的 'SND' 支路，E-0125 锚）：")
    W("    FUN_6f33b210：首字符 F/A/M/K 按 DAT_6fb694a4 bit4/bit31/bit6 屏蔽 -> FUN_6f3329f0")
    W("    （哈希表 DAT_6fbe61e0 查重，0xc 步进桶 +4 键比较）-> 命中走 FUN_6f13faa0+")
    W("    FUN_6f33b890(tag,0,0,param_1)。FUN_6f33b890=通道类使能位屏蔽包装：")
    W("    _DAT_6fb696b0&tag 总门 + 逐位 {0x20->bit4,0x40->bit5,0x80->bit6,0x100->bit31,")
    W("    0x200->bit8,0x400->bit10} -> FUN_6f32da10。")
    W("环8 屏切换音频会话交接：FUN_6f3392c0=FUN_6f326230 取对象存 DAT_6fbe5d88（E-0059 锚）；")
    W("    FUN_6f2c2720（SetScreen 0xc 例外跳过对）=FUN_6f1850d0+FUN_6f33e550 懒单例 ->")
    W("    FUN_6f324ad0 -> FUN_6f186a90+FUN_6f186590(1,0)+FUN_6f09cd10+FUN_6f04f1a0。")
    W("")
    W("== 3 AIL 包装层映射（e129d 18 解析 + e129e 3 体；mss32 边界环） ==")
    for i, (name, cnt, site) in enumerate(AIL_SITES):
        W("  %-40s FF15=%d 首址=%s -> %s" % (name, cnt, site, dres[i]))
    W("包装体内直呼 AIL（e129b/e129e 体提取）：")
    for a in sorted(ail_in_wrappers):
        W("  %s: %s" % (a, ", ".join(sorted(ail_in_wrappers[a]))))
    W("FUN_6f1423c0=音频子系统启动一体：GetFileAttributesA(redist) 验证 ->")
    W("  _AIL_mem_use_malloc/free(自管钩子 FUN_6f143290/310) -> _AIL_set_redist_directory ->")
    W("  _AIL_startup -> _AIL_open_digital_driver(格式表 UNK_6f961ac8[DAT_6fb66e80*4],0x10,2,")
    W("  param_1&4) 失败即 \"Error, cannot open Miles digital sound driver!\" ->")
    W("  _AIL_set_file_callbacks(Storm 文件 IO 四钩子) -> FUN_6f16ec30。")
    W("FUN_6f171750=HSOUND 播放状态机：>22050Hz 告警 -> _AIL_set_named_sample_file(handle@+0x160,")
    W("  名表 PTR_s_UNUSED_6f963b50[type@+0x16c], buf@+0x30, size@+0x138) -> loop/rate ->")
    W("  _AIL_register_EOS_callback(FUN_6f172ee0) -> start/resume。")
    W("FUN_6f16f390=流播放：_AIL_open_stream(driver DAT_6fbda510, 名@+0x34, 0x60000) ->")
    W("  柄存 +0x164、就绪位 +0x174=1。流(音乐)/样本(音效)双通道确认。")
    W("")
    W("== 4 消费方调用面（e129a 附带 procedure_callers） ==")
    for tgt, lst in caller_lists:
        W("callers(%s)=%d: %s" % (tgt, len(lst), ", ".join(lst)))
    W("在库复用互证：FUN_6f324ad0 体+callers 在 e124a raw（callers=%d 条；E-0125 档记 118 处，"
      "  差 4 记勘误候选，不属本刀字节事实）。" % (
        len(resolver_callers) if isinstance(resolver_callers, list) else -1))
    W("")
    W("== 5 Storm 序号参与（音频体消费的 Storm.dll 导出） ==")
    W("Storm 导出 Base=%d；Ordinal_%s 名：见 E-0033 面。音频体内出现的序号：" % (
        sexp_base, ",".join(str(x) for x in STORM_ORDS)))
    for n in STORM_ORDS:
        nm = sordnames.get(n)
        W("  Ordinal_%d -> %s" % (n, ("\"" + nm + "\"") if nm else "无名导出（54 具名之外）"))
    W("")
    W("== 6 断言清单 ==")
    W("PASS %d / FAIL %d / 总 %d" % (len(ok), len(bad), len(checks)))
    for good, nm, det in checks:
        W("  [%s] %s %s" % ("OK" if good else "FAIL", nm, det))
    if bad:
        W("存在失败断言，摘要作废。")
    W("")
    W("== 7 适用范围 ==")
    W("静态消费链：查找（版本化名/魔数资产/静态名表）-> 加载（Storm 枚举+HSOUND/流双通道）->")
    W("播放（点击/屏乐/3D 距离裁剪）-> 停止（按类/全停）-> 音量（偏好->UI 状态机/通道位屏蔽）。")
    W("运行时时序、MSS 混音参数实值、3D 提供器枚举路径不在本刀（留运行时 harness）。")
    W("")
    W("== 8 未决项 ==")
    W("1) FUN_6f1f1dxx/FUN_6f33c360/FUN_6f33d840 等 callers 归属语义未逐体开证；")
    W("2) _DAT_6fb696b0 通道类总门与 DAT_6fb694a4 位表逐位语义（bit 名↔偏好键）未闭合；")
    W("3) Storm Ordinal_501/504/507/508/509 语义名（枚举/find-first 族）未在 Storm 侧反编译定案；")
    W("4) 引擎核 FUN_6f16f0d0/FUN_6f171ba0 内部（HSOUND 提交->AIL 落地点的中间层）未开体；")
    W("5) Mss32.dll 导出名与 110 导入全集成员断言依赖具名 353 表，序号导出通道未核。")

    text = "\n".join(out_lines) + "\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8", newline="\n")
    sys.stdout.write("PASS %d FAIL %d -> %s\n" % (len(ok), len(bad), OUT))
    for _, nm, _d in bad:
        sys.stdout.write("  FAIL: %s\n" % nm)
    sys.stdout.write("summary sha256 %s\n" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
