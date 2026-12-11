#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279f 主探针（AUDIO-EV6 纯取证窗 2026-12-12，零桥 capstone）：SM 控制台命令族缺席面定谳——
  ① 注册站计数定谳：重建体 FUN_6f339df0 内 FUN_6f179ce0 调用站恰 11（勘正 e0279d 摘要 L13「9 站」与
     增补⑯①「回调 10 个」两读法；e0279d_static 探针 sm-band 清单 10 件漏 0x6f320990）；
  ② 名↔处理函数配对表：11 对（ecx=名串指针互异 11 值、edx=旗 {0,1,2}、栈参 (X,0,回调,0,0)，
     X∈{0,&8,&3,&3,&4} dword 常量槽）——勘正增补⑯① 名单（ChannelVolumes/SMReloadCustomSLK/SMAmbience/
     「ChannelVolume(0x6f3208a0)」四记法无站对应）；
  ③ 处理体逐体：11 体全量逐指令转录（体级零未取；R19 移交件＝置位原语 FUN_6f339a60 另一调用站
     0x6f3208d1 宿主＝FUN_6f3208c0 SMEnable 体）。
钉值纪律：全部期望值机械引用真实字节（先跑后钉）；哈希门 Game.dll e04d1716…。
用法：python -I probe_e0279f_audio_ev6.py [--write]
摘要：evidence/summaries/e0279f-audio-ev6.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279f-audio-ev6.txt")
out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def norm(text):
    return re.sub(r"\s+", "", text)


def body_insns(img, va, cap=0x80):
    """体级指令列：自 va 起逐条解码，含首条 ret 即止（叶体完备转录）。"""
    seq = []
    for ins in img.dis(va, cap):
        seq.append((ins.address, "%s %s" % (ins.mnemonic, ins.op_str)))
        if ins.mnemonic.startswith("ret"):
            break
    return seq


# ── 期望钉值（机械观测，先跑后钉）──────────────────────────────────────────
REG_BODY = 0x6F339DF0
TEAR_BODY = 0x6F33D380
FN_REGISTER = 0x6F179CE0
FN_UNREGISTER = 0x6F179E60
# (站址, ecx=名串址, edx=旗, 栈参1 X, 回调)
REG_SITES = [
    (0x6F33A05A, 0x6F989C3C, 0, 0, 0x6F320970),
    (0x6F33A079, 0x6F989C48, 1, 0x6F989C24, 0x6F320920),
    (0x6F33A098, 0x6F989C4C, 1, 0x6F989C24, 0x6F320950),
    (0x6F33A0B7, 0x6F989C50, 1, 0x6F989C24, 0x6F320900),
    (0x6F33A0D0, 0x6F989C60, 0, 0, 0x6F320980),
    (0x6F33A0EF, 0x6F989C74, 1, 0x6F989C28, 0x6F3208C0),
    (0x6F33A10E, 0x6F989C80, 1, 0x6F989C28, 0x6F3208A0),
    (0x6F33A12D, 0x6F989C8C, 2, 0x6F989C2C, 0x6F320880),
    (0x6F33A14C, 0x6F989C9C, 1, 0x6F989C24, 0x6F3208E0),
    (0x6F33A16B, 0x6F989CAC, 1, 0x6F989C28, 0x6F320990),
    (0x6F33A18A, 0x6F989CB8, 1, 0x6F989C38, 0x6F320860),
]
NAMES = ["SMReload", "ps", "ptm", "SMLoadCustomSLK", "SMUnloadCustomSLK", "SMEnable",
         "SMDisable", "ChannelVolume", "SMEnvironment", "SMVerbose", "SM3DVolumeScale"]
TEAR_SITES = [0x6F33D3B6, 0x6F33D3C0, 0x6F33D3CA, 0x6F33D3D4, 0x6F33D3DE,
              0x6F33D3E8, 0x6F33D3F2, 0x6F33D3FC, 0x6F33D406, 0x6F33D410, 0x6F33D41A]
X_DWORDS = [(0x6F989C24, 8), (0x6F989C28, 3), (0x6F989C2C, 3),
            (0x6F989C30, 4), (0x6F989C34, 3), (0x6F989C38, 4)]
# 处理体全量逐指令（(addr, "mnemonic op_str")；norm 化匹配）
BODIES = {
    0x6F320860: [(0x6F320860, "push ebp"), (0x6F320861, "mov ebp, esp"),
                 (0x6F320863, "movss xmm0, dword ptr [ebp + 8]"), (0x6F320868, "push ecx"),
                 (0x6F320869, "movss dword ptr [esp], xmm0"), (0x6F32086E, "call 0x6f145160"),
                 (0x6F320873, "xor eax, eax"), (0x6F320875, "pop ebp"), (0x6F320876, "ret")],
    0x6F320880: [(0x6F320880, "push ebp"), (0x6F320881, "mov ebp, esp"),
                 (0x6F320883, "movss xmm0, dword ptr [ebp + 0xc]"), (0x6F320888, "push ecx"),
                 (0x6F320889, "mov ecx, dword ptr [ebp + 8]"),
                 (0x6F32088C, "movss dword ptr [esp], xmm0"), (0x6F320891, "call 0x6f33ccd0"),
                 (0x6F320896, "xor eax, eax"), (0x6F320898, "pop ebp"), (0x6F320899, "ret")],
    0x6F3208A0: [(0x6F3208A0, "push ebp"), (0x6F3208A1, "mov ebp, esp"),
                 (0x6F3208A3, "mov ecx, dword ptr [ebp + 8]"), (0x6F3208A6, "mov eax, 1"),
                 (0x6F3208AB, "shl eax, cl"), (0x6F3208AD, "xor edx, edx"),
                 (0x6F3208AF, "mov ecx, eax"), (0x6F3208B1, "call 0x6f3399d0"),
                 (0x6F3208B6, "xor eax, eax"), (0x6F3208B8, "pop ebp"), (0x6F3208B9, "ret")],
    0x6F3208C0: [(0x6F3208C0, "push ebp"), (0x6F3208C1, "mov ebp, esp"),
                 (0x6F3208C3, "mov ecx, dword ptr [ebp + 8]"), (0x6F3208C6, "mov eax, 1"),
                 (0x6F3208CB, "shl eax, cl"), (0x6F3208CD, "xor edx, edx"),
                 (0x6F3208CF, "mov ecx, eax"), (0x6F3208D1, "call 0x6f339a60"),
                 (0x6F3208D6, "xor eax, eax"), (0x6F3208D8, "pop ebp"), (0x6F3208D9, "ret")],
    0x6F3208E0: [(0x6F3208E0, "push ebp"), (0x6F3208E1, "mov ebp, esp"),
                 (0x6F3208E3, "mov ecx, dword ptr [ebp + 8]"), (0x6F3208E6, "test ecx, ecx"),
                 (0x6F3208E8, "je 0x6f3208f4"), (0x6F3208EA, "cmp byte ptr [ecx], 0"),
                 (0x6F3208ED, "je 0x6f3208f4"), (0x6F3208EF, "call 0x6f33afa0"),
                 (0x6F3208F4, "xor eax, eax"), (0x6F3208F6, "pop ebp"), (0x6F3208F7, "ret")],
    0x6F320900: [(0x6F320900, "push ebp"), (0x6F320901, "mov ebp, esp"),
                 (0x6F320903, "mov ecx, dword ptr [ebp + 8]"), (0x6F320906, "xor edx, edx"),
                 (0x6F320908, "call 0x6f33a6d0"), (0x6F32090D, "xor eax, eax"),
                 (0x6F32090F, "pop ebp"), (0x6F320910, "ret")],
    0x6F320920: [(0x6F320920, "push ebp"), (0x6F320921, "mov ebp, esp"),
                 (0x6F320923, "push 1"), (0x6F320925, "push 0"), (0x6F320927, "push 0"),
                 (0x6F320929, "push 0"), (0x6F32092B, "push 0"), (0x6F32092D, "push 0"),
                 (0x6F32092F, "push 0"), (0x6F320931, "push ecx"),
                 (0x6F320932, "mov ecx, dword ptr [ebp + 8]"), (0x6F320935, "xor edx, edx"),
                 (0x6F320937, "mov dword ptr [esp], 0x3f800000"), (0x6F32093E, "push 0x7f"),
                 (0x6F320940, "push 0"), (0x6F320942, "push 0"), (0x6F320944, "push 0"),
                 (0x6F320946, "call 0x6f144e30"), (0x6F32094B, "xor eax, eax"),
                 (0x6F32094D, "pop ebp"), (0x6F32094E, "ret")],
    0x6F320950: [(0x6F320950, "push ebp"), (0x6F320951, "mov ebp, esp"),
                 (0x6F320953, "mov ecx, dword ptr [ebp + 8]"), (0x6F320956, "xor edx, edx"),
                 (0x6F320958, "call 0x6f33bb90"), (0x6F32095D, "xor eax, eax"),
                 (0x6F32095F, "pop ebp"), (0x6F320960, "ret")],
    0x6F320970: [(0x6F320970, "call 0x6f33c300"), (0x6F320975, "xor eax, eax"),
                 (0x6F320977, "ret")],
    0x6F320980: [(0x6F320980, "call 0x6f33d9d0"), (0x6F320985, "xor eax, eax"),
                 (0x6F320987, "ret")],
    0x6F320990: [(0x6F320990, "push ebp"), (0x6F320991, "mov ebp, esp"),
                 (0x6F320993, "xor edx, edx"), (0x6F320995, "cmp dword ptr [ebp + 8], edx"),
                 (0x6F320998, "je 0x6f3209c7"), (0x6F32099A, "mov eax, dword ptr [0x6fbe5a4c]"),
                 (0x6F32099F, "mov ecx, 0x6f989aa8"), (0x6F3209A4, "mov dword ptr [0x6fb69490], eax"),
                 (0x6F3209A9, "call 0x6f179f20"), (0x6F3209AE, "mov eax, dword ptr [0x6fb69490]"),
                 (0x6F3209B3, "push 0x6f989aa8"), (0x6F3209B8, "push 1"), (0x6F3209BA, "push eax"),
                 (0x6F3209BB, "mov ecx, dword ptr [eax]"), (0x6F3209BD, "call dword ptr [ecx + 0xc]"),
                 (0x6F3209C0, "add esp, 0xc"), (0x6F3209C3, "xor eax, eax"),
                 (0x6F3209C5, "pop ebp"), (0x6F3209C6, "ret")],
}
ADJ_HOSTS = [0x6F35D2D0, 0x6F707F00, 0x6F736200, 0x6F743AA0, 0x6F743AA0]
REG_WIN_LO, REG_WIN_HI = 0x6F339DF0, 0x6F33A200


def extract_site_args(img, site):
    """站前窗口解码：以上一 call 为界，抽 (push 序列, ecx imm, edx imm) 机械读数。"""
    ins_list = []
    for ins in img.dis(site - 0x30, 0x30):
        if ins.address >= site:
            break
        ins_list.append(ins)
    last_call = -1
    for i, ins in enumerate(ins_list):
        if ins.mnemonic == "call":
            last_call = i
    pushes, ecx, edx = [], None, None
    for ins in ins_list[last_call + 1:]:
        m, o = ins.mnemonic, ins.op_str
        if m == "push" and (o.startswith("0x") or o.isdigit()):
            pushes.append(int(o, 16))
        elif m == "mov" and o.startswith("ecx, 0x"):
            ecx = int(o.split(", ")[1], 16)
        elif m == "mov" and o.startswith("edx, "):
            edx = int(o.split(", ")[1], 16)
        elif m == "xor" and o == "edx, edx":
            edx = 0
    return pushes, ecx, edx


def main():
    img = Image(DLL)
    check("f0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])

    # ① 注册站枚举
    sites_all = img.find_calls(FN_REGISTER)
    sites = [a for a in sites_all if REG_WIN_LO <= a < REG_WIN_HI]
    check("f1:reg-total", len(sites_all) == 16, "%d" % len(sites_all))
    check("f1:reg-sites-11", [r[0] for r in REG_SITES] == sites, "%s" % [hex(a) for a in sites])
    check("f1:reg-hosts", all(img.host_entry(r[0]) == REG_BODY for r in REG_SITES),
          str([hex(img.host_entry(r[0])) for r in REG_SITES]))
    adj = [a for a in sites_all if not (REG_WIN_LO <= a < REG_WIN_HI)]
    check("f1:adj-hosts", len(adj) == 5 and
          [img.host_entry(a) for a in adj] == ADJ_HOSTS,
          "%s" % [hex(img.host_entry(a)) for a in adj])

    # ② 每站实参机械抽取 vs 钉值（ecx 名／edx 旗／push 序列 [0,0,回调,0,X]）
    for i, (site, name_va, flag, x_va, cb) in enumerate(REG_SITES):
        pushes, ecx, edx = extract_site_args(img, site)
        want = [0, 0, cb, 0, x_va]
        check("f2:site%d-args" % i, pushes == want and ecx == name_va and edx == flag,
              "site %s pushes=%s ecx=%s edx=%s want=%s" %
              (hex(site), [hex(p) for p in pushes], hex(ecx or 0), edx, [hex(p) for p in want]))
    # ② 名串互异 11 值
    names = [img.cstr(r[1]) for r in REG_SITES]
    check("f3:names", names == NAMES, "%s" % names)
    check("f3:names-distinct", len(set(r[1] for r in REG_SITES)) == 11)
    # ② X dword 常量槽
    for va, want in X_DWORDS:
        check("f4:x-%s" % hex(va), img.u32(va) == want, "%s" % hex(img.u32(va)))
    # ② 名带邻接（界外）
    check("f4:band-adjacent", img.cstr(0x6F989CC8) == "MusicToggle",
          repr(img.cstr(0x6F989CC8)))

    # ①/② 注销站枚举＋同序回调（拆除体无标准序言＝int3 体界定位，e0279d 同法）
    tear_all = img.find_calls(FN_UNREGISTER)
    tear = [a for a in tear_all if TEAR_BODY <= a < 0x6F33D420]
    check("f5:tear-total", len(tear_all) == 16, "%d" % len(tear_all))
    check("f5:tear-sites-11", tear == TEAR_SITES, "%s" % [hex(a) for a in tear])
    check("f5:tear-hosts", all(S.locate(img, a)[0] == TEAR_BODY for a in TEAR_SITES),
          str([hex(S.locate(img, a)[0]) for a in TEAR_SITES]))
    tear_cbs = []
    for a in TEAR_SITES:
        prev = img.dis(a - 5, 1)
        ok = prev and prev[0].mnemonic == "mov" and prev[0].op_str.startswith("ecx, 0x")
        tear_cbs.append(int(prev[0].op_str.split(", ")[1], 16) if ok else None)
    want_cbs = [r[4] for r in REG_SITES]
    check("f5:tear-order-same", tear_cbs == want_cbs,
          "%s vs %s" % ([hex(c) for c in tear_cbs if c], [hex(c) for c in want_cbs]))

    # ③ 回调 imm32 引用对恰 2（注册带 push＋注销带 mov；含 EV4 清单漏件 0x6f320990）
    for cb in want_cbs:
        refs = img.imm_refs(cb)
        pairs = []
        for addr, text in refs:
            m = text.split(" ", 1)[0]
            pairs.append((addr, m))
        good = (len(pairs) == 2 and pairs[0][1] == "push" and 0x6F33A000 <= pairs[0][0] < 0x6F33A200
                and pairs[1][1] == "mov" and 0x6F33D380 <= pairs[1][0] < 0x6F33D420)
        check("f6:cbpair-%s" % hex(cb), good, str([(hex(a), k) for a, k in pairs]))

    # ③ 处理体全量逐指令转录（11 体）
    for cb, want in sorted(BODIES.items()):
        got = body_insns(img, cb)
        ok = len(got) == len(want) and all(
            g[0] == wv[0] and norm(g[1]) == norm(wv[1]) for g, wv in zip(got, want))
        check("f7:body-%s" % hex(cb), ok,
              "got=%s" % [(hex(a), t) for a, t in got][:6])
    # ③ SMVerbose 报告串
    check("f7:verbose-str", img.cstr(0x6F989AA8) == "Sound Manager is now in VERBOSE mode",
          repr(img.cstr(0x6F989AA8)))

    w("②乙 增补（AUDIO-EV6 定谳）：FUN_6f3208a0 两登记站回调宿主＝控制台命令族；重建体 FUN_6f339df0 内")
    w("  FUN_6f179ce0 注册站恰 11（全 .text 恰 16＝11 SM 族＋邻接 5 站宿主 {0x6f35d2d0/0x6f707f00/")
    w("  0x6f736200/0x6f743aa0×2} 非本族）——勘正：e0279d 摘要 L13「9 站」与详情档增补⑯①「回调 10 个」")
    w("  两读法皆不完备（真值 11；e0279d_static 探针 sm-band 清单 10 件漏 0x6f320990，其谓词对 11 件全成立）；")
    w("  拆除体 FUN_6f33d380 注销站同 11、注销序＝注册序。")
    w("配对表（真字节机械抽取；ecx=名串指针互异 11 值、edx=旗、栈参 (X,0,回调,0,0)）：")
    w("  0x6f33a05a SMReload(0x6f989c3c)          edx=0 X=0        → 0x6f320970")
    w("  0x6f33a079 ps(0x6f989c48)                edx=1 X=&8(0x6f989c24) → 0x6f320920")
    w("  0x6f33a098 ptm(0x6f989c4c)               edx=1 X=&8       → 0x6f320950")
    w("  0x6f33a0b7 SMLoadCustomSLK(0x6f989c50)   edx=1 X=&8       → 0x6f320900")
    w("  0x6f33a0d0 SMUnloadCustomSLK(0x6f989c60) edx=0 X=0        → 0x6f320980")
    w("  0x6f33a0ef SMEnable(0x6f989c74)          edx=1 X=&3(0x6f989c28) → 0x6f3208c0")
    w("  0x6f33a10e SMDisable(0x6f989c80)         edx=1 X=&3       → 0x6f3208a0")
    w("  0x6f33a12d ChannelVolume(0x6f989c8c)     edx=2 X=&3(0x6f989c2c) → 0x6f320880")
    w("  0x6f33a14c SMEnvironment(0x6f989c9c)     edx=1 X=&8       → 0x6f3208e0")
    w("  0x6f33a16b SMVerbose(0x6f989cac)         edx=1 X=&3       → 0x6f320990")
    w("  0x6f33a18a SM3DVolumeScale(0x6f989cb8)   edx=1 X=&4(0x6f989c38) → 0x6f320860")
    w("勘正：详情档增补⑯① 名单四记法无站对应＝{ChannelVolumes/SMReloadCustomSLK/SMAmbience/『ChannelVolume(")
    w("  0x6f3208a0)』}（0x6f3208a0＝SMDisable，②乙原判维持；真名单另有 ps/ptm/SMLoadCustomSLK/SMVerbose/")
    w("  SM3DVolumeScale 五件未被旧名单覆盖）；X=dword 常量槽 {0x6f989c24=8, 0x6f989c28=3, 0x6f989c2c=3,")
    w("  0x6f989c30=4, 0x6f989c34=3, 0x6f989c38=4}（语义未定谳＝沿留）；名带邻接 0x6f989cc8='MusicToggle'（界外）。")
    w("处理体全量逐指令（11 体叶级；调用面）：SM3DVolumeScale→FUN_6f145160（增补⑬ 距离因子钳写体）；")
    w("  ChannelVolume(ecx=通道,[ebp+0xc]=float)→FUN_6f33ccd0；SMDisable(位序 shl→清位 FUN_6f3399d0)＝")
    w("  e0279d 既有钉维持；SMEnable(位序 shl→置位 FUN_6f339a60，站 0x6f3208d1)＝AUDIO-W5R 移交件闭合")
    w("  （宿主＝FUN_6f3208c0）；SMEnvironment(串非空门)→FUN_6f33afa0；SMLoadCustomSLK(ecx)→FUN_6f33a6d0；")
    w("  ps→FUN_6f144e30（大栈参构造 [esp]=0x3f800000=1.0f＋push 0x7f…）；ptm(ecx)→FUN_6f33bb90；")
    w("  SMReload→FUN_6f33c300（3 指令体）；SMUnloadCustomSLK→FUN_6f33d9d0（3 指令体）；SMVerbose＝")
    w("  [ebp+8] 非零门→[0x6fb69490]=[0x6fbe5a4c]→FUN_6f179f20(ecx=0x6f989aa8)→虚槽 call [ecx+0xc]")
    w("  (push 'Sound Manager is now in VERBOSE mode'@0x6f989aa8,1,eax)＝报告打印形。")
    w("callee 语义面（FUN_6f33ccd0/6f33afa0/6f33a6d0/6f144e30/6f33bb90/6f33c300/6f33d9d0/6f179f20）＝沿留他面；")
    w("  FUN_6f3399d0/FUN_6f339a60（增补⑮ 写站两体）/FUN_6f145160（增补⑬）在档零重证。")
    w("适用范围：静态字节（零桥 capstone 真字节；分发面 E-0328/注册注销体 e0279d 既有钉维持）；")
    w("  控制台运行期输入输出行为归 TR-HARNESS。")

    ok_all = all(ok for _n, ok in CHECKS)
    w("")
    w("自检 %d/%d PASS" % (sum(1 for _n, ok in CHECKS if ok), len(CHECKS)))
    text = "\n".join(out) + "\n"
    if WRITE:
        if not ok_all:
            print("SELFTEST FAIL — 拒写摘要")
            raise SystemExit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    else:
        sys.stdout.write(text)
    print("checks %d/%d" % (sum(1 for _n, ok in CHECKS if ok), len(CHECKS)))
    raise SystemExit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
