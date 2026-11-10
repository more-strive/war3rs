#!/usr/bin/env python3
"""E-0051：FDF INHERITS 施加函数体取证——33 槽全解（23 址本地定界 + 全槽语义提取）。

前情（查库结论）：
  - E-0027 已证施加入口 FUN_6f07aae0 → 每类型虚分发表 PTR_FUN_6fb66028[33 槽]；
    槽序与 E-0015/E-0030 的 33 型注册序同序（E-0050 表 H 实读）。
  - E-0050 job-e50b：33 址批量反编译仅 10 得伪码；e50d 证余 23 址 Ghidra
    not_in_procedure（未建函数、字节在档）；analyze_function 探针（本窗）同判
    「No procedure exists」——共享桥无法建函数。
  - 本窗校准基准：job-e51a 拿到 10 已定义施加体 + 10 helper 的精确 body ranges。

做法（零桥，本地）：
  1. 复用解码器族谱（E-0034 基座含 E-0044 增补 → E-0035 前缀扩展 → E-0049
     fs/lock/rep/shld 族并集），本探针再加 thunk/边界判定；未覆盖字节报错不猜。
  2. 定界算法：线性解码；ret+CC/90 填充、CC 段、下一定界锚（已知槽/断言簇头）
     为函数尾；≤6 条内无条件 jmp rel 且未见 ret 视为 thunk 穿透（BUTTON 12B
     实证形态）。用 10 已知 ranges 校准：算法复现失败即断言炸出。
  3. 语义提取：寄存器传播（ECX=目标 T / EDX=模板 S 初值，与 e50b 伪码
     in_ECX/in_EDX 一致）→ 字段拷贝对；E8 直调目标分类（他槽施加/helper/IAT）；
     .rdata 立即数串解析；Ordinal_401(file,line) 源锚。
  4. 拷贝提取器先在 10 已知槽上与 e50b 伪码的赋值语句互证后再用于 23 槽。

输出：evidence/summaries/e0051-inherits-apply.txt（确定性，无时间戳）。
用法：python -I evidence/parsers/probe_e0051_inherits_apply.py
"""

import hashlib
import json
import re
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # E-0050 编码纪律坑
sys.path.insert(0, str(Path(__file__).resolve().parent))

from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as p49  # noqa: E402  (decode_one46 = E-0049 解码器并集)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0051-inherits-apply.txt"
DISASM = ROOT / "evidence" / "summaries" / "e0051-apply-disasm.txt"
E50B = ROOT / "evidence" / "raw" / "out-20261110095921-e50b-inherits-apply-41j5.json"
E51A = ROOT / "evidence" / "raw" / "out-20261110123243-e51a-calib-5u1g.json"
E51B = ROOT / "evidence" / "raw" / "out-20261110124808-e51b-helpers-t3va.json"
E50C = ROOT / "evidence" / "raw" / "out-20261110095928-e50c-factories-e57j.json"

SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 33 槽（E-0050 表 H 槽序 = E-0015/E-0030 33 型注册序）
SLOTS = [
    ("BASE", 0x6F06E990), ("FRAME", 0x6F06EA10), ("CONTROL", 0x6F080100),
    ("BUTTON", 0x6F080E30), ("SPRITE", 0x6F0810C0), ("MESSAGE", 0x6F0812F0),
    ("TEXT", 0x6F082160), ("BACKDROP", 0x6F0829F0), ("TEXTBUTTON", 0x6F084280),
    ("CHECKBOX", 0x6F084520), ("EDITBOX", 0x6F084BF0), ("SLIDER", 0x6F085B00),
    ("SCROLL", 0x6F085FC0), ("SCROLLBAR", 0x6F086550), ("RADIOGROUP", 0x6F0879C0),
    ("LISTBOXITEM", 0x6F088050), ("LISTBOX", 0x6F089210), ("STATUSBAR", 0x6F08A380),
    ("HIGHLIGHT", 0x6F08A890), ("MODEL", 0x6F08B050), ("DIALOG", 0x6F08B3D0),
    ("MENU", 0x6F08BB30), ("POPUPMENU", 0x6F08C540), ("CHATDISPLAY", 0x6F08CA00),
    ("TEXTAREA", 0x6F08D2E0), ("LISTBUTTON", 0x6F08D4A0), ("SIMPLETOP", 0x6F08D610),
    ("SIMPLEFRAME", 0x6F06EB80), ("SIMPLEGRID", 0x6F08D790), ("SIMPLEBUTTON", 0x6F08DC20),
    ("SIMPLECHECKBOX", 0x6F08DF20), ("SIMPLESTATUSBAR", 0x6F08E090),
    ("SIMPLEMESSAGEFRAME", 0x6F08E5C0),
]

# 断言簇头（E-0016 decompile_all 区间起点，已定义函数）= 30..32 号槽的上界
CLUSTER_HEAD = 0x6F08E670

BYTE_RE = re.compile(r"^(al|cl|dl|bl)$")
REG_RE = re.compile(r"^(eax|ecx|edx|ebx|esi|edi|ebp|esp)$")
MEM_RE = re.compile(r"^\[([a-z]{3})(?:([+-])(0x[0-9a-f]+))?\]$")
XMM_RE = re.compile(r"^xmm(\d)$")


def mem_parts(op):
    m = MEM_RE.match(op)
    if not m:
        return None
    off = int(m.group(3), 16) if m.group(3) else 0
    if m.group(2) == "-":
        off = -off
    return m.group(1), off


def canon(r):
    return {"al": "eax", "cl": "ecx", "dl": "edx", "bl": "ebx"}.get(r, r)


class Probe:
    def __init__(self):
        self.data = GAME.read_bytes()
        dig = hashlib.sha256(self.data).hexdigest()
        assert dig == SHA, "Game.dll 哈希不符: %s" % dig
        self.pe = Pe(GAME)
        self.vaddr, self.raddr, self.rsize = self.pe.text_span()
        self.blob = self.data[self.raddr:self.raddr + self.rsize]
        self.iat = {}
        for dll, items in self.pe.imports():
            for kind, key, slot_va in items:
                nm = "%s!#%d" % (dll, key) if kind == "ord" else "%s!%s" % (dll, key)
                self.iat[slot_va] = nm
        # 已知 body ranges（job-e51a）
        self.known = {}
        j = json.loads(E51A.read_text(encoding="utf-8"))
        for r in j["results"][1:]:
            addr = r["call"]["args"]["procedure"].lower()
            d = json.loads([c for c in r["result"]["content"] if c.get("text")][0]["text"])
            body = d["normalized_result"]["body"]
            self.known[addr] = [(x["start"].lower(), x["end"].lower()) for x in body["ranges"]]
        # e51b helper 伪码（本窗 job）
        self.helpers = {}
        jb2 = json.loads(E51B.read_text(encoding="utf-8"))
        for r in jb2["results"][1:]:
            addr = r["call"]["args"]["procedure"].lower()
            res = r["result"]
            txt = ""
            for c in res.get("content", []):
                if isinstance(c, dict) and c.get("text"):
                    txt = c["text"]
                    break
            if res.get("isError") or not txt:
                self.helpers[addr] = None
                continue
            d = json.loads(txt)
            nr = d.get("normalized_result")
            self.helpers[addr] = nr if isinstance(nr, str) else None
        # e50c 34 工厂伪码
        self.factories = {}
        jc = json.loads(E50C.read_text(encoding="utf-8"))
        dc = json.loads([c for c in jc["results"][1]["result"]["content"] if c.get("text")][0]["text"])
        for it in dc["normalized_result"]["items"]:
            self.factories[it["address"].lower()] = it.get("pseudocode") or ""
        # e50b 伪码（10 已知槽互证用）
        self.pseudo = {}
        jb = json.loads(E50B.read_text(encoding="utf-8"))
        d = json.loads([c for c in jb["results"][1]["result"]["content"] if c.get("text")][0]["text"])
        for it in d["normalized_result"]["items"]:
            if it["status"] == "ok":
                self.pseudo[it["address"].lower()] = it["pseudocode"]

    def va2off(self, va):
        return va - self.pe.image_base - self.vaddr + 0  # .text 内偏移

    def is_text(self, va):
        return self.pe.image_base + self.vaddr <= va < self.pe.image_base + self.vaddr + self.rsize

    def rstr(self, va):
        """立即数若指向可读 C 串则返回串（限 64B 可打印）。"""
        try:
            o = self.pe.off(va - self.pe.image_base)
        except ValueError:
            return None
        e = self.data.find(b"\0", o, o + 256)
        if e < 0:
            return None
        s = self.data[o:e]
        if not s or len(s) > 64:
            return None
        if not all(32 <= ch < 127 for ch in s):
            return None
        return s.decode("ascii")

    # ---- 定界 ----
    def sweep(self, start_va, bound_va, limit=4000):
        """线性解码。返回 (insns, ranges, notes)。
        ranges: [(start,end)]；jmp+填充对齐冷块产生续段（SIMPLEFRAME 实证形态）；
        守卫+尾派发（jmp 槽址）不穿透——那是被调函数体，只记边。"""
        insns, ranges, notes = [], [], []
        cur = start_va
        ranges.append([cur, cur])
        total = 0
        while total < limit:
            off = cur - self.pe.image_base - self.vaddr
            if off < 0 or off >= len(self.blob):
                notes.append("越出 .text @0x%x" % cur)
                break
            if bound_va and cur >= bound_va:
                notes.append("达上界 0x%x 截断" % bound_va)
                break
            # 范围间断点：CC 填充（前指令为 jmp 且恢复点 16B 对齐＝冷块间隔→续段；否则=函数尾）
            if self.blob[off] == 0xCC and insns:
                last = insns[-1][2]
                if last == "jmp":
                    joff = off
                    while joff < len(self.blob) and self.blob[joff] == 0xCC:
                        joff += 1
                    resume = self.pe.image_base + self.vaddr + joff
                    if resume % 16 == 0 and not (bound_va and resume >= bound_va):
                        notes.append("冷块间隔 CC@0x%x..0x%x" % (cur, resume - 1))
                        cur = resume
                        ranges.append([cur, cur])
                        continue
                break
            try:
                n, mnem, args = p49.decode_one46(self.blob, off, cur)
            except Exception as e:
                notes.append("Undecodable@0x%x: %s" % (cur, e))
                break
            insns.append((cur, self.blob[off:off + n].hex(" "), mnem, args))
            total += 1
            nxt = cur + n
            ranges[-1][1] = cur + n - 1
            # 尾判定
            if mnem == "ret":
                if bound_va and nxt >= bound_va:
                    break
                noff = nxt - self.pe.image_base - self.vaddr
                if noff < len(self.blob) and self.blob[noff] in (0xCC, 0x90):
                    break
                if noff + 2 < len(self.blob) and self.blob[noff:noff + 3] == b"\x55\x8b\xec":
                    break
            # 多字节 nop 填充（8d 9b/8d a4/0f 1f/90）＝冷块对齐间隔；
            # 校准判据：jmp 目标越过填充且 16B 对齐才分段（SIMPLEFRAME 两案钉死）
            if mnem == "jmp" and re.match(r"^0x[0-9a-f]+$", args):
                tgt = int(args, 16)
                noff = nxt - self.pe.image_base - self.vaddr
                if (0 <= noff < len(self.blob) and self.blob[noff] in (0x90, 0x8D, 0x0F)
                        and tgt > nxt and tgt % 16 == 0 and not (bound_va and tgt >= bound_va)):
                    notes.append("冷块间隔 nop 0x%x..0x%x" % (nxt, tgt - 1))
                    cur = tgt
                    ranges.append([cur, cur])
                    continue
            cur = nxt
        return insns, [tuple(r) for r in ranges], notes

    def thunk_name(self, va):
        """call 目标若是 FF 25 导入桩 → 导入名。
        本档双形态实证（4 锚 Ghidra 互证）：disp32 或为相对位移（va+6+rel 落 IAT），
        或为 IAT 槽绝对 VA（本档 731/785 个 thunk 属后者）。两种解释都试，落 IAT 者为准。"""
        if not self.is_text(va):
            return None
        off = va - self.pe.image_base - self.vaddr
        if off + 6 > len(self.blob):
            return None
        if self.blob[off:off + 2] == b"\xff\x25":
            rel = struct.unpack_from("<i", self.blob, off + 2)[0]
            for slot in (va + 6 + rel, rel & 0xFFFFFFFF):
                nm = self.iat.get(slot)
                if nm:
                    return nm
            return "thunk?0x%x" % va
        return None

    # ---- 语义 ----
    def extract(self, insns, slot_addr):
        regs = {"ecx": "T", "edx": "S"}  # e50b 伪码 in_ECX/in_EDX；函数头 mov esi,edx / mov edi,ecx 由传播覆盖
        pending = {}   # reg -> (src_off, width)
        pending_x = {}  # xmmN -> src_off
        copies = []    # (width, src_off, dst_off)
        calls = []     # (va, target_desc)
        strs = []      # (va, string)
        anchors = []   # (va, file, line)
        edges = []     # (va, target_slot_addr, kind)  kind=call|tail(jmp/jcc 槽址)
        push_imm = []

        def role_off(reg):
            """寄存器的 (角色, 基偏移)；值或为 'S'/'T' 或派生指针元组。"""
            v = regs.get(reg)
            if v in ("S", "T"):
                return v, 0
            if isinstance(v, tuple):
                return v
            return None, None

        for va, hx, mnem, args in insns:
            a = [x.strip() for x in args.split(",")] if args else []
            if mnem == "add" and len(a) == 2 and REG_RE.match(a[0]) and re.match(r"^0x[0-9a-f]+$", a[1]):
                r = a[0]
                r0, o0 = role_off(r)
                if r0 in ("S", "T"):
                    regs[r] = (r0, o0 + int(a[1], 16))  # add reg,imm = 指针推进
                else:
                    regs[r] = None
                pending.pop(r, None)
                continue
            if mnem == "lea" and len(a) == 2 and REG_RE.match(a[0]):
                r = a[0]
                mp = mem_parts(a[1])
                pending.pop(r, None)
                if mp:
                    base, off = mp
                    r0, o0 = role_off(base)
                    if r0 in ("S", "T"):
                        regs[r] = (r0, o0 + off)  # 派生指针 (角色, 基偏移)，链式折叠
                    else:
                        regs[r] = None
                else:
                    regs[r] = None
                continue
            if mnem in ("mov", "movdqu") and len(a) == 2:
                dst, src = a
                if XMM_RE.match(dst):
                    mp = mem_parts(src)
                    if mp:
                        base, off = mp
                        r0, o0 = role_off(base)
                        if r0 == "S":
                            pending_x[dst] = o0 + off
                    else:
                        pending_x.pop(dst, None)
                    continue
                if XMM_RE.match(src):
                    mp = mem_parts(dst)
                    if mp:
                        base, off = mp
                        r0, o0 = role_off(base)
                        if r0 == "T" and src in pending_x:
                            copies.append((16, pending_x.pop(src), o0 + off))
                    continue
                if REG_RE.match(dst):
                    r = dst
                    if REG_RE.match(src):
                        regs[r] = regs.get(src)
                        pending.pop(r, None)
                    elif re.match(r"^-?(0x[0-9a-f]+)$", src):
                        v = int(src, 16)
                        s = self.rstr(v) if 0x6F940000 <= v < 0x6FC00000 else None
                        if s:
                            strs.append((va, s))
                        pending[r] = ("imm", v)
                    else:
                        mp = mem_parts(src)
                        pending.pop(r, None)
                        if mp:
                            base, off = mp
                            r0, o0 = role_off(base)
                            if r0 == "S":
                                pending[r] = (o0 + off, 4)
                elif BYTE_RE.match(dst):
                    r = canon(dst)
                    pending.pop(r, None)
                    mp = mem_parts(src)
                    if mp:
                        base, off = mp
                        r0, o0 = role_off(canon(base))
                        if r0 == "S":
                            pending[r] = (o0 + off, 1)
                else:
                    mp = mem_parts(dst)
                    if mp:
                        base, off = mp
                        r0, o0 = role_off(base)
                        if r0 == "T":
                            srcreg = canon(src) if BYTE_RE.match(src) else src
                            if REG_RE.match(src) or BYTE_RE.match(src):
                                p = pending.get(srcreg)
                                if isinstance(p, tuple) and isinstance(p[0], int):
                                    copies.append((4 if REG_RE.match(src) else 1, p[0], o0 + off))
            elif mnem == "push":
                m = re.match(r"^-?(0x[0-9a-f]+)$", args)
                if m:
                    v = int(m.group(1), 16)
                    s = self.rstr(v) if 0x6F940000 <= v < 0x6FC00000 else None
                    push_imm.append((va, v, s))
                else:
                    push_imm.append((va, None, None))
            elif mnem == "call":
                for cr in ("eax", "ecx", "edx"):
                    pending.pop(cr, None)
                    regs[cr] = None
                if args.startswith("0x"):
                    tgt = int(args, 16)
                    tn = self.thunk_name(tgt)
                    if tn:
                        calls.append((va, tn))
                        if tn.endswith("!#401"):
                            fname = line = None
                            for pv, v, s in reversed(push_imm[-4:]):
                                if s and (s.endswith(".cpp") or s.endswith(".h")) and fname is None:
                                    fname = s
                                elif v is not None and v < 0x10000 and line is None and fname is not None:
                                    line = v
                            if fname and line is not None:
                                anchors.append((va, fname, line))
                    else:
                        calls.append((va, tgt))
                        if tgt in slot_addr:
                            edges.append((va, tgt, "call"))
                elif args.startswith("[0x"):
                    slot = int(args[3:-1], 16)
                    calls.append((va, self.iat.get(slot, "IAT?0x%x" % slot)))
                else:
                    calls.append((va, "reg:" + args))
            elif mnem in ("jmp",) or (mnem.startswith("j") and len(mnem) > 1):
                m = re.match(r"^0x[0-9a-f]+$", args or "")
                if m:
                    tgt = int(args, 16)
                    if tgt in slot_addr and tgt != va:
                        edges.append((va, tgt, "tail:" + mnem))
        return {"copies": copies, "calls": calls, "strs": strs, "anchors": anchors, "edges": edges}

    def pseudo_copies(self, addr):
        """从 e50b 伪码抽 `*(T*)(in_ECX + X) = *(T*)(in_EDX + Y)` 赋值对（互证基准）。"""
        pc = self.pseudo.get(addr, "")
        out = []
        pat = (r"\*\(\s*\w+\d*\s*\*\s*\)\(\s*in_ECX \+ (0x[0-9a-f]+|\d+)\s*\)"
               r"\s*=\s*\*\(\s*\w+\d*\s*\*\s*\)\(\s*in_EDX \+ (0x[0-9a-f]+|\d+)\s*\)")
        for m in re.finditer(pat, pc):
            out.append((int(m.group(1), 0), int(m.group(2), 0)))
        return out


def main():
    p = Probe()
    slot_addr = {a for _, a in SLOTS}
    addr2name = {a: n for n, a in SLOTS}
    pseudo_by_int = {int(k, 16): v for k, v in p.pseudo.items()}
    known_by_int = {int(k, 16): v for k, v in p.known.items()}

    # 定界上界：下一个更大的已知锚（槽址或断言簇头）
    anchors = sorted(slot_addr | {CLUSTER_HEAD})

    def bound_of(va):
        for a in anchors:
            if a > va:
                return a
        return None

    lines = []
    dis = []
    emit = lines.append

    emit("# E-0051：INHERITS 施加函数体 33 槽本地定界与语义提取")
    emit("# 目标：Game.dll sha256 %s" % SHA)
    emit("# 解码器：E-0034(含 E-0044 增补) → E-0035 → E-0049 并集 + 本窗 thunk/边界判定")
    emit("# 校准基准：job-e51a 10 已知体 ranges（out-20261110123243-e51a-calib-5u1g.json）")
    emit("# 上界锚：下一槽址或断言簇头 0x6f08e670（E-0016 已定义区间起点）")
    emit("")

    # ---- 阶段 1：校准（10 已知槽复现）----
    emit("## 一、定界校准（10 已知槽：本地算法 vs Ghidra ranges）")
    calib_fail = 0
    results = {}
    for name, va in SLOTS:
        if va not in known_by_int or va not in pseudo_by_int:
            continue
        insns, ranges, notes = p.sweep(va, bound_of(va))
        g_set = {(int(s, 16), int(e, 16)) for s, e in known_by_int[va]}
        mine = set(ranges)
        same = mine == g_set
        if not same:
            calib_fail += 1
        emit("%-18s 0x%x  ghidra=%s  local=%s  %s" % (
            name, va,
            ";".join("0x%x..0x%x" % (int(s, 16), int(e, 16)) for s, e in known_by_int[va]),
            ";".join("0x%x..0x%x" % r for r in ranges),
            "一致" if same else "差异!"))
        for note in notes:
            emit("    note: %s" % note)
        results[va] = (insns, ranges, notes)
    emit("")
    assert calib_fail == 0, "校准失败 %d 槽" % calib_fail

    # ---- 阶段 2：全 33 槽语义 ----
    emit("## 二、33 槽定界与语义（含 23 个 Ghidra 未定义槽）")
    hier = []
    for name, va in SLOTS:
        if va in results:
            insns, ranges, notes = results[va]
        else:
            insns, ranges, notes = p.sweep(va, bound_of(va))
            results[va] = (insns, ranges, notes)
        sem = p.extract(insns, slot_addr)
        dis.append("=" * 30 + " %s 0x%x %s " % (name, va, ";".join("0x%x..0x%x" % r for r in ranges)) + "=" * 30)
        for a, hx, mnem, args in insns:
            dis.append("%08x  %-24s %-8s %s" % (a, hx, mnem, args))
        dis.append("")
        emit("### %-18s 0x%x  ranges=%s  insns=%d" % (
            name, va, ";".join("0x%x..0x%x" % r for r in ranges), len(insns)))
        for note in notes:
            emit("  note: %s" % note)
        for a, f, ln in sem["anchors"]:
            emit("  源锚: %s:%s (call@0x%x)" % (f, ln, a))
        for a, s in sem["strs"]:
            emit("  串: %r @0x%x" % (s, a))
        call_desc = []
        for a, t in sem["calls"]:
            if isinstance(t, int):
                call_desc.append("sub_0x%x@0x%x" % (t, a))
            else:
                call_desc.append("%s@0x%x" % (t, a))
        if call_desc:
            emit("  调用: %s" % "; ".join(call_desc))
        edge_desc = []
        for a, tgt, kind in sem["edges"]:
            edge_desc.append("%s->%s(%s@0x%x)" % (name, addr2name[tgt], kind, a))
            hier.append((name, addr2name[tgt], kind))
        if edge_desc:
            emit("  施加边: %s" % "; ".join(edge_desc))
        w4 = sorted({(s, d) for w, s, d in sem["copies"] if w in (4, 16)})
        w1 = sorted({(s, d) for w, s, d in sem["copies"] if w == 1})
        if w4:
            emit("  拷贝(dword/块): %s" % ", ".join("0x%x→0x%x" % c for c in w4))
        if w1:
            emit("  拷贝(byte): %s" % ", ".join("0x%x→0x%x" % c for c in w1))
        if va in pseudo_by_int:
            pc = p.pseudo_copies("0x%x" % va)
            # 块拷贝展宽为 dword 粒度（movdqu 16B ↔ 伪码 4 条 4 字节赋值）
            mine_c = set()
            for w, s, d in sem["copies"]:
                for k in range(0, w, 4):
                    mine_c.add((s + k, d + k))
            cov = [c for c in pc if c in mine_c]
            miss = [c for c in pc if c not in mine_c]
            note = ""
            if miss and sem["edges"] and any(k.startswith("tail") for _, _, k in sem["edges"]):
                note = "（尾派发槽：伪码含被派发体内联，缺项属预期）"
            emit("  互证: 伪码赋值对 %d, 本地命中 %d %s" % (
                len(pc), len(cov), "(全中)" if not miss else "缺:" + str(miss) + note))
        emit("")

    # ---- 阶段 3：层级边 ----
    emit("## 三、施加链层级边（A 体调用/尾派发 B 施加 = A 的基类链）")
    for a, b, k in hier:
        emit("  %s -> %s  [%s]" % (a, b, k))
    emit("")
    emit("层级树（根在左缩进零）:")
    children = {}
    for a, b, k in hier:
        children.setdefault(b, []).append(a)
    ROOTS = [t for t, _ in SLOTS if t not in {a for a, _, _ in hier}]
    emit("  无基边槽（根/独立）: %s" % ", ".join(ROOTS))

    def tree(name, depth):
        emit("  " + "  " * depth + name)
        for c in sorted(children.get(name, ())):
            tree(c, depth + 1)

    for rt in ROOTS:
        tree(rt, 0)
    emit("")

    # ---- 阶段 4：helper 语义（e51b 伪码摘录）----
    emit("## 四、施加函数语义词汇表（helper 伪码摘录，job-e51b）")
    HELPER_ROLE = {
        "0x6f0512e0": "引用计数指针采纳：源(param_1)+8 对象 +4 引用计数++；目标(ECX)+8 旧对象经其虚表+8 释放；目标+8 <- 源+8（COM 式 AddRef/Release/赋值）",
        "0x6f0516f0": "守卫读名：ECX+8 引用对象的 +0x1c 名字指针（无引用返 0）",
        "0x6f0739d0": "按名查帧定义：ECX+0x1c 哈希表（掩码 +0x24、0xc 步长桶、+4 链、Ordinal_508=strcmp 复核 +5 名）",
        "0x6f07a990": "帧型工厂派发：走 0x6f956ee8 注册表 33 槽（i<0x21）intern 比对 + DAT_6fbb89b0 运行时派生表兜底（GLUE 变体）；未识别报 \"unrecognized frametype\"",
        "0x6f072430": "BASE 子克隆链被调（体见 raw）",
        "0x6f071cf0": "新帧挂树（BASE 子克隆链收尾被调）",
        "0x6f0758c0": "点设置（this=T+X，实参=模板 +0xbc/+0xc0 两字段：锚点名+相对名）",
        "0x6f075a20": "点设置变体（this=T+X，实参=模板 +0xcc/+0xd0）",
        "0x6f06f6f0": "FRAME 施加的 0x30B handler 对象构造包装",
        "0x6f0623c0": "RCString/RCStaticString 子对象初始化（vftable 已知类）",
        "0x6f0627a0": "RCString/RCStaticString 子对象初始化（同族）",
    }
    for a, role in HELPER_ROLE.items():
        pc = p.helpers.get(a)
        emit("### %s  %s" % (a, role))
        if pc:
            for ln in [x.strip() for x in pc.splitlines() if x.strip()][:14]:
                emit("    | " + ln)
        emit("")

    # ---- 阶段 5：34 工厂表（e50c + E-0030 注册序）----
    emit("## 五、34 工厂函数表（e50c 伪码提取；注册序映射 E-0030）")
    emit("形态：Ordinal_401(尺寸,\"IFDFile.cpp\",行) 分配 -> 构造调用（SEH 帧包裹）")
    REG = ["0x6f0775a0", "0x6f077620", "0x6f0776a0", "0x6f077720", "0x6f076820", "0x6f077830",
           "0x6f0777b0", "0x6f0768a0", "0x6f076920", "0x6f0769a0", "0x6f076a20", "0x6f076aa0",
           "0x6f076b20", "0x6f076ba0", "0x6f076c20", "0x6f076ca0", "0x6f076da0", "0x6f076d20",
           "0x6f076e20", "0x6f076ea0", "0x6f076f20", "0x6f076fa0", "0x6f077020", "0x6f0770a0",
           "0x6f077120", "0x6f0771a0", "0x6f077220", "0x6f0772a0", "0x6f077320", "0x6f0773a0",
           "0x6f077420", "0x6f0774a0", "0x6f077520"]
    bymap = {a: t for a, t in zip(REG, [n for n, _ in SLOTS])}
    bymap["0x6f073bc0"] = "(默认兜底)"
    for a, pc in sorted(p.factories.items(), key=lambda kv: bymap.get(kv[0], kv[0])):
        m = re.search(r'Ordinal_401\((0x[0-9a-f]+|\d+),"([^"]+)",(0x[0-9a-f]+|\d+)', pc or "")
        ct = sorted(set(re.findall(r"= (FUN_[0-9a-f]+)\(", pc or "")))
        if m:
            emit("  %-19s %-11s size=%-5d %s:%s  ctor=%s" % (
                bymap.get(a, "?"), a, int(m.group(1), 0), m.group(2), int(m.group(3), 0),
                ",".join(x.replace("FUN_", "") for x in ct[:2])))
        else:
            emit("  %-19s %-11s （无 Ordinal_401 锚）ctors=%s" % (
                bymap.get(a, "?"), a, ",".join(x.replace("FUN_", "") for x in ct[:2])))
    emit("")

    # ---- 阶段 6：处理器表 xref 站点读/写判定 ----
    emit("## 六、处理器 TS 哈希表 xref 站点判定（e50a xrefs + 本地反汇编）")
    emit("  0x6f0655b8（FUN_6f0655a0 分发器内）: mov eax,[0x6fbb8a98] -> 桶走查（0xc 步长链）＝读侧")
    emit("  0x6f06d8ad（词法驱动区）: imul esi,eax,0xdf; add esi,0x6fbb8c04 -> 0xdf 步长记录数组选址＝写侧候选（表填充循环）")
    emit("  0x6f0655a3 / 0x6f06d74a: 本地反汇编对齐失败（中指令址），读/写未判定")
    emit("  0x6fbb8a7c 5 处引用含 0x6f0027e0（CRT 初始化区）：析构登记面（E-0027 FUN_6f943310 互证）")
    emit("")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    DISASM.write_text("\n".join(dis) + "\n", encoding="utf-8", newline="\n")
    print("OK: %s (%d 行) + %s (%d 行)" % (OUT, len(lines), DISASM, len(dis)))


if __name__ == "__main__":
    main()
