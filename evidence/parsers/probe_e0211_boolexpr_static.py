# -*- coding: utf-8 -*-
"""
probe_e0211_boolexpr_static.py — E-0211 增补（boolexpr 求值体）纯零桥静态探针（BOOLEXPR-EV，2026-12-04）
对局线：JASS boolexpr／condition 求值链的静态面钉值与双通道负结论。只读盘面 Game.dll；零 REA job、零运行期。
  S0  二进制身份（Game.dll SHA-256 与 .text 区间）
  S1  RTTI 类族：CBooleanExpr／CFilterFunc／CBooleanBinaryOp／CBooleanAnd／CBooleanOr／CBooleanNot
      的 TD→COL→vt、槽数、槽7 tag getter、槽22 名 getter、槽30（vt+0x78）求值体
  S2  InstanceGenerator<T> 六张生成器 vt（3 槽）与 slot0「取分配器→池分配＋构造」体
  S3  六求值体指令流（逐指令文本＋字节 sha256）
  S4  构造器 vt 写站与字段布局（+0x20=0；And/Or/BinaryOp +0x24/+0x28；Expr/Not/Filter +0x24）
  S5  原生注册站（push sig; mov edx,name; mov ecx,fn; call 0x6f7e3710）名→体表（全表 SHA1＋本面名单）
  S6  创建链：And/Or/Not/Condition/Filter 原生骨架、setter FUN_6f1e7590、JASS 调用体 FUN_6f1da9a0、
      CFilterFunc 槽31 装码体、Ipse 调度 FUN_6f107f80、借出回调 FUN_6f0307e0 的 case2
  S7  触发器衔接：TriggerAddCondition→FUN_6f278820（node+8=tcnd 包装，包装+0x24=boolexpr）、
      TriggerEvaluate→FUN_6f2798b0→FUN_6f279170→FUN_6f278bb0、TriggerExecute→FUN_6f279d30（不评条件）、
      fire FUN_6f27c020（+0x64 门）
  S8  VM 槽栈 API（压 0x6f26b980／弹 0x6f26b710／读顶 0x6f26b670）、GetFilter*/GetEnum* 槽号表
  S8b 枚举回调与过滤上下文：组逐单位回调／GroupEnumUnitsSelected／ForceEnumPlayers／ForGroup／ForForce／
      可破坏物与物品枚举回调的「压槽→filter vt+0x78→弹槽」序；组枚举参数落位 FUN_6f222c60
  S9  全 .text「call dword ptr [reg+0x78]」站点：线性扫描（通道 A）对字节型样例扫描（通道 B）＋可信入口确认
  S10 负结论双通道：(a) tcnd／trg 两 vt 仅 30 槽且 +0x78 落非 .text；(b) 六求值体在非 .text 节的 dword
      出现恰为六张 vt 的槽30；(c) 派生自 CBooleanExpr 的类恰为六个（自身＋五派生；RTTI 基类描述符引用 vs AGILE 注册父 tag 树）；
      (d) E-0239 未决①：未定义区两写站 0x6f036d40／0x6f032560 所在函数零调用者；[0x6fbc5fb0] 写站全表双通道与 +0x10 改写链；
      (e) 原生侧 tag getter 副本在非 .text 节零引用
  S11 P④ 写方：触发器 kind 单元（嵌 IntMini 于 +0x48/+0x64）句柄/标签写站与挂接链——
      通道 A＝触发器类地址带直接写（仅构造器初值）；通道 B＝经 IntMini 指针可达的槽3 0x6f043d80 写站、
      CTriggerWar3 槽9 FUN_6f278b10←FUN_6f038110←借出处理器 kind 2 全链钉值；域对象表（CAgentBaseAbs 槽9/10）读写流

用法：
  python -I evidence/parsers/probe_e0211_boolexpr_static.py            # 输出到 stdout（全 .text 扫描约 2 分钟）
  python -I evidence/parsers/probe_e0211_boolexpr_static.py --write    # 自检全过写摘要，有败即拒写
  python -I evidence/parsers/probe_e0211_boolexpr_static.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import bisect
import hashlib
import io
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0211-boolexpr-static.txt")

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
JASS_REGISTER_NATIVE = 0x6F7E3710
STUB_NATIVE_FN = 0x6F70A0C0            # 同名第二遍注册的桩体（xor eax,eax; ret）
AGILE_TAG = 0x2B61676C          # '+agl'（dword 位型；文本＝字节倒序）

# (类名, TD, COL, vt, 槽数, 槽7 tag getter, tag 位型, 槽22 名 getter, 槽30 求值体,
#  生成器 vt, 生成器 slot0, 池分配＋构造, 默认构造器)
CLASSES = [
    ("CBooleanExpr",       0x6FB82FD4, 0x6FA756E8, 0x6F966BEC, 31, 0x6F1E72D0, 0x62457870, 0x6F1E3450, 0x6F1E0460,
     0x6F966BDC, 0x6F1E1020, 0x6F1E11D0, 0x6F1D6710),
    ("CFilterFunc",        0x6FB83008, 0x6FA758E8, 0x6F966D08, 32, 0x6F1E7300, 0x2B666C74, 0x6F1E3480, 0x6F1E04C0,
     0x6F966CF8, 0x6F1E1050, 0x6F1E13C0, 0x6F1D68A0),
    ("CBooleanBinaryOp",   0x6FB83038, 0x6FA759EC, 0x6F966DB4, 31, 0x6F1E72C0, 0x62626F70, 0x6F1E3440, 0x6F1E0450,
     0x6F966DA4, 0x6F1E1010, 0x6F1E1120, 0x6F1D6680),
    ("CBooleanAnd",        0x6FB83058, 0x6FA75AF0, 0x6F966E44, 31, 0x6F1E72B0, 0x62416E64, 0x6F1E3430, 0x6F1E0420,
     0x6F966E34, 0x6F1E1000, 0x6F1E1070, 0x6F1D65F0),
    ("CBooleanOr",         0x6FB83074, 0x6FA75BF8, 0x6F966ED4, 31, 0x6F1E72F0, 0x2B624F72, 0x6F1E3470, 0x6F1E0490,
     0x6F966EC4, 0x6F1E1040, 0x6F1E1310, 0x6F1D6810),
    ("CBooleanNot",        0x6FB83090, 0x6FA75D00, 0x6F966F64, 31, 0x6F1E72E0, 0x624E6F74, 0x6F1E3460, 0x6F1E0470,
     0x6F966F54, 0x6F1E1030, 0x6F1E1270, 0x6F1D6790),
]
# 原生侧 tag 常量副本（原生体内 call 取常量；非 vt 槽）
NATIVE_TAG_COPIES = [(0x6F1E2AC0, 0x62416E64), (0x6F1E2AD0, 0x62626F70), (0x6F1E2AE0, 0x62457870),
                     (0x6F1E2AF0, 0x624E6F74), (0x6F1E2B00, 0x2B624F72), (0x6F1E2B10, 0x2B666C74)]
NATIVE_NAMES = [
    "Condition", "Filter", "And", "Or", "Not",
    "CreateTrigger", "TriggerAddCondition", "TriggerEvaluate", "TriggerExecute", "TriggerClearConditions",
    "TriggerRemoveCondition", "TriggerAddAction", "TriggerClearActions", "TriggerRemoveAction",
    "EnableTrigger", "DisableTrigger", "IsTriggerEnabled",
    "GetTriggerEventId", "GetTriggerUnit", "GetTriggerPlayer", "GetTriggerWidget", "GetTriggeringTrigger",
    "GetFilterUnit", "GetEnumUnit", "GetFilterPlayer", "GetEnumPlayer",
    "GetFilterDestructable", "GetEnumDestructable", "GetFilterItem", "GetEnumItem",
    "ForGroup", "ForForce", "ForceEnumPlayers", "EnumItemsInRect",
    "GroupEnumUnitsOfType", "GroupEnumUnitsInRange", "GroupEnumUnitsInRect", "GroupEnumUnitsOfPlayer",
    "GroupEnumUnitsSelected",
]
SLOT_NATIVES = {  # 名 → 预期槽号（GetFilter*／GetEnum*／事件取值）
    "GetFilterUnit": 7, "GetEnumUnit": 10, "GetFilterPlayer": 8, "GetEnumPlayer": 11,
    "GetFilterDestructable": 9, "GetEnumDestructable": 12, "GetFilterItem": 14, "GetEnumItem": 13,
    "GetTriggerEventId": 6, "GetTriggerUnit": 0, "GetTriggerPlayer": 3,
    "GetTriggerWidget": 1, "GetTriggeringTrigger": 2,
}
VM_PUSH, VM_POP, VM_TOP = 0x6F26B980, 0x6F26B710, 0x6F26B670
DEAD_SITES = [0x6F036D40, 0x6F032560]     # E-0239 未决①所列「未定义区」两写站所在函数

BUF = io.StringIO()
STATE = {"pass": 0, "fail": 0}
QUICK = False


def p(s=""):
    BUF.write(s + "\n")


def chk(tag, cond, msg):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s %s" % ("PASS" if cond else "FAIL", tag, msg))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def tag_text(tag):
    """fourCC 位型→文本（内存字节序倒读）。"""
    return struct.pack("<I", tag)[::-1].decode("ascii")


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.base, self.secs = sections(self.data)
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md_fast = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.tva, self.traw, self.tsz = t[1], t[3], t[4]
        self.tend = self.tva + self.tsz
        self.tbytes = self.data[self.traw:self.traw + self.tsz]

    def off(self, va):
        return va2off(self.secs, va)

    def sec_of(self, va):
        """所在节（仅文件背衬区间 min(vsz,rsz)，与 zero_disasm_cs.va2off 同口径）。"""
        for name, sva, vsz, raw, rsz in self.secs:
            if sva <= va < sva + min(vsz, rsz):
                return name
        return None

    def in_text(self, va):
        return self.tva <= va < self.tend

    def r32(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def cstr(self, va, n=96):
        o = self.off(va)
        return self.data[o:o + n].split(b"\0", 1)[0].decode("latin1")

    def body(self, va, maxbytes=0x600):
        """线性反汇编到 int3 填充（或 ret/jmp 后紧跟 int3）为止；返回指令列表。"""
        o = self.off(va)
        chunk = self.data[o:o + maxbytes]
        out = []
        for ins in self.md.disasm(chunk, va):
            if ins.mnemonic == "int3":
                break
            out.append(ins)
            if ins.mnemonic in ("ret", "jmp") and not ins.op_str.startswith("dword"):
                nxt = (ins.address + ins.size) - va
                if nxt < len(chunk) and chunk[nxt] == 0xCC:
                    break
        return out

    def body_bytes(self, va, maxbytes=0x600):
        ins = self.body(va, maxbytes)
        return self.data[self.off(va):self.off(ins[-1].address + ins[-1].size)]

    def at(self, va):
        """含 va 的指令（从函数入口线性反汇编）。"""
        fs, _ = self.fn_start(va)
        if fs is None:
            return None, None
        for ins in self.md.disasm(self.data[self.off(fs):self.off(va) + 16], fs):
            if ins.address <= va < ins.address + ins.size:
                return fs, ins
            if ins.address > va:
                break
        return fs, None

    def fn_start(self, va, maxback=0x1000):
        i = self.off(va)
        lo = max(self.traw, i - maxback)
        while i > lo:
            if self.data[i - 1] == 0xCC and self.data[i] != 0xCC:
                return self.tva + (i - self.traw), None
            i -= 1
        return None, None

    def find_dword(self, val, secs=None):
        pat = struct.pack("<I", val)
        out = []
        for name, sva, _vsz, raw, rsz in self.secs:
            if secs and name not in secs:
                continue
            sb = self.data[raw:raw + rsz]
            k = sb.find(pat)
            while k >= 0:
                out.append((name, sva + k))
                k = sb.find(pat, k + 1)
        return out

    def e8e9_all(self):
        """全 .text 一次扫描：{直接目标: [(站, call/jmp), …]}（E8/E9 rel32，目标须在 .text）。"""
        if not hasattr(self, "_e8e9"):
            tb = self.tbytes
            out = {}
            for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
                k = tb.find(bytes([op]))
                while k >= 0 and k + 5 <= len(tb):
                    t = (self.tva + k + 5 + struct.unpack_from("<i", tb, k + 1)[0]) & 0xFFFFFFFF
                    if self.in_text(t):
                        out.setdefault(t, []).append((self.tva + k, kind))
                    k = tb.find(bytes([op]), k + 1)
            self._e8e9 = out
        return self._e8e9

    def e8e9(self, target):
        return sorted(self.e8e9_all().get(target, []))


def vt_slot_count(pe, vt):
    n = 0
    while pe.in_text(pe.r32(vt + 4 * n)):
        n += 1
    return n


def entries(pe):
    """候选函数入口：int3 填充后的首字节 ∪ E8/E9 目标 ∪ 非 .text 节指向 .text 的 dword。"""
    s = set()
    tb = pe.tbytes
    k = tb.find(b"\xcc")
    while k >= 0:
        j = k
        while j < len(tb) and tb[j] == 0xCC:
            j += 1
        if j < len(tb):
            s.add(pe.tva + j)
        k = tb.find(b"\xcc", j)
    for op in (0xE8, 0xE9):
        k = tb.find(bytes([op]))
        while k >= 0 and k + 5 <= len(tb):
            t = (pe.tva + k + 5 + struct.unpack_from("<i", tb, k + 1)[0]) & 0xFFFFFFFF
            if pe.in_text(t):
                s.add(t)
            k = tb.find(bytes([op]), k + 1)
    for name, sva, _vsz, raw, rsz in pe.secs:
        if name == ".text":
            continue
        for k, (v,) in enumerate(struct.iter_unpack("<I", pe.data[raw:raw + (min(_vsz, rsz) & ~3)])):
            if pe.in_text(v):
                s.add(v)
    return sorted(s)


def sweep(pe, watch):
    """全 .text 线性扫描（自候选入口）。返回：call [reg+0x78] 站、watch 目标出现站、call/jmp 直接目标计数、
    调用站→所在入口（仅 0x6f26b980／0x6f26b710 的调用站与 call [reg+0x78] 站）。"""
    es = entries(pe)
    mark = bytearray(pe.tsz)
    tb = pe.tbytes
    call78, whits, direct = [], [], {}
    owner = {}
    whex = ["0x%08x" % w for w in watch]
    for e in es:
        if QUICK and e > pe.tva + 0x40000:
            break
        o = e - pe.tva
        for ins in pe.md_fast.disasm(tb[o:o + 0x2000], e):
            a = ins.address
            i = a - pe.tva
            if mark[i]:
                break
            mark[i] = 1
            m, ops = ins.mnemonic, ins.op_str
            if m in ("call", "jmp") and not ops.startswith("dword"):
                try:
                    direct[int(ops, 16)] = direct.get(int(ops, 16), 0) + 1
                except ValueError:
                    pass
                if m == "call" and ops in ("0x%x" % VM_PUSH, "0x%x" % VM_POP):
                    owner[a] = e
            if m == "call" and ops.startswith("dword ptr [") and ops.endswith(" + 0x78]"):
                call78.append((a, e, ops))
                owner[a] = e
            for w in whex:
                if w in ops:
                    whits.append((a, e, m, ops))
            if m == "int3":
                break
            if m in ("ret", "jmp") and not ops.startswith("dword"):
                n = i + ins.size
                if n < len(tb) and tb[n] == 0xCC:
                    break
    return len(es), call78, whits, direct, owner


def ins_text(i):
    """指令文本：助记符＋（有操作数时）一个空格＋操作数（裸 ret 不带尾空格）。"""
    return i.mnemonic + (" " + i.op_str if i.op_str else "")


def fmt_seq(ins):
    return [ins_text(i) for i in ins]


def pin_list(pe, tag, pins):
    bad = 0
    for va, text in pins:
        fs, ins = pe.at(va)
        got = ins_text(ins) if ins is not None else "<未解码>"
        if got != text:
            bad += 1
            p("      0x%08x 期望 %r 实得 %r" % (va, text, got))
    chk(tag, bad == 0, "%d 处语义钉值不符=%d" % (len(pins), bad))


def pin_seq(pe, tag, fn_va, sub, extra=""):
    seq = fmt_seq(pe.body(fn_va))
    k = 0
    for s in seq:
        if k < len(sub) and s == sub[k]:
            k += 1
    chk(tag, k == len(sub), "0x%08x 调用/关键指令子序列 %d 项按序命中=%d%s"
        % (fn_va, len(sub), k, ("；" + extra) if extra else ""))


def class_of_chd(pe, chd):
    """CHD→所属类名：找指向它的 COL（COL+0x10==chd 且 sig 0），取 COL 的 TD 名。"""
    for sec, r in pe.find_dword(chd, (".rdata", ".data")):
        col = r - 0x10
        if pe.sec_of(col) not in (".rdata", ".data"):
            continue
        if pe.r32(col) != 0:
            continue
        td = pe.r32(col + 0xc)
        if pe.sec_of(td) not in (".rdata", ".data"):
            continue
        return pe.cstr(td + 8, 80)
    return None


def rtti_class(pe, name):
    """类名串→TD→COL→vtable 列表（与 probe_e0211_rtti.locate_class 同构）。"""
    pat = (".?AV" + name + "@@\x00").encode()
    out = {"name": name, "td": None, "col": None, "vts": []}
    for sec, sva, _vsz, raw, rsz in pe.secs:
        if sec not in (".rdata", ".data"):
            continue
        sb = pe.data[raw:raw + rsz]
        k = sb.find(pat)
        while k >= 0:
            td = sva + k - 8
            if out["td"] is None:
                out["td"] = td
            for s2, r in pe.find_dword(td, (".rdata", ".data")):
                col = r - 0xc
                if (s2 in (".rdata", ".data") and pe.r32(col) == 0
                        and pe.r32(r - 8) < 0x10000 and pe.r32(r - 4) < 0x10000):
                    chd = pe.r32(r + 4)
                    if pe.sec_of(chd) in (".rdata", ".data") and 0 < pe.r32(chd + 8) < 64:
                        out["col"] = col
                        for s3, vr in pe.find_dword(col, (".rdata", ".data")):
                            out["vts"].append(vr + 4)
            k = sb.find(pat, k + 1)
    return out


def native_table(pe):
    """JASS 原生注册站：push sig(68) ; mov edx,name(ba) ; mov ecx,fn(b9) ; call。"""
    tb = pe.tbytes
    rows = []
    i = tb.find(b"\xba")
    while i >= 0:
        if i + 16 <= len(tb) and i >= 5 and tb[i + 5] == 0xB9 and tb[i + 10] == 0xE8 and tb[i - 5] == 0x68:
            sig = struct.unpack_from("<I", tb, i - 4)[0]
            name = struct.unpack_from("<I", tb, i + 1)[0]
            fn = struct.unpack_from("<I", tb, i + 6)[0]
            if (pe.sec_of(name) in (".rdata", ".data") and pe.in_text(fn)
                    and pe.sec_of(sig) in (".rdata", ".data")):
                s = pe.cstr(name, 64)
                g = pe.cstr(sig, 64)
                site = pe.tva + i
                if s and re.fullmatch(r"[A-Za-z0-9_]+", s) and g.startswith("("):
                    tgt = (site + 15 + struct.unpack_from("<i", tb, i + 11)[0]) & 0xFFFFFFFF
                    rows.append((site, g, s, fn, tgt))
        i = tb.find(b"\xba", i + 1)
    rows.sort()
    return rows


def before(pe, entry, site, n):
    """调用站 site 之前的 n 条指令（自 entry 线性反汇编）。"""
    seq = []
    for ins in pe.md.disasm(pe.data[pe.off(entry):pe.off(site) + 16], entry):
        if ins.address >= site:
            break
        seq.append(ins_text(ins))
    return seq[-n:]


def verified_entries(pe, extra=()):
    """可信函数入口全集：E8/E9 直接目标 ∪ 非 .text 节指向 .text 的 dword（vt 槽／函数指针表）∪ .text 内
    push/mov r32,/mov r/m32, 的 imm32 所指且前邻 int3 填充的地址（回调函数指针实参）∪ 额外给定（原生注册体）。"""
    s = set(pe.e8e9_all())
    for name, sva, _vsz, raw, rsz in pe.secs:
        if name == ".text":
            continue
        for _k, (v,) in enumerate(struct.iter_unpack("<I", pe.data[raw:raw + (min(_vsz, rsz) & ~3)])):
            if pe.in_text(v):
                s.add(v)
    tb = pe.tbytes

    def take(k):
        if 0 <= k <= len(tb) - 4:
            v = struct.unpack_from("<I", tb, k)[0]
            o = v - pe.tva
            if 0 < o < len(tb) and tb[o - 1] == 0xCC:
                s.add(v)

    for ops, off in (((0x68,), 1),) + tuple(((op,), 1) for op in range(0xB8, 0xC0)):
        k = tb.find(bytes(ops))
        while k >= 0:
            take(k + off)
            k = tb.find(bytes(ops), k + 1)
    k = tb.find(b"\xc7")
    while k >= 0:
        modrm = tb[k + 1] if k + 1 < len(tb) else 0xFF
        if (modrm >> 3) & 7 == 0:
            mod, rm = modrm >> 6, modrm & 7
            for off in ((6,) if mod == 0 and rm == 5 else (2,) if mod == 0 else (3,) if mod == 1 else (6,)):
                take(k + off)
        k = tb.find(b"\xc7", k + 1)
    return sorted(s | set(extra))


def confirmed_entry(pe, site, tlist, maxback=0x2000, tries=16):
    """可信入口确认：取 ≤site 的最近可信入口做「到函数边界止」的线性反汇编（遇 int3、或 ret/jmp 后紧跟 int3 即止），
    恰落在 site 即确认；返回入口地址或 None。"""
    i = bisect.bisect_right(tlist, site) - 1
    if i >= 0 and tlist[i] == site:
        return site
    n = 0
    while i >= 0 and site - tlist[i] <= maxback and n < tries:
        fs = tlist[i]
        for ins in pe.md.disasm(pe.data[pe.off(fs):pe.off(site) + 16], fs):
            if ins.address == site:
                return fs
            if ins.address > site or ins.mnemonic == "int3":
                break
            if ins.mnemonic in ("ret", "jmp") and not ins.op_str.startswith("dword"):
                nxt = ins.address + ins.size
                if pe.in_text(nxt) and pe.data[pe.off(nxt)] == 0xCC:
                    break
        i -= 1
        n += 1
    return None


def run_probe():
    BUF.seek(0)
    BUF.truncate(0)
    STATE["pass"] = STATE["fail"] = 0
    p("E-0211 增补（boolexpr 求值体）零桥静态探针 probe_e0211_boolexpr_static.py v1（BOOLEXPR-EV，2026-12-04）")
    sha = sha256_file(GAME_DLL)
    p("目标: Game.dll sha256 %s" % sha)
    chk("S0.1", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    pe = PE(GAME_DLL)
    p("约定: .text VA 0x%08x 大小 0x%x；TD 名=.?AV<名>@@；COL{sig=0,off,cd,TD,CHD}；vt=COL 引用+4；"
      "fourCC 文本=位型小端字节倒读；capstone %s 线性反汇编文本原样入档" % (pe.tva, pe.tsz, capstone.__version__))

    # ---------------- S1 RTTI 类族 ----------------
    p("\n§1 RTTI 类族（TD→COL→vt；槽7=tag getter；槽22=名 getter；槽30=vt+0x78 求值体）")
    family = []
    for (nm, td, col, vt, nslots, s7, tag, s22, s30, gvt, g0, alloc, ctor) in CLASSES:
        r = rtti_class(pe, nm)
        ok = r["td"] == td and r["col"] == col and r["vts"] == [vt]
        chk("S1.%s" % nm, ok, "TD=0x%08x COL=0x%08x vt=0x%08x（实得 TD=%s COL=%s vt=%s）"
            % (td, col, vt, "0x%08x" % r["td"] if r["td"] else None,
               "0x%08x" % r["col"] if r["col"] else None, ["0x%08x" % v for v in r["vts"]]))
        cnt = vt_slot_count(pe, vt)
        # CBooleanNot 的 vt 是类族末张：其后紧跟类名字符串池（vt+0x7c 起即 "CBooleanAnd\0"），
        # 首 dword 恰落 .text 数值区间，会被「非 .text 即止」的槽数法多算一槽
        tail = (cnt == nslots + 1 and nm == "CBooleanNot" and pe.cstr(vt + 4 * nslots, 16) == "CBooleanAnd")
        f7, f22, f30 = pe.r32(vt + 0x1c), pe.r32(vt + 0x58), pe.r32(vt + 0x78)
        i7 = pe.md.disasm(pe.data[pe.off(f7):pe.off(f7) + 8], f7).__next__()
        i22 = pe.md.disasm(pe.data[pe.off(f22):pe.off(f22) + 8], f22).__next__()
        name_str = pe.r32(s22 + 1)
        chk("S1.%s.slots" % nm, (cnt == nslots or tail) and f7 == s7 and f22 == s22 and f30 == s30
            and i7.mnemonic == "mov" and i7.op_str == "eax, 0x%08x" % tag
            and i22.mnemonic == "mov" and pe.cstr(name_str, 40) == nm,
            "槽数=%d%s 槽7=0x%08x→'%s'(0x%08x) 槽22=0x%08x→\"%s\" 槽30=0x%08x"
            % (nslots, "（末槽后为字符串池 %r）" % pe.cstr(vt + 4 * nslots, 12) if tail else "",
               f7, tag_text(tag), tag, f22, pe.cstr(name_str, 40), f30))
        family.append((nm, td, vt, tag, s30))
        p("    vt 0x%08x 全槽: %s" % (vt, " ".join("%08x" % pe.r32(vt + 4 * k) for k in range(nslots))))

    # ---------------- S2 生成器与注册 ----------------
    p("\n§2 InstanceGenerator<T>（vt 3 槽；slot0=取分配器→池分配＋默认构造）与 AGILE 类型注册（本 tag／父 tag／生成器）")
    GENS = [  # (类名, 生成器 TD, thunk, 生成器全局, 父 tag 取常量函数, 父 tag, 本 tag, 分配器全局, 元素大小, 静态初始化站,
             #  生成器全局取址函数（slot0 内 call），池初始化首参)
        ("CBooleanAnd",      0x6FB83274, 0x6F1F2B00, 0x6FBE4438, 0x6F1E2AD0, 0x62626F70, 0x62416E64, 0x6FBE443C, 0x2C, 0x6F006600,
         0x6F1E4360, 1),
        ("CBooleanBinaryOp", 0x6FB83204, 0x6F1F2B20, 0x6FBE4450, 0x6F1E2AE0, 0x62457870, 0x62626F70, 0x6FBE4454, 0x2C, 0x6F006630,
         0x6F1E4370, 1),
        ("CBooleanExpr",     0x6FB830D4, 0x6F1F2B40, 0x6FBE4468, 0x6F0219A0, 0x2B773361, 0x62457870, 0x6FBE446C, 0x24, 0x6F006660,
         0x6F1E4380, 1),
        ("CBooleanNot",      0x6FB83340, 0x6F1F2B60, 0x6FBE4480, 0x6F1E2AE0, 0x62457870, 0x624E6F74, 0x6FBE4484, 0x28, 0x6F006690,
         0x6F1E4390, 1),
        ("CBooleanOr",       0x6FB832DC, 0x6F1F2B80, 0x6FBE4498, 0x6F1E2AD0, 0x62626F70, 0x2B624F72, 0x6FBE449C, 0x2C, 0x6F0066C0,
         0x6F1E43A0, 1),
        ("CFilterFunc",      0x6FB8319C, 0x6F1F2BA0, 0x6FBE4408, 0x6F1E2AE0, 0x62457870, 0x2B666C74, 0x6FBE440C, 0x28, 0x6F0066F0,
         0x6F1E43B0, 0x80),
    ]
    by_name = {c[0]: c for c in CLASSES}
    for (nm, gtd, thunk, gobj, pget, ptag, otag, aobj, esz, init, gget, n0) in GENS:
        c = by_name[nm]
        vt, gvt, g0, alloc, td = c[3], c[9], c[10], c[11], c[1]
        g = rtti_class(pe, "?$InstanceGenerator@V%s@@" % nm)       # 全名 .?AV?$InstanceGenerator@V<类>@@@@
        gs = [pe.r32(gvt + 4 * k) for k in range(3)]
        # 三类小体尾随他函数、无 int3 填充：只取定长前缀（slot0=5 条、thunk=6 条、静态初始化=6 条）
        s0 = fmt_seq(pe.body(gs[0]))[:5]
        ac = fmt_seq(pe.body(alloc))
        pget_ins = pe.md.disasm(pe.data[pe.off(pget):pe.off(pget) + 8], pget).__next__()
        th = fmt_seq(pe.body(thunk))[:6]
        want_th = ["push 0x%08x" % gobj, "call 0x%08x" % pget, "mov edx, eax",
                   "mov ecx, 0x%08x" % otag, "call 0x6f0308c0", "ret"]
        it_ins = pe.body(init)[:8]
        it = fmt_seq(it_ins)[:6]
        dt_thunk = int(it_ins[4].op_str, 16)            # atexit 登记的分配器析构 thunk（.text）
        want_it = ["push %s" % ("0x%x" % n0 if n0 >= 10 else "%d" % n0), "push 0x%x" % esz, "mov ecx, 0x%08x" % aobj,
                   "call 0x6f04d0a0", "push 0x%08x" % dt_thunk, "mov dword ptr [0x%08x], 0x%08x" % (gobj, gvt)]
        want_dtor = ["mov ecx, 0x%08x" % aobj, "jmp 0x6f04d0e0"]
        last_vt = [s for s in ac if s.startswith("mov dword ptr [edi], 0x")][-1]
        chk("S2.%s.gen" % nm, g["td"] == gtd and g["vts"] == [gvt] and vt_slot_count(pe, gvt) == 3
            and gs[0] == g0 and len(s0) == 5 and s0[0] == "push 0" and s0[1] == "call 0x%08x" % gget
            and s0[2] == "lea ecx, [eax + 4]" and s0[3] == "call 0x%08x" % alloc and s0[4] == "ret"
            and ("push 0x%08x" % (td + 8)) in ac and "call 0x6f04d150" in ac
            and "mov dword ptr [edi], 0x6f950bd0" in ac and ac[-1] == "ret 4" and last_vt == "mov dword ptr [edi], 0x%08x" % vt,
            "生成器 TD=0x%08x vt=0x%08x 槽={%s}；slot0=%s；分配＋构造体 0x%08x 以 RTTI 名串 0x%08x 调 FUN_6f04d150 "
            "并终写 vt 0x%08x" % (gtd, gvt, ",".join("%08x" % x for x in gs), " ; ".join(s0), alloc, td + 8, vt))
        chk("S2.%s.reg" % nm, th == want_th and it == want_it and fmt_seq(pe.body(dt_thunk, 0x10))[:2] == want_dtor
            and it_ins[6:8] and fmt_seq(it_ins[6:8]) == ["call 0x6f77121f", "pop ecx"]
            and pget_ins.mnemonic == "mov" and pget_ins.op_str == "eax, 0x%08x" % ptag,
            "注册 thunk 0x%08x：FUN_6f0308c0(本 tag '%s', 父 tag '%s', &生成器[0x%08x])；"
            "分配器 0x%08x 由 0x%08x 初始化 FUN_6f04d0a0(分配器,%s,0x%x) 并 atexit 登记析构 thunk 0x%08x"
            "（mov ecx,分配器; jmp 0x6f04d0e0），随后装生成器 vt 0x%08x"
            % (thunk, tag_text(otag), tag_text(ptag), gobj, aobj, init, want_it[0][5:], esz, dt_thunk, gvt))
    pin_seq(pe, "S2.regsite", 0x6F1C9460,
            ["call 0x6f1f2bc0", "call 0x6f1f2b40", "call 0x6f1f2b20", "call 0x6f1f2b00",
             "call 0x6f1f2b80", "call 0x6f1f2b60", "call 0x6f1f2ba0"],
            extra="FUN_6f1c9460 依次调根 thunk 与六类注册 thunk")
    pin_list(pe, "S2.regbody", [
        (0x6F030973, "mov dword ptr [esi + 0x7c], 1"),
        (0x6F03097A, "mov dword ptr [esi + 0x78], eax"),
        (0x6F030A3A, "mov dword ptr [esi + 0x70], edi"),
    ])

    # ---------------- S3 六求值体 ----------------
    p("\n§3 六求值体（vt+0x78 槽30；thiscall，ECX=this，零栈参，EAX=0/1）")
    EVAL_SHA = {}
    for (nm, _td, _col, _vt, _n, _s7, _tag, _s22, s30, _g, _g0, _a, _c) in CLASSES:
        ins = pe.body(s30, 0x100)
        b = pe.data[pe.off(s30):pe.off(ins[-1].address + ins[-1].size)]
        h = hashlib.sha256(b).hexdigest()
        EVAL_SHA[nm] = h
        p("  %s::eval 0x%08x（%d B，sha256 %s…）" % (nm, s30, len(b), h[:16]))
        for i in ins:
            p("      0x%08x: %s" % (i.address, ins_text(i)))
    chk("S3.count", len(EVAL_SHA) == 6, "六求值体字节段取齐")
    pin_list(pe, "S3.And", [
        (0x6F1E0423, "mov ecx, dword ptr [esi + 0x24]"), (0x6F1E042C, "call dword ptr [eax + 0x78]"),
        (0x6F1E0433, "mov ecx, dword ptr [esi + 0x28]"), (0x6F1E043C, "call dword ptr [eax + 0x78]"),
        (0x6F1E0443, "mov eax, 1"), (0x6F1E044A, "xor eax, eax")])
    pin_list(pe, "S3.base", [
        (0x6F1E0450, "mov eax, 1"), (0x6F1E0455, "ret"), (0x6F1E0460, "mov eax, 1"), (0x6F1E0465, "ret")])
    pin_list(pe, "S3.Not", [
        (0x6F1E0470, "mov ecx, dword ptr [ecx + 0x24]"), (0x6F1E0479, "call dword ptr [eax + 0x78]"),
        (0x6F1E0480, "mov eax, 1"), (0x6F1E0486, "xor eax, eax")])
    pin_list(pe, "S3.Or", [
        (0x6F1E0493, "mov ecx, dword ptr [esi + 0x24]"), (0x6F1E049C, "call dword ptr [eax + 0x78]"),
        (0x6F1E04A3, "mov ecx, dword ptr [esi + 0x28]"), (0x6F1E04AC, "call dword ptr [eax + 0x78]"),
        (0x6F1E04B3, "mov eax, 1"), (0x6F1E04BA, "xor eax, eax")])
    pin_list(pe, "S3.Filter", [
        (0x6F1E04C7, "mov esi, dword ptr [ecx + 0x24]"), (0x6F1E04CC, "je 0x6f1e052b"),
        (0x6F1E04D4, "call 0x6f037350"), (0x6F1E04DF, "cmp dword ptr [eax + 0xc], 0x2b61676c"),
        (0x6F1E04ED, "cmp dword ptr [ecx + 0x20], 0"), (0x6F1E050A, "call 0x6f1da9a0"),
        (0x6F1E051F, "cmp esi, 1"), (0x6F1E0523, "cmove eax, dword ptr [ebp - 8]"),
        (0x6F1E052B, "mov eax, 1")])

    # ---------------- S4 构造器与布局 ----------------
    p("\n§4 默认构造器（vt 写站）与对象布局")
    BASE_STORES = ["mov dword ptr [edi], 0x6f950bd0", "mov dword ptr [edi + 0xc], 0xffffffff",
                   "mov dword ptr [edi + 0x10], 0xffffffff", "mov dword ptr [edi + 0x20], 0"]
    Z24, Z28 = "mov dword ptr [edi + 0x24], 0", "mov dword ptr [edi + 0x28], 0"
    STORE_ORDER = {  # vt 写相对于子式字段清零的先后按真字节
        "CBooleanExpr": ["VT"], "CFilterFunc": ["VT", 24], "CBooleanBinaryOp": ["VT", 24, 28],
        "CBooleanAnd": [24, 28, "VT"], "CBooleanOr": [24, 28, "VT"], "CBooleanNot": ["VT", 24],
    }
    for (nm, td, _col, vt, _n, _s7, _tag, _s22, _s30, _g, _g0, _alloc, ctor) in CLASSES:
        cs = fmt_seq(pe.body(ctor))
        stores = [s for s in cs if s.startswith("mov dword ptr [edi")]
        vtins = "mov dword ptr [edi], 0x%08x" % vt
        want = BASE_STORES + [{"VT": vtins, 24: Z24, 28: Z28}[k] for k in STORE_ORDER[nm]]
        chk("S4.%s" % nm, stores == want and "inc dword ptr [edi + 0x18]" in cs
            and cs.count("call 0x6f055c90") == 2 and "lea ecx, [edi + 0x14]" in cs,
            "构造器 0x%08x 字段写序=%s" % (ctor, " ; ".join(stores)))
    p("  布局（CAgent 基类 vt 0x6f950bd0）：+0x00 vt｜+0x04 引用计数｜+0x0c handle=-1｜+0x10 tag=-1｜"
      "+0x14 CAgentPtr 子对象(FUN_6f055c90×2)｜+0x18 计数(→1)｜+0x20 休眠旗标｜"
      "And/Or/BinaryOp：+0x24 左子式、+0x28 右子式（0x2c B）；Not：+0x24 子式（0x28 B）；"
      "Filter：+0x24 code 引用（0x28 B）；Expr：无（0x24 B）")

    # ---------------- S5 原生注册站 ----------------
    p("\n§5 JASS 原生注册站（push sig; mov edx,name; mov ecx,fn; call 0x6f7e3710）")
    rows = native_table(pe)
    chk("S5.table", len(rows) == 2582 and all(r[4] == JASS_REGISTER_NATIVE for r in rows),
        "全表 %d 行，注册调用目标全为 0x6f7e3710" % len(rows))
    stub = [r for r in rows if r[3] == STUB_NATIVE_FN]
    real = [r for r in rows if r[3] != STUB_NATIVE_FN]
    stub_fn_site = min(r[0] for r in stub)
    chk("S5.stubs", len(real) == 1291 and len(stub) == 1291 and len({r[2] for r in real}) == 1291
        and {r[2] for r in stub} == {r[2] for r in real}
        and fmt_seq(pe.body(STUB_NATIVE_FN, 0x20)) == ["xor eax, eax", "ret"],
        "同名第二遍注册 %d 行（站 0x%08x…0x%08x，所在函数 0x%08x）体全为桩 0x%08x＝xor eax,eax; ret；"
        "真表 %d 行名唯一，两名集合相同" % (len(stub), stub_fn_site, max(r[0] for r in stub),
                                       pe.fn_start(stub_fn_site)[0], STUB_NATIVE_FN, len(real)))
    NAT = {}
    for site, sig, name, fn, _tgt in real:
        NAT.setdefault(name, []).append((site, sig, fn))
    p("  SHA1(全表 site|sig|name|fn) = %s" % hashlib.sha1(
        "\n".join("0x%08x|%s|%s|0x%08x" % r[:4] for r in rows).encode("utf-8")).hexdigest())
    EXPECT_NAT = {
        "Condition": 0x6F1DB5C0, "Filter": 0x6F1E0720, "And": 0x6F1DA700, "Or": 0x6F1F17A0, "Not": 0x6F1F1600,
        "CreateTrigger": 0x6F1DEDA0,
        "TriggerAddCondition": 0x6F1F9050, "TriggerEvaluate": 0x6F1F90E0, "TriggerExecute": 0x6F1F9100,
        "TriggerClearConditions": 0x6F1F90C0, "TriggerRemoveCondition": 0x6F1FA450,
        "TriggerAddAction": 0x6F1F9010, "TriggerClearActions": 0x6F1F90A0, "TriggerRemoveAction": 0x6F1FA420,
        "EnableTrigger": 0x6F1E0010, "DisableTrigger": 0x6F1DFC50, "IsTriggerEnabled": 0x6F1E84B0,
        "GetTriggerEventId": 0x6F1E5D90, "GetTriggerUnit": 0x6F1E5E10,
        "GetTriggerPlayer": 0x6F1E5DF0, "GetTriggerWidget": 0x6F1E5E30, "GetTriggeringTrigger": 0x6F1E5ED0,
        "GetFilterUnit": 0x6F1E24D0, "GetEnumUnit": 0x6F1E21B0, "GetFilterPlayer": 0x6F1E24B0,
        "GetEnumPlayer": 0x6F1E2190, "GetFilterDestructable": 0x6F1E2470, "GetEnumDestructable": 0x6F1E2150,
        "GetFilterItem": 0x6F1E2490, "GetEnumItem": 0x6F1E2170,
        "ForGroup": 0x6F1E0C50, "ForForce": 0x6F1E0C30, "ForceEnumPlayers": 0x6F1E0D90,
        "EnumItemsInRect": 0x6F1E0230,
        "GroupEnumUnitsOfType": 0x6F1E6B50, "GroupEnumUnitsInRange": 0x6F1E6960,
        "GroupEnumUnitsInRect": 0x6F1E6A50, "GroupEnumUnitsOfPlayer": 0x6F1E6B10,
        "GroupEnumUnitsSelected": 0x6F1E6BF0,
    }
    bad = [n for n, va in EXPECT_NAT.items() if len(NAT.get(n, [])) != 1 or NAT[n][0][2] != va]
    chk("S5.names", all(len(NAT.get(n, [])) == 1 and NAT[n][0][2] == va for n, va in EXPECT_NAT.items()),
        "本面 %d 名原生各唯一注册且体地址与在档一致（不符=%s）" % (len(EXPECT_NAT), bad))
    for n in NATIVE_NAMES:
        site, sig, fn = NAT[n][0]
        p("    %-24s sig=%-44s 体=0x%08x 站=0x%08x" % (n, sig, fn, site))

    # ---------------- S6 创建链 ----------------
    p("\n§6 创建链：原生→AGILE 借出→生成器新建实例→装子式/装码→VM 句柄登记")
    pin_seq(pe, "S6.native.And", NAT["And"][0][2],
            ["call 0x6f1e2ac0", "call 0x6f0219f0", "push dword ptr [eax + 0x70]", "call 0x6f038b20", "push 1",
             "call 0x6f1012b0", "mov edi, dword ptr [eax + 0x54]", "call dword ptr [eax + 0x1c]", "call 0x6f02fbf0",
             "inc dword ptr [edi + 4]", "call 0x6f1cec10", "call 0x6f1cec10", "call 0x6f1e7590",
             "call 0x6f1c3200", "push 0", "push esi", "call 0x6f2651d0"],
            extra="And：取 'bAnd' 常量→类型节点→ctx(param_1=[节点+0x70]=生成器)→借出→[域对象+0x54]=新实例")
    pin_seq(pe, "S6.native.Or", NAT["Or"][0][2],
            ["call 0x6f1e2b00", "call 0x6f0219f0", "push dword ptr [eax + 0x70]", "call 0x6f038b20", "push 1",
             "call 0x6f1012b0", "call dword ptr [eax + 0x1c]", "call 0x6f02fbf0", "call 0x6f1cec10",
             "call 0x6f1cec10", "call 0x6f1e7590", "call 0x6f2651d0"], extra="Or：与 And 同形，tag '+bOr'")
    pin_seq(pe, "S6.native.Not", NAT["Not"][0][2],
            ["call 0x6f1e2af0", "call 0x6f0219f0", "push dword ptr [eax + 0x70]", "call 0x6f038b20", "push 1",
             "call 0x6f1012b0", "call dword ptr [eax + 0x1c]", "call 0x6f02fbf0", "call 0x6f1cec10",
             "call 0x6f1e2ae0", "call dword ptr [edx + 0x1c]", "call 0x6f02fbf0",
             "mov dword ptr [esi + 0x24], edi", "call 0x6f2651d0"],
            extra="Not：单子式内联写 [实例+0x24]（子式须 is-a 'bExp'）")
    CF_SEQ = ["call 0x6f1c3200", "push dword ptr [ebp + 8]", "call 0x6f266f90", "call 0x6f1e2b10",
              "call dword ptr [edx + 0x1c]", "call 0x6f02fbf0", "inc dword ptr [ebx + 4]", "call 0x6f1c3200",
              "push 0", "push esi", "call 0x6f2651d0"]
    pin_seq(pe, "S6.native.Condition", NAT["Condition"][0][2], CF_SEQ,
            extra="Condition：vm->FUN_6f266f90(code) 取 '+flt' 实例→is-a 校验→引用计数++→句柄登记")
    pin_seq(pe, "S6.native.Filter", NAT["Filter"][0][2], CF_SEQ,
            extra="Filter：与 Condition 同一调用序列（两原生仅地址不同）")
    chk("S6.Filter==Condition", [s for s in fmt_seq(pe.body(NAT["Filter"][0][2])) if s.startswith("call")]
        == [s for s in fmt_seq(pe.body(NAT["Condition"][0][2])) if s.startswith("call")],
        "Filter 与 Condition 两原生的 call 目标序列逐项相同")
    pin_list(pe, "S6.setter", [
        (0x6F1E759F, "call 0x6f1e2ae0"), (0x6F1E75B1, "call 0x6f02fbf0"), (0x6F1E75DF, "mov dword ptr [ebx + 0x24], esi"),
        (0x6F1E75E9, "call 0x6f1e2ae0"), (0x6F1E7629, "mov dword ptr [ebx + 0x28], esi"), (0x6F1E7630, "ret 8")])
    pin_list(pe, "S6.setcode", [
        (0x6F1E76B8, "call 0x6f269690"), (0x6F1E76C3, "call 0x6f1e2b20"), (0x6F1E7703, "mov dword ptr [ebx + 0x24], esi"),
        (0x6F1E770A, "ret 4")])
    chk("S6.setcode.slot", pe.r32(0x6F966D08 + 0x7C) == 0x6F1E76A0 and pe.r32(0x6F966D08 + 0x78) == 0x6F1E04C0,
        "CFilterFunc 独有槽31(+0x7c)=0x6f1e76a0 装码体（code 引用须 is-a 'hdlr' 0x68646c72），槽30=求值体")
    pin_list(pe, "S6.callcode", [
        (0x6F1DA9A3, "mov eax, dword ptr [ecx + 0x24]"), (0x6F1DA9AA, "mov eax, 1"),
        (0x6F1DA9B3, "push dword ptr [ebp + 0x18]"), (0x6F1DA9B6, "mov ecx, dword ptr [0x6fbe4238]"),
        (0x6F1DA9BC, "push dword ptr [ebp + 0x14]"), (0x6F1DA9BF, "push dword ptr [ebp + 0x10]"),
        (0x6F1DA9C2, "push dword ptr [ebp + 0xc]"), (0x6F1DA9C5, "push dword ptr [ebp + 8]"), (0x6F1DA9C8, "push eax"),
        (0x6F1DA9C9, "call 0x6f1bfac0"), (0x6F1DA9CF, "ret 0x14"),
        (0x6F1BFAC9, "lea ecx, [ebx + 0xc]"), (0x6F1BFACC, "call 0x6f1c6910"), (0x6F1BFB28, "mov dword ptr [edi], 0"),
        (0x6F1BFB50, "call 0x6f7e2fa0"), (0x6F1BFB9B, "ret 0x18"),
        (0x6F1C3200, "cmp dword ptr [ecx + 0x1c], 0"), (0x6F1C3205, "lea esi, [ecx + 0x1c]"),
        (0x6F1C3212, "call 0x6f1c1380"), (0x6F1C321E, "mov eax, dword ptr [esi]"), (0x6F1C3221, "ret")])
    p("  ⇒ 调码体 FUN_6f1da9a0(code 持有者, a1..a5) ret 0x14：[持有者+0x24] 内层码为空即返 1（不调 VM、不写出参）；"
      "否则按 (内层码,a1,a2,a3,a4,a5) 压栈、ECX=[0x6fbe4238] 宿主本身调 FUN_6f1bfac0(ret 0x18)。\n"
      "      槽栈对象＝[宿主+0x1c]（FUN_6f1c3200 惰建后返回），与宿主非同一对象：压/弹槽的 this 是它，调码的 this 是宿主。\n"
      "      FUN_6f1bfac0 入口无条件 [a1]=0（出参先清零）、[a2] 为空串则取 FUN_6f7e2f40([宿主+8])，调 0x6f7e2fa0 后 EAX=状态码返回；"
      "求值体只认状态码==1")
    pin_list(pe, "S6.handle", [
        (0x6F2652F9, "inc dword ptr [ebx]"), (0x6F2652FD, "mov dword ptr [ebx + 8], ecx"), (0x6F265304, "ret 8"),
        (0x6F265307, "xor eax, eax"),
        (0x6F1CEC50, "xor eax, eax"), (0x6F1CEC67, "call 0x6f268380"), (0x6F1CECAF, "inc dword ptr [edi + 4]")])
    pin_list(pe, "S6.ctx", [
        (0x6F038B38, "mov dword ptr [edi], 0x2b61676c"), (0x6F038B4B, "mov dword ptr [edi + 0x10], eax"),
        (0x6F038B6C, "mov dword ptr [edi + 0x28], 0xffffffff"), (0x6F038B73, "mov dword ptr [edi + 0x24], 0xffffffff"),
        (0x6F038B7D, "ret 4")])
    pin_seq(pe, "S6.1012b0", 0x6F1012B0,
            ["mov eax, dword ptr [0x6fbc5fb0]", "mov eax, dword ptr [eax + 0x10]", "call eax",
             "call dword ptr [edx + 0xc]", "call dword ptr [eax + 0x44]", "ret 4"],
            extra="FUN_6f1012b0：[ipse+0x10](ctx,0)→域对象 q；q 槽3(ctx)；q 槽17(ctx)")
    ab = rtti_class(pe, "CAgentBaseAbs")
    chk("S6.domainvt", ab["vts"] == [0x6F95288C] and pe.r32(0x6F95288C + 0xC) == 0x6F0F2350
        and pe.r32(0x6F95288C + 0x44) == 0x6F0F3350,
        "域对象类 CAgentBaseAbs vt=0x6f95288c：槽3=0x6f0f2350 槽17=0x6f0f3350")
    pin_list(pe, "S6.lend", [
        (0x6F0F3372, "call 0x6f0f2f30"), (0x6F0F337A, "call 0x6f0f3470"),
        (0x6F0F347A, "mov eax, dword ptr [ecx + 0x14]"), (0x6F0F3480, "mov eax, dword ptr [ecx + 0x18]"),
        (0x6F107F83, "mov eax, dword ptr [ecx + 0x254]"), (0x6F107F96, "call eax"), (0x6F107F99, "ret 0xc"),
        (0x6F030804, "mov edx, dword ptr [eax + 4]"), (0x6F030807, "mov ecx, dword ptr [eax]"),
        (0x6F03080B, "call 0x6f037350"), (0x6F030810, "mov ecx, dword ptr [ebp + 8]"),
        (0x6F030817, "call dword ptr [edx]"),
        (0x6F03081E, "call 0x6f03aa50"),
        (0x6F03AA61, "inc dword ptr [eax + 4]"), (0x6F03AA64, "mov dword ptr [ecx + 0x54], eax"),
        (0x6F03AA68, "ret 4")])
    pin_seq(pe, "S6.lendfire", 0x6F0F3470,
            ["lea eax, [ebp - 0xc]", "push eax", "push 2", "call 0x6f107f80"],
            extra="槽17→FUN_6f0f3470(生成器)：以 q 的 {handle,tag} 对与 kind=2 发事件，param=生成器")
    pin_seq(pe, "S6.handler", 0x6F0307E0,
            ["mov eax, edx", "dec ecx", "je 0x6f030831", "dec ecx", "je 0x6f030804", "dec ecx", "jne 0x6f03083b",
             "call 0x6f037350", "call dword ptr [edx]", "call 0x6f03aa50", "ret 4"],
            extra="事件处理器 FUN_6f0307e0：kind=2→q=解析{handle,tag}；实例=生成器.槽0()；FUN_6f03aa50(q,实例)→[q+0x54]")
    pin_seq(pe, "S6.install", 0x6F031CE0,
            ["push 0x6f0307e0", "call 0x6f1092e0", "push 0x6f02f040", "call 0x6f1093f0"],
            extra="AGILE 初始化 FUN_6f031ce0：装 [ipse+0x254]=0x6f0307e0（事件处理器）、改写 [ipse+0x10]=0x6f02f040（解析器）")
    pin_list(pe, "S6.resolver", [
        (0x6F1093F6, "test edx, edx"), (0x6F1093FC, "mov esi, 0x6f102450"), (0x6F109401, "cmovne esi, edx"),
        (0x6F109404, "mov dword ptr [ecx + 0x10], esi")])
    ipse_ctor = fmt_seq(pe.body(0x6F103D60, 0x1000))
    chk("S6.ipsector", "mov dword ptr [edi + 0x10], 0x6f102450" in ipse_ctor
        and any("[ecx + 0x254]" in s and s.startswith("mov dword ptr") for s in fmt_seq(pe.body(0x6F1092E0))),
        "Ipse 构造器 FUN_6f103d60 缺省装 +0x10=0x6f102450（十六分支分派器）；FUN_6f1092e0 写 [ipse+0x254]")

    # ---------------- S7 触发器衔接 ----------------
    p("\n§7 触发器衔接（原生→引擎方法）")
    pin_seq(pe, "S7.AddCondition", NAT["TriggerAddCondition"][0][2],
            ["call 0x6f1d1410", "xor eax, eax", "ret", "call 0x6f1cec10", "call 0x6f278820",
             "call 0x6f1c3200", "push 0", "push esi", "call 0x6f2651d0"],
            extra="TriggerAddCondition(t,c)：c 经 FUN_6f1cec10 解析→FUN_6f278820(c)→包装句柄")
    pin_seq(pe, "S7.Evaluate", NAT["TriggerEvaluate"][0][2], ["call 0x6f1d1410", "jmp 0x6f2798b0"],
            extra="TriggerEvaluate(t)：null→EAX=0；否则尾跳 FUN_6f2798b0")
    pin_seq(pe, "S7.Execute", NAT["TriggerExecute"][0][2], ["call 0x6f1d1410", "push 0", "call 0x6f279d30"],
            extra="TriggerExecute(t)：FUN_6f279d30(0)")
    pin_seq(pe, "S7.ClearConditions", NAT["TriggerClearConditions"][0][2], ["call 0x6f1d1410", "jmp 0x6f278e90"],
            extra="TriggerClearConditions(t)：尾跳 FUN_6f278e90")
    pin_list(pe, "S7.addcond.body", [
        (0x6F278853, "push 8"), (0x6F278855, "push -2"), (0x6F278857, "push 0x6fb88824"), (0x6F27885C, "push 0xc"),
        (0x6F278861, "call 0x6f120628"),
        (0x6F2788D8, "call 0x6f27a1a0"), (0x6F2788E2, "call 0x6f0219f0"), (0x6F278904, "call 0x6f1012b0"),
        (0x6F278909, "mov ecx, dword ptr [eax + 0x54]"), (0x6F278933, "call 0x6f1e2ae0"),
        (0x6F278980, "mov dword ptr [esi + 0x24], eax"), (0x6F2789C1, "mov dword ptr [ebx + 8], edi"),
        (0x6F2789DA, "mov eax, esi"), (0x6F2789F7, "ret 4")])
    pin_list(pe, "S7.addcond.link", [
        (0x6F2788BB, "mov ecx, dword ptr [esi + 0x34]"), (0x6F2788BE, "mov dword ptr [edx], ecx"),
        (0x6F2788C0, "mov eax, dword ptr [ecx + 4]"), (0x6F2788C3, "mov dword ptr [edx + 4], eax"),
        (0x6F2788C6, "mov dword ptr [ecx + 4], ebx"), (0x6F2788C9, "mov dword ptr [esi + 0x34], edx"),
        (0x6F27892C, "inc dword ptr [esi + 4]"), (0x6F2789BE, "inc dword ptr [esi + 4]")])
    chk("S7.addcond.tag", pe.cstr(0x6FB88824, 40) == ".?AUTriggerConditionNode@@"
        and pe.md.disasm(pe.data[pe.off(0x6F27A1A0):pe.off(0x6F27A1A0) + 8], 0x6F27A1A0).__next__().op_str
        == "eax, 0x74636e64" and pe.r32(0x6F9752A0 + 0x1C) == 0x6F27A2C0,
        "节点=0xc B「.?AUTriggerConditionNode@@」{+0/+4 链,+8 包装}；包装类型 tag 'tcnd'；包装+0x24=条件 boolexpr（须 is-a 'bExp'，否则置空）")
    pin_list(pe, "S7.loop", [
        (0x6F278BDD, "lea esi, [eax + 0x48]"), (0x6F278BE2, "call 0x6f039860"), (0x6F278BE7, "cmp eax, 6"),
        (0x6F278BFA, "cmp eax, 2"), (0x6F278C0B, "mov ebx, 1"), (0x6F278C10, "mov esi, dword ptr [esi + 0x38]"),
        (0x6F278C13, "test esi, esi"), (0x6F278C15, "jle 0x6f278c55"), (0x6F278C17, "mov ecx, dword ptr [esi + 8]"),
        (0x6F278C1A, "xor eax, eax"), (0x6F278C20, "mov ecx, dword ptr [ecx + 0x24]"),
        (0x6F278C29, "call dword ptr [eax + 0x78]"), (0x6F278C2E, "xor eax, eax"), (0x6F278C38, "mov ebx, 1"),
        (0x6F278C3F, "xor ebx, ebx"), (0x6F278C49, "mov edi, 1"), (0x6F278C4E, "mov esi, dword ptr [esi + 4]"),
        (0x6F278C53, "jg 0x6f278c17"), (0x6F278C59, "cmovne edi, ebx"), (0x6F278C5C, "mov eax, edi"),
        (0x6F278C6F, "ret")])
    pin_list(pe, "S7.agg", [
        (0x6F279179, "call 0x6f278bb0"), (0x6F279183, "cmp dword ptr [edi + 0x58], 1"), (0x6F279189, "sete bl"),
        (0x6F27918E, "cmp dword ptr [edi + 0x74], esi"), (0x6F279191, "setne al"), (0x6F279197, "call 0x6f039860"),
        (0x6F27919C, "cmp eax, 6"), (0x6F2791A1, "jmp dword ptr [eax*4 + 0x6f279210]"),
        (0x6F2791A8, "mov dword ptr [edi + 0x74], esi"), (0x6F2791AB, "mov eax, esi"), (0x6F2791B7, "xor eax, eax"),
        (0x6F2791BD, "sete al"), (0x6F2791C5, "test ebx, ebx"), (0x6F2791C7, "jne 0x6f279204"),
        (0x6F2791CC, "je 0x6f279204"), (0x6F2791D1, "lea eax, [ebx + 1]"), (0x6F2791DB, "test esi, esi"),
        (0x6F2791E1, "jne 0x6f2791e8"), (0x6F2791E6, "jne 0x6f279204"), (0x6F2791EB, "mov eax, 1"),
        (0x6F2791F7, "test esi, esi"), (0x6F2791F9, "jne 0x6f279204"), (0x6F2791FD, "jne 0x6f2791e8"),
        (0x6F279204, "mov dword ptr [edi + 0x74], esi"), (0x6F279207, "xor eax, eax")])
    jt = [pe.r32(0x6F279210 + 4 * k) for k in range(7)]
    chk("S7.jumptable", jt == [0x6F2791A8, 0x6F2791B4, 0x6F2791A8, 0x6F2791C5, 0x6F2791DB, 0x6F2791F7, 0x6F2791DB],
        "聚合器七槽跳表 0x6f279210=%s" % ",".join("%08x" % v for v in jt))
    pin_list(pe, "S7.agg.kind", [
        (0x6F279197, "call 0x6f039860"), (0x6F27919F, "ja 0x6f279204"),
        (0x6F2791A1, "jmp dword ptr [eax*4 + 0x6f279210]")])
    for tag_, va, end in (("折算环 FUN_6f278bb0", 0x6F278BB0, "ret"), ("聚合器 FUN_6f279170（含全部 kind 分支，止于末 ret 0x6f27920f；其后为跳表数据）", 0x6F279170, 0x6F27920F),
                          ("CAgentPtr 取整 FUN_6f039860", 0x6F039860, "ret"), ("句柄解析 FUN_6f037350", 0x6F037350, "all")):
        ins_all = pe.body(va, 0x400)
        if end == "all":
            n_ins = len(ins_all)
        elif end == "ret":
            n_ins = next(k for k, i in enumerate(ins_all) if i.mnemonic == "ret") + 1
        else:
            n_ins = next(k for k, i in enumerate(ins_all) if i.address > end)
        p("\n  %s 逐句（共 %d 条）：" % (tag_, n_ins))
        for ins in ins_all[:n_ins]:
            p("      0x%08x: %s" % (ins.address, ins_text(ins)))
    p("")
    pin_seq(pe, "S7.evaluate", 0x6F2798B0,
            ["push 0", "push esi", "push 2", "call 0x6f26b980", "call 0x6f279170", "push 1", "push 2", "call 0x6f26b710"],
            extra="FUN_6f2798b0：VM 槽2 压入 this（GetTriggeringTrigger）→聚合器→弹出")
    ev_seq = fmt_seq(pe.body(0x6F2798B0, 0x100))
    ev_seq = ev_seq[:next(k for k, s in enumerate(ev_seq) if s == "ret") + 1]
    chk("S7.evaluate.noinc", "inc dword ptr [esi + 0x58]" not in ev_seq
        and sum(s.startswith("call") for s in ev_seq) == 4,
        "TriggerEvaluate 体 0x6f2798b0 全程 %d 条、call %d 处，不增 [this+0x58]（fire/execute 才增）"
        % (len(ev_seq), sum(s.startswith("call") for s in ev_seq)))
    p("  FUN_6f2798b0 逐句：%s" % " ; ".join(ev_seq))
    pin_seq(pe, "S7.execute", 0x6F279D30,
            ["push 0", "push esi", "push 2", "call 0x6f26b980", "inc dword ptr [esi + 0x58]",
             "push dword ptr [ebp + 8]", "inc dword ptr [esi + 0x5c]", "call 0x6f279d80",
             "push 1", "push 2", "call 0x6f26b710"],
            extra="FUN_6f279d30(flag)：槽2 压入→eval 计数++→exec 计数++→动作环 FUN_6f279d80；全程不调聚合器/折算环")
    run_seq = fmt_seq(pe.body(0x6F279D80, 0x1000))
    want_run = ["inc dword ptr [ebx + 0x60]", "call 0x6f27a1b0", "call 0x6f1012b0", "push 0x80274",
                "push 0x80274", "call dword ptr [eax + 8]", "push dword ptr [ebx + 0x78]", "call 0x6f27a5e0"]
    k_run = 0
    for s in run_seq:
        if k_run < len(want_run) and s == want_run[k_run]:
            k_run += 1
    chk("S7.runner.noeval", k_run == len(want_run) and not any(
        s in ("call 0x6f278bb0", "call 0x6f279170") or (s.startswith("call dword ptr [") and s.endswith(" + 0x78]"))
        for s in run_seq),
        "动作环 FUN_6f279d80：借出 'tex' 执行对象→vt 槽2 初始化→FUN_6f27a5e0(动作链头 &this[0x3c], [this+0x78], flag)；"
        "体内无折算环/聚合器/vt+0x78 调用（子序列命中 %d/%d）" % (k_run, len(want_run)))
    pin_seq(pe, "S7.fire", 0x6F27C020,
            ["inc dword ptr [esi + 0x58]", "lea ecx, [esi + 0x64]", "call 0x6f039860", "test eax, eax",
             "je 0x6f27c049", "call 0x6f279170", "test eax, eax", "je 0x6f27c049",
             "inc dword ptr [esi + 0x5c]", "push 0", "call 0x6f279d80"],
            extra="fire FUN_6f27c020：eval 计数++→[this+0x64] kind==0 即返→聚合器真→exec 计数++→动作环(0)")

        # ---------------- S8 VM 槽栈 ----------------
    p("\n§8 VM 槽栈：压 FUN_6f26b980(vm,idx,值,旗)／弹 FUN_6f26b710(vm,idx,释放)／读顶 FUN_6f26b670(vm,idx)")
    pin_list(pe, "S8.api", [
        (0x6F26B678, "mov edx, dword ptr [ecx + eax*8 + 0x98]"), (0x6F26B683, "mov eax, dword ptr [ecx + eax*8 + 0x9c]"),
        (0x6F26B68A, "mov eax, dword ptr [eax + edx*4 - 4]"), (0x6F26B690, "jne 0x6f26b694"), (0x6F26B692, "xor eax, eax"),
        (0x6F26B98E, "shl edi, 4"), (0x6F26B994, "add edi, 0x94"), (0x6F26B99C, "call 0x6f2651d0"),
        (0x6F26B9EB, "mov dword ptr [edx], ebx"), (0x6F26B9EF, "ret 0xc"),
        (0x6F26B71A, "shl ecx, 4"), (0x6F26B71D, "add ecx, 0x94"), (0x6F26B725, "call 0x6f26b6a0"),
        (0x6F26B73F, "call 0x6f2662e0"), (0x6F26B749, "ret 8")])
    p("  槽=vm+0x94+idx*16{+0 容量,+4 计数,+8 基址,+0xc 粒度}；读顶=[基址+计数*4-4]，计数 0 即返 0；"
      "压先经 FUN_6f2651d0 派生句柄再入栈；弹出取顶后旗≠0 才经 FUN_6f2662e0 释放")
    p("  取值原生→槽号（体=vm 惰建→push idx→FUN_6f26b670）：")
    for name, slot in sorted(SLOT_NATIVES.items(), key=lambda kv: (kv[1], kv[0])):
        fn = NAT[name][0][2]
        seq = fmt_seq(pe.body(fn, 0x40))
        want = ["mov ecx, dword ptr [0x6fbe4238]", "call 0x6f1c3200",
                "push 0x%x" % slot if slot >= 10 else "push %d" % slot, "mov ecx, eax", "call 0x6f26b670"]
        chk("S8.slot.%s" % name, seq[:5] == want, "%s 0x%08x → 槽 %d" % (name, fn, slot))

    # ---------------- S8b 枚举回调：压槽→求值→（过则动作/入组）→弹槽 ----------------
    p("\n§8b 枚举回调与过滤上下文（压槽→filter vt+0x78→过则入组/动作→弹槽）")
    pin_seq(pe, "S8b.groupcb", 0x6F2162F0,
            ["mov eax, dword ptr [esi + 0x48]", "cmp dword ptr [esi + 0x4c], eax", "xor eax, eax", "ret",
             "mov edi, dword ptr [esi + 0x38]", "push ecx", "lea ecx, [ebp - 0x10]", "call 0x6f1b9690",
             "cmp eax, dword ptr [ecx + 0x30]", "call dword ptr [eax + 0xec]", "push 0",
             "push dword ptr [ebp - 0x10]", "push 7", "call 0x6f26b980", "call dword ptr [eax + 0x78]",
             "call 0x6f209ef0", "inc dword ptr [esi + 0x4c]", "push 1", "push 7", "call 0x6f26b710",
             "dec dword ptr [ecx + 4]", "call dword ptr [eax]", "mov eax, 1", "ret"],
            extra="组枚举逐单位回调 FUN_6f2162f0(ECX=单位, EDX=组)：上限门→单位引用→属主/类型门→槽7 压入引用→"
                  "[组+0x38] 过滤式求值→过则入组并计数→弹槽7→释放引用")
    pin_seq(pe, "S8b.selected", NAT["GroupEnumUnitsSelected"][0][2],
            ["call 0x6f037350", "cmp dword ptr [eax + 0xc], 0x2b61676c", "cmp dword ptr [edx + 0x20], 0",
             "push 0", "push esi", "push 7", "call 0x6f26b980", "call dword ptr [eax + 0x78]",
             "push esi", "call 0x6f209ef0", "push 1", "push 7", "call 0x6f26b710"],
            extra="GroupEnumUnitsSelected 原生内联同序（选中集逐项：句柄解析→'+agl'→未休眠→槽7→过滤式→入组→弹槽7）")
    pin_seq(pe, "S8b.enumsetup", 0x6F222C60,
            ["call dword ptr [edx + 0x1c]", "call 0x6f02fbf0", "mov dword ptr [edi + 0x38], esi",
             "mov eax, dword ptr [ebp + 0xc]", "mov dword ptr [edi + 0x48], eax",
             "mov eax, dword ptr [ebp + 0x10]", "mov dword ptr [edi + 0x40], eax",
             "mov eax, dword ptr [ebp + 0x14]", "mov dword ptr [edi + 0x4c], 0",
             "mov dword ptr [edi + 0x44], eax", "ret 0x10"],
            extra="组枚举参数落位 FUN_6f222c60(组, 过滤式, 上限, 属主, 类型)：过滤式须 is-a 'bExp' 否则置空；"
                  "[组+0x38]=过滤式 [+0x40]=属主 [-1 任意] [+0x44]=类型 [-1 任意] [+0x48]=上限 [0 不限] [+0x4c]=已入计数(清零)")
    pin_list(pe, "S8b.enumsetup.addr", [
        (0x6F222CB4, "mov dword ptr [edi + 0x38], esi"), (0x6F222CBA, "mov dword ptr [edi + 0x48], eax"),
        (0x6F222CC0, "mov dword ptr [edi + 0x40], eax"), (0x6F222CC6, "mov dword ptr [edi + 0x4c], 0"),
        (0x6F222CCD, "mov dword ptr [edi + 0x44], eax")])
    pin_seq(pe, "S8b.forceenum", 0x6F211290,
            ["call dword ptr [edx + 0x1c]", "call 0x6f02fbf0", "mov dword ptr [ebx + 0x38], esi",
             "push 0", "push esi", "push 8", "call 0x6f26b980", "call dword ptr [eax + 0x78]",
             "push 1", "push 8", "call 0x6f26b710", "call 0x6f209e10", "ret 0xc"],
            extra="ForceEnumPlayers 体 FUN_6f211290(力, 过滤式, 数量, 模式)：槽8 压入玩家→[力+0x38] 过滤式（假即出局）→弹槽8")
    pin_seq(pe, "S8b.forforce", 0x6F2121A0,
            ["call 0x6f1e2b20", "call dword ptr [edx + 0x1c]", "call 0x6f02fbf0", "mov dword ptr [ebx + 0x34], esi",
             "push 0", "push esi", "push 0xb", "call 0x6f26b980", "call 0x6f1da9a0", "call 0x6f7e3900",
             "push 1", "push 0xb", "call 0x6f26b710", "ret 4"],
            extra="ForForce 体 FUN_6f2121a0(力, code)：code 须 is-a 'hdlr' 存 [力+0x34]；16 槽位掩码内：槽 0xb 压入玩家→调 code→弹槽")
    pin_seq(pe, "S8b.forgroup", 0x6F2123D0,
            ["cmp dword ptr [eax + 0xc], 0x2b61676c", "cmp dword ptr [ecx + 0x20], 0", "push 0", "push esi", "push 0xa",
             "call 0x6f26b980", "call 0x6f1da9a0", "call 0x6f7e3900", "push 1", "push 0xa", "call 0x6f26b710", "mov eax, 1", "ret"],
            extra="ForGroup 逐成员回调 FUN_6f2123d0：'+agl' 且未休眠→槽 0xa 压入成员引用→调 code→弹槽")
    for tag_, va, s_filter, s_enum, key in (("可破坏物（destructable）枚举回调", 0x6F1DF8D0, "9", "0xc", "dest"),
                                            ("物品枚举回调", 0x6F1E98B0, "0xe", "0xd", "item")):
        pin_seq(pe, "S8b.%s" % key, va,
                ["push %s" % s_filter, "call 0x6f26b980", "call dword ptr [eax + 0x78]",
                 "push %s" % s_enum, "call 0x6f26b980", "call 0x6f1da9a0", "call 0x6f7e3900",
                 "push 1", "push %s" % s_enum, "call 0x6f26b710", "push 1", "push %s" % s_filter, "call 0x6f26b710", "ret"],
                extra="%s 0x%08x：槽 %s 压入→过滤式求值→过且有动作则槽 %s 压入→调动作→弹 %s→弹 %s"
                      % (tag_, va, s_filter, s_enum, s_enum, s_filter))
    p("  ⇒ 过滤上下文无专设对象：被枚举物经 VM 槽栈入槽（单位 7／玩家 8／可破坏物 9／组成员 0xa／ForForce 玩家 0xb／"
      "枚举动作侧 0xc–0xe），过滤式 vt+0x78 求值期间在栈；过滤式即 boolexpr 实例本身（Leaf＝CFilterFunc，其 +0x24 存 code 引用；"
      "Condition(f) 与 Filter(f) 同建此类），触发器侧则多一层 tcnd 包装（包装+0x24 存同一 boolexpr 实例）")

    # ---------------- S9 全 .text call [reg+0x78] 双通道 ----------------
    p("\n§9 全 .text「call dword ptr [reg+0x78]」站点：通道 A=自候选入口线性扫描；通道 B=字节样例 FF /2 disp=0x78＋逐命中局部反汇编")
    watch = DEAD_SITES + [0x6FBC5FB0]
    n_entries, call78, whits, direct, owner = sweep(pe, watch)
    A = sorted(a for a, _e, _o in call78)
    p("  候选入口 %d 个；通道 A 命中 %d 处" % (n_entries, len(A)))
    rawB = set()
    tb = pe.tbytes
    for modrm in list(range(0x50, 0x58)) + list(range(0x90, 0x98)):
        n = 3 if modrm < 0x80 else 6
        pat = bytes([0xFF, modrm, 0x78]) + (b"\x00\x00\x00" if n == 6 else b"")
        k = tb.find(pat)
        while k >= 0:
            rawB.add(pe.tva + k)
            k = tb.find(pat, k + 1)
    for modrm, n in ((0x54, 4), (0x94, 7)):
        for sib in range(0x100):
            pat = bytes([0xFF, modrm, sib, 0x78]) + (b"\x00\x00\x00" if n == 7 else b"")
            k = tb.find(pat)
            while k >= 0:
                rawB.add(pe.tva + k)
                k = tb.find(pat, k + 1)
    chk("S9.twochannel", sorted(rawB) == A,
        "通道 B 字节样例（FF /2：disp8 形 FF 5x/9x 78、disp32 形 FF 9x 78 00000000，含 SIB 形 FF 54/94 sib 78…）原始命中 %d 处，"
        "地址集合与通道 A 的 %d 处逐一相同" % (len(rawB), len(A)))
    # 可信入口确认：自 ≤站址的最近可信入口（E8/E9 目标∪vt 槽引用∪原生注册体）做边界内线性反汇编，恰落在站址
    TL = verified_entries(pe, [r[3] for r in real])
    ENTRIES = {}      # 站址 → 所属可信入口
    for a, e, ops in call78:
        fs = confirmed_entry(pe, a, TL)
        ENTRIES[a] = fs
        ctx = before(pe, fs, a, 3) if fs else []
        p("    0x%08x 入口=%-10s %-34s | %s" % (a, "0x%08x" % fs if fs else "<未确认>", ops, " ; ".join(ctx)))
    unconf = [a for a, fs in ENTRIES.items() if fs is None]
    p("  ⇒ 可信入口确认 %d 处，未确认 %d 处%s" % (len(A) - len(unconf), len(unconf),
                                             "（%s）" % " ".join("0x%08x" % a for a in sorted(unconf)) if unconf else ""))
    chk("S9.unconf", unconf == [0x6F378310, 0x6F75CF09],
        "未确认 %d 处＝非 boolexpr 面且所在函数起点无任何 dword/imm32 引用（0x6f3782ad／0x6f75ced0 前邻有 int3 填充但零引用）；"
        "其余 %d 处均自可信入口落定" % (len(unconf), len(A) - len(unconf)))
    BOOL_SITES = {0x6F1E042C: 0x6F1E0420, 0x6F1E043C: 0x6F1E0420, 0x6F1E0479: 0x6F1E0470,
                  0x6F1E049C: 0x6F1E0490, 0x6F1E04AC: 0x6F1E0490, 0x6F278C29: 0x6F278BB0,
                  0x6F216395: 0x6F2162F0, 0x6F1E6CEE: 0x6F1E6BF0, 0x6F211370: 0x6F211290,
                  0x6F1DF903: 0x6F1DF8D0, 0x6F1E9903: 0x6F1E98B0}
    chk("S9.boolexpr.sites", all(ENTRIES.get(a) == fs for a, fs in BOOL_SITES.items())
        and all(a in A for a in BOOL_SITES),
        "boolexpr 求值站 %d 处（算子递归 5＋触发器折算环 1＋枚举回调/原生 5）全部在表且各自自可信入口确认：%s"
        % (len(BOOL_SITES), " ".join("0x%08x∈0x%08x" % kv for kv in sorted(BOOL_SITES.items()))))

    # ---------------- S10 负结论双通道 ----------------
    p("\n§10 负结论（两独立通道）")
    NONTEXT = (".rdata", ".data", "_RDATA", ".rsrc", ".reloc")
    fam_tds = {c[1] for c in CLASSES}
    # (a) tcnd / trg 两 vt 仅 30 槽，+0x78 落非 .text；类层次不含 boolexpr 族 TD
    for nm, vt, tag in (("CTriggerCondition", 0x6F9752A0, 0x74636E64), ("CTriggerWar3", 0x6F975340, 0x2B747267)):
        r = rtti_class(pe, nm)
        cnt = vt_slot_count(pe, vt)
        beyond = pe.r32(vt + 0x78)
        f7 = pe.r32(vt + 0x1C)
        i7 = pe.md.disasm(pe.data[pe.off(f7):pe.off(f7) + 8], f7).__next__()
        chd = pe.r32(r["col"] + 0x10)
        arr, nb = pe.r32(chd + 0xC), pe.r32(chd + 8)
        bases = [pe.r32(pe.r32(arr + 4 * k)) for k in range(nb)]
        chk("S10.a.%s" % nm, r["vts"] == [vt] and cnt == 30 and not pe.in_text(beyond)
            and i7.op_str == "eax, 0x%08x" % tag and not (set(bases) & fam_tds),
            "%s vt=0x%08x 槽数=%d；vt+0x78=0x%08x（其上为类名字符串池 %r 的首 dword，非 .text 指针⇒无槽30）；"
            "槽7 tag='%s'；RTTI 基类 %d 项与 boolexpr 族 TD 无交"
            % (nm, vt, cnt, beyond, pe.cstr(vt + 0x78, 8), tag_text(tag), nb))
    p("  ⇒ 求值调用 [obj+0x78] 的接收者不可能是 tcnd/trg 对象；折算环先解引用 [包装+0x24] 再调")
    # (b) 六求值体在非 .text 节的 dword 出现恰为各自 vt 的槽30
    for (nm, td, _col, vt, _n, s7, _tag, _s22, s30, _g, _g0, _a, _c) in CLASSES:
        hs = pe.find_dword(s30, NONTEXT)
        chk("S10.b.%s" % nm, hs == [(".rdata", vt + 0x78)], "求值体 0x%08x 非 .text 引用=%s（恰为 vt 0x%08x 槽30）"
            % (s30, ["%s:0x%08x" % h for h in hs], vt))
    # (c) 派生自 CBooleanExpr 的类恰为六个（自身＋五派生）
    #     通道 A＝RTTI：类 TD 的 dword 出现分「自身 COL」与「基类描述符 BCD{TD,含基数,mdisp,pdisp,vtdisp,属性,所属 CHD}」
    #     （派生类的基类指针数组复用基类自己的 BCD，故 BCD 唯一）；引用该 BCD 的每个基类指针数组元素按区间归属到
    #     某 CHD，再经 CHD→COL→TD 归类
    #     通道 B＝AGILE 注册 thunk 的静态父 tag 树（'bExp' 闭包）
    TD_EXPR, NAME_EXPR = CLASSES[0][1], CLASSES[0][0]

    def chd_ok(c):
        s = pe.sec_of(c)
        return (s in (".rdata", ".data") and pe.sec_of(c + 0x10) == s and pe.r32(c) == 0 and pe.r32(c + 4) < 0x10000
                and 0 < pe.r32(c + 8) < 64 and pe.sec_of(pe.r32(c + 0xc)) in (".rdata", ".data"))

    def bare(tdname):
        if tdname and tdname.startswith(".?AV") and tdname.endswith("@@"):
            return tdname[4:-2]
        return tdname

    col_hits, bcd_hits, other_hits = [], [], []
    for _sec, rr in pe.find_dword(TD_EXPR, NONTEXT):
        c = pe.r32(rr + 4)
        if (rr >= pe.tend and pe.r32(rr - 0xc) == 0 and pe.r32(rr - 8) < 0x10000 and pe.r32(rr - 4) < 0x10000
                and chd_ok(c) and bare(class_of_chd(pe, c)) == NAME_EXPR):
            col_hits.append(rr - 0xc)
        elif (pe.r32(rr + 4) < 64 and chd_ok(pe.r32(rr + 0x18))
              and bare(class_of_chd(pe, pe.r32(rr + 0x18))) == NAME_EXPR):
            bcd_hits.append(rr)
        else:
            other_hits.append(rr)
    tabs = []  # 全部 CHD 的基类指针数组区间：(下界, 上界, CHD)
    for name, sva, _vsz, raw, rsz in pe.secs:
        if name not in (".rdata", ".data"):
            continue
        for k, (v,) in enumerate(struct.iter_unpack("<I", pe.data[raw:raw + (min(_vsz, rsz) & ~3)])):
            c = sva + 4 * k
            if v == 0 and chd_ok(c):
                tabs.append((pe.r32(c + 0xc), pe.r32(c + 0xc) + 4 * pe.r32(c + 8), c))
    owners, bcd_refs = set(), []
    for b in bcd_hits:
        for _s, r in pe.find_dword(b, (".rdata", ".data")):
            hs = [c for lo, hi, c in tabs if lo <= r < hi]
            bcd_refs.append("0x%08x→%s" % (r, ",".join(sorted(bare(class_of_chd(pe, c)) for c in hs)) or "<无归属>"))
            for c in hs:
                owners.add(bare(class_of_chd(pe, c)))
    want_owners = {c[0] for c in CLASSES}
    chk("S10.c.rtti", col_hits == [CLASSES[0][2]] and len(bcd_hits) == 1 and other_hits == [] and owners == want_owners,
        "通道 A（RTTI）：TD 0x%08x 非 .text dword 出现＝自身 COL %s、基类描述符 %s、其他 %s；引用该描述符的基类指针数组元素 %d 处（%s）"
        "归属类＝%s" % (TD_EXPR, ["0x%08x" % v for v in col_hits], ["0x%08x" % v for v in bcd_hits],
                       ["0x%08x" % v for v in other_hits], len(bcd_refs), " ".join(bcd_refs), sorted(owners)))
    p("  ⇒ 除自身与五派生外，无其他类派生自 CBooleanExpr")

    def getter_const(va):
        ins = pe.md.disasm(pe.data[pe.off(va):pe.off(va) + 8], va).__next__()
        return int(ins.op_str.split(", ")[1], 16) if ins.mnemonic == "mov" and ins.op_str.startswith("eax, 0x") else None

    parent, conflicts = {}, []
    for site, _k in pe.e8e9(0x6F0308C0):
        fs = pe.fn_start(site, 0x80)[0]
        if fs is None:
            continue
        ctx = before(pe, fs, site, 8)
        own = parent_tag = None
        for k, s in enumerate(ctx):
            if s.startswith("mov ecx, 0x"):
                own = int(s[11:], 16)
            if s.startswith("mov edx, 0x"):
                parent_tag = int(s[11:], 16)
            elif s == "mov edx, eax":
                parent_tag = None
                for t in reversed(ctx[:k]):
                    if t.startswith("call 0x"):
                        parent_tag = getter_const(int(t[5:], 16))
                        break
            if own is not None:
                if own in parent and parent[own] != parent_tag:
                    conflicts.append("tag '%s' 两处注册父 tag 不同" % tag_text(own))
                parent[own] = parent_tag
    TAG_EXPR = CLASSES[0][6]
    desc, frontier = {TAG_EXPR}, [TAG_EXPR]
    while frontier:
        for o, pt in parent.items():
            if pt == frontier[0] and o not in desc:
                desc.add(o)
                frontier.append(o)
        frontier.pop(0)
    want_tags = {c[6] for c in CLASSES}
    chk("S10.c.agile", desc == want_tags and len(parent) >= 6 and conflicts == [],
        "通道 B（FUN_6f0308c0 注册站静态父 tag 树，'bExp' 闭包）=%s（全树 %d 个 tag；同 tag 异父冲突 %d）"
        % (sorted(tag_text(t) for t in desc), len(parent), len(conflicts)))
    # (d) E-0239 未决①：未定义区两写站所在函数零调用者；[0x6fbc5fb0]（Ipse 调度器指针）写站全表与 +0x10 的改写链
    ADDR = 0x6FBC5FB0
    for t in DEAD_SITES:
        refs = [h for h in pe.find_dword(t)]
        wh = [h for h in whits if ("0x%08x" % t) in h[3]]
        chk("S10.d.0x%08x" % t, pe.e8e9(t) == [] and refs == [] and wh == [] and direct.get(t, 0) == 0,
            "0x%08x：E8/E9 直调=%d；全节 dword 引用=%d；全 .text 扫描直接目标计数=%d、操作数引用=%d（两通道皆零＝静态死函数）"
            % (t, len(pe.e8e9(t)), len(refs), direct.get(t, 0), len(wh)))
    w5fb0 = sorted(h for h in whits if ("0x%08x" % ADDR) in h[3])
    wrA = sorted(a for a, _e, _mn, ops in w5fb0 if ops.startswith("dword ptr [0x%08x]," % ADDR))
    rdA = [a for a, _e, _mn, _ops in w5fb0 if a not in wrA]
    # 通道 B：该地址 disp32 四字节在 .text 的全部出现，按其前导字节分类（moffs 形 A0–A3 无 ModRM；其余按操作码＋ModRM）
    pat = struct.pack("<I", ADDR)
    raw, k = [], tb.find(pat)
    while k >= 0:
        if tb[k - 1] in (0xA0, 0xA1, 0xA2, 0xA3):
            raw.append((pe.tva + k - 1, tb[k - 1], 0))
        elif (tb[k - 1] & 0xC7) == 0x05:
            raw.append((pe.tva + k - 2, tb[k - 2], tb[k - 1]))
        k = tb.find(pat, k + 1)
    WR_OPS = {0x01, 0x09, 0x11, 0x19, 0x21, 0x29, 0x31, 0x81, 0x83, 0x89, 0xA2, 0xA3, 0xC7}
    wrB = sorted(v for v, op, modrm in raw
                 if op in WR_OPS or (op == 0xFF and ((modrm >> 3) & 7) in (0, 1)))
    hist = {}
    for _v, op, _mr in raw:
        hist["%02X" % op] = hist.get("%02X" % op, 0) + 1
    chk("S10.d.writers", wrA == [0x6F032581, 0x6F033875, 0x6F036170, 0x6F036D64] and wrB == wrA
        and len(raw) == len(w5fb0),
        "[0x6fbc5fb0] 写站：通道 A（线性扫描，目的操作数）%d 处＝通道 B（disp32 四字节出现，按操作码分类 %s）中的写形 %d 处＝%s；"
        "读/取址形 %d 处" % (len(wrA), " ".join("%s×%d" % kv for kv in sorted(hist.items())), len(wrB),
                       " ".join("0x%08x" % a for a in wrA), len(rdA)))
    rows_d, ok_d = [], True
    WANT_FN = {0x6F032581: 0x6F032560, 0x6F033875: 0x6F0337F0, 0x6F036170: 0x6F035F30, 0x6F036D64: 0x6F036D40}
    for a in wrA:
        fs = confirmed_entry(pe, a, TL) or pe.fn_start(a, 0x1000)[0]
        n_sweep, n_e8e9, n_dword = direct.get(fs, 0), len(pe.e8e9(fs)), len(pe.find_dword(fs))
        dead = fs in DEAD_SITES
        ok_d = ok_d and fs == WANT_FN[a] and (
            (n_sweep == 0 and n_e8e9 == 0 and n_dword == 0) if dead else n_sweep + n_e8e9 > 0)
        rows_d.append("0x%08x（函数 0x%08x%s；直调 扫描 %d／E8E9 %d；dword 引用 %d）"
                      % (a, fs, "，未定义区" if dead else "", n_sweep, n_e8e9, n_dword))
    chk("S10.d.reach", ok_d and pe.e8e9(0x6F0337F0) == [(0x6F031D0E, "call")]
        and confirmed_entry(pe, 0x6F036170, TL) == 0x6F035F30,
        "写站可达性：%s" % " ； ".join(rows_d))
    pin_list(pe, "S10.d.live", [
        (0x6F033825, "push 0x978"), (0x6F03382A, "call 0x6f120628"), (0x6F033843, "call 0x6f103d60"),
        (0x6F033875, "mov dword ptr [0x6fbc5fb0], esi"),
        (0x6F031D09, "mov ecx, 0x69707365"), (0x6F031D0E, "call 0x6f0337f0"), (0x6F031D18, "mov esi, dword ptr [0x6fbc5fb0]"),
        (0x6F031D20, "push 0x6f0307e0"), (0x6F031D25, "call 0x6f1092e0"), (0x6F031D2A, "push 0x6f02f040"),
        (0x6F031D2F, "mov ecx, esi"), (0x6F031D31, "call 0x6f1093f0")])
    pin_list(pe, "S10.d.dead", [
        (0x6F03256D, "call 0x6f105930"), (0x6F032581, "mov dword ptr [0x6fbc5fb0], 0"),
        (0x6F036D50, "call 0x6f105930"), (0x6F036D64, "mov dword ptr [0x6fbc5fb0], edi")])
    pin_seq(pe, "S10.d.reset", 0x6F035F30,
            ["mov ebx, dword ptr [0x6fbc5fb0]", "call 0x6f105930", "mov dword ptr [0x6fbc5fb0], 0",
             "mov dword ptr [0x6fbe40a4], 0", "cmp dword ptr [ebp + 8], 0", "mov ecx, edi", "call 0x6f031ce0"],
            extra="重置体 FUN_6f035f30(arg)：析构并清零 Ipse 指针与 [0x6fbe40a4]；arg≠0 则以 AGILE 管理器再调 FUN_6f031ce0 重建")
    p("  ⇒ E-0239 未决①闭合：[0x6fbc5fb0] 的非零写站仅 0x6f033875（FUN_6f0337f0 新建 Ipse 后写入，唯一调用者＝AGILE 初始化 FUN_6f031ce0，")
    p("    以 tag 0x69707365 调用）；未定义区两写站所在函数静态死；0x6f036170 属重置体（清零后同体重建）。")
    p("    +0x10：构造器缺省 FUN_6f102450 随即被 FUN_6f031ce0 经 FUN_6f1093f0 改写为 FUN_6f02f040（ECX=同对象 esi=[0x6fbc5fb0]）——")
    p("    原判「运行期必非 Ipse 装载对象」不成立：是同一对象的解析器槽被覆写")
    # (e) 原生侧 tag 常量副本在非 .text 节零引用；vt 侧副本恰在各 vt 槽7
    copies_ok = all(pe.find_dword(cp, NONTEXT) == [] for cp, _t in NATIVE_TAG_COPIES)
    vt_ok = all(pe.find_dword(c[5], NONTEXT) == [(".rdata", c[3] + 0x1C)] for c in CLASSES)
    chk("S10.e", copies_ok and vt_ok and sorted(t for _a, t in NATIVE_TAG_COPIES) == sorted(c[6] for c in CLASSES),
        "原生侧常量副本 0x6f1e2ac0…0x6f1e2b10 六处在非 .text 节 dword 引用皆零（不驻任何静态 vt）；"
        "vt 侧副本 0x6f1e72b0…0x6f1e7300 六处各恰一次引用＝六类 vt 槽7；两侧 tag 位型集合相同")
    p("  ⇒ 增补S「tag getter 零 dword 命中」系扫描对象为原生侧常量副本；vtable 可经 RTTI COL 反推")

    # ---------------- S11 P④ 复核：kind 单元句柄/标签写站（两独立通道） ----------------
    p("\n§11 P④：触发器 kind 单元＝嵌 IntMini{vt,+4,句柄@+8,标签@+0xc} 于触发器 +0x48/+0x64；句柄/标签写站与挂接链"
      "——A＝触发器类地址带直接写；B＝经 IntMini 指针可达的被调体，再沿调用链上溯")
    md_d = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md_d.detail = True

    def body_d(va, maxbytes=0x2000):
        o = pe.off(va)
        out, chunk = [], pe.data[o:o + maxbytes]
        for ins in md_d.disasm(chunk, va):
            if ins.mnemonic == "int3":
                break
            out.append(ins)
            if ins.mnemonic in ("ret", "jmp") and not ins.op_str.startswith("dword"):
                n = ins.address + ins.size - va
                if n < len(chunk) and chunk[n] == 0xCC:
                    break
        return out

    def mem_stores(ins_list, disps):
        """内存操作数＝[基址寄存器+disp]（无变址）且带写 access 的指令（capstone detail）。"""
        res = []
        for ins in ins_list:
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_MEM and op.access & capstone.CS_AC_WRITE:
                    if op.mem.base != 0 and op.mem.index == 0 and op.mem.disp in disps:
                        res.append((ins.address, ins_text(ins)))
        return res

    def band_fns(lo, hi):
        """地址带内函数（int3 填充后起点→到边界止的线性反汇编）。"""
        res, o, end = [], pe.off(lo), pe.off(hi)
        while o < end:
            if pe.data[o] != 0xCC and pe.data[o - 1] == 0xCC:
                va = pe.tva + (o - pe.traw)
                b = body_d(va)
                if b:
                    res.append((va, b))
                    o = pe.off(b[-1].address + b[-1].size)
                    continue
            o += 1
        return res

    VT_TRIG, INTMINI_VT = 0x6F975340, 0x6F96FD88
    trig_vt = {pe.r32(VT_TRIG + 4 * k) for k in range(vt_slot_count(pe, VT_TRIG))}
    CELLS = (0x50, 0x54, 0x68, 0x6C, 0x70)             # 触发器侧：IntMini#1{句柄,标签}／IntMini#2{+4,句柄,标签}
    band = band_fns(0x6F277000, 0x6F27D000)
    evid, hitA, leaB = {}, [], []
    for fn, b in band:
        texts = fmt_seq(b)
        e = (fn in trig_vt or any("0x%x" % INTMINI_VT in t or "0x%x" % VT_TRIG in t or "call 0x6f039860" in t
                                  for t in texts))
        evid[fn] = e
        st = mem_stores(b, CELLS)
        if st:
            hitA.append((fn, st, e))
        if e:
            for k, ins in enumerate(b):
                if ins.mnemonic == "lea" and re.search(r"\[e\w\w \+ 0x(48|50|54|64|6c|70)\]$", ins.op_str):
                    tgt = next((q.op_str for q in b[k + 1:k + 11] if q.mnemonic == "call"), None)
                    leaB.append((ins.address, tgt))
    trig_writes = [(fn, st) for fn, st, e in hitA if e]
    other_writes = [(fn, len(st)) for fn, st, e in hitA if not e]
    n_evid = sum(evid.values())
    chk("S11.A", trig_writes == [(0x6F277600, [
            (0x6F2776C5, "mov dword ptr [edi + 0x50], 0xffffffff"), (0x6F2776CC, "mov dword ptr [edi + 0x54], 0xffffffff"),
            (0x6F2776EF, "mov dword ptr [edi + 0x68], 0"), (0x6F2776F6, "mov dword ptr [edi + 0x6c], 0xffffffff"),
            (0x6F2776FD, "mov dword ptr [edi + 0x70], 0xffffffff")])]
        and other_writes == [(0x6F2774D0, 5), (0x6F2798F0, 2), (0x6F27A3F0, 5), (0x6F27A5E0, 2), (0x6F27BC80, 2)],
        "通道 A：地址带 0x6f277000–0x6f27d000 共 %d 函数，具触发器类证据者 %d（CTriggerWar3 vt 槽／引 IntMini vt／引触发器 vt／"
        "调 FUN_6f039860）；其中写 +0x50/+0x54/+0x68/+0x6c/+0x70 者仅构造器 0x6f277600（初值 −1/−1、0、−1/−1）；"
        "无证据而写同偏移者 %s（他类旁证见 S11.A.other）" % (len(band), n_evid, " ".join("0x%08x×%d" % x for x in other_writes)))
    pin_list(pe, "S11.A.other", [
        (0x6F27755A, "mov dword ptr [edi + 0x34], 0x6f952aa0"),            # 0x6f2774d0：+0x34 写他类 vt（触发器 +0x34 是条件表头）
        (0x6F279B26, "mov ecx, dword ptr [edi + 0x50]"), (0x6F279B29, "call 0x6f7e3050"),   # 0x6f2798f0：+0x50 作串句柄交串核
        (0x6F27A574, "mov ecx, dword ptr [ebx + 0x54]"), (0x6F27A57B, "dec dword ptr [ecx + 4]"),   # 0x6f27a3f0：+0x54 是引用计数对象指针
        (0x6F27A611, "mov dword ptr [ecx + 0x68], eax"),                  # 0x6f27a5e0：+0x68/+0x6c 落位参（会话对象）
        (0x6F27BCB0, "mov ecx, dword ptr [ebx + 0x54]"), (0x6F27BCBB, "dec dword ptr [ecx + 4]"),
        (0x6F27BCD9, "mov dword ptr [ebx + 0x50], edx")])                 # 0x6f27bc80：+0x54 引用计数换手、+0x50 落位参
    want_B = [(0x6F278B24, "dword ptr [edx + 0xc]"), (0x6F278B31, "dword ptr [eax + 0xc]"), (0x6F278BDD, "0x6f039860"),
              (0x6F279180, "0x6f039860"), (0x6F279493, "0x6f043dd0"), (0x6F2794D2, "0x6f043dd0"), (0x6F27C026, "0x6f039860")]
    chk("S11.B", leaB == want_B and pe.r32(INTMINI_VT + 0xC) == 0x6F043D80,
        "通道 B：证据函数内取 IntMini 地址（lea +0x48/+0x64）共 %d 处，其后首调用＝%s；被调体＝FUN_6f039860（三读）／"
        "IntMini 槽3 0x6f043d80（槽9 FUN_6f278b10）／0x6f043dd0（槽8 FUN_6f279450）"
        % (len(leaB), " ".join("0x%08x→%s" % x for x in leaB)))
    st_map = {t: mem_stores(body_d(t), {0, 4, 8, 0xC}) for t in (0x6F039860, 0x6F043D80, 0x6F043DD0)}
    chk("S11.B.writes", st_map[0x6F039860] == [] and st_map[0x6F043DD0] == [] and st_map[0x6F043D80] == [
            (0x6F043D9B, "mov dword ptr [ecx + 8], eax"), (0x6F043DA1, "inc dword ptr [ecx + 4]"),
            (0x6F043DA4, "mov dword ptr [ecx + 0xc], eax")],
        "三被调体对 [基址+{0,4,8,0xc}] 的写：FUN_6f039860 零／0x6f043dd0 零（上下文非空时转调 ctx->vt）／"
        "IntMini 槽3 0x6f043d80 三处＝**句柄/标签写站**")
    pin_list(pe, "S11.slot3", [
        (0x6F043D83, "mov eax, dword ptr [ebp + 0xc]"), (0x6F043D86, "mov edx, dword ptr [ebp + 8]"),
        (0x6F043D89, "cmp edx, dword ptr [eax + 0x74]"), (0x6F043D8C, "jae 0x6f043da7"),
        (0x6F043D8E, "mov eax, dword ptr [eax + 0x64]"), (0x6F043D91, "mov edx, dword ptr [eax + edx*4]"),
        (0x6F043D96, "je 0x6f043da7"), (0x6F043D98, "mov eax, dword ptr [edx + 0x14]"),
        (0x6F043D9B, "mov dword ptr [ecx + 8], eax"), (0x6F043D9E, "mov eax, dword ptr [edx + 0x18]"),
        (0x6F043DA4, "mov dword ptr [ecx + 0xc], eax"), (0x6F043DA8, "ret 8")])
    p("  ⇒ IntMini 槽3 FUN_6f043d80(IntMini, 序号, ctx) ret 8（实参序＝先序号后 ctx）：序号 < [ctx+0x74] 且 [ctx+0x64][序号] 非空 ⇒ "
      "[IntMini+8]=[表项+0x14]（句柄）、[IntMini+4]++、[IntMini+0xc]=[表项+0x18]（标签）；否则不动")
    pin_seq(pe, "S11.trig9", 0x6F278B10,
            ["mov edi, dword ptr [ebp + 8]", "call 0x6f0384d0", "lea ecx, [esi + 0x48]", "push edi", "push ebx",
             "call dword ptr [edx + 0xc]", "lea ecx, [esi + 0x64]", "inc ebx", "call dword ptr [eax + 0xc]",
             "lea eax, [ebx + 1]", "ret 4"],
            extra="CTriggerWar3 槽9 FUN_6f278b10(this, ctx) ret 4：序号基＝FUN_6f0384d0(this,ctx)（恒 0）；IntMini#1 槽3(基, ctx)、"
                  "IntMini#2 槽3(基+1, ctx)；返 基+2 ⇒ 两枚 kind 单元取 ctx 表项 0／1")
    pin_list(pe, "S11.chain", [
        (0x6F278B56, "call 0x6f0384f0"), (0x6F278B5B, "add eax, 6"),                 # CTriggerWar3 槽10：槽基函数(ctx)+6（本链弃其值）
        (0x6F0384F0, "xor eax, eax"), (0x6F0384F2, "ret 4"),                          # CAgent 槽10：恒 0
        (0x6F0384D3, "mov eax, dword ptr [ecx]"), (0x6F0384D5, "push dword ptr [ebp + 8]"),
        (0x6F0384D8, "call dword ptr [eax + 0x28]"), (0x6F0384DB, "xor eax, eax"),     # CAgent 槽9：调自身槽10(ctx) 后弃值、恒返 0
        (0x6F038119, "mov dword ptr [esi + 0xc], 0xffffffff"), (0x6F038120, "mov dword ptr [esi + 0x10], 0xffffffff"),
        (0x6F03812B, "cmp dword ptr [ecx + 0xc], 0x2b61676c"),                         # 挂接体 FUN_6f038110(实例, ctx)
        (0x6F038137, "mov dword ptr [esi + 0xc], eax"), (0x6F03813D, "mov dword ptr [esi + 0x10], eax"),
        (0x6F038142, "push ecx"), (0x6F038145, "call dword ptr [eax + 0x24]"), (0x6F03814C, "ret 4"),
        (0x6F03080B, "call 0x6f037350"), (0x6F030817, "call dword ptr [edx]"),         # 借出处理器 FUN_6f0307e0 kind 2
        (0x6F03081E, "call 0x6f03aa50"), (0x6F030826, "call 0x6f038110"),
        (0x6F0307FF, "jmp 0x6f038110")])                                               # kind 1：既有实例 [q+0x54] 再挂接
    VT_AGENT, VT_BASEABS = 0x6F950BD0, 0x6F95288C
    chk("S11.vt", [pe.r32(VT_TRIG + 4 * k) for k in (8, 9, 10)] == [0x6F279450, 0x6F278B10, 0x6F278B50]
        and [pe.r32(VT_AGENT + 4 * k) for k in (9, 10)] == [0x6F0384D0, 0x6F0384F0]
        and [pe.r32(INTMINI_VT + 4 * k) for k in (2, 3, 4)] == [0x6F043E10, 0x6F043D80, 0x6F043E40]
        and pe.r32(VT_BASEABS + 4 * 13) == 0x6F03A470,
        "vt 槽位：CTriggerWar3 槽8/9/10＝0x6f279450／0x6f278b10／0x6f278b50；CAgent 槽9/10＝0x6f0384d0／0x6f0384f0；"
        "IntMini 槽2/3/4＝0x6f043e10（detach）／0x6f043d80（挂接）／0x6f043e40；CAgentBaseAbs 槽13＝0x6f03a470")
    chk("S11.callers", pe.e8e9(0x6F038110) == [(0x6F02F034, "call"), (0x6F02F0CE, "call"), (0x6F02F12E, "call"),
                                           (0x6F0307FF, "jmp"), (0x6F030826, "call"), (0x6F036CE4, "jmp"),
                                           (0x6F03A47A, "call")],
        "挂接体 FUN_6f038110 的直接调用/跳转共 7 站：0x6f02f010／0x6f02f0c0／0x6f02f0e0 各一调用、0x6f036ce0 尾跳（转跳体）、"
        "借出处理器 FUN_6f0307e0 两站（kind 1 尾跳、kind 2 调用）、CAgentBaseAbs 槽13 FUN_6f03a470 一站（[this+0x54] 实例以 this 为上下文再挂接）")
    p("  ⇒ P④ 闭合（写方）：CreateTrigger 等 lend 调用内——借出处理器 FUN_6f0307e0 kind 2 取新实例后调 FUN_6f038110(实例, 域对象 q)：")
    p("    实例自身 {+0xc,+0x10} 先置 −1/−1，q 为 '+agl' 则抄 q 的 {+0x14,+0x18}，再调实例 vt 槽9(q)＝FUN_6f278b10：")
    p("    IntMini#1 槽3(0, q)、IntMini#2 槽3(1, q) 自域对象表 q->[+0x64][0]/[1] 抄 {+0x14 句柄,+0x18 标签}（槽9 返 2）。")
    p("    kind 读值＝该表项对象 [+0x78]（FUN_6f039860）；域对象 q 的缓存粒度未逐（若按类型缓存则 kind 为类型级共享）。CAgentBaseAbs 基类槽9/槽10 即此表的")
    p("    写流/读流（FUN_6f0f2bc0／FUN_6f0f2ad0：+0x74 计数与 +0x64 指针数组逐项）；'+trg' 域对象的实际装入站与表项初值来源＝沿留。")
    pin_list(pe, "S11.basetable", [
        (0x6F0F2BDB, "push dword ptr [edi + 0x74]"), (0x6F0F2BE0, "call 0x6f04e1d0"),
        (0x6F0F2BF0, "mov edx, dword ptr [edi + 0x64]"), (0x6F0F2BF5, "mov edx, dword ptr [edx + esi*4]"),
        (0x6F0F2AF7, "call 0x6f04d4f0"), (0x6F0F2B03, "lea eax, [ebx + 0x58]"), (0x6F0F2B1A, "call 0x6f0f2f90")])
    chk("S11.basetable.vt", [pe.r32(VT_BASEABS + 4 * k) for k in (9, 10)] == [0x6F0F2BC0, 0x6F0F2AD0],
        "CAgentBaseAbs vt 0x6f95288c 槽9/槽10＝0x6f0f2bc0（写流：+0x74 计数、+0x64 指针数组逐项）／0x6f0f2ad0（读流：计数经 FUN_6f04d4f0，逐项经 FUN_6f0f2f90 落 +0x58 表子对象）")

    p("\n# SUMMARY: PASS=%d / FAIL=%d" % (STATE["pass"], STATE["fail"]))
    return BUF.getvalue(), STATE["pass"], STATE["fail"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true", help="Write summary only if FAIL==0")
    ap.add_argument("--check", action="store_true", help="Verify summary matches on-disk file byte-for-byte")
    ap.add_argument("--quick", action="store_true", help="调试用：跳过全 .text 扫描（§9／§10d 必红，不得用于 --write）")
    args = ap.parse_args()
    global QUICK
    QUICK = args.quick
    if QUICK and (args.write or args.check):
        sys.stderr.write("[REFUSE] --quick 不可与 --write/--check 同用\n")
        sys.exit(3)
    try:
        out, passed, failed = run_probe()
    except BaseException:
        sys.stdout.write(BUF.getvalue())
        raise
    out_bytes = out.encode("utf-8")
    digest = hashlib.sha256(out_bytes).hexdigest()
    if args.write:
        if failed != 0:
            sys.stderr.write("[REFUSE --write] self-test failed: PASS=%d, FAIL=%d\n" % (passed, failed))
            sys.stdout.write(out)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out_bytes)
        print("[WROTE] %s (%d B, PASS=%d/FAIL=%d, sha256=%s)" % (SUMMARY_OUT, len(out_bytes), passed, failed, digest))
    elif args.check:
        if failed != 0:
            sys.stderr.write("[FAIL --check] self-test failed: PASS=%d, FAIL=%d\n" % (passed, failed))
            sys.exit(1)
        disk = open(SUMMARY_OUT, "rb").read()
        if disk != out_bytes:
            sys.stderr.write("[MISMATCH --check] disk=%s fresh=%s\n" % (hashlib.sha256(disk).hexdigest(), digest))
            sys.exit(2)
        print("[CHECK PASS] %s (%d B, PASS=%d/FAIL=%d, sha256=%s)" % (SUMMARY_OUT, len(out_bytes), passed, failed, digest))
    else:
        sys.stdout.write(out)
        if failed != 0:
            sys.exit(1)


if __name__ == "__main__":
    main()
