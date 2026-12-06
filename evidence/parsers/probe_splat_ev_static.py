# probe_splat_ev_static.py -- SPLAT-EV（E-0300/E-0313/E-0264/E-0268/E-0279 增补）静态字节钉探针（2026-12-06）
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面：世界渲染 pass 分派器跳表与帧层序／0xa0 叠层对象八建站普查／索引-填充-走查-色填-绘制链调用方
#     ／槽 setter 位义钉／镜像 z 抬升表与常量／+0x970 位 census 与死 XOR 站负观察（双通道）
#     ／影尺寸源键（shadowOffset/shadowSize/ShadowOnWater）／ImageWalkableZOffset 消费站
#     ／队色纹理槽 FUN_6f186f40 参数向与材质表布局／选圈建站与脉冲薄壳
# 用法：python -I probe_splat_ev_static.py <Game.dll> [--write <摘要路径> | --check <摘要路径>]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DELTA_TEXT = 0x6F000C00   # .text/.rdata: VA - delta = file off
DELTA_DATA = 0x6F001800   # .data:  VA 0x6fb59000 raw 0xb57800
DATA_LO, DATA_HI = 0x6FB59000, 0x6FB59000 + 0xA163C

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

    def f32(self, va):
        return struct.unpack_from("<f", self.data, self.off(va))[0]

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

    def e8(self, target):
        out = []
        traw, tstart, tsize = self.t_off, self.t_va, self.t_size
        for i in range(tsize - 5):
            b = self.data[traw + i]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", self.data, traw + i + 1)[0]
                if tstart + i + 5 + rel == target:
                    out.append(tstart + i)
        return out

    def entry_of(self, va, back=0x8000):
        o = self.off(va)
        for d in range(1, back):
            p = o - d
            if self.data[p] == 0xCC and self.data[p + 1] == 0xCC:
                q = p + 2
                while self.data[q] == 0xCC:
                    q += 1
                return self.t_va + (q - self.t_off)
        return None

    def disp_scan(self, disp, lo=None, hi=None):
        """capstone 全 .text 线性扫（逐字节重同步） disp==disp 的访存指令。"""
        res = []
        traw, tstart, tsize = self.t_off, self.t_va, self.t_size
        code = self.data[traw:traw + tsize]
        o = 0
        while o < tsize:
            adv = False
            for i in self.md.disasm(code[o:], tstart + o):
                adv = True
                hit = False
                for tok in i.op_str.split(","):
                    tok = tok.strip()
                    if tok.startswith("dword ptr [") or tok.startswith("byte ptr [") or tok.startswith("word ptr ["):
                        body = tok[tok.index("[") + 1:tok.rindex("]")]
                        for part in body.split("+"):
                            part = part.strip()
                            if part.startswith("0x") and part.endswith("h") is False:
                                try:
                                    if int(part, 16) == disp and ("*" not in body):
                                        hit = True
                                except ValueError:
                                    pass
                if hit:
                    res.append((i.address, i.mnemonic, i.op_str))
                o = i.address - tstart + i.size
            if not adv:
                o += 1
        return res

    def call_target(self, va):
        b = self.data[self.off(va):self.off(va) + 5]
        if b[0] != 0xE8:
            return None
        return va + 5 + struct.unpack_from("<i", b, 1)[0]

    def find_dwords(self, va):
        """全镜像（.text/.rdata/.data）搜 4 字节 VA 绝对引用。"""
        d = struct.pack("<I", va)
        out = []
        for name, sva, vsize, raw, rsize in self.secs:
            if not rsize:
                continue
            j = self.data.find(d, raw, raw + rsize)
            while j >= 0:
                out.append((name, sva + (j - raw)))
                j = self.data.find(d, j + 1, raw + rsize)
        return out


def run(dll):
    data = open(dll, "rb").read()
    h = hashlib.sha256(data).hexdigest()
    print("sha256", h)
    if h != GAME_SHA:
        print("[FAIL] Game.dll 哈希不匹配")
        return 2
    g = Img(dll)

    # ---------- §1 世界渲染 pass 分派器 FUN_6f76f060 ----------
    tab = [g.dword(0x6F76F148 + 4 * i) for i in range(17)]
    want_tab = [0x6F76F06C, 0x6F76F078, 0x6F76F08B, 0x6F76F09E, 0x6F76F0BD, 0x6F76F0B1,
                0x6F76F0CC, 0x6F76F0D1, 0x6F76F0DD, 0x6F76F0FA, 0x6F76F0E9, 0x6F76F10B,
                0x6F76F11C, 0x6F76F132, 0x6F76F137, 0x6F76F143, 0x6F76F121]
    check("S1 分派器跳表 17 臂", tab == want_tab, str([hex(x) for x in tab]))
    # 臂实参钉：case1/2/3 的 push 序（cdecl 三栈参，最末 push=arg1）
    def arm3(va, pushes):
        ops = g.ops(va, 24)
        return (ops[:3] == pushes and "call 0x6f771060" in ops and "mov ecx, eax" in ops
                and "call 0x6f737620" in ops)
    check("S1 case1 投影臂 push{0,0,1}→6f737620(1,0,0)",
          arm3(0x6F76F078, ["push 0", "push 0", "push 1"]), str(g.ops(0x6F76F078, 24)[:5]))
    check("S1 case2 影回退臂 push{1,1,0}→6f737620(0,1,1)",
          arm3(0x6F76F08B, ["push 1", "push 1", "push 0"]), str(g.ops(0x6F76F08B, 24)[:5]))
    check("S1 case3 影回退臂 push{2,1,0}→6f737620(0,1,2)",
          arm3(0x6F76F09E, ["push 2", "push 1", "push 0"]), str(g.ops(0x6F76F09E, 24)[:5]))
    for case_va, cls in ((0x6F76F0FA, 1), (0x6F76F0E9, 2), (0x6F76F10B, 3), (0x6F76F121, 5)):
        arms = g.ops(case_va, 16)
        check("S1 case→6f737400(%d,0)" % cls,
              arms[:2] == ["push 0", "push %d" % cls] and "call 0x6f737400" in arms, str(arms[:4]))
    # case0/7/0xe 目标体
    check("S1 case0=terrain(case 6f771060+jmp 6f736980)",
          "call 0x6f771060" in g.ops(0x6F76F06C, 12) and "jmp 0x6f736980" in g.ops(0x6F76F06C, 12))
    check("S1 case7=jmp 6f714040（水体提交）", g.ops(0x6F76F0D1, 16) == ["call 0x6f771060", "mov ecx, eax", "jmp 0x6f714040"],
          str(g.ops(0x6F76F0D1, 16)))
    check("S1 case0xe=jmp 6f7378d0（UberSplat 绘）", "jmp 0x6f7378d0" in g.ops(0x6F76F137, 16))

    # ---------- §2 帧层序 FUN_6f3681c0 → FUN_6f363020 ----------
    ltab = [g.dword(0x6F3632D0 + 4 * i) for i in range(22)]
    want_ltab = [0x6F3630A5, 0x6F3630B7, 0x6F3630C5, 0x6F3630D6, 0x6F3630E7, 0x6F3630F8,
                 0x6F363109, 0x6F36311A, 0x6F36312B, 0x6F36313C, 0x6F36315E, 0x6F3631C0,
                 0x6F3631DA, 0x6F3631B0, 0x6F363180, 0x6F3631A2, 0x6F3631EA, 0x6F363191,
                 0x6F363253, 0x6F36314D, 0x6F36316F, 0x6F363289]
    check("S2 层跳表 22 臂", ltab == want_ltab, str([hex(x) for x in ltab]))
    # FUN_6f3681c0 内逐站提取（call 6f363020 前的 push imm8 层号序列）
    seq = []
    ops = g.disasm(0x6F3681C0, 1400)
    pend = []
    for _, mn, op in ops:
        if mn == "push" and len(op) <= 4 and (op.startswith("0x") or op.isdigit()):
            pend.append(int(op, 16) if op.startswith("0x") else int(op))
        elif mn == "call" and op == "0x6f363020":
            seq.append(pend[-1] if pend else None)
            pend = []
        elif mn in ("mov", "xor", "lea", "cmp", "test", "je", "jne", "call", "jmp", "pop"):
            if mn == "call":
                pend = []
    want_seq = [0, 1, 0xD, 0x13, 9, 2, 3, 8, 0x11, 0xE, 5, 0xA, 0xC, 0xB, 4, 7, 6, 0x14, 0xF, 0x12, 0x15]
    check("S2 帧层发射序（6f3681c0 层号序）", seq == want_seq, str(seq))

    # ---------- §3 FUN_6f737400 回退门 ----------
    gates = g.ops(0x6F737400, 220)
    i = gates.index("mov ecx, dword ptr [ebp + 8]")
    check("S3 门序 class==arg1/submode 族",
          gates[i + 1:i + 7] == ["cmp dword ptr [esi], ecx", "jne 0x6f73745d",
                                 "mov ecx, dword ptr [ebp + 0xc]", "dec ecx", "je 0x6f737439", "dec ecx"],
          str(gates[i:i + 8]))
    check("S3 submode 位义 test 0x200 双向",
          gates.count("test eax, 0x200") == 2 and "je 0x6f73745d" in gates and "jmp 0x6f737440" in gates)
    check("S3 门 (f&0x40)∨[0x6fbed448]≠0∨(f&0x20)∧(f&4)",
          "test al, 0x40" in gates and "cmp dword ptr [0x6fbed448], 0" in gates
          and "test al, 0x20" in gates and "test al, 4" in gates)
    # FUN_6f737400 在 call 6f737310 前无 edx 写（edx 调用方链携带→6f7261d0 影支雾乘 base）
    pre = [x for x in gates[:gates.index("call 0x6f737310")] if x.startswith(("mov edx", "xor edx", "lea edx"))]
    check("S3 call 6f737310 前 FUN_6f737400 零 edx 写（edx 调用方链携带）", pre == [], str(pre))

    # ---------- §4 0xa0 槽建站普查 ----------
    sites = sorted(g.e8(0x6F713250))
    # 宿主表人工反汇编核定（函数邻接无 int3 垫，自动回溯不可靠；FUN_6f729040/FUN_6f713060 为邻体）
    host_map = {0x6F7291D7: "FUN_6f7290b0", 0x6F74DAB1: "FUN_6f74da00", 0x6F74DBF5: "FUN_6f74db30",
                0x6F74DF50: "FUN_6f74de40", 0x6F76D445: "FUN_6f76d400", 0x6F76D59F: "FUN_6f76d4f0",
                0x6F76D695: "FUN_6f76d5f0", 0x6F76D714: "FUN_6f76d6d0"}
    check("S4 FUN_6f713250 八建站站址", sites == sorted(host_map),
          str([hex(x) for x in sites]))
    idx_sites = sorted(g.e8(0x6F7176C0))
    check("S4 索引体 FUN_6f7176c0 三调用站（建站/克隆/尺寸 setter）",
          idx_sites == [0x6F71336A, 0x6F721FA1, 0x6F73CA01], str([hex(x) for x in idx_sites]))
    walker = g.e8(0x6F7414B0)
    check("S4 刷新走查器 FUN_6f7414b0 唯一调用方 6f714d10（每帧地形更新）",
          walker == [0x6F714D7B] and g.entry_of(walker[0]) == 0x6F714D10,
          str([hex(x) for x in walker]))
    fill = sorted(g.e8(0x6F740F10))
    check("S4 顶点填充 FUN_6f740f10 两调用站（走查器/单槽站）",
          fill == [0x6F7373E7, 0x6F7414E9], str([hex(x) for x in fill]))
    o3d0 = g.ops(0x6F7373D0, 120)
    check("S4b 单槽刷新+绘站位 FUN_6f7373d0（idx→槽；6f740f10+6f737310；ret 4）",
          "lea esi, [eax + eax*4]" in o3d0 and "shl esi, 5" in o3d0
          and "add esi, dword ptr [edi + 0x2cc]" in o3d0
          and "call 0x6f740f10" in o3d0 and "call 0x6f737310" in o3d0 and o3d0[-1] == "ret 4")
    d190 = g.ops(0x6F76F190, 60)
    check("S4b FUN_6f76f190 薄壳（push ecx=槽号；world→6f7373d0）唯一调用站 0x6f76f198",
          "push ecx" in d190 and "call 0x6f771060" in d190 and "call 0x6f7373d0" in d190
          and g.e8(0x6F7373D0) == [0x6F76F198])
    mark = {}
    for s in g.e8(0x6F73ED40):
        mark.setdefault(g.entry_of(s), []).append(s)
    check("S4 mark-all-dirty FUN_6f73ed40 五调用宿主（地形编辑族）",
          sorted(mark) == [0x6F714130, 0x6F71AD20, 0x6F71B5E0, 0x6F7236B0, 0x6F738AB0],
          str([hex(k) for k in sorted(mark)]))
    # 克隆体 or [slot+4],9
    cl = g.ops(0x6F721E40, 700)
    check("S4 克隆体 or [x+4],9（active|脏）", "or dword ptr [eax + 4], 9" in cl)

    # ---------- §5 常量钉 ----------
    zt = [g.f32(0x6FB6A680 + 4 * i) for i in range(10)]
    check("S5 imageType z 抬升表 10 项", zt == [1.0, 3.0, 0.0, 5.0, 0.800000011920929,
                                                0.0, 64.0, -64.0, 6.400000095367432, 128.0], str(zt))
    check("S5 z 钳初值 ±inf", g.f32(0x6F98E014) == float("-inf") and g.f32(0x6F951E30) == float("inf"))
    check("S5 网格/细分系数", g.f32(0x6F952108) == 0.0078125 and g.f32(0x6FA580CC) == -0.0078125)
    check("S5 特殊格 z 抬升 20.0", g.f32(0x6FA59534) == 20.0)
    check("S5 UV 系数 128/−128 与半/1/2/128",
          g.f32(0x6FA59564) == -128.0 and g.f32(0x6F950D88) == 0.5 and g.f32(0x6F950D8C) == 1.0
          and g.f32(0x6F95AD98) == 2.0 and g.f32(0x6F95D80C) == 128.0)
    check("S5 槽色初值 0xffffffff", g.dword(0x6FB6A508) == 0xFFFFFFFF)
    b = g.bytes(0x6F70C64F, 10)
    check("S5 CTerrain ctor 初值 mov [ebx+0x970],0x7d91",
          b == bytes.fromhex("c783700900009 17d0000".replace(" ", "")), b.hex())

    # ---------- §6 +0x970 census 与死 XOR 站 ----------
    cen = g.disp_scan(0x970)
    from collections import Counter
    cnt = Counter(mn for _, mn, _ in cen)
    check("S6 +0x970 访存 census 72 站（test21/or15/and14/mov13/xor9）",
          len(cen) == 72 and cnt["test"] == 21 and cnt["or"] == 15 and cnt["and"] == 14
          and cnt["mov"] == 13 and cnt["xor"] == 9, str(dict(cnt)))
    check("S6 影投影门 byte test 0x80 @0x6f737626／unitshadows 门 0x100 @0x6f737667",
          (0x6F737626, "test", "byte ptr [esi + 0x970], 0x80") in cen
          and (0x6F737667, "test", "dword ptr [esi + 0x970], 0x100") in cen)
    # 死 XOR 站（位 0x400/0x200/0x2/0x4/0x80/0x1/0x10/0x1000 各一；两通道零引用）
    stations = [0x6F7703C0, 0x6F770470, 0x6F77048D, 0x6F7704CD, 0x6F770510, 0x6F77052D, 0x6F77054D, 0x6F770590]
    dead = True
    detail = []
    for st in stations:
        e8h = g.e8(st)
        dw = g.find_dwords(st)
        if e8h or dw:
            dead = False
            detail.append((hex(st), [hex(x) for x in e8h], [(n, hex(a)) for n, a in dw]))
    check("S6 八 XOR 翻转站静态零引用（E8+全镜像 dword 双通道）", dead, str(detail))

    # ---------- §7 串与 ImageWalkableZOffset ----------
    for va, want in ((0x6F98AA38, "shadowOffset"), (0x6F98AA48, "shadowSize"),
                     (0x6F98A6EC, "ShadowOnWater"), (0x6FA4ACF8, "Occlusion"),
                     (0x6FA5A674, "MarkImage"), (0x6FA5A680, "MarkColor"),
                     (0x6F98DC84, "ImageWalkableZOffset"), (0x6F989524, "SelectionCircle"),
                     (0x6F989534, "ColorFriend"), (0x6FA57614, "Dotted"),
                     (0x6FA5919C, "ReplaceableTextures\\Shadows\\")):
        check("S7 串 %s" % want, g.cstr(va) == want, repr(g.cstr(va)))
    iwz = sorted(a for _, a in g.find_dwords(0x6F98DC84) if a >= 0x6F001000 and a < 0x6F94E000)
    check("S7 ImageWalkableZOffset .text 引用 7 站",
          iwz == [0x6F3644AA, 0x6F366BA2, 0x6F637770, 0x6F6377B1, 0x6F63DF26, 0x6F6800BC, 0x6F6802D6],
          str([hex(x) for x in iwz]))

    # ---------- §8 槽 setter 位义钉 ----------
    def has_seq(va, maxb, needles):
        ops = g.ops(va, maxb)
        return all(any(n in op for op in ops) for n in needles)
    check("S8 FUN_6f73c830 Dotted=bit8(0x100) 置清、零脏位",
          has_seq(0x6F73C830, 120, ["or dword ptr [eax + edx + 4], 0x100"])
          and has_seq(0x6F73C858, 60, ["and dword ptr [eax + ecx + 4], 0xfffffeff"])
          and "or dword ptr [eax + edx + 4], 8" not in g.ops(0x6F73C830, 120))
    check("S8 FUN_6f73c770 bit9(0x200) 置清+|8",
          has_seq(0x6F73C770, 120, ["or dword ptr [eax + edx + 4], 0x200"])
          and has_seq(0x6F73C79F, 60, ["and dword ptr [eax + edx + 4], 0xfffffdff"])
          and "or dword ptr [eax + edx + 4], 8" in g.ops(0x6F73C770, 120))
    check("S8 FUN_6f73cbe0 bit10(0x400) 置清+|8",
          has_seq(0x6F73CBE0, 120, ["or dword ptr [eax + edx + 4], 0x400"])
          and has_seq(0x6F73CC0F, 60, ["and dword ptr [eax + edx + 4], 0xfffffbff"])
          and "or dword ptr [eax + edx + 4], 8" in g.ops(0x6F73CBE0, 120))
    o78 = g.ops(0x6F73C7E0, 160)
    check("S8 FUN_6f73c7e0 恒高 bit4(0x10) 置清+constHeight→[slot+8]+|8",
          "or dword ptr [eax + edx + 4], 0x10" in o78
          and "and dword ptr [eax + edx + 4], 0xffffffef" in o78
          and "movss dword ptr [eax + edx + 8], xmm0" in o78
          and "or dword ptr [eax + edx + 4], 8" in o78)
    o91 = g.ops(0x6F73C910, 140)
    check("S8 FUN_6f73c910 位置 vec3→+0xc/+0x10/+0x14+|8",
          "movq qword ptr [edx + esi + 0xc], xmm0" in o91
          and "mov dword ptr [edx + esi + 0x14], eax" in o91
          and "or dword ptr [eax + esi + 4], 8" in o91)
    o7c = g.ops(0x6F73C7C0, 100)
    check("S8 FUN_6f73c7c0 色→[slot+0x48]（零脏位）",
          "mov dword ptr [ecx + edx + 0x48], eax" in o7c
          and all("or dword" not in op for op in o7c))
    o9d = g.ops(0x6F73C9D0, 160)
    check("S8 FUN_6f73c9d0 尺寸→+0x20/+0x24+索引体重跑+|8",
          "mov dword ptr [edx + edi + 0x20], eax" in o9d
          and "mov dword ptr [edx + edi + 0x24], eax" in o9d
          and "call 0x6f7176c0" in o9d and "or dword ptr [eax + edi + 4], 8" in o9d)
    o8d = g.ops(0x6F73C8D0, 140)
    check("S8 FUN_6f73c8d0 原点→+0x18/+0x1c+|8",
          "mov dword ptr [esi + edi + 0x18], eax" in o8d
          and "mov dword ptr [esi + edi + 0x1c], eax" in o8d
          and "or dword ptr [eax + edi + 4], 8" in o8d)
    oed = g.ops(0x6F73ED40, 200)
    check("S8 mark-all 对全槽 |8（esi+eax−0x9c 寻址）",
          "or dword ptr [esi + eax - 0x9c], 8" in oed)

    # ---------- §9 纹理装载体 FUN_6f73ca20 ----------
    ca = g.ops(0x6F73CA20, 400)
    check("S9 imageType==0 拼 Shadows 前缀（0x6fa5919c）+ 槽表注册（+0x2d4）",
          any("0x6fa5919c" in op for op in ca) and "lea eax, [esi + 0x2d4]" in ca
          and "call 0x6f732e50" in ca)

    # ---------- §10 队色纹理槽族（Q6） ----------
    f40 = g.ops(0x6F186F40, 100)
    check("S10 FUN_6f186f40 薄壳（[obj+0x20]→6f134530(1,edx=纹理,[ebp+8]=匹配键)）",
          "mov ecx, dword ptr [ecx + 0x20]" in f40 and "push 1" in f40 and "push edx" in f40
          and "mov edx, dword ptr [ebp + 8]" in f40 and "call 0x6f134530" in f40
          and f40[-1] == "ret 4")
    f530 = g.ops(0x6F134530, 100)
    check("S10 FUN_6f134530 门 [model+0x94]&0x10→6f1328c0／else 6f1329b0",
          "test byte ptr [ecx + 0x94], 0x10" in f530 and "jmp 0x6f1328c0" in f530
          and "call 0x6f1329b0" in f530)
    ca0 = g.ops(0x6F132CA0, 200)
    check("S10 FUN_6f132ca0 材质表 {count+0xc,base+0x10} 步长 0x2c、ID dword ×2（+0x14/+0x18）",
          "mov edi, dword ptr [eax + 0xc]" in ca0 and "mov esi, dword ptr [eax + 0x10]" in ca0
          and "add esi, 4" in ca0 and "add esi, 0x2c" in ca0 and "cmp ecx, 2" in ca0
          and "cmp dword ptr [eax], edx" in ca0)
    bf0 = g.ops(0x6F135BF0, 300)
    check("S10 FUN_6f135bf0 ID@+0x14 比较→纹理槽 +0x1c 写（FUN_6f04f200 加引用）",
          "mov eax, dword ptr [eax + 0x10]" in bf0 and "add eax, 4" in bf0
          and "lea ecx, [esi + 0x1c]" in bf0 and "cmp dword ptr [ebx], edx" in bf0
          and "call 0x6f04f200" in bf0)
    sites40 = {}
    for s in g.e8(0x6F186F40):
        sites40.setdefault(g.entry_of(s), []).append(s)
    check("S10 FUN_6f186f40 调用 7 站 5 宿主",
          sorted(sites40) == [0x6F336DD0, 0x6F339390, 0x6F36D230, 0x6F5DA920, 0x6F6A6D90]
          and len(sites40[0x6F336DD0]) == 2 and len(sites40[0x6F339390]) == 2,
          str([(hex(k), len(v)) for k, v in sorted(sites40.items())]))
    o390 = g.ops(0x6F339390, 200)
    check("S10 FUN_6f339390 双槽（TeamColor[0x6fbe6188]→匹配键1／TeamGlow[0x6fbe61a0]→2）",
          "mov edx, dword ptr [0x6fbe6188]" in o390 and "mov edx, dword ptr [0x6fbe61a0]" in o390
          and o390.count("call 0x6f186f40") == 2 and "push 1" in o390 and "push 2" in o390)
    shells = sorted(set(g.entry_of(s) for s in g.e8(0x6F339390)))
    check("S10 FUN_6f339390 调用 7 宿主",
          shells == [0x6F335140, 0x6F3393E0, 0x6F3B2CE0, 0x6F3B3370, 0x6F3BD260, 0x6F6A1200, 0x6F6BD850],
          str([hex(x) for x in shells]))

    # ---------- §11 选圈/标记建站钉（Q2） ----------
    d5f0 = g.ops(0x6F76D5F0, 320)
    check("S11 FUN_6f76d5f0 建圈：tier(ecx=&{w,h})/尺寸=全{w,h}/原点={w/2,h/2}/type=1/Dotted→bit8",
          "mulss xmm2, dword ptr [0x6f950d88]" in d5f0 and "call 0x6f703a70" in d5f0
          and "push 1" in d5f0 and "call 0x6f713250" in d5f0 and "call 0x6f73c830" in d5f0
          and d5f0[-1] == "ret 4")
    d6d0 = g.ops(0x6F76D6D0, 160)
    check("S11 FUN_6f76d6d0 单位影：type=0/尺寸={p1}/原点={p2}/ret 8",
          "push 0" in d6d0 and "call 0x6f713250" in d6d0 and d6d0[-1] == "ret 8"
          and "movss dword ptr [ebp - 8], xmm0" in d6d0 and "movss dword ptr [ebp - 0x10], xmm0" in d6d0)
    d4f0 = g.ops(0x6F76D4F0, 400)
    check("S11 FUN_6f76d4f0 标记：'Occlusion'/'MarkImage' 安装/type=3/'MarkColor' 上色",
          "mov ecx, 0x6fa4acf8" in d4f0 and "mov edx, 0x6fa5a674" in d4f0
          and "push 3" in d4f0 and "call 0x6f713250" in d4f0
          and "push 0x6fa5a680" in d4f0 and "mov edx, 0x6fa4acf8" in d4f0
          and "call 0x6f701d50" in d4f0 and "call 0x6f73c7c0" in d4f0)
    da00 = g.ops(0x6F74DA00, 400)
    check("S11 FUN_6f74da00 UI 圈建站：vt+0xf0 尺寸/{s,s}/tier/type=1/可视门 vt+0xd0→FUN_6f73c770/ColorFriend 上色",
          "mov eax, dword ptr [eax + 0xf0]" in da00 and "movss dword ptr [ebp - 0x120], xmm1" in da00
          and "push 1" in da00 and "call 0x6f713250" in da00
          and "call dword ptr [eax + 0xd0]" in da00 and "call 0x6f73c770" in da00
          and "push 0x6f989534" in da00 and "call 0x6f701d50" in da00)
    e340 = g.ops(0x6F75E340, 300)
    check("S11 FUN_6f75e340 UI 圈刷新：[u+0x8c]==-1 早退/尺寸 setter+原点 setter(×0.5)/tier 重装",
          "cmp dword ptr [esi + 0x8c], -1" in e340 and "mov eax, dword ptr [eax + 0xf0]" in e340
          and "call 0x6f73c9d0" in e340 and "call 0x6f73c8d0" in e340
          and "mulss xmm0, dword ptr [0x6f950d88]" in e340
          and "call 0x6f703a70" in e340 and "call 0x6f73ca20" in e340)

    # ---------- §12 选圈逐帧站 FUN_6f637730（Q7） ----------
    f730 = g.ops(0x6F637730, 400)
    check("S12 FUN_6f637730：vt+0xe0 可走查询/GEAR('SelectionCircle'.'ImageWalkableZOffset')/脉冲+位移双圈",
          "call dword ptr [eax + 0xe0]" in f730
          and "mov edx, 0x6f98dc84" in f730 and "mov ecx, 0x6f989524" in f730
          and "call 0x6f02a2f0" in f730
          and f730.count("call 0x6f76f520") == 2 and f730.count("call 0x6f76f540") == 2
          and "cmp dword ptr [esi + 0x44], -1" in f730 and "cmp dword ptr [esi + 0x48], -1" in f730)
    check("S12 脉冲薄壳 6f76f520→6f73c7e0／6f76f540→6f73c910／6f76f4e0→6f73c770+6f73cbe0",
          "call 0x6f73c7e0" in g.ops(0x6F76F520, 60) and "call 0x6f73c910" in g.ops(0x6F76F540, 60)
          and "call 0x6f73c770" in g.ops(0x6F76F4E0, 80) and "call 0x6f73cbe0" in g.ops(0x6F76F4E0, 80))

    # ---------- §13 影尺寸源（Q4） ----------
    check("S13 FUN_6f339400=外观['shadowOffset']→{node+0x80,+0x84}",
          g.ops(0x6F339400, 120)[:2] == ["push ebp", "mov ebp, esp"]
          and "mov edx, 0x6f98aa38" in g.ops(0x6F339400, 120)
          and "mov eax, dword ptr [ecx + 0x80]" in g.ops(0x6F339400, 120)
          and "mov eax, dword ptr [ecx + 0x84]" in g.ops(0x6F339400, 120))
    check("S13 FUN_6f339470=外观['shadowSize']→{node+0x88,+0x8c}",
          "mov edx, 0x6f98aa48" in g.ops(0x6F339470, 120)
          and "mov eax, dword ptr [ecx + 0x88]" in g.ops(0x6F339470, 120)
          and "mov eax, dword ptr [ecx + 0x8c]" in g.ops(0x6F339470, 120))
    check("S13 FUN_6f339450=外观['ShadowOnWater']→[node+0x90]",
          "mov edx, 0x6f98a6ec" in g.ops(0x6F339450, 80)
          and "mov eax, dword ptr [eax + 0x90]" in g.ops(0x6F339450, 80))
    ct = {a: g.call_target(a) for a in
          (0x6F64C2EC, 0x6F64C311, 0x6F64C337, 0x6F64C35B, 0x6F64C387, 0x6F64C394,
           0x6F64C3A2, 0x6F64C3C6, 0x6F64C3F2, 0x6F64C40A)}
    check("S13 影显示支：size=shadowOffset／origin=shadowSize／FUN_6f76d6d0→+0x25c",
          ct[0x6F64C337] == 0x6F339400 and ct[0x6F64C35B] == 0x6F339470
          and ct[0x6F64C387] == 0x6F76D6D0
          and g.bytes(0x6F64C38E, 6) == bytes.fromhex("89865c020000"),
          str({hex(k): hex(v) if v else None for k, v in ct.items()}))
    check("S13 第二影：ShadowOnWater 门→size/origin 对调→FUN_6f76d6d0→+0x260→FUN_6f76f4e0(1)",
          ct[0x6F64C394] == 0x6F339450 and ct[0x6F64C3A2] == 0x6F339400
          and ct[0x6F64C3C6] == 0x6F339470 and ct[0x6F64C3F2] == 0x6F76D6D0
          and ct[0x6F64C40A] == 0x6F76F4E0
          and g.bytes(0x6F64C3F7, 6) == bytes.fromhex("898660020000"))
    check("S13 特例支 FUN_6f76d720(名,&pos,1)→+0x25c=-2",
          ct[0x6F64C2EC] == 0x6F326210 and ct[0x6F64C311] == 0x6F76D720
          and g.bytes(0x6F64C317, 10) == bytes.fromhex("c7865c020000feffffff"))

    # ---------- §14 UberSplat 绘制臂（case 0xe） ----------
    d8d0 = g.ops(0x6F7378D0, 100)
    check("S14 FUN_6f7378d0：门 [x+0x970]&0x4000→6f7276d0→6f7376b0([x+0xb0])→6f737400(4,0)",
          "test dword ptr [esi + 0x970], 0x4000" in d8d0 and "call 0x6f7276d0" in d8d0
          and "mov ecx, dword ptr [esi + 0xb0]" in d8d0 and "call 0x6f7376b0" in d8d0
          and d8d0.count("push 0") == 1 and "push 4" in d8d0 and "call 0x6f737400" in d8d0)

    # ---------- §15 FUN_6f7261d0 常量色 ----------
    o61 = g.ops(0x6F7261D0, 160)
    check("S15 FUN_6f7261d0：out=[slot+0x48]；imageType==0→FUN_6f63e110(ecx=out,edx=链载 base,雾=ctx+0x2fc)",
          "mov eax, dword ptr [esi + 0x48]" in o61 and "mov dword ptr [edi], eax" in o61
          and "cmp dword ptr [esi], 0" in o61 and "add ecx, 0x2fc" in o61
          and "call 0x6f63e110" in o61 and o61[-1] == "ret 8")

    # ---------- §16 逐顶点色填充体 FUN_6f741330 位义 ----------
    o330 = g.ops(0x6F741330, 700)
    check("S16 FUN_6f741330：bit7=雾／bit9∧bit10=水alpha／无旗→4B SetCount",
          "shr eax, 7" in o330 and "and eax, 1" in o330
          and "test ecx, 0x200" in o330 and "test ecx, 0x400" in o330
          and "lea ecx, [edi + 0x80]" in o330 and "call 0x6f0e05d0" in o330
          and "call 0x6f7261d0" in o330 and "call 0x6f725d90" in o330
          and "call 0x6f7231a0" in o330 and "call 0x6f727ca0" in o330 and "call 0x6f742f80" in o330)

    # ---------- §17 绘制体 FUN_6f737310 流钉 ----------
    o310 = g.ops(0x6F737310, 300)
    check("S17 绘制：格式(0,3)／色支 [+0x84]==[+0x54]→[+0x88] stride4（逐顶点）否则 6f7261d0 stride0"
          "／类号表 state/fmt／DrawIndexed(4,[+0x94],[+0x98])",
          "call 0x6f0e38e0" in o310 and "call 0x6f0e38d0" in o310
          and "cmp dword ptr [esi + 0x84], edi" in o310
          and "mov eax, dword ptr [esi + 0x88]" in o310 and "mov ecx, 4" in o310
          and "call 0x6f7261d0" in o310 and "mov edx, dword ptr [esi + 0x58]" in o310
          and "mov ecx, edi" in o310 and "push 0xc" in o310 and "call 0x6f0e35b0" in o310
          and "shr eax, 9" in o310 and "and eax, 1" in o310
          and "mov edx, dword ptr [edx*4 + 0x6fa585a0]" in o310
          and "push dword ptr [ecx*4 + 0x6fa585d0]" in o310
          and "call 0x6f704950" in o310 and "mov edx, dword ptr [esi + 0x94]" in o310
          and "mov ecx, 4" in o310 and "call 0x6f0e3520" in o310 and "call 0x6f0e3670" in o310)

    # ---------- §18 索引/分配体与填充体钉 ----------
    o6c0 = g.ops(0x6F7176C0, 700)
    check("S18 索引体：subdiv=2−trunc(size·−0.0078125)→+0x28/+0x2c／u16 索引 2·((H−1)W+H)−2→+0x94",
          "mulss xmm0, dword ptr [0x6fa580cc]" in o6c0 and "mov dword ptr [ebx + 0x28], edx" in o6c0
          and "mov dword ptr [ebx + 0x2c], esi" in o6c0
          and "call 0x6f0e0490" in o6c0 and "call 0x6f0e0380" in o6c0
          and "cmp esi, dword ptr [ebx + 0x94]" in o6c0 and "mov dword ptr [eax + 4], esi" in o6c0
          and "mov word ptr [eax + esi*2], di" in o6c0 and o6c0[-1] == "ret 8")
    o010 = g.ops(0x6F740F10, 2000)
    check("S18 填充体：采样 FUN_6f727a80(rec,7)／恒高支 [slot+0x14]+[slot+8]／水上 max(水面+2,采样)"
          "／特殊格 +20.0／imageType z 表／UV 式系数 [0x6fa59564]",
          "call 0x6f727a80" in o010 and "movss xmm0, dword ptr [edi + 0x14]" in o010
          and "addss xmm0, dword ptr [edi + 8]" in o010
          and "addss xmm0, dword ptr [0x6f95ad98]" in o010
          and "addss xmm0, dword ptr [0x6fa59534]" in o010
          and "movss xmm0, dword ptr [eax*4 + 0x6fb6a680]" in o010
          and "mulss xmm3, dword ptr [ebp - 0x44]" in o010
          and "divss xmm2, dword ptr [edi + 0x24]" in o010
          and "movss dword ptr [edi + 0x30], xmm3" in o010 and "movss dword ptr [edi + 0x44], xmm1" in o010)
    o4b0 = g.ops(0x6F7414B0, 400)
    check("S18 走查器：位1 失→清位4／脏→填充+清位3／矩形 6f6efef0→块可见(+0x4e bit0)→6f6eff30→位4",
          "and eax, 0xfffffffb" in o4b0 and "test al, 8" in o4b0 and "call 0x6f740f10" in o4b0
          and "and dword ptr [esi + 4], 0xfffffff7" in o4b0 and "call 0x6f6efef0" in o4b0
          and "call 0x6f722b10" in o4b0 and "test byte ptr [edi + eax + 0x4e], 1" in o4b0
          and "call 0x6f6eff30" in o4b0 and "or dword ptr [esi + 4], 4" in o4b0)

    print("-- PASS=%d FAIL=%d" % (len(PASS), len(FAIL)))
    return 1 if FAIL else 0


def main():
    dll = sys.argv[1]
    out = None
    mode = None
    if "--write" in sys.argv:
        mode, out = "write", sys.argv[sys.argv.index("--write") + 1]
    elif "--check" in sys.argv:
        mode, out = "check", sys.argv[sys.argv.index("--check") + 1]
    import io
    buf = io.StringIO()
    old = sys.stdout
    sys.stdout = buf
    rc = run(dll)
    sys.stdout = old
    text = buf.getvalue()
    sys.stdout.write(text)
    if mode:
        import os
        if mode == "write":
            open(out, "wb").write(text.encode("utf-8"))
            print("--write 摘要落盘 %s" % out)
        else:
            want = open(out, "rb").read()
            if want != text.encode("utf-8"):
                print("[FAIL] --check 摘要不一致")
                rc = 3
            else:
                print("--check 摘要逐字节一致")
    sys.exit(rc)


if __name__ == "__main__":
    main()
