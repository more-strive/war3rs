# -*- coding: utf-8 -*-
"""RENDER-SKIRT14-EV 探针（render worldrender 台账 R170）：大件族拆段续启＝
FUN_6f740500 前段静态面（渐变缓冲列基址准备体·旗位 3 门·四列基址组）＋extent 1399B 复验。

用法：
  python -I evidence/parsers/probe_render_skirt14_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt14_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt14_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝前段静态面全库零在档〔R159/R164/R166 站级登记＝引用〕＝空洞维持。零
REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  前段结构＝cookie 0x6fb6a774（SEH 既档形）→高域 `[vc+0x264]−[vc+0x25c]`（累积矩形
     高·增补二十三 D 既钉同源）→对象表 [vc+0x9d0]×[vc+0x9d4] 逐条目 **`test byte
     [obj+0x4e], 8`（旗位 3 门·门形＝R166 渐变混合体置位旗的下游消费）**→FUN_6f725030
     （B9 既档）块矩形→**四列基址组**＝[ebp-0x5c]/[-0x58]/[-0x54]/[-0x50]＝[vc+0x9c4]
     渐变缓冲基＋[vc+0xb4]×钳制列（x0−1..x0+2·列钳 [0,[vc+0xb8)−1]）＝**条目渐变采样
     窗准备**（[0x9c4] 缓冲＝R165/R166 既钉渐变工作缓冲对 B 侧）。
  extent＝[0x6f740500,0x6f740a77) 1399B 裸 ret·444 条（R166 既钉复跑）；后段
     （0x6f740640 之后·采样窗消费/行环）＝沿留另批。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt14-ev.txt")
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
blob = rb(0x6F740500, 0x580)
s1 = ins_map(0x6F740500, 0x140)
SEQ = [
    (0x6F740509, "mov eax, dword ptr [0x6fb6a774]"),
    (0x6F740524, "mov eax, dword ptr [ebx + 0x264]"),
    (0x6F74052A, "sub eax, dword ptr [ebx + 0x25c]"),
    (0x6F740533, "cmp dword ptr [ebx + 0x9d0], ecx"),
    (0x6F740550, "test byte ptr [eax + 0x4e], 8"),
    (0x6F740554, "je 0x6f740a53"),
    (0x6F740584, "call 0x6f725030"),
    (0x6F74058F, "mov ecx, dword ptr [ebx + 0xb4]"),
    (0x6F740595, "mov esi, dword ptr [ebx + 0x9c4]"),
    (0x6F7405A6, "mov eax, dword ptr [ebx + 0xb8]"),
    (0x6F7405B5, "imul eax, edi"),
    (0x6F7405BA, "add eax, esi"),
    (0x6F7405BC, "mov dword ptr [ebp - 0x5c], eax"),
    (0x6F7405D6, "imul eax, edi"),
    (0x6F7405DC, "add eax, esi"),
    (0x6F7405DE, "mov dword ptr [ebp - 0x58], eax"),
    (0x6F7405F8, "imul eax, edi"),
    (0x6F7405FE, "add eax, esi"),
    (0x6F740600, "mov dword ptr [ebp - 0x54], eax"),
    (0x6F74061A, "imul eax, edi"),
    (0x6F740620, "add eax, esi"),
    (0x6F740622, "mov dword ptr [ebp - 0x50], eax"),
]
ok_seq = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ)
check("D1.seq", ok_seq,
      "前段全形＝cookie 0x6fb6a774（SEH 既档形）→高域 [vc+0x264]−[vc+0x25c]（增补二十三 D "
      "既钉同源）→对象表 [vc+0x9d0]×[vc+0x9d4] 逐条目 `test byte [obj+0x4e], 8`（**旗位 3 "
      "门·门形＝R166 渐变混合体置位旗的下游消费**·零→0x6f740a53 下一对象）→FUN_6f725030 "
      "（B9 既档）块矩形→**四列基址组**＝[ebp-0x5c]/[-0x58]/[-0x54]/[-0x50]＝[vc+0x9c4] "
      "渐变缓冲基＋[vc+0xb4]×钳制列（x0−1..x0+2·列钳 [0,[vc+0xb8)−1]）＝**条目渐变采样窗"
      "准备**（[0x9c4] 缓冲＝R165/R166 既钉渐变工作缓冲对 B 侧）")

# ---------- extent 复验 ----------
outs = []
for x in md.disasm(blob, 0x6F740500):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x580 and len(outs) == 444
      and outs[-1][0] == 0x6F740A76 and rb(0x6F740A76, 1) == b"\xc3",
      "1399B·裸 ret @0x6f740a76（c3）·444 条（R166 既钉复跑一致）＝大件拆段·后段"
      "（0x6f740640 之后·采样窗消费/行环）沿留另批")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F740500
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F740083],
      f"FUN_6f740500 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fe30 尾四连站（R159 D4 "
      "既钉复验＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  cookie 0x6fb6a774＝e0134 ④ 既档（SEH cookie 形）＝引用不重证")
emit("  旗位 3 门＝R166 FUN_6f73fc30 置位旗的下游消费（渐变链闭环：fc30 置位→740500 门消费）")
emit("  FUN_6f725030＝增补九 B9 既档（块矩形）＝引用不重证")
emit("  [vc+0x9c4] 渐变缓冲基＝R165/R166 既钉（工作缓冲对 B 侧）＝域图既钉 join")
emit("  高域 [vc+0x264]−[vc+0x25c]＝增补二十三 D 既钉同源")
emit("  沿留＝FUN_6f740500 后段（0x6f740640 之后·采样窗消费/行环·另批）／FUN_6f730a70／")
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
