# probe_e0262_dircode_ev67.py -- CAM-EDGE-EV4 留盘件消化零桥探针（R362）：
#   ev67-a 十调用全 null＝零桥直读补证：
#   ①FUN_6f3a4400 体（312B·ev67 procedure_info 参数域）capstone 反汇编；
#   ②两 disp 表 0x6f95cd48/0x6f95cd6c 各 24B dword 直读＋0x6f992da0 dword；
#   ③--write/--check 双跑同哈希。
import hashlib
import json
import pathlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = r"testdata\WarcraftIIIFrozenThrone\Game.dll"
BODY = (0x6F3A4400, 312)
TABLES = [(0x6F95CD48, 24), (0x6F95CD6C, 24), (0x6F992DA0, 4)]
OUT = r".local/round1/dircode_pins.json"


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


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    data = open(DLL, "rb").read()
    base, secs = sections(data)
    pins = {}
    va, n = BODY
    off = va2off(secs, va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    insns = []
    for ins in md.disasm(data[off:off + n], va):
        insns.append({"va": f"0x{ins.address:08x}", "m": ins.mnemonic,
                      "ops": ins.op_str[:110]})
    pins["body_6f3a4400"] = insns
    for tva, tn in TABLES:
        toff = va2off(secs, tva)
        words = list(struct.unpack_from("<%dI" % (tn // 4), data, toff))
        pins[f"table_{tva:08x}"] = [f"0x{w:08x}" for w in words]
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
        print("CHECK", "MATCH" if ok else "MISMATCH", "sha256=", digest)
        if not ok:
            sys.exit(1)
    print("体条数=", len(insns))
    for tva, tn in TABLES:
        print(f"table {tva:#x}:", pins[f"table_{tva:08x}"])
    for e in insns[:14]:
        print(e["va"], e["m"], e["ops"][:60])


if __name__ == "__main__":
    main()
