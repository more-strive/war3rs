# probe_e0264e_healthbar_ev.py -- HEALTHBAR-EV（E-0264 增补五，2026-12-10）世界血条发射体系＋GEOA 子链静态字节钉探针
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面：未决①＝CSimpleStatusBar 发射体系（类 vt/COL/PDB 串/ctor 域/帧名指针表/池管理/单位侧挂接/谓词族/
#     安装体族/防抖/FUN_6f661060 工厂/两处理器表构造站/活动总表读者）；未决③＝GEOA 施加体子链钉
#     （模型走查结构/GL 颜色端点/清理体负观察）。全部预期=本窗零桥直读字节，双跑同哈希。
# 用法：python -I probe_e0264e_healthbar_ev.py <Game.dll> [--write <摘要> | --check <摘要>]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DELTA = 0x6F000C00

PASS, FAIL, OUT = [], [], []


def check(name, ok, detail=""):
    (PASS if ok else FAIL).append(name)
    line = ("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else "")
    OUT.append(line)


class Img:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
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
            self.secs.append([name, self.base + va, vsize, raw, rsize])
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.t_va, self.t_off, self.t_size = t[1], t[3], min(t[2], t[4])
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = False

    def off(self, va):
        return va - DELTA

    def dword(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def bytes(self, va, n):
        return self.data[self.off(va):self.off(va) + n]

    def disasm(self, va, maxb=16384):
        o = self.off(va)
        code = self.data[o:o + maxb]
        out = []
        for i in self.md.disasm(code, va):
            out.append((i.address, i.mnemonic, i.op_str, i.size))
            if i.mnemonic == "ret":
                nxt = code[i.address - va + i.size:i.address - va + i.size + 2]
                if nxt[:1] == b"\xcc" or nxt[:2] == b"\x55\x8b":
                    break
        return out

    def ops(self, va, maxb=16384):
        return [(a, "%s %s" % (m, o)) for a, m, o, _ in self.disasm(va, maxb)]

    def e8_callers(self, target):
        tb = self.bytes(self.t_va, self.t_size)
        hits = []
        for i in range(len(tb) - 5):
            if tb[i] == 0xE8:
                rel = struct.unpack_from("<i", tb, i + 1)[0]
                if self.t_va + i + 5 + rel == target:
                    hits.append(self.t_va + i)
        return hits

    def text_imm_refs(self, target):
        tb = self.bytes(self.t_va, self.t_size)
        pat = struct.pack("<I", target)
        hits = []
        i = 0
        while True:
            i = tb.find(pat, i)
            if i < 0:
                break
            hits.append(self.t_va + i)
            i += 1
        return hits

    def image_imm_refs(self, target):
        pat = struct.pack("<I", target)
        hits = []
        i = 0
        while True:
            i = self.data.find(pat, i)
            if i < 0:
                break
            hits.append(i)
            i += 1
        return hits

    def cstr(self, va, n=64):
        o = self.off(va)
        return self.data[o:o + n].split(b"\0", 1)[0]


def main():
    args = [a for a in sys.argv[1:]]
    path = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
    if args and not args[0].startswith("--"):
        path = args[0]
        args = args[1:]
    img = Img(path)
    h = hashlib.sha256(img.data).hexdigest()
    check("A1 dll sha256", h == GAME_SHA, h[:16])

    # ---- B 两处理器表（0x800 步距行；槽9=安装体）----
    ROW1, ROW2 = 0x6FA0AB38, 0x6FA0B338
    exp_row1 = [0x6F56EF60, 0x6F41DC30, 0x6F418220, 0x6F418250, 0x6F418290, 0x6F3F87A0, 0x6F40C4E0,
                0x6F3DED20, 0x6F418060, 0x6F5E61B0, 0x6FAAD728, 0x6F574620, 0x6F56C080, 0x6F567410,
                0x6FAAD6C8, 0x6F0218C0, 0x6F55E3F0, 0x6F056AF0, 0x6F587930, 0x6F0562E0]
    exp_row2 = [0x6F56EC80, 0x6F41DC30, 0x6F418220, 0x6F418250, 0x6F418290, 0x6F3F87A0, 0x6F40C4E0,
                0x6F3DED20, 0x6F418060, 0x6F5E61B0, 0x6FAADA64, 0x6F5744C0, 0x6F56BFC0, 0x6F567390,
                0x6FAADA00, 0x6F0218C0, 0x6F55E230, 0x6F056AF0, 0x6F587930, 0x6F0562E0]
    got1 = [img.dword(ROW1 + 4 * k) for k in range(20)]
    got2 = [img.dword(ROW2 + 4 * k) for k in range(20)]
    check("B1 row1 20 槽逐 dword", got1 == exp_row1, " ".join("%08x" % v for v in got1[:4]))
    check("B2 row2 20 槽逐 dword", got2 == exp_row2, " ".join("%08x" % v for v in got2[:4]))
    check("B3 槽9=安装体两行同值", got1[9] == 0x6F5E61B0 and got2[9] == 0x6F5E61B0)
    diff_slots = [k for k in range(20) if got1[k] != got2[k]]
    check("B4 差异槽集={0,10,11,12,13,14,16}", diff_slots == [0, 10, 11, 12, 13, 14, 16], str(diff_slots))
    check("B5 行基址全镜像零 dword 引用", len(img.image_imm_refs(ROW1)) == 0 and len(img.image_imm_refs(ROW2)) == 0)
    check("B6 构造站1 [esi]=0x6fa0b768", img.bytes(0x6F5529F6, 6) == bytes.fromhex("c70668b7a06f"))
    check("B7 构造站2 [esi]=0x6fa0b364", img.bytes(0x6F552A26, 6) == bytes.fromhex("c70664b3a06f"))
    check("B8 构造站3 [esi]=0x6fa0ab64", img.bytes(0x6F552AE6, 6) == bytes.fromhex("c70664aba06f"))
    check("B9 构造站同形前置（push 0xc8（imm32 形）/lea ecx,[esi+4]/call FUN_6f04d0a0）",
          img.bytes(0x6F552AD9, 5) == bytes.fromhex("68c8000000") and img.bytes(0x6F552AE1, 1) == b"\xe8"
          and struct.unpack_from("<i", img.data, img.off(0x6F552AE2))[0] == 0x6F04D0A0 - (0x6F552AE1 + 5))

    # ---- C 帧名串与指针表 ----
    names = {0x6F98E6A8: b"SimpleManaBarConsole", 0x6F98E6C0: b"SimpleHpBarConsole",
             0x6F98E6D4: b"SimpleXpBarConsole", 0x6F98E6E8: b"SimpleManaBarConsoleSmall",
             0x6F98E3BC: b"SimpleHpBarConsoleSmall"}
    ok = all(img.cstr(va) == s for va, s in names.items())
    check("C1 五帧名串逐字节", ok)
    tbl = [img.dword(0x6F98E328 + 4 * k) for k in range(6)]
    check("C2 名指针表 0x6f98e328 六项", tbl == [0x6F98E6A8, 0x6F98E6C0, 0x6F98E6D4, 0x6F98E3BC, 0x6F98E6E8, 0x6F98E3BC],
          " ".join("%08x" % v for v in tbl))
    check("C3 布局浮点池 0.3/128.0/1.0",
          img.dword(0x6F98E340) == 0x3E99999A and img.dword(0x6F98E388) == 0x43000000 and img.dword(0x6F98E398) == 0x3F800000)
    check("C4 PDB 串 CSimpleStatusBar.cpp@0x6f95cb30", img.cstr(0x6F95CB30) == b"CSimpleStatusBar.cpp")

    # ---- D CSimpleStatusBar 类 ----
    VT = 0x6F95CABC
    exp_vt = [0x6F0B99C0, 0x6F0BD240, 0x6F0BC050, 0x6F0BD920, 0x6F0BCE10, 0x6F0B9FA0, 0x6F0BCE40,
              0x6F0BCDF0, 0x6F0B9740, 0x6F0B9650, 0x6F0BA1A0, 0x6F0B9B40, 0x6F0B9AD0, 0x6F0BC0C0,
              0x6F0B9B50, 0x6F0B9950, 0x6F0B9A60, 0x6F0B9AE0, 0x6F0B9AF0, 0x6F0B9B00, 0x6F0B9B10,
              0x6F0B9B20, 0x6F0B9B30, 0x6F0B9A70, 0x6F0B9AA0, 0x6F0B96B0, 0x6F0BA100, 0x6F0BC2E0,
              0x6F0BC080]
    got = [img.dword(VT + 4 * k) for k in range(29)]
    check("D1 CSimpleStatusBar vt 29 槽逐 dword", got == exp_vt, "%08x %08x" % (got[0], got[-1]))
    check("D2 COL=vt-4 且 COL+12=TD 0x6fb7d66c", img.dword(VT - 4) == 0x6FA6FB14 and img.dword(0x6FA6FB14 + 12) == 0x6FB7D66C)
    ctor = img.ops(0x6F0BBFA0, 0x60)
    ctor_ops = " | ".join(t for _, t in ctor)
    check("D3 ctor FUN_6f0bbfa0 全形",
          "[esi], 0x6f95cabc" in ctor_ops and "[esi + 0x128], 0" in ctor_ops and "0x42c80000" in ctor_ops
          and "0x42480000" in ctor_ops and "[esi + 0x134], 0" in ctor_ops and "[esi + 0x124], 0" in ctor_ops,
          ctor_ops[:160])
    ops_set = img.ops(0x6F0BC2E0, 0x60)
    check("D4 vt+27 FUN_6f0bc2e0=SetMinMaxValue（钳 [min,max] 写 +0x130/+0x124=1）",
          "comiss xmm2, xmm1" in " ".join(t for _, t in ops_set) and "[ecx + 0x130], xmm0" in " ".join(t for _, t in ops_set)
          and "[ecx + 0x124], 1" in " ".join(t for _, t in ops_set))
    ops_ratio = [t for _, t in img.ops(0x6F0BC080, 0x40)]
    check("D5 vt+28 FUN_6f0bc080=GetRatio (cur-min)/(max-min)",
          any("divss xmm2, xmm0" in t for t in ops_ratio) and any("[ecx + 0x130]" in t for t in ops_ratio))
    ops_att = [t for _, t in img.ops(0x6F0BC220, 0x60)]
    check("D6 FUN_6f0bc220 attach：[frame+0xe4]=1/[this+0x134]=frame/[this+0x124]=1",
          any("[edi + 0xe4], 1" in t for t in ops_att) and any("[esi + 0x134], edi" in t for t in ops_att)
          and any("[esi + 0x124], 1" in t for t in ops_att))

    # ---- E 池管理与单位侧挂接 ----
    check("E1 池分配站 push 序（0/0x3f/0x6f993050/0x138）",
          img.bytes(0x6F3B16C2, 14) == bytes.fromhex("6a006a3f685030996f6838010000"))
    ops_u = [t for _, t in img.ops(0x6F3B37F0, 0x180)]
    ju = " | ".join(ops_u)
    check("E2 FUN_6f3b37f0 调用站普查", img.e8_callers(0x6F3B37F0) == [0x6F67C6D7], "唯一 E8=0x6f67c6d7")
    check("E3 'lga+' tag 门＋GEAR ScaleFactor＋0x6f98da8c 系数",
          "0x2b61676c" in ju and "0x6f98dc78" in ju and "0x6f989524" in ju and "0x6f98da8c" in ju)
    check("E4 活动总表三全局读者站",
          img.text_imm_refs(0x6FBE6DD8) == [0x6F391539, 0x6F39162F, 0x6F399180, 0x6F3991C0, 0x6F3991CF,
                                            0x6F3A7F79, 0x6F3A7FB2, 0x6F3A8024, 0x6F3AC292, 0x6F3AC2B3, 0x6F3B38F7]
          and img.text_imm_refs(0x6FBE6DDC) == [0x6F391551, 0x6F3915FF, 0x6F391639, 0x6F3991C6, 0x6F3A7F8F, 0x6F3AC2A1, 0x6F3B3903, 0x6F947E31]
          and img.text_imm_refs(0x6FBE6DD4) == [0x6F391625, 0x6F399189, 0x6F39919B, 0x6F3991B6, 0x6F3A7FBD, 0x6F3A8019, 0x6F3B3924])
    check("E5 走查宿主 E8 谱", img.e8_callers(0x6F3B1630) == [0x6F3ADA66, 0x6F3B1D93, 0x6F3B38DF]
          and img.e8_callers(0x6F3B1D80) == [0x6F383222, 0x6F3ABBC5, 0x6F3ADA59]
          and img.e8_callers(0x6F3AC130) == [0x6F368950]
          and img.e8_callers(0x6F3990C0) == [0x6F67C6C5]
          and img.e8_callers(0x6F391530) == [0x6F1C202F, 0x6F1C2BE8])
    check("E6 FUN_6f3a7d10 全镜像零引用（静态死支候选）", len(img.image_imm_refs(0x6F3A7D10)) == 0)

    # ---- F 谓词 FUN_6f5f3680 全转录钉 ----
    ops_p = img.ops(0x6F5F3680, 0x200)
    jp = " | ".join(t for _, t in ops_p)
    for anchor, txt in (("F1 门1 FUN_6f66e630", "call 0x6f66e630"), ("F2 门2 FUN_6f67c450", "call 0x6f67c450"),
                        ("F3 生命比 FUN_6f398ff0", "call 0x6f398ff0"), ("F4 安全比 FUN_6f0528b0", "call 0x6f0528b0")):
        check(anchor, txt in jp)
    check("F5 阈值常量 0x6fb593f4/0x6fb593d8", "[0x6fb593f4]" in jp and "[0x6fb593d8]" in jp)
    check("F6 三帧防抖 inc [esi+8]/cmp 3", "inc dword ptr [esi + 8]" in jp and "cmp dword ptr [esi + 8], 3" in jp)
    check("F7 race 字母门 byte[+0x33] −0x41 cmp 0x19", "movzx eax, byte ptr [edi + 0x33]" in jp
          and "add eax, -0x41" in jp and "cmp eax, 0x19" in jp)
    check("F8 0x40000000 门", "test dword ptr [edi + 0x5c], 0x40000000" in jp)
    check("F9 vt+0x12c/vt+0x130 虚调用", "call dword ptr [eax + 0x12c]" in jp and "call dword ptr [eax + 0x130]" in jp)
    check("F10 显旗 [esi+0x10]=1＋返 0", "mov dword ptr [esi + 0x10], 1" in jp)
    check("F11 门1/门2 真体（FUN_6f1c5010/FUN_6f1cd000，[ecx+0x58]）",
          "call 0x6f1c5010" in " ".join(t for _, t in img.ops(0x6F66E630, 0x40))
          and "call 0x6f1cd000" in " ".join(t for _, t in img.ops(0x6F67C450, 0x40))
          and "[ecx + 0x58]" in " ".join(t for _, t in img.ops(0x6F66E630, 0x40)))

    # ---- G 安装体 FUN_6f5e61b0 ----
    ops_i = " | ".join(t for _, t in img.ops(0x6F5E61B0, 0x200))
    for anchor, txt in (("G1 FUN_6f3f7410", "call 0x6f3f7410"), ("G2 FUN_6f3f7470", "call 0x6f3f7470"),
                        ("G3 FUN_6f3f78b0", "call 0x6f3f78b0"), ("G4 FUN_6f0527e0", "call 0x6f0527e0"),
                        ("G5 FUN_6f3f6920", "call 0x6f3f6920")):
        check(anchor, txt in ops_i)
    check("G6 注册形 (0x6f5f3680,0xb,&ctx,arg1,*arg2,*arg3,0x1f)→FUN_6f661060",
          "push 0x6f5f3680" in ops_i and "push 0xb" in ops_i and "push 0x1f" in ops_i
          and img.dword(0x6F5E6269) == 0x6F661060 - (0x6F5E6268 + 5) and img.bytes(0x6F5E6268, 1) == b"\xe8")
    check("G7 ret 0x10 且零 E8 调用站", img.bytes(0x6F5E62AA - 2, 3)[-1] if False else img.ops(0x6F5E61B0, 0x200)[-1][1].endswith("ret 0x10")
          and len(img.e8_callers(0x6F5E61B0)) == 0)

    # ---- H 安装体变体 FUN_6f5e60b0 ＋ 第二谓词 FUN_6f5eb390 ----
    ops_v = " | ".join(t for _, t in img.ops(0x6F5E60B0, 0x300))
    check("H1 FUN_6f5e60b0（flag 分流 +0x34/+0x50 vs +0x12c/+0x130；vt+0x434；cb=0x6f5eb390/0x1d）",
          "[ebx + 0x34]" in ops_v and "[ebx + 0x50]" in ops_v and "[ebx + 0x12c]" in ops_v
          and "[ebx + 0x130]" in ops_v and "call dword ptr [eax + 0x434]" in ops_v
          and "push 0x6f5eb390" in ops_v and "push 0x1d" in ops_v)
    ops_p2 = " | ".join(t for _, t in img.ops(0x6F5EB390, 0x300))
    check("H2 FUN_6f5eb390 门族（门1/0x1ccf70/0x40000000/byte[+0x248]&4/+0x1ec/+0x1e8）",
          "call 0x6f66e630" in ops_p2 and "call 0x6f1ccf70" in ops_p2
          and "test dword ptr [edi + 0x5c], 0x40000000" in ops_p2
          and "test byte ptr [edi + 0x248], 4" in ops_p2
          and "[edi + 0x1ec]" in ops_p2 and "[edi + 0x1e8]" in ops_p2)
    check("H3 FUN_6f5eb390 阈值族（0x6fb593f4/0x6fb59408/0x6fb593d8＋FUN_6f4b8dc0/FUN_6f46f440/FUN_6f5ebe40）",
          "[0x6fb593f4]" in ops_p2 and "[0x6fb59408]" in ops_p2 and "[0x6fb593d8]" in ops_p2
          and "call 0x6f4b8dc0" in ops_p2 and "call 0x6f46f440" in ops_p2 and "call 0x6f5ebe40" in ops_p2)

    # ---- I 受击暂显防抖 FUN_6f5e3e10 ----
    ops_d = " | ".join(t for _, t in img.ops(0x6F5E3E10, 0x200))
    check("I1 防抖体（+0x20&0x1000/+0x30 unit/FUN_6f5e60b0/+0x158 计数≥3/+0x184）",
          "test dword ptr [esi + 0x20], 0x1000" in ops_d and "[esi + 0x30]" in ops_d
          and "call 0x6f5e60b0" in ops_d and "[esi + 0x158], 3" in ops_d and "[esi + 0x184]" in ops_d
          and "call 0x6f0434f0" in ops_d and "call 0x6f662bc0" in ops_d)
    check("I2 事件键 0xd01bf 守卫宿主 FUN_6f4c5ca0", img.bytes(0x6F4C5CA6, 7) == bytes.fromhex("817808bf010d00")
          and img.e8_callers(0x6F5E3E10) == [0x6F4C5CB8])
    ops_h = " | ".join(t for _, t in img.ops(0x6F662BC0, 0x60))
    check("I3 FUN_6f662bc0（vt+0xec→FUN_6f673200(0xd0006)→FUN_6f662bf0）",
          "call dword ptr [eax + 0xec]" in ops_h and "mov ecx, 0xd0006" in ops_h
          and "call 0x6f673200" in ops_h and "call 0x6f662bf0" in ops_h)

    # ---- J FUN_6f661060 工厂 ----
    ops_f = " | ".join(t for _, t in img.ops(0x6F661060, 0x1000))
    check("J1 缺省回调 edx=0x6f671fb0（E-0265「缺省 vtable」读法勘误候选）", "mov edx, 0x6f671fb0" in ops_f)
    check("J2 记录初形（[esi+0xc]=0xffff/[esi+0x38]=0x118/[esi+0x44]=0xffffffff/[esi+0x58]=0x80）",
          "[esi + 0xc], 0xffff" in ops_f and "[esi + 0x38], 0x118" in ops_f
          and "[esi + 0x44], 0xffffffff" in ops_f and "[esi + 0x58], 0x80" in ops_f)
    jt = [img.dword(0x6F661BF0 + 4 * k) for k in range(32)]
    check("J3 跳表 0x6f661bf0 32 项全落体尾内", all(0x6F661173 <= v < 0x6F661BF0 for v in jt)
          and jt[31] == 0x6F6613DE and jt[11] == 0x6F661191)
    check("J4 FUN_6f667470=B8 7533772B C3（'u3w+' 常量体）", img.bytes(0x6F667470, 6) == bytes.fromhex("b87533772bc3"))
    ops_r = " | ".join(t for _, t in img.ops(0x6F02F230, 0x100))
    check("J5 FUN_6f02f230 注册原语（根 [0x6fbb82bc]/FUN_6f17a710/FUN_6f02f2a0）",
          "mov ebx, dword ptr [0x6fbb82bc]" in ops_r and "call 0x6f17a710" in ops_r and "call 0x6f02f2a0" in ops_r)
    comp = [0x6F66EBF0, 0x6F66E810, 0x6F66ECA0, 0x6F66ECC0, 0x6F66EC10, 0x6F66E820, 0x6F66E670, 0x6F66E8A0, 0x6F66ECB0]
    okc = all(("%08x" % c) in ops_f for c in comp)
    check("J6 固定成员指针九件全在工厂体内", okc)
    check("J7 观察双通道 FUN_6f03ca30/FUN_6f02f3c0", "call 0x6f03ca30" in ops_f and "call 0x6f02f3c0" in ops_f)
    check("J8 重入驻守 dec [0x6fbec28c]＋旗 0x5000 返回 [esi+0x4c]",
          "dec dword ptr [0x6fbec28c]" in ops_f and "test dword ptr [esi + 0x10], 0x5000" in ops_f
          and "[esi + 0x4c]" in ops_f)

    # ---- K GEOA ③ 子链钉 ----
    check("K1 FUN_6f12f4c0=[ecx+0x98] 门→尾跳 FUN_6f777a60",
          img.bytes(0x6F12F4C3, 6) == bytes.fromhex("8b8998000000") and img.bytes(0x6F12F4D4, 1) == b"\xe9"
          and 0x6F12F4D9 + struct.unpack_from("<i", img.data, img.off(0x6F12F4D5))[0] == 0x6F777A60)
    check("K2 FUN_6f12f0a0 调用面（FUN_6f780120/FUN_6f12e900/FUN_6f12eb70）",
          "call 0x6f780120" in " | ".join(t for _, t in img.ops(0x6F12F0A0, 0x200))
          and "call 0x6f12e900" in " | ".join(t for _, t in img.ops(0x6F12F0A0, 0x200))
          and "call 0x6f12eb70" in " | ".join(t for _, t in img.ops(0x6F12F0A0, 0x200)))
    check("K3 FUN_6f12e900 接 GEOS 带（FUN_6f138ff0@0x6f12e989/FUN_6f139060@0x6f12e9ae）",
          img.dword(0x6F12E98A) == 0x6F138FF0 - (0x6F12E989 + 5) and img.dword(0x6F12E9AF) == 0x6F139060 - (0x6F12E9AE + 5))
    check("K4 FUN_6f138ff0=31 条（0x6f0e3510/0x6f0e2df0）、FUN_6f139060=8 条",
          len(img.disasm(0x6F138FF0, 0x200)) == 31 and len(img.disasm(0x6F139060, 0x100)) == 8)
    # GL 颜色端点（OPENGL32.dll）
    e = struct.unpack_from("<I", img.data, 0x3C)[0]
    optsz = struct.unpack_from("<H", img.data, e + 20)[0]
    imp_rva = struct.unpack_from("<I", img.data, e + 24 + 104)[0]
    o = img.off(0x6F000000 + imp_rva)
    gl = {}
    k = 0
    while True:
        d = img.data[o + 20 * k:o + 20 * k + 20]
        ilt, _, _, name_rva, iat = struct.unpack("<IIIII", d)
        if name_rva == 0:
            break
        nm = img.data[img.off(0x6F000000 + name_rva):img.off(0x6F000000 + name_rva) + 24].split(b"\0")[0].decode()
        if nm.upper().startswith("OPENGL32"):
            base = img.off(0x6F000000 + ilt)
            j = 0
            while True:
                v = struct.unpack_from("<I", img.data, base + 4 * j)[0]
                if v == 0:
                    break
                if not (v & 0x80000000):
                    hn = img.off(0x6F000000 + (v & 0x7FFFFFFF)) + 2
                    s = img.data[hn:img.data.find(b"\0", hn)].decode()
                    gl[s] = 0x6F000000 + iat + 4 * j
                j += 1
        k += 1
    check("K5 OPENGL32 导入 50 项", len(gl) == 50, str(len(gl)))
    check("K6 无 glColor4f/4fv/4ub/3f/3fv 直进口", not any(n in gl for n in
          ("glColor4f", "glColor4fv", "glColor4ub", "glColor3f", "glColor3fv", "glColor4ubv")))
    for nm, thunk, sites in (("glColorPointer", 0x6F94E4B0, [0x6F0F130F, 0x6F0F1AED, 0x6F772ABA]),
                             ("glMaterialfv", 0x6F94E514, [0x6F0EA402, 0x6F0EA487, 0x6F772A1E]),
                             ("glColorMaterial", 0x6F94E53C, [0x6F0EA9F2, 0x6F7729CA]),
                             ("glTexEnvi", 0x6F94E50C, [0x6F0EB2F4, 0x6F772A2A])):
        check("K7 %s 站集" % nm, gl.get(nm) == thunk and img.text_imm_refs(thunk) == sites,
              "%d refs" % len(img.text_imm_refs(thunk)))
    check("K8 FUN_6f747e00 族=容器清理（非施加体：FUN_6f1205ce/0xac8/0x6f9518fc）",
          "push 0xac8" in " | ".join(t for _, t in img.ops(0x6F747BE0, 0x100))
          and "call 0x6f747d80" in " | ".join(t for _, t in img.ops(0x6F747E00, 0x100))
          and "call 0x6f747be0" in " | ".join(t for _, t in img.ops(0x6F747E00, 0x100)))

    print("")
    print("PASS %d / FAIL %d / total %d" % (len(PASS), len(FAIL), len(PASS) + len(FAIL)))
    for n in FAIL:
        print("  [FAIL-DETAIL] " + n)

    if len(args) >= 2 and args[0] == "--write":
        body = "\n".join(OUT) + "\n"
        hdr = (
            "# e0264e-healthbar-ev.txt -- HEALTHBAR-EV（E-0264 增补五 2026-12-10）静态字节钉摘要\n"
            "# Game.dll sha256 %s\n"
            "# 断言 %d/%d PASS；本文件 --write/--check 逐字节一致（双跑同哈希）。\n"
            % (GAME_SHA, len(PASS), len(PASS) + len(FAIL))
        )
        open(args[1], "w", encoding="utf-8", newline="\n").write(hdr + body)
        print("summary written:", args[1])
    elif len(args) >= 2 and args[0] == "--check":
        want = open(args[1], "rb").read().decode("utf-8")
        body = "\n".join(OUT) + "\n"
        ok = want.endswith(body) or body in want
        print("check vs", args[1], "=>", "MATCH" if ok else "MISMATCH")
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
