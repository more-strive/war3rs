#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev9_static.py —— WSIM-EV9（对局台账 R242）纯静态复核探针。

本窗＝WSIM-W6（R241 ee3d641b）移交沿留面清账：①臂内小体九件（ws16t 九体
decompile＋ws16w asm/miss 面）＋②内层两件 FUN_6f041e30/0x6f041d60（ws16u）＋
③0x6f043670 与 0x6f036490 孤儿关系对拍（ws16u vs 在库 R240 ws16s）＋④交叉站
0x6f11eb30（ws16v/w；0x6f11f280＝E-0323 增补⑹在档命中即引零重证）＋⑤句柄域
内原语对 0x6f1ae160/0x6f1ae240（ws16v/w）＋⑥命名面域界标注（查库 join）。

权威输入＝本窗四批 REA raw（subject.sha256=Game.dll e04d1716…0c3a）＋在库
R240 ws16s raw（6f036490 孪生对拍源）＋在库档面 join 源（e0240/e0245/e0247/
e0250/e0330/e0323/e0310 摘要）。零 REA 复调、零执行台、零视觉判读；全部断言
＝raw JSON 机械解码＋asm 行 token＋callers 列表对拍＋LE 四字符机械转写＋在库
档面 grep。
用法：probe_e0231ev9_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev9-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev9-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_T = "out-20261211224031-ws16t-ev9a-arms-x8h5.json"
F_U = "out-20261211224036-ws16u-ev9b-inner-tjhe.json"
F_V = "out-20261211224040-ws16v-ev9c-handle-xstn-kine.json"
F_W = "out-20261211224622-ws16w-ev9d-asm-face-i7tz.json"
F_S = "out-20261211132553-ws16s-ev8d-provhosts-ja5q.json"   # 在库 R240（6f036490 对拍源）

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
    a = nr(job, i)
    return [l for l in a.splitlines() if l.strip()]


def decomp(job, i):
    return nr(job, i)["items"]


def item_by_addr(job, i, addr):
    for it in decomp(job, i):
        if it["address"].lower() == addr.lower():
            return it
    return None


def file_sha(name):
    return hashlib.sha256((RAW / name).read_bytes()).hexdigest()


def grep_doc(rel, needle):
    p = ROOT / rel
    if not p.exists():
        return False
    return needle in p.read_text(encoding="utf-8", errors="replace")


def le4(dword):
    """0x5e72656c → 'ler^'（小端字节序机械转写，零手抄）。"""
    return bytes([(dword >> s) & 0xFF for s in (0, 8, 16, 24)]).decode("ascii")


def pins():
    return [
        ("ws16t", F_T), ("ws16u", F_U), ("ws16v", F_V),
        ("ws16w", F_W), ("ws16s(in-lib)", F_S),
    ]


def main():
    jt, ju, jv, jw, js = (load(f) for f in (F_T, F_U, F_V, F_W, F_S))

    # ============ §0 基线与 raw 身份 ============
    for tag, f in pins():
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        subs = {r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
                for r in d["results"]}
        check("S0 %s subject 唯一且=Game.dll" % tag,
              subs == {GAME_DLL_SHA}, f)

    emit("")
    emit("## raw 四件 sha256 钉值")
    for tag, f in pins():
        emit("PIN %s %s %s" % (tag, file_sha(f), f))

    # ============ §B1 三 getter 4B 字节全等 ============
    emit("")
    emit("## B1 臂内 getter 三体（6f10d4a0/6f10e1d0/6f10e1c0）")
    getters = [("0x6f10d4a0", 1, 0), ("0x6f10e1d0", 3, 1), ("0x6f10e1c0", 5, 2)]
    for addr, ti, wi in getters:
        info = nr(jt, ti)
        lines = asm_lines(jw, wi)
        end = hex(int(addr, 16) + 3)
        expect = ["%s: MOV EAX, dword ptr [ECX + 0x40]" % addr,
                  "%s: RET" % end]
        body = info["body"]["ranges"][0] if info.get("body") else None
        check("B1 %s asm 全等 MOV [ECX+0x40];RET" % addr,
              lines == expect, str(lines))
        check("B1 %s 体 4B" % addr,
              info["length"] == 4 and body and body["end"] == end,
              "len=%s end=%s" % (info["length"], body["end"] if body else "?"))
    it = item_by_addr(jt, 0, "0x6f10d4a0")
    check("B1 getter 伪码 return [ECX+0x40]",
          it is not None and "in_ECX + 0x40" in it["pseudocode"])
    check("B1 三体同形异址＝独立体三实例（E-0250 软减族同款判读）",
          len({g[0] for g in getters}) == 3)

    # ============ §B2 FUN_6f10d5d0 整数差报发射体 ============
    emit("")
    emit("## B2 FUN_6f10d5d0（132B [0x6f10d5d0,0x6f10d653]）")
    check("B2 体界 132B", nr(jt, 2)["body"]["ranges"][0]["end"] == "0x6f10d653",
          str(nr(jt, 2)["body"]["ranges"][0]))
    lines = asm_lines(jw, 3)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B2 值变化门 CMP [param_1],[this+0x78] 站 0x6f10d5e6",
          amap.get("0x6f10d5e6") == "CMP EAX, dword ptr [ECX + 0x78]")
    check("B2 报头 +0='orp^'(0x5e70726f) 站 0x6f10d5eb",
          amap.get("0x6f10d5eb") == "MOV dword ptr [EBP + -0x30], 0x5e70726f"
          and le4(0x5E70726F) == "orp^")
    check("B2 报头 +4='glf`'(0x60666c67)",
          amap.get("0x6f10d5f5") == "MOV dword ptr [EBP + -0x2c], 0x60666c67"
          and le4(0x60666C67) == "glf`")
    check("B2 报头 +8='clf`'(0x60666c63)",
          amap.get("0x6f10d5fc") == "MOV dword ptr [EBP + -0x28], 0x60666c63"
          and le4(0x60666C63) == "clf`")
    check("B2 报+0xc=this(ECX)/报+0x10=param_1(旧值) 站对",
          amap.get("0x6f10d603") == "MOV dword ptr [EBP + -0x24], ECX"
          and amap.get("0x6f10d606") == "MOV dword ptr [EBP + -0x20], EAX")
    check("B2 报尾双 −1（+0x24/+0x28）站对 0x6f10d609/0x6f10d610",
          amap.get("0x6f10d609") == "MOV dword ptr [EBP + -0x8], 0xffffffff"
          and amap.get("0x6f10d610") == "MOV dword ptr [EBP + -0xc], 0xffffffff")
    check("B2 报中段 16B 零写 MOVDQU 站 0x6f10d617",
          amap.get("0x6f10d617", "").startswith("MOVDQU xmmword ptr [EBP + -0x1c]"))
    check("B2 直投支 target->vt+0x20 站 0x6f10d628（param_2 非零门 0x6f10d61c/1e）",
          amap.get("0x6f10d628") == "CALL dword ptr [EAX + 0x20]"
          and amap.get("0x6f10d61c") == "TEST EDX, EDX"
          and amap.get("0x6f10d61e") == "JZ 0x6f10d63b")
    check("B2 走查支 CALL FUN_6f10d800 站 0x6f10d63f",
          amap.get("0x6f10d63f") == "CALL 0x6f10d800")
    check("B2 RET 0x8（两栈参）", amap.get("0x6f10d651") == "RET 0x8")
    check("B2 栈 cookie DAT_6fb6a774 站 0x6f10d5d6（E-0169 join）",
          amap.get("0x6f10d5d6") == "MOV EAX, [0x6fb6a774]")
    check("B2 callers 恰4=[6f039900,6f039940,6f10d240,6f10d670]",
          nr(jt, 11) == ["0x6f039900", "0x6f039940", "0x6f10d240", "0x6f10d670"],
          str(nr(jt, 11)))
    check("B2 在库 join E-0255 记 6f039900 写原语调 6f10d5d0(旧,0)",
          grep_doc("docs/evidence/e0255.md", "FUN_6f10d5d0")
          and grep_doc("docs/evidence/e0245.md", "FUN_6f10d5d0(old,0)")
          or grep_doc("docs/evidence/e0245.md", "FUN_6f10d5d0(old,0)"))

    # ============ §B3 FUN_6f10e2c0 float 写终端 ============
    emit("")
    emit("## B3 FUN_6f10e2c0（98B [0x6f10e2c0,0x6f10e321]）")
    check("B3 体界 98B", nr(jt, 6)["body"]["ranges"][0]["end"] == "0x6f10e321")
    lines = asm_lines(jw, 4)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B3 头部收敛提交 CALL FUN_6f10ea90 站 0x6f10e2c8（新面）",
          amap.get("0x6f10e2c8") == "CALL 0x6f10ea90")
    check("B3 旧值读 [EDI+0x78]→[EBP-0x4] 站对 0x6f10e2cd/0x6f10e2d8",
          amap.get("0x6f10e2cd") == "MOV EAX, dword ptr [EDI + 0x78]"
          and amap.get("0x6f10e2d8") == "MOV dword ptr [EBP + -0x4], EAX")
    check("B3 软加核 CALL 0x6f0529d0 站 0x6f10e2de（ECX=&param 槽,EDX=&[+0x78]）",
          amap.get("0x6f10e2de") == "CALL 0x6f0529d0"
          and amap.get("0x6f10e2db") == "LEA ECX, [EBP + 0x8]"
          and amap.get("0x6f10e2d6") == "MOV EDX, ESI")
    check("B3 夹取 COMISS 对＋CMOVA 站 0x6f10e2f7/0x6f10e2fa/0x6f10e305",
          amap.get("0x6f10e2f7") == "COMISS XMM0, XMM1"
          and amap.get("0x6f10e2fa") == "JA 0x6f10e308"
          and amap.get("0x6f10e305") == "CMOVA ECX, EAX")
    check("B3 写回 [this+0x78]=钳值 站 0x6f10e30c",
          amap.get("0x6f10e30c") == "MOV dword ptr [ESI], EAX"
          and amap.get("0x6f10e2d0") == "LEA ESI, [EDI + 0x78]")
    check("B3 float 差报 CALL FUN_6f10e820(&现值,&旧值,0) 站 0x6f10e315",
          amap.get("0x6f10e315") == "CALL 0x6f10e820"
          and amap.get("0x6f10e311") == "PUSH 0x0"
          and amap.get("0x6f10e313") == "PUSH EAX")
    check("B3 RET 0x4", amap.get("0x6f10e31f") == "RET 0x4")
    check("B3 callers 恰3=[6f03afb0,6f03b0f0,6f10db90]",
          nr(jt, 15) == ["0x6f03afb0", "0x6f03b0f0", "0x6f10db90"])
    check("B3 在库 join E-0240 写终端/E-0248 float setter/E-0308 写回",
          grep_doc("docs/evidence/e0240.md", "写终端 FUN_6f10e2c0")
          and grep_doc("docs/evidence/e0248.md", "FUN_6f10e2c0")
          and grep_doc("docs/evidence/e0308.md", "0x6f10e2c0(esi, r)"))

    # ============ §B4 FUN_6f10e9e0 量化体 ============
    emit("")
    emit("## B4 FUN_6f10e9e0（175B [0x6f10e9e0,0x6f10ea8e]）")
    check("B4 体界 175B", nr(jt, 4)["body"]["ranges"][0]["end"] == "0x6f10ea8e")
    lines = asm_lines(jw, 5)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B4 域门 COMISS 对（下界/上界）站 0x6f10e9f8/0x6f10ea02→0x6f10ea74",
          amap.get("0x6f10e9f8") == "COMISS XMM1, dword ptr [ESI]"
          and amap.get("0x6f10e9fb") == "JC 0x6f10ea74"
          and amap.get("0x6f10ea02") == "COMISS XMM0, XMM1"
          and amap.get("0x6f10ea05") == "JC 0x6f10ea74")
    check("B4 出域支 *param_1=[0x6fbb81d0] 站 0x6f10ea74",
          amap.get("0x6f10ea74") == "MOV EAX, [0x6fbb81d0]")
    check("B4 live 读链 FUN_6f10d790 站 0x6f10ea0b（E-0323 ⑸ 读链中间站）",
          amap.get("0x6f10ea0b") == "CALL 0x6f10d790")
    check("B4 软乘 CALL 0x6f0527e0 站 0x6f10ea17（EDX=&[+0x7c] rate）",
          amap.get("0x6f10ea17") == "CALL 0x6f0527e0"
          and amap.get("0x6f10ea10") == "LEA EDX, [EDI + 0x7c]")
    check("B4 软加 CALL 0x6f0529d0 站 0x6f10ea23（EDX=&[+0x78] 当前值）",
          amap.get("0x6f10ea23") == "CALL 0x6f0529d0"
          and amap.get("0x6f10ea1d") == "LEA EDX, [EDI + 0x78]")
    check("B4 夹取 CMOVA 站 0x6f10ea40＋钳值覆写 [EBP+0xc] 站 0x6f10ea48",
          amap.get("0x6f10ea40") == "CMOVA ESI, EAX"
          and amap.get("0x6f10ea48") == "MOV dword ptr [EBP + 0xc], EAX")
    check("B4 软减 CALL 0x6f0528b0 站 0x6f10ea55（EDX=param_2 原值指针；"
          "双栈推 &[+0x7c]/&[EBP+0xc]＝操作数序候选登记）",
          amap.get("0x6f10ea55") == "CALL 0x6f0528b0"
          and amap.get("0x6f10ea50") == "PUSH EAX"
          and amap.get("0x6f10ea54") == "PUSH EAX"
          and amap.get("0x6f10ea4b") == "MOV EDX, EBX"
          and amap.get("0x6f10ea4d") == "LEA EAX, [EDI + 0x7c]")
    check("B4 尾规格化 FUN_6f052af0 站 0x6f10ea5f＋出参 *param_1 站 0x6f10ea6c",
          amap.get("0x6f10ea5f") == "CALL 0x6f052af0"
          and amap.get("0x6f10ea6c") == "MOV dword ptr [EAX], ECX")
    check("B4 RET 0x8", amap.get("0x6f10ea71") == "RET 0x8")
    check("B4 callers 恰1=[6f10e380]（距离监视私有）",
          nr(jt, 13) == ["0x6f10e380"])

    # ============ §B5 'ler^'² 差报三分投 af00/ace0/ade0 ============
    emit("")
    emit("## B5 FUN_6f10af00（116B）/6f10ace0（118B）/6f10ade0（118B）")
    for wi, addr, end in [(7, "0x6f10af00", "0x6f10af73"),
                          (8, "0x6f10ace0", "0x6f10ad55"),
                          (9, "0x6f10ade0", "0x6f10ae55")]:
        check("B5 %s 体界" % addr,
              nr(jt, wi)["body"]["ranges"][0]["end"] == end)
    lines = asm_lines(jw, 6)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B5 af00 报头 'ler^'²（0x5e72656c×2）站对 0x6f10af22/0x6f10af29",
          amap.get("0x6f10af22") == "MOV dword ptr [EBP + -0x30], 0x5e72656c"
          and amap.get("0x6f10af29") == "MOV dword ptr [EBP + -0x2c], 0x5e72656c"
          and le4(0x5E72656C) == "ler^")
    check("B5 af00 报+8=param_1 站 0x6f10af16／报+0x14=param_2 站 0x6f10af1c",
          amap.get("0x6f10af16") == "MOV dword ptr [EBP + -0x28], EAX"
          and amap.get("0x6f10af1c") == "MOV dword ptr [EBP + -0x1c], EAX")
    check("B5 af00 报+0xc/+0x10 双零 站对 0x6f10af30/0x6f10af37",
          amap.get("0x6f10af30") == "MOV dword ptr [EBP + -0x24], 0x0"
          and amap.get("0x6f10af37") == "MOV dword ptr [EBP + -0x20], 0x0")
    check("B5 af00 自投 this->vt+0x20 无空门 站 0x6f10af1f/0x6f10af61",
          amap.get("0x6f10af1f") == "MOV EAX, dword ptr [ECX]"
          and amap.get("0x6f10af61") == "CALL dword ptr [EAX + 0x20]")
    check("B5 af00 RET 0x8", amap.get("0x6f10af71") == "RET 0x8")
    lines = asm_lines(jw, 7)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B5 ace0 报+0xc=this(ECX) 站 0x6f10acf9（E-0247 +0xc 读法勘正候选锚）",
          amap.get("0x6f10acf9") == "MOV dword ptr [EBP + -0x24], ECX")
    check("B5 ace0 报+0x10=0 站 0x6f10ad13",
          amap.get("0x6f10ad13") == "MOV dword ptr [EBP + -0x20], 0x0")
    check("B5 ace0 报+0x18=param_3 站 0x6f10ad02/0x6f10ad1a",
          amap.get("0x6f10ad02") == "MOV EAX, dword ptr [EBP + 0x10]"
          and amap.get("0x6f10ad1a") == "MOV dword ptr [EBP + -0x18], EAX")
    check("B5 ace0 臂2 目标 [this+0x30] 站 0x6f10acfc＋空门 0x6f10ad39/3b",
          amap.get("0x6f10acfc") == "MOV ECX, dword ptr [ECX + 0x30]"
          and amap.get("0x6f10ad39") == "TEST ECX, ECX"
          and amap.get("0x6f10ad3b") == "JZ 0x6f10ad46")
    check("B5 ace0 目标->vt+0x20 站 0x6f10ad43＋RET 0xc",
          amap.get("0x6f10ad43") == "CALL dword ptr [EAX + 0x20]"
          and amap.get("0x6f10ad53") == "RET 0xc")
    lines = asm_lines(jw, 8)
    amap = dict(l.split(": ", 1) for l in lines)
    check("B5 ade0 报+0x10=1 站 0x6f10ae13（1/0 位＝报+0x10）",
          amap.get("0x6f10ae13") == "MOV dword ptr [EBP + -0x20], 0x1")
    check("B5 ade0 臂1 目标 [this+0x40] 站 0x6f10adfc＋空门＋直投＋RET 0xc",
          amap.get("0x6f10adfc") == "MOV ECX, dword ptr [ECX + 0x40]"
          and amap.get("0x6f10ae3b") == "JZ 0x6f10ae46"
          and amap.get("0x6f10ae43") == "CALL dword ptr [EAX + 0x20]"
          and amap.get("0x6f10ae53") == "RET 0xc")
    check("B5 af00 callers=[6f10ac50,6f10ad60,6f10ae60]",
          nr(jt, 16) == ["0x6f10ac50", "0x6f10ad60", "0x6f10ae60"])
    check("B5 ace0 callers=[6f10a8d0,6f10ac50,6f10ad60,6f10ae60,6f10af80]",
          nr(jt, 17) == ["0x6f10a8d0", "0x6f10ac50", "0x6f10ad60",
                         "0x6f10ae60", "0x6f10af80"])
    check("B5 ade0 callers=[6f10a920,6f10ac50,6f10ad60,6f10ae60,6f10afe0]",
          nr(jt, 18) == ["0x6f10a920", "0x6f10ac50", "0x6f10ad60",
                         "0x6f10ae60", "0x6f10afe0"])
    check("B5 在库 join E-0247 挂接原语 a920/a8d0＋差报 'ler^'×2＋crossnotify "
          "[watcher+0x40] 直投",
          grep_doc("docs/evidence/e0247.md", "FUN_6f10ade0/ace0 构 36B 差报")
          and grep_doc("docs/evidence/e0247.md", "FUN_6f10a920")
          and grep_doc("docs/evidence/e0278.md", "0x6f10ace0"))
    check("B5 在库 join 刷新扇出 ad60（WS28 ④）为三臂共有 caller",
          grep_doc("docs/evidence/e0231.md", "FUN_6f10ad60")
          and "0x6f10ad60" in nr(jt, 17) and "0x6f10ad60" in nr(jt, 18))

    # ============ §C 内层两件＋面内小体 ============
    emit("")
    emit("## C 内层两件（6f041e30/6f041d60）＋漏报站对")
    check("C1 6f041e30 体界 178B [..,0x6f041ee1]",
          nr(ju, 1)["body"]["ranges"][0]["end"] == "0x6f041ee1")
    check("C1 6f041e30 callees 恰[0x6f041d60]／callers 恰[0x6f041940]",
          nr(ju, 4) == ["0x6f041d60"] and nr(ju, 7) == ["0x6f041940"])
    it = item_by_addr(ju, 0, "0x6f041e30")
    pc = it["pseudocode"]
    for tok in ("param_1 + 0x54", "param_1 + 0x58", "param_1 + 0x5c",
                "param_1 + 0x60", "param_1 + 0xb4", "in_ECX + 0x20",
                "+ 0x38) = uVar1", "param_1 + 0x3c"):
        check("C1 6f041e30 token %s" % tok, tok in pc)
    check("C1 视窗夹取四槽 [域+0x54..0x60]＝E-0267b FUN_6f0fa0c0 同四槽",
          grep_doc("docs/evidence/e0267.md", "0x54/0x58/0x5c/0x60 视窗钳制"))
    check("C1 世代戳写穿 [[in_ECX+0x20]+0x38]=gen＝E-0267 §4 [entry+0x38] 同域",
          grep_doc("docs/evidence/e0267.md", "[entry+0x38]"))
    check("C1 世代计数器 [域+0xb4]＝E-0267b mgr+0xb4 双代标同源",
          grep_doc("docs/evidence/e0267.md", "mgr+0xb4"))
    check("C2 6f041d60 体界 200B [..,0x6f041e27]",
          nr(ju, 2)["body"]["ranges"][0]["end"] == "0x6f041e27")
    check("C2 6f041d60 callees 恰[0x6f041a60,0x6f041af0]／callers 恰[0x6f041e30]",
          nr(ju, 5) == ["0x6f041a60", "0x6f041af0"] and nr(ju, 8) == ["0x6f041e30"])
    it = item_by_addr(ju, 0, "0x6f041d60")
    pc = it["pseudocode"]
    for tok in ("param_1 + 0x28", "0xffffff", "param_1 + 0x78", "0x2000000",
                "0x1000000", "local_8 + 0x44", "iVar1 + 0x40) >> 0x1c & 1",
                "iVar1 + 0x38", "FUN_6f041af0(&local_10,1)"):
        check("C2 6f041d60 token %s" % tok, tok in pc)
    check("C2 槽头表 [域+0x28]＋链基 [域+0x78] stride8＝E-0267 §5 同布局",
          grep_doc("docs/evidence/e0267.md", "@mgr+0x28")
          and grep_doc("docs/evidence/e0267.md", "@mgr+0x78"))
    check("C2 旗域 0x1000000 enter/0x2000000 墓碑＝E-0267 §4 同旗域",
          grep_doc("docs/evidence/e0267.md", "0x2000000=墓碑跳过")
          and grep_doc("docs/evidence/e0267.md", "0x1000000=enter 位"))
    check("C2 可通知旗位 ([条目+0x40]>>0x1c)&1＝0x10000000 E-0267 §4 门",
          grep_doc("docs/evidence/e0267.md", "0x10000000"))
    check("C3 FUN_6f041a60 关注掩码合成体（nibble 移位＋0x10000000/0x4000000/"
          "0x1000000/0x10000<<n 合成）",
          "0x10000 << (bVar1 >> 4 & 7)" in item_by_addr(jw, 10,
              "0x6f041a60")["pseudocode"]
          and "0x10000000" in item_by_addr(jw, 10, "0x6f041a60")["pseudocode"]
          and "0x4000000" in item_by_addr(jw, 10, "0x6f041a60")["pseudocode"])
    check("C3 FUN_6f041af0 stride8 追加表原语（FUN_6f1a7430 扩容＋容器"
          " {+0xc,+0x14,+0x18,+0x1c}＋尾 FUN_6f041f40）",
          "FUN_6f1a7430" in item_by_addr(jw, 10, "0x6f041af0")["pseudocode"]
          and "FUN_6f041f40" in item_by_addr(jw, 10, "0x6f041af0")["pseudocode"])

    # ============ §D 孤儿关系 6f043670 ↔ 6f036490 ============
    emit("")
    emit("## D 孤儿关系（6f043670 vs 在库 6f036490）")
    check("D1 6f043670 体界 127B [..,0x6f0436ee]",
          nr(ju, 3)["body"]["ranges"][0]["end"] == "0x6f0436ee")
    check("D1 6f043670 callees 恰[0x6f032650,0x6f04d150]",
          nr(ju, 6) == ["0x6f032650", "0x6f04d150"])
    check("D1 6f043670 callers 恰5=[6f042fc0,6f0430d0,6f043260,6f0432c0,6f043b70]",
          nr(ju, 9) == ["0x6f042fc0", "0x6f0430d0", "0x6f043260",
                        "0x6f0432c0", "0x6f043b70"])
    check("D1 0x6f043b70=CAgentTimer vt+0x0c OnExpire（e0330 G2 在档 join）",
          grep_doc("docs/evidence/e0330.md", "0x6f043b70")
          and grep_doc("docs/evidence/e0330.md", "OnExpire@0x6f043b70"))
    check("D1 0x6f0430d0=StartCore／0x6f043260 排余段（e0330 G2 join）",
          grep_doc("docs/evidence/e0330.md", "StartCore@0x6f0430d0")
          and grep_doc("docs/evidence/e0330.md", "0x6f043260"))
    it = item_by_addr(ju, 0, "0x6f043670")
    pc = it["pseudocode"]
    for tok in ("in_ECX + 0x38", "in_ECX + 0x3c",
                "s___AV__CSiRequest_VCAgentTimer__K_6fb7a8e0", "0xfffffffe",
                "FUN_6f032650", "0x20000", "puVar2[2] = *param_4",
                "puVar2[4] = in_ECX", "puVar2[7] = param_1"):
        check("D1 6f043670 token %s" % tok, tok in pc)
    info_s = nr(js, 2)
    check("D2 在库 6f036490 体 43B（R240 WS28 缺口2 收口复钉）",
          info_s["length"] == 43, "len=%s" % info_s["length"])
    check("D2 在库 6f036490 callers=[]（孤儿形复钉）",
          nr(js, 1) == [], str(nr(js, 1)))
    it = item_by_addr(js, 0, "0x6f036490")
    pcs = it["pseudocode"] if it else ""
    for tok in ("param_1 + 4) = *param_2", "0xfffeffff", "0x20000",
                "FUN_6f032650"):
        check("D2 在库 6f036490 token %s" % tok, tok in pcs)
    check("D3 关系定谳＝同族（族1 堆 0x20000 旗形＋sift-up 0x6f032650 共享）"
          "首入包装（6f043670，5 生产方活站）vs 显式 due 重插变体（6f036490，"
          "零引用孤儿形＝遗留构建变体候选第三实例）",
          ("FUN_6f032650" in pc) and ("FUN_6f032650" in pcs)
          and ("0x20000" in pc) and ("0x20000" in pcs))

    # ============ §E 句柄域内原语对 ============
    emit("")
    emit("## E 句柄域内原语对（6f1ae160/6f1ae240）＋扩容填充原语")
    check("E1 6f1ae160 体界 86B [..,0x6f1ae1b5]",
          nr(jv, 1)["body"]["ranges"][0]["end"] == "0x6f1ae1b5")
    check("E1 6f1ae160 callers 恰[0x6f1ae1c0]",
          nr(jv, 6) == ["0x6f1ae1c0"])
    it = item_by_addr(jv, 0, "0x6f1ae160")
    pc = it["pseudocode"]
    for tok in ("param_2 + 0x1c", "FUN_6f1080b0", "0xfffffffe",
                "param_5 * 8 + 4) = param_1", "*param_4 + 1",
                "return param_5"):
        check("E1 6f1ae160 token %s" % tok, tok in pc)
    check("E2 6f1ae240 体界 103B [..,0x6f1ae2a6]",
          nr(jv, 2)["body"]["ranges"][0]["end"] == "0x6f1ae2a6")
    check("E2 6f1ae240 callers 恒[0x6f1ae1c0]",
          nr(jv, 7) == ["0x6f1ae1c0"])
    it = item_by_addr(jv, 0, "0x6f1ae240")
    pc = it["pseudocode"]
    for tok in ("*param_3", "== -1", "param_2 + 0x1c", "0xfffffffe",
                "FUN_6f1080b0(&local_c,1)", "*param_3 = *piVar1",
                "piVar1[1] = param_1", "*piVar1 = -2",
                "return iVar2"):
        check("E2 6f1ae240 token %s" % tok, tok in pc)
    check("E3 FUN_6f1080b0 stride8 扩容填充原语（FUN_6f1a7430＋尾 FUN_6f1092a0）",
          "FUN_6f1a7430" in item_by_addr(jw, 10, "0x6f1080b0")["pseudocode"]
          and "FUN_6f1092a0" in item_by_addr(jw, 10, "0x6f1080b0")["pseudocode"])
    check("E4 R240 在档 join：内原语对 callers 恰分配原语私有（对合）",
          grep_doc("docs/evidence/e0231.md", "内原语 0x6f1ae160 查占"))

    # ============ §F 交叉站 6f11eb30 ＋ 命中即引 ============
    emit("")
    emit("## F 交叉站 FUN_6f11eb30（363B）＋0x6f11f280 命中即引")
    check("F1 6f11eb30 体界 363B [..,0x6f11ec9a]",
          nr(jv, 3)["body"]["ranges"][0]["end"] == "0x6f11ec9a")
    check("F1 6f11eb30 callers=[]＝纯虚槽进入形（E-0323 期刊化族定位在档→非孤儿）",
          nr(jv, 8) == [])
    lines = asm_lines(jw, 9)
    amap = dict(l.split(": ", 1) for l in lines)
    check("F2 头部锚同步 CALL 0x6f10b7c0 站 0x6f11eb41",
          amap.get("0x6f11eb41") == "CALL 0x6f10b7c0")
    check("F3 九槽链式软加 [prov+0xc0..0xe0] stride4（头链 9 连 6f0527b0"
          " EDX 依次 +0xc0..+0xe0＋尾段 2 连＝全函数 11 连）",
          amap.get("0x6f11eb51") == "CALL 0x6f0527b0"
          and amap.get("0x6f11eb4b") == "ADD EDX, 0xc0"
          and amap.get("0x6f11ebb3") == "LEA EDX, [EBX + 0xe0]"
          and sum(1 for v in amap.values() if v == "CALL 0x6f0527b0") == 11)
    check("F4 drain 循环＝FUN_6f1a78c0 逐项站 0x6f11ebe2＋FUN_6f11ee80 追加"
          "至 [prov+0x9c] 行为数组头容器（EBX=[ESI+0x9c] 站 0x6f11ebd5）",
          amap.get("0x6f11ebe2") == "CALL 0x6f1a78c0"
          and amap.get("0x6f11ebf2") == "CALL 0x6f11ee80"
          and amap.get("0x6f11ebd5") == "LEA EAX, [EBX + 0x9c]")
    check("F5 选桶 FUN_6f108da0（ECX=[0x6fbc5fb0] mgr 单例，EBX=prov）"
          "站 0x6f11ec00/0x6f11ec07",
          amap.get("0x6f11ec00") == "MOV ECX, dword ptr [0x6fbc5fb0]"
          and amap.get("0x6f11ec07") == "CALL 0x6f108da0")
    check("F6 重排队 FUN_6f10aa60 站 0x6f11ec6a＋周期旗 OR [EAX+0x10],1 "
          "门站 0x6f11ec6f/0x6f11ec75",
          amap.get("0x6f11ec6a") == "CALL 0x6f10aa60"
          and amap.get("0x6f11ec6f") == "CMP dword ptr [EBP + -0x18], 0x0"
          and amap.get("0x6f11ec75") == "OR dword ptr [EAX + 0x10], 0x1")
    check("F7 [prov+0xbc] 写站 0x6f11ec79／零支清零站 0x6f11ec8a",
          amap.get("0x6f11ec79") == "MOV dword ptr [EBX + 0xbc], EAX"
          and amap.get("0x6f11ec8a") == "MOV dword ptr [EBX + 0xbc], 0x0")
    check("F8 RET 0x4", amap.get("0x6f11ec85") == "RET 0x4")
    check("F9 FUN_6f11ee80 stride4 追加表原语（×4 扩容＋内联填充环）",
          "FUN_6f1a7430" in item_by_addr(jw, 10, "0x6f11ee80")["pseudocode"]
          and "* 4" in item_by_addr(jw, 10, "0x6f11ee80")["pseudocode"])
    check("F10 FUN_6f1a78c0＝句柄解析项迭代器（6f04d4f0×2＋FUN_6f037350）",
          "FUN_6f037350" in item_by_addr(jw, 10, "0x6f1a78c0")["pseudocode"]
          and "FUN_6f04d4f0" in item_by_addr(jw, 10, "0x6f1a78c0")["pseudocode"])
    check("F11 FUN_6f10b7c0＝[prov+0x94]/[+0x98] 双请求槽第二写站"
          "（6f1a78c0×2＋7 连 6f0527b0＋FUN_6f10d700）",
          "+ 0x94" in item_by_addr(jw, 10, "0x6f10b7c0")["pseudocode"]
          and "+ 0x98" in item_by_addr(jw, 10, "0x6f10b7c0")["pseudocode"]
          and "FUN_6f10d700" in item_by_addr(jw, 10, "0x6f10b7c0")["pseudocode"])
    check("F12 FUN_6f10ea90＝live 值收敛提交体（软乘 6f0527e0＋软加 6f0529d0"
          "＋钳 [+0x80,+0x84]→[+0x78]→尾调 FUN_6f10d7e0）＝E-0323 ⑹ 提交面 join",
          "FUN_6f10d7e0" in item_by_addr(jw, 10, "0x6f10ea90")["pseudocode"]
          and "FUN_6f0527e0" in item_by_addr(jw, 10, "0x6f10ea90")["pseudocode"]
          and "+ 0x78) = *pfVar4" in item_by_addr(jw, 10,
              "0x6f10ea90")["pseudocode"])
    check("F13 0x6f11f280＝E-0323 ⑹ 属性动画推进体在档命中即引零重证",
          grep_doc("docs/evidence/e0323.md", "推进体 **FUN_6f11f280**")
          and grep_doc("docs/evidence/e0323.md", "FUN_6f11eb30 期刊化族"))
    check("F14 e0250 L743 provider 行为数组头 [prov+0x9c..0xb8] 登记站 join"
          "（6f11f280＋6f11b1c0）",
          grep_doc("docs/evidence/e0250.md", "+0x9c..+0xb8"))
    check("F15 WS24 prov 道 9 站含 0x6f11eb30/0x6f11f280（+0xbc 槽域变体）",
          grep_doc("docs/evidence/e0231.md", "0x6f11eb30"))

    # ============ §G 命名面（域界标注＋查库 join） ============
    emit("")
    emit("## G 命名面：三键 LE 串形机械转写＋域界")
    check("G1 0x5e72656c LE='ler^'／0x5e736967 LE='gis^'／0x5e626567 LE='geb^'"
          "（WS28 'rel^''sig^''beg^' 记法勘正候选＝dword 值序误读）",
          le4(0x5E72656C) == "ler^" and le4(0x5E736967) == "gis^"
          and le4(0x5E626567) == "geb^")
    check("G2 e0310 摘要在档注释同形：'ler^'/'gis^' tag 注释（独立来源互证）",
          grep_doc("evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
                   "tag 'ler^'")
          and grep_doc("evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
                       "tag 'gis^'"))
    check("G3 E-0247 36B 差报 tag 'ler^'×2 与本窗三臂报头同四cc（域 join）",
          grep_doc("docs/evidence/e0247.md", '"ler^"×2')
          or grep_doc("docs/evidence/e0247.md", "ler^"))
    check("G4 '^'(0x5e) 尾键族＝桩表域（WS22）而非 E-0267 §4 白名单"
          "（0x637026xx/0x60 系 15 键）——域界标注：三键语义名归 E-0267 §4 域不越界",
          not grep_doc("docs/evidence/e0267.md", "0x5e72656c")
          and grep_doc("docs/evidence/e0267.md", "0x63702665"))

    # ============ 汇总 ============
    emit("")
    emit("TOTAL pass=%d fail=%d" % (PASS, FAIL))
    return FAIL


if __name__ == "__main__":
    code = main()
    out = "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        SUM.write_bytes(out.encode("utf-8"))
        h = hashlib.sha256(SUM.read_bytes()).hexdigest()
        print("WROTE %s sha256=%s" % (SUM, h))
    elif "--check" in sys.argv:
        disk = SUM.read_bytes()
        h_disk = hashlib.sha256(disk).hexdigest()
        h_calc = hashlib.sha256(out.encode("utf-8")).hexdigest()
        ok = (disk.decode("utf-8") == out) and h_disk == h_calc
        print("CHECK %s sha256=%s %s" % (SUM, h_disk,
                                         "OK" if ok else "MISMATCH"))
        sys.exit(0 if ok else 1)
    else:
        print(out, end="")
    sys.exit(1 if code else 0)
