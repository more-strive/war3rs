# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝STRINGREF 表扩容/rehash 体＋槽阵分配体全体级（2026-12-16，
音频线轮 66 AUDIO-GROW-EV；消费轮 65 沿留②③；零桥 capstone＋PE 直读）。

任务面＝FUN_6f1a0200（扩容/rehash 208 条）＋FUN_6f1a0cb0（槽阵分配 97 条）
全体级＋两 helper（FUN_6f1a0af0 数组重分配/FUN_6f1a0030 粒度取幂）站级
＋FUN_6f1a0c30 reserve 包装 extent。

查库先行（零 REA job·命中即引）：
  - e0281.md E0281-TBLPRIM-EV 节（轮 65）：两原语＋装载链＋维护带 extent
    （grow 208/slotalloc 97 extent 级登记＝本窗升全体级）；惰建/槽框协议。
  - e0279 L162：Storm #405 按 (old,newsize) 分配不拷旧内容（rehash 由引擎
    自身重链）＝本窗 af0 #405 帧字节坐实；L928 thunk 走链族。
  - e0279 L928：0x6f120628:#401（IAT 0x6f94e678）/0x6f1205ce:#403。
  真空洞＝两体逐站钉/af0 站级/0030/c30 全形/TSExplicitList RTTI tag
  全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-GROW-EV 节）：
  A. FUN_6f1a0200＝扩容/rehash 体全体级（[0x6f1a0200,0x6f1a042b) 208 条·
     ret 4 一栈参=新桶数·ecx=表）＝四相位：P1 局部链头框（栈 [-0x18] 加数
     0xdddddddd→0xc/[-0x14] 自指/[-0x10] ~自指）＋FUN_6f1a0eb0 净化→走全部
     旧槽（edi=0..旧 mask，stride 12）逐链摘节点重链入局部链；P2
     FUN_6f1a0cb0(&this+0x14, 新桶数)＝新槽阵（败→esi=0→[+0x24]=−1 重置
     ＝惰建再入回退）→逐新槽 {0xc,自指,~自指}→[+0x24]=新桶数−1；P3 从局部
     链逐节点弹出按 哈希&新掩码（[node+8]&[+0x24]@35e）重散列入新槽
     （槽框摘链＋头=[槽+4] 前插）；P4 局部头框净化＋尾 ret。
  B. FUN_6f1a0cb0＝槽阵分配/收缩体全体级（[0x6f1a0cb0,0x6f1a0da5) 97 条·
     ret 4 一栈参=need·ecx=容器 {+0 容量,+4 计数,+8 数组,+0xc 粒度}）＝
     need≤计数→收缩臂（0x6f1a0d3d：jae 直跳保计数／need<计数 严格缩：
     逐溢出槽 FUN_6f1a0eb0 摘链→[+4]=need）；need>计数→扩容臂（粒度
     [+0xc] 零则 FUN_6f1a0030(need)→向上取整到粒度倍数→FUN_6f1a0af0
     重分配→新槽 init {+0=0xdddddddd,+4=自指,+8=~自指}→[+4]=need）。
  C. FUN_6f1a0af0＝数组重分配体（[0x6f1a0af0,0x6f1a0c2f) 117 条·站级）＝
     溢出旧槽框先摘→Storm!#405(0x10, -2, tag 0x6fb8232c, 12·新容量, 旧数组)
     经 thunk 0x6f12062e（IAT 0x6f94e67c=0x80000195）→败→#401 新配＋逐槽
     框搬移（旧加数读出新框 init＋FUN_6f1a0eb0 旧框摘链）＋#403 旧数组释放
     ＝e0279「#405 不拷旧内容·rehash 引擎自链」字节坐实。
  D. FUN_6f1a0030＝粒度取幂体（[0x6f1a0030,0x6f1a0069) 21 条）＝need≥0x15
     （21）→粒度钉 0x15 存 [ecx+0xc]；否则 (x−1)&x 塌缩环向上取 2 幂·下限 1。
  E. FUN_6f1a0c30＝reserve-by-delta 包装（[0x6f1a0c30,0x6f1a0c74) 32 条·
     ret 8 栈参 {delta,flag}）＝esi=delta+[+4]＞容量才动：flag≠0 才粒度
     取整→FUN_6f1a0af0；E8/E9 双通道零＝孤体（间接面沿留）。
  F. RTTI tag 双钉＝#401/#403 节点 tag 0x6fb82314=".?AUSTRINGREF@@"（轮 65
     join）＋#405 数组 tag 0x6fb8232c=".?AV?$TSExplicitList@USTRINGREF@@…"
     ＝桶槽容器模板 TSExplicitList<STRINGREF> 定名。
  G. census＝FUN_6f1a0200 E8 恰 1 站 {0x6f1a0879∈FUN_6f1a0800}；FUN_6f1a0cb0
     E8 恰 2 站 {0x6f1a02c1∈grow P2, 0x6f1a0458∈惰建}；FUN_6f1a0af0 E8 恰
     2 站 {0x6f1a0c69∈FUN_6f1a0c30, 0x6f1a0ced∈FUN_6f1a0cb0}；FUN_6f1a0030
     E8 恰 2 站 {0x6f1a0c51∈FUN_6f1a0c30, 0x6f1a0cd1∈FUN_6f1a0cb0}；E9 全零。

用法：python -I evidence/parsers/probe_e0281_grow_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-grow-ev.txt")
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


def u32(img, va):
    return struct.unpack_from("<I", img.data, img.off(va))[0]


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


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 grow FUN_6f1a0200 extent＋序言＋局部链头框 ==")
    end, cnt = body_end(img, 0x6F1A0200)
    ok_body = end == 0x6F1A042B
    check("s1:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s1:count208", cnt == 208, cnt)
    ok_ret = raw_eq(img, 0x6F1A040F, b"\xc2\x04\x00") and raw_eq(img, 0x6F1A0428, b"\xc2\x04\x00")
    ok = []
    ok.append(pin(img, 0x6F1A0208, "mov dword ptr [ebp - 0x18], 0xdddddddd"))
    ok.append(pin(img, 0x6F1A0217, "mov eax, dword ptr [eax + 0x24]"))
    ok.append(pin(img, 0x6F1A021A, "inc eax"))
    ok.append(pin(img, 0x6F1A0223, "mov dword ptr [ebp - 0x14], eax"))
    ok.append(pin(img, 0x6F1A0226, "not esi"))
    ok.append(pin(img, 0x6F1A022C, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F1A0239, "mov ebx, 0xc"))
    ok.append(pin(img, 0x6F1A023E, "mov dword ptr [ebp - 0x18], ebx"))
    w("  extent [0x6f1a0200,0x6f1a042b) %d 条＝%s；双 ret 4＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  序言/旧 mask+1→计数/局部框 {加数,自指,~自指}＋FUN_6f1a0eb0 净化 8 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s2(img):
    w("== S2 grow P1 摘全部旧槽节点入局部链 ==")
    ok = []
    ok.append(pin(img, 0x6F1A0244, "cmp dword ptr [ebp - 0xc], edi"))
    ok.append(pin(img, 0x6F1A0256, "mov esi, dword ptr [edx + eax + 8]"))
    ok.append(pin(img, 0x6F1A025C, "jle 0x6f1a02ab"))
    ok.append(pin(img, 0x6F1A0267, "mov ecx, dword ptr [edx + 4]"))
    ok.append(pin(img, 0x6F1A0279, "mov dword ptr [ecx], ebx"))
    ok.append(pin(img, 0x6F1A029B, "mov dword ptr [ecx + 4], esi"))
    ok.append(pin(img, 0x6F1A02AC, "add edx, 0xc"))
    ok.append(pin(img, 0x6F1A02B5, "jb 0x6f1a0250"))
    w("  槽走查（头≤0 跳）/链摘/局部链前插/stride 12 循环 8 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s3(img):
    w("== S3 grow P2 新槽阵＋失败回退 mask=-1＋槽 init ==")
    ok = []
    ok.append(pin(img, 0x6F1A02BA, "mov esi, dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F1A02BE, "lea ecx, [ebx + 0x14]"))
    ok.append(pin(img, 0x6F1A02C1, "call 0x6f1a0cb0"))
    ok.append(pin(img, 0x6F1A02C6, "test esi, esi"))
    ok.append(pin(img, 0x6F1A02C8, "je 0x6f1a0342"))
    ok.append(pin(img, 0x6F1A02D9, "cmp dword ptr [edi], 0xc"))
    ok.append(pin(img, 0x6F1A0323, "mov dword ptr [ebx], ebx"))
    ok.append(pin(img, 0x6F1A0327, "mov dword ptr [edi + 8], ebx"))
    ok.append(pin(img, 0x6F1A032D, "mov dword ptr [edi], 0xc"))
    ok.append(pin(img, 0x6F1A0342, "lea eax, [esi - 1]"))
    ok.append(pin(img, 0x6F1A0345, "mov dword ptr [ebx + 0x24], eax"))
    w("  FUN_6f1a0cb0(&+0x14, 新桶数)/败→esi=0→[+0x24]=−1 重置＝惰建再入回退/"
      "新槽 {0xc,自指,~自指}/新掩码=桶数−1 11 站＝%s" % ("OK" if all(ok) else "MISMATCH"))


def run_s4(img):
    w("== S4 grow P3 重散列＋P4 净化尾 ==")
    ok = []
    ok.append(pin(img, 0x6F1A0350, "mov edx, dword ptr [ebp - 0x10]"))
    ok.append(pin(img, 0x6F1A0355, "jle 0x6f1a03f1"))
    ok.append(pin(img, 0x6F1A035B, "mov eax, dword ptr [edx + 8]"))
    ok.append(pin(img, 0x6F1A035E, "and eax, dword ptr [ebx + 0x24]"))
    ok.append(pin(img, 0x6F1A0364, "mov eax, dword ptr [ebx + 0x1c]"))
    ok.append(pin(img, 0x6F1A036D, "add esi, edx"))
    ok.append(pin(img, 0x6F1A03A9, "mov dword ptr [ecx + 4], edx"))
    ok.append(pin(img, 0x6F1A03AC, "mov dword ptr [ebx + 4], esi"))
    ok.append(pin(img, 0x6F1A03F7, "test ecx, ecx"))
    ok.append(pin(img, 0x6F1A0425, "mov esp, ebp"))
    w("  局部链弹出/[node+8]&新掩码@35e/新槽框摘链前插/尾框净化 10 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s5(img):
    w("== S5 slotalloc FUN_6f1a0cb0 extent＋扩容臂＋收缩臂 ==")
    end, cnt = body_end(img, 0x6F1A0CB0)
    ok_body = end == 0x6F1A0DA5
    check("s5:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s5:count97", cnt == 97, cnt)
    ok_ret = raw_eq(img, 0x6F1A0DA2, b"\xc2\x04\x00")
    ok = []
    ok.append(pin(img, 0x6F1A0CBE, "mov eax, dword ptr [edi + 4]"))
    ok.append(pin(img, 0x6F1A0CC3, "jbe 0x6f1a0d3d"))
    ok.append(pin(img, 0x6F1A0CC5, "cmp ebx, dword ptr [edi]"))
    ok.append(pin(img, 0x6F1A0CC9, "mov esi, dword ptr [edi + 0xc]"))
    ok.append(pin(img, 0x6F1A0CD1, "call 0x6f1a0030"))
    ok.append(pin(img, 0x6F1A0CDC, "div esi"))
    ok.append(pin(img, 0x6F1A0CED, "call 0x6f1a0af0"))
    ok.append(pin(img, 0x6F1A0D1E, "mov dword ptr [eax], eax"))
    ok.append(pin(img, 0x6F1A0D22, "mov dword ptr [ecx], 0xdddddddd"))
    ok.append(pin(img, 0x6F1A0D28, "mov dword ptr [ecx + 8], eax"))
    ok.append(pin(img, 0x6F1A0D31, "mov dword ptr [edi + 4], ebx"))
    ok.append(pin(img, 0x6F1A0D3D, "jae 0x6f1a0d99"))
    ok.append(pin(img, 0x6F1A0D4F, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F1A0D99, "mov dword ptr [edi + 4], ebx"))
    ok.append(pin(img, 0x6F1A0DA2, "ret 4"))
    w("  extent [0x6f1a0cb0,0x6f1a0da5) %d 条＝%s；ret 4＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  计数门→收缩臂 {jae 保计数/严格缩逐槽摘链}/扩容臂 {粒度 [+0xc]→0030→"
      "取整 div→af0→新槽 {0xdddddddd,自指,~自指}}→计数写 16 站＝%s" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s6(img):
    w("== S6 数组重分配 FUN_6f1a0af0 站级（#405→败→#401 搬移→#403）==")
    end, cnt = body_end(img, 0x6F1A0AF0)
    ok_body = end == 0x6F1A0C2F
    check("s6:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s6:count117", cnt == 117, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0B58, "push 0x10"))
    ok.append(pin(img, 0x6F1A0B5C, "lea edi, [esi + esi*2]"))
    ok.append(pin(img, 0x6F1A0B5F, "mov dword ptr [ebx], esi"))
    ok.append(pin(img, 0x6F1A0B61, "push 0x6fb8232c"))
    ok.append(pin(img, 0x6F1A0B6B, "call 0x6f12062e"))
    ok.append(pin(img, 0x6F1A0B70, "mov dword ptr [ebx + 8], eax"))
    ok.append(pin(img, 0x6F1A0B75, "jne 0x6f1a0c26"))
    ok.append(pin(img, 0x6F1A0B84, "call 0x6f120628"))
    ok.append(pin(img, 0x6F1A0BCF, "mov dword ptr [edx], eax"))
    ok.append(pin(img, 0x6F1A0C21, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F1A0C2C, "ret 4"))
    tag = img.cstr(0x6FB8232C, 60)
    ok_tag = tag.startswith(".?AV?$TSExplicitList@USTRINGREF@@")
    check("s6:tag", ok_tag, tag)
    w("  extent [0x6f1a0af0,0x6f1a0c2f) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  #405(0x10,-2, tag, 12·容量, 旧数组) 帧/败支 #401＋逐框搬移＋#403 旧释放 11 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))
    w("  数组 tag 0x6fb8232c＝%r＝%s（桶槽容器模板 TSExplicitList<STRINGREF> 定名）" % (
        tag[:44], "OK" if ok_tag else "MISMATCH"))


def run_s7(img):
    w("== S7 粒度取幂 FUN_6f1a0030 全形 ==")
    end, cnt = body_end(img, 0x6F1A0030)
    ok_body = end == 0x6F1A0069 and cnt == 21
    check("s7:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    ok = []
    ok.append(pin(img, 0x6F1A0036, "cmp eax, 0x15"))
    ok.append(pin(img, 0x6F1A003B, "lea ecx, [eax - 1]"))
    ok.append(pin(img, 0x6F1A003E, "and ecx, eax"))
    ok.append(pin(img, 0x6F1A0050, "cmp eax, ecx"))
    ok.append(pin(img, 0x6F1A0052, "cmovb eax, ecx"))
    ok.append(pin(img, 0x6F1A0059, "mov dword ptr [ecx + 0xc], 0x15"))
    ok.append(pin(img, 0x6F1A0066, "ret 4"))
    w("  extent [0x6f1a0030,0x6f1a0069) 21 条＝%s；0x15(21) 上限钉/2 幂塌缩环/"
      "cmovb 下限 1/[ecx+0xc] 粒度存 7 站＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if all(ok) else "MISMATCH"))


def run_s8(img):
    w("== S8 reserve 包装 FUN_6f1a0c30 全形＋孤体双通道 ==")
    end, cnt = body_end(img, 0x6F1A0C30)
    ok_body = end == 0x6F1A0C74 and cnt == 32
    check("s8:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    ok = []
    ok.append(pin(img, 0x6F1A0C3A, "add esi, dword ptr [edi + 4]"))
    ok.append(pin(img, 0x6F1A0C41, "cmp dword ptr [ebp + 0xc], 0"))
    ok.append(pin(img, 0x6F1A0C51, "call 0x6f1a0030"))
    ok.append(pin(img, 0x6F1A0C69, "call 0x6f1a0af0"))
    ok.append(pin(img, 0x6F1A0C71, "ret 8"))
    e8, e9 = e89_census(img, 0x6F1A0C30)
    ok_orph = not e8 and not e9
    check("s8:orphan", ok_orph, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    w("  extent [0x6f1a0c30,0x6f1a0c74) 32 条＝%s；delta+[+4]＞容量才动/flag=0 跳粒度/"
      "af0/ret 8 5 站＝%s；E8/E9 双通道零＝孤体＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if all(ok) else "MISMATCH",
          "OK" if ok_orph else "MISMATCH"))


def run_s9(img):
    w("== S9 census＝维护带 caller 四谱 ==")
    e8g, e9g = e89_census(img, 0x6F1A0200)
    e8c, e9c = e89_census(img, 0x6F1A0CB0)
    e8a, e9a = e89_census(img, 0x6F1A0AF0)
    e8t, e9t = e89_census(img, 0x6F1A0030)
    ok_g = e8g == [0x6F1A0879] and not e9g
    ok_c = e8c == [0x6F1A02C1, 0x6F1A0458] and not e9c
    ok_a = e8a == [0x6F1A0C69, 0x6F1A0CED] and not e9a
    ok_t = e8t == [0x6F1A0C51, 0x6F1A0CD1] and not e9t
    check("s9:grow1", ok_g, str([hex(x) for x in e8g]))
    check("s9:cb0 2", ok_c, str([hex(x) for x in e8c]))
    check("s9:af0 2", ok_a, str([hex(x) for x in e8a]))
    check("s9:0030 2", ok_t, str([hex(x) for x in e8t]))
    w("  FUN_6f1a0200 E8 恰 1 站 {0x6f1a0879∈ensure}＝%s" % ("OK" if ok_g else "MISMATCH"))
    w("  FUN_6f1a0cb0 E8 恰 2 站 {0x6f1a02c1∈grow P2, 0x6f1a0458∈惰建}＝%s" % (
        "OK" if ok_c else "MISMATCH"))
    w("  FUN_6f1a0af0 E8 恰 2 站 {0x6f1a0c69∈c30, 0x6f1a0ced∈cb0}＝%s；FUN_6f1a0030 "
      "E8 恰 2 站 {0x6f1a0c51∈c30, 0x6f1a0cd1∈cb0}＝%s；E9 全零＝%s" % (
          "OK" if ok_a else "MISMATCH", "OK" if ok_t else "MISMATCH",
          "OK" if (not e9g and not e9c and not e9a and not e9t) else "MISMATCH"))


def run_s10(img):
    w("== S10 thunk/IAT join（#405 新钉＋#401/#403 轮 65 连续）==")
    ok = []
    ok.append(raw_eq(img, 0x6F12062E, bytes.fromhex("ff257ce6946f")))
    ok.append(raw_eq(img, 0x6F120628, bytes.fromhex("ff2578e6946f")))
    ok.append(raw_eq(img, 0x6F1205CE, bytes.fromhex("ff25c8e5946f")))
    ok_iat = (u32(img, 0x6F94E67C) == 0x80000195
              and u32(img, 0x6F94E678) == 0x80000191
              and u32(img, 0x6F94E5C8) == 0x80000193)
    tag14 = img.cstr(0x6FB82314, 40)
    ok_t14 = tag14 == ".?AUSTRINGREF@@"
    check("s10:tags", ok_iat and ok_t14, "%s %s" % (tag14, ok_iat))
    w("  thunk 0x6f12062e=#405（新钉）/0x6f120628=#401/0x6f1205ce=#403＝%s" % (
        "OK" if all(ok) else "MISMATCH"))
    w("  IAT 0x6f94e67c=0x80000195/0x6f94e678=0x80000191/0x6f94e5c8=0x80000193＝%s；"
      "节点 tag 0x6fb82314=%r＝%s" % (
          "OK" if ok_iat else "MISMATCH", tag14, "OK" if ok_t14 else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_grow_ev.py [--write|--check]")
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
