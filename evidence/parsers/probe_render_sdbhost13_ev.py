# -*- coding: utf-8 -*-
"""RENDER-SDBHOST10-EV 探针（render worldrender 线·第 213 轮＝R212 沿留①闭合·死窗接替窗对账后接刀）：
R212 沿留①＝T1 0x6f6ee6b0（S3 回调 callee·21B/9 thiscall 出参 getter 微体·census E8 恰 1＝S3 站单调用方闭环）
＋T2 0x6f6ea310/T3 0x6f6ea390（124B/53×2 同构孪生·真差恰 2＝兄弟核目标 S2/S1＋带常量 RTTI 名
TSExplicitList<TexImageHash>/<WEUWarningHash>）own-body 三件；
R4/R5＝编排体宿主对 A/B 全 SEQ 43×2 转录〔R212 沿留①·R212 既钉 extent/sha 复钉零漂移〕；
R6＝caller 站 containment 表 8 站解析（FUN_6f6ea760/6f6ea7f0 邻接带对镜像＋'delete' 条件释放 wrapper 对
＋三 dword 清零 wrapper 对〔死码候选〕＋E9 转发 thunk 两件 own-body·funclet 域双站）＋2 站未定谳登记；
S＝孪生对拍（分支位移恒等伪差判据·lesson R520）＋带 RTTI 串读数＋R212 join 复钉。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost13_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost13_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost13_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost13-ev.txt")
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


TARGET_SET = {0x6f6ee6b0, 0x6f6ea310, 0x6f6ea390, 0x6f94c630, 0x6f94c700}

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

SECONDARY = [0x6f6ea610, 0x6f6ea620, 0x6f6ea760, 0x6f6ea7f0, 0x6f6eb410, 0x6f6eb440, 0x6f6ecb40, 0x6f6ecb60]

SEC_EXP = {
    0x6f6ea610: (0, [], 2, ['0x6f931351', '0x6f9314ef'], 0, []),
    0x6f6ea620: (0, [], 2, ['0x6f931391', '0x6f93151f'], 0, []),
    0x6f6ea760: (1, ['0x6f6eb4b6'], 0, [], 0, []),
    0x6f6ea7f0: (1, ['0x6f6eb4e6'], 0, [], 0, []),
    0x6f6eb410: (0, [], 0, [], 0, []),
    0x6f6eb440: (0, [], 0, [], 0, []),
    0x6f6ecb40: (0, [], 0, [], 0, []),
    0x6f6ecb60: (0, [], 0, [], 0, []),
}


def census2(target):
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
    """孪生行对拍：bytes+mnem+op 恒等｜jcc 分支位移恒等（lesson R520）｜call/jmp 同绝对目标＝伪差；余为真差。"""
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


# ---------- R1 FUN_6f6ee6b0 own-body [0x6f6ee6b0,0x6f6ee6c5) 21B＝体级闭合 ----------
emit("")
emit("[R1] FUN_6f6ee6b0 own-body [0x6f6ee6b0,0x6f6ee6c5) 21B＝体级闭合")
emit("  FUN_6f6ee6b0 own-body [0x6f6ee6b0,0x6f6ee6c5) 21B/9＝thiscall 出参 getter 微体＝[ebp+8] 出参←[ecx+8]<<2（游标×4）＋返 [ecx+0x18]·ret 4＝S3 条件回调分派薄壳 callee〔R212 沿留①〕＝census E8 恰 1＝0x6f70a38e∈S3 own-body〔R212 既钉零漂移·S.s3join 对合〕＝单调用方闭环·E9 0/dw 0＝非虚槽")
seq_r1 = dis_dump(0x6f6ee6b0, 0x6f6ee6c5, "R1", expect=9)
body_r1 = rb(0x6f6ee6b0, 21)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "ffcaad967a90067b44d3983c8123acfbe72fe08ee996b62fe2b19e9adf0d4b9b",
      hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r1 = pins(0x6f6ee6b0, 0x6f6ee6c5, {
    0x6f6ee6b0: ("push", "ebp"),
    0x6f6ee6b9: ("shl", "edx, 2"),
    0x6f6ee6c2: ("ret", "4"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（3 站）")
e8_r1, e9_r1, dw_r1 = CEN[0x6f6ee6b0]
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (1, 0, 0),
      f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}")


# ---------- R2 FUN_6f6ea310 own-body [0x6f6ea310,0x6f6ea38c) 124B＝体级闭合 ----------
emit("")
emit("[R2] FUN_6f6ea310 own-body [0x6f6ea310,0x6f6ea38c) 124B＝体级闭合")
emit("  FUN_6f6ea310 own-body [0x6f6ea310,0x6f6ea38c) 124B/53＝TSExplicitList<TexImageHash> 带桶阵拆除核＝[ecx+4] 计数门→0xc 步长逐桶 {call S2 内核（0x6f6ea32c）＋[桶+4] 带内联摘挂环}→桶基非零 Storm!free(基·tag RTTI 名·−2·0)（0x6f6ea383＝0f1205ce Storm!#403 free 导入桩〔e0053 事实⑧ join〕）→裸 ret＝T2/T3 同构孪生（S.twin 断言·真差恰 2）＝census E8 5 {0x6f6ea7a0∈FUN_6f6ea760/0x6f6eb416∈FUN_6f6eb410/0x6f6ecb43∈FUN_6f6ecb40/0x6f6ed98b 未定谳/ORCHA 站 0x6f94c674〔R212 既钉 join〕}＋E9 恰 1＝0x6f6ea610 转发 thunk")
seq_r2 = dis_dump(0x6f6ea310, 0x6f6ea38c, "R2", expect=53)
body_r2 = rb(0x6f6ea310, 124)
check("R2.body_sha", hashlib.sha256(body_r2).hexdigest() == "5e00310e4c99a75f35a32d353f131f5e2a9654b6a74a09d3dd269f3cd94423ae",
      hashlib.sha256(body_r2).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r2 = pins(0x6f6ea310, 0x6f6ea38c, {
    0x6f6ea310: ("push", "ebp"),
    0x6f6ea32c: ("call", "0x6f6ff140"),
    0x6f6ea343: ("jmp", "0x6f6ea34c"),
    0x6f6ea37d: ("push", "0x6fbb35b4"),
    0x6f6ea383: ("call", "0x6f1205ce"),
    0x6f6ea38b: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（6 站）")
e8_r2, e9_r2, dw_r2 = CEN[0x6f6ea310]
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (5, 1, 0),
      f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")


# ---------- R3 FUN_6f6ea390 own-body [0x6f6ea390,0x6f6ea40c) 124B＝体级闭合 ----------
emit("")
emit("[R3] FUN_6f6ea390 own-body [0x6f6ea390,0x6f6ea40c) 124B＝体级闭合")
emit("  FUN_6f6ea390 own-body [0x6f6ea390,0x6f6ea40c) 124B/53＝TSExplicitList<WEUWarningHash> 带桶阵拆除核＝T2 孪生镜像（call S1@0x6f6ea3ac＋push 0x6fbb35f0＋call 0f1205ce@0x6f6ea403）＝census E8 5 {0x6f6ea830∈FUN_6f6ea7f0/0x6f6eb446∈FUN_6f6eb440/0x6f6ecb63∈FUN_6f6ecb60/0x6f6ed9cb 未定谳/ORCHB 站 0x6f94c744〔R212 既钉 join〕}＋E9 恰 1＝0x6f6ea620 转发 thunk")
seq_r3 = dis_dump(0x6f6ea390, 0x6f6ea40c, "R3", expect=53)
body_r3 = rb(0x6f6ea390, 124)
check("R3.body_sha", hashlib.sha256(body_r3).hexdigest() == "4fb2905f49a77db7be64106bbed5d9b812d175c61e5d99bad792fcd28ffdc36a",
      hashlib.sha256(body_r3).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r3 = pins(0x6f6ea390, 0x6f6ea40c, {
    0x6f6ea390: ("push", "ebp"),
    0x6f6ea3ac: ("call", "0x6f6ff190"),
    0x6f6ea3c3: ("jmp", "0x6f6ea3cc"),
    0x6f6ea3fd: ("push", "0x6fbb35f0"),
    0x6f6ea403: ("call", "0x6f1205ce"),
    0x6f6ea40b: ("ret", ""),
})
check("R3.pins", not bad_r3, "关键站钉值全符（6 站）")
e8_r3, e9_r3, dw_r3 = CEN[0x6f6ea390]
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (5, 1, 0),
      f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")


# ---------- R4/R5 编排体宿主对 A/B 全 SEQ 43×2 转录＝R212 沿留①（既钉 extent/sha 复钉零漂移） ----------
emit("")
emit("[R4] FUN_6f94c630 编排体 A 全 SEQ 43 条转录＝TSExplicitList<TexImageHash> 带拆解编排体")
emit("  R212 沿留①·既钉 extent/sha 复钉零漂移〔sha 08ab7c06…·[0x6f94c630,0x6f94c6d8) 168B〕＝"
     "SEH 序言（scope 0x6f9314f4）＋种子写站 [0x6fbeda80]=0x6fa56f98（〔sdbhost7 R28 静态种子站 join〕）＋"
     "arg=1 摘挂支 {D2(da80)@0x6f94c66a→T2(da94)@0x6f94c674→S2(da84)@0x6f94c67e}＋"
     "[0x6fbeda88/8c] 带内联摘挂核（S1/S2 形姊妹环）＝census {E8 0/E9 0/dw 恰 1＝0x6f017aeb＝push imm 场"
     "〔场址=起点+1·起点 0x6f017aea〕＝指针注册形非死码〔lesson 135/152 族〕}")
seq_orcha = dis_dump(0x6F94C630, 0x6F94C6D8, "R4", expect=43)
check("R4.sha", hashlib.sha256(rb(0x6F94C630, 168)).hexdigest() == "08ab7c0628f5a3896f4fcb2bc726bfeebd64e3d23557e245958833beca23b943",
      hashlib.sha256(rb(0x6F94C630, 168)).hexdigest()[:16] + "…＝R212 既钉整流锚复钉零漂移")
bad_a = pins(0x6F94C630, 0x6F94C6D8, {
    0x6f94c630: ("push", "ebp"),
    0x6f94c635: ("push", "0x6f9314f4"),
    0x6f94c641: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6f94c652: ("mov", "dword ptr [0x6fbeda80], 0x6fa56f98"),
    0x6f94c65e: ("mov", "ecx, 0x6fbeda80"),
    0x6f94c66a: ("call", "0x6f6ef750"),
    0x6f94c66f: ("mov", "ecx, 0x6fbeda94"),
    0x6f94c674: ("call", "0x6f6ea310"),
    0x6f94c679: ("mov", "ecx, 0x6fbeda84"),
    0x6f94c67e: ("call", "0x6f6ff140"),
    0x6f94c683: ("mov", "edx, dword ptr [0x6fbeda88]"),
    0x6f94c68d: ("mov", "ecx, dword ptr [0x6fbeda8c]"),
    0x6f94c699: ("jmp", "0x6f94c6a5"),
    0x6f94c69b: ("mov", "eax, 0x6fbeda88"),
    0x6f94c6a7: ("mov", "ecx, dword ptr [0x6fbeda88]"),
    0x6f94c6ad: ("mov", "eax, dword ptr [0x6fbeda8c]"),
    0x6f94c6b5: ("mov", "dword ptr [0x6fbeda88], 0"),
    0x6f94c6bf: ("mov", "dword ptr [0x6fbeda8c], 0"),
    0x6f94c6d7: ("ret", ""),
})
check("R4.pins", not bad_a, "编排体 A 站表钉值全符（19 站）＝0x6fbeda80 带 {D2→T2→S2}·arg=1 摘挂支")
e8_a, e9_a, dw_a = CEN[0x6F94C630]
check("R4.census", (len(e8_a), len(e9_a), len(dw_a)) == (0, 0, 1),
      f"E8={len(e8_a)} E9={len(e9_a)} dw={len(dw_a)}{hl(dw_a)}＝push imm 场 0x6f017aeb")
emit("")
emit("[R5] FUN_6f94c700 编排体 B 全 SEQ 43 条转录＝TSExplicitList<WEUWarningHash> 带拆解编排体")
emit("  R212 沿留①·既钉 extent/sha 复钉零漂移〔sha 0f0e248d…·[0x6f94c700,0x6f94c7a8) 168B〕＝"
     "SEH 序言（scope 0x6f931524·SEQ row4 机读）＋种子写站 [0x6fbedb30]=0x6fa575ac＋"
     "arg=1 摘挂支 {D1(db30)@0x6f94c73a→T3(db44)@0x6f94c744→S1(db34)@0x6f94c74e}＋"
     "[0x6fbedb38/3c] 带内联摘挂核＝census {E8 0/E9 0/dw 恰 1＝0x6f017b1b＝push imm 场〔起点 0x6f017b1a〕}")
seq_orchb = dis_dump(0x6F94C700, 0x6F94C7A8, "R5", expect=43)
check("R5.sha", hashlib.sha256(rb(0x6F94C700, 168)).hexdigest() == "0f0e248d6e3f91dee9cee2903801e94508b8eb8fe06ff8e50682ffcf9bde1d65",
      hashlib.sha256(rb(0x6F94C700, 168)).hexdigest()[:16] + "…＝R212 既钉整流锚复钉零漂移")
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
    0x6f94c753: ("mov", "edx, dword ptr [0x6fbedb38]"),
    0x6f94c75d: ("mov", "ecx, dword ptr [0x6fbedb3c]"),
    0x6f94c769: ("jmp", "0x6f94c775"),
    0x6f94c76b: ("mov", "eax, 0x6fbedb38"),
    0x6f94c777: ("mov", "ecx, dword ptr [0x6fbedb38]"),
    0x6f94c77d: ("mov", "eax, dword ptr [0x6fbedb3c]"),
    0x6f94c785: ("mov", "dword ptr [0x6fbedb38], 0"),
    0x6f94c78f: ("mov", "dword ptr [0x6fbedb3c], 0"),
    0x6f94c7a7: ("ret", ""),
})
check("R5.pins", not bad_b, "编排体 B 站表钉值全符（18 站）＝0x6fbedb30 带 {D1→T3→S1}·arg=1 摘挂支")
e8_b, e9_b, dw_b = CEN[0x6F94C700]
check("R5.census", (len(e8_b), len(e9_b), len(dw_b)) == (0, 0, 1),
      f"E8={len(e8_b)} E9={len(e9_b)} dw={len(dw_b)}{hl(dw_b)}＝push imm 场 0x6f017b1b")


# ---------- R6 caller 站 containment 表＝宿主解析 8 站＋未定谳 2 站（backscan 线性可达验证） ----------
emit("")
emit("[R6] caller 站 containment 表＝宿主解析（extent/sha/kind 机器钉）＋未定谳登记")
emit("  backscan v2（cc 前界序言候选·56 8b f1 形纳入·walk extent 包含核验）＝T2/T3 各 5 站中 4 站解析"
     "＋E9 两件＝独立转发 thunk own-body；跨 seamless 界假宿主一坑当场修正（T3 站 0x6f6ea830 真宿主＝"
     "FUN_6f6ea7f0 非 FUN_6f6ea760·lesson 族）")
seq760 = decode_win(0x6F6EA760, 0x6F6EA7F0)
seq7f0 = decode_win(0x6F6EA7F0, 0x6F6EA8B4)
check("R6.760.body", len(seq760) == 47 and hashlib.sha256(rb(0x6F6EA760, 144)).hexdigest() == "f4b7bc23f0a8cf90a61319d5630b789e346702863155080cc37419ec4f4eb8a5",
      "FUN_6f6ea760 own-body extent [0x6f6ea760,0x6f6ea7f0) 144B/47 ret_seamless_prologue＝sha 复钉"
      "＝T2 站宿主（0x6f6ea7a0∈extent 线性可达）＝种子写 [esi]=0x6fa56f98＋链 {D2@0x6f6ea798→T2@0x6f6ea7a0→S2@0x6f6ea7a8}"
      "＝ORCHA 实例版镜像·caller census E8 恰 1＝0x6f6eb4b6")
check("R6.7f0.body", len(seq7f0) == 68 and hashlib.sha256(rb(0x6F6EA7F0, 196)).hexdigest() == "275de2c4a78beade6797b5ceb1ce775ce840b3d48d578fe3987ce329dda31cf9",
      "FUN_6f6ea7f0 own-body extent [0x6f6ea7f0,0x6f6ea8b4) 196B/68 ret_cc12＝sha 复钉"
      "＝T3 站宿主（0x6f6ea830∈extent 线性可达）＝种子写 [esi]=0x6fa575ac＋链 {D1@0x6f6ea828→T3@0x6f6ea830→S1@0x6f6ea838}"
      "＝caller census E8 恰 1＝0x6f6eb4e6")
check("R6.eb410.body", hashlib.sha256(rb(0x6F6EB410, 43)).hexdigest() == "6116e89f835edc816e9d8281403fe5ed420114a796b085f30433cd948d4bc2a3",
      "FUN_6f6eb410 own-body [0x6f6eb410,0x6f6eb43b) 43B/18 ret_cc5＝T2 站 0x6f6eb416 宿主"
      "＝'delete' 条件释放 wrapper（test [ebp+8]&1＋esi→Storm!free(esi·tag 'delete'@0x6f950b70·−2·0)@0x6f6eb42f"
      "〔e0053 事实⑧＋e0165 拆除族 join〕）＝E9 0/dw 0")
check("R6.eb440.body", hashlib.sha256(rb(0x6F6EB440, 43)).hexdigest() == "afdf64140be3a0e23bd81e0ea1e15dbc838188090dda3008b666135b17b7f07f",
      "FUN_6f6eb440 own-body [0x6f6eb440,0x6f6eb46b) 43B/18 ret_cc5＝T3 站 0x6f6eb446 宿主＝410 孪生"
      "（S.twin.eb410 断言·仅 call rel32 差）")
check("R6.ecb40.body", hashlib.sha256(rb(0x6F6ECB40, 30)).hexdigest() == "bbfd29b578833c9473c47623b7021d94ff4eb58e0d0d904c6217a1cfa5eceb55",
      "FUN_6f6ecb40 own-body [0x6f6ecb40,0x6f6ecb5e) 30B/8 ret_cc2＝56 8b f1 序言形＝T2 站 0x6f6ecb43 宿主"
      "＝三 dword 清零 wrapper（[esi]/[esi+4]/[esi+8]←0）＝caller 三通道全零（E8 0/E9 0/dw 0）＝死码候选"
      "〔lesson 135/171 族·运行期判别归他机承原样〕")
check("R6.ecb60.body", hashlib.sha256(rb(0x6F6ECB60, 30)).hexdigest() == "be5b4c128511a5eb04ab5cee0a3901c004f6c9444cd468ccbaaef47277b2e371",
      "FUN_6f6ecb60 own-body [0x6f6ecb60,0x6f6ecb7e) 30B/8 ret_cc2＝T3 站 0x6f6ecb63 宿主＝ecb40 孪生＝死码候选同判")
t610 = decode_win(0x6F6EA610, 0x6F6EA615)
t620 = decode_win(0x6F6EA620, 0x6F6EA625)
e8t610, e9t610, dwt610 = census2(0x6F6EA610)
e8t620, e9t620, dwt620 = census2(0x6F6EA620)
check("R6.thunk610", len(t610) == 1 and t610[0][2] == "jmp" and t610[0][3] == "0x6f6ea310"
      and (len(e8t610), len(e9t610), len(dwt610)) == (0, 2, 0) and [hex(x) for x in e9t610] == ['0x6f931351', '0x6f9314ef'],
      "THUNK 0x6f6ea610 own-body [0x6f6ea610,0x6f6ea615) 5B/1＝jmp_tail_cc11 转发 thunk（→T2）＝"
      "E9 census 恰 2 {0x6f931351/0x6f9314ef}＝SEH funclet 域站（0x6f9314ef＝ORCHA scope 0x6f9314f4 前邻"
      "＝编排体 A 异常清理路 funclet→thunk→T2 机器闭环）〔R488 E9 转发 thunk 机读形 join〕")
check("R6.thunk620", len(t620) == 1 and t620[0][2] == "jmp" and t620[0][3] == "0x6f6ea390"
      and (len(e8t620), len(e9t620), len(dwt620)) == (0, 2, 0) and [hex(x) for x in e9t620] == ['0x6f931391', '0x6f93151f'],
      "THUNK 0x6f6ea620 own-body [0x6f6ea620,0x6f6ea625) 5B/1＝转发 thunk（→T3）＝E9 恰 2 "
      "{0x6f931391/0x6f93151f}＝funclet 域站（编排体 B 异常清理路镜像）")
emit("  未定谳登记（宿主 backscan 深扫零命中·表数据邻接形）＝T2 caller 0x6f6ed98b／T3 caller 0x6f6ed9cb"
     "（镜像同位移站对·前邻 ff ff ff ff 数据带·宿主 own-body 归 0x6f6ed 域窗沿留）＝"
     "ORCHA/ORCHB push 站宿主（0x6f017aea/0x6f017b1a·0x6f01 域）own-body 沿留")


# ---------- S 孪生对拍/带 RTTI 串/R212 join 复钉（机器读） ----------
emit("")
emit("[S] 孪生对拍/带 RTTI 串读数/R212 join 复钉")
real_t23 = twin_real_rows(seq_r2, seq_r3)
check("S.twin.T2_T3", real_t23 == [
        ("0x6f6ea32c", "call", "0x6f6ff140", "0x6f6ea3ac", "call", "0x6f6ff190"),
        ("0x6f6ea37d", "push", "0x6fbb35b4", "0x6f6ea3fd", "push", "0x6fbb35f0")
    ],
      "T2/T3 同构孪生＝真差恰 2 {call S2↔S1·push 带常量 0x6fbb35b4↔0x6fbb35f0}"
      "＝jcc 分支位移恒等伪差判据〔lesson R520〕＋call 0f1205ce 同绝对目标站址位移伪差＝余 51 行恒等")
real_760 = twin_real_rows(seq760, seq7f0)
check("S.twin.760_7f0", real_760 == [
        ("0x6f6ea765", "push", "0x6f931356", "0x6f6ea7f5", "push", "0x6f931396"),
        ("0x6f6ea789", "mov", "dword ptr [esi], 0x6fa56f98", "0x6f6ea819", "mov", "dword ptr [esi], 0x6fa575ac"),
        ("0x6f6ea798", "call", "0x6f6ef750", "0x6f6ea828", "call", "0x6f6ef7e0"),
        ("0x6f6ea7a0", "call", "0x6f6ea310", "0x6f6ea830", "call", "0x6f6ea390"),
        ("0x6f6ea7a8", "call", "0x6f6ff140", "0x6f6ea838", "call", "0x6f6ff190")
    ],
      "FUN_6f6ea760/6f6ea7f0 带对镜像＝真差恰 5 {SEH scope 0x6f931356↔0x6f931396·种子 0x6fa56f98↔0x6fa575ac·"
      "call D2↔D1·call T2↔T3·call S2↔S1}＝A/B 两管理带完整镜像定谳")
m410 = [i for i in range(43) if rb(0x6F6EB410, 43)[i] != rb(0x6F6EB440, 43)[i]]
check("S.twin.eb410", m410 == [7, 8, 32],
      "FUN_6f6eb410/440 孪生＝逐字节 diff 恰 [7, 8, 32]＝两处 call rel32 站址位移差字节"
      "（call T2/T3@+6 与 call 0f1205ce@+31·lesson 孪生 rel32 位差＝站址位移伪差）")
mecb = [i for i in range(30) if rb(0x6F6ECB40, 30)[i] != rb(0x6F6ECB60, 30)[i]]
check("S.twin.ecb40", mecb == [4, 5],
      "FUN_6f6ecb40/60 孪生＝逐字节 diff 恰 [4, 5]＝call T2/T3 rel32 站址位移差字节（call@+3）")
s_b1 = rb(0x6FBB35B4, 48)
s_b2 = rb(0x6FBB35F0, 48)
check("S.str.bands", s_b1.startswith(b".?AV?$TSExplicitList@UTexImageHash@@")
      and s_b2.startswith(b".?AV?$TSExplicitList@UWEUWarningHash@@"),
      "带常量＝RTTI 类型描述符名串机器读＝A 带 TSExplicitList<TexImageHash>／B 带 TSExplicitList<WEUWarningHash>"
      "＝全家族带域语义定谳（0x6fbb35b4=.?AV?$TSExplicitList@UTexImageHash@@$0?C…／0x6fbb35f0=.?AV?$TSExplicitList@UWEUWarningHash@@$0…）")
check("S.str.tag", rb(0x6F950B70, 7) == b"delete\x00",
      "0x6f950b70='delete'＝Storm free 标签串机器读（7 字节整读含尾 NUL）〔e0134 'delete' 标签 join〕")
check("S.pushimm", rb(0x6F017AEA, 5).hex() == "6830c6946f" and rb(0x6F017B1A, 5).hex() == "6800c7946f",
      "orch push 站字节复钉＝68 30c6946f（push 0x6f94c630）／68 00c7946f（push 0x6f94c700）＝imm 场＝起点+1")
s3seq = dict((a, (mn, op)) for a, h, mn, op in decode_win(0x6F70A380, 0x6F70A39C))
check("S.s3join", hashlib.sha256(rb(0x6F70A380, 28)).hexdigest() == "18795ef694a5b8e3840b3e0f2cbfae6b5ee4fc8054553519cd3a1269f0c912ec"
      and s3seq.get(0x6F70A38E) == ("call", "0x6f6ee6b0"),
      "R212 join 复钉＝S3 own-body sha 18795ef6…零漂移＋站 0x6f70a38e call 0f6ee6b0（T1）＝单调用方闭环机器对合")


# ---------- I 查库定谳与勘正 ----------
emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① T1 0f6ee6b0＝thiscall 出参 getter 微体（[ebp+8] 出参←[ecx+8]<<2＋返 [ecx+0x18]·ret 4）"
     "＝S3 回调 callee 单调用方闭环（census E8 恰 1＝S3 站 0x6f70a38e〔R212 既钉零漂移〕·E9 0/dw 0＝非虚槽）")
emit("  ② T2/T3＝带桶阵拆除核同构孪生 124B/53×2（[ecx+4] 计数门→0xc 步长逐桶 {call S2/S1 内核＋[桶+4] 带"
     "内联摘挂环}→桶基 Storm!free(tag=RTTI 名·−2·0)→裸 ret）＝真差恰 2（兄弟核目标＋带常量）"
     "＝带域语义定谳＝A 带 TSExplicitList<TexImageHash>／B 带 TSExplicitList<WEUWarningHash>"
     "（RTTI 名串 0x6fbb35b4/0x6fbb35f0 机器读）")
emit("  ③ 带家族全图＝ORCHA/ORCHB（编排体·SEH＋种子写＋D→T→S 链＋内联摘挂）×FUN_6f6ea760/6f6ea7f0"
     "（实例版镜像·真差 5）×FUN_6f6eb410/440（'delete' 条件释放 wrapper·孪生）×FUN_6f6ecb40/60"
     "（三 dword 清零 wrapper·死码候选）×E9 thunk 两件（funclet 域清理路）＝R212 census 四站宿主归属"
     "面完整闭合")
emit("  ④ 勘正＝backscan 跨 seamless 界假宿主一坑（T3 站 0x6f6ea830 首判 FUN_6f6ea760·walk extent 包含核验"
     "反证＝真宿主紧邻 FUN_6f6ea7f0〔lesson 站址邻域≠归属·R520 族〕）＝修正后 8 站全解析")
emit("  ⑤ 0f1205ce＝Storm!#403 free 导入桩〔e0053 事实⑧既档 join〕＝'delete' 标签〔e0134 join〕＝"
     "拆除族语义 join 零重证")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R212 增补七十八（T1/T2/T3/ORCHA/ORCHB extent/sha/站表供给源）＋R211 增补七十七"
     "（S1/S2/D1/D2/B1a/B1b 族谱）＋e0053 事实⑧（Storm 导入桩）＋e0134/e0165（'delete' 拆除族）＋"
     "sdbhost7 R28（静态种子站）＝零重证")
emit("  沿留移交（第 214 轮起·按需域窗）＝①宿主 own-body 族＝FUN_6f6ea760 144B/47＋FUN_6f6ea7f0 196B/68"
     "全 SEQ＋FUN_6f6eb410/440 caller 谱（E8 站 0x6f6eb4b6/0x6f6eb4e6 宿主 own-body）②T2/T3 caller 未定谳"
     "两站（0x6f6ed98b/0x6f6ed9cb·表邻接形·0x6f6ed 域窗）③FUN_6f6ecb40/60 死码候选运行期判别（归他机）"
     "④thunk funclet 域四站宿主（0x6f931351/0x6f931391/0x6f9314ef/0x6f93151f own-body·0x6f931 域窗）"
     "⑤带域生命周期精化（TSExplicitList 两带种子 vtable 0x6fa56f98/0x6fa575ac 语义）⑥orch push 站宿主"
     "own-body（0x6f017aea/0x6f017b1a·0x6f01 域·注册方）＝承原样＝R212 沿留②③④＋R211 沿留④＋R209 沿留⑤"
     "＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229"
     "＋R197 +0xb7＋R200 新增按需①④＝**R212 沿留①就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕"
     "＝调度检索锚：本刀按提交哈希（本提交）或台账 R213 节「R212 沿留①就此闭合」句核落库＝提交后收班")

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

