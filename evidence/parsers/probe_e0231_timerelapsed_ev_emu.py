# -*- coding: utf-8 -*-
"""TIMER-ELAPSED-EV 真字节执行对拍探针（uc_emu32）：三件定谳的位级钉值。

用法：
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_emu.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_emu.py --check  # 校验盘面摘要字节一致

面（与 e0231-timerelapsed-ev-static.txt 节对应）：
  T1 CTimerWar3 ctor（0x6f20162f）真跑：全初值位级（+0x24/+0x44/+0x4c vt 表、零域、
     +0x48/+0x50=[0x6fbb81d4]=0.0f）。
  T2 未启动读面：FUN_6f215560/FUN_6f2148d0/0x6f216120 三读数全 0.0f 位级（0x00000000）。
  T3 暂停态：FUN_6f215560 出参=[+0x50] 直拷位级；elapsed=timeout−remaining 软减位级。
  T4 运行态：ctor 产物全链（Extended slot6 尾臂→CAgentTimer slot6；Extended slot7=slot4−slot6）
     remaining/elapsed 位级＋精度向量（0.3/0.7/0.1）真值钉。
  T5 节点装配核 FUN_6f043670 真跑：node 全字段位级（+0xc←族管理器、+4=due、+8=timeout、
     +0x10=0x20000、+0x14=序号、+0x18=回调对象、+0x1c=到期值）＋入堆 this=[族+4]。
  T6 族1 步进体 FUN_6f036e70 三向：暂停门零推进；空转支保持原值；推进支=+0x40←值源后
     fire、尾 +0x40←余量 Δ（「回拨到值源＋余量保留」全形）。

零 REA job、零 crates/ 改动、零 War3.exe；FS 段序言按在册配方镜像内 NOP（SEH 不派发）。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32
from uc_emu32 import Machine

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerelapsed-ev-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def nop_fs(m, start, size):
    """镜像内 NOP 全部 FS 段访问（64 A1/A3/89 0D 形；SEH 不派发——uc-emu32 在册坑配方）。"""
    blob = bytes(m.r(start, size))
    n = 0
    i = 0
    while i < len(blob) - 6:
        if blob[i] == 0x64:
            rest = blob[i + 1 : i + 7]
            if rest[:1] in (b"\xa1", b"\xa3") and rest[1:5] == b"\x00\x00\x00\x00":
                m.w(start + i, b"\x90" * 6)
                n += 1
                i += 6
                continue
            if rest[:2] == b"\x89\x0d" and rest[2:6] == b"\x00\x00\x00\x00":
                m.w(start + i, b"\x90" * 7)
                n += 1
                i += 7
                continue
        i += 1
    return n


def bits(x):
    return struct.pack("<f", x).hex()


def run():
    emit("== TIMER-ELAPSED-EV 真字节执行对拍（uc_emu32 10/10 自检通过后运行）==")

    # ---------- T1 CTimerWar3 ctor 真跑 ----------
    emit("")
    emit("-- T1 CTimerWar3 ctor 0x6f20162f 真跑：全初值位级 --")
    m = Machine(GAME)
    nop_fs(m, 0x6F201630, 0xD0)
    this = m.alloc(0x100)
    m.call(0x6F201630, ecx=this)
    check(
        "T1.[this]=CTimerWar3 vt 0x6f971174",
        m.r32(this) == 0x6F971174, hex(m.r32(this)),
    )
    check(
        "T1.[+0x24]=CAgentTimerExtended vt 0x6f952aa0",
        m.r32(this + 0x24) == 0x6F952AA0, hex(m.r32(this + 0x24)),
    )
    check(
        "T1.[+0x44]=[+0x4c]=FloatMini vt 0x6f96fd80",
        m.r32(this + 0x44) == 0x6F96FD80 and m.r32(this + 0x4C) == 0x6F96FD80,
        f"{hex(m.r32(this + 0x44))}/{hex(m.r32(this + 0x4C))}",
    )
    check(
        "T1.零域 {+0x28,+0x2c,+0x30(node),+0x34,+0x38,+0x40} 位级全零",
        all(m.r32(this + off) == 0 for off in (0x28, 0x2C, 0x30, 0x34, 0x38, 0x40)),
        "; ".join(f"+{hex(o)}={m.r32(this + o):08x}" for o in (0x28, 0x2C, 0x30, 0x34, 0x38, 0x40)),
    )
    check(
        "T1.[+0x48]=[+0x50]=[0x6fbb81d4]=0.0f（位级 00000000——未启动初值源）",
        m.r(this + 0x48, 4) == b"\x00\x00\x00\x00" and m.r(this + 0x50, 4) == b"\x00\x00\x00\x00"
        and m.r(0x6FBB81D4, 4) == b"\x00\x00\x00\x00",
        f"+0x48={m.r(this+0x48,4).hex()} +0x50={m.r(this+0x50,4).hex()}",
    )

    # ---------- T2 未启动读面 ----------
    emit("")
    emit("-- T2 未启动定时器三读数（ctor 产物，node==0）--")
    out = m.alloc(16)
    eax, _ = m.call(0x6F215560, args=(out,), ecx=this)
    check("T2.FUN_6f215560 返 EAX=&out", eax == out, hex(eax))
    check("T2.FUN_6f215560 出参=0.0f 位级（暂停支 dword 直拷 [this+0x50]）", m.r(out, 4) == bytes.fromhex("00000000"), m.r(out, 4).hex())
    m.call(0x6F2148D0, args=(out,), ecx=this)
    check(
        "T2.TimerGetElapsed 核=−0.0f 位型 0x80000000（软减 0x6f0528b0 对 0−0 的边界位型＝引擎真值）",
        m.r(out, 4) == bytes.fromhex(bits(-0.0)),
        m.r(out, 4).hex(),
    )
    emit("    T2b 注记：未启动 TimerGetElapsed 数值==0.0 但位型=−0.0（0x80000000）——软浮点减在")
    emit("          f32 域对 0−0 产生负零；产品对拍断言应按位型 0x80000000 钉（或明确 ==0.0 数值等价）。")
    m.call(0x6F216120, args=(out,), ecx=this)
    check("T2.TimerGetTimeout 核 0x6f216120=[+0x48]=0.0f 位级", m.r(out, 4) == bytes.fromhex("00000000"), m.r(out, 4).hex())

    # ---------- T3 暂停态 ----------
    emit("")
    emit("-- T3 暂停态（node≠0∧[node+0x12]bit0==1）：出参直拷＋软减 --")
    node = m.alloc(0x20)
    m.w32(this + 0x30, node)
    m.w(node + 0x12, bytes([1, 0]))  # word bit0=1 暂停位
    m.wf(this + 0x48, 10.0)
    m.wf(this + 0x50, 4.25)
    m.call(0x6F215560, args=(out,), ecx=this)
    check("T3.FUN_6f215560 出参=[+0x50]=4.25 位级", m.r(out, 4) == bytes.fromhex(bits(4.25)), m.r(out, 4).hex())
    m.call(0x6F2148D0, args=(out,), ecx=this)
    check("T3.elapsed=10.0−4.25=5.75 位级（软减 0x6f0528b0）", m.r(out, 4) == bytes.fromhex(bits(5.75)), m.r(out, 4).hex())

    # ---------- T4 运行态全链 ----------
    emit("")
    emit("-- T4 运行态（ctor 产物全链：Extended slot6 尾臂→CAgentTimer slot6；slot7=slot4−slot6）--")
    fam = m.alloc(0x60)
    m.w(node + 0x12, bytes([0, 0]))  # 解暂停
    m.wf(node + 4, 12.5)  # due
    m.wf(node + 8, 10.0)  # timeout
    m.w32(node + 0xC, fam)  # 时间源=族管理器
    m.wf(fam + 0x40, 5.25)  # 族当前时刻
    m.call(0x6F215560, args=(out,), ecx=this)
    check("T4.remaining=12.5−5.25=7.25 位级（[node+4]−[*(node+0xc)+0x40]）", m.r(out, 4) == bytes.fromhex(bits(7.25)), m.r(out, 4).hex())
    m.call(0x6F2148D0, args=(out,), ecx=this)
    check("T4.elapsed=10.0−7.25=2.75 位级（Extended slot7=slot4−slot6）", m.r(out, 4) == bytes.fromhex(bits(2.75)), m.r(out, 4).hex())
    # 精度向量（jgap E1 同源软减域，经 slot 读形）
    m.wf(this + 0x48, 0.3)
    m.wf(node + 4, 0.7)
    m.wf(node + 8, 0.3)
    m.wf(fam + 0x40, 0.1)
    m.call(0x6F2148D0, args=(out,), ecx=this)
    got = m.rf(out)
    emit(f"    精度向量 slot 读形 elapsed=0.3−(0.7−0.1) 真值={got!r} bits={m.r(out,4).hex()}")
    check(
        "T4.精度向量真值=jgap E1 同源（f32 逐段舍入）",
        m.r(out, 4) == bytes.fromhex("989999be"),
        f"{got!r}（双精度朴素 −0.30000001192092896=0xBD99999A 不得落码）",
    )
    # 恢复标准向量（T5/T6 用新 Machine，互不干扰）

    # ---------- T5 节点装配核 FUN_6f043670 真跑 ----------
    emit("")
    emit("-- T5 FUN_6f043670 节点装配核真跑：node 全字段位级 --")
    m5 = Machine(GAME)
    fam5 = m5.alloc(0x60)
    heap5 = m5.alloc(0x40)
    m5.w32(fam5 + 4, heap5)  # [族+4]=堆容器（入堆桩 this 断言用）
    ext5 = m5.alloc(0x40)
    block = m5.alloc(0x40)
    m5.w32(fam5 + 0x38, 0)  # 自由链空 → FUN_6f04d150 桩

    def s_alloc(mm, ab):
        return (3, block)

    pop_log = []

    def s_push(mm, ab):
        pop_log.append(mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX))
        return (1, 0)  # noqa: F841

    m5.add_func_hook(0x6F04D150, s_alloc)
    m5.add_func_hook(0x6F032650, s_push)
    slotA = m5.alloc(16)
    slotB = m5.alloc(16)
    m5.w32(slotA, 0x42ABC000)  # *第2参（到期值槽，位型任意钉）
    m5.w32(slotB, 0x41480000)  # *第4参（due=12.5f 位）
    p1 = 0x41200000  # 第3参值（timeout=10.0f 位）
    p5 = 7  # 第5参值（序号）
    eax5, _ = m5.call(0x6F043670, args=(ext5, slotA, p1, slotB, p5), ecx=fam5)
    nd = block + 4  # 分配块头 4B + 节点体（esi=edx+4）
    check("T5.返 EAX=节点体（block+4）", eax5 == nd, hex(eax5))
    check("T5.★[node+0xc]=族管理器（时间源指针装配）", m5.r32(nd + 0xC) == fam5, hex(m5.r32(nd + 0xC)))
    check("T5.[node+4]=due=*第4参（12.5f 位）", m5.r32(nd + 4) == 0x41480000, f"{m5.r32(nd+4):08x}")
    check("T5.[node+8]=timeout=第3参（10.0f 位）", m5.r32(nd + 8) == 0x41200000, f"{m5.r32(nd+8):08x}")
    check("T5.[node+0x10]=0x20000（bit16 在队旗）", m5.r32(nd + 0x10) == 0x20000, f"{m5.r32(nd+0x10):08x}")
    check("T5.[node+0x14]=序号=第5参", m5.r32(nd + 0x14) == 7, f"{m5.r32(nd+0x14):08x}")
    check("T5.[node+0x18]=回调对象=第1参（Extended）", m5.r32(nd + 0x18) == ext5, hex(m5.r32(nd + 0x18)))
    check("T5.[node+0x1c]=到期值=*第2参", m5.r32(nd + 0x1C) == 0x42ABC000, f"{m5.r32(nd+0x1C):08x}")
    check("T5.[node+0]=0 清零", m5.r32(nd) == 0, f"{m5.r32(nd):08x}")
    check(
        "T5.入堆 FUN_6f032650 this=族管理器+4（堆容器内嵌偏移 +4，lea ecx,[edi+4] 桩捕获）",
        pop_log == [fam5 + 4],
        [hex(x) for x in pop_log],
    )

    # ---------- T6 族1 步进体三向 ----------
    emit("")
    emit("-- T6 FUN_6f036e70 步进体三向（ecx=&dt；FUN_6f0529d0=软定点加核：cand=时刻+dt 位级实证）--")
    emit("    语义（emu 位级定谳）：FUN_6f036e70(ecx=&dt, edx=族管理器)：cand=[族+0x40]+dt；")
    emit("          值源[族+0x48]≤cand→推进支（+0x40←值源→FUN_6f035100→FUN_6f034f90→尾 +0x40←cand−值源）；")
    emit("          值源>cand→空转支（尾 +0x40←cand，FUN_6f035100 尾公共段恰 1 次）；暂停位门→eax=1 零步进。")
    fire_log = []

    def s_fire(mm, ab):
        fire_log.append("f100")
        return (0, 1)

    def s_pop(mm, ab):
        fire_log.append("f4f90")
        return (0, 1)

    # T6a 暂停门：byte[族+0x4c]&1 → eax=1 零推进零 fire
    m6 = Machine(GAME)
    f6 = m6.alloc(0x60)
    dt6 = m6.alloc(16)
    m6.wf(dt6, 1.0)
    m6.wf(f6 + 0x40, 5.25)
    m6.wf(f6 + 0x48, 3.0)
    m6.w(f6 + 0x4C, b"\x01")
    m6.add_func_hook(0x6F035100, s_fire)
    m6.add_func_hook(0x6F034F90, s_pop)
    eax6, _ = m6.call(0x6F036E70, ecx=dt6, edx=f6)
    check("T6a.暂停门 eax=1 且 [族+0x40]=5.25 不变、零 fire", eax6 == 1 and m6.rf(f6 + 0x40) == 5.25 and fire_log == [], f"eax={eax6} +0x40={m6.rf(f6+0x40)} log={fire_log}")
    # T6b 空转支：值源>cand=时刻+dt → +0x40←cand、FUN_6f035100 恰 1 次（尾公共段）
    m6b = Machine(GAME)
    f6b = m6b.alloc(0x60)
    dt6b = m6b.alloc(16)
    m6b.wf(dt6b, 1.0)
    m6b.wf(f6b + 0x40, 5.25)
    m6b.wf(f6b + 0x48, 10.0)
    m6b.w(f6b + 0x4C, b"\x00")
    m6b.add_func_hook(0x6F035100, s_fire)
    m6b.add_func_hook(0x6F034F90, s_pop)
    eax6b, _ = m6b.call(0x6F036E70, ecx=dt6b, edx=f6b)
    check(
        "T6b.空转支（值源 10.0>cand 6.25）：+0x40←cand=6.25 位级（5.25+dt 软加）、FUN_6f035100 恰 1 次、FUN_6f034f90 零",
        eax6b == 1 and m6b.rf(f6b + 0x40) == 6.25 and fire_log == ["f100"],
        f"eax={eax6b} +0x40={m6b.rf(f6b+0x40)} log={fire_log}",
    )
    # T6b2 反证向量：dt=0.5 → cand=5.75（排除「恒等拷贝」等其他读法）
    m6b2 = Machine(GAME)
    f6b2 = m6b2.alloc(0x60)
    dt6b2 = m6b2.alloc(16)
    m6b2.wf(dt6b2, 0.5)
    m6b2.wf(f6b2 + 0x40, 5.25)
    m6b2.wf(f6b2 + 0x48, 10.0)
    m6b2.w(f6b2 + 0x4C, b"\x00")
    m6b2.add_func_hook(0x6F035100, s_fire)
    m6b2.add_func_hook(0x6F034F90, s_pop)
    m6b2.call(0x6F036E70, ecx=dt6b2, edx=f6b2)
    check("T6b2.反证向量 dt=0.5：+0x40←5.75 位级（cand=时刻+dt 加法语义证实）", m6b2.rf(f6b2 + 0x40) == 5.75, f"+0x40={m6b2.rf(f6b2+0x40)} bits={m6b2.r(f6b2+0x40,4).hex()}")
    # T6c 推进支：值源≤cand → +0x40←值源 后 fire、尾 +0x40←cand−值源
    fire_log.clear()
    m6c = Machine(GAME)
    f6c = m6c.alloc(0x60)
    dt6c = m6c.alloc(16)
    m6c.wf(dt6c, 1.0)
    m6c.wf(f6c + 0x40, 5.25)
    m6c.wf(f6c + 0x48, 3.0)
    m6c.w(f6c + 0x4C, b"\x00")
    m6c.add_func_hook(0x6F035100, s_fire)
    m6c.add_func_hook(0x6F034F90, s_pop)
    eax6c, _ = m6c.call(0x6F036E70, ecx=dt6c, edx=f6c)
    check(
        "T6c.推进支：+0x40 终值=cand−值源=5.25+1.0−3.0=3.25 位级（先回拨值源 fire，尾写余差）",
        eax6c == 1 and m6c.rf(f6c + 0x40) == 3.25,
        f"eax={eax6c} +0x40={m6c.rf(f6c+0x40)} bits={m6c.r(f6c+0x40,4).hex()}",
    )
    check(
        "T6c.fire 面=FUN_6f035100×2（0x6f036eea 值源推进后＋0x6f036efe 尾公共）＋FUN_6f034f90×1",
        fire_log == ["f100", "f4f90", "f100"],
        f"log={fire_log}",
    )
    emit("    注记：0x6fb59470（推进支绝对值门 ε）值=见 static 摘要 C 组（.rdata 直读）。")

    fails = [n for n, ok in CHECKS if not ok]
    total = len(CHECKS)
    passed = total - len(fails)
    emit("")
    emit(f"── 断言：{passed}/{total} PASS" + (f"；FAIL: {fails}" if fails else " ──"))
    if fails:
        print("\n".join(EMIT_LINES))
        print(f"FAIL={len(fails)}")
        return 1
    return 0


def write_or_check(mode):
    code = run()
    if code != 0:
        return code
    blob = "\n".join(EMIT_LINES) + "\n"
    if mode == "--write":
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(blob)
        print(f"written {SUMMARY_REL} ({len(blob.encode('utf-8'))} bytes) sha256={hashlib.sha256(blob.encode('utf-8')).hexdigest()}")
        return 0
    disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
    same = disk == blob
    print(f"check {SUMMARY_REL}: {'OK' if same else 'MISMATCH'} sha256={hashlib.sha256(blob.encode('utf-8')).hexdigest()}")
    return 0 if same else 1


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) > 1 else ""
    sys.exit(write_or_check(arg if arg in ("--write", "--check") else ""))
