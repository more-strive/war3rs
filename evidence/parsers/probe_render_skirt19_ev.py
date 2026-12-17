# -*- coding: utf-8 -*-
"""RENDER-SKIRT19-EV 探针（render worldrender 台账 R175）：R174 沿留①闭合＝
FUN_6f730a70 中体段静态面〔0x6f730c5d,0x6f7312d1）＝系数混合＋SIMD/标量计量环 A/B＋
返回值定谳＋TerrainMemory.txt 报表输出段（mode 门＋18 指标站）＝own-body 全形静态面齐
（前段 R174＋读和段增补二十七 E＋中体本刀）＝正名精化＝地形内存用量报表体。

用法：
  python -I evidence/parsers/probe_render_skirt19_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt19_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt19_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝中体段分析面全库零在档〔w44e-matrix-probe raw 指令转写＝既档 raw join 互证
·e0300.md 登记面零在档〕＝空洞＝本刀补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/
行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  ① 系数混合（0x6f730c5d..8f）＝读和段收尾 [ebp-0x40]＋[esi+0x20]×80＋([esi+0x30]×3+
     [esi+0x10])×8＋[ebp-0x24]→[ebp-0x1c]＝Occlusion 行计量。
  ② SIMD 计量环 A（0x6f730c87..d77）＝[esi+0x798] 条目×[esi+0x79c] 基 stride 0x20·8 路
     组 pslld xmm6(=2)＝×4 加权→横向归约→[ebp-0xc]＋标量尾环（成对 [ecx+edi+0x14]×4/
     [+0x34]×4＋奇尾）＝Smooth height 前半。
  ③ 0x7b8 域×4→[ebp-0x48]＝Smooth height 行。
  ④ SIMD 计量环 B（0x6f730e2f..0x6f7310eb）＝[esi+0x2c8] 条目×[esi+0x2cc] 基 stride
     0xa0（8 条目 0x500 步）·CPU 特性门 cmp dword [0x6fbee5b8],2 jl（SSE4.1 pmulld 前提
     ·w44e raw 既档 join）·paddd×2＋pmulld [0x6fa595b0]（u32=3×4·w44e raw 既档 join）→
     横向归约→[ebp-0xc]＝Images 行＋标量尾环（[esi+ebx+0x64] 等四偏移 ×3/×2 加权）。
  ⑤ 块尾 call FUN_6f748310（新钉 callee·站级）→[ebp-0x4c]＝Cliff cache 行＝**返回值定谳
     eax=esi＝[ebp-0x1c]+[ebp-0xc]+FUN_6f748310()＝总计量**。
  ⑥ **TerrainMemory.txt 报表输出段**＝mode 门（[ebp+8]==−1 je 跳全部日志）＋FUN_6f702560
     （新钉 callee·站级）头尾四站（'TerrainMemory.txt' 标签 0x6fa588a8/'Terrain Memory
     Usage' 0x6fa58c70/分隔线 0x6fa58c88×2/'Models:' 0x6fa58cb4）＋FUN_6f7436d0（e0134
     域既档 165B resolve）**18 指标站**（格式串↔栈局部全表）＝**正名精化＝地形内存用量
     报表体**；前段五路求和↔报表行名对合（R174 面语义闭合）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt19-ev.txt")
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


s = ins_map(0x6F730C5D, 0x6F7312D1 - 0x6F730C5D)

# ---------- D1 系数混合 ----------
SEQ1 = [
    (0x6F730C5D, ("add", "eax, dword ptr [esi + 0x26c]")),
    (0x6F730C63, ("mov", "dword ptr [ebp - 0x40], eax")),
    (0x6F730C66, ("mov", "eax, dword ptr [esi + 0x30]")),
    (0x6F730C69, ("lea", "ecx, [eax + eax*2]")),
    (0x6F730C6C, ("mov", "eax, dword ptr [esi + 0x20]")),
    (0x6F730C6F, ("add", "ecx, dword ptr [esi + 0x10]")),
    (0x6F730C72, ("lea", "eax, [eax + eax*4]")),
    (0x6F730C75, ("add", "eax, eax")),
    (0x6F730C77, ("lea", "ecx, [eax + ecx*8]")),
    (0x6F730C7A, ("mov", "eax, dword ptr [ebp - 0x40]")),
    (0x6F730C7D, ("add", "eax, ecx")),
    (0x6F730C7F, ("mov", "dword ptr [ebp - 0x54], ecx")),
    (0x6F730C82, ("add", "eax, dword ptr [ebp - 0x24]")),
    (0x6F730C85, ("add", "edx, eax")),
    (0x6F730C8F, ("mov", "dword ptr [ebp - 0x1c], edx")),
]
ok1 = all(s.get(a) == e for a, e in SEQ1)
check("D1.coeffmix", ok1,
      "系数混合＝读和段收尾（add [esi+0x26c]→[ebp-0x40]＝增补二十七 E 四项读和完成）＋"
      "[esi+0x30]×3→ecx＋[esi+0x10]→[esi+0x20]×5×2＝×10→lea ecx,[eax+ecx*8]＝"
      "**[esi+0x20]×80＋([esi+0x30]×3+[esi+0x10])×8→[ebp-0x54]**（Occlusion 行）＋"
      "[ebp-0x24]（R174 第三环 Shadow images）→edx→[ebp-0x1c]＝总量器前半")

# ---------- D2 SIMD 环 A ----------
SEQ2 = [
    (0x6F730C87, ("mov", "eax, dword ptr [esi + 0x798]")),
    (0x6F730C92, ("shl", "ecx, 5")),
    (0x6F730C95, ("mov", "dword ptr [ebp - 0xc], ecx")),
    (0x6F730C9F, ("je", "0x6f730d7d")),
    (0x6F730CA5, ("cmp", "eax, 8")),
    (0x6F730CA8, ("jb", "0x6f730d7d")),
    (0x6F730CB7, ("mov", "edi, dword ptr [esi + 0x79c]")),
    (0x6F730CBF, ("mov", "eax, 2")),
    (0x6F730CCA, ("xorps", "xmm5, xmm5")),
    (0x6F730CCD, ("movdqa", "xmm4, xmm5")),
    (0x6F730CD1, ("movd", "xmm6, eax")),
    (0x6F730CE0, ("movd", "xmm2, dword ptr [edi + eax + 0x74]")),
    (0x6F730CEC, ("movd", "xmm0, dword ptr [edi + eax - 0xac]")),
    (0x6F730D01, ("movd", "xmm3, dword ptr [edi + eax - 0xec]")),
    (0x6F730D28, ("pslld", "xmm3, xmm6")),
    (0x6F730D30, ("paddd", "xmm5, xmm3")),
    (0x6F730D42, ("pslld", "xmm3, xmm6")),
    (0x6F730D46, ("paddd", "xmm4, xmm3")),
    (0x6F730D4A, ("cmp", "ecx, dword ptr [ebp - 0x2c]")),
    (0x6F730D4D, ("jb", "0x6f730ce0")),
    (0x6F730D52, ("paddd", "xmm4, xmm5")),
    (0x6F730D5A, ("psrldq", "xmm0, 8")),
    (0x6F730D67, ("psrldq", "xmm0, 4")),
    (0x6F730D70, ("movd", "eax, xmm4")),
    (0x6F730D74, ("add", "dword ptr [ebp - 0xc], eax")),
]
ok2 = all(s.get(a) == e for a, e in SEQ2)
check("D2.simdA", ok2,
      "SIMD 计量环 A＝[esi+0x798] 条目×[esi+0x79c] 基（**stride 0x20**·shl ecx,5 预置）"
      "门族（零跳过/<8 走标量尾）＋8 路组 movd 读 [edi+eax±0x74/-0xac/-0xcc/...] 域"
      "（eax 步 0x100＝8 条目）→punpckldq 组装→**pslld xmm3, xmm6（xmm6=2＝×4 加权）**"
      "→paddd 双累加器→环底 cmp/jb→横向归约（paddd+psrldq 8/4+movd）→[ebp-0xc]")

# ---------- D3 标量尾环 A + 0x7b8 域 ----------
SEQ3 = [
    (0x6F730D7D, ("mov", "dword ptr [ebp - 0x28], 0")),
    (0x6F730D8B, ("cmp", "ecx, eax")),
    (0x6F730D8D, ("jae", "0x6f730e19")),
    (0x6F730D95, ("cmp", "eax, 2")),
    (0x6F730D98, ("jb", "0x6f730dee")),
    (0x6F730DC5, ("mov", "eax, dword ptr [ecx + edi + 0x14]")),
    (0x6F730DCC, ("lea", "edx, [edx + eax*4]")),
    (0x6F730DCF, ("mov", "eax, dword ptr [ecx + edi - 0xc]")),
    (0x6F730DD7, ("jne", "0x6f730dc5")),
    (0x6F730DFF, ("mov", "eax, dword ptr [ecx + eax + 0x14]")),
    (0x6F730E06, ("lea", "ecx, [ecx + eax*4]")),
    (0x6F730E0F, ("add", "eax, dword ptr [ebp - 0x2c]")),
    (0x6F730E1C, ("mov", "eax, dword ptr [esi + 0x7b8]")),
    (0x6F730E22, ("lea", "eax, [ecx + eax*4]")),
    (0x6F730E25, ("add", "edx, eax")),
    (0x6F730E27, ("mov", "dword ptr [ebp - 0x48], eax")),
    (0x6F730E2A, ("mov", "dword ptr [ebp - 0x1c], edx")),
]
ok3 = all(s.get(a) == e for a, e in SEQ3)
check("D3.tailA", ok3,
      "标量尾环 A＝剩余条目（总数−8 对齐数）成对环（[ecx+edi+0x14]×4＋[ecx+edi-0xc]×4"
      "·edi+=0x40＝两条目步）＋奇数尾（[ecx+eax+0x14]×4→[ebp-0xc]）＝SIMD 补齐；"
      "**[esi+0x7b8]×4→[ebp-0x48]**（Smooth height 行）→edx→[ebp-0x1c] 总更新")

# ---------- D4 SIMD 环 B ----------
SEQ4 = [
    (0x6F730E2F, ("mov", "edx, dword ptr [esi + 0x2c8]")),
    (0x6F730E35, ("lea", "ecx, [edx + edx*4]")),
    (0x6F730E38, ("shl", "ecx, 5")),
    (0x6F730E40, ("je", "0x6f731142")),
    (0x6F730E46, ("cmp", "edx, 8")),
    (0x6F730E49, ("jb", "0x6f7310ee")),
    (0x6F730E4F, ("cmp", "dword ptr [0x6fbee5b8], 2")),
    (0x6F730E56, ("jl", "0x6f7310ee")),
    (0x6F730E5C, ("mov", "edi, dword ptr [esi + 0x2cc]")),
    (0x6F730E80, ("movd", "xmm2, dword ptr [edi + ebx + 0x254]")),
    (0x6F730EA1, ("punpckldq", "xmm1, xmm2")),
    (0x6F730ED7, ("paddd", "xmm4, xmm4")),
    (0x6F730F2A, ("pmulld", "xmm5, xmmword ptr [0x6fa595b0]")),
    (0x6F730F3C, ("paddd", "xmm5, xmm4")),
    (0x6F730F7D, ("paddd", "xmm5, xmm5")),
    (0x6F730FBD, ("paddd", "xmm6, xmm3")),
    (0x6F73104C, ("pmulld", "xmm5, xmmword ptr [0x6fa595b0]")),
    (0x6F731091, ("lea", "ebx, [ebx + 0x500]")),
    (0x6F7310B2, ("cmp", "eax, dword ptr [ebp - 0xc]")),
    (0x6F7310B5, ("jb", "0x6f730e80")),
    (0x6F7310BE, ("paddd", "xmm6, xmm7")),
    (0x6F7310C9, ("psrldq", "xmm0, 8")),
    (0x6F7310DE, ("paddd", "xmm6, xmm0")),
    (0x6F7310E2, ("movd", "eax, xmm6")),
    (0x6F7310EB, ("mov", "dword ptr [ebp - 0xc], ecx")),
]
const_ok = rb(0x6FA595B0, 16) == bytes.fromhex("03000000" * 4)
ok4 = all(s.get(a) == e for a, e in SEQ4) and const_ok
check("D4.simdB", ok4,
      "SIMD 计量环 B＝[esi+0x2c8] 条目×[esi+0x2cc] 基（**stride 0xa0**·lea ×5 shl 5）门族"
      "＋**CPU 特性门 cmp dword [0x6fbee5b8], 2 jl（SSE4.1 pmulld 前提·w44e raw 既档 join）**"
      "＋8 条目组（ebx 步 0x500）movd 读 [edi+ebx+0x254/0x1b4/0x114/0x74...] 邻域 8 域→"
      "punpckldq→**paddd ×2＋pmulld xmm5, [0x6fa595b0]（u32=3×4·w44e raw 既档 join）**→"
      "paddd 累加（xmm6/xmm7 双半）→环底→横向归约→[ebp-0xc]＝Images 行；常量表字节 "
      "03000000×4 复验")

# ---------- D5 标量尾环 B + 块尾 + 返回值 ----------
SEQ5 = [
    (0x6F7310EE, ("cmp", "eax, edx")),
    (0x6F7310F0, ("jae", "0x6f731142")),
    (0x6F731110, ("mov", "eax, dword ptr [esi + ebx + 0x64]")),
    (0x6F731114, ("lea", "esi, [esi + 0xa0]")),
    (0x6F73111A, ("add", "eax, dword ptr [esi + ebx - 0x4c]")),
    (0x6F73111E, ("lea", "ecx, [eax + eax*2]")),
    (0x6F731125, ("lea", "ecx, [ecx + eax*2]")),
    (0x6F73112C, ("add", "ecx, dword ptr [esi + ebx - 0x1c]")),
    (0x6F731130, ("lea", "eax, [eax + ecx*2]")),
    (0x6F731133, ("lea", "edi, [edi + eax*2]")),
    (0x6F731137, ("jne", "0x6f731110")),
    (0x6F73113C, ("mov", "dword ptr [ebp - 0xc], edi")),
    (0x6F731142, ("call", "0x6f748310")),
    (0x6F73114D, ("add", "ecx, eax")),
    (0x6F731152, ("add", "esi, ecx")),
    (0x6F731157, ("cmp", "eax, -1")),
    (0x6F73115A, ("je", "0x6f7312c6")),
    (0x6F7312C6, ("pop", "edi")),
    (0x6F7312C7, ("mov", "eax, esi")),
    (0x6F7312CE, ("ret", "4")),
]
ok5 = all(s.get(a) == e for a, e in SEQ5)
check("D5.tailB_ret", ok5,
      "标量尾环 B＝剩余条目（[esi+ebx+0x64]/[+0x14]/[+0x34]/[+0x54] 四偏移 lea ×3/×2 加权"
      "·esi+=0xa0/条目）→[ebp-0xc]（Images 续）；**块尾 call FUN_6f748310（新钉 callee·"
      "站级）**→[ebp-0x4c]＝Cliff cache 行→esi=[ebp-0x1c]+[ebp-0xc]+返回值＝**返回值定谳 "
      "eax=esi＝总计量**（0x6f7312c7）→mode==−1 je 0x6f7312c6 跳全部日志→epilogue ret 4"
      "（栈参对合）")

# ---------- D6 mode 门 + 报表输出段 ----------
HDR = [
    (0x6F731160, ("push", "0x6fa588a8")),
    (0x6F731167, ("mov", "ecx, 0x6fa58c70")),
    (0x6F73116C, ("call", "0x6f702560")),
    (0x6F731174, ("mov", "ecx, 0x6fa58c88")),
    (0x6F73117E, ("call", "0x6f702560")),
    (0x6F731197, ("mov", "ecx, 0x6fa58cb4")),
    (0x6F7311A1, ("call", "0x6f702560")),
    (0x6F7312AE, ("mov", "ecx, 0x6fa58c88")),
    (0x6F7312B3, ("call", "0x6f702560")),
]
# 18 指标站＝(edx 站, 格式串, 指标 push 站, 指标操作数, call 站, 总计量 push esi 站)
METRICS = [
    (0x6F731186, "0x6fa58ca0", 0x6F73118C, "dword ptr [ebp - 0x30]", 0x6F73118F, 0x6F73118B),  # Vertices
    (0x6F7311A9, "0x6fa58cbc", 0x6F7311AF, "dword ptr [ebp - 0x10]", 0x6F7311B2, 0x6F7311AE),  # Overhead
    (0x6F7311BA, "0x6fa58cd0", 0x6F7311C0, "dword ptr [ebp - 0x14]", 0x6F7311C3, 0x6F7311BF),  # Geoset
    (0x6F7311CD, "0x6fa58ce4", 0x6F7311C9, "ebx", 0x6F7311D4, 0x6F7311C8),                     # Cliff
    (0x6F7311DD, "0x6fa58cf8", 0x6F7311DA, "dword ptr [ebp - 0x18]", 0x6F7311E4, 0x6F7311D9),  # Grid
    (0x6F7311EB, "0x6fa58d0c", 0x6F7311EA, "edi", 0x6F7311F2, 0x6F7311E9),                     # Water
    (0x6F7311FB, "0x6fa58d20", 0x6F7311F8, "dword ptr [ebp - 0x20]", 0x6F731202, 0x6F7311F7),  # Shadow
    (0x6F73120B, "0x6fa58d34", 0x6F731208, "dword ptr [ebp - 0x34]", 0x6F731212, 0x6F731207),  # TOTAL
    (0x6F73121B, "0x6fa58d48", 0x6F731218, "dword ptr [ebp - 0x38]", 0x6F731222, 0x6F731217),  # Geoset cache
    (0x6F73122B, "0x6fa58d5c", 0x6F731228, "dword ptr [ebp - 0x3c]", 0x6F731232, 0x6F731227),  # Pathing map
    (0x6F73123B, "0x6fa58d70", 0x6F731238, "dword ptr [ebp - 0x50]", 0x6F731242, 0x6F731237),  # Shadow map
    (0x6F73124B, "0x6fa58d84", 0x6F731248, "dword ptr [ebp - 0x24]", 0x6F731252, 0x6F731247),  # Shadow images
    (0x6F73125B, "0x6fa58d98", 0x6F731258, "dword ptr [ebp - 0x40]", 0x6F731262, 0x6F731257),  # Fog/Shadow
    (0x6F73126B, "0x6fa58dac", 0x6F731268, "dword ptr [ebp - 0x54]", 0x6F731272, 0x6F731267),  # Occlusion
    (0x6F73127B, "0x6fa58dc0", 0x6F731278, "dword ptr [ebp - 0x48]", 0x6F731282, 0x6F731277),  # Smooth height
    (0x6F73128B, "0x6fa58dd4", 0x6F731288, "dword ptr [ebp - 0xc]", 0x6F731292, 0x6F731287),   # Images
    (0x6F73129B, "0x6fa58de8", 0x6F731298, "dword ptr [ebp - 0x4c]", 0x6F7312A2, 0x6F731297),  # Cliff cache
    (0x6F7312BA, "0x6fa58dfc", 0x6F7312B8, "esi", 0x6F7312C1, 0x6F7312B9),                     # TOTAL(终·双 esi)
]
hdr_ok = all(s.get(a) == e for a, e in HDR)
met_ok = all(
    s.get(st) == ("mov", f"edx, {fmt}")
    and s.get(ps) == ("push", val)
    and s.get(cl) == ("call", "0x6f7436d0")
    and s.get(pe) == ("push", "esi")
    for st, fmt, ps, val, cl, pe in METRICS
)
push_esi = s.get(0x6F7312B8) == ("push", "esi")  # 终站双 esi 第一笔
ok6 = hdr_ok and met_ok and push_esi
check("D6.report", ok6,
      "TerrainMemory.txt 报表输出段＝mode 门（[ebp+8]==−1 je 0x6f7312c6＝内部门·三包装体 "
      "push {0,1,2} 栈参消费）＋FUN_6f702560（新钉 callee·站级）头尾四站＝'TerrainMemory"
      ".txt' 0x6fa588a8 标签/'Terrain Memory Usage' 0x6fa58c70 标题/分隔线 0x6fa58c88 ×2/"
      "'Models:' 0x6fa58cb4＋FUN_6f7436d0（e0134 域既档 165B resolve＝引用不重证）**18 指标"
      "站**（站表 push esi 总计量+指标值·ecx=mode·edx=格式串全表：Vertices←[ebp-0x30]/"
      "Overhead←[ebp-0x10]/Geoset←[ebp-0x14]/Cliff←ebx/Grid←[ebp-0x18]/Water←edi/Shadow←"
      "[ebp-0x20]/TOTAL←[ebp-0x34]/Geoset cache←[ebp-0x38]/Pathing map←[ebp-0x3c]/Shadow "
      "map←[ebp-0x50]/Shadow images←[ebp-0x24]/Fog/Shadow←[ebp-0x40]/Occlusion←[ebp-0x54]/"
      "Smooth height←[ebp-0x48]/Images←[ebp-0xc]/Cliff cache←[ebp-0x4c]/TOTAL←esi 终站）"
      "＝**正名精化＝地形内存用量报表体**")

# ---------- D7 既钉复验（R174） ----------
blob7 = rb(0x6F730A70, 0x861)
outs7 = []
for x in md.disasm(blob7, 0x6F730A70):
    outs7.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
sva, vsize, soff, ssize = [s_[1:] for s_ in secs if s_[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
e8 = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == 0x6F730A70:
            e8.append(site)
ok7 = len(blob7) == 0x861 and len(outs7) == 549 and outs7[-1][0] == 0x6F7312CE \
    and rb(0x6F7312CE, 3) == bytes.fromhex("c20400") \
    and rb(0x6F7312D1, 15) == b"\xcc" * 15 \
    and e8 == [0x6F70A64C, 0x6F70A66C, 0x6F70A69C]
check("D7.reverify", ok7,
      "FUN_6f730a70 extent 2145B·549 条·ret 4 @0x6f7312ce·尾 15 cc（R174 既钉复跑一致）"
      "＋caller E8 恰 3＝{0x6f70a64c/0x6f70a66c/0x6f70a69c}（R174 三包装体既钉复跑）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f7436d0＝e0134 域邻接既档（geoset-cliff 165B resolve）＝引用不重证（站级）")
emit("  pmulld 常量 [0x6fa595b0]（u32=3×4）与 CPU 门 [0x6fbee5b8]≥2＝w44e-matrix-probe raw")
emit("  既档 join（0x6f730f2a/0x6f73104c/0x6f730e4f 转写互证＝机器读数一致）")
emit("  报表格式串族 0x6fa58c70..0x6fa58dfc／标签 0x6fa588a8＝字节直读（TerrainMemory.txt）")
emit("  FUN_6f748310/FUN_6f702560＝新钉 callee（站级·own-body 沿留）")
emit("  前段五路求和↔报表行名对合＝R174 前段面语义闭合（Vertices/Overhead/Geoset/Cliff/")
emit("  Grid/Water/Shadow/TOTAL）")
emit("  FUN_6f730a70 own-body 全形静态面齐＝前段 R174＋读和段增补二十七 E＋中体本刀")
emit("  沿留＝FUN_6f748310/FUN_6f702560 own-body＝按需／FUN_6f0e3830＝增补九 I1 待桥维持")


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
