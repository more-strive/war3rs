# -*- coding: utf-8 -*-
"""RENDER-SKIRT5-EV 探针（render worldrender 台账 R161）：R160 沿留②′三件小批拼刀＝
FUN_6f721020 拆卸链体（假宿主勘正＋own-body 静态面）／FUN_6f73dca0 脏窗数组单点 getter
（全形·死码候选）／FUN_6f720e20 优先队列 pop 体（全形·假宿主正名）＋FUN_6f730a70 称谓勘正。

用法：
  python -I evidence/parsers/probe_render_skirt5_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt5_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt5_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝四件 own-body 静态面全库零在档〔仅本域 R159/R160 站级登记〕＝空洞维持。
零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  勘正两笔（机器读数为准）：①R160 D4「FUN_6f720e20＝拆卸体宿主」假宿主——0x6f721032
     真宿主＝FUN_6f721020（非标准序言 push esi/edi 致最近 55 8B EC 近似跳过＝坑族变体）；
     FUN_6f720e20＝优先队列 pop 体（与第三容器拆卸无关）。②R159 增补二十五 B3
     「FUN_6f730a70＝需求域累加站」称谓勘正＝add 双站系需求域**读和**统计站（非写累加）。
  D2 FUN_6f721020 [0x6f721020,0x6f721239) 537B 裸 ret＝**地形多容器统一拆卸链体**
     （call 6f7209c0→6f7218f0→6f7217b0（第三容器拆卸）→6f721860→6f721540＋两段
     [esi+0x78c]/[esi+0x790]→FUN_6f1205ce(-1,0x6f950b70,0) 释放）；caller E8 恰 2＝
     {0x6f70fca2∈FUN_6f70fc70（dtor·e0134 既档）/0x6f72ee8a∈FUN_6f72ee69（262B＝
     e0134「FUN_6f72ee70 装载级联」同一体·正名勘正候选）}＋E9/imm32 零。
  D3 FUN_6f73dca0 [0x6f73dca0,0x6f73dcf3) 83B ret 8＝**脏窗数组单点 getter**
     （ecx=ctx·[ebp+8]=y·[ebp+0xc]=x·四支界门·addr=base+col·h+row＝B2/羽化布局
     第三独立印证）；caller E8/E9/imm32 三通道全零＝死码候选（vt/间接归运行期界）。
  D4 FUN_6f720e20 [0x6f720e20,0x6f720edb) 187B ret 4＝**优先队列 pop 体**
     （[ebp+8] 出参两 dword＋尾元素下沉·按 byte [obj+4] 堆序·FUN_6f7362f0(1)）；
     caller E8 恰 1＝0x6f737736∈FUN_6f7376d4（178B 裸 ret·站级）。
  D5 FUN_6f730a70＝帧元素量统计体（读和段钉 [esi+0x9c0]+[esi+0x9b0]+[esi+0x27c]
     +[esi+0x26c]；extent>0x800 大体＝全形沿留）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt5-ev.txt")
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


def body(start, maxn):
    outs = []
    for x in md.disasm(rb(start, maxn), start):
        outs.append((x.address, x.mnemonic, x.op_str, x.size))
        if x.mnemonic == "ret":
            break
    return outs


# ---------- 勘正一：0x6f721032 真宿主＝FUN_6f721020（非标准序言 push esi/edi） ----------
b = rb(0x6F721020, 3)
s_1020 = ins_map(0x6F721020, 0x18)
check("X1.truehost", b[0] == 0x56 and b[1] == 0x57 and s_1020.get(0x6F721020) == ("push", "esi")
      and s_1020.get(0x6F721032) == ("call", "0x6f7217b0"),
      "0x6f721032 真宿主＝FUN_6f721020（序言 push esi/edi＝56 57 非 55 8B EC＝R160 host_of "
      "最近序言近似跳过它＝假宿主 FUN_6f720e20 勘正机械根源）")

# FUN_6f720e20 体不含 call 6f7217b0（勘正佐证）
s_e20 = ins_map(0x6F720E20, 0xB9)
check("X1.e20nocall", all(o != "0x6f7217b0" for _, (m, o) in s_e20.items() if m == "call"),
      "FUN_6f720e20 [0x6f720e20,0x6f720ed9) 体界内零 call 6f7217b0＝与第三容器拆卸无关")


# ---------- D2 FUN_6f721020 拆卸链体 ----------
blob = rb(0x6F721020, 0x225)
outs_1020 = body(0x6F721020, 0x225)
s_2 = ins_map(0x6F721020, 0x219)
check("D2.extent", len(blob) == 0x225 and len(outs_1020) == 140
      and outs_1020[-1][0] == 0x6F721238 and rb(0x6F721238, 1) == b"\xc3",
      "537B·裸 ret @0x6f721238（c3）·140 条·尾随 cc×8·sha="
      + hashlib.sha256(blob[:0x219]).hexdigest()[:16] + "…")
CALLCHAIN = [(0x6F721024, "0x6f7209c0"), (0x6F72102B, "0x6f7218f0"), (0x6F721032, "0x6f7217b0"),
             (0x6F721039, "0x6f721860"), (0x6F721040, "0x6f721540")]
ok_chain = all(s_2.get(a) == ("call", t) for a, t in CALLCHAIN)
check("D2.chain", ok_chain,
      "拆卸 call 链五站＝6f7209c0→6f7218f0→6f7217b0（第三容器拆卸·R160 既钉）→6f721860→6f721540")
ok_free = (s_2.get(0x6F721060) == ("call", "0x6f1205ce")
           and s_2.get(0x6F721058) == ("push", "-1")
           and s_2.get(0x6F72105A) == ("push", "0x6f950b70")
           and s_2.get(0x6F721065) == ("mov", "dword ptr [esi + 0x78c], 0")
           and s_2.get(0x6F72108A) == ("call", "0x6f1205ce")
           and s_2.get(0x6F72108F) == ("mov", "dword ptr [esi + 0x790], 0"))
check("D2.free", ok_free,
      "两段缓冲释放＝[esi+0x78c]/[esi+0x790]→FUN_6f1205ce(-1, 0x6f950b70, 0)（同原语异 tag·"
      "与第三容器 FUN_6f1205ce(-2,0x6fbb3b34,0) 对合）＝地形多容器统一拆卸链正名")


# ---------- D3 FUN_6f73dca0 脏窗数组单点 getter ----------
blob3 = rb(0x6F73DCA0, 0x57)
s3 = ins_map(0x6F73DCA0, 0x53)
check("D3.extent", len(blob3) == 0x57 and s3.get(0x6F73DCF0) == ("ret", "8")
      and rb(0x6F73DCF0, 3) == bytes.fromhex("c20800"),
      "83B·ret 8 @0x6f73dcf0（c2 08 00）·尾 cc 5f 32 c0 5e·sha="
      + hashlib.sha256(blob3[:0x50]).hexdigest()[:16] + "…")
GATE = [
    (0x6F73DCAD, "mov eax, dword ptr [edx + 0x264]"),
    (0x6F73DCB3, "sub edi, dword ptr [edx + 0x25c]"),
    (0x6F73DCB9, "sub esi, dword ptr [edx + 0x258]"),
    (0x6F73DCBF, "sub eax, dword ptr [edx + 0x25c]"),
    (0x6F73DCC5, "test edi, edi"),
    (0x6F73DCC9, "cmp edi, eax"),
    (0x6F73DCCD, "test esi, esi"),
    (0x6F73DCD1, "mov ecx, dword ptr [edx + 0x260]"),
    (0x6F73DCDD, "cmp esi, ecx"),
    (0x6F73DCE1, "imul eax, esi"),
    (0x6F73DCE4, "add eax, dword ptr [edx + 0x280]"),
    (0x6F73DCEA, "mov al, byte ptr [eax + edi]"),
]
ok_gate = all(s3.get(a) == tuple(o.split(" ", 1)) for a, o in GATE)
check("D3.form", ok_gate,
      "getter 全形＝ecx=ctx·[ebp+8]=y（−y0=行·界 [0x264]−[0x25c]=h）·[ebp+0xc]=x（−x0=列·"
      "界 [0x260]−[0x258]=w）·addr=base+col·h+row＝**列主序列宽 h＝增补二十三 B2/羽化体布局"
      "第三独立印证**；越界任一支返 0x6f73dcf3")


# ---------- D4 FUN_6f720e20 优先队列 pop 体 ----------
blob4 = rb(0x6F720E20, 0xC3)
s4 = ins_map(0x6F720E20, 0xBB)
check("D4.extent", len(blob4) == 0xC3 and s4.get(0x6F720ED8) == ("ret", "4")
      and rb(0x6F720ED8, 3) == bytes.fromhex("c20400"),
      "187B·ret 4 @0x6f720ed8（c2 04 00）·尾随 cc×8·sha="
      + hashlib.sha256(blob4[:0xBB]).hexdigest()[:16] + "…")
POP = [
    (0x6F720E2A, "mov esi, dword ptr [ebp + 8]"),
    (0x6F720E2D, "mov edx, dword ptr [ebx + 0xc]"),
    (0x6F720E30, "mov ecx, dword ptr [ebx + 0x1c]"),
    (0x6F720E33, "mov eax, dword ptr [edx + 8]"),
    (0x6F720E36, "mov dword ptr [esi], eax"),
    (0x6F720E38, "mov eax, dword ptr [edx + 0xc]"),
    (0x6F720E3B, "mov dword ptr [esi + 4], eax"),
    (0x6F720E56, "call 0x6f7362f0"),
    (0x6F720E8A, "mov cl, byte ptr [edx + 4]"),
    (0x6F720E8D, "cmp cl, byte ptr [esi + 4]"),
    (0x6F720ED8, "ret 4"),
]
ok_pop = all(s4.get(a) == (o.split(" ", 1)[0], o.split(" ", 1)[1]) for a, o in POP)
check("D4.pop", ok_pop,
      "优先队列 pop 全形＝[ebx+0xc] 数组/[ebx+0x1c] 计数·堆顶 {+8,+0xc} 两 dword 写出参 "
      "[ebp+8]·计数−1 后 FUN_6f7362f0(1)＋尾元素下沉（堆序＝byte [obj+4] 比较·二叉走查 "
      "shr 1/双支）＝与第三容器拆卸无关（勘一正名）")


# ---------- D5 FUN_6f730a70 读和段（称谓勘正） ----------
s5 = ins_map(0x6F730C4B, 0x1A)
check("D5.readsum", s5.get(0x6F730C4B) == ("mov", "eax, dword ptr [esi + 0x9c0]")
      and s5.get(0x6F730C51) == ("add", "eax, dword ptr [esi + 0x9b0]")
      and s5.get(0x6F730C57) == ("add", "eax, dword ptr [esi + 0x27c]")
      and s5.get(0x6F730C5D) == ("add", "eax, dword ptr [esi + 0x26c]"),
      "FUN_6f730a70 读和段＝eax=[+0x9c0]+[+0x9b0]+[+0x27c](容器 B 需求)+[+0x26c](容器 A 需求)"
      "→存栈局部＝**需求域读和统计站（非写累加·R159 增补二十五 B3 称谓勘正）**；"
      "体 extent>0x800（尾段 0x6fa58dxx 日志串族）＝全形沿留")


# ---------- D6 caller 普查 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
for t, name, expect in ((0x6F721020, "FUN_6f721020", [0x6F70FCA2, 0x6F72EE8A]),
                        (0x6F73DCA0, "FUN_6f73dca0", []),
                        (0x6F720E20, "FUN_6f720e20", [0x6F737736])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                hits.append(site)
    check(f"D6.{name}.e8", hits == expect,
          f"{name} E8 站＝{[hex(x) for x in hits]}"
          + ({0x6F721020: "＝FUN_6f70fc70（dtor·e0134 既档释放臂）/FUN_6f72ee69（262B 装载级联"
              "＝e0134「FUN_6f72ee70」正名勘正候选·同一体）",
              0x6F73DCA0: "＝三通道全零＝死码候选（vt/间接归运行期界·增补九 I9 同口径）",
              0x6F720E20: "∈FUN_6f7376d4（178B 裸 ret·站级）"}[t]))
    e9 = sum(1 for i in range(len(raw_text) - 5)
             if raw_text[i] == 0xE9 and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t)
    check(f"D6.{name}.e9", e9 == 0, "E9 零站")


# ---------- J join ----------
emit("")
emit("[J] 勘正与 join")
emit("  勘正一（落档）＝R160 D4「FUN_6f720e20 新宿主站级」系 host_of 最近 55 8B EC 近似")
emit("    未验线性可达＝假宿主；真宿主＝FUN_6f721020（非标准序言 56 57）；FUN_6f720e20 正名")
emit("    ＝优先队列 pop 体（与第三容器拆卸无关）")
emit("  勘正二（落档）＝R159 增补二十五 B3「FUN_6f730a70＝需求域累加站」称谓勘正＝需求域")
emit("    读和统计站（add 系读和形非写累加·体＝帧元素量统计体·extent>0x800 大体沿留）")
emit("  e0134 既档 join＝FUN_6f70fc70（地形大析构体）／FUN_6f72ee69（「FUN_6f72ee70 装载")
emit("    级联」正名勘正候选·同一体 262B）＝引用不重证")
emit("  R160 沿留②′核转＝FUN_6f721020/FUN_6f73dca0/FUN_6f720e20 三件 own-body 本刀闭合；")
emit("    FUN_6f730a70 全形（>0x800 大体）＝沿留按需（④同族大件不启动）")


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
