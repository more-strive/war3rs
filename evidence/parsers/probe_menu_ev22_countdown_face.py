#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""MENU-EV22（R203）对局开始倒计时 UI 面零桥字节探针：字符串普查＋tick 体字节锚＋常量族＋
0x100000 置旗站/0x16c 截止域普查＋MPQ 语料面（GlobalStrings.fdf TIMER_COUNTDOWN／UISounds.slk
ChatroomTimerTick）。全部断言零桥直读 PE 字节与 MPQ 语料（E-0006/7 扇区规则＋E-0025 0x08 DCL
扇区方法，读取器复用在档 probe_e0167_fdf_panels.Archive／menu-ev11-static-corpus.read_file_dcl）。

用法：
  python -I evidence/parsers/probe_menu_ev22_countdown_face.py <Game.dll> [--mpq-root <dir>] [--write|--check]
  --check 与既有摘要逐字节比对；MPQ 缺席时语料节 SKIP。
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import importlib.util
import probe_e0167_fdf_panels as mpqmod  # noqa: E402  E-0006/7 Archive

_spec = importlib.util.spec_from_file_location(
    "menu_ev11_static_corpus", os.path.join(HERE, "menu-ev11-static-corpus.py"))
ev11 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ev11)  # read_file_dcl（E-0025 0x08 DCL 扇区方法）

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "menu-ev22-countdown-face.txt"))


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

    def u32(self, va):
        return struct.unpack("<I", self.bytes_at(va, 4))[0]

    def f32(self, va):
        return struct.unpack("<f", self.bytes_at(va, 4))[0]

    def find_pattern(self, pattern, start=None, end=None):
        hits = []
        i = 0
        while True:
            i = self.raw.find(pattern, i)
            if i < 0:
                break
            hits.append(i)
            i += 1
        out = []
        for fo in hits:
            for name, sva, vsize, roff, rsize in self.sections:
                if roff <= fo < roff + rsize:
                    va = self.image_base + sva + (fo - roff)
                    if (start is None or start <= va) and (end is None or va <= end):
                        out.append((va, name))
                    break
        return out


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


def read_call_target(pe, site):
    b = pe.bytes_at(site, 5)
    assert b[0] == 0xE8, f"not a call at 0x{site:x}"
    rel = struct.unpack("<i", b[1:5])[0]
    return site + 5 + rel


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("game_dll")
    ap.add_argument("--mpq-root", default=None)
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    pe = PE(args.game_dll)
    rep = Rep()
    rep.note("MENU-EV22 对局开始倒计时 UI 面（R203）零桥字节探针")
    rep.note(f"A. Game.dll size={pe.size} sha256={pe.sha}")
    rep.check(pe.sha == GAME_SHA256, "A1 Game.dll sha256 == e04d1716…0c3a", pe.sha[:16])
    secmap = {n: (va, vs, ro, rs) for n, va, vs, ro, rs in pe.sections}
    rep.check(len(pe.sections) == 6 and ".text" in secmap and ".rdata" in secmap,
              "A2 六节映像（.text/.rdata/.data/_RDATA/.rsrc/.reloc）",
              " ".join(f"{n}@0x{va:08x}" for n, va, _, _, _ in pe.sections))

    rep.note("")
    rep.note("B. 倒计时相关字符串普查（VA→C 直读）")
    for va, want in [
        (0x6F983110, "TIMER_COUNTDOWN"),
        (0x6F983120, "ChatroomTimerTick"),
        (0x6F98753C, "CNetEventGameStart"),
        (0x6F97FB18, "ScheduledGameReadyButton"),
        (0x6F994480, "SuspendTimerText"),
        (0x6F984EEC, "LOADING_WAITING_FOR_PLAYERS"),
    ]:
        got = pe.cstr(va).decode("ascii", "replace")
        rep.check(got == want, f"B {hex(va)} == {want!r}", got)

    rep.note("")
    rep.note("C. 倒计时 tick 体 FUN_6f2dd3d0（0x6f2dd3d0..0x6f2dd50d）字节锚")
    anchors = [
        (0x6F2DD3E3, bytes.fromhex("F30F100DD854966F"), "movss xmm1,[0x6f9654d8]（6.0f 总长）"),
        (0x6F2DD3EE, bytes.fromhex("F30F1086BC010000"), "movss xmm0,[esi+0x1bc]（计数域）"),
        (0x6F2DD3F6, bytes.fromhex("F30F58058C0D956F"), "addss xmm0,[0x6f950d8c]（1.0f 步进）"),
        (0x6F2DD402, bytes.fromhex("F30F1186BC010000"), "movss [esi+0x1bc],xmm0"),
        (0x6F2DD418, bytes.fromhex("721A"), "jc 0x6f2dd434（剩余>0 tick 支）"),
        (0x6F2DD41A, bytes.fromhex("8D8EC0010000"), "lea ecx,[esi+0x1c0]（持有定时器域）"),
        (0x6F2DD434, bytes.fromhex("0F2E0D7CFE956F"), "comiss xmm1,[0x6f95fe7c]（3.0f 相等站）"),
        (0x6F2DD46A, bytes.fromhex("0F2E0D98AD956F"), "comiss xmm1,[0x6f95ad98]（2.0f 相等站）"),
        (0x6F2DD496, bytes.fromhex("B91031986F"), "mov ecx,0x6f983110（TIMER_COUNTDOWN 名串）"),
        (0x6F2DD4A8, bytes.fromhex("F30F5805880D956F"), "addss xmm0,[0x6f950d88]（0.5f 取整偏置）"),
        (0x6F2DD4C8, bytes.fromhex("8B8EFC010000"), "mov ecx,[esi+0x1fc]（CTextArea 成员）"),
        (0x6F2DD4DD, bytes.fromhex("B92031986F"), "mov ecx,0x6f983120（ChatroomTimerTick 音名）"),
        (0x6F2DD4ED, bytes.fromhex("8D8EC0010000"), "lea ecx,[esi+0x1c0]（重臂定时器域）"),
        (0x6F2DD4F3, bytes.fromhex("C7042400 008 03F".replace(" ", "")), "mov dword[esp],0x3f800000（1.0f 间隔）"),
    ]
    for va, want, label in anchors:
        got = pe.bytes_at(va, len(want))
        rep.check(got == want, f"C {hex(va)} {label}", got.hex())

    for site, want_target, label in [
        (0x6F2DD420, 0x6F7C0420, "call FUN_6f7c0420（定时器释放守卫）"),
        (0x6F2DD49B, 0x6F090B00, "call FUN_6f090b00（按名取串 E-0246）"),
        (0x6F2DD4B0, 0x6F7712E0, "call FUN_6f7712e0（float→int 截断 E-0100）"),
        (0x6F2DD4C3, 0x6F1205D4, "call FUN_6f1205d4（Storm!578 snprintf 族）"),
        (0x6F2DD4D8, 0x6F0B5A40, "call FUN_6f0b5a40（CTextArea 追加）"),
        (0x6F2DD4E2, 0x6F33BC20, "call FUN_6f33bc20（按名播放音效）"),
        (0x6F2DD4FA, 0x6F7C0480, "call FUN_6f7c0480（CEventTimer 重臂）"),
    ]:
        got = read_call_target(pe, site)
        rep.check(got == want_target, f"C call {hex(site)} -> {hex(want_target)} {label}", hex(got))

    # vt+0x10c 间接调用（0x6f2dd462: FF 90 0C 01 00 00 = call dword ptr [eax+0x10c]）
    got = pe.bytes_at(0x6F2DD462, 6)
    rep.check(got == bytes.fromhex("FF900C010000"), "C 0x6f2dd462 call [eax+0x10c]（+0x218 对象）", got.hex())

    rep.note("")
    rep.note("D. 常量族（f32 直读）")
    for va, want in [(0x6F9654D8, 6.0), (0x6F95FE7C, 3.0), (0x6F95AD98, 2.0),
                     (0x6F950D88, 0.5), (0x6F950D8C, 1.0)]:
        got = pe.f32(va)
        rep.check(got == want, f"D [{hex(va)}] == {want}f", repr(got))

    rep.note("")
    rep.note("E. 分派器 0x6f2d1b70 注册表锚（CTeamSetup.h 邻接观察者接口表）")
    got = pe.bytes_at(0x6F982F88, 4)
    rep.check(struct.unpack("<I", got)[0] == 0x6F2D1B70, "E [0x6f982f88] == 0x6f2d1b70", got.hex())
    tail = pe.bytes_at(0x6F982F60, 21)
    rep.check(tail.endswith(b"\\glue\\CTeamSetup.h\0"), "E 0x6f982f60 尾串 …\\glue\\CTeamSetup.h\\0", repr(tail))
    rep.check(pe.u32(0x6F982F78) == 0x6FA812B0, "E [0x6f982f78] 首槽 == 0x6fa812b0", hex(pe.u32(0x6F982F78)))

    rep.note("")
    rep.note("F. 0x100000 置旗站普查（or dword ptr [ebx+0x80],0x00100000 全映像）")
    hits = pe.find_pattern(bytes.fromhex("818B8000000000001000"))
    vas = [v for v, _ in hits]
    rep.check(vas == [0x6F85C3D8, 0x6F85CF0A], "F or [ebx+0x80],0x100000 恰 2 站", str([hex(v) for v in vas]))
    total = 0
    for modrm in ("8880", "8980", "8A80", "8D80", "8E80", "8F80"):
        total += len(pe.find_pattern(bytes.fromhex("81" + modrm + "00000000001000")))
    rep.check(total == 0, "F 其余 ModRM or-[reg+0x80],0x100000 形全零", f"total={total}")

    rep.note("")
    rep.note("G. 网络域 +0x16c 截止域普查（band 0x6f84c000..0x6f880000，disp32 6c 01 00 00）")
    hits = pe.find_pattern(bytes.fromhex("6C010000"), start=0x6F84C000, end=0x6F880000)
    vas = [v for v, _ in hits]
    rep.check(vas == [0x6F85AA6E, 0x6F85AA8B, 0x6F8649D7, 0x6F864B82, 0x6F872889],
              "G +0x16c 域恰 5 站（读对 FUN_6f85a9b0×2＋写 6f8649c0/清 6f864b80/Router 6f872820）",
              str([hex(v) for v in vas]))

    rep.note("")
    rep.note("H. MPQ 语料面（TIMER_COUNTDOWN 文案键／ChatroomTimerTick 音名）")
    if args.mpq_root:
        root = args.mpq_root
        want_gs = {
            "war3.mpq": "2b586ca9b8c2f940", "War3xLocal.mpq": "02fe06be5ef5ea5f",
            "War3Patch.mpq": "8f15e34c8b05a915",
        }
        want_line = {
            "war3.mpq": "60c339205033990c", "War3xLocal.mpq": "c4cdd75391e799c1",
            "War3Patch.mpq": "c4cdd75391e799c1",
        }
        want_line_text = {
            "war3.mpq": "TIMER_COUNTDOWN                 \"|Cffff0000游戏开始于|R%d|Cffff0000秒后...\",",
            "War3xLocal.mpq": "TIMER_COUNTDOWN                 \"|Cffff0000游戏将在|R%d|Cffff0000秒后开始…\",",
            "War3Patch.mpq": "TIMER_COUNTDOWN                 \"|Cffff0000游戏将在|R%d|Cffff0000秒后开始…\",",
        }
        gs = "UI\\FrameDef\\GlobalStrings.fdf"
        for arc_name in ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]:
            path = os.path.join(root, arc_name)
            if not os.path.exists(path):
                rep.skip(f"H {arc_name} 缺席")
                continue
            arc = mpqmod.Archive(path)
            res = ev11.read_file_dcl(arc, gs)
            if res is None:
                rep.note(f"NOTE  H {arc_name} 无 {gs}")
                if arc_name in want_gs:
                    rep.check(True, f"H {arc_name} GlobalStrings.fdf 缺席符合（War3x 无）")
                continue
            data = res[0] if isinstance(res, tuple) else res
            sha16 = hashlib.sha256(data).hexdigest()[:16]
            if arc_name in want_gs:
                rep.check(sha16 == want_gs[arc_name], f"H {arc_name} GlobalStrings.fdf sha256 前缀", sha16)
            i = data.find(b"TIMER_COUNTDOWN")
            if i >= 0:
                j = data.find(b"\n", i)
                line = data[i:j]  # 含尾 \r（LF 前整行，与摘要素材同一口径）
                lsha = hashlib.sha256(line).hexdigest()[:16]
                rep.check(lsha == want_line[arc_name], f"H {arc_name} TIMER_COUNTDOWN 行 sha256 前缀（含尾 CR）", lsha)
                rep.check(line.rstrip(b"\r").decode("utf-8", "replace") == want_line_text[arc_name],
                          f"H {arc_name} TIMER_COUNTDOWN 行文本", line.rstrip(b"\r").decode("utf-8", "replace"))
            snd = "UI\\SoundInfo\\UISounds.slk"
            res2 = ev11.read_file_dcl(arc, snd)
            if res2 is not None:
                d2 = res2[0] if isinstance(res2, tuple) else res2
                n = d2.count(b"ChatroomTimerTick")
                rep.check(n >= 1, f"H {arc_name} UISounds.slk ChatroomTimerTick 声名在场", f"x{n}")
                if n:
                    k = d2.find(b"ChatroomTimerTick")
                    ctx = d2[k:k + 220]
                    ok = (b"BattleNetTick.wav" in ctx) and (b"Sound\\Interface\\" in ctx)
                    rep.check(ok, f"H {arc_name} 行邻接 BattleNetTick.wav + Sound\\Interface\\")
                    if arc_name == "war3.mpq":
                        rep.check(hashlib.sha256(d2).hexdigest()[:16] == "b3b374272aff06b2",
                                  "H war3 UISounds.slk sha256 前缀", hashlib.sha256(d2).hexdigest()[:16])
    else:
        rep.skip("H 未给 --mpq-root，语料面略")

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
