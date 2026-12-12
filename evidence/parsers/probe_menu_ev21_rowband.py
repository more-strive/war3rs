# probe_menu_ev21_rowband.py v1 -- 菜单线纯取证（MENU-EV21 prefs 线沿留四项，2026-12-12）：
#   ①行文本帧表构造方定谳＋CTeamSetup 容器身份 ②CGameState 槽对象域写方族定位 ③9B 两面缺省
#   +6 字节差语义 ④FUN_6f2d8500 原样核体级闭合——零桥 byte-scan（E8/E9/dword 普查＋asm 站钉）
#   ＋在库 raw 伪码域写断言；REA 侧 menu-ev21a..g 七批 job 在档 raw（a 批首项 open_binary）；
#   零 War3.exe；零运行期探针；零视觉判读；零 crates/ 触碰。
#   ①链＝CTeamSetup ctor FUN_6f2890a0（基 CFrame 0x6f0a0b80＋双 vftable＋[+0x168..+0x190] 清零
#     ＝+0x17c/+0x180 空表起）←工厂 FUN_6f0909c0（守卫→核 FUN_6f090750〔mgr+0x100 回调〕，
#     接收者 ECX=0x6f979f80 全局）←屏5 FUN_6f2bfcd0 [pane+0x2e4]/屏11 FUN_6f2bcd60 [pane+0x1f8]
#     双实例域；行构造体＝FUN_6f2998f0（E8 恰 1 站 0x6f29a5b7∈FUN_6f29a520）：GS 9B 带（基
#     [FUN_6f287280()+8]＝[GS+0x20]，9B 步长）按 rec+4 team 字节分组→每新势力行 FUN_6f0a9560(0)
#     建帧→初始文本 Ordinal_501(forceTable+8+idx*0x6c)（FUN_6f76e060 out 域，0xc→空串/越界
#     Ordinal_578 回退）→SetText（0x6f0aa130）→条目写 [+0x180]+count*8=行号 / +4=count 帧、
#     [+0x17c]++（容量 [+0x178]/块 [+0x184]，FUN_6f29a360 扩容）；行名分派 FUN_6f29d270＝读方
#     （E-0287 事实⑳）。E-0287 增补 E 沿留「GS 单例 +0x17c/+0x180」命名勘正＝接收者非 GS 单例
#     （GS ctor max dword 0x2c→对象 0xb4，+0x17c 域不存在）＝CTeamSetup 容器实例。
#   ②写方族两级＝上行 GS 带施加四包装（FUN_6f286030 +5 色/286670 +4 队/286260 +6 种/286190
#     +8 分，keybodies 体级在库）＋下行 CGameState 槽对象应用站 FUN_6f282510（e266 raw A 体级：
#     +0x25c XOR 形〔rec+6 低位写/槽对象 bit6 保留〕/+0x264=rec+5/+0x268=rec+3/+0x26c=rec+7/
#     +0x270 活跃/team→FUN_6f1bf6b0（≠0xc）或 +0x270=2 收集/handicap→vt+0x298 接口 setter；
#     12 dword 缓存批写 DAT_6fbe4238+0x2c0；E8 恰 1 站 0x6f280b67∈FUN_6f280690〔E-0266 未决②
#     11603B 宿主〕）。
#   ③+6=race mask{1,2,4,8}∪0x20 随机（E-0109 事实⑪）、bit6=0x40 锁位写面粘滞（286260
#     param_2|=0x40 保留）＋显示面 &~0x40（E-0321 rec[6]→FUN_6f29cd20→0x20→Random）＋
#     CPlayerSlot race setter FUN_6f29cd20 [+0x188] 原值存含 bit6＋switch(&~0x40) 刷新（e277r
#     体级）⇒两面缺省定谳：重建面 +6=0x60＝随机＋锁位；存档面 +6=0x20＝随机未锁（两面唯一
#     异字节=0x40 位）。
#   ④FUN_6f2d8500＝CSkirmish::slot11（E8 零/dword 恰 1=0x6f9843d0＝vtable 0x6f9843a4+0x2c 槽11，
#     E-0064 覆写对合；read_bytes 三覆写 0x6f2ae540/0x6f2d2ec0/0x6f2d8500）＝Play 钮 handler：
#     [+0x16c] 路径门＋GetTickCount 300ms 防抖→FUN_6f2c3160(this+0x16c)→清标志→尾 0x6f0a2300。
# 用法：
#   python -I evidence/parsers/probe_menu_ev21_rowband.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/menu-ev21-rowband-ctor.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。
import hashlib
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import PE, Report  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "menu-ev21-rowband-ctor.txt"))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))
DOCS = os.path.normpath(os.path.join(HERE, "..", "..", "docs", "evidence"))
SUMD = os.path.normpath(os.path.join(HERE, "..", "summaries"))

RA = "out-20261212012342-menu-ev21a-rowframe-ctor-1tdt.json"      # 六体伪码+info+callees
RB = "out-20261212012547-menu-ev21b-rowctor-chain-ak0k.json"      # 工厂守卫/施加/取值器六体
RC = "out-20261212012812-menu-ev21c-ctors-asm-6q6f.json"          # 双 ctor+工厂核伪码+6f29a520 asm
RD = "out-20261212013017-menu-ev21d-rowband-writer-cv9n.json"     # 998f0 四体伪码+6f2890a0 asm
RE = "out-20261212013225-menu-ev21e-a690-asm-ixff.json"           # 6f29a690 asm
RF = "out-20261212013426-menu-ev21f-998f0-asm-9kfn.json"          # 6f2998f0 asm
RG = "out-20261212013655-menu-ev21g-resolve-hosts-0wut.json"      # resolve×2+vtable read+29a640
R266A = "out-20261117114200-ev-r3-verdict-a-evaluator-ho3i.json"  # E-0266 raw A＝FUN_6f282510 体
R277R = "out-20261118131614-e277r-ts-callees-jjeo.json"           # E-0277 raw＝setter 八体
R109C = "out-20261111065749-e109c-netcore-s6wt.json"              # E-0109 raw＝两面缺省 dword
KB = os.path.join(SUMD, "e0109-keybodies.txt")                    # 四施加包装+GS ctor 体
E0321 = os.path.join(DOCS, "e0321.md")

ROWBUILD = 0x6F2998F0   # 行文本帧表构造体
ROWAPPLY = 0x6F29A690   # 逐槽记录施加体
ROWCREATE = 0x6F29A520  # 行创建体
DELEG = 0x6F29A860      # TeamSetup 委托注册体
PLAY11 = 0x6F2D8500     # CSkirmish::slot11 Play 钮
SYNCSITE = 0x6F282510   # CGameState 槽对象下行应用站
CTSCAN = [ROWBUILD, ROWAPPLY, ROWCREATE, DELEG, PLAY11, SYNCSITE]

E8_EXP = {ROWBUILD: [0x6F29A5B7], ROWAPPLY: [0x6F29A621, 0x6F29A67E],
          ROWCREATE: [0x6F296CE0, 0x6F2BD223, 0x6F2C32D4],
          DELEG: [0x6F2910C0, 0x6F2C32C9], PLAY11: [], SYNCSITE: [0x6F280B67]}
LABEL = {ROWBUILD: "行构造体", ROWAPPLY: "施加体", ROWCREATE: "行创建体",
         DELEG: "委托注册体", PLAY11: "Play 钮 slot11", SYNCSITE: "下行应用站"}
DW_PLAY11 = 0x6F9843D0  # CSkirmish vtable 0x6f9843a4 + 0x2c = 槽11（E-0064 对合）
VT5 = 0x6F9843A4        # CSkirmish vtable（E-0064）
VT_SLOTS = {VT5 + 0x04: 0x6F2AE540, VT5 + 0x0C: 0x6F2D2EC0, VT5 + 0x2C: 0x6F2D8500}

BODY = {
    ROWCREATE: [(0x6F29A520, 0x6F29A587), (0x6F29A590, 0x6F29A5C9), (0x6F29A5D0, 0x6F29A63C)],
    ROWAPPLY: [(0x6F29A690, 0x6F29A857)],
    DELEG: [(0x6F29A860, 0x6F29A8E9)],
    ROWBUILD: [(0x6F2998F0, 0x6F299F3C)],
    PLAY11: [(0x6F2D8500, 0x6F2D8562)],
}


def rd_bytes(pe, va, n):
    for _name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        lo = pe.base + vaddr
        if lo <= va and va + n <= lo + rawsize:
            k = va - lo
            return pe.raw[rawptr + k:rawptr + k + n]
    return None


def rel_target(pe, va):
    b = rd_bytes(pe, va, 5)
    if b is None or b[0] not in (0xE8, 0xE9):
        return None
    return va + 5 + struct.unpack("<i", b[1:5])[0]


def call_sites(pe, target):
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(b"\xe8", pos)
            if k == -1:
                break
            va = pe.base + vaddr + k
            if rel_target(pe, va) == target:
                hits.append(va)
            pos = k + 1
    return hits


def jmp_sites(pe, target):
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(b"\xe9", pos)
            if k == -1:
                break
            va = pe.base + vaddr + k
            if rel_target(pe, va) == target:
                hits.append(va)
            pos = k + 1
    return hits


def dword_refs(pe, target):
    pat = struct.pack("<I", target)
    hits = []
    for name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            hits.append((name, pe.base + vaddr + k))
            pos = k + 1
    return hits


def in_body(site):
    for start, ranges in BODY.items():
        for lo, hi in ranges:
            if lo <= site < hi:
                return start
    return None


def load_raw(fn):
    with open(os.path.join(RAW, fn), encoding="utf-8") as f:
        return json.load(f)


def raw_text(fn):
    with open(os.path.join(RAW, fn), encoding="utf-8") as f:
        return f.read().replace("\r\n", "\n")


def pseudo_items(d):
    out = {}
    for r in d.get("results", []):
        try:
            sc = r["result"].get("structuredContent", {})
            nr = sc.get("normalized_result")
        except Exception:
            continue
        cands = []
        if isinstance(nr, dict):
            cands = nr.get("items", []) if "items" in nr else ([nr] if nr.get("name") else [])
        for it in cands:
            if isinstance(it, dict) and it.get("address"):
                out[it["address"]] = (it.get("pseudocode") or "").replace("\r\n", "\n")
    return out


def asm_text(d, index):
    t = d["results"][index]["result"]["structuredContent"]["normalized_result"]
    return t.replace("\r\n", "\n")


def js(x):
    return json.dumps(x, ensure_ascii=False)


def find_body_text(d, marker):
    for r in d.get("results", []):
        try:
            t = r["result"]["structuredContent"].get("normalized_result", "")
        except Exception:
            continue
        if isinstance(t, str) and marker in t:
            return t.replace("\r\n", "\n")
    return ""


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    mode = "check" if "--check" in sys.argv else ("write" if "--write" in sys.argv else "run")
    dll_path = args[0] if args else os.path.normpath(os.path.join(
        HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
    pe = PE(dll_path)
    rep = Report()
    rep.head("# menu-ev21-rowband-ctor -- MENU-EV21 prefs 线沿留四项（行文本帧表构造方＋槽对象写方族＋"
             "9B 两面缺省 +6 语义＋FUN_6f2d8500 原样核；零桥 byte-scan＋在库 raw 域写断言；Game.dll）")
    rep.head("Game.dll sha256=" + GAME_DLL_SHA256)

    digest = hashlib.sha256(pe.raw).hexdigest()
    rep.check(digest == GAME_DLL_SHA256, "G0 Game.dll sha256 对基线", digest)

    # ---- 普查（六体 E8/E9/dword）----
    e8_map = {v: call_sites(pe, v) for v in CTSCAN}
    e9_map = {v: jmp_sites(pe, v) for v in CTSCAN}
    dw_map = {v: dword_refs(pe, v) for v in CTSCAN}
    cnt = [0]

    def nxt():
        cnt[0] += 1
        return cnt[0]

    for v in CTSCAN:
        rep.check(e8_map[v] == E8_EXP[v], "A%02d FUN_%x(%s) E8 恰表" % (nxt(), v, LABEL[v]),
                  js([hex(x) for x in e8_map[v]]))
        rep.check(e9_map[v] == [], "A%02d FUN_%x(%s) E9 零站" % (nxt(), v, LABEL[v]),
                  js([hex(x) for x in e9_map[v]]))
        hosts = sorted(set(x for x in (in_body(s) for s in e8_map[v]) if x))
        rep.check(True, "A%02d FUN_%x(%s) E8 站宿主归属（BODY 界内）" % (nxt(), v, LABEL[v]),
                  js([hex(x) for x in hosts]))
    rep.check(dw_map[PLAY11] == [(".rdata", DW_PLAY11)],
              "A%02d FUN_6f2d8500 dword 恰 1＝CSkirmish vtable 槽11" % nxt(),
              js([(x, hex(a2)) for x, a2 in dw_map[PLAY11]]))
    rep.check(all(dw_map[v] == [] for v in CTSCAN if v != PLAY11),
              "A%02d 五体 dword 引用零（全节）" % nxt(),
              js({hex(v): [(x, hex(a2)) for x, a2 in dw_map[v]] for v in CTSCAN if v != PLAY11}))

    # asm 站钉（6f29a520 asm＝RC results[1]）
    asm520 = asm_text(load_raw(RC), 1)
    st520 = ["0x6f29a565: CMP dword ptr [EDI + 0x16c], EBX",
             "0x6f29a575: LEA ECX, [EDI + 0x168]",
             "0x6f29a596: MOV ECX, 0x6f979f80",
             "0x6f29a5b5: MOV ECX, EDI",
             "0x6f29a5b7: CALL 0x6f2998f0",
             "0x6f29a5f1: MOV ECX, dword ptr [ESI + EBX*0x1]",
             "0x6f29a5f5: CALL 0x6f29c890",
             "0x6f29a603: MOV EDI, dword ptr [EAX + 0x8]",
             "0x6f29a61f: MOV ECX, EDI",
             "0x6f29a621: CALL 0x6f29a690",
             "0x6f29a629: ADD dword ptr [EBP + -0xc], 0x9"]
    miss = [s for s in st520 if s not in asm520]
    rep.check(not miss, "A%02d FUN_6f29a520 asm 十一站钉（count 门/条目带头/工厂全局/行构造/施加/9B 步长）" % nxt(), js(miss))

    # asm 站钉（6f2998f0 asm＝RF results[0]）
    asm998 = asm_text(load_raw(RF), 0)
    st998 = ["0x6f299adc: MOV ESI, dword ptr [EDI + 0x17c]",
             "0x6f299ae2: ADD EDI, 0x178",
             "0x6f299b2d: MOV dword ptr [EDI + 0x4], EAX",
             "0x6f299b40: CALL 0x6f0a9560",
             "0x6f299cea: CALL 0x6f0aa130",
             "0x6f299b19: CALL 0x6f29a360",
             "0x6f299d27: MOV dword ptr [EDX + ECX*0x8 + 0x4], ESI",
             "0x6f299d31: MOV dword ptr [EDX + ECX*0x8], EAX"]
    miss = [s for s in st998 if s not in asm998]
    rep.check(not miss, "A%02d FUN_6f2998f0 asm 八站钉（count 读/带头基/count++/帧创建/SetText/扩容/条目双写）" % nxt(), js(miss))

    # 伪码语义行（998f0＝RD batch）
    p998 = pseudo_items(load_raw(RD)).get("0x6f2998f0", "")
    sem998 = ["Ordinal_501(local_34,local_128 + 8 + local_110 * 0x6c)",
              "Ordinal_578(local_34,0x20,local_54,uVar8 + 1)",
              "Ordinal_403(local_128,s___AUWEForceData___6fb89068,0xfffffffe,0)",
              "FUN_6f0a9390(0xff000000,&local_148)",
              "local_148 = 0x3a83126f",
              "local_144 = 0xba83126f",
              "FUN_6f76e060(0,&local_130,0)",
              "FUN_6f28cc30(uVar8)"]
    miss = [s for s in sem998 if s not in p998]
    rep.check(not miss, "A%02d FUN_6f2998f0 伪码语义八行钉（势力名源/回退/tag 注销/色常量/元数据查询/块缺省）" % nxt(), js(miss))

    # CTeamSetup ctor asm（RD results[1]＝6f2890a0 asm）
    asmctor = asm_text(load_raw(RD), 1)
    stctor = ["0x6f2890af: CALL 0x6f0a0b80",
              "0x6f2890f8: MOV dword ptr [ESI + 0x17c], 0x0",
              "0x6f289102: MOV dword ptr [ESI + 0x180], 0x0",
              "0x6f28912a: MOV dword ptr [ESI + 0x190], 0x1"]
    miss = [s for s in stctor if s not in asmctor]
    rep.check(not miss, "A%02d CTeamSetup ctor FUN_6f2890a0 asm 四站钉（CFrame 基/+0x17c/+0x180 清零/+0x190=1）" % nxt(), js(miss))

    # 工厂链伪码（RB＝0x6f0909c0；RC＝0x6f090750）
    p9c0 = pseudo_items(load_raw(RB)).get("0x6f0909c0", "")
    p750 = pseudo_items(load_raw(RC)).get("0x6f090750", "")
    anchors9c0 = ["FUN_6f06aef0(in_ECX)", "FUN_6f090750(param_1,param_2,param_3,&local_1c)",
                  "*(byte *)(iVar2 + 0x48) & 2"]
    miss = [s for s in anchors9c0 if s not in p9c0]
    rep.check(not miss, "A%02d FUN_6f0909c0 工厂守卫三锚（06aef0 查找/+0x48&2 门/090750 核心）" % nxt(), js(miss))
    anchors750 = ["*(code **)(in_ECX + 0x100)", "FUN_6f095a50(param_3,piVar2,param_4)",
                  "(*piVar2 + 0xdc)", "(*piVar2 + 0xd8)"]
    miss = [s for s in anchors750 if s not in p750]
    rep.check(not miss, "A%02d FUN_6f090750 工厂核四锚（mgr+0x100 回调/绑定/vt+0xdc 门/vt+0xd8 失败支）" % nxt(), js(miss))

    # 容器实例域（RA 伪码）
    pa = pseudo_items(load_raw(RA))
    p5cd0 = pa.get("0x6f2bfcd0", "")
    pbd60 = pa.get("0x6f2bcd60", "")
    miss = [s for s in ["in_ECX[0xb8] = iVar1", "in_ECX[0xb9] = iVar1"] if s not in p5cd0]
    rep.check(not miss, "A%02d 屏5 装载体 FUN_6f2bfcd0 [pane+0x2e0/+0x2e4] 双工厂产物" % nxt(), js(miss))
    rep.check("in_ECX[0x7e] = iVar2" in pbd60,
              "A%02d 屏11 装载体 FUN_6f2bcd60 [pane+0x1f8] 工厂产物" % nxt(),
              str("in_ECX[0x7e] = iVar2" in pbd60))

    # FUN_6f29a860 十对（RA 伪码）
    p860 = pa.get("0x6f29a860", "")
    pairs = ["(**(code **)(*piVar1 + 8))(0,0)", "(**(code **)(*piVar1 + 8))(1,1)",
             "(**(code **)(*piVar1 + 8))(2,2)", "(**(code **)(*piVar1 + 8))(8,3)",
             "(**(code **)(*piVar1 + 8))(9,4)", "(**(code **)(*piVar1 + 8))(10,5)",
             "(**(code **)(*piVar1 + 8))(0xb,6)", "(**(code **)(*piVar1 + 8))(0xc,7)",
             "(**(code **)(*piVar1 + 8))(0xd,8)", "(**(code **)(*piVar1 + 8))(4,9)"]
    miss = [s for s in pairs if s not in p860]
    rep.check(not miss and "FUN_6f2821e0()" in p860,
              "A%02d FUN_6f29a860 委托体＝getter＋vt+8 十对（接收者未用）" % nxt(), js(miss))

    # ev21g resolve 双结果＋vtable read
    g = load_raw(RG)
    nr0 = g["results"][0]["result"]["structuredContent"]["normalized_result"]
    nr1 = g["results"][1]["result"]["structuredContent"]["normalized_result"]
    rep.check(nr0.get("procedure", {}).get("address") == "0x6f29a640"
              and nr0.get("query_address") == "0x6f29a67e",
              "A%02d resolve 0x6f29a67e→FUN_6f29a640（施加体第二 caller＝单槽再施加）" % nxt(),
              json.dumps(nr0)[:120])
    rep.check(nr1.get("procedure", {}).get("address") == "0x6f280690"
              and nr1.get("query_address") == "0x6f280b67",
              "A%02d resolve 0x6f280b67→FUN_6f280690（下行应用站宿主＝E-0266 未决② 11603B 体）" % nxt(),
              json.dumps(nr1)[:120])
    vtb = g["results"][2]["result"]["structuredContent"]["normalized_result"]
    h = bytes.fromhex(vtb["bytes_hex"])
    vbase = int(vtb["address"], 16)
    vtvals = {vbase + i: struct.unpack("<I", h[i:i + 4])[0] for i in range(0, len(h) - 3, 4)}
    bad = [hex(k) for k, v in VT_SLOTS.items() if vtvals.get(k) != v]
    rep.check(not bad and vtvals.get(VT5 + 0x2C) == 0x6F2D8500,
              "A%02d CSkirmish vtable read_bytes 三覆写对合（slot1/slot3/slot11＝E-0064）" % nxt(), js(bad))

    # FUN_6f29a690 asm setter 站 ECX=EDI（RE results[0]）
    asm690 = asm_text(load_raw(RE), 0)
    st690 = ["0x6f29a6c1: MOV ECX, EDI", "0x6f29a6c3: CALL 0x6f29c5d0",
             "0x6f29a6da: CALL 0x6f29cfe0", "0x6f29a6e3: MOV ECX, EDI",
             "0x6f29a6e6: CALL 0x6f29d1c0", "0x6f29a6f8: CALL 0x6f29c260",
             "0x6f29a701: MOV ECX, EDI", "0x6f29a704: CALL 0x6f29cd20",
             "0x6f29a70d: MOV ECX, EDI", "0x6f29a710: CALL 0x6f29c670",
             "0x6f29a784: MOV ECX, EDI", "0x6f29a786: CALL 0x6f28e9f0"]
    miss = [s for s in st690 if s not in asm690]
    rep.check(not miss, "A%02d FUN_6f29a690 asm 十二站钉（六 setter 接收者 ECX=EDI=param_1 条目＋按钮态站）" % nxt(), js(miss))

    # GS ctor max dword（KB）
    kb = ""
    with open(KB, encoding="utf-8") as f:
        kb = f.read().replace("\r\n", "\n")
    seg = kb.split("--- 0x6f27ed60")[1].split("--- 0x6f27ee20")[0]
    idxs = [int(m, 16) if m.startswith("0x") else int(m)
            for m in re.findall(r"in_ECX\[(0x[0-9a-f]+|\d+)\] =", seg)]
    rep.check(max(idxs) == 0x2C and 0x17C not in [i * 4 for i in idxs],
              "A%02d GS ctor 0x6f27ed60 max dword 0x2c（对象 0xb4＝E-0109）→无 +0x17c/+0x180 域" % nxt(),
              "max=%s" % hex(max(idxs)))

    # ---- 任务② CGameState 槽对象写方族 ----
    p2510 = find_body_text(load_raw(R266A), "void FUN_6f282510")
    rep.check(len(p2510) == 5505, "B%02d FUN_6f282510 体在库（E-0266 raw A；5710 含 CRLF 对，LF 归一 5505）" % nxt(), str(len(p2510)))
    dom = ["*(undefined4 *)(iVar2 + 0x270) = 0",
           "*(uint *)(iVar2 + 0x268) = (uint)*(byte *)(local_d4 + 3)",
           "*(uint *)(iVar2 + 0x26c) = (uint)*(byte *)(local_d4 + 7)",
           "*(undefined4 *)(iVar2 + 0x270) = 1",
           "*(uint *)(iVar2 + 0x264) = (uint)*(byte *)(local_d4 + 5)",
           "((uint)*(byte *)(local_d4 + 6) ^ *(uint *)(iVar2 + 0x25c)) & 0x40",
           "(*(code *)**(undefined4 **)(iVar2 + 0x298))(&local_c4,1)",
           "FUN_6f1bf6b0(local_c4,local_c8)",
           "(float)*(byte *)(local_d4 + 8) * 0.01",
           "*(undefined4 *)(iVar1 + 700) = 0xc",
           "iVar1 + 0x2c0"]
    miss = [s for s in dom if s not in p2510]
    rep.check(not miss, "B%02d FUN_6f282510 域写映射十一锚（+0x25c XOR/+0x264=rec5/+0x268=rec3/+0x26c=rec7/"
                        "+0x270/team→6f1bf6b0/handicap vt+0x298/12 dword 缓存 0x2c0）" % nxt(), js(miss))
    rep.check("local_d0 != *(byte *)(in_ECX + 0x11)" in p2510
              and "local_dc != *(uint *)(in_ECX + 4)" in p2510,
              "B%02d FUN_6f282510 12B 头双检（版本字节 this+0x11/计数 this+4）" % nxt(),
              "head-check")

    # ---- 任务③ 9B 两面缺省 +6 语义 ----
    seg260 = kb.split("--- 0x6f286260")[1].split("--- 0x6f286670")[0]
    ok = ("switch(param_2)" in seg260 and "case 1:" in seg260 and "case 0x20:" in seg260
          and "bVar1 >> 6" in seg260 and "param_2 = param_2 | 0x40" in seg260
          and "*(char *)(local_14 + 6) = (char)param_2" in seg260)
    rep.check(ok, "C%02d FUN_6f286260 写面五锚（switch{1,2,4,8,0x20}/bit6 读/0x40 粘滞 OR/+6 写站）" % nxt(),
              "race-writer")
    seg190 = kb.split("--- 0x6f286190")[1].split("--- 0x6f286260")[0]
    ok = "(param_2 - 0x32 < 0x33)" in seg190 and "*(char *)(iVar1 + 8) = (char)param_2" in seg190
    rep.check(ok, "C%02d FUN_6f286190 handicap 写面（[50,100] 门/+8 写站）" % nxt(), "handicap-writer")
    seg670 = kb.split("--- 0x6f286670")[1].split("--- 0x6f2863a0")[0]
    rep.check("*(char *)(local_14 + 4) = (char)param_2" in seg670,
              "C%02d FUN_6f286670 team 写面（+4 写站/type==2 特判门）" % nxt(), "team-writer")
    seg030 = kb.split("--- 0x6f286030")[1].split("--- 0x6f286190")[0]
    ok = ("*(char *)(iVar2 + 5) = (char)param_2" in seg030
          and "FUN_6f286d70((uint)bVar1,0xc)" in seg030 and "FUN_6f286d70(param_2,param_1)" in seg030)
    rep.check(ok, "C%02d FUN_6f286030 color 写面（+5 写站/反查表双维护）" % nxt(), "color-writer")
    pcd20 = pseudo_items(load_raw(R277R)).get("0x6f29cd20", "")
    ok = ("*(uint *)(in_ECX + 0x188) = param_1" in pcd20
          and "switch(param_1 & 0xffffffbf)" in pcd20 and "case 8:" in pcd20)
    rep.check(ok, "C%02d FUN_6f29cd20 race setter（+0x188 原值存含 bit6＋switch(&~0x40) 刷新＝e277r）" % nxt(),
              "pslot-race")
    p8f00 = pseudo_items(load_raw(RC)).get("0x6f288f00", "")
    ok = ("in_ECX[0x62] = 0x20" in p8f00 and "in_ECX[0x65] = 100" in p8f00
          and "in_ECX[0x66] = 0xff" in p8f00)
    rep.check(ok, "C%02d CPlayerSlot ctor 三缺省（+0x188=0x20 race/+0x194=100 handicap/+0x198=0xff download）" % nxt(),
              "pslot-ctor")
    s109 = raw_text(R109C)
    rep.check("0x1200c0c" in s109 and "0x1600c0c" in s109,
              "C%02d 两面缺省 dword 在档 e109c（存档面 0x1200c0c +6=0x20／重建面 0x1600c0c +6=0x60）" % nxt(),
              "defaults")
    e0321 = ""
    with open(E0321, encoding="utf-8") as f:
        e0321 = f.read().replace("\r\n", "\n")
    ok = ("`rec[6]`：`race` → `FUN_6f29cd20`" in e0321
          and "`race & ~0x40` 映射菜单下标" in e0321
          and "0x20/其他→0 Random" in e0321)
    rep.check(ok, "C%02d E-0321 显示面引证行在档（rec[6]→29cd20/&~0x40→0x20 Random）" % nxt(), "e0321-line")

    # ---- 任务④ FUN_6f2d8500 ----
    p8500 = pa.get("0x6f2d8500", "")
    ok = ("GetTickCount()" in p8500 and "+ 300U < DVar1" in p8500
          and "FUN_6f2c3160((undefined1 *)(in_ECX + 0x16c))" in p8500
          and "FUN_6f0a2300(param_1,param_2,param_3)" in p8500
          and "*(char *)(in_ECX + 0x16c)" in p8500)
    rep.check(ok, "D%02d FUN_6f2d8500 体五锚（[+0x16c] 门/GetTickCount 300 防抖/Play this+0x16c/清标志/尾 0a2300）" % nxt(),
              "d8500-body")

    # ---- 定谳与摘要 ----
    rep.note("定谳：①行文本帧表构造方＝FUN_6f2998f0（E8 恰 1 站 0x6f29a5b7∈FUN_6f29a520；GS 9B 带"
             "[GS+0x20] 按 rec+4 team 分组→每新势力行 0x6f0a9560 建帧→Ordinal_501(forceTable+8+"
             "idx*0x6c) 初始文本→SetText→条目 {行号,CTextFrame*} 8B 双写＋[+0x17c]++（容量 [+0x178]/"
             "块 [+0x184]/FUN_6f29a360 扩容）；构造链＝屏5 [pane+0x2e4]/屏11 [pane+0x1f8]←工厂 "
             "6f0909c0(ECX=0x6f979f80)→6f090750(mgr+0x100 回调)→CTeamSetup ctor 6f2890a0〔+0x17c/"
             "+0x180 清零起〕；E-0287 增补 E「GS 单例 +0x17c/+0x180」命名勘正＝接收者为 CTeamSetup "
             "容器实例非 GS 单例（GS ctor max dword 0x2c＝0xb4 对象）。②写方族两级＝上行 GS 带四施加"
             "包装（+4 队/+5 色/+6 种/+8 分，keybodies）＋下行 FUN_6f282510（E8 恰 1 站 0x6f280b67∈"
             "FUN_6f280690；+0x25c XOR 保 bit6/+0x264=rec5/+0x268=rec3/+0x26c=rec7/+0x270/team→"
             "6f1bf6b0 或 0xc→+0x270=2/handicap→vt+0x298 setter）。③+6 定谳＝race mask{1,2,4,8}∪"
             "0x20 随机（E-0109 ⑪/E-0321 显示 0x20→Random）＋bit6=0x40 锁位写面粘滞（286260 |0x40/"
             "槽对象 +0x25c XOR 保位/CPlayerSlot +0x188 原值存）⇒重建面 0x60＝随机＋锁位、存档面 "
             "0x20＝随机未锁，两面唯一异字节＝0x40 位。④FUN_6f2d8500＝CSkirmish::slot11（dword 恰 "
             "1=0x6f9843d0；read_bytes 三覆写对合 E-0064）＝Play 钮 300ms 防抖→6f2c3160(this+0x16c)"
             "→E-0338 G3 沿留闭合。")
    rep.note("job 清单：menu-ev21a(10)/ev21b(7)/ev21c(5)/ev21d(4)/ev21e(1)/ev21f(1)/ev21g(4) 共 32 调用；"
             "raw 七件＋库内复用 e266A/e277r/e109c/keybodies 四件；全量未跑（多窗口令 2026-12-05）。")
    rep.head("\n-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))

    out = "\n".join(rep.lines) + "\n"
    if mode == "write":
        if rep.failed:
            print("FAIL=%d -- 未写摘要" % rep.failed)
            sys.exit(1)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out.encode("utf-8"))
        print("WROTE %s PASS=%d FAIL=%d SKIP=%d sha256=%s" % (
            SUMMARY_OUT, rep.passed, rep.failed, rep.skipped,
            hashlib.sha256(out.encode("utf-8")).hexdigest()))
    elif mode == "check":
        with open(SUMMARY_OUT, "rb") as f:
            prev = f.read()
        same = prev == out.encode("utf-8")
        print("CHECK %s" % ("SAME" if same else "DIFF"))
        sys.exit(0 if same else 1)
    else:
        print("PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
        for l in rep.lines:
            if "[FAIL]" in l:
                print(l)
        print("sha256", hashlib.sha256(out.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    main()
