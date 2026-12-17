# -*- coding: utf-8 -*-
"""RENDER-SKIRT18-EV 探针（render worldrender 台账 R174）：R173 沿留②「大件族拆段另批」＝
主刀 FUN_6f730a70 前段静态面（extent 定谳 2145B＋条目计量环＋caller 三包装体）＋
次面 FUN_6f740500 后段微环（五列采样环回边＋列槽写回＋输出行插值写回环＋行推进＋
旗位 3 清站）＝FUN_6f740500 own-body 全形静态面齐。

用法：
  python -I evidence/parsers/probe_render_skirt18_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt18_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt18_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f730a70 前段/extent/caller 三通道与 FUN_6f740500 微环全库零在档＝
空洞＝本刀补钉；读和段增补二十七 E、FUN_6f740500 前段 R170、后段核心 R171 既钉＝引用
复验。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f730a70 extent＝[0x6f730a70,0x6f7312d1) 2145B·549 条·唯一 ret 4 @0x6f7312ce
     （c2 04 00）·尾 15 cc→FUN_6f7312e0 序言（56 8b 71 08·前段 0x6f730bb9 call 既档
     callee）＝中体无内嵌 E8 目标/jmp 出界＝「>0x800」精化 2145B。
  ② 前段〔0x6f730a70,0x6f730c4b）＝条目计量环：[esi+0xe0]×28B 计量→[ebp-0x30]；外环
     [esi+0x100]×[esi+0x104] 条目（stride 0x94）五路求和（FUN_6f7432c0 既档/FUN_6f748350
     新钉 0x24 内环/FUN_6f725f80 既档→FUN_6f7433f0 新钉/FUN_6f743f10 新钉 0x50 子表/
     FUN_6f743c30 既档 0x78）＋0x7c×条目数累计→汇和 [ebp-0x34]→call FUN_6f7312e0 既档
     →域族加权和（[esi+0x178/0x188/0x198/0x1a8/0x21c/0x28c/0x22c/0x23c]）→第三环
     [esi+0x2a8]×[esi+0x2a0]（[ecx+0x2c]+0x20）＝帧元素量统计体前段结构面。
  ③ caller E8 恰 3＝三包装体（增补九 string 表 'termem'/'termemd'/'termemf' 既档 join）：
     FUN_6f70a640〔23B·push 0·无日志尾〕/FUN_6f70a660〔35B·push 1·尾日志 '0x6fa58f38'
     →FUN_6f179f20 既档〕/FUN_6f70a690〔35B·push 2·尾日志 '0x6fa58f68'〕＝门
     [0x6fbede64]（地形单例线索既档）→call→mov eax,1/ret·非标准无序言形；E9/imm32 零。
  ④ FUN_6f740500 后段微环〔0x6f74074a,0x6f740a77）＝五列采样环回边（cmp ebx,5; jl
     0x6f740720＝R171 环界五列）→五列槽写回（[ebp-0x44/-0x3c/-0x34/-0x2c/-0x24]·sar 2
     均值）→输出行基址组（[ecx+0x258]/[ecx+0x25c]/[ecx+0x270] 域）→4×8 texel 插值写回
     环（[ebp-0x70]=4×8 步进·读 [ecx-1]/[ecx]/[ecx+7] 渐变字节 shl 8 差分 sar 2 /4→
     sar 8 分解字节写输出行）→行推进（cmp ecx,4; jl 0x6f740896＝四行外环）→**旗位 3 清
     @0x6f740a4f（and byte [eax+0x4e], 0xf7＝新钉·闭旗生命周期）**→对象表推进（cmp
     [ebx+0x9d0]; jb 0x6f740541＝R170 对象环头对合）→尾 cookie check（FUN_6f771125 既档）
     ＝**FUN_6f740500 own-body 全形静态面齐**（前段 R170＋后段核心 R171＋微环本刀）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt18-ev.txt")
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


# ---------- D1 extent 定谳 ----------
blob1 = rb(0x6F730A70, 0x861)
outs1 = []
for x in md.disasm(blob1, 0x6F730A70):
    outs1.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
mid_ok = all(
    x[1] != "ret" for x in outs1[:-1]
) and outs1[-1][0] == 0x6F7312CE and outs1[-1][3] == 3
tail_pad = rb(0x6F7312D1, 15) == b"\xcc" * 15 and rb(0x6F7312E0, 4) == bytes.fromhex("568b7108")
check("D1.extent", len(blob1) == 0x861 and len(outs1) == 549 and mid_ok and tail_pad,
      "FUN_6f730a70 extent＝[0x6f730a70,0x6f7312d1) 2145B·549 条·唯一 ret 4 @0x6f7312ce"
      "（c2 04 00）＝中体零 ret/零内嵌 E8 目标＝尾 15 cc→FUN_6f7312e0 序言 56 8b 71 08"
      "（前段 0x6f730bb9 call 既档 callee）＝增补二十七「extent>0x800」精化 2145B")

# ---------- D2 前段 SEQ ----------
s2 = ins_map(0x6F730A70, 0x6F730C4B - 0x6F730A70)
SEQ2 = [
    (0x6F730A70, ("push", "ebp")),
    (0x6F730A71, ("mov", "ebp, esp")),
    (0x6F730A73, ("sub", "esp, 0x54")),
    (0x6F730A76, ("push", "ebx")),
    (0x6F730A77, ("push", "esi")),
    (0x6F730A78, ("mov", "esi, ecx")),
    (0x6F730A85, ("mov", "eax, dword ptr [esi + 0xe0]")),
    (0x6F730A8E, ("lea", "ecx, [eax*8]")),
    (0x6F730A95, ("sub", "ecx, eax")),
    (0x6F730A99, ("shl", "ecx, 2")),
    (0x6F730A9C, ("mov", "dword ptr [ebp - 0x30], ecx")),
    (0x6F730AB0, ("cmp", "dword ptr [esi + 0x100], eax")),
    (0x6F730AB6, ("jbe", "0x6f730ba2")),
    (0x6F730AC0, ("mov", "edi, dword ptr [esi + 0x104]")),
    (0x6F730AC6, ("add", "eax, 0x7c")),
    (0x6F730ACB, ("mov", "dword ptr [ebp - 0x10], eax")),
    (0x6F730AD0, ("call", "0x6f7432c0")),
    (0x6F730AD5, ("add", "dword ptr [ebp - 0x14], eax")),
    (0x6F730AD8, ("cmp", "dword ptr [edi + 0x58], 0")),
    (0x6F730AF0, ("mov", "ecx, dword ptr [edi + 0x5c]")),
    (0x6F730AF5, ("call", "0x6f748350")),
    (0x6F730B00, ("add", "ebx, 0x24")),
    (0x6F730B0A, ("add", "dword ptr [ebp - 8], eax")),
    (0x6F730B13, ("jb", "0x6f730af0")),
    (0x6F730B25, ("call", "0x6f725f80")),
    (0x6F730B30, ("call", "0x6f7433f0")),
    (0x6F730B35, ("add", "dword ptr [ebp - 0x18], eax")),
    (0x6F730B43, ("mov", "edi, dword ptr [eax + 0x6c]")),
    (0x6F730B50, ("mov", "ecx, dword ptr [ebx + eax + 0x70]")),
    (0x6F730B57, ("call", "0x6f743f10")),
    (0x6F730B5E, ("add", "ecx, 0x50")),
    (0x6F730B62, ("jne", "0x6f730b57")),
    (0x6F730B6D, ("lea", "ecx, [eax + 0x78]")),
    (0x6F730B70, ("call", "0x6f743c30")),
    (0x6F730B78, ("add", "ebx, 0x94")),
    (0x6F730B8A, ("cmp", "eax, dword ptr [esi + 0x100]")),
    (0x6F730B96, ("jb", "0x6f730ac0")),
    (0x6F730BB6, ("mov", "dword ptr [ebp - 0x34], eax")),
    (0x6F730BB9, ("call", "0x6f7312e0")),
    (0x6F730BBE, ("mov", "ecx, dword ptr [esi + 0x198]")),
    (0x6F730BD4, ("lea", "edx, [ecx + edx*2]")),
    (0x6F730BE3, ("lea", "eax, [ecx + edx*4]")),
    (0x6F730C0F, ("mov", "dword ptr [ebp - 0x50], ecx")),
    (0x6F730C15, ("add", "edx, dword ptr [ebp - 0x34]")),
    (0x6F730C1B, ("mov", "ecx, dword ptr [esi + 0x2a8]")),
    (0x6F730C23, ("jle", "0x6f730c4b")),
    (0x6F730C30, ("mov", "eax, dword ptr [ecx + 0x2c]")),
    (0x6F730C33, ("add", "eax, 0x20")),
    (0x6F730C40, ("jg", "0x6f730c30")),
    (0x6F730C45, ("mov", "dword ptr [ebp - 0x24], edi")),
]
ok2 = all(s2.get(a) == e for a, e in SEQ2)
check("D2.front", ok2,
      "前段〔0x6f730a70,0x6f730c4b）全形＝[esi+0xe0]×28B 计量→[ebp-0x30]＋外环 "
      "[esi+0x100]×[esi+0x104] 条目（stride 0x94）五路求和（call FUN_6f7432c0 既档/"
      "FUN_6f748350 新钉 0x24 内环/FUN_6f725f80 既档→FUN_6f7433f0 新钉/FUN_6f743f10 新钉 "
      "0x50 子表/FUN_6f743c30 既档 0x78）＋0x7c×条目数累计→汇和 [ebp-0x34]→call "
      "FUN_6f7312e0 既档→域族加权和（[esi+0x178/0x188/0x198/0x1a8/0x21c/0x28c/0x22c/"
      "0x23c]）→第三环 [esi+0x2a8]×[esi+0x2a0]（[ecx+0x2c]+0x20）＝帧元素量统计体前段"
      "结构面（读和段 0x6f730c4b 起＝增补二十七 E 既钉衔接）")

# ---------- D3 caller 三包装体 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
T = 0x6F730A70
e8 = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == T:
            e8.append(site)
e9 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
      and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == T]
imm = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0x68
      and struct.unpack_from("<I", raw_text, i + 1)[0] == T]
s3 = ins_map(0x6F70A640, 0x6F70A6B3 - 0x6F70A640)
SEQ3 = [
    (0x6F70A640, ("mov", "ecx, dword ptr [0x6fbede64]")),
    (0x6F70A646, ("test", "ecx, ecx")),
    (0x6F70A648, ("je", "0x6f70a651")),
    (0x6F70A64A, ("push", "0")),
    (0x6F70A64C, ("call", "0x6f730a70")),
    (0x6F70A651, ("mov", "eax, 1")),
    (0x6F70A656, ("ret", "")),
    (0x6F70A660, ("mov", "ecx, dword ptr [0x6fbede64]")),
    (0x6F70A666, ("test", "ecx, ecx")),
    (0x6F70A668, ("je", "0x6f70a67d")),
    (0x6F70A66A, ("push", "1")),
    (0x6F70A66C, ("call", "0x6f730a70")),
    (0x6F70A671, ("xor", "edx, edx")),
    (0x6F70A673, ("mov", "ecx, 0x6fa58f38")),
    (0x6F70A678, ("call", "0x6f179f20")),
    (0x6F70A67D, ("mov", "eax, 1")),
    (0x6F70A682, ("ret", "")),
    (0x6F70A690, ("mov", "ecx, dword ptr [0x6fbede64]")),
    (0x6F70A696, ("test", "ecx, ecx")),
    (0x6F70A698, ("je", "0x6f70a6ad")),
    (0x6F70A69A, ("push", "2")),
    (0x6F70A69C, ("call", "0x6f730a70")),
    (0x6F70A6A1, ("xor", "edx, edx")),
    (0x6F70A6A3, ("mov", "ecx, 0x6fa58f68")),
    (0x6F70A6A8, ("call", "0x6f179f20")),
    (0x6F70A6AD, ("mov", "eax, 1")),
    (0x6F70A6B2, ("ret", "")),
]
ok3 = e8 == [0x6F70A64C, 0x6F70A66C, 0x6F70A69C] and e9 == [] and imm == [] \
    and all(s3.get(a) == e for a, e in SEQ3)
check("D3.callers", ok3,
      f"caller E8 恰 3＝{[hex(x) for x in e8]}（E9/imm32 零）＝三包装体全形＝门 "
      "[0x6fbede64]（地形单例线索既档·w44g probe）→push {0,1,2}→call FUN_6f730a70（ret 4 "
      "对合）→mov eax,1/ret·非标准无序言形＝FUN_6f70a640〔0x6f70a640,0x6f70a657) 23B·"
      "无日志尾／FUN_6f70a660〔0x6f70a660,0x6f70a683) 35B·尾日志 mov ecx,0x6fa58f38→call "
      "FUN_6f179f20 既档／FUN_6f70a690〔0x6f70a690,0x6f70a6b3) 35B·尾日志 0x6fa58f68＝"
      "增补九 string 表 'termem'/'termemd'/'termemf' 既档 join（0x6fa58330/38/40）")

# ---------- D4 FUN_6f740500 后段微环 ----------
s4 = ins_map(0x6F74074A, 0x6F740A77 - 0x6F74074A)
SEQ4 = [
    (0x6F740751, ("mov", "byte ptr [ebp + ecx - 0x44], al")),
    (0x6F740776, ("mov", "byte ptr [ebp + edi - 0x3c], al")),
    (0x6F7407A4, ("mov", "byte ptr [ebp + edx - 0x34], al")),
    (0x6F7407D4, ("mov", "byte ptr [ebp + ebx - 0x2c], al")),
    (0x6F7407F4, ("mov", "byte ptr [ebp + ebx - 0x24], al")),
    (0x6F7407FC, ("cmp", "ebx, 5")),
    (0x6F7407FF, ("jl", "0x6f740720")),
    (0x6F740805, ("mov", "esi, dword ptr [ebp - 0x80]")),
    (0x6F740827, ("sub", "eax, dword ptr [ecx + 0x258]")),
    (0x6F740855, ("sub", "eax, dword ptr [ecx + 0x25c]")),
    (0x6F74085B, ("add", "eax, dword ptr [ecx + 0x270]")),
    (0x6F7408A3, ("mov", "dword ptr [ebp - 0x70], 4")),
    (0x6F7408B0, ("movzx", "edx, byte ptr [ecx - 1]")),
    (0x6F7408B4, ("movzx", "ebx, byte ptr [ecx]")),
    (0x6F7408B7, ("movzx", "edi, byte ptr [ecx + 7]")),
    (0x6F7408BB, ("add", "ecx, 8")),
    (0x6F7408FA, ("mov", "byte ptr [ebx + eax], cl")),
    (0x6F740A34, ("cmp", "ecx, 4")),
    (0x6F740A37, ("jl", "0x6f740896")),
    (0x6F740A4F, ("and", "byte ptr [eax + 0x4e], 0xf7")),
    (0x6F740A53, ("inc", "ecx")),
    (0x6F740A5A, ("cmp", "ecx, dword ptr [ebx + 0x9d0]")),
    (0x6F740A60, ("jb", "0x6f740541")),
    (0x6F740A6E, ("call", "0x6f771125")),
    (0x6F740A76, ("ret", "")),
]
ok4 = all(s4.get(a) == e for a, e in SEQ4)
check("D4.micro", ok4,
      "FUN_6f740500 后段微环〔0x6f74074a,0x6f740a77）＝五列采样环回边（cmp ebx,5; jl "
      "0x6f740720＝R171 环界五列）→五列槽写回（[ebp-0x44/-0x3c/-0x34/-0x2c/-0x24]·sar 2 "
      "均值）→输出行基址组（[ecx+0x258]/[ecx+0x25c]/[ecx+0x270] 域）→4×8 texel 插值写回环"
      "（[ebp-0x70]=4×8 步进·读 [ecx-1]/[ecx]/[ecx+7] 渐变字节 shl 8 差分 sar 2 →sar 8 "
      "分解字节写输出行）→行推进（cmp ecx,4; jl 0x6f740896＝四行外环）→**旗位 3 清 "
      "@0x6f740a4f（and byte [eax+0x4e], 0xf7＝新钉·闭旗生命周期＝R166 fc30 置位→R170 "
      "test 8 门→本站消费清）**→对象表推进（cmp [ebx+0x9d0]; jb 0x6f740541＝R170 对象环头"
      "对合）→尾 cookie check call FUN_6f771125 既档→ret @0x6f740a76＝**own-body 全形静态"
      "面齐**（前段 R170＋后段核心 R171＋微环本刀）")

# ---------- D5 既钉复验 ----------
blob5 = rb(0x6F740500, 0x577)
outs5 = []
for x in md.disasm(blob5, 0x6F740500):
    outs5.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
T5 = 0x6F740500
e8_5 = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == T5:
            e8_5.append(site)
ok5 = len(blob5) == 0x577 and len(outs5) == 444 and outs5[-1][0] == 0x6F740A76 \
    and rb(0x6F740A76, 1) == b"\xc3" and e8_5 == [0x6F740083]
check("D5.reverify", ok5,
      "FUN_6f740500 extent 1399B·444 条·裸 ret @0x6f740a76（R166/R170/R171 既钉复跑一致）"
      "＋caller E8 恰 1＝0x6f740083∈FUN_6f73fe30（R159/R170/R171 既钉复跑＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f7432c0/FUN_6f7312e0＝e0300-geoset-cliff 既档（45B/70B resolve）＝引用不重证")
emit("  FUN_6f725f80＝e0268/e0298 既档＝引用不重证（复验）")
emit("  FUN_6f743c30＝w44e-matrix-probe 既档；FUN_6f179f20＝e0279/e0281 既档日志体")
emit("  FUN_6f771125＝e0020/e0099/e0217 既档 cookie check（FUN_6f740500 尾/SEH 形）")
emit("  三包装体 'termem'/'termemd'/'termemf'＝增补九 string 表既档 join；[0x6fbede64]")
emit("  ＝地形单例线索既档（w44g probe 写方普查）＝引用不重证")
emit("  旗生命周期闭＝R166 FUN_6f73fc30 置位 8→R170 门 test 8→本刀清站 0x6f740a4f and 0xf7")
emit("  FUN_6f740500 own-body 全形静态面齐＝前段 R170＋后段核心 R171＋微环本刀")
emit("  FUN_6f730a70 中体〔0x6f730c5d,0x6f7312d1）＝尾段 0x6fa58dxx 日志串族（mov edx 站族）")
emit("  ＋[esi+0x20]/[esi+0x30] 系数混合＝沿留另批（增补二十七 E 全貌沿留维持）")
emit("  沿留＝FUN_6f730a70 中体段／FUN_6f0e3830＝增补九 I1 待桥 43 体在列维持")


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
