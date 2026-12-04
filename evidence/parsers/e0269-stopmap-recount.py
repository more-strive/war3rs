# e0269-stopmap-recount.py v1 — STOPMAP-W 停点表独立重数（2026-12-03→12-04 只测窗；零 REA job）
# 目的：不借助生成器的 Rust 选择码，用纯字符串判据把落盘的逐条 journal 重选一遍停点，与测试写出的
#       stops.tsv / kinds.tsv / pre_run.tsv / meta.txt / anomalies.tsv 对账（验收口径「行数与 journal 原始
#       条目对得上」的第二通道；第一通道＝测试内回读核验 crates/war3/tests/stopmap/check.rs）。
#       判据是分组级的（K-*/U-*/R-*/E-*/I-* 只比组内总数；T-*／D-*／非 journal 源逐行比），
#       不复刻 Rust 规则体的全部字段语义。
# 输入：melee_stopmap_e0269 的落盘目录 <落盘根>/<用例>/<跑>/（布局见 crates/war3/tests/melee_stopmap_e0269.rs 模块头）
# 输出：stdout（逐跑读数＋ OK / PROBLEMS；末行 ALL OK 或 DISCREPANCIES FOUND；退出码 0/1）
# 用法：python -I evidence/parsers/e0269-stopmap-recount.py <落盘根>/<用例> [跑名 ...]
#       例：STOPMAP_OUT=<根> STOPMAP_FULL_FRAMES=3 cargo test --workspace --test melee_stopmap_e0269 stopmap_short_window -- --nocapture
#           python -I evidence/parsers/e0269-stopmap-recount.py <根>/short
import collections
import io
import os
import re
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")

RUN_KINDS = ("HostRun", "ActionRun", "TimerHandlerRun", "ForGroupMemberRun")
EXIT_RE = re.compile(r"outcome: (?:Some\()?:Ok\(VmExit \{ code: (\d+)")
TICK_STOP_KINDS = {
    "BufferDepleted": lambda d: True,
    "GateClosed": lambda d: True,
    "StateMirrorConflict": lambda d: True,
    "TimerDomainTap": lambda d: "gate_open: false" in d,
    "ObserverDispatch": lambda d: ("proceed: false" in d)
    or ("station_called: true, station_accepted: false" in d),
    "ObserverSaveArm": lambda d: "proceed: false" in d,
}
ROUTE_STOP = ("Unsupported", "ParseError", "JoinParamsMissing", "accepted: false", "SlotError")
ORDER_STOP = (
    "Rejected(",
    "OwnerSupportUnclosed",
    "CantPath",
    "ZeroSpeedHeld",
    "gave_up: true",
)
EVENT_STOP = ("outcome: Unsupported", "outcome: ParseError")
STAMP_STOP = ("OutboundRejected", "SessionRejected")
PRE_RUN_SOURCES = ("compiler", "boot", "boot-init", "chain-pump")
# source order used by the generator (frame first, then this rank, then seq)
RANK = {
    "compiler": 0,
    "boot": 1,
    "boot-init": 2,
    "corpus": 3,
    "trigger-journal": 4,
    "chain-pump": 5,
    "unit-orders": 6,
    "chain-routes": 7,
    "chain-events": 8,
    "input-stamps": 9,
    "tick-journal": 10,
    "ai-drive": 11,
    "ai-state": 12,
}
JOURNALS = (
    ("trigger-journal", "journal_trigger.tsv", "trigger"),
    ("tick-journal", "journal_tick.tsv", "tick"),
    ("unit-orders", "journal_unit_orders.tsv", "unit_orders"),
    ("chain-routes", "journal_routes.tsv", "routes"),
    ("chain-events", "journal_events.tsv", "events"),
    ("input-stamps", "journal_stamps.tsv", "stamps"),
    ("ai-drive", "journal_drive.tsv", "drive"),
)


def tsv(path):
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    head = lines[0].split("\t")
    rows = [ln.split("\t") for ln in lines[1:] if ln]
    return head, rows


def by_rule_sum(by_rule, prefix):
    if prefix.endswith("*"):
        return sum(n for rule, n in by_rule.items() if rule.startswith(prefix[:-1]))
    return by_rule.get(prefix, 0)


def recount(root, tag):
    d = os.path.join(root, tag)
    problems = []
    h, stops = tsv(os.path.join(d, "stops.tsv"))
    assert h[0] == "frame" and h[3] == "source" and h[4] == "rule", h
    by_rule = collections.Counter(r[4] for r in stops)
    by_source = collections.Counter(r[3] for r in stops)

    # --- independent expectations from the raw journals (string patterns only) ---
    expect = collections.Counter()
    journal_stop_rows = 0
    detail_counts = {}
    for source, fname, _ in JOURNALS:
        _, rows = tsv(os.path.join(d, fname))
        detail_counts[source] = len(rows)
        for r in rows:
            kind, detail = r[4], r[7]
            hit = None
            if source == "trigger-journal":
                if kind == "HostRun" and "ran: false" in detail:
                    hit = "T-NOTFOUND"
                elif kind in RUN_KINDS and "outcome: Some(Err(" in detail or (
                    kind in RUN_KINDS and kind != "HostRun" and "outcome: Err(" in detail
                ):
                    hit = "T-ERR"
                elif kind in RUN_KINDS:
                    m = EXIT_RE.search(detail)
                    if m and m.group(1) != "1":
                        hit = "T-EXIT"
                elif kind == "RegistrationRejected":
                    hit = "T-REJ"
                elif kind == "Dispatched" and "EvalBlocked" in detail:
                    hit = "T-EVAL"
            elif source == "tick-journal":
                if kind in TICK_STOP_KINDS and TICK_STOP_KINDS[kind](detail):
                    hit = "K-*"
            elif source == "unit-orders":
                if any(m in detail for m in ORDER_STOP):
                    hit = "U-*"
            elif source == "chain-routes":
                if any(m in detail for m in ROUTE_STOP):
                    hit = "R-*"
            elif source == "chain-events":
                if any(m in detail for m in EVENT_STOP):
                    hit = "E-*"
            elif source == "input-stamps":
                if any(m in detail for m in STAMP_STOP):
                    hit = "I-*"
            elif source == "ai-drive":
                hit = "D-*"  # every drive note is a stop
            if hit:
                expect[hit] += 1
                journal_stop_rows += 1
            # every row flagged is_stop=1 must be matched by an independent pattern, and vice versa
            if r[5] == "1" and hit is None:
                problems.append("%s seq %s flagged stop but no independent pattern" % (source, r[0]))
            if r[5] == "0" and hit is not None:
                problems.append("%s seq %s matches pattern %s but not flagged" % (source, r[0], hit))

    # --- pre_run.tsv: non-journal sources (compiler / boot / boot-init / chain-pump) ---
    hp, pre = tsv(os.path.join(d, "pre_run.tsv"))
    assert hp[:3] == ["source", "rule", "seq"] and hp[5] == "is_stop", hp
    pre_stops = [(r[0], r[2], r[1]) for r in pre if r[5] == "1"]
    mem_stops = [
        (r[3], r[11], r[4]) for r in stops if r[3] in PRE_RUN_SOURCES
    ]
    if pre_stops != mem_stops:
        problems.append("pre_run.tsv is_stop rows != stops.tsv rows of non-journal sources")
    for r in pre:
        if r[5] == "1" and r[0] == "compiler" and "native 形参声明" in r[6]:
            problems.append("compiler declaration note counted as stop")
        if r[0] == "compiler" and "native 形参声明" not in r[6] and r[5] != "1":
            problems.append("compiler non-declaration record not counted as stop")
    pre_counts = collections.Counter(r[0] for r in pre)

    # grouped comparison per rule family (journal sources only)
    groups = (
        ("T-", ("T-ERR", "T-EXIT", "T-NOTFOUND", "T-REJ", "T-EVAL")),
        ("K-*", ("K-*",)),
        ("U-*", ("U-*",)),
        ("R-*", ("R-*",)),
        ("E-*", ("E-*",)),
        ("I-*", ("I-*",)),
    )
    trig_rules = collections.Counter(r[4] for r in stops if r[3] == "trigger-journal")
    if dict(trig_rules) != {k: v for k, v in expect.items() if k.startswith("T-")}:
        problems.append("T-* grouped mismatch: stops=%s patterns=%s" % (dict(trig_rules), dict(expect)))
    for g, keys in groups[1:]:
        if by_rule_sum(by_rule, g) != sum(expect[k] for k in keys):
            problems.append("%s grouped mismatch: stops=%d patterns=%d" % (g, by_rule_sum(by_rule, g), sum(expect[k] for k in keys)))

    # --- conservation: stops.tsv rows == journal stop rows + pre_run stop rows + ai + corpus ---
    other = sum(n for s, n in by_source.items() if s not in PRE_RUN_SOURCES and s not in dict((j[0], 1) for j in JOURNALS))
    if len(stops) != journal_stop_rows + len(pre_stops) + other:
        problems.append("conservation: stops=%d journal=%d pre_run=%d other=%d" % (len(stops), journal_stop_rows, len(pre_stops), other))
    if int(meta_of(d).get("stops", "-1")) != len(stops):
        problems.append("meta stops != stops.tsv rows")

    # --- journal totals vs kinds.tsv sums ---
    _, kinds = tsv(os.path.join(d, "kinds.tsv"))
    ksum = collections.Counter()
    for r in kinds:
        ksum[r[0]] += int(r[4])
    jt = dict(kv.split("=") for kv in meta_of(d)["journal_totals"].split(" "))
    for src, fname, key in JOURNALS:
        if ksum[src] != int(jt[key]):
            problems.append("kinds sum %s=%d != meta %s" % (src, ksum[src], jt[key]))
        if src != "tick-journal" and detail_counts[src] != int(jt[key]):
            problems.append("%s detail rows %d != total %s" % (src, detail_counts[src], jt[key]))

    # --- sortedness of stops.tsv by (frame, source rank, seq) ---
    keys = [(int(r[0]), RANK.get(r[3], 99), int(r[11])) for r in stops]
    if keys != sorted(keys):
        problems.append("stops.tsv not sorted by first occurrence")

    meta = meta_of(d)
    print("== %s ==" % tag)
    print("  stops.tsv rows=%d by rule=%s by source=%s" % (len(stops), dict(by_rule), dict(by_source)))
    print("  independent journal-pattern hits=%s (K-*/U-*/R-*/E-*/I-* are grouped)" % dict(expect))
    print("  journal rows: %s; kinds sums=%s" % (detail_counts, dict(ksum)))
    print("  pre_run.tsv rows by source=%s (is_stop rows=%d)" % (dict(pre_counts), len(pre_stops)))
    print("  meta: frames=%s game_ms_end=%s wall_ms_total=%s anomalies=%s" % (meta.get("frames"), meta.get("game_ms_end"), meta.get("wall_ms_total"), meta.get("anomalies")))
    print("        main_exit=%s init_chain=%s chain_pump_errors=%s chain_steps=%s" % (meta.get("main_exit"), meta.get("init_chain"), meta.get("chain_pump_errors"), meta.get("chain_steps")))
    print("        compile_unsupported=%s" % meta.get("compile_unsupported"))

    # AI state: an A-UNDRIVEN row needs script_compiled=true in ai_signatures.tsv, and every
    # sampled thread must show ops_used 0 (thread tuple = slot:code:waiting:sleep:ops).
    a = by_rule.get("A-UNDRIVEN", 0)
    if a:
        _, ai = tsv(os.path.join(d, "ai_signatures.tsv"))
        if not any(r[3] == "true" for r in ai):
            problems.append("A-UNDRIVEN row but no script_compiled=true in ai_signatures.tsv")
        for r in ai:
            m = re.search(r"threads=\d+\[([^\]]*)\]", r[5])
            for tup in (m.group(1).split(",") if m and m.group(1) else []):
                if tup.split(":")[4] != "0":
                    problems.append("A-UNDRIVEN row but a thread shows ops_used != 0: %s" % r[5])
        if a != sum(1 for r in ai if r[3] == "true" and "sc=true" in r[5]) and a != 1:
            problems.append("A-UNDRIVEN rows=%d but ai_signatures armed runs differ" % a)

    # anomalies independent pattern: denormal-looking floats in the raw trigger journal
    _, trig = tsv(os.path.join(d, "journal_trigger.tsv"))
    den = re.compile(r"(radius|due|old|new): ([0-9.e+-]+)")
    n_den = 0
    for r in trig:
        for m in den.finditer(r[7]):
            v = float(m.group(2))
            if v != 0.0 and v < 1e-30:
                n_den += 1
    if n_den != int(meta.get("anomalies", "-1")):
        problems.append("anomalies: independent denormal count %d != meta %s" % (n_den, meta.get("anomalies")))
    _, an = tsv(os.path.join(d, "anomalies.tsv"))
    if len(an) != n_den:
        problems.append("anomalies.tsv rows %d != independent count %d" % (len(an), n_den))
    print("  independent denormal count=%d (anomalies.tsv rows=%d)" % (n_den, len(an)))
    if problems:
        print("  PROBLEMS (%d):" % len(problems))
        for p in problems[:20]:
            print("   - " + p)
    else:
        print("  OK: no discrepancies")
    return not problems


def meta_of(d):
    with open(os.path.join(d, "meta.txt"), encoding="utf-8") as f:
        return dict(ln.split("=", 1) for ln in f.read().split("\n") if "=" in ln)


def main():
    root = sys.argv[1]
    tags = sys.argv[2:] or sorted(
        d for d in os.listdir(root) if os.path.isdir(os.path.join(root, d))
    )
    ok = True
    for t in tags:
        ok = recount(root, t) and ok
    print("ALL OK" if ok else "DISCREPANCIES FOUND")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
