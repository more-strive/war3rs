# -*- coding: utf-8 -*-
r"""E-0281 串/表域＝4054/407c 逐站体级＝释放体带＋摘除体＋vt+8 deleting 槽＋微体带＋
表清理孪生闭包＋naked 区全清（音频线轮 74 AUDIO-TAIL74-EV·消费轮 73 沿留①）。
（2026-12-17，纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

定谳三事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL74-EV 节·事实㊼–㊾）：
  ㊼ 释放体带＋vt+8 deleting 槽带＋微体带 [0x6f1a4910,0x6f1a4b30) 全谱 19 体 extents
    全钉＝CB/CL 条目引用计数释放体 4950/4980（13 条·dec [esi+0x18]→摘除→vt+0＝
    轮 72 ㊲「与 T2 2060 同形推断」证实·E8 恰 3＝模型域孪生三站）＋表 teardown
    4910/4930（8 条·容器清理+三零）＋vt+8 deleting 槽 4500/4530（16 条·表清理→
    flag&1→#403 "delete"）＋微体带（掩码 6·三零 3·双零 2·锚空态重装 5·锚重置 7·
    读值 2·摘除+释放 9＝全三通道零运行期入口）；
  ㊽ 摘除体 6980/6a00＝节点双框摘除体（[6980,69f9)/[6a00,6a79) 各 46 条＝{+4,+8}
    桶框对＋{+0xc,+0x10} 表框对 各一标准摘链回挂·零调用零释放；E8 恰 2＝
    {495e∈释放体·4af9∈erase 体}/{498e·4b19}）＋erase 体 4af0/4b10（9 条＝摘除→
    vt+0 节点释放＝RemoveAndRelease 路径）；
  ㊾ 表清理孪生闭包＋naked 区全清＝41d0 真界 [41d0,4260) 47 条 ret@425f（轮 72
    「含 ret 闭于」确认）·4140/41d0 各恰 1 caller＝vt+8 deleting 槽 {4506}/{4536}
    ＝表清理体调用闭包；naked 区 [4294,43a0) extents 全钉（42a0 21／42e0 22／
    4320 22／4360 7／4380 7）＋六段 pad 全 int3＝全区零未解体。

用法：python -I evidence/parsers/probe_audio_tail74_ev.py [--write|--check]
"""
import hashlib
import os
import re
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail74-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "b4f6cb3fce707621b7f4c69d385b43de4afd2250"  # 对账基点（台账末节轮 73）
PREV_SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail73-ev.txt")
PREV_SHA = "35eecfe3d70cd66aac837ba9d8384cd2618b0e629057e5c0a06786d377f490eb"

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


def body_end(img, va, cap=0x1000):
    d = img.data
    o = img.off(va)
    end = va
    cnt = 0
    for i in img.md.disasm(d[o:o + cap], va):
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


def ret_at(img, va, tag):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    ok = bool(got) and got[0].mnemonic.startswith("ret")
    check(tag, ok, "got %s" % (got[0].mnemonic if got else None))
    return ok


def shape(img, va, end):
    d = img.data
    o = img.off(va)
    out = []
    for i in img.md.disasm(d[o:o + (end - va)], va):
        out.append(n("%s %s" % (i.mnemonic, re.sub(r"0x[0-9a-f]+", "#", i.op_str))))
    return out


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


def three_zero(img, target, tag):
    e8, e9 = e89_census(img, target)
    d = img.data
    needle = struct.pack("<I", target)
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
    ok = e8 == [] and e9 == [] and hits == []
    check(tag, ok, "E8 %s E9 %s dword %s" % ([hex(x) for x in e8],
                                             [hex(x) for x in e9],
                                             [hex(x) for x in hits]))
    return ok


def pad_cc(img, lo, hi, tag):
    b = img.r(lo, hi - lo)
    ok = set(b) <= {0xCC}
    check(tag, ok, "len %d" % len(b))
    return ok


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
    w("== S1 对账 join＋在档标记（基点 %s blob·基点台账末节＝轮 73）==" % BASE[:8])
    ok_r = summ_sha(PREV_SUMM) == PREV_SHA
    check("s1:prev_summ_sha", ok_r, PREV_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    tra = blob("docs/tracks/tr-audio.md")
    ok281 = e281 is not None and "AUDIO-TAIL73-EV".encode() in e281
    okled = led is not None and "### 轮 73：AUDIO-TAIL73-EV".encode("utf-8") in led
    oktra = tra is not None and "AUDIO-TAIL73-EV".encode() in tra
    check("s1:e0281_blob", ok281, "AUDIO-TAIL73-EV 节在档")
    check("s1:ledger_blob", okled, "台账末节轮 73 在档")
    check("s1:tr_audio_blob", oktra, "前沿行轮 73 在档")
    w("  轮 73 摘要 sha join＝%s；e0281 AUDIO-TAIL73-EV 节／台账轮 73／tr-audio 前沿行"
      " blob 标记＝%s/%s/%s"
      % ("OK" if ok_r else "MISMATCH", "OK" if ok281 else "MISMATCH",
         "OK" if okled else "MISMATCH", "OK" if oktra else "MISMATCH"))


# ---------------------------------------------------------------- S2 释放体带
E8_REL_CB = [0x6F181255, 0x6F18461A, 0x6F18463D]
E8_REL_CL = [0x6F181242, 0x6F18483A, 0x6F18485D]
E8_DET_CB = [0x6F1A495E, 0x6F1A4AF9]
E8_DET_CL = [0x6F1A498E, 0x6F1A4B19]


def run_s2(img):
    w("== S2 事实㊼ 释放体带 extents＋转录钉＋census（4910..49a2）==")
    ok = extent(img, 0x6F1A4910, 0x6F1A492E, 8, "s2:ext4910")
    ok &= extent(img, 0x6F1A4930, 0x6F1A494E, 8, "s2:ext4930")
    ok &= extent(img, 0x6F1A4950, 0x6F1A4972, 13, "s2:ext4950")
    ok &= extent(img, 0x6F1A4980, 0x6F1A49A2, 13, "s2:ext4980")
    ok &= pins(img, [
        (0x6F1A4910, "push esi"),
        (0x6F1A4913, "call 0x6f1a3ef0"),
        (0x6F1A4918, "mov dword ptr [esi], 0"),
        (0x6F1A492D, "ret"),
        (0x6F1A4933, "call 0x6f1a3f70"),
        # 释放体 4950（CB 条目引用计数·dec→摘除→vt+0）
        (0x6F1A4950, "push esi"),
        (0x6F1A4953, "dec dword ptr [esi + 0x18]"),
        (0x6F1A4956, "jne 0x6f1a4970"),
        (0x6F1A4959, "mov ecx, 0x6fbe407c"),
        (0x6F1A495E, "call 0x6f1a6980"),
        (0x6F1A4963, "mov eax, dword ptr [0x6fbe407c]"),
        (0x6F1A4968, "mov ecx, 0x6fbe407c"),
        (0x6F1A496E, "call dword ptr [eax]"),
        (0x6F1A4971, "ret"),
        # 释放体 4980（CL twin）
        (0x6F1A4989, "mov ecx, 0x6fbe4054"),
        (0x6F1A498E, "call 0x6f1a6a00"),
        (0x6F1A4993, "mov eax, dword ptr [0x6fbe4054]"),
        (0x6F1A499E, "call dword ptr [eax]"),
    ], "s2:stations")
    ok &= call_eq(img, 0x6F1A4950, E8_REL_CB, [], "s2:rel4950")
    ok &= call_eq(img, 0x6F1A4980, E8_REL_CL, [], "s2:rel4980")
    ok &= pins(img, [
        (0x6F181255, "call 0x6f1a4950"),
        (0x6F18461A, "call 0x6f1a4950"),
        (0x6F18463D, "call 0x6f1a4950"),
        (0x6F181242, "call 0x6f1a4980"),
        (0x6F18483A, "call 0x6f1a4980"),
        (0x6F18485D, "call 0x6f1a4980"),
    ], "s2:rel_callers")
    ok3 = three_zero(img, 0x6F1A4910, "s2:tz4910")
    ok3 &= three_zero(img, 0x6F1A4930, "s2:tz4930")
    w("  释放体带＝4910/4930 表 teardown 8 条（call 3ef0/3f70→{+0,+4,+8} 三零·"
      "三通道零）＝%s；4950/4980 条目引用计数释放体 13 条（dec [esi+0x18] jne 返→"
      "ecx=0x6fbe407c/4054 call 6980/6a00 摘除→eax=[表]·ecx=表·push esi·call "
      "[vt+0]＝轮 72 ㊲「与 T2 2060 同形推断」证实）＝%s；E8 恰 3＝模型域孪生三站 "
      "{6f181255·6f18461a·6f18463d}/{6f181242·6f18483a·6f18485d}＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH",
         "OK" if ok3 else "MISMATCH"))
    return ok and ok3


# ---------------------------------------------------------------- S3 摘除体
def run_s3(img):
    w("== S3 事实㊽ 摘除体 6980/6a00＝节点双框摘除＋erase 体 ==")
    ok = extent(img, 0x6F1A6980, 0x6F1A69F9, 46, "s3:ext6980")
    ok &= extent(img, 0x6F1A6A00, 0x6F1A6A79, 46, "s3:ext6a00")
    ok &= extent(img, 0x6F1A4AF0, 0x6F1A4B0C, 13, "s3:ext4af0")
    ok &= extent(img, 0x6F1A4B10, 0x6F1A4B2C, 13, "s3:ext4b10")
    ok &= pins(img, [
        (0x6F1A6980, "push ebp"),
        (0x6F1A6984, "mov esi, dword ptr [ebp + 8]"),
        (0x6F1A6987, "cmp dword ptr [esi + 8], 0"),
        (0x6F1A698B, "je 0x6f1a69f4"),
        (0x6F1A698E, "mov edi, dword ptr [esi + 4]"),
        (0x6F1A699A, "jg 0x6f1a69a0"),
        (0x6F1A699C, "not ecx"),
        (0x6F1A69A0, "lea eax, [esi + 4]"),
        (0x6F1A69A3, "sub eax, dword ptr [edi + 4]"),
        (0x6F1A69A8, "mov dword ptr [ecx], edi"),
        (0x6F1A69B3, "mov dword ptr [esi + 4], 0"),
        (0x6F1A69C1, "lea edx, [esi + 0xc]"),
        (0x6F1A69DD, "mov dword ptr [ecx], esi"),
        (0x6F1A69E7, "mov dword ptr [edx], 0"),
        (0x6F1A69F6, "ret 4"),
        # erase 体 4af0/4b10（摘除→vt+0 节点释放）
        (0x6F1A4AF4, "push dword ptr [ebp + 8]"),
        (0x6F1A4AF7, "mov edi, ecx"),
        (0x6F1A4AF9, "call 0x6f1a6980"),
        (0x6F1A4AFE, "mov eax, dword ptr [edi]"),
        (0x6F1A4B05, "call dword ptr [eax]"),
        (0x6F1A4B19, "call 0x6f1a6a00"),
    ], "s3:stations")
    ok &= call_eq(img, 0x6F1A6980, E8_DET_CB, [], "s3:det6980")
    ok &= call_eq(img, 0x6F1A6A00, E8_DET_CL, [], "s3:det6a00")
    ok3 = three_zero(img, 0x6F1A4AF0, "s3:tz4af0")
    ok3 &= three_zero(img, 0x6F1A4B10, "s3:tz4b10")
    w("  摘除体＝6980/6a00 各 46 条＝节点双框摘除（[ebp+8]=node·{+4,+8} 桶框对＋"
      "{+0xc,+0x10} 表框对 各一标准摘链回挂〔owner-link 正=绝对/≤0=~解码〕·"
      "零调用零释放）＝%s；E8 恰 2＝{495e∈释放体·4af9∈erase}/{498e·4b19}＝%s；"
      "erase 体 4af0/4b10 13 条（push node·edi=表·摘除→[表]vt·ecx=表·push node·"
      "call [vt+0]＝5530/5560＝RemoveAndRelease 路径·三通道零）＝%s"
      % ("OK" if ok else "MISMATCH",
         "OK" if call_eq_ok("s3:det6980") and call_eq_ok("s3:det6a00") else "…",
         "OK" if ok3 else "MISMATCH"))
    return ok and ok3


def call_eq_ok(tag):
    for c in CHECKS:
        if c[0] == tag:
            return c[1]
    return False


# ---------------------------------------------------------------- S4 vt+8＋表清理闭包
def run_s4(img):
    w("== S4 事实㊾ vt+8 deleting 槽＋表清理孪生闭包＋naked 区全清 ==")
    ok = extent(img, 0x6F1A4500, 0x6F1A452B, 18, "s4:ext4500")
    ok &= extent(img, 0x6F1A4530, 0x6F1A455B, 18, "s4:ext4530")
    ok &= pins(img, [
        (0x6F1A4500, "push ebp"),
        (0x6F1A4506, "call 0x6f1a4140"),
        (0x6F1A450B, "test byte ptr [ebp + 8], 1"),
        (0x6F1A4517, "push -1"),
        (0x6F1A4519, "push 0x6f950b70"),
        (0x6F1A451F, "call 0x6f1205ce"),
        (0x6F1A4528, "ret 4"),
        (0x6F1A4536, "call 0x6f1a41d0"),
    ], "s4:stations")
    ok &= call_eq(img, 0x6F1A4140, [0x6F1A4506], [], "s4:c4140")
    ok &= call_eq(img, 0x6F1A41D0, [0x6F1A4536], [], "s4:c41d0")
    # 41d0 真界＝ret@425f·47 条·助记形≡4140
    ok_r = ret_at(img, 0x6F1A425F, "s4:41d0_ret")
    ok_r &= extent(img, 0x6F1A4260, 0x6F1A4294, 21, "s4:ext4260")
    ok_r &= extent(img, 0x6F1A42A0, 0x6F1A42D4, 21, "s4:ext42a0")
    ok_r &= extent(img, 0x6F1A42E0, 0x6F1A431D, 22, "s4:ext42e0")
    ok_r &= extent(img, 0x6F1A4320, 0x6F1A435D, 22, "s4:ext4320")
    # 4360/4380 体尾＝E9 jmp 非 ret：body_end 扫过 pad＝扫描器局限；界钉改
    # jmp 终界＋pad int3 双钉
    ok_r &= pins(img, [
        (0x6F1A4360, "push esi"),
        (0x6F1A436E, "jmp 0x6f1a4020"),
        (0x6F1A4373, "int3"),
        (0x6F1A4380, "push esi"),
        (0x6F1A438E, "jmp 0x6f1a40b0"),
        (0x6F1A4393, "int3"),
    ], "s4:naked_tails")
    s41 = shape(img, 0x6F1A4140, 0x6F1A41D0)
    s41d = shape(img, 0x6F1A41D0, 0x6F1A4260)
    ok_s = s41 == s41d and len(s41d) == 47
    check("s4:41d0_twin_shape", ok_s, "助记形 %s 47 条" % len(s41d))
    ok_p = all([pad_cc(img, 0x6F1A4294, 0x6F1A42A0, "s4:pad1"),
                pad_cc(img, 0x6F1A42D4, 0x6F1A42E0, "s4:pad2"),
                pad_cc(img, 0x6F1A431D, 0x6F1A4320, "s4:pad3"),
                pad_cc(img, 0x6F1A435D, 0x6F1A4360, "s4:pad4"),
                pad_cc(img, 0x6F1A4373, 0x6F1A4380, "s4:pad5"),
                pad_cc(img, 0x6F1A4393, 0x6F1A43A0, "s4:pad6")])
    w("  vt+8 deleting 槽＝4500/4530 各 18 条（表清理→flag&1→#403 self \"delete\" "
      "−1→ret 4 返 self）＝%s；表清理闭包＝4140 E8 恰 1 {4506}／41d0 E8 恰 1 {4536}"
      "＝%s；41d0 真界 [41d0,4260) ret@425f 47 条·助记形≡4140（轮 72「含 ret 闭于"
      " [41d0,4260)」确认）＝%s；naked 区 [4294,43a0) extents 全钉＋六段 pad 全 int3"
      "＝全区零未解体＝%s"
      % ("OK" if ok else "MISMATCH",
         "OK" if call_eq_ok("s4:c4140") and call_eq_ok("s4:c41d0") else "…",
         "OK" if ok_r and ok_s else "MISMATCH", "OK" if ok_p else "MISMATCH"))
    return ok and ok_r and ok_s and ok_p


# ---------------------------------------------------------------- S5 微体带
MICRO = [(0x6F1A49B0, 0x6F1A49BD, 6), (0x6F1A49C0, 0x6F1A49CD, 6),
         (0x6F1A49D0, 0x6F1A49E5, 4), (0x6F1A49F0, 0x6F1A4A05, 4),
         (0x6F1A4A10, 0x6F1A4A25, 4), (0x6F1A4A30, 0x6F1A4A3E, 3),
         (0x6F1A4A40, 0x6F1A4A4E, 3), (0x6F1A4A50, 0x6F1A4A61, 6),
         (0x6F1A4A70, 0x6F1A4A81, 6), (0x6F1A4A90, 0x6F1A4AA8, 11),
         (0x6F1A4AB0, 0x6F1A4AC8, 11), (0x6F1A4AD0, 0x6F1A4AD4, 2),
         (0x6F1A4AE0, 0x6F1A4AE4, 2)]


def run_s5(img):
    w("== S5 事实㊼ 微体带 [49b0,4b30) 全谱 extents＋三通道零 ==")
    ok = True
    for va, we, wc in MICRO:
        ok &= extent(img, va, we, wc, "s5:ext%04x" % (va & 0xFFFF))
    ok_t = True
    for va, _we, _wc in MICRO:
        ok_t &= three_zero(img, va, "s5:tz%04x" % (va & 0xFFFF))
    ok &= pins(img, [
        (0x6F1A49B3, "mov eax, dword ptr [ecx + 0x24]"),
        (0x6F1A49B6, "and eax, dword ptr [ebp + 8]"),
        (0x6F1A49BA, "ret 4"),
        (0x6F1A4A50, "lea eax, [ecx + 4]"),
        (0x6F1A4A59, "mov dword ptr [eax], eax"),
        (0x6F1A4A5D, "mov dword ptr [ecx + 8], eax"),
        (0x6F1A4A96, "mov eax, dword ptr [eax]"),
        (0x6F1A4A98, "mov dword ptr [ecx], eax"),
        (0x6F1A4AD0, "mov eax, dword ptr [ecx + 4]"),
    ], "s5:stations")
    w("  微体带 13 体 extents 全钉＝掩码体 49b0/49c0（[ecx+0x24]&[ebp+8]·ret 4）／"
      "三零体 49d0·49f0·4a10／双零体 4a30·4a40／锚空态重装体 4a50·4a70（{0,自指,"
      "~自指}）／锚重置体 4a90·4ab0（{[ecx]=[arg1]·自指·~自指}）／+4 读值体 "
      "4ad0·4ae0＝%s；全带三通道零（E8/E9/dword 无入路＝运行期入口）＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_t else "MISMATCH"))
    return ok and ok_t


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_audio_tail74_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1()
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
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
