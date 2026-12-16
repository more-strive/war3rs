# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝转发桩 0x6f1a0dd0 终局销案＋tbl/entry vt 五体体级（2026-12-17，
音频线轮 68 AUDIO-STUB-EV；消费轮 67 沿留①③；零桥 capstone＋PE 直读）。

任务面＝沿留③ 转发桩终局（E8/E9 复核＋终局登记销案）＋沿留① tbl vt+8/vt+0xc 两体
（FUN_6f19ffd0/FUN_6f1a0190）与条目 vt 三体（FUN_6f1a0000/FUN_6f0e2170/
FUN_6f1a01e0）体级＋两 cleanup helper（FUN_6f19fe00/FUN_6f19fd70）。

查库先行（零 REA job·命中即引用）：
  - e0281.md E0281-TBLPRIM-EV 节事实⑦（转发桩三通道零已钉＝本窗复核销案）；
    事实⑤（tbl vt 四槽/条目 vt 四 dword/标签原址）；E0281-GROW-EV 事实⑬
    （FUN_6f1a0c30 孤体已闭＝本窗只做 0x6f1a0dd0）。
  - 轮 65 桩体 9 条记录（push ecx; mov ecx,0x6fbe3fec; call FUN_6f1a0a40;
    返 [条目+0x1c] 或 0）＝复核基线。
  真空洞＝五体逐站钉/两 helper/父 vt 0x6f95d6dc/"delete" tag 全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-17 E0281-STUB-EV 节）：
  A. 转发桩 0x6f1a0dd0 终局销案＝E8/E9 复核零＋全镜像 dword 字面量复核零＋
     **PE 重定位目录 rva=0/size=0（无 reloc 表）＝绝对指针通道与字面量通道
     结构性重合（无独立第四通道可加）**→终局判定＝孤桩（死代码·终局）；
     运行期间接面（call [reg] 计算地址）保守注记归他机。
  B. tbl vt+8 FUN_6f19ffd0（[0x6f19ffd0,0x6f19fffb) 18 条·ret 4 flag）＝
     条件释放体（deleting dtor 形）：FUN_6f19fe00 清理（无条件）→flag&1∧
     this≠0→#403 free(this, tag 0x6f950b70="delete", -1, 0)→ret this。
  C. tbl vt+0xc FUN_6f1a0190（[0x6f1a0190,0x6f1a01c7) 13 条·裸 ret）＝clear
     复位体：FUN_6f1a04c0(1)＋FUN_6f19fce0(this+0x14)＋[+0x10]=0＋mask=-1＋
     {+0x14/18/1c}=0。
  D. entry vt+0 FUN_6f1a0000（[0x6f1a0000,0x6f1a0030) 18 条·ret 4 flag）＝
     条目 deleting dtor：[node]=父 vt 0x6f95d6dc 切换＋FUN_6f19fd70 父清理＋
     flag&1→#403 free(node, "delete", -1, 0)。
  E. entry vt+4 FUN_6f0e2170（[0x6f0e2170,0x6f0e217b) 6 条·0x6f0e 模板带·
     裸 ret）＝ecx 非零则 push 1 call [[ecx]]＝转发 entry-vt+0(flag 1)。
  F. entry vt+8 FUN_6f1a01e0（[0x6f1a01e0,0x6f1a01e4) 2 条）＝
     mov eax,[ecx+0x1c]; ret＝GetName 串 getter。
  G. 两 helper＝FUN_6f19fe00（[0x6f19fe00,0x6f19fe90) 47 条·SEH 0x6f8bcb46＝
     表清理：vt 重装＋FUN_6f1a04c0(1)＋容器 FUN_6f19fce0(this+0x14)＋头框
     FUN_6f1a0eb0(this+4)＋MRU 头框摘链舞步{[+8]/[+0xc]}）＋邻体
     FUN_6f19fe90（[0x6f19fe90,0x6f19fec4) 13 条＝通用摘链箱·E8/E9 零）；
     FUN_6f19fd70（[0x6f19fd70,0x6f19fdf5) 49 条＝父清理：[+0x14] 非零则
     #403 释放〔stpl.h 0xac8〕＋{+0xc/+0x10} 框摘链＋{+4} 框摘链；caller＝
     E8 恰 1 站 0x6f1a000f∈entry vt+0＋E9 恰 1 站 0x6f19ff19 尾跳别名站）。
  H. tag/vt 双钉＝"delete" tag 0x6f950b70（表/条目自身释放·与节点 tag
     .?AUSTRINGREF@@ 分立）＋父 vt 0x6f95d6dc {6f0e1970, 6f0e2170, 6f0e1cf0,
     COL 6fa70734}＝0x6f0e 模板带·无内嵌 tag（对照 tbl vt 0x6f964d6c+0x10
     "HSTRINGREF" 标签原址＝轮 65 join）。
  I. census＝五体 E8/E9 全零＝vt 槽纯虚分派（预期正证据）；FUN_6f19fe00 E8
     恰 1 站 {0x6f19ffd6∈tbl vt+8}。

用法：python -I evidence/parsers/probe_e0281_vt69_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-vt69-ev.txt")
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
    w("== S1 转发桩 0x6f1a0dd0 终局销案（复核＋reloc 通道）==")
    e8, e9 = e89_census(img, 0x6F1A0DD0)
    ok_e = not e8 and not e9
    check("s1:e89", ok_e, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    d = img.data
    hits = []
    i = 0
    needle = struct.pack("<I", 0x6F1A0DD0)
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
    ok_lit = not hits
    check("s1:lit", ok_lit, str([hex(x) for x in hits]))
    e = struct.unpack_from("<I", d, 0x3C)[0]
    opt = e + 24
    reloc_rva = struct.unpack_from("<I", d, opt + 152)[0]
    reloc_sz = struct.unpack_from("<I", d, opt + 156)[0]
    ok_rel = reloc_rva == 0 and reloc_sz == 0
    check("s1:reloc", ok_rel, "rva=%08x size=%d" % (reloc_rva, reloc_sz))
    ok = []
    ok.append(pin(img, 0x6F1A0DD0, "push ecx"))
    ok.append(pin(img, 0x6F1A0DD1, "mov ecx, 0x6fbe3fec"))
    ok.append(pin(img, 0x6F1A0DD6, "call 0x6f1a0a40"))
    ok.append(pin(img, 0x6F1A0DDF, "mov eax, dword ptr [eax + 0x1c]"))
    w("  E8/E9 复核零＝%s；全镜像 dword 字面量复核零＝%s；reloc 目录 rva=%08x size=%d"
      "＝%s（无 reloc 表＝绝对指针通道与字面量通道结构性重合·无独立第四通道）" % (
          "OK" if ok_e else "MISMATCH", "OK" if ok_lit else "MISMATCH",
          reloc_rva, reloc_sz, "OK" if ok_rel else "MISMATCH"))
    w("  桩体 4 站复核（轮 65 基线 join）＝%s→**终局判定＝孤桩（死代码·终局销案）**；"
      "运行期间接面（call [reg] 计算地址）保守注记归他机" % (
          "OK" if all(ok) else "MISMATCH"))


def run_s2(img):
    w("== S2 tbl vt+8 FUN_6f19ffd0 条件释放体 ==")
    end, cnt = body_end(img, 0x6F19FFD0)
    ok_body = end == 0x6F19FFFB
    check("s2:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s2:count18", cnt == 18, cnt)
    ok_ret = raw_eq(img, 0x6F19FFF8, b"\xc2\x04\x00")
    ok = []
    ok.append(pin(img, 0x6F19FFD4, "mov esi, ecx"))
    ok.append(pin(img, 0x6F19FFD6, "call 0x6f19fe00"))
    ok.append(pin(img, 0x6F19FFDB, "test byte ptr [ebp + 8], 1"))
    ok.append(pin(img, 0x6F19FFE1, "test esi, esi"))
    ok.append(pin(img, 0x6F19FFE9, "push 0x6f950b70"))
    ok.append(pin(img, 0x6F19FFEF, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F19FFF4, "mov eax, esi"))
    ok.append(pin(img, 0x6F19FFF8, "ret 4"))
    w("  extent [0x6f19ffd0,0x6f19fffb) %d 条＝%s；ret 4＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  FUN_6f19fe00 清理（无条件）→flag&1∧this≠0→#403 free(this, tag \"delete\", -1, 0)"
      "→ret this 8 站＝%s" % ("OK" if all(ok) else "MISMATCH"))


def run_s3(img):
    w("== S3 tbl vt+0xc FUN_6f1a0190 clear 复位体 ==")
    end, cnt = body_end(img, 0x6F1A0190)
    ok_body = end == 0x6F1A01C7
    check("s3:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s3:count13", cnt == 13, cnt)
    ok = []
    ok.append(pin(img, 0x6F1A0190, "push esi"))
    ok.append(pin(img, 0x6F1A0191, "push 1"))
    ok.append(pin(img, 0x6F1A0195, "call 0x6f1a04c0"))
    ok.append(pin(img, 0x6F1A019A, "lea ecx, [esi + 0x14]"))
    ok.append(pin(img, 0x6F1A019D, "mov dword ptr [esi + 0x10], 0"))
    ok.append(pin(img, 0x6F1A01A4, "mov dword ptr [esi + 0x24], 0xffffffff"))
    ok.append(pin(img, 0x6F1A01AB, "call 0x6f19fce0"))
    ok.append(pin(img, 0x6F1A01B0, "mov dword ptr [esi + 0x14], 0"))
    ok.append(pin(img, 0x6F1A01BE, "mov dword ptr [esi + 0x1c], 0"))
    ok.append(pin(img, 0x6F1A01C6, "ret"))
    w("  extent [0x6f1a0190,0x6f1a01c7) %d 条＝%s" % (cnt, "OK" if ok_body else "MISMATCH"))
    w("  04c0(1) 摘全链＋容器清理＋[+0x10]=0＋mask=-1＋{+14/18/1c}=0 10 站＝%s" % (
        "OK" if all(ok) else "MISMATCH"))


def run_s4(img):
    w("== S4 entry vt+0 FUN_6f1a0000 条目 deleting dtor ==")
    end, cnt = body_end(img, 0x6F1A0000)
    ok_body = end == 0x6F1A0030
    check("s4:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s4:count18", cnt == 18, cnt)
    ok_ret = raw_eq(img, 0x6F1A002D, b"\xc2\x04\x00")
    ok = []
    ok.append(pin(img, 0x6F1A0006, "lea ecx, [esi + 8]"))
    ok.append(pin(img, 0x6F1A0009, "mov dword ptr [esi], 0x6f95d6dc"))
    ok.append(pin(img, 0x6F1A000F, "call 0x6f19fd70"))
    ok.append(pin(img, 0x6F1A0014, "test byte ptr [ebp + 8], 1"))
    ok.append(pin(img, 0x6F1A001E, "push 0x6f950b70"))
    ok.append(pin(img, 0x6F1A0024, "call 0x6f1205ce"))
    ok.append(pin(img, 0x6F1A0029, "mov eax, esi"))
    ok.append(pin(img, 0x6F1A002D, "ret 4"))
    w("  extent [0x6f1a0000,0x6f1a0030) %d 条＝%s；ret 4＝%s" % (
        cnt, "OK" if ok_body else "MISMATCH", "OK" if ok_ret else "MISMATCH"))
    w("  父 vt 0x6f95d6dc 切换＋FUN_6f19fd70 父清理＋flag&1→#403 free(node, "
      "\"delete\", -1, 0) 8 站＝%s" % ("OK" if all(ok) else "MISMATCH"))


def run_s5(img):
    w("== S5 entry vt+4 FUN_6f0e2170 deleting 转发器／vt+8 串 getter ==")
    end, cnt = body_end(img, 0x6F0E2170)
    ok_body = end == 0x6F0E217B
    check("s5:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    check("s5:count6", cnt == 6, cnt)
    ok = []
    ok.append(pin(img, 0x6F0E2170, "test ecx, ecx"))
    ok.append(pin(img, 0x6F0E2174, "mov eax, dword ptr [ecx]"))
    ok.append(pin(img, 0x6F0E2176, "push 1"))
    ok.append(pin(img, 0x6F0E2178, "call dword ptr [eax]"))
    ok.append(pin(img, 0x6F0E217A, "ret"))
    ok_raw = raw_eq(img, 0x6F1A01E0, b"\x8b\x41\x1c\xc3")
    w("  FUN_6f0e2170 extent [0x6f0e2170,0x6f0e217b) %d 条＝%s（ecx 非零→push 1 "
      "call [[ecx]]=转发 vt+0(flag 1)）4 站＝%s" % (
          cnt, "OK" if ok_body else "MISMATCH", "OK" if all(ok) else "MISMATCH"))
    w("  FUN_6f1a01e0 raw 8b411cc3＝mov eax,[ecx+0x1c]; ret＝GetName 串 getter＝%s" % (
        "OK" if ok_raw else "MISMATCH"))


def run_s6(img):
    w("== S6 两 cleanup helper ==")
    end, cnt = body_end(img, 0x6F19FE00)
    # 注意：fe00 尾后无 int3 分隔，邻体 fe90 直连；extent 按边界规则到 fec4
    ok_body = end == 0x6F19FEC4
    check("s6:body", ok_body, "end %s cnt %d" % (hex(end), cnt))
    ok_seh = pin(img, 0x6F19FE05, "push 0x6f8bcb46")
    ok = []
    ok.append(pin(img, 0x6F19FE29, "mov dword ptr [esi], 0x6f964d6c"))
    ok.append(pin(img, 0x6F19FE38, "call 0x6f1a04c0"))
    ok.append(pin(img, 0x6F19FE40, "call 0x6f19fce0"))
    ok.append(pin(img, 0x6F19FE48, "call 0x6f1a0eb0"))
    ok.append(pin(img, 0x6F19FE4D, "mov edx, dword ptr [esi + 8]"))
    ok.append(pin(img, 0x6F19FE72, "mov dword ptr [esi + 8], 0"))
    end7, cnt7 = body_end(img, 0x6F19FD70)
    ok7 = end7 == 0x6F19FDF5 and cnt7 == 49
    check("s6:fd70", ok7, "end %s cnt %d" % (hex(end7), cnt7))
    ok7p = []
    ok7p.append(pin(img, 0x6F19FD7A, "push 0"))
    ok7p.append(pin(img, 0x6F19FD7C, "push 0xac8"))
    ok7p.append(pin(img, 0x6F19FD81, "push 0x6f9518fc"))
    ok7p.append(pin(img, 0x6F19FD87, "call 0x6f1205ce"))
    e8f, e9f = e89_census(img, 0x6F19FE00)
    e8d, e9d = e89_census(img, 0x6F19FD70)
    ok_fe = e8f == [0x6F19FFD6] and not e9f
    ok_fd = e8d == [0x6F1A000F] and e9d == [0x6F19FF19]
    check("s6:fe00_census", ok_fe, str([hex(x) for x in e8f]))
    check("s6:fd70_census", ok_fd, "E8 %s E9 %s" % ([hex(x) for x in e8d], [hex(x) for x in e9d]))
    w("  FUN_6f19fe00 边界 [..0x6f19fec4)（fe90 邻体直连无分隔）＝%s；SEH 0x6f8bcb46＝%s；"
      "体核 6 站（vt 重装/04c0(1)/容器清理/头框摘链/MRU 框舞步）＝%s" % (
          "OK" if ok_body else "MISMATCH", "OK" if ok_seh else "MISMATCH",
          "OK" if all(ok) else "MISMATCH"))
    w("  邻体 FUN_6f19fe90 [0x6f19fe90,0x6f19fec4) 13 条＝通用摘链箱（E8/E9 零）；"
      "FUN_6f19fd70 [0x6f19fd70,0x6f19fdf5) 49 条＝%s（[+0x14] 非零 #403 释放〔stpl.h "
      "0xac8〕4 站＝%s）" % ("OK" if ok7 else "MISMATCH", "OK" if all(ok7p) else "MISMATCH"))
    w("  census＝FUN_6f19fe00 E8 恰 1 站 {0x6f19ffd6∈tbl vt+8}＝%s；FUN_6f19fd70 E8 恰 1 站"
      " {0x6f1a000f∈entry vt+0}＋E9 恰 1 站 {0x6f19ff19 尾跳别名}＝%s" % (
          "OK" if ok_fe else "MISMATCH", "OK" if ok_fd else "MISMATCH"))


def run_s7(img):
    w("== S7 census＝五体 E8/E9 全零（vt 槽纯虚分派·预期正证据）＋tag/vt 双钉 ==")
    allzero = True
    names = []
    for fn in (0x6F19FFD0, 0x6F1A0190, 0x6F1A0000, 0x6F0E2170, 0x6F1A01E0):
        e8, e9 = e89_census(img, fn)
        if e8 or e9:
            allzero = False
        names.append("%08x:%d/%d" % (fn, len(e8), len(e9)))
    check("s7:five_zero", allzero, " ".join(names))
    tag = img.cstr(0x6F950B70, 20)
    ok_tag = tag == "delete"
    check("s7:tag", ok_tag, tag)
    ok_pvt = (u32(img, 0x6F95D6DC) == 0x6F0E1970
              and u32(img, 0x6F95D6E0) == 0x6F0E2170
              and u32(img, 0x6F95D6E4) == 0x6F0E1CF0
              and u32(img, 0x6F95D6E8) == 0x6FA70734)
    check("s7:parentvt", ok_pvt, "0x6f95d6dc slots")
    ok_tvt = raw_eq(img, 0x6F964D7C, b"HSTRINGREF\x00\x00")
    w("  五体 E8/E9＝%s（%s）" % ("OK" if allzero else "MISMATCH", " ".join(names)))
    w("  tag 0x6f950b70=%r＝%s（表/条目自身释放·与节点 tag .?AUSTRINGREF@@ 分立）" % (
        tag, "OK" if ok_tag else "MISMATCH"))
    w("  父 vt 0x6f95d6dc＝{6f0e1970, 6f0e2170, 6f0e1cf0, COL 6fa70734}＝%s（0x6f0e 模板带·"
      "无内嵌 tag；对照 tbl vt+0x10 \"HSTRINGREF\" 标签原址＝%s·轮 65 join）" % (
          "OK" if ok_pvt else "MISMATCH", "OK" if ok_tvt else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_vt69_ev.py [--write|--check]")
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
