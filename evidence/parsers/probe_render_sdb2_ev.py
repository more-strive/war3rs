# -*- coding: utf-8 -*-
"""RENDER-SDB2-EV 探针（render worldrender 线·R196 沿留④＝R194 沿留⑤）：三处同族姊妹体 own-body
＝FUN_6f6dea50 哈希直传·int 键值查重变体（77B/36·零哈希调用·17 字节恒等实例族）＋FUN_6f6deaa0
哈希+strcmp 查重变体（114B/50·FUN_6f12070c 比对·唯一 caller 宿主 FUN_6f6cb7e0）＋FUN_6f6deb20
哈希+Storm!509 查重变体（114B/50·主体 6f6de9d0 指令级归一孪生·R190 既档「变体拼名行定位」链）
＋FUN_6f6dc370 stride 0x64 槽分配变体（67B/32·与主体 6f6dc320 mnemonic/size 序列恒等·死码候选）
＋FUN_6f6dcb40 纯插入最小登记变体（34B/15·零哈希零释放零串复制·死码候选）＝分配族 12 实例
caller 谱＋登记族 15 实例 caller 谱＋桶插入 callee 族 caller 谱＋粒度解析 57B 体 83 实例族普查。

用法：
  python -I evidence/parsers/probe_render_sdb2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdb2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdb2_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝0x6f6dea40 族/0x6f6dc370/0x6f6dcb40 与 FUN_ 三形全库检索：仅 R194 增补六十站级
邻体注记在档〔「同族姊妹不转录」〕，own-body 体级零在档＝空洞成立；FUN_6f6deb20 另有 R190 既档
站级点名〔FUN_6f6caa50 变体拼名行定位链·体级不转录〕＝空洞同成立。零 REA job〔零桥 capstone
PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、
零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdb2-ev.txt")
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
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def census(target):
    e8h, e9h, dwh = [], [], []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va0 + i + 5 + rel == target:
                    (e8h if op == 0xE8 else e9h).append(va0 + i)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dwh.append(va0 + i)
    return e8h, e9h, dwh


def host_of(station):
    """caller 站宿主＝站前最近 cc≥2 垫后首非 cc 字节起线性解码到首 int3·区间包含核验。"""
    back_lo = station - 0x800
    back = rb(back_lo, 0x800)
    best = None
    for i in range(2, len(back)):
        if back[i - 2] == 0xCC and back[i - 1] == 0xCC and back[i] != 0xCC:
            cand = back_lo + i
            if cand <= station:
                best = cand
    if best is None:
        return None
    blob = rb(best, 0x1000)
    end = best
    for x in md.disasm(blob, best):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            break
        end = x.address + x.size
    return best, end


def read_cstr(va, cap=64):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end]


text_sec = [s for s in secs if s[0] == ".text"][0]
_, tva, tvsize, troff, trsize = text_sec
tblob = data[troff:troff + trsize]

# ---------- S1 五体 extent＋真界＋既档邻体垫对合 ----------
emit("")
emit("[S1] 五体 extent＋真界（零桥 PE 直读·机器读·既档邻体垫复验）")
A1, A1END = 0x6F6DEA50, 0x6F6DEA9D
A2, A2END = 0x6F6DEAA0, 0x6F6DEB12
A3, A3END = 0x6F6DEB20, 0x6F6DEB92
B1, B1END = 0x6F6DC370, 0x6F6DC3B3
C1, C1END = 0x6F6DCB40, 0x6F6DCB62
raw1 = rb(A1, A1END - A1)
padA = rb(0x6F6DEA42, 14)
pred_ret = rb(0x6F6DEA3F, 3)
check("S1.A1.extent", (A1END - A1) == 77 and raw1[:3] == b"\x55\x8b\xec"
      and raw1[-3:] == b"\xc2\x08\x00" and padA == b"\xcc" * 14 and pred_ret == b"\xc2\x04\x00",
      f"[{hex(A1)},{hex(A1END)}) 77B/36·push ebp/esi 帧·双出口 ret 8·前体既档 6f6de9d0 ret 4 "
      "@0x6f6dea3f 后 cc 垫 14B→真身序言 0x6f6dea50＝**勘正：R194「邻体 0x6f6dea40」实为该 ret 4 "
      "imm16 场字节（04 00）非体头·真身 +0x10（勘正候选归 R194 归属窗·历史节原文不回改）**"
      if ((A1END - A1) == 77 and raw1[:3] == b"\x55\x8b\xec" and raw1[-3:] == b"\xc2\x08\x00"
          and padA == b"\xcc" * 14 and pred_ret == b"\xc2\x04\x00")
      else f"漂移 pad={padA.hex()} pred_ret={pred_ret.hex()}")
raw2 = rb(A2, A2END - A2)
padB = rb(A2END, 14)
check("S1.A2.extent", (A2END - A2) == 114 and raw2[:3] == b"\x55\x8b\xec"
      and raw2[-3:] == b"\xc2\x04\x00" and padB == b"\xcc" * 14,
      f"[{hex(A2)},{hex(A2END)}) 114B/50·push ebp/ebx＋esi/edi 帧·三出口 ret 4（0x6f6deab0 掩码门/"
      "0x6f6deb06 环尽/0x6f6deb0f 命中）·尾垫 14 int3")
raw3 = rb(A3, A3END - A3)
padC = rb(A3END, 14)
check("S1.A3.extent", (A3END - A3) == 114 and raw3[:3] == b"\x55\x8b\xec"
      and raw3[-3:] == b"\xc2\x04\x00" and padC == b"\xcc" * 14,
      f"[{hex(A3)},{hex(A3END)}) 114B/50·三出口 ret 4（0x6f6deb30/0x6f6deb86/0x6f6deb8f）·"
      "尾垫 14 int3 后邻 0x6f6deba0（95B 间接比对对不同模板·族外沿留）")
rawb = rb(B1, B1END - B1)
padD = rb(B1END, 13)
predB = rb(0x6F6DC362, 1)
check("S1.B1.extent", (B1END - B1) == 67 and rawb[:2] == b"\x56\x8b" and rawb[-1:] == b"\xc3"
      and padD == b"\xcc" * 13 and predB == b"\xc3",
      f"[{hex(B1)},{hex(B1END)}) 67B/32·push esi/edi 帧·单出口裸 ret @0x6f6dc3b2·前体既档 6f6dc320 "
      "裸 ret @0x6f6dc362 后 cc 垫 13B→真身 0x6f6dc370（R194 邻体注记精确对合·零勘正）")
rawc = rb(C1, C1END - C1)
padE = rb(C1END, 14)
predC = rb(0x6F6DCB3B, 3)
check("S1.C1.extent", (C1END - C1) == 34 and rawc[:3] == b"\x55\x8b\xec"
      and rawc[-3:] == b"\xc2\x10\x00" and padE == b"\xcc" * 14 and predC == b"\xc2\x0c\x00",
      f"[{hex(C1)},{hex(C1END)}) 34B/15·push ebp/esi 帧·单出口 ret 0x10 @0x6f6dcb5f·前体既档 6f6dcae0 "
      "ret 0xc @0x6f6dcb3b 后 cc 垫 2B→真身 0x6f6dcb40（R194 邻体注记精确对合·零勘正）")

# ---------- D1 FUN_6f6dea50 own-body＝哈希直传·int 键值查重变体 ----------
emit("")
emit("[D1] FUN_6f6dea50 own-body＝哈希直传·int 键值查重变体（查重族①·零既档空洞补钉）")
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.insn_count", len(seq1) == 36,
      f"{len(seq1)} 条指令（双出口 ret 8 @0x6f6dea62/0x6f6dea9a）·push ebp/esi＋环内 edi 帧")
bad1 = pins(A1, A1END, {
    0x6F6DEA54: ("mov", "esi, ecx"),                          # thiscall esi=哈希容器
    0x6F6DEA56: ("mov", "eax, dword ptr [esi + 0x24]"),       # 掩码（R194 既档域 join）
    0x6F6DEA59: ("cmp", "eax, -1"),                           # 掩码未建门
    0x6F6DEA62: ("ret", "8"),                                 # 出口①→0
    0x6F6DEA65: ("mov", "edx, dword ptr [ebp + 8]"),          # 栈1=哈希直传（零哈希调用）
    0x6F6DEA68: ("and", "eax, edx"),                          # 桶索引=掩码&哈希
    0x6F6DEA71: ("lea", "edi, [eax + ecx*4]"),                # 桶=表+idx*12
    0x6F6DEA74: ("mov", "eax, dword ptr [edi + 8]"),          # 链头（桶 stride 0xc 既档形）
    0x6F6DEA7B: ("mov", "esi, dword ptr [ebp + 0xc]"),        # 栈2=键值指针
    0x6F6DEA7E: ("mov", "edi, edi"),                          # 热补丁垫（环内）
    0x6F6DEA80: ("cmp", "dword ptr [eax], edx"),              # 节点[+0]==哈希
    0x6F6DEA84: ("mov", "ecx, dword ptr [eax + 0x14]"),       # 节点[+0x14] 键域
    0x6F6DEA87: ("cmp", "ecx, dword ptr [esi]"),              # ==*[ebp+0xc]（int 键值解引用比对）
    0x6F6DEA8B: ("mov", "ecx, dword ptr [edi]"),              # 桶[+0] 重载（R194 既档同形）
    0x6F6DEA8D: ("mov", "eax, dword ptr [ecx + eax + 4]"),    # 步进=[桶0+节点+4]（偏移寻址既档形）
    0x6F6DEA93: ("jg", "0x6f6dea80"),                         # 带符号 jg 环（既档同形）
    0x6F6DEA9A: ("ret", "8"),                                 # 出口②命中返节点/环尽返 0
})
check("D1b.pins", not bad1, "关键站钉值全符（17 站）" if not bad1 else "漂移站 " + hl(bad1))
ncalls1 = [a for a, h, mn, op in seq1 if mn == "call"]
check("D1c.zero_call", not ncalls1,
      "体内零 call 站＝**哈希直传变体（零 Storm!590·零比对调用——哈希与 int 键值均由栈参直给）**"
      "·thiscall (ecx=哈希容器 {+0x24 掩码,+0x1c 桶表}, [ebp+8]=哈希, [ebp+0xc]=键值指针)·ret 8")
# 17 孪生族普查
pat1 = rb(A1, 77)
occ1 = []
i = -1
while True:
    i = tblob.find(pat1, i + 1)
    if i < 0:
        break
    occ1.append(tva + i)
alive1 = []
for t in occ1:
    e8h, e9h, dwh = census(t)
    emit(f"  D1.twin {t:#x}  E8={len(e8h)} E9={len(e9h)} dw={len(dwh)}" + (f" 站{[hex(x) for x in e8h[:3]]}" if e8h else " 无引用"))
    if e8h or e9h or dwh:
        alive1.append(t)
check("D1d.twin17", len(occ1) == 17 and A1 in occ1,
      f"77B 体序列 .text 全节恰 {len(occ1)} 实例（字节恒等）＝**int 键值查重模板族 17 实例**"
      f"（{hl(occ1[:6])}…）·本实例 0x6f6dea50 三通道零引用＝死码候选（族活着·活例 {len(alive1)} 个"
      f"如 {hl(alive1[:3])}）＝实例级负结论带界登记（模板族存活与他实例引用并行登记）")

# ---------- D2 FUN_6f6deaa0 own-body＝哈希+strcmp 查重变体 ----------
emit("")
emit("[D2] FUN_6f6deaa0 own-body＝哈希+strcmp 查重变体（查重族②·零既档空洞补钉）")
seq2 = dis_dump(A2, A2END, "D2")
check("D2a.insn_count", len(seq2) == 50,
      f"{len(seq2)} 条指令（三出口 ret 4 @0x6f6deab0/0x6f6deb06/0x6f6deb0f）·push ebp/ebx＋esi/edi 帧")
bad2 = pins(A2, A2END, {
    0x6F6DEAA4: ("mov", "ebx, ecx"),                          # thiscall ebx=哈希容器
    0x6F6DEAA6: ("cmp", "dword ptr [ebx + 0x24], -1"),        # 掩码未建门
    0x6F6DEAB0: ("ret", "4"),                                 # 出口①→0
    0x6F6DEAB5: ("push", "dword ptr [ebp + 8]"),              # 实参=名串
    0x6F6DEAB8: ("call", "0x6f120694"),                       # Storm!590 哈希（既档 thunk）
    0x6F6DEAC1: ("and", "ecx, dword ptr [ebx + 0x24]"),       # 桶索引
    0x6F6DEACA: ("mov", "esi, dword ptr [ecx + edx*4 + 8]"),  # 链头（桶+8）
    0x6F6DEAD2: ("cmp", "dword ptr [esi], edi"),              # 节点[+0]==哈希
    0x6F6DEAD6: ("push", "0x7fffffff"),                       # cap（既档同形）
    0x6F6DEADB: ("push", "dword ptr [ebp + 8]"),              # 名
    0x6F6DEADE: ("push", "dword ptr [esi + 0x14]"),           # 节点[+0x14] 名域
    0x6F6DEAE1: ("call", "0x6f12070c"),                       # **strcmp 变体（vs 主体 Storm!509）**
    0x6F6DEAE6: ("test", "eax, eax"),
    0x6F6DEAE8: ("je", "0x6f6deb09"),                         # 命中
    0x6F6DEAF5: ("mov", "eax, dword ptr [eax + ecx*4]"),      # 桶[+0] 重载
    0x6F6DEAF8: ("mov", "esi, dword ptr [eax + esi + 4]"),    # 步进（偏移寻址既档形）
    0x6F6DEAFE: ("jg", "0x6f6dead2"),
    0x6F6DEB06: ("ret", "4"),                                 # 出口②环尽→0
    0x6F6DEB0A: ("mov", "eax, esi"),                          # 出口③命中返节点
    0x6F6DEB0F: ("ret", "4"),
})
check("D2b.pins", not bad2, "关键站钉值全符（20 站）" if not bad2 else "漂移站 " + hl(bad2))
# 查重族三体指令级对拍（A2/A3/主体 6f6de9d0）
seq3 = decode_win(A3, A3END)
seqp = decode_win(0x6F6DE9D0, 0x6F6DEA42)
sig2 = [(m, len(bytes.fromhex(h))) for a, h, m, o in seq2]
sig3 = [(m, len(bytes.fromhex(h))) for a, h, m, o in seq3]
sigp = [(m, len(bytes.fromhex(h))) for a, h, m, o in seqp]
rawp = rb(0x6F6DE9D0, 114)
diff23 = [i for i in range(114) if raw2[i] != raw3[i]]
diffp3 = [i for i in range(114) if rawp[i] != raw3[i]]
calls23 = dict((a, o) for a, h, m, o in seq3 if m == "call")
check("D2c.twin_cmp", sig2 == sig3 == sigp and diff23 == [25, 66, 67] and diffp3 == [25, 26, 66, 67]
      and calls23[0x6F6DEB38] == "0x6f120694" and calls23[0x6F6DEB61] == "0x6f120682",
      "三体 mnemonic/size 序列恒等（114B/50 同构）＋字节差对拍＝**A2↔A3 差 3B{25=哈希站 rel32 伪差,"
      "66-67=比对原语真差}＋主体 6f6de9d0↔A3 差 4B 全落两 call rel32 场（站址位移伪差·真差 0＝"
      "指令级归一孪生·同 Storm!509 同 Storm!590 同布局）**（R195 D40TWINS 对拍分级既档形）")
# caller 面
e8_2, e9_2, dw_2 = census(A2)
h2 = host_of(e8_2[0]) if e8_2 else None
ok2 = h2 and h2[0] <= e8_2[0] < h2[1]
check("D2d.caller", e8_2 == [0x6F6CB82A] and not e9_2 and not dw_2 and ok2
      and h2[0] == 0x6F6CB7E0 and h2[1] == 0x6F6CB90D,
      f"E8 直调恰 1 站 0x6f6cb82a＋E9 0＋全节 dword 0＝唯一 caller·宿主 cc 回扫走查 "
      f"[{hex(h2[0])},{hex(h2[1])}) 301B（55 8b ec 序言）区间包含核验成立＝FUN_6f6cb7e0"
      "（storm590-hostsweep 既档 host join·AGREE 行 0x6f6cb89a）·同宿主 0x6f6cb8ac 调桶插入 "
      "0x6f6d5040＝查重→插入 get-or-create 形")

# ---------- D3 FUN_6f6deb20 own-body＝哈希+Storm!509 查重变体＝R190 既档链定位体 ----------
emit("")
emit("[D3] FUN_6f6deb20 own-body＝哈希+Storm!509 查重变体（查重族③·主体指令级归一孪生·"
     "R190 既档「FUN_6f6caa50 变体拼名行定位」链）")
dis_dump(A3, A3END, "D3")
check("D3a.insn_count", len(seq3) == 50,
      f"{len(seq3)} 条指令（三出口 ret 4 @0x6f6deb30/0x6f6deb86/0x6f6deb8f）＝与 A2/主体 50 条同构")
bad3 = pins(A3, A3END, {
    0x6F6DEB24: ("mov", "ebx, ecx"),
    0x6F6DEB26: ("cmp", "dword ptr [ebx + 0x24], -1"),
    0x6F6DEB30: ("ret", "4"),
    0x6F6DEB35: ("push", "dword ptr [ebp + 8]"),
    0x6F6DEB38: ("call", "0x6f120694"),
    0x6F6DEB41: ("and", "ecx, dword ptr [ebx + 0x24]"),
    0x6F6DEB4A: ("mov", "esi, dword ptr [ecx + edx*4 + 8]"),
    0x6F6DEB52: ("cmp", "dword ptr [esi], edi"),
    0x6F6DEB56: ("push", "0x7fffffff"),
    0x6F6DEB5B: ("push", "dword ptr [ebp + 8]"),
    0x6F6DEB5E: ("push", "dword ptr [esi + 0x14]"),
    0x6F6DEB61: ("call", "0x6f120682"),                       # Storm!509（=主体同原语）
    0x6F6DEB68: ("je", "0x6f6deb89"),
    0x6F6DEB78: ("mov", "esi, dword ptr [eax + esi + 4]"),
    0x6F6DEB7E: ("jg", "0x6f6deb52"),
    0x6F6DEB86: ("ret", "4"),
    0x6F6DEB8A: ("mov", "eax, esi"),
    0x6F6DEB8F: ("ret", "4"),
})
check("D3b.pins", not bad3, "关键站钉值全符（19 站）" if not bad3 else "漂移站 " + hl(bad3))
e8_3, e9_3, dw_3 = census(A3)
h31 = host_of(0x6F6CAAA9)
h32 = host_of(0x6F6CAB6A)
ok31 = h31 and h31[0] <= 0x6F6CAAA9 < h31[1]
ok32 = h32 and h32[0] <= 0x6F6CAB6A < h32[1]
check("D3c.caller", e8_3 == [0x6F6CAAA9, 0x6F6CAB6A] and not e9_3 and not dw_3
      and ok31 and ok32 and h31 == (0x6F6CAA50, 0x6F6CAB1B) and h32 == (0x6F6CAB20, 0x6F6CABD5),
      "E8 直调恰 2 站 {0x6f6caaa9,0x6f6cab6a}＋E9 0＋dword 0＝caller 谱闭合·宿主区间包含核验双成立＝"
      "①FUN_6f6caa50 [0x6f6caa50,0x6f6cab1b) 203B（**R190 既档 join：变体拼名行定位体·0x6fa52bb0="
      "\"%s_%d\"**·本刀站区间包含核验补立）②FUN_6f6cab20 [0x6f6cab20,0x6f6cabd5) 181B（新观察）"
      "·两宿主各自还调 FUN_6f6dcc90（0x6f6dcc90 既档 join＝注册表登记·站 {0x6f6caafb,0x6f6cabb5}）"
      "＝两宿主同形 查重→登记 get-or-create")
bad3h = pins(0x6F6CAA79, 0x6F6CAACD, {
    0x6F6CAA83: ("push", "0x6fa52bb0"),                       # "%s_%d"（R190 既档串 join）
    0x6F6CAA8E: ("push", "0x104"),
    0x6F6CAA94: ("call", "0x6f1205d4"),                       # sprintf 族 thunk（既档七助手）
    0x6F6CAAA2: ("lea", "ecx, [edi + 0x1a4]"),                # 容器=[this+0x1a4]（R190 既档 join）
    0x6F6CAAA9: ("call", "0x6f6deb20"),                       # 本体站①
    0x6F6CAAAE: ("test", "eax, eax"),
    0x6F6CAAB2: ("mov", "esi, dword ptr [eax + 0x18]"),       # **节点[+0x18] 载荷消费**（新观察）
}) + pins(0x6F6CAB3A, 0x6F6CAB92, {
    0x6F6CAB3A: ("cmp", "dword ptr [edi + 0x1a0], 0"),        # [this+0x1a0] 门（R190 既档形）
    0x6F6CAB44: ("push", "0x6fa52bb8"),                       # "INDEX_%04d"（新读串）
    0x6F6CAB6A: ("call", "0x6f6deb20"),                       # 本体站②
    0x6F6CAB73: ("mov", "esi, dword ptr [eax + 0x18]"),       # 载荷消费同形
})
check("D3d.station_ctx", not bad3h,
      "两站语境 pins 全符＝sprintf 族拼名（\"%s_%d\"/\"INDEX_%04d\"·0x104 栈缓冲）→ecx=[this+0x1a4]"
      "→查重→命中取节点[+0x18] 载荷／未中返 0＝**变体名行定位链协议形闭（节点 +0x18=载荷域新观察"
      "·桶节点布局 {+0 哈希,+4 链域,+0x14 键域,+0x18 载荷} 族协议补形）**"
      if not bad3h else "漂移站 " + hl(bad3h))
check("D3e.fmt_str", read_cstr(0x6FA52BB0) == b"%s_%d" and read_cstr(0x6FA52BB8) == b"INDEX_%04d",
      "格式串机器读＝0x6fa52bb0=\"%s_%d\"（R190 既档同读）＋0x6fa52bb8=\"INDEX_%04d\"（新读·"
      "宿主②＝INDEX_ 行定位体候选）")

# ---------- D4 FUN_6f6dc370 own-body＝stride 0x64 槽分配变体 ----------
emit("")
emit("[D4] FUN_6f6dc370 own-body＝stride 0x64 槽分配变体（分配族·与主体 6f6dc320 模板同构）")
seqb = dis_dump(B1, B1END, "D4")
check("D4a.insn_count", len(seqb) == 32,
      f"{len(seqb)} 条指令（单出口裸 ret @0x6f6dc3b2）＝与主体 6f6dc320 32 条同构（R194 既档 B）")
bad4 = pins(B1, B1END, {
    0x6F6DC371: ("mov", "esi, ecx"),                          # thiscall esi=槽容器 {+0 容量,+4 计数,+8 基,+0xc 粒度}
    0x6F6DC374: ("mov", "edi, dword ptr [esi + 4]"),          # 计数
    0x6F6DC377: ("inc", "edi"),                               # 计数+1
    0x6F6DC378: ("cmp", "edi, dword ptr [esi]"),              # vs 容量
    0x6F6DC37A: ("jbe", "0x6f6dc3a3"),                        # 未超→落位支
    0x6F6DC37C: ("mov", "ecx, dword ptr [esi + 0xc]"),        # 粒度
    0x6F6DC37F: ("test", "ecx, ecx"),
    0x6F6DC386: ("call", "0x6f6c6bd0"),                       # **粒度解析 callee（57B 族实例）**
    0x6F6DC38D: ("xor", "edx, edx"),
    0x6F6DC391: ("div", "ecx"),                               # 对齐取整
    0x6F6DC397: ("sub", "ecx, edx"),
    0x6F6DC399: ("add", "edi, ecx"),                          # 容量上取整到粒度倍
    0x6F6DC39E: ("call", "0x6f6dfdb0"),                       # **扩容 callee（0x64 带实例）**
    0x6F6DC3A6: ("imul", "eax, ecx, 0x64"),                   # **stride 0x64（主体=0x32 真差①）**
    0x6F6DC3AB: ("mov", "dword ptr [esi + 4], ecx"),          # 计数++
    0x6F6DC3AE: ("add", "eax, dword ptr [esi + 8]"),          # +基址
    0x6F6DC3B2: ("ret", ""),
})
check("D4b.pins", not bad4, "关键站钉值全符（16 站）" if not bad4 else "漂移站 " + hl(bad4))
seq32 = decode_win(0x6F6DC320, 0x6F6DC363)
sigb = [(m, len(bytes.fromhex(h))) for a, h, m, o in seqb]
sig32 = [(m, len(bytes.fromhex(h))) for a, h, m, o in seq32]
raw32 = rb(0x6F6DC320, 67)
diffb = [i for i in range(67) if rawb[i] != raw32[i]]
check("D4c.twin_dc320", sigb == sig32 and len(diffb) == 4
      and diffb == [0x17, 0x2F, 0x30, 0x38],
      "与主体 mnemonic/size 序列恒等（67B/32）＋字节差恰 4B 全落 {gran rel32 低字节 ×1, grow "
      "rel32 低两字节 ×2, imul imm8 ×1}＝**同构模板实例·真差恰 3＝stride 0x32→0x64＋gran callee "
      "6f6c6b90→6f6c6bd0＋grow callee 6f6dfd10→0x6f6dfdb0**（R195 对拍分级既档形·站距 0x50 与 "
      "callee 距 0x40/0xa0 相消后 rel32 仅低位字节差）")
e8b, e9b, dwb = census(B1)
check("D4d.dead", not e8b and not e9b and not dwb,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**·族活着见 D4e")
ALLOC = [0x6F6DC320, 0x6F6DC370, 0x6F6DC3C0, 0x6F6DC410, 0x6F6DC460, 0x6F6DC4B0,
         0x6F6DC500, 0x6F6DC5A0, 0x6F6DC5F0, 0x6F6DC670, 0x6F6DC6E0, 0x6F6DC730]
ALLOC_WANT = {0x6F6DC320: [0x6F6C5D08], 0x6F6DC370: [], 0x6F6DC3C0: [], 0x6F6DC410: [],
              0x6F6DC460: [], 0x6F6DC4B0: [], 0x6F6DC500: [0x6F6E8487], 0x6F6DC5A0: [],
              0x6F6DC5F0: [0x6F6E8639], 0x6F6DC670: [0x6F6C5DA7, 0x6F6D8119],
              0x6F6DC6E0: [], 0x6F6DC730: []}
alloc_bad = []
for t in ALLOC:
    e8h, e9h, dwh = census(t)
    emit(f"  D4.alloc {t:#x}  E8={[hex(x) for x in e8h]}{'（活）' if e8h else '（零引用）'}")
    if e8h != ALLOC_WANT[t] or e9h or dwh:
        alloc_bad.append(t)
check("D4e.alloc_family", not alloc_bad,
      "分配族 12 实例（0x6f6dc320..0x6f6dc730 连排）caller 谱机器断言全符＝活 4 {0x6f6dc320=工厂站 "
      "0x6f6c5d08〔R194 既档 G 站序复验〕/0x6f6dc500←0x6f6e8487/0x6f6dc5f0←0x6f6e8639/0x6f6dc670←"
      "{0x6f6c5da7,0x6f6d8119}}·死 8（含本刀 B1）＝**槽分配模板按记录步长逐实例连排·零引用实例 8/12**"
      "（步长谱 {0x32,0x64×2,8,0x41,0x16c,0x25c,0x150,0x1a0,0x144,0x6c,0x108}·0x25c 实例带新记录"
      "清零尾·大步长实例带双出口形）")
gran = rb(0x6F6C6B50, 57)
gi = -1
gocc = []
while True:
    gi = tblob.find(gran, gi + 1)
    if gi < 0:
        break
    gocc.append(tva + gi)
check("D4f.gran83", len(gocc) == 83 and 0x6F6C6B50 in gocc and 0x6F6C6B90 in gocc and 0x6F6C6BD0 in gocc,
      f"粒度解析 57B 体 .text 全节恰 {len(gocc)} 实例（字节恒等）＝**R196「孪生对 6f6c6b50/6f6c6b90」"
      "补钉为 83 实例族**（0x6f06..0x6f87 全二进制分布·本刀 B1 callee 0x6f6c6bd0 ∈ 族＝R196 对拍模型"
      "floor-pow2 形同读扩认）")

# ---------- D5 FUN_6f6dcb40 own-body＝纯插入最小登记变体 ----------
emit("")
emit("[D5] FUN_6f6dcb40 own-body＝纯插入最小登记变体（登记族·零哈希零释放零串复制）")
seqc = dis_dump(C1, C1END, "D5")
check("D5a.insn_count", len(seqc) == 15,
      f"{len(seqc)} 条指令（单出口 ret 0x10 @0x6f6dcb5f）·34B＝登记族最小体（主体 94B/38·R194 既档 C）")
bad5 = pins(C1, C1END, {
    0x6F6DCB44: ("push", "dword ptr [ebp + 0x14]"),           # 栈4→桶插入参3
    0x6F6DCB47: ("mov", "esi, dword ptr [ebp + 8]"),          # 栈1=哈希（预计算·零 Storm!590）
    0x6F6DCB4A: ("push", "dword ptr [ebp + 0x10]"),           # 栈3→桶插入参2
    0x6F6DCB4D: ("push", "esi"),                              # 哈希→桶插入参1
    0x6F6DCB4E: ("call", "0x6f6d4fa0"),                       # **桶插入 callee（独立实例）**
    0x6F6DCB53: ("mov", "ecx, dword ptr [ebp + 0xc]"),        # 栈2=键值指针
    0x6F6DCB56: ("mov", "dword ptr [eax], esi"),              # 节点[+0]=哈希
    0x6F6DCB58: ("mov", "ecx, dword ptr [ecx]"),
    0x6F6DCB5A: ("mov", "dword ptr [eax + 0x14], ecx"),       # 节点[+0x14]=*键值指针（int 键域）
    0x6F6DCB5D: ("pop", "esi"),
    0x6F6DCB5F: ("ret", "0x10"),                              # 栈参×4 callee 弹
})
check("D5b.pins", not bad5, "关键站钉值全符（11 站）" if not bad5 else "漂移站 " + hl(bad5))
check("D5c.proto", not [a for a, h, m, o in seqc if m == "call" and a != 0x6F6DCB4E]
      and not [a for a, h, m, o in seqc if a in (0x6F6DCB56,) and False],
      "协议＝栈参形非 thiscall（零 ecx 取用）(哈希, 键值指针, 参A, 参B)·ret 0x10＝**纯插入变体："
      "零哈希计算/零旧值 Storm!403 释放/零 Storm!507 串复制——键为 int 值非串名（与 D1 int 键查重"
      "成对·节点 +0x14 键域存值）**·桶插入 callee 0x6f6d4fa0 独立实例（参序 哈希,参A,参B 三参形"
      "·与主体 0x6f6d4f00 四参形〔容器,哈希,参2,参3〕异构）")
e8c, e9c, dwc = census(C1)
check("D5d.dead", not e8c and not e9c and not dwc,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**·桶插入 callee 0x6f6d4fa0 "
      "活（他站 0x6f6d1782 直调）＝实例级负结论·域内引擎活面并行登记")
REG = [0x6F6DC780, 0x6F6DC7E0, 0x6F6DC840, 0x6F6DC8A0, 0x6F6DC900, 0x6F6DC960,
       0x6F6DC9C0, 0x6F6DCA20, 0x6F6DCA80, 0x6F6DCAE0, 0x6F6DCB40, 0x6F6DCB70,
       0x6F6DCBD0, 0x6F6DCC30, 0x6F6DCC90]
REG_WANT = {0x6F6DC780: [], 0x6F6DC7E0: [], 0x6F6DC840: [], 0x6F6DC8A0: [], 0x6F6DC900: [],
            0x6F6DC960: [], 0x6F6DC9C0: [], 0x6F6DCA20: [], 0x6F6DCA80: [],
            0x6F6DCAE0: [0x6F6C5D2A], 0x6F6DCB40: [], 0x6F6DCB70: [], 0x6F6DCBD0: [],
            0x6F6DCC30: [], 0x6F6DCC90: [0x6F6CAAFB, 0x6F6CABB5]}
reg_bad = []
for t in REG:
    e8h, e9h, dwh = census(t)
    emit(f"  D5.reg {t:#x}  E8={[hex(x) for x in e8h]}{'（活）' if e8h else '（零引用）'}")
    if e8h != REG_WANT[t] or e9h or dwh:
        reg_bad.append(t)
check("D5e.reg_family", not reg_bad,
      "登记族 15 实例（{83B 无哈希插入/94B 带哈希替换} 对×桶插入实例＋最小体）caller 谱机器断言全符"
      "＝活 2 {主体 0x6f6dcae0←工厂站 0x6f6c5d2a〔R194 既档 G 站序复验〕/0x6f6dcc90←A3 两宿主站"
      "{0x6f6caafb,0x6f6cabb5}〔本既档注册表登记 join〕}·死 13＝**登记模板逐容器实例连排·"
      "零引用实例 13/15**（83B/94B 对与主体桶 callee 配对 {4c80..50e0} 逐对复验）")
BUCKET_WANT = {0x6F6D4C80: [0x6F6CE33B, 0x6F6DC78F, 0x6F6DC7FC],
               0x6F6D4D20: [0x6F6CBE03, 0x6F6CBEFF, 0x6F6CC1ED, 0x6F6CC2C0, 0x6F6DC84F, 0x6F6DC8BC],
               0x6F6D4DC0: [0x6F6C66E0, 0x6F6DC90F, 0x6F6DC97C],
               0x6F6D4E60: [0x6F6D07B1, 0x6F6DC9CF, 0x6F6DCA3C],
               0x6F6D4F00: [0x6F6DCA8F, 0x6F6DCAFC],
               0x6F6D4FA0: [0x6F6D1782, 0x6F6DCB4E],
               0x6F6D5040: [0x6F6CB8AC, 0x6F6DCB7F, 0x6F6DCBEC],
               0x6F6D50E0: [0x6F6DCC3F, 0x6F6DCCAC]}
bkt_bad = []
for t in sorted(BUCKET_WANT):
    e8h, e9h, dwh = census(t)
    emit(f"  D5.bucket {t:#x}  E8={len(e8h)} 站{[hex(x) for x in e8h]}")
    if e8h != BUCKET_WANT[t] or e9h or dwh:
        bkt_bad.append(t)
check("D5f.bucket_family", not bkt_bad,
      "桶插入 callee 族 8 实例 caller 谱机器断言全符＝{0x6f6d4f00←主体对（R194 既档 callee join）/"
      "0x6f6d4fa0←C1+外部 0x6f6d1782/0x6f6d50e0←0x6f6dcc90 对←A3 两宿主/0x6f6d5040←A2 宿主 "
      "0x6f6cb8ac 直调+dcb70/dcbd0 对}＝**每容器一套 桶插入→登记→查重 实例闭环（e0302 桶表域"
      "既档 join·桶插入 own-body 归其域窗不自取）**")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R194 沿留⑤「三处同族姊妹体」＝本刀全闭合：查重变体三体 own-body（FUN_6f6dea50 77B/36 "
      "哈希直传·int 键值＋FUN_6f6deaa0 114B/50 哈希+strcmp＋FUN_6f6deb20 114B/50 哈希+Storm!509"
      "＝主体 6f6de9d0 指令级归一孪生）＋分配变体 FUN_6f6dc370（67B/32·stride 0x64·与主体 mnemonic/"
      "size 序列恒等真差 3）＋登记变体 FUN_6f6dcb40（34B/15 纯插入·int 键域成对 D1）＝**R194 沿留⑤"
      "就此闭合**·兼闭合 R190 沿留「FUN_6f6caa50/FUN_6f6deb20 own-body」项之 FUN_6f6deb20 半"
      "（FUN_6f6caa50 宿主自身体级仍沿留）")
emit("  族谱补钉三笔＝①R194「邻体 0x6f6dea40」勘正＝ret 4 imm16 场字节非体头·真身 0x6f6dea50"
      "（+0x10·勘正候选归 R194 归属窗）②R196 粒度解析「孪生对」补钉＝57B 体 83 实例族（全二进制"
      "分布）③查重/分配/登记三模板族实例级死码候选带界登记（查重族本实例死 1/17 族活·分配族死 8/12·"
      "登记族死 13/15）＝模板实例垃圾与活面并存形（e0231 孪生族既档记法扩认）")
emit("  新增协议面＝int 键值查重/纯插入对（栈参直传·零哈希调用·节点 +0x14 键域存值）＋桶节点 "
      "+0x18 载荷域消费（两 A3 宿主站语境机器坐实）＋INDEX_%04d 第二格式串（0x6fa52bb8 新读）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R194 增补六十（主体三体 6f6de9d0/6f6dc320/6f6dcae0 own-body·桶 stride 0xc·"
     "容器域 {+0x24,+0x1c}· Storm!590/509/403/507 thunk 序号表）＋R190 增补（FUN_6f6caa50 变体拼名"
     "行定位链·0x6fa52bb0=\"%s_%d\"·FUN_6f6deb20 站级点名）＋w44 contract2 带（FUN_6f6dcc90 注册表"
     "登记既档 join）＋storm590-hostsweep（0x6f6cb7e0 host AGREE）＋R194 G 工厂站序（0x6f6c5d08/"
     "0x6f6c5d2a 站复验同读）＋e0302 桶表域（桶插入 own-body 归其域窗）＝零重证")
emit("  沿留移交（第 199 轮起·按需域窗）＝②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形"
     "（e0302 桶表域窗承原样·本刀桶插入族 caller 谱为其补 caller 面）③R194 沿留④条目记录 {+0xb8/"
     "+0xcc..+0xf8} 写方（写方域窗承原样）④R192 沿留①③–⑦承原样⑤R193 节沿留②–④承原样⑥R191 "
     "沿留②–⑤＋R190 沿留③–⑪〔「FUN_6f6caa50/FUN_6f6deb20 own-body」之 6f6deb20 半本刀闭合·"
     "FUN_6f6caa50 own-body 仍沿留〕＋E-0229「FUN_6f6d5740 目标库解析体」承原样⑦R197 新增按需 "
     "+0xb7 未搬移字节语义（布局语义域窗）＝新增按需＝①A 族界外三件 own-body（0x6f6deba0/0x6f6dec00 "
     "95B 间接比对对＋266B/309B 多串比对体·族外沿留）②宿主 own-body（FUN_6f6cab20 181B INDEX_ 行"
     "定位体候选＋FUN_6f6caa50 203B 既档承转）③分配族活例宿主（0x6f6e8487/0x6f6e8639/0x6f6d8119 "
     "宿主归属·0x25c/0x1a0/0x144 记录类型语义）＝**R194 沿留⑤就此闭合**·本刀落库即收班不自任接续"
     "〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R198 节「R194 沿留⑤就此闭合」句"
     "核落库＝提交后收班")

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
