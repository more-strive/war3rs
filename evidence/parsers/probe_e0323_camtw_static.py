# -*- coding: utf-8 -*-
"""E-0323 增补（CAM-EV 2026-12-10）静态探针：镜头补间引擎全链 ＋ 噪声/旋转逐帧积分（零桥 Capstone）。

用法：
  python -I evidence/parsers/probe_e0323_camtw_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0323_camtw_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_camtw_static.py --check  # 校验盘面摘要字节一致

只读盘面 Game.dll 1.27.0.52240；零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach。
未决①（负时长补间帧步进）与未决④（噪声/旋转逐帧积分）的静态锚定面；执行台真字节向量见
probe_e0323_camtw_emu.py。承 E-0323 原窗（C1–C5/K-1..K-3/未决①..④原文）与 E-0213 伪码面。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-camtw-static.txt")


def data_u32(pe, va):
    """读段内 dword；raw 未映射但落在某段虚拟范围内＝BSS 零初始化（装载期清零），返 0。"""
    for name, sva, vsize, raw, rsize in pe.secs:
        if sva <= va < sva + vsize:
            off = pe.va2off(va)
            if off is None:
                return 0, True  # zero-init BSS
            return struct.unpack_from("<I", pe.data, off)[0], False
    raise AssertionError("VA 0x%08x not in any section virtual range" % va)


def f32(pe, va):
    v, _ = data_u32(pe, va)
    return struct.unpack("<f", struct.pack("<I", v))[0]


def ins(pe, va):
    """va 处单条指令 (mnemonic, op_str)。"""
    t = pe.dis(va, 16)
    assert t, "undecodable at 0x%08x" % va
    _, _, mn, op, _ = t[0]
    return mn, op


def call_at(pe, va):
    mn, op = ins(pe, va)
    assert mn == "call", "not call at 0x%08x: %s %s" % (va, mn, op)
    return int(op, 16)


def imm32(pe, va):
    off = pe.va2off(va)
    return struct.unpack_from("<I", pe.data, off)[0]


def main():
    lines = []
    emit = lines.append
    n_pass = 0
    n_fail = 0

    def chk(label, cond, detail=""):
        nonlocal n_pass, n_fail
        if cond:
            n_pass += 1
            emit("  [PASS] %s%s" % (label, (" — " + detail) if detail else ""))
        else:
            n_fail += 1
            emit("  [FAIL] %s%s" % (label, (" — " + detail) if detail else ""))

    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    game_sha = hashlib.sha256(pe.data).hexdigest()
    emit("E-0323 增补 CAM-EV 静态摘要（镜头补间引擎全链 ＋ 噪声/旋转逐帧积分）")
    emit("=" * 78)
    emit("[Identity]")
    emit("  Game.dll sha256: %s" % game_sha)
    chk("Game.dll sha256 matches 1.27.0.52240 baseline", game_sha == EXPECTED_GAME_SHA256)

    # ---------- T1 补间构造链 FUN_6f341600 ----------
    emit("")
    emit("[T1] 补间构造链 FUN_6f341600（field 分派 → FUN_6f03af40 造节点 → FUN_6f2644d0 槽安装）")
    chk("FUN_6f341600 头 call FUN_6f346ae0(field)（代理复位）",
        call_at(pe, 0x6F34162D) == 0x6F346AE0, "call@0x6f34162d")
    mn, op = ins(pe, 0x6F341632)
    chk("FUN_6f341600 field>9 越界门（cmp edi,9; ja）＋跳表基 0x6f341920",
        (mn, op) == ("cmp", "edi, 9") and ins(pe, 0x6F34163B) == ("jmp", "dword ptr [edi*4 + 0x6f341920]"))
    for fld, slot, stat, ret_va, loc in ((8, 0x0DC, 0x0CC, 0x6F341680, "+ 8"),
                                         (7, 0x0F4, 0x0E4, 0x6F3416C6, "- 0x18"),
                                         (0, 0x10C, 0x0FC, 0x6F34170C, "- 0x24"),
                                         (1, 0x124, 0x114, 0x6F341752, "- 0x30"),
                                         (2, 0x184, 0x174, 0x6F341798, "- 0x3c"),
                                         (3, 0x154, 0x144, 0x6F3417DE, "- 0x48"),
                                         (4, 0x19C, 0x18C, 0x6F341824, "- 0x54"),
                                         (5, 0x16C, 0x15C, 0x6F34186A, "- 0x60"),
                                         (6, 0x13C, 0x12C, 0x6F3418B0, "- 0x6c"),
                                         (9, 0x1C4, 0x1B4, 0x6F3418F3, "- 0x78")):
        ok = ins(pe, ret_va) == ("mov", "ecx, dword ptr [ebp %s]" % loc)
        chk("field %d: stat +0x%03x / 代理槽 +0x%03x / 返回读 [ebp %s]" % (fld, stat, slot, loc), ok)
    chk("FUN_6f341600 ret 0xc @0x6f34191a", ins(pe, 0x6F34191A) == ("ret", "0xc"))

    # ---------- T2 载体虚表安装（ctor 0x6f33fdd0 体） ----------
    emit("")
    emit("[T2] CCameraWar3 ctor 载体虚表安装（float/angle/Vec3 三族）")
    vt_stores = [
        (0x6F33FFB9, 0x0CC, 0x6F96FD60), (0x6F33FFFF, 0x0E4, 0x6F98B2CC),
        (0x6F340045, 0x0FC, 0x6F96FD60), (0x6F34008B, 0x114, 0x6F96FD60),
        (0x6F3400D1, 0x12C, 0x6F96FD60), (0x6F340117, 0x144, 0x6F98B2CC),
        (0x6F34015D, 0x15C, 0x6F98B2CC), (0x6F3401A3, 0x174, 0x6F98B2CC),
        (0x6F3401E9, 0x18C, 0x6F98B2CC), (0x6F34022F, 0x1A4, 0x6F98B2EC),
        (0x6F340257, 0x1B4, 0x6F96FD60), (0x6F34029D, 0x1D0, 0x6F96FD60),
        (0x6F340501, 0x468, 0x6F98B2EC), (0x6F3405A1, 0x4AC, 0x6F98B2CC),
    ]
    for va, disp, vt in vt_stores:
        mn, op = ins(pe, va)
        want = "dword ptr [edi + 0x%x], 0x%x" % (disp, vt)
        chk("ctor 0x%08x: mov %s" % (va, want), (mn, op) == ("mov", want), op)

    # ---------- T3 节点与工厂 ----------
    emit("")
    emit("[T3] 补间包装节点（16B, vt 0x6f952910）与工厂 FUN_6f03af40")
    node_vt = [pe.u32(0x6F952910 + 4 * i) for i in range(8)]
    exp_node_vt = [0x6F031FB0, 0x6F03ABC0, 0x6F043E10, 0x6F043D80,
                   0x6F043E40, 0x6F043E60, 0x6F0446D0, 0x6F0445F0]
    chk("节点虚表 8 槽 == [0x6f031fb0,0x6f03abc0,0x6f043e10,0x6f043d80,0x6f043e40,0x6f043e60,0x6f0446d0,0x6f0445f0]",
        node_vt == exp_node_vt, str([hex(x) for x in node_vt]))
    chk("FUN_6f03af40 storm alloc (0,0x77,0x6f952930,0x10)＋尾段 call FUN_6f0454d0＋ret 0xc",
        ins(pe, 0x6F03AF55) == ("push", "0") and ins(pe, 0x6F03AF57) == ("push", "0x77")
        and ins(pe, 0x6F03AF59) == ("push", "0x6f952930") and ins(pe, 0x6F03AF5E) == ("push", "0x10")
        and call_at(pe, 0x6F03AF96) == 0x6F0454D0 and ins(pe, 0x6F03AFAD) == ("ret", "0xc"))
    chk("节点 vt+0x10 → 解析 handle→[+0x30]（值 getter）；vt+0x14 → …→[+0x54]（时长 getter）",
        ins(pe, 0x6F043E50) == ("mov", "eax, dword ptr [eax + 0x30]")
        and ins(pe, 0x6F043E6A) == ("mov", "eax, dword ptr [eax + 0x54]"))

    # ---------- T4 装配漏斗 FUN_6f0454d0 ----------
    emit("")
    emit("[T4] 装配漏斗 FUN_6f0454d0（sign 旗→FUN_6f0450a0；rate→FUN_6f045670；dur→2e-7 门/FLT_MAX→FUN_6f045600；绑定 vt+0x18）")
    chk("call 链 6f037350/6f0450a0/6f045670/6f0528b0/6f045600＋ret 0x10",
        call_at(pe, 0x6F0454E0) == 0x6F037350 and call_at(pe, 0x6F0454F5) == 0x6F0450A0
        and call_at(pe, 0x6F0454FF) == 0x6F045670 and call_at(pe, 0x6F04550F) == 0x6F0528B0
        and call_at(pe, 0x6F04553A) == 0x6F045600 and ins(pe, 0x6F04554A) == ("ret", "0x10"))
    chk("2e-7 门（comiss [0x6fb59468] vs |dur|）＋cmovbe 缺省换 [0x6fb59730]",
        ins(pe, 0x6F04552C) == ("comiss", "xmm0, dword ptr [ebp + 0xc]")
        and ins(pe, 0x6F045530) == ("mov", "eax, dword ptr [0x6fb59730]")
        and ins(pe, 0x6F045535) == ("cmovbe", "eax, dword ptr [ebp + 0x14]"))
    chk("2e-7 常量 [0x6fb59468] == 2.0e-7f；缺省链 [0x6fb59730]→0x6fb59478→FLT_MAX(0x7f7fffff)",
        abs(f32(pe, 0x6FB59468) - 2.0e-7) < 1e-12
        and pe.u32(0x6FB59730) == 0x6FB59478 and pe.u32(0x6FB59478) == 0x7F7FFFFF,
        "def=0x%08x val=0x%08x" % (pe.u32(0x6FB59730), pe.u32(0x6FB59478)))
    chk("FUN_6f045670（rate setter, ret4）＝6f037350+FUN_6f10e600；FUN_6f045600（dur setter, ret0xc）＝6f037350+FUN_6f10e690",
        call_at(pe, 0x6F04567C) == 0x6F037350 and call_at(pe, 0x6F045683) == 0x6F10E600
        and ins(pe, 0x6F045689) == ("ret", "4")
        and call_at(pe, 0x6F045612) == 0x6F037350 and call_at(pe, 0x6F045619) == 0x6F10E690
        and ins(pe, 0x6F04561F) == ("ret", "0xc"))
    chk("FUN_6f10e690 FLT_MAX 哨兵门（值 vs [0x6fb59478]；旧时长 [+0x54]；入口 [+0x1c] 空直退）",
        ins(pe, 0x6F10E6B7) == ("movss", "xmm1, dword ptr [0x6fb59478]")
        and ins(pe, 0x6F10E6C4) == ("movss", "xmm0, dword ptr [esi + 0x54]")
        and ins(pe, 0x6F10E697) == ("mov", "edx, dword ptr [esi + 0x1c]"))
    chk("FUN_6f2644d0 槽安装（refcnt 换＋尾写 [esi]=[edi]；ret4）",
        ins(pe, 0x6F2644E9) == ("dec", "dword ptr [ecx + 4]")
        and ins(pe, 0x6F2644F4) == ("mov", "dword ptr [esi], eax")
        and ins(pe, 0x6F2644FB) == ("ret", "4"))

    # ---------- T5 注册表（桶/键/容器） ----------
    emit("")
    emit("[T5] 补间注册表：桶位/键/容器全局")
    chk("FUN_6f0450a0 键 'dom^mcr`'（0x5e6d6f64 / 0x6072636d）＋桶门（sign [esi+0x14] / flag==2）",
        ins(pe, 0x6F0450DB) == ("mov", "dword ptr [ebp - 0x30], 0x5e6d6f64")
        and ins(pe, 0x6F0450E2) == ("mov", "dword ptr [ebp - 0x2c], 0x6072636d")
        and ins(pe, 0x6F045109) == ("test", "dword ptr [esi + 0x14], 0x80000000")
        and ins(pe, 0x6F045112) == ("cmp", "dword ptr [ebp + 0xc], 2")
        and ins(pe, 0x6F045118) == ("mov", "dword ptr [ebp - 0xc], 0xfffffffe"))
    chk("FUN_6f0450a0 '+agl' 门（cmp [eax+0xc],0x2b61676c）＋槽句柄拷 [edi+0x14/0x18]→node[+8/+0xc]",
        ins(pe, 0x6F0450C9) == ("cmp", "dword ptr [eax + 0xc], 0x2b61676c")
        and ins(pe, 0x6F045137) == ("mov", "dword ptr [ebx + 8], edx")
        and ins(pe, 0x6F04513D) == ("mov", "dword ptr [ebx + 0xc], edx"))
    chk("FUN_6f1012b0 容器工厂（[0x6fbc5fb0]→[+0x10] 间接 call；vt+0xc；vt+0x44；ret4）",
        ins(pe, 0x6F1012B3) == ("mov", "eax, dword ptr [0x6fbc5fb0]")
        and ins(pe, 0x6F1012BE) == ("mov", "eax, dword ptr [eax + 0x10]")
        and ins(pe, 0x6F1012D1) == ("call", "dword ptr [edx + 0xc]")
        and ins(pe, 0x6F1012DF) == ("call", "dword ptr [eax + 0x44]")
        and ins(pe, 0x6F1012E8) == ("ret", "4"))
    chk("FUN_6f108da0 桶选择（sign [attr+0x14] → 容器+0x14 / 容器+0x68；ret4）",
        ins(pe, 0x6F108DA6) == ("test", "dword ptr [eax + 0x14], 0x80000000")
        and ins(pe, 0x6F108DAD) == ("lea", "eax, [ecx + 0x14]")
        and ins(pe, 0x6F108DB2) == ("lea", "eax, [ecx + 0x68]")
        and ins(pe, 0x6F108DB6) == ("ret", "4"))
    chk("FUN_6f109f60 复位体（[+0x44]=0.0f／[+0x48]=-1／[+0x4c]=0；ret4）",
        call_at(pe, 0x6F109F69) == 0x6F1A76F0
        and ins(pe, 0x6F109F6E) == ("mov", "eax, dword ptr [0x6fbb81d4]")
        and ins(pe, 0x6F109F73) == ("mov", "dword ptr [esi + 0x44], eax")
        and ins(pe, 0x6F109F76) == ("mov", "dword ptr [esi + 0x48], 0xffffffff")
        and ins(pe, 0x6F109F7D) == ("mov", "dword ptr [esi + 0x4c], 0")
        and ins(pe, 0x6F109F86) == ("ret", "4"))
    chk("FUN_6f11f280 推进体（选桶→entry+0x40 软加→脏旗 0x10000→inc [entry+0x50]→FUN_6f10aa60）",
        call_at(pe, 0x6F11F292) == 0x6F108DA0
        and ins(pe, 0x6F11F2AD) == ("lea", "edx, [edi + 0x40]")
        and call_at(pe, 0x6F11F2B3) == 0x6F0529D0
        and ins(pe, 0x6F11F2C9) == ("or", "dword ptr [eax + 0x10], 0x10000")
        and ins(pe, 0x6F11F2F5) == ("inc", "dword ptr [edi + 0x50]")
        and call_at(pe, 0x6F11F317) == 0x6F10AA60)

    # ---------- T6 求值核 ----------
    emit("")
    emit("[T6] 求值核 FUN_6f1095f0（显示值 ＝ Q([entry+0x40]−[attr+0x70]) ＋ deq([entry+0x44]−[attr+0x74])×[entry+0x48]）")
    chk("常量：eps [0x6fb59394]==1e-4f、零 [0x6fbb81d4]==0.0f",
        abs(f32(pe, 0x6FB59394) - 1e-4) < 1e-9 and f32(pe, 0x6FBB81D4) == 0.0,
        "eps=%r zero=%r" % (f32(pe, 0x6FB59394), f32(pe, 0x6FBB81D4)))
    chk("call 链 6f0528b0/6f053b90/6f0527e0/6f0529d0",
        call_at(pe, 0x6F109602) == 0x6F0528B0 and call_at(pe, 0x6F109635) == 0x6F053B90
        and call_at(pe, 0x6F109641) == 0x6F0527E0 and call_at(pe, 0x6F10964C) == 0x6F0529D0)
    chk("键差整数门（edx=[entry+0x44]；eax=[attr+0x74]；cmp/sub；rate 底 edx=&[entry+0x48]）＋ret 0x14",
        ins(pe, 0x6F109626) == ("mov", "edx, dword ptr [ebp + 0x10]")
        and ins(pe, 0x6F109629) == ("mov", "eax, dword ptr [ebp + 0x18]")
        and ins(pe, 0x6F10963B) == ("lea", "edx, [edi + 0x48]")
        and ins(pe, 0x6F10965A) == ("ret", "0x14"))
    chk("FUN_6f0528b0 量化核（xor 0x80000000＋and 0x7f800000＋双移位合并；ret4）",
        ins(pe, 0x6F0528C4) == ("xor", "eax, 0x80000000")
        and ins(pe, 0x6F0528C9) == ("and", "ecx, 0x7f800000")
        and ins(pe, 0x6F052955) == ("ret", "4"))

    # ---------- T7 CCameraWar3::Tick ----------
    emit("")
    emit("[T7] CCameraWar3::Tick = FUN_6f342020（旋转矩阵合成＋噪声采样宿主＋dt 存档）")
    chk("旋转模式门（cmp [edi+0x38],2；sete bl）",
        ins(pe, 0x6F342072) == ("cmp", "dword ptr [edi + 0x38], 2")
        and ins(pe, 0x6F342076) == ("sete", "bl"))
    chk("旋转角读 FUN_6f045740(ecx=cam+0x4ac)＋矩阵种子轴 (0,0,1) 内联写",
        ins(pe, 0x6F3420A6) == ("lea", "ecx, [edi + 0x4ac]")
        and call_at(pe, 0x6F3420AC) == 0x6F045740
        and ins(pe, 0x6F3420CA) == ("mov", "dword ptr [esp + 0x40], 0")
        and ins(pe, 0x6F3420D2) == ("mov", "dword ptr [esp + 0x44], 0")
        and ins(pe, 0x6F3420DA) == ("mov", "dword ptr [esp + 0x48], 0x3f800000")
        and call_at(pe, 0x6F3420E7) == 0x6F1A93F0)
    chk("旋转合成读 center(+0x488/+0x48c/+0x490) 与 offset(+0x494/+0x498/+0x49c)",
        ins(pe, 0x6F3420EC) == ("movss", "xmm2, dword ptr [edi + 0x498]")
        and ins(pe, 0x6F3420F4) == ("movss", "xmm5, dword ptr [edi + 0x494]")
        and ins(pe, 0x6F342111) == ("movss", "xmm1, dword ptr [edi + 0x49c]")
        and ins(pe, 0x6F34215C) == ("movss", "xmm2, dword ptr [edi + 0x488]")
        and ins(pe, 0x6F342168) == ("movss", "xmm0, dword ptr [edi + 0x490]")
        and ins(pe, 0x6F342178) == ("movss", "xmm1, dword ptr [edi + 0x48c]"))
    chk("dt 存档 [cam+0x5a0]=arg1（@0x6f3421cb）",
        ins(pe, 0x6F3421CB) == ("movss", "dword ptr [edi + 0x5a0], xmm0"))
    chk("噪声门（[cam+0x1e4]≠0 → FUN_6f8811e0(gen1=+0x1ec)＋FUN_6f8811e0(gen2=+0x284)）",
        ins(pe, 0x6F3422E1) == ("cmp", "dword ptr [edi + 0x1e4], 0")
        and ins(pe, 0x6F3422EE) == ("lea", "ecx, [edi + 0x1ec]")
        and call_at(pe, 0x6F3422F4) == 0x6F8811E0
        and ins(pe, 0x6F3422F9) == ("lea", "ecx, [edi + 0x284]")
        and call_at(pe, 0x6F3422FF) == 0x6F8811E0)
    chk("vertOnly 分支（[cam+0x1e8]≠0 → z += [cam+0x2dc]）",
        ins(pe, 0x6F342304) == ("cmp", "dword ptr [edi + 0x1e8], 0")
        and ins(pe, 0x6F342312) == ("addss", "xmm0, dword ptr [edi + 0x2dc]"))
    chk("水平噪声应用（θ=[cam+0x244]；0x6f77212e=_libm_sse2_cos_precise[IAT 0x6f94e3d8]／"
        "0x6f771fb6=_libm_sse2_sin_precise[IAT 0x6f94e3fc]；×[cam+0x2dc]；z 项取 min(sin,cos)）",
        ins(pe, 0x6F342321) == ("movss", "xmm0, dword ptr [edi + 0x244]")
        and call_at(pe, 0x6F34232C) == 0x6F77212E
        and call_at(pe, 0x6F34234E) == 0x6F771FB6
        and ins(pe, 0x6F342335) == ("mulss", "xmm0, dword ptr [edi + 0x2dc]"))
    chk("尾站 FUN_6f346130＋shake RNG FUN_6f0e3510(ecx=7)＋shake 常量带 [0x6f951eb4]＋ret4",
        call_at(pe, 0x6F342397) == 0x6F346130
        and ins(pe, 0x6F3424B4) == ("mov", "ecx, 7")
        and call_at(pe, 0x6F3424B9) == 0x6F0E3510
        and ins(pe, 0x6F3423B0) == ("movss", "xmm2, dword ptr [0x6f951eb4]")
        and ins(pe, 0x6F3425EB) == ("ret", "4"))

    # ---------- T8 噪声引擎 ----------
    emit("")
    emit("[T8] 噪声发生器引擎（FUN_6f8811e0/6f881140/6f880ee0/6f880cd0/6f1b85d0/6f1b8600/6f880720）")
    chk("常量：门限 [0x6f950d84]==0.0f、折半 [0x6f950d88]==0.5f、单位步 [0x6f950d8c]==1.0f、符号掩码 [0x6f95a590]==0x80000000",
        f32(pe, 0x6F950D84) == 0.0 and f32(pe, 0x6F950D88) == 0.5 and f32(pe, 0x6F950D8C) == 1.0
        and pe.u32(0x6F95A590) == 0x80000000)
    chk("FUN_6f8811e0 thunk（[gen+0x68]==0 且 [gen+0x64]>0 → 881140；否则 880ee0）",
        ins(pe, 0x6F8811E0) == ("cmp", "dword ptr [ecx + 0x68], 0")
        and ins(pe, 0x6F8811EB) == ("comiss", "xmm0, dword ptr [0x6f950d84]")
        and ins(pe, 0x6F8811F2) == ("ja", "0x6f881140")
        and ins(pe, 0x6F8811F8) == ("jmp", "0x6f880ee0"))
    chk("FUN_6f881140 活跃倒计时（[gen+0x64] −= 1.0f；≤0 钳 0；ret）",
        ins(pe, 0x6F881148) == ("subss", "xmm1, dword ptr [0x6f950d8c]")
        and ins(pe, 0x6F881161)[0] == "ret")
    chk("FUN_6f880ee0 走值步（值[+0x58]：系数 [+0x78]/[+0x7c]×[+0x6c]×0.5f＋[+0x70]；步长 [+0x80]；寿命 [+0x84]−=1.0f；到时 snap [+0x74]；触底清旗 [+0x68]）",
        ins(pe, 0x6F880EED) == ("test", "ah, 0x44")
        and ins(pe, 0x6F880F1E) == ("subss", "xmm3, dword ptr [0x6f950d8c]")
        and ins(pe, 0x6F880F3C) == ("mulss", "xmm1, dword ptr [0x6f950d88]")
        and ins(pe, 0x6F880F5B) == ("addss", "xmm1, dword ptr [esi + 0x70]")
        and ins(pe, 0x6F880F67) == ("mov", "eax, dword ptr [esi + 0x74]")
        and ins(pe, 0x6F880F6A) == ("mov", "dword ptr [esi + 0x58], eax")
        and ins(pe, 0x6F880F7C) == ("mov", "dword ptr [esi + 0x68], 0"))
    jt_state = [pe.u32(0x6F880E3C + 4 * i) for i in range(4)]
    jt_family = [pe.u32(0x6F880E4C + 4 * i) for i in range(6)]
    chk("FUN_6f880cd0 状态机（状态字节 [gen+0x94] 4 路跳表；族 [gen+0x48] 6 路跳表；抽取 FUN_6f1b85d0；对偶符号翻转 [0x6f95a590]）",
        all(0x6F880D00 <= x < 0x6F880E3C for x in jt_state)
        and all(0x6F880D00 <= x < 0x6F880EE0 for x in jt_family)
        and call_at(pe, 0x6F880D16) == 0x6F1B85D0 and call_at(pe, 0x6F880D9D) == 0x6F1B85D0
        and ins(pe, 0x6F880DCB) == ("xorps", "xmm0, xmmword ptr [0x6f95a590]"),
        "state=%s family=%s" % ([hex(x) for x in jt_state], [hex(x) for x in jt_family]))
    chk("FUN_6f1b85d0（min/max 域抽值 = FUN_6f1b8600(delta)+min）＋FUN_6f1b8600（(u32&0x7fffff|0x3f800000 − 1.0f)×delta）",
        call_at(pe, 0x6F1B85E8) == 0x6F1B8600
        and ins(pe, 0x6F1B860B) == ("and", "eax, 0x7fffff")
        and ins(pe, 0x6F1B8610) == ("or", "eax, 0x3f800000")
        and ins(pe, 0x6F1B861B) == ("fsub", "dword ptr [0x6f950d8c]"))
    chk("FUN_6f880720 init（种子 FUN_6f1ae7e0；arg→gen+0x08..+0x14/+0x38..+0x44 五 rng 域；[gen+0x48] 族；[gen+0x90]/[gen+0x94] 初态）",
        call_at(pe, 0x6F88072A) == 0x6F1AE7E0
        and ins(pe, 0x6F8807ED) == ("mov", "dword ptr [esi + 0x48], eax")
        and ins(pe, 0x6F88081D) == ("mov", "dword ptr [esi + 0x90], eax")
        and ins(pe, 0x6F880836) == ("mov", "byte ptr [esi + 0x94], 1"))
    chk("ctor 噪声 init 4 站（+0x1ec/+0x284/+0x324/+0x3bc）＋gen2 键 'war3' 立即数",
        all(call_at(pe, s) == 0x6F880720 for s in (0x6F340330, 0x6F3403A6, 0x6F340426, 0x6F34049C))
        and ins(pe, 0x6F34035C) == ("push", "0x77617233"))
    chk("Tick 位移读口＝gen+0x58（+0x244 = +0x1ec+0x58；+0x2dc = +0x284+0x58）",
        0x6F3421EC + 0x58 == 0x6F342244 and 0x6F342284 + 0x58 == 0x6F3422DC)
    chk("RNG 词表基址 0x6f964e48×4 车道＋种子乘子 0x22b63cbf（FUN_6f199400/FUN_6f1ae7e0）",
        imm32(pe, 0x6F19944F) == 0x6F964E48 and imm32(pe, 0x6F199462) == 0x6F964E48
        and imm32(pe, 0x6F199477) == 0x6F964E48 and imm32(pe, 0x6F199487) == 0x6F964E48
        and imm32(pe, 0x6F1AE7EA) == 0x22B63CBF)

    # ---------- T9 旋转矩阵 ----------
    emit("")
    emit("[T9] 旋转矩阵 FUN_6f1a93f0（轴角；flag==0 归一化轴，≠0 免归一）")
    chk("flag 门（cmp [ebp+0xc],0 → 免归一跳 0x6f1a9487）＋归一化 sqrt 0x6f771f7a＋单位长 1.0f 除 [0x6f950d8c]",
        ins(pe, 0x6F1A93F9) == ("cmp", "dword ptr [ebp + 0xc], 0")
        and ins(pe, 0x6F1A9411) == ("jne", "0x6f1a9487")
        and call_at(pe, 0x6F1A9446) == 0x6F771F7A
        and ins(pe, 0x6F1A944B) == ("movss", "xmm1, dword ptr [0x6f950d8c]"))

    # ---------- T10 读/写侧 ----------
    emit("")
    emit("[T10] 属性读/写侧（FUN_6f03adf0——ADR-0018 钳制面对合；FUN_6f10d790 活性值 getter）")
    chk("FUN_6f03adf0 链（6f037350 → FUN_6f10d790 → ×[+0x7c] → ＋[+0x78] → 钳 [+0x80]/[+0x84]；ret4）",
        call_at(pe, 0x6F03ADFD) == 0x6F037350 and call_at(pe, 0x6F03AE0A) == 0x6F10D790
        and ins(pe, 0x6F03AE10) == ("lea", "edx, [esi + 0x7c]")
        and ins(pe, 0x6F03AE1C) == ("lea", "edx, [esi + 0x78]")
        and ins(pe, 0x6F03AE2F) == ("lea", "ecx, [esi + 0x80]")
        and ins(pe, 0x6F03AE57) == ("ret", "4"))
    chk("FUN_6f10d790 封装（[0x6fbc5fb0]；push [attr+0x74]/&attr+0x70/attr/&out → FUN_6f108e10）",
        ins(pe, 0x6F10D793) == ("push", "dword ptr [ecx + 0x74]")
        and ins(pe, 0x6F10D796) == ("lea", "eax, [ecx + 0x70]")
        and ins(pe, 0x6F10D79E) == ("mov", "ecx, dword ptr [0x6fbc5fb0]")
        and call_at(pe, 0x6F10D7A4) == 0x6F108E10)

    emit("")
    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        out_path = os.path.join(ROOT, SUMMARY_REL)
        with open(out_path, "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        out_path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(out_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        ok = (disk == out_bytes) and (n_fail == 0)
        print("CHECK %s: %s (sha256=%s, PASS=%d FAIL=%d)" % (
            SUMMARY_REL, "OK" if ok else "MISMATCH", disk_sha, n_pass, n_fail))
        return 0 if ok else 1

    print(out_text)
    print("SHA256=%s" % out_sha)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
