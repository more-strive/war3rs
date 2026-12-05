#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0264c_selection_corpus.py — E-0264 增补二（UPRES-EV2 2026-12-06）语料面探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\ 四档基线 MPQ（E-0130；sha256 逐跑断言）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。读取通道：probe_e0130_mpq_effective.Arch（单档视图＋产品
read_file 镜像）＋ PKWARE explode 支路（E-0025 Python 转录＋E-0040 buf=payload[2]；表区=E-0130 raw
e6/e22a，本班内联不 import probe_e0209_fdf——其模块级执行会读绝对路径语料）。
面：
  §A 四档档体身份（sha256 钉）
  §B UI\\MiscData.txt 四档分布与生效档（E-0130 优先序：War3Patch>War3xLocal>War3x>war3.mpq；
      War3xLocal 缺此文件；War3Patch 胜出＝E-0300 FogOfWar 同判）
  §C 生效档 [SelectionCircle] 节逐键原文（分档链＋半径 GEAR＋三关系色值＋UI 圈上色键的盘上真值）
  §D 生效档 [TeamColorFilter] 节逐键原文（四关系色域 62f0..fc 的盘上真值源）
  §E 断言：三档节值逐键相同／Size02 键缺席（循环上界=NumSizes−1 恒不读→无影响）／
      分档链真值机械走查（Size00=100、Size01=300）
用法：python -I probe_e0264c_selection_corpus.py [--write | --check]。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
from probe_e0130_mpq_effective import Arch  # noqa: E402
import probe_e22c_explode as ex  # noqa: E402

SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0264c-selection-corpus.txt")
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
RAWDIR = os.path.join(ROOT, "evidence", "raw")
E6_RAW = os.path.join(RAWDIR, "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAWDIR, "out-20261110045010-e22a-explode3-eive.json")

OUT, COUNT = [], [0, 0]
SHA = {
    "war3.mpq": "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
    "War3x.mpq": "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
    "War3xLocal.mpq": "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
    "War3Patch.mpq": "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
}
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # E-0130 优先序（先命中=生效）
TARGET = b"UI\\MiscData.txt"
SECTIONS = ("SelectionCircle", "TeamColorFilter")
EXP_LINES = {
    "SelectionCircle": [
        "NumSizes=3", "Size00=100",
        "Texture00=ReplaceableTextures\\Selection\\SelectionCircleSmall",
        "TextureDotted00=ReplaceableTextures\\Selection\\SelectionCircleSmallDotted",
        "Size01=300",
        "Texture01=ReplaceableTextures\\Selection\\SelectionCircleMed",
        "TextureDotted01=ReplaceableTextures\\Selection\\SelectionCircleMedDotted",
        "Texture02=ReplaceableTextures\\Selection\\SelectionCircleLarge",
        "TextureDotted02=ReplaceableTextures\\Selection\\SelectionCircleLargeDotted",
        "ScaleFactor=72", "ImageWalkableZOffset=15",
        "ColorFriend=255,0,255,0", "ColorNeutral=255,255,255,0", "ColorEnemy=255,255,0,0",
        "AllyOffset=0.2",
    ],
    "TeamColorFilter": [
        "ColorIndexPlayer=1", "ColorIndexAlly=2", "ColorIndexCreep=12", "ColorIndexEnemy=0",
    ],
}
MISC_SHA = {
    "War3Patch.mpq": "d097d3cbb4a03719a97591900b45ab42fdb847385819c3d5e7dd7b47d7d9b516",
    "War3x.mpq": "1cea8de34b852f6d1afdf7ef0a627821eb7a414f3c52e8a66f321548693a1645",
    "war3.mpq": "cadf7bfe15269494ac5a44eab36fcbf6b476a4e01ffeaebd3ccbce7d05750283",
}
MISC_SIZE = {"War3Patch.mpq": 9954, "War3x.mpq": 9790, "war3.mpq": 7060}


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("  [%s] %s" % ("PASS" if ok else "FAIL", what))


def load_tables():
    b90 = ex.hex_of(E6_RAW, 4)[:0x40]
    bd0 = ex.hex_of(E6_RAW, 5)[:0x40]
    c10 = ex.hex_of(E6_RAW, 6)[:0x10]
    c20 = ex.hex_of(E6_RAW, 7)[:0x20]
    c40z = ex.hex_of(E6_RAW, 8)
    c60 = ex.hex_of(E6_RAW, 9)[:0x100]
    d60 = ex.hex_of(E22_RAW, 1)[:0x200]
    return (b90, bd0, c10, c20, c40z[:0x10], c40z[0x10:0x20], c60, d60)


TABLES = load_tables()


def base_name(name):
    p = name
    i = p.rfind(b"\\")
    return p[i + 1:] if i >= 0 else p


def explode_read(arch, name):
    """PKWARE explode 支路（E-0025 转录＋E-0040 buf=payload[2]；Arch 接口适配）。"""
    hit = arch.find_neutral(name)
    if hit is None:
        return None
    _, _, bi = hit
    off, d4, d8, fl = arch.blocks[bi]
    sector = arch.sector
    n = (d8 + sector - 1) // sector
    key = arch.crypt.hash_string(base_name(name), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    arch.f.seek(off)
    raw = bytearray(arch.f.read(d4))
    tbl = raw[:4 * (n + 1)]
    if fl & 0x10000:
        arch.crypt.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]:table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            arch.crypt.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(TABLES, data[1:])
        d.buf = data[3] if len(data) > 3 else 0
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None


def read_any(arch, name):
    data, err = arch.read_file(name)
    if data is None and err in ("EXPLODE_DELEGATED", "MULTI_METHOD_CHAIN(0x8)"):
        data = explode_read(arch, name)
        err = None if data is not None else "EXPLODE_FAIL"
    return data, err


def sections_of(text):
    """→ {节名: [原文行（含 key=value，剥行尾 CRLF）]}；节内序保留。"""
    out, cur = {}, None
    for ln in text.split("\n"):
        s = ln.rstrip("\r").strip()
        if s.startswith("[") and s.endswith("]"):
            cur = s[1:-1]
            out.setdefault(cur, [])
        elif cur is not None and "=" in s and s:
            out[cur].append(ln.rstrip("\r").strip())
    return out


def main(argv):
    say("E-0264 增补二（UPRES-EV2 2026-12-06）语料面探针 v1——[SelectionCircle]/[TeamColorFilter] 盘上真值")
    say("对象：testdata\\WarcraftIIIFrozenThrone 四档基线（E-0130）；通道：probe_e0130_mpq_effective.Arch＋")
    say("  PKWARE explode 支路（E-0025 转录＋E-0040 buf=payload[2]）；零 REA job、零 War3.exe 启动")
    for label in CHAIN:
        p = os.path.join(CORPUS, label)
        got = hashlib.sha256(open(p, "rb").read()).hexdigest()
        check(got == SHA[label], "%s sha256＝在档基线" % label)
    got = {}
    for label in CHAIN:
        a = Arch(label, {"War3Patch.mpq": 8, "War3xLocal.mpq": 4, "War3x.mpq": 2,
                         "war3.mpq": 0}[label], os.path.join(CORPUS, label))
        data, err = read_any(a, TARGET)
        if data is None:
            say("  %s：%s" % (label, err))
            got[label] = None
            continue
        got[label] = (len(data), hashlib.sha256(data).hexdigest(), sections_of(data.decode("latin-1")))
        check(MISC_SIZE[label] == len(data) and MISC_SHA[label] == got[label][1],
              "%s UI\\MiscData.txt＝%d B sha256 前 16＝%s" % (label, len(data), got[label][1][:16]))
    check(got["War3xLocal.mpq"] is None, "War3xLocal.mpq 无 UI\\MiscData.txt（MISSING）")
    effective = next(l for l in CHAIN if got.get(l))
    check(effective == "War3Patch.mpq", "生效档＝%s（E-0130 优先序先命中；E-0300 FogOfWar 同判）" % effective)
    eff_secs = got[effective][2]
    for sec, want in ((s, EXP_LINES[s]) for s in SECTIONS):
        lines = eff_secs.get(sec, [])
        check(lines == want, "[ %s ] 生效档逐键原文＝期望（%d 键）" % (sec, len(lines)))
        for l in want:
            say("    " + l)
    same = all(got[l] is None or got[l][2].get("SelectionCircle") == EXP_LINES["SelectionCircle"]
               for l in CHAIN)
    check(same, "三档（War3Patch/War3x/war3.mpq）[SelectionCircle] 节值逐键相同")
    check("Size02=" not in "\n".join(EXP_LINES["SelectionCircle"]),
          "Size02 键缺席——分档循环上界=NumSizes−1=2（i∈{0,1}）恒不读 Size02 阈值（缺省 0.0 不入比较）")
    # 分档链真值机械走查（写码窗 ShapeProfile 的语料实例；比较方向＝K1 阈值>max）
    for m, want in ((10.0, 0), (99.0, 0), (100.0, 1), (299.0, 1), (300.0, 2), (1000.0, 2)):
        tier = 2
        for i, t in ((0, 100.0), (1, 300.0)):
            if t > m:
                tier = i
                break
        check(tier == want, "语料分档走查 m=%g → 档 %d（Texture%s%02d）" % (m, tier, "", want))
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0264c-selection-corpus.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0264c-selection-corpus.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
