# -*- coding: utf-8 -*-
"""RENDER-SKIRT-EV 探针（render worldrender 台账 R155）：增补九 I 未决⑥闭合＝
脏窗字节数组 ctx+0x280 生产与重建链体级（FUN_6f715ae0 羽化体＋FUN_6f73fb90 帧驱动体＋FUN_6f73fe30 宿主尾段）。

用法：
  python -I evidence/parsers/probe_render_skirt_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt_ev.py --check  # 校验盘面摘要字节一致

面（任务面「裙边体／阴影贴图子系统＋块级 quad 源」对账＝增补九 G 销案表三项已闭合〔裙边
恒早退 A1／阴影贴图数据面 B 节／块级 quad 源 B9〕＋w44⑧ F 节已落码＝本刀只做增补九 I6
余项＝脏窗数组生产链体级；查库先行＝FUN_6f715ae0 全库零在档（仅 I6 提及）＝空洞成立；
FUN_6f73fb90/FUN_6f73fe30 own-body 零在档＝补证。零 REA job〔零桥 capstone PE 直读＋
unicorn 真字节执行〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、
零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 FUN_6f715ae0 [0x6f715ae0,0x6f715bcf) 239B 裸 ret·ecx=ctx·零 call 纯内存体＝
     **脏窗数组 16×16 块边界 1-texel box 羽化体**（模型×unicorn 七场景对拍全符）：
     w=[+0x260]−[+0x258]、h=[+0x264]−[+0x25c]（texel 跨度差值；x0/y0 只进差值）；
     数组基 [ctx+0x280]，**列主序列宽 h**（addr(col,row)=base+col·h+row；B2 行距=h 对合）；
     循环一（w>0x10）：N1=((w−17)>>4)+1 个列边界对（列 16r+15 与 16r+16）逐行 y∈[0,h)
     配对平均写回两列；循环二（h>0x10 且 w>0）：N2=((h−17)>>4)+1 个行边界对
     （行 16i+15 与 16i+16）逐列 c∈[0,w) 配对平均写回两行；舍入=floor((a+b)/2)
     （cdq/sub/sar 形，字节非负＝(a+b)>>1）。
  D2 FUN_6f73fb90 [0x6f73fb90,0x6f73fc24) 148B ret 4·ecx=ctx·[ebp+8]=dt float＝
     **帧驱动每帧体**：[esi+0x99c]==0 门＋[0x6fbedf30] 全局时间戳节流（now−last≥0x3e8ms
     才 FUN_6f7400b0(0)＝秒级任务节流）；[esi+0x9a0]+=dt 累加；FUN_6f7400f0／FUN_6f73fc30；
     对象表 [esi+0x9d0]×[esi+0x9d4][i] 旗 [obj+0x4e]&1 置位才 FUN_6f7425e0(obj)；
     末站 FUN_6f740a80＋FUN_6f73fe30（块矩形累积→脏窗重建宿主）。
  D3 FUN_6f73fe30 尾段（宿主＝块矩形累积→脏窗重建；帧首 movdqu 清零 [esi+0x248..0x267]
     两矩形；遍历对象表 FUN_6f725030 累积〔B9 在档〕＋旗清 and 0xfb；尾门 w,h>0→
     双容器 [esi+0x268]/[esi+0x278] reserve 到 w·h（分配原语 FUN_6f031430/FUN_6f0355e0
     既档）→FUN_6f740500→FUN_6f71e670（e0340 在档·terrain ctx 平均混合核）→
     FUN_6f715ae0（羽化·本刀 D1）→FUN_6f742500（B5 在档·像素矩形→块集分派））。
  D4 caller 普查双通道：两体 E8 各恰 1 站（0x6f740091＝fe30 内羽化站／0x6f714d8d＝
     FUN_6f714d10 帧内序〔增补十六 A 在档对合〕）＋E9 零＋imm32 绝对引用零。
"""
import hashlib
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt-ev.txt")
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
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- E1 FUN_6f715ae0 羽化体 extent/指令钉（[0x6f715ae0,0x6f715bcf) 239B 裸 ret） ----------
blob = rb(0x6F715AE0, 0xF2)
s1 = ins_map(0x6F715AE0, 0xEF)
check("E1.extent", len(blob) == 0xF2 and s1.get(0x6F715BCE) == ("ret", "")
      and rb(0x6F715BCE, 1) == b"\xc3" and blob[0xEF:0xF2] == b"\xcc\x53\x56",
      "239B·裸 ret @0x6f715bce（c3）·尾随 cc 53 56（下件序言）·sha="
      + hashlib.sha256(blob[:0xEF]).hexdigest()[:16] + "…")
check("E1.fields", s1.get(0x6F715AEB) == ("mov", "edx, dword ptr [eax + 0x260]")
      and s1.get(0x6F715AF1) == ("mov", "ebx, dword ptr [eax + 0x264]")
      and s1.get(0x6F715AF7) == ("sub", "edx, dword ptr [eax + 0x258]")
      and s1.get(0x6F715AFD) == ("sub", "ebx, dword ptr [eax + 0x25c]"),
      "w=[+0x260]−[+0x258]、h=[+0x264]−[+0x25c]（texel 跨度差值）")
check("E1.gate1", s1.get(0x6F715B0C) == ("cmp", "edx, 0x10")
      and s1.get(0x6F715B0F) == ("jle", "0x6f715b82")
      and s1.get(0x6F715B11) == ("mov", "eax, dword ptr [eax + 0x280]")
      and s1.get(0x6F715B19) == ("shl", "esi, 4"),
      "循环一门 w>0x10；数组基 [ctx+0x280]；esi=h·16＝外环步长")
check("E1.avg", s1.get(0x6F715B4F) == ("cdq", "")
      and s1.get(0x6F715B50) == ("sub", "eax, edx")
      and s1.get(0x6F715B52) == ("sar", "eax, 1"),
      "内环舍入＝cdq/sub/sar 形 floor((a+b)/2)（字节非负＝(a+b)>>1）")
check("E1.gate2", s1.get(0x6F715B82) == ("cmp", "ebx, 0x10")
      and s1.get(0x6F715B85) == ("jle", "0x6f715bc8")
      and s1.get(0x6F715BA7) == ("lea", "ecx, [ecx + 0x10]")
      and s1.get(0x6F715BB8) == ("mov", "byte ptr [ecx - 0x10], al"),
      "循环二门 h>0x10；内环步长 16 字节（行边界对相邻行）")
check("E1.nocall", all(m != "call" for _, (m, _) in s1.items()),
      "零 call＝纯内存体（uc 执行零替身需求）")


# ---------- E2 模型×unicorn 七场景对拍（羽化语义机械钉） ----------
def model_feather(base_arr, w, h):
    """独立模型（不读 asm 文字；行为假设＝16×16 块边界 1-texel box 羽化）。"""
    arr = bytearray(base_arr)
    if w > 16:
        n1 = ((w - 17) >> 4) + 1
        for r in range(n1):
            c_hi = 16 + r * 16
            c_lo = c_hi - 1
            for y in range(h):
                m_ = (arr[c_lo * h + y] + arr[c_hi * h + y]) >> 1
                arr[c_lo * h + y] = m_
                arr[c_hi * h + y] = m_
    if h > 16:
        n2 = ((h - 17) >> 4) + 1
        for c in range(w):
            for i in range(n2):
                y = 15 + i * 16
                m_ = (arr[c * h + y] + arr[c * h + y + 1]) >> 1
                arr[c * h + y] = m_
                arr[c * h + y + 1] = m_
    return arr


def seed(i):
    return (i * 7 + 13) & 0xFF


import importlib.util
from pathlib import Path

_spec = importlib.util.spec_from_file_location("uc_emu32", os.path.join(HERE, "uc_emu32.py"))
UC = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(UC)

CTX = 0x51600000
ARR = 0x51700000
_M = UC.Machine(GAME)
_M.mu.mem_map(CTX, 0x1000)
_M.mu.mem_map(ARR, 0x10000)


def run_feather(x0, y0, x1, y1, arr_bytes):
    for off, val in ((0x258, x0), (0x25C, y0), (0x260, x1), (0x264, y1), (0x280, ARR)):
        _M.mu.mem_write(CTX + off, struct.pack("<I", val & 0xFFFFFFFF))
    _M.mu.mem_write(ARR, bytes(arr_bytes))
    _M.call(0x6F715AE0, ecx=CTX, max_insns=200000)
    return bytes(_M.mu.mem_read(ARR, len(arr_bytes)))


SCENARIOS = [
    ("S1 w=32 h=32 x0=y0=0", 0, 0, 32, 32),
    ("S2 w=48 h=16 x0=y0=0", 0, 0, 48, 16),
    ("S3 w=16 h=48 x0=y0=0", 0, 0, 16, 48),
    ("S4 w=17 h=17 x0=y0=0", 0, 0, 17, 17),
    ("S5 w=33 h=33 x0=y0=0", 0, 0, 33, 33),
    ("S6 w=32 h=32 x0=16 y0=32", 16, 32, 48, 64),
    ("S7 w=32 h=32 x0=-32", -32, 0, 0, 32),
]
for label, x0, y0, x1, y1 in SCENARIOS:
    w, h = x1 - x0, y1 - y0
    bs = bytearray(seed(i) for i in range(w * h))
    want = bytes(model_feather(bs, w, h))
    got = run_feather(x0, y0, x1, y1, bs)
    changed = sum(1 for i in range(len(bs)) if got[i] != bs[i])
    check(f"E2.{label.split()[0]}", got == want,
          f"{label} 真字节==独立模型逐字节（changed={changed}）")


# ---------- E3 FUN_6f73fb90 帧驱动体 extent/指令钉（[0x6f73fb90,0x6f73fc24) 148B ret 4） ----------
blob3 = rb(0x6F73FB90, 0x9C)
s3 = ins_map(0x6F73FB90, 0x9C)
check("E3.extent", len(blob3) == 0x9C and s3.get(0x6F73FC21) == ("ret", "4")
      and rb(0x6F73FC21, 3) == bytes.fromhex("c20400") and blob3[0x94:0x9C] == b"\xcc" * 8,
      "148B·ret 4 @0x6f73fc21（c2 04 00）·尾随 cc×8·sha="
      + hashlib.sha256(blob3[:0x94]).hexdigest()[:16] + "…")
check("E3.throttle", s3.get(0x6F73FB97) == ("cmp", "dword ptr [esi + 0x99c], 0")
      and s3.get(0x6F73FBA7) == ("sub", "edx, dword ptr [0x6fbedf30]")
      and s3.get(0x6F73FBAD) == ("cmp", "edx, 0x3e8")
      and s3.get(0x6F73FBB9) == ("mov", "dword ptr [0x6fbedf30], eax"),
      "[esi+0x99c]==0 门＋[0x6fbedf30] 时间戳节流（now−last≥1000ms 才秒级任务）")
check("E3.dt", s3.get(0x6F73FBC3) == ("movss", "xmm0, dword ptr [esi + 0x9a0]")
      and s3.get(0x6F73FBCD) == ("addss", "xmm0, dword ptr [ebp + 8]")
      and s3.get(0x6F73FBD2) == ("movss", "dword ptr [esi + 0x9a0], xmm0"),
      "[esi+0x9a0]+=dt 累加（[ebp+8]=dt float）")
check("E3.table", s3.get(0x6F73FBE8) == ("cmp", "dword ptr [esi + 0x9d0], edi")
      and s3.get(0x6F73FBF0) == ("mov", "eax, dword ptr [esi + 0x9d4]")
      and s3.get(0x6F73FBF9) == ("test", "byte ptr [eax + 0x4e], 1"),
      "对象表 [esi+0x9d0]×[esi+0x9d4][i]；旗 [obj+0x4e]&1 置位才 FUN_6f7425e0")
CALLFACE = [(0x6F73FBA0, "0x6f154d30"), (0x6F73FBBE, "0x6f7400b0"), (0x6F73FBDA, "0x6f7400f0"),
            (0x6F73FBE1, "0x6f73fc30"), (0x6F73FC02, "0x6f7425e0"), (0x6F73FC12, "0x6f740a80"),
            (0x6F73FC19, "0x6f73fe30")]
ok_face = all(s3.get(a) == ("call", t) for a, t in CALLFACE)
check("E3.callface", ok_face, "call 面七站钉：154d30（时间源）／7400b0（e0259 在档）／7400f0／"
      "73fc30／7425e0／740a80（零在档）／73fe30（宿主）")


# ---------- E4 FUN_6f73fe30 宿主尾段钉（羽化站前后） ----------
s4 = ins_map(0x6F73FE74, 0x230)
check("E4.clear", s4.get(0x6F73FE74) == ("movdqu", "xmmword ptr [ebx], xmm0")
      and s4.get(0x6F73FE78) == ("movdqu", "xmmword ptr [esi + 0x258], xmm0"),
      "帧首 movdqu 清零 [esi+0x248..0x267] 两矩形（每帧重建累积矩形）")
check("E4.accum", s4.get(0x6F73FEBD) == ("call", "0x6f725030")
      and s4.get(0x6F73FFA5) == ("and", "byte ptr [eax + 0x4e], 0xfb"),
      "遍历对象表 FUN_6f725030（B9 在档）累积块矩形＋旗清 and 0xfb")
check("E4.tailgate", s4.get(0x6F73FFBC) == ("mov", "eax, dword ptr [esi + 0x264]")
      and s4.get(0x6F73FFC8) == ("sub", "eax, dword ptr [esi + 0x25c]")
      and s4.get(0x6F73FFCE) == ("sub", "edi, dword ptr [esi + 0x258]"),
      "尾门读累积矩形差（w,h 与 D1 域同源）")
check("E4.reserve", s4.get(0x6F73FFE7) == ("lea", "ecx, [esi + 0x268]")
      and s4.get(0x6F740034) == ("lea", "ecx, [esi + 0x278]")
      and s4.get(0x6F740001) == ("call", "0x6f031430")
      and s4.get(0x6F740026) == ("call", "0x6f0355e0"),
      "双容器 [esi+0x268]/[esi+0x278] reserve 到 w·h（分配原语 6f031430/6f0355e0 既档）")
check("E4.quad", s4.get(0x6F740083) == ("call", "0x6f740500")
      and s4.get(0x6F74008A) == ("call", "0x6f71e670")
      and s4.get(0x6F740091) == ("call", "0x6f715ae0")
      and s4.get(0x6F740099) == ("call", "0x6f742500"),
      "尾四连：740500→71e670（e0340 平均混合核）→715ae0（D1 羽化）→742500（B5 块集分派）")


# ---------- E5 caller 普查双通道（E8 恰1／E9 零／imm32 零） ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
TARGETS = {0x6F715AE0: "FUN_6f715ae0", 0x6F73FB90: "FUN_6f73fb90"}
EXPECT = {0x6F715AE0: [0x6F740091], 0x6F73FB90: [0x6F714D8D]}
for opcode, label in ((0xE8, "call"), (0xE9, "jmp")):
    hits = {t: [] for t in TARGETS}
    for i in range(len(raw_text) - 5):
        if raw_text[i] == opcode:
            rel = struct.unpack_from("<i", raw_text, i + 1)[0]
            site = sva + i
            tgt = site + 5 + rel
            if tgt in hits:
                hits[tgt].append(site)
    for t, name in TARGETS.items():
        if label == "call":
            check(f"E5.{name}.e8", hits[t] == EXPECT[t],
                  f"{label} 站恰预期：{[hex(x) for x in hits[t]]}（6f740091=fe30 内羽化站／"
                  f"6f714d8d=714d10 帧内序·增补十六 A 在档对合）")
        else:
            check(f"E5.{name}.e9", len(hits[t]) == 0, f"{label} 零站")
for t, name in TARGETS.items():
    pat = struct.pack("<I", t)
    n_imm, start = 0, 0
    while True:
        i = raw_text.find(pat, start)
        if i < 0:
            break
        n_imm += 1
        start = i + 1
    check(f"E5.{name}.imm32", n_imm == 0, "imm32 绝对引用零站（数据表引用零·负结论第二通道）")


# ---------- J 在档/零在档 join ----------
emit("")
emit("[J] 在档引用 vs 零在档沿留")
emit("  FUN_6f71e670＝e0340.md 在档（terrain ctx 平均混合核 343B/11blk·16 位饱和平均混合·")
emit("    站 {0x6f71e6a7 [+0x258]、0x6f71e6ed [+0x248]}）＝引用不重证")
emit("  FUN_6f7400b0＝e0259.md 在档（脏标/上传前置·ctx+0x99c 域）＝引用不重证")
emit("  FUN_6f742500＝e0300 增补九 B5 在档（像素矩形→块集分派）＝引用不重证")
emit("  FUN_6f725030＝e0300 增补九 B9 在档（块矩形 block_rect）＝引用不重证")
emit("  FUN_6f154d30＝39 档在档（引擎时间源）／FUN_6f0355e0・FUN_6f031430＝分配原语既档＝引用不重证")
emit("  FUN_6f740a80＝全库零在档（own-body 未转录）＝沿留按需")
emit("  FUN_6f740500／FUN_6f7400f0／FUN_6f73fc30＝站级在档（w44g 摘要宿主表）own-body 零在档＝沿留按需")
emit("  [esi+0x268]/[esi+0x278] 双容器布局全图＝沿留按需（本刀只钉 reserve 形）")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
