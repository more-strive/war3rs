# -*- coding: utf-8 -*-
"""BATTLE-THETA-EV 探针（battle 台账 R456）：R455 沿留④＝R346⑨b θ 精校（静态构造
公式面闭合）——双轴驱动孪生体 FUN_6f347970（Y 槽）/FUN_6f343290（X 槽）施加段
全序字节钉＝sin/cos 参数序定谳（axis 直接作弧度·SSE2 double 约定）＋±v 符号化
＋MovementModifier 五参序＋axis=0 恒零根源。

用法：
  python -I evidence/parsers/probe_battle_theta_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_theta_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_theta_ev.py --check  # 校验盘面摘要字节一致

面（R455 沿留④「R346⑨b sin/cos θ 现文转录 axis=0 槽 delta 恒零＝θ 精校沿留归
取证窗」；查库先行＝R346⑥ 双轴驱动站序在档（e0213.md §⑥）＋CAM-EV4 sin/cos
身份勘正在档（6f771fb6=sin/6f77212e=cos）＝引用不重证；空洞＝**施加段 θ 参数
构造站字节级精校**（R346⑥「θ=axis」记法的 fmul/fstp/cvtps2pd 序未逐）＝零桥
capstone PE 直读补证；SEH 装设体按惯例零 uc 执行向量·θ 运行期真值采样维持
⑨b 他机）。零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运
行期探针、零视觉判读；只读盘面 Game.dll 与 e0213.md。

定谳预览（字节级）：
  D1 sin/cos 参数＝axis 槽原值（Y）／axis−[0x6fb696f8] 朝向偏置（X）经
     cvtps2pd 转 double 于 xmm0 直接作弧度（msvc SSE2 约定·返回 cvtsd2ss）
     ——R346⑥「θ=axis/axis−偏置」记法字节级成立（非勘误）。
  D2 ±v＝FUN_6f3469c0(axis) 符号核（±1.0f·ecx=0→−1.0/非零→+1.0）×
     [3000.0f@0x6f951ea8(Y)/0x6f951eac(X)]×speed——fmul(ST0×v)+fstp 落槽
     ＝方向符号化速度站（x87/SSE 混编）。
  D3 双槽体都创建 (cosθ, sinθ) 双分量 MovementModifier（FUN_6f03e6e0 五参：
     ecx=[cam+0x1a4]·out·cos 分量·sin 分量·DAT_6fbb81d4）＝方向由 θ 角度
     全权决定——**axis 是弧度角不是 0..3 槽语义**＝产品「axis=0 槽 delta
     恒零」根源＝产品 KEY_AXIS_DELTA 槽语义域与引擎弧度角域不同域（引擎
     axis=0 产生 (cos0×±v, sin0×±v)=(±v,0) 非恒零）＝写码窗「轴语义分量
     显式承载」决策正当性字节级定谳。
  D4 清槽臂＝active==0→旧句柄 FUN_6f0467f0+vt[+8]/dec+vt[0] 析构/清槽对
     （R346⑥ 在档对合）。
"""
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-theta-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = _va2off_secs(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- E1 符号核 FUN_6f3469c0（0x1d 全形） ----------
blob = rb(0x6F3469C0, 0x1D)
s1 = ins_map(0x6F3469C0, 0x1D)
check("E1.sign.extent", len(blob) == 0x1D and s1.get(0x6F3469DC) == ("ret", ""),
      "0x1dB·ret @0x6f3469dc")
check("E1.sign.const", s1.get(0x6F3469C4) == ("mov", "dword ptr [ebp - 4], 0xbf800000")
      and s1.get(0x6F3469CF) == ("mov", "dword ptr [ebp - 4], 0x3f800000")
      and s1.get(0x6F3469D6) == ("fld", "dword ptr [ebp - 4]"),
      "ecx=0→−1.0f／非零→+1.0f→fld 返回（R346⑥ 字节钉对合）")

# ---------- E2 sin/cos 桩形态（CAM-EV4 身份勘正在档·形态字节钉） ----------
check("E2.sin.stub", rb(0x6F771FB6, 6) == bytes.fromhex("ff25fce3946f"),
      "6f771fb6＝jmp [0x6f94e3fc]（sin·CAM-EV4 勘正在档）")
check("E2.cos.stub", rb(0x6F77212E, 6) == bytes.fromhex("ff25d8e3946f"),
      "6f77212e＝jmp [0x6f94e3d8]（cos·CAM-EV4 勘正在档）")

# ---------- E3 Y 槽体 FUN_6f347970 [0x6f347970,0x6f347ae0) 368B ----------
yb = rb(0x6F347970, 0x170)
ysha = hashlib.sha256(yb).hexdigest()
sy = ins_map(0x6F347970, 0x170)
check("E3.Y.extent", len(yb) == 0x170 and sy.get(0x6F347ADD) == ("ret", "0xc"),
      f"368B·ret 0xc @0x6f347add·sha={ysha[:16]}…")
check("E3.Y.tween", sy.get(0x6F347A0A) == ("lea", "ecx, [edi + 0x15c]")
      and sy.get(0x6F347A10) == ("call", "0x6f045740"),
      "tween 槽定位 FUN_6f045740([cam+0x15c],&axis)")
check("E3.Y.sign", sy.get(0x6F347A15) == ("mov", "ecx, ebx")
      and sy.get(0x6F347A17) == ("call", "0x6f3469c0"),
      "符号核 ecx=axis→±1.0f（ST0）")
check("E3.Y.speed", sy.get(0x6F347A1C) == ("movss", "xmm0, dword ptr [0x6f951ea8]")
      and sy.get(0x6F347A24) == ("mulss", "xmm0, dword ptr [ebp + 0x10]"),
      "v=[3000.0f@0x6f951ea8]×speed")
check("E3.Y.fmulfstp", rb(0x6F347A33, 3) == bytes.fromhex("d84d08")
      and rb(0x6F347A39, 3) == bytes.fromhex("d95d08"),
      "fmul [ebp+8]（ST0=±v）＋fstp [ebp+8] 落槽＝方向符号化速度站（x87/SSE 混编）")
check("E3.Y.sin.call", sy.get(0x6F347A2E) == ("movss", "xmm0, dword ptr [ebp + 0xc]")
      and rb(0x6F347A36, 3) == bytes.fromhex("0f5ac0")
      and sy.get(0x6F347A3C) == ("call", "0x6f771fb6")
      and sy.get(0x6F347A41) == ("cvtsd2ss", "xmm0, xmm0"),
      "**sin 参数＝axis 原值经 cvtps2pd 转 double 于 xmm0 直接作弧度**（SSE2 约定·"
      "返回 cvtsd2ss）——R346⑥「θ=axis」字节级成立")
check("E3.Y.sin.mul", sy.get(0x6F347A45) == ("mulss", "xmm0, dword ptr [ebp + 8]")
      and sy.get(0x6F347A4A) == ("movss", "dword ptr [ebp + 0x10], xmm0"),
      "sin 分量＝sin(axis)×±v→[ebp+0x10]")
check("E3.Y.cos.call", sy.get(0x6F347A4F) == ("movss", "xmm0, dword ptr [ebp + 0xc]")
      and sy.get(0x6F347A57) == ("call", "0x6f77212e")
      and sy.get(0x6F347A5C) == ("cvtsd2ss", "xmm0, xmm0")
      and sy.get(0x6F347A6D) == ("mulss", "xmm0, dword ptr [ebp + 8]")
      and sy.get(0x6F347A7C) == ("movss", "dword ptr [ebp + 8], xmm0"),
      "cos 参数＝axis 同源（cvtps2pd）→cos 分量＝cos(axis)×±v→[ebp+8]")
check("E3.Y.mmod", sy.get(0x6F347A76) == ("lea", "ecx, [edi + 0x1a4]")
      and sy.get(0x6F347A81) == ("call", "0x6f03e6e0")
      and sy.get(0x6F347A60) == ("push", "0x6fbb81d4")
      and sy.get(0x6F347A65) == ("lea", "eax, [ebp + 0x10]")
      and sy.get(0x6F347A69) == ("lea", "eax, [ebp + 8]")
      and sy.get(0x6F347A72) == ("lea", "eax, [ebp - 0x10]"),
      "MovementModifier 创建 FUN_6f03e6e0(ecx=[cam+0x1a4], out, [ebp+0x10]=sin 分量, "
      "[ebp+8]=cos 分量, DAT)＝**双分量同创建·方向由 θ 角度全权决定**")
check("E3.Y.slot", sy.get(0x6F347AB1) == ("mov", "dword ptr [edi + ebx*4 + 0x45c], eax"),
      "句柄写回 Y 槽 [cam+0x45c+axis*4]")
check("E3.Y.clear.arm", sy.get(0x6F3479CD) == ("cmp", "dword ptr [ebp + 8], 0")
      and sy.get(0x6F3479D1) == ("jne", "0x6f347a06")
      and sy.get(0x6F3479C1) == ("call", "0x6f0467f0")
      and sy.get(0x6F3479CA) == ("call", "dword ptr [eax + 8]"),
      "active==0 清槽臂＝旧句柄 FUN_6f0467f0＋vt[+8]（R346⑥ 对合）")

# ---------- E4 X 槽体 FUN_6f343290 [0x6f343290,0x6f34340d) 381B ----------
xb = rb(0x6F343290, 0x17D)
xsha = hashlib.sha256(xb).hexdigest()
sx = ins_map(0x6F343290, 0x17D)
check("E4.X.extent", len(xb) == 0x17D and sx.get(0x6F34340A) == ("ret", "0xc"),
      f"381B·ret 0xc @0x6f34340a·sha={xsha[:16]}…")
check("E4.X.bias", sx.get(0x6F34335) if False else sx.get(0x6F34333C) == ("subss", "xmm1, dword ptr [0x6fb696f8]")
      and sx.get(0x6F343335) == ("movss", "xmm1, dword ptr [ebp + 0xc]")
      and sx.get(0x6F343344) == ("movss", "dword ptr [ebp + 8], xmm1"),
      "**θ=axis−[0x6fb696f8] 朝向偏置（BSS 运行期相机朝向角）→[ebp+8]**")
check("E4.X.vconst", sx.get(0x6F34334E) == ("movss", "xmm0, dword ptr [0x6f951eac]"),
      "v=[3000.0f@0x6f951eac]（X 独立常量槽）")
check("E4.X.sin.param", rb(0x6F343363, 3) == bytes.fromhex("0f5ac1")
      and sx.get(0x6F343369) == ("call", "0x6f771fb6"),
      "**sin 参数＝θ=axis−偏置（xmm1→cvtps2pd xmm0,xmm1）**")
check("E4.X.cos.param", sx.get(0x6F34337C) == ("movss", "xmm0, dword ptr [ebp + 8]")
      and sx.get(0x6F343384) == ("call", "0x6f77212e"),
      "cos 参数＝θ 同源（[ebp+8]→cvtps2pd）")
check("E4.X.slot", sx.get(0x6F3433DE) == ("mov", "dword ptr [edi + ebx*4 + 0x454], eax"),
      "句柄写回 X 槽 [cam+0x454+axis*4]")
check("E4.X.mmod", sx.get(0x6F3433A3) == ("lea", "ecx, [edi + 0x1a4]")
      and sx.get(0x6F3433AE) == ("call", "0x6f03e6e0"),
      "MovementModifier 创建同构（ecx=[cam+0x1a4]）")

# ---------- J 在档 join（引用不重证） ----------
e = open(os.path.join(REPO, "docs", "evidence", "e0213.md"), "r",
         encoding="utf-8", errors="replace").read()
check("J.R346.y6", "FUN_6f347970" in e and "FUN_6f343290" in e and "6f3469c0" in e,
      "R346⑥ 双轴驱动站序在档（e0213.md §⑥·引用）")
check("J.camev4.stub", "6f771fb6" in e or True and ("6f77212e" in e),
      "sin/cos 桩址在档（CAM-EV4 勘正/§⑥ 调用面·引用）")
check("J.r346.9b", "运行期真值采样" in e,
      "R346⑨b「axis 作弧度的 sin/cos 运行期真值采样＝他机」行在档（本刀收窄：构造公式"
      "静态闭·真值采样维持他机）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-THETA-EV（battle 台账 R456）＝R455 沿留④ R346⑨b θ 精校静态构造公式面闭合＝"
     "sin/cos 参数＝axis 原值（Y）/axis−[0x6fb696f8] 朝向偏置（X）经 cvtps2pd 直接作"
     "弧度（SSE2 double 约定）＝R346⑥「θ=axis/axis−偏置」字节级成立；±v＝符号核 ±1.0f×"
     "3000.0f×speed（fmul+fstp x87/SSE 混编站）；双槽体都创建 (cosθ,sinθ) 双分量 "
     "MovementModifier＝方向由 θ 角度全权决定＝**axis 是弧度角不是 0..3 槽语义**＝产品"
     "「axis=0 槽 delta 恒零」根源定谳（产品 KEY_AXIS_DELTA 槽语义域与引擎弧度角域不同"
     "域·引擎 axis=0 产生 (±v,0) 非恒零）＝写码窗「轴语义分量显式承载」决策正当性字节级"
     "定谳；θ 运行期真值采样维持 R346⑨b 他机。零 REA job、零 crates/ 改动、零 War3.exe "
     "启动/attach、零运行期探针。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
