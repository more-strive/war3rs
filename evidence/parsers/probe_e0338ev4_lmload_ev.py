# -*- coding: utf-8 -*-
"""LMLOAD-EV 读档局装载链取证探针（2026-12-11，菜单台账 R188；E-0338 增补 LMLOAD-EV）。

用法：
  python -I evidence/parsers/probe_e0338ev4_lmload_ev.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0338ev4_lmload_ev.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0338ev4_lmload_ev.py --check  # 校验盘面摘要字节一致

面（零桥 capstone＋在库 raw e0338e-lmload-bodies；零 REA job 投递〔raw 已在库〕、零 crates/、
零 War3.exe 启动/attach、零运行期探针、零视觉判读）：
  S1 FUN_6f2d8880 族四址克隆定谳：{FUN_6f2d8790(LoadSaved), FUN_6f2d8880(Credits/MM),
     FUN_6f2d8970(Skirmish Play), FUN_6f2d8a60(ViewReplay)} 四址 0xF0 步进；体至终端
     ret 0x24 指令流 delta 归一后恰一差＝尾通知 mov edx,<送达码>{3, 0x14, 0xd, 4}；尾序
     push [记录+0]→mov ecx,0x40090064→FUN_6f30eda0→xor edx,edx→mov ecx,'LOOP'→
     FUN_6f30e610→mov eax,1→ret 0x24；E8 被调集合跨体全等。
  S2 续臂孪生对：FUN_6f2cb820(LS case3)≡FUN_6f2cbe60(Skirmish case0xd 经 FUN_6f2cc4b0
     透传)≡FUN_6f2cc180(VR case4) 骨架（位址归 #）全等；kind==1∧记录 flags==0x200
     存档支＝CSaveGame 构造 FUN_6f1bb0f0＋联机 GameSetup 注册 FUN_6f22fb40(记录+5)＋
     FUN_6f283320 12 参形(flags=0x200)→成功双注册。
  S3 LAN 读档局入口＝屏 10 LMLoad case0 FUN_6f2cd2e0（唯一 caller=LMLoad slot3
     0x6f2d22f0）：选中名→音频对→FUN_6f2c5980→偏好 0x41 局名→存档会话对象
     [edi+0x168] 的 {[eax+0x400] 在场门,+0x3e4,+0x379,+0x37c,+0x404}→直调
     FUN_6f283320(flags=0x200 字面)→败支 vt+0x12c(槽75 IdReg)／成支双注册
     FUN_6f30eda0(this,0)/(this,1)——不经 FUN_6f2d8880 族（勘正候选承载）。
  S4 LMLoad case3 FUN_6f2d4120＝return_screen=10 来源：键 0x40090073 注销 push{0,1}→
     kind==1 支 FUN_6f30ecd0(1)＋DAT_6fb69028=0xa＋FUN_6f2e4410(0xb) 进 GameChatroom；
     kind==7/0xb 错误支取串 0x200+FUN_6f7c0e00(3)+弹窗。
  S5 会话装载执行体 FUN_6f282fc0 存档局支全支：门 mov ecx,[ebx+0xa0]+test ecx,0x200→
     FUN_6f2821f0(＝mov eax,[0x6fbe5358];ret 存档会话全局)→[esi+0x430] 门（失配直返）→
     [esi+0x400] 存档名在场门→movdqu [esi+0x348]/[esi+0x358] 32B 名拷贝→FUN_6f051310→
     [obj+0x48]=[esi+0x3e4]→FUN_6f212450([esi+0x379])→FUN_6f051310(FUN_6f1c62b0())→
     [obj+0x38]=[esi+0x37c]→FUN_6f1bfba0→FUN_6f76ecd0；常规图支＝装载核 FUN_6f1c60a0
     (ecx+0x54,&0x3ff,[ecx+0x3c],ecx+0x40)＋速度分类 {0x4000000→2,0x1000000→0,
     0x8000000→3,else 1}。
  S6 GameChatroom StartGame 臂 FUN_6f2dc570（E-0125 未决① 收口）：阵容走查 9 字节步长
     {字节 [+2]==2 占用/[+4] 队伍号/0xc 裁判队/多队混杂位}→非法阵容取串 0x200 弹窗
     (0,0,0,4,0)→合法支 vt+0x10c(0) 隐面板＋FUN_6f286d40(0)（[TeamSetup+0x34]=0）＋
     FUN_6f286d60(0)（[+0x38]=0）——本臂零装载请求填充零会话生成（create/load 两态
     在本臂不分叉）。
  S7 小体五件＋退房第一跳 FUN_6f2e4220＋网络槽门 FUN_6f30e890＋存档名安装 FUN_6f1bfba0
     （FUN_6f050d00=jmp FUN_6f0516f0 thunk 闭合 Ghidra 伪码名）。
  S8 callers 全表（raw e0338e 九组）。

输出确定性（capstone 线性解码、同字节同输出）；期望值全部来自本二进制字节与在库 raw，
不取自产品实现输出。raw：
  evidence/raw/out-20261211051404-e0338e-lmload-bodies-mxyd.json
  （sha256 b744d05876571329c1b6eee94914fe26be70567cd4c0d4478d8a5a8293b1fa94）
"""
import hashlib
import importlib.util
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

_spec_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
_spec = importlib.util.spec_from_file_location("cells", _spec_path)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_E = os.path.join("evidence", "raw", "out-20261211051404-e0338e-lmload-bodies-mxyd.json")
RAW_E_SHA = "b744d05876571329c1b6eee94914fe26be70567cd4c0d4478d8a5a8293b1fa94"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0338ev4-lmload-ev.txt")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)
md = img.md


def disasm(entry, end):
    pos = img.va2off(entry)
    va = entry
    out = []
    while pos < img.va2off(end):
        ins = next(iter(md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            break
        out.append((va, ins.mnemonic, ins.op_str.strip(), ins.size, ins.bytes.hex()))
        pos += ins.size
        va += ins.size
    return out


def func_entry_range(entry):
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    return entry, end


def body_seq(entry):
    """函数体至终端 ret（后随 int3 填充/次函数头）的指令序列。"""
    _, end = func_entry_range(entry)
    seq = disasm(entry, end)
    # 截到第一条 ret（终端），容忍中间早退 ret：取「ret 前一 insn 为 mov eax,1 或 ret 0x24 形」
    term = None
    for i, (va, mn, ops, sz, by) in enumerate(seq):
        if mn == "ret" and i + 1 < len(seq) and seq[i + 1][1] == "int3":
            term = i
            break
    if term is None:
        term = len(seq) - 1
    return seq[:term + 1]


def norm(entry, seq, base):
    d = entry - base
    out = []
    for va, mn, ops, sz, by in seq:
        def sub(m):
            v = int(m.group(0), 16)
            return hex(v - d) if entry <= v < entry + 0x1000 else m.group(0)
        out.append((mn, re.sub(r"0x6f[0-9a-f]{6}", sub, ops)))
    return out


def skeleton(entry, seq):
    out = []
    for va, mn, ops, sz, by in seq:
        out.append((mn, re.sub(r"0x6f[0-9a-f]{6}", "#", ops)))
    return out


def calls_of(seq):
    return [(va, int(ops, 16)) for va, mn, ops, sz, by in seq
            if mn == "call" and re.fullmatch(r"0x6f[0-9a-f]{6}", ops)]


emit("=" * 72)
emit("LMLOAD-EV 读档局装载链（E-0338 增补；菜单台账 R188）")
emit("=" * 72)

# ── G0 身份 ──────────────────────────────────────────────────────────────
game_sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
check("G0.game-sha256", game_sha == GAME_DLL_SHA256, game_sha)
raw_sha = hashlib.sha256(open(RAW_E, "rb").read()).hexdigest()
check("G0.raw-e0338e-sha256", raw_sha == RAW_E_SHA, raw_sha)

# ── S1 四填充体克隆族 ────────────────────────────────────────────────────
emit("")
emit("── S1 FUN_6f2d8880 族四址克隆（0xF0 步进；唯一分叉＝尾通知送达码）──")
FORK = {
    0x6F2D8790: ("FUN_6f2d8790", "LoadSaved 屏 14 case0", 3),
    0x6F2D8880: ("FUN_6f2d8880", "Credits/MM case5·测试图 case6", 0x14),
    0x6F2D8970: ("FUN_6f2d8970", "Skirmish Play(case11)", 0xD),
    0x6F2D8A60: ("FUN_6f2d8a60", "ViewReplay 屏 13 case0", 4),
}
entries = sorted(FORK)
base = entries[0]
check("S1.stride-0xF0", all(entries[i + 1] - entries[i] == 0xF0 for i in range(3)),
      " -> ".join(hex(e) for e in entries))

bodies = {}
for e in entries:
    seq = body_seq(e)
    bodies[e] = seq
    rets = [i for i, (va, mn, ops, sz, by) in enumerate(seq) if mn == "ret"]
    check(f"S1.{FORK[e][0]}.insn-count", len(seq) >= 80 and rets[-1] == len(seq) - 1,
          f"{len(seq)} 条 ret@{rets}")

n0 = norm(entries[0], bodies[entries[0]], base)
fork_idx = None
for e in entries[1:]:
    ne = norm(e, bodies[e], base)
    diffs = [i for i, (a, b) in enumerate(zip(n0, ne)) if a != b]
    ok = len(n0) == len(ne) and len(diffs) == 1
    det = f"diffs={diffs}"
    if len(diffs) == 1:
        i = diffs[0]
        fork_ok = n0[i][0] == "mov" and ne[i][0] == "mov" and n0[i][1].startswith("edx,") and ne[i][1].startswith("edx,")
        ok = ok and fork_ok
        det += f" [{n0[i][1]} vs {ne[i][1]} fork={fork_ok}]"
        if e == entries[1]:
            fork_idx = i
    check(f"S1.{FORK[e][0]}.normalized-1diff", ok, det)

# 分叉立即数（对四体各自验证；形如 mov edx,3 / mov edx,0x14）
for e in entries:
    seq = bodies[e]
    idx64 = [i for i, (va, mn, ops, sz, by) in enumerate(seq)
             if mn == "mov" and ops == "ecx, 0x40090064"]
    ok = False
    det = ""
    if idx64:
        i = idx64[0]
        pva, pmn, pops, psz, pby = seq[i - 1]
        m = re.fullmatch(r"edx, (?:0x([0-9a-f]+)|([0-9]+))", pops)
        if pmn == "mov" and m:
            v = int(m.group(1), 16) if m.group(1) is not None else int(m.group(2))
            ok = v == FORK[e][2]
            det = f"@{pva:#x} mov edx,{v} 期望 {FORK[e][2]}({FORK[e][1]})"
    check(f"S1.{FORK[e][0]}.fork-imm", ok, det)

# 尾序站（fork 站之后）：eda0×1 / xor edx,edx→mov ecx,'LOOP'→e610×1 / mov eax,1→ret 0x24
for e in entries:
    seq = bodies[e]
    idx64 = [i for i, (va, mn, ops, sz, by) in enumerate(seq)
             if mn == "mov" and ops == "ecx, 0x40090064"][0]
    tail = seq[idx64:]
    cs = calls_of(tail)
    eda0 = [t for _, t in cs if t == 0x6F30EDA0]
    e610 = [t for _, t in cs if t == 0x6F30E610]
    i_loop = [i for i, (va, mn, ops, sz, by) in enumerate(tail) if mn == "mov" and ops == "ecx, 0x4c4f4f50"]
    xor_ok = i_loop and i_loop[0] >= 1 and tail[i_loop[0] - 1][1] == "xor" and tail[i_loop[0] - 1][2] == "edx, edx"
    ret_ok = tail[-1][1] == "ret" and tail[-1][2] == "0x24" and any(
        mn == "mov" and ops == "eax, 1" for _, mn, ops, _, _ in tail[-6:])
    check(f"S1.{FORK[e][0]}.tail", len(eda0) == 1 and len(e610) == 1 and xor_ok and ret_ok,
          f"eda0×{len(eda0)} e610×{len(e610)} xor={xor_ok} ret24={ret_ok}")

cs_sets = {e: sorted({t for _, t in calls_of(bodies[e])}) for e in entries}
check("S1.callee-sets-equal", all(cs_sets[e] == cs_sets[base] for e in entries),
      f"n={len(cs_sets[base])}")

# ── S2 续臂孪生对 ────────────────────────────────────────────────────────
emit("")
emit("── S2 续臂孪生对（LS case3 / VR case4 / Skirmish 0xd）──")
T_A, T_B, T_C = 0x6F2CB820, 0x6F2CC180, 0x6F2CBE60
T_CONST = {T_A: "4", T_B: "5", T_C: "0xe"}  # 四站 mov edx 常量（FUN_6f283320 edx 实参）
seq_a = body_seq(T_A)
seq_b = body_seq(T_B)
seq_c = body_seq(T_C)


def skeleton_edx(entry, seq):
    out = []
    for va, mn, ops, sz, by in seq:
        ops = re.sub(r"0x6f[0-9a-f]{6}", "#", ops)
        ops = re.sub(r"^edx, (?:0x[0-9a-f]+|[0-9]+)$", "edx, ?", ops)
        out.append((mn, ops))
    return out


sk_a = skeleton_edx(T_A, seq_a)
d_a = [ops for _, mn, ops, _, _ in seq_a
       if mn == "mov" and re.fullmatch(r"edx, (?!0x6f[0-9a-f]{6}$)(?:0x[0-9a-f]+|[0-9]+)", ops)]
check("S2.twin-LS-vs-VR-skeleton", skeleton_edx(T_B, seq_b) == sk_a, f"{len(seq_a)} vs {len(seq_b)} 条")
check("S2.twin-LS-vs-Skirmish-skeleton", skeleton_edx(T_C, seq_c) == sk_a, f"{len(seq_a)} vs {len(seq_c)} 条")
check("S2.arm-edx-const-4station", len(d_a) == 4 and all(v.split()[-1] == T_CONST[T_A] for v in d_a),
      f"LS 站常量×{len(d_a)}={d_a}（VR={T_CONST[T_B]} Skirmish={T_CONST[T_C]}＝FUN_6f283320 edx 实参）")
cs_a = {t for _, t in calls_of(seq_a)}
for fn, nm in [(0x6F1BB0F0, "CSaveGame 构造"), (0x6F22FB40, "联机 GameSetup 注册"),
               (0x6F283320, "会话装配面"), (0x6F30FA20, "注销"), (0x6F1BD940, "收尾")]:
    check(f"S2.arm-call-{nm}", fn in cs_a, f"{nm}={fn:#x} in {len(cs_a)} calls")

# ── S3 屏 10 LMLoad case0＝FUN_6f2cd2e0 ─────────────────────────────────
emit("")
emit("── S3 LAN 读档局入口＝LMLoad case0 FUN_6f2cd2e0（直调 FUN_6f283320 flags=0x200）──")
seq3 = body_seq(0x6F2CD2E0)
t3 = {t for _, t in calls_of(seq3)}
for fn, nm in [(0x6F29BF10, "选中名 getter"), (0x6F7C0F10, "音频踢发"), (0x6F7C0C20, "音频对"),
               (0x6F2C5980, "存档装载准备(洞登记)"), (0x6F023E60, "偏好 0x41 读"),
               (0x6F283320, "会话装配面直调"), (0x6F30EDA0, "通知注册"), (0x6F771125, "尾")]:
    check(f"S3.call-{nm}", fn in t3, f"{nm}={fn:#x}")
site = [va for va, t in calls_of(seq3) if t == 0x6F283320]
ok200 = False
if site:
    lo = img.va2off(site[0] - 0x40)
    win = img.data[lo:img.va2off(site[0])]
    ok200 = b"\x68\x00\x02\x00\x00" in win
check("S3.flags-0x200-literal", ok200, f"FUN_6f283320 call@{site[0]:#x} 实参块含 push 0x200" if site else "no call")
text3 = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq3)
check("S3.field-0x168", "+ 0x168]" in text3, "存档会话对象=[edi+0x168] 读站在体")
check("S3.gate-0x400", text3.count("+ 0x400]") >= 2, f"[…+0x400] 在场门站×{text3.count('+ 0x400]')}")
ok12c = any(mn == "call" and "+ 0x12c]" in ops for _, mn, ops, _, _ in seq3)
check("S3.fail-vt+0x12c", ok12c, "败支 vt+0x12c（槽75 IdReg）间接调用站在体")
eda = [t for _, t in calls_of(seq3) if t == 0x6F30EDA0]
check("S3.double-register", len(eda) == 2, f"FUN_6f30eda0×{len(eda)}")

# ── S4 LMLoad case3＝FUN_6f2d4120（return_screen=10 来源）────────────────
emit("")
emit("── S4 LMLoad case3 FUN_6f2d4120＝DAT_6fb69028=0xa 来源 ──")
seq4 = body_seq(0x6F2D4120)
o4 = img.va2off(0x6F2D4120)
win4 = img.data[o4:img.va2off(func_entry_range(0x6F2D4120)[1])]
st_dat = win4.find(b"\xc7\x05\x28\x90\xb6\x6f\x0a\x00\x00\x00")
check("S4.dat6fb69028=0xa", st_dat >= 0, f"站@{0x6F2D4120 + st_dat:#x}" if st_dat >= 0 else "miss")
cs4 = {t for _, t in calls_of(seq4)}
for fn, nm in [(0x6F30FA20, "注销原语"), (0x6F30ECD0, "会话退出"), (0x6F2E4410, "延迟切屏"),
               (0x6F090B00, "取串"), (0x6F7C0E00, "音频 tag"), (0x6F29E8F0, "弹窗")]:
    check(f"S4.call-{nm}", fn in cs4, f"{nm}={fn:#x}")
text4 = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq4)
check("S4.key-40090073-dereg", text4.count("ecx, 0x40090073") == 2, "键 0x40090073 注销×2（push 0/1）")
fa20_sites = [(i, va) for i, (va, mn, ops, sz, by) in enumerate(seq4) if mn == "call" and ops == "0x6f30fa20"]
slots = []
for i, va in fa20_sites:
    back = [ops for _, mn, ops, _, _ in seq4[max(0, i - 4):i] if mn == "push"]
    slots.append(back[-1] if back else "?")
check("S4.fa20-slots-0-1", slots == ["0", "1"], f"注销 push 序={slots}")
pushes4 = [ops for _, mn, ops, _, _ in seq4 if mn == "push"]
check("S4.e4410-0xb", "0xb" in pushes4)

# ── S5 FUN_6f282fc0 存档局支 ────────────────────────────────────────────
emit("")
emit("── S5 会话装载执行体 FUN_6f282fc0：存档局支/常规图支分叉 ──")
o5 = img.va2off(0x6F282FC0)
win5 = img.data[o5:img.va2off(func_entry_range(0x6F282FC0)[1])]
st_gate = win5.find(bytes.fromhex("8b8ba0000000"))          # mov ecx,[ebx+0xa0]
st_test = win5.find(bytes.fromhex("f7c100020000"), st_gate if st_gate >= 0 else 0)  # test ecx,0x200
check("S5.gate-[ebx+0xa0]+test-0x200", st_gate >= 0 and st_test > st_gate,
      f"mov@{0x6F282FC0 + st_gate:#x} test@{0x6F282FC0 + st_test:#x}" if st_gate >= 0 and st_test > st_gate else "miss")
seq5 = body_seq(0x6F282FC0)
text5 = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq5)
cs5 = {t for _, t in calls_of(seq5)}
for fn, nm in [(0x6F1C1CB0, "前置原语"), (0x6F30F600, "取栈"), (0x6F2821F0, "存档会话 getter"),
               (0x6F051310, "路径安装"), (0x6F212450, "速度字节"), (0x6F1C62B0, "地图路径 getter"),
               (0x6F1BFBA0, "存档名安装"), (0x6F76ECD0, "媒体门"), (0x6F1C60A0, "装载核"),
               (0x6F771125, "尾")]:
    check(f"S5.call-{nm}", fn in cs5, f"{nm}={fn:#x}")
check("S5.gate-0x430", "+ 0x430]" in text5, "[存档会话+0x430] 比对站在体")
check("S5.gate-0x400", text5.count("+ 0x400]") >= 3, f"+0x400 门站×{text5.count('+ 0x400]')}")
check("S5.names-movdqu-0x348", "movdqu" in text5 and "+ 0x348]" in text5,
      f"movdqu×{text5.count('movdqu')} 名拷贝自 [esi+0x348]（32B=+0x348..+0x364 八 dword）")
check("S5.to-obj-0x48", "+ 0x48]" in text5, "[obj+0x48]=[setup+0x3e4]")
check("S5.to-obj-0x38", "+ 0x38]" in text5, "[obj+0x38]=[setup+0x37c]")
for k in (0x4000000, 0x1000000, 0x8000000):
    check(f"S5.speed-{hex(k)}", f"0x{k:x}," in text5 or f"0x{k:x}\n" in text5 or f", 0x{k:x}" in text5,
          f"{hex(k)} 分类站在体")

# ── S6 StartGame 臂 FUN_6f2dc570 ────────────────────────────────────────
emit("")
emit("── S6 GameChatroom StartGame 臂 FUN_6f2dc570（零填充零会话生成）──")
seq6 = body_seq(0x6F2DC570)
text6 = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq6)
cs6 = {t for _, t in calls_of(seq6)}
for fn, nm in [(0x6F30E890, "网络槽门"), (0x6F2821E0, "TeamSetup getter"), (0x6F287280, "记录组 getter"),
               (0x6F2820B0, "门域 getter"), (0x6F090B00, "取串"), (0x6F29E8F0, "弹窗"),
               (0x6F30D5C0, "+0x610 latch 通知"), (0x6F286D40, "TeamSetup+0x34=0"),
               (0x6F286D60, "TeamSetup+0x38=0"), (0x6F771125, "尾")]:
    check(f"S6.call-{nm.strip()}", fn in cs6, f"{nm}={fn:#x}")
check("S6.walk-stride-9", re.search(r"add (?:eax|esi|ecx|edx|ebx), 9\b", text6) is not None, "9 字节步长走查站在体")
check("S6.byte-slots-2-4", "byte ptr" in text6 and "+ 2]" in text6 and "+ 4]" in text6,
      "占用字节 [+2]==2／队伍字节 [+4] 读站在体")
check("S6.no-f283320", 0x6F283320 not in cs6 and 0x6F2D8970 not in cs6 and 0x6F2D8880 not in cs6,
      "本臂零会话装配零填充族调用")
check("S6.no-eda0-e610", 0x6F30EDA0 not in cs6 and 0x6F30E610 not in cs6, "本臂零通知零会话生成")
okvt = any(mn == "call" and "+ 0x10c]" in ops for _, mn, ops, _, _ in seq6)
check("S6.vt+0x10c-hide", okvt, "隐面板虚调站在体")

# ── S7 小体与退房/网络/存档名 ───────────────────────────────────────────
emit("")
emit("── S7 小体五件＋退房第一跳＋网络槽门＋存档名安装 ──")
o = img.va2off(0x6F2821F0)
check("S7.6f2821f0=mov-eax-[6fbe5358];ret", img.data[o:o + 6] == bytes.fromhex("a15853be6fc3"),
      img.data[o:o + 6].hex())
o = img.va2off(0x6F287280)
check("S7.6f287280=lea-eax-[ecx+0x18];ret", img.data[o:o + 4] == bytes.fromhex("8d4118c3"),
      img.data[o:o + 4].hex())
o = img.va2off(0x6F2820B0)
check("S7.6f2820b0=mov-eax-[ecx+0xc];ret", img.data[o:o + 4] == bytes.fromhex("8b410cc3"),
      img.data[o:o + 4].hex())
o = img.va2off(0x6F286D40)
check("S7.6f286d40-store-0x34", img.data[o:o + 12].find(bytes.fromhex("894134")) >= 0, "mov [ecx+0x34],eax 在头 12B")
o = img.va2off(0x6F286D60)
check("S7.6f286d60-store-0x38", img.data[o:o + 12].find(bytes.fromhex("894138")) >= 0, "mov [ecx+0x38],eax 在头 12B")
seq_d = body_seq(0x6F30D5C0)
text_d = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq_d)
ok_latch = "+ 0x610]" in text_d
ok_tail = any(mn == "je" and ops == "0x6f83fa30" for _, mn, ops, _, _ in seq_d)
o = img.va2off(0x6F83FA30)
head_ok = img.data[o:o + 5] == bytes.fromhex("b90e000000")  # mov ecx,0xe
check("S7.6f30d5c0-latch", ok_latch, "+0x610 latch 比对（ecx=槽）")
check("S7.6f30d5c0-tail-je-6f83fa30", ok_tail and head_ok,
      "尾跳 0x6f83fa30（provider-0xe 转发族头 mov ecx,0xe；Ghidra 伪码名 FUN_6f84ed30=归属伪影登记）")
seq_n = body_seq(0x6F30E890)
text_n = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq_n)
check("S7.6f30e890-none-magic", "0x4e4f4e45" in text_n, "NONE 魔数哨兵站在体")
check("S7.6f30e890-stride-0x304", "0x304" in text_n, "玩家记录 stride 0x304")
check("S7.6f30e890-278-28c", "+ 0x278]" in text_n and "+ 0x28c]" in text_n, "槽域 {+0x278 门,+0x28c 值}")
seq_b = body_seq(0x6F1BFBA0)
text_b = "\n".join(f"{mn} {ops}" for _, mn, ops, _, _ in seq_b)
cs_b = {t for _, t in calls_of(seq_b)}
check("S7.6f1bfba0-gate-0x400", "+ 0x400]" in text_b, "存档名在场门 cmp [ecx+0x400],0")
check("S7.6f1bfba0-0x424", "+ 0x424]" in text_b, "lea eax,[ecx+0x424] 摘要域站在体")
check("S7.6f1bfba0-calls", {0x6F0512E0, 0x6F051310, 0x6F050D00} <= cs_b,
      f"FUN_6f0512e0/6f051310/6f050d00 三站在体 {sorted(hex(t) for t in cs_b)}")
o = img.va2off(0x6F050D00)
check("S7.6f050d00-thunk-6f0516f0", img.data[o:o + 5] == bytes.fromhex("e9eb090000"),
      "jmp 0x6f0516f0（thunk 闭合 Ghidra 伪码名 thunk_FUN_6f0516f0）")
seq_x = body_seq(0x6F2E4220)
o = img.va2off(0x6F2E4220)
win_x = img.data[o:img.va2off(func_entry_range(0x6F2E4220)[1])]
check("S7.6f2e4220-leave-flag-clear", win_x.find(bytes.fromhex("8325e862b66ffe")) >= 0,
      "离场旗 &= 0xfffffffe（83 25 短形）站在体")
cs_x = {t for _, t in calls_of(seq_x)}
check("S7.6f2e4220-efa10-7d-dereg", 0x6F2EFA10 in cs_x, "FUN_6f2efa10（7d 注销面）站在体")
check("S7.6f2e4220-fa20×2-c20", 0x6F7C0420 in cs_x and 0x6F7C0C20 in cs_x, "拆 timer×2+FUN_6f7c0c20 布防站在体")

# ── S8 callers 全表（raw e0338e）────────────────────────────────────────
emit("")
emit("── S8 callers 全表（raw e0338e 九组）──")
raw = json.load(open(RAW_E, encoding="utf-8"))
expect_callers = {
    "0x6f2cd2e0": ["0x6f2d22f0"],
    "0x6f2d4120": ["0x6f2d22f0"],
    "0x6f2cbe60": ["0x6f2cc4b0"],
    "0x6f30d5c0": ["0x6f2dc570"],
    "0x6f286d40": ["0x6f2dc570"],
    "0x6f286d60": ["0x6f28c6e0", "0x6f2dc570"],
    "0x6f2821f0": ["0x6f282fc0", "0x6f283540", "0x6f2848d0", "0x6f2856d0", "0x6f2998f0",
                   "0x6f2d4740", "0x6f2d63f0", "0x6f2d68b0"],
    "0x6f1bfba0": ["0x6f1c5bb0", "0x6f282fc0", "0x6f2dbb90", "0x6f392990"],
    "0x6f2e4220": ["0x6f2c8c90"],
}
got = {}
for r in raw["results"]:
    if r.get("call", {}).get("tool") != "procedure_callers":
        continue
    inner = json.loads(r["result"]["content"][0]["text"])
    got[r["call"]["args"]["procedure"]] = inner.get("normalized_result")
for k, v in expect_callers.items():
    check(f"S8.callers-{k}", got.get(k) == v, f"{got.get(k)}")

emit("")
total = len(CHECKS)
fails = sum(1 for _, ok in CHECKS if not ok)
emit(f"断言 {total - fails}/{total} PASS" + ("" if fails == 0 else f"  FAIL={fails}"))


def main():
    if "--write" in sys.argv:
        payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
        with open(SUMMARY_REL, "wb") as f:
            f.write(payload)
        print(f"written {SUMMARY_REL} sha256={hashlib.sha256(payload).hexdigest()}")
        return 0
    if "--check" in sys.argv:
        payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
        disk = open(SUMMARY_REL, "rb").read()
        if disk == payload:
            print("CHECK OK", hashlib.sha256(disk).hexdigest())
            return 0
        print("CHECK MISMATCH")
        return 1
    print("\n".join(EMIT_LINES))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
