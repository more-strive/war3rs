#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev11_static.py —— WSIM-EV11（对局台账 R245 沿留清账）纯静态复核探针。

本窗＝WS30（R244 7cff4e84）沿留移交面＋R239/R240 沿留抽核：
  ①体未逐 13 件：prov 域 e5b0/e660（dff0 双上游）/6f11f510（ac50 直调宿主）/
    6f10d700（CRlProperty vt+0x28）/d4c0·d4f0（出参读原语对）；调度域 6f037be0
    （6f043530 前置）/6f043590·6f3c4e30·6f4c0c90（6f043530 三上游）；grow 助体
    6f1a7410·6f1a73f0·6f1a75c0（＋尾跳内层 6f1a74d0）；
  ②mgr+0x28 与 DAT_6fb59470 双阈值源关系定谳（E-0247 L180 字段表 join＋ws17d
    e9a0 绝对寻址机械复核＋read_bytes 盘面值实证）；
  ③6f11eb30 param_1 对象身份＝CPoPosBh@NIpse vt+0x28（e0250e 在档 join；
    callers=[] ws16v 机械复钉）；
  ④R239/R240 沿留抽核闭合：prov/comp 六汇聚旁站体（ws18e）＋CSiRequest 四池
    模板类属对合（e0002 RTTI 全表）。

权威输入＝本窗五批 REA raw（ws18a–e，subject.sha256=Game.dll e04d1716…0c3a）
＋在库 ws16v/ws16w/ws17c/ws17d/ws17e raw＋在库 e0250e/e0250h 摘要（vtable 钉
值行）＋e0002 RTTI 全表＋e0247.md L180 FloatListener 字段表＋e0250.md 常量窗
L307/L328/L482。零 REA 复调、零视觉判读；全部断言＝raw JSON 机械解码＋asm
行 token＋callers 列表对拍＋read_bytes hex 对拍＋在库档面 grep。
用法：probe_e0231ev11_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev11-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import json
import sys
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev11-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_A = "out-20261212005044-ws18a-ev11a-provbodies-sz8j.json"
F_B = "out-20261212005102-ws18b-ev11b-schedbodies-4vw7.json"
F_C = "out-20261212005108-ws18c-ev11c-growhelpers-3kzy.json"
F_D = "out-20261212005453-ws18d-ev11d-tailjoin-qr2a.json"
F_E = "out-20261212005714-ws18e-ev11e-aggsides-ec5t.json"
F_17C = "out-20261211235612-ws17c-ev10c-xrefs-tails-y3ru.json"   # 在库 R244
F_17D = "out-20261211235725-ws17d-ev10d-tailasm-fctg.json"       # 在库 R244
F_17E = "out-20261212000034-ws17e-ev10e-growasm-c0pn.json"       # 在库 R244
F_16V = "out-20261211224040-ws16v-ev9c-handle-xstn-kine.json"    # 在库 R242

SHA = {
    F_A: "6a46c4fb621479927048af222481e518e4a1d13aef2f15794bbabc4135853909",
    F_B: "e422ad6fba8f4c7ba51b2fe89fed2445c22ca1fa9715a7b19fe3c45bf1f5cce0",
    F_C: "26d0754eeee0595ace3e1c269bc38a4d8b7de3f6c451c9e014cb2dc4c5a876c7",
    F_D: "6d49f7bf03e9169ed01e31f877ecec240f55568ba5fc7f0e46ce42c13f5fc35b",
    F_E: "e0a7bddf979b382cced13e5a6da870e5902c5042a1ef699d40f78375deb24bfe",
    F_17C: "67c187736ead718da19299406246bb2b19b7355eef3ec98304bc9f4c8386b048",
    F_17D: "d186166aa58cc7509df651d749dc28a232d07c9b945f3fefb40bfbd61ff9d0a0",
    F_17E: "d9ef57552e246732e428daec52f2678e3ff604b179d5362cd39d19b25f757826",
    F_16V: "12e2be6ef10c08b47d829630f2ee8a20c7bf05f626d3fb30ab09a4d4887f9dd4",
}
E0002_SHA = "7784d71c9ab95e8b6e724826e73fffa8f913367733681cf9e72c537ddd3993af"

PASS = 0
FAIL = 0
LINES = []


def emit(msg):
    LINES.append(msg)


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        emit("[PASS] %s%s" % (name, (" — " + detail) if detail else ""))
    else:
        FAIL += 1
        emit("[FAIL] %s%s" % (name, (" — " + detail) if detail else ""))


def load(name):
    return json.loads((RAW / name).read_text(encoding="utf-8"))


def nr_of(job, tool, key):
    """按 (tool, procedure/address) 取 normalized_result（order-independent）。"""
    for r in job["results"]:
        a = r["call"]["args"]
        if r["call"]["tool"] == tool and a.get("procedure", a.get("address")) == key:
            return json.loads(r["result"]["content"][0]["text"])["normalized_result"]
    return None


def rb_hex(job, addr):
    n = nr_of(job, "read_bytes", addr)
    return n.get("bytes_hex") if n else None


def alines(job, key):
    n = nr_of(job, "procedure_assembly", key)
    return [l.strip() for l in n.splitlines() if l.strip()] if isinstance(n, str) else []


def stations(job, key):
    out = {}
    for l in alines(job, key):
        if ":" in l:
            addr, rest = l.split(":", 1)
            out[addr.strip()] = rest.strip()
    return out


def info(job, key):
    n = nr_of(job, "procedure_info", key)
    return n


def file_sha(name):
    return hashlib.sha256((RAW / name).read_bytes()).hexdigest()


def read_doc(rel):
    return (ROOT / rel).read_text(encoding="utf-8", errors="replace")


def main():
    ja, jb, jc, jd, je = (load(f) for f in (F_A, F_B, F_C, F_D, F_E))
    j17c, j17d, j17e, j16v = (load(f) for f in (F_17C, F_17D, F_17E, F_16V))

    emit("# WSIM-EV11（R246）纯静态复核探针 — WS30 沿留 13 体＋双阈值源定谳＋")
    emit("# 6f11eb30 param_1 身份＋R239/R240 沿留抽核（六旁站＋四池对合）")
    emit("")
    emit("== 0. raw 身份 ==")
    for tag, f in [("ws18a", F_A), ("ws18b", F_B), ("ws18c", F_C),
                   ("ws18d", F_D), ("ws18e", F_E), ("ws17c(in-lib)", F_17C),
                   ("ws17d(in-lib)", F_17D), ("ws17e(in-lib)", F_17E),
                   ("ws16v(in-lib)", F_16V)]:
        check("0.%s sha256 PIN" % tag, file_sha(f) == SHA[f], SHA[f][:16] + "…")
    for job, tag in [(ja, "ws18a"), (jb, "ws18b"), (jc, "ws18c"),
                     (jd, "ws18d"), (je, "ws18e"), (j17c, "ws17c"),
                     (j17d, "ws17d"), (j17e, "ws17e"), (j16v, "ws16v")]:
        sub = job["results"][0]["result"]["content"][0]
        ok = GAME_DLL_SHA in sub.get("text", "")
        check("0.%s subject digest" % tag, ok, "Game.dll " + GAME_DLL_SHA[:8] + "…")
    check("0.e0002 sha256 PIN", hashlib.sha256(
        (ROOT / "evidence" / "summaries" / "e0002-rtti-all-classes.txt").read_bytes()
    ).hexdigest() == E0002_SHA, E0002_SHA[:16] + "…")

    emit("")
    emit("== A. prov 域四体站级（ws18a）==")
    a = stations(ja, "0x6f10e5b0")
    inf = info(ja, "0x6f10e5b0")
    check("A1 e5b0 len=24 body", inf["length"] == 24 and
          inf["body"]["ranges"][0]["start"] == "0x6f10e5b0" and
          inf["body"]["ranges"][0]["end"] == "0x6f10e5c7", "24B")
    check("A1 e5b0 [ECX+0x54] 直写站", a.get("0x6f10e5ba") == "MOV dword ptr [ECX + 0x54], EAX")
    check("A1 e5b0 flag 门站", a.get("0x6f10e5b3") == "CMP dword ptr [EBP + 0xc], 0x0" and
          a.get("0x6f10e5bd") == "JZ 0x6f10e5c4")
    check("A1 e5b0 条件提交站→dff0", a.get("0x6f10e5bf") == "CALL 0x6f10dff0")
    check("A1 e5b0 RET 0x8", a.get("0x6f10e5c5") == "RET 0x8")
    b = stations(ja, "0x6f10e660")
    inf = info(ja, "0x6f10e660")
    check("A2 e660 len=26 body", inf["length"] == 26 and
          inf["body"]["ranges"][0]["end"] == "0x6f10e679", "26B")
    check("A2 e660 解引用站", b.get("0x6f10e66a") == "MOV EAX, dword ptr [EAX]")
    check("A2 e660 [ECX+0x50] 写站", b.get("0x6f10e66c") == "MOV dword ptr [ECX + 0x50], EAX")
    check("A2 e660 条件提交站→dff0", b.get("0x6f10e671") == "CALL 0x6f10dff0")
    c = stations(ja, "0x6f11f510")
    inf = info(ja, "0x6f11f510")
    check("A3 6f11f510 len=32 body", inf["length"] == 32 and
          inf["body"]["ranges"][0]["end"] == "0x6f11f52f", "32B")
    check("A3 同条目门 CMP arg,[ECX+0xbc]", c.get("0x6f11f516") == "CMP EAX, dword ptr [ECX + 0xbc]")
    check("A3 快路站→6f11ea40", c.get("0x6f11f51e") == "CALL 0x6f11ea40")
    check("A3 尾跳站→ac50（ac50 唯一直调进入站体）", c.get("0x6f11f52b") == "JMP 0x6f10ac50")
    d = stations(ja, "0x6f10d700")
    inf = info(ja, "0x6f10d700")
    check("A4 d700 len=62 body", inf["length"] == 62 and
          inf["body"]["ranges"][0]["end"] == "0x6f10d73d", "62B")
    check("A4 头站→a480", d.get("0x6f10d70b") == "CALL 0x6f10a480")
    check("A4 a580 ×2（dest+0x50/+0x60）", d.get("0x6f10d715") == "CALL 0x6f10a580" and
          d.get("0x6f10d71f") == "CALL 0x6f10a580")
    check("A4 527b0 写穿（dest+0x70）", d.get("0x6f10d729") == "CALL 0x6f0527b0")
    check("A4 尾跳→6f04d4f0（arg=dest+0x74）", d.get("0x6f10d739") == "JMP 0x6f04d4f0")
    check("A4 尾读站 ECX=EAX/arg=+0x74", d.get("0x6f10d736") == "MOV ECX, EAX" and
          d.get("0x6f10d733") == "MOV dword ptr [EBP + 0x8], ECX")

    emit("")
    emit("== B. 出参读原语对 d4c0/d4f0（ws18a＋ws18d hex）==")
    dc, df = stations(ja, "0x6f04d4c0"), stations(ja, "0x6f04d4f0")
    check("B1 双体 len=48", info(ja, "0x6f04d4c0")["length"] == 48 and
          info(ja, "0x6f04d4f0")["length"] == 48, "48B/48B")
    import re as _re
    norm = lambda seq: [_re.sub(r"0x6f[0-9a-f]{6}", "#", v.split(":", 1)[1].strip() if ":" in v else v)
                        for v in seq]
    seq_c = [v for k, v in sorted(dc.items(), key=lambda x: int(x[0], 16))]
    seq_f = [v for k, v in sorted(df.items(), key=lambda x: int(x[0], 16))]
    check("B2 双体 20 站指令行同形（站内规一化：站址/内跳目标/CALL rel32 归 #）",
          len(seq_c) == len(seq_f) == 20 and norm(seq_c) == norm(seq_f),
          "规一化后 20 站全等（仅站址/JZ rel8/CALL rel32 异）")
    check("B2 共享检查目标 6f04d310", dc.get("0x6f04d4cb") == "CALL 0x6f04d310" and
          df.get("0x6f04d4fb") == "CALL 0x6f04d310")
    check("B2 游标推进 +4 站对", dc.get("0x6f04d4e5") == "ADD dword ptr [ESI + 0x14], 0x4" and
          df.get("0x6f04d515") == "ADD dword ptr [ESI + 0x14], 0x4")
    check("B2 返值=reader this", dc.get("0x6f04d4e9") == "MOV EAX, ESI" and
          df.get("0x6f04d519") == "MOV EAX, ESI")
    hx_c, hx_f = rb_hex(jd, "0x6f04d4c0"), rb_hex(jd, "0x6f04d4f0")
    bx_c = bytes.fromhex(hx_c) if hx_c else b""
    bx_f = bytes.fromhex(hx_f) if hx_f else b""
    diffpos = [i for i, (x, y) in enumerate(zip(bx_c, bx_f)) if x != y] if len(bx_c) == len(bx_f) else None
    check("B3 hex 48/48 全等除 CALL rel32", len(bx_c) == len(bx_f) == 48 and diffpos == [12],
          "diff@byte12（e8 rel32 低字节 0x40 vs 0x10，同指 6f04d310）＝44/48 字节全等")

    emit("")
    emit("== C. 调度域四体＋vt slot9 钉值（ws18a/b/d＋在库 ws17c）==")
    g = stations(jb, "0x6f037be0")
    inf = info(jb, "0x6f037be0")
    check("C1 6f037be0 len=103", inf["length"] == 103, "103B")
    check("C1 双 dword 读 6f04d490 ×2", g.get("0x6f037bf0") == "CALL 0x6f04d490" and
          g.get("0x6f037bfb") == "CALL 0x6f04d490")
    check("C1 句柄解析站 6f037350", g.get("0x6f037c06") == "CALL 0x6f037350")
    check("C1 'agl'(0x2b61676c) 门站", g.get("0x6f037c2c") == "CMP dword ptr [EAX + 0xc], 0x2b61676c")
    check("C1 安装站 6f0380b0（arg=[EAX+0x54]）", g.get("0x6f037c3a") == "CALL 0x6f0380b0" and
          g.get("0x6f037c35") == "PUSH dword ptr [EAX + 0x54]")
    check("C1 旧值释放站 DEC [ECX+0x4]/vt+0", g.get("0x6f037c15") == "DEC dword ptr [ECX + 0x4]" and
          g.get("0x6f037c1a") == "MOV EAX, dword ptr [ECX]" and
          g.get("0x6f037c1c") == "CALL dword ptr [EAX]")
    p = stations(jb, "0x6f043590")
    check("C2 6f043590 len=54 首站=6f043530", info(jb, "0x6f043590")["length"] == 54 and
          p.get("0x6f04359b") == "CALL 0x6f043530")
    check("C2 word 读 6f04d420 ×2（+0x14/+0x16）", p.get("0x6f0435a6") == "CALL 0x6f04d420" and
          p.get("0x6f0435b1") == "CALL 0x6f04d420")
    check("C2 写穿 527b0（+0x18）", p.get("0x6f0435bb") == "CALL 0x6f0527b0")
    q = stations(jb, "0x6f3c4e30")
    check("C3 6f3c4e30 len=197", info(jb, "0x6f3c4e30")["length"] == 197, "197B")
    check("C3 栈临时 vt=0x6f95254c", q.get("0x6f3c4ea5") == "MOV dword ptr [EBP + -0x20], 0x6f95254c")
    check("C3 vt slot9 固定槽虚调 [0x6f952570]", q.get("0x6f3c4ecc") == "CALL dword ptr [0x6f952570]")
    check("C3 析构站 6f042e10", q.get("0x6f3c4edc") == "CALL 0x6f042e10")
    check("C3 零直调 6f043530（负断言）", not any("6f043530" in v for v in q.values()))
    r = stations(jb, "0x6f4c0c90")
    check("C4 6f4c0c90 len=277", info(jb, "0x6f4c0c90")["length"] == 277, "277B")
    check("C4 栈临时 vt＋slot9 虚调＋6f042e10", r.get("0x6f4c0d03") == "MOV dword ptr [EBP + -0x20], 0x6f95254c" and
          r.get("0x6f4c0d2a") == "CALL dword ptr [0x6f952570]" and
          r.get("0x6f4c0d3a") == "CALL 0x6f042e10")
    check("C4 [self+0x20] bit9 置/清站", r.get("0x6f4c0d6f") == "OR dword ptr [EDI + 0x20], 0x200" and
          r.get("0x6f4c0d8a") == "AND dword ptr [EDI + 0x20], 0xfffffdff")
    callers_3530 = None
    for rr in j17c["results"]:
        if rr["call"]["tool"] == "procedure_callers" and rr["call"]["args"].get("procedure") == "0x6f043530":
            callers_3530 = json.loads(rr["result"]["content"][0]["text"])["normalized_result"]
    check("C5 callers(6f043530)=[6f043590,6f3c4e30,6f4c0c90]（在库 ws17c 复钉）",
          callers_3530 == ["0x6f043590", "0x6f3c4e30", "0x6f4c0c90"], str(callers_3530))
    vt = bytes.fromhex(rb_hex(jd, "0x6f95254c"))
    slots = [int.from_bytes(vt[i * 4:i * 4 + 4], "little") for i in range(len(vt) // 4)]
    check("C6 CAgentTimer vt 0x6f95254c 11 槽解码", len(slots) == 12 and
          slots[0] == 0x6F031FB0, "12 dword 读回")
    check("C6 slot2=6f042fc0 ScheduleImpl（E-0310/timerev3 join）", slots[2] == 0x6F042FC0)
    check("C6 slot4/6=6f0433c0/6f0438c0（timerelapsed B7 join）",
          slots[4] == 0x6F0433C0 and slots[6] == 0x6F0438C0)
    check("C6 slot9=[0x6f952570]=0x6f043530（clock_sel 上壳＝CAgentTimer vt slot9 新钉）",
          slots[9] == 0x6F043530, "vt+0x24=0x6f952570")
    x = stations(jd, "0x6f042e10")
    check("C7 6f042e10 len=101 非 thunk", info(jd, "0x6f042e10")["length"] == 101 and
          info(jd, "0x6f042e10")["classification"]["thunk"] is False)
    check("C7 析构三段 vt 重盖 95254c→清 6f0434f0→基表 95214c",
          x.get("0x6f042e39") == "MOV dword ptr [ESI], 0x6f95254c" and
          x.get("0x6f042e46") == "CALL 0x6f0434f0" and
          x.get("0x6f042e5f") == "MOV dword ptr [ESI], 0x6f95214c")
    check("C7 持有对象释放 [ESI+8] 引用", x.get("0x6f042e56") == "DEC dword ptr [ECX + 0x4]" and
          x.get("0x6f042e5b") == "MOV EAX, dword ptr [ECX]" and
          x.get("0x6f042e5d") == "CALL dword ptr [EAX]")
    w = stations(jd, "0x6f11ea40")
    check("C8 6f11ea40 len=35 快路体", info(jd, "0x6f11ea40")["length"] == 35)
    check("C8 新站对 6f11f530/6f11e850", w.get("0x6f11ea43") == "CALL 0x6f11f530" and
          w.get("0x6f11ea4a") == "CALL 0x6f11e850")
    check("C8 属性动画推进 6f11f280（E-0323 ⑹ 在档）arg=&this+0xc0",
          w.get("0x6f11ea53") == "LEA EAX, [ESI + 0xc0]" and
          w.get("0x6f11ea5c") == "CALL 0x6f11f280")

    emit("")
    emit("== D. grow 助体四体（ws18c＋在库 ws17e 调用序）==")
    h1 = alines(jc, "0x6f1a7410")
    h2 = alines(jc, "0x6f1a73f0")
    check("D1 6f1a7410 6B 常量 getter=0x174", info(jc, "0x6f1a7410")["length"] == 6 and
          h1 == ["0x6f1a7410: MOV EAX, 0x174", "0x6f1a7415: RET"], "元素步长 0x174=372B")
    check("D2 6f1a73f0 6B 常量 getter=0x6f964dfc", info(jc, "0x6f1a73f0")["length"] == 6 and
          h2 == ["0x6f1a73f0: MOV EAX, 0x6f964dfc", "0x6f1a73f5: RET"], "RTTI/COL 型常量槽值")
    z = stations(jc, "0x6f1a75c0")
    check("D3 6f1a75c0 len=81 memset 快路壳", info(jc, "0x6f1a75c0")["length"] == 81)
    check("D3 <0x10 门＋跳表 0x6f1a7614", z.get("0x6f1a75c6") == "CMP EAX, 0x10" and
          z.get("0x6f1a75d1") == "JMP dword ptr [EAX*0x4 + 0x6f1a7614]")
    check("D3 尾跳内层 6f1a74d0", z.get("0x6f1a760c") == "JMP 0x6f1a74d0")
    check("D3 ≥15 展开字节站 [ECX+0xe]..[ECX]", z.get("0x6f1a75d8") == "MOV byte ptr [ECX + 0xe], DL" and
          z.get("0x6f1a7602") == "MOV byte ptr [ECX], DL")
    m = stations(jc, "0x6f1a74d0")
    check("D4 6f1a74d0 len=123 通用 memset", info(jc, "0x6f1a74d0")["length"] == 123)
    check("D4 对齐 NEG/AND 0x3 头尾字节", m.get("0x6f1a74e0") == "NEG EDX" and
          m.get("0x6f1a74e5") == "AND EDX, 0x3" and m.get("0x6f1a74f1") == "AND EDI, 0x3")
    check("D4 4×byte 展宽 EDX=b<<8|b…", m.get("0x6f1a751a") == "OR EDX, EAX" and
          m.get("0x6f1a7525") == "OR EDX, EAX")
    check("D4 内层 dword 循环站 6f1a7550（新站）", m.get("0x6f1a7529") == "CALL 0x6f1a7550")
    asw = alines(j17e, "0x6f1a7430")
    check("D5 ws17e 6f1a7430 调用序对合（7410×2/73f0×2/75c0 填零）",
          any(l.startswith("0x6f1a7450:") and "CALL 0x6f1a7410" in l for l in asw) and
          any(l.startswith("0x6f1a7481:") and "CALL 0x6f1a7410" in l for l in asw) and
          any(l.startswith("0x6f1a7458:") and "CALL 0x6f1a73f0" in l for l in asw) and
          any(l.startswith("0x6f1a7489:") and "CALL 0x6f1a73f0" in l for l in asw) and
          any(l.startswith("0x6f1a74be:") and "CALL 0x6f1a75c0" in l for l in asw) and
          any(l.startswith("0x6f1a74bc:") and "XOR DL, DL" in l for l in asw))

    emit("")
    emit("== E. 六汇聚旁站体（ws18e）==")
    def agg_common(job, key, tag, ret, extra):
        s = stations(job, key)
        i = info(job, key)
        last = s.get(max(s, key=lambda x: int(x, 16)), "")
        check("%s %s len=%s RET %s＋6f041860 站" % (tag, key, i["length"], ret),
              last == "RET " + ret and any("CALL 0x6f041860" in v for v in s.values()), extra)
        return s
    s1 = agg_common(je, "0x6f108780", "E1", "0xc", "provider 参数形 [+0x68] seed")
    check("E1 108780 seed [prov+0x68] 站", s1.get("0x6f108792") == "MOV EAX, dword ptr [EAX + 0x68]")
    check("E1 053b90 ×4 rect 四角", sum(1 for v in s1.values() if v == "CALL 0x6f053b90") == 4)
    check("E1 1081d0 站", s1.get("0x6f108803") == "CALL 0x6f1081d0")
    check("E1 stride8 格域 [域+0x28]/[域+0x3c]＋[cell+6] 写",
          s1.get("0x6f108834") == "LEA EAX, [ECX + EAX*0x8]" and
          s1.get("0x6f10883e") == "MOV byte ptr [EAX + 0x6], CL")
    s2 = agg_common(je, "0x6f1096d0", "E2", "0xc", "四通道静态表形")
    check("E2 [cell+7]=0 清站", s2.get("0x6f1097a2") == "MOV byte ptr [EAX + 0x7], 0x0")
    tabs = sorted({v for v in s2.values() if v.startswith("PUSH 0x6fb66d")})
    check("E2 6f109830 ×4 固定表 6fb66dd8/ddc/de0/de4＋偏移 0/2/4/6",
          sum(1 for v in s2.values() if v == "CALL 0x6f109830") == 4 and
          tabs == ["PUSH 0x6fb66dd8", "PUSH 0x6fb66ddc", "PUSH 0x6fb66de0", "PUSH 0x6fb66de4"] and
          s2.get("0x6f1097b3") == "PUSH 0x0" and s2.get("0x6f1097c5") == "PUSH 0x2" and
          s2.get("0x6f1097d9") == "PUSH 0x4" and s2.get("0x6f1097ed") == "PUSH 0x6")
    s3 = agg_common(je, "0x6f109bc0", "E3", "0xc", "四通道参数化形")
    check("E3 6f109910 ×4 偏移 0/2/4/6", sum(1 for v in s3.values() if v == "CALL 0x6f109910") == 4 and
          s3.get("0x6f109c9d") == "PUSH 0x0" and s3.get("0x6f109cad") == "PUSH 0x2" and
          s3.get("0x6f109cbf") == "PUSH 0x4" and s3.get("0x6f109cd1") == "PUSH 0x6")
    s4 = agg_common(je, "0x6f10bfc0", "E4", "0x8", "prov 链形请求域装载体")
    check("E4 [self+0x40]=param/[self+0x44]=[ESI+0x94]", s4.get("0x6f10bfd0") == "MOV dword ptr [EBX + 0x40], ESI" and
          s4.get("0x6f10bfdc") == "MOV dword ptr [EBX + 0x44], EAX" and
          s4.get("0x6f10bfd6") == "MOV EAX, dword ptr [ESI + 0x94]")
    check("E4 live 读 d790＋6f03ebf0", s4.get("0x6f10bfe3") == "CALL 0x6f10d790" and
          s4.get("0x6f10bfef") == "CALL 0x6f03ebf0")
    check("E4 seed 链 [+0x94]→[+0x2c]→[+0x68]", s4.get("0x6f10c014") == "MOV EAX, dword ptr [EAX + 0x2c]" and
          s4.get("0x6f10c01a") == "MOV EAX, dword ptr [EAX + 0x68]")
    check("E4 软加×2/软减×2", sum(1 for v in s4.values() if v == "CALL 0x6f0529d0") == 2 and
          sum(1 for v in s4.values() if v == "CALL 0x6f0528b0") == 2)
    check("E4 6f041c60 格区间＋MOVDQU [self+0x24]＋[self+0x34]",
          s4.get("0x6f10c0b7") == "CALL 0x6f041c60" and
          s4.get("0x6f10c0d3") == "MOVDQU xmmword ptr [EBX + 0x24], XMM0" and
          s4.get("0x6f10c0ee") == "MOV dword ptr [EBX + 0x34], ESI")
    check("E4 旧域释放 6f035c60", sum(1 for v in s4.values() if v == "CALL 0x6f035c60") >= 1)
    s5 = agg_common(je, "0x6f10cc20", "E5", "0x8", "prov 域差汇聚派发体")
    check("E5 seed 链 [ECX+0x94]→…→[+0x68]", s5.get("0x6f10cc32") == "MOV EAX, dword ptr [EAX + 0x94]" and
          s5.get("0x6f10cc3f") == "MOV EAX, dword ptr [EAX + 0x2c]" and
          s5.get("0x6f10cc46") == "MOV EAX, dword ptr [EAX + 0x68]")
    check("E5 尾派发 6f0faed0（新站）", s5.get("0x6f10ccc9") == "CALL 0x6f0faed0")
    s6 = agg_common(je, "0x6f11d0b0", "E6", "0x10", "comp 形（多 word/byte 域）")
    check("E6 +0x50=word/+0x52=byte 附加域站", s6.get("0x6f11d0f9") == "MOV word ptr [EDI + 0x50], AX" and
          s6.get("0x6f11d100") == "MOV byte ptr [EDI + 0x52], AL")
    check("E6 live/ebf0/MOVDQU 同形", s6.get("0x6f11d0c7") == "CALL 0x6f10d790" and
          s6.get("0x6f11d0d3") == "CALL 0x6f03ebf0" and
          s6.get("0x6f11d1c7") == "MOVDQU xmmword ptr [EBX + 0x24], XMM0")
    check("E6 骨架共享汇总（6 体＝6f041860 汇聚原语消费面）",
          all(any("CALL 0x6f041860" in v for v in stations(je, k).values())
              for k in ("0x6f108780", "0x6f1096d0", "0x6f109bc0", "0x6f10bfc0", "0x6f10cc20", "0x6f11d0b0")))

    emit("")
    emit("== F. vtable 身份 join（在库 e0250e/e0250h）==")
    e0250e = read_doc("evidence/summaries/e0250e-bodies-asm.txt")
    e0250h = read_doc("evidence/summaries/e0250h-walk-asm.txt")
    check("F1 CPoPosBh 段头＋RTTI（e0250e）",
          "段 [0x6f9609d4,0x6f960a34)" in e0250e and ".?AVCPoPosBh@NIpse@@" in e0250e)
    check("F2 vt+0x28=6f11eb30（e0250e L540 钉值行）",
          "+0x028 0x6f9609fc: 0x6f11eb30" in e0250e)
    check("F3 vt+0x48=6f11f510（e0250e L548）",
          "+0x048 0x6f960a1c: 0x6f11f510" in e0250e)
    check("F4 CRlProperty 段＋RTTI（e0250e）",
          "段 [0x6f96050c,0x6f960558)" in e0250e and ".?AVCRlProperty@NIpse@@" in e0250e)
    check("F5 CRlProperty vt+0x28=6f10d700（e0250e L347）",
          "+0x028 0x6f960534: 0x6f10d700" in e0250e)
    check("F6 e0250h 紧凑表独立互证（+028=6f11eb30 +048=6f11f510 同表）",
          "+028=6f11eb30" in e0250h and "+048=6f11f510" in e0250h)

    emit("")
    emit("== G. 双阈值源定谳（任务②；ws17d e9a0＋ws18b read_bytes＋在库 join）==")
    e = stations(j17d, "0x6f10e9a0")
    check("G1 e9a0 eps 绝对寻址站 [0x6fbc5fd8]（非 mgr 解引用形）",
          e.get("0x6f10e9b2") == "MOVSS XMM0, dword ptr [0x6fbc5fd8]")
    check("G1 阈值基址 [ECX+0x50]（L 槽）", e.get("0x6f10e9a6") == "LEA EAX, [ECX + 0x50]")
    check("G1 软减 528b0＋abs 位＋SETA", e.get("0x6f10e9ad") == "CALL 0x6f0528b0" and
          e.get("0x6f10e9bc") == "AND EAX, 0x7fffffff" and e.get("0x6f10e9ca") == "SETA AL")
    hx = rb_hex(jb, "0x6fb59470")
    check("G2 DAT_6fb59470 盘面=dword0 0x3556bf95（read_bytes 实证）",
          hx == "95bf5635f304b53fffff7f7fffff7fff" and
          int.from_bytes(bytes.fromhex(hx)[:4], "little") == 0x3556BF95, str(hx))
    tailchain = read_doc("evidence/summaries/e0250-tailchain.txt")
    check("G2 在库 tailchain L102 钉值全符（95bf5635）", "0x6fb59470=0x3556bf95" in tailchain)
    e0250 = read_doc("docs/evidence/e0250.md")
    check("G2 e0250 常量窗「8e-7（0x6fb59470）」（L482）",
          "8e-7（0x6fb59470）" in e0250)
    import struct
    f_val = struct.unpack("<f", bytes.fromhex("95bf5635"))[0]
    check("G2 tailchain「≈2.133e-6」记法勘误候选成立（位级复算 0x3556bf95≈8e-7）",
          "≈2.133e-6" in tailchain and abs(f_val - 8e-7) < 1e-6, "float=%r" % f_val)
    z16 = rb_hex(jb, "0x6fbc5fd0")
    check("G3 [0x6fbc5fd8] 盘面 16B 窗全零＝BSS（运行期由 0x6f003450 赋值）",
          z16 == "0" * 32, str(z16))
    e0247 = read_doc("docs/evidence/e0247.md")
    check("G3 E-0247 L180 字段表在档（eps=[0x6fbc5fd8]＝0.005f 初始化器 0x6f003450 全链）",
          "eps=[0x6fbc5fd8]" in e0247 and "0x6f003450" in e0247 and "0x3ba3d70a" in e0247)
    check("G3 E-0247 L180 lis+0x50=L/lis+0x54=dir 字段名在档",
          "L=[lis+0x50]" in e0247 and "dir=[lis+0x54]" in e0247)
    check("G4 e5b0/e660 写槽与 E-0247 字段 join（dir=[+0x54]/L=[+0x50]）",
          a.get("0x6f10e5ba", "").endswith("[ECX + 0x54], EAX") and
          b.get("0x6f10e66c", "").endswith("[ECX + 0x50], EAX"))
    check("G4 WS30 ③「零元」记法域内正名候选＝L 阈值槽（e9a0 基址=+0x50）",
          e.get("0x6f10e9a6", "").endswith("[ECX + 0x50]"))
    emit("[NOTE] G 判读：[0x6fbc5fd8]＝E-0247 FloatListener eps 槽（0.005f）；")
    emit("       「mgr+0x28」＝0x6fbc5fb0+0x28 同址算术读法（两读法同址不冲突）；")
    emit("       DAT_6fb59470＝常量池 ε（0x3556bf95=8e-7，walker 冲零/e380 距离监视）＝另一源。")

    emit("")
    emit("== H. 6f11eb30 param_1 身份（任务③）==")
    call_11eb = None
    for rr in j16v["results"]:
        if rr["call"]["tool"] == "procedure_callers" and rr["call"]["args"].get("procedure") == "0x6f11eb30":
            call_11eb = json.loads(rr["result"]["content"][0]["text"])["normalized_result"]
    check("H1 callers=[]（在库 ws16v 机械复钉）", call_11eb == [], str(call_11eb))
    check("H2 param_1 类＝CPoPosBh@NIpse（vt 0x6f9609d4 slot+0x28 承载 6f11eb30）",
          "+0x028 0x6f9609fc: 0x6f11eb30" in e0250e and ".?AVCPoPosBh@NIpse@@" in e0250e)
    check("H3 纯虚槽进入形非孤儿（E-0323 期刊化族定位；e0231 WS29 ⑨ 在档）",
          "纯虚槽进入形" in read_doc("docs/evidence/e0231.md"))

    emit("")
    emit("== I. CSiRequest 四池模板类属对合（任务④；e0002 RTTI 全表）==")
    rt = read_doc("evidence/summaries/e0002-rtti-all-classes.txt")
    fams = [
        (".?AV?$CSiRequest@VCAgentTimer@@K@NIpse@@", "K"),
        (".?AV?$CSiRequest@VCProximityMap@NIpse@@K@NIpse@@", "K"),
        (".?AV?$CSiRequest@VCPrRelation@NIpse@@J@NIpse@@", "J"),
        (".?AV?$CSiRequest@VCPrBehavior@NIpse@@J@NIpse@@", "J"),
    ]
    for i, (pat, key) in enumerate(fams):
        check("I%d %s" % (i + 1, pat), pat in rt, "键型 " + key)
    comp = 0
    for t in ("CAgentTimer", "CProximityMap@NIpse", "CPrRelation@NIpse", "CPrBehavior@NIpse"):
        for wrap in ("CPriorityQ", "CDynTable", "CMemBlockT"):
            pat = "?$%s@PAV?$CSiRequest@V%s" % (wrap, t)
            comp += 1 if pat in rt else 0
    check("I5 四族伴生三件套 CPriorityQ/CDynTable/CMemBlockT 全命中", comp == 12,
          "12/12（NTempest 模板伴生族）")
    check("I6 K/J 键型分立（CAgentTimer·CProximityMap=K／CPrRelation·CPrBehavior=J）",
          "@VCAgentTimer@@K@" in rt and "@VCProximityMap@NIpse@@K@" in rt and
          "@VCPrRelation@NIpse@@J@" in rt and "@VCPrBehavior@NIpse@@J@" in rt)

    emit("")
    emit("## 汇计")
    emit("PASS=%d FAIL=%d" % (PASS, FAIL))
    sys.exit(0 if FAIL == 0 else 1)


if __name__ == "__main__":
    try:
        main()
    finally:
        if "--write" in sys.argv:
            SUM.write_bytes(("\n".join(LINES) + "\n").encode("utf-8"))
            h = hashlib.sha256(SUM.read_bytes()).hexdigest()
            print("WROTE %s sha256=%s" % (SUM, h))
        elif "--check" in sys.argv:
            disk = SUM.read_bytes()
            h_disk = hashlib.sha256(disk).hexdigest()
            out = "\n".join(LINES) + "\n"
            h_calc = hashlib.sha256(out.encode("utf-8")).hexdigest()
            print("CHECK %s sha256=%s %s" % (SUM, h_disk,
                                             "OK" if h_disk == h_calc and disk.decode("utf-8") == out else "MISMATCH"))
            sys.exit(0 if h_disk == h_calc else 1)
        else:
            print("\n".join(LINES[-8:]))
            print("PASS=%d FAIL=%d" % (PASS, FAIL))
            sys.exit(0 if FAIL == 0 else 1)
