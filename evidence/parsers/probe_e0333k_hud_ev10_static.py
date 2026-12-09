#!/usr/bin/env python3
"""E-0333 增补（HUD-EV10）静态零桥探针（2026-12-09 HUD-EV10；消费注记十一（HUD-W10，R200）沿留五面）：
  §1 层队列容器与登记侧（CSimpleTop+0x874 四槽 24B；池名 FRAMEPRIORITY；FUN_6f0b8580 登记／FUN_6f0b7670 有序插入／扩容）
  §2 层队列激活＝调度布防（FUN_6f0b74c0 八站注册／FUN_6f0b73b0 对偶注销）与调度 id↔事件键（十三安装器）
  §3 层队列遍历消费体（八回调：层槽 data/count、合成事件键、类虚表、帧虚槽、断链形）与出队（FUN_6f0b8a80／FUN_6f0b86a0／帧侧进出层）
  §4 FUN_6f0e3970 写入体逐式（13B thunk→槽20 FUN_6f0f11b0→FUN_6f0e71a0 平拷＋脏旗；读体对偶 FUN_6f0e3a00／FUN_6f0e3910；E8 站指令级全集）
  §5 Draw 基矩阵真矩阵源（movups×3＝恒等初值存储半；0x6f3a3228 lea ecx 流向 0x6f3a32ba call FUN_6f0e3a00＝读设备基 A）
  §6 顶右锚定（锚原语 FUN_6f0bd8a0／CFramePointRelative 九点解析／父挂接 FUN_6f0bd750／CGameUI ctor 创建与锚表）
  §7 255B 查表无字符串证据复核
  §8 在库绑定（E-0295 EX28 十六站⊂二十站；E-0268 raw 伪码；E-0170 安装器键域）
只读盘面文件；零桥、零 REA job、零 War3.exe 启动/attach、零运行期探针。
用法：python -I probe_e0333k_hud_ev10_static.py [--write | --check]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import struct
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", ".local", "pylib"))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone import CS_ARCH_X86, CS_MODE_32

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0333k-hud-ev10-static.txt")
EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 回扫法会漏判的函数入口（入口前无 >=2 个 CC 填充：紧随前体跳表数据或对齐填充）
EXTRA_ENTRIES = [0x6F0B74C0, 0x6F0BA100]


class PEImage:
    def __init__(self, path: str) -> None:
        self.raw = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.raw).hexdigest()
        assert self.sha256 == EXPECTED_DLL_SHA256, f"Game.dll sha256 mismatch: {self.sha256}"
        pe_off = struct.unpack_from("<I", self.raw, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.raw, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.raw, pe_off + 20)[0]
        self.ib = struct.unpack_from("<I", self.raw, pe_off + 24 + 28)[0]
        self.dd_reloc_rva, self.dd_reloc_sz = struct.unpack_from("<II", self.raw, pe_off + 24 + 96 + 5 * 8)
        sec_off = pe_off + 24 + opt_sz
        self.secs: list[tuple[str, int, int, int, int]] = []
        for i in range(nsec):
            o = sec_off + i * 40
            nm = self.raw[o : o + 8].rstrip(b"\x00").decode("ascii", errors="replace")
            vsz, rva, rsz, ptr = struct.unpack_from("<IIII", self.raw, o + 8)
            self.secs.append((nm, self.ib + rva, vsz, ptr, rsz))

    def sec(self, name: str) -> tuple[str, int, int, int, int]:
        for s in self.secs:
            if s[0] == name:
                return s
        raise KeyError(name)

    def sec_of(self, va: int) -> str | None:
        for s in self.secs:
            if s[1] <= va < s[1] + s[4]:
                return s[0]
        return None

    def va2off(self, va: int) -> int:
        for _nm, sva, _vsz, ptr, rsz in self.secs:
            if sva <= va < sva + rsz:
                return ptr + (va - sva)
        raise ValueError(f"unmapped VA {va:#x}")

    def rd(self, va: int, n: int) -> bytes:
        o = self.va2off(va)
        return self.raw[o : o + n]

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.rd(va, 4))[0]

    def f32(self, va: int) -> float:
        return struct.unpack("<f", self.rd(va, 4))[0]

    def cstr(self, va: int) -> str:
        o = self.va2off(va)
        end = self.raw.index(b"\x00", o)
        return self.raw[o:end].decode("ascii", errors="replace")

    def rtti_name(self, vt_va: int) -> str | None:
        try:
            col = self.u32(vt_va - 4)
            if not (0x6F940000 <= col < 0x6FBC0000):
                return None
            td = self.u32(col + 12)
            if not (0x6F940000 <= td < 0x6FC00000):
                return None
            s = self.cstr(td + 8)
            return s if s.startswith(".?A") else None
        except Exception:
            return None

    def e8e9_sites(self, target: int) -> list[int]:
        """全 .text 的 E8/E9 rel32 字节型站（逐字节重叠匹配）。"""
        _nm, sva, _vsz, ptr, rsz = self.sec(".text")
        raw = self.raw
        out = []
        for i in range(ptr, ptr + rsz - 5):
            if raw[i] in (0xE8, 0xE9):
                disp = struct.unpack_from("<i", raw, i + 1)[0]
                if ((sva + (i - ptr) + 5 + disp) & 0xFFFFFFFF) == target:
                    out.append(sva + (i - ptr))
        return out

    def dword_sites(self, target: int) -> list[int]:
        """全镜像 dword 字面站（节内 VA；文件头区不计）。"""
        pat = struct.pack("<I", target)
        raw = self.raw
        out: list[int] = []
        pos = 0
        while True:
            idx = raw.find(pat, pos)
            if idx == -1:
                break
            for _nm, sva, _vsz, ptr, rsz in self.secs:
                if ptr <= idx < ptr + rsz:
                    out.append(sva + (idx - ptr))
                    break
            pos = idx + 1
        return out

    def reloc_operand_sites(self) -> set[int]:
        """.reloc HIGHLOW 全部槽位地址集合（操作数所在地址）。"""
        off = self.va2off(self.ib + self.dd_reloc_rva)
        end = off + self.dd_reloc_sz
        out: set[int] = set()
        while off + 8 <= end:
            page_rva, blk_sz = struct.unpack_from("<II", self.raw, off)
            if blk_sz < 8:
                break
            for i in range((blk_sz - 8) // 2):
                ent = struct.unpack_from("<H", self.raw, off + 8 + i * 2)[0]
                if (ent >> 12) == 3:
                    out.add(self.ib + page_rva + (ent & 0xFFF))
            off += blk_sz
        return out


MD = capstone.Cs(CS_ARCH_X86, CS_MODE_32)


def decode(pe: PEImage, lo: int, hi: int, stop_int3: bool = True, first_ret: bool = False) -> list[tuple[int, str, str, int]]:
    """线性解码 [lo,hi)：stop_int3＝遇 int3 停；first_ret＝首条 ret（含）后停。"""
    rows = []
    for ins in MD.disasm(pe.rd(lo, hi - lo), lo):
        if stop_int3 and ins.mnemonic == "int3":
            break
        rows.append((ins.address, ins.mnemonic, ins.op_str, ins.size))
        if first_ret and ins.mnemonic.startswith("ret"):
            break
    return rows


def body_sha16(pe: PEImage, lo: int, hi: int) -> str:
    return hashlib.sha256(pe.rd(lo, hi - lo)).hexdigest()[:16]


def function_starts(pe: PEImage) -> set[int]:
    """.text 函数起点集（每镜像算一次，缓存在 pe 上）：
    ①16 字节对齐且其前 >=2 字节为 CC；或 ②16 字节对齐、其前 1 字节为 CC 且被引用（E8/E9 rel32 目标或非 .text 节 dword 字面）。"""
    cached = getattr(pe, "_starts", None)
    if cached is not None:
        return cached
    _nm, sva, _vsz, ptr, rsz = pe.sec(".text")
    raw = pe.raw
    refs: set[int] = set()
    for i in range(ptr, ptr + rsz - 5):
        if raw[i] in (0xE8, 0xE9):
            disp = struct.unpack_from("<i", raw, i + 1)[0]
            t = sva + (i - ptr) + 5 + disp
            if sva <= t < sva + rsz:
                refs.add(t)
    for nm, _s2, _v2, p2, r2 in pe.secs:
        if nm == ".text":
            continue
        for off in range(p2, p2 + r2 - 3, 4):
            v = struct.unpack_from("<I", raw, off)[0]
            if sva <= v < sva + rsz:
                refs.add(v)
    starts: set[int] = set()
    for v in refs:
        if v % 16 == 0 and raw[ptr + (v - sva) - 1] == 0xCC:
            starts.add(v)
    for off in range(ptr + 16, ptr + rsz, 16):
        if raw[off - 1] == 0xCC and raw[off - 2] == 0xCC:
            starts.add(sva + (off - ptr))
    pe._starts = starts
    return starts


def host_entry(pe: PEImage, va: int) -> int | None:
    """站点所属函数入口＝起点集（并 EXTRA_ENTRIES）中不超过站点的最大者。"""
    cands = [e for e in function_starts(pe) if va - 0x8000 <= e <= va]
    cands += [e for e in EXTRA_ENTRIES if e <= va]
    return max(cands) if cands else None


def covering(pe: PEImage, entry: int, va: int) -> tuple[int, str, str, int] | None:
    """自 entry 线性解码（不因 int3 停），返回覆盖 va 的那条指令。"""
    for row in decode(pe, entry, va + 16, stop_int3=False):
        if row[0] > va:
            return None
        if row[0] <= va < row[0] + row[3]:
            return row
    return None


def verified_call_sites(pe: PEImage, target: int) -> list[tuple[int, int]]:
    """E8 字节站→指令级验证（宿主入口线性解码恰有 call target 起于该址）。返回 [(site, host)]。"""
    out = []
    for site in pe.e8e9_sites(target):
        ent = host_entry(pe, site)
        assert ent is not None, f"no host entry for {site:#x}"
        row = covering(pe, ent, site)
        assert row is not None and row[0] == site and row[1] == "call" and row[2] == hex(target), (
            f"site {site:#x} not an instruction-aligned call: {row}")
        out.append((site, ent))
    return out


def bits_f32(b: int) -> float:
    return struct.unpack("<f", struct.pack("<I", b))[0]


def run_probe() -> tuple[str, int, int]:
    pe = PEImage(DLL_PATH)
    lines: list[str] = []
    passed = 0
    failed = 0

    def chk(cond: bool, label: str, detail: str = "") -> bool:
        nonlocal passed, failed
        if cond:
            passed += 1
            lines.append(f"[PASS] {label}" + (f" :: {detail}" if detail else ""))
        else:
            failed += 1
            lines.append(f"[FAIL] {label}" + (f" :: {detail}" if detail else ""))
        return cond

    def fn(lo: int, hi: int | None = None) -> dict[int, tuple[str, str, int]]:
        """hi 省略＝函数体到首条 ret（含）止；多出口体须给显式 hi。"""
        rows = decode(pe, lo, hi if hi is not None else lo + 0x4000, first_ret=hi is None)
        return {r[0]: (r[1], r[2], r[3]) for r in rows}

    def at(idx: dict[int, tuple[str, str, int]], addr: int, mnem: str, op: str) -> bool:
        got = idx.get(addr)
        return got is not None and got[0] == mnem and got[1] == op

    def pin(idx: dict[int, tuple[str, str, int]], addr: int, mnem: str, op: str, label: str) -> None:
        got = idx.get(addr)
        chk(got is not None and got[0] == mnem and got[1] == op, label,
            f"{addr:#x}: {got[0]} {got[1]}" if got else f"{addr:#x}: <no instruction>")

    def imm(idx: dict[int, tuple[str, str, int]], addr: int, mnem: str, dst: str) -> int | None:
        """指令 (addr) 为 mnem 且目的操作数=dst 时，返回源立即数（dst 空＝push 单操作数；十进制/0x 形皆解析）。"""
        got = idx.get(addr)
        if got is None or got[0] != mnem:
            return None
        tok = got[1] if dst == "" and mnem == "push" else (
            got[1][len(dst) + 2:] if got[1].startswith(dst + ", ") else None)
        if tok is None:
            return None
        try:
            return int(tok, 0)
        except ValueError:
            return None

    lines.append("# E-0333 增补（HUD-EV10）静态零桥取证摘要")
    lines.append(f"target: Game.dll sha256={pe.sha256}")
    lines.append(f"disassembler: capstone {capstone.__version__} CS_ARCH_X86/CS_MODE_32 线性解码（入口表归属宿主）")
    lines.append("")

    # ------------------------------------------------------------------
    # §1 层队列容器与登记侧
    # ------------------------------------------------------------------
    lines.append("## §1 层队列容器与登记侧（CSimpleTop+0x874 四槽 24B；池名 FRAMEPRIORITY）")
    ctor = fn(0x6F0B6A00, 0x6F0B6B80)
    chk(len(ctor) == 86 and ctor[0x6F0B6B7D][0].startswith("ret") and ctor[0x6F0B6B7D][1] == "0xc",
        "S1.1 CSimpleTop ctor FUN_6f0b6a00 体 86 条 ret 0xc 收口（[0x6f0b6a00,0x6f0b6b80)）",
        f"n={len(ctor)} sha16={body_sha16(pe, 0x6F0B6A00, 0x6F0B6B80)}")
    chk(pe.rtti_name(0x6F95C768) == ".?AVCSimpleTop@@" and pe.rtti_name(0x6F95C850) == ".?AVCSimpleTop@@",
        "S1.2 CSimpleTop 双虚表 0x6f95c768（主）/0x6f95c850（+0xb4 CFrame 基）RTTI 皆=.?AVCSimpleTop@@")
    dtor = fn(0x6F0B6D30, 0x6F0B6F00)
    chk(at(dtor, 0x6F0B6D5B, "mov", "dword ptr [esi], 0x6f95c768") and at(dtor, 0x6F0B6D61, "mov", "dword ptr [esi + 0xb4], 0x6f95c850")
        and at(dtor, 0x6F0B6DF9, "call", "0x6f771b16") and at(dtor, 0x6F0B6DBD, "push", "0x6f0b6ba0")
        and at(dtor, 0x6F0B6DC6, "lea", "eax, [esi + 0x874]"),
        "S1.3 CSimpleTop dtor FUN_6f0b6d30：双虚表写站（0x6f95c768/0x6f95c850=.?AVCSimpleTop@@）＋eh 向量析构迭代器 FUN_6f771b16(first=top+0x874, dtor=FUN_6f0b6ba0)",
        f"rtti(+0xb4)={pe.rtti_name(0x6F95C850)}")
    pin(ctor, 0x6F0B6B01, "push", "0x6f0b6ba0", "S1.4 ctor 尾 eh 向量构造迭代器实参 dtor=FUN_6f0b6ba0（站 0x6f0b6b01）")
    pin(ctor, 0x6F0B6B06, "push", "0x6f0b6900", "S1.5 ctor 尾 eh 向量构造迭代器实参 ctor=FUN_6f0b6900（站 0x6f0b6b06）")
    chk(imm(ctor, 0x6F0B6B0B, "push", "") == 4, "S1.6 ctor 尾 eh 向量构造迭代器实参 count=4（站 0x6f0b6b0b）")
    chk(imm(ctor, 0x6F0B6B0D, "push", "") == 0x18, "S1.7 ctor 尾 eh 向量构造迭代器实参 size=0x18（站 0x6f0b6b0d）")
    pin(ctor, 0x6F0B6B0F, "lea", "eax, [esi + 0x874]", "S1.8 ctor 尾 eh 向量构造迭代器实参 first=top+0x874（站 0x6f0b6b0f）")
    pin(ctor, 0x6F0B6B1A, "call", "0x6f771ab4", "S1.9 ctor 尾 eh 向量构造迭代器调用 FUN_6f771ab4（站 0x6f0b6b1a）＝4×24B 槽数组")
    pin(ctor, 0x6F0B6B1F, "mov", "dword ptr [0x6fbba0d0], esi", "S1.10 ctor 写全局当前 top 槽 [0x6fbba0d0]=this（站 0x6f0b6b1f）")
    pin(ctor, 0x6F0B6B2B, "mov", "dword ptr [esi + 0x16c], 0", "S1.11 ctor 清捕获帧 [top+0x16c]（站 0x6f0b6b2b）")
    pin(ctor, 0x6F0B6B37, "mov", "dword ptr [esi + 0x170], 0", "S1.12 ctor 清拖拽帧 [top+0x170]（站 0x6f0b6b37）")
    pin(ctor, 0x6F0B6B48, "mov", "dword ptr [esi + 0x870], 1", "S1.13 ctor 置层 4 汇总旗 [top+0x870]=1（站 0x6f0b6b48）")
    slot_init = fn(0x6F0B6900)
    chk(len(slot_init) == 8 and [slot_init[a][1] for a in (0x6F0B6900, 0x6F0B6908, 0x6F0B690F, 0x6F0B6916, 0x6F0B691D, 0x6F0B6924)] == [
        "dword ptr [ecx], 0", "dword ptr [ecx + 4], 0", "dword ptr [ecx + 8], 0", "dword ptr [ecx + 0xc], 0",
        "dword ptr [ecx + 0x10], 0", "dword ptr [ecx + 0x14], 0"] and slot_init[0x6F0B6906][1] == "eax, ecx",
        "S1.14 槽 ctor FUN_6f0b6900＝8 条：{+0,+4,+8,+0xc,+0x10,+0x14} 六 dword 清零＋返 this（六域槽布局：容量/已分配/数据指针/粒度/计数/预留）",
        f"n={len(slot_init)}")
    slot_dtor = fn(0x6F0B6BA0)
    chk(at(slot_dtor, 0x6F0B6BB3, "push", "eax") and at(slot_dtor, 0x6F0B6BAE, "push", "0x6fb7d550")
        and at(slot_dtor, 0x6F0B6BB4, "call", "0x6f1205ce") and len(slot_dtor) == 15,
        "S1.15 槽 dtor FUN_6f0b6ba0＝15 条，释放数据指针经 Storm!Ordinal_403（池名 0x6fb7d550）",
        f"n={len(slot_dtor)}")
    chk(pe.rd(0x6FB7D550, 20) == b".PAVFRAMEPRIORITY@@\x00",
        "S1.16 层槽数组池名字串 0x6fb7d550 字面＝'.PAVFRAMEPRIORITY@@'（FRAMEPRIORITY 优先级节点；第 2 字节为 P 非 ?）",
        repr(pe.rd(0x6FB7D550, 20)))
    chk(pe.cstr(0x6FB7CD20) == ".?AUSIMPLEFRAMENODE@@" and pe.cstr(0x6FB7D530) == ".?AURENDERBATCHENTRY@@",
        "S1.17 邻域池名：0x6fb7cd20=SIMPLEFRAMENODE／0x6fb7d530=RENDERBATCHENTRY",
        f"{pe.cstr(0x6FB7CD20)} / {pe.cstr(0x6FB7D530)}")
    reg = fn(0x6F0B8580)
    chk(len(reg) == 40 and reg[0x6F0B85E7][0].startswith("ret") and reg[0x6F0B85E7][1] == "0xc",
        "S1.18 登记 FUN_6f0b8580 40 条 ret 0xc（EV9 S6.1 复钉）", f"n={len(reg)} sha16={body_sha16(pe, 0x6F0B8580, 0x6F0B85EA)}")
    pin(reg, 0x6F0B8590, "lea", "eax, [edi + edi*2]", "S1.19 登记体层步算式 eax=layer*3（站 0x6f0b8590）")
    pin(reg, 0x6F0B8593, "lea", "ecx, [ecx + eax*8]", "S1.20 登记体层步算式 ecx=top+layer*24（站 0x6f0b8593）")
    pin(reg, 0x6F0B8596, "add", "ecx, 0x874", "S1.21 登记体槽基址 +0x874（站 0x6f0b8596）")
    pin(reg, 0x6F0B859F, "cmp", "ebx, -1", "S1.22 登记体优先级实参 -1 判别（站 0x6f0b859f）")
    pin(reg, 0x6F0B85A7, "mov", "ebx, dword ptr [eax + 0x84]", "S1.23 登记体优先级缺省＝[frame+0x84]（站 0x6f0b85a7；帧层级域）")
    pin(reg, 0x6F0B85AD, "mov", "esi, dword ptr [ecx + 0x10]", "S1.24 登记体取旧计数 esi=[slot+0x10]（站 0x6f0b85ad）")
    pin(reg, 0x6F0B85B2, "push", "0x8e", "S1.25 登记体分配行号 0x8e（源串 0x6f95c874=CSimpleTop.cpp）")
    pin(reg, 0x6F0B85BE, "call", "0x6f120628", "S1.26 登记体 8B 节点经 Storm!Ordinal_401 分配（站 0x6f0b85be）")
    pin(reg, 0x6F0B85CA, "mov", "dword ptr [eax], edx", "S1.27 登记体节点 {+0=frame}（站 0x6f0b85ca）")
    pin(reg, 0x6F0B85CC, "mov", "dword ptr [eax + 4], ebx", "S1.28 登记体节点 {+4=优先级}（站 0x6f0b85cc）")
    pin(reg, 0x6F0B85CF, "call", "0x6f0b7670", "S1.29 登记体入队 FUN_6f0b7670（站 0x6f0b85cf）")
    pin(reg, 0x6F0B85D4, "test", "esi, esi", "S1.30 登记体旧计数零判（站 0x6f0b85d4）")
    pin(reg, 0x6F0B85DC, "call", "0x6f0b74c0", "S1.31 登记体原空激活 FUN_6f0b74c0(layer)（站 0x6f0b85dc）")
    enq = fn(0x6F0B7670, 0x6F0B771C)
    chk(len(enq) == 76 and at(enq, 0x6F0B76FA, "ret", "4") and at(enq, 0x6F0B771A, "jmp", "0x6f0b76e6"),
        "S1.32 入队 FUN_6f0b7670 76 条 ret 4（含移位插入支 0x6f0b76fd..0x6f0b771a 回跳 0x6f0b76e6）",
        f"n={len(enq)} sha16={body_sha16(pe, 0x6F0B7670, 0x6F0B771C)}")
    pin(enq, 0x6F0B767C, "mov", "ebx, dword ptr [ebx + 4]", "S1.33 入队排序键＝节点 [node+4] 优先级（站 0x6f0b767c）")
    pin(enq, 0x6F0B768A, "add", "edi, 8", "S1.34 入队扩容步 +8 项（站 0x6f0b768a）")
    pin(enq, 0x6F0B76A1, "call", "0x6f0b70e0", "S1.35 入队粒度缺省经 FUN_6f0b70e0（站 0x6f0b76a1）")
    pin(enq, 0x6F0B76BD, "call", "0x6f0b8280", "S1.36 入队重分配经 FUN_6f0b8280（站 0x6f0b76bd）")
    pin(enq, 0x6F0B76D6, "cmp", "ebx, dword ptr [eax + 4]", "S1.37 入队有序插入比较：新优先级 vs 现存节点优先级（站 0x6f0b76d6）")
    pin(enq, 0x6F0B76D9, "ja", "0x6f0b76fd", "S1.38 入队严格大于即定位（站 0x6f0b76d9；相等不定位＝稳定序）")
    pin(enq, 0x6F0B76EE, "mov", "dword ptr [eax + edx*4], ecx", "S1.39 入队尾追存储（站 0x6f0b76ee）")
    pin(enq, 0x6F0B76F1, "inc", "dword ptr [esi + 0x10]", "S1.40 入队计数自增 [slot+0x10]（站 0x6f0b76f1）")
    pin(enq, 0x6F0B7708, "mov", "eax, dword ptr [ecx - 4]", "S1.41 入队移位环上移一项（站 0x6f0b7708）")
    pin(enq, 0x6F0B7717, "mov", "dword ptr [eax + edx*4], ecx", "S1.42 入队定位存储（站 0x6f0b7717）")
    grow = fn(0x6F0B8280)
    chk(len(grow) == 52 and at(grow, 0x6F0B82A2, "call", "0x6f12062e") and at(grow, 0x6F0B82B7, "call", "0x6f120628")
        and at(grow, 0x6F0B82F5, "call", "0x6f1205ce"),
        "S1.43 重分配 FUN_6f0b8280 52 条：Storm 重分配→失败兜底新分配+拷贝+释放",
        f"n={len(grow)} sha16={body_sha16(pe, 0x6F0B8280, 0x6F0B8301)}")
    gran = fn(0x6F0B70E0, 0x6F0B7119)
    chk(len(gran) == 21 and at(gran, 0x6F0B7109, "mov", "dword ptr [ecx + 0xc], 0x40"),
        "S1.44 粒度 FUN_6f0b70e0 21 条：≥0x40 写回 0x40，否则向下取 2 的幂（最小 1）",
        f"n={len(gran)} sha16={body_sha16(pe, 0x6F0B70E0, 0x6F0B7119)}")
    chk(verified_call_sites(pe, 0x6F0B7670) == [(0x6F0B85CF, 0x6F0B8580)],
        "S1.45 入队 FUN_6f0b7670 E8 站指令级恰 1（登记体）", str(verified_call_sites(pe, 0x6F0B7670)))
    chk(pe.dword_sites(0x6F0B7670) == [] and pe.dword_sites(0x6F0B8580) == [],
        "S1.46 入队/登记体全镜像 dword 零引用（非虚槽体）")
    lines.append("")

    # ------------------------------------------------------------------
    # §2 激活＝调度布防；调度 id↔事件键
    # ------------------------------------------------------------------
    lines.append("## §2 层激活＝调度布防（FUN_6f057a90 八站）与调度 id↔事件键（十三安装器）")
    act = fn(0x6F0B74C0, 0x6F0B75F0)
    dea = fn(0x6F0B73B0, 0x6F0B74B0)
    chk(len(act) == 91 and at(act, 0x6F0B75ED, "ret", "4"),
        "S2.1 激活 FUN_6f0b74c0 91 条（四臂各 ret 4；跳表 0x6f0b75f0 前止）",
        f"n={len(act)} sha16={body_sha16(pe, 0x6F0B74C0, 0x6F0B75F0)}")
    chk(len(dea) == 83 and at(dea, 0x6F0B74AD, "ret", "4"),
        "S2.2 注销 FUN_6f0b73b0 83 条（四臂各 ret 4；跳表 0x6f0b74b0 前止）",
        f"n={len(dea)} sha16={body_sha16(pe, 0x6F0B73B0, 0x6F0B74B0)}")
    chk([pe.u32(0x6F0B75F0 + 4 * k) for k in range(4)] == [0x6F0B751C, 0x6F0B7539, 0x6F0B7586, 0x6F0B75D3],
        "S2.3 激活臂跳表 0x6f0b75f0＝{层0=0x6f0b751c,层1=0x6f0b7539,层2=0x6f0b7586,层3=0x6f0b75d3}",
        ", ".join(hex(pe.u32(0x6F0B75F0 + 4 * k)) for k in range(4)))
    chk([pe.u32(0x6F0B74B0 + 4 * k) for k in range(4)] == [0x6F0B740C, 0x6F0B7423, 0x6F0B745E, 0x6F0B7499],
        "S2.4 注销臂跳表 0x6f0b74b0＝{层0=0x6f0b740c,层1=0x6f0b7423,层2=0x6f0b745e,层3=0x6f0b7499}",
        ", ".join(hex(pe.u32(0x6F0B74B0 + 4 * k)) for k in range(4)))
    # 八站布防表：(层, 调度 id, 回调, 合成事件键, 激活 ecx/edx/call 站, 注销 ecx/edx/call 站)
    ARM = [
        (0, 0x1, 0x6F0B79A0, 0x40060067, 0x6F0B7529, 0x6F0B7524, 0x6F0B752F, 0x6F0B7413, 0x6F0B740E, 0x6F0B7419),
        (1, 0x8, 0x6F0B7A50, 0x40060064, 0x6F0B7547, 0x6F0B7541, 0x6F0B754C, 0x6F0B742B, 0x6F0B7426, 0x6F0B7430),
        (1, 0x9, 0x6F0B7BD0, 0x40060066, 0x6F0B755F, 0x6F0B7559, 0x6F0B7564, 0x6F0B743D, 0x6F0B7438, 0x6F0B7442),
        (1, 0xA, 0x6F0B7B10, 0x40060065, 0x6F0B7576, 0x6F0B7571, 0x6F0B757C, 0x6F0B744E, 0x6F0B7449, 0x6F0B7454),
        (2, 0xC, 0x6F0B7FD0, 0x400500CA, 0x6F0B7594, 0x6F0B758E, 0x6F0B7599, 0x6F0B7466, 0x6F0B7461, 0x6F0B746B),
        (2, 0xB, 0x6F0B7F40, 0x400500C8, 0x6F0B75AC, 0x6F0B75A6, 0x6F0B75B1, 0x6F0B7478, 0x6F0B7473, 0x6F0B747D),
        (2, 0xE, 0x6F0B80D0, 0x400500C9, 0x6F0B75C3, 0x6F0B75BE, 0x6F0B75C9, 0x6F0B7489, 0x6F0B7484, 0x6F0B748F),
        (3, 0x10, 0x6F0B8160, 0x400500CD, 0x6F0B75E0, 0x6F0B75DB, 0x6F0B75E6, 0x6F0B74A0, 0x6F0B749B, 0x6F0B74A6),
    ]
    for k, (layer, sid, cb, _key, ecx_a, edx_a, call_a, ecx_d, edx_d, call_d) in enumerate(ARM, 1):
        ok = (imm(act, ecx_a, "mov", "ecx") == sid and at(act, edx_a, "mov", f"edx, {cb:#x}")
              and at(act, call_a, "call", "0x6f057a90")
              and imm(dea, ecx_d, "mov", "ecx") == sid and at(dea, edx_d, "mov", f"edx, {cb:#x}")
              and at(dea, call_d, "call", "0x6f058060"))
        chk(ok, f"S2.{4+k} 布防站层{layer}：激活 (id={sid:#x}, cb={cb:#x})→FUN_6f057a90 @ {call_a:#x}；注销对偶→FUN_6f058060 @ {call_d:#x}")
    chk(at(act, 0x6F0B751D, "mov", "dword ptr [esp], 0x3f800000") and at(act, 0x6F0B752E, "push", "ebx"),
        "S2.13 布防实参形：周期 1.0f（[esp]）＋上下文=this（push ebx；栈参 2）")
    chk(at(dea, 0x6F0B740C, "push", "-1") and at(dea, 0x6F0B7418, "push", "edi"),
        "S2.14 注销实参形：上下文=this（push edi）＋-1（栈参 2）")
    pin(act, 0x6F0B74C9, "cmp", "eax, 4", "S2.15 激活层 4 特判（站 0x6f0b74c9）")
    pin(act, 0x6F0B74CE, "cmp", "dword ptr [ebx + 0x870], 0", "S2.16 激活层 4 汇总旗判 [top+0x870]（站 0x6f0b74ce）")
    pin(act, 0x6F0B74DF, "lea", "edi, [ebx + 0x884]", "S2.17 激活层 4 环基址＝四槽计数域 [top+0x884]（站 0x6f0b74df）")
    pin(act, 0x6F0B74F3, "add", "edi, 0x18", "S2.18 激活层 4 环步 24（站 0x6f0b74f3）")
    pin(act, 0x6F0B74FD, "mov", "dword ptr [ebx + 0x870], 1", "S2.19 激活层 4 置汇总旗=1（站 0x6f0b74fd）")
    pin(dea, 0x6F0B73ED, "mov", "dword ptr [edi + 0x870], 0", "S2.20 注销层 4 清汇总旗=0（站 0x6f0b73ed）")
    act_sites = verified_call_sites(pe, 0x6F0B74C0)
    dea_sites = verified_call_sites(pe, 0x6F0B73B0)
    chk([s for s, _h in act_sites] == [0x6F0B74ED, 0x6F0B85DC, 0x6F37366C, 0x6F3739BF, 0x6F373BEC, 0x6F39076F, 0x6F3907D4,
                                      0x6F390946, 0x6F390A6F, 0x6F390AB4, 0x6F390B65, 0x6F391A78, 0x6F391B68]
        and act_sites[0][1] == 0x6F0B74C0 and act_sites[1][1] == 0x6F0B8580 and pe.dword_sites(0x6F0B74C0) == [],
        "S2.21 激活 FUN_6f0b74c0 E8 站指令级 13（自递归 1＋登记体 1＋对局 UI 11）、dword 零引用",
        " ".join(f"{s:#x}@{h:#x}" for s, h in act_sites))
    chk([s for s, _h in dea_sites] == [0x6F0B73DD, 0x6F0B8B0D, 0x6F37363C, 0x6F373A04, 0x6F373ADA, 0x6F38BA44, 0x6F38BAB4,
                                      0x6F38BC26, 0x6F38BD2F, 0x6F38BD92, 0x6F38BF35, 0x6F391A3B, 0x6F391B2B]
        and dea_sites[0][1] == 0x6F0B73B0 and dea_sites[1][1] == 0x6F0B8A80 and pe.dword_sites(0x6F0B73B0) == [],
        "S2.22 注销 FUN_6f0b73b0 E8 站指令级 13（自递归 1＋出队体 1＋对局 UI 11）、dword 零引用",
        " ".join(f"{s:#x}@{h:#x}" for s, h in dea_sites))
    # 十三安装器：入口→(键, 调度 id)
    inst: dict[int, tuple[int, int]] = {}
    for ent in range(0x6F0590C0, 0x6F059481, 0x50):
        key = None
        sid = None
        for a, m, o, _sz in decode(pe, ent, ent + 0x50):
            if m == "call" and o == "0x6f057a90":
                break
            if m == "push" and o.startswith("0x4") and key is None:
                key = int(o, 16)
            if m == "mov" and o.startswith("ecx, ") and re.fullmatch(r"0x[0-9a-f]+|\d+", o.split(", ")[1]):
                sid = int(o.split(", ")[1], 0)
        assert key is not None and sid is not None, (hex(ent), key, sid)
        inst[ent] = (key, sid)
    want_inst = {
        0x6F0590C0: (0x40060067, 0x1), 0x6F059110: (0x40060068, 0x1B), 0x6F059160: (0x40060064, 0x8),
        0x6F0591B0: (0x40060065, 0xA), 0x6F059200: (0x40060066, 0x9), 0x6F059250: (0x400500C8, 0xB),
        0x6F0592A0: (0x400500CC, 0xF), 0x6F0592F0: (0x400500CA, 0xC), 0x6F059340: (0x400500CB, 0xD),
        0x6F059390: (0x400500C9, 0xE), 0x6F0593E0: (0x400500CD, 0x10), 0x6F059430: (0x40040065, 0x2),
        0x6F059480: (0x40040064, 0x1C)}
    chk(inst == want_inst, "S2.23 十三安装器 (键,调度 id) 全表（E-0164/E-0170⑤ 安装器域指令级复读）",
        " ".join(f"{e:#x}→{k:#x}/id{s:#x}" for e, (k, s) in inst.items()))
    id2key = {s: k for _e, (k, s) in inst.items()}
    chk(len(id2key) == 13 and all(id2key[sid] == key for _layer, sid, _cb, key, *_rest in ARM),
        "S2.24 层布防八调度 id 的安装键（id→键）全等：1→0x40060067／8→0x40060064／9→0x40060066／0xa→0x40060065／0xb→0x400500c8／0xc→0x400500ca／0xe→0x400500c9／0x10→0x400500cd",
        " ".join(f"{sid:#x}→{id2key[sid]:#x}" for _l, sid, _c, _k, *_rest in ARM))
    lines.append("")

    # ------------------------------------------------------------------
    # §3 遍历消费体（八回调）与出队
    # ------------------------------------------------------------------
    lines.append("## §3 层队列遍历消费体（八回调）与出队（FUN_6f0b8a80／FUN_6f0b86a0／帧侧进出层）")
    chk(pe.rtti_name(0x6F95655C) == ".?AVCCharEvent@@" and pe.rtti_name(0x6F956550) == ".?AVCKeyEvent@@"
        and pe.rtti_name(0x6F956574) == ".?AVCMouseEvent@@",
        "S3.1 合成事件类虚表 RTTI：0x6f95655c=CCharEvent／0x6f956550=CKeyEvent／0x6f956574=CMouseEvent（拷贝 ctor FUN_6f058560 写表）")
    # 回调钉：(名, 条数, 钉表[(addr, mnem, op)])
    CB = [
        ("FUN_6f0b79a0 层0 遍历", 62, 0x6F0B7A48, [
            (0x6F0B79CD, "mov", "eax, dword ptr [ecx]"), (0x6F0B79D4, "mov", "eax, dword ptr [ecx + 4]"),
            (0x6F0B79DA, "mov", "eax, dword ptr [ecx + 8]"),
            (0x6F0B79E3, "mov", "dword ptr [ebp - 0x2c], 0x6f95655c"), (0x6F0B79ED, "mov", "eax, dword ptr [ebx + 0x884]"),
            (0x6F0B79F8, "mov", "dword ptr [ebp - 0x24], 0x40060067"), (0x6F0B7A06, "test", "esi, esi"),
            (0x6F0B7A08, "jne", "0x6f0b7a26"), (0x6F0B7A0A, "mov", "eax, dword ptr [ebx + 0x87c]"),
            (0x6F0B7A17, "mov", "ecx, dword ptr [eax]"), (0x6F0B7A1B, "call", "dword ptr [eax + 0x40]"),
            (0x6F0B7A1E, "inc", "edi"), (0x6F0B7A21, "cmp", "edi, dword ptr [ebp - 0x30]"), (0x6F0B7A24, "jl", "0x6f0b7a06"),
            (0x6F0B7A2A, "sete", "al"), (0x6F0B7A40, "call", "0x6f771125")]),
        ("FUN_6f0b7a50 层1 键0x64", 65, 0x6F0B7B02, [
            (0x6F0B7A7D, "mov", "eax, dword ptr [ecx]"), (0x6F0B7A84, "mov", "eax, dword ptr [ecx + 4]"),
            (0x6F0B7A8A, "mov", "eax, dword ptr [ecx + 8]"), (0x6F0B7A90, "mov", "eax, dword ptr [ecx + 0xc]"),
            (0x6F0B7A99, "mov", "dword ptr [ebp - 0x30], 0x6f956550"), (0x6F0B7AA3, "mov", "eax, dword ptr [ebx + 0x89c]"),
            (0x6F0B7AAE, "mov", "dword ptr [ebp - 0x28], 0x40060064"), (0x6F0B7AC4, "mov", "eax, dword ptr [ebx + 0x894]"),
            (0x6F0B7AD1, "mov", "ecx, dword ptr [eax]"), (0x6F0B7AD5, "call", "dword ptr [eax + 0x44]"),
            (0x6F0B7AE4, "sete", "al"), (0x6F0B7AFA, "call", "0x6f771125")]),
        ("FUN_6f0b7b10 层1 键0x65", 65, 0x6F0B7BC2, [
            (0x6F0B7B59, "mov", "dword ptr [ebp - 0x30], 0x6f956550"), (0x6F0B7B63, "mov", "eax, dword ptr [ebx + 0x89c]"),
            (0x6F0B7B6E, "mov", "dword ptr [ebp - 0x28], 0x40060065"), (0x6F0B7B84, "mov", "eax, dword ptr [ebx + 0x894]"),
            (0x6F0B7B95, "call", "dword ptr [eax + 0x48]"), (0x6F0B7BA4, "sete", "al"), (0x6F0B7BBA, "call", "0x6f771125")]),
        ("FUN_6f0b7bd0 层1 键0x66", 65, 0x6F0B7C82, [
            (0x6F0B7C19, "mov", "dword ptr [ebp - 0x30], 0x6f956550"), (0x6F0B7C23, "mov", "eax, dword ptr [ebx + 0x89c]"),
            (0x6F0B7C2E, "mov", "dword ptr [ebp - 0x28], 0x40060066"), (0x6F0B7C44, "mov", "eax, dword ptr [ebx + 0x894]"),
            (0x6F0B7C55, "call", "dword ptr [eax + 0x4c]"), (0x6F0B7C64, "sete", "al"), (0x6F0B7C7A, "call", "0x6f771125")]),
        ("FUN_6f0b7f40 层2 捕获帧 0x400500c8", 48, 0x6F0B7FCE, [
            (0x6F0B7F6C, "mov", "edi, dword ptr [esi + 0x16c]"), (0x6F0B7F78, "cmp", "dword ptr [esi + 0x170], edx"),
            (0x6F0B7F84, "call", "0x6f058560"), (0x6F0B7F98, "mov", "dword ptr [ebp - 0x3c], 0x400500c8"),
            (0x6F0B7F9F, "call", "dword ptr [eax + 0x50]"), (0x6F0B7FA2, "mov", "edx, 1"),
            (0x6F0B7FA7, "mov", "dword ptr [esi + 0x170], edi"), (0x6F0B7FB1, "sete", "al"), (0x6F0B7FC6, "call", "0x6f771125")]),
        ("FUN_6f0b7fd0 层2 树走查 0x400500ca", 85, 0x6F0B80CD, [
            (0x6F0B8006, "call", "0x6f058560"), (0x6F0B800F, "mov", "ecx, dword ptr [ebx + 0x16c]"),
            (0x6F0B801E, "movdqu", "xmmword ptr [ebx + 0x8d4], xmm0"), (0x6F0B8026, "mov", "dword ptr [ebp - 0x3c], 0x400500ca"),
            (0x6F0B8035, "movdqu", "xmmword ptr [ebx + 0x8e4], xmm0"), (0x6F0B8042, "mov", "dword ptr [ebx + 0x8f4], eax"),
            (0x6F0B8048, "mov", "dword ptr [ebx + 0x168], 1"), (0x6F0B8052, "mov", "eax, dword ptr [ebx + 0x8b4]"),
            (0x6F0B8060, "mov", "eax, dword ptr [ebx + 0x8ac]"), (0x6F0B8073, "call", "dword ptr [eax + 0x38]"),
            (0x6F0B8076, "test", "eax, eax"), (0x6F0B8078, "jne", "0x6f0b8085"), (0x6F0B8085, "mov", "edi, ebx"),
            (0x6F0B8091, "mov", "dword ptr [ebx + 0x16c], edi"), (0x6F0B809D, "call", "dword ptr [eax + 0x60]"),
            (0x6F0B80A8, "call", "dword ptr [eax + 0x5c]"), (0x6F0B80AF, "sete", "al"), (0x6F0B80C5, "call", "0x6f771125")]),
        ("FUN_6f0b80d0 层2 拖拽帧 0x400500c9", 48, 0x6F0B8158, [
            (0x6F0B80FD, "mov", "edi, dword ptr [ebx + 0x170]"), (0x6F0B810D, "call", "0x6f058560"),
            (0x6F0B811D, "mov", "dword ptr [ebp - 0x3c], 0x400500c9"), (0x6F0B8124, "call", "dword ptr [eax + 0x54]"),
            (0x6F0B8127, "mov", "esi, 1"), (0x6F0B812C, "mov", "dword ptr [ebx + 0x170], 0"),
            (0x6F0B813A, "sete", "al"), (0x6F0B8150, "call", "0x6f771125")]),
        ("FUN_6f0b8160 层3 遍历 0x400500cd", 56, 0x6F0B81F3, [
            (0x6F0B8193, "call", "0x6f058560"), (0x6F0B8198, "mov", "eax, dword ptr [ebx + 0x8cc]"),
            (0x6F0B81A3, "mov", "dword ptr [ebp - 0x3c], 0x400500cd"), (0x6F0B81B5, "mov", "eax, dword ptr [ebx + 0x8c4]"),
            (0x6F0B81C6, "call", "dword ptr [eax + 0x58]"), (0x6F0B81D5, "sete", "al"), (0x6F0B81EB, "call", "0x6f771125")]),
    ]
    cb_hosts = [(0x6F0B79A0, 0x6F0B7A4A), (0x6F0B7A50, 0x6F0B7B04), (0x6F0B7B10, 0x6F0B7BC4), (0x6F0B7BD0, 0x6F0B7C84),
                (0x6F0B7F40, 0x6F0B7FD0), (0x6F0B7FD0, 0x6F0B80D0), (0x6F0B80D0, 0x6F0B8160), (0x6F0B8160, 0x6F0B8200)]
    for k, ((name, n, last, pins), (lo, hi)) in enumerate(zip(CB, cb_hosts), 2):
        rows = fn(lo, hi)
        chk(len(rows) == n and rows[last][0] == "ret",
            f"S3.{k} {name}：{n} 条 ret 收口 @ {last:#x}", f"n={len(rows)} sha16={body_sha16(pe, lo, last + 1)}")
        bad = [f"{a:#x}" for a, m, o in pins if not at(rows, a, m, o)]
        chk(not bad, f"S3.{9+k} {name}：{len(pins)} 站钉全中（层槽 data/count、事件键、类虚表、帧虚槽、断链、通知）",
            "miss=" + ",".join(bad) if bad else " ".join(f"{a:#x}:{m} {o}" for a, m, o in pins if "call" in m))
    chk(all(pe.sec_of(v) == ".text" for v in pe.dword_sites(0x6F0B79A0) + pe.dword_sites(0x6F0B7A50)
             + pe.dword_sites(0x6F0B7B10) + pe.dword_sites(0x6F0B7BD0) + pe.dword_sites(0x6F0B7F40)
             + pe.dword_sites(0x6F0B7FD0) + pe.dword_sites(0x6F0B80D0) + pe.dword_sites(0x6F0B8160)),
        "S3.19x 八回调全镜像引用仅 .text 内布防站立即数（非虚槽、.rdata 零引用）")
    deq = fn(0x6F0B8A80, 0x6F0B8B1B)
    chk(len(deq) == 60 and at(deq, 0x6F0B8B18, "ret", "8"),
        "S3.19 出队 FUN_6f0b8a80 60 条 ret 8（[0x6f0b8a80,0x6f0b8b1b)）", f"n={len(deq)} sha16={body_sha16(pe, 0x6F0B8A80, 0x6F0B8B1B)}")
    for a, m, o, lab in [
        (0x6F0B8A8E, "mov", "edi, dword ptr [ecx + eax*8 + 0x884]", "S3.20 出队取旧计数（层步 24 的计数域）"),
        (0x6F0B8AA3, "mov", "eax, dword ptr [edx + 0x87c]", "S3.21 出队取层数据指针"),
        (0x6F0B8AB2, "cmp", "dword ptr [ebx], ecx", "S3.22 出队线性查首匹配 node.frame==frame"),
        (0x6F0B8AC7, "push", "esi", "S3.23 出队移除实参=定位下标"),
        (0x6F0B8AC8, "lea", "ecx, [edx + 0x874]", "S3.24 出队移除接收者=层槽"),
        (0x6F0B8ACE, "call", "0x6f0b86a0", "S3.25 出队经 FUN_6f0b86a0 按下标移除"),
        (0x6F0B8AD7, "push", "0x6f950b70", "S3.26 出队释放名 'delete'"),
        (0x6F0B8ADD, "call", "0x6f1205ce", "S3.27 出队节点经 Storm!Ordinal_403 释放"),
        (0x6F0B8AE8, "cmp", "ecx, dword ptr [ebx + 0x16c]", "S3.28 出队判被删帧是否捕获帧 [top+0x16c]"),
        (0x6F0B8AF2, "call", "dword ptr [eax + 0x60]", "S3.29 出队捕获帧 slot24 通知"),
        (0x6F0B8AF5, "mov", "dword ptr [ebx + 0x16c], 0", "S3.30 出队清捕获帧"),
        (0x6F0B8AFF, "cmp", "esi, edi", "S3.31 出队末节点判（下标<旧计数）"),
        (0x6F0B8B03, "cmp", "edi, 1", "S3.32 出队末节点判（旧计数==1）"),
        (0x6F0B8B0D, "call", "0x6f0b73b0", "S3.33 出队唯一节点→注销层 FUN_6f0b73b0(layer)"),
    ]:
        pin(deq, a, m, o, lab)
    chk(pe.cstr(0x6F950B70) == "delete", "S3.34 释放名串 0x6f950b70='delete'", pe.cstr(0x6F950B70))
    rem = fn(0x6F0B86A0)
    chk(len(rem) == 57 and at(rem, 0x6F0B8718, "ret", "4") and at(rem, 0x6F0B86B9, "mov", "eax, dword ptr [ecx + 4]")
        and at(rem, 0x6F0B86CB, "dec", "dword ptr [esi + 0x10]") and at(rem, 0x6F0B86D6, "add", "edi, -8")
        and at(rem, 0x6F0B870C, "call", "0x6f0b8280"),
        "S3.35 按下标移除 FUN_6f0b86a0 57 条：下移环＋计数自减＋缩容步 -8（对称扩容）＋重分配 FUN_6f0b8280",
        f"n={len(rem)} sha16={body_sha16(pe, 0x6F0B86A0, 0x6F0B871B)}")
    chk(verified_call_sites(pe, 0x6F0B86A0) == [(0x6F0B8ACE, 0x6F0B8A80)] and pe.dword_sites(0x6F0B86A0) == [],
        "S3.36 按下标移除 E8 站指令级恰 1（出队体）、dword 零引用", str(verified_call_sites(pe, 0x6F0B86A0)))
    chk(verified_call_sites(pe, 0x6F0B8A80) == [(0x6F0B8F9D, 0x6F0B8F30), (0x6F0B9597, 0x6F0B9570), (0x6F0B96D2, 0x6F0B96B0)]
        and pe.dword_sites(0x6F0B8A80) == [],
        "S3.37 出队 E8 站指令级恰 3（CSimpleFrame 关停体／离层／摘离 top）、dword 零引用",
        str(verified_call_sites(pe, 0x6F0B8A80)))
    enter = fn(0x6F0B95D0)
    leave = fn(0x6F0B9570)
    chk(len(enter) == 22 and at(enter, 0x6F0B9608, "ret", "8") and at(enter, 0x6F0B95DF, "shl", "edi, cl")
        and at(enter, 0x6F0B95E1, "test", "dword ptr [esi + 0x8c], edi") and at(enter, 0x6F0B95E7, "jne", "0x6f0b9605")
        and at(enter, 0x6F0B95E9, "cmp", "dword ptr [esi + 0x94], 0") and at(enter, 0x6F0B95F2, "push", "dword ptr [ebp + 0xc]")
        and at(enter, 0x6F0B95F5, "push", "ecx") and at(enter, 0x6F0B95F6, "mov", "ecx, dword ptr [esi + 0x68]")
        and at(enter, 0x6F0B95F9, "push", "esi") and at(enter, 0x6F0B95FA, "call", "0x6f0b8580")
        and at(enter, 0x6F0B95FF, "or", "dword ptr [esi + 0x8c], edi"),
        "S3.38 帧进层 FUN_6f0b95d0(frame, layer, priority) 22 条 ret 8：位未置∧已挂 top→登记→置位",
        f"n={len(enter)} sha16={body_sha16(pe, 0x6F0B95D0, 0x6F0B960B)}")
    chk(len(leave) == 22 and at(leave, 0x6F0B95A7, "ret", "4") and at(leave, 0x6F0B957F, "shl", "edi, cl")
        and at(leave, 0x6F0B9581, "test", "dword ptr [esi + 0x8c], edi") and at(leave, 0x6F0B9587, "je", "0x6f0b95a4")
        and at(leave, 0x6F0B9589, "cmp", "dword ptr [esi + 0x94], 0") and at(leave, 0x6F0B9592, "push", "ecx")
        and at(leave, 0x6F0B9593, "mov", "ecx, dword ptr [esi + 0x68]") and at(leave, 0x6F0B9596, "push", "esi")
        and at(leave, 0x6F0B9597, "call", "0x6f0b8a80") and at(leave, 0x6F0B959C, "not", "edi")
        and at(leave, 0x6F0B959E, "and", "dword ptr [esi + 0x8c], edi"),
        "S3.39 帧离层 FUN_6f0b9570(frame, layer) 22 条 ret 4：位已置∧已挂 top→出队→清位",
        f"n={len(leave)} sha16={body_sha16(pe, 0x6F0B9570, 0x6F0B95AA)}")
    chk(verified_call_sites(pe, 0x6F0B8580) == [(0x6F0B95FA, 0x6F0B95D0), (0x6F0BA141, 0x6F0BA100)]
        and pe.dword_sites(0x6F0B8580) == [],
        "S3.40 登记 E8 站指令级恰 2（帧进层／挂 top 槽体）、dword 零引用", str(verified_call_sites(pe, 0x6F0B8580)))
    ent_sites = verified_call_sites(pe, 0x6F0B95D0)
    lev_sites = verified_call_sites(pe, 0x6F0B9570)
    chk(ent_sites == [(0x6F0BB38D, 0x6F0BB2A0), (0x6F0C18B0, 0x6F0C1890), (0x6F37EC52, 0x6F37EAF0), (0x6F380E3F, 0x6F380D60),
                      (0x6F380F19, 0x6F380EC0), (0x6F383D92, 0x6F383D30), (0x6F384D22, 0x6F384770), (0x6F39221D, 0x6F392200)]
        and lev_sites == [(0x6F0C18BC, 0x6F0C1890), (0x6F3917AA, 0x6F391780)]
        and pe.dword_sites(0x6F0B95D0) == [] and pe.dword_sites(0x6F0B9570) == [],
        "S3.41 帧进层 E8 站 8／离层 E8 站 2（指令级）、dword 零引用",
        " ".join(f"{s:#x}@{h:#x}" for s, h in ent_sites + lev_sites))
    att = fn(0x6F0BA100, 0x6F0BA170)
    chk(at(att, 0x6F0BA141, "call", "0x6f0b8580") and at(att, 0x6F0BA13D, "push", "-1") and at(att, 0x6F0BA13F, "push", "ebx")
        and at(att, 0x6F0BA149, "cmp", "ebx, 4") and at(att, 0x6F0BA147, "rol", "edi, 1")
        and at(att, 0x6F0BA164, "mov", "dword ptr [esi + 0x94], 1"),
        "S3.42 挂 top 槽体 FUN_6f0ba100：四层位环逐位以优先级 -1 重登记（站 0x6f0ba141）→挂接旗 [frame+0x94]=1（站 0x6f0ba164）",
        f"n={len(att)} sha16={body_sha16(pe, 0x6F0BA100, 0x6F0BA16E)}")
    chk(pe.rd(0x6F0BA0F0, 16) == bytes.fromhex("c78190000000010000008b01ff6068cc"),
        "S3.43 挂 top 前置 thunk 0x6f0ba0f0＝15 字节（[frame+0x90]=1→尾跳 slot26）＋1 CC（EV8② 记 13 字节＝体长勘误候选）",
        pe.rd(0x6F0BA0F0, 16).hex())
    detach = fn(0x6F0B96B0, 0x6F0B9725)
    chk(len(detach) == 42 and at(detach, 0x6F0B96D2, "call", "0x6f0b8a80") and at(detach, 0x6F0B96E3, "call", "0x6f0b8980")
        and at(detach, 0x6F0B96EC, "call", "dword ptr [eax + 0x30]") and at(detach, 0x6F0B96EF, "mov", "dword ptr [edi + 0x94], 0")
        and at(detach, 0x6F0B9708, "call", "dword ptr [eax + 0x64]") and at(detach, 0x6F0B9714, "mov", "eax, 1"),
        "S3.44 摘离 top 槽体 FUN_6f0b96b0 42 条（两出口各 ret）：四层位环出队→FUN_6f0b8980 摘子对象→slot12→挂接旗清零→子帧 slot25 级联→恒返 1",
        f"n={len(detach)} sha16={body_sha16(pe, 0x6F0B96B0, 0x6F0B9725)}")
    s_att = sorted(pe.dword_sites(0x6F0BA100))
    s_det = sorted(pe.dword_sites(0x6F0B96B0))
    named = sum(1 for v in s_att if pe.rtti_name(v - 0x68))
    chk(len(s_att) == 52 and s_att == [v + 4 for v in s_det]
        and all(pe.sec_of(v) == ".rdata" and pe.u32(v - 0x68 + 0x64) == 0x6F0B96B0 and pe.sec_of(v - 4) == ".rdata" for v in s_att)
        and named == 52 and pe.e8e9_sites(0x6F0B96B0) == [],
        "S3.45 slot25/slot26 成对：52 张 RTTI 具名虚表（EV9 §5 同集）每张 [vt+0x64]=FUN_6f0b96b0∧[vt+0x68]=FUN_6f0ba100；slot25 E8 零站",
        f"att={len(s_att)} det={len(s_det)} named={named}")
    shut = fn(0x6F0B8F30, 0x6F0B9000)
    chk(at(shut, 0x6F0B8F5D, "mov", "dword ptr [esi], 0x6f95c8a4") and at(shut, 0x6F0B8F9D, "call", "0x6f0b8a80")
        and at(shut, 0x6F0B8FAE, "call", "0x6f0b8980") and at(shut, 0x6F0B8FB7, "call", "0x6f0b8b20")
        and at(shut, 0x6F0B8FBC, "mov", "dword ptr [esi + 0x68], 0") and pe.rtti_name(0x6F95C8A4) == ".?AVCSimpleFrame@@",
        "S3.46 CSimpleFrame 关停体 0x6f0b8f30：写表 0x6f95c8a4(.?AVCSimpleFrame@@)→四层位环出队→摘子对象→摘 +0x178 链→[frame+0x68]=0",
        f"sha16={body_sha16(pe, 0x6F0B8F30, 0x6F0B8F30 + 0x60)}")
    lines.append("")

    # ------------------------------------------------------------------
    # §4 FUN_6f0e3970 写入体逐式
    # ------------------------------------------------------------------
    lines.append("## §4 FUN_6f0e3970 写入体逐式（基 A setter：13B thunk→设备槽20→FUN_6f0e71a0 平拷＋脏旗）")
    chk(pe.rd(0x6F0E3970, 13) == bytes.fromhex("518b0d2054bc6f8b01ff5050c3"),
        "S4.1 FUN_6f0e3970 13B thunk＝push ecx／mov ecx,[0x6fbc5420]／mov eax,[ecx]／call [eax+0x50]（设备单例槽 20）／ret",
        pe.rd(0x6F0E3970, 13).hex())
    chk(pe.rd(0x6F0E3940, 13) == bytes.fromhex("518b0d2054bc6f8b01ff504cc3")
        and pe.rd(0x6F0E39E0, 13) == bytes.fromhex("518b0d2054bc6f8b01ff5054c3"),
        "S4.2 同形 thunk：FUN_6f0e3940→槽19（[eax+0x4c]）／FUN_6f0e39e0→槽21（[eax+0x54]）",
        f"{pe.rd(0x6F0E3940, 13).hex()} / {pe.rd(0x6F0E39E0, 13).hex()}")
    chk(pe.rtti_name(0x6F95D960) == ".?AVCGxDeviceOpenGl@@" and pe.u32(0x6F95D960 + 0x4C) == 0x6F0F1100
        and pe.u32(0x6F95D960 + 0x50) == 0x6F0F11B0 and pe.u32(0x6F95D960 + 0x54) == 0x6F0F12C0,
        "S4.3 设备虚表 0x6f95d960（CGxDeviceOpenGl）槽19/20/21＝FUN_6f0f1100/FUN_6f0f11b0/FUN_6f0f12c0（E-0254/E-0304 在档）",
        f"rtti={pe.rtti_name(0x6F95D960)}")
    slot20 = fn(0x6F0F11B0)
    chk(len(slot20) == 10 and [slot20[a][1] for a in (0x6F0F11B4, 0x6F0F11B7, 0x6F0F11B9, 0x6F0F11BE)] == [
        "dword ptr [ebp + 8]", "esi, ecx", "0x6f0e71a0", "dword ptr [esi + 0xbe0], 1"]
        and slot20[0x6F0F11B4][0] == "push" and slot20[0x6F0F11B7][0] == "mov" and slot20[0x6F0F11B9][0] == "call"
        and slot20[0x6F0F11BE][0] == "mov" and slot20[0x6F0F11CA][0].startswith("ret") and slot20[0x6F0F11CA][1] == "4",
        "S4.4 槽20 体 FUN_6f0f11b0 10 条：push 实参／esi=ctx／call FUN_6f0e71a0／[ctx+0xbe0]=1 脏旗／ret 4",
        f"sha16={body_sha16(pe, 0x6F0F11B0, 0x6F0F11CD)}")
    setter = fn(0x6F0E71A0)
    set_loads = [0x6F0E71A6, 0x6F0E71B2, 0x6F0E71BF]
    set_stores = [0x6F0E71AA, 0x6F0E71B7, 0x6F0E71C4]
    srcs = ["eax", "eax + 0x10", "eax + 0x20"]
    chk(len(setter) == 11 and all(at(setter, set_loads[k], "movdqu", f"xmm0, xmmword ptr [{srcs[k]}]")
                                 and at(setter, set_stores[k], "movdqu", f"xmmword ptr [ecx + {0x13C + 0x10 * k:#x}], xmm0")
                                 for k in range(3)) and setter[0x6F0E71CD][0].startswith("ret") and setter[0x6F0E71CD][1] == "4",
        "S4.5 写入核 FUN_6f0e71a0 11 条 ret 4：ctx[0x13c+16k..15k+15]=src[16k..15k+15]（k=0,1,2；3×movdqu 平拷 12 浮、零转置零算术）",
        f"sha16={body_sha16(pe, 0x6F0E71A0, 0x6F0E71D0)}")
    getter = fn(0x6F0E7340)
    get_loads = [0x6F0E7343, 0x6F0E7352, 0x6F0E735F]
    get_stores = [0x6F0E734E, 0x6F0E735A, 0x6F0E7367]
    chk(len(getter) == 11 and all(at(getter, get_loads[k], "movdqu", f"xmm0, xmmword ptr [ecx + {0x13C + 0x10 * k:#x}]")
                                  and at(getter, get_stores[k], "movdqu", f"xmmword ptr [{srcs[k]}], xmm0")
                                  for k in range(3)) and getter[0x6F0E736D][0].startswith("ret") and getter[0x6F0E736D][1] == "4",
        "S4.6 读体对偶 FUN_6f0e7340 11 条 ret 4：out[16k..15k+15]=ctx[0x13c+16k..15k+15]（读设备基 A）",
        f"sha16={body_sha16(pe, 0x6F0E7340, 0x6F0E7370)}")
    chk(pe.rd(0x6F0E3A00, 13) == bytes.fromhex("518b0d2054bc6fe834390000c3")
        and pe.rd(0x6F0E3910, 13) == bytes.fromhex("518b0d2054bc6fe884370000c3"),
        "S4.7 读体 thunk：FUN_6f0e3a00＝push ecx／mov ecx,[设备]／call FUN_6f0e7340／ret；FUN_6f0e3910＝call FUN_6f0e70a0（投影影子读）",
        f"{pe.rd(0x6F0E3A00, 13).hex()} / {pe.rd(0x6F0E3910, 13).hex()}")
    pget = fn(0x6F0E70A0)
    pset = fn(0x6F0E7100)
    psrcs = ["eax", "eax + 0x10", "eax + 0x20", "eax + 0x30"]
    chk(len(pget) == 13 and all(at(pget, [0x6F0E70A3, 0x6F0E70B2, 0x6F0E70BF, 0x6F0E70CC][k], "movdqu", f"xmm0, xmmword ptr [ecx + {0xFC + 0x10 * k:#x}]")
                                and at(pget, [0x6F0E70AE, 0x6F0E70BA, 0x6F0E70C7, 0x6F0E70D4][k], "movdqu", f"xmmword ptr [{psrcs[k]}], xmm0")
                                for k in range(4)) and len(pset) == 13
        and all(at(pset, [0x6F0E7106, 0x6F0E7112, 0x6F0E711F, 0x6F0E712C][k], "movdqu", f"xmm0, xmmword ptr [{psrcs[k]}]")
                and at(pset, [0x6F0E710A, 0x6F0E7117, 0x6F0E7124, 0x6F0E7131][k], "movdqu", f"xmmword ptr [ecx + {0xFC + 0x10 * k:#x}], xmm0")
                for k in range(4)),
        "S4.8 投影影子读/写体：FUN_6f0e70a0 13 条 out←ctx[0xfc..0x13b]（4×movdqu 64B）／FUN_6f0e7100 13 条 ctx[0xfc..0x13b]←src",
        f"sha16={body_sha16(pe, 0x6F0E70A0, 0x6F0E70DD)}/{body_sha16(pe, 0x6F0E7100, 0x6F0E713D)}")
    sites = verified_call_sites(pe, 0x6F0E3970)
    want_sites = [(0x6F0DF00C, 0x6F0DEE80), (0x6F0DF05B, 0x6F0DEE80), (0x6F0DF285, 0x6F0DF070), (0x6F0DF4AA, 0x6F0DF3F0),
                  (0x6F175796, 0x6F175550), (0x6F190154, 0x6F190000), (0x6F190366, 0x6F190210), (0x6F19E0AE, 0x6F19DFF0),
                  (0x6F19E1B9, 0x6F19DFF0), (0x6F37890E, 0x6F378850), (0x6F378980, 0x6F378850), (0x6F39B4DC, 0x6F39A680),
                  (0x6F3A34B0, 0x6F3A3120), (0x6F3A38F0, 0x6F3A3120), (0x6F3A3A06, 0x6F3A3120), (0x6F3A3AAF, 0x6F3A3120),
                  (0x6F3ACDC2, 0x6F3ACCF0), (0x6F3ACFAA, 0x6F3ACCF0), (0x6F87ABC1, 0x6F87A9D0), (0x6F87B0E3, 0x6F87A9D0)]
    chk(sites == want_sites and pe.e8e9_sites(0x6F0E3970) == [s for s, _h in want_sites] and pe.dword_sites(0x6F0E3970) == [],
        "S4.9 基 A 写 thunk FUN_6f0e3970 E8 站指令级恰 20（12 宿主；Draw FUN_6f3a3120 占 4）、dword 零引用",
        " ".join(f"{s:#x}@{h:#x}" for s, h in sites))
    draw_sites = [s for s, h in sites if h == 0x6F3A3120]
    ex28 = [0x6F0DF00C, 0x6F0DF05B, 0x6F0DF285, 0x6F0DF4AA, 0x6F175796, 0x6F190154, 0x6F190366, 0x6F19E0AE, 0x6F19E1B9,
            0x6F37890E, 0x6F378980, 0x6F39B4DC, 0x6F3ACDC2, 0x6F3ACFAA, 0x6F87ABC1, 0x6F87B0E3]
    chk([s for s, _h in sites if _h != 0x6F3A3120] == ex28 and draw_sites == [0x6F3A34B0, 0x6F3A38F0, 0x6F3A3A06, 0x6F3A3AAF],
        "S4.10 E-0295 EX28 十六站＝二十站剔 Draw 四站（E-0295「全库 16 站」漏计 Draw FUN_6f3a3120×4＝xrefs/callers 假阴性实例）",
        f"ex28={len(ex28)} draw={len(draw_sites)}")
    gs = verified_call_sites(pe, 0x6F0E3A00)
    ps = verified_call_sites(pe, 0x6F0E3910)
    chk([s for s, _h in gs] == [0x6F0DEF14, 0x6F0DF473, 0x6F18FDF2, 0x6F19E09E, 0x6F3685D0, 0x6F373A4C, 0x6F3788D5, 0x6F39B3DB,
                               0x6F3A32BA, 0x6F3A331D, 0x6F3ACD67, 0x6F87ABA1, 0x6F87CEF5]
        and [s for s, _h in ps] == [0x6F0DEF0C, 0x6F0DF46B, 0x6F18FDFD, 0x6F3685DB, 0x6F373A54, 0x6F3788E0, 0x6F39B3E6,
                                    0x6F3A32C5, 0x6F3A3328, 0x6F3ACD72, 0x6F87CF00]
        and pe.dword_sites(0x6F0E3A00) == [] and pe.dword_sites(0x6F0E3910) == [],
        "S4.11 读 thunk E8 站指令级：基 A 读 FUN_6f0e3a00 13 站／投影影子读 FUN_6f0e3910 11 站（Draw 各占 2）、dword 零引用",
        " ".join(f"{s:#x}" for s, _h in gs + ps))
    lines.append("")

    # ------------------------------------------------------------------
    # §5 Draw 基矩阵真矩阵源
    # ------------------------------------------------------------------
    lines.append("## §5 Draw 基矩阵真矩阵源（FUN_6f3a3120 头段）")
    draw = fn(0x6F3A3120, 0x6F3A3B50)
    const = struct.unpack("<4f", pe.rd(0x6F95AC20, 16))
    chk(const == (1.0, 0.0, 0.0, 0.0), "S5.1 .rdata 常量 0x6f95ac20=(1.0,0.0,0.0,0.0)", str(const))
    pairs = [(0x6F3A315B, 0x6F3A3168, "[ebp - 0x170]"), (0x6F3A316F, 0x6F3A3176, "[ebp - 0x160]"),
             (0x6F3A317D, 0x6F3A3184, "[ebp - 0x150]"), (0x6F3A318B, 0x6F3A3192, "[ebp - 0x1a0]"),
             (0x6F3A3199, 0x6F3A31A0, "[ebp - 0x190]"), (0x6F3A31A7, 0x6F3A31AE, "[ebp - 0x180]")]
    ok = all(at(draw, a, "movaps", "xmm0, xmmword ptr [0x6f95ac20]") and at(draw, b, "movups", f"xmmword ptr {dst}, xmm0")
             for a, b, dst in pairs)
    xmm0_writes = [(a, m, o) for a, m, o, _sz in decode(pe, 0x6F3A315B, 0x6F3A31B5)
                   if o.startswith("xmm0,") and o != "xmm0, xmmword ptr [0x6f95ac20]"]
    chk(ok and xmm0_writes == [],
        "S5.2 头段六对（movaps xmm0,[0x6f95ac20]→movups [dst],xmm0）＝恒等初值：movups 是存储半、xmm0 在带内仅由该常量装入（零其它写站）",
        " ".join(f"{a:#x}→{b:#x}:{dst}" for a, b, dst in pairs) + f" xmm0_writes={xmm0_writes}")
    chk(not any(m in ("movups", "movaps", "movdqu", "movdqa", "movss") and o.startswith("xmm0,") and "0x6f95ac20" not in o
                and "[ebp" in o for a, m, o, _sz in decode(pe, 0x6F3A315B, 0x6F3A31B5) if m.startswith("mov")),
        "S5.3 [0x6f3a315b,0x6f3a31b5) 内零「从栈装 xmm0」的向量读＝三 movups 非真矩阵装载（EV8④/注记十一 I3 读法翻案）")
    pin(draw, 0x6F3A31B5, "call", "0x6f0d0af0", "S5.4 恒等阵建立 FUN_6f0d0af0(ecx=&[ebp-0x280])（站 0x6f3a31b5）")
    pin(draw, 0x6F3A3228, "lea", "ecx, [ebp - 0x1a0]", "S5.5 lea ecx,[ebp-0x1a0]（站 0x6f3a3228）")
    ecx_writes = [(a, m, o) for a, m, o, _sz in decode(pe, 0x6F3A322D, 0x6F3A32BA)
                  if (o.startswith("ecx,") or m == "pop" and "ecx" in o)]
    chk(ecx_writes == [] and not any(m == "call" for _a, m, _o, _s in decode(pe, 0x6F3A322D, 0x6F3A32BA)),
        "S5.6 (0x6f3a3228,0x6f3a32ba) 零 ecx 写站零 call＝站 0x6f3a3228 的 ecx 直达 0x6f3a32ba", str(ecx_writes))
    pin(draw, 0x6F3A32BA, "call", "0x6f0e3a00", "S5.7 call FUN_6f0e3a00 @0x6f3a32ba＝读设备基 A→[ebp-0x1a0]（真矩阵源；覆写恒等初值）")
    pin(draw, 0x6F3A32BF, "lea", "ecx, [ebp - 0x280]", "S5.8 lea ecx,[ebp-0x280]（站 0x6f3a32bf）")
    pin(draw, 0x6F3A32C5, "call", "0x6f0e3910", "S5.9 call FUN_6f0e3910 @0x6f3a32c5＝读投影影子→[ebp-0x280]（覆写恒等阵）")
    pin(draw, 0x6F3A32FC, "call", "0x6f0a2780", "S5.10 帧相机链门 FUN_6f0a2780(ecx=wf)（站 0x6f3a32fc；E-0295⑥/E-0297 在档）在两次读之后")
    pin(draw, 0x6F3A331D, "call", "0x6f0e3a00", "S5.11 call FUN_6f0e3a00 @0x6f3a331d（链后基 A→[ebp-0x200]）")
    pin(draw, 0x6F3A3328, "call", "0x6f0e3910", "S5.12 call FUN_6f0e3910 @0x6f3a3328（链后投影→[ebp-0x240]）")
    pin(draw, 0x6F3A336A, "call", "0x6f0d2370", "S5.13 地面多边形 FUN_6f0d2370(ecx=[ebp-0x200], edx=[ebp-0x240])（站 0x6f3a336a）")
    pin(draw, 0x6F3A34A5, "call", "0x6f0e3940", "S5.14 恢复①：投影装载 FUN_6f0e3940(ecx=&[ebp-0x280])（站 0x6f3a34a5）")
    pin(draw, 0x6F3A34AA, "lea", "ecx, [ebp - 0x1a0]", "S5.15 lea ecx,[ebp-0x1a0]（站 0x6f3a34aa）")
    pin(draw, 0x6F3A34B0, "call", "0x6f0e3970", "S5.16 恢复②：基 A 装载 FUN_6f0e3970(ecx=&[ebp-0x1a0])（站 0x6f3a34b0）")
    leas = [a for a, m, o, _sz in decode(pe, 0x6F3A3120, 0x6F3A4080) if m == "lea" and o == "ecx, [ebp - 0x1a0]"]
    chk(leas == [0x6F3A3228, 0x6F3A34AA, 0x6F3A3AA9], "S5.17 Draw 内 lea ecx,[ebp-0x1a0] 恰 3 站", " ".join(hex(v) for v in leas))
    pin(draw, 0x6F3A3A00, "lea", "ecx, [ebp - 0x170]", "S5.18 lea ecx,[ebp-0x170]（站 0x6f3a3a00；pass2 逐点状态块）")
    pin(draw, 0x6F3A3A06, "call", "0x6f0e3970", "S5.19 基 A 装载 FUN_6f0e3970(ecx=&[ebp-0x170])（站 0x6f3a3a06；pass2 状态块）")
    pin(draw, 0x6F3A39D5, "lea", "ecx, [ebp - 0x170]", "S5.19b pass2 状态块地址预置（站 0x6f3a39d5，累积调用实参 ecx）")
    pin(draw, 0x6F3A39FB, "call", "0x6f1ab2d0", "S5.19c pass2 累积 FUN_6f1ab2d0(ecx=状态块, 栈参=点)（站 0x6f3a39fb）")
    pin(draw, 0x6F3A3AA9, "lea", "ecx, [ebp - 0x1a0]", "S5.20 lea ecx,[ebp-0x1a0]（站 0x6f3a3aa9）")
    pin(draw, 0x6F3A3AAF, "call", "0x6f0e3970", "S5.21 基 A 装载 FUN_6f0e3970(ecx=&[ebp-0x1a0])（站 0x6f3a3aaf）")
    idx38 = draw.get(0x6F3A38E5)
    lea170 = [a for a, (m, o, _s) in draw.items() if m == "lea" and o == "ecx, [ebp - 0x170]" and 0x6F3A3800 <= a < 0x6F3A38F5]
    chk(idx38 is not None and idx38[0] == "call" and idx38[1] == "0x6f1ab2d0" and at(draw, 0x6F3A38F0, "call", "0x6f0e3970")
        and lea170 == [0x6F3A38BF, 0x6F3A38EA] and all(at(draw, a, "lea", "ecx, [ebp - 0x170]") for a in lea170)
        and [a for a, (m, o, _s) in draw.items() if m == "movdqu" and o.startswith("xmmword ptr [ebp - 0x1")
           and 0x6F3A389E <= a < 0x6F3A38E5] == [0x6F3A38B7, 0x6F3A38CD, 0x6F3A38DD]
        and [a for a, (m, o, _s) in draw.items() if m == "movdqu" and o.startswith("xmmword ptr [ebp - 0x1")
           and 0x6F3A39B4 <= a < 0x6F3A39FB] == [0x6F3A39CD, 0x6F3A39E3, 0x6F3A39F3],
        "S5.22 逐点状态块两遍同形：基矩阵区三行 movdqu→状态块 [ebp-0x170/0x160/0x150]→ecx=&状态块→FUN_6f1ab2d0 累积→以累积后的状态块装基 A（pass1 0x6f3a38e5→38ea→38f0；pass2 0x6f3a39fb→3a00→3a06）",
        f"lea170={[hex(v) for v in lea170]}")
    chk(draw_sites == [0x6F3A34B0, 0x6F3A38F0, 0x6F3A3A06, 0x6F3A3AAF],
        "S5.23 Draw 内基 A 装载四站分类：两站恢复捕获基 A（[ebp-0x1a0]）＋两站逐点状态块（[ebp-0x170]）")
    lines.append("")

    # ------------------------------------------------------------------
    # §6 顶右锚定
    # ------------------------------------------------------------------
    lines.append("## §6 顶右锚定（锚原语／CFramePointRelative 九点解析／父挂接／CGameUI ctor 创建与锚表）")
    anch = fn(0x6F0BD8A0)
    chk(len(anch) == 43 and anch[0x6F0BD912][0].startswith("ret") and anch[0x6F0BD912][1] == "0x18",
        "S6.1 锚原语 FUN_6f0bd8a0 43 条 ret 0x18（6 栈参）", f"n={len(anch)} sha16={body_sha16(pe, 0x6F0BD8A0, 0x6F0BD915)}")
    for a, m, o, lab in [
        (0x6F0BD8AB, "mov", "esi, dword ptr [edi + ebx*4 + 8]", "S6.2 锚原语取旧锚对象 [this+8+id*4]"),
        (0x6F0BD8B7, "call", "dword ptr [eax + 0xc]", "S6.3 锚原语旧对象取相对帧（slot3）"),
        (0x6F0BD8C1, "call", "0x6f0bdd20", "S6.4 锚原语旧对象摘链 FUN_6f0bdd20"),
        (0x6F0BD8C8, "call", "0x6f0ca5b0", "S6.5 锚原语旧对象释放 FUN_6f0ca5b0"),
        (0x6F0BD8D8, "mov", "ecx, dword ptr [ebp + 0xc]", "S6.6 锚原语相对帧实参＝第 2 栈参"),
        (0x6F0BD8D5, "mov", "edx, dword ptr [ebp + 0x10]", "S6.7 锚原语相对锚点 id＝第 3 栈参"),
        (0x6F0BD8EB, "call", "0x6f0ca670", "S6.8 锚原语新建 CFramePointRelative"),
        (0x6F0BD8F6, "mov", "dword ptr [edi + ebx*4 + 8], eax", "S6.9 锚原语存新锚对象 [this+8+id*4]"),
        (0x6F0BD8FA, "call", "0x6f0bd520", "S6.10 锚原语向相对帧登记失效掩码 0xf"),
        (0x6F0BD8FF, "cmp", "dword ptr [ebp + 0x1c], 0", "S6.11 锚原语第 6 栈参＝立即布局旗"),
        (0x6F0BD909, "call", "0x6f0bd630", "S6.12 锚原语旗非零→入布局队列 FUN_6f0bd630(this,0)"),
    ]:
        pin(anch, a, m, o, lab)
    chk(pe.rtti_name(0x6F95D470) == ".?AVCFramePointRelative@@" and pe.cstr(0x6FB7CC9C) == ".?AVCFramePointRelative@@"
        and pe.rtti_name(0x6F95D45C) == ".?AVCFramePointAbsolute@@" and pe.rtti_name(0x6F95D448) == ".?AVCFramePoint@@",
        "S6.13 锚点类：CFramePointRelative vt 0x6f95d470（池名同串）／CFramePointAbsolute vt 0x6f95d45c／基类 CFramePoint vt 0x6f95d448")
    chk([pe.u32(0x6F95D470 + 4 * k) for k in range(4)] == [0x6F0CA580, 0x6F0CA6D0, 0x6F0CA7D0, 0x6F0CA620]
        and pe.u32(0x6F95D470 + 16) == 0x61724643,
        "S6.14 CFramePointRelative 虚表 4 槽＝{dtor 0x6f0ca580, slot1 X 解析 0x6f0ca6d0, slot2 Y 解析 0x6f0ca7d0, slot3 取相对帧 0x6f0ca620}（表尾即串 'CFrame'）",
        " ".join(hex(pe.u32(0x6F95D470 + 4 * k)) for k in range(4)))
    ac = fn(0x6F0CA670)
    chk(len(ac) == 24 and ac[0x6F0CA6B3][0].startswith("ret") and ac[0x6F0CA6B3][1] == "8"
        and at(ac, 0x6F0CA677, "push", "0x6fb7cc9c") and at(ac, 0x6F0CA687, "call", "0x6f04d150")
        and at(ac, 0x6F0CA695, "mov", "dword ptr [eax], 0x6f95d470") and at(ac, 0x6F0CA69B, "mov", "dword ptr [eax + 4], edi")
        and at(ac, 0x6F0CA69E, "mov", "dword ptr [eax + 8], esi") and at(ac, 0x6F0CA6A1, "movss", "dword ptr [eax + 0xc], xmm0")
        and at(ac, 0x6F0CA6AB, "movss", "dword ptr [eax + 0x10], xmm0"),
        "S6.15 锚对象 ctor FUN_6f0ca670 24 条 ret 8：{vt, +4 相对帧, +8 相对锚点 id, +0xc 第 1 偏移, +0x10 第 2 偏移}",
        f"sha16={body_sha16(pe, 0x6F0CA670, 0x6F0CA6B6)}")
    xr_ = fn(0x6F0CA6D0, 0x6F0CA7A0)
    yr_ = fn(0x6F0CA7D0, 0x6F0CA8A0)
    chk(len(xr_) == 67 and len(yr_) == 67,
        "S6.16 X/Y 解析体各 67 条（三臂＋缺省臂，[..,0x6f0ca7a0)/[..,0x6f0ca8a0)）",
        f"sha16={body_sha16(pe, 0x6F0CA6D0, 0x6F0CA7A0)}/{body_sha16(pe, 0x6F0CA7D0, 0x6F0CA8A0)}")
    chk(all(at(xr_, a, m, o) for a, m, o in [
            (0x6F0CA6EC, "call", "eax"), (0x6F0CA6FE, "call", "eax"), (0x6F0CA733, "mov", "eax, dword ptr [esi + 8]"),
            (0x6F0CA736, "cmp", "eax, 8"), (0x6F0CA739, "ja", "0x6f0ca792"),
            (0x6F0CA73B, "movzx", "eax, byte ptr [eax + 0x6f0ca7ac]"), (0x6F0CA742, "jmp", "dword ptr [eax*4 + 0x6f0ca7a0]"),
            (0x6F0CA749, "fld", "dword ptr [esi + 0xc]"), (0x6F0CA74C, "fmul", "dword ptr [ebp + 8]"),
            (0x6F0CA750, "fadd", "dword ptr [ebp - 0xc]"), (0x6F0CA759, "movss", "xmm0, dword ptr [esi + 0xc]"),
            (0x6F0CA75E, "addss", "xmm1, xmm2"), (0x6F0CA768, "mulss", "xmm1, dword ptr [0x6f950d88]"),
            (0x6F0CA782, "fld", "dword ptr [esi + 0xc]"), (0x6F0CA789, "fadd", "dword ptr [ebp - 4]"),
            (0x6F0CA792, "fld", "dword ptr [0x6fbba120]")]),
        "S6.17 X 解析 FUN_6f0ca6d0：相对帧 slot4 取矩形＋slot8 翻转旗→id>8 缺省→字节索引表→三臂（左＝矩形 c1 [ebp-0xc]／中＝(c1+c3)×0.5／右＝c3 [ebp-4]；＋第 1 偏移×尺度）")
    chk(all(at(yr_, a, m, o) for a, m, o in [
            (0x6F0CA833, "mov", "eax, dword ptr [esi + 8]"), (0x6F0CA836, "cmp", "eax, 8"), (0x6F0CA839, "ja", "0x6f0ca892"),
            (0x6F0CA83B, "movzx", "eax, byte ptr [eax + 0x6f0ca8ac]"), (0x6F0CA842, "jmp", "dword ptr [eax*4 + 0x6f0ca8a0]"),
            (0x6F0CA849, "fld", "dword ptr [esi + 0x10]"), (0x6F0CA84C, "fmul", "dword ptr [ebp + 8]"),
            (0x6F0CA850, "fadd", "dword ptr [ebp - 8]"), (0x6F0CA859, "movss", "xmm0, dword ptr [esi + 0x10]"),
            (0x6F0CA85E, "addss", "xmm1, xmm2"), (0x6F0CA868, "mulss", "xmm1, dword ptr [0x6f950d88]"),
            (0x6F0CA882, "fld", "dword ptr [esi + 0x10]"), (0x6F0CA889, "fadd", "dword ptr [ebp - 0x10]"),
            (0x6F0CA892, "fld", "dword ptr [0x6fbba120]")]),
        "S6.18 Y 解析 FUN_6f0ca7d0：同形三臂（上＝矩形 c2 [ebp-8]／中＝(c0+c2)×0.5／下＝c0 [ebp-0x10]；＋第 2 偏移×尺度）")
    xt = list(pe.rd(0x6F0CA7AC, 9))
    yt = list(pe.rd(0x6F0CA8AC, 9))
    chk(xt == [0, 1, 2, 0, 1, 2, 0, 1, 2] and yt == [0, 0, 0, 1, 1, 1, 2, 2, 2]
        and [pe.u32(0x6F0CA7A0 + 4 * k) for k in range(3)] == [0x6F0CA749, 0x6F0CA759, 0x6F0CA782]
        and [pe.u32(0x6F0CA8A0 + 4 * k) for k in range(3)] == [0x6F0CA849, 0x6F0CA859, 0x6F0CA882]
        and pe.f32(0x6F950D88) == 0.5,
        "S6.19 字节索引表 0x6f0ca7ac（X 列）=012012012／0x6f0ca8ac（Y 行）=000111222；跳表三臂各 3 项；中臂系数 0.5",
        f"x={xt} y={yt}")
    cols = ["左", "中", "右"]
    rows_ = ["上", "中", "下"]
    names9 = [rows_[yt[i]] + cols[xt[i]] for i in range(9)]
    lines.append("  [锚点 id 九点表（由字节索引表派生）] " + " ".join(f"{i}={names9[i]}" for i in range(9)))
    chk(names9[0] == "上左" and names9[1] == "上中" and names9[2] == "上右" and names9[4] == "中中" and names9[8] == "下右",
        "S6.20 锚点 id 语义（索引表派生）：0=上左 1=上中 2=上右 3=中左 4=中中 5=中右 6=下左 7=下中 8=下右", " ".join(names9))
    chk(at(xr_, 0x6F0CA709, "xorps", "xmm1, xmmword ptr [0x6f95a590]") and at(xr_, 0x6F0CA71D, "movss", "dword ptr [ebp - 0xc], xmm2")
        and at(xr_, 0x6F0CA722, "movss", "dword ptr [ebp - 4], xmm1")
        and at(yr_, 0x6F0CA809, "xorps", "xmm1, xmmword ptr [0x6f95a590]") and at(yr_, 0x6F0CA81D, "movss", "dword ptr [ebp - 0x10], xmm2")
        and at(yr_, 0x6F0CA822, "movss", "dword ptr [ebp - 8], xmm1") and pe.u32(0x6F95A590) == 0x80000000,
        "S6.21 翻转旗非零支：符号掩码 0x6f95a590 归一（X：(c1,c3)→(0,c3−c1)；Y：(c0,c2)→(0,c2−c0)）")
    par = fn(0x6F0BD750)
    chk(len(par) == 34 and par[0x6F0BD7BA][0].startswith("ret") and par[0x6F0BD7BA][1] == "8"
        and all(at(par, a, m, o) for a, m, o in [
            (0x6F0BD757, "call", "0x6f0bcca0"), (0x6F0BD762, "xor", "edx, edx"), (0x6F0BD775, "call", "0x6f0ca670"),
            (0x6F0BD77D, "mov", "dword ptr [edi + 8], eax"), (0x6F0BD780, "mov", "edx, 8"), (0x6F0BD796, "call", "0x6f0ca670"),
            (0x6F0BD7A0, "mov", "dword ptr [edi + 0x28], eax"), (0x6F0BD7A3, "call", "0x6f0bd520"),
            (0x6F0BD7A8, "cmp", "dword ptr [ebp + 0xc], 0"), (0x6F0BD7B2, "call", "0x6f0bd630")]),
        "S6.22 父挂接原语 FUN_6f0bd750(this, parent, flag) 34 条 ret 8：清旧锚→锚0(上左)↔parent 锚0 偏移 0＋锚8(下右)↔parent 锚8 偏移 0→登记→旗非零入布局队列＝填满父帧",
        f"sha16={body_sha16(pe, 0x6F0BD750, 0x6F0BD7BD)}")
    lay = fn(0x6F0BD630)
    chk(len(lay) == 44 and lay[0x6F0BD6A2][0].startswith("ret") and lay[0x6F0BD6A2][1] == "4"
        and at(lay, 0x6F0BD649, "mov", "edx, dword ptr [0x6fb66418]") and at(lay, 0x6F0BD653, "mov", "edx, 0x6fb6641c")
        and at(lay, 0x6F0BD688, "mov", "ecx, dword ptr [0x6fb6641c]") and at(lay, 0x6F0BD69A, "mov", "dword ptr [0x6fb6641c], edx"),
        "S6.23 布防入队 FUN_6f0bd630 44 条：帧挂入全局布局待处理链（头 0x6fb6641c；节点偏移 [0x6fb66418]）",
        f"sha16={body_sha16(pe, 0x6F0BD630, 0x6F0BD6A5)}")
    flush = fn(0x6F0BD6B0)
    chk(at(flush, 0x6F0BD6B0, "mov", "ecx, dword ptr [0x6fb66420]") and at(flush, 0x6F0BD6B8, "jle", "0x6f0bd6c1")
        and at(flush, 0x6F0BD6BA, "call", "0x6f0bd280") and at(flush, 0x6F0BD6BF, "jmp", "0x6f0bd6b0"),
        "S6.24 布局冲刷 FUN_6f0bd6b0：[0x6fb66420]>0 环→逐帧 FUN_6f0bd280")
    walk = fn(0x6F0BD280)
    chk(len(walk) == 58 and at(walk, 0x6F0BD2F4, "cmp", "esi, 9") and at(walk, 0x6F0BD2D8, "call", "dword ptr [eax + 0xc]")
        and at(walk, 0x6F0BD2E7, "call", "0x6f0bd280") and at(walk, 0x6F0BD300, "jmp", "dword ptr [eax + 4]"),
        "S6.25 逐帧布局 FUN_6f0bd280 58 条：出链→九锚位环先布局各相对帧（递归）→尾跳帧 vt slot1",
        f"n={len(walk)} sha16={body_sha16(pe, 0x6F0BD280, 0x6F0BD309)}")
    cbn = fn(0x6F090A60)
    chk(len(cbn) == 18 and cbn[0x6F090A8C][0].startswith("ret") and cbn[0x6F090A8C][1] == "4"
        and at(cbn, 0x6F090A65, "mov", "ecx, 0x6fbb9cfc") and at(cbn, 0x6F090A6C, "call", "0x6f06aef0")
        and at(cbn, 0x6F090A75, "test", "dword ptr [eax + 0x48], 0x8000000") and at(cbn, 0x6F090A7E, "push", "dword ptr [ebp + 8]")
        and at(cbn, 0x6F090A81, "mov", "edx, esi") and at(cbn, 0x6F090A85, "call", "0x6f0907f0"),
        "S6.26 以名建帧 FUN_6f090a60(name, parent, flag) 18 条：定义表 0x6fbb9cfc 查名→旗 0x8000000 门→FUN_6f0907f0(定义, parent, flag)（父＝第 2 实参透传）",
        f"sha16={body_sha16(pe, 0x6F090A60, 0x6F090A8F)}")
    # CGameUI ctor
    ctor_rows = decode(pe, 0x6F349FA0, 0x6F34B4A0)
    cg = {r[0]: (r[1], r[2], r[3]) for r in ctor_rows}
    chk(pe.cstr(0x6F98C4F8) == "CGameUI.cpp" and pe.cstr(0x6F98C594) == "SimpleConsole" and pe.cstr(0x6F98B658) == "ResourceBarFrame"
        and pe.cstr(0x6F98B644) == "UpperButtonBarFrame" and pe.cstr(0x6F98B618) == "CinematicPanel"
        and pe.cstr(0x6F98C5A4) == "WorldFrameMessage" and pe.cstr(0x6F98C5C4) == "WorldFrameTopMessage"
        and pe.cstr(0x6F98C5DC) == "WorldFrameUnitMessage" and pe.cstr(0x6F98C5F4) == "WorldFrameChatMessage"
        and pe.cstr(0x6F98C5B8) == "MessageFont",
        "S6.27 CGameUI ctor 串钉：源文件 'CGameUI.cpp'／帧名 'SimpleConsole'/'ResourceBarFrame'/'UpperButtonBarFrame'/'CinematicPanel'／字体键四 WorldFrame*Message＋'MessageFont'")
    for a, m, o, lab in [
        (0x6F34A86F, "mov", "ecx, 0x6f98c594", "S6.28 SimpleConsole 以名建帧：名实参（站 0x6f34a86f）"),
        (0x6F34A874, "call", "0x6f324ad0", "S6.29 SimpleConsole 名实参经 FUN_6f324ad0 解析（返回值作建帧名；EV6§F 在档：皮肤查询壳 FUN_6f326230 的调用方之一）"),
        (0x6F34A879, "xor", "edx, edx", "S6.30 SimpleConsole 建帧父实参=0"),
        (0x6F34A87D, "call", "0x6f090a60", "S6.31 SimpleConsole 建帧 FUN_6f090a60(name, 0, 0)"),
        (0x6F34A884, "mov", "dword ptr [edi + 0x428], esi", "S6.32 SimpleConsole 存 [CGameUI+0x428]"),
        (0x6F34A8DE, "mov", "ecx, dword ptr [edi + 0x428]", "S6.33 SimpleConsole 父挂接接收者"),
        (0x6F34A8E4, "lea", "esi, [edi + 0xb4]", "S6.34 esi=CGameUI 自身 CFrame 基（+0xb4）"),
        (0x6F34A8ED, "call", "0x6f0bd750", "S6.35 SimpleConsole 父挂接 FUN_6f0bd750(SimpleConsole, CGameUI+0xb4, 1)＝填满 CGameUI 帧"),
        (0x6F34AC48, "mov", "edx, dword ptr [edi + 0x428]", "S6.36 ResourceBarFrame 建帧父实参=[CGameUI+0x428]（SimpleConsole）"),
        (0x6F34AC4E, "mov", "ecx, 0x6f98b658", "S6.37 ResourceBarFrame 名实参（站 0x6f34ac4e）"),
        (0x6F34AC5F, "call", "0x6f090a60", "S6.38 ResourceBarFrame 建帧 FUN_6f090a60('ResourceBarFrame', SimpleConsole, 0)"),
        (0x6F34AC69, "mov", "dword ptr [edi + 0x3cc], eax", "S6.39 ResourceBarFrame 存 [CGameUI+0x3cc]"),
        (0x6F34AC64, "push", "1", "S6.40 ResourceBarFrame 锚第 6 参＝1（立即布局）"),
        (0x6F34AC6F, "mov", "ecx, eax", "S6.41 ResourceBarFrame 锚接收者＝新建帧"),
        (0x6F34AC71, "mov", "dword ptr [esp + 4], 0", "S6.42 ResourceBarFrame 锚第 5 参 y=0.0"),
        (0x6F34AC79, "mov", "dword ptr [esp], 0", "S6.43 ResourceBarFrame 锚第 4 参 x=0.0"),
        (0x6F34AC80, "push", "2", "S6.44 ResourceBarFrame 锚第 3 参 相对锚点=2"),
        (0x6F34AC82, "push", "esi", "S6.45 ResourceBarFrame 锚第 2 参 相对帧=CGameUI+0xb4"),
        (0x6F34AC83, "push", "2", "S6.46 ResourceBarFrame 锚第 1 参 自身锚点=2"),
        (0x6F34AC85, "call", "0x6f0bd8a0", "S6.47 ResourceBarFrame 锚原语调用（站 0x6f34ac85）＝锚点2(上右)↔CGameUI 帧锚点2(上右) 偏移(0,0)"),
        (0x6F34AC90, "mov", "ecx, 0x6f98b644", "S6.48 UpperButtonBarFrame 名实参"),
        (0x6F34ACA1, "mov", "dword ptr [edi + 0x3d0], eax", "S6.49 UpperButtonBarFrame 存 [CGameUI+0x3d0]"),
        (0x6F34B3A5, "mov", "ecx, 0x6f98b618", "S6.50 CinematicPanel 名实参"),
        (0x6F34B3AA, "call", "0x6f0909c0", "S6.51 CinematicPanel 建帧 FUN_6f0909c0(name, CGameUI, 0, 0, 0)"),
        (0x6F34B3B4, "mov", "dword ptr [edi + 0x400], eax", "S6.52 CinematicPanel 存 [CGameUI+0x400]"),
    ]:
        pin(cg, a, m, o, lab)
    esi_defs = [a for a, m, o, _sz in decode(pe, 0x6F34A8EA, 0x6F34AC82) if o.startswith("esi,")]
    chk(esi_defs == [] and cg[0x6F34A8E4][0] == "lea" and cg[0x6F34A8E4][1] == "esi, [edi + 0xb4]",
        "S6.53 (0x6f34a8e4,0x6f34ac82) 零 esi 写站＝ResourceBarFrame 锚相对帧确为 CGameUI+0xb4", str(esi_defs))
    bar_sites = [s for s, h in verified_call_sites(pe, 0x6F0BD8A0) if 0x6F348000 <= s < 0x6F349FA0]
    chk(bar_sites == [], "S6.54 栏体本体带 [0x6f348000,0x6f349fa0) 锚原语零站（EV7⑥ 负结论复验＝带界只含栏体自身代码）")
    all_sites = verified_call_sites(pe, 0x6F0BD8A0)
    cg_anchor_sites = [s for s, h in all_sites if h == 0x6F349FA0]
    cg_parent_sites = [s for s, h in verified_call_sites(pe, 0x6F0BD750) if h == 0x6F349FA0]
    chk(len(all_sites) == 347 and cg_anchor_sites == [
            0x6F34A762, 0x6F34A78C, 0x6F34AA63, 0x6F34AAA0, 0x6F34ABA0, 0x6F34AC85, 0x6F34ACBD, 0x6F34AD22, 0x6F34AD87,
            0x6F34AE49, 0x6F34AE8C, 0x6F34AFF5, 0x6F34B101, 0x6F34B200, 0x6F34B2EE, 0x6F34B317, 0x6F34B340, 0x6F34B369,
            0x6F34B3D4] and cg_parent_sites == [0x6F34A7BC, 0x6F34A866, 0x6F34A8ED, 0x6F34A938, 0x6F34A968],
        "S6.55 锚原语全镜像 347 站指令级全验证（EV7⑥ 计数复钉）；CGameUI ctor 占 19 锚站＋5 父挂接站",
        f"anchor@ctor={len(cg_anchor_sites)} parent@ctor={len(cg_parent_sites)}")
    # 锚表提取：自 call 站回溯 6 栈参＋接收者 ecx 的线性末定义
    def last_def(i: int, reg: str, span: int = 0x4000) -> str:
        """自指令 i 向前找 reg 作为首操作数（目的）的最近一条指令（线性末定义）；span 限回溯字节窗。"""
        for j in range(i - 1, -1, -1):
            a, m, o, _sz = ctor_rows[j]
            if ctor_rows[i][0] - a > span:
                break
            if o.startswith(reg + ", "):
                return f"{m} {o}"
        return f"<{reg}?>"

    def anchor_row(site: int) -> list:
        i = max(k for k, r in enumerate(ctor_rows) if r[0] == site)
        slots: dict[int, object] = {}
        depth = 0
        for j in range(i - 1, -1, -1):
            a, m, o, _sz = ctor_rows[j]
            if site - a > 0x60:
                break
            if m == "sub" and o.startswith("esp, "):
                depth += int(o.split(", ")[1], 0) // 4
            elif m == "push":
                if o.startswith("dword ptr ["):
                    slots[depth] = "mem:" + o
                elif re.fullmatch(r"-?0x[0-9a-f]+|-?\d+", o):
                    slots[depth] = int(o, 0)
                else:
                    slots[depth] = f"{o}<={last_def(j, o)}"
                depth += 1
            elif m in ("mov", "movss") and o.startswith("dword ptr [esp"):
                off = 0 if o.startswith("dword ptr [esp], ") else 4
                val = o.split(", ", 1)[1]
                slots[depth + off // 4] = int(val, 0) if m == "mov" else f"xmm0<={last_def(j, 'xmm0', 0x40)}"
            if all(k in slots for k in range(6)):
                break
        return [last_def(i, "ecx")] + [slots[k] for k in range(6)]

    XMM0 = "xmm0<=movss xmm0, dword ptr [0x6fb6990c]"
    ESI = "esi<=lea esi, [edi + 0xb4]"
    XECX = "ecx<=xor ecx, ecx"
    XEAX = "eax<=xor eax, eax"
    M428 = "mem:dword ptr [edi + 0x428]"
    ANCHOR_TABLE = [
        (0x6F34A762, "add ecx, 0xb4", [6, ESI, 6, 0, 0x3E051EB8, 1]),
        (0x6F34A78C, "add ecx, 0xb4", [2, ESI, 2, 0, 0xBCA3D70A, 1]),
        (0x6F34AA63, "lea ecx, [eax + 0xb4]", [6, XECX, 6, 0x3C19999A, 0x3BE147AE, 1]),
        (0x6F34AAA0, "add ecx, 0xb4", [2, XEAX, 6, 0x3E1851EC, 0x3E147AE1, 1]),
        (0x6F34ABA0, "mov ecx, dword ptr [edi + 0x3d8]", [8, M428, 8, 0xBBF1A9FC, 0x3B03126F, 1]),
        (0x6F34AC85, "mov ecx, eax", [2, ESI, 2, 0, 0, 1]),
        (0x6F34ACBD, "mov ecx, eax", [0, ESI, 0, 0, 0, 1]),
        (0x6F34AD22, "mov ecx, eax", [0, ESI, 0, 0x3B75C28F, 0xBCD70A3D, 1]),
        (0x6F34AD87, "mov ecx, eax", [6, ESI, 6, 0x3B75C28F, 0x3E2E147B, 1]),
        (0x6F34AE49, "add ecx, 0xb4", [3, XEAX, 6, 0x3E4CCCCD, XMM0, 1]),
        (0x6F34AE8C, "add ecx, 0xb4", [5, XEAX, 8, 0xBE4CCCCD, XMM0, 1]),
        (0x6F34AFF5, "mov ecx, dword ptr [edi + 0x3e4]", [7, M428, 7, 0, 0x3E3851EC, 1]),
        (0x6F34B101, "mov ecx, dword ptr [edi + 0x3f0]", [1, M428, 1, 0, 0xBCD4FDF4, 1]),
        (0x6F34B200, "mov ecx, dword ptr [edi + 0x3e8]", [7, "mem:dword ptr [edi + 0x3e4]", 1, 0xBDC8F5C3, 0x3A03126F, 1]),
        (0x6F34B2EE, "mov ecx, dword ptr [edi + 0x3ec]", [1, ESI, 1, 0, 0, 1]),
        (0x6F34B317, "mov ecx, dword ptr [edi + 0x3ec]", [7, M428, 7, 0, 0x3E4CCCCD, 1]),
        (0x6F34B340, "mov ecx, dword ptr [edi + 0x3ec]", [3, M428, 3, 0x3BCCCCCD, 0, 1]),
        (0x6F34B369, "mov ecx, dword ptr [edi + 0x3ec]", [5, M428, 5, 0xBCA3D70A, 0, 1]),
        (0x6F34B3D4, "lea ecx, [eax + 0xb4]", [7, ESI, 7, 0, 0, 1]),
    ]
    got_rows = [anchor_row(s) for s, _r, _a in ANCHOR_TABLE]
    want_rows = [[r] + list(a) for _s, r, a in ANCHOR_TABLE]
    chk(got_rows == want_rows,
        "S6.56 CGameUI ctor 锚表 19 站：接收者 ecx 线性末定义＋六栈参（锚点 id／相对帧／相对锚点／x／y／立即布局旗）逐站提取全等",
        f"mismatch={[k for k in range(19) if got_rows[k] != want_rows[k]]}")

    def pt(v: object) -> str:
        return names9[v] if isinstance(v, int) and 0 <= v <= 8 else str(v)

    lines.append("  [CGameUI ctor 顶层帧锚表（接收者 | 自身锚点 | 相对帧 | 相对锚点 | x | y | 旗）]")
    for (site, recv, args), got in zip(ANCHOR_TABLE, got_rows):
        fx = bits_f32(args[3]) if isinstance(args[3], int) else args[3]
        fy = bits_f32(args[4]) if isinstance(args[4], int) else args[4]
        lines.append(f"  - {site:#x}: {recv} | 锚{args[0]}({pt(args[0])}) | {args[1]} | 锚{args[2]}({pt(args[2])}) | x={fx} y={fy} | 旗{args[5]}")
    rb = got_rows[5]
    chk(rb == ["mov ecx, eax", 2, ESI, 2, 0, 0, 1] and names9[2] == "上右",
        "S6.57 ResourceBarFrame 锚行＝锚点2(上右)↔CGameUI 自身帧(+0xb4) 锚点2(上右) 偏移(0,0) 立即布局（「顶中居中」假设证否：屏上锚为右上角钉定，由父域 ctor 代码施加）",
        "锚点2=上右；EV7⑥/EV8⑤「顶中居中」机制面沿留就此闭合")
    lines.append("")

    # ------------------------------------------------------------------
    # §7 255B 查表无字符串证据复核
    # ------------------------------------------------------------------
    lines.append("## §7 255B 查表（0x6f366850..0x6f36694e）无字符串证据复核")
    tbl = pe.rd(0x6F366850, 255)
    hist = dict(sorted(Counter(tbl).items()))
    chk(hist == {0: 1, 1: 2, 2: 1, 3: 251} and tbl[254] == 2 and pe.rd(0x6F36694F, 1) == b"\xcc"
        and pe.rd(0x6F366950, 3) == b"\x55\x8b\xec",
        "S7.1 查表 255B 直方图 {0:1,1:2,2:1,3:251}；末字节 0x02@0x6f36694e→1 字节 CC 填充→下一函数序言 55 8b ec@0x6f366950",
        f"hist={hist}")
    s850 = pe.dword_sites(0x6F366850)
    s840 = pe.dword_sites(0x6F366840)
    reloc = pe.reloc_operand_sites()
    chk(s850 == [0x6F366435] and s840 == [0x6F36643C] and 0x6F366435 in reloc and 0x6F36643C in reloc,
        "S7.2 全镜像 dword 引用各恰 1＝体内两指令操作数（0x6f366435/0x6f36643c）；.reloc HIGHLOW 槽亦仅此两址（他处零引用）",
        f"850={[hex(v) for v in s850]} 840={[hex(v) for v in s840]}")
    owner = fn(0x6F3655D0, 0x6F36683F)
    chk(len(owner) == 1191 and owner[0x6F36683A][0].startswith("ret") and owner[0x6F36683A][1] == "0x14"
        and at(owner, 0x6F366432, "movzx", "eax, byte ptr [eax + 0x6f366850]")
        and at(owner, 0x6F366439, "jmp", "dword ptr [eax*4 + 0x6f366840]"),
        "S7.3 宿主 FUN_6f3655d0 真体 1191 条 ret 0x14（[0x6f3655d0,0x6f36683f)；EV7⑦ 复钉）；查表两读站即 S7.2 两址",
        f"sha16={body_sha16(pe, 0x6F3655D0, 0x6F36683F)}")
    jt = [pe.u32(0x6F366840 + 4 * k) for k in range(4)]
    chk(jt == [0x6F366494, 0x6F366440, 0x6F3664E5, 0x6F36656E] and all(0x6F3655D0 <= v < 0x6F36683A for v in jt),
        "S7.4 跳表 0x6f366840 四项目标全落真体内", " ".join(hex(v) for v in jt))
    abs_addrs: dict[int, list[int]] = {}
    for a, m, o, _sz in decode(pe, 0x6F3655D0, 0x6F36683F):
        for mm in re.finditer(r"0x6f[0-9a-f]{6}", o):
            abs_addrs.setdefault(int(mm.group(0), 16), []).append(a)
    data_refs = sorted(v for v in abs_addrs if v >= 0x6F94E000)
    str_refs = []
    unmapped = 0
    for v in data_refs:
        try:
            d = pe.rd(v, 80)
        except ValueError:
            unmapped += 1
            continue
        run = 0
        for c in d:
            if 32 <= c < 127:
                run += 1
            else:
                break
        if run >= 4:
            str_refs.append((v, d[:run].decode("latin-1")))
    n_rdata = sum(1 for v in data_refs if pe.sec_of(v) == ".rdata")
    n_data = sum(1 for v in data_refs if pe.sec_of(v) == ".data")
    chk(not str_refs and len(abs_addrs) == 155 and len(data_refs) == 29 and n_rdata == 6 and n_data == 1 and unmapped == 22,
        "S7.5 真体内 155 个绝对地址中数据区 29 个（.rdata 浮点/虚表 6＋cookie 1＋.data 未初始化区 22）零可打印串（>=4 连续可打印字节）＝函数自身与其查表均无字符串证据",
        f"abs={len(abs_addrs)} data_refs={len(data_refs)} rdata={n_rdata} data={n_data} unmapped={unmapped} str_refs={str_refs}")
    chk(pe.e8e9_sites(0x6F3655D0) == [0x6F366A3D] and pe.dword_sites(0x6F3655D0) == [],
        "S7.6 宿主 E8 站指令级恰 1（0x6f366a3d，EV7⑦ 同）、dword 零引用")
    lines.append("")

    # ------------------------------------------------------------------
    # §8 在库绑定
    # ------------------------------------------------------------------
    lines.append("## §8 在库绑定（查库命中即引；本节只核既有登记与本探针读数一致）")
    p295 = os.path.join(ROOT, "evidence", "summaries", "e0295r-updomain.txt")
    t295 = open(p295, "rb").read().decode("utf-8").replace("\r", "")
    m295 = re.search(r"FUN_6f0e3970\(基 A 包装\) ×16：((?:0x[0-9a-f]{8} ?)+)", t295)
    lib16 = [int(v, 16) for v in m295.group(1).split()] if m295 else []
    chk(lib16 == ex28,
        "S8.1 E-0295r-updomain.txt EX28「FUN_6f0e3970 ×16」清单＝S4.10 的非 Draw 十六站（在库 16 站⊂本窗 20 站）",
        f"n={len(lib16)}")
    p170 = os.path.join(ROOT, "evidence", "summaries", "e0170-timer-closeout.txt")
    t170 = open(p170, "rb").read().decode("utf-8").replace("\r", "")
    keys170 = dict((0x6F059000 + int(a, 16), int(k, 16)) for a, k in re.findall(r"0x6f059([0-9a-f]{3})→0x([0-9a-f]{8})", t170))
    lib_inst = {e: (k, s) for e, (k, s) in inst.items()}
    chk(len(keys170) == 13 and all(lib_inst[e][0] == k for e, k in keys170.items()),
        "S8.2 E-0170-timer-closeout.txt 十三安装器键域＝S2.23 安装器键列 13/13（调度 id 列为本窗新增）",
        " ".join(f"{e:#x}→{k:#x}" for e, k in sorted(keys170.items())))
    raw_d = os.path.join(ROOT, "evidence", "raw", "out-20261117140118-e0268-d-matrix-slots-04jr.json")
    pseudo_d = ""
    try:
        d = json.load(open(raw_d, "rb"))
        for r in d.get("results", []):
            for c in (r.get("result") or {}).get("content") or []:
                pseudo_d += c.get("text", "") or ""
    except (OSError, ValueError):
        pseudo_d = ""
    try:
        items = json.loads(pseudo_d)
        pseudo_d = "\n".join(str(it.get("pseudocode", "")) for it in items if isinstance(it, dict))
    except ValueError:
        pseudo_d = pseudo_d.replace("\\r\\n", "\n")
    chk("FUN_6f0e71a0(param_1)" in pseudo_d and "(in_ECX + 0xbe0) = 1" in pseudo_d and "0x6f0f11b0" in pseudo_d,
        "S8.3 E-0268 raw（e0268-d matrix-slots）在档伪码：FUN_6f0f11b0＝FUN_6f0e71a0(param_1)＋*(in_ECX+0xbe0)=1（与 S4.4 字节钉同指）")
    raw_m = os.path.join(ROOT, "evidence", "raw", "out-20261117142137-e0268-m-master-pass-b2oz.json")
    txt_m = ""
    try:
        d = json.load(open(raw_m, "rb"))
        for r in d.get("results", []):
            res = r.get("result") or {}
            for c in res.get("content") or []:
                txt_m += c.get("text", "") or ""
            sc = res.get("structuredContent") or {}
            if sc:
                txt_m += "\n" + json.dumps(sc.get("normalized_result"), ensure_ascii=False)
    except (OSError, ValueError):
        txt_m = ""
    chk("*DAT_6fbc5420 + 0x50" in txt_m,
        "S8.4 E-0268 raw（e0268-m master-pass）在档：FUN_6f0e3970 伪码＝(**(code**)(*DAT_6fbc5420 + 0x50))()（槽 20；与 S4.1 字节钉同指）")
    callers_ok = False
    callers_txt = "<none>"
    try:
        d = json.load(open(raw_m, "rb"))
        for r in d.get("results", []):
            call = r.get("call") or {}
            if call.get("tool") == "procedure_callers" and (call.get("args") or {}).get("procedure") == "0x6f0e3970":
                nr = ((r.get("result") or {}).get("structuredContent") or {}).get("normalized_result") or []
                callers_txt = " ".join(str(v) for v in nr)
                callers_ok = len(nr) == 11 and "0x6f3a3120" not in callers_txt and "0x6f87a9d0" in callers_txt
    except (OSError, ValueError):
        callers_ok = False
    chk(callers_ok,
        "S8.5 E-0268-m 在档 procedure_callers(FUN_6f0e3970) 11 宿主不含 FUN_6f3a3120（Draw）＝S4.10 漏计的假阴性通道在档实证",
        callers_txt)
    p_ev9 = os.path.join(ROOT, "evidence", "summaries", "e0333j-hud-ev9-static.txt")
    t_ev9 = open(p_ev9, "rb").read().decode("utf-8").replace("\r", "")
    chk("S4.3 lea ecx,[ebp-0x1a0] 站 0x6f3a3228 :: next=0x6f3a322e:movss xmm1" in t_ev9
        and "S4.4 lea ecx,[ebp-0x1a0] 站 0x6f3a34aa :: next=0x6f3a34b0:call 0x6f0e3970" in t_ev9,
        "S8.6 EV9 摘要 S4.3/S4.4 原文：站 0x6f3a3228 只记「邻 movss」（未追 ecx 流向）——本窗 S5.5–S5.7 补定向；EV9 摘要原文零触碰")
    lines.append("")
    lines.append(f"SUMMARY: passed={passed} failed={failed}")
    return "\n".join(lines) + "\n", passed, failed


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    text, passed, failed = run_probe()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"HUD-EV10 static probe: passed={passed} failed={failed} bytes={len(text.encode('utf-8'))} sha256={sha}")
    if failed:
        for l in text.splitlines():
            if l.startswith("[FAIL]"):
                print(l)
        return 1
    if args.write:
        with open(OUT_PATH, "wb") as f:
            f.write(text.encode("utf-8"))
        print(f"wrote {OUT_PATH}")
    if args.check:
        cur = open(OUT_PATH, "rb").read().decode("utf-8")
        if cur != text:
            print("CHECK MISMATCH")
            return 2
        print("CHECK MATCH")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
