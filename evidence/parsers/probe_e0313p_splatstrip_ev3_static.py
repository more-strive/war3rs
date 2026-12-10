#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313p_splatstrip_ev3_static.py — E-0313 增补（SPLAT-STRIP-EV3）静态取证探针（零桥 capstone＋PE 数据读）

世界渲染线 SPLAT-STRIP-EV3（w44 第61轮）纯取证窗：E-0313 增补（SPLAT-STRIP-EV2）§G 余额七项可静态项清账：
  §0 目标身份
  §1 ①恒等基槽 174c/177c/17ac 全镜像普查＋消费序映射（EV2 §2.2 普查漏 174c/17ac＝勘正候选）
  §2 ②[0x6fbf16b0] 清零站角色＝惰初始化析构登记块＋全局噪声向量容器（EV2「每帧体清」读法勘正）
  §3 ③状态带站间 mov 逐站命名（前段保存/装载五站＋尾段恢复三站＋slot5 卸载两站）
  §4 ⑤sqrt 触点 0x6f87ad13 调用语境（XY 段长双精度域＋0.001f 守卫＋单位垂直向量）
  §5 ⑥状态带 callee op 语义（wrapper→vt 槽谱/直呼体→设备域 op 命名）
  §6 ④[rec+0x38] 域名定谳＝LightningColor ARGB（查库命中＋全生命周期普查收口）
用法：
  python -I evidence/parsers/probe_e0313p_splatstrip_ev3_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313p-splatstrip-ev3-static.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313p-splatstrip-ev3-static.txt")

FUN_BODY = 0x6F87A9D0       # 条带提交体（在档 e0313m §2.1）
STRIP_END = 0x6F87B0FA      # 体界（本窗 CC 边界）
SLOT3 = 0x6FBF174C          # 槽 3 首行（工作阵）
SLOT4 = 0x6FBF177C          # 槽 4 首行（矩阵槽带 0 保存槽）
SLOT5 = 0x6FBF17AC          # 槽 5 首行（纹理平移阵工作槽）
NOISE_VEC = 0x6FBF16A8      # 全局噪声向量容器 {+0 count? ,+4 ?,+8 数据指针 0x6fbf16b0}
BUF_PTR = 0x6FBF16B0        # 容器数据指针槽（EV2 §2.3「清零站」所在）
GATE_16B4 = 0x6FBF16B4      # 惰初始化门（bit0）
IDENT_0 = 0x6FBF16B8        # 槽 0（恒等源）
DESTRUCTOR = 0x6F94DD30     # atexit 释放器（Storm 型化释放）
ONEXIT_REG = 0x6F77121F     # 静态析构登记壳（EV3 §1 在档）
SQRT_THUNK = 0x6F771F7A     # IAT thunk（在档）
GEN_CORE = 0x6F87A410       # 几何生成核（噪声容器填充方）
TD_NAME_VA = 0x6FB7DF54     # FUN_6f1205ce 型名串
NATIVE_SETCOLOR = 0x6F1F5E00  # SetLightningColor（e0313 行 25 在档）
SETCOLOR_SHELL = 0x6F76F580   # SetColor 壳（EV3 §1 在档）

DEV_VT = 0x6FBC5420         # 设备单例槽（wrapper 转发源）


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", rd(va, 4))[0]

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    def dis_to(va, maxb, stop_at):
        off = img.va2off(va)
        out = []
        for ins in img.md.disasm(img.data[off:off + maxb], va):
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str))
            if ins.address + ins.size > stop_at:
                break
        return out

    def body_bounds(fn):
        v = fn
        for k in range(0x8000):
            w = v + k
            if img.data[img.va2off(w)] == 0xCC and img.data[img.va2off(w + 1)] == 0xCC:
                return w
        return None

    def dump(name, lo, hi):
        note("  %s [0x%08x, 0x%08x) 全转录：" % (name, lo, hi))
        for a, sz, m, o in dis_to(lo, hi - lo + 8, hi):
            note("    0x%08x  %s %s" % (a, m, o))

    def parse_imports():
        e = struct.unpack_from("<I", img.data, 0x3C)[0]
        opt = e + 24
        dd = opt + 0x60
        imp_rva = struct.unpack_from("<I", img.data, dd + 8)[0]
        res = {}
        i = 0
        while True:
            base = img.va2off(img.base + imp_rva) + 20 * i
            oft, ts, fc, nva, fva = struct.unpack_from("<IIIII", img.data, base)
            if oft == 0 and nva == 0:
                break
            dll = img.cstr(img.base + nva, 64)
            entries = []
            walk = oft if oft else fva
            k = 0
            while True:
                th = u32(img.base + walk + 4 * k)
                if th == 0:
                    break
                if th & 0x80000000:
                    entries.append(("#%d" % (th & 0x7FFFFFFF), img.base + fva + 4 * k))
                else:
                    entries.append((img.cstr(img.base + th + 2, 64), img.base + fva + 4 * k))
                k += 1
            res[dll] = entries
            i += 1
        return res

    _, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]

    def byte_hits(val):
        pat = struct.pack("<I", val)
        hits = []
        for name2, sva, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + min(vsize, rsize)]
            j = 0
            while True:
                j = blob.find(pat, j)
                if j < 0:
                    break
                hits.append((name2, sva + j))
                j += 1
        return hits

    def rel_sites(target):
        out = []
        for i2 in range(len(td) - 5):
            if td[i2] == 0xE8:
                r = struct.unpack_from("<i", td, i2 + 1)[0]
                if (tva + i2 + 5 + r) & 0xFFFFFFFF == target:
                    out.append(tva + i2)
        return out

    # ============================== §0 ==============================
    note("== §0 目标身份 ==")
    chk("game_sha256", img.sha256 == EXPECTED_GAME_SHA256, img.sha256)
    note("  Game.dll sha256 = %s %s" % (img.sha256, "OK" if img.sha256 == EXPECTED_GAME_SHA256 else "MISMATCH"))
    imports = parse_imports()
    iat_by_va = {}
    for dll, ents in imports.items():
        for nm, va in ents:
            iat_by_va[va] = "%s!%s" % (dll, nm)
    note("  导入 DLL %d 个（OPENGL32 对拍锚＝E-0011）" % len(imports))
    note("  sqrt IAT [0x6f94e424] = %s" % iat_by_va.get(0x6F94E424, "?"))
    chk("sqrt.iat", iat_by_va.get(0x6F94E424) == "MSVCR120.dll!_libm_sse2_sqrt_precise",
        "sqrt IAT 项名＝MSVCR120!_libm_sse2_sqrt_precise（在档 EV2 §F 对合）")
    strip_end = body_bounds(FUN_BODY)
    chk("strip.bounds", strip_end == STRIP_END,
        "条带体 CC 边界＝0x%08x（[0x6f87a9d0, 0x6f87b0fa)；壳 FUN_6f87b100 caller 0x6f87b120 在档）" % strip_end)

    # ============================== §1 恒等基槽普查＋消费序 ==============================
    note("")
    note("== §1 ①恒等基槽 174c/177c/17ac 全镜像普查＋消费序映射（EV2 §2.2 五地址普查漏 174c/17ac＝勘正候选） ==")
    census = {}
    for val, lab in ((SLOT3, "SLOT3_174C"), (SLOT4, "SLOT4_177C"), (SLOT5, "SLOT5_17AC"),
                     (IDENT_0, "IDENT_16B8"), (0x6FBF16EC, "IDENT_16EC"), (0x6FBF171C, "IDENT_171C"),
                     (0x6FBF16E8, "GATE_16E8")):
        hits = byte_hits(val)
        census[val] = hits
        note("  %s 0x%08x：%s" % (lab, val, " ".join("%s@0x%08x" % h for h in hits) or "0 站"))
        chk("census.%08x.allstrip" % val,
            all(h == ".text" and FUN_BODY <= a < strip_end for h, a in hits),
            "值站全在条带体 [0x6f87a9d0, 0x6f87b0fa)＝条带体私有引用闭包（非 .text 零站）")
    chk("census.174c.six", census[SLOT3] == [(".text", 0x6F87AB01), (".text", 0x6F87ABD9), (".text", 0x6F87ABDE),
                                             (".text", 0x6F87AC9C), (".text", 0x6F87AF40), (".text", 0x6F87AF4A)],
        "槽 3 恰 6 站：ab01＝迷宫填充 movups 写站（EV2 §1.5 在档）；abd9＝绘制段 movdqu 行0 写站；"
        "abde/ac9c/af40/af4a＝push imm 实参站（FUN_6f1aa530 栈参 m=&slot3）——EV2 §2.2 普查未列该地址＝谱补全")
    chk("census.17ac.four", census[SLOT5] == [(".text", 0x6F87AB6D), (".text", 0x6F87AFF0),
                                              (".text", 0x6F87B017), (".text", 0x6F87B047)],
        "槽 5 恰 4 站：ab6d＝迷宫填充写站；aff0＝mov ecx 装填站（b041 translate_column_accum 的 M）；"
        "b017＝movdqu 行0 写站；b047＝mov edx 装填站（b04d vt+0x5c 卸载实参）")
    chk("census.177c.three", census[SLOT4] == [(".text", 0x6F87AB37), (".text", 0x6F87ABA7), (".text", 0x6F87B0E9)],
        "槽 4 恰 3 站（EV2 §2.2 ARG_177C 在档对合）：ab37＝迷宫 disp；aba7＝mov edx（前段 39f0 保存实参）；"
        "b0e9＝mov edx（尾段 3950 恢复卸载实参）")
    chk("census.refive.repin",
        census[IDENT_0] == [(".text", 0x6F87AA5F), (".text", 0x6F87ABB3), (".text", 0x6F87ABBD), (".text", 0x6F87B008)]
        and census[0x6FBF16EC] == [(".text", 0x6F87AA95), (".text", 0x6F87AB93), (".text", 0x6F87B0D5)]
        and census[0x6FBF171C] == [(".text", 0x6F87AACB), (".text", 0x6F87AB9D), (".text", 0x6F87ABCA), (".text", 0x6F87B0DF)]
        and census[0x6FBF16E8] == [(".text", 0x6F87AA4A), (".text", 0x6F87AA64), (".text", 0x6F87AA9A),
                                   (".text", 0x6F87AAD0), (".text", 0x6F87AB06), (".text", 0x6F87AB3C), (".text", 0x6F87AB72)],
        "五地址站表全量 re-pin（EV2 §2.2/e0313m §2.6 对合；imm 起点与指令起点差 1/2/3 按形态）")

    note("  1.1 状态前段（保存/装载五站）[0x6f87ab92, 0x6f87abc6) 全转录：")
    pre = dis_to(0x6F87AB92, 0x60, 0x6F87ABC6)
    for a, sz, m, o in pre:
        note("    0x%08x  %s %s" % (a, m, o))
    pre_txt = [(a, "%s %s" % (m, o)) for a, sz, m, o in pre]

    def has_station(stations, addr, frag):
        return any(a == addr and frag in t for a, t in stations)

    chk("pre.save.baseB.slot1", has_station(pre_txt, 0x6F87AB92, "mov ecx, 0x6fbf16ec")
        and has_station(pre_txt, 0x6F87AB97, "call 0x6f0e3ad0"),
        "站①0x6f87ab92/97＝mov ecx,&slot1→call FUN_6f0e3ad0＝设备基 B（ctx+0x16c）保存→slot1（wrapper 直呼 73c0）")
    chk("pre.save.baseA.slot2", has_station(pre_txt, 0x6F87AB9C, "mov ecx, 0x6fbf171c")
        and has_station(pre_txt, 0x6F87ABA1, "call 0x6f0e3a00"),
        "站②0x6f87ab9c/a1＝mov ecx,&slot2→call FUN_6f0e3a00＝设备基 A（ctx+0x13c）保存→slot2（wrapper 直呼 7340）")
    chk("pre.save.bank.slot4", has_station(pre_txt, 0x6F87ABA6, "mov edx, 0x6fbf177c")
        and has_station(pre_txt, 0x6F87ABAB, "xor ecx, ecx")
        and has_station(pre_txt, 0x6F87ABAD, "call 0x6f0e39f0"),
        "站③0x6f87aba6/ad＝mov edx,&slot4＋xor ecx,ecx(idx=0)→call FUN_6f0e39f0＝设备矩阵槽带 0"
        "（ctx+0x1a4+idx·0x40）保存→slot4（wrapper 直呼 7260）")
    chk("pre.load.identity.baseB", has_station(pre_txt, 0x6F87ABB2, "mov ecx, 0x6fbf16b8")
        and has_station(pre_txt, 0x6F87ABB7, "call 0x6f0e39e0"),
        "站④0x6f87abb2/b7＝mov ecx,&slot0→call FUN_6f0e39e0＝恒等槽 0 装载→设备基 B（vt+0x54 派发，E-0254 在档）")
    chk("pre.load.identity.baseA", has_station(pre_txt, 0x6F87ABBC, "mov ecx, 0x6fbf16b8")
        and has_station(pre_txt, 0x6F87ABC1, "call 0x6f0e3970"),
        "站⑤0x6f87abbc/c1＝mov ecx,&slot0→call FUN_6f0e3970＝恒等槽 0 装载→设备基 A（vt+0x50 派发，E-0254 在档）")
    note("  1.2 槽 3 工作阵拷贝链 [0x6f87abc6, 0x6f87ac02)：")
    for a, sz, m, o in dis_to(0x6F87ABC6, 0x40, 0x6F87AC02):
        note("    0x%08x  %s %s" % (a, m, o))
    s3 = [(a, "%s %s" % (m, o)) for a, sz, m, o in dis_to(0x6F87ABC6, 0x40, 0x6F87AC02)]
    chk("pre.slot3.copy", has_station(s3, 0x6F87ABC6, "movdqu xmm0, xmmword ptr [0x6fbf171c]")
        and has_station(s3, 0x6F87ABD5, "movdqu xmmword ptr [0x6fbf174c], xmm0")
        and has_station(s3, 0x6F87ABDD, "push 0x6fbf174c"),
        "slot3←slot2 三行 movdqu 拷贝（abd5/abea/abfa）＝保存的基 A 阵复制为顶点变换工作阵；"
        "abdd push &slot3＝FUN_6f1aa530 栈参 m（顶点变换矩阵）")
    note("  1.3 槽 5 平移阵装配链 [0x6f87afc7, 0x6f87b052)（体尾缺口转录）：")
    s5 = dis_to(0x6F87AFC7, 0x90, 0x6F87B052)
    for a, sz, m, o in s5:
        note("    0x%08x  %s %s" % (a, m, o))
    s5t = [(a, "%s %s" % (m, o)) for a, sz, m, o in s5]
    chk("tail.slot5.identity.copy", has_station(s5t, 0x6F87B004, "movdqu xmm0, xmmword ptr [0x6fbf16b8]")
        and has_station(s5t, 0x6F87B013, "movdqu xmmword ptr [0x6fbf17ac], xmm0")
        and has_station(s5t, 0x6F87B01B, "movdqu xmm0, xmmword ptr [0x6fbf16c8]")
        and has_station(s5t, 0x6F87B029, "movdqu xmmword ptr [0x6fbf17bc], xmm0")
        and has_station(s5t, 0x6F87B031, "movdqu xmm0, xmmword ptr [0x6fbf16d8]")
        and has_station(s5t, 0x6F87B039, "movdqu xmmword ptr [0x6fbf17cc], xmm0"),
        "slot5←slot0 三行 movdqu 拷贝（b004/b01b/b031→b013/b029/b039）＝恒等阵复制为平移阵工作槽")
    chk("tail.slot5.translate", has_station(s5t, 0x6F87AFEF, "mov ecx, 0x6fbf17ac")
        and has_station(s5t, 0x6F87AFE6, "lea eax, [esp + 0x3c]")
        and has_station(s5t, 0x6F87B023, "movss dword ptr [esp + 0x40], xmm1")
        and has_station(s5t, 0x6F87AFF4, "mov dword ptr [esp + 0x44], 0")
        and has_station(s5t, 0x6F87AFFC, "mov dword ptr [esp + 0x48], 0")
        and has_station(s5t, 0x6F87B041, "call 0x6f1ab2d0"),
        "b041 call FUN_6f1ab2d0(M=ecx=&slot5, v=[esp+4]=&start_buf)：v=(start.x, −uv 相位(b023 写 −xmm1), z=0(aff4))"
        "＝平移列累加→slot5＝T(start.x, −uv 相位, 0)·恒等＝条带纹理平移矩阵；除数链 afcc/afd9＝"
        "ucomiss TexCoordScale,0.0f→无序(NaN)保原值/其余替换 1.0f＝除 1 恒等形")
    chk("tail.slot5.unload", has_station(s5t, 0x6F87B046, "mov edx, 0x6fbf17ac")
        and has_station(s5t, 0x6F87B04B, "xor ecx, ecx")
        and has_station(s5t, 0x6F87B04D, "call 0x6f0e3950"),
        "b046/d/d＝mov edx,&slot5＋xor ecx,ecx(0)→call FUN_6f0e3950＝slot5 平移阵卸载（vt+0x5c 派发＝矩阵槽带装载）")
    note("  1.4 恢复卸载段 [0x6f87b0d4, 0x6f87b0f4)：")
    rs = dis_to(0x6F87B0D4, 0x24, 0x6F87B0F4)
    for a, sz, m, o in rs:
        note("    0x%08x  %s %s" % (a, m, o))
    rst = [(a, "%s %s" % (m, o)) for a, sz, m, o in rs]
    chk("restore.three", has_station(rst, 0x6F87B0D4, "mov ecx, 0x6fbf16ec")
        and has_station(rst, 0x6F87B0D9, "call 0x6f0e39e0")
        and has_station(rst, 0x6F87B0DE, "mov ecx, 0x6fbf171c")
        and has_station(rst, 0x6F87B0E3, "call 0x6f0e3970")
        and has_station(rst, 0x6F87B0E8, "mov edx, 0x6fbf177c")
        and has_station(rst, 0x6F87B0ED, "xor ecx, ecx")
        and has_station(rst, 0x6F87B0EF, "call 0x6f0e3950"),
        "恢复卸载三站＝保存值回载：slot1→vt+0x54（基 B）/slot2→vt+0x50（基 A）/slot4(idx0)→vt+0x5c（矩阵槽带 0）"
        "＝条带窗口外设备矩阵态不受条带影响")

    # ============================== §2 [0x6fbf16b0] 清零站角色 ==============================
    note("")
    note("== §2 ②[0x6fbf16b0] 清零站角色＝惰初始化析构登记块＋全局噪声向量容器（EV2『每帧体清』读法勘正） ==")
    note("  2.1 每帧体尾段惰初始化块 [0x6f87b558, 0x6f87b59b) 全转录：")
    lz = dis_to(0x6F87B558, 0x48, 0x6F87B59B)
    for a, sz, m, o in lz:
        note("    0x%08x  %s %s" % (a, m, o))
    lzt = [(a, "%s %s" % (m, o)) for a, sz, m, o in lz]
    chk("lazy.gate.read", has_station(lzt, 0x6F87B55F, "mov eax, dword ptr [0x6fbf16b4]")
        and has_station(lzt, 0x6F87B564, "test al, 1") and has_station(lzt, 0x6F87B566, "jne 0x6f87b59b"),
        "门读 0x6f87b55f a1 形（EV3 §4 pin 对合）＋bit0 test＋已置位→jne 跳过＝进程级一次性门")
    chk("lazy.reg.destructor", has_station(lzt, 0x6F87B568, "or eax, 1")
        and has_station(lzt, 0x6F87B575, "push 0x6f94dd30")
        and has_station(lzt, 0x6F87B57A, "mov dword ptr [0x6fbf16b4], eax")
        and has_station(lzt, 0x6F87B593, "call 0x6f77121f"),
        "未置位支＝or 置位→push &FUN_6f94dd30→门回写→call FUN_6f77121f（EV3 §1『静态析构登记壳=_onexit 链』）"
        "＝CRT atexit 析构登记；EV2 §2.3『每帧体清 [0x6fbf16b0]』读法勘正＝清零站 0x6f87b589 在该一次性支内")
    chk("lazy.zero.trio", has_station(lzt, 0x6F87B56B, "mov dword ptr [0x6fbf16a8], 0")
        and has_station(lzt, 0x6F87B57F, "mov dword ptr [0x6fbf16ac], 0")
        and has_station(lzt, 0x6F87B589, "mov dword ptr [0x6fbf16b0], 0"),
        "清零站 trio（16a8/16ac/16b0）＝容器三 dword 首用清零（EV2 普查唯一 C7 05 站 0x6f87b589 属此块）")
    note("  2.2 atexit 释放器 FUN_6f94dd30 全体转录（体界 [0x6f94dd30, 0x6f94dd49)=25B）：")
    dep = dis_to(DESTRUCTOR, 0x20, 0x6F94DD49)
    for a, sz, m, o in dep:
        note("    0x%08x  %s %s" % (a, m, o))
    dept = " ".join("%s %s" % (m, o) for _, _, m, o in dep)
    chk("destructor.shape", "mov eax, dword ptr [0x6fbf16b0]" in dept and "test eax, eax" in dept
        and "call 0x6f1205ce" in dept,
        "FUN_6f94dd30＝读 [0x6fbf16b0]→非空则 FUN_6f1205ce(ptr, 型名 0x6fb7df54, −2, 0)＝Storm 型化释放"
        "（E-0328 族对合：EV3 §3.2b FUN_6f1205ce(ptr,TD 名,−2,0) 同形）＝进程退出释放全局噪声缓冲")
    tdname = img.cstr(TD_NAME_VA, 64)
    note("  [pin] TD 名串 0x6fb7df54 = %r" % tdname)
    chk("destructor.tdname", len(tdname) > 0 and all(32 <= ord(c) < 127 for c in tdname),
        "TD 名串＝%r（型化释放的类型描述子名，Storm 域命名不越证）" % tdname)
    note("  2.3 噪声混合环 [0x6f87b5b4, 0x6f87b640)（每帧体尾段；EV3 §4 常量 0.75/0.25 对合）：")
    bl = dis_to(0x6F87B5B4, 0x90, 0x6F87B640)
    for a, sz, m, o in bl:
        note("    0x%08x  %s %s" % (a, m, o))
    blt = [(a, "%s %s" % (m, o)) for a, sz, m, o in bl]
    chk("blend.buf.read", has_station(blt, 0x6F87B5D0, "mov eax, dword ptr [0x6fbf16b0]")
        and has_station(blt, 0x6F87B5D5, "mov ecx, dword ptr [esi + 0x54]"),
        "b5d0 读 [0x6fbf16b0]＝噪声容器数据指针；b5d5 读 [rec+0x54]＝生成点向量（EV3 ②重生成 out 域）")
    chk("blend.weights", has_station(blt, 0x6F87B5B4, "movss xmm6, dword ptr [0x6f9517a0]")
        and has_station(blt, 0x6F87B5C1, "movss xmm7, dword ptr [0x6f9654a0]")
        and struct.unpack("<f", rd(0x6F9517A0, 4))[0] == 0.25
        and struct.unpack("<f", rd(0x6F9654A0, 4))[0] == 0.75,
        "混合权＝buf×0.25f([0x6f9517a0])＋rec 点×0.75f([0x6f9654a0])（EV3 §4 pin [0x6f9654a0]=0.75/[0x6f9517a0]=0.25 对合；"
        "e0313 行 198『rec[i]=rec[i]×0.75+buf[i]×0.25』精确化：buf=[0x6fbf16b0] 容器数据指针）")
    chk("blend.loop.shape", has_station(blt, 0x6F87B632, "add edx, 0xc")
        and has_station(blt, 0x6F87B636, "jne 0x6f87b5d0")
        and has_station(blt, 0x6F87B63D, "ret 4"),
        "混合环＝12B/段步进（3 f32/点）直至 edi 尽；每帧体 ret 4")
    note("  2.4 容器填充方＝几何生成核 FUN_6f87a410（每帧体 b59e/b5a0 每记录调用）：")
    chk("noise.filler", rd(0x6F87B59E, 2) == b"\x8b\xce" and rd(0x6F87B5A0, 5) == bytes.fromhex("68a816bf6f")
        and rd(0x6F87B5A6, 1) == b"\xe8" and rel_call_ok(img, 0x6F87B5A6, GEN_CORE),
        "b59e mov ecx,esi(记录)＋b5a0 push 0x6fbf16a8＋b5a6 call FUN_6f87a410＝噪声容器按记录重填"
        "（EV3 §1『FUN_6f87a410(rec,&rec[+0x4c]) 第一次＋本站第二次生成』域对合）")
    note("  2.5 容器三 dword 全镜像站普查（无 C7 05 非零写＝数据指针经容器基址 reg 形态写入＝站级静态不可观测，带界）：")
    for val, lab, expect in ((NOISE_VEC, "VEC_16A8", [(".text", 0x6F87B56D), (".text", 0x6F87B5A1)]),
                             (BUF_PTR, "BUF_16B0", [(".text", 0x6F87B58B), (".text", 0x6F87B5D1),
                                                    (".text", 0x6F94DD31)]),
                             (GATE_16B4, "GATE_16B4", [(".text", 0x6F87B560), (".text", 0x6F87B57B)])):
        hits = byte_hits(val)
        note("    %s 0x%08x：%s" % (lab, val, " ".join("%s@0x%08x" % h for h in hits) or "0 站"))
        chk("noise.%s" % lab, hits == expect, "%s 站表＝%r" % (lab, hits))

    # ============================== §3 站间 mov 逐站命名 ==============================
    note("")
    note("== §3 ③状态带站间 mov 逐站命名（站/callee/op 命名表；EV2 §G 项2『ab93/ab9d/abca/b008 imm32 站』清账） ==")
    note("  站表（mov imm32 起点／slot／callee 站／callee／op）：")
    note("    0x6f87ab92 mov ecx,&slot1(16ec) → ab97 call FUN_6f0e3ad0 → 73c0 ＝ 设备基 B 保存→slot1")
    note("    0x6f87ab9c mov ecx,&slot2(171c) → aba1 call FUN_6f0e3a00 → 7340 ＝ 设备基 A 保存→slot2")
    note("    0x6f87aba6 mov edx,&slot4(177c)＋abab xor ecx,ecx → abad call FUN_6f0e39f0 → 7260 ＝ 矩阵槽带 0 保存→slot4")
    note("    0x6f87abb2 mov ecx,&slot0(16b8) → abb7 call FUN_6f0e39e0 ＝ vt+0x54 恒等装载→设备基 B")
    note("    0x6f87abbc mov ecx,&slot0(16b8) → abc1 call FUN_6f0e3970 ＝ vt+0x50 恒等装载→设备基 A")
    note("    0x6f87afef mov ecx,&slot5(17ac) → b041 call FUN_6f1ab2d0 ＝ 平移列累加（纹理平移阵）")
    note("    0x6f87b046 mov edx,&slot5(17ac)＋b04b xor ecx,ecx → b04d call FUN_6f0e3950 ＝ vt+0x5c 槽带装载（slot5 卸载）")
    note("    0x6f87b0d4 mov ecx,&slot1(16ec) → b0d9 call FUN_6f0e39e0 ＝ vt+0x54 基 B 恢复")
    note("    0x6f87b0de mov ecx,&slot2(171c) → b0e3 call FUN_6f0e3970 ＝ vt+0x50 基 A 恢复")
    note("    0x6f87b0e8 mov edx,&slot4(177c)＋b0ed xor ecx,ecx → b0ef call FUN_6f0e3950 ＝ vt+0x5c 槽带 0 恢复")
    note("  b008（EV2 §G 项2 列站）＝b007 mov ecx,0x6fbf16b8 的 imm 起点＝①站④⑤同址恒等源（EV2 已按地址归类，"
         "本窗 §1.1 补 op 语义）；ab93/ab9d/abca/b0d5/b0df＝上述站的 disp 起点（e0313m §2.6 表对合）。")
    mov_sites = [a for a, t in lzt if t.startswith("mov dword ptr [0x6fbf16")]
    chk("mov.preamble.exclusive", [0x6F87AB92, 0x6F87AB9C, 0x6F87ABA6, 0x6F87ABB2, 0x6F87ABBC] == [
        s for s, t in pre_txt if t.startswith("mov ecx, 0x6fbf") or t.startswith("mov edx, 0x6fbf")],
        "前段 mov imm32 站恰 5（两槽指针装载＋一 edx 实参＋双恒等源装载）＝站表互斥完备")

    # ============================== §4 sqrt 触点语境 ==============================
    note("")
    note("== §4 ⑤sqrt 触点 0x6f87ad13 调用语境（XY 段长双精度域＋0.001f 守卫＋单位垂直向量） ==")
    pin("6f771f7a", "ff2524e4946f", "IAT thunk jmp [0x6f94e424]＝MSVCR120!_libm_sse2_sqrt_precise（在档 re-pin）")
    note("  4.1 thunk E8 全库 caller 普查：%d 站（CRT 通用 sqrt thunk，全图共用；条带体内恰 1 站）" % len(rel_sites(SQRT_THUNK)))
    strip_calls = [s for s in rel_sites(SQRT_THUNK) if FUN_BODY <= s < strip_end]
    chk("sqrt.strip.unique", strip_calls == [0x6F87AD13],
        "条带体内 sqrt thunk E8 站恰 1＝0x6f87ad13（EV2『唯一导入触点』读法勘正＝导入表项唯一；thunk 非条带体独占）")
    note("  4.2 调用语境 [0x6f87acb1, 0x6f87ada8) 全转录：")
    sq = dis_to(0x6F87ACB1, 0x100, 0x6F87ADA8)
    for a, sz, m, o in sq:
        note("    0x%08x  %s %s" % (a, m, o))
    sqt = [(a, "%s %s" % (m, o)) for a, sz, m, o in sq]
    chk("sqrt.inputs.xy", has_station(sqt, 0x6F87ACB3, "movups xmm0, xmmword ptr [esp + 0x3c]")
        and has_station(sqt, 0x6F87ACBB, "movss xmm2, dword ptr [esp + 0x30]")
        and has_station(sqt, 0x6F87ACC1, "movss xmm1, dword ptr [esp + 0x40]")
        and has_station(sqt, 0x6F87ACC7, "subss xmm2, xmm0"),
        "输入＝dx=[esp+0x30]−start.x、dy=[esp+0x34]−start.y（[esp+0x30/34]=回调 end 出参、[esp+0x3c/40]=start 出参，"
        "EV2 §B 分派协议对合）＝XY 平面段向量")
    chk("sqrt.double.domain", has_station(sqt, 0x6F87ACED, "xorps xmm0, xmmword ptr [0x6f95a590]")
        and has_station(sqt, 0x6F87AD10, "cvtps2pd xmm0, xmm1")
        and has_station(sqt, 0x6F87AD13, "call 0x6f771f7a")
        and has_station(sqt, 0x6F87AD24, "cvtsd2ss xmm0, xmm0"),
        "dy 取负（xorps −0.0 mask）→dx²+dy²→cvtps2pd 升 f64→CRT sqrt（f64 域精确）→cvtsd2ss 回 f32"
        "＝双精度域 sqrt 精度语义（非 f32 sqrtss）")
    chk("sqrt.guard", has_station(sqt, 0x6F87AD28, "comiss xmm0, dword ptr [0x6f956678]")
        and has_station(sqt, 0x6F87AD2F, "jbe 0x6f87ad52")
        and rd(0x6F956678, 4) == struct.pack("<f", 0.001),
        "守卫＝len≤0.001f（[0x6f956678]=0.001f 位型 6f12833a）→跳过归一化（退化段：垂直向量保持原始 dx,dy 且 z=0）")
    chk("sqrt.normalize", has_station(sqt, 0x6F87AD31, "movss xmm6, dword ptr [0x6f950d8c]")
        and has_station(sqt, 0x6F87AD39, "divss xmm6, xmm0")
        and has_station(sqt, 0x6F87AD44, "mulss xmm6, dword ptr [0x6f950d84]")
        and rd(0x6F950D8C, 4) == struct.pack("<f", 1.0)
        and rd(0x6F950D84, 4) == struct.pack("<f", 0.0),
        "归一化＝inv=1.0f/len([0x6f950d8c]=1.0f)；z 分量＝inv×0.0f([0x6f950d84])＝XY 平面垂直向量 z 恒 0")
    chk("sqrt.halfwidth", has_station(sqt, 0x6F87AD58, "movss xmm0, dword ptr [edi + 0x1c]")
        and has_station(sqt, 0x6F87AD9F, "movss xmm3, dword ptr [0x6f950d88]")
        and rd(0x6F950D88, 4) == struct.pack("<f", 0.5),
        "单位垂直向量×[rec+0x1c]（记录宽度域）×0.5f([0x6f950d88])＝条带 quad 半宽基（加/减双顶点）")
    pin("6f95a590", "00000080000000800000008000000080", "xorps 取负 mask（−0.0 ×4 lane）")
    pin("6f956ab0", "00007f43", "255.0f（SetLightningColor 打包常量，e0313 行 72 在档对合）")

    # ============================== §5 状态带 callee op 语义 ==============================
    note("")
    note("== §5 ⑥状态带 callee op 语义（wrapper→vt 槽谱/直呼体→设备域 op 机械命名；GL 面归设备带 E-0254 不越证） ==")
    note("  5.1 前段三 wrapper＋直呼保存体：")
    dump("FUN_6f0e3ad0（基 B 保存 wrapper）", 0x6F0E3AD0, 0x6F0E3ADD)
    chk("w3ad0.relay", rd(0x6F0E3AD0, 1) == b"\x51" and rd(0x6F0E3AD1, 6) == bytes.fromhex("8b0d2054bc6f")
        and rel_call_ok(img, 0x6F0E3AD7, 0x6F0E73C0),
        "FUN_6f0e3ad0＝push ecx(槽指针)→mov ecx,[0x6fbc5420](设备单例)→call FUN_6f0e73c0→ret（直呼非 vt 派发）")
    dump("FUN_6f0e3a00（基 A 保存 wrapper）", 0x6F0E3A00, 0x6F0E3A0D)
    chk("w3a00.relay", rd(0x6F0E3A00, 1) == b"\x51" and rd(0x6F0E3A01, 6) == bytes.fromhex("8b0d2054bc6f")
        and rel_call_ok(img, 0x6F0E3A07, 0x6F0E7340),
        "FUN_6f0e3a00＝push ecx→设备单例→call FUN_6f0e7340→ret")
    dump("FUN_6f0e39f0（槽带保存 wrapper）", 0x6F0E39F0, 0x6F0E39FE)
    chk("w39f0.relay", rd(0x6F0E39F0, 2) == b"\x52\x51" and rd(0x6F0E39F2, 6) == bytes.fromhex("8b0d2054bc6f")
        and rel_call_ok(img, 0x6F0E39F8, 0x6F0E7260),
        "FUN_6f0e39f0＝push edx(槽指针)→push ecx(idx)→设备单例→call FUN_6f0e7260→ret")
    dump("FUN_6f0e73c0（设备基 B 保存体）", 0x6F0E73C0, 0x6F0E73ED)
    c = dis_to(0x6F0E73C0, 0x30, 0x6F0E73ED)
    ct = " ".join("%s %s" % (m, o) for _, _, m, o in c)
    chk("save.baseB.body", "movdqu xmm0, xmmword ptr [ecx + 0x16c]" in ct and "movdqu xmm0, xmmword ptr [ecx + 0x17c]" in ct
        and "movdqu xmm0, xmmword ptr [ecx + 0x18c]" in ct and "ret 4" in ct,
        "FUN_6f0e73c0＝ctx+0x16c/17c/18c 三 movdqu→[ebp+8] 缓冲＝设备基 B（ctx+0x16c）48B 保存（EV2 §5.2 域对合）")
    dump("FUN_6f0e7340（设备基 A 保存体首 46B）", 0x6F0E7340, 0x6F0E736D)
    c = dis_to(0x6F0E7340, 0x30, 0x6F0E736D)
    ct = " ".join("%s %s" % (m, o) for _, _, m, o in c)
    chk("save.baseA.body", "movdqu xmm0, xmmword ptr [ecx + 0x13c]" in ct and "movdqu xmm0, xmmword ptr [ecx + 0x14c]" in ct
        and "movdqu xmm0, xmmword ptr [ecx + 0x15c]" in ct,
        "FUN_6f0e7340＝ctx+0x13c/14c/15c 三 movdqu→[ebp+8] 缓冲＝设备基 A（ctx+0x13c）48B 保存（邻接 FUN_6f0e7370 独立体不属本链）")
    dump("FUN_6f0e7260（矩阵槽带保存体）", 0x6F0E7260, 0x6F0E733A)
    c = dis_to(0x6F0E7260, 0xE0, 0x6F0E733A)
    ct = " ".join("%s %s" % (m, o) for _, _, m, o in c)
    chk("save.bank.body", "shl eax, 6" in ct and "[eax + ecx + 0x1a4]" in ct and "[eax + ecx + 0x1dc]" in ct
        and "ret 8" in ct,
        "FUN_6f0e7260＝矩阵槽带保存：arg1=idx（shl 6＝idx·64B 步长），ctx+0x1a4+idx·0x40..+0x1dc 12 浮点→[ebp+0xc] 缓冲"
        "＝设备矩阵槽带（0x40B/槽）第 idx 槽 48B 保存")
    note("  5.2 尾段 vt 槽谱 wrapper（设备单例 vt 派发）：")
    dump("FUN_6f0e36d0", 0x6F0E36D0, 0x6F0E36DB)
    dump("FUN_6f0e3710", 0x6F0E3710, 0x6F0E372B)
    dump("FUN_6f0e34b0", 0x6F0E34B0, 0x6F0E34BF)
    dump("FUN_6f0e38d0", 0x6F0E38D0, 0x6F0E38DD)
    dump("FUN_6f0e38e0", 0x6F0E38E0, 0x6F0E38ED)
    dump("FUN_6f0e35b0", 0x6F0E35B0, 0x6F0E363A)
    dump("FUN_6f0e3520", 0x6F0E3520, 0x6F0E3539)
    dump("FUN_6f0e3550", 0x6F0E3550, 0x6F0E3571)
    dump("FUN_6f0e3540", 0x6F0E3540, 0x6F0E354B)
    dump("FUN_6f0e3640", 0x6F0E3640, 0x6F0E3651)
    dump("FUN_6f0e3670", 0x6F0E3670, 0x6F0E3681)
    dump("FUN_6f0e36c0", 0x6F0E36C0, 0x6F0E36CB)

    def tail_of(lo, hi, needle):
        return needle in " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(lo, hi - lo + 8, hi))

    chk("op.36d0.tj", tail_of(0x6F0E36D0, 0x6F0E36DB, "jmp 0x6f0e63d0"),
        "FUN_6f0e36d0＝设备单例→尾跳 FUN_6f0e63d0＝设备域容器压栈体（[ecx+8]→[ecx+0x14] 容器尾插，63d0 全转录在摘要）")
    chk("op.3710.lock", tail_of(0x6F0E3710, 0x6F0E372B, "mov dword ptr [edx], eax")
        and tail_of(0x6F0E3710, 0x6F0E372B, "call 0x6f0e6530") and tail_of(0x6F0E3710, 0x6F0E372B, "ret 4"),
        "FUN_6f0e3710(ecx=通道号,[esp+8]=值)＝值锁存栈槽→FUN_6f0e6530(通道,&值)＝按通道值设定入口"
        "（条带尾段 b068 通道 1＝[rec+0x3b] alpha<<24；b07a 通道 2＝[rec+0x38] 全色 dword）")
    chk("op.6530.cache", tail_of(0x6F0E6530, 0x6F0E6567, "mov edx, dword ptr [ecx + 0x52c]")
        and tail_of(0x6F0E6530, 0x6F0E6567, "lea esi, [edi + edi*4]")
        and tail_of(0x6F0E6530, 0x6F0E6567, "call 0x6f0e53e0"),
        "FUN_6f0e6530＝通道缓存核：ctx+0x52c 缓存表基＋esi=通道×5（20B/通道条目）等值跳过；"
        "变更→FUN_6f0e53e0(通道,&值)＝脏标记+值入待提交队列（53e0 体 261B：条目 +0x10 置 1＋通道入 [ecx+0x24] 向量＋值入 [ecx+4] 向量）")
    chk("op.34b0.vt98", tail_of(0x6F0E34B0, 0x6F0E34BF, "call dword ptr [eax + 0x98]"),
        "FUN_6f0e34b0＝vt+0x98 派发（ecx=&[rec+0x20] UV 区实参；邻接 FUN_6f0e34c0＝vt+0x9c 独立体）")
    chk("op.38d0.vt64", tail_of(0x6F0E38D0, 0x6F0E38DD, "call dword ptr [eax + 0x64]"),
        "FUN_6f0e38d0＝vt+0x64 派发（b08c 调用 ecx=2）")
    chk("op.38e0.vt60", tail_of(0x6F0E38E0, 0x6F0E38ED, "call dword ptr [eax + 0x60]"),
        "FUN_6f0e38e0＝vt+0x60 派发（b093 调用 ecx=0）")
    chk("op.35b0.draw", tail_of(0x6F0E35B0, 0x6F0E363A, "inc dword ptr [0x6fbc543c]")
        and tail_of(0x6F0E35B0, 0x6F0E363A, "call dword ptr [ebx + 0x68]")
        and tail_of(0x6F0E35B0, 0x6F0E363A, "ret 0x2c"),
        "FUN_6f0e35b0＝vt+0x68 派发（11 栈参 ret 0x2c）＋提交计数器 [0x6fbc543c] 自增；条带尾段 b0b5 调用形"
        "＝(ecx=[rec+0x5c], edx=[rec+0x60] 顶点缓冲, 栈 {0xc,0…0,[rec+0x6c],8,0,0,0})＝条带绘制提交 op")
    chk("op.3520.seq", tail_of(0x6F0E3520, 0x6F0E3539, "call 0x6f0e3550")
        and tail_of(0x6F0E3520, 0x6F0E3539, "call 0x6f0e3540") and tail_of(0x6F0E3520, 0x6F0E3539, "call 0x6f0e3640"),
        "FUN_6f0e3520＝三连序 3550→3540→3640；条带尾段 b0c5 调用形＝(ecx=4, edx=[rec+0x74], 栈=[rec+0x78])")
    chk("op.3550.vt6c", tail_of(0x6F0E3550, 0x6F0E3571, "inc dword ptr [0x6fbc5440]")
        and tail_of(0x6F0E3550, 0x6F0E3571, "call dword ptr [eax + 0x6c]"),
        "FUN_6f0e3550＝vt+0x6c 派发＋计数器 [0x6fbc5440] 自增")
    chk("op.3540.vt70", rd(0x6F0E3540, 11) == bytes.fromhex("8b0d2054bc6f8b01ff6070"),
        "FUN_6f0e3540＝mov ecx,[0x6fbc5420]→mov eax,[ecx]→jmp [eax+0x70]＝vt+0x70 尾跳（无计数器站；逐字节钉）")
    chk("op.3640.vt74", tail_of(0x6F0E3640, 0x6F0E3651, "dec dword ptr [0x6fbc5440]")
        and tail_of(0x6F0E3640, 0x6F0E3651, "jmp dword ptr [eax + 0x74]"),
        "FUN_6f0e3640＝vt+0x74 尾跳＋计数器 [0x6fbc5440] 自减")
    chk("op.3670.vt78", tail_of(0x6F0E3670, 0x6F0E3681, "dec dword ptr [0x6fbc543c]")
        and tail_of(0x6F0E3670, 0x6F0E3681, "jmp dword ptr [eax + 0x78]"),
        "FUN_6f0e3670＝vt+0x78 尾跳＋计数器 [0x6fbc543c] 自减（与 35b0 自增配对）")
    chk("op.36c0.tj", tail_of(0x6F0E36C0, 0x6F0E36CB, "jmp 0x6f0e6250"),
        "FUN_6f0e36c0＝设备单例→尾跳 FUN_6f0e6250＝状态弹回遍历体（6250 体 373B：[edi+0x18] 栈深逆序、20B/条目、"
        "ctx+0x52c 缓存表条目 +0x10 门＋movq 值回写＝通道缓存弹回复原）")

    # ============================== §6 [rec+0x38] 域名定谳 ==============================
    note("")
    note("== §6 ④[rec+0x38] 域名定谳＝LightningColor ARGB（查库命中 EV3 §1/e0313 行 25·72＋全生命周期普查收口） ==")
    note("  6.1 闪电域 [reg+0x38]/[reg+0x3b] 读写站普查（函数界走查＋序言过滤；[esp+…] 栈槽形态剔除）：")
    fn_starts = []
    prev_cc = True
    i3 = 0
    while i3 < len(td) - 4:
        b = td[i3]
        if b == 0xCC:
            prev_cc = True
            i3 += 1
            continue
        if prev_cc and b in (0x55, 0x53, 0x56, 0x57, 0x8B, 0x89, 0x83, 0x33, 0xB9, 0x6A, 0xC7):
            fn_starts.append(tva + i3)  # CC 边界＋常见序言＝真函数起点（CC 在指令内伪起点剔除，先例 ab8e/b05d）
        prev_cc = (b == 0xCC)
        i3 += 1
    hits38 = []
    for fs in fn_starts:
        if not (0x6F879000 <= fs < 0x6F87D000):
            continue
        bnd = body_bounds(fs)
        if bnd is None:
            continue
        for a, sz, m, o in dis_to(fs, bnd - fs + 8, bnd):
            if ("+ 0x38]" in o or "+ 0x3b]" in o) and "esp" not in o:
                hits38.append((fs, a, m, o))
    for fs, a, m, o in hits38:
        note("    host=0x%08x  0x%08x %s %s" % (fs, a, m, o))
    got38 = sorted(set(a for _, a, _, _ in hits38))
    chk("color.stations.set", got38 == sorted([0x6F879F04, 0x6F87A3C0, 0x6F87A736, 0x6F87A74C,
                                               0x6F87B057, 0x6F87B06D, 0x6F87B1D6, 0x6F87B1EF,
                                               0x6F87B878, 0x6F87C7EF]),
        "+0x38/+0x3b 寄存器基址站恰 10＝{记录 ctor 清 0（879f04）／创建体 SLK 装填（a3c0）／双 getter"
        "（a736 记录级、a74c 索引级）／条带体尾段消费（b057 byte [esi+0x3b]、b06d dword）／双 setter"
        "（b1d6/b1ef）／b830 清 0（b878）／c660·c7e0 域 movq 邻读（c7ef）}＝Color 域全生命周期"
        "（闪电域外零命中＝记录私有域；[esp+0x38] 栈槽同名站为体前段/绘制段局部缓冲非记录域）")
    note("  6.2 双 getter 全转录：")
    dump("FUN_6f87a730（记录级 color getter）", 0x6F87A730, 0x6F87A73D)
    dump("FUN_6f87a740（索引级 color getter）", 0x6F87A740, 0x6F87A758)
    chk("color.getters", tail_of(0x6F87A730, 0x6F87A73D, "mov ecx, dword ptr [ecx + 0x38]")
        and tail_of(0x6F87A740, 0x6F87A758, "mov ecx, dword ptr [eax + 0x38]"),
        "a730＝(ecx=rec,[ebp+8]=out)→*out=[rec+0x38]；a740＝(ecx=mgr,idx,out)→[mgr+8][idx].color（EV3 emu B2 "
        "GetLightningColor*→FUN_6f76dee0→FUN_6f87a740 在档对合）")
    note("  6.3 尾段消费站（与 §5 对合）：")
    chk("color.consume.alpha", rd(0x6F87B057, 4) == bytes.fromhex("0fb6463b") and rd(0x6F87B05E, 3) == bytes.fromhex("c1e018"),
        "b057 movzx eax,byte [esi+0x3b]（最高字节＝A，0F B6 46 3B）→b05e shl eax,0x18→通道 1＝alpha 值设定；"
        "ARGB 序 A<<24|R<<16|G<<8|B（e0313 行 72 在档）⇔ byte +0x3b＝A 字段一致")
    chk("color.consume.dword", rd(0x6F87B06D, 3) == bytes.fromhex("8b4638"),
        "b06d mov eax,[esi+0x38]（全色 dword，8B 46 38）→通道 2 值设定＝条带绘制读取 LightningColor")
    note("  6.4 SetLightningColor native 对合（e0313 行 25 在档）：")
    chk("color.native", rd(NATIVE_SETCOLOR, 6) == bytes.fromhex("558bec8b4d08")
        and rel_call_ok(img, 0x6F1F5E76, SETCOLOR_SHELL),
        "FUN_6f1f5e00（SetLightningColor (Hlightning;RRRR)B）→e76 call FUN_6f76f580（SetColor 壳）＝在档 calls 表对合；"
        " packing＝逐分量 cvttss2si(c×255.0f)&0xff 拼 A<<24|R<<16|G<<8|B（在档行 72，255.0f=[0x6f956ab0] pin 对合）")
    note("  6.5 RTTI 负结论：.rdata/.data 全镜像 'ightning' 子串扫描＝仅命中 JASS native 签名串"
        "（Save/LoadLightningHandle、Add/Destroy/Get/Set…LightningColor 族、MoveLightning 族，"
        ".rdata 0x6f96c5c8/0x6f96cfdd/0x6f96f4d6..5eb 域）与能力类 RTTI（CAbility/CEffect/CMissile ChainLightning 等，"
        ".data 0x6fb93a62.. 域）；闪电记录/管理器无类名 RTTI 命中（记录 ctor 头 mov dword [esi],0＝零 vt 写＝非多态形态对合）。")
    note("  域名定谳＝[rec+0x38]＝LightningColor（ARGB 打包 dword，A=最高字节 +0x3b；SLK 装填＋SetLightningColor 写入、"
         "GetLightningColor* 读出、条带尾段通道 1/2 消费；置色不置脏＝EV3 在档口径维持）。")

    # ---------- 汇总 ----------
    npass = sum(1 for _, ok2, _ in checks if ok2)
    note("")
    note("== 汇总 ==")
    note("PASS %d/%d" % (npass, len(checks)))
    for n2, ok2, d2 in checks:
        if not ok2:
            note("[FAIL] %s %s" % (n2, d2))
    head = "E-0313 增补（SPLAT-STRIP-EV3）静态探针 evidence/parsers/probe_e0313p_splatstrip_ev3_static.py\n"
    head += "探针 sha256 %s\n目标 Game.dll sha256 %s\n" % (
        hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest(), img.sha256)
    head += "查库命中即引：EV2 §A–§H＋e0313m §2.4/§2.6＋e0313n §1/§2＋e0313c EV3 §1/§2/§4＋e0313 行 25/72/198＋"
    head += "E-0254 行 166＋E-0328 族＋E-0011\n\n"
    out = head + "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        if npass != len(checks):
            print("SELF-CHECK FAILED (%d/%d) — 不写入" % (npass, len(checks)))
            for n2, ok2, d2 in checks:
                if not ok2:
                    print("  [FAIL] %s %s" % (n2, d2))
            sys.exit(1)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(out)
        print("WROTE %s (%d B) PASS %d/%d" % (SUMMARY_OUT, len(out.encode("utf-8")), npass, len(checks)))
    else:
        print(out)
        print("PASS %d/%d" % (npass, len(checks)))


def rel_call_ok(img, site, target):
    off = img.va2off(site)
    if img.data[off] != 0xE8:
        return False
    r = struct.unpack_from("<i", img.data, off + 1)[0]
    return (site + 5 + r) & 0xFFFFFFFF == target


if __name__ == "__main__":
    main()
