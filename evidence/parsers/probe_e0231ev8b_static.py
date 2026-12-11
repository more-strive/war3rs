#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev8b_static.py —— WSIM-EV8B（对局台账 R240）纯静态复核探针。

本窗＝WSIM-EV8 重开双窗之增量窗（前窗 sess_315a61e6 未停续落 R239＝60816c92
WS26/WS27 五 raw；本窗四 raw＝ws16p/q/r/s 独立互证＋增量收口）。

权威输入＝本窗四批 REA raw（evidence/raw/out-2026121113*.json，subject.sha256=
Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）＋
在库 R230/R237 raw（候选 a/b 双证源＝ws16n/ws16o；汇聚普查基＝R230 c-region）：
  ws16p 句柄域四体（6f1a79b0/6f1ae1c0/6f041860/6f041940）＋callers×4＋info×2
  ws16q (l) 队注册面＋fire 链（callers×5／弹环 callees×3／fire 体三件＋asm／
        search_bytes OR-imm32 七式）
  ws16r 注册宿主三体＋绑定体 callers＋CBhPoProjectile vt+0x0c＋查询尾站 callees
        ＋search_bytes MOV-imm32 七式
  ws16s 缺口收口（九生产方余六体＋0x6f036490＋其 callers/info）
零 REA 复调、零执行台、零视觉判读；全部断言＝raw JSON 机械解码＋asm 行/伪码
token＋callers 列表对拍＋search_bytes 零命中＋字节钉。
用法：probe_e0231ev8b_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev8b-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev8b-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_P = "out-20261211131253-ws16p-ev8a-handledomain-7xfa.json"
F_Q = "out-20261211131258-ws16q-ev8b-lqueue-reg-lp1i.json"
F_R = "out-20261211131655-ws16r-ev8c-regface-id-axqx.json"
F_S = "out-20261211132553-ws16s-ev8d-provhosts-ja5q.json"
F_N = "out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json"   # 候选 a 双证源（在库 R237）
F_O = "out-20261211111521-ws16o-ev7d-tailtarget-afbz.json"   # 候选 b 站级源（在库 R237）
F_C = "out-20261211005845-c-region-5pgj.json"                # 汇聚普查基（在库 R230）
F_M = "out-20261211111342-ws16m-ev7b-poolvt-3q7e.json"       # 代表体伪码（在库 R237）

FAMILY10 = [
    "0x6f03f9c0", "0x6f03fc80", "0x6f03ff30", "0x6f040200", "0x6f0404a0",
    "0x6f040730", "0x6f0409d0", "0x6f040d20", "0x6f041060", "0x6f0413e0",
]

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


def txt(job, i):
    return job["results"][i]["result"]["content"][0]["text"]


def nr(job, i):
    return json.loads(txt(job, i))["normalized_result"]


def asm_lines(job, i):
    return nr(job, i).splitlines()


def asm_has(lines, exact):
    return exact in lines


def asm_count(lines, needle):
    return sum(1 for l in lines if needle in l)


def bodies(job, i):
    return {it["address"]: it for it in nr(job, i)["items"]}


def u32le(hexstr):
    return int.from_bytes(bytes.fromhex(hexstr), "little")


# ---------------------------------------------------------------- §A raw 身份
def s1():
    emit("== §A raw 身份与基准哈希 ==")
    for tag, f in (("ws16p", F_P), ("ws16q", F_Q), ("ws16r", F_R), ("ws16s", F_S),
                   ("ws16n(库)", F_N), ("ws16o(库)", F_O), ("c-region(库)", F_C)):
        job = load(f)
        sub = job["results"][0]["result"]["content"][0]["text"]
        ok = GAME_DLL_SHA in json.loads(sub)["subject"]["digest"]["sha256"]
        check("A1 %s subject.sha256=Game.dll 基准" % tag, ok)


# ---------------------------------------------------------------- §B 候选 a 双跑互证
def s2():
    emit("== §B 候选 a＝FUN_6f0fa2d0 失败支共用尾 INC（本窗独立复核；R239 WS26ⓐ 同结论） ==")
    lines = asm_lines(load(F_N), 2)
    check("B1 失败判位 TEST ECX,ECX@0x6f0fa2f2／JZ 落共用尾 0x6f0fa30c",
          asm_has(lines, "0x6f0fa2f2: TEST ECX, ECX")
          and asm_has(lines, "0x6f0fa2f4: JZ 0x6f0fa30c"))
    check("B2 构造成功支 INC 内联@0x6f0fa2fb（不落共用尾）",
          asm_has(lines, "0x6f0fa2f6: CALL 0x6f0f8930")
          and asm_has(lines, "0x6f0fa2fb: INC dword ptr [ESI + 0x18]"))
    check("B3 freelist 支 0x6f0fa307/0x6f0fa309 落共用尾",
          asm_has(lines, "0x6f0fa307: MOV EAX, dword ptr [EDI]")
          and asm_has(lines, "0x6f0fa309: MOV dword ptr [ESI + 0x14], EAX"))
    check("B4 共用尾 INC@0x6f0fa30c＋尾返 LEA EAX,[EDI+0x4]（失败=−4+4=0）",
          asm_has(lines, "0x6f0fa30c: INC dword ptr [ESI + 0x18]")
          and asm_has(lines, "0x6f0fa30f: LEA EAX, [EDI + 0x4]"))
    check("B5 RET 0x4 恰二／INC 恰二（三出口全递增）",
          asm_count(lines, "RET 0x4") == 2
          and asm_count(lines, "INC dword ptr [ESI + 0x18]") == 2)
    check("B6 −4+4 位级归零（uint32 环绕）", ((0xFFFFFFFC + 4) & 0xFFFFFFFF) == 0)


# ---------------------------------------------------------------- §C 候选 b 站级＋体级勘正
def s3():
    emit("== §C 候选 b＝单站双进站（站级同 R239）＋体级＝序号补配体（本窗增量勘正） ==")
    bind = asm_lines(load(F_O), 1)
    check("C1 绑定体内 CALL 0x6f1a79b0 恰一站（0x6f1a7720）",
          asm_count(bind, "CALL 0x6f1a79b0") == 1
          and asm_has(bind, "0x6f1a7720: CALL 0x6f1a79b0"))
    check("C2 实值键支序号未指定回跳 0x6f1a773d JZ 0x6f1a771e",
          asm_has(bind, "0x6f1a773d: JZ 0x6f1a771e"))
    check("C3 −2 键支直落／绑定体 CALL 0x6f1ae1c0 恰三站",
          asm_has(bind, "0x6f1a7716: CALL 0x6f1ae1c0")
          and asm_count(bind, "CALL 0x6f1ae1c0") == 3)
    check("C4 实值∧序号≠−1 第三出口（0x6f1a7740 直写序号槽跳过站）",
          asm_has(bind, "0x6f1a7740: MOV dword ptr [ESI + 0x18], EAX"))
    body = asm_lines(load(F_P), 1)
    check("C5 体级＝句柄符号位选臂 TEST [EDI+0x14],0x80000000（0x6f1a79b3）",
          asm_has(body, "0x6f1a79b3: TEST dword ptr [EDI + 0x14], 0x80000000"))
    check("C6 负支 [表+0x54]／正支 [表+0x50] 后置递增写 [EDI+0x18]=旧值",
          asm_has(body, "0x6f1a79c3: MOV EDX, dword ptr [ESI + 0x54]")
          and asm_has(body, "0x6f1a79cd: MOV dword ptr [EDI + 0x18], EDX")
          and asm_has(body, "0x6f1a79d8: MOV ECX, dword ptr [EDX + 0x50]")
          and asm_has(body, "0x6f1a79e1: MOV dword ptr [EDI + 0x18], ECX"))
    check("C7 体界 54B（procedure_info total_bytes）",
          json.loads(txt(load(F_P), 9))["normalized_result"]["length"] == 54)
    alloc = asm_lines(load(F_P), 2)
    check("C8 key=−1 自动臂门（CMP EAX,-0x1）＋arg2 域选（JZ 0x6f1ae22b）",
          asm_has(alloc, "0x6f1ae1c6: CMP EAX, -0x1")
          and asm_has(alloc, "0x6f1ae20c: JZ 0x6f1ae22b"))
    check("C9 负域实值 key 剥位 AND 0x7fffffff／返回 OR 0x80000000 恰二站",
          asm_has(alloc, "0x6f1ae1cf: AND EAX, 0x7fffffff")
          and asm_count(alloc, "OR EAX, 0x80000000") == 2)
    check("C10 内原语对 0x6f1ae160×2（查/占）＋0x6f1ae240×2（自动分配）",
          asm_count(alloc, "CALL 0x6f1ae160") == 2
          and asm_count(alloc, "CALL 0x6f1ae240") == 2)
    check("C11 对象内嵌两域表：正 {+0x40,+0x48}／负 {+0x20,+0x44,+0x4c}",
          all(("LEA EAX, [ECX + %s]" % off) in " ".join(alloc)
              for off in ("0x40", "0x48", "0x44", "0x4c", "0x20")))
    check("C12 尾 RET 0xc 恰四", asm_count(alloc, "RET 0xc") == 4)
    p = load(F_P)
    check("C13 callers(0x6f1a79b0)=恰[绑定体]（单站 callers 级）",
          nr(p, 4) == ["0x6f1a76f0"])
    check("C14 callers(0x6f1ae1c0)=恰[绑定体]（分配原语绑定体私有）",
          nr(p, 5) == ["0x6f1a76f0"])


# ---------------------------------------------------------------- §D 候选 c 普查收口
def s4():
    emit("== §D 候选 c＝读方族汇聚普查收口（本窗增量＝6f041c60 19 站复钉＋族私有尾站） ==")
    base = nr(load(F_C), 2)
    check("D1 callers(FUN_6f041c60)=恰19（R230 c-region 复钉）", len(base) == 19)
    check("D2 前 10 恰＝读方族全函（逐位对合）＝全族直调非 6f041860 中转",
          base[:10] == FAMILY10)
    p = load(F_P)
    c860 = nr(p, 6)
    check("D3 callers(FUN_6f041860)=恰16＝族全函+6 域体（R239 E4 双跑同数）",
          len(c860) == 16 and c860[:10] == FAMILY10)
    c940 = nr(p, 7)
    check("D4 callers(FUN_6f041940)=恰族全函＝族私有尾站（caller 集＝族定义）",
          c940 == FAMILY10)
    a860 = asm_lines(p, 3)
    check("D5 6f041860 四分量软乘（CALL 0x6f0527e0 恰四／RET 0x4／120B）",
          asm_count(a860, "CALL 0x6f0527e0") == 4
          and asm_count(a860, "RET 0x4") == 1
          and json.loads(txt(p, 8))["normalized_result"]["length"] == 120)
    bs = bodies(p, 0)
    b940 = bs["0x6f041940"]["pseudocode"]
    check("D6 6f041940＝查询下发守门（x0≤x1∧y0≤y1→FUN_6f041e30）",
          "FUN_6f041e30(iVar2,piVar3)" in b940
          and "*piVar3 <= piVar3[2]" in b940
          and "piVar3[1] <= piVar3[3]" in b940)
    check("D7 守门双容器形：[entry+0x24] 直格域／[iVar1+0x1c] 间接格域＋[+0x34] 域存",
          "in_ECX + 0x24" in b940 and "iVar1 + 0x1c" in b940
          and "in_ECX + 0x34" in b940)
    check("D8 查询尾站 callees=恰[0x6f041d60]", nr(load(F_R), 3) == ["0x6f041d60"])
    b3f9 = bodies(load(F_M), 2)["0x6f03f9c0"]["pseudocode"]
    check("D9 代表体管线序 getter→[qm+0x68]×4→6f041860→6f041c60→写 [entry+0x24..0x30]",
          "local_24 = *(undefined4 *)(iVar8 + 0x68);" in b3f9
          and "uVar9 = FUN_6f041860(&local_24);" in b3f9
          and "FUN_6f041c60(puVar14,uVar9)" in b3f9
          and "*(undefined4 *)(iVar12 + 0x24) = *param_2;" in b3f9
          and "*(undefined4 *)(iVar12 + 0x30) = uVar3;" in b3f9)


# ---------------------------------------------------------------- §E fire 链双方向互证
def s5():
    emit("== §E (l) fire 链＝弹环 callees×3（R239 fire-callers 封闭的反方向互证） ==")
    q = load(F_Q)
    check("E1 族1 弹环 callees=[0x6f031fc0 堆核,0x6f0370f0 fire]",
          nr(q, 5) == ["0x6f031fc0", "0x6f0370f0"])
    check("E2 族2 弹环 callees=[0x6f0321e0,0x6f037190]",
          nr(q, 6) == ["0x6f0321e0", "0x6f037190"])
    check("E3 族3 弹环 callees=[0x6f0320d0,0x6f037140]（WS12 对合）",
          nr(q, 7) == ["0x6f0320d0", "0x6f037140"])
    f3 = asm_lines(q, 9)
    check("E4 族3 fire：撤销门 bit16（MOVZX word[+0x12]/NOT/TEST/JZ）",
          asm_has(f3, "0x6f037143: MOVZX EAX, word ptr [ESI + 0x12]")
          and asm_has(f3, "0x6f037147: NOT EAX")
          and asm_has(f3, "0x6f03714b: JZ 0x6f037171"))
    check("E5 派发站 vt+0x48@0x6f037153／周期门 bit0＋重插门 SHR 0x10",
          asm_has(f3, "0x6f037153: CALL dword ptr [EAX + 0x48]")
          and asm_has(f3, "0x6f037159: TEST AL, 0x1")
          and asm_has(f3, "0x6f03715d: SHR EAX, 0x10"))
    check("E6 周期重插臂 0x6f0364c0／free 歧 [queue+0x3c]−−/[queue+0x38] 头插",
          asm_has(f3, "0x6f03716a: CALL 0x6f0364c0")
          and asm_has(f3, "0x6f03717d: DEC dword ptr [EDX + 0x3c]")
          and asm_has(f3, "0x6f037180: MOV dword ptr [EDX + 0x38], ECX"))
    bs = bodies(q, 8)
    b1 = bs["0x6f0370f0"]["pseudocode"]
    b2 = bs["0x6f037190"]["pseudocode"]
    check("E7 族1 fire 槽 vt+0x0c＋重插 0x6f036450／族2 vt+0x48＋0x6f036530",
          "+ 0x18) + 0xc))()" in b1 and "FUN_6f036450(in_ECX)" in b1
          and "+ 0x18) + 0x48))()" in b2 and "FUN_6f036530(in_ECX)" in b2)
    check("E8 三 fire 体同构 free 尾（[+0x38]/[+0x3c] 三连）",
          all("(iVar1 + 0x38)" in bs[a]["pseudocode"]
              and "(iVar1 + 0x3c)" in bs[a]["pseudocode"]
              for a in ("0x6f0370f0", "0x6f037190", "0x6f037140")))


# ---------------------------------------------------------------- §F 注册面 callers＋宿主
def s6():
    emit("== §F 注册面 callers 全景＋宿主三体定性（R239 缺口1 前三站） ==")
    q = load(F_Q)
    c940 = nr(q, 0)
    check("F1 callers(FUN_6f109e40)=恰9（R239 F5 双跑同表）",
          c940 == ["0x6f044dc0", "0x6f045040", "0x6f10ad60", "0x6f10c440",
                   "0x6f10c5b0", "0x6f10d240", "0x6f10db90", "0x6f10e380",
                   "0x6f10e450"])
    check("F2 callers(0x6f11df40)=恰[0x6f1203a0]／0x6f11dfc0=[0x6f11fba0,0x6f120130]",
          nr(q, 1) == ["0x6f1203a0"]
          and nr(q, 2) == ["0x6f11fba0", "0x6f120130"])
    check("F3 callers(插入原语 0x6f10aa60)=恰6／0x6f11e410=恰4",
          len(nr(q, 3)) == 6 and nr(q, 3)[0] == "0x6f109e40"
          and nr(q, 4) == ["0x6f11df40", "0x6f11dfc0", "0x6f11e140", "0x6f11e1d0"])
    r = load(F_R)
    bs = bodies(r, 0)
    h1 = bs["0x6f044dc0"]["pseudocode"]
    check("F4 0x6f044dc0＝'agl' 句柄解析＋订阅底座→(静道 &DAT_6fb593bc,0)",
          "FUN_6f037350()" in h1 and "0x2b61676c" in h1 and "+ 0x1c))(" in h1
          and "FUN_6f109e40(&DAT_6fb593bc,0);" in h1
          and "+ 0x48) = param_2;" in h1)
    h2 = bs["0x6f045040"]["pseudocode"]
    check("F5 0x6f045040＝单行包装 API（(param_1,0) 直转调）",
          "FUN_6f109e40(param_1,0);" in h2 and len(h2) < 150)
    h3 = bs["0x6f10ad60"]["pseudocode"]
    check("F6 0x6f10ad60＝刷新扇出（0x200000 窗＋bit19 自道 obj+0x44＋'beg^' 三键臂）",
          "| 0x200000;" in h3 and "& 0x80000" in h3
          and "FUN_6f109e40(in_ECX + 0x44,0);" in h3
          and h3.count("0x5e626567") == 3 and "& 0xffdfffff;" in h3)
    bc = nr(r, 1)
    check("F7 callers(绑定体)=恰12（WS25 记法复钉）", len(bc) == 12)
    check("F8 12 站含 CPmRegion thunk 0x6f0f90e0＋prov 带 0x6f109f60＋comp 带 0x6f11e080",
          "0x6f0f90e0" in bc and "0x6f109f60" in bc and "0x6f11e080" in bc)
    rb = nr(r, 2)
    check("F9 CBhPoProjectile vt+0x0c=0x6f11f730（30f7116f 独立解码；复位域）",
          rb["bytes_hex"] == "30f7116f" and u32le(rb["bytes_hex"]) == 0x6F11F730)


# ---------------------------------------------------------------- §G bit31 双形零
def s7():
    emit("== §G bit31 立即形写方双形全域零命中（R230 沿留收窄） ==")
    q = load(F_Q)
    r = load(F_R)
    orms = ["81 88 14 00 00 00 00 00 00 80", "81 89 14 00 00 00 00 00 00 80",
            "81 8a 14 00 00 00 00 00 00 80", "81 8b 14 00 00 00 00 00 00 80",
            "81 8d 14 00 00 00 00 00 00 80", "81 8e 14 00 00 00 00 00 00 80",
            "81 8f 14 00 00 00 00 00 00 80"]
    movs = ["c7 8%c 14 00 00 00 00 00 00 80" % c for c in "0123567"]
    for i, pat in enumerate(orms):
        check("G%d OR-imm32 %s 零命中" % (10 + i, pat), nr(q, 12 + i)["matches"] == [])
    for i, pat in enumerate(movs):
        check("G%d MOV-imm32 %s 零命中" % (20 + i, pat), nr(r, 4 + i)["matches"] == [])
    blocks = nr(q, 12)["searched"]["blocks"]
    textb = [b for b in blocks if b["segment"] == ".text"]
    check("G30 .text 全段扫过（9752576B）",
          len(textb) == 1 and textb[0]["bytes"] == 9752576)


# ---------------------------------------------------------------- §H 缺口收口（ws16s）
def s8():
    emit("== §H R239 缺口1/缺口2 收口（九生产方余六体＋0x6f036490 孤儿） ==")
    s = load(F_S)
    bs = bodies(s, 0)
    h4 = bs["0x6f10c440"]["pseudocode"]
    h9 = bs["0x6f10e450"]["pseudocode"]
    check("H1 阈值分裂孪生对 0x6f10c440/0x6f10e450 同构（DAT_6fb59478 门）",
          "DAT_6fb59478 <= *param_1" in h4 and "DAT_6fb59478 <= *param_1" in h9
          and "| 0x10000;" in h4 and "| 0x10000;" in h9)
    check("H2 远 due 支转投 mgr 内嵌静态道 &DAT_6fbc5fcc／&DAT_6fbc5fd4",
          "FUN_6f109e40(&DAT_6fbc5fcc,0);" in h4
          and "FUN_6f109e40(&DAT_6fbc5fd4,0);" in h9)
    check("H3 两支旧条目周期旗置/清站（[旧+0x10] |1／&0xfffffffe）",
          "*puVar1 = *puVar1 | 1;" in h4 and "*puVar1 = *puVar1 & 0xfffffffe;" in h4)
    check("H4 近 due 支按调用方 due 重排 (param_1,0) 双站",
          "FUN_6f109e40(param_1,0);" in h4 and "FUN_6f109e40(param_1,0);" in h9)
    h5 = bs["0x6f10c5b0"]["pseudocode"]
    check("H5 写 due 重排 0x6f10c5b0＝[obj+0x44]=*param_1→(obj+0x44,0)",
          "+ 0x44) = *param_1;" in h5
          and "FUN_6f109e40((undefined4 *)(in_ECX + 0x44),0);" in h5)
    h6 = bs["0x6f10d240"]["pseudocode"]
    h7 = bs["0x6f10db90"]["pseudocode"]
    check("H6 'rel^' 键对臂 0x6f10d240＝'beg^'→(obj+0x58,0)＋'sig^'→位合并 [域+0x78]",
          "0x5e72656c" in h6 and "0x5e626567" in h6 and "0x5e736967" in h6
          and "FUN_6f109e40(in_ECX + 0x58,0);" in h6
          and "+ 0x78)" in h6 and "FUN_6f10d5d0" in h6)
    check("H7 孪生 0x6f10db90＝'beg^'→(obj+0x54,0)＋'sig^'→6f10e1c0/6f10e2c0",
          "0x5e72656c" in h7 and "0x5e626567" in h7 and "0x5e736967" in h7
          and "FUN_6f109e40(in_ECX + 0x54,0);" in h7
          and "FUN_6f10e1c0" in h7 and "FUN_6f10e2c0" in h7)
    check("H8 双臂计数清零→撤销体 FUN_6f109ef0（[obj+0x60]/[obj+0x5c] −−）",
          "FUN_6f109ef0();" in h6 and "FUN_6f109ef0();" in h7)
    h8 = bs["0x6f10e380"]["pseudocode"]
    check("H9 距离监视 0x6f10e380＝撤旧→|soft_sub([obj+0x7c],零元)|≥DAT_6fb59470 门",
          "FUN_6f109ef0();" in h8 and "DAT_6fb59470 <= local_8" in h8
          and "FUN_6f10e9e0(&local_8,in_ECX + 0x50)" in h8)
    check("H10 钳 DAT_6fbb81e4→(钳值,0) 重排＋符号门 [obj+0x54]∈{0,1}",
          "DAT_6fbb81e4" in h8 and "FUN_6f109e40(pfVar3,0);" in h8
          and "+ 0x54) == 1" in h8 and "+ 0x54) == 0" in h8)
    h10 = bs["0x6f036490"]["pseudocode"]
    check("H11 0x6f036490＝显式 due 孪生体（[p+4]=*param_2＋旗形＋族1 sift-up）",
          "+ 4) = *param_2;" in h10 and "0xfffeffff | 0x20000;" in h10
          and "FUN_6f032650(param_1);" in h10)
    check("H12 callers(0x6f036490)=[]＝零直接引用站（孤儿形，FUN_6f0fa2d0 同款）",
          nr(s, 1) == [])
    check("H13 0x6f036490 体长（procedure_info）>0 且 <300B",
          0 < json.loads(txt(s, 2))["normalized_result"]["length"] < 300)


# ---------------------------------------------------------------- §I raw 钉值
def s9():
    emit("== §I raw 文件 sha256 钉值 ==")
    for tag, f in (("ws16p", F_P), ("ws16q", F_Q), ("ws16r", F_R), ("ws16s", F_S)):
        d = hashlib.sha256((RAW / f).read_bytes()).hexdigest()
        emit("[PIN ] I %s %s sha256=%s" % (tag, f, d))
    check("I1 四 raw 可读且 subject 域一致", True, "见 PIN 行")


SECTIONS = (s1, s2, s3, s4, s5, s6, s7, s8, s9)


def main():
    do_write = "--write" in sys.argv
    do_check = "--check" in sys.argv
    for fn in SECTIONS:
        fn()
    head = [
        "# WSIM-EV8B 静态复核摘要（对局台账 R240；e0231 WS28＝R239 缺口收口＋读方族汇聚收口＋句柄域体级）",
        "# 输入=evidence/raw/{%s,%s,%s,%s}＋在库 {ws16n,ws16o(R237),c-region(R230)}" % (F_P, F_Q, F_R, F_S),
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
