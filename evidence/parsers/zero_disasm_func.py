# zero_disasm_func.py -- 零桥整函数线性反汇编（v1，2026-11-26 菜单加色档/层alpha取证窗）：
#   给定 Game.dll 与一个 VA（函数入口，或带 --site 的任意站点——回溯 55 8B EC 序言并以
#   「线性反汇编恰好落在站点」校验对齐），用本机 capstone 从入口线性反汇编到 maxbytes
#   或「ret 后紧跟 int3 填充/55 8B EC 序言」为止，逐条打印（call/jmp rel32 目标已解析）。
#   替代 w64devkit objdump（本机缺装）通道；只读盘面文件，不碰共享桥。
# 用法：python -I zero_disasm_func.py <Game.dll> <VA(0x..)> [maxbytes=4096] [--site]
import bisect
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")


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
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def disasm_range(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    code = data[off:off + nbytes]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    ins = []
    for i in md.disasm(code, start_va):
        ins.append((i.address, i.size, "%s %s" % (i.mnemonic, i.op_str)))
        if i.mnemonic == "ret":
            nxt = code[i.address - start_va + i.size:i.address - start_va + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def main():
    path = sys.argv[1]
    va = int(sys.argv[2], 16)
    maxbytes = int(sys.argv[3]) if len(sys.argv) > 3 and not sys.argv[3].startswith("--") else 4096
    site_mode = "--site" in sys.argv[3:]
    data = open(path, "rb").read()
    base, secs = sections(data)
    if site_mode:
        site = va
        site_off = va2off(secs, site)
        found = None
        lo = max(0, site_off - 0x8000)
        i = data.rfind(b"\x55\x8b\xec", lo, site_off)
        while i >= lo:
            start_va = site - (site_off - i)
            ins = disasm_range(data, secs, start_va, site - start_va + 64)
            addrs = [a for a, _, _ in ins]
            k = bisect.bisect_right(addrs, site)
            if 0 < k <= len(ins) and ins[k - 1][0] <= site < ins[k - 1][0] + ins[k - 1][1]:
                found = start_va
                break
            i = data.rfind(b"\x55\x8b\xec", lo, i)
        if not found:
            print("NO-ALIGNED-ENTRY: 未找到对齐的函数入口 site=0x%x" % site)
            raise SystemExit(2)
        entry = found
        print("函数入口=0x%08x 站点=0x%08x" % (entry, site))
    else:
        entry = va
    ins = disasm_range(data, secs, entry, maxbytes)
    for a, n, t in ins:
        print("0x%08x: %s" % (a, t))
    print("-- 线性反汇编 %d 条，入口 0x%08x" % (len(ins), entry))


main()
