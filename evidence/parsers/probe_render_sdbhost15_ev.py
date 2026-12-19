# -*- coding: utf-8 -*-
# R215 探针（RENDER-SDBHOST10-EV 续棒二·第 215 轮＝R214 沿留①首段＋②闭合·零桥 capstone＋PE 直读）：
# R1=stub 前邻 callee 双件 own-body＝FUN_6f6e9e90/6f6e9ed0 61B/22（mov edx,ecx 形 [+8/0xc] 带摘挂核
#   ＋call S2/S1＝拆卸核变体·census E9 恰 2＝stub 表 jmp 双站·dw 0）；
# R2=0x6f931 stub 表全谱＝15 项×10 块机器钉（frame 11B/14B/8B＋band 10B 四项形·全部 scope dw join
#   0x6fb46xxx·R214 四项零漂移复钉·块结构＝stub 组＋27B __ehhandler leftover）；
# R3=0x6f6ed 大函数族尾段 twin 对 [975,9a8)/[9b5,9e8) 51B SEQ（call D2/D1→域清→call T2/T3→三 dword 清零
#   →pop esi/ret·站 join 零漂移）＝head 未定谳维持（0x20 窗逐偏移线性对齐零命中＝内嵌数据带形）。
# 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline=chr(10))

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost15-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
NL = chr(10)
CC = bytes.fromhex("cc")
CC8 = CC * 8
H8B5424 = bytes.fromhex("8b5424")


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    line = ("[PASS] " if cond else "[FAIL] ") + name
    if detail:
        line = line + "  " + detail
    emit(line)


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
    emit("  " + tag + " SEQ〔" + str(len(seq)) + " 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit("  " + hex(a) + "  " + h.ljust(14) + " " + mn + " " + op)
    if expect is not None:
        check(tag + ".count", len(seq) == expect, str(len(seq)) + " 条（期望 " + str(expect) + "）")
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


def census_dw(target):
    dw = []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dw.append(va0 + i)
    return dw
start_bytes = {'0x6f931340': '8b4df083c104e9458bdbff', '0x6f93134b': '8b4df083c114e9ba92dbff', '0x6f931380': '8b4df083c104e9458bdbff', '0x6f93138b': '8b4df083c114e98a92dbff', '0x6f9313c0': '8b4df083c110e9153b7aff', '0x6f9313f0': '8b4df081c198000000e97299dbff', '0x6f931420': '8b4df0e95896dbff', '0x6f931428': '8b4df083c104e92d90dbff', '0x6f931450': '8b4df083c10ce90590dbff', '0x6f931480': '8b4df0e9b891dbff', '0x6f9314b0': '8b4df0e98891dbff', '0x6f9314e0': 'b984dabe6fe9a689dbff', '0x6f9314ea': 'b994dabe6fe91c91dbff', '0x6f931510': 'b934dbbe6fe9b689dbff', '0x6f93151a': 'b944dbbe6fe9fc90dbff'}
ENTRIES = [(1871909696, 11, 1869520528, ['0x6fb463b8']), (1871909707, 11, 1869522448, ['0x6fb463c0']), (1871909760, 11, 1869520592, ['0x6fb46478']), (1871909771, 11, 1869522464, ['0x6fb46480']), (1871909824, 11, 1863143136, ['0x6fb461bc']), (1871909872, 14, 1869524336, ['0x6fb46538']), (1871909920, 8, 1869523584, ['0x6fb4615c']), (1871909928, 11, 1869522016, ['0x6fb46164']), (1871909968, 11, 1869522016, ['0x6fb46130']), (1871910016, 8, 1869522496, ['0x6fb46308']), (1871910064, 8, 1869522496, ['0x6fb46334']), (1871910112, 10, 1869520528, ['0x6fb463ec']), (1871910122, 10, 1869522448, ['0x6fb463f4']), (1871910160, 10, 1869520592, ['0x6fb464ac']), (1871910170, 10, 1869522464, ['0x6fb464b4'])]
BLOCK_FIRSTS = [1871909696, 1871909760, 1871909824, 1871909872, 1871909920, 1871909968, 1871910016, 1871910064, 1871910112, 1871910160]

emit("")
emit("[R1] FUN_6f6e9e90/6f6e9ed0 own-body 61B/22＝拆卸核变体（call S2/S1·stub 表 jmp 双站 callee）＝R214 沿留②闭合")
emit("  FUN_6f6e9e90 [0x6f6e9e90,0x6f6e9ecd) 61B/22＝mov edx,ecx 形 [+8/0xc] 带摘挂核＋call S2(0x6f6ff140)   @0x6f6e9e93→in-body jmp 0x6f6e9eb2＝census {E8 0/E9 恰 2＝stub 表 jmp 双站 0x6f931340＋0x6f9314e0   〔frame/band 双表 A 侧〕/dw 0}；FUN_6f6e9ed0 孪生镜像（call S1·E9 双站 0x6f931380＋0x6f931510）")
seq_r1 = dis_dump(0x6F6E9E90, 0x6F6E9ECD, "R1", expect=22)
check("R1.body_sha", hashlib.sha256(rb(0x6F6E9E90, 61)).hexdigest() == "f3682914ac4053aee4b76cea80fd2f0a5ebffb2e0c25d7ce68c365b608514d89",
      hashlib.sha256(rb(0x6F6E9E90, 61)).hexdigest()[:16] + "…＝整流锚")
bad_r1 = pins(0x6F6E9E90, 0x6F6E9ECD, {
    0x6f6e9e90: ("push", "esi"),
    0x6f6e9e93: ("call", "0x6f6ff140"),
    0x6f6e9ea8: ("jmp", "0x6f6e9eb2"),
    0x6f6e9ecc: ("ret", ""),
})
check("R1.pins", not bad_r1, "关键站钉值全符（4 站）")
c1 = census_all(0x6F6E9E90)
check("R1.census", (len(c1[0]), len(c1[1]), len(c1[2])) == (0, 2, 0)
      and [hex(x) for x in c1[1]] == ['0x6f931346', '0x6f9314e5'],
      "E8 0/E9 恰 2 " + hl(c1[1]) + "＝stub 表 jmp 双站〔frame 0x6f931340＋band 0x6f9314e0〕")
seq_r1b = dis_dump(0x6F6E9ED0, 0x6F6E9F0D, "R1b", expect=22)
check("R1b.body_sha", hashlib.sha256(rb(0x6F6E9ED0, 61)).hexdigest() == "b04a925abeb50d893d0612f52d24d9427274bfeaef5d3dd3d8cd14cfa72d10b5",
      hashlib.sha256(rb(0x6F6E9ED0, 61)).hexdigest()[:16] + "…＝整流锚")
c1b = census_all(0x6F6E9ED0)
check("R1b.census", (len(c1b[0]), len(c1b[1]), len(c1b[2])) == (0, 2, 0)
      and [hex(x) for x in c1b[1]] == ['0x6f931386', '0x6f931515'],
      "E8 0/E9 恰 2 " + hl(c1b[1]) + "＝B 侧镜像（frame 0x6f931380＋band 0x6f931510）")
m90 = [i for i in range(61) if rb(0x6F6E9E90, 61)[i] != rb(0x6F6E9ED0, 61)[i]]
check("R1.twin", m90 == [4],
      "9e90/9ed0 孪生＝逐字节 diff 恰 " + str(m90) + "＝call S2/S1 rel32 站址位移差（及邻接域差异字节）")

emit("")
emit("[R2] 0x6f931 stub 表全谱＝15 项×10 块〔0x6f931320,0x6f931540) 窗〕＝R214 沿留④表谱边界闭合")
emit("  四项形并存＝frame 11B mov ecx,[ebp-0x10]+add ecx,nn+jmp×6／frame 14B 81c1 imm32×1／frame 8B noadd×3＋   band 10B mov ecx,imm+jmp×4＝全部 scope dw join（15/15 落 0x6fb46xxx EH 结构区）＝活口闭环；   块结构定理＝每 cc 块＝stub 组＋27B __ehhandler funclet leftover（0x6f9314f4/0x6f931524 即其一段）；   R214 四项（0x6f93134b/38b/4ea/51a）零漂移复钉")
r214_ok = (rb(0x6F93134B, 11) == bytes.fromhex("8b4df083c114e9ba92dbff")
           and rb(0x6F93138B, 11) == bytes.fromhex("8b4df083c114e98a92dbff")
           and rb(0x6F9314EA, 10) == bytes.fromhex("b994dabe6fe91c91dbff")
           and rb(0x6F93151A, 10) == bytes.fromhex("b944dbbe6fe9fc90dbff"))
check("R2.r214four", r214_ok, "R214 四项字节零漂移复钉＝351/391/4ef/51f")
ok_all = True
detail = []
for (start, ln, tgt, dwsite) in ENTRIES:
    b = rb(start, ln)
    want = start_bytes.get(hex(start), "")
    dwl = [hex(x) for x in census_dw(start)]
    if b.hex() != want or dwl != dwsite:
        ok_all = False
        detail.append(hex(start) + " mismatch bytes=" + b.hex() + " want=" + want + " dw=" + hl(census_dw(start)))
check("R2.entries", ok_all and len(ENTRIES) == 15,
      "全谱 15 项字节＋scope dw 逐项机器对拍全符（" + (chr(59).join(detail) if detail else "零漂移") + "）")
check("R2.blockshape", all(rb(s - 1, 1) == CC for s in BLOCK_FIRSTS)
      and rb(0x6F9314F4, 3) == H8B5424 and rb(0x6F931524, 3) == H8B5424,
      "块前界 cc×10（块首）＋handler leftover 头两处 8b 54 24 复钉（S4 形〔R212④ join〕）")

emit("")
emit("[R3] 0x6f6ed 大函数族尾段 twin 对 [0x6f6ed975,0x6f6ed9a8)/[0x6f6ed9b5,0x6f6ed9e8) 51B＝R214 沿留①首段")
emit("  teardown epilogue 段＝call D2(0x6f6ef750)@975→lea ecx,[esi+0x14]→mov [esi+0x10],0→mov [esi+0x24],-1   →call T2(0x6f6ea310)@98b→mov [esi+0x14/0x18/0x1c],0→pop esi/ret＝站 join 975/98b/9b5/9cb 零漂移   〔R211 D 站＋R213 T 站〕＝段间 cc×8（9a8..9b0）＝A/B twin 对·head 未定谳维持（0x20 窗逐偏移线性对齐   零命中＝内嵌数据带形〔ff ff ff ff 邻接〕·lesson 138 段登记形·余段沿留另批）")
seq_r3 = dis_dump(0x6F6ED975, 0x6F6ED9A8, "R3", expect=11)
check("R3.shaA", hashlib.sha256(rb(0x6F6ED975, 51)).hexdigest() == "9f16a566f8d04366f17a49c313c2ba880ddc565ae2ebcdea8410bb62a5508bc2",
      hashlib.sha256(rb(0x6F6ED975, 51)).hexdigest()[:16] + "…＝尾段整流锚（含尾 int3）")
d_a = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F6ED975, 0x6F6ED9A8))
check("R3.stationsA", d_a.get(0x6F6ED975) == ("call", "0x6f6ef750") and d_a.get(0x6F6ED98B) == ("call", "0x6f6ea310"),
      "站 join 零漂移＝975 call D2/98b call T2〔R211/R213 既钉〕")
seq_r3b = dis_dump(0x6F6ED9B5, 0x6F6ED9E8, "R3b", expect=11)
check("R3b.shaB", hashlib.sha256(rb(0x6F6ED9B5, 51)).hexdigest() == "0cd35d6e7378f77bc4a07761eb62f3b8a14586d6dbbb9551ab4b97e30596ece3",
      hashlib.sha256(rb(0x6F6ED9B5, 51)).hexdigest()[:16] + "…＝B 侧尾段整流锚")
d_b = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F6ED9B5, 0x6F6ED9E8))
check("R3b.stationsB", d_b.get(0x6F6ED9B5) == ("call", "0x6f6ef7e0") and d_b.get(0x6F6ED9CB) == ("call", "0x6f6ea390"),
      "站 join 零漂移＝9b5 call D1/9cb call T3")
aligned = 0
for cand in range(0x6F6ED955, 0x6F6ED976):
    va = cand
    good = True
    while va < 0x6F6ED9A8 and good:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            good = False
            break
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            good = False
            break
        va += ins.size
    if good and va == 0x6F6ED9A8:
        aligned += 1
check("R3.head", aligned == 0 and rb(0x6F6ED9A8, 8) == CC8,
      "head 未定谳机器证据＝[955..976) 0x20 窗逐偏移线性对齐零命中（内嵌数据带形）＋段间 cc×8（9a8..9b0）")

emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① stub 前邻 callee 双件＝FUN_6f6e9e90/6f6e9ed0 61B/22 own-body（mov edx,ecx 形 [+8/0xc] 带摘挂核   ＋call S2/S1）＝R214 沿留②闭合＝stub 表两类项（add 0x4／band da84/db34）的共同 callee＝拆卸核变体族")
emit("  ② stub 表全谱＝15 项×10 块（R214 沿留④表谱边界闭合）＝四项形并存（11B/14B/8B frame＋10B band）   ＋全部 scope dw join＝活口闭环＋块结构定理（stub 组＋27B __ehhandler leftover）＝R214 四项零漂移复钉")
emit("  ③ 大函数族形修订＝站簇贴尾（非深腹）＝尾段 twin 对 51B 登记（R214 沿留①首段·段登记形）＋   head 未定谳机器证据（线性对齐零命中＝内嵌数据带形）＝「0x8000+ 域窗回扫零命中」读法精化＝   非大函数中段而是碎片头缺失（历史节原文不回改·本节正引）")

emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R214 增补八十（R214 四项 stub/tail 尾段语境·handler 四头）＋R213 增补七十九（T2/T3 站/   thunk 610/620/S1/S2）＋R211 增补七十七（D1/D2 站 975/9b5）＋R212④（S4 __ehhandler 形）＝零重证")
emit("  沿留移交（第 216 轮起·按需域窗）＝①0x6f6ed 碎片 head 判别（A/B 碎片入口·内嵌数据带·归 0x6f6ed 域窗   ·需数据区走查法）②stub 远亲 callee 族 own-body（0x6f6eaa80/0x6f6ea460/0x6f6ea640/0x6f6ead70/0x6f0d4ee0   ·查库后按需）③死码候选族运行期判别（FUN_6f6ea880/6f6eb410/440/ecb80/90＋ecb40/60·归他机·承原样）   ④orch push 站宿主（0x6f017aea/0x6f017b1a·0x6f01 域·承原样）⑤带域生命周期精化余项（TSHashTable 桶阵   字段 [+0x14] 全形·按需）＝承原样＝R214 沿留②③＋R213 沿留③⑥＋R212 沿留②③④＋R211 沿留④＋R209 沿留⑤   ＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋   R197 +0xb7＋R200 新增按需①④＝**R214 沿留①首段＋②就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕   ＝调度检索锚：本刀按提交哈希（本提交）或台账 R215 节「R214 沿留①首段＋②就此闭合」句核落库＝提交后收班")

emit("")
emit("TOTAL " + str(len(CHECKS)) + "  PASS " + str(sum(1 for _, ok in CHECKS if ok)) + "  FAIL "
      + str(sum(1 for _, ok in CHECKS if not ok)))
print(NL.join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED" + NL)
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print("summary written: " + path + " (" + str(len(payload)) + " bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF", hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
