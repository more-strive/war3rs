#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0154 P0 散洞探针：壳 0x46C214 双写一读/CAdManager 两表与广告串/relaunch 体/DAT_6fbb7fe0。

输入：
- Game.dll + War3.exe（本地字节直读）
- e154a/b 两 raw（spool 原名入库，消费 normalized_result）

期望值取自本刀两 raw 实测与零桥字节 dump，零猜测。
"""
import json
import hashlib
import struct
import sys
import io
import os

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(REPO, "evidence", "raw")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

RAWS = {
    "e154a": "out-20261111150350-e154a-admanager-vli8.json",
    "e154b": "out-20261111150351-e154b-relaunch-tail-ifsh.json",
}

fails = []
total = 0


def check(name, cond, detail=""):
    global total
    total += 1
    print("[%s] %s%s" % ("PASS" if cond else "FAIL", name, ("  -- " + detail) if detail and not cond else ""))
    if not cond:
        fails.append(name)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_sections(data):
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt = struct.unpack_from("<H", data, pe_off + 20)[0]
    base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        off = pe_off + 24 + opt + i * 40
        name = data[off : off + 8].rstrip(b"\x00").decode()
        vsz, va, rsz, roff = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, va, vsz, rsz, roff))
    return base, secs


def load_op(path, op):
    raw = json.load(open(path, encoding="utf-8"))
    out = []
    for res in raw.get("results", []):
        for c in res.get("result", {}).get("content", []):
            t = c.get("text", "")
            try:
                obj = json.loads(t)
            except Exception:
                continue
            if obj.get("operation") == op:
                out.append((obj.get("parameters", {}), obj.get("normalized_result")))
    return out


def main():
    print("== E-0154 P0 散洞探针 v1 ==")
    check("Game.dll 哈希", sha256_file(GAME_DLL) == GAME_SHA)
    check("War3.exe 哈希", sha256_file(WAR3_EXE) == EXE_SHA)
    for tag, f in RAWS.items():
        check("raw 在库 %s" % tag, os.path.isfile(os.path.join(RAW, f)), f)

    gdata = open(GAME_DLL, "rb").read()
    gbase, gsecs = parse_sections(gdata)
    edata = open(WAR3_EXE, "rb").read()
    ebase, esecs = parse_sections(edata)

    def u32_g(va):
        rva = va - gbase
        for n, v, z, r, o in gsecs:
            if v <= rva < v + z:
                d = rva - v
                return struct.unpack_from("<I", gdata, o + d)[0] if d < r else None
        return None

    def bytes_e(va, n):
        rva = va - ebase
        for n_, v, z, r, o in esecs:
            if v <= rva < v + z:
                d = rva - v
                if d + n <= r:
                    return edata[o + d : o + d + n]
        return None

    def find_g(needle):
        nb = needle.encode()
        for name, v, z, r, o in gsecs:
            if r:
                seg = gdata[o : o + r]
                if seg.find(nb) >= 0:
                    return True
        return False

    # 1. 壳 0x46C214：双写一读字节形态（零桥定案）
    # 1. 壳 0x46C214：双写一读字节形态（零桥定案；opcode 在 imm 前一字节）
    check("0x404733 第二写点 = a3 14 c2 46 00（mov ds:[0x46C214],eax）",
          bytes_e(0x404733, 5) == bytes([0xA3, 0x14, 0xC2, 0x46, 0x00]), str(bytes_e(0x404733, 5)))
    check("0x404757 读点 = a1 14 c2 46 00（mov eax,ds:[0x46C214]）",
          bytes_e(0x404757, 5) == bytes([0xA1, 0x14, 0xC2, 0x46, 0x00]), str(bytes_e(0x404757, 5)))
    check("0x4046da 桩后写点 = a3 14 c2 46 00（call eax 返回值落存）",
          bytes_e(0x4046da, 5) == bytes([0xA3, 0x14, 0xC2, 0x46, 0x00]), str(bytes_e(0x4046da, 5)))
    check("相邻全局 0x46C218 比较（0x404738: cmp ds:[0x46C218],0）",
          bytes_e(0x404738, 7) == bytes([0x83, 0x3D, 0x18, 0xC2, 0x46, 0x00, 0x00]))
    # 0x46C214 全库立即数恰三处
    t2 = next(s for s in esecs if s[0] == ".text")
    text = edata[t2[4] : t2[4] + t2[3]]
    needle = struct.pack("<I", 0x46C214)
    hits = 0
    i = text.find(needle)
    while i >= 0:
        hits += 1
        i = text.find(needle, i + 1)
    check("War3.exe 0x46C214 立即数恰 3 处（一桩写+一函数写+一读）", hits == 3, str(hits))

    # 2. CAdManager 两表槽值（零桥直读复核）
    main_expect = [0x6F0A1F00, 0x6F0CA2A0, 0x6F2ACF98, 0x6F0A2730, 0x6F0BCE10, 0x6F0A26B0, 0x6F0BCE40, 0x6F0BCDF0, 0x6F0A1B70]
    got = [u32_g(0x6F97C4E0 + i * 4) for i in range(9)]
    check("CAdManager 主表 9 槽值", got == main_expect, str([hex(x or 0) for x in got]))
    second_expect = [0x6F031FB0, 0x6F2AD600, 0x6F056AF0, 0x6F2CF9B0, 0x6F0562E0, 0x6F056300]
    got2 = [u32_g(0x6F97C508 + i * 4) for i in range(6)]
    check("CAdManager 第二表 6 槽值", got2 == second_expect, str([hex(x or 0) for x in got2]))
    check("第二表 slot3 = URL 流主体 0x6f2cf9b0（E-0004b 锚）", got2[3] == 0x6F2CF9B0)

    # 3. 广告事件处理器体（e154a raw）
    ps = {p.get("procedure"): nr for p, nr in load_op(os.path.join(RAW, RAWS["e154a"]), "procedure_pseudo_code")}
    ad = ps.get("0x6f2cf9b0", "")
    check("广告体在库（e154a）", len(ad) > 400, str(len(ad)))
    for s in [
        "Downloading ad [%s] from Battle.net",
        "Error %d downloading ad [%s] from Battle.net",
        "Now displaying ad [%s]",
        "sent us ad [%s] when we weren",
    ]:
        check("广告日志串在体：%s…" % s[:24], s in ad)
    check("下载体 FUN_6f7917c0 在体", "FUN_6f7917c0" in ad)
    check("显示件构造 FUN_6f2a8ff0 在体", "FUN_6f2a8ff0" in ad)
    check("分配名串锚 DAT_6f952094（Ordinal_401(0x28,…)）", "DAT_6f952094" in ad)
    # 日志串本体在 .rdata
    check("日志串本体在数据段", find_g("Downloading ad [%s] from Battle.net"))
    # 主表 slot2 薄壳 + 第二表 slot1 析构形态
    check("主表 slot2=标量析构薄壳（尾调 0x6f2adf70）", "FUN_6f2adf70" in ps.get("0x6f2acf98", ""))
    check("第二表 slot1=析构（FUN_6f2aa550 清理）", "FUN_6f2aa550" in ps.get("0x6f2ad600", ""))
    callers = load_op(os.path.join(RAW, RAWS["e154a"]), "procedure_callers")
    check("0x6f2cf9b0 callers 空（纯表槽虚派发）", callers and callers[0][1] == [])

    # 4. relaunch 体（e154b raw）
    ps2 = {p.get("procedure"): nr for p, nr in load_op(os.path.join(RAW, RAWS["e154b"]), "procedure_pseudo_code")}
    rl = ps2.get("0x6f2ce350", "")
    check("relaunch 体在库", len(rl) > 600, str(len(rl)))
    for s in ["Warcraft III.exe", "Frozen Throne.exe", "War3.mpq", "War3Patch.mpq",
              "War3_med.mpq", "War3Patch_med.mpq", "War3_low.mpq", "War3Patch_low.mpq"]:
        check("relaunch 名串在体：%s" % s, s in rl)
    check("切换判定 = DAT_6fb592f0（0→ROC/1→TFT）", "DAT_6fb592f0" in rl)
    check("六档链装载 FUN_6f794870 在体", "FUN_6f794870" in rl)
    callers2 = {p.get("procedure"): nr for p, nr in load_op(os.path.join(RAW, RAWS["e154b"]), "procedure_callers")}
    check("relaunch callers = CMainMenu 槽3(0x6f2d2410)+槽21(0x6f2d78a0)",
          callers2.get("0x6f2ce350") == ["0x6f2d2410", "0x6f2d78a0"], str(callers2.get("0x6f2ce350")))

    # 5. DAT_6fbb7fe0 xrefs（e154b raw）
    xs = {p.get("address"): nr for p, nr in load_op(os.path.join(RAW, RAWS["e154b"]), "xrefs")}
    expect_xs = ["0x6f020d63", "0x6f020d79", "0x6f020e7b", "0x6f020e82", "0x6f0210e8", "0x6fb59030"]
    check("DAT_6fbb7fe0 xrefs 六处（五在装载序体 0x6f020d-0x6f021 区+一数据 0x6fb59030）",
          xs.get("0x6fbb7fe0") == expect_xs, str(xs.get("0x6fbb7fe0")))

    print()
    print("断言 %d 项，FAIL %d" % (total, len(fails)))
    if fails:
        for f in fails:
            print("  FAIL:", f)
        sys.exit(1)
    print("ALL PASS")


if __name__ == "__main__":
    main()
