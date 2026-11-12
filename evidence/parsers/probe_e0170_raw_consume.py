#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e0170_raw_consume.py v1 — E-0170 raw 消费断言（取证窗丁，2026-11-12）
# 消费: out-*e0170[a-c]*（本刀 3 份）+ 只读互证 e164a/b（E-0164 窗产出）
# 断言面: subject 钉 Game.dll e04d1716 + D1 建柄链寄存器/到期 thunk 消费/键池/slot3 fire 面
import hashlib, json, sys

RAW = {
    "a": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112015221-e0170a-timer-dlg-increment-rcak.json",
    "b": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112015630-e0170b-arm-slots-round2-wnky.json",
    "c": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112020013-e0170c-expiry-thunk-f7rs.json",
    "e164a": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112012627-e164a-residual-final-wo0e.json",
    "e164b": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112013244-e164b-pump-and-installer-8jkc.json",
    "e164c": r"D:\code\GameCode\war3rs\evidence\raw\out-20261112013513-e164c-dispatch-final-p5dw.json",
}
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
checks = [0]

def ok(cond, label, extra=""):
    assert cond, "FAIL: " + label
    checks[0] += 1
    print("[PASS] " + label + ((" " + str(extra)) if extra else ""))

def load(key):
    p = RAW[key]
    print("raw[%s] sha256=%s" % (key, hashlib.sha256(open(p, "rb").read()).hexdigest()))
    return json.load(open(p, encoding="utf-8"))

def call(d, tool, sel):
    for r in d["results"]:
        if r["call"]["tool"] == tool and r["call"]["args"].get("procedure") == sel:
            inner = json.loads(r["result"]["content"][0]["text"])
            assert inner["subject"]["digest"]["sha256"] == EXPECT_SHA, "subject mismatch"
            nr = inner.get("normalized_result")
            if isinstance(nr, str):
                try: nr = json.loads(nr)
                except Exception: pass
            return nr
    raise KeyError(tool + " " + sel)

da, db, dc = load("a"), load("b"), load("c")

# ── D1 建柄链寄存器（asm 级；布防体 asm 在 b 轮 raw）──
arm_asm = call(db, "procedure_assembly", "0x6f7c0480")
arm = arm_asm if isinstance(arm_asm, str) else arm_asm.get("assembly", "")
ok("MOV EDX, ESI" in arm and "MOV ECX, 0x6f7c0560" in arm, "D1 布防体 EDX=CEventTimer(ESI)/ECX=到期thunk 0x6f7c0560")
ok("CALL 0x6f057d50" in arm, "D1 布防体→建柄包装 0x6f057d50")
ok("RET 0x10" in arm, "D1 布防体 cdecl 4 栈参（delay/tag/obj/param）")
ok("[ESI + 0x14], 0x0" in arm and "CALL 0x6f7c0420" in arm, "D1 布防体先拆旧柄（+0x14 门）")
ok("0x6f950d84" in arm, "D1 布防体过零延迟门（COMISS 0.0）")
ok("MOV dword ptr [ESI + 0x14], EAX" in arm and "[ESI + 0xc]" in arm and "[ESI + 0x8]" in arm and "[ESI + 0x18]" in arm,
   "D1 布防体尾写五字段（柄/param/obj/tag）")

bld = call(da, "procedure_assembly", "0x6f057d50")
bld = bld if isinstance(bld, str) else bld.get("assembly", "")
ok("MOV dword ptr [EBP + -0x8], ECX" in bld and "MOV dword ptr [EBP + -0x4], EDX" in bld, "D1 建柄包装保存 thunk(ECX)/CEventTimer(EDX)")
ok("MOV EDX, dword ptr [EBP + -0x8]" in bld, "D1 建柄包装转发 EDX=[EBP-8]=thunk 0x6f7c0560（E-0164 未决①闭合）")
ok("PUSH dword ptr [EBP + -0x4]" in bld and "CALL 0x6f060690" in bld, "D1 建柄包装压 param_2=CEventTimer→6f060690")
ok("0x6fbb8888" in bld and "0x6fbb8820" in bld, "D1 建柄包装 DAT_6fbb8888 sink 桶走查（E-0121 锚）")
ok("CALL 0x6f04efb0" in bld, "D1 键源=0x6f04efb0（线程槽键）")

# ── D1 泵分发寄存器（asm）──
pump = call(da, "procedure_assembly", "0x6f0603b0")
pump = pump if isinstance(pump, str) else pump.get("assembly", "")
ok("CALL EBX" in pump and "MOV EDX, dword ptr [EBP + -0x18]" in pump and "LEA ECX, [EBP + -0xc]" in pump,
   "D1 泵形A分发=CALL [项+0x18] 且 ECX=&延迟秒副本/EDX=[项+0x1c]（E-0162 未决②终形）")
ok("CALL dword ptr [EBP + -0x24]" in pump, "D1 泵形B分发=CALL [项+0x20]（四参形态）")
ok("CALL 0x6f154d30" in pump, "D1 泵取当前 tick（0x6f154d30=GetTickCount 包装）")
ok("CALL 0x6f0602d0" in pump and "CALL 0x6f05f290" in pump, "D1 泵弹出=RemoveAt(0)+键回收 0x6f0602d0")
pump_callers = call(da, "procedure_callers", "0x6f0603b0")
ok(pump_callers == ["0x6f05f710"], "D1 主泵唯一调用方=0x6f05f710（E-0164 未决②泵宿主修正：非 0x6f2b4fd0）", pump_callers)

# ── D1 键池/到期基准 ──
kalloc = call(dc, "procedure_pseudo_code", "0x6f060130")
ks = kalloc if isinstance(kalloc, str) else kalloc.get("pseudo_code", "")
ok("in_ECX[5]" in ks and "in_ECX[6]" in ks, "D1 键分配体=空闲栈 pop（[+0x14] 计数/[+0x18] 数组）")
ok("memset" in ks, "D1 键分配体空栈时自增+memset（键号单调递增）")
ftol = call(db, "procedure_pseudo_code", "0x6f7712e0")
fs = ftol if isinstance(ftol, str) else ftol.get("pseudo_code", "")
ok("in_XMM0_Da" in fs, "D1 FUN_6f7712e0=ftol(float→整数) helper（XMM0 传参，6f060690 到期=now+ftol(delay_ms) 语义修复）")

# ── D3 CBattleNetPatchDialog 主表覆写槽 ──
s3 = call(db, "procedure_pseudo_code", "0x6f0ac020")
s3 = s3 if isinstance(s3, str) else s3.get("pseudo_code", "")
ok("0x40120064" in s3 and "0x40120065" in s3, "D3 slot3=0x6f0ac020 对话框事件分发（键族 0x40120064/65）")
ok("FUN_6f0abfc0" in s3 and "FUN_6f0abf80" in s3, "D3 slot3 双 case 体=0x6f0abfc0/0x6f0abf80")
c64 = call(dc, "procedure_pseudo_code", "0x6f0abfc0")
c64 = c64 if isinstance(c64, str) else c64.get("pseudo_code", "")
ok("FUN_6f0566d0(0x40120064)" in c64, "D3 确认体=FUN_6f0566d0(0x40120064) 观察者查询")
ok("_DAT_6fb663a4 = 0x40120064" in c64 and "_DAT_6fb663ac = in_ECX" in c64, "D3 确认体全局暂存对（键+对话框对象）")
ok("PTR_vftable_6fb6639c" in c64, "D3 确认体栈构 CKeyEvent（0x6fb6639c vftable 基）→槽4 fire")
ok("+ 0xe8))()" in c64.replace("(code **)", "").replace("*", "+") or "0xe8" in c64, "D3 确认体首虚调 vt+0xe8（slot58=空桩覆写点）")
c65 = call(dc, "procedure_pseudo_code", "0x6f0abf80")
c65 = c65 if isinstance(c65, str) else c65.get("pseudo_code", "")
ok("0x40120065" in c65 and "0xe4" in c65, "D3 取消体=对称形（vt+0xe4=slot57 空桩覆写点）")

s55 = call(db, "procedure_pseudo_code", "0x6f2ba9a0")
s55 = s55 if isinstance(s55, str) else s55.get("pseudo_code", "")
ok(s55.count("FUN_6f09ef40") >= 5, "D3 slot55=0x6f2ba9a0 覆写：五次按名查子帧（E-0163 步进器原语）", s55.count("FUN_6f09ef40"))
ok("0x180" in s55 and "0x184" in s55 and "0x188" in s55, "D3 slot55 安装五子帧柄（+0x178..+0x188）")
ok("FUN_6f0ac110" in s55, "D3 slot55 尾接 FUN_6f0ac110（0x6f0ac 带对话框族）")

s57 = call(db, "procedure_pseudo_code", "0x6f0ac000")
s58 = call(db, "procedure_pseudo_code", "0x6f0ac010")
z = lambda x: (x if isinstance(x, str) else x.get("pseudo_code", "")).strip()
ok("return" in z(s57) and len(z(s57)) < 80, "D3 slot57=0x6f0ac000 空桩（CBattleNetPatchDialog 覆写为 no-op）")
ok("return" in z(s58) and len(z(s58)) < 80, "D3 slot58=0x6f0ac010 空桩")

# ── D5 0x3f800000 形态深化 ──
fps = call(da, "procedure_pseudo_code", "0x6f09be30")
fps = fps if isinstance(fps, str) else fps.get("pseudo_code", "")
ok("DAT_6fb662e4" in fps, "D5 FUN_6f09be30=帧率刷新回调（DAT_6fb662e4 门）")
ok("DAT_6fbb9e1c = 1.0 / (float)fVar2" in fps or "1.0 /" in fps, "D5 帧率倒数计算（FPS 域）")
ok("+ 0x24))" in fps.replace("(code **)", "").replace("*", "+") or "0x24" in fps, "D5 帧数据虚调槽9（vt+0x24）")
ilayer = call(da, "procedure_pseudo_code", "0x6f1759d0")
il = ilayer if isinstance(ilayer, str) else ilayer.get("pseudo_code", "")
ok("CILayer::vftable" in il and '"HLAYER"' in il, "D5 FUN_6f1759d0=CILayer 层插入体（0x3f800000=层优先级 1.0f）")
ok("FUN_6f1753f0" in il, "D5 层链插入原语 FUN_6f1753f0")

# ── 互证（E-0164 窗 raw 只读）──
d164b = load("e164b")
inst = call(d164b, "procedure_pseudo_code", "0x6f09c680")
inst = inst if isinstance(inst, str) else inst.get("pseudo_code", "")
ok(inst.count("FUN_6f05") >= 13, "互证 e164b：0x6f09c680 十三连装（本刀 Z5 键域枚举互证）", inst.count("FUN_6f05"))
d164c = load("e164c")
host = call(d164c, "procedure_pseudo_code", "0x6f09a430")
host = host if isinstance(host, str) else host.get("pseudo_code", "")
ok("FUN_6f1759d0" in host and "FUN_6f09c680" in host, "互证 e164c：宿主 0x6f09a430=CInputObserver 总装")
bn1 = call(load("e164a"), "procedure_pseudo_code", "0x6f7aba90")
bn1 = bn1 if isinstance(bn1, str) else bn1.get("pseudo_code", "")
ok("+ 0x62c" in bn1 and "return 5" in bn1.replace(" ", " "), "互证 e164a：FUN_6f7aba90=BN 状态码观察者分发器（E-0164 未决④同面，本刀不重证）")

print("\n共 %d 断言，全部通过" % checks[0])
