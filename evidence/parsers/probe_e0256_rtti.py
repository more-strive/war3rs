"""E-0256 零桥探针：CAbility 生产族 RTTI 定位 + 虚表槽差分。

用途：从 Game.dll 静态镜像解析 MSVC RTTI 链并输出
  1) 每类 TD -> COL -> vtable（vtable[-1]=COL；COL{+0xc=TD,+0x10=CHD} 实测布局）
  2) 基类链名（CHD baseArray 项 stride 0x1C，pTypeDescriptor@+0）
  3) 全槽函数指针（0x340 字节窗口）与相对 CAbility 基表的覆写槽清单

用法：python -I probe_e0256_rtti.py    （双跑同哈希；输出 evidence/summaries/e0256-rtti.txt）

版本：2026-11-17 ev-p2-prodline 取证窗（E-0256）。纯静态读，零注入零运行。
COL 布局经验定谳：TD@COL+0xc、CHD@COL+0x10、vtable[-1]=COL（以 E-0250 已证
CAbilityMove: TD 0x6fba9940 / COL 0x6fabb644 / vtable 0x6fa34fd8 反向验证）。
"""
import hashlib
import struct
import sys

PATH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT = r"D:\code\GameCode\war3rs\evidence\summaries\e0256-rtti.txt"

NAMES = [
    "CAbility",
    "CAbilityQueue",
    "CAbilityBuildQueue",
    "CAbilityResearch",
    "CAbilityBaseBuild",
    "CAbilityInProgress",
    "CAbilityBuildInProgress",
    "CAbilityAcolyteHarvest",
    "CAbilityHarvest",
    "CUnit",
    "CPlayerUnitTrainStartEventData",
    "CPlayerUnitTrainFinishEventData",
    "CPlayerUnitTrainCancelEventData",
    "CPlayerUnitConstructStartEventData",
    "CPlayerUnitConstructFinishEventData",
    "CPlayerUnitConstructCancelEventData",
    "CPlayerUnitUpgradeStartEventData",
    "CPlayerUnitUpgradeFinishEventData",
    "CPlayerUnitUpgradeCancelEventData",
    "CPlayerUnitResearchStartEventData",
    "CPlayerUnitResearchFinishEventData",
    "CPlayerUnitResearchCancelEventData",
]
BASE_FOR_DIFF = "CAbility"
SLOT_WINDOW = 0x360


def pe_sections(blob):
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
    return secs, image_base


def main():
    blob = open(PATH, "rb").read()
    sha = hashlib.sha256(blob).hexdigest()
    assert sha == EXPECT_SHA, "target hash mismatch: " + sha
    secs, image_base = pe_sections(blob)
    img_hi = image_base + 0x1000000

    def va2off(v):
        for name, sva, vsz, ra, rs in secs:
            if sva <= v < sva + max(vsz, rs):
                return ra + (v - sva)
        return None

    def off2va(o):
        for name, sva, vsz, ra, rs in secs:
            if ra <= o < ra + rs:
                return sva + (o - ra)
        return None

    def find_ptr(val):
        pat = struct.pack("<I", val)
        res = []
        for name, sva, vsz, ra, rs in secs:
            data = blob[ra:ra + rs]
            st = 0
            while True:
                i = data.find(pat, st)
                if i < 0:
                    break
                res.append(sva + i)
                st = i + 1
        return res

    out = ["target sha256=%s  size=%d  image_base=0x%x" % (sha, len(blob), image_base)]
    tables = {}
    for cls in NAMES:
        mangled = (".?AV%s@@" % cls).encode()
        out.append("")
        out.append("== %s" % cls)
        tds = []
        st = 0
        while True:
            i = blob.find(mangled, st)
            if i < 0:
                break
            va = off2va(i)
            if va is not None:
                tds.append(va - 8)
            st = i + 1
        out.append("  name_hits=%d tds=%s" % (len(tds), ",".join("0x%x" % t for t in tds)))
        for td in tds:
            refs = find_ptr(td)
            out.append("  TD=0x%x ref_sites=%d" % (td, len(refs)))
            for site in refs:
                col = site - 0xC
                coloff = va2off(col)
                if coloff is None:
                    continue
                sig, coff, cdoff, ctd, chd = struct.unpack_from("<IIIII", blob, coloff)
                # 只认「TD 命中 + CHD 指针合法」的 COL（另一处引用来自他类 CHD 基数组）
                chdoff = va2off(chd)
                if ctd != td or chdoff is None:
                    continue
                csig, attr, nbase = struct.unpack_from("<III", blob, chdoff)
                bases = []
                for b in range(min(nbase, 12)):
                    btd = struct.unpack_from("<I", blob, chdoff + 12 + 0x1C * b)[0]
                    btdoff = va2off(btd)
                    if btdoff is None:
                        continue
                    nm = blob[btdoff + 8:btdoff + 0x60].split(b"\0")[0].decode("latin1", "replace")
                    bases.append(nm if nm.startswith(".?AV") else "<td0x%x>" % btd)
                out.append("    COL=0x%x sig=%d coff=%d cdoff=%d CHD=0x%x nbase=%d bases=%s"
                           % (col, sig, coff, cdoff, chd, nbase, " | ".join(bases)))
                vtsites = find_ptr(col)
                for vt4 in vtsites:
                    vt = vt4 + 4
                    vtoff = va2off(vt)
                    if vtoff is None:
                        continue
                    out.append("    vtable=0x%x (ref@0x%x)" % (vt, vt4))
                    slots = []
                    for s in range(0, SLOT_WINDOW // 4):
                        v = struct.unpack_from("<I", blob, vtoff + 4 * s)[0]
                        slots.append(v if image_base <= v < img_hi else 0)
                    tables.setdefault(cls, slots)
                    for s in range(0, len(slots), 4):
                        seg = " ".join("+0x%03x=%s" % ((s + k) * 4, ("0x%x" % slots[s + k]) if slots[s + k] else "----")
                                       for k in range(4))
                        out.append("      " + seg)

    base = tables.get(BASE_FOR_DIFF)
    if base:
        out.append("")
        out.append("## 覆写槽差分（相对 %s vtable，窗口 0..0x%x）" % (BASE_FOR_DIFF, SLOT_WINDOW - 4))
        for cls, slots in tables.items():
            if cls == BASE_FOR_DIFF:
                continue
            diffs = []
            for s in range(min(len(slots), len(base))):
                if slots[s] != base[s] and slots[s] and base[s]:
                    diffs.append((s * 4, base[s], slots[s]))
            out.append("== %s overrides=%d" % (cls, len(diffs)))
            for off, bv, nv in diffs:
                out.append("  +0x%03x base=0x%x -> self=0x%x" % (off, bv, nv))

    text = "\n".join(out) + "\n"
    open(OUT, "w", encoding="utf-8", newline="\n").write(text)
    print("lines=%d digest=%s" % (len(out), hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    sys.exit(main())
