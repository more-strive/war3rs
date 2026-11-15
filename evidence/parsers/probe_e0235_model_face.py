# -*- coding: utf-8 -*-
"""E-0235 MDL 模型面取证探针（probe_e0235_model_face.py）v1

输入：evidence/raw/ 下 11 份 e235* 原始输出（job-e235a..e235k）+ 三份在库 raw
（e124b/e16a/e19a——FUN_6f0a2c20/FUN_6f0a0b80/FUN_6f097050 零桥复读）。
输出：evidence/summaries/e0235-model-face.txt（确定性，双跑同哈希）。
断言：关键事实钉死（点值/调用面/分派表/错误面），失败即非零退出。
控制台打印一律 ASCII（GBK 纪律）。
"""
import json
import hashlib
import io
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0235-model-face.txt"))

FILES = {
    "a": "out-20261115083353-e235a-dispatch-wiring-n7a7.json",
    "b": "out-20261115083354-e235b-mdlhandler-hunt-unks.json",
    "c": "out-20261115083356-e235c-chunk-tags-8phx.json",
    "d": "out-20261115083400-e235d-gldraw-emitters-3xxl.json",
    "e": "out-20261115083418-e235e-proj-framerect-k6ce.json",
    "f": "out-20261115083649-e235f-mdl-parse-core-0fmg.json",
    "g": "out-20261115083650-e235g-mdldata-domain-j633.json",
    "h": "out-20261115083652-e235h-gl-thunk-hunt-tfti.json",
    "i": "out-20261115083845-e235i-section-handlers-js38.json",
    "j": "out-20261115083846-e235j-gl-emitters2-tx67.json",
    "k": "out-20261115084048-e235k-spritelayer-init-slz0.json",
    "e124b": "out-20261111090836-e124b-spriteframe-state-jhqq.json",
    "e16a": "out-20261110043938-e16a-base-ini-h2ff.json",
    "e19a": "out-20261110044355-e19a-base-ini2-o6hk.json",
}

SUBJECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = []
FAIL = []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def load_calls(key):
    d = json.load(open(os.path.join(RAW, FILES[key]), encoding="utf-8"))
    out = []
    for r in d["results"]:
        p = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"]["tool"], r["call"]["args"], p))
    return out


def nr(p):
    v = p.get("normalized_result", {})
    return v


def code_of(p):
    v = nr(p)
    if isinstance(v, str):
        return v
    return v.get("pseudocode", "") if isinstance(v, dict) else ""


def tag_ascii(dword):
    """分派比较常量 → 档内字节序 ASCII（LE 读约定，VERS/SEQS/GEOS 已验证）。"""
    b = dword.to_bytes(4, "little")
    return "".join(chr(x) for x in b)


# ── 分派表真值（FUN_6f81b330 体，22 等值臂）────────────────────────
DISPATCH = {
    0x504C4548: ("HELP", "0x6f832300"),
    0x4554494C: ("LITE", "0x6f8319f0"),
    0x42424952: ("RIBB", "0x6f83b730"),
    0x32455250: ("PRE2", "0x6f836d80"),
    0x414F4547: ("GEOA", "0x6f82dd50"),
    0x44494C43: ("CLID", "0x6f839920"),
    0x454E4F42: ("BONE", "0x6f82f6e0"),
    0x4D454E53: ("SNEM", "0x6f83cf00"),
    0x48435441: ("ATCH", "0x6f832be0"),
    0x4C444F4D: ("MODL", "0x6f8227b0"),
    0x4D455250: ("PREM", "0x6f834910"),
    0x4E415854: ("TXAN", "0x6f82a1c0"),
    0x53514553: ("SEQS", "0x6f8259b0"),
    0x534C544D: ("MTLS", "0x6f828f30"),
    0x53424C47: ("GLBS", "0x6f825940"),
    0x53444E53: ("SNDS", "0x6f83c390"),
    0x534D4143: ("CAMS", "0x6f837ce0"),
    0x534F4547: ("GEOS", "0x6f82df10"),
    0x53584554: ("TEXS", "0x6f826800"),
    0x53524556: ("VERS", "0x6f820240"),
    0x53545645: ("EVTS", "0x6f8387e0"),
    0x54564950: ("PIVT", "0x6f833050"),
}
PIVOTS = [0x504C4549, 0x4554494D, 0x42424953, 0x4D454E54, 0x53514554, 0x534C544E, 0x53584555]

lines = []
A = lines.append


def main():
    # ── ① e235a 分派接线 ─────────────────────────────────────────
    ca = load_calls("a")
    rb = [p for t, g, p in ca if t == "read_bytes"][0]
    v = nr(rb)
    check("a: PTR_FUN_6fb662ec bytes", v["bytes_hex"] == "906a186f00000000f462b66f00000000")
    check("a: read complete", v["complete"] is True)
    xr = [p for t, g, p in ca if t == "xrefs"][0]
    check("a: xrefs 3 sites", nr(xr) == ["0x6f09c6ea", "0x6f0a38ec", "0x6f0bf37e"])
    cl = [p for t, g, p in ca if t == "procedure_callers"][0]
    check("a: FUN_6f765130 callers empty (callback-registered)", nr(cl) == [])
    e390 = [code_of(p) for t, g, p in ca if t == "procedure_pseudo_code"][0]
    check("a: FUN_6f18e390 body", 'Ordinal_401(0x34,"HTOKENIZER"' in e390)
    cal390 = [nr(p) for t, g, p in ca if t == "procedure_callees"][0]

    # ── ② e235b RTTI 普查 ────────────────────────────────────────
    cb = load_calls("b")
    bytes_calls = [(g["pattern"], nr(p).get("matches", [])) for t, g, p in cb if t == "search_bytes"]
    str_hits = {}
    for t, g, p in cb:
        if t == "search_strings":
            str_hits[g["pattern"]] = nr(p)
    check("b: MDLHANDLERTYPE TD scans zero (fn-typedef, no COL)",
          all(len(m) == 0 for _, m in bytes_calls))
    check("b: MDLDATAHash trio",
          str_hits["MDLDATA"][0]["address"] == "0x6fb7ff90"
          and str_hits["MDLDATA"][1]["address"] == "0x6fb8006c"
          and str_hits["MDLDATA"][2]["address"] == "0x6fb8026c")
    tok_names = [r["value"] for r in str_hits["Tokenizer"]]
    check("b: tokenizer 5-class family",
          any("CButtonTokenizer" in x for x in tok_names)
          and any("CCursorTokenizer" in x for x in tok_names)
          and any("CMinimapTokenizer" in x for x in tok_names)
          and any("CSelectionCircleTokenizer" in x for x in tok_names))

    # ── ③ e235c chunk 标记扫描 ───────────────────────────────────
    cc = load_calls("c")
    tag_hits = {}
    for t, g, p in cc:
        tag_hits[g["pattern"]] = nr(p).get("matches", [])
    check("c: MDLX 2 text hits", {m["address"] for m in tag_hits["4d444c58"]} == {"0x6f819a9b", "0x6f81a86a"})
    text_proc = {}
    for pat, ms in tag_hits.items():
        for m in ms:
            if m.get("procedure"):
                text_proc.setdefault(m["procedure"]["address"], set()).add(pat)
    check("c: FUN_6f81b330 carries 4 tags",
          text_proc.get("0x6f81b330", set()) >= {"56455253", "4d544c53", "47454f53", "53455153"})

    # ── ④ e235d 名基 xrefs 落空（如实登记）────────────────────────
    cd = load_calls("d")
    dstat = [(g["name"], nr(p).get("status")) for t, g, p in cd]
    check("d: bare-name xrefs unresolved (3/3)", all(s == "unresolved" for _, s in dstat))

    # ── ⑤ e235e 投影+帧矩形 ──────────────────────────────────────
    ce = load_calls("e")
    proj = [code_of(p) for t, g, p in ce if t == "procedure_pseudo_code"][0]
    check("e: ortho matrix body (glOrtho form)",
          "2.0 / (param_2 - param_1)" in proj and "0xf] = 1.0" in proj)
    proj_callers = [nr(p) for t, g, p in ce if t == "procedure_callers"][0]
    check("e: FUN_6f0d30f0 callers", proj_callers == ["0x6f0d6990", "0x6f175550", "0x6f190000"])
    bd750_callers = [nr(p) for t, g, p in ce if t == "procedure_callers"][1]
    check("e: FUN_6f0bd750 callers >= 40", len(bd750_callers) >= 40)

    # ── ⑥ e235f 解析核 ───────────────────────────────────────────
    cf = load_calls("f")
    a90 = [code_of(p) for t, g, p in cf if t == "procedure_pseudo_code"][0]
    check("f: FUN_6f186a90 body (guard 0x400000)", "0x400000U" in a90)
    a90_callers = [nr(p) for t, g, p in cf if t == "procedure_callers"][0]
    check("f: FUN_6f186a90 callers 18", len(a90_callers) == 18)
    disp_callers = [nr(p) for t, g, p in cf if t == "procedure_callers"][1]
    check("f: dispatcher callers == loader head", disp_callers == ["0x6f819a80"])
    batch = [p for t, g, p in cf if t == "batch_decompile"][0]
    items = nr(batch)["items"]
    by_addr = {it["address"].lower(): it.get("pseudocode", "") for it in items}
    check("f: batch 7/7 ok", nr(batch)["succeeded"] == 7)
    head = by_addr.get("0x6f819a80", "")
    check("f: MDLX magic 0x584c444d in head", "0x584c444d" in head)
    check("f: head error strings",
          "File is not a binary model file." in head
          and "Section length was greater than bytes remaining in file." in head
          and "MDLFile overran total file size." in head)
    disp = by_addr.get("0x6f81b330", "")
    # 机械核对：22 个等值臂常量与分派目标全部出现在分派体内
    for dword, (tag, handler) in sorted(DISPATCH.items()):
        ok_hex = ("0x%x" % dword) in disp
        ok_call = handler.replace("0x6f", "FUN_6f") in disp
        check("f: dispatch %s->%s" % (tag, handler), ok_hex and ok_call)
    check("f: unknown-tag warning", "Unknown section tag found" in disp)

    # ── ⑦ e235g MDLDATA 域 ───────────────────────────────────────
    cg = load_calls("g")
    g_scans = [(g["pattern"], nr(p).get("matches", [])) for t, g, p in cg if t == "search_bytes"]
    check("g: MDLDATAHash TD scans zero (template no-vtable)",
          all(len(m) == 0 for _, m in g_scans))
    g_reads = [(g["address"], nr(p)["bytes_hex"]) for t, g, p in cg if t == "read_bytes"]
    b1 = bytes.fromhex(g_reads[0][1])
    b2 = bytes.fromhex(g_reads[1][1])
    check("g: section-name table SEQSECTION/MDLSOUNDSECTION",
          b"SEQSECTION" in b1 and b"MDLSOUNDSECTION" in b1)
    check("g: GEOSET/CGeosetColor + common ptr 0x6fa5aa9c",
          b"GEOSET" in b2 and b"CGeosetColor" in b2
          and "9caaa56f" in g_reads[0][1] and "9caaa56f" in g_reads[1][1])

    # ── ⑧ e235h GL 符号 ──────────────────────────────────────────
    ch = load_calls("h")
    procs = nr([p for t, g, p in ch if t == "search_procedures"][0])
    gl_syms = {r["value"] for r in procs if "OPENGL32" in r.get("value", "")}
    check("h: OPENGL32 EXTERNAL symbols incl draw/vertex",
          any("glDrawElements" in s for s in gl_syms)
          and any("glVertexPointer" in s for s in gl_syms))

    # ── ⑨ e235i 分节处理器批 ─────────────────────────────────────
    ci = load_calls("i")
    batches = [nr(p) for t, g, p in ci if t == "batch_decompile"]
    tot = sum(b["total"] for b in batches)
    okn = sum(b["succeeded"] for b in batches)
    i_callers = [nr(p) for t, g, p in ci if t == "procedure_callers"][0]
    check("i: 26/26 decompiles ok", tot == 26 and okn == 26)
    check("i: loader head single caller", i_callers == ["0x6f81ab30"])
    handler_bodies = {}
    for b in batches:
        for it in b["items"]:
            handler_bodies[it["address"].lower()] = it.get("pseudocode", "")
    for dword, (tag, handler) in sorted(DISPATCH.items()):
        check("i: handler body %s (%s)" % (handler, tag),
              len(handler_bodies.get(handler, "")) > 100)

    # ── ⑩ e235j GL 发射体归属 ────────────────────────────────────
    cj = load_calls("j")
    jx = {g["name"]: nr(p) for t, g, p in cj}
    check("j: glDrawElements xrefs (emit band 0x6f0f1xxx + IAT)",
          jx["OPENGL32.DLL::glDrawElements"]["xrefs"] == ["0x6f0f177d", "0x6f0f1b41", "0x6f94e4ac"])
    check("j: glVertexPointer xrefs",
          jx["OPENGL32.DLL::glVertexPointer"]["xrefs"] == ["0x6f0f139d", "0x6f0f1571", "0x6f0f1ac7", "0x6f94e49c"])
    check("j: glColorPointer xrefs",
          jx["OPENGL32.DLL::glColorPointer"]["xrefs"] == ["0x6f0f130d", "0x6f0f1aeb", "0x6f94e4b0"])
    check("j: glTexCoordPointer xrefs",
          jx["OPENGL32.DLL::glTexCoordPointer"]["xrefs"] == ["0x6f0f16fd", "0x6f0f1afe", "0x6f94e4a0"])

    # ── ⑪ e235k 精灵层初始化体 ───────────────────────────────────
    ck = load_calls("k")
    sd10 = code_of([p for t, g, p in ck if t == "procedure_pseudo_code"][0])
    check("k: layer frame rect = FUN_6f0bd750(glue+0xb4,1)",
          "FUN_6f0bd750(in_ECX + 0xb4,1)" in sd10)
    check("k: versioned name Background", '"GlueSpriteLayerBackground"' in sd10)
    check("k: install via virtual +0xe8 with FUN_6f765130",
          "FUN_6f765130" in sd10 and "+ 0xe8" in sd10)
    check("k: alpha 0x3f000000", "FUN_6f0a3930(0x3f000000)" in sd10)
    check("k: DAT_6fbe548c branch", "DAT_6fbe548c" in sd10)
    check("k: storage +400/+0x194 (Background then TopLeft)",
          "(in_ECX + 400)" in sd10 and "+ 0x194" in sd10)

    # ── ⑫ 零桥在库体（e124b/e16a/e19a）───────────────────────────
    c124 = load_calls("e124b")
    ctor = code_of([p for t, g, p in c124 if g.get("procedure") == "0x6f0a2c20"][0])
    check("z: CSpriteFrame ctor vtable+defaults",
          "CSpriteFrame::vftable" in ctor and "0x3f800000" in ctor and "0x3f000000" in ctor)
    c16 = load_calls("e16a")
    cframe = code_of([p for t, g, p in c16 if g.get("procedure") == "0x6f0a0b80"][0])
    check("z: CFrame ctor CLayer chain", "CFrame::vftable" in cframe and "FUN_6f097050" in cframe)
    c19 = load_calls("e19a")
    clayer = code_of([p for t, g, p in c19 if g.get("procedure") == "0x6f097050"][0])
    check("z: CLayer ctor", "CLayer::vftable" in clayer)

    # ── 摘要落盘（确定性）────────────────────────────────────────
    A("E-0235 MDL 模型面取证摘要（probe v1，双跑同哈希）")
    A("目标: Game.dll sha256=" + SUBJECT_SHA)
    A("")
    A("## ① 分派接线（e235a）")
    A("PTR_FUN_6fb662ec[0..1] = 0x6f186a90 / 0x6fb662f4（read_bytes 16B 直读）")
    A("回调表消费点 xrefs = 0x6f09c6ea / 0x6f0a38ec（槽58 体+0xDC）/ 0x6f0bf37e")
    A("FUN_6f765130 callers=[]（函数指针注册形，非直呼）")
    A("FUN_6f18e390=槽58 tokenizer 分配链（0x34B HTOKENIZER→FUN_6f18d180 ctor→*(obj+8)=Ordinal_507()）")
    A("callees=" + ",".join(cal390))
    A("")
    A("## ② RTTI 普查（e235b/e235g）")
    A("MDLHANDLERTYPE 双模板=函数指针 typedef type-info（TD 地址 byte 扫零命中=无 COL/vtable）")
    A("MDLDATAHash 族 RTTI: .?AUMDLDATAHash@@@0x6fb7ff90 / TSExplicitList@0x6fb8006c / TSHashTable<HASHKEY_STRI>@0x6fb8026c")
    A("  → 三 TD byte 扫亦零命中=模板无 vtable 实例化；对象域走分节类名表+处理器体锚")
    A("Tokenizer 子类族: CTokenizer/CButtonTokenizer/CCursorTokenizer/CMinimapTokenizer/CSelectionCircleTokenizer")
    A(".data 0x6fb7f940 区分节类名表: SEQSECTION/MDLSOUNDSECTION/GEOSET__/CGeosetColor → 公共柄 0x6fa5aa9c 成对出现")
    A("")
    A("## ③ MDL 解析核（e235c/e235f/e235i）")
    A("FUN_6f819a80=MDL 二进制装载头：魔数 0x584c444d('MDLX') 门+错误面三串+尾 FUN_6f81dd60 终结")
    A("  循环原语=FUN_6f8ae8d0(dword 读)/FUN_6f8aeaa0(节长读)/FUN_6f8ae880(跳段)；唯一 caller=0x6f81ab30")
    A("FUN_6f81b330=分节分派主循环（唯一 caller=FUN_6f819a80）；未知标记=Warning+跳段继续")
    A("22 等值臂（dword 常量→档内字节序 ASCII→处理器体，26/26 反编译 ok）：")
    for dword, (tag, handler) in sorted(DISPATCH.items()):
        A("  0x%08x %s -> %s (len=%d)" % (dword, tag, handler, len(handler_bodies.get(handler, ""))))
    A("二分枢轴（非标记）：" + " ".join("0x%08x" % x for x in sorted(PIVOTS)))
    A("注：SNEM/PREM 为字节序机械转换读法（LE 由 VERS/SEQS/GEOS/MODL 验证），语料校验归写码窗")
    A("另体（chunk 标记字节扫命中、分派体不直连）：FUN_6f820380/6f826200/6f829b00/6f82f170=嵌套子解析器带")
    A("")
    A("## ④ 渲染发射体（e235d/e235h/e235j）")
    A("裸名 xrefs 三连 unresolved（如实）；EXTERNAL 符号=OPENGL32.DLL::glDrawElements@EXTERNAL:0x1ff 等")
    A("glDrawElements xrefs = 0x6f0f177d / 0x6f0f1b41（0x6f0f1xxx 顶点数组发射带）+ 0x6f94e4ac（IAT 槽）")
    A("glVertexPointer xrefs = 0x6f0f139d/0x6f0f1571/0x6f0f1ac7+IAT；glColorPointer = 0x6f0f130d/0x6f0f1aeb+IAT；glTexCoordPointer = 0x6f0f16fd/0x6f0f1afe+IAT")
    A("FUN_6f0d30f0=正交投影矩阵构造体（ECX=dest 4x4；6 参 glOrtho 形）；callers=0x6f0d6990/0x6f175550/0x6f190000")
    A("")
    A("## ⑤ 精灵层帧矩形+子链序（e235k+零桥在库体，E-0233 未决①②）")
    A("FUN_6f2c2d10 体：CSpriteFrame 基构造后即 FUN_6f0bd750(in_ECX+0xb4,1)=层帧对 CGlueMgr 布局子基 SetAllPoints（宿主满屏域）")
    A("  → E-0233 未决①「帧矩形布局面」闭合：层帧矩形=宿主布局域满屏，锚=FUN_6f0bd750(子=glue+0xb4,1)")
    A("建序/存储序定案：Background(+0x190)→TopLeft(+0x194)→TopRight(+0x198)；Background 另做 Color 偏好×3+alpha 0x3f000000+DAT_6fbe548c 两分支")
    A("挂链注册体链（在库零桥复读）：FUN_6f0a2c20→FUN_6f0a0b80(CFrame)→FUN_6f097050(CLayer)；CLayer 内表插入点未逐体（残余，写码窗按需）")
    A("  → E-0233 未决②收窄：建序定案+绘制序已有槽11 守卫锚（E-0233 事实③），挂链向不阻塞")
    A("")
    A("## 沿留")
    A("1. FUN_6f186a90 体（内容装载回调真身）已取（guard 0x400000/ECX[8]/+0x1d 三门），装载→解析链交接写码窗按需展开")
    A("2. FUN_6f81ab30（装载头唯一 caller）体未取")
    A("3. 0x6f0f1xxx 发射带逐体（发射体归属已定，体反编译归写码窗/渲染刀）")
    A("4. SNEM/PREM 语料校验（真档 .mdx 分节直方图归写码窗）")
    A("5. E-0147 未决1（注册表 GetOrAdd）不随刀")
    A("")
    A("断言: PASS %d / FAIL %d" % (len(PASS), len(FAIL)))

    text = "\n".join(lines) + "\n"
    with io.open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("ASSERT PASS=%d FAIL=%d" % (len(PASS), len(FAIL)))
    print("sha256=" + hashlib.sha256(text.encode("utf-8")).hexdigest())
    if FAIL:
        for x in FAIL:
            print("FAIL:", x)
        sys.exit(1)


if __name__ == "__main__":
    main()
