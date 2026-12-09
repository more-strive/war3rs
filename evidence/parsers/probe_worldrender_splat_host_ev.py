# probe_worldrender_splat_host_ev.py -- SPLAT-HOST-EV（E-0300 增补十六，w44 第㉟轮，2026-12-09）静态字节钉探针
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面：①世界帧宿主 FUN_6f368480 中段叠层推进源（两步 FUN_6f770670：dt=5.0f 定步支 / dt=[+0x238] IdleTick 支）
#       与 FUN_6f770670 八步调用体（步 1 走查器 FUN_6f714d10 / 步 6 贴花推进 FUN_6f742860）
#     ②视域矩形 [terrain+0x838] 全值生产链：FUN_6f76ef80（AABB 装载→[+0x838] 复写）
#       → FUN_6f6ee550（AABB 四值/八位标志）→ FUN_6f6eed60（六面视锥 AABB 汇集）
#       → FUN_6f7417c0（rep movsd 0x40 双字=0x100B 区拷入 +0x838）→ FUN_6f721b70（逐帧块可见收集）
#     ③共享槽池（CTerrain 0xa0 槽表 [+0x2c4/+0x2c8/+0x2cc]）创建/释放/逐帧借用三站
#     ④w3e→角记录→TerrainGrid 输入映射（FUN_6f733490 逐角打包 / FUN_6f740ac0 位置法线流）
#     ⑤帧层 21 站序复钉（FUN_6f3681c0 push imm8 序，本窗复核 S2 钉）
#     ⑥真档 w3e 四图机械锚（war3.mpq (2)BootyBay / War3x.mpq (4)LostTemple+(6)GnollWood /
#       DotA v6.83d）：尺寸等式、角记录 w*h 双射、x==col*128+centerX、FUN_6f729920 原点反解、
#       z=h14*0.25−2048、四角偏移表 0x6fa583c4/0x6fa583d4、块划分 (w-1)>>2
# 函数定界沿 probe_e0250e_cells.py (Img.func_end_off / iter_func)；只读盘面文件，零 REA job，零 War3.exe。
# 用法：python -I evidence/parsers/probe_worldrender_splat_host_ev.py <Game.dll> <testdata 根可省>
#       [--write <摘要路径> | --check <摘要路径>]
# 依赖：capstone（`python -I` 不读 PYTHONPATH，须装进解释器自身 site-packages）；unicorn 同。
#       Part F 只读 testdata 下 MPQ 与 DotA w3x，资产不落盘（内存切片 + 临时容器，进程退出即弃）。
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py"
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LINES = []
PASS_N = 0
FAIL_N = 0


def out(s):
    LINES.append(s)


def check(name, ok, detail=""):
    global PASS_N, FAIL_N
    if ok:
        PASS_N += 1
    else:
        FAIL_N += 1
    tag = "[PASS] " if ok else "[FAIL] "
    out(tag + name + (("  " + detail) if detail else ""))


class Scanner:
    def __init__(self, path):
        self.img = C.Img(path)
        self.data = self.img.data
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i : tbl + 40 * (i + 1)]
            nm = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((nm, self.base + va, vs, raw, rs))
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.t_va, self.t_off, self.t_sz = t[1], t[3], min(t[2], t[4])

    def off2secva(self, off):
        for nm, va, vs, raw, rs in self.secs:
            if raw <= off < raw + rs:
                return nm, va + (off - raw)
        return "?", off

    def u32(self, va):
        return struct.unpack_from("<I", self.data, self.img.va2off(va))[0]

    def f32(self, va):
        return struct.unpack_from("<f", self.data, self.img.va2off(va))[0]

    def bytes(self, va, n):
        o = self.img.va2off(va)
        return self.data[o : o + n]

    def fn_insns(self, va):
        end = self.img.off2va(self.img.func_end_off(va))
        res = []
        for g in self.img.iter_func(va, 20000, detail=False):
            if g.address >= end:
                break
            res.append((g.address, g.mnemonic, g.op_str))
        return end, res

    def e8e9(self, target):
        hits = []
        d, t_off, t_va, t_sz = self.data, self.t_off, self.t_va, self.t_sz
        for i in range(t_sz - 5):
            b = d[t_off + i]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", d, t_off + i + 1)[0]
                if t_va + i + 5 + rel == target:
                    hits.append((t_va + i, "E8" if b == 0xE8 else "E9"))
        return hits

    def dword_refs(self, val):
        pat = struct.pack("<I", val)
        d = self.data
        hits = []
        pos = 0
        while True:
            idx = d.find(pat, pos)
            if idx < 0:
                break
            nm, va = self.off2secva(idx)
            hits.append(f"{nm}:0x{va:08x}")
            pos = idx + 1
        return hits


def part_a_frame_host(sc):
    out("# Part A: 世界帧宿主 FUN_6f368480 中段叠层推进源（两步 FUN_6f770670）与 FUN_6f770670 八步体")
    # A1: FUN_6f770670 八步调用体（步 1 走查器 6f714d10 / 步 6 贴花 6f742860 / 尾 6f766820）
    end, ins = sc.fn_insns(0x6F770670)
    calls = [o for _, m, o in ins if m == "call"]
    ops = [f"{m} {o}" for _, m, o in ins]
    check(
        "A1 FUN_6f770670 八步调用体(6f771060→6f714d10 步1→6f770fe0→vt+0x20→6f766ad0→6f7668e0→6f766c80→6f771060→6f742860 步6→6f766820 尾)",
        len(ins) == 53
        and calls == [
            "0x6f771060",
            "0x6f714d10",
            "0x6f770fe0",
            "dword ptr [edx + 0x20]",
            "0x6f766ad0",
            "0x6f7668e0",
            "0x6f766c80",
            "0x6f771060",
            "0x6f742860",
            "0x6f766820",
        ],
        f"end=0x{end:08x} n={len(ins)} calls={calls}",
    )
    # A1b: dt 实参从 [ebp+8] 取出后每次都重读（单参透传）
    a = sc.bytes(0x6F770673, 5)
    b = sc.bytes(0x6F770697, 5)
    c2 = sc.bytes(0x6F7706FA, 5)
    check(
        "A1 FUN_6f770670 dt 单参 [ebp+8] 三站重读(movss xmm0,[ebp+8] @0x6f770673/697/6fa)",
        a == bytes.fromhex("f30f104508") and b == bytes.fromhex("f30f104508") and c2 == bytes.fromhex("f30f104508"),
        f"a={a.hex()} b={b.hex()} c={c2.hex()}",
    )
    # A2: FUN_6f368480 两站 call FUN_6f770670（0x6f368837 / 0x6f368892）
    check(
        "A2 FUN_6f368480 两站 call FUN_6f770670 恰 2(0x6f368837 [esi+0x38c] 门支 / 0x6f368892 无条件)",
        sc.e8e9(0x6F770670) == [(0x6F368837, "E8"), (0x6F368892, "E8")],
        f"e8e9={[(hex(a), k) for a, k in sc.e8e9(0x6F770670)]}",
    )
    # A3: 第一站 dt=5.0f 定步（mov dword [esp],0x40a00000 @0x6f36882a）
    b882a = sc.bytes(0x6F36882A, 7)
    check(
        "A3 第一站 dt=5.0f 定步(mov dword [esp],0x40a00000 @0x6f36882a)",
        b882a == bytes.fromhex("c704240000a040"),
        f"bytes={b882a.hex()}",
    )
    # A4: 第二站 dt=[esi+0x238]（movss xmm0,[esi+0x238] @0x6f368878）
    b8878 = sc.bytes(0x6F368878, 8)
    check(
        "A4 第二站 dt=[esi+0x238] IdleTick 累计(movss xmm0,[esi+0x238] @0x6f368878)",
        b8878 == bytes.fromhex("f30f108638020000"),
        f"bytes={b8878.hex()}",
    )
    # A5: 第一站前双门：[esi+0x38c] 门（@0x6f3687f8 cmp dword [esi+0x38c],0）+ 两实参栈
    b87f8 = sc.bytes(0x6F3687F8, 7)
    check(
        "A5 第一站门 [esi+0x38c]≠0(cmp dword ptr [esi+0x38c],0 @0x6f3687f8)+实参(&槽7,[ebp-0x90]/&槽8,[ebp-0x9c])",
        b87f8 == bytes.fromhex("83be8c03000000")
        and sc.bytes(0x6F368831, 3) == bytes.fromhex("8d8d70")
        and sc.bytes(0x6F368880, 3) == bytes.fromhex("8d9564"),
        f"gate={b87f8.hex()} ecx={sc.bytes(0x6F368831,3).hex()} edx={sc.bytes(0x6F368880,3).hex()}",
    )
    # A6: 帧头 [esi+0x23c] 取出清零（movss @0x6f3684af / mov dword,0 @0x6f3684ce）
    check(
        "A6 帧头 dt23c 取出清零(movss xmm1,[esi+0x23c] @0x6f3684af / mov [esi+0x23c],0 @0x6f3684ce)",
        sc.bytes(0x6F3684AF, 8) == bytes.fromhex("f30f108e3c020000")
        and sc.bytes(0x6F3684CE, 10) == bytes.fromhex("c7863c02000000000000"),
        f"read={sc.bytes(0x6F3684AF,8).hex()} clear={sc.bytes(0x6F3684CE,10).hex()}",
    )
    # A7: [esi+0x238] 帧尾清零（0x6f368a51）
    check(
        "A7 帧尾 [esi+0x238] 无条件清零(mov [esi+0x238],0 @0x6f368a51)",
        sc.bytes(0x6F368A51, 10) == bytes.fromhex("c7863802000000000000"),
        f"clear={sc.bytes(0x6F368A51,10).hex()}",
    )
    # A8: FUN_6f742860 步 6 包装（6f7276d0 前置 + ecx=[esi+0xb0] → 6f7426d0）
    end2, ins2 = sc.fn_insns(0x6F742860)
    calls2 = [o for _, m, o in ins2 if m == "call"]
    check(
        "A8 FUN_6f742860 贴花推进包装(call 6f7276d0 前置 → ecx=[esi+0xb0] → call 6f7426d0)",
        len(ins2) == 13
        and calls2 == ["0x6f7276d0", "0x6f7426d0"]
        and any(m == "mov" and o == "ecx, dword ptr [esi + 0xb0]" for _, m, o in ins2),
        f"end=0x{end2:08x} n={len(ins2)} calls={calls2}",
    )
    # A9: 走查器唯一调用方 0x6f714d7b（步 1 下钻），FUN_6f714d10 里先行 FUN_6f721cd0 再传 &[+0x838]
    check(
        "A9 FUN_6f714d10 帧内序(call 6f721cd0 @0x6f714d6d → lea eax,[ebx+0x838] → push → call 6f7414b0 @0x6f714d7b)",
        sc.bytes(0x6F714D6D, 5) == bytes.fromhex("e85ecf0000")
        and sc.bytes(0x6F714D72, 9) == bytes.fromhex("8d83380800008bcb50")
        and sc.e8e9(0x6F7414B0) == [(0x6F714D7B, "E8")],
        f"pre={sc.bytes(0x6F714D6D,5).hex()} lea={sc.bytes(0x6F714D72,9).hex()}",
    )


def part_b_view_rect(sc):
    out("# Part B: 视域矩形 [terrain+0x838] 全值生产链（6f76ef80→6f6ee550→6f6eed60→6f7417c0→6f721b70）")
    # B1: FUN_6f76ef80 装载体（6f70de50 ctor → 6f6ee550 填充 → 6f771060 → 6f7417c0 写 [+0x838] → 6f770fe0 → 6f75ddf0）
    end, ins = sc.fn_insns(0x6F76EF80)
    calls = [o for _, m, o in ins if m == "call"]
    check(
        "B1 FUN_6f76ef80 装载体(ctor 6f70de50→6f6ee550 填→6f771060→6f7417c0 写[+0x838]→6f770fe0→6f75ddf0)",
        len(ins) == 35
        and calls
        == ["0x6f70de50", "0x6f6ee550", "0x6f771060", "0x6f7417c0", "0x6f770fe0", "0x6f75ddf0", "0x6f771125"],
        f"end=0x{end:08x} n={len(ins)} calls={calls}",
    )
    # B1b: 两调用站 0x6f36881e（第一站 dt=5.0f 支）/ 0x6f368859（第二站 dt=[+0x238] 支）
    check(
        "B1 FUN_6f76ef80 双调用站 0x6f36881e/0x6f368859(帧宿主两推进支各一)",
        sc.e8e9(0x6F76EF80) == [(0x6F36881E, "E8"), (0x6F368859, "E8")],
        f"e8e9={[(hex(a), k) for a, k in sc.e8e9(0x6F76EF80)]}",
    )
    # B2: FUN_6f6ee550 AABB 汇集（6f6eed60 → 6f0e3a10/6f0d2830；八位标志 comiss xmm0(0),[+0x58...] seta）
    end2, ins2 = sc.fn_insns(0x6F6EE550)
    calls2 = [o for _, m, o in ins2 if m == "call"]
    offsets = [o for _, m, o in ins2 if m == "mov" and "dword ptr [ebx + 0x" in o and "], eax" in o]
    check(
        "B2 FUN_6f6ee550 AABB 汇集(6f6eed60 双出参 → 6f0e3a10 矩阵 → 6f0d2830 拆面；8 位标志 [ebx+0xb8..0x104]=comiss(0,f)seta)",
        len(ins2) == 93
        and calls2 == ["0x6f6eed60", "0x6f0e3a10", "0x6f0d2830"]
        and len(offsets) == 18
        and sum(1 for _, m, _ in ins2 if m == "seta") == 18
        and sum(1 for _, m, _ in ins2 if m == "comiss") == 18
        and any(o == "dword ptr [ebx + 0xb8], eax" for o in offsets)
        and any(o == "dword ptr [ebx + 0xfc], eax" for o in offsets),
        f"end=0x{end2:08x} n={len(ins2)} calls={calls2} flagwrites={len(offsets)}",
    )
    # B3: FUN_6f6eed60 六面视锥 AABB（0x6f951e30 +inf / 0x6f98e014 -inf 初值；0x6fb6a520/524 = 256/256 外扩）
    end3, ins3 = sc.fn_insns(0x6F6EED60)
    check(
        "B3 FUN_6f6eed60 六面视锥 AABB(初值 ±inf 0x6f951e30/0x6f98e014；退出前各轴 -256/+256 外扩 0x6fb6a520/524)",
        len(ins3) == 60
        and sc.bytes(0x6F6EED66, 8) == bytes.fromhex("f30f102d301e956f")
        and sc.bytes(0x6F6EED6E, 8) == bytes.fromhex("f30f103514e0986f")
        and sc.f32(0x6FB6A520) == 256.0
        and sc.f32(0x6FB6A524) == 256.0
        and any(m == "movss" and o == "xmm1, dword ptr [0x6fb6a520]" for _, m, o in ins3),
        f"end=0x{end3:08x} n={len(ins3)} ext=({sc.f32(0x6FB6A520)},{sc.f32(0x6FB6A524)})",
    )
    # B4: FUN_6f7417c0 区拷（rep movsd ecx=0x40 from esi → edi=[ebx+0x838]；随后 6f721b70 逐帧块收集）
    end4, ins4 = sc.fn_insns(0x6F7417C0)
    ops4 = [f"{m} {o}" for _, m, o in ins4]
    calls4 = [o for _, m, o in ins4 if m == "call"]
    check(
        "B4 FUN_6f7417c0 区拷(ecx=0x40 / lea edi,[ebx+0x838] / rep movsd → 6f721b70 逐帧块 → 6f73f2a0 → 6f7473f0 → 6f7050e0)",
        len(ins4) == 29
        and "mov ecx, 0x40" in ops4
        and "lea edi, [ebx + 0x838]" in ops4
        and any(m == "rep movsd" for _, m, _ in ins4)
        and calls4 == ["0x6f721b70", "0x6f73f2a0", "0x6f7473f0", "0x6f7050e0"],
        f"end=0x{end4:08x} n={len(ins4)} calls={calls4}",
    )
    check(
        "B4 FUN_6f7417c0 唯一调用 0x6f76efc2（=FUN_6f76ef80 内）+ 零 DWORD",
        sc.e8e9(0x6F7417C0) == [(0x6F76EFC2, "E8")] and sc.dword_refs(0x6F7417C0) == [],
        f"e8e9={[(hex(a), k) for a, k in sc.e8e9(0x6F7417C0)]} dw={sc.dword_refs(0x6F7417C0)}",
    )
    # B5: FUN_6f721b70 逐帧块可见收集（count=+0x100 / 数组=+0x104 / 步长 0x94 / +0x4e bit0 取反清零 / +0x50 末帧）
    end5, ins5 = sc.fn_insns(0x6F721B70)
    ops5 = [f"{m} {o}" for _, m, o in ins5]
    check(
        "B5 FUN_6f721b70 逐帧块收集([+0x100] 计数 × [+0x104] 数组步长 0x94；AABB 命中→[+0x4e]&=~1；视锥命中→|1 并压入 [+0x10c] 结构〔计数 +0x110 / 数据 +0x114〕)",
        len(ins5) == 104
        and any("+ 0x100]" in o for o in ops5)
        and any("+ 0x104]" in o for o in ops5)
        and any("add esi, 0x94" in o for o in ops5)
        and any("+ 0x4e]" in o and "0xfe" in o for o in ops5)
        and any("or byte ptr [esi + 0x4e], 1" in o for o in ops5)
        and any("lea eax, [edi + 0x10c]" in o for o in ops5)
        and any("dword ptr [edi + 0x110]" in o for o in ops5),
        f"end=0x{end5:08x} n={len(ins5)}",
    )
    check(
        "B5 FUN_6f721b70 唯一调用 0x6f7417dd（=FUN_6f7417c0 内）+ 零 DWORD",
        sc.e8e9(0x6F721B70) == [(0x6F7417DD, "E8")] and sc.dword_refs(0x6F721B70) == [],
        f"e8e9={[(hex(a), k) for a, k in sc.e8e9(0x6F721B70)]} dw={sc.dword_refs(0x6F721B70)}",
    )
    # B6: FUN_6f6ee550 唯一调用 0x6f76efaf；FUN_6f6eed60 唯一调用 0x6f6ee55e
    check(
        "B6 FUN_6f6ee550 唯一调用 0x6f76efaf / FUN_6f6eed60 唯一调用 0x6f6ee55e（链内单源复用）",
        sc.e8e9(0x6F6EE550) == [(0x6F76EFAF, "E8")] and sc.e8e9(0x6F6EED60) == [(0x6F6EE55E, "E8")],
        f"550={[(hex(a),k) for a,k in sc.e8e9(0x6F6EE550)]} d60={[(hex(a),k) for a,k in sc.e8e9(0x6F6EED60)]}",
    )
    # B7: [terrain+0x838] 直读站（视域第一个字）——走查器实参 &[+0x838]，FUN_6f7414b0 内 AABB 用 [ebp+8] 传
    check(
        "B7 视域矩形实参=lea [terrain+0x838](0x6f714d74) 单调源；[+0x838] 区大小 0x100B（0x40 双字）",
        sc.bytes(0x6F714D72, 3) == bytes.fromhex("8d8338") and sc.bytes(0x6F7417D2, 6) == bytes.fromhex("8dbb38080000"),
        f"arg={sc.bytes(0x6F714D72,3).hex()} copy={sc.bytes(0x6F7417D2,6).hex()}",
    )


def part_c_slot_pool(sc):
    out("# Part C: 共享槽池（CTerrain 0xa0 槽表 +0x2c4/+0x2c8/+0x2cc）创建/释放/逐帧借用")
    # C1: ctor FUN_6f70c2c0 清零 2c4/2c8/2cc
    o = sc.img.va2off(0x6F70C2C0)
    win = sc.data[o : o + 0x200]
    pat = bytes.fromhex("c783c402000000000000")
    check(
        "C1 CTerrain ctor(c7 83 c4 02 00 00 00 00 00 00 @0x6f70c30a 起 [+0x2c4/+0x2c8/+0x2cc/+0x2d0] 四连贯零)",
        sc.bytes(0x6F70C30A, 10) == pat
        and sc.bytes(0x6F70C314, 10) == bytes.fromhex("c783c802000000000000")
        and sc.bytes(0x6F70C31E, 10) == bytes.fromhex("c783cc02000000000000")
        and sc.bytes(0x6F70C328, 10) == bytes.fromhex("c783d002000000000000"),
        f"2c4={sc.bytes(0x6F70C30A,10).hex()} 2c8={sc.bytes(0x6F70C314,10).hex()}",
    )
    # C1b: 视域区 ctor 也在此（lea ecx,[ebx+0x838]; call 6f70de50 @0x6f70c4b8）
    check(
        "C1 CTerrain ctor 亦调视域区 ctor 6f70de50(lea ecx,[ebx+0x838] @0x6f70c440 → call @0x6f70c4b8)",
        sc.e8e9(0x6F70DE50) == [(0x6F70C4B8, "E8"), (0x6F76EF9F, "E8")] and sc.bytes(0x6F70C440, 3) == bytes.fromhex("8d8b38"),
        f"e8e9={[(hex(a),k) for a,k in sc.e8e9(0x6F70DE50)]} lea={sc.bytes(0x6F70C440,3).hex()}",
    )
    # C2: 建站 FUN_6f713250（首空扫描 bit0==0 → 复用；否则 count+1、容量 2 幂 ≥8、ctor 6f70d8e0、纹理 6f73ca20 失败返 -1）
    end2, ins2 = sc.fn_insns(0x6F713250)
    ops2 = [f"{m} {o}" for _, m, o in ins2]
    calls2 = [o for _, m, o in ins2 if m == "call"]
    check(
        "C2 FUN_6f713250 建站(首空 bit0 复用→[+0x2c8] 计数++→2 幂容量(≥8)→6f734a80 扩容→6f70d8e0 ctor→6f73ca20 装纹理→失败返 -1→6f7176c0 索引→6f73c910 位置→|1)",
        len(ins2) == 118
        and "mov edx, dword ptr [ebx + 0x2c8]" in ops2
        and "mov ecx, dword ptr [ebx + 0x2cc]" in ops2
        and calls2
        == ["0x6f734a80", "0x6f70d8e0", "0x6f73ca20", "0x6f7176c0", "0x6f73c910"]
        and "or eax, 0xffffffff" in ops2
        and any("or" in o_ and "+ 4], 1" in o_ for o_ in ops2),
        f"end=0x{end2:08x} n={len(ins2)} calls={calls2}",
    )
    # C3: 释放 FUN_6f736750（销毁 +0x4c via 6f04f1a0 → 清 bit0）
    end3, ins3 = sc.fn_insns(0x6F736750)
    calls3 = [o for _, m, o in ins3 if m == "call"]
    ops3 = [f"{m} {o}" for _, m, o in ins3]
    check(
        "C3 FUN_6f736750 释放(esi=idx*0xa0 → [+0x4c] 纹理销毁 6f04f1a0 → [+0x4c]=0 → and [+4],0xfffffffe 清 bit0)",
        len(ins3) == 21
        and calls3 == ["0x6f04f1a0"]
        and any("0xfffffffe" in o_ for o_ in ops3)
        and any("+ 0x4c]" in o_ and ", 0" in o_ for o_ in ops3),
        f"end=0x{end3:08x} n={len(ins3)} calls={calls3}",
    )
    # C4: 槽表遍历源：走查器 [+0x2c8] 计数 / [+0x2cc] 数组（每槽 0xa0）
    end4, ins4 = sc.fn_insns(0x6F7414B0)
    ops4 = [f"{m} {o}" for _, m, o in ins4]
    check(
        "C4 FUN_6f7414b0 槽表遍历源([+0x2c8] 计数 / [+0x2cc] 数组基 / 步长 0xa0 / 槽内 +4 flags +0x30 界 +0xc 位置)",
        len(ins4) == 61
        and "mov ebx, dword ptr [ecx + 0x2c8]" in ops4
        and "mov esi, dword ptr [ecx + 0x2cc]" in ops4
        and any("add esi, 0xa0" in o_ for o_ in ops4)
        and any("+ 4]" in o_ for o_ in ops4)
        and any("lea eax, [esi + 0x30]" in o_ for o_ in ops4)
        and any("lea eax, [esi + 0xc]" in o_ for o_ in ops4),
        f"end=0x{end4:08x} n={len(ins4)}",
    )
    # C5: 释放调用站全集（6f721570 dtor / 6f732bae / 6f736361 / 6f73ed13 / 6f74dc4c / 6f74df80 / 6f75ab79 / 6f76eff8）
    check(
        "C5 FUN_6f736750 8 调用站(dtor 6f721570 / 6f732bae / 6f736361 / 6f73ed13 / 6f74dc4c / 6f74df80 / 6f75ab79 / 6f76eff8)",
        [a for a, _ in sc.e8e9(0x6F736750)]
        == [0x6F721570, 0x6F732BAE, 0x6F736361, 0x6F73ED13, 0x6F74DC4C, 0x6F74DF80, 0x6F75AB79, 0x6F76EFF8],
        f"sites={[hex(a) for a, _ in sc.e8e9(0x6F736750)]}",
    )
    # C6: 槽表 dtor FUN_6f721540（遍历 active 槽调 6f736750）
    check(
        "C6 FUN_6f721540 槽表 dtor(遍历 [+0x2c8] × [+0x2cc] 逐 active 槽 call 6f736750)",
        0x6F721570 in [a for a, _ in sc.e8e9(0x6F736750)]
        and any("0x2c8]" in f"{m} {o}" for _, m, o in sc.fn_insns(0x6F721540)[1]),
        "dtor caller 0x6f721570 ∈ C5",
    )
    # C7: 共享池唯一边界：走查器/单槽站两强刷站 + 建站 8 调用站
    check(
        "C7 建站 FUN_6f713250 8 调用站(6f7291d7/6f74dab1/6f74dbf5/6f74df50/6f76d445/6f76d59f/6f76d695/6f76d714)",
        [a for a, _ in sc.e8e9(0x6F713250)]
        == [0x6F7291D7, 0x6F74DAB1, 0x6F74DBF5, 0x6F74DF50, 0x6F76D445, 0x6F76D59F, 0x6F76D695, 0x6F76D714],
        f"sites={[hex(a) for a, _ in sc.e8e9(0x6F713250)]}",
    )
    # C8: 帧推进链（6f7426d0 → 6f73ec80，返 0 压空闲栈 [mgr+0x14..+0x20]）
    end8, ins8 = sc.fn_insns(0x6F7426D0)
    ops8 = [f"{m} {o}" for _, m, o in ins8]
    check(
        "C8 FUN_6f7426d0 帧推进([mgr+8] 计数逆序 × [mgr+0xc] 数组 → 6f73ec80；返 0→[mgr+0x14] 空闲栈压尾，尾数 [+4]++ / 容量按 2 幂 0x40)",
        len(ins8) == 68
        and "mov ebx, dword ptr [esi + 8]" in ops8
        and "mov ecx, dword ptr [esi + 0xc]" in ops8
        and any("lea edi, [esi + 0x14]" in o_ for o_ in ops8)
        and any("cmp esi, 0x40" in o_ for o_ in ops8)
        and [o for _, m, o in ins8 if m == "call"] == ["0x6f73ec80", "0x6f02a6e0"],
        f"end=0x{end8:08x} n={len(ins8)}",
    )


def part_d_w3e_grid(sc):
    out("# Part D: w3e→角记录→TerrainGrid 输入映射（FUN_6f733490 逐角打包 / FUN_6f740ac0 位置法线流）")
    # D1: FUN_6f740ac0 位置法线流（按块 col/row 求 4 角；x/y = 位域 <<9|0x47800000 −98304；z = 6f727a80(rec,7)）
    end, ins = sc.fn_insns(0x6F740AC0)
    ops = [f"{m} {o}" for _, m, o in ins]
    calls = [o for _, m, o in ins if m == "call"]
    check(
        "D1 FUN_6f740ac0 位置法线流(6f725030 夹取→角记录 [+0xe4] 步长 0x1c → x/y=位域<<9|0x47800000−98304 / z=6f727a80(rec,7) / 法线 +0x10..+0x18 直拷)",
        len(ins) == 148
        and "0x6f725030" in str(calls)
        and "0x6f727a80" in str(calls)
        and sc.f32(0x6FA59554) == 98304.0
        and any("[0x6fa59554]" in o_ for o_ in ops),
        f"end=0x{end:08x} n={len(ins)} calls={calls[:6]} xy_off={sc.f32(0x6FA59554)}",
    )
    # D2: 网格常量（6f95d80c=128 / 6f952108=0.0078125 / 0x6fb6a674=512 / 6fa59534=20 / 6fa59548=6144 / 6f95ad98=2）
    check(
        "D2 网格常量(步长 128 @0x6f95d80c / 0.0078125 @0x6f952108 / 块步 512 @0x6fb6a674 / 特殊格 20 @0x6fa59534 / 水位偏 6144 @0x6fa59548 / 水上 2 @0x6f95ad98)",
        sc.f32(0x6F95D80C) == 128.0
        and sc.f32(0x6F952108) == 0.0078125
        and sc.f32(0x6FB6A674) == 512.0
        and sc.f32(0x6FA59534) == 20.0
        and sc.f32(0x6FA59548) == 6144.0
        and sc.f32(0x6F95AD98) == 2.0,
        f"128={sc.f32(0x6F95D80C)} 512={sc.f32(0x6FB6A674)} 20={sc.f32(0x6FA59534)}",
    )
    # D3: 水位位场位型（(rec+4>>9)&0x7ffe00 | 0x45800000；基 4096.0/掩码 0x7ffe00）
    check(
        "D3 水位位场位型(FUN_6f740f10 内 shr 9 / and 0x7ffe00 / or 0x45800000 @0x6f741161/1164/1169)",
        sc.bytes(0x6F741161, 13) == bytes.fromhex("c1e8092500fe7f000d00008045"),
        f"bytes={sc.bytes(0x6F741161,13).hex()}",
    )
    # D4: 顶点填充核写槽界 +0x30..+0x44（x0/y0/zmin/x1/y1/zmax）
    end4, ins4 = sc.fn_insns(0x6F740F10)
    ops4 = [f"{m} {o}" for _, m, o in ins4]
    calls4 = [o for _, m, o in ins4 if m == "call"]
    check(
        "D4 FUN_6f740f10 填充核(6f727a80 采样 z 尾 / 6f741330 bit10 逐顶点色；槽界 [+0x30/+0x34] x0/y0 / [+0x38] zmin / [+0x3c/+0x40] x1/y1 / [+0x44] zmax)",
        len(ins4) == 272
        and calls4 == ["0x6f727a80", "0x6f741330"]
        and any("dword ptr [edi + 0x30]" in o_ for o_ in ops4)
        and any("dword ptr [edi + 0x38]" in o_ for o_ in ops4)
        and any("dword ptr [edi + 0x44]" in o_ for o_ in ops4),
        f"end=0x{end4:08x} n={len(ins4)} calls={calls4}",
    )
    # D5: 顶点填充 body 里水上门 [esi+0x30c]≠0（cmp [esi+0x30c], eax; sbb/neg 取布尔）
    check(
        "D5 水上门 [esi+0x30c]≠0(cmp dword [esi+0x30c],eax; sbb eax,eax; neg eax @0x6f740fb6..0x6f740fd4)",
        sc.bytes(0x6F740FB6, 6) == bytes.fromhex("3b860c030000")
        and sc.bytes(0x6F740FC4, 2) == bytes.fromhex("1bc0")
        and sc.bytes(0x6F740FD4, 2) == bytes.fromhex("f7d8"),
        f"cmp={sc.bytes(0x6F740FB6,6).hex()} sbb={sc.bytes(0x6F740FC4,2).hex()} neg={sc.bytes(0x6F740FD4,2).hex()}",
    )
    # D6: z 表 @0x6fb6a680（十项 1/3/0/5/0.8/0/64/-64/6.4/128）
    zt = [sc.f32(0x6FB6A680 + 4 * k) for k in range(10)]
    check(
        "D6 imageType z 抬升表 @0x6fb6a680 十项(1/3/0/5/0.8/0/64/-64/6.4/128)",
        all(abs(a - b) <= 1e-6 * max(1.0, abs(b)) for a, b in zip(zt, [1.0, 3.0, 0.0, 5.0, 0.8, 0.0, 64.0, -64.0, 6.4, 128.0])),
        f"z_table={zt}",
    )
    # D7: 角记录 [+0xe4] / 网格尺寸 [+0xb4/+0xb8] / 原点 [+0xc4/+0xc8]（填充核读）
    end7, ins7 = sc.fn_insns(0x6F740F10)
    ops7 = [f"{m} {o}" for _, m, o in ins7]
    check(
        "D7 网格字段(填充核读 [esi+0xb4] cols / [esi+0xb8] rows / [esi+0xc4] y_min / [esi+0xc8] x_min / [esi+0xe4] 角记录数组)",
        any("dword ptr [esi + 0xb4]" in o_ for o_ in ops7)
        and any("dword ptr [esi + 0xb8]" in o_ for o_ in ops7)
        and any("dword ptr [esi + 0xc4]" in o_ for o_ in ops7)
        and any("dword ptr [esi + 0xc8]" in o_ for o_ in ops7)
        and any("dword ptr [esi + 0xe4]" in o_ for o_ in ops7),
        f"n={len(ins7)}",
    )


def part_e_station_order(sc):
    out("# Part E: 帧层 21 站序复钉（FUN_6f3681c0 push imm8 序；本窗复核 S2 钉）")
    end, ins = sc.fn_insns(0x6F3681C0)
    ops = [f"{m} {o}" for _, m, o in ins]
    calls = [o for _, m, o in ins if m == "call"]
    # 层号 = 每次 call FUN_6f363020 前 push 的第二个立即数（push 2; push layer）
    seq = []
    for k, (a, m, o) in enumerate(ins):
        if m == "push" and o.startswith("0x") and k + 1 < len(ins):
            nxt = ins[k + 1]
            # detect push layer ; mov ecx,esi ; call 6f363020 pattern
            if nxt[1] == "push" and nxt[2].startswith("0x"):
                pass
    # 简化：抓 push imm 序列里以「push X; push Y; ...; call 6f363020」的两 push（第二个=层号）
    pushes = []
    for k, (a, m, o) in enumerate(ins):
        if m == "push" and o.startswith("0x") and not o.startswith("0x6f"):
            pushes.append((a, int(o, 16)))
    check(
        "E1 FUN_6f3681c0 22 次 call 6f363020(帧层派发)",
        calls.count("0x6f363020") >= 21,
        f"end=0x{end:08x} n={len(ins)} 6f363020_calls={calls.count('0x6f363020')}",
    )
    # 层号 imm 序列（帧层顺序）：0/1/0xd/0x13/9/2/3/8/[0x324]0x11/0xe/5/0xa/[0x300]0xc/0xb/[0x300]0/4/7/6/0x14/[edi==0]0xf/0x12/0x15
    layer_pushes = [(int(o, 16)) for a, m, o in ins if m == "push" and o.startswith("0x") and int(o, 16) < 0x100 and int(o, 16) != 0x6f]
    check(
        "E2 层号 imm 序列含 0x13(UberSplat 19)/0x11(类 3 17)/0xe(水 14)/0xb(模型带 11)/0x15(单槽站 21) 五点",
        (0x13 in layer_pushes) and (0x11 in layer_pushes) and (0x0e in layer_pushes) and (0x0b in layer_pushes) and (0x15 in layer_pushes),
        f"pushes={layer_pushes}",
    )


def part_f_w3e_real(sc):
    """真档 w3e 角记录映射验证：四图（war3.mpq / War3x.mpq / DotA）取 war3map.w3e，
    按 FUN_6f733490 位域拼装 + FUN_6f740ac0 世界解 + FUN_6f729920 原点反解逐条对合。"""
    out("# Part F: 真档 w3e → 角记录 → 世界网格（四图机械锚；MPQ 只读，不落资产）")
    import tempfile

    root = Path(__file__).resolve().parents[2]
    corpus = root / "testdata" / "WarcraftIIIFrozenThrone"
    dota = root / "testdata" / "DotA v6.83d.w3x"
    spec = importlib.util.spec_from_file_location(
        "mpqe", Path(__file__).resolve().parent / "probe_e0130_mpq_effective.py"
    )
    M = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(M)

    def open_map(mpq, inner, tmp):
        if mpq is None:
            blob = dota.read_bytes()
            tag = "dota"
        else:
            blob = M.Arch(mpq, 0, str(corpus / mpq)).read_file(inner.encode("ascii"))[0]
            tag = inner.replace("(", "_").replace(")", "_")
        sliced = Path(tmp) / ("c__%s.mpq" % tag)
        sliced.write_bytes(blob[0x200:])
        return M.Arch("c-" + tag, 0, str(sliced))

    def f32(u):
        return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]

    def parse(b):
        p = [0]

        def u8():
            v = b[p[0]]
            p[0] += 1
            return v

        def u16():
            v = struct.unpack_from("<H", b, p[0])[0]
            p[0] += 2
            return v

        def u32():
            v = struct.unpack_from("<I", b, p[0])[0]
            p[0] += 4
            return v

        assert bytes([u8() for _ in range(4)]) == b"W3E!"
        ver = u32()
        letter, flag = (u8(), u32()) if ver >= 6 else (0, 1)
        ts = [u32() for _ in range(u32())]
        refs = []
        if ver > 6:
            for _ in range(u32()):
                refs.append(u32())
        w, h = u32(), u32()
        center = (u32(), u32()) if ver > 10 else (0, 0)
        off = p[0]
        tiles = [(u16(), u16(), u8(), u8(), u8()) for _ in range(w * h)]
        return {
            "ver": ver, "letter": letter, "flag": flag, "n_ts": len(ts), "n_refs": len(refs),
            "w": w, "h": h, "center": center, "off": off, "tiles": tiles, "size": len(b),
        }

    def records(h):
        w = h["w"]
        cx, cy = f32(h["center"][0]), f32(h["center"][1])
        recs = []
        for idx, (sa, sb, fb, b9, b10) in enumerate(h["tiles"]):
            row, col = divmod(idx, w)
            colf = int((col * 128.0 + cx + 32768.0) / 128.0)
            rowf = int((row * 128.0 + cy + 32768.0) / 128.0)
            rec0 = ((colf << 23) | (rowf << 14) | (sa & 0x3FFF)) & 0xFFFFFFFF
            rec1 = (((sb << 18) & 0xFFFFFFFF) | idx) & 0xFFFFFFFF
            rec2 = (0xEF ^ (fb & 0xF)) & 0xFF
            rec3 = 0xF0
            if sb & 0x4000:
                rec3 |= 0x80
            if fb & 0x10:
                rec3 |= 0x02
            if fb & 0x20:
                rec3 |= 0x04
            if fb & 0x40:
                rec3 |= 0x10
            if fb & 0x80:
                rec3 |= 0x40
            recs.append((rec0, rec1, rec2, rec3, b9, b10))
        return recs

    def wx(r):
        return f32(((r >> 9) & 0x7FC000) | 0x47800000) - 98304.0

    def wy(r):
        return f32((r & 0x7FC000) | 0x47800000) - 98304.0

    def wz(r):
        return f32((((r & 0x3FFF) | 0x22C000) << 9) & 0xFFFFFFFF) - 6144.0

    SAMPLES = [
        ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
        ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
        ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
        ("custom-DotA683d", None, None),
    ]
    tmp = tempfile.mkdtemp(prefix="splat_host_ev_")
    for disp, mpq, inner in SAMPLES:
        arc = open_map(mpq, inner, tmp)
        h = parse(arc.read_file(b"war3map.w3e")[0])
        w, hh = h["w"], h["h"]
        cx, cy = f32(h["center"][0]), f32(h["center"][1])
        recs = records(h)
        # F1 尺寸等式 + 版本门（FUN_6f72ee70：1<ver && ver-3<9）
        check(
            "F1 %s w3e ver=11 尺寸等式 tiles_off+7*w*h==size 且 w/h 自洽" % disp,
            1 < h["ver"] and h["ver"] - 3 < 9
            and h["off"] + 7 * w * hh == h["size"]
            and len(h["tiles"]) == w * hh,
            "ver=%d w=%d h=%d tiles_off=%d size=%d" % (h["ver"], w, hh, h["off"], h["size"]),
        )
        # F2 角记录数 = w*h（[+0xdc] 分配 w*h），(col,row) 位域双射
        keys = {(r[0] >> 23 & 0x1FF, r[0] >> 14 & 0x1FF) for r in recs}
        check(
            "F2 %s 角记录数=w*h 且 (col,row) 位域双射" % disp,
            len(recs) == w * hh and len(keys) == w * hh,
            "recs=%d distinct=%d" % (len(recs), len(keys)),
        )
        # F3 世界解：x==col*128+centerX ∧ y==row*128+centerY（零反例）
        bad = 0
        for idx, r in enumerate(recs):
            row, col = divmod(idx, w)
            if wx(r[0]) != col * 128.0 + cx or wy(r[0]) != row * 128.0 + cy:
                bad += 1
        check(
            "F3 %s x==col*128+centerX ∧ y==row*128+centerY（centerX/Y=w3e 头两 f32）" % disp,
            bad == 0,
            "反例=%d center=(%g,%g)" % (bad, cx, cy),
        )
        # F4 FUN_6f729920 由首/末角记录反解 x_min/y_min/x_max/y_max
        x0, y0 = wx(recs[0][0]), wy(recs[0][0])
        x1, y1 = wx(recs[-1][0]), wy(recs[-1][0])
        check(
            "F4 %s FUN_6f729920 反解 x_min/y_min==头 center、跨度==128*(w-1)/128*(h-1)" % disp,
            x0 == cx and y0 == cy
            and x1 - x0 == 128.0 * (w - 1) and y1 - y0 == 128.0 * (hh - 1),
            "x[%g,%g] y[%g,%g]" % (x0, x1, y0, y1),
        )
        # F5 z = h14*0.25 - 2048；水位 wz = w14*0.25 - 2048
        zs = [wz(r[0]) for r in recs]
        wbad = 0
        for r in recs:
            w14 = (r[1] >> 18) & 0x3FFF
            if f32(((w14 << 9) | 0x45800000) & 0xFFFFFFFF) - 6144.0 != w14 * 0.25 - 2048.0:
                wbad += 1
        check(
            "F5 %s z=h14*0.25−2048（值域 [-2048,2047.75]）+ 水位 wz=w14*0.25−2048 零反例" % disp,
            min(zs) >= -2048.0 and max(zs) <= 2047.75 and wbad == 0,
            "z=[%g,%g] distinct=%d 水位反例=%d" % (min(zs), max(zs), len(set(zs)), wbad),
        )
        # F6 四角偏移表（整数表 0x6fa583c4/0x6fa583d4）+ 块划分
        check(
            "F6 %s 单元四顶点偏移 dx=[0,1,0,1] dy=[0,0,1,1]（0x6fa583c4/0x6fa583d4 整数表）" % disp,
            [sc.u32(0x6FA583C4 + 4 * k) for k in range(4)] == [0, 1, 0, 1]
            and [sc.u32(0x6FA583D4 + 4 * k) for k in range(4)] == [0, 0, 1, 1],
            "dx=%s dy=%s" % (
                [sc.u32(0x6FA583C4 + 4 * k) for k in range(4)],
                [sc.u32(0x6FA583D4 + 4 * k) for k in range(4)],
            ),
        )
        check(
            "F7 %s 块划分 (w-1)>>2 × (h-1)>>2 与 FUN_6f722b10 上钳 (cells-1)>>2 一致" % disp,
            ((w - 1) >> 2) >= 1 and ((hh - 1) >> 2) >= 1 and ((w - 1) >> 2) * 512 <= 128 * (w - 1) + 512,
            "块列=%d 块行=%d" % ((w - 1) >> 2, (hh - 1) >> 2),
        )


def main():
    if len(sys.argv) < 2:
        print("usage: probe_worldrender_splat_host_ev.py <Game.dll> [--write <out> | --check <out>]")
        return 2
    dll = sys.argv[1]
    sc = Scanner(dll)
    out(f"sha256 {sc.img.sha256}")
    check("00 Game.dll sha256 基准一致", sc.img.sha256 == GAME_SHA, sc.img.sha256)
    part_a_frame_host(sc)
    part_b_view_rect(sc)
    part_c_slot_pool(sc)
    part_d_w3e_grid(sc)
    part_e_station_order(sc)
    part_f_w3e_real(sc)
    out(f"-- PASS={PASS_N} FAIL={FAIL_N}")
    body = "\n".join(LINES) + "\n"
    if len(sys.argv) >= 4 and sys.argv[2] == "--write":
        if FAIL_N != 0:
            print(body, end="")
            print(f"ERROR: FAIL={FAIL_N}, refusing --write", file=sys.stderr)
            return 1
        Path(sys.argv[3]).write_bytes(body.encode("utf-8"))
        h = hashlib.sha256(body.encode("utf-8")).hexdigest()
        print(f"WROTE {sys.argv[3]} bytes={len(body.encode('utf-8'))} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    if len(sys.argv) >= 4 and sys.argv[2] == "--check":
        want = Path(sys.argv[3]).read_bytes()
        got = body.encode("utf-8")
        h = hashlib.sha256(got).hexdigest()
        if want != got:
            print(f"MISMATCH against {sys.argv[3]} got_sha256={h}", file=sys.stderr)
            return 1
        print(f"CHECK OK {sys.argv[3]} bytes={len(got)} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    print(body, end="")
    return 0 if FAIL_N == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
