#!/usr/bin/env python3
"""E-0252 HUD dynamic-face unlock evidence summarizer (deterministic).

Reads REA raw JSON outputs (evidence/raw/out-*-ev-p2-huddyn-*.json), re-runs the
zero-bridge .text disp32=0x278 write-station scan against the local Game.dll,
and emits evidence/summaries/ev-p2-huddyn.txt.  Double-run must produce a
byte-identical file (no timestamps, sorted iteration everywhere).

Usage:  python -I ev-p2-huddyn-summarize.py <repo_root>
"""

import glob
import hashlib
import json
import os
import re
import struct
import sys

GAME_DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
GAME_DLL_SHA = (
    "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
)

# (job_letter, address) -> excerpt pulled into the summary
EXCERPTS = {
    "a": [
        ("0x6f080680", "pseudo"),
        ("0x6f0932b0", "pseudo"),
        ("0x6f0a6490", "pseudo"),
        ("0x6f0be5a0", "pseudo"),
        ("0x6f0be2d0", "pseudo"),
        ("0x6f0bf2f0", "pseudo"),
        ("0x6f0be360", "pseudo"),
        ("0x6f0be5a0", "callers"),
        ("0x6f080680", "callers"),
        ("0x6f0a6490", "callers"),
    ],
    "b": [
        ("0x6f1c3360", "pseudo"),
        ("0x6f037350", "pseudo"),
        ("0x6f039860", "pseudo"),
        ("0x6f039900", "pseudo"),
        ("0x6f1e4080", "pseudo"),
        ("0x6f30e8e0", "pseudo"),
        ("0x6f30e950", "pseudo"),
        ("0x6f3520f0", "pseudo"),
        ("0x6f2856d0", "pseudo"),
        ("0x6f283400", "pseudo"),
        ("0x6f1c3360", "info"),
        ("0x6f039900", "callers"),
        ("0x6f30e8e0", "callers"),
        ("0x6f30e950", "callers"),
        ("0x6f037350", "callers"),
    ],
    "c": [
        ("0x6f354fc0", "pseudo"),
        ("0x6f3618f0", "pseudo"),
        ("0x6f3599f0", "pseudo"),
        ("0x6f383c30", "pseudo"),
        ("0x6f348db0", "pseudo"),
        ("0x6f383c30", "info"),
        ("0x6f354fc0", "callers"),
        ("0x6f3618f0", "callers"),
        ("0x6f3599f0", "callers"),
    ],
    "d": [
        ("0x6f383d10", "pseudo"),
        ("0x6f280690", "pseudo"),
        ("0x6f241d30", "pseudo"),
        ("0x6f249140", "pseudo"),
        ("0x6f2491a0", "pseudo"),
        ("0x6f356f30", "pseudo"),
        ("0x6f3a7300", "pseudo"),
        ("0x6f1cd100", "pseudo"),
        ("0x6f2c79d0", "pseudo"),
        ("0x6f1c2a90", "asm"),
        ("0x6f080680", "asm"),
        ("0x6f0932b0", "asm"),
        ("0x6f95b400", "bytes"),
    ],
    "e": [
        ("0x6f3021c8", "resolve"),
        ("0x6f28f8aa", "resolve"),
        ("0x6f290931", "resolve"),
        ("0x6f2ba67f", "resolve"),
        ("0x6f2bb0f2", "resolve"),
        ("0x6f65c370", "resolve"),
        ("0x6f67f0b5", "resolve"),
        ("0x6f2bef20", "resolve"),
        ("0x6f355050", "asm"),
        ("0x6f383d10", "asm"),
        ("0x6f0befd0", "pseudo"),
        ("0x6f993e54", "bytes"),
    ],
    "f": [
        ("0x6f38b160", "pseudo"),
        ("0x6f302160", "pseudo"),
        ("0x6f28f6b0", "pseudo"),
        ("0x6f2902c0", "pseudo"),
        ("0x6f2b9d60", "pseudo"),
        ("0x6f2baa70", "pseudo"),
        ("0x6f65c350", "pseudo"),
        ("0x6f67f060", "pseudo"),
        ("0x6f0be4f0", "pseudo"),
        ("0x6f09cca0", "pseudo"),
        ("0x6f397b60", "pseudo"),
        ("0x6f3a4980", "pseudo"),
        ("0x6f355050", "callers"),
        ("0x6f38b160", "callers"),
    ],
    "g": [
        ("0x6f383d30", "pseudo"),
        ("0x6f3b2860", "pseudo"),
        ("0x6f3b0bc0", "pseudo"),
        ("0x6f3b18e0", "pseudo"),
        ("0x6f3b4720", "pseudo"),
        ("0x6f355060", "pseudo"),
        ("0x6f359900", "pseudo"),
    ],
    "h": [
        ("0x6f24d6f0", "pseudo"),
        ("0x6f24d730", "pseudo"),
        ("0x6f24d770", "pseudo"),
        ("0x6f24baf0", "pseudo"),
        ("0x6f3b9220", "pseudo"),
        ("0x6f397b60", "asm"),
    ],
    "i": [
        ("0x6f3b0e00", "pseudo"),
        ("0x6f3b1560", "pseudo"),
        ("0x6f3b4960", "pseudo"),
        ("0x6f3b3960", "pseudo"),
        ("0x6f24d6f0", "pseudo"),
        ("0x6f24d770", "pseudo"),
        ("0x6f24baf0", "pseudo"),
    ],
}

PSEUDO_EXCERPT = 2600
ASM_EXCERPT = 1800


def iter_content_texts(obj):
    if isinstance(obj, dict):
        c = obj.get("content")
        if isinstance(c, list):
            for item in c:
                if isinstance(item, dict) and isinstance(item.get("text"), str):
                    yield item["text"]
        for v in obj.values():
            yield from iter_content_texts(v)
    elif isinstance(obj, list):
        for v in obj:
            yield from iter_content_texts(v)


def collect_raw(path):
    """Return {address: {pseudo/asm/callers/bytes/resolve/info}}."""
    out = {}
    d = json.load(open(path, encoding="utf-8"))
    for txt in iter_content_texts(d):
        try:
            j = json.loads(txt)
        except Exception:
            continue
        nr = j.get("normalized_result")
        if isinstance(nr, str):
            out.setdefault("_plain", []).append(nr)
            continue
        if not isinstance(nr, dict):
            continue
        for e in nr.get("items") or []:
            if not isinstance(e, dict):
                continue
            addr = e.get("address")
            if not addr:
                continue
            slot = out.setdefault(addr, {})
            if e.get("pseudocode"):
                slot["pseudo"] = e["pseudocode"].replace("\r\n", "\n")
        if "callers" in nr:
            lst = nr["callers"]
            hosts = nr.get("query") or nr.get("procedures") or []
            key = None
            for q in hosts if isinstance(hosts, list) else []:
                key = q.get("address") or q.get("name")
        sc = j.get("structuredContent") if isinstance(j, dict) else None
    return out


def collect_callers(path):
    """procedure_callers results keyed by queried address."""
    res = {}
    d = json.load(open(path, encoding="utf-8"))
    for r in d.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != "procedure_callers":
            continue
        proc = (call.get("args") or {}).get("procedure")
        sc = (r.get("result") or {}).get("structuredContent") or {}
        nr = sc.get("normalized_result")
        if isinstance(nr, list):
            vals = [e.get("address") if isinstance(e, dict) else e for e in nr]
            res[proc] = [v for v in vals if v]
        elif isinstance(nr, dict):
            for k, v in nr.items():
                if isinstance(v, list) and v and isinstance(v[0], str):
                    res[proc] = v
    return res


def collect_resolves(path):
    res = {}
    d = json.load(open(path, encoding="utf-8"))
    for r in d.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != "resolve_containing_procedure":
            continue
        addr = (call.get("args") or {}).get("address")
        sc = (r.get("result") or {}).get("structuredContent") or {}
        nr = sc.get("normalized_result") or {}
        proc = (nr.get("procedure") or {})
        res[addr] = proc.get("address") or nr.get("found")
    return res


def collect_asm(path):
    res = {}
    d = json.load(open(path, encoding="utf-8"))
    for r in d.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != "procedure_assembly":
            continue
        proc = (call.get("args") or {}).get("procedure")
        sc = (r.get("result") or {}).get("structuredContent") or {}
        nr = sc.get("normalized_result")
        if isinstance(nr, str):
            res[proc] = nr.replace("\r\n", "\n")
        elif isinstance(nr, list) and nr and isinstance(nr[0], str):
            res[proc] = nr[0].replace("\r\n", "\n")
    return res


def collect_info(path):
    res = {}
    d = json.load(open(path, encoding="utf-8"))
    for r in d.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != "procedure_info":
            continue
        proc = (call.get("args") or {}).get("procedure")
        sc = (r.get("result") or {}).get("structuredContent") or {}
        nr = sc.get("normalized_result") or {}
        body = nr.get("body") or {}
        ranges = body.get("ranges") or []
        res[proc] = {
            "entrypoint": nr.get("entrypoint"),
            "length": body.get("total_bytes"),
            "ranges": [
                (x.get("start"), x.get("end")) for x in ranges if isinstance(x, dict)
            ],
        }
    return res


def collect_bytes(path):
    res = {}
    d = json.load(open(path, encoding="utf-8"))
    for r in d.get("results", []):
        call = r.get("call") or {}
        if call.get("tool") != "read_bytes":
            continue
        addr = (call.get("args") or {}).get("address")
        sc = (r.get("result") or {}).get("structuredContent") or {}
        nr = sc.get("normalized_result") or {}
        res[addr] = nr.get("bytes_hex")
    return res


def scan_text_278():
    """Zero-bridge scan: mov [reg+0x278], ... stations in .text."""
    data = open(GAME_DLL, "rb").read()
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    image_base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    sec_off = e_lfanew + 24 + opt_size
    text = None
    for i in range(nsec):
        so = sec_off + i * 40
        name = data[so : so + 8].rstrip(b"\0").decode()
        vsz, va, rsz, roff = struct.unpack_from("<IIII", data, so + 8)
        if name == ".text":
            text = (va, roff, rsz)
    va, roff, rsz = text
    blob = data[roff : roff + rsz]
    disp = struct.pack("<I", 0x278)
    hits = []
    for i in range(len(blob) - 7):
        if blob[i : i + 4] == disp:
            op1, op2 = blob[i - 2], blob[i - 1]
            kind = None
            if op1 == 0xC7 and 0x80 <= op2 <= 0x8F:
                kind = "mov [r32+disp32], imm32"
            elif op1 == 0x89 and 0x80 <= op2 <= 0xBF:
                kind = "mov [r32+disp32], r32"
            if kind:
                hits.append((image_base + va + (i - 2), kind, op2))
    return sorted(hits), image_base


def fmt_excerpt(text, limit):
    if text is None:
        return "    (missing)"
    lines = text.split("\n")
    out = []
    total = 0
    for ln in lines:
        total += len(ln) + 1
        out.append("    " + ln)
        if total >= limit:
            out.append("    ...[truncated]")
            break
    return "\n".join(out)


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else "."
    raw_dir = os.path.join(root, "evidence", "raw")
    out_lines = []
    w = out_lines.append

    dll_sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    w("E-0252 HUD dynamic-face unlock evidence summary (deterministic)")
    w("Game.dll sha256 = %s (probe recompute %s)" % (GAME_DLL_SHA, dll_sha))
    assert dll_sha == GAME_DLL_SHA, "target digest mismatch"
    w("")

    raws = sorted(glob.glob(os.path.join(raw_dir, "out-*-ev-p2-huddyn-*.json")))
    w("== raw inputs (sorted, sha256) ==")
    raw_sha = {}
    raw_letter = {}
    for p in raws:
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        raw_sha[os.path.basename(p)] = h
        m = re.search(r"ev-p2-huddyn-([a-i])-", os.path.basename(p))
        if m:
            raw_letter[m.group(1)] = p
        w("%s  %s" % (os.path.basename(p), h))
    w("")

    for letter in sorted(EXCERPTS):
        path = raw_letter.get(letter)
        w("== job %s ==" % letter)
        if not path:
            w("  (raw missing)")
            continue
        bodies = collect_raw(path)
        callers = collect_callers(path)
        resolves = collect_resolves(path)
        asms = collect_asm(path)
        infos = collect_info(path)
        bytes_ = collect_bytes(path)
        for addr, kind in EXCERPTS[letter]:
            if kind == "pseudo":
                w("  -- pseudo %s --" % addr)
                w(fmt_excerpt(bodies.get(addr, {}).get("pseudo"), PSEUDO_EXCERPT))
            elif kind == "asm":
                w("  -- asm %s --" % addr)
                w(fmt_excerpt(asms.get(addr), ASM_EXCERPT))
            elif kind == "callers":
                w("  -- callers %s -> %s" % (addr, callers.get(addr)))
            elif kind == "resolve":
                w("  -- resolve %s -> %s" % (addr, resolves.get(addr)))
            elif kind == "bytes":
                w("  -- bytes %s -> %s" % (addr, bytes_.get(addr)))
            elif kind == "info":
                w("  -- info %s -> %s" % (addr, infos.get(addr)))
        w("")

    w("== zero-bridge scan: .text mov [reg+0x278] stations ==")
    hits, image_base = scan_text_278()
    w("image_base 0x%08x  hits %d" % (image_base, len(hits)))
    for va, kind, op2 in hits:
        w("  0x%08x  %-24s modrm=0x%02x" % (va, kind, op2))
    w("")

    data = "\n".join(out_lines) + "\n"
    out_path = os.path.join(root, "evidence", "summaries", "ev-p2-huddyn.txt")
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(data)
    h = hashlib.sha256(data.encode("utf-8")).hexdigest()
    print("summary written", out_path)
    print("sha256", h)


main()
