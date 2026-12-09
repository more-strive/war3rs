# -*- coding: utf-8 -*-
"""E-0279c 执行台④（AUDIO-EV3）：CSoundManager 3D 提供者回退环与 FELLBACK 旗（DAT_6fbe5944 bit0）——
真 FUN_6f32b0c0（提供者初始化＋回退环）、真枚举回调 FUN_6f3394c0、真重建体 FUN_6f339df0、真拆除体 FUN_6f33d380。

向量：
  P 组 FUN_6f32b0c0：首选成功／降档成功（置旗＋有效索引回写＋偏好 0x17 回写）／全败／未枚举槽跳过不置旗／
    索引越界早退／开提供者旗实参取记录 +0x10 bit1；
  C 组 FUN_6f3394c0：按匹配名把枚举句柄写入记录 +8；
  R 组 FUN_6f339df0：Miles 初始化失败→返 0 旗不动；成功→清旗→提供者环→能力位 |=1/|=2；实参 (param_1, param_2) 的
    索引覆写与钳位；SoundInfo 重装载门；
  T 组 FUN_6f33d380(1)：入口即清旗、能力位字零写（仅跑到清零站后即转收尾——后段与旗无关）。
桩面（被替体真实 ret n 见括注）：FUN_6f144840(ret 4)/6f023e00(裸)/6f025a70(ret 8)/6f145610(ret 8)/6f3192c0(ret 4)/
6f154d30(裸)/6f1ae7e0(ret 4)/6f1459e0(裸)/6f023ed0(ret 8)/6f145350(裸)/6f144b50(ret 0x10)/6f0e37b0(裸)/6f32fb20(裸)/
6f179ce0(ret 0x14)/6f057d50(ret 4)/6f339d90(裸)/6f057a80(本路径裸 ret)/6f02a380(ret 4)/6f32b410(ret 4)；
Storm!#506 串比对替身（精确相等＝0；真实比较规则未取）。真体：FUN_6f32b0c0/6f3394c0/6f339df0/6f33d380/6f145160/6f145820。
预期值＝体级逐句转录的手推语义（见 e0279.md 增补节），不取自本台输出。
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import e0279c_bench_common as C  # noqa: E402
from uc_emu32 import xr  # noqa: E402

FELLBACK, CAPS, IDX = 0x6FBE5944, 0x6FBE5D74, 0x6FB694AC
PROV_INIT, ENUM_CB, OPEN_PROVIDER = 0x6F32B0C0, 0x6F3394C0, 0x6F145610
REBUILD, TEARDOWN = 0x6F339DF0, 0x6F33D380
TABLE, TABLE_STRIDE = 0x6FB694B0, 0x14
DIST_FACTOR = 0x6FB66F28
PREFS = 0x2000A000
ARG_OPEN = 0x3CD013A9  # FUN_6f32b0c0 传给 FUN_6f145610 的首栈参（浮点位型，AIL_set_3D_distance_factor 实参）
TEARDOWN_AFTER_CLEAR, TEARDOWN_RET = 0x6F33D398, 0x6F33D81C


def machine(handles, fail=(), idx=0, fell=0, caps=0, pref_idx=0, miles_ok=1):
    m = C.make_machine()
    for i, h in handles.items():
        m.w32(TABLE + TABLE_STRIDE * i + 8, h)
    m.w32(IDX, idx)
    m.w32(FELLBACK, fell)
    m.w32(CAPS, caps)
    st = {"opens": [], "prefs": [], "soundinfo": [], "miles": [], "pref_idx": pref_idx, "miles_ok": miles_ok}

    def open_provider(mm, ab):
        ecx = mm.mu.reg_read(C.ECXr)
        st["opens"].append((ecx, mm.r32(ab), mm.r32(ab + 4)))
        return 2, (0 if ecx in fail else 1)

    def prefs_write(mm, ab):
        st["prefs"].append((mm.mu.reg_read(C.ECXr), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 0

    def pref_read(mm, ab):
        mm.w32(mm.r32(ab + 4), st["pref_idx"] if mm.r32(ab) == 0x17 else 0)
        return 2, 0

    def miles(mm, ab):
        st["miles"].append(mm.r32(ab, 4))
        return 4, st["miles_ok"]

    def soundinfo(mm, ab):
        st["soundinfo"].append(1)
        return 0, 0

    m.add_func_hook(0x6F144840, lambda mm, ab: (1, 0))                   # 枚举环（表已预填）
    m.add_func_hook(0x6F023E00, lambda mm, ab: (0, PREFS))               # 偏好对象取值
    m.add_func_hook(0x6F025A70, prefs_write)                             # 偏好写（键 0x17＝提供者索引）
    m.add_func_hook(0x6F023ED0, pref_read)                               # 偏好读
    m.add_func_hook(OPEN_PROVIDER, open_provider)
    m.add_func_hook(0x6F3192C0, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F154D30, lambda mm, ab: (0, 0x40000000))
    m.add_func_hook(0x6F1AE7E0, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F1459E0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F145350, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F144B50, miles)                                   # Miles 初始化
    m.add_func_hook(0x6F0E37B0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F32FB20, soundinfo)                               # SoundInfo 七表重装载
    m.add_func_hook(0x6F179CE0, lambda mm, ab: (5, 0))
    m.add_func_hook(0x6F057D50, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F339D90, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F057A80, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F02A380, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F32B410, lambda mm, ab: (1, 0))
    slot = m.r32(0x6F120682 + 2)                                         # jmp [slot]（FUN_6f3394c0 的串比对导入转跳）
    key = {iat: (dll, nm) for dll, nm, iat, _ in m.imports}[slot]
    m.set_import(key, lambda mm, ab: (3, 0 if C.cstr(mm, mm.r32(ab)) == C.cstr(mm, mm.r32(ab + 4)) else 1))
    return m, st


def _state(m):
    return m.r32(IDX), m.r32(FELLBACK), m.r32(CAPS), struct.unpack("<f", m.r(DIST_FACTOR, 4))[0]


def bench_provider(check, w):
    H0, H1, H2 = 0x11110000, 0x11120000, 0x11140000
    full = {0: H0, 1: H1, 2: H2}

    def run(handles, fail=(), idx=0, fell=0):
        m, st = machine(handles, fail, idx, fell)
        ret = m.call(PROV_INIT)[0]
        return (ret,) + _state(m) + ([o[0] for o in st["opens"]], st["prefs"], st["opens"])

    # (ret, 索引, 旗, 能力位, 距离因子, 开提供者句柄序, 偏好写, 开提供者实参)
    # 距离因子 0x6fb66f28 文件镜像初值 1.0（0x3f800000）；旗实参＝记录 +0x10 bit1（表值 {3,3,0}）
    v1 = run({0: H0}, idx=0, fell=1)
    check("b4:V1-first-ok", v1 == (1, 0, 1, 0, 1.0, [H0], [(PREFS, 0x17, 0)], [(H0, ARG_OPEN, 1)]), str(v1))
    v2 = run(full, fail=(H2,), idx=2)
    check("b4:V2-fallback", v2 == (1, 1, 1, 0, 1.0, [H2, H1], [(PREFS, 0x17, 1)], [(H2, ARG_OPEN, 0), (H1, ARG_OPEN, 1)]), str(v2))
    v3 = run(full, fail=(H0, H1, H2), idx=2)
    check("b4:V3-all-fail", v3[:6] == (0, 2, 1, 0, 1.0, [H2, H1, H0]) and v3[6] == [] and
          [o[2] for o in v3[7]] == [0, 1, 1], str(v3))
    v4 = run({0: H0}, idx=2)
    check("b4:V4-null-slots-skipped", v4 == (1, 0, 0, 0, 1.0, [H0], [(PREFS, 0x17, 0)], [(H0, ARG_OPEN, 1)]), str(v4))
    v5 = run(full, idx=5, fell=1)
    check("b4:V5-idx-out-of-range", v5 == (0, 5, 1, 0, 1.0, [], [], []), str(v5))
    v7 = run(full, idx=0xFFFFFFFF, fell=1)
    check("b4:V7-idx-minus-1", v7 == (0, 0xFFFFFFFF, 1, 0, 1.0, [], [], []), str(v7))
    v6 = run({2: H2}, idx=2)
    check("b4:V6-record-flag-bit1", v6[0] == 1 and v6[7] == [(H2, ARG_OPEN, 0)], str(v6))
    w("执行台④P（真 FUN_6f32b0c0；表记录 +8 预填句柄，开提供者/偏好写为记录桩）：")
    w("  V1 首选成功：ret 1、旗不动、索引 0、偏好 (0x17,0)；V2 H2 败→H1：旗 1、索引 1、偏好 (0x17,1)")
    w("  V3 全败：ret 0、旗 1、索引不动、零偏好写；V4 未枚举槽跳过不置旗；V5 索引≥3／-1：ret 0 零调用旗不动")
    w("  V6 开提供者旗实参＝记录 +0x10 bit1（表值 {3,3,0}）：Dolby/Miles 2D 档 1、EAX 档 0；距离因子文件初值 1.0")

    # C 组：真枚举回调 FUN_6f3394c0(匹配名, 句柄, 0)
    names = ["Dolby Surround", "Miles Fast 2D Positional Audio", "Creative Labs EAX 2 (tm)"]
    m, st = machine({})
    for i, nm in enumerate(names):
        ret = m.call(ENUM_CB, args=(0,), ecx=C.putstr(m, nm), edx=0x1000 + i)[0]
        got = [m.r32(TABLE + TABLE_STRIDE * k + 8) for k in range(3)]
        check("b4:C%d-enum-callback" % i, ret == 1 and got == [0x1000 + j for j in range(i + 1)] + [0] * (2 - i), str(got))
    m.call(ENUM_CB, args=(0,), ecx=C.putstr(m, "Creative Labs EAX2 (tm)"), edx=0x2000)
    check("b4:C4-display-name-is-not-match-key",
          [m.r32(TABLE + TABLE_STRIDE * k + 8) for k in range(3)] == [0x1000, 0x1001, 0x1002])
    check("b4:C5-table-strings",
          [C.cstr(m, m.r32(TABLE + TABLE_STRIDE * k + 4 * c)).decode() for k in range(3) for c in (0, 1)] ==
          ["Dolby Surround", "Dolby Surround", "Miles Fast 2D Positional Audio", "Miles Emulated 3D",
           "Creative Labs EAX 2 (tm)", "Creative Labs EAX2 (tm)"] and
          [m.r32(TABLE + TABLE_STRIDE * k + 0x10) for k in range(3)] == [3, 3, 0] and
          [struct.unpack("<f", m.r(TABLE + TABLE_STRIDE * k + 0xC, 4))[0] for k in range(3)] == [1.0, 1.0, 1.0])
    w("执行台④C（真 FUN_6f3394c0；#506 精确相等替身）：按记录 +0 匹配名写入句柄至 +8；显示名（记录 +4）不参与匹配")

    # R 组：真重建体 FUN_6f339df0(ecx=0x1388, edx=0, (param_1, param_2))
    def rebuild(pref_idx, handles=full, fail=(), miles_ok=1, p1=0, p2=-1, fell=1):
        m, st = machine(handles, fail, 0x7FFFFFFF, fell, pref_idx=pref_idx, miles_ok=miles_ok)
        ret = m.call(REBUILD, args=(p1, p2), ecx=0x1388, edx=0)[0]
        return (ret,) + _state(m) + (len(st["miles"]), st["soundinfo"], st["prefs"])

    r1 = rebuild(0, miles_ok=0)
    check("b4:R1-miles-fail", r1 == (0, 0, 1, 0, 1.0, 1, [], []), str(r1))
    r2 = rebuild(0, handles={0: H0})
    check("b4:R2-clean-success", r2 == (1, 0, 0, 3, 1.0, 1, [1], [(PREFS, 0x17, 0)]), str(r2))
    r3 = rebuild(2, fail=(H0, H1, H2))
    check("b4:R3-provider-all-fail", r3 == (1, 2, 1, 1, 1.0, 1, [1], []), str(r3))
    r4 = rebuild(2, fail=(H2,))
    check("b4:R4-fallback", r4 == (1, 1, 1, 3, 1.0, 1, [1], [(PREFS, 0x17, 1)]), str(r4))
    r5 = rebuild(-1, p1=3, p2=2)
    check("b4:R5-arg-override", r5 == (1, 2, 0, 3, 1.0, 1, [], [(PREFS, 0x17, 2)]), str(r5))
    r6 = rebuild(7, handles={0: H0})
    check("b4:R6-clamp", r6 == (1, 0, 0, 3, 1.0, 1, [1], [(PREFS, 0x17, 0)]), str(r6))
    r7 = rebuild(-1, p1=3, p2=9, handles={0: H0})
    check("b4:R7-arg-override-invalid", r7 == (0, 0, 1, 0, 1.0, 0, [], []), str(r7))
    w("执行台④R（真 FUN_6f339df0；Miles 初始化 FUN_6f144b50 与提供者开为记录桩）：")
    w("  Miles 败→ret 0、旗不动、能力位 0；Miles 成→清旗→提供者环→|=2：全成 (旗0,位3)、全败 (旗1,位1)、降档 (旗1,位3,索引1)")
    w("  实参 (3,选中) 覆写索引（无效值→ret 0 且 Miles 未初始化）；偏好读 ≥3 钳 0；SoundInfo 重装载仅 param_1 bit0 清时执行")

    # T 组：真拆除体 FUN_6f33d380(1) 跑到清零站后即转收尾
    m, st = machine(full, fell=1, caps=3)
    seen = []

    def after_clear(mm):
        seen.append(mm.r32(FELLBACK))
        esp = mm.mu.reg_read(C.ESPr)
        mm.mu.reg_write(C.ESPr, esp + 12)  # 弹出序言压入的 edi/esi/ebx
        mm.mu.reg_write(C.EIPr, TEARDOWN_RET)

    m.add_site_hook(TEARDOWN_AFTER_CLEAR, after_clear)
    m.call(TEARDOWN, ecx=1)
    check("b4:T-teardown-clears-flag-only", seen == [0] and _state(m)[1:] == (0, 3, 1.0), str(seen) + str(_state(m)))
    w("执行台④T（真 FUN_6f33d380(1) 至 0x6f33d398 即转 0x6f33d81c 收尾）：清零站后旗=0、能力位字 3 不动")
    return {"v3": v3[7]}
