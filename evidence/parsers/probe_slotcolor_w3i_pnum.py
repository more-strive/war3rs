# probe_slotcolor_w3i_pnum.py v1 — R401 槽色域候选裁定·语料侧探针（menu 台账 R401·零桥零 REA job 零 War3.exe 零视觉判读）
# 消费：evidence/parsers/e0212d15-parse-w3e-w3i.py 的引擎转录 parse_w3i（FUN_6f708620 全文转录域序）
#       ＋probe_e0130_mpq_effective.Arch（MPQ 按名提取·资产不落盘纯内存）。
# 任务面：menu 台账 R392 沿留②「槽色域 pnum vs pnum−1 候选（DotA 近卫首槽蓝 vs 原版红）」语料侧裁定——
#       dump DotA v6.83d 与原版 melee 双样本 w3i 玩家段原始字段（fields_a[0]=pnum 候选域/type/race）
#       与势力段（flags/mask），判定 fields_a[0] 的 0/1 基性。
# 输出确定性：固定样本集/固定算法/固定格式；双跑同 sha256。
# 用法: python -I probe_slotcolor_w3i_pnum.py [--write|--check]
import hashlib
import importlib.util
import os
import sys
import tempfile

sys.stdout.reconfigure(encoding="utf-8")

_SPEC = importlib.util.spec_from_file_location(
    "e0212d15", os.path.join(os.path.dirname(os.path.abspath(__file__)), "e0212d15-parse-w3e-w3i.py")
)
_MOD = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_MOD)

SUMMARY = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "slotcolor-w3i-pnum.txt"
)

SAMPLES = [
    ("custom-DotA683d", None, None),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
]


def collect():
    out = []
    tmp = tempfile.mkdtemp(prefix="slotcolor_ev_")
    for disp, mpq, inner in SAMPLES:
        arc = _MOD.open_map(disp, mpq, inner, tmp)
        w3i = arc.read_file(b"war3map.w3i")[0]
        d = _MOD.parse_w3i(w3i, 3)
        out.append("== %s version=%d flags=0x%x" % (disp, d["version"], d["flags"]))
        out.append("player_count=%d" % d["player_count"])
        for i, p in enumerate(d["players"]):
            out.append(
                "player[%d] a=%d b=%d c=%d d=%d e=%d f=%d g=%d h=%d name=%s"
                % (i, p["a"], p["b"], p["c"], p["d"], p["e"], p["f"], p["g"], p["h"], p["name"])
            )
        out.append("force_count=%d" % d["force_count"])
        for i, f in enumerate(d["forces"]):
            out.append("force[%d] a=%d b=0x%x name=%s" % (i, f["a"], f["b"], f["name"]))
    return "\n".join(out) + "\n"


def main():
    text = collect()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write("sha256 " + digest + "\n" + text)
        print("WROTE", SUMMARY)
        print("sha256", digest)
    elif "--check" in sys.argv:
        with open(SUMMARY, "rb") as f:
            old = f.read().decode("utf-8")
        want = "sha256 " + digest
        ok = old.split("\n")[0] == want
        print("CHECK", "PASS" if ok else "FAIL", want)
        sys.exit(0 if ok else 1)
    else:
        print(text)
        print("sha256", digest)


if __name__ == "__main__":
    main()
