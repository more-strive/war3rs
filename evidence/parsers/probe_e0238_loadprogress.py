#!/usr/bin/env python3
"""E-0238 摘要提取器：Loading 进度值生产方静态链（job-e0238 ×9 批）。

输入：evidence/raw/out-*e0238*.json（9 份，见 JOBS 表）
输出：evidence/summaries/e0238-<slug>.txt（确定性：不含时间戳/绝对路径，
      两次运行逐字节同哈希）

读取纪律（evidence/README.md 第 5/7 条）：解析 `result.content[].text` 内层 JSON 的
`normalized_result` / `raw_result`；空结果、isError、subject 不符原样记 FAIL，
不构成证据。`read_bytes` 载荷转 hex + 小端 u32/f32 双侧解码（常量钉值用）。
"""

import hashlib
import json
import struct
import sys
from pathlib import Path

SUBJECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

JOBS = [
    ("e0238-progress-chain", "out-20261116070436-e0238-loadprogress-cwcf.json",
     "job-e0238-loadprogress.json"),
    ("e0238-progress-writer", "out-20261116070630-e0238b-progresswriter-e7h7.json",
     "job-e0238b-progresswriter.json"),
    ("e0238-progress-bar", "out-20261116070736-e0238c-progressbar-p2zy.json",
     "job-e0238c-progressbar.json"),
    ("e0238-progress-sink", "out-20261116070805-e0238d-barsink-ad5d.json",
     "job-e0238d-barsink.json"),
    ("e0238-progress-host", "out-20261116070823-e0238e-barsink2-bv59.json",
     "job-e0238e-barsink2.json"),
    ("e0238-progress-site", "out-20261116070852-e0238f-barsite-h3hq.json",
     "job-e0238f-barsite.json"),
    ("e0238-progress-prims", "out-20261116070915-e0238g-primitives-a4q8.json",
     "job-e0238g-primitives.json"),
    ("e0238-progress-hosts", "out-20261116071152-e0238h-stationowners-k05k.json",
     "job-e0238h-stationowners.json"),
    ("e0238-progress-host2", "out-20261116071219-e0238i-stationowner2-6ehd.json",
     "job-e0238i-stationowner2.json"),
]


def render_read_bytes(payload: dict) -> str:
    raw = bytes.fromhex(payload["bytes_hex"])
    words = [
        f"  +{off:02x}: {raw[off:off + 4].hex()}  u32={struct.unpack('<I', raw[off:off + 4])[0]:#010x}"
        f"  f32={struct.unpack('<f', raw[off:off + 4])[0]!r}"
        for off in range(0, len(raw) - 3, 4)
    ]
    head = f"address={payload.get('address')} returned={payload.get('returned_bytes')}B"
    return "\n".join([head, f"hex={payload['bytes_hex']}", "小端解码：", *words])


def body_of(item: dict) -> tuple[str, str, bool, str]:
    result = item.get("result") or {}
    content = result.get("content") or []
    texts = [c.get("text") for c in content if c.get("type") == "text" and c.get("text")]
    if not texts:
        return "", "", False, "无 text 内容"
    payload = json.loads(texts[0])
    subject = ((payload.get("subject") or {}).get("digest") or {}).get("sha256", "")
    norm = payload.get("normalized_result")
    raw = payload.get("raw_result")
    if norm not in (None, "", "None"):
        body, note = norm, "normalized_result"
    elif raw not in (None, "", "None"):
        body, note = raw, "raw_result"
    else:
        return "", subject, False, "载荷为空"
    op = payload.get("operation")
    if isinstance(body, dict) and op == "read_bytes":
        return render_read_bytes(body), subject, True, note
    text = body if isinstance(body, str) else json.dumps(body, ensure_ascii=False, indent=1)
    return text, subject, True, note


def build(slug: str, raw_name: str, job: str) -> tuple[Path, int, int, str]:
    raw_path = Path("evidence/raw") / raw_name
    data = json.loads(raw_path.read_text(encoding="utf-8"))
    out: list[str] = []
    out.append(f"# E-0238 {slug}（{job} 摘要）")
    out.append("")
    out.append(f"raw = {raw_path.as_posix()}")
    out.append(f"raw sha256 = {hashlib.sha256(raw_path.read_bytes()).hexdigest()}")
    out.append(f"job = evidence/jobs/{job}")
    out.append(f"目标 Game.dll sha256 = {SUBJECT_SHA}")
    out.append("")
    results = data.get("results") or []
    out.append(f"调用数 = {len(results)}")
    bad = 0
    for idx, item in enumerate(results, 1):
        call = item.get("call") or {}
        args = call.get("args") or {}
        target = args.get("procedure") or args.get("address") or ""
        text, subject, ok, note = body_of(item)
        if subject != SUBJECT_SHA:
            ok, note = False, note + "；subject 不符"
        if not ok:
            bad += 1
        out.append("=" * 78)
        out.append(f"## {idx}. {call.get('tool', '?')} {target}")
        out.append(f"subject.sha256 = {subject or '(none)'}  来源 = {note}  "
                   f"判定 = {'OK' if ok else 'FAIL'}")
        out.append("")
        out.append(text if ok else "(无有效载荷)")
        out.append("")
    out.append("=" * 78)
    out.append(f"汇总：{len(results)} 调用，失败 {bad}，成功 {len(results) - bad}")
    path = Path("evidence/summaries") / f"{slug}.txt"
    path.write_text("\n".join(out) + "\n", encoding="utf-8")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    return path, len(results), bad, digest


def main() -> int:
    failures = 0
    for slug, raw_name, job in JOBS:
        path, calls, bad, digest = build(slug, raw_name, job)
        failures += bad
        print(f"{path}  {path.stat().st_size} B  calls={calls} fail={bad}  sha256={digest}")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
