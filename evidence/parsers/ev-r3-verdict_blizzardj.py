# -*- coding: utf-8 -*-
# ev-r3-verdict_blizzardj.py — R3 线C 语料探针（零桥，纯原版文件读）
# 目的：从 testdata MPQ 覆盖序抽 scripts\blizzard.j + scripts\common.j，钉 melee 模板
#   胜负段语料事实（引擎裁决 vs 脚本裁决定谳的分工边界证据）：
#   ①覆盖序命中表（哪个 MPQ 供源+尺寸+sha256）
#   ②胜负域函数全集（关键词+显式名单两网）——melee 胜负条件/对话框/暴露/离开/锦标赛全段
#   ③cripple/melee 常量与全局声明行
#   ④common.j playerstate/gamestate/playerevent 域常量值钉
# 复用：parallel-ev-damage-20261116_commonj.py 的开档/双表解密/read_file（E-0093 镜像）。
# 用法: python -I ev-r3-verdict_blizzardj.py <安装目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, importlib.util, os, re, sys

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _HERE)
_spec = importlib.util.spec_from_file_location(
    "dmg_commonj", os.path.join(_HERE, "parallel-ev-damage-20261116_commonj.py"))
_dmg = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_dmg)
CHAIN, find, read_file = _dmg.CHAIN, _dmg.find, _dmg.read_file

import struct
from probe_e0006_decrypt import Crypt

# 胜负域关键词（函数名匹配）
FN_KEYWORDS = ("Victory", "Victor", "Loser", "Defeat", "GameResult",
               "RemovePlayer", "PlayerLeft", "PlayerLeave", "EndGame",
               "Cheated", "Crippled", "Exposed", "UnitDeath", "AllyCount",
               "OpposingCount", "Mortality", "MakeUnitsPassive", "ShareEverything",
               "CachePlayerHero", "TournamentFinish")
# 显式函数名单（条件依赖族：名字不含关键词者）
FN_EXPLICIT = ("MeleeDoLeave", "MeleeCheckLostUnit", "MeleeGetAllyStructureCount",
               "MeleeGetAllyKeyStructureCount", "MeleePlayerIsOpponent",
               "MeleeRemoveObservers", "MeleeExposePlayer",
               "MeleeTriggerActionAllianceChange",
               "MeleeTriggerActionConstructCancel",
               "MeleeTriggerActionUnitConstructionStart")
# common.j 常量行子串（胜负域值钉）
CJ_KEYS = ("PLAYER_STATE_ALLIED_VICTORY", "PLAYER_GAME_RESULT", "GAME_STATE_",
           "playerstate", "playergameresult", "igamestate", "fgamestate",
           "EVENT_PLAYER_DEFEAT", "EVENT_PLAYER_VICTORY", "EVENT_PLAYER_LEAVE",
           "MAP_OBSERVERS_ON_DEATH", "EVENT_PLAYER_UNIT_DEATH")


def open_mpq(p):
    f = open(p, "rb")
    head = f.read(0x20)
    magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", head)
    assert magic == b"MPQ\x1a", p
    c = Crypt()
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    hh = [struct.unpack_from("<4I", hb, i * 16) for i in range(hs)]
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))
    bl = [struct.unpack_from("<4I", bb, i * 16) for i in range(bc)]
    return {"f": f, "crypt": c, "hash": hh, "blocks": bl, "hash_size": hs,
            "sector": 0x200 << (shift & 0x1F)}


def fn_header(line):
    m = re.match(r"^function\s+(\w+)", line)
    return m.group(1) if m else None


def extract_fns(src, lines, want):
    i, n = 0, len(src)
    while i < n:
        name = fn_header(src[i])
        if name and want(name):
            j = i
            lines.append("")
            lines.append("-- function %s (lines %d..%d) --" % (name, i + 1, j + 1))
            while j < n:
                lines.append("%5d: %s" % (j + 1, src[j]))
                if src[j].strip().startswith("endfunction"):
                    break
                j += 1
            i = j + 1
        else:
            i += 1


def main():
    inst, out = sys.argv[1], sys.argv[2]
    lines = []
    bj_target = b"scripts\\blizzard.j"
    cj_target = b"scripts\\common.j"
    data = None
    cj = None
    for mpq in CHAIN:
        p = os.path.join(inst, mpq)
        if not os.path.isfile(p):
            continue
        arch = open_mpq(p)
        bi = find(arch, bj_target)
        bij = find(arch, cj_target)
        lines.append("%s: blizzard.j %s; common.j %s" % (
            mpq, "HIT block=%d" % bi if bi is not None else "miss",
            "HIT block=%d" % bij if bij is not None else "miss"))
        if bi is not None and data is None:
            data = read_file(arch, bi, bj_target)
        if bij is not None and cj is None:
            cj = read_file(arch, bij, cj_target)
    if data is None:
        raise SystemExit("blizzard.j not found in chain")
    text = data.decode("utf-8", errors="replace")
    lines.append("blizzard.j bytes=%d sha256=%s" % (
        len(data), hashlib.sha256(data).hexdigest()))
    src = text.splitlines()

    lines.append("")
    lines.append("== functions (name matches verdict keywords) ==")
    extract_fns(src, lines, lambda name: any(k in name for k in FN_KEYWORDS))

    lines.append("")
    lines.append("== functions (explicit condition-family list) ==")
    extract_fns(src, lines, lambda name: name in FN_EXPLICIT)

    lines.append("")
    lines.append("== constants and globals ==")
    for i, ln in enumerate(src):
        t = ln.strip()
        if (t.startswith("constant") or t.startswith("globals")) and (
                "bj_MELEE" in t or "bj_MAX_PLAYERS" in t or "bj_melee" in t):
            lines.append("%5d: %s" % (i + 1, t))

    lines.append("")
    lines.append("== common.j constants (verdict domain) ==")
    if cj is not None:
        lines.append("common.j bytes=%d sha256=%s" % (
            len(cj), hashlib.sha256(cj).hexdigest()))
        for i, ln in enumerate(cj.decode("utf-8", errors="replace").splitlines()):
            t = ln.strip()
            if t.startswith("constant") and any(k in t for k in CJ_KEYS):
                lines.append("%5d: %s" % (i + 1, t))

    blob = "\n".join(lines) + "\n"
    open(out, "w", encoding="utf-8", newline="\n").write(blob)
    print("wrote %s bytes=%d sha256=%s" % (
        out, len(blob.encode("utf-8")), hashlib.sha256(blob.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
