# -*- coding: utf-8 -*-
"""SLOT-DISPATCH-EV 续刀（menu 台账 R411 起·纯取证零码）探针：0x6f0ab3b0 SetPosition 72 站逐站语境。

用法：
  python -I evidence/parsers/probe_slot_dispatch_ev_setpos72.py          # 打印并自检
  python -I evidence/parsers/probe_slot_dispatch_ev_setpos72.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_slot_dispatch_ev_setpos72.py --check  # 校验盘面摘要字节一致

面（R408 沿留③；任务记录 .zcode/plans/slot-dispatch-ev-r411-20261215.md）：
  Q1 原语全形＝0x6f0ab3b0 106B：钳位 [下限+0x1ec, 上限+0x1f0] → 写位 +0x1f4 → vt+0x108 →
     notify≠0 再 0x6f0ab060 → ret 8；零 .rdata 引用；R408 措辞「[this+0x1f0] f32 比较原语」
     系体前段误读＝勘正候选（库 E-0325f/E-0325h 已名 SetPosition）。
  Q2 72 E8 站集合（唯一调用面）。
  Q3 48 宿主表（band 同算法标尺＋7 处段中假锚按 prologue 通道并回真入口＋0x6f0b63f0 按
     ret 边界自 0x6f0b63b0 拆分）；站址区间断言（host ≤ site < 下一宿主起点）。
  Q4 notify 分布 {0:38, 1:32, edx:1, ebx:1}（站前 -320B 窗口 push 对重算）＋两寄存器站钉值。
  Q5 14 个 +0xdc（slot55）滚动条绑定宿主：vtable owner 类名/表数＋每站常量值＋notify=0。
  Q6 slot71 可见性门双宿主（CBattleNetNewsBox 单表 / CListBoxWar3 族 15 表）＋6 站 notify。
  Q7 slot19 滚轮步进臂 0x6f297b00（16 表 +0x4c）＋双站 ±step notify=1。
  Q8 CScrollBar 自体族（slot3 ±step／自动重复双站／两 leaf ±step）＋CTextArea/Chat 小体族。
  Q9 Options/Esc 面板族 notify 与值形态。
  Q10 构造/清理/杂项宿主。
  照录＝R408 沿留④ 0x6f56b6f0／0x6f573b10 业务名、⑤ World 带宿主（对局线域按需）本窗不取。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "slot-dispatch-ev-setpos72.txt")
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


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def raw_e8_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    nm = data[va2off(ptd + 8):va2off(ptd + 8) + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return nm if nm.startswith(".?A") else None


def vtable_owners(fn):
    out = []
    for name, s2, v, r2, r in secs:
        if name != ".rdata":
            continue
        seg = data[r2:r2 + min(v, r)]
        pat = struct.pack("<I", fn)
        idx = 0
        while True:
            j = seg.find(pat, idx)
            if j < 0:
                break
            a = s2 + j
            if (a & 3) == 0:
                for back in range(0, 0x400, 4):
                    nm = rtti_name(a - back)
                    if nm:
                        out.append((nm.replace(".?AV", "").replace("@@", ""), a - (a - back)))
                        break
            idx = j + 1
    return out


# ---------------------------------------------------------------- 固定表（本窗钉值）
PRIM = 0x6F0AB3B0

SITE_HOST = {
    0x6F093BB0: 0x6F093A60,
    0x6F0AB858: 0x6F0AB840,
    0x6F0ABA58: 0x6F0ABA40,
    0x6F0ABA9A: 0x6F0ABA60,
    0x6F0ABADC: 0x6F0ABA60,
    0x6F0ABD88: 0x6F0ABD20,
    0x6F0ABDA7: 0x6F0ABD20,
    0x6F0ACF83: 0x6F0ACDF0,
    0x6F0AD593: 0x6F0AD520,
    0x6F0AE038: 0x6F0ADF70,
    0x6F0AE065: 0x6F0ADF70,
    0x6F0B44D3: 0x6F0B4350,
    0x6F0B53AA: 0x6F0B5340,
    0x6F0B53DA: 0x6F0B5340,
    0x6F0B589E: 0x6F0B56E0,
    0x6F0B620B: 0x6F0B6180,
    0x6F0B6257: 0x6F0B6180,
    0x6F0B6323: 0x6F0B6180,
    0x6F0B63EA: 0x6F0B63B0,
    0x6F0B6426: 0x6F0B63F0,
    0x6F0B644E: 0x6F0B6430,
    0x6F0B647E: 0x6F0B6460,
    0x6F0B64A6: 0x6F0B6490,
    0x6F0B64C6: 0x6F0B64B0,
    0x6F28E5AD: 0x6F28E290,
    0x6F28E5EB: 0x6F28E290,
    0x6F28E673: 0x6F28E290,
    0x6F28E76D: 0x6F28E690,
    0x6F28E7B2: 0x6F28E690,
    0x6F28E863: 0x6F28E690,
    0x6F28ECD3: 0x6F28EC60,
    0x6F28EDD3: 0x6F28ED60,
    0x6F28EED4: 0x6F28EE60,
    0x6F28EFE3: 0x6F28EF70,
    0x6F28F0E3: 0x6F28F070,
    0x6F28FA93: 0x6F28FA20,
    0x6F28FB93: 0x6F28FB20,
    0x6F28FC93: 0x6F28FC20,
    0x6F290008: 0x6F28FF90,
    0x6F2900CF: 0x6F290060,
    0x6F2901A3: 0x6F290130,
    0x6F291030: 0x6F290FB0,
    0x6F295082: 0x6F295030,
    0x6F295107: 0x6F295030,
    0x6F295394: 0x6F295030,
    0x6F2954F1: 0x6F295030,
    0x6F295576: 0x6F295030,
    0x6F296FC3: 0x6F296F90,
    0x6F296FE6: 0x6F296F90,
    0x6F297B37: 0x6F297B00,
    0x6F297B5A: 0x6F297B00,
    0x6F29AB82: 0x6F29AB20,
    0x6F29B78C: 0x6F29B710,
    0x6F29B7FE: 0x6F29B7A0,
    0x6F29B8D6: 0x6F29B880,
    0x6F29FA36: 0x6F29F940,
    0x6F2B74BE: 0x6F2B7410,
    0x6F38E68C: 0x6F38E650,
    0x6F38E6E8: 0x6F38E650,
    0x6F38E7A3: 0x6F38E650,
    0x6F38EA05: 0x6F38E940,
    0x6F38EABF: 0x6F38E940,
    0x6F38EDA6: 0x6F38ED40,
    0x6F396E69: 0x6F396C90,
    0x6F397058: 0x6F396C90,
    0x6F397261: 0x6F396C90,
    0x6F39D856: 0x6F39D810,
    0x6F39D89D: 0x6F39D810,
    0x6F39D91B: 0x6F39D810,
    0x6F39DBE4: 0x6F39DB40,
    0x6F39DC6E: 0x6F39DB40,
    0x6F39E04E: 0x6F39DF90,
}

# band 同算法标尺给出的段中假锚 → prologue 通道真入口（7 处）
MERGED = {
    0x6F28E2CF: 0x6F28E290,
    0x6F28E78D: 0x6F28E690,
    0x6F29534E: 0x6F295030,
    0x6F38E6EB: 0x6F38E650,
    0x6F38E97F: 0x6F38E940,
    0x6F39DB79: 0x6F39DB40,
    0x6F396D43: 0x6F396C90,
}
SPLIT_LEAF = (0x6F0B63B0, 0x6F0B63F0)  # 无 CC 紧邻 leaf 对（ret@0x6f0b63ef 后直起 0x6f0b63f0）

# notify 期望（站→'0'/'1'/'edx'/'ebx'）
NOTIFY = {
    0x6F28E5EB: "edx", 0x6F28E76D: "ebx",
}
for _s, _n in {
    0x6F093BB0: "1", 0x6F0AB858: "1", 0x6F0ABA58: "1", 0x6F0ABA9A: "1", 0x6F0ABADC: "1",
    0x6F0ABD88: "1", 0x6F0ABDA7: "1", 0x6F0ACF83: "1", 0x6F0AD593: "1", 0x6F0AE038: "1",
    0x6F0AE065: "1", 0x6F0B44D3: "1", 0x6F0B53AA: "1", 0x6F0B53DA: "1", 0x6F0B589E: "1",
    0x6F0B620B: "0", 0x6F0B6257: "0", 0x6F0B6323: "0", 0x6F0B63EA: "1", 0x6F0B6426: "1",
    0x6F0B644E: "1", 0x6F0B647E: "1", 0x6F0B64A6: "1", 0x6F0B64C6: "1",
    0x6F28E5AD: "0", 0x6F28E673: "0", 0x6F28E7B2: "0", 0x6F28E863: "0",
    0x6F28ECD3: "0", 0x6F28EDD3: "0", 0x6F28EED4: "0", 0x6F28EFE3: "0", 0x6F28F0E3: "0",
    0x6F28FA93: "0", 0x6F28FB93: "0", 0x6F28FC93: "0", 0x6F290008: "0", 0x6F2900CF: "0",
    0x6F2901A3: "0", 0x6F291030: "0", 0x6F295082: "1", 0x6F295107: "1", 0x6F295394: "1",
    0x6F2954F1: "1", 0x6F295576: "1", 0x6F296FC3: "1", 0x6F296FE6: "1",
    0x6F297B37: "1", 0x6F297B5A: "1", 0x6F29AB82: "0", 0x6F29B78C: "0", 0x6F29B7FE: "0",
    0x6F29B8D6: "0", 0x6F29FA36: "1", 0x6F2B74BE: "0", 0x6F38E68C: "1", 0x6F38E6E8: "0",
    0x6F38E7A3: "0", 0x6F38EA05: "0", 0x6F38EABF: "0", 0x6F38EDA6: "0",
    0x6F396E69: "0", 0x6F397058: "0", 0x6F397261: "0", 0x6F39D856: "0", 0x6F39D89D: "0",
    0x6F39D91B: "0", 0x6F39DBE4: "0", 0x6F39DC6E: "0", 0x6F39E04E: "0",
}.items():
    NOTIFY[_s] = _n

BIND14 = [0x6F28EC60, 0x6F28ED60, 0x6F28EE60, 0x6F28EF70, 0x6F28F070, 0x6F28FA20,
          0x6F28FB20, 0x6F28FC20, 0x6F28FF90, 0x6F290060, 0x6F290130, 0x6F290FB0,
          0x6F2B7410, 0x6F396C90]
BIND_NAMES = {
    0x6F28EC60: "CBattleNetClanMateListBox", 0x6F28ED60: "CBattleNetFriendsListBox",
    0x6F28EE60: "CBattleNetIconSelectBox", 0x6F28EF70: "CBattleNetNewsBox",
    0x6F28F070: "CBattleNetProfileListBox", 0x6F28FA20: "CBattleNetUserListBox",
    0x6F28FB20: "CCampaignListBox", 0x6F28FC20: "CCheckListBox",
    0x6F28FF90: "CListBoxWar3+CLeaderboardList+CQuestList+CQuestItemList+CMultiboardList",
    0x6F290060: "CMapList", 0x6F290130: "CMapPreferenceBox", 0x6F290FB0: "CTeamColorMenu",
    0x6F2B7410: "CBattleNetChatActionMenu", 0x6F396C90: "CQuestDialog",
}
CONST_VAL = {  # 站 → 常量值（mov dword ptr [esp], imm）
    0x6F0ACF83: "0", 0x6F0AD593: "0", 0x6F0B44D3: "0", 0x6F0B589E: "0x3f800000",
    0x6F28ECD3: "0x3f800000", 0x6F28EDD3: "0x3f800000", 0x6F28EED4: "0x3f800000",
    0x6F28EFE3: "0x3f800000", 0x6F28F0E3: "0x3f800000", 0x6F28FA93: "0x3f800000",
    0x6F28FB93: "0x3f800000", 0x6F28FC93: "0x3f800000", 0x6F290008: "0x3f800000",
    0x6F2900CF: "0x3f800000", 0x6F2901A3: "0x3f800000", 0x6F291030: "0x3f800000",
    0x6F29AB82: "0x3f800000", 0x6F29B7FE: "0", 0x6F2B74BE: "0x3f800000",
    0x6F396E69: "0x40400000", 0x6F397058: "0x40800000", 0x6F397261: "0x40400000",
}


def window_ops(site, nbytes=320, n=40):
    """站前指令窗口：先试宽窗（-320/-160），解码断流（leaf 函数前有跳表数据）则回退 -96
    （全 72 站可覆盖·R411 探索 -96 窗实测）。注意 va2off 是文件偏移，取字节用 data[va2off]。"""
    o = va2off(site)
    for nb in (nbytes, 160, 96):
        lo = max(raw, o - nb)
        ins = list(md.disasm(data[lo:o + 16], sva + (lo - raw)))
        k = next((i for i, x in enumerate(ins) if x.address <= site < x.address + x.size), None)
        if k is not None:
            pre = ins[:k]
            return pre[-n:] if len(pre) > n else pre
    return []


def notify_of(site):
    ops = [f"{x.mnemonic} {x.op_str}".rstrip() for x in window_ops(site)]
    for i in range(len(ops) - 1, -1, -1):
        if ops[i] == "push ecx":
            for j in range(i - 1, -1, -1):
                if ops[j].startswith("push "):
                    return ops[j][5:]
            return "?"
    return "?"


def val_imm_of(site):
    ops = [f"{x.mnemonic} {x.op_str}".rstrip() for x in window_ops(site)]
    for op in reversed(ops):
        if op.startswith("mov dword ptr [esp], "):
            return op.split(", ", 1)[1]
    return None


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("p0_game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    # ---------------------------------------------------------------- Q1 原语全形
    emit("## Q1 原语 0x6f0ab3b0 全形（SetPosition 滚动条钳位写位原语）")
    ops = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(data[va2off(PRIM):va2off(PRIM) + 0x80], PRIM)}
    e8 = raw_e8_sites(PRIM)
    rdata_refs = 0
    for name, s2, v, r2, r in secs:
        if name != ".rdata":
            continue
        seg = data[r2:r2 + min(v, r)]
        rdata_refs += seg.count(struct.pack("<I", PRIM))
    ok1 = (data[va2off(0x6F0AB41A):va2off(0x6F0AB420)] == b"\xCC" * 6
           and ops.get(0x6F0AB3B3) == ("movss", "xmm0, dword ptr [ebp + 8]")
           and ops.get(0x6F0AB3BB) == ("movss", "xmm1, dword ptr [esi + 0x1f0]")
           and ops.get(0x6F0AB3C3) == ("comiss", "xmm1, xmm0")
           and ops.get(0x6F0AB3D0) == ("movss", "xmm3, dword ptr [esi + 0x1ec]")
           and ops.get(0x6F0AB3D8) == ("comiss", "xmm2, xmm3")
           and ops.get(0x6F0AB3EA) == ("mov", "eax, dword ptr [esi]")
           and ops.get(0x6F0AB3EC) == ("movss", "dword ptr [esi + 0x1f4], xmm0")
           and ops.get(0x6F0AB3F4) == ("call", "dword ptr [eax + 0x108]")
           and ops.get(0x6F0AB3FA) == ("cmp", "dword ptr [ebp + 0xc], 0")
           and ops.get(0x6F0AB400) == ("movss", "xmm0, dword ptr [esi + 0x1f4]")
           and ops.get(0x6F0AB410) == ("call", "0x6f0ab060")
           and ops.get(0x6F0AB417) == ("ret", "8")
           and rdata_refs == 0 and len(e8) == 72)
    check("q1_setposition_fullform", ok1,
          "0x6f0ab3b0＝**SetPosition(sb, value, notify)**：钳位 [下限+0x1ec, 上限+0x1f0] → 写位 +0x1f4"
          "@0x6f0ab3ec → vt+0x108@0x6f0ab3f4 → notify=[ebp+0xc]≠0 时 0x6f0ab060(this,[+0x1f4])@0x6f0ab410 → ret 8"
          "@0x6f0ab417；体 [0x6f0ab3b0,0x6f0ab41a) 106B＋CC 6B→next 0x6f0ab420；零 .rdata 引用；72 E8 站。"
          "**R408 措辞勘正候选（登记不翻原文）**＝「[this+0x1f0] f32 比较原语」系体前段 movss/comiss 误读"
          "＝库 E-0325f/E-0325h 已名 SetPosition（『钳到 [下限 +0x1ec, 上限 +0x1f0] 写位 +0x1f4 → vt+0x108 → 通知非零再 "
          "FUN_6f0ab060』）＝本窗字节级复验成立")
    emit("")

    # ---------------------------------------------------------------- Q2 站集合
    emit("## Q2 72 E8 站集合")
    sites_sorted = sorted(SITE_HOST)
    ok2 = (len(e8) == 72 and e8 == sites_sorted
           and all(data[va2off(s)] == 0xE8 for s in sites_sorted))
    check("q2_site_set", ok2,
          "72 站＝raw E8 扫描恰与钉值集合一致（唯一调用面；零间接 [reg] 调用计入＝本窗口径）")
    emit("")

    # ---------------------------------------------------------------- Q3 宿主表
    emit("## Q3 48 宿主表（band 同算法标尺＋prologue 并回＋63f0 拆分）")
    hosts = {}
    for s, h in SITE_HOST.items():
        hosts.setdefault(h, []).append(s)
    ok3 = len(hosts) == 48 and sorted(hosts) == sorted(set(SITE_HOST.values()))
    # 站址区间断言
    order = sorted(hosts)
    span_ok = True
    for i, h in enumerate(order):
        nxt = order[i + 1] if i + 1 < len(order) else h + 0x2000
        for s in hosts[h]:
            if not (h <= s < nxt):
                span_ok = False
                emit(f"    !! span 0x{s:x} not in [0x{h:x},0x{nxt:x})")
    # 7 处 prologue 通道断言
    pro_ok = True
    for fake, real in MERGED.items():
        o = va2off(real)
        if not (data[o:o + 3] == b"\x55\x8b\xec" and data[o - 1] in (0xC3, 0xCC, 0x90)):
            pro_ok = False
            emit(f"    !! prologue 0x{real:x} mismatch")
    # 63f0 拆分断言
    split_ok = (data[va2off(0x6F0B63EF)] == 0xC3
                and data[va2off(0x6F0B63F0):va2off(0x6F0B63F0) + 6] == b"\x8b\x81\x00\x02\x00\x00")
    ok3 = ok3 and span_ok and pro_ok and split_ok
    check("q3_host_table", ok3,
          "48 宿主（47 band 标尺 −7 段中假锚并回真入口＋0x6f0b63f0 拆分）；站址区间断言全过；"
          "7 处真入口 prologue＝55 8B EC 且前字节 CC/ret/90（0x6f28e290/0x6f28e690/0x6f295030/0x6f38e650/"
          "0x6f38e940/0x6f39db40/0x6f396c90）；0x6f0b63ef=0xC3 且 0x6f0b63f0 首指令 mov eax,[ecx+0x200]"
          "＝无 CC 紧邻 leaf 对（0x6f0b63b0 位−行框数／0x6f0b63f0 位+行框数·库 e0325:455 双名 join）拆分成立")
    for h in order:
        emit(f"    0x{h:08x}  n={len(hosts[h])}  sites={','.join('0x%x' % s for s in sorted(hosts[h]))}")
    emit("")

    # ---------------------------------------------------------------- Q4 notify 分布
    emit("## Q4 notify 分布（站前 -320B 窗口 push 对重算）")
    got = {s: notify_of(s) for s in sites_sorted}
    ok4 = all(got[s] == NOTIFY[s] for s in sites_sorted)
    dist = Counter(NOTIFY[s] for s in sites_sorted)
    check("q4_notify_distribution", ok4 and dist == Counter({"0": 38, "1": 32, "edx": 1, "ebx": 1}),
          "notify 分布＝{0:38, 1:32, edx:1, ebx:1}；两寄存器站＝0x6f28e5eb(push edx)／0x6f28e76d(push ebx)"
          "＝slot71 可见性门 SHOW/HIDE 支的动态通知（0/1 由分支寄存器携带）；逐站重算与钉值全对")
    emit("")

    # ---------------------------------------------------------------- Q5 14 个 +0xdc 绑定宿主
    emit("## Q5 slot55（+0xdc）滚动条绑定宿主 14 个")
    ok5 = True
    for h in BIND14:
        ow = vtable_owners(h)
        dc = [(nm, off) for nm, off in ow if off == 0xDC]
        if not dc:
            ok5 = False
            emit(f"    !! 0x{h:x} no +0xdc owner")
            continue
        nm0, _ = dc[0]
        want = BIND_NAMES[h]
        if nm0 not in want:
            ok5 = False
            emit(f"    !! 0x{h:x} name {nm0} not in {want}")
        for s in hosts[h]:
            if NOTIFY[s] != "0":
                ok5 = False
                emit(f"    !! 0x{s:x} notify {NOTIFY[s]} != 0")
            vi = val_imm_of(s)
            if s == 0x6F396E69:
                wantv = "0x40400000"
            elif s == 0x6F397058:
                wantv = "0x40800000"
            elif s == 0x6F397261:
                wantv = "0x40400000"
            else:
                wantv = "0x3f800000"
            if vi != wantv:
                ok5 = False
                emit(f"    !! 0x{s:x} val {vi} != {wantv}")
    check("q5_bind14", ok5,
          "14 个 +0xdc 宿主（13 类单表＋0x6f28ff90 五表 CListBoxWar3/Leaderboard/Quest/QuestItem/Multiboard）＝"
          "滚动条绑定体统一尾段：`[sb+0x1f0]=1.0f → vt+0x108 → SetPosition(sb, 1.0f, notify=0)`（13 站）；"
          "CQuestDialog 0x6f396c90 例外＝3 站常量 3.0f/4.0f/3.0f（0x40400000/0x40800000/0x40400000·notify=0）＝"
          "三滚动条初值（库 e0209 s55 11 锚 join）；全 16 站 notify=0＝静默置位")
    emit("")

    # ---------------------------------------------------------------- Q6 slot71 可见性门
    emit("## Q6 slot71 可见性门双宿主")
    ow290 = vtable_owners(0x6F28E290)
    ow690 = vtable_owners(0x6F28E690)
    ok6 = (len([1 for _n, o in ow290 if o == 0x11C]) == 1
           and any(n == "CBattleNetNewsBox" for n, o in ow290 if o == 0x11C)
           and len([1 for _n, o in ow690 if o == 0x11C]) == 15
           and [NOTIFY[s] for s in hosts[0x6F28E290]] == ["0", "edx", "0"]
           and [NOTIFY[s] for s in hosts[0x6F28E690]] == ["ebx", "0", "0"])
    check("q6_slot71_gates", ok6,
          "0x6f28e290＝CBattleNetNewsBox slot71（+0x11c 单表·e0169:143 镜像域 join）3 站 notify {0,edx,0}；"
          "0x6f28e690＝CListBoxWar3 族 slot71（+0x11c 15 表·e0169:137/138 真面 join·R398/R400 门序已钉）"
          "3 站 notify {ebx,0,0}＝SHOW/HIDE 支的静默/动态置位")
    emit("")

    # ---------------------------------------------------------------- Q7 slot19 滚轮
    emit("## Q7 slot19 滚轮步进臂 0x6f297b00")
    ow19 = vtable_owners(0x6F297B00)
    n19 = len([1 for _n, o in ow19 if o == 0x4C])
    body19 = {x.address: (x.mnemonic, x.op_str) for x in
              md.disasm(data[va2off(0x6F297B00):va2off(0x6F297B00) + 0x70], 0x6F297B00)}
    ok7 = (n19 == 16
           and body19.get(0x6F297B03) == ("mov", "ecx, dword ptr [ecx + 0x238]")
           and body19.get(0x6F297B19) == ("push", "1")
           and body19.get(0x6F297B22) == ("movss", "xmm0, dword ptr [ecx + 0x1f8]")
           and body19.get(0x6F297B2A) == ("addss", "xmm0, dword ptr [ecx + 0x1f4]")
           and body19.get(0x6F297B37) == ("call", "0x6f0ab3b0")
           and body19.get(0x6F297B45) == ("movss", "xmm0, dword ptr [ecx + 0x1f4]")
           and body19.get(0x6F297B4D) == ("subss", "xmm0, dword ptr [ecx + 0x1f8]")
           and body19.get(0x6F297B5A) == ("call", "0x6f0ab3b0"))
    check("q7_slot19_wheel", ok7,
          "0x6f297b00＝列表族 slot19（+0x4c）滚轮步进臂·16 表安装（R408 记四表＝当时四表口径·"
          "本窗 16 表全谱翻正登记）＋双站＝delta>0 加步（+0x1f8＋+0x1f4）@0x6f297b37／delta≤0 减步@0x6f297b5a"
          "（notify=1 双站·[ecx+0x238] 守卫＋[ecx+0xb0]&3 门·R408 已钉体前段）")
    emit("")

    # ---------------------------------------------------------------- Q8 CScrollBar 自体族
    emit("## Q8 CScrollBar 自体族")
    owaba = vtable_owners(0x6F0ABA60)
    ok8 = (any(n == "CScrollBar" and o == 0xC for n, o in owaba)
           and NOTIFY[0x6F0ABA9A] == "1" and NOTIFY[0x6F0ABADC] == "1"
           and NOTIFY[0x6F0ABD88] == "1" and NOTIFY[0x6F0ABDA7] == "1"
           and NOTIFY[0x6F0AB858] == "1" and NOTIFY[0x6F0ABA58] == "1")
    check("q8_cscrollbar_family", ok8,
          "0x6f0aba60＝CScrollBar slot3 接收站（vt 0x6f95b5c8+0xc·库 menu-parity 2974 五臂转录 join）"
          "2 站＝token 0x40110064 +step／0x40110065 −step（notify=1 双站·站后 FUN_6f0abd00 武装）；"
          "0x6f0abd20＝自动重复体（0.125f 门限·库 E-0325h F19 join）2 站 notify=1；"
          "0x6f0ab840／0x6f0aba40＝两 leaf ±step 体（各 30B·`SetPosition([ecx+0x1f4]∓[ecx+0x1f8], 1)`·"
          "零 E8 零 vt＝指针/间接面）notify=1")
    emit("")

    # ---------------------------------------------------------------- Q9 CTextArea/Chat 族
    emit("## Q9 CTextArea / Chat 滚动族")
    ok9 = (NOTIFY[0x6F0B63EA] == "1" and NOTIFY[0x6F0B6426] == "1"
           and NOTIFY[0x6F0B644E] == "1" and NOTIFY[0x6F0B647E] == "1"
           and NOTIFY[0x6F0B64A6] == "1" and NOTIFY[0x6F0B64C6] == "1"
           and [NOTIFY[s] for s in hosts[0x6F0B6180]] == ["0", "0", "0"]
           and NOTIFY[0x6F0B589E] == "1")
    check("q9_ctextarea_family", ok9,
          "0x6f0b63b0 位−行框数／0x6f0b63f0 位+行框数／0x6f0b6430 下滚一行／0x6f0b6460 上滚一行／"
          "0x6f0b6490 位取下限／0x6f0b64b0 位取上限＝六 leaf 滚动交互小体全 notify=1（库 e0325:455/"
          "menu-parity 2975 join）；0x6f0b6180 滚到底支谓词体 3 站 notify=0（库 menu-chat-hist U2 未决域）；"
          "0x6f0b56e0 TEXTAREA ctor 终态 1 站＝复位 1.0f notify=1（库 E-0325 事实④ join）")
    emit("")

    # ---------------------------------------------------------------- Q10 Options/Esc 族
    emit("## Q10 Options / Esc 面板族")
    opts = {0x6F093A60: ["1"], 0x6F295030: ["1"] * 5, 0x6F38E650: ["1", "0", "0"],
            0x6F38E940: ["0", "0"], 0x6F38ED40: ["0"], 0x6F39D810: ["0", "0", "0"],
            0x6F39DB40: ["0", "0"], 0x6F39DF90: ["0"]}
    ok10 = all([NOTIFY[s] for s in hosts[h]] == nn for h, nn in opts.items())
    check("q10_options_family", ok10,
          "0x6f093a60＝FDF apply[11] SLIDER（库 E-0315/E-0325 join）1 站 notify=1 值 [esi+0x1bc]；"
          "0x6f295030＝偏好→控件初值装载主体（库 E-0272 未决①闭 join）5 站 notify=1（int→double 表 [eax*8+0x6f9517c0]"
          "→float 惯用式·接收方 [esi+0x200/208/238/27c/274]）；0x6f38e650（3 站 1/0/0）／0x6f38e940（2 站 0/0）／"
          "0x6f38ed40（1 站 0）＝Options per-tab apply/重应用（库 E-0192 c9/ca/E-0127 三滚动项 join）；"
          "0x6f39d810（3 站 0）／0x6f39db40（2 站 0）／0x6f39df90（1 站 0）＝CEscMenuOptionsPanel case0/1/2"
          "（库 E-0192 表行 join）")
    emit("")

    # ---------------------------------------------------------------- Q11 构造/清理/杂项
    emit("## Q11 构造 / 清理 / 杂项宿主")
    misc_const = {0x6F0ACF83: "0", 0x6F0AD593: "0", 0x6F0B44D3: "0", 0x6F29B7FE: "0"}
    misc_one = {0x6F0B589E: "0x3f800000", 0x6F29AB82: "0x3f800000", 0x6F2B74BE: "0x3f800000"}
    ok11 = (all(val_imm_of(s) == v for s, v in misc_const.items())
            and all(val_imm_of(s) == v for s, v in misc_one.items())
            and NOTIFY[0x6F29B8D6] == "0" and NOTIFY[0x6F29FA36] == "1"
            and [NOTIFY[s] for s in hosts[0x6F296F90]] == ["1", "1"]
            and [NOTIFY[s] for s in hosts[0x6F0AD520]] == ["1"]
            and [NOTIFY[s] for s in hosts[0x6F0ADF70]] == ["1", "1"]
            and [NOTIFY[s] for s in hosts[0x6F0B5340]] == ["1", "1"])
    check("q11_misc_hosts", ok11,
          "0x6f0acdf0＝FDF id16 LISTBOX 装载体（库 battle 台账 5280 表 join）复位 0 notify=1；"
          "0x6f0b4350＝FDF id23 CHATDISPLAY 装载体复位 0 notify=1；0x6f0ad520／0x6f0adf70／0x6f0b5340＝"
          "未名滚动/复位体（库零命中·照录）notify=1；0x6f29ab20＝列表族 slot94 全清复位 1.0f notify=0"
          "（库 e0122:86 join）；0x6f29b710 选中行对齐／0x6f29b7a0 末项置底（库 E-0322 join）notify=0；"
          "0x6f29b880 置旗族一体值 [ecx+0x1f0] notify=0；0x6f29f940 未名（+0x210 接收方）notify=1；"
          "0x6f296f90 滚轮步进体（库零命中·e0325m RD 在档）2 站 notify=1；0x6f2b7410＝"
          "CBattleNetChatActionMenu slot55 复位 1.0f notify=0")
    emit("")

    # ---------------------------------------------------------------- 照录
    emit("## 照录（本窗不取）")
    emit("    R408 沿留④ 0x6f56b6f0／0x6f573b10 业务名（间接链上游）／⑤ World 带宿主体级转录（对局线域按需）"
         "＝照录不启动。")
    emit("")

    # ---------------------------------------------------------------- 站表（自足）
    emit("## 72 站逐站表（站 / 宿主 / notify / 常量值）")
    for s in sites_sorted:
        vi = val_imm_of(s)
        emit(f"    0x{s:08x}  host=0x{SITE_HOST[s]:08x}  notify={NOTIFY[s]}"
             + (f"  const={vi}" if vi else ""))
    emit("")

    n_pass = sum(1 for _, ok in CHECKS if ok)
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len(CHECKS) - n_pass}")
    return len(CHECKS) - n_pass


def main():
    fails = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"[write] {SUMMARY_REL} ({len(text.encode('utf-8'))} bytes)")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read().decode("utf-8")
        print("[check]", "IDENTICAL" if want == text else "MISMATCH")
        if want != text:
            fails = fails or 1
    else:
        print(text)
    if "--write" in sys.argv and fails:
        os.remove(SUMMARY_REL)
        print("[write] FAIL>0 -> summary removed")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
