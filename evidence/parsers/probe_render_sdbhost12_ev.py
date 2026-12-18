# -*- coding: utf-8 -*-
"""RENDER-SDBHOST9-EV 续棒探针（render worldrender 线·第 212 轮＝R211 沿留①③闭合）：
① 三件新登记 own-body＝0x6f6ff190/0x6f6ff140（D1/D2 兄弟内核＝**字节恒等双副本**·body_sha
  e298824f…d29fa 恒等＝D1/D2 之差＝副本地址差非码差）＋0x6f70a380（B1a 描述子回调＝条件分派
  薄壳·ecx==1 门→call 0f6ee6b0→*出参=eax·imm 注册形零直调）；
③ B1b SEH 槽体 0x6f9316f8＝**__ehhandler handler funclet 形定谳**（cookie xor 校验→mov eax,
  0x6fb461ec〔FuncInfo magic 0x19930522 机器坐实〕→尾跳 0x6f771234 __CxxFrameHandler3
  thunk〔R208⑤/e0278 R542 join〕＝第二 push 槽＝handler 函数指针非 scope 表）；
R5＝编排体宿主对 A/B extent+站表机器钉（**勘正候选③＝R211 census「数据形假站」反转真指令站**＝
  c745fc01000000+e8＝mov [ebp-4],1 后真 call·三序言锚线性解码收敛）；
R6＝B1a caller 站语境（余力②＝caller 零栈备料坐实＝[-4] 残值读形带界闭合·回退臂三站活字节复钉）。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost12_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost12_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost12_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost12-ev.txt")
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


TARGET_SET = {0x6f6ff190, 0x6f6ff140, 0x6f70a380, 0x6f9316f8}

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


# ---------- R1 FUN_6f6ff190 own-body [0x6f6ff190,0x6f6ff1d3) 67B＝体级闭合 ----------
emit("")
emit("[R1] FUN_6f6ff190 own-body [0x6f6ff190,0x6f6ff1d3) 67B＝体级闭合")
emit("  FUN_6f6ff190 own-body [0x6f6ff190,0x6f6ff1d3) 67B/29＝节点摘挂核·单槽游标形＝与 S2 字节恒等双副本（{edi+0 基/edi+8 游标}→节点摘挂重挂→[游标槽] 双 dword 清零环·游标逐轮重读·裸 ret）＝D1 内点摘挂支内核提取形＝census E8→entry 14 全真站〔勘正③后〕＝D1 体内站 0x6f6ef7f7 join")
seq_r1 = dis_dump(0x6f6ff190, 0x6f6ff1d3, "R1", expect=29)
body_r1 = rb(0x6f6ff190, 67)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa",
      hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r1 = pins(0x6f6ff190, 0x6f6ff1d3, {
    0x6f6ff190: ("push", "esi"),
    0x6f6ff1ae: ("jmp", "0x6f6ff1b7"),
    0x6f6ff1ce: ("jmp", "0x6f6ff194"),
    0x6f6ff1d2: ("ret", ""),
})
check("R1.pins", not bad_r1, "关键站钉值全符（4 站）")
e8_r1, e9_r1, dw_r1 = CEN[0x6f6ff190]
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (14, 0, 0),
      f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}")


# ---------- R2 FUN_6f6ff140 own-body [0x6f6ff140,0x6f6ff183) 67B＝体级闭合 ----------
emit("")
emit("[R2] FUN_6f6ff140 own-body [0x6f6ff140,0x6f6ff183) 67B＝体级闭合")
emit("  FUN_6f6ff140 own-body [0x6f6ff140,0x6f6ff183) 67B/29＝节点摘挂核·单槽游标形＝与 S1 字节恒等双副本（S.twin 断言逐字节恒等）＝D2 内点摘挂支内核提取形＝census E8→entry 14 全真站＝D2 体内站 0x6f6ef767 join")
seq_r2 = dis_dump(0x6f6ff140, 0x6f6ff183, "R2", expect=29)
body_r2 = rb(0x6f6ff140, 67)
check("R2.body_sha", hashlib.sha256(body_r2).hexdigest() == "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa",
      hashlib.sha256(body_r2).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r2 = pins(0x6f6ff140, 0x6f6ff183, {
    0x6f6ff140: ("push", "esi"),
    0x6f6ff15e: ("jmp", "0x6f6ff167"),
    0x6f6ff17e: ("jmp", "0x6f6ff144"),
    0x6f6ff182: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（4 站）")
e8_r2, e9_r2, dw_r2 = CEN[0x6f6ff140]
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (14, 0, 0),
      f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")


# ---------- R3 FUN_6f70a380 own-body [0x6f70a380,0x6f70a39c) 28B＝体级闭合 ----------
emit("")
emit("[R3] FUN_6f70a380 own-body [0x6f70a380,0x6f70a39c) 28B＝体级闭合")
emit("  FUN_6f70a380 own-body [0x6f70a380,0x6f70a39c) 28B/11＝条件回调分派薄壳＝ecx==1 门→call 0f6ee6b0(ecx=[ebp+0x10],push [ebp+0x14])→*[ebp+0x18]=eax·ret 0x14 五栈参形＝B1a 描述子第 6 场注册回调＝census {E8 0/E9 0/dw 恰 1＝imm 场 0x6f6ef6ca}＝纯指针注册形非死码")
seq_r3 = dis_dump(0x6f70a380, 0x6f70a39c, "R3", expect=11)
body_r3 = rb(0x6f70a380, 28)
check("R3.body_sha", hashlib.sha256(body_r3).hexdigest() == "18795ef694a5b8e3840b3e0f2cbfae6b5ee4fc8054553519cd3a1269f0c912ec",
      hashlib.sha256(body_r3).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r3 = pins(0x6f70a380, 0x6f70a39c, {
    0x6f70a380: ("push", "ebp"),
    0x6f70a383: ("cmp", "ecx, 1"),
    0x6f70a38e: ("call", "0x6f6ee6b0"),
    0x6f70a399: ("ret", "0x14"),
})
check("R3.pins", not bad_r3, "关键站钉值全符（4 站）")
e8_r3, e9_r3, dw_r3 = CEN[0x6f70a380]
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (0, 0, 1),
      f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")


# ---------- R4 FUN_6f9316f8 own-body [0x6f9316f8,0x6f931713) 27B＝体级闭合 ----------
emit("")
emit("[R4] FUN_6f9316f8 own-body [0x6f9316f8,0x6f931713) 27B＝体级闭合")
emit("  FUN_6f9316f8 own-body [0x6f9316f8,0x6f931713) 27B/7＝__ehhandler handler funclet 形定谳＝cookie xor 校验→mov eax,0x6fb461ec（FuncInfo）→尾跳 0x6f771234 __CxxFrameHandler3＝B1b 序言第二 push 槽＝handler 函数指针（非 scope 表）＝勘正候选④")
seq_r4 = dis_dump(0x6f9316f8, 0x6f931713, "R4", expect=7)
body_r4 = rb(0x6f9316f8, 27)
check("R4.body_sha", hashlib.sha256(body_r4).hexdigest() == "3ac7f57b8bedec44496ba9e67c1713a9c5e988a1ce6eb0880edffa4db0320b08",
      hashlib.sha256(body_r4).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r4 = pins(0x6f9316f8, 0x6f931713, {
    0x6f9316f8: ("mov", "edx, dword ptr [esp + 8]"),
    0x6f9316fc: ("lea", "eax, [edx + 0xc]"),
    0x6f9316ff: ("mov", "ecx, dword ptr [edx - 0x18]"),
    0x6f931702: ("xor", "ecx, eax"),
    0x6f931704: ("call", "0x6f771125"),
    0x6f931709: ("mov", "eax, 0x6fb461ec"),
    0x6f93170e: ("jmp", "0x6f771234"),
})
check("R4.pins", not bad_r4, "关键站钉值全符（7 站）")
e8_r4, e9_r4, dw_r4 = CEN[0x6f9316f8]
check("R4.census", (len(e8_r4), len(e9_r4), len(dw_r4)) == (0, 0, 1),
      f"E8={len(e8_r4)}{hl(e8_r4)} E9={len(e9_r4)}{hl(e9_r4)} dw={len(dw_r4)}{hl(dw_r4)}")


# ---------- R5 编排体宿主对 A/B＝勘正③机器证据（R211 census 四站＝真指令站） ----------
emit("")
emit("[R5] 编排体宿主对 A/B extent+站表机器钉＝R211 census「数据形假站」反转真指令站")
emit("  勘正候选③（R211 历史节原文不回改·本节正引）＝0x6f94c66a/0x6f94c67e/0x6f94c73a/0x6f94c74e 四站"
     "＝hexdump c7 45 fc 01 00 00 00 ＋ e8＝mov [ebp-4],1 后真 call＝三序言锚线性解码收敛"
     "（0x6f94c630/0x6f94c130/0x6f94bff0）＝D1/D2 census E8→entry 各 5 全真站（R211『4 真站＋1 假站』读法勘正）")
orch_a = decode_win(0x6F94C630, 0x6F94C6D8)
check("R5.orchA.count", len(orch_a) == 43, f"{len(orch_a)} 条（期望 43）·168B [0x6f94c630,0x6f94c6d8)")
check("R5.orchA.sha", hashlib.sha256(rb(0x6F94C630, 168)).hexdigest() == "08ab7c0628f5a3896f4fcb2bc726bfeebd64e3d23557e245958833beca23b943",
      hashlib.sha256(rb(0x6F94C630, 168)).hexdigest()[:16] + "…＝整流锚")
bad_a = pins(0x6F94C630, 0x6F94C6D8, {
    0x6f94c630: ("push", "ebp"),
    0x6f94c641: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6f94c652: ("mov", "dword ptr [0x6fbeda80], 0x6fa56f98"),
    0x6f94c65e: ("mov", "ecx, 0x6fbeda80"),
    0x6f94c66a: ("call", "0x6f6ef750"),
    0x6f94c66f: ("mov", "ecx, 0x6fbeda94"),
    0x6f94c674: ("call", "0x6f6ea310"),
    0x6f94c679: ("mov", "ecx, 0x6fbeda84"),
    0x6f94c67e: ("call", "0x6f6ff140"),
    0x6f94c699: ("jmp", "0x6f94c6a5"),
    0x6f94c6d7: ("ret", ""),
})
check("R5.orchA.pins", not bad_a, "编排体 A 站表钉值全符（11 站）＝0x6fbeda80 带 {D2→ea310→S2}·arg=1 摘挂支")
orch_b = decode_win(0x6F94C700, 0x6F94C7A8)
check("R5.orchB.count", len(orch_b) == 43, f"{len(orch_b)} 条（期望 43）·168B [0x6f94c700,0x6f94c7a8)")
check("R5.orchB.sha", hashlib.sha256(rb(0x6F94C700, 168)).hexdigest() == "0f0e248d6e3f91dee9cee2903801e94508b8eb8fe06ff8e50682ffcf9bde1d65",
      hashlib.sha256(rb(0x6F94C700, 168)).hexdigest()[:16] + "…＝整流锚")
bad_b = pins(0x6F94C700, 0x6F94C7A8, {
    0x6f94c700: ("push", "ebp"),
    0x6f94c711: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6f94c722: ("mov", "dword ptr [0x6fbedb30], 0x6fa575ac"),
    0x6f94c72e: ("mov", "ecx, 0x6fbedb30"),
    0x6f94c73a: ("call", "0x6f6ef7e0"),
    0x6f94c73f: ("mov", "ecx, 0x6fbedb44"),
    0x6f94c744: ("call", "0x6f6ea390"),
    0x6f94c749: ("mov", "ecx, 0x6fbedb34"),
    0x6f94c74e: ("call", "0x6f6ff190"),
    0x6f94c769: ("jmp", "0x6f94c775"),
    0x6f94c7a7: ("ret", ""),
})
check("R5.orchB.pins", not bad_b, "编排体 B 站表钉值全符（11 站）＝0x6fbedb30 带 {D1→ea390→S1}·arg=1 摘挂支")


# ---------- R6 B1a caller 站语境＝余力②（[-4] 残值读形带界闭合） ----------
emit("")
emit("[R6] B1a caller 站语境 [0x6f6e9241,0x6f6e9282)∈FUN_6f6e90d0〔R210① archive extent〕")
emit("  caller 零栈备料机器坐实＝0f6f0640 站 0x6f6e9266→test/je→mov ecx,esi 单站→call 0f6ef6b0"
     "＝B1a 帧 [ebp-4] 读前未写＝栈残值读形定谳（源语义＝栈残留·静态带界闭合·登记形）"
     "＝回退臂三站 {0f6f0640→0f6ef6b0→0f6ee3d0} 活字节复钉〔R210① archive join〕")
seq_r6 = dis_dump(0x6F6E9241, 0x6F6E9282, "R6", expect=23)
bad_r6 = pins(0x6F6E9241, 0x6F6E9282, {
    0x6f6e9241: ("push", "1"),
    0x6f6e924d: ("call", "0x6f6fe6d0"),
    0x6f6e9266: ("call", "0x6f6f0640"),
    0x6f6e9271: ("call", "0x6f6ef6b0"),
    0x6f6e927d: ("call", "0x6f6ee3d0"),
})
check("R6.pins", not bad_r6, "回退臂三站钉值全符（5 站）＝f0640→ef6b0→ee3d0 活字节零漂移")


# ---------- S 孪生恒等与 FuncInfo 读数（机器读） ----------
emit("")
emit("[S] 孪生恒等/FuncInfo/尾界读数机器钉")
check("S.twin.S1_eq_S2", rb(0x6F6FF190, 67) == rb(0x6F6FF140, 67),
      "S1≡S2 67B 逐字节恒等＝D1/D2 之差＝副本地址差非码差（勘正候选③姊妹笔）")
s4seq = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F9316F8, 0x6F931713))
check("S.s4.ehshape", s4seq.get(0x6F931709) == ("mov", "eax, 0x6fb461ec")
      and s4seq.get(0x6F93170E) == ("jmp", "0x6f771234")
      and s4seq.get(0x6F931704) == ("call", "0x6f771125"),
      "S4 handler 形三站＝cookie 校验 0f771125〔R200 族〕＋mov eax,0x6fb461ec＋尾跳 0x6f771234"
      "〔__CxxFrameHandler3·R208⑤/e0278 R542 join〕")
fi = struct.unpack_from("<I", rb(0x6FB461EC, 4))[0]
check("S.funcinfo.magic", fi == 0x19930522, hex(fi) + "＝FuncInfo magic 机器坐实（EH3/GS 表头·0x6fb461ec）")
tail_s4 = rb(0x6F931713, 4)
check("S.s4.tail_cc", tail_s4[:1] == b"\xcc", tail_s4.hex() + "＝S4 尾跳后 cc 垫（jmp_tail_cc13·walk kind）")


# ---------- I 查库定谳与勘正 ----------
emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① S1/S2＝节点摘挂核单槽游标形字节恒等双副本（{edi+0 基/edi+8 游标}→节点摘挂→[游标槽] 双 dword "
"清零环·游标逐轮重读）＝D1/D2 内点摘挂支的内核提取形＝census 各 E8 14 全真站（D1/D2 体内站 0x6f6ef7f7/"
"0x6f6ef767 join＋编排体 A/B 站 0x6f94c67e/0x6f94c74e join）＝**勘正候选③＝R211 §C 两笔精化**"
"（兄弟内核字节恒等＝副本地址差非码差；census 数据形假站反转真指令站·D1/D2 census 各 5 全真站）")
emit("  ② S3＝条件回调分派薄壳（ecx==1 门→call 0f6ee6b0(ecx=[ebp+0x10],push [ebp+0x14])→"
"*出参=eax·ret 0x14 五栈参形）＝B1a 描述子第 6 场注册回调·census {E8 0/E9 0/dw 恰 1＝imm 场 "
"0x6f6ef6ca}＝纯指针注册形非死码〔lesson 135/152 族〕＝callee 0f6ee6b0 零在档新登记沿留")
emit("  ③ S4＝**__ehhandler handler funclet 形定谳**（cookie xor 校验 0f771125→mov eax,0x6fb461ec"
"〔FuncInfo magic 0x19930522 机器坐实〕→尾跳 0x6f771234 __CxxFrameHandler3〔R208⑤ join〕）＝"
"**勘正候选④＝R211 §G③『SEH scope 槽』判读闭合＝B1b 序言第二 push 槽＝handler 函数指针（非 scope 表）"
"·FuncInfo 实址＝0x6fb461ec 补钉**＝census {E8 0/E9 0/dw 恰 1＝B1b push imm 场 0x6f6ee3d6}")
emit("  ④ 编排体宿主对 A/B＝FUN_6f94c630-block [0x6f94c630,0x6f94c6d8) 168B/43（0x6fbeda80 带＝"
"{D2@arg1→0f6ea310→S2}）×FUN_6f94c700-block [0x6f94c700,0x6f94c7a8) 168B/43（0x6fbedb30 带＝"
"{D1→0f6ea390→S1}）＝双管理带各一编排体·arg=1 摘挂支顺序调用形＝extent/sha/站表机器钉·全 SEQ 沿留"
"〔第 213 轮按需〕＝R211 census 四站宿主归属就此闭合")
emit("  ⑤ 余力②＝B1a 描述子第 4 场 [-4] 读前未写站＝caller 零栈备料机器坐实（R6 窗）＝栈残值读形"
"带界闭合（源语义＝栈残留·静态不可再深·登记形）＝回退臂三站活字节复钉〔R210① archive join〕")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R211 增补七十七（D1/D2/B1a/B1b 四宿主体级＝本刀内核/回调/handler 三面供给源）＋"
"R208⑤/e0278 R542（0x6f771234 __CxxFrameHandler3 thunk）＋R200 族（cookie 0x6fb6a774/0f771125）＋"
"R210①（FUN_6f6e90d0 回退臂三站）＝零重证")
emit("  沿留移交（第 213 轮起·按需域窗）＝①新登记沿留＝0f6ee6b0（S3 回调 callee）＋0f6ea310/0f6ea390"
"（编排体 A/B 中段 callee）＋编排体 A/B 全 SEQ 43×2（extent/sha/站表已钉）②B1a [-4] 残值读形已带界"
"闭合（源语义＝栈残留·不再开刀）③R210 沿留①B2 三组带出参域语义（menu 域窗·承原样不自取）④死码候选"
"七件运行期判别归他机（承原样）＝承原样＝R211 沿留④＋R209 沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋"
"R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝"
"**R211 沿留①③就此闭合（②带界闭合）**·本刀落库即收班不自任接续〔落库即补位制·本会话续棒 2/2 满＝末棒〕"
"＝调度检索锚：本刀按提交哈希（本提交）或台账 R212 节「R211 沿留①③就此闭合」句核落库＝提交后收班")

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

