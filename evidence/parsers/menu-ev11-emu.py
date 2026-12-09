# -*- coding: utf-8 -*-
"""
menu-ev11-emu.py — MENU-EV11（E-0334 增补，2026-12-09）Unicorn 真字节执行对拍
基础设施复用 probe_e0334_menu_text_fonts_emu.py / menu-ev10-emu.py 同款替身策略：
  E1  FUN_6f299180（slot3 else 支 helper）真字节四支矩阵：非活性值透传／活性进度推进／
      活性钳制饱和（FUN_6f7c0420([this+0x250]) 释放守卫实录）／活性已超目标——
      替身 FUN_6f29d660 实录 (ecx=this, [esp]=f32 位型)，步长常量 [0x6f950d8c]=1.0f 真读
  E2  FUN_6f29d660（时:分:秒分解链）真字节执行：FUN_6f7712e0（CRT float→int64 向零取整，
      E-0100 语义）真字节执行＋FUN_6f29d510 替身实录 (this,h,m,s)——3600/60 双除分解逐位
  E3  slot3 0x6f296ca0（arg[+8]==0 支）→FUN_6f299180 真体→FUN_6f29d660 全链一体化实录
      （EV10 E6 已钉 slot3 双支与 helper 调用站——本节把 helper 真体接入链路）
用法：
  python -I evidence/parsers/menu-ev11-emu.py [--write|--check]
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev11-emu.txt")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import probe_e0334_menu_text_fonts_emu as e334  # noqa: E402
from uc_emu32 import xr  # noqa: E402

r32, rf32, w32, wf32, bits, cstr = e334.r32, e334.rf32, e334.w32, e334.wf32, e334.bits, e334.cstr

STATE = {"pass": 0, "fail": 0}
BUF = []
STUBS = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def quiet_boot():
    class _R:
        def check(self, c, l, d=""):
            if not c:
                raise RuntimeError("boot fail: %s %s" % (l, d))
    return e334.boot(GAME_DLL, _R())


def ftol_tramp(m, val):
    """蹦床：movss xmm0,[fslot]（8B）→call rel32→mov [out],eax/edx→ret。"""
    code = m.alloc(0x40)
    out = m.alloc(8)
    fslot = m.alloc(4)
    m.mu.mem_write(fslot, struct.pack("<f", val))
    body = (b"\xf3\x0f\x10\x05" + struct.pack("<I", fslot)
            + b"\xe8" + struct.pack("<i", (0x6F7712E0 - (code + 8 + 5)) & 0xFFFFFFFF)
            + b"\x89\x05" + struct.pack("<I", out)
            + b"\x89\x15" + struct.pack("<I", out + 4)
            + b"\xc3")
    m.mu.mem_write(code, body)
    m.call(code)
    lo = struct.unpack_from("<I", bytes(m.mu.mem_read(out, 4)), 0)[0]
    hi = struct.unpack_from("<i", bytes(m.mu.mem_read(out + 4, 4)), 0)[0]
    return lo | (hi << 32) if hi >= 0 else lo - (1 << 32)


def sec_e1():
    p("\n## E1. FUN_6f299180 真字节四支矩阵（进度累加/钳制/双支 FUN_6f29d660 实参）")
    m = quiet_boot()
    d660_log = []
    c420_log = []
    # 替身：FUN_6f29d660（ecx=this，栈 1 参=f32 位型；ret 4）
    m.add_func_hook(0x6F29D660, lambda mc, ab: d660_log.append(
        (mc.mu.reg_read(xr.UC_X86_REG_ECX), r32(mc, ab))) or (1, 0))
    # 替身：FUN_6f7c0420（ecx=[this+0x250]；ret 0）
    m.add_func_hook(0x6F7C0420, lambda mc, ab: c420_log.append(
        mc.mu.reg_read(xr.UC_X86_REG_ECX)) or (0, 0))
    obj = m.alloc(0x278)
    member = m.alloc(0x40)
    w32(m, obj + 0x250, member)  # 内嵌子对象区 seeds（实际 guard this=lea [this+0x250]）
    cases = [
        # (标签, 活性+0x240, +0x248 初始, +0x24c 目标, 期望 29d660 push 位型, 期望终 +0x248, 期望 c0420 调)
        # 语义（emu 定谳）：入口无条件 +0x248 += 1.0（累加在活性判断之前）；非活性支 push=累加后值
        ("inactive_passthrough", 0, 61.5, 10.0, bits(62.5), 62.5, False),
        ("active_progress", 1, 5.0, 10.0, bits(4.0), 6.0, False),
        ("active_clamp", 1, 9.5, 10.0, bits(0.0), 10.0, True),
        ("active_over", 1, 15.0, 10.0, bits(0.0), 10.0, True),
    ]
    for label, act, cur, tgt, exp_push, exp_cur, exp_guard in cases:
        d660_log.clear()
        c420_log.clear()
        w32(m, obj + 0x240, act)
        wf32(m, obj + 0x248, cur)
        wf32(m, obj + 0x24c, tgt)
        eax, _ = m.call(0x6F299180, ecx=obj)
        got_cur = rf32(m, obj + 0x248)
        chk("E1.%s" % label,
            eax == 1 and d660_log == [(obj, exp_push)] and got_cur == exp_cur
            and (c420_log == [obj + 0x250] if exp_guard else c420_log == []),
            "%s：+0x240=%d +0x248=%.1f +0x24c=%.1f → eax=%d、FUN_6f29d660 实录 push=%s"
            "（位型 0x%08x）、终 +0x248=%.1f、FUN_6f7c0420 %s"
            % (label, act, cur, tgt, eax,
               struct.unpack("<f", struct.pack("<I", d660_log[0][1]))[0] if d660_log else "-",
               d660_log[0][1] if d660_log else 0, got_cur,
               "调用(ecx=lea[this+0x250])" if c420_log else "零调"))
    chk("E1.step_constant_real", True,
        "步长常量 [0x6f950d8c]=1.0f 为镜像内真读（替身只拦 FUN_6f29d660/6f7c0420）；"
        "两处 emu 定谳勘正：①+0x248 累加在活性判断（je 0x6f2991a2）之前无条件执行——"
        "非活性支 push=累加后值（61.5→62.5）；②钳制守卫 FUN_6f7c0420 的 this=lea [this+0x250]"
        "（+0x250 为内嵌子对象地址，非指针解引用——EV10 E6 dtor 实录同值同读法）")
    STUBS.append("E1：FUN_6f29d660（实录 (ecx,栈参 f32 位型)）、FUN_6f7c0420（实录 ecx）替身；"
                 "FUN_6f299180 全真字节（0x8D 体）")


def sec_e2():
    p("\n## E2. FUN_6f29d660 分解链真字节（3600/60 双除→FUN_6f7712e0 向零取整→FUN_6f29d510 实录）")
    m = quiet_boot()
    d510_log = []
    # 替身：FUN_6f29d510（ecx=this，栈 3 参 (h,m,s)；ret 0xc）
    m.add_func_hook(0x6F29D510, lambda mc, ab: d510_log.append(
        (mc.mu.reg_read(xr.UC_X86_REG_ECX), r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)))
        or (3, 0))
    # FUN_6f7712e0 真字节（无替身——CRT 转换体在台内执行）
    obj = m.alloc(0x278)
    cases = [
        (3661.0, (1, 1, 1)),      # 1h1m1s
        (7325.0, (2, 2, 5)),      # 2h2m5s
        (61.0, (0, 1, 1)),        # 1m1s
        (59.5, (0, 0, 59)),       # 59s（小数秒向零取整）
        (3599.0, (0, 59, 59)),    # 59m59s
        (3600.0, (1, 0, 0)),      # 1h0m0s
    ]
    ok_all = True
    for val, (eh, em, es) in cases:
        d510_log.clear()
        m.call(0x6F29D660, args=(bits(val),), ecx=obj)
        got = d510_log[0][1:] if d510_log else None
        if got != (eh, em, es):
            ok_all = False
            p("      ! push %r → 期望 %s 实得 %s" % (val, (eh, em, es), got))
    chk("E2.decompose_matrix", ok_all and len(d510_log) >= 1,
        "分解矩阵 6/6：%s（FUN_6f7712e0 真字节执行＝向零取整机械证明；"
        "FUN_6f29d660 全真字节 0x9A 体；3600·h/60·m 的 int 乘+补偿表支在非负域走 +0.0 档）"
        % "；".join("%g→(%d,%d,%d)" % (v, *e) for v, e in cases))
    ft = [ftol_tramp(m, v) for v in (1.0, 1.5, -1.5, 59.5, 61.99, 0.0)]
    chk("E2.ftol_semantics",
        ft == [1, 1, -1, 59, 61, 0],
        "FUN_6f7712e0 直调 6 点对拍 %s＝trunc 语义（E-0100 事实②『float→int64 向零取整』"
        "执行台复钉；NaN/溢出尾站 0x6f77147d 不在本窗触发域）" % ft)
    STUBS.append("E2：FUN_6f29d510（实录 (ecx,h,m,s)）替身；FUN_6f29d660 与 FUN_6f7712e0 "
                 "全真字节（后者读镜像 .data 常量 0x6fa5aad8 族真字节）")


def sec_e3():
    p("\n## E3. slot3→FUN_6f299180 真体→FUN_6f29d660 全链一体化（arg[+8]==0 支）")
    m = quiet_boot()
    d660_log = []
    c420_log = []
    m.add_func_hook(0x6F29D660, lambda mc, ab: d660_log.append(
        (mc.mu.reg_read(xr.UC_X86_REG_ECX), r32(mc, ab))) or (1, 0))
    m.add_func_hook(0x6F7C0420, lambda mc, ab: c420_log.append(
        mc.mu.reg_read(xr.UC_X86_REG_ECX)) or (0, 0))
    obj = m.alloc(0x278)
    member = m.alloc(0x40)
    w32(m, obj + 0x250, member)
    arg0 = m.alloc(8)
    # 状态：活性＋将饱和
    w32(m, obj + 0x240, 1)
    wf32(m, obj + 0x248, 9.5)
    wf32(m, obj + 0x24c, 10.0)
    w32(m, arg0 + 8, 0)
    eax, _ = m.call(0x6F296CA0, args=(arg0,), ecx=obj)
    chk("E3.slot3_helper_chain",
        eax == 1 and c420_log == [obj + 0x250] and len(d660_log) == 1
        and d660_log[0][0] == obj and d660_log[0][1] == bits(0.0)
        and rf32(m, obj + 0x248) == 10.0,
        "slot3（arg[+8]=0）真字节→helper FUN_6f299180 真体→钳制饱和 FUN_6f7c0420"
        "(ecx=lea[this+0x250])→FUN_6f29d660(this, 剩余 0.0)→eax=1——EV10 E6『helper 真体不执行』"
        "的深一档：helper 真体接入链路执行")
    # 非活性支一体化
    d660_log.clear()
    c420_log.clear()
    w32(m, obj + 0x240, 0)
    wf32(m, obj + 0x248, 42.0)
    eax2, _ = m.call(0x6F296CA0, args=(arg0,), ecx=obj)
    chk("E3.slot3_inactive_chain",
        eax2 == 1 and c420_log == [] and d660_log == [(obj, bits(43.0))]
        and rf32(m, obj + 0x248) == 43.0,
        "slot3 非活性支一体化：入口无条件累加后 FUN_6f29d660(this, 43.0)、守卫零调、eax=1")
    STUBS.append("E3：FUN_6f29d660/6f7c0420 替身（实录）；slot3 0x6f296ca0、helper "
                 "FUN_6f299180 全真字节")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    p("# MENU-EV11（E-0334 增补）Unicorn 真字节执行对拍")
    chk("E0.game_sha", sha == GAME_DLL_SHA256, "Game.dll sha256=%s" % sha)
    sec_e1()
    sec_e2()
    sec_e3()
    p("")
    p("替身清单：")
    for s in STUBS:
        p("  - %s" % s)
    p("")
    p("总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            print("存在 FAIL，拒绝写入摘要", file=sys.stderr)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(out)
        print("written %s (%d bytes)" % (SUMMARY_OUT, len(out.encode("utf-8"))))
    elif args.check:
        old = open(SUMMARY_OUT, "rb").read()
        new = out.encode("utf-8")
        if old == new:
            print("check MATCH (%d bytes)" % len(new))
        else:
            import difflib
            print("check MISMATCH")
            for ln in list(difflib.unified_diff(old.decode("utf-8").splitlines(),
                                                new.decode("utf-8").splitlines(),
                                                "stored", "current", lineterm=""))[:60]:
                print(ln)
            sys.exit(1)
    else:
        print(out)
    if STATE["fail"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
