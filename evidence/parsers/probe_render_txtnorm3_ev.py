# -*- coding: utf-8 -*-
"""RENDER-TXTNORM3-EV 探针（render worldrender 线·R189 沿留①）：slot3 五 callee own-body＝属性
解析域 slot3 宿主类纵深——FUN_6f6ceb40 尾查（84B/28·缺省变体门+FPU float 返回）＋FUN_6f6c9ec0
带键查（20B/6·FUN_6f6cb680 薄转发＝E-0249 值导出 join）＋FUN_6f6cd480 id 查（58B/17·行柄定位
+未中 id 直通）＋FUN_6f6cdc00 命中取值（90B/30·值导出记录块+FUN_6f6d0200 换算）＋FUN_6f6c8d00
id→键串（31B/10·FUN_6f6c8d20 精确逆变换·键↔串互逆对拍）。

用法：
  python -I evidence/parsers/probe_render_txtnorm3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_txtnorm3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_txtnorm3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝五体语义面既档分裂：FUN_6f6c8d00＝E-0229「在库查薄链首环 c8d00→cda40→f17bd90」
＋e0281 重键既档；FUN_6f6c9ec0＝E-0249「field.name→9ec0 取 HDBFIELD→cdcc0 出值」＋值导出体
FUN_6f6cb680 既档；FUN_6f6cd480＝e0281「cf110 属性原语 fallback band」＋e0340「GetParentId 链
bswap32→cd480」既档；FUN_6f6cdc00/FUN_6f6ceb40＝零既档空洞＝本刀 own-body 补钉。五体 own-body
全库零在档（仅 R189 站级）＝空洞成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、
零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-txtnorm3-ev.txt")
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
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<12} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


# ---------- D1 FUN_6f6ceb40 own-body＝尾查（缺省变体门＋FPU float 返回） ----------
emit("")
emit("[D1] FUN_6f6ceb40 own-body 全形＝尾查（R189 沿留①·零既档新钉）")
A1, A1END = 0x6F6CEB40, 0x6F6CEB94
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.extent", A1END - A1 == 84 and len(seq1) == 40,
      f"[{hex(A1)},{hex(A1END)}) 84B/{len(seq1)} 条·push ebp/ebx/esi/edi 帧·双出口 ret 0xc"
      "（0x6f6ceb66 fldz 失败支/0x6f6ceb91 主尾·返回 float 走 FPU 栈）·尾垫 12 int3")
bad1 = pins(A1, A1END, {
    0x6F6CEB4E: ("cmp", "edi, -1"),                       # 参3==-1 缺省变体门
    0x6F6CEB54: ("call", hex(0x6F6CC370)),                # 槽基址→记录数
    0x6F6CEB60: ("fldz", ""),
    0x6F6CEB66: ("ret", "0xc"),
    0x6F6CEB6D: ("call", hex(0x6F6CE7D0)),                # (this,变体,槽基址)→行柄
    0x6F6CEB7B: ("call", hex(0x6F6CE8C0)),                # (this,id,行柄)→值 ST(0)
    0x6F6CEB82: ("fstp", "dword ptr [ebp + 0x10]"),
    0x6F6CEB85: ("call", hex(0x6F17BC50)),                # 行柄收尾
    0x6F6CEB8A: ("fld", "dword ptr [ebp + 0x10]"),
    0x6F6CEB91: ("ret", "0xc"),
})
check("D1b.pins", not bad1, "关键站钉值全符" if not bad1 else "漂移站 " + hl(bad1))
emit("  协议定谳＝thiscall (ecx=ebx=this, 栈 id=[ebp+8]/槽基址=[ebp+0xc]/变体=[ebp+0x10])·ret 0xc"
     "＝变体==-1 门→FUN_6f6cc370(槽基址) 解记录数→仍 -1→fldz 返 0.0f｜主路 FUN_6f6ce7d0(this,变体,"
     "槽基址)→esi=行柄→FUN_6f6ce8c0(this,id,行柄) 返回 ST(0) fstp [ebp+0x10]→FUN_6f17bc50(ecx=行柄)"
     "收尾→fld [ebp+0x10] 返回＝**缺省变体(-1)取值查·float FPU 返回**")

# ---------- D2 FUN_6f6c9ec0 own-body＝带键查薄转发（E-0249 值导出 join） ----------
emit("")
emit("[D2] FUN_6f6c9ec0 own-body 全形＝带键查薄转发（R189 沿留①·E-0249 值导出既档 join）")
A2, A2END = 0x6F6C9EC0, 0x6F6C9ED4
seq2 = dis_dump(A2, A2END, "D2")
check("D2a.extent", A2END - A2 == 20 and len(seq2) == 8,
      f"[{hex(A2)},{hex(A2END)}) 20B/{len(seq2)} 条·push ebp 帧·ret 8＝尾垫 12 int3")
bad2 = pins(A2, A2END, {
    0x6F6C9EC3: ("push", "0"),
    0x6F6C9ECB: ("call", hex(0x6F6CB680)),   # E-0249 值导出体
    0x6F6C9ED1: ("ret", "8"),
})
check("D2b.pins", not bad2, "薄转发定谳＝FUN_6f6cb680(参1=键串, 参2=槽基址, 0) 第三参 flags 补 0"
      "＝E-0249「值导出 FUN_6f6cb680（objId 4 字长门 Ordinal_506==4→hash→CWiauPropertyList::"
      "LookupPropId→vt+4/+0x18 accessor→FUN_6f6cbb20）」既档 join·slot3 环内带键查语义闭"
      if not bad2 else "漂移站 " + hl(bad2))

# ---------- D3 FUN_6f6cd480 own-body＝id 查（行柄定位＋未中 id 直通） ----------
emit("")
emit("[D3] FUN_6f6cd480 own-body 全形＝id 查（R189 沿留①·e0229/e0340/e0281 既档 join）")
A3, A3END = 0x6F6CD480, 0x6F6CD4BA
seq3 = dis_dump(A3, A3END, "D3")
check("D3a.extent", A3END - A3 == 58 and len(seq3) == 28,
      f"[{hex(A3)},{hex(A3END)}) 58B/{len(seq3)} 条·push ebp/esi/edi 帧·双出口 ret 4·尾垫 6 int3"
      "·后邻体 FUN_6f6cd4c0（'%c'/'%d' 格式化形独立体不转录）")
bad3 = pins(A3, A3END, {
    0x6F6CD48D: ("call", hex(0x6F6CB5E0)),   # e0229 事实U 同族 id→行索引
    0x6F6CD497: ("lea", "ecx, [eax + eax*2]"),
    0x6F6CD49A: ("mov", "eax, dword ptr [esi + 0x1c]"),   # 行表基
    0x6F6CD49F: ("mov", "eax, dword ptr [eax + ecx*8]"),  # [行表+idx*24] 行柄
    0x6F6CD4A3: ("ret", "4"),
    0x6F6CD4A9: ("call", hex(0x6F6D57E0)),   # R189 探测邻体＝slot3 虚调包装体
    0x6F6CD4AE: ("neg", "eax"),
    0x6F6CD4B0: ("sbb", "eax, eax"),
    0x6F6CD4B2: ("and", "eax, edi"),         # 未中→id 直通掩码返回
    0x6F6CD4B7: ("ret", "4"),
})
check("D3b.pins", not bad3, "关键站钉值全符" if not bad3 else "漂移站 " + hl(bad3))
emit("  协议定谳＝thiscall (ecx=esi=DB 对象, 栈 id=[ebp+8])·ret 4＝FUN_6f6cb5e0(id,1) 行索引"
     "（e0229 事实U「数组 B 按 +4 新 id 键 FUN_6f6cb5e0(rec+4,1) 定位」同族）≠-1→lea idx*3→"
     "[esi+0x1c] 行表基→[行表+idx*24] 行柄返回（stride 0x18＝e0229 记录 stride 对合）｜-1→"
     "FUN_6f6d57e0(this,id)（R189 探测邻体＝[obj]→slot3 [eax+0xc] 虚调包装体形）→neg/sbb 生成"
     " {0,-1} 掩码→and eax,edi＝未中 id 直通（非零返 id·零返 0）＝e0340 GetParentId 链/"
     "e0281 cf110 fallback band 既档语义 join")

# ---------- D4 FUN_6f6cdc00 own-body＝命中取值（值导出记录块＋换算） ----------
emit("")
emit("[D4] FUN_6f6cdc00 own-body 全形＝命中取值（R189 沿留①·零既档新钉·E-0249 值导出 join）")
A4, A4END = 0x6F6CDC00, 0x6F6CDC5A
seq4 = dis_dump(A4, A4END, "D4")
check("D4a.extent", A4END - A4 == 90 and len(seq4) == 30,
      f"[{hex(A4)},{hex(A4END)}) 90B/{len(seq4)} 条·push ebp/esi 帧·双出口 ret 8"
      "（0x6f6cdc45 fldz 失败支/0x6f6cdc57 主尾·返回 float FPU 栈）·尾垫 6 int3"
      "·后邻体 FUN_6f6cdc60（同构体 fld 变体·值导出第二形独立体不转录）")
bad4 = pins(A4, A4END, {
    0x6F6CDC36: ("call", hex(0x6F6CB680)),   # E-0249 值导出体（与 D2 同 callee）
    0x6F6CDC3B: ("test", "eax, eax"),
    0x6F6CDC3F: ("fldz", ""),
    0x6F6CDC45: ("ret", "8"),
    0x6F6CDC4E: ("call", hex(0x6F6D0200)),   # 记录块→float 换算
    0x6F6CDC57: ("ret", "8"),
})
check("D4b.pins", not bad4, "关键站钉值全符" if not bad4 else "漂移站 " + hl(bad4))
emit("  协议定谳＝thiscall (ecx=esi=DB 对象, 栈 键串=[ebp+8]/槽基址=[ebp+0xc])·ret 8＝局部"
     " [ebp-0x14..-0x4] 五 dword 值导出记录块清零→FUN_6f6cb680(ecx=this, 栈 键串, 槽基址, &块)"
     "（E-0249 值导出体·与 FUN_6f6c9ec0 转发同 callee）零→fldz 返 0.0f｜非零→FUN_6f6d0200"
     "(ecx=this, &块) float 换算返回＝**slot3 环内带键查命中支·记录块换算取值**")

# ---------- D5 FUN_6f6c8d00 own-body＝id→键串（c8d20 精确逆变换） ----------
emit("")
emit("[D5] FUN_6f6c8d00 own-body 全形＝dword id→LE 4CC 串（R189 沿留①·E-0229 薄链首环既档 join·"
     "FUN_6f6c8d20 精确逆变换）")
A5, A5END = 0x6F6C8D00, 0x6F6C8D1F
seq5 = dis_dump(A5, A5END, "D5")
check("D5a.extent", A5END - A5 == 31 and len(seq5) == 12,
      f"[{hex(A5)},{hex(A5END)}) 31B/{len(seq5)} 条·无序言形（fastcall ecx=id, edx=出参）·裸 ret")
bad5 = pins(A5, A5END, {
    A5: ("mov", "eax, ecx"),
    A5 + 2: ("mov", "byte ptr [edx], cl"),
    A5 + 4: ("shr", "eax, 0x18"),
    A5 + 7: ("mov", "byte ptr [edx + 3], al"),
    A5 + 0x1A: ("mov", "byte ptr [edx + 4], 0"),
    A5 + 0x1E: ("ret", ""),
})
check("D5b.pins", not bad5, "关键站钉值全符" if not bad5 else "漂移站 " + hl(bad5))


def c8d20_model(bs):
    return (bs[3] << 24) | (bs[2] << 16) | (bs[1] << 8) | bs[0]


def c8d00_model(v):
    return bytes([v & 0xFF, (v >> 8) & 0xFF, (v >> 16) & 0xFF, (v >> 24) & 0xFF, 0])


sample = b"GLDI"
round_trip = c8d00_model(c8d20_model(sample))
check("D5c.inverse", round_trip == sample + b"\x00",
      f"键↔串互逆对拍＝c8d20('GLDI')={c8d20_model(sample):#x}→c8d00({c8d20_model(sample):#x})="
      f"{round_trip!r}＝sample+NUL 恒等＝R189 增补五十五 A 体精确逆变换（[edx]=cl 低字节/shift 24/16/8/"
      "[edx+4]=0 NUL·与 [ecx+3]<<24|…|[[ecx]] 逐位互逆）＝E-0229「在库查薄链首环 c8d00→cda40→"
      "f17bd90 行哈希查」既档语义 join（slot3 环前 id→键串供给）")
emit("  协议定谳＝fastcall (ecx=id, edx=出参缓冲)·无返回值约定＝{[edx]=cl/[edx+1]=id>>8/"
     "[edx+2]=id>>16/[edx+3]=id>>24/[edx+4]=0}＝dword→LE 4CC 串+NUL（5B 出参）")

# ---------- D6 slot3 语境闭环（R189 既钉站级复验＋值导出域语义链） ----------
emit("")
emit("[D6] slot3（FUN_6f6ceba0·R189 增补五十五 D）语境闭环＝值导出域语义链")
emit("  id→键串 FUN_6f6c8d00（D5·LE 互逆对）→slot3 双槽环带键查 FUN_6f6c9ec0（D2·=FUN_6f6cb680"
     " 转发·E-0249 值导出）非零→命中取值 FUN_6f6cdc00（D4·同 FUN_6f6cb680 出记录块→FUN_6f6d0200 "
     "换算 float）｜id 查 FUN_6f6cd480（D3·行柄定位/未中 id 直通）→环尽尾查 FUN_6f6ceb40（D1·"
     "缺省变体(-1)行柄取值 float）＝五体全部落 FUN_6f6cb680 值导出域＋e0229 记录带族（cb5e0 行索引/"
     "cb680 值导出/17bc50 行柄收尾）＝**值导出域语义链全闭（R189 既钉站级 {0x6f6cebd1/0x6f6cebf3/"
     "0x6f6cec01/0x6f6cec25/0x6f6cec4e} 全部兑现 callee own-body）**")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R189 沿留①五体处置＝①FUN_6f6ceb40 本刀新钉（零既档空洞补钉·84B/28）②FUN_6f6c9ec0 本刀"
     "新钉（E-0249 值导出既档 join·20B/6 薄转发）③FUN_6f6cd480 本刀新钉（e0229/e0340/e0281 既档 "
     "join·58B/17）④FUN_6f6cdc00 本刀新钉（零既档空洞补钉·90B/30·E-0249 join）⑤FUN_6f6c8d00 "
     "本刀新钉（E-0229 薄链既档 join·31B/10·c8d20 逆变换互逆对拍钉死）＝**R189 沿留①就此闭合**")
emit("  新 callee 谱沿留＝D1 尾查三 callee {FUN_6f6cc370 槽基址→记录数/FUN_6f6ce7d0 变体→行柄/"
     "FUN_6f6ce8c0 行柄→值}＋D4 换算体 FUN_6f6d0200＋D3 未中支 FUN_6f6d57e0（R189 探测邻体·"
     "slot3 虚调包装体 own-body 顺带沿留）＝按需；E-0229 沿留「FUN_6f6d5740 目标库解析体」承原样")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  E-0249＝FUN_6f6cb680 值导出体既档引用零重证（本刀 D2/D4 双站 join）；E-0229＝c8d00 薄链/"
     "cb5e0 行索引既档引用零重证；e0340 ②＝cd480 GetParentId 链既档引用零重证；e0281＝cf110 "
     "fallback band 既档引用零重证；R189 增补五十五 A/D＝c8d20 正变换/slot3 站级既钉复验")
emit("  沿留移交（第 191 轮起）＝①D1 尾查三 callee＋FUN_6f6d0200/FUN_6f6d57e0 own-body（本刀新增"
     "·按需）②R188 沿留①SoundInfo 字段域三 callee③七写壳活性通道④FUN_6f6ff420 大体⑤两原语 64 "
     "宿主体级⑥旗 dword Storm.dll!501 盘外⑦FUN_6f6ecba0 环语义⑧BSS 槽运行期⑨Storm!264＝Storm "
     "域窗⑩FUN_6f0e3830＝增补九 I1 待桥维持⑪增补九 I 其余项＋E-0229「FUN_6f6d5740 目标库解析体」"
     "承原样＝**R189 沿留①就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按"
     "提交哈希（本提交）或台账 R190 节「R189 沿留①就此闭合」句核落库＝提交后收班")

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
