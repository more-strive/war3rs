#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0182 增补取证：多法链标记普查（2863 名 MULTI_METHOD_CHAIN 的方法构成）。

动机（2026-11-16 P0 资源装载窗盘点发现）：E-0182「三槽仍零样本不落解码器」
与 E-0130 登记 2863 名 MULTI_METHOD_CHAIN（0x01/0x40/0x80 家族）表述冲突——
本探针逐名取标记字节分类，回答：
  a) 链构成分布（纯 0x40/0x80 vs 混 0x01 vs 混 0x08 explode 等）；
  b) ADPCM（0x40/0x80）解码器落地可解锁多少名/多少字节；
  c) Huffman（0x01）是否在语料出现。

复用 probe_e0130_mpq_effective.py 的档/探查/读机械（零新解码）；输出确定性
普查表 evidence/summaries/e0182-chain-census.txt（无时间戳）。
"""

import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe_e0130_mpq_effective as e0130  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata/WarcraftIIIFrozenThrone"
CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]
SUMMARY = Path(__file__).resolve().parents[1] / "summaries/e0130-mpq-effective.txt"


class Arch(e0130.Arch):
    """复用读机械，补一个「逐扇区标记」入口（不动基类）。"""

    def sector_markers(self, name):
        hit = self.find_neutral(name)
        if hit is None:
            return None, "MISSING"
        _, _, bi = hit
        off, disk, real, fl = self.blocks[bi]
        if not fl & e0130.FLAG_EXISTS or fl & e0130.FLAG_COMPRESS == 0 or real == 0:
            return None, "NOT_COMPRESSED"
        if fl & e0130.FLAG_SINGLE_UNIT:
            self.f.seek(off)
            data = self.f.read(disk)
            return [data[0]] if data else [], None
        key = self.crypt.hash_string(e0130.base_name(name), 3)
        if fl & e0130.FLAG_FIX_KEY:
            key = ((off + key) & 0xFFFFFFFF) ^ real
        n = (real + self.sector - 1) // self.sector
        self.f.seek(off)
        raw = bytearray(self.f.read(disk))
        tbl = raw[: 4 * (n + 1)]
        if fl & e0130.FLAG_ENCRYPTED:
            self.crypt.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = e0130.struct.unpack("<%dI" % (n + 1), tbl)
        markers = []
        for k in range(n):
            s, e = table[k], table[k + 1]
            if e <= s or e > len(raw):
                return None, "SECTOR_TABLE_BOUNDS"
            d = bytearray(raw[s:e])
            if fl & e0130.FLAG_ENCRYPTED:
                self.crypt.decrypt(d, (key + k) & 0xFFFFFFFF)
            markers.append(d[0] if d else None)
        return markers, None


def chain_rows():
    """E-0130 主清单的 ERR:MULTI_METHOD_CHAIN 行 → (name, arch, real_size)。"""
    rows = []
    with open(SUMMARY, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split("|")
            if len(parts) >= 6 and "ERR:MULTI_METHOD_CHAIN" in parts[5]:
                rows.append((parts[0], parts[1], int(parts[4])))
    return rows


def main() -> int:
    archs = {name: Arch(name, 0, str(CORPUS / name)) for name, _ in CHAIN}
    rows = chain_rows()
    chain_bits = Counter()
    names_adpcm = names_huff = names_adpcm_only = names_residual = 0
    total_bytes = adpcm_bytes = adpcm_only_bytes = residual_bytes = 0
    unreadable = 0
    for name, arch_name, sz in rows:
        total_bytes += sz
        markers, err = archs[arch_name].sector_markers(name.encode("latin1"))
        if err:
            unreadable += 1
            continue
        ms = set(m for m in markers if m is not None)
        chain_bits[tuple(sorted(ms))] += 1
        # 位级分解（标记字节=方法位组合，E-0182 事实③ 合法位 {1,2,8,0x40,0x80}）
        bits = set()
        residual = set()
        for m in ms:
            for b in (0x01, 0x02, 0x08, 0x40, 0x80):
                if m & b:
                    bits.add(b)
            if m & 0x34:
                residual.add(m & 0x34)
        has_adpcm = bool(bits & {0x40, 0x80})
        has_huff = 0x01 in bits
        if has_adpcm:
            names_adpcm += 1
            adpcm_bytes += sz
        if has_huff:
            names_huff += 1
        if has_adpcm and not has_huff:
            names_adpcm_only += 1
            adpcm_only_bytes += sz
        if residual:
            names_residual += 1
            residual_bytes += sz
    out = []
    out.append("# E-0182 增补附件：多法链标记普查（E-0130 MULTI_METHOD_CHAIN 名单）")
    out.append("# probe_e0182_chain_census.py；复用 probe_e0130_mpq_effective 读机械")
    out.append(f"# 名单行 {len(rows)}；标记不可读 {unreadable}")
    out.append("")
    out.append("## 链构成（扇区标记并集 → 名数，降序）")
    for combo, cnt in chain_bits.most_common():
        out.append("  %s -> %d" % ("+".join(f"{b:#04x}" for b in combo), cnt))
    out.append("")
    out.append("## 覆盖面（real 字节口径）")
    out.append(f"  名单总字节: {total_bytes}")
    out.append(f"  含 0x40/0x80（ADPCM）名数: {names_adpcm}（{adpcm_bytes}B）")
    out.append(f"  含 0x40/0x80 且不含 0x01 名数: {names_adpcm_only}（{adpcm_only_bytes}B）")
    out.append(f"  含 0x01 位（Huffman）名数: {names_huff}")
    out.append(f"  含 0x10/0x20 残留位名数（E-0182 事实③ 张力面）: {names_residual}（{residual_bytes}B）")
    text = "\n".join(out) + "\n"
    dest = Path(__file__).resolve().parents[1] / "summaries/e0182-chain-census.txt"
    dest.write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("写入", dest)
    return 0


if __name__ == "__main__":
    sys.exit(main())
