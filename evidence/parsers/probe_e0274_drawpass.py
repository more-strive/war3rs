# -*- coding: utf-8 -*-
"""E-0274 draw-pass chain summary probe (v1).

Extracts and asserts the decisive facts from this window's six REA raws
(e0274 a/b/c/d/e/f/g/h), emitting a self-sufficient summary so the
consuming window never re-runs REA. Assertions:

  S1  every raw result subject digest == Game.dll e04d1716...;
  S2  all decompiled items status ok and non-empty pseudocode;
  S3  segment-loop asm bytes present (mode=[ESI]/count=[ESI+4]/idx+=cnt*2);
  S4  color-modulate formula lines present in FUN_6f137bd0;
  S5  q1/q2 comparator ordering lines present;
  S6  state relay chain wrappers present (36c0->6250 etc.);
  S7  menu entry chain bodies present;
  S8  corpus-side PTYP domain is asserted by the sibling probe (not here).

Output: evidence/summaries/e0274-drawpass.txt (deterministic; double run
must print identical sha256).
"""
import glob
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0274-drawpass.txt"))

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

FILES = [
    "out-20261118102726-e0274a-drawpass-hu4u.json",
    "out-20261118102727-e0274b-branches-wrappers-v7ad.json",
    "out-20261118102728-e0274c-menu-entry-r885.json",
    "out-20261118102644-e0274d-submit-sort-zb0y.json",
    "out-20261118102953-e0274e-statehop-8x3e.json",
    "out-20261118103645-e0274f-materialstate-vk8n.json",
    "out-20261118104056-e0274g-segwriters-n4pw.json",
    "out-20261118104146-e0274h-texobj-state-596y.json",
]

PASS, FAIL = [], []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def bodies():
    """addr -> pseudocode; asm -> per-procedure text."""
    out = {}
    asm = {}
    subjects = set()
    for fn in FILES:
        path = os.path.join(RAW, fn)
        if not os.path.exists(path):
            check("raw present %s" % fn, False)
            continue
        check("raw present %s" % fn, True)
        d = json.load(open(path, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result", {})
            if not isinstance(res, dict):
                continue
            blob = json.dumps(res)
            if "sha256" in blob:
                subjects.add(DIGEST in blob)
            for t in res.get("content", []):
                txt = t.get("text", "")
                try:
                    j = json.loads(txt)
                except Exception:
                    continue
                nr = j.get("normalized_result") or j
                if isinstance(nr, dict) and "items" in nr:
                    for it in nr["items"]:
                        pc = it.get("pseudocode") or ""
                        if pc:
                            out[it["address"]] = pc
                if isinstance(nr, str) and ": PUSH" in nr:
                    asm[r["call"].get("args", {}).get("procedure")] = nr
    return out, asm, subjects


def main():
    pcs, asm, subjects = bodies()
    check("all raw subjects == Game.dll digest", all(subjects) and subjects)

    # S2: key bodies present and non-empty.
    for a in ("0x6f138f70", "0x6f13ac00", "0x6f137bd0", "0x6f13a140",
              "0x6f13a180", "0x6f13a390", "0x6f13a4a0", "0x6f13a830",
              "0x6f13ac70", "0x6f13a9b0", "0x6f137af0", "0x6f1375c0",
              "0x6f139800", "0x6f1378b0", "0x6f1378d0", "0x6f138ee0",
              "0x6f0e6250", "0x6f0e63d0", "0x6f0e64a0", "0x6f0e6530",
              "0x6f0e53e0", "0x6f13aba0", "0x6f139060", "0x6f12f0a0",
              "0x6f76f960", "0x6f76f9b0", "0x6f18ec20", "0x6f33d280",
              "0x6f0a3300", "0x6f185810", "0x6f7637e0", "0x6f766840",
              "0x6f0f1370", "0x6f137c80", "0x6f137cc0", "0x6f0e3950"):
        check("body %s" % a, len(pcs.get(a, "")) > 40)

    # S3: segment loop asm pinned (FUN_6f13a180 0x6f13a31a..0x6f13a345).
    a180 = asm.get("0x6f13a180", "")
    for frag in (
        "0x6f13a31a: MOV EDI, dword ptr [EAX + 0xc8]",      # seg count
        "0x6f13a320: MOV ESI, dword ptr [EAX + 0xcc]",      # seg array
        "0x6f13a326: MOV EBX, dword ptr [EAX + 0xe0]",      # index base
        "MOV ECX, dword ptr [ESI]",                          # mode = [seg+0]
        "MOV EDX, dword ptr [ESI + 0x4]",                    # count = [seg+4]
        "PUSH EBX",                                           # idx cursor
        "CALL 0x6f0e3520",                                    # elements+draw
        "LEA EBX, [EBX + EAX*0x2]",                           # idx += count*2
    ):
        check("asm seg-loop '%s'" % frag, frag in a180)
    # frame-alpha combine asm (0x6f13a268..0x6f13a285): AL*base/255.
    for frag in ("IMUL ECX, EAX", "MOV EAX, 0x80808081", "SAR EDX, 0x7"):
        check("asm alpha-combine '%s'" % frag, frag in a180)
    # two-channel color submit (3710 with ECX=1/2).
    check("asm two-channel color ECX=1/2",
          "MOV ECX, 0x1" in a180 and "MOV ECX, 0x2" in a180)

    # S4: color modulate formula in FUN_6f137bd0.
    bd = pcs.get("0x6f137bd0", "")
    check("137bd0 per-pass tier color entry (obj+0x11c)*0x10+ctx+0x20",
          "0x11c" in bd and "0x20" in bd)
    check("137bd0 alpha = frameByte*baseAlpha/255",
          "0xff" in bd and "/ 0xff" in bd)

    # S5: comparators.
    check("q2 comparator key-then-distance",
          "*param_2 + 4" in pcs.get("0x6f1378d0", ""))
    check("q1 comparator core present (5-dword/0x14 record memcmp loop)",
          "0x14" in pcs.get("0x6f137d50", "") and "& 3" in pcs.get("0x6f137d50", ""))

    # S6: state relay chain.
    check("36c0 -> 6f0e6250 (render-state ring writer)",
          "FUN_6f0e6250" in pcs.get("0x6f0e36c0", ""))
    check("3710 -> 6f0e6530(chan,color)",
          "FUN_6f0e6530" in pcs.get("0x6f0e3710", ""))
    check("53e0 = 0x52c+idx*0x14 row writer", "0x52c" in pcs.get("0x6f0e53e0", ""))
    check("139060 = TXAN matrix table 0x30 stride",
          "0x30" in pcs.get("0x6f139060", ""))

    # S7: menu chain bodies.
    m = pcs.get("0x6f76f960", "") + pcs.get("0x6f7637e0", "") + pcs.get("0x6f12f0a0", "")
    for frag in ("FUN_6f766840", "FUN_6f7637e0", "FUN_6f199dd0", "FUN_6f19a2f0"):
        check("menu chain '%s'" % frag, frag in m)
    check("menu 0x3c-stride entry scale 1.0/1.5 (0x3fc00000)",
          "0x3fc00000" in pcs.get("0x6f7637e0", ""))
    check("12f0a0 fragment matrix stack DAT_6fbee648",
          "DAT_6fbee648" in pcs.get("0x6f12f0a0", ""))

    npass = len(PASS)
    lines = ["# E-0274 menu model draw-pass chain summary (raw-derived)",
             "# probe v1; subjects: Game.dll %s" % DIGEST, ""]
    lines.append("## asserted bodies")
    for a in sorted(pcs):
        lines.append("- %s pseudocode_len=%d" % (a, len(pcs[a])))
    lines.append("")
    lines.append("## asm pins (FUN_6f13a180)")
    lines.append("```")
    lines.append("\n".join(l for l in a180.splitlines()
                            if l.startswith("0x6f13a31") or l.startswith("0x6f13a32")
                            or l.startswith("0x6f13a33") or l.startswith("0x6f13a34")))
    lines.append("```")
    lines.append("")
    for name, ok in [(n, True) for n in PASS] + [(n, False) for n in FAIL]:
        lines.append("%s %s" % ("PASS" if ok else "FAIL", name))
    text = "\n".join(lines) + "\n"
    with open(OUT, "wb") as f:
        f.write(text.encode("utf-8"))
    print(text)
    print("assertions %d/%d PASS" % (npass, len(PASS) + len(FAIL)))
    print("summary sha256 %s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0 if not FAIL else 1


if __name__ == "__main__":
    sys.exit(main())
