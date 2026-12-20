# -*- coding: utf-8 -*-
# R282 探针（RENDER-FIXHEAD-EV·probe_render_fixhead_ev.py）：R281 节沿留移交②兑现
# ＝修正头消费面域窗＝bae0（0x6f15bae0 勘正真头）直引 E8 六站＋E9 五站宿主归容定谳
#   （通道 A 墙基 cand_start+wall 十一站＋通道 B 单 cc 无缝一站勘正判别 0x6f8ba8d0）
#   ＋12e0（0x6f1612e0 勘正真头）caller 站 0x6f161a1e 宿主归容定谳（0x6f161a10）
#   ＋0x6f160bf0 修正头既档 join 复验（R281 余力② extent 逐位恒等）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/fixhead-ev-r282/
#   recon1-4/dump_pins.py→facts.json），零手抄；--write 双跑＋--check 复跑同哈希。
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
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-fixhead-ev.txt")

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


def cc_run_fwd(va, cap=512):
    b = rb(va, cap)
    n = 0
    while n < len(b) and b[n] == 0xCC:
        n += 1
    return n


def cc_run_back(va, cap=512):
    o = va2off(secs, va)
    n = 0
    while n < cap and o - 1 - n >= 0 and data[o - 1 - n] == 0xCC:
        n += 1
    return n


def body_walk_canon(start, cap=8000):
    """在档 canonical 规则（R281 probe_render_bandhost_ev.py body_walk 同谱）：
    头撞 cc＝cc_wall 停；ret 且尾随 cc＝retN_cc 闭合停；ret 无 cc 尾＝紧邻续走（记录子界）。"""
    insns, subs, va = [], [], start
    if not rb(start, 1) or rb(start, 1) == bytes([0xCC]):
        return insns, subs, va, "cc_wall"
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, subs, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == bytes([0xCC]):
                return insns, subs, nxt, "ret%s_cc" % ins.op_str
            subs.append((nxt - start, "ret%s_nocc" % ins.op_str))
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, subs, va, "too_long"


def pin_canon(start):
    pre_cc = cc_run_back(start)
    insns, subs, end, form = body_walk_canon(start)
    post_cc = cc_run_fwd(end)
    size = end - start
    blob = rb(start, size)
    prev_tail3 = rb(start - 3, 3).hex()
    return {
        "start": start, "end": end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": prev_tail3,
        "post_cc": post_cc, "next_head8": rb(end + post_cc, 8).hex(),
        "head8": rb(start, 8).hex(),
    }, insns, subs


def host_channel_a(site, cap_back=0x8000):
    """R281 配方：站前 run>=2 cc 墙 → cand_start(墙起点)+wall = 真头。"""
    o = va2off(secs, site)
    run = back = wall = 0
    cand = None
    while back < cap_back:
        if o - 1 - back < 0:
            break
        if data[o - 1 - back] == 0xCC:
            run += 1
        else:
            if run >= 2:
                cand = o - back
                wall = run
                break
            run = 0
        back += 1
    if cand is None:
        return None
    return {"cand_start": cand_va(cand), "wall": wall, "head": cand_va(cand) + wall}


def cand_va(off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return sva + (off - raw)
    return None


def host_channel_b(site, cap_back=0x8000):
    """本窗配方 B：站前第一个 cc run（任意长度）之后的第一个非 cc 字节 = 体头候选。
    适用于单 cc(int3) 分隔的无缝体（通道 A run>=2 规则在此跨体）。"""
    o = va2off(secs, site)
    back = 0
    while back < cap_back:
        if o - 1 - back < 0:
            return None
        if data[o - 1 - back] == 0xCC:
            j = back
            while data[o - 1 - j] == 0xCC:
                j += 1
            head_off = o - j + 1  # first non-cc after the run (o-j is the last cc)
            return {"head": cand_va(head_off), "sep_cc": j - back}
        back += 1
    return None


def on_stream(head, site):
    return any(ins.address == site for ins in md.disasm(rb(head, site - head + 16), head))


def station_window(site, before=12, after=6):
    return {"before_hex": rb(site - before, before).hex(),
            "after_hex": rb(site + 5, after).hex()}


# ================= PIN 常量（自 facts.json 机械读数注入·零手抄） =================
# 12 宿主 extent（全 sha 64 hex·start/end/size/insns/form/pre/post/prev3/next8/head8）
HOSTS_PIN = {
    0x6f15c860: dict(end=0x6F15C8B7, size=87, insns=27, form="ret_cc",
                     sha="5b97c872085f185b25dfc858bb29aef0967dc9734a615c2354144365a816180f",
                     pre=8, post=9, prev3="cccccc", next8="e9cbf0ffffcccccc", head8="558bec6aff68fea5"),
    0x6f15d1c0: dict(end=0x6F15D1EB, size=43, insns=18, form="ret4_cc",
                     sha="7c158349a4cc0e4d3a7d09c01bcf35a61d9a14e54aeb9811625b3a427435c5ee",
                     pre=5, post=5, prev3="cccccc", next8="558bec6aff6806a7", head8="558bec568bf1e815"),
    0x6f15df40: dict(end=0x6F15E87B, size=2363, insns=644, form="ret4_cc",
                     sha="572fa54e8fccdb6103a2bd42fa855e24ef9f21e7646e973b8635c88433b93be8",
                     pre=3, post=5, prev3="cccccc", next8="ffb14c050000ff15", head8="558bec6aff68efa7"),
    0x6f162a50: dict(end=0x6F162C3F, size=495, insns=130, form="ret4_cc",
                     sha="babd20e6f747d8485317c832b22074ca02b9609dba3e9628e9d5ca84e8bcbf21",
                     pre=6, post=1, prev3="cccccc", next8="558bec56576a0068", head8="558bec6aff68e3a8"),
    0x6f165d40: dict(end=0x6F166219, size=1241, insns=340, form="ret4_cc",
                     sha="0e09bbf0127df72d0297aab7292cbf66509035751fea128891f206a46e1560b9",
                     pre=11, post=7, prev3="cccccc", next8="558bec83ec10568b", head8="558bec6aff686ea9"),
    0x6f166fe0: dict(end=0x6F167323, size=835, insns=216, form="ret4_cc",
                     sha="03c78cbb2f3c8a16cbcfee19624718c0029cc22c32b501b2305537d050b06e45",
                     pre=14, post=13, prev3="cccccc", next8="8bd1568b3285f674", head8="558bec6aff685eaa"),
    0x6f8ba5f0: dict(end=0x6F8BA619, size=41, insns=10, form="cc_wall",
                     sha="572f79eaa81b92cdf36a95f83cdf44eaa3e99e5e4bbc786df45cd702ee121b6a",
                     pre=15, post=7, prev3="cccccc", next8="8b4df083c108e9c5", head8="8b4df081c1100300"),
    0x6f8ba7b0: dict(end=0x6F8BA817, size=103, insns=22, form="cc_wall",
                     sha="1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283",
                     pre=15, post=9, prev3="cccccc", next8="8b45f0508b45ec50", head8="8d8d9cfcffffe9a5"),
    0x6f8ba8d0: dict(end=0x6F8BA90B, size=59, insns=14, form="cc_wall",
                     sha="67fbb5dfaa743e0168824ca2cc1722beb904f5f78cb8e72c8e7bef99bcc5d249",
                     pre=1, post=5, prev3="ebffcc", next8="8d4de4e9c80c8aff", head8="8d8d9cfcffffe985"),
    0x6f8ba950: dict(end=0x6F8BA996, size=70, insns=16, form="cc_wall",
                     sha="e800ebbe151d1d172b898835be9ca158858bff16a9802f24b1c4b5d67ae750cf",
                     pre=5, post=10, prev3="cccccc", next8="8b45f0508b45ec50", head8="8d8d9cfcffffe905"),
    0x6f8baa40: dict(end=0x6F8BAA86, size=70, insns=16, form="cc_wall",
                     sha="3aec0672cc8f2215aa7e577626440f529d5ea20e7b4fca68ba6654c7ec0e694c",
                     pre=4, post=10, prev3="cccccc", next8="8b4df083c104e925", head8="8d8d9cfcffffe915"),
    0x6f161a10: dict(end=0x6F161AAC, size=156, insns=64, form="ret0xc_cc",
                     sha="1f0a9a1121f64ec17d21173e4ee1460f82699a594ea735d9c7c256a5e479d14c",
                     pre=11, post=4, prev3="cccccc", next8="558bec83ec245657", head8="558bec53568bf157"),
}
# 通道 A 失败站的 A 候选 extent（0x6f8ba890·walked extent 不含站＝勘正判别前提）
CH_A_FAIL_CAND_PIN = dict(start=0x6f8ba890, end=0x6F8BA8CF, size=63, insns=17, form="cc_wall",
                          sha="24efc924224fa5af")
# 三靶 R281 既档 PIN（join 基）
TGT_BAE0 = dict(size=162, insns=53, form="cc_wall",
                sha="677b78cea5d9db79387e8f0ca6a2a5b258330add46f99f672809052afe57b7f9",
                pre=0, post=14, prev3="e55dc3")
TGT_12E0 = dict(size=85, insns=36, form="ret_cc",
                sha="ee48f3cf48251e0bffdca5bb7b18959dc5eebd532b08abf527593374b599a1c7",
                pre=0, post=11, prev3="e55dc3")
TGT_160BF0 = dict(size=717, insns=188, form="ret4_cc",
                  sha="1ee6b0efbf2fb2bdb211db34d2fdd8064df683e968ee159572471a680418a4ba",
                  pre=2, post=3, prev3="00cccc", next8="b804000000c3cccc")
# 12 站（站窗＋opcode/rel/target）
SITES_E8 = [0x6f15c8a2, 0x6f15d1c6, 0x6f15e856, 0x6f162c1a, 0x6f1661ab, 0x6f1672fe]
SITES_E9 = [0x6f8ba5f9, 0x6f8ba7ea, 0x6f8ba8de, 0x6f8ba969, 0x6f8baa59]
SITE_12E0 = 0x6f161a1e
SITE_PIN = {
    0x6f15c8a2: dict(opc="e8", target=0x6F15BAE0, before12="8e10030000c745fcffffffff", after6="8b4df464890d"),
    0x6f15d1c6: dict(opc="e8", target=0x6F15BAE0, before12="00cccccccccc558bec568bf1", after6="f64508017413"),
    0x6f15e856: dict(opc="e8", target=0x6F15BAE0, before12="00008d4dacc745fcffffffff", after6="33c08b4df464"),
    0x6f162c1a: dict(opc="e8", target=0x6F15BAE0, before12="ffff8d4dacc745fcffffffff", after6="33c08b4df464"),
    0x6f1661ab: dict(opc="e8", target=0x6F15BAE0, before12="ffff8d4dacc745fcffffffff", after6="33c08b4df464"),
    0x6f1672fe: dict(opc="e8", target=0x6F15BAE0, before12="ffff8d4dacc745fcffffffff", after6="33c08b4df464"),
    0x6f8ba5f9: dict(opc="e9", target=0x6F15BAE0, before12="cccccc8b4df081c110030000", after6="8b5424088d42"),
    0x6f8ba7ea: dict(opc="e9", target=0x6F15BAE0, before12="60fcffffe9e9188aff8d4dac", after6="8b5424088d42"),
    0x6f8ba8de: dict(opc="e9", target=0x6F15BAE0, before12="9cfcffffe9851f8aff8d4dac", after6="8b5424088d42"),
    0x6f8ba969: dict(opc="e9", target=0x6F15BAE0, before12="90fcffffe93a0e8aff8d4dac", after6="8b5424088d42"),
    0x6f8baa59: dict(opc="e9", target=0x6F15BAE0, before12="90fcffffe94a0d8aff8d4dac", after6="8b5424088d42"),
    0x6f161a1e: dict(opc="e8", target=0x6F1612E0, before12="ec53568bf157837e24ff7505", after6="8b5d088bce8b"),
}
# 站→宿主头映射（通道 A 十一站＋通道 B 一站）
SITE_HOST = {
    0x6f15c8a2: (0x6f15c860, "A"), 0x6f15d1c6: (0x6f15d1c0, "A"),
    0x6f15e856: (0x6f15df40, "A"), 0x6f162c1a: (0x6f162a50, "A"),
    0x6f1661ab: (0x6f165d40, "A"), 0x6f1672fe: (0x6f166fe0, "A"),
    0x6f8ba5f9: (0x6f8ba5f0, "A"), 0x6f8ba7ea: (0x6f8ba7b0, "A"),
    0x6f8ba8de: (0x6f8ba8d0, "B"), 0x6f8ba969: (0x6f8ba950, "A"),
    0x6f8baa59: (0x6f8baa40, "A"), 0x6f161a1e: (0x6f161a10, "A"),
}
# 站在宿主内偏移
SITE_OFF = {
    0x6f15c8a2: 0x42, 0x6f15d1c6: 0x06, 0x6f15e856: 0x916, 0x6f162c1a: 0x1ca,
    0x6f1661ab: 0x46b, 0x6f1672fe: 0x31e, 0x6f8ba5f9: 0x09, 0x6f8ba7ea: 0x3a,
    0x6f8ba8de: 0x0e, 0x6f8ba969: 0x19, 0x6f8baa59: 0x19, 0x6f161a1e: 0x0e,
}
# E9 五宿主尾跳链（off,target）＋imm 名字面量（域词不猜·机读登记）
E9_JMPS = {
    0x6f8ba5f0: [(9, 0x6F15BAE0)],
    0x6f8ba7b0: [(6, 0x6F15C860), (17, 0x6F15B660), (28, 0x6F15C0D0), (39, 0x6F15B660), (50, 0x6F15C0D0), (58, 0x6F15BAE0)],
    0x6f8ba8d0: [(6, 0x6F15C860), (14, 0x6F15BAE0)],
    0x6f8ba950: [(6, 0x6F15C860), (17, 0x6F15B7A0), (25, 0x6F15BAE0)],
    0x6f8baa40: [(6, 0x6F15C860), (17, 0x6F15B7A0), (25, 0x6F15BAE0)],
}
E9_IMM = {0x6f8ba5f0: "0x6fada8c4", 0x6f8ba7b0: "0x6fadac54", 0x6f8ba8d0: "0x6fadad38",
          0x6f8ba950: "0x6fadad04", 0x6f8baa40: "0x6fadad74"}
# 同构族三件 out61（E9 尾跳靶·61B/22 ret_cc·零在档 extent 级登记不展开）
OUT61_PIN = {
    0x6f15b660: dict(sha="4375f3b4803c90b3cb65bacff0a5fbc3a75a22c9bf619d6e29f5a7aadf4c6e4b", head8="568bf1e808c20000"),
    0x6f15b7a0: dict(sha="43cc0bb0a34d0fa6b44ff12f743edddad188ae18c5aacbabddf8bbec1d1ab42b", head8="568bf1e818c30000"),
    0x6f15c0d0: dict(sha="5ab94047aadbfcc1f366a3fd075ecea24e956678f7c5fa5a8a0bb31372d3065b", head8="568bf1e8b8b80000"),
}
# E8 六宿主出站 call 表（off,target）
E8_CALLS = {
    0x6f15c860: [(48, 0x6F15ED60), (66, 0x6F15BAE0)],
    0x6f15d1c0: [(6, 0x6F15BAE0), (31, 0x6F1205CE)],
    0x6f15df40: [(87, 0x6F15A430), (258, 0x6F167B10), (276, 0x6F167B10), (748, 0x6F15CAE0), (763, 0x6F1205CE), (774, 0x6F1600B0), (859, 0x6F120622), (1149, 0x6F15ED60), (1242, 0x6F15DC80), (1419, 0x6F15DC80), (1476, 0x6F15DC80), (1559, 0x6F167B10), (1577, 0x6F167B10), (1703, 0x6F165460), (2112, 0x6F15CAE0), (2127, 0x6F1205CE), (2134, 0x6F1600B0), (2293, 0x6F1600B0), (2311, 0x6F15ED60), (2326, 0x6F15BAE0), (2352, 0x6F771125)],
    0x6f162a50: [(87, 0x6F15A430), (118, 0x6F15ED60), (169, 0x6F15DD10), (218, 0x6F15CB90), (233, 0x6F1205CE), (257, 0x6F15DD10), (315, 0x6F15DD10), (401, 0x6F165460), (425, 0x6F1600B0), (443, 0x6F15ED60), (458, 0x6F15BAE0), (484, 0x6F771125)],
    0x6f165d40: [(115, 0x6F15A430), (165, 0x6F15ED60), (232, 0x6F15DD10), (281, 0x6F15CB90), (296, 0x6F1205CE), (320, 0x6F15DD10), (378, 0x6F15DD10), (521, 0x6F15DDA0), (581, 0x6F162280), (693, 0x6F15DDA0), (745, 0x6F15DDA0), (889, 0x6F1604A0), (925, 0x6F165460), (1098, 0x6F1600B0), (1116, 0x6F15ED60), (1131, 0x6F15BAE0), (1157, 0x6F771125)],
    0x6f166fe0: [(92, 0x6F15A430), (180, 0x6F15ED60), (273, 0x6F15DDA0), (337, 0x6F162280), (439, 0x6F15DDA0), (502, 0x6F15DDA0), (577, 0x6F1604A0), (612, 0x6F165460), (765, 0x6F1600B0), (783, 0x6F15ED60), (798, 0x6F15BAE0), (824, 0x6F771125)],
}


def assert_host_pin(head, tag):
    p, _, _ = pin_canon(head)
    P = HOSTS_PIN[head]
    ok = True
    ok &= check(p["size"] == P["size"], "%s size %d!=%d" % (tag, p["size"], P["size"]))
    ok &= check(p["insns_n"] == P["insns"], "%s insns %d!=%d" % (tag, p["insns_n"], P["insns"]))
    ok &= check(p["form"] == P["form"], "%s form %s!=%s" % (tag, p["form"], P["form"]))
    ok &= check(p["sha256"] == P["sha"], "%s sha mismatch" % tag)
    ok &= check(p["end"] == P["end"], "%s end 0x%x!=0x%x" % (tag, p["end"], P["end"]))
    ok &= check(p["pre_cc"] == P["pre"], "%s pre_cc %d!=%d" % (tag, p["pre_cc"], P["pre"]))
    ok &= check(p["post_cc"] == P["post"], "%s post_cc %d!=%d" % (tag, p["post_cc"], P["post"]))
    ok &= check(p["prev_tail3"] == P["prev3"], "%s prev_tail3 %s!=%s" % (tag, p["prev_tail3"], P["prev3"]))
    ok &= check(p["next_head8"] == P["next8"], "%s next_head8 mismatch" % tag)
    ok &= check(p["head8"] == P["head8"], "%s head8 mismatch" % tag)
    return ok, p


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    A("[S0] 基线")
    disk = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check(disk == GAME_DLL_SHA256, "Game.dll sha mismatch")
    A("  Game.dll sha256 == e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a == GAME_DLL_SHA256 join")

    A("[S1] 三靶 R281 既档 join（修正头 extent 逐位恒等·零漂移）")
    for tgt, P, name in ((0x6f15bae0, TGT_BAE0, "bae0"), (0x6f1612e0, TGT_12E0, "12e0"), (0x6f160bf0, TGT_160BF0, "160bf0")):
        p, _, _ = pin_canon(tgt)
        ok = True
        ok &= check(p["size"] == P["size"], "%s size" % name)
        ok &= check(p["insns_n"] == P["insns"], "%s insns" % name)
        ok &= check(p["form"] == P["form"], "%s form" % name)
        ok &= check(p["sha256"] == P["sha"], "%s sha" % name)
        ok &= check(p["pre_cc"] == P["pre"], "%s pre_cc" % name)
        ok &= check(p["post_cc"] == P["post"], "%s post_cc" % name)
        ok &= check(p["prev_tail3"] == P["prev3"], "%s prev_tail3" % name)
        if "next8" in P:
            ok &= check(p["next_head8"] == P["next8"], "%s next_head8" % name)
        A("  0x%08x %s  %dB  %d insns  form=%s  sha=%s…  pre=%d post=%d prev3=%s  JOIN281==LIVE 零漂移"
          % (tgt, name, p["size"], p["insns_n"], p["form"], p["sha256"][:16], p["pre_cc"], p["post_cc"], p["prev_tail3"]))

    A("[S2] bae0 直引 E8 六站宿主归容定谳（通道 A 墙基 cand+wall·membership+线性流双通道）")
    for site in SITES_E8:
        head, ch = SITE_HOST[site]
        SP = SITE_PIN[site]
        w = station_window(site)
        ok = True
        ok &= check(rb(site, 1).hex() == SP["opc"], "site 0x%08x opcode" % site)
        rel = struct.unpack_from("<i", rb(site, 5), 1)[0]
        ok &= check(site + 5 + rel == SP["target"], "site 0x%08x target" % site)
        ok &= check(SP["target"] == 0x6f15bae0, "site 0x%08x target==bae0" % site)
        ok &= check(w["before_hex"] == SP["before12"], "site 0x%08x before12" % site)
        ok &= check(w["after_hex"] == SP["after6"], "site 0x%08x after6" % site)
        hc = host_channel_a(site)
        ok &= check(hc is not None and hc["head"] == head, "site 0x%08x channel-A head" % site)
        _, hp = assert_host_pin(head, "host 0x%08x" % head)
        ok &= check(hp["start"] <= site < hp["end"], "site 0x%08x membership" % site)
        ok &= check(on_stream(head, site), "site 0x%08x on_stream" % site)
        ok &= check(site - head == SITE_OFF[site], "site 0x%08x off" % site)
        A("  site 0x%08x  E8->bae0  ->  host 0x%08x  %dB  %d insns  form=%s  sha=%s…  pre=%d post=%d  off=0x%x  member=T stream=T  CH=%s(wall=%d)"
          % (site, head, hp["size"], hp["insns_n"], hp["form"], hp["sha256"][:16], hp["pre_cc"], hp["post_cc"], site - head, ch, hc["wall"] if hc else -1))

    A("[S3] bae0 直引 E9 五站宿主归容定谳（通道 A 四站＋通道 B 单 cc 无缝一站）")
    for site in SITES_E9:
        head, ch = SITE_HOST[site]
        SP = SITE_PIN[site]
        w = station_window(site)
        ok = True
        ok &= check(rb(site, 1).hex() == SP["opc"], "site 0x%08x opcode" % site)
        rel = struct.unpack_from("<i", rb(site, 5), 1)[0]
        ok &= check(site + 5 + rel == SP["target"] == 0x6f15bae0, "site 0x%08x target" % site)
        ok &= check(w["before_hex"] == SP["before12"], "site 0x%08x before12" % site)
        ok &= check(w["after_hex"] == SP["after6"], "site 0x%08x after6" % site)
        if ch == "A":
            hc = host_channel_a(site)
            ok &= check(hc is not None and hc["head"] == head, "site 0x%08x channel-A head" % site)
        else:
            hb = host_channel_b(site)
            ok &= check(hb is not None and hb["head"] == head, "site 0x%08x channel-B head" % site)
            ok &= check(hb is not None and hb["sep_cc"] == 1, "site 0x%08x channel-B sep_cc==1" % site)
        _, hp = assert_host_pin(head, "host 0x%08x" % head)
        ok &= check(hp["start"] <= site < hp["end"], "site 0x%08x membership" % site)
        ok &= check(on_stream(head, site), "site 0x%08x on_stream" % site)
        ok &= check(site - head == SITE_OFF[site], "site 0x%08x off" % site)
        A("  site 0x%08x  E9->bae0  ->  host 0x%08x  %dB  %d insns  form=%s  sha=%s…  pre=%d post=%d  off=0x%x  member=T stream=T  CH=%s"
          % (site, head, hp["size"], hp["insns_n"], hp["form"], hp["sha256"][:16], hp["pre_cc"], hp["post_cc"], site - head, ch))

    A("[S4] 12e0 caller 站 0x6f161a1e 宿主归容定谳（通道 A）")
    site = SITE_12E0
    head, _ = SITE_HOST[site]
    SP = SITE_PIN[site]
    w = station_window(site)
    check(rb(site, 1).hex() == SP["opc"], "12e0-caller opcode")
    rel = struct.unpack_from("<i", rb(site, 5), 1)[0]
    check(site + 5 + rel == SP["target"] == 0x6f1612e0, "12e0-caller target")
    check(w["before_hex"] == SP["before12"], "12e0-caller before12")
    check(w["after_hex"] == SP["after6"], "12e0-caller after6")
    hc = host_channel_a(site)
    check(hc is not None and hc["head"] == head, "12e0-caller channel-A head")
    _, hp = assert_host_pin(head, "host 0x6f161a10")
    _, _insns, _ = pin_canon(head)
    check(hp["start"] <= site < hp["end"], "12e0-caller membership")
    check(on_stream(head, site), "12e0-caller on_stream")
    check(site - head == SITE_OFF[site], "12e0-caller off")
    # 哨兵门形（机读）：cmp dword [esi+0x24], -1 → jne → call 12e0
    near = [x for x in _insns if x[0] <= site - head][-4:]
    check(near[1][2] == "cmp" and near[1][3].startswith("dword ptr [esi + 0x24]"), "12e0-caller sentinel cmp shape")
    check(near[2][2] == "jne", "12e0-caller jne shape")
    A("  site 0x%08x  E8->12e0  ->  host 0x%08x  %dB  %d insns  form=%s  sha=%s…  pre=%d post=%d  off=0x%x  member=T stream=T  CH=A(wall=%d)  哨兵门形 cmp [esi+0x24],-1→jne→call"
      % (site, head, hp["size"], hp["insns_n"], hp["form"], hp["sha256"][:16], hp["pre_cc"], hp["post_cc"], site - head, hc["wall"] if hc else -1))

    A("[S5] 0x6f8ba8de 站双通道勘正判别（A 候选 member False＝判别前提·B 真头 member True）")
    ha = host_channel_a(0x6f8ba8de)
    check(ha is not None and ha["head"] == 0x6f8ba890, "0x6f8ba8de channel-A candidate==0x6f8ba890")
    pa, _, _ = pin_canon(0x6f8ba890)
    check(pa["size"] == CH_A_FAIL_CAND_PIN["size"], "A-cand size")
    check(pa["insns_n"] == CH_A_FAIL_CAND_PIN["insns"], "A-cand insns")
    check(pa["form"] == CH_A_FAIL_CAND_PIN["form"], "A-cand form")
    check(pa["sha256"].startswith(CH_A_FAIL_CAND_PIN["sha"]), "A-cand sha")
    check(not (pa["start"] <= 0x6f8ba8de < pa["end"]), "A-cand membership==False（walked extent 截断在站前）")
    hb = host_channel_b(0x6f8ba8de)
    check(hb is not None and hb["head"] == 0x6f8ba8d0 and hb["sep_cc"] == 1, "channel-B head==0x6f8ba8d0 sep_cc==1")
    _, pb = assert_host_pin(0x6f8ba8d0, "B-head 0x6f8ba8d0")
    check(pb["start"] <= 0x6f8ba8de < pb["end"], "B-head membership==True")
    check(pb["pre_cc"] == 1, "B-head pre_cc==1（单 cc int3 分隔无缝体）")
    A("  A 候选 0x6f8ba890  63B  17 insns  cc_wall  sha=%s…  walked extent [0x6f8ba890,0x6f8ba8cf) 站 dist 0x4e 在外＝member F"
      % pa["sha256"][:16])
    A("  B 真头 0x6f8ba8d0  59B  14 insns  cc_wall  sha=%s…  [0x6f8ba8d0,0x6f8ba90b) 站 off 0xe member T  pre_cc=1 单 cc 无缝"
      % pb["sha256"][:16])

    A("[S6] E9 五宿主尾跳链＋imm 名字面量（域词不猜·机读登记）")
    for head, P_jmps in E9_JMPS.items():
        _, insns, _ = pin_canon(head)
        got = [(o, int(op, 16)) for o, hh, m, op in insns
               if m == "jmp" and op.startswith("0x") and not op.startswith("0x6f771234")]
        ok = check(got == P_jmps, "E9 host 0x%08x tailjmp table" % head)
        imm = [op.split(", ")[1] for o, hh, m, op in insns if m == "mov" and op.startswith("eax, 0x6fad")]
        ok &= check(imm == [E9_IMM[head]], "E9 host 0x%08x imm" % head)
        A("  host 0x%08x  尾跳链 %s  imm %s" % (head, " ".join("0x%x→0x%08x" % (o, t) for o, t in got), E9_IMM[head]))

    A("[S7] E9 尾跳靶同构族三件 extent 级（61B/22 ret_cc·零在档登记不展开）")
    for head, P in OUT61_PIN.items():
        p, _, _ = pin_canon(head)
        ok = check(p["size"] == 61, "out61 0x%08x size" % head)
        ok &= check(p["insns_n"] == 22, "out61 0x%08x insns" % head)
        ok &= check(p["form"] == "ret_cc", "out61 0x%08x form" % head)
        ok &= check(p["sha256"] == P["sha"], "out61 0x%08x sha" % head)
        ok &= check(p["head8"] == P["head8"], "out61 0x%08x head8" % head)
        A("  0x%08x  61B  22 insns  ret_cc  sha=%s…  head8=%s" % (head, p["sha256"][:16], p["head8"]))

    A("[S8] E8 六宿主出站 call 表（extent 内全 E8 通道·靶集合登记不展开）")
    for head, P_calls in E8_CALLS.items():
        _, insns, _ = pin_canon(head)
        got = [(o, int(op, 16)) for o, hh, m, op in insns
               if m == "call" and op.startswith("0x")]
        check(got == P_calls, "E8 host 0x%08x call table" % head)
        A("  host 0x%08x  E8 出站 %d 靶 %d 值  %s" % (
            head, len(got), len(set(t for _, t in got)),
            " ".join("0x%x→0x%08x" % (o, t) for o, t in got)))

    A("[S9] E8 四大宿主共同尾段模式（call ed60 → lea ecx,[ebp-0x54] → mov [ebp-4],-1 → call bae0 → call 0x6f771125·off 差 0x19 恒定）")
    for head, call_off, bae_off in ((0x6f15df40, 2311, 2326), (0x6f162a50, 443, 458), (0x6f165d40, 1116, 1131), (0x6f166fe0, 783, 798)):
        check(bae_off - call_off == 15, "host 0x%08x tail off gap" % head)
        _, insns, _ = pin_canon(head)
        by_off = {o: (m, op) for o, hh, m, op in insns}
        m1 = by_off[call_off]
        check(m1[0] == "call" and int(m1[1], 16) == 0x6f15ed60, "host 0x%08x call ed60" % head)
        m3 = by_off[call_off + 8]
        check(m3[0] == "mov" and m3[1] == "dword ptr [ebp - 4], 0xffffffff", "host 0x%08x mov [ebp-4],-1" % head)
        m4 = by_off[bae_off]
        check(m4[0] == "call" and int(m4[1], 16) == 0x6f15bae0, "host 0x%08x call bae0" % head)
        A("  host 0x%08x  off 0x%x call 0x6f15ed60 → lea ecx,[ebp-0x54] → off 0x%x mov [ebp-4],-1 → off 0x%x call bae0（gap 0xf）" % (head, call_off, call_off + 8, bae_off))

    n_pass = sum(CHECKS)
    total = len(CHECKS)
    A("")
    A("SELF-CHECK %d/%d %s" % (n_pass, total, "ALL PASS" if not FAILS else "FAIL"))
    if FAILS:
        for f in FAILS[:40]:
            print("FAIL:", f)

    if args.write:
        body = NL.join(OUT) + NL
        with open(SUMMARY, "wb") as fh:
            fh.write(body.encode("utf-8"))
        print("summary written:", SUMMARY)
        print("summary sha256:", hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if not FAILS else 1


if __name__ == "__main__":
    sys.exit(main())
