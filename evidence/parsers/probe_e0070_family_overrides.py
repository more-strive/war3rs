# probe v1  2026-11-10  E-0070 非 57 槽族覆写面对齐（零桥本地提取）
# 输入: testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 e04d1716...7b09d0c3a)
#       evidence/summaries/e0064-screen-vtables.txt（24 屏主表基址/RTTI，探针 v3 产物）
# 用法: python -I probe_e0070_family_overrides.py <game_dll> <e0064_summary> <输出摘要>
# 作用: ① 重读 20 屏 57 槽族全表 → 逐槽多数票族基线（与 E-0064 同法）；
#       ② 四张非 57 表（QuickReplayDialog/QuickReplayConfirmDialog 59、MinimapImage 59、
#       TeamColorMenu 95）前 57 位对族基线逐位比（MSVC 派生槽尾增假设显式登记），
#       58+ 位单列为族扩展槽；③ 输出覆写地址池 + 扩展槽池（投桥候选）。
# 锚定: 主表基址与 RTTI 类名断言取自 e0064 摘要行（双跑同哈希源）。
import hashlib
import re
import struct
import sys
from collections import Counter

EXPECT_DLL = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = 0x6F000000

FAM57 = ["Title", "Loading", "MainMenuFrame", "OptionsMenu", "SinglePlayerMenu", "Skirmish",
         "CustomCampaignMenu", "CampaignMenu", "LocalMultiplayerJoin", "LocalMultiplayerCreate",
         "LocalMultiplayerLoad", "GameChatroom", "ScoreScreenFrame", "ViewReplayScreen",
         "LoadSavedGameScreen", "BattleNetMainFrame", "BattleNetChatroom", "TeamSetup",
         "PlayerSlot", "LoadingPlayerSlot"]
OTHERS = ["QuickReplayDialog", "QuickReplayConfirmDialog", "MinimapImage", "TeamColorMenu"]


def main():
    dll, e64, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    h = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    assert h == EXPECT_DLL, "sha256 mismatch"
    blob = open(dll, "rb").read()
    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    nsec = struct.unpack_from("<H", blob, pe + 6)[0]
    opt = struct.unpack_from("<H", blob, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = pe + 24 + opt + i * 40
        name = blob[off:off + 8].rstrip(b"\0").decode()
        vsize, va, rsize, raw = struct.unpack_from("<IIII", blob, off + 8)
        secs.append((name, va, vsize, raw, rsize))

    def va2sec_off(va):
        rva = va - BASE
        for name, sva, vsize, raw, rsize in secs:
            if sva <= rva < sva + max(vsize, rsize):
                return name, raw + (rva - sva)
        raise ValueError("unmapped 0x%x" % va)

    # 从 e0064 摘要取主表基址（带 RTTI 锚）
    vt = {}
    for line in open(e64, encoding="utf-8"):
        m = re.match(r"\s*\d+ (\S+)\s+\S+\s+vtable 0x([0-9a-f]+)（(\d+) 槽，RTTI (\S+?)）", line)
        if m:
            vt[m.group(1)] = (int(m.group(2), 16), int(m.group(3)), m.group(4))
    assert set(FAM57 + OTHERS) <= set(vt), sorted(set(FAM57 + OTHERS) - set(vt))

    def read_vt(va):
        slots = []
        for k in range(160):
            _, off = va2sec_off(va + 4 * k)
            v = struct.unpack_from("<I", blob, off)[0]
            if va2sec_off(v)[0] != ".text":
                return slots
            slots.append(v)
        return slots

    fam57_slots = {n: read_vt(vt[n][0]) for n in FAM57}
    assert all(len(s) == 57 for s in fam57_slots.values())
    baseline = [Counter(s[k] for s in fam57_slots.values()).most_common(1)[0][0] for k in range(57)]

    out = []
    out.append("E-0070 探针摘要（probe_e0070_family_overrides.py v1，零桥本地提取）")
    out.append("目标: Game.dll sha256 %s" % h)
    out.append("族基线: 20 屏 57 槽多数票（与 E-0064 同法；基线值不再重复罗列）")
    out.append("对齐假设: MSVC 派生类虚槽尾增——非 57 表前 57 位与族基线同位可比；58+ 为族扩展位")
    out.append("")
    pool, ext = set(), set()
    for n in OTHERS:
        va, nslot, rtti = vt[n]
        slots = read_vt(va)
        assert len(slots) == nslot, "%s slots %d" % (n, len(slots))
        dev = [(k, slots[k]) for k in range(min(57, nslot)) if slots[k] != baseline[k]]
        exts = [(k, slots[k]) for k in range(57, nslot)]
        pool.update(v for _, v in dev)
        ext.update(v for _, v in exts)
        out.append("%s（%d 槽 vtable 0x%08x %s）" % (n, nslot, va, rtti))
        out.append("  覆写 %d 处: %s" % (len(dev), " ".join("%d:0x%08x" % t for t in dev) or "无"))
        out.append("  扩展 %d 位: %s" % (len(exts), " ".join("%d:0x%08x" % t for t in exts) or "无"))
    out.append("")
    out.append("== 投桥池（覆写+扩展去重；带=地址前缀；归属见上方逐表行）==")
    for v in sorted(pool | ext):
        tag = "覆写" if v in pool else "扩展"
        out.append("  0x%08x  band=0x%03x  %s" % (v, v >> 16, tag))
    out.append("")
    out.append("== 槽55 公共助手族（本刀投桥锚点，E-0064 摘要消费面）==")
    out.append("  FUN_6f09ef40 子帧创建原语 / FUN_6f09c700 槽55 头 / FUN_6f0bd750·6f0bd8a0·6f0bd960 装配族 /")
    out.append("  FUN_6f29aa70·FUN_6f29a980 事件注册对 / FUN_6f2922d0 + 6f2c3590/3680/3740/3780/3800/3840/38c0/3900/3940 按钮查找族")
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print("OK pool=%d ext=%d" % (len(pool), len(ext)))


if __name__ == "__main__":
    main()
