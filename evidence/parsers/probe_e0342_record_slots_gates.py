# probe_e0342_record_slots_gates.py
# E-0342 取证解析（v1，2026-12-24）：记录流入队/分发、本地时钟与定时器门、玩家槽 0x270 写方
# 输入全部来自 evidence/raw/out-*.json（本地已入库，sha256 逐件钉定）；不读 .local、不访问网络。
# 产物 evidence/summaries/e0342-record-slots-gates.txt 自足可复核：raw 清单 sha256 + 关键体伪码摘录
# + 字节钉（谓词命中逐条列出，不以「命中=True」空口）。
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342_record_slots_gates.py [--write|--check]
import hashlib
import json
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342-record-slots-gates.txt")

RAWS = [
    "out-20261224085402-a2-queue-producers-036a.json",
    "out-20261224090956-b-queue-detail-af0p.json",
    "out-20261224093018-c-slots-if1j.json",
    "out-20261224093227-d-stream-fill-iy1i.json",
    "out-20261224093919-e-final-e4j0.json",
    "out-20261224095054-f-gates-22lq.json",
    "out-20261224095320-g-role-9ss9.json",
    "out-20261224100530-h-last-dg98.json",
    "out-20261224101711-i-send1c-mgzd.json",
]

# 在库旧 raw（本批只读复核；sha256 一并列出供追溯）。
LIB_RAWS = [
    "out-20261118181212-e0219g-pump-xi4t.json",       # FUN_6f30bac0/ade0/fbb0 体
    "out-20261210083615-e0338c-7e-senders-g1-registry-0qwr.json",  # FUN_6f30bac0 复本
    "out-20261116084011-e0231n-live-close-oakd.json",  # 6f2f7850 伪码
    "out-20261116084121-e0231n2-live-close-bytes-jfrq.json",  # 6f3098d0/6f2f7850 汇编
    "out-20261116084210-e0231n3-live-close-callsite-m5s5.json",  # 6f3098d0 汇编
]

SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def load_raw(name):
    with open(os.path.join(RAW, name), "rb") as f:
        return json.loads(f.read().decode("utf-8"))


def result_items(raw):
    """yield (tool, args, normalized_result)"""
    for r in raw.get("results", []):
        c = r.get("call", {})
        try:
            j = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        nr = j.get("normalized_result")
        if nr is None:
            continue
        yield c.get("tool"), c.get("args") or {}, nr


def find_item(raw, tool, proc):
    for t, a, nr in result_items(raw):
        if t == tool and str(a.get("procedure", "")).lower() == proc.lower():
            return nr
        # batch_decompile: normalized_result = {"items":[{address, pseudocode,...}]}
        if t == "batch_decompile" and isinstance(nr, dict):
            want = proc.lower()
            for it in nr.get("items", []):
                if str(it.get("address", "")).lower() == want:
                    return it.get("pseudocode") or ""
    return None


def clean(text):
    """确定性清洗：去 CR、去空行、去行首尾空白，保持伪码可读。"""
    lines = []
    for ln in (text or "").replace("\r", "").split("\n"):
        s = ln.strip()
        if s:
            lines.append(s)
    return "\n".join(lines)


def excerpt(nr, max_chars=900):
    if not isinstance(nr, str):
        return ""
    s = clean(nr)
    return s[:max_chars] + ("\n…[截断]" if len(s) > max_chars else "")


def pinned_hits(nr, patterns):
    """逐条列出谓词命中行（小写包含），每条附首个命中行号+行文；未命中记「无」。"""
    if not isinstance(nr, str):
        return ["(体缺席)"]
    lines = clean(nr).split("\n")
    out = []
    for pat in patterns:
        hits = [(i + 1, ln) for i, ln in enumerate(lines) if pat.lower() in ln.lower()]
        if hits:
            for i, ln in hits[:4]:
                out.append("  [%s] L%d: %s" % (pat, i, ln[:200]))
        else:
            out.append("  [%s] 无（负观察限该体）" % pat)
    return out


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    p = []
    p.append("# E-0342 取证摘要（确定性提取；raw 逐件 sha256 钉定）")
    p.append("# 目标 Game.dll sha256 = " + SUBJ)
    p.append("# 生成：python -I evidence/parsers/probe_e0342_record_slots_gates.py")

    p.append("")
    p.append("## §0 raw 清单（本批 9 件；在库复核 5 件）")
    for name in RAWS + LIB_RAWS:
        fp = os.path.join(RAW, name)
        p.append("%s  %s" % (name, sha256_file(fp)))

    by = {}
    for name in RAWS:
        by[name] = load_raw(name)

    # ── §1 记录分发：FUN_6f3098d0 的 0x1c 分派站 → FUN_6f2f7850 CNetEventGameReady 包装 ──
    p.append("")
    p.append("## §1 记录分发 FUN_6f3098d0：0x1c 分派站与 GameReady 包装")
    # 从在库汇编里取 0x6f2f7a40/0x6f2f7850 的调用站上下文（$a2 或旧 raw 均可）
    old = os.path.join(RAW, "out-20261116084210-e0231n3-live-close-callsite-m5s5.json")
    raw_old = json.loads(open(old, "rb").read().decode("utf-8"))
    asm = None
    for t, a, nr in result_items(raw_old):
        if t == "procedure_assembly" and str(a.get("procedure", "")).lower() == "0x6f3098d0":
            asm = nr
            break
    if isinstance(asm, str):
        lines = clean(asm).split("\n")
        for key in ("0x6f2f7a40", "0x6f2f7850"):
            p.append("### FUN_6f3098d0 CALL %s 前 8 条指令上下文" % key)
            for i, ln in enumerate(lines):
                if key in ln and ln.split(":")[0].strip().endswith(tuple("0123456789abcdef")):
                    for j in range(max(0, i - 8), min(len(lines), i + 2)):
                        p.append("  " + lines[j][:180])
                    break
    p.append("### FUN_6f2f7850 伪码（在库 e0231n raw 摘录）")
    raw_n = json.loads(open(os.path.join(RAW, "out-20261116084011-e0231n-live-close-oakd.json"), "rb").read().decode("utf-8"))
    p.append(excerpt(find_item(raw_n, "procedure_pseudo_code", "0x6f2f7850"), 850))

    # ── §2 记录流解析 FUN_6f30bac0：0x1c → FUN_6f2fdc90 → FUN_6f30ba60 → FUN_6f30b940 → 队 ──
    p.append("")
    p.append("## §2 记录流解析 FUN_6f30bac0 与入队链")
    p.append("### FUN_6f2fdc90（0x1c 包装体）伪码")
    p.append(excerpt(find_item(by[RAWS[0]], "procedure_pseudo_code", "0x6f2fdc90"), 700))
    p.append("### FUN_6f30ba60（对象→取 {data,len,alloc}→装链）伪码")
    p.append(excerpt(find_item(by[RAWS[1]], "procedure_pseudo_code", "0x6f30ba60"), 700))
    p.append("### FUN_6f30b940（装链 + 子码 0x1e/0x1f 信用补 [env+0x225c]）伪码节选")
    p.append(excerpt(find_item(by[RAWS[0]], "procedure_pseudo_code", "0x6f30b940"), 1400))
    p.append("### FUN_6f30ce40 / FUN_6f30ceb0（入队：环形链头插/尾插，计数 −1）")
    p.append("#### FUN_6f30ce40 谓词命中:")
    p.extend(pinned_hits(find_item(by[RAWS[1]], "procedure_pseudo_code", "0x6f30ce40"),
                          ["FUN_6f30ceb0", "+ 0x15", "+ 0xc", "+ 1"]))
    p.append(excerpt(find_item(by[RAWS[1]], "procedure_pseudo_code", "0x6f30ceb0"), 1400))

    # ── §3 泵首走查/时钟泵：FUN_6f30ade0(0/1)、FUN_6f310f20、FUN_6f30bac0 的 0x614 门 ──
    p.append("")
    p.append("## §3 FUN_6f30ade0 走查模式与 FUN_6f310f20 补给环")
    p.append("### FUN_6f30ade0 谓词命中（在库 e0219g 与 a2 同源）")
    raw_g = json.loads(open(os.path.join(RAW, "out-20261118181212-e0219g-pump-xi4t.json"), "rb").read().decode("utf-8"))
    p.extend(pinned_hits(find_item(raw_g, "procedure_pseudo_code", "0x6f30ade0"),
                          ["+ 0x610", "+ 0x278", "0x1e", "0x1f", "+ 0x15", "0x40", "FUN_6f3098d0",
                           "FUN_6f307980", "FUN_6f307880", "FUN_6f307b50"]))
    p.append("### FUN_6f30bac0 谓词命中（在库 e0338c 复本）")
    raw_c = json.loads(open(os.path.join(RAW, "out-20261210083615-e0338c-7e-senders-g1-registry-0qwr.json"), "rb").read().decode("utf-8"))
    p.extend(pinned_hits(find_item(raw_c, "procedure_pseudo_code", "0x6f30bac0"),
                          ["+ 0x614", "+ 0x628", "+ 0x62c", "+ 0xac8", "0x1c", "FUN_6f2fdc90",
                           "FUN_6f30ba60", "FUN_6f30e9c0"]))
    p.append("### FUN_6f310f20 伪码（在库 e2219h）")
    raw_h = json.loads(open(os.path.join(RAW, "out-20261112152312-e2219h-fill2-xzwk.json"), "rb").read().decode("utf-8"))
    p.append(excerpt(find_item(raw_h, "procedure_pseudo_code", "0x6f310f20"), 500))

    # ── §4 GameTick 注册/回调/时钟门 ──
    p.append("")
    p.append("## §4 GameTick 注册站、回调站、时钟/定时器门")
    p.append("### FUN_6f3551a0 汇编（注册/注销三键，f-gates raw）")
    raw_f = by[RAWS[5]]
    p.append(excerpt(find_item(raw_f, "procedure_assembly", "0x6f3551a0"), 900))
    p.append("### FUN_6f310900 / FUN_6f310990 回调汇编（g-role raw）")
    raw_g2 = by[RAWS[6]]
    p.append(excerpt(find_item(raw_g2, "procedure_assembly", "0x6f310900"), 450))
    p.append("### FUN_6f312740 SetGameState 伪码（g-role raw，写 [+0x270]）")
    p.append(excerpt(find_item(raw_g2, "procedure_pseudo_code", "0x6f312740"), 1100))
    p.append("### FUN_6f30ff00 时钟泵谓词命中（在库 e2219h）")
    p.extend(pinned_hits(find_item(raw_h, "procedure_pseudo_code", "0x6f30ff00"),
                          ["+ 0x278", "+ 0x614", "+ 0x2250", "+ 0x1c70", "+ 0x22bc",
                           "+ 0x284", "+ 0x22a8", "0x40090092", "0x40090093", "0x40090094",
                           "+ 0x1c6c"]))
    p.append("### FUN_6f02efc0 / FUN_6f02eef0 定时器门（f-gates raw）")
    p.append(excerpt(find_item(raw_f, "procedure_pseudo_code", "0x6f02efc0"), 500))
    p.append(excerpt(find_item(raw_f, "procedure_pseudo_code", "0x6f02eef0"), 900))
    p.append("### FUN_6f036e70 定时器步进体（在库旧 raw 复核，+0x48/+0x40/+0x4c）")
    # 从 e0250-c4 raw 中找到 6f036e70
    old2 = os.path.join(RAW, "out-20261117044022-e0250-c4-observers-queue-pi9h.json")
    raw_o2 = json.loads(open(old2, "rb").read().decode("utf-8"))
    p.extend(pinned_hits(find_item(raw_o2, "procedure_pseudo_code", "0x6f036e70") or find_item(raw_o2, "batch_decompile", "0x6f036e70"),
                          ["+ 0x4c", "+ 0x48", "+ 0x40", "DAT_6fbb81d4", "FUN_6f02c790"]))

    # ── §5 槽位 0x270 写方 ──
    p.append("")
    p.append("## §5 玩家槽位记录与 [+0x270] 写方")
    raw_c2 = by[RAWS[2]]
    p.append("### FUN_6f1c7fe0 谓词命中（装载核入口写 +0x270=2）")
    p.extend(pinned_hits(find_item(raw_c2, "batch_decompile", "0x6f1c7fe0"),
                          ["+ 0x270", "+ 0x268", "+ 0x278", "FUN_6f1c3330", "FUN_6f30e9a0"]))
    p.append("### FUN_6f282510 谓词命中（槽状态装填 +0x270=0/1/2；在库 raw ev-r3-verdict-a）")
    raw_ev = json.loads(open(os.path.join(RAW, "out-20261117114200-ev-r3-verdict-a-evaluator-ho3i.json"), "rb").read().decode("utf-8"))
    p.extend(pinned_hits(find_item(raw_ev, "procedure_pseudo_code", "0x6f282510"),
                          ["+ 0x270) = 0", "+ 0x270) = 1", "+ 0x270) = 2", "+ 0x268)", "+ 0x278",
                           "+ 0x26c", "+ 0x264", "+ 0x25c", "FUN_6f1c3330", "0x9"]))
    p.append("### FUN_6f30de80 与 FUN_6f30c560 读链（job B batch）")
    p.append(excerpt(find_item(by[RAWS[1]], "batch_decompile", "0x6f30de80"), 400))
    p.append("### FUN_6f1bf6b0（写 [+0x278]=param_1，ev-r3-verdict-b 在库 raw）")
    raw_vb = json.loads(open(os.path.join(RAW, "out-20261117115001-ev-r3-verdict-b-conditions-oc49.json"), "rb").read().decode("utf-8"))
    p.append(excerpt(find_item(raw_vb, "procedure_pseudo_code", "0x6f1bf6b0"), 400))
    p.append(excerpt(find_item(by[RAWS[1]], "batch_decompile", "0x6f30c4a0"), 300))
    p.append("### FUN_6f1ca1e0 写 +0x268=4/+0x270=1（在库 ev32b-b raw 复核；callers 4）")
    raw_v = json.loads(open(os.path.join(RAW, "out-20261214010810-ev32b-b-vision-cont1-1plf.json"), "rb").read().decode("utf-8"))
    p.extend(pinned_hits(find_item(raw_v, "procedure_pseudo_code", "FUN_6f1ca1e0") or find_item(raw_v, "procedure_pseudo_code", "0x6f1ca1e0"),
                          ["+ 0x270) = 1", "+ 0x268) = 4", "FUN_6f1bf6b0", "FUN_6f1c3330", "0xc"]))

    # ── §6 0x1c 发送/通知 0x4009007f ──
    p.append("")
    p.append("## §6 0x4009007f 通知与正式记录因果")
    p.append("### FUN_6f2f7850 汇编前 20 行（工场 0x6f987550 = CNetEventGameReady 类键指针）")
    raw_b = json.loads(open(os.path.join(RAW, "out-20261116084121-e0231n2-live-close-bytes-jfrq.json"), "rb").read().decode("utf-8"))
    p.append(excerpt(find_item(raw_b, "procedure_assembly", "0x6f2f7850"), 1000))
    p.append("### FUN_6f284550/FUN_6f285080/FUN_6f284b10 通知臂（e-final raw）")
    raw_e = by[RAWS[4]]
    for proc in ("0x6f284550", "0x6f285080", "0x6f284b10", "0x6f284c60"):
        p.append("#### %s 谓词命中:" % proc)
        p.extend(pinned_hits(find_item(raw_e, "procedure_pseudo_code", proc),
                              ["0x4009007e", "0x4009007f", "6f30eda0", "6f30ed20", "6f30f9a0",
                               "6f30fa20", "+ 0x10"]))

    text = "\n".join(p) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if mode == "--write":
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s sha256=%s bytes=%d" % (os.path.relpath(OUT, ROOT), digest, len(text.encode("utf-8"))))
    elif mode == "--check":
        with open(OUT, "rb") as f:
            got = hashlib.sha256(f.read()).hexdigest()
        print("CHECK %s sha256=%s" % ("OK" if got == digest else "MISMATCH", got))
        if got != digest:
            sys.exit(1)
    else:
        print("sha256=" + digest)
        print(text)


if __name__ == "__main__":
    main()
