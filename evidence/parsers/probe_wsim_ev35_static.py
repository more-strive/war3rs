#!/usr/bin/env python3
"""WSIM-EV35 (R333) static zero-bridge + REA raw cross-verification probe.

Covers WSIM-W30 (R327) handoff continued via WSIM-EV34 (R328) leave-list items:
FUN_6f6cc910 text->id linear mapper (74-entry 12B table), FUN_6f6cde00 float
field read combo (type gate {1,2,0x25}; record vt+0xc path with [+0x1cc]
save/zero/restore; no-record path 4CC-string section + canonical key + slot
through FUN_6f6cdf00 -> FUN_6f18b030/FUN_6f701dd0), FUN_6f6de450 slot fallback
(key vt+0x18 wrapper), FUN_6f18aff0/FUN_6f701fb0 shape pins, and the seven
0x6f70xxxx lazy-singleton record-DB getters {DAT slot, ctor, WEUtilities.cpp
line, alloc size} with RTTI class-name resolution through ctor vftables.
Read-only against testdata/WarcraftIIIFrozenThrone/Game.dll and evidence/raw/*.json.
"""
import argparse
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.abspath(".local/pylib"))
import capstone

DLL_PATH = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/wsim-ev35-20261214.txt"

RAW_FILES = {
    "a": "evidence/raw/out-20261214081852-ev35b-a-cc-map-combo-fallback-i5tp.json",
    "b": "evidence/raw/out-20261214081901-ev35b-b-record-db-getters-ztfw.json",
    "c": "evidence/raw/out-20261214082212-ev35b-c-combo-callees-ibb7.json",
}

# (tag, getter, DAT slot, ctor, alloc size, WEUtilities.cpp line)
GETTERS = [
    ("g1", 0x6F706020, 0x6Fbed470, 0x6F6C0380, 0x1F0, 0xD5B),
    ("g2", 0x6F704510, 0x6Fbed47C, 0x6F6BFAE0, 0x1F0, 0xD5E),
    ("g3", 0x6F7004D0, 0x6Fbed494, 0x6F6BF400, 0x1F0, 0xD64),
    ("g4", 0x6F700B90, 0x6Fbed498, 0x6F6BF500, 0x1F0, 0xD65),
    ("g5", 0x6F702730, 0x6Fbed478, 0x6F6BF810, 0x200, 0xD5D),
    ("g6", 0x6F702AC0, 0x6Fbed474, 0x6F6BF8F0, 0x210, 0xD5C),
    ("g7", 0x6F7061B0, 0x6Fbed49C, 0x6F6C04E0, 0x1F0, 0xD66),
]
KNOWN_RTTI = {
    0x6F6BF500: ".?AVCBuffDB@@",
    0x6F6BF810: ".?AVCDestructableDB@@",
    0x6F6BF8F0: ".?AVCDoodadDB@@",
}
SRC_STR_VA = 0x6FA57448
SRC_STR = (
    "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/WEUtilities.cpp"
)
MAP_TABLE_LO = 0x6FA51248
MAP_TABLE_HI = 0x6FA515C0
MAP_STRIDE = 0xC


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        num_sec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\x00").decode("ascii", "replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, rptr, rsize))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def va_to_off(self, va):
        for _, sv, vs, rp, rs in self.secs:
            if sv <= va < sv + max(vs, rs):
                off = rp + (va - sv)
                if off < rp + rs:
                    return off
        return None

    def read(self, va, n):
        off = self.va_to_off(va)
        assert off is not None, f"unmapped VA {hex(va)}"
        return self.data[off : off + n]

    def dword(self, va):
        return struct.unpack_from("<I", self.read(va, 4), 0)[0]

    def dword_file_image(self, va):
        # .data virtual-tail (BSS) slots have no raw backing: file image reads as 0
        # (E-0269/EV33 precedent: 文件像 0＝.data 虚尾).
        if self.va_to_off(va) is None:
            return 0
        return self.dword(va)

    def disasm(self, va, n):
        return list(self.md.disasm(self.read(va, n), va))

    def cstr(self, va, maxn=64):
        b = self.read(va, maxn)
        return b.split(b"\x00")[0].decode("ascii", "replace")

    def e8_target(self, site):
        b = self.read(site, 5)
        assert b[0] == 0xE8, f"not E8 at {hex(site)}"
        rel = struct.unpack_from("<i", b, 1)[0]
        return site + 5 + rel

    def e8_census(self, target):
        lo, hi = self.text[1], self.text[1] + self.text[2]
        data = self.data[self.text[3] : self.text[3] + self.text[4]]
        hits = []
        base = self.text[1] - self.text[3]
        start = 0
        while True:
            i = data.find(b"\xE8", start)
            if i < 0:
                break
            start = i + 1
            if i + 5 > len(data):
                continue
            rel = struct.unpack_from("<i", data, i + 1)[0]
            site = i + self.text[3] + base
            va = site + 5 + rel
            if va == target and lo <= site < hi:
                hits.append(site)
        return hits


def rel32_bytes(site, target):
    return struct.pack("<i", target - site - 5)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    pe = PE(DLL_PATH)
    lines = []
    passed = failed = 0

    def ok(cond, label):
        nonlocal passed, failed
        mark = "PASS" if cond else "FAIL"
        if cond:
            passed += 1
        else:
            failed += 1
        lines.append(f"[{mark}] {label}")

    ok(pe.sha256 == EXPECTED_DLL_SHA256, f"P1 dll sha256 {pe.sha256[:16]}...")

    # P2 raw files parse + zero isError
    raws = {}
    for tag, path in RAW_FILES.items():
        d = json.load(open(path, encoding="utf-8"))
        raws[tag] = d
        errs = [r for r in d["results"] if r.get("result", {}).get("isError")]
        ok(len(d["results"]) in (16, 21, 8) and not errs, f"P2 raw {tag} n={len(d['results'])} isError=0")

    def nr(tag, i):
        return raws[tag]["results"][i]["result"]["structuredContent"]["normalized_result"]

    # P3 raw body-range cross-verification (info.length vs ranges span)
    cross = [
        ("a", 0, 0x6F6CC910, 58),
        ("a", 4, 0x6F6CDE00, 241),
        ("a", 8, 0x6F6DE450, 17),
        ("a", 12, 0x6F18AFF0, 52),
        ("a", 14, 0x6F701FB0, 41),
        ("c", 0, 0x6F6C8D00, 31),
        ("c", 4, 0x6F6CDF00, 65),
    ] + [("b", k * 3, g[1], 133) for k, g in enumerate(GETTERS)]
    bad = []
    for tag, idx, entry, length in cross:
        info = nr(tag, idx)
        rng = info["body"]["ranges"][0]
        # ranges end = inclusive last byte address (EV34 convention: end = entry+len-1)
        if int(rng["start"], 16) != entry or int(rng["end"], 16) != entry + length - 1:
            bad.append((tag, idx, hex(entry)))
    ok(not bad, f"P3 raw body ranges match ({len(cross)} fns)" + (f" bad={bad}" if bad else ""))

    # P4 FUN_6f6cc910 byte pins
    ok(pe.read(0x6F6CC910, 5) == bytes.fromhex("5356578BD9"), "P4a 6f6cc910 prologue PUSH EBX/ESI/EDI + MOV EBX,ECX")
    ok(pe.read(0x6F6CC917, 5) == b"\xBE" + struct.pack("<I", MAP_TABLE_LO), "P4b table base ESI=0x6fa51248")
    ok((MAP_TABLE_HI - MAP_TABLE_LO) % MAP_STRIDE == 0 and (MAP_TABLE_HI - MAP_TABLE_LO) // MAP_STRIDE == 74,
        "P4c table span 0x378/12 = 74 entries")
    ok(pe.e8_target(0x6F6CC928) == 0x6F12070C, "P4d compare call -> 0x6f12070c")
    ok(pe.read(0x6F6CC93F, 3) == bytes.fromhex("83C8FF"), "P4e not-found OR EAX,-1")
    ok(pe.read(0x6F6CC931, 3) == bytes.fromhex("83C60C"), "P4f stride ADD ESI,0xc")

    # P5 74-entry name-table census (entry+0 name ptr, entry+4 valid flag, entry+8 aux)
    names = []
    flags_nonzero = 0
    for i in range(74):
        base = MAP_TABLE_LO + i * MAP_STRIDE
        p = pe.dword(base)
        f = pe.dword(base + 4)
        if f:
            flags_nonzero += 1
        names.append(pe.cstr(p) if p else None)
    named = [n for n in names if n]
    ok(len(names) == 74 and len(named) >= 70, f"P5a census 74 entries, {len(named)} named, flags_nonzero={flags_nonzero}")
    ok(names[0] is not None and len(names[0]) > 0, f"P5b first entry name = {names[0]!r}")
    for i, n in enumerate(names):
        lines.append(f"  P5 entry[{i:02d}] name={n!r} flag={pe.dword(MAP_TABLE_LO + i * MAP_STRIDE + 4):#x}"
                     f" aux={pe.dword(MAP_TABLE_LO + i * MAP_STRIDE + 8):#x}")

    # P6 FUN_6f6cde00 byte pins
    ok(pe.read(0x6F6CDE03, 6) == bytes.fromhex("81EC0C040000"), "P6a SUB ESP,0x40c")
    ok(pe.read(0x6F6CDE09, 5) == b"\xA1" + struct.pack("<I", 0x6FB6A774), "P6b cookie DAT_6fb6a774 (MOV EAX,moffs)")
    ok(pe.read(0x6F6CDE29, 3) == bytes.fromhex("83F801") and pe.read(0x6F6CDE2E, 3) == bytes.fromhex("83F802")
        and pe.read(0x6F6CDE33, 3) == bytes.fromhex("83F825"), "P6c type gate CMP {1,2,0x25}")
    ok(pe.read(0x6F6CDE38, 2) == bytes.fromhex("D9EE"), "P6d reject path FLDZ")
    t = {0x6F6CDE1D: 0x6F6E6090, 0x6F6CDE24: 0x6F6C62F0, 0x6F6CDE5D: 0x6F6CDB70,
         0x6F6CDE75: 0x6F6CAE10, 0x6F6CDE83: 0x6F6C8D00, 0x6F6CDE8B: 0x6F6DE410,
         0x6F6CDEA6: 0x6F6CDF00}
    tbad = [hex(s) for s, tgt in t.items() if pe.e8_target(s) != tgt]
    ok(not tbad, "P6e seven call targets" + (f" bad={tbad}" if tbad else ""))
    ok(pe.read(0x6F6CDECD, 5) == bytes.fromhex("8B400C") + bytes.fromhex("FFD0"), "P6f record vt+0xc indirect call")
    ok(pe.read(0x6F6CDEB8, 6) == b"\x8B\xB7" + struct.pack("<I", 0x1CC)
        and pe.read(0x6F6CDEBF, 10) == b"\xC7\x87" + struct.pack("<I", 0x1CC) + b"\x00\x00\x00\x00"
        and pe.read(0x6F6CDED2, 6) == b"\x89\xB7" + struct.pack("<I", 0x1CC),
        "P6g rec[+0x1cc] save/zero/restore")
    ok(pe.read(0x6F6CDE49, 3) == bytes.fromhex("C20400") and pe.read(0x6F6CDEEE, 3) == bytes.fromhex("C20400"),
        "P6h RET 4 x2")

    # P7 FUN_6f6de450 pins + caller census
    ok(pe.read(0x6F6DE450, 17) == bytes.fromhex("558BEC") + bytes.fromhex("8B01")
        + bytes.fromhex("6A02") + bytes.fromhex("FF7508") + bytes.fromhex("FF5018") + b"\x5D" + bytes.fromhex("C20400"),
        "P7a 6f6de450 exact 17B body")
    hits = pe.e8_census(0x6F6DE450)
    ok(len(hits) == 1 and 0x6F6DE410 <= hits[0] < 0x6F6DE44D, f"P7b E8 census target=1 site={[hex(h) for h in hits]}")

    # P8 FUN_6f18aff0 pins
    ok(pe.read(0x6F18AFFD, 6) == b"\xC7\x06" + b"\x00\x00\x00\x00", "P8a out preset *ESI=0")
    ok(pe.read(0x6F18B00E, 3) == bytes.fromhex("C20C00") and pe.read(0x6F18B021, 3) == bytes.fromhex("C20C00"),
        "P8b RET 0xC x2")
    txt = "".join(f"{ins.mnemonic} {ins.op_str}; " for ins in pe.disasm(0x6F18AFF0, 52))
    ok("edx" not in txt, "P8c EDX dead in 6f18aff0 body")

    # P9 FUN_6f701fb0 pins
    ok(pe.read(0x6F701FC5, 6) == b"\x8B\x0D" + struct.pack("<I", 0x6FBED44C), "P9a doc manager [0x6fbed44c]")
    ok(pe.e8_target(0x6F701FCB) == 0x6F18AFF0, "P9b tail call -> 6f18aff0")
    ok(pe.read(0x6F701FD6, 3) == bytes.fromhex("C20400"), "P9c RET 4")
    ok(pe.dword_file_image(0x6FBED44C) == 0, f"P9d file-image doc ptr = 0 (runtime slot, got {pe.dword_file_image(0x6FBED44C):#x})")

    # P10 seven getters uniform shape + ctor call + line/size/src pins
    # push order: eax(cookie slot) -> line -> src -> size; imm offsets g+0x30/+0x35/+0x3A
    for tag, g, dat, ctor, size, line in GETTERS:
        ok(pe.dword_file_image(dat) == 0, f"P10{tag} DAT {dat:#x} file-image 0")
        ok(pe.e8_target(g + 0x56) == ctor, f"P10{tag} ctor call -> {ctor:#x}")
        ok(struct.unpack_from("<I", pe.read(g + 0x30, 4), 0)[0] == line
            and pe.dword(g + 0x35) == SRC_STR_VA
            and struct.unpack_from("<I", pe.read(g + 0x3A, 4), 0)[0] == size
            and pe.e8_target(g + 0x3E) == 0x6F120628,
            f"P10{tag} line={line:#x} src@{SRC_STR_VA:#x} size={size:#x} call 0x6f120628")
    ok(pe.cstr(SRC_STR_VA, 96) == SRC_STR, "P10 src string = WEUtilities.cpp build path")

    # P11 RTTI class names via ctor vftable -> COL -> TypeDescriptor+8
    # SEH-style ctors copy ECX into EDI early; the vftable store is the first
    # `mov dword ptr [reg], 0x6f...` after prologue.
    rtti = {}
    for tag, g, dat, ctor, size, line in GETTERS:
        vt = None
        for ins in pe.disasm(ctor, 0x90):
            if (
                ins.mnemonic == "mov"
                and ins.op_str.startswith("dword ptr [e")
                and "], 0x6f" in ins.op_str
            ):
                vt = int(ins.op_str.rsplit(",", 1)[1].strip(), 16)
                break
        if vt is None:
            ok(False, f"P11{tag} ctor {ctor:#x} vftable store not found")
            continue
        col = pe.dword(vt - 4)
        td = pe.dword(col + 12)
        name = pe.cstr(td + 8, 48)
        rtti[ctor] = name
        ok(name.startswith(".?AV"), f"P11{tag} ctor {ctor:#x} vt={vt:#x} rtti={name}")
    for ctor, expect in KNOWN_RTTI.items():
        ok(rtti.get(ctor) == expect, f"P11 known rtti {ctor:#x} == {expect}")
    lines.append("  P11 rtti map: " + json.dumps({hex(k): v for k, v in sorted(rtti.items())}))

    # P12 informational: 6f12070c head classify; 6f6c8d00 exact body; 6f6cdf00 pins
    head = pe.read(0x6F12070C, 6)
    lines.append(f"  P12 0x6f12070c head bytes {head.hex()} (thunk classify)")
    ok(pe.read(0x6F6C8D00, 31) == bytes.fromhex("8BC1") + bytes.fromhex("880A")
        + bytes.fromhex("C1E818") + bytes.fromhex("884203") + bytes.fromhex("8BC1")
        + bytes.fromhex("C1E810") + bytes.fromhex("884202") + bytes.fromhex("8BC1")
        + bytes.fromhex("C1E808") + bytes.fromhex("884201") + bytes.fromhex("C6420400") + b"\xC3",
        "P12a 6f6c8d00 exact 31B body (fastcall ECX=dword -> EDX buf[5] LSB-first + NUL)")
    ok(pe.read(0x6F6CDF04, 6) == b"\x8B\x89" + struct.pack("<I", 0x21C), "P12b 6f6cdf00 this[+0x21c] gate")
    ok(pe.e8_target(0x6F6CDF22) == 0x6F18B030 and pe.e8_target(0x6F6CDF36) == 0x6F701DD0,
        "P12c 6f6cdf00 arms -> 6f18b030 / 6f701dd0")
    ok(pe.read(0x6F6CDF2D, 3) == bytes.fromhex("C20C00") and pe.read(0x6F6CDF3E, 3) == bytes.fromhex("C20C00"),
        "P12d 6f6cdf00 RET 0xC x2")

    text = "\n".join(
        [
            "WSIM-EV35 (R333) static probe — wsim-ev35-20261214",
            f"dll sha256: {pe.sha256}",
            f"summary sha256 (self, computed at write/check): see below",
            f"passed {passed} / failed {failed}",
            "",
        ]
        + lines
    )
    if args.write:
        with open(SUMMARY_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"written {SUMMARY_PATH}")
    if args.check:
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        body = open(SUMMARY_PATH, "rb").read().decode("utf-8")
        got = hashlib.sha256(body.encode("utf-8")).hexdigest()
        print(f"write-hash {want}")
        print(f"check-hash {got}")
        if want != got:
            raise SystemExit("SUMMARY MISMATCH")
    print(f"passed {passed} / failed {failed}")
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
