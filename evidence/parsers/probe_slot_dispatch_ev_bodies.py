# -*- coding: utf-8 -*-
"""SLOT-DISPATCH-EV 探针：CPlayerSlot slot3 六路分发目标族站级全形＋slot21 真尾定界＋
邻体 RTTI 定谳（menu 台账 R408 沿留①②·本窗 R410）。

用法：
  python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py          # 打印并自检
  python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/slot-dispatch-ev-20261215.md；menu 台账 R408 沿留①②）：
  Q0 查库对账＝六路语义在库三重覆盖（E-0273 D4／E-0277 D 级／E-0321 增补 Q1＋消费注记四；
     raw out-20261118130611-e277b-playerslot-handlers-ljx8.json 10/10）＝引用不重证。
     R408「15 地址全库零命中」系地址记法假阴性（库内为 Ghidra 记法 FUN_6f29xxxx，无 0x 前缀）。
  Q1 分发体 0x6f296ae0 站级全形（序言／cmp 5／跳表六值／六臂／缺省尾跳／vt 安装）。
  Q2 四体站级全形＝case0 0x6f298e30／case1 0x6f298560（跳表 0x6f2985f0）／case2 0x6f298f50／
     case3 0x6f296d40（跳表 0x6f296dd8）——每体 call 站谱＋跳表 idx→臂映射逐项钉。
  Q3 case4/5 join-only＝同头同形（指令级 15 条）＋帧名串锚 0x6f979d28＋FUN_6f29eac0 分参（观战门）。
  Q4 R405/R408 extent 勘正＝旧终点相对真尾的越界量与吞并的邻体 call。
  Q5 slot21 基类真尾（内嵌 7 项键码跳表）＋覆写族 RTTI 定谳（CMapList／CMapPreferenceBox／
     CCheckListBox slot21）＋slot43 基类体（16 表安装）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
真尾规则（本窗立；「ret 后随 CC／55 8B EC」extent 法在带内嵌跳表的函数上必失步——
R405 slot21 [..0x6f2978a1)／R408 0x6f298560 [..0x6f298622)／0x6f296d40 [..0x6f296e35) 三例）：
  线性解码自入口；遇 `jmp dword ptr [reg*l + disp32]` 记跳表基 T，指令地址达 T 即止；
  code_end＝末个 ret／无条件 jmp 之尾；[code_end,T)＝对齐垫；表项数＝前置 cmp 上界＋1；
  表后为 CC 填充或下一函数序言。无跳表时 code_end＝首个处于指令边界且前一条为终结指令的 CC。
"""
import hashlib
import json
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

SUMMARY_REL = os.path.join("evidence", "summaries", "slot-dispatch-ev-bodies.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
E277B_RAW = os.path.join("evidence", "raw", "out-20261118130611-e277b-playerslot-handlers-ljx8.json")
E277B_RAW_SHA256 = "bd0e21396df5333bb935ce4f671524eecd55386351d4442ef98f8a78e26a3efc"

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


def rstr(va, n=64):
    o = va2off(va)
    if o is None:
        return None
    return data[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def raw_e8_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def all_refs(val):
    hits = []
    for name, sva2, v, raw2, r in secs:
        if name not in (".text", ".rdata", ".data"):
            continue
        seg = data[raw2:raw2 + min(v, r)]
        idx = 0
        while True:
            j = seg.find(struct.pack("<I", val), idx)
            if j < 0:
                break
            hits.append((name, sva2 + j))
            idx = j + 1
    return hits


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    name = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def vtable_owners(fn):
    """函数在各 vtable 的安装：(vtable 起, RTTI 名, 槽字节偏移)；只取 .rdata 对齐 dword。"""
    out = []
    for name, a in all_refs(fn):
        if name != ".rdata" or (a & 3):
            continue
        st = None
        for back in range(0, 0x400, 4):
            nm = rtti_name(a - back)
            if nm:
                st = (a - back, nm)
                break
        if st:
            out.append((st[0], st[1].replace(".?AV", "").replace("@@", ""), a - st[0]))
        else:
            out.append((None, None, None))
    return sorted(out)


def is_term(x):
    return x.mnemonic in ("ret", "retf", "jmp", "ljmp")


def is_indexed_jmp(x):
    return x.mnemonic == "jmp" and "dword ptr [" in x.op_str and "*" in x.op_str


def shape(entry, maxb=0x1000):
    """真尾规则：返回 dict(ins, code_end, T, n, vals, pad, after, cc_after, next, cc_before)。"""
    off = va2off(entry)
    code = data[off:off + maxb]
    ins = []
    T = None
    for x in md.disasm(code, entry):
        if T is not None and x.address >= T:
            break
        if x.mnemonic == "int3":
            if not ins or not is_term(ins[-1]):
                return None
            break
        ins.append(x)
        if is_indexed_jmp(x):
            T = int(x.op_str.rsplit("+", 1)[1].rstrip("] "), 16)
    if not ins:
        return None
    code_end = max(x.address + x.size for x in ins if is_term(x))
    n = 0
    vals = []
    if T is not None:
        k = max(i for i, x in enumerate(ins) if is_indexed_jmp(x))
        cmp_ins = ins[k - 2]
        n = int(cmp_ins.op_str.rsplit(", ", 1)[1], 16) + 1
        vals = [rd(T + 4 * i) for i in range(n)]
        after = T + 4 * n
        pad = data[va2off(code_end):va2off(T)]
    else:
        after = code_end
        pad = b""
    cc_after = 0
    while data[va2off(after + cc_after)] == 0xCC:
        cc_after += 1
    nxt = after + cc_after
    cc_before = 0
    while data[va2off(entry - 1 - cc_before)] == 0xCC:
        cc_before += 1
    return dict(ins=ins, code_end=code_end, T=T, n=n, vals=vals, pad=pad, after=after,
                cc_after=cc_after, nxt=nxt, cc_before=cc_before)


def calls_of(sh, lo=None, hi=None):
    out = []
    for x in sh["ins"]:
        if x.mnemonic != "call":
            continue
        if lo is not None and x.address < lo:
            continue
        if hi is not None and x.address >= hi:
            continue
        if x.op_str.startswith("dword ptr ["):
            out.append((x.address, x.op_str))
        else:
            out.append((x.address, "0x%08x" % int(x.op_str, 16)))
    return out


def ops_of(sh, hi=None):
    hi = hi if hi is not None else (sh["T"] if sh["T"] is not None else sh["code_end"])
    return {x.address: (x.mnemonic, x.op_str) for x in sh["ins"] if x.address < hi}


def has(ops, addr, mnemonic, op_str):
    return ops.get(addr) == (mnemonic, op_str)


def is_mov_imm(ops, addr, reg, val):
    """站 addr 处为 `mov reg, imm` 且 imm==val（capstone 对小立即数按十进制渲染，故解析比较）。"""
    got = ops.get(addr)
    if not got or got[0] != "mov" or not got[1].startswith(reg + ", "):
        return False
    return int(got[1].rsplit(", ", 1)[1], 16) == val


def head_seq(sh, lo, hi, base):
    """[lo,hi) 指令序列（助记符, 操作数）；体内条件跳转目标改记相对 base 偏移。"""
    out = []
    for x in sh["ins"]:
        if lo <= x.address < hi:
            o = x.op_str
            if x.mnemonic.startswith("j") and o.startswith("0x"):
                o = "rel%+#x" % (int(o, 16) - base)
            out.append((x.mnemonic, o))
    return out


def table_first_call(sh):
    """跳表机械解码：(键基, ja 缺省臂址, {键: 首 call 目标｜'@'＝落在 ja 缺省臂})。
    键基取跳转前最近的 sub/add eax（add 负立即数＝减）；表项＝紧随 code 的 dword 列表。"""
    k = max(i for i, x in enumerate(sh["ins"]) if is_indexed_jmp(x))
    ja_tgt = int(sh["ins"][k - 1].op_str, 16)
    base = 0
    for x in reversed(sh["ins"][:k]):
        if x.mnemonic in ("sub", "add") and x.op_str.startswith("eax, "):
            imm = int(x.op_str.rsplit(", ", 1)[1], 16)
            base = imm if x.mnemonic == "sub" else (-imm) & 0xFFFFFFFF
            break
    out = {}
    for i, e in enumerate(sh["vals"]):
        first = "@"
        if e != ja_tgt:
            j = next(k2 for k2, x in enumerate(sh["ins"]) if x.address == e)
            while j < len(sh["ins"]) and not is_term(sh["ins"][j]):
                x = sh["ins"][j]
                if x.mnemonic == "call":
                    first = x.op_str if x.op_str.startswith("dword ptr [") else "0x%08x" % int(x.op_str, 16)
                    break
                j += 1
        out[base + i] = first
    return base, ja_tgt, out


def fmt_calls(cs):
    return "／".join(f"0x{a:x}→{t}" for a, t in cs)


def listing(title, sh, note=""):
    ce, T = sh["code_end"], sh["T"]
    span = T if T is not None else ce
    emit(f"### {title}  code_end=0x{ce:x}  T={'0x%x' % T if T is not None else '-'}  "
         f"n={sh['n']}  after=0x{sh['after']:x}  CC前{sh['cc_before']}/后{sh['cc_after']}  "
         f"next=0x{sh['nxt']:x}{('  ' + note) if note else ''}")
    for x in sh["ins"]:
        if x.address >= span:
            break
        tag = "  <pad>" if x.address >= ce else ""
        emit(f"0x{x.address:08x}: {x.bytes.hex():<22} {x.mnemonic} {x.op_str}{tag}")


# ---------------------------------------------------------------- fixed tables (本窗钉值)
DISP = 0x6F296AE0
ARMS = [  # (转发臂 call 站, handler)
    (0x6F296AF5, 0x6F298E30), (0x6F296AFE, 0x6F298F50), (0x6F296B07, 0x6F298560),
    (0x6F296B10, 0x6F296D40), (0x6F296B19, 0x6F298EC0), (0x6F296B22, 0x6F296060),
]
DISP_TABLE_VALS = [0x6F296AF5, 0x6F296B07, 0x6F296AFE, 0x6F296B10, 0x6F296B19, 0x6F296B22]

CASE0_CALLS = [(0x6F298E59, "0x6f28d2e0"), (0x6F298E70, "0x6f29cfe0"), (0x6F298E75, "0x6f2821e0"),
               (0x6F298E8F, "0x6f28d2e0"), (0x6F298EA5, "0x6f2864c0")]
CASE1_TABLE = [0x6F298598, 0x6F29857C, 0x6F298583, 0x6F29858A, 0x6F298591]
CASE1_ARMS = {0x6F298598: 0x20, 0x6F29857C: 1, 0x6F298583: 2, 0x6F29858A: 8, 0x6F298591: 4}
CASE1_CALLS = [(0x6F2985A9, "0x6f29cd20"), (0x6F2985AE, "0x6f2821e0"), (0x6F2985BB, "0x6f286b80"),
               (0x6F2985C2, "0x6f30e890"), (0x6F2985D4, "0x6f286260"), (0x6F2985E2, "0x6f286910")]
CASE2_CALLS = [(0x6F298F68, "dword ptr [eax + 0x148]"), (0x6F298F71, "0x6f28ccb0"),
               (0x6F298F7E, "dword ptr [eax + 0x148]"), (0x6F298F94, "0x6f29c260"),
               (0x6F298F99, "0x6f2821e0"), (0x6F298FA6, "0x6f286b80"), (0x6F298FAD, "0x6f30e890"),
               (0x6F298FC1, "0x6f286030"), (0x6F298FD0, "0x6f286810")]
CASE3_TABLE = [0x6F296D7F, 0x6F296D5C, 0x6F296D63, 0x6F296D6A, 0x6F296D71, 0x6F296D78]
CASE3_ARMS = {0x6F296D7F: 0x64, 0x6F296D5C: 0x5A, 0x6F296D63: 0x50, 0x6F296D6A: 0x46,
              0x6F296D71: 0x3C, 0x6F296D78: 0x32}
CASE3_CALLS = [(0x6F296D90, "0x6f29c670"), (0x6F296D95, "0x6f2821e0"), (0x6F296DA2, "0x6f286b80"),
               (0x6F296DA9, "0x6f30e890"), (0x6F296DBB, "0x6f286190"), (0x6F296DC9, "0x6f286890")]

SLOT21 = 0x6F297690
SLOT21_TABLE = [0x6F29770D, 0x6F297762, 0x6F297762, 0x6F29771E, 0x6F29772F, 0x6F297740, 0x6F297751]
SLOT21_KEY_CALL = {0x207: "0x6f29bb80", 0x208: "ret0", 0x209: "ret0", 0x20A: "0x6f29b880",
                   0x20B: "0x6f29b7a0", 0x20C: "0x6f29bd30", 0x20D: "0x6f29bc80"}
SLOT21_CALLS = [(0x6F297698, "0x6f0be360"), (0x6F2976CC, "dword ptr [eax + 0x148]"),
                (0x6F2976DC, "0x6f28dd60"), (0x6F2976ED, "0x6f29bc00"), (0x6F29770F, "0x6f29bb80"),
                (0x6F297720, "0x6f29b880"), (0x6F297731, "0x6f29b7a0"), (0x6F297742, "0x6f29bd30"),
                (0x6F297753, "0x6f29bc80")]

LIST_FAMILY_12 = [  # slot21 基类安装 12 表（+0x54）
    (0x6F976390, "CListBoxWar3"), (0x6F9766A0, "CBattleNetUserListBox"),
    (0x6F9769A4, "CBattleNetNewsBox"), (0x6F976CA8, "CBattleNetFriendsListBox"),
    (0x6F976FAC, "CBattleNetClanMateListBox"), (0x6F978F38, "CCampaignListBox"),
    (0x6F97AFD0, "CBattleNetProfileListBox"), (0x6F97D544, "CBattleNetChatActionMenu"),
    (0x6F992644, "CLeaderboardList"), (0x6F9931FC, "CQuestList"),
    (0x6F993500, "CQuestItemList"), (0x6F995184, "CMultiboardList"),
]
OVERRIDES_4 = [  # slot21 覆写四表（+0x54）
    (0x6F97989C, "CTeamColorMenu", 0x6F297930), (0x6F977D44, "CCheckListBox", 0x6F2975D0),
    (0x6F9785FC, "CMapList", 0x6F297790), (0x6F978A3C, "CMapPreferenceBox", 0x6F297830),
]

OLD_END = {  # R405/R408 旧 extent 终点（勘正对照，登记不翻原文）
    SLOT21: ("R405", 0x6F2978A1), 0x6F298560: ("R408", 0x6F298622), 0x6F296D40: ("R408", 0x6F296E35),
}


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("p0_game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    # ------------------------------------------------------------ Q0
    emit("## Q0 查库对账（R408 沿留①＝语义面已被 E-0273／E-0277／E-0321 覆盖＝引用即闭）")
    raw_ok, raw_detail = False, ""
    if os.path.exists(E277B_RAW):
        rb = open(E277B_RAW, "rb").read()
        sha_raw = hashlib.sha256(rb).hexdigest()
        j = json.loads(rb.decode("utf-8"))
        r0 = j["results"][0]
        addrs = r0["call"]["args"]["addresses"]
        nr = r0["result"]["structuredContent"]["normalized_result"]
        want = ["0x6f298e30", "0x6f298560", "0x6f298f50", "0x6f296d40", "0x6f298ec0", "0x6f296060",
                "0x6f09b470"]
        raw_ok = (sha_raw == E277B_RAW_SHA256 and nr["succeeded"] == 10 and nr["failed"] == 0
                  and all(a in addrs for a in want))
        raw_detail = f"raw sha256 {sha_raw[:16]}…  地址 {len(addrs)} 项 succeeded={nr['succeeded']} failed={nr['failed']}"
    check("q0_e277b_raw_covers_six_handlers", raw_ok, raw_detail)
    emit("    在库覆盖＝E-0273 事实⑥ D4（PlayerSlot 槽3 6 case→handler 表＋内层映射）／E-0277 D 级"
         "（6 case handler 体语义＋raw e277b）／E-0321 增补 Q1（NameMenu 键序＋FUN_6f28d2e0 idx↔"
         "(status,is_comp,ai_diff) 六态编解码＋FUN_6f29cfe0 显隐矩阵 12/12）＋消费注记四"
         "（FUN_6f298ec0 观战门补钉＋申请原语命名 color=0x6f286030／race=0x6f286260／handicap=0x6f286190／"
         "name-status=0x6f2864c0／team=0x6f286670＋本地支 {0x6f286810/890/910/990/a10}）"
         "＋slot55 十帧映射（+0x1a0 NameMenu 事件0／+0x1a4 RaceMenu 事件1／+0x1a8 TeamButton 事件4／"
         "+0x1b4 ColorButton 事件5／+0x1c0 HandicapMenu 事件3）。")
    emit("    R408 勘正（登记不翻原文）＝「查库先行 15 地址全库零命中」系地址记法假阴性：上述三档用 Ghidra 记法 "
         "FUN_6f29xxxx（无 0x 前缀），按 0x6f29xxxx 形检索必漏＝查库须用裸十六进制串。")
    emit("    E-0277 勘正候选（登记不翻原文）＝case0 标签「矩形域／rect」不成立：raw e277b 伪码 FUN_6f298e30 的三个局部量"
         "＝FUN_6f28d2e0(idx,&a,&b,&c) 出参（E-0321 增补 Q1 定谳为槽状态三元组），下游 FUN_6f2864c0＝name-status 申请原语"
         "（E-0321 消费注记四）⇒ case0＝NameMenu 选择体（事件0）。")
    emit("")

    # ------------------------------------------------------------ Q1
    emit("## Q1 分发体 0x6f296ae0 站级全形（CPlayerSlot slot3）")
    sd = shape(DISP)
    ok1 = (sd is not None and sd["code_end"] == 0x6F296B34 and sd["T"] == 0x6F296B34 and sd["pad"] == b""
           and sd["n"] == 6 and sd["vals"] == DISP_TABLE_VALS and sd["after"] == 0x6F296B4C
           and sd["cc_after"] == 4 and sd["nxt"] == 0x6F296B50 and sd["cc_before"] == 12
           and has(ops_of(sd), 0x6F296AE0, "push", "ebp") and has(ops_of(sd), 0x6F296AE1, "mov", "ebp, esp")
           and has(ops_of(sd), 0x6F296AE3, "mov", "edx, dword ptr [ebp + 8]")
           and has(ops_of(sd), 0x6F296AE6, "mov", "eax, dword ptr [edx + 8]")
           and has(ops_of(sd), 0x6F296AE9, "cmp", "eax, 5") and has(ops_of(sd), 0x6F296AEC, "ja", "0x6f296b2b")
           and has(ops_of(sd), 0x6F296AEE, "jmp", "dword ptr [eax*4 + 0x6f296b34]")
           and has(ops_of(sd), 0x6F296B2B, "mov", "dword ptr [ebp + 8], edx")
           and has(ops_of(sd), 0x6F296B2E, "pop", "ebp") and has(ops_of(sd), 0x6F296B2F, "jmp", "0x6f09b470"))
    check("q1_dispatcher_shape", ok1,
          "code [0x6f296ae0,0x6f296b34) 84B＋跳表 [0x6f296b34,0x6f296b4c) 6×4B＋CC 4B→next 0x6f296b50；"
          "CC run [0x6f296ad4,e0) 12B 前置；序言 push ebp@ae0／mov ebp,esp@ae1（R408 head 列举漏列此条，站址不误）；"
          "缺省臂 mov [ebp+8],edx@b2b／pop ebp@b2e／jmp 0x6f09b470@b2f（基座尾跳·E-0273/E-0277 在库）")
    listing("分发体 0x6f296ae0", sd)
    ok_arms = True
    for st, tgt in ARMS:
        od = ops_of(sd)
        if not (has(od, st, "call", "0x%08x" % tgt) and has(od, st + 5, "pop", "ebp")
                and has(od, st + 6, "ret", "4")):
            ok_arms = False
            emit(f"    !! arm 0x{st:x} mismatch")
    check("q1_dispatcher_arms", ok_arms,
          "六臂＝call handler／pop ebp／ret 4（各 9B；handler 以裸 ret 返臂尾＝E-0273『臂尾 ret 4 透传』字节级同）"
          "＝" + fmt_calls([(a, "0x%08x" % t) for a, t in ARMS]))
    owners = vtable_owners(DISP)
    check("q1_dispatcher_install", owners == [(0x6F979B94, "CPlayerSlot", 0xC)] and raw_e8_sites(DISP) == [],
          "唯一 .rdata 安装 0x6f979ba0＝CPlayerSlot vt 0x6f979b94+0x0c（slot3）·零 E8 caller＝纯虚槽面（R408 复钉）")
    one_caller = all(raw_e8_sites(t) == [s] for s, t in ARMS)
    check("q1_handler_single_caller", one_caller,
          "六 handler 各恰 1 个 E8 caller＝对应转发臂（无其他直调入口）")
    emit("")

    # ------------------------------------------------------------ Q2
    emit("## Q2 四体站级全形（R408 已界内 call 面的四体）")
    s0 = shape(0x6F298E30)
    o0 = ops_of(s0)
    ok0 = (s0["T"] is None and s0["code_end"] == 0x6F298EB6 and s0["cc_after"] == 10 and s0["nxt"] == 0x6F298EC0
           and s0["cc_before"] == 4 and calls_of(s0) == CASE0_CALLS
           and has(o0, 0x6F298E3B, "mov", "eax, dword ptr [esi + 0x1a0]")
           and has(o0, 0x6F298E41, "mov", "ebx, dword ptr [eax + 0x1f0]")
           and has(o0, 0x6F298E53, "push", "dword ptr [esi + 0x184]")
           and has(o0, 0x6F298E5E, "lea", "eax, [esi + 0x174]")
           and has(o0, 0x6F298E8E, "push", "ebx")
           and has(o0, 0x6F298E9F, "push", "dword ptr [esi + 0x1c8]")
           and has(o0, 0x6F298EAC, "mov", "eax, 1") and has(o0, 0x6F298EB5, "ret", ""))
    check("q2_case0_name_menu", ok0,
          "case0＝0x6f298e30＝NameMenu 选择体（事件0；E-0321 slot55 十帧映射 join）code 134B [0x6f298e30,0x6f298eb6)·CC 前4/后10；"
          "call 站谱＝" + fmt_calls(CASE0_CALLS) + "＝①FUN_6f28d2e0([this+0x184],&[ebp-0xc],&[ebp-8],&[ebp-4]) 槽态解码（站 e59）→"
          "②FUN_6f29cfe0(this,[ebp-0xc],[ebp-8],[ebp-4],&this+0x174) 显隐矩阵（站 e70·E-0321 Q1-E3）→③FUN_6f2821e0 全局 getter（站 e75）在场门→"
          "④FUN_6f28d2e0(ebx=[[this+0x1a0]+0x1f0],&[ebp-0xc],&[ebp-8],&[ebp-4]) 选中项解码（站 e8f）→"
          "⑤FUN_6f2864c0([this+0x1c8],[ebp-0xc],[ebp-8],[ebp-4]) name-status 申请"
          "（站 ea5·E-0321 消费注记四）→恒返 1")
    listing("case0 0x6f298e30", s0)

    s1 = shape(0x6F298560)
    o1 = ops_of(s1)
    arms1 = all(is_mov_imm(o1, a, "esi", v) for a, v in CASE1_ARMS.items())
    ok1b = (s1["T"] == 0x6F2985F0 and s1["code_end"] == 0x6F2985F0 and s1["pad"] == b"" and s1["n"] == 5
            and s1["vals"] == CASE1_TABLE and s1["after"] == 0x6F298604 and s1["cc_after"] == 12
            and s1["nxt"] == 0x6F298610 and calls_of(s1) == CASE1_CALLS and arms1
            and has(o1, 0x6F298564, "mov", "eax, dword ptr [edi + 0x1a4]")
            and has(o1, 0x6F29856A, "mov", "eax, dword ptr [eax + 0x1f0]")
            and has(o1, 0x6F298570, "cmp", "eax, 4") and has(o1, 0x6F298573, "ja", "0x6f298598")
            and has(o1, 0x6F29859D, "mov", "eax, dword ptr [edi + 0x188]")
            and has(o1, 0x6F2985CE, "push", "dword ptr [edi + 0x1c8]"))
    idx1 = {i: "0x%x" % CASE1_ARMS[v] for i, v in enumerate(CASE1_TABLE)}
    idx1["ja"] = "0x%x" % CASE1_ARMS[0x6F298598]
    check("q2_case1_race_menu", ok1b,
          "case1＝0x6f298560＝RaceMenu 选择体（事件1）code 144B [0x6f298560,0x6f2985f0)＋跳表 5 项 [0x6f2985f0,0x6f298604)＋CC 12B；"
          "跳表 idx→位码 " + json.dumps(idx1) + "（E-0277／E-0321 在库 {1→1,2→2,3→8,4→4,缺省→0x20} 字节级同；"
          "idx0 与 ja 同落 mov esi,0x20@0x6f298598＝E-0273『idx0→出口』）；现值域 [+0x188]@0x6f29859d；"
          "call 站谱＝" + fmt_calls(CASE1_CALLS) + "＝setter(旧值)→全局 getter→FUN_6f286b80→S6 门 0x6f30e890→"
          "过门 race 申请 0x6f286260([+0x1c8],码)／不过门本地 0x6f286910(码) 双路→恒返 1")
    listing("case1 0x6f298560", s1)

    s2 = shape(0x6F298F50)
    o2 = ops_of(s2)
    ok2 = (s2["T"] is None and s2["code_end"] == 0x6F298FDE and s2["cc_after"] == 2 and s2["nxt"] == 0x6F298FE0
           and s2["cc_before"] == 6 and calls_of(s2) == CASE2_CALLS
           and has(o2, 0x6F298F53, "mov", "ecx, dword ptr [esi + 0x1c4]")
           and has(o2, 0x6F298F5D, "cmp", "dword ptr [ecx + 0x23c], 0")
           and has(o2, 0x6F298F86, "mov", "eax, dword ptr [esi + 0x18c]")
           and has(o2, 0x6F298FB8, "push", "1") and has(o2, 0x6F298FBB, "push", "dword ptr [esi + 0x1c8]")
           and has(o2, 0x6F298FCF, "push", "ebx"))
    check("q2_case2_team_color_dialog", ok2,
          "case2＝0x6f298f50＝队伍/色选择体（事件2·E-0277 命名；查询对象 [+0x1c4]＝case4/5 懒建的 TeamColorMenu 弹窗对象·vt+0x148 查询×2）"
          "code 142B [0x6f298f50,0x6f298fde)·CC 前6/后2；"
          "[obj+0x23c]==0 支（站 f5d·E-0277 记作 dword 下标 [+0x8f]）＝零选→FUN_6f28ccb0(查询值)；否则≠现值 [+0x18c]→setter(旧值)→"
          "同门双路 color 申请 0x6f286030([+0x1c8],值,1)／本地 0x6f286810(值)；call 站谱＝" + fmt_calls(CASE2_CALLS) + "→恒返 1")
    listing("case2 0x6f298f50", s2)

    s3 = shape(0x6F296D40)
    o3 = ops_of(s3)
    arms3 = all(is_mov_imm(o3, a, "esi", v) for a, v in CASE3_ARMS.items())
    ok3 = (s3["T"] == 0x6F296DD8 and s3["code_end"] == 0x6F296DD7 and s3["pad"] == b"\x90" and s3["n"] == 6
           and s3["vals"] == CASE3_TABLE and s3["after"] == 0x6F296DF0 and s3["cc_after"] == 0
           and s3["nxt"] == 0x6F296DF0 and data[va2off(0x6F296DF0):va2off(0x6F296DF0) + 3] == b"\x55\x8b\xec"
           and calls_of(s3) == CASE3_CALLS and arms3
           and has(o3, 0x6F296D44, "mov", "eax, dword ptr [edi + 0x1c0]")
           and has(o3, 0x6F296D4A, "mov", "eax, dword ptr [eax + 0x1f0]")
           and has(o3, 0x6F296D50, "cmp", "eax, 5") and has(o3, 0x6F296D53, "ja", "0x6f296d7f")
           and has(o3, 0x6F296D84, "mov", "eax, dword ptr [edi + 0x194]")
           and has(o3, 0x6F296DB5, "push", "dword ptr [edi + 0x1c8]"))
    idx3 = {i: "0x%x" % CASE3_ARMS[v] for i, v in enumerate(CASE3_TABLE)}
    idx3["ja"] = "0x%x" % CASE3_ARMS[0x6F296D7F]
    check("q2_case3_handicap_menu", ok3,
          "case3＝0x6f296d40＝HandicapMenu 选择体（事件3）code 151B [0x6f296d40,0x6f296dd7)＋nop 垫 1B＋跳表 6 项 [0x6f296dd8,0x6f296df0)"
          "＋后随下一函数序言（无 CC）；跳表 idx→档位 " + json.dumps(idx3) + "（E-0277 {1→90,2→80,3→70,4→60,5→50,缺省→100} 字节级同；"
          "idx0 与 ja 同落 100）；现值域 [+0x194]@0x6f296d84；call 站谱＝" + fmt_calls(CASE3_CALLS) +
          "＝setter(旧值)→全局 getter→FUN_6f286b80→S6 门→过门 handicap 申请 0x6f286190([+0x1c8],档)／不过门本地 0x6f286890(档)→恒返 1")
    listing("case3 0x6f296d40", s3)

    trio = ([t for _a, t in CASE1_CALLS[1:4]] == [t for _a, t in CASE3_CALLS[1:4]]
            and [t for _a, t in CASE1_CALLS[1:4]] == [t for _a, t in CASE2_CALLS[4:7]]
            and [t for _a, t in CASE1_CALLS[1:4]] == ["0x6f2821e0", "0x6f286b80", "0x6f30e890"])
    check("q2_trio_shared_mid_chain", trio,
          "case1/2/3 中段同链＝setter(旧值)→FUN_6f2821e0 全局 getter→在场门 je→FUN_6f286b80→S6 门 FUN_6f30e890→"
          "test eax,eax 双路（在线申请／本地支）＝三体同形；三对申请原语＝race {0x6f286260,0x6f286910}／"
          "color {0x6f286030,0x6f286810}／handicap {0x6f286190,0x6f286890}（E-0321 消费注记四命名 join）")
    emit("")

    # ------------------------------------------------------------ Q3
    emit("## Q3 case4/5 join-only（R405 TeamColorMenu 懒建宿主对·E-0277／E-0321 在库语义引用不重取）")
    s4 = shape(0x6F298EC0)
    s5 = shape(0x6F296060)
    o4, o5 = ops_of(s4), ops_of(s5)
    head4 = head_seq(s4, 0x6F298EC3, 0x6F298EFC, 0x6F298EC0)
    head5 = head_seq(s5, 0x6F296063, 0x6F29609C, 0x6F296060)
    ok4 = (len(head4) == 15 and head4 == head5 and rstr(0x6F979D28, 16) == "TeamColorMenu"
           and s4["code_end"] == 0x6F298F4A and s4["cc_after"] == 6 and s4["nxt"] == 0x6F298F50
           and s5["code_end"] == 0x6F2960C1 and s5["cc_after"] == 15 and s5["nxt"] == 0x6F2960D0
           and calls_of(s4) == [(0x6F298ECC, "0x6f2c0920"), (0x6F298EE5, "0x6f0909c0"),
                                (0x6F298EF7, "0x6f29aa70"), (0x6F298F3E, "0x6f29eac0")]
           and calls_of(s5) == [(0x6F29606C, "0x6f2c0920"), (0x6F296085, "0x6f0909c0"),
                                (0x6F296097, "0x6f29aa70"), (0x6F2960B5, "0x6f29eac0")]
           and has(o4, 0x6F298ED9, "mov", "ecx, 0x6f979d28") and has(o4, 0x6F298EDE, "push", "0x2422")
           and has(o5, 0x6F296079, "mov", "ecx, 0x6f979d28") and has(o5, 0x6F29607E, "push", "0x2422")
           and has(o4, 0x6F298EFC, "mov", "eax, dword ptr [esi + 0x184]")
           and has(o4, 0x6F298F02, "cmp", "eax, 2") and has(o4, 0x6F298F07, "cmp", "eax, 3")
           and has(o4, 0x6F298F0C, "cmp", "eax, 4")
           and has(o4, 0x6F298F38, "push", "dword ptr [esi + 0x1a8]")
           and has(o5, 0x6F2960AF, "push", "dword ptr [esi + 0x1b4]")
           and has(o5, 0x6F2960AB, "push", "0xc") and has(o5, 0x6F2960AD, "push", "1"))
    check("q3_case45_join", ok4,
          "同头同形（指令级 15 条·[0x6f298ec3,0x6f298efc)≡[0x6f296063,0x6f29609c)·call rel32 与 jne 目标随址而异非字节恒等＝E-0273『同头逐字』措辞精化）"
          "＝[+0x1c4]==0 懒建（FUN_6f2c0920→FUN_6f0909c0(ecx=\"TeamColorMenu\"@0x6f979d28, 0, 0x2422, [+0x1c8]; edx=FUN_6f2c0920())→"
          "FUN_6f29aa70(ecx=新对象, 2, this, 1) 注册→[+0x1c4]=eax）；尾调 FUN_6f29eac0 分参＝case4 0x6f298ec0"
          "（TeamButton 事件4·[+0x1a8],0,[+0x168],0xffff,is_referee[+0x16c],has_obs[+0x170]·槽态∈{2,3,4} 两参清零＝E-0321 观战门）"
          "／case5 0x6f296060（ColorButton 事件5·[+0x1b4],1,0xc,0xffff,0,0 定参）＝R405『TeamColorMenu 重载宿主』措辞 join "
          "E-0277『懒建对话框＋列表查询』；extent [0x6f298ec0,0x6f298f4a)／[0x6f296060,0x6f2960c1) 复钉")
    emit("")

    # ------------------------------------------------------------ Q4
    emit("## Q4 R405/R408 extent 勘正（登记不翻原文）")
    s21 = shape(SLOT21)
    s790 = shape(0x6F297790)
    s830 = shape(0x6F297830)
    s8610 = shape(0x6F298610)
    s6df0 = shape(0x6F296DF0)
    true_end = {SLOT21: s21["after"], 0x6F298560: s1["after"], 0x6F296D40: s3["after"]}
    swallowed = {
        SLOT21: [("0x6f297790 CMapList slot21 覆写", calls_of(s790)),
                 ("0x6f297830 CMapPreferenceBox slot21 覆写", calls_of(s830))],
        0x6F298560: [("0x6f298610（TeamSetup case2 thin→FUN_6f29a640）", calls_of(s8610))],
        0x6F296D40: [("0x6f296df0（TeamSetup case0xb handler·E-0273）", calls_of(s6df0))],
    }
    ok_q4 = (s21["after"] == 0x6F297788 and s1["after"] == 0x6F298604 and s3["after"] == 0x6F296DF0
             and all(v[1] > true_end[k] for k, v in OLD_END.items())
             and data[va2off(0x6F29782F)] == 0xCC
             and OLD_END[SLOT21][1] == s830["code_end"]
             and len(calls_of(s1)) + len(calls_of(s8610, hi=OLD_END[0x6F298560][1])) == 7
             and len(calls_of(s3)) + len(calls_of(s6df0, hi=OLD_END[0x6F296D40][1])) == 8)
    check("q4_old_extent_overrun", ok_q4,
          "旧 extent 终点 vs 真足迹＝slot21 0x6f2978a1→0x6f297788（越 0x119B·吞 CMapList slot21 覆写 0x6f297790 全体＋"
          "CMapPreferenceBox slot21 覆写 0x6f297830 全体；旧终点恰＝后者真尾）／0x6f298560 0x6f298622→0x6f298604"
          "（越 0x1eB·吞 0x6f298610 一体）／0x6f296d40 0x6f296e35→0x6f296df0（越 0x45B·吞 0x6f296df0 一体）；"
          "R408「界内 7 call／8 call」＝真值 6／6 各加邻体 1／2 call（0x6f29a640／0x6f2917f0+0x6f28ccb0）；"
          "0x6f29782f=0xCC 复钉（CC run [0x6f297828,0x6f297830) 8B）；成因＝三函数尾后均内嵌 switch 跳表（ret 后无 CC），"
          "「ret 后随 CC／55 8B EC」extent 法线性解码穿表失步")
    for k, (_who, old) in OLD_END.items():
        emit(f"    fn 0x{k:x}: 旧终点 0x{old:x} → 真足迹终 0x{true_end[k]:x}（越 {old - true_end[k]:#x}B）")
        for nm, cs in swallowed[k]:
            emit(f"      吞并邻体 {nm}: call {fmt_calls(cs)}")
    emit("")

    # ------------------------------------------------------------ Q5
    emit("## Q5 slot21 真尾＋覆写族 RTTI 定谳＋slot43 基类体")
    o21 = ops_of(s21)
    base21, ja21, raw21 = table_first_call(s21)
    key_map = {k: ("ret0" if v == "@" and has(o21, ja21, "xor", "eax, eax") else v)
               for k, v in raw21.items()}
    ok5 = (s21["code_end"] == 0x6F297769 and s21["T"] == 0x6F29776C and s21["pad"] == b"\x8d\x49\x00"
           and s21["n"] == 7 and s21["vals"] == SLOT21_TABLE and s21["after"] == 0x6F297788
           and s21["cc_after"] == 8 and s21["nxt"] == 0x6F297790 and s21["cc_before"] == 12
           and base21 == 0x207 and calls_of(s21) == SLOT21_CALLS and key_map == SLOT21_KEY_CALL
           and has(o21, 0x6F2976AB, "cmp", "eax, 0x205") and has(o21, 0x6F2976B2, "je", "0x6f2976eb")
           and has(o21, 0x6F2976B4, "cmp", "eax, 0x20") and has(o21, 0x6F2976B7, "je", "0x6f297751")
           and has(o21, 0x6F2976BD, "cmp", "eax, 0x201") and has(o21, 0x6F2976C2, "jne", "0x6f297762")
           and has(o21, 0x6F2976FC, "sub", "eax, 0x207") and has(o21, 0x6F297701, "cmp", "eax, 6")
           and has(o21, 0x6F297704, "ja", "0x6f297762")
           and has(o21, 0x6F297706, "jmp", "dword ptr [eax*4 + 0x6f29776c]")
           and has(o21, 0x6F297762, "xor", "eax, eax") and has(o21, 0x6F297766, "ret", "4"))
    check("q5_slot21_true_tail", ok5,
          "基 slot21 0x6f297690 真尾＝0x6f297769（末指令 ret 4@0x6f297766·code 217B）＋对齐垫 3B `8d 49 00`＋"
          "内嵌键码跳表 7 项 [0x6f29776c,0x6f297788)＋CC 8B→next 0x6f297790＝**R405/R408『真尾 ≤0x6f29782f 不定谳』就此定谳**；"
          "跳表键→臂（首 call）" + json.dumps({hex(k): v for k, v in key_map.items()}) + "；表外支＝键 0x205→je 0x6f2976eb→0x6f29bc00／"
          "键 0x20→je 0x6f297751→0x6f29bc80／键 0x201→落穿 vt[+0x148] 查询@0x6f2976cc（值≥0 时 FUN_6f28dd60(this,值,1,this)"
          "@0x6f2976dc）→返 1／其余→ja 缺省臂 0x6f297762 返 0；"
          "头＝可见门 FUN_6f0be360(this,1)@0x6f297698（域A 谓词·E-0169）假→返 0；R405 六臂站全 <0x6f297769 维持")
    listing("slot21 基类 0x6f297690", s21)
    owners21 = vtable_owners(SLOT21)
    base_ok = (owners21 == sorted([(v, nm, 0x54) for v, nm in LIST_FAMILY_12])
               and sorted(raw_e8_sites(SLOT21)) == [0x6F29761D, 0x6F297805, 0x6F297896]
               and all(rd(v + 0x54) == fn for v, _nm, fn in OVERRIDES_4))
    check("q5_slot21_install_and_callers", base_ok,
          "基类安装 12 表 +0x54（" + "／".join(nm for _v, nm in LIST_FAMILY_12) + "）；覆写四表（+0x54 槽值）＝" +
          "／".join(f"{nm}=0x{fn:x}" for _v, nm, fn in OVERRIDES_4) + "（16 类 slot21 面闭合：12 沿承＋4 覆写）；"
          "基类 E8 caller 恰 3 站＝三覆写体尾委托（0x6f29761d／0x6f297805／0x6f297896）")
    o790 = ops_of(s790)
    base790, _ja790, map790 = table_first_call(s790)
    ok790 = (s790["T"] == 0x6F297810 and s790["code_end"] == 0x6F297810 and s790["pad"] == b"" and s790["n"] == 6
             and s790["vals"] == [0x6F2977AE, 0x6F2977C4, 0x6F297802, 0x6F2977C4, 0x6F297802, 0x6F2977F3]
             and s790["after"] == 0x6F297828 and s790["cc_after"] == 8 and s790["nxt"] == 0x6F297830
             and calls_of(s790) == [(0x6F2977AE, "0x6f291e10"), (0x6F2977C4, "0x6f292190"),
                                    (0x6F2977E3, "0x6f2920f0"), (0x6F2977F3, "0x6f291e10"),
                                    (0x6F297805, "0x6f297690")]
             and vtable_owners(0x6F297790) == [(0x6F9785FC, "CMapList", 0x54)]
             and has(o790, 0x6F29779D, "add", "eax, 0xfffffdff")
             and has(o790, 0x6F2977A7, "jmp", "dword ptr [eax*4 + 0x6f297810]")
             and base790 == 0x201
             and map790 == {0x201: "0x6f291e10", 0x202: "0x6f292190", 0x203: "@",
                            0x204: "0x6f292190", 0x205: "@", 0x206: "0x6f291e10"})
    check("q5_override_cmaplist", ok790,
          "fn 0x6f297790＝**CMapList slot21 覆写**（唯一 .rdata 安装 0x6f978650·零 E8 caller）code 128B [0x6f297790,0x6f297810)"
          "＋跳表 6 项 [0x6f297810,0x6f297828)（键基 0x201）＋CC 8B→next 0x6f297830；跳表键→臂（首 call·@＝ja 缺省臂 0x6f297802 尾委托）"
          + json.dumps({hex(k): v for k, v in map790.items()}) + "；0x201 臂内再分 [项+0x48]==5→项+0x150 处字节非零时 call 0x6f2920f0(this,项+0x150)／"
          "==4→call 0x6f292190；"
          "call 站谱＝" + fmt_calls(calls_of(s790)) + "＝R405/R408 越界吞并的第一体（体级语义按需不深取）")
    listing("CMapList slot21 覆写 0x6f297790", s790)
    o830 = ops_of(s830)
    ok830 = (s830["T"] is None and s830["code_end"] == 0x6F2978A1 and s830["cc_after"] == 15
             and s830["nxt"] == 0x6F2978B0
             and calls_of(s830) == [(0x6F297843, "0x6f291d50"), (0x6F297884, "0x6f29f710"),
                                    (0x6F297896, "0x6f297690")]
             and vtable_owners(0x6F297830) == [(0x6F978A3C, "CMapPreferenceBox", 0x54)]
             and has(o830, 0x6F29783A, "cmp", "dword ptr [edi + 0x10], 0x201")
             and has(o830, 0x6F29784E, "cmp", "dword ptr [edx + 0x22c], 0")
             and has(o830, 0x6F297876, "mov", "dword ptr [edx + 0x228], ecx")
             and has(o830, 0x6F297884, "call", "0x6f29f710")
             and has(o830, 0x6F297889, "mov", "dword ptr [esi + 0x210], 1")
             and has(o830, 0x6F297896, "call", "0x6f297690"))
    check("q5_override_cmapreferencebox", ok830,
          "fn 0x6f297830＝**CMapPreferenceBox slot21 覆写**（唯一 .rdata 安装 0x6f978a90·零 E8 caller）code 113B "
          "[0x6f297830,0x6f2978a1)＋CC 15B→next 0x6f2978b0；键 0x201→选中档 getter FUN_6f291d50@843（E-0152 消费者全集 8 站之一）→"
          "门＝[档+0x22c]==0 ∧（[this+0x23c]≠[this+0x240] ∨ [档+0x228]==0）→[档+0x228]←([档+0x228]==0) 翻转写@876→"
          "FUN_6f29f710(this, 新值==0)@884→[+0x210]=1 行重绑脏旗@889（R408 已钉）→尾委托基 slot21@896；call 站谱＝" +
          fmt_calls(calls_of(s830)) + "＝R405 旧 extent 终点恰为本体真尾")
    listing("CMapPreferenceBox slot21 覆写 0x6f297830", s830)
    s5d0 = shape(0x6F2975D0)
    o5d0 = ops_of(s5d0)
    ok5d0 = (s5d0["T"] is None and s5d0["code_end"] == 0x6F297628 and s5d0["cc_after"] == 8
             and s5d0["nxt"] == 0x6F297630 and s5d0["cc_before"] == 11
             and calls_of(s5d0) == [(0x6F2975E3, "0x6f291d50"), (0x6F29760B, "0x6f28cd40"),
                                    (0x6F29761D, "0x6f297690")]
             and vtable_owners(0x6F2975D0) == [(0x6F977D44, "CCheckListBox", 0x54)]
             and has(o5d0, 0x6F297605, "mov", "dword ptr [ecx + 0x48], eax")
             and has(o5d0, 0x6F297610, "mov", "dword ptr [esi + 0x210], 1"))
    check("q5_override_cchecklistbox", ok5d0,
          "fn 0x6f2975d0＝**CCheckListBox slot21 覆写**（唯一 .rdata 安装 0x6f977d98·E-0273 CCheckListBox 选项点击语义在库）"
          "code 88B [0x6f2975d0,0x6f297628)＋CC 8B；键 0x201→选中档 getter→[档+0x48] 翻转→FUN_6f28cd40(新值)→[+0x210]=1"
          "@0x6f297610→尾委托基 slot21@0x6f29761d＝基类第三 E8 caller 归位")
    listing("CCheckListBox slot21 覆写 0x6f2975d0", s5d0)
    s43 = shape(0x6F297B80)
    o43 = ops_of(s43)
    fam16 = sorted(LIST_FAMILY_12 + [(v, nm) for v, nm, _f in OVERRIDES_4])
    owners43 = vtable_owners(0x6F297B80)
    ok43 = (s43["T"] is None and s43["code_end"] == 0x6F297BCD and s43["cc_before"] == 11 and s43["cc_after"] == 3
            and s43["nxt"] == 0x6F297BD0 and calls_of(s43) == [(0x6F297B88, "0x6f0be360"),
                                                               (0x6F297BA0, "0x6f0beed0"),
                                                               (0x6F297BB4, "0x6f29b880")]
            and owners43 == sorted([(v, nm, 0xAC) for v, nm in fam16])
            and raw_e8_sites(0x6F297B80) == []
            and has(o43, 0x6F297B84, "push", "1") and has(o43, 0x6F297B95, "ret", "8")
            and has(o43, 0x6F297B98, "push", "dword ptr [ebp + 0xc]")
            and has(o43, 0x6F297B9D, "push", "dword ptr [ebp + 8]")
            and has(o43, 0x6F297B9B, "mov", "ecx, esi")
            and has(o43, 0x6F297BA9, "cmp", "dword ptr [esi + 0x1f4], 0")
            and has(o43, 0x6F297BB9, "mov", "dword ptr [esi + 0x210], 1"))
    check("q5_slot43_base", ok43,
          "fn 0x6f297b80＝**列表框族 slot43（+0xac）基类体＝焦点试接覆写**（E-0244／E-0325 槽43 试接语义 join）："
          "可见门 FUN_6f0be360(this,1)@b88→假返 0；基试接 FUN_6f0beed0(this,[ebp+8],[ebp+0xc])@ba0（原参透传·"
          "e0325『基试接 0x6f0beed0 前置』同形先例）→不过返 0；过门→[this+0x1f4]==0 则置旗族 0x6f29b880@bb4→"
          "[this+0x210]=1@bb9→返 1；ret 8；code 77B [0x6f297b80,0x6f297bcd)·CC 前 11B／后 3B（**R408『packed 无 CC 前缀』"
          "勘正**：其前置 CC run 即 thunk 0x6f297b70 之后的 [0x6f297b75,b80)）；16 表安装同值零覆写＝" +
          "／".join(nm for _v, nm in fam16) + "；零 E8 caller")
    listing("slot43 基类 0x6f297b80", s43)
    fam_note = (sorted(set(v for v, _n in LIST_FAMILY_12) | set(v for v, _n, _f in OVERRIDES_4))
                == sorted(v for v, _n, _o in owners43))
    check("q5_family_closure", fam_note,
          "列表框族 16 类闭合＝slot43 全 16 表同值（基类体）＋slot21 为 12 表沿承＋4 表覆写（CTeamColorMenu／CCheckListBox／"
          "CMapList／CMapPreferenceBox）＝两槽覆写集互斥")
    emit("")

    emit("## Q6 照录（本窗不取）")
    emit("    R408 沿留③ 0x6f0ab3b0 72 站逐站语境／④ 0x6f56b6f0／0x6f573b10 业务名／⑤ World 带宿主体级转录（对局线域按需）"
         "＝照录不启动。")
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
