# e0303_devstate_polarity_extract.py -- E-0303 事实⑭极性勘误摘要生成器（v1，2026-11-28 菜单台账第 65 轮）
#   零桥（capstone 直读盘面 Game.dll），零 REA job。从盘面字节独立钉定 CGxDeviceOpenGl 渲染态机：
#   基态掩码 [ctx+0x388]（槽 37 设置器 FUN_6f0e57e0，基类构造 FUN_6f0e3ee0 置 0x7f）与材质记录
#   [ctx+0x38c..]（槽 38 暂存体 FUN_6f0e5840，模型路喂槽条目 +4 起 0x14 字节）的**合成式＝基态 ∧ ¬记录首 dword**，
#   差分体 FUN_6f0eaa60「位有变化才发射」、深度写镜像 [ctx+0x574]、基态掩码写方全集（槽 37 调用站 11 处逐站分类、
#   设备基态位只经全局包装 FUN_6f0e3480 改位 0）。
#   结论＝事实⑭「旗 0 ⇒ DepthFunc ALWAYS／DepthMask 关／CULL 关」为绝对映射直推的误读：槽条目 +0x04 是
#   **关闭掩码**，旗 0＝零覆盖＝走基态。--summary 输出确定性摘要；无参跑断言门。
# 用法：python -I e0303_devstate_polarity_extract.py <Game.dll> [--summary]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

OGL_VFT = 0x6F95D960       # CGxDeviceOpenGl vftable（E-0106 §⑪ 在库）
IAT_DEPTHFUNC = 0x6F94E540
IAT_DEPTHMASK = 0x6F94E544
IAT_GLENABLE = 0x6F94E554
IAT_GLDISABLE = 0x6F94E548
IAT_QSORT = 0x6F94E42C
DEV_SINGLETON = 0x6FBC5420  # 设备单例指针（FUN_6f0e3480/FUN_6f0e34b0 取）
REGS = {0: "eax", 1: "ecx", 2: "edx", 3: "ebx", 6: "esi", 7: "edi"}


class Bin:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        self.sha256 = hashlib.sha256(d).hexdigest()
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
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

    def ins_map(self, va, n):
        """{地址: 'mnemonic op_str'}（入口起线性反汇编 n 字节）。"""
        o = self.off(va)
        return {i.address: "%s %s" % (i.mnemonic, i.op_str) for i in self.md.disasm(self.data[o:o + n], va)}

    def text_blob(self):
        name, sva, vsize, raw, rsize = self.text
        return sva, self.data[raw:raw + min(vsize, rsize)]

    def find_all(self, pattern):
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
        """全映像（各节原始字节）内的字节串命中 VA 列表。"""
        hits = []
        for name, sva, vsize, raw, rsize in self.secs:
            blob = self.data[raw:raw + rsize]
            o = 0
            while True:
                i = blob.find(pattern, o)
                if i < 0:
                    break
                hits.append(sva + i)
                o = i + 1
        return sorted(hits)

    def rel_xfers(self, target):
        """.text 内 E8/E9 rel32 指向 target 的站点 [(VA, 'call'|'jmp')]。"""
        sva, blob = self.text_blob()
        out = []
        for j in range(len(blob) - 5):
            if blob[j] in (0xE8, 0xE9):
                if sva + j + 5 + struct.unpack_from("<i", blob, j + 1)[0] == target:
                    out.append((sva + j, "call" if blob[j] == 0xE8 else "jmp"))
        return out

    def mem_writes(self, disp):
        """写 dword [reg+disp32] 的站点：89 /r（mov r/m32,r32）与 C7 /0（mov r/m32,imm32），mod=10。"""
        out = []
        pat = struct.pack("<I", disp)
        for h in self.find_all(pat):
            st = h - 2
            if st < 0:
                continue
            op, modrm = self.data[self.off(st)], self.data[self.off(st) + 1]
            if op == 0x89 and (modrm & 0xC0) == 0x80 and (modrm & 7) not in (4, 5):
                m = self.ins_map(st, 6)
                out.append((st, m.get(st, "?")))
            if op == 0xC7 and (modrm & 0xC0) == 0x80 and (modrm & 0x38) == 0 and (modrm & 7) not in (4, 5):
                imm = struct.unpack_from("<I", self.data, self.off(st) + 6)[0]
                out.append((st, "mov dword ptr [%s + 0x%x], 0x%x" % (REGS.get(modrm & 7, "?"), disp, imm)))
        return sorted(set(out))

    def vt_call_sites(self, off):
        """`call dword ptr [reg+off]`（FF /2，mod=10）站点。"""
        out = []
        for h in self.find_all(struct.pack("<I", off)):
            st = h - 2
            if st >= 0:
                op, modrm = self.data[self.off(st)], self.data[self.off(st) + 1]
                if op == 0xFF and (modrm & 0xC0) == 0x80 and ((modrm >> 3) & 7) == 2 and (modrm & 7) not in (4, 5):
                    out.append((st, REGS.get(modrm & 7, "?")))
        return sorted(set(out))

    def dec_before(self, site, nback=48):
        """站点前对齐落点在 site 的指令序列（多起点试探取最长）。"""
        best = []
        for back in range(3, nback):
            sc = site - back
            if sc < self.text[1]:
                break
            ins = list(self.md.disasm(self.data[self.off(sc):self.off(site) + 6], sc))
            if ins and ins[-1].address == site and ins[-1].mnemonic == "call":
                if len(ins) > len(best):
                    best = ins
        return best

    def iat_name(self, slot):
        rva, _ = self.imp_dir
        i = 0
        while True:
            desc = rva + 20 * i
            olt, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", self.data, self.off(self.base + desc))
            if name_rva == 0:
                break
            thunk = olt or ft
            j = 0
            while True:
                v = self.word(self.base + thunk + 4 * j)
                if v == 0:
                    break
                if self.base + ft + 4 * j == slot:
                    return self.cstr(self.base + v + 2)
                j += 1
            i += 1
        return None

    def cstr(self, va):
        o = self.off(va)
        return self.data[o:self.data.index(b"\0", o)].decode("ascii", "replace")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    summary_mode = "--summary" in sys.argv[1:]
    b = Bin(args[0])
    d = b.data
    e = struct.unpack_from("<I", d, 0x3C)[0]
    b.imp_dir = (struct.unpack_from("<I", d, e + 24 + 96 + 8)[0], 0)  # PE32 DataDirectory[1] = import
    asserts = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))

    lines = ["# E-0303 事实⑭极性勘误·CGxDeviceOpenGl 渲染态机摘要（零桥 v1）", ""]
    lines.append("A. 目标身份")
    lines.append("  Game.dll sha256 = %s" % b.sha256)
    A(b.sha256 == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "Game.dll sha256 逐位符")
    A(b.base == 0x6F000000, "ImageBase=0x6f000000")
    for slot, want in [(IAT_DEPTHFUNC, "glDepthFunc"), (IAT_DEPTHMASK, "glDepthMask"),
                       (IAT_GLENABLE, "glEnable"), (IAT_GLDISABLE, "glDisable"), (IAT_QSORT, "qsort")]:
        got = b.iat_name(slot)
        lines.append("  IAT 0x%08x = %s" % (slot, got))
        A(got == want, "IAT 0x%08x=%s" % (slot, want))

    # ---- B. vtable 槽 ----
    lines.append("")
    lines.append("B. CGxDeviceOpenGl vftable@0x%08x" % OGL_VFT)
    A(b.word(OGL_VFT + 0x94) == 0x6F0E57E0, "槽37 (vt+0x94)=FUN_6f0e57e0 基态位设置器")
    A(b.word(OGL_VFT + 0x98) == 0x6F0E5840, "槽38 (vt+0x98)=FUN_6f0e5840 材质记录暂存体")
    lines.append("  槽37 (vt+0x94) = 0x6f0e57e0   槽38 (vt+0x98) = 0x6f0e5840")

    # ---- C. 位读取/设置/暂存 ----
    lines.append("")
    lines.append("C. 基态位读取体 FUN_6f0e57c0／设置体 FUN_6f0e57e0（槽 37）／记录暂存体 FUN_6f0e5840（槽 38）")
    g = b.ins_map(0x6F0E57C0, 0x20)
    A(g.get(0x6F0E57C3) == "mov eax, dword ptr [ecx + 0x388]", "57c0: 读 [ctx+0x388]")
    A(g.get(0x6F0E57D1) == "shl edx, cl", "57c0: 1<<bit")
    lines.append("  FUN_6f0e57c0(ctx, bit) = ([ctx+0x388] >> bit) & 1")
    s = b.ins_map(0x6F0E57E0, 0x30)
    A(s.get(0x6F0E57FA) == "and edx, dword ptr [esi + 0x388]", "57e0: 清位")
    A(s.get(0x6F0E5800) == "or edx, eax", "57e0: 置位值")
    A(s.get(0x6F0E5802) == "mov dword ptr [esi + 0x388], edx", "57e0: 写回 [ctx+0x388]")
    lines.append("  FUN_6f0e57e0(ctx, bit, val) = [ctx+0x388] = ([ctx+0x388] & ~(1<<bit)) | ((val&1)<<bit)")
    st = b.ins_map(0x6F0E5840, 0x70)
    A(st.get(0x6F0E584F) == "movdqu xmm0, xmmword ptr [edx]", "5840: 读记录前 16B")
    A(st.get(0x6F0E5853) == "lea eax, [edi + 0x38c]", "5840: 目的 [ctx+0x38c]")
    A(st.get(0x6F0E5868) == "movq qword ptr [eax + 0x10], xmm0", "5840: 记录共 0x14 字节（16B＋8B，溢出 4B 属下一域）")
    A(st.get(0x6F0E5862) == "lea edx, [edi + 0x508]", "5840: 影子 [ctx+0x508]")
    lines.append("  FUN_6f0e5840(ctx, rec) = memcpy([ctx+0x38c], rec, 0x14)；与影子 [ctx+0x508] 逐 dword 比对置脏 [ctx+0x520]")

    # ---- D. 合成式 ----
    lines.append("")
    lines.append("D. 合成式：位提取 FUN_6f0ea2a0／抽取体 FUN_6f0eb3c0／差分体 FUN_6f0eaa60")
    x = b.ins_map(0x6F0EA2A0, 0x20)
    A(x.get(0x6F0EA2AE) == "not edx", "ea2a0: ~EDX")
    A(x.get(0x6F0EA2B2) == "and eax, edx", "ea2a0: & ~EDX")
    A(x.get(0x6F0EA2B4) == "and eax, esi", "ea2a0: & ECX")
    lines.append("  FUN_6f0ea2a0: (1<<bit & ~EDX & ECX) != 0   —— ECX=置位源，EDX=清除源")
    q = b.ins_map(0x6F0EB3C0, 0x40)
    A(q.get(0x6F0EB3C8) == "mov ebx, edx", "eb3c0: 存影子前 dword")
    A(q.get(0x6F0EB3CA) == "mov edx, dword ptr [ebp + 8]", "eb3c0: 首调 EDX=新记录首 dword")
    A(q.get(0x6F0EB3E4) == "mov dword ptr [ecx], eax", "eb3c0: *out=位值")
    A(q.get(0x6F0EB3E6) == "mov ecx, ebx", "eb3c0: 次调 ECX=影子前 dword")
    A(q.get(0x6F0EB3DA) == "mov edx, dword ptr [ebp + 0xc]", "eb3c0: 次调 EDX=旧记录首 dword")
    A(q.get(0x6F0EB3F2) == "setne cl", "eb3c0: 返回=两位不同")
    lines.append("  FUN_6f0eb3c0(新记录首dword, 旧记录首dword, bit, &v)：ECX=[ctx+0x388] 基态、EDX 隐参")
    lines.append("    v = bit([ctx+0x388]) & ~bit(新记录首dword)；返回 v != bit([ctx+0x504]) & ~bit(旧记录首dword)")
    f = b.ins_map(0x6F0EAA60, 0x1D0)
    A(f.get(0x6F0EAA67) == "mov eax, dword ptr [esi + 0x388]" and f.get(0x6F0EAA6D) == "cmp eax, dword ptr [esi + 0x504]",
      "eaa60: 基态对影子 [0x388] vs [0x504]")
    A(f.get(0x6F0EAA75) == "mov eax, dword ptr [esi + 0x38c]" and f.get(0x6F0EAA7B) == "cmp eax, dword ptr [esi + 0x508]",
      "eaa60: 记录对影子 [0x38c] vs [0x508]")
    for bit, addr_ecx, addr_pushbit, addr_pushold, addr_pushnew, addr_call in [
        (0, 0x6F0EAA90, None, 0x6F0EAA9B, 0x6F0EAAA8, 0x6F0EAAAE),
        (1, 0x6F0EAADD, 0x6F0EAAE4, 0x6F0EAAE6, 0x6F0EAAEC, 0x6F0EAAF2),
        (2, 0x6F0EAB1E, 0x6F0EAB25, 0x6F0EAB27, 0x6F0EAB2D, 0x6F0EAB33),
        (3, 0x6F0EAB5B, 0x6F0EAB62, 0x6F0EAB64, 0x6F0EAB6A, None),
    ]:
        A(f.get(addr_ecx) == "mov ecx, dword ptr [esi + 0x388]", "eaa60: bit%d 首调 ECX=[ctx+0x388]" % bit)
        A(f.get(addr_pushold) == "push dword ptr [esi + 0x508]" and f.get(addr_pushnew) == "push dword ptr [esi + 0x38c]",
          "eaa60: bit%d 实参 旧=[0x508] 新=[0x38c]" % bit)
        if addr_pushbit is not None:
            A(f.get(addr_pushbit) == "push %d" % bit, "eaa60: bit%d 位号" % bit)
    A(f.get(0x6F0EAB38) == "test eax, eax" and f.get(0x6F0EAB3A) == "je 0x6f0eab52", "eaa60: bit2 有变化才发射")
    A(f.get(0x6F0EAB44) == "lea eax, [eax*4 + 0x203]" and f.get(0x6F0EAB4C) == "call dword ptr [0x6f94e540]",
      "eaa60: glDepthFunc(v ? 0x203 LEQUAL : 0x207 ALWAYS)")
    lines.append("  FUN_6f0eaa60(ctx)：[0x388]/[0x38c] 对影子 [0x504]/[0x508] 任一不同 ⇒ 逐位 bit0..4 取变化")
    lines.append("    位值 v = bit([ctx+0x388]) ∧ ¬bit([ctx+0x38c])；**仅当 v≠影子位值才发射**：")
    lines.append("    bit0→GL_LIGHTING、bit1→GL_FOG(值再经 FUN_6f0ea2d0 偏好门)、bit2→glDepthFunc(v?LEQUAL:ALWAYS)、")
    lines.append("    bit3→FUN_6f0ea4d0(v)、bit4→GL_CULL_FACE")
    dm = b.ins_map(0x6F0EA4D0, 0x30)
    A(dm.get(0x6F0EA4DB) == "mov esi, dword ptr [ebx + 0x574]" and dm.get(0x6F0EA4E6) == "call dword ptr [0x6f94e544]"
      and dm.get(0x6F0EA4EC) == "mov dword ptr [ebx + 0x574], edi", "ea4d0: v≠镜像[ctx+0x574] 才 glDepthMask(v)")
    lines.append("  FUN_6f0ea4d0(ctx, v) = if v != [ctx+0x574] { glDepthMask(v); [ctx+0x574]=v }")

    # ---- E. 初值 ----
    lines.append("")
    lines.append("E. 初值：基类构造 FUN_6f0e3ee0／OGL 构造 FUN_6f0e8630／初始状态重放 FUN_6f0ea500")
    bc = b.ins_map(0x6F0E3EE0, 0x560)
    A(bc.get(0x6F0E43D7) == "mov dword ptr [esi + 0x388], 0x7f", "3ee0: [ctx+0x388]=0x7f")
    A(bc.get(0x6F0E43E3) == "mov dword ptr [esi + 0x504], 0x7f", "3ee0: [ctx+0x504]=0x7f")
    ctor_blob = d[b.off(0x6F0E3EE0):b.off(0x6F0E442D)]
    for disp in (0x38C, 0x390, 0x394, 0x398, 0x39C, 0x508, 0x50C, 0x510, 0x514, 0x518, 0x51C):
        A(struct.pack("<I", disp) not in ctor_blob, "3ee0: 体内无 +0x%x 位移（记录域/记录影子无显式初值写）" % disp)
    lines.append("  FUN_6f0e3ee0: [ctx+0x388]=0x7f、[ctx+0x504]=0x7f（基态位 0..6 全开，影子同值）；")
    lines.append("    记录域 [0x38c..0x3a0) 与记录影子 [0x508..0x520) 体内零显式写（基类构造不置初值——未决⑤）；")
    lines.append("    体内尾清零环清的是 +0x4c4..+0x4e8 灯使能域，与记录域无关")
    oc = b.ins_map(0x6F0E8630, 0x180)
    A(oc.get(0x6F0E8726) == "mov dword ptr [esi + 0x574], 1", "8630: [ctx+0x574]=1 深度写镜像初值=开")
    lines.append("  FUN_6f0e8630: [ctx+0x574]=1（深度写镜像初值＝开）")
    r = b.ins_map(0x6F0EA500, 0x540)
    for bit, a_edx, a_ecx, a_push, a_call in [
        (0, 0x6F0EA8C5, 0x6F0EA8CB, 0x6F0EA8D1, 0x6F0EA8D3),
        (1, 0x6F0EA8F7, 0x6F0EA8FD, 0x6F0EA903, 0x6F0EA905),
        (2, 0x6F0EA924, 0x6F0EA92A, 0x6F0EA930, 0x6F0EA932),
        (4, 0x6F0EA958, 0x6F0EA95E, 0x6F0EA964, 0x6F0EA966),
    ]:
        A(r.get(a_edx) == "mov edx, dword ptr [edi + 0x508]" and r.get(a_ecx) == "mov ecx, dword ptr [edi + 0x504]",
          "ea500: bit%d 取态 ECX=[ctx+0x504] EDX=[ctx+0x508]" % bit)
        A(r.get(a_push) == "push %d" % bit and r.get(a_call) == "call 0x6f0ea2a0", "ea500: bit%d 调位提取体" % bit)
    A(r.get(0x6F0EA937) == "neg eax" and r.get(0x6F0EA93E) == "add eax, 0x207" and r.get(0x6F0EA944) == "call dword ptr [0x6f94e540]",
      "ea500: glDepthFunc(影子有效位 ? LEQUAL : ALWAYS)")
    A(r.get(0x6F0EA94A) == "movzx eax, byte ptr [edi + 0x574]" and r.get(0x6F0EA952) == "call dword ptr [0x6f94e544]",
      "ea500: glDepthMask([ctx+0x574])")
    A(r.get(0x6F0EA99F) == "push 0xb71" and r.get(0x6F0EA9A4) == "call esi", "ea500: glEnable(GL_DEPTH_TEST 0xb71)")
    lines.append("  FUN_6f0ea500: 影子有效位=[ctx+0x504]∧¬[ctx+0x508]（同合成式）→ glDepthFunc(LEQUAL/ALWAYS)、")
    lines.append("    glDepthMask(byte[ctx+0x574])、glEnable(GL_DEPTH_TEST)")

    # ---- F. 基态位写方全集 ----
    lines.append("")
    lines.append("F. 基态掩码 [ctx+0x388] 写方全集与槽 37 调用站")
    w = b.mem_writes(0x388)
    wsites = [h for h, _ in w if 0x6F0E0000 <= h < 0x6F0F0000]
    lines.append("  写 dword [reg+0x388] 站点（设备带 0x6f0e0000..0x6f0f0000）: %s" %
                 ", ".join("0x%08x %s" % (h, t) for h, t in w if h in wsites))
    A([h for h in wsites] == [0x6F0E43D7, 0x6F0E5802], "设备带内 [reg+0x388] 写站恰两处：构造 0x7f 与设置器")
    rc = b.rel_xfers(0x6F0E57E0)
    lines.append("  FUN_6f0e57e0 直呼站（E8/E9 rel32）: %d 处" % len(rc))
    A(rc == [], "FUN_6f0e57e0 零直呼（全经虚表槽 37 或包装体）")
    sites = b.vt_call_sites(0x94)

    def imm(op_str):
        try:
            return int(op_str, 16) if op_str.isdigit() and not op_str.startswith("0x") else int(op_str, 0)
        except ValueError:
            return None

    bits = {}
    texts = {}
    for site, reg in sites:
        seq = b.dec_before(site)
        texts[site] = seq
        pushes = [v for v in (imm(x.op_str) for x in seq if x.mnemonic == "push") if v is not None]
        bits[site] = pushes[-2:] if len(pushes) >= 2 else None
    imm_sites = {s: v for s, v in bits.items() if v is not None}
    # 立即数站的对象来源：游戏逻辑 getter FUN_6f038ae0（非设备）或调用方 this——均非设备单例取法。
    getter_sites = [s for s in imm_sites if any(x.op_str == "0x6f038ae0" and x.mnemonic == "call" for x in texts[s])]
    this_sites = [s for s in imm_sites if s not in getter_sites]
    lines.append("  `call [reg+0x94]` 站点 %d 处（同槽号跨类，字节模式全集）：" % len(sites))
    lines.append("    立即数实参 %d 处，位号全为 1；对象＝getter FUN_6f038ae0 %s／调用方 this %s（均非设备取法）" % (
        len(imm_sites),
        "/".join("0x%08x" % s for s in sorted(getter_sites)),
        "/".join("0x%08x" % s for s in sorted(this_sites))))
    site_addrs = [s for s, _ in sites]
    A(len(site_addrs) == 11, "call [reg+0x94] 站点总数=11")
    A(len(imm_sites) == 6 and all(v[0] == 1 for v in imm_sites.values()), "立即数站 6 处全为位 1（雾）")
    A(sorted(getter_sites) == [0x6F409EC0, 0x6F41D990, 0x6F5C8AAC]
      and sorted(this_sites) == [0x6F5AFE45, 0x6F5B955A, 0x6F5B95A3], "立即数站对象来源分类（getter 3／this 3）")
    getter_blob = d[b.off(0x6F038AE0):b.off(0x6F038AE0) + 0x40]
    A(struct.pack("<I", DEV_SINGLETON) not in getter_blob, "FUN_6f038ae0 体内不取设备单例 DAT_6fbc5420（游戏逻辑对象）")
    reg_sites = [s for s in site_addrs if s not in imm_sites]
    glue_sites = [s for s in reg_sites if any("0x6fbb9d90" in x.op_str for x in texts[s])]
    dev_sites = [s for s in reg_sites if any("0x%x" % DEV_SINGLETON in x.op_str for x in texts[s])]
    other_sites = [s for s in reg_sites if s not in glue_sites and s not in dev_sites]
    lines.append("    寄存器实参 %d 处：CGlueMgr 自身槽（[0x6fbb9d90]）%s／设备单例包装 FUN_6f0e3480 内 0x6f0e348d／"
                 "世界类对象自身零参虚调 0x6f75ddfd" % (len(reg_sites), "/".join("0x%08x" % s for s in sorted(glue_sites))))
    A(sorted(glue_sites) == [0x6F09908D, 0x6F09BD00, 0x6F09CFE3] and dev_sites == [0x6F0E348D]
      and other_sites == [0x6F75DDFD], "寄存器实参站分类（CGlueMgr 3／设备包装 1／世界对象 1）")
    world = b.ins_map(0x6F75DDF0, 0x20)
    A(world.get(0x6F75DDF9) == "mov edi, ecx" and world.get(0x6F75DDFB) == "mov eax, dword ptr [edi]"
      and world.get(0x6F75DDFD) == "call dword ptr [eax + 0x94]", "75ddf0：世界类对象自身虚表槽 37 零参虚调（非设备）")
    lines.append("  ⇒ 11 处无一是设备对象的槽 37 调用；设备基态位只经全局包装 FUN_6f0e3480 改写")
    glob = b.ins_map(0x6F0E3480, 0x18)
    A(glob.get(0x6F0E3483) == "mov ecx, dword ptr [0x6fbc5420]" and glob.get(0x6F0E348D) == "call dword ptr [eax + 0x94]",
      "3480: 全局包装＝设备单例槽 37")
    gw = b.ins_map(0x6F0E3470, 0x10)
    A(gw.get(0x6F0E3471) == "mov ecx, dword ptr [0x6fbc5420]" and gw.get(0x6F0E3477) == "call 0x6f0e57c0",
      "3470: 全局包装＝设备单例基态位读取体")
    c480 = b.rel_xfers(0x6F0E3480)
    c470 = b.rel_xfers(0x6F0E3470)
    lines.append("  全局包装 FUN_6f0e3480(ecx=位,edx=值) 直呼站: %s；FUN_6f0e3470(ecx=位) 直呼站: %s" % (
        ", ".join("0x%08x" % s for s, _ in c480), ", ".join("0x%08x" % s for s, _ in c470)))
    fn2d = b.ins_map(0x6F378850, 0x140)
    A(fn2d.get(0x6F37891B) == "xor ecx, ecx" and fn2d.get(0x6F37891D) == "call 0x6f0e3470",
      "378850: 2D 绘图前读位 0（光照）存 esi")
    A(fn2d.get(0x6F378922) == "xor edx, edx" and fn2d.get(0x6F378924) == "xor ecx, ecx"
      and fn2d.get(0x6F378928) == "call 0x6f0e3480", "378850: 2D 绘图关位 0（光照）")
    A(fn2d.get(0x6F37896C) == "mov edx, esi" and fn2d.get(0x6F37896E) == "xor ecx, ecx"
      and fn2d.get(0x6F378970) == "call 0x6f0e3480", "378850: 2D 绘图后还原位 0（光照）")
    A([s for s, _ in c480] == [0x6F378928, 0x6F378970] and [s for s, _ in c470] == [0x6F37891D],
      "包装体直呼站全在 FUN_6f378850（位 0）")
    ptr_hits = b.find_all_image(struct.pack("<I", 0x6F0E3480))
    A(ptr_hits == [], "FUN_6f0e3480 无函数指针引用（只经两处直呼）")
    vt_hits = [h for h in b.find_all_image(struct.pack("<I", 0x6F0E57E0))]
    lines.append("  FUN_6f0e57e0 的 .rdata 引用（虚表槽位）: %s（设备族三表，E-0174 在库）" % ", ".join("0x%08x" % h for h in vt_hits))
    A(vt_hits == [0x6F95D7CC, 0x6F95D910, 0x6F95D9F4], "FUN_6f0e57e0 仅设备族三虚表引用")
    lines.append("  ⇒ 设备基态掩码构造后只有位 0（光照）被 FUN_6f378850 临时关／还原；位 1..6（含深度比较／深度写／")
    lines.append("    剔除）终身恒为构造缺省 0x7f 的置位态")

    # ---- G. 模型路喂槽 38 的两条路径 ----
    lines.append("")
    lines.append("G. 模型路喂槽 38：walker FUN_6f1380a0 首条无条件暂存＋材质变化时 FUN_6f13a5e0 重发")
    wk = b.ins_map(0x6F1380A0, 0x180)
    A(wk.get(0x6F1380EE) == "call dword ptr [0x6f94e42c]" and wk.get(0x6F1380E1) == "push 0x6f1378b0",
      "1380a0: qsort(指针表, n, 4, FUN_6f1378b0)")
    A(wk.get(0x6F1380F4) == "mov eax, dword ptr [0x6fbc6be8]" and wk.get(0x6F138104) == "mov esi, dword ptr [eax + 0x10]"
      and wk.get(0x6F138109) == "call 0x6f0e34b0", "1380a0: 排序后首条 d4 无条件喂槽 38")
    A(wk.get(0x6F13817E) == "mov ecx, dword ptr [edi + 0x10]" and wk.get(0x6F138181) == "lea edx, [ebx + 0x14]",
      "1380a0: 相邻记录 d4 起 0x14 字节 memcmp 定材质变化")
    A(wk.get(0x6F138127) == "mov edi, dword ptr [eax*4 + 0x6fbc6be8]", "1380a0: 升序走排序后指针表")
    dr = b.ins_map(0x6F13A5E0, 0x130)
    A(dr.get(0x6F13A6A1) == "cmp dword ptr [ebp + 0xc], 0" and dr.get(0x6F13A6B3) == "mov eax, dword ptr [eax + 0x10]"
      and dr.get(0x6F13A6B6) == "lea ecx, [eax + ecx*4]" and dr.get(0x6F13A6B9) == "call 0x6f0e34b0",
      "13a5e0: 材质变化 ⇒ 槽条目带 [材质+0x10]+趟×0x2c+4 喂槽 38")
    gb = b.ins_map(0x6F0E34B0, 0x10)
    A(gb.get(0x6F0E34B7) == "mov eax, dword ptr [ecx]" and gb.get(0x6F0E34B9) == "call dword ptr [eax + 0x98]",
      "34b0: 全局包装＝设备单例槽 38")
    lines.append("  FUN_6f0e34b0(ecx=记录指针) = 设备单例.槽38(rec)")
    lines.append("  FUN_6f1380a0：qsort 后 `esi=[表[0]+0x10]`（首条 d4＝槽条目+4）无条件暂存；循环内相邻记录 d4 起")
    lines.append("    0x14 字节相同 ⇒ 不重发；不同 ⇒ FUN_6f13a5e0 以 [材质+0x10]+趟×0x2c+4 重发（槽条目带，单层语料趟 0）")
    lines.append("  ⇒ [ctx+0x38c]（记录首 dword）＝槽条目 +0x04 旗标；创建式 FUN_6f13ca00 @0x6f13cb7c..0x6f13cbb7：")
    lines.append("    filter=2→|8；filter∈{3..6}→|0xA；shading 0x10→|0x10；0x20→|2；0x40→|4；bit31→|8")

    # ---- H. 菜单语料有效态表 ----
    lines.append("")
    lines.append("H. 菜单语料有效态（有效位＝0x7f ∧ ¬旗）")
    lines.append("  旗 0（filter 0/1、无 shading 位：Iceberg_New/Ice_Natural01/SnowyRocksdull2/Ice_Icedull/FrostWyrm/水面/Albatross）")
    lines.append("    ⇒ 深度 LEQUAL＋写深度＋CULL 开（基态）")
    lines.append("  SKY2（shading 0x1 Unshaded）旗＝0——Unshaded 位不进旗标（光照经趟记录 +0x20 另路，本摘要不涉）；深度同基态")
    lines.append("  旗 0x10（TwoSided：Chains_silver）⇒ CULL 关；深度同基态")
    lines.append("  旗 0xA（加色：Blue_Glow2/lensflare1Ax/grad1×2）⇒ 关雾＋关深度写；深度比较仍 LEQUAL")
    lines.append("  旗 0x1A（加色＋TwoSided：Ice_Ice）⇒ 关雾＋关深度写＋CULL 关")
    lines.append("  深度写镜像 [ctx+0x574]：加色件翻 0、其后不透明件翻回 1（FUN_6f0ea4d0 差分）")

    # ---- I. 结论与适用范围 ----
    lines.append("")
    lines.append("I. 结论／适用范围／未决")
    lines.append("  结论：E-0303 事实⑭「菜单部件语义面」的极性读反——槽条目 +0x04 是关闭掩码；旗 0＝零覆盖＝")
    lines.append("    LEQUAL＋写深度＋CULL 开。第 53 轮落码的契约 8（恒过不写／加色写深度／TwoSided 剔除）随之勘正。")
    lines.append("  适用范围：CGxDeviceOpenGl（本语料运行期通道）；GL_DEPTH_TEST 使能态由 FUN_6f0ea500 重放置开，")
    lines.append("    其使能切换站未逐（3D 模型路默认使能——未决①）。")
    lines.append("  未决：①GL_DEPTH_TEST 使能切换站（glEnable/glDisable 0xb71 直调与差分机无关）；②正面绕序与")
    lines.append("    glFrontFace/glCullFace 调用站（CULL 开的产品承载缺此证据，本刀产品侧剔除保持关）；③位 6（0x40）")
    lines.append("    语义（0x7f 含之，差分体不消费）；④多层层材质的趟≥1 暂存地址 [材质+0x10]+趟×0x2c+4 与槽条目")
    lines.append("    步长 0x24 的错位（单层语料不触发，未逐）；⑤记录域/记录影子初值来源（对象清零或设备总装路，")
    lines.append("    未逐——不影响结论：任一件首画后影子＝该件记录，后续逐件有效态＝基态∧¬旗）。")

    lines.append("")
    lines.append("J. 断言清单（%d 条）" % len(asserts))
    for v, m in asserts:
        lines.append("  [%s] %s" % ("PASS" if v else "FAIL", m))

    text = "\n".join(lines) + "\n"
    ok = all(v for v, _ in asserts)
    n_ok = sum(1 for v, _ in asserts if v)
    verdict = "-- 断言 %d/%d %s；digest %s\n" % (n_ok, len(asserts), "PASS" if ok else "FAIL",
                                                 hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    if summary_mode:
        print(text + verdict, end="")
    else:
        print("asserts %d/%d %s" % (n_ok, len(asserts), "PASS" if ok else "FAIL"))
        for v, m in asserts:
            if not v:
                print("  [FAIL] %s" % m)
        print("summary-sha256(首 16)=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    sys.exit(0 if ok else 1)


main()
