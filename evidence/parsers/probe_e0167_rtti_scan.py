# probe_e0167_rtti_scan.py v1 — E-0167 A2 零桥 RTTI 定位：CEscMenu 族 + COptionsConfirmDialog
# 方法同 rtti_vtable.py（TD -> COL(被引用, -12) -> vtable(引用 COL) -> 槽数 .text 连扫），
# 增：vtable VA 的 .text 立即数写站（ctor 带 C7 /0 mov [mem],imm32 与 68 push imm32 形）。
# 纯读 Game.dll，确定性输出（无时间戳）；python -I 双跑同哈希。
# 用法: python -I probe_e0167_rtti_scan.py <Game.dll> <out.txt>
import struct
import sys

TARGETS = [
    b".?AVCEscMenu@@",
    b".?AVCEscMenuMainPanel@@",
    b".?AVCEscMenuOptionsPanel@@",
    b".?AVCEscMenuSaveGamePanel@@",
    b".?AVCOptionsConfirmDialog@@",
    # 邻域对照（已知锚校验）：COptionsConfirmDialog 相邻对话框族 + CGameOverMenu 已知 vt 0x6f990d20
    b".?AVCGameOverMenu@@",
]

KNOWN = {  # 已知 vtable 锚校验（E-0084 增补/E-0089）
    b".?AVCGameOverMenu@@": 0x6F990D20,
}


def main(path, out):
    blob = open(path, "rb").read()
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
            if sva <= va < sva + rs:
                o = ra + (va - sva)
                return blob[o:o + n]
        return None

    def find_all(val, secnames=None):
        pat = struct.pack("<I", val)
        res = []
        for name, sva, vsz, ra, rs in secs:
            if secnames and name not in secnames:
                continue
            data = blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(pat, start)
                if i < 0:
                    break
                res.append(sva + i)
                start = i + 1
        return res

    lines = []
    lines.append("E-0167 A2 RTTI 定位（Game.dll sha256 见详情档；方法=TD->COL(-12)->vtable->槽连扫）")
    for t in TARGETS:
        # 1) TD: 名串在 .data（TD 布局 {vftable, spare, name...}，name 在 TD+8）
        occ = []
        for name, sva, vsz, ra, rs in secs:
            data = blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(t + b"\0", start)
                if i < 0:
                    break
                va = sva + i
                if where(va - 8) in (".data", ".rdata"):
                    occ.append(va - 8)
                start = i + 1
        lines.append("== %s" % t.decode())
        if not occ:
            lines.append("  TD: 无命中")
            continue
        for td in occ:
            lines.append("  TD %08x [%s]" % (td, where(td)))
            cols = [a for a in find_all(td, (".rdata", ".data"))]
            vt_found = []
            for cref in cols:
                col = cref - 12
                raw = read(col, 16)
                if raw is None:
                    continue
                sig, off_, cdoff, ptd = struct.unpack("<IIII", raw)
                if ptd != td:
                    continue
                lines.append("    COL %08x sig=%d off=%d td=%08x" % (col, sig, off_, ptd))
                for vtp in find_all(col, (".rdata", ".data")):
                    vt = vtp + 4
                    # 槽数：连续 .text 函数指针
                    n = 0
                    b2 = read(vt, 4 * 400) or b""
                    for k in range(400):
                        f = struct.unpack_from("<I", b2, k * 4)[0]
                        if where(f) != ".text":
                            break
                        n += 1
                    lines.append("      vtable %08x [%s] 槽数=%d" % (vt, where(vt), n))
                    vt_found.append((vt, n))
            if t in KNOWN:
                ok = any(vt == KNOWN[t] for vt, _ in vt_found)
                lines.append("    已知锚校验: %s (%08x)" % ("一致" if ok else "不一致!!", KNOWN[t]))
            # ctor 写站：vtable VA 作 .text 立即数
            for vt, n in vt_found:
                sites = find_all(vt, (".text",))
                for s in sites:
                    pre = read(s - 2, 2)
                    op = read(s - 1, 1)
                    form = "?"
                    if pre == b"\xc7":
                        form = "mov [mem],imm32 (C7 /0 族)"
                    elif op == b"\x68":
                        form = "push imm32 (68)"
                    lines.append("      .text 写站 %08x [%s] 前缀形=%s" % (s, where(s), form))
    open(out, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
