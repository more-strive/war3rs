# -*- coding: utf-8 -*-
"""RENDER-SDB3-EV 探针（render worldrender 线·R202 沿留新增按需①②③④）：0x6f6d5220 名查
余两站宿主 own-body（FUN_6f6d0b00 74B＝e0281 族 0 域 0x2f 处理器「域 0x15|0x16 条件+哨兵」
kind 0x15/0x16 选择派发·vt slot5 末段喂 0x6f6e81f0 哨兵校验〔e0281 既档〕＋FUN_6f6d51e0 64B
＝名查命中→0x6f6d3550 域 0x28 分词串门→0x6f6ccd40 行柄·新钉死码候选）＋无缝邻接体级收口
（FUN_6f6d0ab0 80B＝e0249 shadow 域 getter 'none'/'_' 占位门双 join＋0x6f6d5220 本体 23B
kind 0x2d vt slot6 布尔 getter＝名查 callee 体级闭合）＋0x6f6d65a5 宿主 FUN_6f6d6530 2100B
拆段走查（族跳表 0x6f6d6850 10 项＋域字节表 0x6f6d6894 31B＋索引跳表 0x6f6d6878 7 项机器读
＝e0281 定谳E 域二次表全对合·站 0x6f6d65a5＝域 0x1e→kind 0x20 thunk 分支坐实·'_' 哨兵清零
尾）＋③FUN_6f6c7a00 校验和体 own-body 全形（R202 extent+census 级→体级）＋④死码链四 callee
own-body（0x6f6cd980 19B kind 0x29 vt+0x1c／0x6f6dbc30 23B kind 0x2c／0x6f6ca690 23B kind 0x07
vt+0x18 布尔对／0x6f6d3500 70B 双出口三次级联探测〔首 ret 假界勘正 59B→70B〕）＋新 callee
extent（0x6f6d3330 113B 首字符探测／0x6f6d3550 164B 分词比对／0x6f6ccd40 20B＝d51e0 唯一下游
死码链延伸）。

用法：
  python -I evidence/parsers/probe_render_sdb3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdb3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdb3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝0x6f6d0b0c/0x6f6d51eb/0x6f6d65a5/0x6f6c7a00/0x6f6cd980/0x6f6dbc30/0x6f6ca690/
0x6f6d3500 八址全库检索：仅 e0300.md 沿留点名级在档·own-body 零在档＝空洞成立。同域既档
join＝e0281 定谳E（FUN_6f6d6530 族×域分派器·域二次表 0x6f6d6894/0x6f6d6878·0x2f→FUN_6f6d0b00
域 0x15|0x16 条件+哨兵·哨兵 FUN_6f6e81f0 空/_ 校验·族表/走查器 FUN_6f6d5f60）＋e0249
（FUN_6f6d0ab0＝vt+0x14(objId,9,buf,cap)+同款占位门=shadow 域·'none' 0x6fa4adb0/'_'
0x6f962b8c·vt+0xc0=FUN_6f754810 链）＋e0314（0x6f704ee0 随机选一）＋e0099（cookie 尾
0x6f771125）＋R200/R202 既档（0x6f6d5220 名查 callee 站级·0x6f6d5220 caller 谱 5 站·A/B/C
孪生对·IsOther/谓词层/kind 谱）。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdb3-ev.txt")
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


def read_cstr(va, cap=64):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end]


# ---------- S1 九体 extent＋真界＋垫形 ----------
emit("")
emit("[S1] 九体 extent＋真界＋垫形（零桥 PE 直读·机器读）")
D0AB0, D0AB0_END = 0x6F6D0AB0, 0x6F6D0B00      # e0249 shadow 域 getter（无缝前邻）
D0B00, D0B00_END = 0x6F6D0B00, 0x6F6D0B4A      # 0x6f6d0b0c 站宿主（e0281 域 0x2f 处理器）
D51E0, D51E0_END = 0x6F6D51E0, 0x6F6D5220      # 0x6f6d51eb 站宿主（新钉）
D5220, D5220_END = 0x6F6D5220, 0x6F6D5237      # 名查 callee 本体（体级收口）
C7A00, C7A00_END = 0x6F6C7A00, 0x6F6C7A70      # 校验和体（R202 extent+census 级→体级）
CD980, CD980_END = 0x6F6CD980, 0x6F6CD993      # 死码链 callee kind 0x29
DBC30, DBC30_END = 0x6F6DBC30, 0x6F6DBC47      # 死码链 callee kind 0x2c
CA690, CA690_END = 0x6F6CA690, 0x6F6CA6A7      # 死码链 callee kind 0x07
D3500, D3500_END = 0x6F6D3500, 0x6F6D3546      # 死码链 callee 双出口（首 ret 假界勘正 59B→70B）
raw = {}
for tag, a, e in (("d0ab0", D0AB0, D0AB0_END), ("d0b00", D0B00, D0B00_END),
                  ("d51e0", D51E0, D51E0_END), ("d5220", D5220, D5220_END),
                  ("c7a00", C7A00, C7A00_END), ("cd980", CD980, CD980_END),
                  ("dbc30", DBC30, DBC30_END), ("ca690", CA690, CA690_END),
                  ("d3500", D3500, D3500_END)):
    raw[tag] = rb(a, e - a)

check("S1.d0ab0.extent", (D0AB0_END - D0AB0) == 0x50 and raw["d0ab0"][:3] == b"\x55\x8b\xec"
      and raw["d0ab0"][0x4D:0x50] == b"\xc2\x0c\x00" and rb(D0AB0_END, 3) == b"\x55\x8b\xec",
      f"[{hex(D0AB0)},{hex(D0AB0_END)}) 80B 双出口 ret 0xc {{0x6f6d0ace,0x6f6d0afd}}·"
      "**后无缝邻接 0x6f6d0b00（零垫）**＝同带连续体形")
check("S1.d0b00.extent", (D0B00_END - D0B00) == 0x4A and raw["d0b00"][:3] == b"\x55\x8b\xec"
      and raw["d0b00"][0x47:0x4A] == b"\xc2\x10\x00" and rb(D0B00_END, 6) == b"\xcc" * 6,
      f"[{hex(D0B00)},{hex(D0B00_END)}) 74B 单出口 ret 0x10 @0x6f6d0b47·尾垫 cc*6 后邻 "
      "0x6f6d0b50（kind 0x17 族体）·"
      "**0x6f6d0b0c 站∈体（偏移 0x0c）＝站宿主定谳**（R202 沿留①第一站）")
check("S1.d51e0.extent", (D51E0_END - D51E0) == 0x40 and raw["d51e0"][:3] == b"\x55\x8b\xec"
      and raw["d51e0"][0x19:0x1C] == b"\xc2\x04\x00" and raw["d51e0"][0x3D:0x40] == b"\xc2\x04\x00"
      and rb(D51E0_END, 3) == b"\x55\x8b\xec",
      f"[{hex(D51E0)},{hex(D51E0_END)}) 64B 双出口 ret 4 {{0x6f6d51f9 miss 返 0 支,0x6f6d521d 主尾}}"
      "·**后无缝邻接 0x6f6d5220（零垫）**＝0x6f6d51eb 站∈体（偏移 0x0b）＝站宿主定谳"
      "（R202 沿留①第二站）")
check("S1.d5220.extent", (D5220_END - D5220) == 0x17 and raw["d5220"][:3] == b"\x55\x8b\xec"
      and raw["d5220"][0x14:0x17] == b"\xc2\x04\x00" and rb(D5220_END, 9) == b"\xcc" * 9,
      f"[{hex(D5220)},{hex(D5220_END)}) 23B 单出口 ret 4 @0x6f6d5234·尾垫 cc*9＝"
      "**名查 callee 本体 own-body 本刀顺带闭合（R200/R202 站级→体级）**")
check("S1.c7a00.extent", (C7A00_END - C7A00) == 112 and raw["c7a00"][:3] == b"\x56\x8b\xf1"
      and raw["c7a00"][-1:] == b"\xc3" and rb(C7A00_END, 3) == b"\x55\x8b\xec",
      f"[{hex(C7A00)},{hex(C7A00_END)}) 112B·非标序言 56 8b f1（push esi/mov esi,ecx）·裸 ret 尾·"
      "**后无缝邻接 0x6f6c7a70（零垫）**＝R202 宿主定谳勘正既档复钉（extent+census 级→体级）")
check("S1.cd980.extent", (CD980_END - CD980) == 0x13 and raw["cd980"][:3] == b"\x55\x8b\xec"
      and raw["cd980"][0x10:0x13] == b"\xc2\x04\x00" and rb(CD980_END, 13) == b"\xcc" * 13,
      f"[{hex(CD980)},{hex(CD980_END)}) 19B/11 条单出口 ret 4 @0x6f6cd990·尾垫 cc*13")
check("S1.dbc30.extent", (DBC30_END - DBC30) == 0x17 and raw["dbc30"][:3] == b"\x55\x8b\xec"
      and raw["dbc30"][0x14:0x17] == b"\xc2\x04\x00" and rb(DBC30_END, 9) == b"\xcc" * 9,
      f"[{hex(DBC30)},{hex(DBC30_END)}) 23B/12 条单出口 ret 4 @0x6f6dbc44·尾垫 cc*9")
check("S1.ca690.extent", (CA690_END - CA690) == 0x17 and raw["ca690"][:3] == b"\x55\x8b\xec"
      and raw["ca690"][0x14:0x17] == b"\xc2\x04\x00" and rb(CA690_END, 9) == b"\xcc" * 9,
      f"[{hex(CA690)},{hex(CA690_END)}) 23B/12 条单出口 ret 4 @0x6f6ca6a4·尾垫 cc*9")
check("S1.d3500.extent", (D3500_END - D3500) == 0x46 and raw["d3500"][:3] == b"\x55\x8b\xec"
      and raw["d3500"][0x38:0x3B] == b"\xc2\x08\x00" and raw["d3500"][0x43:0x46] == b"\xc2\x08\x00"
      and rb(D3500_END, 10) == b"\xcc" * 10,
      f"[{hex(D3500)},{hex(D3500_END)}) 70B/33 条**双出口 ret 8 {{0x6f6d3538 miss 透传支,0x6f6d3543 "
      "命中返 1 支}}**·尾垫 cc*10·**首 ret 假界勘正＝侦察首 ret+pad 切得 59B〔0x6f6d3538 尾后随 "
      "5f…无缝主尾延续非 cc/序言〕→真界 70B**＝R202 教训「extent 助手恒真尾巴＝首 ret 假界」族新例")

# ---------- D1 站宿主① FUN_6f6d0b00 own-body＝域 0x15|0x16 选择派发体 ----------
emit("")
emit("[D1] FUN_6f6d0b00 own-body＝CUnitDB 域 0x2f 处理器「域 0x15|0x16 条件+哨兵」（0x6f6d0b0c 站宿主·e0281 join）")
seqB = dis_dump(D0B00, D0B00_END, "D1")
check("D1a.insn_count", len(seqB) == 36,
      f"{len(seqB)} 条指令（单出口 ret 0x10 @0x6f6d0b47）")
bad1 = pins(D0B00, D0B00_END, {
    0x6F6D0B03: ("push", "ebx"),
    0x6F6D0B04: ("mov", "ebx, dword ptr [ebp + 8]"),          # arg1
    0x6F6D0B09: ("push", "ebx"),
    0x6F6D0B0A: ("mov", "esi, ecx"),                          # thiscall
    0x6F6D0B0C: ("call", "0x6f6d5220"),                       # **名查 callee（本站定谳）**
    0x6F6D0B11: ("test", "eax, eax"),
    0x6F6D0B13: ("je", "0x6f6d0b26"),                         # miss→kind 0x15 支
    0x6F6D0B15: ("cmp", "dword ptr [ebp + 0x14], 0"),         # arg4 门
    0x6F6D0B19: ("jne", "0x6f6d0b26"),                        # arg4≠0→kind 0x15 支
    0x6F6D0B1B: ("push", "dword ptr [ebp + 0x10]"),           # arg3
    0x6F6D0B1E: ("mov", "edi, dword ptr [ebp + 0xc]"),        # arg2
    0x6F6D0B21: ("push", "edi"),
    0x6F6D0B22: ("push", "0x16"),                             # **kind 0x16（名命中∧arg4==0）**
    0x6F6D0B24: ("jmp", "0x6f6d0b2f"),
    0x6F6D0B26: ("push", "dword ptr [ebp + 0x10]"),
    0x6F6D0B29: ("mov", "edi, dword ptr [ebp + 0xc]"),
    0x6F6D0B2C: ("push", "edi"),
    0x6F6D0B2D: ("push", "0x15"),                             # **kind 0x15**
    0x6F6D0B2F: ("mov", "eax, dword ptr [esi]"),
    0x6F6D0B31: ("mov", "ecx, esi"),
    0x6F6D0B33: ("push", "ebx"),                              # arg1 第 4 参
    0x6F6D0B34: ("call", "dword ptr [eax + 0x14]"),           # **vt slot5（R200 既档槽）**
    0x6F6D0B37: ("mov", "ecx, edi"),                          # ecx=arg2
    0x6F6D0B39: ("call", "0x6f6e81f0"),                       # **哨兵校验器（e0281 既档 join）**
    0x6F6D0B3E: ("neg", "eax"),
    0x6F6D0B40: ("pop", "edi"),                              # pop edi 先行
    0x6F6D0B41: ("sbb", "eax, eax"),
    0x6F6D0B43: ("pop", "esi"),
    0x6F6D0B44: ("inc", "eax"),                               # **neg/sbb/inc 布尔化**
    0x6F6D0B45: ("pop", "ebx"),
    0x6F6D0B46: ("pop", "ebp"),
    0x6F6D0B47: ("ret", "0x10"),
})
check("D1b.pins", not bad1, "关键站钉值全符（28 站）" if not bad1 else "漂移站 " + hl(bad1))
e8b, e9b, dwb = census(D0B00)
check("D1c.census", e8b == [0x6F6D65EC] and not e9b and not dwb,
      "census＝E8 恰 1 站 0x6f6d65ec∈FUN_6f6d6530 主域表域 0x30 分派支（0x6f6d65dd 分支头）＝"
      "**活面（分派器下游·e0281 定谳E「0x2f→FUN_6f6d0b00（域 0x15|0x16 条件+哨兵）」既档 join"
      "＋域号勘正候选 0x2f→机器 0x30·机器读数为准）**")
emit("  协议＝thiscall (ecx=DB, [ebp+8]=arg1, [ebp+0xc]=arg2, [ebp+0x10]=arg3, [ebp+0x14]=arg4)"
     "·ret 0x10＝名查 0x6f6d5220(arg1) 命中∧arg4==0→kind 0x16｜否则 kind 0x15→vt slot5(kind,"
     " arg1, arg2, arg3)→结果 ecx=arg2 喂 0x6f6e81f0 哨兵校验（e0281 既档＝空/'_'/'none' 占位"
     "门族）→neg/sbb/inc 布尔化＝**域 0x15|0x16 条件选择派发体（业务语境机器面）**")

# ---------- D2 无缝前邻 FUN_6f6d0ab0 own-body＝shadow 域 getter ----------
emit("")
emit("[D2] FUN_6f6d0ab0 own-body＝shadow 域 getter（kind 9 vt slot5＋双占位串门·e0249 join·无缝前邻）")
seqA = dis_dump(D0AB0, D0AB0_END, "D2")
check("D2a.insn_count", len(seqA) == 32,
      f"{len(seqA)} 条指令（双出口 ret 0xc {{0x6f6d0ace 空串早退,0x6f6d0afd 主尾}}）")
bad2 = pins(D0AB0, D0AB0_END, {
    0x6F6D0AB3: ("mov", "eax, dword ptr [ecx]"),
    0x6F6D0AB6: ("push", "dword ptr [ebp + 0x10]"),           # cap
    0x6F6D0AB9: ("mov", "esi, dword ptr [ebp + 0xc]"),        # buf
    0x6F6D0ABC: ("push", "esi"),
    0x6F6D0ABD: ("push", "9"),                                # **kind 9（shadow 域·e0249 既档）**
    0x6F6D0ABF: ("push", "dword ptr [ebp + 8]"),              # objId
    0x6F6D0AC2: ("call", "dword ptr [eax + 0x14]"),           # **vt slot5**
    0x6F6D0AC5: ("cmp", "byte ptr [esi], 0"),
    0x6F6D0AC8: ("jne", "0x6f6d0ad1"),
    0x6F6D0ACA: ("xor", "eax, eax"),                          # 空串→0
    0x6F6D0ACE: ("ret", "0xc"),                               # 早退出口
    0x6F6D0AD1: ("push", "0x7fffffff"),
    0x6F6D0AD6: ("push", "0x6fa4adb0"),                       # **"none" 占位串**
    0x6F6D0ADB: ("push", "esi"),
    0x6F6D0ADC: ("call", "0x6f12070c"),                       # Storm 串比较 thunk
    0x6F6D0AE1: ("test", "eax, eax"),
    0x6F6D0AE3: ("je", "0x6f6d0aca"),                         # =="none"→0
    0x6F6D0AE5: ("push", "0x7fffffff"),
    0x6F6D0AEA: ("push", "0x6f962b8c"),                       # **"_" 占位串**
    0x6F6D0AEF: ("push", "esi"),
    0x6F6D0AF0: ("call", "0x6f12070c"),                       # 同款比较
    0x6F6D0AF5: ("neg", "eax"),
    0x6F6D0AF7: ("pop", "esi"),
    0x6F6D0AF8: ("sbb", "eax, eax"),
    0x6F6D0AFA: ("neg", "eax"),                               # 布尔化
    0x6F6D0AFC: ("pop", "ebp"),
    0x6F6D0AFD: ("ret", "0xc"),
})
check("D2b.pins", not bad2, "关键站钉值全符（24 站）" if not bad2 else "漂移站 " + hl(bad2))
STRS_B = [(0x6FA4ADB0, b"none"), (0x6F962B8C, b"_")]
check("D2c.strings", all(read_cstr(a) == s for a, s in STRS_B),
      "占位串机器读＝0x6fa4adb0=\"none\"／0x6f962b8c=\"_\"＝e0249「同款占位门」既档串全等")
e8a, e9a, dwa = census(D0AB0)
check("D2d.census", e8a == [0x6F6D67C3, 0x6F754853] and not e9a and not dwa,
      "census＝E8 恰 2 站 {0x6f6d67c3∈FUN_6f6d6530 族 7 分派支〔e0281「0x30→FUN_6f6d0ab0」"
      "机器坐实〕／0x6f754853∈FUN_6f754810〔e0249 vt+0xc0 阴影名 getter 链既档〕}＝**双活面 join**")
emit("  协议＝(ecx=DB, [ebp+8]=objId, [ebp+0xc]=buf, [ebp+0x10]=cap)·ret 0xc＝vt slot5(objId,"
     " 9, buf, cap) shadow 域取值→空串→0｜==\"none\"→0｜==\"_\"→0｜否则 1＝**shadow 域名 "
     "getter（e0249「FUN_6f6d0ab0=vt+0x14(objId, 9, buf, cap)+同款占位门=shadow 域」own-body "
     "机器坐实）**·与 D1 无缝邻接（同带连续体形）")

# ---------- D3 站宿主① FUN_6f6d51e0 own-body＋名查本体 0x6f6d5220 体级 ----------
emit("")
emit("[D3] FUN_6f6d51e0 own-body＝名查命中→分词串门→行柄三元级联（0x6f6d51eb 站宿主·新钉死码候选）"
     "＋0x6f6d5220 本体 own-body＝名查 callee 体级闭合")
seqC = dis_dump(D51E0, D51E0_END, "D3a")
check("D3a.insn_count", len(seqC) == 31,
      f"{len(seqC)} 条指令（双出口 ret 4）")
bad3 = pins(D51E0, D51E0_END, {
    0x6F6D51E5: ("mov", "edi, dword ptr [ebp + 8]"),          # 名
    0x6F6D51E8: ("mov", "esi, ecx"),                          # thiscall
    0x6F6D51EA: ("push", "edi"),
    0x6F6D51EB: ("call", "0x6f6d5220"),                       # **名查 callee（本站定谳）**
    0x6F6D51F0: ("test", "eax, eax"),
    0x6F6D51F2: ("jne", "0x6f6d51fc"),
    0x6F6D51F4: ("pop", "edi"),
    0x6F6D51F5: ("xor", "eax, eax"),                          # miss→0
    0x6F6D51F9: ("ret", "4"),                                 # 早退出口
    0x6F6D51FC: ("push", "0x6fa4ad34"),                       # **比对串（分词串门）**
    0x6F6D5201: ("push", "edi"),
    0x6F6D5202: ("mov", "ecx, esi"),
    0x6F6D5204: ("call", "0x6f6d3550"),                       # 域 0x28 分词比对谓词
    0x6F6D5209: ("test", "eax, eax"),
    0x6F6D520B: ("je", "0x6f6d51f4"),                         # 门 miss→0
    0x6F6D520D: ("push", "edi"),
    0x6F6D520E: ("mov", "ecx, esi"),
    0x6F6D5210: ("call", "0x6f6ccd40"),                       # 行柄 getter
    0x6F6D5215: ("neg", "eax"),
    0x6F6D5217: ("pop", "edi"),
    0x6F6D5218: ("sbb", "eax, eax"),
    0x6F6D521A: ("inc", "eax"),                               # 布尔化
    0x6F6D521B: ("pop", "esi"),
    0x6F6D521C: ("pop", "ebp"),
    0x6F6D521D: ("ret", "4"),
})
check("D3b.pins", not bad3, "关键站钉值全符（24 站）" if not bad3 else "漂移站 " + hl(bad3))
e8c, e9c, dwc = census(D51E0)
check("D3c.dead", not e8c and not e9c and not dwc,
      "census＝E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**＝"
      "0x6f6d5220 五站中唯一无消费上游的站宿主")
e8_3550, _, _ = census(0x6F6D3550)
e8_ccd40, _, _ = census(0x6F6CCD40)
check("D3d.callee_chain", e8_3550 == [0x6F6D5204, 0x6F6D570B] and e8_ccd40 == [0x6F6D5210],
      "callee census 机器断言＝0x6f6d3550 E8 恰 2 站 {0x6f6d5204∈本体〔本刀〕,0x6f6d570b∈"
      "0x6f6d57xx 带沿留}／**0x6f6ccd40 E8 恰 1 站 0x6f6d5210＝本体唯一下游＝死码链上游延伸候选**"
      "（带界登记·own-body 域窗沿留）")
seqD = dis_dump(D5220, D5220_END, "D3b")
check("D3e.d5220_seq", len(seqD) == 11,
      f"{len(seqD)} 条指令（名查 callee 本体 23B·单出口 ret 4 @0x6f6d5234）")
bad4 = pins(D5220, D5220_END, {
    0x6F6D5223: ("mov", "eax, dword ptr [ecx]"),
    0x6F6D5225: ("push", "0x2d"),                             # **kind 0x2d（名域）**
    0x6F6D5227: ("push", "dword ptr [ebp + 8]"),
    0x6F6D522A: ("call", "dword ptr [eax + 0x18]"),           # **vt slot6（+0x18）**
    0x6F6D522D: ("neg", "eax"),
    0x6F6D522F: ("sbb", "eax, eax"),
    0x6F6D5231: ("neg", "eax"),
    0x6F6D5233: ("pop", "ebp"),
    0x6F6D5234: ("ret", "4"),
})
check("D3f.d5220_pins", not bad4,
      "名查本体 pins 全符＝thiscall vt slot6(key, 0x2d)→neg/sbb/neg 布尔化 ret 4＝"
      "**kind 0x2d 名查布尔 getter（R200/R202 站级→体级闭合）**·五站宿主全归属 "
      "{0x6f6c7af7∈B(死)/0x6f6c7d77∈C(死)/0x6f6c9f45∈A(死)/0x6f6d0b0c∈FUN_6f6d0b00(本刀 D1·"
      "活)/0x6f6d51eb∈FUN_6f6d51e0(本刀 D3·死码候选)}＝**R202 沿留①两站宿主 own-body 全闭**"
      if not bad4 else "漂移站 " + hl(bad4))
emit("  D3 协议＝thiscall (ecx=DB, [ebp+8]=名)·ret 4＝名查 0x6f6d5220(名) 命中→0x6f6d3550(名,"
     " 0x6fa4ad34) 域 0x28 分词串门→0x6f6ccd40(名) 行柄→布尔化＝**名→门→行柄三元级联（业务"
     "语境机器面·0x6fa4ad34 串内容见 D7）**")

# ---------- D4 站宿主② FUN_6f6d6530 拆段走查＝族×域分派器 ----------
emit("")
emit("[D4] FUN_6f6d6530 拆段走查＝族×域分派器（0x6f6d65a5 站宿主·e0281 定谳E join·2100B 大体拆段刀形）")
D6530, D6530_END = 0x6F6D6530, 0x6F6D684F          # 体尾 ret 0x18 @0x6f6d684c＋nop 0x6f6d684f
SEG1_END = 0x6F6D6660                               # 前段界＝族 0/1/2 分支相界（拆段刀形）
check("D4a.extent", (D6530_END - D6530) == 0x31F and rb(D6530, 3) == b"\x55\x8b\xec"
      and rb(D6530 + 0x31C, 3) == b"\xc2\x18\x00",
      f"[{hex(D6530)},{hex(D6530_END)}) 0x31F=799B code 区（尾 ret 0x18 @0x6f6d684c＋nop @0x6f6d684f）"
      "**＋跳表数据区 [0x6f6d6850,0x6f6d68b3) ∈ extent＝跳表派发体真界含数据（R197 假界第三形态"
      "既档形）**（0x6f6d68b3 后邻族 7/8 域二次表 0x6f6d68b4/0x6f6d68c8 e0281 既档数据区延展）")
seqE = dis_dump(D6530, SEG1_END, "D4a")
emit(f"  D4a 前段 SEQ〔{len(seqE)} 条·[0x6f6d6530,0x6f6d6660) 拆段·族 0/1/2 分支相界·"
     "余段 0x6f6d6660..0x6f6d6842 族 3..9 分支带行数沿留（e0281 定谳E 既档 join）〕")
bad5 = pins(D6530, SEG1_END, {
    0x6F6D6537: ("mov", "esi, dword ptr [ebp + 0x18]"),       # buf
    0x6F6D653A: ("mov", "byte ptr [esi], 0"),                 # buf 清零先置
    0x6F6D653D: ("cmp", "eax, 9"),                            # family 门
    0x6F6D6540: ("ja", "0x6f6d684a"),                         # 越界→fail
    0x6F6D6546: ("jmp", "dword ptr [eax*4 + 0x6f6d6850]"),    # **族跳表**
    0x6F6D654D: ("mov", "eax, dword ptr [ebp + 0x10]"),       # domain
    0x6F6D6550: ("add", "eax, -0x12"),                        # 域基 0x12
    0x6F6D6553: ("cmp", "eax, 0x1e"),
    0x6F6D6556: ("ja", "0x6f6d684a"),
    0x6F6D655C: ("movzx", "eax, byte ptr [eax + 0x6f6d6894]"),  # **域字节表**
    0x6F6D6563: ("jmp", "dword ptr [eax*4 + 0x6f6d6878]"),    # **索引跳表**
    0x6F6D656D: ("mov", "ecx, dword ptr [ecx + 0x4d0]"),      # **DB 对象（订正笔二 join）**
    0x6F6D65A5: ("call", "0x6f6e69b0"),                       # **kind 0x20 thunk 站（R202 沿留②）**
    0x6F6D65EC: ("call", "0x6f6d0b00"),                       # **域 0x2f 分派站（D1 宿主）**
    0x6F6D65FA: ("jne", "0x6f6d684a"),
})
check("D4b.pins", not bad5, "前段关键站钉值全符（10 站）" if not bad5 else "漂移站 " + hl(bad5))
fam_tbl = struct.unpack_from("<10I", rb(0x6F6D6850, 40))
idx_tbl = struct.unpack_from("<7I", rb(0x6F6D6878, 28))
dom_tbl = rb(0x6F6D6894, 0x1F)
check("D4c.tables",
      fam_tbl == (0x6F6D654D, 0x6F6D65F6, 0x6F6D661A, 0x6F6D665D, 0x6F6D669A, 0x6F6D66DF,
                  0x6F6D671F, 0x6F6D6743, 0x6F6D67DE, 0x6F6D682A)
      and idx_tbl == (0x6F6D65AF, 0x6F6D6598, 0x6F6D656A, 0x6F6D6581, 0x6F6D65C6, 0x6F6D65DD,
                      0x6F6D684A)
      and dom_tbl == bytes([0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 1, 6, 6, 6, 2, 3, 6, 6, 6, 6,
                            6, 6, 6, 6, 6, 6, 6, 4, 5]),
      "三表机器读＝**族跳表 0x6f6d6850 10 项**（族 0..9 分支头全谱·e0281 定谳E 族 0..9 对合）＋"
      "**索引跳表 0x6f6d6878 7 项** {0x6f6d65af=0x6f6d0480 支/0x6f6d6598=0x6f6e69b0 支〔**站 "
      "0x6f6d65a5 语境＝域 0x1e→kind 0x20 thunk（FUN_6f6e69b0）分派·R202 沿留②就此坐实**〕/"
      "0x6f6d656a=0x6f6e6780 支/0x6f6d6581=0x6f6e6710 支/0x6f6d65c6=0x6f6e6510 支/"
      "0x6f6d65dd=0x6f6d0b00 支〔**站 0x6f6d65ec=D1 宿主分派**〕/0x6f6d684a=fail}＋"
      "**域字节表 0x6f6d6894 31B**（域 0x12..0x30→索引 0..5/06=fail·机器映射 {0x12→0x6f6d0480,"
      "0x1e→0x6f6e69b0,0x22→0x6f6e6780,0x23→0x6f6e6710,0x2f→0x6f6e6510,0x30→0x6f6d0b00}＝"
      "**e0281 定谳E 族 0 段域号 0x26/0x27/0x2e/0x2f 与机器读 0x22/0x23/0x2f/0x30 有差＝勘正"
      "候选·机器读数为准·归属其档窗（原文不回改）**）")
bad6 = pins(D6530, D6530_END, {
    0x6F6D6842: ("cmp", "byte ptr [esi], 0x5f"),              # **'_' 哨兵尾门**
    0x6F6D6845: ("jne", "0x6f6d684a"),
    0x6F6D6847: ("mov", "byte ptr [esi], 0"),                 # 哨兵清零
    0x6F6D684A: ("pop", "esi"),
    0x6F6D684B: ("pop", "ebp"),
    0x6F6D684C: ("ret", "0x18"),                              # 6 栈参
})
check("D4d.tail", not bad6,
      "尾段 pins 全符＝'_'（0x5f）哨兵清零尾→ret 0x18＝**e0281「哨兵」语义机器坐实（buf 终值 "
      "'_' 全串清空）**"
      if not bad6 else "漂移站 " + hl(bad6))
e8d, e9d, dwd = census(D6530)
check("D4e.census", e8d == [0x6F6D5FF9] and not e9d and not dwd,
      "census＝E8 恰 1 站 0x6f6d5ff9∈FUN_6f6d5f60（e0281 定谳H 走查器「名查 FUN_6f6d6530」站）"
      "＝**活面（总管预缓存链）**")
emit("  协议＝(ecx=总管, [ebp+8]=family 0..9, [ebp+0xc]=objId, [ebp+0x10]=domain, [ebp+0x14]=state,"
     " [ebp+0x18]=buf, [ebp+0x1c]=cap)·ret 0x18＝buf 清零→族跳表→[ecx+0x4d0] 取 DB→域字节表/索引"
     "跳表→域处理器（0x12→0x6f6d0480/0x1e→0x6f6e69b0/0x22→0x6f6e6780/0x23→0x6f6e6710/0x2f→"
     "0x6f6e6510/0x30→0x6f6d0b00/族 7 表 0x30→0x6f6d0ab0〔站 0x6f6d67c3·e0281 族 7 join〕等）"
     "→'_' 哨兵清零尾＝**族×域分派器（e0281 定谳E/H 既档 own-body 级 join·拆段刀形余段沿留）**")

# ---------- D5 ③ FUN_6f6c7a00 校验和体 own-body 全形 ----------
emit("")
emit("[D5] FUN_6f6c7a00 own-body 全形＝变更校验和体（延迟重算形·R202 extent+census 级→体级·活面）")
seqF = dis_dump(C7A00, C7A00_END, "D5")
check("D5a.insn_count", len(seqF) == 31,
      f"{len(seqF)} 条指令（非标序言 56 8b f1·裸 ret 尾·112B）")
bad7 = pins(C7A00, C7A00_END, {
    0x6F6C7A00: ("push", "esi"),
    0x6F6C7A01: ("mov", "esi, ecx"),                          # thiscall（非标序言）
    0x6F6C7A03: ("cmp", "dword ptr [esi + 0x198], 0"),        # 脏旗门
    0x6F6C7A0A: ("je", "0x6f6c7a68"),
    0x6F6C7A10: ("call", "0x6f17bc20"),                       # 基值（0x68a 带既档 join）
    0x6F6C7A17: ("mov", "dword ptr [esi + 0x19c], eax"),      # 校验和槽
    0x6F6C7A30: ("mov", "ecx, dword ptr [esi + 0x114]"),      # 记录带基
    0x6F6C7A36: ("mov", "ecx, dword ptr [ecx + edi]"),        # 0x108 步记录
    0x6F6C7A3E: ("xor", "eax, dword ptr [esi + 0x19c]"),
    0x6F6C7A4A: ("rol", "eax, 3"),                            # rol3 滚动哈希
    0x6F6C7A5D: ("mov", "dword ptr [esi + 0x198], 0"),        # 清脏旗
    0x6F6C7A6F: ("ret", ""),
})
check("D5b.pins", not bad7,
      "校验和体 own-body pins 全符＝[esi+0x198] 脏旗门→0x6f17bc20(esi+4) 基值→环 {[esi+0x110] "
      "计数×[esi+0x114] 带 0x108 步记录→xor [esi+0x19c]→rol 3 滚动→回写}→清旗→返 [esi+0x19c]"
      "＝**变更校验和体（R202 D4a 既档 pins 复钉＋SEQ 全形就此闭合）**"
      if not bad7 else "漂移站 " + hl(bad7))
e8ck, _, _ = census(C7A00)
check("D5c.census", e8ck == [0x6F68A9A7],
      "census 复钉＝E8 恰 1 站 0x6f68a9a7（0x6f68a 带＝R320 upgdb 访问器带邻接·活面）"
      "＝R202 D4b 既档断言复钉零漂移")

# ---------- D6 ④ 死码链四 callee own-body ----------
emit("")
emit("[D6] 死码链四 callee own-body＝R202 D3e caller 断言既档复钉＋kind 谱扩认")
seqG = dis_dump(CD980, CD980_END, "D6a")
check("D6a.cd980", len(seqG) == 9,
      f"{len(seqG)} 条·vt+0x1c kind 0x29 透传 getter（19B 机器条数）")
bad8 = pins(CD980, CD980_END, {
    0x6F6CD985: ("push", "0x29"),                             # **kind 0x29**
    0x6F6CD98A: ("mov", "eax, dword ptr [eax + 0x1c]"),       # **vt+0x1c（slot7）**
    0x6F6CD98D: ("call", "eax"),
    0x6F6CD98F: ("pop", "ebp"),
    0x6F6CD990: ("ret", "4"),
})
check("D6b.cd980_pins", not bad8,
      "0x6f6cd980 pins 全符＝thiscall vt slot7(key, 0x29) 透传 ret 4＝**kind 0x29 getter**"
      "·census 复钉 E8 恰 1 站 0x6f6c9f62∈A＝A 死码链延伸（R202 D4e 既档）"
      if not bad8 else "漂移站 " + hl(bad8))
seqH = dis_dump(DBC30, DBC30_END, "D6b")
check("D6c.dbc30", len(seqH) == 11,
      f"{len(seqH)} 条·vt+0x18 kind 0x2c 布尔 getter")
bad9 = pins(DBC30, DBC30_END, {
    0x6F6DBC35: ("push", "0x2c"),                             # **kind 0x2c**
    0x6F6DBC3A: ("call", "dword ptr [eax + 0x18]"),           # **vt+0x18（slot6）**
    0x6F6DBC3D: ("neg", "eax"),
    0x6F6DBC3F: ("sbb", "eax, eax"),
    0x6F6DBC41: ("neg", "eax"),
    0x6F6DBC44: ("ret", "4"),
})
check("D6d.dbc30_pins", not bad9,
      "0x6f6dbc30 pins 全符＝thiscall vt slot6(key, 0x2c)→neg/sbb/neg ret 4＝**kind 0x2c 布尔"
      " getter**·census 复钉 E8 恰 1 站 0x6f6c7d8f∈C＝C 专属第四谓词（R202 D3e 既档）"
      if not bad9 else "漂移站 " + hl(bad9))
seqI = dis_dump(CA690, CA690_END, "D6c")
check("D6e.ca690", len(seqI) == 11,
      f"{len(seqI)} 条·vt+0x18 kind 0x07 布尔 getter（0x6f6dbc30 同构·kind 异值）")
bad10 = pins(CA690, CA690_END, {
    0x6F6CA695: ("push", "7"),                                # **kind 0x07**
    0x6F6CA69A: ("call", "dword ptr [eax + 0x18]"),           # vt+0x18 同槽
    0x6F6CA69D: ("neg", "eax"),
    0x6F6CA69F: ("sbb", "eax, eax"),
    0x6F6CA6A1: ("neg", "eax"),
    0x6F6CA6A4: ("ret", "4"),
})
check("D6f.ca690_pins", not bad10,
      "0x6f6ca690 pins 全符＝thiscall vt slot6(key, 0x07)→neg/sbb/neg ret 4＝**kind 0x07 布尔"
      " getter（0x6f6dbc30 孪生同构·kind 谱 {0x07,0x2c}）**·census 复钉 E8 恰 2 站孪生对 "
      "{0x6f6c7b03∈A,0x6f6c7d83∈C}（R202 D3e 既档）"
      if not bad10 else "漂移站 " + hl(bad10))
seqJ = dis_dump(D3500, D3500_END, "D6d")
check("D6g.d3500", len(seqJ) == 33,
      f"{len(seqJ)} 条双出口 ret 8·三次级联探测谓词")
bad11 = pins(D3500, D3500_END, {
    0x6F6D350A: ("push", "0x2a"),                             # 探测字符 '*'（0x2a）
    0x6F6D350C: ("push", "0x2e"),                             # 域 0x2e（'.' 变体分隔域）
    0x6F6D350E: ("push", "edi"),                              # key（[ebp+8]）
    0x6F6D350F: ("call", "0x6f6d3330"),                       # 首字符探测谓词
    0x6F6D3516: ("jne", "0x6f6d353b"),                        # 命中→eax=1 出口
    0x6F6D3518: ("push", "0x5f"),                             # 探测字符 '_'（0x5f）
    0x6F6D351F: ("call", "0x6f6d3330"),                       # 第二连
    0x6F6D3526: ("jne", "0x6f6d353b"),
    0x6F6D3528: ("push", "dword ptr [ebp + 0xc]"),            # 探测字符=[ebp+0xc]（A 支域参）
    0x6F6D3530: ("call", "0x6f6d3330"),                       # 第三连·eax 透传
    0x6F6D3538: ("ret", "8"),                                 # miss 透传出口
    0x6F6D353B: ("pop", "edi"),
    0x6F6D353C: ("mov", "eax, 1"),                            # 命中返 1
    0x6F6D3543: ("ret", "8"),                                 # 命中出口
})
check("D6h.d3500_pins", not bad11,
      "0x6f6d3500 pins 全符＝三次 0x6f6d3330 级联 {域 0x2e 值含 '*'→真/'_'→真/[ebp+0xc] 字符→"
      "透传}·jne 汇聚 0x6f6d353b 命中 eax=1＝**域 0x2e 变体/占位名探测谓词（A/C 支参域异："
      "[ebp+0xc]/[ebp+8]·R202 C 节既档形机器坐实）**·census 复钉 E8 恰 2 站孪生对 "
      "{0x6f6c7b25∈A,0x6f6c7d9e∈C}"
      if not bad11 else "漂移站 " + hl(bad11))
e8_cd, e8_db, e8_ca, e8_d3 = census(CD980)[0], census(DBC30)[0], census(CA690)[0], census(D3500)[0]
check("D6i.deadchain", e8_cd == [0x6F6C9F62] and e8_db == [0x6F6C7D8F]
      and e8_ca == [0x6F6C7B03, 0x6F6C7D83] and e8_d3 == [0x6F6C7B25, 0x6F6C7D9E],
      "死码链 caller 谱四件复钉＝0x6f6cd980 唯一 caller∈A／0x6f6dbc30 唯一 caller∈C／"
      "0x6f6ca690/0x6f6d3500 caller 恰=孪生对两站＝**R202 D3e 既档断言零漂移·上游全死带界登记**")

# ---------- D7 新 callee extent＋census＋串读 ----------
emit("")
emit("[D7] 新 callee 三件 extent＋census＋业务串机器读（0x6f6d3330/0x6f6d3550/0x6f6ccd40·全库零在档新钉）")
D3330, D3330_END = 0x6F6D3330, 0x6F6D33A5          # 双出口 ret 0xc（首 ret 假界复查形）
D3550, D3550_END = 0x6F6D3550, 0x6F6D35F4          # 双出口 ret 8（首 ret 假界复查形）
CCD40, CCD40_END = 0x6F6CCD40, 0x6F6CCD54          # 20B 单出口
check("D7a.extent", (D3330_END - D3330) == 0x75 and rb(D3330, 3) == b"\x55\x8b\xec"
      and rb(D3330_END - 3, 3) == b"\xc2\x0c\x00" and rb(D3330_END, 11) == b"\xcc" * 11
      and (D3550_END - D3550) == 0xA4 and rb(D3550, 3) == b"\x55\x8b\xec"
      and rb(D3550_END - 3, 3) == b"\xc2\x08\x00" and rb(D3550_END, 12) == b"\xcc" * 12
      and (CCD40_END - CCD40) == 0x14 and rb(CCD40_END, 12) == b"\xcc" * 12,
      f"0x6f6d3330 [{hex(D3330)},{hex(D3330_END)}) 117B 双出口 ret 0xc（尾垫 cc*11）／0x6f6d3550 "
      f"[{hex(D3550)},{hex(D3550_END)}) 164B 双出口 ret 8（尾垫 cc*12）／0x6f6ccd40 "
      f"[{hex(CCD40)},{hex(CCD40_END)}) 20B（尾垫 cc*12）＝三件 extent 新钉（首出口假界复查形"
      "·双出口真界机器读）")
seqK = dis_dump(CCD40, CCD40_END, "D7a")
e8_dd, _, _ = census(D3330)
e8_d5, _, _ = census(D3550)
e8_cc, _, _ = census(CCD40)
check("D7b.census",
      len([s for s in e8_dd if s in (0x6F6D350F, 0x6F6D351F, 0x6F6D3530)]) == 3
      and len(e8_dd) == 7 and e8_d5 == [0x6F6D5204, 0x6F6D570B] and e8_cc == [0x6F6D5210],
      "census 谱＝0x6f6d3330 E8 恰 7 站 {0x6f6d350f/0x6f6d351f/0x6f6d3530∈FUN_6f6d3500〔本刀 "
      "D6 三连站〕＋0x6f6d348d/0x6f6d34aa/0x6f6d34cd/0x6f6d34ea∈0x6f6d34xx 带〔同谓词族消费带"
      "沿留〕}／0x6f6d3550 E8 恰 2 站 {0x6f6d5204∈FUN_6f6d51e0〔本刀 D3〕,0x6f6d570b∈0x6f6d57xx "
      "带沿留}／**0x6f6ccd40 E8 恰 1 站 0x6f6d5210＝FUN_6f6d51e0 唯一下游＝死码链上游延伸候选"
      "（带界登记·own-body 域窗沿留）**")
STRS_C = [(0x6FA4AD34,), (0x6F9B7C08,)]
s1, s2 = read_cstr(0x6FA4AD34), read_cstr(0x6F9B7C08)
check("D7c.strings", s1 is not None and s2 is not None,
      f"业务串机器读＝0x6fa4ad34={s1!r}（FUN_6f6d51e0 分词串门比对串）／0x6f9b7c08={s2!r}"
      "（0x6f6d3550 分词分隔串）＝语义语境锚（业务名归其域窗）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R202 沿留新增按需①②③④＝本刀全闭合：①0x6f6d5220 余两站宿主 own-body 全闭（FUN_6f6d0b00 "
     "74B 域 0x15|0x16 选择派发〔e0281 既档 join〕＋FUN_6f6d51e0 64B 名→分词门→行柄三元级联"
     "〔新钉死码候选〕）＋无缝邻接两件顺带体级（FUN_6f6d0ab0 80B shadow 域 getter〔e0249 双 "
     "join〕＋0x6f6d5220 本体 23B kind 0x2d 名查布尔〔R200/R202 站级→体级〕）②0x6f6d65a5 宿主"
     "＝FUN_6f6d6530 族×域分派器拆段走查（三表机器读＋站 0x6f6d65a5＝域 0x1e→kind 0x20 thunk "
     "分派坐实·e0281 定谳E/H 既档 join·拆段刀形余段沿留）③FUN_6f6c7a00 校验和体 own-body 全形"
     "④死码链四 callee own-body（kind 谱 {0x07,0x29,0x2c,0x2d}＋0x6f6d3500 三连探测谓词·双出口"
     "首 ret 假界勘正 59B→70B）＝本带静态面闭环")
emit("  勘正候选两笔＝①e0281 定谳E 族 0 段域号 {0x26,0x27,0x2e,0x2f} 与主域字节表机器读 "
     "{0x22,0x23,0x2f,0x30} 有差（机器读数为准·归属其档窗·原文不回改）②0x6f6d3500 extent "
     "59B→70B 双出口真界（本刀新钉自勘·首 ret 假界族新例）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝e0281 定谳E/H（FUN_6f6d6530 族×域分派器·域二次表·0x2f→FUN_6f6d0b00·哨兵 "
     "FUN_6f6e81f0·族 7 0x30→FUN_6f6d0ab0·走查器 FUN_6f6d5f60）＋e0249（FUN_6f6d0ab0 shadow "
     "域·占位门串·vt+0xc0=FUN_6f754810 链）＋e0314＋e0099（cookie 尾）＋R200/R202 既档"
     "（0x6f6d5220 站级·caller 谱·A/B/C 孪生·kind 谱）＋0x6f17bc20 0x68a 带 join＝零重证")
emit("  沿留移交（第 204 轮起·按需域窗）＝①0x6f6d34xx 带 0x6f6d3330 余四站宿主（0x6f6d348d/"
     "0x6f6d34aa/0x6f6d34cd/0x6f6d34ea·宿主走查）②0x6f6d570b 宿主（0x6f6d3550 第二消费站）"
     "③0x6f6ccd40 own-body（20B·本刀 extent+census 级·体级沿留·死码链上游延伸候选）④"
     "0x6f6d3330/0x6f6d3550 own-body 全形（本刀 extent+census 级·体级沿留）⑤FUN_6f6d6530 余段"
     "（族 3..9 分支 0x6f6d6660..0x6f6d6842 与数据区延展·e0281 定谳E 既档 join·另批成段）⑥"
     "0x6fa4ad34/0x6f9b7c08 业务名定名（域窗）⑦R202 沿留承原样（②R194①e302 域窗③R194④写方"
     "域窗⑤R192①③–⑦⑥R193②–④⑦R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④）"
     "＝**R202 沿留新增按需①②③④就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝"
     "调度检索锚：本刀按提交哈希（本提交）或台账 R203 节「按需①②③④就此闭合」句核落库＝"
     "提交后收班")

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
