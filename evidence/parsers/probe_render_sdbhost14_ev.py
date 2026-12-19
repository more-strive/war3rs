# -*- coding: utf-8 -*-
"""RENDER-SDBHOST10-EV 续棒探针（render worldrender 线·第 214 轮＝R213 沿留①②④⑤闭合）：
R213 沿留①＝FUN_6f6ea760 144B/47＋FUN_6f6ea7f0 own-body 全 SEQ 转录＋caller 站宿主 FUN_6f6eb4b0/4e0
  43B/18 own-body（'delete' dtor 形＝**TSHashTable vtable slot+8 成员**〔dw join 0x6fa56fa0/0x6fa575b4〕
  ＝实例拆卸链活口非死码）；
**勘正一笔＝R213 §E2 FUN_6f6ea7f0 extent 196B/68＝缝合假界**（尾 ret@87f 无垫无缝直落 `8b d1` 非 55 系序言
  第二体＝walk 续走缝合·lesson 136/144 族）＝真界 [0x6f6ea7f0,0x6f6ea880) 144B/47＋新登记
  FUN_6f6ea880 [0x6f6ea880,0x6f6ea8b4) 52B/21（mov edx,ecx 形 [+8/0xc] 带摘挂核·内联姊妹形·三通道零死码候选）；
R213 沿留②＝T2/T3 caller 未定谳两站 0x6f6ed98b/0x6f6ed9cb 深化（兄弟站 0x6f6ed975/0x6f6ed9b5〔R211 D2/D1〕
  回扫同未解·大函数域写语境机器钉·维持未定谳）；
R213 沿留④＝funclet 四站 unwind stub 表项 own-body（10/11B·setup+jmp→thunk→T2/T3 链·**scope 表 dw join**
  0x6fb463c0/0x6fb463f4/0x6fb46480/0x6fb464b4＝EH 结构区活口）＋handler 四头 8b 54 24 复钉；
R213 沿留⑤＝**带对象类定谳＝TSHashTable<TexImageHash,HASHKEY_STRING>／TSHashTable<WEUWarningHash,HASHKEY_STRING>**
  （种子 vtable→COL sig 0→TD 名串机器走查·lesson 142·R213 TSExplicitList 读法精化＝其＝Storm free tag 桶阵元素类型名）；
R6＝ecb80/90 push0 7B thunk 对 own-body（call D2/D1 arg=0 分支·R210 惰建壳族近亲·三通道零死码候选）。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost14_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost14_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost14_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost14-ev.txt")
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


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    if expect is not None:
        check(f"{tag}.count", len(seq) == expect, f"{len(seq)} 条（期望 {expect}）")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def census_all(target):
    e8, e9, dw = [], [], []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va0 + i + 5 + rel == target:
                    (e8 if op == 0xE8 else e9).append(va0 + i)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dw.append(va0 + i)
    return e8, e9, dw


JCC_SET = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
           "js", "jns", "jo", "jno", "jp", "jnp")


def twin_real_rows(sa, sb):
    s0a, s0b = sa[0][0], sb[0][0]
    real = []
    for (a1, h1, m1, o1), (a2, h2, m2, o2) in zip(sa, sb):
        if h1 == h2 and m1 == m2 and o1 == o2 and (a1 - s0a) == (a2 - s0b):
            continue
        if m1 == m2 and m1 in JCC_SET and o1.startswith("0x") and o2.startswith("0x"):
            if (int(o1, 16) - a1) == (int(o2, 16) - a2):
                continue
        if m1 == m2 and m1 in ("call", "jmp") and o1 == o2:
            continue
        real.append((hex(a1), m1, o1, hex(a2), m2, o2))
    return real


# ---------- R1 FUN_6f6ea760 own-body [0x6f6ea760,0x6f6ea7f0) 144B＝体级闭合（R213 沿留①全 SEQ 转录） ----------
emit("")
emit("[R1] FUN_6f6ea760 own-body [0x6f6ea760,0x6f6ea7f0) 144B＝体级闭合（R213 沿留①全 SEQ 转录）")
emit("  FUN_6f6ea760 own-body 144B/47＝TSHashTable<TexImageHash> 实例析构体＝SEH（handler 0x6f931356）＋种子写 [esi]=0x6fa56f98＋push 1/[ebp-4]=1＋call D2(arg=1 摘挂)@0x6f6ea798→T2(ecx=[esi+0x14] 桶阵)@0x6f6ea7a0→S2(ecx=[esi+4])@0x6f6ea7a8＋[esi+8/0xc] 内联摘挂＋SEH 恢复裸 ret＝census E8 恰 1＝0x6f6eb4b6∈FUN_6f6eb4b0〔R213 既钉零漂移〕＝410/440/4b0/4e0 'delete' wrapper 族 caller")
seq_r1 = dis_dump(0x6f6ea760, 0x6f6ea7f0, "R1", expect=47)
body_r1 = rb(0x6f6ea760, 144)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "f4b7bc23f0a8cf90a61319d5630b789e346702863155080cc37419ec4f4eb8a5",
      hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（机器读）")
bad_r1 = pins(0x6f6ea760, 0x6f6ea7f0, {
    0x6f6ea760: ("push", "ebp"),
    0x6f6ea765: ("push", "0x6f931356"),
    0x6f6ea789: ("mov", "dword ptr [esi], 0x6fa56f98"),
    0x6f6ea798: ("call", "0x6f6ef750"),
    0x6f6ea7a0: ("call", "0x6f6ea310"),
    0x6f6ea7a8: ("call", "0x6f6ff140"),
    0x6f6ea7bd: ("jmp", "0x6f6ea7c7"),
    0x6f6ea7ef: ("ret", ""),
})
check("R1.pins", not bad_r1, "关键站钉值全符（8 站）")
e8_r1, e9_r1, dw_r1 = census_all(0x6f6ea760)
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (1, 0, 0)
      and [hex(x) for x in e8_r1] == ['0x6f6eb4b6'] and [hex(x) for x in e9_r1] == []
      and [hex(x) for x in dw_r1] == [],
      f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}")


# ---------- R2 FUN_6f6ea7f0 own-body 真界 [0x6f6ea7f0,0x6f6ea880) 144B＝体级闭合（勘正 R213 §E2 缝合假界） ----------
emit("")
emit("[R2] FUN_6f6ea7f0 own-body 真界 [0x6f6ea7f0,0x6f6ea880) 144B＝体级闭合（勘正 R213 §E2 缝合假界）")
emit("  FUN_6f6ea7f0 真界 144B/47＝B 带镜像（handler 0x6f931396＋种子 0x6fa575ac＋{D1@0x6f6ea828→T3@0x6f6ea830→S1@0x6f6ea838}）＝**勘正＝R213 §E2 extent 196B/68＝缝合假界**（尾 ret@87f 无垫·@880=8b d1 非 55 系序言第二体＝walk 续走缝合·S.correct 机器证据）＝真界两体 144B/47＋52B/21·历史节原文不回改")
seq_r2 = dis_dump(0x6f6ea7f0, 0x6f6ea880, "R2", expect=47)
body_r2 = rb(0x6f6ea7f0, 144)
check("R2.body_sha", hashlib.sha256(body_r2).hexdigest() == "a37015966c313518d5f7ed53d7846383dc3da8246a3169d573034ffa303f587d",
      hashlib.sha256(body_r2).hexdigest()[:16] + "…＝整流锚（机器读）")
bad_r2 = pins(0x6f6ea7f0, 0x6f6ea880, {
    0x6f6ea7f0: ("push", "ebp"),
    0x6f6ea7f5: ("push", "0x6f931396"),
    0x6f6ea819: ("mov", "dword ptr [esi], 0x6fa575ac"),
    0x6f6ea828: ("call", "0x6f6ef7e0"),
    0x6f6ea830: ("call", "0x6f6ea390"),
    0x6f6ea838: ("call", "0x6f6ff190"),
    0x6f6ea84d: ("jmp", "0x6f6ea857"),
    0x6f6ea87f: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（8 站）")
e8_r2, e9_r2, dw_r2 = census_all(0x6f6ea7f0)
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (1, 0, 0)
      and [hex(x) for x in e8_r2] == ['0x6f6eb4e6'] and [hex(x) for x in e9_r2] == []
      and [hex(x) for x in dw_r2] == [],
      f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")


# ---------- R3 FUN_6f6ea880 own-body [0x6f6ea880,0x6f6ea8b4) 52B＝体级闭合（勘正拆出体·新登记） ----------
emit("")
emit("[R3] FUN_6f6ea880 own-body [0x6f6ea880,0x6f6ea8b4) 52B＝体级闭合（勘正拆出体·新登记）")
emit("  FUN_6f6ea880 own-body 52B/21＝mov edx,ecx this 形 [+8/0xc] 双 dword 带摘挂核（{edx+0 基/edx+4 游标}→节点回挂→双 dword 清零→裸 ret）＝760/7f0 体内 [7ad..7df]/[83d..86f] 内联块姊妹形＝census 三通道零＝死码候选〔运行期判别归他机〕＝非 55 序言形（lesson 173 族）")
seq_r3 = dis_dump(0x6f6ea880, 0x6f6ea8b4, "R3", expect=21)
body_r3 = rb(0x6f6ea880, 52)
check("R3.body_sha", hashlib.sha256(body_r3).hexdigest() == "00e054df6742643f2285a5f4a1e3dfc8d4b4dea6823044e95456fa130b841612",
      hashlib.sha256(body_r3).hexdigest()[:16] + "…＝整流锚（机器读）")
bad_r3 = pins(0x6f6ea880, 0x6f6ea8b4, {
    0x6f6ea880: ("mov", "edx, ecx"),
    0x6f6ea892: ("jmp", "0x6f6ea89b"),
    0x6f6ea8b3: ("ret", ""),
})
check("R3.pins", not bad_r3, "关键站钉值全符（3 站）")
e8_r3, e9_r3, dw_r3 = census_all(0x6f6ea880)
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (0, 0, 0)
      and [hex(x) for x in e8_r3] == [] and [hex(x) for x in e9_r3] == []
      and [hex(x) for x in dw_r3] == [],
      f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")


# ---------- R4 FUN_6f6eb4b0 own-body [0x6f6eb4b0,0x6f6eb4db) 43B＝体级闭合（caller 站宿主·R213 沿留①） ----------
emit("")
emit("[R4] FUN_6f6eb4b0 own-body [0x6f6eb4b0,0x6f6eb4db) 43B＝体级闭合（caller 站宿主·R213 沿留①）")
emit("  FUN_6f6eb4b0 own-body 43B/18＝'delete' deleting-dtor 形（call 760@0x6f6eb4b6→test [ebp+8]&1＋esi→Storm!free(esi·tag 'delete'@0x6f950b70·−2·0)@0x6f6eb4cf→mov eax,esi ret 4）＝**TSHashTable vtable slot+8 成员（dw 恰 1 @0x6fa56fa0＝vt 基+8）＝实例拆卸链活口非死码**＝census E8 0/E9 0")
seq_r4 = dis_dump(0x6f6eb4b0, 0x6f6eb4db, "R4", expect=18)
body_r4 = rb(0x6f6eb4b0, 43)
check("R4.body_sha", hashlib.sha256(body_r4).hexdigest() == "7455e862dab9b19aa2520e26c4f69043057d450c3a012c569e58493f71e6d790",
      hashlib.sha256(body_r4).hexdigest()[:16] + "…＝整流锚（机器读）")
bad_r4 = pins(0x6f6eb4b0, 0x6f6eb4db, {
    0x6f6eb4b0: ("push", "ebp"),
    0x6f6eb4b6: ("call", "0x6f6ea760"),
    0x6f6eb4c9: ("push", "0x6f950b70"),
    0x6f6eb4cf: ("call", "0x6f1205ce"),
    0x6f6eb4d8: ("ret", "4"),
})
check("R4.pins", not bad_r4, "关键站钉值全符（5 站）")
e8_r4, e9_r4, dw_r4 = census_all(0x6f6eb4b0)
check("R4.census", (len(e8_r4), len(e9_r4), len(dw_r4)) == (0, 0, 1)
      and [hex(x) for x in e8_r4] == [] and [hex(x) for x in e9_r4] == []
      and [hex(x) for x in dw_r4] == ['0x6fa56fa0'],
      f"E8={len(e8_r4)}{hl(e8_r4)} E9={len(e9_r4)}{hl(e9_r4)} dw={len(dw_r4)}{hl(dw_r4)}")


# ---------- R5 FUN_6f6eb4e0 own-body [0x6f6eb4e0,0x6f6eb50b) 43B＝体级闭合（孪生·R213 沿留①） ----------
emit("")
emit("[R5] FUN_6f6eb4e0 own-body [0x6f6eb4e0,0x6f6eb50b) 43B＝体级闭合（孪生·R213 沿留①）")
emit("  FUN_6f6eb4e0 own-body 43B/18＝B 带孪生（call 7f0@0x6f6eb4e6＋'delete' free）＝**vt slot+8 成员（dw @0x6fa575b4）**＝S.twin 断言逐字节 diff 恰 {7,8,32}")
seq_r5 = dis_dump(0x6f6eb4e0, 0x6f6eb50b, "R5", expect=18)
body_r5 = rb(0x6f6eb4e0, 43)
check("R5.body_sha", hashlib.sha256(body_r5).hexdigest() == "d1aaf4ba6ba31d84ba03ed66b34a932e09f330b0575214e7dbd7175be8fa1568",
      hashlib.sha256(body_r5).hexdigest()[:16] + "…＝整流锚（机器读）")
bad_r5 = pins(0x6f6eb4e0, 0x6f6eb50b, {
    0x6f6eb4e0: ("push", "ebp"),
    0x6f6eb4e6: ("call", "0x6f6ea7f0"),
    0x6f6eb4f9: ("push", "0x6f950b70"),
    0x6f6eb4ff: ("call", "0x6f1205ce"),
    0x6f6eb508: ("ret", "4"),
})
check("R5.pins", not bad_r5, "关键站钉值全符（5 站）")
e8_r5, e9_r5, dw_r5 = census_all(0x6f6eb4e0)
check("R5.census", (len(e8_r5), len(e9_r5), len(dw_r5)) == (0, 0, 1)
      and [hex(x) for x in e8_r5] == [] and [hex(x) for x in e9_r5] == []
      and [hex(x) for x in dw_r5] == ['0x6fa575b4'],
      f"E8={len(e8_r5)}{hl(e8_r5)} E9={len(e9_r5)}{hl(e9_r5)} dw={len(dw_r5)}{hl(dw_r5)}")


# ---------- R6 ecb80/90 push0 7B thunk 对（R213 沿留族近邻发现·R210④ 惰建壳 join） ----------
emit("")
emit("[R6] 0x6f6ecb80/0x6f6ecb90 push0 8B thunk 对＝call D2/D1 arg=0 分支")
emit("  8B×2＝6a 00（push 0＝arg=0 分支＝每桶虚调〔R211〕）＋e8 rel32＋c3＝FUN_6f6ecb40/60 三 dword 清零 wrapper"
     "族的直调 thunk 近亲（R210④ 0x6f7013e0/0x6f6fe9d0 13B 惰建壳＝push0+mov ecx+call D 形对照）＝"
     "caller 三通道零＝死码候选〔运行期判别归他机〕")
b80, b90 = rb(0x6F6ECB80, 8), rb(0x6F6ECB90, 8)
rel80 = struct.unpack_from("<i", b80[3:7], 0)[0]
rel90 = struct.unpack_from("<i", b90[3:7], 0)[0]
e8_80, e9_80, dw_80 = census_all(0x6F6ECB80)
e8_90, e9_90, dw_90 = census_all(0x6F6ECB90)
check("R6.thunk80", b80[:2] == b"\x6a\x00" and b80[2] == 0xE8 and b80[7:8] == b"\xc3"
      and 0x6F6ECB87 + rel80 == 0x6F6EF750 and (len(e8_80), len(e9_80), len(dw_80)) == (0, 0, 0),
      "0x6f6ecb80 [80,88) 8B/3＝push 0; call 0f6ef750(D2); ret＝" + b80.hex() + "·census(0,0,0)")
check("R6.thunk90", b90[:2] == b"\x6a\x00" and b90[2] == 0xE8 and b90[7:8] == b"\xc3"
      and 0x6F6ECB97 + rel90 == 0x6F6EF7E0 and (len(e8_90), len(e9_90), len(dw_90)) == (0, 0, 0),
      "0x6f6ecb90 [90,98) 8B/3＝push 0; call 0f6ef7e0(D1); ret＝" + b90.hex() + "·census(0,0,0)＝80 孪生")

# ---------- R7 funclet 四站 unwind stub 表项（R213 沿留④闭合·scope 表 dw join） ----------
emit("")
emit("[R7] funclet 四站 unwind stub 表项 own-body＝setup+jmp→thunk→T2/T3 链")
emit("  项形＝`mov ecx,[ebp-0x10]; add ecx,N; jmp`（11B 父帧恢复形·实例拆卸链）×2＋"
     "`mov ecx,<带对象 imm>; jmp`（10B 静态带形）×2＝**scope 表 dw join**＝项址 dword 各恰 1 落 0x6fb463c0/"
     "0x6fb463f4/0x6fb46480/0x6fb464b4（EH 结构区·0x6fb461ec FuncInfo 同域〔R212④ join〕）＝异常清理路活口闭环；"
     "handler 四头复钉＝0x6f931356/0x6f931396/0x6f9314f4/0x6f931524 头字节全＝8b 54 24（S4 __ehhandler 形〔R212④〕）")
e351 = rb(0x6F93134B, 11)
e391 = rb(0x6F93138B, 11)
e4ef = rb(0x6F9314EA, 10)
e51f = rb(0x6F93151A, 10)
dw351 = census_all(0x6F93134B)
dw391 = census_all(0x6F93138B)
dw4ef = census_all(0x6F9314EA)
dw51f = census_all(0x6F93151A)
check("R7.e351", e351 == bytes.fromhex("8b4df083c114e9ba92dbff") and (len(dw351[2]), [hex(x) for x in dw351[2]]) == (1, ['0x6fb463c0'])
      and struct.unpack_from("<i", e351[-4:], 0)[0] + 0x6F931356 == 0x6F6EA610,
      "E351 [0x6f93134b,0x6f931356) 11B＝mov ecx,[ebp-0x10]; add ecx,0x14; jmp 0x6f6ea610（thunk→T2）＝"
      "scope dw @['0x6fb463c0']＝760 实例拆卸 funclet〔760 handler 0x6f931356 邻域〕")
check("R7.e391", e391 == bytes.fromhex("8b4df083c114e98a92dbff") and (len(dw391[2]), [hex(x) for x in dw391[2]]) == (1, ['0x6fb46480'])
      and struct.unpack_from("<i", e391[-4:], 0)[0] + 0x6F931396 == 0x6F6EA620,
      "E391 [0x6f93138b,0x6f931396) 11B＝mov ecx,[ebp-0x10]; add ecx,0x14; jmp 0x6f6ea620（thunk→T3）＝"
      "scope dw @['0x6fb46480']＝7f0 实例镜像")
check("R7.e4ef", e4ef == bytes.fromhex("b994dabe6fe91c91dbff") and (len(dw4ef[2]), [hex(x) for x in dw4ef[2]]) == (1, ['0x6fb463f4'])
      and struct.unpack_from("<i", e4ef[-4:], 0)[0] + 0x6F9314F4 == 0x6F6EA610,
      "E4ef [0x6f9314ea,0x6f9314f4) 10B＝mov ecx,0x6fbeda94; jmp 0x6f6ea610＝静态带形（A 带 da94＝T2 拆卸对象"
      "〔R213 ORCHA 站 0x6f94c66f 同带〕）＝scope dw @['0x6fb463f4']·前邻 jmp@0x6f9314e5→0x6f6e9e90（他族 callee·沿留）")
check("R7.e51f", e51f == bytes.fromhex("b944dbbe6fe9fc90dbff") and (len(dw51f[2]), [hex(x) for x in dw51f[2]]) == (1, ['0x6fb464b4'])
      and struct.unpack_from("<i", e51f[-4:], 0)[0] + 0x6F931524 == 0x6F6EA620,
      "E51f [0x6f93151a,0x6f931524) 10B＝mov ecx,0x6fbedb44; jmp 0x6f6ea620＝B 带 db44＝前邻 jmp@0x6f931515→0x6f6e9ed0")
h4 = [rb(x, 4) for x in (0x6F931356, 0x6F931396, 0x6F9314F4, 0x6F931524)]
check("R7.handlers", all(x == b"\x8b\x54\x24\x08" for x in h4),
      "handler 四头 8b 54 24 08＝mov edx,[esp+8] S4 __ehhandler 形〔R212④ join〕＝0x6f931356(760)/0x6f931396(7f0)/"
      "0x6f9314f4(ORCHA)/0x6f931524(ORCHB)")

# ---------- R8 ed98b/9cb 未定谳深化（沿留②维持·机器语境补钉） ----------
emit("")
emit("[R8] T2/T3 caller 未定谳两站 0x6f6ed98b/0x6f6ed9cb＝深化登记（未定谳维持）")
emit("  回扫三尺（0x4000/0x8000＋兄弟站 0x6f6ed975/0x6f6ed9b5〔R211 D2/D1〕同尺）全零命中＝四站同域大函数"
     "（域写语境 mov [esi+0x10],0/mov [esi+0x24],-1/call/mov [esi+0x14]＝构造/重置形 esi 对象）·"
     "兄弟等距 0x16（975 D2→98b T2｜9b5 D1→9cb T3＝A/B 带对大函数 twin 布局）＝宿主 own-body 归 0x6f6ed 域大函数窗沿留")
w98b = rb(0x6F6ED980, 20)
w9cb = rb(0x6F6ED9C0, 20)
r975 = struct.unpack_from("<i", rb(0x6F6ED976, 4), 0)[0]
r9b5 = struct.unpack_from("<i", rb(0x6F6ED9B6, 4), 0)[0]
r98b = struct.unpack_from("<i", rb(0x6F6ED98C, 4), 0)[0]
r9cb = struct.unpack_from("<i", rb(0x6F6ED9CC, 4), 0)[0]
check("R8.edwin", w98b == bytes.fromhex("00000000c74624ffffffffe880c9ffffc7461400") and w9cb == bytes.fromhex("00000000c74624ffffffffe8c0c9ffffc7461400")
      and 0x6F6ED97A + r975 == 0x6F6EF750 and 0x6F6ED9BA + r9b5 == 0x6F6EF7E0
      and 0x6F6ED990 + r98b == 0x6F6EA310 and 0x6F6ED9D0 + r9cb == 0x6F6EA390,
      "站窗机器钉＝975 call D2/98b call T2/9b5 call D1/9cb call T3 零漂移＋站窗字节恒等"
      "（mov [esi+0x24],-1→call→mov [esi+0x14] 开头＝" + w98b.hex()[:20] + "/" + w9cb.hex()[:20] + "）")

# ---------- S 勘正/vtable 走查/孪生对拍/join 复钉 ----------
emit("")
emit("[S] 勘正/vtable RTTI 走查（沿留⑤闭合）/孪生对拍/join 复钉")
check("S.correct.7f0", rb(0x6F6EA87F, 1) == b"\xc3" and rb(0x6F6EA880, 2) == b"\x8b\xd1"
      and len(seq_r3) == 21 and len(seq_r2) == 47,
      "勘正机器证据＝7f0 尾 ret@0x6f6ea87f 无垫·@0x6f6ea880＝8b d1（mov edx,ecx 非 55 系序言·lesson 173 族）"
      "＝[880,8b4) 独立成体 52B/21（R3）＝R213 §E2 extent 196B/68＝缝合假界勘正＝真界两体 144B/47＋52B/21"
      "·历史节原文不回改·影响面＝站 0x6f6ea830∈7f0 真域恒等（830<880）＋R213 真差 5 zip 47 行判定恒等＋"
      "R213 probe R6.7f0.body 断言＝缝合窗 sha 机器真值·属体语义勘正非读数错误")
v1 = struct.unpack_from("<I", rb(0x6FA56F98 - 4, 4), 0)[0]
sig1 = struct.unpack_from("<I", rb(v1, 4), 0)[0]
td1 = struct.unpack_from("<I", rb(v1 + 12, 4), 0)[0]
n1 = rb(td1 + 8, 96)
v2 = struct.unpack_from("<I", rb(0x6FA575AC - 4, 4), 0)[0]
sig2 = struct.unpack_from("<I", rb(v2, 4), 0)[0]
td2 = struct.unpack_from("<I", rb(v2 + 12, 4), 0)[0]
n2 = rb(td2 + 8, 96)
check("S.vtable.A", v1 == 0x6FACB624 and sig1 == 0 and td1 == 0x6FBB3664
      and n1.startswith(b".?AV?$TSHashTable@UTexImageHash@@VHASHKEY_"),
      "A 带对象类定谳＝种子 vtable 0x6fa56f98→COL 0x6facb624 sig 0→TD 0x6fbb3664→名串 "
      + n1[:52].decode("ascii", "replace") + "…")
check("S.vtable.B", v2 == 0x6FACB66C and sig2 == 0 and td2 == 0x6FBB36A0
      and n2.startswith(b".?AV?$TSHashTable@UWEUWarningHash@@VHASHKEY_"),
      "B 带对象类定谳＝0x6fa575ac→COL 0x6facb66c sig 0→TD 0x6fbb36a0→名串 "
      + n2[:52].decode("ascii", "replace") + "…")
emit("  沿留⑤闭合＝R213 §C「带域语义定谳＝TSExplicitList<…>」精化＝TSExplicitList＝Storm free tag＝T2/T3 释放的"
     "0xc 步长桶阵元素类型名＝带对象本体 vtable 实读＝TSHashTable<T,HASHKEY_STRING>（lesson 142 走查）＝"
     "**带对象类＝TSHashTable<TexImageHash,HASHKEY_STRING>／TSHashTable<WEUWarningHash,HASHKEY_STRING>**"
     "·历史节原文不回改·本节正引")
real_760 = twin_real_rows(seq_r1, seq_r2)
check("S.twin.760_7f0", real_760 == [
        ("0x6f6ea765", "push", "0x6f931356", "0x6f6ea7f5", "push", "0x6f931396"),
        ("0x6f6ea789", "mov", "dword ptr [esi], 0x6fa56f98", "0x6f6ea819", "mov", "dword ptr [esi], 0x6fa575ac"),
        ("0x6f6ea798", "call", "0x6f6ef750", "0x6f6ea828", "call", "0x6f6ef7e0"),
        ("0x6f6ea7a0", "call", "0x6f6ea310", "0x6f6ea830", "call", "0x6f6ea390"),
        ("0x6f6ea7a8", "call", "0x6f6ff140", "0x6f6ea838", "call", "0x6f6ff190")
    ],
      "760/7f0 真界孪生复钉＝真差恰 5（SEH scope＋种子＋call D2/D1＋call T2/T3＋call S2/S1）＝R213 §E2 判定恒等")
m4b0 = [i for i in range(43) if rb(0x6F6EB4B0, 43)[i] != rb(0x6F6EB4E0, 43)[i]]
check("S.twin.4b0_4e0", m4b0 == [7, 8, 32],
      "4b0/4e0 孪生＝逐字节 diff 恰 {7,8,32}＝两处 call rel32 站址位移差（call 760/7f0@+6·call free@+31）")
c410 = census_all(0x6F6EB410)
c440 = census_all(0x6F6EB440)
check("S.family.dead", tuple(map(len, c410)) == (0, 0, 0) and tuple(map(len, c440)) == (0, 0, 0),
      "FUN_6f6eb410/440 census 三通道全零复钉＝死码候选族同判（勘正 R213 §E3 410/440 未标死码候选＝族内精化注记）"
      "＋4b0/4e0 非死码（vt slot+8 成员）＝族内死活分野机器定谳")
sha_orcha = hashlib.sha256(rb(0x6F94C630, 168)).hexdigest()
sha_orchb = hashlib.sha256(rb(0x6F94C700, 168)).hexdigest()
d_orcha = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F94C674, 0x6F94C679))
d_orchb = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F94C744, 0x6F94C749))
check("S.orchjoin", sha_orcha == "08ab7c0628f5a3896f4fcb2bc726bfeebd64e3d23557e245958833beca23b943" and sha_orchb == "0f0e248d6e3f91dee9cee2903801e94508b8eb8fe06ff8e50682ffcf9bde1d65"
      and d_orcha.get(0x6F94C674) == ("call", "0x6f6ea310") and d_orchb.get(0x6F94C744) == ("call", "0x6f6ea390"),
      "R212 既钉复钉＝ORCHA/ORCHB extent sha 08ab7c06…/0f0e248d…零漂移＋T2/T3 站 call 目标零漂移")


# ---------- I 查库定谳与勘正 ----------
emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① FUN_6f6ea760/6f6ea7f0＝TSHashTable 实例析构体真界两件（SEH＋种子写＋{D2/D1(arg1 摘挂)→T2/T3"
     "([esi+0x14] 桶阵)→S2/S1([esi+4])＋[esi+8/0xc] 内联摘挂}·裸 ret）＝caller 站宿主 FUN_6f6eb4b0/4e0"
     "＝'delete' deleting-dtor 形＝**vt slot+8 成员（dw join 0x6fa56fa0/0x6fa575b4）＝实例拆卸链活口**")
emit("  ② 勘正一笔＝FUN_6f6ea7f0 缝合假界（R213 §E2）＝真界两体＋FUN_6f6ea880 新登记（mov edx,ecx 形"
     "[+8/0xc] 带摘挂核·三通道零死码候选·内联姊妹形〔760/7f0 体内 [7ad..7df]/[83d..86f] 同构块〕）")
emit("  ③ funclet 四站＝unwind stub 表项 own-body（10/11B setup+jmp→thunk→T2/T3）＝scope 表 dw join "
     "0x6fb46xxx EH 结构区＝异常清理路活口闭环（R213 沿留④闭合）＝handler 四头 8b 54 24 复钉")
emit("  ④ 带对象类定谳（R213 沿留⑤闭合）＝TSHashTable<TexImageHash/HASHKEY_STRING>×TSHashTable"
     "<WEUWarningHash,HASHKEY_STRING>＝R213 TSExplicitList 读法精化（free tag＝桶阵元素类型名）")
emit("  ⑤ 死码候选族扩员＝FUN_6f6ea880＋ecb80/90 push0 thunk 对（call D2/D1 arg=0·R210④ 惰建壳近亲）＋"
     "FUN_6f6eb410/440 复钉＝全三通道零·运行期判别归他机承原样")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R213 增补七十九（T1/T2/T3/ORCHA/ORCHB/containment 表供给源）＋R211 增补七十七（D1/D2/S1/S2"
     "族谱·975/9b5 站）＋R212④（S4 __ehhandler 形/FuncInfo 0x6fb461ec）＋R210④（惰建壳对）＋e0053 事实⑧"
     "（0f1205ce）＋sdbhost7 R28（种子站）＝零重证")
emit("  沿留移交（第 215 轮起·按需域窗）＝①0x6f6ed 大函数族（975 D2/98b T2/9b5 D1/9cb T3 四站宿主·0x8000+ "
     "域窗回扫零命中·大函数拆段刀〔lesson 138〕归后续域窗）②orch push 站宿主（0x6f017aea/0x6f017b1a·0x6f01 "
     "域·维持）③死码候选族运行期判别（FUN_6f6ea880/6f6eb410/440/ecb80/90＋ecb40/60·归他机）④stub 前邻 jmp "
     "callee 族（0x6f6e9e90/0x6f6e9ed0 own-body·0x6f931 stub 表数组全谱边界）⑤带域生命周期精化余项"
     "（TSHashTable 桶阵字段 [+0x14] 全形·按需）＝承原样＝R213 沿留③⑥＋R212 沿留②③④＋R211 沿留④＋R209 "
     "沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋"
     "E-0229＋R197 +0xb7＋R200 新增按需①④＝**R213 沿留①②④⑤就此闭合（⑥维持沿留）**·本刀落库即收班"
     "不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R214 节「R213 沿留①②④⑤就此闭合」句核落库＝提交后收班")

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

