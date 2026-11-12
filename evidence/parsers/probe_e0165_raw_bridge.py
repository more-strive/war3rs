# probe_e0165_raw_bridge.py v1 — E-0165 REA raw 桥接解析（4 份新 raw：e0165a/b/c/d）
# 任务：
#   ① 逐调用 subject 钉 Game.dll sha256 e04d1716…（REA 纪律：逐份断言）；
#   ② 成功/失败清点（a=41 调用 38 得+3 invalid_input；b=3 调用 1 得+2 invalid_input；c/d 全得）；
#   ③ B1 CGameSaveSplashDialog 面关键体摘录（ctor/dtor/slot55/CDialog 基构造/共享槽3 链/分配包装/CGameUI ctor 锚）；
#   ④ B2 CLoading 6KB 体残段补刀体分类（近战分支/自定义分支/头尾组/槽11 进度链/玩家槽数组带）；
#   ⑤ FUN_6f2bd430 body 事实（procedure_info：6057B 尺寸钉死）。
# 用法: python -X utf8 probe_e0165_raw_bridge.py <repo根> <输出摘要.txt>
import hashlib
import json
import os
import sys

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else r"evidence\summaries\e0165-raw-bridge.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("a", os.path.join(REPO, "evidence", "raw", "out-20261112014546-e0165-a-splash-loading-09pi.json")),
    ("b", os.path.join(REPO, "evidence", "raw", "out-20261112014642-e0165-b-playerslot-fix-inna.json")),
    ("c", os.path.join(REPO, "evidence", "raw", "out-20261112014903-e0165-c-splash-show-hu4k.json")),
    ("d", os.path.join(REPO, "evidence", "raw", "out-20261112015142-e0165-d-uiregistry-qloj.json")),
]

L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)


def parse(path):
    raw = json.load(open(path, encoding="utf-8"))
    out = []
    for r in raw["results"]:
        proc = str(r["call"].get("args", {}).get("procedure", "")).lower()
        tool = r["call"]["tool"]
        obj = r.get("result")
        if isinstance(obj, str):
            obj = json.loads(obj)
        sc = obj.get("structuredContent", {}) if isinstance(obj, dict) else {}
        ev = sc.get("evidence_id", "?")
        subj = sc.get("subject", {}) or {}
        sha_ok = subj.get("digest", {}).get("sha256") == GAME_SHA
        nr = sc.get("normalized_result")
        err = None
        if nr is None or (isinstance(nr, str) and not nr.strip()):
            txt = json.dumps(sc)
            err = "invalid_input" if "invalid_request" in txt else "empty"
            nr = None
        elif isinstance(nr, str):
            nr = nr  # 伪码或 JSON 文本
        out.append({"tool": tool, "proc": proc, "sha_ok": sha_ok, "ev": ev, "nr": nr, "err": err})
    return out


def body_of(results, proc):
    for x in results:
        if x["proc"] == proc and x["nr"]:
            return x["nr"]
    return None


def compact(nr, keep=None):
    lines = [l.rstrip() for l in nr.splitlines()]
    out = []
    for l in lines:
        if l.strip() == "" and out and out[-1] == "":
            continue
        out.append(l)
    return "\n".join(out)


A("# E-0165 REA raw 桥接解析（probe_e0165_raw_bridge.py v1；共享桥 game127 热桥 Ghidra 12.1.4，driver 8644）")
A("目标: Game.dll sha256 %s" % GAME_SHA)
allres = {}
for tag, path in RAWS:
    sha = hashlib.sha256(open(path, "rb").read()).hexdigest()
    res = parse(path)
    allres[tag] = res
    ok = sum(1 for x in res if x["nr"])
    bad = [x for x in res if not x["nr"]]
    A("")
    A("== raw %s: %s（%d 调用，得 %d / 失 %d；sha256 %s）" % (tag, os.path.basename(path), len(res), ok, len(bad), sha))
    A("   subject 钉哈希（成功调用逐份）match=%s（失败调用无 structuredContent，按失败清点）" % all(x["sha_ok"] for x in res if x["nr"]))
    ck(all(x["sha_ok"] for x in res if x["nr"]), "raw %s 成功调用 subject 逐份钉 Game.dll" % tag)
    for x in bad:
        A("   失败: %s %s -> %s" % (x["tool"], x["proc"], x["err"]))
A("")

# ── B1 关键体 ──
A("== ③ B1 CGameSaveSplashDialog 关键体（伪码摘录，raw a/c/d） ==")
a = allres["a"]
ctor = body_of(a, "0x6f380940")
ck(ctor and "CGameSaveSplashDialog::vftable" in ctor, "ctor 体含 RTTI 符号名")
A("--- ctor FUN_6f380940 ---")
A(compact(ctor))
A("--- dtor(槽1) FUN_6f38a3f0 ---")
A(compact(body_of(a, "0x6f38a3f0")))
A("--- 槽55 FUN_6f395a50（GameSaveSplashText 绑定，唯一子帧） ---")
A(compact(body_of(a, "0x6f395a50")))
A("--- CDialog 基构造 FUN_6f0abdc0（Ordinal_401(0x1dc,\"CDialog.cpp\",0x10)+FUN_6f0a4700 内容对象 this+0x168） ---")
A(compact(body_of(a, "0x6f0abdc0")))
A("--- 共享槽3 FUN_6f0ac020（0x40120064/0x40120065 二分支） ---")
A(compact(body_of(a, "0x6f0ac020")))
A("--- FUN_6f0abfc0（0x40120064 路：虚调槽58→FUN_6f0566d0 查→全局 0x6fb663a4/0x6fb663ac 落值→槽4 fire 合成事件对象 0x6fb6639c） ---")
A(compact(body_of(a, "0x6f0abfc0")))
A("--- FUN_6f0abf80（0x40120065 路：对称，虚调槽57） ---")
A(compact(body_of(a, "0x6f0abf80")))
A("--- 分配包装 FUN_6f348310（Ordinal_401(0x170,…ui\\CGameSaveSplashDialog.h,0x1b)+ctor(p3=11000)） ---")
A(compact(body_of(a, "0x6f348368")))
A("--- CDialog 族默认扩展对槽57/58（FUN_6f0ac000/FUN_6f0ac010，双空体；splash 未覆写直用） ---")
A(compact(body_of(allres["c"], "0x6f0ac000")))
A(compact(body_of(allres["c"], "0x6f0ac010")))
A("--- CGameUI ctor FUN_6f349fa0 锚（6120B；表引用 0x6f34a2f6/0x6f34a315；Ordinal_401(0x668,\"CGameUI.cpp\",0x120)；DAT_6fbe6350=单例全局；callers=[0x6f34f3a0]） ---")
cu = body_of(allres["d"], "0x6f34a2f6")
ck(cu and "CGameUI::vftable" in cu and "CGameUI.cpp" in cu, "CGameUI ctor 体锚在场")
cu_info = None
for x in allres["d"]:
    if x["tool"] == "procedure_info":
        cu_info = x
ck(cu_info is not None and cu_info["nr"], "CGameUI info 在场")
if cu_info and cu_info["nr"]:
    j = cu_info["nr"] if isinstance(cu_info["nr"], dict) else json.loads(cu_info["nr"])
    A("procedure_info: entry=%s length=%s blocks=%s" % (j["entrypoint"], j["length"], j["basicblock_count"]))
callers_d = None
for x in allres["d"]:
    if x["tool"] == "procedure_callers" and x["nr"]:
        v = x["nr"]
        callers_d = json.loads(v) if isinstance(v, str) else v
ck(callers_d == ["0x6f34f3a0"], "CGameUI ctor 唯一 caller=0x6f34f3a0")
A("CGameUI ctor callers=%s" % callers_d)
A("")

# ── B2 体分类 ──
A("== ④ B2 CLoading 槽55 6KB 体残段补刀体分类（raw a/b） ==")
CLASSIFY = [
    ("0x6f2e72b0", "装载态 setter+0x168 写方（switch p：0/1 → 0x80 弹窗+音频 FUN_6f18ed70/6f186590 分支；+0x168 即槽14/20/21/27 装载态门字段）"),
    ("0x6f30da70", "近战图面数据拷贝体（全局 0x304 步长记录 ×EDX 索引，计数 +0x278 门，拷 0x2e dword 自 +0x13c——图名/类型文本源）"),
    ("0x6f1c3330", "槽位对象取值器 `*(this+0x58+i*4)`（固定槽数组；被 6f2bd430/6f2eb0a0 共用）"),
    ("0x6f294f60", "装载准备体（FUN_6f1bb730 清零+FUN_6f76e060 会话再查+FUN_6f76e450+FUN_6f29c760+FUN_6f04f1a0 释放）"),
    ("0x6f2eb0a0", "玩家槽数组带构造体（玩家清点 FUN_6f1c8400/槽清点 FUN_6f1c3330 0..0xc/观察者 FUN_6f039860/+0x270==1；FUN_6f090b00(0x20) 弹窗；旧数组释放；FUN_6f2df750 扩容 count+0xc；逐槽构造——CLoadingPlayerSlot ctor FUN_6f2a7bb0）"),
    ("0x6f2e1bb0", "薄尾 FUN_6f30eda0(this,0)（通道通知族，E-0126 VR case5 同族）"),
    ("0x6f0999d0", "文本度量解析对 A（+0x34 float 优先→+0x30→+0x20 父链递归→FUN_6f175f10 回退+FUN_6f78a2d0）"),
    ("0x6f0999b0", "文本度量解析对 B（父链 +0x20 走查取 +0x30→FUN_6f175f00 回退）"),
    ("0x6f2a23d0", "折行文本度量（FUN_6f7712e0/6f17fda0 字体度量；行布局 local[32]；0.15f 行宽参数）"),
    ("0x6f701e00", "存档文件槽格式化体（Ordinal_578(fmt,&DAT_6f986298,idx)+FUN_6f701fb0(0/2) 槽查询+0x104 缓冲——Save\\ 编号族，与 CSaveGame 会话文件落点相邻）"),
    ("0x6f0a3300", "首 sprite 柄 getter（this+0x174!=0 → **(this+0x178)——E-0134 HSPRITEBASE 数组锚）"),
    ("0x6f186820", "sprite 构造带（+0x35/+0x36 字节×0x1c 步长数组+0x1000000 位旗标——自定义装载屏模型/贴图安装，E-0134/E-0156 双池族）"),
    ("0x6f154da0", "GetTickCount 秒换算（→this+0x1ec 装载起始时刻）"),
    ("0x6f1bb730", "对象清零体（+0x408..+0x43c 14 dword+0x3850/+0x3879；0x6f1bb 带=CSaveGame 邻域，E-0126 case2 同带）"),
    ("0x6f12a660", "预载链尾组（FUN_6f1288d0(0)+6f126ab0+6f126a30+DAT_6fbc6b24=0x10+6f1289f0(0)+6f1972f0+6f049700）"),
    ("0x6f76f250", "音频注销对（FUN_6f771060()[0x820]=this / FUN_6f770fe0()[0xf0]=this 两单例摘除）"),
    ("0x6f2e7960", "槽11 每帧玩家槽就绪消费体（+0x1e4==0 门；+0x1cc 游标 < +0x1d4 计数：ready 字节流 +0x1d8[i] 与各槽 +0x178 id 匹配→FUN_6f2e8b10(1) 就绪高亮）"),
    ("0x6f30f170", "槽11 预载薄派发（FUN_6f04efb0()+FUN_6f0579b0()；两内层体未取）"),
    ("0x6f2a7bc4", "CLoadingPlayerSlot ctor FUN_6f2a7bb0（CFrame 基 FUN_6f0a0b80(p,0,0)+双写 CLoadingPlayerSlot::vftable）"),
    ("0x6f2ab678", "CLoading 删除析构 FUN_6f2ab620（+0x1d8 tag 'E_' 与 +0x1c4 tag '.PAVCLoadingPlayerSlot@@' 释放+FUN_6f7c02e0 计时器注销+基析构）"),
    ("0x6f2ad1f2", "持有者删除析构 FUN_6f2ad1e0（[this+8] 数组 tag 释放+条件 delete this）"),
    ("0x6f2b119f", "持有者清空体 FUN_6f2b1190（[this+8] 释放+0/+4/+8 三字段清零）"),
    ("0x6f2df767", "数组扩容原语 FUN_6f2df750（Ordinal_405 realloc 尝试→Ordinal_401 分配回退→min(old,new) 拷贝→Ordinal_403 释放旧；三 tag 位点同函数）"),
    ("0x6f2c5c80", "0x6f2c 带聊天行格式化体（Ordinal_578 \"(%u/%u)%s\" this+0xc4/this+0xbc + \" |CFFFED312\" 色码拼接+E-0111 文法族；原拟「槽数组消费候选」不成立——体内无槽数组 tag）"),
    ("0x6f2eb1b9", "（同 0x6f2eb0a0 体内位点）"),
]
for proc, desc in CLASSIFY:
    nr = None
    for tag in ("a", "b"):
        nr = body_of(allres[tag], proc)
        if nr:
            break
    ck(nr is not None, "体在档 %s" % proc)
    if nr:
        A("  %s  %dB伪码  %s" % (proc, len(nr), desc))
c680 = body_of(allres["b"], "0x6f2c5c80")
ck(c680 and "(%u/%u)%s" in c680 and "CFFFED312" in c680, "0x6f2c5c80=聊天行格式化体（(%u/%u)+色码）")
ck(c680 and "PAVCLoadingPlayerSlot" not in c680, "0x6f2c5c80 非槽数组 tag 宿主（tag 位点 0x6f2c5e11 归属未决）")
A("")
A("--- FUN_6f2c5c80（raw b，聊天行格式化：(%u/%u)%s + ' |CFFFED312' + E-0111 文法族） ---")
A(compact(c680)[:1200])
A("")

# ── ⑥ FUN_6f2bd430 双分支显隐与调用链（e64a 在档体机械复核） ──
A("== ⑥ FUN_6f2bd430 +0x1e4 双分支显隐矩阵（e64a raw 伪码机械提取；显隐=vt+0xd0 显/vt+0xd4 隐〔E-0059 槽52/53，E-0070/E-0126 同口径〕） ==")
e64a = os.path.join(REPO, "evidence", "raw", "out-20261110134412-e64a-overrides-nrdw.json")
body6 = None
for r in json.load(open(e64a, encoding="utf-8"))["results"]:
    if "6f2bd430" in str(r["call"].get("args", {}).get("procedure", "")).lower():
        obj = json.loads(r["result"]) if isinstance(r["result"], str) else r["result"]
        body6 = obj["structuredContent"]["normalized_result"]
ck(body6 is not None, "e64a 内 6f2bd430 体在档")
lines6 = body6.splitlines()
i_gate = next(i for i, l in enumerate(lines6) if "0x1e4) == 0" in l)
seg = lines6[i_gate:i_gate + 90]
i_else = next(i for i, l in enumerate(seg) if l == "        else {")  # 分支级 else（8 空格缩进；内层 else 为 10 空格）
i_close = next(i for i in range(i_else + 1, len(seg)) if seg[i] == "        }")  # 分支级闭括号（尾组之前）
if_side = [l for l in seg[:i_else] if "0xd0" in l or "0xd4" in l]
ck(if_side == ["          (**(code **)(**(int **)(in_ECX + 0x1a4) + 0xd4))();",
               "          (**(code **)(**(int **)(in_ECX + 0x194) + 0xd0))();",
               "          (**(code **)(**(int **)(in_ECX + 0x1a8) + 0xd0))();"],
   "+0x1e4==0（近战路）：隐 +0x1a4(LoadingCustomPanel) + 显 +0x194(LoadingMeleePanel) + 显 +0x1a8(MinimapImage)")
else_side = [l for l in seg[i_else:i_close] if "0xd0" in l or "0xd4" in l]
ck(else_side == ["          (**(code **)(**(int **)(in_ECX + 0x1a4) + 0xd0))();",
                 "          (**(code **)(**(int **)(in_ECX + 0x194) + 0xd4))();"],
   "+0x1e4!=0（自定义/战役装载屏路）：显 +0x1a4(CustomPanel) + 隐 +0x194(MeleePanel)")
ck("FUN_6f2eb0a0();" in body6 and "FUN_6f2e1bb0();" in body6, "近战路玩家槽构造 FUN_6f2eb0a0+通知 FUN_6f2e1bb0 在体")
ck("FUN_6f2a23d0(0x3e2ccccd" in body6, "自定义路折行度量 FUN_6f2a23d0(0.15f,…) 在体")
ck("FUN_6f186820(0);" in body6 and "FUN_6f701e00(local_9ec);" in body6, "自定义路模型安装 FUN_6f186820+档槽格式化 FUN_6f701e00 在体")
A("门写方：FUN_6f76e060(0,0,0)!=0 → (装载屏路径缓冲 local_3e24<0 且 local_3e20[0]==0) ? 0 : 1 → this+0x1e4（自定义装载屏资产在场旗标）")
A("近战路序：FUN_6f30da70 图面拷贝 → FUN_6f283400 门→uVar7 → FUN_6f1c3330(槽)+switch(*(槽+0x25c)&0xffffffbf) case{1,2,4,8} 全空块 → LoadingBackground 版本化名重注 → FUN_6f294f60 装载准备 → 窗口题 → uVar7: FUN_6f2eb0a0 玩家槽数组构造 → MinimapImage 显 → FUN_6f2e1bb0")
A("自定义路序：题/副题/正文 FUN_6f0aa130 ×2 → FUN_6f0999d0/9b0 度量对 → (+0x1a0 装载屏 Text 其 +0xb4 表 vt+0x18) 宽 getter → FUN_6f2a23d0 折行 → 三串长和×0.1+3.0 钳 300 → this+0x1f0 计时 → 路径缓冲非负 Ordinal_501 拷贝/负 FUN_6f701e00 编号档名 → LoadingBackground vt+0xe8 设自定义图 → FUN_6f0a3300 首 sprite 柄非零 → FUN_6f186820(0) 模型安装")
A("")

# ── ⑤ procedure_info 体尺寸 ──
A("== ⑤ FUN_6f2bd430 procedure_info（体尺寸钉死；对 E-0064「6,057B」记勘误候选） ==")
info = None
for x in a:
    if x["tool"] == "procedure_info" and x["proc"] == "0x6f2bd430":
        info = x
ck(info is not None and info["nr"], "info 在档")
if info and info["nr"]:
    j = info["nr"] if isinstance(info["nr"], dict) else json.loads(info["nr"])
    ck(j["length"] == 1448 and j["body"]["total_bytes"] == 1448, "Ghidra 体长=1448B（0x6f2bd430..0x6f2bd9d7 单段 43 块）")
    A("entry=%s length=%s blocks=%s range=%s..%s contiguous=%s" % (
        j["entrypoint"], j["length"], j["basicblock_count"],
        j["body"]["ranges"][0]["start"], j["body"]["ranges"][0]["end"], not j["body"]["non_contiguous"]))
    A("**勘误候选（对 E-0064 未决⑤/matrix 行「6KB」口径）**：Ghidra 函数体=1448B；E-0064 记「6,057B 大体」与伪码文本 11079 字符均不等于 6057——6057 来源不明，按 procedure_info 机械值 1448B 为准登记")
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
