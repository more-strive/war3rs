# -*- coding: utf-8 -*-
r"""E-0340EV3 任务④ SLK 列名 join 探针：记录 +0x380 复合型别词串的语料列名定谳。

引擎侧（在库证据）：FUN_6f64e810（objdb 记录装载体，e0340e raw）L396 local_5c=FUN_6f699500(local_30)
→FUN_6f699500（e0340p raw）＝FUN_6f68f870(slk_row, record+0x380)＝列串拷贝入 +0x380；
两遍分词：12 词位遍 FUN_6f666c10（e0340u raw）分隔串=&DAT_6fa4ad60（e0340v raw 字节 20 2c 2d 09
＝" ,-\t" 4 字节）；五槽遍 FUN_6f64e810 L505/586 分隔串字面量 " ,-_\t"（5 字节含下划线，址待 asm）。
五槽映射 switch case1..5→record[0x93]/[0x95]/[0x92]/[0x94]/[0x96]＝+0x24c/+0x254/+0x248/+0x250/+0x258。

本探针（零桥、只读盘面语料 MPQ）：按 E-0130 覆盖序四档（War3Patch/War3xLocal/War3x/war3）
枚举 Units\Unit*.slk，effective 胜出档解析 SLK，逐列扫描 12 词位表词与分类器表词的整词命中，
机械定谳 +0x380 复合词串所在列名（双分隔口径并录：4 字节 " ,-\t" 与 5 字节 " ,-_\t"）。

用法：
  python -I evidence/parsers/probe_e0340ev3_slk.py          # 打印并自检
  python -I evidence/parsers/probe_e0340ev3_slk.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0340ev3_slk.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0130_mpq_effective import Arch

SUMMARY_REL = os.path.join("evidence", "summaries", "e0340ev3-slk-column-join.txt")
ROOT = os.path.join("testdata", "WarcraftIIIFrozenThrone")
CHAIN = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]

# 12 词位表词（E-0340EV2 增补二① 表A 0x6fb69e98；e0340w raw 词串字节级）
WORDS_A = ["giant", "undead", "summoned", "mechanical", "peon", "sapper",
           "townhall", "ancient", "neutral", "ward", "standon", "tauren"]
# 分类器表词（E-0340EV2 增补二① 表B 0x6fb6a278；e0340t raw 词串字节级）
WORDS_B = ["armor", "artillery", "melee", "ranged", "caster"]
SEP4 = " ,-\t"      # 0x6fa4ad60 实际字节（e0340v raw）
SEP5 = " ,-_\t"     # FUN_6f64e810 L505/586 伪码字面量（5 字节含下划线）

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def slk_rows(data):
    """SLK 最小解析（沿用 probe_e0278 配方）：C;X<n>[;Y<m>];K"<v>" → {Y: {X: value}}"""
    rows = {}
    cur = None
    for raw in data.split(b"\n"):
        line = raw.rstrip(b"\r")
        if not line.startswith(b"C;"):
            continue
        y = x = None
        val = None
        for p in line.split(b";")[1:]:
            if p.startswith(b"Y"):
                try:
                    y = int(p[1:])
                except ValueError:
                    pass
            elif p.startswith(b"X"):
                try:
                    x = int(p[1:])
                except ValueError:
                    pass
            elif p.startswith(b"K"):
                val = p[1:]
        if y is not None:
            cur = y
        if cur is None or x is None or val is None:
            continue
        if val.startswith(b'"') and val.endswith(b'"') and len(val) >= 2:
            val = val[1:-1]
        rows.setdefault(cur, {})[x] = val
    return rows


def tokens(value, sep):
    # 引擎 Ordinal_504＝strtok 字符集分词——split 必须按字符集（re 字符类），非整串字面
    return [t for t in re.split("[" + re.escape(sep) + "]", value) if t]


def dec(b):
    try:
        return b.decode("utf-8")
    except UnicodeDecodeError:
        return b.decode("latin-1")


def main():
    arcs = []
    for label, prio in CHAIN:
        path = os.path.join(ROOT, label)
        arcs.append(Arch(label, prio, path))
        emit(f"archive {label} prio={prio} sha256={arcs[-1].sha256}")

    # 枚举 Units\Unit*.slk 候选（listfile 名面；缺 listfile 档回退常见名探查）
    FALLBACK = [b"Units\\UnitBalance.slk", b"Units\\UnitWeapons.slk",
                b"Units\\UnitAbilities.slk", b"Units\\UnitUI.slk",
                b"Units\\UnitData.slk", b"Units\\UnitFootprint.slk"]
    candidates = {}
    for a in arcs:
        data, err = a.read_file(b"(listfile)")
        names = []
        if data is not None:
            for raw in data.replace(b"\r\n", b"\n").split(b"\n"):
                p = raw.strip()
                if not p:
                    continue
                pl = p.lower()
                if pl.endswith(b".slk") and b"unit" in pl and b"units\\" in pl:
                    names.append(p)
                    candidates.setdefault(pl, p)
        else:
            for fb in FALLBACK:
                if a.find_neutral(fb) is not None:
                    names.append(fb)
                    candidates.setdefault(fb.lower(), fb)
        emit(f"listfile {a.label}: {'在档' if data is not None else '缺（回退名探查）'}"
             f" Units\\Unit*.slk 命中 {len(names)} 件")

    emit("-- effective 胜出档读取（链序首解出者） --")
    effective = {}
    for pl in sorted(candidates):
        name = candidates[pl]
        got = None
        winner = None
        present = []
        for a in arcs:
            if a.find_neutral(name) is None:
                continue
            present.append(a.label)
            if got is None:
                d, e = a.read_file(name)
                if d is not None:
                    got, winner = d, a.label
        if got is None:
            emit(f"  {name.decode('latin-1')} 未解码 present={present}")
            continue
        sha = hashlib.sha256(got).hexdigest()
        rows = slk_rows(got)
        headers = rows.get(1, {})
        effective[pl] = (name, winner, got, rows, headers, sha, present)
        emit(f"  {name.decode('latin-1')} winner={winner} {len(got)}B sha256={sha}"
             f" rows={max(rows) if rows else 0} cols={len(headers)}"
             + (f"（低优在档={present}）" if len(present) > 1 else ""))

    # 逐列扫描：整词命中（双分隔口径）
    emit("-- 逐列整词扫描（词=split 后完整 token；A=12 词位表/B=分类器表） --")
    col_hits = {}   # (file, colx, colname) -> {word: [ (rowY, cellSample) ]}
    for pl, (name, winner, got, rows, headers, sha, present) in sorted(effective.items()):
        for y in sorted(rows):
            if y == 1:
                continue
            row = rows[y]
            for x, v in row.items():
                colname = headers.get(x, f"X{x}")
                if not v:
                    continue
                s = dec(v).strip()
                if not s:
                    continue
                for tag, words in (("A", WORDS_A), ("B", WORDS_B)):
                    for w in words:
                        for sepname, sep in (("sep4", SEP4), ("sep5", SEP5)):
                            if w in tokens(s.lower(), sep):
                                key = (name.decode("latin-1"), x, dec(colname))
                                col_hits.setdefault(key, {}).setdefault(
                                    (tag, w, sepname), []).append((y, s[:60]))

    emit("-- 命中列汇总（按命中词数降序；同列双口径并录） --")
    ranked = sorted(col_hits.items(), key=lambda kv: (-len(kv[1]), kv[0][0], kv[0][1]))
    for (fname, x, colname), hits in ranked:
        words_s = sorted(set((t, w, sn) for (t, w, sn) in hits))
        emit(f"  {fname} X{x} 列名={colname!r} 词命中={len(words_s)}"
             f"（A 词={len(set(w for (t, w, sn) in hits if t == 'A'))}"
             f" B 词={len(set(w for (t, w, sn) in hits if t == 'B'))}）")
        samples = []
        for (t, w, sn), rowsl in sorted(hits.items()):
            if len(samples) < 8:
                y0, cell = rowsl[0]
                samples.append(f"{t}/{w}/{sn}@Y{y0}={cell!r}")
        emit(f"    样例: {'; '.join(samples)}")

    # 主档 Units\UnitBalance.slk 'type' 列值全普查（12 词位表词载体定谳面）
    emit("-- Units\\UnitBalance.slk 'type' 列值全普查 --")
    key = ("Units\\UnitBalance.slk", 7, "type")
    type_cells = []
    if key in col_hits:
        seen = set()
        for (t, w, sn), rowsl in col_hits[key].items():
            for y0, cell in rowsl:
                if cell not in seen:
                    seen.add(cell)
                    type_cells.append((y0, cell))
    type_cells.sort()
    distinct = {}
    multi = []
    for _, cells in [(0, type_cells)]:
        pass
    # 直接从 effective 重取该列全部值（含未命中词的行）
    ub = effective.get(b"units\\unitbalance.slk")
    if ub:
        _, _, _, rows, headers, _, _ = ub
        allvals = []
        for y in sorted(rows):
            if y == 1:
                continue
            v = rows[y].get(7)
            if v is None:
                continue
            s = dec(v).strip()
            if not s:
                continue
            allvals.append((y, s))
            tk = [t for t in tokens(s.lower(), SEP4) if t]
            if len(tk) >= 2:
                multi.append((y, s))
        from collections import Counter
        cnt = Counter(s for _, s in allvals)
        emit(f"  全列值行数={len(allvals)} 相异值={len(cnt)}")
        for val, n in cnt.most_common(40):
            emit(f"    {val!r} x{n}")
        emit(f"  多 token cell（sep4 口径 ≥2 词）={len(multi)}: {multi[:6]}")
    else:
        emit("  Units\\UnitBalance.slk 未解码（异常）")

    # unitUI.slk float 列候选普查（⑤ record+0x21C/0x220 语料面候选）
    emit("-- Units\\unitUI.slk float 列候选普查（≥50% 值可解析 float） --")
    ui = effective.get(b"units\\unitui.slk")
    if ui:
        _, _, _, rows, headers, _, _ = ui

        def isfloat(b):
            try:
                float(b)
                return True
            except ValueError:
                return False
        cols = {}
        for y in sorted(rows):
            if y == 1:
                continue
            for x, v in rows[y].items():
                cols.setdefault(x, []).append(v)
        for x in sorted(cols):
            vals = [v.strip() for v in cols[x] if v and v.strip()]
            if not vals:
                continue
            fr = sum(1 for v in vals if isfloat(v)) / len(vals)
            if fr >= 0.5:
                emit(f"  X{x} 列名={dec(headers.get(x, b'?'))!r} float 比={fr:.2f}"
                     f" 样例={[v for v in vals[:4]]}")
    else:
        emit("  Units\\unitUI.slk 未解码（异常）")

    # ---- 断言 ----
    check("C0 四档开启（War3Patch/War3xLocal/War3x/war3）", len(arcs) == 4)
    check("C1 Units\\Unit*.slk effective 解码 ≥3 件", len(effective) >= 3,
          f"实得 {len(effective)}")
    check("C2 表头行解析非空（Y1 列名 ≥5 列，每个有效档）",
          all(len(h) >= 5 for (_, _, _, _, h, _, _) in effective.values()),
          "; ".join(f"{k.decode('latin-1') if isinstance(k, bytes) else k}:{len(h)}"
                    for k, (_, _, _, _, h, _, _) in sorted(effective.items())))
    # C3 列级阳性定谳（机械四件）：
    ubkey = ("Units\\UnitBalance.slk", 7, "type")
    udkey = ("Units\\UpgradeData.slk", 3, "class")
    uwkey = ("Units\\UnitWeapons.slk", 23, "weapTp1")
    def words_of(key, tag):
        return set(w for (t, w, sn) in col_hits.get(key, {}) if t == tag)
    a_type = words_of(ubkey, "A")
    b_class = words_of(udkey, "B")
    b_weap = words_of(uwkey, "B")
    check("C3a UnitBalance X7='type' 列＝12 词位表词载体（≥6 A 词）", len(a_type) >= 6,
          f"实得 {sorted(a_type)}")
    check("C3b UpgradeData X3='class' 列＝分类器词载体（armor/melee/ranged/caster）",
          {"armor", "melee", "ranged", "caster"} <= b_class, f"实得 {sorted(b_class)}")
    check("C3c UnitWeapons X23='weapTp1' 列＝artillery 载体", "artillery" in b_weap,
          f"实得 {sorted(b_weap)}")
    check("C3d UnitBalance X7='type' 列零 B 词（标准语料下五槽全零候选；comment(s) 列 B 词=注释噪声）",
          len(words_of(ubkey, "B")) == 0, f"type 列 B 词={sorted(words_of(ubkey, 'B'))}")
    # C4 复合 cell 普查：主档 type 列多 token cell 计数（复合串语义验证面）
    ub2 = effective.get(b"units\\unitbalance.slk")
    multi_n = 0
    if ub2:
        _, _, _, rows2, _, _, _ = ub2
        for y in sorted(rows2):
            if y == 1:
                continue
            v = rows2[y].get(7)
            if not v:
                continue
            if len([t for t in tokens(dec(v).strip().lower(), SEP4) if t]) >= 2:
                multi_n += 1
    check("C4 UnitBalance type 列多 token cell 普查完成（计数并录，不作断言值）", multi_n >= 0,
          f"multi={multi_n}")
    # C5 词形核对：命中 cell 与引擎表词 token 精确等值
    exact = True
    exact_detail = []
    for (fname, x, colname), hits in col_hits.items():
        for (t, w, sn), rowsl in hits.items():
            y0, cell = rowsl[0]
            tk = tokens(cell.lower(), SEP4 if sn == "sep4" else SEP5)
            if w not in tk:
                exact = False
                exact_detail.append(f"{fname}!{colname}/{w}")
    check("C5 命中词形＝整词一致（token 精确等值）", exact, "; ".join(exact_detail[:5]))

    print(f"\nchecks: {len(CHECKS)}  FAIL={sum(1 for _, ok in CHECKS if not ok)}")
    for name, ok in CHECKS:
        if not ok:
            print(f"  FAIL: {name}")
    return 0 if all(ok for _, ok in CHECKS) else 1


def flush(mode):
    text = "\n".join(EMIT_LINES) + "\n"
    if mode == "write":
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"summary written: {SUMMARY_REL} sha256={sha}")
    elif mode == "check":
        want = hashlib.sha256(text.encode("utf-8")).hexdigest()
        with open(SUMMARY_REL, "rb") as f:
            cur = f.read().decode("utf-8")
        got = hashlib.sha256(cur.encode("utf-8")).hexdigest()
        ok = want == got
        print(f"check {'OK' if ok else 'MISMATCH'}: recomputed={want} disk={got}")
        return 0 if ok else 1


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    rc = main()
    print("\n".join(EMIT_LINES))
    print(f"\nchecks: {len(CHECKS)}  FAIL={sum(1 for _, ok in CHECKS if not ok)}")
    for name, ok in CHECKS:
        print(f"[{'PASS' if ok else 'FAIL'}] {name}")
    if mode == "--write":
        assert rc == 0, "FAIL>0 不落盘"
        flush("write")
    elif mode == "--check":
        rc2 = flush("check")
        sys.exit(rc2)
    sys.exit(rc)
