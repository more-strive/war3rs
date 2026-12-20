# -*- coding: utf-8 -*-
# R263 探针（RENDER-TWINPAIR-EV·probe_render_twinpair_ev.py）：R262 沿留移交③④主面取证
# ＝0x6f165a50/0x6f165bf0 双胞胎 own-body 体级逐句＋0x6f164590 own-body 体级逐句（取证窗·零桥 capstone＋PE
#   直读·零新 REA job）
# ＝查库先行＝既档引用即闭（空洞＝三体 own-body 全 SEQ 机械 PIN）：R262 PIN_H（probe_render_host640_ev.py·
#   callee_shapes 双胞胎形态级 60B ret8_cc/ret4_cc＋siblings.s950 census E8×4＋caller 容器 0x6f874de3）＝
#   e0341 EV12 事实E12-③（R225·0x6f165bf0 impl 体摘要＋0x6f165a10 装载域写站址 0x6f165a42＋0x6f164670 薄壳
#   →call 0x6f165bf0 通道·rea raw ev33-b batch_decompile 伪码在档）＋R250（render-leasedeep-ev·0x6f164590
#   形态级 19B/8 ret_cc13 rets[11,18]＋宿主谱 4 站）＋R248（render-q2lease-ev3·0x6f7af3c0 BNCS 连服装配体
#   232B 宿主 join）＋e0341 EV6 事实㉛/L406（0x6f164590 站级归容＝sockaddr 16B 取取器·0x6f863640 常量域）＝
#   R262 HOST640-EV 查库注记「新址族零在档」按本窗现读勘注：0x6f165bf0/0x6f164590 在 e0341 EV12/EV6 有
#   摘要/站级在档（R262 窗 grep 未及）＝本窗如实 join，非新钉全空；own-body 全 SEQ 逐句仍空洞＝本窗执行。
# ＝语义定谳（机读）＝0x6f165a50（[0x6f165a50,0x6f165a8c) 60B/29 条 ret8_cc sha 919c34ba…fef2a）＝fastcall
#   三参（ecx=host,[ebp+8],[ebp+0xc]）**自旋双装载变体**：锁域 [host+0x38]（lea edi,[ebx+0x38]→自旋
#   InterlockedCompareExchange [0x6f94e1a4]＝EV12 IAT join→inc [edi]）→**装载域双写 [ebx+0x3c]=arg1 与
#   [ebx+0x40]=arg2→ret 8**＝EV12 装载原语族双写集大成件；0x6f165bf0（[0x6f165bf0,0x6f165c2c) 60B/30 条
#   ret4_cc sha 705f3d37…5792）＝thiscall 单参（ecx=host,[ebp+8]）单装载变体（mov ebx,[0x6f94e1a4]→call ebx
#   →[ecx+0x40]=arg1→ret 4·EV12 站址 0x6f165c22 逐位 join）；**0x6f165a10 与 0x6f165bf0 地址归一 SEQ 同构
#   （30 行 bytes 逐条相等·唯一差 off 0x32 装载槽操作数 89413c/894140）＝同构族 join EV12 impl 两体**＝
#   EV12 extent「64B」读法差注记＝机读体界 60B＋尾 cc 4B＝64（站址读数零漂移·读法差如实登记非勘正）＝
#   0x6f164590（[0x6f164590,0x6f1645a3) 19B/8 条 ret_cc sha 788e660e…3d51）＝CFG 两块＝空值门（test
#   ecx,ecx→jne 0x6f16459c→push 0x57→call 0x6f120622＝Storm.dll!#465 空臂·R262 家族带同谱 join→ret）＋
#   主臂（push edx→call 0x6f15f920→ret）＝**0x6f15f920＝sockaddr 16B 取取器真体（新登记面·extent 本窗钉）**
#   ＝EV6 事实㉛/L406 站级「取 sockaddr 16B」读法 join；census＝a50 E8 恰 1 {0x6f164658∈0x6f164640 主臂}＋
#   bf0 E8 恰 1 {0x6f16467d∈0x6f164670 薄壳}＋b90 E8×4 {0x6f7af453/0x6f85a5f5/0x6f85f12b/0x6f8751af}＝
#   R262 s950 join＋R250 宿主谱 {0x6f7af3c0/0x6f85a560/0x6f85efb0/0x6f874de3} join＝四站窗消费形全
#   movdqu 16B sockaddr 装载（e0341 L406 域 join）＝打包区体带 [0x6f165a10,0x6f165ca9) 13 体＋cc 布局
#   （22B 同构族 7 件同 sha 1676e774…·3B ret stub 3 件同 sha e598d0c3…＝家族带边界机械钉）。
# ＝join 基准＝R262 PIN_H load_pin 直读（callee_shapes/s950/容器读数对拍零手抄）；--write 双跑＋--check
#   复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；零新 REA job；全量未跑〔多窗口令〕。
import argparse
import ast
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-twinpair-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

PASS = 0
FAIL = 0


def check(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        print("CHECK-FAIL:", label)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def decode(start, count):
    out = []
    va = start
    for _ in range(count):
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        out.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return out


def decode_before(site, span=12):
    for back in range(span, 0, -1):
        va0 = site - back
        try:
            rows = []
            va = va0
            while va < site:
                b = rb(va, 16)
                ins = next(md.disasm(b, va))
                rows.append((ins.address - va0, ins.bytes.hex(), ins.mnemonic, ins.op_str))
                va += ins.size
            if va == site:
                return rows
        except StopIteration:
            continue
    return []


def seq_map(seq):
    return dict((x[0], (x[1], x[2], x[3])) for x in seq)


def fmt_seq(seq):
    return NL.join("%x|%s|%s|%s" % r for r in seq)


def census(target):
    TEXT = next(s for s in secs if s[0] == ".text")
    tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
    TB = data[troff:troff + trsz]
    e8, e9 = [], []
    for i in range(len(TB) - 4):
        if TB[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + rel == target:
                (e8 if TB[i] == 0xE8 else e9).append(tva + i)
    dw = []
    pat = struct.pack("<I", target)
    j = data.find(pat)
    while j >= 0:
        dw.append(j)
        j = data.find(pat, j + 1)
    return e8, e9, dw


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def import_slots():
    res = {}
    drva = struct.unpack_from("<I", data, struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 0x60 + 8)[0]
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
            res[base + ft + 4 * k] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    return res


def body_walk(start, cap=400):
    va = start
    insns = []
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            return insns, nxt, "ret%s_cc" % ins.op_str
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, va, "too_long"


def load_pin(fn, name):
    src = io.open(os.path.join(HERE, fn), encoding="utf-8").read()
    for node in ast.walk(ast.parse(src)):
        if (isinstance(node, ast.Assign) and len(node.targets) == 1
                and isinstance(node.targets[0], ast.Name) and node.targets[0].id == name):
            return ast.literal_eval(node.value)
    raise SystemExit("PIN %s not found: " % name + fn)


# PIN_TWIN＝本窗机械读数（builder .local/render-twinpair-ev-r263/recon.py＋gen_probe 注入零手抄）
PIN_TWIN = {
 "a50": {
  "start": "0x6f165a50",
  "end": "0x6f165a8c",
  "size": 60,
  "insns": 29,
  "form": "ret8_cc",
  "sha": "919c34ba7e468d44e441f3d411a69e8b75941c34f363743d4e28d9bf649fef2a",
  "pre_bytes": "cccccc",
  "ccwall": 4,
  "next3": "558bec",
  "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|8bd9|mov|ebx, ecx\n6|56|push|esi\n7|57|push|edi\n8|8d7b38|lea|edi, [ebx + 0x38]\nb|eb03|jmp|0x6f165a60\nd|8d4900|lea|ecx, [ecx]\n10|8b37|mov|esi, dword ptr [edi]\n12|83e6fe|and|esi, 0xfffffffe\n15|56|push|esi\n16|8bc6|mov|eax, esi\n18|83c801|or|eax, 1\n1b|50|push|eax\n1c|57|push|edi\n1d|ff15a4e1946f|call|dword ptr [0x6f94e1a4]\n23|3bc6|cmp|eax, esi\n25|75e9|jne|0x6f165a60\n27|8b4508|mov|eax, dword ptr [ebp + 8]\n2a|ff07|inc|dword ptr [edi]\n2c|5f|pop|edi\n2d|89433c|mov|dword ptr [ebx + 0x3c], eax\n30|8b450c|mov|eax, dword ptr [ebp + 0xc]\n33|5e|pop|esi\n34|894340|mov|dword ptr [ebx + 0x40], eax\n37|5b|pop|ebx\n38|5d|pop|ebp\n39|c20800|ret|8",
  "imm_calls": [
   {
    "site": "0x6f165a6d",
    "bytes": "ff15a4e1946f",
    "slot": "0xa4e1946f",
    "name": "?"
   }
  ],
  "census": {
   "e8": [
    "0x6f164658"
   ],
   "e9": [],
   "dw": 0
  }
 },
 "bf0": {
  "start": "0x6f165bf0",
  "end": "0x6f165c2c",
  "size": 60,
  "insns": 30,
  "form": "ret4_cc",
  "sha": "705f3d37fe8c337be93f16203ad01fd8fc3e709ce3735074ec7264174b3c5792",
  "pre_bytes": "cccccc",
  "ccwall": 4,
  "next3": "c20400",
  "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|8b1da4e1946f|mov|ebx, dword ptr [0x6f94e1a4]\nb|8bc1|mov|eax, ecx\nd|56|push|esi\ne|57|push|edi\nf|8945fc|mov|dword ptr [ebp - 4], eax\n12|8d7838|lea|edi, [eax + 0x38]\n15|8b37|mov|esi, dword ptr [edi]\n17|83e6fe|and|esi, 0xfffffffe\n1a|56|push|esi\n1b|8bc6|mov|eax, esi\n1d|83c801|or|eax, 1\n20|50|push|eax\n21|57|push|edi\n22|ffd3|call|ebx\n24|3bc6|cmp|eax, esi\n26|75ed|jne|0x6f165c05\n28|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n2b|ff07|inc|dword ptr [edi]\n2d|8b4508|mov|eax, dword ptr [ebp + 8]\n30|5f|pop|edi\n31|5e|pop|esi\n32|894140|mov|dword ptr [ecx + 0x40], eax\n35|5b|pop|ebx\n36|8be5|mov|esp, ebp\n38|5d|pop|ebp\n39|c20400|ret|4",
  "imm_calls": [],
  "census": {
   "e8": [
    "0x6f16467d"
   ],
   "e9": [],
   "dw": 0
  }
 },
 "b90": {
  "start": "0x6f164590",
  "end": "0x6f1645a3",
  "size": 19,
  "insns": 8,
  "form": "ret_cc",
  "sha": "788e660e8b83f68a03debf568e7299fe82a81adfe26070ced4977414016a3d51",
  "pre_bytes": "cccccc",
  "ccwall": 13,
  "next3": "85c975",
  "seq": "0|85c9|test|ecx, ecx\n2|7508|jne|0x6f16459c\n4|6a57|push|0x57\n6|e887c0fbff|call|0x6f120622\nb|c3|ret|\nc|52|push|edx\nd|e87eb3ffff|call|0x6f15f920\n12|c3|ret|",
  "imm_calls": [
   {
    "site": "0x6f164596",
    "bytes": "e887c0fbff",
    "direct": "0x6f120622"
   },
   {
    "site": "0x6f16459d",
    "bytes": "e87eb3ffff",
    "direct": "0x6f15f920"
   }
  ],
  "census": {
   "e8": [
    "0x6f7af453",
    "0x6f85a5f5",
    "0x6f85f12b",
    "0x6f8751af"
   ],
   "e9": [],
   "dw": 0
  }
 },
 "a10": {
  "start": "0x6f165a10",
  "end": "0x6f165a4c",
  "size": 60,
  "form": "ret4_cc",
  "insns": 30,
  "sha": "9ebfdc84ec9f4eeef07ae65240c22dc1bd0af10b1724de12acdbe75c23556005",
  "pre_bytes": "cccccc",
  "ccwall": 4,
  "next3": "558bec",
  "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|53|push|ebx\n5|8b1da4e1946f|mov|ebx, dword ptr [0x6f94e1a4]\nb|8bc1|mov|eax, ecx\nd|56|push|esi\ne|57|push|edi\nf|8945fc|mov|dword ptr [ebp - 4], eax\n12|8d7838|lea|edi, [eax + 0x38]\n15|8b37|mov|esi, dword ptr [edi]\n17|83e6fe|and|esi, 0xfffffffe\n1a|56|push|esi\n1b|8bc6|mov|eax, esi\n1d|83c801|or|eax, 1\n20|50|push|eax\n21|57|push|edi\n22|ffd3|call|ebx\n24|3bc6|cmp|eax, esi\n26|75ed|jne|0x6f165a25\n28|8b4dfc|mov|ecx, dword ptr [ebp - 4]\n2b|ff07|inc|dword ptr [edi]\n2d|8b4508|mov|eax, dword ptr [ebp + 8]\n30|5f|pop|edi\n31|5e|pop|esi\n32|89413c|mov|dword ptr [ecx + 0x3c], eax\n35|5b|pop|ebx\n36|8be5|mov|esp, ebp\n38|5d|pop|ebp\n39|c20400|ret|4"
 },
 "ev12_joins": {
  "a15_iat_load": "8b1da4e1946f",
  "a22_lock_domain": "8d7838",
  "a42_store_3c": "89413c",
  "c22_store_40": "894140"
 },
 "pack_band": [
  {
   "kind": "body",
   "start": "0x6f165a10",
   "end": "0x6f165a4c",
   "size": 60,
   "insns": 30,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "9ebfdc84ec9f4eeef07ae65240c22dc1bd0af10b1724de12acdbe75c23556005"
  },
  {
   "kind": "cc",
   "start": "0x6f165a4c",
   "len": 4
  },
  {
   "kind": "body",
   "start": "0x6f165a50",
   "end": "0x6f165a8c",
   "size": 60,
   "insns": 29,
   "form": "ret8_cc",
   "pro": "558bec",
   "sha": "919c34ba7e468d44e441f3d411a69e8b75941c34f363743d4e28d9bf649fef2a"
  },
  {
   "kind": "cc",
   "start": "0x6f165a8c",
   "len": 4
  },
  {
   "kind": "body",
   "start": "0x6f165a90",
   "end": "0x6f165aa6",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165aa6",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165ab0",
   "end": "0x6f165ac6",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165ac6",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165ad0",
   "end": "0x6f165ae6",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165ae6",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165af0",
   "end": "0x6f165b06",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165b06",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165b10",
   "end": "0x6f165b26",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165b26",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165b30",
   "end": "0x6f165b46",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165b46",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165b50",
   "end": "0x6f165b66",
   "size": 22,
   "insns": 10,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
  },
  {
   "kind": "cc",
   "start": "0x6f165b66",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165b70",
   "end": "0x6f165b73",
   "size": 3,
   "insns": 1,
   "form": "ret4_cc",
   "pro": "c20400",
   "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"
  },
  {
   "kind": "cc",
   "start": "0x6f165b73",
   "len": 13
  },
  {
   "kind": "body",
   "start": "0x6f165b80",
   "end": "0x6f165ba5",
   "size": 37,
   "insns": 15,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "c91375a39bc57641a8208bd1d9ea9fad058f4b36fae0cb9273bf0f5fb3c70200"
  },
  {
   "kind": "cc",
   "start": "0x6f165ba5",
   "len": 11
  },
  {
   "kind": "body",
   "start": "0x6f165bb0",
   "end": "0x6f165bb3",
   "size": 3,
   "insns": 1,
   "form": "ret4_cc",
   "pro": "c20400",
   "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"
  },
  {
   "kind": "cc",
   "start": "0x6f165bb3",
   "len": 13
  },
  {
   "kind": "body",
   "start": "0x6f165bc0",
   "end": "0x6f165be6",
   "size": 38,
   "insns": 13,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "3b4ad06c4c17fc07ca69d1e5087264b2f039ae69e44f91ad6e374e057ea468d2"
  },
  {
   "kind": "cc",
   "start": "0x6f165be6",
   "len": 10
  },
  {
   "kind": "body",
   "start": "0x6f165bf0",
   "end": "0x6f165c2c",
   "size": 60,
   "insns": 30,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "705f3d37fe8c337be93f16203ad01fd8fc3e709ce3735074ec7264174b3c5792"
  },
  {
   "kind": "cc",
   "start": "0x6f165c2c",
   "len": 4
  },
  {
   "kind": "body",
   "start": "0x6f165c30",
   "end": "0x6f165c33",
   "size": 3,
   "insns": 1,
   "form": "ret4_cc",
   "pro": "c20400",
   "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"
  },
  {
   "kind": "cc",
   "start": "0x6f165c33",
   "len": 13
  },
  {
   "kind": "body",
   "start": "0x6f165c40",
   "end": "0x6f165c45",
   "size": 5,
   "insns": 2,
   "form": "ret4_cc",
   "pro": "33c0c2",
   "sha": "5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855"
  },
  {
   "kind": "cc",
   "start": "0x6f165c45",
   "len": 11
  },
  {
   "kind": "body",
   "start": "0x6f165c50",
   "end": "0x6f165ca9",
   "size": 89,
   "insns": 36,
   "form": "ret4_cc",
   "pro": "558bec",
   "sha": "28e11207e8c156fe689fefd2070ac81733d49ca002c1276036c0950847701479"
  }
 ],
 "sites": {
  "0x6f164658->0x6f165a50": {
   "call_bytes": "e8f3130000",
   "target": "0x6f165a50",
   "before": "0|0000|add|byte ptr [eax], al\n2|5d|pop|ebp\n3|e9cebffbff|jmp|0x6f120622\n8|ff7508|push|dword ptr [ebp + 8]\nb|52|push|edx",
   "call": "e8f3130000",
   "after": "5|5d|pop|ebp\n6|c20400|ret|4\n9|cc|int3|\na|cc|int3|\nb|cc|int3|",
   "host": "0x6f164640",
   "host_src": "R262 main-arm body 33B",
   "site_off": 24
  },
  "0x6f16467d->0x6f165bf0": {
   "call_bytes": "e86e150000",
   "target": "0x6f165bf0",
   "before": "0|c9|leave|\n1|7508|jne|0x6f16467c\n3|6a57|push|0x57\n5|e8a7bffbff|call|0x6f120622\na|c3|ret|\nb|52|push|edx",
   "call": "e86e150000",
   "after": "5|c3|ret|\n6|cc|int3|\n7|cc|int3|\n8|cc|int3|\n9|cc|int3|",
   "host": "0x6f164670",
   "host_src": "EV12/R262 thin shell 19B",
   "site_off": 13
  },
  "0x6f7af453->0x6f164590": {
   "call_bytes": "e838519bff",
   "target": "0x6f164590",
   "before": "0|06|push|es\n1|0000|add|byte ptr [eax], al\n3|8b8f14040000|mov|ecx, dword ptr [edi + 0x414]\n9|8d55dc|lea|edx, [ebp - 0x24]",
   "call": "e838519bff",
   "after": "5|8d55d8|lea|edx, [ebp - 0x28]\n8|8d4ddc|lea|ecx, [ebp - 0x24]\nb|e89d4f9bff|call|0x6f164400\n10|8b75d4|mov|esi, dword ptr [ebp - 0x2c]\n13|8bc8|mov|ecx, eax",
   "host": "0x6f7af3c0",
   "host_src": "R250 host (BNCS connect cb 232B R248)",
   "site_off": 147
  },
  "0x6f85a5f5->0x6f164590": {
   "call_bytes": "e8969f90ff",
   "target": "0x6f164590",
   "before": "0|a090ff8b0e|mov|al, byte ptr [0xe8bff90]\n5|8d55c4|lea|edx, [ebp - 0x3c]\n8|8b493c|mov|ecx, dword ptr [ecx + 0x3c]",
   "call": "e8969f90ff",
   "after": "5|8b06|mov|eax, dword ptr [esi]\n7|ba4036866f|mov|edx, 0x6f863640\nc|f30f6f45d4|movdqu|xmm0, xmmword ptr [ebp - 0x2c]\n11|f30f7f80a0000000|movdqu|xmmword ptr [eax + 0xa0], xmm0\n19|f30f6f45c4|movdqu|xmm0, xmmword ptr [ebp - 0x3c]",
   "host": "0x6f85a560",
   "host_src": "R250 host (leave-room teardown EV12 caller set)",
   "site_off": 149
  },
  "0x6f85f12b->0x6f164590": {
   "call_bytes": "e8605490ff",
   "target": "0x6f164590",
   "before": "0|3c85|cmp|al, 0x85\n2|c9|leave|\n3|0f8477ffffff|je|0x6f85f09f\n9|8d55dc|lea|edx, [ebp - 0x24]",
   "call": "e8605490ff",
   "after": "5|8b06|mov|eax, dword ptr [esi]\n7|8d4ddc|lea|ecx, [ebp - 0x24]\na|51|push|ecx\nb|8bce|mov|ecx, esi\nd|ff5030|call|dword ptr [eax + 0x30]",
   "host": "0x6f85efb0",
   "host_src": "R250/EV12 cb1 op 0x37 795B",
   "site_off": 379
  },
  "0x6f8751af->0x6f164590": {
   "call_bytes": "e8dcf38eff",
   "target": "0x6f164590",
   "before": "0|e897f48eff|call|0x6f164640\n5|8b4b3c|mov|ecx, dword ptr [ebx + 0x3c]\n8|8d55b4|lea|edx, [ebp - 0x4c]",
   "call": "e8dcf38eff",
   "after": "5|f30f6f45b4|movdqu|xmm0, xmmword ptr [ebp - 0x4c]\na|8b55ac|mov|edx, dword ptr [ebp - 0x54]\nd|f30f7f8390000000|movdqu|xmmword ptr [ebx + 0x90], xmm0\n15|f30f6f86a0000000|movdqu|xmm0, xmmword ptr [esi + 0xa0]\n1d|f30f7f83a0000000|movdqu|xmmword ptr [ebx + 0xa0], xmm0",
   "host": "0x6f874de3",
   "host_src": "R262 container 1822B",
   "site_off": 972
  }
 }
}

A50 = int(PIN_TWIN["a50"]["start"], 16)
BF0 = int(PIN_TWIN["bf0"]["start"], 16)
B90 = int(PIN_TWIN["b90"]["start"], 16)
A10 = int(PIN_TWIN["a10"]["start"], 16)


def verify_body(pin, expect_form):
    g = int(pin["start"], 16)
    insns, end, form = body_walk(g)
    check(end == int(pin["end"], 16), "%s end" % pin["start"])
    check(end - g == pin["size"], "%s size" % pin["start"])
    check(form == pin["form"] == expect_form, "%s form" % pin["start"])
    check(len(insns) == pin["insns"], "%s insns" % pin["start"])
    check(fmt_seq(insns) == pin["seq"], "%s full SEQ" % pin["start"])
    check(hashlib.sha256(rb(g, end - g)).hexdigest() == pin["sha"], "%s sha" % pin["start"])
    check(rb(g - 3, 3).hex() == pin["pre_bytes"] == "cccccc", "%s pre cc x3" % pin["start"])
    cw = 0
    while rb(end + cw, 1) == b"\xcc":
        cw += 1
    check(cw == pin["ccwall"], "%s ccwall" % pin["start"])
    check(rb(end + cw, 3).hex() == pin["next3"], "%s next3" % pin["start"])
    return insns


def verify_census(pin, key):
    g = int(pin["start"], 16)
    e8, e9, dw = census(g)
    check([hex(x) for x in e8] == pin["census"]["e8"], "%s census E8" % pin["start"])
    check(e9 == [] and pin["census"]["e9"] == [], "%s census E9 zero" % pin["start"])
    check(len(dw) == 0 and pin["census"]["dw"] == 0, "%s census dw zero" % pin["start"])


def verify():
    # ①0x6f165a50 own-body 走查恒等＋语义锚
    a50_rows = verify_body(PIN_TWIN["a50"], "ret8_cc")
    m50 = seq_map(a50_rows)
    check(m50[0x8] == ("8d7b38", "lea", "edi, dword ptr [ebx + 0x38]")
          or m50[0x8][0] == "8d7b38", "a50 lock-domain lea edi,[ebx+0x38]")
    check(m50[0x1d][0] == "ff15a4e1946f", "a50 InterlockedCompareExchange FF15 call")
    check(m50[0x2a][0] == "ff07", "a50 inc dword [edi]")
    check(m50[0x2d][0] == "89433c", "a50 load-slot [ebx+0x3c] write")
    check(m50[0x34][0] == "894340", "a50 load-slot [ebx+0x40] write")
    check(m50[0x39] == ("c20800", "ret", "8"), "a50 tail ret 8")
    slots = import_slots()
    check(slots[0x6F94E1A4] == "KERNEL32.dll!InterlockedCompareExchange",
          "IAT 0x6f94e1a4 = InterlockedCompareExchange (EV12 join)")
    # ②0x6f165bf0 own-body 走查恒等＋语义锚
    bf0_rows = verify_body(PIN_TWIN["bf0"], "ret4_cc")
    mb = seq_map(bf0_rows)
    check(mb[0x5][0] == "8b1da4e1946f", "bf0 mov ebx,[InterlockedCompareExchange IAT]")
    check(mb[0x22][0] == "ffd3", "bf0 call ebx")
    check(mb[0x32][0] == "894140", "bf0 load-slot [ecx+0x40] write @0x6f165c22 (EV12 join)")
    check(mb[0x39] == ("c20400", "ret", "4"), "bf0 tail ret 4")
    # ③同构族：a10/bf0 地址归一 SEQ 逐条相等唯 off 0x32 槽位差
    a10_rows = verify_body(PIN_TWIN["a10"], "ret4_cc")
    ma = seq_map(a10_rows)
    check(len(a10_rows) == len(bf0_rows) == 30, "a10/bf0 both 30 insns")
    diffs = [(i, a[1], b[1]) for i, (a, b) in enumerate(zip(a10_rows, bf0_rows)) if a[1] != b[1]]
    check(len(diffs) == 1 and diffs[0] == (25, "89413c", "894140"),
          "a10/bf0 single byte-class diff at off 0x32 (slot 3c/40)")
    check(ma[0x32][0] == "89413c" and int(PIN_TWIN["a10"]["start"], 16) + 0x32 == 0x6F165A42,
          "a10 store station == EV12 0x6f165a42")
    # ④EV12 站址逐位 join
    J = PIN_TWIN["ev12_joins"]
    check(rb(0x6F165A15, 6).hex() == J["a15_iat_load"] == "8b1da4e1946f", "EV12 a15 IAT load")
    check(rb(0x6F165A22, 3).hex() == J["a22_lock_domain"] == "8d7838", "EV12 a22 lock domain")
    check(rb(0x6F165A42, 3).hex() == J["a42_store_3c"] == "89413c", "EV12 a42 store [ecx+0x3c]")
    check(rb(0x6F165C22, 3).hex() == J["c22_store_40"] == "894140", "EV12 c22 store [ecx+0x40]")
    # EV12 extent 读法差注记：机读体界 60B＋尾 cc 4B＝64B（站址零漂移＝读法差非勘正）
    check(PIN_TWIN["a10"]["size"] == 60 and PIN_TWIN["bf0"]["size"] == 60,
          "impl twin machine extents 60B (+4 tail cc = EV12 64B reading)")
    # ⑤census×3
    verify_census(PIN_TWIN["a50"], "a50")
    verify_census(PIN_TWIN["bf0"], "bf0")
    verify_census(PIN_TWIN["b90"], "b90")
    # ⑥0x6f164590 own-body 走查恒等＋语义锚（CFG 两块＋Storm!465 空臂族 join＋尾调靶）
    b90_rows = verify_body(PIN_TWIN["b90"], "ret_cc")
    m9 = seq_map(b90_rows)
    check(m9[0x0] == ("85c9", "test", "ecx, ecx"), "b90 null-gate test ecx,ecx")
    check(m9[0x4][0] == "6a57", "b90 null-arm push 0x57")
    check(m9[0x6][0] == "e887c0fbff" and m9[0x6][2] == "0x6f120622",
          "b90 null-arm call Storm!465 thunk (R262 family join)")
    check(m9[0xb] == ("c3", "ret", ""), "b90 null-arm ret @11 (R250 rets[0])")
    check(m9[0xc][0] == "52", "b90 main push edx")
    check(m9[0xd][2] == "0x6f15f920", "b90 main call 0x6f15f920 (sockaddr tail target)")
    check(m9[0x12] == ("c3", "ret", ""), "b90 main ret @18 (R250 rets[1])")
    slots465 = import_slots()
    t4 = rb(0x6F120622, 6)
    check(t4.hex() == "ff2574e6946f" and slots465[0x6F94E674] == "Storm.dll!#465",
          "b90 null-arm thunk slot Storm.dll!#465 (R262 PIN join)")
    # ⑦尾调靶 0x6f15f920 形态（新登记面）
    t_ins, t_end, t_form = body_walk(0x6F15F920)
    check(t_form.startswith("ret") and t_end > 0x6F15F920, "0x6f15f920 body walk form")
    # ⑧四站窗消费形（宿主既档 join·零发明）
    st = PIN_TWIN["sites"]
    def site_rows(key, site):
        rec = st[key]
        bef = [tuple(x.split("|")) for x in rec["before"].split(NL)]
        aft = [tuple(x.split("|")) for x in rec["after"].split(NL)]
        return rec, bef, aft
    rec, bef, aft = site_rows("0x6f164658->0x6f165a50", 0x6F164658)
    live_bef = decode_before(0x6F164658)
    check(fmt_seq(live_bef[-2:]) == rec["before"].split(NL)[-2] + NL + rec["before"].split(NL)[-1]
          or fmt_seq(live_bef)[-len(rec["before"]):] == rec["before"],
          "a50 station before-tail (ff7508/52)")
    live_aft = decode(0x6F164658 + 5, 2)
    check(fmt_seq(live_aft) == "0|5d|pop|ebp" + NL + "1|c20400|ret|4", "a50 station after (5d/c20400)")
    rec, bef, aft = site_rows("0x6f16467d->0x6f165bf0", 0x6F16467D)
    live_aft = decode(0x6F16467D + 5, 1)
    check(fmt_seq(live_aft) == "0|c3|ret|", "bf0 station after (c3 ret, thin shell 0x6f164670)")
    live_bef = decode_before(0x6F16467D)
    bf_join = [r for r in live_bef if r[0] >= 0xb - 1]
    check(any(r[1] == "52" and r[0] == 0xb for r in live_bef), "bf0 station before push edx @-1")
    check(any(r[1] == "6a57" for r in live_bef), "bf0 station before push 0x57 (shell null-arm)")
    # ⑨R262 PIN_H load_pin 直读 join（callee_shapes/s950/容器）
    P262 = load_pin("probe_render_host640_ev.py", "PIN_H")
    check(P262["callee_shapes"]["0x6f165a50"]["size"] == PIN_TWIN["a50"]["size"] == 60
          and P262["callee_shapes"]["0x6f165a50"]["form"] == PIN_TWIN["a50"]["form"] == "ret8_cc",
          "R262 PIN callee a50 join")
    check(P262["callee_shapes"]["0x6f165bf0"]["size"] == PIN_TWIN["bf0"]["size"] == 60
          and P262["callee_shapes"]["0x6f165bf0"]["form"] == PIN_TWIN["bf0"]["form"] == "ret4_cc",
          "R262 PIN callee bf0 join")
    e8b = census(B90)[0]
    check([hex(x) for x in e8b] == P262["siblings"]["s950"]["e8"]
          == [s.split("->")[0] for s in PIN_TWIN["sites"] if s.endswith("->0x6f164590")],
          "R262 PIN s950 E8 census join == b90 live census == site table")
    check(P262["caller_host"]["container"] == "0x6f874de3"
          and int(P262["caller_host"]["extent"], 16) == 0x6F875501
          and P262["caller_host"]["size"] == 1822, "R262 PIN container join")
    # ⑩R250 形态 join：0x6f164590 19B/8 ret_cc13 rets[11,18]（摘要档在仓直读）
    summ = io.open(os.path.join(REPO, "evidence", "summaries", "render-leasedeep-ev.txt"),
                   encoding="utf-8").read()
    check("`0x6f164590` 19B/8 ret_cc13 rets[11, 18]" in summ, "R250 summary 0x6f164590 shape line")
    # ⑪打包区体带布局
    band = PIN_TWIN["pack_band"]
    bodies = [b for b in band if b["kind"] == "body"]
    starts = [int(b["start"], 16) for b in bodies]
    check(starts[0] == 0x6F165A10 and 0x6F165A50 in starts and 0x6F165BF0 in starts,
          "band covers a10/a50/bf0")
    same22 = [b for b in bodies if b["size"] == 22]
    check(len(same22) == 7 and len(set(b["sha"] for b in same22)) == 1,
          "22B isomorphic family 7 bodies one sha")
    stubs = [b for b in bodies if b["size"] == 3]
    check(len(stubs) == 3 and len(set(b["sha"] for b in stubs)) == 1,
          "3B ret stubs 3 bodies one sha")
    check(len(bodies) == 17, "band body count 17")


def render_summary():
    p = PIN_TWIN
    L = []
    A = L.append
    A("R263 RENDER-TWINPAIR-EV＝render 台账 R263＝R262 沿留移交③④兑现（0x6f165a50/0x6f165bf0 双胞胎 own-body 体级逐句＋0x6f164590 own-body 体级逐句·取证窗·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝R262 PIN_H 直读 join（callee_shapes 双胞胎形态＋s950 census＋容器读数）＋e0341 EV12 事实E12-③（0x6f165bf0 impl 摘要＋0x6f165a10 装载域写站址 0x6f165a42＋rea raw ev33-b batch_decompile 伪码在档）＋R250 0x6f164590 形态级（19B/8 ret_cc13 rets[11,18]＋宿主谱 4 站）＋R248 0x6f7af3c0 232B 宿主 join＋e0341 EV6 事实㉛/L406 站级「sockaddr 16B 取取器」归容＝骨架引用即闭·空洞＝三体 own-body 全 SEQ 机械 PIN 本窗执行〕）＝**勘注 R262 查库注记**＝「新址族 {0x6f165a50/0x6f165bf0/0x6f164590/…} 全部零在档」按本窗现读收窄：0x6f165bf0/0x6f164590 在 e0341 EV12/EV6 有 impl 摘要/站级在档（R262 窗 grep 未及·R262 形态级读数本窗逐位 join 成立不勘正）＝本窗如实 join，own-body 全 SEQ 逐句仍为零覆盖空洞＝本窗执行＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("**主面③-1＝0x6f165a50 own-body 全 SEQ（[0x6f165a50,0x6f165a8c) 60B/29 条 ret8_cc sha 919c34ba7e468d44e441f3d411a69e8b75941c34f363743d4e28d9bf649fef2a·前邻 cccccc·尾 ret 8 后 cc 4B→次体 0x6f165a90）＝fastcall 三参（ecx=host,[ebp+8]=arg1,[ebp+0xc]=arg2）自旋双装载变体**＝锁域 [host+0x38]（55/8bec/53/8bd9 mov ebx,ecx/56/57/8d7b38 lea edi,[ebx+0x38]/eb03 jmp 0x6f165a60/8d4900 lea ecx,[ecx] 对齐垫＝自旋环）→环体 {8b37 mov esi,[edi]/83e6fe and esi,0xfffffffe/56/8bc6/83c801 or eax,1/50/57/ff15a4e1946f call [0x6f94e1a4]＝KERNEL32!InterlockedCompareExchange（IAT 槽名机读·EV12 join）/3bc6 cmp eax,esi/75e9 jne 0x6f165a60}＝**acquire 低位位锁循环**（EV12 同构 join）→出环 {8b4508 mov eax,[ebp+8]（arg1）/ff07 inc [edi]/5f/89433c mov [ebx+0x3c],eax＝**装载域写①**/8b450c mov eax,[ebp+0xc]（arg2）/5e/894340 mov [ebx+0x40],eax＝**装载域写②**/5b/5d/c20800 ret 8＝弹双栈参}＝**EV12 装载原语族双写集大成件（[host+0x3c]+[host+0x40] 一次装双域）**＝census E8 恰 1 站 0x6f164658∈宿主 0x6f164640 主臂（off 0x18＝R262 seq_main call 站逐位 join）＋E9 0＋dw 0＝站窗 before 尾 ff7508 push [ebp+8]/52 push edx→call→after 5d pop ebp/c20400 ret 4（R262 现场逐位 join）。")
    A("**主面③-2＝0x6f165bf0 own-body 全 SEQ（[0x6f165bf0,0x6f165c2c) 60B/30 条 ret4_cc sha 705f3d37fe8c337be93f16203ad01fd8fc3e709ce3735074ec7264174b3c5792·前邻 cccccc·尾 ret 4 后 cc 4B→次体 0x6f165c30 3B ret stub）＝thiscall 单参（ecx=host,[ebp+8]=arg1）单装载变体**＝55/8bec/51/53/**8b1da4e1946f mov ebx,[0x6f94e1a4]（IAT 先取入寄存器·与 a50/bf0 同构形）**/8bc1 mov eax,ecx/56/57/8945fc mov [ebp-4],eax/8d7838 lea edi,[eax+0x38]＝锁域 [host+0x38]→同构自旋环 {8b37/83e6fe/56/8bc6/83c801/50/57/**ffd3 call ebx**/3bc6/75ed jne 0x6f165c05}→出环 {8b4dfc mov ecx,[ebp-4]/ff07 inc [edi]/8b4508 mov eax,[ebp+8]/5f/5e/**894140 mov [ecx+0x40],eax＝装载域写（站址 0x6f165c22＝EV12 逐位 join）**/5b/8be5/5d/c20400 ret 4}＝census E8 恰 1 站 0x6f16467d∈宿主 0x6f164670 薄壳（off 0xd＝EV12 薄壳主臂 call 站 join）＋E9 0＋dw 0＝站窗 before＝薄壳尾 {c9 leave/7508 jne 0x6f16467c/6a57 push 0x57/e8a7bffbff call 0x6f120622＝Storm!465 空臂/c3 ret/52 push edx}→call→after c3 ret＝**薄壳 19B 全形逐位 join（EV12『@0x6f16467c..0x6f164682 call 6f165bf0』区间读法 join）**。")
    A("**同构族 join＝0x6f165a10（EV12 impl 件）与 0x6f165bf0 地址归一 SEQ 同构＝30 行 bytes 逐条相等·唯一差 off 0x32 装载槽操作数（89413c mov [ecx+0x3c] vs 894140 mov [ecx+0x40]）＝R601/OVR340 同构族概念同谱**＝0x6f165a10 own-body extent [0x6f165a10,0x6f165a4c) 60B/30 条 ret4_cc sha 9ebfdc84ec9f4eeef07ae65240c22dc1bd0af10b1724de12acdbe75c23556005（本窗 SEQ 机械复钉·EV12 站址 {0x6f165a15 IAT 先取/0x6f165a22 锁域/0x6f165a42 装载写}三站逐位 join 成立）＝**EV12 extent『64B』读法差勘注＝机读体界 60B＋尾 cc 4B＝64B（读法差如实登记·站址读数零漂移＝非勘正·原文不回改）**；三件装载原语族谱系＝a10 单装载 [host+0x3c]（EV12 pump 臂①）＋bf0 单装载 [host+0x40]（EV12 pump 臂②）＋a50 双装载 [host+0x3c]+[host+0x40]（本窗新钉·R262 0x6f164640 主臂靶）＝锁域/自旋/INC 三段逐位同构。")
    A("**主面④＝0x6f164590 own-body 全 SEQ（[0x6f164590,0x6f1645a3) 19B/8 条 ret_cc sha 788e660e8b83f68a03debf568e7299fe82a81adfe26070ced4977414016a3d51·前邻 cccccc·尾 ret 后 cc 13B→次体 0x6f1645b0 test/jne 带）＝CFG 两块＝空值门块 {85c9 test ecx,ecx/7508 jne 0x6f16459c/6a57 push 0x57/e887c0fbff call 0x6f120622＝Storm.dll!#465 空臂（R262 家族带第三件 join＝0x6f164640/0x6f164670/0x6f164590 三体同谱·0x57=87 共享常量）**/c3 ret@0xb}＋主臂块 {52 push edx/e87eb3ffff call 0x6f15f920/c3 ret@0x12}＝rets[11,18]（R250 形态级逐位 join）＝**0x6f15f920＝sockaddr 16B 取取器真体（新登记面·extent 本窗钉＝尾调靶沿留逐句域窗）**＝EV6 事实㉛/L406「FUN_6f164590 取 sockaddr 16B」站级读法 join（edx 参转发尾调形）＝census E8×4 {0x6f7af453/0x6f85a5f5/0x6f85f12b/0x6f8751af}＋E9 0＋dw 0＝R262 s950 join＋R250 宿主谱 {0x6f7af3c0/0x6f85a560/0x6f85efb0/0x6f874de3} join＝四站窗消费形 {0x6f7af453 站＝mov ecx,[edi+0x414]/lea edx,[ebp-0x24]→call→lea edx,[ebp-0x28]/lea ecx,[ebp-0x24]/call 0x6f164400（R250 o_164400 对象面顺连 join）；0x6f85a5f5 站＝lea edx,[ebp-0x3c]/mov ecx,[ecx+0x3c]→call→mov eax,[esi]/mov edx,0x6f863640/movdqu xmm0,[ebp-0x2c]/movdqu [eax+0xa0],xmm0（**16B sockaddr 装载·e0341 L406 域逐位 join**）；0x6f85f12b 站＝lea edx,[ebp-0x24]→call→mov eax,[esi]/lea ecx,[ebp-0x24]/push ecx/mov ecx,esi/call [eax+0x30]（vt+0x30 仿函数比对·EV12 L489 join）；0x6f8751af 站＝call 0x6f164640/mov ecx,[ebx+0x3c]/lea edx,[ebp-0x4c]→call→movdqu xmm0,[ebp-0x4c]/mov edx,[ebp-0x54]/movdqu [ebx+0x90],xmm0/movdqu xmm0,[esi+0xa0]/movdqu [ebx+0xa0],xmm0（**R262 容器顺连站窗逐位 join**）}。")
    A("**打包区体带 [0x6f165a10,0x6f165ca9) 17 体＋cc 布局机械钉**＝{0x6f165a10 60B ret4_cc（EV12 impl①·装载 [ecx+0x3c]）/cc4/0x6f165a50 60B ret8_cc（本窗主面·双装载）/cc4/**22B 同构族 7 件 {0x6f165a90/ab0/ad0/af0/b10/b30/b50} 同 sha 1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82（每件 ret4_cc·步进 0x20）/cc10×7/3B ret stub 3 件 {0x6f165b70/bb0/c30} 同 sha e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99（c20400＋cc13）/0x6f165b80 37B/0x6f165bc0 38B/0x6f165bf0 60B ret4_cc（本窗主面②）/cc4/0x6f165c30 3B stub/0x6f165c40 5B 33c0c2/0x6f165c50 89B}**＝22B 族与 stub 逐件展开沿留域窗（家族带边界机械钉·本窗不展开）。")
    A("沿留移交（R264 起·按需域窗）＝①0x6f15f920 own-body 逐句（sockaddr 取取器真体·extent 本窗已钉）＝②0x6f164590 四站宿主域窗深读 {0x6f7af3c0 BNCS 连服（R248 232B 既档）/0x6f85a560 离房拆除（R250·EV12 caller 集）/0x6f85efb0 cb1 op 0x37（EV12 795B extent 既档）/0x6f874de3 R262 容器 1822B（R262 沿留⑤承原样）}＝③22B 同构族 7 件＋3B stub 3 件＋b80/bc0/c40/c50 四件 own-body（家族带·域窗按需）＝④R262 沿留①②⑤⑥⑦⑧承原样（六钩子 BattleNet 域窗/裸 thunk 五通道 OsTcp/OsCall/容器逐句/Storm!465 语义他机/0x6f164690 运行期他机/h850·cx_6b0·0x6f174d40）＝**R262 沿留移交③④就此闭合（双胞胎＋0x6f164590 own-body 全 SEQ 落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R263 节「沿留移交③④就此闭合」句核落库＝提交后收班。")
    return NL.join(L) + NL


def main():
    global PASS, FAIL
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not (args.write or args.check):
        ap.error("need --write or --check")
    verify()
    text = render_summary()
    if args.write:
        io.open(SUMMARY, "w", encoding="utf-8", newline="").write(text)
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("PASS %d FAIL %d" % (PASS, FAIL))
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
        sys.exit(1 if FAIL else 0)
    h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
    h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
    print("PASS %d FAIL %d" % (PASS, FAIL))
    print("summary sha %s vs file %s" % (h1, h2))
    sys.exit(0 if (FAIL == 0 and h1 == h2) else 1)


if __name__ == "__main__":
    main()
