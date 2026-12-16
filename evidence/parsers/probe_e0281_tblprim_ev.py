# -*- coding: utf-8 -*-
r"""E-0281 R1 尾段续＝STRINGREF 全局名表两原语体级＋0x6fbe3fec 运行期装载链（2026-12-16，
音频线轮 65 AUDIO-CONT-EV；消费轮 64 沿留①；零桥 capstone＋PE 直读）。

任务面＝FUN_6f1a0a40/FUN_6f1a0660 两表原语体级＋0x6fbe3fec 全局表柄运行期装载链
＝串/表域（轮 64 沿留①）。

查库先行（零 REA job·命中即引用）：
  - e0281.md E0281-R1TAIL-EV 节（轮 64）：FUN_6f1a0e00＝HSTRINGREF 按名条目取用体
    （查全局表 0x6fbe3fec 经 FUN_6f1a0a40·miss 支 Storm!#590＋FUN_6f1a0660 插入＋
    [条目+8]=哈希·替换支 #403/#507 strdup·尾 jmp 0x6f04f1c0(edx=0x6f964d7c＝
    "HSTRINGREF" 12B 标签)）；两 callee 体级沿留＝本窗铺面。
  - e0279 L823/L928：thunk 机械走链＝0x6f120682:#509（IAT 0x6f94e6b4）/
    0x6f120694:#590（IAT 0x6f94e6c0）/0x6f120628:#401（IAT 0x6f94e678）/
    0x6f1205ce:#403/0x6f120688:#507；GetOrCreate 族哈希先行＋[节点+8]:=哈希
    ＝同族机制 join。
  - e0122 L20：FUN_6f120682＝Storm!509 _strnicmp cap 0x7fffffff==0 命中协议 join。
  - e0178 L35/L89＋e0143 L20：0x6f77121f＝CRT atexit 族；CRT 桩三件套形
    （构造＋写 vt＋atexit 注册）＝e0178 IG 桩带同族；e0143 互为按位取反哨兵
    （not-eax）＝侵入链空标记惯用 join。
  - SHOREBAND-EV 轮 45：.data 零填充尾区＝运行期装载（盘面读零）坑注记沿。
  真空洞＝两原语 extent/逐站钉/装载链三体（ctor/dtor/惰建）全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-TBLPRIM-EV 节）：
  A. FUN_6f1a0a40＝[0x6f1a0a40,0x6f1a0ab3) 50 条·ret 4＝查表原语：mask==-1 早退
     →Storm!#590 哈希→hash&[this+0x24] 桶→[slot+8] 头（符号≤0＝空桶）→逐节点
     [node+8]==哈希门→#509 fold([node+0x1c],名,0x7fffffff)==0 命中返节点→
     next=[ [slot+0]加数+node+4 ] 链走。
  B. FUN_6f1a0660＝[0x6f1a0660,0x6f1a06fc) 64 条·ret 0xc（栈参 {哈希,参2,参3}·
     ecx=表）＝插入原语：mask==-1→FUN_6f1a0440 惰建→FUN_6f1a0800 保底（衰减/
     扩容）→vt+4 虚调（槽框,[ebp+0xc],[ebp+0x10]）→[this+4]加数+节点=节点内
     MRU 框→MRU 头摘链重链（空退 &this+8 哨兵）→[this+8]=新头·返节点。
  C. 装载链＝.rdata 初始化表 0x6f94f104..114 五项（本表项 0x6f94f10c→
     0x6f0055a0）→CRT 桩 0x6f0055a0 {mov ecx,0x6fbe3fec; call FUN_6f19fb80 ctor;
     push 0x6f945d40; call 0x6f77121f atexit; pop; ret}→ctor 装 vt 0x6f964d6c
     ＋节点区基 [+4]=0x14＋头框自指/取反哨兵＋零带＋[+0x24]=-1；退出侧 dtor
     0x6f945d40（SEH 0x6f8bcb84）重装 vt＋FUN_6f1a04c0(1)＋邻件两析构
     （0x6fbe4000→FUN_6f19fce0·0x6fbe3ff0→FUN_6f1a0eb0）＋[0x6fbe3ff4/ff8]
     摘链清零。
  D. 惰建 FUN_6f1a0440＝[0x6f1a0440,0x6f1a0495) 36 条＝首次插入初始化：
     [+0x24]=3（4 桶）→FUN_6f1a0cb0(&this+0x14, 4) 桶阵分配→逐 12B 槽框
     {+0=0xc 加数, +4=自指, +8=~自指}。
  E. vt 0x6f964d6c＝{+0 FUN_6f1a0550, +4 FUN_6f1a0580, +8 FUN_6f19ffd0,
     +0xc FUN_6f1a0190}＋vt+0x10＝"HSTRINGREF" 12B 标签原址（0x6f964d7c=
     vt+0x10＝轮 64 edx 钉定谳）；条目 vt 0x6f964d5c＝{0x6f1a0000,0x6f0e2170,
     0x6f1a01e0,0x6fa74e7c}；vt+4＝条目建体：Storm!#401(参3|8, tag
     0x6fb82314＝".?AUSTRINGREF@@" RTTI 名, -2, 参2+0x20) 分配→零带→
     [节点]=0x6f964d5c→桶框摘链重链（头=[slot+8] 绝对）；vt+0＝条目析构
     （内层虚调＋#403 同 tag 释放）。
  F. 条目布局（读法·逐站可溯）＝0x20B {+0 条目vt, +4 备, +8 哈希, +0xc 桶框
     反链, +0x10 桶链 next, +0x14 表框反链, +0x18 MRU next, +0x1c 串柄}＝
     双侵入链（桶内链＋全表 MRU 链）；FUN_6f1a0e00 调帧 {ecx=表, 栈=哈希,0,0}
     →[条目+8]=哈希@e2d·[条目+0x1c] 串柄替换支。
  G. census＝0x6fbe3fec 全镜像恰 6 站字面量 {0x6f0055a1/0x6f1a0dd2/0x6f1a0e04/
     0x6f1a0e20/0x6f945d64/0x6f945d6f}；FUN_6f1a0a40 E8 恰 2 站
     {0x6f1a0dd6∈转发桩, 0x6f1a0e0a∈FUN_6f1a0e00}；FUN_6f1a0660 E8 恰 3 站
     {0x6f1a089f/0x6f1a090c∈FUN_6f1a0800 邻域, 0x6f1a0e26}；FUN_6f1a0e00 E8
     恰 2 站 {0x6f13c6f5, 0x6f186afa}（后者轮 64 join）；转发桩 0x6f1a0dd0
     E8/E9/指针三通道全零＝孤桩（死代码候选）。
  H. 维护带＝FUN_6f1a0800 [0x6f1a0800,0x6f1a0889) 53 条（mask 上限 0x1fff；
     [+0x10] 衰减 −3 取整 0；桶走查 +1；>0xd → FUN_6f1a0200(2*mask+2) 扩容）
     ＋FUN_6f1a0200 [0x6f1a0200,0x6f1a042b) 208 条·FUN_6f1a0cb0
     [0x6f1a0cb0,0x6f1a0da5) 97 条·FUN_6f1a0eb0 [0x6f1a0eb0,0x6f1a0ef3) 29 条
     （通用摘链体·not-eax 哨兵协议）＝extent 级登记。

用法：python -I evidence/parsers/probe_e0281_tblprim_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-tblprim-ev.txt")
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
    w("== S1 FUN_6f1a0a40 查表原语 extent＋序言＋门 ==")
    end, cnt = body_end(img, 0x6F1A0A40)
    ok_body = end == 0x6F1A0AB3
    check("s1:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s1:count50", cnt == 50, cnt)
    ok_ret = raw_eq(img, 0x6F1A0AB0, b"\xc2\x04\x00")
    ok = []
    ok.append(pin(img, 0x6F1A0A40, "push ebp"))
    ok.append(pin(img, 0x6F1A0A44, "mov ebx, ecx"))
    ok.append(pin(img, 0x6F1A0A46, "cmp dword ptr [ebx + 0x24], -1"))
    ok.append(pin(img, 0x6F1A0A4A, "jne 0x6f1a0a53"))
    ok.append(pin(img, 0x6F1A0A4C, "xor eax, eax"))
    ok.append(pin(img, 0x6F1A0A50, "ret 4"))
    ok.append(pin(img, 0x6F1A0A55, "push dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F1A0A58, "call 0x6f120694"))
    ok.append(pin(img, 0x6F1A0A5D, "mov edi, eax"))
    ok.append(pin(img, 0x6F1A0A61, "and ecx, dword ptr [ebx + 0x24]"))
    ok.append(pin(img, 0x6F1A0A64, "lea edx, [ecx + ecx*2]"))
    ok.append(pin(img, 0x6F1A0A67, "mov ecx, dword ptr [ebx + 0x1c]"))
    ok.append(pin(img, 0x6F1A0A6A, "mov esi, dword ptr [ecx + edx*4 + 8]"))
    ok.append(pin(img, 0x6F1A0A70, "jle 0x6f1a0aa1"))
    w("  extent [0x6f1a0a40,0x6f1a0ab3) %d 条＝%s；ret 4＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  序言/门/哈希帧/桶算 14 站＝%s（mask [+0x24]==-1 早退·桶=[slot+8] 头）" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s2(img):
    w("== S2 查表原语节点门/折叠比较帧/链走/三出口 ==")
    ok = []
    ok.append(pin(img, 0x6F1A0A72, "cmp dword ptr [esi + 8], edi"))
    ok.append(pin(img, 0x6F1A0A77, "push 0x7fffffff"))
    ok.append(pin(img, 0x6F1A0A7C, "push dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F1A0A7F, "push dword ptr [esi + 0x1c]"))
    ok.append(pin(img, 0x6F1A0A82, "call 0x6f120682"))
    ok.append(pin(img, 0x6F1A0A87, "test eax, eax"))
    ok.append(pin(img, 0x6F1A0A89, "je 0x6f1a0aaa"))
    ok.append(pin(img, 0x6F1A0A96, "mov eax, dword ptr [eax + ecx*4]"))
    ok.append(pin(img, 0x6F1A0A99, "mov esi, dword ptr [eax + esi + 4]"))
    ok.append(pin(img, 0x6F1A0A9F, "jg 0x6f1a0a72"))
    ok.append(pin(img, 0x6F1A0AA3, "xor eax, eax"))
    ok.append(pin(img, 0x6F1A0AAB, "mov eax, esi"))
    ok.append(pin(img, 0x6F1A0AB0, "ret 4"))
    w("  哈希门 [node+8]/#509(cap 0x7fffffff)==0 命中/加数链 next=[slot+0]+node+4/返节点 13 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s3(img):
    w("== S3 FUN_6f1a0660 插入原语 extent＋惰建门＋vt+4 帧 ==")
    end, cnt = body_end(img, 0x6F1A0660)
    ok_body = end == 0x6F1A06FC
    check("s3:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s3:count64", cnt == 64, cnt)
    ok_ret = raw_eq(img, 0x6F1A06F9, b"\xc2\x0c\x00")
    ok = []
    ok.append(pin(img, 0x6F1A0665, "mov esi, ecx"))
    ok.append(pin(img, 0x6F1A0668, "cmp dword ptr [esi + 0x24], -1"))
    ok.append(pin(img, 0x6F1A066E, "call 0x6f1a0440"))
    ok.append(pin(img, 0x6F1A0673, "mov ebx, dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F1A067A, "and edi, dword ptr [esi + 0x24]"))
    ok.append(pin(img, 0x6F1A067D, "push edi"))
    ok.append(pin(img, 0x6F1A067E, "call 0x6f1a0800"))
    ok.append(pin(img, 0x6F1A068C, "mov eax, dword ptr [esi + 0x1c]"))
    ok.append(pin(img, 0x6F1A0692, "push dword ptr [ebp + 0x10]"))
    ok.append(pin(img, 0x6F1A0695, "mov edx, dword ptr [esi]"))
    ok.append(pin(img, 0x6F1A0697, "push dword ptr [ebp + 0xc]"))
    ok.append(pin(img, 0x6F1A069A, "lea eax, [eax + ecx*4]"))
    ok.append(pin(img, 0x6F1A06A0, "call dword ptr [edx + 4]"))
    ok.append(pin(img, 0x6F1A06A3, "mov ebx, eax"))
    ok.append(pin(img, 0x6F1A06A9, "mov edx, dword ptr [esi + 4]"))
    ok.append(pin(img, 0x6F1A06AC, "add edx, ebx"))
    ok.append(pin(img, 0x6F1A06B0, "lea edx, [esi + 8]"))
    ok.append(pin(img, 0x6F1A06B7, "je 0x6f1a06e2"))
    ok.append(pin(img, 0x6F1A06BC, "test ecx, ecx"))
    ok.append(pin(img, 0x6F1A06C0, "not ecx"))
    ok.append(pin(img, 0x6F1A06D5, "mov dword ptr [edx], 0"))
    ok.append(pin(img, 0x6F1A06E2, "mov ecx, dword ptr [esi + 8]"))
    ok.append(pin(img, 0x6F1A06E5, "mov dword ptr [edx], ecx"))
    ok.append(pin(img, 0x6F1A06EE, "mov eax, ebx"))
    ok.append(pin(img, 0x6F1A06F0, "mov dword ptr [ecx + 4], ebx"))
    ok.append(pin(img, 0x6F1A06F3, "mov dword ptr [esi + 8], edx"))
    ok.append(pin(img, 0x6F1A06F9, "ret 0xc"))
    w("  extent [0x6f1a0660,0x6f1a06fc) %d 条＝%s；ret 0xc＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  惰建门→保底→vt+4(槽框,参2,参3)→[+4]加数框→MRU 摘链重链→[+8]=新头 28 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s4(img):
    w("== S4 FUN_6f1a0e00 调帧 join（轮 64 站续钉）==")
    ok = []
    ok.append(pin(img, 0x6F1A0E03, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F1A0E09, "push ebx"))
    ok.append(pin(img, 0x6F1A0E0A, "call 0x6f1a0a40"))
    ok.append(pin(img, 0x6F1A0E17, "call 0x6f120694"))
    ok.append(pin(img, 0x6F1A0E1D, "mov esi, eax"))
    ok.append(pin(img, 0x6F1A0E1F, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F1A0E24, "push edi"))
    ok.append(pin(img, 0x6F1A0E25, "push esi"))
    ok.append(pin(img, 0x6F1A0E26, "call 0x6f1a0660"))
    ok.append(pin(img, 0x6F1A0E2B, "mov edi, eax"))
    ok.append(pin(img, 0x6F1A0E2D, "mov dword ptr [edi + 8], esi"))
    ok.append(pin(img, 0x6F1A0E30, "mov eax, dword ptr [edi + 0x1c]"))
    ok.append(pin(img, 0x6F1A0E61, "mov ecx, edi"))
    ok.append(pin(img, 0x6F1A0E63, "mov edx, 0x6f964d7c"))
    ok.append(pin(img, 0x6F1A0E6A, "jmp 0x6f04f1c0"))
    ok_boundary = raw_eq(img, 0x6F1A0E6F, b"\xcc")
    w("  查表帧/哈希/插入帧 {哈希,0,0}/[条目+8]=哈希/尾标签 jmp 15 站＝%s；尾 int3＝%s" % (
        "OK" if all(ok) else "MISMATCH", "OK" if ok_boundary else "MISMATCH"))


def run_s5(img):
    w("== S5 装载链头＝.rdata 初始化表＋CRT 桩 ==")
    ok_tbl = (u32(img, 0x6F94F104) == 0x6F005570
              and u32(img, 0x6F94F108) == 0x6F005590
              and u32(img, 0x6F94F10C) == 0x6F0055A0
              and u32(img, 0x6F94F110) == 0x6F0055E0
              and u32(img, 0x6F94F114) == 0x6F005610)
    check("s5:inittbl", ok_tbl, "rdata 0x6f94f104..114")
    ok = []
    ok.append(pin(img, 0x6F0055A0, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F0055A5, "call 0x6f19fb80"))
    ok.append(pin(img, 0x6F0055AA, "push 0x6f945d40"))
    ok.append(pin(img, 0x6F0055AF, "call 0x6f77121f"))
    ok.append(pin(img, 0x6F0055B4, "pop ecx"))
    ok.append(pin(img, 0x6F0055B5, "ret"))
    w("  .rdata 0x6f94f10c→0x6f0055a0（邻项 5570/5590/55e0/5610）＝%s" % (
        "OK" if ok_tbl else "MISMATCH"))
    w("  CRT 桩 {ctor FUN_6f19fb80＋atexit(0x6f945d40) 经 0x6f77121f（e0178/e0143 join）} 6 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s6(img):
    w("== S6 ctor FUN_6f19fb80 extent＋vt 装/节点区基/哨兵/零带 ==")
    end, cnt = body_end(img, 0x6F19FB80)
    ok_body = end == 0x6F19FBF6
    check("s6:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s6:count30", cnt == 30, cnt)
    ok = []
    ok.append(pin(img, 0x6F19FB87, "mov dword ptr [esi], 0x6f964d6c"))
    ok.append(pin(img, 0x6F19FB9A, "mov dword ptr [eax], eax"))
    ok.append(pin(img, 0x6F19FB9E, "mov dword ptr [esi + 4], 0xdddddddd"))
    ok.append(pin(img, 0x6F19FBA8, "mov dword ptr [esi + 0x14], 0"))
    ok.append(pin(img, 0x6F19FBAF, "mov dword ptr [esi + 0x18], 0"))
    ok.append(pin(img, 0x6F19FBB6, "mov dword ptr [esi + 0x1c], 0"))
    ok.append(pin(img, 0x6F19FBBD, "mov dword ptr [esi + 0x20], 0"))
    ok.append(pin(img, 0x6F19FBC4, "mov dword ptr [esi + 0x10], 0"))
    ok.append(pin(img, 0x6F19FBCB, "cmp dword ptr [esi + 4], 0x14"))
    ok.append(pin(img, 0x6F19FBD4, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F19FBDC, "mov dword ptr [esi + 4], 0x14"))
    ok.append(pin(img, 0x6F19FBED, "mov dword ptr [esi + 0x24], 0xffffffff"))
    w("  extent [0x6f19fb80,0x6f19fbf6) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  vt 0x6f964d6c 装/[+4]=0xdddddddd→0x14 节点区基/头框自指+取反哨兵/零带/+0x24=-1 12 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s7(img):
    w("== S7 dtor FUN_6f945d40 extent＋SEH＋vt 重装＋邻件析构 ==")
    end, cnt = body_end(img, 0x6F945D40)
    ok_body = end == 0x6F945DE8
    check("s7:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s7:count43", cnt == 43, cnt)
    ok_seh = pin(img, 0x6F945D45, "push 0x6f8bcb84")
    ok_ck = pin(img, 0x6F945D51, "mov eax, dword ptr [0x6fb6a774]")
    ok_vt = raw_eq(img, 0x6F945D62, bytes.fromhex("c705ec3fbe6f") + struct.pack("<I", 0x6F964D6C))
    ok = []
    ok.append(pin(img, 0x6F945D6C, "push 1"))
    ok.append(pin(img, 0x6F945D6E, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F945D7A, "call 0x6f1a04c0"))
    ok.append(pin(img, 0x6F945D7F, "mov ecx, 0x6fbe4000"))
    ok.append(pin(img, 0x6F945D84, "call 0x6f19fce0"))
    ok.append(pin(img, 0x6F945D89, "mov ecx, 0x6fbe3ff0"))
    ok.append(pin(img, 0x6F945D8E, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F945D93, "mov edx, dword ptr [0x6fbe3ff4]"))
    ok.append(pin(img, 0x6F945DC5, "mov dword ptr [0x6fbe3ff4], 0"))
    ok.append(pin(img, 0x6F945DCF, "mov dword ptr [0x6fbe3ff8], 0"))
    ok.append(pin(img, 0x6F945DE7, "ret"))
    w("  extent [0x6f945d40,0x6f945de8) %d 条＝%s；SEH 0x6f8bcb84＝%s；cookie＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_seh else "MISMATCH",
        "OK" if ok_ck else "MISMATCH"))
    w("  vt 重装 [0x6fbe3fec]=0x6f964d6c＝%s（raw c705）；FUN_6f1a04c0(1)＋邻件 0x6fbe4000/"
      "0x6fbe3ff0 析构＋[0x6fbe3ff4/ff8] 摘链清零 11 站＝%s" % (
          "OK" if ok_vt else "MISMATCH", "OK" if all(ok) else "MISMATCH"))


def run_s8(img):
    w("== S8 惰建 FUN_6f1a0440 extent＋桶阵分配＋槽框 init ==")
    end, cnt = body_end(img, 0x6F1A0440)
    ok_body = end == 0x6F1A0495
    check("s8:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s8:count36", cnt == 36, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0449, "push 4"))
    ok.append(pin(img, 0x6F1A044E, "lea ecx, [esi + 0x14]"))
    ok.append(pin(img, 0x6F1A0451, "mov dword ptr [esi + 0x24], 3"))
    ok.append(pin(img, 0x6F1A0458, "call 0x6f1a0cb0"))
    ok.append(pin(img, 0x6F1A0466, "cmp dword ptr [esi], 0xc"))
    ok.append(pin(img, 0x6F1A046D, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F1A0475, "mov dword ptr [esi], 0xc"))
    ok.append(pin(img, 0x6F1A047B, "mov dword ptr [eax], eax"))
    ok.append(pin(img, 0x6F1A047F, "mov dword ptr [esi + 8], eax"))
    ok.append(pin(img, 0x6F1A0486, "add ebx, 0xc"))
    ok.append(pin(img, 0x6F1A0489, "cmp edi, dword ptr [esi + 0x24]"))
    ok.append(pin(img, 0x6F1A0494, "ret"))
    w("  extent [0x6f1a0440,0x6f1a0495) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  [+0x24]=3(4 桶)→FUN_6f1a0cb0(&+0x14,4)→逐槽 {+0=0xc,+4=自指,+8=~自指} 12 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s9(img):
    w("== S9 vt 0x6f964d6c＋HSTRINGREF 标签原址＋条目 vt ==")
    ok_vt = (u32(img, 0x6F964D6C) == 0x6F1A0550
             and u32(img, 0x6F964D70) == 0x6F1A0580
             and u32(img, 0x6F964D74) == 0x6F19FFD0
             and u32(img, 0x6F964D78) == 0x6F1A0190)
    check("s9:vtslots", ok_vt, "vt+0..+c")
    ok_tag = raw_eq(img, 0x6F964D7C, b"HSTRINGREF\x00\x00")
    ok_entry = (u32(img, 0x6F964D5C) == 0x6F1A0000
                and u32(img, 0x6F964D60) == 0x6F0E2170
                and u32(img, 0x6F964D64) == 0x6F1A01E0
                and u32(img, 0x6F964D68) == 0x6FA74E7C)
    check("s9:entryvt", ok_entry, "0x6f964d5c slots")
    w("  vt+0..+c＝{FUN_6f1a0550, FUN_6f1a0580, FUN_6f19ffd0, FUN_6f1a0190}＝%s" % (
        "OK" if ok_vt else "MISMATCH"))
    w("  vt+0x10＝0x6f964d7c＝\"HSTRINGREF\" 12B 标签原址（轮 64 edx 钉定谳）＝%s %s" % (
        "OK" if ok_tag else "MISMATCH", img.r(0x6F964D7C, 12).hex()))
    w("  条目 vt 0x6f964d5c＝{0x6f1a0000, 0x6f0e2170, 0x6f1a01e0, 0x6fa74e7c}＝%s" % (
        "OK" if ok_entry else "MISMATCH"))


def run_s10(img):
    w("== S10 vt+4 条目建体 FUN_6f1a0580 extent＋#401 帧＋条目 vt 装 ==")
    end, cnt = body_end(img, 0x6F1A0580)
    ok_body = end == 0x6F1A0652
    check("s10:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s10:count78", cnt == 78, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0589, "or eax, 8"))
    ok.append(pin(img, 0x6F1A0592, "push 0x6fb82314"))
    ok.append(pin(img, 0x6F1A0597, "add eax, 0x20"))
    ok.append(pin(img, 0x6F1A059B, "call 0x6f120628"))
    ok.append(pin(img, 0x6F1A05D3, "mov dword ptr [esi], 0x6f964d5c"))
    ok.append(pin(img, 0x6F1A05D9, "mov edx, dword ptr [ebx]"))
    ok.append(pin(img, 0x6F1A05DB, "add edx, esi"))
    ok.append(pin(img, 0x6F1A05DF, "xor esi, esi"))
    ok.append(pin(img, 0x6F1A05E1, "lea edx, [ebx + 4]"))
    ok.append(pin(img, 0x6F1A0634, "ret 0xc"))
    ok.append(pin(img, 0x6F1A064F, "ret 0xc"))
    tag = img.cstr(0x6FB82314, 40)
    ok_tag = tag == ".?AUSTRINGREF@@"
    check("s10:tag", ok_tag, tag)
    w("  extent [0x6f1a0580,0x6f1a0652) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  #401(参3|8, tag 0x6fb82314, -2, 参2+0x20)→零带→[节点]=0x6f964d5c→桶框摘链重链＝%s" % (
        "OK" if all(ok) else "MISMATCH"))
    w("  分配 tag 0x6fb82314＝%r＝%s（条目类型＝STRINGREF）" % (tag, "OK" if ok_tag else "MISMATCH"))


def run_s11(img):
    w("== S11 vt+0 条目析构 FUN_6f1a0550 extent＋#403 同 tag 释放 ==")
    end, cnt = body_end(img, 0x6F1A0550)
    ok_body = end == 0x6F1A0573
    check("s11:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s11:count16", cnt == 16, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0554, "mov esi, dword ptr [ebp + 8]"))
    ok.append(pin(img, 0x6F1A0559, "push 0"))
    ok.append(pin(img, 0x6F1A055D, "call dword ptr [eax]"))
    ok.append(pin(img, 0x6F1A0563, "push 0x6fb82314"))
    ok.append(pin(img, 0x6F1A0569, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F1A0570, "ret 4"))
    w("  extent [0x6f1a0550,0x6f1a0573) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  内层虚调(flag 0)＋#403(节点, tag 0x6fb82314, -2, 0) 6 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s12(img):
    w("== S12 thunk/IAT 五槽（e0279 L928 join）＋stpl.h ==")
    ok = []
    ok.append(raw_eq(img, 0x6F120682, bytes.fromhex("ff25b4e6946f")))
    ok.append(raw_eq(img, 0x6F120694, bytes.fromhex("ff25c0e6946f")))
    ok.append(raw_eq(img, 0x6F1205CE, bytes.fromhex("ff25c8e5946f")))
    ok.append(raw_eq(img, 0x6F120688, bytes.fromhex("ff25b8e6946f")))
    ok.append(raw_eq(img, 0x6F120628, bytes.fromhex("ff2578e6946f")))
    ok_iat = (u32(img, 0x6F94E6B4) == 0x800001FD
              and u32(img, 0x6F94E6C0) == 0x8000024E
              and u32(img, 0x6F94E5C8) == 0x80000193
              and u32(img, 0x6F94E6B8) == 0x800001FB
              and u32(img, 0x6F94E678) == 0x80000191)
    s = img.cstr(0x6F9518FC, 90)
    ok_s = s.endswith("Storm\\H\\stpl.h")
    check("s12:stplh", ok_s, s)
    w("  thunk 0x6f120682=#509/0x6f120694=#590/0x6f1205ce=#403/0x6f120688=#507/"
      "0x6f120628=#401＝%s" % ("OK" if all(ok) else "MISMATCH"))
    w("  IAT 0x6f94e6b4=0x800001fd/0x6f94e6c0=0x8000024e/0x6f94e5c8=0x80000193/"
      "0x6f94e6b8=0x800001fb/0x6f94e678=0x80000191＝%s" % ("OK" if ok_iat else "MISMATCH"))
    w("  stpl.h 串 0x6f9518fc＝%s" % ("OK" if ok_s else "MISMATCH"))


def run_s13(img):
    w("== S13 census＝0x6fbe3fec 六站＋caller 谱＋转发桩孤桩三通道 ==")
    needle = struct.pack("<I", 0x6FBE3FEC)
    d = img.data
    hits = []
    i = 0
    while True:
        i = d.find(needle, i)
        if i < 0:
            break
        va = None
        for name, v, _vs, ra, _rs in img.secs:
            if ra <= i < ra + _rs:
                va = v + (i - ra)
                break
        hits.append(va)
        i += 1
    want_hits = [0x6F0055A1, 0x6F1A0DD2, 0x6F1A0E04, 0x6F1A0E20, 0x6F945D64, 0x6F945D6F]
    ok_cen = hits == want_hits
    check("s13:census6", ok_cen, str([hex(x) for x in hits]))
    e8a, e9a = e89_census(img, 0x6F1A0A40)
    e8i, e9i = e89_census(img, 0x6F1A0660)
    e8e, e9e = e89_census(img, 0x6F1A0E00)
    ok_a = e8a == [0x6F1A0DD6, 0x6F1A0E0A] and not e9a
    ok_i = e8i == [0x6F1A089F, 0x6F1A090C, 0x6F1A0E26] and not e9i
    ok_e = e8e == [0x6F13C6F5, 0x6F186AFA] and not e9e
    check("s13:callers_a40", ok_a, str([hex(x) for x in e8a]))
    check("s13:callers_660", ok_i, str([hex(x) for x in e8i]))
    check("s13:callers_e00", ok_e, str([hex(x) for x in e8e]))
    e8s, e9s = e89_census(img, 0x6F1A0DD0)
    ptr_hits = []
    j = 0
    while True:
        j = d.find(struct.pack("<I", 0x6F1A0DD0), j)
        if j < 0:
            break
        va = None
        for name, v, _vs, ra, _rs in img.secs:
            if ra <= j < ra + _rs:
                va = v + (j - ra)
                break
        ptr_hits.append(va)
        j += 1
    ok_stub = not e8s and not e9s and not ptr_hits
    check("s13:stub_orphan", ok_stub,
          "E8 %s E9 %s ptr %s" % ([hex(x) for x in e8s], [hex(x) for x in e9s],
                                  [hex(x) for x in ptr_hits]))
    ok = []
    ok.append(pin(img, 0x6F1A0DD1, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F1A0DD6, "call 0x6f1a0a40"))
    ok.append(pin(img, 0x6F1A0DDF, "mov eax, dword ptr [eax + 0x1c]"))
    ok.append(pin(img, 0x6F1A0DE3, "xor eax, eax"))
    w("  0x6fbe3fec 全镜像恰 6 站＝%s" % ("OK" if ok_cen else "MISMATCH"))
    w("  FUN_6f1a0a40 E8 恰 2 站＝%s；FUN_6f1a0660 E8 恰 3 站＝%s；FUN_6f1a0e00 E8 恰 2 站＝%s" % (
        "OK" if ok_a else "MISMATCH", "OK" if ok_i else "MISMATCH",
        "OK" if ok_e else "MISMATCH"))
    w("  转发桩 0x6f1a0dd0 E8/E9/指针三通道全零＝孤桩（死代码候选）＝%s；体 4 站＝%s" % (
        "OK" if ok_stub else "MISMATCH", "OK" if all(ok) else "MISMATCH"))


def run_s14(img):
    w("== S14 维护带 extent＋衰减/扩容钉 ==")
    end8, cnt8 = body_end(img, 0x6F1A0800)
    ok8 = end8 == 0x6F1A0889 and cnt8 == 53
    check("s14:ensure", ok8, "end %s cnt %d" % (hex(end8), cnt8))
    ok = []
    ok.append(pin(img, 0x6F1A0809, "cmp edi, 0x1fff"))
    ok.append(pin(img, 0x6F1A081B, "cmp eax, 3"))
    ok.append(pin(img, 0x6F1A0820, "add eax, -3"))
    ok.append(pin(img, 0x6F1A0846, "cmp dword ptr [edx + 0x10], 0xd"))
    ok.append(pin(img, 0x6F1A0868, "lea eax, [edi*2 + 2]"))
    ok.append(pin(img, 0x6F1A0879, "call 0x6f1a0200"))
    end20, cnt20 = body_end(img, 0x6F1A0200)
    endcb, cntcb = body_end(img, 0x6F1A0CB0)
    endeb, cnteb = body_end(img, 0x6F1A0EB0)
    ok20 = end20 == 0x6F1A042B and cnt20 == 208
    okcb = endcb == 0x6F1A0DA5 and cntcb == 97
    okeb = endeb == 0x6F1A0EF3 and cnteb == 29
    check("s14:grow", ok20, "end %s cnt %d" % (hex(end20), cnt20))
    check("s14:slotalloc", okcb, "end %s cnt %d" % (hex(endcb), cntcb))
    check("s14:unlink", okeb, "end %s cnt %d" % (hex(endeb), cnteb))
    w("  FUN_6f1a0800 [0x6f1a0800,0x6f1a0889) %d 条＝%s；钉 {0x1fff 上限/衰减 −3 取整/"
      ">0xd 扩容/FUN_6f1a0200(2*mask+2)} 6 站＝%s" % (
          cnt8, "OK" if ok8 else "MISMATCH", "OK" if all(ok) else "MISMATCH"))
    w("  extent 级：FUN_6f1a0200 [0x6f1a0200,0x6f1a042b) %d 条＝%s；FUN_6f1a0cb0 "
      "[0x6f1a0cb0,0x6f1a0da5) %d 条＝%s；FUN_6f1a0eb0 [0x6f1a0eb0,0x6f1a0ef3) %d 条＝%s" % (
          cnt20, "OK" if ok20 else "MISMATCH",
          cntcb, "OK" if okcb else "MISMATCH",
          cnteb, "OK" if okeb else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_tblprim_ev.py [--write|--check]")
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
    run_s12(img)
    run_s13(img)
    run_s14(img)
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
