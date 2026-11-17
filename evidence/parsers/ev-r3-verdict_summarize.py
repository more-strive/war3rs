# -*- coding: utf-8 -*-
# ev-r3-verdict_summarize.py — R3 线C 对局胜负判定链取证（E-0266）主摘要组装探针
# 输入：本刀 8 份 REA raw（evidence/raw/out-*-ev-r3-verdict-*.json）
# 输出：evidence/summaries/ev-r3-verdict_master.txt（自足：§0 产物清单+哈希；§1 新体伪码；
#       §2 callers/xref 表；§3 归属体解析表）
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.join(os.path.dirname(HERE), "raw")
OUT = os.path.join(os.path.dirname(HERE), "summaries", "ev-r3-verdict_master.txt")

RAWS = [
    "out-20261117114200-ev-r3-verdict-a-evaluator-ho3i.json",
    "out-20261117115001-ev-r3-verdict-b-conditions-oc49.json",
    "out-20261117115114-ev-r3-verdict-c-drivers-2i5k.json",
    "out-20261117115223-ev-r3-verdict-d-quitcb-7vzq.json",
    "out-20261117115458-ev-r3-verdict-e-gamestate-upstream-0jvn.json",
    "out-20261117115518-ev-r3-verdict-f-cellsel-33xj.json",
    "out-20261117115604-ev-r3-verdict-g-discwriter-1bmg.json",
    "out-20261117115622-ev-r3-verdict-h-discwriter-body-afkm.json",
]

# 大体截断阈值（6f2735e0 23KB 全录会稀释摘要；头 4000 字符+CALLEE 行兜底）
BODY_CAP = 9000


def iter_results(path):
    d = json.load(open(path, encoding="utf-8", errors="replace"))
    for r in d.get("results", []):
        yield r.get("call", {}), r.get("result", {})


def norm(res):
    sc = res.get("structuredContent", {})
    return sc.get("normalized_result") if isinstance(sc, dict) else None


def main():
    lines = []
    lines.append("E-0266 对局胜负判定链（R3 线C）主摘要——8 job 自足汇编")
    lines.append("目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    lines.append("桥：共享 driver 18324（rea 6.8.0 + Ghidra 12.1.4 + game127.snapshot 热探针，零冷启动零 --stop）")
    lines.append("语料副摘要：ev-r3-verdict_blizzardj.txt（Blizzard.j/common.j 胜负段，探针双跑同哈希 060f3e33…）")
    lines.append("")

    lines.append("== §0 job/raw 清单 ==")
    for rn in RAWS:
        p = os.path.join(RAW, rn)
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        n_ok = n_err = 0
        for call, res in iter_results(p):
            if res.get("isError"):
                n_err += 1
            else:
                n_ok += 1
        lines.append("%s  sha256[:16]=%s  calls ok=%d err=%d" % (rn, h[:16], n_ok, n_err))
    lines.append("")

    lines.append("== §1 新体伪码（本刀首录；>9000B 者截断+CALL 尾清单） ==")
    for rn in RAWS:
        p = os.path.join(RAW, rn)
        for call, res in iter_results(p):
            if call.get("tool") != "procedure_pseudo_code":
                continue
            if res.get("isError"):
                lines.append("-- %s isError --" % call["args"]["procedure"])
                continue
            sc = norm(res)
            pc = sc if isinstance(sc, str) else json.dumps(sc)
            a = call["args"]["procedure"]
            lines.append("")
            lines.append("-- pseudo %s (%d B, raw %s) --" % (a, len(pc), rn.split("-", 4)[3]))
            if len(pc) <= BODY_CAP:
                lines.append(pc.strip())
            else:
                lines.append(pc[:BODY_CAP])
                lines.append("...[截断，全长 %d B；CALL 行清单如下]..." % len(pc))
                for ln in pc.splitlines():
                    if "FUN_6f" in ln and "(" in ln and (ln.strip().startswith("FUN_") or "  FUN_" in ln):
                        lines.append("  CALL> " + ln.strip())
    lines.append("")

    lines.append("== §2 callers / xrefs（本刀全量） ==")
    for rn in RAWS:
        p = os.path.join(RAW, rn)
        for call, res in iter_results(p):
            if call.get("tool") != "xrefs" or res.get("isError"):
                continue
            sc = norm(res)
            lines.append("XREFS %s <- %s" % (call["args"]["address"], json.dumps(sc)))
    lines.append("")

    lines.append("== §3 归属体解析（call-site → containing） ==")
    for rn in RAWS:
        p = os.path.join(RAW, rn)
        for call, res in iter_results(p):
            if call.get("tool") != "resolve_containing_procedure" or res.get("isError"):
                continue
            sc = norm(res)
            if isinstance(sc, dict) and sc.get("found"):
                lines.append("CONTAIN %s -> %s %s" % (
                    sc.get("query_address"), sc.get("procedure", {}).get("address"),
                    sc.get("procedure", {}).get("name")))
            else:
                lines.append("CONTAIN %s -> NOT FOUND" % call["args"]["address"])

    blob = "\n".join(lines) + "\n"
    open(OUT, "w", encoding="utf-8", newline="\n").write(blob)
    print("wrote %s bytes=%d sha256=%s" % (
        OUT, len(blob.encode("utf-8")), hashlib.sha256(blob.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
