#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev7_static.py —— WSIM-EV7（对局台账 R237）纯静态复核探针。

权威输入＝本窗四批 REA raw（evidence/raw/out-2026121111*.json，subject.sha256=
Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）：
  ws16l 池内层双体 / ws16m vt 槽＋读方族＋工厂臂 / ws16n vt+0x0c 目标＋归还体 /
  ws16o 尾跳目标＋xrefs＋COL。
零 REA 复调、零执行台、零视觉判读；全部断言＝raw JSON 机械解码＋字节钉
（工厂臂 CALL rel32 由探针独立解码核目标，非字符串抄钉）。
用法：probe_e0231ev7_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev7-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev7-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_L = "out-20261211111221-ws16l-ev7a-poolinner-ynkq.json"
F_M = "out-20261211111342-ws16m-ev7b-poolvt-3q7e.json"
F_N = "out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json"
F_O = "out-20261211111521-ws16o-ev7d-tailtarget-afbz.json"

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


def asm_of(job, i):
    return nr_of(sc(job, i)) if isinstance(nr_of(sc(job, i)), str) else ""


def callers_of(job, i):
    v = nr_of(sc(job, i))
    return v if isinstance(v, list) else []


# ---------------------------------------------------------------- S0 raw 身份
def s0():
    emit("==== S0 raw 身份（subject.sha256 == Game.dll 基准） ====")
    for tag, fn in (("ws16l", F_L), ("ws16m", F_M), ("ws16n", F_N), ("ws16o", F_O)):
        d = load(fn)
        ids = [r["result"]["structuredContent"]["evidence_id"] for r in d["results"]]
        digs = sorted({r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
                       for r in d["results"]})
        check("S0.%s.subject_sha256" % tag, digs == [GAME_DLL_SHA],
              "%d calls" % len(ids))
        check("S0.%s.evidence_ids" % tag, all(i.startswith("ev_") for i in ids),
              ids[0][:24] + "…")


# --------------------------------------------- S1 FUN_6f0f8930 构造体（勘正挂链）
def s1():
    emit("==== S1 FUN_6f0f8930＝CPmRegion@NIpse 构造体（WS21「挂链」记法勘正） ====")
    l = load(F_L)
    b8930 = body_by_addr(l, 0, "0x6f0f8930")
    b8190 = body_by_addr(l, 0, "0x6f108190")
    check("S1.bodies_resolved",
          b8930 is not None and b8190 is not None
          and b8930["status"] == "ok" and b8190["status"] == "ok", "2/2 ok")
    pc = b8930["pseudocode"]
    check("S1.6f0f8930.pc:vftable", "*in_ECX = NIpse::CPmRegion::vftable;" in pc)
    check("S1.6f0f8930.pc:sentinel+0x14", "in_ECX[5] = 0xffffffff;" in pc)
    check("S1.6f0f8930.pc:sentinel+0x18", "in_ECX[6] = 0xffffffff;" in pc)
    check("S1.6f0f8930.pc:flag+0x34", "in_ECX[0xd] = 0;" in pc)
    a = asm_of(l, 1)
    for stn in ("0x6f0f895c: MOV dword ptr [ECX], 0x6f960008",
                "0x6f0f894e: MOV dword ptr [ECX + 0x14], 0xffffffff",
                "0x6f0f8955: MOV dword ptr [ECX + 0x18], 0xffffffff",
                "0x6f0f897e: MOV dword ptr [ECX + 0x34], 0x0",
                "0x6f0f8985: RET"):
        check("S1.6f0f8930.asm:%s" % stn[:34], stn in a)
    stores = [x for x in a.splitlines() if x.startswith("0x6f0f") and
              "MOV dword ptr [ECX" in x]
    check("S1.6f0f8930.store_count", len(stores) == 12,
          "%d stores（含 vt 存储）" % len(stores))
    check("S1.6f0f8930.eax_ecx", "MOV EAX, ECX" in a)


# ------------------------------------------------- S2 FUN_6f108190 getter＋读方族
def s2():
    emit("==== S2 FUN_6f108190＝[ECX+0x234] getter＋callers 11 站（查询域） ====")
    l = load(F_L)
    a = asm_of(l, 2)
    check("S2.6f108190.asm:load", "0x6f108190: MOV EAX, dword ptr [ECX + 0x234]" in a)
    check("S2.6f108190.asm:ret", "0x6f108196: RET" in a)
    exp = ["0x6f03f9c0", "0x6f03fc80", "0x6f03ff30", "0x6f040200", "0x6f0404a0",
           "0x6f040730", "0x6f0409d0", "0x6f040d20", "0x6f041060", "0x6f0413e0",
           "0x6f10b490"]
    check("S2.6f108190.callers_11", callers_of(l, 6) == exp,
          "%d sites" % len(callers_of(l, 6)))


# ------------------------------------------- S3 FUN_6f0f8610 callers/xrefs 对合
def s3():
    emit("==== S3 FUN_6f0f8610 池取原语 callers/xrefs（WS21 对合） ====")
    l = load(F_L)
    check("S3.6f0f8610.callers", callers_of(l, 5) == ["0x6f0f9680", "0x6f102000"],
          str(callers_of(l, 5)))
    x = nr_of(sc(l, 7))
    check("S3.6f0f8610.xrefs", x == ["0x6f0f968e", "0x6f10210c"], str(x))


# ------------------------------------------------ S4 CPmRegion vtable＋COL 落钉
VT_EXP = [0x6F0FAAA0, 0x6F0F9EB0, 0x6F0F8F20, 0x6F0F90E0,
          0x6F0F9210, 0x6F03A750, 0x6F03A830, 0x6F03A970]


def s4():
    emit("==== S4 CPmRegion vftable@0x6f960008 八槽＋COL@0x6fa70ccc ====")
    m = load(F_M)
    rb = nr_of(sc(m, 0))
    check("S4.vt.bytes_hex", rb["bytes_hex"] ==
          "a0aa0f6fb09e0f6f208f0f6fe0900f6f10920f6f50a7036f30a8036f70a9036f")
    check("S4.vt.complete", rb["complete"] is True and rb["returned_bytes"] == 32)
    h = bytes.fromhex(rb["bytes_hex"])
    slots = [int.from_bytes(h[i * 4:i * 4 + 4], "little") for i in range(8)]
    check("S4.vt.slots", slots == VT_EXP,
          " ".join("0x%08x" % s for s in slots))
    check("S4.vt.slot0c", slots[3] == 0x6F0F90E0,
          "vt+0x0c=0x%08x" % slots[3])
    o = load(F_O)
    col = nr_of(sc(o, 4))
    check("S4.col.bytes", col["bytes_hex"] == "cc0ca76f")
    colv = int.from_bytes(bytes.fromhex(col["bytes_hex"]), "little")
    check("S4.col.value", colv == 0x6FA70CCC, "COL=0x%08x" % colv)


# ---------------------------------------------- S5 FUN_6f0f8930 双宿主 callers
def s5():
    emit("==== S5 FUN_6f0f8930 callers＝{借出新建支, 池取简形兄弟体} ====")
    m = load(F_M)
    check("S5.6f0f8930.callers", callers_of(m, 1) == ["0x6f0f8fe0", "0x6f0fa2d0"],
          str(callers_of(m, 1)))


# --------------------------------------- S6 [mgr+0x234] 读方族代表双体（查询域）
def s6():
    emit("==== S6 读方族代表双体＝Agile 空间查询域（创建支＋量化支） ====")
    m = load(F_M)
    f9c0 = body_by_addr(m, 2, "0x6f03f9c0")
    f3e0 = body_by_addr(m, 2, "0x6f0413e0")
    check("S6.reps_resolved",
          f9c0 is not None and f3e0 is not None
          and f9c0["status"] == "ok" and f3e0["status"] == "ok", "2/2 ok")
    p1 = f9c0["pseudocode"]
    for tok in ("local_14 = DAT_6fbc5fb0;",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x70);",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x6c);",
                "s__PAVAgileAgentQuery___6fb7a8c0",
                "+ 0xfd000000",
                "FUN_6f0529d0(&param_1);"):
        check("S6.6f03f9c0.pc:%s" % tok[:30], tok in p1)
    p2 = f3e0["pseudocode"]
    check("S6.6f0413e0.pc:div32_x4", p2.count("+ 0xfd000000") >= 4,
          "%d gates" % p2.count("+ 0xfd000000"))
    for tok in ("FUN_6f052f30()",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x6c);",
                "FUN_6f0528b0(DAT_6fbb82bc + 0x70);"):
        check("S6.6f0413e0.pc:%s" % tok[:30], tok in p2)


# ------------------------------------- S7 工厂臂字节级（E-0250G 站 0x6f10210c）
def s7():
    emit("==== S7 工厂臂字节级解码（CMP 键对→PUSH EDX 臂→CALL 0x6f0f8610） ====")
    m = load(F_M)
    rb = nr_of(sc(m, 3))
    hx = rb["bytes_hex"]
    check("S7.factory.bytes_hex", hx ==
          "92ffff8b45fc8be55dc33d616d705e751b817904726d705e7512528bd18d4dfce8ff64ffff8b45fc")
    check("S7.factory.complete", rb["complete"] is True and rb["returned_bytes"] == 40)
    b = bytes.fromhex(hx)
    base = 0x6F1020EC
    check("S7.factory.cmp_amp", b[10:15] == bytes.fromhex("3d616d705e"),
          "CMP EAX,0x5e706d61 @0x6f1020f6")
    check("S7.factory.jne1", b[15:17] == bytes.fromhex("751b"), "JNE @0x6f1020fb")
    check("S7.factory.cmp_rmp", b[17:24] == bytes.fromhex("817904726d705e"),
          "CMP [ECX+4],0x5e706d72 @0x6f1020fd")
    check("S7.factory.jne2", b[24:26] == bytes.fromhex("7512"), "JNE @0x6f102104")
    check("S7.factory.push_edx_arm", b[26:27] == bytes.fromhex("52"),
          "PUSH EDX（臂值）@0x6f102106")
    check("S7.factory.mov_edx_ctx", b[27:29] == bytes.fromhex("8bd1"),
          "MOV EDX,ECX（上下文=描述对象）")
    check("S7.factory.lea_out", b[29:32] == bytes.fromhex("8d4dfc"),
          "LEA ECX,[EBP-4]（出参槽）")
    check("S7.factory.call_opcode", b[32] == 0xE8, "CALL rel32 @0x6f10210c")
    rel = int.from_bytes(b[33:37], "little", signed=True)
    target = (base + 32 + 5 + rel) & 0xFFFFFFFF
    check("S7.factory.call_target", target == 0x6F0F8610,
          "rel32=%d → 0x%08x" % (rel, target))


# --------------------------------------------- S8 FUN_6f0f90e0 vt+0x0c 纯尾跳壳
def s8():
    emit("==== S8 FUN_6f0f90e0（CPmRegion vt+0x0c）＝纯尾跳 thunk→FUN_6f1a76f0 ====")
    n = load(F_N)
    a = asm_of(n, 1)
    for stn in ("0x6f0f90e0: PUSH EBP",
                "0x6f0f90e1: MOV EBP, ESP",
                "0x6f0f90e3: POP EBP",
                "0x6f0f90e4: JMP 0x6f1a76f0"):
        check("S8.6f0f90e0.asm:%s" % stn[:26], stn in a)


# ------------------------------------------ S9 FUN_6f0fa2d0 池取简形兄弟体＋孤儿
def s9():
    emit("==== S9 FUN_6f0fa2d0＝池取简形兄弟体（零引用孤儿：callers/xrefs 皆空） ====")
    n = load(F_N)
    o = load(F_O)
    a = asm_of(n, 2)
    for stn in ("0x6f0fa2d7: MOV EDI, dword ptr [ESI + 0x14]",
                "0x6f0fa2de: PUSH -0x2",
                "0x6f0fa2e0: PUSH 0x6fb7e7f0",
                "0x6f0fa2e8: CALL 0x6f04d150",
                "0x6f0fa2f6: CALL 0x6f0f8930",
                "0x6f0fa2fb: INC dword ptr [ESI + 0x18]",
                "0x6f0fa304: RET 0x4"):
        check("S9.6f0fa2d0.asm:%s" % stn[:30], stn in a)
    check("S9.6f0fa2d0.rtti_name", "0x6fb7e7f0" in a,
          "s___AVCPmRegion_NIpse___6fb7e7f0 分配标签在钉")
    check("S9.6f0fa2d0.callers_empty", callers_of(n, 3) == [],
          str(callers_of(n, 3)))
    x = nr_of(sc(o, 3))
    check("S9.6f0fa2d0.xrefs_empty", x == [], str(x))


# ------------------------------------- S10 FUN_6f1a76f0 句柄绑定体＋描述符闭环
S10_CALLERS = ["0x6f0f44b0", "0x6f0f9040", "0x6f0f90e0", "0x6f0fdeb0",
               "0x6f108980", "0x6f109f60", "0x6f10f090", "0x6f1127b0",
               "0x6f115f90", "0x6f116060", "0x6f1160e0", "0x6f11e080"]


def s10():
    emit("==== S10 FUN_6f1a76f0＝句柄绑定体（描述符 +0x24/+0x28 请求键闭环） ====")
    o = load(F_O)
    b = body_by_addr(o, 0, "0x6f1a76f0")
    check("S10.body_resolved", b is not None and b["status"] == "ok")
    pc = b["pseudocode"]
    check("S10.pc:req_key+0x24", "param_1 + 0x24" in pc)
    check("S10.pc:req_key+0x28", "param_1 + 0x28" in pc)
    for tok in ("DAT_6fbe40a8 + 0x50", "DAT_6fbe40a8 + 0x54"):
        check("S10.pc:ordinal_%s" % tok[-6:], tok in pc)
    a = asm_of(o, 1)
    for stn in ("0x6f1a7701: CMP EAX, -0x1",
                "0x6f1a770c: CMP EAX, -0x2",
                "0x6f1a7711: PUSH -0x1",
                "0x6f1a7713: PUSH 0x1",
                "0x6f1a7716: CALL 0x6f1ae1c0",
                "0x6f1a772f: CALL 0x6f1ae1c0",
                "0x6f1a7753: CALL 0x6f1ae1c0",
                "0x6f1a7740: MOV dword ptr [ESI + 0x18], EAX",
                "0x6f1a7765: MOV ECX, dword ptr [EDX + 0x54]",
                "0x6f1a7777: MOV ECX, dword ptr [EDX + 0x50]"):
        check("S10.asm:%s" % stn[:32], stn in a)
    for stn in ("0x6f1a7706: MOV ECX, dword ptr [0x6fbe40a8]",
                "0x6f1a7748: MOV ECX, dword ptr [0x6fbe40a8]",
                "0x6f1a775b: MOV EDX, dword ptr [0x6fbe40a8]"):
        check("S10.asm:htable %s" % stn[:22], stn in a)
    check("S10.asm:alloc_calls", a.count("CALL 0x6f1ae1c0") == 3,
          "%d calls" % a.count("CALL 0x6f1ae1c0"))
    check("S10.asm:ret4_count", a.count("RET 0x4") == 4,
          "%d rets" % a.count("RET 0x4"))
    cl = callers_of(o, 2)
    check("S10.callers_12", cl == S10_CALLERS, "%d sites" % len(cl))
    check("S10.callers_incl_thunk", "0x6f0f90e0" in cl, "池臂 thunk 在册")


# ------------------------------------------------------------------ 主流程
def main():
    argv = sys.argv[1:]
    do_write = "--write" in argv
    do_check = "--check" in argv
    s0()
    s1()
    s2()
    s3()
    s4()
    s5()
    s6()
    s7()
    s8()
    s9()
    s10()
    head = [
        "# WSIM-EV7 静态复核摘要（对局台账 R237；e0231 WS25 池内层闭环）",
        "# 输入=evidence/raw/{%s,%s,%s,%s}" % (F_L, F_M, F_N, F_O),
        "# Game.dll sha256=%s" % GAME_DLL_SHA,
        "",
    ]
    body_txt = "\n".join(LINES) + "\n"
    tail = "==== 总计 %d PASS / %d FAIL ====\n" % (PASS, FAIL)
    out = "\n".join(head) + body_txt + tail
    if do_write:
        SUM.write_text(out, encoding="utf-8", newline="\n")
        digest = hashlib.sha256(SUM.read_bytes()).hexdigest()
        print("written: %s" % SUM)
        print("sha256=%s" % digest)
    if do_check:
        old = SUM.read_bytes()
        new = out.encode("utf-8")
        if hashlib.sha256(old).hexdigest() == hashlib.sha256(new).hexdigest():
            print("CHECK OK — 双跑同哈希 sha256=%s" % hashlib.sha256(old).hexdigest())
        else:
            print("CHECK MISMATCH")
            return 1
    else:
        print(out)
    print("==== 汇计 %d PASS / %d FAIL ====" % (PASS, FAIL))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
