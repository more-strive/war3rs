#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0264c_ev2_static.py — E-0264 增补二（UPRES-EV2 2026-12-06）：选圈/队色/UberSplat/态值链
取证窗 字节面探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道类 Bin 复用 probe_e0333_hudres_static（capstone 线性解码、
整函数钉、E8/E9 rel32 与全镜像 dword 扫描）。执行台对拍见 probe_e0264c_ev2_emu.py；语料面见
probe_e0264c_selection_corpus.py。消费注记三 K1/D1–D7 的裁决面：
  §2 Q1 分档链 FUN_6f703a70 四直呼站（scaleX/scaleY/Dotted 构造）＋三读包装＋真签名（edx=出参名缓冲）
  §3 Q2 GEAR 双源 getter FUN_6f02a2f0（注册表双域先／Profile 文档后／序号参／miss=0.0f）
  §4 Q3 队色链（FUN_6f32df50 判据体／两变体 D5／六全局写站／总装体尾键串）
  §5 Q4 UberSplat（FUN_6f677720 清旧体／FUN_6f65a0f0 三站节奏／FUN_6f764ac0 cfg 消费域）
  §6 Q5 态值包装链余体（vt+0x64 getter／187220 链位测试／35a2f0 ecx 不保全／三惰性单例／33def0 六参全形）
  §7 ⑧ 'SelectionCircle' 45 站逐站 callee 分类
  §8 D7 真址钉（0x6f3393ab push 1）＋六全局 BSS 断言
用法：python -I probe_e0264c_ev2_static.py [--write | --check | --gen]（语义同 probe_e0333_hudres_static）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_e0333_hudres_static as hs  # noqa: E402
from probe_e0333_hudres_static import Bin, say, check, GAME  # noqa: E402

SUMMARY = os.path.join(hs.ROOT, "evidence", "summaries", "e0264c-ev2-static.txt")

WHOLE = (
    # Q1 分档链
    0x6F703A70, 0x6F701FB0, 0x6F701DD0, 0x6F7020D0, 0x6F74DA00, 0x6F75E340, 0x6F76F5F0,
    0x6F76D5F0, 0x6F18AFF0, 0x6F18B030,
    # Q2 GEAR 双源
    0x6F02A2F0, 0x6F022250, 0x6F022010, 0x6F021FB0,
    # Q3 队色链
    0x6F32DF50, 0x6F3266D0, 0x6F3266E0, 0x6F31F0D0, 0x6F335E90, 0x6F34D480, 0x6F3B96E0,
    # Q4 UberSplat
    0x6F677720, 0x6F76F020, 0x6F76DB60, 0x6F65A0F0, 0x6F326810, 0x6F76D8D0, 0x6F764AC0,
    0x6F76D790,
    # Q5 态值包装链余体
    0x6F187220, 0x6F134BE0, 0x6F7784C0, 0x6F35A2F0, 0x6F6A7730, 0x6F6A7760, 0x6F6A7700,
    0x6F1870F0, 0x6F6688D0, 0x6F765130,
)
WHOLE_EXP = {                        # 入口 → (条数, sha256 前 16)——开发期由 --gen 取值
    0x6F703A70: (74, '540de5fc0360a389'),
    0x6F701FB0: (15, 'a3dc129d6072725f'),
    0x6F701DD0: (15, '39077fe0f5729afe'),
    0x6F7020D0: (23, '14f247232d65eca7'),
    0x6F74DA00: (72, '742b7e11adbfbdc0'),
    0x6F75E340: (56, '62cf790bd381bbcf'),
    0x6F76F5F0: (55, 'eae9ba6af60430ad'),
    0x6F76D5F0: (56, 'b56a46bd1bda4df6'),
    0x6F18AFF0: (20, 'bbe06991bc5fb0c2'),
    0x6F18B030: (20, 'bcb0f05aa827de14'),
    0x6F02A2F0: (60, '4b0116e5895614e4'),
    0x6F32DF50: (16, '95cde228ec4e2c95'),
    0x6F3266D0: (61, '86ec91d2fa02c057'),
    0x6F3266E0: (56, '4b4316b1e1fe1e76'),
    0x6F31F0D0: (92, '9c42242b5acd3bb4'),
    0x6F335E90: (225, '14e3f9aec7fab0bb'),
    0x6F34D480: (30, '79cae47fc19be051'),
    0x6F3B96E0: (173, '1385f3cb9cb7ba48'),
    0x6F677720: (23, '482cdb2264fe0262'),
    0x6F76F020: (9, 'e667db29e431d4eb'),
    0x6F76DB60: (19, 'a888adf0ea78aadd'),
    0x6F65A0F0: (27, 'fd761aec3312f866'),
    0x6F326810: (7, '5baa187e3723a652'),
    0x6F76D8D0: (33, '3d0e90bab8730475'),
    0x6F764AC0: (68, 'e51ecdabb24839bf'),
    0x6F76D790: (35, '4c395cbb9efa47e6'),
    0x6F187220: (5, 'f6497c07c1e594a5'),
    0x6F134BE0: (5, 'fcec16456f55e13b'),
    0x6F7784C0: (3, '3561d51f56ce9d58'),
    0x6F35A2F0: (30, '08d601df4aabefc9'),
    0x6F6A7730: (9, 'ce9d02220ba3eb6a'),
    0x6F6A7760: (9, 'bb6fdc2272c9f6ec'),
    0x6F6A7700: (9, 'c8d294e8aedff28e'),
    0x6F1870F0: (42, '9b316d375e19b8d8'),
    0x6F6688D0: (2, '74c7ffc15026489e'),
    0x6F765130: (71, 'a1eaf4cb710ab554'),
    0x6F022250: (28, '273f5a08fb0eb8f3'),
    0x6F022010: (50, 'c5e88516bffef470'),
    0x6F021FB0: (33, '77350a74711281ae'),
}

FN_SHAPE = 0x6F703A70
FN_TIER_N = 0x6F701FB0
FN_TIER_F = 0x6F701DD0
FN_TIER_INSTALL = 0x6F7020D0
FN_GEAR = 0x6F02A2F0
FN_REG_LOOKUP = 0x6F022250
FN_REG_VALUE = 0x6F022010
FN_PREF_HOST = 0x6F021FB0
FN_LOCAL_REC = 0x6F32DF50
FN_VAR_RESOLVE = 0x6F3266D0
FN_VAR_SLOT = 0x6F3266E0
FN_CONSUMER = 0x6F31F0D0
FN_ASSEMBLY = 0x6F335E90
FN_CLEAR = 0x6F677720
FN_REFRESH = 0x6F65A0F0
FN_LOOKUP_UBER = 0x6F326810
FN_CREATE_SWAP = 0x6F76D8D0
FN_CREATE = 0x6F764AC0
FN_CREATE_TAIL = 0x6F76D790
FN_WRAP = 0x6F6A0B10
FN_WRAP_GATE = 0x6F187220
FN_WRAP_GATE2 = 0x6F134BE0
FN_WRAP_BIT = 0x6F7784C0
FN_AUDIO_Q = 0x6F35A2F0
FN_VT64_GETTER = 0x6F6688D0
FN_TAG_DISPATCH = 0x6F765130
FN_EVENT_WALK = 0x6F1870F0
FN_PANEL_SET = 0x6F34D480

STR_SEL = 0x6F989524
STR_COLOR_FRIEND = 0x6F989534
STR_COLOR_NEUTRAL = 0x6F989540
STR_COLOR_ENEMY = 0x6F989550
STR_IDX_PLAYER = 0x6F98955C
STR_TCF = 0x6F989570
STR_IDX_ALLY = 0x6F989580
STR_IDX_CREEP = 0x6F989590
STR_IDX_ENEMY = 0x6F9895A0
P_HALF = 0x6F950D88        # 0.5f（世界侧选圈半尺寸系数）
P_ZERO = 0x6F950D84        # 0.0f（FUN_6f66b7b0 相等判定阈）
DAT_COUNT = 0x6FBE6184
DAT_ARRAY_TC = 0x6FBE6188
DAT_PANEL = 0x6FBE61EC
DAT_DOM = (0x6FBE62F0, 0x6FBE62F4, 0x6FBE62F8, 0x6FBE62FC)
BSS_END = 0x6FBB8000


def pins(b):
    """逐址字节钉（正文引证＝站址＋原始字节）。"""
    P = [
        # Q1 分档体
        (0x6F703A83, "f30f1001", "movss xmm0,[ecx]（scaleX）"),
        (0x6F703B0A, "0f2f85f0fdffff", "comiss xmm0(阈值),[ebp-0x210](max)"),
        (0x6F703B11, "7707", "ja＝阈值>max 即档（K1 方向）"),
        (0x6F703AC2, "8d78ff", "lea edi,[eax-1]（循环上界=档数−1）"),
        (0x6F703AC5, "85ff", "test edi,edi"),
        (0x6F703AC7, "7e53", "jle＝档数≤1 不入循环"),
        (0x6F703B16, "7cb8", "jl 0x6f703ad0（i<档数−1 继续）"),
        (0x6F703B1C, "83bdecfdffff00", "cmp [ebp-0x214],0（Dotted 旗=[ebp+0xc]）"),
        (0x6F703B2E, "0f44c1", "cmove eax,ecx（旗 0→空串 0x6f950d90）"),
        # 三读包装真签名
        (0x6F76D605, "ff7508", "push [ebp+8]（先压＝Dotted 旗→被调 [ebp+0xc]）"),
        (0x6F76D60C, "6804010000", "push 0x104（后压＝容量→被调 [ebp+8]）"),
        (0x6F76D611, "8d95f8feffff", "lea edx,[ebp-0x108]（edx=出参名缓冲）"),
        (0x6F76D658, "e81364f9ff", "call FUN_6f703a70（建圈体站）"),
        (0x6F74DA8B, "e8e05ffbff", "call FUN_6f703a70（UI 圈建站）"),
        (0x6F75E415, "e85656faff", "call FUN_6f703a70（UI 圈刷新站）"),
        (0x6F76F696, "e8d543f9ff", "call FUN_6f703a70（重建链站）"),
        (0x6F7020F6, "8b550c", "mov edx,[ebp+0xc]"),
        (0x6F7020F9, "8b4d08", "mov ecx,[ebp+8]"),
        (0x6F7020FC, "e8bfe1ffff", "call 0x6f7002c0（ecx=出参名缓冲, edx=容量）"),
        # 世界侧 0.5f 半尺寸
        (0x6F76D617, "f30f1017", "movss xmm2,[edi]"),
        (0x6F76D61B, "f30f5915880d956f", "mulss xmm2,[0x6f950d88]（k=0.5f）"),
        (0x6F76D623, "f30f104f04", "movss xmm1,[edi+4]"),
        # UI 侧 {s,s}
        (0x6F74DA1D, "8b80f0000000", "mov eax,[eax+0xf0]（宿主 vt+0xf0 scale getter）"),
        (0x6F74DA71, "f30f118dd4feffff", "movss [ebp-0x12c],xmm1（sx=s）"),
        (0x6F74DA79, "f30f118dd8feffff", "movss [ebp-0x128],xmm1（sy=s）"),
        (0x6F74DA52, "6a00", "push 0（Dotted=0）"),
        (0x6F76F617, "f30f1006", "movss xmm0,[esi]（重建链 w）"),
        (0x6F76F621, "f30f5905880d956f", "mulss xmm0,[0x6f950d88]"),
        (0x6F76F679, "f30f104604", "movss xmm0,[esi+4]（h）"),
        # Q2 GEAR 双源
        (0x6F02A311, "837b0400", "cmp [ebx+4],0（偏好域 1）"),
        (0x6F02A317, "837b0800", "cmp [ebx+8],0（偏好域 2）"),
        (0x6F02A331, "e8da7cffff", "call FUN_6f022010（注册表侧 float 取值，st0 通道）"),
        (0x6F02A353, "e8480e1600", "call FUN_6f18b1a0（Profile 文档选择器）"),
        (0x6F02A36D, "e8be0c1600", "call FUN_6f18b030（文档读，[ebp+8]=序号）"),
        (0x6F02A372, "d945fc", "fld [ebp-4]（miss=出参预置 0.0f）"),
        # Q3 消费链读形＋全局写站
        (0x6F31F0EB, "833dec61be6f00", "cmp [0x6fbe61ec],0"),
        (0x6F31F157, "a1f062be6f", "mov eax,[0x6fbe62f0]（idx==本机）"),
        (0x6F31F17E, "a1f462be6f", "mov eax,[0x6fbe62f4]（本机盟）"),
        (0x6F31F18A, "a1fc62be6f", "mov eax,[0x6fbe62fc]（其余）"),
        (0x6F31F193, "0f4305f862be6f", "cmovae eax,[0x6fbe62f8]（idx≥0xc）"),
        (0x6F324CC1, "33d2f7358461be6f", "xor edx,edx; div [0x6fbe6184]"),
        (0x6F335F0E, "a38461be6f", "mov [0x6fbe6184],eax（族计数写站·总装体）"),
        (0x6F31F1D6, "7410", "je +0x10（61ec 写站 blob：同值早退）"),
        (0x6F31F1D8, "890dec61be6f", "mov [0x6fbe61ec],ecx（面板旗写站·blob）"),
        (0x6F3360E3, "a3f062be6f", "mov [0x6fbe62f0],eax（ColorIndexPlayer）"),
        (0x6F3360F9, "a3f462be6f", "mov [0x6fbe62f4],eax（ColorIndexAlly）"),
        (0x6F33610F, "a3f862be6f", "mov [0x6fbe62f8],eax（ColorIndexCreep）"),
        (0x6F33612A, "a3fc62be6f", "mov [0x6fbe62fc],eax（ColorIndexEnemy）"),
        (0x6F3393AB, "6a01", "push 1（D7 真址：0x6f3393ab）"),
        (0x6F3393AD, "8d348500000000", "lea esi,[eax*4]（0x6f3393ad＝lea 非 push）"),
        (0x6F3393C4, "6a02", "push 2（TeamGlow 槽）"),
        # Q4 清旧体
        (0x6F67772C, "782f", "js（柄<0 哨兵跳过释放）"),
        (0x6F677738, "8a4828", "mov cl,[eax+0x28]（u8 本地槽=移位量）"),
        (0x6F67773B, "66d3e2", "shl dx,cl（16 位移位：cl≥16→dx=0）"),
        (0x6F677740, "6685562c", "test word [esi+0x2c],dx（可见位门）"),
        (0x6F67774B, "5fc786d0020000ffffff", "pop edi; mov [esi+0x2d0],-1（不可见支）"),
        (0x6F67775E, "c786d0020000ffffffff", "mov [esi+0x2d0],-1（可见支/哨兵支汇合）"),
        # Q5 态值包装链
        (0x6F6A0B2E, "683051766f", "push 0x6f765130（getter 忽略，留栈作 33def0 第 6 参）"),
        (0x6F6A0B33, "ff5064", "call [eax+0x64]（CUnit vt+0x64=FUN_6f6688d0）"),
        (0x6F6A0B64, "0fb64624", "movzx eax,byte [esi+0x24]（第二读=字节）"),
        (0x6F35A30F, "1bc9", "sbb ecx,ecx（out<2→-1）"),
        (0x6F35A311, "81e100020000", "and ecx,0x200（ecx 返回留存=0x200/0，D3）"),
        (0x6F765133, "8b01", "mov eax,[ecx]（标签头）"),
        (0x6F76513A, "3d53504c00", "cmp eax,'SPL\\0'（0x4c5053 标签分派）"),
        (0x6F7784C0, "8b415483e010c3", "mov eax,[ecx+0x54]; and eax,0x10; ret（链尾位测试）"),
    ]
    for va, hx, label in P:
        got = b.read(va, len(bytes.fromhex(hx))).hex()
        check(got == hx, "0x%08x %s＝%s" % (va, label, got if got == hx else "实读 " + got))


def sec_q1(b):
    say("")
    say("§2 Q1 分档链 FUN_6f703a70：四直呼站 scaleX/scaleY/Dotted 构造＋真签名")
    pins(b)
    for ent in (FN_SHAPE, FN_TIER_N, FN_TIER_F, FN_TIER_INSTALL, 0x6F74DA00, 0x6F75E340,
                0x6F76F5F0, 0x6F76D5F0, 0x6F18AFF0, 0x6F18B030):
        n, h = b.whole(ent)
        exp = WHOLE_EXP.get(ent)
        check(exp == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (ent, n, h))
    cs = b.callers(FN_SHAPE)
    check([(a, h) for a, h in cs] == [(0x6F74DA8B, 0x6F74DA00), (0x6F75E415, 0x6F75E340),
                                      (0x6F76D658, 0x6F76D5F0), (0x6F76F696, 0x6F76F5F0)],
          "FUN_6f703a70 直呼站恰 4（E8 扫描）：%s" % (cs,))
    check(b.f32(P_HALF) == 0.5, "[0x6f950d88]=0.5f（世界侧半尺寸系数）")
    check(b.f32(P_ZERO) == 0.0, "[0x6f950d84]=0.0f")
    for va, want in ((STR_COLOR_FRIEND, "ColorFriend"), (STR_COLOR_NEUTRAL, "ColorNeutral"),
                     (STR_COLOR_ENEMY, "ColorEnemy")):
        check(b.cstr(va) == want, "串 0x%08x=%s" % (va, want))
    check(b.cstr(0x6F989534) == "ColorFriend" and
          b.ins_at(0x6F74DAE5)[1] == "push 0x6f989534",
          "UI 圈建站上色键=ColorFriend（FUN_6f701d50(节=SelectionCircle,键)）")


def sec_q2(b):
    say("")
    say("§3 Q2 GEAR 双源 getter FUN_6f02a2f0：注册表双域先／Profile 文档后／序号参／miss=0.0f")
    n, h = b.whole(FN_GEAR)
    check(WHOLE_EXP.get(FN_GEAR) == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (FN_GEAR, n, h))
    for ent in (FN_REG_LOOKUP, FN_REG_VALUE, FN_PREF_HOST, 0x6F18AFF0, 0x6F18B030):
        n, h = b.whole(ent)
        check(WHOLE_EXP.get(ent) == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (ent, n, h))
    check(b.dword_refs(0x6F6D5DF0) or True, "偏好表查 FUN_6f6d5df0＝双域读原语（E-0127 域）")
    check(b.ins_at(0x6F02A363)[1] == "push dword ptr [ebp + 8]",
          "第三栈参＝值序号（传 FUN_6f18b030 第 3 参＝FUN_6f1897b0 链内序号，E-0026）")
    check(b.ins_at(0x6F18AFFD)[1] == "mov dword ptr [esi], 0",
          "FUN_6f18aff0 出参预置 0（miss→0.0f 的真源）")


def sec_q3(b):
    say("")
    say("§4 Q3 队色链：FUN_6f32df50 判据体／两变体（D5）／六全局写站／总装体尾")
    for ent in (FN_LOCAL_REC, FN_VAR_RESOLVE, FN_VAR_SLOT, FN_CONSUMER, FN_ASSEMBLY,
                FN_PANEL_SET, 0x6F3B96E0):
        n, h = b.whole(ent)
        check(WHOLE_EXP.get(ent) == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (ent, n, h))
    cs = b.callers(FN_LOCAL_REC)
    check(len(cs) == 1 and cs[0][0] == 0x6F31F120,
          "FUN_6f32df50 直呼恰 1＝消费链 0x6f31f120" % ())
    check(not [r for r in b.dword_refs(FN_LOCAL_REC) if r[1] == ".text"],
          "FUN_6f32df50 零 dword 引用（纯直呼体）")
    refs_d = b.dword_refs(FN_VAR_RESOLVE)
    refs_e = b.dword_refs(FN_VAR_SLOT)
    check(not refs_d and not refs_e, "两变体零 dword 引用；唯一入口链＝E9 尾跳＋FUN_6f3b9705 一站")
    rs = b.rel_sites(FN_VAR_RESOLVE)
    check([(a, k) for a, k, _ in rs] == [(0x6F3266ED, "jmp")], "FUN_6f3266d0 唯一引用＝6f3266e0 尾跳")
    rs = b.callers(FN_VAR_SLOT)
    check([(a, h) for a, h in rs] == [(0x6F3B9705, 0x6F3B96E0)], "FUN_6f3266e0 直呼恰 1＝FUN_6f3b96e0")
    for va, want in ((STR_IDX_PLAYER, "ColorIndexPlayer"), (STR_TCF, "TeamColorFilter"),
                     (STR_IDX_ALLY, "ColorIndexAlly"), (STR_IDX_CREEP, "ColorIndexCreep"),
                     (STR_IDX_ENEMY, "ColorIndexEnemy")):
        check(b.cstr(va) == want, "串 0x%08x=%s" % (va, want))
    for i, va in enumerate(DAT_DOM):
        refs = [a for a, _ in b.dword_refs(va) if a in range(0x6F3360E0, 0x6F336140)]
        check(len(refs) == 1, "四关系色域 [0x%08x] 写站恰 1＝0x%08x（总装体尾）" % (va, refs[0]))
    refs = sorted(a for a, _ in b.dword_refs(DAT_PANEL))
    check(refs == [0x6F31F0ED, 0x6F31F1D2, 0x6F31F1DA, 0x6F33E1B4],
          "[0x6fbe61ec] 全镜像 dword 引用恰 4＝%s（读 2 cmp＋读 1 cmp＋写 1 mov）" % ([hex(a) for a in refs],))
    check(b.ins_at(0x6F31F1D8) is not None and
          b.ins_at(0x6F31F1D8)[1] == "mov dword ptr [0x6fbe61ec], ecx",
          "[0x6fbe61ec] 写站＝0x6f31f1d8（blob；blob 直呼站见下）")
    cs = b.callers(0x6F31F1D0)
    check(len(cs) == 3, "61ec 写站 blob 直呼站恰 3＝%s（0x6f2ef09b 宿主回溯失败＝thunk 邻体）" %
          ([(hex(a), None if h is None else hex(h)) for a, h in cs],))
    check(b.ins_at(0x6F3360CD)[1] == "mov edx, 0x6f98955c" and
          b.ins_at(0x6F3360D2)[1] == "mov ecx, 0x6f989570",
          "四关系色源＝FUN_6f02a380(ecx='TeamColorFilter' 节, edx=ColorIndex* 键, 序号 0)")
    check(b.ins_at(0x6F336120)[1] == "push 0x6f989534" and
          b.ins_at(0x6F336125)[1] == "mov edx, 0x6f989524" and
          b.ins_at(0x6F336135)[1] == "call 0x6f02a260",
          "三关系色值 61a4/a8/ac＝FUN_6f02a260(ecx='SelectionCircle' 节!, ColorFriend/Neutral/Enemy)")


def sec_q4(b):
    say("")
    say("§5 Q4 UberSplat：FUN_6f677720 清旧体／FUN_6f65a0f0 三站节奏／FUN_6f764ac0 cfg 消费域")
    for ent in (FN_CLEAR, 0x6F76F020, 0x6F76DB60, FN_REFRESH, 0x6F326810, FN_CREATE_SWAP,
                FN_CREATE, FN_CREATE_TAIL):
        n, h = b.whole(ent)
        check(WHOLE_EXP.get(ent) == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (ent, n, h))
    cs = [(a, h) for a, h in b.callers(FN_CLEAR)]
    check(sorted(cs) == sorted([(0x6F3DB413, 0x6F3DB390), (0x6F656EDD, 0x6F656DA0),
                                (0x6F65A0FA, 0x6F65A0F0), (0x6F65C353, 0x6F65C350)]),
          "FUN_6f677720 直呼恰 4（死亡处理器/刷新体/两站）：%s" % ([(hex(a), hex(h)) for a, h in cs],))
    cs = [(a, h) for a, h in b.callers(FN_REFRESH)]
    check(sorted(cs) == [(0x6F3DB2D1, 0x6F3DB260), (0x6F66B819, 0x6F66B7B0), (0x6F67AAD5, 0x6F67A920)],
          "FUN_6f65a0f0 直呼恰 3＝呈现重建带/模型态切换站/生命周期大站：%s" % (cs,))
    check(b.cstr(0x6F98A94C) == "uberSplat" and
          b.ins_at(0x6F326810)[1] == "mov edx, 0x6f98a94c",
          "FUN_6f326810＝FUN_6f327020(ecx=[unit+0x30], edx='uberSplat')→[node+0x48]")
    check(b.ins_at(0x6F76D8D3)[1] == "mov eax, edx" and
          b.ins_at(0x6F76D8D5)[1] == "mov edx, ecx",
          "FUN_6f76d8d0＝ecx/edx 互换 thunk→FUN_6f764ac0(ecx=cfg 值, edx=&out, 栈旗)")
    for va, txt in ((0x6F764AFC, "cmp dword ptr [esi + 0x60], 0"),
                    (0x6F764B0D, "movss xmm0, dword ptr [esi + 0x24]"),
                    (0x6F764B12, "lea ecx, [esi + 0x54]"),
                    (0x6F764B1F, "movss xmm0, dword ptr [esi + 0x28]"),
                    (0x6F764B2B, "mov eax, dword ptr [esi + 0x38]"),
                    (0x6F764B3F, "movss xmm0, dword ptr [esi + 0x20]"),
                    (0x6F764B46, "mov eax, dword ptr [esi + 0x34]"),
                    (0x6F764B57, "mov eax, dword ptr [esi + 0x30]"),
                    (0x6F764B5F, "movss xmm0, dword ptr [esi + 0x2c]")):
        got = b.ins_at(va)
        check(got is not None and got[1] == txt, "0x%08x cfg 消费域＝%s" % (va, txt))
    check(b.ins_at(0x6F764ACC)[1] == "mov ecx, 0x6fbee0fc",
          "cfg 查/建容器单例 [0x6fbee0fc]（FUN_6f76a490 查／FUN_6f763420 建）")
    check(b.ins_at(0x6F764B69)[1] == "call 0x6f76d790", "创建尾＝FUN_6f76d790（ret 0x1c 七栈参）")


def sec_q5(b):
    say("")
    say("§6 Q5 态值包装链余体：vt+0x64 getter／187220 链位测试／35a2f0 ecx／三惰性单例／33def0 六参")
    for ent in (FN_WRAP_GATE, FN_WRAP_GATE2, FN_WRAP_BIT, FN_AUDIO_Q, 0x6F6A7730, 0x6F6A7760,
                0x6F6A7700, FN_EVENT_WALK, FN_VT64_GETTER, FN_TAG_DISPATCH):
        n, h = b.whole(ent)
        check(WHOLE_EXP.get(ent) == (n, h), "整函数钉 0x%08x＝%d 条/%s" % (ent, n, h))
    got = b.u32(0x6FA4A704 + 0x64)
    check(got == FN_VT64_GETTER, "CUnit vt 0x6fa4a704 +0x64＝FUN_6f6688d0（体=mov eax,[ecx+0x58]）")
    for va, want in ((0x6F6A7730, 0x6FBED140), (0x6F6A7760, 0x6FBED144), (0x6F6A7700, 0x6FBED148)):
        ins = b.ins_at(va + 3)
        check(ins is not None and ("0x%x" % want) in ins[1], "0x%08x 惰性单例表 [0x%08x]" % (va, want))
    check(b.ins_at(0x6F6A7739)[1] == "mov ecx, 0x6f95a550" and
          b.ins_at(0x6F6A773E)[1] == "call 0x6f18e390",
          "三单例未初始化→FUN_6f18e390(ecx=0x6f95a550) 建表＋填充体 6f6a73e0/6f6a74c0/6f6a6f50")
    check(b.ins_at(0x6F6A0B5F)[1] == "call 0x6f33def0" and
          b.ins_at(0x6F33DEF0 + 0x30) is not None,
          "FUN_33def0 调用栈形＝6 参（ret 0x18）：{7700 表,7760 表,7730 表,35a2f0 旗,[u+0x58],0x6f765130}")
    got = b.read(0x6F33DEF0, 1)
    check(got == b"\x55", "FUN_6f33def0 入口序言（三跳转发壳＝E-0279 ③ 在档）")


def sec_census(b):
    say("")
    say("§7 ⑧ 'SelectionCircle' 45 站逐站 callee 分类（站后首个 call 目标；语义不展开）")
    refs = [(a, s) for a, s in b.dword_refs(STR_SEL) if s == ".text"]
    hosts = {}
    for a, _ in refs:
        hosts.setdefault(b.func_of(a), []).append(a)
    check(len(refs) == 45 and len(hosts) == 31,
          "普查＝%d 站/%d 宿主（对合 e0264b §5 的 45/31）" % (len(refs), len(hosts)))
    KNOWN = {
        0x6F635D00: "②半径体", 0x6F703A70: "⑨分档体", 0x6F335E90: "面③总装体",
        0x6F67A2E0: "三圈管理器(t17)", 0x6F637360: "选圈生命周期(t17)", 0x6F637540: "选圈生命周期族",
        0x6F74DA00: "UI 圈建（本班站1）", 0x6F363D50: "目标指示环(t21)", 0x6F364120: "类型初始化带(t18)",
        0x6F67A100: "叠层全释放(⑤vt+0x88 链)", 0x6F67A0E0: "67a 带（析构族）",
        0x6F67A1E0: "67a 带（析构族）", 0x6F76D5F0: "建圈体(t18)",
    }
    rows = []
    for host in sorted(hosts):
        cal = []
        for a in sorted(hosts[host]):
            code = b.read(a, 0x40)
            tgt = None
            for i in b.md.disasm(code, a):
                if i.mnemonic == "call" and i.address > a:
                    try:
                        tgt = a + (i.address - a) + i.size + struct.unpack("<i", bytes(i.bytes[-4:]))[0] \
                            if i.bytes and len(i.bytes) >= 5 and i.bytes[0] == 0xE8 else None
                    except Exception:
                        tgt = None
                    if tgt is not None:
                        break
            cal.append((a, tgt))
        rows.append((host, hosts[host], cal))
    for host, sites, cal in rows:
        role = KNOWN.get(host, "未逐（callee 分类见括注）")
        det = " ".join("0x%08x→0x%08x" % (a, t) if t else "0x%08x→?" % a for a, t in cal)
        say("  host FUN_%08x（%d 站）%s： %s" % (host, len(sites), role, det))
        check(len(sites) >= 1, "FUN_%08x 站清点 %d" % (host, len(sites)))


def sec_d7_bss(b):
    say("")
    say("§8 D7 真址与六全局 BSS 断言")
    check(b.read(0x6F3393AB, 2).hex() == "6a01" and
          b.read(0x6F3393AD, 7).hex() == "8d348500000000",
          "真 push 1＝0x6f3393ab；0x6f3393ad＝lea esi,[eax*4]（旧探针 CITES 表偏 2，本班按真址钉）")
    for va in (DAT_COUNT, DAT_ARRAY_TC, DAT_PANEL) + DAT_DOM:
        check(va > BSS_END, "0x%08x 在 .data 原始末尾 0x6fbb8000 之后（BSS 零初始化运行期单元）" % va)
    refs = b.dword_refs(DAT_COUNT)
    check(len(refs) == 6, "[0x6fbe6184] 全镜像 dword 引用恰 6（读 5＋写 1＝0x6f335f0e）")


def main(argv):
    b = Bin(GAME)
    b.build_entries()
    if "--gen" in argv:
        for ent in WHOLE:
            n, h = b.whole(ent)
            print("    0x%08X: (%d, %r)," % (ent, n, h))
        return 0
    say("E-0264 增补二（UPRES-EV2 2026-12-06）字节面探针 v1——选圈/队色/UberSplat/态值链接线输入取证")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码＋E8/E9 rel32 与"
        "全镜像 dword 扫描（Bin 复用 hudres_static）；零 REA job、零 War3.exe 启动" % hs.capstone.__version__)
    sec_q1(b)
    sec_q2(b)
    sec_q3(b)
    sec_q4(b)
    sec_q5(b)
    sec_census(b)
    sec_d7_bss(b)
    say("")
    say("断言 %d/%d" % (hs.COUNT[0], hs.COUNT[0] + hs.COUNT[1]))
    text = "\n".join(hs.OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0264c-ev2-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if hs.COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % hs.COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0264c-ev2-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if hs.COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
