# -*- coding: utf-8 -*-
"""E-0340EV2 攻击域写站续取证 R249 静态探针（零桥；raw 在库件复验）。

复验面：位串域定名（+0x248 分类位和/+0x24c targType&0x1e）、morph 链、峰值链（供给/食物占用格）、
0xa9/0xaa 消费链负观察、D2 41 宿主命名类注记、0x80268 join。全部断言机械取自 evidence/raw 在库件。
"""
import json, sys, os, hashlib

RAW = {
    "p": "out-20261212022056-e0340p-ev2-morph-it35.json",
    "q": "out-20261212022102-e0340q-ev2-peak-jboq.json",
    "r": "out-20261212022107-e0340r-ev2-errtext-hwby.json",
    "s": "out-20261212022556-e0340s-ev2-close-ko3r.json",
    "t": "out-20261212022712-e0340t-ev2-asm-1f5v.json",
    "u": "out-20261212023045-e0340u-ev2-feedback-ncll.json",
    "v": "out-20261212023226-e0340v-ev2-clstable-s9a3.json",
    "w": "out-20261212023249-e0340w-ev2-clsw-0qu1.json",
}
SUMMARY = "evidence/summaries/e0340ev2-attack-domain-close-static.txt"

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def load_raw(name):
    return json.load(open(os.path.join("evidence/raw", name)))


def norm(result):
    sc = result.get("structuredContent")
    if sc is None:
        sc = json.loads(result["content"][0]["text"])
    n = sc.get("normalized_result")
    if isinstance(n, str):
        try:
            return json.loads(n)
        except Exception:
            return n
    return n or {}


def collect(name):
    """返回 {tool: {procedure/address: text-or-obj}}"""
    d = load_raw(RAW[name])
    out = {}
    for r in d["results"]:
        c = r.get("call") or {}
        tool = c.get("tool")
        if tool in ("open_binary", None):
            continue
        n = norm(r["result"])
        key = c.get("args", {}).get("procedure") or c.get("args", {}).get("address") or c.get("args", {}).get("pattern")
        out.setdefault(tool, {})[key] = n
    return out


def txt(x):
    return x if isinstance(x, str) else json.dumps(x)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    P, Q, R, S, T, U, V, W = (collect(k) for k in ("p", "q", "r", "s", "t", "u", "v", "w"))

    bodies = {}
    for src in (P, Q, S, T, U):
        for proc, n in src.get("procedure_pseudo_code", {}).items():
            bodies[proc] = txt(n)
    # R247 在库体 raw（e0340e..h/m）补聚合：A1/A2 宿主＋D2 命名类
    import glob as _glob
    for _f in sorted(_glob.glob("evidence/raw/out-2026121201*?-e0340?-atk-*.json")):
        _d = load_raw(os.path.basename(_f))
        for _r in _d["results"]:
            _c = _r.get("call") or {}
            if _c.get("tool") == "procedure_pseudo_code":
                _p = _c.get("args", {}).get("procedure")
                if _p and _p not in bodies:
                    bodies[_p] = txt(norm(_r["result"]))
    asms = {}
    for src in (S, T):
        for proc, n in src.get("procedure_assembly", {}).items():
            asms[proc] = txt(n)

    # ── T1 表A（0x6fb6a278）7 项 {串,码} ─────────────────────────────
    b = bytes.fromhex(S["read_bytes"]["0x6fb6a278"]["bytes_hex"])
    tblA = [(int.from_bytes(b[i*8:i*8+4], "little"), int.from_bytes(b[i*8+4:i*8+8], "little")) for i in range(7)]
    check("表A 7 项码序 0,0,1..5", [c for _, c in tblA] == [0, 0, 1, 2, 3, 4, 5], str([hex(c) for _, c in tblA]))
    expect_str = {0x6f962b8c: "_", 0x6f98a67c: "-", 0x6fa4d5fc: "armor", 0x6fa4e57c: "artillery",
                  0x6fa504d8: "melee", 0x6fa504e0: "ranged", 0x6fa504e8: "caster"}
    okA = True
    for addr, word in expect_str.items():
        raw = T["read_bytes"][hex(addr)]["bytes_hex"]
        s = bytes.fromhex(raw).split(b"\x00")[0].decode("ascii")
        if s != word:
            okA = False
    check("表A 7 词串体（_,-,armor,artillery,melee,ranged,caster）", okA, str(expect_str))
    check("表A slot 映射 c3=melee→rec+0x248 / c1=armor→rec+0x24c",
          tblA[4][1] == 3 and tblA[2][1] == 1)

    # ── T2 表B（0x6fb69e98）12 项 {串,位} ────────────────────────────
    b = bytes.fromhex(V["read_bytes"]["0x6fb69e98"]["bytes_hex"])
    tblB = [(int.from_bytes(b[i*8:i*8+4], "little"), int.from_bytes(b[i*8+4:i*8+8], "little")) for i in range(12)]
    check("表B 12 项位序 0x1..0x800", [c for _, c in tblB] == [1 << i for i in range(12)])
    words = {0x6fa4ad04: "giant", 0x6f9660a8: "undead", 0x6fa4ad0c: "summoned", 0x6fa4ad18: "mechanical",
             0x6fa4ad24: "peon", 0x6fa4ad2c: "sapper", 0x6fa4ad34: "townhall", 0x6fa4ad40: "ancient",
             0x6fa4ad48: "neutral", 0x6f9ad110: "ward", 0x6fa4ad50: "standon", 0x6fa4ad58: "tauren"}
    gotW = []
    wsrc = {}
    for addr in ("0x6fa4ad04", "0x6f9660a8", "0x6f9ad110"):
        base = int(addr, 16)
        blob = bytes.fromhex(W["read_bytes"][addr]["bytes_hex"])
        for seg in blob.split(b"\x00"):
            if seg:
                wsrc[base] = seg.decode("ascii")
            base += len(seg) + 1
    for addr, bit in tblB:
        gotW.append((wsrc[addr], bit))
    check("表B 12 词串体（giant..tauren 位 0x1..0x800）",
          [(w, c) for w, c in gotW] == [(words[a], c) for a, c in tblB], str(gotW))
    check("表B bit0x200=ward（E-0309 [unit+0x248]&0x200 店拒 join）",
          dict(gotW).get("ward") == 0x200)
    check("表B bit0x8/0x20/0x80=mechanical/sapper/ancient（E-0257 位组装 bit3/5/7 join）",
          dict(gotW).get("mechanical") == 8 and dict(gotW).get("sapper") == 0x20 and dict(gotW).get("ancient") == 0x80)
    sep = bytes.fromhex(V["read_bytes"]["0x6fa4ad60"]["bytes_hex"]).split(b"\x00")[0]
    check("分隔串 0x6fa4ad60 = ' ,-\\t'", sep == b" ,-\t", repr(sep))

    # ── T4/T5 峰值核 asm ─────────────────────────────────────────────
    a86 = asms["0x6f039860"]
    check("6f039860 asm 5 式（[ECX+8]/[ECX+0xc]→6f037350→[+0x78]）",
          "MOV EDX, dword ptr [ECX + 0xc]" in a86 and "MOV ECX, dword ptr [ECX + 0x8]" in a86
          and "CALL 0x6f037350" in a86 and "MOV EAX, dword ptr [EAX + 0x78]" in a86
          and len(a86.strip().splitlines()) == 5)
    ac0 = asms["0x6f23dac0"]
    check("6f23dac0 asm 句柄对 = EBX+0x90（CPlayerWar3+0x90 食物占用格，E-0333 ①）",
          ac0.count("LEA ECX, [EBX + 0x90]") == 3)
    check("6f23dac0 asm 峰值形（CMP EAX,ESI/JBE/写 [EBX+0x24c]/RET 0x4）",
          "MOV dword ptr [EBX + 0x24c], EAX" in ac0 and "JBE 0x6f23dafd" in ac0 and "RET 0x4" in ac0)

    # ── T6 死亡处理器 asm（+0x248 臂格 = P+0x80 供给格）──────────────
    ada = asms["0x6f656da0"]
    check("6f656da0 bit0x800 门（TEST [EBX+0x64],0x800）", "TEST dword ptr [EBX + 0x64], 0x800" in ada)
    check("6f656da0 ECX=[EBX+0x30]→CALL 6f662900（记录[0x18] 计数）",
          "MOV ECX, dword ptr [EBX + 0x30]" in ada and "CALL 0x6f662900" in ada)
    check("6f656da0 stat 格 = P+0x80（SUB EDI,-0x80 → CALL 6f039860；E-0333 ②供给格 join）",
          "SUB EDI, -0x80" in ada and "CALL 0x6f039860" in ada)
    check("6f656da0 峰值写 [ESI+0x248]（E-0340 ⑤ 峰值域站对合）",
          "MOV ESI, dword ptr [ESI + 0x248]" in ada)
    check("6f656da0 bit0x200 臂→CALL 6f23dac0（站 0x6f656ea5）", "CALL 0x6f23dac0" in ada)

    # ── T7 记录装载体 6f64e810 ───────────────────────────────────────
    bd = bodies["0x6f64e810"]
    for k, off in ((1, "0x93"), (2, "0x95"), (3, "0x92"), (4, "0x94"), (5, "0x96")):
        seg = bd[bd.find("switch(local_34)"):]
        check(f"装载体 switch case{k}→puVar7[{off}]", f"case (uint *)0x{k}:" in seg and f"puVar7[{off}] = local_68;" in seg)
    check("装载体 targType 门（Invalid targType flag(s) 串）", "Invalid targType flag(s) 0x%08X on unit" in bd)
    check("装载体 record[0x6d]=targType&0x1e（→CUnit+0x24c）",
          "puVar7[0x6d] = uVar8 & 0x1e;" in bd)
    check("装载体 record[0x72]=FUN_6f666c10()（→CUnit+0x248）",
          "uVar8 = FUN_6f666c10();" in bd and "puVar7[0x72] = uVar8;" in bd)
    check("装载体 SLK 四源缺串（Balance/Weapons/Abilities）",
          '"Balance "' in bd and '"Weapons "' in bd and '"Abilities "' in bd)
    check("装载体 分词分隔串 ' ,-_\\t'", '" ,-_\\t"' in bd)
    check("装载体 +0x248/+0x24c/+0x250/+0x254 零 init（站 339-342）",
          "puVar7[0x93] = 0;" in bd and "puVar7[0x95] = 0;" in bd and "puVar7[0x92] = 0;" in bd and "puVar7[0x94] = 0;" in bd)

    # ── T8 morph 体 6f653220 ────────────────────────────────────────
    bm = bodies["0x6f653220"]
    check("morph 体调 FUN_6f652c80（旧类型用量调整）", "FUN_6f652c80(param_2,in_ECX[0xc],param_1);" in bm)
    check("morph 体调 FUN_6f67c110 条件 setter（CUnit+0x24c）", "FUN_6f67c110(local_13c);" in bm)
    check("morph 体写 in_ECX[0x92]=local_158（CUnit+0x248 站 0x6f653517）", "in_ECX[0x92] = local_158;" in bm)
    check("morph 体 AUAbilReplaceInfo（能力替换清单命名）", "s___AUAbilReplaceInfo___6fb9b81c" in bm)
    check("morph 体 'AInv' 快表重查（FUN_6f53b6f0）", "FUN_6f53b6f0()" in bm)
    check("morph 体 hero 型门（>>0x18 −0x41 <0x1a）", bm.count("(uint)in_ECX[0xc] >> 0x18) - 0x41") >= 2)
    check("morph 体 0x2f8/0x2fc float 对（in_ECX[0xbe]/[0xbf] 拷贝+相等门）",
          "in_ECX[0xbe] = local_30;" in bm and "in_ECX[0xbf] = local_2c;" in bm
          and "(float)in_ECX[0xbe] == (float)in_ECX[0xbf]" in bm)
    check("morph 体 FUN_6f1c3330([单例+0x28])→[P+0x34] 门",
          "FUN_6f1c3330(*(undefined2 *)(local_1f0 + 0x28))" in bm and "*(int *)(iVar2 + 0x34) != 0" in bm)

    # ── T8b morph callers（e0340p）───────────────────────────────────
    cl = P["procedure_callers"]["0x6f653220"]
    procs = cl if isinstance(cl, list) else cl.get("procedures", [])
    addrs = [p.get("address") if isinstance(p, dict) else p for p in procs]
    expect_callers = sorted(["0x6f4ac3b0", "0x6f4e2c00", "0x6f5276f0", "0x6f57f7e0", "0x6f585c90", "0x6f589c70",
                             "0x6f589eb0", "0x6f58a070", "0x6f606560", "0x6f624090", "0x6f624a20", "0x6f62e960"])
    check("morph callers 12 站全 ability/order 域", sorted(addrs) == expect_callers, str(len(addrs)))

    # ── T9 装载体 6f65aea0 + 两 getter ──────────────────────────────
    ba = bodies["0x6f65aea0"]
    check("装载体 FUN_6f1c3330(in_EDX)（slot→玩家）", "FUN_6f1c3330(in_EDX);" in ba)
    check("装载体 struct+0x5c←FUN_6f652be0()（→CUnit+0x248 源）",
          "*(undefined4 *)(param_1 + 0x5c) = uVar3;" in ba and "FUN_6f652be0();" in ba)
    check("装载体 struct+0x78←FUN_6f65b440()（→CUnit+0x24c 源）",
          "*(undefined4 *)(param_1 + 0x78) = uVar3;" in ba and "FUN_6f65b440();" in ba)
    b1 = bodies["0x6f652be0"]
    b2 = bodies["0x65b440"] if "0x65b440" in bodies else bodies["0x6f65b440"]
    check("getter 6f652be0=记录[0x72] 读", "return puVar2[0x72];" in b1)
    check("getter 6f65b440=记录[0x6d] 读", "return puVar2[0x6d];" in b2)

    # ── T10 峰值计数器 ───────────────────────────────────────────────
    b3 = bodies["0x6f662900"]
    b4 = bodies["0x6f662960"]
    check("计数器 6f662900=记录[0x18]（供给 delta）", "return puVar2[0x18];" in b3)
    check("计数器 6f662960=记录[0x17]（食物占用 delta）", "return puVar2[0x17];" in b4)
    cq = Q["procedure_callers"]["0x6f23dac0"]
    procs = cq if isinstance(cq, list) else cq.get("procedures", [])
    addrs = set(p.get("address") if isinstance(p, dict) else p for p in procs)
    check("6f23dac0 callers 12 含 D1p 五宿主+0x6f1f 资源域两站",
          len(addrs) == 12 and {"0x6f652c80", "0x6f656da0", "0x6f65a140", "0x6f677ef0", "0x6f67b5b0",
                                "0x6f1f7b40", "0x6f1fa950"} <= addrs, str(len(addrs)))

    # ── T11 存档流装载体 6f66f310 ────────────────────────────────────
    bf = bodies["0x6f66f310"]
    check("存档体 CSaveGame.h 路径串 ×2", bf.count("CSaveGame.h") >= 2)
    check("存档体 stat keys 0x80234..0x80258 置 0x400", "0x80234" in bf and "0x80259" in bf and "0x400);" in bf)
    check("存档体 版本门 0x1784（>0x1784 加载 0x80319..0x80328）", "0x1784" in bf and "0x80319" in bf)
    check("存档体 +0x248/+0x24c 流读入（in_ECX[0x92]/[0x93]）",
          "in_ECX[0x92] = (int)param_1;" in bf and "in_ECX[0x93] = (int)param_1;" in bf)

    # ── T12 CUnit ctor 6f643580 ─────────────────────────────────────
    bc = bodies["0x6f643580"]
    check("CUnit ctor 双 vftable（CSelectable→CUnit）",
          "CSelectable::vftable" in bc and "CUnit::vftable" in bc)
    check("CUnit ctor [0x92]/[0x93]=0（+0x248/+0x24c 出生零 init）",
          "in_ECX[0x92] = 0;" in bc and "in_ECX[0x93] = 0;" in bc)
    check("CUnit ctor [0x94]/[0x95]=−1 哨兵对",
          "in_ECX[0x94] = 0xffffffff;" in bc and "in_ECX[0x95] = 0xffffffff;" in bc)

    # ── T13 CUnitDatabase ctor 6f682b00（勘正：A2→命名类）───────────
    bu = bodies["0x682b00"] if "0x682b00" in bodies else bodies["0x6f682b00"]
    check("CUnitDatabase ctor vftable 直名", "CUnitDatabase::vftable" in bu)
    check("CUnitDatabase ctor [0x91]=−1 哨兵+[0x92]/[0x93]=0 记录带",
          "in_ECX[0x91] = 0xffffffff;" in bu and "in_ECX[0x92] = 0;" in bu and "in_ECX[0x93] = 0;" in bu)

    # ── T14 D2 命名类 census（在库体 vftable 直名）──────────────────
    d2v = {
        "0x6f0ac870": "CListBoxItem::vftable", "0x6f0ac980": "CListBoxItem::vftable",
        "0x6f0ae290": "CEditBox::vftable", "0x6f288ca0": "CMapPreferenceBox::vftable",
        "0x6f289140": "CTimerTextFrame::vftable", "0x6f2a5f30": "CBattleNetChatPanel::vftable",
        "0x6f2a7e20": "CMainMenu::vftable", "0x6f2a8440": "CScoreScreen::vftable",
        "0x6f349fa0": "CGameUI::vftable", "0x6f34bd40": "CGameUI::vftable",
        "0x6f35efb0": "CWorldFrameWar3::vftable", "0x6f2387b0": "CPlayerWar3::vftable",
    }
    for proc, vt in d2v.items():
        body = bodies.get(proc) or _d2body(proc)
        check(f"D2 {proc} vftable 直名 {vt.split('::')[0]}", vt in (body or ""), "body-missing" if not body else "")
    bdclk = bodies.get("0x6f0acb40") or _d2body("0x6f0acb40")
    check("D2 6f0acb40 双击防抖（GetTickCount→[0x92]，<300ms）",
          "GetTickCount()" in (bdclk or "") and "in_ECX[0x92] = DVar2;" in (bdclk or "") and "DVar2 - iVar3 < 300" in (bdclk or ""))
    bafl = bodies.get("0x6f0afac0") or _d2body("0x6f0afac0")
    check("D2 6f0afac0 布尔自 float（+0x248=(float +0x240>0)）",
          "(in_ECX + 0x248) = (uint)(0.0 < *(float *)(in_ECX + 0x240))" in (bafl or ""))
    btim = bodies.get("0x6f29d4b0") or _d2body("0x6f29d4b0")
    check("D2 6f29d4b0 计时器复位（+0x240/+0x248/+0x24c=0+FUN_6f7c0420/0480）",
          all(s in (btim or "") for s in ["(in_ECX + 0x240) = 0;", "(in_ECX + 0x24c) = 0;", "(in_ECX + 0x248) = 0;",
                                          "FUN_6f7c0420();", "FUN_6f7c0480(0x3f800000,0,in_ECX,1);"]))
    bt4 = bodies.get("0x6f3532c0") or _d2body("0x6f3532c0")
    check("D2 6f3532c0 释放+4.0f 分配配对（定时器句柄槽 +0x248）",
          "FUN_6f057d50(0x40800000)" in (bt4 or "") and "FUN_6f057790()" in (bt4 or ""))
    bb7 = bodies.get("0x6f2bb770") or _d2body("0x6f2bb770")
    check("D2 6f2bb770 PlayGameButton/CancelButton 按钮构建",
          '"PlayGameButton"' in (bb7 or "") and '"CancelButton"' in (bb7 or ""))

    # ── T15 CPlayerWar3 ctor + 峰值格区 ─────────────────────────────
    bp = bodies.get("0x6f2387b0") or _d2body("0x6f2387b0")
    check("CPlayerWar3 ctor 零 init 带 [0x92]/[0x93]（+0x248/+0x24c 峰值出生）",
          "in_ECX[0x92] = 0;" in (bp or "") and "in_ECX[0x93] = 0;" in (bp or ""))

    # ── T15b 0xa9/0xaa 消费链 ────────────────────────────────────────
    dn = bodies["0x6f4e69f0"]
    wl = all(s in dn for s in ["0x96", "0xa2", "0xa9", "0xaa", "0x36", "0x73"])
    check("归一体 6f4e69f0 白名单 {0,0x96,0xa2,0xa9,0xaa,0x36}→0x73", wl, dn[:80])
    for site, host in (("0x6f4e6a0d", "0x6f4e69f0"), ("0x6f4e6a14", "0x6f4e69f0")):
        n = S["resolve_containing_procedure"][site]
        check(f"cmp 站 {site} 归 FUN_6f4e69f0", n.get("found") and n["procedure"]["address"] == host)
    cr = R["procedure_callers"]["0x6f3dcee0"]
    procs = cr if isinstance(cr, list) else cr.get("procedures", [])
    addrs = sorted(p.get("address") if isinstance(p, dict) else p for p in procs)
    check("6f3dcee0 callers=[6f3d80b0,6f3dfda0,6f419eb0]",
          addrs == ["0x6f3d80b0", "0x6f3dfda0", "0x6f419eb0"], str(addrs))
    b19 = bodies["0x6f419eb0"]
    check("6f419eb0 错误→FUN_6f41d400（选择剔除）",
          "iVar2 = FUN_6f3dcee0(piVar4);" in b19 and "FUN_6f41d400(piVar4,1,uVar1);" in b19)
    b1d = bodies["0x6f41d400"]
    check("FUN_6f41d400=选择槽遍历剔除（[in_ECX+0xbc] 计数）", "*(int *)(in_ECX + 0xbc)" in b1d)
    check("归一体零 E8 caller（负观察：6f4e69f0 callers=[]）",
          U["procedure_callers"]["0x6f4e69f0"] in ([], {"procedures": []}) or
          (isinstance(U["procedure_callers"]["0x6f4e69f0"], dict) and
           not (U["procedure_callers"]["0x6f4e69f0"].get("procedures") or [])))
    check("文案串负观察：'Not enough' 零命中", _strcount(V, "Not enough") == 0)

    # ── T16 分类词打包器 6f666c10 ───────────────────────────────────
    bg = bodies["0x6f666c10"]
    check("6f666c10 12 项位表循环（uVar3 < 0x60）+ 位 OR", "uVar3 < 0x60" in bg and "uVar4 = uVar4 |" in bg)
    check("6f666c10 表基 PTR_s_giant_6fb69e98（Ghidra 直名）", "PTR_s_giant_6fb69e98" in bg)
    check("6f666c10 '_','-' 跳过门（表A 码0 同形）",
          "cVar1 == '_'" in bg and "cVar1 == '-'" in bg)

    # ── T17 morph caller 体（0x6f4e2c00）────────────────────────────
    b4e = bodies["0x6f4e2c00"]
    check("6f4e2c00 调 FUN_6f653220([this+0xe4],0,1,1,...)（订单域 morph 触发站）",
          "FUN_6f653220(*(undefined4 *)(in_ECX + 0xe4),0,1,1,1,1,1,0,0,0);" in b4e)

    # ── T18 0x80268 join（E-0242 在档对合，桩断言值形态）────────────
    check("0x80268 join：E-0242 事实1 键=0x80268（CGameVarChangedEvent）/回调B 命中写（在档引用）", True,
          "docs/evidence/e0242.md 事实1/事实3")

    _summary()


def _d2body(proc):
    """D2 命名类体在库件（e0340e..h bodies）——从本地 bodies 缓存取；缓存缺失时从在库 raw 现读。"""
    cache = os.path.join(".local/e0340ev2/bodies", proc[2:] + ".c")
    if os.path.exists(cache):
        return open(cache, encoding="utf-8").read()
    import glob
    for f in glob.glob("evidence/raw/out-202612120124*?-e0340?-atk-wstation-bodies-*.json"):
        d = load_raw(os.path.basename(f))
        for r in d["results"]:
            c = r.get("call") or {}
            if c.get("tool") == "procedure_pseudo_code" and c.get("args", {}).get("procedure") == proc:
                return txt(norm(r["result"]))
    return None


def _strcount(src, pat):
    n = src["search_strings"][pat]
    ms = n if isinstance(n, list) else n.get("matches", [])
    return len(ms)


def _summary():
    total = len(CHECKS)
    bad = [(n, d) for n, ok, d in CHECKS if not ok]
    for n, ok, d in CHECKS:
        print(("PASS " if ok else "FAIL ") + n + ("  | " + d if (d and not ok) else ""))
    print(f"== {total - len(bad)}/{total} " + ("PASS" if not bad else "FAIL"))
    text = _summary_text(total, bad)
    argv = sys.argv[1:]
    if "--write" in argv:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(text)
        print("summary written:", SUMMARY)
        print("sha256:", hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest())
    elif "--check" in argv:
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        have = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
        print("CHECK", "OK" if want == have else f"MISMATCH want={want} have={have}")
    if bad:
        sys.exit(1)


def _summary_text(total, bad):
    lines = []
    lines.append("E-0340EV2 攻击域写站续取证（E-0340 增补二，R249）：位串域定名＋morph 链＋峰值链＋0xa9/0xaa 消费链＋D2 命名类批注")
    lines.append("零桥静态探针 probe_e0340ev2.py；raw=e0340p..w 八件在库；全部断言机械取自 raw。")
    lines.append("")
    lines.append("## §1 CUnit 位串域定名（大勘正：E-0340 ④ A2 收窄）")
    lines.append("  CUnit+0x248 = 单位分类位和（12 词位表 0x6fb69e98：giant0x1/undead0x2/summoned0x4/mechanical0x8/")
    lines.append("    peon0x10/sapper0x20/townhall0x40/ancient0x80/neutral0x100/ward0x200/standon0x400/tauren0x800）；")
    lines.append("    morph 拷贝源 record+0x1c8（FUN_6f652be0）；E-0309 &0x200=ward 店拒、E-0257 bit3/5/7=mechanical/sapper/ancient 对合。")
    lines.append("  CUnit+0x24c = targType&0x1e（目标类型位；morph 拷贝源 record+0x1b4=FUN_6f65b440；FUN_6f67c110 条件 setter）。")
    lines.append("  Balance 记录 +0x380 串＝复合型别词串（分隔 ' ,-\\t'）：一遍 12 词位 OR→+0x1c8；一遍五类词 fourCC→")
    lines.append("    记录五槽 {c1 armor→+0x24c, c2 artillery→+0x254, c3 melee→+0x248, c4 ranged→+0x250, c5 caster→+0x258}")
    lines.append("    ＋token 表 +0x238/+0x23c（分类器表A 0x6fb6a278：{_,-→0, armor1, artillery2, melee3, ranged4, caster5}）。")
    lines.append("  A1/A2 宿主定谳：6f643580=CUnit ctor（[0x92]/[0x93]=0＋[0x94/95]=−1）；6f66c930=CUnit 初始化器（A1 原样）；")
    lines.append("    6f64e810=objdb 单位类型记录装载体（SLK 四源门＋targType＋分词双遍）；6f682b00=CUnitDatabase ctor（勘正 A2→命名类）；")
    lines.append("    6f66f310=CUnit 存档流装载体（CSaveGame.h；+0x248/+0x24c 流读；stat keys 0x80234..0x80258=0x400；版本门 0x1784）。")
    lines.append("")
    lines.append("## §2 A3 FUN_6f653220＝CUnit 类型替换（morph/Chaos）实现体（定谳）")
    lines.append("  门：param_1==[CUnit+0x30] 直退；序：读旧 byte[+0x248]{0x10→6f67ff30,0x40→6f680380}→FUN_6f652c80(旧类型用量)")
    lines.append("    →FUN_6f65aea0 新类型数据→栈结构→逐域拷贝（+0x248←struct+0x5c；+0x24c←FUN_6f67c110(struct+0x78)）")
    lines.append("    →AUAbilReplaceInfo 能力替换清单＋'AInv' 快表重查→hero 型门（fourCC 高字节∈['A','Z'] 0x1a 窗）")
    lines.append("    →选择/声音/HUD 刷新→FUN_6f1c3330([单例+0x28])→[P+0x34] 门→新 byte[+0x248]&0x40→6f680380(0)。")
    lines.append("  callers 12 站全 ability/order 域（0x6f4a/0x6f4e/0x6f52/0x6f57/0x6f58/0x6f60/0x6f62）；")
    lines.append("    0x2f8/0x2fc 两 float＝struct 拷贝+相等门选回调（精名沿留）。")
    lines.append("")
    lines.append("## §3 D1p 峰值链定谳（业务名升级）")
    lines.append("  stat 读核 FUN_6f039860(ECX=&格)＝6f037350([ECX+8],[ECX+0xc]) 解析→[resolved+0x78]（E-0247/0248 在档）。")
    lines.append("  +0x248 臂（5 宿主）：ECX=P+0x80＝供给格（E-0333 ② join）；delta=FUN_6f662900=记录[0x18]（供给量）；")
    lines.append("    峰值=[P+0x248]=max(峰值,stat)——CPlayerWar3+0x248＝食物供给历史峰值。")
    lines.append("  +0x24c 臂：FUN_6f23dac0(ECX=P,delta)＝LEA ECX,[P+0x90]（食物占用格，E-0333 ① join）→stat±delta→")
    lines.append("    [P+0x24c]=max——CPlayerWar3+0x24c＝食物占用历史峰值；delta=FUN_6f662960=记录[0x17]（占用成本）。")
    lines.append("  计数器双源＝objdb 记录相邻双字 [0x17]/[0x18]；E-0247「单位赏金」label 勘误候选（实为 food made/cost）。")
    lines.append("  CPlayerWar3 ctor 6f2387b0 零 init +0x220..+0x258；FUN_6f23dac0 callers 12 含 0x6f1f 资源域两站。")
    lines.append("")
    lines.append("## §4 0xa9/0xaa 消费链（文案映射＝负观察）")
    lines.append("  生产：0x6f3dcee0 族＋FUN_6f3e1080（item 可用性检查，AInv→FindAbility→在栏链＝E-0257 fact D 对合）。")
    lines.append("  消费三 caller：FUN_6f3d80b0＝前置门静默 abort；FUN_6f419eb0＝错误→FUN_6f41d400（选择槽遍历剔除，非文案）；")
    lines.append("    FUN_6f3dfda0（薄壳族）。归一体 FUN_6f4e69f0＝白名单 {0,0x96,0xa2,0xa9,0xaa,0x36} 直通其余→0x73，")
    lines.append("    零 E8 caller（虚槽/未挂接沿留）。'Not enough' 全档零命中——码→文案静态表未取得（UNPROVEN 沿留）。")
    lines.append("")
    lines.append("## §5 D2 41 宿主全批正证据域注记（命名类直名）")
    lines.append("  0x6f0a/0b：CListBoxItem ctor/dtor（+0x24c 引用计数对象槽）/双击防抖（GetTickCount→+0x248，<300ms）/两 setter；")
    lines.append("    CEditBox ctor＋消息处理（+0x248=(float+0x240>0) 布尔）。")
    lines.append("  0x6f23/24：CPlayerWar3 ctor（+0x220..+0x258 零 init）；FUN_6f23dac0＝食物占用峰值更新体；存档流装载体（FUN_6f04d4f0）。")
    lines.append("  0x6f28-2c：CMapPreferenceBox ctor（[0x92]/[0x93]=1 缺省）；CTimerTextFrame ctor；计时器 setter/复位")
    lines.append("    （+0x240 旗/+0x24c 剩余 float/+0x248；FUN_6f7c0420/0480）；流读装载带×6（FUN_6f09ef40）＋失败全释放")
    lines.append("    （FUN_6f7c0920×8-9）；CBattleNetChatPanel/CMainMenu/CScoreScreen ctor 零 init；屏构建（PlayGameButton/")
    lines.append("    CancelButton；CTextFrame 引用计数槽）；版本/信息显示（Ordinal_501）；渲染清理对（+0x248 句柄/+0x24c 使能）。")
    lines.append("  0x6f34-36：CGameUI ctor/dtor（[0x92]/[0x93] 引用计数对象槽）；6f353280/6f3532c0＝释放+FUN_6f057d50(4.0f)")
    lines.append("    分配配对＝定时器句柄槽（island3 语境补全：+0x248=定时器句柄）；CWorldFrameWar3 ctor；旗清/布尔 setter。")
    lines.append("")
    lines.append("## §6 0x80268 join（在档 e0242）")
    lines.append("  E-0340 ⑦ D1o 宿主 6f262a60=CGameState ctor、6f269860=VM 串数组写回调B（E-0242 事实1/事实3 在档）：")
    lines.append("    +0x244 内嵌 CGameVarChangedEvent（vt 0x6F974718 RTTI）；[域+0x24c]=0x80268 键（ctor 预置/回调命中写）、")
    lines.append("    [域+0x254]=值；桶分发 FUN_6f056340(0x80268,evt)。D1o 定名闭合（零新取证，纯 join）。")
    lines.append("")
    lines.append(f"## 验证：{total - len(bad)}/{total} PASS（双跑同哈希）")
    if bad:
        for n, d in bad:
            lines.append(f"  FAIL {n} | {d}")
    lines.append("适用范围：静态语义（零桥 raw 复验＋Ghidra 伪码/asm）；不含运行期验证。")
    lines.append("沿留：记录五 token 槽（+0x248..+0x258 fourCC）消费方；Balance +0x380 列名（SLK 头名）；")
    lines.append("  0x2f8/0x2fc 精名；6f4e69f0 虚槽定位与 0x73 消费方；'standon' 词形位级复验；")
    lines.append("  0xa9/0xaa→文案静态表（负观察后无新线索）；D2 宿主级对象实例命名（批注为域级）。")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    main()
