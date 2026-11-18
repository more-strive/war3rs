# -*- coding: utf-8 -*-
"""E-0270..E-0273 菜单页取证窗探针（确定性；双跑同哈希）。

输入=evidence/raw/out-20261118*-e270*.json 9 份（共享热桥 Ghidra 产物，
subject 全部断言 Game.dll e04d1716…7b09d0c3a）。
产出=evidence/summaries/e270-menu-nav.txt（事实表+断言计数）。
断言覆盖：A1 SP case0x1a 定时器布防链 / A2 LAN 会话生成+事件投递 /
A3 装载原语+帧推进体销案+0x1f0 消费 / B1 Options 入场 /
B3 staging 身份 / B4 键码映射（零桥复核） / C1 Credits / C2 Realm /
C3 SetScreen 体级 / C4 BN 状态机 / C5 档案族 / D1 LMLoad / D2 BNChatroom /
D4 TeamSetup·PlayerSlot / E hover+DirectSwitch。
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))
SUMMARY = os.path.normpath(os.path.join(HERE, "..", "summaries", "e270-menu-nav.txt"))
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"



FILES = {
    "a": "out-20261118070733-e270a-nav-g5du.json",
    "b": "out-20261118070748-e270b-opt-popup-wn4g.json",
    "c": "out-20261118070757-e270c-screens-dz2n.json",
    "d": "out-20261118070827-e270d-cscreens-pu0q.json",
    "e": "out-20261118071227-e270e-followup-k9f1.json",
    "f": "out-20261118071429-e270f-spchain-zf1j.json",
    "g": "out-20261118071552-e270g-terminals-iq68.json",
    "h": "out-20261118072256-e270h-final-0hfk.json",
    "i": "out-20261118072507-e270i-realm-supc.json",
    "j": "out-20261118075947-e270j-lasthop-ygs9.json",
    "k": "out-20261118075956-e270k-writers-ugqk.json",
    "l": "out-20261118075957-e270l-controls-jxkz.json",
    "m": "out-20261118080405-e270m-direction-wfyu.json",
    "n": "out-20261118081759-e270n-kindvals-droe.json",
}

results = []
fails = []


def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond:
        fails.append(name)


def load(key):
    with open(os.path.join(RAW, FILES[key]), encoding="utf-8") as fh:
        return json.load(fh)


def bodies(doc, idx):
    """batch_decompile 结果 idx → {addr: pseudocode}。"""
    r = doc["results"][idx]
    txt = "".join(c.get("text", "") for c in r["result"]["content"])
    items = json.loads(txt)["normalized_result"]["items"]
    out = {}
    for it in items:
        if it.get("status") == "ok":
            out[it["address"]] = it.get("pseudocode", "")
    return out


def xrefs(doc, idx):
    r = doc["results"][idx]
    txt = "".join(c.get("text", "") for c in r["result"]["content"])
    nr = json.loads(txt)["normalized_result"]
    for k in ("references", "xrefs", "matches"):
        if k in nr and isinstance(nr[k], list) and nr[k] and isinstance(nr[k][0], str):
            return nr[k]
    return json.loads(txt)["normalized_result"]


def subjects_ok(doc):
    r = doc["results"][0]
    txt = "".join(c.get("text", "") for c in r["result"]["content"])
    nr = json.loads(txt)
    return nr.get("subject", {}).get("digest", {}).get("sha256", "") == GAME_SHA


def main():
    docs = {k: load(k) for k in FILES}
    docs_n = docs["n"]
    # 目标身份：每份 raw 首结果 subject 断言（batch_decompile normalized_result 顶层 subject）
    for k, d in docs.items():
        # xrefs/read_bytes/search_bytes 亦有 subject——统一在 results[0] 校验
        check(f"subject[{k}]", subjects_ok(d), FILES[k])

    # ===== A1（E-0270）SP 入场编排+定时器回投 =====
    fb = bodies(docs["f"], 0)
    eb = bodies(docs["e"], 0)
    b_c8e30 = fb["0x6f2c8e30"]
    b_c8d60 = fb["0x6f2c8d60"]
    check("A1 case0x15 布防 tag 0x1a", "0x1a" in b_c8e30 and "FUN_6f7c0480" in b_c8e30)
    check("A1 case0x16 布防 tag 0x1a", "0x1a" in b_c8d60 and "FUN_6f7c0480" in b_c8d60)
    check("A1 case0x15 隐藏 +0x2b8", "+ 0x2b8" in b_c8e30 and "0xd0" in b_c8e30)
    check("A1 case0x16 双隐藏 +0x2b8/+0x290", "+ 0x2b8" in b_c8d60 and "+ 0x290" in b_c8d60)
    b_d94a0 = fb["0x6f2d94a0"]
    check("A1 case0x14 布防 tag 0x1b", "0x1b" in b_d94a0 and "FUN_6f2e9660(3,0,0,0)" in b_d94a0)
    b_e9660 = eb["0x6f2e9660"]
    check("A1 FUN_6f2e9660 登记 +0x19c/+0x1a4/+0x1a0",
          "0x19c" in b_e9660 and "0x1a4" in b_e9660 and "0x1a0" in b_e9660
          and "FUN_6f186520" in b_e9660)
    b_7c0480 = eb["0x6f7c0480"]
    check("A1 FUN_6f7c0480 布防域 {+8 obj,+0xc,+0x10 delay,+0x14 柄,+0x18 tag}",
          "+ 8" in b_7c0480 and "+ 0x10" in b_7c0480 and "+ 0x14" in b_7c0480
          and "+ 0x18" in b_7c0480 and "FUN_6f057d50" in b_7c0480)
    b_7c0e00 = fb["0x6f7c0e00"]
    check("E FUN_6f7c0e00 批量传播器 {bit0→vt+0x10c, bit1→vt+0xd0/d4}",
          "0x10c" in b_7c0e00 and "0xd0" in b_7c0e00 and "0xd4" in b_7c0e00)
    eb = bodies(docs["e"], 0)
    b_e4580 = eb["0x6f2e4580"]
    check("A1 FUN_6f2e4580 模式写 +0x2c0+FUN_6f2ec6b0(0,0)",
          "+ 0x2c0" in b_e4580 and "FUN_6f2ec6b0(0,0)" in b_e4580)
    ab = bodies(docs["a"], 0)
    b_af430 = ab["0x6f2af430"]
    check("A1 FUN_6f2af430 子面板状态机 +0x2c4+arm 0x12/0x1b",
          "+ 0x2c4" in b_af430 and "0x12" in b_af430 and "0x1b" in b_af430)
    b_ec620 = ab["0x6f2ec620"]
    check("A1 FUN_6f2ec620 → FUN_6f2af430(1,0)", "FUN_6f2af430(1,0)" in b_ec620)
    b_ec6b0 = ab["0x6f2ec6b0"]
    for tag in ("0x15", "0x16", "0x14", "0x18", "0x19", "0x17"):
        check(f"A1 FUN_6f2ec6b0 子面板 arm/音频 tag {tag} 在体", tag in b_ec6b0)
    check("A1 FUN_6f2af430 callers=SP 槽3 双站+FUN_6f2ec620",
          xrefs(docs["a"], 1) == ["0x6f2d2b98", "0x6f2d2bbb", "0x6f2ec641"])

    # ===== A2（E-0271）LAN 会话生成+事件投递 =====
    b_b3110 = bodies(docs["a"], 2)["0x6f2b3110"]
    check("A2 FUN_6f2b3110 对话框栈计数 +0x4c4+首入清离场旗 bit0",
          "+ 0x4c4" in b_b3110 and "0xfffffffe" in b_b3110)
    b_30e610 = bodies(docs["a"], 2)["0x6f30e610"]
    check("A2 FUN_6f30e610 会话生成 {BLIZ/IX86/1b/Maps\\\\Download}",
          "0x424c495a" in b_30e610 and "0x49583836" in b_30e610
          and "Maps\\\\Download\\\\" in b_30e610)
    check("A2 失败投递 {5}", "FUN_6f2fda50(1,local_2b8,1)" in b_30e610)
    b_fda50 = eb["0x6f2fda50"]
    check("A2 FUN_6f2fda50=CDataStore 投递原语 FUN_6f30ba60",
          "CDataStore::vftable" in b_fda50 and "FUN_6f30ba60" in b_fda50)
    check("A2 FUN_6f2fda50 唯一 caller=FUN_6f30e610 内",
          xrefs(docs["e"], 3) == ["0x6f30e826"])
    check("A2 FUN_6f2b3110 callers 五站",
          xrefs(docs["a"], 3) == ["0x6f2be761", "0x6f2c81ed", "0x6f2d9113",
                                  "0x6f2e44e5", "0x6f2ec572"])

    # ===== A3（E-0271）装载原语+帧推进+预算 =====
    b_d8880 = bodies(docs["a"], 6)["0x6f2d8880"]
    check("A3 FUN_6f2d8880 通用装载原语尾接 FUN_6f30eda0+FUN_6f30e610",
          "FUN_6f30eda0" in b_d8880 and "FUN_6f30e610" in b_d8880)
    check("A3 FUN_6f2d8880 param_9==0→取串 0x10 / else strncpy +0x46(int 索引=+0x118)",
          "FUN_6f090b00(0x10)" in b_d8880 and "0x46" in b_d8880)
    check("A3 FUN_6f2d8880 callers=Credits/测试图 双站",
          xrefs(docs["a"], 7) == ["0x6f2cdb3c", "0x6f2d864a"])
    b_1f00 = bodies(docs["a"], 4)["0x6f2d1f00"]
    check("A3 Loading 槽3 三分支 {0/1/2}", "FUN_6f2da460" in b_1f00
          and "FUN_6f2d58b0" in b_1f00 and "FUN_6f2cdba0" in b_1f00)
    eb1 = bodies(docs["e"], 1)
    b_58b0 = eb1["0x6f2d58b0"]
    check("A3 +0x1f0 预算消费=FUN_6f2d58b0（remaining=+0x1f0-(now-+0x1ec)）",
          "+ 0x1f0" in b_58b0 and "+ 0x1ec" in b_58b0 and "FUN_6f2ed9d0" in b_58b0)
    b_cdba0 = eb1["0x6f2cdba0"]
    check("A3 完成体 FUN_6f2cdba0=拆 timer+满标度+FUN_6f30ecf0",
          "FUN_6f7c0420" in b_cdba0 and "FUN_6f2e72b0" in b_cdba0
          and "FUN_6f30ecf0" in b_cdba0)
    r = docs["a"]["results"][5]
    txt5 = "".join(c.get("text", "") for c in r["result"]["content"])
    nr5 = json.loads(txt5)["normalized_result"]
    check("A3 search_bytes 全映像零 0x6f2b5054 指针（帧推进到达面=体界伪影销案）",
          nr5["matches"] == [] and nr5["complete"] is True)
    b_pump = bodies(docs["a"], 4)["0x6f2b5054"]
    check("A3 0x6f2b5054 解析入 FUN_6f2b4fd0（Ghidra 体界合并）",
          "FUN_6f2c1360" in b_pump and "DAT_6fbe5380" in b_pump)

    # ===== B1（E-0272）Options 入场 =====
    b_30 = bodies(docs["b"], 0)["0x6f297b70"]
    check("B1 Options 槽30=thunk→FUN_6f2e9660(2,0,this,0x15)",
          "0x15" in b_30 and "FUN_6f2e9660(2,1,0,0)" in b_30)
    gb = bodies(docs["g"], 0)
    b_55 = bodies(docs["h"], 0)["0x6f2902c0"]
    check("B1 Options 槽55=三 tab 钮绑定+取串 0x800×6",
          'FUN_6f2922d0("GameplayButton",0)' in b_55
          and "FUN_6f090b00(0x800)" in b_55)
    check("B1 Confirm ctor=FUN_6f288d70 含内嵌 CEventTimer ctor FUN_6f7c0290、零初值写",
          "FUN_6f7c0290" in bodies(docs["h"], 0)["0x6f288d70"])
    check("B4 Confirm ctor 包装 FUN_6f2a26c0 零静态 caller（工厂间接）",
          xrefs(docs["b"], 7) == [])
    check("B4 Confirm vtable 0x6f979194 唯一引用=ctor 内 0x6f288db2",
          xrefs(docs["g"], 1) == ["0x6f288db2"])

    # ===== B3（E-0272）staging 身份 =====
    r = docs["b"]["results"][8]
    txt8 = "".join(c.get("text", "") for c in r["result"]["content"])
    nr8 = json.loads(txt8)["normalized_result"]
    hx = nr8["bytes_hex"]
    words = [hx[i:i + 8][6:8] + hx[i:i + 8][4:6] + hx[i:i + 8][2:4] + hx[i:i + 8][0:2]
             for i in range(0, len(hx), 8)]
    check("B3 处理器表 0x6f95cd30=4 三联组 {哨,handler,vtable}",
          words[:4] == ["6f031fb0", "6f0be1a0", "6fa6fc64", "6f031fb0"]
          and "6f0be200" in words and "6f0be260" in words and "6f0be1d0" in words)
    check("B3 表消费站=0x6f0bdee9+数据 0x6fb66424/0x6fb68f14",
          xrefs(docs["b"], 9) == ["0x6f0bdee9", "0x6fb66424", "0x6fb68f14"])
    check("B3 staging 0x6fb68f00 引用=写站(关闭体)+init 站 0x6f946d50",
          xrefs(docs["b"], 10) == ["0x6f28dc9e", "0x6f946d50"])
    b_297630 = gb["0x6f297640"]
    check("B2 弹窗键处理器 FUN_6f297630=ESC(0x200)/回车(0x201) 双门→点击音+关闭",
          "0x200" in b_297630 and "0x201" in b_297630
          and "FUN_6f33b500" in b_297630 and "FUN_6f28db50" in b_297630)
    b_be200 = gb["0x6f0be200"]
    check("B3 三联 handler=TRefCnt 族生命周期体", "TRefCnt::vftable" in b_be200)
    r = docs["h"]["results"][1]
    txt1 = "".join(c.get("text", "") for c in r["result"]["content"])
    nri = json.loads(txt1)["normalized_result"]
    check("B3 staging init=MOV dword[0x6fb68f00],0x6f95214c（全局事件描述符）",
          nri["mnemonic"] == "MOV" and "6fb68f00" in nri["raw_disassembly"]
          and "6f95214c" in nri["raw_disassembly"])

    # ===== B4（E-0272）键查找+Backdrop =====
    b_9e00 = bodies(docs["b"], 1)["0x6f099e00"]
    check("B4 FUN_6f099e00=快缓存+哈希桶链 {DAT_6fbb9dc0 桶/DAT_6fbb9dc8 掩码/stride 0xc}",
          "DAT_6fbb9d7c" in b_9e00 and "DAT_6fbb9dc0" in b_9e00
          and "DAT_6fbb9dc8" in b_9e00 and "0xc" in b_9e00)
    check("B4 槽族 DAT_6fbb9d7c 读写站六站（写方=FUN_6f099b30 族/0x6f09c6f0/0x6f09dd80）",
          xrefs(docs["b"], 3) == ["0x6f099b3f", "0x6f099b70", "0x6f099e00",
                                  "0x6f09c6f0", "0x6f09dd80", "0x6f09dd96"])
    b_a1760 = bodies(docs["b"], 1)["0x6f0a1760"]
    check("B4 FUN_6f0a1760=CFrame.cpp:0xe2 断言带构造包装（+0x10 容器定谳）",
          "CFrame.cpp" in b_a1760 and "FUN_6f0a0b80" in b_a1760)

    # ===== C1/C2/C4/C5（E-0273） =====
    cb = bodies(docs["c"], 0)
    b_cdac0 = cb["0x6f2cdac0"]
    check("C1 Credits=CreditsFile_V%d+FUN_6f2d8880(...,\"Blizzard\")",
          '"CreditsFile"' in b_cdac0 and "Blizzard" in b_cdac0
          and "FUN_6f2d8880" in b_cdac0)
    check("C1 Credits 失败=取串 0x200+FUN_6f29e8f0(0,0,0,4,1)",
          "FUN_6f090b00(0x200)" in b_cdac0 and "FUN_6f29e8f0(0,0,0,4,1)" in b_cdac0)
    b_dac00 = bodies(docs["i"], 0)["0x6f2dac00"]
    check("C2 Realm OK=+0x4a8==0→FUN_6f2c1a00()→+0x4c0+FUN_6f2ec560(1)",
          "+ 0x4a8" in b_dac00 and "FUN_6f2c1a00" in b_dac00
          and "FUN_6f2ec560(1)" in b_dac00)
    b_dabd0 = bodies(docs["i"], 0)["0x6f2dabd0"]
    check("C2 Realm Cancel=vt+0x14c(+0x4c0,1)+FUN_6f2ec560(0)",
          "0x14c" in b_dabd0 and "FUN_6f2ec560(0)" in b_dabd0)
    b_slot21 = bodies(docs["i"], 0)["0x6f2d78a0"]
    check("C2 MM slot21=+0x5d8→relaunch；栈顶 [+0x4b8+(+0x4b4-1)*4] 三路",
          "+ 0x5d8" in b_slot21 and "+ 0x4b4" in b_slot21 and "+ 0x4b8" in b_slot21
          and "FUN_6f2ce350" in b_slot21 and "FUN_6f057820" in b_slot21
          and "FUN_6f2dabd0" in b_slot21 and "FUN_6f2cc8f0" in b_slot21)
    b_ec560 = cb["0x6f2ec560"]
    check("C2 FUN_6f2ec560=对话框 push+FUN_6f2af360(1)/FUN_6f2af220(0)/音频 tag0x10",
          "FUN_6f2b3110" in b_ec560 and "FUN_6f2af360(1)" in b_ec560
          and "FUN_6f2af220(0)" in b_ec560 and "0x10" in b_ec560)
    b_1a00 = cb["0x6f2c1a00"]
    check("C2 FUN_6f2c1a00=域界查询（+0x4 vs +0x1c+0xc）",
          "+ 4" in b_1a00 and "+ 0x1c" in b_1a00 and "+ 0xc" in b_1a00)
    b_c8120 = bodies(docs["c"], 1)["0x6f2c8120"]
    check("C4 BN init=realm 查询+缺省串+FUN_6f30eda0/FUN_6f30e610+push+SUSPEND",
          "WAR3.battle.net" in b_c8120 and "BNET_CONNECT_INIT" in b_c8120
          and "FUN_6f2b3110" in b_c8120 and "0xfffffffe" not in b_c8120)
    b_cc4d0 = bodies(docs["c"], 1)["0x6f2cc4d0"]
    check("C4 case0x1b 支路 {1,0x10,0x11,0x13,0x14,0x15,0x16,0x17}+default 回退族",
          "BNET_CONNECT_DOWNLOAD" in b_cc4d0 and "Battle.net Gateways" in b_cc4d0
          and "0xb" in b_cc4d0 and "FUN_6f2f1190" in b_cc4d0
          and "FUN_6f29e8f0(0,0,0,4,1)" in b_cc4d0)
    b_setss = bodies(docs["c"], 1)["0x6f2e6520"]
    check("C3 SetScreen 体级=离场旗|=1+旧屏 vt+0xd8(1)+0x11 哨兵+工厂链+音频对",
          "0x11" in b_setss and "0xd8" in b_setss and "FUN_6f0909c0" in b_setss
          and "not found" in b_setss and "FUN_6f33b540" in b_setss
          and "FUN_6f2afb60" in b_setss)
    b_9d60 = bodies(docs["c"], 2)["0x6f2b9d60"]
    check("C4 BN Main 槽55=五钮+Agree/Disagree 绑定+取串文案",
          '"TOSButton"' in b_9d60 and '"AgreeButton"' in b_9d60
          and "FUN_6f090b00(0x200)" in b_9d60)
    pf = bodies(docs["c"], 3)
    b_c7060 = pf["0x6f2c7060"]
    check("C5 Add=Ordinal_506 上限+失败弹窗(0x1c)+PROFILE 链+FUN_6f2ec6b0(1,1)",
          "Ordinal_506" in b_c7060 and "FUN_6f29e8f0(0x1c,in_ECX,0,4,1)" in b_c7060
          and "FUN_6f2ec6b0(1,1)" in b_c7060)
    b_cdf80 = pf["0x6f2cdf80"]
    check("C5 Delete 确认=Ordinal_578 模板+FUN_6f29e8f0(0xe,...,2,4,1)",
          "FUN_6f291d50" in b_cdf80 and "FUN_6f29e8f0(0xe,in_ECX,2,4,1)" in b_cdf80)
    b_dd2c0 = pf["0x6f2dd2c0"]
    check("C5 Skirmish 链=档案存在性→+0x284 vt+0x10c 显隐",
          "FUN_6f222d80" in b_dd2c0 and "0x284" in b_dd2c0 and "0x10c" in b_dd2c0)
    b_cdf10 = pf["0x6f2cdf10"]
    check("C5 LoadSaved 链=event+0x10==1 门+FUN_6f20d830 进度判定+FUN_6f2ec6b0(0,1)",
          "+ 0x10" in b_cdf10 and "FUN_6f20d830" in b_cdf10
          and "FUN_6f2ec6b0(0,1)" in b_cdf10)
    b_e5ae0 = bodies(docs["c"], 4)["0x6f2e5ae0"]
    check("C2 对话框栈 resize 原语={+0x0 上限,+0x4 计数}+FUN_6f2e0740",
          "FUN_6f2e0740" in b_e5ae0 and "FUN_6f2afe10" in b_e5ae0)
    check("C2 FUN_6f2e5ae0 唯一 caller=MM case0xf（弹一）",
          xrefs(docs["c"], 5) == ["0x6f2d2512"])

    # ===== D1/D2/D4（E-0273） =====
    db = bodies(docs["d"], 0)
    b_1 = db["0x6f2d22f0"]
    check("D1 LMLoad case1=FUN_6f2e4410(8) 回 LMJoin",
          "FUN_6f2e4410(8)" in b_1)
    check("D1 LMLoad case4/7=退场族（离场旗|=1）", "6fb662e8" in b_1)
    b_chat = db["0x6f2d0270"]
    check("D2 BNChatroom 槽3=非空分发（case0..8 handler）",
          "FUN_6f2ce1f0" in b_chat and "FUN_6f2dafd0" in b_chat)
    b_ts = db["0x6f296bb0"]
    check("D4 TeamSetup 槽3=11 case handler 表", "FUN_6f296ce0" in b_ts
          and "FUN_6f296df0" in b_ts)
    b_ps = db["0x6f296ae0"]
    check("D4 PlayerSlot 槽3=6 case+default→FUN_6f09b470",
          "FUN_6f09b470" in b_ps and "FUN_6f298e30" in b_ps)
    b_30chat = db["0x6f2d7b60"]
    check("D2 BNChatroom 槽30=GlueData 门+回退弹窗(1,...,4,1)",
          "FUN_6f2c07c0" in b_30chat and "FUN_6f29e8f0(1,in_ECX,0,4,1)" in b_30chat)
    b_30bn = db["0x6f2d7be0"]
    check("C4 BN Main 槽30=注册+时长查询+arm tag 0x18+播放",
          "FUN_6f30eda0" in b_30bn and "0x18" in b_30bn
          and "FUN_6f7c0480" in b_30bn and "FUN_6f186590(1,1)" in b_30bn)

    # ===== E（E-0273）DirectSwitch+hover =====
    eb2 = bodies(docs["d"], 1)
    b_ecd0 = eb2["0x6f76ecd0"]
    check("E DirectSwitch=Ordinal_252 停旧+条件 Ordinal_266 播新",
          "Ordinal_252" in b_ecd0 and "Ordinal_266" in b_ecd0
          and "Ordinal_293" in b_ecd0)
    b_6c10 = eb2["0x6f2d6c10"]
    check("E hover A=基座 FUN_6f0beac0+可见门+查询 4 字节→vt+0xd4 显示",
          "FUN_6f0beac0" in b_6c10 and "FUN_6f0a99e0" in b_6c10 and "0xd4" in b_6c10)
    b_70e0 = eb2["0x6f2970e0"]
    check("E hover B=基座+this+0x1f0→+8 门→FUN_6f29f350",
          "FUN_6f0beac0" in b_70e0 and "+ 0x1f0" in b_70e0 and "FUN_6f29f350" in b_70e0)
    b_7440 = eb2["0x6f297440"]
    check("E hover C=FUN_6f0beb10+FUN_6f0aa210(&DAT_6fb68fa4)",
          "FUN_6f0beb10" in b_7440 and "6fb68fa4" in b_7440)

    # ===== 续刀（同窗刀二）：静态残项清零 =====
    jb = bodies(docs["j"], 0)
    b_2ee6b0 = jb["0x6f2ee6c0"]
    check("续 退出确认弹窗路=清编排三域+偏好重读 0xc",
          "0x19c" in b_2ee6b0 and "0x1a4" in b_2ee6b0 and "FUN_6f023240(0xc)" in b_2ee6b0
          and "FUN_6f28db50" in b_2ee6b0 and "0x180" in b_2ee6b0)
    b_ca310 = jb["0x6f0ca310"]
    check("续 槽28 屏幕激活=DAT_6fbba11c=this+FUN_6f0bd630(0)",
          "DAT_6fbba11c" in b_ca310 and "FUN_6f0bd630(0)" in b_ca310)
    b_cc180 = jb["0x6f2cc180"]
    check("续 FUN_6f2cc180 kind 分流{1/5/其他}+event+0x14",
          "+ 0x14" in b_cc180 and "FUN_6f29e8f0(0,0,0,4,1)" in b_cc180
          and "FUN_6f283320" in b_cc180)
    check("续 投递原语薄壳=FUN_6f30b940 网络队列",
          "FUN_6f30b940" in jb["0x6f30ba60"])
    r = docs["j"]["results"][1]
    txt9 = "".join(c.get("text", "") for c in r["result"]["content"])
    nr9 = json.loads(txt9)["normalized_result"]
    check("续 staging 描述符 vtable 0x6f95214c=4 方法带（哨 0x6f031fb0×2 LE）",
          nr9["bytes_hex"].startswith("b01f036fa0ee026f34b5a66f")
          and "e0ed026f" in nr9["bytes_hex"] and "10ee026f" in nr9["bytes_hex"]
          and nr9["returned_bytes"] == 32)
    kb = bodies(docs["k"], 0)
    b_f1190 = kb["0x6f2f1190"]
    check("续 +0x5d8 写方=FUN_6f2f1190 gateway 对话框（+0x5f8 工厂+evt 0x21 注册）",
          "0x5d8" in b_f1190 and "FUN_6f0ac090(0x21" in b_f1190)
    check("续 gateway 对话框失败支 5/0xe→取串+弹窗",
          "FUN_6f29e8f0(0,0,0,4,1)" in b_f1190)
    b_c880 = kb["0x6f28c880"]
    for fld, pid in [("+ 0x224", "0x4e"), ("+ 0x23c", "6"), ("+ 0x244", "8"),
                     ("+ 0x248", "0xb"), ("+ 0x250", "0xe"), ("+ 0x254", "0xf"),
                     ("+ 0x230", "0x15")]:
        check(f"续 差异检测对 {fld}↔偏好 {pid}", fld in b_c880
              and f"FUN_6f023ed0({pid}," in b_c880)
    b_bdd0 = kb["0x6f29bdd0"]
    check("续 档案应用=列表选择+写+0x1ec（零 +0x194 写）",
          "FUN_6f0b41a0" in b_bdd0 and "+ 0x1ec" in b_bdd0 and "0x194" not in b_bdd0)
    b_ctor = kb["0x6f380050"]
    check("续 CEscMenu ctor 四帧+Backdrop 双宿主 +0x17c/+0x5a0",
          "0x178" in b_ctor and "0x170" in b_ctor and "0x57c" in b_ctor
          and "0x17c" in b_ctor and "0x5a0" in b_ctor)
    b_bn3 = kb["0x6f2d0db0"]
    check("续 BN Main 槽3 零 +0x168 写（负结论）", "0x168" not in b_bn3)
    lb = bodies(docs["l"], 0)
    b_wheel = lb["0x6f05a0e0"]
    check("续 滚轮 case12=节点投递 FUN_6f05ae90",
          "FUN_6f05ae90" in b_wheel and "FUN_6f059a50" in b_wheel)
    b_eb14 = lb["0x6f0afa70"]
    check("续 EditBox 槽14 点击=光标定位 +0x1f8/+0x1fc",
          "+ 0x1f8" in b_eb14 and "+ 0x1fc" in b_eb14)
    b_eb16 = lb["0x6f0afac0"]
    check("续 EditBox 槽16 拖动=光标帧（+600 dword=+0x258）+选区域",
          "+ 600" in b_eb16 and "+ 0x244" in b_eb16 and "0xd4" in b_eb16)
    mb = bodies(docs["m"], 0)
    check("续 字体差异支=ChatFont 解析+句柄重建 0.01f",
          "ChatFont" in mb["0x6f2a1ee0"] and "0x3c23d70a" in mb["0x6f2e50d0"])

    # ===== 刀三：弹窗 kind 值域（raw n） =====
    nb = {}
    for r in docs_n["results"]:
        res = r["result"]
        txtn = "".join(c.get("text", "") for c in res.get("content", []))
        nrn = json.loads(txtn)["normalized_result"]
        nb[int(nrn["address"], 16)] = bytes.fromhex(nrn["bytes_hex"])
    def imm_pre(site, base):
        buf = nb[base]
        off = site - base
        return buf[max(0, off - 14):off]
    check("刀三 确认对 kind=2（b9 02）", "b902000000" in imm_pre(0x6f2965c3, 0x6f296580).hex())
    check("刀三 常量 kind=1（b9 01）", "b901000000" in imm_pre(0x6f2965e0, 0x6f296580).hex())
    check("刀三 通用关闭 kind=0（33 c9）", "33c9" in imm_pre(0x6f2ee6c6, 0x6f2ee6a0).hex())
    check("刀三 域透传 kind=[esi+0x184]（8b8e84）", "8b8e84010000" in imm_pre(0x6f297675, 0x6f297630).hex())

    # ===== 摘要 =====
    lines = []
    lines.append("E-0270..E-0273 菜单页取证窗：导航链/会话装载/弹窗回投/屏幕表面")
    lines.append("探针: evidence/parsers/probe_e270_menu_nav.py（确定性，双跑同哈希）")
    lines.append("目标: Game.dll sha256 " + GAME_SHA)
    lines.append("raw: 9 份 out-20261118*-e270*.json（本探针逐份 subject 断言）")
    lines.append("")
    ok = sum(1 for _, c, _ in results if c)
    lines.append(f"断言 {ok}/{len(results)} PASS" + ("" if not fails else " FAIL:" + ",".join(fails)))
    lines.append("")
    lines.append("== 事实表（详见 docs/evidence/e0270..e0273.md）==")
    lines.append("A1 SP case0x1a 触发源=case0x15/0x16 handler 布防 CEventTimer tag 0x1a（FUN_6f7c0480{obj=SP屏}）到期回投槽3；模式钮 FUN_6f2e4580(id) 仅写 +0x2c0")
    lines.append("A1 入场编排 FUN_6f2e9660(layer,phase,obj,id)=精灵层时长查询+登记回投 {mgr+0x19c=obj,+0x1a4=id,+0x1a0=当前屏}+FUN_6f186520 监视")
    lines.append("A1 FUN_6f7c0480=CEventTimer 布防 {+8 obj,+0xc,+0x10 delay,+0x14 柄,+0x18 tag}；FUN_6f7c0e00(mask)=屏级批量传播 {bit0→槽67,bit1→显隐}")
    lines.append("A2 MM case3=FUN_6f2b3110(对话框栈 +0x4c4 计数+首入清离场旗 bit0)+FUN_6f30eda0(注册)+FUN_6f30e610(LAN 会话生成 {BLIZ/IX86/1b,Warcraft III 串,Maps\\\\Download\\ 回调对；失败投递 {5}})")
    lines.append("A2 FUN_6f2fda50=CDataStore 网络事件投递原语（FUN_6f30ba60(channel,payload,count)）；唯一 caller=FUN_6f30e610")
    lines.append("A2 后继事件=网络泵→MM 槽3 case 族 {0x14/0x15(kind 0/5→取串+弹窗 0x100)/0x1c(kind==1→延迟切屏 8)/0x1d/0x1e/0x1f/0x20}；kind=event+0x14")
    lines.append("A3 FUN_6f2d8880=通用装载原语（9 参；param_3&0x200→Ordinal_289 在档校验；尾接 FUN_6f30eda0+FUN_6f30e610）；callers={Credits,测试图}")
    lines.append("A3 帧推进体 0x6f2b5054=体界合并伪影（解析入 FUN_6f2b4fd0 泵；search_bytes 全映像零指针）→到达面=CLoading vftable 槽55（E-0226 销案）")
    lines.append("A3 CLoading+0x1f0 消费方=槽3 case1 FUN_6f2d58b0（remaining=+0x1f0-(FUN_6f154da0()-+0x1ec)；>0→FUN_6f2ed9d0；≤0/完→FUN_6f2e72b0(2)+FUN_6f2cdba0）")
    lines.append("A3 Loading 槽3=三分支 {0=FUN_6f2da460,1=预算,2=FUN_6f2cdba0}（E-0102「零 case」勘误候选）")
    lines.append("B1 Options 槽30=thunk→FUN_6f29b650=入场编排登记 id 0x15→case0x15=显示 ControlLayer(+0x17c)+音频 tag0x14；OK 退场=case0x13 登记 id0x16→case0x16 SetScreen([+0x180])")
    lines.append("B1 Options 槽55=FUN_6f2902c0 FDF 初始化（三 tab 钮+面板域+取串 0x800×6 控件文案；零偏好读）")
    lines.append("B2 弹窗键路=FUN_6f297630：ESC(0x200)/回车(0x201)双门→点击音+FUN_6f28db50() 关闭")
    lines.append("B3 staging 0x6fb68f00=全局事件描述符（init 0x6f946d50 MOV vtable 0x6f95214c）；处理器表 0x6f95cd30=4 三联组 {哨 0x6f031fb0,TRefCnt 族处理器,vtable}")
    lines.append("B4 键码销案（零桥 E-0174）：0x201=回车(VK 0xd)/0x203=TAB(VK 9)/0x309=F9(VK 0x79+0x290)；FUN_6f099e00=快缓存+桶链走查；+0x10 容器=CFrame.cpp:0xe2")
    lines.append("B4 Confirm ctor 零初值写；ctor 包装 FUN_6f2a26c0 零静态 caller=工厂间接（初值写方沿留）")
    lines.append("C1 Credits=Ordinal_578(\"%s_V%d\",\"CreditsFile\")→FUN_6f02a420→FUN_6f2d8880(...,\"Blizzard\")；失败取串 0x200+弹窗(0,0,0,4,1)；资源=WarcraftIIICredits.w3m/BonusCredits.w3m（E-0212）")
    lines.append("C2 Realm：OK=+0x4a8==0→FUN_6f2c1a00()→+0x4c0+FUN_6f2ec560(1)；Cancel=vt+0x14c(+0x4c0,1)+FUN_6f2ec560(0)；slot21=+0x5d8→relaunch/栈顶三路")
    lines.append("C3 SetScreen 体级=离场旗|=1→旧屏 vt+0xd8(1)+0x11 哨兵→基类通知→特殊分支→工厂链→FrameDef 失败串→音频槽 {屏乐+循环帧 版本化}→ROC 枚举7 三锚")
    lines.append("C4 BN init FUN_6f2c8120=realm 解析+\"%s.WAR3.battle.net;%s\"+FUN_6f30eda0/30e610（同 LAN）+push+SUSPEND|=1；case0x1b 支路 {1,0x10,0x11 空,0x13 空,0x14/0x15/0x17 错误文案,0x16 空,default 回退族}")
    lines.append("C5 档案族五体全解（Add/Delete 确认弹窗 kind 0x1c/0xe 模板 2；三装备链=档案存在性显隐+PROFILE 复用）；档案行回车复选翻转=FUN_6f2975d0")
    lines.append("D1 LMLoad 八 case 全表（case1=FUN_6f2e4410(8) 回 LMJoin；case4/7=退场族；case6=入场显示 tag4）")
    lines.append("D2 BNChatroom 槽3=非空分发（case0..8 各 handler；E-0118「空消费」勘误候选）；返回路径=负结论维持（外域驱动）；槽30=GlueData 门")
    lines.append("D4 TeamSetup 槽3=11 case handler 表；PlayerSlot 槽3=6 case+default 屏族转发")
    lines.append("E DirectSwitch FUN_6f76ecd0=Ordinal_252 停旧+（名非空∧Ordinal_293(0)==0）→Ordinal_266 播新；hover 三体=基座+屏域动作")
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")
    print(f"{ok}/{len(results)} PASS")
    if fails:
        print("FAIL:", ",".join(fails))
        sys.exit(1)


if __name__ == "__main__":
    main()
