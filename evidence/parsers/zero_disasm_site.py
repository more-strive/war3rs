# zero_disasm_site.py -- 零桥定点反汇编（v1，2026-11-25 进度评估取证窗）：
#   给定 Game.dll 与一个 CALL 站点 VA，回溯所属函数入口（RET/INT3 填充后的 55 8B EC 序言，
#   并以「线性反汇编恰好落在站点」校验对齐），把函数入口到站点之后的字节交给本机
#   w64devkit objdump 反汇编，打印站点前 N 条指令。只读盘面文件，不碰共享桥。
# 用法：python -I zero_disasm_site.py <Game.dll> <siteVA(0x..)> [before=40] [after=6]
import bisect
import struct
import subprocess
import sys
import tempfile

sys.stdout.reconfigure(encoding="utf-8")
OBJDUMP = r"D:\Program Files\w64devkit\bin\objdump.exe"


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
    raise SystemExit("VA 不在任何节内")


def disasm(data, secs, start_va, end_va, before, after, site):
    off = va2off(secs, start_va)
    n = end_va - start_va
    with tempfile.NamedTemporaryFile(suffix=".bin", delete=False) as f:
        f.write(data[off:off + n])
        tmp = f.name
    try:
        r = subprocess.run([OBJDUMP, "-D", "-b", "binary", "-m", "i386", "-M", "intel",
                            "--adjust-vma=0x%x" % start_va, tmp], capture_output=True)
    finally:
        import os
        os.remove(tmp)
    lines = [l for l in r.stdout.decode("ascii", "replace").splitlines() if ":\t" in l and l.strip()[:1].isdigit() or (l.strip()[:8].isalnum() and ":\t" in l)]
    # 指令行形如 " 6f7181ba:\t e8 xx ...\tcall ..."
    ins = []
    for l in lines:
        head = l.split(":\t", 1)
        try:
            a = int(head[0].strip(), 16)
        except ValueError:
            continue
        ins.append((a, l.split("\t", 2)[-1].strip() if l.count("\t") >= 2 else l))
    addrs = [a for a, _ in ins]
    # k=首个「起点 > 站点」的指令下标：站点可恰为指令起点（CALL 站点），也可落在
    # 指令的立即数内部（如引用函数地址的操作数）——此时归属 k-1 条指令。
    k = bisect.bisect_right(addrs, site)
    return ins, k


def main():
    path = sys.argv[1]
    site = int(sys.argv[2], 16)
    before = int(sys.argv[3]) if len(sys.argv) > 3 else 40
    after = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    data = open(path, "rb").read()
    base, secs = sections(data)
    site_off = va2off(secs, site)
    # 回溯候选入口：55 8B EC，且要求从该处线性反汇编恰好落在站点（或站点落在
    # 某条指令内部）。
    found = None
    lo = max(0, site_off - 0x1800)
    i = data.rfind(b"\x55\x8b\xec", lo, site_off)
    while i >= lo:
        start_va = site - (site_off - i)
        ins, k = disasm(data, secs, start_va, site + 5 + 6 * (after + 8), before, after, site)
        if k <= len(ins) and k > 0 and ins[k - 1][0] <= site:
            found = (start_va, ins, k - 1)
            break
        i = data.rfind(b"\x55\x8b\xec", lo, i)
    if not found:
        print("NO-ALIGNED-ENTRY: 未找到对齐的函数入口 site=0x%x" % site)
        raise SystemExit(2)
    start_va, ins, k = found
    print("函数入口=0x%08x 站点=0x%08x（入口起第 %d 条）" % (start_va, site, k))
    for a, t in ins[max(0, k - before):min(len(ins), k + after)]:
        mark = "  =>" if a == site else "    "
        print("%s0x%08x: %s" % (mark, a, t))


main()
