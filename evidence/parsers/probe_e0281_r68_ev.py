# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝对账核转＋e0297 L206 勘误候选归属裁定（2026-12-17，
音频线轮 69 AUDIO-R68-EV；任务书① vt 五体体级已被轮 68 消费＝核转零重证；
任务书⑥＝E0281-R1TAIL-EV 节「勘误候选一件」归属裁定；零桥 capstone＋PE 直读）。

任务面（原任务书 AUDIO-R68-EV）：
  ① vt+8/vt+0xc 两体＋条目 vt 三体体级 —— 台账真身（HEAD c62daeb4 blob）末节
     轮 68 AUDIO-STUB-EV（7c9fd34b）标题即「消费轮 67 沿留①③」＝五体体级
     （事实⑱–㉒·探针 probe_e0281_vt69_ev.py 69/69）已闭＝本窗核转零重证。
  ⑥ e0297 L206「FUN_6f18cab0+FUN_6f133580 相机枚举环（FUN_6f12fa70(0)×相机数
     +FUN_6f130a10 收尾）」勘误候选一件（本档 R1TAIL-EV 节登记·归 e0297 域窗
     裁定）＝本窗裁定＝成立（勘误），范围收窄到该括注一句。

查库先行（零 REA job·命中即引用）：
  - e0279 L661＝FUN_6f18cab0 [0x6f18cab0,0x6f18caf7) 72B＝SysMessage.cpp
    消息派发体·callers 四容器；e0297 L393＝增补事实⑮勘误（FUN_6f133580/
    FUN_6f132530 不属相机域）；e0297 L242/L243＝FUN_6f133580 门式＋
    FUN_6f130a10=HMODEL_ 释放环；e0304 L274/L336＝FUN_6f12fa70(模型,0,0)＝
    模型序列置 0；e0332 L126＝模型置序入口 FUN_6f12fa70（E8 直调 15 站）→
    模型置序体 FUN_6f77a4a0；本档 R1TAIL-EV 事实⑱ E 段＝环站级读法。
  真空洞＝候选四子点的逐站字节钉＋站级 census＋档原文逐字钉＝本窗铺面。

裁定（详见 e0297.md 勘误注记二＋e0281.md 增补注记 2026-12-17 E0281-R68EV）：
  ① FUN_6f18cab0 非环成员＝SysMessage.cpp 消息派发体 72B 28 条；FUN_6f186a90
     内 E8 恰 1 站 0x6f186b69·ecx=&[ebp-0x20]（CModelStatus 栈块）·位于
     渲染对象空门（b6e..b73）与环（b79 起）之前。
  ② 「相机枚举环」→记录基实例表枚举环：FUN_6f133580 两站（b69 edx=0／c14
     edx=序号自增）·栈参＝&[ebp-0x34] 出参组；体 38 条 ret 4＝[+0x94]&0x10
     门→[+0x9c] 记录基 {+0x4c 计数门/+0x50 索引表/+0x44 记录带}＋[+0xc8]
     实例表→FUN_6f132530→1（非相机域·e0297 L393 自勘 join）。
  ③ 「FUN_6f12fa70(0)×相机数」→环 bb6..c1b 逐项 FUN_6f12fa70(项, edx=0,
     栈=0)×出参组计数 [ebp-0x30]（模型置序入口·edx 穿透 FUN_6f77a4a0 作序号）。
  ④ 「FUN_6f130a10 收尾」→出参组（HMODEL 句柄数组）释放环两站 bd8（每轮
     环后）/c27（返 0 出口）＋EH funclet 0x6f8bb9a8 尾跳同名。
  收窄＝L206 其余链读经 S8 维持钉成立（不在勘误范围）。

用法：python -I evidence/parsers/probe_e0281_r68_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r68-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "c62daeb4c35dd1a74e9d359610406a3c21e9b60d"  # 对账基点（台账末节轮 68）
VT69_SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-vt69-ev.txt")
VT69_SHA = "d4465484a0ad4fe95427579fc0c06de9f41e7a843f33ce20ba8394890d5f59cd"
R1TAIL_SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r1tail-ev.txt")
R1TAIL_SHA = "467088e300e62625c96c25549864c95cbb3a837174e15928aa077577f118044e"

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


def raw_eq(img, va, want):
    got = img.r(va, len(want))
    ok = got == want
    check("raw:%08x" % va, ok, "got %s want %s" % (got.hex(), want.hex()))
    return ok


def e89_census(img, target, lo=None, hi=None):
    d = img.data
    _nm, tva, _tvs, tra, trs = img.text
    e8, e9 = [], []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                st = tva + (i - tra)
                if (lo is None or st >= lo) and (hi is None or st < hi):
                    (e8 if op == 0xE8 else e9).append(st)
    return e8, e9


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


def blob(path):
    out = subprocess.run(["git", "show", BASE + ":" + path], cwd=ROOT,
                         capture_output=True)
    if out.returncode != 0:
        return None
    return out.stdout


def doc_line(data, needle):
    """needle（str）在 blob 字节中的首现行号（1 基）；未命中返 None。"""
    if data is None:
        return None
    k = data.find(needle.encode("utf-8"))
    if k < 0:
        return None
    return data.count(b"\n", 0, k) + 1


def doc_pin(tag, data, needle, want_line):
    got = doc_line(data, needle)
    check(tag, got == want_line, "got %r want %r" % (got, want_line))
    return got == want_line


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    w("== S1 对账核转复核（①vt 五体体级＝轮 68 已消费·在档标记）==")
    ok_v = ok_r = True
    try:
        s = open(VT69_SUMM, "rb").read().replace(b"\r\n", b"\n")
        ok_v = hashlib.sha256(s).hexdigest() == VT69_SHA
    except OSError:
        ok_v = False
    try:
        s = open(R1TAIL_SUMM, "rb").read().replace(b"\r\n", b"\n")
        ok_r = hashlib.sha256(s).hexdigest() == R1TAIL_SHA
    except OSError:
        ok_r = False
    check("s1:vt69_summ_sha", ok_v, VT69_SHA)
    check("s1:r1tail_summ_sha", ok_r, R1TAIL_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    ok_sec = e281 is not None and "E0281-STUB-EV".encode() in e281
    check("s1:stub_sec", ok_sec, "e0281@" + BASE[:8])
    five = ["FUN_6f19ffd0", "FUN_6f1a0190", "FUN_6f1a0000", "FUN_6f0e2170",
            "FUN_6f1a01e0"]
    miss = [f for f in five if e281 is None or f.encode() not in e281]
    check("s1:five_bodies", not miss, str(miss))
    ok_led = led is not None and "### 轮 68：AUDIO-STUB-EV".encode() in led \
        and "沿留移交（轮 69 起）".encode() in led \
        and "### 轮 69".encode() not in led
    check("s1:ledger_tail", ok_led, "台账末节=轮 68")
    w("  轮 68 摘要件 sha256＝%s；轮 64 摘要件 sha256＝%s" % (
        "OK" if ok_v else "MISMATCH", "OK" if ok_r else "MISMATCH"))
    w("  基点 %s blob＝e0281.md 含 E0281-STUB-EV 节＝%s·五体名全在档＝%s；"
      "台账末节=轮 68（轮 69 空）＝%s→**①已消费·核转零重证**" % (
          BASE[:8], "OK" if ok_sec else "MISMATCH", "OK" if not miss else "MISMATCH",
          "OK" if ok_led else "MISMATCH"))


def run_s2(img):
    w("== S2 FUN_6f18cab0＝SysMessage.cpp 消息派发体（候选①·非环成员）==")
    end, cnt = body_end(img, 0x6F18CAB0)
    ok_body = end == 0x6F18CAF8 and cnt == 28
    check("s2:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    ok_s = img.cstr(0x6F964A2C, 20) == "SysMessage.cpp"
    check("s2:cstr", ok_s, "0x6f964a2c")
    e8, e9 = e89_census(img, 0x6F18CAB0)
    ok_c = e8 == [0x6F0944CF, 0x6F1861F8, 0x6F186B69] and e9 == [0x6F33A6E6]
    check("s2:census", ok_c, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    ok = []
    ok.append(pin(img, 0x6F18CAB0, "push esi"))
    ok.append(pin(img, 0x6F18CAB1, "mov esi, ecx"))
    ok.append(pin(img, 0x6F18CAB3, "call 0x6f04f870"))
    ok.append(pin(img, 0x6F18CAB8, "test eax, eax"))
    ok.append(pin(img, 0x6F18CABA, "je 0x6f18cac3"))
    ok.append(pin(img, 0x6F18CABC, "mov eax, 1"))
    ok.append(pin(img, 0x6F18CAC2, "ret"))
    ok.append(pin(img, 0x6F18CAC4, "push 0"))
    ok.append(pin(img, 0x6F18CAC8, "call 0x6f04f7a0"))
    ok.append(pin(img, 0x6F18CAD1, "call 0x6f04f840"))
    ok.append(pin(img, 0x6F18CADA, "call 0x6f18cb00"))
    ok.append(pin(img, 0x6F18CADF, "push 0"))
    ok.append(pin(img, 0x6F18CAE1, "push 0x94"))
    ok.append(pin(img, 0x6F18CAE6, "push 0x6f964a2c"))
    ok.append(pin(img, 0x6F18CAEB, "push edi"))
    ok.append(pin(img, 0x6F18CAEE, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F18CAF7, "ret"))
    w("  extent [0x6f18cab0,0x6f18caf8) %d 条＝%s；\"SysMessage.cpp\"@0x6f964a2c＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_s else "MISMATCH"))
    w("  FUN_6f04f870 门→{FUN_6f04f7a0(0)→FUN_6f04f840→FUN_6f18cb00}→"
      "#403 free(buf,\"SysMessage.cpp\",0x94,0) 17 站＝%s" % ("OK" if all(ok) else "MISMATCH"))
    w("  census E8 {6f0944cf,6f1861f8,6f186b69}＋E9 {6f33a6e6}＝四容器"
      "（e0279 L661 callers 站级拆分）＝%s" % ("OK" if ok_c else "MISMATCH"))


def run_s3(img):
    w("== S3 FUN_6f186a90 E 段＝FUN_6f18cab0 环前单站＋容器内 census ==")
    lo, hi = 0x6F186A90, 0x6F186CD8
    c18, d18 = e89_census(img, 0x6F18CAB0, lo, hi)
    c13, d13 = e89_census(img, 0x6F133580, lo, hi)
    c10, d10 = e89_census(img, 0x6F130A10, lo, hi)
    c12, d12 = e89_census(img, 0x6F12FA70, lo, hi)
    ok_c = (c18 == [0x6F186B69] and not d18 and c13 == [0x6F186BAD, 0x6F186C14]
            and not d13 and c10 == [0x6F186BD8, 0x6F186C27] and not d10
            and c12 == [0x6F186BC6] and not d12)
    check("s3:census", ok_c, "%s %s %s %s" % (
        [hex(x) for x in c18], [hex(x) for x in c13], [hex(x) for x in c10],
        [hex(x) for x in c12]))
    ok_vt = struct.unpack_from("<I", img.data, img.off(0x6F964840))[0] == 0x6F181DC0
    check("s3:cmstatus_vt", ok_vt, "[0x6f964840]")
    ok = []
    ok.append(raw_eq(img, 0x6F186A95, b"\x68\xb0\xb9\x8b\x6f"))
    ok.append(pin(img, 0x6F186B14, "mov dword ptr [ebp - 0x20], 0x6f964840"))
    ok.append(pin(img, 0x6F186B5E, "call 0x6f12a3c0"))
    ok.append(pin(img, 0x6F186B63, "lea ecx, [ebp - 0x20]"))
    ok.append(pin(img, 0x6F186B66, "mov dword ptr [ebx + 0x20], eax"))
    ok.append(raw_eq(img, 0x6F186B69, b"\xe8\x42\x5f\x00\x00"))
    ok.append(pin(img, 0x6F186B6E, "mov ecx, dword ptr [ebx + 0x20]"))
    ok.append(pin(img, 0x6F186B71, "test ecx, ecx"))
    ok.append(pin(img, 0x6F186B73, "je 0x6f186cb5"))
    w("  SEH handler 0x6f8bb9b0＋栈块 vt 0x6f964840@[ebp-0x20]（首槽 6f181dc0）＋"
      "FUN_6f12a3c0→[ebx+0x20] 渲染对象→lea ecx,[ebp-0x20]→call FUN_6f18cab0"
      "@b69→渲染对象空门 je cb5 9 站＝%s" % ("OK" if all(ok) else "MISMATCH"))
    w("  容器内 census＝18cab0 E8 {b69}／133580 E8 {bad,c14}／130a10 E8 {bd8,c27}／"
      "12fa70 E8 {bc6}·E9 全零＝%s→**FUN_6f18cab0＝环前单站·非环成员**" % (
          "OK" if ok_c else "MISMATCH"))


def run_s4(img):
    w("== S4 记录基实例枚举环逐站（候选②③④站级）==")
    ok = []
    for va, want in (
            (0x6F186B79, "mov dword ptr [ebp + 0x14], 0"),
            (0x6F186B80, "mov dword ptr [ebp - 0x34], 0"),
            (0x6F186B87, "mov dword ptr [ebp - 0x30], 0"),
            (0x6F186B8E, "mov dword ptr [ebp - 0x2c], 0"),
            (0x6F186B95, "mov dword ptr [ebp - 0x28], 0"),
            (0x6F186B9C, "mov dword ptr [ebp - 0x24], 0"),
            (0x6F186BA3, "lea eax, [ebp - 0x34]"),
            (0x6F186BA6, "mov byte ptr [ebp - 4], 1"),
            (0x6F186BAA, "push eax"),
            (0x6F186BAB, "xor edx, edx"),
            (0x6F186BAD, "call 0x6f133580"),
            (0x6F186BB2, "test eax, eax"),
            (0x6F186BB4, "je 0x6f186c20"),
            (0x6F186BB6, "mov esi, dword ptr [ebp - 0x30]"),
            (0x6F186BB9, "mov edi, dword ptr [ebp - 0x2c]"),
            (0x6F186BBC, "test esi, esi"),
            (0x6F186BBE, "je 0x6f186bd1"),
            (0x6F186BC0, "mov ecx, dword ptr [edi]"),
            (0x6F186BC2, "xor edx, edx"),
            (0x6F186BC4, "push 0"),
            (0x6F186BC6, "call 0x6f12fa70"),
            (0x6F186BCB, "lea edi, [edi + 4]"),
            (0x6F186BCE, "dec esi"),
            (0x6F186BCF, "jne 0x6f186bc0"),
            (0x6F186BD1, "lea ecx, [ebp - 0x34]"),
            (0x6F186BD4, "mov byte ptr [ebp - 4], 0"),
            (0x6F186BD8, "call 0x6f130a10"),
            (0x6F186BDD, "mov eax, dword ptr [ebp + 0x14]"),
            (0x6F186BE0, "inc eax"),
            (0x6F186BE8, "mov dword ptr [ebp + 0x14], eax"),
            (0x6F186C07, "lea ecx, [ebp - 0x34]"),
            (0x6F186C0A, "mov byte ptr [ebp - 4], 1"),
            (0x6F186C0E, "push ecx"),
            (0x6F186C0F, "mov ecx, dword ptr [ebx + 0x20]"),
            (0x6F186C12, "mov edx, eax"),
            (0x6F186C14, "call 0x6f133580"),
            (0x6F186C19, "test eax, eax"),
            (0x6F186C1B, "jne 0x6f186bb6"),
            (0x6F186C1D, "mov edi, dword ptr [ebp - 0x10]"),
            (0x6F186C20, "lea ecx, [ebp - 0x34]"),
            (0x6F186C23, "mov byte ptr [ebp - 4], 0"),
            (0x6F186C27, "call 0x6f130a10")):
        ok.append(pin(img, va, want))
    w("  42 站＝序号 [ebp+0x14] 清零→出参组五 dword 清零→FUN_6f133580(渲染对象,"
      "edx=0,栈=&[ebp-0x34])→环 esi=[ebp-0x30] 计数·edi=[ebp-0x2c] 项指针→"
      "逐项 mov ecx,[edi]; xor edx,edx; push 0; call FUN_6f12fa70→lea edi,[edi+4]"
      "→FUN_6f130a10(&出参组)→序号++→FUN_6f133580(edx=序号)→jne 回环／"
      "je 出口 FUN_6f130a10＝%s" % ("OK" if all(ok) else "MISMATCH"))


def run_s5(img):
    w("== S5 FUN_6f133580 记录基实例表枚举门＋FUN_6f132530 出参组写方（候选②）==")
    end, cnt = body_end(img, 0x6F133580)
    ok_body = end == 0x6F1335E1 and cnt == 38
    check("s5:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    e8, e9 = e89_census(img, 0x6F133580)
    ok_c = e8 == [0x6F186BAD, 0x6F186C14] and not e9
    check("s5:census", ok_c, str([hex(x) for x in e8]))
    ok = []
    for va, want in (
            (0x6F133586, "test byte ptr [esi + 0x94], 0x10"),
            (0x6F13358D, "jne 0x6f133596"),
            (0x6F13358F, "xor eax, eax"),
            (0x6F133593, "ret 4"),
            (0x6F133596, "mov ecx, dword ptr [esi + 0x9c]"),
            (0x6F13359D, "cmp edx, dword ptr [ecx + 0x4c]"),
            (0x6F1335A0, "jae 0x6f1335d9"),
            (0x6F1335A2, "mov eax, dword ptr [ecx + 0x50]"),
            (0x6F1335A5, "mov edi, dword ptr [eax + edx*4]"),
            (0x6F1335AA, "cmp edi, -1"),
            (0x6F1335AD, "setne al"),
            (0x6F1335B2, "je 0x6f1335d9"),
            (0x6F1335B4, "mov eax, dword ptr [ecx + 0x44]"),
            (0x6F1335B7, "lea ecx, [edi + edi*2]"),
            (0x6F1335BA, "push dword ptr [ebp + 8]"),
            (0x6F1335BD, "lea edx, [eax + edi*8]"),
            (0x6F1335C0, "mov eax, dword ptr [esi + 0xc8]"),
            (0x6F1335C6, "lea ecx, [eax + ecx*4]"),
            (0x6F1335C9, "call 0x6f132530"),
            (0x6F1335CF, "mov eax, 1"),
            (0x6F1335D6, "ret 4"),
            (0x6F1335DA, "xor eax, eax"),
            (0x6F1335DE, "ret 4")):
        ok.append(pin(img, va, want))
    ok2 = []
    for va, want in (
            (0x6F132535, "mov ebx, dword ptr [ecx + 8]"),
            (0x6F13253E, "mov edi, dword ptr [ebp + 8]"),
            (0x6F132554, "cmp esi, dword ptr [edi]"),
            (0x6F132581, "mov dword ptr [edi + 0xc], 0x40"),
            (0x6F13259E, "call 0x6f135220"),
            (0x6F1325A6, "mov eax, dword ptr [edi + 8]"),
            (0x6F1325AC, "lea eax, [ecx + 1]"),
            (0x6F1325AF, "mov dword ptr [edi + 4], eax"),
            (0x6F1325B5, "call 0x6f04f200"),
            (0x6F1325BA, "mov dword ptr [esi], eax"),
            (0x6F1325CE, "call 0x6f04f200"),
            (0x6F1325D3, "mov dword ptr [edi + 0x10], eax"),
            (0x6F1325DB, "ret 4")):
        ok2.append(pin(img, va, want))
    w("  FUN_6f133580 [0x6f133580,0x6f1335e1) %d 条 ret 4＝%s；门式 23 站＝%s：" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if all(ok) else "MISMATCH"))
    w("  [+0x94]&0x10 门→[+0x9c] 记录基 {edx<+0x4c 计数／[+0x50][edx*4]≠-1 索引／"
      "+0x44 记录带基 idx*8}＋[+0xc8] 实例表 idx*0xc→FUN_6f132530→1；census E8 "
      "{bad,c14}＝%s→**非相机域（e0297 L393 自勘 join）**" % ("OK" if ok_c else "MISMATCH"))
    w("  FUN_6f132530 出参组写方 13 站＝%s：[+0] 容量比较／[+4] 计数 +1／[+8] 数组基／"
      "[+0xc] granularity 0x40／[+0x10] 尾槽 FUN_6f04f200（HMODEL 句柄化）"
      "＝出参组五 dword 角色 join" % ("OK" if all(ok2) else "MISMATCH"))


def run_s6(img):
    w("== S6 FUN_6f130a10＝HMODEL_ 释放环＋EH funclet（候选④）==")
    end, cnt = body_end(img, 0x6F130A10)
    ok_body = end == 0x6F130A91 and cnt == 49
    check("s6:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    ok_t = img.cstr(0x6FB7D094, 20) == ".PAUHMODEL__@@"
    check("s6:tag", ok_t, "0x6fb7d094")
    e8, e9 = e89_census(img, 0x6F130A10)
    ok_c = (e8 == [0x6F1333C4, 0x6F186BD8, 0x6F186C27]
            and e9 == [0x6F8B9773, 0x6F8BB9AB])
    check("s6:census", ok_c, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    ok = []
    for va, want in (
            (0x6F130A3B, "mov esi, dword ptr [ebx + 4]"),
            (0x6F130A3E, "mov edi, dword ptr [ebx + 8]"),
            (0x6F130A50, "mov ecx, dword ptr [edi]"),
            (0x6F130A52, "call 0x6f04f1a0"),
            (0x6F130A57, "lea edi, [edi + 4]"),
            (0x6F130A5D, "mov ecx, dword ptr [ebx + 0x10]"),
            (0x6F130A64, "call 0x6f04f1a0"),
            (0x6F130A70, "push 0"),
            (0x6F130A72, "push -2"),
            (0x6F130A74, "push 0x6fb7d094"),
            (0x6F130A7A, "call 0x6f1205ce"),
            (0x6F130A90, "ret"),
            (0x6F04F1A0, "call 0x6f04f1e0"),
            (0x6F04F1A5, "dec dword ptr [eax + 4]"),
            (0x6F04F1AE, "jmp dword ptr [edx + 4]"),
            (0x6F8BB9A8, "lea ecx, [ebp - 0x34]"),
            (0x6F8BB9AB, "jmp 0x6f130a10")):
        ok.append(pin(img, va, want))
    w("  FUN_6f130a10 [0x6f130a10,0x6f130a91) %d 条＝%s；tag \".PAUHMODEL__@@\""
      "@0x6fb7d094（.data raw 内）＝%s；体 12 站＋FUN_6f04f1a0 Release 惯用法 3 站"
      "＋EH funclet 0x6f8bb9a8 2 站＝%s" % (
          cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_t else "MISMATCH",
          "OK" if all(ok) else "MISMATCH"))
    w("  ＝[+4] 计数环逐项 FUN_6f04f1a0([项])＋[+0x10] 槽同释＋#403 free([+8] 数组,"
      " tag, -2, 0)；census E8 {1333c4,bd8,c27}＋E9 {8b9773,8bb9ab}＝%s"
      "→**「收尾」＝出参组释放环两站（每轮环后 bd8／返 0 出口 c27）**" % (
          "OK" if ok_c else "MISMATCH"))


def run_s7(img):
    w("== S7 FUN_6f12fa70＝模型置序入口（候选③·edx 穿透作序号）==")
    ok = []
    for va, want in (
            (0x6F12FA73, "mov ecx, dword ptr [ecx + 0x98]"),
            (0x6F12FA79, "test ecx, ecx"),
            (0x6F12FA7B, "jne 0x6f12fa8a"),
            (0x6F12FA7D, "push 3"),
            (0x6F12FA7F, "call 0x6f120622"),
            (0x6F12FA84, "xor eax, eax"),
            (0x6F12FA87, "ret 4"),
            (0x6F12FA8A, "push dword ptr [ebp + 8]"),
            (0x6F12FA8D, "call 0x6f77a4a0"),
            (0x6F12FA92, "neg eax"),
            (0x6F12FA94, "sbb eax, eax"),
            (0x6F12FA96, "neg eax"),
            (0x6F12FA99, "ret 4"),
            (0x6F77A4A7, "cmp edx, dword ptr [esi + 0xc]")):
        ok.append(pin(img, va, want))
    e8, e9 = e89_census(img, 0x6F12FA70)
    ok_c = (len(e8) == 15 and e8[0] == 0x6F183B3F and 0x6F186BC6 in e8 and not e9)
    check("s7:census", ok_c, "E8 %d 站首 %s" % (len(e8), hex(e8[0]) if e8 else None))
    w("  FUN_6f12fa70 13 站＋FUN_6f77a4a0 edx 门 1 站＝%s：[+0x98] 渲染对象门→零支"
      " FUN_6f120622(3) 返 0／非零支 push [ebp+8]→FUN_6f77a4a0(ecx=渲染对象, edx"
      "=调用方 edx 穿透)→布尔·ret 4 单栈参" % ("OK" if all(ok) else "MISMATCH"))
    w("  census E8 15 站（首站 0x6f183b3f·含环站 0x6f186bc6）E9 零＝%s"
      "→**环逐项＝FUN_6f12fa70(模型项, edx=0, 栈=0)＝模型序列置 0（e0304 L274/"
      "e0332 L126 join）×出参组计数·非相机数**" % ("OK" if ok_c else "MISMATCH"))


def run_s8(img):
    w("== S8 收窄钉＝e0297 L206 其余链读维持（不在勘误范围）==")
    ok = []
    for va, want in (
            (0x6F186ABF, "test dword ptr [ebx + 0x28], 0x400000"),
            (0x6F186AD6, "call 0x6f12f940"),
            (0x6F186AEB, "call 0x6f183290"),
            (0x6F186C2F, "mov edx, 0x6f183970"),
            (0x6F186C35, "call 0x6f12fa50"),
            (0x6F186C42, "call 0x6f1a2e60"),
            (0x6F186C50, "call 0x6f1a2060"),
            (0x6F186C5C, "mov dword ptr [ebx + 0x30], esi")):
        ok.append(pin(img, va, want))
    w("  flags&0x400000 态步进 FUN_6f12f940／FUN_6f183290／[ebx+0x20]=渲染对象"
      "（S3）／FUN_6f12fa50(edx=0x6f183970)／FUN_6f1a2e60／FUN_6f1a2060 旧释放／"
      "[ebx+0x30]=esi 8 站＝%s→**L206 余链读维持·勘误范围收窄到括注一句**" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s9():
    w("== S9 档 blob 钉（基点 %s·候选原文逐字＋既有定名行）==" % BASE[:8])
    e297 = blob("docs/evidence/e0297.md")
    e279 = blob("docs/evidence/e0279.md")
    e281 = blob("docs/evidence/e0281.md")
    e304 = blob("docs/evidence/e0304.md")
    e332 = blob("docs/evidence/e0332.md")
    doc_pin("s9:e0297_l206_clause", e297,
            "→FUN_6f18cab0+FUN_6f133580 相机枚举环（FUN_6f12fa70(0)×相机数"
            "+FUN_6f130a10 收尾）→", 206)
    doc_pin("s9:e0297_l206_half", e297,
            "（体半读，下一向量=FUN_6f186a90 后段逐句", 206)
    doc_pin("s9:e0297_l242", e297, "FUN_6f133580（相机枚举门，本刀）", 242)
    doc_pin("s9:e0297_l243", e297,
            "FUN_6f130a10=HMODEL_ 释放环（+4 计数环+0x10 门+Ordinal_403 错误面）", 243)
    doc_pin("s9:e0297_l393", e297, "`FUN_6f133580`/`FUN_6f132530` 不属相机域", 393)
    doc_pin("s9:e0297_l233", e297, "**FUN_6f186a90 后段逐句（job-1f94 在库复读", 233)
    doc_pin("s9:e0279_l661", e279, "SysMessage.cpp 消息派发体", 661)
    doc_pin("s9:e0279_l661_callers", e279,
            "callers={0x6f0943d0,0x6f186170,0x6f186a90,0x6f33a6d0}", 661)
    doc_pin("s9:e0281_l355", e281, "勘误候选一件（登记不翻原文·归 e0297 域窗裁定）", 355)
    doc_pin("s9:e0281_l355_tail", e281, "整体措辞待归属窗收口", 355)
    doc_pin("s9:e0304_l274", e304, "`FUN_6f12fa70(模型,0,0)`", 274)
    doc_pin("s9:e0332_l126", e332, "模型置序入口 `FUN_6f12fa70`", 126)
    doc_pin("s9:e0332_l126_census", e332, "E8 直调 15 站", 126)
    w("  e0297 L206 候选括注句逐字＋「体半读」＋L242 相机枚举门／L243 HMODEL_ "
      "释放环／L393 不属相机域／L233 后段逐句；e0279 L661 派发体＋callers；"
      "e0281 L355 候选登记＋待收口；e0304 L274／e0332 L126 模型置序定名＝13 钉")


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_r68_ev.py [--write|--check]")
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
    run_s9()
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
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
