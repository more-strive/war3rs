# -*- coding: utf-8 -*-
"""TRIGCLEAR-EV2 静态直读探针（零桥 capstone）：TriggerClearActions 执行环沿留四件的静态锚复核。

用法：
  python -I evidence/parsers/probe_trigclear_ev2_static.py          # 打印并自检
  python -I evidence/parsers/probe_trigclear_ev2_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_trigclear_ev2_static.py --check  # 校验盘面摘要字节一致

面（与 e0245.md 增补 TRIGCLEAR-EV2 节对应；emu 对拍见 probe_trigclear_ev2_emu.py）：
  S1  U-4：FUN_6f1205ce/FUN_6f120628 桩字节（FF 25 disp32＝IAT 槽 VA；e0053 事实⑧
      0x6f1205ce=Storm!#403 free、0x6f120628=#401 alloc 定谳复验）＋IAT 槽落 .idata 区间。
  S2  U-1：CTriggerAction vt 0x6f975188 slot0/slot1/slot7 直读（0x6f0218c0 共享 D0／
      0x6f278330 类特异 slot1／0x6f27a2b0 tag getter）＋CTriggerExecution vt 0x6f975214
      slot2/slot7（FUN_6f279d80 借出实例槽2/槽7 调用目标）。
  S3  清链核 FUN_6f278dc0 关键站 mnemonic 序（循环头读 [edi+0x44]／dec 载荷 rc／call [eax]
      vt[0]／free 四参序＋call 0x6f1205ce／回边 jmp）。
  S4  FUN_6f278690 插入站（alloc 实参 0xc/tag/-2/8；头插 [ebx+0x40] 端三写）。
  S5  FUN_6f27a5e0 游标/执行站（[eax+8] 首节点、[ebx+8] 载荷、call [edx+0x1c] 槽7、
      推进 [ebx+4]+jg 回边）＋FUN_6f279d80 实参站（lea eax,[ebx+0x3c]/mov ecx,esi/
      push [ebx+0x78]/push eax/call 0x6f27a5e0＝T6A 勘误候选静态锚）。
  S6  FUN_6f0218c0 D0 体全 9 条 mnemonic 序（槽7→FUN_6f0219f0→域对象槽1）。

零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针；只读盘面文件。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

SUMMARY_REL = os.path.join("evidence", "summaries", "trigclear-ev2-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def section_of(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + max(vsize, rsize):
            return name
    return "?"


def disas(data, secs, va, n):
    off = va2off(secs, va)
    return list(md.disasm(data[off : off + 96], va))[:n]


def run():
    data = open(GAME, "rb").read()
    base, secs = sections(data)
    emit("== TRIGCLEAR-EV2 静态直读（盘面 Game.dll；基址 0x%08x）==" % base)
    emit("")

    # ---------- S1 U-4 桩字节 ----------
    emit("-- S1 FUN_6f1205ce/FUN_6f120628 导入桩（FF 25 disp32＝IAT 槽 VA）--")
    for name, va in [("free#403", 0x6F1205CE), ("alloc#401", 0x6F120628)]:
        off = va2off(secs, va)
        blob = data[off : off + 6]
        ok = blob[0] == 0xFF and blob[1] == 0x25
        slot = struct.unpack_from("<I", blob, 2)[0] if ok else 0
        emit("    %s @0x%08x bytes=%s iat_slot=0x%08x（%s 节）" % (name, va, blob.hex(), slot, section_of(secs, slot)))
        check("S1.%s FF 25 形" % name, ok, blob.hex())
        check("S1.%s IAT 槽 VA 落节内" % name, section_of(secs, slot) in (".idata", ".rdata"), section_of(secs, slot))
    emit("    e0053 事实⑧定谳：0x6f1205ce=Storm!#403 free、0x6f120628=#401 alloc（勘误 E-0054「疑 CRT 块拷贝」）——本窗深体=Storm.dll 域，Game.dll 侧仅桩")
    emit("")

    # ---------- S2 U-1 vt 直读 ----------
    emit("-- S2 vt 直读（CTriggerAction 0x6f975188／CTriggerExecution 0x6f975214）--")
    vt_r = lambda va: struct.unpack_from("<I", data, va2off(secs, va))[0]
    for label, vt, idx, want in [
        ("CTriggerAction slot0", 0x6F975188, 0, 0x6F0218C0),
        ("CTriggerAction slot1", 0x6F975188, 1, 0x6F278330),
        ("CTriggerAction slot7", 0x6F975188, 7, 0x6F27A2B0),
        ("CTriggerExecution slot2", 0x6F975214, 2, 0x6F056AF0),
        ("CTriggerExecution slot7", 0x6F975214, 7, 0x6F27A2D0),
    ]:
        got = vt_r(vt + 4 * idx)
        check("S2.%s=0x%08x" % (label, want), got == want, hex(got))
    emit("    slot0=0x6f0218c0＝CAgent 五族共享 deleting-dtor（清链核 call [载荷 vt] 直达）")
    emit("    slot1=0x6f278330＝CTriggerAction 类特异析构带（e0211 行 180：动作链拆解体；[this+0x24]=编译函数对象 rc--→vt 降 CAgent→位0 free）")
    emit("")

    # ---------- S3 清链核关键站 ----------
    emit("-- S3 FUN_6f278dc0 清链核关键站 mnemonic 序 --")
    for label, va, n, want in [
        ("循环头读 [edi+0x44]", 0x6F278DF0, 3, [("mov", "eax"), ("test", "eax"), ("jle", None)]),
        ("载荷 rc dec", 0x6F278E0E, 1, [("dec", None)]),
        ("vt[0] 析构 mov+call [eax]", 0x6F278E13, 2, [("mov", "eax"), ("call", None)]),
        ("free 四参 push 序", 0x6F278E6B, 5, [("push", "0"), ("push", "-2"), ("push", "0x6fb887e8"), ("push", "esi"), ("call", None)]),
        ("回边 jmp 0x6f278df0", 0x6F278E7A, 1, [("jmp", "0x6f278df0")]),
    ]:
        ins = disas(data, secs, va, n)
        ok = len(ins) == n
        det = []
        for i, ins_i in enumerate(ins):
            det.append("%s %s" % (ins_i.mnemonic, ins_i.op_str))
            w = want[i]
            if w[0] is not None and ins_i.mnemonic != w[0]:
                ok = False
            if w[1] is not None and ins_i.op_str.split(",")[0].strip() != w[1]:
                ok = False
        check("S3.%s" % label, ok, " | ".join(det))
    fcall = disas(data, secs, 0x6F278E75, 1)[0]
    check("S3.free call 目标=0x6f1205ce", fcall.op_str == "0x6f1205ce", fcall.op_str)
    emit("")

    # ---------- S4 FUN_6f278690 插入站 ----------
    emit("-- S4 FUN_6f278690 AddAction 核插入站 --")
    ins = disas(data, secs, 0x6F2786BD, 5)
    seq = [(i.mnemonic, i.op_str) for i in ins]
    want = [("push", "8"), ("push", "-2"), ("push", "0x6fb887e8"), ("push", "0xc"), ("call", "0x6f120628")]
    check("S4.alloc 实参序 (0xc,tag,-2,8)→call 0x6f120628", seq == want, " | ".join("%s %s" % s for s in seq))
    ins2 = disas(data, secs, 0x6F27871F, 8)
    seq2 = [(i.mnemonic, i.op_str) for i in ins2]
    want2 = [("mov", None), ("xor", "esi"), ("mov", None), ("mov", None), ("mov", None), ("mov", None), ("mov", None), ("mov", None)]
    ok2 = all(a[0] == b[0] for a, b in zip(seq2, want2))
    check("S4.头插七站 mnemonic 序", ok2, " | ".join("%s %s" % s for s in seq2))
    check("S4.尾站写 [ebx+0x40]=edx（头插）", seq2[-1][1].endswith("[ebx + 0x40], edx"), seq2[-1][1])
    emit("")

    # ---------- S5 FUN_6f27a5e0 游标/执行站＋FUN_6f279d80 实参站 ----------
    emit("-- S5 FUN_6f27a5e0 游标/执行站＋FUN_6f279d80 实参站 --")
    for label, va, want_mn in [
        ("首节点读 [eax+8]", 0x6F27A631, [("mov", "ebx"), ("mov", None), ("test", "ebx"), ("jle", None)]),
        ("载荷读 [ebx+8]", 0x6F27A6C1, [("mov", "ebx"), ("test", "ebx"), ("je", None)]),
        ("载荷槽7 call [edx+0x1c]", 0x6F27A6CD, [("mov", "edx"), ("mov", "ecx"), ("mov", "edi"), ("call", None)]),
        ("推进 [ebx+4]", 0x6F27A70B, [("mov", "ebx"), ("mov", "edi"), ("mov", "ebx"), ("mov", None), ("test", "ebx"), ("jg", None)]),
    ]:
        ins = disas(data, secs, va, len(want_mn))
        ok = all(i.mnemonic == w[0] for i, w in zip(ins, want_mn))
        det = " | ".join("%s %s" % (i.mnemonic, i.op_str) for i in ins)
        check("S5.%s" % label, ok, det)
    check("S5.推进回边 jg 0x6f27a640", disas(data, secs, 0x6F27A719, 1)[0].op_str == "0x6f27a640",
          disas(data, secs, 0x6F27A719, 1)[0].op_str)
    ins6 = disas(data, secs, 0x6F279E27, 4)
    seq6 = [(i.mnemonic, i.op_str) for i in ins6]
    want6 = [("lea", "eax, [ebx + 0x3c]"), ("mov", "ecx, esi"), ("push", None), ("push", "eax")]
    ok6 = all((w[1] is None and a[0] == w[0]) or (a[0], a[1]) == (w[0], w[1]) for a, w in zip(seq6, want6))
    check("S5.279d80 实参站 lea eax,[ebx+0x3c]/mov ecx,esi/push…", ok6, " | ".join("%s %s" % s for s in seq6))
    check("S5.279d80 push [ebx+0x78]（waitOnSleeps）", seq6[2][1] == "dword ptr [ebx + 0x78]", seq6[2][1])
    check("S5.279d80 call 0x6f27a5e0", disas(data, secs, 0x6F279E30, 1)[0].op_str == "0x6f27a5e0",
          disas(data, secs, 0x6F279E30, 1)[0].op_str)
    emit("    T6A emu 位级互证：FUN_6f27a5e0 ECX=借出实例（非 trig）、param_1=trig+0x3c——e0211/e0211p「会话+0x3c」读法勘误候选")
    emit("")

    # ---------- S6 D0 体 ----------
    emit("-- S6 FUN_6f0218c0 CAgent 共享 D0 体（9 条全录）--")
    ins9 = disas(data, secs, 0x6F0218C0, 12)
    det9 = " | ".join("%s %s" % (i.mnemonic, i.op_str) for i in ins9)
    emit("    " + det9)
    mn9 = [i.mnemonic for i in ins9]
    check("S6.D0 mnemonic 序（12 条到 ret）", mn9[:7] == ["push", "mov", "mov", "call", "mov", "call", "push"] and mn9[-3:] == ["call", "pop", "ret"],
          str(mn9))
    check("S6.域对象槽1 call [eax+4] 站", ins9[9].mnemonic == "call" and ins9[9].op_str.endswith("[eax + 4]"), ins9[9].op_str)
    check("S6.槽7 call [eax+0x1c] 站", ins9[3].mnemonic == "call" and ins9[3].op_str.endswith("[eax + 0x1c]"), ins9[3].op_str)
    check("S6.FUN_6f0219f0 站", ins9[5].op_str == "0x6f0219f0", ins9[5].op_str)
    emit("    域对象槽1 站＝call [eax+4]（[FUN_6f0219f0 返回+0x70] 域对象 vt 槽1）＝AGILE 运行期域（vtable 运行期填充，静态不可达＝U-1 深尾沿留）")

    emit("")
    ok = sum(1 for _, v in CHECKS if v)
    emit("-- 断言 %d 项：PASS=%d FAIL=%d --" % (len(CHECKS), ok, len(CHECKS) - ok))
    return len(CHECKS) - ok


def main():
    argv = sys.argv[1:]
    path = SUMMARY_REL  # 相对仓库根（CWD=repo root 跑，先例 probe_jgap_ev_emu.py 同式）
    fails = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in argv:
        if fails:
            print("存在 FAIL=%d，拒绝落盘" % fails)
            return 1
        old = open(path, "rb").read() if os.path.exists(path) else None
        blob = text.encode("utf-8")
        if old == blob:
            print("摘要无变化（同哈希）")
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "wb").write(blob)
        print("sha256", hashlib.sha256(blob).hexdigest())
    elif "--check" in argv:
        old = open(path, "rb").read() if os.path.exists(path) else b""
        same = old == text.encode("utf-8")
        print("--check", "OK 同哈希" if same else "MISMATCH")
        return 0 if same else 1
    else:
        print(text, end="")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
