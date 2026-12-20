# -*- coding: utf-8 -*-
"""BATTLE-IDXWRAP-EV2 探针：R610 节沿留④兑现＝0x6f26df90 TIME_OF_DAY 大核 own-body
全 SEQ 逐句（374B/129 条）＋沿留③兑现＝0x6f26dea0 间接通道域窗（52B/22 条·vt[2]/vt[0]
双形间接 call）＋caller 谱＋宿主归容＋字面量定性＋R610/R609/e0340/e0213 join（R612）。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-idxwrap-ev-r610/facts2.json 不入仓）；
运行时全量重算对拍。
用法：python -I probe_battle_idxwrap2_ev.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-idxwrap2-ev.txt"
SUMMARY_TAG = "IDXWRAP2-EV"
OUT = []
CHECKS = [0]
FAILS = []


def chk(name, ok):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(name)
        print("[FAIL] " + name)


def emit(s):
    OUT.append(s)


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (
    b"\x55\x8b\xec",
    b"\x56\x8b\xf1",
    b"\x53\x8b\xd9",
    b"\x56\x8b\xf2",
    b"\x8b\x4c\x24",
    b"\x6a\xff\x68",
)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        hx = data[cur : cur + it.size].hex()
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip(), hx))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"{it.mnemonic}+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = f"{it.mnemonic}+prologue"
                break
    return ins, (va, va + (cur - off0)), note


def callers_of(tgt):
    e8, e9 = [], []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            rel = int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)
            if tva + i + 5 + rel == tgt:
                e8.append(tva + i)
        elif traw[i] == 0xE9:
            rel = int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)
            if tva + i + 5 + rel == tgt:
                e9.append(tva + i)
    dw = []
    pat = struct.pack("<I", tgt)
    for nm, sva, v, raw, rs in secs:
        if rs == 0:
            continue
        blob = data[raw : raw + rs]
        j = blob.find(pat)
        while j != -1:
            dw.append((nm, sva + j))
            j = blob.find(pat, j + 1)
    return e8, e9, dw


def host_of(site, maxback=0x900):
    for back in range(8, maxback):
        cand = site - back
        if cand < tva:
            break
        if starts_prologue(data[v2o(cand) : v2o(cand) + 8]):
            hins, hext, hnote = walk(cand, maxb=8192)
            if hext[0] <= site < hext[1]:
                idx = next((k for k, (a, n, t, hx) in enumerate(hins) if a == site), None)
                return cand, hext, hnote, idx
    return None


def body_facts(lo, hi=None):
    ins, ext, note = walk(lo)
    if hi is None:
        hi = ext[1]
    body = data[v2o(lo) : v2o(hi)]
    pre = data[v2o(lo) - 16 : v2o(lo)]
    ncc = len(pre) - len(pre.rstrip(b"\xcc"))
    after = data[v2o(hi) : v2o(hi) + 16]
    ncc_a = len(after) - len(after.lstrip(b"\xcc"))
    return {
        "start": lo, "iend": hi, "size": hi - lo, "count": len(ins), "kind": note,
        "pre_cc": ncc, "pre16": pre.hex(), "sha256": hashlib.sha256(body).hexdigest(),
        "seq": [[a, n, hx, t] for a, n, t, hx in ins],
        "after_cc": ncc_a, "after16": after.hex(),
    }


def indirects(f):
    return [[a, t, hx] for a, n, hx, t in f["seq"] if t.startswith("call ") and not t.startswith("call 0x")]


# ==================== PIN（builder facts2.json 机械注入） ====================
PIN = {"dll_sha":"e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a","df90":{"start":1864818576,"iend":1864818950,"size":374,"count":129,"kind":"ret+cc(10)","pre_cc":2,"pre16":"6a018bcee897ffffff5e5dc20400cccc","sha256":"e908b87e711670898c9798b5067e9c544ef2f05f399dd3fa7664e7a7a1f5fd4f","seq":[[1864818576,1,"55","push ebp"],[1864818577,2,"8bec","mov ebp, esp"],[1864818579,2,"6aff","push -1"],[1864818581,5,"6800cb8c6f","push 0x6f8ccb00"],[1864818586,6,"64a100000000","mov eax, dword ptr fs:[0]"],[1864818592,1,"50","push eax"],[1864818593,3,"83ec28","sub esp, 0x28"],[1864818596,1,"56","push esi"],[1864818597,1,"57","push edi"],[1864818598,5,"a174a7b66f","mov eax, dword ptr [0x6fb6a774]"],[1864818603,2,"33c5","xor eax, ebp"],[1864818605,1,"50","push eax"],[1864818606,3,"8d45f4","lea eax, [ebp - 0xc]"],[1864818609,6,"64a300000000","mov dword ptr fs:[0], eax"],[1864818615,2,"8bf9","mov edi, ecx"],[1864818617,4,"837f7000","cmp dword ptr [edi + 0x70], 0"],[1864818621,6,"0f85b8000000","jne 0x6f26e07b"],[1864818627,2,"6a00","push 0"],[1864818629,5,"68e446976f","push 0x6f9746e4"],[1864818634,5,"ba141b956f","mov edx, 0x6f951b14"],[1864818639,3,"8d4de0","lea ecx, [ebp - 0x20]"],[1864818642,5,"e8d9c4dbff","call 0x6f02a4b0"],[1864818647,2,"6a00","push 0"],[1864818649,5,"680047976f","push 0x6f974700"],[1864818654,5,"ba141b956f","mov edx, 0x6f951b14"],[1864818659,3,"8d4df0","lea ecx, [ebp - 0x10]"],[1864818662,5,"e8c5c4dbff","call 0x6f02a4b0"],[1864818667,3,"8d45ec","lea eax, [ebp - 0x14]"],[1864818670,1,"50","push eax"],[1864818671,3,"8d4f5c","lea ecx, [edi + 0x5c]"],[1864818674,5,"e8f9cddcff","call 0x6f03adf0"],[1864818679,3,"8b45f0","mov eax, dword ptr [ebp - 0x10]"],[1864818682,3,"8d55e4","lea edx, [ebp - 0x1c]"],[1864818685,3,"8945e8","mov dword ptr [ebp - 0x18], eax"],[1864818688,3,"8d4ddc","lea ecx, [ebp - 0x24]"],[1864818691,3,"8b45ec","mov eax, dword ptr [ebp - 0x14]"],[1864818694,3,"8945e4","mov dword ptr [ebp - 0x1c], eax"],[1864818697,3,"8d45e8","lea eax, [ebp - 0x18]"],[1864818700,1,"50","push eax"],[1864818701,5,"e8ce47deff","call 0x6f0527e0"],[1864818706,2,"6a02","push 2"],[1864818708,2,"8bcf","mov ecx, edi"],[1864818710,5,"e8b596ffff","call 0x6f2676d0"],[1864818715,2,"8bf0","mov esi, eax"],[1864818717,3,"8d55dc","lea edx, [ebp - 0x24]"],[1864818720,5,"68d481bb6f","push 0x6fbb81d4"],[1864818725,3,"8d45e0","lea eax, [ebp - 0x20]"],[1864818728,1,"50","push eax"],[1864818729,3,"8d4dcc","lea ecx, [ebp - 0x34]"],[1864818732,5,"e8bf4adeff","call 0x6f052af0"],[1864818737,1,"50","push eax"],[1864818738,3,"8d45d8","lea eax, [ebp - 0x28]"],[1864818741,2,"8bce","mov ecx, esi"],[1864818743,1,"50","push eax"],[1864818744,5,"e803cfdcff","call 0x6f03af40"],[1864818749,2,"8bf0","mov esi, eax"],[1864818751,2,"8b0e","mov ecx, dword ptr [esi]"],[1864818753,7,"c745fc00000000","mov dword ptr [ebp - 4], 0"],[1864818760,2,"85c9","test ecx, ecx"],[1864818762,2,"7403","je 0x6f26e04f"],[1864818764,3,"ff4104","inc dword ptr [ecx + 4]"],[1864818767,3,"8b4f70","mov ecx, dword ptr [edi + 0x70]"],[1864818770,2,"85c9","test ecx, ecx"],[1864818772,2,"7409","je 0x6f26e05f"],[1864818774,3,"ff4904","dec dword ptr [ecx + 4]"],[1864818777,2,"7504","jne 0x6f26e05f"],[1864818779,2,"8b01","mov eax, dword ptr [ecx]"],[1864818781,2,"ff10","call dword ptr [eax]"],[1864818783,3,"8b4dd8","mov ecx, dword ptr [ebp - 0x28]"],[1864818786,2,"8b06","mov eax, dword ptr [esi]"],[1864818788,3,"894770","mov dword ptr [edi + 0x70], eax"],[1864818791,7,"c745fcffffffff","mov dword ptr [ebp - 4], 0xffffffff"],[1864818798,2,"85c9","test ecx, ecx"],[1864818800,2,"7409","je 0x6f26e07b"],[1864818802,3,"ff4904","dec dword ptr [ecx + 4]"],[1864818805,2,"7504","jne 0x6f26e07b"],[1864818807,2,"8b01","mov eax, dword ptr [ecx]"],[1864818809,2,"ff10","call dword ptr [eax]"],[1864818811,4,"837f7400","cmp dword ptr [edi + 0x74], 0"],[1864818815,2,"7574","jne 0x6f26e0f5"],[1864818817,2,"6a00","push 0"],[1864818819,5,"680047976f","push 0x6f974700"],[1864818824,5,"ba141b956f","mov edx, 0x6f951b14"],[1864818829,3,"8d4dd4","lea ecx, [ebp - 0x2c]"],[1864818832,5,"e81bc4dbff","call 0x6f02a4b0"],[1864818837,2,"6a02","push 2"],[1864818839,2,"8bcf","mov ecx, edi"],[1864818841,5,"e83296ffff","call 0x6f2676d0"],[1864818846,2,"6a00","push 0"],[1864818848,1,"57","push edi"],[1864818849,5,"6862020800","push 0x80262"],[1864818854,3,"8d4dd4","lea ecx, [ebp - 0x2c]"],[1864818857,1,"51","push ecx"],[1864818858,2,"6a01","push 1"],[1864818860,3,"8d4dd0","lea ecx, [ebp - 0x30]"],[1864818863,1,"51","push ecx"],[1864818864,2,"8bc8","mov ecx, eax"],[1864818866,5,"e8f9cddcff","call 0x6f03aeb0"],[1864818871,2,"8bf0","mov esi, eax"],[1864818873,2,"8b0e","mov ecx, dword ptr [esi]"],[1864818875,7,"c745fc01000000","mov dword ptr [ebp - 4], 1"],[1864818882,2,"85c9","test ecx, ecx"],[1864818884,2,"7403","je 0x6f26e0c9"],[1864818886,3,"ff4104","inc dword ptr [ecx + 4]"],[1864818889,3,"8b4f74","mov ecx, dword ptr [edi + 0x74]"],[1864818892,2,"85c9","test ecx, ecx"],[1864818894,2,"7409","je 0x6f26e0d9"],[1864818896,3,"ff4904","dec dword ptr [ecx + 4]"],[1864818899,2,"7504","jne 0x6f26e0d9"],[1864818901,2,"8b01","mov eax, dword ptr [ecx]"],[1864818903,2,"ff10","call dword ptr [eax]"],[1864818905,3,"8b4dd0","mov ecx, dword ptr [ebp - 0x30]"],[1864818908,2,"8b06","mov eax, dword ptr [esi]"],[1864818910,3,"894774","mov dword ptr [edi + 0x74], eax"],[1864818913,7,"c745fcffffffff","mov dword ptr [ebp - 4], 0xffffffff"],[1864818920,2,"85c9","test ecx, ecx"],[1864818922,2,"7409","je 0x6f26e0f5"],[1864818924,3,"ff4904","dec dword ptr [ecx + 4]"],[1864818927,2,"7504","jne 0x6f26e0f5"],[1864818929,2,"8b01","mov eax, dword ptr [ecx]"],[1864818931,2,"ff10","call dword ptr [eax]"],[1864818933,3,"8b4df4","mov ecx, dword ptr [ebp - 0xc]"],[1864818936,7,"64890d00000000","mov dword ptr fs:[0], ecx"],[1864818943,1,"59","pop ecx"],[1864818944,1,"5f","pop edi"],[1864818945,1,"5e","pop esi"],[1864818946,2,"8be5","mov esp, ebp"],[1864818948,1,"5d","pop ebp"],[1864818949,1,"c3","ret"]],"after_cc":10,"after16":"cccccccccccccccccccc558bec6aff68","after_first_prologue":"558bec6aff68"},"dea0":{"start":1864818336,"iend":1864818388,"size":52,"count":22,"kind":"ret+cc(12)","pre_cc":10,"pre16":"ddff5dc20400cccccccccccccccccccc","sha256":"c1f02d06fd7bb95a32e8fd2c239d9b9beae422ef9643da1fc25e660612124830","seq":[[1864818336,1,"55","push ebp"],[1864818337,2,"8bec","mov ebp, esp"],[1864818339,1,"56","push esi"],[1864818340,2,"8bf1","mov esi, ecx"],[1864818342,3,"8b4e70","mov ecx, dword ptr [esi + 0x70]"],[1864818345,2,"85c9","test ecx, ecx"],[1864818347,2,"741c","je 0x6f26dec9"],[1864818349,2,"8b01","mov eax, dword ptr [ecx]"],[1864818351,3,"ff5008","call dword ptr [eax + 8]"],[1864818354,3,"8b4e70","mov ecx, dword ptr [esi + 0x70]"],[1864818357,2,"85c9","test ecx, ecx"],[1864818359,2,"7409","je 0x6f26dec2"],[1864818361,3,"ff4904","dec dword ptr [ecx + 4]"],[1864818364,2,"7504","jne 0x6f26dec2"],[1864818366,2,"8b01","mov eax, dword ptr [ecx]"],[1864818368,2,"ff10","call dword ptr [eax]"],[1864818370,7,"c7467000000000","mov dword ptr [esi + 0x70], 0"],[1864818377,3,"8b4508","mov eax, dword ptr [ebp + 8]"],[1864818380,3,"09466c","or dword ptr [esi + 0x6c], eax"],[1864818383,1,"5e","pop esi"],[1864818384,1,"5d","pop ebp"],[1864818385,3,"c20400","ret 4"]],"after_cc":12,"after16":"cccccccccccccccccccccccc558bec51"},"df90_indirect":[[1864818781,"call dword ptr [eax]","ff10"],[1864818809,"call dword ptr [eax]","ff10"],[1864818903,"call dword ptr [eax]","ff10"],[1864818931,"call dword ptr [eax]","ff10"]],"dea0_indirect":[[1864818351,"call dword ptr [eax + 8]","ff5008"],[1864818368,"call dword ptr [eax]","ff10"]],"df90_callers":{"e8":[1864139626,1864818477],"e9":[],"dw":[]},"dea0_callers":{"e8":[1864337544,1864818555,1865797378,1867777412],"e9":[],"dw":[]},"hosts":{"0x6f1c836a":{"host":1864138723,"ext":[1864138723,1864139767],"note":"ret+cc(9)","idx":246},"0x6f1f8888":{"host":1864337520,"ext":[1864337520,1864337558],"note":"ret+cc(10)","idx":8},"0x6f35cf02":{"host":1865797264,"ext":[1865797264,1865797480],"note":"ret+cc(8)","idx":34},"0x6f540584":{"host":1867777328,"ext":[1867777328,1867777456],"note":"ret+prologue","idx":30}},"st_ctx_1c836a":{"site":1864139626,"before":[[1864139605,"push ecx"],[1864139606,"mov dword ptr [esp], 0"],[1864139613,"call 0x6f2b3590"],[1864139618,"mov ecx, dword ptr [edi]"],[1864139620,"cmp dword ptr [ecx + 0x6c], 0"],[1864139624,"jne 0x6f1c836f"]],"site_text":"call 0x6f26df90","after":[[1864139631,"mov ecx, esi"],[1864139633,"call 0x6f1cd100"],[1864139638,"call 0x6f1c2ec0"]]},"df20_seq":[[1864818464,1,"55","push ebp"],[1864818465,2,"8bec","mov ebp, esp"],[1864818467,3,"8b4508","mov eax, dword ptr [ebp + 8]"],[1864818470,2,"f7d0","not eax"],[1864818472,3,"21416c","and dword ptr [ecx + 0x6c], eax"],[1864818475,2,"7505","jne 0x6f26df32"],[1864818477,5,"e85e000000","call 0x6f26df90"],[1864818482,1,"5d","pop ebp"],[1864818483,3,"c20400","ret 4"]],"df60":{"start":1864818528,"iend":1864818574,"size":46,"count":18,"kind":"ret+cc(2)","e8":[[1864818540,1862512560],[1864818555,1864818336],[1864818564,1864818464]]},"lit_daylength":"4461794c656e67746800","lit_dayhours":"446179486f75727300","lit_misc":"4d69736300","anchor_80262":[1864818849,5,"6862020800","push 0x80262"],"anchor_zerofloat":[1864818720,5,"68d481bb6f","push 0x6fbb81d4"],"anchor_read5c":[[1864818671,3,"8d4f5c","lea ecx, [edi + 0x5c]"],[1864818674,5,"e8f9cddcff","call 0x6f03adf0"]],"anchor_gate70":[1864818617,4,"837f7000","cmp dword ptr [edi + 0x70], 0"],"anchor_gate74":[1864818811,4,"837f7400","cmp dword ptr [edi + 0x74], 0"],"anchor_sub_aeb0":[1864818866,5,"e8f9cddcff","call 0x6f03aeb0"],"df90_body_e8":[[1864818642,1862444208],[1864818662,1862444208],[1864818674,1862512112],[1864818701,1862608864],[1864818710,1864791760],[1864818732,1862609648],[1864818744,1862512448],[1864818832,1862444208],[1864818841,1864791760],[1864818866,1862512304]]}

DLL_SHA = PIN["dll_sha"]


def run():
    chk("S0 dll sha", dll_sha == DLL_SHA)

    # ---- S1 df90 own-body extent/SEQ/边界 ----
    P = PIN["df90"]
    f = body_facts(P["start"], P["iend"])
    chk("S1 df90 iend", f["iend"] == P["iend"])
    chk("S1 df90 size", f["size"] == P["size"])
    chk("S1 df90 count", f["count"] == P["count"])
    chk("S1 df90 kind", f["kind"] == P["kind"])
    chk("S1 df90 pre_cc", f["pre_cc"] == P["pre_cc"])
    chk("S1 df90 sha", f["sha256"] == P["sha256"])
    chk("S1 df90 seq table", f["seq"] == P["seq"])
    chk("S1 df90 pre16", f["pre16"] == P["pre16"])
    chk("S1 df90 after_cc", f["after_cc"] == P["after_cc"])
    chk("S1 df90 next prologue", data[v2o(P["iend"] + P["after_cc"]) : v2o(P["iend"] + P["after_cc"]) + 6].hex() == P["after_first_prologue"])

    # ---- S2 dea0 own-body extent/SEQ/边界 ----
    Q = PIN["dea0"]
    g = body_facts(Q["start"], Q["iend"])
    chk("S2 dea0 iend", g["iend"] == Q["iend"])
    chk("S2 dea0 size", g["size"] == Q["size"])
    chk("S2 dea0 count", g["count"] == Q["count"])
    chk("S2 dea0 kind", g["kind"] == Q["kind"])
    chk("S2 dea0 pre_cc", g["pre_cc"] == Q["pre_cc"])
    chk("S2 dea0 sha", g["sha256"] == Q["sha256"])
    chk("S2 dea0 seq table", g["seq"] == Q["seq"])
    chk("S2 dea0 after_cc", g["after_cc"] == Q["after_cc"])

    # ---- S3 间接 call 通道 ----
    chk("S3 df90 indirect x4", indirects(f) == PIN["df90_indirect"])
    chk("S3 dea0 indirect x2", indirects(g) == PIN["dea0_indirect"])
    dea0_ind = indirects(g)
    chk("S3 dea0 vt[2] unsubscribe", len(dea0_ind) == 2 and dea0_ind[0][1] == "call dword ptr [eax + 8]" and dea0_ind[0][2] == "ff5008")
    chk("S3 dea0 vt[0] dtor", dea0_ind[1][1] == "call dword ptr [eax]" and dea0_ind[1][2] == "ff10")
    chk("S3 df90 vt[0] dtor x4", all(x[1] == "call dword ptr [eax]" and x[2] == "ff10" for x in indirects(f)))

    # ---- S4 caller 谱三通道 ----
    e8, e9, dw = callers_of(0x6F26DF90)
    chk("S4 df90 e8", e8 == PIN["df90_callers"]["e8"])
    chk("S4 df90 e9", e9 == [])
    chk("S4 df90 dw", dw == [])
    e8, e9, dw = callers_of(0x6F26DEA0)
    chk("S4 dea0 e8", e8 == PIN["dea0_callers"]["e8"])
    chk("S4 dea0 e9", e9 == [])
    chk("S4 dea0 dw", dw == [])

    # ---- S5 dea0 四站宿主归容 ----
    for site_s, exp in PIN["hosts"].items():
        site = int(site_s, 16)
        r = host_of(site)
        chk(f"S5 site {site:#x} host", r is not None and r[0] == exp["host"])
        chk(f"S5 site {site:#x} extent", r is not None and list(r[1]) == exp["ext"])
        chk(f"S5 site {site:#x} kind", r is not None and r[2] == exp["note"])
        chk(f"S5 site {site:#x} idx", r is not None and r[3] == exp["idx"])

    # ---- S6 0x6f1c836a 站窗（FUN_6f1c7fe0 既档域 join） ----
    C = PIN["st_ctx_1c836a"]
    r = host_of(C["site"])
    if r is None:
        chk("S6 st ctx", False)
    else:
        cand, hext, hnote, idx = r
        hins, _, _ = walk(cand, maxb=8192)
        win = [[a, t] for a, n, t, hx in hins[idx - 6 : idx + 4]]
        expwin = C["before"] + [[C["site"], C["site_text"]]] + C["after"]
        chk("S6 st ctx", win == expwin)

    # ---- S7 df20 SEQ join（R610 既钉复钉）＋df60 站序 join ----
    ins20, ext20, note20 = walk(0x6F26DF20)
    chk("S7 df20 seq join", [[a, n, hx, t] for a, n, t, hx in ins20] == PIN["df20_seq"])
    D6 = PIN["df60"]
    ins60, ext60, note60 = walk(0x6F26DF60)
    chk("S7 df60 extent", (ext60[0], ext60[1], ext60[1] - ext60[0], len(ins60), note60) == (D6["start"], D6["iend"], D6["size"], D6["count"], D6["kind"]))
    e8_60 = [[a, int(t.split("0x")[1], 16)] for a, n, t, hx in ins60 if t.startswith("call 0x")]
    chk("S7 df60 stations", e8_60 == D6["e8"])

    # ---- S8 字面量定性＋语义锚站 ----
    def rd(va, n):
        return data[v2o(va) : v2o(va) + n].hex()
    chk("S8 lit DayLength", rd(0x6F9746E4, 10) == PIN["lit_daylength"])
    chk("S8 lit DayHours", rd(0x6F974700, 9) == PIN["lit_dayhours"])
    chk("S8 lit Misc", rd(0x6F951B14, 5) == PIN["lit_misc"])
    seqmap = {x[0]: x for x in f["seq"]}
    A = PIN["anchor_80262"]
    chk("S8 anchor 0x80262 station", seqmap.get(A[0], [None] * 4)[2:] == [A[2], A[3]] and A[3].startswith("push 0x80262"))
    Z = PIN["anchor_zerofloat"]
    chk("S8 anchor 0.0f station", seqmap.get(Z[0], [None] * 4)[2:] == [Z[2], Z[3]] and "0x6fbb81d4" in Z[3])
    RA, RB = PIN["anchor_read5c"]
    chk("S8 anchor +0x5c read chain", seqmap.get(RA[0], [None] * 4)[2:] == [RA[2], RA[3]] and seqmap.get(RB[0], [None] * 4)[2:] == [RB[2], RB[3]])
    G1 = PIN["anchor_gate70"]
    G2 = PIN["anchor_gate74"]
    chk("S8 gate +0x70", seqmap.get(G1[0], [None] * 4)[2:] == [G1[2], G1[3]] and "[edi + 0x70]" in G1[3])
    chk("S8 gate +0x74", seqmap.get(G2[0], [None] * 4)[2:] == [G2[2], G2[3]] and "[edi + 0x74]" in G2[3])
    SB = PIN["anchor_sub_aeb0"]
    chk("S8 FloatListener subscribe station", seqmap.get(SB[0], [None] * 4)[2:] == [SB[2], SB[3]] and "0x6f03aeb0" in SB[3])

    # ---- S9 df90 体内 E8 恰 10（R610 既钉 join）＋E9 零 ----
    b = data[v2o(0x6F26DF90) : v2o(0x6F26E106)]
    e8l = []
    e9l = []
    for i in range(len(b) - 5):
        if b[i] == 0xE8:
            rel = int.from_bytes(b[i + 1 : i + 5], "little", signed=True)
            t = 0x6F26DF90 + i + 5 + rel
            if tva <= t < tva + tvsize:
                e8l.append([0x6F26DF90 + i, t])
        elif b[i] == 0xE9:
            rel = int.from_bytes(b[i + 1 : i + 5], "little", signed=True)
            t = 0x6F26DF90 + i + 5 + rel
            if tva <= t < tva + tvsize:
                e9l.append([0x6F26DF90 + i, t])
    chk("S9 df90 body E8 R610 join", e8l == PIN["df90_body_e8"])
    chk("S9 df90 body E9 empty", e9l == [])

    emit(f"IDXWRAP2-EV {SUMMARY_TAG} probe vs Game.dll {DLL_SHA[:16]}…")
    emit("[S1/S9] **0x6f26df90 TIME_OF_DAY 大核 own-body 全 SEQ**＝[0x6f26df90,0x6f26e106) 374B/129 条 "
         "ret+cc(10) pre_cc2（df60 尾后零垫紧邻）sha e908b87e711670898c9798b5067e9c544ef2f05f399dd3fa7664e7a7a1f5fd4f"
         "＝thiscall 零栈参（ecx=edi=this·尾 mov esp,ebp/pop ebp/ret c3）＝**SEH 帧（push -1/push 0x6f8ccb00/"
         "fs:[0] 链）＋栈 cookie [0x6fb6a774]（E-0169 join）**＝**双段订阅装配结构**：段 A（+0x70 域）＝门 cmp "
         "[edi+0x70],0→双构造 0x6f02a4b0(0,0x6f9746e4='DayLength'/0x6f974700='DayHours',0x6f951b14='Misc',&out)"
         "（字面量 ASCII 机读定性）→**读链 lea ecx,[edi+0x5c]→call 0x6f03adf0（df60 SetTimeOfDayScale 同槽 "
         "[esi+0x5c] e0340 join·TIME_OF_DAY 节点槽）**→软乘 0x6f0527e0→格选择器 0x6f2676d0(2)→软除 0x6f052af0"
         "（0.0f 常量 [0x6fbb81d4]＝R609 裁定 join）→键 2 格读 0x6f03af40→**引用计数对＋旧订阅析构（vt[0] 间接 "
         "call [eax]）→[edi+0x70]=新订阅**；段 B（+0x74 域）＝门 cmp [edi+0x74],0→构造（'DayHours'/'Misc'）→"
         "格选择器(2)→**0x6f03aeb0 FloatListener 创建/订阅原语（e0254:76 join）push 0x80262（站 0x6f26e0a1＝"
         "e0213:71『FUN_6f26b550=0x8026x 事件族分发器 case 0x80262』同事件码机读 join）＋push edi（this 观察者）"
         "＋flag 1**→释放旧 [edi+0x74]→挂新＝**体内 E8 恰 10 站（R610 族带既钉逐位 join）＋E9 零＋间接 call 恰 "
         "4 站全 ff10=[eax]＝vt[0] 析构形**＝尾后 cc10→次体 0x6f26e110 序言 55 8b ec 6a ff 68")
    emit("[S2/S3] **0x6f26dea0 间接通道域窗（R610 沿留③兑现）**＝[0x6f26dea0,0x6f26ded4) 52B/22 条 ret4+cc(12)"
         " pre_cc10 sha c1f02d06fd7bb95a32e8fd2c239d9b9beae422ef9643da1fc25e660612124830＝thiscall（ecx=esi=this·"
         "[ebp+8]=flag）＝序言门 mov ecx,[esi+0x70]→test/je→**间接 call 通道恰 2 形：vt[2]（call dword ptr "
         "[eax+8] 站 0x6f26deaf＝订阅解除/unsubscribe 槽）＋vt[0]（call dword ptr [eax] 站 0x6f26dec0＝引用归零"
         "析构）**→[esi+0x70]=0 清订阅→**or [esi+0x6c],eax 置旗站 0x6f26decc＝df20『and [ecx+0x6c],~arg 清位』"
         "对偶核（R610 df20 SEQ 逐位 join）**→pop esi/pop ebp/ret 4＝零 E8 与间接通道定性自洽＝尾后 cc12→dee0 "
         "（R610 族带既钉）＝**订阅域 [+0x6c 旗,+0x70/+0x74 双订阅槽] 三域闭环＝df90（装配核）／dea0（解除核＋"
         "置旗）／df20（清位→零旗重装配 df90）／df60（afb0 写→零旗则 dea0+df20）四体同域互锁**")
    emit("[S4/S5] caller 谱＝**df90 E8 恰 2 站 {0x6f1c836a,0x6f26df2d=df20 站（R610 既钉）}＋E9/dw 零**／"
         "**dea0 E8 恰 4 站 {0x6f1f8888,0x6f26df7b=df60 站（R610 既钉）,0x6f35cf02,0x6f540584}＋E9/dw 零**＝"
         "四站宿主归容全钉＝0x6f1c836a∈**0x6f1c7fe3（[0x6f1c7fe3,0x6f1c83f7) 1044B ret+cc(9)·站 idx246＝既档名 "
         "FUN_6f1c7fe0（e0287:804 域）机读起 0x6f1c7fe0 起点差 3B 记法差登记）**＝站窗 `call 0x6f2b3590→mov ecx,"
         "[edi]→cmp [ecx+0x6c],0→jne→call df90→call 0x6f1cd100`＝**df20 同式样（[容器+0x6c] 零旗门→df90 装配）**"
         "／0x6f1f8888∈**0x6f1f8870（38B [0x6f1f8870,0x6f1f8896) ret+cc(10)·idx8·新登记小包装）**＝站窗 `call "
         "0x6f1c3200→cmp [ebp+8],0→mov ecx,eax→push 1→je→call dea0`＝game 解析＋flag1 解除包装／0x6f35cf02∈"
         "**0x6f35ce90（216B·idx34＝R610 df40 宿主同体）**＝站窗 `or [eax+4],0x800→mov ecx,[0x6fbe4238]→call "
         "0x6f1c3200→mov ecx,eax→call dea0`＝0x800 旗或＋game 门／0x6f540584∈**0x6f540530（128B·idx30＝R610 "
         "df40 宿主同体）**＝站窗 `push 2→mov ecx,esi→call dea0`（R610 df40 站窗既见）＝**df60→dea0/df20 与 "
         "0x6f1c7fe0→df90 与 df20→df90 三上游全钉＝TIME_OF_DAY 订阅域调用面闭环**")
    emit("[S7/S8] join 基准恒等＝df20 [0x6f26df20,0x6f26df36) 22B/9 SEQ 逐位 join R610 族带既钉＋df60 "
         "[0x6f26df60,0x6f26df8e) 46B/18 ret+cc(2) extent/count/kind join R610 既钉（e0340 三重恒等承）＋"
         "df60 站序 E8={0x6f26df6c→afb0/0x6f26df7b→dea0/0x6f26df84→df20} 逐位 join＝字面量机读定性 "
         "0x6f9746e4='DayLength'／0x6f974700='DayHours'／0x6f951b14='Misc'（ASCII hex 断言）＝语义锚站逐位："
         "push 0x80262 @0x6f26e0a1／push 0x6fbb81d4 @0x6f26e020／lea ecx,[edi+0x5c]+call 0x6f03adf0 "
         "@0x6f26dfef-dff2／cmp [edi+0x70] @0x6f26dfb9／cmp [edi+0x74] @0x6f26e07b／call 0x6f03aeb0 "
         "@0x6f26e0b2；0x6f02a4b0（构造原语）与 0x6f03af40（键 2 格读原语）全库零 own-body 既档＝新登记 "
         "callee 面（引用即闭不展开·沿留）")
    emit("[沿留] ①0x6f02a4b0/0x6f03af40 两 callee own-body＝新登记面（按需域窗）②0x6f1f8870 38B 解除包装域＝"
         "登记不展开③0x6f1c7fe0 体（1044B 机读 extent）＝既档域窗（e0287:804 caller 谱既有·体级另刀）④FUN_6f1c7fe0 "
         "起 0x6f1c7fe0/0x6f1c7fe3 3B 起点差＝记法差登记（归属档自主消化）⑤紧邻次体 0x6f26e110（SEH 帧体·e106+cc10）own-body＝"
         "带形登记不展开⑥R610 沿留①②⑤⑥承原样＝**R610 节沿留③④就此闭合（df90 129 条逐句＋dea0 间接通道双形"
         "＋caller 谱＋宿主归容落档不落码）**")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print("\n".join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        import io
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest() if os.path.exists(SUMMARY) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("WRITE-IDENTICAL" if h_new == h_old else "WRITE-CHANGED")
        with open(SUMMARY, "wb") as fh:
            fh.write(out.encode("utf-8"))
        print(f"\n[{SUMMARY_TAG}] summary {mode} sha256 {h_new} -> {SUMMARY}")
        sys.exit(1 if FAILS else 0)
    else:
        run()
