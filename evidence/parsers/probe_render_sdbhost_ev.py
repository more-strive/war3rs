# -*- coding: utf-8 -*-
"""RENDER-SDBHOST-EV 探针（render worldrender 线·R198 节「新增按需」②④）：宿主 own-body 三体
＝FUN_6f6caa50 变体拼名行定位体 own-body（203B/69·R190 既档承转闭合·"%s_%d"→[this+0x1a4] 查重/
登记）＋FUN_6f6cab20 INDEX_ 行定位体 own-body（181B/61·R198 承转闭合·"INDEX_%04d" 同容器）＋
FUN_6f6cb7e0 A2 宿主 own-body（301B/100·storm590-hostsweep 既档 host·"%08X_%d" 第三格式串新读·
[ebx+0x224] 名域 get-or-insert＋线性扫描回退·Storm!403/507 键串替换尾）＝caa50 caller 七站宿主全
归属（新宿主四件＋站 0x6f6d0ce7 真宿主勘正＝cc 回扫假宿主 FUN_6f6d0ca0 界外·线性可达法定谳
FUN_6f6d0cd0 93B）＋FUN_6f6d0ca0 extent 结构补钉（29B 主段＋无缝命中尾 18B·jne 跨 cc 缺垫）。

用法：
  python -I evidence/parsers/probe_render_sdbhost_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝0x6f6caa50/0x6f6cab20/0x6f6cb7e0 两形全库检索：三址仅站级/宿主级点名在档
〔R190 变体拼名链·R198 站语境 pins·storm590-hostsweep AGREE 行 0x6f6cb89a〕，own-body 体级
零在档＝空洞成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动
或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost-ev.txt")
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


def walk_reaches(start, station):
    """自 start 线性解码（int3/(bad) 即断），station 须落在指令边界且在断前。"""
    for x in md.disasm(rb(start, station - start + 16), start):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            return None
        if x.address == station:
            end = x.address + x.size
            for y in md.disasm(rb(x.address, 0x800), x.address):
                if y.mnemonic == "int3" or y.mnemonic == "(bad)":
                    break
                end = y.address + y.size
            return end
    return None


def host_of(station):
    """caller 站宿主＝站前最近 cc≥2 垫后线性解码·须线性可达含站（171-173 号教训：cc 回扫跨
    无缝段＝假宿主，不达站即作废）。返回 (start,end,naive_ok)。"""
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
    end = walk_reaches(best, station)
    return (best, end, end is not None and best <= station < end)


def host_of_linear(station):
    """回退：站前窗内枚举 55 序言候选（前邻 cc/ret-jmp 边界），线性可达含站者取体最长。"""
    cands = []
    for p in range(station - 0x600, station + 1):
        raw = rb(p, 3)
        if raw[:1] != b"\x55":
            continue
        prev = rb(p - 1, 1)
        if prev != b"\xcc" and prev[0] != 0xC3 and prev[0] != 0xC2 and prev[0] not in (
                0xE9, 0xEB):
            continue
        end = walk_reaches(p, station)
        if end is not None:
            cands.append((p, end))
    if not cands:
        return None
    return max(cands, key=lambda t: t[1] - t[0])


def read_cstr(va, cap=96):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end]


# ---------- S1 三体 extent＋真界＋前后垫 ----------
emit("")
emit("[S1] 三体 extent＋真界（零桥 PE 直读·机器读·前后垫逐字节）")
A, AEND = 0x6F6CAA50, 0x6F6CAB1B   # caa50
B, BEND = 0x6F6CAB20, 0x6F6CABD5   # cab20
C, CEND = 0x6F6CB7E0, 0x6F6CB90D   # cb7e0
rawa = rb(A, AEND - A)
padA = rb(AEND, 5)
predA = rb(A - 5, 5)
nxtA = rb(0x6F6CAB20, 3)
check("S1.caa50.extent", (AEND - A) == 203 and rawa[:9] == bytes.fromhex("558bec81ec10010000")
      and rawa[-3:] == b"\xc2\x08\x00" and padA == b"\xcc" * 5
      and predA == b"\x00" + b"\xcc" * 4 and rb(A - 8, 3) == b"\x5d\xc2\x08"
      and nxtA == b"\x55\x8b\xec",
      f"[{hex(A)},{hex(AEND)}) 203B/69·push ebp 帧＋cookie 0x6fb6a774·双出口 ret 8 "
      "@0x6f6caaca/0x6f6cab18·尾垫 cc×5→后邻 cab20·前邻 ret 8 @0x6f6caa48（5d c2 08 00）后 "
      "cc×5＝真界闭")
rawb = rb(B, BEND - B)
padB = rb(BEND, 11)
nxtB = rb(0x6F6CABE0, 4)
check("S1.cab20.extent", (BEND - B) == 181 and rawb[:9] == bytes.fromhex("558bec81ec08010000")
      and rawb[-3:] == b"\xc2\x04\x00" and padB == b"\xcc" * 11 and nxtB[:3] == b"\x55\x8b\xec",
      f"[{hex(B)},{hex(BEND)}) 181B/61·push ebp 帧＋cookie·双出口 ret 4 "
      "@0x6f6cab8b/0x6f6cabd2·尾垫 cc×11→后邻 FUN_6f6cabe0（e0340 既档 77B 基础带行柄 extent "
      f"复钉 [0x6f6cabe0,0x6f6cac2d)·walk {walk_reaches(0x6F6CABE0, 0x6F6CABEA):#x}）＝真界闭")
rawc = rb(C, CEND - C)
padC = rb(CEND, 6)
predC = rb(C - 6, 6)
nxtC = rb(0x6F6CB910, 4)
check("S1.cb7e0.extent", (CEND - C) == 301 and rawc[:9] == bytes.fromhex("558bec81ec0c040000")
      and rawc[-2:] == b"\xeb\x86" and padC[:3] == b"\xcc" * 3 and padC[3:] != b"\xcc"
      and predC == b"\xcc" * 6 and rb(C - 10, 3) == b"\xc2\x04\x00"
      and nxtC[:3] == b"\x55\x8b\xec",
      f"[{hex(C)},{hex(CEND)}) 301B/100·push ebp 帧＋cookie 0x6fb6a774·双出口 ret 8 "
      "@0x6f6cb844/0x6f6cb906＋汇流尾跳 jmp 0x6f6cb893 @0x6f6cb90b（eb 86·线性命中并入登记尾）"
      "·尾垫 cc×3→后邻 0x6f6cb910（55 8b ec 81 ec 18 01…）·前邻 ret 4 @0x6f6cb7d6 后 cc×7＝真界闭")

# ---------- D1 FUN_6f6caa50 own-body＝变体拼名行定位体（R190 承转闭合） ----------
emit("")
emit("[D1] FUN_6f6caa50 own-body＝变体拼名行定位体（R190 沿留承转闭合·零既档空洞补钉）")
seqa = dis_dump(A, AEND, "D1")
check("D1a.insn_count", len(seqa) == 69,
      f"{len(seqa)} 条指令（双出口 ret 8 @0x6f6caaca 空 payload 臂/0x6f6cab18 命中·登记臂·零 jmp）"
      "·thiscall (ecx=edi=this, [ebp+8]=4CC id, [ebp+0xc]=变体序号 Y)")
bad1 = pins(A, AEND, {
    0x6F6CAA50: ("push", "ebp"),
    0x6F6CAA59: ("mov", "eax, dword ptr [0x6fb6a774]"),        # cookie（e0281 事实① join）
    0x6F6CAA64: ("mov", "esi, dword ptr [ebp + 0xc]"),         # Y（e0249 面① 签名 join）
    0x6F6CAA67: ("lea", "edx, [ebp - 0xc]"),                   # 4CC 串出参缓冲
    0x6F6CAA6D: ("mov", "ecx, dword ptr [ebp + 8]"),           # id
    0x6F6CAA70: ("call", "0x6f6c8d00"),                        # 4CC→串（e0229 U-1 链 join）
    0x6F6CAA75: ("cmp", "dword ptr [edi + 0x1a0], 0"),         # [this+0x1a0] 门（R190 既档形）
    0x6F6CAA7C: ("je", "0x6f6caacd"),                          # 门关→登记路
    0x6F6CAA83: ("push", "0x6fa52bb0"),                        # "%s_%d"（R190 既档串 join）
    0x6F6CAA8E: ("push", "0x104"),
    0x6F6CAA94: ("call", "0x6f1205d4"),                        # Storm!578 拼名（e0300 既档）
    0x6F6CAA99: ("add", "esp, 0x14"),                          # 五实参cdecl（buf,cap,fmt,&串,Y）
    0x6F6CAAA2: ("lea", "ecx, [edi + 0x1a4]"),                 # 容器=[this+0x1a4]
    0x6F6CAAA9: ("call", "0x6f6deb20"),                        # A3 查重（R198 既档 own-body）
    0x6F6CAAB2: ("mov", "esi, dword ptr [eax + 0x18]"),        # 节点[+0x18] 载荷（R198 既档消费）
    0x6F6CAAB7: ("jne", "0x6f6cab07"),                         # 载荷非零→返回
    0x6F6CAABA: ("xor", "eax, eax"),                           # 出口①载荷空→0
    0x6F6CAACA: ("ret", "8"),
    0x6F6CAACE: ("mov", "ecx, edi"),
    0x6F6CAAD0: ("call", "0x6f6cda40"),                        # miss 行槽（R190 既档 join）
    0x6F6CAAD8: ("mov", "ecx, eax"),
    0x6F6CAADA: ("call", "0x6f17bd00"),                        # GetOrCreate HDBENTRY（e0229 N-1）
    0x6F6CAAE6: ("mov", "esi, eax"),                           # esi=条目
    0x6F6CAAF5: ("lea", "ecx, [edi + 0x1a4]"),
    0x6F6CAAFB: ("call", "0x6f6dcc90"),                        # 注册表登记（R198 既档 join）
    0x6F6CAB04: ("mov", "dword ptr [eax + 0x18], esi"),        # 载荷:=条目
    0x6F6CAB0A: ("mov", "eax, esi"),                           # 出口②返条目
    0x6F6CAB10: ("call", "0x6f771125"),                        # cookie check（e0281 既档 join）
    0x6F6CAB18: ("ret", "8"),
})
check("D1b.pins", not bad1, "关键站钉值全符（29 站）" if not bad1 else "漂移站 " + hl(bad1))
callsa = [o for _, _, m, o in seqa if m == "call"]
check("D1c.calls", len(callsa) == 8 and callsa[0] == "0x6f6c8d00"
      and callsa[1] == "0x6f1205d4" and callsa[2] == "0x6f6deb20"
      and callsa[4] == "0x6f6cda40" and callsa[5] == "0x6f17bd00"
      and callsa[6] == "0x6f6dcc90",
      "call 站表 8＝{0x6f6c8d00 4CC→串, 0x6f1205d4 Storm!578 拼名, 0x6f6deb20 A3 查重, "
      "0x6f771125 cookie×2, 0x6f6cda40 miss 行槽, 0x6f17bd00 GetOrCreate, 0x6f6dcc90 登记}"
      "＝语义＝sprintf \"<4CC串>_<Y>\"→[this+0x1a4] 查重→命中返节点[+0x18] 载荷（HDBENTRY）／"
      "miss→FUN_6f6cda40(Y) 行槽→FUN_6f17bd00(槽,&id串) 命名条目→登记 [名]=条目→返条目"
      "＝**变体拼名行定位 get-or-create 全形（R190 既档「体级不转录」就此闭合）**")
# caller 谱七站
e8a, e9a, dwa = census(A)
hosts_a = {}
for st in (0x6F6C4F29, 0x6F6C843D, 0x6F6CE8CD, 0x6F6CF0BE, 0x6F6D0CE7, 0x6F6D16CD, 0x6F6D1C2D):
    hosts_a[st] = host_of(st)
for st, hh in hosts_a.items():
    end_s = f"{hh[1]:#x}" if hh[1] is not None else "None(int3 断于站前)"
    emit(f"  D1.caller {st:#x} -> naive {hh[0]:#x}..{end_s} reach={hh[2]}")
expect_a = {0x6F6C4F29: (0x6F6C4EA0, 0x6F6C5032), 0x6F6C843D: (0x6F6C8430, 0x6F6C848D),
            0x6F6CE8CD: (0x6F6CE8C0, 0x6F6CE8F2), 0x6F6CF0BE: (0x6F6CF0B0, 0x6F6CF0E2),
            0x6F6D16CD: (0x6F6D16C0, 0x6F6D1716), 0x6F6D1C2D: (0x6F6D1C20, 0x6F6D1C52)}
bad_h = [hex(st) for st, hh in hosts_a.items() if st in expect_a and not hh[2]]
ok_a = e8a == [0x6F6C4F29, 0x6F6C843D, 0x6F6CE8CD, 0x6F6CF0BE, 0x6F6D0CE7, 0x6F6D16CD,
               0x6F6D1C2D] and not e9a and not dwa and not bad_h
for st, hh in expect_a.items():
    ok_a = ok_a and hosts_a[st][0] == hh[0] and hosts_a[st][1] == hh[1]
check("D1d.callers", ok_a,
      "E8 直调恰 7 站＋E9 0＋全节 dword 0＝caller 谱闭合·六站宿主区间包含核验成立＝"
      "①0x6f6c4f29∈FUN_6f6c4ea0 [..402B]（e0340 既档 \"%s%c%d\" 名构造+组 4 升级域查名）"
      "②0x6f6c843d∈FUN_6f6c8430 [..93B]（band2-nines 既档 field0 组合路径）"
      "③0x6f6ce8cd∈FUN_6f6ce8c0 [..50B/21条]（e0300 C 既档 extent 复钉同读）"
      "④0x6f6cf0be∈FUN_6f6cf0b0 [..50B/23]（新登记）⑤0x6f6d16cd∈FUN_6f6d16c0 [..86B/33]（新登记）"
      "⑥0x6f6d1c2d∈FUN_6f6d1c20 [..50B/21]（新登记）·站⑦ 0x6f6d0ce7 单独勘正见 D4")
# 真宿主勘正（站 0x6f6d0ce7）
hh7 = hosts_a[0x6F6D0CE7]
lin7 = host_of_linear(0x6F6D0CE7)
check("D1e.true_host", not hh7[2] and hh7[1] is None and lin7 == (0x6F6D0CD0, 0x6F6D0D2D),
      f"站 0x6f6d0ce7 cc 回扫候选 FUN_6f6d0ca0 [..0x6f6d0ccf) 线性解码 int3 断于站前＝**区间包含"
      f"不成立（站址邻域≠归属·R523 教训形）**·线性可达回退＝真宿主 **FUN_6f6d0cd0 "
      f"[0x6f6d0cd0,0x6f6d0d2d) 93B/37·单 int3 垫 0x6f6d0ccf 后 55 8b ec 序言·新体零在档**"
      f"（lin={lin7[0]:#x}..{lin7[1]:#x}）＝真宿主定谳（cc 回扫跨无缝段假宿主陷阱实测）")

# ---------- D2 FUN_6f6cab20 own-body＝INDEX_ 行定位体（R198 承转闭合） ----------
emit("")
emit("[D2] FUN_6f6cab20 own-body＝INDEX_ 行定位体（R198 沿留承转闭合·零既档空洞补钉）")
seqb = dis_dump(B, BEND, "D2")
check("D2a.insn_count", len(seqb) == 61,
      f"{len(seqb)} 条指令（双出口 ret 4 @0x6f6cab8b 空 payload 臂/0x6f6cabd2 登记臂·零 jmp）"
      "·thiscall (ecx=edi=this, [ebp+8]=行序号)")
bad2 = pins(B, BEND, {
    0x6F6CAB20: ("push", "ebp"),
    0x6F6CAB34: ("mov", "esi, dword ptr [ebp + 8]"),           # 行序号
    0x6F6CAB3A: ("cmp", "dword ptr [edi + 0x1a0], 0"),         # [this+0x1a0] 门
    0x6F6CAB41: ("je", "0x6f6cab8e"),
    0x6F6CAB44: ("push", "0x6fa52bb8"),                        # "INDEX_%04d"（R198 新读复钉）
    0x6F6CAB4F: ("push", "0x104"),
    0x6F6CAB55: ("call", "0x6f1205d4"),                        # Storm!578 拼名
    0x6F6CAB5A: ("add", "esp, 0x10"),                          # 四实参（buf,cap,fmt,序号）
    0x6F6CAB63: ("lea", "ecx, [edi + 0x1a4]"),                 # 同容器 [this+0x1a4]
    0x6F6CAB6A: ("call", "0x6f6deb20"),                        # A3 查重
    0x6F6CAB73: ("mov", "esi, dword ptr [eax + 0x18]"),        # 载荷消费同形
    0x6F6CAB7B: ("xor", "eax, eax"),
    0x6F6CAB8B: ("ret", "4"),
    0x6F6CAB8E: ("mov", "ecx, dword ptr [edi + 4]"),           # miss→分配器=[this+4]
    0x6F6CAB91: ("lea", "edx, [esi + 1]"),                     # edx=序号+1
    0x6F6CAB94: ("call", "0x6f17bc80"),                        # HDBENTRY 构造（e0229 N-1 join）
    0x6F6CAB99: ("cmp", "dword ptr [edi + 0x1a0], 0"),         # 门复验（caa50 同构）
    0x6F6CABAF: ("lea", "ecx, [edi + 0x1a4]"),
    0x6F6CABB5: ("call", "0x6f6dcc90"),                        # 登记
    0x6F6CABBE: ("mov", "dword ptr [eax + 0x18], esi"),
    0x6F6CABD2: ("ret", "4"),
})
check("D2b.pins", not bad2, "关键站钉值全符（21 站）" if not bad2 else "漂移站 " + hl(bad2))
callsb = [o for _, _, m, o in seqb if m == "call"]
check("D2c.calls", len(callsb) == 6 and callsb[0] == "0x6f1205d4" and callsb[1] == "0x6f6deb20"
      and callsb[3] == "0x6f17bc80" and callsb[4] == "0x6f6dcc90",
      "call 站表 6＝{0x6f1205d4, 0x6f6deb20, 0x6f771125 cookie×2, 0x6f17bc80, 0x6f6dcc90}"
      "＝语义＝sprintf \"INDEX_%04d\"→同容器 [this+0x1a4] 查重→命中返节点[+0x18]／miss→"
      "**FUN_6f17bc80([this+4], 序号+1) 直接构造 HDBENTRY（零行槽查·与 caa50 miss 路 cda40+"
      "17bd00 两段形异构＝本刀定谳差）**→登记→返条目＝INDEX_ 行定位 get-or-create 全形")
e8b, e9b, dwb = census(B)
h_b = host_of(0x6F6CABEA)
check("D2d.caller", e8b == [0x6F6CABEA] and not e9b and not dwb and h_b[2]
      and h_b[0] == 0x6F6CABE0 and h_b[1] == 0x6F6CAC2D,
      "E8 直调恰 1 站 0x6f6cabea＋E9 0＋全节 dword 0＝唯一 caller·宿主 FUN_6f6cabe0 "
      "[0x6f6cabe0,0x6f6cac2d) 77B/34（**e0340 既档「77B 表柄」extent 复钉同读**·e0281 事实⑤"
      "基础带行柄 join）·站语境＝cab20(edi=this, esi=行序号) 定位→FUN_6f17c1a0(条目, "
      "[edi+0x11c]) 取值＝行柄取值内嵌 INDEX_ 名域缓存·本宿主 own-body 仍沿留（非本刀面）")

# ---------- D3 FUN_6f6cb7e0 own-body＝A2 宿主·"%08X_%d" 名域 get-or-insert ----------
emit("")
emit("[D3] FUN_6f6cb7e0 own-body＝A2 宿主（storm590-hostsweep 既档 host·零既档空洞补钉）")
seqc = dis_dump(C, CEND, "D3")
check("D3a.insn_count", len(seqc) == 100,
      f"{len(seqc)} 条指令（双出口 ret 8 @0x6f6cb844 查重命中臂/0x6f6cb906 登记臂＋汇流尾跳 "
      "jmp 0x6f6cb893 @0x6f6cb90b＝线性命中并入登记尾）·thiscall (ecx=ebx=this, [ebp+8]=p1, "
      "[ebp+0xc]=p2)")
bad3 = pins(C, CEND, {
    0x6F6CB7E0: ("push", "ebp"),
    0x6F6CB7F4: ("push", "dword ptr [ebp + 0xc]"),             # p2（cdecl 尾实参）
    0x6F6CB7FF: ("push", "dword ptr [ebp + 8]"),               # p1（首实参）
    0x6F6CB802: ("push", "0x6fa533bc"),                        # **"%08X_%d"（本刀新读）**
    0x6F6CB807: ("push", "0x400"),
    0x6F6CB80D: ("call", "0x6f1205d4"),                        # Storm!578 拼名
    0x6F6CB812: ("add", "esp, 0x14"),
    0x6F6CB815: ("lea", "eax, [ebx + 0x224]"),                 # **名域容器=[this+0x224]（异于 caa50/cab20 +0x1a4）**
    0x6F6CB821: ("mov", "dword ptr [ebp - 0x408], eax"),
    0x6F6CB82A: ("call", "0x6f6deaa0"),                        # A2 查重（R198 既档 own-body）
    0x6F6CB833: ("mov", "eax, dword ptr [eax + 0x18]"),        # 载荷消费同形
    0x6F6CB844: ("ret", "8"),                                  # 出口①
    0x6F6CB84B: ("call", "0x6f6dd650"),                        # 基础带表数（e0340/e0281 既档）
    0x6F6CB852: ("mov", "dword ptr [ebp - 0x40c], eax"),
    0x6F6CB863: ("call", "0x6f6cabe0"),                        # 基础带行柄（e0340 既档）
    0x6F6CB86D: ("call", "0x6f6ca970"),                        # 值① getter（新·零在档）
    0x6F6CB872: ("cmp", "eax, dword ptr [ebp + 8]"),           # 值①==p1
    0x6F6CB87A: ("call", "0x6f6ca8d0"),                        # 值② getter（新·零在档）
    0x6F6CB87F: ("cmp", "eax, dword ptr [ebp + 0xc]"),         # 值②==p2
    0x6F6CB882: ("je", "0x6f6cb909"),                          # 双值命中→ebx:=行柄→汇流
    0x6F6CB891: ("xor", "ebx, ebx"),                           # 未命中 ebx=0（payload 空）
    0x6F6CB89A: ("call", "0x6f120694"),                        # Storm!590 哈希（hostsweep AGREE 站）
    0x6F6CB89F: ("mov", "ecx, dword ptr [ebp - 0x408]"),       # ecx=容器
    0x6F6CB8AC: ("call", "0x6f6d5040"),                        # 桶插入三参形（hash,0,0·R198 族谱）
    0x6F6CB8B9: ("mov", "dword ptr [edi], esi"),               # 节点[+0]=哈希
    0x6F6CB8BB: ("mov", "eax, dword ptr [edi + 0x14]"),        # 旧键域
    0x6F6CB8BE: ("cmp", "eax, ecx"),                           # ==本栈缓冲址→跳过（同址快路）
    0x6F6CB8C8: ("push", "0xad7"),                             # 行 0xad7（R192 既档精化 join）
    0x6F6CB8CD: ("push", "0x6f9518fc"),                        # stpl.h tag（e0281 事实㊺ join）
    0x6F6CB8D3: ("call", "0x6f1205ce"),                        # Storm!403 释放旧键（e0053⑧ join）
    0x6F6CB8D8: ("push", "0xad8"),                             # 行 0xad8（507 复制）
    0x6F6CB8E9: ("call", "0x6f120688"),                        # Storm!507 复制新键（e0053⑧ join）
    0x6F6CB8EE: ("mov", "dword ptr [edi + 0x14], eax"),        # 节点[+0x14]=新键串
    0x6F6CB8F4: ("mov", "eax, ebx"),
    0x6F6CB8F6: ("mov", "dword ptr [edi + 0x18], ebx"),        # 节点[+0x18] 载荷:=行柄/0
    0x6F6CB906: ("ret", "8"),                                  # 出口②
    0x6F6CB909: ("mov", "ebx, edi"),                           # 线性命中 ebx:=行柄
    0x6F6CB90B: ("jmp", "0x6f6cb893"),                         # 汇流→哈希登记尾
})
check("D3b.pins", not bad3, "关键站钉值全符（35 站）" if not bad3 else "漂移站 " + hl(bad3))
callsc = [o for _, _, m, o in seqc if m == "call"]
check("D3c.calls", len(callsc) == 12 and callsc[0] == "0x6f1205d4" and callsc[1] == "0x6f6deaa0"
      and callsc[3] == "0x6f6dd650" and callsc[4] == "0x6f6cabe0" and callsc[7] == "0x6f120694"
      and callsc[8] == "0x6f6d5040" and callsc[9] == "0x6f1205ce" and callsc[10] == "0x6f120688",
      "call 站表 12＝{0x6f1205d4, 0x6f6deaa0 A2 查重, 0x6f771125 cookie×2, 0x6f6dd650 表数, "
      "0x6f6cabe0 行柄, 0x6f6ca970 值①, 0x6f6ca8d0 值②, 0x6f120694 Storm!590, 0x6f6d5040 桶插入, "
      "0x6f1205ce Storm!403, 0x6f120688 Storm!507}＝语义＝sprintf \"%08X_%d\"(p1,p2)→[this+0x224] "
      "A2 查重→命中返节点[+0x18]／miss→基础带线性扫描（表数×行柄×值①==p1∧值②==p2）→ Storm!590 "
      "哈希→桶插入(hash,0,0)→[节点]=哈希→旧键 Storm!403(tag 0x6f9518fc/0xad7) 释放→Storm!507(/"
      "0xad8) 复制新键→[节点+0x18]=行柄/0→返行柄/0＝**名域 get-or-insert＋双值行查找备忘录全形**"
      "（R192「容器按名登记」惯用尾同构·查重侧走 strcmp 变体 A2·键串复制侧走 Storm!507＝R198 既档 "
      "join 全对合）")
# 死码候选三通道
e8c, e9c, dwc = census(C)
check("D3d.caller_zero", not e8c and not e9c and not dwc,
      "**E8 0＋E9 0＋全节 dword 0＝FUN_6f6cb7e0 三通道零引用＝死码候选（带界：全映射节三通道·"
      "实例级负结论带界登记·族活面与 A2/A3 查重变体在册并行）**＝storm590-hostsweep 既档 host 身份"
      "仅站级（0x6f6cb89a AGREE 行·E-0229 sweep join 本刀 extent 复钉 [0x6f6cb7e0,0x6f6cb90d) "
      "含站核验成立）·运行期判别归他机纪律（沿留）")

# ---------- D4 站语境复验＋extent 结构补钉＋格式串 ----------
emit("")
emit("[D4] 站语境复验＋extent 结构补钉＋格式串（既档 join 零重证·机器复钉）")
bad4 = pins(0x6F6CAA79, 0x6F6CAACD, {
    0x6F6CAA83: ("push", "0x6fa52bb0"),
    0x6F6CAA8E: ("push", "0x104"),
    0x6F6CAA94: ("call", "0x6f1205d4"),
    0x6F6CAAA2: ("lea", "ecx, [edi + 0x1a4]"),
    0x6F6CAAA9: ("call", "0x6f6deb20"),
    0x6F6CAAAE: ("test", "eax, eax"),
    0x6F6CAAB2: ("mov", "esi, dword ptr [eax + 0x18]"),
}) + pins(0x6F6CAB3A, 0x6F6CAB92, {
    0x6F6CAB3A: ("cmp", "dword ptr [edi + 0x1a0], 0"),
    0x6F6CAB44: ("push", "0x6fa52bb8"),
    0x6F6CAB6A: ("call", "0x6f6deb20"),
    0x6F6CAB73: ("mov", "esi, dword ptr [eax + 0x18]"),
})
check("D4a.station_ctx", not bad4,
      "R198 D3d 两站语境 pins 全符（机器复钉·查重→[节点+0x18] 载荷消费链）"
      if not bad4 else "漂移站 " + hl(bad4))
# FUN_6f6d0ca0 extent 结构补钉（29B 主段＋无缝命中尾 18B）
seqd0 = decode_win(0x6F6D0CA0, 0x6F6D0CBD)
tail0 = decode_win(0x6F6D0CBD, 0x6F6D0CCF)
miss_ret = rb(0x6F6D0CBA, 3)
pad_d0 = rb(0x6F6D0CCF, 1)
nxt_d0 = rb(0x6F6D0CD0, 3)
jne_t = dict((a, op) for a, h, m, op in seqd0).get(0x6F6D0CB1)
check("D4b.d0ca0_extent", len(seqd0) == 12 and len(tail0) == 6
      and miss_ret == b"\xc2\x04\x00" and jne_t == "0x6f6d0cbd" and pad_d0 == b"\xcc"
      and nxt_d0 == b"\x55\x8b\xec" and tail0[0][3] == "ecx, eax, 0x144",
      "FUN_6f6d0ca0 extent 结构补钉＝主段 [0x6f6d0ca0,0x6f6d0cbd) 29B/12（FUN_6f6cc7c0 表查 "
      "e0211 既档 join·miss→mov eax,0x6f950d90 空串带读复钉）＋**无缝命中尾 [0x6f6d0cbd,"
      "0x6f6d0ccf) 18B/6（jne 0x6f6d0cbd 跨零垫直落＝无缝打包形·imul 0x144→[esi+8]→"
      "[ecx+eax+0x10]→ret 4＝e0211「命中→[基+槽*0x144+0x10]」读法机器坐实）**＝合计 47B/18·"
      "双出口 ret 4（miss 0x6f6d0cba／命中尾 0x6f6d0ccc）·尾单 int3 0x6f6d0ccf→后邻 "
      "FUN_6f6d0cd0（真宿主·D1e）＝extent 结构注记（历史节不回改）")
# FUN_6f6d0cd0（真宿主新体）extent＋站语境
seqd1 = decode_win(0x6F6D0CD0, 0x6F6D0D2D)
bad5 = pins(0x6F6D0CD0, 0x6F6D0D2D, {
    0x6F6D0CD5: ("mov", "ebx, dword ptr [ebp + 0x14]"),
    0x6F6D0CE4: ("mov", "byte ptr [ebx], 0"),                  # 出参清零
    0x6F6D0CE7: ("call", "0x6f6caa50"),                        # 本刀站⑦
    0x6F6D0CF4: ("call", "0x6f17c1a0"),                        # 条目读值（band2-nines join）
    0x6F6D0D19: ("call", "0x6f6c85e0"),                        # 临时句柄释放（e0300 C join）
    0x6F6D0D23: ("setne", "al"),
    0x6F6D0D2A: ("ret", "0x14"),
})
check("D4c.new_host", len(seqd1) == 37 and not bad5,
      "FUN_6f6d0cd0 93B/37·单出口 ret 0x14·站语境＝caa50(ctx,p1,p2) 定位→FUN_6f17c1a0(条目,"
      "[ebp+0xc]) 读值→非零走 0x6f120634/0x6f7002c0 写带→FUN_6f6c85e0 释放→setne 返命中＝"
      "**变体字段读出包装形（新体零在档·own-body 沿留按需）**"
      if len(seqd1) == 37 and not bad5 else f"{len(seqd1)} 条/漂移站 {hl(bad5)}")
# 格式串三读＋tag 串
s0 = read_cstr(0x6FA52BB0)
s1 = read_cstr(0x6FA52BB8)
s2 = read_cstr(0x6FA533BC)
tag = read_cstr(0x6F9518FC)
emit(f"  D4.fmt 0x6fa52bb0={s0!r}  0x6fa52bb8={s1!r}  0x6fa533bc={s2!r}")
emit(f"  D4.tag  0x6f9518fc={tag!r}")
check("D4d.fmt_tag", s0 == b"%s_%d" and s1 == b"INDEX_%04d" and s2 == b"%08X_%d"
      and tag is not None and tag.startswith(b"D:\\Build"),
      "格式串三读＝\"%s_%d\"（R190 既档同读）/\"INDEX_%04d\"（R198 新读复钉）/"
      "**\"%08X_%d\"（本刀新读·cb7e0 名域·p1 八位大写十六进制＋p2 十进制）**＝同带三串邻接 "
      "0x6fa52bb0/bb8（两变体名域同用）而 0x6fa533bc 独立带（邻 \"Units\\*MetaData\" 环境串）"
      f"·tag 串 0x6f9518fc={tag!r}（e0281 事实㊺ stpl.h 路径 join 复钉）")
# 邻域串
nb = read_cstr(0x6FA533A0)
emit(f"  D4.nb   0x6fa533a0={nb!r} 0x6fa533c5..={read_cstr(0x6FA533C5)!r}")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R198「新增按需」②④＝本刀闭合：②宿主 own-body（FUN_6f6caa50 203B/69 变体拼名行定位"
      "get-or-create＋FUN_6f6cab20 181B/61 INDEX_ 行定位 get-or-create·同容器 [this+0x1a4]·miss "
      "路两段形（cda40+17bd00）vs 直接构造形（17bc80 序号+1）异构定谳）＋④A2 宿主 FUN_6f6cb7e0 "
      "301B/100（\"%08X_%d\" 名域 [this+0x224] get-or-insert＋双值线性扫描备忘录·Storm!403/507 "
      "键串替换尾·三通道零引用死码候选）＝**R198 沿留②④就此闭合**（①A 族界外三件归 SDB2 续棒窗·"
      "③分配族活例宿主归属仍沿留）")
emit("  勘正/补钉三笔＝①站 0x6f6d0ce7 真宿主＝FUN_6f6d0cd0 93B（cc 回扫假宿主 FUN_6f6d0ca0 "
      "界外·线性可达法定谳·171-173 号教训族实测）②FUN_6f6d0ca0 extent 结构补钉＝29B 主段＋无缝"
      "命中尾 18B（jne 跨零垫直落·e0211 读法机器坐实·历史节不回改）③caa50 caller 七站宿主全归属"
      "（新宿主 FUN_6f6cf0b0 50B/FUN_6f6d16c0 86B/FUN_6f6d1c20 50B/FUN_6f6d0cd0 93B 四件零在档"
      "新登记＋既档三件 extent 复钉）＝\"%08X_%d\" 第三格式串新读（0x6fa533bc）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R198 增补六十四（A2/A3 查重 own-body·0x6f6deb20 站语境 pins·0x6f6dcc90 登记·"
     "桶插入族 0x6f6d5040·cb7e0/cab20/caa50 extent 三读）＋R190 增补（caa50 变体拼名行定位链·"
     "0x6fa52bb0=\"%s_%d\"）＋band2-nines（CCliffDB 域四串槽·FUN_6f6c8430 组合路径）＋e0300 C"
     "（FUN_6f6ce8c0 50B/21条 extent 同读·FUN_6f6c85e0 释放）＋e0229（FUN_6f6c8d00 4CC→串/"
     "FUN_6f6cda40 行槽/FUN_6f17bd00 GetOrCreate/FUN_6f17bc80 HDBENTRY 构造）＋e0340/e0281"
     "（FUN_6f6dd650 表数/FUN_6f6cabe0 行柄 77B）＋e0053⑧（0x6f1205ce=Storm!403/"
     "0x6f120688=Storm!507）＋R192（403 行 0xad7/507 行 0xad8 精化）＋e0281 事实㊺（0x6f9518fc "
     "stpl.h tag）＋storm590-hostsweep（0x6f6cb89a AGREE 行）＋e0211（FUN_6f6d0ca0 表查/"
     "FUN_6f6cc7c0/DAT_6f950d90）＝零重证")
emit("  沿留移交（第 200 轮起·按需域窗）＝①R198「新增按需」①A 族界外三件 own-body（0x6f6deba0/"
     "0x6f6dec00/0x6f6dec60/0x6f6ded70·SDB2 续棒窗在飞不自取）③分配族活例宿主归属（0x6f6e8487/"
     "0x6f6e8639/0x6f6d8119·域窗承原样）②本刀新增按需＝FUN_6f6cf0b0/FUN_6f6d16c0/FUN_6f6d1c20/"
     "FUN_6f6d0cd0 四新宿主 own-body＋FUN_6f6ca970 56B/FUN_6f6ca8d0 68B 两值 getter own-body"
     "（cb7e0 扫描环 callee·零在档）＝cb7e0 死码候选运行期判别归运行期他机＝**R198 沿留②④就此"
     "闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 "
     "R199 节「R198 沿留②④就此闭合」句核落库＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  "
     f"FAIL {sum(1 for _, ok in CHECKS if not ok)}")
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
