# probe_e0139_layout_vtables.py v1 — E-0139 S2 前置·CLayoutFrame 求值族零桥 vtable 定位
# 任务（e0116.md:20 未决面——「禁止按九宫格经验补矩形求解」的取证入口）：
#   ① RTTI 名串扫描定位 TypeDescriptor：CFramePointRelative（锚点对象，e0061 分配器
#      FUN_6f0ca670 在档：{vtable,ECX,EDX,a,b} 五字段）/CLayoutFrame（E-0116 求值主体）
#      /CFrame（基线对照）。
#   ② TD → COL → vtable 反推（MSVC RTTI 链；逻辑复制自 evidence/parsers/rtti_vtable.py
#      ——该件顶层执行且 PATH 硬编码旧仓库位置，不可 import，此处独立实现）。
#   ③ vtable 槽 dump：槽值列表+落段判定（.text=有效覆写体）。
# 用法: python -X utf8 probe_e0139_layout_vtables.py <Game.dll 路径> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import struct
import sys

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"  # EVIDENCE 基准
NAMES = [
    b".?AVCFramePointRelative@@",
    b".?AVCLayoutFrame@@",
    b".?AVCFrame@@",
]


def main(path, out_txt):
    blob = open(path, "rb").read()
    sha = hashlib.sha256(blob).hexdigest()
    assert sha == GAME_DLL_SHA256, "Game.dll hash mismatch: %s" % sha
    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    nsec = struct.unpack_from("<H", blob, pe + 6)[0]
    opt = pe + 24
    image_base = struct.unpack_from("<I", blob, opt + 28)[0]
    sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = sec_tab + i * 40
        name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
        secs.append((name, image_base + vaddr, vsize, raddr, rsize))

    def where(va):
        for name, sva, vsz, ra, rs in secs:
            if sva <= va < sva + max(vsz, rs):
                return name
        return "?"

    def read(va, n):
        for name, sva, vsz, ra, rs in secs:
            if sva <= va < sva + max(vsz, rs):
                o = ra + (va - sva)
                return blob[o:o + n]
        return None

    def find_all(pat):
        out = []
        for name, sva, vsz, ra, rs in secs:
            data = blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(pat, start)
                if i < 0:
                    break
                out.append(sva + i)
                start = i + 1
        return out

    lines = []
    A = lines.append
    A("E-0139 CLayoutFrame 求值族 vtable 零桥定位")
    A("Game.dll sha256: %s (match=%s)" % (sha, sha == GAME_DLL_SHA256))
    A("")
    for nm in NAMES:
        A("== %s" % nm.decode())
        hits = [a for a in find_all(nm) if where(a) in (".rdata", ".data")]
        if not hits:
            A("  RTTI 名串零命中")
            continue
        for name_va in hits:
            td = name_va - 8  # TypeDescriptor = {vfptr, spare, name}
            td_data = read(td, 8)
            if td_data is None or len(td_data) < 4:
                continue
            # TD 必须自身首字段指向某 vtable 区（运行时类型 vfptr≈.rdata 前部）——防误报：
            vfptr = struct.unpack("<I", td_data[:4])[0]
            if not (0x6f000000 <= vfptr < 0x70000000):
                continue
            A("  TypeDescriptor @ 0x%08x (vfptr 0x%08x @%s)" % (td, vfptr, where(vfptr)))
            # COL 引用 TD：COL.pTypeDescriptor 字段（COL 首 +12）
            cols = [a - 12 for a in find_all(struct.pack("<I", td)) if where(a - 12) in (".rdata", ".data")]
            for col in cols:
                # vtable[-1] 引用 COL
                vts = [a + 4 for a in find_all(struct.pack("<I", col)) if where(a) in (".rdata", ".data")]
                for vt in vts:
                    # 槽 dump：到下一个 0 对齐（vtable 通常连续函数指针；读到非 .text 值或 16 槽）
                    slots = []
                    for k in range(96):
                        v = read(vt + 4 * k, 4)
                        if v is None:
                            break
                        val = struct.unpack("<I", v)[0]
                        if val == 0 or where(val) != ".text":
                            break
                        slots.append(val)
                    A("  COL 0x%08x -> vtable 0x%08x (%d 槽)" % (col, vt, len(slots)))
                    for k, val in enumerate(slots):
                        A("    [%2d] 0x%08x" % (k, val))
    text = "\n".join(lines) + "\n"
    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    h = hashlib.sha256(open(out_txt, "rb").read()).hexdigest()
    print("summary: %s (%d lines)" % (out_txt, len(lines)))
    print("sha256: %s" % h)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
