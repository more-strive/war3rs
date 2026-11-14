# probe_hudbd_corpus.py v1 — HUD 0-quads 归因刀（TR-GLUE/TR-RENDER 交界）语料面：
#   ① EscMenuTemplates.fdf 按钮模板族全文（EscMenuButtonTemplate/EscMenuControlBackdropTemplate
#      ——ControlBackdrop 属性在模板中的用法）
#   ② 全语料 FrameDef 档普查：DIALOG 声明是否带 SetPoint/SetAllPoints/Width/Height
#      （slot55 居中锚 FDF 缺位的面级判定：是全族缺位还是逐屏特例）
#   ③ DialogBackdrop/ControlBackdrop 属性逐档出现清单（哪些档用、值指向什么名字）
#   ④ BACKDROP 帧声明几何声明普查（SetPoint/SetAllPoints/Width/Height 有无）
#   复用：probe_e0042_uidref.Mpq（E-0006 双表解密+E-0007 扇区链）+ probe_e22c_explode
#   （E-0025/E-0040 byte2 勘误形，explode_read=probe_e0209_fdf 同源复制）+ E-0130 CHAIN。
#   确定性输出，python -I 双跑同哈希。
# 用法: python -I probe_hudbd_corpus.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, strip_block_comments
import probe_e22c_explode as ex

# probe_e0209_fdf 同源配方（其脚本无 __main__ 守卫，不 import；explode_read/表区/base_name 复制）：
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAWDIR = os.path.join(REPO, "evidence", "raw")
E6_RAW = os.path.join(RAWDIR, "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAWDIR, "out-20261110045010-e22a-explode3-eive.json")
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # E-0130 优先序


def load_explode_tables():
    b90 = ex.hex_of(E6_RAW, 4)[:0x40]
    bd0 = ex.hex_of(E6_RAW, 5)[:0x40]
    c10 = ex.hex_of(E6_RAW, 6)[:0x10]
    c20 = ex.hex_of(E6_RAW, 7)[:0x20]
    c40z = ex.hex_of(E6_RAW, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(E6_RAW, 9)[:0x100]
    d60 = ex.hex_of(E22_RAW, 1)[:0x200]
    return (b90, bd0, c10, c20, c40, c50, c60, d60)


def base_name(name):
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def explode_read(arc, name, tables):
    """probe_e0042.Mpq.read 的 0x08 explode 支路（E-0025 Python 转录 + E-0040 buf=payload[2]）。"""
    bi = arc.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", arc.bb, bi * 16)
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    key = arc.c.hash_string(base_name(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    arc.f.seek(off)
    raw = bytearray(arc.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        arc.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            arc.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(tables, data[1:])
        # E-0040 勘误：初始位缓冲=payload[2]（=data[3]，marker 后第 3 字节）
        d.buf = data[3] if len(data) > 3 else 0
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None


CORPUS = sys.argv[1] if len(sys.argv) > 1 else os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(REPO, "evidence", "summaries", "hudbd-corpus.txt")

CK = {"pass": 0, "fail": 0}
L = []


def A(s):
    L.append(s)


def ck(cond, msg):
    CK["pass" if cond else "fail"] += 1
    print(("PASS " if cond else "FAIL ") + msg)


A("# probe_hudbd_corpus.py — HUD 0-quads 归因刀语料面（DIALOG/BACKDROP 几何声明普查+按钮模板全文）")
A("# 语料=%s；覆盖序（E-0130）=%s，首个命中的档=生效档" % (os.path.abspath(CORPUS), " → ".join(CHAIN)))
A("")

# ── 装载四档（probe_e0209_fdf 同法：Mpq(path)） ──
TABLES = load_explode_tables()
archs = {}
for label in CHAIN:
    p = os.path.join(CORPUS, label)
    if os.path.exists(p):
        archs[label] = Mpq(p)
    else:
        archs[label] = None
ck(sum(1 for v in archs.values() if v) == 4, "四档 Mpq 装载完成")


def read_eff(arc, name):
    data = arc.read(name)
    if data:
        return data
    return explode_read(arc, name, TABLES)


# ── 生效链抽取全部 FrameDef 档（先命中=生效） ──
files = {}
for label in CHAIN:
    arc = archs[label]
    if arc is None:
        continue
    lst = arc.read("(listfile)")
    if not lst:
        lst = explode_read(arc, "(listfile)", TABLES)
    if not lst:
        continue
    for nm in lst.decode("utf-8", "replace").replace("\r", "").split("\n"):
        nm = nm.strip().strip(";")
        if not nm.lower().endswith(".fdf"):
            continue
        data = read_eff(arc, nm)
        key = nm.lower().replace("/", "\\")
        if key not in files and data:
            files[key] = {"name": nm, "winner": label, "data": data,
                          "sha": hashlib.sha256(data).hexdigest(),
                          "text": strip_block_comments(data.decode("utf-8", "replace"))}
ck(len(files) >= 80, "FrameDef 档全集 ≥80（实测 %d；E-0209 事实⑤=86）" % len(files))

# ── ① EscMenuTemplates.fdf 生效档全文 ──
A("== ① EscMenuTemplates.fdf 生效档全文（按钮/背板模板域） ==")
esc = None
for k in files:
    if k.endswith("escmenutemplates.fdf"):
        esc = files[k]
        break
ck(esc is not None, "EscMenuTemplates.fdf 生效档在链（winner=%s）" % (esc["winner"] if esc else "?"))
if esc:
    A("   winner=%s size=%d sha256=%s" % (esc["winner"], len(esc["data"]), esc["sha"]))
    A("   ---- 全文（去块注释） ----")
    for line in esc["text"].split("\n"):
        A("   | " + line.rstrip())
A("")

# ── ② DIALOG 声明几何普查（全语料） ──
frame_re = re.compile(r'\s*Frame\s+"([^"]+)"\s+"([^"]+)"')
A("== ② 全语料 DIALOG 声明几何普查（顶层 DIALOG 块窗内 SetPoint/SetAllPoints/Width/Height/DialogBackdrop） ==")
dialog_rows = []
for key in sorted(files):
    lines = files[key]["text"].split("\n")
    starts = []
    for i, ln in enumerate(lines):
        m = frame_re.match(ln)
        if m:
            starts.append((i, m.group(1), m.group(2)))
    for idx, (i, ftype, fname) in enumerate(starts):
        if ftype.upper() != "DIALOG":
            continue
        end = starts[idx + 1][0] if idx + 1 < len(starts) else len(lines)
        win = "\n".join(lines[i:end])
        has_sp = "SetPoint" in win
        has_sap = "SetAllPoints" in win
        w = re.search(r'\bWidth\s+([0-9.]+f?)', win)
        h = re.search(r'\bHeight\s+([0-9.]+f?)', win)
        db = re.search(r'\bDialogBackdrop\s+"([^"]+)"', win)
        dialog_rows.append((key, fname, has_sp, has_sap, w.group(1) if w else None,
                            h.group(1) if h else None, db.group(1) if db else None))
A("   档 | DIALOG 名 | SetPoint | SetAllPoints | Width | Height | DialogBackdrop")
for key, fname, has_sp, has_sap, w, h, db in dialog_rows:
    A("   %s | %s | %s | %s | %s | %s | %s" % (
        key.split("\\")[-1], fname, "Y" if has_sp else "-", "Y" if has_sap else "-",
        w or "-", h or "-", db or "-"))
n_sp = sum(1 for r in dialog_rows if r[2])
n_sap = sum(1 for r in dialog_rows if r[3])
n_wh = sum(1 for r in dialog_rows if r[4] or r[5])
n_db = sum(1 for r in dialog_rows if r[6])
A("   合计 DIALOG 顶层声明=%d；带 SetPoint=%d；带 SetAllPoints=%d；带 Width/Height=%d；带 DialogBackdrop=%d" % (
    len(dialog_rows), n_sp, n_sap, n_wh, n_db))
A("")

# ── ③ DialogBackdrop/ControlBackdrop 属性逐档出现清单 ──
A("== ③ DialogBackdrop / Control*Backdrop 属性逐档出现（档→值清单） ==")
for attr in ("DialogBackdrop", "ControlBackdrop", "ControlPushedBackdrop",
             "ControlDisabledBackdrop", "ControlDisabledPushedBackdrop"):
    pat = re.compile(r'\b%s\s+"([^"]+)"' % attr)
    hits = []
    for key in sorted(files):
        vals = pat.findall(files[key]["text"])
        if vals:
            hits.append((key.split("\\")[-1], vals))
    A("   %s：%d 档命中" % (attr, len(hits)))
    for fn, vals in hits:
        A("     %s → %s" % (fn, "; ".join(vals[:8]) + ("…" if len(vals) > 8 else "")))
A("")

# ── ④ BACKDROP 帧声明几何普查 ──
A("== ④ BACKDROP 帧声明几何普查（全语料：SetPoint/SetAllPoints/Width/Height 有无） ==")
bd_tot = bd_sp = bd_sap = bd_wh = 0
bd_rows = []
for key in sorted(files):
    lines = files[key]["text"].split("\n")
    starts = []
    for i, ln in enumerate(lines):
        m = frame_re.match(ln)
        if m:
            starts.append((i, m.group(1), m.group(2)))
    for idx, (i, ftype, fname) in enumerate(starts):
        if ftype.upper() != "BACKDROP":
            continue
        end = starts[idx + 1][0] if idx + 1 < len(starts) else len(lines)
        win = "\n".join(lines[i:end])
        has_sp = "SetPoint" in win
        has_sap = "SetAllPoints" in win
        w = re.search(r'\bWidth\s+([0-9.]+f?)', win)
        h = re.search(r'\bHeight\s+([0-9.]+f?)', win)
        bd_tot += 1
        bd_sp += 1 if has_sp else 0
        bd_sap += 1 if has_sap else 0
        bd_wh += 1 if (w or h) else 0
        if has_sp or has_sap or w or h:
            bd_rows.append((key.split("\\")[-1], fname, has_sp, has_sap,
                            w.group(1) if w else None, h.group(1) if h else None))
A("   BACKDROP 声明总数=%d；带 SetPoint=%d；带 SetAllPoints=%d；带 Width/Height=%d" % (
    bd_tot, bd_sp, bd_sap, bd_wh))
A("   带几何声明的 BACKDROP（前 40 行）：")
for fn, fname, has_sp, has_sap, w, h in bd_rows[:40]:
    A("     %s | %s | SetPoint=%s SetAllPoints=%s W=%s H=%s" % (
        fn, fname, has_sp, has_sap, w or "-", h or "-"))
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
