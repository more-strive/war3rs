# e0304_submit_ev_extract.py -- E-0304 增补六取证摘要生成器（v1，2026-11-30 M5 窗·纯取证零码）
#   零桥（capstone 直读盘面 Game.dll＋unicorn 执行真实字节），零 REA job、零 War3.exe。
#   六问：Q1 背景模型提交站与三层帧子链序（CLayer::AddChild 定序＋帧×站×雾态执行表）；
#        Q2 「Background 帧 alpha 0.5 读者面」相抵的裁定——CSpriteFrame 槽 11 FUN_6f0a3680 首参是帧时间增量（秒），
#            +0x1a4/+0x1a8 是「帧步长钳制使能／上限」；dt 全链（FUN_6f05fc10→消息 5→0x6f175510→FUN_6f175550→
#            FUN_6f09be30→帧数据[0]→槽 9→槽 11）与去向（内嵌子件链／步进附件回调／模型批零进入）执行对拍；
#        Q3 合成对（未中心化正交 z∈[0,500]＋单位视图）与帧对（中心化正交 z∈[−500,+500]·z 列取反＋平移）的 GL 矩阵捕获；
#        Q4 装载器尾段的序列请求（请求 id 数组 {2}／{2,4}）——帧路内容安装给装载终化的是新建空名表 ⇒ 序列 id 数组为空 ⇒ 零匹配不改序列；
#            建帧体三段各以帧指针为空为门 ⇒ 序列请求与首绘只在首次建帧执行一次（第二调用站只走尾段显隐；E3 以真实体执行）；
#        Q5 角层语料逐件旗值／有效态、GL 材质写站全集、绘制时刻雾态与线性雾因子（规范式）；
#        Q6 与运行期 40 样本的相容性（带条件）与可检验预期。
#   语料段（可选 --install）复用在库工具：probe_e0302_keyrange_corpus（MPQ 覆盖序读取／SEQS／LAYS／GEOS）。
#   桩面（不涉结论，如实列出）：Storm 导入（#401/#403 分配族、#507 串拷、#590 哈希〔替身＝fnv1a，登记与查找同核〕、
#   #504 分词〔串尾清空缓冲〕、#509 串比较）、memset、CRT 数学、_except1、OPENGL32 导入（glMatrixMode/glLoadMatrixf/glViewport/glScissor 实参捕获）、
#   atexit 包装体 FUN_6f77121f、GetTickCount（可设读数）、事件派发 FUN_6f05ae90（只截获不派发）、
#   Draw／槽 9 外围的剔除测试、序列置位、姿态与提交等下游（记录桩，见各节头注）；E3 的三层帧以「CSpriteFrame 虚表副本＋槽 52／53 记录桩」代行；
#   合成编排体 FUN_6f175550 不执行（只钉静态序）；合成内存里的对象布局取自逐指令断言过的读体。
#   确定性：固定输入；无时间戳；连续两次运行输出同 sha256。
# 用法：python -I e0304_submit_ev_extract.py <Game.dll> [--install <安装根目录>] [--raw <evidence/raw 目录>] [--summary <输出摘要.txt>]
import hashlib
import importlib.util
import json
import math
import os
import re
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.stderr.reconfigure(encoding="utf-8", newline="\n")      # 异常文本同样落 UTF-8（重定向文件不混码）
HERE = Path(__file__).resolve().parent
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
VT_SCREEN, VT_FRAME, VT_SPRITE = 0x6F95D2E4, 0x6F95A760, 0x6F95A8A4
VT_DEVICE, VT_UBER = 0x6F95D960, 0x6F9647BC
F_SCREEN_CTOR, F_FRAME_CTOR, F_SPRITE_CTOR = 0x6F0C9BF0, 0x6F0A0B80, 0x6F0A2C20
F_SETPARENT, F_ADDCHILD = 0x6F09D2B0, 0x6F098390
F_SLOT9, F_SLOT11_SPRITE, F_SLOT12_SPRITE, F_SLOT13 = 0x6F099210, 0x6F0A3680, 0x6F0A3590, 0x6F0A2270
F_APPLY, F_RESTORE = 0x6F0A2300, 0x6F0A2270
G_DEVICE, G_FRAMECTX, G_ROOT = 0x6FBC5420, 0x6FBB9DCC, 0x6FBB9D88
INIT = (0x6F002E00, 0x6F002DE0, 0x6F002F70, 0x6F002CA0, 0x6F002F30)
TOKEN_DELIMS = bytes((0x20, 0x09, 0x0D, 0x0A, 0x22, 0x2C, 0x3B))   # 0x6f95a550 帧路名表分词集：空格／制表／回车／换行／双引号／逗号／分号
COLOR_WRITERS = {0x6F0E3710: "材质色通道 FUN_6f0e3710", 0x6F0E34B0: "渲染态记录 FUN_6f0e34b0", 0x6F12AE10: "颜色记录追加 FUN_6f12ae10",
                 0x6F77B710: "色基 +0..+3 写方 FUN_6f77b710", 0x6F77B7A0: "色基 RGB 写方 FUN_6f77b7a0", 0x6F77C440: "帧字节写方 FUN_6f77c440",
                 0x6F77A520: "色基环 FUN_6f77a520", 0x6F77C3D0: "色基环 FUN_6f77c3d0", 0x6F77C360: "色基环 FUN_6f77c360"}

OUT = []
OK = [0, 0]


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def say(line=""):
    OUT.append(line)
    print(line)


def A(cond, msg):
    OK[0 if cond else 1] += 1
    say("  [%s] %s" % ("PASS" if cond else "FAIL", msg))
    return cond


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_f(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def close(a, b, tol=2e-6):
    return abs(a - b) <= tol * max(1.0, abs(a), abs(b))


def fmt(v, n=7):
    return ("%." + str(n) + "g") % v


def flag_of(flt, shd):
    return ((8 if flt == 2 else 0) | (0xA if 3 <= flt <= 6 else 0) | (0x10 if shd & 0x10 else 0)
            | (2 if shd & 0x20 else 0) | (4 if shd & 0x40 else 0) | (8 if shd & 0x80 else 0))


def state_str(flag):
    st = 0x7F & ~flag
    return "光照%s／雾%s／深度比较%s／深度写%s／剔除%s" % (
        "开" if st & 1 else "关", "开" if st & 2 else "关", "LEQUAL" if st & 4 else "ALWAYS",
        "开" if st & 8 else "关", "开" if st & 0x10 else "关")


class Bin:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        self.sha256 = hashlib.sha256(d).hexdigest()
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        self.imp_rva = struct.unpack_from("<I", d, e + 24 + 96 + 8)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def off(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        raise SystemExit("VA 0x%x 越界" % va)

    def word(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def fword(self, va):
        return struct.unpack_from("<f", self.data, self.off(va))[0]

    def cstr(self, va):
        o = self.off(va)
        return self.data[o:self.data.index(b"\0", o)].decode("latin-1")

    def ins_map(self, va, n):
        o = self.off(va)
        return {i.address: "%s %s" % (i.mnemonic, i.op_str) for i in self.md.disasm(self.data[o:o + n], va)}

    def bytes(self, va, n):
        o = self.off(va)
        return self.data[o:o + n]

    def text_blob(self):
        name, sva, vsize, raw, rsize = self.text
        return sva, self.data[raw:raw + min(vsize, rsize)]

    def find_all_text(self, pattern):
        sva, blob = self.text_blob()
        hits, o = [], 0
        while True:
            i = blob.find(pattern, o)
            if i < 0:
                break
            hits.append(sva + i)
            o = i + 1
        return hits

    def ptrs(self, target):
        pat = struct.pack("<I", target)
        hits = []
        for name, sva, vsize, raw, rsize in self.secs:
            blob = self.data[raw:raw + rsize]
            o = 0
            while True:
                i = blob.find(pat, o)
                if i < 0:
                    break
                hits.append((sva + i, name))
                o = i + 1
        return hits

    def rel_xfers(self, target, lo=None, hi=None):
        sva, blob = self.text_blob()
        out = []
        for j in range(len(blob) - 5):
            if blob[j] in (0xE8, 0xE9):
                va = sva + j
                if (lo is None or lo <= va < hi) and sva + j + 5 + struct.unpack_from("<i", blob, j + 1)[0] == target:
                    out.append((va, "call" if blob[j] == 0xE8 else "jmp"))
        return out

    def iat_map(self):
        name_of = {}
        p = self.imp_rva
        while True:
            oft, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", self.data, self.off(self.base + p))
            if not (oft or name_rva or ft):
                break
            dll = self.cstr(self.base + name_rva)
            thunk = oft or ft
            j = 0
            while True:
                v = self.word(self.base + thunk + 4 * j)
                if v == 0:
                    break
                name_of[self.base + ft + 4 * j] = (dll, "#%d" % (v & 0xFFFF) if v & 0x80000000 else self.cstr(self.base + v + 2))
                j += 1
            p += 20
        return name_of

    def in_raw(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + vsize:
                return (va - sva) < rsize, name
        return None, None

    def entry_by_cc(self, va, maxback=0x8000):
        o = self.off(va)
        i = o - 1
        while i > o - maxback and self.data[i] != 0xCC:
            i -= 1
        i += 1
        for name, sva, vsize, raw, rsize in self.secs:
            if raw <= i < raw + rsize:
                return sva + (i - raw)
        return 0

    def aligned(self, st, back=32, need=20):
        vote = 0
        for k in range(1, back + 1):
            s0 = st - k
            if s0 < self.text[1]:
                continue
            for i in self.md.disasm(self.data[self.off(s0):self.off(st) + 8], s0):
                if i.address == st:
                    vote += 1
                    break
                if i.address > st:
                    break
        return vote >= need

    def disp_hits(self, disp, lo=None, hi=None):
        """全 .text 内 disp32 字节命中 → 函数入口锚定解码（int3 回扫入口→入口线性反汇编恰落站点）或多起点投票定界。"""
        pat = struct.pack("<I", disp)
        res = []
        for name, sva, vsize, raw, rsize in self.secs:
            if not name.startswith(".text"):
                continue
            blob = self.data[raw:raw + min(vsize, rsize)]
            o = 0
            while True:
                i = blob.find(pat, o)
                if i < 0:
                    break
                va = sva + i
                o = i + 1
                if lo is not None and not (lo <= va < hi):
                    continue
                ent = self.entry_by_cc(va)
                starts = {}
                if ent:
                    starts = {x.address: "%s %s" % (x.mnemonic, x.op_str)
                              for x in self.md.disasm(self.data[self.off(ent):self.off(va) + 8], ent)}
                cand = None
                for nb in range(1, 7):
                    st = va - nb
                    ins = list(self.md.disasm(self.data[self.off(st):self.off(st) + 16], st))
                    if not ins or ins[0].size < nb + 4:
                        continue
                    if not re.search(r"0x%x(?![0-9a-f])" % disp, ins[0].op_str):
                        continue
                    t = "%s %s" % (ins[0].mnemonic, ins[0].op_str)
                    if (st in starts and starts[st] == t) or self.aligned(st):
                        cand = (st, t)
                        break
                if cand:
                    res.append((cand[0], cand[1], ent))
        return sorted(set(res))

    def func(self, va, maxbytes=0x2000):
        o = self.off(va)
        code = self.data[o:o + maxbytes]
        ins = []
        for i in self.md.disasm(code, va):
            if i.mnemonic == "int3":
                break
            ins.append((i.address, i.size, "%s %s" % (i.mnemonic, i.op_str)))
            if i.mnemonic.startswith("ret"):
                nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        return ins

    def rtti(self, vt):
        return self.cstr(self.word(self.word(vt - 4) + 0xC) + 8)

    def calls_in(self, lo, hi):
        """地址带 [lo,hi) 内全部 E8 直呼：(站点, 目标)。"""
        sva, _blob = self.text_blob()
        t_off = self.off(sva)
        out = []
        for j in range(self.off(lo), self.off(hi) - 5):
            if self.data[j] == 0xE8:
                out.append((sva + (j - t_off), sva + (j - t_off) + 5 + struct.unpack_from("<i", self.data, j + 1)[0]))
        return out


def pins(b, table, title):
    """逐指令断言：table={地址: "mnemonic op_str"}（地址须恰为指令起点）。"""
    bad = []
    for a, t in sorted(table.items()):
        try:
            got = b.ins_map(a, 16).get(a)
        except SystemExit:
            got = "<地址越界>"
        if got != t:
            bad.append("0x%08x 期望 %r 实得 %r" % (a, t, got))
    A(not bad, "%s：%d 条逐指令断言%s" % (title, len(table), "" if not bad else "——不符：" + "；".join(bad[:12])))


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("--")]
    opts = argv[1:]
    dll = args[0]
    install = args[1] if "--install" in opts and len(args) > 1 else None
    rawdir = args[2] if "--raw" in opts and len(args) > 2 else str(HERE.parent / "raw")
    b = Bin(dll)

    # ================= A 身份 =================
    say("A. 身份")
    A(b.sha256 == GAME_SHA, "Game.dll sha256 = %s" % b.sha256)
    A(b.base == 0x6F000000, "ImageBase = 0x%08x" % b.base)
    iat = b.iat_map()
    A(iat.get(0x6F94E1D8) == ("KERNEL32.dll", "GetTickCount") and iat.get(0x6F94E4BC) == ("OPENGL32.dll", "glMatrixMode")
      and iat.get(0x6F94E4C0) == ("OPENGL32.dll", "glLoadMatrixf"), "导入槽：0x6f94e1d8=KERNEL32!GetTickCount、0x6f94e4bc=OPENGL32!glMatrixMode、0x6f94e4c0=OPENGL32!glLoadMatrixf")
    A(b.bytes(0x6F154D30, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E1D8), "FUN_6f154d30＝jmp [0x6f94e1d8]（GetTickCount 导入转跳）")

    # ================= B Q2 静态 =================
    say("")
    say("B. Q2 「Background 帧 alpha 0.5 读者面」相抵的裁定（静态）")
    pins(b, {
        0x6F0A3683: "movss xmm1, dword ptr [ebp + 8]", 0x6F0A3689: "mov edi, ecx",
        0x6F0A3690: "cmp dword ptr [edi + 0x1a4], 0", 0x6F0A3697: "je 0x6f0a36bb",
        0x6F0A3699: "movss xmm0, dword ptr [edi + 0x1a8]", 0x6F0A36A1: "xorps xmm2, xmm2",
        0x6F0A36A4: "comiss xmm2, xmm1", 0x6F0A36A7: "jbe 0x6f0a36ae", 0x6F0A36A9: "movaps xmm1, xmm2",
        0x6F0A36AC: "jmp 0x6f0a36b6", 0x6F0A36AE: "comiss xmm1, xmm0", 0x6F0A36B1: "jbe 0x6f0a36bb",
        0x6F0A36B3: "movaps xmm1, xmm0", 0x6F0A36B6: "movss dword ptr [ebp + 8], xmm1",
        0x6F0A36CC: "movss dword ptr [esp], xmm1", 0x6F0A36D1: "call 0x6f0a2300",
        0x6F0A36D6: "test eax, eax", 0x6F0A36D8: "jne 0x6f0a36df",
        0x6F0A3717: "movss xmm0, dword ptr [ebp + 8]", 0x6F0A3722: "movss dword ptr [esp], xmm0",
        0x6F0A372A: "call 0x6f0caa90", 0x6F0A3738: "mov eax, 1",
    }, "CSpriteFrame 槽 11 FUN_6f0a3680 头段")
    A(b.word(VT_SPRITE + 4 * 11) == F_SLOT11_SPRITE and b.rtti(VT_SPRITE) == ".?AVCSpriteFrame@@", "CSpriteFrame 虚表 0x6f95a8a4（RTTI .?AVCSpriteFrame@@）槽 11＝FUN_6f0a3680")
    vt3680 = sorted(va for va, s in b.ptrs(F_SLOT11_SPRITE) if s == ".rdata")
    names3680 = [b.rtti(va - 0x2C) for va in vt3680]
    A(len(vt3680) == 40 and ".?AVCSpriteFrame@@" in names3680, "FUN_6f0a3680 的镜像引用＝40 张虚表的槽 11（首＝CSpriteFrame）；含 MinimapImage 的：%s" % (
        [n for n in names3680 if "inimap" in n]))
    say("    引用 FUN_6f0a3680 的虚表（RTTI）：%s" % "、".join(n[4:-2] for n in names3680))
    # R45 原始 raw 的命中（查库：不重投）
    job_b = Path(rawdir) / "out-20261125035058-e0303b-frame-alpha-readers-xg3f.json"
    r45 = {}
    if job_b.exists():
        d = json.loads(job_b.read_text(encoding="utf-8"))
        for r in d["results"]:
            a = r["call"].get("args", {})
            if r["call"].get("tool") != "search_bytes":
                continue
            nr = r["result"]["structuredContent"].get("normalized_result")
            for m in (nr.get("matches") or []) if isinstance(nr, dict) else []:
                r45[m.get("address")] = ((m.get("procedure") or {}).get("address"), a.get("pattern"))
    A(r45.get("0x6f0a3692") == ("0x6f0a3680", "a4 01 00 00") and r45.get("0x6f0a369d") == ("0x6f0a3680", "a8 01 00 00"),
      "R45 raw（job b）自含命中：0x6f0a3692〔a4 01 00 00〕／0x6f0a369d〔a8 01 00 00〕均解析到 FUN_6f0a3680——读者一直在原始结果里")
    r45p = HERE / "probe_e0303_extract.py"
    if r45p.exists():
        t45 = r45p.read_text(encoding="utf-8")
        A('frame_band_a8_only = ["0x6f0a765a", "0x6f0a7c6b", "0x6f0a7e83", "0x6f0a8717", "0x6f0a9304", "0x6f0afe91"]' in t45
          and 'all(c not in ("CSpriteFrame", "CFrame") for c in six_cls.values())' in t45
          and 'check("Q3.conclusion.no-reciprocal-no-reader", True,' in t45,
          "R45 解析器的「零真读者」只核了手挑的 6 处站点（frame_band_a8_only），结论行是无条件 PASS（check(…, True, …)）")
    A(sorted(s for s, _k in b.rel_xfers(0x6F0A3930)) == [0x6F2C2E20] and not b.ptrs(0x6F0A3930) and b.entry_by_cc(0x6F2C2E20) == 0x6F2C2D10,
      "写方 FUN_6f0a3930：唯一直呼 0x6f2c2e20∈FUN_6f2c2d10（Background 建段），零函数指针引用")
    pins(b, {
        0x6F0A2CD1: "mov dword ptr [esi + 0x1a4], 0", 0x6F0A2CDB: "mov dword ptr [esi + 0x1a8], 0x3f000000",
        0x6F0A396A: "mov dword ptr [ecx + 0x1a4], 0", 0x6F0A397A: "mov dword ptr [ecx + 0x1a4], 1",
        0x6F0A3989: "movss dword ptr [ecx + 0x1a8], xmm2", 0x6F2C2E14: "mov dword ptr [esp], 0x3f000000",
        0x6F2C2E20: "call 0x6f0a3930",
    }, "CSpriteFrame 构造与写方")
    # 通道一：位移字节扫描（函数入口锚定解码）
    for disp, lo, hi, want in ((0x1A4, 0x6F090000, 0x6F0D0000, {0x6F0A3690, 0x6F0A2CD1, 0x6F0A396A, 0x6F0A397A}),
                                (0x1A8, 0x6F090000, 0x6F0D0000, {0x6F0A3699, 0x6F0A2CDB, 0x6F0A3989})):
        hits = b.disp_hits(disp, lo, hi)
        byfn = {}
        for st, t, fn in hits:
            byfn.setdefault(fn, []).append((st, t))
        A(want <= {st for st, _t, _fn in hits}, "disp 0x%x 在帧带 [0x%x,0x%x) 的定界命中 %d 处／%d 函数，含 CSpriteFrame 三函数的全部读写站" % (
            disp, lo, hi, len(hits), len(byfn)))
        say("    disp 0x%x 帧带命中（函数：站点 指令）：" % disp)
        for fn in sorted(byfn):
            say("      FUN_%08x：%s" % (fn, "；".join("0x%08x %s" % x for x in byfn[fn])))
    for lo, hi in ((0x6F12E000, 0x6F13C000), (0x6F180000, 0x6F188000)):
        h4 = [h for h in b.find_all_text(struct.pack("<I", 0x1A4)) if lo <= h < hi]
        h8 = [h for h in b.find_all_text(struct.pack("<I", 0x1A8)) if lo <= h < hi]
        A(not h4 and not h8, "通道一：模型带／精灵带 [0x%x,0x%x) 内 0x1a4／0x1a8 的 disp32 字节零命中" % (lo, hi))
    say("  ⇒ +0x1a4／+0x1a8 在 CSpriteFrame 上只有构造、setter、槽 11 三处读写；槽 11 读者＝FUN_6f0a3680（R45 raw 自含）")
    six_fn = sorted({b.entry_by_cc(a) for a in (0x6F0A765A, 0x6F0A7C6B, 0x6F0A7E83, 0x6F0A8717, 0x6F0A9304, 0x6F0AFE91)})   # R45 解析器手挑六站所在函数
    pins(b, {0x6F0A6438: "mov dword ptr [esi + 0x1a4], 2", 0x6F0A6459: "mov dword ptr [esi + 0x1a8], 2",
             0x6F0A72D0: "mov dword ptr [esi + 0x1a4], eax", 0x6F0A72FD: "mov dword ptr [esi + 0x1a8], 0x10"}, "同带另两个写方（整数写法，非 CSpriteFrame）")
    A(not [f for f in six_fn + [0x6F0A6380, 0x6F0A70B0] if b.ptrs(f)],
      "R45 手挑六站所在的 %d 个函数（%s）与同带另两个写方 FUN_6f0a6380／FUN_6f0a70b0 全镜像零函数指针引用（不在任何虚表，与 CSpriteFrame 无继承关系可查）；"
      "后两者把 +0x1a4／+0x1a8 写成整数（2／2；EAX／0x10），与 CSpriteFrame 构造值（0／0.5f）不同 ⇒ 六站属另一类的同偏移域（旁证：构造值不同＋零虚表关系；其 this 类型未逐）" % (
          len(six_fn), "、".join("FUN_%08x" % f for f in six_fn)))
    say("  ⇒ E-0303 事实③「E-0070 的读者属他类同偏移域或经寄存器间接」对「CSpriteFrame+0x1a8 的读者」不成立：本类槽 11 FUN_6f0a3680 在 0x6f0a3699 直读 [edi+0x1a8]；")
    say("    R45 手挑六站属他类同偏移域一说只有旁证（见上，其 this 类型未逐）；R45 的「零真读者」结论来自只核这六站的解析器。")

    # ---- dt 生产链 ----
    say("")
    say("B2. 槽 11 首参＝帧时间增量（秒）的生产链（静态）")
    pins(b, {
        0x6F05FC38: "call 0x6f154d30", 0x6F05FC3D: "mov edx, dword ptr [edi + 0x40]", 0x6F05FC46: "mov dword ptr [edi + 0x40], eax",
        0x6F05FC49: "sub ecx, edx", 0x6F05FC4B: "movd xmm0, ecx", 0x6F05FC62: "cvtpd2ps xmm0, xmm0",
        0x6F05FC66: "mulss xmm0, dword ptr [0x6f956678]", 0x6F05FC73: "or ecx, 4", 0x6F05FC79: "mov dword ptr [ebp - 4], eax",
        0x6F05FC7C: "mov edx, 5", 0x6F05FC84: "movss dword ptr [ebp - 8], xmm0", 0x6F05FC8C: "call 0x6f05ae90",
        0x6F175510: "movss xmm0, dword ptr [ecx]", 0x6F175514: "mov eax, 1", 0x6F175519: "addss xmm0, dword ptr [0x6fbe3a3c]",
        0x6F175521: "movss dword ptr [0x6fbe3a3c], xmm0", 0x6F175529: "ret ",
        0x6F175340: "mov edx, 0x6f175510", 0x6F175345: "mov ecx, 5", 0x6F17534A: "call 0x6f058050",
        0x6F175370: "mov edx, 0x6f175510", 0x6F175375: "mov ecx, 5", 0x6F17537A: "call 0x6f057a80",
        0x6F175861: "movss xmm0, dword ptr [0x6fbe3a3c]", 0x6F17586C: "mov eax, dword ptr [esi + 0x34]",
        0x6F175873: "movss dword ptr [esp], xmm0", 0x6F175879: "call eax", 0x6F17591F: "mov dword ptr [0x6fbe3a3c], 0",
        0x6F09BE41: "movss xmm0, dword ptr [ebp + 0xc]", 0x6F09BE46: "movss dword ptr [0x6fbb9dcc], xmm0",
        0x6F09BF24: "push 0x6fbb9dcc", 0x6F09BF29: "call dword ptr [eax + 0x24]",
        0x6F099427: "movss xmm0, dword ptr [esi + 4]", 0x6F09943D: "movss xmm0, dword ptr [esi]",
        0x6F099446: "call dword ptr [edx + 0x2c]",
    }, "FUN_6f05fc10／0x6f175510／FUN_6f175550／FUN_6f09be30／槽 9")
    A(close(b.fword(0x6F956678), 0.001, 1e-6) and b.fword(0x6F95668C) == 1000.0, "常量 [0x6f956678]=0.001（float32，毫秒→秒）、[0x6f95668c]=1000.0")
    A(b.rel_xfers(0x6F05FC10) == [(0x6F05F887, "call")] and b.entry_by_cc(0x6F05F887) == 0x6F05F710, "FUN_6f05fc10 唯一直呼 0x6f05f887∈FUN_6f05f710（引擎线程主循环）")
    A(sorted(va for va, s in b.ptrs(0x6F175510)) == [0x6F175341, 0x6F175371], "累加器 0x6f175510 只被 FUN_6f175340／FUN_6f175370 以消息号 5 登记")
    say("  ⇒ 引擎线程 FUN_6f05fc10：now=GetTickCount()，dt=(now−[ctx+0x40])·0.001 秒，以消息 5、载荷 {float dt, dword now} 派发；")
    say("    处理器 0x6f175510 把 dt 累加进 [0x6fbe3a3c]；合成编排体 FUN_6f175550 把该值交给层回调 FUN_6f09be30 后清零；")
    say("    FUN_6f09be30 把它写进帧数据 [0x6fbb9dcc]，渲染根槽 9 把帧数据[0] 作为槽 11 首参下传。")

    # ---- dt 去向 ----
    say("")
    say("B3. dt 的去向（静态：槽 11→施加体／内容绘制链／精灵 Draw 的全部消费站）")
    pins(b, {
        0x6F0A2306: "cmp dword ptr [esi + 0x108], 0", 0x6F0A233C: "movss xmm0, dword ptr [ebp + 8]", 0x6F0A2347: "call 0x6f190170",
        0x6F190173: "movss xmm0, dword ptr [ebp + 8]", 0x6F19017E: "call 0x6f18f030",
        0x6F0A236F: "movss xmm0, dword ptr [ebp + 8]", 0x6F0A237E: "call 0x6f0a2aa0", 0x6F0A2ACD: "call 0x6f1914e0",
        0x6F0A2383: "movss xmm0, dword ptr [ebp + 8]", 0x6F0A2394: "call 0x6f0a2ae0", 0x6F1914EE: "call 0x6f18f030",
        0x6F0A239F: "call 0x6f0a1400", 0x6F0A1422: "call 0x6f191300", 0x6F0A23AA: "call 0x6f0a1440",
        0x6F0CAA99: "movss xmm0, dword ptr [ebp + 0xc]", 0x6F0CAAAB: "movss dword ptr [ebp - 0x14], xmm0",
        0x6F0CAAC5: "mov edx, 0x6f0cb4a0", 0x6F0CAACD: "call 0x6f1854a0",
        0x6F0CB4A9: "movss xmm0, dword ptr [esi + 4]", 0x6F0CB4B1: "movss dword ptr [esp], xmm0", 0x6F0CB4B6: "call 0x6f184f00",
        0x6F184F05: "movss xmm0, dword ptr [ebp + 8]", 0x6F184F11: "movss dword ptr [esp], xmm0", 0x6F184F16: "call dword ptr [eax + 0xc]",
        0x6F18230D: "cmp word ptr [edi + 0x2c], -2", 0x6F182314: "call 0x6f183a30",
        0x6F182319: "movss xmm0, dword ptr [ebp + 8]", 0x6F182326: "call 0x6f18f030",
        0x6F1823D5: "movss xmm0, dword ptr [ebp + 8]", 0x6F1823DA: "mulss xmm0, dword ptr [0x6f95668c]",
        0x6F1823E2: "cvttss2si edx, xmm0", 0x6F1823E6: "call 0x6f12ef70",
        0x6F182588: "movss xmm0, dword ptr [ebp + 8]", 0x6F182599: "andpd xmm0, xmmword ptr [0x6f95a890]",
        0x6F1825A5: "movss xmm0, dword ptr [0x6f95a884]", 0x6F1825AD: "comiss xmm0, xmm1", 0x6F1825B0: "seta al",
        0x6F1825B5: "jne 0x6f1825c2", 0x6F1825BD: "call 0x6f12f7e0",
        0x6F12EF7B: "mov dword ptr [ebp - 8], eax", 0x6F12EF7E: "mov ecx, dword ptr [edi + 0x98]",
        0x6F12EFA9: "mov edx, dword ptr [edi + 0xc8]", 0x6F12F050: "mov eax, dword ptr [edi + 0xac]",
        0x6F12F056: "cmp dword ptr [eax + ebx + 0x20], 0", 0x6F12F05D: "mov ecx, dword ptr [eax + ebx + 0x10]", 0x6F12F071: "call dword ptr [ebp - 4]",
        0x6F12F068: "push dword ptr [eax + ebx + 0x18]", 0x6F12F06C: "mov edx, dword ptr [ebp - 8]", 0x6F12F071: "call dword ptr [ebp - 4]",
        0x6F133C8C: "mulss xmm1, dword ptr [ecx + 0x10]", 0x6F133C9E: "divss xmm0, dword ptr [0x6f95668c]",
        0x6F133CA6: "addss xmm0, dword ptr [ecx + 0x24]", 0x6F133CAE: "movss dword ptr [ecx + 0x24], xmm0",
        0x6F133CB5: "movss dword ptr [ecx + 0x24], xmm1",
    }, "施加体／内容绘制链／Draw／FUN_6f12ef70／FUN_6f133c60")
    f182300 = b.func(0x6F182300)
    txt = [t for _a, _n, t in f182300]
    A(sum(1 for t in txt if "[ebp + 8]" in t) == 3, "CSpriteUber_::Draw FUN_6f182300 体内读 [ebp+8]（dt）恰 3 次：子件更新／动画步进／零步长门")
    calls = [(a, int(t.split()[1], 16)) for a, _n, t in f182300 if t.startswith("call 0x")]
    cw = [(hex(a), COLOR_WRITERS[g]) for a, g in calls if g in COLOR_WRITERS]
    A(not cw and len(calls) >= 18, "Draw 体内直呼 %d 站，无一落在颜色写入集（材质色通道／渲染态记录／颜色记录追加／色基与帧字节写方）" % len(calls))
    A(b.word(VT_UBER + 0xC) == 0x6F182300 and b.word(VT_UBER + 0x10) == 0x6F1826C0 and b.word(VT_UBER + 0x14) == 0x6F1877D0
      and b.rtti(VT_UBER) == ".?AVCSpriteUber_@@", "CSpriteUber_ 虚表 0x6f9647bc：槽 3＝Draw FUN_6f182300、槽 4＝Update FUN_6f1826c0、槽 5＝FUN_6f1877d0")
    A(b.rel_xfers(0x6F132FF0) == [(0x6F1851BB, "jmp")] and b.rel_xfers(0x6F1851B0) == [(0x6F7693B1, "call")]
      and b.ins_map(0x6F769380, 0x40).get(0x6F7693A2) == "push 0x6f133c60",
      "FUN_6f133c60 只经 FUN_6f769380（'MRF' 内容处理器）→FUN_6f1851b0→FUN_6f132ff0 登记为模型附件回调")
    A(not [t for _a, _n, t in b.func(0x6F1911A0) if "[ebp + 8]" in t] and (0x6F0A1422, 0x6F191300) in b.calls_in(0x6F0A1400, 0x6F0A1440)
      and (0x6F0A2298, 0x6F0A2800) in b.calls_in(F_SLOT13, F_SLOT13 + 0x40),
      "环境效果槽 3／槽 4 不收 dt：施加经 FUN_6f0a1400→FUN_6f191300、还原经槽 13→FUN_6f0a2800→FUN_6f1914d0；CFog 施加体 FUN_6f1911a0 不读 [ebp+8]")
    pins(b, {0x6F2C2F3A: "call 0x6f186590", 0x6F2C2F44: "mov dword ptr [esp], 0", 0x6F2C2F56: "call 0x6f184f00"},
         "装载器尾段：序列请求后立即 FUN_6f184f00(精灵, 0, 0.0f, …)＝以 dt=0 调槽 3")
    say("  ⇒ 钳后的 dt 只去三处：①施加体 FUN_6f0a2300 的子件更新 FUN_6f190170／FUN_6f1914e0（＝FUN_6f18f030 内嵌子件链，dt 原样下发）；")
    say("    ②内容绘制链 FUN_6f0caa90→回调 0x6f0cb4a0→FUN_6f184f00→[vt+0xc]（CSpriteUber_::Draw）；")
    say("    ③Draw 内：内嵌子件链 FUN_6f18f030(dt)、动画步进 FUN_6f12ef70(模型,(int)(dt·1000))→附件回调 FUN_6f133c60（entry+0x24 += dt，钳到 N·scale）、")
    say("      零步长门 |dt|≥2^-22（[0x6f95a884]）→FUN_6f12f7e0（全局矩阵栈压入＋FUN_6f12ec90(模型,[模型+0x9c])）。")
    say("    模型世界矩阵写方 FUN_6f12f0a0 的浮点实参取 [精灵+0xe8]（非 dt）；槽 12 的提交 FUN_6f139190 与绘制不带 dt；颜色写入集零命中。")

    # ================= 执行台 =================
    uc = _load("uc_emu32")
    xr = uc.xr
    GDT_ENTRY = lambda base, access: struct.pack("<Q", (0xFFFFF & 0xFFFF) | ((base & 0xFFFF) << 16) | (((base >> 16) & 0xFF) << 32)
                                               | (access << 40) | ((0xF) << 48) | (0x4 << 52) | (((base >> 24) & 0xFF) << 56))

    class Rig:
        """x86-32 执行台：盘面 Game.dll 按首选基址映射＋FS/GDT（SEH 序言）＋引擎分配器替身＋OPENGL32 实参捕获。"""

        def __init__(self, dll):
            self.m = m = uc.Machine(dll)
            mu = m.mu
            mu.mem_map(0x50000, 0x1000)
            m.w32(0x50000, 0xFFFFFFFF)                      # TEB：SEH 链尾
            gdt = 0x3000
            mu.mem_map(gdt, 0x1000)
            mu.reg_write(xr.UC_X86_REG_GDTR, (0, gdt, 0x1000, 0))
            m.w(gdt + 8, GDT_ENTRY(0, 0x9B))
            m.w(gdt + 16, GDT_ENTRY(0, 0x93))
            m.w(gdt + 24, GDT_ENTRY(0x50000, 0x93))
            mu.reg_write(xr.UC_X86_REG_CS, 0x08)
            for r in (xr.UC_X86_REG_DS, xr.UC_X86_REG_SS, xr.UC_X86_REG_ES, xr.UC_X86_REG_GS):
                mu.reg_write(r, 0x10)
            mu.reg_write(xr.UC_X86_REG_FS, 0x18)
            self.keys = keys = {slot: (d, n) for d, n, slot, _ in m.imports}
            self.thunk = self._thunk
            m.install_engine_alloc(keys[self._thunk(0x6F120628)], keys[self._thunk(0x6F1205CE)])
            m.set_import(keys[self._thunk(0x6F12062E)], self._realloc)
            m.set_import(keys[self._thunk(0x6F7716BA)], self._memset)
            m.install_msvcr_math()
            m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))
            m.add_func_hook(0x6F77121F, lambda mm, ab: (0, 0))   # atexit 包装体
            self.gl, self.gmode = [], None
            m.gl, m.gmode = self.gl, None
            for nm, n in (("glViewport", 4), ("glScissor", 4), ("glMatrixMode", 1), ("glLoadMatrixf", 1)):
                m.set_import(("OPENGL32.dll", nm), self._gl(nm, n))
            m.set_import(("OPENGL32.dll", "glDepthRange"), self._gl("glDepthRange", 2, True))
            for ent in INIT:
                m.call(ent)
            self.dev = m.alloc(0x2000)
            m.w32(self.dev, VT_DEVICE)
            m.wf(self.dev + 0xBEC, float(600), float(800))
            m.w32(G_DEVICE, self.dev)
            m.w32(self.dev + 0x388, 0x7F)
            m.wf(0x6FBB9E18, f32(1.0 / 60))
            m.w32(0x6FBEE648, m.alloc(0x4000))                    # 全局矩阵栈指针：预置到合成缓冲（FUN_6f12f0a0 真实体压栈用）

        def _thunk(self, va):
            assert self.m.r(va, 2) == b"\xff\x25", "0x%08x 非导入转跳" % va
            return self.m.r32(va + 2)

        @staticmethod
        def _realloc(mm, ab):
            old, size = mm.r32(ab), mm.r32(ab + 4)
            new = mm.alloc(size)
            if old:
                mm.w(new, mm.r(old, size))
            return 5, new

        @staticmethod
        def _memset(mm, ab):
            dst, val, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
            mm.w(dst, bytes([val & 0xFF]) * n)
            return 0, dst

        def _gl(self, nm, n, dbl=False):
            def impl(mm, ab):
                if nm == "glLoadMatrixf":
                    mm.gl.append((nm, mm.rf(mm.r32(ab), 16), mm.gmode))
                else:
                    mm.gl.append((nm, list(struct.unpack("<%dd" % n, mm.r(ab, 8 * n))) if dbl else [mm.r32(ab + 4 * i) for i in range(n)]))
                if nm == "glMatrixMode":
                    mm.gmode = mm.r32(ab)
                return n, 0
            return impl

        def stub(self, fn):
            """空体桩（一字节 ret）＋函数钩子；钩子须自行弹栈并给出返回值。"""
            a = self.m.alloc(16)
            self.m.mu.mem_write(a, b"\xc3")
            self.m.add_func_hook(a, fn)
            return a

        def regs(self):
            return self.m.mu.reg_read(xr.UC_X86_REG_ECX), self.m.mu.reg_read(xr.UC_X86_REG_EDX)

        def recorder(self, log, argc=0, floats=0):
            """把 (ecx, edx, 栈参) 记进 log 的桩钩子；返回 (argc, 0)。"""
            def fn(mm, ab):
                ecx, edx = self.regs()
                log.append((ecx, edx, [mm.rf(ab + 4 * i) if i < floats else mm.r32(ab + 4 * i) for i in range(argc)]))
                return argc, 0
            return fn

    def fog_of(r):
        d = r.m
        return (d.r32(r.dev + 0x374), d.rf(r.dev + 0x378), d.rf(r.dev + 0x37C), d.rf(r.dev + 0x380), "0x%08x" % d.r32(r.dev + 0x384))

    def fog_default(r):
        r.m.w32(r.dev + 0x374, 0)
        r.m.wf(r.dev + 0x378, 20000.0, 50000.0, 0.0)
        r.m.w32(r.dev + 0x384, 0)

    FOG_DEFAULT = (0, 20000.0, 50000.0, 0.0, "0x00000000")
    FOG_MENU = (0, 0.0, 7000.0, 1.0, "0xffb2b2cc")

    # ---- B-E1 钳制表 ----
    say("")
    say("B4. 执行对拍：槽 11 首参钳制（真实 FUN_6f0a3680；下游施加体／投影装配／建表／内容绘制以截获桩代行）")
    r = Rig(dll)
    m = r.m
    cap = {"apply_ret": 1, "apply": [], "content": []}

    def on_apply(mm, ab):
        cap["apply"].append((mm.rf(ab), mm.rf(ab + 4), mm.r32(ab + 8)))
        return 3, cap["apply_ret"]                 # FUN_6f0a2300 以 ret 0xc 自清三实参
    m.add_func_hook(F_APPLY, on_apply)
    m.add_func_hook(0x6F0A2780, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F0CAB80, lambda mm, ab: (0, 0))

    def on_content(mm, ab):
        cap["content"].append((mm.r32(ab), mm.rf(ab + 4), mm.r32(ab + 8), mm.r32(ab + 0xC)))
        return 4, 0
    m.add_func_hook(0x6F0CAA90, on_content)
    par0 = m.alloc(0x800)
    m.call(F_SCREEN_CTOR, ecx=par0)
    fr = m.alloc(0x400)
    m.call(F_SPRITE_CTOR, args=(par0, 0, 0), ecx=fr)      # 真实构造：+0x180 子对象带自身虚表
    A(m.r32(fr) == VT_SPRITE and m.r32(fr + 0x1A4) == 0 and m.r32(fr + 0x1A8) == 0x3F000000, "CSpriteFrame 真实构造 FUN_6f0a2c20：[+0x1a4]=0（钳制关）、[+0x1a8]=0.5（缺省上限 float32 0x3f000000）")
    m.w32(fr + 0x108, 1)
    CAMTAG = 0x11110000
    m.w32(fr + 0x140, CAMTAG)
    carr = m.alloc(8)
    m.w32(carr, 0x22220000, 0x33330000)
    m.w32(fr + 0x174, 2, carr)
    rect = m.alloc(16)
    m.wf(rect, 0.0, 0.0, 0.6, 0.8)
    bad, rows = [], []
    for en, cp in ((0, 0.5), (1, 0.5), (1, 1.0), (1, 0.3)):
        m.w32(fr + 0x1A4, en)
        m.w32(fr + 0x1A8, fbits(cp))
        for x in (1.0, 0.5, 0.3, 0.0, -0.25, 0.75, 2.0, 0.05, float("nan"), -0.0):
            dtb = fbits(x)
            cap["apply"], cap["content"] = [], []
            eax, _ = m.call(F_SLOT11_SPRITE, args=(dtb, fbits(0.016), rect), ecx=fr)
            got = cap["apply"][0][0] if cap["apply"] else None
            want = f32(x) if en == 0 else (f32(cp) if x > cp else (0.0 if x < 0.0 else f32(x)))
            samev = lambda p, q: p == q or (p != p and q != q)          # 位值相等，或同为 NaN
            same = (got is not None) and samev(got, want)
            if not (same and eax == 1 and len(cap["content"]) == 2
                    and all(samev(c[1], got) and c[2] == CAMTAG and c[3] == 0 for c in cap["content"])
                    and cap["apply"][0][2] == rect and cap["apply"][0][1] == f32(0.016)):
                bad.append((en, cp, x, got, want))
            rows.append((en, cp, x, got))
    A(not bad, "钳制表 %d 例（使能位 × 上限 × 10 个输入）不符 %d：使能位 0 ⇒ 原值透传；使能位 1 ⇒ 钳到 [0, 上限]；NaN 透传；"
      "钳后同一值进施加体首参与两条内容的第二参，相机指针原样为内容第三参，第二实参（时间字）不被钳——不符例 %s" % (len(rows), len(bad), bad[:4]))
    say("    使能位 1／上限 0.5：" + "、".join("%g→%s" % (x, "NaN" if g != g else "%g" % g) for e_, c_, x, g in rows if e_ == 1 and c_ == 0.5))
    say("    使能位 1 的超限例：" + "、".join("%g(上限 %g)→%g" % (x, c_, g) for e_, c_, x, g in rows if e_ == 1 and x > c_))
    cap["apply_ret"] = 0
    cap["content"] = []
    eax, _ = m.call(F_SLOT11_SPRITE, args=(fbits(0.016), fbits(0.016), rect), ecx=fr)
    cap["apply_ret"] = 1
    A(eax == 0 and not cap["content"], "施加体返回 0 ⇒ 槽 11 返回 0、不建表、不调内容绘制")

    # ---- B-E2 dt 生产体 ----
    say("")
    say("B5. 执行对拍：帧时间增量的生产与传递（真实 FUN_6f05fc10／0x6f175510／FUN_6f09be30／槽 9→槽 11）")
    ectx = m.alloc(0x100)
    m.tick = [0]
    m.set_import(("KERNEL32.dll", "GetTickCount"), lambda mm, ab: (0, mm.tick[0]))
    m.add_func_hook(0x6F1577E0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F158440, lambda mm, ab: (0, 0))
    disp = []

    def on_dispatch(mm, ab):
        p = mm.r32(ab)
        ecx, edx = r.regs()
        disp.append((edx, mm.rf(p), mm.r32(p + 4), ecx))
        return 1, 0
    m.add_func_hook(0x6F05AE90, on_dispatch)
    bad, log = [], []
    for prev, now, st, fl, want in ((5000, 5016, 0, 0, True), (5016, 5016, 0, 0, False), (5016, 6000, 1, 0, False), (6000, 6016, 0, 2, True)):
        m.w32(ectx + 0x2C, st)
        m.w32(ectx + 0x40, prev)
        m.w32(ectx + 0x44, fl)
        m.tick[0] = now
        del disp[:]
        m.call(0x6F05FC10, ecx=ectx)
        ok = (bool(disp) == want) and m.r32(ectx + 0x40) == (now if want else prev) \
            and m.r32(ectx + 0x44) == (fl | 4 if (fl & 2) and want else fl)
        if want:
            ok = ok and disp[0][0] == 5 and close(disp[0][1], (now - prev) * 0.001, 1e-6) and disp[0][2] == now and disp[0][3] == ectx
        if not ok:
            bad.append((prev, now, st, fl, disp[:1]))
        log.append((prev, now, st, fl, disp[0][1] if disp else None))
    A(not bad, "FUN_6f05fc10 四例：消息 5 载荷 {dt=(无符号差值)·0.001 秒, now} 且前值←now；now 不变不发；[ctx+0x2c]==1 不发（前值亦不更新）；[ctx+0x44] 位 1 ⇒ 再置位 4——不符 %s" % (bad or "无"))
    say("    读数（prev→now，[ctx+0x2c]，[ctx+0x44]）⇒ 载荷 dt：" + "；".join("%d→%d,%d,%d⇒%s" % x for x in log))
    m.w32(0x6FBE3A3C, fbits(0.5))
    msg = m.alloc(8)
    m.wf(msg, f32(16 * 0.001))
    m.w32(msg + 4, 6016)
    eax, _ = m.call(0x6F175510, ecx=msg)
    acc = m.rf(0x6FBE3A3C)
    A(eax == 1 and acc == f32(0.5 + f32(0.016)), "累加器 0x6f175510：[0x6fbe3a3c] += *(float*)消息（0.5+0.016=%s），返回 1" % fmt(acc))
    # 合成编排体 FUN_6f175550 不执行（需呈现链）；沿其静态序把累加值交给层回调 FUN_6f09be30
    m.w32(0x6FB662E4, 1)
    m.add_func_hook(0x6F0BD6B0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F099150, lambda mm, ab: (0, 0))
    root9 = []
    rootvt = m.alloc(0x40)
    for i in range(16):
        m.w32(rootvt + 4 * i, r.stub(lambda mm, ab: (0, 0)))
    m.w32(rootvt + 0x24, r.stub(r.recorder(root9, 1)))
    m.add_func_hook(0x6F0996E0, lambda mm, ab: (1, 0))
    rootobj = m.alloc(0x40)
    m.w32(rootobj, rootvt)
    m.w32(G_ROOT, rootobj)
    m.w(G_FRAMECTX, b"\0" * 0x40)
    m.wf(0x6FBB9E14, 7.5)
    m.call(0x6F09BE30, args=(rect, fbits(acc)))
    A(m.rf(G_FRAMECTX) == acc and m.rf(G_FRAMECTX + 4) == 7.5 and root9 == [(rootobj, root9[0][1], [G_FRAMECTX])],
      "FUN_6f09be30(矩形, %s)：帧数据[0]=浮点实参、帧数据[1]=[0x6fbb9e14]，随后以 &帧数据 调渲染根槽 9" % fmt(acc))
    # 槽 9 → 槽 11（真实 FUN_6f099210 在 CSpriteFrame 上；槽 12／槽 30 以桩代行）
    m.add_func_hook(F_SLOT12_SPRITE, lambda mm, ab: (0, 0))
    m.add_func_hook(b.word(VT_SPRITE + 0x78), lambda mm, ab: (0, 0))
    m.w32(fr + 0x124, 0)
    m.w32(fr + 0xC, 0)
    m.w32(fr + 0xB0, 0x0C)
    m.w32(fr + 0x1A4, 1)
    m.w32(fr + 0x1A8, fbits(0.5))
    cap["apply"], cap["content"] = [], []
    m.call(0x6F09BE30, args=(rect, fbits(0.75)))
    m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=fr)
    A(len(cap["apply"]) == 1 and cap["apply"][0][0] == 0.5 and cap["apply"][0][2] == G_FRAMECTX + 0x18,
      "端到端：帧数据[0]=0.75 ⇒ 真实槽 9 FUN_6f099210 以 (帧数据[0], 帧数据[1], &帧[0x18]) 调槽 11 ⇒ 使能位 1／上限 0.5 ⇒ 首参 0.5")
    m.w32(fr + 0x1A4, 0)
    cap["apply"] = []
    m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=fr)
    A(len(cap["apply"]) == 1 and cap["apply"][0][0] == 0.75, "对照：使能位 0 ⇒ 0.75 原值")

    # ---- B-E6 附件回调与 Draw ----
    say("")
    say("B6. 执行对拍：dt 的终点——FUN_6f12ef70→附件回调 FUN_6f133c60（entry+0x24 += ms/1000，钳到 N·scale）与 CSpriteUber_::Draw 的全部实参")
    r = Rig(dll)
    m = r.m
    model = m.alloc(0x200)
    att = m.alloc(0x40)
    ents = m.alloc(0x24)
    m.w32(model + 0x94, 0x10)
    m.w32(model + 0xA8, 1)
    m.w32(model + 0xAC, ents)
    m.w32(ents + 0x10, 0x6F133C60, 0, att, model, 1)
    m.w32(att + 4, 3)
    m.wf(att + 0x10, 2.0)
    seq_t = []
    for ms in (16, 16, 16, 100000, 16, 0xFFFFFFFF, 0):
        eax, _ = m.call(0x6F12EF70, ecx=model, edx=ms)
        seq_t.append(m.rf(att + 0x24))
    A(eax == 1 and close(seq_t[2], 0.048, 1e-6) and seq_t[3] == 6.0 and seq_t[4:] == [6.0] * 3,
      "FUN_6f12ef70(模型, ms) 七调：+16ms×3 ⇒ t=0.048；ms=100000 ⇒ 钳到 N·scale=6.0；其后（含 0xFFFFFFFF 按无符号、0）不再变——读数 %s" % [fmt(x) for x in seq_t])
    m.w32(model + 0x94, 0)
    m.wf(att + 0x24, 1.0)
    eax, _ = m.call(0x6F12EF70, ecx=model, edx=16)
    A(eax == 1 and m.rf(att + 0x24) == 1.0, "门：[模型+0x94] 无 0x10 位 ⇒ 返回 1、不回调")
    sprite = m.alloc(0x400)
    m.call(0x6F180800, ecx=sprite)
    f_ct = (hex(m.r32(sprite)), hex(m.r32(sprite + 0x84)), b.rtti(0x6F964658), m.r32(sprite + 0x94), fmt(m.rf(sprite + 0xA0)),
            hex(m.r32(sprite + 0x2C)), fmt(m.rf(sprite + 0xE8)), fmt(m.rf(sprite + 0x190)))
    A(m.r32(sprite) == VT_UBER and m.r32(sprite + 0x84) == 0x6F964658 and b.rtti(0x6F964658) == ".?AVCTime@@"
      and m.r32(sprite + 0x94) == 0 and m.rf(sprite + 0xA0) == 0.0 and (m.r32(sprite + 0x2C) & 0xFFFF) == 0xFFFE and m.rf(sprite + 0xE8) == 1.0
      and m.rf(sprite + 0x190) == 1.0,
      "CSpriteUber_ 真实构造 FUN_6f180800：虚表 0x6f9647bc；+0x84 内嵌 CTime（虚表 0x6f964658）：回调 [+0x94]=0、累计 [+0xa0]=0；"
      "序列字 [+0x2c]=0xfffe（未初始化）；[+0xe8]=1.0、[+0x190]=1.0（读数 虚表=%s [+0x84]=%s RTTI=%s 回调=%s 累计=%s 序列字=%s [+0xe8]=%s [+0x190]=%s）" % f_ct)
    m.w32(sprite + 0x20, model)
    m.w32(model + 0xA8, 0)

    def arm_draw(r):
        """Draw 外围桩（不涉结论的下游以记录桩代行）：剔除测试恒「可见」、FUN_6f133600 返 0、带旗支与序列置位／零步长门体以记录桩代行；
        FUN_6f12f0a0（模型世界矩阵写方，内含模型批提交）与 FUN_6f12ef70 留真实体、只在入口录实参；内嵌子件链 FUN_6f18f030 的逐件分派在两个调用站录实参。"""
        m_ = r.m
        dr = {"ef70": [], "sub": [], "slot8": [], "f0a0": [], "eb70": [], "e900": [], "chain": []}
        m_.add_func_hook(0x6F139AE0, lambda mm, ab: (2, 1))
        m_.add_func_hook(0x6F133600, lambda mm, ab: (0, 0))
        for addr in (0x6F134BE0, 0x6F12FB80, 0x6F12EE90, 0x6F12FAA0):
            m_.add_func_hook(addr, lambda mm, ab: (0, 0))
        for name, addr, argc in (("fa70", 0x6F12FA70, 1), ("f500", 0x6F12F500, 1), ("f3b0", 0x6F12F3B0, 0), ("f7e0", 0x6F12F7E0, 0),
                                 ("eb70", 0x6F12EB70, 2), ("e900", 0x6F12E900, 2)):
            dr[name] = []
            m_.add_func_hook(addr, r.recorder(dr[name], argc))
        m_.add_site_hook(0x6F12F0A0, lambda mm: dr["f0a0"].append((      # (模型, &摆放矩阵, 精灵 alpha, (&缩放, &颜色))
            mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.rf(mm.mu.reg_read(xr.UC_X86_REG_ESP) + 4),
            [mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ESP) + 4 * i) for i in (2, 3)])))
        m_.add_site_hook(0x6F12EF70, lambda mm: dr["ef70"].append(mm.mu.reg_read(xr.UC_X86_REG_EDX)))
        m_.add_site_hook(0x6F18F030, lambda mm: dr["sub"].append(mm.rf(mm.mu.reg_read(xr.UC_X86_REG_ESP) + 4)))
        for site, slot in ((0x6F18F055, 2), (0x6F18F05A, 1)):
            m_.add_site_hook(site, (lambda s_: lambda mm: dr["chain"].append((
                mm.mu.reg_read(xr.UC_X86_REG_ECX), s_, mm.rf(mm.mu.reg_read(xr.UC_X86_REG_ESP)))))(slot))
        m_.add_func_hook(b.word(VT_UBER + 0x20), r.recorder(dr["slot8"], 1))
        return dr

    def run_draw(r, dr, spr, dt, timer_cb=0, acc=1.0, via_trampoline=False):
        """一次真实 Draw：返回 (eax, 本次新增记录)。dt 的位型按 float 入栈；timer_cb≠0 ⇒ CTime 带回调（[精灵+0x94]）且累计时间置 acc；
        via_trampoline＝经真实 FUN_6f184f00(精灵, 0, (dt, 0))（装载器尾段与内容绘制链的调用形）。"""
        m_ = r.m
        m_.w32(spr + 0x94, timer_cb)
        m_.wf(spr + 0xA0, acc)
        mark = {k: len(v) for k, v in dr.items()}
        if via_trampoline:
            eax, _ = m_.call(0x6F184F00, args=(fbits(dt), 0), edx=0, ecx=spr)
        else:
            eax, _ = m_.call(0x6F182300, args=(fbits(dt), 0, 0, 0), edx=0, ecx=spr)
        return eax, {k: v[mark[k]:] for k, v in dr.items()}

    dr = arm_draw(r)
    rows = []
    for tag, dt in (("dt=0", 0.0), ("dt=0.016", 0.016), ("dt=2.0", 2.0)):
        eax, new = run_draw(r, dr, sprite, dt)
        ms = int(dt * 1000)
        ok = (eax == 1 and new["sub"] == [f32(dt)] and new["chain"] and all(c[2] == f32(dt) for c in new["chain"])
              and len(new["f3b0"]) == 1 and ((len(new["f7e0"]) == 1) if dt != 0.0 else (len(new["f7e0"]) == 0))
              and new["ef70"] == [ms] and not new["f500"] and len(new["f0a0"]) == 1 and len(new["eb70"]) + len(new["e900"]) == 1)
        A(ok, "Draw(%s, 颜色对象=0, …)〔CTime 无回调支〕：内嵌子件链 FUN_6f18f030 收 %s 并原样分派给精灵内嵌的 CTime（+0x84，槽 1，共 %d 件）；"
              "步进 FUN_6f12ef70(模型, %d ms)；零步长门体 FUN_6f12f7e0 %s；模型世界矩阵写方 FUN_6f12f0a0 与其内的模型批提交各 1 次" % (
                  tag, tag, len(new["chain"]), ms, "调用（|dt|≥2^-22）" if dt != 0.0 else "不调用（零步长门）"))
        rows.append((tag, new["f0a0"], new["eb70"] + new["e900"], new["chain"]))
    f0 = rows[0][1][0]
    A(all(x[1] == rows[0][1] and x[2] == rows[0][2] for x in rows[:3]) and f0[0] == model and f0[2] == 1.0 and len(f0[3]) == 2
      and rows[0][2][0][0] == model and rows[0][2][0][2] == f0[3],
      "模型世界矩阵写方 FUN_6f12f0a0(模型, &精灵摆放矩阵, 精灵 alpha=[精灵+0xe8], &缩放, &颜色)（真实体）与其内的模型批提交 FUN_6f12eb70／FUN_6f12e900(模型, [模型+0x9c], &缩放, &颜色) "
      "的实参在 dt=0／0.016／2.0 三例逐项相同 ⇒ dt 不进模型批（两通道：Draw 体内 [ebp+8] 的去向＋实参不随 dt 变）")
    say("    FUN_6f12f0a0 入口实参：%s" % ([(hex(a), hex(b_), fmt(c), [hex(x) for x in d]) for a, b_, c, d in rows[1][1]],))
    say("    模型批提交实参：%s" % ([(hex(a), hex(b_), [hex(x) for x in c]) for a, b_, c in rows[1][2]],))
    say("    子件链分派（子件, 槽, dt）：%s" % ([(hex(a), s_, fmt(d)) for a, s_, d in rows[1][3]],))
    tcb = []

    def on_cb(mm, ab):
        ecx, edx = r.regs()
        tcb.append((ecx, edx, [mm.rf(ab)]))
        return 1, 0
    cb = r.stub(on_cb)
    eax, new = run_draw(r, dr, sprite, 0.016, timer_cb=cb, acc=1.0)
    ct = sprite + 0x84
    A(eax == 1 and new["chain"] and new["chain"][0] == (ct, 1, f32(0.016)) and len(tcb) == 1
      and tcb[0][0] == m.r32(ct + 0x14) and tcb[0][2] == [f32(0.016)]
      and new["ef70"] == [] and new["f500"] == [(model, 0, [1000])] and len(new["f0a0"]) == 1,
      "Draw(dt=0.016)〔CTime 带回调支：[精灵+0x94]=回调、累计=1.0〕：内嵌子件链首件＝CTime 槽 1，回调(上下文=[CTime+0x14], &时间副本, dt=0.016) 被调 1 次；"
      "计时支 FUN_6f12f500(模型, 序号 0, (int)(累计 1.0·1000)=1000)、不调 FUN_6f12ef70")
    A(dr["fa70"] == [(model, 0, [0])] and (m.r32(sprite + 0x2C) & 0xFFFF) == 0xFFFF and [x[2] for x in dr["slot8"]] == [[0xFFFFFFFF]],
      "首绘的序列初始化 FUN_6f183a30（真实）：空序列栈 ⇒ 模型序列置 0（FUN_6f12fa70(模型, 0, 0)）、序列字=0xffff、通知槽 8(−1)；其后绘制不再调")


    # ================= C Q1 =================
    say("")
    say("C. Q1 背景模型提交站与三层帧子链序")
    say("C1. 静态：挂接写方、排序键、工厂链、胶合槽 11／12 的调用面")
    pins(b, {
        0x6F097084: "lea eax, [esi + 0x18]", 0x6F0970A2: "mov dword ptr [eax], eax", 0x6F0970A4: "not eax",
        0x6F0970B4: "mov dword ptr [esi + 0x1c], eax", 0x6F09715D: "mov edx, dword ptr [ebp + 8]",
        0x6F097160: "mov eax, dword ptr [ebp + 0x10]", 0x6F097167: "mov dword ptr [esi + 0xa8], eax",
        0x6F0971B3: "push 1", 0x6F0971B7: "push 1", 0x6F0971C1: "push edx", 0x6F0971C2: "call 0x6f09d2b0",
        0x6F0A0BAA: "push dword ptr [ebp + 0x10]", 0x6F0A0BAD: "push dword ptr [ebp + 0xc]", 0x6F0A0BB0: "push dword ptr [ebp + 8]",
        0x6F0A0BB3: "call 0x6f097050",
        0x6F0A2C49: "push dword ptr [ebp + 0x10]", 0x6F0A2C4C: "push dword ptr [ebp + 0xc]", 0x6F0A2C4F: "push dword ptr [ebp + 8]",
        0x6F0A2C52: "call 0x6f0a0b80", 0x6F0A2C57: "mov dword ptr [esi], 0x6f95a8a4",
        0x6F09839F: "mov edx, dword ptr [eax + 0x1c]", 0x6F0983B0: "mov eax, dword ptr [edx + 0xc]",
        0x6F0983BF: "mov eax, dword ptr [eax + 0xa8]", 0x6F0983C5: "cmp eax, dword ptr [edi + 0xa8]",
        0x6F0983CB: "cmovg esi, edx", 0x6F0983CE: "mov edx, dword ptr [edx + 8]",
        0x6F09844D: "mov ecx, dword ptr [eax + 0x18]", 0x6F098450: "mov dword ptr [edx], ecx",
        0x6F098455: "mov dword ptr [edx + 4], eax", 0x6F09845B: "mov dword ptr [ecx + 4], ebx",
        0x6F09845E: "mov dword ptr [eax + 0x18], edx",
        0x6F0984C4: "mov ecx, dword ptr [esi + 4]", 0x6F0984C7: "mov dword ptr [edx], ecx",
        0x6F0984CC: "mov dword ptr [edx + 4], eax", 0x6F0984CF: "mov dword ptr [ecx + 4], ebx",
        0x6F0984D2: "mov dword ptr [esi + 4], edx",
    }, "CLayer 构造／CFrame 构造／CSpriteFrame 构造／CLayer::AddChild FUN_6f098390")
    A(b.rel_xfers(F_ADDCHILD) == [(0x6F09D305, "call")] and not b.ptrs(F_ADDCHILD) and b.entry_by_cc(0x6F09D305) == F_SETPARENT,
      "AddChild FUN_6f098390 的全 .text 入口唯一＝SetParent FUN_6f09d2b0 体内 0x6f09d305，零函数指针引用 ⇒ 子链的唯一插入原语")
    pins(b, {
        0x6F2C2D86: "push 0", 0x6F2C2D88: "push 0", 0x6F2C2D8A: "push esi", 0x6F2C2D8B: "mov ecx, eax", 0x6F2C2D8D: "call 0x6f0a2c20",
        0x6F2C2F9B: "push 0", 0x6F2C2F9D: "push 0", 0x6F2C2F9F: "push esi", 0x6F2C2FA2: "call 0x6f0a2c20",
        0x6F2C3075: "push 0", 0x6F2C3077: "push 0", 0x6F2C3079: "push esi", 0x6F2C307C: "call 0x6f0a2c20",
        0x6F2A7905: "mov dword ptr [esi], 0x6f97c3f8", 0x6F2A795F: "mov dword ptr [esi + 0x190], 0",
        0x6F2A7969: "mov dword ptr [esi + 0x194], 0", 0x6F2A7975: "mov dword ptr [esi + 0x198], 0", 0x6F2A7989: "call 0x6f2c2d10",
        0x6F2A795D: "xor eax, eax", 0x6F2A797F: "cmp byte ptr [0x6fbe55a8], al", 0x6F2A7985: "sete al", 0x6F2A7988: "push eax",
        0x6F2A7E49: "push 0", 0x6F2A7E4B: "push 0", 0x6F2A7E4D: "push dword ptr [ebp + 8]", 0x6F2A7E50: "call 0x6f0a0b80",
        0x6F2A45FF: "push esi", 0x6F2A4600: "mov ecx, eax", 0x6F2A4602: "call 0x6f2a7e20",
        0x6F090762: "mov edi, edx", 0x6F09079A: "mov ecx, edi", 0x6F09079C: "call eax", 0x6F0907AF: "call 0x6f095a50",
    }, "FUN_6f2c2d10 三段建帧／CGlueMgr 构造／CMainMenu 构造与构建器／屏工厂 FUN_6f090750")
    pre_seen, pre_hits = set(), set()

    def pre_walk(f_, depth):
        if f_ in pre_seen or depth > 4:
            return
        pre_seen.add(f_)
        try:
            body_ = b.func(f_)
        except SystemExit:
            return
        for a_, _s_, t_ in body_:
            if t_ in ("call 0x6f09d2b0", "jmp 0x6f09d2b0", "call 0x6f098390", "jmp 0x6f098390"):
                pre_hits.add(a_)                                   # 只记站点（入口回扫对函数内 int3 对齐填充会误锚）
            if t_.startswith(("call 0x", "jmp 0x")) and depth < 4:
                d_ = int(t_.split(" 0x")[1], 16)
                if 0x6F000000 <= d_ < 0x6FA00000 and d_ != f_:
                    pre_walk(d_, depth + 1)
    for pre_ in (0x6F0C9BF0, 0x6F090BC0, 0x6F2C2720):
        pre_walk(pre_, 0)
    pins(b, {0x6F2A78F4: "call 0x6f0c9bf0", 0x6F2A7951: "call 0x6f090bc0", 0x6F2A7958: "call 0x6f2c2720", 0x6F2A7989: "call 0x6f2c2d10"},
          "CGlueMgr 构造体内首建调用及其之前的三个直呼")
    A(pre_hits == {0x6F09D305, 0x6F0971C2}
      and [a_ for a_, _n_, t_ in b.func(0x6F2A78C0) if t_.startswith("call 0x") and a_ < 0x6F2A7989] == [0x6F2A78F4, 0x6F2A7951, 0x6F2A7958],
      "CGlueMgr 构造体首建调用（0x6f2a7989）之前恰三个直呼（0x6f0c9bf0／0x6f090bc0／0x6f2c2720），其调用链（直呼与尾跳，深度≤4，%d 体）内"
      "子帧插入原语的命中只有基类构造链的自挂站（CLayer 构造 0x6f0971c2→SetParent 0x6f09d2b0→0x6f09d305 AddChild）⇒ 首建时父对象的子链为空" % len(pre_seen))
    A(b.rel_xfers(0x6F2C2D10) == [(0x6F2A7989, "call"), (0x6F2E27D9, "call")] and b.entry_by_cc(0x6F2A7989) == 0x6F2A78C0
      and b.rel_xfers(0x6F2A7E20) == [(0x6F2A4602, "call")] and b.entry_by_cc(0x6F2A4602) == 0x6F2A45B0
      and struct.unpack("<3I", b.bytes(0x6FB69040 + 24, 12)) == (0x6F97C1F0, 0x6F2A45B0, 2) and b.cstr(0x6F97C1F0) == "MainMenuFrame",
      "FUN_6f2c2d10 直呼恰两站（CGlueMgr 构造 0x6f2a7989，实参＝([0x6fbe55a8]==0)〔0x6f2a795d xor eax,eax→0x6f2a7985 sete al〕；ScoreScreen 退场族 0x6f2e27d9，实参＝当前屏≠7）；屏描述符表第 2 条＝MainMenuFrame→构建器 FUN_6f2a45b0→CMainMenu 构造 FUN_6f2a7e20（唯一直呼）")
    say("  ⇒ 挂接写方＝CLayer 构造尾调 SetParent(父,1,1)→AddChild（唯一插入原语）。三层帧＝FUN_6f0a2c20(帧, glue, 0, 0)：父＝CGlueMgr、第三实参（→[帧+0xa8] 排序键）＝0；")
    say("    屏帧＝构建器以工厂的 EDX（父）为 this 第一实参入 CFrame 构造（同样 (父, 0, 0)），键亦 0。CGlueMgr 构造内的首建实参＝([0x6fbe55a8]==0)（E-0233 事实⑤：常规启动 1／-loadfile 0）。")
    gvt = struct.unpack("<57I", b.bytes(0x6F97C3F8, 228))
    A(gvt[9] == F_SLOT9 and gvt[11] == 0x6F2D8110 and gvt[12] == 0x6F2D7E50 and gvt[13] == F_SLOT13 and b.rtti(0x6F97C3F8) == ".?AVCGlueMgr@@",
      "CGlueMgr 虚表 0x6f97c3f8：槽 9＝FUN_6f099210（基类渲染主槽）、槽 11＝FUN_6f2d8110、槽 12＝FUN_6f2d7e50、槽 13＝FUN_6f0a2270")
    pins(b, {
        0x6F2D811A: "mov ecx, dword ptr [edi + 0x190]", 0x6F2D8122: "je 0x6f2d8292", 0x6F2D8150: "call 0x6f76f9b0",
        0x6F2D8215: "call 0x6f76f960", 0x6F2D82C9: "call 0x6f0ca3c0",
        0x6F76FA0A: "call 0x6f190160", 0x6F76FA29: "call 0x6f7637e0", 0x6F76FA37: "call 0x6f76d1b0", 0x6F76FA56: "call 0x6f19a2f0",
        0x6F2D7E50: "jmp 0x6f76f950", 0x6F76F950: "jmp 0x6f7668d0", 0x6F7668D0: "call 0x6f766840", 0x6F7668D7: "jmp 0x6f76b420",
        0x6F76B423: "mov eax, dword ptr [ebx + 8]", 0x6F76B446: "call 0x6f139190",
        0x6F0A3591: "lea esi, [ecx + 0x180]", 0x6F0A3599: "call 0x6f0cb480", 0x6F0A35A1: "jmp 0x6f0cb2c0",
        0x6F0CB2C0: "jmp 0x6f139800", 0x6F0CB481: "mov esi, dword ptr [ecx + 0x14]", 0x6F0CB485: "mov edi, dword ptr [ecx + 0xc]",
        0x6F0CB492: "call 0x6f184ee0", 0x6F184EE3: "cmp dword ptr [esi + 0x20], 0", 0x6F184EEB: "call dword ptr [eax + 0x14]",
        0x6F184EEE: "mov ecx, dword ptr [esi + 0x20]", 0x6F184EF2: "jmp 0x6f139190",
        0x6F139805: "call 0x6f13a9b0", 0x6F13980A: "call 0x6f1380a0", 0x6F13980F: "call 0x6f138210", 0x6F139819: "call 0x6f13a9b0",
        0x6F09946D: "mov ebx, dword ptr [edi + 0x1c]", 0x6F099474: "mov ecx, dword ptr [ebx + 0xc]", 0x6F09947A: "call dword ptr [eax + 0x24]",
        0x6F09947D: "mov ebx, dword ptr [ebx + 8]",
    }, "CGlueMgr 槽 11／槽 12 胶合 3D 支、CSpriteFrame 槽 12→冲刷体、槽 9 子链走查")
    NO_DRAW = {0x6F139800, 0x6F1380A0, 0x6F138210, 0x6F139190, F_SLOT12_SPRITE}
    A(not [c for c in b.calls_in(0x6F2D8110, 0x6F2D82D4) if c[1] in NO_DRAW] and not [c for c in b.calls_in(0x6F76F9B0, 0x6F76FA61) if c[1] in NO_DRAW]
      and not [c for c in b.calls_in(0x6F7668D0, 0x6F7668D5) if c[1] in NO_DRAW | {0x6F766840}]
      and {c[1] for c in b.calls_in(0x6F76B420, 0x6F76B458)} & NO_DRAW == {0x6F139190},
      "胶合 3D 支（槽 11 FUN_6f2d8110→FUN_6f76f9b0、槽 12→FUN_6f7668d0→FUN_6f76b420）体内零冲刷／零走查器调用；槽 12 的带遍历只做提交 FUN_6f139190")
    A(b.rel_xfers(0x6F139800) and sorted(s for s, _k in b.rel_xfers(0x6F139800)) == sorted([0x6F0CB2C0, 0x6F7376A4, 0x6F1C2CE6, 0x6F368264, 0x6F36831E])
      and b.rel_xfers(0x6F0CB2C0) == [(0x6F0A35A1, "jmp"), (0x6F3A3730, "call"), (0x6F3A3FD2, "call")],
      "冲刷体 FUN_6f139800 入口恰 5；胶合帧路唯一入口＝CSpriteFrame 槽 12 FUN_6f0a3590→0x6f0cb2c0（第 70 轮事实㉛ 复核一致）")
    say("  ⇒ 一帧内的静态序：根→CGlueMgr 三元组（槽 11：相机装配 FUN_6f190160＋带收集体 FUN_6f7637e0〔带空则零条目〕＋场景管理器 FUN_6f19a2f0＋基类槽 11；")
    say("    槽 12：带遍历提交，无冲刷；槽 13）→ 子链依序：每帧自身 槽 11→12→13。模型批的绘制只发生在 CSpriteFrame 槽 12 的冲刷体里。")

    # ---- C2 执行：AddChild 定序 ----
    say("")
    say("C2. 执行对拍：真实构造体＋真实 SetParent／AddChild＋真实槽 9 走查（子帧槽位以记录桩代行）")
    r = Rig(dll)
    m = r.m

    def new_screen():
        p = m.alloc(0x800)
        m.call(F_SCREEN_CTOR, ecx=p)
        return p

    def new_child(ctor, par, depth=None):
        f = m.alloc(0x400)
        m.call(ctor, args=(par, 0, 0), ecx=f)
        if depth is not None:
            m.w32(f + 0xA8, depth)
        return f

    def list_order(par):
        out, node = [], m.r32(par + 0x1C)
        while 0 < node < 0x80000000:                  # 链尾哨兵＝~&父[+0x18]（负值）
            out.append(m.r32(node + 0xC))
            node = m.r32(node + 8)
        return out
    trace = []

    def slot_rec(slot, argc):
        def fn(mm, ab):
            ecx, edx = r.regs()
            trace.append((ecx, slot, [mm.r32(ab + 4 * i) for i in range(argc)]))
            return argc, 0
        return fn

    def arm(objs, slots):
        """给每个对象一张私有虚表副本，把 slots 里的槽位换成记录桩（其余槽位保持真实）。"""
        ret0 = r.stub(lambda mm, ab: (0, 0))
        ret2 = r.stub(lambda mm, ab: (2, 0))
        ret3 = r.stub(lambda mm, ab: (3, 0))
        for o in objs:
            vt = m.alloc(4 * 57 + 16)
            m.w(vt, m.r(m.r32(o), 4 * 57))
            m.w32(o, vt)
            for sl, argc in slots.items():
                m.w32(vt + 4 * sl, r.stub(slot_rec(sl, argc)))
            m.w32(vt + 0xB8, ret3)       # 槽 46 边界矩形：返回 0（无效）；带三栈实参（ret 0xc）
            m.w32(vt + 0xB8, ret2)       # 槽 46 边界矩形：返回 0（无效）；带两栈实参（ret 8）；其前的 push ebx 是寄存器保存
            m.w32(vt + 0xBC, ret3)       # 槽 47 内衬矩形：返回 0；带三栈实参（ret 0xc）

    def run_tree(par, name_of):
        m.w(G_FRAMECTX, b"\0" * 0x40)
        m.wf(G_FRAMECTX, 0.016, 7.5)
        m.wf(G_FRAMECTX + 0x18, 0.0, 0.0, 0.6, 0.8)
        m.w32(par + 0xB0, 0x0C)
        del trace[:]
        m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=par)
        top = [(name_of.get(t[0], "父屏帧"), t[1]) for t in trace]
        kids = list_order(par)
        del trace[:]
        for c in kids:                    # 每个子帧以真实槽 9 走自身三元组
            m.w32(m.r32(c) + 0x24, F_SLOT9)
            m.w32(c + 0xB0, 0x0C)
            m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=c)
        triples = [(name_of.get(t[0], "父屏帧"), t[1]) for t in trace]
        return kids, top, triples
    # (a) 全部键 0、建序 Background→TopLeft→TopRight→屏帧
    par = new_screen()
    B = new_child(F_SPRITE_CTOR, par)
    TL = new_child(F_SPRITE_CTOR, par)
    TR = new_child(F_SPRITE_CTOR, par)
    S = new_child(F_FRAME_CTOR, par)
    name_of = {B: "Background", TL: "TopLeft", TR: "TopRight", S: "屏帧"}
    arm([par, B, TL, TR, S], {9: 1, 11: 3, 12: 0, 13: 0})        # 槽 11 带三栈实参（ret 0xc）；槽 12／13 无栈实参
    kids, top, tri = run_tree(par, name_of)
    A(kids == [B, TL, TR, S] and top == [("父屏帧", 11), ("父屏帧", 12), ("父屏帧", 13)] + [(nm, 9) for nm in ("Background", "TopLeft", "TopRight", "屏帧")]
      and [x for t in tri for x in (t[0], t[1])] == [x for nm in ("Background", "TopLeft", "TopRight", "屏帧") for x in (nm, 11, nm, 12, nm, 13)],
      "(a) 键全 0：真实 AddChild 的链序＝建序 Background→TopLeft→TopRight→屏帧；父帧三元组（11→12→13）先于子链，子链依序各调槽 9，子帧各走 11→12→13")
    say("    父帧记录：%s" % "、".join("%s:%d" % t for t in top))
    say("    子帧记录：%s" % "、".join("%s:%d" % t for t in tri))
    # (b) 异键：键小者在前
    par = new_screen()
    B = new_child(F_SPRITE_CTOR, par, 0)
    TL = new_child(F_SPRITE_CTOR, par, 5)
    TR = new_child(F_SPRITE_CTOR, par, 3)
    S = new_child(F_FRAME_CTOR, par, 0)
    name_of = {B: "Background(0)", TL: "TopLeft(5)", TR: "TopRight(3)", S: "屏帧(0)"}
    kids = list_order(par)
    A(kids == [B, S, TR, TL], "(b) 异键：键 0,5,3,0 依建序插入 ⇒ 链序＝键升序、同键保建序 [%s]" % "、".join(name_of[k] for k in kids))
    # (c) 屏帧先在、层后建（＝同键「后来者尾插」；摘挂原语 FUN_6f09c840 需完整屏对象，不在本台执行范围）
    par = new_screen()
    S = new_child(F_FRAME_CTOR, par)
    B = new_child(F_SPRITE_CTOR, par)
    TL = new_child(F_SPRITE_CTOR, par)
    TR = new_child(F_SPRITE_CTOR, par)
    kids = list_order(par)
    A(kids == [S, B, TL, TR], "(c) 对照：屏帧先建、三层后建 ⇒ [屏帧, Background, TopLeft, TopRight]（同键按插入先后＝后来者尾插）")

    # ---- C3 执行：帧×站×雾态 ----
    say("")
    say("C3. 执行对拍：帧×站×雾态（真实 CFog 构造／挂接／施加／还原；槽 11 的投影装配与内容绘制、槽 12 的绘制以桩代行并读设备雾期望块）")
    r = Rig(dll)
    m = r.m
    fog_default(r)
    par = new_screen()
    B, TL, TR = (new_child(F_SPRITE_CTOR, par) for _ in range(3))
    S = new_child(F_FRAME_CTOR, par)
    name_of = {B: "Background", TL: "TopLeft", TR: "TopRight", S: "屏帧"}
    cfog = m.alloc(0x100)
    m.call(0x6F1904F0, ecx=cfog)
    m.w32(cfog + 0x3C, 0xFFB2B2CC)
    m.w32(cfog + 0x5C, 0)
    m.wf(cfog + 0x7C, 1.0)
    m.wf(cfog + 0x9C, 0.0)
    m.wf(cfog + 0xBC, 7000.0)
    m.call(0x6F0A25B0, args=(cfog, 0), ecx=B, edx=0)             # 装载器 0x6f2c2ee0 同形：帧为 this、(CFog, 0)
    node = m.r32(B + 0x14C)
    f_att = (hex(m.r32(cfog)), hex(node), hex(m.r32(node)), hex(m.r32(node + 4)), hex(m.r32(node + 8)), m.r32(node + 0xC),
             hex(m.r32(B + 0x148)), hex(m.r32(B + 0x158)), hex(m.r32(TL + 0x14C)))
    A(m.r32(cfog) == 0x6F964ADC and 0 < node < 0x80000000 and m.r32(node + 8) == cfog and m.r32(node + 0xC) == 0
      and m.r32(node) == B + 0x148 and m.r32(node + 4) >= 0x80000000 and m.r32(TL + 0x14C) >= 0x80000000,
      "真实挂接 FUN_6f0a25b0(Background 帧, CFog, 0)（装载器 0x6f2c2ee0 同形）：帧 +0x148 环链头，[帧+0x14c]=新节点 {+0=链头, +4=尾哨兵, +8=CFog, +0xc=标签 0}；"
      "CFog 虚表 0x6f964adc（RTTI .?AVCFog@@）；TopLeft 的 +0x14c 仍为负哨兵（无效果）（读数 CFog 虚表=%s 节点=%s next=%s prev=%s 效果=%s 标签=%s B+0x148=%s B+0x158=%s TL+0x14c=%s）" % f_att)
    tl = []

    def at(tag):
        def fn(mm):
            ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            esi = mm.mu.reg_read(xr.UC_X86_REG_ESI)
            tl.append((tag, name_of.get(ecx if tag != "13尾" else esi, "0x%x" % (ecx if tag != "13尾" else esi)), fog_of(r)))
        return fn
    m.add_site_hook(0x6F0A36D1, at("11进"))
    m.add_site_hook(0x6F0A22A8, at("13尾"))

    def on_slot12(mm, ab):
        ecx, edx = r.regs()
        tl.append(("12", name_of.get(ecx, hex(ecx)), fog_of(r)))
        return 0, 0
    m.add_func_hook(F_SLOT12_SPRITE, on_slot12)
    for addr in (0x6F0A2780, 0x6F0CAB80):
        m.add_func_hook(addr, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F0CAA90, lambda mm, ab: (4, 0))
    for o in (B, TL, TR, S):
        m.w32(o + 0x108, 1)
        m.w32(o + 0x140, 0)
    ret0 = r.stub(lambda mm, ab: (0, 0))
    ret2 = r.stub(lambda mm, ab: (2, 0))      # 槽 46 带两栈实参（ret 8）；其前的 push ebx 是寄存器保存
    ret3 = r.stub(lambda mm, ab: (3, 0))      # 槽 47 带三栈实参（ret 0xc）

    def parent_slot(slot, argc):
        def fn(mm, ab):
            ecx, edx = r.regs()
            tl.append((str(slot), name_of.get(ecx, "父屏帧"), fog_of(r)))
            return argc, 0
        return fn

    def arm_parent():
        vt = m.alloc(4 * 57 + 16)
        m.w(vt, m.r(VT_SCREEN, 4 * 57))
        m.w32(par, vt)
        for sl in (11, 12, 13):
            m.w32(vt + 4 * sl, r.stub(parent_slot(sl, 3 if sl == 11 else 0)))
        m.w32(vt + 0xB8, ret2)
        m.w32(vt + 0xBC, ret3)
        m.w32(vt + 0x78, ret0)
    for o in (B, TL, TR, S):              # 子帧：槽 30 与槽 46/47 换桩，三元组保持真实
        vt = m.alloc(4 * 57 + 16)
        m.w(vt, m.r(m.r32(o), 4 * 57))
        m.w32(o, vt)
        m.w32(vt + 0xB8, ret2)
        m.w32(vt + 0xBC, ret3)
        m.w32(vt + 0x78, ret0)
    arm_parent()
    m.w32(par + 0xB0, 0x0C)
    m.w(G_FRAMECTX, b"\0" * 0x40)
    m.wf(G_FRAMECTX, 0.016, 7.5)
    m.wf(G_FRAMECTX + 0x18, 0.0, 0.0, 0.6, 0.8)
    del tl[:]
    m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=par)
    seq = [(t[1], t[0]) for t in tl]
    fogs = {(t[1], t[0]): t[2] for t in tl}
    A(seq == [("父屏帧", "11"), ("父屏帧", "12"), ("父屏帧", "13")] + [(nm, st) for nm in ("Background", "TopLeft", "TopRight") for st in ("11进", "12", "13尾")]
      + [("屏帧", "13尾")]
      and fogs[("Background", "11进")] == FOG_DEFAULT and fogs[("Background", "12")] == FOG_MENU and fogs[("Background", "13尾")] == FOG_DEFAULT
      and all(fogs[(nm, st)] == FOG_DEFAULT for nm in ("TopLeft", "TopRight") for st in ("11进", "12", "13尾")) and fog_of(r) == FOG_DEFAULT,
      "帧×站×雾态：屏帧三元组（DefaultZFog）→ Background 槽 11 进＝DefaultZFog → 槽 12＝MenuZFog(0, 0.0, 7000.0, 1.0, 0xffb2b2cc) → 槽 13 尾＝DefaultZFog；TopLeft／TopRight 全程 DefaultZFog")
    for t in tl:
        say("    %-10s %-5s 雾期望块=(%s, %s, %s, %s, %s)" % (t[1], t[0], t[2][0], fmt(t[2][1]), fmt(t[2][2]), fmt(t[2][3]), t[2][4]))
    A(fog_of(r) == FOG_DEFAULT and m.r32(cfog + 0xC0) == 0 and m.rf(cfog + 0xC4) == 20000.0 and m.rf(cfog + 0xC8) == 50000.0 and m.rf(cfog + 0xCC) == 0.0,
      "CFog 现场保存块 +0xc0..+0xd0＝施加时读到的 DefaultZFog（还原即写回该块）")
    m.w32(B + 0x124, 4)
    del tl[:]
    m.call(F_SLOT9, args=(G_FRAMECTX,), ecx=par)
    fogs = {(t[1], t[0]): t[2] for t in tl}
    A(fogs[("Background", "12")] == FOG_DEFAULT, "对照：Background 帧旗位置位（[帧+0x124] 位 4）⇒ 不施加不还原，槽 12 读到 DefaultZFog")

    # ================= D Q3 =================
    say("")
    say("D. Q3 合成对与帧对的投影×视图")
    say("D1. 静态：两站的装载序与矩阵构造体")
    pins(b, {
        0x6F17572A: "call 0x6f0e3980", 0x6F17575F: "call 0x6f0e39e0", 0x6F175796: "call 0x6f0e3970",
        0x6F17579E: "test byte ptr [esi + 0x2c], 2", 0x6F1757A2: "je 0x6f175822", 0x6F1757A9: "mov dword ptr [esp + 0x14], 0x3f800000",
        0x6F1757B1: "mov dword ptr [esp + 0x10], 0", 0x6F1757EB: "mov dword ptr [esp + 0x14], 0x43fa0000", 0x6F1757F3: "mov dword ptr [esp + 0x10], 0",
        0x6F175822: "mov dword ptr [esp + 0x14], 0x43fa0000", 0x6F17582A: "mov dword ptr [esp + 0x10], 0", 0x6F175832: "mov dword ptr [esp + 0xc], 0x3f19999a",
        0x6F17583A: "mov dword ptr [esp + 8], 0", 0x6F175842: "mov dword ptr [esp + 4], 0x3f4ccccd", 0x6F17584A: "mov dword ptr [esp], 0",
        0x6F175854: "call 0x6f0d30f0", 0x6F17585C: "call 0x6f0e3940", 0x6F175859: "lea ecx, [ebp - 0x7c]",
        0x6F175851: "lea ecx, [ebp - 0x7c]",
    }, "合成编排体 FUN_6f175550 层遍历二")
    A([b.fword(a) for a in (0x6F95AC20, 0x6F95ADA0, 0x6F95ADB0, 0x6F95FEC0)] == [1.0, 0.0, 0.0, 0.0]
      and b.bytes(0x6F95ADA0, 16) == struct.pack("<4f", 0, 1, 0, 0)
      and b.bytes(0x6F95ADB0, 16) == struct.pack("<4f", 0, 0, 1, 0) and b.bytes(0x6F95FEC0, 16) == struct.pack("<4f", 0, 0, 0, 1)
      and b.bytes(0x6F95AC20, 16) == struct.pack("<4f", 1, 0, 0, 0),
      "合成站的基 A 常量＝4×4 单位阵（0x6f95ac20／0x6f95ada0／0x6f95adb0／0x6f95fec0 四行）")
    c3940 = [s for s, t in b.calls_in(0x6F175550, 0x6F175949) if t == 0x6F0E3940]
    c3970 = [s for s, t in b.calls_in(0x6F175550, 0x6F175949) if t == 0x6F0E3970]
    c39e0 = [s for s, t in b.calls_in(0x6F175550, 0x6F175949) if t == 0x6F0E39E0]
    A(c3940 == [0x6F17585C] and c3970 == [0x6F175796] and c39e0 == [0x6F17575F], "FUN_6f175550 内：基 A 装载 1 站（0x6f175796）、基 B 装载 1 站（0x6f17575f）、投影装载 1 站（0x6f17585c），全部先于层回调调用点 0x6f175879，回调后无再装载")
    pins(b, {
        0x6F190021: "mulss xmm2, dword ptr [0x6f950d88]", 0x6F190031: "mulss xmm3, dword ptr [0x6f950d88]",
        0x6F19003E: "xorps xmm2, xmmword ptr [0x6f95a590]", 0x6F19004D: "xorps xmm3, xmmword ptr [0x6f95a590]",
        0x6F190083: "call 0x6f0d0af0", 0x6F190096: "mov dword ptr [esp + 0x14], 0x43fa0000", 0x6F19009E: "mov dword ptr [esp + 0x10], 0xc3fa0000",
        0x6F1900A6: "movss dword ptr [esp + 0xc], xmm0", 0x6F1900B1: "movss dword ptr [esp + 8], xmm0",
        0x6F1900BC: "movss dword ptr [esp + 4], xmm0", 0x6F1900C7: "movss dword ptr [esp], xmm0",
        0x6F1900CC: "call 0x6f0d30f0", 0x6F1900D4: "mov dword ptr [ebp - 0xc], 0x3f800000", 0x6F1900E2: "mov dword ptr [ebp - 8], 0x3f800000",
        0x6F1900E9: "mov dword ptr [ebp - 4], 0xbf800000", 0x6F1900F0: "call 0x6f1add40", 0x6F1900FB: "call 0x6f0e3940",
        0x6F19012F: "movss xmm0, dword ptr [esi]", 0x6F190133: "subss xmm0, dword ptr [ebp - 0x14]", 0x6F190138: "movss dword ptr [ebp - 0xc], xmm0",
        0x6F19013D: "movss xmm0, dword ptr [esi + 4]", 0x6F190142: "subss xmm0, dword ptr [ebp - 0x18]", 0x6F190147: "movss dword ptr [ebp - 8], xmm0",
        0x6F19014C: "call 0x6f1ab2d0", 0x6F190154: "call 0x6f0e3970",
        0x6F0A27A6: "cmp dword ptr [ecx + 0x108], 0", 0x6F0A27AF: "movss xmm0, dword ptr [ecx + 0xfc]", 0x6F0A27BA: "addss xmm0, dword ptr [0x6fbb9dfc]",
        0x6F0A27C8: "movss xmm0, dword ptr [ecx + 0xf8]", 0x6F0A27D0: "addss xmm0, dword ptr [0x6fbb9e00]", 0x6F0A27E5: "add ecx, 0x12c",
        0x6F0A27F0: "call 0x6f190000",
        0x6F0D3105: "subss xmm2, xmm3", 0x6F0D3119: "mov dword ptr [ecx + 0x10], 0", 0x6F0D3127: "divss xmm0, xmm2", 0x6F0D3139: "mov dword ptr [ecx + 8], 0",
        0x6F0D3163: "divss xmm3, xmm2", 0x6F0D316C: "xorps xmm3, xmm4", 0x6F0D316F: "movss dword ptr [ecx], xmm0", 0x6F0D3173: "movss dword ptr [ecx + 0x30], xmm3",
        0x6F0D3180: "subss xmm2, xmm3", 0x6F0D3189: "divss xmm0, xmm2", 0x6F0D3196: "movss dword ptr [ecx + 0x14], xmm0", 0x6F0D31A6: "movss dword ptr [ecx + 0x34], xmm3",
        0x6F0D31AB: "subss xmm1, xmm2", 0x6F0D31B3: "divss xmm5, xmm1", 0x6F0D31BB: "movss dword ptr [ecx + 0x28], xmm5",
        0x6F0D31C3: "movss dword ptr [ecx + 0x38], xmm2", 0x6F0D315C: "mov dword ptr [ecx + 0x3c], 0x3f800000",
        0x6F1ADD43: "movss xmm0, dword ptr [ecx]", 0x6F1ADD47: "mov eax, dword ptr [ebp + 8]", 0x6F1ADD4A: "movss xmm1, dword ptr [eax]",
        0x6F1ADD4E: "mulss xmm0, xmm1", 0x6F1ADD52: "movss dword ptr [ecx], xmm0", 0x6F1ADD5B: "mulss xmm0, xmm1", 0x6F1ADD69: "mulss xmm0, xmm1",
        0x6F1ADD72: "movss xmm1, dword ptr [eax + 4]", 0x6F1ADD7C: "mulss xmm0, xmm1", 0x6F1ADD85: "movaps xmm0, xmm1",
        0x6F1ADD88: "mulss xmm0, dword ptr [ecx + 0x14]", 0x6F1ADD8D: "mulss xmm1, dword ptr [ecx + 0x18]", 0x6F1ADD92: "movss dword ptr [ecx + 0x14], xmm0",
        0x6F1ADD97: "movss dword ptr [ecx + 0x18], xmm1",
        0x6F1ADD9C: "movss xmm1, dword ptr [eax + 8]", 0x6F1ADDA6: "mulss xmm0, xmm1", 0x6F1ADDB4: "mulss xmm0, xmm1", 0x6F1ADDC2: "mulss xmm0, xmm1",
        0x6F1AB2D6: "movss xmm1, dword ptr [ecx + 0xc]", 0x6F1AB2DB: "mulss xmm1, dword ptr [eax + 4]", 0x6F1AB2E0: "movss xmm0, dword ptr [eax]",
        0x6F1AB2E4: "mulss xmm0, dword ptr [ecx]", 0x6F1AB2E8: "addss xmm1, xmm0", 0x6F1AB2EC: "movss xmm0, dword ptr [ecx + 0x18]",
        0x6F1AB2F1: "mulss xmm0, dword ptr [eax + 8]", 0x6F1AB2F6: "addss xmm1, xmm0", 0x6F1AB2FA: "movss xmm0, dword ptr [ecx + 0x10]",
        0x6F1AB2FF: "addss xmm1, dword ptr [ecx + 0x24]", 0x6F1AB304: "movss dword ptr [ecx + 0x24], xmm1",
        0x6F0F0F43: "movss xmm1, dword ptr [0x6f95a590]", 0x6F0F0F4B: "push 0x1700", 0x6F0F0F6A: "movss xmm0, dword ptr [eax + 8]",
        0x6F0F0F6F: "xorps xmm0, xmm1", 0x6F0F0F79: "movss dword ptr [ebp - 0x3c], xmm0", 0x6F0F0FBA: "movss xmm0, dword ptr [eax + 0x20]",
        0x6F0F0FBF: "xorps xmm0, xmm1", 0x6F0F0FC2: "mov dword ptr [ebp - 8], 0x3f800000", 0x6F0F0FEF: "call dword ptr [0x6f94e4bc]",
        0x6F0F0FF9: "call dword ptr [0x6f94e4c0]",
        0x6F0F1019: "test byte ptr [ecx + 0x388], 0x40", 0x6F0F1031: "movups xmm0, xmmword ptr [eax + 0x10]", 0x6F0F1039: "movups xmm0, xmmword ptr [eax + 0x20]",
        0x6F0F103D: "xorps xmm0, xmm1", 0x6F0F10E0: "push 0x1701", 0x6F0F10E5: "call dword ptr [0x6f94e4bc]", 0x6F0F10EF: "call dword ptr [0x6f94e4c0]",
        0x6F0E3949: "call dword ptr [eax + 0x4c]", 0x6F0E3979: "call dword ptr [eax + 0x50]",
        0x6F0F11B9: "call 0x6f0e71a0", 0x6F0F11BE: "mov dword ptr [esi + 0xbe0], 1", 0x6F0F12C9: "call 0x6f0e7230",
        0x6F0E723A: "movdqu xmmword ptr [ecx + 0x16c], xmm0",
    }, "FUN_6f190000／FUN_6f0a27a0／FUN_6f0d30f0／FUN_6f1add40／FUN_6f1ab2d0／GL 上传两体／设备槽 19·20")
    A(b.fword(0x6F95AD98) == 2.0 and b.word(0x6F95A590) == 0x80000000 and b.fword(0x6F950D88) == 0.5, "常量 [0x6f95ad98]=2.0、[0x6f95a590]=符号掩码、[0x6f950d88]=0.5")
    A(b.word(VT_DEVICE + 0x4C) == 0x6F0F1100 and b.word(VT_DEVICE + 0x50) == 0x6F0F11B0 and b.word(VT_DEVICE + 0x54) == 0x6F0F12C0
      and b.word(VT_DEVICE + 0x90) == 0x6F0E5140 and b.rtti(VT_DEVICE) == ".?AVCGxDeviceOpenGl@@",
      "设备虚表 0x6f95d960（CGxDeviceOpenGl）：槽 19＝FUN_6f0f1100（投影：与 ctx+0xfc 现值逐字比较，不同则拷贝并上传）、槽 20＝FUN_6f0f11b0（基 A→ctx+0x13c）、槽 21＝FUN_6f0f12c0（基 B→ctx+0x16c）、槽 36＝FUN_6f0e5140（雾五值）")
    A(not [t for _a, _n, t in b.func(F_SLOT13) if "0x6f0e3940" in t or "0x6f0e3970" in t or "0x6f0e39e0" in t]
      and not [t for _a, _n, t in b.func(F_APPLY) if "0x6f0e3940" in t or "0x6f0e3970" in t or "0x6f0e39e0" in t],
      "槽 13（FUN_6f0a2270）与施加体 FUN_6f0a2300 体内零矩阵装载调用 ⇒ 槽 13 只还原环境效果，不还原投影／视图")
    pins(b, {
        0x6F0D3127: "divss xmm0, xmm2", 0x6F0D3163: "divss xmm3, xmm2", 0x6F0D316C: "xorps xmm3, xmm4", 0x6F0D316F: "movss dword ptr [ecx], xmm0",
        0x6F0D3189: "divss xmm0, xmm2", 0x6F0D318D: "divss xmm3, xmm2", 0x6F0D319B: "xorps xmm3, xmm4", 0x6F0D3196: "movss dword ptr [ecx + 0x14], xmm0",
        0x6F0D31B3: "divss xmm5, xmm1", 0x6F0D31B7: "divss xmm2, xmm1", 0x6F0D31C0: "xorps xmm2, xmm4", 0x6F0D31BB: "movss dword ptr [ecx + 0x28], xmm5",
        0x6F190009: "movss xmm2, dword ptr [ecx + 8]", 0x6F19000E: "addss xmm2, dword ptr [ecx]", 0x6F190012: "movss xmm3, dword ptr [ecx + 0xc]",
        0x6F190017: "addss xmm3, dword ptr [ecx + 4]", 0x6F190039: "movss dword ptr [ebp - 0x18], xmm2", 0x6F190048: "movss dword ptr [ebp - 0x14], xmm3",
        0x6F0A27BA: "addss xmm0, dword ptr [0x6fbb9dfc]", 0x6F0A27D0: "addss xmm0, dword ptr [0x6fbb9e00]",
    }, "正交构造器 FUN_6f0d30f0 与帧站中心／锚点取法")
    A(b.fword(0x6F95AD98) == 2.0, "常量 [0x6f95ad98]=2.0（正交构造器分子）")
    say("  ⇒ 正交构造器 FUN_6f0d30f0(&P, a, b, c, d, n, f)（行向量式 4×4）：P[0]=2/(b−a)、P[12]=−(a+b)/(b−a)；P[5]=2/(d−c)、P[13]=−(c+d)/(d−c)；")
    say("    P[10]=2/(f−n)、P[14]=−(n+f)/(f−n)；P[15]=1 ⇒ a..b 为 x 跨度、c..d 为 y 跨度、n..f 为 z 跨度，各自映到 NDC [−1,+1]。")
    say("  ⇒ 合成站（每层，先于层回调）：视口←层矩形；基 B←恒等；基 A←单位阵；投影←FUN_6f0d30f0(层矩形 c1, c3, c0, c2, 0, 500)")
    say("     ⇒ x 跨度 [c1,c3]、y 跨度 [c0,c2]、z 跨度 [0,500]（未中心化；z=0→NDC −1、z=500→NDC +1）。")
    say("  ⇒ 帧站（CSpriteFrame 槽 11 施加体内 FUN_6f0a2780→FUN_6f0a27a0→FUN_6f190000）：cx=(c1+c3)/2、cy=(c0+c2)/2；")
    say("     投影←FUN_6f0d30f0(c1−cx, c3−cx, c0−cy, c2−cy, −500, +500) 再把第 2 列（z 列）乘 −1（FUN_6f1add40 {1,1,−1}）⇒ NDC z=−z/500；")
    say("     基 A←单位阵＋平移 (a0−cx, a1−cy, 0)，a0=[帧+0xfc]+[0x6fbb9dfc]、a1=[帧+0xf8]+[0x6fbb9e00]。⇒ x 跨度 [c1,c3]、y 跨度 [c0,c2] 与合成站同，z 方向相反。")
    say("    设备包装：FUN_6f0e3940→槽 19（投影：FUN_6f0f1100 与 ctx+0xfc 现值逐字比较，不同则拷贝并上传）、FUN_6f0e3970→槽 20（基 A→ctx+0x13c）、FUN_6f0e39e0→槽 21（基 B→ctx+0x16c）。")

    # ---- D2 执行：两对矩阵捕获 ----
    say("")
    say("D2. 执行对拍：两对矩阵的 GL 上传捕获（真实 FUN_6f0d30f0／槽 19·20／FUN_6f0a27a0→FUN_6f190000／GL 上传两体）")
    r = Rig(dll)
    m = r.m

    def upload():
        del r.gl[:]
        r.gmode = None
        m.call(0x6F0F1010, args=(r.dev + 0xFC,), ecx=r.dev)
        m.call(0x6F0F0F30, args=(r.dev + 0x13C,))
        return {g[2]: g[1] for g in r.gl if g[0] == "glLoadMatrixf"}
    P = m.alloc(64)
    m.call(0x6F0D30F0, args=(fbits(0.0), fbits(0.8), fbits(0.0), fbits(0.6), fbits(0.0), fbits(500.0)), ecx=P)
    m.call(0x6F0E3940, ecx=P)                          # 包装体把矩阵经 ECX 入、压栈后调设备槽
    V = m.alloc(48)
    m.wf(V, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)
    m.call(0x6F0E39E0, ecx=V)
    m.call(0x6F0E3970, ecx=V)
    Pc, Vc = m.rf(r.dev + 0xFC, 16), m.rf(r.dev + 0x13C, 12)
    glc = upload()
    fr = m.alloc(0x400)
    m.w32(fr, VT_SPRITE)
    m.w32(fr + 0x108, 1)
    m.wf(fr + 0x12C, 0.0, 0.0, 0.6, 0.8)
    m.wf(fr + 0xF8, 0.0, 0.0, 0.6, 0.8)
    m.wf(0x6FBB9DFC, 0.0, 0.0)
    m.call(0x6F0A27A0, ecx=fr)
    Pf, Vf = m.rf(r.dev + 0xFC, 16), m.rf(r.dev + 0x13C, 12)
    glf = upload()
    say("    合成对 投影（设备 ctx+0xfc，行主 16 浮点）：%s" % " ".join(fmt(x, 6) for x in Pc))
    say("    合成对 基 A（ctx+0x13c，12 浮点）：%s" % " ".join(fmt(x, 6) for x in Vc))
    say("    帧对   投影：%s" % " ".join(fmt(x, 6) for x in Pf))
    say("    帧对   基 A：%s" % " ".join(fmt(x, 6) for x in Vf))
    say("    GL 上传（glLoadMatrixf 列主序）帧对 投影：%s" % " ".join(fmt(x, 6) for x in glf[0x1701]))
    say("    GL 上传 帧对 视图：%s" % " ".join(fmt(x, 6) for x in glf[0x1700]))

    def mulm(M16, v):
        return [sum(M16[4 * c + rr] * v[c] for c in range(4)) for rr in range(4)]

    def eng(V12, P16, p):
        ve = [p[0] * V12[rr] + p[1] * V12[3 + rr] + p[2] * V12[6 + rr] + V12[9 + rr] for rr in range(3)] + [1.0]
        return mulm(P16, ve)
    modelPc = [2.0 / 0.8, 0, 0, 0, 0, 2.0 / 0.6, 0, 0, 0, 0, 2.0 / 500.0, 0, -1.0, -1.0, 0.0, 1.0]
    modelPf = [2.0 / 0.8, 0, 0, 0, 0, 2.0 / 0.6, 0, 0, 0, 0, -2.0 / 1000.0, 0, 0.0, 0.0, 0.0, 1.0]
    A(close(Pc[0], modelPc[0]) and close(Pc[5], modelPc[5]) and close(Pc[10], modelPc[10]) and close(Pc[12], -1.0) and close(Pc[13], -1.0) and close(Pc[14], -1.0)
      and Vc == [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0] and close(Pf[0], modelPf[0]) and close(Pf[5], modelPf[5]) and close(Pf[10], modelPf[10])
      and Pf[11] == 0.0 and Pf[12] == 0.0 and Pf[13] == 0.0 and Pf[14] == 0.0 and Pf[15] == 1.0
      and Vf[:9] == [1, 0, 0, 0, 1, 0, 0, 0, 1] and close(Vf[9], -0.4) and close(Vf[10], -0.3) and Vf[11] == 0.0,
      "独立模型对拍：合成对＝diag(2/0.8, 2/0.6, 2/500, 1)＋平移列 (−1, −1, −1)（未中心化、z∈[0,500]）×单位基；帧对＝正交 z 行取负（−2/1000）×恒等旋转＋平移 (−0.4, −0.3, 0)")
    bad = []
    for p in ((0.0, 0.0, 0.0), (0.8, 0.6, 0.0), (0.5, 0.3, 498.0), (0.5, 0.3, -498.0), (1.0, 1.0, 498.6), (-0.17, 0.0, 497.9)):
        for tag, Vx, Px, gl in (("合成", Vc, Pc, glc), ("帧", Vf, Pf, glf)):
            c = eng(Vx, Px, p)
            vg = mulm(gl[0x1700], list(p) + [1.0])
            cg = mulm(gl[0x1701], vg)
            if not all(close(c[i], cg[i], 1e-5) for i in range(4)):
                bad.append((tag, p, c, cg))
    A(not bad, "GL 口径核对：P_gl·(V_gl·p) 与引擎行向量式 (p·基A)·投影 逐分量一致（%d 点×2 对）⇒ GL 裁剪坐标＝引擎裁剪坐标；视图上传翻输出 z、投影上传翻第 2 列，二者相消" % 12)
    depth = lambda c: (c[2] / c[3] + 1.0) / 2.0
    rows = []
    for z in (497.9, 498.0, 498.6, 0.0, 500.0, -500.0):
        dc = depth(eng(Vc, Pc, (0.5, 0.3, z)))
        df = depth(eng(Vf, Pf, (0.5, 0.3, z)))
        rows.append((z, df, dc, z / 500.0))
        say("    z=%7.1f：帧对深度 %s（裁剪 z=%s）｜合成对深度 %s（裁剪 z=%s）｜产品 ortho_e0233(0,1,0,1,0,500) 深度 %s" % (
            z, fmt(df), fmt(eng(Vf, Pf, (0.5, 0.3, z))[2]), fmt(dc), fmt(eng(Vc, Pc, (0.5, 0.3, z))[2]), fmt(z / 500.0)))
    A(all(close(rw[1], (1.0 - rw[0] / 500.0) / 2.0, 1e-5) for rw in rows) and close(rows[0][1], 0.0021, 1e-4) and close(rows[2][1], 0.0014, 1e-4),
      "帧对深度＝(1 − z/500)/2：z=+500→0（最近）、z=0→0.5、z=−500→1（最远）；角层 z∈(497.9,498.6) ⇒ 深度 0.0021..0.0014（近端）")
    A(all(close(rw[2], rw[0] / 500.0, 1e-5) for rw in rows if 0.0 <= rw[0] <= 500.0),
      "合成对深度＝z/500（z∈[0,500]：z=0 最近、z=500 最远）——与帧对的 z 方向相反")
    # Background 相机支：真实 FUN_6f190160→FUN_6f190210（合成 CCamera 记录＝菜单静态位；E-0295 事实⑱ 布局）
    cam = m.alloc(0x180)
    m.wf(cam + 0x3C, 4204.580078125, 506.31298828125, 414.7569885253906)
    m.wf(cam + 0x64, -1802.1300048828125, 349.0220031738281, 940.4559936523438)
    m.wf(cam + 0x114, 1.0465600490570068)
    m.wf(cam + 0xCC, 331.0)
    m.wf(cam + 0xAC, 70000.0)
    m.wf(cam + 0xF0, 1.0, 0.0)
    m.wf(cam + 0x140, 1.0, 0.0)
    m.wf(cam + 0x168, 1.0, 0.0)
    m.call(0x6F190160, args=(fr + 0x12C, 0), edx=fr + 0x12C, ecx=cam)
    Pk, Vk = m.rf(r.dev + 0xFC, 16), m.rf(r.dev + 0x13C, 12)
    glk = upload()
    n_, f_ = 331.0, 70000.0
    asp = 0.8 / 0.6
    exp11 = f32(1.0 / f32(math.tan(f32(f32(1.0465600490570068) * 0.5) / f32(math.sqrt(asp * asp + 1.0)))))
    ex = (4204.580078125, 506.31298828125, 414.7569885253906)
    at = (-1802.1300048828125, 349.0220031738281, 940.4559936523438)
    fw = [at[i] - ex[i] for i in range(3)]
    ln = math.sqrt(sum(x * x for x in fw))
    fw = [x / ln for x in fw]
    s_ = [fw[1], -fw[0], 0.0]                      # f × (0,0,1)
    ls = math.sqrt(sum(x * x for x in s_))
    s_ = [x / ls for x in s_]
    u_ = [s_[1] * fw[2] - s_[2] * fw[1], s_[2] * fw[0] - s_[0] * fw[2], s_[0] * fw[1] - s_[1] * fw[0]]
    exp_v = [s_[0], u_[0], fw[0], s_[1], u_[1], fw[1], s_[2], u_[2], fw[2]] + [-(basis[0] * ex[0] + basis[1] * ex[1] + basis[2] * ex[2]) for basis in (s_, u_, fw)]
    A(close(Pk[0] * asp, Pk[5], 1e-5) and close(Pk[5], exp11, 1e-5) and close(Pk[10], (f_ + n_) / (f_ - n_)) and close(Pk[14], -2 * f_ * n_ / (f_ - n_))
      and Pk[11] == 1.0 and all(close(Vk[i], exp_v[i], 1e-5) for i in range(9)) and all(close(Vk[9 + i], exp_v[9 + i], 1e-4) for i in range(3)),
      "Background 相机支（真实 FUN_6f190160→FUN_6f190210；合成 CCamera 记录＝菜单静态位、三角度轨置零）：投影＝透视(fov 1.04656, aspect=(rect[3]−rect[1])/(rect[2]−rect[0])=800/600, 331, 70000；E-0295 事实⑥⑭⑮⑲)、"
      "基 A 的 12 浮点＝列存 {s,u,f} 三列＋平移（V[3c+r]＝行向量基第 r 行第 c 列；s=normalize(f×ẑ)、u=normalize(s×f)、f=normalize(at−eye)）、平移＝−(s·eye,u·eye,f·eye)"
      "（独立模型对拍 12 分量最大差 %s；基 A 读数 %s）" % (fmt(max(abs(Vk[i] - exp_v[i]) for i in range(12)), 4), " ".join(fmt(x, 7) for x in Vk)))
    pv = (0.5, 0.3, 1000.0)
    zc = eng(Vk, Pk, pv)
    wz = fw[0] * (pv[0] - ex[0]) + fw[1] * (pv[1] - ex[1]) + fw[2] * (pv[2] - ex[2])
    A(zc[3] > 0 and close(zc[3], wz, 1e-4), "相机支裁剪 w＝视空间 z＝f·(p−eye)（m[11]=+1）：读数 %s" % fmt(zc[3]))
    say("    相机支 GL 上传 投影：%s" % " ".join(fmt(x, 6) for x in glk[0x1701]))
    say("    相机支 GL 上传 视图：%s" % " ".join(fmt(x, 6) for x in glk[0x1700]))
    # ---- D3 投影上传的设备旗分支 ----
    say("")
    say("D3. 投影上传 FUN_6f0f1010 的设备旗分支（[ctx+0x388] 位 0x40）：置位＝直传；清零且 P[15]≠1.0＝再右乘 0.2 缩放阵")
    pins(b, {
        0x6F0F106C: "jne 0x6f0f10e0", 0x6F0F106E: "ucomiss xmm0, dword ptr [0x6f950d8c]", 0x6F0F1079: "jnp 0x6f0f10e0",
        0x6F0F107B: "movaps xmm0, xmmword ptr [0x6f95fe90]", 0x6F0F108C: "movaps xmm0, xmmword ptr [0x6f95fea0]",
        0x6F0F109E: "movaps xmm0, xmmword ptr [0x6f95feb0]", 0x6F0F10A9: "movaps xmm0, xmmword ptr [0x6f95fec0]",
        0x6F0F10B4: "call 0x6f1ab770", 0x6F0F10E0: "push 0x1701", 0x6F0E43D7: "mov dword ptr [esi + 0x388], 0x7f",
        0x6F0E57F4: "shl edx, cl", 0x6F0E57F6: "not edx", 0x6F0E57FA: "and edx, dword ptr [esi + 0x388]", 0x6F0E5802: "mov dword ptr [esi + 0x388], edx",
    }, "投影上传的旗分支／设备初始化旗值／旗位清除体")
    C16 = m.rf(0x6F95FE90, 16)
    A(all(close(C16[i], v, 1e-7) for i, v in enumerate([0.2, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 1.0])) and b.entry_by_cc(0x6F0E43D7) == 0x6F0E432A,
      "缩放常量阵 [0x6f95fe90]（16 浮点）＝diag(0.2, 0.2, 0.2, 1)；写站 0x6f0e43d7∈FUN_6f0e432a")
    A(b.find_all_text(bytes.fromhex("c786880300007f000000")) == [0x6F0E43D7] and sorted(va for va, s in b.ptrs(0x6F0E57E0)) == [0x6F95D7CC, 0x6F95D910, 0x6F95D9F4]
      and not b.rel_xfers(0x6F0E57E0) and all(s == ".rdata" for va, s in b.ptrs(0x6F0E57E0)),
      "[ctx+0x388] 初值 0x7f 的写站唯一＝0x6f0e43d7∈FUN_6f0e432a（设备初始化，位 0x40 置位）；按位清除体 FUN_6f0e57e0 零直呼、3 处 .rdata 函数指针引用（虚调用，调用面未逐）")
    Pt = m.alloc(64)

    def up(P16):
        m.w(r.dev + 0xFC, struct.pack("<16f", *P16))
        del r.gl[:]
        m.call(0x6F0F1010, args=(r.dev + 0xFC,), ecx=r.dev)
        return {g[2]: g[1] for g in r.gl if g[0] == "glLoadMatrixf"}[0x1701]

    def direct(P16):                                   # 直传形＝行 2 取负后的转置（列主序）
        Pn = list(P16)
        Pn[8:12] = [-x for x in Pn[8:12]]
        return [Pn[4 * c + r] for c in range(4) for r in range(4)]
    ortho = list(Pf)
    persp = [2.30977, 0.0, 0.0, 0.0, 0.0, 3.07969, 0.0, 0.0, 0.0, 0.0, -1.0095, -1.0, -1.0, -1.0, -1.0, 2.0]
    res = {}
    for tag, P16 in (("正交", ortho), ("P15=2", persp)):
        m.w32(r.dev + 0x388, 0x7F)
        res[(tag, "置位")] = up(P16)
        m.w32(r.dev + 0x388, 0x3F)
        res[(tag, "清零")] = up(P16)
    m.w32(r.dev + 0x388, 0x7F)

    def scaled(d):                                     # 右乘 diag(0.2,0.2,0.2,1)：列主序里下标 %4==3 的行 3 分量不变
        return [0.2 * x if i % 4 != 3 else x for i, x in enumerate(d)]
    A(all(close(a, b_, 1e-5) for a, b_ in zip(res[("正交", "置位")], direct(ortho))) and res[("正交", "清零")] == res[("正交", "置位")]
      and all(close(a, b_, 1e-5) for a, b_ in zip(res[("P15=2", "置位")], direct(persp)))
      and all(close(a, b_, 1e-5) for a, b_ in zip(res[("P15=2", "清零")], scaled(direct(persp)))),
      "上传体 FUN_6f0f1010 四例：旗置位（0x7f）⇒ 上传＝行 2 取负后的转置；旗清零（0x3f）且 P[15]==1.0（正交）⇒ 与置位支逐值相同；"
      "旗清零且 P[15]≠1.0 ⇒ 再右乘 diag(0.2,0.2,0.2,1)（前三列×0.2）。设备初始化置 0x7f ⇒ 按初始化值走直传支；运行期该旗未直读")
    say("    P[15]=2 例：置位支 %s" % " ".join(fmt(x, 5) for x in res[("P15=2", "置位")]))
    say("    P[15]=2 例：清零支 %s" % " ".join(fmt(x, 5) for x in res[("P15=2", "清零")]))

    # ================= E Q4 =================
    say("")
    say("E. Q4 进菜单瞬态：装载器尾段的序列请求与首绘")
    say("E1. 静态：请求实参、匹配体、名表来源、[0x6fbe548c] 写站")
    pins(b, {
        0x6F2C2EEC: "cmp dword ptr [0x6fbe548c], 0", 0x6F2C2EF5: "je 0x6f2c2f1f", 0x6F2C2EF7: "push 0x200", 0x6F2C2EFC: "push 2",
        0x6F2C2EFE: "mov dword ptr [ebp - 0x220], 2", 0x6F2C2F08: "mov dword ptr [ebp - 0x21c], 4", 0x6F2C2F17: "lea edx, [ebp - 0x220]",
        0x6F2C2F1F: "mov dword ptr [ebp - 0x21c], 2", 0x6F2C2F2E: "push 0", 0x6F2C2F30: "push 1", 0x6F2C2F32: "lea edx, [ebp - 0x21c]",
        0x6F2C2F3A: "call 0x6f186590", 0x6F2C2F44: "mov dword ptr [esp], 0", 0x6F2C2F56: "call 0x6f184f00",
        0x6F2C3010: "mov dword ptr [ebp - 0x214], 2", 0x6F2C301F: "push 0", 0x6F2C3021: "push 1", 0x6F2C3023: "lea edx, [ebp - 0x214]",
        0x6F2C302B: "call 0x6f186590",
        0x6F2C30EA: "mov dword ptr [ebp - 0x218], 2", 0x6F2C30F9: "push 0", 0x6F2C30FB: "push 1", 0x6F2C30FD: "lea edx, [ebp - 0x218]",
        0x6F2C3105: "call 0x6f186590",
        0x6F18659D: "mov esi, dword ptr [ebx + 0x30]", 0x6F1865A2: "jne 0x6f1865ae", 0x6F1865A4: "fldz ", 0x6F1865AE: "and dword ptr [ebp + 0xc], 0xffffff",
        0x6F186637: "and ecx, 0xfc0", 0x6F18663D: "and eax, 4", 0x6f186640: "mov dword ptr [edx], ecx", 0x6f18664a: "push dword ptr [ebp - 4]",
        0x6F18664D: "mov ecx, dword ptr [ecx]", 0x6F18664F: "push dword ptr [ebp + 8]", 0x6F186652: "mov dword ptr [edx + 4], ecx",
        0x6F18665B: "call 0x6f182ce0", 0x6F186663: "cmp dword ptr [eax + 0xc], 0", 0x6F186667: "jne 0x6f1866c1",
        0x6F186669: "dec byte ptr [ebx + 0x34]", 0x6F18666E: "mov word ptr [ebx + 0x35], 0", 0x6F1866B6: "fldz ", 0x6F1866BE: "ret 8",
        0x6F18671E: "test dl, 3", 0x6F18674A: "mov word ptr [ebx + 0x2c], ax", 0x6F186752: "call dword ptr [eax + 0x20]",
        0x6F186773: "fld dword ptr [ebp + 8]", 0x6F18677F: "test edx, 0x1000", 0x6F1867D0: "dec byte ptr [ebx + 0x34]",
        0x6F1867F7: "mov word ptr [ebx + 0x2c], ax", 0x6F1867FD: "call dword ptr [eax + 0x40]", 0x6F186803: "cmp dword ptr [ecx], eax",
        0x6F18680D: "call dword ptr [eax + 0x20]", 0x6F186810: "fld dword ptr [ebp + 8]", 0x6F186819: "ret 8",
        0x6F182CEB: "or edx, 0xffffffff", 0x6F182CF9: "mov dword ptr [esi + 4], 0", 0x6F182D03: "cmp dword ptr [ecx + 8], ebx",
        0x6F182D06: "jbe 0x6f182dd7", 0x6F182D11: "mov ecx, dword ptr [ecx + 0xc]", 0x6F182D32: "call 0x6f1828e0",
        0x6F182DC1: "inc ebx", 0x6F182DC5: "add eax, 0x1c", 0x6F182DDB: "je 0x6f182ee5",
        0x6F182900: "cmp dword ptr [ebx + 4], edi", 0x6F182903: "jbe 0x6f18295e", 0x6F18291C: "cmp ecx, dword ptr [ebx + eax*4]",
        0x6f182922: "jne 0x6f182937", 0x6F182926: "mov edx, 1", 0x6F18292B: "shl edx, cl", 0x6F182930: "or dword ptr [ecx], edx",
        0x6F18294A: "test dword ptr [eax + edi*4], 0x80000000", 0x6F182953: "inc dword ptr [esi]",
    }, "FUN_6f2c2d10 尾段请求实参／FUN_6f186590／匹配体 FUN_6f182ce0／逐序列比对 FUN_6f1828e0")
    say("  ⇒ 装载器尾段对三层精灵各推一个序列请求 FUN_6f186590(精灵, EDX=&请求 id 数组, 栈=(id 个数, 0))：")
    say("    Background＝[0x6fbe548c]≠0 ? (个数 2, id {2,4}) : (个数 1, id {2})；TopLeft／TopRight＝(个数 1, id {2})；随后 Background 立即 FUN_6f184f00(精灵, 0, dt=0.0)。")
    pins(b, {
        0x6f1a174a: "mov ecx, dword ptr [ebp + 8]", 0x6F1A175E: "call 0x6f12f630", 0x6F1A1847: "mov ecx, dword ptr [ebp + 0xc]",
        0x6F1A1851: "call 0x6f18e410", 0x6F1A18AE: "call 0x6f02a6e0", 0x6F1A18D2: "call 0x6f18e410", 0x6F1A18EB: "call dword ptr [0x6f94e42c]",
        0x6F18E432: "push dword ptr [esi + 8]", 0x6F18E43C: "call 0x6f12068e", 0x6F18E448: "lea ecx, [esi + 0xc]", 0x6F18E44B: "call 0x6f18e000",
        0x6F18E452: "jne 0x6f18e466", 0x6F18E466: "mov eax, dword ptr [eax + 0x18]", 0x6F18E46C: "mov dword ptr [edi], eax",
        0x6F0A38CD: "call 0x6f1850d0", 0x6F0A38D2: "mov ecx, 0x6f95a550", 0x6F0A38D9: "call 0x6f18e390", 0x6F0A38E3: "push 0",
        0x6F0A38E5: "push 0", 0x6F0A38E7: "push 0", 0x6F0A38E9: "push esi", 0x6F0A38EC: "call dword ptr [0x6fb662ec]",
        0x6F18E396: "push 0x6f964a70", 0x6F18E39B: "push 0x34", 0x6F18E39F: "call 0x6f120628", 0x6F18E3AA: "call 0x6f18d180",
        0x6F18E3B7: "push 0x6f964a60", 0x6f18e3bc: "push edi", 0x6F18E3BD: "call 0x6f120688", 0x6F18E3C3: "mov dword ptr [esi + 8], eax",
        0x6F18E3CE: "jmp 0x6f04f1c0", 0x6F18D18D: "mov dword ptr [esi], 0x6f964a54", 0x6F18D193: "call 0x6f18d0a0",
        0x6F382E43: "call 0x6f33e580", 0x6F382E48: "push eax", 0x6F382E59: "call 0x6f186a90", 0x6F33E580: "mov eax, dword ptr [0x6fbe5d8c]",
        0x6F33E598: "call 0x6f335280", 0x6F335286: "mov edx, 0x6f98a520", 0x6F33528B: "push 0", 0x6F33528D: "call 0x6f18e490",
        0x6F335298: "mov edx, 0x6f98a528", 0x6F33529D: "push 1", 0x6F3352AA: "mov edx, 0x6f98a530", 0x6F3352AF: "push 2",
        0x6F3352BC: "mov edx, 0x6f98a538", 0x6F3352C1: "push 3",
        0x6F18E49B: "call 0x6f120694", 0x6F18E4AA: "call 0x6f18dc30", 0x6F18E4E3: "mov eax, dword ptr [ebp + 8]",
        0x6F18E4E7: "mov dword ptr [esi + 0x18], eax",
    }, "媒体构造 FUN_6f1a16d0／名表查找 FUN_6f18e410／帧路安装 FUN_6f0a38c0／名表构造 FUN_6f18e390／单位路 FUN_6f382b84／登记 FUN_6f335280")
    A(b.cstr(0x6F964A70) == "HTOKENIZER" and b.cstr(0x6F964A60) == "Tokenizer.cpp" and b.cstr(0x6F95A550) == ' \t\r\n",;',
      "名表类＝HTOKENIZER（Tokenizer.cpp）；帧路传入的分词集串 0x6f95a550＝%r（空格／制表／回车／换行／双引号／逗号／分号）" % b.cstr(0x6F95A550))
    A(b.iat_map().get(0x6F94E6C0) == ("Storm.dll", "#590") and b.iat_map().get(0x6F94E6B8) == ("Storm.dll", "#507")
      and b.iat_map().get(0x6F94E6BC) == ("Storm.dll", "#504") and b.iat_map().get(0x6F94E6B4) == ("Storm.dll", "#509")
      and b.bytes(0x6F120694, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E6C0) and b.bytes(0x6F12068E, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E6BC)
      and b.bytes(0x6F120682, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E6B4) and b.bytes(0x6F120688, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E6B8)
      and iat.get(0x6F94E42C) == ("MSVCR120.dll", "qsort"),
      "名表四导入：0x6f120694→Storm!#590（串哈希）、0x6f12068e→#504（分词）、0x6f120682→#509（串比较）、0x6f120688→#507（串拷）；0x6f94e42c＝MSVCR120!qsort")
    A([b.cstr(a) for a in (0x6F98A520, 0x6F98A528, 0x6F98A530, 0x6F98A538)] == ["Stand", "Birth", "Death", "AllyPing"],
      "单位路名表 [0x6fbe5d8c] 的启动期登记（FUN_6f335280）：Stand=0、Birth=1、Death=2、AllyPing=3")
    A(b.word(0x6FB662EC) == 0x6F186A90 and not [c for c in b.calls_in(0x6F0A38C0, 0x6F0A38F0) if c[1] == 0x6F18E490]
      and b.rel_xfers(0x6F335280) == [(0x6F33E598, "call")] and sorted(s for s, _k in b.rel_xfers(0x6F33E580)) == [0x6F35A11F, 0x6F382E43, 0x6F382EA6, 0x6F382F63, 0x6F383023, 0x6F3B8CB6, 0x6F3B8D28, 0x6F3BE80B],
      "帧路安装把「FUN_6f18e390 现建的名表」直接传给装载终化（[0x6fb662ec]＝FUN_6f186a90），安装体内零登记调用；带登记的名表 [0x6fbe5d8c] 的取值体 FUN_6f33e580 只在世界单位带被调（8 站）")
    inraw, secn = b.in_raw(0x6FBE548C)
    A(inraw is False and secn == ".data" and sorted(va for va, s in b.ptrs(0x6FBE548C)) == [0x6F2B10E6, 0x6F2B10F2, 0x6F2C2EEE, 0x6F2E9182]
      and all(s == ".text" for va, s in b.ptrs(0x6FBE548C)),
      "[0x6fbe548c]：盘面 .data 无初值（零初始化）；全镜像引用恰 4 处（读 0x6f2c2eee；写 0x6f2b10e6／0x6f2b10f2／0x6f2e9182）")
    pins(b, {
        0x6F2B10D4: "cmp dword ptr [ebp + 8], 0", 0x6F2B10DA: "call 0x6f2c1100", 0x6F2B10DF: "mov dword ptr [0x6fb69028], eax",
        0x6F2B10E4: "mov dword ptr [0x6fbe548c], 1", 0x6F2B10F0: "mov dword ptr [0x6fbe548c], 0",
        0x6F2E9180: "mov dword ptr [0x6fbe548c], ecx",
    }, "[0x6fbe548c] 的三个写站")
    A(not b.rel_xfers(0x6F2E9180) and not b.ptrs(0x6F2E9180), "setter FUN_6f2e9180（[0x6fbe548c]←ECX）：全 .text 零直呼／零转跳、全镜像零函数指针引用（两通道）⇒ 本版不可达")
    x10a0 = b.rel_xfers(0x6F2B10A0)
    say("    FUN_6f2b10a0（按实参写 [0x6fbe548c]←1/0，同时写当前屏枚举 [0x6fb69028]←FUN_6f2c1100()）的直呼站：%s；函数指针引用 %d 处" % (
        ["0x%08x∈FUN_%08x" % (s, b.entry_by_cc(s)) for s, _k in x10a0] or "无", len(b.ptrs(0x6F2B10A0))))
    A(b.rel_xfers(0x6F2C2D10) == [(0x6F2A7989, "call"), (0x6F2E27D9, "call")] and b.entry_by_cc(0x6F2A7989) == 0x6F2A78C0
      and not [t for _a, _n, t in b.func(0x6F2A78C0) if "0x6fbe548c" in t],
      "三层帧的首建点＝CGlueMgr 构造（0x6f2a7989），构造体内不写 [0x6fbe548c] ⇒ 首建时读到的是零初值（或更早的启动期写站）")
    pins(b, {
        0x6F2C2D46: "cmp dword ptr [esi + 0x190], 0", 0x6F2C2D4D: "lea ebx, [esi + 0x190]", 0x6F2C2D53: "jne 0x6f2c2f61",
        0x6F2C2DBA: "mov dword ptr [ebx], edi",
        0x6F2C2F61: "cmp dword ptr [esi + 0x194], 0", 0x6F2C2F68: "jne 0x6f2c303b", 0x6F2C2FC3: "mov dword ptr [esi + 0x194], edi",
        0x6F2C303B: "cmp dword ptr [esi + 0x198], 0", 0x6F2C3042: "jne 0x6f2c3115", 0x6F2C309D: "mov dword ptr [esi + 0x198], edi",
        0x6F2C3115: "mov edi, dword ptr [ebp + 8]", 0x6F2C3118: "mov esi, 3", 0x6F2C3120: "mov ecx, dword ptr [ebx]",
        0x6F2C3122: "test ecx, ecx", 0x6F2C3124: "je 0x6f2c313a", 0x6F2C3126: "mov eax, dword ptr [ecx]", 0x6F2C3128: "test edi, edi",
        0x6F2C312A: "jne 0x6f2c3134", 0x6F2C312C: "call dword ptr [eax + 0xd0]", 0x6F2C3134: "call dword ptr [eax + 0xd4]",
        0x6F2C313A: "add ebx, 4", 0x6F2C313D: "dec esi", 0x6F2C313E: "jne 0x6f2c3120", 0x6F2C315B: "ret 4",
    }, "建帧体的三段按需门、指针存站与尾段显隐循环")
    pins(b, {
        0x6F2A7351: "mov dword ptr [esi], 0x6f9820f4", 0x6F2A73AE: "mov dword ptr [esi + 0x190], 0",
        0x6F2A73B8: "mov dword ptr [esi + 0x194], 0", 0x6F2A73C2: "mov dword ptr [esi + 0x198], 0",
        0x6F2A76A2: "mov dword ptr [esi], 0x6f9840d4", 0x6F2A76C1: "mov dword ptr [esi + 0x190], 0",
        0x6F2A76CB: "mov dword ptr [esi + 0x194], 0", 0x6F2A76D5: "mov dword ptr [esi + 0x198], 0",
    }, "胶合带内另两个「+0x190／+0x194／+0x198 写零」函数所写的虚表")
    vt_glue = list(struct.unpack("<57I", b.bytes(0x6F97C3F8, 228)))
    fam19x = set(vt_glue) | {0x6F2C2D10, 0x6F2E2790}
    D19X = (0x190, 0x194, 0x198)

    def w19x(entries):
        out_ = []
        for f_ in sorted(entries):
            try:
                body_ = b.func(f_)
            except SystemExit:
                continue
            out_ += [(f_, a_, t_) for a_, _s_, t_ in body_ if t_.startswith("mov dword ptr [") and any(("+ 0x%x]" % d_) in t_ for d_ in D19X)]
        return out_
    w_fam = w19x(fam19x)
    band_w = [(ent_, st_, t_) for d_ in D19X for st_, t_, ent_ in b.disp_hits(d_, lo=0x6F2A0000, hi=0x6F300000) if t_.startswith("mov dword ptr [")]
    zero_w = [(ent_, st_) for ent_, st_, t_ in band_w if t_.endswith("], 0")]
    say("    三层帧指针 +0x190／+0x194／+0x198 的写站（胶合带 [0x6f2a0000,0x6f300000) disp 定界扫描，写形）：CGlueMgr 族体内＝%s；带内清零写＝%s" % (
        ["0x%08x∈FUN_%08x %s" % (st_, ent_, t_) for ent_, st_, t_ in band_w if ent_ in fam19x] or "无",
        "、".join("FUN_%08x×%d" % (e_, sum(1 for x in zero_w if x[0] == e_)) for e_ in sorted(set(x[0] for x in zero_w)))))
    A(w_fam == [(0x6F2C2D10, 0x6F2C2FC3, "mov dword ptr [esi + 0x194], edi"), (0x6F2C2D10, 0x6F2C309D, "mov dword ptr [esi + 0x198], edi")]
      and sorted(set(e_ for e_, _s in zero_w)) == [0x6F2A7320, 0x6F2A7660, 0x6F2A78C0]
      and [b.rtti(v_) for v_ in (0x6F9820F4, 0x6F9840D4, 0x6F97C3F8)] == [".?AVCBattleNetTeamPanel@@", ".?AVCCustomCampaignMenu@@", ".?AVCGlueMgr@@"]
      and b.rel_xfers(0x6F2A78C0) == [(0x6F2C0976, "call")] and b.entry_by_cc(0x6F2C0976) == 0x6F2C0920,
      "三层帧指针的写站（两通道：CGlueMgr 57 槽虚表方法体解码／胶合带 disp 字节扫描入口定界）＝建帧体两处 disp 形存站〔Background 段经 lea 的 0x6f2c2dba 另钉〕"
      "＋三个构造体的零初始化（CGlueMgr 构造 FUN_6f2a78c0〔唯一直呼 0x6f2c0976∈单例 getter FUN_6f2c0920〕；FUN_6f2a7320／FUN_6f2a7660 写入的虚表 RTTI＝"
      "CBattleNetTeamPanel／CCustomCampaignMenu，属他类同偏移域）；第二调用站 FUN_6f2e2790 体内零写 ⇒ 帧建成后无清零／改写写方（带界：胶合带内、disp 形指令）")

    # ---- E2 执行 ----
    say("")
    say("E2. 执行对拍：名表（真实构造／登记／查找）→媒体构造（真实 FUN_6f1a16d0）→序列请求（真实 FUN_6f186590）→首绘")
    r = Rig(dll)
    m = r.m

    def cstr(mm, va):
        out = b""
        while True:
            c = mm.r(va + len(out), 1)
            if c == b"\0":
                return out
            out += c

    def fnv(mm, ab):
        h = 0x811C9DC5
        for c in cstr(mm, mm.r32(ab)):
            h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
        return 1, h
    m.set_import(("Storm.dll", "#590"), fnv)                      # 串哈希：登记与查找同用此替身

    def strdup(mm, ab):
        s = cstr(mm, mm.r32(ab))[:mm.r32(ab + 8)]
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return 3, p
    m.set_import(("Storm.dll", "#507"), strdup)

    def tok(mm, ab):
        cpp, buf, n, dptr = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 0xC)
        d = set(cstr(mm, dptr))
        s = mm.r32(cpp)
        while mm.r(s, 1) != b"\0" and mm.r(s, 1)[0] in d:
            s += 1
        if mm.r(s, 1) == b"\0":
            mm.w(buf, b"\0")                    # 串尾：缓冲清空（调用体不看返回值，靠「空串查无」收循环）
            return 5, 0
        t = s
        while mm.r(t, 1) != b"\0" and mm.r(t, 1)[0] not in d:
            t += 1
        mm.w32(cpp, t)
        mm.w(buf, mm.r(s, t - s)[:n - 1] + b"\0")
        return 5, 1
    m.set_import(("Storm.dll", "#504"), tok)

    def strcmp(mm, ab):
        return 3, 0 if cstr(mm, mm.r32(ab)) == cstr(mm, mm.r32(ab + 4)) else 1
    m.set_import(("Storm.dll", "#509"), strcmp)
    qkey = [(d_, n_) for d_, n_, slot, _a in m.imports if slot == 0x6F94E42C][0]
    m.set_import(qkey, lambda mm, ab: (0, 0))                      # qsort：不排序
    m.add_func_hook(0x6F04F1C0, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_ECX)))   # 句柄登记：恒等
    table = m.call(0x6F18E390, ecx=0x6F95A550)[0]
    A(m.r32(table) == 0x6F964A54 and cstr(m, m.r32(table + 8)) == TOKEN_DELIMS and m.r32(table + 0x30) == 0xFFFFFFFF and m.r32(table + 0x10) == 0xC,
      "真实 FUN_6f18e390(0x6f95a550)：新建名表（虚表 0x6f964a54、分词集＝0x6f95a550 串；哈希表子对象 +0xc：桶掩码 [+0x30]=−1＝空、容量 [+0x10]=12）（读数 虚表=%s 分词集=%r 掩码=%s 容量=%s）" % (
          hex(m.r32(table)), cstr(m, m.r32(table + 8)), hex(m.r32(table + 0x30)), hex(m.r32(table + 0x10))))
    cur = m.alloc(4)
    out = m.alloc(4)

    def lookup(tab, s):
        sp = m.alloc(len(s) + 1)
        m.w(sp, s.encode("latin-1") + b"\0")
        m.w32(cur, sp)
        res = []
        for _ in range(4):
            eax, _ = m.call(0x6F18E410, edx=cur, args=(out,), ecx=tab)
            res.append((eax, m.r32(out) if eax else None))
            if not eax:
                break
        return res
    A(lookup(table, "Stand Alternate") == [(0, None)] and lookup(table, "Death") == [(0, None)], "空名表：FUN_6f18e410 对 \"Stand Alternate\"／\"Death\" 首词即返 0（查无）")
    for nm, i in (("Stand", 0), ("Birth", 1), ("Death", 2), ("AllyPing", 3)):
        sp = m.alloc(len(nm) + 1)
        m.w(sp, nm.encode() + b"\0")
        m.call(0x6F18E490, edx=sp, args=(i,), ecx=table)
    A(lookup(table, "Death Alternate") == [(1, 2), (0, None)] and lookup(table, "Stand Alternate") == [(1, 0), (0, None)]
      and lookup(table, "Morph Alternate") == [(0, None)],
      "按单位路登记四名后：\"Death Alternate\" ⇒ 首词 Death=2、次词 Alternate 查无；\"Stand Alternate\" ⇒ Stand=0；\"Morph Alternate\" ⇒ 查无")
    unit_table = table

    def build_media(seqs, tab):
        """seqs=[(名, 时长毫秒, 旗)]；真实媒体构造 FUN_6f1a16d0（模型序列 getter FUN_6f12f630 以桩供给语料）。"""
        media = m.alloc(0x58)
        modelx = m.alloc(0x100)
        state = {"seqs": [(m.alloc(len(nm) + 1), ms, fl) for nm, ms, fl in seqs]}
        for (sp, ms, fl), (nm, _a, _b) in zip(state["seqs"], seqs):
            m.w(sp, nm.encode("latin-1") + b"\0")

        def on_seq(mm, ab):
            idx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            if idx >= len(state["seqs"]):
                return 1, 0
            o = mm.r32(ab)
            sp, ms, fl = state["seqs"][idx]
            mm.w(o, b"\0" * 0x20)
            mm.w32(o + 4, sp, ms, 0, 0)
            mm.wf(o + 0x10, 1.0)                     # 权重（记录 +0x18；FUN_6f1a2f40 加权抽取用）
            mm.w32(o + 0x18, fl)
            return 1, 1
        if 0x6F12F630 not in m.func_hooks:
            m.add_func_hook(0x6F12F630, on_seq)
        else:
            m.func_hooks[0x6F12F630] = on_seq          # 换实现（钩子句柄不变）
        m.call(0x6F1A16D0, edx=0, args=(modelx, tab), ecx=media)
        cap_, cnt, ptr, gran = m.r32(media + 0x1C, 4)
        recs = []
        for i in range(cnt):
            rp = ptr + 0x1C * i
            ic, n_, ip, ig = m.r32(rp, 4)
            recs.append({"ids": m.r32(ip, n_) if ip and n_ else [], "flags": m.r32(rp + 0x10), "dur": m.rf(rp + 0x14)})
        return media, modelx, recs
    bg_names = [("Stand", 33333, 0), ("Stand Alternate", 33333, 0), ("Morph Alternate", 1933, 1)]
    corner_names = [("Death", 667, 1), ("Birth", 2000, 1), ("Stand", 0, 0)]
    media_bg_empty, _, recs = build_media(bg_names, m.call(0x6F18E390, ecx=0x6F95A550)[0])
    A(len(recs) == 3 and all(not x["ids"] for x in recs) and close(recs[0]["dur"], 33.333, 1e-5) and recs[2]["flags"] == 1,
      "真实媒体构造·空名表（帧路口径）×背景三名：3 条序列记录、id 数组全空；时长＝毫秒/1000（Stand=33.333）、旗原样（读数 %s）" % [(x["ids"], fmt(x["dur"]), x["flags"]) for x in recs])
    media_tl_empty, _, recs = build_media(corner_names, m.call(0x6F18E390, ecx=0x6F95A550)[0])
    A(len(recs) == 3 and all(not x["ids"] for x in recs) and close(recs[0]["dur"], 0.667, 1e-5),
      "真实媒体构造·空名表×角层三名（Death 667 非循环／Birth／Stand）：id 数组全空；Death 时长=0.667 秒")
    _, _, recs = build_media(corner_names, unit_table)
    A([x["ids"] for x in recs] == [[2], [1], [0]], "对照·单位路名表×角层三名：id 数组＝[[2],[1],[0]]（Death→2、Birth→1、Stand→0）")
    _, _, recs = build_media(bg_names, unit_table)
    A([x["ids"] for x in recs] == [[0], [0], []], "对照·单位路名表×背景三名：id 数组＝[[0],[0],[]]（无 Death）")
    # 序列请求
    rets = []
    for site in (0x6F1865A4, 0x6F1866B6, 0x6F186773, 0x6F186810):
        m.add_site_hook(site, (lambda s_: lambda mm: rets.append((s_, bits_f(mm.r32(mm.mu.reg_read(xr.UC_X86_REG_EBP) + 8)))))(site))

    def mk_sprite(media, slot16_ret=(2,)):
        S = m.alloc(0x400)
        vt = m.alloc(4 * 40)
        m.w(vt, m.r(VT_UBER, 4 * 40))
        m.w32(S, vt)
        modelx = m.alloc(0x100)
        m.w32(S + 0x20, modelx)
        m.w32(S + 0x30, media)
        m.w32(S + 0x2C, 0xFFFFFFFE)
        m.w32(S + 0x3C, 4)
        m.w32(S + 0x40, m.alloc(4 * 0x1C))
        log = {"slot8": [], "slot16": []}
        state = {"ret": list(slot16_ret)}

        def s8(mm, ab):
            ecx, edx = r.regs()
            log["slot8"].append(mm.r32(ab))
            return 1, 0

        def s16(mm, ab):
            log["slot16"].append(1)
            return 0, state["ret"].pop(0) if state["ret"] else 2
        m.w32(vt + 0x20, r.stub(s8))
        m.w32(vt + 0x40, r.stub(s16))
        return S, log
    S, log = mk_sprite(media_bg_empty)
    ids = m.alloc(8)
    m.w32(ids, 2, 4)

    def sq_read(spr):
        return "（读数 返回站=%s 栈深字节=[0x%02x,0x%02x,0x%02x] 序列字=0x%04x 槽8=%s 槽16=%s）" % (
            [hex(x[0]) for x in rets], m.r(spr + 0x34, 1)[0], m.r(spr + 0x35, 1)[0], m.r(spr + 0x36, 1)[0],
            m.r32(spr + 0x2C) & 0xFFFF, [hex(x) for x in log["slot8"]], len(log["slot16"]))
    del rets[:]
    m.call(0x6F186590, edx=ids, args=(1, 0), ecx=S)
    A([x[0] for x in rets] == [0x6F1866B6] and m.r32(S + 0x34) == 0 and (m.r32(S + 0x2C) & 0xFFFF) == 0xFFFE and not log["slot8"] and not log["slot16"],
      "序列请求（背景精灵·空 id 数组）：id {2} ⇒ 匹配 0 条 ⇒ 走 fldz 支返回 0.0、栈深回 0、序列字仍 0xfffe、槽 8／槽 16 零调用" + sq_read(S))
    m.w32(ids, 2, 4)
    del rets[:]
    m.call(0x6F186590, edx=ids, args=(2, 0), ecx=S)
    A([x[0] for x in rets] == [0x6F1866B6] and m.r32(S + 0x34) == 0 and not log["slot8"],
      "序列请求（背景精灵·[0x6fbe548c]≠0 支）：id {2,4} 个数 2 ⇒ 同样零匹配、返回 0.0、不改序列" + sq_read(S))
    S2, log2 = mk_sprite(media_tl_empty)
    m.w32(ids, 2, 4)
    del rets[:]
    m.call(0x6F186590, edx=ids, args=(1, 0), ecx=S2)
    A([x[0] for x in rets] == [0x6F1866B6] and m.r32(S2 + 0x34) == 0 and (m.r32(S2 + 0x2C) & 0xFFFF) == 0xFFFE and not log2["slot8"],
      "序列请求（角层精灵·空 id 数组）：id {2} ⇒ 零匹配、返回 0.0、不改序列" + sq_read(S2))
    media_tl_unit, _, _ = build_media(corner_names, unit_table)
    S3, log3 = mk_sprite(media_tl_unit)
    m.w32(ids, 2, 4)
    del rets[:]
    m.call(0x6F186590, edx=ids, args=(1, 0), ecx=S3)
    A(rets == [(0x6F186810, f32(0.667))] and m.r32(S3 + 0x34) == 1 and (m.r32(S3 + 0x2C) & 0xFFFF) == 0xFFFE
      and log3["slot16"] == [1] and log3["slot8"] == [],
      "正控（角层精灵·单位路名表，id=[2]）：id {2} 命中 Death ⇒ 返回该序列时长 0.667、栈深 1、序列字置 0xfffe（待初始化）、槽 16 返回 2 ⇒ 不调槽 8")
    S4, log4 = mk_sprite(media_tl_unit, slot16_ret=[0])
    del rets[:]
    m.call(0x6F186590, edx=ids, args=(1, 0), ecx=S4)
    A(rets == [(0x6F186810, f32(0.667))] and log4["slot8"] == [0xFFFFFFFF],
      "正控（槽 16 返回 0≠请求 id 2）⇒ 通知槽 8(−1)")
    # 首绘：装载器尾段的调用序列（FUN_6f186590 → FUN_6f184f00(精灵, 0, dt=0.0f, 0)），全链真实
    dr = arm_draw(r)
    m.w32(ids, 2, 4)
    m.call(0x6F186590, edx=ids, args=(1, 0), ecx=S)
    eax, new = run_draw(r, dr, S, 0.0, 0, via_trampoline=True)
    model_bg = m.r32(S + 0x20)
    A(eax == 1 and new["fa70"] == [(model_bg, 0, [0])] and new["f500"] == [] and new["f7e0"] == [] and len(new["f3b0"]) == 1
      and new["sub"] == [0.0] and new["ef70"] == [0] and len(new["f0a0"]) == 1
      and (m.r32(S + 0x2C) & 0xFFFF) == 0xFFFF and log["slot8"] == [0xFFFFFFFF] and m.r32(S + 0x34) == 0,
      "装载器尾段全链（帧路口径）：零匹配请求后 FUN_6f184f00(精灵, 0, 0.0f, 0)→槽 3 Draw(dt=0)→FUN_6f183a30 空栈支 ⇒ "
      "模型序列置 FUN_6f12fa70(模型, 0, 0)、序列字=0xffff、通知槽 8(−1)；内嵌子件链收 dt=0；步进 FUN_6f12ef70(模型, 0 ms)；模型世界矩阵写方 1 次；不调零步长门体（读数 eax=%s %s）" % (eax, {k: v for k, v in new.items() if v}))
    eax, new = run_draw(r, dr, S3, 0.0, 0, via_trampoline=True)
    model_tl = m.r32(S3 + 0x20)
    A(eax == 1 and new["fa70"] == [(model_tl, 0, [0])] and (m.r32(S3 + 0x2C) & 0xFFFF) == 0 and log3["slot8"] == [2]
      and m.r32(S3 + 0x34) == 1 and len(new["f0a0"]) == 1,
      "正控（单位路名表·命中支）首绘：FUN_6f183a30 取栈顶记录⇒FUN_6f1a2f40 选中 Death（序号 0）⇒ FUN_6f12fa70(模型, 0, 0)、序列字=0、通知槽 8(请求首 id 2)；栈深保持 1（读数 eax=%s %s）" % (eax, {k: v for k, v in new.items() if v}))
    say("    首绘读数：帧路口径 ⇒ 序列字 0xffff、槽 8(−1)；角层正控 ⇒ 序列字 0、槽 8(2)；两者 FUN_6f12fa70(模型, 序号 0, 旗 0)")
    pins(b, {
        0x6F18230D: "cmp word ptr [edi + 0x2c], -2", 0x6F182314: "call 0x6f183a30", 0x6F183A6B: "cmp byte ptr [esi + 0x34], bl",
        0x6F183A6E: "je 0x6f183aee", 0x6F183A91: "call 0x6f1a2f40", 0x6F183A9B: "mov word ptr [esi + 0x2c], ax",
        0x6F183AF3: "mov word ptr [esi + 0x2c], ax", 0x6F183AF9: "push -1", 0x6F183B1E: "cmp ax, -1", 0x6F183B3F: "call 0x6f12fa70",
        0x6F2E2796: "cmp dword ptr [0x6fb69028], 0x11", 0x6F2E279D: "je 0x6f2e284d", 0x6F2E27C7: "cmp dword ptr [0x6fb69028], 7",
        0x6F2E27CE: "setne al", 0x6F2E27D1: "push eax", 0x6F2E27D9: "call 0x6f2c2d10", 0x6F2E2833: "mov dword ptr [0x6fb69028], 0x11",
    }, "Draw 的序列初始化门 FUN_6f183a30／建帧体的第二调用站 FUN_6f2e2790（E-0233 事实⑤「ScoreScreen 退场族」）")
    A(len(b.rel_xfers(0x6F2E2790)) == 8 and b.rel_xfers(0x6F2C2D10) == [(0x6F2A7989, "call"), (0x6F2E27D9, "call")],
      "建帧体的第二调用站 FUN_6f2e2790（当前屏==0x11 则整段跳过；实参＝当前屏≠7）有 8 个直呼／尾跳站；FUN_6f2c2d10 的直呼恰两站（CGlueMgr 构造／本族）")
    fbuild = b.func(0x6F2C2D10)
    A([a for a, _n, t in fbuild if t == "call 0x6f186590"] == [0x6F2C2F3A, 0x6F2C302B, 0x6F2C3105]
      and [a for a, _n, t in fbuild if t == "call 0x6f184f00"] == [0x6F2C2F56]
      and not [t for _a, _n, t in b.func(0x6F2E2790) if t in ("call 0x6f186590", "call 0x6f184f00")],
      "建帧体 FUN_6f2c2d10 内的序列请求 FUN_6f186590 恰三站（Background 0x6f2c2f3a／TopLeft 0x6f2c302b／TopRight 0x6f2c3105）、首绘 FUN_6f184f00 恰一站（仅 Background），全在各段按需门内；第二调用站 FUN_6f2e2790 体内零序列请求、零首绘")

    # ---- E3 执行：建帧体的按需门 ----
    say("")
    say("E3. 执行对拍：建帧体 FUN_6f2c2d10 的按需门（真实体；三层帧指针非空 ⇒ 建段整体跳过，只走尾段显隐循环）")
    calls_e3 = []
    m.add_func_hook(F_SPRITE_CTOR, r.recorder(calls_e3, 3))                 # 建帧构造（三栈实参，ret 0xc）
    m.add_func_hook(0x6F186590, r.recorder(calls_e3, 2))
    m.add_func_hook(0x6F184F00, r.recorder(calls_e3, 3))
    m.add_func_hook(0x6F0BD750, r.recorder(calls_e3, 2))                    # 锚装（建段内；两栈实参）
    alloc_key = r.keys[r._thunk(0x6F120628)]
    alloc_old = m.import_impls.get(alloc_key)
    alloc_e3 = []
    m.set_import(alloc_key, r.recorder(alloc_e3, 5))                         # Storm!#401 分配（建段入口的第一个外呼）
    tail = []

    def tail_rec(slot):
        def fn(mm, ab):
            tail.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), slot))
            return 0, 0
        return fn
    glue = m.alloc(0x400)
    m.w32(glue, 0x6F97C3F8)
    frames = []
    for nm, off in (("Background", 0x190), ("TopLeft", 0x194), ("TopRight", 0x198)):
        f_ = m.alloc(0x400)
        vt = m.alloc(4 * 60 + 16)
        m.w(vt, m.r(VT_SPRITE, 4 * 60))                                      # CSpriteFrame 虚表副本，只换槽 52／53
        m.w32(f_, vt)
        m.w32(vt + 0xD0, r.stub(tail_rec(52)))
        m.w32(vt + 0xD4, r.stub(tail_rec(53)))
        frames.append((nm, f_))
        m.w32(glue + off, f_)
    ptrs0 = [f_ for _nm, f_ in frames]
    m.call(0x6F2C2D10, args=(1,), ecx=glue)
    shown, mid = list(tail), [m.r32(glue + o_) for o_ in (0x190, 0x194, 0x198)]
    del tail[:]
    m.call(0x6F2C2D10, args=(0,), ecx=glue)
    hidden = list(tail)
    m.import_impls[alloc_key] = alloc_old                                     # 还原引擎分配器替身
    A(not calls_e3 and not alloc_e3 and shown == [(f_, 53) for _nm, f_ in frames] and hidden == [(f_, 52) for _nm, f_ in frames]
      and mid == ptrs0 and [m.r32(glue + o_) for o_ in (0x190, 0x194, 0x198)] == ptrs0,
      "三层帧指针非空的调用（第二调用站口径）：零分配外呼、零建帧构造、零锚装、零序列请求、零首绘；实参 1 ⇒ 三层依 Background→TopLeft→TopRight 调槽 53（显示），"
      "实参 0 ⇒ 槽 52（隐藏），两槽均无栈实参；三指针两次调用前后不变 ⇒ 建段（含序列请求与首绘）只在指针为空的首次调用执行一次")

    # ================= F Q5 =================
    say("")
    say("F. Q5 角层光照半边：组记录旗值与有效态、绘制时刻雾态与雾因子、Unshaded 灯项")
    say("F1. 静态：GL 材质通道写站全集、灯模型写站、雾模式表")
    iat2 = b.iat_map()
    A(iat2.get(0x6F94E514) == ("OPENGL32.dll", "glMaterialfv") and iat2.get(0x6F94E520) == ("OPENGL32.dll", "glLightModelfv")
      and iat2.get(0x6F94E524) == ("OPENGL32.dll", "glFogi") and iat2.get(0x6F94E528) == ("OPENGL32.dll", "glFogfv")
      and iat2.get(0x6F94E55C) == ("OPENGL32.dll", "glFogf") and iat2.get(0x6F94E554) == ("OPENGL32.dll", "glEnable")
      and iat2.get(0x6F94E548) == ("OPENGL32.dll", "glDisable")
      and not [n for _d, n in iat2.values() if n in ("glMaterialf", "glMateriali", "glMaterialiv", "glLightModeli", "glLightModelf")],
      "OPENGL32 导入：glMaterialfv／glLightModelfv／glFogi／glFogfv／glFogf／glEnable／glDisable 在册；glMaterialf／glMateriali／glMaterialiv／glLightModeli／glLightModelf 未导入")
    mat_sites = b.find_all_text(b"\xff\x15" + struct.pack("<I", 0x6F94E514))
    lm_sites = b.find_all_text(b"\xff\x15" + struct.pack("<I", 0x6F94E520))
    A(mat_sites == [0x6F0EA400, 0x6F0EA485] and lm_sites == [0x6F0EA597], "glMaterialfv 的调用站恰 2（0x6f0ea400／0x6f0ea485）；glLightModelfv 恰 1（0x6f0ea597）（全 .text 字节扫描）")
    pins(b, {
        0x6F0EA3EC: "push eax", 0x6F0EA3ED: "push 0x1602", 0x6F0EA3F2: "push 0x408", 0x6F0EA400: "call dword ptr [0x6f94e514]",
        0x6F0EA471: "push eax", 0x6F0EA472: "push 0x1600", 0x6F0EA477: "push 0x408", 0x6F0EA485: "call dword ptr [0x6f94e514]",
        0x6F0EA58D: "lea eax, [esp + 0x40]", 0x6F0EA591: "push eax", 0x6F0EA592: "push 0xb53", 0x6F0EA597: "call dword ptr [0x6f94e520]",
        0x6F0EA911: "push 0xb60",
    }, "材质两通道（提交状态 1／2）与灯模型的 GL 发射站")
    A(struct.unpack("<4I", b.bytes(0x6FB66C60, 16)) == (0x2601, 0x800, 0x801, 7), "雾模式表 0x6fb66c60＝(0x2601, 0x0800, 0x0801, 7)：设备雾模式 0→GL_LINEAR、1→GL_EXP、2→GL_EXP2")
    pins(b, {
        0x6F0EAC37: "push dword ptr [eax*4 + 0x6fb66c60]", 0x6F0EAC3E: "push 0xb65", 0x6F0EAC43: "call dword ptr [0x6f94e524]",
        0x6F0EAC77: "push 0xb63", 0x6F0EAC7C: "call edi", 0x6F0EACA5: "push 0xb64", 0x6F0EACD3: "push 0xb62", 0x6F0EAD54: "push 0xb66",
        0x6F0EAD62: "call dword ptr [0x6f94e528]", 0x6F0E5176: "mov dword ptr [ecx + 0x384], eax", 0x6F0E5165: "mov dword ptr [ecx + 0x374], eax",
    }, "雾同步 FUN_6f0eac20 与设备槽 36 FUN_6f0e5140")
    say("  ⇒ GL 1.2 公开枚举（Khronos 注册表 gl.xml，与 E-0304 事实⑦ 同源）：0x1602＝GL_AMBIENT_AND_DIFFUSE、0x1600＝GL_EMISSION、0x1202＝GL_SPECULAR、0x1601＝GL_SHININESS、")
    say("     0x408＝GL_FRONT_AND_BACK、0xb53＝GL_LIGHT_MODEL_AMBIENT、0xb52＝GL_LIGHT_MODEL_TWO_SIDE、0x2601＝GL_LINEAR、0xb60..0xb66＝FOG／FOG_MODE／START／END／DENSITY／COLOR。")
    say("  ⇒ 材质只写 A&D 与 EMISSION 两通道；GL_SPECULAR／GL_SHININESS 全镜像零写站（glMaterialfv 两站的 pname 均非之，标量形未导入）⇒ 镜面项取 GL 初值 (0,0,0,1)／0；")
    say("     灯模型只写 GL_LIGHT_MODEL_AMBIENT；GL_LIGHT_MODEL_TWO_SIDE 零写站（glLightModeli 未导入、glLightModelfv 唯一站 pname=0xb53）⇒ 背面材质不参与。")

    # ---- F2 雾因子 ----
    say("")
    say("F2. 角层绘制时刻的雾态与线性雾因子（规范式：OpenGL 1.2.1 §3.10，GL_LINEAR：f=(end−c)/(end−start)，c 取眼空间深度，f 钳 [0,1]）")

    def fog_linear(start, end, c):
        return min(1.0, max(0.0, (end - c) / (end - start)))
    ZS = (497.9, 498.0, 498.6)
    fog_tab = {}
    for nm, st_, en_ in (("DefaultZFog", 20000.0, 50000.0), ("MenuZFog", 0.0, 7000.0)):
        fog_tab[nm] = [fog_linear(st_, en_, z) for z in ZS]
        say("    %-12s 起 %g 终 %g：%s" % (nm, st_, en_, "、".join("z=%g⇒f=%.4f" % (z, v) for z, v in zip(ZS, fog_tab[nm]))))
    A(fog_tab["DefaultZFog"] == [1.0, 1.0, 1.0] and all(0.9287 < v < 0.9290 for v in fog_tab["MenuZFog"]),
      "角层 z∈(497.9,498.6)：DefaultZFog（C3 读数＝角层三站全程的设备雾态）下 f=(50000−z)/30000≈1.65→钳 1.0（无雾混合）；"
      "对照 MenuZFog 下 f≈0.9288（角层并不在该雾态下被画）")

    # ---- F3 语料 ----
    say("")
    say("F3. 角层语料：SEQS[0]、逐层 filter／shading→组记录旗值→有效态、几何集绑定、LITE、z 域（旗式＝E-0303 第 70 轮事实 F：")
    say("    (filter==2→|8)｜(filter∈3..6→|2|8)｜(shading&0x10→|0x10)｜(shading&0x20→|2)｜(shading&0x40→|4)｜(shading&0x80→|8)；有效态＝0x7f∧¬旗）")
    zlo, zhi = None, None
    corner_flags = set()
    if install:
        K = _load("probe_e0302_keyrange_corpus")
        loaded = {}
        for name, inner in K.MODELS:
            arch, data = K.load(install, inner)
            loaded[name] = (arch, data, inner)
        A(all(v[1] is not None for v in loaded.values()), "菜单 8 模型按覆盖序 %s 全部命中" % "→".join(K.CHAIN))
        for name, (arch, data, inner) in loaded.items():
            say("    %-24s %s!%s  %dB sha256=%s" % (name, arch, inner, len(data), hashlib.sha256(data).hexdigest()))
        seqs, layers, geos, tags = {}, {}, {}, {}
        for name, (arch, data, inner) in loaded.items():
            tags[name] = []
            for t, payload in K.chunks(data):
                tags[name].append(t)
                if t == "SEQS":
                    seqs[name] = K.parse_seqs(payload)
                elif t == "MTLS":
                    layers[name] = K.parse_layers(payload)
                elif t == "GEOS":
                    geos[name] = K.parse_geosets_bind(payload)
        for name in ("MainMenu3d", "MainMenu3D_exp"):
            s0 = seqs[name][0]
            say("    %-24s SEQS=%d  SEQS[0]=%s [%d,%d) nonLooping=%d  LITE=%s  层数=%d  Unshaded 层数=%d" % (
                name, len(seqs[name]), s0["name"], s0["start"], s0["end"], s0["non_loop"], "LITE" in tags[name], len(layers[name]),
                sum(1 for l in layers[name] if l["shading"] & 1)))
        A(seqs["MainMenu3d"][0]["name"] == "Stand" and seqs["MainMenu3d"][0]["non_loop"] == 0
          and seqs["MainMenu3D_exp"][0]["name"] == "Stand" and (seqs["MainMenu3D_exp"][0]["start"], seqs["MainMenu3D_exp"][0]["end"], seqs["MainMenu3D_exp"][0]["non_loop"]) == (0, 33333, 0),
          "背景两档 SEQS[0]＝Stand 循环（基档 [0,16667)、_exp [0,33333)）——E-0302 语料锚同值")
        for name in ("TopLeftPanel", "TopRightPanel", "TopLeftPanel-Expansion", "TopRightPanel-Expansion"):
            s0 = seqs[name][0]
            say("    %-24s SEQS=%d  SEQS[0]=%s [%d,%d) nonLooping=%d  LITE=%s  层数=%d  Unshaded 层数=%d  几何集=%d" % (
                name, len(seqs[name]), s0["name"], s0["start"], s0["end"], s0["non_loop"], "LITE" in tags[name], len(layers[name]),
                sum(1 for l in layers[name] if l["shading"] & 1), len(geos[name])))
        A(all(seqs[n][0]["name"] == "Death" and (seqs[n][0]["start"], seqs[n][0]["end"], seqs[n][0]["non_loop"]) == (0, 667, 1) for n in K.CORNER + ("TopLeftPanel", "TopRightPanel")),
          "角层四档 SEQS[0]＝Death [0,667) nonLooping=1（零匹配下恒选的序列；667 ms 后钳尾保持＝E-0302 事实④）——E-0302 语料锚同值")
        for name in K.CORNER:
            L, G = layers[name], geos[name]
            zs = [g["aabb"][2] for g in G if g["aabb"]]
            zlo = min(zs)[0] if zlo is None else min(zlo, min(zs)[0])
            zhi = max(zs)[1] if zhi is None else max(zhi, max(zs)[1])
            say("    %s（%d 层；格式＝层号 filter shading → 旗 → 有效态｜alpha｜绑定几何集｜纹理号）" % (name, len(L)))
            for li, lay in enumerate(L):
                gss = [gi for gi, g in enumerate(G) if li in g["mats"]]
                fl = flag_of(lay["filter"], lay["shading"])
                corner_flags.add(fl)
                say("      L[%2d] f=%d s=0x%x → 0x%02x → %s｜α=%g｜gs=%s｜tex=%d" % (
                    li, lay["filter"], lay["shading"], fl, state_str(fl), lay["alpha"], ",".join(str(x) for x in gss) or "—", lay["tex"]))
            A(all((l["shading"] & 1) and l["f24"] == 0xFFFFFFFF and not (l["shading"] & 2) for l in L),
              "%s：%d 层全 Unshaded（shading bit0）、无 SphereEnvMap、无层全局序列 ⇒ 趟记录模式码 +0x20=1／+0x24=10 全层（E-0303 语料同值）" % (name, len(L)))
            A(all(0.0 < l["alpha"] <= 1.0 and l["kmta"] is None for l in L), "%s：层静态 alpha 域=%s、零 KMTA 键轨" % (name, sorted(set("%g" % l["alpha"] for l in L))))
        A(not any("LITE" in tags[n] for n in K.CORNER + ("TopLeftPanel", "TopRightPanel")) and any("LITE" in tags[n] for n in ("MainMenu3d", "MainMenu3D_exp")),
          "LITE 块：角层四档全无；背景含（菜单相 5 盏使能点灯的来源，E-0304 事实⑲／运行期 <6>–<10>）")
        say("    角层顶点 z 域（四档几何集 AABB 并集）：[%g, %g]" % (zlo, zhi))
        say("    角层组记录旗值全集：{%s}" % "、".join("0x%02x" % f for f in sorted(corner_flags)))
        A(zlo is not None and zlo > 0.0 and zhi < 20000.0, "角层 z 全域落在 (0, 20000) 内 ⇒ DefaultZFog 线性因子在全域上钳 1.0")
    else:
        say("    （未给 --install：语料段跳过）")

    # ================= G 相容性 =================
    say("")
    say("G. 与运行期样本的相容性（E-0304 事实㉘：evidence/experiments/e0304-rt-menu-lights-fog.md，40 样本 1 s 节拍）")
    MENU_FOG = (0, 0.0, 7000.0, 1.0, "0xffb2b2cc")
    DEF_FOG = (0, 20000.0, 50000.0, 0.0, "0x0")
    rtp = HERE.parent / "experiments" / "e0304-rt-menu-lights-fog.md"
    rt = []
    tot = None
    if rtp.exists():
        for ln in rtp.read_text(encoding="utf-8").split("\n"):
            m_ = re.match(r"fmt=(\d) 记录=0x([0-9a-f]+)\s+施加=0x([0-9a-f]+)\s+雾=\((\d+), ([\d.]+), ([\d.]+), ([\d.]+), (0x[0-9a-f]+)\) n=(\d+)", ln)
            if m_:
                rt.append((int(m_.group(1)), int(m_.group(2), 16), int(m_.group(3), 16),
                           (int(m_.group(4)), float(m_.group(5)), float(m_.group(6)), float(m_.group(7)), m_.group(8)), int(m_.group(9))))
            t_ = re.match(r"合计：格式 2 样本 (\d+)、格式 3 样本 (\d+)", ln)
            if t_:
                tot = (int(t_.group(1)), int(t_.group(2)))
        say("    归并行 %d 条：%s" % (len(rt), "；".join("fmt=%d 记录=0x%x 施加=0x%x 雾=%s n=%d" % r_ for r_ in rt)))
    n2 = sum(r_[4] for r_ in rt if r_[0] == 2)
    n3 = sum(r_[4] for r_ in rt if r_[0] == 3)
    pure_menu = sum(r_[4] for r_ in rt if r_[3] == MENU_FOG)
    pure_def = sum(r_[4] for r_ in rt if r_[3] == DEF_FOG)
    torn = [r_ for r_ in rt if r_[3] != MENU_FOG and r_[3] != DEF_FOG]
    A(rt and tot == (n2, n3) == (22, 18) and pure_menu == 25 and pure_def == 12 and sum(r_[4] for r_ in torn) == 3,
      "样本账：格式 2＝%d、格式 3＝%d（与记录「合计」行同值）；雾态纯 MenuZFog %d、纯 DefaultZFog %d、跨帧撕裂混合 %d（%s）" % (
          n2, n3, pure_menu, pure_def, sum(r_[4] for r_ in torn), "；".join("雾=%s n=%d" % (r_[3], r_[4]) for r_ in torn)))
    corner_cls = sum(r_[4] for r_ in rt if r_[0] == 2 and r_[3] == DEF_FOG)
    bg_cls = sum(r_[4] for r_ in rt if r_[0] == 2 and r_[3] == MENU_FOG)
    p95 = 1.0 - 0.05 ** (1.0 / n2)
    A(bg_cls == 22 and corner_cls == 0,
      "格式 2（模型批）22 样本全在 MenuZFog（背景模型批窗口）；静态预期的角层类「格式 2 ∧ DefaultZFog」0 个 ⇒ 与 C 节子链序**相容（带条件）**："
      "角层模型批窗口（角层冲刷起至 UI 顶点格式切换止）占「格式 2 样本」的时间比须 < %.1f%%，否则 22 中 0 命中的概率 < 5%%（(1−p)^22）" % (p95 * 100))
    A(pure_def == 12 and all(r_[0] == 3 for r_ in rt if r_[3] == DEF_FOG) and {r_[1] for r_ in rt if r_[3] == DEF_FOG} == {0x1F},
      "格式 3（UI）∧ 纯 DefaultZFog %d 样本的记录值全为 0x1f（UI 象限整值）＝三层之后的屏帧子树象限（角层槽 13 之后的设备雾态仍为 DefaultZFog——角层不施雾，与 C3 读数一致）" % pure_def)
    A({r_[1] for r_ in rt if r_[0] == 2} == {0x0, 0x10},
      "格式 2（模型批）22 样本的记录值 ∈ {0x0, 0x10}＝背景模型层的旗值域（E-0303 语料：加色／透明层另有 0xA 族，本批未采到）；角层旗值全集 {0x00, 0x08, 0x0c} 与之可区分")
    say("    可检验预期：高频采样应出现「格式 2 ∧ 纯 DefaultZFog」类且其记录值 ∈ 角层旗值全集 {0x00, 0x08, 0x0c}；UI 类（格式 3 ∧ DefaultZFog，记录 0x1f）在角层之后。")

    # ================= H 汇总 =================
    say("")
    say("H. 汇总")
    pins(b, {
        0x6F099460: "subss xmm0, dword ptr [0x6fbb9e18]", 0x6F18253D: "call 0x6f12f0a0",
        0x6F1911C4: "call 0x6f0e3370", 0x6F191207: "call 0x6f0e3390",
        0x6F0A36E3: "call 0x6f0a2780", 0x6F186628: "call 0x6f1837e0",
        0x6F186713: "movss xmm0, dword ptr [eax + ecx*4 + 0x14]", 0x6F186719: "movss dword ptr [ebp + 8], xmm0",
    }, "增补六正文所引、未列入各节 pins 的站（槽 9 倒计时递减／Draw 内模型世界矩阵写方调用／CFog 施加两站／槽 11 投影装配调用／序列请求推栈与取时长）")
    A(OK[1] == 0, "全部断言通过：%d 条（FAIL %d）" % (OK[0] + OK[1], OK[1]))
    text = "\n".join(OUT) + "\n"
    if "--summary" in opts:
        outp = Path(argv[argv.index("--summary") + 1])
        outp.parent.mkdir(parents=True, exist_ok=True)
        outp.write_bytes(text.encode("utf-8"))
        print("摘要已落盘 %s（%d 行 sha256=%s）" % (outp, len(OUT), hashlib.sha256(text.encode("utf-8")).hexdigest()))
    return 0 if OK[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
