# probe_wsim_ev21_static.py -- WSIM-EV21 对局线沿留续取证窗静态探针（2026-12-13）。
# 断言源＝在库 raw（ev21-a-worldrun）＋零桥 PE 直读（Game.dll）＋18 函数体级面＋19 宿主带 census。
# 用法：python -I probe_wsim_ev21_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = "out-20261212164340-ev21-a-worldrun-7abl.json"
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev21-20261213.txt")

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


def norm(payload):
    # payload = content[].text 已 JSON 解析体；normalized_result 提取（在库解析形态）
    if isinstance(payload, dict):
        nr = payload.get("normalized_result", payload)
        if isinstance(nr, str):
            try:
                return json.loads(nr)
            except Exception:
                return nr
        return nr
    return payload


def load_raw():
    p = os.path.join(ROOT, "evidence", "raw", RAW)
    return json.load(open(p, encoding="utf-8"))


ORDER = [
    "FUN_6f1072b0", "FUN_6f107730", "FUN_6f107740", "FUN_6f107dc0", "FUN_6f107f80",
    "FUN_6f108290", "FUN_6f1086b0", "FUN_6f108750", "FUN_6f108ea0", "FUN_6f1092e0",
    "FUN_6f1093d0", "FUN_6f109490", "FUN_6f1094a0", "FUN_6f109ab0", "FUN_6f109b70",
    "FUN_6f109d20", "FUN_6f109d30", "FUN_6f124d40",
]

# 19 宿主（direct181 清单 0x6f10*/0x6f12* 子集；0x6f109830 引用即闭不投 job）
HOSTS19 = ORDER[:] + ["FUN_6f109830"]
CENSUS_PIN = {"0x6f10": 18, "0x6f12": 1}  # e0340.md 增补八① census 钉值

# PE 直读钉值
TD_ANCHORS = {
    0x6FB7F744: ".?AUMDLALPHAKEYFRAME@@",
    0x6FB7F8F0: ".?AUMDLFLOATPROPKEYFRAME@@",
    0x6FB7F850: ".?AUMDLSCALEKEYFRAME@@",
    0x6FB7F830: ".?AUMDLROTKEYFRAME@@",
    0x6FB7F810: ".?AUMDLTRANSKEYFRAME@@",
}
BLOB_16B = "616d625e616d625e0000000000000000"  # 0x6f961260 = ('amb^')^2,0,0
STATIC_DW = {
    0x6FBC5FB8: 1028078905,
    0x6FBC5FBC: 1515520,
    0x6FBC5FC0: 168,
    0x6FBC5FC4: 812068938,
    0x6FBC5FC8: 832319759,
    0x6FBC5FCC: 848900537,
}
STATIC_16 = {
    0x6FBB81D8: "3ff581f16236083d000000005003d93f",
}

# asm 站锚（fn -> [asm 行子串]）
ASM_ANCHORS = {
    "FUN_6f1072b0": [
        "0x6f1072d1: CALL 0x6f107dc0",
        "0x6f1073b8: MOV dword ptr [EBP + -0x30], 0x5e706d61",
        "0x6f1073bf: MOV dword ptr [EBP + -0x2c], 0x5e706d61",
        "0x6f107431: MOVDQU xmmword ptr [EBP + 0xffffff4c], XMM0",
        "0x6f107575: CALL 0x6f0fb740",
        "0x6f107585: CALL 0x6f0fb740",
        "0x6f107598: CALL 0x6f0fb350",
        "0x6f1075cb: LEA ECX, [EBX + 0x248]",
        "0x6f1075d1: CALL 0x6f0fb350",
        "0x6f1075e2: MOV EAX, [0x6fbc5fb8]",
        "0x6f1075f4: MOV EDX, 0x6fbb81d8",
        "0x6f1075ec: MOV dword ptr [ESI + 0x64], EAX",
        "0x6f1076b8: CALL 0x6f0fb410",
        "0x6f1076c7: CALL 0x6f0fb3e0",
        "0x6f1076da: MOV dword ptr [ECX + 0x1c], EAX",
        "0x6f107718: MOV dword ptr [ECX + 0x28], EAX",
        "0x6f107721: CALL 0x6f771125",
        "0x6f107729: RET 0x8",
    ],
    "FUN_6f107730": [
        "0x6f107730: MOV EAX, dword ptr [ECX + 0x250]",
        "0x6f107736: RET",
    ],
    "FUN_6f107740": [
        "0x6f107740: MOV EAX, dword ptr [ECX + 0x24c]",
        "0x6f107746: RET",
    ],
    "FUN_6f107dc0": [
        "0x6f107dc4: MOV ECX, dword ptr [ESI + 0x24c]",
        "0x6f107dd2: CALL dword ptr [EAX + 0x10]",
        "0x6f107dd5: MOV dword ptr [ESI + 0x24c], 0x0",
        "0x6f107df0: MOV dword ptr [ESI + 0x250], 0x0",
        "0x6f107e0b: MOV dword ptr [ESI + 0x234], 0x0",
        "0x6f107e26: MOV dword ptr [ESI + 0x238], 0x0",
        "0x6f107e36: MOV EDI, 0x4",
        "0x6f107e4d: MOV dword ptr [ESI], 0x0",
    ],
    "FUN_6f107f80": [
        "0x6f107f83: MOV EAX, dword ptr [ECX + 0x254]",
        "0x6f107f8b: JZ 0x6f107f98",
        "0x6f107f93: MOV ECX, dword ptr [EBP + 0x8]",
        "0x6f107f96: CALL EAX",
        "0x6f107f99: RET 0xc",
    ],
    "FUN_6f108290": [
        "0x6f108293: MOV EAX, dword ptr [ECX + 0x258]",
        "0x6f1082a0: MOV ECX, dword ptr [EBP + 0x8]",
        "0x6f1082a3: CALL EAX",
        "0x6f1082a6: RET 0x8",
        "0x6f1082a9: XOR EAX, EAX",
    ],
    "FUN_6f1086b0": [
        "0x6f1086c1: MOV EAX, dword ptr [EBX + 0x24c]",
        "0x6f1086d0: MOV ESI, dword ptr [EAX + 0x1c]",
        "0x6f1086d5: CMP dword ptr [ESI + 0x60], EDI",
        "0x6f1086d8: CMOVL EDI, dword ptr [ESI + 0x60]",
        "0x6f10870a: PUSH dword ptr [EBX + 0x23c]",
        "0x6f10871f: CALL 0x6f108780",
        "0x6f108724: MOV EBX, 0x3",
        "0x6f10873c: CALL 0x6f109bc0",
        "0x6f10874d: RET 0x8",
    ],
    "FUN_6f108750": [
        "0x6f108760: MOV EAX, dword ptr [ESI + 0x24c]",
        "0x6f108766: MOV ECX, dword ptr [EAX + 0x1c]",
        "0x6f108769: CALL 0x6f041c60",
        "0x6f108774: CALL 0x6f1086b0",
        "0x6f10877d: RET 0x8",
    ],
    "FUN_6f108ea0": [
        "0x6f108eae: MOV EDX, dword ptr [EBX + 0x234]",
        "0x6f108eb7: CALL 0x6f1a7930",
        "0x6f108ed4: MOV ESI, 0x4",
        "0x6f108ee4: CALL 0x6f1a7930",
        "0x6f108ef8: CALL 0x6f0fa720",
        "0x6f108f0f: CALL 0x6f0f9d80",
        "0x6f108f29: CALL 0x6f10f870",
        "0x6f108f39: MOV EDX, dword ptr [ESI + 0x24c]",
        "0x6f108f44: MOV EDX, dword ptr [ESI + 0x250]",
        "0x6f108f57: RET 0x4",
    ],
    "FUN_6f1092e0": [
        "0x6f1092e3: MOV EAX, dword ptr [ECX + 0x254]",
        "0x6f1092ec: MOV dword ptr [ECX + 0x254], EDX",
        "0x6f1092f3: RET 0x4",
    ],
    "FUN_6f1093d0": [
        "0x6f1093d3: MOV EAX, dword ptr [ECX + 0x258]",
        "0x6f1093dc: MOV dword ptr [ECX + 0x258], EDX",
        "0x6f1093e3: RET 0x4",
    ],
    "FUN_6f109490": [
        "0x6f109493: MOV ECX, dword ptr [ECX + 0x250]",
        "0x6f10949a: JMP 0x6f1112c0",
    ],
    "FUN_6f109d20": [
        "0x6f109d23: MOV ECX, dword ptr [ECX + 0x250]",
        "0x6f109d2a: JMP 0x6f111950",
    ],
    "FUN_6f1094a0": [
        "0x6f1094b1: MOV EAX, dword ptr [EBX + 0x250]",
        "0x6f1094ba: MOV EAX, dword ptr [EAX + 0x1c]",
        "0x6f1094bd: MOV EAX, dword ptr [EAX + 0x68]",
        "0x6f1094c7: CALL 0x6f0527e0",
        "0x6f1094e3: MOV ECX, dword ptr [EBX + 0x250]",
        "0x6f1094f3: CALL 0x6f1112f0",
        "0x6f1094fe: RET 0x8",
    ],
    "FUN_6f109ab0": [
        "0x6f109ac0: MOV EAX, dword ptr [EDX + 0x24c]",
        "0x6f109ad1: MOVDQU XMM0, xmmword ptr [EBX + 0x54]",
        "0x6f109ae0: CMP dword ptr [EBX + 0x60], EDI",
        "0x6f109b13: MOVDQU XMM0, xmmword ptr [EAX]",
        "0x6f109b40: PUSH dword ptr [ESI]",
        "0x6f109b46: CALL 0x6f1096d0",
        "0x6f109b4b: MOV EBX, 0x3",
        "0x6f109b5c: CALL 0x6f109bc0",
        "0x6f109b6d: RET 0x8",
    ],
    "FUN_6f109b70": [
        "0x6f109b7e: JNZ 0x6f109b90",
        "0x6f109b84: CALL 0x6f109ab0",
        "0x6f109b9e: CALL 0x6f041c60",
        "0x6f109bac: CALL 0x6f109ab0",
        "0x6f109bb5: RET 0x8",
    ],
    "FUN_6f109d30": [
        "0x6f109d36: MOV ECX, dword ptr [ECX + 0x250]",
        "0x6f109d44: MOV EAX, dword ptr [EAX + 0x64]",
        "0x6f109d4e: CALL 0x6f111a70",
        "0x6f109d5f: CALL 0x6f0527e0",
        "0x6f109d79: MOV dword ptr [EAX], ECX",
        "0x6f109d85: RET 0x8",
    ],
    "FUN_6f124d40": [
        "0x6f124d43: MOV EAX, dword ptr [ESI + 0x258]",
        "0x6f124d51: PUSH 0x6fb7f744",
        "0x6f124d57: CALL 0x6f1205ce",
        "0x6f124d6a: PUSH 0x6fb7f8f0",
        "0x6f124e00: PUSH 0x6fb7f850",
        "0x6f124e16: PUSH 0x6fb7f830",
        "0x6f124e2d: PUSH 0x6fb7f810",
    ],
}

# 体级 extent 钉（fn -> (length, span)）
EXTENTS = {
    "FUN_6f1072b0": (1148, 1148),
    "FUN_6f107730": (7, 7),
    "FUN_6f107740": (7, 7),
    "FUN_6f107dc0": (153, 156),
    "FUN_6f107f80": (28, 28),
    "FUN_6f108290": (31, 31),
    "FUN_6f1086b0": (160, 160),
    "FUN_6f108750": (48, 48),
    "FUN_6f108ea0": (186, 186),
    "FUN_6f1092e0": (22, 22),
    "FUN_6f1093d0": (22, 22),
    "FUN_6f109490": (15, 15),
    "FUN_6f1094a0": (97, 97),
    "FUN_6f109ab0": (192, 192),
    "FUN_6f109b70": (72, 72),
    "FUN_6f109d20": (15, 15),
    "FUN_6f109d30": (88, 88),
    "FUN_6f124d40": (249, 249),
}


_game_data_cache = None
_sections = None


def game_data():
    global _game_data_cache
    if _game_data_cache is None:
        with open(GAME, "rb") as f:
            _game_data_cache = f.read()
    return _game_data_cache


def sections():
    global _sections
    if _sections is None:
        d = game_data()
        pe = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, pe + 6)[0]
        opt = struct.unpack_from("<H", d, pe + 20)[0]
        base = pe + 24 + opt
        secs = []
        for i in range(nsec):
            off = base + i * 40
            name = d[off:off + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, rptr = struct.unpack_from("<IIII", d, off + 8)
            secs.append((name, va, max(vsize, rsize), rptr))
        _sections = secs
    return _sections


IMAGE_BASE = 0x6F000000


def va_to_off(va):
    rva = va - IMAGE_BASE
    for _, vaddr, vsize, rptr in sections():
        if vaddr <= rva < vaddr + vsize:
            return rptr + (rva - vaddr)
    return None


def read_va(va, n):
    off = va_to_off(va)
    if off is None:
        return None
    return game_data()[off:off + n]


def main():
    raw = load_raw()
    results = raw.get("results", [])
    by_fn = {}
    order_ok = True
    for i, r in enumerate(results):
        call = r.get("call", {})
        tool = call.get("tool")
        proc = (call.get("args") or {}).get("procedure")
        if proc != ORDER[i // 3]:
            order_ok = False
        if (r.get("result") or {}).get("isError"):
            check("S0 no-isError @%d" % i, False, json.dumps(r)[:120])
            continue
        payload = None
        for c in (r.get("result") or {}).get("content", []):
            if c.get("type") == "text":
                payload = json.loads(c["text"])
                break
        if payload is not None:
            by_fn.setdefault(proc, {})[tool] = norm(payload)

    # S0: raw shape
    check("S0 raw calls=54 zero-isError", len(results) == 54 and order_ok,
          "calls=%d order_ok=%s" % (len(results), order_ok))
    check("S0 parsed 18 fns x3 tools",
          len(by_fn) == 18 and all(len(v) == 3 for v in by_fn.values()),
          "fns=%d" % len(by_fn))

    # S1: extent double-channel (entry + length + span)
    for fn, (ln, span) in sorted(EXTENTS.items()):
        info = by_fn.get(fn, {}).get("procedure_info")
        ok = (info is not None
              and info.get("entrypoint") == "0x" + fn[4:]
              and info.get("length") == ln
              and info.get("body", {}).get("span_bytes") == span)
        check("S1 extent %s len=%d span=%d" % (fn, ln, span), bool(ok),
              "" if ok else str(info)[:100])
    info_dc = by_fn.get("FUN_6f107dc0", {}).get("procedure_info")
    check("S1 6f107dc0 non-contiguous 2 ranges",
          info_dc is not None and info_dc.get("body", {}).get("non_contiguous") is True
          and len(info_dc.get("body", {}).get("ranges", [])) == 2,
          "")

    # S2: asm station anchors
    n_anchors = 0
    for fn, anchors in sorted(ASM_ANCHORS.items()):
        asm = by_fn.get(fn, {}).get("procedure_assembly") or ""
        if isinstance(asm, dict):
            asm = json.dumps(asm)
        miss = [a for a in anchors if a not in asm]
        n_anchors += len(anchors)
        check("S2 asm %s %d anchors" % (fn, len(anchors)), not miss,
              "miss=" + ";".join(miss[:2]))

    # S3: zero-bridge PE 直读
    for va, want in sorted(TD_ANCHORS.items()):
        b = read_va(va, len(want) + 1)
        got = b[:-1].decode("ascii", "replace") if b else None
        check("S3 TD @0x%x = %s" % (va, want), got == want, str(got))
    blob = read_va(0x6F961260, 16)
    check("S3 blob 0x6f961260 = ('amb^')^2,0,0", blob is not None and blob.hex() == BLOB_16B,
          blob.hex() if blob else None)
    check("S3 fourCC 'amp^' = 0x5e706d61", struct.pack("<I", 0x5E706D61) == b"amp^", "")
    check("S3 fourCC 'amb^' = 0x5e626d61", struct.pack("<I", 0x5E626D61) == b"amb^", "")
    for va, want in sorted(STATIC_DW.items()):
        b = read_va(va, 4)
        got = struct.unpack("<I", b)[0] if b and len(b) == 4 else None
        check("S3 static dword @0x%x" % va, got == want, str(got))
    for va, want in sorted(STATIC_16.items()):
        b = read_va(va, 16)
        check("S3 static 16B @0x%x" % va, b is not None and b.hex() == want,
              b.hex() if b else None)
    # tail jumps (E9 rel32 recompute)
    for va, want in ((0x6F109490, 0x6F1112C0), (0x6F109D20, 0x6F111950)):
        b = read_va(va + 10, 5)
        if b and b[0] == 0xE9:
            tgt = va + 10 + 5 + struct.unpack("<i", b[1:5])[0]
            check("S3 tail jump 0x%x -> 0x%x" % (va, want), tgt == want, hex(tgt))
        else:
            check("S3 tail jump 0x%x -> 0x%x" % (va, want), False, "no E9")
    # body-end bytes
    b = read_va(0x6F107729, 3)
    check("S3 6f1072b0 body-end RET 0x8", b == b"\xc2\x08\x00", b.hex() if b else None)
    b = read_va(0x6F107E5B, 1)
    check("S3 6f107dc0 body-end RET", b == b"\xc3", b.hex() if b else None)

    # S4: 19-host census assert (e0340 增补八① pin)
    bands = {}
    for h in HOSTS19:
        key = "0x" + h[4:8]
        bands[key] = bands.get(key, 0) + 1
    check("S4 census {0x6f10:18,0x6f12:1}", bands == CENSUS_PIN, str(bands))
    check("S4 hosts total 19", len(HOSTS19) == 19, str(len(HOSTS19)))
    check("S4 6f109830 reference-closed (e0231 ws19a, no job call)",
          "FUN_6f109830" not in by_fn, "in-doc pin e0231.md:1953")

    # S5: Game.dll digest evidence line
    dig = hashlib.sha256(game_data()).hexdigest()
    check("S5 Game.dll sha256 pinned",
          dig == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", dig[:16])

    text = "WSIM-EV21 static probe (%d PASS / %d FAIL)\n" % (PASS, FAIL) + "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("summary written", SUMMARY, "sha256", hashlib.sha256(text.encode()).hexdigest())
    else:
        if os.path.exists(SUMMARY):
            disk = open(SUMMARY, encoding="utf-8").read()
            print("check:", "IDENTICAL" if disk == text else "MISMATCH")
        print(text[-400:] if len(text) > 400 else text)
    print("PASS=%d FAIL=%d sha256=%s" % (PASS, FAIL, hashlib.sha256(text.encode()).hexdigest()))


if __name__ == "__main__":
    main()
