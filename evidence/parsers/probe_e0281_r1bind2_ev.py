# -*- coding: utf-8 -*-
r"""E-0281 R1 挂接域余面（2026-12-16，音频线轮 62 AUDIO-R1BIND2-EV·续棒 1；
消费轮 61 沿留①②；零桥 capstone＋PE 直读）。

任务面＝R1 挂接站域余面两件：
  ①FUN_6f6b5890／FUN_6f6bb630（FUN_6f6a0d80 建精灵另两宿主）体级
  ②FUN_6f1850d0 建精灵工厂体级＋desc+0x20 填充源

查库先行（零 REA job·命中即引用）：
  - e0281 增补 E0281-R1BIND-EV 节（轮 61·8370be21）：建精灵链
    FUN_6f66c930@ca86→FUN_6f634ef0@6f634f2a→FUN_6f6a0d80@dad→
    FUN_6f1850d0(desc+0x20)→[unit+0x28]；FUN_6f6a0d80 caller 恰 3 站
    {0x6f6b589b∈FUN_6f6b5890/0x6f6bb785∈FUN_6f6bb630 沿留}。
  - e0332 L28：建精灵体 FUN_6f6a0d80＝挂件族槽 +0x78·106 表共用含 CUnit；
    e0332 ⑦ 精灵旗标 0x03440007；换模型体 FUN_6f6a0f60 槽 +0x7c。
  - e0250 L872：FUN_6f6b57d0（CMissileBounce vt+0xc0 点发射）＝
    「FUN_6f6b5890(req) 拷贝发射请求」读法在档＝本窗体级升格（拷贝外另有
    建精灵/'+agl' 门/回调登记三面）。
  - e0149 L30：CSpriteMini_ ctor FUN_6f180770 全库恰 3 引用＝
    {0x6f180173 桩/0x6f185171（FUN_6f1850d0 内 ECX==0 支）/0x6f1852e6}＝
    本窗 join；e0129 L17：FUN_6f2c2720=FUN_6f1850d0+FUN_6f33e550 懒单例；
    e0297 L236：FUN_6f0bf350 shim「FUN_6f1850d0()（精灵池柄）」读法在档；
    e0166 L98：菜单尾链 FUN_6f1850d0/FUN_6f33e550 精灵链在档。
  - e0336 L223/L225/L411/L412：FUN_6f65aea0＝记录装载体（块基=ebx·
    [ebx+0x184/0x188] fstp 两站在档）；FUN_6f638010（块 ctor）「只填
    +0x14..0x54」读法在档＝本窗字节级升格（含 [块+0x20]=1 缺省钉）；
    e0340 增补②：FUN_6f65aea0 getter 族 68 体＝哈希查表包装体
    （FUN_6f64c5f0→node+0x218 在档＝块+0x1c 源链 join）。
  - e0340 L63：'+agl' 门＋FUN_6f037350 双句柄读法在档（FUN_6f3bb8c0 语境）。
  真空洞＝FUN_6f6b5890/FUN_6f6bb630 两体级·FUN_6f1850d0 双池全形·块+0x20
  源链（ctor 缺省/装载体零写）全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-R1BIND2-EV 节）：
  A. FUN_6f6b5890＝弹道请求装配体（221B [0x6f6b5890,0x6f6b596d) ret 4·
     thiscall this=弹道对象·arg=源请求模板 edi）＝站 0x6f6b589b
     FUN_6f6a0d80(this,edi) 建弹道精灵 [this+0x28]（attach 族体跨对象复用）
     →[edi+0x38] 经 FUN_6f037350 解析→[x+0xc]=='+agl'（0x2b61676c）门→
     [x+0x14]/[x+0x18]→[this+0x2c]/[this+0x30]（败→−1/−1）→[edi+0x3c/0x40]→
     [this+0x38/0x3c]→三子对象引用计数搬运（vt[0] add·edi+0x44/48/4c→
     this+0x40/48/50）→[edi+0x54/58/60]→[this+0x58/5c/60]→FUN_6f6b8a40
     ([edi+0x38])→[edi+0x5c]≠0→[this+0x20]|=2→FUN_6f186f80(精灵,7,1)→
     FUN_6f18ecb0(0x6f6b7cf0,this,1) 回调登记；E8 caller 恰 3＝
     {0x6f6b57df∈FUN_6f6b57d0（点发射·e0250 join）,0x6f6b597e∈FUN_6f6b5970,
     0x6f6b5a4e∈FUN_6f6b5a40}。
  B. FUN_6f6bb630＝0x6f6b 带弹道重铸体（468B [0x6f6bb630,0x6f6bb804)
     ret 0x1c·SEH handler 0x6f9302bb）＝栈组 desc 块 {−0x70=[arg1]（模型
     引用域拷自 arg1 首字段）/−0x6c=[arg2]/−0x68=[arg3]/−0x64=[arg4]/
     −0x60=1.0f/−0x5c=−1/−0x48=[arg6]}→vt+0xac 门→vt+0xb0 位置→
     FUN_6f03f020/FUN_6f03b720→[this+0x94..0x9c] 位置拷→站 0x6f6bb785
     FUN_6f6a0d80(this,&栈块) 建 [this+0x28]→FUN_6f186f80(精灵,7,1)→
     FUN_6f184f00(精灵,0,0)→FUN_6f03edc0(this+0x84)＋FUN_6f03f350 门臂→
     FUN_6f6bc120(this,[arg5])→FUN_6f050a40 尾；caller 恰 2＝{E9 0x6f6bb3e4∈
     FUN_6f6bb3e0, E8 0x6f6bb437∈FUN_6f6bb3f0}。
  C. FUN_6f1850d0＝双池精灵工厂（218B [0x6f1850d0,0x6f1851aa) ret·SEH
     handler 0x6f8bb811）＝ECX 仅作池分支键：≠0→FUN_6f04d150(ecx=池
     0x6fbe3d88,0,TD 0x6f964830)→FUN_6f180800 ctor→[esi]=vt 0x6f96485c→
     FUN_6f04f1c0(esi,TD)；==0→池 0x6fbe3d9c/TD 0x6f964948/FUN_6f180770
     ctor（e0149 CSpriteMini_ join）/vt 0x6f9648d4；分配败→返 0。模型引用
     不经本体入精灵（模型绑定=desc+0x2c/0x30 句柄对→FUN_6f050d00 解析→
     FUN_6f33def0(精灵,对象) 链＝FUN_6f6a0d80 内·精化沿留）。E8 caller 恰
     33 站 26 容器 {FUN_6f6a0d80/FUN_6f6a0f60（创建与换模型路）/0x6f36·0x38·
     0x3b glue 带/FUN_6f2c2720（e0129）/FUN_6f0a38c0（e0124）/FUN_6f0bf350
     （e0297）/FUN_6f6ed6d0 等}。
  D. 块+0x20 源链闭＝FUN_6f638010 块 ctor（216B [0x6f638010,0x6f6380e8)）
     ＝**[块+0x20]=1 缺省**（+0x14=0/+0x1c=(float)[0x6fa4a5d4] cvtdq2ps/
     +0x24←[0x6fa49f1c]/+0x28=0/+0x2c 句柄对象 {vt 0x6f952f7c,0,0}＋
     FUN_6f051310(0) 释放臂/+0x38..0x54 缺省带 [0x6fbec448]/[0x6fa4a5d4]）；
     caller 恰 8＝{FUN_6f637f10/FUN_6f6394e0/FUN_6f63a040（vt+0x1ac re-init
     族·e0336）/FUN_6f644b50/FUN_6f653220（morph 体）/FUN_6f65a140（创建）/
     FUN_6f6a3650/FUN_6f8a7ea0（AI 域）}。FUN_6f65aea0（1086B
     [0x6f65aea0,0x6f65b2de)·338 条）＝有效块偏移写站谱块+0x10/0x14/0x1c/
     0x28/0x3c..0x60/0x150..0x198 全谱**零 +0x20 站**（ebx 单次 +0xa0 变迁
     @0x6f65b139；0x6f65b221 站实为块+0xc0）；FUN_6f65a140（1022B
     [0x6f65a140,0x6f65a53e)·275 条）[ebp−0x1bc]（=块+0x20）零站⇒
     **创建路块+0x20 恒 1＝FUN_6f1850d0 恒走非零池（CSpriteMini_ 支创建路
     不可达）**。块+0x1c 源链＝FUN_6f65aea0 站 0x6f65b129 fstp←FUN_6f64c5f0
     (记录)（e0340 ② node+0x218 列 join）＝FUN_6f6a0d80 旗门比较值源。

用法：python -I evidence/parsers/probe_e0281_r1bind2_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r1bind2-ev.txt")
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


def u32at(img, va):
    o = img.off(va)
    return struct.unpack_from("<I", img.data, o)[0] if o is not None else None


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


def body_end(img, va, cap=0x1000):
    """线性到首个 ret 后接 cc/序言；返回 end VA。"""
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


def body_e8(img, va, end):
    out = []
    for a, t, sz, bs in lin(img, va, end):
        if bs[0] == 0xE8 and sz == 5:
            rel = struct.unpack_from("<i", bs, 1)[0]
            out.append((a, a + 5 + rel))
    return out


F_5890 = 0x6F6B5890
F_B630 = 0x6F6BB630
F_50D0 = 0x6F1850D0
F_8010 = 0x6F638010
F_AEA0 = 0x6F65AEA0
F_A140 = 0x6F65A140


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 FUN_6f6b5890 弹道请求装配体 ==")
    end = body_end(img, F_5890)
    ok_body = end == 0x6F6B596D
    check("s1:body", ok_body, hex(end))
    st = dict(body_e8(img, F_5890, end))
    ok_a = st.get(0x6F6B589B) == 0x6F6A0D80
    check("s1:station", ok_a, hex(st.get(0x6F6B589B) or 0))
    ok_agl = pin(img, 0x6F6B58B8, "cmp dword ptr [eax + 0xc], 0x2b61676c")
    ok_1 = pin(img, 0x6F6B58C6, "mov eax, dword ptr [ecx + 0x14]")
    ok_2 = pin(img, 0x6F6B58D4, "mov dword ptr [esi + 0x30], 0xffffffff")
    ok_3 = pin(img, 0x6F6B5947, "call 0x6f186f80")
    ok_4 = pin(img, 0x6F6B595D, "push 0x6f6b7cf0")
    ok_5 = pin(img, 0x6F6B5962, "call 0x6f18ecb0")
    ok_6 = pin(img, 0x6F6B596A, "ret 4")
    cs = e89_census(img, F_5890)
    ok_n = len(cs) == 3
    hosts = sorted(a for a, k in cs if k == "E8")
    ok_h = hosts == [0x6F6B57DF, 0x6F6B597E, 0x6F6B5A4E]
    check("s1:callers", ok_n and ok_h, str([(hex(a), k) for a, k in cs]))
    w("  221B [0x6f6b5890,0x6f6b596d) ret 4＝%s；站 0x6f6b589b "
      "FUN_6f6a0d80(this,edi) 建弹道精灵＝%s；'+agl'（0x2b61676c）门@b8→"
      "[x+0x14/0x18]→[this+0x2c/0x30]（败→−1/−1）＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok_a else "MISMATCH",
          "OK" if ok_agl and ok_1 and ok_2 else "MISMATCH"))
    w("  FUN_6f186f80(精灵,7,1)@947＋FUN_6f18ecb0(0x6f6b7cf0,this,1)@962 回调"
      "登记＝%s；E8 caller 恰 3 {0x6f6b57df∈FUN_6f6b57d0（点发射·e0250 join）/"
      "0x6f6b597e∈FUN_6f6b5970/0x6f6b5a4e∈FUN_6f6b5a40}＝%s" % (
          "OK" if ok_3 and ok_4 and ok_5 and ok_6 else "MISMATCH",
          "OK" if ok_n and ok_h else "MISMATCH"))


def run_s2(img):
    w("== S2 FUN_6f6bb630 弹道重铸体 ==")
    end = body_end(img, F_B630)
    ok_body = end == 0x6F6BB804
    check("s2:body", ok_body, hex(end))
    raw = img.r(0x6F6BB636, 4)
    ok_seh = u32at(img, 0x6F6BB636) == 0x6F9302BB
    check("s2:seh", ok_seh, raw.hex())
    st = dict(body_e8(img, F_B630, end))
    ok_a = st.get(0x6F6BB785) == 0x6F6A0D80
    check("s2:station", ok_a, hex(st.get(0x6F6BB785) or 0))
    ok_1 = pin(img, 0x6F6BB794, "call 0x6f186f80")
    ok_2 = pin(img, 0x6F6BB7AC, "call 0x6f184f00")
    ok_3 = pin(img, 0x6F6BB7DC, "call 0x6f6bc120")
    ok_4 = pin(img, 0x6F6BB801, "ret 0x1c")
    cs = e89_census(img, F_B630)
    ok_n = len(cs) == 2
    ok_kinds = cs == [(0x6F6BB3E4, "E9"), (0x6F6BB437, "E8")]
    check("s2:callers", ok_n and ok_kinds, str([(hex(a), k) for a, k in cs]))
    w("  468B [0x6f6bb630,0x6f6bb804) ret 0x1c·SEH handler 0x6f9302bb＝%s；"
      "栈组 desc 块→站 0x6f6bb785 FUN_6f6a0d80(this,&栈块) 建 [this+0x28]＝%s"
      % ("OK" if ok_body and ok_seh else "MISMATCH",
         "OK" if ok_a else "MISMATCH"))
    w("  FUN_6f186f80(7,1)@794＋FUN_6f184f00(精灵,0,0)@7ac＋FUN_6f6bc120"
      "(this,[arg5])@7dc＝%s；caller 恰 2 {E9 0x6f6bb3e4∈FUN_6f6bb3e0/E8 "
      "0x6f6bb437∈FUN_6f6bb3f0}＝%s" % (
          "OK" if ok_1 and ok_2 and ok_3 and ok_4 else "MISMATCH",
          "OK" if ok_n and ok_kinds else "MISMATCH"))


def run_s3(img):
    w("== S3 FUN_6f1850d0 双池精灵工厂 ==")
    end = body_end(img, F_50D0)
    ok_body = end == 0x6F1851AA
    check("s3:body", ok_body, hex(end))
    ok_1 = pin(img, 0x6F1850F8, "test ecx, ecx")
    ok_2 = pin(img, 0x6F185103, "mov ecx, 0x6fbe3d88")
    ok_3 = pin(img, 0x6F1850FC, "push 0x6f964830")
    ok_4 = pin(img, 0x6F185108, "call 0x6f04d150")
    ok_5 = pin(img, 0x6F185122, "call 0x6f180800")
    ok_6 = pin(img, 0x6F185127, "mov dword ptr [esi], 0x6f96485c")
    ok_7 = pin(img, 0x6F18515F, "mov ecx, 0x6fbe3d9c")
    ok_8 = pin(img, 0x6F185158, "push 0x6f964948")
    ok_9 = pin(img, 0x6F185171, "call 0x6f180770")
    ok_10 = pin(img, 0x6F18517B, "mov dword ptr [esi], 0x6f9648d4")
    ok_11 = pin(img, 0x6F185143, "call 0x6f04f1c0")
    ok_12 = pin(img, 0x6F185198, "xor eax, eax")
    w("  218B [0x6f1850d0,0x6f1851aa) ret＝%s；ECX≠0→FUN_6f04d150(池 0x6fbe3d88,"
      "0,TD 0x6f964830)@108→FUN_6f180800 ctor@122→[esi]=vt 0x6f96485c@127＝%s"
      % ("OK" if ok_body and ok_1 else "MISMATCH",
         "OK" if ok_2 and ok_3 and ok_4 and ok_5 and ok_6 else "MISMATCH"))
    w("  ECX==0→池 0x6fbe3d9c/TD 0x6f964948@158/15f/FUN_6f180770 ctor@171"
      "（e0149 CSpriteMini_ join）/vt 0x6f9648d4@17b＝%s；FUN_6f04f1c0 类型标签"
      "@143/183＋败→返 0@198＝%s" % (
          "OK" if ok_7 and ok_8 and ok_9 and ok_10 else "MISMATCH",
          "OK" if ok_11 and ok_12 else "MISMATCH"))
    cs = e89_census(img, F_50D0)
    ok_n = len(cs) == 33
    check("s3:callers", ok_n, "n=%d" % len(cs))
    hosts = set()
    for a, k in cs:
        if k != "E8":
            continue
        if 0x6F6A0D80 <= a < 0x6F6A0F60:
            hosts.add("6f6a0d80")
        elif 0x6F6A0F60 <= a < 0x6F6A1230 + 0x200:
            hosts.add("6f6a0f60")
    ok_join = hosts == {"6f6a0d80", "6f6a0f60"}
    check("s3:hosts", ok_join, str(hosts))
    w("  E8 caller 恰 33 站 26 容器＝%s·含 FUN_6f6a0d80（创建路）与 FUN_6f6a0f60"
      "（换模型路）两站＝%s（e0129/e0124/e0297 join 容器在档复现）" % (
          "OK" if ok_n else "MISMATCH", "OK" if ok_join else "MISMATCH"))


def run_s4(img):
    w("== S4 FUN_6f638010 块 ctor＝[块+0x20]=1 缺省 ==")
    end = body_end(img, F_8010)
    ok_body = end == 0x6F6380E8
    check("s4:body", ok_body, hex(end))
    ok_1 = pin(img, 0x6F638036, "mov dword ptr [esi + 0x14], 0")
    ok_2 = pin(img, 0x6F63804B, "mov dword ptr [esi + 0x20], 1")
    ok_3 = pin(img, 0x6F638040, "movd xmm0, dword ptr [0x6fa4a5d4]")
    ok_4 = pin(img, 0x6F638063, "movss dword ptr [esi + 0x1c], xmm0")
    ok_5 = pin(img, 0x6F63806F, "mov dword ptr [ecx], 0x6f952f7c")
    ok_6 = pin(img, 0x6F638089, "call 0x6f051310")
    ok_7 = pin(img, 0x6F638093, "mov dword ptr [esi + 0x24], eax")
    raw = img.r(0x6F63804B, 7)
    ok_raw = raw == b"\xc7\x46\x20\x01\x00\x00\x00"
    check("s4:raw20", ok_raw, raw.hex())
    cs = e89_census(img, F_8010)
    hosts = sorted(a for a, k in cs if k == "E8")
    ok_n = len(cs) == 8
    ok_h = hosts == [0x6F638003, 0x6F63953E, 0x6F63A07E, 0x6F644C93, 0x6F65329B,
                     0x6F65A19D, 0x6F6A3716, 0x6F8A7EF5]
    check("s4:callers", ok_n and ok_h, str([hex(x) for x in hosts]))
    w("  216B [0x6f638010,0x6f6380e8)＝%s；[块+0x20]=1 缺省@4b（c7 46 20 "
      "01000000）＝%s；+0x14=0@36/+0x1c=(float)[0x6fa4a5d4] cvtdq2ps@40-63/"
      "+0x24←[0x6fa49f1c]@93＝%s" % (
          "OK" if ok_body else "MISMATCH",
          "OK" if ok_2 and ok_raw else "MISMATCH",
          "OK" if ok_1 and ok_3 and ok_4 and ok_7 else "MISMATCH"))
    w("  +0x2c 句柄对象 {vt 0x6f952f7c,0,0}@6f＋FUN_6f051310(0) 释放臂@89＝%s"
      "；caller 恰 8 {FUN_6f637f10/FUN_6f6394e0/FUN_6f63a040（re-init 族）/"
      "FUN_6f644b50/FUN_6f653220（morph）/FUN_6f65a140（创建）/FUN_6f6a3650/"
      "FUN_6f8a7ea0（AI 域）}＝%s" % (
          "OK" if ok_5 and ok_6 else "MISMATCH",
          "OK" if ok_n and ok_h else "MISMATCH"))


def run_s5(img):
    w("== S5 FUN_6f65aea0 写站谱＝块+0x20 零写 ==")
    end = body_end(img, F_AEA0, cap=0x1400)
    ok_body = end == 0x6F65B2DE
    check("s5:body", ok_body, hex(end))
    ins = lin(img, F_AEA0, end)
    delta = 0
    deltas = []
    eff20 = []
    eff1c = []
    for a, t, sz, bs in ins:
        if t == "add ebx, 0xa0":
            delta += 0xA0
            deltas.append((hex(a), delta))
        elif t.startswith("add ebx, 0x") or t.startswith("sub ebx, 0x"):
            try:
                v = int(t.split(",")[1].strip(), 16)
                delta += v if t.startswith("add") else -v
                deltas.append((hex(a), delta))
            except ValueError:
                pass
        if ("[ebx + " in t) and t.split(" ")[0] in ("mov", "fstp", "movss"):
            try:
                d = int(t.split("[ebx + ")[1].split("]")[0], 16)
                eff = delta + d
                if eff == 0x20:
                    eff20.append((hex(a), t))
                if eff == 0x1C:
                    eff1c.append((hex(a), t))
            except (IndexError, ValueError):
                pass
    ok_delta = deltas == [("0x6f65b139", 0xA0)]
    check("s5:delta", ok_delta, str(deltas))
    ok_no20 = not eff20
    check("s5:no_blk20", ok_no20, str(eff20))
    ok_1c = [(hex(a) if isinstance(a, int) else a) for a, _ in eff1c] == \
        ["0x6f65b129"]
    check("s5:blk1c", ok_1c, str(eff1c))
    ok_184 = pin(img, 0x6F65B0AD, "fstp dword ptr [ebx + 0x184]")
    ok_188 = pin(img, 0x6F65B0BC, "fstp dword ptr [ebx + 0x188]")
    ok_5f0 = pin(img, 0x6F65B11F, "call 0x6f64c5f0")
    w("  1086B [0x6f65aea0,0x6f65b2de) 338 条＝%s；ebx 单次 +0xa0 变迁@139＝%s"
      "；有效块偏移写站谱（+0x10/14/1c/28/3c..60/150..198）零 +0x20 站＝%s"
      "（0x6f65b221 站 ebxΔ+0xa0 后＝块+0xc0＝D 段天真扫勘正）" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok_delta else "MISMATCH",
          "OK" if ok_no20 else "MISMATCH"))
    w("  块+0x1c 唯一写站 0x6f65b129 fstp←FUN_6f64c5f0(记录)@11f＝%s"
      "（e0340 ② node+0x218 列 join＝FUN_6f6a0d80 旗门比较值源）；块+0x184/"
      "0x188 fstp 两站@ad/bc（e0336 L411 join）＝%s" % (
          "OK" if ok_1c and ok_5f0 else "MISMATCH",
          "OK" if ok_184 and ok_188 else "MISMATCH"))


def run_s6(img):
    w("== S6 FUN_6f65a140 创建体＋vt+0x1ac 站序＝块+0x20 零补写 ==")
    end = body_end(img, F_A140, cap=0xA00)
    ok_body = end == 0x6F65A53E
    check("s6:body", ok_body, hex(end))
    ok_1 = pin(img, 0x6F65A19D, "call 0x6f638010")
    ok_2 = pin(img, 0x6F65A1D2, "call 0x6f65aea0")
    # 块+0x20=[ebp-0x1bc] 补写站零
    wr = [(hex(a), t) for a, t, sz, bs in lin(img, F_A140, end)
          if "ebp - 0x1bc]" in t and t.split(" ")[0] in ("mov", "fstp", "movss")]
    ok_no = not wr
    check("s6:no_blk20", ok_no, str(wr))
    ok_p1 = pin(img, 0x6F65A3AC, "push dword ptr [ebp + 0x1c]")
    ok_p2 = pin(img, 0x6F65A3B1, "lea ecx, [ebp - 0x1dc]")
    ok_p3 = pin(img, 0x6F65A3B7, "push dword ptr [ebp + 0x18]")
    ok_p4 = pin(img, 0x6F65A3BA, "push ecx")
    ok_p5 = pin(img, 0x6F65A3BB, "push esi")
    ok_p6 = pin(img, 0x6F65A3BC, "mov ecx, ebx")
    ok_vt = pin(img, 0x6F65A3BE, "call dword ptr [eax + 0x1ac]")
    w("  1022B [0x6f65a140,0x6f65a53e) 275 条＝%s；FUN_6f638010(块)@19d＋"
      "FUN_6f65aea0(装载)@1d2＝%s；[ebp−0x1bc]（块+0x20）补写站零＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok_1 and ok_2 else "MISMATCH",
          "OK" if ok_no else "MISMATCH"))
    w("  vt+0x1ac 站序（push [ebp+0x1c]@3ac→lea &块@3b1→push [ebp+0x18]@3b7→"
      "push &块@3ba→push 记录@3bb→mov ecx,ebx@3bc→call [eax+0x1ac]@3be）＝%s"
      "（e0336 L127 四栈参站序字节复证）" % (
          "OK" if ok_p1 and ok_p2 and ok_p3 and ok_p4 and ok_p5 and ok_p6
          and ok_vt else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_r1bind2_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1(img)
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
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
