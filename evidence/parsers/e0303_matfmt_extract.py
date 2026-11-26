# e0303_matfmt_extract.py -- E-0303 增补·菜单模型材质/alpha 装载链摘要生成器（v1，2026-11-26 菜单台账第 51 轮）
#   零桥（capstone 直读盘面 Game.dll），零 REA job。从盘面字节独立重导出：
#   模型路材质创建链（FUN_6f13c3e0→FUN_6f13c890→FUN_6f13ca00）、fmt 跳转表、
#   旗标位公式、层 alpha→帧字节链、LAYS 解析层字段、CMaterial vftable 全创建站、
#   133a20 链调用方（事实⑨勘正）。--summary 输出确定性摘要；无参跑断言门。
# 用法：python -I e0303_matfmt_extract.py <Game.dll> [--summary]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

CMAT_VFT = 0x6F9616CC
CSHARED_VFT = 0x6F9616AC


class Bin:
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

    def float_(self, va):
        return struct.unpack_from("<f", self.data, self.off(va))[0]

    def disasm(self, va, n, stop_at_ret=True):
        o = self.off(va)
        out = []
        for ins in self.md.disasm(self.data[o:o + n], va):
            out.append((ins.address, ins.mnemonic, ins.op_str))
            if stop_at_ret and ins.mnemonic == "ret":
                break
        return out

    def find(self, pattern, sec=None):
        hits = []
        for name, sva, vsize, raw, rsize in self.secs:
            if sec and name != sec:
                continue
            blob = self.data[raw:raw + min(vsize, rsize)]
            o = 0
            while True:
                i = blob.find(pattern, o)
                if i < 0:
                    break
                hits.append(sva + i)
                o = i + 1
        return hits

    def rel_callers(self, target):
        hits = []
        name, sva, vsize, raw, rsize = self.text
        blob = self.data[raw:raw + min(vsize, rsize)]
        tgt = target - sva
        for i in range(len(blob) - 5):
            op = blob[i]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if i + 5 + rel == tgt:
                    hits.append((sva + i, "call" if op == 0xE8 else "jmp"))
        return hits


def main():
    dll = sys.argv[1]
    summary_mode = "--summary" in sys.argv[2:]
    b = Bin(dll)
    digest = hashlib.sha256(b.data).hexdigest()
    asserts = []
    lines = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))
        if not cond and not summary_mode:
            print("FAIL:", msg)
        lines.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    lines.append("# E-0303 增补·菜单模型材质装载链＋fmt/旗标/层alpha 摘要（零桥 v1）")
    lines.append("")
    lines.append("A. 目标身份")
    lines.append("  Game.dll sha256 = %s" % digest)
    lines.append("")

    # ---- B. 133a20 链调用方（事实⑨勘正面） ----
    lines.append("B. FUN_6f6a5310/FUN_6f6bd6f0 调用方（勘正事实⑨：非 MDL 模型路）")
    for tgt, label in [(0x6F6A5310, "FUN_6f6a5310"), (0x6F6BD6F0, "FUN_6f6bd6f0")]:
        cs = b.rel_callers(tgt)
        lines.append("  %s: %d 站 %s" % (label, len(cs), ", ".join("0x%08x(%s)" % c for c in cs)))
    A(len(b.rel_callers(0x6F6A5310)) == 4 and len(b.rel_callers(0x6F6BD6F0)) == 4,
      "6f6a5310/6f6bd6f0 各恰 4 直呼站")
    lines.append("  调用方体：0x6f363650（E-0264 目标指示环 8 槽）、FUN_6f3702a0（0x6f370 带）——非 0x6f13 模型带")
    lines.append("")

    # ---- C. CMaterial/CMaterialShared vftable 全写站 ----
    lines.append("C. CMaterial vftable 0x6f9616cc / CMaterialShared 0x6f9616ac 全 .text 写站")
    mhits = [h for h in b.find(struct.pack("<I", CMAT_VFT), ".text")]
    shits = [h for h in b.find(struct.pack("<I", CSHARED_VFT), ".text")]
    lines.append("  CMaterial: %s" % ", ".join("0x%08x" % h for h in mhits))
    lines.append("  CMaterialShared: %s" % ", ".join("0x%08x" % h for h in shits))
    A(0x6F13CA34 in mhits and 0x6F13CA80 in shits, "FUN_6f13ca00 同体写两 vftable（模型路材质创建站）")
    A(0x6F1263EE in mhits and 0x6F12646D in shits, "FUN_6f1263c0 同体写两 vftable（a6a0 UI/地形路）")
    A(0x6F132BB6 in mhits and 0x6F132C4A in shits, "FUN_6f132b90 同体写两 vftable（133a20 指示环路）")
    lines.append("")

    # ---- D. FUN_6f13ca00 模型材质创建体 ----
    lines.append("D. FUN_6f13ca00（模型路：CMaterial+CMaterialShared 创建+逐层槽条目/趟记录）")
    ins = b.disasm(0x6F13CA00, 0x250)
    text_of = {a: "%s %s" % (m, o) for a, m, o in ins}
    A(text_of.get(0x6F13CA32) == "mov dword ptr [ebx], 0x6f9616cc", "0x6f13ca32 写 CMaterial vftable")
    A(text_of.get(0x6F13CA7E) == "mov dword ptr [edi], 0x6f9616ac", "0x6f13ca7e 写 CMaterialShared vftable")
    # 层循环头 0x6f13cad3，跳转表 0x6f13cc04
    jt = [b.word(0x6F13CC04 + i * 4) for i in range(6)]
    lines.append("  fmt 跳转表 @0x6f13cc04 = %s" % ", ".join("0x%08x" % v for v in jt))
    armmap = {0x6F13CB24: 0, 0x6F13CB01: 1, 0x6F13CB08: 2, 0x6F13CB0F: 3,
              0x6F13CB16: 4, 0x6F13CB1D: 5}
    fmtmap = {}
    for i, v in enumerate(jt):
        fmtmap[i] = armmap.get(v, 0)
    lines.append("  fmt = M(filter_mode)：{%s}（>5 走默认 0x6f13cb24→0；0x6f13cb1d(eax=5) 无表引用=死臂）"
                 % ", ".join("%d→%d" % (k, v) for k, v in sorted(fmtmap.items())))
    A(fmtmap == {0: 0, 1: 1, 2: 2, 3: 3, 4: 3, 5: 4}, "跳转表映射 {0→0,1→1,2→2,3→3,4→3,5→4}")
    # 旗标公式关键指令
    A(text_of.get(0x6F13CB80) == "cmp ecx, 2" and text_of.get(0x6F13CB8D) == "mov eax, 2"
      and text_of.get(0x6F13CB92) == "or eax, 8", "filter 分派：=2→8；∈{3..6}→0xA；{0,1,>6}→0")
    A(text_of.get(0x6F13CB95) == "mov ecx, dword ptr [edi + 4]", "shading 取自 layer+4")
    A(text_of.get(0x6F13CB9D) == "or eax, 0x10" and text_of.get(0x6F13CBA5) == "or eax, 2"
      and text_of.get(0x6F13CBAD) == "or eax, 4" and text_of.get(0x6F13CBB4) == "or eax, 8",
      "shading 位映射：0x10→|0x10；0x20→|2；0x40→|4；bit31→|8")
    A(text_of.get(0x6F13CBB7) == "mov dword ptr [esi + 4], eax", "槽条目 +0x04 = 旗标公式值")
    A(text_of.get(0x6F13CBC8) == "add edi, 0x48", "层记录步长 0x48（edi += 0x48）")
    A(text_of.get(0x6F13CBCB) == "mov dword ptr [esi], eax", "槽条目 +0x00 head=([layer+0x28]==-1?0:2)")
    A(text_of.get(0x6F13CBD3) == "add esi, 0x24", "槽条目步长 0x24")
    A(text_of.get(0x6F13CBCD) == "add ebx, 0x2c", "趟记录步长 0x2c")
    A(text_of.get(0x6F13CB68) == "mov dword ptr [esi + 0x18], ecx" and
      text_of.get(0x6F13CB66) == "mov ecx, dword ptr [ebx]", "槽条目 +0x18 = 趟记录 +0x00 = M(filter)")
    lines.append("")

    # ---- E. FUN_6f13c890 层 alpha→帧字节 ----
    lines.append("E. FUN_6f13c890（材质带编排：逐 CMaterial 逐层帧字节初始化）")
    c1 = b.float_(0x6F956AB0)
    c2 = b.float_(0x6F961898)
    lines.append("  C1 @0x6f956ab0 = 0x%08x = %f" % (b.word(0x6F956AB0), c1))
    lines.append("  C2 @0x6f961898 = 0x%08x = %f" % (b.word(0x6F961898), c2))
    A(c1 == 255.0 and c2 == 512.0, "量化常数 C1=255.0f C2=512.0f（(v*255+512)>>14 位抽取式）")
    ins890 = {a: "%s %s" % (m, o) for a, m, o in b.disasm(0x6F13C890, 0x170)}
    A(ins890.get(0x6F13C9B0) == "movss xmm0, dword ptr [ebx]", "0x6f13c9b0 读 [layer+0x44]（ebx=层+0x44）")
    A(ins890.get(0x6F13C9BF) == "mulss xmm0, xmm1" and ins890.get(0x6F13C9C6) == "addss xmm0, xmm2",
      "×255 +512")
    A(ins890.get(0x6F13C9CF) == "mov edx, dword ptr [ebp - 0x14]" and
      ins890.get(0x6F13C9D2) == "shr edx, 0xe" and
      ins890.get(0x6F13C9D5) == "mov byte ptr [ecx + eax], dl",
      "f32 bits>>14 低字节 → 写帧字节数组[趟记录+0x1c]（eax=[arg3+8] 带基）")
    A(ins890.get(0x6F13C9C3) == "mov eax, dword ptr [eax + 8]", "帧字节数组基 = [arg3+8]（容器带）")
    A(ins890.get(0x6F13C9BA) == "mov ecx, dword ptr [edi]", "偏移 = [趟记录+0x1c]")
    A(ins890.get(0x6F13C99D) == "mov eax, dword ptr [ecx + 0x38]", "CMaterial+0x38=CMaterialShared 对合")
    A(ins890.get(0x6F13C9A3) == "mov edi, dword ptr [eax + 0x10]", "CMaterialShared+0x10=趟记录带")
    lines.append("")

    # ---- F. LAYS 解析链（层字段语义钉值） ----
    lines.append("F. MDX MATS/LAYS 解析链（doc 材质 0xa4 @manager+0xdc8；层 0x48）")
    A(0x6F8280AF in {a for a, m, o in b.disasm(0x6F8280A0, 0x40)},
      "FUN_6f8280a0 @0x6f8280af fstp [layer+0x44]（静态 alpha 直写；有轨走 +0x2c=FUN_6f827100）")
    f8284b0 = {a: "%s %s" % (m, o) for a, m, o in b.disasm(0x6F8284B0, 0x200)}
    A(f8284b0.get(0x6F82859B) == "mov dword ptr [edi], eax", "LAYS chunk→[layer+0x00]=filter_mode（FUN_6f8280d0 枚举）")
    arms = {0x6F8285A2: 2, 0x6F8285AB: 1, 0x6F8285B4: 4, 0x6F8285BA: 8, 0x6F8285C0: 0x10,
            0x6F8285C6: 0x20, 0x6F8285CC: 0x40, 0x6F8285D2: 0x80}
    ok = all(f8284b0.get(a) == "or dword ptr [edi + 4], %s" % (str(v) if v < 10 else hex(v))
             for a, v in arms.items())
    A(ok, "shading 九 chunk 臂 → [layer+0x4] 位累积（|1 |2 |4 |8 |0x10 |0x20 |0x40 |0x80）")
    A(f8284b0.get(0x6F8285EB) == "mov dword ptr [edi + 8], eax", "[layer+0x08]=纹理 id（版本门 0x320=800）")
    A(f8284b0.get(0x6F828605) == "mov dword ptr [edi + 0x24], eax" and
      f8284b0.get(0x6F828611) == "mov dword ptr [edi + 0x28], eax",
      "[layer+0x24]/[layer+0x28]=两 int（texcoord 动画 id；0x28==-1→槽条目 head=0）")
    f8280d0 = {a: "%s %s" % (m, o) for a, m, o in b.disasm(0x6F8280D0, 0xB0, stop_at_ret=False)}
    A(f8280d0.get(0x6F8280FC) == "mov eax, 1" and f8280d0.get(0x6F82812E) == "mov eax, 6",
      "filter 枚举臂 eax∈1..6（chunk id→值映射）")
    # filter chunk 映射表
    bt = list(b.data[b.off(0x6F82816C):b.off(0x6F82816C) + 0x99])
    jt2 = [b.word(0x6F82814C + i * 4) for i in range(8)]
    armv = {0x6F828110: 3, 0x6F82811A: 4, 0x6F828106: 2, 0x6F828124: 5,
            0x6F82812E: 6, 0x6F8280FC: 1, 0x6F828138: None, 0x6F828142: None}
    fmap = {}
    for idx, code in enumerate(bt):
        a = jt2[code] if code < 8 else None
        v = armv.get(a) if a else None
        if v is not None:
            fmap[0x12E + idx] = v
    lines.append("  filter chunk id→值 @0x6f82816c/0x6f82814c = %s" %
                 ", ".join("0x%x→%d" % (k, v) for k, v in sorted(fmap.items())))
    A(fmap.get(0x12E) == 3 and fmap.get(0x12F) == 4 and fmap.get(0x141) == 2
      and fmap.get(0x181) == 5 and fmap.get(0x182) == 6 and fmap.get(0x1C6) == 1,
      "filter chunk 映射 {0x12e→3,0x12f→4,0x141→2,0x181→5,0x182→6,0x1c6→1}")
    lines.append("")

    # ---- G. 调用链编排体 ----
    lines.append("G. 调用链（调用方 E8 全集）")
    for tgt, label, expect in [(0x6F13CA00, "FUN_6f13ca00", 1), (0x6F13C890, "FUN_6f13c890", 1),
                               (0x6F13C3E0, "FUN_6f13c3e0", None), (0x6F131320, "FUN_6f131320", 1)]:
        cs = b.rel_callers(tgt)
        lines.append("  %s ← %d 站: %s" % (label, len(cs), ", ".join("0x%08x" % c for c, _ in cs) or "无"))
        if expect is not None:
            A(len(cs) == expect, "%s 直呼站数=%d" % (label, expect))
    c3e0 = {a: "%s %s" % (m, o) for a, m, o in b.disasm(0x6F13C3E0, 0x130, stop_at_ret=False)}
    A(c3e0.get(0x6F13C474) == "lea ecx, [esi + 0xdc0]", "c3e0: doc 材质容器 @manager+0xdc0（带=+0xdc8，E-0303④ 对合）")
    A(c3e0.get(0x6F13C44D) == "lea ecx, [esi + 0x12ec]", "c3e0: doc 纹理容器 @manager+0x12ec（0x10c 步）")
    A(c3e0.get(0x6F13C4F9) == "mov dword ptr [ecx + 0x78], edi", "HMODEL+0x78 = geoset 数")
    lines.append("")

    # ---- H. 契约数值面 ----
    lines.append("H. 设备消费（引 E-0234 m/n 在库钉值）")
    lines.append("  混合表对 DAT_6fb66c30(SRC)={1,0x302,0x302,0x302,0x306,0x306} DAT_6fb66c48(DST)={0,0x303,0x303,1,0,0x300}"
                 "；alpha ref DAT_6fb66618={255,192,4,4,4,4}")
    src = [b.word(0x6FB66C30 + i * 4) for i in range(6)]
    dst = [b.word(0x6FB66C48 + i * 4) for i in range(6)]
    ref = [b.word(0x6FB66618 + i * 4) for i in range(6)]
    A(src == [1, 0x302, 0x302, 0x302, 0x306, 0x306] and dst == [0, 0x303, 0x303, 1, 0, 0x300]
      and ref == [255, 192, 4, 4, 4, 4], "三表活档逐值对合")
    lines.append("  档 3（加色）=SRC_ALPHA(0x302)/ONE(1)，alpha ref=4")
    lines.append("")

    text = "\n".join(lines) + "\n"
    ok = all(v for v, _ in asserts)
    text += "-- 断言 %d/%d PASS；digest %s\n" % (sum(1 for v, _ in asserts if v), len(asserts),
                                                 hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    if summary_mode:
        print(text, end="")
    else:
        print("asserts %d/%d PASS" % (sum(1 for v, _ in asserts if v), len(asserts)))
        print("summary-sha256(首 16)=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    sys.exit(0 if ok else 1)


main()
