#!/usr/bin/env python3
"""E-0235 增补（w28 取证窗）探针：KGRT/KGTR/KGSC lineType 直方。

问题：引擎四元数插值仅实现 lineType {0,1,2}（3=Bezier 空桩 FUN_6f789a90/
ae30 内 ≥3 不写，两路一致），语料中 KGRT（旋转四元数轨）是否存在
lineType 3 样本——引擎行为影响的语料面。

方法：walk 四语料 .mdx 的 gen-object 节（BONE/HELP），逐子块按 dword 标签
分类（KGSC/KGTR/KGRT；布局=tag u32+[count][lineType][gseq]+帧，
stride=4+dim*4*(3 if lt>1 else 1)，E-0235 事实⑦），按 lineType 计数；
KGRT 首帧四元数抽查。确定性输出（无时间戳）；双跑 stdout 同哈希即收。
"""
import hashlib
import os
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
W3CLI = os.environ.get(
    "W3CLI", r"D:\code\GameCode\war3rs\target\debug\w3cli.exe")

MODELS = [
    ("war3.mpq", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx", "MainMenu3d"),
    ("War3x.mpq", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx", "MainMenu3D_exp"),
    ("war3.mpq", r"Units\Human\HeroArchMage\HeroArchMage.mdx", "HeroArchMage"),
    ("war3.mpq", r"Units\Orc\HeroFarSeer\HeroFarSeer.mdx", "HeroFarSeer"),
]

DIM = {0x4353474B: 3, 0x5254474B: 3, 0x5452474B: 4}  # KGSC/KGTR/KGRT


def extract(archive, inner):
    out = tempfile.mktemp(suffix=".mdx")
    r = subprocess.run(
        [W3CLI, "mpq", "extract", os.path.join(CORPUS, archive), inner, "-o", out],
        capture_output=True)
    if r.returncode != 0 or not os.path.exists(out):
        return None
    data = open(out, "rb").read()
    os.unlink(out)
    return data


def sections(buf):
    """yield (tag, start, length)——装载头包络语义（E-0235 事实③）。"""
    off = 4
    end = len(buf)
    while off + 8 <= end:
        tag = struct.unpack_from("<I", buf, off)[0]
        ln = struct.unpack_from("<I", buf, off + 4)[0]
        yield tag, off + 8, ln
        off += 8 + ln


def gen_hist(buf, start, length, tail_dwords=0):
    """gen-object 节循环（BONE 尾双 u32 / HELP 纯 gen）。"""
    hist = {t: {} for t in DIM}
    quats = []
    p = start
    end = start + length
    while p + 0x60 <= end:
        incl = struct.unpack_from("<I", buf, p)[0]
        rec_end = p + incl
        if rec_end > end or incl < 0x60:
            break
        q = p + 0x60
        while q + 0x10 <= rec_end - tail_dwords * 4:
            t = struct.unpack_from("<I", buf, q)[0]
            if t not in DIM:
                break
            dim = DIM[t]
            count, lt = struct.unpack_from("<II", buf, q + 4)
            stride = 4 + dim * 4 * (3 if lt > 1 else 1)
            hist[t][lt] = hist[t].get(lt, 0) + 1
            if t == 0x5452474B and count > 0 and len(quats) < 3:
                v = struct.unpack_from("<ffff", buf, q + 0x10 + 4)
                quats.append((count, lt, v))
            q += 0x10 + count * stride
        p = rec_end + tail_dwords * 4
    return hist, quats


def main():
    lines = []
    lines.append("E-0235 w28 pose probe: KGRT/KGTR/KGSC lineType histogram v1")
    lines.append("w3cli=%s" % W3CLI)
    names = {0x4353474B: "KGSC", 0x5254474B: "KGTR", 0x5452474B: "KGRT"}
    for archive, inner, name in MODELS:
        data = extract(archive, inner)
        if data is None:
            lines.append("== %s EXTRACT_FAIL" % name)
            continue
        sha = hashlib.sha256(data).hexdigest()
        lines.append("== %s %d bytes sha256=%s" % (name, len(data), sha))
        for tag, start, ln in sections(data):
            if tag not in (0x454E4F42, 0x504C4548):  # BONE/HELP
                continue
            tail = 2 if tag == 0x454E4F42 else 0
            hist, quats = gen_hist(data, start, ln, tail_dwords=tail)
            for t in sorted(hist):
                if hist[t]:
                    items = " ".join(
                        "%d:%d" % (lt, n) for lt, n in sorted(hist[t].items()))
                    lines.append("  %s %s hist={%s}"
                                 % (names[t], "BONE" if tail else "HELP", items))
            for count, lt, v in quats:
                lines.append("    KGRT n=%d lt=%d v0=(%.4f,%.4f,%.4f,%.4f)"
                             % (count, lt, v[0], v[1], v[2], v[3]))
    out = "\n".join(lines) + "\n"
    sys.stdout.write(out)
    sys.stdout.write("probe_sha256=%s\n" % hashlib.sha256(out.encode()).hexdigest())


if __name__ == "__main__":
    main()
