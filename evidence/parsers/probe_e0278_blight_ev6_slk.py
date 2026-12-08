# -*- coding: utf-8 -*-
"""BLIGHT-EV6 全 MPQ 语料检索探针：突破 BLIGHT-EV5 23 件名面界，扫描 E-0130 四 MPQ 覆盖序
下全部文本/表格文件（.slk/.txt/.ini/.j/.ai/.fdf）检索 'Babr'/'Ablr'/'Acrg'（精确＋不区分大小写），
补录 AbilityData.slk row Y181 ('Aabr' 雕像荒芜光环 BuffID1='Babr') 并定谳 'Ablr'/'Acrg' 全语料负结论。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev6_slk.py          # 自检
  python -I evidence/parsers/probe_e0278_blight_ev6_slk.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev6_slk.py --check  # 校验盘面摘要字节一致

零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针；只读盘面语料 MPQ。
"""
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0130_mpq_effective import Arch

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev6-slk.txt")
ROOT = os.path.join("testdata", "WarcraftIIIFrozenThrone")
CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]
EXTS = (b".slk", b".txt", b".ini", b".j", b".ai", b".fdf")
KEYS = [b"Babr", b"Ablr", b"Acrg"]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def parse_slk_rows(data):
    rows, cur = {}, None
    for raw in data.split(b"\n"):
        ln = raw.rstrip(b"\r")
        if not ln.startswith(b"C;"):
            continue
        y = x = val = None
        for p in ln.split(b";")[1:]:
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


def run():
    emit("== BLIGHT-EV6 四 MPQ 全文本/表格语料检索探针（E-0130 覆盖序）==")
    arcs = []
    for label, prio in CHAIN:
        a = Arch(label, prio, os.path.join(ROOT, label))
        arcs.append(a)
        emit(f"archive {label} prio={prio} sha256={a.sha256}")

    candidates = {}
    for a in arcs:
        d, _ = a.read_file(b"(listfile)")
        if d is not None:
            for raw in d.replace(b"\r\n", b"\n").split(b"\n"):
                p = raw.strip()
                if p and p.lower().endswith(EXTS):
                    candidates.setdefault(p.lower(), p)

    by_ext_total = {ext.decode(): 0 for ext in EXTS}
    by_ext_decoded = {ext.decode(): 0 for ext in EXTS}
    exact_hits = {k: [] for k in KEYS}
    ci_other_hits = {k: [] for k in KEYS}
    skipped = []
    ability_data_bytes = None

    for pl in sorted(candidates):
        name = candidates[pl]
        ext = "." + pl.decode("latin-1").rsplit(".", 1)[1]
        by_ext_total[ext] += 1
        got = winner = None
        errs = []
        for a in arcs:
            if a.find_neutral(name) is None:
                continue
            d, e = a.read_file(name)
            if d is not None:
                got, winner = d, a.label
                break
            errs.append(f"{a.label}:{e}")
        if got is None:
            skipped.append((name.decode("latin-1"), errs))
            continue
        by_ext_decoded[ext] += 1
        if pl == b"units\\abilitydata.slk":
            ability_data_bytes = got
        gl = got.lower()
        for k in KEYS:
            cnt = got.count(k)
            if cnt:
                exact_hits[k].append((name.decode("latin-1"), winner, cnt, hashlib.sha256(got).hexdigest()))
            kl = k.lower()
            if kl in gl:
                spellings, idx = set(), 0
                while True:
                    pos = gl.find(kl, idx)
                    if pos < 0:
                        break
                    spellings.add(got[pos : pos + 4].decode("latin-1", errors="replace"))
                    idx = pos + 1
                other = sorted(spellings - {k.decode("ascii")})
                if other:
                    ci_other_hits[k].append((name.decode("latin-1"), winner, other))

    emit(f"扫描界：四 MPQ listfile 去重后 {len(candidates)} 件；解码 {sum(by_ext_decoded.values())} 件；跳过 {len(skipped)} 件")
    emit(f"按扩展名总数：{by_ext_total}")
    emit(f"按扩展名解码：{by_ext_decoded}")
    emit("-- 精确字节命中 --")
    for k in KEYS:
        emit(f"  '{k.decode()}': {len(exact_hits[k])} 档")
        for path, w, cnt, h in exact_hits[k]:
            emit(f"    {path} ({w}) count={cnt} sha256={h}")
    emit("-- 不区分大小写异形命中 --")
    for k in KEYS:
        emit(f"  '{k.decode()}' ci-other: {len(ci_other_hits[k])} 档 -> {ci_other_hits[k]}")
    emit("-- 跳过件明细（EXPLODE_DELEGATED，均非 .slk/.txt/.j/.ai） --")
    for path, errs in skipped:
        emit(f"  {path}: {errs}")

    # Parse AbilityData.slk row Y181
    y181 = {}
    if ability_data_bytes is not None:
        rows = parse_slk_rows(ability_data_bytes)
        hdr = rows.get(1, {})
        y181 = rows.get(181, {})
        emit("-- Units\\AbilityData.slk row Y181（'Babr' 第四命中：雕像荒芜光环引用） --")
        for x in (1, 2, 3, 4, 5, 6, 7, 8, 33):
            col = hdr.get(x, b"?").decode("latin-1")
            val = y181.get(x, b"").decode("latin-1")
            emit(f"  X{x} ({col}) = {val!r}")

    check("S0 四档开启（War3Patch/War3xLocal/War3x/war3）", len(arcs) == 4)
    check("S1 全语料 534 件去重、解码 521 件、13 件跳过均为 EXPLODE_DELEGATED（.fdf/.ini）",
          len(candidates) == 534 and sum(by_ext_decoded.values()) == 521 and len(skipped) == 13
          and all(e == ["War3xLocal.mpq:EXPLODE_DELEGATED"] or e == ["war3.mpq:EXPLODE_DELEGATED"]
                  for _, e in skipped))
    check("S2 全部 .slk/.txt/.j/.ai 100% 解码零跳过",
          all(by_ext_total[e] == by_ext_decoded[e] for e in (".slk", ".txt", ".j", ".ai")))
    check("S3 阳性对照 'Babr' 精确命中 4 档（含 Units\\AbilityData.slk）",
          [x[0] for x in exact_hits[b"Babr"]] == [
              "Units\\AbilityBuffData.slk",
              "Units\\AbilityData.slk",
              "Units\\UndeadAbilityFunc.txt",
              "Units\\UndeadAbilityStrings.txt",
          ])
    check("S4 Units\\AbilityData.slk Y181＝alias/code 'Aabr' ('Aura - Regeneration (Statue)') BuffID1='Babr'",
          y181.get(1) == b"Aabr" and y181.get(2) == b"Aabr"
          and y181.get(3) == b"Aura - Regeneration (Statue)" and y181.get(33) == b"Babr")
    check("S5 'Ablr' 全语料 521 档精确 0 命中且不区分大小写 0 命中（引擎内建类 CAbilityBlightRegen）",
          len(exact_hits[b"Ablr"]) == 0 and len(ci_other_hits[b"Ablr"]) == 0)
    check("S6 'Acrg' 全语料 521 档精确 0 命中（异形仅 3 档 'ACrg' 火焰雨＝不同 4CC；引擎内建类 CAbilityCargo）",
          len(exact_hits[b"Acrg"]) == 0
          and [x[0] for x in ci_other_hits[b"Acrg"]] == [
              "Units\\AbilityData.slk",
              "Units\\NeutralAbilityFunc.txt",
              "Units\\NeutralAbilityStrings.txt",
          ]
          and all(x[2] == ["ACrg"] for x in ci_other_hits[b"Acrg"]))

    emit(f"\n-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    os.chdir(root)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        out = os.path.join(root, SUMMARY_REL)
        with open(out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {out} ({len(text.encode('utf-8'))} B) sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()}")
    elif "--check" in sys.argv:
        out = os.path.join(root, SUMMARY_REL)
        disk = open(out, "r", encoding="utf-8", newline="\n").read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B) sha256={hashlib.sha256(disk.encode('utf-8')).hexdigest()}")
        sys.exit(0 if same else 2)
    else:
        print(f"dry-run rc={rc} checks={len(CHECKS)} pass={sum(1 for _, ok in CHECKS if ok)} fail={sum(1 for _, ok in CHECKS if not ok)}")
        for n, ok in CHECKS:
            if not ok:
                print("  FAIL:", n)
    sys.exit(rc)
