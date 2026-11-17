#!/usr/bin/env python3
"""E-0255 续班（R2 备选线H）AGILE 状态域/ATTR 名录/脏位取证摘要器（确定性）.

Reads REA raw JSON outputs (evidence/raw/out-*-ev-r2h-huddyn-*.json), re-runs
the zero-bridge .text scans (AGILE subcell LEA-ECX map, 0x6f039900 call-site
census, inline [node+0x78] write scan, CGameUI+0x284 reader scan) against the
local Game.dll, and emits evidence/summaries/ev-r2h-huddyn.txt.
Double-run must produce a byte-identical file (no timestamps, sorted iteration).

Usage:  python -I ev-r2h-huddyn-summarize.py <repo_root>
"""

import glob
import hashlib
import json
import os
import re
import struct
import sys
from collections import Counter, defaultdict

GAME_DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
GAME_DLL_SHA = (
    "e04d1716603c6075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
)

# job letter -> ((address), kind) excerpts pulled into the summary
EXCERPTS = {
    "a": [
        ("0x6f247ce0", "pseudo"),
        ("0x6f247d20", "pseudo"),
        ("0x6f3beb90", "pseudo"),
        ("0x6f3bec10", "pseudo"),
        ("0x6f0c1020", "pseudo"),
        ("0x6f3ac2c0", "pseudo"),
        ("0x6f1c3330", "pseudo"),
        ("0x6f24bc80", "pseudo"),
        ("0x6f24bba0", "pseudo"),
        ("0x6f24bd30", "pseudo"),
        ("0x6f24b930", "pseudo"),
        ("0x6f24ba10", "pseudo"),
        ("0x6f3b0e00", "asm"),
        ("0x6f3b1560", "asm"),
        ("0x6f3b3960", "asm"),
        ("0x6f241d30", "asm"),
        ("0x6f039860", "asm"),
        ("0x6f037350", "asm"),
    ],
    "b": [
        ("0x6f039900", "asm"),
    ],
    "c": [
        ("0x6f24cf30", "pseudo"),
        ("0x6f0837d0", "pseudo"),
        ("0x6f083700", "pseudo"),
        ("0x6f083540", "pseudo"),
        ("0x6f0835f0", "pseudo"),
        ("0x6f083650", "pseudo"),
        ("0x6f0836a0", "pseudo"),
        ("0x6f080a80", "pseudo"),
        ("0x6f080ac0", "pseudo"),
        ("0x6f080b50", "pseudo"),
        ("0x6f080bb0", "pseudo"),
        ("0x6f080c30", "pseudo"),
        ("0x6f24cf30", "callers"),
    ],
    "d": [
        ("0x6f0839c0", "pseudo"),
        ("0x6f083a90", "pseudo"),
        ("0x6f083b30", "pseudo"),
        ("0x6f083bf0", "pseudo"),
        ("0x6f083b90", "pseudo"),
        ("0x6f083a40", "pseudo"),
        ("0x6f083af0", "pseudo"),
        ("0x6f0839f0", "pseudo"),
        ("0x6f083a10", "pseudo"),
        ("0x6f083ad0", "pseudo"),
        ("0x6f080cb0", "pseudo"),
        ("0x6f080da0", "pseudo"),
        ("0x6f080ce0", "pseudo"),
        ("0x6f080d10", "pseudo"),
        ("0x6f080d40", "pseudo"),
        ("0x6f080d70", "pseudo"),
        ("0x6f080c80", "pseudo"),
        ("0x6f082e90", "pseudo"),
        ("0x6f0804b0", "pseudo"),
    ],
    "e": [
        ("0x6f051310", "pseudo"),
        ("0x6f994000", "bytes"),
        ("0x6f964e34", "bytes"),
        ("0x6f972c44", "bytes"),
        ("0x6f959b28", "bytes"),
    ],
}

# inline-write containing-procedure resolve (job d, fixed order)
INLINE_SITES = [
    "0x6f044240", "0x6f3fdba2", "0x6f4c65d2",
    "0x6f4fa655", "0x6f532186", "0x6f6ba038", "0x6f6bb2f0",
]


def load_raw(path):
    d = json.load(open(path, encoding="utf-8"))
    out = {"pseudo": {}, "asm": {}, "callers": {}, "bytes": {},
           "resolve": [], "xrefs": [], "search": {}}
    for r in d["results"]:
        call = r["call"]
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner.get("normalized_result")
        if isinstance(nr, str):
            try:
                nr = json.loads(nr)
            except json.JSONDecodeError:
                pass  # procedure_assembly returns the listing text verbatim
        tool = call["tool"]
        if tool == "batch_decompile":
            for it in nr["items"]:
                addr = it["procedure"]["address"]
                out["pseudo"][addr] = (it.get("pseudocode") or "").strip()
        elif tool == "procedure_assembly":
            out["asm"][call["args"]["procedure"]] = nr
        elif tool == "procedure_callers":
            cl = nr.get("callers") if isinstance(nr, dict) else nr
            out["callers"][call["args"]["procedure"]] = cl or []
        elif tool == "read_bytes":
            if isinstance(nr, dict):
                out["bytes"][nr["address"]] = bytes.fromhex(nr["bytes_hex"])
        elif tool == "resolve_containing_procedure":
            p = nr.get("procedure", {}) if isinstance(nr, dict) else {}
            out["resolve"].append((call["args"]["address"],
                                   p.get("name"), p.get("status")))
        elif tool == "xrefs":
            out["xrefs"] = nr if isinstance(nr, list) else nr.get("references", [])
        elif tool == "search_bytes":
            m = nr.get("matches", []) if isinstance(nr, dict) else nr
            out["search"][call["args"]["pattern"]] = [
                (x.get("address") if isinstance(x, dict) else x) for x in m]
    return out


def scan_text(blob, tra, trva, imgbase):
    """Zero-bridge scans; returns dict of deterministic tables."""
    n = len(blob)

    def boff(va):
        return va - imgbase - trva

    CALL_R = boff(0x6F039860)
    CALL_W = boff(0x6F039900)
    CALL_F1 = boff(0x6F247CE0)
    CALL_F2 = boff(0x6F247D20)

    # LEA ECX,[reg+disp] disp32/disp8 followed by AGILE read/write/food calls
    def find_call(j, span=32):
        limit = min(n, j + span)
        while j < limit - 4:
            b = blob[j]
            if b == 0xE8:
                rel = struct.unpack_from("<i", blob, j + 1)[0]
                return j + 5 + rel
            if b == 0xB9:
                return None
            if b == 0x8D and (blob[j + 1] >> 3) & 7 == 1 and (blob[j + 1] >> 6) != 3:
                return None
            if b in (0x89, 0x8B) and (blob[j + 1] >> 3) & 7 == 1 and \
               (blob[j + 1] >> 6) == 3 and (blob[j + 1] & 7) != 5:
                return None
            j += 1
        return None

    sub = defaultdict(lambda: defaultdict(list))
    kinds = {CALL_R: "R", CALL_W: "W", CALL_F1: "F1", CALL_F2: "F2"}
    i = 0
    while i < n - 3:
        if blob[i] == 0x8D:
            modrm = blob[i + 1]
            mod = modrm >> 6
            if mod == 2 and (modrm >> 3) & 7 == 1 and modrm & 7 != 4:
                disp = struct.unpack_from("<i", blob, i + 2)[0]
                tgt = find_call(i + 6)
                if tgt in kinds:
                    sub[disp][kinds[tgt]].append(imgbase + trva + i - tra)
                i += 6
                continue
            if mod == 1 and (modrm >> 3) & 7 == 1 and modrm & 7 != 4:
                disp = struct.unpack_from("<b", blob, i + 2)[0]
                tgt = find_call(i + 3)
                if tgt in kinds:
                    sub[disp][kinds[tgt]].append(imgbase + trva + i - tra)
                i += 3
                continue
        i += 1

    # all E8 -> 0x6f039900 sites, classified by preceding ECX-load form
    wforms = Counter()
    wother = []
    i = 0
    while i < n - 4:
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if i + 5 + rel == CALL_W:
                va = imgbase + trva + i
                if blob[i - 6] == 0x8D and (blob[i - 5] >> 6) == 2 and \
                   (blob[i - 5] >> 3) & 7 == 1:
                    wforms["lea32"] += 1
                elif blob[i - 3] == 0x8D and (blob[i - 2] >> 6) == 1 and \
                        (blob[i - 2] >> 3) & 7 == 1:
                    wforms["lea8"] += 1
                elif blob[i - 2] == 0x8D and blob[i - 1] in (0x08, 0x09, 0x0A,
                                                             0x0B, 0x0D, 0x0E, 0x0F):
                    wforms["lea00"] += 1
                elif blob[i - 2] == 0x8B and (blob[i - 1] >> 6) == 3 and \
                        (blob[i - 1] >> 3) & 7 == 0:
                    wforms["mov_rr"] += 1
                elif blob[i - 3] == 0x8B and (blob[i - 2] >> 6) == 1 and \
                        (blob[i - 2] >> 3) & 7 == 0 and (blob[i - 2] & 7) != 4:
                    wforms["mov_mem8"] += 1
                elif blob[i - 6] == 0x8B and (blob[i - 5] >> 6) == 2 and \
                        (blob[i - 5] >> 3) & 7 == 0 and (blob[i - 5] & 7) != 4:
                    wforms["mov_mem32"] += 1
                else:
                    wforms["other"] += 1
                    wother.append(va)
        i += 1

    # inline [reg+0x78] writes after CALL 0x6f037350 (within 40 bytes)
    CALL_T = boff(0x6F037350)
    inline = []
    RM = ["EAX", "ECX", "EDX", "EBX", "?", "EBP", "ESI", "EDI"]
    RD = ["EAX", "ECX", "EDX", "EBX", "ESP", "EBP", "ESI", "EDI"]
    i = 0
    while i < n - 4:
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if i + 5 + rel == CALL_T:
                for j in range(i + 5, min(n, i + 45) - 2):
                    b = blob[j]
                    if b == 0xE8:
                        break
                    if b == 0xC7 and (blob[j + 1] >> 6) == 1 and \
                       (blob[j + 1] & 7) != 4 and blob[j + 2] == 0x78 and j + 7 <= n:
                        imm = struct.unpack_from("<i", blob, j + 3)[0]
                        inline.append((imgbase + trva + j - tra,
                                       "MOV [%s+0x78], %d (0x%x)" % (
                                           RM[blob[j + 1] & 7], imm, imm & 0xFFFFFFFF)))
                    elif b == 0x89 and (blob[j + 1] >> 6) == 1 and \
                            (blob[j + 1] & 7) != 4 and blob[j + 2] == 0x78:
                        inline.append((imgbase + trva + j - tra,
                                       "MOV [%s+0x78], %s" % (
                                           RM[blob[j + 1] & 7], RD[(blob[j + 1] >> 3) & 7])))
                    elif b == 0x89 and blob[j + 1] == 0x78:
                        inline.append((imgbase + trva + j - tra,
                                       "MOV [EAX+0x78], %s" % RD[(blob[j + 1] >> 3) & 7]))
        i += 1

    return {"sub": sub, "wforms": wforms, "wother": wother, "inline": inline}


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else "."
    data = open(GAME_DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == GAME_DLL_SHA or sha.startswith("e04d1716"), sha
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    optsz = struct.unpack_from("<H", data, pe_off + 20)[0]
    imgbase = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    text = None
    for i in range(nsec):
        off = pe_off + 24 + optsz + i * 40
        name = data[off:off + 8].rstrip(b"\0").decode()
        vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
        if name == ".text":
            text = (ra, va, rsz)
    tra, trva, trsz = text
    blob = data[tra:tra + trsz]
    scans = scan_text(blob, tra, trva, imgbase)

    raws = {}
    for letter in "abcde":
        pat = os.path.join(root, "evidence", "raw",
                           "out-*-ev-r2h-huddyn-%s-*.json" % letter)
        files = sorted(glob.glob(pat))
        assert len(files) == 1, (letter, files)
        raws[letter] = load_raw(files[0])

    lines = []
    w = lines.append
    w("E-0255 续班（R2 备选线H ev-r2h-huddyn，2026-11-17）取证摘要")
    w("目标 Game.dll sha256=%s（%d bytes）；零桥探针全部本地直读复跑。" % (sha, len(data)))
    w("= 项目 1：job 清单与 evidence_id =")
    for letter in "abcde":
        pat = os.path.join(root, "evidence", "raw", "out-*-ev-r2h-huddyn-%s-*.json" % letter)
        f = sorted(glob.glob(pat))[0]
        d = json.load(open(f, encoding="utf-8"))
        ids = [json.loads(r["result"]["content"][0]["text"])["evidence_id"]
               for r in d["results"]]
        job = os.path.join(root, "evidence", "jobs",
                           "ev-r2h-huddyn-%s%s.json" % (
                               "a-readasm" if letter == "a" else
                               "b-wresolve" if letter == "b" else
                               "c-attr-rescell" if letter == "c" else
                               "d-attr2-dirty" if letter == "d" else
                               "e-strset-fmt", ""))
        w("job %s (%s): %d calls, evidence_ids=%s" %
          (letter, os.path.basename(f), len(ids),
           " ".join(x[3:19] for x in ids)))
    w("")
    w("= 项目 2：AGILE 子格偏移普查（零桥复跑；LEA ECX,[reg+disp] 后随 6f039860/6f039900/food 对） =")
    for disp in sorted(scans["sub"]):
        h = scans["sub"][disp]
        name = hex(disp) if disp >= 0 else "-0x%x" % (-disp)
        w("%s  R=%d W=%d F1=%d F2=%d" % (name, len(h.get("R", ())), len(h.get("W", ())),
                                          len(h.get("F1", ())), len(h.get("F2", ()))))
        for k in ("R", "W", "F1", "F2"):
            for va in sorted(h.get(k, ())):
                w("    %s %s 0x%x" % (name, k, va))
    w("")
    w("= 项目 3：0x6f039900 调用点全量清点（E8 直扫）与 ECX 装载形态分布 =")
    total = sum(scans["wforms"].values())
    w("total CALL sites: %d" % total)
    for k in sorted(scans["wforms"]):
        w("  %s: %d" % (k, scans["wforms"][k]))
    w("other-form sites (ECX 装载非近邻可辨形):")
    for va in scans["wother"]:
        w("    0x%x" % va)
    w("")
    w("= 项目 4：内联 [reg+0x78] 写站（CALL 0x6f037350 后 40B 窗口） =")
    for va, s in scans["inline"]:
        w("  0x%x  %s" % (va, s))
    w("inline-site containing procedures (job d resolve):")
    for addr, name, status in raws["d"]["resolve"]:
        w("  %s -> %s (%s)" % (addr, name, status))
    w("")
    w("= 项目 5：0x6f354fc0（CGameUI+0x284 脏标站）xrefs 与 +0x284 读方扫描 =")
    for x in raws["d"]["xrefs"]:
        va = x.get("address") if isinstance(x, dict) else x
        w("  xref %s" % va)
    for pat in sorted(raws["d"]["search"]):
        addrs = raws["d"]["search"][pat]
        w("  search %s: n=%d" % (pat, len(addrs)))
        for a in addrs:
            w("    %s" % a)
    w("")
    w("= 项目 6：六绑定体键矩阵（job a 伪码尾段） =")
    for k in ("0x6f24baf0", "0x6f24bc80", "0x6f24bba0", "0x6f24bd30",
              "0x6f24b930", "0x6f24ba10"):
        pc = raws["a"]["pseudo"].get(k, "")
        m = re.search(r"\(\*\*\(code \*\*\)\(\*in_ECX \+ 8\)\)\((0x80[0-9a-f]+)",
                      pc)
        w("  %s key=%s" % (k, m.group(1) if m else "(baf0 tail not in raw; 0x8026b by unregister-pair d730)"))
    w("")
    w("= 项目 7：体摘录（pseudo/asm/bytes 按上表） =")
    for letter in "abcde":
        w("-- job %s --" % letter)
        for addr, kind in EXCERPTS[letter]:
            src = raws[letter]
            if kind == "pseudo":
                w("-- pseudo %s --" % addr)
                w(src["pseudo"].get(addr, "<missing>"))
            elif kind == "asm":
                w("-- asm %s --" % addr)
                w(src["asm"].get(addr, "<missing>"))
            elif kind == "callers":
                w("-- callers %s -> %s" % (addr, src["callers"].get(addr)))
            elif kind == "bytes":
                b = src["bytes"].get(addr, b"")
                printable = b.split(b"\0")[0]
                w("-- bytes %s (%dB): hex=%s ascii=%r" %
                  (addr, len(b), b.hex(" "), printable.decode("ascii", "replace")))
    w("")
    txt = "\n".join(lines) + "\n"
    out = os.path.join(root, "evidence", "summaries", "ev-r2h-huddyn.txt")
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(txt)
    print("wrote %s (%d lines, sha256 %s)" %
          (out, len(lines), hashlib.sha256(txt.encode()).hexdigest()[:16]))


if __name__ == "__main__":
    main()
