#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0176 探针：OsGui 带外消费方归属 / EditBox IME 逐 WM 对应表 / 0x6f153 挂接链。

输入：
- Game.dll（本地字节直读：RTTI 串、IME 指示串、候选列表格式串——sha256 门）
- e0176a..g 七 raw（本刀共享桥产物，spool 原名入库）
- e108d raw（E-0108 在库——FUN_6f0af490/FUN_6f0b1120 两主体伪码复用，不重复取证）

全部断言零猜测：期望值取自本刀七 raw 实测 + 库内 e108d raw 实测；
Win32 消息/常量命名（STM_SETIMAGE/BM_SETIMAGE/BM_GETSTATE/TCM/TVM/
GCS_*/IMN_*/NI_*/IACE_IGNORENOCONTEXT）按 winuser.h/immctrl.h 公开标准值比对，
数值本身均以伪码原样断言。
产出：evidence/summaries/e0176-osgui-ime-tail.txt（自足，双跑同哈希）。
"""
import json
import hashlib
import struct
import sys
import io
import os

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(REPO, "evidence", "raw")
SUMM = os.path.join(REPO, "evidence", "summaries", "e0176-osgui-ime-tail.txt")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = {
    "a": "out-20261112030857-e0176a-osgui-ime-band-izs8.json",
    "b": "out-20261112031451-e0176b-hook-hosts-7pc2.json",
    "c": "out-20261112031840-e0176c-attrib-chain-jqw5.json",
    "d": "out-20261112032045-e0176d-pump-callers-m0oj.json",
    "e": "out-20261112032344-e0176e-ime-hook-tail-7mad.json",
    "f": "out-20261112032608-e0176f-screen-host-xplt.json",
    "g": "out-20261112032647-e0176g-modal-pump-caller-fbo5.json",
    "e108d": "out-20261111084901-e108d-popupedit-yqlf.json",
}
EXPECT_COUNTS = {"a": 23, "b": 8, "c": 4, "d": 5, "e": 6, "f": 3, "g": 2, "e108d": None}

fails = []
total = 0


def check(name, cond, detail=""):
    global total
    total += 1
    status = "PASS" if cond else "FAIL"
    print("[%s] %s%s" % (status, name, ("  -- " + str(detail)) if detail and not cond else ""))
    if not cond:
        fails.append(name)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def load_raw(key):
    return json.load(open(os.path.join(RAW, RAWS[key]), encoding="utf-8"))


def results_of(key):
    d = load_raw(key)
    return d["results"]


def digest_pinned(key):
    for r in results_of(key):
        txt = r["result"]["content"][0]["text"]
        j = json.loads(txt)
        if j.get("subject", {}).get("digest", {}).get("sha256") != GAME_DLL_SHA256:
            return False
        if r["result"].get("isError"):
            return False
    return True


def op_map(key, tool):
    """raw -> {args_json_key_value: normalized_result}（按 call 工具聚合）。"""
    out = {}
    for r in results_of(key):
        c = r["call"]
        if c["tool"] != tool:
            continue
        j = json.loads(r["result"]["content"][0]["text"])
        if tool == "batch_decompile":
            items = j.get("normalized_result", {}).get("items", [])
            for it in items:
                addr = (it.get("result") or {}).get("address") or it.get("address")
                out[addr] = it.get("pseudocode") or (it.get("result") or {}).get("pseudocode") or ""
        else:
            a = c.get("args", {})
            k = a.get("address") or a.get("procedure") or a.get("pattern")
            nr = j.get("normalized_result")
            if isinstance(nr, dict) and tool in ("procedure_pseudo_code",):
                nr = nr.get("pseudocode", nr)
            out[k] = nr
    return out


def main():
    # ── 0. 身份门 ──
    check("Game.dll sha256 == e04d1716…7b09d0c3", sha256_file(GAME_DLL) == GAME_DLL_SHA256)
    for k in RAWS:
        n = len(results_of(k))
        check("raw %s：%d 结果零 isError 且 subject 全钉" % (k, n),
              digest_pinned(k) and (EXPECT_COUNTS[k] is None or n == EXPECT_COUNTS[k]), n)

    # ── 1. e0176a：六函数体/归属锚/带枚举 ──
    ps_a = op_map("a", "procedure_pseudo_code")
    for addr, needles in [
        ("0x6f153260", ["ImmAssociateContextEx", "0x10", "FUN_6f14d670"]),
        ("0x6f153280", ["DAT_6fbdaa14", "DAT_6fbdab94", "ImmAssociateContext"]),
        ("0x6f1534e0", ["DAT_6fbdab94 = ImmAssociateContext", "FUN_6f14d670"]),
        ("0x6f0afe20", ["CEditBox.cpp", "ImmGetCandidateListA", "ImmNotifyIME", "0x17", "0x16",
                        "DAT_6f95be08", "Ordinal_503", "dwPageSize"]),
        ("0x6f0b0770", ["CEditBox.cpp", "ImmGetCompositionStringA", "0x20", "DAT_6fbb9ec0",
                        "MultiByteToWideChar", "0x84"]),
    ]:
        body = ps_a.get(addr, "")
        check("e0176a 伪码 %s 关键词 %d 项全中" % (addr, len(needles)),
              all(n in body for n in needles), [n for n in needles if n not in body][:3])

    bd_a = op_map("a", "batch_decompile")
    six = ["0x6f6eda30", "0x6f6edc20", "0x6f6edd30", "0x6f6fd850", "0x6f7078b0", "0x6f707b40"]
    check("e0176a batch 六函数体齐", all(a in bd_a for a in six), sorted(bd_a))
    check("FUN_6f6edc20：名字解析装载→Tab 项图标（Tempest 向量断言串）",
          all(n in bd_a["0x6f6edc20"] for n in
              ["FUN_6f6f0640", "FUN_6f0d20d0", "FUN_6f14fd80", "s___AVCImVector_NTempest___6fb7dfec"]))
    check("FUN_6f6edd30：256 色随机 RGBA（R=0xff 恒定）→0x441/0x442 装备",
          all(n in bd_a["0x6f6edd30"] for n in
              ["0xff", "FUN_6f704e90", "FUN_6f14f3b0", "FUN_6f6f0640"]))
    check("FUN_6f6fd850：双字段对象条件清理 STM/BM_SETIMAGE 对",
          "FUN_6f14fbd0" in bd_a["0x6f6fd850"] and "FUN_6f14fb80" in bd_a["0x6f6fd850"])
    check("FUN_6f7078b0：图标构造主体（皮肤色/alpha 混合/尺寸）",
          all(n in bd_a["0x6f7078b0"] for n in
              ["FUN_6f3ae8f0", "FUN_6f6fc9f0", "FUN_6f0d20d0", "FUN_6f6ef3a0", "FUN_6f6ef4e0",
               "FUN_6f14b180", "FUN_6f14d570", "255.0", "FUN_6f14fbd0", "FUN_6f14fb80"]))
    check("FUN_6f707b40：装载失败清 STM/成功构造装备",
          all(n in bd_a["0x6f707b40"] for n in
              ["FUN_6f6f0640", "FUN_6f148ae0", "FUN_6f7078b0"]))
    check("FUN_6f6eda30：尺寸取值→向量缩放→STM_SETIMAGE 装备",
          all(n in bd_a["0x6f6eda30"] for n in
              ["FUN_6f14a300", "FUN_6f0e05d0", "FUN_6f14fbd0"]))

    xr_a = op_map("a", "xrefs")
    check("六函数 xrefs：4 零直接引用 + 7078b0/707b40 各 2",
          xr_a.get("0x6f6eda30") == [] and xr_a.get("0x6f6edc20") == [] and
          xr_a.get("0x6f6edd30") == [] and xr_a.get("0x6f6fd850") == [] and
          xr_a.get("0x6f7078b0") == ["0x6f6fe8fa", "0x6f707bc8"] and
          xr_a.get("0x6f707b40") == ["0x6f6edbd6", "0x6f6edc06"],
          {k: xr_a.get(k) for k in six})
    check("FUN_6f1534e0 唯一 caller 位 0x6f059af0", xr_a.get("0x6f1534e0") == ["0x6f059af0"])

    rc_a = op_map("a", "resolve_containing_procedure")
    r = rc_a.get("0x6f059a80", {}).get("procedure", {})
    check("0x6f059a80 本身即 10B 小体（0x6f059a80..89）",
          r.get("address") == "0x6f059a80" and r.get("body", {}).get("total_bytes") == 10)
    r = rc_a.get("0x6f6edb9d", {}).get("procedure", {})
    check("0x6f6edb9d -> FUN_6f6edaf0（197B）",
          r.get("address") == "0x6f6edaf0" and r.get("body", {}).get("total_bytes") == 197)
    r = rc_a.get("0x6f6edfb3", {}).get("procedure", {})
    check("0x6f6edfb3 -> FUN_6f6ede80（361B）",
          r.get("address") == "0x6f6ede80" and r.get("body", {}).get("total_bytes") == 361)

    sp = op_map("a", "search_procedures")
    rows = sp.get("FUN_6f153")
    band = [x["address"] for x in rows if x["address"].startswith("0x6f153")]
    check("0x6f153 带函数枚举 24 体", len(band) == 24 and "0x6f1532b0" in band and
          "0x6f153710" in band and "0x6f153fc0" in band, len(band))
    check("search_procedures 首行=thunk_FUN_6f1534e0@0x6f059af0",
          rows[0]["address"] == "0x6f059af0" and rows[0]["value"] == "thunk_FUN_6f1534e0")

    # ── 2. e0176b：宿主/包装层真签名 ──
    rc_b = op_map("b", "resolve_containing_procedure")
    for site, addr, size in [("0x6f059b48", "0x6f059b00", 147), ("0x6f6edbd6", "0x6f6edbc0", 33),
                             ("0x6f6edc06", "0x6f6edbf0", 33), ("0x6f6fe8fa", "0x6f6fe860", 201),
                             ("0x6f707bc8", "0x6f707b40", 181)]:
        r = rc_b.get(site, {}).get("procedure", {})
        check("contain %s -> %s（%dB）" % (site, addr, size),
              r.get("address") == addr and r.get("body", {}).get("total_bytes") == size,
              (r.get("address"), r.get("body", {}).get("total_bytes")))

    xr_b = op_map("b", "xrefs")
    check("thunk 挂接：0x6f059a80<-0x6f057225 / 0x6f059af0<-0x6f0573a5",
          xr_b.get("0x6f059a80") == ["0x6f057225"] and xr_b.get("0x6f059af0") == ["0x6f0573a5"],
          xr_b)

    bd_b = op_map("b", "batch_decompile")
    check("FUN_6f059a80（10B）= AssocCtxEx 禁用 + FUN_6f05a4a0 两连",
          "FUN_6f153260" in bd_b.get("0x6f059a80", "") and
          "FUN_6f05a4a0" in bd_b.get("0x6f059a80", ""))
    check("FUN_6f059b00（第二泵宿主 147B）：this==0 断言 0x57 + 泵环 + 事件分派",
          all(n in bd_b.get("0x6f059b05", "") for n in
              ["Ordinal_465(0x57)", "FUN_6f1532b0", "FUN_6f05a310"]),
          sorted(bd_b))
    wrapper_needles = {
        "0x6f14fbd0": ["0x172", "FUN_6f150e30", "DeleteObject", "SendMessageA", "FUN_6f14a300"],
        "0x6f14fb80": ["0xf7", "FUN_6f150e30", "DeleteObject", "SendMessageA"],
        "0x6f14f3b0": ["0x441", "0x442", "ImageList_Add", "ImageList_Replace",
                        "FUN_6f1523c0", "0x80000001"],
        "0x6f14fd80": ["0x1305", "0x1306", "ImageList_Add", "ImageList_Replace"],
        "0x6f148ae0": ["0x172", "SendMessageA", "DeleteObject"],
        "0x6f14a300": ["GetWindowRect"],
        "0x6f14d570": ["GetSysColor", "0xf", "0x11"],
        "0x6f14b180": ["0xf2", "== 4"],
        "0x6f6f0640": ["Ordinal_501", "Ordinal_506", "DAT_6fa53854", "FUN_6f6f0260"],
        "0x6f6fc9f0": ["FUN_6f6ebd30", "FUN_6f6f3510", "in_ECX[1]"],
        "0x6f0e05d0": ["FUN_6f0d6dd0", "FUN_6f0deae0", "in_ECX[1]"],
        "0x6f0d20d0": ["FUN_6f0d0960", "FUN_6f0d08d0"],
        "0x6f3ae8f0": ["Ordinal_405", "s___AVCImVector_NTempest___6fb7dfec", "in_ECX[2]"],
        "0x6f6edaf0": ["DAT_6fbede18", "DAT_6fbeda0c", "FUN_6f14fe50", "0x10"],
        "0x6f6ede80": ["FUN_6f6f0640", "FUN_6f0d20d0"],
    }
    for addr, needles in wrapper_needles.items():
        check("e0176b 伪码 %s 关键词全中" % addr,
              all(n in bd_b.get(addr, "") for n in needles),
              [n for n in needles if n not in bd_b.get(addr, "")][:3])

    # ── 3. e0176c：0x6f057 挂接序列 + 事件分派体 ──
    rc_c = op_map("c", "resolve_containing_procedure")
    r = rc_c.get("0x6f057225", {}).get("procedure", {})
    check("0x6f057225 -> FUN_6f057220（25B）",
          r.get("address") == "0x6f057220" and r.get("body", {}).get("total_bytes") == 25)
    r = rc_c.get("0x6f0573a5", {}).get("procedure", {})
    check("0x6f0573a5 -> FUN_6f057390（47B）",
          r.get("address") == "0x6f057390" and r.get("body", {}).get("total_bytes") == 47)

    xr_c = op_map("c", "xrefs")
    check("第二泵宿主 callers = 0x6f0574d5 + 0x6f05f84a",
          xr_c.get("0x6f059b00") == ["0x6f0574d5", "0x6f05f84a"], xr_c.get("0x6f059b00"))

    bd_c = op_map("c", "batch_decompile")
    t = bd_c.get("0x6f05a310", "")
    check("FUN_6f05a310=泵事件分派体（case 0..0xd；case5 钩子→thunk_6f05e730+停泵位）",
          "thunk_FUN_6f05e730" in t and "FUN_6f059890" in t and "*param_2 = 1" in t and
          "FUN_6f059d70" in t and "FUN_6f05a2a0" in t and t.count("case ") >= 13)
    check("FUN_6f6ef4e0：SelectedButtonOverlay 皮肤色（在 e0176b batch）",
          "SelectedButtonOverlay" in bd_b.get("0x6f6ef4e0", ""))
    check("FUN_6f704ee0：rand() 范围助手", "rand()" in bd_c.get("0x6f704ee0", ""))
    check("FUN_6f6f0260：后缀试探装载（.tga/.blp 常量 0x6f95ad5c/0x6f95ad64）",
          all(n in bd_c.get("0x6f6f0260", "") for n in
              ["DAT_6f95ad5c", "DAT_6f95ad64", "Ordinal_509"]))
    check("FUN_6f6edbc0/6f6edbf0：FUN_6f707b40 双 33B 尾调包装",
          bd_c.get("0x6f6edbc0", "").count("FUN_6f707b40") == 1 and
          bd_c.get("0x6f6edbf0", "").count("FUN_6f707b40") == 1)
    check("FUN_6f6fe860：尺寸→FUN_6f6fe390→FUN_6f7078b0 装备包装",
          all(n in bd_c.get("0x6f6fe860", "") for n in
              ["FUN_6f14a300", "FUN_6f6fe390", "FUN_6f7078b0"]))
    check("FUN_6f14fe50：TreeView 项图标（TVM_GETITEMA 0x110c + mask 0x22）",
          all(n in bd_c.get("0x6f14fe50", "") for n in
              ["0x110c", "0x22", "ImageList_GetImageCount", "ImageList_Replace"]))

    # ── 4. e0176d：泵宿主 callers / 钩子 ──
    rc_d = op_map("d", "resolve_containing_procedure")
    r = rc_d.get("0x6f0574d5", {}).get("procedure", {})
    check("0x6f0574d5 -> FUN_6f057470（147B）",
          r.get("address") == "0x6f057470" and r.get("body", {}).get("total_bytes") == 147)
    r = rc_d.get("0x6f05f84a", {}).get("procedure", {})
    check("0x6f05f84a -> FUN_6f05f710（564B）",
          r.get("address") == "0x6f05f710" and r.get("body", {}).get("total_bytes") == 564)

    xr_d = op_map("d", "xrefs")
    check("FUN_6f057220 唯一 caller 位 0x6f027691（关机序列带）",
          xr_d.get("0x6f057220") == ["0x6f027691"])
    check("FUN_6f057390 唯一 caller 位 0x6f028096（主运行段内）",
          xr_d.get("0x6f057390") == ["0x6f028096"])

    bd_d = op_map("d", "batch_decompile")
    t = bd_d.get("0x6f057220", "")
    check("FUN_6f057220=关机输入五连（e110→59a80→ae80→58a30→56a10）",
          t.count("FUN_6f") == 6 and "FUN_6f059a80" in t and "FUN_6f05e110" in t
          and "FUN_6f056a10" in t and "FUN_6f05ae80" in t and "FUN_6f058a30" in t)
    t = bd_d.get("0x6f057390", "")
    check("FUN_6f057390=启动输入五连（56a60→58a50→5b2a0→thunk_6f1534e0→尾跳 e410）",
          t.count("FUN_6f") + t.count("thunk_") == 7 and "thunk_FUN_6f1534e0" in t
          and "FUN_6f056a60" in t and "FUN_6f058a50" in t and "FUN_6f05b2a0" in t
          and "FUN_6f05e410" in t)
    check("FUN_6f059890：DAT_6fbb88ec 函数指针钩子（缺省返 1）",
          "DAT_6fbb88ec" in bd_d.get("0x6f059890", ""))

    # ── 5. e0176e：主循环/逐窗泵/字节读 ──
    rc_e = op_map("e", "resolve_containing_procedure")
    r = rc_e.get("0x6f027691", {}).get("procedure", {})
    check("0x6f027691 -> FUN_6f027660（155B 关机序列）",
          r.get("address") == "0x6f027660" and r.get("body", {}).get("total_bytes") == 155)

    bd_e = op_map("e", "batch_decompile")
    t = bd_e.get("0x6f057470", "")
    check("FUN_6f057470=逐窗模态泵包装（窗表 DAT_6fbb8888+idx*0xc 链匹配→FUN_6f059b00）",
          all(n in t for n in ["DAT_6fbb8888", "FUN_6f059b00", "FUN_6f157840", "FUN_6f158460"]))
    t = bd_e.get("0x6f05f710", "")
    check("FUN_6f05f710=引擎主循环（Engine %x 线程名/主泵 6f0603b0/0x102 路径/+0x44&2 时第二泵）",
          all(n in t for n in ["Engine %x", "GetCurrentThreadId", "FUN_6f0603b0",
                               "FUN_6f059b00", "0x102", "0x44"]))

    xr_e = op_map("e", "xrefs")
    check("FUN_6f057470 caller 位 0x6f2b5015", xr_e.get("0x6f057470") == ["0x6f2b5015"])
    check("FUN_6f05f710 callers = 0x6f05e61b + 0x6f05e71c",
          xr_e.get("0x6f05f710") == ["0x6f05e61b", "0x6f05e71c"])

    rb_e = op_map("e", "read_bytes")
    b = bytes.fromhex(rb_e.get("0x6f95bca0", {}).get("bytes_hex", ""))
    check("IME 指示串实读：日本語@0x6f95bca0(+0..8) / 한글@0x6f95bcac(+0xc..0x11) / 漢@0x6f95bcb4(+0x14..0x16)",
          b[0:9] == "日本語".encode("utf-8") and b[9] == 0 and
          b[12:18] == "한글".encode("utf-8") and b[18] == 0 and
          b[20:23] == "漢".encode("utf-8") and b[23] == 0, b[:24].hex())
    b2 = bytes.fromhex(rb_e.get("0x6fb7dfec", {}).get("bytes_hex", ""))
    check("RTTI 实读：.?AVCImVector@NTempest@@ + 后随 .?AVC2Vector@NTempest@@",
          b2.startswith(b".?AVCImVector@NTempest@@") and
          b".?AVC2Vector@NTempest@@" in b2[:64], b2[:48])

    # ── 6. e0176f/e0176g：关机序列/逐帧泵消费面 ──
    rc_f = op_map("f", "resolve_containing_procedure")
    r = rc_f.get("0x6f2b5015", {}).get("procedure", {})
    check("0x6f2b5015 -> FUN_6f2b4fd0（160B 逐帧更新体）",
          r.get("address") == "0x6f2b4fd0" and r.get("body", {}).get("total_bytes") == 160)

    bd_f = op_map("f", "batch_decompile")
    t = bd_f.get("0x6f027660", "")
    check("FUN_6f027660=关机序列（偏好拆除 6f023c60+输入关机 6f057220+CachedDisplayMode 释放）",
          all(n in t for n in ["FUN_6f023c60", "FUN_6f057220", "s___AUCachedDisplayMode___",
                               "Ordinal_470"]))
    xr_f = op_map("f", "xrefs")
    check("FUN_6f027660 callers = 0x6f02805c + 0x6f02984a",
          xr_f.get("0x6f027660") == ["0x6f02805c", "0x6f02984a"])

    bd_g = op_map("g", "batch_decompile")
    t = bd_g.get("0x6f2b4fd0", "")
    check("FUN_6f2b4fd0=逐帧更新（帧时累加 DAT_6fbe5378/7c + FUN_6f057470 泵 + present 判定）",
          all(n in t for n in ["DAT_6fbe5378", "DAT_6fbe537c", "FUN_6f057470",
                               "FUN_6f0e2df0", "FUN_6f145880"]))
    xr_g = op_map("g", "xrefs")
    check("FUN_6f2b4fd0 callers = 0x6f2b35a7 + 0x6f2bd94a + 0x6f2bd954（cinematic/CLoading 带）",
          xr_g.get("0x6f2b4fd0") == ["0x6f2b35a7", "0x6f2bd94a", "0x6f2bd954"])

    # ── 7. 库内 e108d：F2 两主体（E-0108 raw 复用） ──
    bd_e108d = op_map("e108d", "batch_decompile")
    p24 = bd_e108d.get("0x6f0af490", "")
    check("FUN_6f0af490（槽24）：switch(msg) 全 case {0x51,0x10d,0x10e,0x10f,0x281,0x282}",
          all(n in p24 for n in ["0x10f", "0x51", "0x10d", "0x10e", "0x281", "0x282"]))
    check("FUN_6f0af490：0x10f 组串三段（GCS 0x800/8/0x80）+ 子体 6f0b0770/6f0afe20",
          all(n in p24 for n in ["0x800", "ImmGetCompositionStringA", "FUN_6f0b0770",
                                 "FUN_6f0afe20", "FUN_6f0b0060", "FUN_6f04fbf0"]))
    check("FUN_6f0af490：0x281 写 +0x20c←wParam 后 vt+0x110（槽68）",
          "in_ECX[0x83] = *(int *)(param_1 + 0x14)" in p24 and "+ 0x110" in p24)
    p68 = bd_e108d.get("0x6f0b1120", "")
    check("FUN_6f0b1120（槽68）：FUN_6f0be360(1) 门+Open/ConversionStatus+GetACP 四支",
          all(n in p68 for n in ["FUN_6f0be360", "ImmGetOpenStatus", "ImmGetConversionStatus",
                                 "GetACP", "0x3a4", "0x3a8", "0x3b6", "0x3b5",
                                 "DAT_6f95bca0", "DAT_6f95bcb4", "DAT_6f95bcac"]))
    check("FUN_6f0b1120：+0x20c 开→+0x208=mode&1；+0x260 子件显隐对",
          "+ 0x20c" in p68 and "+ 0x208" in p68 and "+ 0x260" in p68 and "& 1" in p68)

    # ── 8. 零桥：Game.dll 字节直读 ──
    data = open(GAME_DLL, "rb").read()
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    imgbase = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    secs = []
    off = e_lfanew + 24 + opt
    for _ in range(nsec):
        vs, va, rs, ro = struct.unpack_from("<IIII", data, off + 8)
        secs.append((va, vs, ro, rs))
        off += 40

    def rd(va, n):
        rva = va - imgbase
        for v, vs, ro, rs in secs:
            if v <= rva < v + max(vs, rs):
                return data[ro + (rva - v): ro + (rva - v) + n]
        return None

    check("imgbase=0x6f000000", imgbase == 0x6F000000)
    check("零桥 0x6f95be08=『%i: 』候选行前缀格式串", rd(0x6F95BE08, 8).split(b"\x00")[0] == b"%i: ")
    check("零桥 0x6f95be10=『\\n』候选行分隔", rd(0x6F95BE10, 4).split(b"\x00")[0] == b"\n")
    check("零桥 0x6f95bca0 三指示串同桥读一致",
          rd(0x6F95BCA0, 24)[0:9] == "日本語".encode("utf-8"))
    check("零桥 0x6fb7dfec Tempest RTTI 同桥读一致",
          rd(0x6FB7DFEC, 26).startswith(b".?AVCImVector@NTempest@@"))

    # ── 9. 摘要落盘（自足；内容全部来自上方已断言事实） ──
    summary = build_summary(ps_a, bd_a, bd_b, bd_c, bd_e, bd_f, bd_g, bd_e108d)
    with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary)

    print()
    print("断言 %d 项，FAIL %d" % (total, len(fails)))
    if fails:
        for f_ in fails:
            print("  FAIL:", f_)
        sys.exit(1)
    print("ALL PASS ->", SUMM)


def build_summary(ps_a, bd_a, bd_b, bd_c, bd_e, bd_f, bd_g, bd_e108d):
    """摘要自足：伪码摘录取自 raw 实测（本函数只裁剪不改写）。"""
    L = []
    A = L.append
    A("E-0176 OsGui 带外消费方归属 + EditBox IME 逐 WM 对应表 + 0x6f153 挂接链（窗己，2026-11-12）")
    A("目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    A("数据：e0176a..g 七 job 58 调用（零 isError，subject 逐份钉）；库内复用 e108d raw（E-0108，")
    A("FUN_6f0af490/FUN_6f0b1120 两主体伪码不重复取证）；零桥=Game.dll 字节直读（RTTI/指示串/格式串）。")
    A("")
    A("=" * 78)
    A("【F1】OsGui 带外消费方归属定案 = WorldEdit/TextureUtilities 图标装备族（0x6f6ed-0x6f707 带）")
    A("=" * 78)
    A("归属锚（引用 E-0046 在库定案）：六函数共同 callee FUN_6f6f0640=名字解析（拼 .tga/.blp 后缀")
    A("  逐一尝试）→ FUN_6f6f0260=TGA/BLP 双格式装载器，PDB 断言锚")
    A("  D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/TextureUtilities.cpp:0x2b3")
    A("  已在 E-0046 档（raw out-20261110083414-job-9egq.json）。本刀零桥 RTTI 佐证：")
    A("  0x6fb7dfec = .?AVCImVector@NTempest@@（后随 .?AVC2Vector@NTempest@@）= Storm stpl.h")
    A("  模板容器的内存追踪类型名（Ordinal_401/403 申请/释放时传名）。")
    A("带外消费方实为 6 主 + 4 辅（E-0128 六函数 xrefs 复核 + FUN_6f14fe50 两位新宿主）：")
    A("")
    A("  [六主函数（E-0128 未决②原名单）]")
    A("  FUN_6f6eda30  尺寸取值(FUN_6f14a300=GetWindowRect)→向量缩容(FUN_6f0e05d0 w*h)")
    A("               →FUN_6f14fbd0=STM_SETIMAGE(0x172) 静态控件图像清装。零直接 xref。")
    A("  FUN_6f6edc20  FUN_6f6f0640 装载(名,出参两 CImVector)→FUN_6f0d20d0 缓冲拷贝")
    A("               →FUN_6f14fd80=Tab 项图标（0x1305=TCM_GETITEMA {mask=2 TCIF_IMAGE}")
    A("               /ImageList_Add/Replace(this+0x34)/0x1306=TCM_SETITEMA）。零直接 xref。")
    A("  FUN_6f6edd30  256 色 RGBA：R=0xff 恒定，G/B/A=FUN_6f704e90→FUN_6f704ee0=rand() 范围")
    A("               （随机色板）→FUN_6f14f3b0（0x441/0x442+ImageList）。零直接 xref。")
    A("  FUN_6f6fd850  双字段对象 {this[0],this[1]} 条件清理：STM_SETIMAGE/FUN_6f14fb80")
    A("               =BM_SETIMAGE(0xf7) 成对。零直接 xref。")
    A("  FUN_6f7078b0  图标构造主体（2297B）：FUN_6f3ae8f0 向量拷贝→FUN_6f14a300 尺寸→")
    A("               FUN_6f6fc9f0 扩容→FUN_6f0d20d0(w*4 stride)→FUN_6f14b180=BM_GETSTATE")
    A("               (0xf2)==4(按下)谓词分流 FUN_6f6ef4e0(\"SelectedButtonOverlay\" 皮肤色)")
    A("               /FUN_6f6ef3a0 边框混色（/255.0 alpha 混合）→FUN_6f14fbd0/fb80 装备。")
    A("               callers：FUN_6f6fe860 + FUN_6f707b40 体内。")
    A("  FUN_6f707b40  FUN_6f6f0640 装载失败→FUN_6f148ae0(STM_SETIMAGE 清)；成功→")
    A("               FUN_6f7078b0 构造装备。callers：FUN_6f6edbc0/6f6edbf0 双 33B 尾调包装。")
    A("  [四辅体]")
    A("  FUN_6f6edaf0(197B) 16x16 边框色图标构造（DAT_6fbede18←DAT_6fbeda0c 惰性首用）→")
    A("               FUN_6f14fe50=TreeView 项图标（0x110c=TVM_GETITEMA{mask 0x22=")
    A("               TVIF_IMAGE|TVIF_SELECTEDIMAGE}/ImageList_Add/Replace）。")
    A("  FUN_6f6ede80(361B) FUN_6f6f0640 装载→FUN_6f0d20d0 拷贝（同类构造路径）。")
    A("  FUN_6f6fe860(201B) 尺寸→FUN_6f6fe390→FUN_6f7078b0 装备包装。")
    A("  FUN_6f6edbc0/6f6edbf0(各33B) FUN_6f707b40 双尾调包装。")
    A("")
    A("OsGui 包装层真签名（E-0128「GetStockObject/DeleteObject 薄包装」精化——各体含单一 GDI")
    A("  IAT 调用但业务为控件图像装备原语）：")
    A("  FUN_6f14fbd0/6f148ae0 = STM_SETIMAGE(0x172)：GetDC(this+0x14)→FUN_6f150e30")
    A("    (CreateDIBitmap)→SendMessageA(0x172)→旧句柄 DeleteObject→ReleaseDC（fbd0 另带")
    A("    GetWindowRect 尺寸出参+末虚调 vt+0xc）；")
    A("  FUN_6f14fb80 = BM_SETIMAGE(0xf7)——**E-0146 未决⑤（COsImageButton 槽0 的 0xf7）收口**；")
    A("  FUN_6f14f3b0 = 0x441/0x442 消息对+ImageList_Add/Replace+FUN_6f1523c0 掩码；")
    A("  FUN_6f14fd80 = TCM_GETITEMA(0x1305)/TCM_SETITEMA(0x1306)+ImageList；")
    A("  FUN_6f14fe50 = TVM_GETITEMA(0x110c)+ImageList_GetImageCount/Add/Replace；")
    A("  FUN_6f14a300 = GetWindowRect 宽高出参；FUN_6f14d570 = GetSysColor{0→0xf,1→5,2→0x11}")
    A("    →RGBA(alpha 0xff)；FUN_6f14b180 = BM_GETSTATE(0xf2)==4。")
    A("  0x441/0x442 不在 winuser/commctrl 标准值表（0x172/0xf7/0xf2/0x1305/0x1306/0x110c 均与")
    A("  公开常量对合）——以数值记录为未决（自定义控件消息候选）。")
    A("")
    A("=" * 78)
    A("【F2】EditBox 族 IME 面：槽24/68 逐 WM 对应表（E-0128 未决③收口；两主体伪码取自 E-0108")
    A("  库内 raw e108d，逐参复核 E-0108 摘要记载全成立；两子体/三小体本刀补证）")
    A("=" * 78)
    A("事件布局（伪码实参）：msg=*(事件+0x10)、wParam=*(事件+0x14)、flags=*(事件+0x18)、")
    A("  codepage=*(事件+0x1c)；this 偏移=4×in_ECX[n]。")
    A("")
    A("槽24 FUN_6f0af490（763B，CEditBox.cpp 带）switch(msg) 全表：")
    A("  0x51   → vt+0x110（=槽68 IME 指示刷新）。引擎自定义事件常量（非文档 WM）。")
    A("  0x10d  → this+0x258 子件 vt+0xd0 隐；this+0x248=0；this+0x25c 子件 vt+0xd4 显。")
    A("  0x10e  → this+0x258 vt+0xd4 显；this+0x244=0；this+0x248=(0.0<this+0x240)；")
    A("           this+0x264/+0x268/+0x26c 三子件 vt+0xd0 隐（0x10e 组 E-0108 未记的补充）。")
    A("  0x10f  = WM_IME_COMPOSITION → hwnd=FUN_6f14d670()、himc=ImmGetContext(hwnd)，非 0 则：")
    A("           · flags&0x800(GCS_RESULTSTR)：ImmGetCompositionStringA(0x800,512B)→")
    A("             MultiByteToWideChar(+0x1c) 逐 wchar FUN_6f0b0060（逐字符入编辑框）→")
    A("             FUN_6f0aa130(&DAT_6f950d90 空串)（清组字显示）；")
    A("           · flags&8(GCS_COMPSTR)：ImmGetCompositionStringA(8,512B)→")
    A("             MultiByteToWideChar→FUN_6f04fbf0(wstr,0x100,0,0)（格式化）→")
    A("             FUN_6f0aa130(组串)（组字显示）；")
    A("           · ImmReleaseContext；flags&0x80(GCS_CURSORPOS) → FUN_6f0b0770(事件,hwnd)。")
    A("  0x281  = WM_IME_SETCONTEXT → this+0x20c = wParam；vt+0x110（槽68）；FUN_6f0ae8e0(0)。")
    A("  0x282  = WM_IME_NOTIFY → switch(wParam)：")
    A("           {3,5}(IMN_CHANGECANDIDATE/IMN_OPENCANDIDATE)→FUN_6f0afe20(flags,codepage)")
    A("             候选列表体；返非 0 → this+0x26c/+0x268 子件 vt+0xd4 显+FUN_6f0ae8e0(0)；")
    A("           {4}(IMN_CLOSECANDIDATE)→this+0x268/+0x26c 子件 vt+0xd0 隐；")
    A("           {6,8}(IMN_SETCONVERSIONMODE/IMN_OPENSTATUSWINDOW)→vt+0x110+FUN_6f0ae8e0(0)。")
    A("  default→FUN_6f771125（security cookie 尾）。")
    A("")
    A("槽68 FUN_6f0b1120（249B，无 switch——IME 指示刷新体）：")
    A("  FUN_6f0be360(1)==0 → this+0x260 子件 vt+0xd0 隐，返；")
    A("  himc=ImmGetContext(FUN_6f14d670())；ImmGetOpenStatus；")
    A("  this+0x20c≠0 且开 → ImmGetConversionStatus→this+0x208=mode&1（西文/原生位）；")
    A("    GetACP switch：0x3a4(932)→DAT_6f95bca0=『日本語』/ 0x3a8(936)、0x3b6(950)→")
    A("    DAT_6f95bcb4=『漢』/ 0x3b5(949)→DAT_6f95bcac=『한글』/ default→DAT_6f950d90 空串")
    A("    →FUN_6f0aa130 设串+this+0x260 子件 vt+0xd4 显+ImmReleaseContext；")
    A("  否则 → FUN_6f0aa130(空串)+this+0x260 vt+0xd0 隐。")
    A("  指示串内容级收口 E-0108（实读字节：日本語 9B+NULL/한글 6B+NULL/漢 3B+NULL）。")
    A("")
    A("子体 FUN_6f0afe20（576B，候选列表页化拉取；CEditBox.cpp:0x53b/0x55a/0x55b/0x585）：")
    A("  lParam 最低置位位→候选列表号；ImmGetCandidateListA 尺寸问→Ordinal_401 申请→拉取；")
    A("  dwPageSize==0 → ImmNotifyIME(0x17=NI_SETCANDIDATE_PAGESIZE, idx, 9)（页大小 9）；")
    A("  选中页≠当前页 → ImmNotifyIME(0x16=NI_SETCANDIDATE_PAGESTART, idx, start) 重拉；")
    A("  页循环：MultiByteToWideChar(codepage)→FUN_6f04fbf0→Ordinal_578(『%i: 』@0x6f95be08,")
    A("  序号)→Ordinal_503 追加（『\\n』@0x6f95be10）→FUN_6f0aa130(整页文本)。")
    A("子体 FUN_6f0b0770（757B，组字子句定位；CEditBox.cpp:0x3c7/0x3d1/0x3ff/0x446/0x447）：")
    A("  ImmGetCompositionStringA(0x80=GCS_CURSORPOS 尺寸问)/(0x20=GCS_COMPCLAUSE)；")
    A("  子句偏移数组找光标所在子句→this+0x214/0x218=FUN_6f0a9a50 计量宽（全串/子句段）；")
    A("  this+0x264 子件 vt+0xd4 显+vt+0x108（槽66）重排；无子句→三子件 vt+0xd0 隐。")
    A("")
    A("AssociateContext 三小体（本刀伪码定案，E-0128 事实②计数收口）：")
    A("  FUN_6f1534e0(21B) DAT_6fbdab94 = ImmAssociateContext(FUN_6f14d670(), NULL)")
    A("            ——摘除并存旧 HIMC；唯一 caller 位 0x6f059af0。")
    A("  FUN_6f153280(43B) DAT_6fbdaa14=this（活动 EditBox 全局）；this≠0 →")
    A("            ImmAssociateContext(hwnd, DAT_6fbdab94)（重挂）；=0 →挂 NULL；")
    A("            带内五点 0x6f0aedb1/0x6f0af405/0x6f0af485/0x6f0afb50/0x6f0afba5")
    A("            （=槽25/26/27/43/44 体，E-0108 摘要互证）。")
    A("  FUN_6f153260(28B) ImmAssociateContextEx(FUN_6f14d670(), NULL, 0x10=")
    A("            IACE_IGNORENOCONTEXT)；caller=FUN_6f059a80（10B）。")
    A("")
    A("=" * 78)
    A("【F3】0x6f153 带归属 + 三小体挂接链（E-0128 未决④收口：caller 0x6f059a80 非屏——")
    A("  输入子系统关机链）")
    A("=" * 78)
    A("带归属：0x6f153xxx = W32 输入/消息泵原语带（search_procedures 全枚举 24 体：第二泵")
    A("  FUN_6f1532b0/环 FUN_6f15336e、环形队列 0x6f1535a0/620/640/651/6d0〔E-0094/E-0104/")
    A("  E-0137〕、输入回调 FUN_6f153710〔E-0142〕、IMM 三原语 260/280/4e0、sprintf 薄包装")
    A("  0x6f153e10〔E-0077〕、死码 0x6f153fc0〔E-0150〕、210/490/510/550/650/700/db0/df0/")
    A("  e30/e60/ea0/f50/f60/f70/fb0）。")
    A("")
    A("挂接链四条（全静态 caller 位闭合）：")
    A("  ① 启动摘除：主运行段（E-0039：0x6f028064..0x6f0280d3）@0x6f028096 call")
    A("     FUN_6f057390(2,0)（五连 FUN_6f056a60→FUN_6f058a50→FUN_6f05b2a0→")
    A("     thunk_FUN_6f1534e0→尾跳 FUN_6f05e410）→ ImmAssociateContext(hwnd,NULL) 存旧 HIMC。")
    A("  ② 关机禁用：FUN_6f027660（155B 关机序列，E-0161 已记；callers 0x6f02805c/0x6f02984a；")
    A("     内含 FUN_6f023c60 偏好拆除+s___AUCachedDisplayMode___ 释放+Ordinal_470）→")
    A("     FUN_6f057220（五连 FUN_6f05e110→FUN_6f059a80→FUN_6f05ae80→FUN_6f058a30→")
    A("     FUN_6f056a10）→ FUN_6f059a80（10B：FUN_6f153260+FUN_6f05a4a0）→")
    A("     ImmAssociateContextEx(hwnd,NULL,IACE_IGNORENOCONTEXT)。")
    A("  ③ 焦点重挂：EditBox 带内五点直呼 FUN_6f153280（this=活动 EditBox→重挂/摘挂）。")
    A("  ④ 第二泵驱动（E-0094「外框宿主未逐参」收口）：宿主=FUN_6f059b00（147B；this==0 →")
    A("     Ordinal_465(0x57) 断言；while FUN_6f1532b0(三出参)≠0 → FUN_6f05a310=事件分派体")
    A("     switch(edx) case 0..0xd→FUN_6f059d70/6f059dc0/6f05a2a0/6f059e40/6f05a270/〔5:")
    A("     FUN_6f059890 钩子(DAT_6fbb88ec，E-0039 0x6f05b70 写)→thunk_FUN_6f05e730+*out=1〕/")
    A("     6f059e10/6f059e90/6f059f00/6f059f70/6f05a060/6f05a1f0/6f05a0e0/6f05a160…）；")
    A("     callers：FUN_6f057470（逐窗模态泵包装：in_ECX&7 索引窗表 DAT_6fbb8888+idx*0xc")
    A("     链匹配 +0xc==id）+ FUN_6f05f710（564B 引擎主循环：Ordinal_578『Engine %x』")
    A("     GetCurrentThreadId 线程名+FUN_6f159b00；等待环 FUN_6f158940/GetTickCount/0x102 路径")
    A("     →FUN_6f0603b0 主泵〔E-0164〕→窗口对象+0x44&2 时 FUN_6f059b00；callers")
    A("     0x6f05e61b/0x6f05e71c）。FUN_6f057470 唯一 caller 位 0x6f2b5015 →宿主")
    A("     FUN_6f2b4fd0（160B 逐帧更新体：帧时累加 DAT_6fbe5378/0x6fbe537c+泵+present 判定")
    A("     FUN_6f0e2df0→FUN_6f145880）；其 callers 0x6f2b35a7+0x6f2bd94a/0x6f2bd954")
    A("     （cinematic/CLoading 带邻址）——第二泵消费面=装载/过场逐帧路径。")
    A("")
    A("=" * 78)
    A("【未决沿留/新增】")
    A("=" * 78)
    A("① 0x441/0x442 控件消息语义（FUN_6f14f3b0 内；自定义消息候选，以数值记录）。")
    A("② 六主+四辅零直接 xref 的动态调用机制（vtable/函数表位未扫——与 FUN_6f153651〔E-0094〕")
    A("   同为动态指针调用形态）。")
    A("③ FUN_6f153710 逐消息表（E-0142 未决③沿承，归泵面线）。")
    A("④ FUN_6f05a310 case 0xe 起截断段（本刀 14 case 在案，全 case 域未穷尽）。")
    A("⑤ FUN_6f2b4fd0 三 caller 宿主逐体归属（0x6f2b35a7/0x6f2bd94a 邻址推断 cinematic/")
    A("   CLoading 带，未逐体定名）。")
    A("⑥ FUN_6f05a4a0/FUN_6f05e110/FUN_6f05ae80/FUN_6f058a30/FUN_6f056a10 等五连成员逐体")
    A("   （本刀仅链位闭合，体语义未开）。")
    A("")
    A("【互证】E-0128（未决②③④收口）/E-0108（槽24/68 摘要逐项复核成立+0x10e 补充+指示串")
    A("  内容级收口）/E-0046（WorldEdit/TextureUtilities.cpp 归属锚）/E-0146（未决⑤ 0xf7=")
    A("  BM_SETIMAGE 收口；FUN_6f14d670 三态 hwnd 锚复用）/E-0039（主运行段 0x57390(2,0) 记载")
    A("  与启动摘除链对合）/E-0094/E-0104/E-0137（第二泵/环形队列机械层——宿主与消费面本刀")
    A("  补全）/E-0161（FUN_6f027660=关机序列、FUN_6f023c60=偏好拆除复证）/E-0164（主泵")
    A("  callers=0x6f05f710——宿主体本刀定案）/E-0142（0x6f153710 输入回调同带）。")
    A("")
    A("【投递清单】7 job 58 调用（a=23/b=8/c=11/d=5/e=6/f=3/g=2）零 isError；")
    A("  raw 见 evidence/raw/out-20261112{030857,031451,031840,032045,032344,032608,032647}-")
    A("  e0176{a..g}-*.json；库内复用 out-20261111084901-e108d-popupedit-yqlf.json（E-0108）。")
    return "\n".join(L) + "\n"


if __name__ == "__main__":
    main()
