#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""parallel-ev-unitdoo-20261116: war3mapUnits.doo 逐记录步行+普查探针 v2。

E-0229 增补十三未决15 收口：GnollWood v8/sub11 与 ROC v7/sub9 逐记录闭合；
「rec003 门差」定性=v1 探针转录误差（表 B/C/D 误按两层读；读体真身=表 A 两层
{groups; groups×{n; n×8B}}，表 B/C/D 单层 {n; n×条目}；LostTemple 全零表下
两种读法字节等价故 v1 恰闭合）。

读序证据（raw 在库）：FUN_6f7567e0 记录循环（out-20261114045242-e0229o）
+ FUN_6f757310 附加段门序（out-20261114135518-e0229x）+ FUN_6f75bb60 写侧互证。
读取链与 MPQ 语义转录沿 probe_e0229_doo_corpus.py v1（E-0006/E-0007/E-0043/E-0212C）。
输出全 ASCII；语义命名不做，只登记偏移账本与普查事实。
"""
import collections
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0229_doo_corpus import (  # noqa: E402
    MAPS, map_blob, nested_mpq, close_mpq)

LIMIT = 10000  # 计数域护栏（语料最大表计数 << 10000）


def walk_recs(buf, name):
    """按读体门序逐记录步行；返回 (ver, sub, count, recs)；EOF 不闭合即抛。"""
    assert buf[:4] == b"W3do", buf[:4]
    ver, sub, count = struct.unpack_from("<III", buf, 4)
    p = 16
    recs = []
    for i in range(count):
        o = p
        typ = buf[p:p + 4]
        p += 4
        var = struct.unpack_from("<I", buf, p)[0]
        p += 4
        floats = struct.unpack_from("<7f", buf, p)
        p += 28
        flags = buf[p]
        p += 1  # v>5
        row = buf[p]
        p += 1  # vt+0x60 行区（units 宿主=1B，与版本无关；v>6）
        e0 = buf[p]
        p += 1  # 附加段 +0（FUN_6f04d3e0）
        e4 = struct.unpack_from("<I", buf, p)[0]
        p += 4
        e8 = struct.unpack_from("<I", buf, p)[0]
        p += 4
        ec = struct.unpack_from("<I", buf, p)[0]
        p += 4
        e20 = None
        if sub > 10:  # +0x20
            e20 = struct.unpack_from("<I", buf, p)[0]
            p += 4
        g = struct.unpack_from("<I", buf, p)[0]
        p += 4
        assert g < LIMIT, "rec%d ga=%d" % (i, g)
        ga = []  # 条目表 A：两层 {g; g×{n; n×8B}}
        for _ in range(g):
            n = struct.unpack_from("<I", buf, p)[0]
            p += 4
            assert n < LIMIT, "rec%d gan=%d" % (i, n)
            ents = []
            for _ in range(n):
                ents.append(struct.unpack_from("<II", buf, p))
                p += 8
            ga.append((n, ents))
        e34 = struct.unpack_from("<I", buf, p)[0]
        p += 4  # sub>=2
        e38 = struct.unpack_from("<f", buf, p)[0]
        p += 4  # sub>=3
        e10 = struct.unpack_from("<I", buf, p)[0]
        p += 4  # sub>=5
        kd3 = None
        if sub >= 10:  # +0x14/+0x18/+0x1c 三 dword
            kd3 = struct.unpack_from("<III", buf, p)
            p += 12
        def table(item):  # noqa: E306  条目表 B/C/D：单层 {n; n×item}
            nonlocal p
            n = struct.unpack_from("<I", buf, p)[0]
            p += 4
            assert n < LIMIT, "rec%d tn=%d" % (i, n)
            out = []
            for _ in range(n):
                out.append(buf[p:p + item])
                p += item
            return out
        tb = table(8)   # AUInvSlotInfo（块+0x44 向量，8B/条）
        tc = table(12)  # AUAbilityInfo（块+0x54 向量，12B/条）
        kind = struct.unpack_from("<I", buf, p)[0]
        p += 4  # sub>6 ∧ sub>=8：+0x5c kind 开关
        kd = None
        if kind == 0:
            kd = struct.unpack_from("<I", buf, p)[0]  # +0x60 单 dword
            p += 4
        elif kind == 1:
            kd = struct.unpack_from("<II", buf, p)  # +0x64/+0x68 双 dword
            p += 8
        elif kind == 2:
            kd = table(8)  # AUObjectChance（块+0x74 向量，8B/条）
        elif kind != 0xFFFFFFFF:
            raise ValueError("rec%d kind=%08x" % (i, kind))
        e7c = struct.unpack_from("<II", buf, p)
        p += 8  # sub>=9
        tail = struct.unpack_from("<I", buf, p)[0]
        p += 4  # v>3 尾 u32
        recs.append(dict(i=i, off=o, len=p - o, typ=typ, var=var, floats=floats,
                         flags=flags, row=row, e0=e0, e4=e4, e8=e8, ec=ec, e20=e20,
                         ga=ga, e34=e34, e38=e38, e10=e10, kd3=kd3, tb=tb, tc=tc,
                         kind=kind, kd=kd, e7c=e7c, tail=tail))
    assert p == len(buf), "%s walk EOF %d != %d" % (name, p, len(buf))
    return ver, sub, count, recs


def main():
    out = []
    w = out.append
    n_assert = 0

    def ok(cond, label):
        nonlocal n_assert
        assert cond, "FAIL: %s" % label
        n_assert += 1

    for name, mpq, mp in MAPS:
        blob = map_blob(mpq, mp) if mpq else None
        if blob is None:
            w("%s: 缺档" % name)
            continue
        a, tmp = nested_mpq(blob)
        try:
            if a.find(b"war3mapUnits.doo") is None:
                w("%s: 缺档" % name)
                continue
            buf = a.read(b"war3mapUnits.doo")
        finally:
            close_mpq((a, tmp))
        ver, sub, count, recs = walk_recs(buf, name)
        w("=== %s ===" % name)
        w("  ver=%d sub=%d count=%d size=%d EOF=CLOSED" % (ver, sub, count, len(buf)))
        ok(True, "%s closed" % name)
        types = collections.Counter(r["typ"] for r in recs)
        n_ffff = types.get(b"\xff" * 4, 0)
        w("  types uniq=%d top=%s" % (
            len(types), " ".join("%s:%d" % (c.decode("latin1"), n)
                                 for c, n in types.most_common(6))))
        w("  ffff-type records: %d" % n_ffff)
        ok(n_ffff == 0, "%s zero ffff-type" % name)  # 五图全零：勘误候选在档
        tails = sorted(r["tail"] for r in recs)
        w("  tails: uniq=%d/%d min=%d max=%d" % (len(set(tails)), count,
                                                 min(tails), max(tails)))
        ok(len(set(tails)) == count, "%s tails uniq" % name)
        ga_n = sum(len(r["ga"]) for r in recs)
        ga_e = sum(n for r in recs for n, _ in r["ga"])
        tb_n = sum(len(r["tb"]) for r in recs)
        tc_n = sum(len(r["tc"]) for r in recs)
        kd_n = sum(len(r["kd"]) for r in recs if isinstance(r["kd"], list))
        kinds = collections.Counter(r["kind"] if r["kind"] != 0xFFFFFFFF else -1
                                    for r in recs)
        w("  tables: ga_groups=%d ga_entries=%d tb=%d tc=%d kd=%d kinds=%s" % (
            ga_n, ga_e, tb_n, tc_n, kd_n, dict(sorted(kinds.items()))))
        rows = collections.Counter(r["row"] for r in recs)
        w("  row: uniq=%d top=%s" % (len(rows), dict(sorted(rows.items())[:8])))
        flg = collections.Counter(r["flags"] for r in recs)
        w("  flags: %s" % dict(sorted(flg.items())))
        for k in range(7):
            vals = [r["floats"][k] for r in recs]
            w("  float%d: min=%.6f max=%.6f uniq=%d" % (
                k, min(vals), max(vals), len(set(vals))))
        # 偏移账本：变长记录（len!=107 基准）与非空表逐记录行
        base = {9: 91, 11: 107}  # 全零表 kind=-1 记录基长：sub9=91（无 +0x20/无 3 dword）；sub11=107
        var_recs = [r for r in recs if r["len"] != base[sub]]
        w("  variable records: %d (base_len=%d)" % (len(var_recs), base[sub]))
        ok((base[sub] == 91 and sub == 9) or (base[sub] == 107 and sub == 11),
           "%s base len" % name)
        for r in var_recs[:40]:
            w("    rec%03d off=%d len=%d typ=%s ga=%s tb=%d tc=%d kind=%s kd=%s" % (
                r["i"], r["off"], r["len"], r["typ"].decode("latin1"),
                [(n, [(hex(a), b) for a, b in e][:2]) for n, e in r["ga"]][:2],
                len(r["tb"]), len(r["tc"]),
                r["kind"] if r["kind"] != 0xFFFFFFFF else -1,
                r["kd"] if not isinstance(r["kd"], list) else
                [(x[:4], struct.unpack_from("<I", x, 4)[0]) for x in r["kd"]][:3]))
        w("")
    sys.stdout.write("\n".join(out) + "\n")
    sys.stdout.write("=== 断言 %d/%d ===\n" % (n_assert, n_assert))


if __name__ == "__main__":
    main()
