# -*- coding: utf-8 -*-
"""BLIGHT-EV5 SLK 语义名探针：键三件 'Babr'/'Ablr'/'Acrg'（E-0278 增补 BLIGHT-EV4 L1 登记沿留）
在 E-0130 覆盖序四 MPQ 语料（War3Patch/War3xLocal/War3x/war3）的 Ability/Buff 名面文件
（SLK row 键＋TXT 字节检索）逐件定谳；'ACrg' 大小写变体作语境注记。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev5_slk.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev5_slk.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev5_slk.py --check  # 校验盘面摘要字节一致

零 REA 行为码、零 crates/ 触碰、零 War3.exe 启动或 attach；只读盘面语料 MPQ。
"""
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0130_mpq_effective import Arch

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev5-slk.txt")
ROOT = os.path.join("testdata", "WarcraftIIIFrozenThrone")
CHAIN = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
KEYS = [b"Babr", b"Ablr", b"Acrg"]
KEY_NAMES = {b"Babr": "'Babr' 0x42616272", b"Ablr": "'Ablr' 0x41626c72", b"Acrg": "'Acrg' 0x41637267"}
VARIANT = b"ACrg"  # 大小写变体语境注记（≠引擎键 0x41637267）
FALLBACK = [b"UI\\AbilityData.slk", b"UI\\AbilityBuffData.slk", b"UI\\WorldEditStrings.txt"]
BUFF_SLK = b"Units\\AbilityBuffData.slk"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def slk_rows(data):
    """SLK 文法最小解析：C;X<n>[;Y<m>];K"<v>" 行 → {Y: {X: value}}；同 row 后续 cell 省略 Y
    （沿用当前行）；K 无引号数值原样。"""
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


def cells_line(row, cap=14):
    return " ".join(f"X{x}={v.decode('latin-1')}" for x, v in list(sorted(row.items()))[:cap])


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

    # 每档 listfile 是否在档＋Ability/Buff 名面文件清单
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
                if pl.endswith(b".slk") or pl.endswith(b".txt"):
                    if b"ability" in pl or b"buff" in pl or b"worldeditstrings" in pl:
                        names.append(p)
                        candidates.setdefault(pl, p)
        else:
            for fb in FALLBACK:
                if a.find_neutral(fb) is not None:
                    names.append(fb)
                    candidates.setdefault(fb.lower(), fb)
        emit(f"listfile {a.label}: {'在档' if data is not None else '缺（回退候选名探查）'}"
             f" 名面命中 {len(names)} 件")
        for n in sorted(names):
            emit(f"  {n.decode('latin-1')}")

    # effective 胜出档读取＋键检索
    hits = {k: [] for k in KEYS}
    vhit = []
    headers = {}
    errors = []
    scanned = 0
    emit("-- effective 读取与键检索（SLK row 键 X1＋TXT 字节检索；键大小写敏感 4CC） --")
    for pl in sorted(candidates):
        name = candidates[pl]
        got = None
        winner = None
        errs = []
        present = []
        for a in arcs:
            if a.find_neutral(name) is None:
                continue
            present.append(a.label)
            if got is None:
                d, e = a.read_file(name)
                if d is not None:
                    got, winner = d, a.label
                elif e is not None:
                    errs.append(f"{a.label}:{e}")
        scanned += 1
        if got is None:
            errors.append((name.decode("latin-1"), winner, errs or present))
            emit(f"  {name.decode('latin-1')}  winner={winner} 未解码 err={errs or present}")
            continue
        sha = hashlib.sha256(got).hexdigest()
        emit(f"  {name.decode('latin-1')}  winner={winner} {len(got)}B sha256={sha}"
             + (f"（低优在档={present}）" if len(present) > 1 else ""))
        if pl.endswith(b".slk"):
            rows = slk_rows(got)
            if name == BUFF_SLK:
                headers[name.decode("latin-1")] = rows.get(1, {})
            if pl.endswith(b"abilitydata.slk") and b"units\\" in pl:
                headers[name.decode("latin-1")] = rows.get(1, {})
            for y in sorted(rows):
                v = rows[y].get(1)
                if v in KEYS:
                    hits[v].append((name.decode("latin-1"), winner, y, rows[y]))
                if v == VARIANT:
                    vhit.append((name.decode("latin-1"), winner, y, rows[y]))
        else:
            for k in KEYS + [VARIANT]:
                if k in got:
                    all_lines = got.split(b"\n")
                    blocks = []
                    for idx, ln in enumerate(all_lines):
                        if k in ln:
                            blocks.append([x.rstrip(b"\r") for x in all_lines[idx:idx + 6]])
                    tgt = hits[k] if k in KEYS else None
                    for ctx in blocks[:2]:
                        item = (name.decode("latin-1"), winner, None, ctx)
                        if tgt is not None:
                            tgt.append(item)
                        else:
                            vhit.append(item)

    emit("-- SLK 表头列名（Y1 行） --")
    for k in sorted(headers):
        emit(f"  {k}: {cells_line(headers[k])}")

    emit("-- 键三件定谳 --")
    for k in KEYS:
        hs = hits[k]
        emit(f"  {KEY_NAMES[k]}：{len(hs)} 命中")
        for path, winner, y, payload in hs:
            if y is not None:
                emit(f"    {path}（{winner}）row Y{y}: {cells_line(payload)}")
            else:
                for ln in payload:
                    emit(f"    {path}（{winner}）行: {dec(ln)[:200]}")

    emit("-- 'ACrg' 大小写变体语境注记（≠引擎键 'Acrg' 0x41637267） --")
    for path, winner, y, payload in vhit:
        if y is not None:
            emit(f"  {path}（{winner}）row Y{y}: {cells_line(payload)}")
        else:
            for ln in payload:
                emit(f"  {path}（{winner}）行: {dec(ln)[:200]}")

    emit("-- 错误/覆盖面 --")
    for path, winner, errs in errors:
        emit(f"  未解码 {path} winner={winner} err={errs}")
    if not errors:
        emit("  全部候选件解码成功")
    emit(f"扫描件数={scanned}（effective 胜出读取；名面=路径含 ability|buff|worldeditstrings 的 .slk/.txt）")

    # ---- 断言 ----
    check("C0 四档开启（War3Patch/War3xLocal/War3x/war3）", len(arcs) == 4)
    check("C1 全部候选件解码成功（err 类=零）", not errors)
    babr_slk = [h for h in hits[b"Babr"] if h[2] is not None]
    babr_txt = [h for h in hits[b"Babr"] if h[2] is None]
    check("C2 阳性对照 'Babr' 命中＝SLK row 1＋TXT 2（检索通道有效）",
          len(babr_slk) == 1 and len(babr_txt) == 2,
          f"SLK={[(h[0], h[2]) for h in babr_slk]} TXT={[(h[0]) for h in babr_txt]}")
    if babr_slk:
        row = babr_slk[0][3]
        check("C3 'Babr' AbilityBuffData row＝alias=Babr/code=Babr/comments='AuraBlightRegen        '/"
              "sort=unit/race=undead（荒芜光环 buff）",
              row.get(1) == b"Babr" and row.get(2) == b"Babr"
              and row.get(3) == b"AuraBlightRegen        " and row.get(7) == b"unit"
              and row.get(8) == b"undead", cells_line(row))
    if babr_txt:
        tip = None
        for path, winner, _, lines in babr_txt:
            if path.endswith("UndeadAbilityStrings.txt"):
                seen_key_line = False
                for ln in lines:
                    if ln == b"[Babr]":
                        seen_key_line = True
                    elif seen_key_line and ln.startswith(b"Bufftip="):
                        tip = dec(ln[len(b"Bufftip="):])
        check("C4 'Babr' UndeadAbilityStrings Bufftip=荒芜光环（UTF-8 原文）", tip == "荒芜光环",
              f"tip={tip!r}")
    check("C5 'Ablr' 名面零命中（负结论带界＝全部 effective 名面件）", len(hits[b"Ablr"]) == 0)
    check("C6 'Acrg' 名面零命中（负结论带界＝全部 effective 名面件）", len(hits[b"Acrg"]) == 0)
    check("C7 变体 'ACrg' AbilityData row 在档（语境注记；code=ANrf 'Rain of Fire (creep,greater)'）",
          len([v for v in vhit if v[2] is not None]) >= 1
          and any(v[3].get(2) == b"ANrf" for v in vhit if v[2] is not None),
          cells_line(next((v[3] for v in vhit if v[2] is not None), {}), 6))
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    rc = main()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        path = os.path.join(root, SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {path} ({len(text.encode('utf-8'))} B)")
    elif "--check" in sys.argv:
        path = os.path.join(root, SUMMARY_REL)
        with open(path, "r", encoding="utf-8", newline="") as fh:
            disk = fh.read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B on disk)")
        sys.exit(0 if same else 2)
    else:
        dbg = os.path.join(root, ".local", "probe_ev5_slk_out.txt")
        with open(dbg, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"debug dump: {dbg} ({len(text.encode('utf-8'))} B)")
    sys.exit(rc)
