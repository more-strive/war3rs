# -*- coding: utf-8 -*-
"""JGAP-EV 真字节执行对拍探针（uc_emu32）：静态转录的式子逐条真字节验证。

用法：
  python -I evidence/parsers/probe_jgap_ev_emu.py          # 打印并自检
  python -I evidence/parsers/probe_jgap_ev_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_jgap_ev_emu.py --check  # 校验盘面摘要字节一致

面（与 jgap-ev-static.txt 节对应）：
  E1/E2 Q3 elapsed 链：FUN_6f2148d0 运行支（CAgentTimer vt+0x1c 真链＋真软浮点减 0x6f0528b0）
        与暂停支（FUN_6f215560 桩）——timeout/due/now 三向量位级钉值。
  E3/E4 Q2 DestroyTrigger 壳：null 静默返 0；命中→slot23 共享体 0x6f0385d0 真链派发
        （FUN_6f1d1410/FUN_6f037350/FUN_6f10a830 三桩——壳与派发体保真）。
  E5    Q2 TriggerClearActions 壳→FUN_6f278dc0 真体：1 节点链引用计数释放对＋free 实参序
        （FUN_6f1205ce 桩建模「deleting-dtor 摘链」写 [trig+0x44]=0）。
  E6    Q4 FUN_6f67b5b0：同主快路零副作用；跨主 food 退还/计入（neg 实参位级）＋终写 [unit+0x58]。
  E7    Q8 VersionSupported 初始化 FUN_6f029960 真循环：version=0/1/2 三跑表值位级钉值
        （FUN_6f313340 桩供 version；FUN_6f1205ce 桩收尾）。
  E8    Q6 FUN_6f6608c0 掩码走查与 FUN_6f893810 门极性（FUN_6f044150 桩）。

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

SUMMARY_REL = os.path.join("evidence", "summaries", "jgap-ev-emu.txt")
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


def run():
    emit("== JGAP-EV 真字节执行对拍（uc_emu32 10/10 自检通过后运行）==")

    # ---------- E1/E2 Q3 elapsed 链 ----------
    emit("")
    emit("-- E1 FUN_6f2148d0 运行支（真链：vt+0x1c→真软浮点减）--")
    m = Machine(GAME)
    trig = m.alloc(0x80)
    out = m.alloc(16)
    node = m.alloc(0x20)
    tstr = m.alloc(0x80)
    TIMEOUT, DUE, NOW = 10.0, 12.5, 5.25
    m.wf(trig + 0x48, TIMEOUT)
    m.w32(trig + 0x24, 0x6F95254C)  # CAgentTimer vt（真表）
    m.w32(trig + 0x30, node)  # CTimerWar3+0x30 = CAgentTimer+0xc = node ptr
    m.wf(node + 4, DUE)
    m.wf(node + 8, TIMEOUT)
    m.w32(node + 0xC, tstr)
    m.wf(tstr + 0x40, NOW)
    eax, _ = m.call(0x6F2148D0, args=(out,), ecx=trig)
    got = m.rf(out)
    check("E1.返 EAX=out 指针", eax == out, hex(eax))
    check("E1.elapsed=timeout−remaining 位级", struct.pack("<f", got) == struct.pack("<f", 2.75), f"{got!r}")
    m.wf(trig + 0x48, 0.3)
    m.wf(node + 4, 0.7)
    m.wf(node + 8, 0.3)
    m.wf(tstr + 0x40, 0.1)
    m.call(0x6F2148D0, args=(out,), ecx=trig)
    got2 = m.rf(out)
    # 首跑预期（双精度朴素算术 −0.30000001192092896=0xBD99999A）被真字节推翻：
    # 软浮点减的真值=−0.2999999523162842（0xBD999998）——f32 逐段舍入的真实行为，按引擎钉值。
    check("E1.精度向量 0.3−(0.7−0.1) 位级（软浮点真值）", m.r(out, 4) == bytes.fromhex("989999be"), f"{got2!r} bits={m.r(out,4).hex()}")
    emit("    E1b 修正注记：朴素双精度预期 −0.30000001192092896(0xBD99999A)≠引擎真值 −0.2999999523162842")
    emit("    (0xBD999998)——0x6f0528b0 软浮点减在 f32 域逐段舍入，落码侧不得以 f64 朴素算术造预期值。")

    emit("-- E2 FUN_6f2148d0 暂停支（FUN_6f215560 桩供 remaining）--")
    m2 = Machine(GAME)
    trig2 = m2.alloc(0x80)
    out2 = m2.alloc(16)
    m2.wf(trig2 + 0x48, 10.0)
    m2.w32(trig2 + 0x24, 0x6F95254C)
    m2.w32(trig2 + 0x30, 0)  # node=0 → 暂停/未启动支

    def s215560(mm, ab):
        mm.wf(ab, 4.25)
        return (1, ab)  # 返 EAX=出参指针（调用方 [eax] 取 remaining 位型）

    m2.add_func_hook(0x6F215560, s215560)
    m2.call(0x6F2148D0, args=(out2,), ecx=trig2)
    got3 = m2.rf(out2)
    check("E2.暂停支 elapsed=timeout−remaining=5.75 位级", struct.pack("<f", got3) == struct.pack("<f", 5.75), f"{got3!r}")

    # ---------- E3/E4 Q2 DestroyTrigger 壳 ----------
    emit("")
    emit("-- E3 DestroyTrigger null 句柄：静默返 --")
    m3 = Machine(GAME)
    m3.add_func_hook(0x6F1D1410, lambda mm, ab: (0, 0))  # 解析桩返 null（resolver 体在库 e0251/e0253，壳为被测体）
    eax3, _ = m3.call(0x6F1DF7D0, args=(0x5A5A0000,))
    check("E3.null→EAX=0 静默返", eax3 == 0, hex(eax3))

    emit("-- E4 DestroyTrigger 命中：真壳→真 slot23 派发链 --")
    m4 = Machine(GAME)
    obj = m4.alloc(0x20)
    bucket = m4.alloc(0x40)
    m4.w32(obj, 0x6F975340)  # CTriggerWar3 真表（slot23=0x6f0385d0）
    m4.w32(obj + 0xC, 0x1234)  # 桶 idx 域
    m4.w32(obj + 0x10, 0x2B61676C)  # 桶 tag 域
    m4.w32(bucket + 0xC, 0x2B61676C)  # 'lga+'
    m4.w32(bucket + 0x20, 0)  # 无未决请求
    fired = {"1410": 0, "350": 0, "a830": 0, "ecx": None}

    def s1410(mm, ab):
        fired["1410"] += 1
        return (0, obj)

    def s350(mm, ab):
        fired["350"] += 1
        return (0, bucket)

    def sa830(mm, ab):
        fired["a830"] += 1
        fired["ecx"] = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        return (0, 0)

    m4.add_func_hook(0x6F1D1410, s1410)  # 解析桩（壳与槽23 体保真）
    m4.add_func_hook(0x6F037350, s350)  # 代理桶查桩（resolver 与 slot23 各命中一次）
    m4.add_func_hook(0x6F10A830, sa830)  # PrRelation 真体入口桩
    m4.call(0x6F1DF7D0, args=(0x5A5A0000,))
    check("E4.解析桩命中", fired["1410"] == 1)
    check("E4.槽23 体代理桶查命中", fired["350"] == 1)
    check("E4.派发进 PrRelation 真体入口", fired["a830"] == 1)
    check("E4.ECX=合成桶", fired["ecx"] == bucket, hex(fired["ecx"] or 0))

    # ---------- E5 Q2 TriggerClearActions → FUN_6f278dc0 真体 ----------
    emit("")
    emit("-- E5 TriggerClearActions 壳→清动作链真体（1 节点链）--")
    m5 = Machine(GAME)
    trig5 = m5.alloc(0x60)
    pay = m5.alloc(0x10)  # CTriggerAction 载荷 {+0 vt, +4 rc}
    nd = m5.alloc(0x10)  # 链节点 {+0 next, +4 prev_enc, +8 payload}
    m5.w32(nd, 0)  # 单节点：next=0
    m5.w32(nd + 4, 0)
    m5.w32(nd + 8, pay)
    vt5pay = m5.alloc(0x10)
    m5.w32(vt5pay, 0x6F038B90)  # 载荷 vt[0]=0x6f038b90（真实 ret 体）——以 func hook 记「析构」
    m5.w32(pay, vt5pay)
    m5.w32(pay + 4, 1)  # rc=1 → 析构应触发
    m5.w32(trig5 + 0x44, nd)
    rec = {"dtor": 0, "free_args": None}

    def s_dtor(mm, ab):
        rec["dtor"] += 1
        return (0, 0)

    def s_free(mm, ab):
        rec["free_args"] = mm.r32(ab, 4)
        mm.w32(trig5 + 0x44, 0)  # deleting-dtor 摘链建模（真体沿留）
        return (4, 0)

    m5.add_func_hook(0x6F038B90, s_dtor)
    m5.add_func_hook(0x6F1205CE, s_free)

    def s1410b(mm, ab):
        return (0, trig5)

    m5.add_func_hook(0x6F1D1410, s1410b)
    nop_fs(m5, 0x6F278DC0, 0x120)
    m5.call(0x6F1F90A0, args=(0x5A5B0000,))
    check("E5.载荷 rc 1→0 析构恰一次", rec["dtor"] == 1, str(rec["dtor"]))
    check("E5.free 实参序=(node,0x6fb887e8,-2,0)", rec["free_args"] == [nd, 0x6FB887E8, 0xFFFFFFFE, 0], [hex(x) for x in (rec["free_args"] or [])])
    check("E5.链头清零→循环退出", m5.r32(trig5 + 0x44) == 0)
    check("E5.节点载荷槽清零（[nd+8]=0 幂等写）", m5.r32(nd + 8) == 0)

    # ---------- E6 Q4 FUN_6f67b5b0 ----------
    emit("")
    emit("-- E6 FUN_6f67b5b0 owner 写原语 --")

    def mk_owner_machine():
        mm = Machine(GAME)
        unit = mm.alloc(0x300)
        oldp = mm.alloc(0x400)
        newp = mm.alloc(0x400)
        calls = []
        host = mm.alloc(0x100)
        mm.w32(0x6FBE4238, host)  # 会话 host 全局（[host+0x28] 本机槽 u16 读域）
        uvt = mm.alloc(0x100)
        mm.w32(unit, uvt)
        for sl in (0x10, 0x98, 0xB4, 0x194, 0x1CC):
            mm.w32(uvt + sl, 0x6F038B90)  # unit vt 虚槽桩位（真 ret 体+hook）
        cellA = mm.alloc(8)
        mm.wf(cellA, 1.0)

        # FUN_6f1c3330 桩按槽返回对象：0x11→oldp、0x22→newp
        def s3330(m_, ab):
            slot = m_.r32(ab)
            return (1, oldp if slot == 0x11 else newp)

        def s_dac0(m_, ab):  # FUN_6f23dac0(ecx=player, food) ret 4 → argc=1
            calls.append(("dac0", m_.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX), m_.r32(ab)))
            return (1, 0)

        # argc 全表按真体 ret N/4 批测值（errata：误设 argc 会错位弹栈）
        for a, fn in [
            (0x6F1C3200, lambda m_, ab: (0, 0x1111)),
            (0x6F1C3330, s3330),
            (0x6F03F7A0, lambda m_, ab: (1, 0)),
            (0x6F673200, lambda m_, ab: (1, 0x2222)),
            (0x6F662BF0, lambda m_, ab: (3, 0)),
            (0x6F656750, lambda m_, ab: (0, 0)),
            (0x6F23E630, lambda m_, ab: (2, 0)),
            (0x6F249350, lambda m_, ab: (1, 0)),
            (0x6F24D520, lambda m_, ab: (2, 0)),
            (0x6F23DDD0, lambda m_, ab: (2, 0)),
            (0x6F61BE20, lambda m_, ab: (0, 0x3333)),
            (0x6F46F440, lambda m_, ab: (5, 0)),
            (0x6F662900, lambda m_, ab: (0, 2)),  # 食物量 2
            (0x6F662960, lambda m_, ab: (0, 3)),  # 食物量 3
            (0x6F23DAC0, s_dac0),
            (0x6F039860, lambda m_, ab: (0, 0)),  # 掩码读 0
            (0x6F039900, lambda m_, ab: (1, 0)),
            (0x6F6AD4E0, lambda m_, ab: (0, 0)),
            (0x6F67FF30, lambda m_, ab: (1, 0)),
            (0x6F680380, lambda m_, ab: (1, 0)),
            (0x6F64D6F0, lambda m_, ab: (1, cellA)),
            (0x6F64D660, lambda m_, ab: (1, cellA)),
            (0x6F66B670, lambda m_, ab: (1, 0)),
            (0x6F03EE00, lambda m_, ab: (1, 0)),
            (0x6F03F620, lambda m_, ab: (1, 0)),
            (0x6F676620, lambda m_, ab: (0, 0)),
            (0x6F6AA8E0, lambda m_, ab: (0, 0)),
            (0x6F653170, lambda m_, ab: (1, 0)),
            (0x6F1CCF30, lambda m_, ab: (2, 0)),
            (0x6F038B90, lambda m_, ab: (0, 0)),
            (0x6F2412C0, lambda m_, ab: (0, 0)),
            (0x6F272C50, lambda m_, ab: (1, 0)),
            (0x6F358AF0, lambda m_, ab: (0, 0)),
            (0x6F358C10, lambda m_, ab: (0, 0)),
            (0x6F358C30, lambda m_, ab: (1, 0)),
            (0x6F3593D0, lambda m_, ab: (0, 0)),
            (0x6F3598E0, lambda m_, ab: (0, 0)),
            (0x6F633980, lambda m_, ab: (0, 0)),
            (0x6F6374A0, lambda m_, ab: (0, 0)),
            (0x6F65DCD0, lambda m_, ab: (1, 0)),
            (0x6F6608C0, lambda m_, ab: (1, 0)),
            (0x6F668E40, lambda m_, ab: (0, 0)),
            (0x6F66E5F0, lambda m_, ab: (0, 0)),
            (0x6F66EA60, lambda m_, ab: (1, 0)),
            (0x6F676610, lambda m_, ab: (1, 0)),
            (0x6F676670, lambda m_, ab: (0, 0)),
            (0x6F6781A0, lambda m_, ab: (1, 0)),
            (0x6F67FA80, lambda m_, ab: (1, 0)),
            (0x6F67FB00, lambda m_, ab: (0, 0)),
            (0x6F6A1230, lambda m_, ab: (1, 0)),
            (0x6F88E130, lambda m_, ab: (0, 0)),
        ]:
            mm.add_func_hook(a, fn)
        return mm, unit, oldp, newp, calls

    # E6a 同主快路
    mm, unit, oldp, newp, calls = mk_owner_machine()
    nop_fs(mm, 0x6F67B5B0, 0x560)
    mmm = mm
    mmm.w32(unit + 0x58, 0x11)
    mmm.call(0x6F67B5B0, args=(0x11, 0, 1), ecx=unit)
    dac = [c for c in calls if c[0] == "dac0"]
    check("E6a.同主快路零人口调用", not dac, str(dac))
    check("E6a.同主快路 [unit+0x58] 保持", mmm.r32(unit + 0x58) == 0x11)

    # E6b 跨主 food 转移
    mm, unit, oldp, newp, calls = mk_owner_machine()
    nop_fs(mm, 0x6F67B5B0, 0x560)
    mm.w32(unit + 0x58, 0x11)
    mm.w32(unit + 0x64, 0x300)  # bit0x200 计人口退 + bit0x100 新主计入
    mm.call(0x6F67B5B0, args=(0x22, 0, 1), ecx=unit)
    dac = [c for c in calls if c[0] == "dac0"]
    check("E6b.人口对两次（旧退新计）", len(dac) == 2, str([(hex(a) if isinstance(a, int) else a) for c in dac for a in c[1:]]))
    check("E6b.旧主 food=-3 位级（ecx=oldp）", len(dac) >= 1 and dac[0][1] == oldp and struct.pack("<I", dac[0][2] & 0xFFFFFFFF) == struct.pack("<i", -3), str([(hex(x) if isinstance(x, int) else x) for x in dac[0][1:]]) if dac else "")
    check("E6b.新主 food=+3（ecx=newp）", len(dac) > 1 and dac[1][1] == newp and dac[1][2] == 3, str([(hex(x) if isinstance(x, int) else x) for x in dac[1][1:]]) if len(dac) > 1 else "")
    check("E6b.终写 [unit+0x58]=0x22", mm.r32(unit + 0x58) == 0x22)

    # ---------- E7 Q8 VersionSupported 初始化 ----------
    emit("")
    emit("-- E7 FUN_6f029960 写站算术真字节（0x6f029a2a..0x6f029a3e 段直驱；sbb/inc 幂语＋写门）--")
    emit("    静态读法：写站门序=记录命中(FUN_6f1206dc)→esi<[ebp-0x60](version) 门 jae 跳过→版本串解析匹配门")
    emit("    （FUN_6f0545c0 真解析 vs [0x6fb592d8] 三元）→写 [esi*4+0x6fbb80e0]=(version≥[esi*4+0x6fb592c8]) sbb/inc。")
    emit("    本段直驱=绕 Storm 依赖壳（FUN_6f313340/FUN_6f1206dc），算术与写门以真字节执行。")
    tab = 0x6FBB80E0

    def run_write_site(version, esi_val):
        mm = Machine(GAME)
        mm.w32(tab, 0xDEAD, 0xBEEF)  # 毒化
        esp = uc_emu32.STACK_TOP - 0x200
        ebp = esp + 0x100
        mm.w32(ebp - 0x60, version)
        mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_ESP, esp)
        mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_EBP, ebp)
        mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_ESI, esi_val)
        mm.mu.emu_start(0x6F029A2A, 0x6F029A3E)
        return mm.r32(tab, 2)

    c00 = run_write_site(0, 0)
    c10 = run_write_site(1, 0)
    c11 = run_write_site(1, 1)
    c21 = run_write_site(2, 1)
    check("E7.v=0,esi=0 → 写 0（0≥1 假）", c00[0] == 0 and c00[1] == 0xBEEF, str([hex(x) for x in c00]))
    check("E7.v=1,esi=0 → 写 1（1≥1 真）", c10[0] == 1, str([hex(x) for x in c10]))
    check("E7.v=1,esi=1 → 写 0（1≥2 假）", c11[1] == 0, str([hex(x) for x in c11]))
    check("E7.v=2,esi=1 → 写 1（2≥2 真）", c21[1] == 1, str([hex(x) for x in c21]))
    # esi<version 写门（0x6f0299e4 jae）：v=1,esi=1 → 不写
    mm = Machine(GAME)
    mm.w32(tab, 0xDEAD, 0xBEEF)
    esp = uc_emu32.STACK_TOP - 0x200
    ebp = esp + 0x100
    mm.w32(ebp - 0x60, 1)
    mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_ESP, esp)
    mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_EBP, ebp)
    mm.mu.reg_write(uc_emu32.xr.UC_X86_REG_ESI, 1)
    mm.mu.emu_start(0x6F0299E4, 0x6F029A3E)
    g1 = mm.r32(tab, 2)
    check("E7.写门 v=1,esi=1 → jae 跳写（表保持毒化）", g1 == [0xDEAD, 0xBEEF], str([hex(x) for x in g1]))
    emit("    定谳：表[0x6fbb80e0][i]=(version≥阈值[i])，阈值表=[1,2]（0x6fb592c8 静态）；写门=esi<version——")
    emit("    version=0（RoC）循环全跳写=表保持未初始化；version=1（TFT）仅写 table[0]=1（table[1] 保持 BSS）——")
    emit("    VersionSupported(1) 运行期返 BSS 值（静态镜像 0=假）＝版本号<表项数的槽位恒不可达。")

    # ---------- E8 Q6 AI guard ----------
    emit("")
    emit("-- E8 FUN_6f6608c0 掩码走查 + FUN_6f893810 门极性 --")
    m8 = Machine(GAME)
    u8 = m8.alloc(0x300)
    it8 = m8.alloc(0x80)
    m8.w32(u8 + 0x1DC, 0x0000FFFF)
    m8.w32(u8 + 0x1E0, 0x0000FFFF)  # 对=非全 1
    m8.w32(it8 + 0x3C, 0)  # ≤0 → or [item+0x20],2 + vt+0xc8
    m8.w32(it8 + 0x20, 0)
    vt8 = m8.alloc(0x100)
    m8.w32(vt8 + 0xC8, 0x6F038B90)  # 真实 ret 体（以 hook 记录）
    m8.w32(it8, vt8)
    seq = {"walk": 0, "vtc8": 0}

    def s044150(mm, ab):
        seq["walk"] += 1
        if seq["walk"] == 1:
            return (0, it8)
        return (0, 0)

    def s_c8(mm, ab):
        seq["vtc8"] += 1
        return (0, 0)

    m8.add_func_hook(0x6F044150, s044150)
    m8.add_func_hook(0x6F038B90, s_c8)
    m8.call(0x6F6608C0, args=(1,), ecx=u8)
    check("E8.flag≠0 支：迭代原语命中→item 返回", seq["walk"] >= 1)
    check("E8.[item+0x3c]≤0 → 旗 or 2 + vt+0xc8 调", seq["vtc8"] == 1 and m8.r32(it8 + 0x20) == 2)
    check("E8.写后旗=2", m8.r32(it8 + 0x20) == 2)

    # 6f893810 门极性：+0x2d4 对全 1（空）→ 0x6f89ea30 不调
    m9 = Machine(GAME)
    u9 = m9.alloc(0x300)
    pl9 = m9.alloc(0x400)
    m9.w32(u9, 0x6F975340)  # 任意真表；vt+0xec 槽桩化
    vt9 = m9.alloc(0x100)
    m9.w32(u9, vt9)
    m9.w32(vt9 + 0xEC, 0x6F038B90)  # owner getter 桩位（hook 记录返 0x11）

    def s_own(mm, ab):
        return (0, 0x11)

    def s_1c3330b(mm, ab):
        return (1, pl9)

    def s_044150b(mm, ab):
        return (0, 0)  # 掩码对全 1 → 迭代器不达（门前退）

    hits = {"ea30": 0, "aa520": 0, "98f0": 0}

    m9.add_func_hook(0x6F038B90, s_own)
    m9.add_func_hook(0x6F1C3330, s_1c3330b)
    m9.add_func_hook(0x6F044150, s_044150b)
    m9.add_func_hook(0x6F6698F0, lambda mm, ab: (hits.__setitem__("98f0", hits["98f0"] + 1), (0, 0x5A5A))[1])
    m9.add_func_hook(0x6F89EA30, lambda mm, ab: (hits.__setitem__("ea30", hits["ea30"] + 1), (1, 0))[1])
    m9.add_func_hook(0x6F8AA520, lambda mm, ab: (hits.__setitem__("aa520", hits["aa520"] + 1), (1, 0))[1])
    m9.w32(pl9 + 0x2D4, 0xFFFFFFFF)
    m9.w32(pl9 + 0x2D8, 0xFFFFFFFF)  # 对全 1 = 空守卫域
    m9.call(0x6F893810, ecx=u9)
    check("E9a.守卫域空（对全 1）→ 0x6f89ea30 不调", hits["ea30"] == 0)
    check("E9a.FUN_6f6698f0(unit) 仍命中", hits["98f0"] == 1)

    m10 = Machine(GAME)
    u10 = m10.alloc(0x300)
    pl10 = m10.alloc(0x400)
    g10 = m10.alloc(0x80)
    g10b = m10.alloc(0x80)
    m10.w32(g10b + 0x30, 0x00FF00FF)
    m10.w32(g10b + 0x34, 0x00FF00FF)  # 对≠全 1 → 走 FUN_6f044150 第二取
    vt10 = m10.alloc(0x100)
    m10.w32(u10, vt10)
    m10.w32(vt10 + 0xEC, 0x6F038B90)
    m10.w32(pl10 + 0x2D4, 0x00FF00FF)
    m10.w32(pl10 + 0x2D8, 0x00FF00FF)  # 非全 1
    m10.add_func_hook(0x6F038B90, s_own)
    m10.add_func_hook(0x6F1C3330, lambda mm, ab: (1, pl10))

    def s_044150c(mm, ab):
        s_044150c.n += 1
        return (0, {1: g10, 2: g10b}.get(s_044150c.n, 0))

    s_044150c.n = 0
    h2 = {"ea30": 0, "aa520": 0}
    m10.add_func_hook(0x6F044150, s_044150c)
    m10.add_func_hook(0x6F6698F0, lambda mm, ab: (0, g10))
    m10.add_func_hook(0x6F89EA30, lambda mm, ab: (h2.__setitem__("ea30", h2["ea30"] + 1), (1, 0))[1])
    m10.add_func_hook(0x6F8AA520, lambda mm, ab: (h2.__setitem__("aa520", h2["aa520"] + 1), (1, 0))[1])
    m10.call(0x6F893810, ecx=u10)
    check("E9b.守卫域非空 → 0x6f89ea30(guard,unit) 调", h2["ea30"] == 1)
    check("E9b.第二实体门后 0x6f8aa520 调", h2["aa520"] == 1)

    # ---------- 汇总 ----------
    emit("")
    fails = [n for n, ok in CHECKS if not ok]
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={len(CHECKS)-len(fails)} FAIL={len(fails)} --")
    return fails


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    fails = run()
    out_text = "\n".join(EMIT_LINES) + "\n"
    if mode == "--write":
        assert not fails, f"refuse --write with FAIL={fails}"
        with open(SUMMARY_REL, "wb") as f:
            f.write(out_text.encode("utf-8"))
        out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_REL} ({len(out_text.encode('utf-8'))} B) sha256={out_sha} PASS={len(CHECKS)} FAIL=0")
    elif mode == "--check":
        want = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
        try:
            got = hashlib.sha256(open(SUMMARY_REL, "rb").read()).hexdigest()
        except FileNotFoundError:
            got = "<missing>"
        status = "OK" if want == got else "MISMATCH"
        print(f"CHECK {SUMMARY_REL}: {status}")
        sys.exit(0 if want == got else 1)
    else:
        print(out_text)
        print(f"PASS={len(CHECKS)-len(fails)} FAIL={len(fails)}")
        sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
