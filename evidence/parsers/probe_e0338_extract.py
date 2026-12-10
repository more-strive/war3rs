#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0338_extract.py — E-0338 装载会话执行链 raw 定点提取（取证窗 2026-12-10）。

输入：evidence/raw/out-*-e0338a-*.json / out-*-e0338b-*.json（rea-job 原始输出）。
输出：evidence/summaries/e0338-loadchain.txt（确定性摘要，双跑同哈希；期望值不取自
产品实现输出——本窗纯取证零写码，摘要只转录 raw 事实）。

Evidence 信封实测形状（out-20261210081801-e0338a 逐工具核对）：
- batch_decompile：normalized_result.items[]{address,procedure,status,pseudocode}
- procedure_pseudo_code：normalized_result 同 items 单元素形状（容忍两形）
- procedure_callers：normalized_result = caller 地址字符串列表
- procedure_info：normalized_result = {name,entrypoint,basicblock_count,length,signature,...}
- procedure_assembly：normalized_result = "addr: INSN\\n..." 字符串
- search_bytes：normalized_result = 命中地址字符串列表
isError / status!=ok / 空结果=如实记 FAIL，不构成语义证据。
"""
import glob
import hashlib
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # evidence/
RAW = os.path.join(ROOT, "raw")
OUT_SUMMARY = os.path.join(ROOT, "summaries", "e0338-loadchain.txt")

JOBS = {
    "e0338a": "out-*-e0338a-session-channel-bodies-*.json",
    "e0338b": "out-*-e0338b-gamestart-sites-*.json",
    "e0338c": "out-*-e0338c-7e-senders-g1-registry-*.json",
    "e0338d": "out-*-e0338d-final-adjudication-*.json",
}


def load_results(path):
    j = json.load(open(path, encoding="utf-8"))
    return j.get("results") or []


def parse_text(content):
    if not content:
        return None, "empty content"
    texts = []
    obj = None
    for c in content:
        t = c.get("text") or ""
        texts.append(t)
        if obj is None and t.strip().startswith("{"):
            try:
                obj = json.loads(t)
            except json.JSONDecodeError:
                pass
    return obj, (None if texts else "no text")


def first_line(s, n=120):
    s = (s or "").strip().replace("\r", "")
    return s.split("\n", 1)[0][:n]


def item_rows(obj):
    """batch_decompile / pseudo_code 信封 → items 行列表。"""
    if not isinstance(obj, dict):
        return None
    nr = obj.get("normalized_result")
    if isinstance(nr, dict) and isinstance(nr.get("items"), list):
        return nr["items"]
    if isinstance(nr, list):  # 单地址 pseudo_code 兼容：列表行
        return nr if (nr and isinstance(nr[0], dict)) else None
    return None


def str_rows(obj):
    """callers / search_bytes 信封 → 地址字符串列表。"""
    if isinstance(obj, dict):
        nr = obj.get("normalized_result")
        if isinstance(nr, list):
            return nr
    if isinstance(obj, list):
        return obj
    return None


def fmt_call(call, obj, err):
    tool = call.get("tool")
    args = call.get("args") or {}
    head = ["## CALL %s %s" % (tool, json.dumps(args, sort_keys=True))]
    if err:
        return head + ["  ERROR: %s" % err], 1
    errs = 0
    body = []

    def add(x):
        body.append("  " + x)

    if tool in ("batch_decompile", "procedure_pseudo_code"):
        rows = item_rows(obj)
        if rows is None:
            add("SHAPE-FAIL: items 未命中")
            return head + body, 1
        for it in rows:
            addr = it.get("address") or "?"
            st = it.get("status") or "?"
            pc = it.get("pseudocode") or ""
            add("%s status=%s pseudocode_chars=%d first=%r"
                % (addr, st, len(pc), first_line(pc)))
            if st not in ("ok", "success", "succeeded"):
                errs += 1
        total = (obj.get("normalized_result") or {}).get("total")
        if total is not None:
            nrd = obj.get("normalized_result") or {}
            add("total=%s succeeded=%s failed=%s" % (total, nrd.get("succeeded"), nrd.get("failed")))
    elif tool == "procedure_callers":
        rows = str_rows(obj)
        if rows is None:
            add("SHAPE-FAIL: callers 未命中")
            return head + body, 1
        for a in rows:
            add("caller %s" % a)
        if not rows:
            add("callers=[]")
    elif tool == "search_bytes":
        nr = obj.get("normalized_result") if isinstance(obj, dict) else None
        rows = None
        if isinstance(nr, dict) and isinstance(nr.get("matches"), list):
            rows = nr["matches"]
        elif isinstance(nr, list):
            rows = nr
        if rows is None:
            add("SHAPE-FAIL: matches 未命中")
            return head + body, 1
        for r in rows:
            if isinstance(r, dict):
                proc = r.get("procedure") or {}
                add("hit %s seg=%s proc=%s(%s)"
                    % (r.get("address"), r.get("segment"), proc.get("name"), proc.get("address")))
            else:
                add("hit %s" % r)
        if not rows:
            add("matches=[]")
    elif tool == "procedure_info":
        nr = obj.get("normalized_result") if isinstance(obj, dict) else None
        if not isinstance(nr, dict):
            add("SHAPE-FAIL: info 未命中")
            return head + body, 1
        keep = {k: nr.get(k) for k in ("name", "entrypoint", "length", "basicblock_count", "signature") if nr.get(k) is not None}
        add(json.dumps(keep, sort_keys=True))
    elif tool == "procedure_assembly":
        nr = obj.get("normalized_result") if isinstance(obj, dict) else None
        if not isinstance(nr, str):
            add("SHAPE-FAIL: assembly 未命中")
            return head + body, 1
        lines = [l for l in nr.splitlines() if l.strip()]
        add("insn_lines=%d first=%r" % (len(lines), first_line(lines[0], 100)))
    elif tool == "open_binary":
        nr = obj.get("normalized_result") if isinstance(obj, dict) else None
        add(json.dumps(nr if nr is not None else obj, sort_keys=True, ensure_ascii=False)[:300])
    else:
        add("unhandled tool shape (raw 保留全文)")
    return head + body, errs


def main():
    write = "--write" in sys.argv
    out_lines = ["# E-0338 装载会话执行链摘要（确定性提取；来源 raw 逐调用回显）"]
    total_calls = 0
    total_err = 0
    files = []
    for tag, pat in sorted(JOBS.items()):
        matches = sorted(glob.glob(os.path.join(RAW, pat)))
        if not matches:
            out_lines.append("# JOB %s: raw 未落库（FAIL）" % tag)
            total_err += 1
            continue
        path = matches[0]
        files.append(os.path.basename(path))
        out_lines.append("# JOB %s raw=%s" % (tag, os.path.basename(path)))
        for r in load_results(path):
            call = r.get("call") or {}
            res = r.get("result")
            err = None
            obj = None
            if not isinstance(res, dict):
                err = "result shape %s" % type(res).__name__
            else:
                if res.get("isError"):
                    err = "isError"
                obj, e2 = parse_text(res.get("content"))
                if err is None and e2:
                    err = e2
            head_body, errs = fmt_call(call, obj, err)
            out_lines.extend(head_body)
            total_calls += 1
            total_err += errs
    out_lines.append("# 计数 calls=%d err=%d files=%s" % (total_calls, total_err, ",".join(files)))
    text = "\n".join(out_lines) + "\n"
    if write:
        with open(OUT_SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("WROTE %s sha256=%s" % (OUT_SUMMARY, h))
    ok = total_err == 0 and total_calls > 0 and "raw 未落库" not in text and "SHAPE-FAIL" not in text
    print("SELF-CHECK %s calls=%d err=%d" % ("PASS" if ok else "FAIL", total_calls, total_err))
    return 0 if (write or ok) else 1


if __name__ == "__main__":
    sys.exit(main())
