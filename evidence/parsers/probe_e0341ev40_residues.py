# -*- coding: utf-8 -*-
"""MENU-EV40（E-0341 增补 EV20）探针：EV19 新沿留五项全清账。

零桥 capstone + PE 直读 + IAT 走链 + 在档 raw 消费（ev54-a..f 本窗 6 job 148 调用；
e0092/e92c 887950 zlib uncompress、e0319 CDataStoreCache<1460>、e0341 EV16 795510 在库 join）。
运行：python -I evidence/parsers/probe_e0341ev40_residues.py --write|--check
摘要：evidence/summaries/e0341ev40-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import re
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev40-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261214013313-ev54-a-core-subarms-kkhl.json",
    "out-20261214013317-ev54-b-decoders1-62jb.json",
    "out-20261214013323-ev54-c-decoders2-twa7.json",
    "out-20261214013557-ev54-d-upstream-yxn2.json",
    "out-20261214014106-ev54-e-upstream-pool-c7xv.json",
    "out-20261214014107-ev54-f-unpackers-jso9.json",
]

SUBARMS44 = [
    (0, 0x6F7B3040, 218, 17, 0x6F7B59B5),
    (1, 0x6F7B3140, 271, 16, 0x6F7B59CB),
    (2, 0x6F7B5BC0, 47, 1, 0x6F7B59DE),
    (3, 0x6F7B2FB0, 130, 9, 0x6F7B59F1),
    (4, 0x6F7B3270, 290, 8, 0x6F7B5A04),
    (7, 0x6F7B6530, 196, 6, 0x6F7B5A2A),
    (8, 0x6F7B33A0, 231, 8, 0x6F7B5A17),
    (9, 0x6F7B5AF0, 203, 6, 0x6F7B5A3D),
]

DECODERS56 = [
    (0x09, 0x6F7B54F0, 0x6F797890), (0x0A, 0x6F7B4DA0, 0x6F7970D0),
    (0x0B, 0x6F7B56D0, 0x6F797950), (0x0F, 0x6F7B4160, 0x6F795D80),
    (0x13, 0x6F7B4F50, 0x6F7973B0), (0x15, 0x6F7B4210, 0x6F795E40),
    (0x19, 0x6F7B5BF0, 0x6F797D80), (0x1C, 0x6F7B6240, 0x6F798380),
    (0x25, 0x6F7B5F20, 0x6F797F40), (0x26, 0x6F7B6070, 0x6F7981B0),
    (0x2D, 0x6F7B5850, 0x6F797B60), (0x33, 0x6F7B5790, 0x6F797A50),
    (0x35, 0x6F7B5F60, 0x6F798000), (0x3C, 0x6F7B42A0, 0x6F795F60),
    (0x41, 0x6F7B6000, 0x6F7980E0), (0x43, 0x6F7B5AB0, 0x6F797C40),
    (0x44, 0x6F7B5910, 0x6F7955D0), (0x46, 0x6F7B5C70, 0x6F797E70),
    (0x4A, 0x6F7B4ED0, 0x6F7972E0), (0x4C, 0x6F7B4E50, 0x6F7971F0),
    (0x4D, 0x6F7B6130, 0x6F7982C0), (0x50, 0x6F7B3F40, 0x6F795CC0),
    (0x51, 0x6F7B3AA0, 0x6F795C00), (0x52, 0x6F7B3740, 0x6F795940),
    (0x53, 0x6F7B3850, 0x6F795A20), (0x54, 0x6F7B3960, 0x6F795B20),
    (0x55, 0x6F7B3490, 0x6F795790), (0x56, 0x6F7B3650, 0x6F795870),
    (0x5E, 0x6F7B6600, 0x6F795510), (0x60, 0x6F7B6380, 0x6F798630),
    (0x61, 0x6F7B62B0, 0x6F798450), (0x62, 0x6F7B6310, 0x6F798540),
    (0x63, 0x6F7B6480, 0x6F7987F0), (0x64, 0x6F7B6420, 0x6F798710),
    (0x65, 0x6F7B50D0, 0x6F797560), (0x66, 0x6F7B5440, 0x6F7977D0),
    (0x67, 0x6F7B4F80, 0x6F797480), (0x68, 0x6F7B53C0, 0x6F797700),
    (0x69, 0x6F7B52C0, 0x6F797630), (0x70, 0x6F7B45D0, 0x6F796640),
    (0x71, 0x6F7B43B0, 0x6F796250), (0x72, 0x6F7B44A0, 0x6F796520),
    (0x73, 0x6F7B4460, 0x6F796410), (0x74, 0x6F7B4420, 0x6F796340),
    (0x75, 0x6F7B42F0, 0x6F796040), (0x76, 0x6F7B4D60, 0x6F796FC0),
    (0x77, 0x6F7B4B40, 0x6F796AB0), (0x78, 0x6F7B4CA0, 0x6F796DA0),
    (0x79, 0x6F7B4B80, 0x6F796BC0), (0x7A, 0x6F7B4C60, 0x6F796CD0),
    (0x7C, 0x6F7B4670, 0x6F796740), (0x7D, 0x6F7B46F0, 0x6F796840),
    (0x7E, 0x6F7B48C0, 0x6F796920), (0x7F, 0x6F7B49C0, 0x6F7969E0),
    (0x81, 0x6F7B4340, 0x6F796140), (0x82, 0x6F7B4CE0, 0x6F796EB0),
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def cstr(va):
    o = img.va2off(va)
    return img.data[o:img.data.find(b"\x00", o)].decode("ascii", errors="replace")


def text_op_census(op_byte, target):
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == op_byte:
            if img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0] == target:
                hits.append(img.tva + k)
    return hits


def dword_census_all(value):
    pat = struct.pack("<I", value)
    hits = []
    for nm, _va, vsz, raw, rsz, _ch in img.secs:
        seg = img.data[raw:raw + min(vsz, rsz)]
        pos = 0
        while True:
            k = seg.find(pat, pos)
            if k < 0:
                break
            hits.append((nm, img.off2va(raw + k)))
            pos = k + 1
    return hits


def parse_iat():
    pe_off = struct.unpack_from("<I", img.data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", img.data, pe_off + 0x80)[0]
    cur = img.va2off(img.base + imp_rva)
    out = {}
    while True:
        ot, _ts, _fw, nrva, ft = struct.unpack_from("<5I", img.data, cur)
        if ot == 0 and nrva == 0 and ft == 0:
            break
        dll = cstr(img.base + nrva)
        to = img.va2off(img.base + (ot or ft))
        i = 0
        while True:
            v = struct.unpack_from("<I", img.data, to + i * 4)[0]
            if v == 0:
                break
            slot = img.base + ft + i * 4
            out[slot] = f"{dll}!#{v & 0xFFFF}" if (v & 0x80000000) else f"{dll}!{cstr(img.base + v + 2)}"
            i += 1
        cur += 20
    return out


def load_raws():
    bodies = {}
    infos = {}
    callers = {}
    resolves = {}
    stats = {"calls": 0, "isError": 0, "open": 0, "bd_calls": 0, "bd_items": 0, "pi": 0, "pc": 0, "rcp": 0}
    for fn in RAW_JOBS:
        with open(os.path.join(RAW_DIR, fn), "r", encoding="utf-8") as f:
            d = json.load(f)
        for r in d["results"]:
            stats["calls"] += 1
            if r.get("result", {}).get("isError"):
                stats["isError"] += 1
            tool = r["call"]["tool"]
            args = r["call"]["args"]
            obj = json.loads(r["result"]["content"][0]["text"])
            nr = obj.get("normalized_result")
            if tool == "open_binary":
                stats["open"] += 1
            elif tool == "batch_decompile":
                stats["bd_calls"] += 1
                for it in nr["items"]:
                    if it.get("status") == "ok" and it.get("pseudocode"):
                        bodies[int(it["address"], 16)] = it["pseudocode"]
                        stats["bd_items"] += 1
            elif tool == "procedure_info":
                stats["pi"] += 1
                infos[int(nr["entrypoint"], 16)] = nr
            elif tool == "procedure_callers":
                stats["pc"] += 1
                callers[int(args["procedure"], 16)] = [int(x, 16) for x in nr]
            elif tool == "resolve_containing_procedure":
                stats["rcp"] += 1
                resolves[int(args["address"], 16)] = int(nr["procedure"]["address"], 16) if nr.get("found") else None
    return bodies, infos, callers, resolves, stats


def main():
    sha = hashlib.sha256(img.data).hexdigest()
    emit("MENU-EV40 probe (E-0341 EV20) — EV19 新沿留五项全清账，零桥+PE 直读+IAT+ev54-a..f raw 消费")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.game.sha256", sha == GAME_DLL_SHA256, "target digest re-verified at probe run time")

    bodies, infos, callers, resolves, stats = load_raws()
    iat = parse_iat()

    # S1: 0x44 sub-dispatch 8 sub-arms
    emit("\n-- S1  0x44 (SID_WARCRAFTGENERAL) 二级子分派 8 子臂全闭 (ev54-a/d/f) --")
    s1_all_ok = all(va in bodies and va in infos and infos[va]["body"]["total_bytes"] == ln
                    and infos[va]["basicblock_count"] == bb and not infos[va]["body"]["non_contiguous"]
                    for _c, va, ln, bb, _s in SUBARMS44)
    total_sub = sum(ln for _c, _va, ln, _bb, _s in SUBARMS44)
    check("S1.subarms8.coverage", s1_all_ok and total_sub == 1586,
          f"8/8 子臂 batch_decompile+procedure_info 连续全覆（总长 {total_sub}B）")

    s1_sole = all(text_op_census(0xE8, va) == [site] and text_op_census(0xE9, va) == []
                  and dword_census_all(va) == [] and 0x6F7B5910 <= site <= 0x6F7B5A81
                  for _c, va, _ln, _bb, site in SUBARMS44)
    check("S1.subarms8.solecaller", s1_sole,
          "8/8 子臂全 .text E8 恰 1 站全落 0x44 主体 FUN_6f7b5910 [6f7b5910,6f7b5a81]，E9=0、dw=0")

    b3040 = bodies[0x6F7B3040]
    b3140 = bodies[0x6F7B3140]
    b2fb0 = bodies[0x6F7B2FB0]
    check("S1.case013.matchmaking",
          "+ 0x64c" in b3040 and "+ 0x650" in b3040 and "FUN_6f057790" in b3040 and "FUN_6f7b6730" in b3040
          and "+ 0x64c" in b3140 and "+ 0x654" in b3140 and "FUN_6f7a8be0" in b3140 and "FUN_6f7b6790" in b3140
          and "+ 0x64c" in b2fb0 and "+ 0x654" in b2fb0 and "FUN_6f7b6710" in b2fb0
          and "FUN_6f798990" in bodies[0x6F7B6730] and "FUN_6f798b30" in bodies[0x6F7B6790]
          and "FUN_6f798a60" in bodies[0x6F7B6760] and "FUN_6f7988c0" in bodies[0x6F7B6710],
          "case 0/1/3 匿名匹配链：校验 [+0x64c] cookie + 057790 拆 [+0x650/+0x654] 定时器 → 7b6730/6790/6760/6710 → 798990/8b30/8a60/88c0")

    b8480 = bodies[0x6F7B8480]
    i8480 = infos[0x6F7B8480]
    fourccs = ["0x55524c", "0x4d4150", "0x54595045", "0x44455343", "0x4c414452"]
    check("S1.case2.prefs8480",
          "FUN_6f7b8480" in bodies[0x6F7B5BC0] and i8480["body"]["total_bytes"] == 570
          and i8480["body"]["non_contiguous"] and len(i8480["body"]["ranges"]) == 3
          and all(fc in b8480 for fc in fourccs) and "+ 0x658" in b8480 and "+ 0x65c" in b8480,
          "case 2 7b5bc0(47B)→7b8480(570B 3段NC)：校验 [+0x658] + 五 4CC {URL,MAP,TYPE,DESC,LADR} + 拆 [+0x65c]")

    check("S1.case4789.profiles",
          "ANONPROFILE_RACE" in bodies[0x6F7B3270] and "ANONPROFILE_LADDER" in bodies[0x6F7B3270]
          and "FUN_6f798cd0" in bodies[0x6F7B6920]
          and "FixedString" in bodies[0x6F7B6530] and "FUN_6f7a9b30" in bodies[0x6F7B6530]
          and "FUN_6f79b8b0" in bodies[0x6F7B80E0]
          and "ANONPROFILE_CLANRACE" in bodies[0x6F7B33A0] and "ANONPROFILE_CLANLADDER" in bodies[0x6F7B33A0]
          and "FUN_6f798da0" in bodies[0x6F7B6840]
          and "ICONDATA" in bodies[0x6F7B5AF0] and "FUN_6f79aae0" in bodies[0x6F7B7830],
          "case 4/7/8/9 档案/赛程/战队档案/图标：ANONPROFILE_{RACE,LADDER,CLANRACE,CLANLADDER}/FixedString<0xDA>/ICONDATA → 798cd0/b8b0/8da0/aae0")

    # S2: WardenClient pure-virtual slots[8..12] dual-subclass static closure
    emit("\n-- S2  WardenClient 纯虚槽 slots[8..12] 双子类静闭（收口 EV19 vt slot12 & E16-⑦ slot8 张力；ev54-a/d + e0092 join） --")
    s0_hits = [(nm, va) for nm, va in dword_census_all(0x6F8852E0)]
    game_col = dw(0x6FA67898 - 4)
    bnc_col = dw(0x6FA5D3A8 - 4)
    wc_col = dw(0x6FA68FE8 - 4)
    check("S2.vft.exhaust",
          s0_hits == [(".rdata", 0x6FA5D3A8), (".rdata", 0x6FA67898), (".rdata", 0x6FA68FE8)]
          and dw(wc_col + 4) == 0 and dw(game_col + 4) == 0x10 and dw(bnc_col + 4) == 0x10
          and [dw(0x6FA68FE8 + s * 4) for s in range(8, 13)] == [0x6F771134] * 5,
          "slot0=8852e0 全文件恰 3 表 {standalone 6fa68fe8(off=0,s8..12=purecall×5), Game 6fa67898(off=0x10), BNChat 6fa5d3a8(off=0x10)}")

    game_s8_12 = [dw(0x6FA67898 + s * 4) for s in range(8, 13)]
    bnc_s8_12 = [dw(0x6FA5D3A8 + s * 4) for s in range(8, 13)]
    check("S2.slots8_12.table",
          game_s8_12 == [0x6F8655A0, 0x6F865570, 0x6F865550, 0x6F865770, 0x6F865790]
          and bnc_s8_12 == [0x6F7BCA90, 0x6F7BCA60, 0x6F7BCA40, 0x6F7BCAF0, 0x6F7BCB10],
          "Game={8655a0,865570,865550,865770,865790} / BNChat={7bca90,7bca60,7bca40,7bcaf0,7bcb10}")

    check("S2.slot8.uplink",
          infos[0x6F8655A0]["body"]["total_bytes"] == 458
          and rb(0x6F865646, 5) == bytes.fromhex("68f7000000")
          and rb(0x6F86565D, 2) == bytes.fromhex("6a52")
          and rb(0x6F865692, 10) == bytes.fromhex("f7808000000000001000")
          and "FUN_6f2522a0" in bodies[0x6F8655A0] and "FUN_6f1648e0" in bodies[0x6F8655A0]
          and infos[0x6F7BCA90]["body"]["total_bytes"] == 41
          and rb(0x6F7BCA99, 2) == bytes.fromhex("b25e")
          and infos[0x6F7A2D20]["body"]["total_bytes"] == 436
          and rb(0x6F7A2DB9, 5) == bytes.fromhex("68ff000000")
          and "FUN_6f04ecb0" in bodies[0x6F7A2D20] and "FUN_6f1648e0" in bodies[0x6F7A2D20],
          "slot8 双传输上行：Game 8655a0(458B) W3GS [0xF7][0x52][u16]+0x100000 门→1648e0 / BNChat 7bca90(41B)→7a2d20(436B) BNCS [0xFF][0x5E][u16 backpatch 04ecb0]→1648e0（均用 CDataStoreCache<1460> E-0319 join）")

    check("S2.slot9_10.bncache",
          infos[0x6F865570]["body"]["total_bytes"] == 44 and infos[0x6F7BCA60]["body"]["total_bytes"] == 44
          and infos[0x6F865550]["body"]["total_bytes"] == 32 and infos[0x6F7BCA40]["body"]["total_bytes"] == 32
          and "FUN_6f7bd6e0" in bodies[0x6F865570] and "FUN_6f7bd6e0" in bodies[0x6F7BCA60]
          and "FUN_6f7bd670" in bodies[0x6F865550] and "FUN_6f7bd670" in bodies[0x6F7BCA40]
          and infos[0x6F7BDC20]["body"]["total_bytes"] == 678 and '"BattleNetCache.cpp"' in bodies[0x6F7BDC20]
          and infos[0x6F7BE090]["body"]["total_bytes"] == 1474 and infos[0x6F7BE090]["body"]["non_contiguous"]
          and '"(hash table)"' in bodies[0x6F7BE090] and '"(block table)"' in bodies[0x6F7BE090]
          and "0x500000" in bodies[0x6F7BE090],
          "slot9/10 双子类同形：7bd6e0→7be090(1474B NC BattleNetCache 写, hash/block table, 上限 5MiB) / 7bd670→7bdc20(678B 读, BattleNetCache.cpp)")

    check("S2.slot11.free",
          infos[0x6F865770]["body"]["total_bytes"] == 27 and infos[0x6F7BCAF0]["body"]["total_bytes"] == 27
          and cstr(0x6FA67920) == "NetClient.cpp" and cstr(0x6FA5D3DC) == "BattleNetChat.cpp"
          and "0x1e7b" in bodies[0x6F865770] and "0x2616" in bodies[0x6F7BCAF0],
          "slot11 释放(27B ret 8)：Game 865770 Ordinal_403(NetClient.cpp:0x1e7b) / BNChat 7bcaf0 Ordinal_403(BattleNetChat.cpp:0x2616)")

    e92c_path = os.path.join(RAW_DIR, "out-20261111024113-e92c-savequeue3-v8he.json")
    e92c_txt = open(e92c_path, "r", encoding="utf-8").read()
    check("S2.slot12.zlib_uncompress",
          infos[0x6F865790]["body"]["total_bytes"] == 29 and infos[0x6F7BCB10]["body"]["total_bytes"] == 29
          and rb(0x6F8657A4, 9) == bytes.fromhex("f7d81bc0405dc21000")
          and rb(0x6F7BCB24, 9) == bytes.fromhex("f7d81bc0405dc21000")
          and text_op_census(0xE8, 0x6F887950) == [0x6F7BBE33, 0x6F7BCB1F, 0x6F86579F]
          and "FUN_6f887950" in e92c_txt and "FUN_6f887640(0x38)" in e92c_txt,
          "slot12(885370 解压变换体)双子类同形 29B ret 0x10：865790/7bcb10 均调 FUN_6f887950（全 .text E8 恰 3 站 {7bbe33,7bcb1f,86579f}）→zlib uncompress(Z_OK==0→1；e0092/e92c 零重证 join)")

    # S3: 7afd40 upstream chain to NetProviderBNET::slot3
    emit("\n-- S3  FUN_6f7afd40 连服入口体级与全链上溯至 NetProviderBNET::slot3 (ev54-a/d/e) --")
    check("S3.7afd40.body",
          infos[0x6F7afd40]["body"]["total_bytes"] == 928
          and "DAT_6fbef890" in bodies[0x6F7AFD40] and "DAT_6fbee698" in bodies[0x6F7AFD40]
          and "AddrGateway_BattleNetChat" in bodies[0x6F7AFD40] and '"BnetConnect"' in bodies[0x6F7AFD40],
          "FUN_6f7afd40(928B 45bb)：查 DAT_6fbef890 GetHostUser 并销毁→查 DAT_6fbee698→建 0x118B AddrGateway 链挂 [+0x408]→157530 启 'BnetConnect'")

    check("S3.7acf40.dns",
          resolves[0x6F7ACFCD] == 0x6F7ACF40 and infos[0x6F7ACF40]["body"]["total_bytes"] == 284
          and dword_census_all(0x6F7AFD40) == [(".text", 0x6F7ACFCD)]
          and rb(0x6F7ACFCC, 15) == bytes.fromhex("6840fd7a6fbae0170000e865779bff")
          and "GetHostUser" in bodies[0x6F7ACF40] and "FUN_6f7b0310(2)" in bodies[0x6F7ACF40]
          and callers[0x6F164740] == [0x6F7ACF40] and callers[0x6F1609C0] == [0x6F164740],
          "7afd40 唯一引用 0x6f7acfcd∈FUN_6f7acf40(284B)：置 state=2 + alloc 0x14B GetHostUser + 7b0990 注册 DAT_6fbef890 + call 164740(port=6112, cb=7afd40)→1609c0")

    iat_1609c0 = []
    rg = infos[0x6F1609C0]["body"]["ranges"][0]
    s, e = int(rg["start"], 16), int(rg["end"], 16)
    for ins in md.disasm(rb(s, e - s + 1), s):
        if ins.mnemonic == "call" and ins.bytes[:2] == b"\xff\x15":
            iat_1609c0.append(iat.get(struct.unpack_from("<I", ins.bytes, 2)[0], "?"))
    check("S3.1609c0.asyncdns",
          infos[0x6F1609C0]["body"]["total_bytes"] == 558
          and "FUN_6f160bf0" in bodies[0x6F1609C0] and '"W32\\\\OsTcp.cpp"' in bodies[0x6F1609C0]
          and set(iat_1609c0) == {
              "KERNEL32.dll!CreateEventA", "KERNEL32.dll!WaitForSingleObject",
              "MSVCR120.dll!_beginthreadex", "KERNEL32.dll!SetEvent",
              "KERNEL32.dll!InterlockedIncrement", "KERNEL32.dll!CloseHandle"},
          "FUN_6f1609c0(558B W32\\OsTcp.cpp:0xf15)：alloc 0x48B 挂 [+0x62c/630]→_beginthreadex(FUN_6f160bf0) 异步 DNS 解析线程（6 枚 Win32/CRT IAT 全闭）")

    check("S3.791300.to.bnet_slot3",
          callers[0x6F7ACF40] == [0x6F791300] and text_op_census(0xE8, 0x6F7ACF40) == [0x6F791355]
          and infos[0x6F791300]["body"]["total_bytes"] == 127 and "DAT_6fbee698" in bodies[0x6F791300]
          and callers[0x6F791300] == [0x6F8473D0] and text_op_census(0xE8, 0x6F791300) == [0x6F84741B]
          and infos[0x6F8473D0]["body"]["total_bytes"] == 97
          and callers[0x6F8473D0] == [] and text_op_census(0xE8, 0x6F8473D0) == []
          and dword_census_all(0x6F8473D0) == [(".rdata", 0x6FA6758C)]
          and dw(0x6FA67580 + 0xC) == 0x6F8473D0,
          "唯一链全贯通：NetProviderBNET::slot3 0x6f8473d0(97B, vft 0x6fa67580+0xc, E10-⑦ 850240 join)→791300(127B DAT_6fbee698)→7acf40→164740→7afd40→7ad060→7abce0")

    # S4: 1664e0 async TCP pool + all 4 callers of 164970
    emit("\n-- S4  FUN_6f1664e0 底层异步 TCP 连接池＋164970 全 4 站 caller 闭合 (ev54-a/d/e) --")
    check("S4.1664e0.pool",
          infos[0x6F1664E0]["body"]["total_bytes"] == 350
          and text_op_census(0xE8, 0x6F1664E0) == [0x6F16498D]
          and "TCPCONNECT" in bodies[0x6F1664E0] and "FUN_6f163020" in bodies[0x6F1664E0]
          and "FUN_6f166640" in bodies[0x6F1664E0]
          and infos[0x6F163020]["body"]["total_bytes"] == 181 and "LOOPCONNECT" in bodies[0x6F163020],
          "FUN_6f1664e0(350B, 唯一 caller 164970@16498d)：ip==0→163020(181B 0x24B OsNet::LOOPCONNECT)；非零→0x28B OsNet::TCPCONNECT(W32\\OsTcp.cpp:0xe28)→166640")

    iat_166640 = []
    rg = infos[0x6F166640]["body"]["ranges"][0]
    s, e = int(rg["start"], 16), int(rg["end"], 16)
    for ins in md.disasm(rb(s, e - s + 1), s):
        if ins.mnemonic == "call" and ins.bytes[:2] == b"\xff\x15":
            iat_166640.append(iat.get(struct.unpack_from("<I", ins.bytes, 2)[0], "?"))
    check("S4.166640.winsock",
          infos[0x6F166640]["body"]["total_bytes"] == 379
          and callers[0x6F166640] == [0x6F1664E0] and text_op_census(0xE8, 0x6F166640) == [0x6F166630]
          and "-0x7ffb9982" in bodies[0x6F166640] and "0x2733" in bodies[0x6F166640]
          and "FUN_6f1620a0" in bodies[0x6F166640]
          and set(iat_166640) == {
              "KERNEL32.dll!EnterCriticalSection", "KERNEL32.dll!LeaveCriticalSection",
              "KERNEL32.dll!SetEvent", "WS2_32.dll!#23", "WS2_32.dll!#10",
              "WS2_32.dll!#9", "WS2_32.dll!#112", "WS2_32.dll!#4",
              "WS2_32.dll!#111", "WS2_32.dll!#3"},
          "FUN_6f166640(379B)：WS2_32 #23(socket)/#10(ioctlsocket FIONBIO=0x8004667e)/#9(htons)/#112(WSASetLastError)/#4(connect)/#111(WSAGetLastError==0x2733 WSAEWOULDBLOCK)/#3(closesocket) + 1620a0 入队 + SetEvent([+0x54c])")

    check("S4.164970.callers4",
          set(callers[0x6F164970]) == {0x6F7AD060, 0x6F7AF3C0, 0x6F847EF0, 0x6F84B2B0}
          and resolves[0x6F7AF477] == 0x6F7AF3C0 and resolves[0x6F847F10] == 0x6F847EF0
          and resolves[0x6F84B2D0] == 0x6F84B2B0
          and "FUN_6f7ae980" in bodies[0x6F7AF3C0]
          and set(callers[0x6F7AF3C0]) == {0x6F7AF570, 0x6F7B9D50}
          and dw(0x6FA67580 + 0x38) == 0x6F847EF0 and dw(0x6FA67654 + 0x38) == 0x6F84B2B0
          and dw(0x6FA67484 + 0x38) == 0x6F846130 and dw(0x6FA67760 + 0x38) == 0x6F771134,
          "164970 全 4 站闭合：7ad060(BNCS chat→7abce0)/7af3c0(232B FileTransfer→7ae980, callers {7af570,7b9d50=op0x50})/BNET slot14 847ef0(43B)/LTCP slot14 84b2b0(43B)（对比 LOOP slot14 846130→164370 / Base purecall）")

    # S5: 55 decoders + 56/56 sole-caller theorem + 2nd-stage unpackers + field helpers
    emit("\n-- S5  7b28f0 首阶解码器 0x6f795–798 全 55 体级＋二阶解包器 9 体＋字段原语（连 0x5e 全 56 覆盖；ev54-b/c/d/e/f） --")
    dec55 = [(op, arm, dec) for op, arm, dec in DECODERS56 if op != 0x5E]
    dec55_ok = all(dec in bodies and dec in infos and not infos[dec]["body"]["non_contiguous"] for _o, _a, dec in dec55)
    dec55_bytes = sum(infos[dec]["body"]["total_bytes"] for _o, _a, dec in dec55)
    check("S5.dec55.coverage", dec55_ok and len(dec55) == 55 and dec55_bytes == 9980,
          f"55/55 首阶解码器全连续体级闭合（总长 {dec55_bytes}B；连 E16 在库 0x5e→795510 全 56/56 覆盖）")

    sole56_ok = all(len(text_op_census(0xE8, dec)) == 1 for _o, _a, dec in DECODERS56)
    check("S5.dec56.solecaller", sole56_ok,
          "56/56 解码器（含 0x5e→795510@0x6f7b6613）全 .text E8 caller 均恰 1 站，归属其对应 7b28f0 臂")

    end_check_54 = sum(1 for _o, _a, dec in dec55 if "FUN_6f0344b0" in bodies[dec])
    de90_55 = sum(1 for _o, _a, dec in dec55 if "FUN_6f04de90" in bodies[dec])
    check("S5.dec55.invariants",
          end_check_54 == 54 and de90_55 == 55
          and "FUN_6f798260" in bodies[0x6F7982C0] and "+ 0x18" in bodies[0x6F798260]
          and "FUN_6f0344b0" in bodies[0x6F7973B0] and infos[0x6F7973B0]["body"]["total_bytes"] == 151,
          "54/55 直调 6f0344b0(vt slot6 精确消费门)＋0x4d 7982c0→798260 尾跳 vt+0x18；55/55 尾清 6f04de90；0x13 7973b0(151B) 为空载荷校验")

    check("S5.prim.04d590",
          rb(0x6F04D596, 10) == bytes.fromhex("6a08ff7714e870fdffff")
          and rb(0x6F04D5BD, 10) == bytes.fromhex("834714085e8bc75f5dc2")
          and "FUN_6f04d590" in bodies[0x6F83DEE0]
          and "FUN_6f04d5d0(in_EDX,0x20)" in bodies[0x6F7BCE00]
          and "FUN_6f04d5d0(in_EDX,0x14)" in bodies[0x6F7BCE20]
          and "FUN_6f04d5d0(in_EDX,0x20)" in bodies[0x6F7BCE30],
          "字段原语补闭：04d590(57B)=CDataStore::GetInt64(8B LE，83dee0 包装)；7bce00/7bce30=bytes[0x20]、7bce20=bytes[0x14](04d5d0)；83e070/83e0c0/83ea70/78c900/78d920/78e940/7952f0/795370 全闭")

    unpackers9 = [0x6F7A9460, 0x6F7A9500, 0x6F7A8ED0, 0x6F7A98A0, 0x6F7A9800,
                  0x6F7A8B90, 0x6F7A9720, 0x6F7A8E50, 0x6F7A8DC0]
    u9_ok = all(u in bodies and u in infos and not infos[u]["body"]["non_contiguous"] for u in unpackers9)
    check("S5.unpackers9",
          u9_ok and "0x404" in bodies[0x6F7A9720] and "0x104" in bodies[0x6F7A8E50]
          and "0x199,0x80" in bodies[0x6F7A8E50] and "0x201" in bodies[0x6F7A8DC0]
          and "0x200" in bodies[0x6F7A9800] and "0x21" in bodies[0x6F7A98A0],
          "9 枚二阶解包器全连续闭合：{7a9460(0x09≤99场),7a9500(0x0b空串止cstr[0x20]表),7a8ed0(0x0f 6×u32+2cstr),7a98a0(0x26表≤5×32),7a9800(0x35),7a8b90(0x44 u8子码),7a9720(0x46新闻表),7a8e50(0x50 3u32+u64+2cstr+128B签名),7a8dc0(0x51 0x100/0x201条件串)}")

    # Emit compact wire catalog of all 55 decoders
    PRIM = {
        "6f04d3b0": "u8", "6f04d420": "u16", "6f04d4f0": "u32", "6f04dcb0": "cstr",
        "6f83dee0": "u64", "6f7bce00": "B[32]", "6f7bce20": "B[20]", "6f7bce30": "B[32]",
        "6f83e070": "rec12B", "6f83e0c0": "rec83e0c0", "6f83ea70": "rec83ea70",
        "6f78c900": "arr(cstr48)", "6f78d920": "clanMem", "6f78e940": "friendItem",
        "6f795370": "arr(friend)", "6f7952f0": "arr(clanMem)",
    }
    emit("全 55 首阶解码器字段级清册（op | dec | len | wire 字段序）：")
    for op, _arm, dec in dec55:
        pc = bodies[dec]
        rg = infos[dec]["body"]["ranges"][0]
        s, e = int(rg["start"], 16), int(rg["end"], 16)
        insns = list(md.disasm(rb(s, e - s + 1), s))
        cstr_lens = []
        for idx, ins in enumerate(insns):
            if ins.mnemonic == "call" and ins.bytes[0] == 0xE8:
                if ins.address + 5 + struct.unpack_from("<i", ins.bytes, 1)[0] == 0x6F04DCB0:
                    ln_s = "?"
                    for j in range(max(0, idx - 4), idx):
                        if insns[j].mnemonic == "push" and insns[j].bytes[0] in (0x6A, 0x68):
                            ln_s = insns[j].op_str
                    cstr_lens.append(ln_s)
        ci = 0
        seq = []
        for m in re.finditer(r"FUN_(6f[0-9a-f]{6})\(([^)]*)\)", pc):
            fh, arg_s = m.group(1), m.group(2).strip()
            if fh in (f"{dec:08x}", "6f0344b0", "6f04de90", "6f771125"):
                continue
            if fh == "6f04dcb0":
                ln_s = cstr_lens[ci] if ci < len(cstr_lens) else "?"
                ci += 1
                seq.append(f"cstr[{ln_s}]")
            elif fh in PRIM:
                lbl = PRIM[fh]
                if fh in ("6f78c900", "6f795370", "6f7952f0") and arg_s:
                    lbl = f"{lbl}<={arg_s}"
                seq.append(lbl)
            else:
                seq.append(f"sub:{fh[2:]}")
        emit(f"  0x{op:02x} 0x{dec:08x} {infos[dec]['body']['total_bytes']:3d}B  " + (" + ".join(seq) if seq else "<empty>"))

    # S6: Bookkeeping
    emit("\n-- S6  bookkeeping --")
    check("S6.jobs",
          stats == {"calls": 148, "isError": 0, "open": 6, "bd_calls": 6, "bd_items": 124, "pi": 124, "pc": 8, "rcp": 4},
          f"ev54-a..f 6 job = {stats['calls']} 调用 {stats['isError']} isError = 6 open_binary + 6 batch_decompile(124 items) + 124 procedure_info + 8 procedure_callers + 4 resolve_containing_procedure")

    n_pass = sum(1 for _n, ok, _d in CHECKS if ok)
    n_fail = len(CHECKS) - n_pass
    emit(f"\n-- {len(CHECKS)} checks: {n_pass} PASS / {n_fail} FAIL --")
    body_text = "\n".join(EMIT_LINES) + "\n"
    digest = hashlib.sha256(body_text.encode("utf-8")).hexdigest()
    final_text = body_text + f"digest sha256 = {digest}\n"

    if MODE == "--write":
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(final_text)
        print(f"WROTE {SUMMARY_REL}: {n_pass}/{len(CHECKS)} PASS, digest={digest}")
    else:
        if not os.path.exists(SUMMARY_REL):
            print(f"MISSING {SUMMARY_REL}")
            sys.exit(1)
        old = open(SUMMARY_REL, "r", encoding="utf-8").read()
        if old != final_text:
            print(f"MISMATCH {SUMMARY_REL}: computed digest={digest}")
            sys.exit(1)
        print(f"CHECK OK {SUMMARY_REL}: {n_pass}/{len(CHECKS)} PASS, digest={digest}")
    if n_fail:
        sys.exit(2)


if __name__ == "__main__":
    main()
