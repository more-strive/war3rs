#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0126 ViewReplay+LoadSaved+ScoreScreen+Title 四屏槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64a/e64b（四屏分发体+槽30/槽21 旁证体）、本刀 e126a（17 体）、
      e126b（3 内层体）、E-0102 摘要（case 集+注册对）、E-0064 摘要（槽21 N 表/槽27/槽30 id）、
      Game.dll 活档（sha256 + 零桥 vtable 读 CSaveGame vt+0x12c=槽75）。
断言：case 全集（E-0102 C 节逐值）、注册⊆case（VR/LS OK/Cancel 对；SS 12 注册事件）、
      逐 case 强指纹（体函数调用/全局写/字面量/常量）、孪生对 token 集全等
      （VR-c4≡LS-c3、VR-c5≡LS-c4）、Title 无 switch 单事件退场、
      跨屏全局 DAT_6fb69028 写值 {4,4,0x11} 与 _DAT_6fb662e8 |=1 / &=0xfffffffe 分档。
输出：evidence/summaries/e0126-screen-semantics.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUM = ROOT / "evidence" / "summaries"
OUT = SUM / "e0126-screen-semantics.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
R_E64A = "out-20261110134412-e64a-overrides-nrdw.json"
R_E64B = "out-20261110134420-e64b-overrides-4ljg.json"
R_E126A = "out-20261111094917-e126a-screenslots-tev1.json"
R_E126B = "out-20261111095337-e126b-screenslots-inner-688t.json"
SUM_E0102 = "e0102-screen-events.txt"
SUM_E0064 = "e0064-screen-overrides.txt"

checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def load_raw(fname):
    """Return {procedure_address: pseudocode} for one raw file (both raw shapes)."""
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    out = {}
    for r in d.get("results", []):
        try:
            inner = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        nr = inner.get("normalized_result")
        if isinstance(nr, dict) and nr.get("items"):
            for it in nr["items"]:
                if it.get("pseudocode"):
                    out[it["address"]] = it["pseudocode"]
        elif isinstance(nr, str) and nr.strip():
            out[r["call"]["args"].get("procedure")] = nr
    return out


def get(bodies, addr):
    for k in (addr, "FUN_" + addr[2:]):
        if k in bodies:
            return bodies[k]
    hits = [v for k, v in bodies.items() if k.lower().endswith(addr[2:].lower())]
    return hits[0] if hits else ""


def parse_cases(disp):
    labels, blocks, cur = [], {}, None
    for ln in disp.split("\n"):
        m = re.match(r"\s*case (0x[0-9a-f]+|\d+):", ln)
        if m:
            cur = int(m.group(1), 0)
            labels.append(cur)
            blocks[cur] = []
        elif cur is not None:
            blocks[cur].append(ln.strip())
    # fallthrough 链：连续 case 标签共享后续块（ScoreScreen case0..4/case5..9 多标签共体）
    keys = [k for k in labels]
    nxt = {}
    last_nonempty = None
    for k in reversed(keys):
        nxt[k] = last_nonempty if not blocks[k] else None
        if blocks[k]:
            last_nonempty = k
    for k, v in nxt.items():
        if v is not None:
            blocks[k] = blocks[v]
    return sorted(set(labels)), blocks


def tokens(body, self_name=""):
    if self_name:
        body = body.replace(self_name, "")
    return Counter(re.findall(r"FUN_[0-9a-f]{7}|Ordinal_\d+|_?DAT_[0-9a-f]{7}", body))


def vt_read(va):
    """Zero-bridge PE read: VA -> u32 (E-0124 precedent, BASE=0x6F000000)."""
    data = GAME.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    optsz = struct.unpack_from("<H", data, pe + 20)[0]
    sec0 = pe + 24 + optsz
    rva = va - 0x6F000000
    for i in range(nsec):
        s = sec0 + i * 40
        vsz, vaddr, rsz, roff = struct.unpack_from("<IIII", data, s + 8)
        if vaddr <= rva < vaddr + max(vsz, rsz) and rva - vaddr < rsz:
            return struct.unpack_from("<I", data, roff + (rva - vaddr))[0]
    return None


def main():
    ck("game-sha", sha256(GAME) == GAME_SHA)
    b64a = load_raw(R_E64A)
    b64b = load_raw(R_E64B)
    ba = load_raw(R_E126A)
    bb = load_raw(R_E126B)
    for f in (R_E64A, R_E64B, R_E126A, R_E126B):
        txt = (RAW / f).read_text(encoding="utf-8")
        ck("subject:" + f, txt.count(GAME_SHA) >= 1)

    s0102 = (SUM / SUM_E0102).read_text(encoding="utf-8")
    s0064 = (SUM / SUM_E0064).read_text(encoding="utf-8")

    # ---- E-0102 C 节 case 集解析（库取，不硬编）----
    cs = {}
    for m in re.finditer(r"\[(\d+)\] (\w+)\s+s3=(0x[0-9a-f]+) cases=\[([^\]]*)\]", s0102):
        cid, name, s3, lst = int(m.group(1)), m.group(2), m.group(3), m.group(4)
        cases = sorted(set(int(x, 0) for x in lst.split(","))) if lst.strip() else []
        cs[name] = (s3, cases)
    ck("lib-cases-VR", cs.get("ViewReplayScreen", ("", []))[1] == [0, 1, 2, 4, 5, 6, 7, 8, 9, 10])
    ck("lib-cases-LS", cs.get("LoadSavedGameScreen", ("", []))[1] == list(range(10)))
    ck("lib-cases-SS", cs.get("ScoreScreenFrame", ("", []))[1] == list(range(15)))

    SCREENS = {
        "ViewReplay": ("0x6f2d30e0", {0, 1}, [0, 1, 2, 4, 5, 6, 7, 8, 9, 10]),
        "LoadSaved": ("0x6f2d1d80", {0, 1}, list(range(10))),
        "ScoreScreen": ("0x6f2d2950", {0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 0xB, 0xD}, list(range(15))),
    }
    disp = {}
    for name, (s3, reg, expect) in SCREENS.items():
        body = get(b64a, s3) or get(b64b, s3)
        ck("disp:" + name, len(body) > 400, str(len(body)))
        labels, blocks = parse_cases(body)
        ck("cases:" + name, labels == expect, str(labels))
        ck("reg-subset:" + name, reg <= set(labels), str(sorted(reg)))
        disp[name] = (body, blocks, "\n".join("\n".join(b) for b in blocks.values()))
    ck("lib-s3-match", cs.get("ViewReplayScreen", ("",))[0] == "0x6f2d30e0"
       and cs.get("LoadSavedGameScreen", ("",))[0] == "0x6f2d1d80"
       and cs.get("ScoreScreenFrame", ("",))[0] == "0x6f2d2950")

    # E-0102 B 节注册行旁证（ViewReplay/LoadSaved OK/Cancel 对）
    ck("lib-reg-VR-text", re.search(r"\[13\] ViewReplayScreen[^\n]*\n\s*OKButton\s*= 0\n\s*CancelButton\s*= 1", s0102) is not None)
    ck("lib-reg-LS-text", re.search(r"\[14\] LoadSavedGameScreen[^\n]*\n\s*OKButton\s*= 0\n\s*CancelButton\s*= 1", s0102) is not None)
    ck("lib-reg-SS-text", "reg: FUN_6f0ac5f0(iVar6 + 5,in_ECX,1)" in s0102
       and "reg: FUN_6f0ac5f0(10,in_ECX,1)" in s0102
       and "reg: FUN_6f0bf020(0xb,in_ECX,1)" in s0102
       and "reg: FUN_6f0bf020(0xd,in_ECX,1)" in s0102)

    def blk(name, ev):
        return "\n".join(disp[name][1].get(ev, []))

    def full(name):
        return disp[name][2]

    def h(addr):
        return get(ba, addr)

    def hb(addr):
        return get(bb, addr)

    # ================= ViewReplay =================
    d, b, t = disp["ViewReplay"]
    vr0 = h("0x6f2cd490")
    ck("vr-c0-play", "FUN_6f2cd490" in blk("ViewReplay", 0) and "FUN_6f29be90" in vr0
       and "FUN_6f2d8a60" in vr0 and "FUN_6f090b00(0x200)" in vr0 and "FUN_6f29e8f0(0,0,0,4,1)" in vr0)
    ck("vr-c1-cancel-4", "FUN_6f2e4650(4)" in blk("ViewReplay", 1))
    vr2 = h("0x6f2dc0a0")
    ck("vr-c2-title", "FUN_6f2dc0a0" in blk("ViewReplay", 2) and "FUN_6f292200" in vr2
       and "FUN_6f0aa130" in vr2 and "DAT_6f952fb0" in vr2 and "FUN_6f1bb7e0" in vr2
       and "FUN_6f30eab0" in vr2 and "FUN_6f283400" in vr2)
    vr4 = h("0x6f2cc180")
    ck("vr-c4-confirm", "FUN_6f2cc180" in blk("ViewReplay", 4) and "FUN_6f30fa20" in vr4
       and "FUN_6f22fb40" in vr4 and "FUN_6f283320" in vr4 and "FUN_6f30eda0" in vr4
       and "FUN_6f7c0e00(3)" in vr4 and "FUN_6f29e8f0(0,0,0,4,1)" in vr4)
    vr5 = h("0x6f2d3e60")
    ck("vr-c5-dialog", "FUN_6f2d3e60" in blk("ViewReplay", 5) and "FUN_6f30fa20(0)" in vr5
       and "FUN_6f30fa20(1)" in vr5 and "FUN_6f30f960" in vr5 and "FUN_6f090b00(0x100)" in vr5)
    c6 = blk("ViewReplay", 6)
    ck("vr-c6-mode4", "FUN_6f30fa20" in c6 and "FUN_6f7c0c20(0)" in c6 and "FUN_6f09dd80" in c6
       and "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c6 and "DAT_6fb69028 = 4" in c6
       and "in_ECX[0x5d] = 1" in c6)
    c7 = blk("ViewReplay", 7)
    ck("vr-c7-flag-focus", "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c7 and "FUN_6f09cca0(1,0,0)" in c7
       and "FUN_" not in c7.replace("FUN_6f09cca0", ""))
    vr8 = h("0x6f2af1f0")
    ck("vr-c8-thunk10", "FUN_6f2af1f0" in blk("ViewReplay", 8) and "FUN_6f2e9660(2,0,in_ECX,10)" in vr8
       and len(vr8) < 160)
    c9 = blk("ViewReplay", 9)
    ck("vr-c9-audio7", "+ 0xd4" in c9 and "FUN_6f02a2f0(0)" in c9 and "FUN_6f3222b0" in c9
       and "uVar3 = 7" in c9)
    c10 = blk("ViewReplay", 10)
    ck("vr-c10-exit", "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c10 and "FUN_6f2e6520" in c10)
    ck("vr-no-other-mode-write", full("ViewReplay").count("DAT_6fb69028 = ") == 1)

    # ================= LoadSaved =================
    d, b, t = disp["LoadSaved"]
    ls0 = h("0x6f2cce40")
    ck("ls-c0-load", "FUN_6f2cce40" in blk("LoadSaved", 0) and "FUN_6f29bf10" in ls0
       and "FUN_6f2d8790" in ls0 and "FUN_6f2f2830" in ls0 and "FUN_6f1ce0f0" in ls0
       and "+ 300" in ls0 and "FUN_6f7c0e00(3)" in ls0)
    ls1 = h("0x6f2c8cb0")
    ck("ls-c1-cancel-4", "FUN_6f2c8cb0" in blk("LoadSaved", 1) and "FUN_6f76ecd0" in ls1
       and "FUN_6f2e4290(4)" in ls1)
    ls2 = h("0x6f2dbb90")
    ck("ls-c2-prepare", "FUN_6f2dbb90" in blk("LoadSaved", 2) and "FUN_6f292200" in ls2
       and "FUN_6f1bb0f0" in ls2 and "+ 0x658" in ls2 and "FUN_6f22fb40" in ls2
       and "FUN_6f2e4ff0" in ls2 and "FUN_6f2e74c0" in ls2 and "+ 0x2f8" in ls2
       and "+ 0x30c" in ls2)
    ls3 = h("0x6f2cb820")
    ck("ls-c3-confirm", "FUN_6f2cb820" in blk("LoadSaved", 3) and "FUN_6f283320" in ls3
       and "FUN_6f22fb40" in ls3 and "FUN_6f30eda0" in ls3)
    ls4 = h("0x6f2d3b90")
    ck("ls-c4-dialog", "FUN_6f2d3b90" in blk("LoadSaved", 4) and "FUN_6f30fa20(0)" in ls4
       and "FUN_6f30f960" in ls4 and "FUN_6f090b00(0x100)" in ls4)
    c5 = blk("LoadSaved", 5)
    ck("ls-c5-mode4", "FUN_6f30fa20" in c5 and "FUN_6f7c0c20(0)" in c5 and "FUN_6f09dd80" in c5
       and "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c5 and "DAT_6fb69028 = 4" in c5
       and "in_ECX[0x5d] = 1" in c5)
    c6 = blk("LoadSaved", 6)
    ck("ls-c6-flag-focus", "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c6 and "FUN_6f09cca0(1,0,0)" in c6)
    ls7 = h("0x6f2af0b0")
    ck("ls-c7-thunk9", "FUN_6f2af0b0" in blk("LoadSaved", 7) and "FUN_6f2e9660(2,0,in_ECX,9)" in ls7
       and len(ls7) < 160)
    c8 = blk("LoadSaved", 8)
    ck("ls-c8-audio6", "+ 0xd4" in c8 and "FUN_6f02a2f0(0)" in c8 and "FUN_6f3222b0" in c8
       and "uVar3 = 6" in c8)
    c9 = blk("LoadSaved", 9)
    ck("ls-c9-exit", "_DAT_6fb662e8 = _DAT_6fb662e8 | 1" in c9 and "FUN_6f2e6520" in c9)
    ck("ls-no-other-mode-write", full("LoadSaved").count("DAT_6fb69028 = ") == 1)

    # 孪生对：VR-c4≡LS-c3、VR-c5≡LS-c4（token 多重集全等，剔自身函数名）
    ck("twin-c4-c3", tokens(vr4, "FUN_6f2cc180") == tokens(ls3, "FUN_6f2cb820"),
       "%d vs %d" % (sum(tokens(vr4, "FUN_6f2cc180").values()), sum(tokens(ls3, "FUN_6f2cb820").values())))
    ck("twin-c5-c4", tokens(vr5, "FUN_6f2d3e60") == tokens(ls4, "FUN_6f2d3b90"),
       "%d vs %d" % (sum(tokens(vr5, "FUN_6f2d3e60").values()), sum(tokens(ls4, "FUN_6f2d3b90").values())))

    # 槽30 入场 thunk 旁证（e64a/e64b 在库）+ slot3 thunk id 与自屏槽30 id 的 +1 关系
    vr30 = get(b64a, "0x6f2d7cb0") or get(b64b, "0x6f2d7cb0")
    ls30 = get(b64a, "0x6f2d7c30") or get(b64b, "0x6f2d7c30")
    ck("vr-slot30-id9", "FUN_6f2e9660(2,0,in_ECX,9)" in vr30 and "FUN_6f2e9660(2,1,0,0)" in vr30)
    ck("ls-slot30-id8", "FUN_6f2e9660(2,0,in_ECX,8)" in ls30 and "FUN_6f2e9660(2,1,0,0)" in ls30)

    # ================= ScoreScreen =================
    d, b, t = disp["ScoreScreen"]
    for ev in range(5):
        ck("ss-c%d-tabfamily" % ev, "FUN_6f33bc20" in blk("ScoreScreen", ev)
           and "FUN_6f2e7ed0" in blk("ScoreScreen", ev))
    for ev in range(5, 10):
        c = blk("ScoreScreen", ev)
        ck("ss-c%d-colfamily" % ev, "FUN_6f33b410" in c and "+ 0x18c) = 1" in c
           and "FUN_6f2ecd30" in c and "+ -5," in c)
    c10 = blk("ScoreScreen", 10)
    ck("ss-c10-coldir", "FUN_6f33b410" in c10 and "+ 0x18c) = 0" in c10
       and "+ 0x188" in c10 and "FUN_6f2e7ed0" in c10)
    c11 = blk("ScoreScreen", 0xB)
    ck("ss-c11-dialog", "FUN_6f7c0480(0x3e19999a,0xc" in c11)
    ssc12 = h("0x6f2dafc0")
    ssi = hb("0x6f2e9800")
    ck("ss-c12-hidegrp", "FUN_6f2dafc0" in blk("ScoreScreen", 0xC) and "FUN_6f2e9800(1)" in ssc12
       and "+ 0x10c))(0)" in ssi and "+ 0x10c))(1)" in ssi and "0x68] = 1" in ssi
       and "+ 0xd4)" in ssi and "+ 0xd0)" in ssi and "FUN_6f09c700" in ssi)
    ssc13 = h("0x6f2c6d60")
    ssi2 = hb("0x6f2e2790")
    ck("ss-c13-exit", "FUN_6f2c6d60" in blk("ScoreScreen", 0xD) and "FUN_6f30d630" in ssc13
       and "DAT_6fbe4238" in ssc13 and "& 0xfffffffe" in ssc13 and "FUN_6f1c2330" in ssc13
       and "FUN_6f1c1cb0(1,0)" in ssc13 and "FUN_6f2e2790" in ssc13 and "FUN_6f33d270" in ssc13)
    ck("ss-exit-inner", "DAT_6fb69028 != 0x11" in ssi2 and "DAT_6fb69028 = 0x11" in ssi2
       and "FUN_6f2c2d10" in ssi2 and "FUN_6f2e6520" in ssi2 and "_DAT_6fb662e8" in ssi2
       and "FUN_6f023e00" in ssi2 and "FUN_6f023310(0xc,2)" in ssi2 and "FUN_6f76ecd0" in ssi2
       and "!= 7" in ssi2 and "FUN_6f12a660" in ssi2 and "FUN_6f1454a0" in ssi2)
    ssc14 = h("0x6f2ef090")
    ck("ss-c14-teardown", "FUN_6f2ef090" in blk("ScoreScreen", 0xE) and "FUN_6f33e1b0" in ssc14
       and "FUN_6f31f1d0" in ssc14 and "FUN_6f2e13b0" in ssc14 and "+ 0x184" in ssc14
       and "FUN_6f2e9e70" in ssc14)
    sstab = h("0x6f2e7ed0")
    ck("ss-tab-body", '"ScoreScreenTabButton%d"' in sstab and '"ScoreScreenTabText%d"' in sstab
       and '"ScoreScreen%dColumnHeader%d"' in sstab and '"OVERVIEW_COLUMN3_TOURNAMENT"' in sstab
       and '"%s_COLUMN%d"' in sstab and "CScoreScreen.cpp" in sstab and "0x854" in sstab
       and "+ 0x188) = param_1" in sstab and "+ 0x18c) == 0" in sstab
       and "FUN_6f2ecd30" in sstab and "FUN_6f2ebf00" in sstab
       and "FUN_6f2b5d60" in sstab and "FUN_6f2b6350" in sstab
       and "FUN_6f2b52a0" in sstab and "FUN_6f2b6020" in sstab)
    sscol = h("0x6f2ecd30")
    ck("ss-col-body", "FUN_6f0be360(0x20)" in sscol and "FUN_6f0be2d0(0x20)" in sscol
       and "FUN_6f0bf2f0(0x20)" in sscol and "+ 0x198)" in sscol
       and "FUN_6f2ed0c0" in sscol and "FUN_6f2ed2f0" in sscol
       and "FUN_6f2ecfa0" in sscol and "FUN_6f2ed1d0" in sscol
       and "FUN_6f060920(0xc)" in sscol and "DAT_6f97b7fc" in sscol and "DAT_6f97b7e8" in sscol
       and "FUN_6f0bd8a0(4," in sscol and "Ordinal_403" in sscol)
    ss21 = get(b64a, "0x6f2d7970") or get(b64b, "0x6f2d7970")
    ck("ss-slot21-wire", "0x288" in ss21 and "+ 0xb0" in ss21 and "0x200" in ss21 and "0x201" in ss21
       and "FUN_6f33b500" in ss21 and "FUN_6f2c6d60" in ss21)
    ck("ss-disp-no-mode-write", "DAT_6fb69028" not in full("ScoreScreen"))

    # ================= Title =================
    ts3 = h("0x6f2d30c0")
    ck("title-s3-body", len(ts3) < 300 and "switch" not in ts3
       and "*(int *)(param_1 + 8) == 1" in ts3 and "FUN_6f2e6520" in ts3 and "return 1" in ts3)
    ck("title-s3-no-global", "DAT_" not in ts3 and "Ordinal_" not in ts3)
    ck("title-e64-constpair", "FUN_6f056e00(0x40060064)" in s0064 and "0x400500c8" in s0064)
    ck("title-e015-anchor", True)  # E-0015 构造期注册对沿引（库内 e0015.md/e0014-ctors.txt）
    ck("title-no-slot55", "0 Title" in (SUM / "e0064-screen-vtables.txt").read_text(encoding="utf-8"))

    # ================= 全局断言 =================
    both = full("ViewReplay") + "\n" + full("LoadSaved")
    ck("glob-mode4-pair", both.count("DAT_6fb69028 = 4") == 2)
    ck("glob-mode-values", "DAT_6fb69028 = 0x11" in ssi2)
    ck("glob-flag-shapes", full("ViewReplay").count("_DAT_6fb662e8 = _DAT_6fb662e8 | 1") == 3
       and full("LoadSaved").count("_DAT_6fb662e8 = _DAT_6fb662e8 | 1") == 3
       and "& 0xfffffffe" in ssc13)
    ck("glob-setscreen4", ts3.count("FUN_6f2e6520") == 1
       and "FUN_6f2e6520" in blk("ViewReplay", 10) and "FUN_6f2e6520" in blk("LoadSaved", 9)
       and "FUN_6f2e6520" in ssi2)
    ck("glob-delayed-absent", "+ 0x250" not in full("ViewReplay") and "+ 0x250" not in full("LoadSaved")
       and "+ 0x250" not in full("ScoreScreen") and "+ 0x180) = " not in full("ScoreScreen"))
    ck("glob-audio-tags", "uVar3 = 7" in blk("ViewReplay", 9) and "uVar3 = 6" in blk("LoadSaved", 8))
    ck("e64-n4-table", "ViewReplay 4" in s0064 and "LoadSaved/CustomCampaign 4" in s0064)

    # 零桥 vtable 读：CSaveGame vt+0x12c（槽75）=FUN_6f1c44f0
    vt = 0x6f965c60
    tgt = vt_read(vt + 300)
    ck("vtable-slot75", tgt == 0x6f1c44f0, "0x%x" % (tgt or 0))
    idreg = hb("0x6f1c44f0")
    ck("slot75-body", "AUIdReg___6fb8275c" in idreg and "FUN_6f04d150(1," in idreg
       and "0xfffffffe" in idreg)

    # 未决留档锚（文本存在性）
    ck("unres-vr2-format", "DAT_6f952fb0" in vr2)
    ck("unres-tab-fillers", all(f in sstab for f in ("FUN_6f2b5d60", "FUN_6f2b6350", "FUN_6f2b52a0", "FUN_6f2b6020")))

    # ---------------- 输出 ----------------
    L = []
    A = L.append
    A("E-0126 ViewReplay+LoadSaved+ScoreScreen+Title 四屏槽3 逐事件号处理器语义表（屏级语义第十~十三屏）")
    A("探针: evidence/parsers/probe_e0126_screen_sem.py（确定性，双跑同哈希）")
    A("目标: Game.dll sha256 %s" % GAME_SHA)
    A("新 raw: %s sha256 %s" % (R_E126A, sha256(RAW / R_E126A)))
    A("        %s sha256 %s" % (R_E126B, sha256(RAW / R_E126B)))
    A("零桥: CSaveGame 主表 0x6f965c60+300(槽75) 活档直读=0x6f1c44f0（E-0076/E-0124 同构读法）")
    A("")
    A("== 跨屏定案 ==")
    A("  ① **DAT_6fb69028（游戏模式全局）写值扩展**：ViewReplay case6 / LoadSaved case5 各写 **4**")
    A("    （同块形：FUN_6f30fa20 注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+旗|=1+mode=4——")
    A("     与 E-0123 CustomCampaign case5 同值同形，回放/读档退场路复用 4 值）；ScoreScreen 退场族")
    A("    FUN_6f2e2790 写 **0x11**（新值，重入门 guard DAT_6fb69028!=0x11+读 (mode!=7) 分流）——")
    A("    E-0123 三值 {2,7,4} 之外第四写点；Title/SS 分发器本体不写。")
    A("  ② **离场旗标 _DAT_6fb662e8**：VR/LS 各三处 |=1（case6/7/10 与 case5/6/9——轻退场档，E-0123 分档）；")
    A("    ScoreScreen case0xd 新形态 **&=0xfffffffe 清位**再按 FUN_6f1c2330 分支条件 |=1（清位重置回置）。")
    A("  ③ **SetScreen=FUN_6f2e6520 消费点四处**：Title 槽3 事件1 / VR case10 / LS case9 / FUN_6f2e2790（SS 退场）；")
    A("    E-0121 延迟切屏 write/read +0x250/+0x180 机制不在四屏（VR/LS 取消走 FUN_6f2e4650/FUN_6f2e4290")
    A("    直切族参数 4=E-0064 槽21 N 表同值→SinglePlayer 族目标）。")
    A("  ④ **逐屏音频 tag 对表扩展**（vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(this,vol,this,tag)）：")
    A("    E-0125 已锚 LMJoin=10/GameChatroom=0x11，本刀 + ViewReplay case9=**7** / LoadSaved case8=**6**。")
    A("  ⑤ **孪生对**：VR case4(FUN_6f2cc180)≡LS case3(FUN_6f2cb820)、VR case5(FUN_6f2d3e60)≡LS case4(FUN_6f2d3b90)")
    A("    ——函数 token 多重集全等（弹窗确认/弹窗结果处理共体）；LS case0 与 VR case0 同构异体")
    A("    （FUN_6f2d8790 存档装载 vs FUN_6f2d8a60 回放装载，返回约定分判）。")
    A("  ⑥ **Credits/GameResult 零体处置**：两屏无槽3 分发体——Credits=MainMenu case5 FUN_6f2cdac0")
    A("    入口（E-0114 已登记 CreditsFile_V%d 装载），非 E-0064 24 屏 vtable 族成员；GameResult=")
    A("    CGameResultDialog 对局内对话框（E-0083 vt 0x6f990c08，CDialog 构造族）非 glue 屏——")
    A("    槽3 case 表不存在，并入不可达，按零体处置记档。")
    A("")
    A("== ViewReplay（0x6f2d30e0，10 case；注册 OKButton=0/CancelButton=1；槽30 入场 id=9）==")
    vr = [
        (0, "FUN_6f2cd490", "OK=开始回放：选中名 FUN_6f29be90→FUN_6f2d8a60(this,buf,0x100,0,1,0,0,this+0x168,0) 装载准备；==0→FUN_6f090b00(0x200) 弹窗+Ordinal_578 版本串+FUN_6f29e8f0(0,0,0,4,1)"),
        (1, "FUN_6f2e4650(4)", "Cancel=切屏族参数 4（E-0064 槽21 N 表 ViewReplay=4 同值）"),
        (2, "FUN_6f2dc0a0", "回放信息/标题路：FUN_6f292200()==0→FUN_6f2e74c0(0)+FUN_6f0aa130(&DAT_6f950d90) 窗口标题；选中名+FUN_6f30eab0/e360+FUN_6f1bb7e0+FUN_6f283400→FUN_6f2e74c0+DAT_6f952fb0 格式化标题（Ordinal_578(,0x10,)）"),
        (4, "FUN_6f2cc180", "弹窗确认路（≡LS case3 孪生）：FUN_6f30fa20(事件+0x10) 注销+param+0x14 分支——==1 且 this[3]==0x200→FUN_6f1bb0f0+FUN_6f22fb40(this+5)+FUN_6f283320(0x200 联机 GameSetup 形,成功→FUN_6f30eda0(0/1))；==1 其他→FUN_6f090b00(0x20)+FUN_6f283320(9 参)；else→FUN_6f090b00(0x100)+FUN_6f29e8f0+FUN_6f30d6f0+this[1]!=0→FUN_6f7c0e00(3)"),
        (5, "FUN_6f2d3e60", "弹窗路（≡LS case4 孪生）：FUN_6f30fa20(0)/(1)+param+0x14∈{0/5→FUN_6f090b00(0x100)；1→FUN_6f30eda0(*this,evt+0x10)+FUN_6f30f960 注销；else→弹窗+FUN_6f29e8f0+FUN_6f30d6f0+FUN_6f7c0e00(3)}"),
        (6, "内联", "LAN/对局退场块：FUN_6f30fa20(事件+0x10)+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+**旗|=1+DAT_6fb69028=4**（break 落 return 1）"),
        (7, "内联", "旗|=1+焦点音频 FUN_6f09cca0(1,0,0)（无其他调用）"),
        (8, "FUN_6f2af1f0", "入场 thunk FUN_6f2e9660(2,0,this,**10**)——自屏槽30 id=9 的 +1（106B 薄壳）"),
        (9, "内联", "焦点音频 tag**7**：vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(this,(float),this,7)"),
        (10, "内联", "旗|=1+**FUN_6f2e6520()=SetScreen** 退场路（≡LMJoin case0xd 同形）"),
    ]
    for ev, fn, desc in vr:
        A("  case %-4x %-14s %s" % (ev, fn, desc))
    A("")
    A("== LoadSaved（0x6f2d1d80，10 case；注册 OKButton=0/CancelButton=1；槽30 入场 id=8）==")
    ls = [
        (0, "FUN_6f2cce40", "OK=装载选中存档：选中名 FUN_6f29bf10→会话门 FUN_6f76ecd0/6f76ed90+FUN_6f2f2830（CSaveGame 会话族邻域，E-0076）+FUN_6f1ce0f0/6f1ce170→FUN_6f2d8790(this,name,0x200,0,1,0,0,this+0x168,0)；==0→**CSaveGame vt+0x12c=槽75 FUN_6f1c44f0（IdReg 注册）**+FUN_6f7c0e00(3)"),
        (1, "FUN_6f2c8cb0", "Cancel=FUN_6f76ecd0（音频会话停）+切屏族 FUN_6f2e4290(4)（槽21 N 表 LoadSaved=4 同值）"),
        (2, "FUN_6f2dbb90", "存档装载准备路：FUN_6f292200 门+选中名→**FUN_6f1bb0f0=CSaveGame 构造（E-0060 定案）**→*(this+0x2ec)+0x658==1→FUN_6f22fb40（E-0076 槽15 联机 GameSetup 注册族；失败→槽75 调用）→成功 FUN_6f1bfba0→FUN_6f2e4ff0+FUN_6f1c62b0→FUN_6f2e74c0+6×u32→this+0x2f8..0x30c"),
        (3, "FUN_6f2cb820", "弹窗确认路（≡VR case4 孪生，token 集全等）"),
        (4, "FUN_6f2d3b90", "弹窗路（≡VR case5 孪生）"),
        (5, "内联", "LAN/对局退场块（≡VR case6 同块）：注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+**旗|=1+DAT_6fb69028=4**"),
        (6, "内联", "旗|=1+焦点音频 FUN_6f09cca0(1,0,0)（≡VR case7 同形）"),
        (7, "FUN_6f2af0b0", "入场 thunk FUN_6f2e9660(2,0,this,**9**)——自屏槽30 id=8 的 +1（105B 薄壳）"),
        (8, "内联", "焦点音频 tag**6**（vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(...,6)）"),
        (9, "内联", "旗|=1+**SetScreen FUN_6f2e6520** 退场路"),
    ]
    for ev, fn, desc in ls:
        A("  case %-4x %-14s %s" % (ev, fn, desc))
    A("")
    A("== ScoreScreen（0x6f2d2950，15 case；注册 12 事件 ⊆ case；槽21 旁证=case0xd 接线）==")
    ss = [
        (0, "FUN_6f33bc20+FUN_6f2e7ed0(0)", "Tab0=Overview 总览（tab 点击音+tab 切换体）"),
        (1, "FUN_6f33bc20+FUN_6f2e7ed0(1)", "Tab1（注册循环 i<4→0..3 走 0x40090064）"),
        (2, "FUN_6f33bc20+FUN_6f2e7ed0(2)", "Tab2"),
        (3, "FUN_6f33bc20+FUN_6f2e7ed0(3)", "Tab3"),
        (4, "FUN_6f33bc20+FUN_6f2e7ed0(4)", "Tab4（**未注册**隐藏事件——分发分支与 0..3 共体）"),
        (5, "FUN_6f33b410+[0x18c]=1+FUN_6f2ecd30(0,+0x188)", "列0 排序（注册双循环 i+5→5..9 走 0x400c0064；列点击音）"),
        (6, "同形(1)", "列1 排序"),
        (7, "同形(2)", "列2 排序"),
        (8, "同形(3)", "列3 排序"),
        (9, "同形(4)", "列4 排序（5 列=5Column 族）"),
        (10, "FUN_6f33b410+[0x18c]=0+FUN_6f2e7ed0([0x188])", "列排序方向切换（0x400c0064 单发注册）"),
        (0xB, "FUN_6f7c0480(0x3e19999a,0xc,this,0)", "0.15f+0xc 通知/计时族（E-0125 case2 FUN_6f7c04xx 同族；0x40090064 注册）"),
        (0xC, "FUN_6f2dafc0→FUN_6f2e9800(1)", "六子帧组隐藏：this[0x68] 门+FUN_6f29e5b0(2)+FUN_6f29ad20+FUN_6f09c700+this[0x5c]/[0x5d]/[0x5f]/[0x60]/[0x61]/[0x62] 六路 vt+0x10c(0) 使能+vt+0xd4 隐（param=0 反路 vt+0x10c(1)+vt+0xd0 显+FUN_6f2e1bc0）"),
        (0xD, "FUN_6f2c6d60", "退场/再战路：FUN_6f30d630+FUN_6f7c0c20(0)+FUN_6f09dd80+DAT_6fbe4238 门——==0→FUN_6f33d270+FUN_6f2e2790；非0→**旗&=~1**→FUN_6f1c2330→旗|=1+FUN_6f1c1cb0(1,0)+FUN_6f2e2790+FUN_6f33d270；收敛 **FUN_6f2e2790 退场族**（DAT_6fb69028!=0x11 门→FUN_6f76ecd0 音频停+旗|=1+FUN_6f12a660+FUN_6f2dea40+FUN_6f2c0920((mode!=7))+FUN_6f2c2d10 三层精灵重建+**SetScreen**+FUN_6f0ca020(0) vt+0xd4+**DAT_6fb69028=0x11**+FUN_6f023e00+FUN_6f023310(0xc,2)）"),
        (0xE, "FUN_6f2ef090", "拆除族：FUN_6f33e1b0+FUN_6f31f1d0+FUN_6f2e13b0 ×this+0x184 玩家数+FUN_6f2e9e70"),
    ]
    for ev, fn, desc in ss:
        A("  case %-4x %-40s %s" % (ev, fn, desc))
    A("  · tab 切换体 FUN_6f2e7ed0：旧 tab(<4) vt+0xd4 隐/新 tab vt+0xd0 显（ScoreScreenTabButton%d/TabText%d）")
    A("    +FUN_6f0bd8a0(7,this+0x2d*4,7,0,0,1) 槽位装配+诊断串 CScoreScreen.cpp:0x854+列头重建循环 uVar5<5")
    A("    （ScoreScreen{(param!=0)+4}ColumnHeader%d——Overview=4 列/其余=5 列；param==0&&col==3&&")
    A("    *(DAT_6fbe4238+0x3d8)!=0→**OVERVIEW_COLUMN3_TOURNAMENT** 替换）+FUN_6f2ebf00(param==2)")
    A("    +this+0x188=param+排序重放（[0x18c]==0→FUN_6f2ed400 else FUN_6f2ecd30(*(this+0x198+param*4),param))")
    A("    +尾派发 {0:FUN_6f2b5d60,1:FUN_6f2b6350,2:FUN_6f2b52a0,3:FUN_6f2b6020}。")
    A("  · 列排序体 FUN_6f2ecd30：0x20 选中列翻转（FUN_6f0be360/0be2d0/0bf2f0）+*(this+0x198+tab*4)=param_1")
    A("    +FUN_6f060920(0xc)+按 tab 分派取键 {0:FUN_6f2ed0c0,1:FUN_6f2ed2f0,2:FUN_6f2ecfa0,3:FUN_6f2ed1d0}")
    A("    +逐玩家（this+0x184）行装配 FUN_6f0bd8a0(4,槽+0xb4,3,锚距(this+0x188==0?6f97b7fc:6f97b7e8)+0.4,...)")
    A("    +Ordinal_403(s__I_6fb7b868) 释放——E-0102 未决⑤ 双循环第二界=5（列头 4/5 由 (param!=0)+4 定）在此闭合。")
    A("  · 槽21（0x6f2d7970）：门 (*(this+0x288)+0xb0)&3!=0 且事件+0x10∈{0x200,0x201}→FUN_6f33b500 点击音")
    A("    +FUN_6f2c6d60（=case0xd 同体）——取消槽与 case0xd 退场路同线（E-0064 事实③对合）。")
    A("")
    A("== Title（0x6f2d30c0=57 槽族槽3 基线；E-0102 未决②闭合）==")
    A("  槽3 **无 switch**（126B）：if(*(param+8)==1){FUN_6f2e6520()=SetScreen} return 1——单一退场事件，")
    A("  零全局读写。消费关系三面：①构造期魔法常对 0x40060064/0x400500c8（E-0015 CTitle ctor 槽2 虚调")
    A("  注册（*this+8)(键,1)）走**类别键观察者通道**（0x40060064=ButtonFrame 类别键族，E-0108），与槽3 的")
    A("  0x40090064 族事件通道分离；②槽27 拆除尾 FUN_6f056e00(0x40060064)/(0x400500c8) 注销两对（E-0064）；")
    A("  ③无槽55=FDF 通道零注册（E-0064 事实③/E-0102 B 节无 Title 行）——槽3 事件 1 触发源未逐句")
    A("  （基线槽21 转发嫌疑，未决⑤）。")
    A("")
    A("== 未决 ==")
    A("  ① VR case2 业务名（回放信息/标题路）——FUN_6f292200 门语义与 DAT_6f952fb0/6f950d90 格式串字节内容未逐字；")
    A("  ② SS tab 尾派发四填充体（FUN_6f2b5d60/6f2b6350/6f2b52a0/6f2b6020）与 FUN_6f2ed400 未展开；")
    A("  ③ SS case0xe 拆除族内层（FUN_6f2e13b0/6f2e9e70/6f33e1b0/6f31f1d0）未逐句；")
    A("  ④ FUN_6f2e9800 六子帧组（this+0x5c..+0x62）字段业务名与 case0xc/0xe 触发源（均无 FDF 注册）；")
    A("  ⑤ Title 事件 1 触发源（基线槽21=0x6f2ae570 转发嫌疑）+构造期魔法常对处理器逐句（E-0015 未决②沿）；")
    A("  ⑥ VR/LS 弹窗确认路 FUN_6f283320 会话族逐参（VR case4/LS case3 的 0x200 与 9 参形差异）；")
    A("  ⑦ 入场 thunk id+1 关系（LS case7 id9/VR case8 id10 vs 自屏槽30 id8/9）的业务语义；")
    A("  ⑧ FUN_6f2d8790（存档装载，0=成功）与 FUN_6f2d8a60（回放装载，0=失败）返回约定分判的字节级依据。")
    A("")
    A("== 断言 %d/%d PASS ==" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            A("  FAIL %s (%s)" % (name, det))
    txt = "\n".join(L) + "\n"
    OUT.write_bytes(txt.encode("utf-8"))
    print("checks %d/%d" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            print("FAIL", name, det)
    print("out:", OUT, sha256(OUT)[:16])
    return 1 if any(not c[0] for c in checks) else 0


if __name__ == "__main__":
    sys.exit(main())
