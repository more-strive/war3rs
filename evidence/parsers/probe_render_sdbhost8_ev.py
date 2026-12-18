# -*- coding: utf-8 -*-
"""RENDER-SDBHOST8-EV 续棒探针（render worldrender 线·R208 沿留①②③＝第 209 轮）：
① FUN_6f7326e0 own-body 全走查＝SEQ 165 条全转录＋R208 读数复钉（473B·E8 恰 2·无缝分派块边界
0x6f73281c 前字节 75f25ec3·五 callee 站 join）；
② 零在档宿主/新 callee own-body 26 体（沿留②清单 31 件查库定谳 5 件引用即闭＝R44-R48 零漂移复钉）
③ 新 callee own-body 16 体（沿留③清单 17 件查库定谳 0x6f73ede0 引用即闭＝R49 零漂移复钉）。
查库先行＝49 址两形全库检索＋own-body extent 形精查；builder 自 recon_out.json 机械产出零手抄。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost8_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost8_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost8_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost8-ev.txt")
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


TARGET_SET = {0x6f0d08d0, 0x6f0d0960, 0x6f197830, 0x6f1a7240, 0x6f335e90, 0x6f6961c0, 0x6f6bfd30, 0x6f6cb5e0, 0x6f6cd2f0, 0x6f6d5300, 0x6f6ddd80, 0x6f6e90d0, 0x6f6e9510, 0x6f6ebd30, 0x6f6ecf00, 0x6f6edc20, 0x6f6edd30, 0x6f6ede80, 0x6f6efab0, 0x6f6f30c0, 0x6f6f3510, 0x6f6fe930, 0x6f701b70, 0x6f7020b0, 0x6f703b90, 0x6f7073e0, 0x6f7078b0, 0x6f707b40, 0x6f7082b0, 0x6f709ec0, 0x6f709f30, 0x6f7190a0, 0x6f7213c0, 0x6f7216e0, 0x6f72ef80, 0x6f7326e0, 0x6f746fd0, 0x6f754de0, 0x6f7554f0, 0x6f75c320, 0x6f75d630, 0x6f770450, 0x6f8d2a80, 0x6f912a80}

CEN = {t: ([], [], []) for t in TARGET_SET}


def census_batch():
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                dst = va0 + i + 5 + rel
                if dst in CEN:
                    (CEN[dst][0] if op == 0xE8 else CEN[dst][1]).append(va0 + i)
        for i in range(n - 4):
            v = struct.unpack_from("<I", blob, i)[0]
            if v in CEN:
                CEN[v][2].append(va0 + i)


census_batch()


emit("[R1] FUN_6f7326e0 own-body 全走查 [0x6f7326e0,0x6f7328b9) 473B＝渲染脏位开关分派宿主体"
     "（R208 沿留①·勘正⑥既钉真界·序言段＋域扫段＋32820 无缝分派尾段 [0x6f732820,0x6f7328b9)"
     "＋尾跳 0x6f745ac0〔R207 C15 join〕）")
seq_r1 = dis_dump(0x6F7326E0, 0x6F7328B9, "R1", expect=165)
body_r1 = rb(0x6F7326E0, 0x6F7328B9 - 0x6F7326E0)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "d5d8307081b574dd7d10295790dc1a2234e612a6311ef63d786836de8157d595",
              hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r1 = pins(0x6F7326E0, 0x6F7328B9, {
    0x6f7326e0: ("push", "ebp"),
    0x6f7327d0: ("call", "0x6f63e110"),
    0x6f7327e3: ("call", "0x6f154930"),
    0x6f732845: ("call", "0x6f721280"),
    0x6f73284a: ("cmp", "dword ptr [0x6fbed448], 0"),
    0x6f732855: ("call", "0x6f721700"),
    0x6f732868: ("call", "0x6f721240"),
    0x6f732872: ("cmp", "dword ptr [0x6fbed448], 0"),
    0x6f732888: ("call", "0x6f73d8b0"),
    0x6f7328b4: ("jmp", "0x6f745ac0"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（10 站）＝五 callee 站 join {0x6f732845→721280/0x6f732855→721700/0x6f732868→721240/0x6f732888→73d8b0/0x6f7328b4 尾跳→745ac0}＋首尾整流")
e8_r1, e9_r1, dw_r1 = CEN[0x6f7326e0]
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (2, 0, 0),
             f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}＝R208 host_census E8 恰 2 复钉")
pre = rb(0x6F73281C, 4)
check("R1.pre_bytes", pre.hex() == "75f25ec3", f"{pre.hex()}＝无缝分派块边界复钉（R208 R26）")

emit("")
emit("[R2] FUN_6f7073e0 own-body [0x6f7073e0,0x6f7076a7) 711B＝双 MetaDB 单例拆卸器（R208 D2 join＝双清零站 0x6f70766a/0x6f707684）")
seq_r2 = decode_win(0x6f7073e0, 0x6f7076a7)
check("R2.extent", len(seq_r2) == 193, f"{len(seq_r2)} 条（期望 193）·711B")
bsha_r2 = hashlib.sha256(rb(0x6f7073e0, 711)).hexdigest()
check("R2.body_sha", bsha_r2 == "87e3b654cf77dc60c11968feca677be2f0fc83d03cbddb3e3487405913f02d8d", bsha_r2[:16] + "…＝整流锚")
e8_r2, e9_r2, dw_r2 = CEN[0x6f7073e0]
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (1, 0, 0),
             f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")
bad_r2 = pins(0x6f7073e0, 0x6f7076a7, {
    0x6f7073e0: ("mov", "ecx, dword ptr [0x6fbed470]"),
    0x6f7073f0: ("mov", "dword ptr [0x6fbed470], 0"),
    0x6f7073fa: ("mov", "ecx, dword ptr [0x6fbed474]"),
    0x6f70740a: ("mov", "dword ptr [0x6fbed474], 0"),
    0x6f707414: ("mov", "ecx, dword ptr [0x6fbed478]"),
    0x6f707424: ("mov", "dword ptr [0x6fbed478], 0"),
    0x6f70742e: ("mov", "ecx, dword ptr [0x6fbed47c]"),
    0x6f70743e: ("mov", "dword ptr [0x6fbed47c], 0"),
    0x6f707448: ("mov", "ecx, dword ptr [0x6fbed480]"),
    0x6f707458: ("mov", "dword ptr [0x6fbed480], 0"),
    0x6f707462: ("mov", "ecx, dword ptr [0x6fbed484]"),
    0x6f7076a6: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（12 站）")

emit("")
emit("[R3] FUN_6f709f30 own-body [0x6f709f30,0x6f709f6c) 60B＝profile 带写方（e0321 既档＝[0x6fbed44c] 运行时配置单例初始化表 56 项 join）")
seq_r3 = decode_win(0x6f709f30, 0x6f709f6c)
check("R3.extent", len(seq_r3) == 18, f"{len(seq_r3)} 条（期望 18）·60B")
bsha_r3 = hashlib.sha256(rb(0x6f709f30, 60)).hexdigest()
check("R3.body_sha", bsha_r3 == "bb4c08771a7cf2957482943021035e0e501f7df377accbb29f94debd796a6b2b", bsha_r3[:16] + "…＝整流锚")
e8_r3, e9_r3, dw_r3 = CEN[0x6f709f30]
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (1, 1, 0),
             f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")
bad_r3 = pins(0x6f709f30, 0x6f709f6c, {
    0x6f709f30: ("push", "esi"),
    0x6f709f31: ("call", "0x6f18ae80"),
    0x6f709f36: ("mov", "dword ptr [0x6fbed44c], eax"),
    0x6f709f46: ("cmp", "dword ptr [0x6fbed448], 0"),
    0x6f709f55: ("call", "0x6f18b1d0"),
    0x6f709f5a: ("mov", "eax, dword ptr [0x6fbed44c]"),
    0x6f709f6b: ("ret", ""),
})
check("R3.pins", not bad_r3, "关键站钉值全符（7 站）")

emit("")
emit("[R4] FUN_6f709ec0 own-body [0x6f709ec0,0x6f709eda) 26B＝profile 带清零方（R208 D2 join 站 0x6f709ecf）")
seq_r4 = decode_win(0x6f709ec0, 0x6f709eda)
check("R4.extent", len(seq_r4) == 6, f"{len(seq_r4)} 条（期望 6）·26B")
bsha_r4 = hashlib.sha256(rb(0x6f709ec0, 26)).hexdigest()
check("R4.body_sha", bsha_r4 == "b9330d4825e044fd895fc9dc70d16ac2bc3f93f7a5b2c8540d6f8c73cb909f97", bsha_r4[:16] + "…＝整流锚")
e8_r4, e9_r4, dw_r4 = CEN[0x6f709ec0]
check("R4.census", (len(e8_r4), len(e9_r4), len(dw_r4)) == (2, 0, 0),
             f"E8={len(e8_r4)}{hl(e8_r4)} E9={len(e9_r4)}{hl(e9_r4)} dw={len(dw_r4)}{hl(dw_r4)}")
bad_r4 = pins(0x6f709ec0, 0x6f709eda, {
    0x6f709ec0: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6f709eca: ("call", "0x6f04f1a0"),
    0x6f709ecf: ("mov", "dword ptr [0x6fbed44c], 0"),
    0x6f709ed9: ("ret", ""),
})
check("R4.pins", not bad_r4, "关键站钉值全符（4 站）")

emit("")
emit("[R5] FUN_6f701b70 own-body [0x6f701b70,0x6f701ba1) 49B＝profile 带读者域（e0281/SDBHOST5 SEQ call 站 join·E8=12 广域读者）")
seq_r5 = decode_win(0x6f701b70, 0x6f701ba1)
check("R5.extent", len(seq_r5) == 20, f"{len(seq_r5)} 条（期望 20）·49B")
bsha_r5 = hashlib.sha256(rb(0x6f701b70, 49)).hexdigest()
check("R5.body_sha", bsha_r5 == "1ff940ed4f63c9fd04949bfe95bb9c1191539abd1e2a29c8888e99616b97aab5", bsha_r5[:16] + "…＝整流锚")
e8_r5, e9_r5, dw_r5 = CEN[0x6f701b70]
check("R5.census", (len(e8_r5), len(e9_r5), len(dw_r5)) == (12, 0, 0),
             f"E8={len(e8_r5)}{hl(e8_r5)} E9={len(e9_r5)}{hl(e9_r5)} dw={len(dw_r5)}{hl(dw_r5)}")
bad_r5 = pins(0x6f701b70, 0x6f701ba1, {
    0x6f701b70: ("push", "ebp"),
    0x6f701b76: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6f701b81: ("call", "0x6f18b240"),
    0x6f701b8d: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6f701b96: ("call", "0x6f18af20"),
    0x6f701b9e: ("ret", "4"),
})
check("R5.pins", not bad_r5, "关键站钉值全符（6 站）")

emit("")
emit("[R6] FUN_6f7020b0 own-body [0x6f7020b0,0x6f7020bf) 15B＝profile 带读者微壳（SDBHOST5 SEQ call 站 join）")
seq_r6 = decode_win(0x6f7020b0, 0x6f7020bf)
check("R6.extent", len(seq_r6) == 5, f"{len(seq_r6)} 条（期望 5）·15B")
bsha_r6 = hashlib.sha256(rb(0x6f7020b0, 15)).hexdigest()
check("R6.body_sha", bsha_r6 == "b30860b125b9cb66013c83ac5ab4a2645bee8a7065ca7a702cfe2052dff0822f", bsha_r6[:16] + "…＝整流锚")
e8_r6, e9_r6, dw_r6 = CEN[0x6f7020b0]
check("R6.census", (len(e8_r6), len(e9_r6), len(dw_r6)) == (6, 0, 0),
             f"E8={len(e8_r6)}{hl(e8_r6)} E9={len(e9_r6)}{hl(e9_r6)} dw={len(dw_r6)}{hl(dw_r6)}")
bad_r6 = pins(0x6f7020b0, 0x6f7020bf, {
    0x6f7020b0: ("push", "edx"),
    0x6f7020b3: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6f7020b9: ("call", "0x6f18afa0"),
    0x6f7020be: ("ret", ""),
})
check("R6.pins", not bad_r6, "关键站钉值全符（4 站）")

emit("")
emit("[R7] FUN_6f703b90 own-body [0x6f703b90,0x6f703c5f) 207B＝色表带域写读方（R208 D2 join＝[esi*4+0x6fbedac8] 变址）")
seq_r7 = decode_win(0x6f703b90, 0x6f703c5f)
check("R7.extent", len(seq_r7) == 68, f"{len(seq_r7)} 条（期望 68）·207B")
bsha_r7 = hashlib.sha256(rb(0x6f703b90, 207)).hexdigest()
check("R7.body_sha", bsha_r7 == "687f343bccec9a67fcc0b70f2b5a144e144dd51217650c05425d67c775c9420b", bsha_r7[:16] + "…＝整流锚")
e8_r7, e9_r7, dw_r7 = CEN[0x6f703b90]
check("R7.census", (len(e8_r7), len(e9_r7), len(dw_r7)) == (1, 0, 0),
             f"E8={len(e8_r7)}{hl(e8_r7)} E9={len(e9_r7)}{hl(e9_r7)} dw={len(dw_r7)}{hl(dw_r7)}")
bad_r7 = pins(0x6f703b90, 0x6f703c5f, {
    0x6f703b90: ("push", "ebp"),
    0x6f703ba9: ("cmp", "byte ptr [esi*4 + 0x6fbedacb], 0"),
    0x6f703bc1: ("call", "0x6f703c30"),
    0x6f703bd2: ("call", "0x6f6fe6d0"),
    0x6f703be9: ("call", "0x6f6ecf00"),
    0x6f703bf2: ("mov", "dword ptr [esi*4 + 0x6fbedac8], eax"),
    0x6f703bf9: ("mov", "byte ptr [esi*4 + 0x6fbedacb], 0xff"),
    0x6f703c01: ("call", "0x6f04f1a0"),
    0x6f703c07: ("mov", "ecx, dword ptr [esi*4 + 0x6fbedac8]"),
    0x6f703c25: ("call", "0x6f771125"),
    0x6f703c43: ("call", "0x6f324ad0"),
    0x6f703c5c: ("ret", "4"),
})
check("R7.pins", not bad_r7, "关键站钉值全符（12 站）")

emit("")
emit("[R8] FUN_6f7078b0 own-body [0x6f7078b0,0x6f707b3e) 654B＝CImVector 域宿主（R208 C15/C16 join＝c9f0/0d20d0/0deae0 caller）")
seq_r8 = decode_win(0x6f7078b0, 0x6f707b3e)
check("R8.extent", len(seq_r8) == 216, f"{len(seq_r8)} 条（期望 216）·654B")
bsha_r8 = hashlib.sha256(rb(0x6f7078b0, 654)).hexdigest()
check("R8.body_sha", bsha_r8 == "32dedcc9a5bbc9d24b298db78e5160e038b3bdea587e6c963319bb784e40ad55", bsha_r8[:16] + "…＝整流锚")
e8_r8, e9_r8, dw_r8 = CEN[0x6f7078b0]
check("R8.census", (len(e8_r8), len(e9_r8), len(dw_r8)) == (2, 0, 0),
             f"E8={len(e8_r8)}{hl(e8_r8)} E9={len(e9_r8)}{hl(e9_r8)} dw={len(dw_r8)}{hl(dw_r8)}")
bad_r8 = pins(0x6f7078b0, 0x6f707b3e, {
    0x6f7078b0: ("push", "ebp"),
    0x6f707900: ("call", "0x6f3ae8f0"),
    0x6f70793b: ("call", "0x6f14a300"),
    0x6f70795d: ("call", "0x6f14a300"),
    0x6f707981: ("mov", "ecx, 0x6fbeda60"),
    0x6f707987: ("call", "0x6f6fc9f0"),
    0x6f7079a9: ("push", "dword ptr [0x6fbeda68]"),
    0x6f7079b2: ("call", "0x6f0d20d0"),
    0x6f7079b7: ("mov", "eax, dword ptr [0x6fbeda68]"),
    0x6f7079d8: ("call", "0x6f14b180"),
    0x6f7079e8: ("call", "0x6f6ef4e0"),
    0x6f707b3b: ("ret", "0xc"),
})
check("R8.pins", not bad_r8, "关键站钉值全符（12 站）")

emit("")
emit("[R9] FUN_6f7190a0 own-body [0x6f7190a0,0x6f719179) 217B＝三基带读者域（R208 沿留②清单）")
seq_r9 = decode_win(0x6f7190a0, 0x6f719179)
check("R9.extent", len(seq_r9) == 82, f"{len(seq_r9)} 条（期望 82）·217B")
bsha_r9 = hashlib.sha256(rb(0x6f7190a0, 217)).hexdigest()
check("R9.body_sha", bsha_r9 == "2c2c9cf3b05aa48430ec89bebe145876bf9e396c656ca386ba2fee48ea581336", bsha_r9[:16] + "…＝整流锚")
e8_r9, e9_r9, dw_r9 = CEN[0x6f7190a0]
check("R9.census", (len(e8_r9), len(e9_r9), len(dw_r9)) == (0, 0, 0),
             f"E8={len(e8_r9)}{hl(e8_r9)} E9={len(e9_r9)}{hl(e9_r9)} dw={len(dw_r9)}{hl(dw_r9)}")
bad_r9 = pins(0x6f7190a0, 0x6f719179, {
    0x6f7190a0: ("mov", "ecx, dword ptr [ecx + 4]"),
    0x6f7190bf: ("call", "0x6f6d5740"),
    0x6f7190d5: ("call", "0x6f17a710"),
    0x6f7190de: ("mov", "ecx, 0x6fbedea8"),
    0x6f7190e6: ("call", "0x6f72bfd0"),
    0x6f719107: ("call", "0x6f6c8430"),
    0x6f71911b: ("call", "0x6f6c8330"),
    0x6f71912f: ("call", "0x6f6df090"),
    0x6f719143: ("call", "0x6f6c8310"),
    0x6f71914b: ("call", "0x6f6dde30"),
    0x6f71915b: ("call", "0x6f6c8280"),
    0x6f719178: ("ret", ""),
})
check("R9.pins", not bad_r9, "关键站钉值全符（12 站）")

emit("")
emit("[R10] FUN_6f770450 own-body [0x6f770450,0x6f77046e) 30B＝世界边界雾旗宿主带（R208 C10 caller 站 0x6f770468 归属体）")
seq_r10 = decode_win(0x6f770450, 0x6f77046e)
check("R10.extent", len(seq_r10) == 9, f"{len(seq_r10)} 条（期望 9）·30B")
bsha_r10 = hashlib.sha256(rb(0x6f770450, 30)).hexdigest()
check("R10.body_sha", bsha_r10 == "c52bc634dc905dee020c10eae2f4026b299b07602b6afb24c2ffb9751ad759dc", bsha_r10[:16] + "…＝整流锚")
e8_r10, e9_r10, dw_r10 = CEN[0x6f770450]
check("R10.census", (len(e8_r10), len(e9_r10), len(dw_r10)) == (0, 0, 0),
             f"E8={len(e8_r10)}{hl(e8_r10)} E9={len(e9_r10)}{hl(e9_r10)} dw={len(dw_r10)}{hl(dw_r10)}")
bad_r10 = pins(0x6f770450, 0x6f77046e, {
    0x6f770450: ("call", "0x6f771060"),
    0x6f770461: ("call", "0x6f771060"),
    0x6f770468: ("call", "0x6f73d8b0"),
    0x6f77046d: ("ret", ""),
})
check("R10.pins", not bad_r10, "关键站钉值全符（4 站）")

emit("")
emit("[R11] FUN_6f335e90 own-body [0x6f335e90,0x6f3361be) 814B＝装载域宿主（menu 域·e0124/e0264c 站级 join·E9=1）")
seq_r11 = decode_win(0x6f335e90, 0x6f3361be)
check("R11.extent", len(seq_r11) == 225, f"{len(seq_r11)} 条（期望 225）·814B")
bsha_r11 = hashlib.sha256(rb(0x6f335e90, 814)).hexdigest()
check("R11.body_sha", bsha_r11 == "f0b11e8197c2aeb43026758c14583358da5618dd2b19a588f2e6ca041dcadab4", bsha_r11[:16] + "…＝整流锚")
e8_r11, e9_r11, dw_r11 = CEN[0x6f335e90]
check("R11.census", (len(e8_r11), len(e9_r11), len(dw_r11)) == (0, 1, 0),
             f"E8={len(e8_r11)}{hl(e8_r11)} E9={len(e9_r11)}{hl(e9_r11)} dw={len(dw_r11)}{hl(dw_r11)}")
bad_r11 = pins(0x6f335e90, 0x6f3361be, {
    0x6f335e90: ("push", "ebp"),
    0x6f335ec3: ("call", "0x6f324120"),
    0x6f335ee9: ("call", "0x6f1205ce"),
    0x6f335eff: ("jmp", "0x6f335f0e"),
    0x6f335f07: ("call", "0x6f1352b0"),
    0x6f335f1f: ("call", "0x6f7716ba"),
    0x6f335f3a: ("call", "0x6f324ad0"),
    0x6f335f51: ("call", "0x6f1205d4"),
    0x6f335f6d: ("call", "0x6f6fe6d0"),
    0x6f335f97: ("call", "0x6f1205ce"),
    0x6f335fad: ("jmp", "0x6f335fbc"),
    0x6f3361bd: ("ret", ""),
})
check("R11.pins", not bad_r11, "关键站钉值全符（12 站）")

emit("")
emit("[R12] FUN_6f707b40 own-body [0x6f707b40,0x6f707bf5) 181B＝装载域宿主（R208 C12 join＝f0640 caller 0x6f707ba4）")
seq_r12 = decode_win(0x6f707b40, 0x6f707bf5)
check("R12.extent", len(seq_r12) == 56, f"{len(seq_r12)} 条（期望 56）·181B")
bsha_r12 = hashlib.sha256(rb(0x6f707b40, 181)).hexdigest()
check("R12.body_sha", bsha_r12 == "7e1daf80847725cb4e7188a5fdfa6e69b96b5c0ac0ae41c6c45f7f7d41d5fc07", bsha_r12[:16] + "…＝整流锚")
e8_r12, e9_r12, dw_r12 = CEN[0x6f707b40]
check("R12.census", (len(e8_r12), len(e9_r12), len(dw_r12)) == (2, 0, 0),
             f"E8={len(e8_r12)}{hl(e8_r12)} E9={len(e9_r12)}{hl(e9_r12)} dw={len(dw_r12)}{hl(dw_r12)}")
bad_r12 = pins(0x6f707b40, 0x6f707bf5, {
    0x6f707b40: ("push", "ebp"),
    0x6f707ba4: ("call", "0x6f6f0640"),
    0x6f707bb3: ("call", "0x6f148ae0"),
    0x6f707bb8: ("jmp", "0x6f707bcd"),
    0x6f707bc8: ("call", "0x6f7078b0"),
    0x6f707bde: ("call", "0x6f1205ce"),
    0x6f707bf2: ("ret", "4"),
})
check("R12.pins", not bad_r12, "关键站钉值全符（7 站）")

emit("")
emit("[R13] FUN_6f7082b0 own-body [0x6f7082b0,0x6f708455) 421B＝装载域宿主（R208 C16/C21 join＝d20d0/f0640 caller·尾后全 cc 真界佐证）")
seq_r13 = decode_win(0x6f7082b0, 0x6f708455)
check("R13.extent", len(seq_r13) == 110, f"{len(seq_r13)} 条（期望 110）·421B")
bsha_r13 = hashlib.sha256(rb(0x6f7082b0, 421)).hexdigest()
check("R13.body_sha", bsha_r13 == "2c8951e0c54d28b5a62b9c48dc8e2d57ad5b5fe939e1f684f1b9cdab73176751", bsha_r13[:16] + "…＝整流锚")
e8_r13, e9_r13, dw_r13 = CEN[0x6f7082b0]
check("R13.census", (len(e8_r13), len(e9_r13), len(dw_r13)) == (1, 0, 0),
             f"E8={len(e8_r13)}{hl(e8_r13)} E9={len(e9_r13)}{hl(e9_r13)} dw={len(dw_r13)}{hl(dw_r13)}")
bad_r13 = pins(0x6f7082b0, 0x6f708455, {
    0x6f7082b0: ("push", "ebp"),
    0x6f7082dd: ("cmp", "dword ptr [0x6fbed9f8], 0"),
    0x6f708305: ("jmp", "0x6f708321"),
    0x6f70830c: ("jmp", "0x6f708321"),
    0x6f708313: ("jmp", "0x6f708321"),
    0x6f70831a: ("jmp", "0x6f708321"),
    0x6f708334: ("call", "0x6f7020d0"),
    0x6f70838a: ("call", "0x6f6f0640"),
    0x6f7083ae: ("jmp", "0x6f70840c"),
    0x6f7083ba: ("lea", "ecx, [edi + 0x6fbeda10]"),
    0x6f7083c0: ("call", "0x6f0e05d0"),
    0x6f708451: ("xor", "dword ptr [eax + 0x6f], 0xffffffcc"),
})
check("R13.pins", not bad_r13, "关键站钉值全符（12 站）")

emit("")
emit("[R14] FUN_6f72ef80 own-body [0x6f72ef80,0x6f72eff8) 120B＝装载域宿主（R208 C24 join＝f0640 caller 0x6f72efe2）")
seq_r14 = decode_win(0x6f72ef80, 0x6f72eff8)
check("R14.extent", len(seq_r14) == 41, f"{len(seq_r14)} 条（期望 41）·120B")
bsha_r14 = hashlib.sha256(rb(0x6f72ef80, 120)).hexdigest()
check("R14.body_sha", bsha_r14 == "10ef53aafb2f01542f79f3eab9ca378293a3e1f4b177ca977d21e7991b0826c5", bsha_r14[:16] + "…＝整流锚")
e8_r14, e9_r14, dw_r14 = CEN[0x6f72ef80]
check("R14.census", (len(e8_r14), len(e9_r14), len(dw_r14)) == (2, 0, 0),
             f"E8={len(e8_r14)}{hl(e8_r14)} E9={len(e9_r14)}{hl(e9_r14)} dw={len(dw_r14)}{hl(dw_r14)}")
bad_r14 = pins(0x6f72ef80, 0x6f72eff8, {
    0x6f72ef80: ("push", "ebp"),
    0x6f72ef97: ("call", "0x6f702ac0"),
    0x6f72efb7: ("call", "0x6f6d0430"),
    0x6f72efc6: ("call", "0x6f771125"),
    0x6f72efe2: ("call", "0x6f6f0640"),
    0x6f72efed: ("call", "0x6f771125"),
    0x6f72eff5: ("ret", "8"),
})
check("R14.pins", not bad_r14, "关键站钉值全符（7 站）")

emit("")
emit("[R15] FUN_6f7554f0 own-body [0x6f7554f0,0x6f755605) 277B＝装载域宿主（R208 C24 join＝f0640 caller 0x6f755556·尾 jmp 体内合并板）")
seq_r15 = decode_win(0x6f7554f0, 0x6f755605)
check("R15.extent", len(seq_r15) == 81, f"{len(seq_r15)} 条（期望 81）·277B")
bsha_r15 = hashlib.sha256(rb(0x6f7554f0, 277)).hexdigest()
check("R15.body_sha", bsha_r15 == "a6a6a24ade24811dac5c881c05e9d918800b474f4906d031c8df70802f6ead38", bsha_r15[:16] + "…＝整流锚")
e8_r15, e9_r15, dw_r15 = CEN[0x6f7554f0]
check("R15.census", (len(e8_r15), len(e9_r15), len(dw_r15)) == (3, 0, 0),
             f"E8={len(e8_r15)}{hl(e8_r15)} E9={len(e9_r15)}{hl(e9_r15)} dw={len(dw_r15)}{hl(dw_r15)}")
bad_r15 = pins(0x6f7554f0, 0x6f755605, {
    0x6f7554f0: ("push", "ebp"),
    0x6f755556: ("call", "0x6f6f0640"),
    0x6f755572: ("call", "0x6f7029a0"),
    0x6f755577: ("jmp", "0x6f7555b2"),
    0x6f7555cf: ("call", "0x6f771125"),
    0x6f7555e4: ("jmp", "0x6f7555ac"),
    0x6f7555fe: ("call", "0x6f0e05d0"),
    0x6f755603: ("jmp", "0x6f7555b2"),
})
check("R15.pins", not bad_r15, "关键站钉值全符（8 站）")

emit("")
emit("[R16] FUN_6f6e90d0 own-body [0x6f6e90d0,0x6f6e92a2) 466B＝装载域宿主（e0212 伪码头段摘录 join·R208 C24 caller 0x6f6e9266）")
seq_r16 = decode_win(0x6f6e90d0, 0x6f6e92a2)
check("R16.extent", len(seq_r16) == 134, f"{len(seq_r16)} 条（期望 134）·466B")
bsha_r16 = hashlib.sha256(rb(0x6f6e90d0, 466)).hexdigest()
check("R16.body_sha", bsha_r16 == "733ae874156c5c1502f29f456cc89167cee2a10396b8b825a9c0bbdd37d5282a", bsha_r16[:16] + "…＝整流锚")
e8_r16, e9_r16, dw_r16 = CEN[0x6f6e90d0]
check("R16.census", (len(e8_r16), len(e9_r16), len(dw_r16)) == (2, 0, 0),
             f"E8={len(e8_r16)}{hl(e8_r16)} E9={len(e9_r16)}{hl(e9_r16)} dw={len(dw_r16)}{hl(dw_r16)}")
bad_r16 = pins(0x6f6e90d0, 0x6f6e92a2, {
    0x6f6e90d0: ("push", "ebp"),
    0x6f6e9156: ("call", "0x6f120634"),
    0x6f6e9162: ("call", "0x6f1206e2"),
    0x6f6e9184: ("jmp", "0x6f6e918e"),
    0x6f6e919f: ("call", "0x6f1206e2"),
    0x6f6e91ac: ("call", "0x6f120634"),
    0x6f6e91c3: ("call", "0x6f6fe6d0"),
    0x6f6e91ca: ("jmp", "0x6f6e9282"),
    0x6f6e91dc: ("call", "0x6f120634"),
    0x6f6e91e8: ("call", "0x6f1206e2"),
    0x6f6e9204: ("jmp", "0x6f6e920e"),
    0x6f6e929f: ("ret", "8"),
})
check("R16.pins", not bad_r16, "关键站钉值全符（12 站）")

emit("")
emit("[R17] FUN_6f6edc20 own-body [0x6f6edc20,0x6f6edd27) 263B＝像装域宿主（R208 C16 join＝d20d0 caller 0x6f6edcdd）")
seq_r17 = decode_win(0x6f6edc20, 0x6f6edd27)
check("R17.extent", len(seq_r17) == 71, f"{len(seq_r17)} 条（期望 71）·263B")
bsha_r17 = hashlib.sha256(rb(0x6f6edc20, 263)).hexdigest()
check("R17.body_sha", bsha_r17 == "2129a8266d5c9582afe586f1b7b3e4708ac2d50b953e50807f891d782a6d5944", bsha_r17[:16] + "…＝整流锚")
e8_r17, e9_r17, dw_r17 = CEN[0x6f6edc20]
check("R17.census", (len(e8_r17), len(e9_r17), len(dw_r17)) == (0, 0, 0),
             f"E8={len(e8_r17)}{hl(e8_r17)} E9={len(e9_r17)}{hl(e9_r17)} dw={len(dw_r17)}{hl(dw_r17)}")
bad_r17 = pins(0x6f6edc20, 0x6f6edd27, {
    0x6f6edc20: ("push", "ebp"),
    0x6f6edca6: ("call", "0x6f6f0640"),
    0x6f6edcdd: ("call", "0x6f0d20d0"),
    0x6f6edcf2: ("call", "0x6f14fd80"),
    0x6f6edd05: ("call", "0x6f1205ce"),
    0x6f6edd1c: ("call", "0x6f771125"),
    0x6f6edd24: ("ret", "4"),
})
check("R17.pins", not bad_r17, "关键站钉值全符（7 站）")

emit("")
emit("[R18] FUN_6f6edd30 own-body [0x6f6edd30,0x6f6ede7b) 331B＝像装域宿主（R208 C16/C25 join＝d20d0 caller＋704e90 三连发）")
seq_r18 = decode_win(0x6f6edd30, 0x6f6ede7b)
check("R18.extent", len(seq_r18) == 87, f"{len(seq_r18)} 条（期望 87）·331B")
bsha_r18 = hashlib.sha256(rb(0x6f6edd30, 331)).hexdigest()
check("R18.body_sha", bsha_r18 == "23c2ab539563df452192f219ca6140ccf318fbdaa0994a1f155bad3e10cfc6fb", bsha_r18[:16] + "…＝整流锚")
e8_r18, e9_r18, dw_r18 = CEN[0x6f6edd30]
check("R18.census", (len(e8_r18), len(e9_r18), len(dw_r18)) == (0, 0, 0),
             f"E8={len(e8_r18)}{hl(e8_r18)} E9={len(e9_r18)}{hl(e9_r18)} dw={len(dw_r18)}{hl(dw_r18)}")
bad_r18 = pins(0x6f6edd30, 0x6f6ede7b, {
    0x6f6edd30: ("push", "ebp"),
    0x6f6eddb7: ("call", "0x6f6f0640"),
    0x6f6eddee: ("call", "0x6f0d20d0"),
    0x6f6eddf3: ("jmp", "0x6f6ede35"),
    0x6f6eddf7: ("jmp", "0x6f6ede00"),
    0x6f6ede08: ("call", "0x6f704e90"),
    0x6f6ede14: ("call", "0x6f704e90"),
    0x6f6ede20: ("call", "0x6f704e90"),
    0x6f6ede45: ("call", "0x6f14f3b0"),
    0x6f6ede58: ("call", "0x6f1205ce"),
    0x6f6ede70: ("call", "0x6f771125"),
    0x6f6ede78: ("ret", "4"),
})
check("R18.pins", not bad_r18, "关键站钉值全符（12 站）")

emit("")
emit("[R19] FUN_6f6ede80 own-body [0x6f6ede80,0x6f6edfe9) 361B＝像装域宿主（R208 C16 join＝d20d0 caller 0x6f6edf5d）")
seq_r19 = decode_win(0x6f6ede80, 0x6f6edfe9)
check("R19.extent", len(seq_r19) == 103, f"{len(seq_r19)} 条（期望 103）·361B")
bsha_r19 = hashlib.sha256(rb(0x6f6ede80, 361)).hexdigest()
check("R19.body_sha", bsha_r19 == "ec0b1962a0a5b5b1f256f52f51b75935e53d3462a6cd68046b876557dfae4e75", bsha_r19[:16] + "…＝整流锚")
e8_r19, e9_r19, dw_r19 = CEN[0x6f6ede80]
check("R19.census", (len(e8_r19), len(e9_r19), len(dw_r19)) == (0, 0, 0),
             f"E8={len(e8_r19)}{hl(e8_r19)} E9={len(e9_r19)}{hl(e9_r19)} dw={len(dw_r19)}{hl(dw_r19)}")
bad_r19 = pins(0x6f6ede80, 0x6f6edfe9, {
    0x6f6ede80: ("push", "ebp"),
    0x6f6edf14: ("call", "0x6f6f0640"),
    0x6f6edf5d: ("call", "0x6f0d20d0"),
    0x6f6edfb3: ("call", "0x6f14fe50"),
    0x6f6edfc6: ("call", "0x6f1205ce"),
    0x6f6edfde: ("call", "0x6f771125"),
    0x6f6edfe6: ("ret", "8"),
})
check("R19.pins", not bad_r19, "关键站钉值全符（7 站）")

emit("")
emit("[R20] FUN_6f6e9510 own-body [0x6f6e9510,0x6f6e956d) 93B＝装载域宿主（R208 C17/C18 join＝70a180/197890 caller）")
seq_r20 = decode_win(0x6f6e9510, 0x6f6e956d)
check("R20.extent", len(seq_r20) == 35, f"{len(seq_r20)} 条（期望 35）·93B")
bsha_r20 = hashlib.sha256(rb(0x6f6e9510, 93)).hexdigest()
check("R20.body_sha", bsha_r20 == "68193adec0f87b8729612f33e66204d45aa491ed6b2eab77f2f3ee987641d2cc", bsha_r20[:16] + "…＝整流锚")
e8_r20, e9_r20, dw_r20 = CEN[0x6f6e9510]
check("R20.census", (len(e8_r20), len(e9_r20), len(dw_r20)) == (0, 0, 0),
             f"E8={len(e8_r20)}{hl(e8_r20)} E9={len(e9_r20)}{hl(e9_r20)} dw={len(dw_r20)}{hl(dw_r20)}")
bad_r20 = pins(0x6f6e9510, 0x6f6e956d, {
    0x6f6e9510: ("push", "ebp"),
    0x6f6e9539: ("call", "0x6f70a180"),
    0x6f6e955e: ("call", "0x6f197890"),
    0x6f6e956a: ("ret", "8"),
})
check("R20.pins", not bad_r20, "关键站钉值全符（4 站）")

emit("")
emit("[R21] FUN_6f6ecf00 own-body [0x6f6ecf00,0x6f6ed0d2) 466B＝装载域宿主（R208 C14/C17/C18/C19 join＝f0640/70a180/197890/197ab0 caller）")
seq_r21 = decode_win(0x6f6ecf00, 0x6f6ed0d2)
check("R21.extent", len(seq_r21) == 150, f"{len(seq_r21)} 条（期望 150）·466B")
bsha_r21 = hashlib.sha256(rb(0x6f6ecf00, 466)).hexdigest()
check("R21.body_sha", bsha_r21 == "36d99e264048bc414dc5fb329fef8326158455744ca498a08f2390f92d40a397", bsha_r21[:16] + "…＝整流锚")
e8_r21, e9_r21, dw_r21 = CEN[0x6f6ecf00]
check("R21.census", (len(e8_r21), len(e9_r21), len(dw_r21)) == (5, 0, 0),
             f"E8={len(e8_r21)}{hl(e8_r21)} E9={len(e9_r21)}{hl(e9_r21)} dw={len(dw_r21)}{hl(dw_r21)}")
bad_r21 = pins(0x6f6ecf00, 0x6f6ed0d2, {
    0x6f6ecf00: ("push", "ebp"),
    0x6f6ecf50: ("call", "0x6f70a180"),
    0x6f6ecf55: ("jmp", "0x6f6ecf72"),
    0x6f6ecf6d: ("call", "0x6f197890"),
    0x6f6ecfab: ("call", "0x6f7712e0"),
    0x6f6ecfbd: ("call", "0x6f7712e0"),
    0x6f6ecfe9: ("call", "0x6f7712e0"),
    0x6f6ecffb: ("call", "0x6f7712e0"),
    0x6f6ed003: ("jmp", "0x6f6ed013"),
    0x6f6ed09b: ("jmp", "0x6f6ed0a7"),
    0x6f6ed0b7: ("call", "0x6f197ab0"),
    0x6f6ed0cf: ("ret", "8"),
})
check("R21.pins", not bad_r21, "关键站钉值全符（12 站）")

emit("")
emit("[R22] FUN_6f6fe930 own-body [0x6f6fe930,0x6f6fe9c7) 151B＝装载域宿主（e0134 Q3 tile_dim join·R208 C17/C18/C19 caller）")
seq_r22 = decode_win(0x6f6fe930, 0x6f6fe9c7)
check("R22.extent", len(seq_r22) == 60, f"{len(seq_r22)} 条（期望 60）·151B")
bsha_r22 = hashlib.sha256(rb(0x6f6fe930, 151)).hexdigest()
check("R22.body_sha", bsha_r22 == "27c52d1065d97ffea73b80e8866842e52cdd56f8cf505a79ebb4554876ca8311", bsha_r22[:16] + "…＝整流锚")
e8_r22, e9_r22, dw_r22 = CEN[0x6f6fe930]
check("R22.census", (len(e8_r22), len(e9_r22), len(dw_r22)) == (6, 0, 0),
             f"E8={len(e8_r22)}{hl(e8_r22)} E9={len(e9_r22)}{hl(e9_r22)} dw={len(dw_r22)}{hl(dw_r22)}")
bad_r22 = pins(0x6f6fe930, 0x6f6fe9c7, {
    0x6f6fe930: ("push", "ebp"),
    0x6f6fe943: ("call", "0x6f197800"),
    0x6f6fe982: ("call", "0x6f70a180"),
    0x6f6fe987: ("jmp", "0x6f6fe99c"),
    0x6f6fe997: ("call", "0x6f197890"),
    0x6f6fe9ba: ("call", "0x6f197ab0"),
    0x6f6fe9c4: ("ret", "4"),
})
check("R22.pins", not bad_r22, "关键站钉值全符（7 站）")

emit("")
emit("[R23] FUN_6f6d5300 own-body [0x6f6d5300,0x6f6d5366) 102B＝自定义表查址带（e0340 ④ join 域·dw=4 场）")
seq_r23 = decode_win(0x6f6d5300, 0x6f6d5366)
check("R23.extent", len(seq_r23) == 47, f"{len(seq_r23)} 条（期望 47）·102B")
bsha_r23 = hashlib.sha256(rb(0x6f6d5300, 102)).hexdigest()
check("R23.body_sha", bsha_r23 == "6d433053aa4e798b32aafe7b78ec937a53e50abc1b62ca4c6385024b3fef35a4", bsha_r23[:16] + "…＝整流锚")
e8_r23, e9_r23, dw_r23 = CEN[0x6f6d5300]
check("R23.census", (len(e8_r23), len(e9_r23), len(dw_r23)) == (1, 0, 4),
             f"E8={len(e8_r23)}{hl(e8_r23)} E9={len(e9_r23)}{hl(e9_r23)} dw={len(dw_r23)}{hl(dw_r23)}")
bad_r23 = pins(0x6f6d5300, 0x6f6d5366, {
    0x6f6d5300: ("push", "ebp"),
    0x6f6d530d: ("call", "0x6f6d5740"),
    0x6f6d533f: ("call", "0x6f6c9dd0"),
    0x6f6d5363: ("ret", "4"),
})
check("R23.pins", not bad_r23, "关键站钉值全符（4 站）")

emit("")
emit("[R24] FUN_6f6ddd80 own-body [0x6f6ddd80,0x6f6dddbe) 62B＝键查带宿主（R208 C2 caller 0x6f6ddd94）")
seq_r24 = decode_win(0x6f6ddd80, 0x6f6dddbe)
check("R24.extent", len(seq_r24) == 29, f"{len(seq_r24)} 条（期望 29）·62B")
bsha_r24 = hashlib.sha256(rb(0x6f6ddd80, 62)).hexdigest()
check("R24.body_sha", bsha_r24 == "44a33c485acc0347101ce4ea65f63aa33fe93d503850896d0c36f68307e61910", bsha_r24[:16] + "…＝整流锚")
e8_r24, e9_r24, dw_r24 = CEN[0x6f6ddd80]
check("R24.census", (len(e8_r24), len(e9_r24), len(dw_r24)) == (6, 0, 0),
             f"E8={len(e8_r24)}{hl(e8_r24)} E9={len(e9_r24)}{hl(e9_r24)} dw={len(dw_r24)}{hl(dw_r24)}")
bad_r24 = pins(0x6f6ddd80, 0x6f6dddbe, {
    0x6f6ddd80: ("push", "ebp"),
    0x6f6ddd94: ("call", "0x6f6c9dd0"),
    0x6f6dddad: ("call", "0x6f6d0090"),
    0x6f6dddbb: ("ret", "8"),
})
check("R24.pins", not bad_r24, "关键站钉值全符（4 站）")

emit("")
emit("[R25] FUN_6f6cd2f0 own-body [0x6f6cd2f0,0x6f6cd471) 385B＝id 查族带宿主（R208 C2 caller 双站 0x6f6cd404/0x6f6cd416·e0281 join）")
seq_r25 = decode_win(0x6f6cd2f0, 0x6f6cd471)
check("R25.extent", len(seq_r25) == 143, f"{len(seq_r25)} 条（期望 143）·385B")
bsha_r25 = hashlib.sha256(rb(0x6f6cd2f0, 385)).hexdigest()
check("R25.body_sha", bsha_r25 == "b19496321612aa134fa707297901957763167fc39d700a3c39c7af344089061b", bsha_r25[:16] + "…＝整流锚")
e8_r25, e9_r25, dw_r25 = CEN[0x6f6cd2f0]
check("R25.census", (len(e8_r25), len(e9_r25), len(dw_r25)) == (1, 0, 0),
             f"E8={len(e8_r25)}{hl(e8_r25)} E9={len(e9_r25)}{hl(e9_r25)} dw={len(dw_r25)}{hl(dw_r25)}")
bad_r25 = pins(0x6f6cd2f0, 0x6f6cd471, {
    0x6f6cd2f0: ("push", "ebp"),
    0x6f6cd324: ("call", "0x6f6c8d00"),
    0x6f6cd345: ("jmp", "0x6f6cd357"),
    0x6f6cd34b: ("jmp", "0x6f6cd357"),
    0x6f6cd351: ("jmp", "0x6f6cd357"),
    0x6f6cd35e: ("call", "0x6f6e8330"),
    0x6f6cd36f: ("call", "0x6f6e8330"),
    0x6f6cd37e: ("call", "0x6f6e8330"),
    0x6f6cd3a6: ("call", "0x6f6e8180"),
    0x6f6cd3c9: ("call", "0x6f6e8180"),
    0x6f6cd3db: ("jmp", "0x6f6cd3e0"),
    0x6f6cd46e: ("ret", "4"),
})
check("R25.pins", not bad_r25, "关键站钉值全符（12 站）")

emit("")
emit("[R26] FUN_6f6961c0 own-body [0x6f6961c0,0x6f696215) 85B＝键查带宿主（R208 C2 caller 0x6f6961e4）")
seq_r26 = decode_win(0x6f6961c0, 0x6f696215)
check("R26.extent", len(seq_r26) == 39, f"{len(seq_r26)} 条（期望 39）·85B")
bsha_r26 = hashlib.sha256(rb(0x6f6961c0, 85)).hexdigest()
check("R26.body_sha", bsha_r26 == "fd0062151a12e242eb4e3655d93f45749f492e1f42586070ad0641da3040ad4b", bsha_r26[:16] + "…＝整流锚")
e8_r26, e9_r26, dw_r26 = CEN[0x6f6961c0]
check("R26.census", (len(e8_r26), len(e9_r26), len(dw_r26)) == (13, 0, 0),
             f"E8={len(e8_r26)}{hl(e8_r26)} E9={len(e9_r26)}{hl(e9_r26)} dw={len(dw_r26)}{hl(dw_r26)}")
bad_r26 = pins(0x6f6961c0, 0x6f696215, {
    0x6f6961c0: ("push", "ebp"),
    0x6f6961d7: ("call", "0x6f6c8d20"),
    0x6f6961e4: ("call", "0x6f6c9dd0"),
    0x6f696202: ("call", "0x6f6ddbc0"),
    0x6f696212: ("ret", "8"),
})
check("R26.pins", not bad_r26, "关键站钉值全符（5 站）")

emit("")
emit("[R27] FUN_6f8d2a80 own-body [0x6f8d2a80,0x6f8d2aac) 44B＝EH funclet 宿主（R208 R7d dw 场 0x6f8d2a87＝push 0x6f73e850 桶链原语为 EH 回调·尾跳 0x6f771234 __CxxFrameHandler3 thunk〔e0278 R542 join〕）")
seq_r27 = decode_win(0x6f8d2a80, 0x6f8d2aac)
check("R27.extent", len(seq_r27) == 14, f"{len(seq_r27)} 条（期望 14）·44B")
bsha_r27 = hashlib.sha256(rb(0x6f8d2a80, 44)).hexdigest()
check("R27.body_sha", bsha_r27 == "cb54535b0b60fe8d8a6607f948bcd9b4dde984b43807f6718293a0f1c0a38c4a", bsha_r27[:16] + "…＝整流锚")
e8_r27, e9_r27, dw_r27 = CEN[0x6f8d2a80]
check("R27.census", (len(e8_r27), len(e9_r27), len(dw_r27)) == (0, 0, 1),
             f"E8={len(e8_r27)}{hl(e8_r27)} E9={len(e9_r27)}{hl(e9_r27)} dw={len(dw_r27)}{hl(dw_r27)}")
bad_r27 = pins(0x6f8d2a80, 0x6f8d2aac, {
    0x6f8d2a80: ("mov", "eax, dword ptr [ebp - 0x10]"),
    0x6f8d2a88: ("call", "0x6f019a00"),
    0x6f8d2a9d: ("call", "0x6f771125"),
    0x6f8d2aa7: ("jmp", "0x6f771234"),
})
check("R27.pins", not bad_r27, "关键站钉值全符（4 站）")

emit("")
emit("[R28] FUN_6f912a80 own-body [0x6f912a80,0x6f912aac) 44B＝EH funclet 宿主孪生（R208 R7d dw 场 0x6f912a87·同 A26 形）")
seq_r28 = decode_win(0x6f912a80, 0x6f912aac)
check("R28.extent", len(seq_r28) == 14, f"{len(seq_r28)} 条（期望 14）·44B")
bsha_r28 = hashlib.sha256(rb(0x6f912a80, 44)).hexdigest()
check("R28.body_sha", bsha_r28 == "2565674542ea61421d9c9dc07528b679558ac2c146ba924d2b785cca9a0468bf", bsha_r28[:16] + "…＝整流锚")
e8_r28, e9_r28, dw_r28 = CEN[0x6f912a80]
check("R28.census", (len(e8_r28), len(e9_r28), len(dw_r28)) == (0, 0, 1),
             f"E8={len(e8_r28)}{hl(e8_r28)} E9={len(e9_r28)}{hl(e9_r28)} dw={len(dw_r28)}{hl(dw_r28)}")
bad_r28 = pins(0x6f912a80, 0x6f912aac, {
    0x6f912a80: ("mov", "eax, dword ptr [ebp + 8]"),
    0x6f912a88: ("call", "0x6f019a00"),
    0x6f912a9d: ("call", "0x6f771125"),
    0x6f912aa7: ("jmp", "0x6f771234"),
})
check("R28.pins", not bad_r28, "关键站钉值全符（4 站）")

emit("")
emit("[R29] FUN_6f6bfd30 own-body [0x6f6bfd30,0x6f6bfdd1) 161B＝MetaDB 装载器（R208 C1 join＝bfde0/bfb60 ctor 转发 callee）")
seq_r29 = decode_win(0x6f6bfd30, 0x6f6bfdd1)
check("R29.extent", len(seq_r29) == 46, f"{len(seq_r29)} 条（期望 46）·161B")
bsha_r29 = hashlib.sha256(rb(0x6f6bfd30, 161)).hexdigest()
check("R29.body_sha", bsha_r29 == "e2e6d89cedef2f3d96bfc85cb4bbd4cf191a5ca0b51d1e7c54f7ae45ffbb0a7b", bsha_r29[:16] + "…＝整流锚")
e8_r29, e9_r29, dw_r29 = CEN[0x6f6bfd30]
check("R29.census", (len(e8_r29), len(e9_r29), len(dw_r29)) == (9, 0, 0),
             f"E8={len(e8_r29)}{hl(e8_r29)} E9={len(e9_r29)}{hl(e9_r29)} dw={len(dw_r29)}{hl(dw_r29)}")
bad_r29 = pins(0x6f6bfd30, 0x6f6bfdd1, {
    0x6f6bfd30: ("push", "ebp"),
    0x6f6bfd60: ("call", "0x6f6c0670"),
    0x6f6bfd78: ("call", "0x6f6bed20"),
    0x6f6bfd83: ("call", "0x6f6beca0"),
    0x6f6bfd96: ("call", "0x6f700cb0"),
    0x6f6bfdac: ("call", "0x6f6c5880"),
    0x6f6bfdce: ("ret", "8"),
})
check("R29.pins", not bad_r29, "关键站钉值全符（7 站）")

emit("")
emit("[R30] FUN_6f6cb5e0 own-body [0x6f6cb5e0,0x6f6cb677) 151B＝键真查器（R208 C2 join＝c9dd0 转发 callee·e0340 ④ 表二 [+0x1c] 基调用形 join）")
seq_r30 = decode_win(0x6f6cb5e0, 0x6f6cb677)
check("R30.extent", len(seq_r30) == 60, f"{len(seq_r30)} 条（期望 60）·151B")
bsha_r30 = hashlib.sha256(rb(0x6f6cb5e0, 151)).hexdigest()
check("R30.body_sha", bsha_r30 == "54233f95cb2b34df3ff6d9336e9995b480b1a9ec8b3daff3f773bbe0d37f75bc", bsha_r30[:16] + "…＝整流锚")
e8_r30, e9_r30, dw_r30 = CEN[0x6f6cb5e0]
check("R30.census", (len(e8_r30), len(e9_r30), len(dw_r30)) == (16, 0, 0),
             f"E8={len(e8_r30)}{hl(e8_r30)} E9={len(e9_r30)}{hl(e9_r30)} dw={len(dw_r30)}{hl(dw_r30)}")
bad_r30 = pins(0x6f6cb5e0, 0x6f6cb677, {
    0x6f6cb5e0: ("push", "ebp"),
    0x6f6cb61f: ("call", "0x6f771125"),
    0x6f6cb630: ("call", "0x6f6c8d00"),
    0x6f6cb63f: ("call", "0x6f6c8d00"),
    0x6f6cb64c: ("call", "0x6f705c00"),
    0x6f6cb66c: ("call", "0x6f771125"),
    0x6f6cb674: ("ret", "8"),
})
check("R30.pins", not bad_r30, "关键站钉值全符（7 站）")

emit("")
emit("[R31] FUN_6f197830 own-body [0x6f197830,0x6f197835) 5B＝前置薄壳（R208 C17 join＝70a180 前置·jmp [eax+8] 槽2 虚调尾跳·5B/2 条）")
seq_r31 = decode_win(0x6f197830, 0x6f197835)
check("R31.extent", len(seq_r31) == 2, f"{len(seq_r31)} 条（期望 2）·5B")
bsha_r31 = hashlib.sha256(rb(0x6f197830, 5)).hexdigest()
check("R31.body_sha", bsha_r31 == "81794790c0ad77391e995d91903df71d532fdf23777b0a32cef0c4606e844a6f", bsha_r31[:16] + "…＝整流锚")
e8_r31, e9_r31, dw_r31 = CEN[0x6f197830]
check("R31.census", (len(e8_r31), len(e9_r31), len(dw_r31)) == (3, 0, 0),
             f"E8={len(e8_r31)}{hl(e8_r31)} E9={len(e9_r31)}{hl(e9_r31)} dw={len(dw_r31)}{hl(dw_r31)}")
bad_r31 = pins(0x6f197830, 0x6f197835, {
    0x6f197830: ("mov", "eax, dword ptr [ecx]"),
    0x6f197832: ("jmp", "dword ptr [eax + 8]"),
})
check("R31.pins", not bad_r31, "关键站钉值全符（2 站）")

emit("")
emit("[R32] FUN_6f6f30c0 own-body [0x6f6f30c0,0x6f6f3132) 114B＝图像名域查器（R208 C17 join＝[0x6fbeda80] 名域查 callee·storm590 宿主扫 AGREE join 站 0x6f6f30d8∈本域）")
seq_r32 = decode_win(0x6f6f30c0, 0x6f6f3132)
check("R32.extent", len(seq_r32) == 50, f"{len(seq_r32)} 条（期望 50）·114B")
bsha_r32 = hashlib.sha256(rb(0x6f6f30c0, 114)).hexdigest()
check("R32.body_sha", bsha_r32 == "ab42e2bb35f16fb2a7ace0efc9b39c58feee3c3e45df58621a432c53cd07d802", bsha_r32[:16] + "…＝整流锚")
e8_r32, e9_r32, dw_r32 = CEN[0x6f6f30c0]
check("R32.census", (len(e8_r32), len(e9_r32), len(dw_r32)) == (1, 0, 0),
             f"E8={len(e8_r32)}{hl(e8_r32)} E9={len(e9_r32)}{hl(e9_r32)} dw={len(dw_r32)}{hl(dw_r32)}")
bad_r32 = pins(0x6f6f30c0, 0x6f6f3132, {
    0x6f6f30c0: ("push", "ebp"),
    0x6f6f30d8: ("call", "0x6f120694"),
    0x6f6f3101: ("call", "0x6f120682"),
    0x6f6f312f: ("ret", "4"),
})
check("R32.pins", not bad_r32, "关键站钉值全符（4 站）")

emit("")
emit("[R33] FUN_6f6efab0 own-body [0x6f6efab0,0x6f6efb4c) 156B＝条目登记器（R208 C17 join＝70a180 条目登记 callee）")
seq_r33 = decode_win(0x6f6efab0, 0x6f6efb4c)
check("R33.extent", len(seq_r33) == 64, f"{len(seq_r33)} 条（期望 64）·156B")
bsha_r33 = hashlib.sha256(rb(0x6f6efab0, 156)).hexdigest()
check("R33.body_sha", bsha_r33 == "20709d128591d2d1eca08f5f877e6eade3cefa28095092d494c2ebcc3eafa12e", bsha_r33[:16] + "…＝整流锚")
e8_r33, e9_r33, dw_r33 = CEN[0x6f6efab0]
check("R33.census", (len(e8_r33), len(e9_r33), len(dw_r33)) == (3, 0, 0),
             f"E8={len(e8_r33)}{hl(e8_r33)} E9={len(e9_r33)}{hl(e9_r33)} dw={len(dw_r33)}{hl(dw_r33)}")
bad_r33 = pins(0x6f6efab0, 0x6f6efb4c, {
    0x6f6efab0: ("push", "ebp"),
    0x6f6efabe: ("call", "0x6f6ef5f0"),
    0x6f6eface: ("call", "0x6f6f2770"),
    0x6f6efafe: ("jmp", "0x6f6efb03"),
    0x6f6efb12: ("jmp", "0x6f6efb1b"),
    0x6f6efb49: ("ret", "0xc"),
})
check("R33.pins", not bad_r33, "关键站钉值全符（6 站）")

emit("")
emit("[R34] FUN_6f6f3510 own-body [0x6f6f3510,0x6f6f3591) 129B＝CImVector 扩容器（R208 C20 join＝c9f0 粒度对齐 SetCount callee）")
seq_r34 = decode_win(0x6f6f3510, 0x6f6f3591)
check("R34.extent", len(seq_r34) == 52, f"{len(seq_r34)} 条（期望 52）·129B")
bsha_r34 = hashlib.sha256(rb(0x6f6f3510, 129)).hexdigest()
check("R34.body_sha", bsha_r34 == "ce96771a7a8fb767486c0d90aa5599bfd5af4f73f18ec40ea33139a35c494128", bsha_r34[:16] + "…＝整流锚")
e8_r34, e9_r34, dw_r34 = CEN[0x6f6f3510]
check("R34.census", (len(e8_r34), len(e9_r34), len(dw_r34)) == (2, 0, 0),
             f"E8={len(e8_r34)}{hl(e8_r34)} E9={len(e9_r34)}{hl(e9_r34)} dw={len(dw_r34)}{hl(dw_r34)}")
bad_r34 = pins(0x6f6f3510, 0x6f6f3591, {
    0x6f6f3510: ("push", "ebp"),
    0x6f6f3532: ("call", "0x6f12062e"),
    0x6f6f3547: ("call", "0x6f120628"),
    0x6f6f3585: ("call", "0x6f1205ce"),
    0x6f6f358e: ("ret", "4"),
})
check("R34.pins", not bad_r34, "关键站钉值全符（5 站）")

emit("")
emit("[R35] FUN_6f6ebd30 own-body [0x6f6ebd30,0x6f6ebd69) 57B＝粒度零取器（R208 C20 join＝c9f0 [edi+0xc] 粒度零取 callee）")
seq_r35 = decode_win(0x6f6ebd30, 0x6f6ebd69)
check("R35.extent", len(seq_r35) == 21, f"{len(seq_r35)} 条（期望 21）·57B")
bsha_r35 = hashlib.sha256(rb(0x6f6ebd30, 57)).hexdigest()
check("R35.body_sha", bsha_r35 == "c952debb0f6edf118d7168ade2e6b5b606aa499ce2506cfa8b654d0ae8d9431e", bsha_r35[:16] + "…＝整流锚")
e8_r35, e9_r35, dw_r35 = CEN[0x6f6ebd30]
check("R35.census", (len(e8_r35), len(e9_r35), len(dw_r35)) == (2, 0, 0),
             f"E8={len(e8_r35)}{hl(e8_r35)} E9={len(e9_r35)}{hl(e9_r35)} dw={len(dw_r35)}{hl(dw_r35)}")
bad_r35 = pins(0x6f6ebd30, 0x6f6ebd69, {
    0x6f6ebd30: ("push", "ebp"),
    0x6f6ebd66: ("ret", "4"),
})
check("R35.pins", not bad_r35, "关键站钉值全符（2 站）")

emit("")
emit("[R36] FUN_6f75c320 own-body [0x6f75c320,0x6f75c415) 245B＝桶表分配器（R208 C9 join＝55610 分配器 callee）")
seq_r36 = decode_win(0x6f75c320, 0x6f75c415)
check("R36.extent", len(seq_r36) == 97, f"{len(seq_r36)} 条（期望 97）·245B")
bsha_r36 = hashlib.sha256(rb(0x6f75c320, 245)).hexdigest()
check("R36.body_sha", bsha_r36 == "33efd976a4ae26901ba90facdf92a8f54a70e97c92d1da75ae3a6716d86fb047", bsha_r36[:16] + "…＝整流锚")
e8_r36, e9_r36, dw_r36 = CEN[0x6f75c320]
check("R36.census", (len(e8_r36), len(e9_r36), len(dw_r36)) == (2, 0, 0),
             f"E8={len(e8_r36)}{hl(e8_r36)} E9={len(e9_r36)}{hl(e9_r36)} dw={len(dw_r36)}{hl(dw_r36)}")
bad_r36 = pins(0x6f75c320, 0x6f75c415, {
    0x6f75c320: ("push", "ebp"),
    0x6f75c341: ("call", "0x6f74ee40"),
    0x6f75c35d: ("call", "0x6f75a580"),
    0x6f75c3bf: ("call", "0x6f75d630"),
    0x6f75c3d4: ("jmp", "0x6f75c3de"),
    0x6f75c412: ("ret", "4"),
})
check("R36.pins", not bad_r36, "关键站钉值全符（6 站）")

emit("")
emit("[R37] FUN_6f75d630 own-body [0x6f75d630,0x6f75d673) 67B＝桶头构造器（R208 C9 join＝55610 桶头构造 callee）")
seq_r37 = decode_win(0x6f75d630, 0x6f75d673)
check("R37.extent", len(seq_r37) == 29, f"{len(seq_r37)} 条（期望 29）·67B")
bsha_r37 = hashlib.sha256(rb(0x6f75d630, 67)).hexdigest()
check("R37.body_sha", bsha_r37 == "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa", bsha_r37[:16] + "…＝整流锚")
e8_r37, e9_r37, dw_r37 = CEN[0x6f75d630]
check("R37.census", (len(e8_r37), len(e9_r37), len(dw_r37)) == (14, 0, 0),
             f"E8={len(e8_r37)}{hl(e8_r37)} E9={len(e9_r37)}{hl(e9_r37)} dw={len(dw_r37)}{hl(dw_r37)}")
bad_r37 = pins(0x6f75d630, 0x6f75d673, {
    0x6f75d630: ("push", "esi"),
    0x6f75d64e: ("jmp", "0x6f75d657"),
    0x6f75d66e: ("jmp", "0x6f75d634"),
    0x6f75d672: ("ret", ""),
})
check("R37.pins", not bad_r37, "关键站钉值全符（4 站）")

emit("")
emit("[R38] FUN_6f754de0 own-body [0x6f754de0,0x6f75500a) 554B＝rehash 扩容器（R208 C10 join＝757bc0 2n+2 扩容 callee）")
seq_r38 = decode_win(0x6f754de0, 0x6f75500a)
check("R38.extent", len(seq_r38) == 208, f"{len(seq_r38)} 条（期望 208）·554B")
bsha_r38 = hashlib.sha256(rb(0x6f754de0, 554)).hexdigest()
check("R38.body_sha", bsha_r38 == "ff13f1f222d0c1e5b4db6fd8c71c89acdd6ff90e1c65d221b7e6f1dcba32e3ce", bsha_r38[:16] + "…＝整流锚")
e8_r38, e9_r38, dw_r38 = CEN[0x6f754de0]
check("R38.census", (len(e8_r38), len(e9_r38), len(dw_r38)) == (1, 0, 0),
             f"E8={len(e8_r38)}{hl(e8_r38)} E9={len(e9_r38)}{hl(e9_r38)} dw={len(dw_r38)}{hl(dw_r38)}")
bad_r38 = pins(0x6f754de0, 0x6f75500a, {
    0x6f754de0: ("push", "ebp"),
    0x6f754e0c: ("call", "0x6f75d630"),
    0x6f754e50: ("jmp", "0x6f754e59"),
    0x6f754e89: ("jmp", "0x6f754e30"),
    0x6f754ea1: ("call", "0x6f75c320"),
    0x6f754edb: ("jmp", "0x6f754ee4"),
    0x6f754efb: ("jmp", "0x6f754ec1"),
    0x6f754f28: ("jmp", "0x6f754f30"),
    0x6f754f5d: ("jmp", "0x6f754f66"),
    0x6f754f91: ("jmp", "0x6f754f30"),
    0x6f754fab: ("jmp", "0x6f754fb4"),
    0x6f755007: ("ret", "4"),
})
check("R38.pins", not bad_r38, "关键站钉值全符（12 站）")

emit("")
emit("[R39] FUN_6f1a7240 own-body [0x6f1a7240,0x6f1a728a) 74B＝CMemBlock 尾传参器（R208 C11 join＝1a6fa0 基 ctor 尾传 4 参 callee·e0250g 域 join）")
seq_r39 = decode_win(0x6f1a7240, 0x6f1a728a)
check("R39.extent", len(seq_r39) == 32, f"{len(seq_r39)} 条（期望 32）·74B")
bsha_r39 = hashlib.sha256(rb(0x6f1a7240, 74)).hexdigest()
check("R39.body_sha", bsha_r39 == "11398131cf1b4fedf12e439ea421ccec6bd26ce27ad23474a54fe8549b6934ba", bsha_r39[:16] + "…＝整流锚")
e8_r39, e9_r39, dw_r39 = CEN[0x6f1a7240]
check("R39.census", (len(e8_r39), len(e9_r39), len(dw_r39)) == (9, 0, 0),
             f"E8={len(e8_r39)}{hl(e8_r39)} E9={len(e9_r39)}{hl(e9_r39)} dw={len(dw_r39)}{hl(dw_r39)}")
bad_r39 = pins(0x6f1a7240, 0x6f1a728a, {
    0x6f1a7240: ("push", "ebp"),
    0x6f1a7248: ("call", "0x6f1a72f0"),
    0x6f1a725b: ("call", "0x6f1a7410"),
    0x6f1a7263: ("call", "0x6f1a73f0"),
    0x6f1a726a: ("call", "0x6f120628"),
    0x6f1a726f: ("jmp", "0x6f1a7274"),
    0x6f1a7287: ("ret", "0x10"),
})
check("R39.pins", not bad_r39, "关键站钉值全符（7 站）")

emit("")
emit("[R40] FUN_6f0d0960 own-body [0x6f0d0960,0x6f0d09ea) 138B＝重缩放直拷臂（R208 C21 join＝0d20d0 直拷分支 callee）")
seq_r40 = decode_win(0x6f0d0960, 0x6f0d09ea)
check("R40.extent", len(seq_r40) == 59, f"{len(seq_r40)} 条（期望 59）·138B")
bsha_r40 = hashlib.sha256(rb(0x6f0d0960, 138)).hexdigest()
check("R40.body_sha", bsha_r40 == "09a72c8495c8f7f7be6df20539a4c995e767e33baf2b5111fbef235f88df91d7", bsha_r40[:16] + "…＝整流锚")
e8_r40, e9_r40, dw_r40 = CEN[0x6f0d0960]
check("R40.census", (len(e8_r40), len(e9_r40), len(dw_r40)) == (1, 0, 0),
             f"E8={len(e8_r40)}{hl(e8_r40)} E9={len(e9_r40)}{hl(e9_r40)} dw={len(dw_r40)}{hl(dw_r40)}")
bad_r40 = pins(0x6f0d0960, 0x6f0d09ea, {
    0x6f0d0960: ("push", "ebp"),
    0x6f0d09e7: ("ret", "0x20"),
})
check("R40.pins", not bad_r40, "关键站钉值全符（2 站）")

emit("")
emit("[R41] FUN_6f0d08d0 own-body [0x6f0d08d0,0x6f0d095c) 140B＝重缩放真臂（R208 C21 join＝0d20d0 真重缩放分支 callee）")
seq_r41 = decode_win(0x6f0d08d0, 0x6f0d095c)
check("R41.extent", len(seq_r41) == 59, f"{len(seq_r41)} 条（期望 59）·140B")
bsha_r41 = hashlib.sha256(rb(0x6f0d08d0, 140)).hexdigest()
check("R41.body_sha", bsha_r41 == "a88ae5988d59715b4bb1cacbc25efef2ce7fd51a4b73343384ca3aaf1a97c7c4", bsha_r41[:16] + "…＝整流锚")
e8_r41, e9_r41, dw_r41 = CEN[0x6f0d08d0]
check("R41.census", (len(e8_r41), len(e9_r41), len(dw_r41)) == (1, 0, 0),
             f"E8={len(e8_r41)}{hl(e8_r41)} E9={len(e9_r41)}{hl(e9_r41)} dw={len(dw_r41)}{hl(dw_r41)}")
bad_r41 = pins(0x6f0d08d0, 0x6f0d095c, {
    0x6f0d08d0: ("push", "ebp"),
    0x6f0d0959: ("ret", "0x20"),
})
check("R41.pins", not bad_r41, "关键站钉值全符（2 站）")

emit("")
emit("[R42] FUN_6f7216e0 own-body [0x6f7216e0,0x6f7216ff) 31B＝分块遍历 callee A（R208 C12 join＝721280 stride 0x94 逐块 callee·e0298 既档）")
seq_r42 = decode_win(0x6f7216e0, 0x6f7216ff)
check("R42.extent", len(seq_r42) == 12, f"{len(seq_r42)} 条（期望 12）·31B")
bsha_r42 = hashlib.sha256(rb(0x6f7216e0, 31)).hexdigest()
check("R42.body_sha", bsha_r42 == "5f91234ee9ca49f7ba615ad3013b87345e29198da5d0f6f93a0a0b96eada77a8", bsha_r42[:16] + "…＝整流锚")
e8_r42, e9_r42, dw_r42 = CEN[0x6f7216e0]
check("R42.census", (len(e8_r42), len(e9_r42), len(dw_r42)) == (3, 0, 0),
             f"E8={len(e8_r42)}{hl(e8_r42)} E9={len(e9_r42)}{hl(e9_r42)} dw={len(dw_r42)}{hl(dw_r42)}")
bad_r42 = pins(0x6f7216e0, 0x6f7216ff, {
    0x6f7216e0: ("push", "ebp"),
    0x6f7216ee: ("call", "0x6f04f1a0"),
    0x6f7216fc: ("ret", "4"),
})
check("R42.pins", not bad_r42, "关键站钉值全符（3 站）")

emit("")
emit("[R43] FUN_6f7213c0 own-body [0x6f7213c0,0x6f721679) 697B＝分块遍历 callee B（R208 C13 join＝721240 stride 0x94 逐块 callee·w44e/w44g 摘要站级 join）")
seq_r43 = decode_win(0x6f7213c0, 0x6f721679)
check("R43.extent", len(seq_r43) == 199, f"{len(seq_r43)} 条（期望 199）·697B")
bsha_r43 = hashlib.sha256(rb(0x6f7213c0, 697)).hexdigest()
check("R43.body_sha", bsha_r43 == "0d03b3ce51e5691e0e7db2bb581460eb2f5173e3a8174d4a7697ece0b9bc328c", bsha_r43[:16] + "…＝整流锚")
e8_r43, e9_r43, dw_r43 = CEN[0x6f7213c0]
check("R43.census", (len(e8_r43), len(e9_r43), len(dw_r43)) == (2, 0, 0),
             f"E8={len(e8_r43)}{hl(e8_r43)} E9={len(e9_r43)}{hl(e9_r43)} dw={len(dw_r43)}{hl(dw_r43)}")
bad_r43 = pins(0x6f7213c0, 0x6f721679, {
    0x6f7213c0: ("push", "ebp"),
    0x6f7213c9: ("call", "0x6f725f80"),
    0x6f7213e9: ("call", "0x6f1205ce"),
    0x6f721413: ("call", "0x6f1205ce"),
    0x6f72143e: ("call", "0x6f1205ce"),
    0x6f721469: ("call", "0x6f1205ce"),
    0x6f721494: ("call", "0x6f1205ce"),
    0x6f7214bf: ("call", "0x6f1205ce"),
    0x6f7214ea: ("call", "0x6f1205ce"),
    0x6f721518: ("call", "0x6f1205ce"),
    0x6f721570: ("call", "0x6f736750"),
    0x6f721678: ("ret", ""),
})
check("R43.pins", not bad_r43, "关键站钉值全符（12 站）")

emit("")
emit("[R44] FUN_6f746fd0 own-body [0x6f746fd0,0x6f7470d6) 262B＝显示模式逐条应用 callee（R208 C16 join＝745ac0 stride 0x2c 逐条 callee·e0298 既档）")
seq_r44 = decode_win(0x6f746fd0, 0x6f7470d6)
check("R44.extent", len(seq_r44) == 63, f"{len(seq_r44)} 条（期望 63）·262B")
bsha_r44 = hashlib.sha256(rb(0x6f746fd0, 262)).hexdigest()
check("R44.body_sha", bsha_r44 == "c9f44fec63bafa5b332a837b091be7115c003acccc0d419836bd51cc25f37091", bsha_r44[:16] + "…＝整流锚")
e8_r44, e9_r44, dw_r44 = CEN[0x6f746fd0]
check("R44.census", (len(e8_r44), len(e9_r44), len(dw_r44)) == (3, 0, 0),
             f"E8={len(e8_r44)}{hl(e8_r44)} E9={len(e9_r44)}{hl(e9_r44)} dw={len(dw_r44)}{hl(dw_r44)}")
bad_r44 = pins(0x6f746fd0, 0x6f7470d6, {
    0x6f746fd0: ("push", "ebp"),
    0x6f747005: ("call", "0x6f7716ba"),
    0x6f74700d: ("call", "0x6f706560"),
    0x6f747023: ("call", "0x6f7457c0"),
    0x6f7470cb: ("call", "0x6f771125"),
    0x6f7470d3: ("ret", "8"),
})
check("R44.pins", not bad_r44, "关键站钉值全符（6 站）")

emit("")
emit("[R45] 复钉 FUN_6f721020＝e0300 R160 既档＝地形多容器统一拆卸链体（拆卸 call 链五站·序言 56 57）")
rep_r45 = rb(0x6f721020, 537)
check("R45.extent", len(rep_r45) == 537 and len(decode_win(0x6f721020, 0x6f721239)) == 140,
             f"{len(decode_win(0x6f721020, 0x6f721239))} 条（期望 140）·537B＝在档读数零漂移")
check("R45.body_sha", hashlib.sha256(rep_r45).hexdigest() == "ef27210f4cbd15cb1e4340c834a882ae26036e111575a10234cbc72e43fd9646",
             hashlib.sha256(rep_r45).hexdigest()[:16] + "…＝整流锚（recon 机器读·在档条数双对拍）")

emit("")
emit("[R46] 复钉 FUN_6f727fd0＝e0300 R184 既档＝E-0313 C1 天气管理器惰建取值体（逐句在档）")
rep_r46 = rb(0x6f727fd0, 158)
check("R46.extent", len(rep_r46) == 158 and len(decode_win(0x6f727fd0, 0x6f72806e)) == 49,
             f"{len(decode_win(0x6f727fd0, 0x6f72806e))} 条（期望 49）·158B＝在档读数零漂移")
check("R46.body_sha", hashlib.sha256(rep_r46).hexdigest() == "42220416ea0e4948df7bcd562b1c4ca8438b5f56e8408562dee398d2c16ff90c",
             hashlib.sha256(rep_r46).hexdigest()[:16] + "…＝整流锚（recon 机器读·在档条数双对拍）")

emit("")
emit("[R47] 复钉 FUN_6f72f200＝e0213 既档＝阴影图装载＋1 位 alpha 掩码生成体（逐句在档）")
rep_r47 = rb(0x6f72f200, 318)
check("R47.extent", len(rep_r47) == 318 and len(decode_win(0x6f72f200, 0x6f72f33e)) == 108,
             f"{len(decode_win(0x6f72f200, 0x6f72f33e))} 条（期望 108）·318B＝在档读数零漂移")
check("R47.body_sha", hashlib.sha256(rep_r47).hexdigest() == "dbeb4494b878a364efbc4ee170acdd7364c1d722d5d8d28b0e86b3c5f09521c1",
             hashlib.sha256(rep_r47).hexdigest()[:16] + "…＝整流锚（recon 机器读·在档条数双对拍）")

emit("")
emit("[R48] 复钉 FUN_6f6d0090＝e0340 ④ 既档＝自定义表查址核全闭（e0340 端点写 0x6f6d01fb＝真尾 0x6f6d01fc −1 笔误勘正候选·机器读数为准）")
rep_r48 = rb(0x6f6d0090, 364)
check("R48.extent", len(rep_r48) == 364 and len(decode_win(0x6f6d0090, 0x6f6d01fc)) == 122,
             f"{len(decode_win(0x6f6d0090, 0x6f6d01fc))} 条（期望 122）·364B＝在档读数零漂移")
check("R48.body_sha", hashlib.sha256(rep_r48).hexdigest() == "94287bec2e792f05af33144a9fdb111c62fc8601df7f3bf3321b6a245eefaf0f",
             hashlib.sha256(rep_r48).hexdigest()[:16] + "…＝整流锚（recon 机器读·在档条数双对拍）")

emit("")
emit("[R49] 复钉 FUN_6f719230＝e0134 增补既档＋R206 C4 真界复钉＝行装载体（e0300 写形「0x6f6f719230」＝0x6f719230 多前缀笔误勘正候选·本刀机器读数坐实真起点）")
rep_r49 = rb(0x6f719230, 633)
check("R49.extent", len(rep_r49) == 633 and len(decode_win(0x6f719230, 0x6f7194a9)) == 213,
             f"{len(decode_win(0x6f719230, 0x6f7194a9))} 条（期望 213）·633B＝在档读数零漂移")
check("R49.body_sha", hashlib.sha256(rep_r49).hexdigest() == "afda7eb0e9b3cf00e8ef355d39acedc410dadacec402e268ca3f9c9c5863b3ed",
             hashlib.sha256(rep_r49).hexdigest()[:16] + "…＝整流锚（recon 机器读·在档条数双对拍）")

emit("")
emit("[R50] 复钉 FUN_6f73ede0＝w44g 摘要既档＝全块标脏体（e0300 C10 join）")
rep_r50 = rb(0x6f73ede0, 49)
check("R50.extent", len(rep_r50) == 49 and len(decode_win(0x6f73ede0, 0x6f73ee11)) == 21,
             f"{len(decode_win(0x6f73ede0, 0x6f73ee11))} 条（期望 21）·49B＝在档读数零漂移")
check("R50.body_sha", hashlib.sha256(rep_r50).hexdigest().startswith("9f1578a5c09e3a86"),
             hashlib.sha256(rep_r50).hexdigest()[:16] + "＝w44g 摘要体 sha 前缀对拍")

# ---------- 勘正与查库汇总 ----------
emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① R208 沿留②清单 31 件查库反转 5 件引用即闭＝0x6f721020（e0300 R160 既档 own-body 全形"
"537B/140·地形多容器统一拆卸链体）/0x6f727fd0（e0300 R184 既档 158B/49 逐句·E-0313 C1 天气管理"
"惰建取值体）/0x6f72f200（e0213 既档 318B/108 逐句·阴影图装载＋1 位 alpha 掩码生成体）/0x6f6d0090"
"（e0340 ④ 既档 364B 全闭·自定义表查址核）/0x6f719230（e0134 增补既档＋R206 C4 真界 633B/213 复钉"
"·行装载体）＝跨域消费逃逸族〔SKIRT/battle REALIZE/e0340/e0134 四域〕＝本刀实做 26 件")
emit("  ② R208 沿留③清单 17 件查库反转 1 件引用即闭＝0x6f73ede0（w44g 摘要既档 own-body 49B/21＋"
"体 sha 9f1578a5 前缀·全块标脏体）＝本刀实做 16 件")
emit("  ③ e0340「[0x6f6d0090,0x6f6d01fb) 364B」端点 −1 笔误勘正候选＝真尾 0x6f6d01fc（本刀 R47 机器"
"读·364B 与端点算术自洽）")
emit("  ④ e0300 R206 C4 写形「0x6f6f719230/[0x6f6f719230,0x6f7194a9)」＝0x6f719230 多前缀笔误勘正"
"候选（本刀 R49 机器读坐实真起点 0x6f719230·633B/213 与 R206 读数恒等）")
emit("  ⑤ R208 R7d push imm32 引用域宿主定谳＝0x6f8d2a80/0x6f912a80 44B/14×2 EH funclet 宿主对"
"（尾跳 0x6f771234 __CxxFrameHandler3 thunk〔e0278 R542 join〕·场址 0x6f8d2a87/0x6f912a87＝"
"push 0x6f73e850 桶链摘除原语为 EH 回调〔R208 C3 四实例 join〕＝dw 站语义闭合）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝e0300 增补七十一/七十二/七十三/七十四（SDBHOST 世系四棒全部面）＋R160 SKIRT"
"（721020 拆卸链体）/R184 DLGHOST（727fd0）/e0213 REALIZE（72f200）/e0340（6d0090/6cb5e0 表查"
"调用形）/e0134（719230 行装载体＋6fe930 Q3 tile_dim）＋e0321（709f30 初始化表 56 项）＋e0298"
"（7216e0/7213c0/746fd0）＋e0281（6cd2f0/701b70）＋e0212（6e90d0 伪码摘录）＋e0250g（1a7240）"
"＋e0278 R542（771234 thunk）＝零重证")
emit("  沿留移交（第 210 轮起·按需域窗）＝①A15 6e90d0 伪码全形与机器转录差对面（e0212 摘录 1868 "
"字符头段 vs 本刀 466B/134 全形）②A10 6f335e90 menu 域宿主 814B/225 深走查（e0124/e0264c 站级"
"join 体级化余面）③A7 6f7078b0 654B/216 CImVector 域宿主深走查④6f7013e0/6f7026f0/6f6fe9d0 "
"0x6f7073e0 尾五连站余三 callee（e0300 既档站级）⑤0x6fbeda80 静态种子节点 0x6fa56f98 语义"
"（承原样）⑥死码候选七件运行期判别归他机（承原样）⑦E-0134 域窗复核两记法（承原样）＝承原样"
"＝R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋"
"E-0229＋R197 +0xb7＋R200 新增按需①④＝**R208 沿留①②③就此闭合**·本刀落库即收班不自任接续"
"〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R209 节「R208 沿留①②③就此闭合」"
"句核落库＝提交后收班")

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

