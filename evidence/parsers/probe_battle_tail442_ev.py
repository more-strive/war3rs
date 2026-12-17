# -*- coding: utf-8 -*-
"""BATTLE-TAIL442-EV 探针（battle 台账 R442）：R441 沿留①G1 余量八类 12 体体级转录。

用法：
  python -I evidence/parsers/probe_battle_tail442_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_tail442_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_tail442_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/battle-tail440-ev-20261217.md 接续刀节；全库零在库体级转录＝空洞补证）：
  Q1 AOsh/AUcs vt+0x418 0x6f4eda00＝波核固定参薄壳（20B/8 条 ret 8：push 0; push arg2;
     push arg1; call 0x6f4efba0）。
  Q2 AOsh/AUcs vt+0x424 0x6f4edac0＝目标点版（80B/34 条 ret 4：目标 vt+0xb8→0x6f03b720
     位置提取→波核三参）。
  Q3 直线波核 0x6f4efba0（1060B/326 条 ret 0xc）：SEH＋DataC 0x6f3f74d0/A.Area 0x6f3f6920/
     DataB 0x6f3f7470/DataA 0x6f3f7410/DataD 0x6f3f7530 五列取值＋0x6f952f7c 栈对象＋
     movd [0x6fa4a5d4] int→float＋vt+0x42c 站＋call [eax+0x430] 挂 Buff 工厂站＋BSS
     0x6fbe8c14 常量参。
  Q4 AOcl vt+0x424 0x6f4ac2e0（158B/57 条 ret 4）：[+0x124]=0 跳数清零＋[+0x128] 容器
     call [eax](BSS 0x6fbb81d8,1) 系数初始化＋双谓词 0x6f66e870/0x6f67c450＋bit19/20 位
     ＋[target+0xec]>0 门＋跳链核双站。
  Q5 跳链核 0x6f4c4d00（659B/215 条 ret 0xc）：DataA/DataC 0x6f3f74d0 取值＋系数运算
     （0x6fbb81d8 BSS＝1.0f 初值承载）＋call [eax+0x430] 挂 Buff 站＋'Misc' 键＋
     vt+0x42c 双站＋[0x6fb593d4]=0.25f＋call [eax+0x348]。
  Q6 AEbl vt+0x418 0x6f4abe80（139B/52 条 ret 8）：[+0xf8/+0x100] 目标点→0x6f634b40
     地形高度采样（E-0264⑦已档）→owner call [vt+0x180] 瞬移＋bit23 置清＋
     0x6f6338e0/0x6f633980 视野/脱选。
  Q7 AHwe vt+0x3c0 0x6f56f460（271B/99 条 ret·prev 0xc3 紧邻）：vt+0x3e8 单位类型＋
     Dur+[+0x9c]＋Area＋DataA 召唤数→0x6f052f30 截断→召唤循环（ucomiss [0x6fbb81d4]
     ＋lahf/test ah,0x44 惯式＋cmovne anim 0x502/2）→0x6f5e3740 创建→vt+0x3e4 限时。
  Q8 AOsf vt+0x3c0 0x6f4efa60（319B/115 条 ret）：前置 0x6f4f7de0（'BOsf'）＋
     0x6f02f230(ID, 0x6f509560 函数指针) 清旧狼＋0x6f3fad70 单位类型＋DataB 召唤数
     （0x6f3f7470）＋同款召唤循环（0x6f417f20 vs AHwe 0x6f419c90 差一位）。
  Q9 0x6f4f7de0＝6B 'BOsf' fourCC 取值器（mov eax,0x424f7366; ret）＝**勘正候选新②**：
     Q3 表「AOsf 召唤前先经 0x6f4f7de0 清除旧狼」语义在调用侧（AOsf 体以 ID+函数指针
     执行），本体系常量取值器；8 caller 站宽复用。
  Q10 Ablo vt+0x424 0x6f4ac020（184B/72 条 ret 4）：DataB 0x6f3f7470/DataA 0x6f3f7410
     ＋call [vt+0x2b8] 缩放＋0x6f5e38f0 IsHero＋Dur 两路（0x6f3f7e30/0x6f3f78b0+[+0x9c]
     ＋0x6f0529d0）＋0x6f3cdc00 记录＋0x6f49c530 七参施加站。
  Q11 0x6f49c530＝通用 GetOrAdd 能力施加原语（120B/51 条 ret 0x14）＝**勘正候选新③**：
     0x6f4b8cc0 造 ID→0x6f46f440 Unit_FindAbility（E-0310 已档）命中→call [vt+0x358]
     既有路径／未命中→0x6f482d50 新造→call [vt+0x324]＋call [vt+0x35c]→0x6f46e090
     注册——非嗜血专用，语义泛化；2 caller 站（Ablo 体 0x6f4ac0cb＋外站 0x6f4d1af0）。
  Q12 Aply vt+0x424 0x6f612f50（213B/84 条 ret 4）：目标 [target+0x5c]&0x40000000
     幻象位门→call [vt+0x124](push 0x6fbb81d4 BSS=0.0f 承载) 瞬杀早退／否则
     0x6f669be0→0x6f417e80＋0x6f5e38f0 IsHero 两路＋0x6f626670＋0x6f3f6dd0→
     call [this→vt+0x43c] 变形。
  Q13 caller 普查（E8/E9 双码全 .text）：0x6f4efba0 恰 4 站／0x6f4c4d00 恰 3 站／
     0x6f49c530 恰 2 站／0x6f4f7de0 恰 8 站／0x6f56f460 恰 1 站；六体零直调站
     （vt 间接形）。
  Q14 vtable 槽 10 项验证（AOsh/AUcs vt+0x418+0x424、AOcl/AEbl/Ablo/Aply vt+0x424、
     AHwe/AOsf vt+0x3c0）全 OK＝Q3 表槽值对上。
  Q15 常量钉：'BOsf' imm 0x424f7366；0x6fb593d4=0x3e800000(0.25f)；0x6fbb81d8/d4/
     0x6fbe8c14 BSS 无文件初值；0x6fa4a5d4=0xfffe7961 复验；0x6f509560=.text 函数
     （AOsf 清理参＝函数指针非数据）。
  Q16 查库 join：0x6f634b40（E-0264⑦消费注记三勘正候选三）/0x6f46f440（E-0310
     Unit_FindAbility）/0x6f3f7410/0x6f3f7470/0x6f3f74d0（E-0309 DataA/B/C 取值体）/
     0x6f3f6920（Area）/0x6f5e38f0（V37-V38）/0x6f038ae0/0x6f03b720/0x6f03cdc00/
     0x6f0528b0/0x6f0527e0/0x6f0529d0/0x6f052f30/0x6f051310/0x6f050a40/0x6f6338e0/
     0x6f633980/0x6f65d980/0x6f5e3730/0x6f5e3740/0x6f02f230/0x6f02a4b0/0x6f054090/
     0x6f0535a0＝只引用不重证；0x6f3f7530（DataD）＝E-0309 三列取值体族第四列按族
     归属（本窗首站）；0x6f10c3c0/0x6f6320b0/0x6f76d960/0x6f3f6cc0/0x6f3f6c10/
     0x6f1b9690/0x6f3244a0/0x6f4a79b0/0x6f4b8cc0/0x6f482d50/0x6f46e090/0x6f669be0/
     0x6f417e80/0x6f626670/0x6f3f6dd0/0x6f419c90/0x6f417f20/0x6f6715a0＝本窗新登记面。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-tail442-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return struct.unpack_from("<I", data, o)[0]


def rb(va, n):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return data[o:o + n]


def body_extent(entry):
    prev = data[va2off(entry) - 1]
    acc = []
    for x in md.disasm(data[va2off(entry):va2off(entry) + 0x4000], entry):
        acc.append(x)
        if x.mnemonic.startswith("ret"):
            nxt = entry + sum(len(y.bytes) for y in acc)
            pad = rb(nxt, 4)
            if pad[0] == 0xCC or pad[:3] == b"\x55\x8b\xec" or pad[0] in (0xC3, 0xC2):
                return acc, nxt, prev
    raise AssertionError(f"extent 未收敛 @ {entry:#x}")


# ---- 12 体 extent／sha256／指令数／ret 钉 ----
BODIES = {
    0x6F4EDA00: dict(end=0x6F4EDA14, size=20, insns=8, ret="ret 8",
                     sha="235abc01fc8e05c2f93ee8a1df4aa53927a241ee7d8c15c5ecdd5525fead3ef0",
                     name="AOsh/AUcs vt+0x418 薄壳"),
    0x6F4EDAC0: dict(end=0x6F4EDB10, size=80, insns=34, ret="ret 4",
                     sha="58d04941b2dfcea3073e31799af5e1b7e84a08d254f633d1b66e692770bc159d",
                     name="AOsh/AUcs vt+0x424 目标点版"),
    0x6F4EFBA0: dict(end=0x6F4EFFC4, size=1060, insns=326, ret="ret 0xc",
                     sha="0d9ceac8384dfe28745541250508dc090fbf5372e63c1b2558f6291fcfc48571",
                     name="直线波核"),
    0x6F4AC2E0: dict(end=0x6F4AC37E, size=158, insns=57, ret="ret 4",
                     sha="db44856569caaeba9d7e59d1f66c47abe71701fbfd88ea3dc1aa08b3999a11fe",
                     name="AOcl vt+0x424"),
    0x6F4C4D00: dict(end=0x6F4C4F93, size=659, insns=215, ret="ret 0xc",
                     sha="4233363541c15c085efd3f6aeb0b084b8eef2b0198dbf431387d9c9a16087eb5",
                     name="跳链核"),
    0x6F4ABE80: dict(end=0x6F4ABF0B, size=139, insns=52, ret="ret 8",
                     sha="64d60bc29aa2a9081b2179f356f7b75bccfd7a59f6e870fc4db8d080aa0edff1",
                     name="AEbl vt+0x418"),
    0x6F56F460: dict(end=0x6F56F56F, size=271, insns=99, ret="ret",
                     sha="bf96eca303ee22fea6425e20c26907473db1623912db07e5d05cee3ee20d48f6",
                     name="AHwe vt+0x3c0"),
    0x6F4EFA60: dict(end=0x6F4EFB9F, size=319, insns=115, ret="ret",
                     sha="125059bfee2b1bad2e3e388d6dfe6e62cf40635ec5d8e96b709c24b6b47f7d1f",
                     name="AOsf vt+0x3c0"),
    0x6F4F7DE0: dict(end=0x6F4F7DE6, size=6, insns=2, ret="ret",
                     sha="c4ef72ed4ddb0452467e589f8dd02e6e3b562cd227d51bb378595372fa692832",
                     name="BOsf fourCC 取值器"),
    0x6F4AC020: dict(end=0x6F4AC0D8, size=184, insns=72, ret="ret 4",
                     sha="7b8d6e7a90efb722dfee9682d0187486cb2e65d67da9afed39b1d0ef766f3ba5",
                     name="Ablo vt+0x424"),
    0x6F49C530: dict(end=0x6F49C5A8, size=120, insns=51, ret="ret 0x14",
                     sha="456b10a0aba4d8f21ce8becc035bcbe2ff13f899c6db3fc020515f3458993a18",
                     name="通用能力施加原语"),
    0x6F612F50: dict(end=0x6F613025, size=213, insns=84, ret="ret 4",
                     sha="c9a2c338c787ba115cbc032a4fab91f1d6f89cad398fdc52cff8315b00257181",
                     name="Aply vt+0x424"),
}

EXTENTS = {}
for e in sorted(BODIES):
    meta = BODIES[e]
    insns, end, prev = body_extent(e)
    EXTENTS[e] = (insns, end, prev)
    blob = data[va2off(e):va2off(e) + (end - e)]
    sha = hashlib.sha256(blob).hexdigest()
    check(f"Q0.extent.{e:x}", (end, end - e, len(insns)) == (meta["end"], meta["size"], meta["insns"]),
          f"[{e:#x},{end:#x}) {end - e}B/{len(insns)}条")
    check(f"Q0.sha.{e:x}", sha == meta["sha"], sha[:16] + "…")
    check(f"Q0.prev.{e:x}", prev in (0xCC, 0xC3), f"{prev:#x}")
    rets = [x for x in insns if x.mnemonic.startswith("ret")]
    got_ret = "ret " + rets[-1].op_str if rets[-1].op_str else "ret"
    check(f"Q0.retform.{e:x}", got_ret == meta["ret"], got_ret)
    emit(f"  {meta['name']} {e:#x}: [{e:#x},{end:#x}) {end - e}B/{len(insns)}条 {got_ret} sha={sha[:16]}…")

SITE_TABLE = {
    # (体, 站址): (mnemonic, op_sub, nbytes)
    0x6F4EDA00: [(0x6F4EDA0B, "call", "0x6f4efba0", 5)],
    0x6F4EDAC0: [
        (0x6F4EDAD9, "call", "[eax + 0xb8]", 6),
        (0x6F4EDAE1, "call", "0x6f03b720", 5),
        (0x6F4EDB03, "call", "0x6f4efba0", 5),
    ],
    0x6F4EFBA0: [
        (0x6F4EFBE3, "call", "[edx + 0xb8]", 6),
        (0x6F4EFBEB, "call", "0x6f03b720", 5),
        (0x6F4EFC0B, "call", "0x6f3f74d0", 5),
        (0x6F4EFC19, "call", "0x6f3f6920", 5),
        (0x6F4EFC74, "mov", "0x6fbe8c14", 5),
        (0x6F4EFE00, "movd", "0x6fa4a5d4", 8),
        (0x6F4EFE67, "mov", "0x6f952f7c", 10),
        (0x6F4EFE83, "call", "0x6f051310", 5),
        (0x6F4EFF04, "call", "0x6f3f7470", 5),
        (0x6F4EFF12, "call", "0x6f3f7410", 5),
        (0x6F4EFF20, "call", "0x6f3f7530", 5),
        (0x6F4EFF3E, "call", "0x6f3f6c10", 5),
        (0x6F4EFF48, "call", "[eax + 0x2d0]", 6),
        (0x6F4EFF77, "call", "[esi + 0x42c]", 6),
        (0x6F4EFF98, "call", "[eax + 0x430]", 6),
        (0x6F4EFFAB, "call", "0x6f050a40", 5),
    ],
    0x6F4AC2E0: [
        (0x6F4AC2F3, "mov", "[esi + 0x124], 0", 10),
        (0x6F4AC301, "push", "0x6fbb81d8", 5),
        (0x6F4AC306, "call", "[eax]", 2),
        (0x6F4AC31E, "call", "0x6f66e870", 5),
        (0x6F4AC32A, "call", "0x6f67c450", 5),
        (0x6F4AC333, "or", "0x80000", 7),
        (0x6F4AC343, "cmp", "[edi + 0xec], 0", 7),
        (0x6F4AC34C, "or", "0x100000", 7),
        (0x6F4AC359, "call", "0x6f4c4d00", 5),
        (0x6F4AC372, "call", "0x6f4c4d00", 5),
    ],
    0x6F4C4D00: [
        (0x6F4C4D31, "call", "0x6f3f7410", 5),
        (0x6F4C4D5D, "call", "0x6f3f74d0", 5),
        (0x6F4C4D65, "mov", "0x6fbb81d8", 5),
        (0x6F4C4D6E, "call", "0x6f0528b0", 5),
        (0x6F4C4E28, "call", "[eax + 0x430]", 6),
        (0x6F4C4E49, "mov", "0x6f951b14", 5),
        (0x6F4C4E51, "call", "0x6f02a4b0", 5),
        (0x6F4C4E9A, "call", "[eax + 0x42c]", 6),
        (0x6F4C4EA7, "xor", "eax, 0x80000000", 5),
        (0x6F4C4EF9, "call", "0x6f4a79b0", 5),
        (0x6F4C4F02, "call", "[eax + 0x42c]", 6),
        (0x6F4C4F0D, "mov", "0x6fbb81d8", 5),
        (0x6F4C4F12, "mov", "0x6fbb81dc", 5),
        (0x6F4C4F21, "mov", "[0x6fb593d4]", 5),
        (0x6F4C4F2D, "call", "[eax + 0x348]", 6),
        (0x6F4C4F53, "call", "[edi + 0xa4]", 6),
    ],
    0x6F4ABE80: [
        (0x6F4ABE91, "mov", "[edi + 0xf8]", 6),
        (0x6F4ABE9A, "mov", "[edi + 0x100]", 6),
        (0x6F4ABEA3, "call", "0x6f634b40", 5),
        (0x6F4ABEBC, "call", "0x6f6715a0", 5),
        (0x6F4ABEDC, "call", "[edx + 0x180]", 6),
        (0x6F4ABEE2, "or", "0x800000", 7),
        (0x6F4ABEEF, "call", "0x6f6338e0", 5),
        (0x6F4ABEF4, "and", "0xff7fffff", 7),
        (0x6F4ABEFD, "call", "0x6f633980", 5),
    ],
    0x6F56F460: [
        (0x6F56F47D, "call", "[edx + 0x3e8]", 6),
        (0x6F56F491, "call", "0x6f3f78b0", 5),
        (0x6F56F4BC, "call", "0x6f3f6920", 5),
        (0x6F56F4CA, "call", "0x6f3f7410", 5),
        (0x6F56F4D1, "call", "0x6f052f30", 5),
        (0x6F56F4E9, "ucomiss", "[0x6fbb81d4]", 7),
        (0x6F56F4F4, "test", "ah, 0x44", 3),
        (0x6F56F50B, "cmovne", "eax, edx", 3),
        (0x6F56F517, "call", "[eax + 0xec]", 6),
        (0x6F56F522, "call", "0x6f5e3740", 5),
        (0x6F56F530, "call", "0x6f419c90", 5),
        (0x6F56F547, "call", "[eax + 0x3e4]", 6),
        (0x6F56F550, "call", "0x6f65d980", 5),
    ],
    0x6F4EFA60: [
        (0x6F4EFA6E, "call", "0x6f4f7de0", 5),
        (0x6F4EFA73, "mov", "0x6f509560", 5),
        (0x6F4EFA7A, "call", "0x6f02f230", 5),
        (0x6F4EFA94, "call", "0x6f3fad70", 5),
        (0x6F4EFADE, "call", "0x6f3f7470", 5),
        (0x6F4EFAE5, "call", "0x6f052f30", 5),
        (0x6F4EFB16, "ucomiss", "[0x6fbb81d4]", 7),
        (0x6F4EFB5E, "call", "0x6f417f20", 5),
        (0x6F4EFB7A, "call", "[eax + 0x3e4]", 6),
        (0x6F4EFB83, "call", "0x6f65d980", 5),
    ],
    0x6F4F7DE0: [
        (0x6F4F7DE0, "mov", "0x424f7366", 5),
        (0x6F4F7DE5, "ret", "", 1),
    ],
    0x6F4AC020: [
        (0x6F4AC032, "call", "0x6f3f7470", 5),
        (0x6F4AC040, "call", "0x6f3f7410", 5),
        (0x6F4AC04D, "call", "[eax + 0x2b8]", 6),
        (0x6F4AC056, "call", "0x6f5e38f0", 5),
        (0x6F4AC08E, "call", "0x6f0529d0", 5),
        (0x6F4AC0A1, "call", "0x6f3cdc00", 5),
        (0x6F4AC0CB, "call", "0x6f49c530", 5),
    ],
    0x6F49C530: [
        (0x6F49C541, "call", "0x6f4b8cc0", 5),
        (0x6F49C549, "call", "0x6f46f440", 5),
        (0x6F49C560, "call", "[edx + 0x358]", 6),
        (0x6F49C56D, "call", "0x6f482d50", 5),
        (0x6F49C579, "call", "[edx + 0x324]", 6),
        (0x6F49C593, "call", "[edx + 0x35c]", 6),
        (0x6F49C59C, "call", "0x6f46e090", 5),
    ],
    0x6F612F50: [
        (0x6F612F5F, "test", "[edi + 0x5c], 0x40000000", 7),
        (0x6F612F6A, "push", "0x6fbb81d4", 5),
        (0x6F612F6F, "call", "[eax + 0x124]", 6),
        (0x6F612F88, "call", "0x6f669be0", 5),
        (0x6F612F9B, "call", "0x6f417e80", 5),
        (0x6F612FB5, "call", "0x6f3f7e30", 5),
        (0x6F612FF3, "call", "0x6f626670", 5),
        (0x6F613003, "call", "0x6f3f6dd0", 5),
        (0x6F613016, "call", "[edx + 0x43c]", 6),
    ],
}

for e, sites in SITE_TABLE.items():
    insns = EXTENTS[e][0]
    smap = {x.address: x for x in insns}
    for addr, mne, opsub, nb in sites:
        x = smap.get(addr)
        ok = x is not None and x.mnemonic == mne and opsub in x.op_str and len(x.bytes) == nb
        check(f"S.{e:x}.{addr:x}", ok,
              f"{x.mnemonic} {x.op_str} [{x.bytes.hex()}]" if x else "站不在体界内")

# ---- Q13 caller 普查 ----
text = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        text = (sva, raw, rsize)
        break
sva, raw, rsize = text
seg = data[raw:raw + rsize]
tset = set(BODIES)
found = {e: [] for e in sorted(tset)}
for i in range(len(seg) - 5):
    b = seg[i]
    if b == 0xE8 or b == 0xE9:
        rel = struct.unpack_from("<i", seg, i + 1)[0]
        tgt = sva + i + 5 + rel
        if tgt in tset:
            found[tgt].append(sva + i)
emit("  Q13 caller 普查（E8/E9 全 .text）：")
for e in sorted(found):
    emit(f"    {e:#x}: {len(found[e])} 站 {['%#x' % s for s in found[e][:9]]}")
check("Q13.wave4", found[0x6F4EFBA0] == [0x6F4EDA0B, 0x6F4EDA61, 0x6F4EDAB1, 0x6F4EDB03],
      f"{['%#x' % s for s in found[0x6F4EFBA0]]}")
check("Q13.chain3", found[0x6F4C4D00] == [0x6F4AC359, 0x6F4AC372, 0x6F4C5474],
      f"{['%#x' % s for s in found[0x6F4C4D00]]}")
check("Q13.apply2", found[0x6F49C530] == [0x6F4AC0CB, 0x6F4D1AF0],
      f"{['%#x' % s for s in found[0x6F49C530]]}")
check("Q13.bosf8", len(found[0x6F4F7DE0]) == 8 and 0x6F4EFA6E in found[0x6F4F7DE0],
      f"{len(found[0x6F4F7DE0])} 站")
check("Q13.ahwe1", found[0x6F56F460] == [0x6F61393A], f"{['%#x' % s for s in found[0x6F56F460]]}")
for e in (0x6F4EDA00, 0x6F4EDAC0, 0x6F4AC2E0, 0x6F4ABE80, 0x6F4AC020, 0x6F612F50):
    check(f"Q13.zero.{e:x}", len(found[e]) == 0, f"{len(found[e])} 站")

# ---- Q14 vtable 槽 ----
VT_CHECKS = [
    ("AOsh vt+0x418", 0x6F9DC610 + 0x418, 0x6F4EDA00),
    ("AUcs vt+0x418", 0x6F9C5698 + 0x418, 0x6F4EDA00),
    ("AOsh vt+0x424", 0x6F9DC610 + 0x424, 0x6F4EDAC0),
    ("AUcs vt+0x424", 0x6F9C5698 + 0x424, 0x6F4EDAC0),
    ("AOcl vt+0x424", 0x6F9C8D74 + 0x424, 0x6F4AC2E0),
    ("AEbl vt+0x418", 0x6F9C38D0 + 0x418, 0x6F4ABE80),
    ("AHwe vt+0x3c0", 0x6F9D8900 + 0x3C0, 0x6F56F460),
    ("AOsf vt+0x3c0", 0x6F9E5E88 + 0x3C0, 0x6F4EFA60),
    ("Ablo vt+0x424", 0x6F9BD6B4 + 0x424, 0x6F4AC020),
    ("Aply vt+0x424", 0x6FA2561C + 0x424, 0x6F612F50),
]
for name, va, want in VT_CHECKS:
    got = rd(va)
    check(f"Q14.vt.{name}", got == want, f"[{va:#x}]={got:#x}")

# ---- Q15 常量钉 ----
check("Q15.bosf.bytes", rb(0x6F4F7DE0, 6) == bytes.fromhex("b866734f42c3"),
      rb(0x6F4F7DE0, 6).hex())
check("Q15.dot25", rd(0x6FB593D4) == 0x3E800000, f"0x6fb593d4={rd(0x6FB593D4):#x}(0.25f)")
check("Q15.int2f", rd(0x6FA4A5D4) == 0xFFFE7961, f"0x6fa4a5d4={rd(0x6FA4A5D4):#x}")
for va in (0x6FBB81D8, 0x6FBB81D4, 0x6FBE8C14):
    check(f"Q15.bss.{va:x}", va2off(va) is None, "BSS 无文件初值")
t15 = None
for nm, sva2, vsize2, raw2, rsize2 in secs:
    if nm == ".text":
        t15 = (sva2, vsize2)
        break
check("Q15.6f509560.is.text", t15[0] <= 0x6F509560 < t15[0] + t15[1],
      "0x6f509560 落 .text＝函数指针非数据")

# ---- 统计与收尾 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = sum(1 for _, ok in CHECKS if not ok)
emit("")
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-TAIL442-EV（battle 台账 R442）＝R441 沿留①G1 余量八类 12 体体级转录＋caller 普查＋"
     "两新勘正候选（'BOsf' 取值器语义／通用施加原语泛化）。零 REA job、零 crates/ 改动、"
     "零 War3.exe 启动/attach。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
