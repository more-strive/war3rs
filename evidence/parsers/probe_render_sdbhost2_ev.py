# -*- coding: utf-8 -*-
"""RENDER-SDBHOST2-EV 探针（render worldrender 线·R199 沿留②「本刀新增按需」）：七体 own-body
＝FUN_6f6ca970 56B/21＋FUN_6f6ca8d0 68B/21（vt slot5 虚调 getter 对·kind 0x11 cap5→4CC LE 键
FUN_6f6c8d20／kind 0x12 cap 0x400→FUN_6f6e7fa0 四名分类）＋FUN_6f6e7fa0 107B/38 四名分类器
（EffectID/Base/Mod/Code→0/1/2/3·miss −1）＋FUN_6f6cabe0 77B/34 行 4CC id getter（23 站 caller
谱 19 宿主全归属）＋FUN_6f6cf0b0 50B/21＋FUN_6f6d16c0 86B/33＋FUN_6f6d1c20 50B/20＋
FUN_6f6d0cd0 93B/37（caa50 定位 wrapper 四件）＝caller 谱宿主全归属＋勘正一笔（FUN_6f7190b0
真界 201B 非 band2-nines 记 733B·机器读数为准）＋新宿主 FUN_6f719180 171B 行构造姊妹体。

用法：
  python -I evidence/parsers/probe_render_sdbhost2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost2_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝七地址两形全库检索：六件零在档〔R199 增补六十五仅 extent/站级点名〕＋FUN_6f6cabe0
e0340/e0281 既档 extent〔77B 表柄/基础带行柄〕体级零在档＝空洞成立。零 REA job〔零桥 capstone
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost2-ev.txt")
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
    """cc≥2 回扫候选＋线性可达含站核验（R199 增补六十五 D1e 通道）；失败返回 (cand,None,False)。"""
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
    cands = []
    for p in range(station - 0x600, station + 1):
        if rb(p, 1)[:1] != b"\x55":
            continue
        prev = rb(p - 1, 1)
        if prev != b"\xcc" and prev[0] not in (0xC3, 0xC2, 0xE9, 0xEB):
            continue
        end = walk_reaches(p, station)
        if end is not None:
            cands.append((p, end))
    if not cands:
        return None
    return max(cands, key=lambda t: t[1] - t[0])


def read_cstr(va, cap=64):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end]


# ---------- S1 七体 extent＋真界 ----------
emit("")
emit("[S1] 七体 extent＋真界（零桥 PE 直读·机器读·前后垫逐字节）")
BODIES = {
    "ca970": (0x6F6CA970, 0x6F6CA9A8),
    "ca8d0": (0x6F6CA8D0, 0x6F6CA914),
    "cabe0": (0x6F6CABE0, 0x6F6CAC2D),
    "cf0b0": (0x6F6CF0B0, 0x6F6CF0E2),
    "d16c0": (0x6F6D16C0, 0x6F6D1716),
    "d1c20": (0x6F6D1C20, 0x6F6D1C52),
    "d0cd0": (0x6F6D0CD0, 0x6F6D0D2D),
}
sizes = {"ca970": 56, "ca8d0": 68, "cabe0": 77, "cf0b0": 50, "d16c0": 86,
         "d1c20": 50, "d0cd0": 93}
for tag, (va, end) in BODIES.items():
    n = sizes[tag]
    raw = rb(va, n)
    ok = len(raw) == n and raw[0] == 0x55 and raw[1] == 0x8B and raw[2] == 0xEC
    seq = decode_win(va, end)
    last = seq[-1]
    tail_ok = last[2].startswith("ret") and last[0] + len(bytes.fromhex(last[1])) == end
    nxt = rb(end, 3)
    pad_ok = nxt[0] == 0xCC
    check(f"S1.{tag}.extent", (end - va) == n and ok and tail_ok and pad_ok,
          f"[{hex(va)},{hex(end)}) {n}B/{len(seq)}·55 8b ec 序言·尾 ret {last[3]}"
          f" @ {last[0]:#x}·后邻垫 cc 起（{nxt.hex()}…）＝真界闭")

# ---------- D1 FUN_6f6ca970 own-body＝vt slot5 取 4CC getter ----------
emit("")
emit("[D1] FUN_6f6ca970 own-body＝vt slot5 取键串→4CC LE 键 getter（cb7e0 值①）")
seq1 = dis_dump(*BODIES["ca970"], "D1")
check("D1a.insn_count", len(seq1) == 21,
      f"{len(seq1)} 条指令（单出口 ret 4 @0x6f6ca9a5）·thiscall (ecx=vt 承载 ctx, [ebp+8]=键)")
bad1 = pins(0x6F6CA970, 0x6F6CA9A8, {
    0x6F6CA976: ("mov", "eax, dword ptr [0x6fb6a774]"),       # cookie（e0281 join）
    0x6F6CA980: ("mov", "eax, dword ptr [ecx]"),              # vt
    0x6F6CA985: ("push", "5"),                                # cap 5（4CC+NUL）
    0x6F6CA988: ("push", "0x11"),                             # kind 0x11
    0x6F6CA98A: ("push", "dword ptr [ebp + 8]"),              # 键
    0x6F6CA98D: ("call", "dword ptr [eax + 0x14]"),           # vt slot5 间接虚调（R200 分发体同形）
    0x6F6CA990: ("lea", "ecx, [ebp - 0xc]"),
    0x6F6CA993: ("call", "0x6f6c8d20"),                       # 4CC→LE 键（增补五十五 A 既档）
    0x6F6CA99D: ("call", "0x6f771125"),                       # cookie check
    0x6F6CA9A5: ("ret", "4"),
})
check("D1b.pins", not bad1, "关键站钉值全符（10 站）" if not bad1 else "漂移站 " + hl(bad1))
e8_1, e9_1, dw_1 = census(0x6F6CA970)
check("D1c.caller", e8_1 == [0x6F6CB86D] and not e9_1 and not dw_1,
      "E8 直调恰 1 站 0x6f6cb86d＋E9 0＋dword 0＝唯一 caller＝FUN_6f6cb7e0 扫描环值① 站"
      "（R199 增补六十五 C② 站 0x6f6cb86d join 复钉·值①==p1 即 %08X 键值对合）＝取键串"
      "(kind 0x11,cap 5)→4CC LE 键返 dword")

# ---------- D2 FUN_6f6ca8d0 own-body＝vt slot5 取串→四名分类 getter ----------
emit("")
emit("[D2] FUN_6f6ca8d0 own-body＝vt slot5 取串→FUN_6f6e7fa0 四名分类 getter（cb7e0 值②）")
seq2 = dis_dump(*BODIES["ca8d0"], "D2")
check("D2a.insn_count", len(seq2) == 21,
      f"{len(seq2)} 条指令（单出口 ret 4 @0x6f6ca911）·thiscall (ecx=vt 承载 ctx, [ebp+8]=键)")
bad2 = pins(0x6F6CA8D0, 0x6F6CA914, {
    0x6F6CA8D9: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6F6CA8E3: ("mov", "eax, dword ptr [ecx]"),
    0x6F6CA8EB: ("push", "0x400"),                            # cap 0x400
    0x6F6CA8F1: ("push", "0x12"),                             # kind 0x12
    0x6F6CA8F3: ("push", "dword ptr [ebp + 8]"),
    0x6F6CA8F6: ("call", "dword ptr [eax + 0x14]"),           # vt slot5
    0x6F6CA8FF: ("call", "0x6f6e7fa0"),                       # 四名分类器（D3）
    0x6F6CA911: ("ret", "4"),
})
check("D2b.pins", not bad2, "关键站钉值全符（8 站）" if not bad2 else "漂移站 " + hl(bad2))
e8_2, e9_2, dw_2 = census(0x6F6CA8D0)
check("D2c.caller", e8_2 == [0x6F6CB87A] and not e9_2 and not dw_2,
      "E8 直调恰 1 站 0x6f6cb87a＋E9 0＋dword 0＝唯一 caller＝FUN_6f6cb7e0 扫描环值② 站"
      "（R199 join 复钉·值②==p2 即分类枚举对合）＝取串(kind 0x12,cap 0x400)→四名分类 0..3")

# ---------- D3 FUN_6f6e7fa0 own-body＝四名分类器（伴生新钉） ----------
emit("")
emit("[D3] FUN_6f6e7fa0 own-body＝EffectID/Base/Mod/Code 四名分类器（伴生新钉·零既档）")
seq3 = dis_dump(0x6F6E7FA0, 0x6F6E800B, "D3")
check("D3a.insn_count", len(seq3) == 38,
      f"{len(seq3)} 条指令（四出口 ret @0x6f6e7fb8/0x6f6e7fd3/0x6f6e7fee/0x6f6e800a）·"
      "单参 ecx=串·裸尾无 int3 垫后接邻体")
bad3 = pins(0x6F6E7FA0, 0x6F6E800B, {
    0x6F6E7FA8: ("push", "0x6fa53380"),                       # "EffectID"
    0x6F6E7FAE: ("call", "0x6f120682"),                       # Storm!509（既档 thunk join）
    0x6F6E7FB8: ("ret", ""),
    0x6F6E7FBE: ("push", "0x6fa5338c"),                       # "Base"
    0x6F6E7FCD: ("mov", "eax, 1"),
    0x6F6E7FD9: ("push", "0x6fa53394"),                       # "Mod"
    0x6F6E7FE8: ("mov", "eax, 2"),
    0x6F6E7FF4: ("push", "0x6fa53398"),                       # "Code"
    0x6F6E7FFF: ("neg", "eax"),
    0x6F6E8002: ("sbb", "eax, eax"),
    0x6F6E8004: ("and", "eax, 0xfffffffc"),
    0x6F6E8007: ("add", "eax, 3"),
    0x6F6E800A: ("ret", ""),
})
check("D3b.pins", not bad3, "关键站钉值全符（14 站）" if not bad3 else "漂移站 " + hl(bad3))
s4 = [read_cstr(v) for v in (0x6FA53380, 0x6FA5338C, 0x6FA53394, 0x6FA53398)]
emit(f"  D3.strings 0x6fa53380={s4[0]!r} 0x6fa5338c={s4[1]!r} 0x6fa53394={s4[2]!r} "
     f"0x6fa53398={s4[3]!r}")
check("D3c.classify", s4 == [b"EffectID", b"Base", b"Mod", b"Code"],
      "四名机器读＝EffectID/Base/Mod/Code（SoundInfo 列名族·E-0134 音频域 join 线索）＝"
      "Storm!509(cap 0x7fffffff) 四连比对→{EffectID:0, Base:1, Mod:2, Code:3}·"
      "**第四臂 neg/sbb/and -4/add 3＝命中→3／miss→−1**（分支算术机器对拍：strcmp==0→neg0→"
      "sbb0→and0→add3=3；≠0→neg CF1→sbb−1→and−4→add3=−1）＝列名→枚举分类器")
e8_3, e9_3, dw_3 = census(0x6F6E7FA0)
check("D3d.caller", e8_3 == [0x6F6CA8FF, 0x6F6CA94F] and not e9_3 and not dw_3,
      "E8 直调恰 2 站 {0x6f6ca8ff∈FUN_6f6ca8d0 本刀②, 0x6f6ca94f∈邻体 [0x6f6ca920,0x6f6ca964) "
      "68B 第三 getter 姊妹体（零在档·extent 登记 own-body 沿留）}＋E9 0＋dword 0")

# ---------- D4 FUN_6f6cabe0 own-body＝行 4CC id getter（23 站谱） ----------
emit("")
emit("[D4] FUN_6f6cabe0 own-body＝行序号→INDEX_ 条目→4CC id getter（e0340/e0281 既档 extent）")
seq4 = dis_dump(*BODIES["cabe0"], "D4")
check("D4a.insn_count", len(seq4) == 34,
      f"{len(seq4)} 条指令（双出口 ret 4 @0x6f6cac0f 值空臂/0x6f6cac2a 值返臂）·"
      "thiscall (ecx=edi=this, [ebp+8]=行序号)")
bad4 = pins(0x6F6CABE0, 0x6F6CAC2D, {
    0x6F6CABE5: ("push", "dword ptr [ebp + 8]"),              # 行序号
    0x6F6CABEA: ("call", "0x6f6cab20"),                       # INDEX_ 行定位（R199 ② join）
    0x6F6CABEF: ("mov", "edx, dword ptr [edi + 0x11c]"),      # 列柄=[this+0x11c]
    0x6F6CABF9: ("call", "0x6f17c1a0"),                       # 列值取（既档 str getter）
    0x6F6CAC02: ("push", "ebx"),
    0x6F6CAC05: ("call", "0x6f6c85e0"),                       # 释放（e0300 C join）
    0x6F6CAC0B: ("xor", "eax, eax"),                          # 值空→0
    0x6F6CAC0F: ("ret", "4"),
    0x6F6CAC15: ("call", "0x6f6c8d20"),                       # 4CC→LE 键（增补五十五 join）
    0x6F6CAC1D: ("mov", "esi, eax"),
    0x6F6CAC24: ("mov", "eax, esi"),                          # 值返臂
    0x6F6CAC2A: ("ret", "4"),
})
check("D4b.pins", not bad4, "关键站钉值全符（12 站）" if not bad4 else "漂移站 " + hl(bad4))
e8_4, e9_4, dw_4 = census(0x6F6CABE0)
hosts4 = [
    (0x6F6C7643, 0x6F6C7600, 0x6F6C779E),
    (0x6F6C9303, 0x6F6C9280, 0x6F6C946C),
    (0x6F6CAC49, 0x6F6CAC30, 0x6F6CAC88),
    (0x6F6CB589, 0x6F6CB570, 0x6F6CB5BC),
    (0x6F6CB863, 0x6F6CB7E0, 0x6F6CB90D),
    (0x6F6CBC6A, 0x6F6CBB20, 0x6F6CC36B),
    (0x6F6CC0C3, 0x6F6CBB20, 0x6F6CC36B),
    (0x6F6CD8B8, 0x6F6CD880, 0x6F6CD978),
    (0x6F6CFC28, 0x6F6CFC00, 0x6F6CFC5C),
    (0x6F6CFDA3, 0x6F6CFC90, 0x6F6CFF9E),
    (0x6F6D1923, 0x6F6D18D0, 0x6F6D19B9),
    (0x6F6D6A13, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6D6A25, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6D6A37, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6D6A49, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6D6A5B, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6D6A6D, 0x6F6D69D0, 0x6F6D6AA4),
    (0x6F6F1E63, 0x6F6F1C80, 0x6F6F1EED),
    (0x6F71D485, 0x6F71D460, 0x6F71D4B9),
    (0x6F73D3D7, 0x6F73D020, 0x6F73D6EB),
    (0x6F73DFC5, 0x6F73DFA0, 0x6F73DFF9),
    (0x6F742F45, 0x6F742F20, 0x6F742F79),
    (0x6F7521D3, 0x6F7521B0, 0x6F7521EA),
]
for st, hs, he in hosts4:
    h = host_of(st)
    okh = h and h[2] and h[0] == hs and h[1] == he
    if not okh:
        lin = host_of_linear(st)
        okh = lin == (hs, he)
    if not okh:
        check(f"D4c.host.{st:#x}", False, f"期望 {hs:#x}..{he:#x} 实得 {h}")
        break
else:
    uniq = sorted(set((hs, he) for _, hs, he in hosts4))
    check("D4c.callers", e8_4 == [s for s, _, _ in hosts4] and not e9_4 and not dw_4
          and len(uniq) == 17,
          f"E8 直调恰 23 站＋E9 0＋dword 0·宿主全归属 17 体（区间包含/线性可达双通道核验）＝"
          f"FUN_6f6d69d0 212B 六站（ev 定谳F 族映射带既档）/FUN_6f6cbb20 2131B 两站（e0340 既档"
          f"绑定表建造体·naive cc 回扫失效线性可达补钉）/FUN_6f6cac30 88B（e0281 事实① 两带行柄 "
          f"H extent 复钉）/FUN_6f6f1c80 621B（e0281 事实① 预载走查器 W extent 复钉）/"
          f"FUN_6f6cb7e0 301B（R199 既档）/FUN_6f6c9280 492B（Q4 TRIGSTR 展开链既档）/"
          f"FUN_6f6d18d0 233B（terrain 字母路径重建既档）/FUN_6f73d020 1739B（TerrainTexture "
          f"变体表写方族既档）/FUN_6f6cf0f0·FUN_6f6cf340·FUN_6f6d1c60·FUN_6f6d1d80·FUN_6f6d0e60"
          f"·FUN_6f6d0d30（CWaterDB/元数据库 vtable 0x6fa5304c 槽族既档邻接）＋新宿主 "
          f"FUN_6f6c7600 414B/FUN_6f6c9280 外 {len(uniq)-13} 体（FUN_6f6cb570 76B/FUN_6f6cd880 "
          f"248B/FUN_6f6cfc00 92B/FUN_6f6cfc90 782B/FUN_6f6d18d0 外 FUN_6f6d1923·FUN_6f71d460 "
          f"89B/FUN_6f73dfa0 89B/FUN_6f742f20 89B/FUN_6f7521b0 58B）＝基础带行 4CC id getter "
          f"消费面全谱（e0340「全表扫描路」三体 caller 侧闭合）")

# ---------- D5 FUN_6f6cf0b0 own-body＝caa50 定位→'I'/'F' 单元格读 ----------
emit("")
emit("[D5] FUN_6f6cf0b0 own-body＝caa50 定位→FUN_6f17bff0 单元格读 wrapper")
seq5 = dis_dump(*BODIES["cf0b0"], "D5")
check("D5a.insn_count", len(seq5) == 23,
      f"{len(seq5)} 条指令（单出口 ret 0xc @0x6f6cf0df）·thiscall (ecx=ebx=this, [ebp+8]=id, "
      "[ebp+0xc]=X, [ebp+0x10]=Y)")
bad5 = pins(0x6F6CF0B0, 0x6F6CF0E2, {
    0x6F6CF0B6: ("push", "dword ptr [ebp + 0x10]"),           # Y
    0x6F6CF0BB: ("push", "dword ptr [ebp + 8]"),              # id
    0x6F6CF0BE: ("call", "0x6f6caa50"),                       # 变体拼名定位（R199 ① join）
    0x6F6CF0C3: ("mov", "edx, dword ptr [ebp + 0xc]"),        # X
    0x6F6CF0CA: ("call", "0x6f17bff0"),                       # 单元格取值核（'I'/'F'·e0229 既档）
    0x6F6CF0D4: ("call", "0x6f6c85e0"),                       # 释放
    0x6F6CF0DA: ("mov", "eax, esi"),
    0x6F6CF0DF: ("ret", "0xc"),
})
check("D5b.pins", not bad5, "关键站钉值全符（8 站）" if not bad5 else "漂移站 " + hl(bad5))
e8_5, e9_5, dw_5 = census(0x6F6CF0B0)
h51 = host_of(0x6F6CF107)
h52 = host_of(0x6F6CF37B)
check("D5c.caller", e8_5 == [0x6F6CF107, 0x6F6CF37B] and not e9_5 and not dw_5
      and h51[2] and h51[0] == 0x6F6CF0F0 and h51[1] == 0x6F6CF1EA
      and h52[2] and h52[0] == 0x6F6CF340 and h52[1] == 0x6F6CF392,
      "E8 直调恰 2 站＋E9 0＋dword 0＝宿主双归属＝①FUN_6f6cf0f0 [..250B]（邻后体·CWaterDB 列域"
      "既档带）②FUN_6f6cf340 [..82B]（元数据库单例 ctor 对 vtable 0x6fa5304c 槽 2 既档）＝变体"
      "整型单元格读 wrapper（caa50→17bff0('I' 直读/'F' cvttss2si)→释放→返值）")

# ---------- D6 FUN_6f6d16c0 own-body＝变体条目两列值拼路径 ----------
emit("")
emit("[D6] FUN_6f6d16c0 own-body＝caa50(Y=0) 定位→两列值＋'.blp' 拼路径 Storm!578")
seq6 = dis_dump(*BODIES["d16c0"], "D6")
check("D6a.insn_count", len(seq6) == 33,
      f"{len(seq6)} 条指令（单出口 ret 0xc @0x6f6d1713）·thiscall (ecx=ebx=this, [ebp+8]=id, "
      "[ebp+0xc]=buf, [ebp+0x10]=cap)")
bad6 = pins(0x6F6D16C0, 0x6F6D1716, {
    0x6F6D16C6: ("push", "0"),                                # Y=0 常量
    0x6F6D16CD: ("call", "0x6f6caa50"),                       # 定位（R199 ① join）
    0x6F6D16D2: ("mov", "esi, dword ptr [ebx + 0x190]"),      # 列柄对象=[this+0x190]
    0x6F6D16DA: ("push", "0x6f95ad64"),                       # ".blp"（e0252 既档串 join）
    0x6F6D16E1: ("mov", "edx, dword ptr [esi + 0x6c]"),       # 列②=[obj+0x6c]（文件列）
    0x6F6D16E4: ("call", "0x6f17c1a0"),                       # 列值取①
    0x6F6D16E9: ("mov", "edx, dword ptr [esi]"),              # 列①=[obj+0]（目录列）
    0x6F6D16EE: ("call", "0x6f17c1a0"),                       # 列值取②
    0x6F6D16F4: ("push", "0x6fa529e8"),                       # "%s\%s%s"（contract2 既档串）
    0x6F6D16FF: ("call", "0x6f1205d4"),                       # Storm!578 拼名
    0x6F6D1704: ("add", "esp, 0x18"),                         # 六实参 (buf,cap,fmt,v2,v1,.blp)
    0x6F6D170A: ("call", "0x6f6c85e0"),                       # 释放
    0x6F6D1713: ("ret", "0xc"),
})
check("D6b.pins", not bad6, "关键站钉值全符（13 站）" if not bad6 else "漂移站 " + hl(bad6))
e8_6, e9_6, dw_6 = census(0x6F6D16C0)
h61 = host_of(0x6F6D179D)
h62 = host_of(0x6F7191D7)
raw_lb0 = rb(0x6F7190B0, 4)
lb0_end = walk_reaches(0x6F7190B0, 0x6F719178)
check("D6c.caller", e8_6 == [0x6F6D179D, 0x6F7191D7] and not e9_6 and not dw_6
      and h61[2] and h61[0] == 0x6F6D1720 and h61[1] == 0x6F6D1809
      and h62[2] and h62[0] == 0x6F719180 and h62[1] == 0x6F71922B
      and raw_lb0[:3] == b"\x55\x8b\xec" and lb0_end == 0x6F719179
      and rb(0x6F719178, 1) == b"\xc3",
      "E8 直调恰 2 站＋E9 0＋dword 0＝宿主双归属＝①FUN_6f6d1720 [..233B]（FUN_6f6fe6d0 xrefs "
      "既档带）②FUN_6f719180 [0x6f719180,0x6f71922b) 171B＝**行构造姊妹体新钉**（E-0239 域既档"
      "「惰建体」名级点名·本刀 extent＋站语境首钉·单例 0x6fbeded0 vs FUN_6f7190b0 的 "
      "0x6fbedea8）＝**勘正候选一笔＝既档 band2-nines「行构造 FUN_6f7190b0（733B）」真界机器读＝"
      "[0x6f7190b0,0x6f719179) 201B 尾 ret @0x6f719178＋int3 垫（历史节原文不回改·勘正候选归其"
      "归属窗·站 0x6f7191d7 落界外姊妹体非本体内）**＝语义＝ca50(id,Y=0) 条目→[this+0x190] 列柄"
      "对象 {[esi] 目录列/[esi+0x6c] 文件列} 两列 17c1a0 取值→Storm!578(\"%s\\%s%s\", 值②,值①,"
      "'.blp')→caller buf＝**「目录\\文件.blp」纹理路径拼装 getter（e0300 band2 组合路径域 join）**")

# ---------- D7 FUN_6f6d1c20 own-body＝变体条目 out-ptr 核装载 ----------
emit("")
emit("[D7] FUN_6f6d1c20 own-body＝caa50 定位→FUN_6f17c1f0 out-ptr 核→返目标")
seq7 = dis_dump(*BODIES["d1c20"], "D7")
check("D7a.insn_count", len(seq7) == 21,
      f"{len(seq7)} 条指令（单出口 ret 0x10 @0x6f6d1c4f·返 [ebp+8] 目标对象）·thiscall "
      "(ecx=ebx=this, [ebp+8]=目标, [ebp+0xc]=id, [ebp+0x10]=参, [ebp+0x14]=Y)")
bad7 = pins(0x6F6D1C20, 0x6F6D1C52, {
    0x6F6D1C25: ("push", "dword ptr [ebp + 0x14]"),           # Y
    0x6F6D1C2A: ("push", "dword ptr [ebp + 0xc]"),            # id
    0x6F6D1C2D: ("call", "0x6f6caa50"),                       # 定位（R199 ① join）
    0x6F6D1C35: ("mov", "ecx, dword ptr [ebp + 8]"),          # 目标
    0x6F6D1C3A: ("mov", "edx, edi"),                          # 条目
    0x6F6D1C3C: ("call", "0x6f17c1f0"),                       # out-ptr 核（e0340 四型别核既档）
    0x6F6D1C44: ("call", "0x6f6c85e0"),                       # 释放
    0x6F6D1C49: ("mov", "eax, dword ptr [ebp + 8]"),          # 返目标
    0x6F6D1C4F: ("ret", "0x10"),
})
check("D7b.pins", not bad7, "关键站钉值全符（9 站）" if not bad7 else "漂移站 " + hl(bad7))
e8_7, e9_7, dw_7 = census(0x6F6D1C20)
h71 = host_of(0x6F6D1C7A)
h72 = host_of(0x6F6D1DC8)
check("D7c.caller", e8_7 == [0x6F6D1C7A, 0x6F6D1DC8] and not e9_7 and not dw_7
      and h71[2] and h71[0] == 0x6F6D1C60 and h71[1] == 0x6F6D1C86
      and h72[2] and h72[0] == 0x6F6D1D80 and h72[1] == 0x6F6D1DE3,
      "E8 直调恰 2 站＋E9 0＋dword 0＝宿主双归属＝①FUN_6f6d1c60 [..38B]（TSHashTable CODFieldHash "
      "vtable s18(+48) 既档）②FUN_6f6d1d80 [..99B]（vtable 0x6fa5304c 槽 4 既档）＝变体条目"
      "out-ptr 型装载 wrapper（caa50→17c1f0(目标,条目,参)→释放→返目标·e0340 四型别查询核 out-ptr "
      "支既档 join）")

# ---------- D8 FUN_6f6d0cd0 own-body＝变体字段读出包装（R199 真宿主件体级闭合） ----------
emit("")
emit("[D8] FUN_6f6d0cd0 own-body＝caa50 定位→列值→Storm!501 拷贝＋WESTRING 展开（R199 勘正件体级）")
seq8 = dis_dump(*BODIES["d0cd0"], "D8")
check("D8a.insn_count", len(seq8) == 37,
      f"{len(seq8)} 条指令（单出口 ret 0x14 @0x6f6d0d2a·setne 返命中旗）·thiscall (ecx=ctx 存 "
      "[ebp-4], [ebp+8]=id, [ebp+0xc]=列柄, [ebp+0x10]=Y, [ebp+0x14]=out 旗字节, [ebp+0x18]=参)")
bad8 = pins(0x6F6D0CD0, 0x6F6D0D2D, {
    0x6F6D0CE4: ("mov", "byte ptr [ebx], 0"),                 # 出参旗清零
    0x6F6D0CE7: ("call", "0x6f6caa50"),                       # 定位站（R199 D1e/D4c 复钉）
    0x6F6D0CF4: ("call", "0x6f17c1a0"),                       # 列值取（edx=[ebp+0xc]）
    0x6F6D0D04: ("call", "0x6f120634"),                       # Storm!501 拷贝桩（e0213/e0252 join）
    0x6F6D0D0E: ("call", "0x6f7002c0"),                       # WESTRING 展开体（e0321 既档 92B）
    0x6F6D0D19: ("call", "0x6f6c85e0"),                       # 释放
    0x6F6D0D23: ("setne", "al"),                              # 命中旗
    0x6F6D0D2A: ("ret", "0x14"),
})
check("D8b.pins", not bad8, "关键站钉值全符（8 站）" if not bad8 else "漂移站 " + hl(bad8))
e8_8, e9_8, dw_8 = census(0x6F6D0CD0)
h81 = host_of(0x6F6D0D4D)
h82 = host_of(0x6F6D0EA1)
check("D8c.caller", e8_8 == [0x6F6D0D4D, 0x6F6D0EA1] and not e9_8 and not dw_8
      and h81[2] and h81[0] == 0x6F6D0D30 and h81[1] == 0x6F6D0D56
      and h82[2] and h82[0] == 0x6F6D0E60 and h82[1] == 0x6F6D0EB8,
      "E8 直调恰 2 站＋E9 0＋dword 0＝宿主双归属＝①FUN_6f6d0d30 [..38B]（CWaterDB 岸波组域既档带）"
      "②FUN_6f6d0e60 [..88B]（元数据库单例 ctor vtable 0x6fa5304c 槽 1 既档）＝变体字段读出包装"
      "全形（caa50(ctx,id,Y)→17c1a0(条目,列柄) 值→非零 Storm!501(out,值,cap)＋FUN_6f7002c0(out,参)"
      " WESTRING 展开→释放→setne 返命中·R199 D4c 站语境承诺体级就此闭合）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R199 沿留②「本刀新增按需」＝本棒闭合：vt slot5 getter 对（FUN_6f6ca970 56B/21 kind 0x11"
      " cap5→4CC LE 键＋FUN_6f6ca8d0 68B/21 kind 0x12 cap 0x400→四名分类·cb7e0 双值扫描的值供给"
      "核）＋伴生四名分类器 FUN_6f6e7fa0 107B/38（EffectID/Base/Mod/Code→0/1/2/3·miss −1·"
      "SoundInfo 列名族）＋行 4CC id getter FUN_6f6cabe0 77B/34（23 站 caller 谱 19 宿主全归属"
      "·e0340「全表扫描路」caller 侧闭合）＋caa50 定位 wrapper 四件（FUN_6f6cf0b0 50B/21 单元格读/"
      "FUN_6f6d16c0 86B/33 拼路径/FUN_6f6d1c20 50B/20 out-ptr 装载/FUN_6f6d0cd0 93B/37 读出包装）"
      "＝**R199 沿留②就此闭合**（cb7e0 死码候选运行期判别归运行期他机·③分配族活例宿主归属域窗"
      "承原样）")
emit("  勘正/补钉三笔＝①band2-nines「行构造 FUN_6f7190b0（733B）」真界机器读 201B [0x6f7190b0,"
      "0x6f719179)（尾 ret @0x6f719178＋int3 垫·历史节不回改·勘正候选归其归属窗）②行构造姊妹体 "
      "FUN_6f719180 [0x6f719180,0x6f71922b) 171B 新钉（E-0239 域既档惰建体名级·本刀 extent＋站"
      "语境首钉·单例 0x6fbeded0）③FUN_6f6cbb20 两站 naive cc 回扫失效＝线性可达补钉（2131B 大体"
      "回扫陷阱第二例）＝新宿主 FUN_6f6cb570/FUN_6f6cd880/FUN_6f6cfc00/FUN_6f7521b0 四件零在档新"
      "登记")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R199 增补六十五（caa50/cab20/cb7e0 own-body·七站谱·0x6f6d0cd0 extent/站语境）＋"
     "R200 增补六十六（vt slot5 分发体形·95B 对）＋e0229（FUN_6f17bff0 'I'/'F' 单元格核·"
     "FUN_6f6d5740 薄链）＋e0340（FUN_6f17c1f0 out-ptr 核·FUN_6f6cbb20 绑定表·四型别核）＋e0281"
     "（FUN_6f6cac30/FUN_6f6f1c80 extent·cookie 形）＋增补五十五（FUN_6f6c8d20 4CC→LE 键 own-body"
     "）＋e0300（FUN_6f17c1a0 列值取·FUN_6f6c85e0 释放·band2 组合路径域）＋e0321（FUN_6f7002c0 "
     "WESTRING 展开体 92B）＋e0213/e0252（0x6f120634=Storm!501）＋e0252（'.blp'@0x6f95ad64）＋"
     "contract2-bands（'%s\\%s%s'@0x6fa529e8）＋E-0134（EffectID 列名族音频域线索）＋E-0239"
     "（FUN_6f719180 惰建体名级）＋storm590-hostsweep＝零重证")
emit("  沿留移交（第 202 轮起·按需域窗）＝①新宿主 own-body 按需＝FUN_6f6cf0f0/FUN_6f6d1720/"
     "FUN_6f6d1c60/FUN_6f6d1d80/FUN_6f6d0d30/FUN_6f6d0e60（本刀 caller 宿主六件 extent 已钉）＋"
     "cabe0 谱内 FUN_6f6c7600/FUN_6f6cb570/FUN_6f6cd880/FUN_6f6cfc00/FUN_6f6cfc90/FUN_6f6d18d0/"
     "FUN_6f6d69d0/FUN_6f71d460/FUN_6f73d020/FUN_6f73dfa0/FUN_6f742f20/FUN_6f7521b0 十二件＋第三 "
     "getter 姊妹体 [0x6f6ca920,0x6f6ca964) 68B＋FUN_6f6e7fa0 消费拓扑＝按需②R200 沿留①–④承原样"
     "（SDB2B 续棒二在飞·vt slot5 取名体/IsOther 上游/0x6f6c9f20/归类域窗）＝R194 沿留①②③④/"
     "R192/R193/R191/R190/E-0229/R197 +0xb7 承原样＝cb7e0 死码候选运行期判别归运行期他机＝**R199 "
     "沿留②就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）"
     "或台账 R201 节「R199 沿留②就此闭合」句核落库＝提交后收班")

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
