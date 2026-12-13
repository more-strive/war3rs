#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev25_static.py — WSIM-EV25 对局线沿留续取证窗 R296 静态探针

断言机械取自：
  - 本窗 2 job raw（evidence/raw/out-20261213031121-ev25-a-bigband-swsk.json、
    out-20261213031135-ev25-b-callees-5itp.json）
  - 在库 raw join（ev16-b / e0340z / ev24-a-bigband）
  - 零桥 PE 直读（Game.dll：跳表/双表/包装体/α 表/钉值字节）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

命名空间注记：raw 前缀 ev25-a..d 2026-12-12 菜单线 E-0341 窗 job 在档（e0341.md:316-319）＝
本窗 job 名 ev25-a-bigband / ev25-b-callees 文件名后缀可辨（EV24 先例同形）。

用法：
  python -I evidence/parsers/probe_wsim_ev25_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev25_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev25_static.py --check    # 对摘要核哈希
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
RAW_A = "out-20261213031121-ev25-a-bigband-swsk.json"
RAW_B = "out-20261213031135-ev25-b-callees-5itp.json"
RAW_A_SHA = "72918f805b3517282707f0cc27037b68f5d7f0171e1d0c4851b68172103e129d"
RAW_B_SHA = "867dc942ba38cc12aa4dc2ba721ce86d52a7c78682f6beb0a904447885c08fae"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev25-20261213.txt")

_results = []
_digests = {}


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


def index_raw(j):
    idx = {}
    bad = 0
    for r in j["results"]:
        nr = norm(r)
        if isinstance(nr, dict) and nr.get("isError"):
            bad += 1
        a = r["call"]["args"]
        idx[(r["call"]["tool"], str(a.get("procedure", a.get("address", ""))))] = nr
    return idx, bad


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
                return data[o : o + n]
        return b""

    return read


def main():
    read = pe_init()
    ja = load_raw(RAW_A)
    jb = load_raw(RAW_B)
    ia, bada = index_raw(ja)
    ib, badb = index_raw(jb)

    # S1 raw 完整性
    check("S1a ev25-a 54 调用零 isError", (len(ja["results"]), bada) == (54, 0), True)
    check("S1b ev25-b 24 调用零 isError", (len(jb["results"]), badb) == (24, 0), True)
    check("S1c raw A sha256", hashlib.sha256(open(os.path.join(ROOT, 'evidence', 'raw', RAW_A), 'rb').read()).hexdigest(), RAW_A_SHA)
    check("S1d raw B sha256", hashlib.sha256(open(os.path.join(ROOT, 'evidence', 'raw', RAW_B), 'rb').read()).hexdigest(), RAW_B_SHA)

    # S2 体级尺寸表（job 单源）
    sizes = {
        "FUN_6f248ba0": (7, 1), "FUN_6f248e70": (7, 1), "FUN_6f248e80": (7, 1),
        "FUN_6f249340": (7, 1), "FUN_6f24a520": (7, 1),
        "FUN_6f375220": (157, 14), "FUN_6f375ca0": (512, 18), "FUN_6f376d00": (112, 6),
        "FUN_6f377400": (446, 27), "FUN_6f377b90": (229, 13), "FUN_6f3a62a0": (1604, 84),
        "FUN_6f3a6a00": (103, 8), "FUN_6f3a6af0": (1448, 58), "FUN_6f3ae4d0": (12, 1),
        "FUN_6f4765f0": (715, 42), "FUN_6f477a50": (1012, 48), "FUN_6f4791b0": (533, 37),
        "FUN_6f67ead0": (190, 11),
        "FUN_6f0a9880": (287, 6), "FUN_6f0b0230": (34, 1), "FUN_6f0fa210": (43, 5),
        "FUN_6f349040": (103, 8), "FUN_6f372a90": (198, 1), "FUN_6f373c00": (2121, 195),
        "FUN_6f3785b0": (261, 26), "FUN_6f3786c0": (382, 44),
    }
    got = {}
    for (tool, proc), nr in {**ia, **ib}.items():
        if tool == "procedure_info" and isinstance(nr, dict):
            got[proc] = (nr.get("length"), nr.get("basicblock_count"))
    check("S2 26 体尺寸/块表", got, sizes)

    # S3 五槽 getter 字节钉（0x6f24 带 5 体）
    for va, pat in [(0x6F248BA0, "8b8150 02 0000c3"), (0x6F248E70, "8b8148 02 0000c3"),
                    (0x6F248E80, "8b814c 02 0000c3"), (0x6F249340, "8b8154 02 0000c3"),
                    (0x6F24A520, "8b8158 02 0000c3")]:
        want = pat.replace(" ", "")
        check(f"S3 getter {va:#x} 头 7B", read(va, 7).hex(), want)

    # S4 小体钉
    check("S4a 6f3ae4d0 12B", read(0x6F3AE4D0, 12).hex(), "e84ba0feff8b804c020000c3")
    check("S4b 6f0fa210 头 16B", read(0x6F0FA210, 16).hex(), "558bec8b4d088379 38ff7409b8010000".replace(" ", ""))
    check("S4c 6f0b0230 头 8B", read(0x6F0B0230, 8).hex(), "558bec8b91e80100")

    # S5 6f3520f0 双跳表（零桥直读）
    bt = read(0x6F352764, 18)
    check("S5a byte 压缩表 @0x6f352764", bt.hex(), "000104020404040404040404040404040403")
    ta = [struct.unpack_from("<I", read(0x6F352750 + i * 4, 4), 0)[0] for i in range(5)]
    check("S5b 跳表 A[0..4]", [hex(x) for x in ta],
          ["0x6f3524c8", "0x6f352492", "0x6f3524e2", "0x6f352460", "0x6f352477"])
    tb = [struct.unpack_from("<I", read(0x6F352778 + i * 4, 4), 0)[0] for i in range(4)]
    check("S5c 跳表 B[0..3]（0x308..0x30b）", [hex(x) for x in tb],
          ["0x6f352594", "0x6f3525e4", "0x6f352647", "0x6f3526f4"])

    # S6 6f29d8c0 全局槽 run（自 ev24-a raw asm 机械提取复演）
    zasm = json.load(open(os.path.join(ROOT, ".local-wsim-ev25-cache", "ev24a_asm_6f29d8c0.txt"), encoding="utf-8")) \
        if os.path.exists(os.path.join(ROOT, ".local-wsim-ev25-cache", "ev24a_asm_6f29d8c0.txt")) else None
    ev24a = load_raw("out-20261213012858-ev24-a-bigband-mffz.json")
    i24, _ = index_raw(ev24a)
    asm = i24[("procedure_assembly", "FUN_6f29d8c0")]
    if isinstance(asm, dict):
        asm = json.dumps(asm, ensure_ascii=False)
    low = asm.lower()
    forms = sorted(set(m.group(0).lower() for m in __import__("re").finditer(r"0x6f97a[0-9a-f]{3}", low)))
    check("S6a 全局形数 34", len(forms), 34)
    check("S6b run 端点", (forms[0], forms[-1]), ("0x6f97a3d4", "0x6f97a7d4"))
    refs = [ln for ln in asm.splitlines() if "0x6f97a" in ln.lower()]
    lines_low = [ln.lower() for ln in asm.splitlines()]
    movcall = sum(1 for i in range(len(lines_low) - 1)
                  if "mov ecx, 0x6f97a" in lines_low[i]
                  and "call 0x6f090b00" in lines_low[i + 1])
    check("S6c MOV ECX,global 邻接 CALL 6f090b00 对 30", movcall, 30)
    check("S6d 含 0x6f97a 引用总行 38", len(refs), 38)

    # S7 overlay α 类面（零桥）
    check("S7a 包装体 FUN_6f703b80 字节", read(0x6F703B80, 10).hex(), "ba030000 00e986f8ffff".replace(" ", ""))
    check("S7b α byte 表 @0x6fa54518", read(0x6FA54518, 4).hex(), "4080c0ff")
    buckets = [struct.unpack_from("<I", read(0x6FA58108 + i * 4, 4), 0)[0] for i in range(20)]
    check("S7c 桶表 @0x6fa58108", [hex(x) for x in buckets],
          ["0x0", "0x4", "0x3", "0xd", "0x2", "0xa", "0x8", "0x1", "0x5", "0x10",
           "0xf", "0x13", "0xe", "0x12", "0x11", "0x7", "0x2", "0x9", "0x6", "0x15"])
    classes = [struct.unpack_from("<I", read(0x6FA58158 + i * 4, 4), 0)[0] for i in range(20)]
    check("S7d 类表 @0x6fa58158 初值", [hex(x) for x in classes],
          ["0x0"] * 16 + ["0x2", "0x1", "0x1", "0x1"])
    blob = read(0x6F717B40, 30).hex()
    check("S7e 6f7178d0 尾环钉 30B", blob,
          "8b965881a56f8b8e0881a56fe8bfb8feff8984375881a56f83c60483fe50")
    check("S7f 6f73ee20 站窗 0x6f73ee60 起 30B", read(0x6F73EE60, 30).hex(),
          "e8cb61feff8bd7b8010000008b9ad4010000895ddc85db750f8bd08d4b02")
    check("S7g 6f7160f0 末站窗 0x6f716200 起 17B", read(0x6F716200, 17).hex(),
          "e87bd9feff8bd78943588d4f03e8fed1fe")

    # S8 E8/E9 census 复演（→6f703410 恰 4；→6f703b80 恰 10 站）
    e = struct.unpack_from("<I", open(DLL, "rb").read(), 0x3C)[0]
    data = open(DLL, "rb").read()
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    opt = struct.unpack_from("<H", data, e + 20)[0]
    imgbase = struct.unpack_from("<I", data, e + 24 + 28)[0]
    off0 = e + 24 + opt
    vsize0, va0, rsize0, rraw0 = struct.unpack_from("<IIII", data, off0 + 8)
    text = data[rraw0 : rraw0 + rsize0]
    base = imgbase + va0

    def census(target):
        hits = []
        for i in range(len(text) - 5):
            if text[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", text, i + 1)[0]
                if base + i + 5 + rel == target:
                    hits.append(base + i)
        return hits

    c410 = census(0x6F703410)
    check("S8a E8/E9→FUN_6f703410 恰 4", [hex(x) for x in sorted(c410)],
          ["0x6f703b85", "0x6f71620d", "0x6f717b4c", "0x6f73ee7e"])
    c3b80 = census(0x6F703B80)
    check("S8b E8→FUN_6f703b80 恰 10 站", len(c3b80), 10)
    check("S8c 站集含 0x6f7161e6/f5/200+0x6f725c26+0x6f729c82+0x6f737022+0x6f749ecd",
          set(hex(x) for x in c3b80) >= {"0x6f7161e6", "0x6f7161f5", "0x6f716200",
                                          "0x6f725c26", "0x6f729c82", "0x6f737022", "0x6f749ecd"}, True)

    # S9 callee 体钉（job B 单源）
    asm85b0 = ib[("procedure_assembly", "FUN_6f3785b0")]
    if isinstance(asm85b0, dict):
        asm85b0 = json.dumps(asm85b0, ensure_ascii=False)
    check("S9a 6f3785b0 类型核 6f6372b0/通知 6f36ce90 在体",
          ("0x6f6372b0" in asm85b0, "0x6f36ce90" in asm85b0), (True, True))
    asm86c0 = ib[("procedure_assembly", "FUN_6f3786c0")]
    if isinstance(asm86c0, dict):
        asm86c0 = json.dumps(asm86c0, ensure_ascii=False)
    check("S9b 6f3786c0 类型核 6f667470/通知 6f1cb860/双表域 +0x2c/+0x3c",
          ("0x6f667470" in asm86c0, "0x6f1cb860" in asm86c0,
           "[EBX + 0x2c]" in asm86c0, "[EBX + 0x3c]" in asm86c0), (True, True, True, True))
    pc73c00 = ib[("procedure_pseudo_code", "FUN_6f373c00")]
    if isinstance(pc73c00, dict):
        pc73c00 = json.dumps(pc73c00, ensure_ascii=False)
    check("S9c 6f373c00 CAgentPtr_VCUnit RTTI 串锚（Ghidra 串形）",
          "CAgentPtr_VCUnit" in pc73c00, True)
    asm91b0 = ia[("procedure_assembly", "FUN_6f4791b0")]
    if isinstance(asm91b0, dict):
        asm91b0 = json.dumps(asm91b0, ensure_ascii=False)
    check("S9d 6f4791b0 0xa9/0xaa 单站位分序列",
          ("AND AL, 0x10" in asm91b0, "ADD ESI, 0xaa" in asm91b0,
           "MOV ESI, 0xab" in asm91b0, "MOV ESI, 0xdd" in asm91b0,
           "MOV ESI, 0x53" in asm91b0), (True, True, True, True, True))
    asm22a90 = ib[("procedure_assembly", "FUN_6f372a90")]
    if isinstance(asm22a90, dict):
        asm22a90 = json.dumps(asm22a90, ensure_ascii=False)
    check("S9e 6f372a90 直线体调 6f373c00(预算0xc)/6f379120/6f2735e0",
          ("CALL 0x6f373c00" in asm22a90, "PUSH 0xc" in asm22a90,
           "CALL 0x6f379120" in asm22a90, "CALL 0x6f2735e0" in asm22a90), (True, True, True, True))
    asm0fa = ib[("procedure_assembly", "FUN_6f0fa210")]
    if isinstance(asm0fa, dict):
        asm0fa = json.dumps(asm0fa, ensure_ascii=False)
    check("S9f 6f0fa210 代数门/vt+0x10 销毁站", ("CMP dword ptr [ECX + 0x38], -0x1" in asm0fa,
          "CALL dword ptr [EAX + 0x10]" in asm0fa), (True, True))
    asm9040 = ib[("procedure_assembly", "FUN_6f349040")]
    if isinstance(asm9040, dict):
        asm9040 = json.dumps(asm9040, ensure_ascii=False)
    check("S9g 6f349040 'lga+' 支/句柄解析/引用减清槽",
          ("0x2b61676c" in asm9040, "CALL 0x6f037350" in asm9040,
           "CALL 0x6f34c2f0" in asm9040, "MOV dword ptr [EDI], 0x0" in asm9040), (True, True, True, True))

    # S10 宿主面 join 钉（job A 单源）
    asm5ca0 = ia[("procedure_assembly", "FUN_6f375ca0")]
    if isinstance(asm5ca0, dict):
        asm5ca0 = json.dumps(asm5ca0, ensure_ascii=False)
    check("S10a 6f375ca0 三 callee join {6f275d90,6f379560,6f379120}",
          tuple(("CALL 0x" + x) in asm5ca0 for x in ("6f275d90", "6f379560", "6f379120")), (True, True, True))
    asm7400 = ia[("procedure_assembly", "FUN_6f377400")]
    if isinstance(asm7400, dict):
        asm7400 = json.dumps(asm7400, ensure_ascii=False)
    check("S10b 6f377400 选入/移除双 callee {6f379560,6f379450}",
          ("CALL 0x6f379560" in asm7400, "CALL 0x6f379450" in asm7400), (True, True))
    asm502 = ia[("procedure_assembly", "FUN_6f375220")]
    if isinstance(asm502, dict):
        asm502 = json.dumps(asm502, ensure_ascii=False)
    check("S10c 6f375220 主臂 [ESI+0x24c]→6f379560",
          ("MOV ECX, dword ptr [ESI + 0x24c]" in asm502, "CALL 0x6f379560" in asm502), (True, True))
    asm522 = ia[("procedure_assembly", "FUN_6f377b90")]
    if isinstance(asm522, dict):
        asm522 = json.dumps(asm522, ensure_ascii=False)
    check("S10d 6f377b90 kind 三分 4/1/2",
          ("CMP EAX, 0x4" in asm522, "CMP EAX, 0x1" in asm522, "CMP EAX, 0x2" in asm522,
           "CALL 0x6f346a60" in asm522, "CALL 0x6f373ac0" in asm522, "CALL 0x6f376d00" in asm522),
          (True, True, True, True, True, True))
    check("S10e 6f349040 属 job B", ("procedure_assembly", "FUN_6f349040") in ib, True)

    # 汇总
    npass = sum(1 for _, ok, _ in _results if ok)
    print(f"WSIM-EV25 静态探针：{npass}/{len(_results)} PASS")
    for name, ok, msg in _results:
        if not ok:
            print(f"  FAIL {name}: {msg}")
    if npass != len(_results):
        sys.exit(1)
    digest = hashlib.sha256(
        "\n".join(f"{n}\t{m}" for n, ok, m in _results).encode("utf-8")
    ).hexdigest()
    _digests["results"] = digest
    _digests["count"] = len(_results)
    if "--write" in sys.argv:
        body = (
            f"probe_wsim_ev25_static.py R296\n"
            f"checks={len(_results)} pass={npass}\n"
            f"dll_sha256={DLL_SHA}\n"
            f"raw_a={RAW_A} sha256={RAW_A_SHA}\n"
            f"raw_b={RAW_B} sha256={RAW_B_SHA}\n"
            f"assert_digest_sha256={digest}\n"
        )
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print("summary written:", SUMMARY)
    if "--check" in sys.argv:
        body = open(SUMMARY, encoding="utf-8").read()
        want = f"assert_digest_sha256={digest}"
        check("summary digest match", want in body, True)
        print("summary check:", "OK" if want in body else "MISMATCH")


if __name__ == "__main__":
    main()
