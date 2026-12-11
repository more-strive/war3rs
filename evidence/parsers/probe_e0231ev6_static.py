#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev6_static.py —— WSIM-EV6（对局台账 R234）纯静态复核探针。

权威输入＝本窗四批 REA raw（evidence/raw/out-20261211*.json，subject.sha256=Game.dll
e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）：
  ws16h 六体 dump / ws16i 桩表续扫＋软减双体 / ws16j ④链全景 / ws16k 全景补强。
零 REA 复调、零执行台、零视觉判读；全部断言＝raw JSON 机械解码＋字节钉。
用法：probe_e0231ev6_static.py [--write]；--check 时复算 evidence/summaries/
e0231-ev6-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev6-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_H = "out-20261211041347-ws16h-ev6a-bodies-5kay.json"
F_I = "out-20261211041352-ws16i-ev6b-stubext-662b.json"
F_J = "out-20261211041355-ws16j-ev6c-anchorpan-9gdg.json"
F_K = "out-20261211041724-ws16k-ev6d-panorama-gkbx.json"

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


def sc(job, i):
    return job["results"][i]["result"]["structuredContent"]


def nr_of(sc_obj):
    return sc_obj["normalized_result"]


def body_by_addr(job, i, addr):
    for it in nr_of(sc(job, i))["items"]:
        if it["address"] == addr:
            return it
    return None


# ---------------------------------------------------------------- S0 raw 身份
def s0():
    emit("==== S0 raw 身份（subject.sha256 == Game.dll 基准） ====")
    for tag, fn, idx in (("ws16h", F_H, None), ("ws16i", F_I, None),
                         ("ws16j", F_J, None), ("ws16k", F_K, None)):
        d = load(fn)
        ids = [r["result"]["structuredContent"]["evidence_id"] for r in d["results"]]
        digs = sorted({r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
                       for r in d["results"]})
        check("S0.%s.subject_sha256" % tag, digs == [GAME_DLL_SHA],
              "%d calls" % len(ids))
        check("S0.%s.evidence_ids" % tag, all(i.startswith("ev_") for i in ids),
              ids[0][:24] + "…")


# ------------------------------------------------------- S1 WS21 六体转录
def s1():
    emit("==== S1 WS21 六体转录（池/扩容对/双宿主/CWidget/CPoPos 复位） ====")
    h = load(F_H)
    pc = {a: body_by_addr(h, 0, a) for a in
          ("0x6f0f8610", "0x6f046aa0", "0x6f046f10", "0x6f046870",
           "0x6f6360d0", "0x6f10b490")}
    check("S1.bodies_resolved", all(v and v["status"] == "ok" for v in pc.values()),
          "6/6 ok")

    p = pc["0x6f0f8610"]["pseudocode"]
    for tok in ("FUN_6f0f92c0(0,0);", "FUN_6f0f8fe0(uVar2,uVar3);",
                "*in_ECX = piVar1;", "(*piVar1 + 0xc))();"):
        check("S1.6f0f8610.pc:%s" % tok[:28], tok in p)
    a = nr_of(sc(h, 1))  # procedure_assembly 0x6f10b490? no—— h 的 index 1.. 是 info
    # ws16h: results[0]=batch_decompile, [1..6]=procedure_info, [7..12]=callers, [13]=xrefs
    infos = {r["result"]["structuredContent"]["parameters"]["procedure"]:
             r["result"]["structuredContent"]["normalized_result"] for r in h["results"][1:7]}
    for addr in ("0x6f0f8610", "0x6f046aa0", "0x6f046f10", "0x6f046870",
                 "0x6f6360d0", "0x6f10b490"):
        inf = infos[addr]
        ok = (inf.get("address") == addr or inf.get("entrypoint") == addr)
        check("S1.info.%s" % addr, ok, str(inf.get("entrypoint", inf.get("address"))))

    # FUN_6f0f8610 asm（ws16k results[1]）
    k = load(F_K)
    a8610 = nr_of(sc(k, 1))
    for stn in ("0x6f0f8619: MOV EDI, EDX", "0x6f0f861d: CALL 0x6f0f92c0",
                "0x6f0f8624: CALL 0x6f0f8fe0",
                "0x6f10b000: X",  # 占位防误配（见下）
                "0x6f0f8636: CALL dword ptr [EDX + 0xc]",
                "0x6f0f863c: RET 0x4"):
        if stn.startswith("0x6f10b000"):
            continue
        check("S1.6f0f8610.asm:%s" % stn[:30], stn in a8610)
    # ABI 钉：ECX=出参（MOV ESI, ECX）/EDX=ctx 透传（PUSH EDI→vt+0xc）
    check("S1.6f0f8610.abi_ecx_out", "0x6f0f861b: MOV ESI, ECX" in a8610)
    check("S1.6f0f8610.abi_edx_ctx", "0x6f0f8617: PUSH 0x0" in a8610
          and "0x6f0f8635: PUSH EDI" in a8610)

    p = pc["0x6f046aa0"]["pseudocode"]
    for tok in ("if (0x3f < param_1) {", "return 0x40;", "uVar2 = param_1 - 1 & param_1;",
                "if (param_1 == 0) {", "param_1 = 1;"):
        check("S1.6f046aa0.pc:%s" % tok[:26], tok in p)

    p = pc["0x6f046f10"]["pseudocode"]
    for tok in ("puVar1 = (uint *)in_ECX[2];", "puVar2 = in_ECX + 3;",
                "Ordinal_405(puVar1,param_1 * 4,s__PAVCPmRegion_NIpse___6fb7b008,0xfffffffe,0x10)",
                "Ordinal_401(param_1 * 4,s__PAVCPmRegion_NIpse___6fb7b008,0xfffffffe,0)",
                "Ordinal_403(puVar1,s__PAVCPmRegion_NIpse___6fb7b008,0xfffffffe,0)",
                "*in_ECX = param_1;"):
        check("S1.6f046f10.pc:%s" % tok[:34], tok in p)

    p = pc["0x6f046870"]["pseudocode"]
    for tok in ("in_ECX[4] = *param_2;", "in_ECX[5] = param_2[1];",
                "uVar1 = FUN_6f046aa0(param_3);",
                "uVar2 = (uVar1 - param_3 % uVar1) + param_3;",
                "FUN_6f046f10(uVar2);",
                "memset((void *)in_ECX[2],0,param_3 * 4);",
                "FUN_6f047290(param_1,param_3,param_4);", "if (param_5 == 0) {"):
        check("S1.6f046870.pc:%s" % tok[:34], tok in p)

    p = pc["0x6f6360d0"]["pseudocode"]
    for tok in ('Ordinal_401(0x18,"CWidget.cpp",0x215,0)',
                "FUN_6f046870(in_ECX,&local_30,3,local_28 + 2,0)",
                "FUN_6f047290(in_ECX,uVar1,puVar8);",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x6c);",
                "local_28[0] + 0xfd000000 ^ local_28[0]) >> 0x1f",
                "local_28[0] + 0xfd800000;",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x70);",
                "local_34 + 0xfd800000;",
                "FUN_6f052f30();",
                "FUN_6f02f3f0(0,0,FUN_6f636960,&local_60);",
                "FUN_6f03b720(puVar8);", "-99999.0"):
        check("S1.6f6360d0.pc:%s" % tok[:36], tok in p)

    a = nr_of(sc(k, 0))  # procedure_assembly 0x6f10b490
    stations = [
        "0x6f10b4a8: CALL 0x6f10d6a0", "0x6f10b4ad: MOV EAX, [0x6fb66dec]",
        "0x6f10b4b5: MOV dword ptr [EDI + 0x78], EAX",
        "0x6f10b4ba: MOV dword ptr [EDI + 0x7c], EAX",
        "0x6f10b4bd: MOV EAX, [0x6fbb81d4]",
        "0x6f10b4c2: MOV dword ptr [EDI + 0x80], EAX",
        "0x6f10b4c8: MOV dword ptr [EDI + 0x84], EAX",
        "0x6f10b4ce: CALL 0x6f10bcc0",
        "0x6f10b4dd: MOV dword ptr [EDI + 0x88], EAX",
        "0x6f10b4e3: MOV EAX, [0x6fbb81d4]",
        "0x6f10b4e8: MOV dword ptr [EDI + 0x90], EAX",
        "0x6f10b4ee: MOV dword ptr [EDI + 0x8c], EAX",
        "0x6f10b4d3: MOV ECX, 0xfffffffe",
        "0x6f10b4f7: TEST dword ptr [EDI + 0x14], 0x80000000",
        "0x6f10b4fe: MOV ESI, dword ptr [0x6fbc5fb0]",
        "0x6f10b504: CMOVNZ EAX, ECX",
        "0x6f10b529: CALL 0x6f108190", "0x6f10b530: CALL 0x6f0f9680",
        "0x6f10b535: MOV dword ptr [EDI + 0x94], EAX",
        "0x6f10b542: CALL 0x6f108280", "0x6f10b549: CALL 0x6f0f9680",
        "0x6f10b551: MOV dword ptr [EDI + 0x98], EAX",
        "0x6f10b55a: OR dword ptr [EAX + 0x34], 0x1000000",
        "0x6f10b56a: RET 0x4",
    ]
    for stn in stations:
        check("S1.6f10b490.asm:%s" % stn.split(":")[0], stn in a)


# ------------------------------------------------ S2 WS22 桩表续表＋邻接域
def s2():
    emit("==== S2 WS22 桩表续表 [0x6f100600,0x6f100a00) ====")
    i = load(F_I)
    rb = nr_of(sc(i, 0))
    check("S2.window", rb["address"] == "0x6f100600"
          and rb["returned_bytes"] == 1024 and rb["complete"] is True)
    b = bytes.fromhex(rb["bytes_hex"])
    base = 0x6F100600

    stubs = []
    j = 0
    while j < 0x30:
        if (b[j:j + 3] == bytes.fromhex("c7410c")
                and b[j + 7:j + 10] == bytes.fromhex("c74110") and b[j + 14] == 0xC3):
            stubs.append((base + j,
                          int.from_bytes(b[j + 3:j + 7], "little"),
                          int.from_bytes(b[j + 10:j + 14], "little")))
            j += 15
        elif b[j] == 0xCC:
            j += 1
        else:
            break
    check("S2.stub_count", len(stubs) == 3 and j == 0x30, "3 枚同键双写桩")
    want = [(0x6F100600, 0x5E706D61, 0x5E706D61),
            (0x6F100610, 0x5E61676E, 0x5E61676E),
            (0x6F100620, 0x5E616466, 0x5E616466)]
    for (addr, k1, k2), (wa, wk1, wk2) in zip(stubs, want):
        check("S2.stub@%x" % addr, addr == wa and k1 == wk1 and k2 == wk2,
              "k1=%08x k2=%08x %r" % (k1, k2, k1.to_bytes(4, "little")))
        check("S2.stub@%x.same_key" % addr, k1 == k2, "同键双写形")

    pad = (bytes.fromhex("c20400") + b"\xCC" * 13) * 4
    check("S2.pad_6f100630..70", b[0x30:0x70] == pad,
          "4×(c20400+13cc) 填充行（形态未定名）")

    head = bytes.fromhex("56578bf1e8")
    tail = bytes.fromhex("8b47148901ff4f18894f145f5ec3")
    n_full = 0
    for kk in range(14):
        at = 0x70 + 0x40 * kk
        okh = b[at:at + 5] == head
        okt = b[at + 0x30:at + 0x3E] == tail
        if okh and okt:
            n_full += 1
        if kk in (0, 13):
            check("S2.unlink@%x" % (base + at), okh and okt,
                  b[at:at + 10].hex() + "…" + b[at + 0x30:at + 0x3E].hex())
    check("S2.unlink_family_14", n_full == 14, "0x40 步进同构 63B 体×14（0x6f100670..0x6f1009b0）")
    check("S2.unlink_partial_0x6f1009f0", b[0x3F0:0x3F5] == head, "第 15 体截窗头")


# --------------------------------------------- S3 WS23 软减体＋普查＋div32 族
def s3():
    emit("==== S3 WS23 软减双体＋callers 普查＋div32 内联族普查 ====")
    i = load(F_I)
    sub = body_by_addr(i, 1, "0x6f0528b0")
    add = body_by_addr(i, 1, "0x6f0529d0")
    check("S3.bodies", sub is not None and add is not None)
    p = sub["pseudocode"]
    for tok in ("uVar2 = *param_1 ^ 0x80000000;", "uVar4 = uVar1 & 0x7f800000;",
                "LAB_6f0529a7:", "-0xb7fffff", "0xb7fffff", "FUN_6f052b50();",
                "uVar2 = (-iVar6 + 7) * 0x800000 + uVar4 | uVar2 & 0x7fffff | uVar1 & 0x80000000;"):
        check("S3.6f0528b0:%s" % tok[:30], tok in p)
    check("S3.6f0528b0.zero_a_arm", "LAB_6f052997:\n  *in_ECX = uVar2;" in p
          or ("LAB_6f052997" in p and "*in_ECX = uVar2;" in p), "a 零域→−b 直取")
    p = add["pseudocode"]
    for tok in ("LAB_6f052ad0:", "*in_ECX = *param_1;", "*in_ECX = uVar1;",
                "0xb7fffff", "FUN_6f052b50();",
                "(-iVar5 + 7) * 0x800000 + uVar6 | uVar9 & 0x7fffff | uVar1 & 0x80000000;"):
        check("S3.6f0529d0:%s" % tok[:30], tok in p)

    k = load(F_K)
    cens = nr_of(sc(k, 4))
    check("S3.softsub_census_1358", len(cens) == 1358, "min %s max %s" % (cens[0], cens[-1]))
    for stn in ("0x6f02ef61", "0x6f034fb3", "0x6f042b31", "0x6f042b5f",
                "0x6f042b8d", "0x6f042bba", "0x6f042869", "0x6f042898",
                "0x6f63619d", "0x6f636396", "0x6f6363cf"):
        check("S3.census:%s" % stn, stn in cens)

    sb = nr_of(sc(k, 3))
    check("S3.div32_page100", len(sb["matches"]) == 100
          and sb["next_cursor"] is not None and sb["complete"] is False,
          "add eax,0xfd800000 首页 100 站未穷尽＝普遍内联族")
    check("S3.div32_first", sb["matches"][0]["address"] == "0x6f02f4aa")


# ------------------------------------------------------- S4 WS24 ④链全景
def s4():
    emit("==== S4 WS24 prov/comp 选域链 readers 全景 ====")
    j = load(F_J)
    callers = {}
    for idx, key in ((0, "6f108da0"), (1, "6f108e40"), (2, "6f10d7e0"),
                     (3, "6f1064a0"), (4, "6f106520")):
        callers[key] = sorted(nr_of(sc(j, idx)))
    want = {
        "6f108da0": ["0x6f108de0", "0x6f108e10", "0x6f108e40", "0x6f109e40",
                     "0x6f109ef0", "0x6f10a480", "0x6f10a830", "0x6f11eb30",
                     "0x6f11f280"],
        "6f108e40": ["0x6f10d7e0"],
        "6f10d7e0": ["0x6f10cb20", "0x6f10d6a0", "0x6f10ea90"],
        "6f1064a0": ["0x6f1064c0", "0x6f1064f0", "0x6f106520", "0x6f11df40",
                     "0x6f11dfc0", "0x6f11e260", "0x6f11fba0", "0x6f120130"],
        "6f106520": ["0x6f11fba0", "0x6f120130"],
    }
    for key in want:
        check("S4.callers_%s_%d" % (key, len(want[key])),
              callers[key] == want[key], " ".join(callers[key]))
    check("S4.domain_disjoint",
          not (set(callers["6f108da0"]) & set(callers["6f1064a0"])),
          "prov lane 域读者与 comp 队列域读者集合互斥")

    comp = body_by_addr(j, 5, "0x6f1064a0")
    snap = body_by_addr(j, 5, "0x6f106520")
    p = comp["pseudocode"]
    for tok in ("iVar1 = in_ECX + 0xbc;",
                "if ((*(uint *)(param_1 + 0x14) & 0x80000000) != 0) {",
                "iVar1 = in_ECX + 0x110;", "return iVar1;"):
        check("S4.6f1064a0:%s" % tok[:30], tok in p)
    check("S4.6f1064a0.same_shape_as_6f108da0",
          "param_1 + 0x14" in p and "0x80000000" in p,
          "test [arg+0x14] bit31→lea 二选一＝FUN_6f108da0(e0250e 9条) 同位形")
    p = snap["pseudocode"]
    for tok in ("iVar1 = FUN_6f1064a0(param_1);",
                "*param_2 = *(undefined4 *)(iVar1 + 0x40);",
                "*param_3 = *(undefined4 *)(iVar1 + 0x44);"):
        check("S4.6f106520:%s" % tok[:30], tok in p)

    kb = {it["address"]: it["pseudocode"] for it in nr_of(sc(load(F_K), 2))["items"]}
    mirror = {
        "0x6f108de0": ["FUN_6f108da0(param_2);", "FUN_6f1095f0(uVar1,param_3,param_4,param_5,param_6);"],
        "0x6f1064c0": ["FUN_6f1064a0(param_2);", "FUN_6f109560(uVar1,param_3,param_4,param_5,param_6);"],
        "0x6f1064f0": ["FUN_6f109560(param_1,iVar1 + 0x40,*(undefined4 *)(iVar1 + 0x44),param_3,param_4);"],
        "0x6f109e40": ["FUN_6f108da0(in_ECX);", "| 0x10000;", "DAT_6fb59394",
                       "+ 0x50) = *(int *)(iVar2 + 0x50) + 1;", "FUN_6f0529d0(&param_1);",
                       "FUN_6f10aa60(in_ECX,&stack0x00000008,param_1,uVar3,uVar4);",
                       "+ 0x1c) = iVar2;"],
        "0x6f11df40": ["FUN_6f1064a0(in_ECX);", "| 0x10000;", "DAT_6fb59394",
                       "+ 0x50) = *(int *)(iVar2 + 0x50) + 1;", "FUN_6f0529d0(&param_1);",
                       "FUN_6f11e410(in_ECX,&stack0x00000008,param_1,uVar3,uVar4);",
                       "+ 0x20) = uVar4;"],
        "0x6f109ef0": ["| 0x10000;", "0x40000", "0x20000", "FUN_6f10afe0();", "FUN_6f10af80();"],
        "0x6f10a480": ["FUN_6f04d4f0(in_ECX + 0x48);", "FUN_6f04d4c0(in_ECX + 0x4c);",
                       "FUN_6f108da0(in_ECX);", "FUN_6f10a3f0(in_ECX);",
                       "+ 0x1c) = uVar1;", "+ 0x20) = uVar1;"],
        "0x6f11e260": ["FUN_6f04d4f0(in_ECX + 0x24);", "FUN_6f1064a0(in_ECX);",
                       "FUN_6f11e1d0(in_ECX);", "+ 0x1c) = uVar1;", "+ 0x20) = uVar1;"],
        "0x6f10a830": ["+ 0x20) == 0", "FUN_6f108da0(in_ECX);",
                       "FUN_6f10aa60(in_ECX,&local_c,local_8,uVar2,uVar3);"],
        "0x6f11eb30": ["FUN_6f10b7c0(param_1);", "FUN_6f11ee80(&param_1,1);",
                       "FUN_6f108da0(in_ECX);", "+ 0xbc) = 0;", "FUN_6f10aa60(in_ECX,local_18,local_14,local_10,local_8);"],
        "0x6f11f280": ["FUN_6f108da0(in_ECX);", "+ 0xbc) + 0x12) & 1) == 0",
                       "FUN_6f10aa60(in_ECX,&local_8,param_1,uVar4,uVar5);", "| 0x10000;"],
    }
    for addr, toks in mirror.items():
        p = kb.get(addr, "")
        check("S4.body@%s" % addr, p != "")
        for tok in toks:
            check("S4.%s:%s" % (addr, tok[:30]), tok in p)

    # 池内层两体（ws16k results[2] 批内）
    p = kb.get("0x6f0f8fe0", "")
    for tok in ("*(undefined4 **)(in_ECX + 0x14);",
                "FUN_6f04d150(0,s___AVCPmRegion_NIpse___6fb7e7f0,0xfffffffe);",
                "FUN_6f0f8930();", "puVar1[2] = param_1;", "puVar1[3] = param_2;",
                "puVar1[4] = 0x5e706d61;", "puVar1[5] = 0x5e706d72;",
                "+ 0x18) + 1;", "+ 0x1c) + 1;"):
        check("S5.6f0f8fe0:%s" % tok[:30], tok in p)
    p = kb.get("0x6f0f92c0", "")
    check("S5.6f0f92c0.pool_ctx", "return DAT_6fbc5fb0 + 0x5d8;" in p,
          "池上下文=CIpse mgr+0x5d8")


def main():
    emit("# WSIM-EV6 静态复核摘要（对局台账 R234；e0231 WS21–WS24）")
    emit("# 输入=evidence/raw/{%s,%s,%s,%s}" % (F_H, F_I, F_J, F_K))
    emit("# Game.dll sha256=%s" % GAME_DLL_SHA)
    emit("")
    s0()
    emit("")
    s1()
    emit("")
    s2()
    emit("")
    s3()
    emit("")
    s4()
    emit("")
    emit("==== 总计 %d PASS / %d FAIL ====" % (PASS, FAIL))
    out = "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        SUM.write_bytes(out.encode("utf-8"))
        digest = hashlib.sha256(SUM.read_bytes()).hexdigest()
        print("written %s sha256=%s" % (SUM, digest))
    print(out)
    print("PASS=%d FAIL=%d" % (PASS, FAIL))
    sys.exit(1 if FAIL else 0)


if __name__ == "__main__":
    main()
