#!/usr/bin/env python3
"""E-0331 增补取证探针（零桥 PE32+Capstone 真字节）：Q1–Q8 全量逐句与机械实参还原。

覆盖：
- Q1: FUN_6f0bd960（CLayoutFrame::SetWidth +0x58）与 FUN_6f0bd7c0（SetHeight +0x5c）体级定谳
- Q2: CMapInfoPane::Layout（0x6f2b3f50）逐句转录、五门显隐、全部 FUN_6f0bd960 / FUN_6f2de920 /
      FUN_6f0bcb50 / FUN_6f0bd8a0 调用点机械实参还原与 MinimapImage 双支核验
- Q3: FUN_6f2de920（标签链放置体）逐句转录、三分支 FUN_6f0bd8a0 机械实参表与 FUN_6f0bd8a0 参数序互证
- Q4: [+0x184] 写方全扫（12 个 MapInfoPane 屏 + CMapInfoPane 方法体 + 0x6f280000..0x6f310000 写站
      与独立 setter FUN_6f2e7270 零引用核验），判定屏 5/8/9/11 默认走 !=0 纵排支
- Q5: FUN_6f0bd750 两布局帧调用形体级语义（+0x6f0bcca0/+0x6f0ca670/+0x6f0bd520/+0x6f0bd630）
- Q6: FUN_6f2b4730 归属 CAdvancedOptionsPane，CAdvancedOptionsDisplay（0x6f97cb30）slot55（0x6f2b70a0）
      7 值帧表与文本填充体 SetFlags（0x6f2e7510，闭未决②）+ Clear（0x6f2b1520）+ MPQ FDF 核验
- Q7: 屏 11 CGameChatroom::slot55（0x6f2bcd60）三子屏实名装配表与四屏（5/8/9/11）MapInfoPane 初始化对比
- Q8: 屏 8 CLocalMultiplayerJoin case 4（0x6f2dbd00）+ 清空体（0x6f2b15c0）+ 速度体（0x6f2e6350）+
      statString 解码（0x6f283400/0x6f842750）+ 地图后缀校验（0x6f702cd0）逐句与机械实参表
- Q9: CMapInfoPane::LoadMapInfo（0x6f2b35b0）两处读 [+0x180]（MapDesc 多行截断最大高）及
      MaxPlayersIcon/MapNameValue/AuthIcon 顶行居中定位（0x6f2b3ddb FUN_6f0bd8a0）逐句与机械实参表
- Q10: statString 编解码（0x6f83ff40 / 0x6f842750 / 0x6f841bf0）确认 byte0=u8 speed 与 bytes1..4=u32 adv_flags
       独立读/写（无位剥离）及 GameInfoBlock +0xb4=game_type_flags；FUN_6f291ca0 / SelectRow / 事件6通知
- Q11: FUN_6f2a2540 截断省略体逐句（实参序/剥色测宽/UTF-8 退位环至多3码点/"..." 拼接 Ordinal_503/cap 钳制）

运行：
  python -I evidence/parsers/probe_e0331b_mapinfo_layout_stmts.py
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
INSTALL_ROOT = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(INSTALL_ROOT, "Game.dll")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0331-mapinfo-layout-stmts.txt")
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import probe_e0166_bind55 as mpq_helper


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
        self.md.detail = True

    def va2off(self, va: int):
        for _, base, vsz, rptr, rsz in self.secs:
            if base <= va < base + max(vsz, rsz):
                off = va - base
                if off < rsz:
                    return rptr + off
        return None

    def sec_of(self, va: int):
        for name, base, vsz, rptr, rsz in self.secs:
            if base <= va < base + max(vsz, rsz):
                return name
        return None

    def r32(self, va: int) -> int:
        o = self.va2off(va)
        assert o is not None, f"unmapped VA {va:#x}"
        return struct.unpack_from("<I", self.data, o)[0]

    def rf32(self, va: int) -> float:
        o = self.va2off(va)
        assert o is not None, f"unmapped VA {va:#x}"
        return struct.unpack_from("<f", self.data, o)[0]

    def rstr(self, va: int, maxn: int = 128):
        o = self.va2off(va)
        if o is None:
            return None
        end = self.data.find(b"\0", o, o + maxn)
        if end < 0:
            return None
        raw = self.data[o:end]
        if len(raw) > 0 and all(0x20 <= b < 0x7F for b in raw):
            return raw.decode("ascii")
        return None

    def rtti_of_vtable(self, vt_va: int):
        try:
            col = self.r32(vt_va - 4)
            if self.sec_of(col) != ".rdata":
                return None
            td = self.r32(col + 0xC)
            if self.sec_of(td) not in (".data", ".rdata"):
                return None
            name = self.rstr(td + 8, 128)
            adj = self.r32(col + 4)
            return (name, adj, col, td)
        except Exception:
            return None

    def find_vtable_for_slot(self, fn_va: int, slot: int = 55):
        rdata = [s for s in self.secs if s[0] == ".rdata"][0]
        _, rbase, _, rrptr, rrsz = rdata
        rblob = self.data[rrptr : rrptr + rrsz]
        pat = struct.pack("<I", fn_va)
        out = []
        pos = 0
        while True:
            pos = rblob.find(pat, pos)
            if pos < 0:
                break
            vt_va = rbase + pos - slot * 4
            r = self.rtti_of_vtable(vt_va)
            if r and r[0]:
                out.append((vt_va, r[0], r[1]))
            pos += 4
        return out

    def disasm_func(self, va: int, max_ins: int = 600):
        o = self.va2off(va)
        assert o is not None, f"unmapped func {va:#x}"
        pos = o
        cur = va
        out = []
        max_tgt = va
        while len(out) < max_ins:
            arr = list(self.md.disasm(self.data[pos : pos + 16], cur, count=1))
            if not arr:
                break
            ins = arr[0]
            out.append((ins.address, ins.mnemonic, ins.op_str, ins.size))
            if ins.mnemonic.startswith("j") and ins.operands and ins.operands[0].type == 2:
                tgt = ins.operands[0].imm
                if va <= tgt < va + 0x5000:
                    max_tgt = max(max_tgt, tgt)
            pos += ins.size
            cur += ins.size
            if ins.mnemonic in ("ret", "retn", "jmp") and cur > max_tgt:
                if pos < len(self.data) and self.data[pos] == 0xCC:
                    break
        return out

    def find_rel32_refs(self, opcode: int, target_va: int):
        text = [s for s in self.secs if s[0] == ".text"][0]
        _, base, _, rptr, rsz = text
        blob = self.data[rptr : rptr + rsz]
        b = bytes([opcode])
        hits = []
        idx = 0
        while True:
            idx = blob.find(b, idx)
            if idx < 0 or idx + 5 > len(blob):
                break
            rel = struct.unpack_from("<i", blob, idx + 1)[0]
            va = base + idx
            if ((va + 5 + rel) & 0xFFFFFFFF) == target_va:
                hits.append(va)
            idx += 1
        return hits

    def find_imm32_in_text(self, val: int):
        text = [s for s in self.secs if s[0] == ".text"][0]
        _, base, _, rptr, rsz = text
        blob = self.data[rptr : rptr + rsz]
        pat = struct.pack("<I", val)
        hits = []
        idx = 0
        while True:
            idx = blob.find(pat, idx)
            if idx < 0:
                break
            hits.append(base + idx)
            idx += 1
        return hits


def has_exact_seq(insns, pairs) -> bool:
    for i in range(len(insns) - len(pairs) + 1):
        if all(insns[i + k][1] == mn and sub in insns[i + k][2] for k, (mn, sub) in enumerate(pairs)):
            return True
    return False


def find_seq_va(insns, pairs):
    for i in range(len(insns) - len(pairs) + 1):
        if all(insns[i + k][1] == mn and sub in insns[i + k][2] for k, (mn, sub) in enumerate(pairs)):
            return insns[i][0]
    return None


def fmt_f32_imm(u32: int) -> str:
    val = struct.unpack("<f", struct.pack("<I", u32))[0]
    return f"{val:.7g} ({u32:#010x})"


def extract_layout_calls(pe: Pe32, flay):
    """机械扫描 CMapInfoPane::Layout 指令流，还原全部调用点实参。"""
    calls = []
    for idx, (va, mn, op, _) in enumerate(flay):
        if mn != "call":
            continue
        win = flay[max(0, idx - 12) : idx]
        if op == "0x6f0bcb50":
            this_src = next((w[2] for w in reversed(win) if w[1] == "mov" and w[2].startswith("ecx, ")), "?")
            arg1 = next((w[2] for w in reversed(win) if w[1] == "push"), "?")
            calls.append(("FUN_6f0bcb50", va, {"this": f"({this_src})+0xb4", "invalidate": arg1}))
        elif op == "0x6f0bd960":
            this_src = next((w[2] for w in reversed(win) if w[1] == "mov" and w[2].startswith("ecx, ")), "?")
            val_src = next((w[2] for w in reversed(win) if w[1] == "movss" and w[2].startswith("xmm0, ")), "?")
            calls.append(("FUN_6f0bd960", va, {"this": f"({this_src})+0xb4", "width": val_src}))
        elif op == "0x6f2de920":
            this_src = next((w[2] for w in reversed(win) if w[1] == "mov" and w[2].startswith("ecx, ")), "?")
            edx_src = next((w[2] for w in reversed(win) if w[1] == "lea" and w[2].startswith("edx, ")), "?")
            eax_src = next((w[2] for w in reversed(win) if w[1] == "lea" and w[2].startswith("eax, ")), "?")
            vgap_base = next((w[2] for w in reversed(win) if w[1] == "movss" and w[2].startswith("xmm0, ")), "?")
            mul = next((w[2] for w in reversed(win) if w[1] == "mulss" and w[2].startswith("xmm0, ")), None)
            mode_push = next((w[2] for w in reversed(win) if w[1] == "push" and "0x184" in w[2]), "?")
            vgap_expr = vgap_base.replace("xmm0, ", "")
            if mul:
                cva = int(mul.split("[")[1].split("]")[0], 16)
                vgap_expr += f" * {pe.rf32(cva):.7g} ([{cva:#x}])"
            calls.append((
                "FUN_6f2de920",
                va,
                {
                    "ecx_label": this_src.replace("ecx, ", ""),
                    "edx_prev_ptr": edx_src.replace("edx, ", ""),
                    "arg1_mode": mode_push,
                    "arg2_vgap": vgap_expr,
                    "arg3_is_first_ptr": eax_src.replace("eax, ", ""),
                },
            ))
        elif op == "0x6f0bd8a0":
            # MinimapImage 双分支汇合点：解析分支前共享 y 与两分支各自压栈序列
            y_mov = next((w for w in win if w[1] == "mov" and "[esp + 4]," in w[2]), None)
            y_imm = int(y_mov[2].split(",")[1].strip(), 16) if y_mov else 0
            b0_win = flay[max(0, idx - 11) : max(0, idx - 4)]
            b1_win = flay[max(0, idx - 4) : idx]
            b0_x = int(next(w[2].split(",")[1].strip() for w in b0_win if w[1] == "mov" and "[esp]," in w[2]), 16)
            b1_x = int(next(w[2].split(",")[1].strip() for w in b1_win if w[1] == "mov" and "[esp]," in w[2]), 16)
            b0_pushes = [w[2] for w in b0_win if w[1] == "push"]
            b1_pushes = [w[2] for w in b1_win if w[1] == "push"]
            calls.append((
                "FUN_6f0bd8a0",
                va,
                {
                    "this": "([esi + 0x3cc])+0xb4 (MinimapImage)",
                    "shared_y_va": f"{y_mov[0]:#x}" if y_mov else "0x0",
                    "shared_y": fmt_f32_imm(y_imm),
                    "eq0": {
                        "from": b0_pushes[-1],
                        "relative": b0_pushes[-2] + " (pane+0xb4)",
                        "to": b0_pushes[-3],
                        "x": fmt_f32_imm(b0_x),
                        "y": fmt_f32_imm(y_imm),
                        "invalidate": "1",
                    },
                    "ne0": {
                        "from": b1_pushes[-1],
                        "relative": b1_pushes[-2] + " (pane+0xb4)",
                        "to": b1_pushes[-3],
                        "x": fmt_f32_imm(b1_x),
                        "y": fmt_f32_imm(y_imm),
                        "invalidate": "1",
                    },
                },
            ))
    return calls


def extract_slot55_subscreens(pe: Pe32, insns):
    """机械提取 slot55 中 FUN_6f0909c0 子屏创建与 FUN_6f0bd750 容器装配对。"""
    created = []  # (call_va, str_va, name, field_off, parent_src)
    anchored = []  # (call_va, sub_field_off, cont_str_va, cont_name)
    for idx, (va, mn, op, _) in enumerate(insns):
        if mn == "call" and op == "0x6f0909c0":
            win_b = insns[max(0, idx - 8) : idx]
            win_a = insns[idx + 1 : min(len(insns), idx + 8)]
            str_mov = next((w for w in reversed(win_b) if w[1] == "mov" and w[2].startswith("ecx, 0x")), None)
            str_va = int(str_mov[2].split(",")[1].strip(), 16) if str_mov else 0
            parent_mov = next((w[2] for w in reversed(win_b) if w[1] == "mov" and w[2].startswith("edx, ")), "?")
            store = next((w[2] for w in win_a if w[1] == "mov" and w[2].endswith(", eax") and "ptr [" in w[2]), "?")
            created.append((va, str_va, pe.rstr(str_va) or "?", store, parent_mov))
        elif mn == "call" and op == "0x6f0bd750":
            win_b = insns[max(0, idx - 16) : idx]
            cont_call_idx = next((k for k in range(len(win_b) - 1, -1, -1) if win_b[k][1] == "call" and win_b[k][2] == "0x6f09ef40"), None)
            cont_va = 0
            if cont_call_idx is not None:
                c_mov = next((w for w in reversed(win_b[:cont_call_idx]) if w[1] == "mov" and w[2].startswith("ecx, 0x")), None)
                if c_mov:
                    cont_va = int(c_mov[2].split(",")[1].strip(), 16)
            sub_mov = next((w[2] for w in reversed(win_b) if w[1] == "mov" and w[2].startswith("ecx, dword ptr [")), "?")
            anchored.append((va, sub_mov.replace("ecx, ", ""), cont_va, pe.rstr(cont_va) or "?"))
    return created, anchored


def extract_mapinfo_init_writes(insns, pane_field_hex: str):
    """机械提取某屏 slot55 内紧接 MapInfoPane 锚装配后的 +0x180/+0x184/+0x194/+0x3a0 写指令。"""
    writes = []
    for idx, (va, mn, op, _) in enumerate(insns):
        if mn == "mov" and f"eax, dword ptr [" in op and pane_field_hex in op:
            # 扫描此后 16 条指令内对 [eax + 0x180/0x184/0x194/0x3a0] 的写操作
            for wva, wmn, wop, _ in insns[idx + 1 : min(len(insns), idx + 16)]:
                if wmn == "call" and wop != "0x6f09ef40":
                    break
                if wmn in ("mov", "and", "or") and wop.startswith("dword ptr [eax + "):
                    for off in ("0x180", "0x184", "0x194", "0x3a0"):
                        if f"[eax + {off}]" in wop:
                            writes.append((wva, wmn, wop))
    return writes


def main():
    pe = Pe32(GAME_DLL)
    results = []
    out_lines = []

    def check(tag: str, cond: bool, detail: str):
        results.append((tag, bool(cond), detail))

    def sec(title: str):
        out_lines.append("")
        out_lines.append(f"## {title}")

    check("B0", pe.sha256 == EXPECTED_GAME_SHA, f"Game.dll sha256={pe.sha256}")

    # =========================================================================
    # Q1: FUN_6f0bd960 (SetWidth) & FUN_6f0bd7c0 (SetHeight)
    # =========================================================================
    f_w = pe.disasm_func(0x6F0BD960, 20)
    f_h = pe.disasm_func(0x6F0BD7C0, 20)
    check(
        "Q1-1",
        has_exact_seq(
            f_w,
            [
                ("push", "ebp"),
                ("mov", "ebp, esp"),
                ("movss", "xmm0, dword ptr [ebp + 8]"),
                ("movss", "dword ptr [ecx + 0x58], xmm0"),
                ("mov", "dword ptr [ebp + 8], 0"),
                ("pop", "ebp"),
                ("jmp", "0x6f0bd630"),
            ],
        )
        and len(f_w) == 7,
        "FUN_6f0bd960(this, width): 写 [ecx+0x58]=float 后尾跳 FUN_6f0bd630(0)（CLayoutFrame 宽 setter，非行位）",
    )
    check(
        "Q1-2",
        has_exact_seq(
            f_h,
            [
                ("push", "ebp"),
                ("mov", "ebp, esp"),
                ("movss", "xmm0, dword ptr [ebp + 8]"),
                ("movss", "dword ptr [ecx + 0x5c], xmm0"),
                ("mov", "dword ptr [ebp + 8], 0"),
                ("pop", "ebp"),
                ("jmp", "0x6f0bd630"),
            ],
        )
        and len(f_h) == 7,
        "FUN_6f0bd7c0(this, height): 写 [ecx+0x5c]=float 后尾跳 FUN_6f0bd630(0)（CLayoutFrame 高 setter）",
    )
    sec("Q1 FUN_6f0bd960 / FUN_6f0bd7c0 逐句汇编")
    for label, fn in [("FUN_6f0bd960 (SetWidth +0x58)", f_w), ("FUN_6f0bd7c0 (SetHeight +0x5c)", f_h)]:
        out_lines.append(f"  [{label}]")
        for a, m, op, _ in fn:
            out_lines.append(f"    {a:#010x}: {m:<8s} {op}")

    # =========================================================================
    # Q2: CMapInfoPane::Layout (0x6f2b3f50)
    # =========================================================================
    f_lay = pe.disasm_func(0x6F2B3F50, 320)
    f_clr = pe.disasm_func(0x6F0BCB50, 30)
    f_sp = pe.disasm_func(0x6F0BD8A0, 80)
    lay_calls = extract_layout_calls(pe, f_lay)

    check(
        "Q2-0",
        has_exact_seq(f_clr, [("call", "0x6f0bcca0"), ("cmp", "dword ptr [ebp + 8], 0")])
        and has_exact_seq(f_clr, [("push", "0"), ("mov", "ecx, esi"), ("call", "0x6f0bd630")]),
        "FUN_6f0bcb50(invalidate): ClearAllPoints（调 FUN_6f0bcca0 + 可选 FUN_6f0bd630(0)）",
    )
    check(
        "Q2-1",
        find_seq_va(f_lay, [("mov", "dword ptr [esi + 0x3a0], 0")]) == 0x6F2B3F6F
        and find_seq_va(f_lay, [("call", "dword ptr [eax + 0x10]"), ("test", "eax, eax"), ("je", "0x6f2b4366")]) == 0x6F2B3F7D
        and find_seq_va(
            f_lay,
            [
                ("movss", "xmm0, dword ptr [ebp - 0x10]"),
                ("subss", "xmm0, dword ptr [ebp - 0x18]"),
            ],
        )
        == 0x6F2B3F8F,
        "Layout 入口: 0x6f2b3f6f 先清 [+0x3a0]=0 → 0x6f2b3f7d 读 pane 矩形（无效即早退 0x6f2b4366）→ [ebp-4]=[ebp-0xc]=rect[3]-rect[1]=pane_w",
    )
    # Gate 1 (+0x194 & 1)
    check(
        "Q2-2",
        find_seq_va(f_lay, [("test", "byte ptr [esi + 0x194], 1")]) == 0x6F2B3F88
        and has_exact_seq(f_lay, [("call", "dword ptr [eax + 0xd4]"), ("mov", "ecx, dword ptr [esi + 0x3bc]"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd4]"), ("mov", "ecx, dword ptr [esi + 0x3c0]"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd4]")])
        and has_exact_seq(f_lay, [("call", "dword ptr [eax + 0xd0]"), ("mov", "ecx, dword ptr [esi + 0x3bc]"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd0]"), ("mov", "ecx, dword ptr [esi + 0x3c0]"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0xd0]")]),
        "门1 (+0x194&1 @0x6f2b3f88): 置位显/位清隐 +0x3c8(MapNameValue)/+0x3bc(AuthIcon)/+0x3c0(MaxPlayersIcon)",
    )
    # MinimapImage dual anchor
    mm_calls = [c for c in lay_calls if c[0] == "FUN_6f0bd8a0"]
    check(
        "Q2-3",
        len(mm_calls) == 1
        and mm_calls[0][1] == 0x6F2B4042
        and mm_calls[0][2]["shared_y_va"] == "0x6f2b401e"
        and mm_calls[0][2]["eq0"]["from"] == "0"
        and mm_calls[0][2]["eq0"]["to"] == "0"
        and "0x3ccccccd" in mm_calls[0][2]["eq0"]["x"]
        and "0xbd051eb8" in mm_calls[0][2]["eq0"]["y"]
        and mm_calls[0][2]["ne0"]["from"] == "1"
        and mm_calls[0][2]["ne0"]["to"] == "1"
        and "0x00000000" in mm_calls[0][2]["ne0"]["x"]
        and "0xbd051eb8" in mm_calls[0][2]["ne0"]["y"],
        "MinimapImage 双锚 @0x6f2b4042: y=-0.0325f(0xbd051eb8 @0x6f2b401e) 两支共享；==0→from=0,to=0,(0.025,-0.0325)；!=0→from=1,to=1,(0,-0.0325)（勘正原 (0,0)）",
    )
    # Post-Minimap width & prev_frame
    c_0375 = pe.rf32(0x6F986370)
    check(
        "Q2-4",
        abs(c_0375 - 0.0375) < 1e-6
        and has_exact_seq(
            f_lay,
            [
                ("mov", "eax, dword ptr [eax + 0x18]"),
                ("call", "eax"),
                ("fsubr", "dword ptr [ebp - 0xc]"),
                ("mov", "eax, dword ptr [esi + 0x184]"),
                ("fsub", "dword ptr [0x6f986370]"),
                ("fstp", "dword ptr [ebp - 0xc]"),
            ],
        )
        and has_exact_seq(f_lay, [("mov", "dword ptr [ebp - 0xc], 1"), ("test", "eax, eax"), ("jne", "0x6f2b408d"), ("mov", "eax, dword ptr [esi + 0x3cc]"), ("jmp", "0x6f2b4093"), ("mov", "eax, dword ptr [esi + 0x3d0]")]),
        "Minimap 后算宽与初锚: ==0 时 [ebp-4]=pane_w-minimap_w-0.0375(0x6f986370)、[ebp-8]=+0x3cc(MinimapImage)；!=0 时 [ebp-4]=pane_w、[ebp-8]=+0x3d0(MinimapImageBackdrop)；[ebp-0xc]=is_first=1",
    )
    # 8 width setter calls + 4 pair placer calls + 5 ClearAllPoints calls
    w_calls = [c for c in lay_calls if c[0] == "FUN_6f0bd960"]
    p_calls = [c for c in lay_calls if c[0] == "FUN_6f2de920"]
    clr_calls = [c for c in lay_calls if c[0] == "FUN_6f0bcb50"]
    expected_w_offs = ["0x3d4", "0x3e4", "0x3d8", "0x3e8", "0x3dc", "0x3ec", "0x3e0", "0x3f0"]
    expected_p_offs = ["0x3d4", "0x3d8", "0x3dc", "0x3e0"]
    check(
        "Q2-5",
        len(w_calls) == 8
        and all(off in w_calls[i][2]["this"] and "ebp - 4" in w_calls[i][2]["width"] for i, off in enumerate(expected_w_offs)),
        "FUN_6f0bd960 ×8: 四对 Label/Value (+0x3d4/+0x3e4, +0x3d8/+0x3e8, +0x3dc/+0x3ec, +0x3e0/+0x3f0) 全写宽=[ebp-4]（非行位）",
    )
    check(
        "Q2-6",
        len(p_calls) == 4
        and all(off in p_calls[i][2]["ecx_label"] for i, off in enumerate(expected_p_offs))
        and "* 4" in p_calls[0][2]["arg2_vgap"]
        and "* 4" not in p_calls[1][2]["arg2_vgap"]
        and "* 4" not in p_calls[2][2]["arg2_vgap"]
        and "* 4" in p_calls[3][2]["arg2_vgap"]
        and len(clr_calls) == 5,
        "FUN_6f2de920 ×4 (+0x3d4/+0x3d8/+0x3dc/+0x3e0) + FUN_6f0bcb50 ×5: 间距参=0x3ac*4 / 0x3ac / 0x3ac / 0x3ac*4（0.008/0.002/0.002/0.008）",
    )
    # Gate 5 show order (+0x3f0 before +0x3e0)
    check(
        "Q2-7",
        has_exact_seq(
            f_lay,
            [
                ("test", "byte ptr [esi + 0x194], 0x80"),
                ("je", "0x6f2b434a"),
                ("mov", "ecx, dword ptr [esi + 0x3f0]"),
                ("mov", "eax, dword ptr [ecx]"),
                ("call", "dword ptr [eax + 0xd4]"),
                ("mov", "ecx, dword ptr [esi + 0x3e0]"),
                ("mov", "eax, dword ptr [ecx]"),
                ("call", "dword ptr [eax + 0xd4]"),
            ],
        ),
        "门5 (+0x194&0x80 @0x6f2b42b5): 置位先显 +0x3f0(MapDescValue) 再显 +0x3e0(MapDescLabel)；位清隐 +0x3e0/+0x3f0",
    )

    sec("Q2 CMapInfoPane::Layout (0x6f2b3f50) 机械还原调用实参表")
    for kind, cva, info in lay_calls:
        out_lines.append(f"  {cva:#010x}  {kind:<14s}  {info}")

    # =========================================================================
    # Q3: FUN_6f2de920 (label chain placer) + FUN_6f0bd8a0 arg order verify
    # =========================================================================
    f_pair = pe.disasm_func(0x6F2DE920, 80)
    c_0115 = pe.rf32(0x6F986364)
    c_0125 = pe.rf32(0x6F986368)
    sign_mask = pe.r32(0x6F95A590)
    check(
        "Q3-0",
        has_exact_seq(
            f_sp,
            [
                ("mov", "edx, dword ptr [ebp + 0x10]"),
                ("mov", "ecx, dword ptr [ebp + 0xc]"),
                ("movss", "dword ptr [esp + 4], xmm0"),
                ("movss", "xmm0, dword ptr [ebp + 0x14]"),
                ("movss", "dword ptr [esp], xmm0"),
                ("call", "0x6f0ca670"),
            ],
        )
        and has_exact_seq(f_sp, [("ret", "0x18")]),
        "FUN_6f0bd8a0(this, [ebp+8]=from, [+0xc]=rel, [+0x10]=to, [+0x14]=x, [+0x18]=y, [+0x1c]=inv) RET 0x18 逐参确认",
    )
    check(
        "Q3-1",
        find_seq_va(
            f_pair,
            [
                ("mov", "eax, dword ptr [ebp + 0x10]"),
                ("push", "esi"),
                ("mov", "esi, edx"),
                ("mov", "dword ptr [ebp - 4], ecx"),
                ("mov", "edx, 1"),
                ("cmp", "dword ptr [eax], 0"),
                ("push", "edi"),
                ("lea", "edi, [edx + 6]"),
                ("je", "0x6f2de968"),
            ],
        )
        == 0x6F2DE924,
        "FUN_6f2de920 入口: ecx=label, edx=&prev_frame, [ebp+8]=mode_184, [ebp+0xc]=vgap, [ebp+0x10]=&is_first；默认 from=1(TOP), to=7(BOTTOM)",
    )
    check(
        "Q3-2",
        abs(c_0125 - 0.0125) < 1e-6
        and has_exact_seq(
            f_pair,
            [
                ("cmp", "dword ptr [ebp + 8], 0"),
                ("jne", "0x6f2de955"),
                ("movss", "xmm1, dword ptr [0x6f986368]"),
                ("xor", "edx, edx"),
                ("xorps", "xmm0, xmm0"),
                ("mov", "dword ptr [eax], edx"),
                ("lea", "edi, [edx + 2]"),
                ("jmp", "0x6f2de977"),
            ],
        ),
        "支A (*is_first!=0 && mode==0 @0x6f2de941): *is_first=0, from=0(TL), to=2(TR), x=+0.0125(xmm1), y=0.0(xmm0)",
    )
    check(
        "Q3-3",
        abs(c_0115 - 0.0115) < 1e-6
        and has_exact_seq(
            f_pair,
            [
                ("movss", "xmm0, dword ptr [0x6f986364]"),
                ("xorps", "xmm1, xmm1"),
                ("mov", "dword ptr [eax], 0"),
                ("jmp", "0x6f2de977"),
            ],
        ),
        "支B (*is_first!=0 && mode!=0 @0x6f2de955): *is_first=0, from=1(TOP), to=7(BOT), x=0.0(xmm1), y=+0.0115(xmm0)",
    )
    check(
        "Q3-4",
        sign_mask == 0x80000000
        and has_exact_seq(
            f_pair,
            [
                ("movss", "xmm0, dword ptr [ebp + 0xc]"),
                ("xorps", "xmm1, xmm1"),
                ("xorps", "xmm0, xmmword ptr [0x6f95a590]"),
            ],
        ),
        "支C (*is_first==0 @0x6f2de968): from=1(TOP), to=7(BOT), x=0.0(xmm1), y=-vgap(xmm0 xor 0x80000000)",
    )
    check(
        "Q3-5",
        has_exact_seq(
            f_pair,
            [
                ("push", "1"),
                ("sub", "esp, 8"),
                ("add", "ecx, 0xb4"),
                ("movss", "dword ptr [esp + 4], xmm0"),
                ("movss", "dword ptr [esp], xmm1"),
                ("push", "edi"),
                ("push", "eax"),
                ("push", "edx"),
                ("call", "0x6f0bd8a0"),
                ("mov", "eax, dword ptr [ebp - 4]"),
                ("pop", "edi"),
                ("mov", "dword ptr [esi], eax"),
            ],
        )
        and has_exact_seq(f_pair, [("ret", "0xc")]),
        "尾步 @0x6f2de986..0x6f2de9ae: bd8a0(label+0xb4, edx=from, eax=rel, edi=to, [esp]=xmm1=x, [esp+4]=xmm0=y, 1) → *prev_frame=label（级联标签链）",
    )

    sec("Q3 FUN_6f2de920 逐句与三分支 FUN_6f0bd8a0 实参表")
    out_lines.append("  支A (*is_first!=0 && mode_184==0 @0x6f2de941): this=label+0xb4, from=0(TOPLEFT), rel=(*prev)+0xb4 [初=MinimapImage], to=2(TOPRIGHT), x=+0.0125f, y=0.0f, inv=1; *is_first=0; *prev=label")
    out_lines.append("  支B (*is_first!=0 && mode_184!=0 @0x6f2de955): this=label+0xb4, from=1(TOP), rel=(*prev)+0xb4 [初=MinimapImageBackdrop], to=7(BOTTOM), x=0.0f, y=+0.0115f, inv=1; *is_first=0; *prev=label")
    out_lines.append("  支C (*is_first==0 @0x6f2de968):               this=label+0xb4, from=1(TOP), rel=(*prev)+0xb4 [前一个可见Label], to=7(BOTTOM), x=0.0f, y=-[ebp+0xc], inv=1; *prev=label")
    for a, m, op, _ in f_pair:
        out_lines.append(f"    {a:#010x}: {m:<8s} {op}")

    # =========================================================================
    # Q4: +0x184 writers scan (all 12 MapInfoPane screens + CMapInfoPane + FUN_6f2e7270)
    # =========================================================================
    mapinfo_s55_list = [
        (0x6F2B8DA0, "CBattleNetCustomCreatePanel", "0x274"),
        (0x6F2B92C0, "CBattleNetCustomJoinPanel", "0x220"),
        (0x6F2B9690, "CBattleNetCustomLoadPanel", "0x1d8"),
        (0x6F2BB770, "CBattleNetStandardPanel", "0x2c4"),
        (0x6F2BBE90, "CBattleNetTeamPanel", "0x2a8"),
        (0x6F2BCD60, "CGameChatroom", "0x20c"),
        (0x6F2BD290, "CLoadSavedGameScreen", "0x1e8"),
        (0x6F2BDA90, "CLocalMultiplayerCreate", "0x1ec"),
        (0x6F2BDD90, "CLocalMultiplayerJoin", "0x1d0"),
        (0x6F2BE0E0, "CLocalMultiplayerLoad", "0x1e4"),
        (0x6F2BFCD0, "CSkirmish", "0x2ec"),
        (0x6F2BFFD0, "CViewReplayScreen", "0x204"),
    ]
    all_str_refs = pe.find_imm32_in_text(0x6F97BAE0)
    s55_184_writers = []
    s55_summary_rows = []
    for s55_va, cls_name, _ in mapinfo_s55_list:
        owners = pe.find_vtable_for_slot(s55_va, 55)
        assert any(cls_name in n for _, n, _ in owners), f"RTTI mismatch for {cls_name} @ {s55_va:#x}: {owners}"
        insns = pe.disasm_func(s55_va, 500)
        w184 = [w for w in insns if w[1] == "mov" and "[eax + 0x184]" in w[2]]
        w194 = [w for w in insns if w[1] in ("and", "or", "mov") and "[eax + 0x194]" in w[2]]
        w180 = [w for w in insns if w[1] == "mov" and "[eax + 0x180]" in w[2]]
        w3a0 = [w for w in insns if w[1] == "mov" and "[eax + 0x3a0]" in w[2]]
        if w184:
            s55_184_writers.append((cls_name, s55_va, w184))
        s55_summary_rows.append((cls_name, s55_va, w184, w194, w180, w3a0))

    f_setter184 = pe.disasm_func(0x6F2E7270, 20)
    setter184_e8 = pe.find_rel32_refs(0xE8, 0x6F2E7270)
    setter184_e9 = pe.find_rel32_refs(0xE9, 0x6F2E7270)
    setter184_dw = pe.data.find(struct.pack("<I", 0x6F2E7270))
    f_ctor = pe.disasm_func(0x6F2A8090, 60)
    f_setpath = pe.disasm_func(0x6F2E74C0, 40)
    f_clear = pe.disasm_func(0x6F2B1530, 60)
    f_load = pe.disasm_func(0x6F2B35B0, 650)
    f_tick = pe.disasm_func(0x6F2D8330, 140)
    internal_184_writes = []
    for name, fn in [("SetMapPath", f_setpath), ("Clear", f_clear), ("LoadMapInfo", f_load), ("Tick", f_tick)]:
        for a, m, op, _ in fn:
            if m in ("mov", "and", "or") and "0x184]" in op:
                internal_184_writes.append((name, a, m, op))

    check(
        "Q4-1",
        len(all_str_refs) == 12
        and len(s55_184_writers) == 1
        and s55_184_writers[0][0] == "CBattleNetTeamPanel"
        and s55_184_writers[0][2][0][0] == 0x6F2BC394
        and "0" in s55_184_writers[0][2][0][2],
        "全 .text 'MapInfoPane' (0x6f97bae0) 引用恰 12 屏；仅 CBattleNetTeamPanel::slot55 @0x6f2bc394 写 [eax+0x184]=0（横排）",
    )
    check(
        "Q4-2",
        has_exact_seq(
            f_setter184,
            [
                ("mov", "eax, dword ptr [ebp + 8]"),
                ("mov", "dword ptr [ecx + 0x184], eax"),
                ("mov", "dword ptr [ecx + 0x3a0], 1"),
                ("pop", "ebp"),
                ("ret", "4"),
            ],
        )
        and len(setter184_e8) == 0
        and len(setter184_e9) == 0
        and setter184_dw == -1,
        "独立 setter FUN_6f2e7270([ecx+0x184]=arg; [+0x3a0]=1): 全镜像 E8=0 / E9=0 / dword=0（已内联至 CBattleNetTeamPanel）",
    )
    check(
        "Q4-3",
        find_seq_va(f_ctor, [("mov", "dword ptr [esi + 0x184], 1")]) == 0x6F2A80FA
        and len(internal_184_writes) == 0,
        "ctor @0x6f2a80fa 置 [+0x184]=1；SetMapPath/Clear/LoadMapInfo/Tick 零写 +0x184 → 屏 5/8/9/11 默认全走 !=0 纵排支",
    )

    sec("Q4 全 12 屏 MapInfoPane 初始化写对比（+0x184/+0x194/+0x180/+0x3a0）")
    for cls_name, s55_va, w184, w194, w180, w3a0 in s55_summary_rows:
        s184 = ", ".join(f"{a:#x}:{op}" for a, _, op, _ in w184) or "-"
        s194 = ", ".join(f"{a:#x}:{m} {op}" for a, m, op, _ in w194) or "-"
        s180 = ", ".join(f"{a:#x}:{op}" for a, _, op, _ in w180) or "-"
        s3a0 = ", ".join(f"{a:#x}:{op}" for a, _, op, _ in w3a0) or "-"
        out_lines.append(f"  {cls_name:<28s} ({s55_va:#x}): +184=[{s184}] | +194=[{s194}] | +180=[{s180}] | +3a0=[{s3a0}]")

    # =========================================================================
    # Q5: FUN_6f0bd750 two-layout-frame semantics
    # =========================================================================
    f_bd750 = pe.disasm_func(0x6F0BD750, 50)
    f_ca670 = pe.disasm_func(0x6F0CA670, 40)
    f_bd520 = pe.disasm_func(0x6F0BD520, 80)
    f_bd630 = pe.disasm_func(0x6F0BD630, 60)
    check(
        "Q5-1",
        has_exact_seq(
            f_bd750,
            [
                ("mov", "edi, ecx"),
                ("call", "0x6f0bcca0"),
                ("mov", "esi, dword ptr [ebp + 8]"),
                ("sub", "esp, 8"),
                ("xor", "edx, edx"),
                ("mov", "ecx, esi"),
                ("mov", "dword ptr [esp + 4], 0"),
                ("mov", "dword ptr [esp], 0"),
                ("call", "0x6f0ca670"),
            ],
        )
        and has_exact_seq(
            f_bd750,
            [
                ("mov", "dword ptr [edi + 8], eax"),
                ("mov", "edx, 8"),
                ("mov", "ecx, esi"),
                ("mov", "dword ptr [esp + 4], 0"),
                ("mov", "dword ptr [esp], 0"),
                ("call", "0x6f0ca670"),
                ("push", "0xf"),
                ("push", "edi"),
                ("mov", "ecx, esi"),
                ("mov", "dword ptr [edi + 0x28], eax"),
                ("call", "0x6f0bd520"),
            ],
        ),
        "FUN_6f0bd750(ecx=sub+0xb4, [ebp+8]=cont+0xb4, [ebp+0xc]=inv): 清旧锚→槽0(TL→TL,0,0)+槽8(BR→BR,0,0)均锚 cont+0xb4→bd520(ecx=cont, sub, 0xf)→inv!=0 调 bd630(0)",
    )
    check(
        "Q5-2",
        has_exact_seq(f_ca670, [("mov", "dword ptr [eax], 0x6f95d470"), ("mov", "dword ptr [eax + 4], edi"), ("mov", "dword ptr [eax + 8], esi")])
        and has_exact_seq(f_bd520, [("mov", "ebx, ecx"), ("push", "esi"), ("mov", "esi, dword ptr [ebp + 8]")])
        and has_exact_seq(f_bd630, [("cmp", "dword ptr [ebp + 8], 0")]),
        "FUN_6f0ca670/6f0bd520/6f0bd630 寄存器面逐句对合（bd520 挂 FRAMENODE 到容器 ecx 的 +0x3c/+0x40 链，node+0xc=sub+0xb4）",
    )
    sec("Q5 FUN_6f0bd750 几何结果（双布局帧调用形）")
    out_lines.append("  槽0 [sub+0xb4+0x08] = CFramePointRelative(rel=container+0xb4, id=0 TOPLEFT, x=0.0, y=0.0)")
    out_lines.append("  槽8 [sub+0xb4+0x28] = CFramePointRelative(rel=container+0xb4, id=8 BOTTOMRIGHT, x=0.0, y=0.0)")
    out_lines.append("  依赖注册: FUN_6f0bd520(ecx=container+0xb4, dep=sub+0xb4, mask=0xf) → 容器四边变动即失效子屏")
    out_lines.append("  几何等价: sub.c1=cont.c1, sub.c2=cont.c2, sub.c3=cont.c3, sub.c0=cont.c0（完全重合 SetAllPoints）")

    # =========================================================================
    # Q6: FUN_6f2b4730 ownership + CAdvancedOptionsDisplay slot55 & SetFlags (未决②)
    # =========================================================================
    rtti_aod = pe.rtti_of_vtable(0x6F97CB30)
    rtti_aop = pe.rtti_of_vtable(0x6F97CCA0)
    aod_s55_va = pe.r32(0x6F97CB30 + 55 * 4)
    aop_s55_va = pe.r32(0x6F97CCA0 + 55 * 4)
    callers_4730 = pe.find_rel32_refs(0xE8, 0x6F2B4730)
    callers_7510 = pe.find_rel32_refs(0xE8, 0x6F2E7510)
    f_aod_s55 = pe.disasm_func(aod_s55_va, 120)
    f_aod_set = pe.disasm_func(0x6F2E7510, 160)
    f_aod_clr = pe.disasm_func(0x6F2B1520, 10)

    aod_bindings = []
    for idx, (va, mn, op, _) in enumerate(f_aod_s55):
        if mn == "call" and op == "0x6f09ef40":
            c_mov = next(w for w in reversed(f_aod_s55[max(0, idx - 5) : idx]) if w[1] == "mov" and w[2].startswith("ecx, 0x"))
            sva = int(c_mov[2].split(",")[1].strip(), 16)
            st = next(w[2] for w in f_aod_s55[idx + 1 : idx + 5] if w[1] == "mov" and w[2].endswith(", eax"))
            aod_bindings.append((sva, pe.rstr(sva), st))

    expected_aod = [
        (0x6F97CE88, "LockTeamsValue", "+ 0x168"),
        (0x6F97CE98, "TeamsTogetherValue", "+ 0x16c"),
        (0x6F97CEAC, "AdvSharedControlValue", "+ 0x170"),
        (0x6F97CEC4, "RandomRacesValue", "+ 0x174"),
        (0x6F97CED8, "RandomHeroValue", "+ 0x178"),
        (0x6F97CEE8, "ObserversValue", "+ 0x17c"),
        (0x6F97CEF8, "MapVisibilityValue", "+ 0x180"),
    ]
    check(
        "Q6-1",
        rtti_aod[0] == ".?AVCAdvancedOptionsDisplay@@"
        and rtti_aop[0] == ".?AVCAdvancedOptionsPane@@"
        and aod_s55_va == 0x6F2B70A0
        and aop_s55_va == 0x6F2B7180
        and callers_4730 == [0x6F2BFF1E, 0x6F2BFF2D],
        "FUN_6f2b4730 专属 CAdvancedOptionsPane（仅 Skirmish::slot55 调用 ×2）；CAdvancedOptionsDisplay 独立虚表 0x6f97cb30 / slot55=0x6f2b70a0",
    )
    check(
        "Q6-2",
        len(aod_bindings) == 7
        and all(aod_bindings[i][0] == expected_aod[i][0] and aod_bindings[i][1] == expected_aod[i][1] and expected_aod[i][2] in aod_bindings[i][2] for i in range(7))
        and has_exact_seq(f_aod_s55, [("mov", "eax, dword ptr [esi]"), ("mov", "ecx, esi"), ("call", "dword ptr [eax + 0xd0]")]),
        "CAdvancedOptionsDisplay::slot55 仅绑 7 个 *Value 帧至 +0x168..+0x180（无 Label 字段，尾步 vt+0xd0 隐藏自身；勘正 E-0331 ⑥）",
    )
    aod_keys = [
        (0x6F97CE08, "YES"),
        (0x6F97CE0C, "NO"),
        (0x6F97CE10, "FULL_OBSERVERS"),
        (0x6F97CE20, "OBSERVERS_ON_DEFEAT"),
        (0x6F97CE34, "REFEREES"),
        (0x6F97CE40, "NO_OBSERVERS"),
        (0x6F97CE50, "HIDE_TERRAIN"),
        (0x6F97CE60, "ALWAYS_VISIBLE"),
        (0x6F97CE70, "MAP_EXPLORED"),
        (0x6F97CE80, "DEFAULT"),
    ]
    check(
        "Q6-3",
        callers_7510 == [0x6F2D584E, 0x6F2DBEF0, 0x6F2E149C]
        and has_exact_seq(f_aod_set, [("cmp", "ebx, 0x648"), ("jne", "0x6f2e754c"), ("call", "dword ptr [eax + 0xd0]")])
        and has_exact_seq(f_aod_set, [("call", "dword ptr [eax + 0xd4]")])
        and all(pe.rstr(va) == s and any(f"{va:#x}" in op for _, _, op, _ in f_aod_set) for va, s in aod_keys)
        and has_exact_seq(f_aod_clr, [("mov", "eax, dword ptr [ecx]"), ("jmp", "dword ptr [eax + 0xd0]")]),
        "闭未决②: CAdvancedOptionsDisplay::SetFlags (0x6f2e7510, callers=BNJoin/LMJoin/Chatroom): ==0x648 隐藏，!=0x648 显示并查 FUN_6f090b00 填 7 值帧（10 键全核）；Clear(0x6f2b1520)=vt+0xd0",
    )
    # Verify effective MPQ FDFs
    tables = mpq_helper.explode_tables()
    arch_disp, fdf_disp_bytes = mpq_helper.read_effective(INSTALL_ROOT, r"UI\FrameDef\Glue\AdvancedOptionsDisplay.fdf", tables)
    arch_mip, fdf_mip_bytes = mpq_helper.read_effective(INSTALL_ROOT, r"UI\FrameDef\Glue\MapInfoPane.fdf", tables)
    fdf_disp = fdf_disp_bytes.decode("utf-8", "replace")
    fdf_mip = fdf_mip_bytes.decode("utf-8", "replace")
    check(
        "Q6-4",
        all(name in fdf_disp for _, name, _ in expected_aod)
        and 'SetPoint TOPLEFT, "SuggestedPlayersLabel", TOPLEFT, 0.0, 0.0,' in fdf_mip
        and 'SetPoint TOP, "MapDescLabel", BOTTOM, 0.0, -0.002,' in fdf_mip,
        f"生效 MPQ FDF 互证: AdvancedOptionsDisplay.fdf({arch_disp}) 7 值帧全在；MapInfoPane.fdf({arch_mip}) Value→Label 静态锚定与 Layout 级联标签链完全咬合",
    )

    sec("Q6 CAdvancedOptionsDisplay 7 值帧与 SetFlags(0x6f2e7510) 映射表（闭未决②）")
    for sva, sname, st in aod_bindings:
        out_lines.append(f"  {st:<30s} <- {sva:#x} '{sname}'")
    out_lines.append("  SetFlags(flags): flags==0x648 -> vt+0xd0(Hide); else vt+0xd4(Show) + FUN_6f090b00 -> FUN_6f0aa130(SetText):")
    out_lines.append("    +0x168 LockTeamsValue:        (flags & 0x600) == 0x600 ? YES(0x6f97ce08) : NO(0x6f97ce0c)")
    out_lines.append("    +0x16c TeamsTogetherValue:    (flags & 0x40) != 0      ? YES : NO")
    out_lines.append("    +0x170 AdvSharedControlValue: (flags & 0x10000) != 0   ? YES : NO")
    out_lines.append("    +0x174 RandomRacesValue:      (flags & 0x40000) != 0   ? YES : NO")
    out_lines.append("    +0x178 RandomHeroValue:       (flags & 0x20000) != 0   ? YES : NO")
    out_lines.append("    +0x17c ObserversValue:        (0x30==0x30)->FULL_OBSERVERS(0x6f97ce10); (0x30==0x20)->OBSERVERS_ON_DEFEAT(0x6f97ce20); (0x400000)->REFEREES(0x6f97ce34); else->NO_OBSERVERS(0x6f97ce40)")
    out_lines.append("    +0x180 MapVisibilityValue:    (0x1)->HIDE_TERRAIN(0x6f97ce50); (0x4)->ALWAYS_VISIBLE(0x6f97ce60); (0x2)->MAP_EXPLORED(0x6f97ce70); else->DEFAULT(0x6f97ce80)")

    # =========================================================================
    # Q7: Screen 11 CGameChatroom::slot55 + 4-screen MapInfoPane init comparison
    # =========================================================================
    f_s11 = pe.disasm_func(0x6F2BCD60, 450)
    f_s9 = pe.disasm_func(0x6F2BDA90, 350)
    f_s8 = pe.disasm_func(0x6F2BDD90, 350)
    f_s5 = pe.disasm_func(0x6F2BFCD0, 350)
    s11_created, s11_anchored = extract_slot55_subscreens(pe, f_s11)
    s11_mip_w = extract_mapinfo_init_writes(f_s11, "0x20c")
    s9_mip_w = extract_mapinfo_init_writes(f_s9, "0x1ec")
    s8_mip_w = extract_mapinfo_init_writes(f_s8, "0x1d0")
    s5_mip_w = extract_mapinfo_init_writes(f_s5, "0x2ec")

    check(
        "Q7-1",
        len(s11_created) == 3
        and len(s11_anchored) == 3
        and s11_created[0][1] == 0x6F97BA50 and s11_created[0][2] == "TeamSetup" and "0x1f8" in s11_created[0][3]
        and s11_created[1][1] == 0x6F97BAE0 and s11_created[1][2] == "MapInfoPane" and "0x20c" in s11_created[1][3]
        and s11_created[2][1] == 0x6F97BFD0 and s11_created[2][2] == "AdvancedOptionsDisplay" and "0x21c" in s11_created[2][3]
        and s11_anchored[0][3] == "TeamSetupContainer" and "0x1f8" in s11_anchored[0][1]
        and s11_anchored[1][3] == "MapInfoPaneContainer" and "0x20c" in s11_anchored[1][1]
        and s11_anchored[2][3] == "AdvancedOptionsContainer" and "0x21c" in s11_anchored[2][1],
        "屏 11 CGameChatroom::slot55 (0x6f2bcd60) 三子屏实名与装配对: TeamSetup(+0x1f8→TeamSetupContainer) / MapInfoPane(+0x20c→MapInfoPaneContainer) / AdvancedOptionsDisplay(+0x21c→AdvancedOptionsContainer)",
    )
    check(
        "Q7-2",
        len(s11_mip_w) == 2
        and s11_mip_w[0] == (0x6F2BCFAC, "and", "dword ptr [eax + 0x194], 0xffffff7f")
        and s11_mip_w[1] == (0x6F2BCFB6, "mov", "dword ptr [eax + 0x3a0], 1")
        and find_seq_va(f_s11, [("push", "0"), ("push", "0"), ("mov", "ecx, edi"), ("call", "0x6f09ca50")]) == 0x6F2BD065
        and any(op == "0x6f2e1400" for _, m, op, _ in f_s11 if m == "call"),
        "屏 11 MapInfoPane 初始化尾: and [+0x194],~0x80 @0x6f2bcfac + [+0x3a0]=1 @0x6f2bcfb6 + FUN_6f09ca50(0,0) + FUN_6f2e1400(装图+AdvOpt)",
    )
    check(
        "Q7-3",
        s9_mip_w == [(0x6F2BDCA2, "mov", "dword ptr [eax + 0x180], 0x3dd9999a")]
        and s5_mip_w == [(0x6F2BFEE4, "mov", "dword ptr [eax + 0x180], 0x3d800000")]
        and s8_mip_w == [
            (0x6F2BDF87, "and", "dword ptr [eax + 0x194], 0xffffff7f"),
            (0x6F2BDF91, "mov", "dword ptr [eax + 0x3a0], 1"),
        ],
        "四屏 MapInfoPane 初始化写定案: 屏5 +0x180=0.0625f(0x3d800000)/屏9 +0x180=0.10625f(0x3dd9999a)均留+0x194=0xffff；屏8/11清位7(+0x194=0xff7f)+置+0x3a0=1、不写+0x180；四屏均不写+0x184(留1)",
    )

    sec("Q7 屏 11 CGameChatroom::slot55 三子屏对应表与四屏 MapInfoPane 初始化对比")
    for i in range(3):
        cva, sva, name, store, par = s11_created[i]
        ava, sfield, cont_va, cont_name = s11_anchored[i]
        out_lines.append(f"  子屏{i+1}: '{name}' ({sva:#x}, call@{cva:#x}, parent={par}) -> {store} -> FUN_6f0bd750@{ava:#x}({sfield}+0xb4, '{cont_name}'({cont_va:#x})+0xb4, 1)")
    fmt_w = lambda ws: ", ".join(f"{a:#x}: {m} {op}" for a, m, op in ws) or "-"
    out_lines.append(f"  屏5  CSkirmish::slot55(+0x2ec):              [{fmt_w(s5_mip_w)}]")
    out_lines.append(f"  屏9  CLocalMultiplayerCreate::slot55(+0x1ec): [{fmt_w(s9_mip_w)}]")
    out_lines.append(f"  屏8  CLocalMultiplayerJoin::slot55(+0x1d0):   [{fmt_w(s8_mip_w)}]")
    out_lines.append(f"  屏11 CGameChatroom::slot55(+0x20c):           [{fmt_w(s11_mip_w)}]")

    # =========================================================================
    # Q8: Screen 8 CLocalMultiplayerJoin case 4 (0x6f2dbd00)
    # =========================================================================
    f_lmj_s3 = pe.disasm_func(0x6F2D2140, 120)
    lmj_case4_stub = pe.r32(0x6F2D22B4 + 4 * 4)
    f_c4 = pe.disasm_func(0x6F2DBD00, 180)
    f_c4_clr = pe.disasm_func(0x6F2B15C0, 40)
    f_spd = pe.disasm_func(0x6F2E6350, 60)
    f_stat_wrap = pe.disasm_func(0x6F283400, 40)
    f_stat_dec = pe.disasm_func(0x6F842750, 160)
    f_mapext = pe.disasm_func(0x6F702CD0, 80)

    spd_keys = [
        (0x6F97FF84, "SLOW"),
        (0x6F97FF8C, "NORMAL"),
        (0x6F97FF94, "FAST"),
        (0x6F979CB4, "UNKNOWN"),
    ]
    check(
        "Q8-1",
        lmj_case4_stub == 0x6F2D2254
        and has_exact_seq(f_lmj_s3, [("mov", "ecx, esi"), ("call", "0x6f2dbd00")])
        and find_seq_va(f_c4, [("call", "0x6f2b15c0"), ("mov", "ecx, dword ptr [esi + 0x1c8]"), ("call", "0x6f291ca0"), ("test", "eax, eax"), ("je", "0x6f2dbef5")]) == 0x6F2DBD2E,
        "LMJoin::slot3 跳表 0x6f2d22b4[4]=0x6f2d2254 → FUN_6f2dbd00: 先调清空体 0x6f2b15c0，再 FUN_6f291ca0 取选中项（空则早退保持已清空）",
    )
    check(
        "Q8-2",
        has_exact_seq(
            f_c4_clr,
            [
                ("mov", "ecx, dword ptr [esi + 0x1d0]"),
                ("call", "0x6f2b1530"),
                ("mov", "ecx, dword ptr [esi + 0x1e0]"),
                ("call", "0x6f2b1520"),
                ("mov", "ecx, dword ptr [esi + 0x1d8]"),
                ("push", "0"),
                ("call", "0x6f0aa130"),
                ("mov", "ecx, dword ptr [esi + 0x1dc]"),
                ("push", "0"),
                ("call", "0x6f0aa130"),
            ],
        ),
        "清空体 FUN_6f2b15c0（case4 入口 + case9 删选中行 @0x6f2d53a1 调用）: Clear(MapInfoPane) + Hide(AdvOptDisplay) + SetText(NULL) 写 GameCreatorValue/GameSpeedValue",
    )
    check(
        "Q8-3",
        has_exact_seq(f_c4, [("lea", "ecx, [ebp - 0xba]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f2a2540"), ("mov", "ecx, dword ptr [esi + 0x1d8]"), ("lea", "eax, [ebp - 0x20]"), ("push", "eax"), ("call", "0x6f0aa130")])
        and has_exact_seq(f_c4, [("push", "dword ptr [ebp - 0x113]"), ("mov", "ecx, esi"), ("call", "0x6f2e6350")])
        and all(pe.rstr(va) == s and any(f"{va:#x}" in op for _, _, op, _ in f_spd) for va, s in spd_keys)
        and has_exact_seq(f_spd, [("call", "0x6f090b00"), ("mov", "ecx, dword ptr [esi + 0x1dc]"), ("lea", "eax, [ebp - 0x24]"), ("push", "eax"), ("call", "0x6f0aa130")]),
        "Q8a: GameCreatorValue(+0x1d8) 取 stat+0x8a 经 FUN_6f2a2540 截断(cap 0x10,无格式串)→SetText；GameSpeedValue(+0x1dc) 取 stat+0x31 经 FUN_6f2e6350 用同 FUN_6f2e6440 4 键(SLOW/NORMAL/FAST/UNKNOWN)→SetText",
    )
    check(
        "Q8-4",
        has_exact_seq(f_c4, [("test", "dword ptr [ebp - 0xa4], 0x200"), ("je", "0x6f2dbec1")])
        and has_exact_seq(f_c4, [("xor", "edx, edx"), ("lea", "ecx, [ebp - 0xf0]"), ("call", "0x6f702cd0"), ("test", "eax, eax"), ("je", "0x6f2dbee4"), ("mov", "ecx, dword ptr [esi + 0x1d0]"), ("lea", "eax, [ebp - 0xf0]"), ("push", "eax"), ("call", "0x6f2e74c0")])
        and pe.rstr(0x6FA55F80) == ".w3m"
        and pe.rstr(0x6FA55F78) == ".w3x"
        and has_exact_seq(f_c4, [("push", "dword ptr [ebp - 0x110]"), ("mov", "ecx, dword ptr [esi + 0x1e0]"), ("call", "0x6f2e7510")])
        and all("0x194" not in op for _, _, op, _ in f_c4),
        "Q8b/c: stat+0xa0&0x200 判存档/常图→常图经 FUN_6f702cd0(.w3m/.w3x) 校验 stat+0x54 原始路径→SetMapPath(+0x1d0,不改+0x194)；stat+0x34→SetFlags(+0x1e0, 0x6f2e7510)",
    )
    check(
        "Q8-5",
        has_exact_seq(f_stat_wrap, [("call", "0x6f842750"), ("test", "eax, eax")])
        and has_exact_seq(f_stat_wrap, [("cmp", "byte ptr [esi + 0x31], 2")])
        and has_exact_seq(f_stat_dec, [("lea", "eax, [esi + 0x31]")])
        and has_exact_seq(f_stat_dec, [("lea", "eax, [esi + 0x34]")])
        and has_exact_seq(f_stat_dec, [("push", "0x36"), ("lea", "ebx, [esi + 0x54]")])
        and has_exact_seq(f_stat_dec, [("push", "0x10"), ("lea", "ebx, [esi + 0x8a]")])
        and has_exact_seq(f_stat_dec, [("mov", "dword ptr [esi + 0xa0], eax")]),
        "statString 解码布局 (0x6f283400→0x6f842750, 源=item+0xc→+0x30): +0x31=u8 speed(<=2), +0x34=u32 adv_flags, +0x54=map_path(max 0x36), +0x8a=creator(max 0x10), +0xa0=game_type_flags(0x200=save)",
    )

    sec("Q8 LMJoin case 4 (0x6f2dbd00) 逐句调用链摘要")
    out_lines.append("  0x6f2dbd2e  FUN_6f2b15c0(this)                           -> 清空四件: Clear(+0x1d0), Hide(+0x1e0), SetText(NULL)x2(+0x1d8/+0x1dc)")
    out_lines.append("  0x6f2dbd39  FUN_6f291ca0([esi+0x1c8])                    -> 取选中房间条目 item; NULL 则早退保持清空")
    out_lines.append("  0x6f2dbd6b  FUN_6f283400(&stat[ebp-0x144], item+0xc)     -> 解码 7-bit statString(item+0x3c); 失败则早退保持清空")
    out_lines.append("  0x6f2dbe3d  FUN_6f2a2540(&stat+0x8a, font, w_val-w_lbl, h, buf, 0x10) -> 截断房主名(无格式串)")
    out_lines.append("  0x6f2dbe4c  FUN_6f0aa130([esi+0x1d8], buf)               -> 写 GameCreatorValue")
    out_lines.append("  0x6f2dbe59  FUN_6f2e6350(this, stat+0x31)                -> 查 SLOW/NORMAL/FAST/UNKNOWN 写 GameSpeedValue(+0x1dc)")
    out_lines.append("  0x6f2dbe5e  test [stat+0xa0], 0x200                      -> 非0走存档读图(6f1bb0f0/6f22fb40/6f1c62b0)->SetMapPath; 0走 FUN_6f702cd0(.w3m/.w3x)->SetMapPath(&stat+0x54)")
    out_lines.append("  0x6f2dbef0  FUN_6f2e7510([esi+0x1e0], stat+0x34)         -> 更新 AdvancedOptionsDisplay (==0x648 隐藏, else 显并填7值帧)")

    # =========================================================================
    # Q9: LoadMapInfo (0x6f2b35b0) +0x180 reads & MaxPlayersIcon/MapName/AuthIcon positioning
    # =========================================================================
    c_0025 = pe.rf32(0x6F97B454)
    c_0500 = pe.rf32(0x6F950D88)
    load_bd8a0_vas = [a for a, m, op, _ in f_load if m == "call" and op == "0x6f0bd8a0"]
    load_other_layout = [a for a, m, op, _ in f_load if m == "call" and op in ("0x6f0bd960", "0x6f0bd7c0", "0x6f0bcb50")]
    check(
        "Q9-1",
        find_seq_va(
            f_load,
            [
                ("movss", "xmm0, dword ptr [edi + 0x180]"),
                ("xorps", "xmm1, xmm1"),
                ("ucomiss", "xmm0, xmm1"),
                ("push", "0x301"),
                ("lahf", ""),
                ("test", "ah, 0x44"),
                ("jnp", "0x6f2b3c0d"),
            ],
        )
        == 0x6F2B3B8B
        and find_seq_va(
            f_load,
            [
                ("movss", "xmm0, dword ptr [edi + 0x180]"),
                ("fstp", "dword ptr [esp + 4]"),
                ("movss", "dword ptr [esp], xmm0"),
                ("call", "0x6f2a23d0"),
            ],
        )
        == 0x6F2B3BF5
        and has_exact_seq(f_load, [("lea", "eax, [ebp - 0x3c9d]"), ("push", "eax"), ("lea", "eax, [ebp - 0x524]"), ("push", "eax"), ("call", "0x6f120634")]),
        "LoadMapInfo 两处读 [+0x180] (@0x6f2b3b8b/3bf5): 为 MapDescValue(+0x3f0) 多行截断最大高门——!=0 调 FUN_6f2a23d0(cap 0x301)，==0 直接 SStrCopy，非顶行定位",
    )
    check(
        "Q9-2",
        abs(c_0025 - 0.0025) < 1e-6
        and abs(c_0500 - 0.5) < 1e-6
        and find_seq_va(f_load, [("cmp", "byte ptr [ebp - 0x1e0], 0"), ("je", "0x6f2b3eb0")]) == 0x6F2B3C95
        and has_exact_seq(
            f_load,
            [
                ("addss", "xmm0, dword ptr [0x6f97b454]"),
                ("mov", "eax, dword ptr [ecx]"),
                ("addss", "xmm0, dword ptr [ebp - 0x3dcc]"),
                ("mov", "eax, dword ptr [eax + 0x18]"),
                ("mulss", "xmm0, dword ptr [0x6f950d88]"),
                ("movss", "dword ptr [ebp - 0x3dac], xmm0"),
            ],
        )
        and has_exact_seq(
            f_load,
            [
                ("cmp", "dword ptr [ebp - 0x3db4], 2"),
                ("fadd", "dword ptr [0x6f97b454]"),
                ("mov", "ecx, dword ptr [edi + 0x3bc]"),
                ("mov", "eax, dword ptr [ecx]"),
                ("fstp", "dword ptr [ebp - 0x3db0]"),
                ("movss", "xmm0, dword ptr [ebp - 0x3db0]"),
                ("je", "0x6f2b3d80"),
                ("mulss", "xmm0, dword ptr [0x6f950d88]"),
                ("addss", "xmm0, dword ptr [ebp - 0x3dac]"),
                ("movss", "dword ptr [ebp - 0x3db0], xmm0"),
                ("call", "dword ptr [eax + 0xd4]"),
                ("jmp", "0x6f2b3d96"),
                ("addss", "xmm0, dword ptr [ebp - 0x3dac]"),
                ("movss", "dword ptr [ebp - 0x3db0], xmm0"),
                ("call", "dword ptr [eax + 0xd0]"),
            ],
        ),
        "顶行宽度与 AuthIcon 门 (@0x6f2b3c95..3d90): 空名隐藏 AuthIcon/MaxPlayersIcon；非空算 half_base=0.5*(w_mp+0.0025+w_name)；auth!=2 显示且 shift_x=0.5*(w_auth+0.0025)+half_base；auth==2 隐藏且 shift_x=(w_auth+0.0025)+half_base（无 0.5 乘）",
    )
    check(
        "Q9-3",
        load_bd8a0_vas == [0x6F2B3DDB]
        and len(load_other_layout) == 0
        and has_exact_seq(
            f_load,
            [
                ("movss", "xmm0, dword ptr [edi + 0x3ac]"),
                ("lea", "eax, [edi + 0xb4]"),
                ("xorps", "xmm0, xmmword ptr [0x6f95a590]"),
                ("mov", "ecx, dword ptr [edi + 0x3c0]"),
                ("push", "1"),
                ("sub", "esp, 8"),
                ("add", "ecx, 0xb4"),
                ("movss", "dword ptr [esp + 4], xmm0"),
                ("movss", "xmm0, dword ptr [ebp - 0x3db0]"),
                ("xorps", "xmm0, xmmword ptr [0x6f95a590]"),
                ("movss", "dword ptr [esp], xmm0"),
                ("push", "1"),
                ("push", "eax"),
                ("push", "0"),
                ("call", "0x6f0bd8a0"),
            ],
        )
        and has_exact_seq(
            f_load,
            [
                ("mov", "ecx, dword ptr [edi + 0x3c0]"),
                ("push", "1"),
                ("add", "ecx, 0xb4"),
                ("call", "0x6f0bd630"),
                ("mov", "ecx, dword ptr [edi + 0x3c4]"),
                ("push", "1"),
                ("add", "ecx, 0xb4"),
                ("call", "0x6f0bd630"),
                ("mov", "ecx, dword ptr [edi + 0x3c8]"),
                ("push", "1"),
                ("add", "ecx, 0xb4"),
                ("call", "0x6f0bd630"),
                ("mov", "ecx, dword ptr [edi + 0x3bc]"),
                ("push", "1"),
                ("add", "ecx, 0xb4"),
                ("call", "0x6f0bd630"),
            ],
        )
        and 'SetPoint LEFT, "MaxPlayersIcon", RIGHT, 0.0025, 0.0,' in fdf_mip
        and 'SetPoint LEFT, "MapNameValue", RIGHT, 0.0025, 0.0,' in fdf_mip,
        "顶行唯一布局写 @0x6f2b3ddb: FUN_6f0bd8a0(MaxPlayersIcon+0xb4, from=0 TL, rel=pane+0xb4, to=1 TOP, x=-shift_x, y=-[edi+0x3ac](-0.002f), inv=1) + bd630(1)×4；MapNameValue/AuthIcon 靠 FDF SetPoint LEFT→RIGHT(0.0025,0) 级联",
    )

    sec("Q9 LoadMapInfo (0x6f2b35b0) [+0x180] 与顶行定位实参表")
    out_lines.append("  [+0x180] 消费 @0x6f2b3b8b/0x6f2b3bf5: MapDescValue(+0x3f0) 多行截断最大高；!=0 -> FUN_6f2a23d0(src, font, max_h=[+0x180], w=MapDescValue.w, font_h, dst, 0x301)；==0 -> SStrCopy(0x6f120634)")
    out_lines.append("  顶行门控 @0x6f2b3c95: MapName 串空 -> vt+0xd0 隐藏 AuthIcon(+0x3bc)/MaxPlayersIcon(+0x3c0)，跳过定位；非空 ->")
    out_lines.append("    half_base = (w_MaxPlayersIcon + 0.0025(0x3b23d70a) + w_MapNameText) * 0.5(0x3f000000)")
    out_lines.append("    auth_status([ebp-0x3db4]) != 2: shift_x = 0.5*(w_AuthIcon + 0.0025) + half_base; Show AuthIcon(vt+0xd4)")
    out_lines.append("    auth_status([ebp-0x3db4]) == 2: shift_x = (w_AuthIcon + 0.0025) + half_base;     Hide AuthIcon(vt+0xd0)")
    out_lines.append("    0x6f2b3ddb  FUN_6f0bd8a0  this=MaxPlayersIcon(+0x3c0)+0xb4, from=0(TOPLEFT), rel=pane+0xb4, to=1(TOP), x=-shift_x, y=-[edi+0x3ac](-0.002f), inv=1")
    out_lines.append("    0x6f2b3e70/3e83/3e96/3ea9 FUN_6f0bd630(1) x4: MaxPlayersIcon / MaxPlayersValue / MapNameValue / AuthIcon")
    out_lines.append("    无 FUN_6f0bcb50 / FUN_6f0bd960 / FUN_6f0bd7c0；MapNameValue/AuthIcon/MaxPlayersValue 由 MapInfoPane.fdf 静态锚链定位")

    # =========================================================================
    # Q10: statString 7-bit unencode + layout (0x6f83ff40/6f842750/6f841bf0) + selection/event6
    # =========================================================================
    f_unenc = pe.disasm_func(0x6F83FF40, 80)
    f_enc_body = pe.disasm_func(0x6F841BF0, 60)
    f_ru8 = pe.disasm_func(0x6F04D3B0, 30)
    f_ru32 = pe.disasm_func(0x6F04D4F0, 30)
    f_ru16 = pe.disasm_func(0x6F04D420, 30)
    f_getsel = pe.disasm_func(0x6F291CA0, 80)
    f_getidx = pe.disasm_func(0x6F291C20, 60)
    f_selrow = pe.disasm_func(0x6F29CED0, 80)
    f_ev6 = pe.disasm_func(0x6F28DDB0, 50)
    ev6_callers = pe.find_rel32_refs(0xE8, 0x6F28DDB0)

    check(
        "Q10-1",
        has_exact_seq(f_unenc, [("test", "bl, 7"), ("jne", "0x6f83ff6b"), ("mov", "dl, al"), ("shr", "dl, 1")])
        and has_exact_seq(f_unenc, [("cmp", "esi, 0x68"), ("jae", "0x6f83ffab")])
        and has_exact_seq(f_unenc, [("cmp", "ebx, 0x80")])
        and has_exact_seq(f_ru8, [("push", "1"), ("push", "dword ptr [esi + 0x14]"), ("call", "0x6f04d310")])
        and has_exact_seq(f_ru32, [("push", "4"), ("push", "dword ptr [esi + 0x14]"), ("call", "0x6f04d310")])
        and has_exact_seq(f_ru16, [("push", "2"), ("push", "dword ptr [esi + 0x14]"), ("call", "0x6f04d310")]),
        "7-bit 解码 0x6f83ff40(入<=0x7f,出<=0x68) + 顺序读原语 6f04d3b0(1B)/6f04d4f0(4B)/6f04d420(2B) 逐位确认",
    )
    check(
        "Q10-2",
        has_exact_seq(
            f_stat_dec,
            [
                ("lea", "eax, [esi + 0x31]"),
                ("mov", "dword ptr [ebp - 0x84], 0"),
                ("push", "eax"),
                ("lea", "ecx, [ebp - 0x98]"),
                ("call", "0x6f04d3b0"),
                ("lea", "eax, [esi + 0x34]"),
                ("push", "eax"),
                ("lea", "ecx, [ebp - 0x98]"),
                ("call", "0x6f04d4f0"),
            ],
        )
        and has_exact_seq(
            f_enc_body,
            [
                ("movzx", "eax, byte ptr [esi + 1]"),
                ("push", "eax"),
                ("call", "0x6f04dfa0"),
                ("push", "dword ptr [esi + 4]"),
                ("mov", "ecx, edi"),
                ("call", "0x6f04e1d0"),
            ],
        ),
        "Q10a 编解码双向铁证: 明文 byte0=u8 speed([+0x31])、bytes1..4=u32 adv_flags([+0x34]) 分开读写（无 and~3/shr 位剥离，故 NORMAL(1) 局 [+0x34] 可直接 ==0x648）",
    )
    check(
        "Q10-3",
        has_exact_seq(f_stat_dec, [("lea", "eax, [esi + 0x38]"), ("push", "eax"), ("lea", "ecx, [ebp - 0x98]"), ("call", "0x6f04d420"), ("lea", "eax, [esi + 0x3a]"), ("push", "eax"), ("lea", "ecx, [ebp - 0x98]"), ("call", "0x6f04d420"), ("lea", "eax, [esi + 0x3c]"), ("push", "eax"), ("lea", "ecx, [ebp - 0x98]"), ("call", "0x6f04d4f0"), ("push", "0x36"), ("lea", "ebx, [esi + 0x54]")])
        and has_exact_seq(f_stat_dec, [("push", "0x10"), ("lea", "ebx, [esi + 0x8a]")])
        and has_exact_seq(f_stat_dec, [("mov", "eax, dword ptr [edi + 0xb0]"), ("mov", "dword ptr [esi + 0x9c], eax"), ("dec", "eax"), ("cmp", "eax, 0xf"), ("ja", "0x6f8428e8"), ("mov", "eax, dword ptr [edi + 0xb4]"), ("mov", "dword ptr [esi + 0xa0], eax")]),
        "Q10b: map_path(+0x54,cap 0x36) 自明文偏移13起顺序读 cstr，creator(+0x8a,cap 0x10) 紧随其后；game_type_flags(+0xa0) 直接拷自 GameInfoBlock [edi+0xb4]（非 statString）",
    )
    check(
        "Q10-4",
        has_exact_seq(f_getsel, [("mov", "esi, dword ptr [ecx + 0x1f4]"), ("test", "esi, esi"), ("je", "0x6f291cf7"), ("mov", "esi, dword ptr [esi + 0xc]")])
        and has_exact_seq(f_getidx, [("cmp", "dword ptr [edx + 0x1fc], 0"), ("je", "0x6f291c8e")])
        and ev6_callers == [0x6F29CF4D]
        and has_exact_seq(f_ev6, [("push", "6"), ("call", "0x6f0566d0")])
        and has_exact_seq(f_selrow, [("test", "edi, edi"), ("js", "0x6f29cf52"), ("cmp", "edi, dword ptr [ecx + 0x1f0]"), ("jge", "0x6f29cf52")])
        and has_exact_seq(f_selrow, [("cmp", "dword ptr [ebp + 0xc], 0"), ("pop", "esi"), ("pop", "ebx"), ("je", "0x6f29cf52"), ("call", "0x6f28ddb0")]),
        "Q10c: FUN_6f291ca0 读节点指针 [+0x1f4]->[+0xc]（下标缓存 [+0x1f8]/脏标 [+0x1fc]）；事件6通知 FUN_6f28ddb0 全 .text 唯一调用站=SelectRow(0x6f29ced0) @0x6f29cf4d（0<=idx<count 且 notify!=0 时触发，idx=-1 不触发）",
    )

    sec("Q10 statString 解码布局 (0x6f842750 / 0x6f841bf0) 与选择通知链")
    out_lines.append("  7-bit 解码 FUN_6f83ff40(入 max 0x7f, 出 max 0x68): 每 8 字节首字节 mask>>1 存后续 7 字节 bit0")
    out_lines.append("  明文顺序 (双向 0x6f841bf0 写 / 0x6f842750 读):")
    out_lines.append("    [0]     u8   -> stat+0x31 (speed: 0=SLOW/1=NORMAL/2=FAST; FUN_6f283400 校验 <=2)")
    out_lines.append("    [1..4]  u32  -> stat+0x34 (adv_flags: 无位剥离，直接传 SetFlags 0x6f2e7510 判 ==0x648)")
    out_lines.append("    [5..6]  u16  -> stat+0x38 (map_width)  |  [7..8] u16 -> stat+0x3a (map_height)  |  [9..12] u32 -> stat+0x3c (map_crc)")
    out_lines.append("    [13..]  cstr -> stat+0x54 (map_path, cap 0x36)  |  next cstr -> stat+0x8a (creator, cap 0x10)")
    out_lines.append("    next    u8   -> stat+0x30  |  opt 20B -> stat+0x40..0x54 (SHA-1; 缺则清零，尾须 cursor==len)")
    out_lines.append("  GameInfoBlock (item+0xc) 直拷: [0..0x20]->game_name, [0x20..0x30]->pwd, [0xb0]->stat+0x9c(slots 1..16), [0xb4]->stat+0xa0(game_type_flags, 0x200=save)")
    out_lines.append("  选择状态: CListBoxWar3 +0x1f4=选中节点(FUN_6f291ca0 返 [node+0xc]), +0x1f8=选中下标缓存, +0x1fc=下标脏标; SelectRow(0x6f29ced0) @0x6f29cf4d 唯一触发 FUN_6f28ddb0(事件6->LMJoin case4)")

    # =========================================================================
    # Q11: FUN_6f2a2540 truncate + ellipsis helper (full statement verification)
    # =========================================================================
    f_trunc = pe.disasm_func(0x6F2A2540, 160)
    f_u8next = pe.disasm_func(0x6F050150, 10)
    f_u8prev = pe.disasm_func(0x6F050190, 10)
    f_u8step = pe.disasm_func(0x6F050160, 30)
    check(
        "Q11-1",
        find_seq_va(f_trunc, [("mov", "ebx, ecx"), ("mov", "esi, edx"), ("push", "edi"), ("mov", "edi, dword ptr [ebp + 0x10]"), ("mov", "dword ptr [ebp - 0x20c], edi"), ("test", "ebx, ebx"), ("je", "0x6f2a268e"), ("cmp", "byte ptr [ebx], 0"), ("je", "0x6f2a268e")]) == 0x6F2A2555
        and has_exact_seq(f_trunc, [("call", "0x6f2a2300"), ("lea", "eax, [ebp - 0x204]"), ("push", "eax"), ("call", "0x6f1206e2")])
        and has_exact_seq(f_trunc, [("movss", "xmm0, dword ptr [ebp + 8]"), ("mov", "edx, ebx"), ("push", "eax"), ("sub", "esp, 8"), ("mov", "ecx, esi"), ("movss", "dword ptr [esp + 4], xmm0"), ("movss", "xmm0, dword ptr [ebp + 0xc]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f17fa90"), ("xor", "esi, esi"), ("test", "eax, eax"), ("je", "0x6f2a268e")]),
        "Q11a/b: 签名 (ecx=src, edx=font, [ebp+8]=max_w, [+0xc]=font_h, [+0x10]=dst, [+0x14]=cap) void RET 0x10；空串或 FUN_6f17fa90 返 fit_chars==0 均写 dst[0]=0 早退",
    )
    check(
        "Q11-2",
        has_exact_seq(f_u8next, [("push", "1"), ("inc", "edx"), ("call", "0x6f050160")])
        and has_exact_seq(f_u8prev, [("push", "-1"), ("call", "0x6f050160")])
        and has_exact_seq(f_u8step, [("and", "al, 0xc0"), ("cmp", "al, 0x80"), ("jne", "0x6f050183"), ("add", "edx, esi")])
        and has_exact_seq(f_trunc, [("cmp", "dword ptr [ebp - 0x208], esi"), ("jle", "0x6f2a2671")])
        and has_exact_seq(f_trunc, [("push", "dword ptr [ebp + 0x14]"), ("push", "ebx"), ("push", "edi"), ("call", "0x6f120634")]),
        "Q11b/c: FUN_6f050150/6f050190→6f050160 跳过 UTF-8 续字节 (b&0xc0==0x80) 逐码点进/退；stripped_len([ebp-0x208])<=fit_bytes(esi) 走不截断支 Ordinal_501(dst,src,cap)",
    )
    check(
        "Q11-3",
        pe.rstr(0x6F974F6C) == "..."
        and has_exact_seq(
            f_trunc,
            [
                ("mov", "eax, dword ptr [ebp + 0x14]"),
                ("cmp", "esi, eax"),
                ("jl", "0x6f2a261e"),
                ("lea", "esi, [eax - 1]"),
                ("push", "esi"),
                ("push", "ebx"),
                ("push", "edi"),
                ("call", "0x6f771a66"),
                ("mov", "byte ptr [edi + esi], 0"),
            ],
        )
        and has_exact_seq(
            f_trunc,
            [
                ("call", "0x6f050190"),
                ("mov", "esi, eax"),
                ("mov", "byte ptr [edi + esi], 0"),
                ("dec", "esi"),
                ("test", "esi, esi"),
                ("jle", "0x6f2a264e"),
                ("inc", "ebx"),
                ("cmp", "ebx, 3"),
                ("jl", "0x6f2a2634"),
                ("push", "0x7fffffff"),
                ("push", "0x6f974f6c"),
                ("push", "edi"),
                ("call", "0x6f12063a"),
            ],
        ),
        "Q11c/d/e: 截断支先钳 fit_bytes=min(fit_bytes, cap-1)→memcpy+NUL→退位环至多退 3 个 UTF-8 码点(esi<=0 止)→无条件 Ordinal_503(dst, '...'@0x6f974f6c, 0x7fffffff) 拼接；返回 void",
    )

    sec("Q11 FUN_6f2a2540 逐句语义表（0x6f2a2540..0x6f2a26a1）")
    out_lines.append("  签名: void __fastcall FUN_6f2a2540(ecx=src, edx=font, [ebp+8]=max_w, [+0xc]=font_h, [+0x10]=dst, [+0x14]=dst_cap) RET 0x10")
    out_lines.append("  1) @0x6f2a2563: src==NULL || src[0]==0 -> dst[0]=0 早退 (@0x6f2a268e)")
    out_lines.append("  2) @0x6f2a258a: FUN_6f2a2300 剥色码(flags=0x600)入 [ebp-0x204](cap 0x200) -> [ebp-0x208]=SStrLen(stripped)")
    out_lines.append("  3) @0x6f2a25d8: fit_chars=FUN_6f17fa90(font, src, font_h, max_w, SStrLen(src), &used_w, 0.0f, 0x800); ==0 -> dst[0]=0 早退")
    out_lines.append("  4) @0x6f2a25f4: 循环 fit_chars 次调 FUN_6f050150(UTF-8 前进1码点) 得 fit_bytes(esi); ==0 -> dst[0]=0 早退")
    out_lines.append("  5) @0x6f2a260c: 若 stripped_len([ebp-0x208]) <= fit_bytes(esi) -> @0x6f2a2676 Ordinal_501(dst, src, dst_cap) 原样拷贝返回")
    out_lines.append("  6) @0x6f2a2614: 否则若 fit_bytes >= dst_cap 则 fit_bytes = dst_cap - 1 -> @0x6f2a2621 memcpy(dst, src, fit_bytes) + dst[fit_bytes]=0")
    out_lines.append("  7) @0x6f2a262d: dec esi; 若 esi>0 循环 ebx=0..2: esi=FUN_6f050190(UTF-8 退至码点首字节), dst[esi]=0, dec esi, esi<=0 提前停（至多裁 3 码点）")
    out_lines.append("  8) @0x6f2a2659: Ordinal_503(dst, '...'@0x6f974f6c, 0x7fffffff) 无界拼接省略号返回（无返回值）")

    passed = sum(1 for _, ok, _ in results if ok)
    total = len(results)
    header = [
        "# E-0331 增补零桥真字节取证摘要（Q1–Q11：CMapInfoPane 布局逐句 / +0x184 定性 / bd750 / AdvOptDisplay 闭未决② / 屏11三子屏 / LMJoin case4 / LoadMapInfo 顶行 / statString 与截断体）",
        f"# Game.dll sha256: {pe.sha256}",
        f"# RESULT: {passed}/{total} PASS",
        "",
    ]
    for tag, ok, detail in results:
        header.append(f"[{'PASS' if ok else 'FAIL'}] {tag}: {detail}")

    text = "\n".join(header + out_lines) + "\n"
    if passed != total:
        for tag, ok, detail in results:
            if not ok:
                print(f"  FAIL {tag}: {detail}")
        sys.exit(1)

    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)

    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"E-0331b probe: {passed}/{total} PASS, summary sha256={h}")


if __name__ == "__main__":
    main()

