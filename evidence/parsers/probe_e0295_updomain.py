#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""probe_e0295_updomain.py — E-0295 增补注记六（w41 菜单像素面取证窗）raw 读取 / 定点提取 / 双跑比对工具。

版本: v1 2026-11-24（E-0295 r 系列 job：e0295r/s/t/u…）
读取纪律: 解析 results[].result.content[].text 内 JSON；兼容两种载荷形——
  旧形 {evidence 对象…, "normalized_result": X} 与新形 {"result": X}；
  isError / 空载荷 / status!=ok 条目一律记「未取得」，不构成语义证据。

用法:
  python -I probe_e0295_updomain.py dump <raw> [--tool T ...] [--has S ...] [--max N]
      定点打印：按工具名（可重复给多个）/ args 子串过滤；--max 限每个 call 的输出字符数。
  python -I probe_e0295_updomain.py digest <raw> [<raw> ...]
      逐 call 规范化 sha256（只哈希 normalized_result，不哈希 evidence_id 等每次运行都变的
      信封字段）；给两个及以上 raw 时逐 call 比对 SAME / DIFF（双跑比对口径）。
"""
import hashlib
import io
import json
import sys
from pathlib import Path

BASELINE_GAME_DLL = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def _payload(res):
    """取 content[0].text 的 JSON 载荷（dict）；失败回落 structuredContent。"""
    for c in (res or {}).get("content", []) or []:
        t = c.get("text", "")
        try:
            p = json.loads(t)
        except Exception:
            continue
        if isinstance(p, dict):
            return p
    sc = (res or {}).get("structuredContent")
    return sc if isinstance(sc, dict) else None


def normalized(res):
    """规范化结果：旧形取 normalized_result，新形取 result，否则取整个载荷。"""
    p = _payload(res)
    if p is None:
        return None, "no-payload"
    if "normalized_result" in p:
        return p["normalized_result"], "ok"
    if "result" in p:
        return p["result"], "ok"
    return p, "ok"


def calls(raw):
    """yield (idx, tool, args_json, normalized, status)；isError 条目 status='isError'。"""
    d = json.loads(Path(raw).read_text(encoding="utf-8"))
    for i, r in enumerate(d.get("results", []) or []):
        call = r.get("call") or {}
        tool = call.get("tool") or "?"
        args = json.dumps(call.get("args") or {}, sort_keys=True, ensure_ascii=False)
        if r.get("isError"):
            yield i, tool, args, None, "isError"
            continue
        norm, st = normalized(r.get("result"))
        if norm is None or norm == "" or norm == [] or norm == {}:
            st = "empty"
        yield i, tool, args, norm, st


def subject(raw):
    """open_binary 的 sha256（raw 内钉目标身份）；无 open_binary call 时返回 None。"""
    for _, tool, _, norm, st in calls(raw):
        if tool == "open_binary" and isinstance(norm, dict):
            return norm.get("sha256")
    return None


def canon(norm):
    return json.dumps(norm, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def digest(raw):
    out = []
    for i, tool, args, norm, st in calls(raw):
        h = hashlib.sha256(canon(norm).encode("utf-8")).hexdigest() if st == "ok" else "-"
        out.append((i, tool, args, st, h, len(canon(norm)) if st == "ok" else 0))
    return out


def cmd_digest(paths):
    digs = [digest(p) for p in paths]
    subj = [subject(p) for p in paths]
    for p, s in zip(paths, subj):
        flag = "OK" if s == BASELINE_GAME_DLL else "MISMATCH"
        print(f"raw: {Path(p).name}  file_sha256={hashlib.sha256(Path(p).read_bytes()).hexdigest()}")
        print(f"  subject sha256: {s} [{flag}]" if s else "  subject sha256: (no open_binary)")
    base = digs[0]
    for i, tool, args, st, h, n in base:
        line = f"  [{i:2d}] {tool:20s} {st:8s} {h[:16]} {n:7d}B  {args[:90]}"
        if len(digs) > 1:
            others = [d[i][4] if i < len(d) else "missing" for d in digs[1:]]
            same = all(o == h for o in others)
            line += "  SAME" if same else "  DIFF " + " ".join(o[:16] for o in others)
        print(line)
    for d in digs[1:]:
        if len(d) != len(base):
            print(f"  !! call 数不等: {len(d)} vs {len(base)}")
    ok = sum(1 for *_, st, h, _ in base if st == "ok")
    print(f"  calls={len(base)} ok={ok} not-ok={len(base) - ok}")


def render(norm, mx):
    """人读渲染：asm 串原样；xrefs 串表压行；search_bytes 逐命中带容器；batch_decompile 逐项伪码。"""
    if isinstance(norm, str):
        return norm
    if isinstance(norm, list):
        if all(isinstance(x, str) for x in norm):
            return f"n={len(norm)}  " + " ".join(norm)
        return json.dumps(norm, ensure_ascii=False)
    if isinstance(norm, dict):
        m = norm.get("matches")
        if isinstance(m, list):
            lines = [f"matches n={len(m)}"]
            for e in m:
                if isinstance(e, dict):
                    proc = e.get("procedure") or {}
                    lines.append(f"  {e.get('address')}  {proc.get('name') if isinstance(proc, dict) else proc}")
                else:
                    lines.append(f"  {e}")
            return "\n".join(lines)
        items = norm.get("items")
        if isinstance(items, list):
            out = []
            for b in items:
                if not isinstance(b, dict):
                    out.append(str(b))
                    continue
                proc = b.get("procedure") or {}
                head = f"=== {b.get('address')} -> {proc.get('address') if isinstance(proc, dict) else ''} {proc.get('name') if isinstance(proc, dict) else ''} status={b.get('status')}"
                out.append(head)
                pc = b.get("pseudocode")
                if isinstance(pc, str) and pc:
                    out.append(pc.replace("\r\n", "\n").strip("\n"))
                else:
                    out.append(json.dumps(b, ensure_ascii=False)[:400])
            return "\n".join(out)
        if "query_address" in norm:
            proc = norm.get("procedure") or {}
            body = proc.get("body") or {} if isinstance(proc, dict) else {}
            return (f"query={norm.get('query_address')} found={norm.get('found')} entry={proc.get('address') if isinstance(proc, dict) else ''} "
                    f"{proc.get('name') if isinstance(proc, dict) else ''} ranges={body.get('ranges') if isinstance(body, dict) else ''}")
        return json.dumps(norm, ensure_ascii=False)
    return str(norm)


def cmd_dump(raw, tools, has, mx):
    s = subject(raw)
    if s:
        print(f"# subject sha256 {s} [{'OK' if s == BASELINE_GAME_DLL else 'MISMATCH'}]")
    for i, t, args, norm, st in calls(raw):
        if tools and t not in tools:
            continue
        if has and not any(h in args for h in has):
            continue
        print(f"##### [{i}] {t} {args} status={st}")
        if st != "ok":
            continue
        text = render(norm, mx)
        print(text[:mx] if mx else text)


def main():
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
    argv = sys.argv[1:]
    if not argv:
        print(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == "digest":
        cmd_digest(rest)
        return 0
    if cmd == "dump":
        raw = rest[0]
        tools = set()
        has = []
        mx = 0
        it = iter(rest[1:])
        for a in it:
            if a == "--tool":
                tools.add(next(it))
            elif a == "--has":
                has.append(next(it))
            elif a == "--max":
                mx = int(next(it))
        cmd_dump(raw, tools, has, mx)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
