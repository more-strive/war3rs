#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211_natives.py v3 — E-0211 面3 JASS 脚本域：native 注册表零桥全扫
（P2 对局链取证班·面3，2026-11-12）。

零桥直读 Game.dll（复用 E-0033 Pe，只读 import）。注册站点形态（字节实见，
见 E-0172 锚 StartMeleeAI/StartCampaignAI 注册对）：

    68 <名串VA>            push  name
    ba <签名串VA>          mov   edx, sig
    b9 <native fn VA>      mov   ecx, fn
    e8 <rel32>             call  registrar

产出：全表 dump（native 名 → fn VA → 签名 → 注册站点 → 注册器）→
evidence/summaries/e0211-natives.txt；并打印注册器分布与 E-0172 锚点核验。
布局假设（{名,签名,VA} 三元组）不预设为表——按站点序列呈现，站点序=注册序。

用法: python -I probe_e0211_natives.py <repo根> <输出摘要.txt>
v3 勘误 v1/v2：返回类型是完整类型串（如 'Htrigger;'），非单字母；空参数表
`()Htrigger;` 合法——v1/v2 因此漏收触发器族 841 站（CreateTrigger 等）。
"""
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe                    # noqa: E402

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0211-natives.txt")
CORPUS = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME = os.path.join(CORPUS, "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

SIGRE = re.compile(r"^\([A-Za-z0-9;]*\)([VIRSB]|H[A-Za-z]+;)$")   # 返回型=单字母 V/I/R/S/B 或句柄型 Hxxx;（v3：返回型是完整类型串非单字母；空参数表 ()Htrigger; 合法）
PAT = re.compile(rb"\x68(....)\xba(....)\xb9(....)\xe8(....)", re.S)

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def sha(b):
    return hashlib.sha256(b).hexdigest()


def main():
    game = Pe(GAME)
    ck(sha(game.data) == GAME_SHA, "Game.dll sha256 = %s" % GAME_SHA)
    base = game.image_base
    tva, toff, tsz = game.text_span()
    d = game.data
    text = d[toff:toff + tsz]
    A("A. 目标 Game.dll sha256 %s（13,187,048B；image_base 0x%x）" % (GAME_SHA, base))

    def cstr_ok(va):
        """VA→可打印 C 串（.rdata/.data 文件后备内），失败返回 None。"""
        rva = va - base
        try:
            o = game.off(rva)
        except Exception:
            return None
        e = d.find(b"\x00", o)
        if e < 0 or e - o > 96 or e == o:
            return None
        s = d[o:e]
        if not all(32 <= c < 127 for c in s):
            return None
        return s.decode("latin1")

    # ── B. 全 .text 注册站点扫描（实见参数序：push=签名串，edx=名串，ecx=fn）──
    rows = []
    for m in PAT.finditer(text):
        sig, name, fn, rel = (struct.unpack_from("<I", m.group(i), 0)[0]
                              for i in (1, 2, 3, 4))
        site = base + tva + m.start()
        tgt = site + 20 + rel          # 形态全长 20B：68+4+ba+4+b9+4+e8+4
        if not (base + 0x1000 <= tgt < base + 0x94e000):
            continue
        if not (base + 0x1000 <= fn < base + 0x94e000):
            continue
        ns, ss = cstr_ok(name), cstr_ok(sig)
        if ns is None or ss is None or not SIGRE.match(ss):
            continue
        rows.append({"site": site, "name": ns, "sig": ss, "fn": fn, "reg": tgt})

    from collections import Counter
    regc = Counter("0x%x" % r["reg"] for r in rows)
    A("B. 注册站点形态 {68 name | ba sig | b9 fn | e8 registrar} 全 .text 扫描："
      "%d 站（name/sig 可打印 C 串 + sig 形 + fn/reg .text 域校验后）" % len(rows))
    A("   注册器分布：%s" % ", ".join("%s×%d" % kv for kv in regc.most_common()))

    # ── C. E-0172 锚点核验（同名注册两站：主 JASS 块 fn=0x6f1fxxxx 族；AI 块 fn=0x6f70xxxx 族）──
    anchor = {}
    for r in rows:
        if r["name"] in ("StartMeleeAI", "StartCampaignAI"):
            anchor.setdefault(r["name"], []).append(r)
            A("C. 锚（E-0172）%s：site 0x%x sig '%s' fn 0x%x reg 0x%x"
              % (r["name"], r["site"], r["sig"], r["fn"], r["reg"]))
    a1 = [r for r in anchor.get("StartMeleeAI", []) if r["fn"] == 0x6f1f8150]
    a2 = [r for r in anchor.get("StartCampaignAI", []) if r["fn"] == 0x6f1f8100]
    ck(len(a1) == 1 and a1[0]["site"] == 0x6f1ef3dd,
       "StartMeleeAI 主块 site 0x6f1ef3dd fn 0x6f1f8150（E-0172 值）")
    ck(len(a2) == 1 and a2[0]["site"] == 0x6f1ef3f1,
       "StartCampaignAI 主块 site 0x6f1ef3f1 fn 0x6f1f8100（E-0172 值）")
    ck(a1 and a1[0]["sig"] == "(Hplayer;S)V" and a1[0]["reg"] == 0x6f7e3710,
       "StartMeleeAI sig='(Hplayer;S)V' reg=0x6f7e3710（E-0172 值）")

    # ── D. 注册块分块：按 fn 高位带分主 JASS / AI 两块（字节实测边界）──
    fns = sorted(r["fn"] for r in rows)
    gap = max(((fns[i + 1] - fns[i], fns[i], fns[i + 1])
               for i in range(len(fns) - 1)), default=None)
    A("D. fn 值域 0x%x..0x%x；最大相邻跳 0x%x（0x%x→0x%x）"
      % (fns[0], fns[-1], gap[0], gap[1], gap[2]))
    SPLIT = gap[2]  # 分界：跳点右侧起为第二块
    for blk in ("主", "AI"):
        sub = [r for r in rows if (r["fn"] >= SPLIT) == (blk == "AI")]
        f0, f1 = min(r["fn"] for r in sub), max(r["fn"] for r in sub)
        s0, s1 = min(r["site"] for r in sub), max(r["site"] for r in sub)
        A("   块%s：%d 站，site 0x%x..0x%x，fn 0x%x..0x%x"
          % (blk, len(sub), s0, s1, f0, f1))
    names = [r["name"] for r in rows]
    dups = {n: c for n, c in Counter(names).items() if c > 1}
    per_blk = {}
    for r in rows:
        per_blk.setdefault(r["name"], []).append("AI" if r["fn"] >= SPLIT else "主")
    both = sum(1 for v in per_blk.values() if set(v) == {"主", "AI"})
    only_main = sum(1 for v in per_blk.values() if v == ["主"])
    only_ai = sum(1 for v in per_blk.values() if v == ["AI"])
    A("   唯一名 %d：主+AI 双注册 %d、仅主 %d、仅 AI %d；重名站 %d 组"
      % (len(per_blk), both, only_main, only_ai, len(dups)))
    ck(all(v == ["主"] or v == ["AI"] or sorted(v) == ["AI", "主"]
           for v in per_blk.values()), "每名至多主/AI 各一站")

    # ── E. 全表落档（两块分列）──
    A("")
    A("E1. 主 JASS 块 natives 全表（站点序=字节序；列：# site native fn sig）")
    for i, r in enumerate(r for r in rows if r["fn"] < SPLIT):
        A("%5d 0x%x %-32s 0x%08x %-20s" % (i, r["site"], r["name"], r["fn"], r["sig"]))
    A("")
    A("E2. AI 块 natives 全表（站点序=字节序；列：# site native fn sig）")
    for i, r in enumerate(r for r in rows if r["fn"] >= SPLIT):
        A("%5d 0x%x %-32s 0x%08x %-20s" % (i, r["site"], r["name"], r["fn"], r["sig"]))
    A("")
    A("── 断言 %d/%d（双跑同哈希由外部复核）──" % (CK["p"], CK["p"] + CK["f"]))
    out = "\n".join(L) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(out.encode("utf-8", "replace").decode("utf-8", "replace")[:2000])
    print("...（全表 %d 行→%s）" % (len(rows), OUT))
    print("PASS %d/%d" % (CK["p"], CK["p"] + CK["f"]))
    return 0 if CK["f"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
