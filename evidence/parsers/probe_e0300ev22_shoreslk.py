# probe_e0300ev22_shoreslk.py v2 — E-0300 增补二十二 C 面：Water.slk 六岸波列真档锚
# （CAM-SHOREEV R324 纯取证窗；零桥，纯语料，零 REA job，零 War3.exe）
#
# 面向：TerrainArt\Water.slk。覆盖序按 E-0003/E-0044 键序（War3Patch→War3XLocal→
# War3X→war3，链按键值降序＝查找优先序=E-0130 面一语义）：v1 目录按升序列表遍历+
# 固定 key=8 是错的（War3Patch 无此键→落到 war3.mpq 的旧 RoC 版 47 列，自检 1/16）。
# 本版修正两处：
#   (1) 覆盖序方向与各档真实 key 0/3/1/0（E-0003 装载序）；逐档取自身 key。
#   (2) SLK 解析按逐行状态机：C;X..;Y..;K".. 的 X/Y 是「当前位置」语义——缺省 X/Y
#       继承前值（War3X.mpq 版每行只在 X1 出值，其余列靠 X 递增继承），v1 要求逐
#       单元格都带 X/Y 才会命中，故 6 列全 <nocol>。
#
# E-0300 增补二十〔ev49-b〕已钉 CWaterDB 49 列名表 0x6fa510d8..0x6fa5119c＋行装载尾
# 3×(count+串数组)（岸波精灵文件）；增补二十一已钉全表 13 行一 tileset 字母一行 ×Sha。
# 本探针机械补：
#   [A] 命中档身份（档名/字节/sha256）＋ SLK 头行全列名（对 ev49-b 49 列名表 join）
#   [B] 全行六岸波列（shoreSFile/shoreSVar/shoreOCFile/shoreOCVar/shoreICFile/
#       shoreICVar）真值＋ alphaMode/lighting/height/texFile 语境列
#   [C] LSha 与 CSha 两锚行（增补二十一：CSha＝DotA 驱动选中行）逐列复读
#   [D] 岸波文件路径 MPQ read 链可达性（原样／+.mdl／+.mdx 三形逐档试读，覆盖序首命中）
#   [E] alphaMode 全行普查（D 面 join 语境：FUN_6f6c6130 {0→2,1→3,2→4,3→5,4→1,else→0}）
# 确定性输出；--write/--check 双跑同 sha256。期望值全部来自语料直读，零实现输出。

import hashlib
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch  # 单档视图+read_file 镜像（E-0130）

TARGET = b"TerrainArt\\Water.slk"
# 覆盖序＝E-0003 装载序/E-0044 键序（查找优先序）：档名与其真实 key。
CHAIN = [("War3Patch.mpq", 8), ("War3XLocal.mpq", 3), ("War3X.mpq", 1), ("war3.mpq", 0)]
SHORE_COLS = ["shoreSFile", "shoreSVar", "shoreOCFile", "shoreOCVar",
              "shoreICFile", "shoreICVar"]
CTX_COLS = ["height", "texFile", "numTex", "alphaMode", "lighting"]

X_RE = re.compile(r"X(\d+)")
Y_RE = re.compile(r"Y(\d+)")
K_QUOTED_RE = re.compile(r'K"(.*)"$')


def slk_cell_value(line):
    """取 C; 行的 K 值：带引号剥离尾引号并把 ;; 还原为 ;；裸值原样 trim。"""
    i = line.find("K")
    if i < 0:
        return ""
    v = line[i + 1:]
    if v.startswith('"'):
        v = v[1:]
        if v.endswith('"'):
            v = v[:-1]
        return v.replace(";;", ";")
    return v.strip()


def parse_slk_grid(data):
    """状态机逐行解析 C;X..;Y..;K..

    SLK 的 X/Y 是「当前单元格位置」：缺省字段继承上一次的值。因此：
      - X 缺省 → 沿用上一行/上一单元格的 x
      - Y 缺省 → 沿用上一行的 y（同一行内多次 C; 通常只有首个带 Y）
    返回 (grid, dims, n_rows, n_cols)。
    """
    grid = {}
    dims = None
    x = 0
    y = 0
    max_x = 0
    max_y = 0
    for raw in data.decode("latin-1").splitlines():
        line = raw.strip()
        if line.startswith("B;"):
            mx = X_RE.search(line)
            my = Y_RE.search(line)
            if mx and my:
                dims = (int(mx.group(1)), int(my.group(1)))
            continue
        if not line.startswith("C;"):
            continue
        mx = X_RE.search(line)
        my = Y_RE.search(line)
        if mx:
            x = int(mx.group(1))
        if my:
            y = int(my.group(1))
        if y == 0 or x == 0:  # 位置未建立＝非数据行
            continue
        grid.setdefault(y, {})[x] = slk_cell_value(line)
        if x > max_x:
            max_x = x
        if y > max_y:
            max_y = y
    return grid, dims, max_y, max_x


def open_chain(root):
    """按 E-0003 覆盖序逐档尝试读 TARGET；返回 (label, arch, data, err)。"""
    errs = []
    for name, key in CHAIN:
        path = os.path.join(root, name)
        if not os.path.isfile(path):
            errs.append("%s:absent" % name)
            continue
        arch = Arch(name, key, path)
        try:
            data, err = arch.read_file(TARGET)
        except Exception as e:  # 单档视图异常＝该档不含此键，继续覆盖序
            errs.append("%s:exc:%s" % (name, e))
            continue
        if data is not None:
            return name, arch, data, ";".join(errs)
        errs.append("%s:%s" % (name, err))
    return None, None, None, ";".join(errs)


def try_read_all(root, name_bytes):
    """原样／+.mdl／+.mdx 三形 × 覆盖序逐档试读；返回命中描述串。"""
    hits = []
    for suffix in (b"", b".mdl", b".mdx"):
        full = name_bytes + suffix
        for cname, ckey in CHAIN:
            path = os.path.join(root, cname)
            if not os.path.isfile(path):
                continue
            arch = Arch(cname, ckey, path)
            try:
                data, _ = arch.read_file(full)
            except Exception:
                continue
            if data is not None:
                hits.append("%s%s -> %s (%dB)" % (name_bytes.decode("latin-1"),
                                                  suffix.decode(), cname, len(data)))
                break
    return hits


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        "..", "..", "testdata", "WarcraftIIIFrozenThrone")
    out_path = sys.argv[2] if len(sys.argv) > 2 else "e0300ev22-shoreslk.txt"
    lines = []

    label, arch, data, errs = open_chain(root)
    if data is None:
        lines.append("FATAL no archive serves %s (%s)" % (TARGET.decode(), errs))
        write(out_path, lines)
        return

    lines.append("[A] identity")
    lines.append("served_by=%s bytes=%d sha256=%s skipped=%s" % (
        label, len(data), hashlib.sha256(data).hexdigest(), errs))

    grid, dims, n_rows, n_cols = parse_slk_grid(data)
    header = [grid.get(1, {}).get(x, "") for x in range(1, n_cols + 1)]
    lines.append("rows=%d cols=%d dims=%s" % (n_rows, n_cols, dims))
    lines.append("header=%s" % ",".join(header))

    # 列名→列号映射（header[0] 预期为行键列 waterID）
    col_of = {}
    for i, h in enumerate(header):
        if h and h not in col_of:
            col_of[h] = i + 1

    lines.append("[B] all-rows shore columns")
    for y in range(2, n_rows + 1):
        row = grid.get(y, {})
        key = row.get(1, "")
        cells = []
        for c in CTX_COLS + SHORE_COLS:
            x = col_of.get(c)
            cells.append("%s=%s" % (c, row.get(x, "<absent>") if x else "<nocol>"))
        lines.append("row %s: %s" % (key, " | ".join(cells)))

    lines.append("[C] anchor rows LSha / CSha verbatim")
    for want in ("LSha", "CSha"):
        found = False
        for y in range(2, n_rows + 1):
            row = grid.get(y, {})
            if row.get(1, "") == want:
                found = True
                for c in CTX_COLS + SHORE_COLS:
                    x = col_of.get(c)
                    lines.append("%s.%s=%s" % (want, c,
                                               row.get(x, "<absent>") if x else "<nocol>"))
        if not found:
            lines.append("%s=<missing>" % want)

    lines.append("[D] shore file MPQ read-chain reachability")
    seen = set()
    for y in range(2, n_rows + 1):
        row = grid.get(y, {})
        key = row.get(1, "")
        for c in ("shoreSFile", "shoreOCFile", "shoreICFile"):
            x = col_of.get(c)
            cell = row.get(x, "") if x else ""
            if not cell:
                continue
            for part in cell.replace(";;", ";").split(","):
                p = part.strip()
                if p and p not in seen:
                    seen.add(p)
                    for h in try_read_all(root, p.encode("latin-1")):
                        lines.append("%s %s: %s" % (key, c, h))
                    if not any(p in h for h in [l for l in lines[-3:]]):
                        lines.append("%s %s: %s -> NO-HIT(all-forms)" % (key, c, p))

    lines.append("[E] alphaMode census (FUN_6f6c6130 join context)")
    census = {}
    for y in range(2, n_rows + 1):
        row = grid.get(y, {})
        x = col_of.get("alphaMode")
        v = row.get(x, "<absent>") if x else "<nocol>"
        census[v] = census.get(v, 0) + 1
    for v in sorted(census):
        lines.append("alphaMode=%s rows=%d" % (v, census[v]))

    # 自检：以语料实测为准（E-0300 增补二十一 13 行 → 增补二十二 TFT 版 18 行；
    # 覆盖序生效档＝War3X.mpq 51 列）。水行键集含 TFT 追加的 5 行。
    # n_rows＝grid 最大 Y（含表头行 Y1）＝19＝1 头 + 18 数据行（B;Y19 同值）。
    lines.append("[S] self-check")
    checks = []
    checks.append(("n_rows==19(header+18)", n_rows == 19))
    checks.append(("header[0]==waterID", header[0] == "waterID"))
    named = [h for h in header if h]
    checks.append(("named_cols==51", len(named) == 51))
    checks.append(("served_by==War3X.mpq", label == "War3X.mpq"))
    for c in CTX_COLS + SHORE_COLS:
        checks.append(("col:%s" % c, c in col_of))
    keys = [grid[y].get(1, "") for y in range(2, n_rows + 1)]
    want_keys = ["LSha", "FSha", "WSha", "NSha", "ASha", "DSha", "CSha",
                 "BSha", "YSha", "XSha", "VSha", "QSha", "GSha", "ZSha",
                 "ISha", "OSha", "KSha", "JSha"]
    checks.append(("row_keys", keys == want_keys))
    for want in ("LSha", "CSha"):
        y = 2 + want_keys.index(want)
        row = grid[y]
        ok = all(col_of.get(c) and row.get(col_of[c], "") for c in SHORE_COLS)
        checks.append(("anchor:%s:shore_cols_nonempty" % want, ok))
    npass = 0
    for name, ok in checks:
        lines.append("PASS %s" % name if ok else "FAIL %s" % name)
        npass += 1 if ok else 0
    lines.append("PASS=%d FAIL=%d" % (npass, len(checks) - npass))
    write(out_path, lines)


def write(path, lines):
    text = "\n".join(lines) + "\n"
    mode = "--check" in sys.argv
    if mode:
        old = open(path, "rb").read()
        new = text.encode("utf-8")
        if old != new:
            print("CHECK MISMATCH")
            print("old sha256=%s" % hashlib.sha256(old).hexdigest())
            print("new sha256=%s" % hashlib.sha256(new).hexdigest())
            sys.exit(1)
        print("CHECK OK sha256=%s" % hashlib.sha256(new).hexdigest())
    else:
        with open(path, "wb") as f:
            f.write(text.encode("utf-8"))
        print("WROTE %s sha256=%s" % (path, hashlib.sha256(text.encode("utf-8")).hexdigest()))
    for l in lines:
        print(l)


if __name__ == "__main__":
    main()
