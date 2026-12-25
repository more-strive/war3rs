# probe_e0342c_evtsched_runtime.py
# E-0342 增补 C 取证解析（v1，2026-12-25）：EvtSched 时钟回调/事件槽/管理器门写方静态面＋三路运行期同表＋定时器堆节点
# 输入：evidence/raw/out-20261225090355-job_e0342r_evtsched-owsx.json（sha256 钉定）
#       + evidence/experiments/e0342c-rt-*.jsonl.gz（gz 解压后逐行 JSON，sha256 钉定）
# 产物：evidence/summaries/e0342c-evtsched-runtime.txt（自足：raw sha + 关键体摘录 + 运行期三路汇总表 + 节点序列）
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342c_evtsched_runtime.py [--write|--check]
import gzip
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
EXP = os.path.join(ROOT, "evidence", "experiments")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342c-evtsched-runtime.txt")

RAWS = ["out-20261225090355-job_e0342r_evtsched-owsx.json"]
GZ = ["e0342c-rt-menuplay-dota.jsonl.gz", "e0342c-rt-menuplay-melee.jsonl.gz",
      "e0342c-rt-loadfile-melee.jsonl.gz", "e0342c-rt-timernodes.jsonl.gz"]


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def raw_items(raw):
    for r in raw.get("results", []):
        c = r.get("call", {})
        try:
            j = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        yield c.get("tool"), c.get("args") or {}, j.get("normalized_result"), r["result"].get("isError")


def find_pc(raw, addr):
    for t, a, nr, err in raw_items(raw):
        if t == "batch_decompile" and isinstance(nr, dict):
            for it in nr.get("items", []):
                if str(it.get("address", "")).lower() == addr.lower() and (it.get("pseudocode") or it.get("assembly")):
                    return it.get("pseudocode") or it.get("assembly")
    return ""


def find_asm(raw, addr):
    want = addr.lower()
    for t, a, nr, err in raw_items(raw):
        if t == "procedure_assembly" and str(a.get("procedure", "")).lower() == want and isinstance(nr, str):
            return nr
    return ""


def find_callers(raw, addr):
    want = addr.lower()
    for t, a, nr, err in raw_items(raw):
        if t == "procedure_callers" and str(a.get("procedure", "")).lower() == want and isinstance(nr, list):
            return nr
    return None


def load_gz(name):
    rows = []
    with gzip.open(os.path.join(EXP, name), "rt", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    rows.append(json.loads(line))
                except Exception:
                    pass
    return rows


def summarize_run(name):
    rows = load_gz(name)
    out = ["### " + name, "samples=%d" % len(rows)]
    if not rows:
        out.append("(empty)")
        return out
    # 状态转移序列
    seq = []
    cur = None
    for r in rows:
        st = r.get("st278", r.get("st"))
        if st != cur:
            seq.append((round(r.get("t", 0), 3), st, r.get("scr"), r.get("1c70"), r.get("2250"), r.get("225c")))
            cur = st
    out.append("state_transitions=" + json.dumps(seq))
    vals = [r for r in rows if r.get("st278", r.get("st")) == 4]
    if vals:
        out.append("playing_samples=%d" % len(vals))
        out.append("1c70=%s..%s 2250=%s..%s 225c=%s..%s 2258=%s..%s" % (
            min(r.get("1c70") for r in vals), max(r.get("1c70") for r in vals),
            min(r.get("2250") for r in vals), max(r.get("2250") for r in vals),
            min(r.get("225c") for r in vals), max(r.get("225c") for r in vals),
            min(r.get("2258") for r in vals), max(r.get("2258") for r in vals)))
        out.append("m38=%s m3c=%s dat81d4=%s tag=%s 610=%s 614=%s" % (
            sorted(set(r.get("m38") for r in vals), key=str), sorted(set(r.get("m3c") for r in vals), key=str),
            sorted(set(r.get("dat81d4") for r in vals)), sorted(set(r.get("tag") for r in vals)),
            sorted(set(r.get("610") for r in vals)), sorted(set(r.get("614") for r in vals))))
        out.append("h0_40=%s..%s h0_48=%s h0_44=%s smax=%s" % (
            vals[0].get("h0_40"), vals[-1].get("h0_40"), sorted(set(r.get("h0_48") for r in vals)),
            sorted(set(r.get("h0_44") for r in vals)), sorted(set(r.get("h0_50") for r in vals))[-1] if vals else None))
    # 队列类型
    qtypes = set()
    for r in rows:
        for q in (r.get("q") or []):
            if q:
                qtypes.add(str(q[0]))
    out.append("qtypes=" + json.dumps(sorted(qtypes)))
    return out


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    L = []
    L.append("# E-0342 增补 C 取证摘要：EvtSched 时钟回调/事件槽/管理器门写方＋三路运行期同表")
    L.append("# 生成：python -I evidence/parsers/probe_e0342c_evtsched_runtime.py [--write|--check]")
    L.append("")
    L.append("## §0 输入 sha256")
    for n in RAWS:
        p = os.path.join(RAW, n)
        L.append("raw %s %s" % (n, sha(p)))
    for n in GZ:
        p = os.path.join(EXP, n)
        L.append("exp %s %s" % (n, sha(p)))
    L.append("")
    raw = json.loads(open(os.path.join(RAW, RAWS[0]), "rb").read().decode("utf-8"))
    L.append("## §1 EvtSched 体级摘录（raw e0342r）")
    for addr in ("0x6f057a90", "0x6f05b360", "0x6f05d5d0", "0x6f05df90", "0x6f30e540", "0x6f30d640",
                 "0x6f05ae90", "0x6f154d40", "0x6f14cd40", "0x6f30c8c0", "0x6f058060", "0x6f30b8c0", "0x6f306fd0"):
        pc = find_pc(raw, addr)
        asm = find_asm(raw, addr)
        L.append("### %s" % addr)
        if pc:
            L.append(pc[:1800])
        elif asm:
            L.append(asm[:1800])
        else:
            L.append("(body not in raw; see evidence/raw + zero-bridge capstone)")
        L.append("")
    L.append("## §2 callers（raw e0342r）")
    for addr in ("0x6f05ae90", "0x6f05d5d0", "0x6f05df90", "0x6f057a90", "0x6f058060",
                 "0x6f30b8c0", "0x6f306fd0", "0x6f30e540", "0x6f30d640", "0x6f14cd40", "0x6f154d40", "0x6f05b360"):
        L.append("%s -> %s" % (addr, json.dumps(find_callers(raw, addr))))
    L.append("")
    L.append("## §3 运行期三路汇总（evidence/experiments/*.jsonl.gz）")
    for n in GZ[:3]:
        L.extend(summarize_run(n))
        L.append("")
    L.append("## §4 定时器堆节点序列（e0342c-rt-timernodes.jsonl.gz）")
    rows = load_gz(GZ[3])
    L.append("samples=%d" % len(rows))
    seen = {}
    for r in rows:
        for hp in r.get("heaps", []):
            for nd in hp.get("nodes", []):
                k = nd.get("ptr")
                seen.setdefault(k, []).append((round(r.get("t", 0), 3), round(nd.get("due", 0), 3),
                                               round(nd.get("timeout", 0), 3), nd.get("flags10"), nd.get("seq14")))
    for k, v in sorted(seen.items()):
        if len(v) >= 2:
            L.append("%s %s" % (k, json.dumps(v[:6])))
    L.append("")
    text = "\n".join(L) + "\n"
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if mode == "--write":
        open(OUT, "w", encoding="utf-8", newline="\n").write(text)
        print("WROTE", OUT, "sha256=" + h, "bytes=" + str(len(text.encode("utf-8"))))
    else:
        cur = open(OUT, "rb").read()
        ok = hashlib.sha256(cur).hexdigest() == h
        print("CHECK", "OK" if ok else "MISMATCH", "sha256=" + h)
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
