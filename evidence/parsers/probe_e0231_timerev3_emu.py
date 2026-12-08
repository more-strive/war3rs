# -*- coding: utf-8 -*-
"""TIMER-EV3 真字节执行对拍探针（uc_emu32）：静态探针定谳的位级钉值。

用法：
  python -I evidence/parsers/probe_e0231_timerev3_emu.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev3_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev3_emu.py --check  # 校验盘面摘要字节一致

面（与 e0231-timerev3-static.txt 节对应）：
  EM1 软减 0x6f0528b0 返回值语义：eax=&dst（读回惯式的根）＋差值位型。
  EM2 FUN_6f034f90 重基体真跑：node.due←soft_sub(due, 值源)（EV2「node.due←data[0]」勘误钉）、
      data[0] 位型不变、[堆+0x44]++。
  EM3 FUN_6f031fc0 弹根 sift-down 余段真跑：1ulp 相异对按 due 精确分序（位型零漂移）、
      due 相等→序号 tie-break、moving 更小→停不停换。
  EM4 slot3 fire 体 0x6f043b70 四臂真跑：tier-flip 不发火；末层 mod==0→延展 amount=1e-4f
      （eps 钳端到端）；直发周期臂 amount=120.0＋0x6fb59828/30 写站；末层 mod<0→发火＋清零 one-shot。
  EM5 FUN_6f043260 重插原语 eps 钳三向量：amount=max(amount,1e-4f) 位级。
  EM6/EM7 CRT thunk 0x6f001e20/0x6f001bf0：[0x6fbb82d4]=299.0f／[0x6fbb8268]=300.0f 位型。
  EM8 宿主A FUN_6f02eef0 299 分块真跑（t=600→微壳 3 调 dt={299,299,2}）。

零 REA job、零 crates/ 改动、零 War3.exe；FS 序言站按镜像内直跳（SEH 不派发）。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32
from uc_emu32 import Machine

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev3-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def hx(v):
    return f"{v & 0xFFFFFFFF:08x}"


def run():
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("Game.dll SHA-256 基线", sha.startswith("e04d1716603c075e"), sha[:16] + "…")
    emit("== TIMER-EV3 真字节执行对拍（uc_emu32）==")

    # ---------- EM1 软减返回值语义 ----------
    emit("")
    emit("-- EM1 软减 0x6f0528b0：eax=&dst＋差值位型（读回惯式的根）--")
    m1 = Machine(GAME)
    dst1 = m1.alloc(16)
    a1 = m1.alloc(16)
    b1 = m1.alloc(16)
    got1 = []
    for va, vb in ((12.5, 10.0), (5.25, 1.0), (9.9, 10.0)):
        m1.wf(a1, va)
        m1.wf(b1, vb)
        m1.w32(dst1, 0xDEADBEEF)
        eax1, _ = m1.call(0x6F0528B0, args=(b1,), ecx=dst1, edx=a1)
        got1.append((va, vb, eax1, m1.r(dst1, 4).hex()))
        emit(f"    soft_sub({va!r}, {vb!r}): eax={hx(eax1)} dst=&0x{dst1:x} bits={m1.r(dst1,4).hex()}")
    check(
        "EM1.软减返回 eax=&dst（读回惯式根；FUN_6f034f90/宿主A 的 mov eax,[eax]＝读差值非读数据基）",
        all(eax == dst1 for _, _, eax, _ in got1),
        "; ".join(f"({va},{vb})" for va, vb, _, _ in got1),
    )
    check(
        "EM1.差值位型：12.5−10.0=2.5（0x40200000）/5.25−1.0=4.25（0x40880000）逐位精确",
        got1[0][3] == "00002040" and got1[1][3] == "00008840",
        "; ".join(f"{g[3]}" for g in got1[:2]),
    )
    emit(f"    附注 0.3−0.1 bits={got1[2][3]}（软减 f32 域逐段舍入域，jgap-ev 在档精度注记同域）")

    # ---------- EM2 FUN_6f034f90 重基体 ----------
    emit("")
    emit("-- EM2 FUN_6f034f90 重基体：node.due←soft_sub(due, 值源)；data[0] 不变；[堆+0x44]++ --")
    m2 = Machine(GAME)
    heap2 = m2.alloc(0x60)
    data2 = m2.alloc(0x40)
    nA = m2.alloc(0x20)
    nB = m2.alloc(0x20)
    m2.w32(heap2 + 0x10, data2)
    m2.w32(heap2 + 0x20, 3)
    m2.w32(heap2 + 0x44, 100)
    m2.wf(heap2 + 0x48, 10.0)
    m2.w32(data2, 0x41414141)          # data[0] 哨兵位型
    m2.w32(data2 + 4, nA)
    m2.w32(data2 + 8, nB)
    m2.wf(nA + 4, 12.5)
    m2.wf(nB + 4, 9.9)
    m2.call(0x6F034F90, ecx=heap2)
    dueA = m2.r(nA + 4, 4).hex()
    dueB = m2.r(nB + 4, 4).hex()
    emit(f"    nodeA.due 12.5→bits={dueA}（soft_sub(12.5,10.0) 位型预期 00002040）")
    emit(f"    nodeB.due  9.9→bits={dueB}（soft_sub(9.9,10.0) 位型，EM1 自证一致性）")
    emit(f"    data[0] bits={m2.r(data2,4).hex()}（哨兵 41414141 不变）；值源 bits={m2.r(heap2+0x48,4).hex()}"
         f"；[堆+0x44]={m2.r32(heap2+0x44)}（100+1）；count={m2.r32(heap2+0x20)}")
    # EM1 同输入自证：soft_sub(9.9,10.0) 的引擎位型
    m2b = Machine(GAME)
    dst2 = m2b.alloc(16)
    a2 = m2b.alloc(16)
    b2 = m2b.alloc(16)
    m2b.wf(a2, 9.9)
    m2b.wf(b2, 10.0)
    m2b.call(0x6F0528B0, args=(b2,), ecx=dst2, edx=a2)
    soft_99 = m2b.r(dst2, 4).hex()
    emit(f"    soft_sub(9.9,10.0) 引擎直算 bits={soft_99}")
    check(
        "EM2.勘误钉（TIMER-EV2 ②③『node.due←data[0]』读法翻案）：node.due←soft_sub(node.due, 值源)"
        "（12.5→2.5 位级；9.9→与软减引擎直算逐位一致，既非 data[0] 哨兵 41414141 亦非原值 66661e41）；"
        "data[0] 哨兵位型不变；值源不变；[堆+0x44]++；count 不变＝重基体纯标量平移不触堆序",
        dueA == "00002040" and dueB == soft_99 and dueB != "41414141" and dueB != "66661e41"
        and m2.r(data2, 4).hex() == "41414141"
        and m2.r32(heap2 + 0x44) == 101 and m2.r32(heap2 + 0x20) == 3,
        f"data[0] 旧读位型=41414141 未出现",
    )

    # ---------- EM3 FUN_6f031fc0 弹根 sift-down ----------
    emit("")
    emit("-- EM3 弹根 sift-down 余段：1ulp 分序/序号 tie-break/stop 不换 --")
    # 容器视口（pop 的 ecx＝堆+4 域）：+0xc=数据表／+0x1c=计数；0x6f035ae0＝vector-erase 辅助
    # （合成堆上真跑不稳＝按 erase(idx,n) 模型打桩；被测对象＝sift-down 余段真字节）

    def hook_erase(m, ab):
        idx = m.r32(ab)
        n = m.r32(ab + 4)
        ecx = m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        base = m.r32(ecx + 0xC)
        cnt = m.r32(ecx + 0x1C)
        for i in range(idx, cnt - n):
            m.w32(base + 4 * i, m.r32(base + 4 * (i + n)))
        m.w32(ecx + 0x1C, cnt - n)
        return 2, 0

    # 3a 1ulp 相异对（pop 的 ecx=容器视口＝堆+4：+0xc=数据表／+0x1c=计数＝堆+0x10/+0x20 同 dword）
    m3 = Machine(GAME)
    heap3 = m3.alloc(0x60)
    data3 = m3.alloc(0x40)
    nodes3 = [m3.alloc(0x20) for _ in range(4)]
    for k, nd in enumerate(nodes3):
        m3.w32(nd + 0x14, k + 1)  # 序号 1..4
    m3.w32(heap3 + 0xC, data3)
    m3.w32(heap3 + 0x1C, 4)
    m3.add_func_hook(0x6F035AE0, hook_erase)
    m3.w32(data3, 0x42424242)
    for k, nd in enumerate(nodes3):
        m3.w32(data3 + 4 + 4 * k, nd)
    m3.wf(nodes3[0] + 4, 1.0)                       # data[1]=根 due 1.0
    m3.w32(nodes3[1] + 4, 0x3F800001)               # data[2]=1.0+1ulp（位型直装）
    m3.wf(nodes3[2] + 4, 2.0)                       # data[3]=moving due 2.0
    eax3, _ = m3.call(0x6F031FC0, ecx=heap3)
    root3 = m3.r32(data3 + 4)
    pos2 = m3.r32(data3 + 8)
    emit(f"    返 eax={hx(eax3)}（被弹旧根预期 {hx(nodes3[0])}）；count={m3.r32(heap3+0x1C)}"
         f"；data[1]= {hx(root3)} due bits={m3.r(root3+4,4).hex()}；data[2]={hx(pos2)} due bits={m3.r(pos2+4,4).hex()}")
    check(
        "EM3a.1ulp 相异对按 due 精确分序：弹根返旧根位型；1.0+1ulp（0x3F800001）升为根且位型零漂移；"
        "moving(2.0) 落次位",
        eax3 == nodes3[0] and root3 == nodes3[1] and m3.r(root3 + 4, 4).hex() == "0100803f"
        and pos2 == nodes3[2] and m3.r32(heap3 + 0x1C) == 3,
        f"1ulp 位型=0x3F800001 保持",
    )
    # 3b 序号 tie-break（两子 due 相等）
    m3b = Machine(GAME)
    heap3b = m3b.alloc(0x60)
    data3b = m3b.alloc(0x40)
    nb = [m3b.alloc(0x20) for _ in range(4)]
    m3b.w32(heap3b + 0xC, data3b)
    m3b.w32(heap3b + 0x1C, 5)
    m3b.add_func_hook(0x6F035AE0, hook_erase)
    m3b.w32(data3b, 0x43434343)
    for k, nd in enumerate(nb):
        m3b.w32(data3b + 4 + 4 * k, nd)
    m3b.wf(nb[0] + 4, 5.0)      # data[1] 根 due 5.0
    m3b.wf(nb[1] + 4, 3.0)      # data[2] 左子 due 3.0 seq 100
    m3b.w32(nb[1] + 0x14, 100)
    m3b.wf(nb[2] + 4, 3.0)      # data[3] 右子 due 3.0 seq 7
    m3b.w32(nb[2] + 0x14, 7)
    m3b.wf(nb[3] + 4, 9.0)      # data[4] moving due 9.0
    m3b.call(0x6F031FC0, ecx=heap3b)
    root3b = m3b.r32(data3b + 4)
    emit(f"    tie 跑：data[1]={hx(root3b)}（seq100={hx(nb[1])} vs seq7={hx(nb[2])}）"
         f"data[2]={m3b.r32(data3b+8):08x}")
    check(
        "EM3b.due 相等→序号 tie-break（seq7 右子升根、seq100 左子留位）＝test ah,0x44+jnp 相等判别臂",
        root3b == nb[2] and m3b.r32(data3b + 8) == nb[1],
        "",
    )
    # 3c stop 不换（moving 更小）
    m3c = Machine(GAME)
    heap3c = m3c.alloc(0x60)
    data3c = m3c.alloc(0x40)
    nc = [m3c.alloc(0x20) for _ in range(3)]
    m3c.w32(heap3c + 0xC, data3c)
    m3c.w32(heap3c + 0x1C, 4)
    m3c.add_func_hook(0x6F035AE0, hook_erase)
    m3c.w32(data3c, 0x44444444)
    for k, nd in enumerate(nc):
        m3c.w32(data3c + 4 + 4 * k, nd)
    m3c.wf(nc[0] + 4, 5.0)      # data[1] 根 5.0
    m3c.wf(nc[1] + 4, 8.0)      # data[2] 子 8.0
    m3c.wf(nc[2] + 4, 3.0)      # data[3] moving 3.0（count=4；pop 弹根后 moving=data[count-1]）
    m3c.call(0x6F031FC0, ecx=heap3c)
    check(
        "EM3c.moving(3.0)＜子(8.0)→stop 不换（moving 升根、原左子留 data[2]）＝不等臂 comiss+seta 选路",
        m3c.r32(data3c + 4) == nc[2] and m3c.r32(data3c + 8) == nc[1] and m3c.rf(nc[2] + 4) == 3.0,
        f"data[1] due bits={m3c.r(m3c.r32(data3c+4)+4,4).hex()}",
    )

    # ---------- EM4 slot3 fire 体四臂 ----------
    emit("")
    emit("-- EM4 slot3 fire 体 0x6f043b70 四臂真跑（FS 序言站直跳；cookie 全局=0）--")

    def fire_machine():
        mm = Machine(GAME)
        mm.w32(0x6FB6A774, 0)  # /GS cookie 全局=0（体无出口校验，防御性）
        # FS 序言/回填四站直跳（镜像内改 EIP）
        mm.add_site_hook(0x6F043B7A, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043B80))
        mm.add_site_hook(0x6F043B92, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043B98))
        mm.add_site_hook(0x6F043C0F, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043C16))
        mm.add_site_hook(0x6F043CF1, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043CF8))
        fam = mm.alloc(0x60)
        heapA = mm.alloc(0x60)
        heapB = mm.alloc(0x60)
        mm.w32(0x6FBB82BC, fam)
        mm.w32(fam + 0x40, heapA)
        mm.w32(fam + 0x44, heapB)
        for hp in (heapA, heapB):
            mm.wf(hp + 0x40, 0.0)
            mm.w32(hp + 0x50, 9)
            mm.w32(hp + 0x10, mm.alloc(0x40))
            mm.w32(hp + 0x20, 0)
        mm.wf(0x6FBB8324, 120.0)   # 分层档位常量（CRT 运行期值；uc BSS 无预置）
        mm.w32(0x6FB59828, 0x11111111)
        mm.w32(0x6FB59830, 0x22222222)
        return mm, fam, heapA, heapB

    def mm_val(mm, store):
        # 返回可写假节点（alloc 一次复用）
        if not hasattr(mm, "_fake_node"):
            mm._fake_node = mm.alloc(0x20)
        return mm._fake_node

    capA = []
    mmA, famA, heapAA, heapBA = fire_machine()
    mmA.add_func_hook(0x6F043670, lambda m, ab: capA.append("hit") or (5, mm_val(m, capA)))
    extA = mmA.alloc(0x20)
    evtA = mmA.alloc(0x20)
    mmA.w32(evtA + 0x1C, 0x80204)
    mmA.w32(extA + 0x10, 0x10)          # bit4 分层
    mmA.w(extA + 0x14, struct.pack("<HH", 2, 2))  # word14=2 word16=2（--→1≠0 tier-flip）
    mmA.wf(extA + 0x18, 5.0)            # mod（不达）
    nodeA = mmA.alloc(0x20)
    mmA.w32(extA + 0xC, nodeA)
    mmA.call(0x6F043B70, args=(evtA,), ecx=extA)
    emit(f"    臂A tier-flip: 670 调用={len(capA)}；9828={hx(mmA.r32(0x6FB59828))}（哨兵不变）"
         f"9830={hx(mmA.r32(0x6FB59830))}；word16={mmA.r(extA+0x16,2).hex()}（2→1）")
    check(
        "EM4a.tier-flip 臂：word[+0x16]--≠0→直接出口＝零延展零发火零登记（0x6f043670 不调、"
        "0x6fb59828/30 哨兵不变、word16 2→1 位级）",
        len(capA) == 0 and mmA.r32(0x6FB59828) == 0x11111111 and mmA.r32(0x6FB59830) == 0x22222222
        and mmA.r(extA + 0x16, 2) == b"\x01\x00",
        "",
    )

    capB = []
    mmB, famB, heapAB, heapBB = fire_machine()
    fakeB = mmB.alloc(0x20)

    def hook670B(m, ab):
        # 栈参序（双调用站同形）：[ebp+8]=Extended／[ebp+0xc]=&键槽（解引）／[ebp+0x10]=amount（raw）／
        # [ebp+0x14]=&due（解引）／ecx=堆
        capB.append((m.r32(ab), m.r32(m.r32(ab + 4)), m.r32(ab + 8), m.r32(m.r32(ab + 0xC)),
                     m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)))
        return 5, fakeB

    mmB.add_func_hook(0x6F043670, hook670B)
    extB = mmB.alloc(0x20)
    evtB = mmB.alloc(0x20)
    mmB.w32(evtB + 0x1C, 0x80204)
    mmB.w32(extB + 0x10, 0x10)
    mmB.w(extB + 0x14, struct.pack("<HH", 2, 1))   # word16=1（--→0 末层）
    mmB.wf(extB + 0x18, 0.0)                        # mod==0（eps 钳目标位形）
    nodeB = mmB.alloc(0x20)
    mmB.w32(extB + 0xC, nodeB)
    mmB.call(0x6F043B70, args=(evtB,), ecx=extB)
    amountB = capB[0][2] if capB else 0
    newdueB = capB[0][3] if capB else 0
    emit(f"    臂B 末层 mod==0: capture(ext={hx(capB[0][0])},键槽值={hx(capB[0][1])},amount={hx(amountB)},"
         f"new_due bits={hx(newdueB)}，ecx堆={hx(capB[0][4])})")
    check(
        "EM4b.末层 mod==0 臂：延展 amount=eps=1e-4f 位型 38d1b717（eps 钳端到端＝经真 FUN_6f043260 "
        "max(amount,eps)；TIMER-W3『产品承载 0.0 登记面』勘正钉）＋键槽值 0x80204＋ecx=堆A"
        "＋new_due=soft_add(堆钟 0.0,1e-4f)=1e-4f 位型（0+x=x 软核路径）",
        len(capB) == 1 and capB[0][0] == extB and capB[0][1] == 0x80204
        and amountB == 0x38D1B717 and capB[0][4] == heapAB and newdueB == 0x38D1B717,
        f"amount bits={hx(amountB)} new_due bits={hx(newdueB)}",
    )
    check(
        "EM4b2.末层臂余面：ext+0x10 bit4 清（0x10→0）；离队旗 0x10000 落真节点 nodeB；返回假节点"
        "在队旗=0（fun_6f043670 体内职责＝hook 跳过＝0 如实）；[ext+0xc]=假节点位型；堆A 序号++（9→10）",
        mmB.r32(extB + 0x10) == 0 and mmB.r32(nodeB + 0x10) == 0x10000
        and mmB.r32(fakeB + 0x10) == 0
        and mmB.r32(extB + 0xC) == fakeB and mmB.r32(heapAB + 0x50) == 10,
        f"ext旗={mmB.r32(extB+0x10):08x} nodeB旗={mmB.r32(nodeB+0x10):08x} fakeB旗={mmB.r32(fakeB+0x10):08x} "
        f"ext+0xc={hx(mmB.r32(extB+0xC))} 堆A序号={mmB.r32(heapAB+0x50)}",
    )

    capC = []
    mmC, famC, heapAC, heapBC = fire_machine()
    fakeC = mmC.alloc(0x20)
    cap4f0 = []

    def hook670C(m, ab):
        capC.append((m.r32(ab), m.r32(m.r32(ab + 4)), m.r32(ab + 8), m.r32(m.r32(ab + 0xC)),
                     m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)))
        return 5, fakeC

    def hook4f0(m, ab):
        cap4f0.append(m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX))
        return 0, 0

    mmC.add_func_hook(0x6F043670, hook670C)
    mmC.add_func_hook(0x6F0434F0, hook4f0)
    extC = mmC.alloc(0x20)
    ownerC = mmC.alloc(0x20)
    mmC.w32(ownerC + 4, 7)
    evtC = mmC.alloc(0x20)
    mmC.w32(evtC + 0x1C, 0x80204)
    mmC.w32(extC + 0x10, 0x06)       # bit1 周期｜bit2 分层堆选 heapB
    mmC.w(extC + 0x14, struct.pack("<HH", 3, 1))   # N=3；word16（周期臂重装=3）
    mmC.wf(extC + 0x18, 7.0)          # mod（不达）
    nodeC = mmC.alloc(0x20)
    mmC.w32(extC + 0xC, nodeC)
    mmC.w32(extC + 8, ownerC)
    mmC.call(0x6F043B70, args=(evtC,), ecx=extC)
    amountC = capC[0][2] if capC else 0
    newdueC = capC[0][3] if capC else 0
    emit(f"    臂C 直发周期: capture(ext={hx(capC[0][0])},键槽={hx(capC[0][1])},amount={hx(amountC)},"
         f"new_due bits={hx(newdueC)},ecx={hx(capC[0][4])})")
    emit(f"    9828={hx(mmC.r32(0x6FB59828))} 9830={hx(mmC.r32(0x6FB59830))} owner+4={mmC.r32(ownerC+4)}"
         f" word16={mmC.r(extC+0x16,2).hex()} heapB序号={mmC.r32(heapBC+0x50)} nodeC旗={mmC.r32(nodeC+0x10):08x}")
    check(
        "EM4c.直发周期臂：0x6fb59828=键 0x80204／0x6fb59830=Extended 写站位级＋owner 引用计数 inc+dec 净零"
        "（7→8→7）＋延展 amount=120.0f（max(120,eps) cmova 死臂不翻）＋new due=soft_add(heapB 钟 0,120)"
        "=120.0＋序号++（9→10）＋word16 重装=N=3＋nodeC 离队旗 0x10000",
        mmC.r32(0x6FB59828) == 0x80204 and mmC.r32(0x6FB59830) == extC and mmC.r32(ownerC + 4) == 7
        and amountC == fbits(120.0) and newdueC == fbits(120.0)
        and mmC.r32(heapBC + 0x50) == 10 and mmC.r(extC + 0x16, 2) == b"\x03\x00"
        and mmC.r32(nodeC + 0x10) == 0x10000 and len(capC) == 1,
        "",
    )
    check(
        "EM4c2.周期臂不触清零 one-shot（0x6f0434f0 零调用＝test al,2 jne 先行）",
        len(cap4f0) == 0,
        "",
    )

    capD = []
    mmD, famD, heapAD, heapBD = fire_machine()
    cap4f0D = []

    def hook4f0D(m, ab):
        cap4f0D.append(m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX))
        return 0, 0

    def hook670D(m, ab):
        capD.append("hit")
        return 5, 0

    mmD.add_func_hook(0x6F043670, hook670D)
    mmD.add_func_hook(0x6F0434F0, hook4f0D)
    extD = mmD.alloc(0x20)
    ownerD = mmD.alloc(0x20)
    mmD.w32(ownerD + 4, 7)
    evtD = mmD.alloc(0x20)
    mmD.w32(evtD + 0x1C, 0x80204)
    mmD.w32(extD + 0x10, 0x10)
    mmD.w(extD + 0x14, struct.pack("<HH", 2, 1))   # word16=1（--→0 末层）
    mmD.wf(extD + 0x18, -1.0)                       # mod<0→jb 直发
    nodeD = mmD.alloc(0x20)
    mmD.w32(extD + 0xC, nodeD)
    mmD.w32(extD + 8, ownerD)
    mmD.call(0x6F043B70, args=(evtD,), ecx=extD)
    emit(f"    臂D 末层 mod<0: 670 调用={len(capD)}；4f0 调用 ecx={[hex(x) for x in cap4f0D]}"
         f"；9828={hx(mmD.r32(0x6FB59828))} owner+4={mmD.r32(ownerD+4)}")
    check(
        "EM4d.末层 mod<0 臂：comiss jb→直发（无延展：0x6f043670 零调用）＋清零 one-shot 0x6f0434f0"
        "(ecx=Extended)＋9828=键＋owner inc+dec 净零",
        len(capD) == 0 and cap4f0D == [extD] and mmD.r32(0x6FB59828) == 0x80204
        and mmD.r32(ownerD + 4) == 7,
        "",
    )

    # ---------- EM5 FUN_6f043260 eps 钳三向量 ----------
    emit("")
    emit("-- EM5 FUN_6f043260 重插原语 eps 钳三向量（amount=max(amount,1e-4f) 位级）--")
    m5 = Machine(GAME)
    heap5 = m5.alloc(0x60)
    m5.wf(heap5 + 0x40, 50.0)
    m5.w32(heap5 + 0x50, 0)
    fake5 = m5.alloc(0x20)
    cap5 = []

    def hook670_5(m, ab):
        cap5.append((m.r32(ab + 8), m.r32(ab + 0xC), m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)))
        return 5, fake5

    m5.add_func_hook(0x6F043670, hook670_5)
    ext5 = m5.alloc(0x20)
    key5 = m5.alloc(16)
    m5.w32(key5, 0x80204)
    amt5 = m5.alloc(16)
    rows5 = []
    for v, want in ((0.0, 0x38D1B717), (5e-05, 0x38D1B717), (2.0, fbits(2.0))):
        m5.wf(amt5, v)
        m5.call(0x6F043260, args=(ext5, key5, amt5), ecx=heap5)
        got_amt, got_due, _ = cap5[-1]
        rows5.append((v, want, got_amt, got_due))
        emit(f"    amount={v!r}: 传出 amount bits={hx(got_amt)}（预期 {hx(want)}）；"
             f"due bits={m5.r(got_due,4).hex()}（=soft_add(50.0, amount)）")
    check(
        "EM5.钳三向量：0.0→1e-4f（38d1b717）；5e-5→1e-4f（向上钳）；2.0→2.0（不动）＝amount=max(amount,"
        "eps) 位级（TIMER-W3 契约值域钉）",
        [r[2] for r in rows5] == [0x38D1B717, 0x38D1B717, fbits(2.0)],
        "",
    )
    check(
        "EM5.新 due=soft_add(堆钟 50.0, 传出 amount)：52.0 位级精确＋50.0001 域（软核自洽位型在档）",
        m5.r(rows5[2][3], 4).hex() == "00005042",
        f"0.0 臂 due bits={m5.r(rows5[0][3],4).hex()}（50.0⊗1e-4f 软核位型）",
    )
    check(
        "EM5.堆序号三次调用累加（0→3）与 ret 0xc 栈平衡",
        m5.r32(heap5 + 0x50) == 3,
        f"序号={m5.r32(heap5 + 0x50)}",
    )

    # ---------- EM6/EM7 CRT thunk ----------
    emit("")
    emit("-- EM6/EM7 CRT thunk：[0x6fbb82d4]=299.0f／[0x6fbb8268]=300.0f --")
    m6 = Machine(GAME)
    m6.call(0x6F001E20)
    b_d4 = m6.r(0x6FBB82D4, 4).hex()
    emit(f"    thunk 0x6f001e20（edx=0x12b）→[0x6fbb82d4] bits={b_d4}")
    m7 = Machine(GAME)
    m7.call(0x6F001BF0)
    b_68 = m7.r(0x6FBB8268, 4).hex()
    emit(f"    thunk 0x6f001bf0（edx=0x12c）→[0x6fbb8268] bits={b_68}")
    check(
        "EM6.[0x6fbb82d4]=299.0f 位型 0x43958000（宿主A 分层档块 dt＝CRT 初始化链闭合）",
        b_d4 == "00809543",
        "",
    )
    check(
        "EM7.[0x6fbb8268]=300.0f 位型 0x43960000（堆 ctor 值源初装源＝堆+0x48 初值 300.0f）",
        b_68 == "00009643",
        "",
    )

    # ---------- EM8 宿主A 299 分块 ----------
    emit("")
    emit("-- EM8 宿主A FUN_6f02eef0 299 分块真跑（t=600）--")
    m8 = Machine(GAME)
    fam8 = m8.alloc(0x60)
    heap8 = m8.alloc(0x60)
    m8.w32(0x6FBB82BC, fam8)
    m8.w32(fam8 + 0x3C, 0)
    m8.w32(fam8 + 0x44, heap8)
    m8.w32(heap8 + 0x10, m8.alloc(0x40))
    m8.w32(heap8 + 0x20, 0)
    m8.wf(heap8 + 0x40, 0.0)
    m8.wf(heap8 + 0x48, 1e9)     # 值源＞cand＝空转域（步进体已由 EV2 emu 覆盖，本跑只测分块）
    m8.wf(0x6FBB82D4, 299.0)     # 引擎不变量＝CRT thunk 运行期值（BSS 零会使 t−0 死循环）
    m8.wf(heap8 + 0x4C, 0.0)
    shell8 = []

    def hook_shell(m, ab):
        arg_ptr = m.r32(ab)
        shell8.append((m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX), arg_ptr, m.rf(arg_ptr)))
        return 1, 0

    m8.add_func_hook(0x6F0325C0, hook_shell)          # 步进微壳（链到 0x6f036e70 全跳过）
    m8.add_func_hook(0x6F032600, lambda m, ab: (1, 0))  # RNG 两件套 no-op
    m8.add_func_hook(0x6F0325E0, lambda m, ab: (1, 0))
    t8 = m8.alloc(16)
    m8.wf(t8, 600.0)
    m8.call(0x6F02EEF0, ecx=t8)
    dts = [v for _, _, v in shell8]
    ptrs = [hex(p) for _, p, _ in shell8]
    ecxs = [hex(c) for c, _, _ in shell8]
    emit(f"    微壳调用 {len(shell8)} 次: dt={dts}；&dt={ptrs}；ecx={ecxs}（&0x6fbb82d4={hex(0x6FBB82D4)}）")
    check(
        "EM8.宿主A 299 分块位级：t=600→微壳恰 3 调（块臂两调 &dt=&0x6fbb82d4＝dt 299.0/299.0＋尾步进 "
        "&dt=&局部 t8＝dt 2.0；ecx=heap8 三调）＝while t>299 分块＋尾步进(&t) 全形",
        len(shell8) == 3 and dts == [299.0, 299.0, 2.0]
        and shell8[0][0] == heap8 and shell8[2][0] == heap8
        and shell8[0][1] == 0x6FBB82D4 and shell8[1][1] == 0x6FBB82D4
        and 0x00100000 <= shell8[2][1] < 0x00200000 and shell8[2][2] == 2.0,
        f"&dt 序={ptrs} ecx 序={ecxs}",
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
