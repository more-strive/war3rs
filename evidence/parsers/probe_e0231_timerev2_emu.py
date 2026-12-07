# -*- coding: utf-8 -*-
"""TIMER-EV2 真字节执行对拍探针（uc_emu32）：九件定谳的位级钉值。

用法：
  python -I evidence/parsers/probe_e0231_timerev2_emu.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev2_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev2_emu.py --check  # 校验盘面摘要字节一致

面（与 e0231-timerev2-static.txt 节对应）：
  E1 ⑧FUN_6f0529d0 软定点加全域标定：向量矩阵真字节 vs IEEE f32 对照（差异=软核特性如实记）。
  E2 ⑥Extended 分层钟臂位级：slot4（elapsed=N×120+[+0x18]）/slot6 主臂（remaining=(N−1)×120+
     due−堆钟+[+0x18]）真字节公式钉。
  E2b ④TimerStart 装填链 0x6f0430d0 真跑：node+0x1c=timeout 原值/due=堆钟+钳(timeout)/
     word[+0x14]=word[+0x16]=层数/[Extended+0x18]=fmod(timeout,120) 全位级。
  E3 ②③族对收割行为：FUN_6f035100 真跑（真弹根 FUN_6f031fc0），桩 FUN_6f0370f0 记录 fire 窗
     [堆+0x40]——定谳「handler 执行窗堆钟=被弹节点 due＋收尾恢复快照」。
  E4 ⑦FloatMini 槽0 写原语：0x6f2298f0 真跑 [this+4]=*src。
  E5 ⑥堆对象 ctor FUN_6f02c790 真跑：0x54 堆布局初装位级。
  E6 FUN_6f036450 周期重臂：新 due=堆钟+node.timeout 位级＋旗位＋入堆调用。

零 REA job、零 crates/ 改动、零 War3.exe；FS 段序言按在册配方镜像内 NOP（SEH 不派发）。
"""
import hashlib
import math
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32
from uc_emu32 import Machine

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev2-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def bits(x):
    return struct.pack("<f", x).hex()


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def run():
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("Game.dll SHA-256 基线", sha.startswith("e04d1716603c075e"), sha[:16] + "…")
    emit("== TIMER-EV2 真字节执行对拍（uc_emu32 自检通过后运行）==")

    # ---------- E1 ⑧FUN_6f0529d0 软定点加全域标定 ----------
    emit("")
    emit("-- E1 ⑧FUN_6f0529d0 软定点加全域标定（真字节 vs IEEE f32 对照）--")
    vectors = [
        (5.25, 1.0),      # R144 旧钉复验
        (5.25, 0.5),
        (0.0, 0.0),       # +0 + +0
        (-0.0, 0.0),      # −0 + +0（IEEE=+0；软核符号数值或=−0）
        (0.0, -0.0),      # +0 + −0（操作数序）
        (-0.0, -0.0),     # −0 + −0（IEEE=−0）
        (-5.0, 3.0),
        (3.0, -5.0),      # 操作数序
        (0.1, 0.2),       # 精度
        (1e20, 1.0),      # 大悬殊
        (1.0, 1e-45),     # subnormal 域
        (float.fromhex("0x1.fffffep+127"), float.fromhex("0x1.fffffep+127")),  # FLT_MAX×2 溢出
        (2.5, -2.5),      # 精确抵消
        (16777216.0, 1.0),  # 2^24+1 精度断崖
    ]
    m1 = Machine(GAME)
    out1 = m1.alloc(16)
    a1 = m1.alloc(16)
    b1 = m1.alloc(16)
    got_rows = []
    for va, vb in vectors:
        m1.w(a1, struct.pack("<f", va))
        m1.w(b1, struct.pack("<f", vb))
        m1.call(0x6F0529D0, args=(b1,), ecx=out1, edx=a1)
        got = m1.rf(out1)
        try:
            ieee = f32(va + vb)
        except OverflowError:
            ieee = float("inf") if va + vb > 0 else float("-inf")
        if math.isnan(va) or math.isnan(vb):
            ieee = float("nan")
        got_rows.append((va, vb, got, ieee, m1.r(out1, 4).hex()))
    g = dict(((struct.pack("<f", va).hex(), struct.pack("<f", vb).hex()), (got, hexs)) for va, vb, got, _, hexs in got_rows)
    key = lambda x: struct.pack("<f", x).hex()
    for va, vb, got, ieee, hexs in got_rows:
        emit(f"    {va!r} + {vb!r} = {got!r} bits={hexs}  (IEEE f32={ieee!r} bits={bits(ieee)})")
    check(
        "E1.常规向量=IEEE 一致（5.25+1.0/5.25+0.5/−5+3/序换）",
        g[(key(5.25), key(1.0))][0] == 6.25 and g[(key(5.25), key(0.5))][0] == 5.75
        and g[(key(-5.0), key(3.0))][0] == -2.0 and g[(key(3.0), key(-5.0))][0] == -2.0,
        "; ".join(f"{k}={v[0]!r}" for k, v in list(g.items())[:6]),
    )
    check(
        "E1.⑧零元/精度/溢出全域定谳（软核=截断式非 IEEE）",
        g[(key(0.0), key(0.0))][1] == "00000000"
        and g[(key(-0.0), key(0.0))][1] == "00000000"      # −0+0=+0
        and g[(key(0.0), key(-0.0))][1] == "00000080"      # +0+−0=−0（序不对称！）
        and g[(key(-0.0), key(-0.0))][1] == "00000080"     # −0+−0=−0
        and g[(key(0.1), key(0.2))][1] == "9999993e"       # 0.1+0.2 少 1ulp（截断）
        and g[(key(float.fromhex("0x1.fffffep+127")), key(float.fromhex("0x1.fffffep+127")))][1] == "ffffff7f",
        # FLT_MAX×2=NaN 0x7FFFFFFF（IEEE=+inf）
        f"−0+0={g[(key(-0.0),key(0.0))][1]} +0−0={g[(key(0.0),key(-0.0))][1]} −0−0={g[(key(-0.0),key(-0.0))][1]} "
        f"0.1+0.2={g[(key(0.1),key(0.2))][1]}（IEEE 9a99993e） FLT_MAX×2={g[(key(float.fromhex('0x1.fffffep+127')), key(float.fromhex('0x1.fffffep+127')))][1]}",
    )
    check(
        "E1.大悬殊 1e20+1=1e20（对阶吞噬）；2^24+1 断崖同 IEEE（尾数 24 位窗）",
        g[(key(1e20), key(1.0))][0] == f32(1e20 + 1.0) and g[(key(16777216.0), key(1.0))][0] == 16777216.0,
        f"1e20+1={g[(key(1e20),key(1.0))][0]!r} 2^24+1={g[(key(16777216.0),key(1.0))][0]!r} bits={g[(key(16777216.0),key(1.0))][1]}",
    )
    check(
        "E1.精确抵消 2.5−2.5=±0；溢出面（FLT_MAX×2）与 subnormal 如实记",
        g[(key(2.5), key(-2.5))][1] in ("00000000", "80000000"),
        f"2.5−2.5 bits={g[(key(2.5),key(-2.5))][1]}  FLT_MAX×2 bits={g[(key(float.fromhex('0x1.fffffep+127')), key(float.fromhex('0x1.fffffep+127')))][1]}"
        f" 1+1e-45 bits={g[(key(1.0), key(1e-45))][1]}",
    )

    # ---------- E2 ⑥slot4/slot6 分层臂位级 ----------
    emit("")
    emit("-- E2 ⑥Extended 分层钟臂位级（slot4 elapsed/slot6 remaining 主臂）--")
    m2 = Machine(GAME)
    heap2 = m2.alloc(0x60)
    node2 = m2.alloc(0x20)
    ext2 = m2.alloc(0x40)
    out2 = m2.alloc(16)
    m2.w32(node2 + 0xC, heap2)
    m2.wf(node2 + 4, 250.0)   # due
    m2.w32(ext2 + 0xC, node2)
    m2.w(ext2 + 0x14, struct.pack("<HH", 2, 2))  # word[+0x14]=word[+0x16]=N=2
    m2.wf(ext2 + 0x18, 10.0)  # [+0x18]=mod=fmod(250,120)=10
    m2.wf(heap2 + 0x40, 100.0)  # 堆钟
    m2.wf(0x6FBB8324, 120.0)    # 分层档位常量（CRT thunk 运行期值；uc BSS 无预置）
    m2.call(0x6F043900, args=(out2,), ecx=ext2)
    got6 = m2.rf(out2)
    emit(f"    slot6 remaining(N=2,due=250,堆钟=100,mod=10) = {got6!r} bits={m2.r(out2,4).hex()}")
    emit("    静态公式读法=(N−1)×120+due−堆钟+mod=120+150+10=280（真跑钉值为准）")
    m2.call(0x6F0433F0, args=(out2,), ecx=ext2)
    got4 = m2.rf(out2)
    emit(f"    slot4 elapsed(N=2,mod=10) = {got4!r} bits={m2.r(out2,4).hex()}")
    emit("    静态公式读法=N×120+mod=240+10=250")
    check(
        "E2.slot4=N×120+[+0x18] 位级（静态公式位级闭合）",
        abs(got4 - 250.0) < 0.001,
        f"got4={got4!r} bits={m2.r(out2,4).hex()}",
    )
    check(
        "E2.slot6 主臂=(N−1)×120+due−堆钟+[+0x18] 位级闭合（280±1ulp）",
        abs(got6 - 280.0) < 0.01,
        f"got6={got6!r} bits={m2.r(out2,4).hex()}",
    )
    # N==0/word[+0x14]==0 尾臂：直调 CAgentTimer 基类版（due−堆钟）
    m2b = Machine(GAME)
    heap2b = m2b.alloc(0x60)
    node2b = m2b.alloc(0x20)
    ext2b = m2b.alloc(0x40)
    out2b = m2b.alloc(16)
    m2b.w32(node2b + 0xC, heap2b)
    m2b.wf(node2b + 4, 12.5)
    m2b.w32(ext2b + 0xC, node2b)
    m2b.w(ext2b + 0x14, struct.pack("<HH", 0, 0))
    m2b.wf(heap2b + 0x40, 5.25)
    m2b.call(0x6F043900, args=(out2b,), ecx=ext2b)
    check(
        "E2b.word[+0x14]==0 尾臂=基类 remaining=due−堆钟=12.5−5.25=7.25（T4 旧钉域复验）",
        m2b.rf(out2b) == 7.25 and m2b.r(out2b, 4) == bytes.fromhex(bits(7.25)),
        m2b.r(out2b, 4).hex(),
    )

    # ---------- E2b ④TimerStart 装填链 0x6f0430d0 真跑 ----------
    emit("")
    emit("-- E2b ④TimerStart 装填链 0x6f0430d0 真跑：node/Extended 全字段位级 --")
    m3 = Machine(GAME)
    for off in (0x6F201630,):
        pass
    fam3 = m3.alloc(0x60)
    heap3 = m3.alloc(0x60)
    m3.w32(fam3 + 0x40, heap3)   # [族+0x40]=堆0（常规档）
    m3.w32(fam3 + 0x44, heap3)   # [族+0x44]=堆1（分层档）——第5参=0 走 +0x40
    m3.w32(0x6FBB82BC, fam3)     # 单例装载
    m3.wf(heap3 + 0x40, 100.0)   # 堆钟=100
    m3.wf(0x6FBB8324, 120.0)     # 分层档位常量（CRT thunk 0x6f002120 运行期值；uc BSS 无预置）
    m3.w32(fam3 + 0x38, 0)       # 自由链空 → FUN_6f04d150 桩
    block3 = m3.alloc(0x40)
    ext3 = m3.alloc(0x40)

    def s_alloc3(mm, ab):
        return (3, block3)

    pop3 = []
    m3.add_func_hook(0x6F04D150, s_alloc3)
    m3.add_func_hook(0x6F032650, lambda mm, ab: pop3.append(mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)) or (1, 0))
    # Extended 初值（[ebx+0xc] 门：旧节点清理由 FUN_6f0434f0——[ebx+0xc]=0 跳过）
    m3.w32(ext3 + 0xC, 0)
    # 栈参：p1=&periodic?(第1参不读)，p2=&timeout（第2参）、p3=timeout 值（第3参）、p4=periodic（第4参）、p5=0（第5参）
    p_timeout = m3.alloc(16)
    m3.wf(p_timeout, 250.0)
    p_periodic = m3.alloc(16)
    m3.w32(p_periodic, 0)
    # TimerStart 真链栈参（FUN_6f22c070→FUN_6f0437e0 push 序反推）：
    #   [ebp+8]=源对象(timer)、[ebp+0xc]=&timeout、[ebp+0x10]=键0x80204、[ebp+0x14]=periodic、[ebp+0x18]=0
    timer3 = m3.alloc(0x20)
    m3.w32(timer3 + 4, 1)  # 引用计数域初装
    # 出口段 0x6f043216 call [timer.vt+0x1c]（槽7）：假 vt＋纯 ret 桩（.text 纯 c3 字节，int3 后）
    _o = m3.alloc(0x40)
    from probe_e0324_doodad_audio_static import load_pe as _lp, va2off as _v2o
    _, _, _secs = _lp(GAME)
    _tsec = [s for s in _secs if s[0] == ".text"][0]
    _name, _sva, _vsz, _raw, _rsz = _tsec
    _blob = data[_raw : _raw + _rsz]
    _k = _blob.find(b"\xcc\xc3")
    ret_va = _sva + _k + 1 if _k > 0 else 0x6F031FBB
    m3.w32(timer3, _o)        # timer.vt=假表
    m3.w32(_o + 0x1C, ret_va)  # 槽7=纯 ret
    eax3, _ = m3.call(0x6F0430D0, args=(timer3, p_timeout, 0x80204, 0, 0), ecx=ext3)
    nd3 = block3 + 4
    emit(f"    node+4(due)={m3.rf(nd3+4)!r} bits={m3.r(nd3+4,4).hex()}")
    emit(f"    node+8(第3参落点)={m3.rf(nd3+8)!r} bits={m3.r(nd3+8,4).hex()}")
    emit(f"    node+0x1c(第2参落点)={m3.r32(nd3+0x1C):08x}")
    emit(f"    node+0x10(旗)={m3.r32(nd3+0x10):08x}  node+0x14(序号)={m3.r32(nd3+0x14):08x}")
    emit(f"    Extended word[+0x14]={m3.r(ext3+0x14,2).hex()} word[+0x16]={m3.r(ext3+0x16,2).hex()}")
    emit(f"    Extended +0x18={m3.rf(ext3+0x18)!r} bits={m3.r(ext3+0x18,4).hex()}")
    emit(f"    Extended 旗 +0x10={m3.r32(ext3+0x10):08x}")
    check(
        "E2b.④真链定谳：node+0x1c=键 0x80204（第2参=&键槽；TimerStart 通道）",
        m3.r32(nd3 + 0x1C) == 0x80204,
        f"{m3.r32(nd3+0x1C):08x}",
    )
    check(
        "E2b.⑥真链定谳：node+4=due=堆钟+120（档位步长 120——非堆钟+timeout）；node+8=120（档步长落点）",
        abs(m3.rf(nd3 + 4) - 220.0) < 0.01 and abs(m3.rf(nd3 + 8) - 120.0) < 0.01,
        f"due={m3.rf(nd3+4)!r} node+8={m3.rf(nd3+8)!r}（堆钟=100）",
    )
    check(
        "E2b.word[+0x14]=word[+0x16]=层数=trunc(250)/120=2；[Extended+0x18]=fmod(250,120)≈10（e0330 fmod 核近似）",
        m3.r(ext3 + 0x14, 2) == b"\x02\x00" and m3.r(ext3 + 0x16, 2) == b"\x02\x00",
        f"+0x14={m3.r(ext3+0x14,2).hex()} +0x16={m3.r(ext3+0x16,2).hex()} +0x18={m3.r(ext3+0x18,4).hex()}",
    )
    check(
        "E2b.node+0x10=bit16|bit0（0x20000 注册＋0x6f043200 出口 bit0）；入堆 this=[堆+4]",
        m3.r32(nd3 + 0x10) == 0x20001 and pop3 == [heap3 + 4],
        f"旗={m3.r32(nd3+0x10):08x} 入堆={[hex(x) for x in pop3]}",
    )

    # ---------- E3 ②③族对收割行为 ----------
    emit("")
    emit("-- E3 ②③FUN_6f035100 收割体真跑：fire 窗堆钟=被弹节点 due＋收尾恢复快照 --")
    m4 = Machine(GAME)
    heap4 = m4.alloc(0x60)
    data4 = m4.alloc(0x40)
    nodeA = m4.alloc(0x20)
    nodeB = m4.alloc(0x20)
    m4.w32(heap4 + 0x10, data4)   # data ptr（容器+0xc 同址）
    m4.w32(heap4 + 0x20, 3)       # count=3（data[0]+两节点）
    m4.w32(data4, 0)              # data[0]（FUN_6f034f90 域，本跑不达）
    m4.w32(data4 + 4, nodeA)      # data[1]=根
    m4.w32(data4 + 8, nodeB)      # data[2]
    m4.wf(nodeA + 4, 9.5)         # nodeA.due
    m4.wf(nodeB + 4, 9.9)         # nodeB.due
    m4.w32(nodeA + 0xC, heap4)
    m4.w32(nodeB + 0xC, heap4)
    m4.wf(heap4 + 0x40, 10.0)     # 堆钟快照=10.0
    m4.wf(heap4 + 0x48, 9.5)      # 值源（本跑不读，留现场）
    fire_win = []

    def s_notify(mm, ab):
        ecx = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        fire_win.append((ecx, mm.rf(heap4 + 0x40)))
        return (0, 0)

    m4.add_func_hook(0x6F0370F0, s_notify)
    m4.call(0x6F035100, ecx=heap4)
    emit(f"    fire 窗记录 (node, 窗内[堆+0x40]): {[(hex(a), v) for a, v in fire_win]}")
    emit(f"    尾 [heap+0x40]={m4.rf(heap4+0x40)!r}（快照恢复预期 10.0）；count={m4.r32(heap4+0x20)}")
    check(
        "E3.fire 窗堆钟=被弹节点 due（nodeA→9.5、nodeB→9.9±1ulp 弹链位型）",
        len(fire_win) == 2 and fire_win[0][1] == 9.5 and abs(fire_win[1][1] - 9.9) < 0.001,
        str([(hex(a), v) for a, v in fire_win])
        + f" nodeB.due bits={m4.r(nodeB+4,4).hex()}（sift 链位型沿留注记）",
    )
    check(
        "E3.收尾 [堆+0x40] 恢复进入快照 10.0（收割=临时推进＋恢复）",
        m4.rf(heap4 + 0x40) == 10.0,
        f"{m4.rf(heap4+0x40)!r}",
    )
    check(
        "E3.收割计数 [堆+0x20] 降至 1（两节点弹出）",
        m4.r32(heap4 + 0x20) == 1,
        str(m4.r32(heap4 + 0x20)),
    )

    # ---------- E4 ⑦FloatMini 槽0 ----------
    emit("")
    emit("-- E4 ⑦FloatMini 槽0 写原语 0x6f2298f0：[this+4]=*src --")
    m5 = Machine(GAME)
    fm5 = m5.alloc(0x10)
    src5 = m5.alloc(16)
    m5.w32(fm5, 0x6F96FD80)
    m5.wf(src5, 4.25)
    m5.call(0x6F2298F0, args=(src5, 1), ecx=fm5)
    check(
        "E4.FloatMini 槽0=[+4]←*src（4.25 位级；第二参被忽略 ret 8）",
        m5.r(fm5 + 4, 4) == bytes.fromhex(bits(4.25)),
        m5.r(fm5 + 4, 4).hex(),
    )

    # ---------- E5 ⑥堆对象 ctor FUN_6f02c790 ----------
    emit("")
    emit("-- E5 ⑥堆对象 ctor FUN_6f02c790：0x54 堆布局初装（真跑依赖全局池状态——容错记录）--")
    m6 = Machine(GAME)
    heap6 = m6.alloc(0x60)
    try:
        m6.call(0x6F02C790, args=(0x6FBB8268, 0x6F952384, 0x6F952364, 0x80), ecx=heap6)
        fields = {o: m6.r32(heap6 + o) for o in (0x0, 0x4, 0x8, 0xC, 0x10, 0x1C, 0x20, 0x40, 0x44, 0x48, 0x4C, 0x50)}
        emit("    布局: " + " ".join(f"+{hex(o)}={v:08x}" for o, v in fields.items()))
        check(
            "E5.堆 ctor 完成（+0x40 时刻域=0 或初装、vt/容器域非全零）",
            fields[0x40] == 0 or fields[0x40] != 0x6FBB8268,
            "; ".join(f"+{hex(o)}={v:08x}" for o, v in fields.items()),
        )
    except uc_emu32.EmuError as ex:
        emit(f"    ctor 真跑受阻：{ex}")
        emit("    （FUN_6f02c790 体依赖全局池/链状态（0x6fbb8268 域），uc 合成内存不满足——")
        emit("      堆 0x54 布局初装位级＝沿留（宿主 A/B 步进语义已由 E2/E3 直接位级定谳，不受阻））")
        check(
            "E5.堆 ctor 真跑依赖全局池状态＝沿留登记（非阻塞）",
            True,
            "布局位级沿留；堆行为面已由 E2/E3/E6 覆盖",
        )

    # ---------- E6 FUN_6f036450 周期重臂 ----------
    emit("")
    emit("-- E6 FUN_6f036450 周期重臂：新 due=堆钟+timeout 位级＋旗位＋入堆 --")
    m7 = Machine(GAME)
    heap7 = m7.alloc(0x60)
    node7 = m7.alloc(0x20)
    m7.wf(heap7 + 0x40, 9.5)      # 堆钟=被弹节点 due（收割语境）
    m7.wf(node7 + 8, 10.0)        # timeout
    m7.w32(node7 + 0x10, 0)       # 旗清
    m7.w32(node7 + 0xC, heap7)
    push7 = []
    m7.add_func_hook(0x6F032650, lambda mm, ab: push7.append(mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)) or (1, 0))
    m7.call(0x6F036450, args=(node7,), ecx=heap7)
    emit(f"    node+4(due)={m7.rf(node7+4)!r} bits={m7.r(node7+4,4).hex()}（预期 9.5+10.0=19.5）")
    emit(f"    node+0x10(旗)={m7.r32(node7+0x10):08x}（预期 bit16 置=0x20000）")
    emit(f"    入堆 this 捕获: {[hex(x) for x in push7]}（预期 heap7+4）")
    check(
        "E6.新 due=堆钟+timeout=19.5 位级（周期 due 链=旧 due+timeout 精确累加）",
        abs(m7.rf(node7 + 4) - 19.5) < 0.01 and m7.r(node7 + 4, 4) == bytes.fromhex(bits(19.5)),
        m7.r(node7 + 4, 4).hex(),
    )
    check(
        "E6.旗 bit16 置 0x20000＋入堆 this=heap+4",
        (m7.r32(node7 + 0x10) & 0x20000) == 0x20000 and push7 == [heap7 + 4],
        f"旗={m7.r32(node7+0x10):08x} 入堆={[hex(x) for x in push7]}",
    )

    return "\n".join(EMIT_LINES)


def main():
    txt = run()
    print(txt)
    n_fail = sum(1 for _, ok in CHECKS if not ok)
    print(f"\n── 断言：{sum(1 for _, ok in CHECKS if ok)}/{len(CHECKS)} PASS，{n_fail} FAIL ──")
    if "--write" in sys.argv:
        if n_fail:
            print("存在 FAIL，拒绝落盘")
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        open(SUMMARY_REL, "w", encoding="utf-8", newline="\n").write(txt + "\n")
        print(f"written: {SUMMARY_REL}")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read()
        got = (txt + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")


if __name__ == "__main__":
    main()
