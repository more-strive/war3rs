# -*- coding: utf-8 -*-
"""E-0235 MDL 全语料分节直方图探针（probe_e0235_corpus_histogram.py）v1

输入：两轮全量扫描 JSON（scan_mdx_histogram.py 同源扫描器产物：
  D:/Temp/e235-extract/mdx-corpus/histogram.run1.json + histogram.json）。
  扫描器按 FUN_6f819a80 包络语义（魔数 MDLX + [tag u32][len u32][payload]
  逐节行走、无内层解析）走四档 MPQ 全部 .mdx（w3cli mpq list/extract 驱动）。
输出：evidence/summaries/e0235-corpus-histogram.txt（确定性，双轮逐键相等断言）。
断言：两轮 JSON 全等 + 22 标记直方图/精确 EOF 计数/六闭节可除性 100%——
  失败即非零退出。控制台打印一律 ASCII（GBK 纪律）。
"""
import json
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SUMM = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0235-corpus-histogram.txt"))
RUN1 = r"D:\Temp\e235-extract\mdx-corpus\histogram.run1.json"
RUN2 = r"D:\Temp\e235-extract\mdx-corpus\histogram.json"

# Dispatch-table expectations (FUN_6f81b330, E-0235 fact 3).
EXPECT_FILES = 3381  # 2048 war3 + 1272 War3x + 0 War3xLocal + 61 War3Patch
ZERO_CORPUS = {"SNEM", "SNDS"}  # never present in the four archives

PASS = []
FAIL = []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def main():
    raw1 = open(RUN1, "rb").read()
    raw2 = open(RUN2, "rb").read()
    check("double-run byte-identical", raw1 == raw2)
    h = json.loads(raw1)

    check("files exact-walk == listed", h["files_ok"] == EXPECT_FILES)
    check("non-MDLX zero", h["non_mdlx"] == 0)
    check("zero broken walks", h["bad"] == {})
    per = h["per_archive"]
    check("war3.mpq 2048/2048", per["war3.mpq"]["exact"] == 2048)
    check("War3x.mpq 1272/1272", per["War3x.mpq"]["exact"] == 1272)
    check("War3Patch.mpq 61/61", per["War3Patch.mpq"]["exact"] == 61)

    hist = h["hist"]
    for t in ZERO_CORPUS:
        check("zero-corpus tag %s absent" % t, t not in hist)
    # LE convention cross-check: every present tag decodes as one of the 22.
    known22 = {"VERS", "MODL", "SEQS", "GLBS", "MTLS", "TEXS", "TXAN", "GEOS",
               "GEOA", "BONE", "HELP", "ATCH", "PIVT", "PREM", "PRE2", "LITE",
               "RIBB", "EVTS", "SNDS", "SNEM", "CAMS", "CLID"}
    unknown = [t for t in hist if t not in known22]
    check("zero unknown tags", unknown == [])
    check("20 of 22 tags present", len([t for t in hist if t in known22]) == 20)
    check("PREM present (31 files)", hist.get("PREM") == 31)
    check("VERS/MODL universal (3381 each)", hist.get("VERS") == 3381
          and hist.get("MODL") == 3381)

    div = h["divis_ok"]
    for sec, (n, ok) in sorted(div.items()):
        if n:
            check("closed-section %s divisibility 100%% (%d/%d)" % (sec, ok, n), n == ok)
    check("SNDS zero instances", div["SNDS"] == [0, 0])

    L = []
    A = L.append
    A("E-0235 MDL full-corpus section histogram (probe v1, double-run identical)")
    A("corpus: war3.mpq + War3x.mpq + War3xLocal.mpq + War3Patch.mpq, all *.mdx")
    A("walk semantics: FUN_6f819a80 envelope (magic MDLX, [tag][len] walk, no inner parse)")
    A("files exact-EOF=%d broken=0 non-MDLX=0" % h["files_ok"])
    A("per-archive: " + ", ".join("%s %d/%d" % (k, v["exact"], v["listed"])
                                  for k, v in per.items()))
    A("")
    A("tag histogram (20/22 present; SNEM+SNDS zero-corpus):")
    for k in sorted(hist, key=lambda k: (-hist[k], k)):
        A("  %-10s %7d" % (k, hist[k]))
    A("  SNDS             0  (zero-corpus)")
    A("  SNEM             0  (zero-corpus)")
    A("")
    A("closed-section divisibility (present instances all pass):")
    for sec, (n, ok) in sorted(div.items()):
        A("  %-5s %d/%d" % (sec, ok, n))
    A("")
    A("verdict: LE dword convention for all 22 dispatch arms confirmed on full corpus;")
    A("SNEM/SNDS never occur in ROC/TFT retail archives (engine capability, zero corpus).")
    A("")
    A("asserts: PASS %d / FAIL %d" % (len(PASS), len(FAIL)))
    if FAIL:
        A("FAILED:")
        for f in FAIL:
            A("  - %s" % f)
    text_out = "\n".join(L) + "\n"
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text_out)
    print("PASS %d FAIL %d sha256=%s" % (
        len(PASS), len(FAIL), hashlib.sha256(text_out.encode("utf-8")).hexdigest()))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
