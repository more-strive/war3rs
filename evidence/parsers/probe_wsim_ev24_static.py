# probe_wsim_ev24_static.py -- WSIM-EV24 对局线沿留续取证窗静态探针（2026-12-13）。
# 断言源＝在库 raw（ev24-a-bigband 72 调用＋ev24-b-callees 15 调用）＋零桥 PE 直读（Game.dll）
#   ＋五带 24 宿主体级面＋EV22 callee 五按需体级面＋五槽站 census。
# 用法：python -I probe_wsim_ev24_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW_A = "out-20261213012858-ev24-a-bigband-mffz.json"
RAW_B = "out-20261213012913-ev24-b-callees-l7jd.json"
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev24-20261213.txt")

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
    # 地址键建 dict（勿按序配对，REA raw 序坑在档）→ {proc: {tool: payload}}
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


HOSTS24 = [
    "FUN_6f0ad240", "FUN_6f0ae8a0", "FUN_6f0aeb40",
    "FUN_6f0b0660", "FUN_6f0b0760", "FUN_6f0b0fc0",
    "FUN_6f295c20", "FUN_6f29b260", "FUN_6f29bdd0", "FUN_6f29be20", "FUN_6f29c180", "FUN_6f29d8c0",
    "FUN_6f34d500", "FUN_6f34da20", "FUN_6f34daa0", "FUN_6f34dae0",
    "FUN_6f350ed0", "FUN_6f3520f0", "FUN_6f356ac0", "FUN_6f357f90", "FUN_6f357fa0",
    "FUN_6f3581b0", "FUN_6f3588d0", "FUN_6f358cb0",
]
CALLEES5 = ["FUN_6f111340", "FUN_6f8a5e90", "FUN_6f0fa7b0", "FUN_6f04e1d0", "FUN_6f04e050"]
ALL29 = HOSTS24 + CALLEES5

# procedure_info body facts（REA raw 单源；len/block 双钉）
BODY_FACTS = {
    "FUN_6f0ad240": (414, 21), "FUN_6f0ae8a0": (64, 1), "FUN_6f0aeb40": (142, 5),
    "FUN_6f0b0660": (242, 12), "FUN_6f0b0760": (7, 1), "FUN_6f0b0fc0": (340, 14),
    "FUN_6f295c20": (595, 33), "FUN_6f29b260": (972, 14), "FUN_6f29bdd0": (76, 7),
    "FUN_6f29be20": (110, 10), "FUN_6f29c180": (208, 11), "FUN_6f29d8c0": (3280, 49),
    "FUN_6f34d500": (848, 35), "FUN_6f34da20": (7, 1), "FUN_6f34daa0": (64, 3),
    "FUN_6f34dae0": (146, 9), "FUN_6f350ed0": (69, 3), "FUN_6f3520f0": (1629, 110),
    "FUN_6f356ac0": (298, 27), "FUN_6f357f90": (15, 1), "FUN_6f357fa0": (15, 1),
    "FUN_6f3581b0": (236, 6), "FUN_6f3588d0": (45, 5), "FUN_6f358cb0": (60, 3),
    "FUN_6f111340": (34, 1), "FUN_6f8a5e90": (164, 10), "FUN_6f0fa7b0": (270, 19),
    "FUN_6f04e1d0": (81, 4), "FUN_6f04e050": (83, 4),
}

# 五槽站 census 期望（offset→出现次数，源自 REA asm 文本机械提取；核读取形站）
STATION_EXPECT = {
    "FUN_6f0ad240": {0x24C: 2},
    "FUN_6f0ae8a0": {0x254: 1, 0x258: 1},
    "FUN_6f0aeb40": {0x254: 1},
    "FUN_6f0b0660": {0x250: 2, 0x254: 2},
    "FUN_6f0b0760": {0x254: 1},
    "FUN_6f0b0fc0": {0x248: 1, 0x250: 1, 0x254: 2, 0x258: 1},
    "FUN_6f295c20": {0x258: 1},
    "FUN_6f29b260": {0x248: 1, 0x24C: 1, 0x250: 1, 0x254: 1, 0x258: 1},
    "FUN_6f29bdd0": {0x258: 1},
    "FUN_6f29be20": {0x258: 1},
    "FUN_6f29c180": {0x248: 2, 0x24C: 3},
    "FUN_6f29d8c0": {0x250: 10, 0x254: 22, 0x258: 20},
    "FUN_6f34d500": {0x254: 1},
    "FUN_6f34da20": {0x254: 1},
    "FUN_6f34daa0": {0x254: 1},
    "FUN_6f34dae0": {0x254: 1},
    "FUN_6f350ed0": {0x254: 3},
    "FUN_6f3520f0": {0x254: 1},
    "FUN_6f356ac0": {0x254: 4},
    "FUN_6f357f90": {0x24C: 1},
    "FUN_6f357fa0": {0x24C: 1},
    "FUN_6f3581b0": {0x254: 1},
    "FUN_6f3588d0": {0x24C: 1},
    "FUN_6f358cb0": {0x24C: 1},
}

def get_asm(by, p):
    nr = by[p]["procedure_assembly"].get("normalized_result")
    return nr if isinstance(nr, str) else (nr or {}).get("assembly", "")


def get_pseudo(by, p):
    nr = by[p]["procedure_pseudo_code"].get("normalized_result")
    return nr if isinstance(nr, str) else (nr or {}).get("pseudocode", "")


# 入口字节/首指令钉（PE 直读 hex＋REA asm 首指令 token；双通道）
ENTRY_PINS = {
    "FUN_6f0aeb40": ("536a40", "PUSH EBX"),
    "FUN_6f0b0760": ("8b8154020000", "MOV EAX, dword ptr [ECX + 0x254]"),
    "FUN_6f34da20": ("8b8154020000", "MOV EAX, dword ptr [ECX + 0x254]"),
    "FUN_6f3588d0": ("33d256", "XOR EDX, EDX"),
}
DEFAULT_ENTRY = ("558bec", "PUSH EBP")


STATION_RE = re.compile(r"\[\w+ \+ 0x(248|24c|250|254|258)\]")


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


def read_cstr(data, va2off, va, cap=64):
    o = va2off(va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    if end < 0:
        end = o + cap
    return data[o:end].decode("ascii", errors="replace")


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

    def rd_dword(va):
        b = rd(va, 4)
        return struct.unpack("<I", b)[0] if b else None

    # S0 raw 结构
    da = load_raw(RAW_A)
    db = load_raw(RAW_B)
    bya, ea = parse_raw(da)
    byb, eb = parse_raw(db)
    check("S0 raw-a calls=72 zero-isError", len(da["results"]) == 72 and ea == 0,
          f"n={len(da['results'])} err={ea}")
    check("S0 raw-b calls=15 zero-isError", len(db["results"]) == 15 and eb == 0,
          f"n={len(db['results'])} err={eb}")
    check("S0 parsed 29 funcs x3 tools", all(
        set(bya.get(p, {})) == {"procedure_assembly", "procedure_pseudo_code", "procedure_info"}
        for p in HOSTS24) and all(
        set(byb.get(p, {})) == {"procedure_assembly", "procedure_pseudo_code", "procedure_info"}
        for p in CALLEES5))

    # S1 body facts（len/block 双钉）
    for p, (ln, blk) in sorted(BODY_FACTS.items()):
        src = bya if p in bya else byb
        info = src[p]["procedure_info"].get("normalized_result") or {}
        check(f"S1 {p} len={ln} blocks={blk}",
              info.get("length") == ln and info.get("basicblock_count") == blk,
              f"got len={info.get('length')} blk={info.get('basicblock_count')}")

    # S2 PE 直读入口字节＋REA asm 首指令 token（双通道二）
    for p in ALL29:
        src2 = bya if p in bya else byb
        info = src2[p]["procedure_info"].get("normalized_result") or {}
        ep = int(info.get("entrypoint"), 16)
        b = rd(ep, 6)
        exp_hex, exp_tok = ENTRY_PINS.get(p, DEFAULT_ENTRY)
        got_hex = b.hex() if b else ""
        first = get_asm(src2, p).split("\n")[0]
        tok = first.split(":", 1)[1].strip() if ":" in first else ""
        check(f"S2 {p} entry {ep:#x} bytes={exp_hex} asm[{exp_tok[:26]}]",
              got_hex.startswith(exp_hex) and tok.startswith(exp_tok),
              f"got={got_hex} tok={tok[:26]}")

    # S3 五槽站 census（offset→次数）
    for p, expect in sorted(STATION_EXPECT.items()):
        src = bya if p in bya else byb
        asm_text = get_asm(src, p)
        got = {}
        for m in STATION_RE.finditer(asm_text):
            off = int(m.group(1), 16)
            got[off] = got.get(off, 0) + 1
        check(f"S3 {p} stations {expect}", got == expect, f"got={got}")

    # S4 PE 直读串（零桥通道二）
    check("S4 str 0x6f95bc90=CListBox.cpp", read_cstr(data, va2off, 0x6F95BC90) == "CListBox.cpp",
          repr(read_cstr(data, va2off, 0x6F95BC90)))
    check("S4 str 0x6f95bdf8=CEditBox.cpp", read_cstr(data, va2off, 0x6F95BDF8) == "CEditBox.cpp",
          repr(read_cstr(data, va2off, 0x6F95BDF8)))
    for va in (0x6F951B14, 0x6F98B880, 0x6F98B894):
        s = read_cstr(data, va2off, va)
        check(f"S4 str {va:#x} literal={s!r}", s is not None and len(s) > 0)

    # S5 跳转表 0x6f29c250（6f29c180 case0..3 目标）
    tbl = [rd_dword(0x6F29C250 + i * 4) for i in range(4)]
    check("S5 jump-table 6f29c180 case0..3",
          tbl == [0x6F29C1A6, 0x6F29C1DC, 0x6F29C1FA, 0x6F29C21A], f"got={[hex(x) for x in tbl]}")

    # S6 6f29d8c0 全局槽 run（REA asm 文本机械提取）
    asm_d = get_asm(bya, "FUN_6f29d8c0")
    gs = sorted(set(int(m, 16) for m in re.findall(r"0x6f97a[0-9a-f]+", asm_d)))
    check("S6 6f29d8c0 globals n=34 min=0x6f97a3d4 max=0x6f97a7d4",
          len(gs) == 34 and gs[0] == 0x6F97A3D4 and gs[-1] == 0x6F97A7D4,
          f"n={len(gs)} min={hex(gs[0]) if gs else None} max={hex(gs[-1]) if gs else None}")
    v0 = rd_dword(0x6F97A3D4)
    check("S6 dword [0x6f97a3d4] readable", v0 is not None, f"v={v0:#x}" if v0 is not None else "")

    # S7 callee 对宽度钉（6f04e1d0=4B/6f04e050=2B 同构）
    for p, w in (("FUN_6f04e1d0", 4), ("FUN_6f04e050", 2)):
        asm_c = get_asm(byb, p)
        check(f"S7 {p} push-0x{w}+cursor-add-0x{w}",
              f"PUSH 0x{w}" in asm_c and f"ADD dword ptr [ESI + 0x10], 0x{w}" in asm_c)
    asm_e = get_asm(byb, "FUN_6f04e1d0")
    asm_f = get_asm(byb, "FUN_6f04e050")
    strip = lambda s: [l.split(":", 1)[1].strip() for l in s.split("\n") if ":" in l]
    body_e = [l for l in strip(asm_e) if not l.startswith(("PUSH EBP", "MOV EBP, ESP"))]
    body_f = [l for l in strip(asm_f) if not l.startswith(("PUSH EBP", "MOV EBP, ESP"))]
    # dword→word 孪生映射（机械七对＝5 语义映射＋2 跳转目标址；其余指令全等）
    TWIN_MAP = {
        "JC 0x6f04e1f0": "JC 0x6f04e070",
        "JBE 0x6f04e207": "JBE 0x6f04e087",
        "PUSH 0x4": "PUSH 0x2",
        "LEA EAX, [ECX + 0x4]": "LEA EAX, [ECX + 0x2]",
        "MOV EAX, dword ptr [EBP + 0x8]": "MOV AX, word ptr [EBP + 0x8]",
        "MOV dword ptr [EDX + ECX*0x1], EAX": "MOV word ptr [EDX + ECX*0x1], AX",
        "ADD dword ptr [ESI + 0x10], 0x4": "ADD dword ptr [ESI + 0x10], 0x2",
    }
    diff = [(a, b) for a, b in zip(body_e, body_f) if a != b]
    same = len(body_e) == len(body_f) and all(TWIN_MAP.get(a) == b for a, b in diff) \
        and len(diff) == 7
    check("S7 6f04e1d0/6f04e050 twin-shape", same,
          f"lines {len(body_e)}/{len(body_f)} diff={len(diff)}")

    # S8 相机链 asm 站序（6f34daa0/6f34dae0）
    for p, seq in (("FUN_6f34daa0", ["CALL 0x6f343250", "CALL 0x6f34da20", "CALL 0x6f346440"]),
                   ("FUN_6f34dae0", ["CALL 0x6f343250", "CALL 0x6f037350", "CALL 0x6f666d50",
                                     "CALL 0x6f34da20", "CALL 0x6f346440"])):
        asm_t = get_asm(bya, p)
        pos = [asm_t.find(s) for s in seq]
        check(f"S8 {p} chain {'>'.join(s[5:] for s in seq)}",
              all(x >= 0 for x in pos) and pos == sorted(pos), f"pos={pos}")
    check("S8 6f34dae0 lga+-tag", "0x2b61676c" in get_asm(bya, "FUN_6f34dae0"))

    # S9 6f29b260 偏好写 id 集＋注册表 flush 尾
    pc = get_pseudo(bya, "FUN_6f29b260")
    ids = sorted(set(int(m, 16) for m in re.findall(r"FUN_6f025a70\(0x([0-9a-f]+)", pc)))
    expect_ids = [0xB, 0xC, 0xE, 0xF, 0x15, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E,
                  0x1F, 0x20, 0x21, 0x27, 0x28, 0x29, 0x2A, 0x2B, 0x2D, 0x2F, 0x3B, 0x3D, 0x3F, 0x4E]
    check("S9 6f29b260 write-ids 27", ids == expect_ids, f"n={len(ids)}")
    check("S9 6f29b260 tail registry-flush 0x50", "FUN_6f025550(0x50)" in pc)

    # S10 6f3520f0 ESC 共臂 case 面＋模态门头
    pt = get_pseudo(bya, "FUN_6f3520f0")
    check("S10 6f3520f0 case0x305 arm 342ef0+3a8360",
          "!= 0x305" in pt and "FUN_6f342ef0()" in pt and "FUN_6f3a8360()" in pt)
    check("S10 6f3520f0 modal-gate head [+0x1b4] vt+0x18",
          "+ 0x1b4" in pt and "+ 0x18)" in pt)
    asm_g = get_asm(bya, "FUN_6f356ac0")
    check("S10 6f356ac0 modal-swap [+0x1b4] vs arg", "[ESI + 0x1b4]" in asm_g and "[EBP + 0x8]" in asm_g)

    # S11 常量 join（EV22 在档）
    c8 = rd_dword(0x6FBB81D4)
    check("S11 [0x6fbb81d4]=0x3FA3FAF7 join EV22", c8 == 0x3FA3FAF7, f"got={c8:#x}" if c8 else "")

    # S12 thunk 对目标（6f357f90/fa0 asm jmp 面）
    for p, tgt in (("FUN_6f357f90", "0x6f3785b0"), ("FUN_6f357fa0", "0x6f3786c0")):
        asm_h = get_asm(bya, p)
        check(f"S12 {p} tail-jmp {tgt}", f"JMP {tgt}" in asm_h)

    body = "\n".join(LINES) + f"\n== {PASS} PASS / {FAIL} FAIL ==\n"
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print(f"wrote {SUMMARY} sha256={digest}")
    else:
        old = open(SUMMARY, encoding="utf-8").read()
        same = old == body
        print(f"check {'OK' if same else 'MISMATCH'} sha256={digest}")
        if not same:
            print(body)
    print(body.split("\n")[-2])
    return 0 if FAIL == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
