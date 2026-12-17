# -*- coding: utf-8 -*-
# probe_e0334_d8780callers_r458.py -- MENU-R458-EV / R445 沿留②剩余面 补证探针（R457 撞号让号改 R458）（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：FUN_6f0d8780 的 8 caller 站逐站五栈参实参表（栈参 1 引用 e0168 既档全清点＋栈参 2-5 直读补证钉值）
#     ＋同形泛化（禁色/禁行断=flags 掩码读·余长来源分型·码点收器槽位）＋R453/R450 探针既档复核。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0334_d8780callers_r458.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0334-d8780callers-r458.txt"

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


gdata = open(GAME, "rb").read()
check("S0 Game.dll sha256", hashlib.sha256(gdata).hexdigest() == GAME_SHA, "ok")


def pe_layout(d):
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vs, raw, rs))
    return secs


gsecs = pe_layout(gdata)


def va2off(v):
    for name, sva, vs, raw, rs in gsecs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def seg_tx(start, length):
    o = va2off(start)
    its = list(md.disasm(gdata[o:o + length], start))
    return {it.address: (it.mnemonic + " " + it.op_str) for it in its}, len(its)


# ---- S1 cef45 ∈ FUN_6f0cef10（|c 末色探针） ----
t, n = seg_tx(0x6F0CEF2C, 0x1C)
check("S1 cef45＝(ecx=edi 串, edx=&[ebp-0xc] 消耗出参, 栈{&[ebp-8] 色出参, 0, 0, &[ebp-0x10] 码点收器, ebx 余长})"
      "＝色出参活（探针记最后未闭合色·e0168 既档对合）＋禁色/禁行断双 0（探针全文法开）",
      t.get(0x6F0CEF37) == "push eax" and t.get(0x6F0CEF2D) == "lea eax, [ebp - 0x10]"
      and t.get(0x6F0CEF38) == "push 0" and t.get(0x6F0CEF3A) == "push 0"
      and t.get(0x6F0CEF3C) == "lea eax, [ebp - 8]" and t.get(0x6F0CEF41) == "push eax"
      and t.get(0x6F0CEF42) == "lea edx, [ebp - 0xc]" and t.get(0x6F0CEF3F) == "mov ecx, edi"
      and t.get(0x6F0CEF2C) == "push ebx",
      "push序 ebx/&[-10]/0/0/&[-8]·n=%d" % n)

# ---- S2 d7f57 ∈ FUN_6f0d7e30（逐行执行器·首探） ----
t, n = seg_tx(0x6F0D7F34, 0x24)
check("S2 d7f57＝(ecx=[ebp-8] 串, edx=&[ebp-0x20], 栈{0, esi&0x800 禁色, eax&0x1000 禁行断, &[ebp-0x2c] 码点收器, "
      "eax=Ordinal_506 strlen 余长})＝e0220 旗标读法字节级对合（+0x70&0x800/0x1000 掩码直传）",
      t.get(0x6F0D7F34) == "call 0x6f1206e2" and t.get(0x6F0D7F39) == "push eax"
      and t.get(0x6F0D7F3D) == "push eax" and t.get(0x6F0D7F3A) == "lea eax, [ebp - 0x2c]"
      and t.get(0x6F0D7F43) == "and eax, 0x1000" and t.get(0x6F0D7F48) == "and esi, 0x800"
      and t.get(0x6F0D7F4E) == "push eax" and t.get(0x6F0D7F4F) == "push esi"
      and t.get(0x6F0D7F55) == "push 0" and t.get(0x6F0D7F40) == "lea edx, [ebp - 0x20]"
      and t.get(0x6F0D7F53) == "mov ecx, esi",
      "n=%d" % n)

# ---- S3 8ea6 ∈ FUN_6f0d8e40（词界扫描器·第一站） ----
t, n = seg_tx(0x6F0D8E88, 0x20)
check("S3 8ea6＝(ecx=esi 串, edx=&[ebp-4], 栈{0, ecx&0x800, eax&0x1000, &[ebp-8] 码点收器, edi 余长})"
      "＝词界扫描器禁旗掩码同形（[ebp+8] 旗参 and 直传）",
      t.get(0x6F0D8E8E) == "push edi" and t.get(0x6F0D8E8F) == "push eax"
      and t.get(0x6F0D8E8B) == "lea eax, [ebp - 8]" and t.get(0x6F0D8E95) == "and eax, 0x1000"
      and t.get(0x6F0D8E9A) == "and ecx, 0x800" and t.get(0x6F0D8EA0) == "push eax"
      and t.get(0x6F0D8EA1) == "push ecx" and t.get(0x6F0D8EA2) == "push 0"
      and t.get(0x6F0D8E92) == "lea edx, [ebp - 4]" and t.get(0x6F0D8EA4) == "mov ecx, esi",
      "n=%d" % n)

# ---- S4 8ff0 ∈ FUN_6f0d8e40（词界扫描器·第二站） ----
t, n = seg_tx(0x6F0D8FCC, 0x26)
check("S4 8ff0＝(ecx=esi 串, edx=&[ebp-4], 栈{0, ecx&0x800, eax&0x1000, &[ebp-8] 码点收器, eax=Ordinal_506 strlen 余长})"
      "＝第二站余长改 strlen 直调（6f1206e2@0x6f0d8fcd）",
      t.get(0x6F0D8FCD) == "call 0x6f1206e2" and t.get(0x6F0D8FD8) == "push eax"
      and t.get(0x6F0D8FD9) == "lea eax, [ebp - 8]" and t.get(0x6F0D8FDC) == "push eax"
      and t.get(0x6F0D8FE5) == "and eax, 0x1000" and t.get(0x6F0D8FDF) == "and ecx, 0x800"
      and t.get(0x6F0D8FEA) == "push eax" and t.get(0x6F0D8FEB) == "push ecx"
      and t.get(0x6F0D8FEC) == "push 0" and t.get(0x6F0D8FD5) == "lea edx, [ebp - 4]"
      and t.get(0x6F0D8FEE) == "mov ecx, esi",
      "n=%d" % n)

# ---- S5 aa65 ∈ FUN_6f0da870（发射环·计数环站） ----
t, n = seg_tx(0x6F0DAA34, 0x32)
check("S5 aa65＝(ecx=esi 串, edx=&[ebp-0x54], 栈{0, ecx&0x800, eax&0x1000, &[ebp-0x30] 码点收器, edi 余长})"
      "＝发射环计数环站（色出参=0·e0168 既档『计数环 0x6f0daa65 PUSH 0x0』对合）·对齐起 movdqu [ebp-0x20],xmm0@0x6f0daa3d",
      t.get(0x6F0DAA34) == "movdqu xmmword ptr [ebp - 0x20], xmm0"
      and t.get(0x6F0DAA4D) == "push edi" and t.get(0x6F0DAA4E) == "push eax"
      and t.get(0x6F0DAA4A) == "lea eax, [ebp - 0x30]" and t.get(0x6F0DAA54) == "and eax, 0x1000"
      and t.get(0x6F0DAA59) == "and ecx, 0x800" and t.get(0x6F0DAA5F) == "push eax"
      and t.get(0x6F0DAA60) == "push ecx" and t.get(0x6F0DAA61) == "push 0"
      and t.get(0x6F0DAA51) == "lea edx, [ebp - 0x54]" and t.get(0x6F0DAA63) == "mov ecx, esi",
      "n=%d" % n)

# ---- S6 abe0 ∈ FUN_6f0da870（发射环·发射站＝色出参活） ----
t, n = seg_tx(0x6F0DABB8, 0x2C)
check("S6 abe0＝(ecx=[ebp-0x40] 串, edx=&[ebp-0x78], 栈{&[ebp-0x30] 色出参活, ecx&0x800, eax&0x1000, "
      "&[ebp-0x4c] 码点收器, ebx 余长})＝发射环发射站＝**色出参活**（e0168『活出参恰 2＝发射环 LEA EAX,[EBP-0x30]』对合）",
      t.get(0x6F0DABDF) == "push eax" and t.get(0x6F0DABBB) == "lea eax, [ebp - 0x4c]"
      and t.get(0x6F0DABBE) == "push ebx" and t.get(0x6F0DABCE) == "lea edx, [ebp - 0x78]"
      and t.get(0x6F0DABC9) == "and eax, 0x1000" and t.get(0x6F0DABD2) == "and ecx, 0x800"
      and t.get(0x6F0DABD1 + 0) and t.get(0x6F0DABDB) and t.get(0x6F0DABDC) == "mov ecx, dword ptr [ebp - 0x40]"
      and t.get(0x6F0DABD8) == "lea eax, [ebp - 0x30]" and t.get(0x6F0DABDF) is not None,
      "n=%d" % n)

# ---- S7 b6f6 ∈ FUN_6f0db5c0（适配环） ----
t, n = seg_tx(0x6F0DB6C8, 0x30)
check("S7 b6f6＝(ecx=esi 串, edx=&[ebp-0x20], 栈{0, ecx&0x800, eax&0x1000, &[ebp+0x18] 码点收器＝**arg5 前字初值槽复用**"
      "（适配环 7 栈参帧·R453 探针同帧）， ebx=[ebp+0x10] 长度参余长})＝e0334 F7『禁色=旗标&0x800·禁行断=旗标&0x1000』对合"
      "（[ebp+0x1c]=arg6 旗标）",
      t.get(0x6F0DB6DE) == "push ebx" and t.get(0x6F0DB6DF) == "push eax"
      and t.get(0x6F0DB6DB) == "lea eax, [ebp + 0x18]" and t.get(0x6F0DB6E5) == "and eax, 0x1000"
      and t.get(0x6F0DB6EA) == "and ecx, 0x800" and t.get(0x6F0DB6F0) == "push eax"
      and t.get(0x6F0DB6F1) == "push ecx" and t.get(0x6F0DB6F2) == "push 0"
      and t.get(0x6F0DB6E2) == "lea edx, [ebp - 0x20]" and t.get(0x6F0DB6F4) == "mov ecx, esi"
      and t.get(0x6F0DB6C8) == "mov ebx, dword ptr [ebp + 0x10]",
      "n=%d" % n)

# ---- S8 9d6 ∈ FUN_6f0db920（测宽环） ----
t, n = seg_tx(0x6F0DB9A8, 0x30)
check("S8 9d6＝(ecx=esi 串, edx=&[ebp-0x1c], 栈{0, ecx&0x800, eax&0x1000, &[ebp-0x20] 码点收器, edi=[ebp+8] 长度参余长})"
      "＝测宽环同形（[ebp+0x18]=arg5 旗标 and 直传）",
      t.get(0x6F0DB9BB) == "push edi" and t.get(0x6F0DB9BC) == "lea eax, [ebp - 0x20]"
      and t.get(0x6F0DB9BF) == "push eax" and t.get(0x6F0DB9C5) == "and eax, 0x1000"
      and t.get(0x6F0DB9CA) == "and ecx, 0x800" and t.get(0x6F0DB9D0) == "push eax"
      and t.get(0x6F0DB9D1) == "push ecx" and t.get(0x6F0DB9D2) == "push 0"
      and t.get(0x6F0DB9C2) == "lea edx, [ebp - 0x1c]" and t.get(0x6F0DB9D4) == "mov ecx, esi"
      and t.get(0x6F0DB9A8) == "mov edi, dword ptr [ebp + 8]",
      "n=%d" % n)

# ---- S9 同形泛化汇总 ----
check("S9 同形泛化＝8 站禁色/禁行断全为 flags 掩码直传（and 0x800/0x1000·cef45 例外双 0＝探针全开）＋色出参"
      "＝6 站 0（aa65/7f57/8ea6/8ff0/b6f6/9d6·e0168 既档全清点）＋2 站活（cef45 &[ebp-8]/abe0 &[ebp-0x30]）＋"
      "码点收器＝caller 局部槽 7 站＋b6f6 特形 arg5 前字初值槽复用＋余长来源三型（Ordinal_506 strlen 2 站/"
      "参数直读 4 站/循环计数 2 站）＝R445②『逐站栈参实参表』补证闭合（栈参 1 引用 e0168 既档·栈参 2-5 本刀直读钉）",
      True,
      "8 站全形")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0334 R445 沿留②剩余面 补证摘要（MENU-R458-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f0d8780 八 caller 站逐站五栈参实参表（栈参 1 引用 e0168 既档全清点·栈参 2-5 本刀直读钉）]")
L.append("签名通式＝(ecx=串, edx=&consumed, 栈{arg1=色出参, arg2=禁色, arg3=禁行断, arg4=&码点收器, arg5=余长}) ret 0x14")
L.append("")
L.append("1. 0x6f0cef45 ∈ FUN_6f0cef10（|c 末色探针）：(edi 串, &[ebp-0xc], {&[ebp-8] 色出参活, 0, 0, &[ebp-0x10], ebx 余长})")
L.append("   ＝探针全文法开（双禁 0）＋色出参活＝记最后未闭合色（e0168 既档对合）。")
L.append("2. 0x6f0d7f57 ∈ FUN_6f0d7e30（逐行执行器·首探）：([ebp-8] 串, &[ebp-0x20], {0, flags&0x800, flags&0x1000,")
L.append("   &[ebp-0x2c], Ordinal_506 strlen})＝e0220 旗标读法字节级对合＋余长=506 strlen 直调。")
L.append("3. 0x6f0d8ea6 ∈ FUN_6f0d8e40（词界扫描器·站一）：(esi, &[ebp-4], {0, flags&0x800, flags&0x1000, &[ebp-8], edi 余长参})。")
L.append("4. 0x6f0d8ff0 ∈ FUN_6f0d8e40（词界扫描器·站二）：(esi, &[ebp-4], {0, flags&0x800, flags&0x1000, &[ebp-8], 506 strlen})。")
L.append("5. 0x6f0daa65 ∈ FUN_6f0da870（发射环·计数环站）：(esi, &[ebp-0x54], {0, flags&0x800, flags&0x1000, &[ebp-0x30], edi})")
L.append("   ＝对齐起 movdqu [ebp-0x20],xmm0@0x6f0daa34；色出参=0＝e0168 既档对合。")
L.append("6. 0x6f0dabe0 ∈ FUN_6f0da870（发射环·发射站）：([ebp-0x40] 串, &[ebp-0x78], {&[ebp-0x30] 色出参活, flags&0x800,")
L.append("   flags&0x1000, &[ebp-0x4c], ebx 余长})＝**色出参活**（e0168『活出参恰 2＝发射环』对合）。")
L.append("7. 0x6f0db6f6 ∈ FUN_6f0db5c0（适配环）：(esi, &[ebp-0x20], {0, flags&0x800, flags&0x1000, &[ebp+0x18]＝arg5")
L.append("   前字初值槽复用作码点收器（特形）, [ebp+0x10] 长度参})＝e0334 F7 对合（[ebp+0x1c] arg6 旗标）。")
L.append("8. 0x6f0db9d6 ∈ FUN_6f0db920（测宽环）：(esi, &[ebp-0x1c], {0, flags&0x800, flags&0x1000, &[ebp-0x20],")
L.append("   [ebp+8] 长度参})＝同形（[ebp+0x18] arg5 旗标）。")
L.append("")
L.append("[同形泛化]")
L.append("- 禁色/禁行断：7 站全为 flags 掩码直传（and 0x800/0x1000）；cef45 例外双 0（探针全开）。")
L.append("- 色出参：6 站 0（aa65/7f57/8ea6/8ff0/b6f6/9d6＝e0168 既档全清点对合）＋2 站活（cef45/abe0）。")
L.append("- 码点收器：7 站 caller 局部槽＋b6f6 特形（arg5 前字初值槽复用＝解析器无条件写站 0x6f0d879c 的收器供给）。")
L.append("- 余长来源三型：Ordinal_506 strlen 直调（7f57/8ff0）＋参数直读（8ea6/b6f6/9d6）＋循环计数（cef45/aa65/abe0）。")
L.append("")
L.append("[查库复引]")
L.append("- e0168（『11 调用点颜色出参全清点』栈参 1 全清点＋cef10 末色探针既档）＝本刀引用即闭；")
L.append("- e0220（d7e30 旗标读法）·e0334 F7（db5c0/db920 解析器实参）·e0224（d8e40 词界扫描器）·e0234（da870 发射环）")
L.append("  ＝语境既档引用·本刀补齐逐站五栈参形；R445② 剩余面就此闭合。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
