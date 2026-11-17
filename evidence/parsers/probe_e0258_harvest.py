"""E-0258 零桥探针：采集族类面（Harvest/GoldMine）RTTI 定位 + 虚表槽差分 + 名表/串锚。

用途（纯静态读，零注入零运行；`python -I` 双跑同哈希）：
  1) 采集族 15 类 TD -> COL -> vtable（vtable[-1]=COL；COL{+0xc=TD,+0x10=CHD}）
  2) 基类链名（CHD baseArray 项 stride 0x1C，pTypeDescriptor@+0）
  3) 全槽函数指针（0..0x35c 窗口）与相对 CAbility 基表的覆写槽清单
  4) 订单名表区（VA 0x6f9acac0 邻域）指针+串 dump，定位 harvest 族名序
  5) 采集族串锚（GoldMineOwnDuration/MineShaft/+%d/Goldminedestroyed 等）
  6) 4CC 立即数搜索（'Ahar'/'Ahrv'/'Aaha'/'Awha'/'Agld' 等）在 .text 的站点

用法：python -I probe_e0258_harvest.py   → evidence/summaries/e0258-harvest-rtti.txt

版本：2026-11-17 R2 取证班线C（E-0258）。沿用 E-0256 探针读法（COL 布局经验
定谳：TD@COL+0xc、CHD@COL+0x10、vtable[-1]=COL，CAbilityMove 三站反验在案）。
"""
import hashlib
import struct
import sys

PATH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT = r"D:\code\GameCode\war3rs\evidence\summaries\e0258-harvest-rtti.txt"

NAMES = [
    "CAbility",
    "CAbilityHarvestBase",
    "CAbilityHarvestReturn",
    "CAbilityHarvestLumber",
    "CAbilityHarvest",
    "CAbilityAcolyteHarvest",
    "CAbilityWispHarvest",
    "CAbilityGoldMineBase",
    "CAbilityGoldMine",
    "CAbilityPossessedGoldMine",
    "CAbilityBlightedGoldMine",
    "CAbilityEntangledGoldMine",
    "CAbilityEntangle",
    "CAbilityEntangleCargo",
    "AcolyteRingSlot",
    "MineShaft",
]
BASE_FOR_DIFF = "CAbility"
SLOT_WINDOW = 0x360

ORDER_TABLE_VA = 0x6F9ACAA0
ORDER_TABLE_LEN = 0x400

STR_ANCHORS = [
    b"GoldMineOwnDuration",
    b"MineShaft",
    b"CAbilityHarvest.+%d",
    b"Goldminedestroyed",
    b"Goldminelow",
    b"harvest",
    b"autoharvestgold",
    b"autoharvestlumber",
    b"resumeharvesting",
    b"returnresources",
    b"acolyteharvest",
    b"wispharvest",
]

FOURCC = [b"Ahar", b"Ahrv", b"Aaha", b"Awha", b"Agld", b"Alum", b"Artn"]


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

    def read_cstr(va, cap=96):
        off = va2off(va)
        if off is None:
            return "<bad va>"
        raw = blob[off:off + cap].split(b"\0")[0]
        return raw.decode("latin1", "replace")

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
                chdoff = va2off(chd)
                if ctd != td or chdoff is None:
                    continue
                csig, attr, nbase = struct.unpack_from("<III", blob, chdoff)
                bases = []
                for bb in range(min(nbase, 12)):
                    btd = struct.unpack_from("<I", blob, chdoff + 12 + 0x1C * bb)[0]
                    btdoff = va2off(btd)
                    if btdoff is None:
                        continue
                    nm = blob[btdoff + 8:btdoff + 0x60].split(b"\0")[0].decode("latin1", "replace")
                    bases.append(nm if nm.startswith(".?AV") else "<td0x%x>" % btd)
                out.append("    COL=0x%x sig=%d coff=%d cdoff=%d CHD=0x%x nbase=%d bases=%s"
                           % (col, sig, coff, cdoff, chd, nbase, " | ".join(bases)))
                for vt4 in find_ptr(col):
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
                if slots[s] != base[s] and slots[s]:
                    diffs.append((s * 4, base[s], slots[s]))
            out.append("== %s overrides=%d" % (cls, len(diffs)))
            for off, bv, nv in diffs:
                out.append("  +0x%03x base=%s -> self=0x%x"
                           % (off, ("0x%x" % bv) if bv else "----", nv))

    out.append("")
    out.append("## 订单名表邻域（VA 0x%x..+0x%x）" % (ORDER_TABLE_VA, ORDER_TABLE_LEN))
    for i in range(0, ORDER_TABLE_LEN, 4):
        va = ORDER_TABLE_VA + i
        off = va2off(va)
        if off is None:
            continue
        v = struct.unpack_from("<I", blob, off)[0]
        if image_base <= v < img_hi:
            txt = read_cstr(v, 64)
            if txt and all(32 <= ord(c) < 127 for c in txt):
                out.append("  [0x%x]=0x%x -> \"%s\"" % (va, v, txt))
        else:
            txt = read_cstr(va, 48)
            if txt and all(32 <= ord(c) < 127 for c in txt):
                out.append("  inline@0x%x \"%s\"" % (va, txt))

    out.append("")
    out.append("## 串锚")
    for pat in STR_ANCHORS:
        hits = []
        st = 0
        while True:
            i = blob.find(pat, st)
            if i < 0:
                break
            va = off2va(i)
            if va is not None:
                hits.append(va)
            st = i + 1
        # 去重：只留作为串首（前一字节为 0）的站点
        heads = [h for h in hits if read_cstr(h, 4) == pat.decode("latin1", "replace")[:4]]
        out.append("  %-24s hits=%d heads=%s"
                   % (pat.decode("latin1", "replace"), len(hits),
                      ",".join("0x%x" % h for h in heads[:16])))

    out.append("")
    out.append("## 4CC 立即数（.text 命中站点）")
    for cc in FOURCC:
        sites = []
        pat = cc
        st = 0
        while True:
            i = blob.find(pat, st)
            if i < 0:
                break
            va = off2va(i)
            if va is not None:
                sites.append(va)
            st = i + 1
        out.append("  %-6s hits=%d sites=%s"
                   % (cc.decode(), len(sites), ",".join("0x%x" % s for s in sites[:24])))

    text = "\n".join(out) + "\n"
    open(OUT, "w", encoding="utf-8", newline="\n").write(text)
    print("lines=%d digest=%s" % (len(out), hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    sys.exit(main())
