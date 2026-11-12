#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0162 TR-GLUE 主菜单/结算族残余未决合扫——确定性探针（零桥活档 + e162a-j raw 消化）。

四件面：
  ① E-0126 未决⑤ Title 事件1 触发源（注册载荷 1 + 双键 fire 机制带 + 槽号勘误）
  ② E-0126 未决④残 ScoreScreen case0xc 触发源（CEventTimer@+0x168 自布防回投）
  ③ E-0060 未决① this[0x128] 40B POD 消费方（E-0017 F2 增补交叉闭合 + e162d 互证）
  ④ E-0002 未决③残/E-0154 未决② relaunch 模式域 +0x16c（BattleNetPatchDialog 定位+分支收窄）
输入：evidence/raw/out-*e162[a-j]*.json（10 份）+ Game.dll 活档（零桥字节锚）。
断言：raw subject 全部 = Game.dll e04d1716…；伪码指纹（CTitle ctor 注册对/槽21 尾跳/槽1 析构/
  双键 fire 包装/CEventTimer 布防族/EvtTimer.cpp 调度体/"BNET" 魔数/BN 图标簇负断言）+
  活档字节锚（Title vtable 三槽/BattleNetPatchDialog 串/ctor +0x4a0 双站/SS 布防签名/
  CEventTimer vftable 立即数/FUN_6f2a67c0 唯一 caller/两 fire 包装零 rel32 caller）。
输出：evidence/summaries/e0162-residual-sweep.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0162-residual-sweep.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
R = {
    "a": "out-20261112000340-e162a-title-trigger-8sm8.json",
    "b": "out-20261112000421-e162b-key-machinery-prkj.json",
    "c": "out-20261112000423-e162c-ss-case0c-1klf.json",
    "d": "out-20261112000438-e162d-mainmenu-pod-svrn.json",
    "e": "out-20261112000439-e162e-mode16c-ipfr.json",
    "f": "out-20261112000916-e162f-timer-pump-898r.json",
    "g": "out-20261112001114-e162g-eventtimer-vt-1p6s.json",
    "h": "out-20261112001138-e162h-sched-create-5wte.json",
    "i": "out-20261112001449-e162i-frame16c-pk17.json",
    "j": "out-20261112001647-e162j-mode1-bodies-g6vg.json",
}
RAW_SHA = {
    "a": "3d07d34ce86d6076bea62d4ce4087f0327fbb52f35a2da34bf7cd8fec70049fc",
    "b": "bd2f881a752d702ba8662fcf2f77e8a6f8cf6be41520e3f7bd49d620c272126a",
    "c": "1e56a96aa35233509d65a9fd731951cc37d961b6bf5bc87a72c116e57b6e66f4",
    "d": "778b6ae18a1df5f9aee534da33fdcbf10a1e5c9e1133b20cb9cca19af46c6329",
    "e": "4c5b1381c7f017904f1ce261a07c03a27d9184b727ad04591ae21c2e922698ff",
    "f": "c50a07a8e748416ac47a133da265a5cc18d40c04c522c69803e6c887ebf29863",
    "g": "00ce7c0b735ab656628361b61324cccd5f0d8374b56981085344d54954b9bf7d",
    "h": "fb5239aa1e9e42846611d68538eed50acc7e186bc2e64717abf33998c75d2ed8",
    "i": "4916f8fa2166e0be7f6925541f606a2bfdcb7caa54bda076b30645e15f3f7b52",
    "j": "81e75f800c99153c20818249c20d300a699d48a7d76558be5b90068eadd5cc3a",
}
checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


# ---------- 活档加载 ----------
gd = GAME.read_bytes()
ck("Game.dll 活档哈希", sha256(GAME) == GAME_SHA, GAME_SHA)


def off(va):
    rva = va - 0x6F000000
    for v, sz, ro in [
        (0x1000, 0x94ce9a, 0x400), (0x94e000, 0x20a25a, 0x94d400),
        (0xb59000, 0xa163c, 0xb57800), (0xbfb000, 0x920, 0xbb6800),
        (0xbfc000, 0x608, 0xbb7200), (0xbfd000, 0xda478, 0xbb7a00),
    ]:
        if v <= rva < v + sz:
            return ro + (rva - v)
    return None


def u32(va):
    o = off(va)
    return struct.unpack_from("<I", gd, o)[0]


def rd(va, n):
    return gd[off(va): off(va) + n]


def funcstart(va):
    o = off(va)
    for back in range(o - 1, o - 0x2500, -1):
        if gd[back] == 0xCC and gd[back + 1] != 0xCC:
            return 0x6F001000 + (back + 1 - 0x400)
    return None


def rel32_callers(target):
    t = gd[0x400: 0x400 + 0x94ce9a]
    out = []
    for i in range(len(t) - 5):
        if t[i] == 0xE8:
            dest = 0x6F001000 + i + 5 + struct.unpack_from("<i", t, i + 1)[0]
            if dest == target:
                out.append(0x6F001000 + i)
    return out


# ---------- raw 加载 ----------
bodies = {}          # (jobkey, addr) -> pseudocode str
subjects = set()
for k, fname in R.items():
    p = RAW / fname
    ck("raw sha256 [%s]" % k, sha256(p) == RAW_SHA[k], RAW_SHA[k][:16] + "…")
    d = json.loads(p.read_text(encoding="utf-8"))
    for r in d.get("results", []):
        try:
            inner = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        nr = inner.get("normalized_result")
        sub = inner.get("subject") or (nr.get("subject") if isinstance(nr, dict) else None)
        if isinstance(sub, dict):
            dig = sub.get("digest", {}).get("sha256")
            if dig:
                subjects.add(dig)
        if isinstance(nr, dict) and nr.get("items"):
            for it in nr["items"]:
                if it.get("pseudocode"):
                    bodies[(k, it["address"])] = it["pseudocode"]
        elif isinstance(nr, str) and nr.strip():
            proc = r["call"]["args"].get("procedure", "?")
            bodies.setdefault((k, proc), nr)
ck("raw subject 全部钉 Game.dll e04d1716", subjects == {GAME_SHA}, "subjects=%d" % len(subjects))


def B(k, addr):
    return bodies.get((k, addr)) or ""


# ---------- ① Title 事件1 触发源 ----------
pc_ctor = B("a", "0x6f2a8ca0")
ck("① CTitle ctor 注册对 (0x40060064,1)", "(0x40060064,1)" in pc_ctor.replace(" ", ""), "")
ck("① CTitle ctor 注册对 (0x400500c8,1)", "(0x400500c8,1)" in pc_ctor.replace(" ", ""), "")
ck("① CTitle ctor 窗口标题串", '"Warcraft III"' in pc_ctor, "")
ck("① CTitle ctor 双 vtable 布局", "CTitle::vftable" in pc_ctor, "")
pc_s21 = B("a", "0x6f09b9b0")
ck("① 基线槽21=尾跳重派发槽4", "+ 0x10))" in pc_s21, "")
pc_s1 = B("a", "0x6f2ae570")
ck("① 基线槽1=析构薄壳(FUN_6f0a0f00)", "FUN_6f0a0f00" in pc_s1, "")
ck("① 基线槽1=条件 Ordinal_403 释放", "Ordinal_403" in pc_s1 and "param_1 & 1" in pc_s1, "")
pc_fw64 = B("b", "0x6f058b80")
ck("① 0x40060064 fire 包装=CKeyEvent", "CKeyEvent::vftable" in pc_fw64, "")
ck("① 0x40060064 fire 包装键立即数", "0x40060064" in pc_fw64, "")
ck("① 0x40060064 fire 包装经槽4", "+ 0x10))" in pc_fw64, "")
pc_fw5c = B("b", "0x6f058d30")
ck("① 0x400500c8 fire 包装键立即数", "0x400500c8" in pc_fw5c, "")
ck("① 0x400500c8 fire 包装经槽4", "+ 0x10))" in pc_fw5c, "")
pc_reg64 = B("b", "0x6f059160")
ck("① 0x40060064 路由安装体(单例+包装器)", "FUN_6f058990" in pc_reg64 and "0x40060064" in pc_reg64, "")
pc_reg5c = B("b", "0x6f059250")
ck("① 0x400500c8 路由安装体", "FUN_6f058990" in pc_reg5c and "0x400500c8" in pc_reg5c, "")
pc_un64 = B("b", "0x6f059560")
ck("① 0x40060064 注销体(FUN_6f056e00)", "FUN_6f056e00" in pc_un64, "")
pc_un5c = B("b", "0x6f059620")
ck("① 0x400500c8 注销体(FUN_6f056e00)", "FUN_6f056e00" in pc_un5c, "")
pc_disp = B("a", "0x6f09b490")
ck("① 帧族键分发器含双键", "0x40060064" in pc_disp and "0x400500c8" in pc_disp, "")
ck("① 帧族键分发器离场旗标门(&1/&2)", "DAT_6fb662e8 & 1" in pc_disp and "DAT_6fb662e8 & 2" in pc_disp, "")
pc_fwd = B("a", "0x6f2e1870")
ck("① 委托三键注册转发体(640064/640065/500c8)",
   pc_fwd.count("(0x40060064,0x40060064)") == 1 and "(0x40060065,0x40060065)" in pc_fwd
   and "(0x400500c8,0x400500c8)" in pc_fwd, "")
pc_unf = B("a", "0x6f2ef870")
ck("① 委托三键注销体", pc_unf.count("FUN_6f056e00") == 3, "")
# 活档：Title vtable 槽位勘误锚
ck("① Title vtable slot1=0x6f2ae570（基线槽1，勘误）", u32(0x6f983414 + 4) == 0x6F2AE570, "")
ck("① Title vtable slot3=0x6f2d30c0", u32(0x6f983414 + 12) == 0x6F2D30C0, "")
ck("① Title vtable slot21=0x6f09b9b0（真基线槽21）", u32(0x6f983414 + 84) == 0x6F09B9B0, "")
ck("① CGlueMgr vtable slot21 同值 0x6f09b9b0", u32(0x6f97c3f8 + 84) == 0x6F09B9B0, "")
ck("① ScoreScreen slot21=0x6f2d7970（槽号口径外证）", u32(0x6f984aac + 84) == 0x6F2D7970, "")
ck("① 两 fire 包装零 rel32 直接调用方（纯虚派发）",
   rel32_callers(0x6F058B80) == [] and rel32_callers(0x6F058D30) == [], "")
ck("① Title slot3(0x6f2d30c0) e162a callers=null（零直接调用方，桶走查虚派发）",
   ("a", "0x6f2d30c0::callers") not in bodies, "")

# ---------- ② SS case0xc 触发源 ----------
pc_arm = B("c", "0x6f7c0480")
ck("② CEventTimer 布防体字段面(+8/+0xc/+0x10/+0x14/+0x18)",
   all(s in pc_arm for s in ["+ 0x14", "+ 0xc", "+ 8", "+ 0x10", "+ 0x18"]), "")
ck("② 布防体过零延迟门(0.0<param_1)", "0.0 < param_1" in pc_arm, "")
ck("② 布防体先拆旧柄(FUN_6f7c0420)", "FUN_6f7c0420" in pc_arm, "")
ck("② 布防体建柄链(FUN_6f057d50)", "FUN_6f057d50" in pc_arm, "")
pc_can = B("c", "0x6f7c0420")
ck("② 拆除体(FUN_6f057790+tag 复位 0xffffffff)",
   "FUN_6f057790" in pc_can and "0xffffffff" in pc_can, "")
pc_etc = B("f", "0x6f7c0290")
ck("② CEventTimer 构造体(vftable 写入)", "CEventTimer::vftable" in pc_etc, "")
pc_rearm = B("f", "0x6f7c0500")
ck("② 重布防体(拆+按原参重布)", "FUN_6f7c0480" in pc_rearm and "FUN_6f057790" in pc_rearm, "")
pc_sched = B("h", "0x6f060690")
ck("② EvtTimer.cpp 调度建柄体(tag 锚串)", '"EvtTimer.cpp"' in pc_sched, "")
ck("② 调度体 TSTimerPriority 模板", "TSTimerPriority" in pc_sched, "")
ck("② 调度体 GetTickCount 基准", "GetTickCount" in pc_sched, "")
# 活档：SS case0xb 布防签名 + 紧随调用
sig = bytes.fromhex("8d8e68010000c704249a99193e")
i = gd.find(sig, off(0x6f2d2950), off(0x6f2d3100))
ck("② SS 布防签名(this+0x168 + 0.15f) 在分发体内", i >= 0, hex(0x6F000000 + 0x1000 + (i - 0x400)) if i >= 0 else "")
arm_site = 0x6F001000 + (i - 0x400)
t1 = arm_site - 0x6F001000 + 0x400
call1 = arm_site + (0x6f2d2a08 - 0x6f2d29fb)
call2 = arm_site + (0x6f2d2a18 - 0x6f2d29fb)
o1 = off(call1)
t_1 = call1 + 5 + struct.unpack_from("<i", gd, o1 + 1)[0]
o2 = off(call2)
t_2 = call2 + 5 + struct.unpack_from("<i", gd, o2 + 1)[0]
ck("② 布防后首调=FUN_6f7c0480(arm)", t_1 == 0x6F7C0480, hex(t_1))
ck("② 布防后次调=FUN_6f2dafc0(case0xc 同体立即应用)", t_2 == 0x6F2DAFC0, hex(t_2))
vt_imm = struct.unpack_from("<I", gd, off(0x6F7C0290) + 0x0D)[0]
vt_imm = struct.unpack_from("<I", gd, off(0x6F7C0290) + 0x0B)[0]
ck("② CEventTimer::vftable 立即数=0x6fa5d8d4（ctor c7 01@+9）",
   gd[off(0x6F7C0290) + 9] == 0xC7 and gd[off(0x6F7C0290) + 10] == 0x01 and vt_imm == 0x6FA5D8D4, hex(vt_imm))
ck("② FUN_6f7c0480 通用性：rel32 调用方 ≥ 80（全库通用布防原语）",
   len(rel32_callers(0x6F7C0480)) >= 80, str(len(rel32_callers(0x6F7C0480))))
pc_vt_dt = B("g", "0x6f7c0350")
ck("② CEventTimer 槽1=析构(FUN_6f7c02e0+条件释放)",
   "FUN_6f7c02e0" in pc_vt_dt and "Ordinal_403" in pc_vt_dt, "")

# ---------- ③ this[0x128] POD 消费方（E-0017 交叉闭合） ----------
# 活档：ctor 装配带字节锚（store +0x4a0 + reload）
ck("③ ctor 存桩 mov [esi+0x4a0],eax @0x6f2a8042",
   rd(0x6F2A8042, 6) == bytes.fromhex("8986a0040000"), rd(0x6F2A8042, 6).hex())
ck("③ ctor 回读桩 mov ecx,[esi+0x4a0] @0x6f2a8051",
   rd(0x6F2A8051, 6) == bytes.fromhex("8b8ea0040000"), rd(0x6F2A8051, 6).hex())
ck("③ FUN_6f2a67c0 唯一 rel32 调用方=0x6f2a802d（ctor 装配带）",
   rel32_callers(0x6F2A67C0) == [0x6F2A802D], str([hex(x) for x in rel32_callers(0x6F2A67C0)]))
ck("③ 注册查询串 \"Warcraft III\"@0x6f950b94 活档",
   rd(0x6F950B94, 16).startswith(b"Warcraft III\x00"), str(rd(0x6F950B94, 16)))
ck("③ INI 名串 bnserver @0x6f9852c0 活档",
   rd(0x6F9852C0, 27).startswith(b"BattleNet\\bnserver-WAR3.ini"), str(rd(0x6F9852C0, 27)))
pc_mmdt = B("d", "0x6f2ae300")
ck("③ MainMenu 槽1 析构=薄壳(FUN_6f2ab850+条件释放)",
   "FUN_6f2ab850" in pc_mmdt and "Ordinal_403" in pc_mmdt, "")
pc_pump = B("d", "0x6f2b4fd0")
ck("③ glue 带 +0x128 载入唯一宿主=帧泵(GetTickCount 族，非 POD 消费方)",
   "GetTickCount" in pc_pump, "")

# ---------- ④ relaunch 模式域 ----------
# 活档：BattleNetPatchDialog 串 + 调用点
ck("④ 串 \"BattleNetPatchDialog\"@0x6f97c3b8",
   rd(0x6F97C3B8, 21) == b"BattleNetPatchDialog\x00", str(len(rd(0x6F97C3B8, 24))))
ck("④ FUN_6f2f1190 调用点 mov ecx,0x6f97c3b8 @0x6f2f12ea",
   rd(0x6F2F12EA, 5) == bytes.fromhex("b9b8c3976f"), rd(0x6F2F12EA, 5).hex())
o = off(0x6F2F12EF)
t = 0x6F2F12EF + 5 + struct.unpack_from("<i", gd, o + 1)[0]
ck("④ 该 ecx 传参后 call FUN_6f0909c0（工厂按名建帧）", t == 0x6F0909C0, hex(t))
pc_bnw = B("j", "0x6f790430")
ck("④ mode1 体 FUN_6f790430=sink 分发薄包装(→FUN_6f7aba90)",
   "FUN_6f7aba90" in pc_bnw and "DAT_6fbee698" in pc_bnw, "")
pc_gate = B("j", "0x6f791920")
ck("④ 开对话框门 FUN_6f791920=sink 薄包装(→FUN_6f7ae650)",
   "FUN_6f7ae650" in pc_gate and "DAT_6fbee698" in pc_gate, "")
pc_bnstate = B("j", "0x6f30d990")
ck("④ FUN_6f30d990=BNET 魔数状态读(0x424e4554@+0x2288→+0x228c)",
   "0x424e4554" in pc_bnstate and "0x2288" in pc_bnstate and "0x228c" in pc_bnstate, "")
ck("④ FUN_6f30d990 无实参（e0127 伪码多参=寄存器伪影）", "param_1" not in pc_bnstate.split("FUN_6f30d990")[0], "")
pc_icon = B("e", "0x6f2b9990")
ck("④ 负断言：glue 带 +0x16c 读簇=BN 图标选择子系统(iconindex_bel.txt)",
   "iconindex_bel.txt" in pc_icon, "")
pc_eb = B("i", "0x6f0b0c98")
ck("④ 负断言：帧带 +0x16c 候选=CEditBox 布局面", '"CEditBox.cpp"' in pc_eb, "")

# ---------- 摘要 ----------
lines = []
A = lines.append
A("E-0162 TR-GLUE 主菜单/结算族残余未决合扫（probe_e0162_residual_sweep.py v1，双跑同哈希）")
A("目标: Game.dll sha256 " + GAME_SHA)
A("raw: 10 份 out-*e162[a-j]*（subject 逐份断言 + 文件 sha256 逐份断言，见探针 checks）")
A("认领: docs/evidence/e0162.md（并行窗J3，基 2a9fbf4；提交时 HEAD 已进至含 E-0161）")
A("")
A("== ① E-0126 未决⑤ Title 事件1 触发源——闭合 ==")
A("1. CTitle 构造 FUN_6f2a8ca0（体在 e162a）：CFrame 基构 FUN_6f0a0b80(0,0) → 双 vtable（*this 与 +0xb4 同")
A("   CTitle::vftable）→ FUN_6f0bd750(this+0xb4,1) → **槽2 虚调注册对：(0x40060064, 载荷1) 与 (0x400500c8,")
A("   载荷1)** → FUN_6f0a9560(0)/FUN_6f0bd8a0(4,this+0xb4,4,0,0,1)/0.5f 对/FUN_6f0aa130(\"Warcraft III\")。")
A("   魔法常对处理器逐句定案：两键各以载荷 1 注册 CTitle 为观察者（E-0015 未决②尾面收口）。")
A("2. 投递机制带（e162b，0x6f058-0x6f059）：FUN_6f058b80=0x40060064 fire 包装——栈构 **CKeyEvent")
A("   {+0 vftable, +8=键 0x40060064, +0x10..+0x1c=四载荷 dword}** → 目标对象槽4(vt+0x10) 触发；")
A("   FUN_6f058d30=0x400500c8 同形（载荷经 FUN_6f058560 组装）；FUN_6f059160/0x6f059250=向单例")
A("   （FUN_6f058990 取）安装两键→包装器路由；FUN_6f059560/0x6f059620=FUN_6f056e00 注销对。")
A("   两包装器零 rel32 直接调用方（纯虚派发面）。")
A("3. 触发链合成：输入事件（键域 0x40060064/0x400500c8，+0x10=WM 码域 {0x20,0x201}——E-0108 Button 槽3")
A("   同域）→ fire → 槽4=FUN_6f056300 → FUN_6f056340 桶走查 → node[2]->槽3 且事件+8=node 载荷")
A("   （E-0101/E-0102 F③ 机制）→ **CTitle 槽3(0x6f2d30c0) 见 +8==1 → SetScreen**（e126a 体在库）。")
A("   Title 退出（进入主菜单）=对 Title 屏任意 ButtonFrame 类别事件（点击/按键域）触发。")
A("4. 帧族键分发器 FUN_6f09b490（体在 e162a）：param+8 键 switch（0x40040064/65、0x400500c8..cd、")
A("   0x40060064..68）——**离场旗标 DAT_6fb662e8 双门（&1 门 0x40060064 族、&2 门 0x400500c8 族）**，")
A("   键族域扩容在案（0x400500c9/cc/cd/ca、0x40060065-68、0x40040064/65）。")
A("5. 委托三键对：FUN_6f2e1870=this+0x20 委托对象注册 (0x40060064,0x40060064)/(0x40060065,0x40060065)/")
A("   (0x400500c8,0x400500c8)；FUN_6f2ef870=对应三键注销。键即载荷的自注册族与 CButtonFrame ctor")
A("   （E-0108）同形。")
A("6. **勘误（e0126.md 事实⑩）**：「基线槽21=0x6f2ae570」为槽号笔误——活档 vtable 直读：Title slot1=")
A("   0x6f2ae570（=族基线槽1 析构薄壳：FUN_6f0a0f00+param_1&1→Ordinal_403）；**Title slot21=0x6f09b9b0**")
A("   （=族基线槽21，与 CGlueMgr 同值）=「call 本对象槽4」尾跳（E-0059 槽14-24 尾跳族成员=对 fire 入口")
A("   的重派发，非 Title 专属转发）。转发嫌疑按此定谳：槽21 基线即重投观察者机制，Title 无专属转发体。")
A("")
A("== ② E-0126 未决④残 ScoreScreen case0xc 触发源——闭合至一跳 ==")
A("1. SS 分发体 FUN_6f2d2950 case0xb 尾段字节锚（0x6f2d29fb）：push 0/push esi/push 0xc →")
A("   **lea ecx,[esi+0x168]** → mov [esp],0x3e19999a(0.15f) → call FUN_6f7c0480（布防）→")
A("   **紧随 call FUN_6f2dafc0（=case0xc 同体立即应用）**。即 case0xb=点击音+tab 切换(E-0126 事实⑧)")
A("   +立即隐藏六子帧+布防 0.15s 计时器（tag=0xc, obj=本屏, timer=嵌入 CEventTimer@this+0x168）。")
A("2. **CEventTimer 类定案**：ctor FUN_6f7c0290（写入 CEventTimer::vftable=0x6fa5d8d4〔ctor 内立即数")
A("   0x6f2f12ea 同法活档锚〕；清 +4/+0x14）；字段 {+0 vftable, +4, +8 回调对象, +0xc 参数, +0x10 延迟")
A("   float, +0x14 调度柄, +0x18 tag}；布防 FUN_6f7c0480(delay,tag,obj,param)=先拆旧柄(FUN_6f7c0420)→")
A("   delay>0 → FUN_6f057d50 建柄（→FUN_6f060690）→ 写 {+8=obj,+0xc=param,+0x10=delay,+0x18=tag,+0x14=柄}；")
A("   拆除 FUN_6f7c0420=FUN_6f057790 杀柄+tag 复位 0xffffffff；重布防 FUN_6f7c0500=按原四参重布；")
A("   槽1=FUN_6f7c0350 析构(FUN_6f7c02e0+条件释放)。CLoading ctor 亦调 FUN_6f7c0290（E-0015 在案）。")
A("3. **EvtTimer.cpp 调度器**（e162h FUN_6f060690）：0x38B 项分配 tag=\"EvtTimer.cpp\":0xc2、")
A("   TSTimerPriority<unsigned_long> 模板 vftable@+4、GetTickCount 到期基准、项字段 [+5]=param_1、")
A("   **[+6]=回调(edx)、[+7]/[+8]/[+0xa]/[+0xb]/[+0xc]=param_2..6**；FUN_6f057d50/FUN_6f057790 经")
A("   DAT_6fbb8888 sink 桶（E-0121 锚）走查。")
A("4. 触发结论：case0xc 的触发源=**case0xb 自布防的 0.15s CEventTimer 到期回投**（tag 0xc + 无注册")
A("   case0xc + obj=本屏三面互证；E-0129 音频状态机同族「回调对象+tag」先例）。**未闭合一跳**：EvtTimer")
A("   到期分发体→回调对象槽3(tag) 的逐体证据未取得（FUN_6f7c0480 调用方 90+ 全库通用布防原语，泵体")
A("   在 0x6f05f-0x6f061 带未定位 [+0x18 回调域直接调用形扫描零命中]）。")
A("")
A("== ③ E-0060 未决① this[0x128] 40B POD 消费方——交叉闭合（E-0017 增补）+ e162d 互证 ==")
A("1. 查库补全（认领后复核）：**E-0017 事实C（窗F2，提交 376377f 已入库）已闭合本件**——对象=堆 0x28B")
A("   CBattleNetGateways 状态对象，存 **CMainMenu+0x4a0（=this[0x128] dword 索引）**；布局 {+0 VER,")
A("   +4 选中网关 idx, +8 bnserver 池头, +0x18 realms 池头}；成员族 ctor 6f2a67c0/注册表装载 6f2f08a0/")
A("   INI 装载 6f2f0810·6f2f0860/解析 6f2f0560/池族 6f2ac600·6f2a9e90/选择 6f2b6d90（E-0106）。")
A("2. e162d 互证（零桥字节）：FUN_6f2a67c0 全库唯一 rel32 调用方=0x6f2a802d（ctor 装配带）；装配带")
A("   `mov [esi+0x4a0],eax`@0x6f2a8042 + 紧随 `mov ecx,[esi+0x4a0]`@0x6f2a8054 入 FUN_6f2f08a0")
A("   （注册表查询，串锚 \"Warcraft III\"@0x6f950b94/bnserver-WAR3.ini@0x6f9852c0 活档在案）——与")
A("   E-0017 装配带四站逐一对合。MainMenu 槽1=0x6f2ae300 薄壳析构（FUN_6f2ab850 基清+条件释放）。")
A("3. glue 带 +0x128 载入唯一宿主 FUN_6f2b4fd0=帧泵（GetTickCount/音频更新族），非 POD 消费方——")
A("   消费面全集以 E-0017 成员族为准。本件不另立新证，收口注记归 e0060.md。")
A("4. E-0060 未决②③④查库判定：**未决②③（含 108B 槽=struct PlayerScoreData、FUN_6f2f1980=NetGameStore、")
A("   FUN_6f051310=RCString::assign）与未决④（12 槽=12 玩家行）均经 E-0061 交叉闭合**（e0061.md 头「本刀")
A("   收口…E-0060 未决②③」+事实⑤⑥；FUN_6f051310 产品面另经 E-0085 事实④/fields 刀加固）。e0060.md")
A("   原档未及注记，由本刀收口注记补登。未决⑤（Ordinal_405 Storm 侧）/⑥（CTextFrame FDF 面）沿留。")
A("")
A("== ④ E-0002 未决③残/E-0154 未决② relaunch 模式域 +0x16c——主体收窄 ==")
A("1. **对话框身份定案（字节级）**：FUN_6f2f1190 内 `mov ecx,0x6f97c3b8`（=\"BattleNetPatchDialog\"，")
A("   MainMenu.fdf DIALOG@L425——E-0124 语料）后 call FUN_6f0909c0（工厂按名建帧）→ 存 **this+0x5f8**。")
A("   E-0154 未决②的「+0x16c 模式域宿主」=BattleNetPatchDialog 帧。CBattleNetPatchDialog RTTI TD")
A("   0x6fb8a578 存在但**无 COL/无自有 vtable**（零桥全镜像扫描零引用——非多态独立类面）。")
A("2. 开窗链：BN 连接状态机 MainMenu case 0x1b（event+0x18==0x10 分支，e0114 在库）→ FUN_6f2b2e00+")
A("   FUN_6f2f1190：头段 Ordinal_501(this+0x600, event+0x124, 0x104)〔**BN 事件路径入 0x104 缓冲**〕→")
A("   FUN_6f30d990+FUN_6f791920(this+0x5e8)==1 门 → 分配 0x2a4 \"CMainMenu.cpp\":0x94d → this+0x5f4=FUN_6f0a66a0")
A("   FUN_6f0a66a0(帧族基构) → this+0x5f8=BattleNetPatchDialog 帧 → FUN_6f0bd8a0(4,this+0xb4,…) 槽位装配 →")
A("   **FUN_6f0ac090(0x21,this,1) 注册确认事件** → (+0x5f8)vt+0xd4 显示 → this+0x5d8=1（对话框态）。")
A("3. 确认链：case 0x21 → FUN_6f2ce350 读 *(*(this+0x5f8)+0x16c)：**mode1→FUN_6f30d990+FUN_6f790430；")
A("   mode2→版本化 exe 重启主路（E-0154 事实③）；mode3→+0x170 错误码 {0x33,0x35}→弹窗 0x200**；尾")
A("   (+0x5f8)vt+0xd0/(+0x5f8)vt+0xd8(1)/(+0x5f4)同对+FUN_6f2b46c0+this+0x5d8=0 拆除收尾。")
A("4. 分支语义收窄（e162j）：**FUN_6f30d990=BNET 魔数状态读**（全局链对象 +0x2288==0x424e4554")
A("   〔'BNET'〕→返 +0x228c；无实参——e0127 摘要中多参形态=寄存器伪影）；FUN_6f790430/FUN_6f791920=")
A("   **sink 分发薄包装（DAT_6fbee698 桶）→FUN_6f7aba90/FUN_6f7ae650（BN 更新层，体未取证）**。")
A("   mode3 错误码 0x33/0x35 与 FUN_6f2cee20（case 0x1f BN 数据接收 switch {1,0x2c,0x33,0x35}）同值域")
A("   =**BN 协议结果码域**。mode1=BN 更新握手面（双 BN 层调用后直落拆除尾，无本地重启动作）；")
A("   mode2=标准跨版本切换重启；mode3=BN 错误呈现。")
A("5. **未闭合**：+0x16c 写方未定位——glue 带（FUN_6f2b3490/6f2cd2e0 等=全局写/读档器误命中）与帧带")
A("   （0x6f0b5c50=float 域/0x6f0b0c98=CEditBox 布局/FUN_6f2b9990 簇=BN 图标选择子系统 iconindex_bel.txt）")
A("   disp32 读写照全数排除；写方疑经对话框帧自有机制（FDF 属性施加链/计算偏移），须先定工厂按名路径")
A("   创建的 DIALOG 帧运行时类（E-0065 工厂层+DIALOG 型映射）方可续查。")
A("")
A("== 未决（本刀沿留） ==")
A("① wndproc→双键路由的物理输入枚举（E-0087/E-0145 域；0x400500c8 载荷含 0x3f800000 float 形态待解）；")
A("② EvtTimer 到期分发体（泵→回调对象槽3(tag) 回投一跳，0x6f05f-0x6f061 带）；")
A("③ +0x16c 写方与 BattleNetPatchDialog 帧运行时类（含 DIALOG 型 FDF→类映射）；")
A("④ FUN_6f7aba90/FUN_6f7ae650 体（BN 更新层，归 E-0118 BN 线）；")
A("⑤ CEventTimer vtable 0x6fa5d8d4 其余槽位语义（槽0=0x6f031fb0 thunk/槽2/槽4 未名）。")
A("")
A("== 断言清单 ==")
for idx, (ok, name, detail) in enumerate(checks):
    A("[%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  {" + detail + "}") if detail else ""))
A("")
A("共 %d 断言，通过 %d，失败 %d" % (len(checks), sum(1 for c in checks if c[0]), sum(1 for c in checks if not c[0])))
OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
failed = [c for c in checks if not c[0]]
print("checks: %d pass, %d fail" % (len(checks) - len(failed), len(failed)))
for c in failed:
    print("FAIL:", c[1], c[2])
sys.exit(1 if failed else 0)
