#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211i_bridge.py v1 -- E-0211 blade-J1 bridge raw parser (a/b/c jobs).

Parses the three REA job outputs (out-20261113140329-e0211i-a-inner-06cy /
out-20261113140448-e0211i-b-kwhosts-hqpw / out-20261113140505-e0211i-c-
triggervts-1sao) into a self-sufficient summary:

  R1  per-job call ledger (tool/target/isError/normalized_result size);
  R2  compiler inner-loop bodies (job a/b): signature line, body size,
      called FUN_* set, s_* string-constant refs per body;
  R3  trigger-family batch (job c): 73 addresses -> status/name/size,
      split by address family (vtable slot bands from discovery summary);
  R4  assertion ledger (counts pinned; any drift fails the run).

Usage: python -I probe_e0211i_bridge.py <repo_root> <out_summary.txt>
Stdout: assertion ledger only (double-run same-hash contract).
"""

import hashlib
import json
import re
import sys
from pathlib import Path

TARGET_NAME = "Game.dll"
TARGET_SHA256 = ("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396"
                 "bfa08d7b09d0c3a")
PROVIDER = "ghidra"
PROVIDER_VERSION = "12.1.4"
EXPECT_CALLS = {"a": 17, "b": 15, "c": 17}
EXPECT_BATCH = {"total": 73, "succeeded": 73, "failed": 0}

JOB_FILES = {
    "a": "evidence/raw/out-20261113140329-e0211i-a-inner-06cy.json",
    "b": "evidence/raw/out-20261113140448-e0211i-b-kwhosts-hqpw.json",
    "c": "evidence/raw/out-20261113140505-e0211i-c-triggervts-1sao.json",
}

FUN_RE = re.compile(r"FUN_([0-9a-f]{8})")
STR_RE = re.compile(r"\bs_([A-Za-z0-9_]+_[0-9a-f]+)\b")


def load(path: Path):
    d = json.loads(path.read_text(encoding="utf-8"))
    return d


def result_text(res):
    """Decode call result -> inner evidence dict (content[0].text JSON)."""
    content = res["result"]["content"]
    assert content and content[0]["type"] == "text", "content[0] not text"
    return json.loads(content[0]["text"])


def main(repo: Path, out: Path) -> int:
    asserts = []

    def ok(name, cond, detail=""):
        asserts.append(f"{'PASS' if cond else 'FAIL'} {name} {detail}")
        assert cond, name

    lines = []
    w = lines.append
    w("E-0211 blade-J1 bridge parse (probe_e0211i_bridge.py v1)")
    w("target: Game.dll (subject.name gate per call)")
    w("")

    bodies = {}  # (job, addr) -> (signature, size, funs, strs)
    batch_items = []
    for job, rel in JOB_FILES.items():
        p = repo / rel
        d = load(p)
        rs = d["results"]
        ok(f"job{job}_calls", len(rs) == EXPECT_CALLS[job], f"={len(rs)}")
        errs = 0
        w(f"== job {job}: {len(rs)} calls, raw sha256 "
          f"{hashlib.sha256(p.read_bytes()).hexdigest()}")
        for i, r in enumerate(rs):
            call = r["call"]
            if r.get("isError"):
                errs += 1
                continue
            ev = result_text(r)
            ok(f"job{job}[{i}]_subject", ev["subject"]["name"] == TARGET_NAME)
            ok(f"job{job}[{i}]_digest",
               ev["subject"]["digest"]["sha256"] == TARGET_SHA256)
            ok(f"job{job}[{i}]_provider",
               (ev["provider"]["id"] == PROVIDER
                and ev["provider"]["version"] == PROVIDER_VERSION)
               or ev["provider"]["id"] == "rea-workflow",
               ev["provider"]["id"])
            tool = ev["operation"]
            nr = ev["normalized_result"]
            if tool == "procedure_pseudo_code":
                addr = ev["parameters"]["procedure"]
                text = nr if isinstance(nr, str) else json.dumps(nr)
                sig = text.strip().splitlines()[0].strip()
                funs = sorted({f.lower() for f in FUN_RE.findall(text)})
                strs = sorted(set(STR_RE.findall(text)))
                bodies[(job, addr)] = (sig, len(text), funs, strs)
                w(f"  pc {addr} {len(text)}B sig={sig}")
                w(f"     calls({len(funs)}): {' '.join(funs[:14])}"
                  + (" ..." if len(funs) > 14 else ""))
                if strs:
                    w(f"     strs: {' '.join(strs[:10])}"
                      + (" ..." if len(strs) > 10 else ""))
            elif tool == "procedure_info":
                addr = ev["parameters"]["procedure"]
                text = nr if isinstance(nr, str) else json.dumps(nr)
                w(f"  info {addr} {len(text)}B")
            elif tool == "resolve_containing_procedure":
                text = nr if isinstance(nr, str) else json.dumps(nr)
                w(f"  resolve {json.dumps(ev['parameters'])} -> "
                  f"{text.strip()[:60]}")
            elif tool == "batch_decompile":
                items = nr["items"] if isinstance(nr, dict) else json.loads(nr)["items"]
                total, succ, fail = nr["total"], nr["succeeded"], nr["failed"]
                ok("batch_counts", (total, succ, fail)
                   == (EXPECT_BATCH["total"], EXPECT_BATCH["succeeded"],
                       EXPECT_BATCH["failed"]), f"={total}/{succ}/{fail}")
                batch_items = items
                w(f"  batch total={total} ok={succ} fail={fail}")
            else:
                ok(f"job{job}[{i}]_tool_known", False, tool)
        ok(f"job{job}_isError0", errs == 0, f"={errs}")
        w("")

    # R3: trigger-family band split (address bands per discovery summary S1).
    w("== trigger-family batch split (73 addresses)")
    bands = {
        "vt_core_0x021xxx (CAgent/shared base)": lambda a: a.startswith("0x6f021"),
        "vt_0x038xxx (shared housekeeping)": lambda a: a.startswith("0x6f038"),
        "vt_0x056xxx (shared)": lambda a: a.startswith("0x6f056"),
        "exec_0x1d9-0x1e7 (exec/eval band)": lambda a: (
            a in ("0x6f1d9ab0",) or a.startswith("0x6f1e3") or a.startswith("0x6f1e7")),
        "loop_0x278-0x27b (action/eval ring)": lambda a: a.startswith("0x6f278")
        or a.startswith("0x6f279") or a.startswith("0x6f27a")
        or a.startswith("0x6f27b"),
    }
    for it in batch_items:
        addr = it["address"]
        name = it["procedure"]["name"]
        pc = it.get("pseudocode") or ""
        band = next((b for b, f in bands.items() if f(addr)), "other")
        w(f"  {addr} {name} {len(pc)}B [{band}] status={it['status']}")
    ok("batch_all_ok", all(i["status"] == "ok" for i in batch_items))
    w("")

    ok("bodies_present",
       all((job, addr) in bodies for job, addr in [
           ("a", "0x6f7f9070"), ("a", "0x6f7db4b0"), ("a", "0x6f7ec540"),
           ("a", "0x6f7deaf0"), ("b", "0x6f7fc040"), ("b", "0x6f7fbc00"),
           ("b", "0x6f7fbd60"), ("b", "0x6f7faff0")]),
       f"got {len(bodies)} bodies")
    ok("key_body_min_size",
       all(bodies[k][1] > 100 for k in bodies),
       "(最小体=薄 thunk >100B)")

    out.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    for a in asserts:
        print(a)
    print(f"asserts {sum(1 for a in asserts if a.startswith('PASS'))}/"
          f"{len(asserts)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), Path(sys.argv[2])))
