# probe_e0297_spnscan.py v1 — E-0297 'SPN' 内容源语料普查（w34 取证批·零桥刀）
# 任务：FUN_6f765130（4CC 资产分派器，w32 收编 raw）实证 'SPN'/'SPL'/'FPT'/'UBR'/
#   'MRF'/'MRD' 内容臂——0x3c 带条目唯一注册通道=FUN_6f76c710（'SPN' 臂）→
#   FUN_6f7625e0。本探针扫四档 MPQ：UI\ 前缀族+名字含 spn/spawn 的档读头 8 字节
#   魔数，报告七臂魔数命中清单（Logo 条目定位值=SPN 档记录域的消费前置）。
# 用法: python -X utf8 probe_e0297_spnscan.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

CHAIN = [  # E-0130 覆盖序（先查者胜）
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
ARMS = {  # FUN_6f765130 分派臂（头 3 字节 LE）
    b"SPN": "FUN_6f76c710（条目注册）",
    b"SPL": "FUN_6f7646d0(p,0)",
    b"FPT": "FUN_6f7646d0(p,1)",
    b"SND": "FUN_6f33b210",
    b"UBR": "FUN_6f764ac0→6f76f800",
    b"MRF": "FUN_6f769380（渲染回调带）",
    b"MRD": "FUN_6f7693c0",
}


def want(n):
    low = n.lower()
    return low.startswith("ui\\") or "spn" in low or "spawn" in low


def main(root, out_path):
    lines = []
    magic_hits = []
    for name, _prio in CHAIN:
        path = os.path.join(root, name)
        if not os.path.exists(path):
            lines.append(f"[缺席] {name}")
            continue
        mpq = Mpq(path)
        lf = mpq.read("(listfile)") or b""
        names = sorted(
            n.decode("latin-1") for n in lf.replace(b"\r\n", b"\n").split(b"\n") if n.strip()
        )
        cand = [n for n in names if want(n)]
        read_ok = 0
        per_magic = {}
        for n in cand:
            try:
                data = mpq.read(n)
            except Exception:
                continue
            if not data:
                continue
            read_ok += 1
            magic = data[:3]
            if magic in ARMS:
                per_magic.setdefault(magic.decode("latin-1"), []).append(n)
                magic_hits.append((name, magic.decode("latin-1"), n, len(data), data[:8].hex()))
        lines.append(f"[档] {name} listfile={len(names)} 扫描域={len(cand)} 可读={read_ok}")
        for m in sorted(per_magic):
            lines.append(f"    {m}×{len(per_magic[m])}")
    lines.append("")
    lines.append("[七臂魔数命中] （档, 魔数, 路径, 大小, 头8B）")
    for h in sorted(magic_hits):
        lines.append(f"  {h[0]} {h[1]} {h[2]} size={h[3]} head={h[4]}")
    if not magic_hits:
        lines.append("  （零命中——'SPN' 等七臂魔数非扫描域档面）")
    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(text)
    print("sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
