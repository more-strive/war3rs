# -*- coding: utf-8 -*-
"""RENDER-SKIRT22-EV 续棒二探针（render worldrender 台账 R182）：R181 沿留清单外新面闭合＝
CRegion 虚表写入站普查（全六节指针恰 1·.text 写站恰 2）＋拆卸体形 FUN_6f6ea9f0 own-body 逐句
（93B/29 条·析构体形·七通道全零＝死码定谳静态面）＋FUN_6f6ecc00 own-body（36B/9 条·容器清零体·
唯一引用＝拆卸体＝二级死码）＋FUN_6f6ecc30 站级（50B/13 条·释放对体·存活 caller 非独占不入带）。

用法：
  python -I evidence/parsers/probe_render_skirt22c_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt22c_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt22c_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝拆卸体/清零体 own-body 全库零登记；本刀＝R181（SKIRT24-EV 消化本窗完成稿）落库后
本窗收口期新增侦察面·不在任何沿留清单＝独立闭合小刀。零 REA job〔零桥 capstone PE 直读〕、零
crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  ① 虚表 0x6fa57f18 全六节指针恰 1（vt−4＝COL 0x6facb6b4 唯一指回）＋.text 写入站恰 2＝
     构造体 mov 站 0x6f6e92d9（R181 已落·死码）＋拆卸体 mov 站 0x6f6eaa19（本刀·死码）＝
     CRegion 对象静态面无活构造路（站级观察·带外构造对照＝R180 节 CUndoable 族 11 站形）。
  ② FUN_6f6ea9f0＝[0x6f6ea9f0,0x6f6eaa4d) 93B/29 条·裸 ret @0x6f6eaa4c·前 9 int3·尾 3 int3＝
     SEH 帧（处理器短桩 0x6f9313fe）→[this]=类虚表→call FUN_6f6ecc30（释放对体·[+0xe4] 门）→
     call FUN_6f6ecc00（[+0x98] 容器清零）→lea ecx,[esi+0x98]→call FUN_6f6ea070＝逐成员拆卸＝
     **析构体形·七通道全零＝死码定谳（静态面）**。
  ③ FUN_6f6ecc00＝[0x6f6ecc00,0x6f6ecc24) 36B/9 条·裸 ret·前 5 int3·尾 12 int3→FUN_6f6ecc30
     ＝esi=[this+0x98]→call FUN_6f6ea070（容器拆卸·存活 callee 站级）→[+0x98]/[+0x9c]/[+0xa0]
     三 dword 清零＝**容器清零体·唯一静态引用＝拆卸体＝二级死码**。
  ④ FUN_6f6ecc30＝[0x6f6ecc30,0x6f6ecc62) 50B/13 条·裸 ret＝[+0xe4]≠−1 门→FUN_6f727fd0
     ([this+0x94],1)→FUN_6f746910(表,[+0xe4])→[+0xe4]=−1＝**释放对体·caller E8 恰 2（拆卸体死码
     ＋应用体 FUN_6f6ffbf0 存活）＝非独占不入带**；FUN_6f6ea070 caller E8 恰 4＋E9 恰 2＝存活站级。
  ⑤ 钉值表机器解码生成（零手抄）＋X1/X2 指令级小解释器执行对拍（拆卸序列／容器清零）。
"""
import hashlib
import json
import re
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt22c-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


def pad(va):
    """va 起连续 int3 (0xCC) 字节数。"""
    k = 0
    while rb(va + k, 1) == b"\xcc":
        k += 1
    return k


def cstr(va):
    return rb(va, 96).split(b"\x00")[0]


def iat_name(slot):
    """IAT 槽绑定前 dword＝Hint/Name RVA（按名导入）或 0x8000xxxx（按序数导入→None）。"""
    v = struct.unpack_from("<I", rb(slot, 4), 0)[0]
    if v & 0x80000000:
        return None
    return rb(base + v + 2, 64).split(b"\x00")[0]


def thunk_ordinal(va):
    """`jmp dword ptr [slot]` 桩→槽 dword 低 16 位序数（非序数导入返回 None）。"""
    x = next(md.disasm(rb(va, 8), va))
    if x.mnemonic != "jmp" or "dword ptr [" not in x.op_str:
        return None
    v = struct.unpack_from("<I", rb(int(x.op_str.split("[")[1].rstrip("]"), 16), 4), 0)[0]
    return v & 0xFFFF if v & 0x80000000 else None


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]


def scan_xrefs(target):
    """E8/E9 rel32＋imm32 三通道全 .text 扫描。"""
    e8 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE8
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    e9 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    imm = [sva + i for i in range(len(raw_text) - 4)
           if struct.unpack_from("<I", raw_text, i)[0] == target]
    return e8, e9, imm


def host_extent(site):
    """cc 边界起点→线性解码到 cc 填充带（jmp 不断流·合法早退 ret 非界）。"""
    q = site - sva
    while q > 0 and raw_text[q - 1] != 0xCC:
        q -= 1
    start = sva + q
    ins = {}
    order = []
    va = start
    while va - sva < len(raw_text) and raw_text[va - sva] != 0xCC:
        x = next(md.disasm(rb(va, 16), va, 1), None)
        if x is None:
            break
        ins[x.address] = (x.mnemonic, x.op_str)
        order.append(x.address)
        va += x.size
    return start, va, ins, order


def fmt_sites(lst):
    return "[" + "/".join("%#x" % x for x in lst) + "]"




def find_all(buf, pat):
    out = []
    i = buf.find(pat)
    while i != -1:
        out.append(i)
        i = buf.find(pat, i + 1)
    return out


def census(target):
    """通道 0 前置填充／1 E8／2 E9／3 push-imm32／4 .rdata+.data+_RDATA dword／
    8 全文件 literal（剔 E8/E9/push 目标场）／10 RVA 形 literal（二进制级 5/6/7/9＝R177 全局既钉）。"""
    e8, e9, imm = scan_xrefs(target)
    push = [x - 1 for x in imm if x - 1 >= sva and raw_text[x - 1 - sva] == 0x68]
    fields = {x + 1 for x in e8} | {x + 1 for x in e9} | {x + 1 for x in push}
    lit = [sva + x for x in imm if sva + x not in fields]
    lit8 = [i for i in find_all(data, struct.pack("<I", target)) if not (sva <= i < sva + ssize)]
    lit10 = find_all(data, struct.pack("<I", target - base))
    dw = []
    for nm, va0, vsz, so, ss in secs:
        if nm in (".rdata", ".data", "_RDATA"):
            dw += ["%s+%#x" % (nm, va0 + i) for i in find_all(data[so:so + ss], struct.pack("<I", target))]
    k = 0
    while k < 16 and rb(target - k - 1, 1) == b"\xcc":
        k += 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "lit8": lit8, "lit10": lit10, "dw": dw, "pad": k}




def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def vft_in(start, site):
    """站归容＝自真体起线性解码到 int3 的指令边界包含。"""
    a = start
    while rb(a, 1) != b"\xcc":
        if a == site:
            return True
        if a > site:
            return False
        x = next(md.disasm(rb(a, 16), a, 1), None)
        if x is None:
            return False
        a += x.size
    return False



# ---------- 钉值表（机器解码生成·零手抄） ----------
SEQ_T_teardown = [
    (0x6F6EA9F0, ("push", "ebp")),
    (0x6F6EA9F1, ("mov", "ebp, esp")),
    (0x6F6EA9F3, ("push", "-1")),
    (0x6F6EA9F5, ("push", "0x6f9313fe")),
    (0x6F6EA9FA, ("mov", "eax, dword ptr fs:[0]")),
    (0x6F6EAA00, ("push", "eax")),
    (0x6F6EAA01, ("push", "ecx")),
    (0x6F6EAA02, ("push", "esi")),
    (0x6F6EAA03, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F6EAA08, ("xor", "eax, ebp")),
    (0x6F6EAA0A, ("push", "eax")),
    (0x6F6EAA0B, ("lea", "eax, [ebp - 0xc]")),
    (0x6F6EAA0E, ("mov", "dword ptr fs:[0], eax")),
    (0x6F6EAA14, ("mov", "esi, ecx")),
    (0x6F6EAA16, ("mov", "dword ptr [ebp - 0x10], esi")),
    (0x6F6EAA19, ("mov", "dword ptr [esi], 0x6fa57f18")),
    (0x6F6EAA1F, ("mov", "dword ptr [ebp - 4], 0")),
    (0x6F6EAA26, ("call", "0x6f6ecc30")),
    (0x6F6EAA2B, ("mov", "ecx, esi")),
    (0x6F6EAA2D, ("call", "0x6f6ecc00")),
    (0x6F6EAA32, ("lea", "ecx, [esi + 0x98]")),
    (0x6F6EAA38, ("call", "0x6f6ea070")),
    (0x6F6EAA3D, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0x6F6EAA40, ("mov", "dword ptr fs:[0], ecx")),
    (0x6F6EAA47, ("pop", "ecx")),
    (0x6F6EAA48, ("pop", "esi")),
    (0x6F6EAA49, ("mov", "esp, ebp")),
    (0x6F6EAA4B, ("pop", "ebp")),
    (0x6F6EAA4C, ("ret", "")),
]
SEQ_W_container_clear = [
    (0x6F6ECC00, ("push", "esi")),
    (0x6F6ECC01, ("lea", "esi, [ecx + 0x98]")),
    (0x6F6ECC07, ("mov", "ecx, esi")),
    (0x6F6ECC09, ("call", "0x6f6ea070")),
    (0x6F6ECC0E, ("mov", "dword ptr [esi], 0")),
    (0x6F6ECC14, ("mov", "dword ptr [esi + 4], 0")),
    (0x6F6ECC1B, ("mov", "dword ptr [esi + 8], 0")),
    (0x6F6ECC22, ("pop", "esi")),
    (0x6F6ECC23, ("ret", "")),
]
SEQ_R_release_pair = [
    (0x6F6ECC30, ("push", "esi")),
    (0x6F6ECC31, ("mov", "esi, ecx")),
    (0x6F6ECC33, ("cmp", "dword ptr [esi + 0xe4], -1")),
    (0x6F6ECC3A, ("je", "0x6f6ecc60")),
    (0x6F6ECC3C, ("mov", "ecx, dword ptr [esi + 0x94]")),
    (0x6F6ECC42, ("push", "1")),
    (0x6F6ECC44, ("call", "0x6f727fd0")),
    (0x6F6ECC49, ("push", "dword ptr [esi + 0xe4]")),
    (0x6F6ECC4F, ("mov", "ecx, eax")),
    (0x6F6ECC51, ("call", "0x6f746910")),
    (0x6F6ECC56, ("mov", "dword ptr [esi + 0xe4], 0xffffffff")),
    (0x6F6ECC60, ("pop", "esi")),
    (0x6F6ECC61, ("ret", "")),
]

import re

# ---------- X 指令级小解释器数值执行对拍（纯 python·步数上限护栏·零 unicorn/执行台） ----------
M32 = 0xFFFFFFFF
REGS = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
SENTINEL = 0xDEAD0000
STACK_TOP = 0x30008000
OBJ, SRC, KEY, VAL = 0x21000000, 0x22000000, 0x22001000, 0x22002000
POISON = 0xCD


def norm(tok):
    """fs:[N] 段前缀操作数＝映射到线性地址 N（本刀 FS:[0]→地址 0＝独立于对象/栈址）。"""
    return tok.replace("fs:[", "[")


class Emu:
    """只实现本刀钉值表用到的指令形（字节寻址内存·byte/dword 两宽度）；code/nxt 由已与盘面字节
    全等核过的钉值表合并而成。"""

    def __init__(self, tables, stubs):
        self.code = {}
        self.nxt = {}
        self.entries = set()
        for seq in tables:
            self.entries.add(seq[0][0])
            for k, (a, ins) in enumerate(seq):
                self.code[a] = ins
                self.nxt[a] = seq[k + 1][0] if k + 1 < len(seq) else None
        self.stubs = stubs
        self.regs = {r: 0 for r in REGS}
        self.mem = {}
        self.flags = {"zf": False, "sf": False, "of": False}
        self.calls = []
        self.steps = 0

    def rb(self, a):
        return self.mem.get(a & M32, 0)

    def rd(self, a):
        a &= M32
        m = self.mem
        return m.get(a, 0) | m.get(a + 1, 0) << 8 | m.get(a + 2, 0) << 16 | m.get(a + 3, 0) << 24

    def wrb(self, a, v):
        self.mem[a & M32] = v & 0xFF

    def wr(self, a, v):
        a &= M32
        for k in range(4):
            self.mem[a + k] = (v >> (8 * k)) & 0xFF

    def push(self, v):
        self.regs["esp"] = (self.regs["esp"] - 4) & M32
        self.wr(self.regs["esp"], v)

    def pop(self):
        v = self.rd(self.regs["esp"])
        self.regs["esp"] = (self.regs["esp"] + 4) & M32
        return v

    def mem_addr(self, s):
        base = index = None
        scale = 1
        disp = 0
        for tok in re.sub(r"\s+", "", s).replace("-", "+-").split("+"):
            if not tok:
                continue
            if "*" in tok:
                r, sc = tok.split("*")
                index = r.strip()
                scale = int(sc)
            elif tok in REGS:
                base = tok
            else:
                disp += int(tok, 0)
        a = disp
        if base:
            a += self.regs[base]
        if index:
            a += self.regs[index] * scale
        return a & M32

    def val(self, tok):
        tok = norm(tok).strip()
        if tok in REGS:
            return self.regs[tok]
        if tok.startswith("dword ptr ["):
            return self.rd(self.mem_addr(tok[11:-1]))
        if tok.startswith("byte ptr ["):
            return self.rb(self.mem_addr(tok[10:-1]))
        return int(tok, 0) & M32

    def dst(self, tok):
        tok = norm(tok).strip()
        if tok in REGS:
            return ("r", tok, 4)
        if tok.startswith("byte ptr ["):
            return ("m", self.mem_addr(tok[10:-1]), 1)
        return ("m", self.mem_addr(tok[11:-1]), 4)

    def setf(self, res):
        res &= M32
        self.flags["zf"] = res == 0
        self.flags["sf"] = bool(res >> 31)
        self.flags["of"] = False

    def store(self, d, v):
        if d[0] == "r":
            self.regs[d[1]] = v & M32
        elif d[2] == 1:
            self.wrb(d[1], v)
        else:
            self.wr(d[1], v)

    def run(self, entry, max_steps=200000):
        pc = entry
        while pc != SENTINEL:
            self.steps += 1
            if self.steps > max_steps:
                raise RuntimeError("step cap")
            mn, ops = self.code[pc]
            ops = norm(ops)
            a = [t.strip() for t in ops.split(", ")] if ops else []
            naddr = self.nxt[pc]
            if mn == "push":
                self.push(self.val(ops))
            elif mn == "pop":
                self.regs[ops] = self.pop()
            elif mn == "mov":
                self.store(self.dst(a[0]), self.val(a[1]))
            elif mn == "lea":
                self.regs[a[0]] = self.mem_addr(a[1][1:-1])
            elif mn in ("add", "sub", "xor", "and", "cmp", "test"):
                x, y = self.val(a[0]), self.val(a[1])
                r = {"add": x + y, "sub": x - y, "xor": x ^ y, "and": x & y,
                     "cmp": x - y, "test": x & y}[mn]
                self.setf(r)
                if mn not in ("cmp", "test"):
                    self.store(self.dst(a[0]), r)
            elif mn in ("dec", "inc"):
                r = self.val(ops) + (-1 if mn == "dec" else 1)
                self.setf(r)
                self.regs[ops] = r & M32
            elif mn == "shl":
                self.regs[a[0]] = (self.val(a[0]) << (self.val(a[1]) & 31)) & M32
            elif mn == "nop":
                pass
            elif mn == "cmovne":
                if not self.flags["zf"]:
                    self.regs[a[0]] = self.val(a[1])
            elif mn == "jmp":
                naddr = self.val(ops)
            elif mn in ("jne", "je", "jle", "jg"):
                f = self.flags
                taken = {"jne": not f["zf"], "je": f["zf"],
                         "jle": f["zf"] or (f["sf"] != f["of"]),
                         "jg": (not f["zf"]) and (f["sf"] == f["of"])}[mn]
                if taken:
                    naddr = self.val(ops)
            elif mn == "call":
                if ops.startswith("0x"):
                    key = ("fn", int(ops, 0))
                else:
                    key = ("iat", self.mem_addr(ops[11:-1]))
                self.calls.append((key[1], self.regs["ecx"], self.regs["edx"]))
                self.push(naddr)
                naddr = key[1] if key[1] in self.entries else self.stubs[key](self)
            elif mn.startswith("ret"):
                naddr = self.pop()
                if ops:
                    self.regs["esp"] = (self.regs["esp"] + int(ops, 0)) & M32
            else:
                raise RuntimeError("unsupported " + mn)
            pc = naddr
        return self.regs["eax"]


def stub_rec(rec, name, ret, clean, argc=0, action=None):
    """桩：记 (名, ecx, edx, 栈参表)，弹返回址＋清 clean 字节，写 eax。"""
    def fn(e):
        esp = e.regs["esp"]
        ret_addr = e.rd(esp)
        args = [e.rd(esp + 4 + 4 * k) for k in range(argc)]
        rec.append((name, e.regs["ecx"], e.regs["edx"], args))
        if action is not None:
            action(e, args)
        if callable(ret):
            rv = ret(e, args)
        elif ret == "arg0":
            rv = args[0]
        else:
            rv = ret
        e.regs["esp"] = (esp + 4 + clean) & M32
        e.regs["eax"] = rv & M32
        return ret_addr
    return fn


def start(tables, stubs, ecx=0, edx=0, pushes=()):
    e = Emu(tables, stubs)
    e.regs["esp"] = STACK_TOP
    for v in reversed(pushes):
        e.push(v)
    e.push(SENTINEL)   # 返回址压在栈参之上＝真 call 入口形
    e.regs["ecx"] = ecx
    e.regs["edx"] = edx
    return e


def names(rec):
    return [r[0] for r in rec]


def poison(e, base, n):
    for k in range(n):
        e.wrb(base + k, POISON)

# ---------- D1 虚表写入站普查 ----------
VT = 0x6FA57F18
vft_pat = struct.pack("<I", VT)
vft_all = []
for nm, va0, vsz, so, ss in secs:
    j = data[so:so + ss].find(vft_pat)
    while j != -1:
        vft_all.append((nm, va0 + j))
        j = data[so:so + ss].find(vft_pat, j + 1)
vft_text_writers = [va for nm, va in vft_all if nm == ".text"]
col = u32(VT - 4)
ok1 = (vft_all == [(".text", 0x6F6E92DB), (".text", 0x6F6EAA1B)]
       and col == 0x6FACB6B4 and u32(col) == 0 and u32(col + 4) == 0 and u32(col + 8) == 0
       and u32(col + 12) == 0x6FBB36E0 and rb(0x6FBB36E8, 14) == b".?AVCRegion@@\x00"
       and vft_in(0x6F6E92B0, 0x6F6E92D9) and vft_in(0x6F6EA9F0, 0x6F6EAA19)
       and host_extent(0x6F6E92D9)[0] == 0x6F6E92B0 and host_extent(0x6F6EAA19)[0] == 0x6F6EA9F0)
check("D1.vft_writers", ok1,
      "虚表 0x6fa57f18 全六节引用普查＝指针恰 2 且全落 .text＝构造体〔mov 站 0x6f6e92d9·imm 场 "
      "0x6f6e92db＝R181 已落·死码〕＋拆卸体〔mov 站 0x6f6eaa19·本刀 D2·死码〕＝**数据节零指针"
      "（vt 不入任何表）＋vt−4＝COL 0x6facb6b4 唯一指回（RTTI 形）⇒ CRegion 对象静态面无活构造路"
      "（站级观察·带外构造对照形＝R180 节 CUndoable 族 .text 构造站 11 处）**＝站归容＝自两真体起"
      "线性解码指令边界包含（imm 场≠指令起点·场址＝站+2）")

# ---------- D2 FUN_6f6ea9f0 own-body＝CRegion 拆卸体（析构体形） ----------
e8t, e9t, immwt = scan_xrefs(0x6F6EA9F0)
sT = ins_map(0x6F6EA9F0, 0x5D)
ct = census(0x6F6EA9F0)
ok2 = (len(SEQ_T_teardown) == 29 and all(sT.get(a) == e for a, e in SEQ_T_teardown)
       and SEQ_T_teardown[-1] == (0x6F6EAA4C, ("ret", "")) and pad(0x6F6EAA4D) == 3
       and ct["pad"] == 9 and not (ct["e8"] or ct["e9"] or ct["push"] or ct["lit"] or ct["lit8"]
                                   or ct["lit10"] or ct["dw"])
       and sT.get(0x6F6EA9F5) == ("push", "0x6f9313fe") and rb(0x6F9313FE, 12) == bytes.fromhex("8b5424088d420c8b4af433c8")
       and sT.get(0x6F6EAA19) == ("mov", "dword ptr [esi], 0x6fa57f18")
       and sT.get(0x6F6EAA1F) == ("mov", "dword ptr [ebp - 4], 0")
       and sT.get(0x6F6EAA26) == ("call", "0x6f6ecc30") and sT.get(0x6F6EAA2B) == ("mov", "ecx, esi")
       and sT.get(0x6F6EAA2D) == ("call", "0x6f6ecc00")
       and sT.get(0x6F6EAA32) == ("lea", "ecx, [esi + 0x98]") and sT.get(0x6F6EAA38) == ("call", "0x6f6ea070")
       and sT.get(0x6F6EAA3D) == ("mov", "ecx, dword ptr [ebp - 0xc]")
       and e8t == [] and e9t == [] and immwt == [])
check("D2.fun6f6ea9f0", ok2,
      "FUN_6f6ea9f0 extent＝[0x6f6ea9f0,0x6f6eaa4d) 93B·29 条·55 8b ec＋SEH 帧（处理器短桩 0x6f9313fe"
      "〔帧定位形 8b5424088d420c8b4aec33c8〕·[ebp-4] EH 态 0→构造完成）＋cookie 0x6fb6a774·裸 ret "
      "@0x6f6eaa4c·前 9 int3·尾 3 int3＝thiscall (ecx=this)·零栈参＝**CRegion 拆卸体（析构体形）**："
      "[this]=类虚表 0x6fa57f18（站 0x6f6eaa19·MSVC 析构首虚表防重入形）→call FUN_6f6ecc30（释放对体"
      "·[+0xe4] 跟踪索引门）→mov ecx,esi→call FUN_6f6ecc00（[+0x98] 容器清零体）→lea ecx,[esi+0x98]"
      "→call FUN_6f6ea070（容器拆卸·存活 callee 站级）→fs:[0] 还原→ret＝**七通道全零（前置填充 9 int3"
      "＝无顺落·E8/E9/push-imm32/三节 dword/全文件 literal/RVA literal）＝死码定谳（静态面）**＝"
      "与构造体（R181 D1·不初始化 +0xac..+0xaf／+0xe9..+0x14b）互证＝[+0x98..+0xa0] 容器三 dword 与"
      "[+0xe4] 跟踪索引即构造体清零域")

# ---------- D3 FUN_6f6ecc00 own-body＝[+0x98] 容器清零体（二级死码） ----------
e8w, e9w, imww = scan_xrefs(0x6F6ECC00)
sW = ins_map(0x6F6ECC00, 0x24)
cw = census(0x6F6ECC00)
ok3 = (len(SEQ_W_container_clear) == 9 and all(sW.get(a) == e for a, e in SEQ_W_container_clear)
       and SEQ_W_container_clear[-1] == (0x6F6ECC23, ("ret", "")) and pad(0x6F6ECC24) == 12
       and cw["pad"] == 5 and cw["e8"] == [0x6F6EAA2D]
       and not (cw["e9"] or cw["push"] or cw["lit"] or cw["lit8"]
                or cw["lit10"] or cw["dw"])
       and e8w == [0x6F6EAA2D] and e9w == [] and imww == []
       and vft_in(0x6F6EA9F0, 0x6F6EAA2D)
       and rb(0x6F6ECC30, 3) == b"\x56\x8b\xf1")
check("D3.fun6f6ecc00", ok3,
      "FUN_6f6ecc00 extent＝[0x6f6ecc00,0x6f6ecc24) 36B·9 条·56 8b f1·裸 ret @0x6f6ecc23·前 5 int3·"
      "尾 12 int3→FUN_6f6ecc30 邻接＝thiscall (ecx=this)＝esi=[this+0x98]→mov ecx,esi→call FUN_6f6ea070"
      "（容器拆卸·存活 callee 站级）→[esi]/[esi+4]/[esi+8] 三 dword 清零＝**[+0x98] 容器清零体**＝"
      "caller E8 恰 1＝0x6f6eaa2d∈FUN_6f6ea9f0（D2 死码）＝**二级死码定谳（静态面·七通道全零·唯一"
      "引用落死码体）**")

# ---------- D4 FUN_6f6ecc30 站级＝释放对体（非独占不入带）＋FUN_6f6ea070 站级 ----------
e8r, e9r, imwr = scan_xrefs(0x6F6ECC30)
sR = ins_map(0x6F6ECC30, 0x32)
e8a0, e9a0, imwa0 = scan_xrefs(0x6F6EA070)
ok4 = (len(SEQ_R_release_pair) == 13 and all(sR.get(a) == e for a, e in SEQ_R_release_pair)
       and SEQ_R_release_pair[-1] == (0x6F6ECC61, ("ret", "")) and pad(0x6F6ECC62) == 14
       and sR.get(0x6F6ECC33) == ("cmp", "dword ptr [esi + 0xe4], -1")
       and sR.get(0x6F6ECC3C) == ("mov", "ecx, dword ptr [esi + 0x94]")
       and sR.get(0x6F6ECC44) == ("call", "0x6f727fd0") and sR.get(0x6F6ECC51) == ("call", "0x6f746910")
       and sR.get(0x6F6ECC56) == ("mov", "dword ptr [esi + 0xe4], 0xffffffff")
       and e8r == [0x6F6EAA26, 0x6F6FFBF9] and e9r == [] and imwr == []
       and vft_in(0x6F6EA9F0, 0x6F6EAA26) and vft_in(0x6F6FFBF0, 0x6F6FFBF9)
       and len(e8a0) == 4 and len(e9a0) == 2 and imwa0 == []
       and rb(0x6F6EA9F0, 3) == b"\x55\x8b\xec")
check("D4.release_pair", ok4,
      "FUN_6f6ecc30 extent＝[0x6f6ecc30,0x6f6ecc62) 50B·13 条·56 8b f1·裸 ret @0x6f6ecc61·前 12 int3·"
      "尾 14 int3＝thiscall (ecx=this)＝[+0xe4]≠−1 门（je 直返）→mov ecx,[this+0x94]→FUN_6f727fd0"
      "(容器,1)（E-0300 既档带·站级）→push [this+0xe4]→mov ecx,eax→FUN_6f746910(表,索引)（站级）→"
      "[+0xe4]=−1＝**释放对体（容器查行＋跟踪索引复位）**＝caller E8 恰 2＝0x6f6eaa26∈拆卸体（D2 死码）"
      "＋0x6f6ffbf9∈应用体 FUN_6f6ffbf0（R181 D3 站级·存活）＝**非独占不入死码带**；FUN_6f6ea070＝"
      "caller E8 恰 4＋E9 恰 2＝存活站级（own-body 沿留）")

# ---------- X1/X2 指令级执行对拍 ----------
FS0 = 0  # fs:[0] 段前缀操作数映射到的线性地址（对象/栈址之外）
CONT, TBL = 0x23000000, 0x23001000
rec = []
e = start([SEQ_T_teardown], {("fn", 0x6F6ECC30): stub_rec(rec, "relpair", 0, 0),
                             ("fn", 0x6F6ECC00): stub_rec(rec, "contclear", 0, 0),
                             ("fn", 0x6F6EA070): stub_rec(rec, "conttear", 0, 0)},
          ecx=OBJ)
e.wr(OBJ, 0x11111111)
e.wr(OBJ + 0xE4, 0xFFFFFFFF)
poison(e, OBJ + 0x98, 12)
got = e.run(0x6F6EA9F0)
okx1 = (names(rec) == ["relpair", "contclear", "conttear"]
        and [c[1] for c in rec] == [OBJ, OBJ, OBJ + 0x98] and e.rd(OBJ) == VT and e.rd(FS0) == 0
        and e.regs["esp"] == STACK_TOP)
rec = []
e = start([SEQ_W_container_clear], {("fn", 0x6F6EA070): stub_rec(rec, "conttear", 0, 0)}, ecx=OBJ)
e.wr(OBJ + 0x98, 0xAAAA0001)
e.wr(OBJ + 0x9C, 0xAAAA0002)
e.wr(OBJ + 0xA0, 0xAAAA0003)
e.run(0x6F6ECC00)
okx2 = (rec == [("conttear", OBJ + 0x98, 0, [])] and e.rd(OBJ + 0x98) == 0
        and e.rd(OBJ + 0x9C) == 0 and e.rd(OBJ + 0xA0) == 0 and e.regs["esp"] == STACK_TOP)
check("X1.teardown_exec", okx1,
      "拆卸体指令级执行对拍＝[this] 写类虚表→三 call 序（释放对体→容器清零体→容器拆卸·ecx=this/"
      "this/this+0x98 逐站）→fs:[0] 复原·esp 回哨兵位·**拆卸体自身不设 eax＝无返回值契约（析构体形·"
      "出口 eax＝被调方残余·首跑期望 eax=this 被执行对拍推翻＝不设返回值断言）**〔处理器短桩 "
      "0x6f9313fe 字节形 8b5424088d420c8b4af433c8＝与构造体短桩 0x6f9312ee 同形〕")
check("X2.contclear_exec", okx2,
      "容器清零体指令级执行对拍＝FUN_6f6ea070(this+0x98) 先拆→[+0x98]/[+0x9c]/[+0xa0] 三 dword 清零"
      "·esp 回哨兵位")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  本刀＝R181（SKIRT24-EV 消化本窗完成稿·提交 ff069351）落库后本窗收口期新增侦察面＝不在任何沿留清单")
emit("  FUN_6f6ea9f0/FUN_6f6ecc00 own-body 全库零登记（grep docs/evidence＋summaries＋parsers）＝空洞补钉")
emit("  FUN_6f703460 取色体／FUN_6f727fd0＝E-0300/E-0252/E-0268 既档（站级引用不重证）")
emit("  CRegion 构造体／名字拷贝体／setter／应用体／尾跳桩＝R181 增补四十七既钉（引用不重证）")
emit("  盲区声明＝DAT_6fb6a558/6fa54518 属 .data 可写区·静态初值≠运行期值；死码为静态面裁定·运行期算术")
emit("    合成地址不在通道内；FUN_6f6ea070/FUN_6f746910/FUN_6f727fd0 own-body＝站级·沿留按需")
emit("  沿留（第 183 轮起）＝①FUN_6f6ea070 own-body（容器拆卸原语·caller 恰 6）②FUN_6f746910/FUN_6f727fd0")
emit("    own-body（站级）③R181 沿留（CUndoable 族带外构造站 11 处宿主可达性／vtA slot3/slot5 own-body）承原样")
emit("    ④CRegion vt slot0 0x6f6ee6d0 own-body（跳表 8 臂）⑤应用体 FUN_6f6ffbf0 own-body＋尾跳桩三宿主可达性")
emit("    ⑥R178 沿留①②＝SKIRT22 后续批⑦Storm!264 Storm 域窗⑧FUN_6f0e3830＝增补九 I1 待桥维持")
emit("    ⑨增补九 I 清单其余项原样＝R181 沿留清单外新面（本刀）就此闭合")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
