# e0303_keyrange_extract.py -- E-0303/E-0302 第 56 轮增补摘要生成器（v1，2026-11-27 菜单台账第 56 轮取证窗 T3）
#   零桥（capstone 直读盘面 Game.dll），零 REA job。从盘面字节独立重导出并**逐指令断言**三条链：
#   (Q1) 层 alpha 键轨（KMTA）→ CAnimMaterialLayer 记录带（CAnimData+0x88/+0x8c）→ FUN_6f77c440 写帧字节
#        〔层序号〕：FUN_6f775c90 预计数 / FUN_6f7855c0 分配 / FUN_6f787a40 类名 / FUN_6f774a60 编排 /
#        FUN_6f776790 层遍历 / FUN_6f785260 追加门 / FUN_6f828c60 二进制读体 / FUN_6f77a940 采样器门。
#   (Q2) 采样核键范围构造：FUN_6f780270 轨构造体 → FUN_6f78a090 闭区间帧范围；FUN_6f789eb0 定位体；
#        FUN_6f789830 前向扫描；FUN_6f77a720 分派；FUN_6f77b2a0 帧 b 回绕；FUN_6f77aad0/ae30 节点采样器
#        无键支路；FUN_6f77b8a0 全局钟；FUN_6f1aac70 四元数分量序；FUN_6f12fa10 选择入口零直呼。
#   (Q3) 提交分拣门 FUN_6f1387e0 / FUN_6f1375c0 / FUN_6f137af0；趟记录模式码 FUN_6f13c1b0/c270。
#   --summary 输出确定性摘要；无参跑断言门。函数边界=线性反汇编到指令地址表（跳转表字节不入断言）。
# 注（2026-11-27 续作，e0302.md 第 57 轮「勘正」）：本件断言的**地址与指令文本**全部成立，但若干断言**消息**里的读法
#   已被真实字节执行对拍（probe_e0302_sampler_emu.py／probe_e0302_pivot_trs_emu.py）勘正——C3「已求值旗置位时先做
#   定位槽下标钳位」（实为旗清首遍钳位、置位后信任缓存）与「帧 B=帧 A==末键?末键:帧 A+1（无回绕）」（实为末键时回首帧）、
#   C2「t==end 的端点键…亦属后继序列」（实为只归前驱序列）、C8「实部在末」结论不变但矩阵布局＝12 浮点行主序 3×4。
#   本件消息与摘要哈希保持 v1 原样（仅证指令流），读法以 e0302.md 第 57 轮落码契约为准。
# 用法：python -I e0303_keyrange_extract.py <Game.dll> [--summary]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
# 函数入口→线性反汇编字节数（覆盖到函数末；含尾部跳转表字节也不影响按地址查指令）
FUNCS = {
    0x6F775C90: 0x80, 0x6F7855C0: 0x360, 0x6F787A40: 0xE8, 0x6F774A60: 0x1C0, 0x6F776790: 0xF0,
    0x6F785260: 0x50, 0x6F785170: 0xF0, 0x6F780270: 0x100, 0x6F78A090: 0x120, 0x6F788C30: 0x50,
    0x6F828C60: 0xE0, 0x6F827100: 0x1D0, 0x6F77C440: 0xB0, 0x6F77A940: 0xA0, 0x6F77AA80: 0x20,
    0x6F77CF50: 0x10, 0x6F77B710: 0x90, 0x6F789EB0: 0x150, 0x6F789830: 0x90, 0x6F77A720: 0x100,
    0x6F78A1B0: 0x20, 0x6F77B2A0: 0x30, 0x6F77AAD0: 0x3B0, 0x6F77AE30: 0x2B0, 0x6F77BB80: 0x200,
    0x6F77B560: 0xC0, 0x6F77B620: 0x100, 0x6F77D460: 0x90, 0x6F77A1E0: 0x160, 0x6F77B8A0: 0x40,
    0x6F77B1E0: 0x60, 0x6F1AAC70: 0x190, 0x6F1387E0: 0x50, 0x6F1375C0: 0x200, 0x6F137AF0: 0xC8,
    0x6F13CA00: 0x210, 0x6F13C1B0: 0x10, 0x6F13C270: 0x20, 0x6F13ABA0: 0x55, 0x6F0E5840: 0x64,
    0x6F77CAB0: 0x130, 0x6F77CC30: 0x1A0, 0x6F77C260: 0x20, 0x6F77BFE0: 0x70,
}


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

    def cstr(self, va):
        o = self.off(va)
        return self.data[o:o + 64].split(b"\0", 1)[0].decode("ascii", "replace")

    def insns(self, va, n):
        """入口 va 起线性反汇编 n 字节 → {地址: "mnemonic op_str"}。"""
        o = self.off(va)
        out = {}
        for ins in self.md.disasm(self.data[o:o + n], va):
            out[ins.address] = "%s %s" % (ins.mnemonic, ins.op_str)
        return out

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

    I = {}
    for entry, size in FUNCS.items():
        I.update(b.insns(entry, size))

    def at(va):
        return I.get(va, "<无指令>")

    def IA(va, text, msg):
        """单指令断言：地址 va 处的指令文本须等于 text。"""
        A(at(va) == text, "%s  @0x%08x %s" % (msg, va, text))

    lines.append("# E-0303/E-0302 第 56 轮增补摘要（零桥 v1）：层 alpha 键轨记录带／采样核键范围／提交分拣门")
    lines.append("")
    lines.append("A. 目标身份")
    lines.append("  Game.dll sha256 = %s" % digest)
    A(digest == GAME_SHA, "Game.dll sha256 与基准一致")
    lines.append("")

    # ================= Q1 =================
    lines.append("B. Q1 层 alpha 键轨（KMTA）→ CAnimMaterialLayer 记录带 → 帧字节")
    lines.append("B1 二进制读体 FUN_6f828c60（LAYS 层：基段六域+alpha，子块族到 incl 耗尽）")
    IA(0x6F828CC0, "fstp dword ptr [edi + 0x44]", "静态 alpha→层+0x44")
    IA(0x6F828CD2, "cmp eax, 0x41544d4b", "子块 tag=='KMTA'")
    IA(0x6F828CDF, "lea ecx, [edi + 0x2c]", "KMTA 轨目的=层+0x2c")
    IA(0x6F828CE2, "call 0x6f826dc0", "KMTA 轨读体=FUN_6f826dc0（与 KGAO/KCVS/KLAV 同读体）")
    IA(0x6F828CE9, "cmp eax, 0x46544d4b", "子块 tag=='KMTF'")
    IA(0x6F828CF6, "lea ecx, [edi + 0xc]", "KMTF 轨目的=层+0xc")
    IA(0x6F828CF9, "call 0x6f826ed0", "KMTF 轨读体=FUN_6f826ed0")
    kc = sorted(b.rel_callers(0x6F826DC0))
    A((0x6F828CE2, "call") in kc, "FUN_6f826dc0 的直呼站含 0x6f828ce2（KMTA 与 KGAO 同读体）")
    lines.append("  FUN_6f826dc0 直呼站=%s" % ", ".join("0x%08x(%s)" % c for c in kc))
    lines.append("B2 轨解析体 FUN_6f827100：键数→轨+4、键数组→轨+8（即层+0x30/层+0x34）")
    IA(0x6F8271D3, "mov eax, dword ptr [edi + 4]", "取键数")
    IA(0x6F8271DB, "lea eax, [eax + 1]", "键数+1")
    IA(0x6F8271DE, "mov dword ptr [edi + 4], eax", "键数写回轨+4")
    IA(0x6F8271D6, "mov esi, eax", "旧键数")
    IA(0x6F8271E1, "add esi, dword ptr [edi + 8]", "新键槽=键数组基（轨+8）+旧键数×0x10")
    lines.append("B3 预计数 FUN_6f775c90（ECX=模型文档，逐材质逐层）")
    IA(0x6F775CB0, "mov eax, dword ptr [ecx + 0xdc4]", "doc 材质计数 @模型+0xdc4")
    IA(0x6F775CB6, "mov edx, dword ptr [ecx + 0xdc8]", "doc 材质带 @模型+0xdc8")
    IA(0x6F775CD0, "add eax, 0x10", "eax=层+0x10")
    IA(0x6F775CD3, "inc dword ptr [edi]", "总层数+1")
    IA(0x6F775CD6, "cmp dword ptr [eax + 0x20], 0", "门=层+0x30（KMTA 键数）≠0")
    IA(0x6F775CDC, "inc dword ptr [esi]", "KMTA 层数+1")
    IA(0x6F775CE3, "mov dword ptr [ebx], 1", "有 KMTF 键→旗=1（读层+0x10）")
    IA(0x6F775CE9, "add eax, 0x48", "层步长 0x48")
    IA(0x6F775CF3, "add edx, 0xa4", "材质步长 0xa4")
    lines.append("B4 工厂 FUN_6f7855c0：CAnimData+0x88 带=CAnimMaterialLayer[]（步长 0x20）")
    IA(0x6F7856F2, "push dword ptr [ebp + 0xc]", "容量=第 2 实参")
    IA(0x6F7856F5, "lea ecx, [esi + 0x88]", "目的容器=CAnimData+0x88")
    IA(0x6F7856FB, "call 0x6f787a40", "分配器=FUN_6f787a40")
    IA(0x6F7856ED, "call 0x6f786e30", "+0x78 容器←第 1 实参")
    IA(0x6F785703, "lea ecx, [esi + 0x90]", "+0x90 容器（CAnimFlipbookObj）")
    IA(0x6F785709, "call 0x6f7874f0", "←第 3 实参")
    IA(0x6F787A79, "push 0x20", "析构步长 0x20")
    IA(0x6F787ABC, "mov edx, 0x20", "元素步长 0x20")
    IA(0x6F787AB3, "mov dword ptr [ebp + 8], 0x6fbb4f5c", "类名字串地址")
    A(b.cstr(0x6FBB4F5C) == ".?AUCAnimMaterialLayer@@", "类名=.?AUCAnimMaterialLayer@@")
    lines.append("B5 编排 FUN_6f774a60（ECX=模型文档，EDX=CAnimData）")
    IA(0x6F774B3C, "lea eax, [ebx + 0xdc0]", "实参=模型文档+0xdc0 材质容器")
    IA(0x6F774B47, "call 0x6f776790", "→层遍历体 FUN_6f776790")
    A(b.rel_callers(0x6F776790) == [(0x6F774B47, "call")], "FUN_6f776790 唯一直呼站=0x6f774b47")
    A(sorted(b.rel_callers(0x6F7855C0)) == [(0x6F774CDC, "call")], "FUN_6f7855c0 唯一直呼站=0x6f774cdc")
    lines.append("B6 层遍历 FUN_6f776790（ECX=CAnimData，EDX=数据段；材质 0xa4 步/层 0x48 步；层序号 esi 跨材质累加）")
    IA(0x6F7767AE, "cmp dword ptr [eax + 0xc8], esi", "支选择=CAnimData+0xc8")
    IA(0x6F776801, "add edi, 0x48", "层步长 0x48")
    IA(0x6F776812, "add ecx, 0xa4", "材质步长 0xa4")
    IA(0x6F7767D7, "push esi", "实参 2=层全局序号")
    IA(0x6F7767DD, "push edi", "实参 1=层记录")
    IA(0x6F7767DE, "call 0x6f785260", "支 A 追加站")
    IA(0x6F77684C, "call 0x6f785260", "支 B 追加站")
    A(sorted(b.rel_callers(0x6F785260)) == [(0x6F7767DE, "call"), (0x6F77684C, "call")], "FUN_6f785260 直呼站恰两处（均层遍历体内）")
    lines.append("B7 追加体 FUN_6f785260（ECX=CAnimData，EDX=数据段；栈参=层记录, 层序号, 旗）")
    IA(0x6F78526A, "cmp dword ptr [esi + 0x30], 0", "门=[层+0x30]（KMTA 键数）≠0")
    IA(0x6F785270, "mov eax, dword ptr [edx + 0x8c]", "旧计数=数据段+0x8c")
    IA(0x6F78527B, "shl ecx, 5", "记录=带基+旧计数×0x20")
    IA(0x6F78527F, "add ecx, dword ptr [edx + 0x88]", "带基=数据段+0x88")
    IA(0x6F785285, "mov dword ptr [edx + 0x8c], eax", "计数=旧+1")
    IA(0x6F78528F, "mov dword ptr [ecx + 0x1c], eax", "记录+0x1c=层全局序号")
    IA(0x6F785292, "lea eax, [esi + 0x2c]", "轨源=层+0x2c（KMTA 轨）")
    IA(0x6F785298, "call 0x6f780270", "→通用轨构造体 FUN_6f780270")
    A(sorted(b.rel_callers(0x6F780270)) == [(0x6F78523C, "call"), (0x6F785298, "call"), (0x6F7863AC, "call")],
      "FUN_6f780270 直呼站恰三处（GEOA 记录 0x6f78523c／KMTA 记录 0x6f785298／薄壳 0x6f7863ac）")
    lines.append("B8 GEOA 记录构建体 FUN_6f785170：无门逐 GEOA 追加 CAnimGeoset（0x3c 步，+0x38=geoset id）")
    IA(0x6F785181, "mov edi, eax", "旧计数=数据段+0x34")
    IA(0x6F78518B, "shl esi, 4", "记录=带基+旧计数×0x3c")
    IA(0x6F785199, "mov dword ptr [ebx + 0x34], eax", "计数=旧+1（无门）")
    IA(0x6F785236, "mov dword ptr [ecx + 0x38], eax", "记录+0x38=geoset id")
    IA(0x6F78523C, "call 0x6f780270", "KGAO 轨→记录+0x00")
    lines.append("B9 帧字节写方 FUN_6f77c440（ECX=求值上下文；环体=记录带逐条）")
    IA(0x6F77C44D, "mov ebx, dword ptr [edx + 0x8c]", "计数=数据段+0x8c")
    IA(0x6F77C453, "mov esi, dword ptr [edx + 0x88]", "带基=数据段+0x88")
    IA(0x6F77C45D, "mov edi, dword ptr [eax + 0xbc]", "定位槽带=节点+0xbc")
    IA(0x6F77C482, "mov ecx, esi", "ECX=记录")
    IA(0x6F77C484, "call 0x6f77a940", "→标量采样器")
    IA(0x6F77C489, "test eax, eax", "采样器返 0 即跳过")
    IA(0x6F77C48B, "je 0x6f77c4d7", "→下一条记录")
    IA(0x6F77C4CE, "mov eax, dword ptr [esi + 0x1c]", "帧字节偏移=记录+0x1c（层序号）")
    IA(0x6F77C4D4, "mov byte ptr [ecx + eax], dl", "写帧字节数组[层序号]")
    IA(0x6F77C4DA, "add esi, 0x20", "记录步长 0x20")
    lines.append("B10 标量采样器 FUN_6f77a940（ECX=轨对象；栈参=上下文, 定位槽, 缺省, 出参）")
    IA(0x6F77A946, "cmp dword ptr [esi + 4], 0", "门 1：轨键数==0 → 返 0")
    IA(0x6F77A950, "ret 0x10", "")
    IA(0x6F77A969, "test byte ptr [ecx + 0x54], 1", "门 2：节点 +0x54 bit0（已求值旗）置位且 n<=1 → 返 0")
    IA(0x6F77A975, "ret 0x10", "")
    IA(0x6F77A97A, "jne 0x6f77a992", "n==1 首遍→单键取值")
    IA(0x6F77A989, "mov eax, 1", "n==0 首遍→*出参=*缺省，返 1")
    IA(0x6F77A998, "call 0x6f77aa80", "单键体 FUN_6f77aa80")
    IA(0x6F77A9C2, "call 0x6f77a720", "n>1→分派体")
    IA(0x6F77A9C9, "mov eax, 1", "")
    IA(0x6F77AA8D, "mov ecx, dword ptr [eax + 4]", "FUN_6f77aa80：出参=键+4（键值）")
    IA(0x6F77CF50, "or dword ptr [ecx + 0x54], 1", "FUN_6f77cf50：节点+0x54 |= 1")
    A(sorted(b.rel_callers(0x6F77CF50)) == [(0x6F77CC14, "call"), (0x6F77CDB4, "call")], "FUN_6f77cf50 直呼站=cab0 尾 0x6f77cc14＋cc30 尾 0x6f77cdb4")
    IA(0x6F77C264, "mov eax, dword ptr [ecx + 0x44]", "分派 FUN_6f77c260：EDX=节点+0x44（数据段）")
    IA(0x6F77C260, "test byte ptr [ecx + 0x54], 0x80", "")
    IA(0x6F77C010, "mov dword ptr [ecx], eax", "上下文初始化 FUN_6f77bfe0：ctx[0]=节点")
    IA(0x6F77C02A, "mov dword ptr [ecx + 4], eax", "ctx[1]=数据段")
    IA(0x6F77C045, "mov dword ptr [ecx + 0x44], eax", "ctx+0x44=模型+0x10")
    IA(0x6F77CD5A, "call 0x6f77c440", "cc30 支调帧字节写方")
    IA(0x6F77CBBC, "call 0x6f77c3d0", "cab0 支调 KGAO 施加环 FUN_6f77c3d0")
    IA(0x6F77CD51, "call 0x6f77c3d0", "cc30 支调 KGAO 施加环 FUN_6f77c3d0")
    lines.append("B11 KGAO 施加 FUN_6f77b710：缺省=1.0f、写色基条目 +3（非帧字节）")
    IA(0x6F77B716, "cmp dword ptr [edx + 4], 0", "门：CAnimGeoset 记录键数==0→不写")
    IA(0x6F77B726, "mov dword ptr [ebp - 8], 0x3f800000", "缺省=1.0f")
    IA(0x6F77B73C, "call 0x6f77a940", "")
    IA(0x6F77B743, "je 0x6f77b791", "采样器返 0→不写")
    IA(0x6F77B78E, "mov byte ptr [ecx + 3], al", "写色基条目 +3（基 alpha 字节）")
    lines.append("")

    # ================= Q2 =================
    lines.append("C. Q2 采样核键范围构造与采样支路")
    lines.append("C1 通用轨构造体 FUN_6f780270（栈参=源轨, 目的轨, 维/旗；EDX=数据段）")
    IA(0x6F78027E, "mov eax, dword ptr [edi + 0x10]", "源+0x10=插值类型")
    IA(0x6F7802BE, "cmp dword ptr [edi + 4], 0", "源键数==0→不建")
    IA(0x6F7802CB, "cmp dword ptr [edx + 0x1c], 0", "数据段+0x1c（序列数）==0→不建")
    IA(0x6F7802E0, "mov dword ptr [ebx + 0x14], eax", "目的+0x14=全局序列号（源+0x14）")
    IA(0x6F7802F6, "mov dword ptr [ebx + 0x18], ecx", "目的+0x18=插值类型")
    IA(0x6F7802FE, "call 0x6f788c30", "分配逐序列 {首帧,帧数} 数组→目的+0xc")
    IA(0x6F780352, "add eax, 0x18", "实参=数据段+0x18（序列记录带）")
    IA(0x6F780356, "call 0x6f78a090", "尾调帧范围构造体")
    RANGE_CALLERS = [(0x6F780356, "call"), (0x6F780456, "call"), (0x6F780556, "call"), (0x6F780656, "call"),
                    (0x6F780756, "call"), (0x6F780856, "call"), (0x6F780956, "call"), (0x6F780A56, "call"),
                    (0x6F780AE2, "call"), (0x6F780B62, "call"), (0x6F786012, "call")]
    A(b.rel_callers(0x6F78A090) == RANGE_CALLERS, "FUN_6f78a090 直呼站=11 处（轨构造体族 0x6f780270+k×0x100 尾部 10 站+0x6f786012）——全轨族共用同一帧范围构造体")
    lines.append("  FUN_6f78a090 直呼站=%s" % ", ".join("0x%08x" % c for c, _ in RANGE_CALLERS))
    lines.append("C2 **帧范围构造体 FUN_6f78a090**（ECX=轨；实参=序列记录带）：闭区间 [start,end]")
    IA(0x6F78A097, "cmp dword ptr [edi + 0x14], -1", "全局轨（gseq!=-1）→直接返回")
    IA(0x6F78A10B, "call 0x6f78a000", "逐序列数组分配")
    IA(0x6F78A11D, "mov ebx, dword ptr [eax]", "ebx=序列记录（+0=start,+4=end）")
    IA(0x6F78A131, "mov dword ptr [edx + 4], 0", "逐序列帧数=0")
    IA(0x6F78A142, "cmp eax, dword ptr [ebx + 4]", "跳过环：键时 > end → 出")
    IA(0x6F78A145, "jg 0x6f78a15b", "")
    IA(0x6F78A147, "cmp eax, dword ptr [ebx]", "跳过环：键时 >= start → 出")
    IA(0x6F78A149, "jge 0x6f78a15b", "")
    IA(0x6F78A14F, "call 0x6f789e30", "否则跳一键（键时 < start）")
    IA(0x6F78A161, "mov dword ptr [edx], esi", "逐序列首帧=游标")
    IA(0x6F78A16A, "cmp eax, dword ptr [ebx + 4]", "计数环：键时 > end → 停")
    IA(0x6F78A16D, "jg 0x6f78a185", "")
    IA(0x6F78A16F, "inc dword ptr [edx + 4]", "帧数+1（键时 <= end 计入）")
    IA(0x6F78A188, "add edx, 8", "逐序列记录 8B")
    IA(0x6F78A18B, "add ebx, 0x8c", "序列记录 0x8c 步")
    lines.append("C3 定位体 FUN_6f789eb0（ECX=轨；栈参=出参定位槽, 上下文）")
    IA(0x6F789EB9, "mov edx, dword ptr [edi + 0x14]", "gseq")
    IA(0x6F789EBC, "cmp edx, -1", "")
    IA(0x6F789EC1, "cmp dword ptr [edi + 4], 0", "全局支：键数==0→返 0")
    IA(0x6F789EFB, "mov eax, dword ptr [edi + 0xc]", "序列支：逐序列数组")
    IA(0x6F789F02, "movzx ebx, byte ptr [esi + 0x58]", "序列号=节点+0x58")
    IA(0x6F789F0C, "mov eax, dword ptr [eax + 4]", "帧数")
    IA(0x6F789F12, "test eax, eax", "帧数==0→返 0")
    IA(0x6F789F22, "cmp dword ptr [edx + 0x1c], 0", "序列数==0→直接返帧数")
    IA(0x6F789F33, "mov eax, dword ptr [eax + ecx*8]", "时间=节点+8[序列]（0x10 步记录）")
    IA(0x6F789F3F, "mov eax, dword ptr [edx + 0x18]", "序列记录带=数据段+0x18")
    IA(0x6F789F42, "mov eax, dword ptr [ecx + eax + 4]", "序列 end=记录+4")
    IA(0x6F789F49, "mov eax, dword ptr [esi + 0x54]", "节点旗标")
    IA(0x6F789F51, "test al, 1", "bit0 置位→帧对钳 [首,末]")
    IA(0x6F789F7B, "call 0x6f789830", "前向扫描")
    IA(0x6F789F85, "call 0x6f789940", "帧 A 记录")
    IA(0x6F789F93, "sub ecx, dword ptr [eax]", "帧内分=时间−t(帧 A)")
    IA(0x6F789F98, "cmp edx, 1", "单键→帧 B=帧 A 返 1")
    IA(0x6F789F9F, "mov dword ptr [esi + 4], eax", "")
    IA(0x6F789FB2, "cmp ecx, dword ptr [eax + ebx*8]", "帧 A==首帧")
    IA(0x6F789FBD, "cmp dword ptr [eax], edx", "且 t(首帧)>时间")
    IA(0x6F789FC2, "jle 0x6f789fd5", "")
    IA(0x6F789FC4, "push dword ptr [ebp - 0xc]", "→以序列 end 重扫（帧 A=末键）")
    IA(0x6F789FCB, "call 0x6f789830", "")
    IA(0x6F789FE4, "cmp edi, eax", "帧 B=帧 A==末键?末键:帧 A+1（无回绕）")
    IA(0x6F789FEB, "mov dword ptr [esi + 4], ecx", "")
    IA(0x6F789FE8, "lea ecx, [edi + 1]", "")
    lines.append("C4 前向扫描 FUN_6f789830（ECX=轨；栈参=序列号, 起始下标, 时刻）")
    IA(0x6F789841, "mov eax, dword ptr [esi + 4]", "帧数")
    IA(0x6F789847, "cmp eax, 1", "帧数==1→返首帧")
    IA(0x6F78984C, "mov eax, dword ptr [esi]", "")
    IA(0x6F789863, "cmp ecx, dword ptr [eax]", "时刻<t(起始帧)→从首帧起扫")
    IA(0x6F78986C, "mov edi, eax", "edi=首帧")
    IA(0x6F789888, "jl 0x6f7898ad", "时刻<t(下一帧)→停")
    IA(0x6F7898AD, "mov eax, edi", "返「时刻<=t 的末帧」")
    lines.append("C5 分派体 FUN_6f77a720（ECX=轨；栈参=定位槽, 跨度, 出参）")
    IA(0x6F77A72B, "push dword ptr [ebx]", "")
    IA(0x6F77A732, "push dword ptr [ebx + 4]", "")
    IA(0x6F77A747, "call 0x6f78a1b0", "跨度=FUN_6f78a1b0(a,b,段长)")
    IA(0x6F77A74E, "je 0x6f77a774", "跨度 0→插值类型 0/帧内分 0")
    IA(0x6F77A765, "divss xmm1, xmm0", "帧内分=定位槽[2]/跨度")
    IA(0x6F77A76C, "ja 0x6f77a80b", "插值类型>3→不写直接返")
    jt = [b.word(0x6F77A814 + i * 4) for i in range(4)]
    lines.append("  分派跳转表 @0x6f77a814 = %s" % ", ".join("0x%08x" % v for v in jt))
    A(jt == [0x6F77A780, 0x6F77A797, 0x6F77A7C0, 0x6F77A7E9], "跳转表四臂={0:0x6f77a780, 1:0x6f77a797, 2:0x6f77a7c0, 3:0x6f77a7e9}")
    IA(0x6F77A783, "call 0x6f77bb40", "臂 0：帧 A")
    IA(0x6F77A78B, "mov ecx, dword ptr [eax + 4]", "臂 0：出参=帧 A 值")
    IA(0x6F77A7B4, "call 0x6f789b90", "臂 1：线性 FUN_6f789b90")
    IA(0x6F77A7DD, "call 0x6f789ab0", "臂 2：Hermite 基表 FUN_6f789ab0")
    IA(0x6F77A806, "call 0x6f789a00", "臂 3：Bezier 基表 FUN_6f789a00")
    IA(0x6F78A1BB, "sub eax, dword ptr [ecx]", "跨度体 FUN_6f78a1b0：t(b)−t(a)")
    IA(0x6F78A1BF, "add eax, dword ptr [ebp + 0x10]", "负则 +段长")
    lines.append("C6 节点采样器帧 b 回绕 FUN_6f77b2a0（ECX=轨；栈参=序列号, 帧 a 下标）")
    IA(0x6F77B2A3, "mov ecx, dword ptr [ecx + 0xc]", "")
    IA(0x6F77B2B3, "dec ecx", "末键下标=首帧+帧数−1")
    IA(0x6F77B2B8, "jne 0x6f77b2c0", "")
    IA(0x6F77B2BA, "mov eax, edx", "帧 a==末键→帧 b=首帧（回绕）")
    IA(0x6F77B2C0, "inc eax", "否则帧 a+1")
    lines.append("C7 节点 vec3 采样器 FUN_6f77aad0（ECX=轨；EDX=上下文；栈参=定位槽, 出参, 缺省）")
    IA(0x6F77AAE5, "movss dword ptr [ebx + 8], xmm0", "出参三分量先置缺省")
    IA(0x6F77AAF3, "mov eax, dword ptr [esi + 4]", "键数==0→返 0")
    IA(0x6F77AAFB, "je 0x6f77ae10", "")
    IA(0x6F77ABAF, "mov eax, dword ptr [eax + edx*8 + 4]", "序列支：帧数")
    IA(0x6F77ABB8, "je 0x6f77ae05", "帧数==0→返 0（出参=缺省）")
    IA(0x6F77ABFE, "je 0x6f77ac17", "节点旗标 bit0 置位→帧对钳 [首,首+1]")
    IA(0x6F77AC1F, "call 0x6f789830", "")
    IA(0x6F77AC5B, "cmp edx, dword ptr [eax + ecx*8]", "帧 A==首帧")
    IA(0x6F77AC66, "cmp dword ptr [ebx], eax", "且 t(首帧)>时间")
    IA(0x6F77AC6B, "jle 0x6f77ac81", "且 t(首帧)>时间→以序列 end 重扫")
    IA(0x6F77AC74, "call 0x6f789830", "")
    IA(0x6F77AC87, "sub eax, dword ptr [edx]", "帧内分=时间−t(重扫前帧 A 指针=首帧)")
    IA(0x6F77AC8E, "call 0x6f77b2a0", "帧 b（末键回绕首帧）")
    IA(0x6F77AD00, "jns 0x6f77ad15", "跨度负则 +序列长")
    IA(0x6F77AD32, "ja 0x6f77acbd", "插值类型>3→不写返 1")
    jt2 = [b.word(0x6F77AE1C + i * 4) for i in range(4)]
    A(jt2 == [0x6F77AD42, 0x6F77AD5F, 0x6F77ADC9, 0x6F77ADE7], "跳转表四臂={0:帧 A, 1:线性, 2:FUN_6f789b10, 3:FUN_6f789a60}")
    IA(0x6F77ADD4, "call 0x6f789b10", "臂 2")
    IA(0x6F77ADF2, "call 0x6f789a60", "臂 3")
    IA(0x6F77AE07, "xor eax, eax", "n==0 支返 0")
    lines.append("C8 节点四元数采样器 FUN_6f77ae30（缺省恒等=(0,0,0,1)@0x6f95fec0；实部在末）")
    qid = [b.word(0x6F95FEC0 + i * 4) for i in range(4)]
    A(qid == [0, 0, 0, 0x3F800000], "常量 0x6f95fec0 = (0,0,0,1.0)（引擎恒等四元数的存储形）")
    lines.append("  0x6f95fec0 = %s" % ", ".join("0x%08x" % v for v in qid))
    IA(0x6F77AE39, "movaps xmm0, xmmword ptr [0x6f95fec0]", "出参先置恒等")
    IA(0x6F77AE4A, "mov eax, dword ptr [esi + 4]", "键数==0→返 0")
    IA(0x6F77AE52, "je 0x6f77b0cd", "")
    IA(0x6F77AEEB, "mov eax, dword ptr [eax + edx*8 + 4]", "帧数")
    IA(0x6F77AEF4, "je 0x6f77b0c2", "帧数==0→返 0")
    IA(0x6F77AFAD, "call 0x6f789830", "以序列 end 重扫")
    IA(0x6F77AFC4, "call 0x6f77b2a0", "帧 b 回绕")
    IA(0x6F77B0B3, "call 0x6f883ca0", "臂 1=slerp")
    IA(0x6F77B07E, "call 0x6f883fa0", "臂 2=squad")
    IA(0x6F77B090, "mov eax, 1", "")
    IA(0x6F77B0C4, "xor eax, eax", "n==0 支返 0")
    lines.append("C9 节点三施加体：位移缺省生效、旋转/缩放返 0 不施加")
    IA(0x6F77BBCA, "call 0x6f77aad0", "位移 FUN_6f77bb80：调 vec3 采样器")
    IA(0x6F77BBCF, "movss xmm1, dword ptr [ebp - 4]", "返回值不测——出参（含缺省 0）直接进平移列")
    IA(0x6F77B5AB, "call 0x6f77ae30", "旋转 FUN_6f77b560：调四元数采样器")
    IA(0x6F77B5B0, "mov dword ptr [ebp - 4], eax", "返回值存局部")
    IA(0x6F77B5F5, "cmp dword ptr [ebp - 4], 0", "返 0")
    IA(0x6F77B5F9, "jne 0x6f77b5ff", "")
    IA(0x6F77B5FB, "test edi, edi", "且混合计数<=0")
    IA(0x6F77B5FD, "jle 0x6f77b60e", "→不施加旋转")
    IA(0x6F77B609, "call 0x6f1aac70", "→施加")
    IA(0x6F77B684, "call 0x6f77aad0", "缩放 FUN_6f77b620：调 vec3 采样器")
    IA(0x6F77B6F6, "call 0x6f780230", "缩放施加体")
    lines.append("C10 TRS 记录路 vec3 采样器 FUN_6f77d460：出参先置缺省；n==0 返 0（调方不施加）")
    IA(0x6F77D46D, "movdqu xmm0, xmmword ptr [eax]", "")
    IA(0x6F77D471, "movdqu xmmword ptr [edi], xmm0", "出参=缺省（4 浮点）")
    IA(0x6F77D475, "cmp dword ptr [esi + 4], 0", "键数==0→返 0")
    IA(0x6F77D490, "test eax, eax", "")
    IA(0x6F77D492, "jne 0x6f77d49b", "")
    IA(0x6F77D498, "ret 0x10", "n==0 返 0")
    lines.append("C11 全局序列钟：FUN_6f77a1e0 每帧（旗标 0x80）调 FUN_6f77b8a0：time_g=(time_g+delta) mod dur")
    IA(0x6F77A270, "test byte ptr [edi + 0x54], 0x80", "")
    IA(0x6F77A27E, "call 0x6f77b8a0", "")
    IA(0x6F77B8A4, "mov esi, dword ptr [ecx + 0x5c]", "time_g 数组=节点+0x5c")
    IA(0x6F77B8A7, "mov ecx, dword ptr [ecx + 0x60]", "条数=节点+0x60")
    IA(0x6F77B8AB, "mov edi, dword ptr [edx + 0x20]", "时长表=数据段+0x20")
    IA(0x6F77B8BC, "mov eax, dword ptr [esi]", "")
    IA(0x6F77B8BE, "add eax, dword ptr [ebp + 8]", "+delta")
    IA(0x6F77B8C1, "div ebx", "mod dur")
    IA(0x6F77B8C3, "mov dword ptr [esi], edx", "写回余数")
    A(b.rel_callers(0x6F77B8A0) == [(0x6F77A27E, "call")], "FUN_6f77b8a0 唯一直呼站=FUN_6f77a1e0@0x6f77a27e")
    lines.append("C12 全局轨前向扫描 FUN_6f77b1e0（时刻<首键→从首键起；返「时刻<=t 的末帧」）")
    IA(0x6F77B201, "cmp edi, dword ptr [eax + ecx]", "")
    IA(0x6F77B206, "xor edx, edx", "")
    IA(0x6F77B21E, "jl 0x6f77b22e", "")
    lines.append("C13 四元数施加原语 FUN_6f1aac70（ECX=矩阵；栈参=四元数）：实部=+0xc 分量")
    A(b.float_(0x6F95AD98) == 2.0 and b.float_(0x6F950D8C) == 1.0, "常量 0x6f95ad98=2.0、0x6f950d8c=1.0")
    IA(0x6F1AAC7C, "movss xmm0, dword ptr [0x6f95ad98]", "")
    IA(0x6F1AAC8E, "movss xmm4, dword ptr [eax + 8]", "q2=[q+8]")
    IA(0x6F1AAC96, "movss xmm1, dword ptr [eax]", "q0=[q+0]")
    IA(0x6F1AAC9D, "movss xmm5, dword ptr [eax + 4]", "q1=[q+4]")
    IA(0x6F1AACA2, "movss xmm6, dword ptr [eax + 0xc]", "q3=[q+0xc]")
    IA(0x6F1AACAA, "mulss xmm1, xmm0", "2q0")
    IA(0x6F1AACB2, "mulss xmm2, xmm0", "2q1")
    IA(0x6F1AACBD, "mulss xmm3, xmm0", "2q2")
    IA(0x6F1AACCB, "mulss xmm0, xmm1", "q3·2q0")
    IA(0x6F1AACCF, "mulss xmm4, xmm3", "2q2²")
    IA(0x6F1AACDC, "mulss xmm0, xmm1", "q0·2q0")
    IA(0x6F1AACE4, "mulss xmm5, xmm2", "q1·2q1")
    IA(0x6F1AACF0, "mulss xmm0, xmm2", "q0·2q1")
    IA(0x6F1AACF4, "mulss xmm1, xmm3", "q0·2q2")
    IA(0x6F1AAD02, "mulss xmm0, xmm3", "q1·2q2")
    IA(0x6F1AAD0B, "movss xmm1, dword ptr [0x6f950d8c]", "1.0")
    IA(0x6F1AAD18, "movaps xmm0, xmm4", "")
    IA(0x6F1AAD1B, "addss xmm0, xmm5", "2q2²+2q1²")
    IA(0x6F1AAD1F, "mulss xmm6, xmm3", "q3·2q2")
    IA(0x6F1AAD23, "addss xmm5, dword ptr [ebp - 0x10]", "2q1²+2q0²")
    IA(0x6F1AAD2D, "movaps xmm4, xmm1", "")
    IA(0x6F1AAD30, "mulss xmm7, xmm2", "q3·2q1")
    IA(0x6F1AAD39, "subss xmm4, xmm0", "矩阵[0]=1−(2q1²+2q2²)")
    IA(0x6F1AAD49, "subss xmm0, xmm6", "2q0q1−2q2q3")
    IA(0x6F1AAD4D, "addss xmm3, xmm6", "2q0q1+2q2q3")
    IA(0x6F1AAD45, "subss xmm2, xmm7", "2q0q2−2q1q3")
    IA(0x6F1AAD56, "addss xmm6, xmm7", "2q0q2+2q1q3")
    IA(0x6F1AAD5A, "movss dword ptr [ebp - 0x44], xmm4", "存矩阵[0]")
    A((0x6F77B609, "call") in b.rel_callers(0x6F1AAC70), "FUN_6f1aac70 直呼站含节点旋转施加 0x6f77b609")
    lines.append("C14 序列选择入口静态不可达（零桥 E8/E9 rel32 第二通道，互证 E-0302 事实③）")
    A(b.rel_callers(0x6F12FA10) == [], "FUN_6f12fa10 零 E8/E9 直呼/尾跳")
    A(b.rel_callers(0x6F77A450) == [(0x6F12FA2B, "jmp")], "FUN_6f77a450 仅由 FUN_6f12fa10 尾跳进入")
    A(sorted(b.rel_callers(0x6F77B8E0)) == [(0x6F77A489, "call"), (0x6F77A4D3, "call")], "FUN_6f77b8e0 直呼站仅 FUN_6f77a450 两处")
    lines.append("")

    # ================= Q3 =================
    lines.append("D. Q3 提交分拣门与趟记录模式码")
    lines.append("D1 分拣门 FUN_6f1387e0：返「首可见趟（帧字节≠0）槽 fmt<2」；无可见趟→1")
    IA(0x6F138824, "cmp dword ptr [esi + 0x18], 2", "槽条目 +0x18（fmt）<2")
    IA(0x6F138829, "setl al", "")
    IA(0x6F13880A, "cmp byte ptr [edi + ecx], 0", "帧字节≠0=可见")
    IA(0x6F138813, "add eax, 0x2c", "趟记录 0x2c 步")
    IA(0x6F138810, "add esi, 0x24", "槽条目 0x24 步")
    IA(0x6F13881B, "mov eax, 1", "")
    lines.append("D2 提交体 FUN_6f1375c0：门真→逐趟记录带 DAT_6fbc6bb0（0x14 步）；门假（fmt>=2）→FUN_6f137af0")
    IA(0x6F1375FF, "cmp byte ptr [eax + ecx*8 + 3], 0", "色基 alpha 字节≠0 才提交")
    IA(0x6F137611, "call 0x6f1387e0", "")
    IA(0x6F137616, "test eax, eax", "")
    IA(0x6F137618, "jne 0x6f137641", "门真→0x6f137641 逐趟带")
    IA(0x6F137637, "call 0x6f137af0", "门假→距离带追加体")
    IA(0x6F13768F, "mov edx, dword ptr [0x6fbc6bac]", "逐趟带计数 DAT_6fbc6bac")
    IA(0x6F1376D6, "mov eax, dword ptr [0x6fbc6bb0]", "逐趟带基 DAT_6fbc6bb0")
    IA(0x6F1376DB, "lea ecx, [edx + edx*4]", "记录=基+计数×0x14")
    A(b.rel_callers(0x6F1387E0) == [(0x6F137611, "call")], "FUN_6f1387e0 唯一直呼站=0x6f137611")
    lines.append("D3 距离带追加体 FUN_6f137af0：DAT_6fbc6bc0（0x18 步）整件一条，键=到视点距离平方")
    IA(0x6F137B06, "subss xmm2, dword ptr [0x6fbc6bdc]", "−视点 y")
    IA(0x6F137B0E, "subss xmm1, dword ptr [0x6fbc6bd8]", "−视点 x")
    IA(0x6F137B1B, "subss xmm0, dword ptr [0x6fbc6be0]", "−视点 z")
    IA(0x6F137B44, "cmp esi, dword ptr [0x6fbc6bb8]", "容量 DAT_6fbc6bb8")
    IA(0x6F137B86, "mov ecx, dword ptr [0x6fbc6bc0]", "带基 DAT_6fbc6bc0")
    IA(0x6F137B8C, "lea edx, [eax + eax*2]", "")
    IA(0x6F137B90, "mov dword ptr [0x6fbc6bbc], eax", "计数 DAT_6fbc6bbc")
    IA(0x6F137B98, "mov dword ptr [ecx + edx*8], edi", "记录+0")
    IA(0x6F137BA5, "movss dword ptr [ecx + edx*8 + 8], xmm2", "记录+8=距离平方")
    lines.append("D4 趟记录模式码（FUN_6f13ca00 逐层创建）")
    IA(0x6F13CB45, "call 0x6f13c270", "")
    IA(0x6F13CB4A, "mov dword ptr [ebx + 0x24], eax", "趟记录+0x24=FUN_6f13c270(层)")
    IA(0x6F13CB4D, "call 0x6f13c1b0", "")
    IA(0x6F13CB52, "mov dword ptr [ebx + 0x20], eax", "趟记录+0x20=FUN_6f13c1b0(层)")
    IA(0x6F13CB2B, "mov eax, dword ptr [ecx]", "")
    IA(0x6F13CB2D, "mov dword ptr [ebx + 0x1c], eax", "趟记录+0x1c=帧字节计数器（层序号）")
    IA(0x6F13CB30, "inc dword ptr [ecx]", "")
    IA(0x6F13CB32, "test byte ptr [edi + 4], 2", "层 shading bit1（SphereEnvMap）")
    IA(0x6F13CB38, "or eax, 0xffffffff", "→趟记录+0x14=−1")
    IA(0x6F13CB3D, "mov eax, dword ptr [edi + 0x28]", "否则=层+0x28")
    IA(0x6F13CB42, "mov dword ptr [ebx + 0x14], eax", "")
    IA(0x6F13C1B0, "xor eax, eax", "FUN_6f13c1b0：缺省 0")
    IA(0x6F13C1B2, "test byte ptr [ecx + 4], 1", "Unshaded 位")
    IA(0x6F13C1B6, "mov ecx, 1", "")
    IA(0x6F13C1BB, "cmovne eax, ecx", "→1/0")
    IA(0x6F13C270, "test byte ptr [ecx + 4], 2", "FUN_6f13c270：SphereEnvMap 位→0xb")
    IA(0x6F13C276, "mov eax, 0xb", "")
    IA(0x6F13C27E, "cmp dword ptr [ecx + 0x24], -1", "层+0x24!=-1→0xc，否则 0xa")
    IA(0x6F13C285, "lea eax, [eax*2 + 0xa]", "")
    lines.append("D5 趟记录+0x20 消费站 FUN_6f13aba0（ECX=趟记录；EDX=色基条目）：按 Unshaded 改写材质色通道取向")
    IA(0x6F13ABA0, "test byte ptr [ecx + 0x20], 1", "")
    IA(0x6F13ABAE, "je 0x6f13abd2", "")
    IA(0x6F13ABB0, "mov ecx, 2", "Unshaded：通道 2←色基 RGB")
    IA(0x6F13ABB5, "call 0x6f0e3710", "")
    IA(0x6F13ABC1, "shl eax, 0x18", "通道 1←色基 alpha<<24")
    IA(0x6F13ABCB, "call 0x6f0e3710", "")
    IA(0x6F13ABD2, "mov ecx, 1", "受光：通道 1←色基")
    IA(0x6F13ABD7, "call 0x6f0e3710", "")
    IA(0x6F13ABE4, "mov dword ptr [eax], 0", "通道 2←0")
    IA(0x6F13ABEA, "call 0x6f0e3710", "")
    lines.append("D6 设备态记录消费 FUN_6f0e5840 只拷 6 dword（record[0..5]→ctx+0x38c..0x3a3），不读 +0x1c/+0x20")
    IA(0x6F0E584F, "movdqu xmm0, xmmword ptr [edx]", "")
    IA(0x6F0E585D, "movq xmm0, qword ptr [edx + 0x10]", "")
    IA(0x6F0E5868, "movq qword ptr [eax + 0x10], xmm0", "")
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
