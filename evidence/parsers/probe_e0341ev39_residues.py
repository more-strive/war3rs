# -*- coding: utf-8 -*-
"""MENU-EV39（E-0341 增补 EV19）探针：EV18 新沿留全量续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev52-a..e 本窗新投；ev28-c/ev30-b/ev44-f/e0319q8e 在库 join）。
运行：python -I evidence/parsers/probe_e0341ev39_residues.py --write|--check
摘要：evidence/summaries/e0341ev39-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import re
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev39-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261214000303-ev52-a-core-bodies-ql27.json",
    "out-20261214000518-ev52-b-host-rsa-arms1-26w0.json",
    "out-20261214000734-ev52-c-arms2-info1-ctx2.json",
    "out-20261214000735-ev52-d-arms-info2-yd2o.json",
    "out-20261214001225-ev52-e-closers-k3s4.json",
]

ARMS57 = [
    (0x00, 0x6F7B5F10), (0x09, 0x6F7B54F0), (0x0A, 0x6F7B4DA0), (0x0B, 0x6F7B56D0),
    (0x0F, 0x6F7B4160), (0x13, 0x6F7B4F50), (0x15, 0x6F7B4210), (0x19, 0x6F7B5BF0),
    (0x1C, 0x6F7B6240), (0x25, 0x6F7B5F20), (0x26, 0x6F7B6070), (0x2D, 0x6F7B5850),
    (0x33, 0x6F7B5790), (0x35, 0x6F7B5F60), (0x3C, 0x6F7B42A0), (0x41, 0x6F7B6000),
    (0x43, 0x6F7B5AB0), (0x44, 0x6F7B5910), (0x46, 0x6F7B5C70), (0x4A, 0x6F7B4ED0),
    (0x4C, 0x6F7B4E50), (0x4D, 0x6F7B6130), (0x50, 0x6F7B3F40), (0x51, 0x6F7B3AA0),
    (0x52, 0x6F7B3740), (0x53, 0x6F7B3850), (0x54, 0x6F7B3960), (0x55, 0x6F7B3490),
    (0x56, 0x6F7B3650), (0x5E, 0x6F7B6600), (0x60, 0x6F7B6380), (0x61, 0x6F7B62B0),
    (0x62, 0x6F7B6310), (0x63, 0x6F7B6480), (0x64, 0x6F7B6420), (0x65, 0x6F7B50D0),
    (0x66, 0x6F7B5440), (0x67, 0x6F7B4F80), (0x68, 0x6F7B53C0), (0x69, 0x6F7B52C0),
    (0x70, 0x6F7B45D0), (0x71, 0x6F7B43B0), (0x72, 0x6F7B44A0), (0x73, 0x6F7B4460),
    (0x74, 0x6F7B4420), (0x75, 0x6F7B42F0), (0x76, 0x6F7B4D60), (0x77, 0x6F7B4B40),
    (0x78, 0x6F7B4CA0), (0x79, 0x6F7B4B80), (0x7A, 0x6F7B4C60), (0x7C, 0x6F7B4670),
    (0x7D, 0x6F7B46F0), (0x7E, 0x6F7B48C0), (0x7F, 0x6F7B49C0), (0x81, 0x6F7B4340),
    (0x82, 0x6F7B4CE0),
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hx(b):
    return b.hex()


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def cstr(va):
    o = img.va2off(va)
    return img.data[o:img.data.find(b"\x00", o)].decode("ascii", errors="replace")


def text_op_census(op_byte, target):
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == op_byte:
            tgt = img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0]
            if tgt == target:
                hits.append(img.tva + k)
    return hits


def dword_census_all(value):
    pat = struct.pack("<I", value)
    hits = []
    for nm, _va, vsz, raw, rsz, _ch in img.secs:
        seg = img.data[raw:raw + min(vsz, rsz)]
        pos = 0
        while True:
            k = seg.find(pat, pos)
            if k < 0:
                break
            hits.append((nm, img.off2va(raw + k)))
            pos = k + 1
    return hits


def parse_iat():
    pe_off = struct.unpack_from("<I", img.data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", img.data, pe_off + 0x80)[0]
    cur = img.va2off(img.base + imp_rva)
    out = {}
    while True:
        ot, _ts, _fw, nrva, ft = struct.unpack_from("<5I", img.data, cur)
        if ot == 0 and nrva == 0 and ft == 0:
            break
        dll = cstr(img.base + nrva)
        to = img.va2off(img.base + (ot or ft))
        i = 0
        while True:
            v = struct.unpack_from("<I", img.data, to + i * 4)[0]
            if v == 0:
                break
            slot = img.base + ft + i * 4
            if v & 0x80000000:
                out[slot] = f"{dll}!#{v & 0xFFFF}"
            else:
                out[slot] = f"{dll}!{cstr(img.base + v + 2)}"
            i += 1
        cur += 20
    return out


def load_all_raw():
    decomps, infos, callers, resolves = {}, {}, {}, {}
    total_calls, iserr = 0, 0
    for fn in RAW_JOBS:
        with open(os.path.join(RAW_DIR, fn), encoding="utf-8") as f:
            d = json.load(f)
        for r in d["results"]:
            total_calls += 1
            if r.get("isError"):
                iserr += 1
                continue
            call = r["call"]
            tool = call["tool"]
            if tool == "open_binary":
                continue
            inner = json.loads(r["result"]["content"][0]["text"])
            nr = inner["normalized_result"]
            if tool == "batch_decompile":
                for it in nr["items"]:
                    if it.get("status") == "ok":
                        decomps[it["address"].lower()] = it.get("pseudocode") or ""
            elif tool == "procedure_info":
                infos[nr["entrypoint"].lower()] = nr
            elif tool == "procedure_callers":
                callers[call["args"]["procedure"].lower()] = [x.lower() for x in nr]
            elif tool == "resolve_containing_procedure":
                resolves[nr["query_address"].lower()] = nr
    return decomps, infos, callers, resolves, total_calls, iserr


def disasm_ranges(info):
    insns = []
    for rng in info["body"]["ranges"]:
        s = int(rng["start"], 16)
        e = int(rng["end"], 16) + 1
        insns.extend(md.disasm(rb(s, e - s), s))
    return insns


def fn_calls(info):
    e8, ind = [], []
    for ins in disasm_ranges(info):
        if ins.mnemonic == "call":
            if ins.bytes[0] == 0xE8 and ins.size == 5:
                e8.append((ins.address, ins.address + 5 + struct.unpack_from("<i", ins.bytes, 1)[0]))
            else:
                ind.append((ins.address, ins.bytes.hex(), ins.op_str))
    return e8, ind


def load_single_raw_callers(fname, proc_hex):
    with open(os.path.join(RAW_DIR, fname), encoding="utf-8") as f:
        d = json.load(f)
    for r in d["results"]:
        if r["call"]["tool"] == "procedure_callers" and r["call"]["args"]["procedure"].lower() == proc_hex.lower():
            nr = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
            return [x.lower() for x in nr]
    return None


def main():
    iat = parse_iat()
    decomps, infos, callers, resolves, total_calls, iserr = load_all_raw()

    emit("MENU-EV39 probe (E-0341 EV19) — EV18 新沿留全量续取证，零桥+PE 直读+ev52-a..e raw 消费")
    got_sha = hashlib.sha256(img.data).hexdigest()
    emit(f"Game.dll sha256 = {got_sha}")
    check("S0.game.sha256", got_sha == GAME_DLL_SHA256, "target digest re-verified at probe run time")

    # -- S1: 7abce0 上游注册链 --
    emit()
    emit("-- S1  7abce0 自身上游注册链＝BnetConnect 工作线程 FUN_6f7ad060 (ev52-a/b/e + ev44-f join) --")
    e8_abce0 = text_op_census(0xE8, 0x6F7ABCE0)
    e9_abce0 = text_op_census(0xE9, 0x6F7ABCE0)
    dw_abce0 = dword_census_all(0x6F7ABCE0)
    ev44_callers = load_single_raw_callers("out-20261213101624-ev44-f-ema-ctor-bodies-sm94.json", "0x6f7abce0")
    check("S1.7abce0.nodirect", e8_abce0 == [] and e9_abce0 == [] and ev44_callers == [],
          "7abce0 全 .text E8/E9 恰 0 站且 ev44-f REA callers=[]（纯回调注册入路）")
    check("S1.7abce0.sole.dword", dw_abce0 == [(".text", 0x6F7AD407)] and hx(rb(0x6F7AD406, 5)) == "68e0bc7a6f",
          "全文件 dword census 恰 1 站 0x6f7ad407（指令 0x6f7ad406: push 0x6f7abce0）")
    r_7ad407 = resolves["0x6f7ad407"]
    check("S1.7ad407.host", r_7ad407["found"] and r_7ad407["procedure"]["address"] == "0x6f7ad060",
          "resolve_containing_procedure(0x6f7ad407) = FUN_6f7ad060")
    inf_7ad060 = infos["0x6f7ad060"]
    check("S1.7ad060.extent",
          inf_7ad060["length"] == 1308 and inf_7ad060["basicblock_count"] == 86
          and inf_7ad060["body"]["non_contiguous"] is True
          and inf_7ad060["body"]["ranges"] == [
              {"start": "0x6f7ad060", "end": "0x6f7ad209"},
              {"start": "0x6f7ad210", "end": "0x6f7ad581"}],
          "FUN_6f7ad060 1308B 86 blocks 非连续 2 段 [6f7ad060,6f7ad209]∪[6f7ad210,6f7ad581]")
    check("S1.7ad060.regwindow",
          hx(rb(0x6F7AD3FC, 5)) == "bae0170000"
          and hx(rb(0x6F7AD406, 10)) == "68e0bc7a6fe860759bff"
          and hx(rb(0x6F7AD112, 7)) == "8b0cb598e6be6f",
          "注册站窗：mov edx,0x17e0(端口6112) + push 0x6f7abce0 + call 0x6f164970；DAT_6fbee698 读站 0x6f7ad112（E17-⑨ 76 容器 join）")
    col_ccu = dw(0x6FA5D314 - 4)
    td_ccu = dw(col_ccu + 12)
    check("S1.chatconnuser.rtti",
          col_ccu == 0x6FACD014 and td_ccu == 0x6FBB5858
          and cstr(td_ccu + 8) == ".?AUChatConnUser@BattleNetChat@BattleNet@@"
          and dw(0x6FA5D314) == 0x6F7AB390,
          "0x6fa5d314 vft → COL 0x6facd014 → TD 0x6fbb5858 ChatConnUser@BattleNetChat@BattleNet（slot0=0x6f7ab390；BattleNetChat.cpp:0x289 alloc 0x18B）")
    check("S1.164970.thunk",
          infos["0x6f164970"]["length"] == 38
          and hx(rb(0x6F164970, 38)) == "558bec8bc18b0d2035be6f85c97413ff7514ff7510ff750cff75085250e84e1b00005dc21000"
          and text_op_census(0xE8, 0x6F164970) == [0x6F7AD40B, 0x6F7AF477, 0x6F847F10, 0x6F84B2D0],
          "FUN_6f164970 38B 全形：DAT_6fbe3520 门 → FUN_6f1664e0(ip,port,cb,ctx,0,0)；全 .text E8 恰 4 站")
    dw_7ad060 = dword_census_all(0x6F7AD060)
    r_7b0036 = resolves["0x6f7b0036"]
    check("S1.7ad060.upstream",
          text_op_census(0xE8, 0x6F7AD060) == [] and text_op_census(0xE9, 0x6F7AD060) == []
          and callers["0x6f7ad060"] == []
          and dw_7ad060 == [(".text", 0x6F7B0036)]
          and hx(rb(0x6F7B0035, 10)) == "b960d07a6fe8f1749aff"
          and cstr(0x6FA5D5A8) == "BnetConnect"
          and r_7b0036["found"] and r_7b0036["procedure"]["address"] == "0x6f7afd40",
          "7ad060 唯一引用站 0x6f7b0036∈FUN_6f7afd40(928B, E17-⑨ afd40 容器)：mov ecx,0x6f7ad060 → call 0x6f157530 启 'BnetConnect' 线程")

    # -- S2: 7abce0 四伴生原语 --
    emit()
    emit("-- S2  7abce0 四伴生原语 {7afb30, 7922e0, 794840, 7b87e0} 体级闭合 (ev52-a) --")
    e8_afb30, _ = fn_calls(infos["0x6f7afb30"])
    check("S2.7afb30",
          infos["0x6f7afb30"]["length"] == 95 and infos["0x6f7afb30"]["basicblock_count"] == 7
          and [t for _, t in e8_afb30] == [0x6F157840, 0x6F158460, 0x6F152C10, 0x6F158460]
          and callers["0x6f7afb30"] == ["0x6f7abce0"]
          and text_op_census(0xE8, 0x6F7AFB30) == [0x6F7ABD25, 0x6F7ABD67, 0x6F7ABDB0, 0x6F7ABDEB],
          "FUN_6f7afb30 95B 7bb：读锁 157840(0)→walk [+0x38]→152c10 增引用→158460(0) 解锁；唯一 caller=7abce0×4 站双通道")
    e8_922e0, _ = fn_calls(infos["0x6f7922e0"])
    check("S2.7922e0",
          infos["0x6f7922e0"]["length"] == 125 and infos["0x6f7922e0"]["body"]["non_contiguous"] is True
          and [t for _, t in e8_922e0] == [0x6F157840, 0x6F158460]
          and callers["0x6f7922e0"] == ["0x6f7abce0", "0x6f7ae980"]
          and len(text_op_census(0xE8, 0x6F7922E0)) == 9,
          "FUN_6f7922e0 125B 8bb 非连续 2 段：加锁 157840(mode)→walk 双桶 [+0x40+(id&1)*0xc]→命中持锁写句柄 (mode!=0?2:0)+(id&1)；callers={7abce0×4,7ae980×5}")
    check("S2.794840",
          infos["0x6f794840"]["length"] == 39
          and hx(rb(0x6F794840, 39)) == "558bec8b550883faff741883fa021bc083e20140508d04528d0c8183c120e8fd3b9cff5dc20c00"
          and callers["0x6f794840"] == ["0x6f7abce0", "0x6f7ae980"]
          and len(text_op_census(0xE8, 0x6F794840)) == 6,
          "FUN_6f794840 39B ret 0xc 全形：handle!=-1 → 桶锁 [+0x20+(handle&1)*0xc] 调 158460(handle>=2) 释放（7922e0 成对解锁）；callers={7abce0×1,7ae980×5}")
    e8_b87e0, ind_b87e0 = fn_calls(infos["0x6f7b87e0"])
    check("S2.7b87e0",
          infos["0x6f7b87e0"]["length"] == 153 and infos["0x6f7b87e0"]["basicblock_count"] == 11
          and [t for _, t in e8_b87e0] == [0x6F152AC0, 0x6F157840, 0x6F158460, 0x6F7BBE70, 0x6F158460]
          and ind_b87e0 == [(0x6F7B886C, "ff12", "dword ptr [edx]")]
          and callers["0x6f7b87e0"] == ["0x6f7abce0", "0x6f7b8390"]
          and text_op_census(0xE8, 0x6F7B87E0) == [0x6F7ABE44, 0x6F7B83AF],
          "FUN_6f7b87e0 153B 11bb：152ac0 减引用→归0写锁 157840(1)→[node+0x10]==0 时 7bbe70 摘链→解锁→ff12 call [edx] vft slot0 销毁；callers={7abce0,7b8390}")

    # -- S3: 885370 变换链四 callee + RSA 四辅助体 + 勘正精化 --
    emit()
    emit("-- S3  885370 变换链四 callee {8aec00, 885620, 7bfff0, 885910} 全闭＋EV18 E18-⑤ 勘正精化 (ev52-a/b) --")
    e8_aec00, _ = fn_calls(infos["0x6f8aec00"])
    check("S3.8aec00.rc4ksa",
          infos["0x6f8aec00"]["length"] == 107 and infos["0x6f8aec00"]["body"]["non_contiguous"] is True
          and e8_aec00 == [] and text_op_census(0xE8, 0x6F8AEC00) == [0x6F8853C3]
          and "0x100" in decomps["0x6f8aec00"] and "% param_2" in decomps["0x6f8aec00"],
          "FUN_6f8aec00 107B 非连续 2 段 E8=0 唯一 caller 885370@0x6f8853c3：RC4 KSA（256B S-box 0..255 + [+0x100..0x101]=0 + 256 轮 key 置换）")
    e8_85620, _ = fn_calls(infos["0x6f885620"])
    check("S3.885620.rc4prga",
          infos["0x6f885620"]["length"] == 106 and e8_85620 == []
          and text_op_census(0xE8, 0x6F885620) == [0x6F8853D0]
          and "+ 0x100" in decomps["0x6f885620"] and "+ 0x101" in decomps["0x6f885620"] and "^" in decomps["0x6f885620"],
          "FUN_6f885620 106B E8=0 唯一 caller 885370@0x6f8853d0：RC4 PRGA（原地流密码异或变换）")
    e8_bfff0, _ = fn_calls(infos["0x6f7bfff0"])
    check("S3.7bfff0.rsa",
          infos["0x6f7bfff0"]["length"] == 348 and infos["0x6f7bfff0"]["basicblock_count"] == 16
          and [t for _, t in e8_bfff0] == [
              0x6F7BFEE0, 0x6F7720D0, 0x6F7716BA, 0x6F7BFF20, 0x6F7720D0, 0x6F771A66,
              0x6F8191B4, 0x6F8191B4, 0x6F7C01A0, 0x6F7C01D0, 0x6F8191AE, 0x6F8191AE, 0x6F771125]
          and callers["0x6f7bfff0"] == ["0x6f30d140", "0x6f76df00", "0x6f76e670", "0x6f885370"]
          and text_op_census(0xE8, 0x6F7BFFF0) == [0x6F30D238, 0x6F76DF7E, 0x6F76E6EC, 0x6F8853F0],
          "FUN_6f7bfff0 348B 16bb：'SIGN'+0xBB+SHA1+SBig RSA 验签器；callers 4 站双通道 {30d140(e0213 join), 76df00, 76e670, 885370}")
    check("S3.7bfee0.signmagic",
          infos["0x6f7bfee0"]["length"] == 53
          and hx(rb(0x6F7BFEE0, 53)) == "558bec8b450c568b7508578bfa2bfe83c7fc89388d46043bd0721233c0813c0f4e4749535f0f94c05e5dc208005f33c05e5dc20800",
          "FUN_6f7bfee0 53B 全形：检查尾标 dword==0x5349474e ('SIGN'，小端字节 4e474953)")
    e8_bff20, _ = fn_calls(infos["0x6f7bff20"])
    sha1_ivs = [dw(0x6F02B6F0), dw(0x6F02B6F7), dw(0x6F02B6FE), dw(0x6F02B705), dw(0x6F02B70C)]
    check("S3.7bff20.sha1",
          infos["0x6f7bff20"]["length"] == 200 and infos["0x6f7bff20"]["body"]["non_contiguous"] is True
          and [t for _, t in e8_bff20] == [
              0x6F02B6E0, 0x6F02B540, 0x6F02B540, 0x6F120634, 0x6F81914E, 0x6F02B540, 0x6F02B600, 0x6F771125]
          and sha1_ivs == [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0],
          "FUN_6f7bff20 200B 非连续 2 段：调 6f02b6e0/b540/b600（5×SHA-1 IV 铁证，e0211/e0212 join）计算摘要写 0xBB 缓冲首")
    e8_c01a0, _ = fn_calls(infos["0x6f7c01a0"])
    e8_c01d0, _ = fn_calls(infos["0x6f7c01d0"])
    sbig_iat = {
        "624": iat.get(dw(0x6F8191B4 + 2)),
        "606": iat.get(dw(0x6F8191AE + 2)),
        "609": iat.get(dw(0x6F8191C0 + 2)),
        "628": iat.get(dw(0x6F8191C6 + 2)),
        "638": iat.get(dw(0x6F8191CC + 2)),
    }
    check("S3.7c01a0.7c01d0.sbig",
          infos["0x6f7c01a0"]["length"] == 38 and infos["0x6f7c01d0"]["length"] == 123
          and [t for _, t in e8_c01a0] == [0x6F8191C0, 0x6F8191C0]
          and [t for _, t in e8_c01d0] == [0x6F8191B4, 0x6F8191C0, 0x6F8191B4, 0x6F8191C6, 0x6F8191CC, 0x6F7716BA, 0x6F8191AE, 0x6F8191AE]
          and sbig_iat == {
              "624": "Storm.dll!#624", "606": "Storm.dll!#606", "609": "Storm.dll!#609",
              "628": "Storm.dll!#628", "638": "Storm.dll!#638"},
          "7c01a0(38B)/7c01d0(123B)：Storm BigInt #624(New)/#609(FromBin)/#628(PowMod)/#638(ToBin)/#606(Del) 模幂验签")
    check("S3.rsa.exponents3",
          dw(0x6FA68EBC) == 0x10001 and dw(0x6FA5D25C) == 0x10001 and dw(0x6F9867F8) == 0x10001
          and hx(rb(0x6FA68EC0, 8)) == "6bcef52d2a7d7a67"
          and hx(rb(0x6FA5D260, 8)) == "d5a3d6ab0f0dc50f"
          and hx(rb(0x6F986778, 8)) == "438a2b3dd497cc2a",
          "三 RSA 公钥指数全=0x10001(65537)：885370 2048-bit@6fa68ec0 / op 0x50 1024-bit@6fa5d260 / e0213 1024-bit@6f986778 → 勘正 EV18 E18-⑤ S-box 措辞")
    e8_85910, ind_85910 = fn_calls(infos["0x6f885910"])
    ind_85910_apis = [iat.get(struct.unpack_from("<I", bytes.fromhex(b), 2)[0]) for _, b, _ in ind_85910]
    check("S3.885910.peloader",
          infos["0x6f885910"]["length"] == 644 and infos["0x6f885910"]["basicblock_count"] == 35
          and infos["0x6f885910"]["body"]["non_contiguous"] is True
          and [t for _, t in e8_85910] == [0x6F771A66, 0x6F885BB0]
          and ind_85910_apis == [
              "KERNEL32.dll!VirtualAlloc", "KERNEL32.dll!LoadLibraryA",
              "KERNEL32.dll!GetProcAddress", "KERNEL32.dll!GetProcAddress",
              "KERNEL32.dll!VirtualProtect", "KERNEL32.dll!GetCurrentProcess",
              "KERNEL32.dll!FlushInstructionCache", "KERNEL32.dll!VirtualFree"]
          and callers["0x6f885910"] == ["0x6f885370"]
          and text_op_census(0xE8, 0x6F885910) == [0x6F885480],
          "FUN_6f885910 644B 35bb 非连续 2 段唯一 caller 885370@0x6f885480：反射式内存模块装载器（7 Win32 API + memcpy + 失败回滚 885bb0；e0012-callers LoadLibraryA join）")

    # -- S4: 8472d0 case4/7 臂 {850430, 850220} --
    emit()
    emit("-- S4  8472d0 case4/7 臂 {850430, 850220} 体级闭合 (ev52-a + ev28-c/ev30-b join) --")
    e8_50430, _ = fn_calls(infos["0x6f850430"])
    ev30b_callers = load_single_raw_callers("out-20261212192818-ev30-b-wrappercallers-defp.json", "0x6f850430")
    check("S4.850430",
          infos["0x6f850430"]["length"] == 82 and infos["0x6f850430"]["basicblock_count"] == 1
          and [t for _, t in e8_50430] == [0x6F84C000, 0x6F771125]
          and hx(rb(0x6F85044C, 5)) == "b92e000000" and hx(rb(0x6F850464, 4)) == "f3a5506a"
          and ev30b_callers == ["0x6f8472d0", "0x6f847880", "0x6f847bb0", "0x6f848820"]
          and text_op_census(0xE8, 0x6F850430) == [0x6F847330, 0x6F847B76, 0x6F847BE2, 0x6F848878],
          "FUN_6f850430 82B 1bb：RaiseEvent(0x11, 188B=u32+0x2e dwords rep movsd) 封装体；callers 4 站双通道 (ev30-b join)")
    check("S4.850220",
          infos["0x6f850220"]["length"] == 24
          and hx(rb(0x6F850220, 24)) == "558bec8b45088945088d4508506a0fe88cb8ffff5dc20400"
          and callers["0x6f850220"] == ["0x6f8472d0", "0x6f847f80", "0x6f848070", "0x6f8480e0", "0x6f848250"]
          and text_op_census(0xE8, 0x6F850220) == [0x6F847375, 0x6F847FBA, 0x6F8480AF, 0x6F848187, 0x6F8482A8],
          "FUN_6f850220 24B 全形（ev28-c/E8/E9 在库 join）：RaiseEvent(0x0f, &u32) 薄壳；callers 5 站双通道补闭")

    # -- S5: slot36 体 FUN_6f84fd80 --
    emit()
    emit("-- S5  slot36 体 FUN_6f84fd80 体级闭合 (ev52-a) --")
    e8_4fd80, ind_4fd80 = fn_calls(infos["0x6f84fd80"])
    check("S5.84fd80.extent",
          infos["0x6f84fd80"]["length"] == 373 and infos["0x6f84fd80"]["basicblock_count"] == 15
          and hx(rb(0x6F84FEF2, 3)) == "c20c00" and hx(rb(0x6F84FDF0, 3)) == "ff7510",
          "FUN_6f84fd80 373B 15bb ret 0xc（3 栈参：asm 站 0x6f84fdf0 push [ebp+0x10] 补齐 Ghidra 漏显第 3 参，与 845fb0/847860 (2,0,0) 三实参闭合）")
    check("S5.84fd80.calls",
          [t for _, t in e8_4fd80] == [
              0x6F8525B0, 0x6F120628, 0x6F157050, 0x6F86EC40, 0x6F8525B0, 0x6F852110, 0x6F8523C0, 0x6F771125]
          and ind_4fd80 == [(0x6F84FE11, "ff501c", "dword ptr [eax + 0x1c]"), (0x6F84FEA8, "ff5020", "dword ptr [eax + 0x20]")]
          and cstr(0x6FA67804) == "NetProvider.cpp"
          and hx(rb(0x6F84FE27, 10)) == "68e6060000680478a66f",
          "E8 8 站 + 双虚调 [eax+0x1c]@fe11 / [eax+0x20]@fea8；NetProvider.cpp:0x6e6 alloc 8B 同步对象挂 [+0x2bc] + 86ec40 + 清 [+0x2b8]")
    check("S5.84fd80.callers",
          callers["0x6f84fd80"] == ["0x6f847860", "0x6f8480e0"]
          and text_op_census(0xE8, 0x6F84FD80) == [0x6F847875, 0x6F8481F5],
          "callers 2 站双通道 {847860(BNET slot41), 8480e0} + 四 NetProvider vft slot36 共享体（E18-⑦ join）")

    # -- S6: CDataStoreCache<1460> {2522a0, 2521a0} 在库 join --
    emit()
    emit("-- S6  CDataStoreCache<1460> 对 {2522a0, 2521a0} 在库 E-0319 零重证 join 闭合 --")
    e0319_txt = open(os.path.join("evidence", "summaries", "e0319q8e-ev5-static.txt"), encoding="utf-8").read()
    check("S6.e0319.join",
          "FUN_6f2522a0（CDataStoreCache<1460>::InternalInitialize）" in e0319_txt
          and "FUN_6f2521a0（CDataStoreCache<1460>::InternalDestroy）" in e0319_txt
          and hx(rb(0x6F2522A0, 24)) == "558bec8b450883c11889088b4510c700b40500005dc20c00"
          and hx(rb(0x6F2521A0, 58)) == "558bec568b75088d41188b163bd0741685d274126a00680a01000068382c956f52e808e4ecff8b4510c706000000005ec700000000005dc20c00",
          "E-0319 Q8B-EV5 G8 在库全闭复钉：2522a0(24B ret 0xc, *out_cap=0x5b4=1460) / 2521a0(58B ret 0xc, Storm!#403 CDataStore.h:0x10a) 零重证收口")

    # -- S7: 7b28f0 57 臂其余 56 臂全量体级深读与七族分类收口 --
    emit()
    emit("-- S7  7b28f0 其余 56 臂全量体级深读与七族分类收口（连同在库 0x5e=7b6600 全 57 臂覆盖；ev52-b/c/d/e） --")
    arms56 = [(op, va) for op, va in ARMS57 if op != 0x5E]
    all56_decompiled = all(f"0x{va:08x}" in decomps and len(decomps[f"0x{va:08x}"]) > 20 for _, va in arms56)
    all56_info = all(f"0x{va:08x}" in infos for _, va in arms56)
    sum56_bytes = sum(infos[f"0x{va:08x}"]["length"] for _, va in arms56)
    nc56 = sorted(f"0x{va:08x}" for _, va in arms56 if infos[f"0x{va:08x}"]["body"]["non_contiguous"])
    check("S7.all56.coverage",
          len(arms56) == 56 and all56_decompiled and all56_info and sum56_bytes == 11566
          and nc56 == ["0x6f7b3aa0", "0x6f7b5c70"],
          "56/56 臂 batch_decompile+procedure_info 全覆盖（总长 11566B；非连续 2 段仅 0x46=7b5c70 与 0x51=7b3aa0，余 54 臂连续）")
    # 57/57 sole-caller in 7b28f0 theorem
    data_text = img.data[img.traw:img.traw + img.tn]
    arm_sites = {va: [] for _, va in ARMS57}
    for k in range(len(data_text) - 4):
        if data_text[k] == 0xE8:
            t = img.tva + k + 5 + struct.unpack_from("<i", data_text, k + 1)[0]
            if t in arm_sites:
                arm_sites[t].append(img.tva + k)
    sole_exc = [hex(va) for va, xs in arm_sites.items() if len(xs) != 1 or not (0x6F7B28F0 <= xs[0] <= 0x6F7B2E35)]
    check("S7.all57.solecaller", sole_exc == [],
          "57/57 臂全 .text E8 caller 均恰 1 站且全落于 FUN_6f7b28f0 [0x6f7b28f0,0x6f7b2e35] 体内（零外部直调定理）")

    # Emit compact full 56-arm table
    emit("全 56 臂体级清册（op | VA | len | bb | 连续 | 特征[LAFS] | 首阶解码器→下游核心调用）：")
    for op, va in arms56:
        a = f"0x{va:08x}"
        inf = infos[a]
        code = decomps[a]
        m_dec = re.search(r"FUN_6f(79[0-9a-f]{4})\s*\(", code)
        dec = m_dec.group(1) if m_dec else "-"
        self_short = a[4:]
        calls = []
        for m in re.finditer(r"\b(FUN_6f[0-9a-f]{6}|Ordinal_\d+)\s*\(", code):
            fn = m.group(1).replace("FUN_6f", "")
            if fn in (self_short, dec, "771125"):
                continue
            if fn not in calls:
                calls.append(fn)
        flags = "".join([
            "L" if "1577e0" in calls else ".",
            "A" if "Ordinal_401" in calls else ".",
            "F" if "Ordinal_403" in calls else ".",
            "S" if "switch(" in code else ".",
        ])
        nc = "NC" if inf["body"]["non_contiguous"] else "C "
        emit(f"  0x{op:02x} {a} {inf['length']:4d}B {inf['basicblock_count']:2d}bb {nc} [{flags}] dec={dec:<6s} -> {','.join(calls)}")

    # Group checks
    check("S7.g1.minimal",
          hx(rb(0x6F7B5F10, 15)) == "558bec33c03945140f94c05dc21000"
          and hx(rb(0x6F7B4F50, 45)) == "558bec518b55148d45ff568bf18b4d1050e84a24feff85c0740ac786280300002800000033c05e8be55dc21000",
          "G1 极简本地臂(2)：0x00(15B len==0 空桩)/0x13(45B 7973b0→写 [ecx+0x328]=0x28)")
    e8_44, _ = fn_calls(infos["0x6f7b5910"])
    check("S7.g2.subdispatch44",
          infos["0x6f7b5910"]["length"] == 370
          and [t for _, t in e8_44] == [
              0x6F7955D0, 0x6F7B3040, 0x6F7B3140, 0x6F7B5BC0, 0x6F7B2FB0,
              0x6F7B3270, 0x6F7B33A0, 0x6F7B6530, 0x6F7B5AF0],
          "G2 二级子派发臂(1)：0x44(370B) switch(local_11) 8 子臂 {0→3040,1→3140,2→5bc0,3→2fb0,4→3270,7→6530,8→33a0,9→5af0} + 栈 CDataStore(p3+1,p4-1) 尾 04de90")
    check("S7.g3.auth50_56",
          infos["0x6f7b0310"]["length"] == 32 and infos["0x6f7b0300"]["length"] == 16
          and hx(rb(0x6F7B0310, 32)) == "558bec56578b7d088bf185ff750657e8dcffffff89befc0300005f5e5dc20400"
          and hx(rb(0x6F7B0300, 16)) == "558bec8b45088981100400005dc20400"
          and all("FUN_6f7b0310" in decomps[f"0x{va:08x}"] for op, va in arms56 if 0x51 <= op <= 0x56)
          and "FUN_6f7c01a0" in decomps["0x6f7b3f40"] and "FUN_6f7c01d0" in decomps["0x6f7b3f40"],
          "G3 认证握手簇(7: 0x50..0x56)：0x50 RSA-1024 验签+FileRequestParamVersioning；0x51..0x56 全加锁+门控 [+0x3fc]={4,0xb,7,8,9,10}→7b0310(32B SetSessionState) 推进状态机（7b0310(0)→7b0300 清 [+0x410]）")
    check("S7.g4.friends65_69",
          cstr(0x6FBB57F4) == ".?AUFriendInfo@BattleNetChat@BattleNet@@"
          and cstr(0x6FBB539C) == ".?AUNAMED_FRIEND@BattleNet@@"
          and all("FUN_6f1577e0" in decomps[f"0x{va:08x}"] for op, va in arms56 if 0x65 <= op <= 0x69),
          "G4 好友系统簇(5: 0x65..0x69)：全加锁 1577e0/158440 + FriendInfo/NAMED_FRIEND 标签 + 共调 7af790/7b7690/7b7740")
    check("S7.g5.clan7d_7f",
          cstr(0x6FBB53C4) == ".?AUCLANMEMBER_INFO@BattleNet@@"
          and cstr(0x6FBB5828) == ".?AUClanMemberInfo@BattleNetChat@BattleNet@@"
          and all("FUN_6f1577e0" in decomps[f"0x{va:08x}"] for op, va in arms56 if 0x7D <= op <= 0x7F),
          "G5 战队成员管理簇(3: 0x7d..0x7f)：全加锁 + CLANMEMBER_INFO/ClanMemberInfo 标签 + Ordinal_509 + 共调 7b7020/7b70e0")
    g6_ops = {0x09, 0x0A, 0x0B, 0x0F, 0x2D, 0x46, 0x72, 0x79}
    check("S7.g6.other_complex",
          cstr(0x6FBB52A8) == ".?AUGETADVLISTEX_GAME@BattleNet@@"
          and cstr(0x6FBB52F8) == ".?AUSYSCMD_SC_NEWSITEM@BattleNet@@"
          and all(("FUN_6f1577e0" in decomps[f"0x{va:08x}"] or op == 0x09) for op, va in arms56 if op in g6_ops),
          "G6 其余加锁/复杂业务臂(8: 0x09/0a/0b/0f/2d/46/72/79)：含 0x09 GETADVLISTEX_GAME / 0x0a 调 7b0300 / 0x2d 含 e0319q8b 带外站 0x6f7b58b2 / 0x46 SYSCMD_SC_NEWSITEM")
    g7_ops = {op for op, _ in arms56} - ({0x00, 0x13, 0x44} | set(range(0x50, 0x57)) | set(range(0x65, 0x6A)) | set(range(0x7D, 0x80)) | g6_ops)
    check("S7.g7.forward30",
          len(g7_ops) == 30
          and all("FUN_6f1577e0" not in decomps[f"0x{va:08x}"] for op, va in arms56 if op in g7_ops)
          and cstr(0x6FB89AB8) == ".?AUSCHEDULEDPLAYER@BattleNet@@",
          "G7 无锁单阶解包→直接转发薄臂(30)：零 1577e0 锁（含 0x25 ping→7a1820 / 0x4a·4c→7ae230 / 0x4d SCHEDULEDPLAYER / 0x60..64 队赛簇 / 0x70·71·73..78·7a·7c·81·82 战队通知簇）；七组互斥合计 2+1+7+5+3+8+30=56 臂完备")

    dec_in_79_band = sum(1 for op, va in arms56 if op != 0x00 and re.search(r"FUN_6f79[5-8][0-9a-f]{3}\s*\(", decomps[f"0x{va:08x}"]))
    check("S7.decoders.79band", dec_in_79_band == 55,
          "除 0x00 空桩外 55/55 臂（连同在库 0x5e→795510 共 56/56）首阶解码器全部落于 0x6f795xxx–0x6f798xxx 解包带")

    # -- S8: Bookkeeping --
    emit()
    emit("-- S8  bookkeeping --")
    check("S8.jobs",
          total_calls == 95 and iserr == 0 and len(decomps) == 74 and len(infos) == 75
          and len(callers) == 9 and len(resolves) == 2,
          "ev52-a..e 五 job = 95 调用 0 isError = 5 open_binary + 4 batch_decompile(74 items) + 75 procedure_info + 9 procedure_callers + 2 resolve_containing_procedure")

    n_pass = sum(1 for _, ok, _ in CHECKS if ok)
    n_fail = len(CHECKS) - n_pass
    emit()
    emit(f"-- {len(CHECKS)} checks: {n_pass} PASS / {n_fail} FAIL --")
    body = "\n".join(EMIT_LINES) + "\n"
    dig = hashlib.sha256(body.encode("utf-8")).hexdigest()
    full = body + f"digest sha256 = {dig}\n"

    if MODE == "--write":
        if n_fail != 0:
            sys.stdout.write(full)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "wb") as f:
            f.write(full.encode("utf-8"))
        sys.stdout.write(f"WROTE {SUMMARY_REL} ({len(CHECKS)} checks, {n_pass} PASS / {n_fail} FAIL) digest={dig}\n")
    else:
        if not os.path.exists(SUMMARY_REL):
            sys.stdout.write(f"MISSING {SUMMARY_REL}\n")
            sys.exit(1)
        prev = open(SUMMARY_REL, "rb").read().decode("utf-8")
        if prev != full or n_fail != 0:
            sys.stdout.write(f"MISMATCH or FAIL (n_fail={n_fail}) got_digest={dig}\n")
            sys.exit(1)
        sys.stdout.write(f"CHECK OK {SUMMARY_REL} ({len(CHECKS)} checks, {n_pass} PASS / {n_fail} FAIL) digest={dig}\n")


if __name__ == "__main__":
    main()
