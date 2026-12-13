#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev27_static.py — WSIM-EV27 对局线精化面取证窗 R302 静态探针

断言机械取自：
  - 本窗 1 job raw（evidence/raw/out-20261213063447-ev39-a-getterstations-z4nt.json，
    18 调用：13 resolve_containing_procedure + 5 procedure_callers）
  - 在库 raw join（ev25-b-callees：FUN_6f373c00 asm；e0298a-bridge-socp：FUN_6f7178d0 asm）
  - 零桥 PE 直读（Game.dll：34 全局槽串读/turret 串搜/E8 census/字节钉）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

命名空间注记：raw 前缀 ev39 系本窗直取（ev30-c/ev32＝CAM 窗在途域、ev37＝RENDER-EV-86、
ev38＝MENU-EV33 已占用；ev26/ev25/ev24 系 battle 前窗在档）。

用法：
  python -I evidence/parsers/probe_wsim_ev27_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev27_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev27_static.py --check    # 对摘要核哈希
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
RAW_39A = "out-20261213063447-ev39-a-getterstations-z4nt.json"
RAW_39A_SHA = "571ab3c22afe0f4e05fed23882a0171f9cb0c79245cec44f5e01663002d72574"
RAW_25B = "out-20261213031135-ev25-b-callees-5itp.json"
RAW_25B_SHA = "867dc942ba38cc12aa4dc2ba721ce86d52a7c78682f6beb0a904447885c08fae"
RAW_298A = "out-20261119120801-e0298a-bridge-socp.json"
RAW_298A_SHA = "4a55afd80f149bcc473ac0ad1323be46212dc9ac69d9df8be2b64daf1e72b91d"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev27-20261213.txt")

_results = []


def norm(r):
    nr = r.get("result", {})
    sc = nr.get("structuredContent", {})
    if isinstance(sc, dict) and "normalized_result" in sc:
        nr = sc["normalized_result"]
    else:
        nr = nr.get("normalized_result", nr)
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            pass
    return nr


def check(name, want, got):
    ok = want == got
    _results.append((name, ok, want if ok else f"want={want} got={got}"))
    return ok


def load_raw(name):
    return json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))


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

    return data, read, imgbase


def e8_census(read, imgbase):
    tva = 0x6F001000
    tsize = 0x94D000
    tbytes = read(tva, tsize)
    census = {}
    targets = {0x6F248BA0, 0x6F248E70, 0x6F248E80, 0x6F249340, 0x6F24A520}
    for g in targets:
        census[g] = []
    for i in range(len(tbytes) - 5):
        if tbytes[i] == 0xE8:
            rel = struct.unpack_from("<i", tbytes, i + 1)[0]
            tgt = tva + i + 5 + rel
            if tgt in targets:
                census[tgt].append(tva + i)
    return census


def main():
    data, read, imgbase = pe_init()

    # S1 raw 完整性
    for nm, fn, sha in [("S1a ev39-a", RAW_39A, RAW_39A_SHA),
                        ("S1b ev25-b", RAW_25B, RAW_25B_SHA),
                        ("S1c e0298a", RAW_298A, RAW_298A_SHA)]:
        check(nm + " sha256", hashlib.sha256(
            open(os.path.join(ROOT, "evidence", "raw", fn), "rb").read()).hexdigest(), sha)

    j39 = load_raw(RAW_39A)
    bad = 0
    res = {}
    for r in j39["results"]:
        nr = norm(r)
        if isinstance(nr, dict) and nr.get("isError"):
            bad += 1
        a = r["call"]["args"]
        key = (r["call"]["tool"], str(a.get("address", a.get("procedure", ""))))
        res[key] = nr
    check("S1d ev39-a 18 调用零 isError", (len(j39["results"]), bad) == (18, 0), True)

    # S2 resolve 三容器（ev39-a 单源）
    want_containers = {
        "0x6f1e3e1d": ("FUN_6f1e3d90", 456, "0x6f1e3d90", "0x6f1e3f57"),
        "0x6f1e3e2c": ("FUN_6f1e3d90", 456, "0x6f1e3d90", "0x6f1e3f57"),
        "0x6f1e3e3b": ("FUN_6f1e3d90", 456, "0x6f1e3d90", "0x6f1e3f57"),
        "0x6f1e3e4a": ("FUN_6f1e3d90", 456, "0x6f1e3d90", "0x6f1e3f57"),
        "0x6f1e3e59": ("FUN_6f1e3d90", 456, "0x6f1e3d90", "0x6f1e3f57"),
        "0x6f2c292c": ("FUN_6f2c2790", 1115, "0x6f2c2790", "0x6f2c2bea"),
        "0x6f2c29ae": ("FUN_6f2c2790", 1115, "0x6f2c2790", "0x6f2c2bea"),
        "0x6f2c29bb": ("FUN_6f2c2790", 1115, "0x6f2c2790", "0x6f2c2bea"),
        "0x6f2c29c8": ("FUN_6f2c2790", 1115, "0x6f2c2790", "0x6f2c2bea"),
        "0x6f30dcac": ("FUN_6f30db70", 760, "0x6f30db70", "0x6f30de67"),
        "0x6f30dd17": ("FUN_6f30db70", 760, "0x6f30db70", "0x6f30de67"),
        "0x6f30dd27": ("FUN_6f30db70", 760, "0x6f30db70", "0x6f30de67"),
        "0x6f30dd37": ("FUN_6f30db70", 760, "0x6f30db70", "0x6f30de67"),
    }
    for site, (nm, ln, s, e_) in want_containers.items():
        nr = res.get(("resolve_containing_procedure", site), {})
        proc = nr.get("procedure", {}) if isinstance(nr, dict) else {}
        body = proc.get("body", {}) if isinstance(proc, dict) else {}
        rng = (body.get("ranges") or [{}])[0]
        check(f"S2 {site} 容器", (proc.get("name"), body.get("total_bytes"),
                                  rng.get("start"), rng.get("end")), (nm, ln, s, e_))

    # S3 REA callers 五体＝三容器名互证（与 S5 E8 census 双通道正结论对合）
    want_callers = {
        "FUN_6f248ba0": ["0x6f1e3d90", "0x6f2c2790", "0x6f30db70"],
        "FUN_6f248e70": ["0x6f1e3d90"],
        "FUN_6f248e80": ["0x6f1e3d90", "0x6f2c2790", "0x6f30db70"],
        "FUN_6f249340": ["0x6f1e3d90", "0x6f2c2790", "0x6f30db70"],
        "FUN_6f24a520": ["0x6f1e3d90", "0x6f2c2790", "0x6f30db70"],
    }
    for g, cl in want_callers.items():
        check(f"S3 callers {g}", res.get(("procedure_callers", g)), cl)

    # S4 五 getter 体头 7B（ev25-a 钉值 PE 复读）
    for va, pat in [(0x6F248BA0, "8b8150020000c3"), (0x6F248E70, "8b8148020000c3"),
                    (0x6F248E80, "8b814c020000c3"), (0x6F249340, "8b8154020000c3"),
                    (0x6F24A520, "8b8158020000c3")]:
        check(f"S4 getter {va:#x} 头 7B", read(va, 7).hex(), pat)

    # S5 E8 census 13 站（本窗全 .text 扫描）
    census = e8_census(read, imgbase)
    want_sites = {
        0x6F248BA0: [0x6F1E3E3B, 0x6F2C29AE, 0x6F30DD17],
        0x6F248E70: [0x6F1E3E1D],
        0x6F248E80: [0x6F1E3E2C, 0x6F2C292C, 0x6F30DCAC],
        0x6F249340: [0x6F1E3E4A, 0x6F2C29BB, 0x6F30DD27],
        0x6F24A520: [0x6F1E3E59, 0x6F2C29C8, 0x6F30DD37],
    }
    for g, sites in want_sites.items():
        check(f"S5 census FUN_{g:08x}", census[g], sites)

    # S6 FUN_6f29d8c0 34 全局槽对象身份（PE 直读 ASCII，键串/碎片）
    slots = [0x3D4, 0x3F4, 0x3F8, 0x410, 0x41C, 0x420, 0x440, 0x460, 0x47C, 0x4A0,
             0x4BC, 0x4DC, 0x500, 0x520, 0x540, 0x564, 0x588, 0x5A8, 0x5CC, 0x5EC,
             0x60C, 0x62C, 0x64C, 0x674, 0x698, 0x6B8, 0x6DC, 0x6FC, 0x71C, 0x740,
             0x768, 0x78C, 0x7B0, 0x7D4]
    want_str = {
        0x3D4: "BNET_TOURNAMENT_TITLE_UPCOMING", 0x3F4: ",\n",
        0x3F8: "BNET_TOURNAMENT_SPONSOR", 0x410: " |Cffffffff", 0x41C: "|R",
        0x420: "BNET_TOURNAMENT_SINFO1_UPCOMING", 0x440: "BNET_TOURNAMENT_SINFO2_UPCOMING",
        0x460: "BNET_TOURNAMENT_TITLE_ENTRY", 0x47C: "BNET_TOURNAMENT_TITLE_INFO_ENTRY",
        0x4A0: "BNET_TOURNAMENT_CLOCK_ENTRY", 0x4BC: "BNET_TOURNAMENT_TITLE_PRELIM",
        0x4DC: "BNET_TOURNAMENT_TITLE_INFO_PRELIM", 0x500: "BNET_TOURNAMENT_CLOCK_PRELIM",
        0x520: "BNET_TOURNAMENT_TITLE_PRELIMEND", 0x540: "BNET_TOURNAMENT_SINFO1_PRELIMEND",
        0x564: "BNET_TOURNAMENT_SINFO2_PRELIMEND", 0x588: "BNET_TOURNAMENT_TITLE_NOFINALS",
        0x5A8: "BNET_TOURNAMENT_TITLE_INFO_NOFINALS", 0x5CC: "BNET_TOURNAMENT_SINFO1_NOFINALS",
        0x5EC: "BNET_TOURNAMENT_SINFO1_FINALS", 0x60C: "BNET_TOURNAMENT_SINFO2_FINALS",
        0x62C: "BNET_TOURNAMENT_TITLE_FINALLOST", 0x64C: "BNET_TOURNAMENT_TITLE_INFO_FINALLOST",
        0x674: "BNET_TOURNAMENT_SINFO1_FINALLOST", 0x698: "BNET_TOURNAMENT_TITLE_FINALWON",
        0x6B8: "BNET_TOURNAMENT_TITLE_INFO_FINALWON", 0x6DC: "BNET_TOURNAMENT_SINFO1_FINALWON",
        0x6FC: "BNET_TOURNAMENT_SINFO2_FINALWON", 0x71C: "BNET_TOURNAMENT_TITLE_FINALSROUND",
        0x740: "BNET_TOURNAMENT_TITLE_INFO_FINALSROUND", 0x768: "BNET_TOURNAMENT_SINFO1_FINALSROUND",
        0x78C: "BNET_TOURNAMENT_SINFO2_FINALSROUND", 0x7B0: "BNET_TOURNAMENT_TITLE_FINALWAITING",
        0x7D4: "BNET_TOURNAMENT_SINFO2_FINALWAITING",
    }
    for s in slots:
        va = 0x6F97A000 + s
        b = read(va, 128)
        z = b.find(b"\x00")
        txt = (b[:z] if z >= 0 else b).decode("ascii", "replace")
        check(f"S6 槽 {s:#05x}", txt, want_str[s])
    check("S6 slot3d4 dword", hex(struct.unpack_from("<I", read(0x6F97A3D4, 4), 0)[0]), hex(0x54454E42))

    # S7 'turret' 串表（全文件唯一命中＋附着点名池上下文）
    hits = []
    i = 0
    while True:
        i = data.find(b"turret", i)
        if i < 0:
            break
        hits.append(i)
        i += 1
    check("S7a turret 字节序列唯一命中", len(hits), 1)
    check("S7b 偏移（bone_turret 后缀位）", hex(hits[0]), hex(0xA4F7D1))
    ctx = read(0x6FA503B1, 0x60)
    check("S7c bone_turret 池上下文 96B", ctx.hex(),
          "000000626f6e655f68616e64000000626f6e655f68656164000000626f6e655f"
          "747572726574006368657374000000666565740000000068616e6400000000"
          "68656164000000006f726967696e00006f76657268656164000000007370726974")
    check("S7d 独立 turret\\0 串不存在",
          data.count(b"turret\x00") - data.count(b"bone_turret\x00"), 0)

    # S8 FUN_6f1e3d90 selector 分派面（PE 直读钉）
    check("S8a 门0x19", read(0x6F1E3DAD, 9).hex(), "83f81973f15633f683")
    check("S8b 门0x18 近跳", read(0x6F1E3DB5, 9).hex(), "83f8180f8792010000")
    check("S8c ja 直返块 @0x6f1e3f50", read(0x6F1E3F50, 8).hex(), "8bc65e5f8be55dc3")
    jt = read(0x6F1E3F58, 100)
    want_jt = [0x6F1E3DC5, 0x6F1E3DD4, 0x6F1E3DE3, 0x6F1E3DF2, 0x6F1E3E01,
               0x6F1E3E1B, 0x6F1E3E2A, 0x6F1E3E39, 0x6F1E3E48, 0x6F1E3E57,
               0x6F1E3E66, 0x6F1E3E80, 0x6F1E3E8F, 0x6F1E3E9E, 0x6F1E3EAD,
               0x6F1E3EBC, 0x6F1E3ECB, 0x6F1E3EDA, 0x6F1E3EE9, 0x6F1E3EF8,
               0x6F1E3F07, 0x6F1E3F16, 0x6F1E3F25, 0x6F1E3F36, 0x6F1E3F45]
    got_jt = list(struct.unpack_from("<25I", jt, 0))
    check("S8d 跳表 25 项", got_jt, want_jt)
    check("S8e sel5 出口块", read(0x6F1E3E1B, 17).hex(), "8bcfe84e5006008bf05e5f8be55dc38bcf")
    check("S8f sel6 出口块", read(0x6F1E3E2A, 17).hex(), "8bcfe84f5006008bf05e5f8be55dc38bcf")

    # S9 FUN_6f1d03d0 解析壳钉（'lga+' 族 join）
    check("S9a esi=ecx", read(0x6F1D03F8, 4).hex(), "8bf1c745")
    check("S9b gs 读 [0x6fbe4238]", read(0x6F1D0401, 6).hex(), "8b0d3842be6f")
    check("S9c call 6f1c3200", read(0x6F1D0407, 5).hex(), "e8f42dffff")
    check("S9d call 6f037350", read(0x6F1D0449, 5).hex(), "e8026fe6ff")
    check("S9e 'lga+' 门", read(0x6F1D0454, 7).hex(), "81780c6c67612b")

    # S10 FUN_6f2c2790 玩家域装载面钉
    check("S10a gs 读", read(0x6F2C27A3, 5).hex(), "a13842be6f")
    check("S10b call 6f1c3330", read(0x6F2C27C8, 5).hex(), "e8630bf0ff")
    check("S10c 站 0x6f2c292c 前导", read(0x6F2C2927, 10).hex(), "8bcf8b7350e84f65f8ff")

    # S11 FUN_6f30db70 dump 面钉
    check("S11a movzx word [ecx+0x28]", read(0x6F30DBA9, 4).hex(), "0fb74128")
    check("S11b call 6f1c3330", read(0x6F30DBAE, 5).hex(), "e87d57ebff")
    check("S11c call 6f04e1d0", read(0x6F30DBFA, 5).hex(), "e8d105d4ff")
    check("S11d 站 0x6f30dcac 前导", read(0x6F30DCAA, 7).hex(), "8bcee8cfb1f3ff")

    # S12 FUN_6f373c00 分桶内层钉
    check("S12a 模式字节块", read(0x6F373DAB, 16).hex(), "837d1400740b837dd800b90100000075")
    check("S12b *out=CL", read(0x6F373DD9, 2).hex(), "880b")
    check("S12c 类型相等门", read(0x6F373F7C, 9).hex(), "8b46303b4130751056")
    check("S12d append 6f1bde60", read(0x6F373F8F, 5).hex(), "e8cc9ee4ff")
    check("S12e 容量 6f1bf980", read(0x6F373DFC, 5).hex(), "e87fbbe4ff")
    check("S12f 容量 6f1c8d30", read(0x6F373E1B, 5).hex(), "e8104fe5ff")
    check("S12g SETZ 模式块", read(0x6F37408A, 14).hex(), "837d14000f94c08d044501000000")
    check("S12h owner 过滤 vt+0xec", read(0x6F3740C7, 5).hex(), "ff90ec0000")

    # S13 FUN_6f7178d0 双守卫＋尾环钉
    check("S13a ctx+0x970&4 门", read(0x6F717915, 7).hex(), "f6837009000004")
    check("S13b ADD EBX,0x194", read(0x6F71794C, 6).hex(), "81c394010000")
    check("S13c 容量界1 [ebx+4]", read(0x6F7179C0, 3).hex(), "3b7b04")
    check("S13d 容量界2 [ebx]", read(0x6F7179C5, 2).hex(), "3b3b")
    check("S13e memset 6f7716ba", read(0x6F717A14, 5).hex(), "e8a19c0500")
    check("S13f 尾环前 TEST EDI", read(0x6F717ABE, 2).hex(), "85ff")
    check("S13g 容器 init 6f131b30", read(0x6F717AFD, 5).hex(), "e82ea0a1ff")
    check("S13h 差值基址 SUB", read(0x6F717B2C, 6).hex(), "81ef5881a56f")
    check("S13i 尾环 α 读", read(0x6F717B40, 6).hex(), "8b965881a56f")
    check("S13j 尾环 桶 读", read(0x6F717B46, 6).hex(), "8b8e0881a56f")
    check("S13k 尾环 call 6f703410", read(0x6F717B4C, 5).hex(), "e8bfb8feff")
    check("S13l 尾环 写回 EDI 基址", read(0x6F717B51, 7).hex(), "8984375881a56f")
    check("S13m 尾环 cmp 0x50", read(0x6F717B5B, 4).hex(), "83fe507c")

    # S14 在库 asm join 完整性（ev25-b 6f373c00 / e0298a 6f7178d0）
    ok25 = ok298 = False
    for r in load_raw(RAW_25B)["results"]:
        if r["call"]["tool"] == "procedure_assembly" and \
                r["call"]["args"].get("procedure") == "FUN_6f373c00":
            ok25 = isinstance(norm(r), str) and norm(r).startswith("0x6f373c00: PUSH EBP")
    for r in load_raw(RAW_298A)["results"]:
        if r["call"]["tool"] == "procedure_assembly" and \
                r["call"]["args"].get("procedure") == "FUN_6f7178d0":
            ok298 = isinstance(norm(r), str) and norm(r).startswith("0x6f7178d0: PUSH EBP")
    check("S14a ev25-b 6f373c00 asm 在库", ok25, True)
    check("S14b e0298a 6f7178d0 asm 在库", ok298, True)

    npass = sum(1 for _, ok, _ in _results if ok)
    nfail = len(_results) - npass
    lines = []
    for name, ok, info in _results:
        lines.append(f"{'PASS' if ok else 'FAIL'} {name}" + ("" if ok else f" | {info}"))
    lines.append(f"TOTAL {npass}/{len(_results)}")
    out = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(out)
        h = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print(f"written {SUMMARY} sha256={h}")
    elif "--check" in sys.argv:
        prev = open(SUMMARY, encoding="utf-8", newline="").read()
        h_prev = hashlib.sha256(prev.encode("utf-8").replace(b"\r\n", b"\n")).hexdigest()
        h_now = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print(f"check prev={h_prev[:16]}… now={h_now[:16]}… match={h_prev == h_now}")
        sys.exit(0 if h_prev == h_now else 1)
    else:
        print(out, end="")
        print(f"== {npass}/{len(_results)} ==")
        sys.exit(0 if nfail == 0 else 1)


if __name__ == "__main__":
    main()
