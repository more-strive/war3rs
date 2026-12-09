# -*- coding: utf-8 -*-
"""
menu-ev10-static-corpus.py — MENU-EV10（E-0334 增补，2026-12-09）静态字节钉＋4-MPQ 语料全量普查
承接 E-0334「增补（MENU-EV9）」未决①②③三项清账：
  §0 目标二进制（War3.exe / Game.dll）身份锚
  §1 问① ChatFonts 字体链静态钉（FUN_6f2a1f40 全 0x45 字节体＋FUN_6f2a1ee0 "ChatFont%u" 键构造＋
        ChatFontCount 壳＋ChatFontDisplayName 键构造＋slot-0xd 键名 cell 表＋恰 7 调用站＋
        ChatFontEnabled/ChatFontCount 消费者普查）
  §2 问① 语料面：四档 MPQ 字体在档性＋可读集边界＋可读两件（dffn_b31/DFHeiMd）SFNT/cmap
        全点覆盖位级
  §3 问② 语料面：UI\\MiscUI.txt [FontHeights] 四版本全谱键清单＋生效链逐值＋版本 diff
  §4 问② 静态面：槽 0xd 读原语三件（FUN_6f02a420 字串／FUN_6f02a2f0 浮点／FUN_6f02a380 浮点）
        真字节＋缺键缺省语义＋FUN_6f02a2f0 全调用站 key 提取与 [FontHeights] 消费表（代码请求键
        ∩/△ 语料键对称差收口）
  §5 问③ CTimerTextFrame 定谳：双 vtable 完整 MSVC RTTI（COL/TD/CHD/BCA 九基类链，次表＝+0xb4
        CLayoutFrame）＋对 CTextFrame 基表恰 2 槽覆写＋工厂 0x6f025e90／ctor FUN_6f289140／dtor
        FUN_6f289f20／删除析构 0x6f28b090／this-调整器带＋语料 TIMERTEXT 帧全普查
用法：
  python -I evidence/parsers/menu-ev10-static-corpus.py            # stdout
  python -I evidence/parsers/menu-ev10-static-corpus.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/menu-ev10-static-corpus.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev10-static-corpus.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import capstone  # noqa: E402
import probe_e0130_mpq_effective as e130  # noqa: E402
import probe_e0167_fdf_panels as mpqmod  # noqa: E402
import probe_e0334_menu_text_fonts_emu as e334  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)


def va2off(va):
    for _, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def off2va(off):
    for name, sva, vsize, raw, rsize in SECS:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def u32(va):
    return struct.unpack_from("<I", D, va2off(va))[0]


def cstr(va, maxn=160):
    off = va2off(va)
    end = D.find(b"\0", off, off + maxn)
    return D[off:end].decode("latin-1", "replace") if end != -1 else ""


def find_calls(target):
    tb = [s for s in SECS if s[0] == ".text"][0]
    _, tva, tvsz, traw, trsz = tb
    body = D[traw:traw + min(tvsz, trsz)]
    res = []
    for i in range(len(body) - 5):
        op = body[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            if ((tva + i + 5 + rel) & 0xFFFFFFFF) == target:
                res.append((tva + i, "call" if op == 0xE8 else "jmp"))
    return res


def find_dword_refs(val, sec_filter=None):
    nd = struct.pack("<I", val)
    pos, out = 0, []
    while True:
        ix = D.find(nd, pos)
        if ix == -1:
            break
        nm, va = off2va(ix)
        if sec_filter is None or nm == sec_filter:
            out.append((nm, va))
        pos = ix + 1
    return out


def find_func_start(addr):
    tb = [s for s in SECS if s[0] == ".text"][0]
    _, tva, _, traw, _ = tb
    off = va2off(addr)
    for pos_ in range(off - 1, max(traw, off - 0x3000), -1):
        if D[pos_] == 0xCC:
            cand = tva + (pos_ + 1 - traw)
            if (cand & 0xF) == 0:
                return cand
    return addr


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def body_end(va, limit=0x400):
    off = va2off(va)
    end = off
    while D[end] != 0xCC and end - off < limit:
        end += 1
    return end - off


def call_seq(va, n):
    """capstone 线性扫 [va, va+n)：按出现序收集 call 目标与 push/mov 相关 token。"""
    seq = []
    for ins in MD.disasm(bb(va, n), va):
        if ins.mnemonic == "call":
            seq.append("call:0x%08x" % int(ins.op_str, 16))
        elif ins.mnemonic == "push" and ins.op_str.startswith("0x"):
            seq.append("push:%s" % ins.op_str)
        elif ins.mnemonic == "push" and "[" in ins.op_str:
            seq.append("push:%s" % ins.op_str)
        elif ins.mnemonic == "push" and ins.op_str.isdigit():
            seq.append("push:%s" % ins.op_str)
        elif ins.mnemonic == "mov" and ins.op_str.startswith("ecx, 0x"):
            seq.append("ecx=%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x"):
            seq.append("edx=%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic in ("mov",) and "dword ptr [esi], 0x" in ins.op_str:
            seq.append("vt:%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic in ("mov",) and "dword ptr [esi + 0xb4], 0x" in ins.op_str:
            seq.append("vt2:%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic in ("mov",) and "dword ptr [edi], 0x" in ins.op_str:
            seq.append("vt:%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic in ("mov",) and "dword ptr [edi + 0xb4], 0x" in ins.op_str:
            seq.append("vt2:%s" % ins.op_str.split(", ")[1])
        elif ins.mnemonic == "lea" and ins.op_str.startswith("ecx, [esi"):
            seq.append("lea:%s" % ins.op_str)
    return seq


# ---------------------------------------------------------------------------
# §0


def sec0(data):
    p("## §0 目标身份与语料锚")
    wsha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    gsha = hashlib.sha256(data).hexdigest()
    chk("S0.war3_sha", wsha == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % wsha)
    chk("S0.game_sha", gsha == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % gsha)


# ---------------------------------------------------------------------------
# §1 问① ChatFonts 字体链静态钉


def sec1(data, secs):
    p("\n## §1 问① ChatFonts 字体链静态钉（FUN_6f2a1f40 族＋cell 键名表＋调用站普查）")
    chk("S1.f2a1f40_len", body_end(0x6F2A1F40) == 0x45, "FUN_6f2a1f40 体长 0x45（ret 后紧邻 int3）")
    chk("S1.f2a1f40_bytes",
        bb(0x6F2A1F40, 0x45).hex() ==
        "558bec5156578bf28bf9e8b11ed8ff8d4dfc516a4e8bc8e8741fd8ff8b4dfc8bd756e879ffffff85c0"
        "75145633d2b96c75976fe8582b08005057e8b5e6e7ff5f5e8be55dc3",
        "FUN_6f2a1f40 全 0x45 字节：FUN_6f023e00→FUN_6f023ed0(prefs 0x4e)→FUN_6f2a1ee0(ecx=pref,"
        "edx=buf,push=size)→miss 落 FUN_6f324ad0(ecx=\"MasterFont\" 串 VA 0x6f97756c, edx=0,"
        "push=size)→FUN_6f120634(buf, res) 拷回")
    seq = call_seq(0x6F2A1F40, 0x45)
    chk("S1.f2a1f40_seq",
        seq == ["call:0x6f023e00", "push:0x4e", "call:0x6f023ed0", "call:0x6f2a1ee0",
                "ecx=0x6f97756c", "call:0x6f324ad0", "call:0x6f120634"],
        "capstone 序列复核（回退＝版本化名解析原始入参名）")
    chk("S1.f2a1ee0_bytes",
        bb(0x6F2A1EE0, 0x5E).hex() ==
        "558bec81ec04010000a174a7b66f33c58945fc5651ff35b48fb66f8d85fcfeffff8bf268d4b6976f68"
        "0001000050e8c1e6e7ff8b0dac8fb66f8d95fcfeffff83c4146a00ff750856e8f384d8ff8b4dfc33cd"
        "5ee8edf14c008be55dc20400",
        "FUN_6f2a1ee0 全 0x5C 字节：sprintf(buf,0x100,\"%s%u\",[0x6fb68fb4]='ChatFont'，%u 变参＝"
        "prologue push ecx 溢出位〔ecx=pref〕)→FUN_6f02a420('ChatFonts', key, buf, size, 0)")
    chk("S1.fmt_str", cstr(0x6F97B6D4) == "%s%u", "0x6f97b6d4=\"%s%u\"")
    chk("S1.count_shell",
        bb(0x6F2A1F90, 0x14).hex() == "8b15b08fb66f8b0dac8fb66f6a00e8dd83d8ffc3",
        "FUN_6f2a1f90：edx=[0x6fb68fb0]='ChatFontCount'、ecx=[0x6fb68fac]='ChatFonts'、push 0、"
        "call FUN_6f02a380（浮点读）、ret")
    callers = find_calls(0x6F2A1F90)
    chk("S1.count_shell_callers",
        [(s, find_func_start(s)) for s, _ in callers] == [(0x6F299448, 0x6F299430)],
        "ChatFontCount 唯一消费者＝FUN_6f299430（0x6f299448 站）")
    cells = {0x6FB68FAC: "ChatFonts", 0x6FB68FB0: "ChatFontCount", 0x6FB68FB4: "ChatFont",
             0x6FB68FB8: "FontHeights", 0x6FB68FBC: "ChatFontDisplayName"}
    ok = all(cstr(u32(k)) == v for k, v in cells.items())
    chk("S1.cell_table", ok,
        "slot-0xd 键名 cell 表 %s" % ", ".join("[0x%x]=%s" % (k, v) for k, v in sorted(cells.items())))
    seq3 = call_seq(0x6F2A1FB0, 0x5C)
    chk("S1.dispname_builder",
        seq3[:3] == ["push:dword ptr [0x6fb68fbc]", "push:0x6f97b6d4", "push:0x100"]
        and "call:0x6f02a420" in seq3,
        "FUN_6f2a1fb0＝ChatFontDisplayName%%u 键构造（[0x6fb68fbc]）→同 FUN_6f02a420 通道"
        "（seq=%s）" % seq3[:6])
    st = [(s, find_func_start(s)) for s, _ in find_calls(0x6F2A1F40)]
    want_st = [(0x6F2A79E2, 0x6F2A78C0), (0x6F2B7F68, 0x6F2B7560), (0x6F2BC1C9, 0x6F2BBE90),
               (0x6F2BCE36, 0x6F2BCD60), (0x6F34B23F, 0x6F349FA0), (0x6F37F5B2, 0x6F37F380),
               (0x6F393E5D, 0x6F393CE0)]
    chk("S1.f2a1f40_callers", st == want_st, "恰 7 站 %s" % ["0x%08x∈0x%08x" % s for s in st])
    chk("S1.screen11_ctx",
        bb(0x6F2BCE2B, 0x4A).hex() ==
        "ba040100008d8d58feffffe80551feff8b0db88fb66fba3832986f6a00e8a3d4d6ff6a00518b8f00"
        "0200008d8558feffffd99d54fcfffff30f108554fcfffff30f11042450e8db34dfff",
        "屏 11 槽 55（FUN_6f2bcd60@0x6f2bce2b）：FUN_6f2a1f40(buf,0x104)→FUN_6f02a2f0"
        "('FontHeights','ChatroomChatEditBox',0)→fstp/movss→FUN_6f0b0350(8 帧 SetFont)")
    chk("S1.screen11_key", cstr(0x6F983238) == "ChatroomChatEditBox",
        "0x6f983238=\"%s\"" % cstr(0x6F983238))
    refs = find_dword_refs(0x6F979628, ".text")
    chk("S1.enabled_readers",
        [(v, find_func_start(v)) for _, v in refs] == [(0x6F29063D, 0x6F2902C0)] and
        cstr(0x6F979628) == "ChatFontEnabled",
        "ChatFontEnabled 全镜像唯一代码引用＝0x6f29063d∈FUN_6f2902c0（选项屏）")
    refs2 = find_dword_refs(0x6F97B4C4, ".text")
    chk("S1.count_key_indirect", len(refs2) == 0,
        "\"ChatFontCount\" 串 VA 无 .text 直接引用（唯一读取走 cell 0x6fb68fb0）")


# ---------------------------------------------------------------------------
# §2 问① 语料面


def sfnt_parse(raw):
    """SFNT/format-4 cmap 全点解析。返回 (upem, numGlyphs, subs, rows, gid_fn)；
    rows＝[(start,end,delta,rangeOffset)]；gid_fn(cp)→gid 或 None（无段覆盖）。"""
    num = struct.unpack_from(">H", raw, 4)[0]
    tabs = {}
    for i in range(num):
        tag, _, off, _ln = struct.unpack_from(">4sIII", raw, 12 + 16 * i)
        tabs[tag.decode("latin-1")] = (off, _ln)
    upem = struct.unpack_from(">H", raw, tabs["head"][0] + 18)[0]
    ng = struct.unpack_from(">H", raw, tabs["maxp"][0] + 4)[0]
    coff, _ = tabs["cmap"]
    nsub = struct.unpack_from(">H", raw, coff + 2)[0]
    subs = []
    for i in range(nsub):
        pid, eid, soff = struct.unpack_from(">HHI", raw, coff + 4 + 8 * i)
        fmt = struct.unpack_from(">H", raw, coff + soff)[0]
        subs.append((pid, eid, soff, fmt))
    pick = None
    for want in ((3, 1), (0, 4), (0, 3), (0, 1), (1, 0)):
        for s in subs:
            if (s[0], s[1]) == want:
                pick = coff + s[2]
                break
        if pick:
            break
    st = pick
    segX2 = struct.unpack_from(">H", raw, st + 6)[0]
    segs = segX2 // 2
    rows = []
    for k in range(segs):
        end = struct.unpack_from(">H", raw, st + 14 + 2 * k)[0]
        start = struct.unpack_from(">H", raw, st + 16 + segX2 + 2 * k)[0]
        delta = struct.unpack_from(">H", raw, st + 16 + 2 * segX2 + 2 * k)[0]
        ro = struct.unpack_from(">H", raw, st + 16 + 3 * segX2 + 2 * k)[0]
        rows.append((start, end, delta, ro))
    # 结构守卫：尾段 0xffff、段序非降、末前段 end<0xffff
    assert rows[-1][0] == 0xFFFF and rows[-1][1] == 0xFFFF, "format4 尾段非 0xffff 守卫"

    def gid(cp):
        for k, (s0, e0, d0, r0) in enumerate(rows):
            if s0 <= cp <= e0:
                if r0 == 0:
                    return (cp + d0) & 0xFFFF
                base = st + 16 + 3 * segX2 + 2 * k + r0 + 2 * (cp - s0)
                g = struct.unpack_from(">H", raw, base)[0]
                return ((g + d0) & 0xFFFF) if g else 0
        return None

    return upem, ng, [(s[0], s[1], s[3]) for s in subs], rows, gid


FONTS_ALL = ("fonts\\dffn_b31.ttf", "fonts\\dfheimd.ttf", "fonts\\dfst-m3u.ttf",
             "fonts\\frizqt__.ttf", "fonts\\nim_____.ttf", "fonts\\tt5500m_.ttf")

EFF_CHATFONTS = {"ChatFont0": "Fonts\\dfst-m3u.ttf", "ChatFont1": "Fonts\\dffn_b31.ttf",
                 "ChatFont2": "Fonts\\frizqt__.ttf", "ChatFont3": "Fonts\\tt5500m_.ttf",
                 "ChatFont4": "Fonts\\DFHeiMd.ttf"}


def sec2():
    p("\n## §2 问① 语料面：四档 MPQ 字体在档性＋可读集边界＋可读两件 SFNT/cmap 全点覆盖")
    tables = e334.load_explode_tables()
    ar_w3 = e130.Arch("war3.mpq", 0, os.path.join(DATA_DIR, "war3.mpq"))
    ar_x = e130.Arch("War3x.mpq", 1, os.path.join(DATA_DIR, "War3x.mpq"))
    ar_loc = mpqmod.Archive(os.path.join(DATA_DIR, "War3xLocal.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))
    ar_w3b = mpqmod.Archive(os.path.join(DATA_DIR, "war3.mpq"))

    def lst(ar, is_e130):
        lf = ar.read_file(b"(listfile)") if is_e130 else ar.read_file("(listfile)")
        if isinstance(lf, tuple):
            lf = lf[0]
        return [n.strip() for n in lf.decode("latin-1").splitlines() if n.strip()]

    l_w3, l_x, l_loc, l_pat = lst(ar_w3, True), lst(ar_x, True), lst(ar_loc, False), lst(ar_pat, False)
    fonts_w3 = sorted(n for n in l_w3 if n.lower().endswith(".ttf"))
    chk("S2.war3_fonts", set(n.lower() for n in fonts_w3) == set(FONTS_ALL) and len(fonts_w3) == 6,
        "war3.mpq listfile 6 件 %s" % fonts_w3)
    chk("S2.x_fonts", not [n for n in l_x if n.lower().endswith(".ttf")], "War3x.mpq 0 件")
    chk("S2.loc_fonts", not [n for n in l_loc if n.lower().endswith(".ttf")], "War3xLocal.mpq 0 件")
    fonts_pat = sorted(n for n in l_pat if n.lower().endswith(".ttf"))
    chk("S2.patch_fonts", set(n.lower() for n in fonts_pat) ==
        {"fonts\\dffn_b31.ttf", "fonts\\dfheimd.ttf"},
        "War3Patch.mpq 2 件 %s" % fonts_pat)
    rd = {}
    for n in fonts_pat:
        raw, _ = e334.read_any(ar_pat, n, tables)
        rd[n.lower()] = raw
    sha_dffn = hashlib.sha256(rd["fonts\\dffn_b31.ttf"]).hexdigest()
    sha_dhm = hashlib.sha256(rd["fonts\\dfheimd.ttf"]).hexdigest()
    chk("S2.patch_dffn",
        len(rd["fonts\\dffn_b31.ttf"]) == 4418256 and
        sha_dffn == "555e8b10d6f99a7c55d5a3f7114130311fe2efbbb82627bce7c968bf218e0d74",
        "dffn_b31.ttf（War3Patch 生效源）4418256B sha256=%s" % sha_dffn)
    chk("S2.patch_dfheimd",
        len(rd["fonts\\dfheimd.ttf"]) == 1603592 and
        sha_dhm == "c951467a2a283faa5d593714386aba5c4551e9501c14967c5f959f058677156c",
        "DFHeiMd.ttf（War3Patch 生效源）1603592B sha256=%s" % sha_dhm)
    fail = 0
    for n in FONTS_ALL:
        try:
            r = ar_w3b.read_file(n)
            r = r[0] if isinstance(r, tuple) else r
            if r is None:
                fail += 1
        except Exception:
            fail += 1
    chk("S2.war3_unreadable", fail == 6,
        "war3.mpq 六字体件经 mpqmod 通道 6/6 读取失败（块压缩超出解析器族＝字节面边界；"
        "dfst-m3u/frizqt/tt5500m 真字节沿留）")
    upem, ng, subs, rows, gid = sfnt_parse(rd["fonts\\dffn_b31.ttf"])
    chk("S2.sfnt_dffn", upem == 1024 and ng == 14496 and subs == [(1, 0, 4), (3, 1, 4)]
        and len(rows) == 104,
        "dffn_b31 unitsPerEm=1024 numGlyphs=14496 子表=%s 段数=104" % subs)
    cov = {}
    for nm_, (lo, hi) in sorted({"ascii": (0x20, 0x7E), "kana": (0x3040, 0x30FF),
                                 "cjk": (0x4E00, 0x9FFF), "hangul": (0xAC00, 0xD7AF)}.items()):
        cov[nm_] = sum(1 for cp in range(lo, hi + 1)
                       if (lambda g: g is not None and 0 < g < ng)(gid(cp)))
    chk("S2.cmap_dffn",
        cov["ascii"] == 95 and cov["cjk"] == 13068 and cov["kana"] == 0 and cov["hangul"] == 0
        and gid(0x41) == 66 and gid(0x4E2D) == 1050 and gid(0x7B80) == 0 and gid(0x7E41) == 5572
        and gid(0x65E5) == 1119,
        "dffn_b31（繁中面）全点覆盖（ro 基址＝&idRangeOffset[k]＝st+16+3*segX2+2k，末段数组"
        "恰终止于子表长度 st+41976 的结构对拍）：ASCII=95/95 CJK=13068（中=1050 繁=5572 日=1119）"
        "简(0x7B80)=notdef 假名=0 韩文=0；全谱=%s" % cov)
    chk("S2.seg_dffn",
        rows[0] == (0x0001, 0x007E, 0x0001, 0x0000) and (0xFF21, 0xFF3A, 0x03EA, 0x0000) in rows,
        "dffn_b31 (3,1) 段锚：seg00=[0001..007e] delta=1；全宽 A-Z 段 [ff21..ff3a] delta=0x3ea")
    upem2, ng2, subs2, rows2, gid2 = sfnt_parse(rd["fonts\\dfheimd.ttf"])
    chk("S2.sfnt_dfheimd", upem2 == 1024 and ng2 == 18556 and subs2 == [(3, 1, 4)]
        and len(rows2) == 175,
        "DFHeiMd unitsPerEm=1024 numGlyphs=18556 子表=[(3,1,4)] 段数=175")
    cov2 = {}
    for nm_, (lo, hi) in sorted({"ascii": (0x20, 0x7E), "kana": (0x3040, 0x30FF),
                                 "cjk": (0x4E00, 0x9FFF), "hangul": (0xAC00, 0xD7AF)}.items()):
        cov2[nm_] = sum(1 for cp in range(lo, hi + 1)
                        if (lambda g: g is not None and 0 < g < ng2)(gid2(cp)))
    chk("S2.cmap_dfheimd",
        cov2["ascii"] == 95 and cov2["hangul"] == 11172 and cov2["kana"] == 169
        and cov2["cjk"] == 0 and gid2(0x41) == 68 and gid2(0xD55C) == 16844 and gid2(0x3042) == 18275
        and gid2(0x4E2D) is None,
        "DFHeiMd（韩文面）全点覆盖：ASCII=95/95 韩文=11172/11172（整块 [ac00..d7a3] delta=0x6c70）"
        "假名=169 汉字=0（无 4E00-9FFF 段）全谱=%s" % cov2)
    mui_pat, _ = e334.read_any(ar_pat, "UI\\MiscUI.txt", tables)
    txt = mui_pat.decode("utf-8-sig", "replace")
    rows_map = {}
    for line in txt.splitlines():
        s = line.split("//")[0].strip()
        if s.startswith("ChatFont") and "=" in s:
            k = s.split("=", 1)[0].strip()
            if len(k) == 9 and k[8:].isdigit():
                rows_map[k] = s.split("=", 1)[1].strip().strip('"')
    chk("S2.effective_chatfonts", rows_map == EFF_CHATFONTS,
        "生效 [ChatFonts]（War3Patch）5 档映射 %s" % rows_map)
    chk("S2.pref_font_pairs",
        rows_map["ChatFont1"].lower() == "fonts\\dffn_b31.ttf" and
        rows_map["ChatFont4"].lower() == "fonts\\dfheimd.ttf",
        "偏好 0x4e=1→dffn_b31（可读繁中面）、0x4e=4→DFHeiMd（可读韩文面）；"
        "0/2/3→dfst-m3u/frizqt/tt5500m＝war3.mpq 独占件（字节面沿留）")


# ---------------------------------------------------------------------------
# §3 问② 语料面


def parse_font_heights(txt):
    out = []
    cur = None
    for line in txt.splitlines():
        s = line.strip()
        if s.startswith("[") and s.endswith("]"):
            cur = s[1:-1]
        elif cur == "FontHeights":
            body = line.split("//")[0].strip()
            if not body or "=" not in body:
                continue
            k, v = body.split("=", 1)
            out.append((k.strip(), v.strip()))
    return out


FH_KEYS_42 = sorted([
    "ToolTipName", "ToolTipDesc", "ToolTipCost", "ChatEditBar", "ChatHistory",
    "CommandButtonNumber", "WorldFrameMessage", "WorldFrameTopMessage", "WorldFrameUnitMessage",
    "WorldFrameChatMessage", "Inventory", "LeaderBoard", "PortraitStats", "QuestDescription",
    "UnitTipPlayerName", "UnitTipUnitName", "UnitTipDesc", "BattleNetTeamChatTextArea",
    "BattleNetTeamChatEditBox", "BattleNetChatTextArea", "BattleNetChatEditBox",
    "BattleNetTournamentTimer", "ChatroomTextArea", "ChatroomChatEditBox", "ChatroomHeaders",
    "BattleNetChatActionMenu", "BattleNetNewsBox", "BattleNetUserListName", "BattleNetUserListLevel",
    "CheckBoxList", "GlueToolTip", "ListBoxItem", "LoadingTeamHeader", "MapListBoxMaxPlayers",
    "MapListBoxItem", "MapPreferenceMaxPlayers", "MapPreferenceItem", "ScoreScreenNormal",
    "ScoreScreenLarge", "ScoreScreenTeam", "CampaignItemHeader", "CampaignItemName"])


def sec3():
    p("\n## §3 问② 语料面：[FontHeights] 四版本全谱＋生效链逐值")
    tables = e334.load_explode_tables()
    ar_w3 = e130.Arch("war3.mpq", 0, os.path.join(DATA_DIR, "war3.mpq"))
    ar_x = e130.Arch("War3x.mpq", 1, os.path.join(DATA_DIR, "War3x.mpq"))
    ar_loc = mpqmod.Archive(os.path.join(DATA_DIR, "War3xLocal.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))

    def mui(ar, is_e130):
        if is_e130:
            r = ar.read_file(b"UI\\MiscUI.txt")
            return r[0] if isinstance(r, tuple) else r
        raw, _ = e334.read_any(ar, "UI\\MiscUI.txt", tables)
        return raw

    ver = {}
    for mname, ar, is_e130 in (("war3.mpq", ar_w3, True), ("War3x.mpq", ar_x, True),
                               ("War3xLocal.mpq", ar_loc, False), ("War3Patch.mpq", ar_pat, False)):
        raw = mui(ar, is_e130)
        ver[mname] = None if raw is None else (
            hashlib.sha256(raw).hexdigest(), len(raw), parse_font_heights(raw.decode("utf-8-sig", "replace")))
    chk("S3.x_absent", ver["War3x.mpq"] is None, "War3x.mpq 无 MiscUI.txt")
    chk("S3.war3_sha", ver["war3.mpq"][0] == "2e639b077943576a93c3eb19cc0f80b6cdbb903326682d706a9e618e5f1b6468"
        and ver["war3.mpq"][1] == 5843, "war3.mpq 版 5843B sha=%s" % ver["war3.mpq"][0])
    chk("S3.loc_sha", ver["War3xLocal.mpq"][0] ==
        "24124c19d3281ad4dddcc1aba44216ee80932edd897fee6b4f846d0f1a425cc3"
        and ver["War3xLocal.mpq"][1] == 6345, "War3xLocal 版 6345B sha=%s" % ver["War3xLocal.mpq"][0])
    chk("S3.patch_sha",
        ver["War3Patch.mpq"][0] == "d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b"
        and ver["War3Patch.mpq"][1] == 6348,
        "War3Patch 版 6348B sha=%s（生效源，E-0334 复钉）" % ver["War3Patch.mpq"][0])
    keys_w3 = [k for k, _ in ver["war3.mpq"][2]]
    keys_loc = [k for k, _ in ver["War3xLocal.mpq"][2]]
    keys_pat = [k for k, _ in ver["War3Patch.mpq"][2]]
    chk("S3.patch_full", len(keys_pat) == 42 and sorted(keys_pat) == FH_KEYS_42,
        "War3Patch [FontHeights] 全谱 42 键（E-0334 EV9 15 核心键之外补全 27 键）")
    val = dict(ver["War3Patch.mpq"][2])
    core = {"ChatEditBar": "0.013", "ChatHistory": "0.011", "WorldFrameChatMessage": "0.013",
            "ChatroomChatEditBox": "0.015", "ChatroomTextArea": "0.011", "GlueToolTip": "0.011",
            "ListBoxItem": "0.013", "MapListBoxItem": "0.013", "ScoreScreenNormal": "0.011",
            "LeaderBoard": "0.007", "ToolTipName": "0.011", "CommandButtonNumber": "0.009",
            "CampaignItemName": "0.015"}
    chk("S3.patch_core_vals", all(val.get(k) == v for k, v in core.items()),
        "生效逐值复钉（含 LeaderBoard=0.007〔War3Patch 覆写 war3/War3xLocal 版 0.011〕）")
    kw, kl = dict(ver["war3.mpq"][2]), dict(ver["War3xLocal.mpq"][2])
    chk("S3.war3_missing", all(k not in kw for k in
        ("ChatHistory", "BattleNetTournamentTimer", "CampaignItemHeader", "CampaignItemName")),
        "war3.mpq 版无 ChatHistory/BattleNetTournamentTimer/CampaignItem*（版本增量键）")
    chk("S3.loc_leaderboard", kl.get("LeaderBoard") == "0.011" and kw.get("LeaderBoard") == "0.011",
        "LeaderBoard：war3/War3xLocal=0.011 → War3Patch=0.007（唯一值翻转载定）")
    adds = sorted(set(keys_loc) - set(keys_w3))
    chk("S3.loc_adds", adds == ["BattleNetTournamentTimer", "CampaignItemHeader",
        "CampaignItemName", "ChatHistory"], "War3xLocal 版新增四键 %s" % adds)
    chk("S3.patch_equals_loc", set(keys_pat) == set(keys_loc),
        "War3Patch 键集＝War3xLocal 键集（值仅 LeaderBoard 差异）")


# ---------------------------------------------------------------------------
# §4 问② 静态面


def sec4(data, secs):
    p("\n## §4 问② 静态面：槽 0xd 读原语三件＋FUN_6f02a2f0 全站 key 普查")
    seq = call_seq(0x6F02A420, 0x51)
    chk("S4.a420_seq",
        seq == ["ecx=0xd", "call:0x6f04efb0", "call:0x6f021fb0", "call:0x6f022250",
                "push:dword ptr [ebp + 0x10]", "push:dword ptr [ebp + 0xc]",
                "push:dword ptr [ebp + 8]", "call:0x6f0220f0"],
        "FUN_6f02a420（字串读，ret 0xc）：mov ecx,0xd→FUN_6f04efb0（槽 0xd 管理器惰性装载）→"
        "FUN_6f021fb0→查 FUN_6f022250(sec,key)→读 FUN_6f0220f0(ctx,sec,key,buf,size,0)")
    seqf = [t.split(":")[1] for t in call_seq(0x6F02A2F0, 0x8C) if t.startswith("call:")]
    chk("S4.a2f0_seq", seqf[:4] == ["0x6f04efb0", "0x6f021fb0", "0x6f022250", "0x6f022010"],
        "FUN_6f02a2f0（浮点读，ret 4）：同壳，核＝FUN_6f022010；尾 fld dword [ebp-4]")
    chk("S4.a2f0_default", bb(0x6F02A372, 0x3).hex() == "d945fc",
        "FUN_6f02a2f0 尾 fld [ebp-4]（缺省 [ebp-4]=0）＝缺键且重载失败返 0.0f 位型钉")
    def safe_cstr(va, maxn=160):
        try:
            return cstr(va, maxn)
        except SystemExit:
            return None

    stations = []
    for site, kind in find_calls(0x6F02A2F0):
        if kind != "call":
            continue
        key = sec_ = dflt = None
        for ins in MD.disasm(D[va2off(max(site - 0x30, 0)):va2off(site)], max(site - 0x30, 0)):
            if ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x"):
                key = safe_cstr(int(ins.op_str.split(", ")[1], 16))
            elif ins.mnemonic == "mov" and ins.op_str.startswith("ecx, dword ptr [0x"):
                sec_ = safe_cstr(u32(int(ins.op_str.split("[0x")[1].rstrip("]"), 16)))
            elif ins.mnemonic == "mov" and ins.op_str.startswith("ecx, 0x"):
                sec_ = safe_cstr(int(ins.op_str.split(", ")[1], 16))
            elif ins.mnemonic == "push" and ins.op_str.startswith("0x"):
                dflt = ins.op_str
        stations.append((site, find_func_start(site), sec_, key, dflt))
    chk("S4.station_count", len(stations) >= 30,
        "FUN_6f02a2f0 call 站全镜像 %d 站" % len(stations))
    fh = [s for s in stations if s[2] == "FontHeights"]
    chk("S4.fh_stations", len(fh) >= 20, "[FontHeights] 节站 %d 站" % len(fh))
    p("    [FontHeights] 站清单（站址｜宿主｜key｜紧邻 push）:")
    for site, host, sec_, key, dflt in sorted(fh):
        p("      0x%08x ∈ 0x%08x  %-30s %s" % (site, host, key, dflt))
    keys_code = sorted(set(s[3] for s in fh if s[3]))
    inter = sorted(set(keys_code) & set(FH_KEYS_42))
    delta_code = sorted(set(keys_code) - set(FH_KEYS_42))
    delta_corpus = sorted(set(FH_KEYS_42) - set(keys_code))
    chk("S4.inter_nonempty", len(inter) >= 10,
        "代码请求∩语料 %d 键：%s" % (len(inter), ",".join(inter)))
    p("    代码△语料（代码请求而语料无键）: %s" % (",".join(delta_code) or "∅"))
    p("    语料△代码（语料有键而未见直读站）: %s" % (",".join(delta_corpus) or "∅"))
    chk("S4.delta_recorded", True,
        "对称差登记：代码独有 %d／语料独有 %d（语料独有键＝间接/存储路径或非直读站，登记沿留）"
        % (len(delta_code), len(delta_corpus)))
    oth = sorted(set((s[2], s[3]) for s in stations
                     if s[2] and s[2] != "FontHeights" and s[3] is not None))
    chk("S4.other_sections", len(oth) >= 1,
        "其余节站样例 %d 组（节,key）：%s" % (len(oth), oth[:8]))
    wcall = find_calls(0x6F295940)
    wrefs = find_dword_refs(0x6F295940, ".text")
    chk("S4.fh_wrapper_dead", len(wcall) == 0 and len(wrefs) == 0,
        "[FontHeights] 浮点 API 壳 FUN_6f295940（mov edx,ecx; mov ecx,[0x6fb68fb8]"
        "('FontHeights'); push 0; call FUN_6f02a2f0; ret）＝死体：全镜像 0 E8 站 0 dword "
        "引用（0x6f29594a 站即壳内体，S4 站清单中 key=Misc 行为其邻窗误提取）——"
        "9 个语料独有键的间接读路径维持沿留登记")


# ---------------------------------------------------------------------------
# §5 问③ CTimerTextFrame


def rtti_parse(vt):
    col = u32(vt - 4)
    sig = u32(col)
    td = u32(col + 12)
    cd = u32(col + 16)
    name = cstr(td + 8)
    nbc = u32(cd + 8)
    bca = u32(cd + 0xC)
    entries = []
    for i in range(nbc):
        bd = u32(bca + 4 * i)
        entries.append((cstr(u32(bd) + 8, 60),) + tuple(u32(bd + 4 * k) for k in range(6)))
    return {"sig": sig, "td_name": name, "numBases": nbc, "bca": bca, "entries": entries}


def sec5(data, secs):
    p("\n## §5 问③ CTimerTextFrame：RTTI 全链＋基表 diff＋工厂/ctor/dtor/thunk＋语料 TIMERTEXT")
    r_main = rtti_parse(0x6F979FBC)
    r_sec = rtti_parse(0x6F97A0D0)
    r_base = rtti_parse(0x6F95B050)
    r_base2 = rtti_parse(0x6F95B164)
    r_team = rtti_parse(0x6F979E74)
    chk("S5.rtti_main", r_main["sig"] == 0 and r_main["td_name"] == ".?AVCTimerTextFrame@@"
        and r_main["numBases"] == 9,
        "主表 0x6f979fbc COL sig=0 TD=.?AVCTimerTextFrame@@ CHD numBases=9")
    chain = [e[0] for e in r_main["entries"]]
    chk("S5.chain", chain == [".?AVCTimerTextFrame@@", ".?AVCTextFrame@@", ".?AVCControl@@",
        ".?AVCSpriteFrame@@", ".?AVCFrame@@", ".?AVCLayer@@", ".?AVCObserver@@",
        ".?AVTRefCnt@@", ".?AVCLayoutFrame@@"],
        "九基类链 %s" % " ← ".join(x[4:-2] for x in chain))
    chk("S5.layout_vftdisp", r_main["entries"][8][3] == 0xB4,
        "CLayoutFrame 行 dword[+8]=0xb4 ⇒ 次表 0x6f97a0d0＝+0xb4 CLayoutFrame 接口表")
    p("    BCA 九行原值（TD 名｜bd+0..+0x14 六 dword）:")
    for e_ in r_main["entries"]:
        p("      %-30s %s" % (e_[0], " ".join("0x%08x" % v for v in e_[1:])))
    chk("S5.rtti_sec", r_sec["td_name"] == ".?AVCTimerTextFrame@@" and r_sec["numBases"] == 9
        and r_sec["entries"] == r_main["entries"],
        "次表 0x6f97a0d0 COL 同 TD 同九行（+0xb4 次表）")
    chk("S5.rtti_base", r_base["td_name"] == ".?AVCTextFrame@@" and r_base["numBases"] == 8
        and r_base2["td_name"] == ".?AVCTextFrame@@",
        "基主/次表 0x6f95b050/0x6f95b164 TD=.?AVCTextFrame@@ numBases=8（TTF 链恰多自身）")
    chk("S5.rtti_team", r_team["td_name"] == ".?AVCTeamSetup@@" and r_team["numBases"] == 6,
        "宿主屏 CTeamSetup 0x6f979e74 TD=.?AVCTeamSetup@@ numBases=6（E-0064 互证）")
    ms = [u32(0x6F979FBC + 4 * i) for i in range(68)]
    bs = [u32(0x6F95B050 + 4 * i) for i in range(68)]
    diff = [(i, b, m) for i, (b, m) in enumerate(zip(bs, ms)) if b != m]
    chk("S5.slot_diff", diff == [(1, 0x6F0A9360, 0x6F28B090), (3, 0x6F09B470, 0x6F296CA0)],
        "68 槽恰 2 槽覆写：slot1 删除析构 0x6f28b090／slot3 0x6f296ca0；余 66 槽与 CTextFrame 全等")
    sec_slots = [u32(0x6F97A0D0 + 4 * i) for i in range(9)]
    chk("S5.sec_slot2", sec_slots[2] == 0x6F28A3D5,
        "次表 9 槽=%s；slot2=0x6f28a3d5（非对齐 adjustor）" %
        ["0x%08x" % v for v in sec_slots])
    th = []
    for ins in MD.disasm(bb(0x6F28A3BA, 0x2C), 0x6F28A3BA):
        th.append("%s %s" % (ins.mnemonic, ins.op_str))
    chk("S5.thunk_band",
        th == ["jmp 0x6f28afd0", "sub ecx, 0xb4", "jmp 0x6f28b000", "sub ecx, 0xb4",
               "jmp 0x6f28b030", "sub ecx, 0xb4", "jmp 0x6f28b090", "sub ecx, 0xb4"],
        "adjustor 带 0x6f28a3ba..0x6f28a3e6：sub ecx,0xb4;jmp …（次表 this-0xb4 调整器）；"
        "slot2 路径 0x6f28a3d5→0x6f28b090（删除析构）")
    seqf = call_seq(0x6F025E90, 0x7A)
    chk("S5.factory",
        seqf == ["push:0x6f8af7b1", "push:0", "push:0x21", "push:0x6f951b70", "push:0x278",
                 "call:0x6f120628", "call:0x6f289140"],
        "工厂 0x6f025e90：FUN_6f120628(size=0x278, tag=0x6f951b70, line=0x21, 0)→"
        "FUN_6f289140(new)→ret 4（TIMERTEXT<-TEXT 行 0x6f951848）")
    chk("S5.factory_only_ctor", [(s, find_func_start(s)) for s, _ in find_calls(0x6F289140)]
        == [(0x6F025EDF, 0x6F025E90)],
        "FUN_6f289140 全镜像唯一调用方＝工厂（FDF TIMERTEXT 帧唯一实例化通道）")
    cseq = call_seq(0x6F289140, 0x89)
    chk("S5.ctor_seq",
        cseq == ["push:0x6f8cf418", "push:0", "push:0", "push:dword ptr [ebp + 8]",
                 "call:0x6f0a9000", "lea:ecx, [esi + 0x250]", "vt:0x6f979fbc",
                 "vt2:0x6f97a0d0", "call:0x6f7c0290"],
        "ctor FUN_6f289140：FUN_6f0a9000(this,arg,0,0)→主/次表写入→+0x244/248/24c=0→"
        "FUN_6f7c0290(ecx=[this+0x250])→ret 4")
    chk("S5.base_ctor_vt",
        bb(0x6F0A904C, 0x24).hex() ==
        "c70650b0956fc786b400000064b1956fc786e401000000000000c786e801000000000000",
        "FUN_6f0a9000（基 CTextFrame ctor）写基主表 0x6f95b050＋基次表(+0xb4) 0x6f95b164"
        "＋+0x1e4/0x1e8=0")
    fld = []
    for ins in MD.disasm(bb(0x6F0A909C, 0x60), 0x6F0A909C):
        if ins.mnemonic == "mov" and "dword ptr [esi" in ins.op_str:
            fld.append(ins.op_str.replace("dword ptr ", ""))
    chk("S5.base_field_seq",
        fld[:8] == ["[esi + 0x1f4], 0xffffffff", "[esi + 0x1f8], 0xffffffff",
                    "[esi + 0x1fc], 0xffffffff", "[esi + 0x200], 0xff000000",
                    "[esi + 0x204], 0", "[esi + 0x208], 0", "[esi + 0x20c], 0",
                    "[esi + 0x210], 0x3c75c28f"] and "[esi + 0x214], 0xbc75c28f" in fld,
        "基 ctor 字段：+0x1f4/1f8/1fc=-1、+0x200=0xff000000（缺省字色）、+0x210=0x3c75c28f(0.015f)/"
        "+0x214=0xbc75c28f(-0.015f) 行高±")
    dseq = call_seq(0x6F289F20, 0x7A)
    chk("S5.dtor_seq",
        dseq == ["push:0x6f8cf656", "vt:0x6f979fbc", "vt2:0x6f97a0d0", "call:0x6f7c0420",
                 "call:0x6f7c02e0", "call:0x6f0a92b0"],
        "dtor FUN_6f289f20：复位双 vtable→[this+0x250] 成员 FUN_6f7c0420/FUN_6f7c02e0（状态守卫）→"
        "基 dtor FUN_6f0a92b0")
    chk("S5.dtor_callers", [(s, find_func_start(s)) for s, _ in find_calls(0x6F289F20)]
        == [(0x6F28B096, 0x6F28B090)],
        "FUN_6f289f20 唯一站 0x6f28b096∈slot1 删除析构")
    d1 = bb(0x6F28B090, 0x2B)
    chk("S5.del_dtor",
        d1.hex() == "558bec568bf1e885eefffff6450801741385f6740f6a006aff68700b956f56e81a55e9ff8bc65e5dc20400",
        "slot1 0x6f28b090 全 0x2B 字节：FUN_6f289f20→(flag&1 且 this)→FUN_6f1205ce(this,"
        "tag 0x6f950b70,-1,0) 池释放")
    chk("S5.slot3_body",
        bb(0x6F296CA0, 0x1E).hex() ==
        "558bec8b4508837808007409b8010000005dc20400e8c62400005dc20400",
        "slot3 0x6f296ca0 全 0x1E 字节：arg[+8]!=0→返 1；否则 call FUN_6f299180→ret 4")
    _s3callers = [s for s, _ in find_calls(0x6F299180)]
    chk("S5.slot3_helper_callers", _s3callers == [0x6F296CB5]
        and 0x6F296CA0 <= _s3callers[0] < 0x6F296CA0 + 0x1E,
        "FUN_6f299180 全镜像唯一站＝slot3 else 支（专用 helper）")
    wm = [v for _, v in find_dword_refs(0x6F979FBC, ".text")]
    ws = [v for _, v in find_dword_refs(0x6F97A0D0, ".text")]
    chk("S5.vt_writers",
        sorted(wm) == sorted([0x6F289184, 0x6F289F4C]) and
        sorted(ws) == sorted([0x6F28918E, 0x6F289F56]),
        "双表 .text 写站恰 {ctor 0x6f289184/18e, dtor 0x6f289f4c/56}（无第三写方＝无内嵌副本构造）")
    chk("S5.settext_helper",
        bb(0x6F289FB0, 0x16).hex() == "558bec566a30ff75088bf156e87366e9ff8bc65e5dc2",
        "FUN_6f289fb0（非虚表方法）：push 0x30→FUN_6f120634(this,arg,0x30)＝0x30 字节串拷"
        "（TimerText 文本写）；不在 68 槽内")
    tables = e334.load_explode_tables()
    ar_w3 = e130.Arch("war3.mpq", 0, os.path.join(DATA_DIR, "war3.mpq"))
    ar_x = e130.Arch("War3x.mpq", 1, os.path.join(DATA_DIR, "War3x.mpq"))
    ar_loc = mpqmod.Archive(os.path.join(DATA_DIR, "War3xLocal.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))
    hits = []
    for mname, ar, is_e130 in (("war3.mpq", ar_w3, True), ("War3x.mpq", ar_x, True),
                               ("War3xLocal.mpq", ar_loc, False), ("War3Patch.mpq", ar_pat, False)):
        lf = ar.read_file(b"(listfile)") if is_e130 else ar.read_file("(listfile)")
        if isinstance(lf, tuple):
            lf = lf[0]
        for n in (x.strip() for x in lf.decode("latin-1").splitlines()
                  if x.strip().lower().endswith(".fdf")):
            if is_e130:
                raw = ar.read_file(n.encode("latin-1"))
                raw = raw[0] if isinstance(raw, tuple) else raw
            else:
                raw, _ = e334.read_any(ar, n, tables)
            if raw is None:
                continue
            txt = raw.decode("utf-8-sig", "replace")
            for li, line in enumerate(txt.splitlines(), 1):
                stl = line.strip()
                if stl.upper().startswith('FRAME "TIMERTEXT"'):
                    hits.append((mname, n, li, stl))
    chk("S5.corpus_timertext",
        sorted((h[1], h[2]) for h in hits) ==
        sorted([("UI\\FrameDef\\Glue\\BattleNetStatusBox.fdf", 124),
                ("UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf", 166)]),
        "TIMERTEXT 帧语料恰 2 处：%s" % [(h[0], h[1].rsplit("\\")[-1], h[2]) for h in hits])
    chk("S5.corpus_frames",
        all('INHERITS "BattleNetValueTextTemplate"' in h[3] for h in hits),
        "两帧均 INHERITS \"BattleNetValueTextTemplate\"")
    row6 = bb(0x6F951848, 0x10)
    chk("S5.derived_row6",
        u32(0x6F951848 + 8) == 0x6F025E90 and cstr(u32(0x6F951848)) == "TIMERTEXT" and
        cstr(u32(0x6F951848 + 4)) == "TEXT" and u32(0x6F951848 + 0xC) == 0 and len(row6) == 16,
        "派生表行6 @0x6f951848：TIMERTEXT<-TEXT 工厂=0x6f025e90 尾=0（E-0108 复钉）")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    sec0(D)
    sec1(D, SECS)
    sec2()
    sec3()
    sec4(D, SECS)
    sec5(D, SECS)

    p("")
    p("总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            print("存在 FAIL，拒绝写入摘要", file=sys.stderr)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(out)
        print("written %s (%d bytes)" % (SUMMARY_OUT, len(out.encode("utf-8"))))
    elif args.check:
        old = open(SUMMARY_OUT, "rb").read()
        new = out.encode("utf-8")
        if old == new:
            print("check MATCH (%d bytes)" % len(new))
        else:
            import difflib
            print("check MISMATCH")
            for ln in list(difflib.unified_diff(old.decode("utf-8").splitlines(),
                                                new.decode("utf-8").splitlines(),
                                                "stored", "current", lineterm=""))[:60]:
                print(ln)
            sys.exit(1)
    else:
        print(out)
    if STATE["fail"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
