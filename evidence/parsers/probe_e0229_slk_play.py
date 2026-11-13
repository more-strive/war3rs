#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0229_slk_play.py v1 — E-0229 SLK/Database 域 + Skirmish Play→启动体链 双源探针
（取证班刀F，2026-11-13）。

源1 零桥直读 Game.dll（复用 E-0033 Pe，只读 import）：
  §B1 选择器宿主 FUN_6f17c020 字节面（.slk/.db cmov 段 0x6f17c060.. 复核 E-0211）
  §B2 扩展名表五项 xref 三重消费（双校验编排 2 站+getter 1 站）
  §B3 'ID;PWXL;N;E' 唯一性 + Database.cpp/HDBENTRY/.slk/.db 四锚 xref（与桥互证）
  §B4 FUN_6f2856d0 尾部注册面板字节解码（mov edx,<fn>;mov ecx,<key>;call 0x6f30ed20 五连）
  §B5 FUN_6f2847f0 自注册三连 + FUN_6f2846e0 模式写 + 三未定义体直呼站点 push 序
  §B6 0x4009xxxx 通道键全 .text 普查（mov ecx,imm32 形）
  §B7 CTestGameSetup/CNetGlueGameSetup/CNetGlueTeamGameSetup vtable 槽→RTTI 定名
源2 桥 raw×3 消费（subject 逐份钉哈希）：
  §R1 job-a/job-b/job-c 全结果 subject 断言 + 关键伪码字段断言（选择器/SLK 状态机/
      K 值单元格布局 row*0x61+col/.db 翼/HDBFIELD+HDBENTRY 构造器/FUN_6f2d8970 填充体/
      FUN_6f2c1510 旗标打包/FUN_6f2844c0 模式 switch/通道对 6f30eda0/6f30ed20）
用法: python -I probe_e0229_slk_play.py <repo根> <输出摘要.txt>
"""
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe                    # noqa: E402

REPO = sys.argv[1] if len(sys.argv) > 1 else r"E:\MigratedData\WorkCode\CodeGame\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0229-slkdb-playchain.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = {
    "a": os.path.join(REPO, "evidence", "raw", "out-20261113120327-e0229a-discovery-wp92.json"),
    "b": os.path.join(REPO, "evidence", "raw", "out-20261113121745-e0229b-bodies-cwz4.json"),
    "c": os.path.join(REPO, "evidence", "raw", "out-20261113121927-e0229c-fill-sjdn.json"),
}

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def load_raw(path):
    with open(path, "rb") as fh:
        raw = fh.read()
    return raw, json.loads(raw.decode("utf-8"))


def norm(d_, idx):
    r = d_["results"][idx]
    return json.loads(r["result"]["content"][0]["text"])


def items_of(d_, idx):
    return norm(d_, idx)["normalized_result"]["items"]


def by_addr(d_, idx, addr):
    for it in items_of(d_, idx):
        if it["address"] == addr:
            return it
    return None


def main():
    game = Pe(GAME)
    d = game.data
    base = game.image_base
    tva, toff, tsz = game.text_span()
    tva = tva + base  # text_span 返回 RVA，本探针统一用 VA
    A("A. 目标 Game.dll sha256 %s（Pe image_base=%s .text %s..+%s）" % (
        GAME_SHA, hex(base), hex(tva), hex(tsz)))
    ck(hashlib.sha256(d).hexdigest() == GAME_SHA, "Game.dll sha256")

    def rd(va, n):
        o = game.off(va - base)
        return d[o:o + n]

    def u32(va):
        return struct.unpack("<I", rd(va, 4))[0]

    def fnstart(va):
        """cc-padding 前扫函数边界（本地近似，与桥 resolve 互证）。"""
        o = game.off(va - base)
        j = o
        while j > toff:
            if d[j - 1] == 0xCC and d[j - 2] == 0xCC and d[j - 3] == 0xCC:
                break
            j -= 1
        return tva + (j - toff)

    def imm32_refs(va, section="text"):
        """imm32 取址站（.text 或 .rdata/.data 全段字节扫）。"""
        pat = struct.pack("<I", va)
        out, st = [], 0
        if section == "text":
            hay = d[toff:toff + tsz]
            off0 = toff
            va0 = tva
        else:
            rva, ro, rs = game.rdata_span() if hasattr(game, "rdata_span") else (None,) * 3
            hay = d[ro:ro + rs]
            off0 = ro
            va0 = base + rva
        while True:
            j = hay.find(pat, st)
            if j < 0:
                break
            out.append(va0 + j)  # j 为 hay 内相对偏移
            st = j + 1
        return out

    def call_sites(target):
        """全 .text 直呼（e8 rel32 落点=target）站点。"""
        out = []
        for j in range(toff, toff + tsz - 5):
            if d[j] == 0xE8:
                disp = struct.unpack_from("<i", d, j + 1)[0]
                if tva + (j - toff) + 5 + disp == target:
                    out.append(tva + (j - toff))
        return out

    # ---------------- raw 载入与 subject 门 ----------------
    raws = {}
    for k, p in RAWS.items():
        raw, obj = load_raw(p)
        raws[k] = obj
        A("R. raw[%s] %s sha256 %s" % (k, os.path.basename(p),
                                       hashlib.sha256(raw).hexdigest()))
    subj_ok = 0
    subj_all = 0
    err_n = 0
    for k, obj in raws.items():
        for i, r in enumerate(obj["results"]):
            if r["call"]["tool"] == "open_binary":
                continue
            if r["result"].get("isError"):
                err_n += 1
                A("R. isError 如实记档: raw[%s]#%d %s %s" % (
                    k, i, r["call"]["tool"], json.dumps(r["call"]["args"])[:60]))
                continue
            txt = r["result"]["content"][0]["text"] if r["result"].get("content") else ""
            try:
                nr = json.loads(txt)
                sha = nr.get("subject", {}).get("digest", {}).get("sha256", "")
            except Exception:
                sha = "<parse_err>"
            subj_all += 1
            if sha == GAME_SHA:
                subj_ok += 1
    ck(subj_ok == subj_all,
       "三 raw 全部非 isError 结果 subject 钉 %d/%d" % (subj_ok, subj_all))
    ck(err_n == 4, "isError 恰 4（job-c cb-B/cb-C info+asm 未定义体，如实记档）")
    A("R. subject 哈希门: %d/%d 通过 + isError 4（另档）" % (subj_ok, subj_all))

    ob = json.loads(raws["a"]["results"][0]["result"]["content"][0]["text"])
    ck(GAME_SHA in json.dumps(ob), "job-a open_binary 返回体含目标哈希")

    # ---------------- §B1 选择器宿主字节面 ----------------
    A("")
    A("== §B1 选择器宿主 FUN_6f17c020（0x6f17c020..0x6f17c14a，桥 resolve 定界）==")
    sel = rd(0x6f17c060, 0x18)
    A("   0x6f17c060..: %s" % sel.hex())
    want_sel = bytes.fromhex("b9040100 00bab445 966f2bc8 85f651b9"
                             "ac45966f 0f45ca51".replace(" ", ""))
    ck(rd(0x6f17c060, len(want_sel)) == want_sel,
       "cmov 选择器字节与 E-0211 §4 登记逐字节一致")
    r = norm(raws["a"], 1)["normalized_result"]
    ck(r["procedure"]["address"] == "0x6f17c020" and r["found"],
       "桥 resolve 0x6f17c060 → FUN_6f17c020（体 0x6f17c020..0x6f17c14a）")
    selbody = by_addr(raws["b"], 0, "0x6f17c020")
    ptxt = selbody["pseudocode"]
    ck("DAT_6f9645ac" in ptxt and "DAT_6f9645b4" in ptxt,
       "选择器体引用 .slk@0x6f9645ac/.db@0x6f9645b4")
    ck('"HDATABASE"' in ptxt and ptxt.count("Ordinal_401") == 2,
       "双翼分配 Ordinal_401(100/0x68,\"HDATABASE\")")
    ck("FUN_6f17ac40" in ptxt and "FUN_6f17aa40" in ptxt,
       ".slk→FUN_6f17ac40(CSLKDatabase) / .db→FUN_6f17aa40(CDBDatabase)")
    ck("FUN_6f048c10" in ptxt, "读档原语 FUN_6f048c10（E-0211 同锚）")
    A("   语义：Ordinal_501 拼名（in_ECX 基名 + in_EDX≠0→\".db\" / =0→\".slk\"，0x104 缓冲）"
      "→FUN_6f048c10 读档→按扩展名分翼构造")

    # ---------------- §B2 SLK 状态机（桥伪码断言）----------------
    A("")
    A("== §B2 SLK 解析器状态机（FUN_6f17ad10 + 记录族，桥伪码）==")
    slk = by_addr(raws["b"], 0, "0x6f17ad10")["pseudocode"]
    ck('"ID;PWXL;N;E"' in slk and "Ordinal_508" in slk, "头记录 Ordinal_508 全等比较 ID;PWXL;N;E")
    for ch, fn in (("B", "FUN_6f17d4c0"), ("C", "FUN_6f17d580"), ("F", "FUN_6f17d620")):
        ck("'%s'" % ch in slk and fn in slk, "记录分发 %s→%s" % (ch, fn))
    ck("'E'" in slk, "E 记录=终止")
    ck("0xfffffc19" in slk and "0xfffffc1a" in slk, "错误码 -1001(头)/-1002(记录)")
    c610 = by_addr(raws["c"], 0, "0x6f17c610")["pseudocode"]
    ck("0x61" in c610, "K 值单元格寻址 row*0x61+col（0x61=97 列上限）")
    ck("(param_1 + 2)" in c610 and chr(39)+chr(92)+chr(34)+chr(39) in c610 and r"*pcVar2 = '\0'" in c610,
       "K 值引号剥离（跳过起始引号/终止引号 NUL 化）")
    ck("0xfffffc1b" in c610 and "0xfffffc1c" in c610, "K 值错误码 -1005/-1006（X/Y 游标未定）")
    d4c0 = by_addr(raws["b"], 0, "0x6f17d4c0")["pseudocode"]
    ck("0x184" in d4c0, "B 记录列状态数组 stride 0x184")
    ck("atoi" in d4c0 and "+ -1" in d4c0, "X/Y atoi 且 -1 化零基")
    d580 = by_addr(raws["b"], 0, "0x6f17d580")["pseudocode"]
    ck("'K'" in d580 and "FUN_6f17c610" in d580, "C 记录 K 子键→值解析")
    ck("FUN_6f17c740" in by_addr(raws["b"], 0, "0x6f17ad10")["pseudocode"],
       "行切分器 FUN_6f17c740（\\r/\\n 分隔+NUL 化+\\r\\n 前移）")
    A("   状态机：ID 头门(508 全等) → 行循环{'E'止/'N'跳/B/C/F 分发}；"
      "B: X/Y atoi -1 化（this+0x1c/+0x20 游标）、行末 FUN_6f17ca10(行数+1)、"
      "逐列 0x184 stride 写行号（this+0x14 列数组/0x24 列数/0x28 行数）；"
      "C: X/Y 省略携带（游标续用）+K→FUN_6f17c610；F: 仅 X/Y 游标；"
      "K 值: *(ptr)(列数组+(row*0x61+col)*4+4)=行内指针（原地 NUL，无拷贝），引号剥")

    # ---------------- §B3 .db 翼 + HDBFIELD/HDBENTRY ----------------
    A("")
    A("== §B3 .db 二进制翼 FUN_6f17aa40 + 命名构造器 FUN_6f17dca0 ==")
    aa40 = by_addr(raws["c"], 0, "0x6f17aa40")["pseudocode"]
    ck("CDBDatabase::vftable" in aa40, "CDBDatabase::vftable 直名")
    ck("'S'" in aa40 and "+ (int)param_1" in aa40, "8B 单元格 'S' 型指针重定基（+=文件基）")
    dca0 = by_addr(raws["c"], 0, "0x6f17dca0")["pseudocode"]
    ck('"HDBFIELD"' in dca0 and '"HDBENTRY"' in dca0, "HDBFIELD(列)/HDBENTRY(行) 双分配标签")
    ck("CRowOrColumn::vftable" in dca0 and "Ordinal_590" in dca0,
       "CRowOrColumn + Ordinal_590 哈希 + FUN_6f17cdd0 入表")
    ac40 = by_addr(raws["b"], 0, "0x6f17ac40")["pseudocode"]
    ck("CSLKDatabase::vftable" in ac40, "CSLKDatabase::vftable 直名")
    ck('"Database.cpp"' in ac40 and "0x13a" in ac40, "断言源 Database.cpp:0x13a")
    A("   .db 翼: 头 {u32 列@+0x18, u32 行@+0x19} + 单元格 8B stride {tag,u32}；"
      "FUN_6f17dca0: 列(行0='S')→HDBFIELD / 行(列0='S')→HDBENTRY，"
      "字段 {+8 哈希(590), +0x1c 名指针, +0x24 列/行号}")

    # ---------------- §B4 单元格取值 getter + 扩展名表消费 ----------------
    A("")
    A("== §B4 单元格 getter 0x6f17bff0 + 扩展名表 xref 三重消费 ==")
    g = rd(0x6f17bff0, 0x2c)
    ck(b"\x80\xf9\x49" in g, "getter 'I'(0x49) 整型支")
    ck(b"\x80\xf9\x46" in g and b"\xf3\x0f\x2c" in g, "getter 'F'(0x46) cvttss2si 浮点支")
    A("   0x6f17bff0: [eax] tag=='I'→[eax+4] / =='F'→cvttss2si([eax+4]) / else 0")
    exts = {".w3u": 0x6F965E70, ".w3b": 0x6F965E78, ".w3d": 0x6F965E80,
            ".w3a": 0x6F965E88, ".w3q": 0x6F965E90}
    for name, va in exts.items():
        xr = imm32_refs(va)
        ck(len(xr) == 3, "%s@%s 恰 3 引用站 %s" % (name, hex(va), [hex(x) for x in xr]))
    A("   每项=双校验编排(FUN_6f1c07e0/FUN_6f1cce00 内 2 站)+getter mov eax,imm32 1 站")
    ck(rd(0x6F68C920, 6) == bytes.fromhex("b8885e966fc3"),
       "getter 0x6f68c920 本地字节=mov eax,0x6f965e88(&.w3a);ret（E-0211 已录体复核）")
    for gva, ext in ((0x6F68C940, ".w3b"), (0x6F68C950, ".w3d"),
                     (0x6F68C970, ".w3u"), (0x6F68C980, ".w3q")):
        it = by_addr(raws["a"], 16, hex(gva))
        ck(it is not None and ("DAT_%x" % exts[ext]) in it["pseudocode"],
           "getter %s 体=return &%s@%s" % (hex(gva), ext, hex(exts[ext])))
    for gva in (0x6F68C920, 0x6F68C940, 0x6F68C950, 0x6F68C970, 0x6F68C980):
        cs = call_sites(gva)
        ck(cs == [], "getter %s 零直呼（虚分派消费）" % hex(gva))

    # ---------------- §B5 SLK/.db 消费端全表（桥 callers）----------------
    A("")
    A("== §B5 FUN_6f17c020 消费端（桥 procedure_callers 22 站）==")
    callers = norm(raws["b"], 1)["normalized_result"]
    ck(len(callers) == 22, "消费端 22 站")
    A("   " + ", ".join(callers))
    A("   族群：0x6f2a6810（地图列表带）/0x6f32f2c0..0x6f32f960 六站（皮肤/版本化名带 0x6f33 前带）/"
      "0x6f63b2f0/0x6f66b840/0x6f68edb0(AbilityData 装载 FUN_6f68ea50 内)/0x6f691190(UpgradeData)/"
      "0x6f6a4800/0x6f6c0670(CWEDatabase ctor)/0x6f6c5900(CUnitDB 装载序被调)/0x6f6d7640..0x6f6d7af0/"
      "0x6f6e12d0/0x6f7653d0..0x6f7656c0 四站（记录表带单例）")
    udb = by_addr(raws["b"], 9, "0x6f6c0380")["pseudocode"]
    for s in ("Units\\\\UnitUI", "Units\\\\UnitData", "Units\\\\UnitBalance",
              "Units\\\\UnitAbilities", "Units\\\\UnitWeapons"):
        ck(s in udb, "CUnitDB 装载序含 %s（Ghidra 双反斜杠形态）" % s)
    ck("CUnitDB::vftable" in udb, "CUnitDB::vftable 直名")
    wedb = by_addr(raws["c"], 0, "0x6f6c0670")["pseudocode"]
    ck("CWEDatabase::vftable" in wedb and "FUN_6f17c020" in wedb,
       "CWEDatabase ctor 调选择器装 .slk")
    ab_db = by_addr(raws["b"], 9, "0x6f68ea50")["pseudocode"]
    ck("../Data.h" in ab_db, "AbilityDB 惰性 getter 断言源 unit/../Data.h:0x74")
    up_db = by_addr(raws["b"], 9, "0x6f691190")["pseudocode"]
    ck("FUN_6f17c020" in up_db, "UpgradeDB 惰性 getter→FUN_6f17c020")
    A("   'Units\\AbilityData'@0x6fa4df60 引用站: FUN_6f68ea50/0x6f6bf400（桥 xref）")

    # ---------------- §B6 串锚（桥 search_strings 互证本地）----------------
    A("")
    A("== §B6 串锚互证 ==")
    ss_pwxl = norm(raws["a"], 6)["normalized_result"]
    ck(len(ss_pwxl) == 1 and ss_pwxl[0]["address"] == "0x6f9644a0",
       "PWXL 唯一命中 0x6f9644a0")
    ck(rd(0x6f9644a0, 11) == b"ID;PWXL;N;E", "本地字节 0x6f9644a0='ID;PWXL;N;E'")
    ss_slk = norm(raws["a"], 10)["normalized_result"]
    got = {x["address"]: x["value"] for x in ss_slk}
    ck(got.get("0x6f989c50") == "SMLoadCustomSLK" and got.get("0x6f989c60") == "SMUnloadCustomSLK",
       "SMLoadCustomSLK/SMUnloadCustomSLK 串在档")
    ck(got.get("0x6fb8163c") == ".?AVCSLKDatabase@@", "CSLKDatabase RTTI 串在档")
    xr_load = norm(raws["b"], 5)["normalized_result"]
    xr_unload = norm(raws["b"], 6)["normalized_result"]
    ck(xr_load == ["0x6f33a0b2"] and xr_unload == ["0x6f33a0cb"],
       "SMLoad/UnloadCustomSLK 引用站 0x6f33a0b2/0x6f33a0cb（0x6f339xx 版本化名带）")
    for va, tag in ((0x6F964570, "Database.cpp"), (0x6F964538, "HDBENTRY")):
        xr = norm(raws["a"], 2 if va == 0x6F964570 else 3)["normalized_result"]
        A("   %s@%s 桥 xref: %s" % (tag, hex(va), xr))
    dbx = imm32_refs(0x6F964570)
    A("   Database.cpp 本地 imm32 出现点: %s（桥 xref=0x6f17acad/0x6f17bc67，"
      "桥记指令域起点=本地 imm32 域-1）" % [hex(x) for x in dbx])
    ck(all(any(abs(x - b) <= 1 for x in dbx) for b in (0x6F17ACAD, 0x6F17BC67)),
       "Database.cpp 本地 imm32 与桥 xref ±1 对合")

    # ---------------- §C1 Play 处理链体（桥伪码断言）----------------
    A("")
    A("== §C1 Skirmish Play 链（FUN_6f2da110〔E-0123 在库〕→FUN_6f2d8970 填充体）==")
    fill = by_addr(raws["a"], 22, "0x6f2d8970")
    fp = fill["pseudocode"]
    ck("0x200" in fp and "Ordinal_289" in fp and "FUN_6f76ed90" in fp,
       "门: param_3&0x200→Ordinal_289(0,path,1) / else FUN_6f76ed90（E-0212 锚①同形）")
    ck("0x104" in fp, "路径拷贝 0x104")
    ck("FUN_6f30eda0" in fp and "FUN_6f30e610" in fp,
       "尾通知对 FUN_6f30eda0(*this,0)+FUN_6f30e610（E-0214 家族契约同形）")
    ck("FUN_6f7c0f10" in fp and "FUN_6f7c0c20" in fp, "EvtTimer 布防对（E-0165/E-0214 同族）")
    fc = norm(raws["a"], 23)["normalized_result"]
    ck(fc == ["0x6f2da110"], "FUN_6f2d8970 唯一 caller=FUN_6f2da110（Skirmish Play）")
    A("   字段族（桥伪码）: +0=param_1/+4=param_8/+8=param_5(byte)/+0xc=param_3/"
      "+0x10=param_4(旗标)/+0x14=路径 0x104/+0x118=param_9(缺省 FUN_6f090b00(0x10))/"
      "+0x128=param_6/+0x12c=param_7；ret 1/0；c2 24 00=9 参 stdcall")
    f2 = by_addr(raws["a"], 22, "0x6f2c1510")["pseudocode"]
    for bits in ("0x600", "0x40", "0x10000", "0x40000", "0x20000", "0x30", "0x20",
                 "0x400000"):
        ck(bits in f2, "旗标打包含 %s" % bits)
    ck("| 8" in f2 and "| 1;" in f2 and "| 2;" in f2 and "| 4;" in f2,
       "观察者类型位 8/1/2/4（switch case 0..3）")
    fc2 = norm(raws["a"], 25)["normalized_result"]
    ck(set(fc2) == {"0x6f2cd000", "0x6f2cd6f0", "0x6f2da110"},
       "FUN_6f2c1510 callers={LMCreate Play 主路 6f2cd000, 6f2cd6f0, Skirmish Play 6f2da110}")
    be = by_addr(raws["a"], 22, "0x6f0be360")["pseudocode"]
    ck("0x1d4" in be, "FUN_6f0be360=[this+0x1d4]&bit 位测")
    mv = by_addr(raws["a"], 22, "0x6f292200")["pseudocode"]
    ck("0x48" in mv and "FUN_6f291e10" in mv, "FUN_6f292200=地图项 +0x48∉{5,6} 门")

    # ---------------- §C2 模式 switch + cb-A + 模式设置体 ----------------
    A("")
    A("== §C2 CTestGameSetup 模式 switch FUN_6f2844c0 + FUN_6f2846e0 ==")
    sw = by_addr(raws["b"], 10, "0x6f2844c0")["pseudocode"]
    for case, fn in (("0", "FUN_6f284120"), ("1", "FUN_6f2846e0"), ("2", "FUN_6f284550"),
                     ("3", "FUN_6f285080"), ("4", "FUN_6f284c30"), ("5", "FUN_6f2848a0")):
        ck("case %s" % case in sw and fn in sw, "switch[%s]→%s" % (case, fn))
    cs44c0 = call_sites(0x6F2844C0)
    ck(cs44c0 == [], "FUN_6f2844c0 零直呼（vtable 槽 0x6f9756e4）")
    mo = by_addr(raws["b"], 10, "0x6f2846e0")["pseudocode"]
    ck("FUN_6f284590" in mo and "DAT_6fb69028 = 2" in mo and "FUN_6f30eda0" in mo,
       "FUN_6f2846e0=FUN_6f284590+DAT_6fb69028=2+FUN_6f30eda0 通知+[in_ECX+600]=1")
    cba = by_addr(raws["b"], 10, "0x6f284590")["pseudocode"]
    ck("FUN_6f30fa20(0)" in cba and "FUN_6f30fa20(1)" in cba,
       "cb-A 头=FUN_6f30fa20(0)/(1) 注销对（E-0102 注销链）")
    ck("FUN_6f090b00(0x100)" in cba and "FUN_6f29e8f0(0,0,0,4,1)" in cba,
       "cb-A 失败支=弹窗 0x100+错误框")
    ck(norm(raws["c"], 5)["normalized_result"]["body"]["total_bytes"] == 240, "FUN_6f284590 体 240B（0x6f284590..0x6f28467f）")

    # ---------------- §C3 未定义体三连（本地字节）----------------
    A("")
    A("== §C3 未定义代码区三体直呼 FUN_6f2856d0（桥 resolve=not_in_procedure）==")
    res6d0 = norm(raws["a"], 31)["normalized_result"]
    ck(set(res6d0) == {"0x6f2846d0", "0x6f284780", "0x6f2847e0"},
       "桥 xrefs FUN_6f2856d0 = 三站")
    ck(norm(raws["c"], 6)["normalized_result"]["found"] is False, "0x6f2846d0 桥 resolve=not_in_procedure（未定义体）")
    for site, pushes in ((0x6F2846D0, (1, 1, 3)), (0x6F284780, (0, 0, 3)),
                         (0x6F2847E0, (1, 0, 5))):
        o = game.off(site - base) - 16  # 三 push imm8(6B)+push esi+lea+mov+push+lea 恰 16B
        got = (d[o + 1], d[o + 3], d[o + 5])
        ck(d[o] == 0x6A and d[o + 2] == 0x6A and d[o + 4] == 0x6A and
           d[o + 6] == 0x56 and d[o + 12] == 0x51 and d[o + 16] == 0xE8
           and got == pushes,
           "站点 %s push 序 %s + e8→FUN_6f2856d0" % (hex(site), pushes))
        disp = struct.unpack_from("<i", d, o + 17)[0]
        ck(tva + (o + 16 - toff) + 5 + disp == 0x6F2856D0, "call 落点校验 %s" % hex(site))
    A("   三体形态同 E-0149 双孪生族：FUN_6f30e020(0,[esi+0x1c],[esi+0x18]) glue-data 查询"
      "→push 三立即（第三位=E-0212 param_3 分流位 3/3/5）→call FUN_6f2856d0→"
      "mov eax,1 收尾（0x6f2846xx/0x6f2847xx 未定义带，Ghidra 无函数体）")

    # ---------------- §C4 注册面板 + 自注册（本地字节解码，对齐指令游标）----------------
    A("")
    A("== §C4 FUN_6f2856d0 尾部注册面板 + FUN_6f2847f0 自注册（本地字节）==")

    def walk_sends(win_start, win_end):
        """对齐游标走 [win_start,win_end)：吃 push imm8/imm32/r8、mov e?x imm32、
        call/jmp rel32、jcc rel8、其它按 1B 前进。返回发送五元组列表
        (site, edx_fn, ecx_key, call_site)。"""
        out = []
        j = game.off(win_start - base)
        endj = game.off(win_end - base)
        cur_edx = cur_ecx = None
        while j < endj:
            b_ = d[j]
            va = tva + (j - toff)
            if b_ == 0xBA:
                cur_edx = struct.unpack_from("<I", d, j + 1)[0]
                j += 5
            elif b_ == 0xB9:
                cur_ecx = struct.unpack_from("<I", d, j + 1)[0]
                j += 5
            elif b_ == 0x68:
                j += 5
            elif b_ == 0xE8:
                disp = struct.unpack_from("<i", d, j + 1)[0]
                tgt = tva + (j - toff) + 5 + disp
                if tgt == 0x6F30ED20:
                    out.append((va, cur_edx, cur_ecx))
                j += 5
            elif b_ == 0xE9:
                j += 5
            elif b_ == 0xEB:
                j += 2
            elif 0x70 <= b_ <= 0x7F:
                j += 2
            elif b_ in (0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x90):
                j += 1
            else:
                j += 1
        return out

    sends_panel = walk_sends(0x6F285956, 0x6F2859D8)
    for site, fn, key in sends_panel:
        A("   发送站 %s: edx=%s ecx=%s" % (hex(site), hex(fn) if fn else "-",
                                          hex(key) if key else "-"))
    ck(len(sends_panel) == 5, "尾部 FUN_6f30ed20 五连发送")
    fns_got = {fn for _, fn, _ in sends_panel}
    want_fns = {0x6F2851A0, 0x6F285370, 0x6F285340, 0x6F285400, 0x6F2848D0}
    ck(want_fns.issubset(fns_got),
       "面板 fn 集 ⊇ {FUN_6f2851a0, twinA 0x6f285370, 0x6f285340, twinB 0x6f285400, FUN_6f2848d0}")
    keys_got = {key for _, _, key in sends_panel if key is not None}
    ck(keys_got == {0x40090079, 0x4009007A, 0x4009007E},
       "面板键集 {0x40090079, 0x4009007a, 0x4009007e}")
    f7f0 = rd(0x6F2847F0, 0x62)
    ck(struct.pack("<I", 0x6F285370) in f7f0 and struct.pack("<I", 0x6F2847F0) in f7f0
       and struct.pack("<I", 0x6F2851A0) in f7f0,
       "FUN_6f2847f0 自注册带 {twinA, self, FUN_6f2851a0}")
    ck(struct.pack("<I", 0x40090081) in f7f0, "FUN_6f2847f0 键 0x40090081（自注册）")
    A("   FUN_6f2847f0: call×2(0x6f2816xx 就绪族)→push [esi+0x10]→"
      "mov edx<fn>;mov ecx<key>;call 0x6f30ed20 三连"
      "{twinA→0x4009007a, self→0x40090081, FUN_6f2851a0→0x40090079}")
    ck(rd(0x6F2846F6, 10) == bytes.fromhex("c7052890b66f02000000"),
       "FUN_6f2846e0 写 DAT_6fb69028=2（mov dword [0x6fb69028],2）")

    # ---------------- §C5 cb-B/cb-C 注册宿主（桥+本地）----------------
    A("")
    A("== §C5 cb-B(0x6f284730)/cb-C(0x6f284790) 注册宿主（桥体+本地字节）==")
    hb = by_addr(raws["b"], 10, "0x6f283430")
    ck(hb is not None and "FUN_6f30ed20" in hb["pseudocode"], "FUN_6f283430 体在档")
    ck(rd(0x6F28344B, 5) == bytes.fromhex("ba3047286f"), "0x6f28344c 站 mov edx,0x6f284730(cb-B)")
    ck(struct.pack("<I", 0x40090078) in rd(0x6F283450, 0x18), "cb-B 键 0x40090078")
    ck(rd(0x6F283DE0, 5) == bytes.fromhex("ba9047286f"), "0x6f283de1 站 mov edx,0x6f284790(cb-C)")
    hc = by_addr(raws["b"], 10, "0x6f283dc0")
    ck(hc is not None and "FUN_6f30ed20" in hc["pseudocode"], "FUN_6f283dc0 体在档")
    ck(rd(0x6F283DC3, 5) == bytes.fromhex("bac03d286f"), "FUN_6f283dc0 自送 mov edx,self")
    ck(struct.pack("<I", 0x40090072) in rd(0x6F283DC0, 0x18), "FUN_6f283dc0 键 0x40090072")
    chb = norm(raws["b"], 14)["normalized_result"]
    ck(set(chb) == {"0x6f2c4280", "0x6f2d63f0"}, "FUN_6f283430 callers=glue 带 {6f2c4280,6f2d63f0}")
    A("   cb-B/cb-C 本体（0x50B×2，未定义代码区，桥 info/asm isError 如实记档）："
      "三 push 立即+call FUN_6f2856d0 形（§C3 三站之二）；"
      "注册：FUN_6f283430 双送 cb-B(0x40090078,{0,0}/{1,0})、FUN_6f283dc0 自送 0x40090072+"
      "[this+0x14]==1 时送 cb-C(0x40090078,{0,0})")

    # ---------------- §C6 通道对 + 键普查 ----------------
    A("")
    A("== §C6 通道对 FUN_6f30eda0/FUN_6f30ed20 + 0x4009 键普查 ==")
    eda0 = by_addr(raws["b"], 10, "0x6f30eda0")["pseudocode"]
    ed20 = by_addr(raws["b"], 10, "0x6f30ed20")["pseudocode"]
    ck("FUN_6f04efb0" in eda0 and "FUN_6f311ae0" in eda0, "FUN_6f30eda0=6f04efb0+6f311ae0（E-0109 同锚）")
    ck("FUN_6f04efb0" in ed20 and "FUN_6f3119c0" in ed20, "FUN_6f30ed20=6f04efb0+6f3119c0（姊妹原语）")
    senders = norm(raws["b"], 12)["normalized_result"]
    ck(len(senders) == 18, "FUN_6f30ed20 调用方 18 站")
    A("   " + ", ".join(senders))
    keycnt = {}
    for j in range(toff, toff + tsz - 5):
        if d[j] == 0xB9:
            v = struct.unpack_from("<I", d, j + 1)[0]
            if 0x40090000 <= v <= 0x4009FFFF:
                keycnt.setdefault(v, []).append(tva + (j - toff))
    fam = {k: v for k, v in keycnt.items() if 0x40090072 <= k <= 0x40090081}
    A("   0x40090072..81 键站表: " + "; ".join(
        "%s×%d" % (hex(k), len(v)) for k, v in sorted(fam.items())))
    ck(0x40090078 in fam and 0x40090081 in fam and 0x4009007E in fam,
       "会话启动键族 {0x40090078, 0x40090081, 0x4009007e} 在档")

    # ---------------- §C7 vtable 槽 → RTTI 定名 ----------------
    A("")
    A("== §C7 三 switch 器 vtable 槽 RTTI 定名 ==")

    def rtti_name_of_col(col_va):
        o = game.off(col_va - base)
        ptd = struct.unpack_from("<I", d, o + 12)[0]  # pTypeDescriptor（本 PE 存全 VA）
        to = game.off(ptd - base)
        e = d.find(b"\x00", to + 8)
        return d[to + 8:e].decode("latin1")

    for slot, col, want in ((0x6F975564, 0x6FA7E7BC, ".?AVCNetGlueGameSetup@@"),
                            (0x6F9755D8, 0x6FA7E80C, ".?AVCNetGlueTeamGameSetup@@"),
                            (0x6F9756E4, 0x6FA7E8A8, ".?AVCTestGameSetup@@")):
        ck(u32(slot - 16) == col, "%s 槽前 COL=%s" % (hex(slot), hex(col)))
        ck(rtti_name_of_col(col) == want, "%s 类名 %s" % (hex(slot), want))
    A("   FUN_6f2843d0@0x6f975564(CNetGlueGameSetup)/FUN_6f284470@0x6f9755d8"
      "(CNetGlueTeamGameSetup)/FUN_6f2844c0@0x6f9756e4(CTestGameSetup)"
      "——COL pTypeDescriptor 为全 VA 形（本 PE 特例，E-0031 体系注记）")

    # ---------------- §C8 启动体侧定案复核 ----------------
    A("")
    A("== §C8 启动体/派发宿主引用站复核（与 E-0212 ⑨闭合一致）==")
    xr48d0 = norm(raws["a"], 32)["normalized_result"]
    ck(set(xr48d0) == {"0x6f284908", "0x6f2859a5"}, "FUN_6f2848d0 xrefs={0x6f284908, 0x6f2859a5}")
    ck(rd(0x6F2859A5, 6) == bytes.fromhex("bad048286f57"), "0x6f2859a5=mov edx,FUN_6f2848d0;push edi")
    A("   面板第五发送：push edi;push 0;mov edx,FUN_6f2848d0;mov ecx,0x4009007e;"
      "call FUN_6f30ed20——启动体以键 0x4009007e 送入通道（非直接调用）")

    A("")
    A("── 断言 %d/%d ──" % (CK["p"], CK["p"] + CK["f"]))
    with open(OUT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(L) + "\n")
    print("wrote %s (%d pass / %d fail)" % (OUT, CK["p"], CK["f"]))


if __name__ == "__main__":
    main()
