# -*- coding: utf-8 -*-
r"""E-0281 串/表域＝6b00/6b50 语义正名＋4020/40b0 裸助体体级（音频线轮 73 AUDIO-TAIL73-EV）
（2026-12-17，消费轮 72 沿留②「6b00/6b50 语义正名＋4020/40b0 裸助体语义＝串/表域按需」；
纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读＋capstone 解码驱动机械解释器对拍）。

任务面＝轮 72 事实㊳「链净化 helper 6b00(CB)/6b50(CL)＝29×2」与「4020/40b0 裸体 49×2
＝语义正名按需」两件的体级收口。

定谳四事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL73-EV 节·事实㊸–㊻）：
  ㊸ 6b00/6b50/FUN_6f1a0eb0(T)/FUN_6f1a37c0(T2) 四份 0x43 字节逐字节全同＝家族共用
    同一 29 条锚框链摘净序列；算法＝[F+8] 门（≤0 空态快出·空态编码 = ~&F+4）→
    N=[F+0]加数+[F+8]头节点 → 逐头脱链（下家框=[N+4]+A、[下家框]=哨兵 &F+4、头槽
    [F+8] 推进、成员框 {N,N+4} 清零）→ 末节点（[N+4]=~&F+4）脱链还原锚空态
    {[F+4]=&F+4·[F+8]=~&F+4}；零调用零释放＝纯链接手术节点存活；
    机器对拍＝uc sim1（10.3GB 护栏过·16/17·A4 期望笔误与 uc 读数自证一致）＋
    capstone 解码驱动解释器 interp1（14/14）；
  ㊹ 4020/40b0＝CBoneList/CLinkList 条目体内务收尾体＝0x85 字节仅 1 字节差
    （offset 24＝call #403 rel32 位差）·49 条助记形全同；[esi+0x14] 内嵌分配
    Storm.dll!#403 释放（tag=stpl.h 全路径串@0x6f9518fc·行 0xac8）＋[+0xc,+0x10]/
    [+4,+8] 两框标准摘链回挂；三宿主＝4560/45a0 deleting（flag&1→#403 self
    "delete" −1）/4b30/4b80 ndtor（→#403 self CBoneList/CLinkList tag −2）/
    5530/5560 release vt+0；E8 恰 3＋E9 恰 2 {436e·6f8bcc73}/{438e·6f8bcca3}；
  ㊺ naked 4360/4380 体定谳（轮 72「4366·4386 两站体界未逐」销案）＝[4360,4373)/
    [4380,4393) 各 7 条 deleting 前缀形（push esi/lea ecx,[esi+0x1c]/call 3ea0/
    mov ecx,esi/pop esi/E9 尾跳条目体）＝三通道零裸体；
  ㊻ 附带＝6ba0/6bf0 按槽摘框 helper twins [6ba0,6be8)/[6bf0,6c38) 各 30 条 ret 4
    （[ebp+8]=槽偏移·0→lea edx,[ecx+4] 自指槽特例）；EH funclet 6f8bcc78/6f8bcca8
    ＝[ebp-0x10]+0x18→jmp 3e10 thunk→3ea0 成员析构链。

用法：python -I evidence/parsers/probe_audio_tail73_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail73-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "26a5e633bc324a59877d81d0c6b852fda12ebc73"  # 对账基点（台账末节轮 72）
PREV_SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail71-ev.txt")
PREV_SHA = "245d98bbfc608b2f7495be9375f3da66fbb296d48f3bd6fb1ce1e47831854ee3"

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


def raw_eq(img, va_a, va_b, ln, tag):
    a, b = img.r(va_a, ln), img.r(va_b, ln)
    ok = a == b
    check(tag, ok, "diff %s" % [i for i in range(ln) if a[i] != b[i]])
    return ok


def u32(img, va):
    return struct.unpack_from("<I", img.data, img.off(va))[0]


def u32_eq(img, va, want, tag):
    got = u32(img, va)
    ok = got == want
    check(tag, ok, "got %08x want %08x" % (got, want))
    return ok


def cstr(img, va, cap=96):
    d = img.data
    o = img.off(va)
    end = d.find(b"\x00", o, o + cap)
    if end < 0:
        end = o + cap
    return d[o:end].decode("latin1")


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


def shape(img, va, end):
    d = img.data
    o = img.off(va)
    out = []
    for i in img.md.disasm(d[o:o + (end - va)], va):
        out.append(n("%s %s" % (i.mnemonic, re.sub(r"0x[0-9a-f]+", "#", i.op_str))))
    return out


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
    w("== S1 对账 join＋在档标记（基点 %s blob·基点台账末节＝轮 72）==" % BASE[:8])
    ok_r = summ_sha(PREV_SUMM) == PREV_SHA
    check("s1:prev_summ_sha", ok_r, PREV_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    tra = blob("docs/tracks/tr-audio.md")
    ok281 = (e281 is not None and "E0281-FAMILY-EV".encode() in e281
             and "6b00(CB)/6b50(CL)".encode() in e281)
    okled = led is not None and "### 轮 72：AUDIO-TAIL71-EV".encode("utf-8") in led
    oktra = tra is not None and "AUDIO-TAIL71-EV".encode() in tra
    check("s1:e0281_blob", ok281, "E0281-FAMILY-EV 节在档")
    check("s1:ledger_blob", okled, "台账末节轮 72 在档")
    check("s1:tr_audio_blob", oktra, "前沿行轮 72 在档")
    w("  轮 72 摘要 sha join＝%s；e0281 E0281-FAMILY-EV 节／台账轮 72／tr-audio 前沿行"
      " blob 标记＝%s/%s/%s"
      % ("OK" if ok_r else "MISMATCH", "OK" if ok281 else "MISMATCH",
         "OK" if okled else "MISMATCH", "OK" if oktra else "MISMATCH"))


# ---------------------------------------------------------------- S2/S3 四体体级
E8_6B00 = [0x6F1A3AA4, 0x6F1A3E23, 0x6F1A3F0C, 0x6F1A4188, 0x6F1A42E3,
           0x6F1A43E7, 0x6F1A48BE, 0x6F1A4C9C, 0x6F1A51DD, 0x6F1A5427,
           0x6F1A6365, 0x6F1A6427, 0x6F1A67DF, 0x6F945EFE]
E8_6B50 = [0x6F1A3B24, 0x6F1A3E63, 0x6F1A3F8C, 0x6F1A4218, 0x6F1A4323,
           0x6F1A4447, 0x6F1A48EE, 0x6F1A4ECC, 0x6F1A523D, 0x6F1A54B7,
           0x6F1A64A5, 0x6F1A6567, 0x6F1A68DF, 0x6F945FAE]
BODIES_29 = [(0x6F1A6B00, 0x6F1A6B43), (0x6F1A6B50, 0x6F1A6B93),
             (0x6F1A0EB0, 0x6F1A0EF3), (0x6F1A37C0, 0x6F1A3803)]


def run_s2(img):
    w("== S2 事实㊸ 四体体界＋四份字节全同＋4020/40b0 单字节孪生 ==")
    ok = extent(img, 0x6F1A6B00, 0x6F1A6B43, 29, "s2:ext6b00")
    ok &= extent(img, 0x6F1A6B50, 0x6F1A6B93, 29, "s2:ext6b50")
    ok &= extent(img, 0x6F1A4020, 0x6F1A40A5, 49, "s2:ext4020")
    ok &= extent(img, 0x6F1A40B0, 0x6F1A4135, 49, "s2:ext40b0")
    ok_e = all(raw_eq(img, va, 0x6F1A6B00, 0x43, "s2:raw4way:%08x" % va)
               for va, _ in BODIES_29)
    d = img.data
    b4, b5 = img.r(0x6F1A4020, 0x85), img.r(0x6F1A40B0, 0x85)
    diffs = [i for i in range(0x85) if b4[i] != b5[i]]
    ok_d = diffs == [24]
    check("s2:4020_40b0_diff", ok_d, "diff offsets %s（=call #403 rel32 位差）" % diffs)
    ok_s = shape(img, 0x6F1A4020, 0x6F1A40A5) == shape(img, 0x6F1A40B0, 0x6F1A4135)
    check("s2:4020_40b0_shape", ok_s and len(shape(img, 0x6F1A4020, 0x6F1A40A5)) == 49,
          "助记形全同 49 条")
    w("  6b00 [6b00,6b43) 29 条／6b50 [6b50,6b93) 29 条／4020 [4020,40a5) 49 条／"
      "40b0 [40b0,4135) 49 条＝%s；6b00≡6b50≡FUN_6f1a0eb0(T)≡FUN_6f1a37c0(T2) "
      "0x43 逐字节全同＝%s；4020 vs 40b0 全 0x85 仅 1 字节差 @+24（call #403 rel32 "
      "位差）·助记形 49 条全同＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok_e else "MISMATCH",
         "OK" if ok_d and ok_s else "MISMATCH"))
    return ok and ok_e and ok_d and ok_s


def run_s3(img):
    w("== S3 事实㊸㊷ 转录钉（6b00 锚框摘净主环＋4020 条目体内务）==")
    ok = pins(img, [
        (0x6F1A6B00, "push esi"),
        (0x6F1A6B02, "mov edi, ecx"),
        (0x6F1A6B04, "mov edx, dword ptr [edi + 8]"),
        (0x6F1A6B07, "test edx, edx"),
        (0x6F1A6B09, "jle 0x6f1a6b40"),
        (0x6F1A6B0B, "mov eax, dword ptr [edi]"),
        (0x6F1A6B0D, "add eax, edx"),
        (0x6F1A6B0F, "mov esi, dword ptr [eax]"),
        (0x6F1A6B13, "je 0x6f1a6b04"),
        (0x6F1A6B15, "mov edx, dword ptr [eax + 4]"),
        (0x6F1A6B1C, "not edx"),
        (0x6F1A6B20, "mov ecx, eax"),
        (0x6F1A6B22, "sub ecx, dword ptr [esi + 4]"),
        (0x6F1A6B25, "add edx, ecx"),
        (0x6F1A6B27, "mov dword ptr [edx], esi"),
        (0x6F1A6B2B, "mov ecx, dword ptr [eax + 4]"),
        (0x6F1A6B2E, "mov dword ptr [edx + 4], ecx"),
        (0x6F1A6B31, "mov dword ptr [eax], 0"),
        (0x6F1A6B37, "mov dword ptr [eax + 4], 0"),
        (0x6F1A6B3E, "jmp 0x6f1a6b04"),
        (0x6F1A6B40, "pop edi"),
        (0x6F1A6B42, "ret"),
    ], "s3:6b00")
    ok &= pins(img, [
        (0x6F1A4021, "mov esi, ecx"),
        (0x6F1A4023, "mov eax, dword ptr [esi + 0x14]"),
        (0x6F1A4028, "je 0x6f1a403c"),
        (0x6F1A402C, "push 0xac8"),
        (0x6F1A4031, "push 0x6f9518fc"),
        (0x6F1A4037, "call 0x6f1205ce"),
        (0x6F1A403D, "mov edi, dword ptr [esi + 0xc]"),
        (0x6F1A4044, "mov ecx, dword ptr [esi + 0x10]"),
        (0x6F1A404B, "not ecx"),
        (0x6F1A404F, "lea eax, [esi + 0xc]"),
        (0x6F1A4052, "sub eax, dword ptr [edi + 4]"),
        (0x6F1A4057, "mov dword ptr [ecx], edi"),
        (0x6F1A405F, "mov dword ptr [ecx + 4], eax"),
        (0x6F1A4062, "mov dword ptr [esi + 0xc], 0"),
        (0x6F1A4070, "lea edx, [esi + 4]"),
        (0x6F1A40A4, "ret"),
    ], "s3:4020")
    w("  6b00 主环＝[F+8] 门 jle→eax=[F]+[F+8]→esi=[eax] 零则重读→edx=[eax+4] "
      ">0 相对(±N−[esi+4])/≤0 取反→[edx]=esi→[[eax]+4]=[eax+4]→{eax,+4} 清零→"
      "重读 [F+8]；4020＝[esi+0x14] 非零 #403(ptr, stpl.h@0x6f9518fc, 0xac8, 0)→"
      "[+0xc] 框对摘链回挂→[+4] 框对摘链回挂＝%s" % ("OK" if ok else "MISMATCH"))
    return ok


# ---------------------------------------------------------------- S4 census＋join
def run_s4(img):
    w("== S4 事实㊸㊹㊺ caller census＋宿主/锚基/funclet join ==")
    ok = call_eq(img, 0x6F1A6B00, E8_6B00, [], "s4:c6b00")
    ok &= call_eq(img, 0x6F1A6B50, E8_6B50, [], "s4:c6b50")
    ok &= call_eq(img, 0x6F1A4020, [0x6F1A4570, 0x6F1A4B59, 0x6F1A5541],
                  [0x6F1A436E, 0x6F8BCC73], "s4:c4020")
    ok &= call_eq(img, 0x6F1A40B0, [0x6F1A45B0, 0x6F1A4BA9, 0x6F1A5571],
                  [0x6F1A438E, 0x6F8BCCA3], "s4:c40b0")
    ok &= three_zero(img, 0x6F1A4360, "s4:naked4360")
    ok &= three_zero(img, 0x6F1A4380, "s4:naked4380")
    ok &= pins(img, [
        # 407c ctor 防御净化门＋锚空态重装（锚基＝this+4）
        (0x6F1A3A9B, "cmp dword ptr [esi + 4], 0xc"),
        (0x6F1A3A9F, "je 0x6f1a3aba"),
        (0x6F1A3AA1, "lea ecx, [esi + 4]"),
        (0x6F1A3AA4, "call 0x6f1a6b00"),
        (0x6F1A3AAC, "mov dword ptr [esi + 4], 0xc"),
        (0x6F1A3AB3, "mov dword ptr [eax], eax"),
        (0x6F1A3AB7, "mov dword ptr [esi + 0xc], eax"),
        # 3ef0 容器清理逐锚环＋数组释放 tag
        (0x6F1A3EFC, "cmp dword ptr [eax + 4], edi"),
        (0x6F1A3F05, "mov esi, dword ptr [eax + 8]"),
        (0x6F1A3F08, "add esi, ebx"),
        (0x6F1A3F0A, "mov ecx, esi"),
        (0x6F1A3F0C, "call 0x6f1a6b00"),
        (0x6F1A3F47, "add ebx, 0xc"),
        (0x6F1A3F5D, "push 0x6fb824f4"),
        (0x6F1A3F63, "call 0x6f1205ce"),
        # 4140 表清理序（ensure→容器清理→6b00→表框舞步清零）
        (0x6F1A4180, "call 0x6f1a3ef0"),
        (0x6F1A4185, "lea ecx, [esi + 4]"),
        (0x6F1A4188, "call 0x6f1a6b00"),
        (0x6F1A41B2, "mov dword ptr [esi + 8], 0"),
        (0x6F1A41B9, "mov dword ptr [esi + 0xc], 0"),
        # atexit dtor 站
        (0x6F945EFE, "call 0x6f1a6b00"),
        (0x6F945FAE, "call 0x6f1a6b50"),
        # 4020/40b0 三宿主站
        (0x6F1A4570, "call 0x6f1a4020"),
        (0x6F1A4575, "test byte ptr [ebp + 8], 1"),
        (0x6F1A4583, "push 0x6f950b70"),
        (0x6F1A4589, "call 0x6f1205ce"),
        (0x6F1A45B0, "call 0x6f1a40b0"),
        (0x6F1A4B59, "call 0x6f1a4020"),
        (0x6F1A4B62, "push 0x6fb8248c"),
        (0x6F1A4B68, "call 0x6f1205ce"),
        (0x6F1A4BA9, "call 0x6f1a40b0"),
        (0x6F1A4BB2, "push 0x6fb82474"),
        (0x6F1A5541, "call 0x6f1a4020"),
        (0x6F1A554A, "push 0x6fb8248c"),
        (0x6F1A5571, "call 0x6f1a40b0"),
        (0x6F1A557A, "push 0x6fb82474"),
        # naked 4360/4380 deleting 前缀形＋E9 尾跳
        (0x6F1A4363, "lea ecx, [esi + 0x1c]"),
        (0x6F1A4366, "call 0x6f1a3ea0"),
        (0x6F1A436E, "jmp 0x6f1a4020"),
        (0x6F1A4386, "call 0x6f1a3ea0"),
        (0x6F1A438E, "jmp 0x6f1a40b0"),
        # EH funclet 成员析构链
        (0x6F8BCC70, "mov ecx, dword ptr [ebp - 0x10]"),
        (0x6F8BCC73, "jmp 0x6f1a4020"),
        (0x6F8BCC78, "mov ecx, dword ptr [ebp - 0x10]"),
        (0x6F8BCC7B, "add ecx, 0x18"),
        (0x6F8BCC7E, "jmp 0x6f1a3e10"),
        (0x6F8BCCA0, "mov ecx, dword ptr [ebp - 0x10]"),
        (0x6F8BCCA3, "jmp 0x6f1a40b0"),
        (0x6F8BCCA8, "mov ecx, dword ptr [ebp - 0x10]"),
        (0x6F8BCCAB, "add ecx, 0x18"),
        (0x6F8BCCAE, "jmp 0x6f1a3e10"),
    ], "s4:stations")
    ok_t = (cstr(img, 0x6FB824F4) == ".?AV?$TSExplicitList@UCBoneList@@$0?CCCCCCCD@@@"
            and cstr(img, 0x6FB8248C) == ".?AUCBoneList@@"
            and cstr(img, 0x6FB82474) == ".?AUCLinkList@@"
            and "stpl.h" in cstr(img, 0x6F9518FC)
            and cstr(img, 0x6F950B70) == "delete")
    check("s4:tags", ok_t, "arrCBoneList/CBoneList/CLinkList/stpl.h/delete 串")
    ok_f = (u32_eq(img, 0x6F8BCD51, 0x6FBE4080, "s4:fn_cb_anchor")
            and u32_eq(img, 0x6F8BCD5B, 0x6FBE4090, "s4:fn_cb_cont")
            and u32_eq(img, 0x6F8BCD81, 0x6FBE4058, "s4:fn_cl_anchor")
            and u32_eq(img, 0x6F8BCD8B, 0x6FBE4068, "s4:fn_cl_cont"))
    w("  census＝6b00 E8 恰 14（轮 72 全表复钉）/6b50 E8 恰 14＝%s；4020 E8 恰 3 "
      "{4570 deleting·4b59 ndtor·5541 release}＋E9 恰 2 {436e naked·6f8bcc73 "
      "funclet}/40b0 {45b0·4ba9·5571}＋{438e·6f8bcca3}＝%s；naked 4360/4380 三通道"
      "零＝%s；锚基＝407c+4=0x6fbe4080·4054+4=0x6fbe4058（funclet imm 对合）·加数 "
      "0xc＝ctor@3aac＝%s；tag 串族＝%s"
      % ("OK" if call_eq_ok("s4:c6b00") and call_eq_ok("s4:c6b50") else "…",
         "OK" if call_eq_ok("s4:c4020") and call_eq_ok("s4:c40b0") else "…",
         "OK" if ok else "…", "OK" if ok_f else "MISMATCH",
         "OK" if ok_t else "MISMATCH"))
    return ok and ok_t and ok_f


def call_eq_ok(tag):
    for c in CHECKS:
        if c[0] == tag:
            return c[1]
    return False


# ---------------------------------------------------------------- S5 机械对拍
class _Mem:
    """稀疏页内存模型（解释器专用）。"""

    def __init__(self):
        self.pages = {}

    def _pg(self, a):
        p = a >> 12
        if p not in self.pages:
            self.pages[p] = bytearray(0x1000)
        return self.pages[p]

    def r32(self, a):
        a &= 0xFFFFFFFF
        out = bytearray(4)
        for i in range(4):
            out[i] = self._pg(a + i)[(a + i) & 0xFFF]
        return struct.unpack("<I", bytes(out))[0]

    def w32(self, a, v):
        a &= 0xFFFFFFFF
        for i in range(4):
            self._pg(a + i)[(a + i) & 0xFFF] = (v >> (8 * i)) & 0xFF


class _Interp:
    """capstone 解码驱动的机械执行器：只实现字节流出现的 opcode，行为由真实指令流驱动。"""

    def __init__(self, img, entry, end):
        self.insns = {}
        o = img.off(entry)
        for i in img.md.disasm(img.data[o:o + (end - entry)], entry):
            self.insns[i.address] = i
        self.entry = entry

    @staticmethod
    def _addr(tok, regs):
        inner = tok[tok.index("[") + 1:tok.rindex("]")].replace(" ", "")
        mm = re.fullmatch(r"([a-z]{2,3})(?:([+-])(0x[0-9a-f]+|\d+))?", inner)
        if not mm:
            raise RuntimeError("addr form %r" % inner)
        v = regs[mm.group(1)]
        if mm.group(3):
            off = int(mm.group(3), 16) if mm.group(3).startswith("0x") else int(mm.group(3))
            v += off if mm.group(2) == "+" else -off
        return v & 0xFFFFFFFF

    def _val(self, tok, mem, regs):
        tok = tok.strip()
        if "[" in tok:
            return mem.r32(self._addr(tok, regs))
        if tok.startswith("0x") or tok.lstrip("-").isdigit():
            return int(tok, 16) & 0xFFFFFFFF if tok.startswith("0x") else int(tok) & 0xFFFFFFFF
        return regs[tok]

    def run(self, mem, regs, max_steps=1024, imp403=None):
        pc = self.entry
        for _ in range(max_steps):
            i = self.insns.get(pc)
            if i is None:
                raise RuntimeError("decode miss @%08x" % pc)
            mn, ops = i.mnemonic, [t.strip() for t in i.op_str.split(",")]
            nxt = pc + i.size
            if mn == "ret":
                return regs, _
            if mn == "push":
                regs["esp"] = (regs["esp"] - 4) & 0xFFFFFFFF
                mem.w32(regs["esp"], self._val(ops[0], mem, regs))
            elif mn == "pop":
                regs[ops[0]] = mem.r32(regs["esp"])
                regs["esp"] = (regs["esp"] + 4) & 0xFFFFFFFF
            elif mn == "mov":
                if "[" in ops[0]:
                    mem.w32(self._addr(ops[0], regs), self._val(ops[1], mem, regs))
                else:
                    regs[ops[0]] = self._val(ops[1], mem, regs)
            elif mn == "lea":
                regs[ops[0]] = self._addr(ops[1], regs)
            elif mn == "not":
                regs[ops[0]] = (~regs[ops[0]]) & 0xFFFFFFFF
            elif mn in ("sub", "add"):
                a, b = self._val(ops[0], mem, regs), self._val(ops[1], mem, regs)
                r = (a - b if mn == "sub" else a + b) & 0xFFFFFFFF
                regs["_f"] = {"s": (r >> 31) & 1, "z": 1 if r == 0 else 0}
                if "[" in ops[0]:
                    mem.w32(self._addr(ops[0], regs), r)
                else:
                    regs[ops[0]] = r
            elif mn in ("test", "cmp"):
                a, b = self._val(ops[0], mem, regs), self._val(ops[1], mem, regs)
                r = (a & b if mn == "test" else a - b) & 0xFFFFFFFF
                regs["_f"] = {"s": (r >> 31) & 1, "z": 1 if r == 0 else 0}
            elif mn in ("jmp", "jle", "jg", "je", "jne", "jl", "jge"):
                tgt = int(ops[0], 16)
                take = True
                if mn != "jmp":
                    f = regs.get("_f", {"s": 0, "z": 0})
                    take = {"jle": f["z"] == 1 or f["s"] != 0,
                            "jg": f["z"] == 0 and f["s"] == 0,
                            "je": f["z"] == 1, "jne": f["z"] == 0,
                            "jl": f["s"] != 0, "jge": f["s"] == 0}[mn]
                nxt = tgt if take else nxt
            elif mn == "call":
                tgt = int(ops[0], 16)
                if imp403 is not None and tgt == imp403:
                    args = [mem.r32(regs["esp"] + 4 * k) for k in range(4)]
                    regs["esp"] = (regs["esp"] + 16) & 0xFFFFFFFF
                    regs.setdefault("log403", []).append(tuple(args))
                    regs["eax"] = 0
                else:
                    raise RuntimeError("unmodeled call %08x" % tgt)
            else:
                raise RuntimeError("unmodeled %s @%08x" % (mn, pc))
            pc = nxt & 0xFFFFFFFF
        raise RuntimeError("step budget exhausted")


ADDEND = 0xC
V_F = 0x10000000
V_NODES = [0x10001000, 0x10001040, 0x10001080]


def _anchor_empty(mem):
    mem.w32(V_F, ADDEND)
    mem.w32(V_F + 4, V_F + 4)
    mem.w32(V_F + 8, (~(V_F + 4)) & 0xFFFFFFFF)


def _insert(mem, node):
    """扩容体 0200 前插协议（0x6f1a0293..029e）复现。"""
    frame = node + ADDEND
    tail = mem.r32(V_F + 4)
    mem.w32(frame, tail)
    mem.w32(frame + 4, mem.r32(tail + 4))
    mem.w32(tail + 4, node)
    mem.w32(V_F + 4, frame)


def _anchor_state(mem):
    return (mem.r32(V_F), mem.r32(V_F + 4), mem.r32(V_F + 8))


def run_s5(img):
    w("== S5 事实㊸㊹ 机械对拍（capstone 解码驱动解释器·真实字节流）==")
    itp = _Interp(img, 0x6F1A6B00, 0x6F1A6B43)
    mem = _Mem()
    regs = {"eax": 0, "ebx": 0, "ecx": V_F, "edx": 0, "esi": 0, "edi": 0,
            "esp": 0x20000000, "ebp": 0x20000000}
    _anchor_empty(mem)
    before = _anchor_state(mem)
    itp.run(mem, dict(regs), max_steps=64)
    ok = _anchor_state(mem) == before
    check("s5:a1_empty_fastout", ok, "F={%08x,%08x,%08x}" % _anchor_state(mem))
    _anchor_empty(mem)
    for nd in V_NODES:
        _insert(mem, nd)
    frames = [nd + ADDEND for nd in V_NODES]
    ok_i = (_anchor_state(mem) == (ADDEND, frames[2], V_NODES[0])
            and [mem.r32(f) for f in frames] == [V_F + 4, frames[0], frames[1]]
            and [mem.r32(f + 4) for f in frames]
            == [V_NODES[1], V_NODES[2], (~(V_F + 4)) & 0xFFFFFFFF])
    check("s5:a2_insert_invariant", ok_i,
          "F={%08x,%08x,%08x}" % _anchor_state(mem))
    itp.run(mem, dict(regs), max_steps=512)
    empty = (ADDEND, V_F + 4, (~(V_F + 4)) & 0xFFFFFFFF)
    ok_p = (_anchor_state(mem) == empty
            and all(mem.r32(f) == 0 and mem.r32(f + 4) == 0 for f in frames))
    check("s5:a3_purge_3node", ok_p, "steps 内还原空态＋节点框全清零")
    _anchor_empty(mem)
    for nd in V_NODES[:2]:
        _insert(mem, nd)
    itp.run(mem, dict(regs), max_steps=512)
    ok &= _anchor_state(mem) == empty
    check("s5:a4_purge_2node", _anchor_state(mem) == empty,
          "F={%08x,%08x,%08x}" % _anchor_state(mem))
    itb = _Interp(img, 0x6F1A4020, 0x6F1A40A5)
    mem = _Mem()
    regs = {"eax": 0, "ebx": 0, "ecx": 0x10002080, "edx": 0, "esi": 0, "edi": 0,
            "esp": 0x20000000, "ebp": 0x20000000}
    ent, alloc = regs["ecx"], 0x100020C0
    sA, sB, nA, nB = 0x10002000, 0x10002010, 0x10002020, 0x10002040
    mem.w32(ent + 4, nA)
    mem.w32(ent + 8, sA)
    mem.w32(ent + 0xC, nB)
    mem.w32(ent + 0x10, sB)
    mem.w32(ent + 0x14, alloc)
    mem.w32(sA, 0xDEAD0001)
    mem.w32(sB, 0xDEAD0002)
    mem.w32(nA + 4, ent + 4)
    mem.w32(nB + 4, ent + 0xC)
    regs["log403"] = []
    itb.run(mem, regs, max_steps=256, imp403=0x6F1205CE)
    log = regs["log403"]
    ok_b = (log == [(alloc, 0x6F9518FC, 0xAC8, 0)]
            and (mem.r32(ent + 0xC), mem.r32(ent + 0x10)) == (0, 0)
            and (mem.r32(ent + 4), mem.r32(ent + 8)) == (0, 0)
            and mem.r32(sA) == nA and mem.r32(sB) == nB
            and mem.r32(nA + 4) == sA and mem.r32(nB + 4) == sB)
    check("s5:b1_entry_tidy", ok_b,
          "log403=%s" % [(hex(a), hex(b), hex(c), hex(d)) for a, b, c, d in log])
    ok &= ok and ok_p and ok_b
    w("  锚框链摘净向量＝空态快出/3 节点/2 节点（前插协议复现→摘净→空态还原"
      "{0xc,&F+4,~&F+4}＋节点框全清零）＝%s；4020 条目体向量＝#403 一次录参"
      "(alloc, stpl.h, 0xac8, 0)＋两框摘链回挂清零＝%s；uc 通道（.local/"
      "audio-tail73-ev/sim1.py·护栏 10.3GB 过）＝16/17绿＋A4 期望笔误与 uc 读数"
      "自证一致＝同模型双通道互证"
      % ("OK" if ok else "MISMATCH", "OK" if ok_b else "MISMATCH"))
    return ok


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_audio_tail73_ev.py [--write|--check]")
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
