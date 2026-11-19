# probe_e0297u_magicscan.py v1 — E-0297 'SPN' 七臂魔数全语料首扇区扫描（w34 R21·零桥刀）
# 任务：FUN_6f765130 读内容对象头 4CC（'MDL' 零臂互证=文件头直读形）——UI 域扫描
#   （probe_e0297_spnscan）零命中后扩全语料：每档每档仅读+解压首扇区（≤4KB），比对
#   七臂魔数 {SPN,SPL,FPT,SND,UBR,MRF,MRD}（头 3 字节）。命中=喂入通道的文件面。
# 用法: python -X utf8 probe_e0297u_magicscan.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import os
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, base_name, ARCHIVE_POS

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
ARMS = {b"SPN", b"SPL", b"FPT", b"SND", b"UBR", b"MRF", b"MRD"}


def first_sector_head(mpq, name):
    """复刻 Mpq.read 但仅取首扇区；返回头 8 字节或 None。"""
    bi = mpq.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", mpq.bb, bi * 16)
    if d8 == 0:
        return None
    if fl & 0xFF00 == 0:
        mpq.f.seek(off)
        return mpq.f.read(min(8, d8))
    n = (d8 + mpq.sector - 1) // mpq.sector
    key = mpq.c.hash_string(base_name(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
    mpq.f.seek(off)
    raw = mpq.f.read(min(d4, 0x10000))  # 首扇区表+首扇区足够
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        tbl = bytearray(tbl)
        mpq.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        tbl = bytes(tbl)
    table = struct.unpack_from("<%dI" % (n + 1), tbl)
    data = raw[table[0] : table[1]]
    if fl & 0x10000:
        data = bytearray(data)
        mpq.c.decrypt(data, key & 0xFFFFFFFF)
        data = bytes(data)
    if len(data) == mpq.sector or (d8 < mpq.sector and len(data) >= d8):
        return data[:8]
    if data and data[0] in (0x02, 0x10, 0x12):  # zlib/pkware/bzip2 首字节
        if data[0] == 0x02:
            try:
                return zlib.decompress(data[1:])[:8]
            except Exception:
                return None
        return None  # pkware/bzip2 扇区不入本扫描（七臂文件未知压缩族先按 None 记）
    return data[:8] if len(data) >= 3 else None


def main(root, out_path):
    lines = []
    hits = []
    for name in CHAIN:
        path = os.path.join(root, name)
        if not os.path.exists(path):
            lines.append(f"[缺席] {name}")
            continue
        mpq = Mpq(path)
        lf = mpq.read("(listfile)") or b""
        names = sorted(
            n.decode("latin-1") for n in lf.replace(b"\r\n", b"\n").split(b"\n") if n.strip()
        )
        per = {}
        unreadable = 0
        for n in names:
            if n == "(listfile)" or n == "(attributes)":
                continue
            try:
                head = first_sector_head(mpq, n)
            except Exception:
                head = None
            if head is None:
                unreadable += 1
                continue
            magic = head[:3]
            if magic in ARMS:
                per.setdefault(magic.decode("latin-1"), []).append(n)
                hits.append((name, magic.decode("latin-1"), n, head.hex()))
        lines.append(f"[档] {name} listfile={len(names)} 首扇区不可读={unreadable}")
        for m in sorted(per):
            lines.append(f"    {m}×{len(per[m])}")
            for x in per[m]:
                lines.append(f"      {x}")
    lines.append("")
    lines.append(f"[七臂魔数命中合计] {len(hits)}")
    if not hits:
        lines.append("  （全语料零命中——七臂内容标签非文件头面〔或非 zlib 首扇区〕）")
    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(text)
    print("sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
