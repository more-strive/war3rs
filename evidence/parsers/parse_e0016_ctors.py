# parse v1  2026-11-10  E-0020 24 屏构造包装伪代码导出+判读表
# （命名注记：文件名前缀 e16 为投递时先起名；登记时 E-0016/E-0017/E-0019 已被并行
#   窗口占用（E-0019 为 FDF 管线）、E-0018 为渲染窗顺延预告号（避免连让），
#   本条顺延为 E-0020。文件名按 spool 互查纪律不改。）
# 输入: evidence/raw/out-20261110043827-e16-ctors-6wyu.json (sha256 933b0ed7c2a0bbb587219eeb81fab56ba9f561385820aea247a99d7d60daa2b5)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e0016_ctors.py <out.json> <摘要输出>
# 作用: 24 个屏幕构造包装伪代码全文导出；文件头部附判读表（vtable 类名/字符串字面量/
#       Ordinal 调用/被调 FUN 清单），供登记条目引用。行序=E-0013 全表枚举序。
import json
import re
import sys

# (result下标, 枚举, FrameDef名, E-0013类锚, 对象大小, 构造包装)
ROWS = [
    (0, "0", "Title", "CTitle", "0x168", "FUN_6f2a8ca0"),
    (1, "1", "Loading", "CLoading", "0x1f8", "FUN_6f2a7ac0"),
    (2, "2", "MainMenuFrame", "CMainMenu", "0x704", "FUN_6f2a7e20"),
    (3, "3", "OptionsMenu", "COptionsMenu", "0x2ac", "FUN_6f288df0"),
    (4, "4", "SinglePlayerMenu", "CSinglePlayerMenu", "0x2d4", "FUN_6f2a8a50"),
    (5, "5", "Skirmish", "CSkirmish", "0x444", "FUN_6f2a8bd0"),
    (6, "6", "CustomCampaignMenu", "CCustomCampaignMenu", "0x374", "FUN_6f2a7660"),
    (7, "7", "CampaignMenu", "CCampaignMenu", "0x410", "FUN_6f2a74f0"),
    (8, "8", "LocalMultiplayerJoin", "CLocalMultiplayerJoin", "0x1f8", "FUN_6f2a7ca0"),
    (9, "9", "LocalMultiplayerCreate", "CLocalMultiplayerCreate", "0x214", "FUN_6f2a7be0"),
    (10, "10", "LocalMultiplayerLoad", "CLocalMultiplayerLoad", "0x1d4", "FUN_6f2a7d40"),
    (11, "11", "GameChatroom", "CGameChatroom", "0x220", "FUN_6f2a77d0"),
    (12, "12", "ScoreScreenFrame", "CScoreScreen", "0x290", "FUN_6f2a8440"),
    (13, "13", "ViewReplayScreen", "CViewReplayScreen", "0x304", "FUN_6f2a8dc0"),
    (14, "14", "LoadSavedGameScreen", "CLoadSavedGameScreen", "0x318", "FUN_6f2a7a30"),
    (15, "15", "BattleNetMainFrame", "CBattleNetMain", "0x2a8", "FUN_6f2a6cc0"),
    (16, "16", "BattleNetChatroom", "CBattleNetChatroom", "0x1e8", "FUN_6f2a60f0"),
    (17, "17", "QuickReplayDialog", "CMainMenu锚", "0x184", "FUN_6f2a8390"),
    (18, "18", "QuickReplayConfirmDialog", "CMainMenu锚", "0x188", "FUN_6f2a8320"),
    (19, "19", "TeamSetup", "CTeamSetup", "0x194", "FUN_6f2890a0"),
    (20, "20", "PlayerSlot", "CPlayerSlot", "0x1cc", "FUN_6f288f00"),
    (21, "21", "TeamColorMenu", "CPlayerSlot锚", "0x240", "FUN_6f289070"),
    (22, "22", "LoadingPlayerSlot", "CLoading锚", "0x17c", "FUN_6f2a7bb0"),
    (23, "23", "MinimapImage", "CMinimapImage", "0x1b0", "FUN_6f0a2c20"),
]


def main():
    src, dst = sys.argv[1], sys.argv[2]
    doc = json.load(open(src, encoding="utf-8"))
    judge = ["E-0020 24 屏构造包装判读表（parse_e0016_ctors.py v1，文件名前缀注记见头）",
             "源: %s" % src, ""]
    bodies = []
    for idx, enum, name, cls, size, fn in ROWS:
        r = doc["results"][idx]
        inner = json.loads(r["result"]["content"][0]["text"])
        code = inner["normalized_result"]
        digest = inner.get("subject", {}).get("digest", {}).get("sha256", "?")
        vt = sorted(set(re.findall(r"([A-Za-z_][A-Za-z0-9_]*)::vftable", code)))
        strs = []
        for s in re.findall(r'"([^"\n]{2,64})"', code):
            if s not in strs:
                strs.append(s)
        ords = sorted(set(re.findall(r"Ordinal_\d+", code)))
        calls = sorted(set(re.findall(r"FUN_[0-9a-f]+", code)) - {fn})
        judge.append("%-2s %-24s %s %s" % (enum, name, fn, size))
        judge.append("    ev=%s subject=%s" % (inner["evidence_id"][:18], digest[:12]))
        judge.append("    vtable: %s" % (", ".join(vt) if vt else "(无已知类名)"))
        judge.append("    Ordinal: %s" % (", ".join(ords) if ords else "-"))
        judge.append("    calls(%d): %s" % (len(calls), " ".join(calls)))
        if strs:
            judge.append("    strings: %s" % " | ".join(strs))
        judge.append("")
        bodies.append("== 枚举%s %s 构造包装 %s（%s，对象%s）==" % (enum, name, fn, cls, size))
        bodies.append(code)
        bodies.append("")
    open(dst, "w", encoding="utf-8", newline="\n").write(
        "\n".join(judge) + "\n\n===== 以下为伪代码全文 =====\n\n" + "\n".join(bodies))
    print("written %s" % dst)


if __name__ == "__main__":
    main()
