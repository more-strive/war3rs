#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0017 F2 增补：REA raw 三份消化（e17a/e17b/e17c）→ summaries/e0017-f2-rea.txt。

每份 raw 逐条断言 subject sha256 == Game.dll e04d1716…7b09d0c3a（AGENTS 纪律）。
evidence_id 全列；batch_decompile 逐体伪码全文收录；procedure_callers 列收录；
procedure_assembly 收录。确定性：无时间戳，双跑同 sha256（UTF-8+LF）。
"""

import hashlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    ("e17a 帧树装配批（batch 5 体 + 6f0a26b0/6f09d2b0 callers）",
     "out-20261111234944-e17a-frametree-c504.json"),
    ("e17b CBattleNetGateways 面（6f2f08a0/6f2b6d90 callers + batch 7 体）",
     "out-20261111234959-e17b-gateways-q5vo.json"),
    ("e17c 挂接/alpha/CDataStore 追补（batch 9 体 + 6f098390/6f04dcb0 callers + 6f0a26b0 汇编）",
     "out-20261111235259-e17c-attach-alpha-fqs3.json"),
]

OUT = []
FAIL = []
CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    OUT.append(("  [OK] " if cond else "  [FAIL] ") + msg)
    if not cond:
        FAIL.append(msg)


def emit(s=""):
    OUT.append(s)


def results(path):
    d = json.loads((ROOT / "evidence" / "raw" / path).read_text(encoding="utf-8"))
    return d["results"]


def subject_of(res):
    sc = res["result"]["structuredContent"]
    nr = sc.get("normalized_result", sc)
    # open_binary: result 直接；其他: evidence 块内 subject
    if isinstance(nr, dict) and "subject" in nr:
        return nr["subject"]
    ev = nr.get("evidence") if isinstance(nr, dict) else None
    if isinstance(ev, dict) and "subject" in ev:
        return ev["subject"]
    # 逐 content text 解析兜底
    for it in res["result"].get("content", []):
        try:
            j = json.loads(it.get("text", "{}"))
            if "subject" in j:
                return j["subject"]
        except Exception:
            pass
    return None


def nr_of(res):
    sc = res["result"]["structuredContent"]
    return sc.get("normalized_result", sc)


def ev_of(res):
    nr = nr_of(res)
    return nr.get("evidence_id") if isinstance(nr, dict) else None


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    emit("E-0017 F2 REA 消化（parse_e0017_f2.py v1；源 raw 三份在 evidence/raw/）")
    emit("目标断言：Game.dll sha256 %s" % GAME_SHA)
    emit("")
    for title, path in RAWS:
        emit("=" * 72)
        emit("== %s" % title)
        emit("== raw: %s" % path)
        rp = ROOT / "evidence" / "raw" / path
        emit("   raw sha256=%s" % hashlib.sha256(rp.read_bytes()).hexdigest())
        for res in results(path):
            tool = res["call"]["tool"]
            subj = subject_of(res)
            ok = isinstance(subj, dict) and subj.get("digest", {}).get("sha256") == GAME_SHA
            if tool != "open_binary":
                check(ok, "%s subject sha256==Game.dll（%s）" % (
                    tool, sorted(res["call"]["args"].values())[0] if res["call"]["args"] else ""))
            nr = nr_of(res)
            ev = ev_of(res)
            emit("  -- %s %s ev=%s" % (tool,
                                       sorted(map(str, res["call"]["args"].values()))[:1], ev))
            if tool == "batch_decompile":
                items = nr.get("items", [])
                agg = nr.get("aggregate") or nr.get("summary") or {}
                emit("     batch: %d 项，聚合=%s" % (len(items), json.dumps(agg, ensure_ascii=False)))
                for it in items:
                    pc = it.get("pseudocode") or ""
                    emit("  " * 2 + "== %s（%d 行伪码）==" % (it.get("address"), pc.count("\n") + 1))
                    for ln in pc.splitlines():
                        emit("  | " + ln)
            elif tool == "procedure_callers":
                callers = nr if isinstance(nr, list) else nr.get("callers", [])
                emit("     callers(%d): %s" % (len(callers), " ".join(callers)))
            elif tool == "procedure_assembly":
                asm = nr if isinstance(nr, str) else json.dumps(nr, ensure_ascii=False)
                emit("     assembly:")
                for ln in asm.splitlines():
                    emit("  | " + ln)
        emit("")
    emit("## 断言汇总：%d 项，失败 %d 项" % (CHECKS[0], len(FAIL)))
    if FAIL:
        for f in FAIL:
            emit("  FAIL: %s" % f)
        raise SystemExit(1)
    out = ROOT / "evidence" / "summaries" / "e0017-f2-rea.txt"
    out.write_text("\n".join(OUT) + "\n", encoding="utf-8", newline="\n")
    sys.stderr.write("written %s (%d lines)\n" % (out, len(OUT)))


if __name__ == "__main__":
    main()
