# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝T2＝CAnimList 全局表体级（表类层四体＋维护带孪生配对＋节点类布局
与取用/释放/析构＋EH 结构＋与 E-0304/E-0332/E-0306 词表域对账 join）
（2026-12-17，音频线轮 71 AUDIO-CALIST-EV·轮 70 自任接续刀；零桥 capstone＋PE 直读）。

任务面＝轮 70 沿留②「T2＝CAnimList 表体级」（E0281-NBR-EV 节事实㉚ 的 census 级升体级）。
本刀只做站级转录与 join：记录内业语义（+0x10 旗／+0x14 时长／+0x18 权重／分词 id 集／
打分／qsort）在 E-0304·E-0332·E-0306 已登记＝引用不重证。

查库先行（零 REA job·命中即引用）：
  - e0281.md E0281-NBR-EV 节事实㉚㉛（T2 身份／vt／十对孪生／读者两站）；
    E0281-TBLPRIM／GROW／STUB／NBR-EV 节（T 侧维护带与成员类体级）。
  - E-0304 L334（媒体构造 FUN_6f1a16d0 逐序列取名＋FUN_6f18e410 分词查找）／
    E-0332 L82·L90（媒体侧分词＋每序列一条 0x1c 步记录布局）／E-0306 L184
    （单序列打分 FUN_6f1828e0·qsort＋比较器 FUN_6f1a1f70 升序）／E-0311 L94
    （IAT 0x6f94e42c＝MSVCR120!qsort）／e0300-splat-defer 摘要 L17
    （0x6f019a00＝孤立 ret 桩）＝join。
  真空洞＝T2 表类层四体站级／维护带孪生配对／节点类取用-释放-析构站级／EH＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-17 E0281-CALIST-EV 节）：
  A. T2 维护带＝T 维护带十一对孪生体助记符逐位相等；槽加数 4（T＝0xc）·表头框加数
     0xc（T＝0x14）⇒ CAnimList 节点两框 {+4/+8 桶框, +0xc/+0x10 表框}。
  B. 表类层四体＝按名查 FUN_6f1a3080 50 条／插体 FUN_6f1a2940 89 条（Insert(node,hash)
     形·无 vt+4 建节点）／节点工厂 vt+4 FUN_6f1a2a30 81 条（vt 槽专有·直调零）／
     摘除体 FUN_6f1a3700 46 条。
  C. 节点类＝CAnimList 0x2cB {+0 哈希,+4/+8 桶框,+0xc/+0x10 表框,+0x14 名 char*,
     +0x18 引用计数,+0x1c ANIM 记录数组容器}；取用 FUN_6f1a2e60 75 条（查→建→插→
     strdup 名→inc 引用计数→返节点）与释放 FUN_6f1a2060 13 条成对＝引用计数 intern；
     dtor FUN_6f1a1b40 49 条（T 条目父清理孪生）＋成员 dtor FUN_6f1a1a50 34 条。
  D. ctor FUN_6f1a16d0 196 条站级骨架（行枚举站／分词站／reserve 站／qsort 站）＝
     在档语义的站级承载；EH＝取用体 unwind 调孤立 ret 桩·ctor unwind 两级成员逆序析构。

用法：python -I evidence/parsers/probe_e0281_calist_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-calist-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "42daf445d929e131f9ef2093e1634e304212567f"  # 对账基点（台账末节轮 70）
R69_SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-r69-ev.txt")
R69_SHA = "63630e29106220cf7d8381213e8e682b66600cb5b362b6e9298e2bf420293293"
T = 0x6FBE3FEC     # STRINGREF 表静态对象
T2 = 0x6FBE401C    # CAnimList 表静态对象
CTOR = 0x6F19FB80
DTOR = 0x6F945D40
EB0 = 0x6F1A0EB0
FCE0 = 0x6F19FCE0
THUNK = 0x6F19FD60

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


def f32(img, va):
    return struct.unpack_from("<f", img.data, img.off(va))[0]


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
        for name, v, vs, ra, rs in img.secs:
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


def body_end(img, va, cap=0x1000):
    d = img.data
    o = img.off(va)
    code = d[o:o + cap]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    end = va
    cnt = 0
    for i in md.disasm(code, va):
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
    check(tag, ok, "end %s cnt %d" % (hex(end), cnt))
    return ok


def mnems(img, va, cap=0x1000):
    d = img.data
    o = img.off(va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    out = []
    for i in md.disasm(d[o:o + cap], va):
        out.append(i.mnemonic)
        if i.mnemonic.startswith("ret"):
            nxt = d[i.address - va + o + i.size: i.address - va + o + i.size + 8]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
        if i.address - va > cap - 16:
            break
    return out


def range_count(img, lo, hi):
    """自 lo 线性反汇编、地址 < hi 的指令数（邻体直连无分隔时切分用）。"""
    o = img.off(lo)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    cnt = 0
    for i in md.disasm(img.data[o:o + (hi - lo) * 2], lo):
        if i.address >= hi:
            break
        cnt += 1
    return cnt


def range_count_eq(img, lo, hi, want, tag):
    got = range_count(img, lo, hi)
    check(tag, got == want, "got %d want %d" % (got, want))
    return got == want


def twin_eq(img, a, b, want_cnt, tag):
    ma, mb = mnems(img, a), mnems(img, b)
    ok = ma == mb and len(ma) == want_cnt
    check(tag, ok, "%d vs %d" % (len(ma), len(mb)))
    return ok


def blob(path):
    out = subprocess.run(["git", "show", BASE + ":" + path], cwd=ROOT, capture_output=True)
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
    w("== S1 对账 join＋在档标记（基点 %s blob）==" % BASE[:8])
    ok_r = summ_sha(R69_SUMM) == R69_SHA
    check("s1:r69_summ_sha", ok_r, R69_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    ok_sec = e281 is not None and "E0281-NBR-EV".encode() in e281
    check("s1:nbr_section", ok_sec, "e0281 含 E0281-NBR-EV")
    ok_led = led is not None and "### 轮 70：AUDIO-R69-EV".encode() in led \
        and "沿留移交（轮 71 起）".encode() in led and "### 轮 71".encode() not in led
    check("s1:ledger_tail", ok_led, "台账末节=轮 70·轮 71 空")
    ok_item = led is not None and "②T2＝CAnimList 表体级".encode() in led
    check("s1:ledger_item", ok_item, "轮 70 沿留②原文")
    joins = [
        ("docs/evidence/e0304.md", "媒体构造 `FUN_6f1a16d0` 逐序列取名"),
        ("docs/evidence/e0332.md", "每序列一条 0x1c 步记录"),
        ("docs/evidence/e0306.md", "单序列打分 `FUN_6f1828e0("),
        ("docs/evidence/e0311.md", "MSVCR120.dll!qsort"),
        ("evidence/summaries/e0300-splat-defer-ev.txt", "0x6f019a00"),
    ]
    miss_j = []
    for p, s_ in joins:
        b = blob(p)
        if b is None or s_.encode() not in b:
            miss_j.append(p)
    check("s1:joins", not miss_j, str(miss_j))
    w("  轮 70 摘要件 sha256＝%s；e0281.md 含 E0281-NBR-EV 节＝%s；台账末节=轮 70（轮 71 空）"
      "＝%s；沿留②原文在档＝%s" % ("OK" if ok_r else "MISMATCH",
                             "OK" if ok_sec else "MISMATCH",
                             "OK" if ok_led else "MISMATCH",
                             "OK" if ok_item else "MISMATCH"))
    w("  在档 join 五标记（E-0304 媒体构造逐序列取名／E-0332 每序列一条 0x1c 步记录／"
      "E-0306 单序列打分＋qsort／E-0311 qsort IAT／E-0300 splat-defer 孤立 ret 桩）＝%s→"
      "**记录内业语义已在档＝本刀只做站级转录，不重证**" % (
          "OK" if not miss_j else "MISMATCH"))


T2_TWINS = [
    (0x6F1A0440, 0x6F1A2750, 36, "s2:twin_lazy"),
    (0x6F1A0800, 0x6F1A2C50, 53, "s2:twin_ensure"),
    (0x6F1A0200, 0x6F1A2510, 208, "s2:twin_grow"),
    (0x6F1A0CB0, 0x6F1A35C0, 97, "s2:twin_cb0"),
    (0x6F1A0AF0, 0x6F1A3310, 117, "s2:twin_af0"),
    (0x6F1A0030, 0x6F1A1F90, 21, "s2:twin_0030a"),
    (0x6F1A0030, 0x6F1A1FD0, 21, "s2:twin_0030b"),
    (0x6F1A0C30, 0x6F1A3450, 32, "s2:twin_c30a"),
    (0x6F1A0C30, 0x6F1A34A0, 32, "s2:twin_c30b"),
    (0x6F1A0070, 0x6F1A2010, 18, "s2:twin_reinit"),
    (0x6F1A00A0, 0x6F1A2040, 8, "s2:twin_clear"),
]


def run_s2(img):
    w("== S2 T2 维护带＝T 维护带十一对孪生＋加数双钉 ==")
    ok_t = True
    for a, b, cnt, tag in T2_TWINS:
        ok_t &= twin_eq(img, a, b, cnt, tag)
    ok_p = pins(img, [
        (0x6F1A15CB, "cmp dword ptr [esi + 4], 0xc"),
        (0x6F19FBCB, "cmp dword ptr [esi + 4], 0x14"),
        (0x6F1A2761, "mov dword ptr [esi + 0x24], 3"),
        (0x6F1A2768, "call 0x6f1a35c0"),
        (0x6F1A2776, "cmp dword ptr [esi], 4"),
        (0x6F1A277D, "call 0x6f1a37c0"),
    ], "s2:pins")
    w("  十一对孪生体助记符序列逐位相等＝惰建 0440↔2750(36)／保底 0800↔2c50(53)／扩容 "
      "0200↔2510(208)／槽阵分配 cb0↔35c0(97)／数组重分配 af0↔3310(117)／粒度取幂 "
      "0030↔1f90·1fd0(21×2)／reserve c30↔3450·34a0(32×2)／框按加数重置 0070↔2010(18)／"
      "容器 clear 00a0↔2040(8)＝%s" % ("OK" if ok_t else "MISMATCH"))
    w("  加数双钉＝T 表头框 0x14／T2 表头框 0xc；T2 惰建 FUN_6f1a2750 槽加数 **4**（[esi+0x24]"
      "=3 四桶→FUN_6f1a35c0(&this+0x14,4)→逐槽 cmp [槽],4）6 站＝%s→**CAnimList 节点两框＝"
      "{+4/+8 桶框, +0xc/+0x10 表框}**（T 节点＝{+0xc.. 桶框, +0x14.. 表框}）" % (
          "OK" if ok_p else "MISMATCH"))


FIND_PINS = [
    (0x6F1A3086, "cmp dword ptr [ebx + 0x24], -1"),
    (0x6F1A308C, "xor eax, eax"),
    (0x6F1A3090, "ret 4"),
    (0x6F1A3095, "push dword ptr [ebp + 8]"),
    (0x6F1A3098, "call 0x6f120694"),
    (0x6F1A309D, "mov edi, eax"),
    (0x6F1A30A1, "and ecx, dword ptr [ebx + 0x24]"),
    (0x6F1A30AA, "mov esi, dword ptr [ecx + edx*4 + 8]"),
    (0x6F1A30AE, "test esi, esi"),
    (0x6F1A30B0, "jle 0x6f1a30e0"),
    (0x6F1A30B2, "cmp dword ptr [esi], edi"),
    (0x6F1A30B6, "push 0x7fffffff"),
    (0x6F1A30BB, "push dword ptr [ebp + 8]"),
    (0x6F1A30BE, "push dword ptr [esi + 0x14]"),
    (0x6F1A30C1, "call 0x6f120682"),
    (0x6F1A30C8, "je 0x6f1a30e9"),
    (0x6F1A30D8, "mov esi, dword ptr [eax + esi + 4]"),
    (0x6F1A30DE, "jg 0x6f1a30b2"),
    (0x6F1A30E2, "xor eax, eax"),
    (0x6F1A30EA, "mov eax, esi"),
    (0x6F1A30EF, "ret 4"),
]


def run_s3(img):
    w("== S3 T2 按名查体 FUN_6f1a3080 ==")
    ok_b = extent(img, 0x6F1A3080, 0x6F1A30F2, 50, "s3:body")
    ok_p = pins(img, FIND_PINS, "s3:pins")
    ok_t = twin_eq(img, 0x6F1A0A40, 0x6F1A3080, 50, "s3:twin_a40")
    w("  extent [0x6f1a3080,0x6f1a30f2) 50 条·ret 4 {名}＝%s；%d 站＝%s；与 T 按名查 "
      "FUN_6f1a0a40 助记符逐位相等＝%s" % ("OK" if ok_b else "MISMATCH", len(FIND_PINS),
                                    "OK" if ok_p else "MISMATCH",
                                    "OK" if ok_t else "MISMATCH"))
    w("  形＝mask [T2+0x24]==-1→0／Storm!#590(名)→桶=哈希&mask→头=[槽+8]／哈希门 cmp "
      "[节点],哈希（**节点 +0＝哈希**·T 节点＋8）→#509 fold([节点+0x14] **名 char***,名,"
      "0x7fffffff)==0 命中→返节点；未中 next=[[槽+0]+节点+4]=[节点+8]（桶框 node+4）")


INSERT_PINS = [
    (0x6F1A2948, "cmp dword ptr [esi + 0x24], -1"),
    (0x6F1A294E, "call 0x6f1a2750"),
    (0x6F1A2953, "mov ebx, dword ptr [ebp + 0xc]"),
    (0x6F1A295A, "and edi, dword ptr [esi + 0x24]"),
    (0x6F1A295E, "call 0x6f1a2c50"),
    (0x6F1A296C, "mov eax, dword ptr [esi + 0x1c]"),
    (0x6F1A2972, "mov edi, dword ptr [ebp + 8]"),
    (0x6F1A2975, "lea ebx, [eax + ecx*4]"),
    (0x6F1A2978, "test edi, edi"),
    (0x6F1A297C, "mov edx, dword ptr [ebx]"),
    (0x6F1A297E, "add edx, edi"),
    (0x6F1A2982, "lea edx, [ebx + 4]"),
    (0x6F1A29AE, "mov dword ptr [edx], 0"),
    (0x6F1A29BB, "mov ecx, dword ptr [ebx + 4]"),
    (0x6F1A29BE, "mov dword ptr [edx], ecx"),
    (0x6F1A29C6, "mov dword ptr [ecx + 4], edi"),
    (0x6F1A29C9, "mov dword ptr [ebx + 4], edx"),
    (0x6F1A29D0, "mov edx, dword ptr [esi + 4]"),
    (0x6F1A29D3, "add edx, edi"),
    (0x6F1A2A09, "mov ecx, dword ptr [esi + 8]"),
    (0x6F1A2A0C, "mov dword ptr [edx], ecx"),
    (0x6F1A2A14, "mov dword ptr [ecx + 4], edi"),
    (0x6F1A2A18, "mov dword ptr [esi + 8], edx"),
    (0x6F1A2A1E, "ret 8"),
]

TINSERT_PINS = [
    (0x6F1A0668, "cmp dword ptr [esi + 0x24], -1"),
    (0x6F1A066E, "call 0x6f1a0440"),
    (0x6F1A0673, "mov ebx, dword ptr [ebp + 8]"),
    (0x6F1A067E, "call 0x6f1a0800"),
    (0x6F1A069D, "mov ecx, esi"),
    (0x6F1A06A0, "call dword ptr [edx + 4]"),
    (0x6F1A06A3, "mov ebx, eax"),
    (0x6F1A06A9, "mov edx, dword ptr [esi + 4]"),
    (0x6F1A06AC, "add edx, ebx"),
    (0x6F1A06F3, "mov dword ptr [esi + 8], edx"),
    (0x6F1A06F9, "ret 0xc"),
]

FACT_PINS = [
    (0x6F1A2A39, "or eax, 8"),
    (0x6F1A2A40, "push -2"),
    (0x6F1A2A42, "push 0x6fb823d8"),
    (0x6F1A2A47, "add eax, 0x2c"),
    (0x6F1A2A4B, "call 0x6f120628"),
    (0x6F1A2A50, "mov ebx, dword ptr [ebp + 8]"),
    (0x6F1A2A57, "je 0x6f1a2aa5"),
    (0x6F1A2A59, "mov dword ptr [esi + 4], 0"),
    (0x6F1A2A98, "mov dword ptr [esi + 0x28], 0"),
    (0x6F1A2A9F, "mov edx, dword ptr [ebx]"),
    (0x6F1A2AA1, "add edx, esi"),
    (0x6F1A2AA5, "xor esi, esi"),
    (0x6F1A2AD9, "lea edi, [ebx + 4]"),
    (0x6F1A2ADC, "mov dword ptr [edx], edi"),
    (0x6F1A2AE1, "mov dword ptr [edx + 4], eax"),
    (0x6F1A2B0E, "mov dword ptr [edi + 4], esi"),
    (0x6F1A2B15, "ret 0xc"),
]


def run_s4(img):
    w("== S4 T2 插体 FUN_6f1a2940（Insert(node,hash) 形）＋T 插体对照＋节点工厂 vt+4 ==")
    ok_b = extent(img, 0x6F1A2940, 0x6F1A2A21, 89, "s4:insert_body")
    ok_p = pins(img, INSERT_PINS, "s4:insert_pins")
    ok_c = pins(img, TINSERT_PINS, "s4:tinsert_pins")
    ok_f = extent(img, 0x6F1A2A30, 0x6F1A2B18, 81, "s4:factory_body")
    ok_fp = pins(img, FACT_PINS, "s4:factory_pins")
    ok_x = call_eq(img, 0x6F1A2A30, [], [], "s4:factory_calls")
    ok_x &= census_eq(img, 0x6F1A2A30, [0x6F964D9C], "s4:factory_refs")
    no_vt4 = all(not (i.startswith("call") and "[edx + 4]" in i)
                 for i in ["%s %s" % (x.mnemonic, x.op_str)
                           for x in img.md.disasm(img.r(0x6F1A2940, 0xE1), 0x6F1A2940)])
    check("s4:insert_no_vt4", no_vt4, "插体零 call [edx+4]")
    w("  T2 插体 [0x6f1a2940,0x6f1a2a21) 89 条·ret 8 {节点=[ebp+8], 哈希=[ebp+0xc]}＝%s；"
      "%d 站＝%s；体内零 call [edx+4]（不经 vt+4 建节点）＝%s" % (
          "OK" if ok_b else "MISMATCH", len(INSERT_PINS),
          "OK" if ok_p else "MISMATCH", "OK" if no_vt4 else "MISMATCH"))
    w("  对照 T 插体 FUN_6f1a0660（ret 0xc {哈希,参2,参3}·vt+4 call [edx+4]@6a0 建节点后"
      "仅表框舞步一段）%d 站＝%s→T2 插体＝惰建 2750→保底 2c50→槽框舞步（节点框=[槽]+节点"
      "＝node+4）→表框舞步（节点框=[T2+4]+节点＝node+0xc）两段" % (
          len(TINSERT_PINS), "OK" if ok_c else "MISMATCH"))
    w("  节点工厂 vt+4 FUN_6f1a2a30 [0x6f1a2a30,0x6f1a2b18) 81 条·ret 0xc＝%s；%d 站＝%s"
      "（#401(参2+0x2c, \".?AUCAnimList@@\", -2, 参3|8)→零带 +4..+0x28→桶框链接）；"
      "E8／E9 零·全镜像唯一引用＝vt 0x6f964d98+4＝%s→vt 槽专有" % (
          "OK" if ok_f else "MISMATCH", len(FACT_PINS),
          "OK" if ok_fp else "MISMATCH", "OK" if ok_x else "MISMATCH"))


REMOVE_PINS = [
    (0x6F1A3704, "mov esi, dword ptr [ebp + 8]"),
    (0x6F1A3707, "cmp dword ptr [esi + 8], 0"),
    (0x6F1A370B, "je 0x6f1a3774"),
    (0x6F1A3711, "test edi, edi"),
    (0x6F1A3713, "je 0x6f1a3741"),
    (0x6F1A3720, "lea eax, [esi + 4]"),
    (0x6F1A3728, "mov dword ptr [ecx], edi"),
    (0x6F1A3733, "mov dword ptr [esi + 4], 0"),
    (0x6F1A373A, "mov dword ptr [esi + 8], 0"),
    (0x6F1A3741, "lea edx, [esi + 0xc]"),
    (0x6F1A3752, "not ecx"),
    (0x6F1A375D, "mov dword ptr [ecx], esi"),
    (0x6F1A3767, "mov dword ptr [edx], 0"),
    (0x6F1A376D, "mov dword ptr [edx + 4], 0"),
    (0x6F1A3776, "ret 4"),
]


def run_s5(img):
    w("== S5 T2 摘除体 FUN_6f1a3700 ==")
    ok_b = extent(img, 0x6F1A3700, 0x6F1A3779, 46, "s5:body")
    ok_p = pins(img, REMOVE_PINS, "s5:pins")
    w("  extent [0x6f1a3700,0x6f1a3779) 46 条·ret 4 {节点}＝%s；%d 站＝%s" % (
        "OK" if ok_b else "MISMATCH", len(REMOVE_PINS), "OK" if ok_p else "MISMATCH"))
    w("  形＝[节点+8]==0→直接返／否则桶框舞步 {节点+4／+8} 清零→表框舞步 {节点+0xc／+0x10} "
      "清零（不释放节点·不调表 vt）")


ACQ_PINS = [
    (0x6F1A2E65, "push 0x6f8bcc51"),
    (0x6F1A2E88, "mov esi, edx"),
    (0x6F1A2E8A, "mov ebx, ecx"),
    (0x6F1A2E8C, "push ebx"),
    (0x6F1A2E8D, "mov ecx, 0x6fbe401c"),
    (0x6F1A2E92, "call 0x6f1a3080"),
    (0x6F1A2E97, "mov edi, eax"),
    (0x6F1A2E99, "test edi, edi"),
    (0x6F1A2E9B, "jne 0x6f1a2f17"),
    (0x6F1A2E9E, "push 0x58"),
    (0x6F1A2EA0, "push 0x6f964da8"),
    (0x6F1A2EA5, "push 0x2c"),
    (0x6F1A2EA7, "call 0x6f120628"),
    (0x6F1A2EAC, "mov dword ptr [ebp - 0x10], eax"),
    (0x6F1A2EAF, "mov dword ptr [ebp - 0x14], eax"),
    (0x6F1A2EB9, "push dword ptr [ebp + 8]"),
    (0x6F1A2EBE, "push esi"),
    (0x6F1A2EBF, "call 0x6f1a16d0"),
    (0x6F1A2EC8, "xor edi, edi"),
    (0x6F1A2ECA, "push ebx"),
    (0x6F1A2ECB, "mov dword ptr [ebp - 4], 0xffffffff"),
    (0x6F1A2ED2, "call 0x6f120694"),
    (0x6F1A2ED7, "mov esi, eax"),
    (0x6F1A2EDE, "push esi"),
    (0x6F1A2EDF, "push edi"),
    (0x6F1A2EE0, "call 0x6f1a2940"),
    (0x6F1A2EE5, "mov dword ptr [edi], esi"),
    (0x6F1A2EEA, "cmp eax, ebx"),
    (0x6F1A2EEC, "je 0x6f1a2f17"),
    (0x6F1A2EF0, "je 0x6f1a2f04"),
    (0x6F1A2EF4, "push 0xad7"),
    (0x6F1A2EF9, "push 0x6f9518fc"),
    (0x6F1A2EFF, "call 0x6f1205ce"),
    (0x6F1A2F04, "push 0xad8"),
    (0x6F1A2F09, "push 0x6f9518fc"),
    (0x6F1A2F0E, "push ebx"),
    (0x6F1A2F0F, "call 0x6f120688"),
    (0x6F1A2F14, "mov dword ptr [edi + 0x14], eax"),
    (0x6F1A2F17, "inc dword ptr [edi + 0x18]"),
    (0x6F1A2F1A, "mov eax, edi"),
    (0x6F1A2F2D, "ret 4"),
]

REL_PINS = [
    (0x6F1A2063, "dec dword ptr [esi + 0x18]"),
    (0x6F1A2066, "jne 0x6f1a2080"),
    (0x6F1A2068, "push esi"),
    (0x6F1A2069, "mov ecx, 0x6fbe401c"),
    (0x6F1A206E, "call 0x6f1a3700"),
    (0x6F1A2073, "mov eax, dword ptr [0x6fbe401c]"),
    (0x6F1A2078, "mov ecx, 0x6fbe401c"),
    (0x6F1A207D, "push esi"),
    (0x6F1A207E, "call dword ptr [eax]"),
    (0x6F1A2081, "ret"),
]

NDT_PINS = [
    (0x6F1A1B43, "mov eax, dword ptr [esi + 0x14]"),
    (0x6F1A1B46, "test eax, eax"),
    (0x6F1A1B48, "je 0x6f1a1b5c"),
    (0x6F1A1B4C, "push 0xac8"),
    (0x6F1A1B51, "push 0x6f9518fc"),
    (0x6F1A1B57, "call 0x6f1205ce"),
    (0x6F1A1B5D, "mov edi, dword ptr [esi + 0xc]"),
    (0x6F1A1B6F, "lea eax, [esi + 0xc]"),
    (0x6F1A1B82, "mov dword ptr [esi + 0xc], 0"),
    (0x6F1A1B89, "mov dword ptr [esi + 0x10], 0"),
    (0x6F1A1B90, "lea edx, [esi + 4]"),
    (0x6F1A1BB6, "mov dword ptr [edx], 0"),
    (0x6F1A1BBC, "mov dword ptr [edx + 4], 0"),
    (0x6F1A1BC4, "ret"),
]

MEM_PINS = [
    (0x6F1A1A56, "cmp dword ptr [ebx + 4], esi"),
    (0x6F1A1A59, "jbe 0x6f1a1a84"),
    (0x6F1A1A60, "mov eax, dword ptr [ebx + 8]"),
    (0x6F1A1A63, "mov eax, dword ptr [eax + edi + 8]"),
    (0x6F1A1A69, "je 0x6f1a1a7a"),
    (0x6F1A1A6D, "push -2"),
    (0x6F1A1A6F, "push 0x6fb7a270"),
    (0x6F1A1A75, "call 0x6f1205ce"),
    (0x6F1A1A7B, "add edi, 0x1c"),
    (0x6F1A1A7E, "cmp esi, dword ptr [ebx + 4]"),
    (0x6F1A1A81, "jb 0x6f1a1a60"),
    (0x6F1A1A84, "mov eax, dword ptr [ebx + 8]"),
    (0x6F1A1A8B, "je 0x6f1a1a9c"),
    (0x6F1A1A91, "push 0x6fb823f0"),
    (0x6F1A1A97, "call 0x6f1205ce"),
    (0x6F1A1A9C, "ret"),
]


def run_s6(img):
    w("== S6 CAnimList 节点类＝取用／释放／dtor／成员 dtor ==")
    ok_b = True
    ok_b &= extent(img, 0x6F1A2E60, 0x6F1A2F30, 75, "s6:acq_body")
    ok_b &= extent(img, 0x6F1A2060, 0x6F1A2082, 13, "s6:rel_body")
    ok_b &= extent(img, 0x6F1A1B40, 0x6F1A1BC5, 49, "s6:ndt_body")
    ok_b &= extent(img, 0x6F1A1A50, 0x6F1A1A9D, 34, "s6:mem_body")
    ok_p = pins(img, ACQ_PINS, "s6:acq_pins")
    ok_p &= pins(img, REL_PINS, "s6:rel_pins")
    ok_p &= pins(img, NDT_PINS, "s6:ndt_pins")
    ok_p &= pins(img, MEM_PINS, "s6:mem_pins")
    ok_p &= pins(img, [
        (0x6F1A1A00, "add ecx, 4"),
        (0x6F1A1A03, "jmp 0x6f1a1a50"),
        (0x6F1A1B20, "jmp 0x6f1a1a50"),
    ], "s6:thunks")
    ok_t = twin_eq(img, 0x6F19FD70, 0x6F1A1B40, 49, "s6:twin_ndt")
    tags = [(0x6FB823F0, ".?AUANIM@@"), (0x6FB7A270, ".H")]
    ok_g = True
    for va, want in tags:
        got = img.cstr(va, 90)
        ok_g &= got == want
        check("s6:tag:%08x" % va, got == want, repr(got))
    n = len(ACQ_PINS) + len(REL_PINS) + len(NDT_PINS) + len(MEM_PINS) + 3
    w("  **取用体 FUN_6f1a2e60 [2e60,2f30) 75 条·ret 4·SEH 0x6f8bcc51**（ecx=名,edx=模型,"
      "[ebp+8]=词表）＝按名查 T2→miss 则 #401(0x2c,\"SprAnimList.cpp\",0x58,0)＋ctor "
      "FUN_6f1a16d0(节点,模型,词表)→#590(名)→FUN_6f1a2940(节点,哈希)→[节点]=哈希→名≠节点"
      "+0x14 则释放旧名(stpl.h 0xad7)＋#507 strdup(名)(0xad8)→[节点+0x14]→inc [节点+0x18]→"
      "返节点")
    w("  释放体 FUN_6f1a2060 [2060,2082) 13 条＝dec [节点+0x18]→非零返；归零→FUN_6f1a3700"
      "(T2,节点) 摘除＋call [T2 vt+0] 节点释放＝**取用/释放成对＝引用计数 intern**")
    w("  节点 dtor FUN_6f1a1b40 [1b40,1bc5) 49 条（[+0x14] 名释放 stpl.h 0xac8→框 +0xc/+4 "
      "摘链）＝T 条目父清理 FUN_6f19fd70 孪生＝%s；成员 dtor FUN_6f1a1a50 [1a50,1a9d) 34 "
      "条（逐 ANIM 记录释放其 +8 句柄数组 tag \".H\"→释放记录数组 tag \".?AUANIM@@\"）＝%s"
      "；thunk 0x6f1a1a00（add ecx,4; jmp）／0x6f1a1b20" % (
          "OK" if ok_t else "MISMATCH", "OK" if ok_g else "MISMATCH"))
    w("  extents 4 体＝%s；%d 站＝%s→**CAnimList 节点 0x2cB 布局 {+0 哈希,+4/+8 桶框,"
      "+0xc/+0x10 表框,+0x14 名 char*,+0x18 引用计数,+0x1c ANIM 记录数组容器 {容量/计数/"
      "数组/粒度}}**" % ("OK" if ok_b else "MISMATCH", n, "OK" if ok_p else "MISMATCH"))


CTOR_PINS = [
    (0x6F1A16D5, "push 0x6f8bcbb3"),
    (0x6F1A16F8, "mov ebx, ecx"),
    (0x6F1A16FA, "mov dword ptr [ebp - 0x20], ebx"),
    (0x6F1A16FD, "mov dword ptr [ebx + 4], 0"),
    (0x6F1A1719, "mov dword ptr [ebx + 0x14], 0"),
    (0x6F1A1720, "mov dword ptr [ebx + 0x18], 0"),
    (0x6F1A172E, "mov dword ptr [ebx + 0x1c], 0"),
    (0x6F1A1743, "mov dword ptr [ebx + 0x28], 0"),
    (0x6F1A174A, "mov ecx, dword ptr [ebp + 8]"),
    (0x6F1A1753, "mov byte ptr [ebp - 4], 1"),
    (0x6F1A175E, "call 0x6f12f630"),
    (0x6F1A176B, "add ebx, 0x1c"),
    (0x6F1A1776, "mov esi, dword ptr [ebx + 4]"),
    (0x6F1A177A, "cmp esi, dword ptr [ebx]"),
    (0x6F1A17A4, "mov dword ptr [ebx + 0xc], 9"),
    (0x6F1A17C1, "call 0x6f1a3170"),
    (0x6F1A17C9, "mov eax, dword ptr [ebx + 8]"),
    (0x6F1A17CC, "lea ecx, [edx*8]"),
    (0x6F1A17D3, "sub ecx, edx"),
    (0x6F1A17D5, "lea edi, [eax + ecx*4]"),
    (0x6F1A17DB, "mov dword ptr [ebx + 4], eax"),
    (0x6F1A17E2, "mov dword ptr [edi], 0"),
    (0x6F1A17FD, "jmp 0x6f1a1801"),
    (0x6F1A1804, "mov dword ptr [edi + 0x10], eax"),
    (0x6F1A180A, "movd xmm0, eax"),
    (0x6F1A180E, "cvtdq2pd xmm0, xmm0"),
    (0x6F1A1812, "shr eax, 0x1f"),
    (0x6F1A1815, "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"),
    (0x6F1A181E, "cvtpd2ps xmm0, xmm0"),
    (0x6F1A1822, "divss xmm0, dword ptr [0x6f95668c]"),
    (0x6F1A182A, "movss dword ptr [edi + 0x14], xmm0"),
    (0x6F1A1834, "movss dword ptr [edi + 0x18], xmm0"),
    (0x6F1A1841, "je 0x6f1a18f4"),
    (0x6F1A1847, "mov ecx, dword ptr [ebp + 0xc]"),
    (0x6F1A1851, "call 0x6f18e410"),
    (0x6F1A1858, "je 0x6f1a18de"),
    (0x6F1A1874, "cmp esi, 0x40"),
    (0x6F1A1891, "mov dword ptr [edi + 0xc], 0x40"),
    (0x6F1A18AE, "call 0x6f02a6e0"),
    (0x6F1A18B9, "lea ecx, [eax + ecx*4]"),
    (0x6F1A18CB, "inc dword ptr [edi + 4]"),
    (0x6F1A18D2, "call 0x6f18e410"),
    (0x6F1A18D9, "jne 0x6f1a1863"),
    (0x6F1A18DE, "push 0x6f1a1f70"),
    (0x6F1A18E3, "push 4"),
    (0x6F1A18E5, "push dword ptr [edi + 4]"),
    (0x6F1A18E8, "push dword ptr [edi + 8]"),
    (0x6F1A18EB, "call dword ptr [0x6f94e42c]"),
    (0x6F1A18F1, "add esp, 0x10"),
    (0x6F1A1904, "call 0x6f12f630"),
    (0x6F1A1910, "jne 0x6f1a1776"),
    (0x6F1A192A, "ret 8"),
    (0x6F1A1940, "ret 8"),
]

CMP_PINS = [
    (0x6F1A1F73, "mov eax, dword ptr [ebp + 8]"),
    (0x6F1A1F76, "mov ecx, dword ptr [eax]"),
    (0x6F1A1F7B, "mov eax, dword ptr [eax]"),
    (0x6F1A1F7D, "cmp ecx, eax"),
    (0x6F1A1F81, "xor eax, eax"),
    (0x6F1A1F85, "sbb eax, eax"),
    (0x6F1A1F87, "and eax, 0xfffffffe"),
    (0x6F1A1F8A, "inc eax"),
    (0x6F1A1F8C, "ret"),
]

ROW_PINS = [
    (0x6F12F633, "mov ecx, dword ptr [ecx + 0x98]"),
    (0x6F12F639, "test ecx, ecx"),
    (0x6F12F63B, "je 0x6f12f643"),
    (0x6F12F63E, "jmp 0x6f777dc0"),
    (0x6F12F643, "xor eax, eax"),
    (0x6F12F646, "ret 4"),
]


def import_name(img, iat_va):
    d = img.data
    base = img.base
    e = struct.unpack_from("<I", d, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", d, e + 24 + 96 + 8)[0]

    def rva2off(rva):
        for name, v, vs, ra, rs in img.secs:
            if v - base <= rva < v - base + max(vs, rs):
                return ra + (rva - (v - base))
        return None

    o = rva2off(imp_rva)
    while True:
        oft, _ts, _fc, name_rva, first_thunk = struct.unpack_from("<IIIII", d, o)
        if oft == 0 and first_thunk == 0:
            break
        dll = img.cstr(base + name_rva, 40)
        t = rva2off(oft or first_thunk)
        k = 0
        while True:
            v = struct.unpack_from("<I", d, t + 4 * k)[0]
            if v == 0:
                break
            if first_thunk + 4 * k + base == iat_va:
                return "%s!%s" % (dll, "Ordinal_%d" % (v & 0xFFFF) if v & 0x80000000
                                  else img.cstr(base + v + 2, 40))
            k += 1
        o += 20
    return None


def run_s7(img):
    w("== S7 ctor FUN_6f1a16d0 站级骨架（在档语义的站级承载·不重证）==")
    ok_b = extent(img, 0x6F1A16D0, 0x6F1A1943, 196, "s7:body")
    ok_p = pins(img, CTOR_PINS, "s7:ctor_pins")
    ok_p &= pins(img, CMP_PINS, "s7:cmp_pins")
    ok_p &= pins(img, ROW_PINS, "s7:row_pins")
    ok_p &= extent(img, 0x6F1A1F70, 0x6F1A1F8D, 16, "s7:cmp_body")
    ok_p &= extent(img, 0x6F12F630, 0x6F12F649, 10, "s7:row_body")
    ok_p &= extent(img, 0x6F1A3170, 0x6F1A3308, 140, "s7:res_body")
    f1 = struct.unpack_from("<f", img.data, img.off(0x6F95668C))[0]
    q0 = struct.unpack_from("<d", img.data, img.off(0x6F9517C0))[0]
    q1 = struct.unpack_from("<d", img.data, img.off(0x6F9517C8))[0]
    ok_f = f1 == 1000.0 and q0 == 0.0 and q1 == 4294967296.0
    check("s7:consts", ok_f, "%r %r %r" % (f1, q0, q1))
    imp = import_name(img, 0x6F94E42C)
    ok_i = imp == "MSVCR120.dll!qsort"
    check("s7:import", ok_i, repr(imp))
    n = len(CTOR_PINS) + len(CMP_PINS) + len(ROW_PINS)
    w("  ctor [0x6f1a16d0,0x6f1a1943) 196 条·ret 8·SEH 0x6f8bcbb3（ecx=节点,edx=模型,"
      "[ebp+8]=模型,[ebp+0xc]=词表）＝%s；%d 站＝%s" % ("OK" if ok_b else "MISMATCH", n,
                                                "OK" if ok_p else "MISMATCH"))
    w("  骨架＝零带 +4..+0x28→环 FUN_6f12f630(模型, idx, &out)〔10 条＝[模型+0x98] 委托 "
      "FUN_6f777dc0〕→ ebx=节点+0x1c 容器 reserve FUN_6f1a3170→新记录 edi=数组+28·计数 "
      "步 0x1c→{四零域/+0x10←out dword/+0x14←float((double)u32 out÷1000.0f)／+0x18←out "
      "float}→out 计数≠0 则环 FUN_6f18e410(词表,&键,&句柄)→数组 reserve FUN_6f02a6e0(tag "
      "\".H\")→追加→**MSVCR120!qsort(数组,计数,4,FUN_6f1a1f70)**")
    w("  比较体 FUN_6f1a1f70 [1f70,1f8d) 16 条＝u32 升序（cmp/sbb/and/inc）；常量 "
      "[0x6f95668c]=%r·[0x6f9517c0]={%r,%r}（u32→double 修正表）＝%s；IAT 0x6f94e42c=%r＝%s"
      % (f1, q0, q1, "OK" if ok_f else "MISMATCH", imp, "OK" if ok_i else "MISMATCH"))
    w("→ 记录语义（+0x10 旗／+0x14 时长／+0x18 权重／分词 id 集／打分）＝E-0304 L334／"
      "E-0332 L82·L90／E-0306 L184 在档＝本刀零重证，只钉站级")


EH_ACQ_PINS = [
    (0x6F8BCC40, "mov eax, dword ptr [ebp - 0x10]"),
    (0x6F8BCC43, "push eax"),
    (0x6F8BCC44, "mov eax, dword ptr [ebp - 0x14]"),
    (0x6F8BCC47, "push eax"),
    (0x6F8BCC48, "call 0x6f019a00"),
    (0x6F8BCC4D, "add esp, 8"),
    (0x6F8BCC50, "ret"),
]

EH_CTOR_PINS = [
    (0x6F8BCBA0, "mov ecx, dword ptr [ebp - 0x20]"),
    (0x6F8BCBA3, "jmp 0x6f1a1b40"),
    (0x6F8BCBA8, "mov ecx, dword ptr [ebp - 0x20]"),
    (0x6F8BCBAB, "add ecx, 0x18"),
    (0x6F8BCBAE, "jmp 0x6f1a1a00"),
]


def run_s8(img):
    w("== S8 EH 结构（取用体 unwind＝孤立 ret 桩／ctor unwind＝成员逆序析构）==")
    ok_a = True
    ok_a &= u32_eq(img, 0x6FADCCB4, 0x19930522)
    ok_a &= u32_eq(img, 0x6FADCCB8, 1)
    ok_a &= u32_eq(img, 0x6FADCCBC, 0x6FADCCAC)
    ok_a &= u32_eq(img, 0x6FADCCAC, 0xFFFFFFFF)
    ok_a &= u32_eq(img, 0x6FADCCB0, 0x6F8BCC40)
    ok_c = True
    ok_c &= u32_eq(img, 0x6FADCC88, 0x19930522)
    ok_c &= u32_eq(img, 0x6FADCC8C, 2)
    ok_c &= u32_eq(img, 0x6FADCC90, 0x6FADCC78)
    ok_c &= u32_eq(img, 0x6FADCC78, 0xFFFFFFFF)
    ok_c &= u32_eq(img, 0x6FADCC7C, 0x6F8BCBA0)
    ok_c &= u32_eq(img, 0x6FADCC80, 0)
    ok_c &= u32_eq(img, 0x6FADCC84, 0x6F8BCBA8)
    ok_p = pins(img, EH_ACQ_PINS, "s8:acq_pins")
    ok_p &= pins(img, EH_CTOR_PINS, "s8:ctor_pins")
    ok_r = raw_eq(img, 0x6F019A00, b"\xc3")
    ok_r &= census_eq(img, 0x6F8BCC40, [0x6FADCCB0], "s8:ref_bcc40")
    w("  取用体 FuncInfo 0x6fadccb4 {magic 19930522·maxState 1·pUnwindMap 0x6fadccac}→"
      "{toState -1→0x6f8bcc40}＝%s；funclet＝push [ebp-0x10]／push [ebp-0x14]／call "
      "FUN_6f019a00（raw c3 孤立 ret 桩＝E-0300 splat-defer 在档）／add esp,8／ret＝%s"
      "（ctor 抛出时的 placement-delete 调用形·被调空体）" % (
          "OK" if ok_a else "MISMATCH", "OK" if ok_p and ok_r else "MISMATCH"))
    w("  ctor FuncInfo 0x6fadcc88·unwind map 0x6fadcc78 {→-1: 0x6f8bcba0 `mov ecx,"
      "[ebp-0x20]; jmp FUN_6f1a1b40` 节点 dtor}／{→0: 0x6f8bcba8 `mov ecx,[ebp-0x20]; "
      "add ecx,0x18; jmp 0x6f1a1a00`（thunk +4→FUN_6f1a1a50 成员 dtor）}＝%s" % (
          "OK" if ok_c else "MISMATCH"))


def run_s9(img):
    w("== S9 caller 站复核（E8/E9 census＋T2 清理带）==")
    ok = True
    ok &= call_eq(img, 0x6F1A16D0, [0x6F1A2EBF], [], "s9:c16d0")
    ok &= call_eq(img, 0x6F1A1B40, [0x6F1A1E70, 0x6F1A2189, 0x6F1A2921],
                  [0x6F1A1D0E, 0x6F8BCBA3], "s9:c1b40")
    ok &= call_eq(img, 0x6F1A1A50, [0x6F1A1D06, 0x6F1A1E69, 0x6F1A2182, 0x6F1A291A],
                  [0x6F1A1A03, 0x6F1A1B20], "s9:c1a50")
    ok &= call_eq(img, 0x6F1A2E60, [0x6F186C42], [], "s9:c2e60")
    ok &= call_eq(img, 0x6F1A2060,
                  [0x6F18329A, 0x6F1845FD, 0x6F185320, 0x6F186C50], [], "s9:c2060")
    ok &= call_eq(img, 0x6F1A3700, [0x6F1A206E, 0x6F1A2149], [], "s9:c3700")
    ok &= call_eq(img, 0x6F1A3080, [0x6F1A2E92], [], "s9:c3080")
    ok &= call_eq(img, 0x6F1A2940, [0x6F1A27DD, 0x6F1A2839, 0x6F1A2EE0], [], "s9:c2940")
    ok &= call_eq(img, 0x6F1A1F70, [], [], "s9:c1f70")
    ok &= census_eq(img, 0x6F1A1F70, [0x6F1A18DF], "s9:ref1f70")
    ok &= call_eq(img, 0x6F1A3170, [0x6F1A17C1, 0x6F1A2D0E, 0x6F1A3489], [], "s9:c3170")
    ok &= call_eq(img, 0x6F1A2750, [0x6F1A294E], [], "s9:c2750")
    ok &= call_eq(img, 0x6F1A2C50, [0x6F1A295E], [], "s9:c2c50")
    ok &= call_eq(img, 0x6F1A1BD0, [0x6F1A1DF6], [], "s9:c1bd0")
    ok_k = range_count_eq(img, 0x6F1A1BD0, 0x6F1A1C60, 47, "s9:cleanup_count")
    ok_k &= range_count_eq(img, 0x6F1A1C60, 0x6F1A1C94, 21, "s9:unlinkbox_count")
    ok_k &= range_count_eq(img, 0x6F19FE00, 0x6F19FE90, 47, "s9:fe00_count")
    ok_k &= pins(img, [
        (0x6F1A1BD5, "push 0x6f8bcbe6"),
        (0x6F1A1BF9, "mov dword ptr [esi], 0x6f964d98"),
        (0x6F1A1C08, "call 0x6f1a2880"),
        (0x6F1A1C0D, "lea ecx, [esi + 0x14]"),
        (0x6F1A1C10, "call 0x6f1a1aa0"),
        (0x6F1A1C15, "lea ecx, [esi + 4]"),
        (0x6F1A1C18, "call 0x6f1a37c0"),
        (0x6F1A1C5F, "ret"),
    ], "s9:cleanup_pins")
    w("  census＝ctor E8 1{取用@2ebf}／节点 dtor E8 3{1e70／2189／vt+0@2921}＋E9 2{1d0e／"
      "ctor unwind funclet 0x6f8bcba3}／成员 dtor E8 4{1d06／1e69／2182／vt+0@291a}＋E9 2"
      "{thunk 1a03／thunk 1b20}／取用 E8 1{FUN_6f186a90@c42}／释放 E8 4{18329a／1845fd／"
      "185320／FUN_6f186a90@c50}／摘除 E8 2{释放@206e／2149}／查 E8 1{取用@2e92}／插 E8 3"
      "{27dd／2839／取用@2ee0}／比较体零直调·imm 1{ctor@18df}／记录数组 reserve E8 3"
      "{ctor@17c1／2d0e／c30 孪生@3489}／惰建 E8 1·保底 E8 1＝%s" % (
          "OK" if ok else "MISMATCH"))
    w("  T2 清理体 FUN_6f1a1bd0 [1bd0,1c60) 47 条·SEH 0x6f8bcbe6（vt 重装→FUN_6f1a2880→"
      "[esi+0x14] 容器清理 1aa0→[esi+4] 表框净化 37c0→舞步）紧邻通用摘链箱孪生 "
      "[1c60,1c94) 21 条（无分隔）＝T 的 fe00 47＋fe90 21 同形＝%s" % (
          "OK" if ok_k else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_calist_ev.py [--write|--check]")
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
