# zero_disasm_cs.py -- 零桥定点反汇编（capstone 版，v1，2026-11-26 W3 取证窗）：
#   给定 Game.dll 与一个站点 VA，从「所在函数入口」或给定起点线性反汇编到站点之后
#   若干条指令。本机无 w64devkit objdump（那是另一台机器），改用 python capstone 5.x。
#   只读盘面文件，不碰共享桥。PE 节映射/va2off 与 zero_disasm_site.py 同式。
# 用法：python -I zero_disasm_cs.py <Game.dll> <siteVA(0x..)> [before=20] [after=6] [startVA]
#   startVA 省略时回溯 RET/INT3 填充后的 55 8B EC 函数序言（与 zero_disasm_site 同法）。
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

import capstone

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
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
    raise SystemExit("VA %x 不在任何节内" % va)


def find_entry(data, secs, site):
    """从站点向前找 55 8B EC（PUSH EBP; MOV EBP,ESP）且前面是 RET/INT3/NOP 填充的函数头。
    返回 VA。只取离站点最近（且不越过站点）的候选。"""
    for name, sva, vsize, raw, rsize in secs:
        if sva <= site < sva + min(vsize, rsize):
            sec_lo_va = sva
            break
    else:
        raise SystemExit("site 不在任何节内")
    off = va2off(secs, site)
    lo = max(va2off(secs, sec_lo_va), off - 0x8000)
    i = off
    while i > lo:
        if data[i:i + 3] == b"\x55\x8b\xec" and data[i - 1] in (0xC3, 0xCC, 0x90):
            return site + (i - off)
        i -= 1
    raise SystemExit("未找到函数入口候选")


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    game = sys.argv[1]
    site = int(sys.argv[2], 16)
    before = int(sys.argv[3]) if len(sys.argv) > 3 else 20
    after = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    start = int(sys.argv[5], 16) if len(sys.argv) > 5 else None
    data = open(game, "rb").read()
    _, secs = sections(data)
    if start is None:
        start = find_entry(data, secs, site)
        print("[回溯入口] 0x%x" % start)
    off = va2off(secs, start)
    code = data[off:off + (site - start) + 0x60]
    ins_list = list(md.disasm(code, start))
    idx = max(i for i, ins in enumerate(ins_list) if ins.address <= site)
    lo = max(0, idx - before)
    hi = min(len(ins_list), idx + after + 1)
    for ins in ins_list[lo:hi]:
        mark = " <-- SITE" if ins.address <= site < ins.address + ins.size else ""
        print("0x%08x: %-8s %s%s" % (ins.address, ins.mnemonic, ins.op_str, mark))


if __name__ == "__main__":
    main()
