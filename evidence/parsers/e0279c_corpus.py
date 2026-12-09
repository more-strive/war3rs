# -*- coding: utf-8 -*-
"""E-0279c 语料段（AUDIO-EV3）：真档联查——AnimLookups／Splats 三表／war3skins.txt／SoundInfo 表族标签落点／
spawn 目标模型 EVTS。全部读 testdata 安装档（War3.mpq→War3x.mpq→War3Patch.mpq 覆盖序），不触运行期。
"""
import os
import re
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_e0130_mpq_effective import Arch  # noqa: E402
from probe_e0279b_sndx_deathchain import evt_names, slk_rows, unq  # noqa: E402

GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
ARCHS = None


def archs():
    global ARCHS
    if ARCHS is None:
        ARCHS = [Arch(a, k, os.path.join(GAME, a))
                 for a, k in (("War3.mpq", 0), ("War3x.mpq", 1), ("War3Patch.mpq", 8))]
    return ARCHS


def read(name):
    for a in archs()[::-1]:
        data, _e = a.read_file(name)
        if data is not None:
            return data
    return None


def slk_table(name):
    data = read(name)
    if data is None:
        return None
    rows = slk_rows(data)
    hdr_row = 1 if 1 in rows else 0
    hdr = {int(k): unq(v) for k, v in rows[hdr_row].items()}
    recs = []
    for y in rows:
        if y == hdr_row:
            continue
        r = rows[y]
        recs.append({n: unq(r.get(cx, "")) for cx, n in hdr.items()})
    return hdr, recs


def s_corpus(check, w):
    # AnimLookups
    hdr, recs = slk_table(b"UI\\SoundInfo\\AnimLookups.slk")
    codes = {}
    dup = []
    for r in recs:
        k = r.get("AnimSoundEvent", "")
        if not k:
            continue
        if k in codes:
            dup.append(k)
        codes[k] = r.get("SoundLabel", "")
    labels = set(codes.values())
    check("c:animlookups-shape", len(recs) == 613 and len(codes) == 612 and dup == ["ALSD"] and
          hdr.get(2) == "SoundLabel" and hdr.get(1) == "AnimSoundEvent", "%d/%d/%s" % (len(recs), len(codes), dup))
    first = Counter(c[0] for c in codes)
    check("c:animlookups-first-letters", sorted(first) == ["A", "D", "F", "G", "K", "M", "S"] and
          [first[k] for k in "ADFGKMS"] == [218, 220, 8, 1, 58, 98, 9], str(sorted(first.items())))
    pins = [("AWBS", "BigWaterStep"), ("AWST", "WaterStep"), ("AGMT", "GlueScreenMeteorLaunch"),
            ("DPES", "PeasantDeath"), ("DCEN", "CentaurDeath"), ("MDCL", "DeathCoilMissile"),
            ("ALSD", "LavaSpawnSplit")]
    check("c:animlookups-pins", all(codes.get(k) == v for k, v in pins),
          str([(k, codes.get(k)) for k, _ in pins]))

    # SoundInfo 表族标签落点
    tables = {}
    for t in ("UnitAckSounds", "UnitCombatSounds", "UISounds", "AmbienceSounds", "AnimSounds", "AbilitySounds"):
        tt = slk_table(("UI\\SoundInfo\\%s.slk" % t).encode())
        if tt is None:
            check("c:table-%s-present" % t, False, "missing")
            continue
        _h, rr = tt
        names = set()
        for r in rr:
            for k in ("SoundName", "SoundLabel", "ID"):
                if r.get(k):
                    names.add(r[k])
        tables[t] = names
    check("c:six-tables-present", len(tables) == 6, str(sorted(tables)))
    all_labels = set().union(*tables.values())
    where = {}
    missing = []
    for c, lab in codes.items():
        hit = [t for t, s in tables.items() if lab in s]
        if hit:
            where[lab] = hit[0]
        else:
            missing.append(lab)
    check("c:labels-resolve-590", len(where) == 590 and sorted(missing) == [
        "AntiMagicshell", "BlackStagFemaleDeath", "IceTrollDeath", "KoboldShovelerDeath",
        "SpiritOfVengeanceDeath", "VengeanceDeath"], "%d %s" % (len(where), sorted(missing)))
    in_anim = sum(1 for lab in where.values() if lab == "AnimSounds")
    check("c:labels-in-animsounds-590", in_anim == 590, str(in_anim))

    # Splats 三表
    hdr2, recs2 = slk_table(b"Splats\\SplatData.slk")
    snd = Counter(r.get("Sound", "") for r in recs2)
    withsnd = sorted(r["Name"] for r in recs2 if r.get("Sound", "") not in ("NULL", "", "INIT"))
    check("c:splatdata", len(recs2) == 141 and dict(snd) == {"NULL": 114, "AWBS": 13, "AWST": 13, "INIT": 1} and
          all(n.startswith("W") for n in withsnd) and len(withsnd) == 26,
          "%d %s %s" % (len(recs2), dict(snd), withsnd[:6]))
    hdr3, recs3 = slk_table(b"Splats\\UberSplatData.slk")
    snd3 = Counter(r.get("Sound", "") for r in recs3)
    check("c:ubersplatdata", len(recs3) == 53 and dict(snd3) == {"NULL": 52, "INIT": 1}, "%d %s" % (len(recs3), dict(snd3)))
    hdr4, recs4 = slk_table(b"Splats\\SpawnData.slk")
    snd4 = {r.get("Sound", "?") for r in recs4}
    named = [r for r in recs4 if r.get("Name") and r["Name"] != "INIT"]
    check("c:spawndata", len(recs4) == 97 and len(named) == 96 and snd4 == {"?"} and
          "Model" in hdr4.values() and "Sound" not in hdr4.values(), "%d %d %s" % (len(recs4), len(named), sorted(snd4)))
    spawn_pins = [r for r in recs4 if r.get("Name") in ("HBP0", "HBS0", "UEGG")]
    check("c:spawndata-models", any(r["Name"] == "HBS0" and "HumanBloodSmall0" in r.get("Model", "") for r in spawn_pins) and
          any(r["Name"] == "HBP0" and "HumanBloodPeasant" in r.get("Model", "") for r in spawn_pins))

    # spawn 目标模型 EVTS（第二站语料到达面）
    names = set()
    for a in archs():
        lf, _e = a.read_file(b"(listfile)")
        if lf:
            names.update(ln.strip() for ln in lf.decode("latin-1").splitlines() if ln.strip())
    low = {n.lower(): n for n in names if n.lower().endswith(".mdx")}
    resolved = with_ev = with_snd = 0
    snd_events = Counter()
    snd_models = []
    for r in named:
        m = r.get("Model", "").lower()
        if m.endswith(".mdl"):
            m = m[:-4] + ".mdx"
        if m not in low:
            continue
        data = read(low[m].encode("latin-1"))
        if data is None:
            continue
        resolved += 1
        ev = evt_names(data)
        if ev:
            with_ev += 1
        sx = [e for e in ev if e[:4].upper() == "SNDX"]
        if sx:
            with_snd += 1
            snd_models.append(m)
            for e in sx:
                snd_events[e[4:].upper()] += 1
    check("c:spawn-models", resolved == 74 and with_ev == 16 and with_snd == 13 and
          sorted(snd_events) == ["AEID", "AEIM", "AENA", "AFSH", "AGMT", "DELB", "DHLB", "DNBL", "DUDS", "DULB"] and
          sum(snd_events.values()) == 14, "%d/%d/%d %s" % (resolved, with_ev, with_snd, sorted(snd_events)))
    check("c:spawn-code-resolve", codes.get("DUDS") is not None and all(codes.get(e) for e in snd_events),
          str({e: codes.get(e) for e in sorted(snd_events)}))

    # war3skins.txt（CustomSkin 域文档族）
    skins = read(b"UI\\war3skins.txt")
    check("c:war3skins-present", skins is not None and len(skins) == 43953, str(None if skins is None else len(skins)))
    if skins:
        text = skins.decode("latin-1")
        rc = [ln.strip() for ln in text.splitlines() if ln.strip().lower().startswith("researchcomplete=")]
        pb = [ln.strip() for ln in text.splitlines() if ln.strip().lower().startswith("placebuilding=")]
        check("c:war3skins-alert-keys", sorted(rc) == ["ResearchComplete=ResearchCompleteGeneric",
                                                       "ResearchComplete=ResearchCompleteHuman",
                                                       "ResearchComplete=ResearchCompleteNightElf",
                                                       "ResearchComplete=ResearchCompleteOrc",
                                                       "ResearchComplete=ResearchCompleteUndead"] and
              pb == ["PlaceBuilding=PlaceBuildingDefault"], "%s | %s" % (rc, pb))

    # 标签在 SoundInfo 族的具体落点（警报族/贴花族）
    check("c:alert-labels-in-uisounds",
          all(l in tables["UISounds"] for l in
              ("ResearchCompleteGeneric", "ResearchCompleteHuman", "ResearchCompleteOrc",
               "ResearchCompleteNightElf", "ResearchCompleteUndead", "PlaceBuildingDefault",
               "ResearchCompleteNaga")))
    check("c:waterstep-in-animsounds", "BigWaterStep" in tables["AnimSounds"] and "WaterStep" in tables["AnimSounds"])

    w("语料（真档覆盖序 War3.mpq→War3x.mpq→War3Patch.mpq）：")
    w("  AnimLookups.slk 613 行/612 码/重复码 ALSD（末行 LavaSpawnSplit 胜）；码首字母分布 A218/D220/F8/G1/K58/M98/S9")
    w("  612 码的标签→SoundInfo 表族落点：命中码 606 覆盖 590 独立标签（全落 AnimSounds）；6 码标签不在任何表＝AntiMagicshell/BlackStagFemaleDeath/IceTrollDeath/KoboldShovelerDeath/SpiritOfVengeanceDeath/VengeanceDeath（播放时按名直查池语料域）")
    w("  Splats\\SplatData.slk 141 行 Sound 列 {NULL 114, AWBS 13, AWST 13, INIT 1}——带音 26 条全 W* 水面足迹族；UberSplatData 53 行全 NULL；SpawnData 97 行 {Name,Model} 无 Sound 列（HBS0→HumanBloodSmall0.mdl 等）")
    w("  spawn 目标模型：96 名 74 解析到 .mdx、16 带 EVTS、13 带 SNDX（13 事件对象：DUDS/AEIM/AEID/AENA/AFSH/AGMT/DELB/DHLB/DNBL/DULB）＝第二站语料到达面")
    w("  UI\\war3skins.txt（CustomSkin 域文档族）：ResearchComplete→{Generic,Human,NightElf,Orc,Undead}、PlaceBuilding→Default（无 Naga 档）——警报标签=皮肤键版本化名")
    w("  落点：BigWaterStep/WaterStep 在 AnimSounds；ResearchComplete*×5/PlaceBuildingDefault 在 UISounds（无 Naga 档）")
    return {"labels_missing": missing}
