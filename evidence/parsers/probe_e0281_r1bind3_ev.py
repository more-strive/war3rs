# -*- coding: utf-8 -*-
r"""E-0281 R1 模型绑定真链（2026-12-16，音频线轮 63 AUDIO-R1BIND3-EV·续棒 2 上限；
消费轮 62 沿留①；零桥 capstone＋PE 直读）。

任务面＝FUN_6f33def0 体级＋desc+0x2c/0x30 句柄对业务名（模型绑定真链精化）。

查库先行（零 REA job·命中即引用）：
  - e0281 E0281-R1BIND2-EV 节（轮 62·1ddd4420）：绑定走 desc+0x2c/0x30 句柄对
    →FUN_6f050d00→FUN_6f33def0 链＝精化沿留＝本窗闭。
  - e0279 L41/L158：FUN_6f33def0＝三跳转发（FUN_6f186a90 内容安装＋FUN_6f186d30
    回调安装＋FUN_6f3393e0 替换纹理调用点·ret 0x18）＋链形勘误（AnimKind/
    AnimSub/AnimAttach＝叶单例取表器·FUN_6f18e390＋标签注册器）；e0302 L682：
    FUN_6f186d30 站 0x6f33df0c EDX=[ebp+0x1c] 参数化 join。
  - e0076 L3：0x6f952f7c＝RCString::vftable；e0294 L127：FUN_6f051310＝
    RCString 空串构造（空头 0x6f952f7c）读法＝本窗升格赋值原语（intern 形）；
    e0338 L580/L867：FUN_6f050d00＝jmp FUN_6f0516f0 thunk 在档。
  - e0340 增补②：FUN_6f3247b0＝六非查表体之一（getter 族语境）；e0340 L106：
    FUN_6f3247b0/thunk_FUN_6f0516f0/Ordinal_509 门语境在档＝本窗键值正名
    （键串 0x6f98a92c＝"modelPath"）。
  - e0332 ⑦：精灵旗 0x400000 构造位（FUN_6f180800 |0x400000）＝FUN_6f186a90
    门 [精灵+0x28]&0x400000 join。
  真空洞＝FUN_6f33def0 六栈参垫栈形/FUN_6f0516f0 微体/FUN_6f051310 intern 双支/
  FUN_6f3247b0 键值/FUN_6f186a90 edx 消费/块+0x2c 赋值站全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-R1BIND3-EV 节）：
  A. FUN_6f33def0＝48B 转发壳（[0x6f33def0,0x6f33df20) ret 0x18·六栈参）＝
     FUN_6f186a90(ecx=精灵, 栈 a..d)（站 0x6f33df02·内容安装）＋FUN_6f186d30
     (ecx=精灵, edx=[ebp+0x1c])（站 0x6f33df0c·回调安装＝e0302 join）＋
     FUN_6f3393e0(ecx=精灵, edx=[ebp+0x18])（站 0x6f33df16·替换纹理调用点）
     ——本体零 edx 消费＝edx 穿透至 FUN_6f186a90。E8 caller 恰 12 站 11 容器
     ＝{FUN_6f6a0b10/FUN_6f6a0d80/FUN_6f6a0f60（attach 三体）＋glue 带
     0x6f2e8b40/2e8c40/367040×2/3671c0/36d870/3af380/3b2ce0/3b3370}。
  B. FUN_6f6a0d80 绑定尾垫栈形＝五调用全不弹栈：FUN_6f35a2f0(desc+0x18,
     精灵, 0x6f765130)→AnimKind 7730→AnimSub 7760→AnimAttach 7700（push 链）
     →FUN_6f050d00(&块+0x2c)（其前 push eax 留栈）⇒ FUN_6f33def0 六栈参
     {attach,sub,kind,旗算,精灵,0x6f765130} 恰由五垫+自身平衡（ret 0x18）。
  C. FUN_6f050d00＝jmp 0x6f0516f0（e9 eb 09 00 00·e0338 join）；FUN_6f0516f0
     ＝14B 微体＝`mov eax,[ecx+8]; test; je→0; mov eax,[eax+0x1c]`＝
     RCString{vt@0,?@4,node@+8}→[node+0x1c] char* getter（败返 0）。
  D. FUN_6f051310＝88B RCString intern 赋值原语（thiscall &str·arg 栈参）＝
     arg==0 支：[0x6fb59850] 计数＋旧 node vt+8 释放＋[str+8]=0x6fb5984c
     （空串单例·e0294 join）；arg≠0 支：FUN_6f051620→FUN_6f0510b0 intern→
     [node+4]++＋旧释放＋[str+8]=new；ret 4。
  E. FUN_6f3247b0＝19B 无参全局键查表 getter＝`mov edx,0x6f98a92c; call
     FUN_6f327020`（gameplay-var 表·FUN_6f17a710 哈希·表基 [0x6fbe6130]/
     掩码 [0x6fbe6138]）→败返 0／胜返 [eax+0x34]（RCString 值）＝键串
     **"modelPath"**（cstr 0x6f98a92c 字节钉）。
  F. 块+0x2c 业务名＝**modelPath RCString**：FUN_6f638010 块 ctor 空构造
     {vt 0x6f952f7c@2c,0@30,0@34}＋FUN_6f051310(0) 空串；FUN_6f65aea0 站
     0x6f65b0f6 `call FUN_6f3247b0`→0x6f65b0fb push eax→0x6f65b0fc
     `lea ecx,[ebx+0x2c]`→0x6f65b0ff `call FUN_6f051310`＝intern 赋值
     （pre-delta·ebxΔ=0＝块+0x2c 实位）；FUN_6f6a0d80 头门 0x6f6a0d97
     FUN_6f050d00(&块+0x2c)→0x6f6a0db5 `test edi,edi` 非空才走绑定尾。
  G. 模型绑定真链定谳＝FUN_6f186a90 头 `mov edi,edx`（站 0x6f186ab8·edx
     消费实证＝modelPath 串）＋门 {精灵+0x28]&0x400000（e0332 构造旗 join）/
     [精灵+0x20]/[精灵+0x74] js}＝内容安装消费 modelPath；FUN_6f35a2f0＝
     旗算小体（FUN_6f023e00(7)/FUN_6f023ed0·返 {8|0x200} 旗·业务名沿留）。

用法：python -I evidence/parsers/probe_e0281_r1bind3_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r1bind3-ev.txt")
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


def cstr(img, va, cap=40):
    o = img.off(va)
    if o is None:
        return b""
    b = img.data[o:o + cap]
    z = b.find(b"\x00")
    return b[:z if z >= 0 else cap]


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append((tva + (i - tra), "E8" if op == 0xE8 else "E9"))
    return hits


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


def body_end(img, va, cap=0x400):
    d = img.data
    o = img.off(va)
    code = d[o:o + cap]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    end = va
    for i in md.disasm(code, va):
        end = i.address + i.size
        if i.mnemonic.startswith("ret"):
            no = img.off(i.address) + i.size
            nxt = d[no:no + 8]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
        if i.address - va > cap - 16:
            break
    return end


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 FUN_6f33def0 转发壳（六栈参·edx 穿透）==")
    end = body_end(img, 0x6F33DEF0)
    ok_body = end == 0x6F33DF20
    check("s1:body", ok_body, hex(end))
    raw = img.r(0x6F33DF1D, 3)
    ok_ret = raw == b"\xc2\x18\x00"
    check("s1:ret0x18", ok_ret, raw.hex())
    st = dict()
    for a, t, sz, bs in lin(img, 0x6F33DEF0, end):
        if bs[0] == 0xE8 and sz == 5:
            rel = struct.unpack_from("<i", bs, 1)[0]
            st[a] = a + 5 + rel
    ok_st = (st.get(0x6F33DF02) == 0x6F186A90 and st.get(0x6F33DF0C) == 0x6F186D30
             and st.get(0x6F33DF16) == 0x6F3393E0)
    check("s1:three", ok_st, str({hex(k): hex(v) for k, v in st.items()}))
    ok_1 = pin(img, 0x6F33DF07, "mov edx, dword ptr [ebp + 0x1c]")
    ok_2 = pin(img, 0x6F33DF11, "mov edx, dword ptr [ebp + 0x18]")
    ok_3 = pin(img, 0x6F33DEF7, "mov esi, ecx")
    cs = e89_census(img, 0x6F33DEF0)
    ok_n = len(cs) == 12
    check("s1:callers", ok_n, "n=%d" % len(cs))
    has_attach = all(any(a0 <= a < a1 for a, k in cs if k == "E8")
                     for a0, a1 in ((0x6F6A0B10, 0x6F6A0D80), (0x6F6A0D80, 0x6F6A0F60),
                                    (0x6F6A0F60, 0x6F6A1230)))
    check("s1:attach3", has_attach, "")
    w("  48B [0x6f33def0,0x6f33df20) ret 0x18（c2 18 00）＝%s；三站 {6f186a90@"
      "f02 内容安装/6f186d30@f0c 回调安装〔e0302 EDX=[ebp+0x1c] join〕/6f3393e0"
      "@f16 替换纹理}＝%s；本体零 edx 消费＝%s（edx 穿透至 FUN_6f186a90）" % (
          "OK" if ok_body and ok_ret else "MISMATCH",
          "OK" if ok_st else "MISMATCH", "OK" if ok_1 and ok_2 and ok_3
          else "MISMATCH"))
    w("  E8 caller 恰 12 站 11 容器＝%s·attach 三体全在 {FUN_6f6a0b10/FUN_6f6a0d80"
      "/FUN_6f6a0f60}＝%s（余 glue 带 0x6f2e/36/3a/3b 八容器）" % (
          "OK" if ok_n else "MISMATCH", "OK" if has_attach else "MISMATCH"))


def run_s2(img):
    w("== S2 FUN_6f050d00 thunk＋FUN_6f0516f0 微体 ==")
    raw = img.r(0x6F050D00, 5)
    ok_t = raw == b"\xe9\xeb\x09\x00\x00"
    check("s2:thunk", ok_t, raw.hex())
    ok_1 = pin(img, 0x6F0516F0, "mov eax, dword ptr [ecx + 8]")
    ok_2 = pin(img, 0x6F0516F7, "mov eax, dword ptr [eax + 0x1c]")
    ok_3 = pin(img, 0x6F0516FB, "xor eax, eax")
    end = body_end(img, 0x6F0516F0)
    ok_body = end == 0x6F0516FE
    check("s2:body", ok_body, hex(end))
    w("  FUN_6f050d00＝jmp 0x6f0516f0（e9 eb 09 0000·e0338 join）＝%s；"
      "FUN_6f0516f0 14B＝%s＝`mov eax,[ecx+8]→[x+0x1c]`＝RCString{vt@0,?@4,"
      "node@+8}→char* getter（败返 0）＝%s" % (
          "OK" if ok_t else "MISMATCH", "OK" if ok_body else "MISMATCH",
          "OK" if ok_1 and ok_2 and ok_3 else "MISMATCH"))


def run_s3(img):
    w("== S3 FUN_6f051310 RCString intern 赋值原语 ==")
    end = body_end(img, 0x6F051310)
    ok_body = end == 0x6F051368
    check("s3:body", ok_body, hex(end))
    ok_1 = pin(img, 0x6F05131E, "inc dword ptr [0x6fb59850]")
    ok_2 = pin(img, 0x6F051331, "mov dword ptr [esi + 8], 0x6fb5984c")
    ok_3 = pin(img, 0x6F05133D, "call 0x6f051620")
    ok_4 = pin(img, 0x6F051345, "call 0x6f0510b0")
    ok_5 = pin(img, 0x6F051350, "inc dword ptr [edi + 4]")
    ok_6 = pin(img, 0x6F05135F, "mov dword ptr [esi + 8], edi")
    ok_7 = pin(img, 0x6F051365, "ret 4")
    w("  88B [0x6f051310,0x6f051368) ret 4＝%s；arg==0 支＝[0x6fb59850] 计数@1e＋"
      "[str+8]=0x6fb5984c 空串单例@31（e0294 空串构造 join）＝%s；arg≠0 支＝"
      "FUN_6f051620@3d＋FUN_6f0510b0 intern@45＋[node+4]++@50＋[str+8]=new@5f"
      "＝%s" % ("OK" if ok_body and ok_7 else "MISMATCH",
                "OK" if ok_1 and ok_2 else "MISMATCH",
                "OK" if ok_3 and ok_4 and ok_5 and ok_6 else "MISMATCH"))


def run_s4(img):
    w("== S4 FUN_6f3247b0 无参键查表 getter＝modelPath ==")
    end = body_end(img, 0x6F3247B0)
    ok_body = end == 0x6F3247C3
    check("s4:body", ok_body, hex(end))
    raw = img.r(0x6F3247B0, 5)
    ok_edx = raw == b"\xba\x2c\xa9\x98\x6f"
    check("s4:key", ok_edx, raw.hex())
    ok_1 = pin(img, 0x6F3247B5, "call 0x6f327020")
    ok_2 = pin(img, 0x6F3247BF, "mov eax, dword ptr [eax + 0x34]")
    s = cstr(img, 0x6F98A92C)
    ok_str = s == b"modelPath"
    check("s4:str", ok_str, s)
    ok_t = pin(img, 0x6F32702F, "call 0x6f17a710")
    ok_t2 = pin(img, 0x6F327036, "mov eax, dword ptr [0x6fbe6138]")
    ok_t3 = pin(img, 0x6F327040, "mov ecx, dword ptr [0x6fbe6130]")
    w("  19B [0x6f3247b0,0x6f3247c3)＝%s；edx=0x6f98a92c（ba 2c a9 98 6f）→"
      "FUN_6f327020@b5→败 ret@be／胜 [eax+0x34]@bf＝%s；键串 cstr(0x6f98a92c)"
      "=%r＝%s" % ("OK" if ok_body else "MISMATCH",
                   "OK" if ok_1 and ok_2 else "MISMATCH", s,
                   "OK" if ok_str else "MISMATCH"))
    w("  FUN_6f327020＝gameplay-var 表 getter（FUN_6f17a710 哈希@2f·表基 "
      "[0x6fbe6130]@40/掩码 [0x6fbe6138]@36·键域 [x+0x18]）＝%s" % (
          "OK" if ok_t and ok_t2 and ok_t3 else "MISMATCH"))


def run_s5(img):
    w("== S5 块+0x2c modelPath 赋值站（FUN_6f65aea0 pre-delta）==" )
    ok_1 = pin(img, 0x6F65B0F6, "call 0x6f3247b0")
    ok_2 = pin(img, 0x6F65B0FB, "push eax")
    ok_3 = pin(img, 0x6F65B0FC, "lea ecx, [ebx + 0x2c]")
    ok_4 = pin(img, 0x6F65B0FF, "call 0x6f051310")
    ok_pre = 0x6F65B0FF < 0x6F65B139
    check("s5:predelta", ok_pre, "")
    ok_5 = pin(img, 0x6F65B139, "add ebx, 0xa0")
    w("  FUN_6f65aea0 站 0x6f65b0f6 FUN_6f3247b0()→push eax@fb→lea ecx,"
      "[ebx+0x2c]@fc→FUN_6f051310@ff＝%s（pre-delta ebxΔ=0＝块+0x2c 实位·"
      "add ebx,0xa0@139 在后）＝%s＝modelPath intern 赋值（FUN_6f638010 空构造"
      "{vt 0x6f952f7c@2c,0@30,0@34}＋FUN_6f051310(0) 空串前置·轮 62 在档）" % (
          "OK" if ok_1 and ok_2 and ok_3 and ok_4 else "MISMATCH",
          "OK" if ok_pre and ok_5 else "MISMATCH"))


def run_s6(img):
    w("== S6 FUN_6f6a0d80 绑定尾（垫栈形复钉）==")
    ok_1 = pin(img, 0x6F6A0D97, "call 0x6f050d00")
    ok_2 = pin(img, 0x6F6A0DB5, "test edi, edi")
    ok_3 = pin(img, 0x6F6A0DC0, "push 0x6f765130")
    ok_4 = pin(img, 0x6F6A0DD9, "push eax")
    ok_5 = pin(img, 0x6F6A0DE3, "call 0x6f050d00")
    ok_6 = pin(img, 0x6F6A0DEB, "mov edx, eax")
    ok_7 = pin(img, 0x6F6A0DED, "call 0x6f33def0")
    ok_8 = pin(img, 0x6F6A0DB7, "je 0x6f6a0f4b")
    w("  头门 0x6f6a0d97 FUN_6f050d00(&块+0x2c)→test edi,edi@b5→je 0x6f6a0f4b"
      "@b7（空串跳尾）＝%s；垫栈形 push 0x6f765130@c0＋push eax 链（35a2f0→"
      "7730→7760→7700 五不弹栈）＋0x6f6a0de3 FUN_6f050d00（其前 push eax 留栈）"
      "→mov edx,eax@eb→call FUN_6f33def0@ed＝%s＝六栈参 {attach,sub,kind,旗算,"
      "精灵,0x6f765130} 恰平衡（ret 0x18）" % (
          "OK" if ok_1 and ok_2 and ok_8 else "MISMATCH",
          "OK" if ok_3 and ok_4 and ok_5 and ok_6 and ok_7 else "MISMATCH"))


def run_s7(img):
    w("== S7 FUN_6f186a90 edx 消费实证＋FUN_6f35a2f0 旗算 ==")
    ok_1 = pin(img, 0x6F186AB8, "mov edi, edx")
    ok_2 = pin(img, 0x6F186ABA, "mov dword ptr [ebp - 0x10], edi")
    ok_3 = pin(img, 0x6F186ABF, "test dword ptr [ebx + 0x28], 0x400000")
    ok_4 = pin(img, 0x6F186ACF, "mov edx, dword ptr [ebx + 0x74]")
    ok_5 = pin(img, 0x6F35A2FB, "push 7")
    ok_6 = pin(img, 0x6F35A2FD, "call 0x6f023e00")
    ok_7 = pin(img, 0x6F35A304, "call 0x6f023ed0")
    w("  FUN_6f186a90 头 mov edi,edx@ab8→[ebp-0x10]=edi@ba＝edx 消费实证＝%s"
      "（modelPath 串入内容安装）；门 {[精灵+0x28]&0x400000@bf（e0332 构造旗 "
      "join）/[精灵+0x20]@c8/[精灵+0x74] js@cf}＝%s" % (
          "OK" if ok_1 and ok_2 else "MISMATCH",
          "OK" if ok_3 and ok_4 else "MISMATCH"))
    w("  FUN_6f35a2f0＝旗算小体（FUN_6f023e00(7,&out)@fd＋FUN_6f023ed0@304·"
      "返 {8|0x200} 旗·业务名沿留）＝%s" % (
          "OK" if ok_5 and ok_6 and ok_7 else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_r1bind3_ev.py [--write|--check]")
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
