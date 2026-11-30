# e0303_devstate_cull_ev_extract.py -- 菜单台账第 70 轮取证摘要生成器（v1，2026-11-30 M3 窗·纯取证零码）
#   零桥（capstone 直读盘面 Game.dll＋unicorn 执行真实字节），零 REA job、零 War3.exe。
#   六问：Q1 装载器 FUN_6f2c2d10 尾段「Color 偏好三通道」施加链（实为 UI\MiscData.txt [MenuZFog] 装载；CFog 挂 Background 帧，
#        该帧 CSpriteFrame 三元组＝施加→提交绘制→还原）；
#        Q2 CULL 正面绕序（glFrontFace/glCullFace 双通道负结论＋引擎矩阵上传的 NDC 绕序符号＋语料逐几何集朝向）；
#        Q3 GL_DEPTH_TEST 使能切换站全集；Q4 基态位 6（0x40）读点与语义；
#        Q5 三层精灵帧显隐调用方全集与「屏×显隐」；Q6 槽带条目 +0x04 旗式执行对拍。
#   语料朝向段（可选 --install）复用在库工具：probe_e0302_keyrange_corpus（MPQ 读取／分节）、
#   probe_e0302_corner_death_pose（引擎规则 FK＝ENG-P：xyzw 四元、枢轴差、T(−P) 蒙皮）、probe_e0302_camera_emu（CAMS 线格式）。
#   v1.1（2026-11-30 M4 窗开工勘误）：透视构造实参 aspect 由 600/800（E-0295 事实⑥旧注「高/宽」）改为 800/600
#        （E-0295 增补注记五·事实⑮「宽/高」）；绕序符号与 aspect 无关（两值同号断言在案），受影响的只有 I 节「在屏顶点数」与 D 节面积数值。
# 用法：python -I e0303_devstate_cull_ev_extract.py <Game.dll> [--install <安装根目录>] [--fdf <OptionsMenu.fdf> --templates <StandardTemplates.fdf>] [--summary]
import hashlib
import importlib.util
import math
import os
import re
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
REGS = {0: "eax", 1: "ecx", 2: "edx", 3: "ebx", 6: "esi", 7: "edi"}


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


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

    def find_all_image(self, pattern):
        hits = []
        for name, sva, vsize, raw, rsize in self.secs:
            blob = self.data[raw:raw + rsize]
            o = 0
            while True:
                i = blob.find(pattern, o)
                if i < 0:
                    break
                hits.append((sva + i, name))
                o = i + 1
        return sorted(hits)

    def rel_xfers(self, target):
        sva, blob = self.text_blob()
        out = []
        for j in range(len(blob) - 5):
            if blob[j] in (0xE8, 0xE9):
                if sva + j + 5 + struct.unpack_from("<i", blob, j + 1)[0] == target:
                    out.append((sva + j, "call" if blob[j] == 0xE8 else "jmp"))
        return out

    def ptrs(self, target):
        return self.find_all_image(struct.pack("<I", target))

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

    def disp_hits(self, disp, lo=None, hi=None):
        """全 .text 内 disp32 字节命中 → 多起点试探反汇编，定界出真实以该 disp 为位移的指令。"""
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
                cand = []
                entry = self.entry_by_cc(va)
                starts = set()
                if entry:
                    o0 = self.off(entry)
                    starts = {i.address for i in self.md.disasm(self.data[o0:self.off(va) + 8], entry)}
                for nb in (1, 2, 3):
                    st = va - nb
                    ins = list(self.md.disasm(self.data[self.off(st):self.off(st) + 16], st))
                    if ins:
                        t = "%s %s" % (ins[0].mnemonic, ins[0].op_str)
                        # 位移须作为完整操作数片段出现（`0x388` 不得命中 `0x38886`），且站点是真指令起点（两路判据取或）
                        if re.search("0x%x(?![0-9a-f])" % disp, ins[0].op_str) and (st in starts or self.aligned(st)):
                            cand.append((st, t))
                if not cand:
                    # 非代码区或对齐投票不足时的保守回退：同时要求 disp32 是指令末 4 字节（指令总长＝前缀＋4）
                    for nb in (2, 3, 1):
                        st = va - nb
                        ins = list(self.md.disasm(self.data[self.off(st):self.off(st) + 16], st))
                        if ins and ins[0].size == nb + 4 and re.search("0x%x(?![0-9a-f])" % disp, ins[0].op_str):
                            cand.append((st, "%s %s" % (ins[0].mnemonic, ins[0].op_str)))
                for st, t in cand:
                    res.append((st, t))
        return sorted(set(res))

    def entry_by_cc(self, va, maxback=0x8000):
        """回扫 int3 填充取所在函数入口 VA（MSVC 函数间 CC 填充）；越出 .text 返回 0。"""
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
        """指令起点投票：自 st−k（k=1..back）线性反汇编，有多少条链恰在 st 落一条指令的起点。
        真起点通常 ≥ need 票（x86 自同步）；落在真指令内部的假起点几乎 0 票。"""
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

    def func(self, va, maxbytes=0x2000):
        """线性反汇编到 ret 后紧跟 CC 填充／SEH 序言，或遇 int3 填充。"""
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

    def fstart(self, site, maxback=0x6000):
        """函数入口：先试 SEH 序言回溯（线性反汇编恰落在 site 校验），失败则回扫 int3 填充后的首字节。"""
        so = self.off(site)
        lo = max(0, so - maxback)
        i = self.data.rfind(b"\x55\x8b\xec", lo, so)
        while i >= lo:
            start = site - (so - i)
            for a, n, _t in self.func(start, site - start + 64):
                if a <= site < a + n:
                    return start
            i = self.data.rfind(b"\x55\x8b\xec", lo, i)
        i = so - 1
        while i > so - maxback and self.data[i] != 0xCC:
            i -= 1
        i += 1
        for name, sva, vsize, raw, rsize in self.secs:
            if raw <= i < raw + rsize:
                return sva + (i - raw)
        return 0

    def func_bytes(self, va):
        o = self.off(va)
        code = self.data[o:o + 0x4000]
        n = 0
        for i in self.md.disasm(code, va):
            if i.mnemonic == "int3":
                break
            n = i.address - va + i.size
            if i.mnemonic.startswith("ret"):
                nxt = code[n:n + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        return code[:n]


def parse_geos_full(K, payload):
    """GEOS 全量读体（线格式同 probe_e0302_keyrange_corpus.parse_geosets_bind；PCNT＝索引数）。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = K.u32(payload, pos)
        end = pos + size
        p = pos + 4
        g = {"verts": None, "norms": None, "pvtx": (), "ptyp": (), "pcnt": (), "mat": None}
        while p + 8 <= end:
            t = K.tag(K.u32(payload, p))
            cnt = K.u32(payload, p + 4)
            if t not in K.GEOS_TAGS:
                break
            p += 8
            if t == "VRTX":
                g["verts"] = K.f32s(payload, p, 3 * cnt)
                p += 12 * cnt
            elif t == "NRMS":
                g["norms"] = K.f32s(payload, p, 3 * cnt)
                p += 12 * cnt
            elif t == "PTYP":
                g["ptyp"] = struct.unpack_from("<%dI" % cnt, payload, p)
                p += 4 * cnt
            elif t == "PCNT":
                g["pcnt"] = struct.unpack_from("<%dI" % cnt, payload, p)
                p += 4 * cnt
            elif t == "PVTX":
                g["pvtx"] = struct.unpack_from("<%dH" % cnt, payload, p)
                p += 2 * cnt
            elif t == "GNDX":
                p += cnt
            elif t in ("MTGC", "MATS"):
                p += 4 * cnt
            elif t == "UVAS":
                for _ in range(cnt):
                    p += 8
                    p += 8 * K.u32(payload, p - 4)
        g["mat"] = K.u32(payload, p)
        out.append(g)
        pos = end
    return out


def miscdata_sections(data):
    """INI 形数据档：{节名: {键: [int 或原串]}}（同 e0304_model_light_chain_extract.miscdata_sections）。"""
    out = {}
    cur = None
    for line in data.decode("utf-8", "replace").splitlines():
        line = line.strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            cur = line[1:-1]
            out.setdefault(cur, {})
            continue
        if cur is None or "=" not in line:
            continue
        key, val = line.split("=", 1)
        parts = [x.strip() for x in val.split(",")]
        try:
            out[cur][key.strip()] = [int(x) for x in parts]
        except ValueError:
            out[cur][key.strip()] = parts
    return out


def fdf_frames(text):
    """FDF 帧骨架：去 // 注释后逐行跟踪花括号深度；每帧记录类型／名／继承模板／属性行（含 Frame 行自身）。"""
    frames, stack, depth = [], [], 0
    for raw in text.splitlines():
        line = raw.split("//", 1)[0]
        s_ = line.strip()
        if not s_:
            continue
        if s_.upper().startswith("FRAME"):
            q = [t.strip() for t in s_.split('"')[1::2]]
            fr = {"type": q[0] if len(q) >= 2 else None, "name": q[1] if len(q) >= 2 else None,
                  "inherits": q[2] if ("INHERITS" in s_.upper() and len(q) >= 3) else None, "attrs": []}
            frames.append(fr)
            stack.append((fr, depth))
        if stack:
            stack[-1][0]["attrs"].append(s_)
        for ch in s_:
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
                if stack and stack[-1][1] == depth:
                    stack.pop()
    return frames


def attr_num(attr):
    try:
        return float(attr.split(None, 1)[1].replace(",", "").strip())
    except (IndexError, ValueError):
        return -1.0


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    opts = sys.argv[1:]
    summary_mode = "--summary" in opts

    def opt(name):
        if name in opts:
            i = opts.index(name)
            if i + 1 < len(opts):
                return opts[i + 1]
        return None

    install = opt("--install")
    fdf_path = opt("--fdf")
    tpl_path = opt("--templates")
    b = Bin(args[0])
    asserts = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))

    L = ["# 菜单第 70 轮取证摘要：设备态与装载器沿留（E-0303 增补／E-0304 增补／E-0233 增补；零桥 v1）", ""]
    L.append("A. 目标身份")
    L.append("  Game.dll sha256 = %s" % b.sha256)
    A(b.sha256 == GAME_SHA, "Game.dll sha256 逐位符")
    A(b.base == 0x6F000000, "ImageBase=0x6f000000")
    iat = b.iat_map()

    # ================= Q1 =================
    L.append("")
    L.append("B. Q1 装载器 FUN_6f2c2d10 尾段＝UI\\MiscData.txt [MenuZFog] 装载（非注册表偏好）")
    for va, want in ((0x6F97E580, "MenuZFog"), (0x6F951BC4, "Style"), (0x6F951BEC, "Color"), (0x6F951BE4, "Density"),
                     (0x6F951BD8, "Start"), (0x6F951BE0, "End"), (0x6F964B34, "HFOG"), (0x6F951BCC, "DefaultZFog")):
        got = b.cstr(va)
        A(got == want, "串 0x%08x = %s" % (va, want))
    color_strs = [va for va, _sec in b.find_all_image(b"\x00Color\x00")]
    A(color_strs == [0x6F951BEB], "全镜像以 NUL 包界的独立串 \"Color\" 唯一＝0x6f951bec（MiscData 键），无第二个 \"Color\" 串")
    ld = b.ins_map(0x6F2C2D10, 0x450)
    pins = {
        0x6F2C2D4D: "lea ebx, [esi + 0x190]", 0x6F2C2DBA: "mov dword ptr [ebx], edi",  # Background 帧＝glue+0x190
        0x6F2C2D94: "mov dword ptr [ebp - 0x218], eax",  # FUN_6f0a2c20 返回帧存 [ebp-0x218]
        0x6F2C2E25: "mov esi, dword ptr [0x6fb592f0]", 0x6F2C2E2B: "call 0x6f191320",  # 建 CFog；esi＝版本下标
        0x6F2C2E31: "mov edx, 0x6f951bc4", 0x6F2C2E36: "mov ecx, 0x6f97e580", 0x6F2C2E3D: "call 0x6f02a380",
        0x6F2C2E43: "mov edx, 1", 0x6F2C2E4A: "call 0x6f18ed90",      # Style(int) → 态 1
        0x6F2C2E50: "push 0x6f951bec", 0x6F2C2E55: "mov edx, 0x6f97e580", 0x6F2C2E60: "call 0x6f02a260",
        0x6F2C2E6B: "xor edx, edx", 0x6F2C2E70: "call 0x6f18ebc0",    # Color(4 int) → 态 0
        0x6F2C2E76: "mov edx, 0x6f951be4", 0x6F2C2E80: "call 0x6f02a2f0", 0x6F2C2E86: "mov edx, 2", 0x6F2C2E90: "call 0x6f18ed50",
        0x6F2C2E96: "mov edx, 0x6f951bd8", 0x6F2C2EA0: "call 0x6f02a2f0", 0x6F2C2EA6: "mov edx, 3", 0x6F2C2EB0: "call 0x6f18ed50",
        0x6F2C2EB6: "mov edx, 0x6f951be0", 0x6F2C2EC0: "call 0x6f02a2f0", 0x6F2C2EC9: "mov edx, 4", 0x6F2C2ED0: "call 0x6f18ed50",
        0x6F2C2ED5: "mov esi, dword ptr [ebp - 0x218]", 0x6F2C2EDD: "push 0", 0x6F2C2EDF: "push edi", 0x6F2C2EE0: "call 0x6f0a25b0",
    }
    miss = [a for a, t in pins.items() if ld.get(a) != t]
    A(not miss, "装载器尾段逐指令断言 %d 条全中%s" % (len(pins), "" if not miss else "；不符=" + " ".join("0x%08x:%r≠%r" % (a, ld.get(a), pins[a]) for a in miss)))
    L.append("  读原语实参（asm）：FUN_6f02a380(节=\"MenuZFog\", 键=\"Style\", 下标=[0x6fb592f0])→态1；FUN_6f02a260(\"MenuZFog\",\"Color\",下标)→态0；")
    L.append("    FUN_6f02a2f0(\"MenuZFog\",\"Density\")→态2；…\"Start\"→态3；…\"End\"→态4；对象＝FUN_6f191320 新建的 CFog（标签 \"HFOG\"）；")
    L.append("    随后 FUN_6f0a25b0(帧, CFog, 键=0) 把它挂到 Background 层帧（glue+0x190）的环境效果链。")
    for fn, tag in ((0x6F18ED90, 5), (0x6F18EBC0, 1), (0x6F18ED50, 6)):
        ins = b.ins_map(fn, 0x14)
        A(any(t == "push %d" % tag for t in ins.values()), "设态体 0x%08x：体内 push %d＝值类型标签（态号在 EDX，由调用方给）" % (fn, tag))
        A(any(t.startswith("jmp ") or t.startswith("call 0x6f18e") for t in ins.values()), "设态体 0x%08x 转调通用设态核" % fn)
    L.append("  设态体：FUN_6f18ed50＝类型标签 6（float）／FUN_6f18ed90＝标签 5（int）／FUN_6f18ebc0＝标签 1（int 指针）——")
    L.append("    E-0304 未决⑬「态 kind6」无对应事实：装载器尾段设态的态号只有 Style→1、Color→0、Density→2、Start→3、End→4（同 E-0304 事实㉗）；")
    L.append("    数字 6 仅是 float 设态体 FUN_6f18ed50 体内的值类型标签，态号由调用方经 EDX 给。")
    A(b.word(0x6F964ADC + 0xC) == 0x6F1911A0 and b.word(0x6F964ADC + 0x10) == 0x6F191560, "CFog vftable 0x6f964adc 槽3＝FUN_6f1911a0（施加）槽4＝FUN_6f191560（还原）")
    A(b.ins_map(0x6F191300, 8).get(0x6F191300) == "mov eax, dword ptr [ecx]" and b.ins_map(0x6F191300, 8).get(0x6F191302) == "jmp dword ptr [eax + 0xc]",
      "施加转跳体 FUN_6f191300＝jmp [vt+0xc]（槽3）")
    A(b.ins_map(0x6F1914D0, 8).get(0x6F1914D0) == "mov eax, dword ptr [ecx]" and b.ins_map(0x6F1914D0, 8).get(0x6F1914D2) == "jmp dword ptr [eax + 0x10]",
      "还原转跳体 FUN_6f1914d0＝jmp [vt+0x10]（槽4）")
    A([s for s, _k in b.rel_xfers(0x6F191300)] == [0x6F0A1422, 0x6F0A1462] and [s for s, _k in b.rel_xfers(0x6F1914D0)] == [0x6F0A2822, 0x6F0A2862, 0x6F35FA26],
      "转跳体调用站：施加＝FUN_6f0a1400@0x6f0a1422／FUN_6f0a1440@0x6f0a1462；还原＝FUN_6f0a2800@0x6f0a2822／FUN_6f0a2840@0x6f0a2862／0x6f35fa26")
    ap = b.ins_map(0x6F1911A0, 0x80)
    A(ap.get(0x6F1911C4) == "call 0x6f0e3370" and ap.get(0x6F191207) == "call 0x6f0e3390", "CFog 施加＝先存现场（FUN_6f0e3370→FUN_6f0e50f0 读设备雾五字段入 +0xc0..+0xd0）再 FUN_6f0e3390 施加")
    A(ap.get(0x6F1911D4) == "mov ecx, 3" and ap.get(0x6F1911DC) == "cdq " and ap.get(0x6F1911DD) == "idiv ecx", "CFog 施加的模式＝态1 mod 3")
    rs = b.ins_map(0x6F191560, 0x50)
    A(rs.get(0x6F19159D) == "call 0x6f0e3390", "CFog 还原＝FUN_6f0e3390(存现场五字段)")
    A([s for s, _k in b.rel_xfers(0x6F0E3390)] == [0x6F028254, 0x6F191207, 0x6F19159D], "雾设置包装 FUN_6f0e3390 直呼站恰三＝设备初始化 0x6f028254／CFog 施加／CFog 还原")
    A([s for s, _k in b.rel_xfers(0x6F0E3370)] == [0x6F1911C4] and [s for s, _k in b.rel_xfers(0x6F0E50F0)] == [0x6F0E3384], "雾读取链 FUN_6f0e3370←仅 CFog 施加；FUN_6f0e50f0←仅 FUN_6f0e3370")
    L.append("  设备侧：期望雾块 ctx+0x374..+0x384 的唯一写口＝设备槽 36（FUN_6f0e5140），全 .text 经槽 36 的站点唯一＝FUN_6f0e3390@0x6f0e33ca；")
    L.append("    FUN_6f0e3390 直呼恰三＝设备初始化（[DefaultZFog]）／CFog 施加／CFog 还原 ⇒ 胶合相的雾态只可能取 [MenuZFog] 第 N 组或 [DefaultZFog]。")
    A([s for s, _t in b.disp_hits(0x6FBC5420) if 0x6F0E3390 <= s <= 0x6F0E33D2] == [0x6F0E33A6], "FUN_6f0e3390 体内取设备单例 0x6fbc5420 的站唯一 0x6f0e33a6")
    # 走查体与门
    w1 = b.ins_map(0x6F0A1400, 0x40)
    A(w1.get(0x6F0A1404) == "mov esi, dword ptr [ecx + 0x14c]" and w1.get(0x6F0A1419) == "and eax, ebx" and w1.get(0x6F0A141B) == "cmp eax, edi",
      "施加走查体 FUN_6f0a1400：自 [帧+0x14c] 起沿 +4 走链，键满足 (键∧mask)==value 才调转跳体")
    # 帧类虚表（RTTI 定名：[虚表−4]＝完整对象定位符，+0xc＝类型描述符，+8＝类名串）
    def rtti_name(vt):
        return b.cstr(b.word(b.word(vt - 4) + 12) + 8)

    vt = struct.unpack("<57I", b.bytes(0x6F95A760, 228))
    A(rtti_name(0x6F95A760) == ".?AVCFrame@@" and vt[9] == 0x6F099210 and vt[11] == 0x6F0A2300 and vt[12] == 0x6F09BAC0 and vt[13] == 0x6F0A2270,
      "CFrame 基类虚表 0x6f95a760（RTTI .?AVCFrame@@）：槽9＝FUN_6f099210 槽11＝FUN_6f0a2300（施加）槽12＝FUN_6f09bac0（空）槽13＝FUN_6f0a2270（还原）")
    A(b.bytes(0x6F09BAC0, 1) == b"\xc3", "CFrame 槽12＝单字节 ret")
    svt = struct.unpack("<57I", b.bytes(0x6F95A8A4, 228))
    A(rtti_name(0x6F95A8A4) == ".?AVCSpriteFrame@@" and svt[9] == 0x6F099210 and svt[11] == 0x6F0A3680 and svt[12] == 0x6F0A3590 and svt[13] == 0x6F0A2270,
      "CSpriteFrame 虚表 0x6f95a8a4（RTTI .?AVCSpriteFrame@@）：槽9＝FUN_6f099210 槽11＝FUN_6f0a3680 槽12＝FUN_6f0a3590 槽13＝FUN_6f0a2270")
    A(b.ins_map(0x6F0A2C20, 0x60).get(0x6F0A2C57) == "mov dword ptr [esi], 0x6f95a8a4" and ld.get(0x6F2C2D8D) == "call 0x6f0a2c20",
      "三层帧构造体 FUN_6f0a2c20@0x6f0a2c57 写虚表 0x6f95a8a4（装载器 0x6f2c2d8d 直调）⇒ 三层帧＝CSpriteFrame")
    s11 = b.ins_map(0x6F0A2300, 0xC0)
    s13 = b.ins_map(0x6F0A2270, 0x40)
    A(s11.get(0x6F0A2306) == "cmp dword ptr [esi + 0x108], 0" and s11.get(0x6F0A2362) == "push 4" and s11.get(0x6F0A2366) == "call 0x6f0a1480"
      and s11.get(0x6F0A236D) == "jne 0x6f0a23af" and s11.get(0x6F0A239F) == "call 0x6f0a1400" and s11.get(0x6F0A23AA) == "call 0x6f0a1440",
      "槽11 施加体：门＝[帧+0x108]≠0 ∧ 链非空 ∧ 帧旗 [帧+0x124] 的位 4（掩码 4）清零 ⇒ 走查两链全量施加")
    A(s13.get(0x6F0A2289) == "push 4" and s13.get(0x6F0A228B) == "call 0x6f0a1480" and s13.get(0x6F0A2292) == "jne 0x6f0a22a8"
      and s13.get(0x6F0A2298) == "call 0x6f0a2800" and s13.get(0x6F0A22A3) == "call 0x6f0a2840",
      "槽13 还原体：同门（位 4 清零）⇒ 走查两链全量还原；位 4 置位时两体皆不施")
    fg = b.ins_map(0x6F0A1480, 0x18)
    A(fg.get(0x6F0A1483) == "mov edx, dword ptr [ecx + 0x124]" and fg.get(0x6F0A148B) == "and edx, dword ptr [ebp + 8]", "帧旗测试体 FUN_6f0a1480＝([帧+0x124]∧mask)==mask")
    A([s for s, _k in b.rel_xfers(0x6F0A1480)] == [0x6F0A228B, 0x6F0A2366, 0x6F0A35ED], "FUN_6f0a1480 直呼恰三（槽13／槽11／命中测试 0x6f0a35ed 掩码 2）")
    fw = [(st, t) for st, t in b.disp_hits(0x124, 0x6F090000, 0x6F0C0000) if t.startswith("or dword ptr") or t.startswith("mov dword ptr")]
    L.append("  帧旗 [帧+0x124] 写站（帧带 0x6f09..0x6f0c，写入形）：%s" % "；".join("0x%08x %s" % h for h in fw))
    mask4 = []
    for fn in (0x6F0A1270, 0x6F0A1290):
        for s, _k in b.rel_xfers(fn):
            seq = [t for a, _n, t in b.func(b.fstart(s)) if a < s and t.startswith("push")]
            if seq and seq[-1] == "push 4":
                mask4.append(s)
    L.append("  帧旗置位体调用站的掩码：FUN_6f0a1270←0x6f0c9c7f(掩码 2)／0x6f35f926(掩码 4，局内 FUN_6f35efb0)；FUN_6f0a1290←0x6f0ae828／0x6f0bdeaa(掩码 2)；1260／2420 零直呼")
    A(mask4 == [0x6F35F926] and b.fstart(0x6F35F926) == 0x6F35EFB0 and not b.rel_xfers(0x6F0A1260) and not b.rel_xfers(0x6F0A2420)
      and not b.ptrs(0x6F0A1260) and not b.ptrs(0x6F0A1270) and not b.ptrs(0x6F0A1290) and not b.ptrs(0x6F0A2420),
      "帧旗位 4 的置位写方唯一站＝0x6f35f926（局内 FUN_6f35efb0，地形雾域）；置位体四件零函数指针引用；胶合装载链零调用 ⇒ 胶合三层帧的位 4 恒为构造值 0")
    A(not any(a in (0x6F2A7989, 0x6F2E27D9) for a, _k in b.rel_xfers(0x6F35EFB0)) and 0x6F35EFB0 not in [b.word(0x6F97C3F8 + 4 * i) for i in range(57)],
      "FUN_6f35efb0 非胶合链（不在 CGlueMgr 虚表、不由装载器两调用方直呼）")
    tri = b.ins_map(0x6F099210, 0x400)
    A(tri.get(0x6F099446) == "call dword ptr [edx + 0x2c]" and tri.get(0x6F09944D) == "call dword ptr [eax + 0x30]" and tri.get(0x6F099454) == "call dword ptr [eax + 0x34]"
      and tri.get(0x6F09947A) == "call dword ptr [eax + 0x24]", "渲染根槽9 FUN_6f099210：本对象三元组（槽11→12→13）先于子链遍历（子槽9）")
    # CSpriteFrame 槽11／槽12 体内序、冲刷体与走查器的调用面
    s3680 = b.ins_map(0x6F0A3680, 0xC4)
    pins3680 = {0x6F0A36D1: "call 0x6f0a2300", 0x6F0A36D8: "jne 0x6f0a36df", 0x6F0A36E3: "call 0x6f0a2780", 0x6F0A36EA: "call 0x6f0a1970",
                0x6F0A36EF: "lea ebx, [edi + 0x180]", 0x6F0A36FA: "call 0x6f0cab80", 0x6F0A36FF: "mov esi, dword ptr [edi + 0x178]",
                0x6F0A3705: "mov edi, dword ptr [edi + 0x174]", 0x6F0A372A: "call 0x6f0caa90", 0x6F0A3738: "mov eax, 1"}
    A(all(s3680.get(a) == t for a, t in pins3680.items()),
      "CSpriteFrame 槽11 FUN_6f0a3680：先调施加体 FUN_6f0a2300（0x6f0a36d1），返回 0 即止；否则 投影装配 FUN_6f0a2780（0x6f0a36e3）→FUN_6f0a1970→按内容数组 [帧+0x174..+0x178) 建表 帧+0x180（FUN_6f0caa90），返回 1")
    pr = b.ins_map(0x6F0A2780, 0x79)
    o1900 = b.ins_map(0x6F190000, 0x120)
    A(pr.get(0x6F0A2780) == "mov eax, dword ptr [ecx + 0x140]" and pr.get(0x6F0A2788) == "je 0x6f0a27a0" and pr.get(0x6F0A278E) == "lea edx, [ecx + 0x12c]"
      and pr.get(0x6F0A2798) == "call 0x6f190160" and pr.get(0x6F0A27A6) == "cmp dword ptr [ecx + 0x108], 0" and pr.get(0x6F0A27F0) == "call 0x6f190000"
      and o1900.get(0x6F190096) == "mov dword ptr [esp + 0x14], 0x43fa0000" and o1900.get(0x6F19009E) == "mov dword ptr [esp + 0x10], 0xc3fa0000"
      and o1900.get(0x6F1900CC) == "call 0x6f0d30f0" and o1900.get(0x6F1900FB) == "call 0x6f0e3940",
      "帧投影装配 FUN_6f0a2780：[帧+0x140]（相机对象）≠0→FUN_6f190160(相机,&帧[0x12c],0)；否则 [帧+0x108]≠0→FUN_6f190000＝正交 FUN_6f0d30f0(帧矩形, z∈[−500,+500])→槽19 FUN_6f0e3940")
    A(sorted(s for s, _k in b.rel_xfers(0x6F0A2780)) == [0x6F0A1A55, 0x6F0A36E3, 0x6F0A44F7, 0x6F0A6D70, 0x6F373A1B, 0x6F3A32FC, 0x6F3A465F],
      "帧投影装配 FUN_6f0a2780 直呼 7 站，其中 0x6f0a36e3∈CSpriteFrame 槽11（施加之后）")
    d3590 = b.ins_map(0x6F0A3590, 0x16)
    A(d3590.get(0x6F0A3591) == "lea esi, [ecx + 0x180]" and d3590.get(0x6F0A3599) == "call 0x6f0cb480" and d3590.get(0x6F0A35A1) == "jmp 0x6f0cb2c0"
      and b.ins_map(0x6F0CB2C0, 5).get(0x6F0CB2C0) == "jmp 0x6f139800",
      "CSpriteFrame 槽12 FUN_6f0a3590＝FUN_6f0cb480(帧+0x180) 后尾跳 0x6f0cb2c0→FUN_6f139800")
    p480 = b.ins_map(0x6F0CB480, 0x20)
    e4ee0 = b.ins_map(0x6F184EE0, 0x19)
    A(p480.get(0x6F0CB481) == "mov esi, dword ptr [ecx + 0x14]" and p480.get(0x6F0CB485) == "mov edi, dword ptr [ecx + 0xc]"
      and p480.get(0x6F0CB492) == "call 0x6f184ee0" and p480.get(0x6F0CB497) == "lea edi, [edi + 0x18]"
      and e4ee0.get(0x6F184EE3) == "cmp dword ptr [esi + 0x20], 0" and e4ee0.get(0x6F184EEB) == "call dword ptr [eax + 0x14]" and e4ee0.get(0x6F184EF2) == "jmp 0x6f139190",
      "槽12 预步 FUN_6f0cb480：对 帧+0x180 表（+0xc 基、+0x14 计数、0x18 步）逐条 FUN_6f184ee0＝[条+0x20]≠0 则调其槽5 并尾跳提交体 FUN_6f139190")
    fl = b.ins_map(0x6F139800, 0x40)
    A(fl.get(0x6F139805) == "call 0x6f13a9b0" and fl.get(0x6F13980A) == "call 0x6f1380a0" and fl.get(0x6F13980F) == "call 0x6f138210"
      and fl.get(0x6F139819) == "call 0x6f13a9b0" and fl.get(0x6F139832) == "ret ",
      "冲刷体 FUN_6f139800＝复位 FUN_6f13a9b0(1)→逐趟带走查 FUN_6f1380a0→距离带走查 FUN_6f138210→复位 FUN_6f13a9b0(1)→清 q1 带头")
    A(b.rel_xfers(0x6F1380A0) == [(0x6F13980A, "call")] and b.rel_xfers(0x6F138210) == [(0x6F13980F, "call")],
      "逐趟带走查 FUN_6f1380a0／距离带走查 FUN_6f138210 的全 .text 调用站唯一＝冲刷体")
    fx = b.rel_xfers(0x6F139800)
    A(sorted(fx) == sorted([(0x6F0CB2C0, "jmp"), (0x6F7376A4, "jmp"), (0x6F1C2CE6, "call"), (0x6F368264, "call"), (0x6F36831E, "call")])
      and not b.ptrs(0x6F139800)
      and b.rel_xfers(0x6F0CB2C0) == [(0x6F0A35A1, "jmp"), (0x6F3A3730, "call"), (0x6F3A3FD2, "call")],
      "冲刷体 FUN_6f139800 入口恰 5（jmp 0x6f0cb2c0／0x6f7376a4；call 0x6f1c2ce6／0x6f368264／0x6f36831e），零函数指针引用；转跳 0x6f0cb2c0 的来源恰 3＝FUN_6f0a35a1（CSpriteFrame 槽12）＋0x6f3a3730／0x6f3a3fd2")
    b9b0 = b.ins_map(0x6F76F9B0, 0xB1)
    A(b9b0.get(0x6F76FA0A) == "call 0x6f190160" and b9b0.get(0x6F76FA22) == "call 0x6f766840" and b9b0.get(0x6F76FA29) == "call 0x6f7637e0" and b9b0.get(0x6F76FA37) == "call 0x6f76d1b0"
      and b.fstart(0x6F2D8150) == 0x6F2D8110 and sorted(s for s, _k in b.rel_xfers(0x6F76F9B0)) == [0x6F2D8150, 0x6F2D843B],
      "CGlueMgr 槽11 的 3D 支 FUN_6f76f9b0（直呼站 0x6f2d8150∈FUN_6f2d8110／0x6f2d843b）＝相机装配 FUN_6f190160→FUN_6f766840→收集体 FUN_6f7637e0→FUN_6f766840(0)→FUN_6f76d1b0")
    c763 = b.ins_map(0x6F7637E0, 0xA4)
    A(c763.get(0x6F763822) == "call 0x6f12ee90" and c763.get(0x6F763850) == "call 0x6f12f0a0" and c763.get(0x6F76385A) == "call 0x6f12f7e0"
      and c763.get(0x6F763866) == "call 0x6f139ae0" and not any(0x6F7637E0 <= s <= 0x6F763884 for s, _k in fx + b.rel_xfers(0x6F1380A0) + b.rel_xfers(0x6F138210)),
      "收集体 FUN_6f7637e0 逐条目四调用序＝FUN_6f12ee90／FUN_6f12f0a0／FUN_6f12f7e0／FUN_6f139ae0；体内不调冲刷体与两走查器")
    L.append("  时序（静态序）：三层帧＝CSpriteFrame（虚表 0x6f95a8a4，构造体 FUN_6f0a2c20@0x6f0a2c57 写入；CFrame 基类虚表 0x6f95a760）；FUN_6f099210 对每帧先调本对象 槽11→12→13 再走子链；")
    L.append("    CSpriteFrame 槽11＝FUN_6f0a3680：先调施加体 FUN_6f0a2300（环境效果链）→投影装配 FUN_6f0a2780→按内容数组建表 帧+0x180；")
    L.append("    槽12＝FUN_6f0a3590：预步 FUN_6f0cb480（逐条 FUN_6f184ee0→提交体 FUN_6f139190）→冲刷 FUN_6f139800（复位→逐趟带走查 FUN_6f1380a0→距离带走查 FUN_6f138210→复位）；")
    L.append("    槽13＝FUN_6f0a2270（还原）。⇒ Background 帧的 CFog（[MenuZFog]）施加先于、还原后于本帧槽12 的模型批绘制；")
    L.append("    两走查器全 .text 唯一调用方＝冲刷体，冲刷体零函数指针引用、在胶合帧路只经 CSpriteFrame 槽12 进入；CGlueMgr 槽11 的 3D 支与槽12 只做相机装配与收集（FUN_6f7637e0），不绘制。")
    gvt = struct.unpack("<57I", b.bytes(0x6F97C3F8, 228))
    A(gvt[9] == 0x6F099210 and gvt[11] == 0x6F2D8110 and gvt[12] == 0x6F2D7E50 and gvt[13] == 0x6F0A2270, "CGlueMgr vftable 0x6f97c3f8：槽9＝FUN_6f099210 槽11＝FUN_6f2d8110 槽12＝FUN_6f2d7e50 槽13＝FUN_6f0a2270")
    A(b.ins_map(0x6F2D7E50, 8).get(0x6F2D7E50) == "jmp 0x6f76f950" and b.ins_map(0x6F76F950, 8).get(0x6F76F950) == "jmp 0x6f7668d0",
      "CGlueMgr 槽12＝jmp FUN_6f76f950（→jmp FUN_6f7668d0：收集旗标件，无趟带走查）")
    p3590 = b.ptrs(0x6F0A3590)
    fam = []
    for va, _s in p3590:
        s = va
        while 0x6F001000 <= b.word(s - 4) < 0x6F94E000:  # 回溯到虚表头（前一 dword＝完整对象定位符，落在 .rdata 高段）
            s -= 4
        fam.append(((va - s) // 4, rtti_name(s)))
    A(len(p3590) == 67 and all(sl == 12 and nm.startswith(".?AVC") for sl, nm in fam) and fam[0][1] == ".?AVCSpriteFrame@@"
      and gvt[12] != 0x6F0A3590 and rtti_name(0x6F97C3F8) == ".?AVCGlueMgr@@",
      "FUN_6f0a3590 的镜像引用 67 处，全为 CSpriteFrame 派生类虚表的槽 12（首＝CSpriteFrame 0x6f95a8a4）；CGlueMgr 虚表（RTTI .?AVCGlueMgr@@）槽 12 不在其列")
    L.append("  槽12＝FUN_6f0a3590 的虚表 67 张（RTTI 定名，全为 CSpriteFrame 族的槽 12）：%s" % "、".join(nm[4:-2] for _sl, nm in fam))

    # ================= Q2 =================
    L.append("")
    L.append("C. Q2 CULL：glFrontFace／glCullFace 双通道负结论＋引擎矩阵上传的 NDC 绕序符号")
    gl_imports = sorted(n for d, n in iat.values() if d.lower().startswith("opengl"))
    L.append("  OPENGL32.dll 导入 %d 项：%s" % (len(gl_imports), " ".join(gl_imports)))
    for want in ("glFrontFace", "glCullFace", "glShadeModel", "glLightModeli", "glHint"):
        A(all(n != want for _d, n in iat.values()), "导入表（全 %d DLL）无 %s" % (len(set(d for d, _n in iat.values())), want))
    for s in (b"glFrontFace", b"glCullFace", b"FrontFace", b"CullFace"):
        A(not b.find_all_image(s), "全镜像字节串 %r 零命中（含 wglGetProcAddress 动态取名所需的名字串）" % s)
    A(any(n == "wglGetProcAddress" for _d, n in iat.values()), "wglGetProcAddress 在导入表（动态取名通道存在，但其名串须在镜像内）")
    A(b.find_all_text(b"\x68\x44\x0b\x00\x00") == [0x6F0EA96B, 0x6F0EABAE], "push 0xb44（GL_CULL_FACE）全 .text 恰两站：0x6f0ea96b（重放体）／0x6f0eabae（差分体）")
    A(not b.find_all_text(b"\x68\x00\x09\x00\x00") and b.find_all_text(b"\x68\x01\x09\x00\x00") == [0x6F69D54E],
      "push 0x900（GL_CW）零站；push 0x901（GL_CCW）全 .text 恰一站 0x6f69d54e")
    x901 = b.ins_map(0x6F69D54D, 0x14)
    A(x901.get(0x6F69D54D) == "push ebx" and x901.get(0x6F69D54E) == "push 0x901" and x901.get(0x6F69D553) == "push 0x6fa4ff78"
      and x901.get(0x6F69D558) == "push 0x10" and x901.get(0x6F69D55A) == "call 0x6f120628"
      and iat.get(0x6F94E678) == ("Storm.dll", "#401") and b.cstr(0x6FA4FF78) == "NetUnit.cpp",
      "该站＝Ordinal_401(0x10, \"NetUnit.cpp\", 0x901, ebx)（分配 16 字节带调试 file/line；0x901＝源文件行号 2305），非 GL 调用")
    rp = b.ins_map(0x6F0EA500, 0x540)
    A(rp.get(0x6F0EA964) == "push 4" and rp.get(0x6F0EA966) == "call 0x6f0ea2a0" and rp.get(0x6F0EA96B) == "push 0xb44"
      and rp.get(0x6F0EA972) == "je 0x6f0ea978" and rp.get(0x6F0EA974) == "call esi" and rp.get(0x6F0EA978) == "call dword ptr [0x6f94e548]",
      "重放体 FUN_6f0ea500：影子有效位 4 → glEnable（ESI＝[0x6f94e554]）／glDisable（GL_CULL_FACE）")
    df = b.ins_map(0x6F0EAA60, 0x1D0)
    A(df.get(0x6F0EAB93) == "push 4" and df.get(0x6F0EABA1) == "call 0x6f0eb3c0" and df.get(0x6F0EABAE) == "push 0xb44"
      and df.get(0x6F0EABB5) == "call ebx" and df.get(0x6F0EABB9) == "call edi" and df.get(0x6F0EAAB9) == "mov ebx, dword ptr [0x6f94e554]"
      and df.get(0x6F0EAAB3) == "mov edi, dword ptr [0x6f94e548]", "差分体 FUN_6f0eaa60：位 4 有变化才发 glEnable（EBX）／glDisable（EDI）（GL_CULL_FACE）")
    ex = b.ins_map(0x6F0EA2A0, 0x20)
    A(ex.get(0x6F0EA2AE) == "not edx" and ex.get(0x6F0EA2B2) == "and eax, edx" and ex.get(0x6F0EA2B4) == "and eax, esi", "位提取体 FUN_6f0ea2a0＝(1<<bit ∧ ¬清除源 ∧ 置位源)≠0")
    L.append("  ⇒ 引擎全程不调 glFrontFace／glCullFace（导入表无、镜像无名串）；正面绕序与剔除面取 GL 缺省：正面＝CCW、剔除面＝BACK")
    L.append("    （Khronos OpenGL 参考页 glFrontFace／glCullFace〔registry.khronos.org/OpenGL-Refpages/gl2.1/xhtml/〕：初值 GL_CCW／GL_BACK，绕序口径＝window coordinates；本窗 2026-11-30 取阅）。")
    L.append("    有效剔除使能＝基态位 4 ∧ ¬记录旗位 4（第 65 轮事实㊻）：旗 0 件剔除开、TwoSided 件（旗 0x10）剔除关。")

    # ================= 执行对拍（uc_emu32） =================
    uc = _load("uc_emu32")
    m = uc.Machine(args[0])
    m.install_msvcr_math()
    m.mu.mem_map(0, 0x1000)
    MAGIC = uc.MAGIC
    xr = uc.xr
    cap = {}

    def gl_stub(name, argc, floats=0):
        def fn(mm, argbase):
            cap[name] = list(mm.rf(argbase, floats)) if floats else [mm.r32(argbase + 4 * i) for i in range(argc)]
            return argc, 0
        m.set_import(("OPENGL32.dll", name), fn)

    gl_stub("glMatrixMode", 1)
    gl_stub("glLoadMatrixf", 1)
    gl_stub("glClearColor", 0, 4)
    gl_stub("glClear", 1)
    gl_stub("glDepthMask", 1)

    def fbits(x):
        return struct.unpack("<I", struct.pack("<f", x))[0]

    def mat16(ptr):
        return list(m.rf(ptr, 16))

    def mul4(Mx, v):
        return [sum(Mx[c * 4 + r] * v[c] for c in range(4)) for r in range(4)]

    def ndc_area(Mx, Px, tri):
        out = []
        for v in tri:
            c = mul4(Px, mul4(Mx, [v[0], v[1], v[2], 1.0]))
            out.append((c[0] / c[3], c[1] / c[3], c[3]))
        (x0, y0, _w0), (x1, y1, _w1), (x2, y2, _w2) = out
        return (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0), [q[2] for q in out]

    def v_sub(a, b_):
        return [a[i] - b_[i] for i in range(3)]

    def v_add(a, b_):
        return [a[i] + b_[i] for i in range(3)]

    def v_norm(v):
        n = math.sqrt(sum(c * c for c in v))
        return [c / n for c in v]

    def v_cross(a, b_):
        return [a[1] * b_[2] - a[2] * b_[1], a[2] * b_[0] - a[0] * b_[2], a[0] * b_[1] - a[1] * b_[0]]

    def v_dot(a, b_):
        return a[0] * b_[0] + a[1] * b_[1] + a[2] * b_[2]

    L.append("")
    L.append("D. 执行对拍（uc_emu32／unicorn %s；零进程）：引擎 lookAt／透视／正交构造体与 GL 上传体的 NDC 绕序符号" % uc.unicorn.__version__)
    eye, at, up = m.alloc(12), m.alloc(12), m.alloc(12)
    E_, A_, U_ = (4204.580078125, 506.31298828125, 414.7569885253906), (-1802.1300048828125, 349.0220031738281, 940.4559936523438), (0.0, 0.0, 1.0)
    m.wf(eye, *E_)
    m.wf(at, *A_)
    m.wf(up, *U_)
    vm = m.alloc(64)
    m.call(0x6F0D2AD0, args=(up, vm), ecx=eye, edx=at)
    V = list(m.rf(vm, 12))
    fv = v_norm(v_sub(A_, E_))
    sv = v_norm(v_cross(fv, list(U_)))
    uv = v_cross(sv, fv)
    close = lambda p, q: all(abs(x - y) < 2e-5 for x, y in zip(p, q))  # noqa: E731
    # 12 浮点内存序＝四行×三列（行向量约定 v'=v·M）：行0=(s.x,u.x,f.x) 行1=(s.y,u.y,f.y) 行2=(s.z,u.z,f.z) 行3=t
    A(close(V[0:3], [sv[0], uv[0], fv[0]]) and close(V[3:6], [sv[1], uv[1], fv[1]]) and close(V[6:9], [sv[2], uv[2], fv[2]]),
      "FUN_6f0d2ad0 前九浮点＝(s,u,f) 按行存放，s＝normalize(f×up)、u＝s×f、f＝normalize(at−eye)（菜单相机 Camera02good 静态位）")
    t_eye = [sum(sv[i] * E_[i] for i in range(3)), sum(uv[i] * E_[i] for i in range(3)), sum(fv[i] * E_[i] for i in range(3))]
    A(all(abs(x + y) <= 1e-5 * max(1.0, abs(y)) + 2e-5 for x, y in zip(V[9:12], t_eye)), "FUN_6f0d2ad0 末三浮点＝−(s·eye, u·eye, f·eye)（世界→视图；float32 相对容差 1e-5）")
    cap.clear()
    m.call(0x6F0F0F30, args=(vm,))
    MG = mat16(cap["glLoadMatrixf"][0])
    A(close([MG[0], MG[4], MG[8]], [sv[0], sv[1], sv[2]]) and close([MG[1], MG[5], MG[9]], [uv[0], uv[1], uv[2]])
      and close([MG[2], MG[6], MG[10]], [-fv[0], -fv[1], -fv[2]]) and MG[3] == MG[7] == MG[11] == 0 and MG[15] == 1.0
      and close([MG[12], MG[13], MG[14]], [V[9], V[10], -V[11]]), "GL 视图上传 FUN_6f0f0f30：行＝(s, t)、(u, t)、(−f, −t_z)（GL 眼空间 z 取负）")
    ctx = m.alloc(0x1000)
    m.w32(ctx + 0x388, 0x7F)
    ASPECT_WH = 800.0 / 600.0  # 帧 rect 宽/高＝引擎实参（E-0295 增补注记五·事实⑮；事实⑥旧注「高/宽」作废）
    ASPECT_HW = 600.0 / 800.0  # 旧注读法，只作「绕序符号与 aspect 取值无关」的对照

    def perspective_upload(aspect):
        p = m.alloc(64)
        m.call(0x6F0D31D0, args=(fbits(1.0465600490570068), fbits(aspect), fbits(331.0), fbits(70000.0)), ecx=p)
        pe = list(m.rf(p, 16))
        cap.clear()
        m.call(0x6F0F1010, args=(p,), ecx=ctx)
        return pe, mat16(cap["glLoadMatrixf"][0])

    PE, PG = perspective_upload(ASPECT_WH)
    A(PE[0] > 0 and PE[5] > 0 and PE[11] == 1.0 and PE[1] == PE[4] == 0, "透视构造体 FUN_6f0d31d0：m00>0、m11>0、m33(索引11)=+1（D3D 左手形）")
    A(close(PG[0:8], PE[0:8]) and close(PG[8:12], [-x for x in PE[8:12]]) and close(PG[12:16], PE[12:16]), "GL 投影上传 FUN_6f0f1010（位 6 置位）：索引 8..11 取负，其余原样")
    vfov = math.degrees(2.0 * math.atan(1.0 / PE[5]))
    hfov = math.degrees(2.0 * math.atan(1.0 / PE[0]))
    A(abs(PE[0] * ASPECT_WH - PE[5]) <= 1e-5 * PE[5] and abs(vfov - 36.0) < 0.15 and abs(hfov - 46.8) < 0.15,
      "aspect＝800/600（帧 rect 宽/高，E-0295 增补注记五）：m00·aspect＝m11，vFOV/hFOV＝%.2f°/%.2f°（该注记原版读数 36°/46.8°；旧注 600/800 读法＝48°/37°）" % (vfov, hfov))
    c = [E_[i] + fv[i] * 3000 for i in range(3)]
    e1 = [x * 300 for x in sv]
    e2 = [x * 300 for x in uv]
    tv0 = v_sub(v_sub(c, e1), e2)
    tv1 = v_sub(v_add(c, e1), e2)
    tv2 = v_add(v_sub(c, e1), e2)
    areas = {}
    for name, asp in (("800/600", ASPECT_WH), ("600/800", ASPECT_HW)):
        pg = PG if asp == ASPECT_WH else perspective_upload(asp)[1]
        areas[name] = (ndc_area(MG, pg, [tv0, tv1, tv2]), ndc_area(MG, pg, [tv0, tv2, tv1]))
    a_front, ws = areas["800/600"][0]
    a_back = areas["800/600"][1][0]
    A(all(af > 0 and ab < 0 and all(w > 0 for w in wsf) for (af, wsf), (ab, _wsb) in areas.values()),
      "透视相机路：右手叉积法向朝视点的三角形 NDC 有向面积 aspect=800/600 时 %+.6g＞0、aspect=600/800 时 %+.6g＞0（NDC x 右、y 上口径逆时针＝GL 缺省正面；符号与 aspect 无关）；"
      "顶点交换后 %+.6g／%+.6g" % (a_front, areas["600/800"][0][0], a_back, areas["600/800"][1][0]))
    om = m.alloc(64)
    m.call(0x6F0D30F0, args=(fbits(0.0), fbits(1.0), fbits(0.0), fbits(1.0), fbits(0.0), fbits(500.0)), ecx=om)
    cap.clear()
    m.call(0x6F0F1010, args=(om,), ecx=ctx)
    OG = mat16(cap["glLoadMatrixf"][0])
    idm = m.alloc(48)
    m.wf(idm, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)
    cap.clear()
    m.call(0x6F0F0F30, args=(idm,))
    IG = mat16(cap["glLoadMatrixf"][0])
    A(close(IG, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -1, 0, 0, 0, 0, 1]), "恒等视图经 FUN_6f0f0f30 上传＝diag(1,1,−1,1)（正交路）")
    oq = [[0.2, 0.2, 498.0], [0.4, 0.2, 498.0], [0.2, 0.4, 498.0]]
    ob, ows = ndc_area(IG, OG, oq)
    ob2, _ = ndc_area(IG, OG, [oq[0], oq[2], oq[1]])
    A(ob > 0 and ob2 < 0 and all(w > 0 for w in ows), "正交恒等路：绕序法向 ＋z 的三角形 NDC 有向面积 %+.6g＞0（NDC x 右、y 上口径逆时针＝GL 缺省正面）；顶点交换后 %+.6g" % (ob, ob2))
    L.append("  透视相机路（背景模型）：正面 ⇔ NDC 逆时针（x 右、y 上）⇔ 右手叉积 g=(v1−v0)×(v2−v0) 满足 dot(g, eye−v0)＞0（法向朝视点）；")
    L.append("  正交恒等路（角层／Logo；视图＝diag(1,1,−1,1)）：正面 ⇔ g 的 z 分量＞0（绕序法向 ＋z）。")
    L.append("  透视构造实参 aspect＝800/600（帧 rect 宽/高；E-0295 增补注记五·事实⑮，事实⑥旧注「高/宽」作废）；绕序符号与 aspect 取值无关（两值同号，断言在案）。")
    L.append("  语义：两路下「存储法线一侧朝向观察者」的面即正面（语料绕序法向与存储顶点法线同向的三角形占 ≥99.6%，逐件计数见 I 节）；GL 缺省剔除面＝背面。")

    # ---- 帧效果走查门（执行）
    log = []
    ap_addr = m.alloc(16)
    rs_addr = m.alloc(16)
    m.mu.mem_write(ap_addr, b"\xc3")
    m.mu.mem_write(rs_addr, b"\xc3")
    m.add_func_hook(ap_addr, lambda mm, ab: (log.append("apply") or (0, 0)))
    m.add_func_hook(rs_addr, lambda mm, ab: (log.append("restore") or (0, 0)))
    evt = m.alloc(64)
    m.w32(evt + 0xC, ap_addr, rs_addr)
    eff = m.alloc(0x40)
    m.w32(eff, evt)
    frame = m.alloc(0x200)
    anc = frame + 0x148
    node = m.alloc(0x10)
    m.w32(node, anc, (~anc) & 0xFFFFFFFF, eff, 0)
    m.w32(anc, node, node)
    m.w32(frame + 0x14C, node)
    m.w32(frame + 0x108, 1)
    seqs = {}
    for fl in (0, 4):
        m.w32(frame + 0x124, fl)
        log.clear()
        m.call(0x6F0A2300, args=(fbits(0.0), fbits(1.0), frame + 0x180), ecx=frame)
        m.call(0x6F0A2270, ecx=frame)
        seqs[fl] = list(log)
    A(seqs[0] == ["apply", "restore"] and seqs[4] == [], "帧效果走查门执行：帧旗位 4 清零 ⇒ 槽11 施加一次、槽13 还原一次；位置位 ⇒ 两者皆不施")
    L.append("  帧效果走查门执行（合成帧＋单节点效果链）：帧旗 [帧+0x124] 位 4 清零 ⇒ 槽11→施加、槽13→还原；位置位 ⇒ 皆不施。")

    # ---- 清色体（执行）
    s18 = m.alloc(16)
    m.mu.mem_write(s18, b"\xc3")
    m.add_func_hook(s18, lambda mm, ab: (6, 0))
    cvt = m.alloc(0x100)
    for i in range(40):
        m.w32(cvt + 4 * i, rs_addr)
    m.w32(cvt + 0x48, s18)
    dctx = m.alloc(0x2000)
    m.w32(dctx, cvt)
    clear = {}
    for bit6, e0 in ((1, 0xFF102030), (0, 0xFF102030), (1, 0xFF000000)):
        m.w32(dctx + 0x388, 0x7F if bit6 else 0x3F)
        m.w32(dctx + 0xE0, e0)
        cap.clear()
        m.call(0x6F0F0A90, ecx=dctx)
        clear[(bit6, e0)] = list(cap["glClearColor"])
    A(close(clear[(1, 0xFF102030)], [0x10 / 255, 0x20 / 255, 0x30 / 255, 1.0]) and close(clear[(0, 0xFF102030)], [1.0, 0.0, 0.0, 1.0])
      and close(clear[(1, 0xFF000000)], [0.0, 0.0, 0.0, 1.0]), "清色体 FUN_6f0f0a90 执行：位 6 置位 ⇒ glClearColor(设备清色 [ctx+0xe0] 的 R,G,B,A 字节／255)；清零 ⇒ 强制 (1,0,0,1)")
    L.append("  清色体 FUN_6f0f0a90（重放尾 0x6f0eaa1e 直调）：位 6 置位 ⇒ 取设备清色 [ctx+0xe0]（布局 AARRGGBB）；")
    L.append("    位 6 清零 ⇒ 强制不透明红 (1,0,0,1)。")

    # ---- 槽带条目旗式（执行；FUN_6f13ca00 逐层循环尾段 0x6f13cb7c..0x6f13cbcd，EDI＝层记录、ESI＝槽带条目、EBX＝趟记录）
    q6 = b.ins_map(0x6F13CA00, 0x260)
    q6_pins = {
        0x6F13CAC5: "mov eax, dword ptr [esi + 4]", 0x6F13CAC8: "test eax, eax", 0x6F13CACA: "je 0x6f13cbde", 0x6F13CBD8: "jne 0x6f13cad3",  # 逐层循环界
        0x6F13CB7E: "mov ecx, dword ptr [edi]", 0x6F13CB95: "mov ecx, dword ptr [edi + 4]",                                          # 读层 filter／shading
        0x6F13CB80: "cmp ecx, 2", 0x6F13CB83: "je 0x6f13cb92", 0x6F13CB85: "add ecx, -3", 0x6F13CB88: "cmp ecx, 3", 0x6F13CB8B: "ja 0x6f13cb95",
        0x6F13CB8D: "mov eax, 2", 0x6F13CB92: "or eax, 8",
        0x6F13CB98: "test cl, 0x10", 0x6F13CBA0: "test cl, 0x20", 0x6F13CBA8: "test cl, 0x40", 0x6F13CBB0: "test cl, cl", 0x6F13CBB2: "jns 0x6f13cbb7",
        0x6F13CB9D: "or eax, 0x10", 0x6F13CBA5: "or eax, 2", 0x6F13CBAD: "or eax, 4", 0x6F13CBB4: "or eax, 8",
        0x6F13CBB7: "mov dword ptr [esi + 4], eax",                                                                                   # 条目 +0x04 写站
        0x6F13CBBA: "xor ecx, ecx", 0x6F13CBBC: "cmp dword ptr [edi + 0x28], -1", 0x6F13CBC0: "mov eax, 2", 0x6F13CBC5: "cmove eax, ecx",
        0x6F13CBCB: "mov dword ptr [esi], eax",                                                                                       # 条目首 dword 写站
        0x6F13CBC8: "add edi, 0x48", 0x6F13CBCD: "add ebx, 0x2c", 0x6F13CBD3: "add esi, 0x24",                                           # 步长：层／趟记录／槽带条目
    }
    miss6 = [a for a, t in q6_pins.items() if q6.get(a) != t]
    A(not miss6, "FUN_6f13ca00 逐层循环指令钉 %d 条全中%s" % (len(q6_pins), "" if not miss6 else "；不符=" + " ".join("0x%08x:%r≠%r" % (a, q6.get(a), q6_pins[a]) for a in miss6)))
    A([s for s, _k in b.rel_xfers(0x6F13CA00)] == [0x6F13C90E] and not b.ptrs(0x6F13CA00), "FUN_6f13ca00 全 .text 直呼恰一站 0x6f13c90e、零函数指针引用")
    L.append("  FUN_6f13ca00（直呼唯一站 0x6f13c90e）逐层循环 0x6f13cad3..0x6f13cbd8：层记录步 0x48（EDI）／趟记录步 0x2c（EBX）／槽带条目步 0x24（ESI）；")
    q6_want = {
        (0x6F13CAEA, "mov dword ptr [ebx + 4]"), (0x6F13CAF0, "mov dword ptr [ebx + 0xc]"), (0x6F13CB29, "mov dword ptr [ebx]"),
        (0x6F13CB2D, "mov dword ptr [ebx + 0x1c]"), (0x6F13CB42, "mov dword ptr [ebx + 0x14]"), (0x6F13CB4A, "mov dword ptr [ebx + 0x24]"),
        (0x6F13CB52, "mov dword ptr [ebx + 0x20]"),
        (0x6F13CB63, "mov dword ptr [esi + 0x1c]"), (0x6F13CB68, "mov dword ptr [esi + 0x18]"), (0x6F13CB6D, "mov dword ptr [esi + 8]"),
        (0x6F13CB79, "mov dword ptr [esi + 0x10]"), (0x6F13CBB7, "mov dword ptr [esi + 4]"), (0x6F13CBCB, "mov dword ptr [esi]"),
    }
    q6_w = {(a, q6[a].split(",")[0]) for a in q6 if 0x6F13CAD3 <= a <= 0x6F13CBD8 and re.match(r"mov dword ptr \[(ebx|esi)( \+ (0x)?[0-9a-f]+)?\], ", q6[a])}
    A(q6_w == q6_want, "FUN_6f13ca00 循环体 0x6f13cad3..0x6f13cbd8 内对趟记录（EBX 基）与槽带条目（ESI 基）的 dword 写站恰 13 处："
      "趟记录 +0/+4/+0xc/+0x14/+0x1c/+0x20/+0x24；槽带条目 +0/+4/+8/+0x10/+0x18/+0x1c")
    L.append("    每层向趟记录写 +0/+4/+0xc/+0x14/+0x1c/+0x20/+0x24、向槽带条目写 +0/+4/+8/+0x10/+0x18/+0x1c ⇒ 槽带条目 +0x04 的逐层写方＝本循环尾段 0x6f13cbb7。")
    lay = m.alloc(0x48)
    ent = m.alloc(0x24)
    pass_rec = m.alloc(0x2C)
    m.add_site_hook(0x6F13CB7C, lambda mm: (mm.mu.reg_write(xr.UC_X86_REG_EDI, lay), mm.mu.reg_write(xr.UC_X86_REG_ESI, ent),
                                            mm.mu.reg_write(xr.UC_X86_REG_EBX, pass_rec)))
    m.add_site_hook(0x6F13CBD6, lambda mm: mm.mu.reg_write(xr.UC_X86_REG_EIP, MAGIC))  # 止于三条步长推进（…0x6f13cbd3 add esi,0x24）之后
    bad = []
    stride_bad = []
    n_case = 0
    for filt in list(range(0, 9)):
        for sh in (0, 1, 0x10, 0x20, 0x40, 0x80, 0x37, 0x80000000, 0x80000037, 0x80000010, 0x93):
            for uvs in (0, 7, 0xFFFFFFFF):
                m.w32(lay, filt, sh, 0, 0, 0, 0, 0, 0, 0, 0, uvs)
                m.w32(ent, 0x55555555, 0x55555555, 0, 0, 0, 0, 0, 0, 0)
                want = 0
                if filt == 2:
                    want |= 8
                elif 3 <= filt <= 6:
                    want |= 0xA
                if sh & 0x10:
                    want |= 0x10
                if sh & 0x20:
                    want |= 2
                if sh & 0x40:
                    want |= 4
                if sh & 0x80:
                    want |= 8
                m.call(0x6F13CB7C, poison=False)
                n_case += 1
                if m.r32(ent + 4) != want or m.r32(ent) != (0 if uvs == 0xFFFFFFFF else 2):
                    bad.append((filt, sh, uvs, m.r32(ent + 4), m.r32(ent)))
                if m.mu.reg_read(xr.UC_X86_REG_EDI) != lay + 0x48 or m.mu.reg_read(xr.UC_X86_REG_ESI) != ent + 0x24 \
                        or m.mu.reg_read(xr.UC_X86_REG_EBX) != pass_rec + 0x2C:
                    stride_bad.append((filt, sh, uvs))
    A(not bad, "槽带条目旗式执行对拍 %d 例（filter×shading×UV 集号）0 不符：旗＝(filter==2→8)｜(filter∈3..6→0xA)｜(shading&0x10→0x10)｜(&0x20→2)｜(&0x40→4)｜(&0x80→8)；"
      "条目首 dword＝(层 UV 集号 [层+0x28]≠−1→2，＝−1→0)" % n_case)
    A(not stride_bad, "段尾步长推进执行：%d 例后 EDI＋0x48／ESI＋0x24／EBX＋0x2c 全中" % n_case)
    L.append("")
    L.append("E. Q6 槽带条目 +0x04 旗式与首 dword（FUN_6f13ca00 逐层循环尾段 0x6f13cb7c..0x6f13cbd3 真实字节执行，%d 例＝filter 9 值×shading 11 值×UV 集号 3 值）" % n_case)
    L.append("  旗＝(filter==2→|8)｜(filter∈3..6→|2|8)｜(shading&0x10→|0x10)｜(shading&0x20→|2)｜(shading&0x40→|4)｜(shading&0x80→|8)；")
    L.append("  **勘正本档事实㊽、第 65 轮摘要 G 行（e0303-devstate-polarity.txt）与第 52 轮断言（e0303-model-matfmt.txt D 节）**：「bit31→|8」应为「shading 位 7（0x80）→|8」")
    L.append("    （`test cl, cl; jns` 只看低字节符号位；两旧档只钉了 `or eax, 8` 的地址、未钉其条件）。")
    L.append("  条目首 dword（顶点流格式）＝层 UV 集号 [层+0x28]≠−1 ? 2 : 0 ⇒「模型批顶点流格式恒 2」（E-0304 事实⑰，注册体常量 2）的适用前提＝层 UV 集号≠−1。")

    # ================= Q3 =================
    L.append("")
    L.append("F. Q3 GL_DEPTH_TEST 使能切换站")
    A(b.find_all_text(b"\x68\x71\x0b\x00\x00") == [0x6F0EA99F], "push 0xb71（GL_DEPTH_TEST）全 .text 恰一站：0x6f0ea99f")
    A(rp.get(0x6F0EA99F) == "push 0xb71" and rp.get(0x6F0EA9A4) == "call esi" and rp.get(0x6F0EA8F1) == "mov esi, dword ptr [0x6f94e554]",
      "该站＝重放体尾 glEnable(GL_DEPTH_TEST)，无条件（不经位提取体）；ESI＝glEnable")
    iat_refs = {}
    for nm, slot in (("glEnable", 0x6F94E554), ("glDisable", 0x6F94E548)):
        refs = []
        for st, t in b.disp_hits(slot):
            refs.append((st, t))
        iat_refs[nm] = sorted(set(refs))
    A([st for st, _t in iat_refs["glEnable"]] == [0x6F0EA371, 0x6F0EA6D6, 0x6F0EA8E1, 0x6F0EA8F1, 0x6F0EA9D9, 0x6F0EAAB9, 0x6F0EAFF0, 0x6F0EB25E, 0x6F0EB2C3, 0x6F0EB315, 0x6F0F1318, 0x6F0F1B1D, 0x6F7729EC]
      and [st for st, _t in iat_refs["glDisable"]] == [0x6F0EA4AA, 0x6F0EA6DE, 0x6F0EA8EB, 0x6F0EA91E, 0x6F0EA978, 0x6F0EAAB3, 0x6F0EAFF8, 0x6F0EB267, 0x6F0EB297, 0x6F0EB303, 0x6F0EB333, 0x6F0F1740, 0x6F7729DA],
      "glEnable IAT 引用 13 站、glDisable IAT 引用 13 站（地址清单见断言）")
    A(not b.rel_xfers(0x6F7729EC) and not b.rel_xfers(0x6F7729DA), "glEnable／glDisable 导入转跳（0x6f7729ec／0x6f7729da）零直呼站")
    L.append("  glEnable IAT 0x6f94e554 引用站（13）：%s" % " ".join("0x%08x" % st for st, _t in iat_refs["glEnable"]))
    L.append("  glDisable IAT 0x6f94e548 引用站（13）：%s" % " ".join("0x%08x" % st for st, _t in iat_refs["glDisable"]))
    # 各调用站实参：按函数线性走查，跟踪「各寄存器最近一次装入的 IAT 函数」，call reg／call [IAT] 即按此归类；实参取最近一次 push
    def gl_calls(entry, span=0x4000):
        reg_iat, out, last_push = {}, [], None
        for a, _n, tt in b.func(entry, span):
            mn, _sp, ops = tt.partition(" ")
            dst = ops.split(",")[0]
            if mn == "mov":
                if "dword ptr [0x6f94" in ops:
                    reg_iat[dst] = iat.get(int(ops.split("[")[1].split("]")[0], 16), (None, None))[1]
                else:
                    reg_iat.pop(dst, None)
            elif mn == "push":
                last_push = tt
            elif mn == "call":
                callee = None
                if ops.startswith("dword ptr [0x6f94"):
                    callee = iat.get(int(ops.split("[")[1].split("]")[0], 16), (None, None))[1]
                elif ops in reg_iat:
                    callee = reg_iat[ops]
                if callee in ("glEnable", "glDisable"):
                    out.append((a, callee, last_push))
        return out

    def prev_push(site, back=40):
        """站点前最近一次 push：自 site−k 线性反汇编，取恰在 site 落指令起点的链里最后一条 push。"""
        for k in range(1, back + 1):
            s0 = site - k
            chain = [i for i in b.md.disasm(b.data[b.off(s0):b.off(site) + 8], s0) if i.address < site]
            if chain and sum(i.size for i in chain) + s0 == site:
                ps = ["push %s" % i.op_str for i in chain if i.mnemonic == "push"]
                if ps:
                    return ps[-1]
        return None

    calls = []
    all_refs = [(st, t) for nm in ("glEnable", "glDisable") for st, t in iat_refs[nm]]
    for entry in sorted(set([b.fstart(st) for st, _t in all_refs] + [b.entry_by_cc(st) for st, _t in all_refs])):
        calls.extend(gl_calls(entry))
    calls = sorted(set(calls))  # 同一函数可能被回扫成多个入口而走查多遍，去重
    direct_sites = sorted((st, "glEnable" if "0x6f94e554" in t else "glDisable") for st, t in all_refs if t.startswith("call dword ptr"))
    covered = set(a for a, _n2, _p in calls)
    # 走查未覆盖的直调站（所在函数线性解码提前终止）：以站点前局部解码补实参
    calls = sorted(set(calls) | set((st, nm, prev_push(st)) for st, nm in direct_sites if st not in covered))
    covered = set(a for a, _n2, _p in calls)
    reg_sites = sorted((st, nm) for nm in ("glEnable", "glDisable") for st, t in iat_refs[nm] if t.startswith("mov"))
    A(len(direct_sites) == 14 and all(st in covered for st, _nm in direct_sites) and len(reg_sites) == 10,
      "glEnable／glDisable 直调 IAT 站 %d 处全有记录；寄存器装入站 %d 处（其 call reg 站点由走查归类）；调用站合计 %d 条" % (
          len(direct_sites), len(reg_sites), len(calls)))
    L.append("  全部 glEnable／glDisable 调用站（%d；函数走查按寄存器最近的 IAT 装入归类；实参＝最近一次 push）：" % len(calls))
    L.append("    " + "；".join("%s@0x%08x=%s" % (nm, a, p_) for a, nm, p_ in calls))
    A(all(p_ != "push 0xb71" for _a, nm, p_ in calls if nm == "glDisable"), "glDisable 全站实参无一处为 0xb71")
    A([a for a, nm, p_ in calls if nm == "glEnable" and p_ == "push 0xb71"] == [0x6F0EA9A4], "glEnable(0xb71) 全 .text 唯一站＝0x6f0ea9a4（重放体尾）")
    nonimm = sorted((nm, a) for a, nm, p_ in calls if p_ is None or not p_.startswith("push 0x"))
    A(nonimm == [("glDisable", 0x6F0EA6DE), ("glDisable", 0x6F0EAFF8), ("glEnable", 0x6F0EA6D6), ("glEnable", 0x6F0EAFF0)],
      "非立即数实参站恰四：重放体灯环两站（0x6f0ea6d6／0x6f0ea6de，push [esp+8]＝GL_LIGHT0+i）／逐灯环两站（0x6f0eaff0／0x6f0eaff8，push eax＝灯号）")
    A(rp.get(0x6F0EA59D) == "mov eax, 0x4000" and rp.get(0x6F0EA6D0) == "push dword ptr [esp + 8]", "重放体灯环：EAX 初值 0x4000（GL_LIGHT0）逐灯递增后作为使能实参")
    lm = b.ins_map(0x6F0EAFD3, 0x30)
    A(lm.get(0x6F0EAFD3) == "mov eax, dword ptr [esp + 8]" and lm.get(0x6F0EAFEB) == "push eax" and lm.get(0x6F0EAFF0) == "call dword ptr [0x6f94e554]"
      and lm.get(0x6F0EAFF8) == "call dword ptr [0x6f94e548]", "逐灯环 FUN_6f0ead80：按镜像位对 glEnable／glDisable(灯号)")
    L.append("  FUN_6f0ea310（二维绘图前置）两站＝glEnable(0x8037)／glDisable(0xba1)，实参非 0xb71、不涉深度测试。")
    L.append("  使能实参枚举名（按 Windows SDK 10.0.19041.0 um/GL/gl.h 的 #define 逐值核对）：0x8037 POLYGON_OFFSET_FILL／0xba1 NORMALIZE／0xb50 LIGHTING／"
             "0xb60 FOG／0xb44 CULL_FACE／0xb71 DEPTH_TEST／0x4000 LIGHT0／0xde1 TEXTURE_2D／0xbe2 BLEND／0xbc0 ALPHA_TEST／0xc11 SCISSOR_TEST；0x900 GL_CW／0x901 GL_CCW。")
    A(not [h for h in b.find_all_text(b"\x68\x71\x0b\x00\x00") if h != 0x6F0EA99F], "GL_DEPTH_TEST 立即数全镜像唯一＝重放体 glEnable")
    A([s for s, _k in b.rel_xfers(0x6F0EA500)] == [0x6F0E78F2] and not b.ptrs(0x6F0EA500), "重放体 FUN_6f0ea500 直呼唯一 0x6f0e78f2、零函数指针引用")
    ci = b.ins_map(0x6F0E78B0, 0x60)
    A(ci.get(0x6F0E78B9) == "call dword ptr [0x6f94e820]" and ci.get(0x6F0E78E5) == "call dword ptr [0x6f94e52c]" and ci.get(0x6F0E78F2) == "call 0x6f0ea500",
      "上下文激活体 FUN_6f0e78b0：GetDC→建 GL 上下文→wglMakeCurrent→FUN_6f0ebb40→重放体")
    A(iat[0x6F94E820] == ("USER32.dll", "GetDC") and iat[0x6F94E52C] == ("OPENGL32.dll", "wglMakeCurrent"), "IAT 0x6f94e820=GetDC、0x6f94e52c=wglMakeCurrent")
    ctx_sites = sorted(s for s, _k in b.rel_xfers(0x6F0E78B0))
    A(ctx_sites == [0x6F0E7545, 0x6F0E76B9, 0x6F0E76DC, 0x6F0E7F90], "上下文激活体直呼四站＝0x6f0e7545／0x6f0e76b9／0x6f0e76dc／0x6f0e7f90")
    L.append("  ⇒ GL_DEPTH_TEST 只有「开」站：上下文每次激活（wglMakeCurrent 成功后）重放体无条件 glEnable；全 .text 无 glDisable(GL_DEPTH_TEST)；")
    L.append("    无逐屏／逐趟开关；与第 65 轮「有效态＝基态∧¬旗」的衔接＝状态机只切换深度比较（位 2→LEQUAL/ALWAYS）与深度写（位 3→glDepthMask），")
    L.append("    测试使能本身是上下文级常开量；UI 象限记录 0x1f 以「比较＝ALWAYS＋不写深度」达到等价于关的效果。")

    # ================= Q4 =================
    L.append("")
    L.append("G. Q4 基态位 6（0x40）读点与语义")
    d388 = b.disp_hits(0x388)
    dev388 = [(st, t) for st, t in d388 if 0x6F0E0000 <= st < 0x6F100000]
    bit6 = [(st, t) for st, t in d388 if "0x40" in t]
    L.append("  基态 [ctx+0x388] 设备带访问站（%d）：%s" % (len(dev388), "；".join("0x%08x %s" % h for h in dev388)))
    A([st for st, _t in bit6] == [0x6F0ECE4A, 0x6F0ED751, 0x6F0F0B04, 0x6F0F1019] and all(t.startswith("test byte ptr") for _st, t in bit6),
      "全 .text 对位移 0x388 且带 0x40 掩码的访问恰四站，全为 `test byte ptr [reg+0x388], 0x40`")
    A(not b.disp_hits(0x389) and not b.disp_hits(0x505), "位移 0x389／0x505（基态／影子第二字节的直接寻址形）全 .text 零命中")
    readers = sorted(set(b.fstart(st) for st, _t in dev388))
    L.append("  设备带内触达 [ctx+0x388] 的函数（%d）：%s" % (len(readers), " ".join("0x%08x" % f for f in readers)))
    A(readers == [0x6F0E3EE0, 0x6F0E57C0, 0x6F0E57E0, 0x6F0EAA60, 0x6F0ECDE0, 0x6F0ED510, 0x6F0EF940, 0x6F0F0A90, 0x6F0F1010],
      "触达函数恰九：基类构造／位读取体／位设置体／GL 差分体／D3D 清色体／D3D 投影体／D3D 差分体／GL 清色体／GL 投影体")
    A(b.fstart(0x6F0ECE4A) == 0x6F0ECDE0 and b.fstart(0x6F0ED751) == 0x6F0ED510, "D3D 侧两读点所在函数入口")
    p1010 = b.ins_map(0x6F0F1010, 0xF0)
    A(p1010.get(0x6F0F1019) == "test byte ptr [ecx + 0x388], 0x40" and p1010.get(0x6F0F106C) == "jne 0x6f0f10e0"
      and p1010.get(0x6F0F106E) == "ucomiss xmm0, dword ptr [0x6f950d8c]" and p1010.get(0x6F0F1076) == "test ah, 0x44" and p1010.get(0x6F0F1079) == "jnp 0x6f0f10e0"
      and p1010.get(0x6F0F10E0) == "push 0x1701" and p1010.get(0x6F0F10EF) == "call dword ptr [0x6f94e4c0]",
      "GL 投影装载体 FUN_6f0f1010：位 6 清零才进入缩放支（门＝m[15]≠1.0f）")
    smat = struct.unpack("<16f", b.bytes(0x6F95FE90, 64))
    A(all(abs(x - y) < 1e-7 for x, y in zip(smat, [0.2, 0, 0, 0, 0, 0.2, 0, 0, 0, 0, 0.2, 0, 0, 0, 0, 1.0])), "缩放常量阵 0x6f95fe90＝diag(0.2,0.2,0.2,1.0)")
    A(struct.unpack("<f", b.bytes(0x6F950D8C, 4))[0] == 1.0, "比较常量 [0x6f950d8c]＝1.0f")
    ex_cases = {}
    for bit6 in (1, 0):
        for lbl, m15 in (("one", 1.0), ("two", 2.0), ("nan", float("nan"))):
            m.w32(ctx + 0x388, 0x7F if bit6 else 0x3F)
            mat = m.alloc(64)
            m.wf(mat, *[float(x) for x in range(1, 16)] + [m15])
            cap.clear()
            m.call(0x6F0F1010, args=(mat,), ecx=ctx)
            ex_cases[(bit6, lbl)] = m.rf(cap["glLoadMatrixf"][0], 16)

    def scaled(Mx):
        return abs(Mx[0] - 0.2) < 1e-6

    A(all(not scaled(ex_cases[(1, x)]) for x in ("one", "two", "nan")) and scaled(ex_cases[(0, "two")]) and scaled(ex_cases[(0, "nan")])
      and not scaled(ex_cases[(0, "one")]), "FUN_6f0f1010 六格执行：位 6 置位恒原样；清零时 m[15]＝1.0 原样、m[15]＝2.0／NaN 乘 0.2 缩放")
    L.append("  GL 侧读点两处：①投影装载体 FUN_6f0f1010——位 6 清零 ∧ m[15]≠1.0f（含 NaN）时左乘 diag(0.2,0.2,0.2,1)（E-0254 事实C／E-0268 面③ 的缩放门）；")
    L.append("    ②清色体 FUN_6f0f0a90——位 6 清零时清屏色强制不透明红，置位取设备清色。D3D 侧同构两读点：FUN_6f0ed510（投影，同门）／FUN_6f0ecde0（清色）。")
    d751 = b.ins_map(0x6F0ED740, 0x40)
    A(d751.get(0x6F0ED751) == "test byte ptr [esi + 0x388], 0x40" and d751.get(0x6F0ED75E) == "ucomiss xmm7, xmm6" and d751.get(0x6F0ED765) == "jnp 0x6f0ed814",
      "D3D 投影体 FUN_6f0ed510：位 6 门＋同一 UCOMISS/TEST/JNP 比较式")
    d3 = b.ins_map(0x6F0ECE40, 0x20)
    A(d3.get(0x6F0ECE4A) == "test byte ptr [ebx + 0x388], 0x40" and d3.get(0x6F0ECE51) == "jne 0x6f0ecf44", "D3D 清色体 FUN_6f0ecde0：位 6 门")
    c090 = b.ins_map(0x6F0F0A90, 0x160)
    A(c090.get(0x6F0F0B04) == "test byte ptr [edi + 0x388], 0x40" and c090.get(0x6F0F0B1B) == "cmove eax, ecx" and c090.get(0x6F0F0B0B) == "mov ecx, 0xffff0000",
      "清色体位 6 门：test → cmove eax, 0xffff0000")
    A([s for s, _k in b.rel_xfers(0x6F0F0A90)] == [0x6F0EAA1E, 0x6F0F0E6D], "清色体直呼两站＝重放尾 0x6f0eaa1e／0x6f0f0e6d")
    ws388 = [st for st, t in dev388 if t.startswith("mov dword ptr [")]
    A(ws388 == [0x6F0E43D7, 0x6F0E5802], "基态写站仍恰两处：构造 0x7f／槽 37 设置体（第 65 轮结论复核）")
    L.append("  ⇒ 位 6 是功能位（「投影原样装载／清屏取设备清色」门），不是保留位；构造置 1 后无清零写方（写站仍只有构造与槽 37 设置体，")
    L.append("    槽 37 调用站无一位 6——第 65 轮事实㊼），故 GL/D3D 四读点终身走「置位」支：投影不缩放、清屏取设备清色。")

    # ================= Q5 =================
    L.append("")
    L.append("H. Q5 三层精灵帧显隐：FUN_6f2c2d10 调用方全集与「屏×显隐」")
    A(sorted(s for s, _k in b.rel_xfers(0x6F2C2D10)) == [0x6F2A7989, 0x6F2E27D9] and not b.ptrs(0x6F2C2D10), "FUN_6f2c2d10 直呼恰两站 0x6f2a7989／0x6f2e27d9，零函数指针引用")
    ctor = b.ins_map(0x6F2A793D, 0x60)
    A(ctor.get(0x6F2A795D) == "xor eax, eax" and ctor.get(0x6F2A797F) == "cmp byte ptr [0x6fbe55a8], al" and ctor.get(0x6F2A7985) == "sete al"
      and ctor.get(0x6F2A7988) == "push eax" and ctor.get(0x6F2A7989) == "call 0x6f2c2d10" and ctor.get(0x6F2A793D) == "mov dword ptr [esi + 0x1a0], 0x11",
      "构造体 FUN_6f2a78c0@0x6f2a7989：实参＝(DAT_6fbe55a8==0)")
    ex2790 = b.ins_map(0x6F2E2790, 0xD0)
    A(ex2790.get(0x6F2E2796) == "cmp dword ptr [0x6fb69028], 0x11" and ex2790.get(0x6F2E279D) == "je 0x6f2e284d" and ex2790.get(0x6F2E27C7) == "cmp dword ptr [0x6fb69028], 7"
      and ex2790.get(0x6F2E27CE) == "setne al" and ex2790.get(0x6F2E27D1) == "push eax" and ex2790.get(0x6F2E27D9) == "call 0x6f2c2d10",
      "退场族 FUN_6f2e2790@0x6f2e27d9：门＝当前屏≠0x11；实参＝(当前屏≠7)")
    tail = ld
    A(tail.get(0x6F2C3128) == "test edi, edi" and tail.get(0x6F2C312A) == "jne 0x6f2c3134" and tail.get(0x6F2C312C) == "call dword ptr [eax + 0xd0]"
      and tail.get(0x6F2C3134) == "call dword ptr [eax + 0xd4]" and tail.get(0x6F2C313E) == "jne 0x6f2c3120", "尾段循环：实参 0→三层各调槽52（隐），否则槽53（显）")
    A(b.fstart(0x6F2A7989) == 0x6F2A78C0, "0x6f2a7989 在 CGlueMgr 构造体 FUN_6f2a78c0 内")
    ss = b.func_bytes(0x6F2E6520)
    A(struct.pack("<I", 0x190) not in ss and struct.pack("<I", 0x194) not in ss and struct.pack("<I", 0x198) not in ss, "SetScreen FUN_6f2e6520 全函数体不含三层帧字段位移 0x190/0x194/0x198")
    A(struct.pack("<I", 0x6F2C2D10) not in ss, "SetScreen 不调 FUN_6f2c2d10")
    s11b = b.func_bytes(0x6F2D8110)
    A(struct.pack("<I", 0x6FB69028) not in s11b, "CGlueMgr 槽11 FUN_6f2d8110 全函数体不读屏枚举 DAT_6fb69028")
    d8110 = b.ins_map(0x6F2D8110, 0x1D0)
    A(d8110.get(0x6F2D811A) == "mov ecx, dword ptr [edi + 0x190]" and d8110.get(0x6F2D8120) == "test ecx, ecx" and d8110.get(0x6F2D8122) == "je 0x6f2d8292"
      and d8110.get(0x6F2D8131) == "call 0x6f185810" and d8110.get(0x6F2D8145) == "je 0x6f2d81e5" and d8110.get(0x6F2D8150) == "call 0x6f76f9b0"
      and d8110.get(0x6F2D8215) == "call 0x6f76f960",
      "CGlueMgr 槽11：唯一门＝[glue+0x190]≠0；FUN_6f185810(Background 帧内容)≠0→3D 支 FUN_6f76f9b0（0x6f2d8150）／==0→精灵支 FUN_6f76f960（0x6f2d8215）")
    # 其他写方：读 +0x190/0x194/0x198/0x19c 后邻近调显/隐虚调
    other = []
    for disp in (0x190, 0x194, 0x198, 0x19C):
        for st, t in b.disp_hits(disp):
            if not t.startswith("mov ") or t.split()[1].rstrip(",") not in REGS.values():
                continue
            seq = [(a, tt) for a, _n, tt in b.func(b.fstart(st)) if st <= a <= st + 64][:14]
            for a, tt in seq[1:]:
                if tt.startswith("call dword ptr [") and ("+ 0xd0]" in tt or "+ 0xd4]" in tt):
                    other.append((st, tt))
                    break
                if tt.startswith("call 0x6f09a320") or tt.startswith("call 0x6f09d450"):
                    other.append((st, tt))
                    break
    other = sorted(set(other))
    L.append("  「读 +0x190/0x194/0x198/0x19c 后 13 条指令内对其调槽52/53」全 .text 站点（%d）：%s" % (len(other), "；".join("0x%08x→%s" % h for h in other)))
    glue_getter_sites = set(s for s, _k in b.rel_xfers(0x6F2C0920))
    glue_vt = set(b.word(0x6F97C3F8 + 4 * i) for i in range(57))
    glue_objs = []
    for st, t in other:
        fn = b.fstart(st)
        base = t.split()[1].rstrip(",")
        seq = b.func(fn)
        # 基址寄存器的最近一次写入（站点之前）：若该写入取自 FUN_6f2c0920 的返回值（EAX）⇒ 站点作用于胶合单例
        last_w = None
        for i, (a, _n, tt) in enumerate(seq):
            if a >= st:
                break
            if tt.startswith("mov ") and tt.split()[1].rstrip(",") == base:
                prev_call = [x for _aa, _nn, x in seq[max(0, i - 4):i] if x.startswith("call")]
                last_w = (a, tt, prev_call[-1] if prev_call else "")
        glue_objs.append((st, fn, base, last_w, fn in glue_vt))
    for st, fn, base, last_w, in_vt in glue_objs:
        L.append("    站 0x%08x∈0x%08x：基址 %s 的最近写入＝0x%08x %s（前邻调用 %s）" % (st, fn, base, last_w[0], last_w[1], last_w[2] or "无") if last_w else
                 "    站 0x%08x∈0x%08x：基址 %s 函数内无显式写入（入口 this）" % (st, fn, base))
    A(all((last_w is None or last_w[2] != "call 0x6f2c0920") and not in_vt for _st, _fn, _b, last_w, in_vt in glue_objs),
      "上列 12 站的基址寄存器均非取自胶合单例 getter FUN_6f2c0920 的返回值（入口 this 或函数内自持对象），所在函数亦不在 CGlueMgr 虚表 ⇒ 均非对胶合三层帧的显隐写")
    ld430 = b.func(0x6F2BD430)
    A(any(a == 0x6F2BD449 and tt == "mov ebx, ecx" for a, _n, tt in ld430) and any(a == 0x6F2BD4E5 and tt == "mov dword ptr [ebx + 0x194], eax" for a, _n, tt in ld430)
      and any(a == 0x6F2BD452 and tt == "mov ecx, 0x6f984d90" for a, _n, tt in ld430) and b.cstr(0x6F984D90) == "LoadingBackground",
      "对照：CLoading 构造 FUN_6f2bd430 的 +0x194＝自有帧 LoadingBackground（0x6f2bd4e5 写入），其两站对它调槽53／槽52，与胶合 TopLeft 无关")
    A(b.fstart(0x6F29C51F) == 0x6F29C500, "对照：0x6f29c500（上列首站所在函数）另以 +0x1a0/+0x1a4/+0x1a8 为帧——CGlueMgr 的 +0x1a0 是构造写的整数字段 0x11")
    cde = b.ins_map(0x6F2CDE60, 0xA0)
    A(cde.get(0x6F2CDE78) == "mov ecx, dword ptr [esi + 0x190]" and cde.get(0x6F2CDE7E) == "call 0x6f0be360", "正控：CGlueMgr 方法 FUN_6f2cde60 读 [glue+0x190] 并调帧旗测试 FUN_6f0be360(帧,1)")
    L.append("  正控（CGlueMgr 侧触达三层帧字段的函数）：装载器 0x6f2c2d10／槽11 0x6f2d8110／FUN_6f2c3da0（层帧取址，零调用方）／FUN_6f2cde60（Background 帧旗测试）。")
    L.append("  ⇒ 三层帧的显隐只由 FUN_6f2c2d10 尾段改写：①CGlueMgr 构造时＝无 -loadfile 即显示、有则隐藏；②ScoreScreen 退场族 FUN_6f2e2790（E-0126）＝当前屏≠CampaignMenu(7) 则显示、否则隐藏。")
    L.append("    SetScreen 与各屏代码均不触三层帧 ⇒ 常规启动下三层在全部胶合屏保持显示（Title 0 与 MainMenu 2 无特殊地位）。")
    scr = [(b.cstr(b.word(0x6FB69040 + 12 * i)), b.word(0x6FB69040 + 12 * i + 4), b.word(0x6FB69040 + 12 * i + 8)) for i in range(24)]
    A([x[2] for x in scr] == list(range(0x11)) + [0xFFFFFFFF] * 7 and scr[0][0] == "Title" and scr[2][0] == "MainMenuFrame" and scr[3][0] == "OptionsMenu"
      and scr[7][0] == "CampaignMenu" and scr[0x10][0] == "BattleNetChatroom", "屏描述符表 0x6fb69040（24 条×12B {名,工厂,屏号}）：屏号 0..0x10 顺次、末 7 条 0xffffffff")
    L.append("  屏描述符表 0x6fb69040（24 条×12B {名,工厂,屏号}）：%s" % "；".join("%s(%d)" % (nm, sid) for nm, _f, sid in scr))
    if fdf_path and os.path.exists(fdf_path):
        ftxt = open(fdf_path, "rb").read()
        frames = fdf_frames(ftxt.decode("utf-8", "replace"))
        def _norm(a):
            return a.replace(" ", "").rstrip(",").upper()

        allpts = [fr for fr in frames if any(_norm(a) == "SETALLPOINTS" for a in fr["attrs"])]
        wide = [fr for fr in frames if any((a.upper().startswith("WIDTH") or a.upper().startswith("HEIGHT")) and attr_num(a) >= 0.9 for a in fr["attrs"])]
        L.append("  语料 %s（%dB sha256 %s）：帧记录 %d；SetAllPoints 帧＝%s；Width／Height≥0.9 的帧＝%s" % (
            os.path.basename(fdf_path), len(ftxt), hashlib.sha256(ftxt).hexdigest(), len(frames),
            "/".join("%s:%s" % (fr["type"], fr["name"]) for fr in allpts) or "无", "/".join("%s:%s" % (fr["type"], fr["name"]) for fr in wide) or "无"))
        A([fr["name"] for fr in allpts] == ["OptionsMenu", "OptionsControlLayer"] and [fr["type"] for fr in allpts] == ["FRAME", "FRAME"], "OptionsMenu.fdf：SetAllPoints 的两帧均为 FRAME 型（无底板属性）")
        A(not wide, "OptionsMenu.fdf：无 Width／Height≥0.9 的帧（最大的 OptionsConfirmDialog 宽 0.527＝对话框）")
        rootbk = [fr for fr in frames if any(a.upper().startswith("BACKDROPBACKGROUND") or a.upper().startswith("BACKDROPTILEBACKGROUND") for a in fr["attrs"])]
        L.append("    带底板背景属性的帧：%s" % ("/".join(fr["name"] or "?" for fr in rootbk) or "无"))
        A(all(fr["name"] not in ("OptionsMenu", "OptionsControlLayer") for fr in rootbk), "OptionsMenu／OptionsControlLayer 自身无底板背景属性")
        if tpl_path and os.path.exists(tpl_path):
            ttxt = open(tpl_path, "rb").read()
            frames_t = fdf_frames(ttxt.decode("utf-8", "replace"))
            sft = [fr for fr in frames_t if fr["name"] == "StandardFrameTemplate"]
            A(len(sft) == 1 and not any("BACKDROP" in a.upper() for a in sft[0]["attrs"]), "StandardTemplates.fdf（%dB）：StandardFrameTemplate 无任何 Backdrop 属性" % len(ttxt))
            L.append("    模板 StandardFrameTemplate（%dB sha256 %s）属性行：%s" % (len(ttxt), hashlib.sha256(ttxt).hexdigest(), " | ".join(sft[0]["attrs"]) if sft else "缺"))

    # ================= 语料朝向（可选） =================
    if install:
        K = _load("probe_e0302_keyrange_corpus")
        CDP = _load("probe_e0302_corner_death_pose")
        CAM = _load("probe_e0302_camera_emu")
        mpq_misc = _load("probe_e0130_mpq_effective")
        L.append("")
        L.append("I. 语料（文件数据域；引擎规则 FK＝ENG-P：xyzw 四元、枢轴差、T(−P) 蒙皮；相机 eye＝CAMS position＋KCTR(t)、target＋KTTR(t)；「视点前」＝w＞0）")
        try:
            arch = mpq_misc.Arch("War3Patch.mpq", 0, os.path.join(install, "War3Patch.mpq"))
            md, err = arch.read_file("UI\\MiscData.txt".encode())
            arch.close()
        except Exception as ex:  # noqa: BLE001
            md, err = None, repr(ex)
        A(md is not None, "读取 War3Patch.mpq!UI\\MiscData.txt（%s）" % (err or "ok"))
        if md is not None:
            misc = miscdata_sections(md)
            mz = misc["MenuZFog"]
            L.append("  MiscData.txt（%dB sha256 %s）[MenuZFog]：Style=%s Start=%s End=%s Density=%s Color=%s；[DefaultZFog]：%s" % (
                len(md), hashlib.sha256(md).hexdigest(), mz["Style"], mz["Start"], mz["End"], mz["Density"], mz["Color"],
                {k: misc["DefaultZFog"][k] for k in ("Style", "Start", "End", "Density", "Color")}))
            A(mz["Style"] == [0, 0] and mz["Start"] == [100, 0] and mz["End"] == [5500, 7000] and mz["Density"] == [1, 1]
              and mz["Color"] == [255, 11, 20, 11, 255, 178, 178, 204], "[MenuZFog] 两组值同 E-0304 事实㉗")
        for name, path_kind, step in (("MainMenu3D_exp", "persp", 2000), ("TopLeftPanel-Expansion", "ortho", 100), ("TopRightPanel-Expansion", "ortho", 100), ("WarCraftIIILogo_exp", "ortho", 50)):
            mdel = CDP.load_model(install, name)
            arch2, data = K.load(install, dict(K.MODELS)[name])
            mats = []
            gs = None
            cams = []
            for t, p in K.chunks(data):
                if t == "GEOS":
                    gs = parse_geos_full(K, p)
                elif t == "MTLS":
                    mats = K.parse_layers(p)
                elif t == "CAMS":
                    cams.extend(CAM.parse_cams(p))
            s0 = mdel["seqs"][0]
            st, en = s0["start"], s0["end"]
            times = sorted(set(list(range(0, en - st, step)) + [en - 1]))
            res = {gi: [] for gi in range(len(gs))}
            pts0 = None
            front_max = {}
            backvis_max = {}
            for t in times:
                ta = st + t
                world = CDP.pose_world(mdel["nodes"], mdel["by_id"], "engp", ta, ta, st, en, mdel["glbs"], "xyzw", pivots=mdel["pivots"])
                vis = set(CDP.visible_at(mdel, ta))
                pts = CDP.skinned_piv(mdel["geos"], mdel["verts"], world, range(len(gs)), mdel["pivots"])
                if t == 0:
                    pts0 = (pts, vis)
                c = cams[0] if cams else None
                eye_c = None
                if path_kind == "persp":
                    # 相机＝CAMS position＋KCTR(t)（引擎采样规则 eng_sample）；朝向判别＝右手叉积法向对视点（与相机后方 w<0 的顶点无关）
                    eye_c = list(c["position"])
                    if "KCTR" in c["tracks"]:
                        lt, gq, keys = c["tracks"]["KCTR"]
                        v, ap = CDP.eng_sample("KGTR", (lt, gq, keys), st, en, ta, ta, mdel["glbs"], (0.0, 0.0, 0.0))
                        if ap and v is not None:
                            eye_c = [eye_c[i] + v[i] for i in range(3)]
                    # 视点前方判别（w＞0 ⇔ dot(q−eye, f)＞0，f＝normalize(target＋KTTR(t)−eye)；与 up／侧滚无关）
                    at_c = list(c["target"])
                    if "KTTR" in c["tracks"]:
                        lt, gq, keys = c["tracks"]["KTTR"]
                        v, ap = CDP.eng_sample("KGTR", (lt, gq, keys), st, en, ta, ta, mdel["glbs"], (0.0, 0.0, 0.0))
                        if ap and v is not None:
                            at_c = [at_c[i] + v[i] for i in range(3)]
                    f_c = v_norm(v_sub(at_c, eye_c))
                for gi in range(len(gs)):
                    if gi not in vis:
                        res[gi].append(None)
                        continue
                    idx = gs[gi]["pvtx"]
                    P = pts[gi]
                    if path_kind == "persp":
                        # 背面三角形里三顶点均在视点前者＝开 CULL 才会被剔除、否则可光栅化的三角形（全程累计最大单时刻数）
                        nf_v = sum(1 for q in P if v_dot(v_sub(q, eye_c), f_c) > 0)
                        front_max[gi] = max(front_max.get(gi, 0), nf_v)
                        nb_vis = 0
                        for k in range(0, len(idx), 3):
                            a_, b_, c_ = idx[k], idx[k + 1], idx[k + 2]
                            va, vb, vc = P[a_], P[b_], P[c_]
                            if v_dot(v_cross(v_sub(vb, va), v_sub(vc, va)), v_sub(eye_c, va)) < 0 \
                                    and all(v_dot(v_sub(q, eye_c), f_c) > 0 for q in (va, vb, vc)):
                                nb_vis += 1
                        backvis_max[gi] = max(backvis_max.get(gi, 0), nb_vis)
                    f = bb = zz = 0
                    for k in range(0, len(idx), 3):
                        a_, b_, c_ = idx[k], idx[k + 1], idx[k + 2]
                        va, vb, vc = P[a_], P[b_], P[c_]
                        g = v_cross(v_sub(vb, va), v_sub(vc, va))
                        s_ = v_dot(g, v_sub(eye_c, va)) if path_kind == "persp" else g[2]
                        if s_ > 0:
                            f += 1
                        elif s_ < 0:
                            bb += 1
                        else:
                            zz += 1
                    res[gi].append((f, bb, zz))
            L.append("  %s [%s] SEQS[0]=%s[%d,%d) GEOS=%d 材质=%d 相机=%s 采样 %d 时刻（步长 %d ms）" % (
                name, arch2, s0["name"], st, en, len(gs), len(mats), "/".join(cc["name"] for cc in cams) or "无（正交路）", len(times), step))
            # t=0 视锥统计（透视路；引擎视图／投影上传矩阵；aspect＝800/600 帧 rect 宽/高，E-0295 增补注记五）：相机前方（w＞0）顶点数与其中在屏（|x|,|y|≤1）数
            frust = {}
            if path_kind == "persp" and pts0:
                p0, v0_ = pts0
                for gi in v0_:
                    nfront = onscreen = 0
                    for q in p0[gi]:
                        c4 = mul4(PG, mul4(MG, [q[0], q[1], q[2], 1.0]))
                        if c4[3] > 0:
                            nfront += 1
                            if abs(c4[0] / c4[3]) <= 1.0 and abs(c4[1] / c4[3]) <= 1.0:
                                onscreen += 1
                    frust[gi] = (nfront, len(p0[gi]), onscreen)
            for gi in sorted(res):
                rows = res[gi]
                lay = mats[gs[gi]["mat"]]
                twosided = bool(lay["shading"] & 0x10)
                if all(r is None for r in rows):
                    L.append("    gs[%2d] 采样时刻 alpha 全≤0（不可见）filter=%d shading=0x%x" % (gi, lay["filter"], lay["shading"]))
                    continue
                vr = [r for r in rows if r is not None]
                if not any(r[0] + r[1] for r in vr):
                    L.append("    gs[%2d] 可见样本内全部三角形退化（叉积为 0）filter=%d shading=0x%x" % (gi, lay["filter"], lay["shading"]))
                    continue
                fr = [r[0] / (r[0] + r[1]) for r in vr if r[0] + r[1]]
                zeros = sum(r[2] for r in vr)
                extra = ("  [t0 相机前方 w＞0 顶点 %d／%d，其中 |x|,|y|≤1 的 %d；全程采样 相机前方顶点 max %d、视点前背面三角形 max %d]"
                         % (frust[gi] + (front_max.get(gi, 0), backvis_max.get(gi, 0)))) if gi in frust else ""
                L.append("    gs[%2d] 三角形 %5d filter=%d shading=0x%-3x %s 可见样本 %2d/%2d 正面占比 min=%.3f max=%.3f t0=%.3f%s%s" % (
                    gi, len(gs[gi]["pvtx"]) // 3, lay["filter"], lay["shading"], "TwoSided(剔除关)" if twosided else "单面          ",
                    len(vr), len(rows), min(fr), max(fr), fr[0], ("  [退化三角形 %d]" % zeros) if zeros else "", extra))
            back_all = [gi for gi in res if any(r is not None and r[0] + r[1] for r in res[gi]) and all((r is None) or (r[0] == 0) for r in res[gi])]
            L.append("    全程全背面（CULL 开后整面剔除）的可见件：%s" % (back_all or "无"))
            if path_kind == "persp" and back_all:
                L.append("    全程全背面件的全程采样统计（%d 时刻）：%s" % (len(times), "；".join(
                    "gs%d 相机前方顶点 max %d／%d、视点前背面三角形 max %d／%d" % (gi, front_max.get(gi, 0), len(pts0[0][gi]), backvis_max.get(gi, 0), len(gs[gi]["pvtx"]) // 3)
                    for gi in back_all)))
                L.append("    单面可见件里「视点前背面三角形」单时刻 max＞0 的件：%s" % ([gi for gi in sorted(backvis_max) if backvis_max[gi] > 0 and not (mats[gs[gi]["mat"]]["shading"] & 0x10)] or "无"))
            vis_front_1 = [gi for gi in res if any(r is not None and r[0] + r[1] for r in res[gi]) and all((r is None) or (r[0] + r[1] == 0) or (r[0] > 0 and r[1] == 0) for r in res[gi])]
            L.append("    可见样本内全程全正面的件：%s" % (vis_front_1 or "无"))
            if name == "MainMenu3D_exp":
                A(len(gs) == 18 and len(cams) == 1, "MainMenu3D_exp：18 几何集、1 相机")
                w2 = [r[0] / (r[0] + r[1]) for r in res[2] if r is not None and r[0] + r[1]]
                A(back_all == [12, 13] and all(x in vis_front_1 for x in (6, 7, 14)) and min(w2) >= 0.98,
                  "MainMenu3D_exp：全程全背面件＝{12,13}；天穹 14／加色 6、7 全程全正面；水面 2 正面占比 min=%.3f" % min(w2))
                A(front_max.get(12) == 0 and front_max.get(13) == 0 and backvis_max.get(12) == 0 and backvis_max.get(13) == 0,
                  "MainMenu3D_exp：gs12／gs13 全程采样（%d 时刻）各 4 顶点均在视点处或之后（相机前方顶点 max 0、视点前背面三角形 0）⇒ 不上屏" % len(times))
                cull_touch = [gi for gi in sorted(backvis_max) if backvis_max[gi] > 0 and not (mats[gs[gi]["mat"]]["shading"] & 0x10)]
                A(cull_touch == [0, 1, 2, 3, 4, 5, 10, 11, 16, 17],
                  "MainMenu3D_exp：单面可见件里含「视点前背面三角形」的件＝gs0/1/2/3/4/5/10/11/16/17（开 CULL 后这些件的背面三角形不再提交）；gs6/7/14 全正面")
            if name.startswith("Top"):
                A(not back_all, "%s：无全程全背面件" % name)
            if name == "WarCraftIIILogo_exp":
                widx = gs[0]["pvtx"]
                Vb = gs[0]["verts"]
                gv = v_cross(v_sub(Vb[3 * widx[1]:3 * widx[1] + 3], Vb[3 * widx[0]:3 * widx[0] + 3]), v_sub(Vb[3 * widx[2]:3 * widx[2] + 3], Vb[3 * widx[0]:3 * widx[0] + 3]))
                A(gv[2] > 0, "Logo 绑定姿态绕序法向 z 分量＞0（正交路正面）")
            nrm_agree = {}
            for gi in range(len(gs)):
                idx = gs[gi]["pvtx"]
                Vv = gs[gi]["verts"]
                Nn = gs[gi]["norms"]
                ag = dis = 0
                for k in range(0, len(idx), 3):
                    a_, b_, c_ = idx[k], idx[k + 1], idx[k + 2]
                    g = v_cross(v_sub(Vv[3 * b_:3 * b_ + 3], Vv[3 * a_:3 * a_ + 3]), v_sub(Vv[3 * c_:3 * c_ + 3], Vv[3 * a_:3 * a_ + 3]))
                    nn = [Nn[3 * a_ + j] + Nn[3 * b_ + j] + Nn[3 * c_ + j] for j in range(3)]
                    s = v_dot(g, nn)
                    if abs(s) <= 1e-9 * max(1.0, v_dot(g, g)):
                        continue
                    if s > 0:
                        ag += 1
                    else:
                        dis += 1
                nrm_agree[gi] = (ag, dis)
            tot_ag = sum(a for a, _d in nrm_agree.values())
            tot_dis = sum(d for _a, d in nrm_agree.values())
            L.append("    绕序法向 vs 存储顶点法线（绑定姿态）：同向三角形 %d、反向 %d ⇒ 语料正面＝法线一侧（右手叉积口径）" % (tot_ag, tot_dis))
            A(tot_dis * 20 <= tot_ag, "%s：反向三角形占比 ≤5%%" % name)

    # ================= 结论／未决 =================
    L.append("")
    L.append("J. 结论／契约／未决")
    L.append("  Q1：装载器尾段无「Color 偏好」——是 [MenuZFog] 的 Color（态 0）与 Density／Start／End（态 2／3／4）写入 CFog，挂到 Background 帧（CSpriteFrame）的环境效果链；")
    L.append("      施加链＝Background 帧槽11（FUN_6f0a3680→施加体→走查体→转跳体→CFog 槽 3→雾设置包装→设备槽 36）先于本帧槽12 的模型批绘制，槽13 还原后于它。")
    L.append("      残差相容性：该链与第 67 轮已消费的雾是同一对象，不存在独立于雾的色通道 ⇒ 候选②不构成残差来源（不相容→销案）。")
    L.append("      时序：静态序与运行期读数（E-0304 ㉘：模型批样本雾＝MenuZFog、UI 象限＝DefaultZFog）相容；角层帧各自三元组画在还原之后或之前，均不受 MenuZFog 作用。")
    L.append("  Q2：CULL 承载契约——引擎不配置绕序：正面＝NDC 逆时针（GL 缺省 CCW），剔除面＝背面；透视相机路正面 ⇔ dot(g,eye−v0)＞0，")
    L.append("      正交恒等路正面 ⇔ g_z＞0；剔除使能＝基态位 4 ∧ ¬旗位 4。语料：背景模型全程全背面件仅 gs12／gs13（grad1×2，全程采样均在视点后、不上屏），")
    L.append("      其余单面件 gs0/1/2/3/4/5/10/11/16/17 含视点前背面三角形（开 CULL 后不再提交）、gs6/7/14 全正面；角层可见件与 Logo 全正面；")
    L.append("      产品侧注记：wgpu `FrontFace` 的坐标空间口径（NDC y 向上／帧缓冲 y 向下）须由写码窗以数值验收向量钉死，")
    L.append("      本档不替产品选枚举值；验收向量＝D 节两条三角形（法向朝视点者存活、背离者被剔除）。")
    L.append("  Q3：GL_DEPTH_TEST 只有重放体的无条件 glEnable（上下文每次激活），无关站、无逐屏逐趟切换；")
    L.append("      UI 象限靠记录 0x1f 的 ALWAYS＋不写深度取得等价效果。")
    L.append("  Q4：位 6＝「投影原样装载／清屏取设备清色」门（GL、D3D 各两读点），构造置 1、终身不变；产品无需承载。")
    L.append("  Q5：三层帧显隐仅两站——构造（无 -loadfile→显）与退场族（当前屏≠7→显）；其余屏代码不触 ⇒ 全部胶合屏显示；")
    L.append("      选项页 FDF 无满屏不透明底板 ⇒ 原版选项页背景即 3D 背景层＋角层。产品 MODEL_BG_SCREENS=[0,2] 为承载差。")
    L.append("  Q6：槽带条目 +0x04 的逐层写方＝FUN_6f13ca00 逐层循环尾段 0x6f13cbb7（E-0304 未决⑫ 闭）；旗式与首 dword 见 E 节；")
    L.append("      运行期记录 0x10 的来源＝层 shading 位 4（TwoSided）。")
    L.append("  未决（沿留/新登）：①背景模型进带的两条候选提交站（CGlueMgr 槽11 收集体／Background 帧槽12 预步）与子链序未逐——静态序与运行期读数相容")
    L.append("        要求背景模型由 Background 帧自身槽12 提交、或 Background 先于其它 CSpriteFrame 子帧冲刷（可选运行期复核配方：读 [glue+0x190] 帧 +0x124/+0x108、")
    L.append("        CFog 存现场块 +0xc0..+0xd0、设备雾期望块与 [ctx+0x228]）；②E-0166 未决⑦ TFT 门槽52 极性与逐趟带排序指针表 DAT_6fbc6be8（运行期配方，只登记不执行）；")
    L.append("        ③D3D 派生体的绕序与剔除面（未逐）；④角层帧路投影 z 域 [−500,+500]（FUN_6f190000）与合成层遍历站 [0,500]（E-0216④）的叠加关系（消费侧勘正候选，未逐）。")
    L.append("")
    L.append("K. 断言清单（%d 条）" % len(asserts))
    for v, msg in asserts:
        L.append("  [%s] %s" % ("PASS" if v else "FAIL", msg))
    text = "\n".join(L) + "\n"
    ok = all(v for v, _m in asserts)
    n_ok = sum(1 for v, _m in asserts if v)
    verdict = "-- 断言 %d/%d %s；digest %s\n" % (n_ok, len(asserts), "PASS" if ok else "FAIL", hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    if summary_mode:
        sys.stdout.write(text + verdict)
    else:
        print("asserts %d/%d %s" % (n_ok, len(asserts), "PASS" if ok else "FAIL"))
        for v, msg in asserts:
            if not v:
                print("  [FAIL] %s" % msg)
    sys.exit(0 if ok else 1)


main()
