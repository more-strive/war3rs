# probe_e0264d_selvis_static.py -- SELVIS-EV（E-0264 增补四）选圈槽显隐/析构/刷新输入静态字节钉探针（2026-12-07）
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面：U-SP1 裁决（FUN_6f76f910=按旗显隐设体／FUN_6f73ddc0=slot+4 bit1 置清／ShowImage native 极性＋无效柄守卫
#     ／生命周期两支 xor edx/edx=ebx+1 站级）；U-SP2 裁决（FUN_6f67a100=三圈重定标非释放：+0x44/+0x48 用 vt 尺度
#     ／+0x278 用 GEAR('AllyOffset')×('ScaleFactor')+尺度／FUN_6f76f5f0=ecx=柄 edx=&{w,h} Dotted=bit8 现值
#     ／FUN_6f72d160=bit8 读站／CUnit ctor FUN_6f643580 基类带初始化／基类析构 FUN_6f637140=圈槽释放站）；U-SP3
#     （vt+0x188=0x6f66e9c0→FUN_6f1c3330(本机槽)+0x34→FUN_6f272c50(+0x1e8)→FUN_6f272bc0 'glab'+非隐藏+成员链
#     ／FF /2 0x188 间接调用 4 站）；U-SP4（真 vt+0xe0=0x6f666ce0：可走旗=(unit+0x280>>1)&1、位置=+0x284..28c
#     ／FUN_6f637730 [esi+0x4c]==0 门＝脉冲恒高接管旗／FUN_6f67a2e0 与 FUN_6f6740d0 置 1 站／FUN_6f680050 第二消费站
#     ／+0x4c 指令级普查＝disp8 编形）；勘误候选（t1 vt+0xe0/+0xe4 错位；t6「析构释放」改判；SPLAT-EV C 节
#     「bit8 无读者」翻案；FUN_6f30e9a0 极性张力跨域登记）
# 注：[reg+0x4c] 在本二进制为 disp8 编形（0x4c=76 ≤ 127），disp32 字节扫描恒 0——普查走函数序言锚定指令级。
# 用法：python -I probe_e0264d_selvis_static.py <Game.dll> [--write <摘要路径> | --check <摘要路径>]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DELTA_TEXT = 0x6F000C00   # .text/.rdata: VA - delta = file off
DELTA_DATA = 0x6F001800   # .data:  VA 0x6fb59000 raw 0xb57800
DATA_LO, DATA_HI = 0x6FB59000, 0x6FB59000 + 0xA163C
VT_CUNIT = 0x6FA4A704
VT_BASE = 0x6FA4A118      # 呈现带基类 vt（CUnit ctor 基类→派生换装；TD 名 CSharedVisionData 族）

PASS = []
FAIL = []


def check(name, ok, detail=""):
    (PASS if ok else FAIL).append((name, detail))
    print(("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else ""))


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
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.t_va, self.t_off, self.t_size = t[1], t[3], min(t[2], t[4])
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = False

    def off(self, va):
        return va - (DELTA_DATA if DATA_LO <= va < DATA_HI else DELTA_TEXT)

    def dword(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def cstr(self, va, n=64):
        o = self.off(va)
        return self.data[o:o + n].split(b"\0", 1)[0].decode("latin-1")

    def bytes(self, va, n):
        return self.data[self.off(va):self.off(va) + n]

    def disasm(self, va, maxb=4096):
        """线性反汇编到 ret（后随 int3/序言）或 maxb；返回 [(addr, mnem, op)]。"""
        o = self.off(va)
        code = self.data[o:o + maxb]
        out = []
        for i in self.md.disasm(code, va):
            out.append((i.address, i.mnemonic, i.op_str))
            if i.mnemonic == "ret":
                nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        return out

    def ops(self, va, maxb=4096):
        return ["%s %s" % (m, o) for _, m, o in self.disasm(va, maxb)]

    def e8_callers(self, target):
        """全 .text E8 rel32 直呼普查（字节精确）。"""
        tb = self.bytes(self.t_va, self.t_size)
        hits = []
        for i in range(len(tb) - 5):
            if tb[i] == 0xE8:
                rel = struct.unpack_from("<i", tb, i + 1)[0]
                if self.t_va + i + 5 + rel == target:
                    hits.append(self.t_va + i)
        return hits

    def prologue_scan(self):
        """函数序言（55 8B EC）锚定线性反汇编并集 → [(addr,mnem,op,host)]（指令级普查基座）。"""
        tb = self.bytes(self.t_va, self.t_size)
        starts = [self.t_va + i for i in range(len(tb) - 3)
                  if tb[i] == 0x55 and tb[i + 1] == 0x8B and tb[i + 2] == 0xEC]
        rows = []
        for p in starts:
            o = p - self.t_va
            for i in self.md.disasm(tb[o:o + 2048], p):
                rows.append((i.address, i.mnemonic, i.op_str, p))
                if i.mnemonic == "ret":
                    break
        return rows


def subseq(hay, needle):
    """needle 子序列（邻接）命中于 hay 字符串列表。"""
    n = len(needle)
    return any(hay[i:i + n] == needle for i in range(len(hay) - n + 1))


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else \
        r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
    mode = ""
    sum_path = ""
    if "--write" in sys.argv:
        mode = "write"
        sum_path = sys.argv[sys.argv.index("--write") + 1]
    elif "--check" in sys.argv:
        mode = "check"
        sum_path = sys.argv[sys.argv.index("--check") + 1]

    g = Img(path)
    sha = hashlib.sha256(g.data).hexdigest()
    check("§0 Game.dll sha256 身份", sha == GAME_SHA, sha)
    check("§0 [0x6fa4a100]=0xffffffff（圈柄无效哨兵常量）",
          g.dword(0x6FA4A100) == 0xFFFFFFFF, hex(g.dword(0x6FA4A100)))

    # ---------- §1 U-SP1：显隐设体与 ShowImage 极性 ----------
    check("§1.1 vt 槽表：+0xe0=0x6f666ce0／+0xe4=0x6f650050（t1 错位勘误候选）",
          g.dword(VT_CUNIT + 0xE0) == 0x6F666CE0 and g.dword(VT_CUNIT + 0xE4) == 0x6F650050,
          "+e0=%08x +e4=%08x" % (g.dword(VT_CUNIT + 0xE0), g.dword(VT_CUNIT + 0xE4)))
    check("§1.1 vt 槽表：+0x188=0x6f66e9c0／+0x1c4=0x6f67a1e0／+0x108=0x6f67a1d0／+0x88=0x6f653150",
          g.dword(VT_CUNIT + 0x188) == 0x6F66E9C0 and g.dword(VT_CUNIT + 0x1C4) == 0x6F67A1E0
          and g.dword(VT_CUNIT + 0x108) == 0x6F67A1D0 and g.dword(VT_CUNIT + 0x88) == 0x6F653150)

    f910 = g.ops(0x6F76F910, 32)
    check("§1.2 FUN_6f76f910=显隐设体薄壳（push edx/push ecx→6f771060 ctx→6f73ddc0；in ECX=柄 EDX=旗）",
          f910[:2] == ["push edx", "push ecx"] and "call 0x6f771060" in f910
          and "mov ecx, eax" in f910 and "call 0x6f73ddc0" in f910
          and any(x.startswith("ret") for x in f910))
    ddc0 = g.ops(0x6F73DDC0, 96)
    check("§1.3 FUN_6f73ddc0 体：cmp [ebp+0xc],0 分歧——非 0→or [slot+4],2（bit1 置）／0→and ~2（bit1 清）",
          "cmp dword ptr [ebp + 0xc], 0" in ddc0 and "mov esi, ecx" in ddc0
          and "or dword ptr [eax + edx + 4], 2" in ddc0
          and "and dword ptr [eax + ecx + 4], 0xfffffffd" in ddc0
          and ddc0.count("mov eax, dword ptr [esi + 0x2cc]") == 2
          and ddc0.count("shl edx, 5") + ddc0.count("shl ecx, 5") == 2 and "ret 8" in ddc0,
          "slot 基址=[ctx+0x2cc]+柄×160（lea eax+eax*4;shl 5）")
    nat = g.ops(0x6F1F7E00, 32)
    check("§1.4 ShowImage native 0x6f1f7e00：ecx=[ebp+8]=柄、cmp -1 守卫、edx=[ebp+0xc]=旗、尾跳 6f76f910",
          "mov ecx, dword ptr [ebp + 8]" in nat and "cmp ecx, -1" in nat
          and "mov edx, dword ptr [ebp + 0xc]" in nat and "jmp 0x6f76f910" in nat
          and len(g.disasm(0x6F1F7E00, 64)) == 10, "%d ins" % len(g.disasm(0x6F1F7E00, 64)))
    lc = g.ops(0x6F637360, 512)
    check("§1.5 生命周期取消支：xor edx,edx→call 0x6f76f910（旗=0=bit1 清=隐藏）@0x6f63745f/61",
          subseq(lc, ["xor edx, edx", "call 0x6f76f910"]))
    check("§1.6 生命周期重检支：mov ecx,[esi+0x48]→lea edx,[ebx+1]→call 0x6f76f910（旗=1=bit1 置=显示）@0x6f637443/46/49",
          subseq(lc, ["mov ecx, dword ptr [esi + 0x48]", "lea edx, [ebx + 1]", "call 0x6f76f910"]),
          "ebx==0 支内 ebx+1==1；Ghidra 无参显示折叠 edx=「再上色+显示」非「隐藏」")
    c7c0 = g.ops(0x6F73C7C0, 64)
    check("§1.7 FUN_6f73c7c0 呈色对读：[ebp+8]=柄→slot 基、[ebp+0xc]=&色 deref→[slot+0x48]、ret 8",
          "mov eax, dword ptr [ebp + 8]" in c7c0
          and "mov dword ptr [ecx + edx + 0x48], eax" in c7c0 and "ret 8" in c7c0)
    callers = g.e8_callers(0x6F76F910)
    want = [0x6F637449, 0x6F637461, 0x6F637605, 0x6F63D941, 0x6F67A51B, 0x6F67C545,
            0x6F67C56B, 0x6F67C67D, 0x6F67C68E, 0x6F67C75D, 0x6F67C783, 0x6F67C78F, 0x6F680367]
    check("§1.8 FUN_6f76f910 E8 直呼普查=13 站 7 E8 宿主（+ShowImage jmp 宿主=t5 八宿主对合）",
          callers == want, " ".join(hex(a) for a in callers))

    # ---------- §2 U-SP2：析构=三圈重定标，基类析构=释放 ----------
    dop = g.ops(0x6F67A100, 256)
    check("§2.1 FUN_6f67a100 尺度源：vt+0x1c4(param)→fstp [ebp-4]；GEAR('SelectionCircle','ScaleFactor')→[ebp-8]",
          "mov esi, ecx" in dop and "mov eax, dword ptr [eax + 0x1c4]" in dop
          and "fstp dword ptr [ebp - 4]" in dop
          and "mov edx, 0x6f98dc78" in dop and "mov ecx, 0x6f989524" in dop
          and "call 0x6f02a2f0" in dop and "fstp dword ptr [ebp - 8]" in dop,
          "vt+0x1c4=尺度计算非「停」（t6 措辞勘误）")
    check("§2.2 FUN_6f67a100 第二 GEAR 键='AllyOffset'@0x6fa4acd8（目标圈加项=AllyOffset×ScaleFactor）",
          "mov edx, 0x6fa4acd8" in dop and g.cstr(0x6FA4ACD8) == "AllyOffset"
          and "fmul dword ptr [ebp - 8]" in dop and "fadd dword ptr [ebp - 4]" in dop)
    check("§2.3 FUN_6f67a100 三柄门=cmp [esi+0x44/0x48/0x278],[0x6fa4a100](=-1)",
          dop.count("mov eax, dword ptr [0x6fa4a100]") == 3
          and dop.count("cmp ecx, eax") == 3 and "mov ecx, dword ptr [esi + 0x44]" in dop
          and "mov ecx, dword ptr [esi + 0x48]" in dop and "mov ecx, dword ptr [esi + 0x278]" in dop)
    check("§2.4 FUN_6f67a100 重建实参：+0x44/+0x48→{[ebp-4],[ebp-4]}（vt 尺度）；+0x278→{[ebp-8],[ebp-8]}（GEAR 积）",
          dop.count("movss xmm0, dword ptr [ebp - 4]") == 2
          and "movss xmm0, dword ptr [ebp - 8]" in dop
          and dop.count("lea edx, [ebp - 0x10]") == 3
          and dop.count("call 0x6f76f5f0") == 3, "每柄 movss×2 写 [ebp-0x10]/[ebp-0xc] 后 call")
    check("§2.5 FUN_6f67a100 尾站 FUN_6f650b10＋ret 4；零 FUN_6f736750/FUN_6f76eff0 释放站",
          "call 0x6f650b10" in dop and "ret 4" in dop
          and "call 0x6f736750" not in dop and "call 0x6f76eff0" not in dop,
          "t6「析构释放三圈柄」改判=三圈重定标")
    rop = g.ops(0x6F76F5F0, 320)
    check("§2.6 FUN_6f76f5f0 头：esi=edx=&{w,h}、edi=ecx=柄；c9d0(ctx,柄,&{w,h})=尺寸 setter",
          rop[8] == "mov esi, edx" and rop[9] == "mov edi, ecx"
          and "call 0x6f771060" in rop and "call 0x6f73c9d0" in rop)
    c9d0 = g.ops(0x6F73C9D0, 128)
    check("§2.7 FUN_6f73c9d0 体：[slot+0x20/0x24]=*edx 对＋FUN_6f7176c0 索引＋or [slot+4],8（脏位）＋ret 8",
          "mov dword ptr [edx + edi + 0x20], eax" in c9d0
          and "mov dword ptr [edx + edi + 0x24], eax" in c9d0
          and "call 0x6f7176c0" in c9d0 and "or dword ptr [eax + edi + 4], 8" in c9d0
          and "ret 8" in c9d0)
    check("§2.8 FUN_6f76f5f0 中段：c8d0(origin 0.5×[0x6f950d88])→FUN_6f72d160 读 bit8→703a70(ecx=&{w,h},edx=名缓冲,0x104,Dotted=bit8现值)→ca20(柄,名缓冲)→6f771125 尾",
          "mulss xmm0, dword ptr [0x6f950d88]" in rop and "call 0x6f73c8d0" in rop
          and "call 0x6f72d160" in rop and "push 0x104" in rop and "call 0x6f703a70" in rop
          and "call 0x6f73ca20" in rop and "call 0x6f771125" in rop,
          "Ghidra 折叠 uVar6=0 勘误：push eax=bit8 读值（变体保留）")
    d160 = g.ops(0x6F72D160, 32)
    check("§2.9 FUN_6f72d160=bit8 读站：(slot_flags>>8)&1（SPLAT-EV C 节「bit8 无读者」翻案候选）",
          "mov eax, dword ptr [ecx + 0x2cc]" in d160 and "shr eax, 8" in d160
          and "and eax, 1" in d160 and "ret 4" in d160)
    check("§2.10 CUnit ctor FUN_6f643580 vt 换装两站：0x6f6435ad mov [esi],0x6fa4a118／0x6f6435d1 mov [esi],0x6fa4a704",
          g.bytes(0x6F6435AD, 6) == bytes.fromhex("c706") + struct.pack("<I", VT_BASE)
          and g.bytes(0x6F6435D1, 6) == bytes.fromhex("c706") + struct.pack("<I", VT_CUNIT))
    check("§2.11 CUnit ctor 基类带初始化字节：+0x44/-1（894644 经 [0x6fa4a100] 载入）／+0x48/-1／+0x4c/0（c7464c00000000）／+0x50/0",
          g.bytes(0x6F6435B8, 3) == bytes.fromhex("894644")
          and g.bytes(0x6F6435C0, 3) == bytes.fromhex("894648")
          and g.bytes(0x6F6435C3, 7) == bytes.fromhex("c7464c00000000")
          and g.bytes(0x6F6435CA, 7) == bytes.fromhex("c7465000000000"))
    bdt = g.ops(0x6F637140, 64)
    check("§2.12 基类析构 FUN_6f637140=圈槽释放站：+0x44≠-1→FUN_6f76eff0、+0x48≠-1→FUN_6f76eff0、尾跳 [vt+0x184]",
          "cmp ecx, -1" in bdt and bdt.count("call 0x6f76eff0") == 2
          and "jmp dword ptr [eax + 0x184]" in bdt, "FUN_6f637150/5d 两站")
    eff = g.e8_callers(0x6F76EFF0)
    check("§2.13 FUN_6f76eff0 E8 直呼普查=17 站（含基类析构两站 0x6f637150/5d）",
          len(eff) == 17 and 0x6F637150 in eff and 0x6F63715D in eff,
          " ".join(hex(a) for a in eff))
    dtor_callers = g.e8_callers(0x6F67A100)
    check("§2.14 FUN_6f67a100 E8 直呼普查=10 站（0x6f653165=vt+0x88 包装体内）",
          len(dtor_callers) == 10 and 0x6F653165 in dtor_callers,
          " ".join(hex(a) for a in dtor_callers))

    # ---------- §3 U-SP3：vt+0x188=本机本地选表成员判定 ----------
    tgt = g.dword(VT_CUNIT + 0x188)
    body = g.ops(tgt, 64)
    check("§3.1 vt+0x188 目标=FUN_6f66e9c0：FUN_6f1c3330([0x6fbe4238],u16[game+0x28])→[记录+0x34]→FUN_6f272c50(该表,unit)",
          tgt == 0x6F66E9C0 and "mov ecx, dword ptr [0x6fbe4238]" in body
          and "movzx eax, word ptr [ecx + 0x28]" in body and "call 0x6f1c3330" in body
          and "mov ecx, dword ptr [eax + 0x34]" in body and "call 0x6f272c50" in body
          and any(x.startswith("ret") for x in body))
    g30 = g.ops(0x6F1C3330, 32)
    check("§3.2 FUN_6f1c3330=槽数组取记录：eax=[ecx+arg*4+0x58]、ret 4",
          "mov eax, dword ptr [ecx + eax*4 + 0x58]" in g30 and "ret 4" in g30)
    c50 = g.ops(0x6F272C50, 32)
    check("§3.3 FUN_6f272c50=尾跳壳：add ecx,0x1e8→jmp FUN_6f272bc0（e0328 本地选表 [sel+0x1e8] 字节对合）",
          "add ecx, 0x1e8" in c50 and "jmp 0x6f272bc0" in c50)
    bc0 = g.ops(0x6F272BC0, 128)
    check("§3.4 FUN_6f272bc0 成员走查：FUN_6f037350 槽域→tag 0x2b61676c('glab') 门→[槽+0x20]==0 非隐藏门→链表 [set+0xc] 逐项 [项+8]==unit→1",
          "cmp dword ptr [eax + 0xc], 0x2b61676c" in bc0
          and "cmp dword ptr [ecx + 0x20], 0" in bc0
          and "cmp dword ptr [eax + 8], esi" in bc0
          and "mov eax, 1" in bc0, "未命中链尾 xor eax,eax 返 0")
    check("§3.5 生命周期重检站：call dword ptr [eax+0x188] @0x6f637413；test edi,edi je→隐藏支／test eax,eax jne→零动作",
          "call dword ptr [eax + 0x188]" in lc and "test edi, edi" in lc
          and "test eax, eax" in lc)
    indirect = []
    tb = g.bytes(g.t_va, g.t_size)
    for i in range(len(tb) - 6):
        if tb[i] == 0xFF and 0x90 <= tb[i + 1] <= 0xBF and (tb[i + 1] >> 3) & 7 == 2 \
                and tb[i + 2:i + 6] == b"\x88\x01\x00\x00":
            indirect.append(g.t_va + i)
    check("§3.6 vt+0x188 间接调用普查=4 站（0x6f470bbe/0x6f637413/0x6f67c52b/0x6f75c8e8）",
          indirect == [0x6F470BBE, 0x6F637413, 0x6F67C52B, 0x6F75C8E8],
          " ".join(hex(a) for a in indirect))

    # ---------- §4 U-SP4：可走旗/位置来源与 +0x4c 恒高接管门 ----------
    f730 = g.ops(0x6F637730, 512)
    check("§4.1 FUN_6f637730：esi=ecx（unit）；双柄门 [esi+0x44]/[esi+0x48] vs -1",
          f730[1] == "mov ebp, esp" and "mov esi, ecx" in f730
          and "cmp dword ptr [esi + 0x44], -1" in f730
          and "cmp dword ptr [esi + 0x48], -1" in f730)
    check("§4.2 FUN_6f637730 可走查询：vt+0xe0(this,&[ebp-0x14]pos,1,-1,&[ebp-4]flag) @0x6f637760；flag≠0→GEAR('ImageWalkableZOffset') else 0",
          "call dword ptr [eax + 0xe0]" in f730 and "mov edx, 0x6f98dc84" in f730
          and "mov ecx, 0x6f989524" in f730 and "call 0x6f02a2f0" in f730
          and "xorps xmm0, xmm0" in f730, "站=0x6f637760/0x6f63776d..")
    check("§4.3 FUN_6f637730 +0x4c 门两圈同形：cmp [esi+0x4c],0 jne 跳 520；520(柄,zOff) 两站；540(柄,&pos) 两站无条件；else 支 GEAR 死载 fstp st(0)",
          f730.count("cmp dword ptr [esi + 0x4c], 0") == 2
          and f730.count("call 0x6f76f520") == 2 and f730.count("call 0x6f76f540") == 2
          and "fstp st(0)" in f730, "站=0x6f63779b/0x6f6377d7 门；0x6f6377a7/0x6f6377e8 520；0x6f6377bf 死载")
    ce0 = g.ops(0x6F666CE0, 128)
    check("§4.4 真 vt+0xe0=FUN_6f666ce0：*flag_out=(unit+0x280>>1)&1；pos=unit+0x284..28c 12B 直拷；A==0/B==-1 早退；else vt+0xe4 转发",
          "mov edi, dword ptr [ebp + 0x14]" in ce0
          and "mov eax, dword ptr [edx + 0x280]" in ce0 and "shr eax, 1" in ce0
          and "and eax, 1" in ce0 and "movq xmm0, qword ptr [edx + 0x284]" in ce0
          and "mov ecx, dword ptr [edx + 0x28c]" in ce0
          and "cmp dword ptr [ebp + 0xc], 0" in ce0 and "cmp ecx, -1" in ce0
          and "mov eax, dword ptr [eax + 0xe4]" in ce0 and "ret 0x10" in ce0)
    p520 = g.ops(0x6F76F520, 32)
    check("§4.5 FUN_6f76f520 脉冲薄壳：delta=[ebp+8]→栈；push edx/push ecx spill→c7e0(柄=ECX,旗=EDX,z=delta)；ret 4",
          "movss xmm0, dword ptr [ebp + 8]" in p520 and "push edx" in p520 and "push ecx" in p520
          and "call 0x6f771060" in p520 and "call 0x6f73c7e0" in p520 and "ret 4" in p520)
    a2op = g.ops(0x6F67A2E0, 0x220)
    check("§4.6 FUN_6f67a2e0 脉冲臂：FUN_6f336c50>0 门→FUN_6f76f520(edx=1,delta=[edi+0x210] 差值)→mov [edi+0x4c],1 @0x6f67a4df",
          "call 0x6f336c50" in a2op and "comiss xmm0, xmm1" in a2op
          and "mov edx, 1" in a2op and "call 0x6f76f520" in a2op
          and g.bytes(0x6F67A4DF, 7) == bytes.fromhex("c7474c01000000"),
          "edi=ecx=this=unit（头 0x6f67a2ed mov edi,ecx）；disp8 编形 c7474c")
    d0 = g.ops(0x6F6740D0, 0x120)
    check("§4.7 驱动 FUN_6f6740d0：ebx=(unit+0x48==-1)；esi=[ebp+8]&[gameobj+0x29c]→FUN_6f637360；esi==0→and [unit+0x280],0xfffffeff（闪选圈旗清站 @0x6f674108）",
          "cmp eax, dword ptr [0x6fa4a100]" in d0 and "and esi, dword ptr [eax + 0x29c]" in d0
          and "call 0x6f637360" in d0
          and g.bytes(0x6F674108, 10) == bytes.fromhex("81a780020000fffeffff")
          and "call 0x6f30e9a0" in d0)
    check("§4.8 FUN_6f637360 E8 直呼普查恰 1=0x6f6740ff（FUN_6f6740d0 内）",
          g.e8_callers(0x6F637360) == [0x6F6740FF])
    o50 = g.ops(0x6F680050, 0x100)
    check("§4.9 第二消费站 FUN_6f680050：三柄≠-1 门→FUN_6f669ca0 位置查询→vt+0xe8→cmp [esi+0x4c],0 同门同 GEAR 形",
          "mov eax, dword ptr [0x6fa4a100]" in o50
          and "cmp dword ptr [esi + 0x44], eax" in o50
          and "cmp dword ptr [esi + 0x278], eax" in o50
          and "cmp dword ptr [esi + 0x48], eax" in o50
          and "call 0x6f669ca0" in o50 and "mov eax, dword ptr [eax + 0xe8]" in o50
          and "cmp dword ptr [esi + 0x4c], 0" in o50 and "mov edx, 0x6f98dc84" in o50)
    rows = g.prologue_scan()
    w4c = [(a, m, o, h) for a, m, o, h in rows
           if m in ("mov", "add", "sub", "and", "or", "xor", "inc", "dec")
           and o.split(",")[0].strip().startswith("dword ptr [")
           and "+ 0x4c]" in o.split(",")[0]
           and "[esp" not in o.split(",")[0] and "[ebp" not in o.split(",")[0]]
    unit_band = [r for r in w4c if 0x6F5E0000 <= r[0] < 0x6F6B0000]
    check("§4.10 [reg+0x4c] 指令级写站普查（序言锚定全 .text）=334 站；单元带 0x6f5e..0x6f6b=49 站、内含 CUnit-this 三站（ctor 0x6f6435c3/FUN_6f67a2e0 0x6f67a4df/FUN_6f6740d0 0x6f674165）",
          len(w4c) == 334 and len(unit_band) == 49
          and any(r[0] == 0x6F6435C3 for r in unit_band)
          and any(r[0] == 0x6F67A4DF for r in unit_band) and any(r[0] == 0x6F674165 for r in unit_band),
          "disp32 直写字节扫描恒 0=[reg+0x4c] 为 disp8 编形")
    check("§4.11 CUnit-this 侧 +0x4c 置 1 站字节：0x6f67a4df／0x6f674165 均 c7474c01000000（mov dword [edi+0x4c],1）；ctor 零站 c7464c00000000",
          g.bytes(0x6F67A4DF, 7) == bytes.fromhex("c7474c01000000")
          and g.bytes(0x6F674165, 7) == bytes.fromhex("c7474c01000000")
          and g.bytes(0x6F6435C3, 7) == bytes.fromhex("c7464c00000000"),
          "清零站 CUnit-this 归属未逐=沿留")
    check("§4.12 基类 vt 0x6fa4a118 槽：+0xe0=0x6f634bd0／+0x108=0x6f637520／+0x188=0x6f637300／+0x1c4=0x6f63a750（家族多态对读）",
          g.dword(VT_BASE + 0xE0) == 0x6F634BD0 and g.dword(VT_BASE + 0x108) == 0x6F637520
          and g.dword(VT_BASE + 0x188) == 0x6F637300 and g.dword(VT_BASE + 0x1C4) == 0x6F63A750)
    ea0 = g.ops(0x6F30E9A0, 32)
    p620 = g.ops(0x6F26B620, 32)
    check("§4.13 FUN_6f30e9a0 体＋相机门极性字节：cmp [x+0x610],1;sete al；FUN_6f26b620=test eax,eax;jne 0x6f27dc10（≠0 取支=DAT_6fbe4fd0 门）",
          "cmp dword ptr [ecx + 0x610], 1" in ea0 and "sete al" in ea0
          and "jne 0x6f27dc10" in p620 and g.bytes(0x6F26B62A, 2) == bytes.fromhex("85c0"),
          "极性张力=跨域登记（生命周期/驱动 ==0 支）")
    check("§4.14 基类构造族：FUN_6f637190（+0x44=-1 立即形 c74644ffffffff）／FUN_6f637220（[esi]=基类 vt）／FUN_6f637d70（[esi]=0x6fa4a2ec 派生）",
          g.bytes(0x6F6371EC, 7) == bytes.fromhex("c74644ffffffff")
          and g.bytes(0x6F63726D, 6) == bytes.fromhex("c706") + struct.pack("<I", VT_BASE)
          and g.bytes(0x6F637DC1, 6) == bytes.fromhex("c706") + struct.pack("<I", 0x6FA4A2EC))
    t170 = g.ops(0x6F637170, 32)
    check("§4.15 基类闪组清理 FUN_6f637170：[esi+0x50]≠0→FUN_6f3790d0→[esi+0x50]=0（FUN_6f6376f0 隐藏臂对读）",
          "mov ecx, dword ptr [esi + 0x50]" in t170 and "call 0x6f3790d0" in t170
          and "mov dword ptr [esi + 0x50], 0" in t170)

    # ---------- 汇总 ----------
    print("\nPASS=%d FAIL=%d" % (len(PASS), len(FAIL)))
    lines = [
        "E-0264 增补四（SELVIS-EV）选圈槽显隐/析构/刷新输入静态摘要 — probe_e0264d_selvis_static.py（2026-12-07）",
        "目标: Game.dll sha256 " + GAME_SHA,
        "方法: 零桥 PE 直读＋capstone 5.0.7（DELTA_TEXT=0x6F000C00／DELTA_DATA=0x6F001800；零 REA job、零 War3.exe、零运行期探针）",
        "结论: PASS=%d FAIL=%d（--check 逐字节一致）" % (len(PASS), len(FAIL)),
        "注: [reg+0x4c] 本二进制为 disp8 编形（0x4c≤127），disp32 字节扫描恒 0——+0x4c 普查走函数序言（55 8B EC）锚定指令级。",
        "",
        "════ §1 U-SP1 裁决：FUN_6f76f910=按旗显隐设体（t3/t5「隐藏」标注收窄） ════",
        "[S1.1] CUnit vt 0x6fa4a704 槽表补正：+0xe0=0x6f666ce0（真渲染位置槽）、+0xe4=0x6f650050（t1 的 +0xe0 记载错位=勘误候选）、",
        "       +0x188=0x6f66e9c0、+0x1c4=0x6f67a1e0（vt+0x1c4=尺度计算非「停」）、+0x108=0x6f67a1d0、+0x88=0x6f653150。",
        "[S1.2] FUN_6f76f910(ECX=柄, EDX=旗)：push edx/push ecx spill→FUN_6f771060 ctx→mov ecx,eax→call FUN_6f73ddc0→ret。",
        "       非「隐藏壳」＝显隐设体：旗经 spill 成为 ddc0 第二栈参（t3/t5 标注收窄=旗 0 支才是隐藏）。",
        "[S1.3] FUN_6f73ddc0(this=ctx=esi, [ebp+8]=柄, [ebp+0xc]=旗) ret 8：eax=[ebp+8]；slot 基=[esi+0x2cc]+柄×160（lea eax+eax*4;shl 5）；",
        "       旗≠0→or dword [slot+4],2（bit1 SLOT_SHOWN 置）；旗==0→and dword [slot+4],0xfffffffd（bit1 清）。零其他位触碰、零脏位。",
        "[S1.4] ShowImage native 0x6f1f7e00（10 ins/22B）：ecx=[ebp+8]=柄、cmp ecx,-1 无效柄守卫（je 跳过）、edx=[ebp+0xc]=JASS flag、",
        "       尾跳 FUN_6f76f910——ShowImage(h,flag) 极性=flag≠0 显示。native 有守卫、内部生命周期调用无（见 V3）。",
        "[S1.5] 生命周期两支（FUN_6f637360）：取消支 @0x6f63745f xor edx,edx→call（旗=0=bit1 清=隐藏，cmp -1 守卫在前）；",
        "       重检支 @0x6f637443 mov ecx,[esi+0x48]→lea edx,[ebx+1]（ebx==0 支内=1）→call（旗=1=bit1 置=显示）——",
        "       U-SP3 描述的「再上色+隐藏」实为「再上色+显示」（Ghidra 无参显示折叠 edx）。上色对读=FUN_6f73c7c0(this,[ebp+8]=柄,[ebp+0xc]=&色 deref)→[slot+0x48]。",
        "[S1.6] FUN_6f76f910 E8 直呼 13 站 7 E8 宿主：0x6f637449/61（FUN_6f637360）+0x6f637605（FUN_6f637540）+0x6f63d941+0x6f67a51b",
        "       +0x6f67c545/5b/6d/8e（FUN_6f67c4d0=vt+0x80 show 体）+0x6f67c75d/83/8f（FUN_6f67c700）+0x6f680367；",
        "       t5 八宿主 census 对合（第 8 宿主=0x6f1f7e00 走 jmp 不在 E8 内）。",
        "",
        "════ §2 U-SP2 裁决：FUN_6f67a100=三圈重定标（非释放）；圈槽释放站=基类析构 ════",
        "[S2.1] FUN_6f67a100(param)：vt+0x1c4(param) 浮点返回→[ebp-4]=尺度；GEAR('SelectionCircle'@0x6f989524,'ScaleFactor'@0x6f98dc78)→[ebp-8]；",
        "       GEAR('AllyOffset'@0x6fa4acd8)×[ebp-8]+[ebp-4]→[ebp-8]（目标圈加项=AllyOffset×ScaleFactor+尺度；t4「FUN_6f02a2f0(0)²」精确化）。",
        "[S2.2] 三柄门 cmp [esi+0x44/0x48/0x278],[0x6fa4a100]（=0xffffffff=Ghidra「-1」折叠源）；柄≠-1→FUN_6f76f5f0(ecx=柄, edx=&[ebp-0x10])；",
        "       实参对=+0x44/+0x48→{[ebp-4],[ebp-4]}（vt 尺度）、+0x278→{[ebp-8],[ebp-8]}（GEAR 积+尺度）。",
        "[S2.3] 尾站 FUN_6f650b10(unit,param)（SEH 帧+FUN_6f6a0ad0+数组构造+FUN_6f1856f0 派发——逐站未逐=沿留）；ret 4。",
        "       函数零 FUN_6f736750/FUN_6f76eff0——t6「析构释放三圈柄」改判=三圈重定标（模型态变史域；vt+0x88 包装 0x6f653150 内 0x6f653165 站等 10 E8）。",
        "[S2.4] FUN_6f76f5f0(ecx=柄, edx=&{w,h})：c9d0(ctx,柄,&{w,h})→c8d0(origin 0.5×[0x6f950d88])→FUN_6f72d160 读 bit8→",
        "       FUN_6f703a70(ecx=&{w,h}[ebp-0x11c], edx=名缓冲[ebp-0x108], push 0x104, push bit8现值)→FUN_6f73ca20(柄,名缓冲)→FUN_6f771125(/GS 尾)。",
        "       Ghidra 显示 uVar6=0 勘误：Dotted=bit8 现值（重建保留变体）。",
        "[S2.5] FUN_6f73c9d0 尺寸 setter：[slot+0x20/0x24]=*edx 对＋FUN_6f7176c0 索引＋or [slot+4],8 脏位；ret 8。",
        "[S2.6] FUN_6f72d160(ctx,柄)=(slot_flags>>8)&1＝bit8 读站——e0300 增补（SPLAT-EV）C 节「bit8 绘制链无读者」翻案候选：重建链读者在档。",
        "[S2.7] CUnit ctor FUN_6f643580：基类 FUN_6f6324f0→[esi]=0x6fa4a118（基类 vt，0x6f6435ad）→+0x44=[0x6fa4a100]=-1、+0x48=-1、",
        "       +0x4c=0（0x6f6435c3）、+0x50=0→[esi]=0x6fa4a704（CUnit vt 换装，0x6f6435d1）→+0x54..。",
        "       基类带=呈现句柄带（vt 0x6fa4a118 TD 名 CSharedVisionData 族；独立实例构造 FUN_6f637190/6f637220、派生变体 FUN_6f637d70→0x6fa4a2ec）。",
        "[S2.8] 基类析构 FUN_6f637140＝圈槽释放站：FUN_6f633620→+0x44≠-1→FUN_6f76eff0(@0x6f637150)、+0x48≠-1→FUN_6f76eff0(@0x6f63715d)→",
        "       尾跳 [vt+0x184]（+0x278 不在此体）。FUN_6f76eff0 E8 17 站（阴影/叠层释放薄壳族）。FUN_6f736750 E8 8 站。",
        "       FUN_6f67a100 E8 10 站=0x6f4a557d/0x6f4aea5d/0x6f4c5f01/0x6f4d09d7/0x6f57f9d8/0x6f589e63/0x6f6243f1/0x6f62ec12/0x6f653165/0x6f6542ab。",
        "",
        "════ §3 U-SP3 定谳：vt+0x188=本机本地选表成员判定 ════",
        "[S3.1] vt+0x188=FUN_6f66e9c0(this=unit)：FUN_6f1c3330(ecx=[0x6fbe4238], push u16[game+0x28])＝[基+arg*4+0x58] 槽记录→",
        "       FUN_6f272c50(ecx=[记录+0x34], push unit)＝add ecx,0x1e8 尾跳 FUN_6f272bc0。",
        "[S3.2] FUN_6f272bc0(set+0x1e8, unit)：unit 有效（FUN_6f037350 槽域解析→[obj+0xc]==0x2b61676c 'glab' tag 门→[槽+0x20]==0 非隐藏门）→",
        "       链表 [set+0xc] 逐项 [项+8]==unit 命中返 1，链尾返 0。e0328「本地选表 [sel+0x1e8]」字节对合。",
        "[S3.3] 生命周期重检站 @0x6f637413 call [eax+0x188]；分支=edi==0→隐藏支／eax≠0→零动作／eax==0→ColorNeutral 再上色＋旗=1 显示。",
        "       语义＝UI 选旗过但本机本地选表未命中（表更新时序滞后窗口）→视为未选稳定态：重上中性色＋确保显示。",
        "[S3.4] FF /2 disp32 0x188 间接调用全 .text 恰 4 站：0x6f470bbe/0x6f637413/0x6f67c52b/0x6f75c8e8。",
        "",
        "════ §4 U-SP4 定谳：可走旗/位置来源＋unit+0x4c=脉冲恒高接管旗 ════",
        "[S4.1] 真 vt+0xe0=FUN_6f666ce0(this,[ebp+8]=&pos12B,[ebp+0xc]=A,[ebp+0x10]=B,[ebp+0x14]=&flag) ret 0x10：",
        "       *flag=(unit+0x280>>1)&1（bit1）＝可走旗来源；pos=unit+0x284/0x288/0x28c 12B 直拷（缓存渲染位置）；",
        "       A==0 或 B==-1 早退（生命周期传 (·,0,-1,·)、FUN_6f637730 传 (·,1,-1,&flag) 均走早退）；否则 vt+0xe4（FUN_6f650050）转发。",
        "[S4.2] FUN_6f637730 每帧站：双柄≠-1 门→vt+0xe0→flag≠0→GEAR('SelectionCircle','ImageWalkableZOffset'@0x6f98dc84) else 0.0→zOff；",
        "       对 +0x44/+0x48 两柄：cmp [esi+0x4c],0（站 0x6f63779b/0x6f6377d7）——==0→FUN_6f76f520(柄,zOff)（0x6f6377a7/0x6f6377e8）→",
        "       FUN_6f76f540(柄,&pos) 无条件；≠0→GEAR 死载 fstp st(0)（位置写仍执行）。",
        "[S4.3] FUN_6f76f520 薄壳：delta=[ebp+8]→栈；spill EDX=旗/ECX=柄→FUN_6f73c7e0(柄,旗,z)＝SetImageConstantHeight；FUN_6f76f540→FUN_6f73c910。",
        "[S4.4] unit+0x4c=脉冲恒高接管旗：CUnit ctor FUN_6f643580 零初始化（基类带）；置 1 站两枚=FUN_6f67a2e0 脉冲臂 @0x6f67a4df",
        "       （FUN_6f336c50()>0→FUN_6f76f520(edx=1,delta=[edi+0x210] 差值)→mov [edi+0x4c],1）＋驱动 FUN_6f6740d0 @0x6f674165；",
        "       读站=FUN_6f637730 双站＋FUN_6f680050（同门同 GEAR 死载形，vt+0xe8 高度+FUN_6f669ca0 位置查询变体）；",
        "       清零站（CUnit-this 侧）归属未逐＝沿留。",
        "[S4.5] [reg+0x4c] 指令级写站普查（序言锚定全 .text）=334 站、单元带 0x6f5e..0x6f6b=49 站含 CUnit-this 三站；其余宿主多类同偏移（0x6f61f760/0x6f614920 等）",
        "       类归属未逐＝沿留。disp32 直写字节扫描恒 0＝disp8 编形（探针注）。",
        "[S4.6] 驱动 FUN_6f6740d0：ebx=(unit+0x48==-1)；esi=[ebp+8]&[gameobj+0x29c]→FUN_6f637360（唯一 E8 caller 0x6f6740ff）；",
        "       esi==0→and [unit+0x280],0xfffffeff（闪选圈旗清站 @0x6f674108，0x280 bit8=闪选旗——增补一 FUN_37a400 |=0x100 对合）；",
        "       FUN_6f30e9a0()==0 门→闪选带。",
        "[S4.7] 基类家族多态：vt 0x6fa4a118 槽 +0xe0=0x6f634bd0／+0x108=0x6f637520／+0x188=0x6f637300／+0x1c4=0x6f63a750——",
        "       FUN_6f637360/6f637540 的 vt 调用在基类实例/CUnit 实例分派不同目标；本档 U-SP1..4 结论对 CUnit 实例成立。",
        "       FUN_6f637540 E8 直呼 0（间接/vtable）；FUN_6f637360 E8 直呼恰 1=0x6f6740ff。",
        "[S4.8] 跨域登记（勘误候选，归 E-0213/E-0231 归属窗）：FUN_6f30e9a0＝FUN_6f04efb0(0xd)→[+0x10]→[+8]→cmp [x+0x610],1;sete；",
        "       相机门 FUN_6f26b620 字节=test eax,eax;jne 0x6f27dc10（≠0 取支=cmp [0x6fbe4fd0],0→FUN_6f27d450/6f27d6e0 平移）→E-0231「≠0=在局」相机侧成立；",
        "       而生命周期 FUN_6f637360 建圈/重检双支与驱动 FUN_6f6740d0 闪选带均在 ==0 支——+0x610 语义两读冲突=归属窗裁决（本档只钉字节）。",
        "",
        "════ 验收向量（消费窗契约；预期全自本摘要字节钉） ════",
        "V1 隐藏→再显示：新选（ebx=柄==-1）→FUN_6f6740d0→FUN_6f637360 建圈支（FUN_6f76d5f0→槽 flags 0xb、unit+0x48=柄、ColorNeutral 首上色）→",
        "   取消（esi==0）→FUN_6f76f910(柄,0)→and ~2（0xb→0x9），柄不变（无 -1 写站）→再选（esi≠0、柄≠-1 建圈支跳过）→",
        "   vt+0x188()==0（本机表未命中）→ColorNeutral 再上色＋FUN_6f76f910(柄,1)＝or 2（bit1 复位）；vt+0x188()≠0→零动作（bit1 维持现值）。",
        "   产品映射：deselect→槽 flags 清 bit1 保留关联；reselect→membership==0 臂复位 bit1、membership==1 臂零动作；重建门=柄==-1。",
        "V2 释放→复用：基类析构 FUN_6f637140：+0x44/+0x48≠-1→FUN_6f76eff0→FUN_6f736750 remove（销毁纹理、清 bit0）→槽立复用（A 节① bit0 扫描）；",
        "   FUN_6f67a100=重定标非释放（模型态变史域，尺度源=vt+0x1c4/GEAR）；产品 release=FUN_6f736750 remove 对齐；无效应向量=柄==-1 时零调用。",
        "V3 无效槽：(a) native 面 ShowImage cmp -1 守卫=无操作；(b) 内部面 FUN_6f637360 重检支旗=1 调用无 -1 守卫——柄==-1 时 ddc0 计算",
        "   [ctx+0x2cc-160+4] 越界形（建圈支先行使柄有效；纹理装载败→FUN_6f76d5f0 返 -1→同调用重检支越界=引擎边界面，产品不镜像）；",
        "   (c) FUN_6f637730/基类析构/FUN_6f680050 各站 -1 门齐备。",
        "",
        "════ 沿留（不造占位） ════",
        "R1 unit+0x4c 清零站 CUnit-this 归属（指令级普查 334 站中单元带 49 宿主逐个定性；若运行期恒 0 则 else 支死形）；",
        "R2 FUN_6f650b10 体级（通知面）；R3 vt+0xe4=FUN_6f650050 的调用方（vt+0xe0 转发支外）；R4 +0x4c 同偏移他类宿主归属；",
        "R5 FUN_6f30e9a0 +0x610 极性（E-0213/E-0231 域）；R6 FUN_6f637540 调用方（零 E8＝间接/vtable）；R7 FUN_6f637300/0x6f63a750 基类槽体；",
        "R8 基类独立实例（FUN_6f637190/220，TD 0x6fbada3c）与 0x6fa4a2ec 派生类的业务身份。",
    ]
    blob = "\n".join(lines) + "\n"
    if mode == "write":
        open(sum_path, "w", encoding="utf-8", newline="\n").write(blob)
        print("summary written:", sum_path, len(blob))
    elif mode == "check":
        want = open(sum_path, "r", encoding="utf-8", newline="").read()
        print("check:", "OK" if want == blob else "MISMATCH")
        if want != blob:
            sys.exit(1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
