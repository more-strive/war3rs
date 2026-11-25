# zero_scan_callers.py -- 零桥字节扫描（v1，2026-11-25 进度评估取证窗）：
#   在盘面 Game.dll 的可执行节内枚举所有 E8/E9 rel32（call/jmp）与 FF15 之外不含绝对地址的
#   直接转移指令，解出目标地址，筛出指向给定函数的调用/跳转站点。
#   动机：共享 Ghidra 会话的引用库在本带不可靠（E-0303 增补：xrefs 对已知直呼
#   1263c0←a6a0 也返 0），procedure_callers=∅ 可能是假阴性；相对调用不产生绝对地址字节，
#   此前「地址字节全镜像零出现」的负结论不覆盖 E8/E9。
#   自检：对已知直呼站点 0x6f12a6c8→0x6f1263c0（raw e0252-c 汇编在库）必须命中。
# 用法：python -I zero_scan_callers.py <Game.dll 路径> <目标VA(0x..)> [更多目标...]
# 输出：每个目标 -> 站点 VA 列表（指令类型/所在节）；只打印，不改任何文件。
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[e_lfanew:e_lfanew + 4] == b"PE\0\0", "非 PE"
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        chars = struct.unpack_from("<I", s, 36)[0]
        out.append((name, base + va, vsize, raw, rsize, chars))
    return base, out


def main():
    path = sys.argv[1]
    targets = [int(a, 16) for a in sys.argv[2:]]
    data = open(path, "rb").read()
    image_base, secs = sections(data)
    print("ImageBase=0x%08x bytes=%d" % (image_base, len(data)))
    hits = {t: [] for t in targets}
    exec_bytes = 0
    for name, va, vsize, raw, rsize, chars in secs:
        if not (chars & 0x20000000):  # IMAGE_SCN_MEM_EXECUTE
            continue
        n = min(vsize, rsize)
        exec_bytes += n
        buf = data[raw:raw + n]
        # 逐字节视作 E8/E9 操作码解 rel32；不解码指令边界，故命中须由消费方回读上下文核实。
        for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
            start = 0
            while True:
                i = buf.find(bytes([op]), start)
                if i < 0 or i + 5 > n:
                    break
                start = i + 1
                rel = struct.unpack_from("<i", buf, i + 1)[0]
                tgt = va + i + 5 + rel
                if tgt in hits:
                    hits[tgt].append((va + i, kind, name))
    print("可执行节合计字节=%d" % exec_bytes)
    for t in targets:
        hs = hits[t]
        print("目标 0x%08x：E8/E9 rel32 命中 %d 处" % (t, len(hs)))
        for site, kind, sec in hs:
            print("   %s @ 0x%08x（节 %s）" % (kind, site, sec))


main()
