# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝轮 69 沿留①「0x6fbe3ff0/0x6fbe4000 两邻件业务名」归属裁定闭账
＋框类/容器类成员体全体级＋EH 成员 unwind 结构＋真邻件 census＋T2＝CAnimList 全局表
（2026-12-17，音频线轮 70 AUDIO-R69-EV；零桥 capstone＋PE 直读）。

任务面＝audio 台账轮 69 节沿留①（E0281-TBLPRIM-EV 节事实③「邻件 0x6fbe4000→
FUN_6f19fce0@d84＋0x6fbe3ff0→FUN_6f1a0eb0@d8e＋[0x6fbe3ff4/ff8] 摘链清零」的
两「邻件」业务名）。本刀做到归属裁定＋两成员类体级转录＋caller 站复核即止。

查库先行（零 REA job·命中即引用）：
  - e0281.md E0281-TBLPRIM-EV 节事实③⑦⑧（dtor 站级登记／0x6fbe3fec 六站 census／
    FUN_6f1a0eb0 extent 级）；E0281-LINK-EV 节事实⑯（表头框基=T+4·容器
    {T+14..T+20}＝执行级定名）；E0281-STUB-EV 节事实⑲㉓（tbl vt+0xc 内联容器清理＋
    FUN_6f19fe00 相对形）。
  - E-0071（FUN_6f04d0a0 桶夹紧构造器）／E-0075（CRT 桩带实例族）／E-0326 增补二事实⑨
    （池全局 0x6fbe3f7c/0x6fbe3f80）／E-0313 L300·L1234（RNG 槽 0x6fbe3f94·
    FUN_6f1ae7e0＝rng_init）／E-0306 L198（RNG 0x6fbe4044 'SpRi'）／e0297 L206·L582
    与 e0306 L98（FUN_6f1a2060·FUN_6f1a2e60 读法）＝join 零重证。
  真空洞＝两址归属／两成员类全体级／EH unwind 映射／真邻件 census／T2 表全库零在档。

定谳（详见 e0281.md 增补注记 2026-12-17 E0281-NBR-EV 节）：
  A. 归属裁定＝两「邻件」为表对象 T=0x6fbe3fec 的内嵌两成员（非独立全局邻件）：
     0x6fbe3ff0＝T+4 表头框（框类实例）；0x6fbe4000＝T+0x14 桶阵容器（容器类实例）。
     字节钉＝dtor 六类站＋ctor／FUN_6f19fe00 相对形同形＋字面量 census 六谱（两址各
     恰 2 站＝dtor 自身＋EH 成员 unwind funclet；无独立 ctor／atexit／vt／数据指针）。
  B. EH 成员 unwind 映射＝dtor FuncInfo 0x6fadcc54·unwind map 0x6fadcc44 两项
     {→-1: 0x6f8bcb70 框成员析构}／{→0: 0x6f8bcb7a 容器成员析构}（成员身份第二证）。
  C. 框类四体＝FUN_6f1a0eb0 链净化 29 条（E8 恰 14 站 13 容器·af0 两站）／FUN_6f1a0070 按加数
     重置 18 条（ctor 内联源·三通道零）／FUN_6f19fca0 框析构 22 条（仅 unwind funclet
     尾跳 2 站）／FUN_6f19ff40 deleting 析构 37 条（三通道零）＋孪生副本 FUN_6f19fed0。
  D. 容器类＝FUN_6f19fce0 容器清理 53 条（逐槽净化＋槽数组 #403 释放·E8 5 站＋
     E9 1 thunk）／thunk 0x6f19fd60／FUN_6f1a00a0 clear 复位 8 条／FUN_6f19ffa0
     deleting 析构 18 条（三通道零）。
  E. 真邻件 census＝初始化函数指针表连续五项 {5570 池对象 0x6fbe3f80／5590 RNG 槽
     0x6fbe3f94／55a0 T／55e0 静态 float 0x6fbe4018=1.0f/(2π)／5610 T2}。
  F. T2＝CAnimList 全局表 0x6fbe401c（vt 0x6f964d98＋"SprAnimList.cpp"·节点 tag
     ".?AUCAnimList@@"·与 T 十对孪生体助记符逐位相等·头框加数 0xc）＝同模板第二静态
     实例；静态簇续 0x6fbe4044／0x6fbe4054／0x6fbe407c（SprLinkTable）。

用法：python -I evidence/parsers/probe_audio_r69_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-r69-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "458d80980b8cb87009dc9b19558b1792d4faf3d4"  # 对账基点（台账末节轮 69）
VT69_SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-vt69-ev.txt")
VT69_SHA = "d4465484a0ad4fe95427579fc0c06de9f41e7a843f33ce20ba8394890d5f59cd"
R68_SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r68-ev.txt")
R68_SHA = "cc51e89907e59e938f7b8790fd952167ab3f232d03e92c1008a5ed567abfa55d"

T = 0x6FBE3FEC     # STRINGREF 表静态对象 this 本址
T2 = 0x6FBE401C    # CAnimList 表静态对象 this 本址
CTOR = 0x6F19FB80
DTOR = 0x6F945D40
EB0 = 0x6F1A0EB0    # 框类链净化体
FCE0 = 0x6F19FCE0   # 容器类清理体
THUNK = 0x6F19FD60  # jmp FUN_6f19fce0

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
    w("== S1 对账核转＋在档标记（基点 %s blob）==" % BASE[:8])
    ok_v = summ_sha(VT69_SUMM) == VT69_SHA
    ok_r = summ_sha(R68_SUMM) == R68_SHA
    check("s1:vt69_summ_sha", ok_v, VT69_SHA)
    check("s1:r68_summ_sha", ok_r, R68_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    marks = ["E0281-TBLPRIM-EV", "E0281-LINK-EV", "E0281-STUB-EV", "E0281-R68EV"]
    miss = [m for m in marks if e281 is None or m.encode() not in e281]
    check("s1:e281_sections", not miss, str(miss))
    ok_led = led is not None and "### 轮 69：AUDIO-R68-EV".encode() in led \
        and "沿留移交（轮 70 起）".encode() in led and "### 轮 70".encode() not in led
    check("s1:ledger_tail", ok_led, "台账末节=轮 69·轮 70 空")
    ok_item = led is not None and \
        "①0x6fbe3ff0/0x6fbe4000 两邻件业务名＝串/表域按需".encode() in led
    check("s1:ledger_item", ok_item, "轮 69 沿留①原文")
    joins = [
        ("docs/evidence/e0326.md", "0x6fbe3f7c/0x6fbe3f80"),
        ("docs/evidence/e0313.md", "0x6fbe3f94（0x6f005592，seed 0）"),
        ("docs/evidence/e0306.md", "0x6fbe4044"),
        ("docs/evidence/e0306.md", "0x53705269"),
        ("docs/evidence/e0071.md", "0x6f04d0a0：min(4,arg1)/min(1,arg2)"),
        ("docs/evidence/e0075.md", "FUN_6f04d0a0 桶夹紧族"),
        ("docs/evidence/e0297.md", "FUN_6f1a2060"),
    ]
    miss_j = []
    for p, s_ in joins:
        b = blob(p)
        if b is None or s_.encode() not in b:
            miss_j.append(p)
    check("s1:joins", not miss_j, str(miss_j))
    w("  轮 68 摘要件 sha256＝%s；轮 69 摘要件 sha256＝%s" % (
        "OK" if ok_v else "MISMATCH", "OK" if ok_r else "MISMATCH"))
    w("  e0281.md 含 TBLPRIM／LINK／STUB／R68EV 四节＝%s；台账末节=轮 69（轮 70 空）＝%s；"
      "沿留①原文在档＝%s" % ("OK" if not miss else "MISMATCH",
                       "OK" if ok_led else "MISMATCH",
                       "OK" if ok_item else "MISMATCH"))
    w("  在档 join 七标记（E-0326 池全局／E-0313 RNG 槽／E-0306 'SpRi'×2／E-0071 桶夹紧／"
      "E-0075 桶夹紧族／e0297 FUN_6f1a2060）＝%s→**任务面＝真空洞（两址归属与两成员类"
      "体级零在档）**" % (
          "OK" if not miss_j else "MISMATCH"))


DTOR_PINS = [
    (0x6F945D40, "push ebp"),
    (0x6F945D43, "push -1"),
    (0x6F945D45, "push 0x6f8bcb84"),
    (0x6F945D51, "mov eax, dword ptr [0x6fb6a774]"),
    (0x6F945D62, "mov dword ptr [0x6fbe3fec], 0x6f964d6c"),
    (0x6F945D6C, "push 1"),
    (0x6F945D6E, "mov ecx, 0x6fbe3fec"),
    (0x6F945D73, "mov dword ptr [ebp - 4], 1"),
    (0x6F945D7A, "call 0x6f1a04c0"),
    (0x6F945D7F, "mov ecx, 0x6fbe4000"),
    (0x6F945D84, "call 0x6f19fce0"),
    (0x6F945D89, "mov ecx, 0x6fbe3ff0"),
    (0x6F945D8E, "call 0x6f1a0eb0"),
    (0x6F945D93, "mov edx, dword ptr [0x6fbe3ff4]"),
    (0x6F945D99, "test edx, edx"),
    (0x6F945D9B, "je 0x6f945dd9"),
    (0x6F945D9D, "mov ecx, dword ptr [0x6fbe3ff8]"),
    (0x6F945DA5, "jg 0x6f945dab"),
    (0x6F945DA7, "not ecx"),
    (0x6F945DAB, "mov eax, 0x6fbe3ff4"),
    (0x6F945DB0, "sub eax, dword ptr [edx + 4]"),
    (0x6F945DB3, "add ecx, eax"),
    (0x6F945DB5, "mov dword ptr [ecx], edx"),
    (0x6F945DB7, "mov ecx, dword ptr [0x6fbe3ff4]"),
    (0x6F945DBD, "mov eax, dword ptr [0x6fbe3ff8]"),
    (0x6F945DC2, "mov dword ptr [ecx + 4], eax"),
    (0x6F945DC5, "mov dword ptr [0x6fbe3ff4], 0"),
    (0x6F945DCF, "mov dword ptr [0x6fbe3ff8], 0"),
    (0x6F945DE7, "ret"),
]


def run_s2(img):
    w("== S2 T dtor 0x6f945d40 全体级（atexit 析构·43 条）==")
    ok_body = extent(img, DTOR, 0x6F945DE8, 43, "s2:body")
    ok = pins(img, DTOR_PINS, "s2:pins")
    ok_raw = raw_eq(img, 0x6F945D7F, b"\xb9\x00\x40\xbe\x6f") \
        and raw_eq(img, 0x6F945D89, b"\xb9\xf0\x3f\xbe\x6f")
    w("  extent [0x6f945d40,0x6f945de8) 43 条＝%s；SEH 0x6f8bcb84·cookie 0x6fb6a774；"
      "29 站＝%s；两 mov ecx 站 raw（b9 0040be6f／b9 f03fbe6f）＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok else "MISMATCH",
          "OK" if ok_raw else "MISMATCH"))
    w("  段形＝vt 重装@d62→EH 态 [ebp-4]=1@d73＋净化全链 FUN_6f1a04c0(T,1)@d7a→"
      "mov ecx,0x6fbe4000; call FUN_6f19fce0@d7f/d84→mov ecx,0x6fbe3ff0; call "
      "FUN_6f1a0eb0@d89/d8e→框舞步 d93..dcf（读写 [0x6fbe3ff4]／[0x6fbe3ff8]）")


def run_s3(img):
    w("== S3 归属裁定＝两「邻件」为 T 内嵌两成员（地址算术＋字面量 census 六谱）==")
    ok_arith = (T + 4 == 0x6FBE3FF0 and T + 8 == 0x6FBE3FF4
                and T + 0xC == 0x6FBE3FF8 and T + 0x14 == 0x6FBE4000)
    check("s3:arith", ok_arith, "T=%08x" % T)
    ok = True
    ok &= census_eq(img, 0x6FBE3FF0, [0x6F8BCB71, 0x6F945D8A], "s3:lit_3ff0")
    ok &= census_eq(img, 0x6FBE4000, [0x6F8BCB7B, 0x6F945D80], "s3:lit_4000")
    ok &= census_eq(img, 0x6FBE3FF4,
                    [0x6F945D95, 0x6F945DAC, 0x6F945DB9, 0x6F945DC7], "s3:lit_3ff4")
    ok &= census_eq(img, 0x6FBE3FF8, [0x6F945D9F, 0x6F945DBE, 0x6F945DD1],
                    "s3:lit_3ff8")
    ok &= census_eq(img, 0x6FBE3FEC,
                    [0x6F0055A1, 0x6F1A0DD2, 0x6F1A0E04, 0x6F1A0E20, 0x6F945D64,
                     0x6F945D6F], "s3:lit_T")
    zero = True
    for a in (0x6FBE4004, 0x6FBE4008, 0x6FBE400C, 0x6FBE4010, 0x6FBE4014):
        if imm_census(img, a):
            zero = False
    check("s3:lit_T_tail_zero", zero, "T+0x18..T+0x28")
    ok &= zero
    ok_fx = pins(img, [
        (0x6F8BCB70, "mov ecx, 0x6fbe3ff0"),
        (0x6F8BCB75, "jmp 0x6f19fca0"),
        (0x6F8BCB7A, "mov ecx, 0x6fbe4000"),
        (0x6F8BCB7F, "jmp 0x6f19fd60"),
    ], "s3:funclets")
    ok_at = True
    ok_at &= census_eq(img, 0x6F945D30, [0x6F005585], "s3:atexit_d30")
    ok_at &= census_eq(img, 0x6F945D40, [0x6F0055AB], "s3:atexit_d40")
    ok_at &= census_eq(img, 0x6F945E00, [0x6F00561B], "s3:atexit_e00")
    ok_at &= call_eq(img, CTOR, [0x6F0055A5], [], "s3:ctor_callers")
    w("  地址算术 T+4=0x6fbe3ff0／T+8=0x6fbe3ff4／T+0xc=0x6fbe3ff8／T+0x14=0x6fbe4000＝%s"
      % ("OK" if ok_arith else "MISMATCH"))
    w("  字面量 census 六谱（3ff0 恰 2{funclet,dtor}／4000 恰 2{funclet,dtor}／3ff4 恰 4 "
      "全在 dtor／3ff8 恰 3 全在 dtor／T 恰 6＝轮 65 复钉／T+0x18..T+0x28 全零）＝%s" % (
          "OK" if ok else "MISMATCH"))
    w("  两 funclet 体（bcb70: mov ecx,T+4; jmp FUN_6f19fca0／bcb7a: mov ecx,T+0x14; jmp "
      "thunk→FUN_6f19fce0）＝%s；三 dtor 各恰 1 站 imm32＝自身 atexit 登记＋ctor E8 恰 1 "
      "站＝CRT 桩＝%s" % ("OK" if ok_fx else "MISMATCH",
                    "OK" if ok_at else "MISMATCH"))
    w("→**裁定＝0x6fbe3ff0＝T+4 表头框（框类实例）／0x6fbe4000＝T+0x14 桶阵容器（容器类"
      "实例）；两址无独立 ctor／atexit／vt／数据指针＝非独立对象；轮 65「邻件」措辞精化为"
      "「表对象内嵌两成员」·业务名已由轮 67 事实⑯ 隐含给出＝沿留①闭账**")


CTOR_PINS = [
    (0x6F19FB83, "lea eax, [esi + 8]"),
    (0x6F19FB87, "mov dword ptr [esi], 0x6f964d6c"),
    (0x6F19FB8D, "mov dword ptr [eax], 0"),
    (0x6F19FB93, "mov dword ptr [eax + 4], 0"),
    (0x6F19FB9A, "mov dword ptr [eax], eax"),
    (0x6F19FB9C, "not eax"),
    (0x6F19FB9E, "mov dword ptr [esi + 4], 0xdddddddd"),
    (0x6F19FBA5, "mov dword ptr [esi + 0xc], eax"),
    (0x6F19FBA8, "mov dword ptr [esi + 0x14], 0"),
    (0x6F19FBAF, "mov dword ptr [esi + 0x18], 0"),
    (0x6F19FBB6, "mov dword ptr [esi + 0x1c], 0"),
    (0x6F19FBBD, "mov dword ptr [esi + 0x20], 0"),
    (0x6F19FBC4, "mov dword ptr [esi + 0x10], 0"),
    (0x6F19FBCB, "cmp dword ptr [esi + 4], 0x14"),
    (0x6F19FBCF, "je 0x6f19fbea"),
    (0x6F19FBD1, "lea ecx, [esi + 4]"),
    (0x6F19FBD4, "call 0x6f1a0eb0"),
    (0x6F19FBDC, "mov dword ptr [esi + 4], 0x14"),
    (0x6F19FBE3, "mov dword ptr [eax], eax"),
    (0x6F19FBE7, "mov dword ptr [esi + 0xc], eax"),
    (0x6F19FBED, "mov dword ptr [esi + 0x24], 0xffffffff"),
]

R0070_PINS = [
    (0x6F1A0070, "push ebp"),
    (0x6F1A0071, "mov ebp, esp"),
    (0x6F1A0077, "mov edi, dword ptr [ebp + 8]"),
    (0x6F1A007A, "cmp edi, dword ptr [esi]"),
    (0x6F1A007C, "je 0x6f1a008f"),
    (0x6F1A007E, "call 0x6f1a0eb0"),
    (0x6F1A0083, "lea eax, [esi + 4]"),
    (0x6F1A0086, "mov dword ptr [esi], edi"),
    (0x6F1A0088, "mov dword ptr [eax], eax"),
    (0x6F1A008A, "not eax"),
    (0x6F1A008C, "mov dword ptr [esi + 8], eax"),
    (0x6F1A0092, "ret 4"),
]


def run_s4(img):
    w("== S4 ctor 相对形＋FUN_6f1a0070 按加数重置体（内联源）==")
    ok_body = extent(img, CTOR, 0x6F19FBF6, 30, "s4:ctor_body")
    ok = pins(img, CTOR_PINS, "s4:ctor_pins")
    ok_b = extent(img, 0x6F1A0070, 0x6F1A0095, 18, "s4:0070_body")
    ok_bp = pins(img, R0070_PINS, "s4:0070_pins")
    w("  ctor [0x6f19fb80,0x6f19fbf6) 30 条＝%s；相对形 21 站（[esi+4..0xc] 表头框 init／"
      "[esi+0x14..0x20] 容器零带／[esi+0x10] 衰减计数／[esi+0x24] mask）＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok else "MISMATCH"))
    w("  FUN_6f1a0070 [0x6f1a0070,0x6f1a0095) 18 条·ret 4 {A}＝%s（A≠[this]→FUN_6f1a0eb0 "
      "净化→[this]=A／[this+4]=&this+4／[this+8]=~；ctor fbd1..fbe7 段＝其内联形）12 站＝%s"
      % ("OK" if ok_b else "MISMATCH", "OK" if ok_bp else "MISMATCH"))


EB0_PINS = [
    (0x6F1A0EB0, "push esi"),
    (0x6F1A0EB2, "mov edi, ecx"),
    (0x6F1A0EB4, "mov edx, dword ptr [edi + 8]"),
    (0x6F1A0EB7, "test edx, edx"),
    (0x6F1A0EB9, "jle 0x6f1a0ef0"),
    (0x6F1A0EBB, "mov eax, dword ptr [edi]"),
    (0x6F1A0EBD, "add eax, edx"),
    (0x6F1A0EBF, "mov esi, dword ptr [eax]"),
    (0x6F1A0EC3, "je 0x6f1a0eb4"),
    (0x6F1A0EC5, "mov edx, dword ptr [eax + 4]"),
    (0x6F1A0ECA, "jg 0x6f1a0ed0"),
    (0x6F1A0ECC, "not edx"),
    (0x6F1A0ED0, "mov ecx, eax"),
    (0x6F1A0ED2, "sub ecx, dword ptr [esi + 4]"),
    (0x6F1A0ED5, "add edx, ecx"),
    (0x6F1A0ED7, "mov dword ptr [edx], esi"),
    (0x6F1A0EDE, "mov dword ptr [edx + 4], ecx"),
    (0x6F1A0EE1, "mov dword ptr [eax], 0"),
    (0x6F1A0EE7, "mov dword ptr [eax + 4], 0"),
    (0x6F1A0EEE, "jmp 0x6f1a0eb4"),
    (0x6F1A0EF2, "ret"),
]

EB0_E8 = [0x6F19FBD4, 0x6F19FCA3, 0x6F19FCFC, 0x6F19FE48, 0x6F19FED3, 0x6F19FF47,
          0x6F1A007E, 0x6F1A022C, 0x6F1A046D, 0x6F1A04D7, 0x6F1A0B15, 0x6F1A0BD7,
          0x6F1A0D4F, 0x6F945D8E]

# 已在档体界（轮 64–68）＝站→容器归并用
RANGES = [
    (0x6F19FB80, 0x6F19FBF6, "ctor"),
    (0x6F19FCA0, 0x6F19FCDD, "FUN_6f19fca0"),
    (0x6F19FCE0, 0x6F19FD5C, "FUN_6f19fce0"),
    (0x6F19FE00, 0x6F19FE90, "FUN_6f19fe00"),
    (0x6F19FED0, 0x6F19FF0D, "FUN_6f19fed0"),
    (0x6F19FF40, 0x6F19FFA0, "FUN_6f19ff40"),
    (0x6F1A0070, 0x6F1A0095, "FUN_6f1a0070"),
    (0x6F1A0200, 0x6F1A042B, "FUN_6f1a0200"),
    (0x6F1A0440, 0x6F1A0495, "FUN_6f1a0440"),
    (0x6F1A04C0, 0x6F1A054F, "FUN_6f1a04c0"),
    (0x6F1A0800, 0x6F1A0889, "FUN_6f1a0800"),
    (0x6F1A0AF0, 0x6F1A0C2F, "FUN_6f1a0af0"),
    (0x6F1A0CB0, 0x6F1A0DA5, "FUN_6f1a0cb0"),
    (0x6F945D40, 0x6F945DE8, "dtor"),
]


def container_of(site):
    for lo, hi, nm in RANGES:
        if lo <= site < hi:
            return nm
    return None


def run_s5(img):
    w("== S5 框类链净化体 FUN_6f1a0eb0 全体级＋census ==")
    ok_body = extent(img, EB0, 0x6F1A0EF3, 29, "s5:body")
    ok = pins(img, EB0_PINS, "s5:pins")
    ok_c = call_eq(img, EB0, EB0_E8, [], "s5:census")
    names = [container_of(x) for x in EB0_E8]
    ok_map = all(names) and len(set(names)) == 13 and names.count("FUN_6f1a0af0") == 2
    check("s5:containers", ok_map, " ".join(str(x) for x in names))
    w("  extent [0x6f1a0eb0,0x6f1a0ef3) 29 条·裸 ret·ecx=框＝%s；22 站＝%s" % (
        "OK" if ok_body else "MISMATCH", "OK" if ok else "MISMATCH"))
    w("  环形＝edx=[F+8]≤0 退出／eax=[F+0]（加数）+edx＝节点框基 N／esi=[N+0] 零则续／"
      "edx=[N+4]（>0 相对：+N−[esi+4]；≤0 取反）→[edx]=esi／[[N+0]+4]=[N+4]／{N+0,N+4} 清零")
    w("  census＝E8 恰 14 站 13 容器（ctor／fca0／fce0／fe00／fed0／ff40／0070／0200／0440／"
      "04c0／af0×2{0b15,0bd7}／0cb0／dtor）·E9 零＝%s·%s" % (
          "OK" if ok_c else "MISMATCH", "OK" if ok_map else "MISMATCH"))


FCE0_PINS = [
    (0x6F19FCE0, "push ebp"),
    (0x6F19FCE3, "push ecx"),
    (0x6F19FCE4, "mov eax, ecx"),
    (0x6F19FCE7, "xor edi, edi"),
    (0x6F19FCEC, "cmp dword ptr [eax + 4], edi"),
    (0x6F19FCEF, "jbe 0x6f19fd41"),
    (0x6F19FCF3, "xor ebx, ebx"),
    (0x6F19FCF5, "mov esi, dword ptr [eax + 8]"),
    (0x6F19FCF8, "add esi, ebx"),
    (0x6F19FCFA, "mov ecx, esi"),
    (0x6F19FCFC, "call 0x6f1a0eb0"),
    (0x6F19FD01, "lea eax, [esi + 4]"),
    (0x6F19FD08, "je 0x6f19fd33"),
    (0x6F19FD1C, "mov dword ptr [edx], esi"),
    (0x6F19FD23, "mov dword ptr [edx + 4], ecx"),
    (0x6F19FD26, "mov dword ptr [eax], 0"),
    (0x6F19FD2C, "mov dword ptr [eax + 4], 0"),
    (0x6F19FD36, "inc edi"),
    (0x6F19FD37, "add ebx, 0xc"),
    (0x6F19FD3A, "cmp edi, dword ptr [eax + 4]"),
    (0x6F19FD3D, "jb 0x6f19fcf5"),
    (0x6F19FD41, "mov eax, dword ptr [eax + 8]"),
    (0x6F19FD47, "je 0x6f19fd58"),
    (0x6F19FD49, "push 0"),
    (0x6F19FD4B, "push -2"),
    (0x6F19FD4D, "push 0x6fb8232c"),
    (0x6F19FD52, "push eax"),
    (0x6F19FD53, "call 0x6f1205ce"),
    (0x6F19FD58, "mov esp, ebp"),
    (0x6F19FD5A, "pop ebp"),
    (0x6F19FD5B, "ret"),
]

FCE0_E8 = [0x6F19FE40, 0x6F19FFA6, 0x6F1A00A3, 0x6F1A01AB, 0x6F945D84]

REL_PINS = [
    (0x6F19FE3D, "lea ecx, [esi + 0x14]"),
    (0x6F19FE40, "call 0x6f19fce0"),
    (0x6F19FE45, "lea ecx, [esi + 4]"),
    (0x6F19FE48, "call 0x6f1a0eb0"),
    (0x6F1A019A, "lea ecx, [esi + 0x14]"),
    (0x6F1A01AB, "call 0x6f19fce0"),
    (0x6F1A04CD, "lea ecx, [esi + 4]"),
    (0x6F1A04D0, "mov dword ptr [esi + 0x10], 0"),
    (0x6F1A04D7, "call 0x6f1a0eb0"),
]


def run_s6(img):
    w("== S6 容器类清理体 FUN_6f19fce0 全体级＋census＋相对形同形 ==")
    ok_body = extent(img, FCE0, 0x6F19FD5C, 53, "s6:body")
    ok = pins(img, FCE0_PINS, "s6:pins")
    tag = img.cstr(0x6FB8232C, 90)
    ok_tag = tag == ".?AV?$TSExplicitList@USTRINGREF@@$0?CCCCCCCD@@@"
    check("s6:tag", ok_tag, repr(tag))
    ok_c = call_eq(img, FCE0, FCE0_E8, [0x6F19FD60], "s6:census")
    ok_r = pins(img, REL_PINS, "s6:rel_pins")
    w("  extent [0x6f19fce0,0x6f19fd5c) 53 条·裸 ret·ecx=容器＝%s；%d 站＝%s" % (
        "OK" if ok_body else "MISMATCH", len(FCE0_PINS),
        "OK" if ok else "MISMATCH"))
    w("  形＝计数 [C+4]≤0 跳环／环（edi=0..计数·ebx=12i）：槽框 esi=[C+8]+ebx→"
      "FUN_6f1a0eb0(槽)→槽舞步 {S+4／S+8}→数组 [C+8] 非零→#403(数组, tag %r, -2, 0)；"
      "不复位容量／计数／数组三域（调用方复位）＝%s" % (tag, "OK" if ok_tag else "MISMATCH"))
    w("  census＝E8 恰 5 站 {fe40∈FUN_6f19fe00／ffa6∈FUN_6f19ffa0／00a3∈FUN_6f1a00a0／"
      "01ab∈tbl vt+0xc／d84∈dtor}＋E9 恰 1 {thunk 0x6f19fd60}＝%s" % (
          "OK" if ok_c else "MISMATCH"))
    w("  相对形同形 9 站（fe3d/fe40→[esi+0x14]／fe45/fe48→[esi+4]／019a/01ab／"
      "04cd/04d0/04d7）＝%s＝dtor 绝对址形与 this 相对形同一对象" % (
          "OK" if ok_r else "MISMATCH"))


ORPHANS = [0x6F19FF40, 0x6F19FFA0, 0x6F19FED0, 0x6F19FCA0, 0x6F1A0070, 0x6F1A00A0,
           0x6F19FD60, 0x6F19FF10, 0x6F19FF20, 0x6F19FCE0, 0x6F1A0EB0]


S7_PINS = [
    (0x6F19FCA3, "call 0x6f1a0eb0"),
    (0x6F19FCA8, "mov edx, dword ptr [esi + 4]"),
    (0x6F19FCBA, "lea eax, [esi + 4]"),
    (0x6F19FCCD, "mov dword ptr [esi + 4], 0"),
    (0x6F19FCD4, "mov dword ptr [esi + 8], 0"),
    (0x6F19FCDC, "ret"),
    (0x6F19FED3, "call 0x6f1a0eb0"),
    (0x6F19FEEA, "lea eax, [esi + 4]"),
    (0x6F19FEFD, "mov dword ptr [esi + 4], 0"),
    (0x6F19FF0C, "ret"),
    (0x6F19FF10, "mov dword ptr [ecx], 0x6f95d6dc"),
    (0x6F19FF16, "add ecx, 8"),
    (0x6F19FF19, "jmp 0x6f19fd70"),
    (0x6F19FF23, "mov eax, dword ptr [ebp + 8]"),
    (0x6F19FF26, "lea edx, [eax + eax*2]"),
    (0x6F19FF29, "mov eax, dword ptr [ecx + 8]"),
    (0x6F19FF2C, "lea eax, [eax + edx*4]"),
    (0x6F19FF30, "ret 4"),
    (0x6F19FF47, "call 0x6f1a0eb0"),
    (0x6F19FF7F, "test byte ptr [ebp + 8], 1"),
    (0x6F19FF89, "push 0"),
    (0x6F19FF8B, "push -1"),
    (0x6F19FF8D, "push 0x6f950b70"),
    (0x6F19FF93, "call 0x6f1205ce"),
    (0x6F19FF9D, "ret 4"),
    (0x6F1A00A3, "call 0x6f19fce0"),
    (0x6F1A00A8, "mov dword ptr [esi], 0"),
    (0x6F1A00AE, "mov dword ptr [esi + 4], 0"),
    (0x6F1A00B5, "mov dword ptr [esi + 8], 0"),
    (0x6F1A00BD, "ret"),
    (0x6F19FFA6, "call 0x6f19fce0"),
    (0x6F19FFAB, "test byte ptr [ebp + 8], 1"),
    (0x6F19FFB9, "push 0x6f950b70"),
    (0x6F19FFBF, "call 0x6f1205ce"),
    (0x6F19FFC8, "ret 4"),
    (0x6F19FD60, "jmp 0x6f19fce0"),
]


def run_s7(img):
    w("== S7 两成员类邻带体（框类／容器类其余体＋轮 68 计数勘正）==")
    ok_b = True
    ok_b &= extent(img, 0x6F19FCA0, 0x6F19FCDD, 22, "s7:fca0_body")
    ok_b &= extent(img, 0x6F19FED0, 0x6F19FF0D, 22, "s7:fed0_body")
    ok_b &= extent(img, 0x6F19FF40, 0x6F19FFA0, 37, "s7:ff40_body")
    ok_b &= extent(img, 0x6F1A00A0, 0x6F1A00BE, 8, "s7:00a0_body")
    ok_b &= extent(img, 0x6F19FFA0, 0x6F19FFCB, 18, "s7:ffa0_body")
    ok_b &= extent(img, 0x6F19FF20, 0x6F19FF33, 8, "s7:ff20_body")
    ok_p = pins(img, S7_PINS, "s7:pins")
    ok_raw = raw_eq(img, 0x6F19FCDD, b"\xcc\xcc\xcc") \
        and raw_eq(img, 0x6F19FF0D, b"\xcc\xcc\xcc") \
        and raw_eq(img, 0x6F19FF1E, b"\xcc\xcc") \
        and raw_eq(img, 0x6F19FD5C, b"\xcc\xcc\xcc\xcc") \
        and raw_eq(img, 0x6F19FD65, b"\xcc" * 11)
    tag = img.cstr(0x6F950B70, 16)
    ok_tag = tag == "delete"
    check("s7:delete_tag", ok_tag, repr(tag))
    ok_t = twin_eq(img, 0x6F19FCA0, 0x6F19FED0, 22, "s7:twin_fca0_fed0")
    ok_c = True
    ok_c &= call_eq(img, 0x6F19FCA0, [], [0x6F8BCB36, 0x6F8BCB75], "s7:census_fca0")
    ok_c &= call_eq(img, THUNK, [], [0x6F8BCB41, 0x6F8BCB7F], "s7:census_thunk")
    zero_calls = True
    for f in (0x6F19FED0, 0x6F19FF40, 0x6F1A0070, 0x6F1A00A0, 0x6F19FFA0, 0x6F19FF10,
              0x6F19FF20, 0x6F19FE90):
        e8, e9 = e89_census(img, f)
        if e8 or e9:
            zero_calls = False
            check("s7:zero_calls:%08x" % f, False, "%s %s" % (e8, e9))
    check("s7:zero_calls", zero_calls, "八体 E8/E9 全零")
    no_ptr = True
    for f in ORPHANS:
        if imm_census(img, f):
            no_ptr = False
            check("s7:no_ptr:%08x" % f, False, str(imm_census(img, f)))
    check("s7:no_ptr", no_ptr, "十一体零数据指针")
    ok_k = range_count_eq(img, 0x6F19FE90, 0x6F19FEC4, 21, "s7:fe90_count") \
        and range_count_eq(img, 0x6F19FE00, 0x6F19FE90, 47, "s7:fe00_count") \
        and raw_eq(img, 0x6F19FEC4, b"\xcc" * 12)
    ok_k &= pins(img, [
        (0x6F19FE90, "mov edx, ecx"),
        (0x6F19FE93, "mov esi, dword ptr [edx]"),
        (0x6F19FEB5, "mov dword ptr [edx], 0"),
        (0x6F19FEC3, "ret"),
    ], "s7:fe90_pins")
    w("  框类＝FUN_6f19fca0 框析构 [fca0,fcdd) 22 条·裸 ret（eb0(this)＋框舞步 {[+4]/[+8]}"
      "＝dtor d8e..dcf 与 fe00 fe48.. 的内联源）·E8 零＋E9 恰 2 {bcb36∈fe00 成员 unwind "
      "funclet／bcb75∈dtor 成员 unwind funclet}＝仅 unwind 路径直达")
    w("  框类＝FUN_6f19fed0 [fed0,ff0d) 22 条＝fca0 孪生副本（助记符序列逐位相等）＝%s；"
      "FUN_6f19ff40 deleting 析构 [ff40,ffa0) 37 条·ret 4（eb0＋舞步→flag&1∧this≠0→"
      "#403(this,\"delete\",-1,0)）" % ("OK" if ok_t else "MISMATCH"))
    w("  容器类＝FUN_6f1a00a0 clear 复位 [00a0,00be) 8 条（fce0(this)＋三域清零＝tbl vt+0xc "
      "内联源）／FUN_6f19ffa0 deleting 析构 [ffa0,ffcb) 18 条·ret 4／thunk 0x6f19fd60 "
      "[fd60,fd65) jmp FUN_6f19fce0（E9 恰 2＝两容器成员 unwind funclet）")
    w("  邻带补钉＝thunk 0x6f19ff10 [ff10,ff1e) 3 条（[ecx]=父 vt 0x6f95d6dc／ecx+=8／jmp "
      "FUN_6f19fd70）＋FUN_6f19ff20 槽下标 getter [ff20,ff33) 8 条·ret 4＝&数组[3·idx]")
    w("  extents 6 体＝%s；%d 站＝%s；int3 填充带 5 处＝%s；\"delete\" tag＝%s；census＝%s；"
      "八体（fed0／ff40／0070／00a0／ffa0／ff10／ff20／fe90）E8/E9 全零＋十一体零数据指针"
      "＝%s" % ("OK" if ok_b else "MISMATCH", len(S7_PINS),
             "OK" if ok_p else "MISMATCH",
             "OK" if ok_raw else "MISMATCH", "OK" if ok_tag else "MISMATCH",
             "OK" if ok_c else "MISMATCH",
             "OK" if zero_calls and no_ptr else "MISMATCH"))
    w("→ deleting 析构两体（ff40／ffa0）与其余内联源体＝E8／E9／数据指针三通道零＝未入任何 "
      "vt＝孤体登记（不翻死代码终局·间接面归他机）")
    w("  **勘正候选（本域·登记不翻原文）**＝轮 68 事实㉓「FUN_6f19fe90 [fe90,fec4) 13 条」"
      "实为 21 条（fe00 自身 [fe00,fe90) 47 条＋fe90 21 条＝68 对合；后接 int3×12 再到 "
      "FUN_6f19fed0）＝%s" % ("OK" if ok_k else "MISMATCH"))


S8_PINS = [
    (0x6F8BCB30, "mov ecx, dword ptr [ebp - 0x10]"),
    (0x6F8BCB33, "add ecx, 4"),
    (0x6F8BCB36, "jmp 0x6f19fca0"),
    (0x6F8BCB3B, "mov ecx, dword ptr [ebp - 0x10]"),
    (0x6F8BCB3E, "add ecx, 0x14"),
    (0x6F8BCB41, "jmp 0x6f19fd60"),
    (0x6F8BCB46, "mov edx, dword ptr [esp + 8]"),
    (0x6F8BCB52, "call 0x6f771125"),
    (0x6F8BCB57, "mov eax, 0x6fadcc20"),
    (0x6F8BCB84, "mov edx, dword ptr [esp + 8]"),
    (0x6F8BCB90, "call 0x6f771125"),
    (0x6F8BCB95, "mov eax, 0x6fadcc54"),
    (0x6F19FE03, "push -1"),
    (0x6F19FE05, "push 0x6f8bcb46"),
    (0x6F19FE11, "push ecx"),
    (0x6F19FE31, "mov dword ptr [ebp - 4], 1"),
]


def run_s8(img):
    w("== S8 EH 成员 unwind 结构（T dtor＋泛实例 FUN_6f19fe00）==")
    ok_d = True
    ok_d &= u32_eq(img, 0x6FADCC54, 0x19930522)
    ok_d &= u32_eq(img, 0x6FADCC58, 2)
    ok_d &= u32_eq(img, 0x6FADCC5C, 0x6FADCC44)
    ok_d &= u32_eq(img, 0x6FADCC44, 0xFFFFFFFF)
    ok_d &= u32_eq(img, 0x6FADCC48, 0x6F8BCB70)
    ok_d &= u32_eq(img, 0x6FADCC4C, 0)
    ok_d &= u32_eq(img, 0x6FADCC50, 0x6F8BCB7A)
    ok_f = True
    ok_f &= u32_eq(img, 0x6FADCC20, 0x19930522)
    ok_f &= u32_eq(img, 0x6FADCC24, 2)
    ok_f &= u32_eq(img, 0x6FADCC28, 0x6FADCC10)
    ok_f &= u32_eq(img, 0x6FADCC10, 0xFFFFFFFF)
    ok_f &= u32_eq(img, 0x6FADCC14, 0x6F8BCB30)
    ok_f &= u32_eq(img, 0x6FADCC18, 0)
    ok_f &= u32_eq(img, 0x6FADCC1C, 0x6F8BCB3B)
    ok_p = pins(img, S8_PINS, "s8:pins")
    ok_raw = raw_eq(img, 0x6F8BCB61, b"\xcc" * 15)
    ok_c = True
    ok_c &= census_eq(img, 0x6F8BCB70, [0x6FADCC48], "s8:ref_bcb70")
    ok_c &= census_eq(img, 0x6F8BCB7A, [0x6FADCC50], "s8:ref_bcb7a")
    w("  T dtor FuncInfo 0x6fadcc54 {magic 19930522·maxState 2·pUnwindMap 0x6fadcc44}＝%s；"
      "unwind map 两项 {toState -1→0x6f8bcb70 框成员析构}／{toState 0→0x6f8bcb7a 容器成员"
      "析构}；两 funclet 指针全镜像各恰 1 引用＝%s" % (
          "OK" if ok_d else "MISMATCH", "OK" if ok_c else "MISMATCH"))
    w("  FUN_6f19fe00 FuncInfo 0x6fadcc20·unwind map 0x6fadcc10 {→-1: 0x6f8bcb30 this="
      "[ebp-0x10]+4→FUN_6f19fca0}／{→0: 0x6f8bcb3b this=[ebp-0x10]+0x14→thunk}（泛实例形·"
      "this 存栈槽 [ebp-0x10]＝fe11 push ecx）＝%s" % ("OK" if ok_f else "MISMATCH"))
    w("  两 catch 处理体（bcb46→FuncInfo 0x6fadcc20／bcb84→FuncInfo 0x6fadcc54·均经 "
      "__security_check_cookie 0x6f771125）＋六 funclet 体等 %d 站＝%s；int3×15 填充 "
      "[bcb61,bcb70)＝%s" % (len(S8_PINS), "OK" if ok_p else "MISMATCH",
                       "OK" if ok_raw else "MISMATCH"))
    w("→ 字面量 census 里两「邻件」址的第二处引用（0x6f8bcb71／0x6f8bcb7b）＝dtor 的成员"
      "逆序析构 unwind funclet＝把两址当 **T 的成员** 用；成员声明序＝框（T+4）在前、"
      "容器（T+0x14）在后（体内析构序容器先框后）；运行期 unwind 索引语义不在本刀裁定范围")


INIT_TABLE = [
    (0x6F94F104, 0x6F005570), (0x6F94F108, 0x6F005590), (0x6F94F10C, 0x6F0055A0),
    (0x6F94F110, 0x6F0055E0), (0x6F94F114, 0x6F005610), (0x6F94F118, 0x6F005600),
    (0x6F94F11C, 0x6F005650), (0x6F94F120, 0x6F005630),
]

NBR_PINS = [
    (0x6F005570, "push 0x100"),
    (0x6F005575, "push 0x1d8"),
    (0x6F00557A, "mov ecx, 0x6fbe3f80"),
    (0x6F00557F, "call 0x6f04d0a0"),
    (0x6F005584, "push 0x6f945d30"),
    (0x6F005589, "call 0x6f77121f"),
    (0x6F00558E, "pop ecx"),
    (0x6F00558F, "ret"),
    (0x6F04D0A3, "mov eax, dword ptr [ebp + 8]"),
    (0x6F04D0A6, "mov edx, 4"),
    (0x6F04D0BB, "cmovb eax, edx"),
    (0x6F04D0C5, "mov dword ptr [ecx], eax"),
    (0x6F04D0C7, "mov edx, 1"),
    (0x6F04D0CC, "mov eax, dword ptr [ebp + 0xc]"),
    (0x6F04D0D1, "cmovb eax, edx"),
    (0x6F04D0D4, "mov dword ptr [ecx + 4], eax"),
    (0x6F04D0DA, "ret 8"),
    (0x6F945D30, "mov ecx, 0x6fbe3f80"),
    (0x6F945D35, "jmp 0x6f04d0e0"),
    (0x6F005590, "push 0"),
    (0x6F005592, "mov ecx, 0x6fbe3f94"),
    (0x6F005597, "call 0x6f1ae7e0"),
    (0x6F00559C, "ret"),
    (0x6F1AE7E9, "mov eax, 0x22b63cbf"),
    (0x6F1AE800, "mov eax, 0x4325c53f"),
    (0x6F1AE812, "mov eax, 0x3521cfb3"),
    (0x6F1AE830, "mov eax, 0xae4c415d"),
    (0x6F1AE84E, "mov dword ptr [ebx + 4], esi"),
    (0x6F1AE854, "ret 4"),
    (0x6F0055A0, "mov ecx, 0x6fbe3fec"),
    (0x6F0055A5, "call 0x6f19fb80"),
    (0x6F0055AA, "push 0x6f945d40"),
    (0x6F0055AF, "call 0x6f77121f"),
    (0x6F0055B5, "ret"),
    (0x6F0055E0, "movss xmm0, dword ptr [0x6f950d8c]"),
    (0x6F0055E8, "divss xmm0, dword ptr [0x6fb68a50]"),
    (0x6F0055F0, "movss dword ptr [0x6fbe4018], xmm0"),
    (0x6F0055F8, "ret"),
    (0x6F005610, "mov ecx, 0x6fbe401c"),
    (0x6F005615, "call 0x6f1a1580"),
    (0x6F00561A, "push 0x6f945e00"),
    (0x6F00561F, "call 0x6f77121f"),
    (0x6F005625, "ret"),
]


def run_s9(img):
    w("== S9 真邻件 census（CRT 初始化函数指针表连续五项＋其邻三项）==")
    ok_t = True
    for va, want in INIT_TABLE:
        ok_t &= u32_eq(img, va, want)
    ok_b = True
    ok_b &= range_count_eq(img, 0x6F005570, 0x6F005590, 8, "s9:stub5570")
    ok_b &= extent(img, 0x6F04D0A0, 0x6F04D0DD, 18, "s9:d0a0")
    ok_b &= extent(img, 0x6F005590, 0x6F00559D, 4, "s9:stub5590")
    ok_b &= extent(img, 0x6F1AE7E0, 0x6F1AE857, 50, "s9:e7e0")
    ok_b &= extent(img, 0x6F0055A0, 0x6F0055B6, 6, "s9:stub55a0")
    ok_b &= extent(img, 0x6F0055E0, 0x6F0055F9, 4, "s9:stub55e0")
    ok_b &= extent(img, 0x6F005610, 0x6F005626, 6, "s9:stub5610")
    ok_p = pins(img, NBR_PINS, "s9:pins")
    ok_raw = raw_eq(img, 0x6F04D0E0, b"\xc3") \
        and raw_eq(img, 0x6F945D3A, b"\xcc" * 6) \
        and raw_eq(img, 0x6F00559D, b"\xcc" * 3)
    one = f32(img, 0x6F950D8C)
    twopi = f32(img, 0x6FB68A50)
    ok_f = one == 1.0 and abs(twopi - 6.2831854820251465) < 1e-9
    check("s9:floats", ok_f, "%r %r" % (one, twopi))
    ok_c = True
    ok_c &= census_eq(img, 0x6FBE4018, [0x6F0055F4], "s9:lit_4018")
    ok_c &= census_eq(img, 0x6FBE3F80,
                      [0x6F00557B, 0x6F199974, 0x6F199C9B, 0x6F19F9D0, 0x6F945D31],
                      "s9:lit_pool")
    ok_c &= census_eq(img, 0x6FBE3F94, [0x6F005593, 0x6F19DC5D], "s9:lit_rng")
    w("  初始化表 [6f94f104..6f94f120] 八 dword＝{5570,5590,55a0,55e0,5610｜5600,5650,5630}＝%s"
      % ("OK" if ok_t else "MISMATCH"))
    w("  ①桩 0x6f005570 8 条＝push 0x100／push 0x1d8／mov ecx,0x6fbe3f80／call "
      "FUN_6f04d0a0／atexit 0x6f945d30＝**对象池全局 0x6fbe3f80**（FUN_6f04d0a0 18 条·"
      "ret 8＝min(4,arg1)→[this]／min(1,arg2)→[this+4] 桶夹紧构造器＝E-0071；池全局读法＝"
      "E-0326 事实⑨）·dtor 0x6f945d30 2 条＝mov ecx,0x6fbe3f80; jmp FUN_6f04d0e0（空体 ret）")
    w("  ②桩 0x6f005590 4 条（无 atexit）＝push 0／mov ecx,0x6fbe3f94／call FUN_6f1ae7e0"
      "（50 条·ret 4·四魔数 22b63cbf／4325c53f／3521cfb3／ae4c415d＝rng_init）＝**RNG 槽 "
      "0x6fbe3f94**（seed 0＝E-0313 L300）")
    w("  ③桩 0x6f0055a0 6 条＝T（轮 65）；④桩 0x6f0055e0 4 条＝movss 1.0f／divss "
      "2πf／movss [0x6fbe4018]＝**静态 float 0x6fbe4018＝1.0f/(2π)**（字面量通道恰 1 站＝"
      "写站；读面不在本刀 census）；⑤桩 0x6f005610 6 条＝T2（S10）")
    w("  extents 7 体＝%s；%d 站＝%s；空体／填充 raw＝%s；float 常量 %r／%r＝%s；"
      "census（4018 恰 1／池 5 站／RNG 槽 2 站）＝%s" % (
          "OK" if ok_b else "MISMATCH", len(NBR_PINS), "OK" if ok_p else "MISMATCH",
          "OK" if ok_raw else "MISMATCH", one, twopi,
          "OK" if ok_f else "MISMATCH", "OK" if ok_c else "MISMATCH"))


T2CTOR_PINS = [
    (0x6F1A1587, "mov dword ptr [esi], 0x6f964d98"),
    (0x6F1A15CB, "cmp dword ptr [esi + 4], 0xc"),
    (0x6F1A15D1, "lea ecx, [esi + 4]"),
    (0x6F1A15D4, "call 0x6f1a37c0"),
    (0x6F1A15DC, "mov dword ptr [esi + 4], 0xc"),
    (0x6F1A15ED, "mov dword ptr [esi + 0x24], 0xffffffff"),
]

T2DTOR_PINS = [
    (0x6F945E05, "push 0x6f8bcc24"),
    (0x6F945E22, "mov dword ptr [0x6fbe401c], 0x6f964d98"),
    (0x6F945E2C, "push 1"),
    (0x6F945E3A, "call 0x6f1a2880"),
    (0x6F945E3F, "mov ecx, 0x6fbe4030"),
    (0x6F945E44, "call 0x6f1a1aa0"),
    (0x6F945E49, "mov ecx, 0x6fbe4020"),
    (0x6F945E4E, "call 0x6f1a37c0"),
    (0x6F945E53, "mov edx, dword ptr [0x6fbe4024]"),
    (0x6F945E6B, "mov eax, 0x6fbe4024"),
    (0x6F945E85, "mov dword ptr [0x6fbe4024], 0"),
    (0x6F945E8F, "mov dword ptr [0x6fbe4028], 0"),
]

T2_NODE_PINS = [
    (0x6F1A2917, "lea ecx, [esi + 0x1c]"),
    (0x6F1A291A, "call 0x6f1a1a50"),
    (0x6F1A2921, "call 0x6f1a1b40"),
    (0x6F1A292A, "push 0x6fb823d8"),
    (0x6F1A2930, "call 0x6f1205ce"),
    (0x6F1A2937, "ret 4"),
    (0x6F1A2A39, "or eax, 8"),
    (0x6F1A2A42, "push 0x6fb823d8"),
    (0x6F1A2A47, "add eax, 0x2c"),
    (0x6F1A2A4B, "call 0x6f120628"),
]

T2_USE_PINS = [
    (0x6F1A2063, "dec dword ptr [esi + 0x18]"),
    (0x6F1A2066, "jne 0x6f1a2080"),
    (0x6F1A2069, "mov ecx, 0x6fbe401c"),
    (0x6F1A206E, "call 0x6f1a3700"),
    (0x6F1A2073, "mov eax, dword ptr [0x6fbe401c]"),
    (0x6F1A2078, "mov ecx, 0x6fbe401c"),
    (0x6F1A207E, "call dword ptr [eax]"),
    (0x6F1A2E8D, "mov ecx, 0x6fbe401c"),
    (0x6F1A2E92, "call 0x6f1a3080"),
    (0x6F1A2E9E, "push 0x58"),
    (0x6F1A2EA0, "push 0x6f964da8"),
    (0x6F1A2EA7, "call 0x6f120628"),
    (0x6F1A2EBF, "call 0x6f1a16d0"),
    (0x6F1A2ED2, "call 0x6f120694"),
    (0x6F1A2ED9, "mov ecx, 0x6fbe401c"),
    (0x6F1A2EE0, "call 0x6f1a2940"),
]

T2_EH_PINS = [
    (0x6F8BCC10, "mov ecx, 0x6fbe4020"),
    (0x6F8BCC15, "jmp 0x6f1a1a10"),
    (0x6F8BCC1A, "mov ecx, 0x6fbe4030"),
    (0x6F8BCC1F, "jmp 0x6f1a1b30"),
    (0x6F1A1B30, "jmp 0x6f1a1aa0"),
    (0x6F8BCC24, "mov edx, dword ptr [esp + 8]"),
    (0x6F8BCC30, "call 0x6f771125"),
    (0x6F8BCC35, "mov eax, 0x6fadcd1c"),
]

TWINS = [
    (0x6F19FB80, 0x6F1A1580, 30, "s10:twin_ctor"),
    (0x6F945D40, 0x6F945E00, 43, "s10:twin_dtor"),
    (0x6F19FCE0, 0x6F1A1AA0, 53, "s10:twin_container_clean"),
    (0x6F1A0EB0, 0x6F1A37C0, 29, "s10:twin_frame_purge"),
    (0x6F1A04C0, 0x6F1A2880, 59, "s10:twin_purge_all"),
    (0x6F19FCA0, 0x6F1A1A10, 22, "s10:twin_frame_dtor"),
    (0x6F1A0190, 0x6F1A21B0, 13, "s10:twin_clear"),
    (0x6F1A0A40, 0x6F1A3080, 50, "s10:twin_find"),
    (0x6F19FFD0, 0x6F1A1DF0, 18, "s10:twin_deleting_dtor"),
    (0x6F19FE00, 0x6F1A1BD0, 68, "s10:twin_cleanup"),
]

T2_37C0_E8 = [0x6F1A15D4, 0x6F1A1A13, 0x6F1A1ABC, 0x6F1A1C18, 0x6F1A1CA3, 0x6F1A1D67,
              0x6F1A201E, 0x6F1A253C, 0x6F1A277D, 0x6F1A2897, 0x6F1A3335, 0x6F1A33F7,
              0x6F1A365F, 0x6F945E4E]


def run_s10(img):
    w("== S10 T2＝CAnimList 全局表 0x6fbe401c（同模板第二静态实例·T 真右邻）==")
    ok_b = True
    ok_b &= extent(img, 0x6F1A1580, 0x6F1A15F6, 30, "s10:ctor_body")
    ok_b &= extent(img, 0x6F945E00, 0x6F945EA8, 43, "s10:dtor_body")
    ok_b &= extent(img, 0x6F1A1AA0, 0x6F1A1B1C, 53, "s10:1aa0_body")
    ok_b &= extent(img, 0x6F1A37C0, 0x6F1A3803, 29, "s10:37c0_body")
    ok_b &= extent(img, 0x6F1A2880, 0x6F1A290F, 59, "s10:2880_body")
    ok_b &= extent(img, 0x6F1A1A10, 0x6F1A1A4D, 22, "s10:1a10_body")
    ok_b &= extent(img, 0x6F1A2910, 0x6F1A293A, 16, "s10:vt0_body")
    ok_b &= extent(img, 0x6F1A2060, 0x6F1A2082, 13, "s10:release_body")
    ok_p = pins(img, T2CTOR_PINS, "s10:ctor_pins")
    ok_p &= pins(img, T2DTOR_PINS, "s10:dtor_pins")
    ok_p &= pins(img, T2_NODE_PINS, "s10:node_pins")
    ok_p &= pins(img, T2_USE_PINS, "s10:use_pins")
    ok_p &= pins(img, T2_EH_PINS, "s10:eh_pins")
    ok_t = True
    for a, b, cnt, tag in TWINS:
        ok_t &= twin_eq(img, a, b, cnt, tag)
    ok_v = True
    for k, want in enumerate((0x6F1A2910, 0x6F1A2A30, 0x6F1A1DF0, 0x6F1A21B0)):
        ok_v &= u32_eq(img, 0x6F964D98 + 4 * k, want)
    for k, want in enumerate((0x6F1A0550, 0x6F1A0580, 0x6F19FFD0, 0x6F1A0190)):
        ok_v &= u32_eq(img, 0x6F964D6C + 4 * k, want)
    ok_v &= raw_eq(img, 0x6F964DA8, b"SprAnimList.cpp\x00")
    ok_v &= raw_eq(img, 0x6F964D7C, b"HSTRINGREF\x00\x00")
    ok_g = True
    for va, want in ((0x6FB823D8, ".?AUCAnimList@@"),
                     (0x6FB82404, ".?AV?$TSExplicitList@UCAnimList@@$0?CCCCCCCD@@@"),
                     (0x6FB82314, ".?AUSTRINGREF@@")):
        got = img.cstr(va, 90)
        ok_g &= got == want
        check("s10:tag:%08x" % va, got == want, repr(got))
    ok_g &= u32_eq(img, 0x6F1A1B0E, 0x6FB82404)
    ok_e = True
    ok_e &= u32_eq(img, 0x6FADCD1C, 0x19930522)
    ok_e &= u32_eq(img, 0x6FADCD20, 2)
    ok_e &= u32_eq(img, 0x6FADCD24, 0x6FADCD0C)
    ok_e &= u32_eq(img, 0x6FADCD0C, 0xFFFFFFFF)
    ok_e &= u32_eq(img, 0x6FADCD10, 0x6F8BCC10)
    ok_e &= u32_eq(img, 0x6FADCD14, 0)
    ok_e &= u32_eq(img, 0x6FADCD18, 0x6F8BCC1A)
    ok_c = True
    ok_c &= census_eq(img, 0x6FBE401C,
                      [0x6F005611, 0x6F1A206A, 0x6F1A2074, 0x6F1A2079, 0x6F1A2E8E,
                       0x6F1A2EDA, 0x6F945E24, 0x6F945E2F], "s10:lit_T2")
    ok_c &= census_eq(img, 0x6FBE4020, [0x6F8BCC11, 0x6F945E4A], "s10:lit_T2p4")
    ok_c &= census_eq(img, 0x6FBE4030, [0x6F8BCC1B, 0x6F945E40], "s10:lit_T2p14")
    ok_c &= census_eq(img, 0x6FBE4024,
                      [0x6F945E55, 0x6F945E6C, 0x6F945E79, 0x6F945E87], "s10:lit_T2p8")
    ok_c &= census_eq(img, 0x6FBE4028, [0x6F945E5F, 0x6F945E7E, 0x6F945E91],
                      "s10:lit_T2pc")
    zero = True
    for a in (0x6FBE4034, 0x6FBE4038, 0x6FBE403C, 0x6FBE4040):
        if imm_census(img, a):
            zero = False
    check("s10:lit_T2_tail_zero", zero, "T2+0x18..T2+0x24")
    ok_c &= zero
    ok_k = True
    ok_k &= call_eq(img, 0x6F1A2880, [0x6F1A1C08, 0x6F1A21B5, 0x6F945E3A], [],
                    "s10:census_2880")
    ok_k &= call_eq(img, 0x6F1A1AA0,
                    [0x6F1A1C10, 0x6F1A1DC6, 0x6F1A2043, 0x6F1A21CB, 0x6F945E44],
                    [0x6F1A1B30], "s10:census_1aa0")
    ok_k &= call_eq(img, 0x6F1A37C0, T2_37C0_E8, [], "s10:census_37c0")
    ok_k &= call_eq(img, 0x6F1A1580, [0x6F005615], [], "s10:census_ctor")
    ok_k &= call_eq(img, 0x6F1A1A10, [], [0x6F8BCBD6, 0x6F8BCC15], "s10:census_1a10")
    w("  T2 ctor FUN_6f1a1580 [1580,15f6) 30 条（vt 0x6f964d98·**头框加数 0xc**〔T＝0x14〕）"
      "／atexit dtor 0x6f945e00 [e00,ea8) 43 条（SEH 0x6f8bcc24·T2+0x14=0x6fbe4030→"
      "FUN_6f1a1aa0／T2+4=0x6fbe4020→FUN_6f1a37c0／舞步 [T2+8]/[T2+0xc]）＝%s" % (
          "OK" if ok_b else "MISMATCH"))
    w("  十对孪生体助记符序列逐位相等＝ctor(30)／dtor(43)／容器清理 fce0↔1aa0(53)／链净化 "
      "eb0↔37c0(29)／净化全链 04c0↔2880(59)／框析构 fca0↔1a10(22)／clear 0190↔21b0(13)／"
      "按名查 a40↔3080(50)／deleting dtor ffd0↔1df0(18)／表清理 fe00↔1bd0(68)＝%s" % (
          "OK" if ok_t else "MISMATCH"))
    w("  vt 0x6f964d98 四槽 {FUN_6f1a2910／FUN_6f1a2a30／FUN_6f1a1df0／FUN_6f1a21b0}＋"
      "vt+0x10 串=\"SprAnimList.cpp\"（T vt 0x6f964d6c 四槽＋\"HSTRINGREF\" 对照）＝%s；"
      "节点 tag \".?AUCAnimList@@\"@0x6fb823d8（工厂 FUN_6f1a2a30 #401(参2+0x2c,tag,-2,"
      "参3|8)／vt+0 FUN_6f1a2910 #403）＋数组 tag \".?AV?$TSExplicitList@UCAnimList@@…\""
      "@0x6fb82404（站 0x6f1a1b0d）＝%s" % ("OK" if ok_v else "MISMATCH",
                                    "OK" if ok_g else "MISMATCH"))
    w("  EH 同构＝FuncInfo 0x6fadcd1c·unwind map 0x6fadcd0c {→-1: 0x6f8bcc10 T2+4→"
      "FUN_6f1a1a10}／{→0: 0x6f8bcc1a T2+0x14→thunk 0x6f1a1b30→FUN_6f1a1aa0}＝%s" % (
          "OK" if ok_e else "MISMATCH"))
    w("  字面量 census＝T2 恰 8 {桩 5611／FUN_6f1a2069·74·79／FUN_6f1a2e8e·eda／dtor e24·e2f}"
      "／T2+4 恰 2 {funclet,dtor}／T2+0x14 恰 2 {funclet,dtor}／T2+8 恰 4／T2+0xc 恰 3／"
      "T2+0x18..+0x24 全零＝%s" % ("OK" if ok_c else "MISMATCH"))
    w("  读者两面＝**FUN_6f1a2060 [2060,2082) 13 条＝CAnimList 引用计数释放体**（dec "
      "[this+0x18]→归零则 push this／FUN_6f1a3700(T2,this) 摘除／call [T2 vt+0] 节点释放"
      "＝轮 64「旧释放」正名）＋FUN_6f1a2e60 插入站（按名查 FUN_6f1a3080→miss 则 "
      "#401(0x2c,\"SprAnimList.cpp\",0x58,0)＋ctor FUN_6f1a16d0→#590 哈希→FUN_6f1a2940 "
      "插入＝轮 64「词表」＝CAnimList 注册表）；四孪生被调 census（2880 E8 3／1aa0 E8 5 "
      "E9 1／37c0 E8 14／ctor E8 1／1a10 E9 2）＝%s" % ("OK" if ok_p and ok_k else "MISMATCH"))
    w("→ T2＝CAnimList 全局表（源文件名串＋节点 tag 双钉）＝TSExplicitList 模板第二静态"
      "实例；T2 体级（查／插／节点 ctor／FUN_6f1a3700）与 SprLinkTable 等续簇＝沿留")


S11_PINS = [
    (0x6F005600, "push 0x53705269"),
    (0x6F005605, "mov ecx, 0x6fbe4044"),
    (0x6F00560A, "call 0x6f1ae7e0"),
    (0x6F00560F, "ret"),
    (0x6F005630, "mov ecx, 0x6fbe407c"),
    (0x6F005635, "call 0x6f1a3a50"),
    (0x6F00563A, "push 0x6f945eb0"),
    (0x6F00563F, "call 0x6f77121f"),
    (0x6F005645, "ret"),
    (0x6F005650, "mov ecx, 0x6fbe4054"),
    (0x6F005655, "call 0x6f1a3ad0"),
    (0x6F00565A, "push 0x6f945f60"),
    (0x6F00565F, "call 0x6f77121f"),
    (0x6F005665, "ret"),
]


def band_tags(img, lo, hi):
    """[lo,hi) 内 push imm32∈[0x6fb82000,0x6fb82800) 站→(站, cstr)。"""
    d = img.data
    o_lo, o_hi = img.off(lo), img.off(hi)
    out = []
    i = o_lo
    while True:
        i = d.find(b"\x68", i, o_hi)
        if i < 0 or i + 5 > o_hi:
            break
        v = struct.unpack_from("<I", d, i + 1)[0]
        if 0x6FB82000 <= v < 0x6FB82800:
            out.append((lo + (i - o_lo), img.cstr(v, 90)))
        i += 1
    return out


def band_eq(img, lo, hi, want, tag):
    got = band_tags(img, lo, hi)
    ok = got == want
    check(tag, ok, "got %s" % ([(hex(a), b) for a, b in got] if not ok else "%d 站" % len(got)))
    return ok


def run_s11(img):
    w("== S11 静态簇续＋带扫标签站＋vt 簇 ==")
    s_ = ".?AUSTRINGREF@@"
    ts_s = ".?AV?$TSExplicitList@USTRINGREF@@$0?CCCCCCCD@@@"
    a_ = ".?AUANIM@@"
    c_ = ".?AUCAnimList@@"
    ts_c = ".?AV?$TSExplicitList@UCAnimList@@$0?CCCCCCCD@@@"
    p_ = ".?AUPROPARRAY@@"
    ts_b = ".?AV?$TSExplicitList@UCBoneList@@$0?CCCCCCCD@@@"
    ts_l = ".?AV?$TSExplicitList@UCLinkList@@$0?CCCCCCCD@@@"
    b_ = ".?AUCBoneList@@"
    l_ = ".?AUCLinkList@@"
    ok_band = True
    ok_band &= band_eq(img, 0x6F1A0400, 0x6F1A1580, [
        (0x6F1A0563, s_), (0x6F1A0592, s_), (0x6F1A0963, s_),
        (0x6F1A0B61, ts_s), (0x6F1A0B7E, ts_s), (0x6F1A0C1B, ts_s)], "s11:band_a")
    ok_band &= band_eq(img, 0x6F1A1580, 0x6F1A4500, [
        (0x6F1A1A91, a_), (0x6F1A1B0D, ts_c), (0x6F1A2192, c_), (0x6F1A292A, c_),
        (0x6F1A2A42, c_), (0x6F1A2D73, c_), (0x6F1A31D6, a_), (0x6F1A31F3, a_),
        (0x6F1A32F4, a_), (0x6F1A3381, ts_c), (0x6F1A339E, ts_c), (0x6F1A343B, ts_c),
        (0x6F1A3EE1, p_), (0x6F1A3F5D, ts_b), (0x6F1A3FDD, ts_l)], "s11:band_b")
    ok_band &= band_eq(img, 0x6F1A4500, 0x6F1A5A00, [
        (0x6F1A4B62, b_), (0x6F1A4BB2, l_), (0x6F1A554A, b_), (0x6F1A557A, l_),
        (0x6F1A5782, b_), (0x6F1A5872, l_)], "s11:band_c")
    ok_p = pins(img, S11_PINS, "s11:pins")
    ok_v = True
    ok_v &= u32_eq(img, 0x6F1A3A59, 0x6F964DD0) and u32_eq(img, 0x6F1A3AD9, 0x6F964DBC)
    ok_v &= raw_eq(img, 0x6F1A3A57, b"\xc7\x06") and raw_eq(img, 0x6F1A3AD7, b"\xc7\x06")
    ok_v &= raw_eq(img, 0x6F964DE0, b"SprLinkTable.cpp\x00")
    ok_v &= raw_eq(img, 0x6F964DFC, b"cmemblock.cpp\x00")
    for k, want in enumerate((0x6F1A5560, 0x6F1A5860, 0x6F1A4530, 0x6F1A4C10)):
        ok_v &= u32_eq(img, 0x6F964DBC + 4 * k, want)
    for k, want in enumerate((0x6F1A5530, 0x6F1A5770, 0x6F1A4500, 0x6F1A4BD0)):
        ok_v &= u32_eq(img, 0x6F964DD0 + 4 * k, want)
    ok_c = True
    ok_c &= census_eq(img, 0x6FBE4044, [0x6F005606, 0x6F1A3008], "s11:lit_4044")
    ok_c &= census_eq(img, 0x6F964DD0, [0x6F1A3A59, 0x6F1A416B, 0x6F945ED8], "s11:vt_dd0")
    ok_c &= census_eq(img, 0x6F964DBC, [0x6F1A3AD9, 0x6F1A41FB, 0x6F945F88], "s11:vt_dbc")
    ok_c &= census_eq(img, 0x6F964D98, [0x6F1A1589, 0x6F1A1BFB, 0x6F945E28], "s11:vt_d98")
    ok_c &= census_eq(img, 0x6F964D6C, [0x6F19FB89, 0x6F19FE2B, 0x6F945D68], "s11:vt_d6c")
    ok_c &= census_eq(img, 0x6F964DA8, [0x6F1A2EA1], "s11:str_SprAnimList")
    ok_c &= census_eq(img, 0x6F964DE0, [0x6F1A5EF4, 0x6F1A5FD1], "s11:str_SprLinkTable")
    ok_c &= census_eq(img, 0x6F964DFC, [0x6F1A73F1], "s11:str_cmemblock")
    ok_c &= census_eq(img, 0x6F964D7C, [0x6F1A0E64], "s11:str_HSTRINGREF")
    w("  带扫 push 标签站（imm32∈[0x6fb82000,0x6fb82800)）＝带 A [1a0400,1a1580) 6 站"
      "（STRINGREF×3／TSExplicitList<STRINGREF>×3）／带 B [1a1580,1a4500) 15 站（ANIM×4／"
      "CAnimList×4／TSExplicitList<CAnimList>×4／PROPARRAY／TSExplicitList<CBoneList>／"
      "TSExplicitList<CLinkList>）／带 C [1a4500,1a5a00) 6 站（CBoneList×3／CLinkList×3）"
      "＝%s" % ("OK" if ok_band else "MISMATCH"))
    w("  静态簇续＝桩 0x6f005600（push 'SpRi'／RNG 槽 0x6fbe4044／rng_init＝E-0306 L198）"
      "／桩 0x6f005650（0x6fbe4054·ctor FUN_6f1a3ad0 装 vt 0x6f964dbc）／桩 0x6f005630"
      "（0x6fbe407c·ctor FUN_6f1a3a50 装 vt 0x6f964dd0＋\"SprLinkTable.cpp\"）14 站＝%s" % (
          "OK" if ok_p else "MISMATCH"))
    w("  vt 簇 0x6f964d5c..0x6f964e10＝{STRINGREF 条目 vt／STRINGREF 表 vt+\"HSTRINGREF\"／"
      "CAnimList 表 vt+\"SprAnimList.cpp\"／vt 0x6f964dbc／vt 0x6f964dd0+\"SprLinkTable.cpp\""
      "／vt 0x6f964df8+\"cmemblock.cpp\"} 槽钉＋安装站 raw c706＝%s" % (
          "OK" if ok_v else "MISMATCH"))
    w("  census＝0x6fbe4044 恰 2／四 vt 各恰 3 安装站（ctor／清理体／dtor）／四 vt 内嵌串（三源文件名＋HSTRINGREF）"
      "引用站（SprAnimList.cpp 恰 1＝0x6f1a2ea1／SprLinkTable.cpp 恰 2／cmemblock.cpp 恰 1"
      "／HSTRINGREF 恰 1＝轮 64 edx 钉复钉）＝%s" % ("OK" if ok_c else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_audio_r69_ev.py [--write|--check]")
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
    run_s10(img)
    run_s11(img)
    text = "\n".join(LINES) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    reds = [c for c in CHECKS if not c[1]]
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
