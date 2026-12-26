# probe_e0342u_runtime_capture.py
# E-0342 增补 F 取证解析（v1，2026-12-26）：运行期只读高频探针捕获 EvtSched 队列 0x1c(GameReady) 事件项残块。
# 方法：单线程超高频只读轮询 EvtSched ctx 头域（ctx+0x1bc/+0x1c0，8B/轮）+ 已发现事件池块残块
#      （出队释放后内容保留至下次同池分配覆盖，轮询块 +0xc..+0x24）。窗口模式+离屏；零注入/零写/零挂起。
# 输入：evidence/experiments/e0342u-rt-fast-1c-run1.jsonl.gz
#       evidence/experiments/e0342u-rt-fast-1c-run2.jsonl.gz
# 产物：evidence/summaries/e0342u-runtime-capture-1c.txt
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342u_runtime_capture.py [--write|--check]
import gzip
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXP = os.path.join(ROOT, "evidence", "experiments")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342u-runtime-capture-1c.txt")
FILES = [
    "e0342u-rt-fast-1c-run1.jsonl.gz",
    "e0342u-rt-fast-1c-run2.jsonl.gz",
]


def sha_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def load(name):
    rows = [json.loads(l) for l in gzip.open(os.path.join(EXP, name), "rt", encoding="utf-8") if l.strip()]
    caps = [r for r in rows if str(r.get("ev", "")).startswith("CAPTURE_1C")]
    states = [r for r in rows if r.get("ev") == "state"]
    queues = [r for r in rows if r.get("ev") == "queue_head_positive"]
    summary = [r for r in rows if r.get("ev") == "summary"][0]
    return rows, caps, states, queues, summary


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    assert mode in ("--write", "--check")
    lines = ["# E-0342 增补 F：0x1c(GameReady) 运行期事件队列项单点捕获（probe_e0342u_runtime_capture.py）"]
    parsed = []
    for name in FILES:
        p = os.path.join(EXP, name)
        assert os.path.isfile(p), p
        rows, caps, states, queues, summary = load(name)
        lines.append("exp %s sha256 %s rows=%d" % (name, sha_file(p), len(rows)))
        assert summary.get("state_last") == 4 and summary.get("captures", 0) >= 1, summary
        assert len(states) >= 1 and states[-1]["st"] == 4
        parsed.append((name, rows, caps, states, queues, summary))
        lines.append("  summary iters=%d duration=%s pos_events=%d captures=%d state_last=%d" % (
            summary["iters"], summary["duration"], summary["pos_events"], summary["captures"], summary["state_last"]))
        lines.append("  states=" + ",".join("%.3f->%d" % (s["t"], s["st"]) for s in states))

    # run1：捕捉到 3 次同块 0x1c 残块（链字段变化期间仍保留 slot=0x18/type=0x1c），
    # 且首个捕获在 state 3 之后、state 4 之前；同 tick 的 type 0x18 队列项先出现。
    name, rows, caps, states, queues, summary = parsed[0]
    assert len(caps) == 3, len(caps)
    for c in caps:
        assert c["ev"] == "CAPTURE_1C_RESIDUE"
        assert c["slot"] == 0x18 and c["type"] == 0x1c and c["len"] == 4 and c["alloc"] == 0x100
        assert c["tick"] == 97871093
        assert c["t"] < states[-1]["t"]
    st3 = [s for s in states if s["st"] == 3][-1]
    st4 = [s for s in states if s["st"] == 4][0]
    assert st3["t"] < caps[0]["t"] < st4["t"]
    assert any(q["slot"] == 0x18 and q["tick"] == caps[0]["tick"] for q in queues)
    lines.append("  run1: first cap t=%.5f slot=0x18 type=0x1c tick=%d len=%d alloc=0x%x" % (
        caps[0]["t"], caps[0]["tick"], caps[0]["len"], caps[0]["alloc"]))
    lines.append("  run1: state3 t=%.5f < cap t=%.5f < state4 t=%.5f (Δ=%.3fs)" % (
        st3["t"], caps[0]["t"], st4["t"], st4["t"] - caps[0]["t"]))
    lines.append("  run1: cap block snapshots=%d (t=%s)" % (len(caps), ",".join("%.5f" % c["t"] for c in caps)))

    # run2：单帧捕获 0x1c 残块（tick=97907531,len=4,alloc=0x100；data_hex=原始观察值），
    # 0.095s 后 state 4。
    name, rows, caps, states, queues, summary = parsed[1]
    assert len(caps) == 1, len(caps)
    c = caps[0]
    assert c["ev"] == "CAPTURE_1C_RESIDUE"
    assert c["slot"] == 0x18 and c["type"] == 0x1c and c["len"] == 4 and c["alloc"] == 0x100
    assert c["tick"] == 97907531 and c.get("data_hex") == "00000128"
    st3 = [s for s in states if s["st"] == 3][-1]
    st4 = [s for s in states if s["st"] == 4][0]
    assert st3["t"] < c["t"] < st4["t"]
    lines.append("  run2: cap t=%.5f slot=0x18 type=0x1c tick=%d len=%d alloc=0x%x data_hex=%s" % (
        c["t"], c["tick"], c["len"], c["alloc"], c["data_hex"]))
    lines.append("  run2: state3 t=%.5f < cap t=%.5f < state4 t=%.5f (Δ=%.3fs)" % (
        st3["t"], c["t"], st4["t"], st4["t"] - c["t"]))
    lines.append("  说明：len=4 与静态链 6f850780(1)→6f84c9a0 4B param 数据一致；data_hex 为残块阶段并发复用数据缓冲的原值观察，不用于语义外推；")
    lines.append("        slot=0x18(=24)/type=0x1c(=28) 与增补 D 事实 D1 的 EvtSched 槽 0x18 payload+4=0x1c 一致；两次独立运行均在捕获后 0.095–0.149s 观测到 state 3→4。")
    text = "\n".join(lines) + "\n"
    if mode == "--write":
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote", OUT, sha_file(OUT))
    else:
        old = open(OUT, encoding="utf-8").read()
        assert old == text, "摘要复跑哈希不一致"
        print("check", OUT, sha_file(OUT))


if __name__ == "__main__":
    main()
