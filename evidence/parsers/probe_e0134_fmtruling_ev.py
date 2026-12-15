# -*- coding: utf-8 -*-
r"""E-0134 AUDIO-EV22② fmt 截写勘误候选裁定＝真形字节独立复证（2026-12-16，音频线轮 54
AUDIO-TAIL-EV 裁定窗；零桥 capstone＋PE 直读通道）。

裁定面：audio 台账轮 53 沿留①「EV22② fmt 截写勘误候选归其档裁定（仍开放·e0134 域）」
＝轮 46 AUDIO-WATER-SLK-EV 在 e0134.md 增补 AUDIO-EV23 节登记的勘误候选（登记不翻原文，
归其档裁定）：
  - EV22②（AUDIO-EV22 节）登记「Storm!Ordinal_578(目的,0x104,'%s\%s\%s'@0x6fa5308c,
    &DirBuf,&FileBuf,&FileBuf,j,'.mdl'@0x6f970c50)」——fmt 引文 '%s\%s\%s'（8 字节）。
  - EV23②（AUDIO-EV23 节）字节钉真形 b'%s\%s\%s%1d%s\0'＝'%s\%s\%s%1d%s'（13 字节），
    指认 EV22② 引文为截写，j 与 '.mdl' 为 %1d/%s 格式消费位非死参。
本窗裁定＝不采信任何一窗转录、直接对 Game.dll 真字节独立复证后裁定候选成立与否，
登记不翻原文（EV22② 原文维持，裁定注记追记）。

零桥真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S0  Game.dll sha256 门。
  S1  fmt@0x6fa5308c 真字节：13 字节串＋NUL@13；EV22② 引文形 b'%s\\%s\\%s'（8 字节）
      ＝严格前缀（截写机制字节级实证）；余段 bytes[8:13]=b'%1d%s'；24B 邻域窗。
  S2  ext@0x6f970c50=b'.mdl\0'＋旁证常量 0x6fa53070='waterID'/0x6fa53078='TerrainArt\Water'
      （EV23② 旁证对独立复证）。
  S3  调用站站级钉（FUN_6f6e4d10 尾段，0x6f6e4d8c 真指令界起）：三臂列号站
      （0x6f6e4d8c lea [esi+0x1a]／0x6f6e4d91 mov ecx,0x18／0x6f6e4d98 mov ecx,0x16）
      ＋vt 槽 5 取值站 0x6f6e4db1 call [eax+0x14]＋Storm!Ordinal_578 装配链 push 序
      8 参（ext/j/&FileBuf/&FileBuf/&DirBuf/fmt/0x104/目的）＋caller 清栈 add esp,0x20
      ＝8×4 cdecl vararg 形＋mov eax,1 返 1＋ret 0x14＝5 栈参；
      计算断言＝格式消费位数（count('%s')==4＋count('%1d')==1＝5）≡ fmt 后 vararg 数（5）
      1:1 对应＝j/'.mdl' 为消费位非死参的机械证明。
  S4  thunk 0x6f1205d4 六字节 ff25c4e5946f＝jmp [0x6f94e5c4]；IAT 槽 u32=0x80000242
      ＝按序号导入 flag|0x242（578）＝Storm.dll!Ordinal_578 机械定谳。
  S5  imm32 消费站普查（全文件）：fmt 0x6fa5308c 恰 1 站（文件偏移 0x6e41ca·prev=0x68
      push·VA 0x6f6e4dc9∈FUN_6f6e4d10 [0x6f6e4d10,0x6f6e4df7)）＝单消费站；
      thunk imm32 0x6f94e5c4 恰 1 站（off 0x11f9d6·prev=0x25）；ext 0x6f970c50 14 站
      （共享 '.mdl' 常量·含本站 off 0x6e41b5→VA 0x6f6e4db4）。

用法：python -I evidence/parsers/probe_e0134_fmtruling_ev.py [--write|--check]
（--write 跑断言并写摘要；--check 复跑断言不写盘；摘要双跑同哈希由窗口侧 sha256sum 复核。）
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-fmtruling-audio-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []

FMT_VA = 0x6FA5308C
EXT_VA = 0x6F970C50
NB_WATERID_VA = 0x6FA53070
NB_BASEPATH_VA = 0x6FA53078
BODY_LO, BODY_HI = 0x6F6E4D10, 0x6F6E4DF7
DIS_LO = 0x6F6E4D8C
THUNK_VA = 0x6F1205D4
IAT_SLOT = 0x6F94E5C4

FMT_TRUE = b"%s\\%s\\%s%1d%s"          # 13 字节真形
FMT_EV22_CITE = b"%s\\%s\\%s"          # 8 字节（EV22② 登记引文形）
FMT_TAIL = b"%1d%s"                    # bytes[8:13]
FMT_WIN24 = FMT_TRUE + b"\x00\x00\x00" + b"WESTRING"  # 24B 邻域窗


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    img = Image(GAME_DLL)
    raw = img.r(FMT_VA, 24)
    ok_true = raw[:13] == FMT_TRUE
    check("s1:fmt_true13", ok_true, repr(raw[:13]))
    ok_nul = raw[13] == 0
    check("s1:fmt_nul@13", ok_nul, "byte13=%02x" % raw[13])
    ok_prefix = raw[:8] == FMT_EV22_CITE
    check("s1:ev22cite_prefix8", ok_prefix, repr(raw[:8]))
    ok_tail = raw[8:13] == FMT_TAIL
    check("s1:tail_1d_s", ok_tail, repr(raw[8:13]))
    ok_win = raw == FMT_WIN24
    check("s1:win24", ok_win, repr(raw))
    tag_true = "OK" if ok_true and ok_nul else "MISMATCH"
    tag_pre = "OK" if ok_prefix else "MISMATCH"
    tag_tail = "OK" if ok_tail else "MISMATCH"
    tag_win = "OK" if ok_win else "MISMATCH"
    w("== S1 fmt@0x6fa5308c 真字节与截写机制 ==")
    w("  真形 13B b'" + FMT_TRUE.decode("latin1") + "'＋NUL@13＝" + tag_true)
    w("  EV22② 引文形 8B b'" + FMT_EV22_CITE.decode("latin1")
      + "'＝严格前缀＝" + tag_pre + "（截写＝前缀截断机制字节级实证）")
    w("  余段 bytes[8:13]=b'" + FMT_TAIL.decode("latin1") + "'＝" + tag_tail)
    w("  24B 邻域窗＝" + tag_win + "（尾随 NUL×3＋'WESTRING' 邻串）")


def run_s2():
    img = Image(GAME_DLL)
    ext = img.r(EXT_VA, 8)
    ok_ext = ext == b".mdl\x00\x00\x00\x00"
    check("s2:ext_mdl", ok_ext, repr(ext))
    nb1 = img.r(NB_WATERID_VA, 8)
    ok_nb1 = nb1 == b"waterID\x00"
    check("s2:nb_waterid", ok_nb1, repr(nb1))
    nb2 = img.r(NB_BASEPATH_VA, 17)
    ok_nb2 = nb2 == b"TerrainArt\\Water\x00"
    check("s2:nb_basepath", ok_nb2, repr(nb2))
    w("== S2 ext 与旁证常量（EV23② 旁证对独立复证）==")
    w("  ext@0x6f970c50=b'.mdl\\0'＝%s" % ("OK" if ok_ext else "MISMATCH"))
    w("  0x6fa53070='waterID'＝%s／0x6fa53078='TerrainArt\\Water'＝%s"
      % ("OK" if ok_nb1 else "MISMATCH", "OK" if ok_nb2 else "MISMATCH"))


def n(s):
    return s.replace(" ", "")


def run_s3():
    img = Image(GAME_DLL)
    start = img.r(DIS_LO, BODY_HI - DIS_LO)
    ins_list = list(img.md.disasm(start, DIS_LO))
    ins = {x.address: n("%s %s" % (x.mnemonic, x.op_str)) for x in ins_list}

    def pin(addr, want):
        got = ins.get(addr)
        ok = got == n(want)
        check("s3:%08x" % addr, ok, "got %r want %r" % (got, n(want)))
        return ok

    w("== S3 调用站站级钉（FUN_6f6e4d10 尾段·0x6f6e4d8c 真指令界）==")
    # 三臂列号站（EV22② 登记站复钉＝本窗反汇编界与在档站对合）
    ok1 = pin(0x6F6E4D8C, "lea ecx, [esi + 0x1a]")
    ok2 = pin(0x6F6E4D91, "mov ecx, 0x18")
    ok3 = pin(0x6F6E4D98, "mov ecx, 0x16")
    w("  三臂列号站 0x6f6e4d8c/91/98＝%s" % ("OK" if ok1 and ok2 and ok3 else "MISMATCH"))
    # vt 槽 5 取值站
    ok4 = pin(0x6F6E4DB1, "call dword ptr [eax + 0x14]")
    w("  vt 槽 5 取值站 0x6f6e4db1 call [eax+0x14]＝%s" % ("OK" if ok4 else "MISMATCH"))
    # Storm!Ordinal_578 装配链 push 序（cdecl vararg 8 参·逆序压栈）
    ok5 = pin(0x6F6E4DB4, "push 0x6f970c50")
    ok6 = pin(0x6F6E4DB9, "push ebx")
    ok7 = pin(0x6F6E4DBA, "lea eax, [ebp - 0x108]")
    ok8 = pin(0x6F6E4DC0, "push eax")
    ok9 = pin(0x6F6E4DC1, "push eax")
    ok10 = pin(0x6F6E4DC2, "lea eax, [ebp - 0x20c]")
    ok11 = pin(0x6F6E4DC8, "push eax")
    ok12 = pin(0x6F6E4DC9, "push 0x6fa5308c")
    ok13 = pin(0x6F6E4DCE, "push dword ptr [ebp + 0x14]")
    ok14 = pin(0x6F6E4DD1, "push dword ptr [ebp - 0x210]")
    ok15 = pin(0x6F6E4DD7, "call 0x6f1205d4")
    w("  装配链 push 序＝%s（arg8 '.mdl'@db4→arg7 j[ebx]@db9→arg6/5 &FileBuf@dc0/dc1"
      % ("OK" if ok5 and ok6 and ok7 and ok8 and ok9 else "MISMATCH"))
    w("    →arg4 &DirBuf@dc8→arg3 fmt@dc9→arg2 0x104[d ebp+0x14]@dce→arg1 目的[d ebp-0x210]@dd1→call thunk@dd7）＝%s"
      % ("OK" if ok10 and ok11 and ok12 and ok13 and ok14 and ok15 else "MISMATCH"))
    # 尾段：清栈与返回
    ok16 = pin(0x6F6E4DDF, "add esp, 0x20")
    ok17 = pin(0x6F6E4DE4, "mov eax, 1")
    ok18 = pin(0x6F6E4DF4, "ret 0x14")
    w("  caller 清栈 add esp,0x20＝%s（8 参×4 cdecl vararg）／返 1＝%s／ret 0x14＝%s（5 栈参）"
      % ("OK" if ok16 else "MISMATCH", "OK" if ok17 else "MISMATCH", "OK" if ok18 else "MISMATCH"))
    # 计算断言：格式消费位 ↔ vararg 1:1
    n_s = FMT_TRUE.count(b"%s")
    n_1d = FMT_TRUE.count(b"%1d")
    spec = n_s + n_1d
    pushes = [a for a in ins if ins[a].startswith("push") and 0x6F6E4DB4 <= a < 0x6F6E4DD7]
    ok19 = (n_s == 4 and n_1d == 1 and spec == 5)
    check("s3:spec_count", ok19, "%%s=%d %%1d=%d spec=%d" % (n_s, n_1d, spec))
    ok20 = len(pushes) == 8
    check("s3:push_count8", ok20, "pushes=%s" % [hex(a) for a in pushes])
    ok21 = ok16 and len(pushes) == 8  # add esp,0x20 == 8*4 已由 ok16 钉
    check("s3:vararg5_eq_spec5", ok21 and spec == len(pushes) - 3, "varargs after fmt=%d spec=%d" % (len(pushes) - 3, spec))
    tag_calc = "OK" if ok19 and ok20 and ok21 else "MISMATCH"
    w("  计算断言＝" + tag_calc + " 消费位（'" + b"%s".decode("latin1") + "'×4＋'"
      + b"%1d".decode("latin1") + "'×1＝5）≡ fmt 后 vararg 5（8 push−fmt/0x104/目的）1:1")
    w("    ⇒ j→" + b"%1d".decode("latin1") + "、'.mdl'→" + b"%s".decode("latin1")
      + " 为格式消费位非死参＝截写勘误候选机械证明")


def run_s4():
    img = Image(GAME_DLL)
    tb = img.r(THUNK_VA, 6)
    ok1 = tb == b"\xff\x25\xc4\xe5\x94\x6f"
    check("s4:thunk_bytes", ok1, tb.hex())
    u = img.u32(IAT_SLOT)
    ok2 = u == 0x80000242
    check("s4:iat_ordinal578", ok2, "0x%08x" % u)
    w("== S4 thunk 与 IAT ==")
    w("  thunk 0x6f1205d4＝ff25c4e5946f＝jmp [0x6f94e5c4]＝%s" % ("OK" if ok1 else "MISMATCH"))
    w("  IAT 槽 0x6f94e5c4 u32=0x80000242＝按序号导入 flag|0x242(578)＝Storm.dll!Ordinal_578＝%s"
      % ("OK" if ok2 else "MISMATCH"))


def run_s5():
    img = Image(GAME_DLL)
    d = img.data

    def scan(va):
        pat = struct.pack("<I", va)
        hits = []
        i = d.find(pat)
        while i >= 0:
            sec = None
            for name, v, vs, ra, rs in img.secs:
                if ra <= i < ra + rs:
                    sec = name
                    break
            hits.append((i, sec, d[i - 1]))
            i = d.find(pat, i + 1)
        return hits

    w("== S5 imm32 消费站普查（全文件）==")
    h_fmt = scan(FMT_VA)
    ok1 = len(h_fmt) == 1
    check("s5:fmt_imm32_one", ok1, str([(hex(o), s, "%02x" % p) for o, s, p in h_fmt]))
    # 偏移→VA 映射：0x6e41ca ∈ .text（ra=0x400）；imm32 操作数 VA＝指令站址+1
    ok2 = False
    if h_fmt:
        off, sec, prev = h_fmt[0]
        va = 0x6F001000 + (off - 0x400)
        ok2 = (sec == ".text" and prev == 0x68 and va == 0x6F6E4DCA
               and va - 1 == 0x6F6E4DC9 and BODY_LO <= va - 1 < BODY_HI)
        check("s5:fmt_site_in_body", ok2, "off=%s operand_va=%08x insn=%08x prev=%02x" % (hex(off), va, va - 1, prev))
        w("  fmt 0x6fa5308c imm32 恰 1 站＝%s（off 0x6e41ca·操作数 VA 0x6f6e4dca＝指令站 0x6f6e4dc9+1·prev=0x68 push·指令∈FUN_6f6e4d10 [%08x,%08x)）"
          % ("OK" if ok2 else "MISMATCH", BODY_LO, BODY_HI))
    else:
        check("s5:fmt_site_in_body", False, "no hits")
        w("  fmt imm32 零命中＝MISMATCH")
    h_thunk = scan(IAT_SLOT)
    ok3 = len(h_thunk) == 1 and h_thunk[0] == (0x11F9D6, ".text", 0x25)
    check("s5:thunk_imm32_one", ok3, str([(hex(o), s, "%02x" % p) for o, s, p in h_thunk]))
    w("  thunk imm32 0x6f94e5c4 恰 1 站＝%s（off 0x11f9d6·prev=0x25＝jmp [imm32]）"
      % ("OK" if ok3 else "MISMATCH"))
    h_ext = scan(EXT_VA)
    ok4 = len(h_ext) == 14
    check("s5:ext_imm32_14", ok4, "hits=%d" % len(h_ext))
    ok5 = (0x6E41B5, ".text", 0x68) in h_ext
    check("s5:ext_contains_oursite", ok5, "off 0x6e41b5→VA 0x6f6e4db4")
    w("  ext 0x6f970c50 imm32 14 站＝%s（共享 '.mdl' 常量·含本站 off 0x6e41b5→VA 0x6f6e4db4）＝%s"
      % ("OK" if ok4 else "MISMATCH", "OK" if ok5 else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0134_fmtruling_ev.py [--write|--check]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
    text = "\n".join(LINES) + "\n"
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
