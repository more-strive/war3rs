#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev12_static.py —— WSIM-EV12（对局台账 R246 沿留清账）纯静态复核探针。

本窗＝R246（WSIM-EV11 f22ffcbd）沿留移交节逐项清账：
  ①六旁站 14 件体级分层：在库引用四件（6f053b90/6f04d420/6f04d490/6f03ebf0）
    ＋ws19a 新取证十件（6f1081d0/6f109830/6f109910/6f035c60/6f0faed0/6f0380b0/
    6f0434f0/6f11f530/6f11e850/6f1a7550）＋a480（6f10a480）装载头段；
  ②两宿主类属定谳（6f4c0c90=InstanceGenerator<CBuffCripple> vt+0x4c census+xref
    双钉／6f3c4e30=共享帮助体 39 callers）＋三流对象类＋e5b0/e660 自身 callers
    （单一共享 6f045060 双旗装载体 ws19c）＋a480 实参对象类（dest=域对象/src=reader）；
  ③「两取反旗」写读闭环定谳＝一旗两测（ws16q 三门 asm＋Ghidra 伪码双通道＋
    ws19a 两取消体＋ws19b OR 0x10000 普查 18 站／word·byte 形零命中）；
  ④e0250 记法勘误裁定（勘误注记落档＋tailchain sha 锁核）。

权威输入＝本窗三批 REA raw（ws19a–c，subject.sha256=Game.dll e04d1716…0c3a）
＋在库 ws16q raw（fire 三门）＋wsimsub 摘要（InstanceGenerator census）＋
e0210/e0211/e0229/e0257/e0269/e0313/e0314/e0319/e0264 档面 grep＋e0231 WS32/
勘误注记三＋e0250 勘误注记自检。零 REA 复调、零视觉判读；全部断言＝raw JSON
机械解码＋asm 行 token＋callers/xrefs 列表对拍＋search_bytes 计数对拍＋在库档面
grep。用法：probe_e0231ev12_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev12-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import json
import sys
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev12-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_A = "out-20261212013431-ws19a-ev12a-sidebodies-dloy.json"
F_B = "out-20261212013436-ws19b-ev12b-callers-vtable-flags-0wqp.json"
F_C = "out-20261212013849-ws19c-ev12c-dualwrite-caller-gq4n.json"
F_16Q = "out-20261211131258-ws16q-ev8b-lqueue-reg-lp1i.json"  # 在库 R239（fire 三门）

SHA = {
    F_A: "a26b239af7707c5b1e39512e5eaf4fa46dc0d4e4baf27bb9ba7dd259a012a70e",
    F_B: "b6b0cdf50df3d263693dcbd44ee9d95ab9a0823a2f7344020de8411e817d8c44",
    F_C: "80a5c07918ef4647143419106c0570b1d59986ba04e9a7d35967406aa723e696",
    F_16Q: "fc911637c7e81c827bb63481007cff9ee4b9e69933d8818fbc362ec9e9f91214",
}
TAILCHAIN_SHA = "9bfb7005d3815d127d06375af2888c8384d5e6987d4ed7c9f00d01e1db256061"

SIZES = {  # ws19a procedure_info: (length, start, end)
    "0x6f1081d0": (122, "0x6f1081d0", "0x6f108249"),
    "0x6f109830": (212, "0x6f109830", "0x6f109903"),
    "0x6f109910": (402, "0x6f109910", "0x6f109aa1"),
    "0x6f035c60": (92, "0x6f035c60", "0x6f035cbb"),
    "0x6f0faed0": (342, "0x6f0faed0", "0x6f0fb025"),
    "0x6f0380b0": (89, "0x6f0380b0", "0x6f038108"),
    "0x6f0434f0": (59, "0x6f0434f0", "0x6f04352a"),
    "0x6f11f530": (28, "0x6f11f530", "0x6f11f54b"),
    "0x6f11e850": (496, "0x6f11e850", "0x6f11ea3f"),
    "0x6f1a7550": (72, "0x6f1a7550", "0x6f1a7597"),
    "0x6f10a480": (108, "0x6f10a480", "0x6f10a4eb"),
}

A480_CALLERS = ["0x6f0f2ad0", "0x6f0f2b80", "0x6f10b740", "0x6f10b780",
                "0x6f10d2f0", "0x6f10d310", "0x6f10d700", "0x6f10dcb0",
                "0x6f10dce0", "0x6f10dd20", "0x6f11ddc0"]

C3C4E30_CALLERS = ["0x6f400820", "0x6f401180", "0x6f401310", "0x6f401d90",
                   "0x6f401e60", "0x6f401f30", "0x6f4c05c0", "0x6f4c07f0",
                   "0x6f4c08c0", "0x6f4c0990", "0x6f4c0a60", "0x6f4c0b70",
                   "0x6f4fcec0", "0x6f4fd0d0", "0x6f4fd1e0", "0x6f5132b0",
                   "0x6f5415d0", "0x6f5416a0", "0x6f541a30", "0x6f541ab0",
                   "0x6f541d00", "0x6f541e40", "0x6f541f20", "0x6f581f60",
                   "0x6f582610", "0x6f5827e0", "0x6f582890", "0x6f582b40",
                   "0x6f582d70", "0x6f582ee0", "0x6f5cdf10", "0x6f5ce1b0",
                   "0x6f5ce5e0", "0x6f5ce750", "0x6f5ce810", "0x6f5ce9d0",
                   "0x6f6216d0", "0x6f63c0f0", "0x6f89ceb0"]

C3C4E30_XREFS = ["0x6f4008b1", "0x6f4011f3", "0x6f4013a4", "0x6f401e21",
                 "0x6f401ef1", "0x6f401fc1", "0x6f4c0678", "0x6f4c0881",
                 "0x6f4c0951", "0x6f4c0a14", "0x6f4c0ae4", "0x6f4c0c01",
                 "0x6f4fcf44", "0x6f4fd191", "0x6f4fd281", "0x6f513334",
                 "0x6f541644", "0x6f541714", "0x6f541aa3", "0x6f541b24",
                 "0x6f541d74", "0x6f541ec4", "0x6f541fc4", "0x6f582011",
                 "0x6f5826b1", "0x6f582854", "0x6f58294e", "0x6f582c0e",
                 "0x6f582df4", "0x6f582f74", "0x6f5cdfc1", "0x6f5ce261",
                 "0x6f5ce664", "0x6f5ce7d4", "0x6f5ce894", "0x6f5cea54",
                 "0x6f621781", "0x6f63c268", "0x6f63c420", "0x6f89cfcb",
                 "0x6f89d031"]

OR48 = ["0x6f043500", "0x6f043bf2", "0x6f043c68", "0x6f0f9232", "0x6f109e4f",
        "0x6f109efa", "0x6f109fb0", "0x6f109fc5", "0x6f11df4f", "0x6f11dfcf",
        "0x6f11e047", "0x6f11e067", "0x6f11f2c9", "0x6f11f53a"]
OR49 = ["0x6f043a79", "0x6f0fb179", "0x6f10abb9", "0x6f11e4b9"]
ZERO_PATS = (["66 83 48 12 01", "66 83 49 12 01", "66 83 4a 12 01",
              "66 83 4b 12 01", "66 83 4d 12 01", "66 83 4e 12 01",
              "66 83 4f 12 01", "c6 48 12 01", "c6 49 12 01", "c6 4a 12 01",
              "c6 4b 12 01", "c6 4d 12 01", "c6 4e 12 01", "c6 4f 12 01"])

STATIONS = {
    "0x6f1081d0": ["0x6f1081e2: CALL 0x6f053a90", "0x6f1081e9: CALL 0x6f052f30",
                   "0x6f108231: MOV dword ptr [EDX + 0x8], ECX",
                   "0x6f108240: MOV dword ptr [EDX + 0xc], ECX",
                   "0x6f108247: RET 0x8"],
    "0x6f109830": ["0x6f109850: MOV ECX, dword ptr [EDI + 0x24c]",
                   "0x6f109857: CALL 0x6f0f5b30", "0x6f109881: CALL 0x6f0f5b30",
                   "0x6f1098a3: CALL 0x6f0f5b30", "0x6f1098c5: CALL 0x6f0f5b30",
                   "0x6f1098d6: MOV EDX, 0xc0000000", "0x6f1098db: SHR EDX, CL",
                   "0x6f1098ec: MOV EAX, 0x80000000",
                   "0x6f1098f1: AND EDX, dword ptr [ESI + 0x4]",
                   "0x6f109901: RET 0x14"],
    "0x6f109910": ["0x6f10991e: MOV ESI, dword ptr [EDI + 0x3c]",
                   "0x6f109933: MOV EAX, dword ptr [EDI + 0x28]",
                   "0x6f109939: LEA EAX, [EAX + ECX*0x8]",
                   "0x6f10994a: AND EAX, 0xc0000000",
                   "0x6f10994f: CMP EAX, 0x40000000",
                   "0x6f109956: CMP EAX, 0x80000000",
                   "0x6f109964: CMP byte ptr [EAX + 0x6], DL",
                   "0x6f109a7e: MOV EAX, 0x40000000", "0x6f109a9f: RET 0x14"],
    "0x6f035c60": ["0x6f035c6d: CMP EDI, EDX",
                   "0x6f035ca4: CALL dword ptr [0x6f94e46c]",
                   "0x6f035cad: SUB dword ptr [EBX + 0x1c], ESI",
                   "0x6f035cb9: RET 0x8"],
    "0x6f0faed0": ["0x6f0faf3f: CMP dword ptr [EDX], EDI",
                   "0x6f0faf8a: CALL 0x6f1b6dd0", "0x6f0fafbe: CALL 0x6f1b6dd0",
                   "0x6f0fafd9: PUSH 0x1000000",
                   "0x6f0fb00f: MOVDQU xmmword ptr [EAX], XMM0",
                   "0x6f0fb023: RET 0x4"],
    "0x6f0380b0": ["0x6f0380ca: CALL dword ptr [EDX + 0x1c]",
                   "0x6f0380d1: CALL 0x6f02fbf0",
                   "0x6f0380ea: DEC dword ptr [ECX + 0x4]",
                   "0x6f0380f1: CALL dword ptr [EAX]",
                   "0x6f0380fb: INC dword ptr [EDI + 0x4]",
                   "0x6f038106: RET 0x4"],
    "0x6f0434f0": ["0x6f0434fa: TEST byte ptr [EAX + 0x12], 0x1",
                   "0x6f043500: OR dword ptr [EAX + 0x10], 0x10000",
                   "0x6f043507: MOV dword ptr [ESI + 0xc], 0x0",
                   "0x6f043515: DEC dword ptr [ECX + 0x4]",
                   "0x6f04351c: CALL dword ptr [EAX]",
                   "0x6f043525: AND dword ptr [ESI + 0x10], 0xfffffff9",
                   "0x6f04352a: RET"],
    "0x6f11f530": ["0x6f11f530: MOV EAX, dword ptr [ECX + 0xbc]",
                   "0x6f11f53a: OR dword ptr [EAX + 0x10], 0x10000",
                   "0x6f11f541: MOV dword ptr [ECX + 0xbc], 0x0",
                   "0x6f11f54b: RET"],
    "0x6f11e850": ["0x6f11e8a8: MOVSS XMM0, dword ptr [0x6fb59468]",
                   "0x6f11e96c: MOV dword ptr [EBP + -0x30], 0x5e70726f",
                   "0x6f11e9c6: CALL dword ptr [EAX + 0x20]",
                   "0x6f11ea02: CALL 0x6f11e680", "0x6f11ea1c: CALL 0x6f11fe70",
                   "0x6f11ea3f: RET"],
    "0x6f1a7550": ["0x6f1a7558: SHR EDI, 0x2",
                   "0x6f1a7570: MOV dword ptr [ECX], EDX",
                   "0x6f1a7595: RET 0x4"],
    "0x6f10a480": ["0x6f10a48d: LEA EDX, [EBX + 0x44]",
                   "0x6f10a490: CALL 0x6f0527b0", "0x6f10a49b: CALL 0x6f04d4f0",
                   "0x6f10a4a6: CALL 0x6f04d4c0",
                   "0x6f10a4bd: MOV ECX, dword ptr [0x6fbc5fb0]",
                   "0x6f10a4c4: CALL 0x6f108da0", "0x6f10a4d0: CALL 0x6f10a3f0",
                   "0x6f10a4e9: RET 0x4"],
    "0x6f037140": ["0x6f037143: MOVZX EAX, word ptr [ESI + 0x12]",
                   "0x6f037147: NOT EAX", "0x6f037149: TEST AL, 0x1",
                   "0x6f03714b: JZ 0x6f037171",
                   "0x6f037156: MOV EAX, dword ptr [ESI + 0x10]",
                   "0x6f037159: TEST AL, 0x1", "0x6f03715d: SHR EAX, 0x10",
                   "0x6f037160: NOT EAX", "0x6f037162: TEST AL, 0x1",
                   "0x6f037164: JZ 0x6f037171", "0x6f03716a: CALL 0x6f0364c0",
                   "0x6f037174: LEA ECX, [ESI + -0x4]"],
    "0x6f045060": ["0x6f04506a: CALL 0x6f037350", "0x6f04506f: PUSH 0x0",
                   "0x6f045078: CALL 0x6f10e5b0", "0x6f04507d: PUSH 0x1",
                   "0x6f045084: CALL 0x6f10e660", "0x6f04508b: RET 0x8"],
}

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
    for r in job["results"]:
        a = r["call"]["args"]
        if r["call"]["tool"] == tool and a.get("procedure", a.get("address")) == key:
            return json.loads(r["result"]["content"][0]["text"])["normalized_result"]
    return None


def alines(job, key):
    n = nr_of(job, "procedure_assembly", key)
    return [l.strip() for l in n.splitlines() if l.strip()] if isinstance(n, str) else []


def info(job, key):
    return nr_of(job, "procedure_info", key)


def file_sha(name):
    return hashlib.sha256((RAW / name).read_bytes()).hexdigest()


def read_doc(rel):
    return (ROOT / rel).read_text(encoding="utf-8", errors="replace")


def main():
    ja, jb, jc = load(F_A), load(F_B), load(F_C)
    j16q = load(F_16Q)

    emit("# WSIM-EV12（R247）纯静态复核探针 — 六旁站十件＋a480＋两宿主类属＋")
    emit("# e5b0/e660 caller＋取消旗写读闭环＋E-0250 记法勘误裁定")
    emit("")
    emit("== 0. raw 身份 ==")
    for tag, f in [("ws19a", F_A), ("ws19b", F_B), ("ws19c", F_C),
                   ("ws16q(in-lib)", F_16Q)]:
        check("S0 %s sha256 PIN" % tag, file_sha(f) == SHA[f], SHA[f][:16] + "…")
    for tag, f in [("ws19a", F_A), ("ws19b", F_B), ("ws19c", F_C)]:
        j = load(f)
        sc = j["results"][0]["result"]["structuredContent"]
        dig = sc["subject"]["digest"]["sha256"]
        check("S0 %s subject digest" % tag, dig == GAME_DLL_SHA, dig[:16] + "…")

    emit("")
    emit("== A. ws19a 十一件体级（sizes/范围/stations）==")
    for addr, (ln, s, e) in SIZES.items():
        n = info(ja, addr)
        body = n.get("body", {})
        rng = body.get("ranges", [{}])[0]
        ok = (n.get("length") == ln and body.get("total_bytes") == ln
              and rng.get("start") == s and rng.get("end") == e)
        check("A %s %dB [%s,%s]" % (addr, ln, s, e), ok,
              "len=%s bytes=%s" % (n.get("length"), body.get("total_bytes")))
    for addr, want in STATIONS.items():
        if addr == "0x6f037140":
            continue  # ws16q 域，B 节
        if addr == "0x6f045060":
            continue  # ws19c 域，F 节
        sm = alines(ja, addr)
        missing = [w for w in want if w not in sm]
        check("A %s stations %d/%d" % (addr, len(want) - len(missing), len(want)),
              not missing, ("missing: " + "; ".join(missing)) if missing else "")
    ac = nr_of(ja, "procedure_callers", "0x6f10a480")
    check("A a480 callers 11 站 PIN", ac == A480_CALLERS, str(len(ac or [])))

    emit("")
    emit("== B. fire 三门取消旗一旗两测（ws16q 在库 asm＋Ghidra 伪码双通道）==")
    sm = alines(j16q, "0x6f037140")
    want = STATIONS["0x6f037140"]
    missing = [w for w in want if w not in sm]
    check("B1 6f037140 三旗门 stations %d/%d" % (len(want) - len(missing), len(want)),
          not missing, ("missing: " + "; ".join(missing)) if missing else "")
    bd = nr_of(j16q, "batch_decompile", None)
    if bd is None:
        for r in j16q["results"]:
            if r["call"]["tool"] == "batch_decompile":
                bd = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
    pcs = {it["address"]: it.get("pseudocode", "") for it in bd["items"]}
    check("B2 前门=ushort+0x12 bit0 取反", "~*(ushort *)(in_ECX + 0x12) & 1" in pcs.get("0x6f037140", ""))
    check("B3 后门=dword+0x10>>0x10 同 bit16（伪码双通道）",
          "~(*(uint *)(in_ECX + 0x10) >> 0x10) & 1" in pcs.get("0x6f037140", ""))
    check("B4 族1 6f0370f0 槽3 重插 6f036450",
          "+ 0xc))()" in pcs.get("0x6f0370f0", "") and "FUN_6f036450(in_ECX)" in pcs.get("0x6f0370f0", ""))
    check("B5 族2 6f037190 槽18 重插 6f036530",
          "+ 0x48))()" in pcs.get("0x6f037190", "") and "FUN_6f036530(in_ECX)" in pcs.get("0x6f037190", ""))

    emit("")
    emit("== C. 取消旗写方普查（ws19b search_bytes OR 0x10000）==")
    def search_matches(pat):
        n = None
        for r in jb["results"]:
            if r["call"]["tool"] == "search_bytes" and r["call"]["args"].get("pattern") == pat:
                n = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
        return (n.get("matches") or []) if isinstance(n, dict) else []
    m48 = search_matches("81 48 10 00 00 01")
    m49 = search_matches("81 49 10 00 00 01")
    check("C1 OR [eax+disp8] 形 14 站 PIN", [m["address"] for m in m48] == OR48,
          "%d 站" % len(m48))
    check("C2 OR [ecx+disp8] 形 4 站 PIN", [m["address"] for m in m49] == OR49,
          "%d 站" % len(m49))
    check("C3 写方合计 18 站（14+4）", len(m48) + len(m49) == 18, "18")
    check("C4 写方宿主 6f0434f0（取消原语本尊）", m48 and m48[0]["address"] == "0x6f043500"
          and (m48[0].get("procedure") or {}).get("address") == "0x6f0434f0")
    zok = all(len(search_matches(p)) == 0 for p in ZERO_PATS)
    check("C5 word/byte 小形 14 式全零（写方独占 dword OR imm32）", zok,
          "%d 式" % len(ZERO_PATS))
    for p in ("30 4e 3c 6f", "90 c0 4c 6f"):
        check("C6 vtable dword 形 %s 零命中（search 域局限注记）" % p,
              len(search_matches(p)) == 0)

    emit("")
    emit("== D. callers/xrefs 面（ws19b）==")
    ce5 = nr_of(jb, "procedure_callers", "0x6f10e5b0")
    ce6 = nr_of(jb, "procedure_callers", "0x6f10e660")
    check("D1 e5b0 callers=[6f045060] 单一共享", ce5 == ["0x6f045060"], str(ce5))
    check("D2 e660 callers=[6f045060] 单一共享", ce6 == ["0x6f045060"], str(ce6))
    c4c = nr_of(jb, "procedure_callers", "0x6f4c0c90")
    check("D3 4c0c90 callers=[6f5cea60] 唯一", c4c == ["0x6f5cea60"], str(c4c))
    c3c = nr_of(jb, "procedure_callers", "0x6f3c4e30")
    check("D4 3c4e30 callers 39 站 PIN（共享帮助体）", c3c == C3C4E30_CALLERS,
          "%d 站" % len(c3c or []))
    x4c = nr_of(jb, "xrefs", "0x6f4c0c90")
    check("D5 4c0c90 xrefs=[6f5cea69, 6f9cfae4]（.rdata vtable 项）",
          x4c == ["0x6f5cea69", "0x6f9cfae4"], str(x4c))
    check("D6 vft+0x4c 算术互证 0x6f9cfa98+0x4c=0x6f9cfae4",
          int("0x6f9cfa98", 16) + 0x4C == int("0x6f9cfae4", 16))
    x3c = nr_of(jb, "xrefs", "0x6f3c4e30")
    check("D7 3c4e30 xrefs 41 站 PIN（全 .text 无 .rdata 项）", x3c == C3C4E30_XREFS,
          "%d 站" % len(x3c or []))

    emit("")
    emit("== E. 宿主类属在库 join（wsimsub census＋档面）==")
    ws = read_doc("evidence/summaries/e0231-wsimsub-ev-static.txt")
    check("E1 census Cripple s19(+4c)=0x6f4c0c90",
          "s19(+4c)=0x6f4c0c90" in ws and "InstanceGenerator@VCBuffCripple" in ws)
    check("E2 census ThunderClap s19(+4c)=0x6f5132b0（姊妹体 join）",
          "s19(+4c)=0x6f5132b0" in ws and "InstanceGenerator@VCBuffCreepThunderClap" in ws)
    e231 = read_doc("docs/evidence/e0231.md")
    check("E3 L1708 readers 全景 a480 重建体行在库", "0x6f10a480（重建体" in e231)
    e319 = read_doc("docs/evidence/e0319.md")
    check("E4 E-0319 版本 getter 6f2f20e0=[store+0x238] 在档",
          "FUN_6f2f20e0" in e319 and "ecx+0x238" in e319 and "0x1778" in e319)
    check("E5 e0231 WS32/勘误注记三 自检（本窗档面落位）",
          "WS32／六旁站十件体级" in e231 and "勘误注记三" in e231
          and "0x5e70726f" in e231 and "bit16＝条目取消旗" in e231)

    emit("")
    emit("== F. 6f045060 双旗装载体（ws19c）==")
    n = info(jc, "0x6f045060")
    body = n.get("body", {})
    rng = body.get("ranges", [{}])[0]
    check("F1 6f045060 46B [0x6f045060,0x6f04508d]",
          n.get("length") == 46 and rng.get("start") == "0x6f045060"
          and rng.get("end") == "0x6f04508d",
          "len=%s" % n.get("length"))
    sm = alines(jc, "0x6f045060")
    want = STATIONS["0x6f045060"]
    missing = [w for w in want if w not in sm]
    check("F2 双旗装载体 stations %d/%d" % (len(want) - len(missing), len(want)),
          not missing, ("missing: " + "; ".join(missing)) if missing else "")

    emit("")
    emit("== G. 在库引用四件档面（查库先行命中即引）==")
    e211 = read_doc("docs/evidence/e0211.md")
    check("G1 E-0211 6f053b90 体真相＋INT2F 测试向量",
          "浮点指数标度打包" in e211 and "INT2F 0x6f053b90" in e211
          and "0x40C00000" in e211)
    e210 = read_doc("docs/evidence/e0210.md")
    check("G2 E-0210 读原语定案 6f04d420=read word", "FUN_6f04d420=read word" in e210)
    e229 = read_doc("docs/evidence/e0229.md")
    check("G3 E-0229 6f04d490 dword 读用例", "FUN_6f04d490" in e229)
    e314 = read_doc("docs/evidence/e0314.md")
    check("G4 E-0314 6f03ebf0 参数化现位 pos(v)={base+vel·v}",
          "FUN_6f03ebf0" in e314 and "{base+vel·v}" in e314)
    e313 = read_doc("docs/evidence/e0313.md")
    e264 = read_doc("docs/evidence/e0264.md")
    check("G5 E-0313/E-0264 6f0434f0 注销 join 两档",
          "FUN_6f0434f0" in e313 and "FUN_6f0434f0" in e264)

    emit("")
    emit("== H. e0250 记法勘误裁定＋tailchain sha 锁（任务④）==")
    e250 = read_doc("docs/evidence/e0250.md")
    check("H1 e0250 勘误注记落位（EV12 裁定节）",
          "勘误注记（2026-12-12 WSIM-EV12" in e250 and "7.9965e-7" in e250)
    tc = (ROOT / "evidence" / "summaries" / "e0250-tailchain.txt").read_bytes()
    th = hashlib.sha256(tc).hexdigest()
    check("H2 tailchain 摘要 sha 锁不改", th == TAILCHAIN_SHA, th[:16] + "…")
    check("H3 tailchain 受影响行仍在（L48/L102 原样）",
          "≈2.13e-6" in tc.decode("utf-8", "replace")
          and "≈2.133e-6" in tc.decode("utf-8", "replace"))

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
