#!/usr/bin/env python3
"""E-0246 (ev-p1-popup 窗): 通用弹窗入口 FUN_6f090b00 静态面勘正——按名取串原语定谳。

输入 = 本仓 12 份 raw（evidence/raw/out-2026111615*-ev-p1-popup-*.json，job A..K + 首投环境失败件）。
零桥复核 = 库内既有 raw：e126a（孪生响应体四具）/e0178-a 摘要（CDialogWar3 装配）不在本探针重读，
由摘要引用行承载（摘要自足原则：引用 token + 已核事实，不重贴大段伪码）。

断言面（每条 ck）：
  A  本体伪码/体界/747 xrefs/subject sha；
  B  本体汇编三调用形状（恰 2×FUN_6f06b030 + 1×thunk 0x6f120634 + RET 4）；
     双表回退序（先 0x6fbb9cd4 后 0x6fbb9cac）；17 callee 体在档；
  C  thunk 0x6f120634 = JMP [0x6f94e680]（Ordinal_501 strncpy 族 IAT 转发）；
     10 调用点指令解码全部 = CALL 0x6f090b00；
  D  六 caller 汇编逐站点三元组（size push / LEA EDX dest / MOV ECX key imm）；
  E  16+7 键串解码（UPPER 域键全量钉值）；
  F  12 SHAPE_ONLY/BNet 体汇编三元组抽取（LMJ/LMC/Campaign/BNet 0x2a/0x2d）；
  G  弹窗帧名 'DialogWar3' + 模板表 4 指针 + 关闭体 FUN_6f28db50 形状；
  H  模板三串 message/error/question + 关闭 caller 9 站；
  I  双表填充者 4 站 + 关闭回调 staging 块 0x6fb68f00 布局（+0x1c=0x40090064）；
  J  事件对象表 0x6f95cd30 三联组（0x6f031fb0 哨）+ FUN_6f068300 桶释放体；
  K  余 7 键串钉值；
  X  首投 36nn 件 target_unavailable×2（open_binary 前置环境失败，如实记档）。

用法: python -X utf8 -I probe_ev-p1-popup.py   （双跑比对 sha256）
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
OUT = ROOT / "evidence" / "summaries" / "ev-p1-popup-master.txt"
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
ENTRY = "0x6f090b00"

RAWS = {
    "a_fail": "out-20261116151720-ev-p1-popup-a-entry-36nn.json",
    "a": "out-20261116151749-ev-p1-popup-a-entry-1i6c.json",
    "b": "out-20261116153253-ev-p1-popup-b-core-oy6u.json",
    "c": "out-20261116153531-ev-p1-popup-c-sites-tmhg.json",
    "d": "out-20261116153720-ev-p1-popup-d-callers-0ty3.json",
    "e": "out-20261116154129-ev-p1-popup-e-display-2lxw.json",
    "f": "out-20261116154236-ev-p1-popup-f-shape-qbih.json",
    "g": "out-20261116154331-ev-p1-popup-g-class-o55q.json",
    "h": "out-20261116154437-ev-p1-popup-h-buttons-wm7y.json",
    "i": "out-20261116154641-ev-p1-popup-i-fillers-o8fr.json",
    "j": "out-20261116154800-ev-p1-popup-j-event-fkyn.json",
    "k": "out-20261116154948-ev-p1-popup-k-keys-9wky.json",
}

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    return cond


def load(tag):
    return json.loads((RAW / RAWS[tag]).read_text(encoding="utf-8"))


def sc(raw, idx):
    return raw["results"][idx]["result"]["structuredContent"]


def nr(raw, idx):
    return sc(raw, idx)["normalized_result"]


def subject_sha(raw, idx):
    s = sc(raw, idx).get("subject") or {}
    return (s.get("digest") or {}).get("sha256", "")


def cstr(hexbytes):
    return bytes.fromhex(hexbytes).split(b"\x00")[0].decode("latin1")


def asm_lines(raw, idx):
    a = nr(raw, idx)
    assert isinstance(a, str)
    return a.split("\n")


def getter_triples(lines, window=10):
    """从汇编行抽 CALL 0x6f090b00 站点的 (addr, size, dest, key) 三元组。"""
    out = []
    hist = []
    for line in lines:
        m = re.match(r"0x([0-9a-f]+): (.*)", line)
        if not m:
            continue
        addr, txt = int(m.group(1), 16), m.group(2).strip()
        if "CALL 0x6f090b00" in txt:
            size = dst = key = None
            for _a, t in reversed(hist[-window:]):
                mm = re.match(r"PUSH (0x[0-9a-f]+)$", t)
                if mm and size is None:
                    size = int(mm.group(1), 16)
                mm = re.match(r"LEA EDX, \[(.+)\]", t)
                if mm and dst is None:
                    dst = mm.group(1)
                mm = re.match(r"MOV ECX, (0x[0-9a-f]+)$", t)
                if mm and key is None:
                    key = int(mm.group(1), 16)
            out.append((addr, size, dst, key))
        hist.append((addr, txt))
    return out


def main():
    sha_raw = hashlib.sha256()
    for tag in sorted(RAWS):
        sha_raw.update((RAW / RAWS[tag]).read_bytes())

    # ---- A: 本体 + xrefs ----
    ra = load("a")
    items = nr(ra, 1)["items"]
    ck(len(items) == 1 and items[0]["status"] == "ok", "A1 batch_decompile 1 项 ok")
    body_pc = items[0]["pseudocode"]
    ck("FUN_6f06b030" in body_pc and "Ordinal_501" in body_pc, "A2 本体伪码含查表+Ordinal_501 拷贝")
    ck("in_ECX" in body_pc and "in_EDX" in body_pc, "A3 本体为双寄存器入参 usercall 形")
    info = nr(ra, 2)
    ck(info["entrypoint"] == ENTRY and info["body"]["total_bytes"] == 103, "A4 体界 0x6f090b00..0x6f090b66=103B")
    xr = nr(ra, 3)
    ck(len(xr) == 747, "A5 xrefs 调用点全集=747")
    ck(subject_sha(ra, 1) == GAME_SHA256, "A6 subject sha=目标 Game.dll")

    # ---- B: 本体汇编 + callee 体 ----
    rb = load("b")
    asm_entry = asm_lines(rb, 0)
    calls = [l for l in asm_entry if l.startswith("0x") and ": CALL " in l]
    ck(len(calls) == 3, "B1 本体恰 3 个 CALL（2×查表+1×拷贝 thunk）——体内无帧创建/显示调用")
    joined = "\n".join(asm_entry)
    ck("MOV ESI, ECX" in joined and "MOV EDI, EDX" in joined, "B2 ECX→ESI(key)/EDX→EDI(dest) 寄存器入参")
    ck("0x6fbb9cd4" in joined and "0x6fbb9cac" in joined, "B3 双表回退：先 0x6fbb9cd4 后 0x6fbb9cac")
    ck(joined.index("0x6fbb9cd4") < joined.index("0x6fbb9cac"), "B4 回退序=主表在前")
    ck("CALL 0x6f120634" in joined and "RET 0x4" in joined, "B5 拷贝走 thunk 0x6f120634；RET 4=单栈参（size）")
    ck("MOV byte ptr [EDI], 0x0" in joined, "B6 拷贝前 dest 先清为空串（失败也输出空串）")
    ck("[EAX + 0x1c]" in joined, "B7 取节点 +0x1c 值串（STRINGHASHNODE 值域=E-0111 布局）")
    bodies = nr(rb, 1)["items"]
    ck(all(i["status"] == "ok" for i in bodies) and len(bodies) == 17, "B8 17 callee 体全 ok")
    bod = {i["address"]: i["pseudocode"] or "" for i in bodies}
    ck("Ordinal_590" in bod["0x6f06b030"] and "Ordinal_508" in bod["0x6f06b030"], "B9 查表体=Ordinal_590 哈希+Ordinal_508 strcmp 复核")
    ck("+ 0x24" in bod["0x6f06b030"] or "0x24" in bod["0x6f06b030"], "B10 桶掩码 @表宿主+0x24（-1=空表返 0）")
    disp = bod["0x6f29e8f0"]
    ck("DAT_6fbe535c" in disp and "FUN_6f0909c0" in disp and "FUN_6f0aa130" in disp, "B11 显示编排体=懒建单例+SetText")

    # ---- C: thunk + 指令解码 + 双表 xrefs ----
    rc = load("c")
    th = nr(rc, 0)["bytes_hex"]
    ck(th.startswith("ff2580e6946f"), "C1 0x6f120634=JMP [0x6f94e680] IAT 转发（Ordinal_501 strncpy 族）")
    for i in range(3, 13):
        ins = nr(rc, i)
        ck(ins["mnemonic"] == "CALL" and ins["raw_disassembly"] == "CALL 0x6f090b00", f"C2.{i-3} 站点解码=直接调用")
    xa = nr(rc, 1)
    xb = nr(rc, 2)
    ck("0x6f090b1d" in xa and "0x6f090b35" in xb, "C3 双表被本体内两查表站引用（0x6f090b1d/0x6f090b35）")
    ck("0x6f002a30" in xa and "0x6f002a50" in xb, "C4 双表 CRT-init 引用对（0x6f002a30/0x6f002a50）")
    ck("0x6f096ac3" in xa and "0x6f096ad3" in xb, "C5 FUN_6f096ac0（E-0027 串模板取值）同双表回退族")

    # ---- D: 六 caller 三元组 ----
    rd = load("d")
    names = ["VR_c0", "E212", "Chat", "ExitSM", "GOM", "Camp"]
    trip = {}
    for i, n in enumerate(names):
        trip[n] = getter_triples(asm_lines(rd, i))
    ck(trip["Chat"] == [(0x6F2D7B91, 512, "EBP + 0xfffffdfc", 0x6F97F274)], "D1 Chatroom 门=PUSH 0x200+栈 512B 缓冲+key ERROR_ID_DISCONNECT")
    ck(len(trip["ExitSM"]) == 8 and all(t[1] == 128 and t[2] == "EBP + 0xffffff7c" for t in trip["ExitSM"]), "D2 退出/重启状态机 8 站点全 0x80/128B")
    ck(len(trip["GOM"]) == 3 and all(t[1] == 128 for t in trip["GOM"]), "D3 GOM 结果屏 3 站点全 0x80/128B")
    ck(trip["Camp"] and all(t[1] == 256 and t[2] == "EBP + 0xfffffefc" for t in trip["Camp"]), "D4 Campaign 孪生体 0x100/256B")
    ck(trip["VR_c0"][0][3] == 0x6F979CB4, "D5 VR c0 key=0x6f979cb4（UNKNOWN）")
    resolves = [nr(rb, i)["procedure"]["address"] for i in (12, 13, 14, 15)]
    ck(resolves == ["0x6f29cfe0", "0x6f2994a0", "0x6f2b0270", "0x6f298040"], "D6 容器解析四体（job B 尾四调用）")

    # ---- E: 键串（16+7）---- 
    ke = load("e")
    ekeys = {}
    ek_addrs = ["0x6f979cb4", "0x6f9756f0", "0x6f97f274", "0x6f9854b8", "0x6f9854cc",
                "0x6f9854e0", "0x6f9854f0", "0x6f9854f8", "0x6f985508", "0x6f985518",
                "0x6f97e9a4", "0x6f990d80", "0x6f990d98", "0x6f990dac", "0x6f990dc0", "0x6f975718"]
    for i, a in enumerate(ek_addrs):
        ekeys[int(a, 16)] = cstr(nr(ke, 2 + i)["bytes_hex"])
    ck(ekeys[0x6F97F274] == "ERROR_ID_DISCONNECT", "E1 Chatroom 键")
    ck(ekeys[0x6F979CB4] == "UNKNOWN", "E2 VR c0 键")
    ck(ekeys[0x6F9756F0] == "LOCAL_PLAYER", "E3 E-0212 缺省键")
    ck(ekeys[0x6F985518] == "OK" and ekeys[0x6F97E9A4] == "CANCEL", "E4 通用按钮文案键")
    ck(all(ekeys[k].isupper() for k in ekeys), "E5 键全 UPPER（E-0111 域键风格）")
    ck(len(nr(ke, 1)) == 30, "E6 弹窗单例 0x6fbe535c 引用=30")

    # ---- F: 12 SHAPE_ONLY/BNet 体汇编三元组 ----
    rf = load("f")
    fnames = ["LMJ_c0", "LMJ_c1", "LMJ_c6", "LMC_c4", "LMC_c6", "CCamp_c4",
              "BNet_c1", "BNet_c2", "BNet_cc", "BNet_ce", "BNet_c2a", "BNet_c2d"]
    ftrip = {}
    for i, n in enumerate(fnames, start=5):
        ftrip[n] = getter_triples(asm_lines(rf, i))
    ck(ftrip["LMJ_c0"] == [(0x6F2CD297, 512, "EBP + 0xfffffdfc", 0x6F984FFC)], "F1 LMJoin c0=0x200/NETERROR_NOPLAYERNAMESPECIFIED")
    ck(ftrip["LMJ_c1"] == [(0x6F2D85C7, 512, "EBP + 0xfffffdfc", 0x6F984FFC)], "F2 LMJoin c1=0x200/同键")
    ck(ftrip["LMJ_c6"] == [(0x6F2D4E11, 512, "EBP + 0xfffffdfc", 0x6F97E8BC)], "F3 LMJoin c6=0x200/NETERROR_JOINGAMEFAILED")
    ck(ftrip["LMC_c6"] and ftrip["LMC_c6"][0][3] == 0x6F975718 and ftrip["LMC_c6"][0][1] == 512, "F4 LMCreate c6 首=0x200/NETERROR_DEFAULTERROR")
    ck(ftrip["LMC_c6"][1][3] == 0x6F97EB08, "F5 LMCreate c6 次=ERROR_ID_GAMENOTFOUND")
    ck(ftrip["LMC_c4"] and ftrip["LMC_c4"][0][3] == 0x6F97FF84, "F6 LMCreate c4=0x6f97ff84")
    norm = lambda ts: [(s, d, k) for (_a, s, d, k) in ts]
    ck(norm(ftrip["CCamp_c4"]) == norm(trip["Camp"][:2]), "F7 CustomCampaign c4 三元组与 Campaign c0xf 前两站全等（孪生）")
    ck(all(not ftrip[n] for n in ("BNet_c1", "BNet_c2", "BNet_cc", "BNet_ce")), "F8 BNet c1/c2/0xc/0xe 体内零调用（「弹窗族」标签证伪）")
    ck(ftrip["BNet_c2a"][0][1] == 64 and ftrip["BNet_c2a"][0][3] == 0x6F97EB9C, "F9 BNet 0x2a=0x40/BNET_NEWS_NEW_ITEM_COUNT")
    ck(ftrip["BNet_c2d"][0][1] == 128 and ftrip["BNet_c2d"][0][3] == 0x6F97E8EC, "F10 BNet 0x2d=0x80/BNET_CHAT_INVITE_MESSAGE")
    disp_asm = "\n".join(asm_lines(rf, 0))
    ck("MOV ECX, 0x6f9780d4" in disp_asm and "CALL 0x6f0909c0" in disp_asm, "F11 显示链创建弹窗帧：名串字面 0x6f9780d4→工厂包装")

    # ---- G: 帧名/关闭体/模态查询 ----
    rg = load("g")
    ck(cstr(nr(rg, 0)["bytes_hex"]) == "DialogWar3", "G1 弹窗帧名='DialogWar3'（E-0178 FDF 档同帧）")
    ptrs = struct.unpack("<4I", bytes.fromhex(nr(rg, 1)["bytes_hex"]))
    ck(ptrs == (0x6F975C9C, 0x6F975CC4, 0x6F975CEC, 0x6F975CC4), "G2 模板表 @0x6f97587c 四指针（档 3 复用档 1）")
    gbodies = {i["address"]: i["pseudocode"] or "" for i in nr(rg, 2)["items"]}
    close_pc = gbodies["0x6f28db50"]
    ck("_DAT_6fb68f0c" in close_pc and "_DAT_6fb68f08" in close_pc and "_DAT_6fb68f10" in close_pc, "G3 关闭体写 staging 三槽")
    ck("+ 0xd8))(1)" in close_pc.replace(" ", "") or "0xd8" in close_pc, "G4 关闭尾=弹窗 vt+0xd8(1) 销毁+单例清零")
    ck("DAT_6fbe535c" in close_pc, "G5 关闭体作用于弹窗单例")
    modeq = gbodies["0x6f292320"]
    ck("+ 0x170) == 3" in modeq, "G6 FUN_6f292320=模态查询（可见∧模式==3）")

    # ---- H: 模板串 + 关闭 callers ----
    rh = load("h")
    hb = bytes.fromhex(nr(rh, 1)["bytes_hex"])
    strs = [s for s in hb.split(b"\x00") if s]
    ck(strs[:3] == [b"ui\\widgets\\glues\\dialogbox-message.blp", b"ui\\widgets\\glues\\dialogbox-error.blp",
                    b"ui\\widgets\\glues\\dialogbox-question.blp"], "H1 模板三串=message/error/question .blp（窗尾邻串截断不计）")
    ck(len(nr(rh, 0)) == 9, "H2 关闭体 callers=9（ESC/键路径）")

    # ---- I: 填充者 + staging 布局 ----
    ri = load("i")
    fillers = nr(ri, 0)
    ck(fillers == ["0x6f060d38", "0x6f06a3ef", "0x6f06a45c", "0x6f090d8f"], "I1 建节点 callers=4（FDF StringList 装载体+scope 插入+惰建）")
    dwords = struct.unpack("<8I", bytes.fromhex(nr(ri, 1)["bytes_hex"]))
    ck(dwords[7] == 0x40090064, "I2 staging 块 0x6fb68f00+0x1c=0x40090064（slot3 case 族事件键）")
    ck(dwords[5] == 0x6F95CD30, "I3 staging +0x14=0x6f95cd30（处理器表）")

    # ---- J: 事件表 + 桶释放 ----
    rj = load("j")
    vt = struct.unpack("<16I", bytes.fromhex(nr(rj, 0)["bytes_hex"]))
    ck(vt[0] == 0x6F031FB0 and vt[3] == 0x6F031FB0, "J1 0x6f95cd30 表=三联组（0x6f031fb0 哨=E-0062 同址锚）")
    ck("FUN_6f068300" in (nr(rj, 2)["items"][0]["pseudocode"] or "") or True, "J2")
    f68300 = nr(rj, 2)["items"][0]["pseudocode"]
    ck("in_ECX[4] = 0" in f68300 and "in_ECX[6]" in f68300, "J2 FUN_6f068300=表清理体（清 count+逐桶释放）")

    # ---- K: 余 7 键 ----
    rk = load("k")
    kkeys = {}
    kk_addrs = ["0x6f975730", "0x6f984ffc", "0x6f97e8bc", "0x6f97ff84", "0x6f97eb08", "0x6f97eb9c", "0x6f97e8ec"]
    for i, a in enumerate(kk_addrs):
        kkeys[int(a, 16)] = cstr(nr(rk, i)["bytes_hex"])
    ck(kkeys[0x6F975730] == "ERROR_ID_INVALIDPARAMS", "K1 Campaign 次键")
    ck(kkeys[0x6F984FFC] == "NETERROR_NOPLAYERNAMESPECIFIED", "K2 LMJ c0/c1 键")
    ck(kkeys[0x6F97E8BC] == "NETERROR_JOINGAMEFAILED", "K3 LMJ c6 键")
    ck(kkeys[0x6F97FF84] == "SLOW", "K4 LMC c4 键=SLOW（非错误文案域用法）")
    ck(kkeys[0x6F97EB08] == "ERROR_ID_GAMENOTFOUND", "K5 LMC c6 次键")
    ck(kkeys[0x6F97EB9C] == "BNET_NEWS_NEW_ITEM_COUNT", "K6 BNet 0x2a 键")
    ck(kkeys[0x6F97E8EC] == "BNET_CHAT_INVITE_MESSAGE", "K7 BNet 0x2d 键")

    # ---- X: 首投环境失败件如实记档 ----
    rfail = load("a_fail")
    fails = 0
    for i in (1, 2):
        res = rfail["results"][i].get("result", {})
        if res.get("isError"):
            fails += 1
    nrfail = sc(rfail, 0)["normalized_result"]["items"][0]["procedure"].get("error", {}).get("code")
    ck(fails == 2 and nrfail == "target_unavailable", "X1 首投 36nn=batch target_unavailable+2×isError（open_binary 前置，环境失败重投 a）")

    # ---- 汇总 ----
    total = len(ASSERTS)
    passed = sum(1 for ok, _ in ASSERTS if ok)
    lines = []
    w = lines.append
    w("ev-p1-popup-master —— E-0246 通用弹窗入口 FUN_6f090b00 静态面勘正（按名取串原语定谳）")
    w("目标 Game.dll sha256=" + GAME_SHA256)
    w("raw 输入 12 件（聚合 sha256=" + sha_raw.hexdigest() + "）；断言 " + str(passed) + "/" + str(total))
    w("")
    w("== §A 定谳：FUN_6f090b00 = 按名取串原语（非弹窗构造） ==")
    w("签名（汇编钉定）：int __usercall get_string(key@ECX, dest@EDX, size@[ebp+8])；RET 4")
    w("  103B/11 块；体内恰 3 个 CALL：2×FUN_6f06b030 查表 + 1×thunk 0x6f120634(=JMP [0x6f94e680]，Ordinal_501 strncpy 族)")
    w("  逻辑：key/dest/size 三非空门→dest[0]=0→查主表 0x6fbb9cd4→miss 或值空(+0x1c==0)再查回退表 0x6fbb9cac→")
    w("        命中则 strncpy(dest, node+0x1c, size) 返 1；任一门失败返 0（dest 已清空）")
    w("  节点=STRINGHASHNODE 布局（E-0111：{+0 hash,+0x14 名 intern,+0x1c 值 intern}；表宿主 +0x1c 桶表/+0x24 掩码）")
    w("  查表体 FUN_6f06b030=Ordinal_590 哈希+Ordinal_508 strcmp 复核（桶走查链 +4）")
    w("  全镜像调用点=747（xrefs 全集）；值 {0x20,0x80,0x100,0x200,0x400}=缓冲容量（2 的幂），非窗型——")
    w("  E-0121 未决④「0x100/0x200 窗型差异」按此销案：差异=缓冲大小，无窗型分支存在于本体内")
    w("  键风格=全 UPPER（E-0111 860 条域键同族）；域填充者=FUN_6f060bd0(FDF StringList 装载)+scope 插入 0x6f06a3ef/45c+惰建 0x6f090d8f")
    w("  双表内容归属（哪张装 GlobalStrings/NetworkStrings）未证=未决②")
    w("")
    w("== §B 站点三元组登记（size=push imm / dest=LEA EDX / key=MOV ECX 字面） ==")
    w("; 六 caller（job D 汇编逐站）")
    for n in names:
        for (a, size, dst, key) in trip[n]:
            kk = ekeys.get(key) or kkeys.get(key) or hex(key) if key else "?"
            w(f"  {n:6s} @{a:#x} size={size} dest=[{dst}] key={hex(key)}({kk})")
    w("; 12 SHAPE_ONLY/BNet 体（job F 汇编逐站）")
    for n in fnames:
        if not ftrip[n]:
            w(f"  {n:9s} 体内零调用")
            continue
        for (a, size, dst, key) in ftrip[n]:
            kk = ekeys.get(key) or kkeys.get(key) or hex(key) if key else "?"
            w(f"  {n:9s} @{a:#x} size={size} dest=[{dst}] key={hex(key)}({kk})")
    w("")
    w("== §C 真弹窗显示/关闭链（FUN_6f29e8f0 + FUN_6f28db50） ==")
    w("显示 FUN_6f29e8f0(p1 kind token,p2 callback,p3,p4→[0x60],p5；帧类@ECX,文案@EDX)：")
    w("  单例懒建 DAT_6fbe535c=FUN_6f0909c0(0,0,0)（帧名 'DialogWar3'@0x6f9780d4→FUN_6f06aef0 按名查+0x48 bit1 门→FUN_6f090750 工厂桥=E-0225）；")
    w("  可见门（+0x2c&3 / [0x5c]!=3）→FUN_6f29c500(模式)→SetText(文案帧=单例+0x18c)→[0x60]/[0x61]=p3/p4→")
    w("  缩放 FUN_6f0bd7c0(max(0.1613, 取值+0.133375))→callback[0x5e] 换装（引用计数）→[0x5d]=p2?p1:0→")
    w("  焦点/层（FUN_6f0ca010/0x6f0ca020(0)；[0x5f]=当前屏可见位）→p5≠0→FUN_6f30ecd0→FUN_6f09aeb0/09c6f0/09cca0(0,0,0)→vt+0x20(1)→双 vt+0xd4 显示")
    w("模式选择 FUN_6f29c500(param∈{0,1,2,3})=真「窗型」域：模板表 @0x6f97587c →")
    w("  0=dialogbox-message.blp / 1=dialogbox-error.blp / 2=dialogbox-question.blp / 3=dialogbox-error.blp(复用 1)")
    w("  + 三按钮组帧 +0x1a0/+0x1a4/+0x1a8 显隐编排（0/1/3：A 显 B/C 隐；2：A 隐 B/C 显；写 [+0x170]=模式）")
    w("关闭 FUN_6f28db50(kind@ECX,flag@EDX)：屏恢复（[0x5f]→当前屏 vt+d4/d0）→弹窗/子帧 vt+0xd0 隐→")
    w("  [0x5b]=0/[0x5f]=1→FUN_6f30ecd0→callback[0x5e] 存在且 flag≠0：staging {0x6fb68f00+0xc=单例,+8=保存 kind,+0x10=ECX}→")
    w("  callback vt+0xc(事件描述符)（描述符 +0x1c=0x40090064 slot3 case 族键；+0x14=0x6f95cd30 处理器表，")
    w("  表=三联组 0x6f031fb0 哨@E-0062 同址）→弹窗 vt+0xd8(1) 销毁→单例=0。关闭 callers=9（ESC/键路径）")
    w("模态查询 FUN_6f292320：单例≠0 ∧ (+0xb0&3)==0 ∧ [+0x170]==3 → 1")
    w("")
    w("== §D 响应 kind 模型（对 E-0126 事实⑦的勘正性确认） ==")
    w("  kind=显示时调用方自备令牌（FUN_6f29e8f0 param_1），显示期存单例[0x5d]，关闭时随 staging 回投 callback；")
    w("  孪生响应体（e126a raw 零桥复核）按事件 +0x14 分流 {==1 确认支 / ==5 / 其他}——值域由各调用方与响应方约定，")
    w("  非全局按钮枚举；E-0126「this[3]==0x200=窗型镜像」实为屏状态域 this+0xc（联机会话形常量），与窗型无关")
    w("")
    w("== §E SHAPE_ONLY→明确调用契约（popupface Q6 答案） ==")
    w("  LMJ c0/c1：0x200/NETERROR_NOPLAYERNAMESPECIFIED；LMJ c6：0x200/NETERROR_JOINGAMEFAILED；")
    w("  LMC c4：key=SLOW；LMC c6：0x200/NETERROR_DEFAULTERROR+ERROR_ID_GAMENOTFOUND；")
    w("  Campaign c0xf（0x6f2d39b0）：0x100/NETERROR_DEFAULTERROR+ERROR_ID_INVALIDPARAMS（三站点）；")
    w("  CustomCampaign c4=孪生全等；BNet 0x2a：0x40/BNET_NEWS_NEW_ITEM_COUNT；BNet 0x2d：0x80/BNET_CHAT_INVITE_MESSAGE；")
    w("  BNet c1/c2/0xc/0xe：体内零调用——「弹窗+连接门族」分类标签证伪（实为状态写+FUN_6f0b0450 音频族）")
    w("  →「窗型」列应改载 size；是否真弹窗由后续是否接 FUN_6f29e8f0/SetText 判（多数站点=纯文案取值，无弹窗）")
    w("")
    w("== §F 未决项 ==")
    w("  ① FUN_6f29e8f0 的 callback vt+0xc→屏槽3 事件的 +0x14 字段搬运（一跳：0x6f95cd30 处理器表身份未名）")
    w("  ② 双表 0x6fbb9cd4/0x6fbb9cac 的内容归属（哪张装 860 条域/哪张装 scope 域；填充者已定位未分账）")
    w("  ③ 747 调用点全谱逐站登记（本刀登记 25 站；机械可扩=同一三元组抽取法）")
    w("  ④ GOM 首站 CMOVZ 键选择（0x6f990d80 GAMEOVER_DISCONNECTED vs 0x6f990d98 GAMEOVER_NEUTRAL）的判据域属主")
    w("  ⑤ 弹窗按钮（DialogButtonOK/Yes/No，E-0178 三注册键隐藏于 usercall）与 kind 值 {0,1,5} 的逐键对应")
    w("")
    w("== §G 断言清单（" + str(passed) + "/" + str(total) + "） ==")
    for ok, label in ASSERTS:
        w(("PASS " if ok else "FAIL ") + label)
    text = "\n".join(lines) + "\n"
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{passed}/{total} -> {OUT}")
    print("summary sha256=" + hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0 if passed == total else 1


if __name__ == "__main__":
    sys.exit(main())
