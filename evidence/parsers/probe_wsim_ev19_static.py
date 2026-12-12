# probe_wsim_ev19_static.py -- WSIM-EV19 对局线沿留续取证窗静态探针（2026-12-12）。
# 断言源＝在库五 raw（ev19-a/b/c/d/e）＋零桥 PE 直读（Game.dll）＋四档面现文。
# 用法：python -I probe_wsim_ev19_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = {
    "a": "out-20261212135930-ev19-a-refresh-bodies-zslq.json",
    "b": "out-20261212135935-ev19-b-getter-bodies-aot9.json",
    "c": "out-20261212135939-ev19-c-fivetables-4ke0.json",
    "d": "out-20261212140150-ev19-d-slotresolve-dvfc.json",
    "e": "out-20261212140154-ev19-e-hostbodies-1odm.json",
}
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev19-20261212.txt")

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


def norm(r):
    sc = r["result"].get("structuredContent")
    nr = sc.get("normalized_result") if isinstance(sc, dict) else None
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            return nr
    return nr


def load_raw(key):
    p = os.path.join(ROOT, "evidence", "raw", RAW[key])
    return json.load(open(p, encoding="utf-8"))


def cm(doc):
    out = {}
    for r in doc["results"]:
        out[(r["call"]["tool"], json.dumps(r["call"].get("args", {}), sort_keys=True))] = r
    return out


def get_cm(m, tool, args):
    r = m.get((tool, json.dumps(args, sort_keys=True)))
    return (None, None) if r is None else (r, norm(r))


def info_of(m, proc):
    _, nr = get_cm(m, "procedure_info", {"procedure": proc})
    return nr


def asm_lines(m, proc):
    _, nr = get_cm(m, "procedure_assembly", {"procedure": proc})
    t = nr if isinstance(nr, str) else ""
    out = []
    for l in t.split("\n"):
        l = l.strip()
        if ":" in l:
            a, _, rest = l.partition(":")
            try:
                out.append((int(a, 16), rest.strip()))
            except ValueError:
                pass
    return out


def callers_of(m, proc):
    _, nr = get_cm(m, "procedure_callers", {"procedure": proc})
    if nr is None:
        return None
    return nr if isinstance(nr, list) else (nr or {}).get("references", [])


# ---------- 零桥 PE 通道 ----------
def pe_sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vsize, raw, rsize))
    return secs


def va2off(secs, va):
    for sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def rd(data, secs, va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--write"
    # R0 在库与零 isError
    for k in RAW:
        p = os.path.join(ROOT, "evidence", "raw", RAW[k])
        check(f"R0 raw {k} 在库", os.path.exists(p), RAW[k])
    docs = {k: load_raw(k) for k in RAW}
    no_err = True
    for k in RAW:
        for r in docs[k]["results"]:
            n = norm(r)
            if isinstance(n, dict) and n.get("isError"):
                no_err = False
    check("R0 五 raw 零 isError", no_err)

    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("R1 Game.dll 基线哈希", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", sha[:16])
    secs = pe_sections(data)

    def pes(va, n):
        return rd(data, secs, va, n)

    # ---------- S1 刷新臂链（ev19-a） ----------
    a = cm(docs["a"])
    inf = info_of(a, "FUN_6f34f3a0")
    check("S1a 6f34f3a0 134B/6 块", inf and inf["body"]["total_bytes"] == 134 and inf["basicblock_count"] == 6)
    asm = asm_lines(a, "FUN_6f34f3a0")
    d = {ad: t for ad, t in asm}
    check("S1b 单例槽读站", d.get(0x6F34F3C8) == "MOV EAX, [0x6fbe6350]")
    check("S1c 分配站四参+ctor 直连",
          d.get(0x6F34F3DB) == "PUSH 0x6f98c4f8" and d.get(0x6F34F3E0) == "PUSH 0x454"
          and d.get(0x6F34F3E5) == "CALL 0x6f120628" and d.get(0x6F34F3FD) == "CALL 0x6f349fa0")
    check("S1d 销毁支 CMOVNZ+单例写站",
          d.get(0x6F34F40B) == "TEST ESI, ESI" and d.get(0x6F34F40D) == "CMOVNZ ECX, EDX"
          and d.get(0x6F34F410) == "MOV dword ptr [0x6fbe6350], ECX")
    rr = callers_of(a, "FUN_6f34f3a0") or []
    bands = {}
    for x in rr:
        ad = x if isinstance(x, str) else x.get("address", "0x0")
        bands[int(ad, 16) >> 16] = bands.get(int(ad, 16) >> 16, 0) + 1
    check("S1e callers 424 站/27 带", len(rr) == 424 and len(bands) == 27, f"{len(rr)}/{len(bands)}")
    check("S1f 带分布钉值", bands.get(0x6F35) == 119 and bands.get(0x6F3A) == 46
          and bands.get(0x6F39) == 34 and bands.get(0x6F1F) == 33 and bands.get(0x6F37) == 22
          and bands.get(0x6F1E) == 21 and bands.get(0x6F36) == 20 and bands.get(0x6F34) == 16)
    inf = info_of(a, "FUN_6f355060")
    check("S1g 6f355060 30B/3 块", inf and inf["body"]["total_bytes"] == 30 and inf["basicblock_count"] == 3)
    asm = asm_lines(a, "FUN_6f355060")
    d = {ad: t for ad, t in asm}
    check("S1h 施加体两站", d.get(0x6F355069) == "CALL 0x6f350c90" and d.get(0x6F355074) == "CALL 0x6f355050")
    rr = callers_of(a, "FUN_6f355060") or []
    only = [x if isinstance(x, str) else x.get("address") for x in rr]
    check("S1i 施加体 callers 恰 1=0x6f359920", only == ["0x6f359920"], str(only))
    s = pes(0x6F98C4F8, 12)
    check("S1j PE 串钉 CGameUI.cpp", s.startswith(b"CGameUI.cpp\x00"), repr(s[:16]))

    # ---------- S2 getter 柄链（ev19-b） ----------
    b = cm(docs["b"])
    inf = info_of(b, "FUN_6f17d6b0")
    check("S2a 6f17d6b0 139B/11 块", inf and inf["body"]["total_bytes"] == 139 and inf["basicblock_count"] == 11)
    asm = asm_lines(b, "FUN_6f17d6b0")
    d = {ad: t for ad, t in asm}
    check("S2b 空门/哈希/串等三站",
          d.get(0x6F17D6BA) == "CMP dword ptr [ESI + 0x24], -0x1"
          and d.get(0x6F17D6CF) == "CALL 0x6f120694"
          and d.get(0x6F17D703) == "CALL 0x6f12070c")
    check("S2c 节点两域站", d.get(0x6F17D6F0) == "CMP dword ptr [ESI + 0x8], EBX"
          and d.get(0x6F17D6F5) == "MOV EAX, dword ptr [ESI + 0x1c]")
    rr = callers_of(b, "FUN_6f17d6b0") or []
    names = sorted(x if isinstance(x, str) else x.get("address") for x in rr)
    check("S2d 查体 callers 9 站全 0x6f17 族", len(rr) == 9 and all(x.startswith("0x6f17") for x in names), str(names))
    inf = info_of(b, "FUN_6f17ab70")
    check("S2e 6f17ab70 142B/1 块", inf and inf["body"]["total_bytes"] == 142 and inf["basicblock_count"] == 1)
    asm = asm_lines(b, "FUN_6f17ab70")
    d = {ad: t for ad, t in asm}
    check("S2f 描述符行/挂接/mask 三站",
          d.get(0x6F17ABD6) == "MOV dword ptr [ESI], 0x6f9644c0"
          and d.get(0x6F17ABDC) == "CALL 0x6f04f1c0"
          and d.get(0x6F17ABE1) == "MOV dword ptr [ESI + 0x20], EAX"
          and d.get(0x6F17ABE7) == "MOV dword ptr [ESI + 0x24], EAX")
    check("S2g PE 名池三域钉",
          pes(0x6F9644CC, 12).startswith(b"HDATABASE\x00")
          and pes(0x6F96452C, 12).startswith(b"HDBFIELD\x00\x00\x00\x00")
          and pes(0x6F964538, 12).startswith(b"HDBENTRY\x00"))
    row = struct.unpack("<III", pes(0x6F9644C0, 12))
    check("S2h HDATABASE 描述符行三 dword", row == (0x6F17B6C0, 0x6F17CD70, 0x6F0E1CF0),
          " ".join(hex(x) for x in row))
    rr = callers_of(b, "FUN_6f17ab70") or []
    names = sorted(x if isinstance(x, str) else x.get("address") for x in rr)
    check("S2i 初始化体 callers 7 站全 0x6f17 族", len(rr) == 7 and all(x.startswith("0x6f17") for x in names), str(names))

    # ---------- S3 同区五表（ev19-c/d + PE 双通道） ----------
    c = cm(docs["c"])
    TBL = [
        ("IG<SharedVisionData>", "0x6fac302c", "0x6fbae61c", 0x6FA4A968, 0x6FA4A96C,
         b".?AV?$InstanceGenerator@VCSharedVisionData@@@@",
         [0x6F663330, 0x6F65B770, 0x6F656090]),
        ("CSharedVisionData", "0x6fac2fd4", "0x6fbadc4c", 0x6FA4A978, 0x6FA4A97C,
         b".?AVCSharedVisionData@@",
         [0x6F0218C0, 0x6F649FC0, 0x6F056AF0, 0x6F021BB0, 0x6F0562E0, 0x6F056300, 0x6F038EB0,
          0x6F66ACF0, 0x6F0385C0, 0x6F64E020, 0x6F021790, 0x6F038BB0, 0x6F038BA0, 0x6F038610,
          0x6F678B90, 0x6F66F1F0, 0x6F021BC0, 0x6F654D00, 0x6F021CF0, 0x6F021B30, 0x6F039300,
          0x6F038DA0, 0x6F667CF0, 0x6F0385D0, 0x6F021A90, 0x6F0219D0, 0x6F021760, 0x6F021740,
          0x6F0217E0, 0x6F0217C0]),
        ("IG<CUnitRefList>", "0x6fac30d4", "0x6fbae68c", 0x6FA4AA20, 0x6FA4AA24,
         b".?AV?$InstanceGenerator@VCUnitRefList@@@@",
         [0x6F664210, 0x6F65BDD0, 0x6F6564D0]),
        ("TSHashTable<UnitDataNode>", "0x6fac32c4", "0x6fbae6f4", 0x6FA4AE20, 0x6FA4AE24,
         b".?AV?$TSHashTable@UUnitDataNode@@VHASHKEY_4CC@@@@",
         [0x6F66DCC0, 0x6F66DDC0, 0x6F649A50, 0x6F65C230]),
        ("TAllocatorHashTable<UnitDataNode,256>", "0x6fac330c", "0x6fbae730", 0x6FA4AE34, 0x6FA4AE38,
         b".?AV?$TAllocatorHashTable@UUnitDataNode@@VHASHKEY_4CC@@$0EA@@@",
         [0x6F66DCA0, 0x6F66DCE0, 0x6F649950, 0x6F65C230]),
    ]
    for nm, col, ptd, station, head, tdname, want_slots in TBL:
        _, nr = get_cm(c, "read_bytes", {"address": col, "length": 20})
        body = bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", ""))
        sig, off, cd, rptd, rpchd = struct.unpack("<IIIII", body)
        _, nr = get_cm(c, "read_bytes", {"address": ptd, "length": 64})
        tb = bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", ""))
        rname = tb[8:].split(b"\x00")[0]
        _, nr = get_cm(c, "read_bytes", {"address": hex(station), "length": 4})
        pv = struct.unpack("<I", bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", "")))[0]
        hl = 124 if head == 0x6FA4A97C else len(want_slots) * 4  # CSVD job 实读 124B（含边界 dword）
        _, nr = get_cm(c, "read_bytes", {"address": hex(head), "length": hl})
        hb = bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", ""))
        slots = [struct.unpack_from("<I", hb, i * 4)[0] for i in range(len(hb) // 4)]
        pe_slots = [struct.unpack("<I", pes(head + i * 4, 4))[0] for i in range(len(want_slots))]
        td_ok = rname == tdname or (tdname.startswith(rname) and len(rname) == 56)  # REA 64B 窗截尾
        ok = (sig == 0 and off == 0 and cd == 0 and rptd == int(ptd, 16)
              and td_ok and pv == int(col, 16)
              and slots[:len(want_slots)] == want_slots and pe_slots == want_slots)
        check(f"S3 {nm} COL/TD/站/槽 双通道", ok,
              f"{len(slots)}槽 pTD={hex(rptd)}")
    _, nr = get_cm(c, "read_bytes", {"address": "0x6fa4a97c", "length": 124})
    hb = bytes.fromhex((nr or {}).get("bytes_hex", "").replace(" ", ""))
    cs31 = struct.unpack_from("<I", hb, 30 * 4)[0]
    check("S3x CSVD 边界机械钉 第31dword=串首", cs31 == 0x696E5543, hex(cs31))
    pe31 = struct.unpack("<I", pes(0x6FA4A9F4, 4))[0]
    check("S3y CSVD 边界 PE 同钉", pe31 == 0x696E5543, hex(pe31))
    dd = cm(docs["d"])
    found = 0
    total = 0
    uniq = set()
    for r in docs["d"]["results"]:
        if r["call"]["tool"] != "resolve_containing_procedure":
            continue
        total += 1
        n = norm(r)
        proc = (n or {}).get("procedure") if isinstance(n, dict) else None
        if isinstance(proc, dict) and proc.get("name") and not proc.get("thunk"):
            found += 1
            uniq.add(proc["name"])
    check("S3z 43/43 resolve 零未决零 thunk", total == 43 and found == 43 and len(uniq) == 43,
          f"{total}/{found}/{len(uniq)}")

    # ---------- S4 11 宿主体级（ev19-e） ----------
    e = cm(docs["e"])
    HOSTS = [
        ("FUN_6f2c8810", 101, 1),
        ("FUN_6f2c8880", 566, 22),
        ("FUN_6f2c8e90", 463, 16),
        ("FUN_6f2c9100", 95, 5),
        ("FUN_6f2ca410", 190, 8),
        ("FUN_6f2cf640", 383, 23),
        ("FUN_6f2dc8f0", 155, 6),
        ("FUN_6f2dd750", 147, 4),
        ("FUN_6f2de020", 512, 19),
        ("FUN_6f2de550", 152, 8),
        ("FUN_6f2de5f0", 347, 18),
    ]
    for nm, want_b, want_k in HOSTS:
        inf = info_of(e, nm)
        check(f"S4 {nm} {want_b}B/{want_k} 块",
              inf and inf["body"]["total_bytes"] == want_b and inf["basicblock_count"] == want_k)
    pins = {
        "FUN_6f2c8810": [(0x6F2C882E, "PUSH 0x6f950d90"), (0x6F2C8833, "CALL 0x6f0b0450")],
        "FUN_6f2c8880": [(0x6F2C8928, "MOV ECX, 0x6f980cd0"), (0x6F2C897C, "MOV ECX, 0x6f980cf0"),
                          (0x6F2C898E, "MOV ECX, 0x6f980d10"), (0x6F2C891F, "CALL 0x6f120682")],
        "FUN_6f2c8e90": [(0x6F2C8EB4, "CMP dword ptr [ESI + 0x2a0], 0x3"),
                          (0x6F2C8EF7, "JMP dword ptr [EAX*0x4 + 0x6f2c9060]")],
        "FUN_6f2c9100": [(0x6F2C9104, "MOV ECX, dword ptr [ESI + 0x1f8]"),
                          (0x6F2C9140, "CALL 0x6f2ddbd0")],
        "FUN_6f2ca410": [(0x6F2CA433, "MOV ECX, 0x400900e8"), (0x6F2CA459, "CALL 0x6f790960"),
                          (0x6F2CA4AF, "CALL 0x6f790cc0")],
        "FUN_6f2cf640": [(0x6F2CF64F, "JNZ 0x6f2cf66b"), (0x6F2CF65D, "CALL 0x6f09cca0"),
                          (0x6F2CF79D, "CMP EAX, dword ptr [ECX + 0x284]"),
                          (0x6F2CF7B1, "CALL 0x6f09cca0")],
        "FUN_6f2dc8f0": [(0x6F2DC90A, "MOV EDI, dword ptr [EAX + 0x3c8]"),
                          (0x6F2DC97A, "CALL 0x6f2de020")],
        "FUN_6f2dd750": [(0x6F2DD77D, "DEC EAX"), (0x6F2DD7C8, "CALL 0x6f2de5f0"),
                          (0x6F2DD7A8, "MOV ECX, 0x6f981cc4")],
        "FUN_6f2de020": [(0x6F2DE038, "CMP dword ptr [ESI + 0x214], -0x1"),
                          (0x6F2DE11C, "MOV ECX, 0x6f981cfc"), (0x6F2DE14A, "MOV ECX, 0x6f981d18"),
                          (0x6F2DE13A, "CALL 0x6f1205d4"), (0x6F2DE1F9, "CALL 0x6f29d380")],
        "FUN_6f2de550": [(0x6F2DE55A, "MOV ESI, dword ptr [EBX + 0x4a0]"),
                          (0x6F2DE5A1, "CALL 0x6f2c10a0"), (0x6F2DE5AE, "CALL dword ptr [EDI + 0x164]")],
        "FUN_6f2de5f0": [(0x6F2DE639, "LEA ESI, [EDI + 0x204]"), (0x6F2DE6B0, "CALL 0x6f2c1de0"),
                          (0x6F2DE745, "CALL 0x6f2dc8f0")],
    }
    for nm, wants in pins.items():
        asm = asm_lines(e, nm)
        d = {ad: t for ad, t in asm}
        ok = all(d.get(ad) == t for ad, t in wants)
        check(f"S4 {nm} 关键站 {len(wants)} 钉", ok,
              "; ".join(f"{hex(ad)}={d.get(ad)}" for ad, t in wants if d.get(ad) != t)[:120])

    # ---------- S5 串锚 PE 补钉 ----------
    check("S5a 空串锚 0x6f950d90 首字节 NUL", pes(0x6F950D90, 4) == b"\x00\x00\x00\x00")
    check("S5b NETERROR 三键", pes(0x6F980CD0, 8).startswith(b"NETERROR")
          and pes(0x6F980CF0, 8).startswith(b"NETERROR") and pes(0x6F980D10, 8).startswith(b"NETERROR"))
    check("S5c BNET 键", pes(0x6F981CC4, 12).startswith(b"BNET_STD_")
          and pes(0x6F981CFC, 12).startswith(b"BNET_STD_") and pes(0x6F981D18, 12).startswith(b"BNET_STD_"))
    f1 = struct.unpack("<f", struct.pack("<I", 0x400900CC))[0]
    f2 = struct.unpack("<f", struct.pack("<I", 0x400900E8))[0]
    check("S5d float 立即两钉", abs(f1 - 2.1406736373901367) < 1e-6 and abs(f2 - 2.1406803131103516) < 1e-6,
          f"{f1!r}/{f2!r}")

    # ---------- S6 档面现文 ----------
    def doc_contains(rel, token):
        p = os.path.join(ROOT, rel)
        return token.encode("utf-8") in open(p, "rb").read()

    check("S6a e0340 增补十标题在档",
          doc_contains("docs/evidence/e0340.md", "## 增补十（2026-12-12 WSIM-EV19 对局线沿留续取证窗 R274"))
    check("S6b e0250 增补十六标题在档",
          doc_contains("docs/evidence/e0250.md", "## 增补十六（2026-12-12 WSIM-EV19 对局线沿留续取证窗 R274"))
    check("S6c tr-battle R274 前沿行在档",
          doc_contains("docs/tracks/tr-battle.md", "- 已取证（battle R274，2026-12-12，WSIM-EV19"))
    check("S6d 台账 R274 节在档",
          doc_contains(".zcode/plans/battle-parity-ledger.md", "## R274（2026-12-12 WSIM-EV19"))

    # ---------- 摘要 ----------
    head = [
        "WSIM-EV19 对局线沿留续取证窗 R274 静态探针摘要（2026-12-12）",
        f"probe PASS={PASS} FAIL={FAIL}",
        f"Game.dll sha256={sha}",
        "",
    ]
    out = "\n".join(head + LINES) + "\n"
    if mode == "--check":
        cur = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else None
        if cur is not None and cur.decode("utf-8") == out:
            print(f"CHECK OK 双跑同哈希 sha256={hashlib.sha256(out.encode('utf-8')).hexdigest()}")
            print(f"PASS={PASS} FAIL={FAIL}")
            return 0
        print("CHECK MISMATCH 摘要与盘面不一致")
        print(f"PASS={PASS} FAIL={FAIL}")
        return 1
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"WRITE OK sha256={hashlib.sha256(out.encode('utf-8')).hexdigest()}")
    print(f"PASS={PASS} FAIL={FAIL}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
