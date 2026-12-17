# -*- coding: utf-8 -*-
"""RENDER-SKIRT11-EV 探针（render worldrender 台账 R167）：大件族拆段启动＝
FUN_6f7400f0 前段静态面（帧块矩形并集累积＋块网格扫描·[vc+0x9cc] 新域补钉·步 0x94
块记录族既钉对合）＋extent 1036B 复验。

用法：
  python -I evidence/parsers/probe_render_skirt11_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt11_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt11_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝前段静态面全库零在档〔仅 R155/R166 站级登记〕＝空洞维持。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  前段结构＝cookie 0x6fb6a774（SEH·e0134 ④ 同款既档形）＋movdqa [0x6fa59570] 常量
     16B（累积矩形初值）→[vc+0x9cc] 新域清零站（[ebx+4]=0）→条目块矩形并集：遍历
     [vc+0x110]×[vc+0x114] 指针数组·条目 [eax+0x30]/[eax+0x34]（块矩形·R162 对合）
     四向 cmovg/cmovl min/max 累积 [ebp-0x58] 16B→块网格矩形（[vc+0xb4]>>2 列/
     [vc+0xb8]>>2−1 行 ±1 钳）→[vc+0x104] 块记录数组（步 0x94＝R162 FUN_6f7217b0
     同族既钉）双环扫描头＝**帧块矩形并集累积＋块网格扫描体**。
  extent＝[0x6f7400f0,0x6f7404fc) 1036B 裸 ret·331 条（R166 既钉复跑）；后段
     （双环体全形）＝沿留另批。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt11-ev.txt")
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


# ---------- 前段钉 ----------
blob = rb(0x6F7400F0, 0x410)
s1 = ins_map(0x6F7400F0, 0x128)
SEQ = [
    (0x6F7400F6, "mov eax, dword ptr [0x6fb6a774]"),
    (0x6F740100, "movdqa xmm0, xmmword ptr [0x6fa59570]"),
    (0x6F74010B, "lea ebx, [eax + 0x9cc]"),
    (0x6F740114, "mov dword ptr [ebx + 4], 0"),
    (0x6F74011B, "mov ecx, dword ptr [eax + 0x110]"),
    (0x6F740132, "mov ebx, dword ptr [eax + 0x114]"),
    (0x6F74013D, "mov edi, dword ptr [eax + 0x30]"),
    (0x6F740145, "mov edx, dword ptr [eax + 0x34]"),
    (0x6F74014A, "cmovg esi, dword ptr [ebp - 0x4c]"),
    (0x6F740154, "cmovg ecx, dword ptr [ebp - 0x50]"),
    (0x6F74015E, "cmovl edi, dword ptr [ebp - 0x54]"),
    (0x6F740168, "cmovl edx, dword ptr [ebp - 0x58]"),
    (0x6F74017C, "jne 0x6f740138"),
    (0x6F740181, "mov ebx, dword ptr [eax + 0xb4]"),
    (0x6F740196, "shr ebx, 2"),
    (0x6F74019D, "mov ebx, dword ptr [eax + 0xb8]"),
    (0x6F7401A6, "shr ebx, 2"),
    (0x6F7401E6, "imul eax, eax, 0x94"),
    (0x6F740210, "cmp esi, ecx"),
    (0x6F740212, "jg 0x6f7402bd"),
]
ok_seq = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ)
check("D1.seq", ok_seq,
      "前段全形＝cookie 0x6fb6a774（SEH·e0134 ④ 同款既档形）＋movdqa [0x6fa59570] 常量 "
      "16B（累积矩形初值）→**[vc+0x9cc] 新域清零站**（[ebx+4]=0）→条目块矩形并集：遍历 "
      "[vc+0x110]×[vc+0x114] 指针数组·条目 [eax+0x30]/[eax+0x34]（块矩形·R162 对合）四向 "
      "cmovg/cmovl min/max 累积 [ebp-0x58] 16B→块网格矩形（[vc+0xb4]>>2 列/[vc+0xb8]>>2−1 "
      "行 ±1 钳）→[vc+0x104] 块记录数组（步 0x94＝R162 FUN_6f7217b0 同族既钉）双环扫描头"
      "＝**帧块矩形并集累积＋块网格扫描体**＝[vc+0x9cc] 新域补钉（R159/R165 域图未列）")

# 常量 [0x6fa59570] 16B 内容（累积矩形初值）
const16 = rb(0x6FA59570, 16)
vals = struct.unpack_from("<4i", const16, 0)
check("D1.const", vals == (0xFFFF, 0xFFFF, 0, 0),
      f"[0x6fa59570] 16B 常量＝{[hex(v & 0xffffffff) for v in vals]}（dword 形·机器读数）＝"
      "累积矩形初值 {65535,65535,0,0}（min 初值 0xffff／max 初值 0 对偶＝cmovg/cmovl signed 累积族）")


# ---------- extent 复验 ----------
outs = []
for x in md.disasm(blob, 0x6F7400F0):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x410 and len(outs) == 331
      and outs[-1][0] == 0x6F7404FB and rb(0x6F7404FB, 1) == b"\xc3",
      "1036B·裸 ret @0x6f7404fb（c3）·331 条（R166 既钉复跑一致）＝大件拆段·后段（双环体"
      "全形）沿留另批")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F7400F0
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F73FBDA],
      f"FUN_6f7400f0 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（R155 D2 "
      "call 面既钉复验＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  cookie 0x6fb6a774＝e0134 ④ 既档（SEH cookie 形）＝引用不重证")
emit("  条目块矩形 [eax+0x30]/[eax+0x34]＝R162 FUN_6f7217b0 对象块矩形对合＝既钉 join")
emit("  [vc+0x104] 步 0x94 块记录族＝R162/R166 既钉对合（同数组族第三消费方）")
emit("  [vc+0x9cc]＝terrain ctx 域图新址（R159/R165 域图未列＝本刀补钉）")
emit("  FUN_6f737860（w41 R4 既档「cliff 模型 pass 逐视域体」）＝同带生态站级 join")
emit("  沿留＝FUN_6f7400f0 后段双环体全形（另批）／FUN_6f740500（1399B）/FUN_6f730a70／")
emit("    FUN_6f73fe30＝大件族维持")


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
