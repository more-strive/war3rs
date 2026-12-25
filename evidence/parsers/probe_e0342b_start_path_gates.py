# probe_e0342b_start_path_gates.py
# E-0342 增补 B 取证解析（v1，2026-12-25）：本地两路入口的就绪/启动/定时器门与入队生产者
# 输入全部来自 evidence/raw/out-*.json（本地已入库，sha256 逐件钉定）；不读 .local、不访问网络。
# 产物 evidence/summaries/e0342b-start-path-gates.txt 自足可复核：raw 清单 sha256 + 关键体伪码摘录
# + 字节钉（谓词命中逐条列出，不以「命中=True」空口）。
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0342b_start_path_gates.py [--write|--check]
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0342b-start-path-gates.txt")

RAWS = [
    "out-20261225044840-job_e0342j_localpath-6n5j.json",
    "out-20261225051246-job_e0342k_sched-u45d.json",
    "out-20261225052018-job_e0342l_more-ig3i.json",
    "out-20261225053858-job_e0342m_net-nbnk.json",
]

# 在库旧 raw（本批只读复核；sha256 一并列出供追溯）。
LIB_RAWS = [
    "out-20261224085402-a2-queue-producers-036a.json",
    "out-20261224090956-b-queue-detail-af0p.json",
    "out-20261224093919-e-final-e4j0.json",
    "out-20261224095054-f-gates-22lq.json",
    "out-20261224095320-g-role-9ss9.json",
    "out-20261224101711-i-send1c-mgzd.json",
]

SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 全域索引（含在库旧 raw）：body 按地址从任意 raw 中取首现（用于引在库既有体，不重复取证）。
_ALL_RAW = None
_BODY_CACHE = {}


def _all_raw():
    global _ALL_RAW
    if _ALL_RAW is None:
        _ALL_RAW = {}
        for name in sorted(os.listdir(RAW)):
            if not (name.startswith("out-") and name.endswith(".json")):
                continue
            try:
                _ALL_RAW[name] = json.loads(open(os.path.join(RAW, name), "rb").read().decode("utf-8"))
            except Exception:
                pass
    return _ALL_RAW


def find_any(kind, proc, prefer=()):
    """kind: 'pc'|'asm'|'callers'。prefer: raw 名列表（先试）。返回 (body_or_list, raw_name)。"""
    want = proc.lower()

    def scan(names):
        for name in names:
            raw = _all_raw().get(name)
            if raw is None:
                continue
            for t, a, nr in result_items(raw):
                if kind == "callers":
                    if t == "procedure_callers" and str(a.get("procedure", "")).lower() == want:
                        return nr if isinstance(nr, list) else []
                elif kind == "asm":
                    if t == "procedure_assembly" and str(a.get("procedure", "")).lower() == want:
                        return nr if isinstance(nr, str) else ""
                    if t == "batch_decompile" and isinstance(nr, dict):
                        for it in nr.get("items", []):
                            if str(it.get("address", "")).lower() == want and it.get("assembly"):
                                return it.get("assembly")
                else:
                    if t == "procedure_pseudo_code" and str(a.get("procedure", "")).lower() == want:
                        return nr if isinstance(nr, str) else ""
                    if t == "batch_decompile" and isinstance(nr, dict):
                        for it in nr.get("items", []):
                            if str(it.get("address", "")).lower() == want and it.get("pseudocode"):
                                return it.get("pseudocode")
        return None

    key = (kind, want)
    if key in _BODY_CACHE:
        return _BODY_CACHE[key]
    names = list(prefer) + [n for n in sorted(_all_raw()) if n not in prefer]
    got = scan(names)
    if got is not None:
        # 记首个命中的 raw 名（确定性：按 prefer 顺序再字典序）
        hit = None
        for name in names:
            raw = _all_raw().get(name)
            if raw is None:
                continue
            for t, a, nr in result_items(raw):
                ok = False
                if kind == "callers" and t == "procedure_callers" and str(a.get("procedure", "")).lower() == want:
                    ok = True
                elif kind == "asm" and t == "procedure_assembly" and str(a.get("procedure", "")).lower() == want:
                    ok = True
                elif kind == "pc" and t == "procedure_pseudo_code" and str(a.get("procedure", "")).lower() == want:
                    ok = True
                elif kind == "asm" and t == "batch_decompile" and isinstance(nr, dict):
                    ok = any(str(it.get("address", "")).lower() == want and it.get("assembly") for it in nr.get("items", []))
                elif kind == "pc" and t == "batch_decompile" and isinstance(nr, dict):
                    ok = any(str(it.get("address", "")).lower() == want and it.get("pseudocode") for it in nr.get("items", []))
                if ok:
                    hit = name
                    break
            if hit:
                break
        _BODY_CACHE[key] = (got, hit)
    else:
        _BODY_CACHE[key] = (None, None)
    return _BODY_CACHE[key]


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
    want = proc.lower()
    for t, a, nr in result_items(raw):
        if t == tool and str(a.get("procedure", "")).lower() == want:
            return nr
        if t == "batch_decompile" and isinstance(nr, dict):
            for it in nr.get("items", []):
                if str(it.get("address", "")).lower() == want:
                    return it.get("pseudocode") or ""
    return None


def find_callers(raw, proc):
    want = proc.lower()
    for t, a, nr in result_items(raw):
        if t == "procedure_callers" and str(a.get("procedure", "")).lower() == want:
            return nr if isinstance(nr, list) else []
    return None


def excerpt(text, limit=None):
    if not text:
        return "(MISSING)"
    lines = [l for l in text.splitlines()]
    return "\n".join(lines[:limit]) if limit else "\n".join(lines)


def pinned_hits(text, needles):
    if not text:
        return ["(MISSING body)"]
    out = []
    lines = text.splitlines()
    for n in needles:
        hits = [l.strip() for l in lines if n in l]
        out.append("  [%s] %d hit%s: %s" % (n, len(hits), "" if len(hits) == 1 else "s",
                                             hits[0][:160] if hits else "(none)"))
        for h in hits[1:3]:
            out.append("      " + h[:160])
    return out


def callers_line(raw, proc):
    c = find_callers(raw, proc)
    if c is None:
        c2, _ = find_any("callers", proc)
        if c2 is not None:
            c = c2
    if c is None:
        return "  callers %s -> (not queried)" % proc
    return "  callers %s -> %s" % (proc, json.dumps(c))


def sec(p, title, body, limit=None):
    p.append("### " + title)
    p.append(excerpt(body, limit))


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    by = {}
    p = []
    p.append("# E-0342 增补 B 取证摘要（确定性提取；raw 逐件 sha256 钉定）")
    p.append("# 目标 Game.dll sha256 = " + SUBJ)
    p.append("# 生成：python -I evidence/parsers/probe_e0342b_start_path_gates.py")
    p.append("")
    p.append("## §0 raw 清单（本批 4 job；在库复核 6 件；另跨库复读旧 raw 在 _all_raw）")
    for name in RAWS + LIB_RAWS:
        path = os.path.join(RAW, name)
        p.append("%s  %s" % (name, sha256_file(path)))
        by[name] = load_raw(name)

    def P(kind, proc, limit=None, prefer=()):
        body, src = find_any(kind, proc, prefer=prefer)
        if body is None:
            p.append("### %s [%s] -> (MISSING)" % (proc, kind))
            return
        p.append("### %s [%s] (%s)" % (proc, kind, src))
        p.append(excerpt(body, limit))

    def C(proc):
        c, src = find_any("callers", proc)
        if c is None:
            p.append("  callers %s -> (not queried)" % proc)
        else:
            p.append("  callers %s -> %s  [%s]" % (proc, json.dumps(c), src))

    # ── §1 就绪门 0x40090081 调用链与三元汇合 ──
    p.append("")
    p.append("## §1 就绪门 0x40090081 调用链与三元汇合")
    P("asm", "0x6f2847f0", 90)
    P("asm", "0x6f1c2330", 200)
    P("pc", "0x6f1c2a90", 80)
    P("pc", "0x6f2c6d60", 50)
    P("asm", "0x6f1c1f20", 30)
    P("asm", "0x6f1c2a10", 45)
    P("pc", "0x6f2846e0", 60)
    P("asm", "0x6f2856d0", 70)
    P("pc", "0x6f2850c0", 45)
    p.append("### callers 三元/汇合")
    C("0x6f1c2330")
    C("0x6f1c1cb0")
    C("0x6f1c2a90")
    C("0x6f2c6d60")
    C("0x6f2847f0")
    C("0x6f2856d0")
    C("0x6f2846e0")

    # ── §2 本地路状态台阶 ──
    p.append("")
    p.append("## §2 FUN_6f3098d0 分派：阶段门与 0x1b/0x1c 状态写前条件")
    P("pc", "0x6f3098d0", 260)
    P("asm", "0x6f3107d0", 45)
    P("asm", "0x6f310870", 45)
    P("asm", "0x6f310990", 30)
    P("asm", "0x6f310900", 30)
    P("pc", "0x6f312740", 60)
    P("pc", "0x6f30d7a0", 45)
    P("pc", "0x6f30b460", 45)
    P("pc", "0x6f30d910", 30)
    P("pc", "0x6f281330", 70)
    P("pc", "0x6f282fc0", 90)
    P("pc", "0x6f1c5bb0", 120)
    P("pc", "0x6f1ca1e0", 110)

    # ── §3 帧泵/信用/时间门 ──
    p.append("")
    p.append("## §3 帧泵/回合信用/走时门")
    P("pc", "0x6f30ff00", 170)
    P("pc", "0x6f310f20", 25)
    P("pc", "0x6f310c80", 80)
    P("pc", "0x6f0430d0", 60)
    P("pc", "0x6f311f50", 70)
    P("pc", "0x6f30e9c0", 45)
    P("pc", "0x6f02efc0", 20)
    P("pc", "0x6f02eef0", 35)
    P("pc", "0x6f036e70", 45)
    P("asm", "0x6f057a90", 55)
    P("pc", "0x6f30d140", 90)
    P("pc", "0x6f30e540", 40)
    P("pc", "0x6f30d640", 40)

    # ── §4 记录生产者全表 ──
    p.append("")
    p.append("## §4 记录生产者全表与 0x1c 入队者普查")
    P("pc", "0x6f30b940", 70)
    P("pc", "0x6f30ba60", 25)
    P("pc", "0x6f2fdc90", 30)
    P("pc", "0x6f30f630", 20)
    P("pc", "0x6f30f560", 12)
    P("pc", "0x6f30bac0", 130)
    P("pc", "0x6f30ade0", 170)
    P("pc", "0x6f310b70", 50)
    P("pc", "0x6f310380", 60)
    P("pc", "0x6f30e610", 70)
    P("pc", "0x6f30e2b0", 25)

    # ── §5 本地槽状态写方 ──
    p.append("")
    p.append("## §5 槽状态写方（[player+0x268/+0x270/+0x278]）")
    P("pc", "0x6f282510", 130)
    P("pc", "0x6f1ca1e0", 110)
    P("pc", "0x6f1c7fe0", 70)
    P("pc", "0x6f1bf6b0", 20)
    P("pc", "0x6f1c9bb0", 20)
    P("pc", "0x6f284b10", 45)
    P("pc", "0x6f284c60", 45)
    P("pc", "0x6f1ca740", 40)
    P("pc", "0x6f30de80", 15)
    P("pc", "0x6f30e9a0", 12)

    # ── §6 负普查 ──
    p.append("")
    p.append("## §6 0x1c 本地生产者负普查（直接 callers 全表）")
    for pr in ("0x6f2f7850", "0x6f2f7a40", "0x6f306fd0", "0x6f30b8c0", "0x6f2848d0", "0x6f284f90",
               "0x6f310900", "0x6f310990", "0x6f3107d0", "0x6f310870", "0x6f310c80",
               "0x6f30ff00", "0x6f0430d0", "0x6f02c790", "0x6f30e540", "0x6f30d640",
               "0x6f057a90", "0x6f058060", "0x6f311750", "0x6f2fe9b0", "0x6f30f2f0"):
        C(pr)

    # ── §7 CTestGameSetup 6 臂 ──
    p.append("")
    p.append("## §7 CTestGameSetup 模式臂（键 0x4009007e/7f/81 发射与注销）")
    for pr in ("0x6f2844c0", "0x6f2846e0", "0x6f284550", "0x6f285080", "0x6f284c30",
               "0x6f284120", "0x6f2848a0", "0x6f284590"):
        P("pc", pr, 45)
    P("pc", "0x6f285080", 40)
    P("pc", "0x6f284550", 40)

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
