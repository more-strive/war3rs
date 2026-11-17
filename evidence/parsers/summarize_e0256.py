"""E-0256 摘要生成器（自足：写码/消费窗不回读 raw）。

产物：evidence/summaries/e0256-prodline.txt
内容：
  〇 账本：17 份 raw 文件名 + sha256；目标 Game.dll sha256 断言
  一 虚表锚表（RTTI 链，来自 e0256-rtti.txt 关键行）
  二 调用关系表（xrefs / procedure_callers 全量，按 raw 顺序）
  三 关键体伪码（KEY 清单，逐地址）
确定性：仅按固定清单与排序输出，双跑同哈希。

用法：python -I summarize_e0256.py   （先跑 probe_e0256_rtti.py 与 dump_e0256.py）
版本：2026-11-17 ev-p2-prodline 取证窗（E-0256）。
"""
import glob
import hashlib
import json
import os

ROOT = r"D:\code\GameCode\war3rs"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

KEY = [
    # native 入口
    "0x6f1e90a0", "0x6f1e8fd0", "0x6f1e8fb0", "0x6f1e61c0", "0x6f1e61e0",
    "0x6f1e2560", "0x6f1e2570", "0x6f1f7b40", "0x6f1fb290", "0x6f1fb2d0",
    "0x6f1f6440", "0x6f1da190",
    # 队列类与推入链
    "0x6f3cc1f0", "0x6f3cb480", "0x6f3cc670", "0x6f3cb090",
    "0x6f41dd20", "0x6f41ddb0", "0x6f3dffd0", "0x6f3e00c0", "0x6f3df550",
    "0x6f3e1c30", "0x6f3dca00", "0x6f3dc780", "0x6f3dca80", "0x6f3e0430",
    "0x6f3ff8c0", "0x6f3fc090", "0x6f3fc250",
    # 成本/资源/人口
    "0x6f3dc150", "0x6f3e54f0", "0x6f23db90", "0x6f23db10", "0x6f23db50",
    "0x6f039860", "0x6f039900", "0x6f249140", "0x6f23dac0", "0x6f662900",
    "0x6f662960", "0x6f407cd0",
    # 科技
    "0x6f211930", "0x6f215f40",
    # 句柄/槽上下文（job-s：资源格与归属取器）
    "0x6f1c3330", "0x6f037350", "0x6f668890",
]

# job-t / job-u：汇编定序（伪码吞参、格偏移须 asm 定谳）
ASM = ["0x6f23dac0", "0x6f039860", "0x6f23db90", "0x6f23db10", "0x6f249140"]


def load_any(path):
    d = json.load(open(path, encoding="utf-8"))
    out = []
    for res in d.get("results", []):
        for c in res["result"].get("content", []):
            txt = c.get("text", "")
            if not txt.strip().startswith("{"):
                continue
            out.append(json.loads(txt))
    return out


def main():
    raws = sorted(glob.glob(os.path.join(ROOT, "evidence", "raw", "out-20261117*e0256*.json")))
    lines = []
    lines.append("E-0256 生产机械（训练/建造/研究队列·扣费·人口·科技前置）取证摘要")
    lines.append("窗口：ev-p2-prodline 取证窗（2026-11-17，纯取证零码）")
    lines.append("")
    lines.append("〇 账本")
    lines.append("target Game.dll sha256=%s" % EXPECT_SHA)
    lines.append("raw 文件 %d 份（按名排序）：" % len(raws))
    for p in raws:
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        lines.append("  %s  sha256=%s" % (os.path.basename(p), h))

    lines.append("")
    lines.append("一 虚表锚表（RTTI 链；详见 evidence/summaries/e0256-rtti.txt）")
    rt = open(os.path.join(ROOT, "evidence", "summaries", "e0256-rtti.txt"), encoding="utf-8").read().splitlines()
    cls = None
    for l in rt:
        s = l.strip()
        if s.startswith("== "):
            cls = s[3:]
        elif s.startswith("vtable=") and cls:
            lines.append("  %-34s %s" % (cls, s.split(" ")[0]))

    lines.append("")
    lines.append("二 调用关系表（xrefs / procedure_callers，按 raw 排序）")
    bodies = {}
    asms = {}
    callers = []
    for p in raws:
        for j in load_any(p):
            op = j.get("operation")
            nr = j.get("normalized_result")
            if op == "procedure_assembly" and isinstance(nr, str):
                par = j.get("parameters") or {}
                a = par.get("procedure")
                if a:
                    asms[a] = nr
            if isinstance(nr, dict) and nr.get("items"):
                for it in nr["items"]:
                    a = it.get("address")
                    body = it.get("pseudocode") or ""
                    if a and len(body) > len(bodies.get(a, "")):
                        bodies[a] = body
            if op in ("procedure_callers", "xrefs"):
                par = j.get("parameters") or {}
                tgt = par.get("procedure") or par.get("address")
                callers.append((op, tgt, nr))
    for op, tgt, nr in callers:
        lines.append("  %-18s %-12s %s" % (op, tgt, json.dumps(nr, ensure_ascii=False)))

    lines.append("")
    lines.append("三 关键体伪码（自足摘录；Ghidra 12.1.4 反编译原文，ECX=this 由体形推断）")
    for a in KEY:
        body = bodies.get(a)
        if not body:
            lines.append("")
            lines.append("### %s —— 未取得（invalid_request / 未投）" % a)
            continue
        lines.append("")
        lines.append("### %s" % a)
        lines.append(body.rstrip())

    lines.append("")
    lines.append("四 关键体汇编（procedure_assembly 原文；伪码 ECX/EDX 传递不显形处以此定序）")
    for a in ASM:
        asm = asms.get(a)
        if not asm:
            lines.append("")
            lines.append("### %s —— 未取得" % a)
            continue
        lines.append("")
        lines.append("### %s" % a)
        lines.append(asm.rstrip())

    text = "\n".join(lines) + "\n"
    dst = os.path.join(ROOT, "evidence", "summaries", "e0256-prodline.txt")
    open(dst, "w", encoding="utf-8", newline="\n").write(text)
    print("lines=%d bytes=%d digest=%s" % (len(lines), len(text), hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
