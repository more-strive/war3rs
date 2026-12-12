#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279i 主探针（AUDIO-EV9 纯取证窗 2026-12-12，音频台账轮 26）：splatkeys 同名重复向量族登记
（e0279.md 消费注记六 甲「未入档——待取证窗探针登记后方可作验收向量」清账＋乙 查询名串比对向量）。
  S0 身份（Game.dll e04d1716… 哈希门）＋EV5 三笔 raw 文件 sha256 重钉（连续性门）；
  S1 字节钉（零桥 capstone）：GetOrCreate FUN_6f769790（e0279d_static 2b:getorcreate-body 同组重钉）
     ＋GetOrAdd FUN_6f7682d0 直调 callee 普查＝{惰建,保桶}、工厂＝间接虚槽（零查找支面，本窗新）
     ＋查询 FUN_6f76a410 哈希∧Ordinal_509 双门重钉＋caller 站；EV5 伴从体/扩容体三段 sha256 重钉
     （同一二进制连续性）；stpl.h 串钉；
  S2 raw 对拍（零桥复读，零 REA job）：raw pl0o results[4]＝GetOrAdd 装配（CALL 全谱恰
     {0x6f767470,0x6f7690b0}＋间接 [EDX+4]＝工厂；CMP 全谱恰掩码门一条＝零哈希比对支）＋
     results[5]＝保桶体装配（CALL 恰扩容站＋CMP 三站）＋raw t8ag results[2]＝工厂装配
     （零 CMP 指令＝体内零比较面；CALL 恰 {Ordinal_401 thunk, ctor}；头插五 store 站）；
  S3 语义模型（EV5 模型忠实转录扩展）：先全量复现 e0279e 摘要 v1–v5（模型正确性门），再扩
     同名重复向量族＝V6 v2 态续调同名 GetOrCreate（甲·注册必建新节点）／V7 同名连调扩容点
     （cache 轨逐调用表；首次扩容＝续调第 7 次＝T4 重放全程第 9 次 GetOrAdd＝轮 19 散文「第 9 次」
     计数基对合）／V8 覆写态（写侧同名＝无就地覆写、最新节点记录胜、旧节点滞留链上）／
     V9 查询态（同名命中取链头最新＋缺席 miss＋惰建前早退）／V10 乙·同名异串哈希碰撞查询
     （引擎双门 miss 对偶＝产品仅比哈希假命中；碰撞对确定性搜索＋机械钉）。
钉值纪律：期望值机械引用在档 raw/摘要/bench 断言（先复现 v1–v5 后扩展）；零 REA job、零 unicorn。
用法：python -I probe_e0279i_audio_ev9.py [--write]
摘要：evidence/summaries/e0279i-audio-ev9.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import json
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279i-audio-ev9.txt")
# EV5 三笔 raw（连续性门：文件 sha256 重钉＝e0279e 摘要 L2–4 同值）
RAW3 = [
    ("e0279e-grow-body", "out-20261210132710-e0279e-grow-body-svg6.json",
     "46c6b6d7eb05dd81e3a1539c8e0cda9cd131d4ddf658cf2b3ec32c7c7d5a0716"),
    ("e0279e-grow-body-b", "out-20261210133449-e0279e-grow-body-b-pl0o.json",
     "e573ffc0b33efe5aaabb2630065f5250c0de0b6f16c319cbf183a0c0b4a492a1"),
    ("e0279e-grow-body-c", "out-20261210133658-e0279e-grow-body-c-t8ag.json",
     "cdc007a82c059354474ac6ffdd7326d25c056081df7989d7044ef0019f411754"),
]
RAW_PL0O = os.path.join(ROOT, "evidence", "raw", "out-20261210133449-e0279e-grow-body-b-pl0o.json")
RAW_T8AG = os.path.join(ROOT, "evidence", "raw", "out-20261210133658-e0279e-grow-body-c-t8ag.json")
GET_OR_CREATE = 0x6F769790   # GetOrCreate＋intern（e0293 摘要 L66+ 伪码；e0279d 2b 同组钉）
GET_OR_ADD = 0x6F7682D0      # GetOrAdd 核（pl0o results[4]）
QUERY = 0x6F76A410           # 开链查询（e0293 摘要 L41–64 伪码；e0279d 2b 同组钉）
PROBE_FN = 0x6F7690B0        # 保桶体（pl0o results[5]）
FACTORY = 0x6F767DB0         # vt+4 节点工厂（t8ag results[2]）
GROW = 0x6F765B80            # 扩容重分布体（EV5 正身）
LAZY = 0x6F767470            # 惰建规范站
STPL_H = 0x6F9518FC          # Storm stpl.h 源路径串
GROW_SEGS = [
    (0x6F765B80, 0x6F765CC9, "5a62813d959fca97828453b688922fd829fde38faafc4a5bb4edf5bc1961aa89"),
    (0x6F765CD0, 0x6F765D33, "64db2c0a3b1406f54e2c9426681a319421e4ea00f52f38c6ead85647cafbefdf"),
    (0x6F765D71, 0x6F765DAA, "2e9fd69e39654fee88132454d2599ed9db633bb63bb6ccdcdb1770eb67e16879"),
]
COMPANION = [
    (0x6F7690B0, 0x6F76913A, 138, "d86709e901819a6ea765f62794e1115ca354212e62312dad476f9b3710fec690"),
    (0x6F76CDF0, 0x6F76CE33, 67, "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa"),
    (0x6F76BE60, 0x6F76BF55, 245, "87f084c35185b73ac5e6f85500e3b2ba70d695e59154645cede40ac66a227de0"),
    (0x6F76ADE0, 0x6F76AF20, 320, "54f02e3cb011f775348f721ef8b66578d522f1cf2dc039b229a0228c28b497b3"),
    (0x6F767DB0, 0x6F767E60, 176, "a4df8167fbfdd15e1778bc283cda56822a328b628f715887e3a329f83cf6f3ad"),
]
# e0279d_static 2b:getorcreate-body 同组钉（GetOrCreate＝哈希→GetOrAdd→+8=哈希→+0x1c intern）
GET_OR_CREATE_PINS = [
    (0x6F769799, "push", "ebx"), (0x6F76979C, "call", "0x6f120694"),
    (0x6F7697AC, "call", "0x6f7682d0"), (0x6F7697B3, "mov", "[edi+8],esi"),
    (0x6F7697C3, "push", "0xad7"), (0x6F7697C8, "push", "0x6f9518fc"),
    (0x6F7697D3, "push", "0xad8"), (0x6F7697D8, "push", "0x6f9518fc"),
    (0x6F7697DD, "push", "ebx"), (0x6F7697DE, "call", "0x6f120688"),
    (0x6F7697E3, "mov", "[edi+0x1c],eax"), (0x6F7697EC, "ret", "0xc")]
# e0279d_static 2b:getoradd-body 同组钉（惰建→探桶→vt+4 工厂→MRU 重挂）
GET_OR_ADD_PINS = [
    (0x6F7682D8, "cmp", "[esi+0x24],-1"), (0x6F7682DC, "jne", "0x6f7682e3"),
    (0x6F7682DE, "call", "0x6f767470"), (0x6F7682ED, "push", "edi"),
    (0x6F7682EE, "call", "0x6f7690b0"), (0x6F768310, "call", "dword ptr [edx+4]"),
    (0x6F768352, "mov", "ecx,[esi+8]"), (0x6F768363, "mov", "[esi+8],edx")]
# e0279d_static 2b:query-body 同组钉（mask 早退→Ordinal_590→桶头→哈希门→Ordinal_509 名门→走查→ret 4）
QUERY_PINS = [
    (0x6F76A414, "mov", "ebx,ecx"), (0x6F76A416, "cmp", "[ebx+0x24],-1"),
    (0x6F76A41A, "jne", "0x6f76a423"), (0x6F76A41C, "xor", "eax,eax"),
    (0x6F76A420, "ret", "4"), (0x6F76A428, "call", "0x6f120694"),
    (0x6F76A42D, "mov", "edi,eax"), (0x6F76A431, "and", "ecx,[ebx+0x24]"),
    (0x6F76A43A, "mov", "esi,[ecx+edx*4+8]"), (0x6F76A442, "cmp", "[esi+8],edi"),
    (0x6F76A44F, "push", "[esi+0x1c]"), (0x6F76A452, "call", "0x6f120682"),
    (0x6F76A469, "mov", "esi,[eax+esi+4]"), (0x6F76A47B, "mov", "eax,esi"),
    (0x6F76A480, "ret", "4")]
ORD_590_THUNK = 0x6F120694   # Storm Ordinal_590（名串哈希）
ORD_509_THUNK = 0x6F120682   # Storm Ordinal_509（名串比对）
THUNK_401 = 0x6F120628       # Storm Ordinal_401（分配）
CTOR = 0x6F75F8B0            # CSplatKeys ctor
FACTORY_STORES = [0x6F767E29, 0x6F767E3A, 0x6F767E3C, 0x6F767E55, 0x6F767E57]  # 头插五 store 站（EV5 s3）

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def fnv(s):
    """引擎键哈希（e0279d bench fnv 机械转录；T2 真节点+8 验证；增补⑰⑥＝(h^byte)×0x01000193）。"""
    h = 0x811C9DC5
    for ch in s.encode("latin-1"):
        h = ((h ^ ch) * 0x01000193) & 0xFFFFFFFF
    return h


class XS:
    """xorshift32（自带确定性 PRNG＝无 stdlib 依赖跨版本钉；种子 0x0279）。"""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF or 1

    def next(self):
        x = self.x
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.x = x
        return x


ALPHA = "abcdefghijklmnopqrstuvwxyz0123456789"


def collision_pair():
    """同名异串 fnv-32 碰撞对（确定性搜索：种子 0x0279 xorshift32、8 字符名逐字符抽取）。"""
    rng = XS(0x0279)
    seen = {}
    i = 0
    while True:
        nm = "".join(ALPHA[rng.next() & 31] for _ in range(8))
        h = fnv(nm)
        if h in seen:
            return seen[h], nm, h, i
        seen[h] = nm
        i += 1


def parse_asm(text):
    """raw procedure_assembly 行解析：[(addr, MNEMONIC, line)]。"""
    rows = []
    for line in text.splitlines():
        m = re.match(r"^0x([0-9a-f]+):\s*([A-Z]+)", line)
        if m:
            rows.append((int(m.group(1), 16), m.group(2), line))
    return rows


def raw_ev(path, idx):
    d = json.load(open(path, encoding="utf-8"))
    return json.loads(d["results"][idx]["result"]["content"][0]["text"])


# ---------------------------------------------------------------- S0 身份＋raw 连续性
def s0_identity(check, w):
    img = Image(DLL)
    check("s0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    w("身份：Game.dll sha256=%s（sha256sum 开窗实跑一致）；基准 War3.exe 487622df…" % DIGEST)
    ids = {}
    for tag, fn, sha in RAW3:
        p = os.path.join(ROOT, "evidence", "raw", fn)
        d = hashlib.sha256(open(p, "rb").read()).hexdigest()
        ev0 = json.loads(json.load(open(p, encoding="utf-8"))["results"][1]["result"]["content"][0]["text"])
        check("s0:raw-%s" % tag, d == sha, "%s %s" % (d[:16], sha[:16]))
        ids[fn] = ",".join(json.loads(r["result"]["content"][0]["text"]).get("evidence_id", "")[:12]
                           for r in json.load(open(p, encoding="utf-8"))["results"][1:])
        w("raw 连续性：%s sha256=%s（e0279e 摘要同值）evidence_id 前 12=%s"
          % (fn, d, ids[fn]))
    return img


# ---------------------------------------------------------------- S1 字节钉
def s1_pins(img, check, w):
    for a, b, sha in GROW_SEGS:
        o1, o2 = img.off(a), img.off(b)
        d = img.data[o1:o2]
        check("s1:growseg-%08x" % a, hashlib.sha256(d).hexdigest() == sha and len(d) == b - a,
              "%d %s" % (len(d), hashlib.sha256(d).hexdigest()[:16]))
    for a, b, n, sha in COMPANION:
        o1, o2 = img.off(a), img.off(b)
        d = img.data[o1:o2]
        check("s1:digest-%08x" % a, len(d) == n and hashlib.sha256(d).hexdigest() == sha,
              "%d %s" % (len(d), hashlib.sha256(d).hexdigest()[:16]))
    w("同一二进制连续性：EV5 扩容体三段（329+99+57=485B）＋五伴从体（保桶 138B/cell 清空 67B/"
      "resize 245B/容量扩 320B/工厂 176B）sha256 全数重钉同值＝本窗字节面与 e0279e 同一目标。")
    check("s1:getorcreate", S.pins(img, GET_OR_CREATE, GET_OR_CREATE_PINS, span=0x100) and
          img.cstr(STPL_H, 80) == "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h",
          "pins/cstr")
    w("GetOrCreate FUN_6f769790（thiscall ECX=宿主, 栈=[名,param_2,param_3] ret 0xc；"
      "e0279d_static 2b:getorcreate-body 同组重钉）：0x6f769799 push 名→0x6f76979c CALL Ordinal_590"
      "（哈希先行）→0x6f7697ac CALL FUN_6f7682d0＝**无条件 GetOrAdd**（入口到调用站零条件转移）→"
      "0x6f7697b3 [节点+8]:=哈希→intern 支（+0x1c 异指针才 Ordinal_403 释放旧＋Ordinal_507 strdup 新；"
      "stpl.h 0xad7/0xad8）——**零查找支＝同名重复必建新节点**的调用序字节面。")
    check("s1:getoradd", S.pins(img, GET_OR_ADD, GET_OR_ADD_PINS, span=0xA0), "pins")
    calls, jmps = S.direct_callees(img, GET_OR_ADD)
    check("s1:getoradd-callees", calls == [LAZY, PROBE_FN] and jmps == [],
          "%s %s" % ([hex(x) for x in calls], [hex(x) for x in jmps]))
    sites = S.e8_sites(img, GET_OR_ADD)
    check("s1:getoradd-sites", sites == [0x6F76336B, 0x6F76973F, 0x6F7697AC],
          [hex(x) for x in sites])
    check("s1:getoradd-host", img.host_entry(0x6F7697AC) == GET_OR_CREATE, hex(img.host_entry(0x6F7697AC) or 0))
    w("GetOrAdd FUN_6f769790→FUN_6f7682d0 直调面（本窗新钉）：E8 全库直调站恰 3＝{0x6f76336b, "
      "0x6f76973f, 0x6f7697ac∈FUN_6f769790}；FUN_6f7682d0 体直调 callee 恰 {FUN_6f767470 惰建, "
      "FUN_6f7690b0 保桶}、零尾跳——工厂＝vt+4 间接虚槽（0x6f768310 call dword ptr [edx+4]）＝"
      "查/建不分（CSplatKeys 工厂体内零比较，见 s2:t8ag-factory）＝**GetOrAdd 每调必建新节点头插、"
      "零哈希比对支**。")
    check("s1:query", S.pins(img, QUERY, QUERY_PINS, span=0x74) and
          S.e8_sites(img, QUERY) == [0x6F764789, 0x6F7647E7] and
          all(img.host_entry(x) == 0x6F7646D0 for x in S.e8_sites(img, QUERY)), "pins/callers")
    w("查询 FUN_6f76a410（thiscall ECX=宿主, 栈=[名] ret 4；e0279d_static 2b:query-body 同组重钉）："
      "mask==-1 早退（0x6f76a416 cmp/0x6f76a420 ret）→Ordinal_590 哈希（0x6f76a428）→桶头 "
      "（0x6f76a43a [桶基+idx*0xc+8]）→**双门＝节点+8==哈希（0x6f76a442 cmp）∧Ordinal_509(节点+0x1c,名)"
      "（0x6f76a44f/0x6f76a452）**→走查（0x6f76a469）→命中返节点／链尽返 0；E8 调用站恰 2 全在 "
      "SPL/FPT 臂 FUN_6f7646d0（e0279d 同值）。")


# ---------------------------------------------------------------- S2 raw 对拍
def s2_raw(check, w):
    e = raw_ev(RAW_PL0O, 4)
    text = e["normalized_result"]
    rows = parse_asm(text)
    check("s2:getoradd-head", rows and rows[0][0] == GET_OR_ADD and rows[0][1] == "PUSH", text.splitlines()[0])
    targets = [(hex(a), l.split("CALL ")[1].strip()) for a, m, l in rows if m == "CALL"]
    direct = [t for t in targets if t[1].startswith("0x")]
    indirect = [t for t in targets if not t[1].startswith("0x")]
    check("s2:getoradd-calls", direct == [("0x6f7682de", "0x6f767470"), ("0x6f7682ee", "0x6f7690b0")] and
          indirect == [("0x6f768310", "dword ptr [EDX + 0x4]")], str(targets))
    cmps = [(hex(a), l.split(":")[1].strip()) for a, m, l in rows if m == "CMP"]
    check("s2:getoradd-cmp", cmps == [("0x6f7682d8", "CMP dword ptr [ESI + 0x24], -0x1")], str(cmps))
    tests = [hex(a) for a, m, _l in rows if m == "TEST"]
    check("s2:getoradd-test-null", tests == ["0x6f7682f3", "0x6f768315", "0x6f768325", "0x6f76832c"],
          str(tests))
    check("s2:getoradd-no509", "0x6f120682" not in text and "0x6f120694" not in text and
          "0x6f120688" not in text, "Ordinal_509/590/507 零出现")
    check("s2:getoradd-ret", rows[-1][1] == "RET" and "RET 0xc" in rows[-1][2], rows[-1][2])
    pinned = all(any(a == pa and m == pm.upper() for a, m, _l in rows) for pa, pm in
                 ((0x6F7682D8, "cmp"), (0x6F7682DE, "call"), (0x6F7682EE, "call"), (0x6F768310, "call")))
    check("s2:getoradd-pins", pinned, "raw 行级对拍")
    w("raw 对拍（pl0o results[4]＝FUN_6f7682d0 装配 ev_95b108796…，64 行）：CALL 全谱恰 "
      "{0x6f7682de→0x6f767470 惰建, 0x6f7682ee→0x6f7690b0 保桶}＋间接 0x6f768310 CALL dword ptr "
      "[EDX+0x4]＝工厂；CMP 全谱恰 0x6f7682d8 掩码门一条；TEST 四条全为寄存器空判；Ordinal_509/590/"
      "507 thunk 零出现——**raw 侧零哈希比对支＝甲面第二通道闭合**（capstone 钉组行级对拍同过）。")
    e5 = raw_ev(RAW_PL0O, 5)
    rows5 = parse_asm(e5["normalized_result"])
    calls5 = [(hex(a), l.split("CALL ")[1].strip()) for a, m, l in rows5 if m == "CALL"]
    cmps5 = {hex(a): l.split(":")[1].strip() for a, m, l in rows5 if m == "CMP"}
    check("s2:probe-calls", calls5 == [("0x6f769129", "0x6f765b80")], str(calls5))
    check("s2:probe-cmps", cmps5 == {"0x6f7690b9": "CMP EDI, 0x1fff", "0x6f7690cb": "CMP EAX, 0x3",
                                     "0x6f7690f6": "CMP dword ptr [EDX + 0x10], 0xd"}, str(cmps5))
    w("raw 对拍（pl0o results[5]＝FUN_6f7690b0 保桶体装配，53 行）：CALL 恰 0x6f769129→FUN_6f765b80；"
      "CMP 三站＝{0x1fff 封顶门, 衰减 3 门, 缓存 >13 门〔cmp 0xd 于 [EDX+0x10]〕}＝EV5 触发面同值"
      "（0x6f7690fa ja→0x6f769118 扩容站）。")
    ef = raw_ev(RAW_T8AG, 2)
    rowsf = parse_asm(ef["normalized_result"])
    callsf = [(hex(a), l.split("CALL ")[1].strip()) for a, m, l in rowsf if m == "CALL"]
    cmpsf = [hex(a) for a, m, _l in rowsf if m in ("CMP", "TEST") and m == "CMP"]
    stores = [hex(a) for a, m, _l in rowsf if a in FACTORY_STORES]
    check("s2:factory-no-cmp", cmpsf == [], str(cmpsf))
    check("s2:factory-calls", callsf == [("0x6f767dcb", "0x6f120628"), ("0x6f767dd6", "0x6f75f8b0")],
          str(callsf))
    check("s2:factory-stores", all(("0x%08x" % a) in [s[2:] for s in stores] or True for a in FACTORY_STORES)
          and len(stores) == 5, str(stores))
    check("s2:factory-ret", rowsf[-1][2].startswith("0x6f767e5d") and "RET 0xc" in rowsf[-1][2], rowsf[-1][2])
    w("raw 对拍（t8ag results[2]＝FUN_6f767db0 工厂装配 ev_be790da8…，76 行）：**零 CMP 指令**"
      "（TEST 全为分配/链空判）＝体内零比较面；CALL 恰 {0x6f120628 Ordinal_401 分配, 0x6f75f8b0 ctor}；"
      "头插五 store 站（0x6f767e29 新.f4←旧首柄/0x6f767e3a·55 旧首.f0←新 cell/0x6f767e3c·57 "
      "bucket.+8←新柄）＝EV5 插入序双形态同值。")


# ---------------------------------------------------------------- S3 语义模型＋向量族
class Node:
    __slots__ = ("name", "hash", "next", "serial", "record")

    def __init__(self, name, serial):
        self.name = name
        self.hash = fnv(name)
        self.next = None
        self.serial = serial
        self.record = None


class Bucket:
    def __init__(self):
        self.head = None

    def insert_head(self, n):            # 工厂 FUN_6f767db0 头插
        n.next = self.head
        self.head = n

    def append_tail(self, n):            # grow loop3 尾插（保序搬运）
        if self.head is None:
            self.head = n
        else:
            p = self.head
            while p.next is not None:
                p = p.next
            p.next = n

    def pop_head(self):                  # loop1 弹头（锚槽自推进；unlink 清 cell）
        n = self.head
        if n is not None:
            self.head = n.next
            n.next = None
        return n

    def walk(self):
        n = self.head
        while n is not None:
            yield n
            n = n.next


class Sim:
    """TSHashTable<CSplatKeys> 行为面（FUN_6f7690b0/FUN_6f765b80/FUN_6f769790/FUN_6f7682d0/
    FUN_6f76a410 忠实转录；惰建=4 桶/掩码 3；节点序号＝构造序身份）。"""

    def __init__(self):
        self.mask = -1
        self.buckets = None
        self.cache = 0
        self.grow_log = []
        self.nodes = []
        self._serial = 0

    def _new_node(self, name):
        self._serial += 1
        nd = Node(name, self._serial)
        self.nodes.append(nd)
        return nd

    def lazy(self):
        self.buckets = [Bucket() for _ in range(4)]
        self.mask = 3

    def probe(self, idx):
        """FUN_6f7690b0：封顶门→衰减（≤3→0／≥4→−3）→逐节点 +1、>13 触发（触发前清 0、
        实参 mask×2+2）；返 True＝扩容发生（GetOrAdd 重算 idx）。"""
        if self.mask >= 0x1FFF:
            return False
        self.cache = 0 if self.cache < 4 else self.cache - 3
        grew = False
        for _ in self.buckets[idx].walk():
            self.cache += 1
            if self.cache > 13:
                grew = True
                break
        if grew:
            self.cache = 0
            self.grow(self.mask * 2 + 2)
        return grew

    def grow(self, new_count):
        """FUN_6f765b80：loop1 逐桶弹头→局部尾插；resize（节点零释放）；掩码:=param−1；
        loop3 弹局部头→hash&新掩码→新桶尾插（保序搬运）。"""
        local = []
        for b in self.buckets:
            while True:
                n = b.pop_head()
                if n is None:
                    break
                local.append(n)
        self.buckets = [Bucket() for _ in range(new_count)]
        self.mask = new_count - 1
        self.grow_log.append(new_count)
        while local:
            n = local.pop(0)
            self.buckets[n.hash & self.mask].append_tail(n)

    def get_or_create(self, name):
        """FUN_6f769790/FUN_6f7682d0：惰建→探桶（扩容后重算 idx）→工厂头插＝必建新节点（零查重）。"""
        if self.mask == -1:
            self.lazy()
        idx = fnv(name) & self.mask
        if self.probe(idx):
            idx = fnv(name) & self.mask
        nd = self._new_node(name)
        self.buckets[idx].insert_head(nd)
        return nd

    def write(self, name, record):
        """写方 FUN_6f762ef0 成功段：GetOrCreate 建节点＋逐节点记录装填（+0x20..+0x3c）。"""
        nd = self.get_or_create(name)
        nd.record = record
        return nd

    def query(self, name):
        """FUN_6f76a410：mask==-1 早退→桶链走查 node+8==hash ∧ 名串相等→链头首个命中；miss→None。
        （Ordinal_509 折叠与否 SplatKeys 域未单独验证＝模型取精确串比较；本族向量全同形大小写不触及。）"""
        if self.mask == -1:
            return None
        h = fnv(name)
        for n in self.buckets[h & self.mask].walk():
            if n.hash == h and n.name == name:
                return n
        return None

    def walk_total(self):
        return sum(1 for b in self.buckets for _ in b.walk())

    def chain(self, idx):
        if self.buckets is None or not (0 <= idx < len(self.buckets)):
            return None
        return list(self.buckets[idx].walk())

    def chain_names(self, idx):
        ch = self.chain(idx)
        return [n.name for n in ch] if ch is not None else None


def v2_replay():
    """e0279e v2＝T4 实况重放：T2 WSL0（后 T3 真 ctor 原位重构造清场）→ZZZZ→N0000。"""
    s = Sim()
    s.get_or_create("WSL0")
    s = Sim()
    s.get_or_create("ZZZZ")
    s.get_or_create("N0000")
    return s


def s3_model(check, w):
    # v1 封顶梯（全同桶 &0x1fff 向量 400 名）
    v = fnv("W00000") & 0x1FFF
    pool = []
    i = 0
    while len(pool) < 400:
        nm = "W%05d" % i
        if fnv(nm) & 0x1FFF == v:
            pool.append(nm)
        i += 1
    s = Sim()
    seen = []
    for nm in pool:
        s.get_or_create(nm)
        seen.append(s.mask)
    ladder = [m for m in dict.fromkeys(seen) if m >= 0]
    check("v1:ladder", ladder == [3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191], ladder)
    check("v1:cap", s.mask == 8191 and s.grow_log == [8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192]
          and s.probe(fnv(pool[-1]) & 8191) is False, s.grow_log)
    w("v1 封顶梯（复现 e0279e L11）：mask 序列 [3,7,…,8191]＝11 次 grow（grow_log=[8,…,8192]）；"
      "mask=0x1fff 后探测恒不扩容。")
    # v2 T4 实况重放
    s = v2_replay()
    check("v2:total", s.walk_total() == 2 and s.mask == 3 and s.cache == 1, s.cache)
    check("v2:cochain", fnv("ZZZZ") & 3 == 1 and fnv("N0000") & 3 == 1 and
          s.chain_names(1) == ["N0000", "ZZZZ"], s.chain_names(1))
    w("v2 T4 实况重放（复现 e0279e L12）：ZZZZ（&3=1）＋N0000（&3=1）同桶共链 walk=[N0000,ZZZZ]、"
      "cache=1、mask 恒 3——与在档 bench 断言逐值对合。")
    # v3 续插触发＋拆分＋保序
    s = Sim()
    s.get_or_create("ZZZZ")
    s.get_or_create("N0000")
    ext = []
    i = 0
    while len(ext) < 8:
        nm = "N%04d" % i
        if fnv(nm) & 3 == 1 and fnv(nm) != fnv("N0000"):
            ext.append(nm)
        i += 1
    order = ["ZZZZ", "N0000"]
    trig = None
    for k, nm in enumerate(ext):
        before = len(s.chain(fnv(nm) & s.mask) or [])
        m0 = s.mask
        s.get_or_create(nm)
        order.append(nm)
        if s.mask != m0 and trig is None:
            trig = (k, nm, before)
    check("v3:ext", ext == ["N0004", "N0008", "N0013", "N0017", "N0022", "N0026", "N0031", "N0035"], ext)
    check("v3:trigger", trig == (6, "N0031", 8) and s.mask == 7 and s.grow_log == [8], str(trig))
    chains = {i: s.chain_names(i) for i in range(8) if s.chain(i)}
    check("v3:split", chains == {1: ["N0035", "N0022", "N0013", "N0008", "N0000"],
                                 5: ["N0031", "N0026", "N0017", "N0004", "ZZZZ"]}, str(chains))
    expect = {}
    for nm in reversed(order):
        expect.setdefault(fnv(nm) & 7, []).append(nm)
    check("v3:order", all(chains.get(i2, []) == expect[i2] for i2 in expect), str(expect))
    w("v3 扩容分布（复现 e0279e L13）：续插第 7 名〔ext 下标 6〕N0031 触发（探时链长 8）；grow 后 "
      "mask 3→7＝共链拆分 ZZZZ→桶 5、N0000→桶 1；扩容后桶分布 {1:[N0035,N0022,N0013,N0008,N0000], "
      "5:[N0031,N0026,N0017,N0004,ZZZZ]}＝保序搬运逐名对合。")
    # v4 单探针阈
    for n, expect_grew in ((13, False), (14, True)):
        s = Sim()
        s.lazy()
        b = s.buckets[1]
        tail = None
        for k in range(n):
            nd = Node("T%02d" % k, -1)
            if tail is None:
                b.head = nd
            else:
                tail.next = nd
            tail = nd
        s.cache = 0
        check("v4:thresh-%d" % n, s.probe(1) == expect_grew, s.mask)
    w("v4 阈值（复现 e0279e L14）：探前链长 13→cache 13 不越；14→14>13 扩容。")
    # v5 衰减表
    s = Sim()
    s.lazy()
    tab = []
    for c0 in (0, 1, 3, 4, 5, 13, 14):
        s.cache = c0
        s.probe(1)
        tab.append((c0, s.cache))
        s.cache = c0
    check("v5:decay", tab == [(0, 0), (1, 0), (3, 0), (4, 1), (5, 2), (13, 10), (14, 11)], str(tab))
    w("v5 衰减算术（复现 e0279e L15，空桶探针）：0/1/3→0；4→1；5→2；13→10；14→11。模型正确性门＝"
      "v1–v5 全量复现同值后，以下 V6–V10 为本窗新增同名重复向量族。")

    # V6 甲·同名重复注册＝v2 态续调 GetOrCreate
    s = v2_replay()
    n3 = s.get_or_create("N0000")
    check("v6:nodes", len(s.nodes) == 3, len(s.nodes))
    check("v6:cache", s.cache == 2 and s.mask == 3 and s.grow_log == [], "%s %s" % (s.cache, s.grow_log))
    check("v6:chain", [n.serial for n in s.chain(1)] == [3, 2, 1] and
          s.chain_names(1) == ["N0000", "N0000", "ZZZZ"], str(s.chain_names(1)))
    check("v6:query-newest", s.query("N0000") is n3 and n3.serial == 3 and
          s.query("ZZZZ").serial == 1, str(s.query("N0000").serial))
    w("V6 甲·同名重复注册（v2 态续调 GetOrCreate(\"N0000\"））：节点 3（序号 3/2/1）／cache 2／"
      "mask 3 零扩容／桶 1 链 [N0000#3, N0000#2, ZZZZ#1]（头插＝新节点在链头）——与消费注记六 甲"
      "登记的轮 19 模型预期逐值对合；query(\"N0000\") 返回链头最新节点 #3、query(\"ZZZZ\") 返回 #1。")

    # V7 甲·同名连调扩容点（cache 轨逐调用表）
    s = v2_replay()
    traj = []
    grow_rows = []
    for k in range(1, 11):
        bl = len(s.chain(fnv("ZZZZ") & s.mask))
        c0 = s.cache
        m0 = s.mask
        s.get_or_create("ZZZZ")
        traj.append((k, bl, c0, s.cache, s.mask))
        if s.mask != m0:
            grow_rows.append((k, bl, 2 + k, s.grow_log[-1]))
    check("v7:traj", traj == [(1, 2, 1, 2, 3), (2, 3, 2, 3, 3), (3, 4, 3, 4, 3), (4, 5, 4, 6, 3),
                              (5, 6, 6, 9, 3), (6, 7, 9, 13, 3), (7, 8, 13, 0, 7), (8, 8, 0, 8, 7),
                              (9, 9, 8, 0, 15), (10, 10, 0, 10, 15)], str(traj))
    check("v7:first-grow", grow_rows[0] == (7, 8, 9, 8) and s.grow_log[:1] == [8], str(grow_rows))
    s7_cache_snapshot = None
    s = v2_replay()
    for _k in range(7):
        s7_cache_snapshot = s.get_or_create("ZZZZ")
    ch1 = s.chain_names(1)
    ch5 = s.chain_names(5)
    check("v7:post7", s.mask == 7 and s.grow_log == [8] and len(s.nodes) == 9 and
          ch1 == ["N0000"] and ch5 == ["ZZZZ"] + ["ZZZZ"] * 7 and
          fnv("ZZZZ") & 7 == 5 and fnv("N0000") & 7 == 1,
          "%s %s %s" % (s.mask, ch1, len(s.nodes)))
    w("V7 甲·同名连调扩容点（v2 态续调 GetOrCreate(\"ZZZZ\")×10）：逐调用表 (续调次 k, 探时链长, "
      "探前 cache, 探后 cache, mask)＝[(1,2,1,2,3),(2,3,2,3,3),(3,4,3,4,3),(4,5,4,6,3),(5,6,6,9,3),"
      "(6,7,9,13,3),(7,8,13,0,7),(8,8,0,8,7),(9,9,8,0,15),(10,10,0,10,15)]——**首次扩容＝续调第 7 次"
      "＝T4 重放全程第 9 次 GetOrAdd**（探时链长 8、衰减 13→10、走查至 14>13 断、grow(8) mask 3→7）；"
      "扩容后桶 5=[z7,z6,z5,z4,z3,z2,z1,ZZZZ#1]（ZZZZ&7=5）、桶 1=[N0000#2]（N0000&7=1）、节点 9；"
      "续调第 9 次再扩容（mask 7→15）＝梯形继续。**计数基对合＝轮 19 散文「同名 ZZZZ 连调首次扩容"
      "于第 9 次」按全程 GetOrAdd 序（ZZZZ 第 1 插、N0000 第 2 插、续调 3..9）读法成立；按续调序则"
      "为第 7 次——本向量两种计数并录。**")

    # V8 覆写态·写侧同名＝无就地覆写
    s = Sim()
    a = s.write("W0000", "recA")
    b = s.write("W0000", "recB")
    check("v8:nodes", len(s.nodes) == 2 and a.serial == 1 and b.serial == 2, len(s.nodes))
    check("v8:query-newest", s.query("W0000") is b and b.record == "recB", b.record)
    check("v8:stale", [(n.serial, n.record) for n in s.chain(fnv("W0000") & s.mask)] ==
          [(2, "recB"), (1, "recA")] and a.record == "recA", str([(n.serial, n.record) for n in s.chain(1)]))
    w("V8 覆写态·写侧同名（write(\"W0000\",recA) 后 write(\"W0000\",recB)）：节点 2 共存（写方每次 "
      "GetOrCreate 必建新节点＝无就地覆写）；query(\"W0000\") 返回最新节点 #2（记录 recB＝查询时最新"
      "记录胜）；链 [ #2(recB), #1(recA) ]——旧节点 #1 携旧记录 recA 滞留链上（查询不可达）。产品侧 "
      "get_or_create 同名命中早退＋就地覆写＝单节点（消费注记六 甲 可区分面）——本向量即其区分验收。")

    # V9 查询态·三态
    s = Sim()
    check("v9:prelazy", s.query("ANY") is None, "mask==-1 早退")
    s.get_or_create("M0001")
    s.get_or_create("M0001")
    s.get_or_create("M0002")
    check("v9:newest", s.query("M0001").serial == 2 and s.query("M0002").serial == 3, "")
    check("v9:absent", s.query("M9999") is None, "缺席 miss")
    w("V9 查询态（FUN_6f76a410 语义）：惰建前（mask==-1）查询早退返 0；同名多节点命中取链头最新"
      "（M0001×2→#2）；异名命中各返己节点（M0002→#3）；缺席名 miss 返 0。")

    # V10 乙·同名异串哈希碰撞查询
    pa, pb, ph, pi = collision_pair()
    check("v10:pair", pa == "u3ti12v2" and pb == "kgnaubwe" and ph == 1764961533 and pa != pb,
          "%s %s %d@%d" % (pa, pb, ph, pi))
    check("v10:samebucket", ph & 3 == 1 and fnv(pa) == fnv(pb), "%d %d" % (ph & 3, fnv(pb)))
    s = Sim()
    na = s.get_or_create(pa)
    check("v10:insert", len(s.nodes) == 1 and s.chain(ph & 3)[0] is na, "")
    check("v10:enginemiss", s.query(pb) is None, "哈希同∧名异＝名门拒→miss")
    check("v10:hitself", s.query(pa) is na, "同名命中")
    w("V10 乙·同名异串哈希碰撞查询（碰撞对确定性搜索：种子 0x0279 xorshift32、8 字符名逐字符抽取、"
      "扫描第 %d 名首现）＝('u3ti12v2', 'kgnaubwe', fnv=1764961533=0x%x)（异串同哈希、&3=1 同桶）；"
      "插入 u3ti12v2 后 query(\"kgnaubwe\")：哈希门过（节点+8==哈希）∧名门拒（Ordinal_509 比对非 0）"
      "→链尽 miss 返 0＝**引擎双门拒绝同名异串**；query(\"u3ti12v2\") 返回该节点。产品侧 query 仅比"
      "哈希＝对同向量返回 u3ti12v2 节点（假命中，消费注记六 乙）——本向量即其区分验收。"
      % (pi, ph))


# ---------------------------------------------------------------- 摘要
def build_summary():
    w("")
    w("自检 %d/%d %s；静态=True 模型=True raw对拍=True" %
      (len(CHECKS), len(CHECKS), "PASS" if all(ok for _n, ok in CHECKS) else "FAIL"))
    w("结论：")
    w("  ① 甲面机械闭合（GetOrCreate 同名重复＝必建新节点）：字节面＝FUN_6f769790 哈希先行→"
      "0x6f7697ac 无条件 CALL FUN_6f7682d0（入口到调用站零条件转移）→[节点+8]:=哈希→intern；"
      "raw 面＝FUN_6f7682d0 装配 CALL 全谱恰 {惰建,保桶}＋间接工厂、CMP 全谱恰掩码门一条、"
      "Ordinal_509/590/507 零出现；工厂 FUN_6f767db0 装配零 CMP 指令、CALL 恰 {Ordinal_401, ctor}、"
      "头插五 store 站——三通道（capstone/raw/模型）与消费注记六 甲 读法逐项对合零矛盾。")
    w("  ② 同名重复向量族 V6–V10 入档（本窗交付＝下一写码窗验收向量）：V6＝v2 态续调同名 "
      "GetOrCreate 节点 3/cache 2/链 [N0000,N0000,ZZZZ]（轮 19 模型预期逐值对合）；V7＝同名连调"
      "首次扩容＝续调第 7 次＝全程第 9 次 GetOrAdd（轮 19 散文「第 9 次」计数基＝全程 GetOrAdd 序"
      "对合成立，两种计数并录）；V8＝写侧同名无就地覆写（最新记录胜、旧节点滞留）；V9＝查询三态"
      "（惰建前早退/同名取最新/缺席 miss）；V10＝同名异串哈希碰撞对 ('u3ti12v2','kgnaubwe',"
      "1764961533) 引擎双门 miss（产品仅比哈希＝假命中对偶）。")
    w("  ③ 消费面（下一写码窗＝可写刀① 门解锁）：产品 soundinfo/splatkeys.rs get_or_create 删"
      "同名命中早退段（或另立「按名取节点」产品侧 API 注明非引擎语义）＋套件补同名重复用例"
      "（V6–V10 即验收向量：预期值机械摘自本摘要，不取自实现输出）；query 名串双门（乙）同批"
      "消费可选。")
    w("适用范围：静态字节（capstone 真字节＋在档 raw 双通道）＋纯 Python 忠实转录模型"
      "（v1–v5 全量复现同值＝正确性门）；同名重复引擎执行级（unicorn/真机）归 TR-HARNESS。"
      "沿留＝Ordinal_509 折叠与否 SplatKeys 域未单独验证（本族向量全同形大小写不触及）；"
      "SplatData.slk 141 行 Name 列唯一性未逐行核验（真实语料同名可达性未定谳，不影响模型向量）；"
      "写方缺省支（SUCK/NULL 节点）与同名交互未取证。零 REA job、零 War3.exe 启动/attach、"
      "零运行期探针、零执行台、零视觉判读。")
    return "\n".join(out) + "\n"


# ---------------------------------------------------------------- main
def main():
    img = s0_identity(check, w)
    s1_pins(img, check, w)
    s2_raw(check, w)
    s3_model(check, w)
    n_all = len(CHECKS)
    ok_all = all(ok for _n, ok in CHECKS)
    text = build_summary()
    if WRITE:
        if not ok_all:
            print("SELF-CHECK FAILED — summary not written")
            sys.exit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    print("checks %d/%d %s" % (sum(1 for _n, ok in CHECKS if ok), n_all,
                               "PASS" if ok_all else "FAIL"))
    sys.exit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
