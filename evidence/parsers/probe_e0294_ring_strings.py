# probe_e0294_ring_strings.py v1 — E-0294 glue 安装环键名表与中文文本串源·解析刀
# 任务：①DAT_6fb69420/24/28 定值（FontColor 打包 ARGB 三色族——e0275②「键名表」读法勘正）；
#   ②FUN_6f2b52a0（CScoreScreen 安装环）零桥静态站扫描（E8 目标/键名立即数/DAT 引用形）；
#   ③串源链定谳：环体=字体+颜色装配零 SetText；站文本=FUN_6f2a2540（换行格式+字体引擎
#   测宽+省略号"..."截断）→FUN_6f0aa130 SetText；SS tab 体=FUN_6f0a99a0（CTextFrame::GetText
#   intern，CTextFrame.cpp:0x248）重施加+Ordinal_403 释放=刷新非产源；
#   ④zh-CN 语料档：生效链三 StringList（GlobalStrings/NetworkStrings/DateStrings.fdf，
#   War3Patch 胜出，UTF-8 BOM，CJK 数千字）=glue 屏中文串源语料面（E-0111/E-0246 域）。
# 输入 raw（subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261119041303-e0294a-ring-tables-ztyo.json（read_bytes×2+batch 4 体+xrefs×3）
#   out-20261119042215-e0294b-string-producers-mlo0.json（batch 2 体+xrefs+read_bytes）
#   out-20261119042319-e0294c-strfetch-chain-9rx9.json（batch 4 体+read_bytes+procedure_info）
#   out-20261118103723-e0275f-masterfont-reps-e2pu.json（E-0275 复用：FUN_6f2b52a0 伪码）
# 用法: python -X utf8 probe_e0294_ring_strings.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import probe_e0166_bind55 as p66  # read_effective/explode_tables（E-0130 生效链 0x02/0x08 双解压）

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")
RAWS = [
    "out-20261119041303-e0294a-ring-tables-ztyo.json",
    "out-20261119042215-e0294b-string-producers-mlo0.json",
    "out-20261119042319-e0294c-strfetch-chain-9rx9.json",
    "out-20261118103723-e0275f-masterfont-reps-e2pu.json",
]
RING_VA, RING_LEN = 0x6F2B52A0, 1336  # procedure_info（e0294c）
CALL_TARGETS = {
    0x6F324AD0: "FUN_6f324ad0 版本化名解析",
    0x6F09CE60: "FUN_6f09ce60 SetFont",
    0x6F0AA210: "FUN_6f0aa210 FontColor",
    0x6F02A2F0: "FUN_6f02a2f0 配置高",
    0x6F0BD7C0: "FUN_6f0bd7c0 缩放",
    0x6F0AA0E0: "FUN_6f0aa0e0 数字设字",
    0x6F2C1740: "FUN_6f2c1740 站取器",
    0x6F09EF40: "FUN_6f09ef40 查名",
    0x6F0909C0: "FUN_6f0909c0 建帧",
}
MASTERFONT_VA = 0x6F97756C  # "MasterFont"（E-0275② 63 站锚）
DAT_REFS = {0x6FB69420: "DAT_6fb69420", 0x6FB69424: "DAT_6fb69424", 0x6FB69428: "DAT_6fb69428"}


def load_raw(fn):
    with open(os.path.join(RAW_DIR, fn), encoding="utf-8") as f:
        return json.load(f)


def texts(doc):
    for r in doc.get("results", []):
        res = r.get("result")
        if not res:
            continue
        for c in res.get("content", []):
            if c.get("type") == "text":
                try:
                    yield r["call"], json.loads(c["text"])
                except Exception:
                    pass


def subject_of(nr):
    return ((nr.get("subject") or {}).get("digest") or {}).get("sha256", "")


def batch_items(doc):
    out = {}
    for call, nr in texts(doc):
        if call.get("tool") != "batch_decompile":
            continue
        nrr = nr.get("normalized_result") or nr.get("result")
        for it in (nrr or {}).get("items", []):
            out.setdefault(it.get("address"), it.get("pseudocode") or "")
    return out


def read_bytes_map(doc):
    out = {}
    for call, nr in texts(doc):
        if call.get("tool") != "read_bytes":
            continue
        nrr = nr.get("normalized_result") or nr.get("result")
        if nrr and nrr.get("bytes_hex"):
            out[nrr["address"]] = nrr["bytes_hex"]
    return out


class Pe:
    def __init__(self, path):
        self.bb = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.bb, 0x3C)[0]
        self.base = struct.unpack_from("<I", self.bb, pe + 0x34)[0]
        nsec = struct.unpack_from("<H", self.bb, pe + 6)[0]
        opt = struct.unpack_from("<H", self.bb, pe + 20)[0]
        self.secs = []
        off = pe + 24 + opt
        for _ in range(nsec):
            vsz, va, rsz, ro = struct.unpack_from("<4I", self.bb, off + 8)
            self.secs.append((va, vsz, ro, rsz))
            off += 40

    def va2off(self, va):
        rva = va - self.base
        for sva, vsz, ro, rsz in self.secs:
            if sva <= rva < sva + max(vsz, rsz):
                return ro + (rva - sva)
        return None

    def read_va(self, va, n):
        o = self.va2off(va)
        return None if o is None else self.bb[o:o + n]


def argb(u32):
    return "R=0x%02x G=0x%02x B=0x%02x A=0x%02x" % (u32 >> 24 & 0xFF, u32 >> 16 & 0xFF, u32 >> 8 & 0xFF, u32 & 0xFF)


def scan_ring(bb, va_base):
    """零桥静态站扫描：E8 rel32 直呼目标 + B9 imm32(MOV ECX) 键名 + DAT disp32 引用形。"""
    off = 0
    calls, mov_ecx, dat_refs = [], [], []
    while off < RING_LEN - 5:
        if bb[off] == 0xE8:
            tgt = va_base + off + 5 + struct.unpack("<i", bb[off + 1:off + 5])[0]
            if tgt in CALL_TARGETS:
                calls.append((va_base + off, tgt))
        if bb[off] == 0xB9:
            imm = struct.unpack("<I", bb[off + 1:off + 5])[0]
            if imm == MASTERFONT_VA:
                mov_ecx.append(va_base + off)
        for dva, dname in DAT_REFS.items():
            pat = struct.pack("<I", dva)
            i = bb.find(pat, off, min(off + 8, RING_LEN))
            if i >= 0 and i + 4 <= RING_LEN:
                prev = bb[i - 1] if i else 0
                form = {0x68: "PUSH imm32", 0xB9: "MOV ECX,imm32", 0xB8: "MOV EAX,imm32"}.get(
                    prev, "LEA/other disp32 (prev=0x%02x)" % prev)
                dat_refs.append((va_base + i, dname, form))
        off += 1
    return sorted(set(calls)), sorted(set(mov_ecx)), sorted(set(dat_refs))


def main(install_root, out_txt):
    L = []
    A = lambda cond, msg: L.append(("[PASS] " if cond else "[FAIL] ") + msg)
    pe = Pe(os.path.join(install_root, "Game.dll"))
    A(hashlib.sha256(pe.bb).hexdigest() == GAME_SHA256, "Game.dll sha256 基线 e04d1716…")

    docs = [load_raw(fn) for fn in RAWS]
    for fn, doc in zip(RAWS, docs):
        subs = [s for s in (subject_of(nr) for _, nr in texts(doc)) if s]
        A(len(subs) > 0 and set(subs) == {GAME_SHA256}, "%s subject 逐份钉哈希（%d 份）" % (fn, len(subs)))

    bodies, rb = {}, {}
    for doc in docs:
        bodies.update(batch_items(doc))
        rb.update(read_bytes_map(doc))

    # ── 事实① DAT_6fb69420/24/28＝FontColor 打包 ARGB 三色族 ──────────
    win = rb.get("0x6fb69410", "")
    A(len(win) >= 128, "read_bytes 0x6fb69410 窗 64B 在档")
    d20 = struct.unpack("<I", bytes.fromhex(win[32:40]))[0]
    d24 = struct.unpack("<I", bytes.fromhex(win[40:48]))[0]
    d28 = struct.unpack("<I", bytes.fromhex(rb.get("0x6fb69428", "")[:8]))[0]
    L.append("DAT_6fb69420=0x%08x（%s）" % (d20, argb(d20)))
    L.append("DAT_6fb69424=0x%08x（%s）" % (d24, argb(d24)))
    L.append("DAT_6fb69428=0x%08x（%s）" % (d28, argb(d28)))
    A(d20 == 0xFFFFFFFF, "DAT_6fb69420=0xffffffff 白不透明")
    A(d24 == 0xFFEECC48, "DAT_6fb69424=0xffeecc48 暖白半透明（A=0x48）")
    A(d28 == 0xFFFFDB47, "DAT_6fb69428=0xffffdb47 金黄不透明")
    b = bodies.get("0x6f0aa0e0", "")
    A("FUN_6f0aa130" in b and "0x952fb0" in b.replace("x", "x") or "&DAT_6f952fb0" in b,
      "FUN_6f0aa0e0=Ordinal_578(buf,0x20,DAT_6f952fb0 格式,数字)+FUN_6f0aa130 SetText（数字→文本帧）")
    fmt = pe.read_va(0x6F952FB0, 8)
    L.append("DAT_6f952fb0 格式串=%r" % (fmt.split(b"\x00")[0] if fmt else None))

    # ── 事实② 安装环静态站扫描（零桥）──────────────────────────
    roff = pe.va2off(RING_VA)
    ring = pe.bb[roff:roff + RING_LEN]
    calls, movs, drefs = scan_ring(ring, RING_VA)
    L.append("FUN_6f2b52a0 [0x%x,+0x%x) 静态站：" % (RING_VA, RING_LEN))
    for site, tgt in calls:
        L.append("  CALL @0x%x → %s" % (site, CALL_TARGETS[tgt]))
    for site in movs:
        L.append("  MOV ECX,0x%x \"MasterFont\" @0x%x" % (MASTERFONT_VA, site))
    for site, dname, form in drefs:
        L.append("  %s 引用 @0x%x（%s）" % (dname, site, form))
    n_setfont = sum(1 for _, t in calls if t == 0x6F09CE60)
    n_resolve = sum(1 for _, t in calls if t == 0x6F324AD0)
    n_color = sum(1 for _, t in calls if t == 0x6F0AA210)
    n_numtext = sum(1 for _, t in calls if t == 0x6F0AA0E0)
    n_cfg = sum(1 for _, t in calls if t == 0x6F02A2F0)
    n_scale = sum(1 for _, t in calls if t == 0x6F0BD7C0)
    A(n_setfont == 8 and n_resolve == 8 and len(movs) == 8,
      "八站静态形：MOV ECX \"MasterFont\"×8=解析×8=SetFont×8（e0275②「×8」零桥对合；伪码 4 直呼为折叠形）")
    A(n_cfg == 16 and n_scale == 8, "配置高 FUN_6f02a2f0×16（每站双读：SetName 前高+缩放前高）/缩放 FUN_6f0bd7c0×8")
    A(n_color == 4, "FontColor 静态站=4（每站双 PUSH DAT28/DAT20 分支择一——金/白成对）")
    A(n_numtext == 1 and not any(t in (0x6F09EF40, 0x6F0909C0) for _, t in calls),
      "环体唯一 SetText 形=FUN_6f0aa0e0×1（序号 \"%d\" 设字，station+0x10+1）——描述文本写方在站体 FUN_6f2efb20 非环体")

    # ── 事实③ 串源链 ────────────────────────────────────────
    b = bodies.get("0x6f2c1740", "")
    A("0x6c" in b and "+ 0x1a4" in b.replace("(", " ").replace(")", " ") or "0x1a4" in b,
      "FUN_6f2c1740=站取器（idx*0x6c+*(this+0x1a4)——0x6cB 站记录带）")
    b = bodies.get("0x6f2efb20", "")
    A("DAT_6fb69420" in b and "DAT_6fb69424" in b and "FUN_6f0aa210" in b,
      "FUN_6f2efb20 站体：station+0x2c 门→DAT_6fb69420/24 双色→FUN_6f0aa210")
    A("FUN_6f0aa130" in b and "FUN_6f2a2540" in b and "ScoreScreenPlayer%s" in b,
      "FUN_6f2efb20 文本：FUN_6f2a2540 产串→FUN_6f0aa130 SetText；另 Ordinal_578 \"ScoreScreenPlayer%s\" 名族")
    b = bodies.get("0x6f2e7ed0", "")
    A("ScoreScreenTabButton%d" in b and "ScoreScreenTabText%d" in b and "ScoreScreen%dColumnHeader%d" in b,
      "FUN_6f2e7ed0=SS tab 体（三格式名族+查名显示对，E-0126⑨ 对合）")
    A("FUN_6f0a99a0" in b and "CScoreScreen.cpp" in b and "0x854" in b,
      "FUN_6f2e7ed0：FUN_6f0a99a0(0)→SetText→Ordinal_403(CScoreScreen.cpp:0x854)=重施加刷新非产源")
    b = bodies.get("0x6f0a99a0", "")
    A("0x1e8" in b and "0x1ec" in b and "CTextFrame.cpp" in b and "0x248" in b,
      "FUN_6f0a99a0=CTextFrame::GetText intern（frame+0x1e8/0x1ec，CTextFrame.cpp:0x248）")
    b = bodies.get("0x6f2a2540", "")
    A("FUN_6f2a2300" in b and "FUN_6f17fa90" in b and "0x974f6c" in b.replace("x", "x") or "&DAT_6f974f6c" in b,
      "FUN_6f2a2540=产串体（FUN_6f2a2300 换行格式→FUN_6f17fa90 字体引擎测宽→截断+Ordinal_503(DAT_6f974f6c) 省略号）")
    ell = rb.get("0x6f974f6c", "")
    A(ell.startswith("2e2e2e00"), "DAT_6f974f6c=\"...\"（省略号串，邻串 \"Realizing %s for player %d\"）")
    b = bodies.get("0x6f17fa90", "")
    A("FUN_6f78a220" in b and "FUN_6f0cefa0" in b,
      "FUN_6f17fa90=测宽包装（FUN_6f78a220 求值上下文对+FUN_6f0cefa0 字体引擎——E-0276 采样域+E-0275 字体域交界）")
    b = bodies.get("0x6f2a2300", "")
    A("FUN_6f0cf4f0" in b and "0x600" in b, "FUN_6f2a2300=换行格式化（FUN_6f0cf4f0 状态环+0x600/0x400 缓冲对）")

    # ── 事实④ zh-CN 串档语料面 ────────────────────────────────
    tables = p66.explode_tables()
    STRLISTS = [r"UI\FrameDef\GlobalStrings.fdf", r"UI\FrameDef\NetworkStrings.fdf", r"UI\FrameDef\DateStrings.fdf"]
    total_cjk = 0
    for name in STRLISTS:
        r = p66.read_effective(install_root, name, tables)
        if r is None:
            L.append("  %s ABSENT" % name)
            A(False, "%s 生效链在档" % name)
            continue
        arch, data = r
        txt = data.decode("utf-8-sig", errors="strict")
        keys = re.findall(r"^\s{2,}([A-Z0-9_]+)\s+\"", txt, re.M)
        cjk = sum(1 for ch in txt if 0x4E00 <= ord(ch) <= 0x9FFF)
        total_cjk += cjk
        L.append("  %s 胜出档=%s %dB sha256=%s 键=%d CJK=%d" %
                 (name, arch, len(data), hashlib.sha256(data).hexdigest(), len(keys), cjk))
        A(data[:3] == b"\xef\xbb\xbf" and arch == "War3Patch.mpq",
          "%s=UTF-8 BOM 生效档 War3Patch（zh-CN 本地化档）" % name)
    A(total_cjk > 10000, "三 StringList CJK 总字数 %d（zh-CN 串档语料面成立）" % total_cjk)
    arch, data = p66.read_effective(install_root, STRLISTS[0], tables)
    gtxt = data.decode("utf-8-sig")
    m = re.search(r'^\s{2,}ACCEPT\s+"([^"]*)"', gtxt, re.M)
    A(m is not None and m.group(1) == "接受", "GlobalStrings 键样例 ACCEPT=\"接受\"（zh-CN 值面）")
    m2 = re.search(r'^\s{2,}KEY_BATTLE_NET\s+"([^"]*)"', gtxt, re.M)
    A(m2 is not None and "|CFFFFFFFF" in m2.group(1).upper(),
      "KEY_BATTLE_NET 含 |Cffffffff 色标（E-0111 修饰文法域）：%s" % m2.group(1).encode("unicode_escape").decode()[:40])

    # ── 关键伪码摘录（自足性：消费窗不回读 raw）─────────────────────
    L.append("")
    L.append("== 关键伪码摘录（e0294a/b/c + e0275f 复用 raw）==")
    for addr in ("0x6f2c1740", "0x6f0aa0e0", "0x6f0a99a0", "0x6f17fa90"):
        L.append("----- %s -----" % addr)
        L.append(bodies.get(addr, "(MISSING)").strip())
    for addr, keep in (("0x6f2efb20", "站体头 60 行"), ("0x6f2e7ed0", "tab 体头 46 行"),
                       ("0x6f2a2540", "产串体头 42 行"), ("0x6f2a2300", "换行格式头 30 行")):
        body = (bodies.get(addr) or "").strip().splitlines()
        L.append("----- %s（%s，首 %d 行）-----" % (addr, keep, len(body[:60]) and min(len(body), 60)))
        L.extend(body[:60])
    # FUN_6f2b52a0 环体（e0275f 复用）关键段
    ring_body = None
    for call, nr in texts(docs[3]):
        if call.get("tool") != "procedure_pseudo_code":
            continue
        nrr = nr.get("normalized_result") or nr.get("result")
        s = json.dumps(nrr, ensure_ascii=False)
        if "FUN_6f2b52a0" in s:
            def walk(o):
                if isinstance(o, dict):
                    for v in o.values():
                        yield from walk(v)
                elif isinstance(o, list):
                    for x in o:
                        yield from walk(x)
                elif isinstance(o, str):
                    yield o
            for v in walk(nrr):
                if "FUN_6f2b52a0" in v[:120] and len(v) > 500:
                    ring_body = v
                    break
        if ring_body:
            break
    if ring_body:
        L.append("----- FUN_6f2b52a0 安装环（e0275f 复用伪码全文）-----")
        L.append(ring_body.strip())
    L.append("----- 在库复用锚（零重投）-----")
    L.append("FUN_6f0aa210（e0275c）＝if(frame[0x1f4]!=*p){frame[0x1f4]=*p; frame[0x23c]=1;}——单 dword 打包 FontColor 变值才写+脏")
    L.append("FUN_6f0aa130＝CTextFrame::SetText（e0166④：+0x1e4 长/+0x1e8 intern/+0x1ec 指针+脏位组）")
    L.append("FUN_6f09ce60＝SetFont、FUN_6f324ad0＝版本化名解析、FUN_6f02a2f0＝配置高（E-0275② 域）")
    L.append("FUN_6f090b00＝按名取串原语（E-0246①；本环零调用——串档域在 FDF StringList 装载带 E-0111/E-0246）")

    checks = [x for x in L if x.startswith("[PASS]") or x.startswith("[FAIL]")]
    npass = sum(1 for x in checks if x.startswith("[PASS]"))
    L.insert(0, "E-0294 解析摘要（probe_e0294_ring_strings v1，双跑同哈希）")
    L.insert(1, "raw: " + "; ".join(
        "%s sha256=%s" % (fn, hashlib.sha256(open(os.path.join(RAW_DIR, fn), "rb").read()).hexdigest())
        for fn in RAWS))
    L.append("断言 %d/%d" % (npass, len(checks)))
    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(L) + "\n")
    print("PASS=%d FAIL=%d" % (npass, len(checks) - npass))
    return 0 if npass == len(checks) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
