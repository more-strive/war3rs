#!/usr/bin/env python3
"""E-0331 零桥真字节取证探针：局域网/创建游戏子屏三件与 CMapInfoPane 布局链。

任务来源：用户回执「创建游戏里面的菜单」（R100 未决③）。覆盖：
- Q1: 屏 9 CLocalMultiplayerCreate::slot55 (0x6f2bda90) 三子屏实名——FUN_6f0909c0 按名建
      "MapListBox"/"MapInfoPane"/"AdvancedOptionsPane" 并 FUN_6f0bd750 锚装配到
      MapListContainer/MapInfoPaneContainer/AdvancedOptionsPaneContainer（E-0243 只登记了字段偏移，本刀补实名与序）
- Q2: 屏 8 CLocalMultiplayerJoin::slot55 (0x6f2bdd90) 三子屏实名（"ListBoxWar3"/"MapInfoPane"/
      "AdvancedOptionsDisplay"）+ MapInfoPane 初始化尾（and [pane+0x194],~0x80 → [+0x3a0]=1）
- Q3: CMapInfoPane ctor (0x6f2a8090) 字段初值——+0x184=1/+0x188=0/+0x18c=2/+0x190=2/
      **+0x194=0xffff（可见位初值全开=+0x194 位的唯一静态写方）**/+0x3a8/+0x3ac=0.002
- Q4: CMapInfoPane::Layout (0x6f2b3f50) 逐句骨架——Tick (0x6f2d8330) [+0x3a0] 门；
      MinimapImage 双锚位（[+0x184] 选锚 0/1、偏移 0.025/-0.0325）；
      [+0x194] 位 1/0x10/0x20/0x40/0x80 门控图标对+四标签·值对（FUN_6f2de920 ×4+FUN_6f0bd960 行位）
- Q5: 标签·值对放置体 FUN_6f2de920——值空→标签锚 7·x 取负参；值在→锚 1·x=0.0115；
      标签空→锚 2·y=0.0125；*edx 回写标签帧
- Q6: 高级选项七对设置体 0x6f2b4730——7 案跳表 0x6f2b485c，案 i 对 +0x168+4i 与 +0x184+4i 两帧
      虚调 vt+0x10c

运行：
  python -I evidence/parsers/probe_e0331_lan_subscreens.py
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0331-lan-subscreens.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


class Pe32:
    def __init__(self, path: str):
        with open(path, "rb") as f:
            self.data = f.read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(nsec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, rptr, rsize))
        self.md = Cs(CS_ARCH_X86, CS_MODE_32)

    def va2off(self, va: int):
        for _, base, vsz, rptr, rsz in self.secs:
            if base <= va < base + max(vsz, rsz):
                off = va - base
                if off < rsz:
                    return rptr + off
        return None

    def r32(self, va: int) -> int:
        o = self.va2off(va)
        assert o is not None, f"unmapped VA {va:#x}"
        return struct.unpack_from("<I", self.data, o)[0]

    def rstr(self, va: int, maxn: int = 128) -> str:
        o = self.va2off(va)
        assert o is not None, f"unmapped str VA {va:#x}"
        end = self.data.find(b"\0", o, o + maxn)
        assert end >= 0, f"unterminated str @ {va:#x}"
        return self.data[o:end].decode("ascii")

    def disasm_func(self, va: int, max_ins: int = 260):
        o = self.va2off(va)
        assert o is not None, f"unmapped func {va:#x}"
        out = []
        for ins in self.md.disasm(self.data[o : o + max_ins * 8], va):
            out.append((ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic in ("ret", "retn") and len(out) > 2:
                no = self.va2off(ins.address + ins.size)
                if no is not None and self.data[no] == 0xCC:
                    break
            if len(out) >= max_ins:
                break
        return out


def has_ins(insns, mnemonic: str, substr: str) -> bool:
    return any(m == mnemonic and substr in op for _, m, op in insns)


def has_exact_seq(insns, pairs) -> bool:
    for i in range(len(insns) - len(pairs) + 1):
        ok = True
        for k, (mn, sub) in enumerate(pairs):
            _, m, op = insns[i + k]
            if m != mn or sub not in op:
                ok = False
                break
        if ok:
            return True
    return False


def count_ins(insns, mnemonic: str, substr: str) -> int:
    return sum(1 for _, m, op in insns if m == mnemonic and substr in op)


def main():
    pe = Pe32(GAME_DLL)
    results = []

    def check(tag: str, cond: bool, detail: str):
        results.append((tag, cond, detail))

    # ── 基线身份 ──
    check("B0", pe.sha256 == EXPECTED_GAME_SHA, f"Game.dll sha256={pe.sha256[:16]}..")

    # ── Q1: 屏 9 LMCreate slot55 三子屏 ──
    f9 = pe.disasm_func(0x6F2BDA90, 300)
    check(
        "Q1-1",
        pe.rstr(0x6F97BAD4) == "MapListBox"
        and has_ins(f9, "mov", "0x6f97bad4")
        and has_ins(f9, "call", "0x6f0909c0"),
        "屏9 slot55: FUN_6f0909c0('MapListBox') 建图列表子屏",
    )
    check(
        "Q1-2",
        pe.rstr(0x6F97BAE0) == "MapInfoPane"
        and has_ins(f9, "mov", "0x6f97bae0")
        and pe.rstr(0x6F97BAEC) == "AdvancedOptionsPane"
        and has_ins(f9, "mov", "0x6f97baec"),
        "屏9 slot55: 'MapInfoPane'/'AdvancedOptionsPane' 两子屏实名（0x6f97bae0/0x6f97baec）",
    )
    check(
        "Q1-3",
        pe.rstr(0x6F980008) == "MapListContainer"
        and pe.rstr(0x6F98006C) == "MapInfoPaneContainer"
        and pe.rstr(0x6F980084) == "AdvancedOptionsPaneContainer"
        and count_ins(f9, "call", "0x6f0bd750") == 3,
        "屏9 slot55: 三容器按名查 + FUN_6f0bd750 锚装配 ×3",
    )
    check(
        "Q1-4",
        has_ins(f9, "call", "0x6f0ab340")
        and has_ins(f9, "call", "0x6f2e6440")
        and has_ins(f9, "call", "0x6f2a16f0")
        and has_ins(f9, "call", "0x6f09ca50"),
        "屏9 slot55: 滑条注册(6f0ab340)/速度体(6f2e6440)/版本化偏好目录(6f2a16f0)/尾步隐藏(6f09ca50)",
    )

    # ── Q2: 屏 8 LMJoin slot55 三子屏 + MapInfoPane 初始化尾 ──
    f8 = pe.disasm_func(0x6F2BDD90, 300)
    check(
        "Q2-1",
        pe.rstr(0x6F97C194) == "ListBoxWar3"
        and has_ins(f8, "mov", "0x6f97c194")
        and pe.rstr(0x6F97BFD0) == "AdvancedOptionsDisplay"
        and has_ins(f8, "mov", "0x6f97bfd0")
        and has_ins(f8, "mov", "0x6f97bae0"),
        "屏8 slot55: 'ListBoxWar3'/'MapInfoPane'/'AdvancedOptionsDisplay' 三子屏实名",
    )
    check(
        "Q2-2",
        has_ins(f8, "and", "0xffffff7f")
        and has_ins(f8, "mov", "dword ptr [eax + 0x3a0], 1"),
        "屏8 slot55: MapInfoPane 初始化尾——and [pane+0x194],~0x80（清位7）+ [+0x3a0]=1",
    )

    # ── Q3: CMapInfoPane ctor (0x6f2a8090) ──
    fctor = pe.disasm_func(0x6F2A8090, 80)
    check(
        "Q3-1",
        has_exact_seq(
            fctor,
            [
                ("mov", "dword ptr [esi + 0x184], 1"),
                ("mov", "dword ptr [esi + 0x188], 0"),
            ],
        )
        and has_ins(fctor, "mov", "dword ptr [esi + 0x18c], 2")
        and has_ins(fctor, "mov", "dword ptr [esi + 0x190], 2"),
        "ctor: +0x184=1(非录像)/+0x188=0/+0x18c=2/+0x190=2",
    )
    check(
        "Q3-2",
        has_ins(fctor, "mov", "dword ptr [esi + 0x194], 0xffff"),
        "ctor: [+0x194]=0xffff——可见位初值全开（+0x194 位域唯一静态写方；slot55 随后清位7）",
    )
    check(
        "Q3-3",
        has_ins(fctor, "mov", "dword ptr [esi + 0x3a8], 0x3b03126f")
        and has_ins(fctor, "mov", "dword ptr [esi + 0x3ac], 0x3b03126f")
        and has_ins(fctor, "mov", "dword ptr [esi + 0x3a0], 0"),
        "ctor: +0x3a8/+0x3ac=0.002f（标签行距基）+ [+0x3a0]=0",
    )

    # ── Q4: CMapInfoPane::Layout (0x6f2b3f50) ──
    flay = pe.disasm_func(0x6F2B3F50, 260)
    check(
        "Q4-1",
        has_ins(flay, "call", "0x6f2d8330") is False
        and has_ins(pe.disasm_func(0x6F2D8330, 40), "call", "0x6f2b3f50")
        and has_ins(pe.disasm_func(0x6F2D8330, 40), "cmp", "0x3a0"),
        "Tick(0x6f2d8330): [+0x3a0] 非零门 → 调 Layout 体",
    )
    check(
        "Q4-2",
        has_ins(flay, "test", "byte ptr [esi + 0x194], 1")
        and has_ins(flay, "test", "byte ptr [esi + 0x194], 0x10")
        and has_ins(flay, "test", "byte ptr [esi + 0x194], 0x20")
        and has_ins(flay, "test", "byte ptr [esi + 0x194], 0x40")
        and has_ins(flay, "test", "byte ptr [esi + 0x194], 0x80"),
        "Layout: [+0x194] 位 1/0x10/0x20/0x40/0x80 五门（图标对+建议玩家数/地图大小/地形/描述四对）",
    )
    check(
        "Q4-3",
        has_ins(flay, "cmp", "dword ptr [esi + 0x184], 0")
        and has_ins(flay, "mov", "0x3ccccc")
        and has_ins(flay, "mov", "0xbd051eb8"),
        "Layout: MinimapImage 双锚位——[+0x184] 选锚 0/1、偏移 0.025/−0.0325",
    )
    check(
        "Q4-4",
        count_ins(flay, "call", "0x6f2de920") == 4
        and has_ins(flay, "call", "0x6f0bd960"),
        "Layout: 四对标签·值经放置体 0x6f2de920 ×4 + FUN_6f0bd960 行位",
    )

    # ── Q5: 对放置体 FUN_6f2de920 ──
    fpair = pe.disasm_func(0x6F2DE920, 60)
    check(
        "Q5-1",
        has_ins(fpair, "cmp", "dword ptr [eax]")
        and count_ins(fpair, "movss", "dword") >= 2
        and has_ins(fpair, "movss", "0x6f986364")
        and has_ins(fpair, "movss", "0x6f986368"),
        "对放置体: 值空→标签锚 7·x 取负参；值在→锚 1·x=0x6f986364；标签空→锚 2·y=0x6f986368",
    )
    check(
        "Q5-2",
        has_ins(fpair, "call", "0x6f0bd8a0") and has_ins(fpair, "mov", "dword ptr [esi]"),
        "对放置体: 尾调 FUN_6f0bd8a0 + *edx 回写标签帧（级联锚链）",
    )
    for va, val, note in [
        (0x6F986364, 0.0115, "值在档 x=0.0115"),
        (0x6F986368, 0.0125, "标签空档 y=0.0125"),
        (0x6F986370, 0.0375, "Layout 行距"),
    ]:
        got = struct.unpack("<f", struct.pack("<I", pe.r32(va)))[0]
        check(f"Q5-C{va:x}", abs(got - val) < 1e-6, f"[{va:#x}]={got}（{note}）")

    # ── Q6: 高级选项七对设置体 0x6f2b4730 ──
    fadv = pe.disasm_func(0x6F2B4730, 140)
    tbl = [pe.r32(0x6F2B485C + 4 * i) for i in range(7)]
    check(
        "Q6-1",
        has_ins(fadv, "jmp", "0x6f2b485c") and all(0x6F2B474A <= t <= 0x6F2B4856 for t in tbl),
        f"七对设置体: 7 案跳表 0x6f2b485c（内联体 {tbl[0]:#x}..{tbl[-1]:#x}）",
    )
    check(
        "Q6-2",
        has_ins(fadv, "mov", "0x168") and has_ins(fadv, "mov", "0x19c") and count_ins(fadv, "call", "0x10c") >= 12,
        "七对设置体: 案 i 对 +0x168+4i 与 +0x184+4i 两帧虚调 vt+0x10c（0x168..0x19c 七对）",
    )

    passed = sum(1 for _, ok, _ in results if ok)
    total = len(results)
    lines = [
        "# E-0331 零桥真字节取证摘要：局域网/创建游戏子屏三件与 CMapInfoPane 布局链",
        f"# Game.dll sha256: {pe.sha256}",
        f"# RESULT: {passed}/{total} PASS",
        "",
    ]
    for tag, ok, detail in results:
        lines.append(f"[{'PASS' if ok else 'FAIL'}] {tag}: {detail}")

    text = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)

    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"E-0331 probe: {passed}/{total} PASS, summary sha256={h}")
    if passed != total:
        for tag, ok, detail in results:
            if not ok:
                print(f"  FAIL {tag}: {detail}")
        sys.exit(1)


if __name__ == "__main__":
    main()
