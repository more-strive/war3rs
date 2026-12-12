# -*- coding: utf-8 -*-
"""R287 树纹理源面扫描探针（键 32/34 纹理文件源定谳；确定性读数输出）。

读数：
  G1  War3.mpq (listfile) 树模型族枚举（AshenTree/NorthrendTree 全变体三季型）。
  G2  非 .mdx 树相关文件＝ReplaceableTextures 树纹理族（AshenvaleTree/BarrensTree/
      FelwoodTree blp 在档；NorthrendTree blp 目录缺席）。
  G3  AshenvaleTree\AshenTree.blp 资产读 OK（87,864 B）＋Blight 变体（109,684 B）。
  G4  Barrens/Felwood 族 blp 在档读 OK（族域全谱）。
  G5  树模型同目录同名/近名纹理路径全 miss（ AshenTree2S.blp/.tga 等——占位键无
      同目录文件＝键注册制而非同目录文件制）。
"""
import io
import os
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", "evidence", "parsers"))
from probe_e0042_uidref import Mpq  # noqa: E402

BASE = os.path.join("testdata", "WarcraftIIIFrozenThrone")
SEP = chr(92)
ASHEN_BLP = SEP.join(["ReplaceableTextures", "AshenvaleTree", "AshenTree.blp"])
ASHEN_BLIGHT = SEP.join(["ReplaceableTextures", "AshenvaleTree", "AshenTreeBlight.blp"])
BARRENS_BLP = SEP.join(["ReplaceableTextures", "BarrensTree", "BarrensTree.blp"])
FELWOOD_BLP = SEP.join(["ReplaceableTextures", "AshenvaleTree", "FelwoodTree.blp"])
TREE_DIRS = ["AshenTree", "NorthrendTree"]

CHECKS = []


def check(name, ok):
    CHECKS.append((name, bool(ok)))
    print("[{}] {}".format("PASS" if ok else "FAIL", name))


def main():
    war3 = Mpq(os.path.join(BASE, "War3.mpq"))
    lf = war3.read("(listfile)").replace(b"\r", b"\n").split(b"\n")
    entries = [e.decode("utf-8", "replace") for e in lf]

    # G1 树模型族三季型枚举
    tree_mdx = [s for s in entries if s.lower().endswith(".mdx") and "ashentree" in s.lower()]
    check("G1 ashentree mdx count==30 (0..9 x plain/S/D)", len(tree_mdx) == 30)
    print("  e.g.", tree_mdx[0] if tree_mdx else "-")

    # G2 非 mdx 树相关＝ReplaceableTextures 族
    non_mdx = [s for s in entries if "ashentree" in s.lower() and not s.lower().endswith(".mdx")]
    check(
        "G2 non-mdx tree entries == ReplaceableTextures\\AshenvaleTree\\{AshenTree,AshenTreeBlight}.blp",
        sorted(non_mdx) == sorted([ASHEN_BLP, ASHEN_BLIGHT]),
    )
    for s in sorted(non_mdx):
        print("  ", s)

    # G3 Ashenvale blp 读 OK＋尺寸钉值
    b = war3.read(ASHEN_BLP)
    check("G3 AshenTree.blp read OK size==87864", len(b) == 87864)
    bb = war3.read(ASHEN_BLIGHT)
    check("G3 AshenTreeBlight.blp read OK size==109684", len(bb) == 109684)

    # G4 族域全谱（Barrens/Felwood）
    try:
        b4 = war3.read(BARRENS_BLP)
        check("G4 BarrensTree.blp read OK", len(b4) > 0)
    except Exception as e:
        check("G4 BarrensTree.blp read OK", False)
        print("  ", e)
    try:
        b4 = war3.read(FELWOOD_BLP)
        check("G4 FelwoodTree.blp read OK", len(b4) > 0)
    except Exception as e:
        check("G4 FelwoodTree.blp read OK", False)
        print("  ", e)

    # G5 树模型同目录近名纹理全 miss（键注册制非同目录文件制）
    probes = [
        SEP.join(["Doodads", "Terrain", "AshenTree", "AshenTree2S.blp"]),
        SEP.join(["Doodads", "Terrain", "AshenTree", "AshenTree2S.tga"]),
        SEP.join(["Doodads", "Terrain", "AshenTree", "AshenTree.blp"]),
        SEP.join(["Doodads", "Terrain", "AshenTree", "AshenTree2.blp"]),
        SEP.join(["Doodads", "Terrain", "AshenTree", "AshenTree0.blp"]),
    ]
    all_miss = True
    for c in probes:
        try:
            b = war3.read(c)
            if b is None:
                print("  miss(None):", c)
            else:
                all_miss = False
                print("  unexpected hit:", c, len(b), "B")
        except Exception:
            print("  miss(raise):", c)
    check("G5 tree-dir near-name texture probes all miss", all_miss)

    total = len(CHECKS)
    passed = sum(1 for _, ok in CHECKS if ok)
    print("SUMMARY {}/{} PASS".format(passed, total))


if __name__ == "__main__":
    main()
