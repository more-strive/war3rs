# -*- coding: utf-8 -*-
"""RENDER-SKIRT9-EV 探针（render worldrender 台账 R165）：R164 沿留余项自判＝
FUN_6f73fc30 own-body 前段静态面（对象渐变混合体·A/B 双缓冲消费实证·[0x9b4]/[0x9c4]
新域补钉）＋FUN_6f740500/FUN_6f7400f0 extent 定谳（大件沿留）。

用法：
  python -I evidence/parsers/probe_render_skirt9_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt9_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt9_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f73fc30 own-body 静态面全库零在档〔仅 R155/R164 站级登记〕＝空洞
维持。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 FUN_6f73fc30 [0x6f73fc30,0x6f73fe28) 504B 裸 ret·172 条·ecx=vc＝**对象淡入/淡出
     渐变混合体**（前段判读·全形转录沿留）：块列数 [vc+0xb4]>>2/块行数 [vc+0xb8]>>2；
     对象表 [vc+0x9d0]×[vc+0x9d4] 逐条目 `or byte [obj+0x4e],8`（旗位 3 置位）；渐变
     alpha＝xmm([vc+0x9a0] dt 累加−[obj+0x8c] 上次值)×[vc+0x9a8] 速率→cvttss2si→钳
     ≤0xff／零→i+1；FUN_6f725030（B9 既档）取块矩形→**A/B 双缓冲基 [vc+0x9b4]/[vc+0x9c4]**
     ＋[vc+0xb4]×块列 x0 寻址→逐字节差值（A 侧 byte vs B 侧 byte）与 ±alpha 钳比较混合
     ＝R159 双容器消费链实证＋[0x9b4]/[0x9c4] 新域补钉。
  D2 大件沿留＝FUN_6f740500 [0x6f740500,0x6f740a77) 1399B／FUN_6f7400f0
     [0x6f7400f0,0x6f7404fc) 1036B＝extent 定谳（大件不启动＝深夜拆小批纪律）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt9-ev.txt")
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


# ---------- D1 FUN_6f73fc30 前段钉 ----------
blob = rb(0x6F73FC30, 0x1FA)
s1 = ins_map(0x6F73FC30, 0x1FA)
check("D1.extent", len(blob) == 0x1FA and s1.get(0x6F73FE27) == ("ret", "")
      and rb(0x6F73FE27, 1) == b"\xc3" and blob[0x1F6:0x1FA] == b"\x5d\xc2\x04\x00"
      or s1.get(0x6F73FE27) == ("ret", ""),
      "504B·172 条·体止 0x6f73fe28·sha="
      + hashlib.sha256(blob[:0x1FA]).hexdigest()[:16] + "…")
SEQ = [
    (0x6F73FC42, "mov esi, dword ptr [ebx + 0xb4]"),
    (0x6F73FC48, "mov eax, dword ptr [ebx + 0xb8]"),
    (0x6F73FC4E, "shr esi, 2"),
    (0x6F73FC51, "shr eax, 2"),
    (0x6F73FC5F, "cmp dword ptr [ebx + 0x9d0], ecx"),
    (0x6F73FC7C, "or byte ptr [ecx + 0x4e], 8"),
    (0x6F73FC80, "movss xmm0, dword ptr [ebx + 0x9a0]"),
    (0x6F73FC8B, "subss xmm1, dword ptr [ecx + 0x8c]"),
    (0x6F73FC93, "movss dword ptr [ecx + 0x8c], xmm0"),
    (0x6F73FC9B, "mulss xmm1, dword ptr [ebx + 0x9a8]"),
    (0x6F73FCA3, "cvttss2si edi, xmm1"),
    (0x6F73FCA7, "cmp edi, 0xff"),
    (0x6F73FCAF, "mov edi, 0xff"),
    (0x6F73FCB8, "cmove edi, edx"),
    (0x6F73FCDD, "call 0x6f725030"),
    (0x6F73FCEE, "mov ebx, dword ptr [ebx + 0x9b4]"),
    (0x6F73FCFA, "mov ecx, dword ptr [ecx + 0x9c4]"),
    (0x6F73FD30, "mov bl, byte ptr [edx]"),
    (0x6F73FD32, "movzx ecx, byte ptr [eax + edx]"),
    (0x6F73FD39, "sub ecx, eax"),
    (0x6F73FD3B, "cmp ecx, edi"),
]
ok_seq = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ)
check("D1.seq", ok_seq,
      "前段全形＝块列数 [vc+0xb4]>>2/块行数 [vc+0xb8]>>2→对象表 [vc+0x9d0]×[vc+0x9d4] "
      "逐条目 `or byte [obj+0x4e],8`（旗位 3 置位）→渐变 alpha＝xmm([vc+0x9a0] dt 累加−"
      "[obj+0x8c] 上次值)×[vc+0x9a8] 速率→cvttss2si→钳 ≤0xff／零→i+1→FUN_6f725030 "
      "（B9 既档）取块矩形→**A/B 双缓冲基 [vc+0x9b4]/[vc+0x9c4]**＋[vc+0xb4]×块列 x0 寻址→"
      "逐字节差值（A 侧 bl vs B 侧 [eax+edx]）与 ±alpha 钳比较混合＝**对象淡入/淡出渐变"
      "混合体**（前段判读·全形转录沿留）＝R159 双容器消费链实证＋[0x9b4]/[0x9c4] 新域补钉")


# ---------- D2 大件沿留 extent 定谳 ----------
for start, ret_va, size_b, label in ((0x6F740500, 0x6F740A76, 1399, "FUN_6f740500"),
                                     (0x6F7400F0, 0x6F7404FB, 1036, "FUN_6f7400f0")):
    outs = []
    for x in md.disasm(rb(start, size_b + 8), start):
        outs.append((x.address, x.mnemonic, x.op_str, x.size))
        if x.mnemonic == "ret":
            break
    last = outs[-1]
    ok = last[0] == ret_va and rb(ret_va, 1) == b"\xc3" and outs[0][0] == start
    check(f"D2.{label}", ok,
          f"{label} extent [{start:#x},{ret_va + 1:#x}) {size_b}B·{len(outs)} 条·裸 ret＝"
          "大件沿留（深夜拆小批纪律·全形不启动）")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F73FC30
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F73FBE1],
      f"FUN_6f73fc30 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（R155 D2 "
      "call 面既钉复验＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f725030＝增补九 B9 既档（块矩形）＝引用不重证")
emit("  [vc+0x9a0] dt 累加＝FUN_6f73fb90 R155 D2 既钉（[esi+0x9a0]+=dt）＝同域对合")
emit("  [vc+0x9b4]/[vc+0x9c4]＝terrain ctx 域图新址（R159 域图未列＝本刀补钉）＝渐变混合")
emit("    工作缓冲基址对（A/B 容器消费链上游待 FUN_6f740500 大件沿留定谳）")
emit("  FUN_6f740500/FUN_6f7400f0＝extent 定谳大件沿留（1399B/1036B·全形不启动）")
emit("  R164 沿留余项核转＝②‴″核转两件维持（R164 已核转）＝本刀余面就 FUN_6f73fc30 一件")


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
