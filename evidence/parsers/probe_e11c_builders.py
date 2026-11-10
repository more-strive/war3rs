# probe/parse v1  2026-11-10  E-0011 屏幕构建器薄壳提取——24 屏类名/对象大小/构造函数
# 输入: evidence/raw/out-20261110042642-e11a-builders-3emx.json (sha256 f3b308f22a36a037dcc85937e0525c936586334bd349d0c97d4e8a9fee7c25d2)
#       evidence/raw/out-20261110042724-e11b-builders-np97.json (sha256 ff3629b9f90c1d826759f7cb003e51da96869c91a40c832937979dc2c3c64ba6)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I probe_e11c_builders.py <e11a.json> <e11b.json> <输出摘要>
# 作用: 从 24 个构建器薄壳伪代码提取 Ordinal_401(size,"...\\glue\\CXxx.h",line) 与构造
#       调用 FUN_xxx(in_ECX)，与 E-0008c 屏幕描述符表(0x6fb69040) 合成完整映射。
# 交叉锚: 构建器#0 (Title, 0x6f2a4630) 应提得 CTitle.h/0x168/FUN_6f2a8ca0（e11a 目视已证）。
import json
import re
import sys

BUILDERS = [
    (0, "Title", 0x6F2A4630), (1, "Loading", 0x6F2A2ED0), (2, "MainMenuFrame", 0x6F2A45B0),
    (3, "OptionsMenu", 0x6F2A2D50), (4, "SinglePlayerMenu", 0x6F2A3260), (5, "Skirmish", 0x6F2A3160),
    (6, "CustomCampaignMenu", 0x6F2A28C0), (7, "CampaignMenu", 0x6F2A3E00), (8, "LocalMultiplayerJoin", 0x6F2A35E0),
    (9, "LocalMultiplayerCreate", 0x6F2A3A60), (10, "LocalMultiplayerLoad", 0x6F2A3C70), (11, "GameChatroom", 0x6F2A29C0),
    (12, "ScoreScreenFrame", 0x6F2A39E0), (13, "ViewReplayScreen", 0x6F2A3760), (14, "LoadSavedGameScreen", 0x6F2A2BD0),
    (15, "BattleNetMainFrame", 0x6F2A4730), (16, "BattleNetChatroom", 0x6F2A3BF0), (17, "QuickReplayDialog", 0x6F2A33E0),
    (18, "QuickReplayConfirmDialog", 0x6F2A3660), (19, "TeamSetup", 0x6F2A4520), (20, "PlayerSlot", 0x6F2A3AE0),
    (21, "TeamColorMenu", 0x6F2A3360), (22, "LoadingPlayerSlot", 0x6F2A2840), (23, "MinimapImage", 0x6F2A4400),
]

ALLOC = re.compile(r'Ordinal_401\(\s*(0x[0-9a-f]+),\s*"([^"]+)"\s*,\s*(0x[0-9a-f]+)')
CTOR = re.compile(r'(FUN_[0-9a-f]+)\(\s*in_ECX\b')
VFT = re.compile(r'\*?[A-Za-z_][A-Za-z0-9_]*::vftable')


def load(path):
    doc = json.load(open(path, encoding="utf-8"))
    out = {}
    for r in doc["results"]:
        c = r["call"]
        if c["tool"] == "procedure_pseudo_code" and "procedure" in c["args"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            out[int(c["args"]["procedure"], 16)] = inner["normalized_result"]
    return out


def main():
    srcs = sys.argv[1:3]
    dst = sys.argv[3]
    code = {}
    for s in srcs:
        code.update(load(s))
    lines = ["E-0011 屏幕构建器薄壳映射（probe_e11c_builders.py v1）",
             "源: %s + %s" % tuple(srcs), "",
             "枚举 | FrameDef名 | 构建器   | 类名(.h锚) | 对象大小 | 构造包装 | 断言行", "-" * 96]
    miss = []
    for idx, name, addr in BUILDERS:
        p = code.get(addr)
        if not p:
            miss.append((idx, name))
            continue
        m = ALLOC.search(p)
        c = CTOR.search(p)
        if not (m and c):
            miss.append((idx, name))
            continue
        size, srcpath, line = m.group(1), m.group(2), m.group(3)
        cls = re.split(r"[\\/]", srcpath)[-1].removesuffix(".h")
        ctor = c.group(1) if c else (VFT.search(p).group(0) if VFT.search(p) else "?")
        lines.append(" %2d  | %-24s | 0x%08x | %-10s | %5s B | %s | %s" % (idx, name, addr, cls, size, ctor, line))
    if miss:
        lines.append("未提取: %s" % miss)
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print("written %s; missing=%s" % (dst, miss or "none"))


if __name__ == "__main__":
    main()
