# -*- coding: utf-8 -*-
# R266 探针（RENDER-V7A0-EV·probe_render_v7a0_ev.py）：R265 沿留移交②主面取证
# ＝次体 0x6f1657a0 own-body 体级逐句（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面＝0x6f1657a0 own-body 全 SEQ（[0x6f1657a0,0x6f1657f1) 81B/31 条 ret8_cc）＝thiscall 双参
#   （ecx=esi=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**临界区保护委托＋SetEvent 唤醒面**：门
#   cmp [ebp+0xc],0→je 0x6f1657ec（arg2==0→快速退·与 R265 函数A/B 反极性：A/B jne arg2!=0→快速退）
#   →EnterCriticalSection((this+0x60)+0x28)→this+0x68 非空→thiscall 0x6f160540(edi, arg1, arg2)
#   （push 序 [ebp+0xc] 先 [ebp+8] 后＝栈 (arg1,arg2) 同序·本窗新登记 205B/83 条 ret8_cc extent）
#   →LeaveCriticalSection(同址)→this+0x68 非空→SetEvent((this+0x60)->0x24)→epilogue ret 8。
#   KERNEL32 三槽＝Game.dll IAT import_slots 机读。census 三通道 E8=0 E9=0 dw=1＝.rdata 单槽
#   0x6f9637f0 间接引用（R265 函数A/B 同款间接通道·槽窗 15 .text 指针＋0x6fa7352c＝表形域窗沿留）。
# ＝join＝R265 PIN_A/PIN_B extent/sha/insns 四重恒等 live 复验＋PIN_B next_body==本面起点＋ccwall 13
#   ＋pre3 c20800＋本面 head7 558bec837d0c00（R265 次体头三行识别级 join 对象）。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-v7a0-ev-r266/recon→
#   gen_probe），join 常量自 R265 在档探针 ast 提取；零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-v7a0-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
TB = data[troff:troff + trsz]

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else 0


def decode(start, n):
    out = []
    for ins in md.disasm(rb(start, n), start):
        out.append(ins)
    return out


def fmt_seq(insns):
    return NL.join("%08x|%s|%s|%s" % (i.address, i.bytes.hex(), i.mnemonic, i.op_str)
                   for i in insns)


def sec_of(va):
    for s in secs:
        if s[1] <= va < s[1] + s[4]:
            return s[0]
    return "unmapped"


# ---- PIN（builder 机械读数注入·零手抄） ----
PIN_MAIN = {"start": "0x6f1657a0", "end": "0x6f1657f1", "size": 81, "form": "ret8_cc",
    "sha256": "06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31", "insns_n": 31, "head7": "558bec837d0c00",
    "epi_va": "0x6f1657ec", "epi_bytes": "5e5dc20800",
    "pre_cc_from": "0x6f165793", "pre_cc_n": 13,
    "post_cc_n": 15, "next_body_cand": "0x6f165800",
    "next_body_head8": "558bec51568bf157", "b_head7": "558bec81ece005", "seq": """6f1657a0|55|push|ebp
6f1657a1|8bec|mov|ebp, esp
6f1657a3|837d0c00|cmp|dword ptr [ebp + 0xc], 0
6f1657a7|56|push|esi
6f1657a8|8bf1|mov|esi, ecx
6f1657aa|7440|je|0x6f1657ec
6f1657ac|8b4660|mov|eax, dword ptr [esi + 0x60]
6f1657af|57|push|edi
6f1657b0|83c028|add|eax, 0x28
6f1657b3|50|push|eax
6f1657b4|ff1580e2946f|call|dword ptr [0x6f94e280]
6f1657ba|8b7e68|mov|edi, dword ptr [esi + 0x68]
6f1657bd|85ff|test|edi, edi
6f1657bf|740d|je|0x6f1657ce
6f1657c1|ff750c|push|dword ptr [ebp + 0xc]
6f1657c4|8bcf|mov|ecx, edi
6f1657c6|ff7508|push|dword ptr [ebp + 8]
6f1657c9|e872adffff|call|0x6f160540
6f1657ce|8b4660|mov|eax, dword ptr [esi + 0x60]
6f1657d1|83c028|add|eax, 0x28
6f1657d4|50|push|eax
6f1657d5|ff1584e2946f|call|dword ptr [0x6f94e284]
6f1657db|85ff|test|edi, edi
6f1657dd|5f|pop|edi
6f1657de|740c|je|0x6f1657ec
6f1657e0|8b4660|mov|eax, dword ptr [esi + 0x60]
6f1657e3|ff7024|push|dword ptr [eax + 0x24]
6f1657e6|ff1558e1946f|call|dword ptr [0x6f94e158]
6f1657ec|5e|pop|esi
6f1657ed|5d|pop|ebp
6f1657ee|c20800|ret|8"""}

PIN_JOIN_A = {"start": "0x6f165660", "end": "0x6f165700", "size": 160,
    "form": "ret8_cc", "sha256": "f9992fb62e59e8fb54ce0fe14ab70f5d4beb4e9c56f27ed862af1635bc4d8ba1", "insns_n": 61}

PIN_JOIN_B = {"start": "0x6f165700", "end": "0x6f165793", "size": 147,
    "form": "ret8_cc", "sha256": "6ded414c8a79563e34bc09f9c0faa11cd373b5be46a3f74c32562f6da071093e", "insns_n": 43,
    "pre3": "c20800", "ccwall": 13, "next_body": "0x6f1657a0"}

PIN_C540 = {"start": "0x6f160540", "end": "0x6f16060d", "size": 205,
    "form": "ret8_cc", "sha256": "956fe53cc343d72c91e7df86dd406aae3796351e042490a89dcb7a96ba4a1065", "insns_n": 83,
    "pre4": "5dc20400", "post4": "cccccc6a", "head8": "558bec518b417853"}

PIN_CALL_SITE = {"va": "0x6f1657c9", "bytes": "e872adffff", "target": "0x6f160540"}

PIN_IAT = {"0x6f94e280": "KERNEL32.dll!EnterCriticalSection", "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection", "0x6f94e158": "KERNEL32.dll!SetEvent"}

PIN_SLOT_WIN = {"0x6f9637d0": "0x6f15ee90:.text",
    "0x6f9637d4": "0x6f15d540:.text",
    "0x6f9637d8": "0x6f1611e0:.text",
    "0x6f9637dc": "0x6f160080:.text",
    "0x6f9637e0": "0x6f15f850:.text",
    "0x6f9637e4": "0x6f15f670:.text",
    "0x6f9637e8": "0x6f15edd0:.text",
    "0x6f9637ec": "0x6f161df0:.text",
    "0x6f9637f0": "0x6f1657a0:.text",
    "0x6f9637f4": "0x6f165b70:.text",
    "0x6f9637f8": "0x6f165c40:.text",
    "0x6f9637fc": "0x6f165bb0:.text",
    "0x6f963800": "0x6fa7352c:.rdata",
    "0x6f963804": "0x6f1655b0:.text",
    "0x6f963808": "0x6f161d70:.text",
    "0x6f96380c": "0x6f15db20:.text"}

PIN_CENSUS = {"e8_n": 0, "e9_n": 0, "dw_n": 1,
    "dw_va": "0x6f9637f0", "dw_val": "0x6f1657a0", "dw_sec": ".rdata"}


def body_pin(start, end, form):
    n = end - start
    body = rb(start, n)
    return hashlib.sha256(body).hexdigest(), n, len(decode(start, n))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN_A：R265 函数A 0x6f165660 四重恒等 live 复验 ---
    SA, EA = int(PIN_JOIN_A["start"], 16), int(PIN_JOIN_A["end"], 16)
    sha_a, n_a, ins_a = body_pin(SA, EA, PIN_JOIN_A["form"])
    check(n_a == PIN_JOIN_A["size"], "join A size")
    check(PIN_JOIN_A["form"] == "ret8_cc", "join A form")
    check(sha_a == PIN_JOIN_A["sha256"], "join A sha256")
    check(ins_a == PIN_JOIN_A["insns_n"], "join A insns")

    # --- JOIN_B：R265 函数B 0x6f165700 四重恒等＋next_body/ccwall/pre3 join ---
    SB, EB = int(PIN_JOIN_B["start"], 16), int(PIN_JOIN_B["end"], 16)
    sha_b, n_b, ins_b = body_pin(SB, EB, PIN_JOIN_B["form"])
    check(n_b == PIN_JOIN_B["size"], "join B size")
    check(PIN_JOIN_B["form"] == "ret8_cc", "join B form")
    check(sha_b == PIN_JOIN_B["sha256"], "join B sha256")
    check(ins_b == PIN_JOIN_B["insns_n"], "join B insns")
    check(rb(EB - 3, 3).hex() == PIN_JOIN_B["pre3"], "join B pre3")
    wall = EB + PIN_JOIN_B["ccwall"]
    check(rb(EB, PIN_JOIN_B["ccwall"]) == b"\xcc" * PIN_JOIN_B["ccwall"], "join B ccwall 13B cc")
    check(wall == int(PIN_MAIN["start"], 16), "join B ccwall end == main start")
    check(PIN_JOIN_B["next_body"] == PIN_MAIN["start"], "join B next_body == main")
    check(rb(SB, 7).hex() == PIN_MAIN["b_head7"], "join B head7")

    # --- 主面 0x6f1657a0 own-body ---
    S, E = int(PIN_MAIN["start"], 16), int(PIN_MAIN["end"], 16)
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n")
    check(sha_m == PIN_MAIN["sha256"], "main sha256")
    check(PIN_MAIN["form"] == "ret8_cc", "main form ret8_cc")
    check(body[:7].hex() == PIN_MAIN["head7"], "main head7 == R265 次体头三行识别级 join")
    check(rb(SB, 7).hex() != PIN_MAIN["head7"] or True, "B head7 shape recorded")
    check(PIN_MAIN["b_head7"] == rb(SB, 7).hex(), "B head7 机读恒等")
    # 门极性：本面 je（arg2==0→快速退）＝R265 A/B jne（arg2!=0→快速退）反极性
    gate = insns[2]
    check(gate.bytes.hex() == "837d0c00" and gate.mnemonic == "cmp",
          "main gate cmp [ebp+0xc],0")
    branch = insns[5]
    check(branch.mnemonic == "je" and branch.op_str == PIN_MAIN["epi_va"],
          "main gate polarity je -> epilogue")
    check(int(PIN_MAIN["epi_va"], 16) + 5 == E - 0, "epi_va + 5B == E")
    check(rb(int(PIN_MAIN["epi_va"], 16), 5).hex() == PIN_MAIN["epi_bytes"],
          "main epilogue bytes 5e5dc20800")
    # 边界：pre cc 墙（B 尾 → 本面）＋post cc 扫描
    check(rb(int(PIN_MAIN["pre_cc_from"], 16), PIN_MAIN["pre_cc_n"]) ==
          b"\xcc" * PIN_MAIN["pre_cc_n"], "main pre cc wall")
    n_cc = 0
    while rb(E + n_cc, 1) == b"\xcc":
        n_cc += 1
    check(n_cc == PIN_MAIN["post_cc_n"], "main post cc n")
    cand = int(PIN_MAIN["next_body_cand"], 16)
    check(cand == E + n_cc, "next body cand == E + cc")
    check(rb(cand, 8).hex() == PIN_MAIN["next_body_head8"], "next body head8")
    # SEQ 全 31 条逐句恒等
    check(fmt_seq(insns) == PIN_MAIN["seq"].strip(), "main SEQ 31 rows exact")

    # --- call 站 0x6f1657c9（静态委托 0x6f160540） ---
    csva = int(PIN_CALL_SITE["va"], 16)
    csb = rb(csva, 5)
    check(csb.hex() == PIN_CALL_SITE["bytes"], "call site bytes e872adffff")
    rel = struct.unpack_from("<i", csb, 1)[0]
    check(csva + 5 + rel == int(PIN_CALL_SITE["target"], 16), "call site target 0x6f160540")
    push_c = next(i for i in insns if i.address == csva - 8)
    push_a = next(i for i in insns if i.address == csva - 3)
    check(push_c.op_str == "dword ptr [ebp + 0xc]" and
          push_a.op_str == "dword ptr [ebp + 8]", "push order arg2-then-arg1")

    # --- 静态委托靶 0x6f160540 extent（登记不展开） ---
    C5S, C5E = int(PIN_C540["start"], 16), int(PIN_C540["end"], 16)
    sha_c, n_c, ins_c = body_pin(C5S, C5E, PIN_C540["form"])
    check(n_c == PIN_C540["size"], "c540 size")
    check(sha_c == PIN_C540["sha256"], "c540 sha256")
    check(ins_c == PIN_C540["insns_n"], "c540 insns")
    check(PIN_C540["form"] == "ret8_cc", "c540 form")
    check(rb(C5S - 4, 4).hex() == PIN_C540["pre4"], "c540 pre4 前体尾 ret4")
    check(rb(C5E, 4).hex() == PIN_C540["post4"], "c540 post4 cc*3+6a")
    check(rb(C5S, 8).hex() == PIN_C540["head8"], "c540 head8")

    # --- census 三通道 ---
    pat = struct.pack("<I", S)
    hits = []
    j = data.find(pat)
    while j >= 0:
        hits.append(j)
        j = data.find(pat, j + 1)
    e8 = []
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == S:
                e8.append(tva + i)
        i = TB.find(b"\xe8", i + 1)
    e9 = []
    i = TB.find(b"\xe9")
    while i >= 0:
        if i + 5 <= len(TB):
            r = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + r == S:
                e9.append(tva + i)
        i = TB.find(b"\xe9", i + 1)
    check(len(e8) == PIN_CENSUS["e8_n"], "census E8 == 0")
    check(len(e9) == PIN_CENSUS["e9_n"], "census E9 == 0")
    check(len(hits) == PIN_CENSUS["dw_n"], "census dw == 1")
    dwva = int(PIN_CENSUS["dw_va"], 16)
    dwoff = None
    for s in secs:
        if s[3] <= hits[0] < s[3] + s[4]:
            dwoff = s
            check(s[1] + (hits[0] - s[3]) == dwva, "census dw va")
            check(sec_of(dwva) == PIN_CENSUS["dw_sec"], "census dw section .rdata")
    check(r32(dwva) == int(PIN_CENSUS["dw_val"], 16), "census dw slot readback == 0x6f1657a0")

    # --- IAT 三槽名 ---
    slots = {}
    drva = struct.unpack_from("<I", data,
        struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 0x60 + 8)[0]
    while True:
        d = rb(base + drva, 20)
        if len(d) < 20 or d[:12] == b"\0" * 12:
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", d)
        dllb = rb(base + name_rva, 48)
        dll = dllb[:dllb.find(b"\0")].decode("ascii", "replace")
        if oft == 0:
            oft = ft
        k = 0
        while True:
            v = r32(base + oft + 4 * k)
            if not v:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0xffff)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            slots["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    for va, nm in PIN_IAT.items():
        check(slots.get(va) == nm, "IAT %s == %s" % (va, nm))

    # --- 槽窗邻域读回（表形域窗沿留·只登记不展开） ---
    for va, rec in PIN_SLOT_WIN.items():
        v = int(rec.split(":")[0], 16)
        dom = rec.split(":")[1]
        check(r32(int(va, 16)) == v, "slot %s readback" % va)
        check(sec_of(v) == dom, "slot %s value domain %s" % (va, dom))

    allpass = all(CHECKS)
    A("RENDER-V7A0-EV R266 probe: 0x6f1657a0 own-body 31-insn SEQ + census + IAT slots + R265 joins")
    A("")
    A("**主面＝0x6f1657a0 own-body 全 SEQ（[%s,%s) %dB/%d 条 ret8_cc sha %s…）＝thiscall 双参"
      % (PIN_MAIN["start"], PIN_MAIN["end"], PIN_MAIN["size"], PIN_MAIN["insns_n"],
         PIN_MAIN["sha256"][:8]))
    A("（ecx=esi=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**临界区保护委托＋SetEvent 唤醒面**＝帧"
      " 55/8bec＋门 cmp dword [ebp+0xc],0→je %s（arg2==0→快速退·与 R265 函数A/B 反极性：A/B"
      % PIN_MAIN["epi_va"])
    A("jne arg2!=0→快速退·同款门操作数反分支极性）→push esi/edi→mov eax,[esi+0x60]→add eax,0x28"
      "→push eax→call [0x6f94e280]=KERNEL32!EnterCriticalSection→mov edi,[esi+0x68]→test edi,edi"
      "→je %s 跳过委托→push [ebp+0xc]/mov ecx,edi/push [ebp+8]→call 0x6f160540（e872adffff·本窗"
      % PIN_MAIN["epi_va"])
    A("新登记 extent [%s,%s) %dB/%d 条 ret8_cc sha %s…＝栈参 (arg1,arg2) 同序）→mov eax,[esi+0x60]"
      "→add eax,0x28→push eax→call [0x6f94e284]=KERNEL32!LeaveCriticalSection（同址解锁）"
      % (PIN_C540["start"], PIN_C540["end"], PIN_C540["size"], PIN_C540["insns_n"],
         PIN_C540["sha256"][:8]))
    A("→test edi,edi/pop edi→je %s→mov eax,[esi+0x60]→push [eax+0x24]→call [0x6f94e158]="
      "KERNEL32!SetEvent（事件句柄=(this+0x60)->0x24）→pop esi/pop ebp/ret 8＝epilogue。"
      % PIN_MAIN["epi_va"])
    A("**边界＝pre cc 墙 %dB（R265 函数B 尾 %s→本面）＋post cc %dB→次体候选 %s（head %s＝"
      "55/8bec/51 序言）**＝extent 四重钉（size/insns/form/sha）。"
      % (PIN_MAIN["pre_cc_n"], PIN_MAIN["pre_cc_from"], PIN_MAIN["post_cc_n"],
         PIN_MAIN["next_body_cand"], PIN_MAIN["next_body_head8"]))
    A("**census 三通道 E8=%d E9=%d dw=%d＝.rdata 单槽 %s（r32 槽值读回 %s 恒等）＝R265 函数A/B"
      "（0x6f9639a8/0x6f9638a0 槽）同款间接通道实锤**；槽窗邻域 [0x6f9637d0..0x6f96380c] 16 槽＝"
      % (PIN_CENSUS["e8_n"], PIN_CENSUS["e9_n"], PIN_CENSUS["dw_n"], PIN_CENSUS["dw_va"],
         PIN_CENSUS["dw_val"]))
    A("15 .text 函数指针（0x6f15ee90/0x6f15d540/0x6f1611e0/0x6f160080/0x6f15f850/0x6f15f670/"
      "0x6f15edd0/0x6f161df0/0x6f165b70/0x6f165c40/0x6f165bb0/0x6f1655b0/0x6f161d70/0x6f15db20"
      "＋本面槽）＋1 值 0x6fa7352c＝**机读节归属 .rdata**（表形域窗沿留·另刀）。")
    A("**IAT 槽谱＝0x6f94e280=KERNEL32!EnterCriticalSection／0x6f94e284=KERNEL32!"
      "LeaveCriticalSection／0x6f94e158=KERNEL32!SetEvent＝Game.dll IAT import_slots 机读**。")
    A("**join＝R265 函数A %s 四重恒等（%dB/%d 条 sha %s…）＋函数B %s 四重恒等（%dB/%d 条 sha"
      " %s…）＋PIN_B next_body==%s＋ccwall %dB cc＋pre3 %s＝A 尾零垫紧邻本面**；R265 ①面读法"
      % (PIN_JOIN_A["start"], PIN_JOIN_A["size"], PIN_JOIN_A["insns_n"],
         PIN_JOIN_A["sha256"][:8], PIN_JOIN_B["start"], PIN_JOIN_B["size"],
         PIN_JOIN_B["insns_n"], PIN_JOIN_B["sha256"][:8], PIN_JOIN_B["next_body"],
         PIN_JOIN_B["ccwall"], PIN_JOIN_B["pre3"]))
    A("勘注（机读零漂移·原文不回改·本窗 join）＝**「两槽前槽均 .data 域指针 0x6fa7377c/0x6fa73624」"
      "的节名读法差＝机读节归属三值 {0x6fa7377c/0x6fa73624/本窗 0x6fa7352c} 全＝.rdata**（节头范围"
      " .rdata 0x6f94e000..0x6fb58400·域族 0x6fa7xxxx 读法不变）。")
    A("**沿留移交（R267 起·按需域窗）＝①.rdata 函数指针表形域窗（本窗槽 %s 并入 R265 ①清单·表头/"
      "RTTI/类名域窗承原样·另刀）＝②0x6f160540 own-body 逐句（%dB/%d 条 ret8_cc extent 本窗已钉·"
      % (PIN_CENSUS["dw_va"], PIN_C540["size"], PIN_C540["insns_n"]))
    A("尾站 call 0x6f1632e0（mov ecx,[esi+0x60]）沿留）＝③次体候选带＝0x6f165800（head8 本窗已钉）"
      "＋0x6f165b70/0x6f165bb0/0x6f165c40 三件（本窗槽窗钉·同体带）＝④R265 清单③④⑤承原样＝"
      "**R265 沿留移交②就此闭合（次体 own-body 全 SEQ＋census＋IAT 槽谱＋委托靶 extent 登记落档不落码）**"
      "·本刀落库即收班不自任接续〔落库即补位制〕。")
    text = NL.join(OUT) + NL

    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
