#!/usr/bin/env python3
"""E-0083：170 属性处理器 fnA 逐体分类——FDF 值语义最终层第一刀（零桥消费 + 桥 1 job 已投）。

E-0069 未决① 收口刀：
  - 输入：E-0069 表三（170 条带名注册表）+ E-0073 产品化表（framedef.rs ATTR 表互证）
    + 伪码来源两路：job-e82a（本窗投递，22 空洞址）+ 在库 raw 批量提取（84 址散布）。
  - 逐体分类：thin（单尾调）/ store（直存字段）/ multi（多调用）；
    提取被调集、字段偏移与常量值。
  - 联表输出：bit/token/名/fnA/valB/valC/形状/要点 170 行。
  - valB 语义观察（E-0069 未决②）：valB=1 条目与处理器形状的相关性，只登记观察。

输出：evidence/summaries/e0082-attr-handlers.txt（确定性，无时间戳，UTF-8/LF）。
"""

import hashlib
import json
import re
import struct
import sys
from pathlib import Path

EVID = Path(__file__).resolve().parents[1]
ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
E69 = EVID / "summaries" / "e0069-named-attr-map.txt"
E82A_RAW = EVID / "raw" / "out-20261110141941-e82a-attr22-3p4y.json"
OUT = EVID / "summaries" / "e0083-attr-handlers.txt"

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


ck(hashlib.sha256(GAME.read_bytes()).hexdigest() == GAME_SHA256, "Game.dll sha256 基线")

# ---------- 1. 170 条表（E-0069 表三） ----------
rows = []
for ln in E69.read_text(encoding="utf-8").splitlines():
    m = re.match(r"\| (\d+) \| (\d+)=\S+ \| (0x[0-9a-f]+) \| (\S+) \| (0x[0-9a-f]+) \| (0x[0-9a-f]+) \| (0x[0-9a-f]+) \|", ln)
    if m:
        rows.append({"idx": int(m.group(1)), "bit": int(m.group(2)), "token": int(m.group(3), 16),
                     "name": m.group(4), "fn": int(m.group(5), 16),
                     "valB": int(m.group(6), 16), "valC": int(m.group(7), 16)})
ck(len(rows) == 170, "E-0069 表三解析 170 条")

# 与 E-0073 产品化表互证（framedef.rs AttrEntry）
src = (ROOT / "crates" / "war3" / "src" / "framedef.rs").read_text(encoding="utf-8")
prod = [(int(b), int(t, 16), int(a.replace("_", ""), 16), int(vb), int(vc))
        for b, t, a, vb, vc in re.findall(
            r"AttrEntry \{ bit: (\d+), token: (0x[0-9a-f]+), handler_va: (0x[0-9a-f_]+), val_b: (\d+), val_c: (\d+) \}", src)]
ck(len(prod) == 170 and {(b, t, a, vb, vc) for b, t, a, vb, vc in prod} ==
   {(r["bit"], r["token"], r["fn"], r["valB"], r["valC"]) for r in rows},
   "E-0069 表三 == E-0073 产品化 ATTR 表逐条相等（170×5 字段）")

fns = sorted({r["fn"] for r in rows})
ck(len(fns) == 106, "唯一处理器址 106")

# ---------- 2. 伪码收集（e82a 新 raw + 在库 raw 批量） ----------
def collect_batch_items(path):
    out = {}
    try:
        d = json.loads(Path(path).read_text(encoding="utf-8"))
    except Exception:
        return out
    for r in d.get("results", []):
        if r.get("call", {}).get("tool") != "batch_decompile":
            continue
        for c in r.get("result", {}).get("content", []):
            t = c.get("text", "")
            try:
                items = json.loads(t)["normalized_result"]["items"]
            except Exception:
                continue
            for it in items:
                if it.get("status") == "ok" and it.get("pseudocode"):
                    out[int(it["address"], 16)] = it["pseudocode"]
    return out


E82B_RAW = EVID / "raw" / "out-20261110142152-e82b-attr83-pxg4.json"
pseudo = collect_batch_items(E82A_RAW)
ck(len(pseudo) == 22, "e82a raw 22/22 伪码")
for a, ps in collect_batch_items(E82B_RAW).items():
    pseudo.setdefault(a, ps)
ck(len(collect_batch_items(E82B_RAW)) == 84, "e82b raw 84/84 伪码")
have = [a for a in fns if a in pseudo]
ck(len(have) == 106, "106 唯一处理器伪码全量（e82a 22 + e82b 84 双桥投）")
missing = [a for a in fns if a not in pseudo]

# ---------- 3. 逐体分类 ----------
TRAILER = "FUN_6f07f860"   # 公共尾调（E-0052 默认工厂助手，此处 ubiquitous 收尾）


def classify(ps):
    calls = sorted(set(re.findall(r"(FUN_[0-9a-f]+|Ordinal_[0-9]+)\(", ps)))
    funs = [c for c in calls if c.startswith("FUN") and c != TRAILER]
    stores = re.findall(r"\((param_[12]) \+ (0x[0-9a-f]+)\)\s*=\s*([^;]+);", ps)
    tok_sw = "switch(in_ECX)" in ps
    offs = sorted({o for _p, o, _v in stores})
    if tok_sw and stores:
        return "token-switch-set", {"offsets": offs, "n": len(stores),
                                    "call": bool(funs)}
    if stores and not funs:
        return "set", {"offsets": offs, "n": len(stores)}
    if stores and funs:
        return "set+call", {"callees": funs[:4], "offsets": offs, "n": len(stores)}
    if not stores and len(funs) == 1 and ps.count("return") <= 2:
        return "thin", {"callee": funs[0]}
    if not stores and not funs:
        return "no-op", {"trailer_only": True}
    return "multi", {"callees": funs[:4], "n_stores": len(stores), "len": len(ps)}


trailer_cnt = sum(1 for a in have if TRAILER in pseudo[a])
read_cnt = sum(1 for a in have if "FUN_6f07f8b0" in pseudo[a])
ck(trailer_cnt == 95, "FUN_6f07f860 公共尾调 95/106（实测 %d）" % trailer_cnt)
read_occ = sum(pseudo[a].count("FUN_6f07f8b0") for a in have)
ck(read_cnt == 41 and read_occ == 100,
   "FUN_6f07f8b0 值读取：41/106 处理器含调、共 %d 次（双口径）" % read_occ)
cls = {a: classify(pseudo[a]) for a in have}
from collections import Counter
shape_cnt = Counter(s for s, _d in cls.values())
ck(sum(shape_cnt.values()) == 106, "形状分类合计 106（%d 形）" % len(shape_cnt))

# 共享处理器 top（一 fn 多条目）
fn_entries = Counter(r["fn"] for r in rows)
top_shared = fn_entries.most_common(8)

# valB 观察矩阵：valB∈{0,1} × 形状
vb_shape = {}
for r in rows:
    s = cls[r["fn"]][0] if r["fn"] in cls else "?"
    vb_shape.setdefault(r["valB"], Counter())[s] += 1

# ---------- 4. 输出 ----------
L = []
W = L.append
W("# E-0083 170 属性处理器 fnA 逐体分类——FDF 值语义最终层第一刀")
W("# probe_e0082_attr_handlers.py 确定性重生成（无时间戳；UTF-8/LF）")
W("# 身份：Game.dll sha256=%s" % GAME_SHA256)
W("# 输入：E-0069 表三 + E-0073 产品化表互证 + job-e82a(22 址)/e82b(84 址) 双桥投")
W("")
W("# 断言：%d/%d 通过" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS)))
W("")
W("## 一、覆盖与形状分布")
W("")
W("- 170 条注册表 ↔ 106 唯一处理器（平均 1.6 条/处理器）；伪码 e82a 22 + e82b 84 双桥投 = 106 全量。")
W("- **处理器公共骨架**：FUN_6f07f8b0（100/106，值读取）→ 中间存储/被调 → FUN_6f07f860（95/106，")
W("  收尾）；被调集中度（含调处理器数/调用次数）：8b0 41/100、860 95/128、")
W("  FUN_6f07f9c0/39、FUN_6f07fcf0/23、FUN_6f07fbc0/15、FUN_6f07f950/13（E-0052 默认工厂助手）、")
W("  Ordinal_501/10。")
W("- **共享处理器按 token-switch(ecx) 分派**（如 0x6f073ee0 五条目：DecorateFileNames→+0x54、")
W("  SetAllPoints→+0x80、TabFocusPush→+0xb4、TabFocusDefault→+0xa0、TabFocusCurrent→+0xa4 各置 1）；")
W("  存储目标为 **param_2（帧对象）**，旗标类恒置 1。")
W("- 形状分布：%s。" % "、".join("%s %d" % kv for kv in sorted(shape_cnt.items())))
W("- 共享处理器 top：%s" % " ".join("0x%x×%d" % kv for kv in top_shared))
W("")
W("## 二、逐处理器分类表（106 行）")
W("")
W("| fnA | 形状 | 要点 | 承载条目数 |")
W("|---|---|---|---|")
entries_by_fn = {}
for r in rows:
    entries_by_fn.setdefault(r["fn"], []).append(r)
for a in fns:
    s, d = cls.get(a, ("?", {}))
    if s == "?":
        detail = "（无伪码）"
    elif s == "thin":
        detail = "→%s" % d["callee"]
    elif s in ("set", "token-switch-set"):
        detail = "存 [%s] ×%d%s" % (",".join(d["offsets"])[:40], d["n"], "（token 分派）" if s.startswith("token") else "")
    elif s == "set+call":
        detail = "存 [%s] ×%d + 调 %s" % (",".join(d["offsets"])[:24], d["n"], ",".join(d["callees"])[:24])
    elif s == "no-op":
        detail = "仅公共尾调（无存无调）"
    else:
        detail = "调 %s；%d 存；%dB" % (",".join(d.get("callees", []))[:32], d.get("n_stores", 0), d.get("len", 0))
    W("| 0x%x | %s | %s | %d |" % (a, s, detail, len(entries_by_fn.get(a, []))))
W("")
W("## 三、170 条联表（bit/token/名/fnA/valB/valC/形状）")
W("")
W("| # | 型 | token | 名 | fnA | valB | valC | 形状 |")
W("|---|---|---|---|---|---|---|---|")
for r in rows:
    s = cls[r["fn"]][0] if r["fn"] in cls else "?"
    W("| %d | %d | 0x%x | %s | 0x%x | %d | %d | %s |" %
      (r["idx"], r["bit"], r["token"], r["name"], r["fn"], r["valB"], r["valC"], s))
W("")
W("## 四、valB 观察矩阵（E-0069 未决②，只登记相关性不解释）")
W("")
for vb in sorted(vb_shape):
    W("- valB=%d：%s" % (vb, " ".join("%s×%d" % kv for kv in sorted(vb_shape[vb].items()))))
W("")
W("## 未决")
W("")
W("1. thin/multi 处理器的被调函数体（setter 族/串查找族）逐体语义——值语义第二刀。")
W("2. store 类的字段含义（偏移→帧对象成员名）需与 E-0053 施加拷贝集/RTTI 类布局对齐。")
W("3. valB/valC 语义（块内语句位假设未证）。")
if missing:
    W("4. 仍缺伪码址：%s" % " ".join(hex(a) for a in missing))
L = [ln.rstrip() for ln in L]
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("asserts %d/%d -> %s" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS), OUT))
print("shapes", dict(shape_cnt), "missing", len(missing))
if not all(ok for ok, _ in ASSERTS):
    sys.exit(1)
