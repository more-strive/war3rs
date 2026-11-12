# probe_e0209_fdf.py v1 — E-0209 对局 HUD 帧族 FDF 对档（第三层：注册表 39 名 ↔ MPQ 语料）
#   覆盖序=E-0130 CHAIN：War3Patch(8) → War3xLocal(3) → War3x(1) → war3(0)，首个命中的档=生效档
#   （先 grep evidence/parsers/ 复用既有 MPQ 读取探针 probe_e0042_uidref.Mpq——E-0006 双表解密
#   +E-0007 文件密钥/扇区加密链镜像；**mpq list≠全貌，按名 extract**：对每个语料档先读
#   (listfile) 枚举 UI\FrameDef\*.fdf 全集，再逐名抽取）。
#   机械产出：
#     ① 语料面：FrameDef 域 .fdf 全集（四档 listfile 并集），逐档记录 生效源/大小/SHA-256/四档在档性
#     ② 39 名对档：每个注册表名在语料中的 Frame 声明（文件/型/层级/父帧）+ 顶层帧直接子树概要
#     ③ 绑定互证：probe_e0209_cases.py 的 slot55 名锚 × 对应 FDF 帧集逐名核对（类↔FDF 绑定证据）
#   只做字节/文本层对档记录，不写码；确定性输出，python -I 双跑同哈希。
# 用法: python -I probe_e0209_fdf.py <安装根目录> <输出摘要.txt>
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, strip_block_comments
import probe_e22c_explode as ex

# E-0130 explode 深验配方：表区取自 E-0025 时代 raw（e6/e22a），初始位缓冲=byte2（E-0040 勘误）。
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAWDIR = os.path.join(REPO, "evidence", "raw")
E6_RAW = os.path.join(RAWDIR, "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAWDIR, "out-20261110045010-e22a-explode3-eive.json")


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

CORPUS = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "evidence", "summaries", "e0209-hud-fdf.txt")
CASES = os.path.join(os.path.dirname(OUT), "e0209-hud-cases.txt")

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # E-0130 优先序（先命中=生效）

REGISTRY_39 = [
    "AllianceSlot", "AllianceDialog", "ChatDialog", "LogDialog",
    "EscMenuMainPanel", "EscMenuOptionsPanel", "EscMenuSaveGamePanel",
    "GameSaveSplashDialog", "GameResultDialog", "SuspendPlayerSlot", "SuspendDialog",
    "UnresponsiveDialog", "QuestDialog", "QuestListItem", "QuestItemListItem",
    "TimerDialog", "Leaderboard", "Multiboard", "CinematicPanel", "ScriptDialog",
    "ConsoleUI", "UpperButtonBarFrame", "ResourceBarFrame",
    "SimpleInfoPanelUnitDetail", "SimpleInfoPanelBuildingDetail", "SimpleInfoPanelCargoDetail",
    "SimpleInfoPanelIconDamage", "SimpleInfoPanelIconArmor", "SimpleInfoPanelIconRank",
    "SimpleInfoPanelIconFood", "SimpleInfoPanelIconGold", "SimpleInfoPanelIconHero",
    "SimpleInfoPanelIconAlly", "SimpleInfoPanelItemDetail", "SimpleInfoPanelDestructableDetail",
    "SimpleHeroLevelBar", "SimpleProgressIndicator", "SimpleBuildTimeIndicator",
    "SimpleReplayPanel",
]
assert len(REGISTRY_39) == 39

L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


# ── ① 语料面：四档 listfile 并集 ∩ FrameDef\**\*.fdf ──
archs = {}
arc_sha = {}
for label in CHAIN:
    p = os.path.join(CORPUS, label)
    if os.path.exists(p):
        archs[label] = Mpq(p)
        h = hashlib.sha256()
        with open(p, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        arc_sha[label] = h.hexdigest()
    else:
        archs[label] = None
        arc_sha[label] = "档不在语料目录"

TABLES = load_explode_tables()
explode_used = 0

all_names = {}  # lower -> original
lf_state = {}
for label in CHAIN:
    arc = archs[label]
    if arc is None:
        lf_state[label] = "档不在语料目录"
        continue
    data = arc.read("(listfile)")
    if not data:
        lf_state[label] = "(listfile) 读取失败（非 zlib/不在档）"
        continue
    cnt = 0
    for raw in data.split(b"\r\n"):
        s = raw.decode("utf-8", "surrogateescape")
        low = s.lower()
        if low and "framedef" in low and low.endswith(".fdf") and low not in all_names:
            all_names[low] = s
            cnt += 1
    lf_state[label] = "listfile ok（新增 FrameDef fdf %d）" % cnt

A("# E-0209 对局 HUD 帧族 FDF 对档（probe_e0209_fdf.py v1）")
A("# 语料=%s；覆盖序（E-0130）=%s，首个命中的档=生效档" % (CORPUS, " → ".join(CHAIN)))
A("# Mpq 读取复用 probe_e0042_uidref（E-0006 双表解密+E-0007 文件密钥链镜像）；")
A("# War3xLocal 非 zlib 扇区走 E-0025 explode Python 转录（probe_e22c_explode；表区=E-0130 raw e6/e22a；")
A("# 初始位缓冲=byte2 勘误 E-0040）——即 E-0130 深验配方，逐扇区解出后与 E-0007/E-0167 可读档锚互证。")
A("# 四档 SHA-256: " + "; ".join("%s=%s" % (k, v[:16]) for k, v in arc_sha.items()))
A("# 四档 listfile 状态: " + "; ".join("%s=%s" % kv for kv in lf_state.items()))
A("")

# ── 逐档抽取 ──
files = {}  # lower -> dict(name, winner, size, sha, presence{}, text, err)
for low in sorted(all_names):
    name = all_names[low]
    rec = dict(name=name, winner=None, size=None, sha=None, presence={}, text=None, err=None)
    for label in CHAIN:
        arc = archs[label]
        if arc is None:
            continue
        if arc.find(name) is not None:
            rec["presence"][label] = "Y"
            if rec["winner"] is None:
                rec["winner"] = label
                data = arc.read(name)
                if data is None:
                    data = explode_read(arc, name, TABLES)
                    if data is not None:
                        explode_used += 1
                if data is None:
                    rec["err"] = "READ_FAIL(非zlib/explode 亦不可解)"
                else:
                    rec["size"] = len(data)
                    rec["sha"] = sha256_bytes(data)
                    rec["text"] = data.decode("utf-8", "replace")
        else:
            rec["presence"][label] = "-"
    files[low] = rec

A("== ① FrameDef 语料面（四档 listfile 并集 %d 档，生效源+SHA-256） ==" % len(files))
for low in sorted(files):
    r = files[low]
    pres = "".join(r["presence"].get(k, "?") for k in CHAIN)
    A("  %-46s 生效=%-14s %7s  sha=%s  在档[%s]%s" % (
        r["name"], r["winner"] or "-", r["size"] if r["size"] else "-",
        (r["sha"][:16] if r["sha"] else r["err"] or "-"), pres,
        "" if r["winner"] else " （四档均不可抽取）"))
A("   explode 配方解出 %d 档（War3xLocal 非 zlib 扇区）" % explode_used)
A("   （在档列序=%s；Y=在档 -=不在档；sha=生效档内容 SHA-256 前 16 位）" % "/".join(k.replace(".mpq", "") for k in CHAIN))
A("")

# ── 帧树解析 ──
FRAME_RE = re.compile(r'Frame\s+"(\w+)"\s+"([\w.]*)"')
BRACE_RE = re.compile(r'[{}]')


def parse_frames(text):
    """剥注释后按花括号深度记录 Frame 声明：(型, 名, 深度)。"""
    clean = strip_block_comments(text)
    frames = []
    depth = 0
    for m in FRAME_RE.finditer(clean):
        frames.append((m.group(1), m.group(2), depth))
    # 深度按声明出现位置的累计花括号推进（声明行本身不含 {}）
    pos = 0
    depth = 0
    out = []
    events = sorted(
        [(m.start(), 1 if ch == "{" else -1) for m in BRACE_RE.finditer(clean) for ch in [m.group(0)]],
        key=lambda t: t[0])
    ei = 0
    for m in FRAME_RE.finditer(clean):
        while ei < len(events) and events[ei][0] < m.start():
            depth += events[ei][1]
            ei += 1
        out.append((m.group(1), m.group(2), depth))
    return out


frames_by_file = {}
for low, r in files.items():
    if r["text"]:
        frames_by_file[low] = parse_frames(r["text"])

# ── ② 39 名对档 ──
A("== ② 注册表 39 名 ↔ Frame 声明对档 ==")
decl_map = {}  # name -> list of (file, type, depth)
for nm in REGISTRY_39:
    hits = []
    for low in sorted(frames_by_file):
        for (t, n, d) in frames_by_file[low]:
            if n == nm:
                hits.append((files[low]["name"], files[low]["winner"], t, d))
    decl_map[nm] = hits
    if hits:
        for fn, win, t, d in hits:
            A("  %-34s -> %-42s [%s] 型=%s 深度=%d%s" % (
                nm, fn, win, t, d, "（顶层）" if d == 0 else ""))
    else:
        A("  %-34s -> 语料全档无同名 Frame 声明（无自有 FDF 帧——如实登记）" % nm)
A("")

# ── 顶层帧子树概要（39 名中在档者的直接子帧） ──
A("== ③ 顶层帧直接子树概要（生效档声明序） ==")
for nm in REGISTRY_39:
    hits = decl_map[nm]
    if not hits:
        continue
    fn, win, t, d = hits[0]
    low = fn.lower()
    fr = frames_by_file[low]
    # 找到声明 idx，收集其后深度==d+1 且在下一同级帧之前的直接子帧
    idx = next(i for i, x in enumerate(fr) if x[1] == nm and x[2] == d)
    subs = []
    dd = fr[idx][2]
    for (t2, n2, d2) in fr[idx + 1:]:
        if d2 <= dd:
            break
        if d2 == dd + 1:
            subs.append("%s %s" % (t2, n2))
    A("  %-34s 子帧 %d 个: %s" % (nm, len(subs), "; ".join(subs) if subs else "-"))
A("")

# ── ④ slot55 名锚 × 对应 FDF 帧集互证 ──
A("== ④ slot55 名锚 × FDF 帧集互证（类↔FDF 绑定证据） ==")
cur = None
anchors = {}  # class -> [(name, store)]
for ln in open(CASES, encoding="utf-8").read().splitlines():
    m = re.match(r"^== \[\d+\] (\S+) ==$", ln)
    if m:
        cur = m.group(1)
        continue
    m = re.match(r"^  slot55 [0-9a-f]+\(\d+B\): '([^']+)' -> (.+)$", ln)
    if m and cur:
        anchors.setdefault(cur, []).append((m.group(1), m.group(2)))
all_frames = {}
for low, fr in frames_by_file.items():
    for (t, n, d) in fr:
        all_frames.setdefault(n, set()).add(files[low]["name"])
tot = ok = 0
for cls in REGISTRY_39:
    lst = anchors.get(cls) or []
    if not lst:
        continue
    hits = decl_map.get(cls) or []
    fdf = hits[0][0] if hits else None
    names_in_fdf = set(n for (t, n, d) in frames_by_file.get(fdf.lower(), [])) if fdf else set()
    row = []
    for nm, st in lst:
        tot += 1
        hit = nm in names_in_fdf
        if hit:
            ok += 1
        row.append("%s%s" % (nm, "" if hit else "〔不在 %s〕" % (fdf or "语料")))
    A("  %-30s FDF=%s：%s" % (cls, fdf or "-", "; ".join(row)))
A("  互证合计: %d/%d 名锚在其类对应 FDF 帧集内" % (ok, tot))
A("")

# ── ⑤ 抽取正确性锚（既有 E-ID 可读档哈希 + E-0166 生效档事实互证） ──
A("== ⑤ 抽取正确性锚（对既有 E-ID 哈希/事实互证） ==")
ANCHORS = [  # (语料路径, 生效档预期, sha 前 12 或 None, 出现文本或 None, 锚来源)
    (r"UI\FrameDef\UI\GameSaveSplashDialog.fdf", "War3Patch.mpq", "bfc61dd205cf", None, "E-0007/E-0130/E-0165"),
    (r"UI\FrameDef\UI\EscMenuMainPanel.fdf", "War3Patch.mpq", "867070f699d3", None, "E-0130/E-0167"),
    (r"UI\FrameDef\UI\EscMenuOptionsPanel.fdf", "War3Patch.mpq", "508006566341", None, "E-0130/E-0167"),
    (r"UI\FrameDef\UI\EscMenuSaveGamePanel.fdf", "War3Patch.mpq", "17f03b83046a", None, "E-0130/E-0167"),
    (r"UI\FrameDef\UI\GameResultDialog.fdf", "War3Patch.mpq", "82e91d7f3346", None, "E-0130/E-0177"),
    (r"UI\FrameDef\Glue\Loading.fdf", "War3xLocal.mpq", "ae5ed0b09aa6", 'IncludeFile "UI\\FrameDef\\Glue\\StandardTemplates.fdf"', "本刀新事实：Loading.fdf 有 War3xLocal 变体（同长 4114B、内容异；war3 副本=E-0007 bd3d037d8982 单独核对）"),
    (r"UI\FrameDef\UI\AllianceDialog.fdf", "War3xLocal.mpq", None, 'Frame "DIALOG" "AllianceDialog"', "E-0007 war3 档 3863B"),
    (r"UI\FrameDef\UI\LeaderBoard.fdf", "War3Patch.mpq", "2bce09f9b4af", None, "E-0007"),
    (r"UI\FrameDef\UI\SimpleInfoPanel.fdf", "War3xLocal.mpq", None, None, "E-0166 生效档勘正面（War3xLocal 非 zlib）"),
    (r"UI\FrameDef\Glue\SinglePlayerMenu.fdf", "War3xLocal.mpq", None, "CustomCampaignButton", "E-0166 生效档事实（44 声明增 CustomCampaignButton 族）"),
    (r"UI\FrameDef\Glue\ScoreScreen.fdf", "War3xLocal.mpq", None, "TeamColor", "E-0166 生效档事实（SS 80 声明增 TeamColor 族）"),
]
# war3 副本单独核对（Loading.fdf 生效档=War3xLocal 变体，E-0007 锚在 war3 副本上）
war3_arc = archs["war3.mpq"]
war3_loading = war3_arc.read("UI\\FrameDef\\Glue\\Loading.fdf")
ck(war3_loading is not None and hashlib.sha256(war3_loading).hexdigest().startswith("bd3d037d8982"),
   "Loading.fdf war3 副本=E-0007 锚 bd3d037d8982（实=%s）" % (
       hashlib.sha256(war3_loading).hexdigest()[:12] if war3_loading else "None"))
A("  UI\\FrameDef\\Glue\\Loading.fdf war3 副本: sha=%s〔E-0007 bd3d037d8982〕；生效档=War3xLocal 变体（见①表）" % (
    hashlib.sha256(war3_loading).hexdigest()[:12] if war3_loading else "None"))
for sp, winner, sha12, contain, src in ANCHORS:
    r = files.get(sp.lower())
    okk = r is not None and r["winner"] == winner
    if okk and sha12:
        okk = (r["sha"] or "").startswith(sha12)
    if okk and contain:
        okk = contain in (r["text"] or "")
    ck(okk, "锚 %s（%s）生效=%s sha=%s" % (sp, src, r["winner"] if r else "?", (r["sha"] or "")[:12] if r else "?"))
    A("  %s: 生效=%s sha=%s 含'%s' %s〔%s〕" % (
        sp, r["winner"] if r else "?", (r["sha"] or "")[:12] if r else "?", contain or "-",
        "OK" if okk else "FAIL", src))
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
