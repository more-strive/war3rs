# probe_e0341ev43_mirrors.py -- MENU-EV43 EV22 沿留零桥探针（R365）：
#   四枚 Ghidra 未析区真码镜像 {0x795730,0x797cf0,0x7a8cc0,0x7a9690}
#   ①全 .text E8/E9 rel32 caller 普查（目标==镜像 VA）；
#   ②各镜像首 16B 直读（真码确认＝序言钉 56578bf28bf9 族）；
#   ③capstone 线性反汇编首 24 条。
# --write/--check 双跑同哈希。
import hashlib
import json
import pathlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = r"testdata\WarcraftIIIFrozenThrone\Game.dll"
MIRRORS = [0x6F795730, 0x6F797CF0, 0x6F7A8CC0, 0x6F7A9690]
OUT = r".local/round1/mirrors_pins.json"


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    data = open(DLL, "rb").read()
    e = struct.unpack_from("<I", data, 0x3C)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    text = None
    for i in range(len(json.loads("[]"))):
        pass
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        if name == ".text":
            text = (raw, rsize, base + va)
    raw, rsize, sva = text
    code = data[raw:raw + rsize]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    pins = {}
    for mva in MIRRORS:
        # ①E8/E9 caller 普查（rel32 目标==mva）
        callers = []
        for op, off0 in ((0xE8, 1), (0xE9, 1)):
            pos = 0
            pat_op = bytes([op])
            while True:
                pos = code.find(pat_op, pos)
                if pos < 0:
                    break
                if pos + 5 <= rsize:
                    rel = struct.unpack_from("<i", code, pos + 1)[0]
                    src_va = sva + pos
                    tgt = src_va + 5 + rel
                    if tgt == mva:
                        callers.append(f"0x{src_va:08x}:{op:02x}")
                pos += 1
        # ②首 16B
        o = raw + (mva - sva)
        head = data[o:o + 16]
        # ③反汇编 24 条
        insns = []
        for ins in md.disasm(data[o:o + 160], mva):
            insns.append({"va": f"0x{ins.address:08x}", "m": ins.mnemonic,
                          "ops": ins.op_str[:80]})
            if len(insns) >= 24:
                break
        pins[f"mirror_{mva:08x}"] = {
            "callers_e8e9": callers,
            "head16": head.hex(),
            "insns": insns,
        }
    digest = hashlib.sha256(
        json.dumps(pins, sort_keys=True, ensure_ascii=False).encode("utf-8")
    ).hexdigest()
    pins["_sha256"] = digest
    if mode == "--write":
        pathlib.Path(OUT).write_text(
            json.dumps(pins, ensure_ascii=False, indent=1), encoding="utf-8")
        print("WRITE sha256=", digest)
    else:
        old = json.loads(pathlib.Path(OUT).read_text(encoding="utf-8"))
        ok = old.get("_sha256") == digest
        print("CHECK", "MATCH" if ok else "MISMATCH")
        if not ok:
            sys.exit(1)
    for mva in MIRRORS:
        p = pins[f"mirror_{mva:08x}"]
        print(f"mirror {mva:#x}: callers={p['callers_e8e9']} head={p['head16']}")
        for e in p["insns"][:5]:
            print("   ", e["va"], e["m"], e["ops"][:60])


if __name__ == "__main__":
    main()
