# probe_e0300_splat_ev_static.py -- SPLAT-EV2（E-0300 增补，w44 第 33 轮，2026-12-08）静态字节钉探针
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面：①站 19 前置 tick FUN_6f7376b0 与 CTerrainUberSplats 全体/调用边界/帧推进分治
#     ②站 21 强刷半边 FUN_6f740f10/FUN_6f7373d0/FUN_6f76f190 与 CWorldFrameWar3 +0x2fc/+0x300 普查
#     ③GPU 栅格化 pass 四缺口（消费注记十七①–⑤）静态闭环钉与 FUN_6f7261d0 重大勘误钉
# 函数定界沿 probe_e0250e_cells.py (Img.func_end_off / iter_func)；只读盘面文件，零 REA job，零 War3.exe。
# 用法：PYTHONPATH=.local/pylib python -I evidence/parsers/probe_e0300_splat_ev_static.py <Game.dll>
#       [--write <摘要路径> | --check <摘要路径>]
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py"
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LINES = []
PASS_N = 0
FAIL_N = 0


def out(s):
    LINES.append(s)


def check(name, ok, detail=""):
    global PASS_N, FAIL_N
    if ok:
        PASS_N += 1
    else:
        FAIL_N += 1
    tag = "[PASS] " if ok else "[FAIL] "
    out(tag + name + (("  " + detail) if detail else ""))


class Scanner:
    def __init__(self, path):
        self.img = C.Img(path)
        self.data = self.img.data
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i : tbl + 40 * (i + 1)]
            nm = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((nm, self.base + va, vs, raw, rs))
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.t_va, self.t_off, self.t_sz = t[1], t[3], min(t[2], t[4])

    def off2secva(self, off):
        for nm, va, vs, raw, rs in self.secs:
            if raw <= off < raw + rs:
                return nm, va + (off - raw)
        return "?", off

    def cstr(self, va, n=120):
        o = self.img.va2off(va)
        return self.data[o : o + n].split(b"\0", 1)[0].decode("latin-1")

    def u32(self, va):
        return struct.unpack_from("<I", self.data, self.img.va2off(va))[0]

    def f32(self, va):
        return struct.unpack_from("<f", self.data, self.img.va2off(va))[0]

    def f64(self, va):
        return struct.unpack_from("<d", self.data, self.img.va2off(va))[0]

    def fn_insns(self, va):
        end = self.img.off2va(self.img.func_end_off(va))
        res = []
        for g in self.img.iter_func(va, 20000, detail=False):
            if g.address >= end:
                break
            res.append((g.address, g.mnemonic, g.op_str))
        return end, res

    def e8e9(self, target):
        hits = []
        d, t_off, t_va, t_sz = self.data, self.t_off, self.t_va, self.t_sz
        for i in range(t_sz - 5):
            b = d[t_off + i]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", d, t_off + i + 1)[0]
                if t_va + i + 5 + rel == target:
                    hits.append((t_va + i, "E8" if b == 0xE8 else "E9"))
        return hits

    def dword_refs(self, val):
        pat = struct.pack("<I", val)
        d = self.data
        hits = []
        pos = 0
        while True:
            idx = d.find(pat, pos)
            if idx < 0:
                break
            nm, va = self.off2secva(idx)
            hits.append(f"{nm}:0x{va:08x}")
            pos = idx + 1
        return hits


def part_a_station19(sc):
    out("# Part A: 站 19 前置 tick FUN_6f7376b0 与 CTerrainUberSplats 全体/调用边界")
    # A1: FUN_6f7378d0
    end, ins = sc.fn_insns(0x6F7378D0)
    calls = [(hex(a), m, o) for a, m, o in ins if m == "call"]
    has_gate = any(m == "test" and "0x970" in o and "0x4000" in o for _, m, o in ins)
    check(
        "A1 FUN_6f7378d0 站19编排(门+6f7276d0+6f7376b0+6f737400)",
        len(ins) == 13
        and has_gate
        and [o for _, _, o in calls] == ["0x6f7276d0", "0x6f7376b0", "0x6f737400"],
        f"end=0x{end:08x} n={len(ins)} calls={calls}",
    )
    check(
        "A1 FUN_6f7378d0 全镜像调用方恰1(case 0xe 尾跳)",
        sc.e8e9(0x6F7378D0) == [(0x6F76F13E, "E9")] and sc.dword_refs(0x6F7378D0) == [],
        f"e8e9={[(hex(a),k) for a,k in sc.e8e9(0x6F7378D0)]}",
    )
    # A2: FUN_6f7276d0 & FUN_6f70cba0
    end2, ins2 = sc.fn_insns(0x6F7276D0)
    src_str = sc.cstr(0x6FA592E0)
    check(
        "A2 FUN_6f7276d0 惰性建0x24B管理器(CTerrainUberSplats.h)",
        len(ins2) == 22
        and "CTerrainUberSplats" in src_str
        and any(m == "push" and o == "0x24" for _, m, o in ins2)
        and any(m == "call" and o == "0x6f70cba0" for _, m, o in ins2),
        f"end=0x{end2:08x} src={src_str!r}",
    )
    end_c, ins_c = sc.fn_insns(0x6F70CBA0)
    check(
        "A2 FUN_6f70cba0 管理器ctor清零+0x04..+0x20并存+0=terrain*",
        len(ins_c) == 15
        and sc.e8e9(0x6F70CBA0) == [(0x6F7276F6, "E8")]
        and sc.dword_refs(0x6F70CBA0) == [],
        f"end=0x{end_c:08x} n={len(ins_c)}",
    )
    # A3: FUN_6f7376b0
    end3, ins3 = sc.fn_insns(0x6F7376B0)
    e8_76b0 = sc.e8e9(0x6F7376B0)
    dw_76b0 = sc.dword_refs(0x6F7376B0)
    check(
        "A3 FUN_6f7376b0 体(17条,逆序遍历[+8]/[+0xc]→6f7369f0)",
        len(ins3) == 17
        and any(m == "mov" and o == "esi, dword ptr [edi + 8]" for _, m, o in ins3)
        and any(m == "dec" and o == "esi" for _, m, o in ins3)
        and any(m == "call" and o == "0x6f7369f0" for _, m, o in ins3),
        f"end=0x{end3:08x} n={len(ins3)}",
    )
    check(
        "A3 FUN_6f7376b0 双通道普查: 全镜像唯一调用方 0x6f7378ea",
        e8_76b0 == [(0x6F7378EA, "E8")] and dw_76b0 == [],
        f"e8e9={[(hex(a),k) for a,k in e8_76b0]} dw={dw_76b0}",
    )
    # A4: FUN_6f7369f0
    end4, ins4 = sc.fn_insns(0x6F7369F0)
    e8_69f0 = sc.e8e9(0x6F7369F0)
    dw_69f0 = sc.dword_refs(0x6F7369F0)
    calls4 = [o for _, m, o in ins4 if m == "call"]
    dbl_tbl = (sc.f64(0x6F9517C0), sc.f64(0x6F9517C8))
    check(
        "A4 FUN_6f7369f0 三态纯色刷体(131条;只调6f72e0e0+6f73c7c0×2;零写时间/状态/脏位)",
        len(ins4) == 131
        and calls4 == ["0x6f72e0e0", "0x6f73c7c0", "0x6f73c7c0"]
        and dbl_tbl == (0.0, 4294967296.0),
        f"end=0x{end4:08x} calls={calls4} dbl_tbl={dbl_tbl}",
    )
    check(
        "A4 FUN_6f7369f0 双通道普查: 全镜像唯一调用方 0x6f7376c7",
        e8_69f0 == [(0x6F7376C7, "E8")] and dw_69f0 == [],
        f"e8e9={[(hex(a),k) for a,k in e8_69f0]} dw={dw_69f0}",
    )
    # A5: FUN_6f72e0e0
    end5, ins5 = sc.fn_insns(0x6F72E0E0)
    e8_e0e0 = [a for a, _ in sc.e8e9(0x6F72E0E0)]
    check(
        "A5 FUN_6f72e0e0 槽有效谓词([+0x2c]!=-1;4条;全镜像6站)",
        len(ins5) == 4
        and e8_e0e0 == [0x6F736353, 0x6F7369F7, 0x6F73CF06, 0x6F73CF36, 0x6F73DD96, 0x6F73EC86]
        and sc.dword_refs(0x6F72E0E0) == [],
        f"sites={[hex(x) for x in e8_e0e0]}",
    )
    # A6: 帧推进链 FUN_6f368480 -> FUN_6f770670 -> FUN_6f742860 -> FUN_6f7426d0 -> FUN_6f73ec80
    e8_770670 = [a for a, _ in sc.e8e9(0x6F770670)]
    e8_42860 = [a for a, _ in sc.e8e9(0x6F742860)]
    e8_426d0 = [a for a, _ in sc.e8e9(0x6F7426D0)]
    e8_3ec80 = [a for a, _ in sc.e8e9(0x6F73EC80)]
    end_ec80, ins_ec80 = sc.fn_insns(0x6F73EC80)
    dt_min = sc.u32(0x6F95BE14)
    scale256 = sc.u32(0x6F994ED0)
    check(
        "A6 帧推进链严格分治(6f368480×2→6f770670〔步1走查器/步6推进〕→6f742860→6f7426d0→6f73ec80)",
        e8_770670 == [0x6F368837, 0x6F368892]
        and e8_42860 == [0x6F7706F5]
        and e8_426d0 == [0x6F74287C]
        and e8_3ec80 == [0x6F7426F9]
        and len(ins_ec80) == 55
        and dt_min == 0x3B800000
        and scale256 == 0x43800000,
        f"dt_min=0x{dt_min:08x}(1/256) scale=0x{scale256:08x}(256.0) ec80_end=0x{end_ec80:08x}",
    )
    # A7: FUN_6f7290b0 建站常量与 pauseTime==0 无限驻留契约 + FUN_6f74de40 静态对比
    end_90b0, ins_90b0 = sc.fn_insns(0x6F7290B0)
    eps_u32 = sc.u32(0x6F95A884)
    check(
        "A7 FUN_6f7290b0 0x50B初始化(eps=2^-22=0x34800000;pause<eps→+0x48=1;birth<eps→state=1;type=4)",
        len(ins_90b0) == 133
        and eps_u32 == 0x34800000
        and sc.e8e9(0x6F7290B0) == [(0x6F713DD3, "E8")]
        and any(m == "call" and o == "0x6f713250" for _, m, o in ins_90b0),
        f"end=0x{end_90b0:08x} eps=0x{eps_u32:08x}",
    )
    end_de40, ins_de40 = sc.fn_insns(0x6F74DE40)
    de40_calls = [o for _, m, o in ins_de40 if m == "call"]
    check(
        "A7 FUN_6f74de40 装饰静态UberSplat直调6f713250不入CTerrainUberSplats管理器",
        len(ins_de40) == 91 and "0x6f713250" in de40_calls and "0x6f7276d0" not in de40_calls,
        f"end=0x{end_de40:08x} has_6f713250=True has_6f7276d0=False",
    )
    # A8: FUN_6f7276d0 全 12 处调用站
    sites_76d0 = [a for a, _ in sc.e8e9(0x6F7276D0)]
    want_76d0 = [
        0x6F7378DF, 0x6F742866, 0x6F76D7E5, 0x6F76D8BB,
        0x6F76DAFD, 0x6F76DB72, 0x6F76DB86, 0x6F76F02D,
        0x6F76F1BD, 0x6F76F7EE, 0x6F76F80E, 0x6F76F92E,
    ]
    end_eb00, ins_eb00 = sc.fn_insns(0x6F73EB00)
    end_8df0, ins_8df0 = sc.fn_insns(0x6F738DF0)
    check(
        "A8 FUN_6f7276d0 全镜像12站(渲染1/推进1/创建2/克隆1/完结1/销毁1/复位1/旗标4)+Finish/Reset体",
        sites_76d0 == want_76d0 and len(ins_eb00) == 74 and len(ins_8df0) == 14,
        f"count={len(sites_76d0)} eb00_n={len(ins_eb00)} 8df0_n={len(ins_8df0)}",
    )


def part_b_station21(sc):
    out("# Part B: 站 21 强刷半边 walk::force_refresh (FUN_6f740f10/6f7373d0/6f76f190) 调用方边界普查")
    # B1: FUN_6f740f10
    e8_0f10 = sc.e8e9(0x6F740F10)
    dw_0f10 = sc.dword_refs(0x6F740F10)
    check(
        "B1 FUN_6f740f10 双通道普查: 全镜像恰2站(单槽6f7373e7/走查器6f7414e9),零DWORD",
        e8_0f10 == [(0x6F7373E7, "E8"), (0x6F7414E9, "E8")] and dw_0f10 == [],
        f"e8e9={[(hex(a),k) for a,k in e8_0f10]} dw={dw_0f10}",
    )
    # B2: FUN_6f7373d0
    end_73d0, ins_73d0 = sc.fn_insns(0x6F7373D0)
    e8_73d0 = sc.e8e9(0x6F7373D0)
    dw_73d0 = sc.dword_refs(0x6F7373D0)
    calls_73d0 = [o for _, m, o in ins_73d0 if m == "call"]
    has_branch = any(m.startswith("j") or m == "cmp" or m == "test" for _, m, _ in ins_73d0)
    check(
        "B2 FUN_6f7373d0 无分支无门无越界无清脏(18条: 6f740f10→6f737310);全镜像唯一调用6f76f198",
        len(ins_73d0) == 18
        and not has_branch
        and calls_73d0 == ["0x6f740f10", "0x6f737310"]
        and e8_73d0 == [(0x6F76F198, "E8")]
        and dw_73d0 == [],
        f"end=0x{end_73d0:08x} calls={calls_73d0} branch={has_branch}",
    )
    # B3: FUN_6f76f190 & 层21臂 0x6f363289
    e8_f190 = sc.e8e9(0x6F76F190)
    dw_f190 = sc.dword_refs(0x6F76F190)
    end_289, ins_289 = sc.fn_insns(0x6F363289)
    check(
        "B3 FUN_6f76f190 双通道普查: 全镜像唯一调用 0x6f3632a7(层21处理器0x6f363289)",
        e8_f190 == [(0x6F3632A7, "E8")]
        and dw_f190 == []
        and any(m == "cmp" and o == "ecx, -1" for _, m, o in ins_289)
        and any(m == "cmp" and o == "dword ptr [esi + 0x2fc], 0" for _, m, o in ins_289),
        f"e8e9={[(hex(a),k) for a,k in e8_f190]} arm_end=0x{end_289:08x}",
    )
    # B4: 走查器 FUN_6f7414b0 唯一调用方对比
    check(
        "B4 FUN_6f7414b0 双通道普查: 全镜像唯一调用 0x6f714d7b(FUN_6f714d10)",
        sc.e8e9(0x6F7414B0) == [(0x6F714D7B, "E8")] and sc.dword_refs(0x6F7414B0) == [],
        f"e8e9={[(hex(a),k) for a,k in sc.e8e9(0x6F7414B0)]}",
    )
    # B5: CWorldFrameWar3 +0x300 / +0x2fc 生命周期五写方
    end_d700, ins_d700 = sc.fn_insns(0x6F36D700)
    e8_d700 = [a for a, _ in sc.e8e9(0x6F36D700)]
    e8_d870 = [a for a, _ in sc.e8e9(0x6F36D870)]
    check(
        "B5 FUN_6f36d700 建class 5 AOE目标指示圈(+0x300,6f76d400 type=5 + 6f76f4e0(1,0));恰2调用站",
        len(ins_d700) == 93
        and any(m == "push" and o == "5" for _, m, o in ins_d700)
        and any(m == "call" and o == "0x6f76d400" for _, m, o in ins_d700)
        and any(m == "call" and o == "0x6f76f4e0" for _, m, o in ins_d700)
        and e8_d700 == [0x6F38C5C5, 0x6F390C9C]
        and sc.dword_refs(0x6F36D700) == [],
        f"d700_callers={[hex(x) for x in e8_d700]}",
    )
    check(
        "B5 FUN_6f36d870 建筑幽灵(+0x2f8)互斥清+0x300=-1;恰2调用站",
        e8_d870 == [0x6F38C576, 0x6F390C80] and sc.dword_refs(0x6F36D870) == [],
        f"d870_callers={[hex(x) for x in e8_d870]}",
    )
    check(
        "B5 视口进出虚槽写+0x2fc: FUN_6f3679a0@vt[0x6f98dd58](置1) / FUN_6f367a90@vt[0x6f98dd5c](清0)",
        sc.u32(0x6F98DD58) == 0x6F3679A0
        and sc.u32(0x6F98DD5C) == 0x6F367A90
        and sc.e8e9(0x6F3679A0) == []
        and sc.e8e9(0x6F367A90) == [],
        "vt_enter=0x6f3679a0 vt_leave=0x6f367a90",
    )
    # B6: 位置追踪 FUN_6f368d60 与帧首 bit5 置位
    e8_8d60 = [a for a, _ in sc.e8e9(0x6F368D60)]
    z_off = sc.f32(0x6F97B4A0)
    end_8d60, ins_8d60 = sc.fn_insns(0x6F368D60)
    check(
        "B6 FUN_6f368d60 光标追踪写+0x300位置(z+10.0f→6f76f540|8;4调用站)+帧首6f76f550置bit5",
        e8_8d60 == [0x6F367A17, 0x6F368185, 0x6F3685AE, 0x6F36ECD1]
        and z_off == 10.0
        and any(m == "call" and o == "0x6f76f540" for _, m, o in ins_8d60)
        and (0x6F368219, "E8") in sc.e8e9(0x6F76F550),
        f"8d60_callers={[hex(x) for x in e8_8d60]} z_off={z_off}",
    )


def part_c_gpu_gaps(sc):
    out("# Part C: GPU 栅格化 pass 四缺口（消费注记十七①–⑤）静态闭环钉")
    # C1: 缺口① 采样 wrap/clamp (FUN_6f73ca20 -> 6f6fe6d0 -> 6f197450 -> 6f1964a0 / 6f0eb600)
    end_ca20, ins_ca20 = sc.fn_insns(0x6F73CA20)
    ops_ca20 = [f"{m} {o}" for _, m, o in ins_ca20]
    check(
        "C1 缺口① FUN_6f73ca20 纹理flags位掩码(非4→0x01;type4→0x02;bit2/3=0全钳;3调用站)",
        len(ins_ca20) == 116
        and "and eax, 0xffffffc1" in ops_ca20
        and "or eax, 1" in ops_ca20
        and "cmp dword ptr [ebx + ecx], 4" in ops_ca20
        and "and eax, 0xfffffffe" in ops_ca20
        and "or eax, 2" in ops_ca20
        and [a for a, _ in sc.e8e9(0x6F73CA20)] == [0x6F71334D, 0x6F75E42D, 0x6F76F6AA],
        f"end=0x{end_ca20:08x} callers={[hex(a) for a,_ in sc.e8e9(0x6F73CA20)]}",
    )
    end_64a0, ins_64a0 = sc.fn_insns(0x6F1964A0)
    test_masks = [o for _, m, o in ins_64a0 if m == "test" and ("cl," in o or "al," in o)]
    check(
        "C1 缺口① 缓存键比较 FUN_6f1964a0 仅检验低6位(0x03/0x04/0x08/0x10/0x20),高26位栈残值零影响",
        test_masks == ["cl, 3", "cl, 4", "cl, 8", "cl, 0x10", "al, 0x20"],
        f"masks={test_masks}",
    )
    ext_str = sc.cstr(0x6F95FE10)
    ext_refs = sc.dword_refs(0x6FBC5E94)
    check(
        "C1 缺口① edge_clamp 扩展位 0x6fbc5e94 检 GL_EXT_texture_edge_clamp(2处引用:初始化+上传)",
        ext_str == "GL_EXT_texture_edge_clamp"
        and ext_refs == [".text:0x6f0eb6bc", ".text:0x6f0ebd96"],
        f"str={ext_str!r} refs={ext_refs}",
    )
    # C2: 缺口② 纹理单元模式 (0x6fbedb08 + FUN_6f0e44a0 + FUN_6f704970 + FUN_6f0e5220 + FUN_6f0eb230)
    check(
        "C2 缺口② 绑定块 0x6fbedb08..0x6fbedb1c 全镜像引用: unit0 mode恒1/unit1 mode·tex零引用",
        sc.dword_refs(0x6FBEDB08) == [".text:0x6f017a51", ".text:0x6f70497d", ".text:0x6f704992"]
        and sc.dword_refs(0x6FBEDB0C) == [".text:0x6f704983"]
        and sc.dword_refs(0x6FBEDB10) == []
        and sc.dword_refs(0x6FBEDB14) == [".text:0x6f704978"]
        and sc.dword_refs(0x6FBEDB18) == []
        and sc.dword_refs(0x6FBEDB1C) == [".text:0x6f70498c"],
        "init=6f017a50→6f0e44a0 writer=6f704970 unit1=BSS_ZERO",
    )
    end_5220, ins_5220 = sc.fn_insns(0x6F0E5220)
    end_b230, ins_b230 = sc.fn_insns(0x6F0EB230)
    ops_b230 = [f"{m} {o}" for _, m, o in ins_b230]
    check(
        "C2 缺口② FUN_6f0e5220=绑纹脏检查门(29条)+FUN_6f0eb230 unit0 mode1→GL_MODULATE(0x2100)",
        len(ins_5220) == 29
        and len(ins_b230) == 102
        and "cmp dword ptr [edi], 1" in ops_b230
        and "setne al" in ops_b230
        and "add eax, 0x2100" in ops_b230,
        f"5220_n={len(ins_5220)} b230_n={len(ins_b230)} mode1=>0x2100",
    )
    # C3: 缺口③ 逐顶点色 GL 类型/分量序与 GL_COLOR_MATERIAL
    vt_slots = [sc.u32(0x6F95D960 + s * 4) for s in range(24, 31)]
    want_slots = [0x6F0E7050, 0x6F0E7030, 0x6F0F17A0, 0x6F0F18D0, 0x6F0F1750, 0x6F0F1A30, 0x6F0F1B60]
    jtbl_f1370 = [sc.u32(0x6F0F1690 + k * 4) for k in range(6)]
    end_12f0, ins_12f0 = sc.fn_insns(0x6F0F12F0)
    ops_12f0 = [f"{m} {o}" for _, m, o in ins_12f0]
    check(
        "C3 缺口③ CGxDeviceOpenGl 槽24..30与格式3(0x6f0f163f→6f0f12f0)路径钉",
        vt_slots == want_slots and jtbl_f1370[3] == 0x6F0F163F,
        f"slots={[hex(x) for x in vt_slots]} jtbl[3]=0x{jtbl_f1370[3]:08x}",
    )
    check(
        "C3 缺口③ FUN_6f0f12f0(39条): glColorPointer(4,UNSIGNED_BYTE=0x1401,0)+GL_COLOR_MATERIAL+BGRA→RGBA洗牌",
        len(ins_12f0) == 39
        and "push 0x8076" in ops_12f0
        and "push 0x1401" in ops_12f0
        and "push 0xb57" in ops_12f0
        and "movzx edx, byte ptr [eax + 3]" in ops_12f0
        and "add eax, dword ptr [0x6fbc5f8c]" in ops_12f0,
        f"end=0x{end_12f0:08x}",
    )
    # glColorMaterial call site check
    cm_refs = sc.dword_refs(0x6F94E53C)
    o_cm = sc.img.va2off(0x6F0EA9E6)
    cm_bytes = sc.data[o_cm : o_cm + 16].hex()
    check(
        "C3 缺口③ glColorMaterial 全镜像唯一调用站 0x6f0ea9f0 固定(GL_FRONT_AND_BACK=0x408,AMBIENT_AND_DIFFUSE=0x1602)",
        cm_refs == [".text:0x6f0ea9f2", ".text:0x6f7729ca"]
        and cm_bytes.startswith("68021600006808040000ff153ce5946f"),
        f"refs={cm_refs} bytes={cm_bytes[:32]}",
    )
    # C4: 缺口④ 雾三通道 + FUN_6f7261d0 勘误
    e8_c390 = [a for a, _ in sc.e8e9(0x6F36C390)]
    e8_d9b0 = [a for a, _ in sc.e8e9(0x6F36D9B0)]
    fog_tbl = [sc.u32(0x6FB66C60 + k * 4) for k in range(4)]
    check(
        "C4 缺口④a 硬件GL_FOG对局链: CFog初始化/复位6f36c390(TerrainZFog)+覆盖6f36d9b0(w3i/SetTerrainFogEx)+模式表",
        e8_c390 == [0x6F1F3104, 0x6F35F99D]
        and e8_d9b0 == [0x6F1F6C4F, 0x6F366EB5]
        and sc.cstr(0x6F98DC6C) == "TerrainZFog"
        and fog_tbl == [0x2601, 0x800, 0x801, 7],
        f"c390={[hex(x) for x in e8_c390]} d9b0={[hex(x) for x in e8_d9b0]} tbl={[hex(x) for x in fog_tbl]}",
    )
    end_5d90, ins_5d90 = sc.fn_insns(0x6F725D90)
    end_5e80, ins_5e80 = sc.fn_insns(0x6F725E80)
    check(
        "C4 缺口④b 软件逐顶点雾FUN_6f725d90(73条)+6f725e80(84条)=FogOfWar表2/3查色(偏置64.0f/位9开关)",
        len(ins_5d90) == 73
        and len(ins_5e80) == 84
        and sc.f32(0x6FB6A670) == 64.0
        and any("0x9dc" in o for _, _, o in ins_5d90)
        and any("0x19dc" in o for _, _, o in ins_5d90),
        f"5d90_n={len(ins_5d90)} 5e80_n={len(ins_5e80)} offset=64.0",
    )
    end_61d0, ins_61d0 = sc.fn_insns(0x6F7261D0)
    ops_61d0 = [(hex(a), f"{m} {o}") for a, m, o in ins_61d0]
    check(
        "C4 缺口④c FUN_6f7261d0 重大勘误钉: 0x6f7261da lea edx,[esi+0x48](非链载)+[host+0x2fc]=ShadowImageColor",
        len(ins_61d0) == 22
        and ("0x6f7261da", "lea edx, [esi + 0x48]") in ops_61d0
        and ("0x6f7261e8", "add ecx, 0x2fc") in ops_61d0
        and sc.cstr(0x6FA58C34) == "ShadowImageColor"
        and sc.cstr(0x6F98DAAC) == "FogOfWar",
        f"61d0_n={len(ins_61d0)} edx_site=0x6f7261da key=FogOfWar/ShadowImageColor",
    )
    # C5: 缺口⑤ alpha test + blend
    inv255 = sc.u32(0x6F95FA08)
    alpha_tbl = [sc.u32(0x6FB66618 + k * 4) for k in range(6)]
    ref_bits = struct.unpack("<I", struct.pack("<f", struct.unpack("<f", struct.pack("<I", inv255))[0] * 4.0))[0]
    has_blend_eq = any("glBlendEquation" in s for s in sc.img.iat.values())
    has_blend_sep = any("glBlendFuncSeparate" in s for s in sc.img.iat.values())
    check(
        "C5 缺口⑤ alpha test: ALPHAREF[2]=4 × 0x3b808081 = 0x3c808081 + GL_GEQUAL(0x206);无BlendEquation/Separate",
        inv255 == 0x3B808081
        and alpha_tbl[2] == 4
        and ref_bits == 0x3C808081
        and not has_blend_eq
        and not has_blend_sep,
        f"inv255=0x{inv255:08x} alpha_ref=0x{ref_bits:08x} alpha_tbl={alpha_tbl}",
    )


def main():
    if len(sys.argv) < 2:
        print("usage: probe_e0300_splat_ev_static.py <Game.dll> [--write <out> | --check <out>]")
        return 2
    dll = sys.argv[1]
    sc = Scanner(dll)
    out(f"sha256 {sc.img.sha256}")
    check("00 Game.dll sha256 基准一致", sc.img.sha256 == GAME_SHA, sc.img.sha256)
    part_a_station19(sc)
    part_b_station21(sc)
    part_c_gpu_gaps(sc)
    out(f"-- PASS={PASS_N} FAIL={FAIL_N}")
    body = "\n".join(LINES) + "\n"
    if len(sys.argv) >= 4 and sys.argv[2] == "--write":
        if FAIL_N != 0:
            print(body, end="")
            print(f"ERROR: FAIL={FAIL_N}, refusing --write", file=sys.stderr)
            return 1
        Path(sys.argv[3]).write_bytes(body.encode("utf-8"))
        h = hashlib.sha256(body.encode("utf-8")).hexdigest()
        print(f"WROTE {sys.argv[3]} bytes={len(body.encode('utf-8'))} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    if len(sys.argv) >= 4 and sys.argv[2] == "--check":
        want = Path(sys.argv[3]).read_bytes()
        got = body.encode("utf-8")
        h = hashlib.sha256(got).hexdigest()
        if want != got:
            print(f"MISMATCH against {sys.argv[3]} got_sha256={h}", file=sys.stderr)
            return 1
        print(f"CHECK OK {sys.argv[3]} bytes={len(got)} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    print(body, end="")
    return 0 if FAIL_N == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
