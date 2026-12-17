# -*- coding: utf-8 -*-
r"""E-0281 串/表域＝TSExplicitList/TSHashTable 模板全家族普查（轮 70 锚面的家族级收口）
（2026-12-17，音频线轮 72 AUDIO-TAIL71-EV·消费轮 71 沿留①「TSExplicitList 模板全家族普查
（锚已铺）」；纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

任务面＝轮 71 沿留①（锚＝轮 70 事实㉘㉙㉚㉛：四实例化 tag＋vt 簇 0x6f964d5c..0x6f964e10＋
静态簇 {T／T2／0x6fbe4054／0x6fbe407c}）。本刀做家族普查（结构级：RTTI 定谳／槽表／静态
实例归属／四胞胎孪生拓扑／标签站普查／EH funclet twins／孤体子图），不做 0x6fbe4054/407c
逐站体级转录（轮 71 沿留②维持按需 reserved）。

查库先行（零 REA job·命中即引用）：轮 70/71 已档事实㉘–㉟＝join 零重证；轮 64
FUN_6f1a0e00＝HSTRINGREF 条目体（T 取用体·0x6f04f1c0 尾跳）在档＝本刀引用其 T 侧取用
语义零重证；真空洞＝六 vt RTTI／4054/407c 元素归属／家族拓扑／全库口径＝本刀铺面。

定谳七事实（详见 e0281.md 增补注记 2026-12-17 E0281-FAMILY-EV 节）：
  ㊱ 六 vt RTTI 定谳＝四表对象类＝TSHashTable<T,HASHKEY_STRI>（TSExplicitList tag 只作
    桶数组分配 tag 承载）＋条目类 STRINGREF（3 槽）＋NTempest::CMemBlock（单槽）；
  ㊲ 静态表四件元素归属＝0x6fbe4054＝TSHashTable<CLinkList,…>（无名）／0x6fbe407c＝
    TSHashTable<CBoneList,…>（vt+0x10 串 "SprLinkTable.cpp"＝CBoneList 表承载）；
  ㊳ 四胞胎对称拓扑＝容器清理×4＝53／数组重分配×4＝117／扩容×4＝208／clear×4＝13／
    atexit dtor×4＝43／释放×4＝16／摘链箱×4＝21＋变体族（T 工厂 78／T 插体 64 形／
    查 50 vs 42 形）；
  ㊴ 全 .text 标签站普查＝40 站（轮 70 三带 27 站订正＝带界外 13 站）；
  ㊵ 全库口径＝$TSExplicitList@ 数组 tag 156 个＝模板全库实例化广布·串/表域家族＝锚定
    四元素（TSHashTable/TSHashObject 伴生 tag 零推站）；
  ㊶ EH funclet 八件 twins＋CB/CL thunk→容器清理＋naked 初始化双桩＋框析构族；
  ㊷ 孤体子图＝零直调零 dword 三通道零八体（查形 42 条×3 等）＋CMemBlock 终局＝
    全局内存基建（66 caller）非串/表静态表。

用法：python -I evidence/parsers/probe_audio_tail71_ev.py [--write|--check]
"""
import hashlib
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail71-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "94b9e2a840e5ac2396d88aa73630e09ab2d472f1"  # 对账基点（台账末节轮 71）
CALIST_SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-calist-ev.txt")
CALIST_SHA = "32e4b4e3d095373dcb09f394d707666e33b08b73ebe43bae2d0e8662da856a5c"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def pins(img, table, tag):
    res = [pin(img, va, want) for va, want in table]
    check(tag + ":count", len(res) == len(table), "%d" % len(res))
    return all(res)


def raw_eq(img, va, want):
    got = img.r(va, len(want))
    ok = got == want
    check("raw:%08x" % va, ok, "got %s want %s" % (got.hex(), want.hex()))
    return ok


def u32(img, va):
    return struct.unpack_from("<I", img.data, img.off(va))[0]


def u32_eq(img, va, want):
    got = u32(img, va)
    ok = got == want
    check("u32:%08x" % va, ok, "got %08x want %08x" % (got, want))
    return ok


def cstr(img, va, cap=96):
    d = img.data
    o = img.off(va)
    end = d.find(b"\x00", o, o + cap)
    if end < 0:
        end = o + cap
    return d[o:end].decode("latin1")


def imm_census(img, val):
    """全镜像 4 字节字面量出现站（VA；含代码 imm32／数据指针／跳转表项）。"""
    d = img.data
    needle = struct.pack("<I", val)
    hits = []
    i = 0
    while True:
        i = d.find(needle, i)
        if i < 0:
            break
        va = None
        for _nm, v, vs, ra, rs in img.secs:
            if ra <= i < ra + rs:
                va = v + (i - ra)
                break
        hits.append(va)
        i += 1
    return hits


def census_eq(img, val, want, tag):
    got = imm_census(img, val)
    ok = got == want
    check(tag, ok, "got %s want %s" % ([hex(x) if x else None for x in got],
                                       [hex(x) for x in want]))
    return ok


def e89_census(img, target):
    d = img.data
    _nm, tva, _tvs, tra, trs = img.text
    e8, e9 = [], []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                (e8 if op == 0xE8 else e9).append(tva + (i - tra))
    return e8, e9


def call_eq(img, target, want_e8, want_e9, tag):
    e8, e9 = e89_census(img, target)
    ok = e8 == want_e8 and e9 == want_e9
    check(tag, ok, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    return ok


def e8_len_eq(img, target, want_e8, want_e9n, tag):
    e8, e9 = e89_census(img, target)
    ok = e8 == want_e8 and len(e9) == want_e9n
    check(tag, ok, "E8 %s E9n %d" % ([hex(x) for x in e8], len(e9)))
    return ok


def push_stations(img, tagva):
    d = img.data
    _nm, tva, _tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        if d[i] == 0x68 and struct.unpack_from("<I", d, i + 1)[0] == tagva:
            hits.append(tva + (i - tra))
    return hits


def push_eq(img, tagva, want, tag):
    got = push_stations(img, tagva)
    ok = got == want
    check(tag, ok, "got %s want %s" % ([hex(x) for x in got], [hex(x) for x in want]))
    return ok


def body_end(img, va, cap=0x1000):
    d = img.data
    o = img.off(va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    end = va
    cnt = 0
    for i in md.disasm(d[o:o + cap], va):
        end = i.address + i.size
        cnt += 1
        if i.mnemonic.startswith("ret"):
            no = img.off(i.address) + i.size
            nxt = d[no:no + 8]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
        if i.address - va > cap - 16:
            break
    return end, cnt


def extent(img, va, want_end, want_cnt, tag):
    end, cnt = body_end(img, va)
    ok = end == want_end and cnt == want_cnt
    check(tag, ok, "end %s cnt %d (want %s/%d)" % (hex(end), cnt, hex(want_end), want_cnt))
    return ok


def range_count(img, lo, hi):
    d = img.data
    o = img.off(lo)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    cnt = 0
    for i in md.disasm(d[o:o + (hi - lo) * 2], lo):
        if i.address >= hi:
            break
        cnt += 1
    return cnt


def range_count_eq(img, lo, hi, want, tag):
    got = range_count(img, lo, hi)
    check(tag, got == want, "got %d want %d" % (got, want))
    return got == want


def blob(path):
    out = subprocess.run(["git", "show", BASE + ":" + path], cwd=ROOT,
                         capture_output=True)
    return out.stdout if out.returncode == 0 else None


def summ_sha(path):
    try:
        s = open(path, "rb").read().replace(b"\r\n", b"\n")
        return hashlib.sha256(s).hexdigest()
    except OSError:
        return None


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    w("== S1 对账 join＋在档标记（基点 %s blob·基点台账末节＝轮 71）==" % BASE[:8])
    ok_r = summ_sha(CALIST_SUMM) == CALIST_SHA
    check("s1:calist_summ_sha", ok_r, CALIST_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    tra = blob("docs/tracks/tr-audio.md")
    ok_281 = e281 is not None and all(
        m.encode() in e281 for m in (
            "E0281-CALIST-EV", "E0281-NBR-EV",
            "T2＝CAnimList 全局表 0x6fbe401c",
            "vt 簇 0x6f964d5c..0x6f964e10",
            "FUN_6f1a0e00", "0x6f04f1c0"))
    check("s1:e281_marks", ok_281, "e0281 轮 70/71 锚＋轮 64 HSTRINGREF 条目体标记")
    ok_led = (led is not None and "### 轮 71".encode() in led
              and "### 轮 72".encode() not in led)
    check("s1:ledger_tail", ok_led, "台账末节=轮 71·轮 72 空")
    ok_item = led is not None and "①TSExplicitList 模板全家族普查（锚已铺）＝串/表域按需".encode() in led
    check("s1:ledger_item", ok_item, "轮 71 沿留①原文")
    ok_tra = tra is not None and "AUDIO-CALIST-EV".encode() in tra \
        and b"\r" not in tra and tra.count(b"\n") == 11
    check("s1:traudio", ok_tra, "tr-audio 11 行纯 LF·前沿行含轮 71")
    w("  轮 71 摘要 sha256＝%s；e0281 六标记＝%s；台账末节=轮 71（轮 72 空）＝%s；"
      "沿留①原文在档＝%s；tr-audio 11 行纯 LF＝%s"
      % ("OK" if ok_r else "MISMATCH", "OK" if ok_281 else "MISMATCH",
         "OK" if ok_led else "MISMATCH", "OK" if ok_item else "MISMATCH",
         "OK" if ok_tra else "MISMATCH"))
    w("  在档 join＝轮 70/71 已档事实㉘–㉟（锚面）＋轮 64 FUN_6f1a0e00 HSTRINGREF 条目体"
      "（T 取用体·0x6f04f1c0 尾跳）＝**本刀引用零重证，只做家族普查铺面**")


# ---------------------------------------------------------------- S2 六 vt
VTS = [
    (0x6F964D5C, 0x6FA74DDC, 0x6FB8230C, ".?AUSTRINGREF@@"),
    (0x6F964D6C, 0x6FA74E7C, 0x6FB82398,
     ".?AV?$TSHashTable@USTRINGREF@@VHASHKEY_STRI@@@@"),
    (0x6F964D98, 0x6FA74EC4, 0x6FB82434,
     ".?AV?$TSHashTable@UCAnimList@@VHASHKEY_STRI@@@@"),
    (0x6F964DBC, 0x6FA74F0C, 0x6FB82524,
     ".?AV?$TSHashTable@UCLinkList@@VHASHKEY_STRI@@@@"),
    (0x6F964DD0, 0x6FA74F54, 0x6FB8255C,
     ".?AV?$TSHashTable@UCBoneList@@VHASHKEY_STRI@@@@"),
    (0x6F964DF8, 0x6FA74F9C, 0x6FB7A518, ".?AVCMemBlock@NTempest@@"),
]
VT_SLOTS = {
    0x6F964D5C: [0x6F1A0000, 0x6F0E2170, 0x6F1A01E0],
    0x6F964D6C: [0x6F1A0550, 0x6F1A0580, 0x6F19FFD0, 0x6F1A0190],
    0x6F964D98: [0x6F1A2910, 0x6F1A2A30, 0x6F1A1DF0, 0x6F1A21B0],
    0x6F964DBC: [0x6F1A5560, 0x6F1A5860, 0x6F1A4530, 0x6F1A4C10],
    0x6F964DD0: [0x6F1A5530, 0x6F1A5770, 0x6F1A4500, 0x6F1A4BD0],
    0x6F964DF8: [0x6F1A7040],
}
VT_INSTALL = {
    0x6F964D5C: [0x6F19FC8E, 0x6F1A05D5, 0x6F1A09A3],
    0x6F964D6C: [0x6F19FB89, 0x6F19FE2B, 0x6F945D68],
    0x6F964D98: [0x6F1A1589, 0x6F1A1BFB, 0x6F945E28],
    0x6F964DBC: [0x6F1A3AD9, 0x6F1A41FB, 0x6F945F88],
    0x6F964DD0: [0x6F1A3A59, 0x6F1A416B, 0x6F945ED8],
    0x6F964DF8: [0x6F1A6F5E, 0x6F1A6FB1, 0x6F1A6FD5],
}


def run_s2(img):
    w("== S2 事实㊱ 六 vt RTTI 定谳＋槽表＋安装站 ==")
    ok = True
    for vt, col, td, name in VTS:
        ok1 = u32_eq(img, vt - 4, col)
        ok2 = u32_eq(img, col, 0)
        ok3 = u32_eq(img, col + 12, td)
        got = cstr(img, td + 8)
        ok4 = got == name
        check("s2:name:%08x" % vt, ok4, "got %r want %r" % (got, name))
        slots = [u32(img, vt + 4 * k) for k in range(len(VT_SLOTS[vt]))]
        ok5 = slots == VT_SLOTS[vt]
        check("s2:slots:%08x" % vt, ok5, "got %s" % [hex(x) for x in slots])
        ok &= ok1 and ok2 and ok3 and ok4 and ok5
    ok_s = raw_eq(img, 0x6F964D7C, b"HSTRINGREF\x00")
    ok_s &= raw_eq(img, 0x6F964DA8, b"SprAnimList.cpp\x00")
    ok_s &= raw_eq(img, 0x6F964DE0, b"SprLinkTable.cpp\x00")
    ok_s &= raw_eq(img, 0x6F964DFC, b"cmemblock.cpp\x00")
    ok_s &= u32_eq(img, 0x6F964DCC, 0x6FA74F54)
    check("s2:strings", ok_s, "vt+0x10 内联串三件＋dbc 无名（+0x10=dd0 COL）＋df8 串在 +4")
    for vt, want in VT_INSTALL.items():
        ok_i = census_eq(img, vt, want, "s2:install:%08x" % vt)
        ok &= ok_i
    w("  六 vt＝%s（STRINGREF 条目 3 槽／四表 TSHashTable 4 槽／CMemBlock 单槽）；"
      "安装站三站形六组＝%s" % ("OK" if ok else "MISMATCH", "OK" if ok_s else "MISMATCH"))


# ---------------------------------------------------------------- S3 静态表
def run_s3(img):
    w("== S3 事实㊲ 静态表四件元素类归属（stub／字面量谱／工厂·释放推 tag） ==")
    ok = pins(img, [
        (0x6F0055A0, "mov ecx, 0x6fbe3fec"),
        (0x6F0055A5, "call 0x6f19fb80"),
        (0x6F005610, "mov ecx, 0x6fbe401c"),
        (0x6F005615, "call 0x6f1a1580"),
        (0x6F005630, "mov ecx, 0x6fbe407c"),
        (0x6F005635, "call 0x6f1a3a50"),
        (0x6F005650, "mov ecx, 0x6fbe4054"),
        (0x6F005655, "call 0x6f1a3ad0"),
    ], "s3:stubs")
    ok &= census_eq(img, 0x6FBE3FEC, [0x6F0055A1, 0x6F1A0DD2, 0x6F1A0E04,
                                      0x6F1A0E20, 0x6F945D64, 0x6F945D6F],
                    "s3:imm_T")
    ok &= census_eq(img, 0x6FBE401C, [0x6F005611, 0x6F1A206A, 0x6F1A2074,
                                      0x6F1A2079, 0x6F1A2E8E, 0x6F1A2EDA,
                                      0x6F945E24, 0x6F945E2F], "s3:imm_T2")
    ok &= census_eq(img, 0x6FBE4054, [0x6F005651, 0x6F1A498A, 0x6F1A4994,
                                      0x6F1A4999, 0x6F1A5FBE, 0x6F1A600A,
                                      0x6F945F84, 0x6F945F8F], "s3:imm_4054")
    ok &= census_eq(img, 0x6FBE407C, [0x6F005631, 0x6F1A495A, 0x6F1A4964,
                                      0x6F1A4969, 0x6F1A5EDE, 0x6F1A5F2D,
                                      0x6F945ED4, 0x6F945EDF], "s3:imm_407c")
    ok_t = pins(img, [
        (0x6F1A5782, "push 0x6fb8248c"),
        (0x6F1A554A, "push 0x6fb8248c"),
        (0x6F1A5872, "push 0x6fb82474"),
        (0x6F1A557A, "push 0x6fb82474"),
    ], "s3:tags")
    w("  407c＝TSHashTable<CBoneList,HASHKEY_STRI>（工厂 5770/释放 5530 推 CBoneList tag）"
      "＝vt dd0 RTTI＋vt+0x10 串 SprLinkTable.cpp；4054＝TSHashTable<CLinkList,…>"
      "（工厂 5860/释放 5560 推 CLinkList tag）＝vt dbc RTTI·无名＝%s／%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_t else "MISMATCH"))


# ---------------------------------------------------------------- S4 拓扑
EXTS = [
    # (va, want_end, want_cnt, tag)  四胞胎/变体族体界
    (0x6F19FCE0, 0x6F19FD5C, 53, "s4:clean_T"),
    (0x6F1A1AA0, 0x6F1A1B1C, 53, "s4:clean_T2"),
    (0x6F1A3EF0, 0x6F1A3F6C, 53, "s4:clean_CB"),
    (0x6F1A3F70, 0x6F1A3FEC, 53, "s4:clean_CL"),
    (0x6F1A0AF0, 0x6F1A0C2F, 117, "s4:realloc_T"),
    (0x6F1A3310, 0x6F1A344F, 117, "s4:realloc_T2"),
    (0x6F1A6340, 0x6F1A647F, 117, "s4:realloc_CB"),
    (0x6F1A6480, 0x6F1A65BF, 117, "s4:realloc_CL"),
    (0x6F1A4C70, 0x6F1A4E9A, 208, "s4:grow_CB"),
    (0x6F1A4EA0, 0x6F1A50CA, 208, "s4:grow_CL"),
    (0x6F1A0190, 0x6F1A01C7, 13, "s4:clear_T"),
    (0x6F1A21B0, 0x6F1A21E7, 13, "s4:clear_T2"),
    (0x6F1A4BD0, 0x6F1A4C07, 13, "s4:clear_CB"),
    (0x6F1A4C10, 0x6F1A4C47, 13, "s4:clear_CL"),
    (0x6F945D40, 0x6F945DE8, 43, "s4:dtor_T"),
    (0x6F945E00, 0x6F945EA8, 43, "s4:dtor_T2"),
    (0x6F945EB0, 0x6F945F58, 43, "s4:dtor_CB"),
    (0x6F945F60, 0x6F946008, 43, "s4:dtor_CL"),
    (0x6F1A0030, 0x6F1A0069, 21, "s4:gran_T"),
    (0x6F1A1F90, 0x6F1A1FC9, 21, "s4:gran_T2a"),
    (0x6F1A1FD0, 0x6F1A2009, 21, "s4:gran_T2b"),
    (0x6F1A4560, 0x6F1A4595, 21, "s4:gran_CB"),
    (0x6F1A45A0, 0x6F1A45D5, 21, "s4:gran_CL"),
    (0x6F1A0800, 0x6F1A0889, 53, "s4:ensure_T"),
    (0x6F1A2C50, 0x6F1A2CD9, 53, "s4:ensure_T2"),
    (0x6F1A5410, 0x6F1A549F, 59, "s4:ensure_CB"),
    (0x6F1A54A0, 0x6F1A552F, 59, "s4:ensure_CL"),
    (0x6F1A0440, 0x6F1A0495, 36, "s4:lazy_T"),
    (0x6F1A2750, 0x6F1A27A5, 36, "s4:lazy_T2"),
    (0x6F1A5B90, 0x6F1A5C19, 53, "s4:lazy_CB"),
    (0x6F1A5C20, 0x6F1A5CA9, 53, "s4:lazy_CL"),
    (0x6F1A0660, 0x6F1A06FC, 64, "s4:insert_T"),
    (0x6F1A2940, 0x6F1A2A21, 89, "s4:insert_T2"),
    (0x6F1A5590, 0x6F1A5671, 89, "s4:insert_CB"),
    (0x6F1A5680, 0x6F1A5761, 89, "s4:insert_CL"),
    (0x6F1A0A40, 0x6F1A0AB3, 50, "s4:lookup_T"),
    (0x6F1A3080, 0x6F1A30F2, 50, "s4:lookup_T2"),
    (0x6F1A5CB0, 0x6F1A5D3B, 42, "s4:lookup_CB"),
    (0x6F1A5D40, 0x6F1A5DCB, 42, "s4:lookup_CL"),
    (0x6F1A0550, 0x6F1A0573, 16, "s4:rel_T"),
    (0x6F1A2910, 0x6F1A293A, 16, "s4:rel_T2"),
    (0x6F1A5530, 0x6F1A555A, 16, "s4:rel_CB"),
    (0x6F1A5560, 0x6F1A558A, 16, "s4:rel_CL"),
    (0x6F1A0580, 0x6F1A0652, 78, "s4:fac_T"),
    (0x6F1A2A30, 0x6F1A2B18, 81, "s4:fac_T2"),
    (0x6F1A5770, 0x6F1A5858, 81, "s4:fac_CB"),
    (0x6F1A5860, 0x6F1A5948, 81, "s4:fac_CL"),
    (0x6F1A2E60, 0x6F1A2F30, 75, "s4:take_T2"),
    (0x6F1A5EB0, 0x6F1A5F83, 75, "s4:take_CB"),
    (0x6F1A5F90, 0x6F1A6060, 75, "s4:take_CL"),
    (0x6F1A1580, 0x6F1A15F6, 30, "s4:ctor_T2tab"),
    (0x6F1A16D0, 0x6F1A1943, 196, "s4:nctor_T2"),
    (0x6F1A4620, 0x6F1A46FB, 91, "s4:nctor_CB"),
    (0x6F1A4700, 0x6F1A47EB, 94, "s4:nctor_CL"),
    (0x6F1A1A50, 0x6F1A1A9D, 34, "s4:memdtor_T2"),
    (0x6F1A1B40, 0x6F1A1BC5, 49, "s4:ndtor_T2"),
    (0x6F1A4B30, 0x6F1A4B75, 29, "s4:ndtor_CB"),
    (0x6F1A4B80, 0x6F1A4BC5, 29, "s4:ndtor_CL"),
    (0x6F1A43E0, 0x6F1A4440, 37, "s4:entrydel_CB"),
    (0x6F1A4440, 0x6F1A44A0, 37, "s4:entrydel_CL"),
    (0x6F1A44A0, 0x6F1A44CB, 18, "s4:contdel_CB"),
    (0x6F1A44D0, 0x6F1A44FB, 18, "s4:contdel_CL"),
    (0x6F1A4500, 0x6F1A452B, 18, "s4:tbldel_CB"),
    (0x6F1A4530, 0x6F1A455B, 18, "s4:tbldel_CL"),
    (0x6F1A48B0, 0x6F1A48D5, 18, "s4:reset_CB"),
    (0x6F1A48E0, 0x6F1A4905, 18, "s4:reset_CL"),
    (0x6F1A45E0, 0x6F1A4618, 23, "s4:propfree_CB"),
    (0x6F1A50D0, 0x6F1A5182, 69, "s4:shared_50d0"),
    (0x6F1A61C0, 0x6F1A633B, 135, "s4:shared_61c0"),
    (0x6F1A3EA0, 0x6F1A3EED, 34, "s4:naked_3ea0"),
    (0x6F1A4020, 0x6F1A40A5, 49, "s4:naked_4020"),
    (0x6F1A40B0, 0x6F1A4135, 49, "s4:naked_40b0"),
    (0x6F1A6B00, 0x6F1A6B43, 29, "s4:helper_CB6b00"),
    (0x6F1A6B50, 0x6F1A6B93, 29, "s4:helper_CL6b50"),
    (0x6F1A3E20, 0x6F1A3E5D, 22, "s4:framedel_CB3e20"),
    (0x6F1A3E60, 0x6F1A3E9D, 22, "s4:framedel_CL3e60"),
    (0x6F1A42E0, 0x6F1A431D, 22, "s4:framedel_CBvar42e0"),
    (0x6F1A2060, 0x6F1A2082, 13, "s4:releaselib_T2"),
    (0x6F1A4140, 0x6F1A41D0, 47, "s4:tabclean_CB"),
]


def run_s4(img):
    w("== S3 事实㊳ 家族拓扑体界（四胞胎＋变体族＋naked 区） ==")
    ok = True
    for va, we, wc, tag in EXTS:
        ok &= extent(img, va, we, wc, tag)
    ok_r = range_count_eq(img, 0x6F1A1BD0, 0x6F1A1C60, 47, "s4:tabclean_T2_rng")
    ok_r &= range_count_eq(img, 0x6F1A41D0, 0x6F1A4260, 47, "s4:tabclean_CL_rng")
    ok_r &= range_count_eq(img, 0x6F19FE90, 0x6F19FEC4, 21, "s4:box_T_rng")
    ok_r &= range_count_eq(img, 0x6F1A1C60, 0x6F1A1C94, 21, "s4:box_T2_rng")
    ok_r &= range_count_eq(img, 0x6F1A4260, 0x6F1A4294, 21, "s4:box_CL_rng")
    ok_r &= range_count_eq(img, 0x6F1A42A0, 0x6F1A42D4, 21, "s4:box_CB_rng")
    ok_r &= range_count_eq(img, 0x6F1A0E70, 0x6F1A0EA4, 21, "s4:box_Ttake_rng")
    ok_r &= pins(img, [(0x6F1A4320, "push esi"), (0x6F1A4321, "mov esi, ecx"),
                       (0x6F1A4323, "call 0x6f1a6b50")], "s4:framedel_CLvar4320")
    ok_t = pins(img, [
        (0x6F1A0E03, "mov ecx, 0x6fbe3fec"),
        (0x6F1A0E0A, "call 0x6f1a0a40"),
        (0x6F1A0E26, "call 0x6f1a0660"),
        (0x6F1A0E63, "mov edx, 0x6f964d7c"),
        (0x6F1A0E6A, "jmp 0x6f04f1c0"),
    ], "s4:take_T_0e00")
    w("  四胞胎＝容器清理×4＝53／数组重分配×4＝117／扩容 CB·CL＝208×2（T 0200↔T2 2510 "
      "208 在档㉜）／clear×4＝13／atexit dtor×4＝43／释放×4＝16／摘链箱×4＝21（fe90·1c60 "
      "4260·42a0）＋T-take funclet 箱 0e70＝21；变体族＝T 工厂 78（余三 81）／T 插体 64 条 "
      "ret 0xc 形（余三 89 条 Insert(node,hash) 形）／查 T·T2＝50 条 vs CB·CL＝42 条／"
      "ensure T·T2＝53 vs CB·CL＝59／惰建 T·T2＝36 vs CB·CL＝53＝%s／%s／%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_r else "MISMATCH",
         "OK" if ok_t else "MISMATCH"))


# ---------------------------------------------------------------- S5 标签站
TAG_SETS = [
    (0x6FB82314, "STRINGREF", [0x6F1A017A, 0x6F1A0563, 0x6F1A0592, 0x6F1A0963]),
    (0x6FB8232C, "arrSTRINGREF", [0x6F19FD4D, 0x6F1A0B61, 0x6F1A0B7E, 0x6F1A0C1B]),
    (0x6FB823D8, "CAnimList", [0x6F1A2192, 0x6F1A292A, 0x6F1A2A42, 0x6F1A2D73]),
    (0x6FB823F0, "ANIM", [0x6F1A1A91, 0x6F1A31D6, 0x6F1A31F3, 0x6F1A32F4]),
    (0x6FB82404, "arrCAnimList", [0x6F1A1B0D, 0x6F1A3381, 0x6F1A339E, 0x6F1A343B]),
    (0x6FB82474, "CLinkList", [0x6F1A4BB2, 0x6F1A557A, 0x6F1A5872, 0x6F1A5D53]),
    (0x6FB8248C, "CBoneList", [0x6F1A4B62, 0x6F1A554A, 0x6F1A5782, 0x6F1A5CC3]),
    (0x6FB824A4, "PROPARRAY", [0x6F1A3EE1, 0x6F1A621F, 0x6F1A623C, 0x6F1A6327]),
    (0x6FB824BC, "arrCLinkList", [0x6F1A3FDD, 0x6F1A64F1, 0x6F1A650E, 0x6F1A65AB]),
    (0x6FB824F4, "arrCBoneList", [0x6F1A3F5D, 0x6F1A63B1, 0x6F1A63CE, 0x6F1A646B]),
]
TAG_ZERO = [0x6FB82364, 0x6FB823A0, 0x6FB8243C, 0x6FB8252C, 0x6FB82564]


def run_s5(img):
    w("== S4 事实㊴ 全 .text 标签站普查（10 家族 tag×4 站＋伴生 tag 零推站） ==")
    total = 0
    ok = True
    for tagva, name, want in TAG_SETS:
        got = push_stations(img, tagva)
        ok1 = got == want
        check("s5:%s" % name, ok1, "got %s want %s" % ([hex(x) for x in got],
                                                       [hex(x) for x in want]))
        ok &= ok1
        total += len(got)
    check("s5:total40", total == 40, "%d" % total)
    ok_z = True
    for tagva in TAG_ZERO:
        got = push_stations(img, tagva)
        ok_z &= (got == [])
        check("s5:zero:%08x" % tagva, got == [], "%s" % [hex(x) for x in got])
    w("  40 站全表钉＝%s（总 %d）；TSHashObject/TSHashTable 伴生 tag 五件零推站＝%s；"
      "轮 70 三带 27 站订正＝带界 [0x6f1a0400,0x6f1a5a00) 外 13 站（0x6f19fce0 清理／"
      "0x6f1a0150·0950 T 侧／0x6f1a2160·2d60 T2 侧／0x6f1a61c0·6340·6480 共享数组带）"
      % ("OK" if ok else "MISMATCH", total, "OK" if ok_z else "MISMATCH"))


# ---------------------------------------------------------------- S6 全库口径
def run_s6(img):
    w("== S5 事实㊵ 全库口径＝$TSExplicitList@ 156 数组 tag·串/表域四实例化 ==")
    d = img.data
    cnt = d.count(b"$TSExplicitList@")
    check("s6:tagcount", cnt == 156, "%d" % cnt)
    ok = True
    for va in (0x6FB8232C, 0x6FB82404, 0x6FB824BC, 0x6FB824F4):
        ok &= d[img.off(va):img.off(va) + 4] == b".?AV"
    check("s6:fourtags", ok, "四实例化数组 tag 在 0x6fb8232c/82404/824bc/824f4")
    ok_e = raw_eq(img, 0x6FB82364,
                  b".?AV?$TSHashObject@USTRINGREF@@VHASHKEY_STRI@@@@\x00")
    ok_e &= raw_eq(img, 0x6FB823A0,
                   b".?AV?$TSHashTable@USTRINGREF@@VHASHKEY_STRI@@@@\x00")
    ok_e &= raw_eq(img, 0x6FB8243C,
                   b".?AV?$TSHashTable@UCAnimList@@VHASHKEY_STRI@@@@\x00")
    ok_e &= raw_eq(img, 0x6FB8252C,
                   b".?AV?$TSHashTable@UCLinkList@@VHASHKEY_STRI@@@@\x00")
    ok_e &= raw_eq(img, 0x6FB82564,
                   b".?AV?$TSHashTable@UCBoneList@@VHASHKEY_STRI@@@@\x00")
    col_e10 = u32(img, 0x6F964E10 - 4)
    col_e18 = u32(img, 0x6F964E18 - 4)
    ok_a = u32_eq(img, 0x6F964E0C, 0x6FA75040)
    ok_a &= u32_eq(img, 0x6F964E14, 0x6FA74FB0)
    nm_e10 = cstr(img, u32(img, col_e10 + 12) + 8)
    nm_e18 = cstr(img, u32(img, col_e18 + 12) + 8)
    ok_n = nm_e10 == ".?AV?$CMemBlockT@UStringElement@@@NTempest@@"
    ok_n &= nm_e18 == ".?AV?$CDynTable@UStringElement@@@NTempest@@"
    check("s6:adjacent_vts", ok_a and ok_n, "%r / %r" % (nm_e10, nm_e18))
    w("  全库 $TSExplicitList@ 数组 tag＝%d 个（156 实例化·UI/渲染/DB 各子系统广布）＝%s；"
      "串/表域家族＝锚定四元素 {STRINGREF, CAnimList, CBoneList, CLinkList}；伴生 "
      "TSHashObject/TSHashTable<…,HASHKEY_STRI> tag＝RTTI/分配元数据承载零 .text 推站＝%s；"
      "vt 簇邻接精化＝0x6f964e10/e18＝NTempest 内存基建（CMemBlockT/CDynTable<StringElement>）"
      "·0x6f964d40＝CPlaneParticleEmitter（粒子域邻接）＝%s"
      % (cnt, "OK" if cnt == 156 else "MISMATCH", "OK" if (ok_e and ok_z5(img)) else "MISMATCH",
         "OK" if (ok_a and ok_n) else "MISMATCH"))


def ok_z5(img):
    return all(push_stations(img, t) == [] for t in TAG_ZERO)


# ---------------------------------------------------------------- S7 EH funclet
def run_s7(img):
    w("== S6 事实㊶ EH funclet 八件 twins＋thunk→容器清理＋naked 初始化双桩 ==")
    ok = pins(img, [
        (0x6F8BCB70, "mov ecx, 0x6fbe3ff0"),
        (0x6F8BCB75, "jmp 0x6f19fca0"),
        (0x6F8BCB7A, "mov ecx, 0x6fbe4000"),
        (0x6F8BCB7F, "jmp 0x6f19fd60"),
        (0x6F8BCC10, "mov ecx, 0x6fbe4020"),
        (0x6F8BCC15, "jmp 0x6f1a1a10"),
        (0x6F8BCC1A, "mov ecx, 0x6fbe4030"),
        (0x6F8BCC1F, "jmp 0x6f1a1b30"),
        (0x6F8BCD50, "mov ecx, 0x6fbe4080"),
        (0x6F8BCD55, "jmp 0x6f1a3e20"),
        (0x6F8BCD5A, "mov ecx, 0x6fbe4090"),
        (0x6F8BCD5F, "jmp 0x6f1a4000"),
        (0x6F8BCD80, "mov ecx, 0x6fbe4058"),
        (0x6F8BCD85, "jmp 0x6f1a3e60"),
        (0x6F8BCD8A, "mov ecx, 0x6fbe4068"),
        (0x6F8BCD8F, "jmp 0x6f1a4010"),
    ], "s7:funclets")
    ok_t = raw_eq(img, 0x6F19FD60, b"\xe9\x7b\xff\xff\xff\xcc")
    ok_t &= raw_eq(img, 0x6F1A1B30, b"\xe9\x6b\xff\xff\xff\xcc")
    ok_t &= raw_eq(img, 0x6F1A4000, b"\xe9\xeb\xfe\xff\xff\xcc")
    ok_t &= raw_eq(img, 0x6F1A4010, b"\xe9\x5b\xff\xff\xff\xcc")
    ok_s = range_count_eq(img, 0x6F19FC40, 0x6F19FC60, 9, "s7:stub_fc40")
    ok_s &= range_count_eq(img, 0x6F19FC60, 0x6F19FC93, 9, "s7:stub_fc60")
    ok_s &= pin(img, 0x6F19FC8C, "mov dword ptr [ecx], 0x6f964d5c")
    w("  dtor funclet 对四组＝T {6f8bcb70→框析构 fca0／6f8bcb7a→thunk fd60→fce0}／"
      "T2 {6f8bcc10→1a10／6f8bcc1a→thunk 1b30→1aa0}／CB {6f8bcd50→框 3e20／"
      "6f8bcd5a→thunk 4000→3ef0}／CL {6f8bcd80→框 3e60／6f8bcd8a→thunk 4010→3f70}"
      "＝%s；CB/CL thunk 原始字节（E9 rel32＋int3）＝%s；entry-vt naked 初始化双桩 "
      "[fc40,fc60)＋[fc60,fc93) 各 9 条·fc8c 装 vt 0x6f964d5c＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_t else "MISMATCH",
         "OK" if ok_s else "MISMATCH"))


# ---------------------------------------------------------------- S8 caller 谱
E8_6B00 = [0x6F1A3AA4, 0x6F1A3E23, 0x6F1A3F0C, 0x6F1A4188, 0x6F1A42E3,
           0x6F1A43E7, 0x6F1A48BE, 0x6F1A4C9C, 0x6F1A51DD, 0x6F1A5427,
           0x6F1A6365, 0x6F1A6427, 0x6F1A67DF, 0x6F945EFE]
E8_6B50 = [0x6F1A3B24, 0x6F1A3E63, 0x6F1A3F8C, 0x6F1A4218, 0x6F1A4323,
           0x6F1A4447, 0x6F1A48EE, 0x6F1A4ECC, 0x6F1A523D, 0x6F1A54B7,
           0x6F1A64A5, 0x6F1A6567, 0x6F1A68DF, 0x6F945FAE]


def run_s8(img):
    w("== S7 caller 谱＝6b00/6b50 各 14 站＋容器清理 5＋ensure 3＋裸助体 ==")
    ok = call_eq(img, 0x6F1A6B00, E8_6B00, [], "s8:c6b00")
    ok &= call_eq(img, 0x6F1A6B50, E8_6B50, [], "s8:c6b50")
    ok &= call_eq(img, 0x6F19FCE0, [0x6F19FE40, 0x6F19FFA6, 0x6F1A00A3,
                                    0x6F1A01AB, 0x6F945D84], [0x6F19FD60],
                  "s8:cfce0")
    ok &= e8_len_eq(img, 0x6F1A3EF0, [0x6F1A4180, 0x6F1A44A6, 0x6F1A4913,
                                      0x6F1A4BEB, 0x6F945EF4], 1, "s8:c3ef0")
    ok &= e8_len_eq(img, 0x6F1A3F70, [0x6F1A4210, 0x6F1A44D6, 0x6F1A4933,
                                      0x6F1A4C2B, 0x6F945FA4], 1, "s8:c3f70")
    ok &= call_eq(img, 0x6F1A5410, [0x6F1A4178, 0x6F1A4BD5, 0x6F945EEA], [],
                  "s8:c5410")
    ok &= call_eq(img, 0x6F1A54A0, [0x6F1A4208, 0x6F1A4C15, 0x6F945F9A], [],
                  "s8:c54a0")
    ok &= e8_len_eq(img, 0x6F1A3EA0, [0x6F1A4366, 0x6F1A4386, 0x6F1A4569,
                                      0x6F1A45A9, 0x6F1A4B52, 0x6F1A4BA2,
                                      0x6F1A553A, 0x6F1A556A], 2, "s8:c3ea0")
    ok &= e8_len_eq(img, 0x6F1A4020, [0x6F1A4570, 0x6F1A4B59, 0x6F1A5541], 2,
                    "s8:c4020")
    ok &= e8_len_eq(img, 0x6F1A40B0, [0x6F1A45B0, 0x6F1A4BA9, 0x6F1A5571], 2,
                    "s8:c40b0")
    w("  6b00/6b50（CB/CL 侧 29 条 helper）各恰 14 直调站＝%s；fce0 E8 恰 5＋E9 1 "
      "（0x6f19fd60 thunk·轮 70 ㉘ 复钉）＝%s；CB/CL 容器清理 3ef0/3f70 各 E8 恰 5 "
      "（cleanup/contdel/rel 槽/clear/dtor）＋E9 1＝%s；clear 4bd0/4c10 调 ensure＋"
      "容器清理（5410/54a0 三站谱）＝%s；PROPARRAY 裸助体 3ea0 E8 恰 8＋E9 2、"
      "4020/40b0 各 E8 恰 3＋E9 2＝%s"
      % ("OK" if call_eq_ok("s8:c6b00") and call_eq_ok("s8:c6b50") else "…",
         "OK" if call_eq_ok("s8:cfce0") else "…",
         "OK" if call_eq_ok("s8:c3ef0") and call_eq_ok("s8:c3f70") else "…",
         "OK" if call_eq_ok("s8:c5410") and call_eq_ok("s8:c54a0") else "…",
         "OK" if call_eq_ok("s8:c3ea0") and call_eq_ok("s8:c4020")
         and call_eq_ok("s8:c40b0") else "…"))
    return ok


def call_eq_ok(tag):
    for c in CHECKS:
        if c[0] == tag:
            return c[1]
    return False


# ---------------------------------------------------------------- S9 孤体+CMem
ORPHANS = [0x6F1A0150, 0x6F1A2160, 0x6F1A2D60, 0x6F1A5CB0, 0x6F1A5D40,
           0x6F1A08F0, 0x6F1A0950, 0x6F1A45E0]
SOLO_CALLERS = [
    (0x6F1A0730, [0x6F1A09B8]),
    (0x6F1A2B60, [0x6F1A2DDE]),
    (0x6F1A59D0, [0x6F1A5D2E]),
    (0x6F1A5A80, [0x6F1A5DBE]),
    (0x6F1A6060, [0x6F1A5EE2]),
    (0x6F1A60E0, [0x6F1A5FC2]),
]
CMEM = [(0x6F1A6E80, 0x6F1A6ED5, 30), (0x6F1A6EE0, 0x6F1A6F0A, 18),
        (0x6F1A6F50, 0x6F1A6F97, 29), (0x6F1A6FA0, 0x6F1A6FCB, 15),
        (0x6F1A6FF0, 0x6F1A7036, 29), (0x6F1A7040, 0x6F1A706B, 18)]


def run_s9(img):
    w("== S8 事实㊷ 孤体子图（三通道零八体）＋CMemBlock 终局 ==")
    ok = True
    for fn in ORPHANS:
        e8, e9 = e89_census(img, fn)
        ok1 = e8 == [] and e9 == []
        check("s9:orphan_e:%08x" % fn, ok1, "E8 %s E9 %s" % ([hex(x) for x in e8],
                                                             [hex(x) for x in e9]))
        ok2 = imm_census(img, fn) == []
        check("s9:orphan_d:%08x" % fn, ok2,
              "dword %s" % [hex(x) for x in imm_census(img, fn)])
        ok &= ok1 and ok2
    ok_s = True
    for fn, want in SOLO_CALLERS:
        ok_s &= call_eq(img, fn, want, [], "s9:solo:%08x" % fn)
    ok_t = call_eq(img, 0x6F1A0E00, [0x6F13C6F5, 0x6F186AFA], [], "s9:c0e00")
    ok_c = True
    for va, we, wc in CMEM:
        ok_c &= extent(img, va, we, wc, "s9:cmem:%08x" % va)
    e8, e9 = e89_census(img, 0x6F1A6F50)
    check("s9:cmem6f50", e8 == [] and e9 == [], "孤体/未达")
    e8b, e9b = e89_census(img, 0x6F1A6FA0)
    check("s9:cmem6fa0", len(e8b) == 65 and e9b == [], "E8n %d" % len(e8b))
    ok_c &= call_eq(img, 0x6F1A6FF0, [0x6F88C53B, 0x6F88C569], [], "s9:cmem6ff0")
    e8c, e9c = e89_census(img, 0x6F1A7040)
    check("s9:cmem7040", e8c == [] and e9c == [], "vt 槽专有")
    w("  孤体子图＝{0150(T 29)·2160(T2 29)·2d60(T2 42)·5cb0(CB 42)·5d40(CL 42)·"
      "08f0(T 38)·0950(T 39)·45e0(CB 23)} E8/E9/dword 三通道全零＝%s；子图下游单站体"
      "（0730←0950／2b60←2d60／59d0←5cb0／5a80←5d40／6060←5eb0／60e0←5f90）各恰 1 "
      "直调＝%s；T 取用体 FUN_6f1a0e00＝轮 64 已档 HSTRINGREF 条目体·caller 恰 2 "
      "{0x6f13c6f5∈模型域容器真界待取证体／0x6f186afa∈FUN_6f186a90}＝%s；CMemBlock "
      "体带六件界钉＋6f50 零直调／6fa0 E8 恰 65（全局内存基建）／6ff0 恰 2 "
      "{0x6f88c53b,0x6f88c569}／7040 vt 槽专有＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_s else "MISMATCH",
         "OK" if ok_t else "MISMATCH", "OK" if ok_c else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_audio_tail71_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1()
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    run_s9(img)
    text = "\n".join(LINES) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines) sha256 %s" % (SUMM, len(LINES), sha))
    else:
        try:
            old = open(SUMM, "rb").read()
            ok_sum = old == text.encode("utf-8")
        except FileNotFoundError:
            ok_sum = False
        print("summary_hash_match=%s sha256 %s" % (ok_sum, sha))
        check("summary_hash", ok_sum, "vs %s" % SUMM)
    reds = [c for c in CHECKS if not c[1]]
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
