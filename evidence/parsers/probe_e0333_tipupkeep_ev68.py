# probe_e0333_tipupkeep_ev68.py -- TIP-UPKEEP-EV 留盘件消化零桥探针（R358）：
#   ①两体（FUN_6f02a9e0/FUN_6f02aaf0·ev68 body 元数据 272B/9 块）零桥线性反汇编
#     ＝税表读者候选形；
#   ②税表 BSS 两槽 0x6fbb80e8/0x6fbb8110 全 .text disp32 写/读站普查（mov [imm32]
#     C7 05/C7 45·mov reg,[imm32] 8B 0D/8B 1D…）；FUN_6f029ec0 体界内站级过滤；
#   ③RUN 一致性＝--write 落钉值 JSON，--check 复跑同哈希。
# 只读盘面 Game.dll；不碰共享桥。用法：python -I probe_e0333_tipupkeep_ev68.py --write|--check
import bisect
import hashlib
import json
import pathlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = r"testdata\WarcraftIIIFrozenThrone\Game.dll"
BODIES = [(0x6F02A9E0, 0x6F02AAEF), (0x6F02AAF0, 0x6F02ABFF)]
BSS_SLOTS = [0x6FBB80E8, 0x6FBB8110]
F029EC0 = (0x6F029EC0, 0x6F02A9E0)  # 上限缓存读链体界（ev68 body 元数据相邻）
OUT = r".local/round1/tipupkeep_pins.json"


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


def disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    out = []
    for ins in md.disasm(data[off:off + nbytes], start_va):
        out.append((ins.address, ins.mnemonic, ins.op_str))
        if ins.mnemonic == "ret":
            break
    return out


def text_span(data, secs, base):
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            return raw, rsize, sva
    raise SystemExit("无 .text")


def scan_disp32(data, secs, target):
    """全 .text 扫 C7 05 imm32/C7 45.. disp32（写）与 8B/89 ModRM disp32（读写）。
    粗普查＝target 出现于指令操作数 imm32/disp32 位（字节序 LE 匹配＋capstone
    复核操作数字串含该地址）。"""
    raw, rsize, sva = text_span(data, secs, 0)
    code = data[raw:raw + rsize]
    pat = struct.pack("<I", target)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    hits = []
    pos = 0
    while True:
        pos = code.find(pat, pos)
        if pos < 0:
            break
        va = sva + pos
        # 回退 6 字节内起反汇编 16 字节，找含 target 的指令
        start = max(0, pos - 6)
        ok = False
        for ins in md.disasm(code[start:start + 24], sva + start):
            if ins.address <= va < ins.address + ins.size:
                if str(target) in ins.op_str or hex(target) in ins.op_str:
                    hits.append((ins.address, ins.mnemonic, ins.op_str))
                ok = True
                break
            if ins.address > va:
                break
        pos += 1
    return hits


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    data = open(DLL, "rb").read()
    base, secs = sections(data)
    pins = {}
    # ①两体反汇编（税表读者候选）
    for va, end in BODIES:
        insns = disasm(data, secs, va, end - va + 1)
        pins[f"body_{va:08x}"] = [
            {"va": f"0x{a:08x}", "m": m, "ops": o} for a, m, o in insns
        ]
    # ②税表 BSS 两槽 disp32 站普查
    for slot in BSS_SLOTS:
        hits = scan_disp32(data, secs, slot)
        pins[f"slot_{slot:08x}"] = [
            {"va": f"0x{a:08x}", "m": m, "ops": o[:120]} for a, m, o in hits
        ]
    # ③上限缓存读链体 FUN_6f029ec0..a9e0 反汇编（FUN_6f029ec0 写站定位域）
    insns = disasm(data, secs, F029EC0[0], F029EC0[1] - F029EC0[0] + 1)
    pins["body_6f029ec0_tail"] = [
        {"va": f"0x{a:08x}", "m": m, "ops": o} for a, m, o in insns
    ][:80]
    digest = hashlib.sha256(
        json.dumps(pins, sort_keys=True, ensure_ascii=False).encode("utf-8")
    ).hexdigest()
    pins["_sha256"] = digest
    if mode == "--write":
        pathlib.Path(OUT).write_text(
            json.dumps(pins, ensure_ascii=False, indent=1), encoding="utf-8")
        print("WRITE", OUT, "sha256=", digest)
    else:
        old = json.loads(pathlib.Path(OUT).read_text(encoding="utf-8"))
        print("CHECK", "MATCH" if old.get("_sha256") == digest else "MISMATCH",
              "sha256=", digest)
        if old.get("_sha256") != digest:
            sys.exit(1)
    # 摘要
    for slot in BSS_SLOTS:
        h = pins[f"slot_{slot:08x}"]
        print(f"slot {slot:#x}: {len(h)} 站")
        for hh in h[:8]:
            print("   ", hh["va"], hh["m"], hh["ops"][:70])
    for va, _ in BODIES:
        print(f"body {va:#x}: {len(pins[f'body_{va:08x}'])} 条")


if __name__ == "__main__":
    main()
