# -*- coding: utf-8 -*-
"""RENDER-SDB2B-EV 探针（render worldrender 线·R198 新增按需①·续棒 1/2）：A 族界外三件 own-body
＝FUN_6f6deba0/FUN_6f6dec00 95B 间接比对对（vt slot5 [eax+0x14] 虚调取名 kind {1,3}→旗分流
E3/E4＋cookie 尾 0x6f771125·双死码候选）＋FUN_6f6dec60 粗分类体 own-body（266B/87·11 比对块
Storm!509·种族名→id {playable 四族原 id·余 7·未中 −1}）＋FUN_6f6ded70 细分类体 own-body
（309B/104·null 门→7·11 比对块·id {human1,orc2,undead3,nightelf4,demon5,creeps8,commoner9,
critters10,naga11,other7,unknown7/未中0}＝与 E-0250 增补二十七既档 race 表 0x6fb69fb8 十名全等）
＝95B 分发模板族 4 实例谱 {kind 1/3/0xd/0x22}＋27B 谓词层 {IsCreeps/IsCritters 死·IsOther 活}。

用法：
  python -I evidence/parsers/probe_render_sdb2b_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdb2b_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdb2b_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝0x6f6deba0/0x6f6dec00/0x6f6dec60/0x6f6ded70 与 FUN_ 四形全库检索：仅 R198 增补
六十四沿留自引在档·own-body 零在档＝空洞成立；同域既档 join＝E-0250 增补二十七〔WSIM-EV31'
R320·race 表 0x6fb69fb8＋FUN_6f668de0 表驱动分类器＋FUN_6f12070c=SStrCmpI 正名〕＋e0340
UpgradeData 带＋e0099 cookie 尾 0x6f771125。零 REA job〔零桥 capstone PE 直读〕、零 crates/
行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面
Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdb2b-ev.txt")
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


def je_id(tgt):
    seq = decode_win(tgt, tgt + 8)
    m, o = seq[0][2], seq[0][3]
    assert m == "mov" and o.startswith("eax, "), (hex(tgt), m, o)
    return int(o.split(", ")[1], 16)


def classifier_walk(seq, thunk_op, tag):
    """机械走查 11 比对块：返回 [(串址, id, 分支形)]；je 形由调用方解析共享尾。"""
    idx = dict((a, i) for i, (a, h, m, o) in enumerate(seq))
    out = []
    for a, h, m, o in seq:
        if m == "call" and o == thunk_op:
            i = idx[a]
            push_imm = seq[i - 2]
            assert push_imm[2] == "push" and push_imm[3].startswith("0x"), (tag, a)
            nxt = seq[i + 1]
            if nxt[2] == "neg":
                j = i + 1
                addv = None
                while seq[j][2] != "ret":
                    if seq[j][2] == "add" and seq[j][3].startswith("eax, "):
                        addv = int(seq[j][3].split(", ")[1], 16)
                    j += 1
                out.append((int(push_imm[3], 16), addv, "tail"))
                continue
            nxt2 = seq[i + 2]
            assert nxt[2] == "test" and nxt[3] == "eax, eax", (tag, a)
            if nxt2[2] == "jne":
                mv = seq[i + 3]
                assert mv[2] == "mov" and mv[3].startswith("eax, "), (tag, a)
                out.append((int(push_imm[3], 16), int(mv[3].split(", ")[1], 16), "ret"))
            elif nxt2[2] == "je":
                out.append((int(push_imm[3], 16), int(nxt2[3], 16), "je"))
            else:
                out.append((int(push_imm[3], 16), None, "tail"))
    return out


STRS = [
    (0x6F96609C, b"human"),
    (0x6F9660A4, b"orc"),
    (0x6F9660A8, b"undead"),
    (0x6F9660B0, b"nightelf"),
    (0x6F9660BC, b"demon"),
    (0x6FA4AFE0, b"creeps"),
    (0x6FA4AFF0, b"critters"),
    (0x6FA4AFE8, b"other"),
    (0x6FA4AFFC, b"commoner"),
    (0x6FA4B008, b"naga"),
    (0x6F987F3C, b"unknown"),
]
NAME_OF = dict((a, s.decode("ascii")) for a, s in STRS)

# 既档 race 表（E-0250 增补二十七＝WSIM-EV31' R320 D9_race_table_11_entries·表 0x6fb69fb8）
PRIOR_TABLE = {"human": 1, "orc": 2, "undead": 3, "nightelf": 4, "demon": 5,
               "creeps": 8, "other": 7, "critters": 10, "commoner": 9, "naga": 11,
               "unknown": 0}

# ---------- S1 四体 extent＋真界＋接缝垫形 ----------
emit("")
emit("[S1] 四体 extent＋真界＋接缝垫形（零桥 PE 直读·机器读）")
E1, E1END = 0x6F6DEBA0, 0x6F6DEBFF
E2, E2END = 0x6F6DEC00, 0x6F6DEC5F
E3, E3END = 0x6F6DEC60, 0x6F6DED6A
E4, E4END = 0x6F6DED70, 0x6F6DEEA5
raw1 = rb(E1, E1END - E1)
pad_pre = rb(0x6F6DEB92, 14)
pad_e1e2 = rb(E1END, 1)
check("S1.E1.extent", (E1END - E1) == 95 and raw1[:2] == b"\x55\x8b"
      and raw1[-3:] == b"\xc2\x08\x00" and pad_pre == b"\xcc" * 14 and pad_e1e2 == b"\xcc",
      f"[{hex(E1)},{hex(E1END)}) 95B/30·push ebp/sub esp,0x108/cookie 帧·双出口 ret 8 "
      "@0x6f6debe7/0x6f6debfc·前邻 R198 既档 FUN_6f6deb20 ret 4 尾垫 14 cc（对合）·**界垫恰 1 cc "
      "后接 FUN_6f6dec00＝95B 对无缝邻接形（单 cc 界·cc≥2 回扫在此带失效的形态注记）**")
raw2 = rb(E2, E2END - E2)
pad_e2e3 = rb(E2END, 1)
check("S1.E2.extent", (E2END - E2) == 95 and raw2[:2] == b"\x55\x8b"
      and raw2[-3:] == b"\xc2\x08\x00" and pad_e2e3 == b"\xcc",
      f"[{hex(E2)},{hex(E2END)}) 95B/30·双出口 ret 8 @0x6f6dec47/0x6f6dec5c·界垫恰 1 cc 后接 "
      "FUN_6f6dec60（同形无缝邻接）")
raw3 = rb(E3, E3END - E3)
pad_e3e4 = rb(E3END, 6)
check("S1.E3.extent", (E3END - E3) == 266 and raw3[:2] == b"\x56\x68"
      and raw3[-1:] == b"\xc3" and pad_e3e4 == b"\xcc" * 6,
      f"[{hex(E3)},{hex(E3END)}) 266B/87·push esi 帧·11 比对块单出口裸 ret @0x6f6ded69·"
      "尾垫 6 cc 后邻 FUN_6f6ded70")
raw4 = rb(E4, E4END - E4)
pad_e4 = rb(E4END, 11)
check("S1.E4.extent", (E4END - E4) == 309 and raw4[:2] == b"\x56\x8b"
      and raw4[-1:] == b"\xc3" and pad_e4 == b"\xcc" * 11,
      f"[{hex(E4)},{hex(E4END)}) 309B/104·push esi 帧·null 门＋11 比对块单出口裸 ret "
      "@0x6f6deea4·尾垫 11 cc 后邻 0x6f6deeb0（族外·不展开）")

# ---------- D1 FUN_6f6deba0 own-body＝95B 分发体 kind1（死码候选） ----------
emit("")
emit("[D1] FUN_6f6deba0 own-body＝95B 分发体 kind 1（vt slot5 取名→旗分流·死码候选）")
seq1 = dis_dump(E1, E1END, "D1")
check("D1a.insn_count", len(seq1) == 30,
      f"{len(seq1)} 条指令（双出口 ret 8 @0x6f6debe7/0x6f6debfc）·cookie 帧 sub esp,0x108")
bad1 = pins(E1, E1END, {
    0x6F6DEBA3: ("sub", "esp, 0x108"),                        # 0x104 名缓冲栈帧
    0x6F6DEBA9: ("mov", "eax, dword ptr [0x6fb6a774]"),       # security cookie（既档全局）
    0x6F6DEBB3: ("mov", "eax, dword ptr [ecx]"),              # vt 取
    0x6F6DEBB5: ("lea", "edx, [ebp - 0x108]"),                # 名缓冲
    0x6F6DEBBB: ("push", "0x104"),                            # cap
    0x6F6DEBC1: ("push", "1"),                                # **kind=1（本实例真差）**
    0x6F6DEBC3: ("push", "dword ptr [ebp + 8]"),              # 栈1 透传
    0x6F6DEBC6: ("call", "dword ptr [eax + 0x14]"),           # **vt slot5 间接虚调（取族名）**
    0x6F6DEBC9: ("cmp", "dword ptr [ebp + 0xc], 0"),          # 栈2=旗
    0x6F6DEBD3: ("je", "0x6f6debea"),                         # 旗==0→粗分类支
    0x6F6DEBD5: ("call", "0x6f6ded70"),                       # 旗≠0→细分类 E4
    0x6F6DEBDF: ("call", "0x6f771125"),                       # cookie 尾（e0099 既档）
    0x6F6DEBEA: ("call", "0x6f6dec60"),                       # 旗==0→粗分类 E3
    0x6F6DEBFC: ("ret", "8"),                                 # thiscall+1 栈参弹出
})
check("D1b.pins", not bad1, "关键站钉值全符（14 站）" if not bad1 else "漂移站 " + hl(bad1))
e8_1, e9_1, dw_1 = census(E1)
check("D1c.dead", not e8_1 and not e9_1 and not dw_1,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记·模板族活面见 D5）**")
emit("  协议＝thiscall (ecx=vt 对象, [ebp+8]=名源实参, [ebp+0xc]=分类旗)·ret 8＝vt slot5 [eax+0x14]"
     " 间接虚调 (实参, kind=1, buf 0x104) 取族名→旗==0→FUN_6f6dec60 粗分类／旗≠0→FUN_6f6ded70 "
     "细分类→cookie 尾 0x6f771125（e0099 既档）＝**vt 虚调取名＋旗分流分类的 95B 分发体模板**")

# ---------- D2 FUN_6f6dec00 own-body＝95B 分发体 kind3（孪生·死码候选） ----------
emit("")
emit("[D2] FUN_6f6dec00 own-body＝95B 分发体 kind 3（E1 同构孪生·死码候选）")
seq2 = dis_dump(E2, E2END, "D2")
check("D2a.insn_count", len(seq2) == 30,
      f"{len(seq2)} 条指令（双出口 ret 8）＝与 E1 mnemonic/size 序列同构")
bad2 = pins(E2, E2END, {
    0x6F6DEC21: ("push", "3"),                                # **kind=3（与 E1 唯一真差）**
    0x6F6DEC26: ("call", "dword ptr [eax + 0x14]"),
    0x6F6DEC33: ("je", "0x6f6dec4a"),
    0x6F6DEC35: ("call", "0x6f6ded70"),
    0x6F6DEC3F: ("call", "0x6f771125"),
    0x6F6DEC4A: ("call", "0x6f6dec60"),
    0x6F6DEC5C: ("ret", "8"),
})
check("D2b.pins", not bad2, "关键站钉值全符（7 站）" if not bad2 else "漂移站 " + hl(bad2))
raw1f = rb(E1, 95)
raw2f = rb(E2, 95)
diff12 = [i for i in range(95) if raw1f[i] != raw2f[i]]
rel_fields = ((0x36, 0x39), (0x40, 0x43), (0x4B, 0x4E), (0x55, 0x58))
real12 = [i for i in diff12 if i == 0x22]
art12 = [i for i in diff12 if any(lo <= i <= hi for lo, hi in rel_fields)]
check("D2c.twin_E1", diff12 == real12 + art12 and len(real12) == 1 and len(diff12) == 7
      and [(m, len(bytes.fromhex(h))) for a, h, m, o in seq1] ==
          [(m, len(bytes.fromhex(h))) for a, h, m, o in seq2],
      "mnemonic/size 序列恒等（95B/30）＋字节差恰 7 全落 {kind imm8 @0x22 真差 1→3}＋四个 call "
      "rel32 场站址伪差（E4 转出＋两支 cookie 尾＋E3 转出）＝**同模板孪生·真差恰 1＝kind 实参**"
      "（R195 对拍分级既档形·双出口各带 cookie 尾故 rel32 场有四）")
e8_2, e9_2, dw_2 = census(E2)
check("D2d.dead", not e8_2 and not e9_2 and not dw_2,
      "E8 0/E9 0/全节 dword 0＝**本实例死码候选（三通道零·带界登记）**")

# ---------- D3 FUN_6f6dec60 own-body＝粗分类体 ----------
emit("")
emit("[D3] FUN_6f6dec60 own-body＝种族名粗分类体（11 比对块·Storm!509）")
seq3 = dis_dump(E3, E3END, "D3")
check("D3a.insn_count", len(seq3) == 87,
      f"{len(seq3)} 条指令（11 比对块＋共享返 7 尾 0x6f6dece3＋末块 neg/sbb 尾形·单出口裸 ret）")
walk3 = classifier_walk(seq3, "0x6f120682", "E3")
je3 = [(a, i) for a, i, k in walk3 if k == "je"]
ret3 = dict((NAME_OF.get(a, hex(a)), i) for a, i, k in walk3 if k == "ret")
for a, t in je3:
    ret3[NAME_OF.get(a, hex(a))] = je_id(t)
for a, i, k in walk3:
    if k == "tail":
        ret3[NAME_OF.get(a, hex(a))] = i
tail3 = [t for a, t, k in walk3 if k == "tail"]
check("D3b.walk", len(walk3) == 11 and len(tail3) == 1 and len(je3) == 5
      and all(t == 0x6F6DECE3 for a, t in je3),
      f"机械走查恰 11 比对块（Storm!509 cap 0x7fffffff）＝{len(je3)} 块 je→共享返 7 尾 "
      "0x6f6dece3＋5 块 ret 形＋1 块 tail neg/sbb 形")
tail_bytes3 = rb(0x6F6DED5E, 12)
check("D3c.tail", tail_bytes3 == b"\xf7\xd8\x5e\x1b\xc0\x83\xe0\xf8\x83\xc0\x07\xc3",
      "末块尾字节机器读＝neg eax/pop esi/sbb eax,eax/and eax,0xfffffff8/add eax,7/ret ＝"
      "unknown 命中→7·**全未中→−1（0xfffffff8+7）**")
expect3 = {"human": 1, "orc": 2, "undead": 3, "nightelf": 4, "demon": 7, "creeps": 7,
           "critters": 7, "other": 7, "commoner": 7, "naga": 7, "unknown": 7}
bad3 = [k for k, v in expect3.items() if ret3.get(k) != v]
check("D3d.idmap", not bad3 and ret3.get("human") == 1 and ret3.get("nightelf") == 4,
      f"粗分类 id 映射机器走查＝{ret3}＝**playable 四族原 id {1,2,3,4}·其余七名全归 7·未中 −1**"
      "（与 R320 既档表 playable 位全等·demon 粗/细分叉 7/5＝粗分类把 demon 归非 playable 族）")
strs_ok = all(read_cstr(a) == s for a, s in STRS)
check("D3e.strings", strs_ok,
      "11 串机器读全符＝" + " ".join(f"{hex(a)}={s.decode()}" for a, s in STRS[:6]) + " …"
      "（human/orc/undead/nightelf/demon/creeps/critters/other/commoner/naga/unknown 种族名族）")
e8_3, e9_3, dw_3 = census(E3)
ok_internal = (0x6F6DEBA0 <= 0x6F6DEBEA < E1END) and (E2 <= 0x6F6DEC4A < E2END)
check("D3f.caller", e8_3 == [0x6F6C575A, 0x6F6DEBEA, 0x6F6DEC4A, 0x6F6E697A]
      and not e9_3 and not dw_3 and ok_internal,
      "E8 直调恰 4 站＋E9 0＋dword 0＝{0x6f6c575a∈F1(0x6f6c5710)／0x6f6debea∈E1(死)／"
      "0x6f6dec4a∈E2(死)／0x6f6e697a∈F2(0x6f6e6930)}（区间包含机械断言）＝**活面 callers＝F1/F2 "
      "两只 95B 分发体·E1/E2 内部站属死码链互调**")

# ---------- D4 FUN_6f6ded70 own-body＝细分类体 ----------
emit("")
emit("[D4] FUN_6f6ded70 own-body＝种族名细分类体（null 门＋11 比对块·Storm!509）")
seq4 = dis_dump(E4, E4END, "D4")
check("D4a.insn_count", len(seq4) == 104,
      f"{len(seq4)} 条指令（null 门＋11 比对块·单出口裸 ret）")
bad4 = pins(E4, E4END, {
    0x6F6DED70: ("push", "esi"),
    0x6F6DED71: ("mov", "esi, ecx"),                          # esi=名
    0x6F6DED73: ("test", "esi, esi"),
    0x6F6DED75: ("jne", "0x6f6ded7e"),
    0x6F6DED77: ("mov", "eax, 7"),                            # **null→7（共享返 7 尾）**
    0x6F6DED7E: ("push", "0x7fffffff"),
    0x6F6DED89: ("call", "0x6f120682"),                       # Storm!509（既档 thunk）
    0x6F6DEE99: ("neg", "eax"),
    0x6F6DEE9C: ("sbb", "eax, eax"),
    0x6F6DEE9E: ("and", "eax, 0xfffffff9"),
    0x6F6DEEA1: ("add", "eax, 7"),
    0x6F6DEEA4: ("ret", ""),                                  # 裸 ret
})
check("D4b.pins", not bad4, "关键站钉值全符（13 站）" if not bad4 else "漂移站 " + hl(bad4))
walk4 = classifier_walk(seq4, "0x6f120682", "E4")
je4 = [(a, i) for a, i, k in walk4 if k == "je"]
ret4 = dict((NAME_OF.get(a, hex(a)), i) for a, i, k in walk4 if k == "ret")
for a, t in je4:
    ret4[NAME_OF.get(a, hex(a))] = je_id(t)
for a, i, k in walk4:
    if k == "tail":
        ret4[NAME_OF.get(a, hex(a))] = i
tail4 = [t for a, t, k in walk4 if k == "tail"]
check("D4c.walk", len(walk4) == 11 and len(tail4) == 1 and len(je4) == 1
      and je4[0][1] == 0x6F6DED77,
      "机械走查恰 11 比对块＝10 块 ret 形＋1 块（other）je→共享返 7 尾 0x6f6ded77＝null 门同尾")
expect4 = {"human": 1, "orc": 2, "undead": 3, "nightelf": 4, "demon": 5, "creeps": 8,
           "critters": 10, "other": 7, "commoner": 9, "naga": 11, "unknown": 7}
bad4m = [k for k, v in expect4.items() if ret4.get(k) != v]
agree = [k for k in expect4 if k != "unknown" and expect4[k] == PRIOR_TABLE[k]]
check("D4d.idmap", not bad4m and len(agree) == 10,
      f"细分类 id 映射机器走查＝{ret4}＝**{{human:1,orc:2,undead:3,nightelf:4,demon:5,creeps:8,"
      "commoner:9,critters:10,naga:11,other:7,unknown:7}}·未中→0（尾 and 0xfffffff9+7）**"
      "＝与 R320 既档 race 表（E-0250 增补二十七·0x6fb69fb8）**十名 id 全等机械断言**"
      "（唯一分叉＝unknown：既档表→0／本体检出→7·miss 同为 0·两编码并存注记）")
e8_4, e9_4, dw_4 = census(E4)
ok_internal4 = (0x6F6DEBA0 <= 0x6F6DEBD5 < E1END) and (E2 <= 0x6F6DEC35 < E2END)
check("D4e.caller", e8_4 == [0x6F6C5745, 0x6F6DEBD5, 0x6F6DEC35, 0x6F6E6965]
      and not e9_4 and not dw_4 and ok_internal4,
      "E8 直调恰 4 站＋E9 0＋dword 0＝{0x6f6c5745∈F1／0x6f6debd5∈E1(死)／0x6f6dec35∈E2(死)／"
      "0x6f6e6965∈F2}＝活面 callers＝F1/F2（与 E3 站位镜像对称·旗分流两支各挂一对）")

# ---------- D5 族谱补钉＝95B 分发模板族 4 实例＋27B 谓词层 ----------
emit("")
emit("[D5] 族谱补钉＝95B 分发模板族 4 实例（kind {1,3,0xd,0x22}）＋27B 谓词层三体")
F1, F1END = 0x6F6C5710, 0x6F6C576F
F2, F2END = 0x6F6E6930, 0x6F6E698F
seqf1 = dis_dump(F1, F1END, "D5.F1")
seqf2 = dis_dump(F2, F2END, "D5.F2")
rawf1 = rb(F1, 95)
rawf2 = rb(F2, 95)
difff = [i for i in range(95) if raw1f[i] != rawf1[i]]
realf = [i for i in difff if i == 0x22]
artf = [i for i in difff if any(lo <= i <= hi for lo, hi in rel_fields)]
check("D5a.twin_F1", (F1END - F1) == 95 and len(seqf1) == 30
      and difff == realf + artf and len(realf) == 1 and rawf1[0x22] == 0x0D
      and raw1f[0x22] == 0x01,
      f"F1 [0x6f6c5710,0x6f6c576f) 95B/30＝E1 同模板第三实例·字节差全落 {{kind imm8 @0x22 真差 "
      f"1→0x0d}}＋rel32 站址伪差＝**kind 0x0d 分发体（mnemonic/size 序列恒等）**")
check("D5b.twin_F2", (F2END - F2) == 95 and len(seqf2) == 30 and rawf2[0x22] == 0x22,
      "F2 [0x6f6e6930,0x6f6e698f) 95B/30＝同模板第四实例·kind 0x22·尾垫 1 cc（0x6f6e698f）"
      "＝四实例 kind 谱 {1,3,0xd,0x22}·E1/E2 死·F1/F2 活面见下")
e8f1, e9f1, dwf1 = census(F1)
e8f2, e9f2, dwf2 = census(F2)
check("D5c.f_census", e8f1 == [0x6F6D52C8] and not e9f1 and not dwf1
      and e8f2 == [0x6F6C9F57, 0x6F6D52E8, 0x6F6D5648] and not e9f2 and not dwf2,
      "F1 caller 恰 1 站 0x6f6d52c8∈IsCreeps(死)＝**F1 死码链**（唯一上游零引用·带界登记）｜"
      "F2 caller 恰 3 站 {0x6f6c9f57∈0x6f6c9f20 312B(死)／0x6f6d52e8∈IsCritters(死)／"
      "0x6f6d5648∈IsOther(活)}＝F2 活面经 IsOther 延伸（宿主区间包含机械断言）")
W1, W1END = 0x6F6D52C0, 0x6F6D52DB
W2, W2END = 0x6F6D52E0, 0x6F6D52FB
W3, W3END = 0x6F6D5640, 0x6F6D565B
dis_dump(W1, W1END, "D5.IsCreeps")
dis_dump(W2, W2END, "D5.IsCritters")
dis_dump(W3, W3END, "D5.IsOther")
badw = pins(W1, W1END, {
    0x6F6D52C3: ("push", "1"),                                # 旗=1→细分类 E4
    0x6F6D52C8: ("call", "0x6f6c5710"),                       # F1
    0x6F6D52CF: ("cmp", "eax, 8"),                            # ==8（creeps）
    0x6F6D52D2: ("sete", "cl"),
    0x6F6D52D8: ("ret", "4"),
}) + pins(W2, W2END, {
    0x6F6D52E3: ("push", "1"),
    0x6F6D52E8: ("call", "0x6f6e6930"),                       # F2
    0x6F6D52EF: ("cmp", "eax, 0xa"),                          # ==0xa（critters）
    0x6F6D52F8: ("ret", "4"),
}) + pins(W3, W3END, {
    0x6F6D5643: ("push", "0"),                                # 旗=0→粗分类 E3
    0x6F6D5648: ("call", "0x6f6e6930"),                       # F2
    0x6F6D564F: ("cmp", "eax, 7"),                            # ==7（other/粗分类非 playable）
    0x6F6D5658: ("ret", "4"),
})
check("D5d.wrappers", not badw,
      "27B 谓词层三体 pins 全符（27B/10×3·统一形 push ebp/旗→F 分发体/cmp id/sete→0/1/ret 4）＝"
      "IsCreeps(F1,E4,==8·死)／IsCritters(F2,E4,==0xa·死)／**IsOther(F2,E3,==7·活←E8 恰 2 站 "
      "{0x6f6c7aeb,0x6f6c7d6b}·0x6f6c7cf0 267B 宿主包含后者·前站宿主无 cc 界沿留）**"
      if not badw else "漂移站 " + hl(badw))
e8w1, e9w1, dww1 = census(W1)
e8w2, e9w2, dww2 = census(W2)
e8w3, e9w3, dww3 = census(W3)
check("D5e.wrapper_census", not e8w1 and not e9w1 and not dww1
      and not e8w2 and not e9w2 and not dww2
      and e8w3 == [0x6F6C7AEB, 0x6F6C7D6B] and not e9w3 and not dww3,
      "谓词层 census 机器断言＝IsCreeps/IsCritters 三通道零（死码候选）·IsOther 恰 2 站（活）"
      "＝27B 谓词模板逐实例死活并存（与 R198 分配/登记族同形）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R198 新增按需①「A 族界外三件 own-body」＝本刀全闭合：95B 间接比对对（FUN_6f6deba0 "
      "kind1＋FUN_6f6dec00 kind3·vt slot5 虚调取名→旗分流→cookie 尾·双死码候选）＋粗分类体 "
      "FUN_6f6dec60（266B/87·playable 四族原 id·余 7·未中 −1）＋细分类体 FUN_6f6ded70（309B/104·"
      "null→7·十一名 id 表与 E-0250 增补二十七既档 race 表十名全等·未中 0）＝**族外三件（实为"
      " A 族同名分类域的第二实现层）就此闭合**")
emit("  族谱补钉两笔＝①**95B 分发模板族 4 实例** {kind 1/3/0xd/0x22}·E1/E2 死＋F1 死码链（唯一 "
      "caller IsCreeps 死）＋F2 活面（经 IsOther←0x6f6c7 带两站延伸）＝模板实例死活并存第五批"
      "（R198 分配 8/12·登记 13/15 同形家族）②**27B 谓词层** {IsCreeps/IsCritters/IsOther}＝"
      "分类 id→布尔谓词包装·统一形 27B/10")
emit("  措辞精化一笔＝FUN_6f12070c＝**SStrCmpI**（R320 D7 既档正名·R198「strcmp thunk」与 R196 "
      "既档措辞精化候选·历史节原文不回改）＋race 域既档 join＝E-0250 增补二十七（WSIM-EV31' "
      "R320·表 0x6fb69fb8＋FUN_6f668de0 表驱动分类器 null→7）＋e0340 UpgradeData 带＝同域"
      "双实现并存（表驱动 vs 内联比对链）·本刀四体 own-body 零重证")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝E-0250 增补二十七（WSIM-EV31' R320·D6 FUN_6f668de0 null→7／D7 FUN_6f12070c="
     "SStrCmpI thunk／D8 表哨兵 [11]=0／D9 race 表 11 项／D2 upgdb race 槽 +0x18/+0x1c）＋e0340 "
     "增补二十一/二十二（FUN_6f681700/6f689700 UpgradeData 惰取链）＋e0099（cookie 尾 0x6f771125）"
     "＋R198 增补六十四（A 族三变体·桶节点布局·步进偏移寻址形）＋R194 增补六十（Storm!509/590 "
     "thunk 序号表）＝零重证")
emit("  沿留移交（第 200 轮起·按需域窗）＝②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形"
     "（e0302 桶表域窗承原样）③R194 沿留④条目记录 {+0xb8/+0xcc..+0xf8} 写方（写方域窗承原样）"
     "⑤R192 沿留①③–⑦承原样⑥R193 节沿留②–④承原样⑦R191 沿留②–⑤＋R190 沿留③–⑦〔6f6deb20 半"
     "已由 R198 闭合〕＋E-0229 承原样＋R197 新增按需 +0xb7 承原样＝新增按需＝①vt slot5 取名体"
     "（[eax+0x14] 虚调目标·kind {1,3,0xd,0x22} 语义＝名字变体域·vt 所在对象类属归类域窗）"
     "②IsOther 上游两站宿主（0x6f6c7aeb 宿主无 cc 界走查沿留＋0x6f6c7cf0 267B own-body·0x6f6c7 "
     "带）③0x6f6c9f20 312B own-body（F2 上游·死码候选既登记·体级按需）④E3/E4 与 FUN_6f668de0 "
     "表驱动分类器的消费面拓扑（race id 消费域·归其域窗）＝**R198 新增按需①就此闭合**·本刀落库"
     "即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R199 节「族外"
     "三件就此闭合」句核落库＝提交后收班")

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
