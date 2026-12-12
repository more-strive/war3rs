#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""HUD CinematicPanel ctor 期隐藏面零桥字节探针（2026-12-12 WORLD-BLANK 定因窗；零 REA job）。

事实面（供 game_hud::FIRST_FRAME_CTOR_HIDDEN 消费）：
  CGameUI ctor（FUN_6f349fa0）按名建 CinematicPanel（站点 0x6f34b3aa，E-0193 事实B）之后，
  体序内随即对帧对象虚调 vt+0xd0（E-0177 极性定谳＝槽52 隐藏）——建完即隐藏。
  事实源＝在库 raw out-20261113162841-e0193a-cgameui-frames-oc3e.json（伪码
  `in_ECX[0x100]=FUN_6f0909c0(…)` 后紧跟 `(*(*in_ECX[0x100]+0xd0))()`）＋本探针 Game.dll 字节直读。

节：
  A. Game.dll 身份（sha256 基准）
  B. 建帧站→隐藏站字节锚（名串/mov ecx,imm32/E8 目标/[edi+0x400] 写读/vt+0xd0 虚调）
  C. 建帧站之后至隐藏站的线性解码（无分支无门）
  D. ctor 体全域 vt+0xd0/vt+0xd4 虚调普查（ECX 来源）
  E. MPQ 语料面：CinematicPanel.fdf 生效档身份与结构行（缺语料 SKIP）

用法：
  python -I evidence/parsers/probe_hud_cinepanel_ctorhide.py <Game.dll> [--mpq-root <dir>] [--write|--check]
  --check 与既有摘要逐字节比对（双跑同哈希口径）。
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

try:
    import capstone
except ImportError:  # pragma: no cover
    capstone = None

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_e0167_fdf_panels as mpqmod  # noqa: E402  E-0006/7 Archive
import importlib.util

_spec = importlib.util.spec_from_file_location(
    "menu_ev11_static_corpus", os.path.join(HERE, "menu-ev11-static-corpus.py"))
ev11 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ev11)  # read_file_dcl（E-0025 0x08 DCL 扇区方法）

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "hud-cinepanel-ctorhide.txt"))

# CGameUI ctor 体（E-0193：FUN_6f349fa0，6120B）。
CTOR_VA = 0x6F349FA0
CTOR_LEN = 6120
NAME_VA = 0x6F98B618
BUILD_FN = 0x6F0909C0
BUILD_SITE = 0x6F34B3AA
SLOT_STORE = 0x6F34B3B4  # mov [edi+0x400],eax
HIDE_LOAD = 0x6F34B3E8  # mov ecx,[edi+0x400]
HIDE_CALL = 0x6F34B3F0  # call dword ptr [eax+0xd0]


class PE:
    def __init__(self, path):
        self.raw = open(path, "rb").read()
        self.size = len(self.raw)
        self.sha = hashlib.sha256(self.raw).hexdigest()
        pe_off = struct.unpack_from("<I", self.raw, 0x3C)[0]
        assert self.raw[pe_off:pe_off + 4] == b"PE\0\0", "PE sig"
        coff = pe_off + 4
        nsec = struct.unpack_from("<H", self.raw, coff + 2)[0]
        opt_size = struct.unpack_from("<H", self.raw, coff + 16)[0]
        opt = coff + 20
        self.image_base = struct.unpack_from("<I", self.raw, opt + 28)[0]
        self.sections = []
        for i in range(nsec):
            s = opt + opt_size + i * 40
            name = self.raw[s:s + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize = struct.unpack_from("<I", self.raw, s + 8)[0]
            va = struct.unpack_from("<I", self.raw, s + 12)[0]
            rsize = struct.unpack_from("<I", self.raw, s + 16)[0]
            roff = struct.unpack_from("<I", self.raw, s + 20)[0]
            self.sections.append((name, va, vsize, roff, rsize))

    def off(self, va):
        rva = va - self.image_base
        for name, sva, vsize, roff, rsize in self.sections:
            if sva <= rva < sva + rsize:
                return roff + (rva - sva), name
        return None, None

    def bytes_at(self, va, n):
        off, _ = self.off(va)
        return self.raw[off:off + n]

    def cstr(self, va, cap=128):
        off, _ = self.off(va)
        end = self.raw.find(b"\0", off, off + cap)
        return self.raw[off:end if end >= 0 else off + cap]


class Rep:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.failed = 0
        self.skipped = 0

    def note(self, s):
        self.lines.append(s)

    def check(self, cond, label, detail=""):
        if cond:
            self.passed += 1
            self.lines.append(f"PASS  {label}" + (f"  [{detail}]" if detail else ""))
        else:
            self.failed += 1
            self.lines.append(f"FAIL  {label}" + (f"  [{detail}]" if detail else ""))
        return cond

    def skip(self, label):
        self.skipped += 1
        self.lines.append(f"SKIP  {label}")


def hx(b):
    return b.hex()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("game_dll")
    ap.add_argument("--mpq-root", default=None)
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    pe = PE(args.game_dll)
    rep = Rep()
    rep.note("HUD CinematicPanel ctor 期隐藏面（2026-12-12 WORLD-BLANK 定因窗）零桥字节探针")
    rep.note(f"A. Game.dll size={pe.size} sha256={pe.sha}")
    rep.check(pe.sha == GAME_SHA256, "A1 Game.dll sha256 == e04d1716…0c3a", pe.sha[:16])
    secmap = {n: (va, vs, ro, rs) for n, va, vs, ro, rs in pe.sections}
    rep.check(".text" in secmap and ".rdata" in secmap, "A2 节映像含 .text/.rdata",
              " ".join(f"{n}@0x{va:08x}" for n, va, _, _, _ in pe.sections))
    rep.check(CTOR_VA <= BUILD_SITE < HIDE_CALL < CTOR_VA + CTOR_LEN,
              f"A3 建帧站/隐藏站 ∈ ctor 体 [0x{CTOR_VA:x},0x{CTOR_VA + CTOR_LEN:x})",
              f"build=0x{BUILD_SITE:x} hide=0x{HIDE_CALL:x}")

    rep.note("")
    rep.note("B. 建帧站→隐藏站字节锚")
    name = pe.cstr(NAME_VA).decode("ascii", "replace")
    rep.check(name == "CinematicPanel", f"B1 [0x{NAME_VA:x}] 名串 == 'CinematicPanel'", name)
    b = pe.bytes_at(BUILD_SITE - 5, 5)
    rep.check(b == b"\xb9\x18\xb6\x98\x6f", f"B2 0x{BUILD_SITE - 5:x} mov ecx,0x{NAME_VA:x}", hx(b))
    b = pe.bytes_at(BUILD_SITE, 5)
    target = BUILD_SITE + 5 + struct.unpack("<i", b[1:5])[0] if b[0] == 0xE8 else None
    rep.check(b[0] == 0xE8 and target == BUILD_FN,
              f"B3 0x{BUILD_SITE:x} call 0x{BUILD_FN:x}（按名建帧 FUN_6f0909c0）", hx(b))
    b = pe.bytes_at(SLOT_STORE, 6)
    rep.check(b == b"\x89\x87\x00\x04\x00\x00",
              f"B4 0x{SLOT_STORE:x} mov [edi+0x400],eax（slot 0x100 dword 索引）", hx(b))
    b = pe.bytes_at(HIDE_LOAD, 14)
    rep.check(b == b"\x8b\x8f\x00\x04\x00\x00\x8b\x01\xff\x90\xd0\x00\x00\x00",
              f"B5 0x{HIDE_LOAD:x} mov ecx,[edi+0x400]; mov eax,[ecx]; call dword ptr [eax+0xd0]", hx(b))

    rep.note("")
    rep.note("C. 建帧站之后至隐藏站线性解码（无分支无门）")
    if capstone is None:
        rep.skip("C capstone 缺席")
    else:
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        start = BUILD_SITE + 5
        code = pe.bytes_at(start, HIDE_CALL + 6 - start)
        insns = list(md.disasm(code, start))
        contiguous = bool(insns) and insns[-1].address + insns[-1].size == HIDE_CALL + 6
        rep.check(contiguous, "C1 解码连续覆盖 [build+5, hide+6)",
                  f"{len(insns)} 条 0x{start:x}..0x{HIDE_CALL + 6:x}")
        # 控制转移判定走助记符（不依赖 capstone detail/groups）：j* 跳转族/loop*/ret*。
        is_xfer = lambda i: (i.mnemonic.startswith("j") or i.mnemonic.startswith("loop")
                             or i.mnemonic.startswith("ret"))
        transfers = [i for i in insns if is_xfer(i)]
        calls = [i for i in insns if i.mnemonic == "call"]
        rep.check(not transfers, "C2 段内零跳转/零返回（仅直 call）",
                  "; ".join(f"0x{i.address:x} {i.mnemonic} {i.op_str}" for i in transfers) or "-")
        rep.check(len(calls) == 3 and calls[-1].address == HIDE_CALL,
                  "C3 段内恰三 call（SetPoint/FUN_6f09ca50/vt+0xd0）",
                  "; ".join(f"0x{i.address:x} {i.mnemonic} {i.op_str}" for i in calls))
        for i in insns:
            rep.note(f"      0x{i.address:x}  {hx(i.bytes):<16} {i.mnemonic} {i.op_str}")

    rep.note("")
    rep.note("D. ctor 体全域 vt+0xd0/vt+0xd4 虚调普查（前导 ECX 来源）")
    if capstone is None:
        rep.skip("D capstone 缺席")
    else:
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        body = pe.bytes_at(CTOR_VA, CTOR_LEN)
        insns = list(md.disasm(body, CTOR_VA))
        covered = insns[-1].address + insns[-1].size - CTOR_VA if insns else 0
        rep.note(f"      线性解码覆盖 {covered}/{CTOR_LEN} 字节、{len(insns)} 条")
        pats = {b"\xff\x90\xd0\x00\x00\x00": 0xd0, b"\xff\x90\xd4\x00\x00\x00": 0xd4,
                b"\xff\x50\xd0": 0xd0, b"\xff\x50\xd4": 0xd4,
                b"\xff\x92\xd0\x00\x00\x00": 0xd0, b"\xff\x92\xd4\x00\x00\x00": 0xd4,
                b"\xff\x52\xd0": 0xd0, b"\xff\x52\xd4": 0xd4}
        hits = []
        for k, v in pats.items():
            i = body.find(k)
            while i >= 0:
                hits.append((CTOR_VA + i, v))
                i = body.find(k, i + 1)
        hits.sort()
        idx = {i.address: n for n, i in enumerate(insns)}
        n_d0 = n_d4 = 0
        hide_on_cine = []
        for va, v in hits:
            n = idx.get(va)
            prev = insns[n - 1] if n else None
            src = f"{prev.mnemonic} {prev.op_str}" if prev else "?"
            rep.note(f"      0x{va:x} call [reg+0x{v:x}]  前导: {src}")
            if v == 0xd0:
                n_d0 += 1
            else:
                n_d4 += 1
            if v == 0xd0 and va == HIDE_CALL:
                hide_on_cine.append(va)
        rep.note(f"      合计 vt+0xd0={n_d0} vt+0xd4={n_d4}")
        rep.check(len(hide_on_cine) == 1, "D1 隐藏站 0x6f34b3f0 在普查集恰一次",
                  f"{len(hide_on_cine)}")
        cine_sites = []
        for n, i in enumerate(insns):
            if i.mnemonic == "mov" and i.op_str.replace(" ", "") in (
                    "ecx,dwordptr[edi+0x400]", "eax,dwordptr[edi+0x400]", "edx,dwordptr[edi+0x400]",
                    "esi,dwordptr[edi+0x400]", "edi,dwordptr[edi+0x400]", "ebx,dwordptr[edi+0x400]"):
                cine_sites.append(i.address)
        rep.note("      [edi+0x400] 读站: " + (", ".join(f"0x{a:x}" for a in cine_sites) or "-"))
        rep.check(HIDE_LOAD in cine_sites, "D2 隐藏站前导读 [edi+0x400] 站在普查集",
                  f"0x{HIDE_LOAD:x}")

    rep.note("")
    rep.note("E. MPQ 语料面：CinematicPanel.fdf 生效档")
    if not args.mpq_root:
        rep.skip("E 未给 --mpq-root，语料面略")
    else:
        chain = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        data = src = None
        for arc_name in chain:
            p = os.path.join(args.mpq_root, arc_name)
            if not os.path.isfile(p):
                continue
            try:
                ar = mpqmod.Archive(p)
                d, _methods = ev11.read_file_dcl(ar, "UI\\FrameDef\\UI\\CinematicPanel.fdf")
            except Exception as e:  # 语料读失败=该档缺席面
                d = None
                rep.note(f"      {arc_name} 读取异常 {e!r}")
            if d is not None:
                data, src = d, arc_name
                break
        if data is None:
            rep.skip("E CinematicPanel.fdf 链四档不命中")
        else:
            sha16 = hashlib.sha256(data).hexdigest()[:16]
            rep.note(f"      生效档 {src} bytes={len(data)} sha256[:16]={sha16}")
            text = data.decode("utf-8", "replace")
            lines = text.split("\n")
            rep.note(f"      行数={len(lines)}")
            keys = ("Frame ", "IncludeFile", "Width", "Height", "SetPoint", "Backdrop",
                    "DecorateFileNames", "String")
            shown = 0
            for ln in lines:
                t = ln.strip()
                if t.startswith(keys) or t == "}":
                    rep.note(f"      | {t[:110]}")
                    shown += 1
            rep.check(shown > 0, "E1 生效档结构行在档", f"{shown} 行")

    body = "\n".join(rep.lines) + "\n"
    body += f"\n合计 PASS={rep.passed} FAIL={rep.failed} SKIP={rep.skipped}\n"
    if args.write:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print(f"summary written {SUMMARY_OUT}")
    if args.check:
        old = open(SUMMARY_OUT, "r", encoding="utf-8", newline="").read()
        same = old == body
        print("check:", "IDENTICAL" if same else "DIFFERS")
        if not same:
            import difflib
            for ln in difflib.unified_diff(old.splitlines(), body.splitlines(), lineterm=""):
                print(ln)
            sys.exit(1)
    print(body)
    sys.exit(1 if rep.failed else 0)


if __name__ == "__main__":
    main()
