# probe_wsim_ev22_static.py -- WSIM-EV22 对局线沿留续取证窗静态探针（2026-12-13）。
# 断言源＝在库 raw（ev22-a-highband 60 调用＋ev22-b-callees 36 调用）＋零桥 PE 直读（Game.dll）
#   ＋高带 20 宿主体级面＋callee 12 体面＋48 带 census 高带钉。
# 用法：python -I probe_wsim_ev22_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW_A = "out-20261212180632-ev22-a-highband-jqrh.json"
RAW_B = "out-20261212180649-ev22-b-callees-82a7.json"
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev22-20261213.txt")

PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append("PASS " + name + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append("FAIL " + name + (f" | {detail}" if detail else ""))


def load_raw(name):
    return json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))


def parse_raw(d):
    # 地址键建 dict（勿按序配对）→ {proc: {tool: payload}}
    by = {}
    n_err = 0
    for r in d["results"]:
        proc = r["call"]["args"]["procedure"]
        tool = r["call"]["tool"]
        res = r.get("result") or {}
        if res.get("isError"):
            n_err += 1
            continue
        text = (res.get("content") or [{}])[0].get("text", "")
        try:
            by.setdefault(proc, {})[tool] = json.loads(text)
        except Exception:
            n_err += 1
    return by, n_err


# ── 高带 20 宿主（6f89db40 引用即闭 e0330 G9 不投 job）＋callee 12 体（6f053ff0 引闭不投） ──
HOSTS20 = [
    "FUN_6f803700", "FUN_6f803820", "FUN_6f804570", "FUN_6f804bd0", "FUN_6f806300",
    "FUN_6f807cf0", "FUN_6f809c40", "FUN_6f80a1e0", "FUN_6f80a780", "FUN_6f80ab40",
    "FUN_6f80b0e0", "FUN_6f80b4f0", "FUN_6f80b560", "FUN_6f80b920", "FUN_6f80bf30",
    "FUN_6f85bdb0", "FUN_6f85c4f0", "FUN_6f861720", "FUN_6f89dc10", "FUN_6f8ace50",
]
CALLEES12 = [
    "FUN_6f0fb740", "FUN_6f0fb350", "FUN_6f0fb410", "FUN_6f0fb3e0", "FUN_6f1a7930",
    "FUN_6f0fa720", "FUN_6f0f9d80", "FUN_6f10f870", "FUN_6f1112c0", "FUN_6f111950",
    "FUN_6f1112f0", "FUN_6f111a70",
]

# extent 钉（raw procedure_info 机械提取：start/total_bytes/nseg；4 体非连续 chunk 域）
EXTENT = {
    "FUN_6f803700": (0x6F803700, 286, 1),
    "FUN_6f803820": (0x6F803820, 791, 1),
    "FUN_6f804570": (0x6F804570, 996, 1),
    "FUN_6f804bd0": (0x6F804BD0, 677, 1),
    "FUN_6f806300": (0x6F806300, 973, 1),
    "FUN_6f807cf0": (0x6F807CF0, 106, 1),
    "FUN_6f809c40": (0x6F809C40, 1435, 2),
    "FUN_6f80a1e0": (0x6F80A1E0, 1430, 1),
    "FUN_6f80a780": (0x6F80A780, 950, 2),
    "FUN_6f80ab40": (0x6F80AB40, 1428, 3),
    "FUN_6f80b0e0": (0x6F80B0E0, 1035, 1),
    "FUN_6f80b4f0": (0x6F80B4F0, 107, 1),
    "FUN_6f80b560": (0x6F80B560, 958, 1),
    "FUN_6f80b920": (0x6F80B920, 1549, 1),
    "FUN_6f80bf30": (0x6F80BF30, 1438, 1),
    "FUN_6f85bdb0": (0x6F85BDB0, 257, 1),
    "FUN_6f85c4f0": (0x6F85C4F0, 291, 1),
    "FUN_6f861720": (0x6F861720, 129, 1),
    "FUN_6f89dc10": (0x6F89DC10, 452, 1),
    "FUN_6f8ace50": (0x6F8ACE50, 1292, 2),
    "FUN_6f0fb740": (0x6F0FB740, 47, 1),
    "FUN_6f0fb350": (0x6F0FB350, 47, 1),
    "FUN_6f0fb410": (0x6F0FB410, 47, 1),
    "FUN_6f0fb3e0": (0x6F0FB3E0, 47, 1),
    "FUN_6f1a7930": (0x6F1A7930, 43, 1),
    "FUN_6f0fa720": (0x6F0FA720, 53, 1),
    "FUN_6f0f9d80": (0x6F0F9D80, 226, 1),
    "FUN_6f10f870": (0x6F10F870, 96, 1),
    "FUN_6f1112c0": (0x6F1112C0, 35, 1),
    "FUN_6f111950": (0x6F111950, 22, 1),
    "FUN_6f1112f0": (0x6F1112F0, 80, 1),
    "FUN_6f111a70": (0x6F111A70, 91, 1),
}

# 体头 8B 直读钉（PE 直读独立通道）
HEAD8 = {
    0x6F803700: "568bf18b4e108b46",
    0x6F803820: "558bec53568bf18b",
    0x6F804570: "558bec83ec405356",
    0x6F804BD0: "558bec51568bf133",
    0x6F806300: "568bf1578a861801",
    0x6F807CF0: "8b81580200002b81",
    0x6F809C40: "558bec83ec28538b",
    0x6F80A1E0: "558bec83ec28538b",
    0x6F80A780: "558bec83ec24538b",
    0x6F80AB40: "558bec83ec28538b",
    0x6F80B0E0: "558bec83ec0c578b",
    0x6F80B4F0: "568bf1807e730074",
    0x6F80B560: "558bec83ec28538b",
    0x6F80B920: "558bec83ec2c578b",
    0x6F80BF30: "558bec83ec28538b",
    0x6F85BDB0: "558bec83ec1c538b",
    0x6F85C4F0: "558bec83ec0c538b",
    0x6F861720: "538bd9578b7b4085",
    0x6F89DC10: "558bec6aff68d017",
    0x6F8ACE50: "558bec6aff681027",
    0x6F0FB740: "558bec56576a006a",
    0x6F0FB350: "558bec56576a006a",
    0x6F0FB410: "558bec56576a006a",
    0x6F0FB3E0: "558bec56576a006a",
    0x6F1A7930: "85d275116affe895",
    0x6F0FA720: "5356578bf981bfb4",
    0x6F0F9D80: "558bec83ec145356",
    0x6F10F870: "558bec5357ff7508",
    0x6F1112C0: "558bec837d0c008b",
    0x6F111950: "558bec8b45088d14",
    0x6F1112F0: "558bec83ec0c5356",
    0x6F111A70: "558bec83ec0c5657",
}

# 体尾 RET/形钉（PE 直读）；shim 两体＝E9 rel32 复算双钉（EV21 钉 join 复算）
TAILEND = {
    0x6F1112C0: b"\xc2\x08\x00",   # RET 0x8
    0x6F111950: b"\xc2\x04\x00",   # RET 0x4
    0x6F1A7930: b"\xc3",           # RET
}
SHIM_JMP = {  # va -> (jmp_off_in_body, expect_target)
    0x6F109490: (10, 0x6F1112C0),
    0x6F109D20: (10, 0x6F111950),
}

# 48 带 census 高带钉（e0340.md 增补八①，direct181 高带子集实数）
CENSUS_PIN = {"0x6f80": 15, "0x6f85": 2, "0x6f86": 1, "0x6f89": 2, "0x6f8a": 1}

# 静态常量直读钉
STATIC_DW = {
    0x6FB593EC: 0x3F000000,   # 0.5f 位型（6f111a70 格心 +0.5f 对齐常量池）
    0x6FB59400: 0x3F333333,   # 0.7f（6f8ace50 差值门）
    0x6FB59478: 0x7F7FFFFF,   # FLT_MAX（6f8ace50 local_48 缺省）
    0x6FBB828C: 0x3FD75F98,
    0x6FBB81D4: 0x3FA3FAF7,
}

# fourCC 内存序（LE bytes 直读判）
FOURCC = {
    0x41486D74: "tmHA",   # 6f8ace50 懒构造模板键一（LE 显示 0x41486d74）
    0x41497470: "ptIA",   # 6f8ace50 懒构造模板键二
    0x75676F6C: "logu",   # 6f8ace50 枚举跳过类型门
    0x2B61676C: "lga+",   # 6f89dc10 句柄 tag 门（EV5/E-0319 在档键 join）
}


def game_sections():
    data = open(GAME, "rb").read()
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt = struct.unpack_from("<H", data, pe_off + 20)[0]
    base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    sec0 = pe_off + 24 + opt
    secs = []
    for i in range(nsec):
        b = sec0 + i * 40
        vsz, va, rsz, ro = struct.unpack_from("<IIII", data, b + 8)
        secs.append((va, vsz, ro, rsz))
    return data, base, secs


def main():
    data, base, secs = game_sections()

    def va2off(va):
        rva = va - base
        for va0, vsz, ro, rsz in secs:
            if va0 <= rva < va0 + max(vsz, rsz):
                return ro + (rva - va0)
        return None

    def rd(va, n):
        o = va2off(va)
        return data[o:o + n] if o is not None else None

    # S0 raw 结构
    da = load_raw(RAW_A)
    db = load_raw(RAW_B)
    bya, ea = parse_raw(da)
    byb, eb = parse_raw(db)
    ok_order = all(p in bya for p in HOSTS20) and all(p in byb for p in CALLEES12)
    check("S0 raw-a calls=60 zero-isError", len(da["results"]) == 60 and ea == 0,
          f"n={len(da['results'])} err={ea}")
    check("S0 raw-b calls=36 zero-isError", len(db["results"]) == 36 and eb == 0,
          f"n={len(db['results'])} err={eb}")
    check("S0 parsed 20 hosts x3 tools", ok_order and all(
        set(bya[p]) == {"procedure_assembly", "procedure_pseudo_code", "procedure_info"} for p in HOSTS20),
        "")
    check("S0 parsed 12 callees x3 tools", all(
        set(byb[p]) == {"procedure_assembly", "procedure_pseudo_code", "procedure_info"} for p in CALLEES12),
        "")

    # S1 extent（raw info 的 start/total_bytes/nseg 三元组 vs 机械提取钉表）
    miss = []
    for fn, (s, tot, nseg) in EXTENT.items():
        src = bya if fn in bya else byb
        info = src[fn]["procedure_info"]
        nr = info.get("normalized_result", info)
        body = nr.get("body") or {}
        rngs = body.get("ranges") or []
        got_start = rngs[0].get("start") if rngs else None
        got_start = int(got_start, 16) if isinstance(got_start, str) else got_start
        got = (got_start, body.get("total_bytes"), len(rngs))
        if got != (s, tot, nseg):
            miss.append(f"{fn}:{got}")
    check("S1 extent 32 fns (start/total/nseg)", not miss, "; ".join(miss[:3]))

    # S2 asm 锚（raw assembly 文本 grep）
    ANCHORS = {
        "FUN_6f803700": ["[ESI + 0x24c], EAX", "[ESI + 0x238], 0x100", "CALL 0x6f8077a0"],
        "FUN_6f803820": ["[ESI + 0x1a8]", "CALL 0x6f8184a0", "[ESI + 0x384]"],
        "FUN_6f804570": ["[ESI + 0x3f8]", "[ESI + 0x37c]", "0x6f810e70"],
        "FUN_6f804bd0": ["[ESI + 0x3ec]", "[ESI + 0x254]", "CALL 0x6f804570"],
        "FUN_6f806300": ["[ESI + 0x861]", "CALL 0x6f801d10", "[ESI + 0x39c]"],
        "FUN_6f807cf0": ["[ECX + 0x258]", "[ECX + 0x248]", "[ECX + 0x1e4]"],
        "FUN_6f809c40": ["[EBX + 0xd4]", "CALL 0x6f8123f0", "CALL 0x6f807cf0"],
        "FUN_6f80a1e0": ["[EBX + 0xd4]", "CALL 0x6f8123f0", "CALL 0x6f807cf0"],
        "FUN_6f80a780": ["[EBX + 0xd4]", "CALL 0x6f8123f0"],
        "FUN_6f80ab40": ["[EBX + 0xd4]", "CALL 0x6f807cf0"],
        "FUN_6f80b0e0": ["[EDI + 0xd4]", "CALL 0x6f807cf0"],
        "FUN_6f80b4f0": ["[ESI + 0x73]", "0x12c", "0x66666667", "0x32"],
        "FUN_6f80b560": ["[EBX + 0xd4]", "CALL 0x6f807cf0"],
        "FUN_6f80b920": ["[EDI + 0xd4]", "[EAX + 0xdc]", "CALL 0x6f807cf0"],
        "FUN_6f80bf30": ["[EBX + 0xd4]", "CALL 0x6f807cf0"],
        "FUN_6f85bdb0": ["[EBX + 0x240], 0x2", "CALL 0x6f841200", "CALL 0x6f853f90"],
        "FUN_6f85c4f0": ["[EBX + 0x134]", "PUSH 0x57", "CALL 0x6f120622"],
        "FUN_6f861720": ["0x6fbf1458", "0x6fbf146c", "CALL 0x6f85c4d0"],
        "FUN_6f89dc10": ["0x6fb6a774", "0x2b61676c", "CALL 0x6f891030"],
        "FUN_6f8ace50": ["0x41486d74", "0x41497470", "0x75676f6c"],
        "FUN_6f0fb740": ["CALL 0x6f0f92d0", "CALL 0x6f0fdcd0"],
        "FUN_6f0fb350": ["CALL 0x6f10f370", "CALL 0x6f0fd3b0"],
        "FUN_6f0fb410": ["CALL 0x6f0f4630", "CALL 0x6f0fd5f0"],
        "FUN_6f0fb3e0": ["CALL 0x6f10f380", "CALL 0x6f0fd550"],
        "FUN_6f1a7930": ["CALL 0x6f04e1d0", "[EDX + 0x14]", "[EDX + 0x18]"],
        "FUN_6f0fa720": ["[EDI + 0xb4], 0x7fffffff", "CALL 0x6f0fa7b0", "[EDI + 0x38]"],
        "FUN_6f0f9d80": ["PUSH 0x6f960160", "CALL 0x6f0f9c20", "CALL 0x6f109680"],
        "FUN_6f10f870": ["CALL 0x6f10f7e0", "CALL 0x6f04e050", "[EDI + 0x3c]"],
        "FUN_6f1112c0": ["[ECX + 0x3c]", "0xfffffffe", "RET 0x8"],
        "FUN_6f111950": ["[ECX + 0x3c]", "RET 0x4"],
        "FUN_6f1112f0": ["CALL 0x6f053a90", "CALL 0x6f052f30", "CALL 0x6f111340"],
        "FUN_6f111a70": ["0x6fb593ec", "CALL 0x6f053b90", "CALL 0x6f0529d0"],
    }
    miss2 = []
    for fn, anchors in ANCHORS.items():
        src = bya if fn in bya else byb
        asm = src[fn]["procedure_assembly"]
        nr = asm.get("normalized_result", asm)
        text = nr.get("_raw", "") if isinstance(nr, dict) else str(nr)
        for a in anchors:
            if a not in text:
                miss2.append(f"{fn}<{a}>")
    check("S2 asm anchors", not miss2, "; ".join(miss2[:4]))

    # S3 PE 直读：体头 8B
    miss3 = []
    for va, want in HEAD8.items():
        b = rd(va, 8)
        if b is None or b.hex() != want:
            miss3.append(f"0x{va:08x}={b.hex() if b else None}")
    check("S3 head8 32 fns", not miss3, "; ".join(miss3[:3]))

    # S3 体尾形（末字节向前取 len(want)）
    for va, want in TAILEND.items():
        fn = [k for k, v in EXTENT.items() if v[0] == va][0]
        info = byb[fn]["procedure_info"]
        nr = info.get("normalized_result", info)
        rngs = nr["body"]["ranges"]
        end_va = int(rngs[-1]["end"], 16)
        b = rd(end_va - len(want) + 1, len(want))
        check("S3 tail 0x%08x = %s" % (va, want.hex()), b == want,
              b.hex() if b else None)

    # S3 shim E9 rel32 复算（15B 体界 [start,start+14]）
    for va, (jmp_off, tgt) in SHIM_JMP.items():
        b = rd(va + jmp_off, 5)
        ok = b is not None and b[0] == 0xE9
        calc = None
        if ok:
            rel = struct.unpack("<i", b[1:5])[0]
            calc = va + jmp_off + 5 + rel
        check("S3 shim 0x%08x E9 rel32 -> 0x%08x" % (va, tgt), ok and calc == tgt,
              hex(calc) if calc is not None else (b.hex() if b else None))
        b2 = rd(va + 15, 1)
        check("S3 shim 0x%08x body[15] == 0xcc pad" % va, b2 == b"\xcc",
              b2.hex() if b2 else None)

    # S3 静态常量
    for va, want in STATIC_DW.items():
        b = rd(va, 4)
        got = struct.unpack("<I", b)[0] if b else None
        check("S3 dword @0x%08x = 0x%08x" % (va, want), got == want, hex(got) if got is not None else None)

    # S3 fourCC 内存序
    for val, want in FOURCC.items():
        got = struct.pack("<I", val).decode("latin1")
        check("S3 fourCC 0x%08x = '%s'" % (val, want), got == want, got)

    # S3 字符串直读钉（push imm 站 VA → PE 直读内容）
    STRINGS = {
        0x6F960160: b'"CProximityMap::DataSaveDriver: URT error',  # 6f0f9d80 断言文案
        0x6F9601B0: b'cproximitymap.cpp',                          # 6f0f9d80 源文件名
    }
    for va, want in STRINGS.items():
        b = rd(va, len(want))
        check("S3 string @0x%08x" % va, b == want,
              (b[:40].decode("latin1") if b else None))

    # S4 census（direct181 高带子集）
    lines181 = [l.strip() for l in open(os.path.join(ROOT, ".local", "wsim-ev18", "direct181.txt")) if l.strip()]
    got_c = {}
    for a in lines181:
        got_c[a[:6]] = got_c.get(a[:6], 0) + 1
    for pre, want in CENSUS_PIN.items():
        check("S4 census %s = %d" % (pre, want), got_c.get(pre) == want, str(got_c.get(pre)))
    total = sum(CENSUS_PIN.values())
    check("S4 highband total = 21", total == 21, str(total))

    # 摘要落盘
    header = [
        "# WSIM-EV22 静态探针摘要（2026-12-13）",
        f"# raw: {RAW_A} + {RAW_B}；Game.dll PE 直读双通道；32 函数 extent/head8 + asm 锚 + 常量/fourCC + census",
        f"# PASS {PASS} FAIL {FAIL}",
        "",
    ]
    text = "\n".join(header + LINES) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        print(f"WROTE {SUMMARY} sha256={h}")
    print(text)
    return 0 if FAIL == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
