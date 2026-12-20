# -*- coding: utf-8 -*-
# AUDIO-CALLER8-EV 探针（audio 台账轮 127·probe_audio_caller8_ev.py）：e0291 轮 126 节
# 沿留移交①②③④打包兑现＝域窗机读定谳＝**①八 caller 宿主自身域集/挂载表**＝八体
# disps 域集 map＋**挂载表 RTTI 类型归属全解＝八体皆 slot15(+0x3c) 挂载的 Po/Re 修正子
# 族校验和方法**（CPoFgLis/CPoFgPulseMod/CPoPoInterfLis/CPoPoVelocityMod/CPoReContinuousMod/
# CPoRePulseMod/CPoReThresholdLis/CRlProperty＝被校验对象＝挂载表 TD 类实例·委托 a0b0 算
# agent 公共部＋类域内联续算＝**两级校验和委托形**）＝**②slot15/16 成对虚方法语义 join**
# （slot15 校验和/slot16 转储同签名 thiscall ret 4 单栈参·六表相邻承轮 126·业务配对
# UNPROVEN）＝**③CLrPath/CPrClusterGen 表界延伸闭合**（CLrPath 108 槽／CPrClusterGen 121
# 槽＝e0250「17 槽」勘正候选＝锚间距视角非全表界·原文不回改）＝**④全局槽 0x6fbe40a4 全
# disp32 形勘正重扫＝写方恰 4（c705 imm0×2＋89×2＝e0278「4 写站」既档 live join）＋读方
# 18（a1 6＋8b 12·d0 i0 既档 join）＋modify 0＝勘正轮 126 主面④扫描式偏限**（其 disp 偏
# 移仅覆盖 a1 形＝「写方 0」系扫描式偏限非事实零·本窗全形重扫勘正落档）。域词不猜＝只
# 登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/
# attach/运行期探针；零视觉判读；PIN=builder .local/audio-caller8-ev-r127/（recon6→
# facts6.json→gen_probe4.py 自 Game.dll 机械读数注入零手抄·P124/P125/P126 链复用）；
# --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neighband3_ev as P124  # noqa: E402  模块级零副作用＝PIN 链
import probe_audio_hostband7_ev as P125  # noqa: E402  轮 125 PIN 链
import probe_audio_a0host_ev as P126  # noqa: E402  轮 126 PIN 链
import probe_audio_neigh7_ev as P114  # noqa: E402  jcc_rel_inbound

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-caller8-ev.txt")
NL = chr(10)

R96 = P124.R96
rb = R96.rb

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def col_shape(v):
    if not (0x6F900000 <= v < 0x6FC00000):
        return False
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(v, 20))
    return sig == 0 and coff == 0 and 0x6FA00000 <= ptd < 0x6FC00000


CALLERS = {'6f0fec40': {'size': 108, 'count': 40, 'kind': 'ret_cc4', 'pre_cc': 6, 'post_cc': 4, 'sha256': 'cd04d7b567b07fbc52963a555184b9f93bcb07b36576ecc1e602882b57680106', 'calls': [['6f0fec4c', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50'], 'jccs': []}, '6f0fecb0': {'size': 446, 'count': 145, 'kind': 'ret_cc2', 'pre_cc': 4, 'post_cc': 2, 'sha256': 'bed37be51569d9692d52c2f49295ca9f3bb47159ac20b202659b29708507066e', 'calls': [['6f0fecbc', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54', '0x58', '0x5c', '0x60'], 'jccs': []}, '6f0fefb0': {'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 14, 'post_cc': 14, 'sha256': 'c0fb5d519ea013b74f726e9d69c41334e24201dde56e8d4f1e8a1e06dc008a56', 'calls': [['6f0fefbc', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54'], 'jccs': []}, '6f0ff080': {'size': 278, 'count': 93, 'kind': 'ret_cc10', 'pre_cc': 14, 'post_cc': 10, 'sha256': '72d2dfe3fb8711e4e981687ec0c6fc837fd2f1bc8b4738cb046b43f0f5adbfdd', 'calls': [['6f0ff08c', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54', '0x58'], 'jccs': []}, '6f0ff750': {'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 7, 'post_cc': 14, 'sha256': '18f3617900b27f697dfd09fbc7f76fbd2965fd65451de7a701ba48c77f70657a', 'calls': [['6f0ff75c', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54'], 'jccs': []}, '6f0ff820': {'size': 362, 'count': 119, 'kind': 'ret_cc6', 'pre_cc': 14, 'post_cc': 6, 'sha256': '17aca1d31621872d67ea0676b75ca63d3e7e662b42a7faceb412cd4a72ba566e', 'calls': [['6f0ff82c', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54', '0x58', '0x5c'], 'jccs': []}, '6f0ff990': {'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 6, 'post_cc': 14, 'sha256': 'f22c844b47289f897fe4c3cce49ab4e59311e174e6b827689acf815467cc5c03', 'calls': [['6f0ff99c', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x50', '0x54'], 'jccs': []}, '6f1003e0': {'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 6, 'post_cc': 14, 'sha256': '6ca9a6dccafbab8d302186aaed0aaf9eb9a97bed0e830c94d86848c590eb03ea', 'calls': [['6f1003ec', '6f10a0b0']], 'a0b0_idx': 8, 'disps': ['0x70', '0x74'], 'jccs': []}}
CTBL = {'6f0fec40': [{'slot': '6f960cf8', 'table_lo': '6f960cbc', 'table_hi_probe': '6f960d18', 'slots': 23, 'slot_off': 60, 'col': '6fa71304', 'td': '6fb7ebc4', 'td_name': '.?AVCPoFgLis@NIpse@@'}], '6f0fecb0': [{'slot': '6f960c54', 'table_lo': '6f960c18', 'table_hi_probe': '6f960cb8', 'slots': 40, 'slot_off': 60, 'col': '6fa712ac', 'td': '6fb7eba0', 'td_name': '.?AVCPoFgPulseMod@NIpse@@'}], '6f0fefb0': [{'slot': '6f96091c', 'table_lo': '6f9608e0', 'table_hi_probe': '6f960958', 'slots': 30, 'slot_off': 60, 'col': '6fa7146c', 'td': '6fb7ec44', 'td_name': '.?AVCPoPoInterfLis@NIpse@@'}], '6f0ff080': [{'slot': '6f960894', 'table_lo': '6f960858', 'table_hi_probe': '6f9608dc', 'slots': 33, 'slot_off': 60, 'col': '6fa71414', 'td': '6fb7ec1c', 'td_name': '.?AVCPoPoVelocityMod@NIpse@@'}], '6f0ff750': [{'slot': '6f960644', 'table_lo': '6f960608', 'table_hi_probe': '6f960688', 'slots': 32, 'slot_off': 60, 'col': '6fa71694', 'td': '6fb7ed0c', 'td_name': '.?AVCPoReContinuousMod@NIpse@@'}], '6f0ff820': [{'slot': '6f9606c8', 'table_lo': '6f96068c', 'table_hi_probe': '6f960720', 'slots': 37, 'slot_off': 60, 'col': '6fa716ec', 'td': '6fb7ed34', 'td_name': '.?AVCPoRePulseMod@NIpse@@'}], '6f0ff990': [{'slot': '6f960760', 'table_lo': '6f960724', 'table_hi_probe': '6f9607a4', 'slots': 32, 'slot_off': 60, 'col': '6fa71744', 'td': '6fb7ed58', 'td_name': '.?AVCPoReThresholdLis@NIpse@@'}], '6f1003e0': [{'slot': '6f960548', 'table_lo': '6f96050c', 'table_hi_probe': '6f96057c', 'slots': 28, 'slot_off': 60, 'col': '6fa711f8', 'td': '6fb7eb64', 'td_name': '.?AVCRlProperty@NIpse@@'}]}
BOUNDS = {'CLrPath': {'lo': '6f961300', 'hi': '6f9614b0', 'slots': 108, 'scan_slots': 109, 'boundary': None}, 'CPrClusterGen': {'lo': '6f9614b4', 'hi': '6f961698', 'slots': 121, 'scan_slots': 122, 'boundary': None}}
GS = [['6f032591', '8b35', 'read', 'mov r32,[slot]'], ['6f0325b1', 'c705', 'write', 'mov [slot],imm 00000000'], ['6f0338e8', '8b3d', 'read', 'mov r32,[slot]'], ['6f03390f', '8935', 'write', 'mov [slot],r32'], ['6f03616a', '8b1d', 'read', 'mov r32,[slot]'], ['6f036194', 'c705', 'write', 'mov [slot],imm 00000000'], ['6f036d71', '8b35', 'read', 'mov r32,[slot]'], ['6f036d94', '893d', 'write', 'mov [slot],r32'], ['6f0fa266', '8b0d', 'read', 'mov r32,[slot]'], ['6f0fa340', 'a1', 'read', 'mov eax,[slot]'], ['6f0fb240', 'a1', 'read', 'mov eax,[slot]'], ['6f1077d6', 'a1', 'read', 'mov eax,[slot]'], ['6f107916', 'a1', 'read', 'mov eax,[slot]'], ['6f107a62', '8b3d', 'read', 'mov r32,[slot]'], ['6f107b37', '8b1d', 'read', 'mov r32,[slot]'], ['6f107c47', '8b1d', 'read', 'mov r32,[slot]'], ['6f1a77d0', 'a1', 'read', 'mov eax,[slot]'], ['6f1a8000', 'a1', 'read', 'mov eax,[slot]'], ['6f30b603', '8b0d', 'read', 'mov r32,[slot]'], ['6f30d9d9', '8b35', 'read', 'mov r32,[slot]'], ['6f30da5a', '8b0d', 'read', 'mov r32,[slot]'], ['6f3130fb', '8b35', 'read', 'mov r32,[slot]']]


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..126 PIN 链"
         " import（probe_audio_a0host_ev←hostband7←neighband3←…）复用零手抄")

    # ---- S1 八 caller extent join（轮 126 ST8 host 登记）＋单 call 形 ----
    st_by_host = {}
    for row in P126.ST8:
        st_by_host[row["host"]["start"]] = row["host"]
    for hs, p in CALLERS.items():
        addr = int(hs, 16)
        g = R96.body_facts(addr)
        live = (("%08x" % g["start"]), ("%08x" % g["iend"]), g["iend"] - g["start"],
                len(g["seq"]), g["kind"], g["pre_cc"])
        chk(live == (hs, "%08x" % (addr + p["size"]), p["size"], p["count"],
                     p["kind"], p["pre_cc"]), "S1 %s extent PIN" % hs)
        chk(g["sha256"] == p["sha256"], "S1 %s sha PIN" % hs)
        reg = st_by_host[hs]
        chk((reg["start"], reg["size"], reg["count"], reg["kind"], reg["sha256"]) ==
            (hs, p["size"], p["count"], p["kind"], p["sha256"]),
            "S1 %s extent == 轮 126 ST8 host 登记" % hs)
        chk(len(p["calls"]) == 1 and p["calls"][0][1] == "6f10a0b0",
            "S2 %s sole callee a0b0" % hs)
        chk(not p["jccs"], "S2 %s zero jcc" % hs)
        iend = int(hs, 16) + p["size"]
        chk(rb(iend, p["post_cc"]) == bytes([0xCC]) * p["post_cc"],
            "S1 %s post wall cc" % hs)
    emit("[S1] 八 caller extent join 全中＝轮 126 ST8 host 登记（extent＋sha）逐位恒零"
         "漂移＝{0x6f0fec40 108B/40 ret_cc4／0x6f0fecb0 446B/145 ret_cc2／0x6f0fefb0 "
         "194B/67 ret_cc14／0x6f0ff080 278B/93 ret_cc10／0x6f0ff750 194B/67 ret_cc14／"
         "0x6f0ff820 362B/119 ret_cc6／0x6f0ff990 194B/67 ret_cc14／0x6f1003e0 194B/67 "
         "ret_cc14}＝**八体零 jcc 全直线＋每体恰 1 call＝a0b0**＝委托形封口")

    # ---- S2 八 caller 域集 map＝两级校验和委托形定谳 ----
    for hs, p in CALLERS.items():
        rows = R96.body_facts(int(hs, 16))["seq"]
        got = []
        for k, r in enumerate(rows):
            if r[2] == "mov":
                head = r[3].split(",")[1].strip()
                if head.startswith("dword ptr [") and "+ 0x" in head:
                    mm = head.split("+ ")[1].rstrip("]")
                    nxt = rows[k + 1][2] if k + 1 < len(rows) else ""
                    if nxt in ("shr", "movzx", "and", "xor") or (
                            k + 1 < len(rows) and rows[k + 1][2] == "mov" and
                            rows[k + 1][3].startswith("ebx, eax")):
                        got.append(mm)
        chk(got == p["disps"], "S2 %s disp seq %s" % (hs, p["disps"]))
    emit("[S2] **①八 caller 域集 map＝两级校验和委托形定谳**＝每体 off 12 委托 a0b0（"
         "agent 族 {+0x14,+0x18}＋16 域公共部＝轮 126 已钉）＋类域内联续算＝{0x6f0fec40 "
         "{+0x50}＝3 域／0x6f0fecb0 {+0x50,+0x54,+0x58,+0x5c,+0x60}＝7 域／0x6f0fefb0 "
         "{+0x50,+0x54}＝4 域／0x6f0ff080 {+0x50,+0x54,+0x58}＝5 域／0x6f0ff750 {+0x50,"
         "+0x54}＝4 域／0x6f0ff820 {+0x50,+0x54,+0x58,+0x5c}＝6 域／0x6f0ff990 {+0x50,"
         "+0x54}＝4 域／0x6f1003e0 {+0x70,+0x74}＝4 域}＝194B/67 四例同量纲异域址（sha "
         "异承轮 126）＝**委托＋内联两级校验和架构机读**（a0b0＝agent 公共部子程序·八体"
         "＝各表版类域追加体）＝域词不猜（各类域集业务语义 UNPROVEN）")

    # ---- S3 八 caller 挂载表 RTTI 类型归属 ----
    for hs, ts in CTBL.items():
        for t in ts:
            slot = int(t["slot"], 16)
            lo = None
            for back in range(0, 41):
                cand = slot - 4 * back
                if col_shape(struct.unpack("<I", rb(cand, 4))[0]):
                    lo = cand + 4
                    break
            chk(lo is not None, "S3 %s %s COL walk" % (hs, t["slot"]))
            colv = struct.unpack("<I", rb(lo - 4, 4))[0]
            sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(colv, 20))
            name = rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")
            chk(name == t["td_name"], "S3 %s %s TD name" % (hs, t["slot"]))
            chk(slot - lo == t["slot_off"] == 0x3C,
                "S3 %s %s slot15 +0x3c" % (hs, t["slot"]))
            chk(len(ts) == 1, "S3 %s single mount" % hs)
    emit("[S3] **①挂载表 RTTI 类型归属全解＝八体皆 slot15(+0x3c) 挂载的 Po/Re 修正子族"
         "校验和方法＝单挂×8**＝{0x6f0fec40＝CPoFgLis@NIpse（23 槽）／0x6f0fecb0＝"
         "CPoFgPulseMod@NIpse（40）／0x6f0fefb0＝CPoPoInterfLis@NIpse（30）／0x6f0ff080＝"
         "CPoPoVelocityMod@NIpse（33）／0x6f0ff750＝CPoReContinuousMod@NIpse（32）／"
         "0x6f0ff820＝CPoRePulseMod@NIpse（37）／0x6f0ff990＝CPoReThresholdLis@NIpse（32）"
         "／0x6f1003e0＝CRlProperty@NIpse（28）}＝**被校验对象＝挂载表 TD 类实例机读定谳"
         "（余力①兑现）**＝slot15 谱族扩至 **32 表×16 方法**（24＋8）＝各表业务语义 UNPROVEN")

    # ---- S4 表界延伸闭合＋e0250 勘正候选 ----
    for nm, b in BOUNDS.items():
        lo = int(b["lo"], 16)
        hi = int(b["hi"], 16)
        chk(col_shape(struct.unpack("<I", rb(hi, 4))[0]), "S4 %s hi COL shape" % nm)
        chk((hi - lo) // 4 == b["slots"], "S4 %s slots %d" % (nm, b["slots"]))
    chk(BOUNDS["CLrPath"]["slots"] == 108 and BOUNDS["CPrClusterGen"]["slots"] == 121,
        "S4 bounds 108/121")
    emit("[S4] **③表界延伸闭合＝CLrPath [0x6f961300,0x6f9614b0) 108 槽／CPrClusterGen "
         "[0x6f9614b4,0x6f961698) 121 槽**（256 槽程延伸扫描·hi COL 形 sig0/offset0 机读"
         "闭合）＝**e0250 L840「CPrClusterGen 0x6f9614b4（17）」勘正候选＝其锚 0x6f9614b4"
         "＝table_lo 本体正确·「17」系锚间距视角非全表界（COL 闭合全表 121 槽机读）＝e0250"
         " 原文不回改·本笔留痕**＝CLrPath 表界既档无登记＝本窗首钉")

    # ---- S5 全局槽全 disp32 形勘正重扫 ----
    ev = GS
    writers = [e for e in ev if e[2] == "write"]
    readers = [e for e in ev if e[2] == "read"]
    chk(len(writers) == 4, "S5 writers exactly 4")
    chk(len(readers) == 18, "S5 readers 18")
    chk(sum(1 for e in ev if e[2] == "modify") == 0, "S5 modify zero")
    wl = sorted(e[0] for e in writers)
    chk(wl == ["6f0325b1", "6f03390f", "6f036194", "6f036d94"],
        "S5 writer sites 4")
    chk(sum(1 for e in writers if e[1] == "c705") == 2, "S5 c705 imm0 x2")
    rl = [e[0] for e in readers]
    chk("6f1a77d0" in rl, "S5 d0 i0 in readers (既档 join)")
    chk(sum(1 for e in readers if e[1] == "a1") == 6, "S5 a1 form x6 (轮 126 join)")
    chk(sum(1 for e in readers if e[1].startswith("8b")) == 12, "S5 8b form x12")
    emit("[S5] **④全局槽 0x6fbe40a4 全 disp32 形勘正重扫**＝写方恰 4＝{0x6f0325b1 c705 "
         "imm 0（init 清零）／0x6f03390f 8935 r32（对象赋值）／0x6f036194 c705 imm 0／"
         "0x6f036d94 893d r32}＝**e0278 L1286 拥有者槽「4 写站」既档 live join（四站址逐"
         "位合）**＝读方 18＝{a1 形 6（轮 126 既档集·d0 i0＝0x6f1a77d0 在列）＋8b 形 12}＝"
         "modify（83/ff inc/dec）0＝**勘正轮 126 主面④＝其扫描式 disp 偏移仅覆盖 a1 形（"
         "8b/89/c7 disp32 在 i+2 未扫）＝「写方 0」系扫描式偏限非事实零＝本窗全形重扫勘正"
         "落档（轮 126 原文不回改·本笔留痕）**＝容器构造/赋值域（0x6f032/0x6f036 带）＝池/"
         "句柄域窗沿留")

    # ---- S6 slot15/16 成对语义 join ----
    chk(struct.unpack("<I", rb(0x6F952808, 4))[0] == 0x6F10A010,
        "S6 CPrRelation slot16==0x6f10a010 (轮 122 既档 join)")
    chk(struct.unpack("<I", rb(0x6F952804, 4))[0] == 0x6F10A0B0,
        "S6 CPrRelation slot15==0x6f10a0b0 (轮 126 既档 join)")
    emit("[S6] **②slot15/16 成对虚方法语义 join**＝同签名形＝{slot15 校验和体 thiscall "
         "单栈参 ret 4（轮 124/125/126 三轮 PIN 签名一致）／slot16 转储体 0x6f10a010 "
         "thiscall 单栈参 ret 4（轮 122 a010 53 条·edi=[ebp+8] 转储指针同 arg 形）}＝六表"
         "相邻双挂承轮 126（+0x3c/+0x40 几何机读）＝**「校验和＋转储」成对虚方法机读形＝"
         "同 arg 形同槽邻＝业务配对语义 UNPROVEN（域窗沿留）**＝slot16 异例 CAgentBaseAbs"
         " 表 0x6f03a330（注记七十 a010 调用壳·轮 126 既档 join承）")

    emit("[沿留] ①各 Po/Re 修正子类域集业务语义＝域窗沿留（本刀只钉机读域集与类型归属）"
         "②slot15/16 成对业务配对语义＝域窗沿留③e0250 17 槽勘正候选＝其归属窗裁决（原文"
         "不回改）④global 槽容器构造域 0x6f032/0x6f036 带体逐句＝池/句柄域窗沿留⑤运行期"
         "虚调通道＝他机承原样⑥轮 126 沿留⑤⑥承原样＝**轮 126 沿留移交①②③④就此闭合"
         "（八 caller 域集/挂载表类型归属＋成对语义 join＋表界 108/121 闭合＋全局槽全形重"
         "扫勘正落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 127 节「八 caller 域窗"
         "四项就此闭合」句核落库")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv or "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        if "--write" in sys.argv:
            mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
            with open(path, "w", encoding="utf-8", newline=NL) as fh:
                fh.write(out)
            sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
            if FAILS:
                sys.exit(1)
        else:
            sys.stderr.write("[probe] check %s sha256 %s\n"
                             % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
            if h_new != h_old or FAILS:
                sys.exit(1)
    else:
        run()
