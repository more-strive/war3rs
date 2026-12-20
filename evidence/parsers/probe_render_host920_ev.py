# -*- coding: utf-8 -*-
# R264 探针（RENDER-HOST920-EV·probe_render_host920_ev.py）：R263 沿留移交①主面取证
# ＝0x6f15f920 own-body 体级逐句（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝查库先行＝既档引用即闭（空洞＝0x6f15f920 own-body 16 条逐句 SEQ 未在档·本窗执行）：R263 TWINPAIR-EV
#   （probe_render_twinpair_ev.py·4f04618f2）＝extent/CFG 形态/census E8×2 钉（尾调靶 0x6f15f920 形态级 body
#   walk form 在档＝本窗 extent/sha 四重恒等 join）；R262 HOST640-EV＝0x6f164640 宿主；R261 OCC390-EV＝OsTcp 链；
#   e0341 EV6 事实㉛/L406「FUN_6f164590 取 sockaddr 16B」站级归容（R263 勘注＝机读 32B·站级读法差如实·原文不回
#   改·本窗 join 承 R263 口径）；R250（0x6f164590 形态级 19B/8 ret_cc13 rets[11,18]·宿主谱 4 站）。
# ＝语义定谳（机读）＝0x6f15f920（[0x6f15f920,0x6f15f953) 51B/16 条 ret4_cc sha 536f875d…c70f）＝thiscall 单参（ecx=this,[ebp+8]=out 指针）
#   sockaddr 32B 双槽取取器体＝经典 ebp 帧（55/8bec）→门 [ecx+4]==-1（837904ff·−1 哨兵形）→eax=[ebp+8] out 参
#   →je 0x6f15f943＝零分支 {xorps xmm0/xmm0→[eax]→[eax+0x10]＝out 32B 清零→ret 4}／fall-through valid 分支
#   {movdqu xmm0,[ecx+0x18]→[eax]＋movdqu xmm0,[ecx+0x28]→[eax+0x10]＝拷 32B 16B×2 段（源双槽 this+0x18/+0x28
#   非连续·隔 0x10 域）→ret 4}＝体内零 call/jmp 出体（16 条全纯数据移动＋门＋ret）＝census E8 恰 2
#   {0x6f16459d∈0x6f164590 本面（R263 既钉·站内偏 0xd）/0x6f165723∈宿主沿留域窗}＋E9 0＋dw 0。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-host920-ev-r264/recon.py→facts.json→
#   gen_probe.py），零手抄；--write 双跑＋--check 复跑同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-host920-ev.txt")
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


def decode(start, n):
    out = []
    va = start
    for _ in range(n):
        b = rb(va, 16)
        ins = next(md.disasm(b, va))
        out.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return out


def fmt_seq(rows):
    return NL.join("%x|%s|%s|%s" % r for r in rows)


def decode_before(site, back=16):
    """decode instructions ending at site (best-effort backward window)."""
    start = site - back
    rows = decode(start, 8)
    out = []
    va = start
    for _off, hh, mn, op in rows:
        out.append((va - start, hh, mn, op))
        va += len(bytes.fromhex(hh))
    return [r for r in out if r[0] < site - start]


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


def census(target):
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


PIN = {
    "start": "0x6f15f920", "end": "0x6f15f953", "size": 51, "form": "ret4_cc", "sha256": "536f875db489d55ed3e2f920cfb216bf61e32cb6679a1b429ba0cfb67450c70f",
    "pre3": "cccccc", "ccwall": 13, "next3": "0fb641", "next_body": "0x6f15f960",
    "insns_n": 16,
    "seq": NL.join([
    "0|55|push|ebp",
    "1|8bec|mov|ebp, esp",
    "3|837904ff|cmp|dword ptr [ecx + 4], -1",
    "7|8b4508|mov|eax, dword ptr [ebp + 8]",
    "a|7417|je|0x6f15f943",
    "c|f30f6f4118|movdqu|xmm0, xmmword ptr [ecx + 0x18]",
    "11|f30f7f00|movdqu|xmmword ptr [eax], xmm0",
    "15|f30f6f4128|movdqu|xmm0, xmmword ptr [ecx + 0x28]",
    "1a|f30f7f4010|movdqu|xmmword ptr [eax + 0x10], xmm0",
    "1f|5d|pop|ebp",
    "20|c20400|ret|4",
    "23|0f57c0|xorps|xmm0, xmm0",
    "26|f30f7f00|movdqu|xmmword ptr [eax], xmm0",
    "2a|f30f7f4010|movdqu|xmmword ptr [eax + 0x10], xmm0",
    "2f|5d|pop|ebp",
    "30|c20400|ret|4",
]),
}
PIN_JOIN_59 = {
    "start": "0x6f164590", "end": "0x6f1645a3", "size": 19, "form": "ret_cc", "sha256": "788e660e8b83f68a03debf568e7299fe82a81adfe26070ced4977414016a3d51",
    "insns_n": 8,
    "seq": NL.join([
    "0|85c9|test|ecx, ecx",
    "2|7508|jne|0x6f16459c",
    "4|6a57|push|0x57",
    "6|e887c0fbff|call|0x6f120622",
    "b|c3|ret|",
    "c|52|push|edx",
    "d|e87eb3ffff|call|0x6f15f920",
    "12|c3|ret|",
]),
}
PIN_CENSUS = {"e8": ["0x6f16459d", "0x6f165723"], "e9": [], "dw": []}
PIN_ST_59D = {"site": "0x6f16459d", "container": "0x6f164590", "off_in_body": "0xd",
              "before_hex": "c975086a57e887c0fbffc352", "after_hex": "c3cccccccccccccccccccccc"}
PIN_ST_723 = {"site": "0x6f165723", "host_cand": "0x6f165717", "host_size": 124,
              "host_kind": "ret8_cc", "before_hex": "568bf175668d8528faffff50", "after_hex": "8d8520faffffc78520faffff"}


def main():
    A("RENDER-HOST920-EV R264 probe: 0x6f15f920 own-body full SEQ + census + station windows")
    START = int(PIN["start"], 16)
    insns, end, form = body_walk(START)
    size = end - START
    body = rb(START, size)
    sha = hashlib.sha256(body).hexdigest()
    check(PIN["start"] == "0x%08x" % START and PIN["end"] == "0x%08x" % end,
          "extent [%s,%s)" % (PIN["start"], PIN["end"]))
    check(size == PIN["size"], "size %d" % size)
    check(form == PIN["form"], "form %s" % form)
    check(sha == PIN["sha256"], "sha256 %s" % sha[:16])
    check(len(insns) == PIN["insns_n"], "insns %d" % len(insns))
    pre3 = rb(START - 3, 3).hex()
    check(pre3 == PIN["pre3"], "pre cc wall %s" % pre3)
    ccw = 0
    while rb(end + ccw, 1) == b"\xcc":
        ccw += 1
    nxt3 = rb(end + ccw, 3).hex()
    nxt_body = end + ccw
    check(ccw == PIN["ccwall"], "cc wall %d" % ccw)
    check(nxt3 == PIN["next3"], "next3 %s" % nxt3)
    check("0x%08x" % nxt_body == PIN["next_body"], "next body 0x%08x" % nxt_body)
    live_seq = fmt_seq(insns)
    check(live_seq == PIN["seq"], "SEQ 16 rows exact")
    # CFG semantic pins (from live SEQ)
    smap = {int(r.split("|")[0], 16): r.split("|") for r in PIN["seq"].split(NL)}
    check(smap[0x0][2] == "push" and smap[0x1][1] == "8bec", "classic ebp frame 55/8bec")
    check(smap[0x3][1] == "837904ff" and smap[0x3][3] == "dword ptr [ecx + 4], -1",
          "gate cmp dword [ecx+4],-1 (minus-one sentinel)")
    check(smap[0x7][1] == "8b4508" and smap[0x7][3] == "eax, dword ptr [ebp + 8]",
          "out arg eax=[ebp+8]")
    check(smap[0xa][1] == "7417" and smap[0xa][3] == "0x6f15f943",
          "je zero-branch target 0x6f15f943 (off 0x23)")
    check(smap[0xc][1] == "f30f6f4118", "valid: movdqu xmm0,[ecx+0x18]")
    check(smap[0x11][1] == "f30f7f00", "valid: movdqu [eax],xmm0")
    check(smap[0x15][1] == "f30f6f4128", "valid: movdqu xmm0,[ecx+0x28]")
    check(smap[0x1a][1] == "f30f7f4010", "valid: movdqu [eax+0x10],xmm0")
    check(smap[0x1f][2] == "pop" and smap[0x20][1] == "c20400", "valid exit pop ebp/ret 4")
    check(smap[0x23][1] == "0f57c0", "zero: xorps xmm0,xmm0")
    check(smap[0x26][1] == "f30f7f00" and smap[0x2a][1] == "f30f7f4010",
          "zero: movdqu [eax],xmm0 + [eax+0x10],xmm0 (32B clear)")
    check(smap[0x2f][2] == "pop" and smap[0x30][1] == "c20400",
          "zero exit pop ebp/ret 4 (symmetric exits)")
    # no out-of-body call/jmp
    bad = [r for r in PIN["seq"].split(NL)
           if r.split("|")[2] in ("call", "jmp") ]
    check(not bad, "zero call/jmp rows in body (pure data movement + gate + rets)")
    # census
    e8, e9, dw = census(START)
    check(["0x%08x" % s for s in e8] == PIN_CENSUS["e8"], "census E8 == %s" % PIN_CENSUS["e8"])
    check(len(e9) == 0, "census E9 == 0")
    check(len(dw) == 0, "census dw == 0 (data channels all zero)")
    # station 0x6f16459d in 0x6f164590 (R263 pinned container; off 0xd)
    s59d_off = int(PIN_ST_59D["off_in_body"], 16)
    check(0x6f16459d - 0x6f164590 == s59d_off, "station 0x6f16459d off-in-body 0x%x" % (0x6f16459d - 0x6f164590))
    o = 0x6f16459d - tva
    bef = TB[o - 12:o].hex()
    aft = TB[o + 5:o + 5 + 12].hex()
    check(bef == PIN_ST_59D["before_hex"], "st 0x6f16459d before %s" % bef)
    check(aft == PIN_ST_59D["after_hex"], "st 0x6f16459d after %s" % aft)
    # container body join (R263 pinned 0x6f164590 own-body)
    S2 = int(PIN_JOIN_59["start"], 16)
    ins2, end2, form2 = body_walk(S2)
    b2 = rb(S2, end2 - S2)
    sha2 = hashlib.sha256(b2).hexdigest()
    check(end2 - S2 == PIN_JOIN_59["size"], "join 0x6f164590 size %d" % (end2 - S2))
    check(form2 == PIN_JOIN_59["form"], "join 0x6f164590 form %s" % form2)
    check(sha2 == PIN_JOIN_59["sha256"], "join 0x6f164590 sha %s" % sha2[:16])
    check(len(ins2) == PIN_JOIN_59["insns_n"], "join 0x6f164590 insns %d" % len(ins2))
    check(fmt_seq(ins2) == PIN_JOIN_59["seq"], "join 0x6f164590 SEQ 8 rows exact")
    # station 0x6f165723 host candidate snapshot (handoff item 4 = own-body another window)
    o = 0x6f165723 - tva
    bef = TB[o - 12:o].hex()
    aft = TB[o + 5:o + 5 + 12].hex()
    check(bef == PIN_ST_723["before_hex"], "st 0x6f165723 before %s" % bef)
    check(aft == PIN_ST_723["after_hex"], "st 0x6f165723 after %s" % aft)
    hh, hend, hkind = None, None, None
    # deterministic re-derivation of host candidate from pinned start
    HSTART = int(PIN_ST_723["host_cand"], 16)
    hin, hend, hkind = body_walk(HSTART)
    check(hend - HSTART == PIN_ST_723["host_size"], "host cand size %d" % (hend - HSTART))
    check(hkind == PIN_ST_723["host_kind"], "host cand kind %s" % hkind)

    A("")
    A("**主面＝0x6f15f920 own-body 全 SEQ（[0x6f15f920,0x6f15f953) 51B/16 条 ret4_cc sha 536f875d…c70f·前邻 "
      "cccccc·尾 ret 后 cc 13B→次体 0x6f15f960·R263 extent/CFG 形态钉四重恒等 join）＝thiscall 单参（ecx=this,"
      "[ebp+8]=out）sockaddr 32B 双槽取取器体逐句＝序言 {55 push ebp/8bec mov ebp,esp 经典 ebp 帧}→门 {837904ff "
      "cmp dword [ecx+4],-1＝−1 哨兵形}→{8b4508 mov eax,[ebp+8]＝out 参取参}→{7417 je 0x6f15f943＝零分支落点}"
      "＝fall-through valid 分支 {f30f6f4118 movdqu xmm0,[ecx+0x18]/f30f7f00 movdqu [eax],xmm0/f30f6f4128 "
      "movdqu xmm0,[ecx+0x28]/f30f7f4010 movdqu [eax+0x10],xmm0＝拷 32B 16B×2 段·源双槽 this+0x18/+0x28 非连"
      "续隔 0x10 域/5d pop ebp/c20400 ret 4}＝零分支（0x6f15f943＝off 0x23）{0f57c0 xorps xmm0,f30f7f00 movdqu "
      "[eax],xmm0/f30f7f4010 movdqu [eax+0x10],xmm0＝out 32B 清零/5d pop ebp/c20400 ret 4}＝两出口对称 "
      "{pop ebp/ret 4}＝体内零 call/jmp 出体＝census E8 恰 2 {0x6f16459d∈0x6f164590 本面（R263 既钉·站内偏 "
      "0xd）/0x6f165723∈宿主沿留域窗}＋E9 0＋dw 0＝R263 census 钉逐位 join")
    A("**站窗＝0x6f16459d before {c9/7508/6a57/e887c0fbff/c3/52} after {c3}＝0x6f164590 主臂尾三字节逐位 join"
      "（R263 既钉 SEQ join 19B/8 条 sha 788e660e…3d51）＝0x6f165723 站 before {568bf175668d8528faffff50}"
      "（宿主候选 0x6f165717 序言 568bf1·jne +0x66·lea eax,[ebp-0x5d8]→push eax＝out 参 [ebp-0x5d8]）after "
      "{8d8520faffffc78520faffff}（lea eax,[ebp-0x5e0]→mov dword [ebp-0x5e0],imm）＝宿主 0x6f165717 124B "
      "ret8_cc 快照＝own-body 归容沿留④（另刀·本窗只钉站窗快照）")
    A("沿留移交（R265 起·按需域窗）＝①0x6f165717 own-body 逐句（0x6f165723 宿主候选·124B ret8_cc 快照已钉）"
      "＝②R263 沿留②0x6f164590 四站宿主域窗深读承原样（BNCS 域另刀）＝③R263 沿留③22B 同构族 7 件＋3B stub "
      "3 件＋b80/bc0/c40/c50 四件承原样（另刀）＝④0x6f15f920 语义归容承 e0341 EV6/L406 口径（sockaddr 取取器"
      "·读法差勘注 R263 已落）＝⑤R263 沿留⑤R262 沿留①②⑤⑥⑦⑧承原样＝**R263 沿留移交①就此闭合（16 条逐句＋"
      "census 三通道＋双站窗落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕")
    A("")
    n_pass = sum(CHECKS)
    print("SELF-CHECK: %d/%d PASS" % (n_pass, len(CHECKS)))
    if FAILS:
        for f in FAILS:
            print("FAIL: " + f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not (args.write or args.check):
        ap.error("need --write or --check")
    main()
    text = NL.join(OUT) + NL
    if args.write:
        io.open(SUMMARY, "w", encoding="utf-8", newline="").write(text)
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        assert h1 == h2, "summary hash mismatch"
        print("summary hash MATCH")
