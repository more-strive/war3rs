# -*- coding: utf-8 -*-
"""RENDER-SKIRT4-EV 探针（render worldrender 台账 R160）：R159 沿留③闭合＝
+0x288 第三容器布局全图＝terrain ctx ShadowTexture[] 记录数组容器（增补九 B1 既档语义 join）。

用法：
  python -I evidence/parsers/probe_render_skirt4_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt4_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt4_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝第三容器布局全图静态站级面全库零在档〔增补九 B1/B5 已载语义面＝引用
不重证；R159 边界发现＝推定同构〕＝空洞＝本刀补静态钉＋join。零 REA job〔零桥
capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、
零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 布局＝第三容器 {+0x288 容量, +0x28c 记录数(=块数), +0x290 数组基址, +0x294 粒度}；
     条目（rec）步 0x10＝{+0 col, +4 row, +8 纹理对象, +0xc ctx}（增补九 B1 既档 join）；
     ctor 零初始化站串延伸 +0x290@0x6f70c2eb/+0x294@0x6f70c2f5（R159 十二站串续）＝
     四域全在串内；域界＝0x6f70c2ff lea ecx,[ebx+0x29c]＋call 0x6f70b850＝下一成员
     子对象构造（非容器）。
  D2 FUN_6f7217b0 own-body [0x6f7217b0,0x6f721857) 167B 裸 ret＝**第三容器拆卸/重置体**
     （增补九 B1 既档语义·own-body 静态面本刀登记）：[+0x28c]>0 遍历（步 0x10）·
     [条目+8] 非零→FUN_6f0e3830→清 rec+8＋[esi+0x104]+edx+0x78 清旗（块+0x78=rec 反清·
     edx 步 0x94）→[+0x290] 非零→FUN_6f1205ce(eax,-2,0x6fbb3b34('.?AUShadowTexture@@'),0)
     缓冲释放→三域清零站 0x6f721833/0x6f72183d/0x6f721847。
  D3 创建体对合＝FUN_6f72abd0（增补九 B1 既档）lea esi,[edi+0x288]@0x6f72abf0＋
     cmp [edi+0x28c],0＋五站 [edi+0x290] 遍历段（rec 四域写+FUN_6f0e37e0 创建·
     增补九既档）＋0x6f72abe5 call FUN_6f7217b0＝「拆卸后全量重建」站级复验。
  D4 caller 普查＝FUN_6f7217b0 E8 恰 3 {0x6f721032∈FUN_6f720e20（新宿主站级）/
     0x6f72abe5∈FUN_6f72abd0/0x6f739169∈FUN_6f738ed0＝增补九 I8 创建站宿主·
     本刀补其库内直呼证据}＋E9 零＋imm32 零；FUN_6f0e3830 E8 恰 1＝0x6f7217e0
     ∈FUN_6f7217b0（唯一调用者＝拆卸体）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt4-ev.txt")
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


# ---------- D1 ctor 站串延伸＋域界 ----------
s1 = ins_map(0x6F70C2D7, 0x35)
CTOR_EXT = [(0x6F70C2D7, "0x288"), (0x6F70C2E1, "0x28c"),
            (0x6F70C2EB, "0x290"), (0x6F70C2F5, "0x294")]
ok_ctor = all(s1.get(a) == ("mov", f"dword ptr [ebx + {d}], 0") for a, d in CTOR_EXT)
check("D1.ctor", ok_ctor,
      "第三容器四域 ctor 零初始化站＝+0x288@0x6f70c2d7/+0x28c@0x6f70c2e1/"
      "+0x290@0x6f70c2eb/+0x294@0x6f70c2f5（R159 十二站串续两站）＝四域全在串内")
check("D1.domain", s1.get(0x6F70C2FF) == ("lea", "ecx, [ebx + 0x29c]")
      and s1.get(0x6F70C305) == ("call", "0x6f70b850"),
      "域窗边界＝+0x29c 起下一成员＝子对象构造 call 形（FUN_6f70b850）＝第三容器止于 +0x297")

# ---------- D2 FUN_6f7217b0 own-body ----------
blob = rb(0x6F7217B0, 0xAF)
s2 = ins_map(0x6F7217B0, 0xA7)
check("D2.extent", len(blob) == 0xAF and s2.get(0x6F721856) == ("ret", "")
      and rb(0x6F721856, 1) == b"\xc3" and blob[0xA7:0xAF] == b"\xcc" * 8,
      "167B·裸 ret @0x6f721856（c3）·尾随 cc×8·sha="
      + hashlib.sha256(blob[:0xA7]).hexdigest()[:16] + "…")
check("D2.gate", s2.get(0x6F7217BA) == ("cmp", "dword ptr [esi + 0x28c], ebx")
      and s2.get(0x6F7217C0) == ("jbe", "0x6f72181a")
      and s2.get(0x6F7217D0) == ("mov", "eax, dword ptr [esi + 0x290]")
      and s2.get(0x6F7217D6) == ("mov", "eax, dword ptr [edi + eax + 8]"),
      "[esi+0x28c]（记录数）>0 才遍历；eax=[esi+0x290] 数组基址；条目步 0x10·读 [条目+8]")
check("D2.release", s2.get(0x6F7217E0) == ("call", "0x6f0e3830")
      and s2.get(0x6F7217EE) == ("mov", "dword ptr [edi + eax + 8], 0")
      and s2.get(0x6F7217F6) == ("mov", "eax, dword ptr [esi + 0x104]")
      and s2.get(0x6F721800) == ("mov", "dword ptr [ecx + eax + 0x78], 0")
      and s2.get(0x6F721808) == ("add", "ecx, 0x94"),
      "rec+8 纹理对象非零→FUN_6f0e3830 释放→清 rec+8；块反清旗 [esi+0x104]+edx+0x78=0"
      "（edx 步 0x94＝块+0x78=rec 反写清·增补九 B1「块 +0x78=rec」对合）")
check("D2.freebuf", s2.get(0x6F72181A) == ("mov", "eax, dword ptr [esi + 0x290]")
      and s2.get(0x6F721824) == ("push", "0")
      and s2.get(0x6F721826) == ("push", "-2")
      and s2.get(0x6F721828) == ("push", "0x6fbb3b34")
      and s2.get(0x6F72182D) == ("push", "eax")
      and s2.get(0x6F72182E) == ("call", "0x6f1205ce"),
      "缓冲释放＝FUN_6f1205ce(基址, -2, 0x6fbb3b34, 0)＝tag '.?AUShadowTexture@@'"
      "（增补九 B1 既档 join·释放原语既档）")
check("D2.wipe", s2.get(0x6F721833) == ("mov", "dword ptr [esi + 0x288], 0")
      and s2.get(0x6F72183D) == ("mov", "dword ptr [esi + 0x28c], 0")
      and s2.get(0x6F721847) == ("mov", "dword ptr [esi + 0x290], 0"),
      "三域清零站 0x6f721833/0x6f72183d/0x6f721847＝R159 普查 +0x288/+0x28c/+0x290 W 站宿主定谳"
      "（+0x294 粒度不清＝同 FUN_6f735030 Reserve 粒度保留形）")


# ---------- D3 创建体对合（字节级钉；0x6f72abe0 前为零数据区·ins_map 起点错位坑改字节断言） ----------
b_call = rb(0x6F72ABE5, 5)
rel = struct.unpack_from("<i", b_call, 1)[0]
ok_call = b_call[0] == 0xE8 and 0x6F72ABE5 + 5 + rel == 0x6F7217B0
b_lea = rb(0x6F72ABF0, 6)
ok_lea = b_lea == bytes.fromhex("8db788020000")
check("D3.rebuild", ok_call and ok_lea,
      "FUN_6f72abd0（创建体·增补九 B1 既档）内 0x6f72abe5 call FUN_6f7217b0（拆卸·字节 e8+rel32 复验）＋"
      "0x6f72abf0 lea esi,[edi+0x288]（字节 8d b7 88 02 00 00·容器基址取用）＝「拆卸后全量重建」站级复验")
s3b = ins_map(0x6F72AC96, 0x80)
CHECK_SEG = [
    (0x6F72AC96, "mov ecx, dword ptr [edi + 0x290]"),
    (0x6F72AD0B, "cmp eax, dword ptr [edi + 0x28c]"),
    (0x6F72ACBD, "mov dword ptr [eax + ebx + 0xc], edi"),
    (0x6F72ACD3, "mov edx, 0x10"),
    (0x6F72ACF0, "call 0x6f0e37e0"),
]
ok_seg = all(s3b.get(a) == ("mov" if o.startswith("mov") else ("cmp" if o.startswith("cmp") else "call"),
                             o.split(" ", 1)[1]) for a, o in CHECK_SEG)
check("D3.fill", ok_seg,
      "遍历段＝[edi+0x290] 基址上逐 rec（ebx 步 0x10）四域写（+0/+4 自 [edi+0x104] 网格、"
      "+0xc=ctx·0x6f72acbd）＋FUN_6f0e37e0(ECX=16,EDX=16,…) 创建（增补九 B1 既档 rec 四域 join）")


# ---------- D4 caller 普查 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
for t, name, expect in ((0x6F7217B0, "FUN_6f7217b0",
                         [0x6F721032, 0x6F72ABE5, 0x6F739169]),
                        (0x6F0E3830, "FUN_6f0e3830", [0x6F7217E0])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                hits.append(site)
    check(f"D4.{name}.e8", hits == expect,
          f"{name} E8 站＝{[hex(x) for x in hits]}"
          + ("＝拆卸体恰 3 宿主{FUN_6f720e20 新站级/FUN_6f72abd0 创建体/FUN_6f738ed0＝"
             "增补九 I8 创建站宿主·本刀补其库内直呼证据}" if name == "FUN_6f7217b0"
             else "＝唯一调用者＝拆卸体（新 callee 面闭合）"))
    e9 = 0
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE9:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                e9 += 1
    check(f"D4.{name}.e9", e9 == 0, "E9 零站")
    pat = struct.pack("<I", t)
    n_imm, start = 0, 0
    while True:
        i = raw_text.find(pat, start)
        if i < 0:
            break
        n_imm += 1
        start = i + 1
    check(f"D4.{name}.imm32", n_imm == 0, "imm32 绝对引用零站（负结论第二通道）")


# ---------- J join ----------
emit("")
emit("[J] 在档 join 与沿留更新")
emit("  增补九 B1/B5 既档＝第三容器语义面全在档（ShadowTexture 记录数组·rec{+0 col,+4 row,")
emit("    +8 纹理对象,+0xc ctx}·拆卸后全量重建·'.?AUShadowTexture@@'）＝引用不重证；")
emit("    本刀补＝own-body 静态面（extent/指令钉/三域清零站）＋caller 三宿主＋6f0e3830 唯一调用者")
emit("  FUN_6f1205ce＝既档释放原语（e0053/e0054/e0061 等）＝引用不重证")
emit("  FUN_6f0e3830＝增补九 I1 待桥 43 体在列（语义＝B1「逐记录 FUN_6f0e3830(rec+8)→")
emit("    FUN_6f0e6b40 入设备延迟释放队列」既档）＝own-body 仍待桥；本刀钉其唯一调用站")
emit("  FUN_6f720e20（拆卸体第三宿主）＝站级新登记·own-body 零转录＝沿留按需")
emit("  FUN_6f738ed0＝增补九 I8 创建站宿主＝本刀补其 call FUN_6f7217b0 库内直呼证据")
emit("    （I8 之「6f738ed0 被谁引用」面不由此闭合＝维持原样）")
emit("  R159 沿留②′核转＝FUN_6f7217b0 own-body 本刀闭合（由②′自判顺带升级为主交付）")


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
