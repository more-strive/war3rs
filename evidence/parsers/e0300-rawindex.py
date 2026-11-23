#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-rawindex.py — 查库工具（零桥只读）：扫描 evidence/raw/*.json，按地址列出
「已有反编译体 / 汇编 / xrefs / callers」的在档情况，避免重投。

版本: v1 2026-11-23（E-0300 增补三取证窗）
读取纪律: 解析 results[].result.content[].text 内 JSON 的 normalized_result；
isError / 空 normalized_result / failed 条目一律记为「未取得」。

用法:
  python -I e0300-rawindex.py 0x6f737860 [0x... ...]      # 按地址查在档情况
  python -I e0300-rawindex.py --body 0x6f737860 [...]      # 追加打印首个在档伪码体
  python -I e0300-rawindex.py --callee 0x6f737860          # 列出某在档体内出现的 FUN_ 目标
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"

# address(lower) -> list of dict(kind, file, tool, size, status)
INDEX = {}


def _add(addr, kind, fname, tool, size, status):
    if not addr:
        return
    INDEX.setdefault(addr.lower(), []).append(
        {"kind": kind, "file": fname, "tool": tool, "size": size, "status": status}
    )


def _walk_bodies(o, fname, tool):
    """递归找 {address, pseudocode} / {address, assembly} 条目（batch_decompile 形）。"""
    if isinstance(o, dict):
        if "address" in o and isinstance(o.get("address"), str):
            pc = o.get("pseudocode")
            asm = o.get("assembly")
            if isinstance(pc, str) and pc:
                _add(o["address"], "pseudo", fname, tool, len(pc), o.get("status"))
            elif isinstance(asm, str) and asm:
                _add(o["address"], "asm", fname, tool, len(asm), o.get("status"))
        for v in o.values():
            _walk_bodies(v, fname, tool)
    elif isinstance(o, list):
        for v in o:
            _walk_bodies(v, fname, tool)


def _walk_xrefs(o, fname, tool, target):
    """xrefs / callers / callees 形：normalized_result 里带 references 列表。"""
    if not isinstance(o, dict):
        return
    for key in ("references", "callers", "callees", "nodes", "matches", "items"):
        v = o.get(key)
        if isinstance(v, list) and v:
            _add(target, key, fname, tool, len(v), None)
            return


def scan():
    n = 0
    for fp in sorted(RAW.glob("*.json")):
        try:
            d = json.loads(fp.read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []) if isinstance(d.get("results"), list) else []:
            call = r.get("call") or {}
            tool = call.get("tool") or "?"
            if r.get("isError"):
                continue
            res = r.get("result") or {}
            payload = None
            for c in res.get("content", []) or []:
                t = c.get("text", "")
                try:
                    p = json.loads(t)
                except Exception:
                    continue
                if isinstance(p, dict):
                    payload = p
                    break
            if payload is None:
                sc = res.get("structuredContent")
                if isinstance(sc, dict):
                    payload = sc
            if not isinstance(payload, dict):
                continue
            norm = payload.get("normalized_result")
            if norm is None and ("pseudocode" in payload or "references" in payload):
                norm = payload
            n += 1
            args = call.get("args") or {}
            params = payload.get("parameters") or {}
            target = args.get("address") or args.get("procedure") or params.get("address") or params.get("procedure")
            # 单体伪码/汇编（procedure_pseudo_code / procedure_assembly）
            if isinstance(norm, dict):
                for k in ("pseudocode", "assembly", "text"):
                    v = norm.get(k)
                    if isinstance(v, str) and v and target:
                        kind = "pseudo" if k == "pseudocode" else "asm"
                        _add(target, kind, fp.name, tool, len(v), "ok")
                if target:
                    _walk_xrefs(norm, fp.name, tool, target)
                _walk_bodies(norm, fp.name, tool)
    return n


def bodies(addr):
    return [e for e in INDEX.get(addr.lower(), []) if e["kind"] in ("pseudo", "asm")]


def load_body(addr, entry):
    d = json.loads((RAW / entry["file"]).read_text(encoding="utf-8"))
    found = []

    def walk(o):
        if isinstance(o, dict):
            if isinstance(o.get("address"), str) and o["address"].lower() == addr.lower():
                pc = o.get("pseudocode") or o.get("assembly")
                if isinstance(pc, str) and pc:
                    found.append(pc)
                    return
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)

    for r in d.get("results", []):
        if found:
            break
        if r.get("isError"):
            continue
        for c in (r.get("result") or {}).get("content", []) or []:
            try:
                p = json.loads(c.get("text", ""))
            except Exception:
                continue
            if isinstance(p, dict):
                walk(p.get("normalized_result") or p)
                if found:
                    break
    return found[0] if found else None


def main():
    argv = sys.argv[1:]
    show_body = "--body" in argv
    callee_mode = "--callee" in argv
    addrs = [a for a in argv if a.startswith("0x")]
    total = scan()
    if callee_mode:
        for a in addrs:
            bs = bodies(a)
            if not bs:
                print(f"### {a}: 在档无伪码体")
                continue
            body = load_body(a, bs[0])
            tg = sorted(set(re.findall(r"FUN_[0-9a-f]+", body)))
            print(f"### {a} ({bs[0]['file']}) {len(body)}B callees={len(tg)}")
            for t in tg:
                tag = "pseudo" if any(e["kind"] == "pseudo" for e in bodies(t.replace("FUN_", "0x"))) else "-"
                print(f"  {t}  [{tag}]")
        return
    print(f"# scanned results: {total}; indexed addresses: {len(INDEX)}")
    for a in addrs:
        es = INDEX.get(a.lower(), [])
        if not es:
            print(f"{a}: NOT IN LIBRARY")
            continue
        ps = [e for e in es if e["kind"] == "pseudo"]
        line = f"{a}: "
        if ps:
            best = max(ps, key=lambda e: e["size"])
            line += f"PSEUDO x{len(ps)} max={best['size']}B ({best['file']}, {best['tool']}, {best['status']})"
        else:
            line += "no-pseudo"
        others = [e for e in es if e["kind"] != "pseudo"]
        if others:
            line += " | " + ", ".join(f"{e['kind']}:{e['tool']}:{e['size']}:{e['file'][4:18]}" for e in others[:6])
        print(line)
        if show_body and ps:
            body = load_body(a, max(ps, key=lambda e: e["size"]))
            print(body)
            print()


if __name__ == "__main__":
    main()
