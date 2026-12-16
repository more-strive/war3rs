# -*- coding: utf-8 -*-
r"""E-0281 R1 尾段＝FUN_6f186a90 全体级字节形＋FUN_6f1a0e00 按名条目体（2026-12-16，
音频线轮 64 AUDIO-R1TAIL-EV；消费轮 63 沿留①；零桥 capstone＋PE 直读）。

任务面＝FUN_6f186a90 全体级（edx 串消费后段与四标签内业）＝精灵/模型态域。

查库先行（零 REA job·命中即引用）：
  - e0235 L24/L27：FUN_6f186a90 三门 guard（in_ECX[10]&0x400000/[8]≠0/[0x1d]≥0）
    ＋callers 恰 18 容器；job-1f94 全尸伪码在库。
  - e0297 L206：中段半读（态步进 FUN_6f12f940＋FUN_6f183290＋CModelStatus 栈对象
    →FUN_6f12a3c0→this[8] 存柄→枚举环→FUN_6f12fa50+FUN_6f1a2e60→this[0xc]
    换装 FUN_6f1a2060）；L233（事实⑭）：后段逐句＝param_2→FUN_6f1a5f90→vt+0x5c、
    param_3→FUN_6f1a5eb0→vt+0x60、尾四写 {+0x139|=8,+0x1a1|=8,+0xb(word)=0xfffe,
    vt+0x20(-1)}；L393 勘正：FUN_6f133580＝模型记录基实例表枚举门（非相机域）。
  - e0306b 摘要 B6：词表实参 [ebp+8] 原样压 FUN_6f1a2e60(名,模型,词表)、结果写
    [精灵+0x30]、置待初始化字并通知槽 8（执行台 8 断言在档）。
  - e0279 L661：FUN_6f18cab0＝SysMessage.cpp 消息派发体（72B·callers 含
    0x6f186a90 join）；e0279 L237：FUN_6f12fa50 通用安装臂另一实参族
    edx=0x6f183970＝E-0332⑥ 动画对象推进回调、登记站恰 3 {0x6f1853cb/
    0x6f186c35/0x6f186eb1}；e0332 L130：FUN_6f183970＝队尾推进体。
  - e0304 L274：序列字 [+0x2c]=0xfffe＝未初始化值（首绘经 FUN_6f183a30）。
  - e0297 事实⑭：FUN_6f1a5f90/6f1a5eb0＝SprLinkTable.cpp 孪生惰性 entry getter
    （Ordinal_590 哈希/[5] 名/#403/#507/stpl.h 断言族）＝vt+0x5c/0x60 收
    SprLinkTable entry；e0279 增补㉔：0x6f120688=Storm!#507 strdup thunk。
  真空洞＝extent 字节形/逐站钉/HSTRINGREF 表取体 FUN_6f1a0e00/param_4 去向/
  E8 直调站级全谱 全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-R1TAIL-EV 节）：
  A. FUN_6f186a90＝[0x6f186a90,0x6f186cd8) 168 条·SEH handler 0x6f8bb9b0·
     cookie 0x6fb6a774·ret 0x10（四栈参 {词表,[+0xc] kind,[+0x10] sub,
     [+0x14] seq}）；edx＝名串→edi→[ebp-0x10] 三消费站。
  B. 头门态步进＝三门 {test [ebx+0x28],0x400000（e0332 构造旗 join）/
     [ebx+0x20]≠0/[ebx+0x74] js}→FUN_6f12f940（edx=[ebx+0x74] 透传）＋
     [ebx+0x28]&=0x8fffffff（清 bit28..30）＋[ebx+0x74]=-1。
  C. 名串表取＝FUN_6f1a0e00(ecx=名串)→[ebx+0x60]＝HSTRINGREF 条目（本窗体级
     D）；CModelStatus 栈块 {vt 0x6f964840@-0x20（RTTI 走链 .?AVCModelStatus@@）,
     自指@-0x18,~-自指@-0x14}＋参数块 [ebp-0x50]=[ebp+0x14]|0x10＋六零带→
     FUN_6f12a3c0(ecx=名串,edx=&参数块,栈=&栈块)→[ebx+0x20]=渲染对象（败→尾）。
  D. FUN_6f1a0e00＝[0x6f1a0e00,0x6f1a0e6f) 111B＝按名查全局表 0x6fbe3fec
     （FUN_6f1a0a40）→miss 支 Storm!#590 哈希（thunk 0x6f120694）＋FUN_6f1a0660
     插入＋[条目+8]=哈希；旧值替换支 [#403 旧串(thunk 0x6f1205ce)＋Storm!#507
     strdup 新串(thunk 0x6f120688)→[条目+0x1c]]（stpl.h 行号 0xad7/0xad8＝
     e0297 事实⑭ join）；尾 jmp 0x6f04f1c0(ecx=条目,edx=0x6f964d7c)＝
     "HSTRINGREF" 标签检验（R129 0x6f04f1c0 族同形·edx=标签串非 vt）。
  E. 消息派发＋实例枚举环＝FUN_6f18cab0(&CModelStatus 栈块)（e0279 L661 join
     ·callers 第 3 站）→渲染对象门→FUN_6f133580(渲染对象,edx=序号,出参组
     [ebp-0x34])（e0297 L393 勘正读法＝记录基实例表）→环逐项
     FUN_6f12fa70(项,0,0)×计数＋FUN_6f130a10 出参组析构×2；序号 [ebp+0x14]
     复用（入口 seq 值被清零后作环计数）。
  F. 登记与媒体构造带＝FUN_6f12fa50(渲染对象,edx=0x6f183970 队尾推进回调,
     栈=精灵)（站 0x6f186c35＝e0332⑥/e0279 L237 登记站 join）→push [ebp+8]
     词表→FUN_6f1a2e60(名串,渲染对象,词表)（e0306b B6 join）→esi=结果→
     旧 [ebx+0x30]≠0→FUN_6f1a2060 释放→[ebx+0x30]=esi＋bit22 复测门。
  G. 双标签支（bit22 门内）＝[ebp+0xc]≠0→FUN_6f1a5f90(标签,渲染对象)→
     call [精灵vt+0x5c]；[ebp+0x10]≠0→FUN_6f1a5eb0→call [精灵vt+0x60]
     （e0297 事实⑭ join＝SprLinkTable entry 登记）；or byte [ebx+0x139],8＋
     or byte [ebx+0x1a1],8。
  H. 尾段＝mov word [ebx+0x2c],0xfffe（序列字未初始化·e0304 L274 join）＋
     push -1＋call [精灵vt+0x20]＋栈块标量析构 FUN_6f04f2b0＋epilogue ret 0x10。
  I. E8 直调普查＝21 站 16 容器（FUN_6f366f10/6f382140/6f3b89f0 各两站），
     与 e0235「callers 恰 18 容器」对合＝18−槽58 间接 FUN_6f0a38c0−垫片
     call edi FUN_6f0bf350＝16 直调容器；站 0x6f33df02∈FUN_6f33def0＝轮 63
     join；站 0x6f33df51∈FUN_6f33df20 壳。

用法：python -I evidence/parsers/probe_e0281_r1tail_ev.py [--write|--check]
"""
import hashlib
import os
import struct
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r1tail-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    e8, e9 = [], []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                (e8 if op == 0xE8 else e9).append(tva + (i - tra))
    return e8, e9


def lin(img, va, end):
    d = img.data
    out = []
    while va < end:
        o = img.off(va)
        if o is None:
            break
        try:
            i = next(img.md.disasm(d[o:o + 16], va))
        except StopIteration:
            break
        out.append((va, "%s %s" % (i.mnemonic, i.op_str), i.size, i.bytes))
        va += i.size
    return out


def body_end(img, va, cap=0x2000):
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


def cstr(img, va, cap=100):
    o = img.off(va)
    if o is None:
        return b""
    b = img.data[o:o + cap]
    z = b.find(b"\x00")
    return b[:z if z >= 0 else cap]


def rtti_name(img, vt):
    col = struct.unpack_from("<I", img.data, img.off(vt - 4))[0]
    td = struct.unpack_from("<I", img.data, img.off(col + 0xC))[0]
    return col, td, cstr(img, td + 8, 64)


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 FUN_6f186a90 extent＋序言（SEH/cookie/ret 0x10）==")
    end, cnt = body_end(img, 0x6F186A90)
    ok_body = end == 0x6F186CD8
    check("s1:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s1:count168", cnt == 168, cnt)
    ok_ret = raw_eq(img, 0x6F186CD5, b"\xc2\x10\x00")
    ok_seh = pin(img, 0x6F186A95, "push 0x6f8bb9b0")
    ok_ck = pin(img, 0x6F186AA7, "mov eax, dword ptr [0x6fb6a774]")
    ok_sub = pin(img, 0x6F186AA1, "sub esp, 0x44")
    w("  extent [0x6f186a90,0x6f186cd8) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  ret 0x10 c2 10 00＝%s；SEH handler 0x6f8bb9b0＝%s；cookie 0x6fb6a774＝%s" % (
        "OK" if ok_ret else "MISMATCH", "OK" if ok_seh else "MISMATCH",
        "OK" if ok_ck else "MISMATCH"))


def run_s2(img):
    w("== S2 头门态步进段（edx→edi/[ebp-0x10]·三门·清旗）==")
    ok = []
    ok.append(pin(img, 0x6F186AB8, "mov edi, edx"))
    ok.append(pin(img, 0x6F186ABA, "mov dword ptr [ebp - 0x10], edi"))
    ok.append(pin(img, 0x6F186ABD, "mov ebx, ecx"))
    ok.append(pin(img, 0x6F186ABF, "test dword ptr [ebx + 0x28], 0x400000"))
    ok.append(pin(img, 0x6F186AC6, "je 0x6f186ae9"))
    ok.append(pin(img, 0x6F186AC8, "mov ecx, dword ptr [ebx + 0x20]"))
    ok.append(pin(img, 0x6F186ACB, "test ecx, ecx"))
    ok.append(pin(img, 0x6F186ACD, "je 0x6f186ae9"))
    ok.append(pin(img, 0x6F186ACF, "mov edx, dword ptr [ebx + 0x74]"))
    ok.append(pin(img, 0x6F186AD2, "test edx, edx"))
    ok.append(pin(img, 0x6F186AD4, "js 0x6f186ae9"))
    ok.append(pin(img, 0x6F186AD6, "call 0x6f12f940"))
    ok.append(pin(img, 0x6F186ADB, "and dword ptr [ebx + 0x28], 0x8fffffff"))
    ok.append(pin(img, 0x6F186AE2, "mov dword ptr [ebx + 0x74], 0xffffffff"))
    w("  14 站＝%s（门旗 0x400000·清 bit28..30＝0x8fffffff 掩码）" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s3(img):
    w("== S3 重建＋名串空门 ==")
    ok = []
    ok.append(pin(img, 0x6F186AE9, "mov ecx, ebx"))
    ok.append(pin(img, 0x6F186AEB, "call 0x6f183290"))
    ok.append(pin(img, 0x6F186AF0, "test edi, edi"))
    ok.append(pin(img, 0x6F186AF2, "je 0x6f186cc4"))
    ok.append(pin(img, 0x6F186AF8, "mov ecx, edi"))
    ok.append(pin(img, 0x6F186AFA, "call 0x6f1a0e00"))
    ok.append(pin(img, 0x6F186AFF, "mov dword ptr [ebx + 0x60], eax"))
    w("  FUN_6f183290 站＋空门 je→epilogue＋FUN_6f1a0e00→[ebx+0x60]＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s4(img):
    w("== S4 CModelStatus 栈块＋渲染对象建站 ==")
    ok = []
    ok.append(pin(img, 0x6F186B14, "mov dword ptr [ebp - 0x20], 0x6f964840"))
    col, td, nm = rtti_name(img, 0x6F964840)
    ok_rtti = (col == 0x6FA74508 and td == 0x6FB819C8
               and nm == b".?AVCModelStatus@@")
    check("s4:rtti_cmodelstatus", ok_rtti, "%s %s %r" % (hex(col), hex(td), nm))
    ok.append(pin(img, 0x6F186B02, "lea eax, [ebp - 0x18]"))
    ok.append(pin(img, 0x6F186B05, "mov dword ptr [ebp - 0x18], eax"))
    ok.append(pin(img, 0x6F186B1B, "mov eax, dword ptr [ebp + 0x14]"))
    ok.append(pin(img, 0x6F186B21, "or eax, 0x10"))
    ok.append(pin(img, 0x6F186B2B, "mov dword ptr [ebp - 0x50], eax"))
    ok.append(pin(img, 0x6F186B33, "mov dword ptr [ebp - 0x4c], 0"))
    ok.append(pin(img, 0x6F186B57, "mov dword ptr [ebp - 0x38], 0"))
    ok.append(pin(img, 0x6F186B2E, "mov ecx, edi"))
    ok.append(pin(img, 0x6F186B1E, "lea edx, [ebp - 0x50]"))
    ok.append(pin(img, 0x6F186B3A, "push eax"))
    ok.append(pin(img, 0x6F186B5E, "call 0x6f12a3c0"))
    ok.append(pin(img, 0x6F186B66, "mov dword ptr [ebx + 0x20], eax"))
    ok.append(pin(img, 0x6F186B71, "test ecx, ecx"))
    ok.append(pin(img, 0x6F186B73, "je 0x6f186cb5"))
    w("  vt 0x6f964840 RTTI＝%s；栈块自指带＋参数块 [ebp-0x50]=seq|0x10＋六零带＝%s" % (
        "OK .?AVCModelStatus@@" if ok_rtti else "MISMATCH %r" % nm,
        "OK" if all(ok) else "MISMATCH"))


def run_s5(img):
    w("== S5 消息派发＋记录基实例枚举环 ==")
    ok = []
    ok.append(pin(img, 0x6F186B63, "lea ecx, [ebp - 0x20]"))
    ok.append(pin(img, 0x6F186B69, "call 0x6f18cab0"))
    ok.append(pin(img, 0x6F186BA3, "lea eax, [ebp - 0x34]"))
    ok.append(pin(img, 0x6F186BAD, "call 0x6f133580"))
    ok.append(pin(img, 0x6F186BB6, "mov esi, dword ptr [ebp - 0x30]"))
    ok.append(pin(img, 0x6F186BB9, "mov edi, dword ptr [ebp - 0x2c]"))
    ok.append(pin(img, 0x6F186BC4, "push 0"))
    ok.append(pin(img, 0x6F186BC6, "call 0x6f12fa70"))
    ok.append(pin(img, 0x6F186BD8, "call 0x6f130a10"))
    ok.append(pin(img, 0x6F186BE0, "inc eax"))
    ok.append(pin(img, 0x6F186C12, "mov edx, eax"))
    ok.append(pin(img, 0x6F186C14, "call 0x6f133580"))
    ok.append(pin(img, 0x6F186C1B, "jne 0x6f186bb6"))
    ok.append(pin(img, 0x6F186C1D, "mov edi, dword ptr [ebp - 0x10]"))
    ok.append(pin(img, 0x6F186C27, "call 0x6f130a10"))
    w("  FUN_6f18cab0(栈块)（e0279 L661 join）＋FUN_6f133580 两站（edx=序号递增）"
      "＋环逐项 FUN_6f12fa70(项,0,0)＋FUN_6f130a10 析构×2＝%s" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s6(img):
    w("== S6 登记带＋媒体构造＋旧媒体释放＋bit22 复测 ==")
    ok = []
    ok.append(pin(img, 0x6F186C2C, "mov ecx, dword ptr [ebx + 0x20]"))
    ok.append(pin(img, 0x6F186C2F, "mov edx, 0x6f183970"))
    ok.append(pin(img, 0x6F186C34, "push ebx"))
    ok.append(pin(img, 0x6F186C35, "call 0x6f12fa50"))
    ok.append(pin(img, 0x6F186C3A, "push dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F186C3D, "mov edx, dword ptr [ebx + 0x20]"))
    ok.append(pin(img, 0x6F186C40, "mov ecx, edi"))
    ok.append(pin(img, 0x6F186C42, "call 0x6f1a2e60"))
    ok.append(pin(img, 0x6F186C47, "mov ecx, dword ptr [ebx + 0x30]"))
    ok.append(pin(img, 0x6F186C4E, "je 0x6f186c55"))
    ok.append(pin(img, 0x6F186C50, "call 0x6f1a2060"))
    ok.append(pin(img, 0x6F186C55, "test dword ptr [ebx + 0x28], 0x400000"))
    ok.append(pin(img, 0x6F186C5C, "mov dword ptr [ebx + 0x30], esi"))
    ok.append(pin(img, 0x6F186C5F, "je 0x6f186ca3"))
    w("  FUN_6f12fa50(edx=0x6f183970,栈=精灵) 站 0x6f186c35（e0332⑥ join）＋"
      "FUN_6f1a2e60(名串,渲染对象,词表)（e0306b B6 join）＋FUN_6f1a2060 旧释放＝%s" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s7(img):
    w("== S7 双标签支（bit22 门内）＋双旗写 ==")
    ok = []
    ok.append(pin(img, 0x6F186C61, "mov eax, dword ptr [ebp + 0xc]"))
    ok.append(pin(img, 0x6F186C6D, "mov esi, dword ptr [ebx]"))
    ok.append(pin(img, 0x6F186C70, "call 0x6f1a5f90"))
    ok.append(pin(img, 0x6F186C78, "call dword ptr [esi + 0x5c]"))
    ok.append(pin(img, 0x6F186C7B, "mov eax, dword ptr [ebp + 0x10]"))
    ok.append(pin(img, 0x6F186C8A, "call 0x6f1a5eb0"))
    ok.append(pin(img, 0x6F186C92, "call dword ptr [esi + 0x60]"))
    ok.append(pin(img, 0x6F186C95, "or byte ptr [ebx + 0x139], 8"))
    ok.append(pin(img, 0x6F186C9C, "or byte ptr [ebx + 0x1a1], 8"))
    w("  FUN_6f1a5f90→vt+0x5c／FUN_6f1a5eb0→vt+0x60（e0297 事实⑭ join＝SprLinkTable"
      " entry 登记）＋or [ebx+0x139],8／[ebx+0x1a1],8＝%s" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s8(img):
    w("== S8 尾段（序列字 0xfffe＋vt+0x20(-1)＋栈块析构＋epilogue）==")
    ok = []
    ok.append(pin(img, 0x6F186CA3, "mov eax, 0xfffffffe"))
    ok.append(pin(img, 0x6F186CAA, "mov word ptr [ebx + 0x2c], ax"))
    ok.append(pin(img, 0x6F186CAE, "mov eax, dword ptr [ebx]"))
    ok.append(pin(img, 0x6F186CB0, "push -1"))
    ok.append(pin(img, 0x6F186CB2, "call dword ptr [eax + 0x20]"))
    ok.append(pin(img, 0x6F186CB5, "lea ecx, [ebp - 0x20]"))
    ok.append(pin(img, 0x6F186CB8, "mov dword ptr [ebp - 4], 0xffffffff"))
    ok.append(pin(img, 0x6F186CBF, "call 0x6f04f2b0"))
    ok.append(pin(img, 0x6F186CC7, "mov dword ptr fs:[0], ecx"))
    ok.append(pin(img, 0x6F186CD2, "mov esp, ebp"))
    ok.append(pin(img, 0x6F186CD4, "pop ebp"))
    ok.append(pin(img, 0x6F186CD5, "ret 0x10"))
    w("  word [ebx+0x2c]=0xfffe（e0304 L274 join）＋vt+0x20(-1)＋FUN_6f04f2b0 "
      "栈块析构＝%s" % ("OK" if all(ok) else "MISMATCH"))


def run_s9(img):
    w("== S9 E8 直调普查（21 站 16 容器）＋e0235 18 容器对合 ==")
    e8, e9 = e89_census(img, 0x6F186A90)
    want = [0x6F0958FC, 0x6F0AA79A, 0x6F185F8C, 0x6F2BF662, 0x6F2C2750,
            0x6F33DF02, 0x6F33DF51, 0x6F345F92, 0x6F34A706, 0x6F366F4F,
            0x6F366FE0, 0x6F3671A3, 0x6F36D675, 0x6F382E59, 0x6F382EBC,
            0x6F382F79, 0x6F383039, 0x6F383871, 0x6F3B8CCC, 0x6F3B8D3E,
            0x6F3BE822]
    ok = sorted(e8) == sorted(want)
    check("s9:e8_census21", ok, "got %d %s" % (len(e8), [hex(x) for x in e8]))
    check("s9:e9_zero", len(e9) == 0, str([hex(x) for x in e9]))
    w("  E8 恰 %d 站＝%s" % (len(e8), "OK" if ok else "MISMATCH"))
    w("  E9 恰 %d 站（体尾跳零）" % len(e9))
    for s in want:
        w("    0x%08x" % s)
    w("  对合：e0235 callers 18 容器−槽58 间接 FUN_6f0a38c0−垫片 call edi "
      "FUN_6f0bf350＝16 直调容器（21 站·FUN_6f366f10/6f382140/6f3b89f0 两站）")


def run_s10(img):
    w("== S10 FUN_6f1a0e00 按名条目体（HSTRINGREF 表取）==")
    end, cnt = lin(img, 0x6F1A0E00, 0x6F1A0E6F), None
    cnt = len(lin(img, 0x6F1A0E00, 0x6F1A0E6F))
    ok_body = raw_eq(img, 0x6F1A0E6F, b"\xcc")
    check("s10:int3_end", ok_body, img.r(0x6F1A0E6F, 1).hex())
    check("s10:count41", cnt == 41, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0E03, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F1A0E0A, "call 0x6f1a0a40"))
    ok.append(pin(img, 0x6F1A0E13, "jne 0x6f1a0e61"))
    ok.append(pin(img, 0x6F1A0E17, "call 0x6f120694"))
    ok.append(pin(img, 0x6F1A0E26, "call 0x6f1a0660"))
    ok.append(pin(img, 0x6F1A0E2D, "mov dword ptr [edi + 8], esi"))
    ok.append(pin(img, 0x6F1A0E30, "mov eax, dword ptr [edi + 0x1c]"))
    ok.append(pin(img, 0x6F1A0E3C, "push 0"))
    ok.append(pin(img, 0x6F1A0E3E, "push 0xad7"))
    ok.append(pin(img, 0x6F1A0E43, "push 0x6f9518fc"))
    ok.append(pin(img, 0x6F1A0E49, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F1A0E4E, "push 0xad8"))
    ok.append(pin(img, 0x6F1A0E59, "call 0x6f120688"))
    ok.append(pin(img, 0x6F1A0E5E, "mov dword ptr [edi + 0x1c], eax"))
    ok.append(pin(img, 0x6F1A0E63, "mov edx, 0x6f964d7c"))
    ok.append(pin(img, 0x6F1A0E6A, "jmp 0x6f04f1c0"))
    tag = img.r(0x6F964D7C, 12)
    ok_tag = tag == b"HSTRINGREF\x00\x00"
    check("s10:hstringref_tag", ok_tag, tag.hex())
    w("  [0x6f1a0e00,0x6f1a0e6f) %d 条·尾 int3＝%s；表柄 0x6fbe3fec（.data 零填充"
      "尾区＝运行期表柄·盘面读零）＝%s" % (cnt, "OK" if ok_body else "MISMATCH",
                                      "OK" if all(ok) else "MISMATCH"))
    w("  miss 支 Storm!#590（thunk 0x6f120694）＋FUN_6f1a0660＋[条目+8]=哈希；"
      "替换支 #403(stpl.h:0xad7)＋#507 strdup(stpl.h:0xad8)→[条目+0x1c]＝%s" % (
          "OK" if all(ok) else "MISMATCH"))
    w("  尾 jmp 0x6f04f1c0(ecx=条目,edx=0x6f964d7c＝\"HSTRINGREF\" 标签 %s)＝%s" % (
        "OK" if ok_tag else "MISMATCH", tag.hex()))


def run_s11(img):
    w("== S11 常量钉（stpl.h 串·IAT 三槽 ordinal）==")
    s = cstr(img, 0x6F9518FC, 90)
    ok_s = s.endswith(b"Storm\\H\\stpl.h")
    check("s11:stplh", ok_s, s)
    ok_iat = (raw_eq(img, 0x6F94E5C8, struct.pack("<I", 0x80000000 | 403))
              and raw_eq(img, 0x6F94E6B8, struct.pack("<I", 0x80000000 | 507))
              and raw_eq(img, 0x6F94E6C0, struct.pack("<I", 0x80000000 | 590)))
    w("  0x6f9518fc＝%s＝%s" % (s.decode("ascii", "replace"), "OK" if ok_s else "MISMATCH"))
    w("  IAT 槽 0x6f94e5c8=Storm!#403／0x6f94e6b8=Storm!#507／0x6f94e6c0="
      "Storm!#590（盘面序号形·thunk 0x6f1205ce/0x6f120688/0x6f120694）＝%s" % (
          "OK" if ok_iat else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_r1tail_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1(img)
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
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
