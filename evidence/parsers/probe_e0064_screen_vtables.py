# probe v1  2026-11-10  E-0064 24 屏 vtable 同位对表（零桥本地提取）
# 输入: testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 e04d1716...7b09d0c3a)
#       evidence/summaries/e0059-vtable-slots.txt（CGlueMgr 57 槽基线，探针双跑哈希在册）
# 用法: python -I probe_e0064_screen_vtables.py <game_dll> <e0059_slots> <e0011_builders> <输出摘要>
# 作用: ① ctor 包装体（E-0013 表，#23 用构建器 0x6f2a4400）内扫 `C7 /0 imm32`
#       （modrm disp 0/1/2 三形）取 .rdata 区 vtable 立即数 = 屏 vtable 基址；
#       ② 逐屏读槽至非 .text 表尾（口径同 E-0059）；③ 57 位同位对表：逐槽多数票
#       = CFrame 基线，偏差 = 逐屏覆写面；CGlueMgr 列单独对照不参与多数票。
# 锚定: CTitle 双写形态（*this 与 +0xb4 同值，E-0020）；E-0008/31 CGlueMgr 表尾链。
import hashlib
import re
import struct
import sys
from collections import Counter

EXPECT_DLL = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = 0x6F000000
VT_LO, VT_HI = 0x6F950000, 0x6FA00000  # vtable 所在 .rdata 区

# (枚举, FrameDef名, 类名[E-0020 勘误后], 扫描起始地址) —— ctor 包装列取 E-0013；
# #23 MinimapImage 构造内联于构建器 0x6f2a4400（E-0020 层级注记）
SCREENS = [
    (0, "Title", "CTitle", 0x6F2A8CA0), (1, "Loading", "CLoading", 0x6F2A7AC0),
    (2, "MainMenuFrame", "CMainMenu", 0x6F2A7E20), (3, "OptionsMenu", "COptionsMenu", 0x6F288DF0),
    (4, "SinglePlayerMenu", "CSinglePlayerMenu", 0x6F2A8A50), (5, "Skirmish", "CSkirmish", 0x6F2A8BD0),
    (6, "CustomCampaignMenu", "CCustomCampaignMenu", 0x6F2A7660), (7, "CampaignMenu", "CCampaignMenu", 0x6F2A74F0),
    (8, "LocalMultiplayerJoin", "CLocalMultiplayerJoin", 0x6F2A7CA0), (9, "LocalMultiplayerCreate", "CLocalMultiplayerCreate", 0x6F2A7BE0),
    (10, "LocalMultiplayerLoad", "CLocalMultiplayerLoad", 0x6F2A7D40), (11, "GameChatroom", "CGameChatroom", 0x6F2A77D0),
    (12, "ScoreScreenFrame", "CScoreScreen", 0x6F2A8440), (13, "ViewReplayScreen", "CViewReplayScreen", 0x6F2A8DC0),
    (14, "LoadSavedGameScreen", "CLoadSavedGameScreen", 0x6F2A7A30), (15, "BattleNetMainFrame", "CBattleNetMain", 0x6F2A6CC0),
    (16, "BattleNetChatroom", "CBattleNetChatroom", 0x6F2A60F0), (17, "QuickReplayDialog", "CQuickReplayDialog", 0x6F2A8390),
    (18, "QuickReplayConfirmDialog", "CQuickReplayConfirmDialog", 0x6F2A8320), (19, "TeamSetup", "CTeamSetup", 0x6F2890A0),
    (20, "PlayerSlot", "CPlayerSlot", 0x6F288F00), (21, "TeamColorMenu", "CTeamColorMenu", 0x6F289070),
    (22, "LoadingPlayerSlot", "CLoadingPlayerSlot", 0x6F2A7BB0), (23, "MinimapImage", "CMinimapImage", 0x6F2A4400),
]


def main():
    dll, slots_path, builders_path, dst = sys.argv[1:5]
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

    # E-0011 表锚自检：抽查 4 行 ctor 地址与摘要一致
    btxt = open(builders_path, encoding="utf-8").read()
    for enum, name, cls, addr in [SCREENS[0], SCREENS[12], SCREENS[21], SCREENS[23]]:
        pat = re.compile(r"^\s*%d\s*\|\s*%s\s*\|\s*0x[0-9a-f]+\s*\|\s*\S+\s*\|\s*0x[0-9a-f]+ B\s*\|\s*(?:FUN_)?0?x?%x" % (enum, re.escape(name), addr), re.M | re.I)
        assert name in btxt and ("%x" % addr) in btxt.lower(), "builders anchor %d/%s" % (enum, name)

    # CGlueMgr 基线（E-0059）
    glue = []
    for line in open(slots_path, encoding="utf-8"):
        m = re.match(r"\s*(\d+)\s+0x[0-9a-f]+\s+0x([0-9a-f]+)", line)
        if m:
            glue.append(int(m.group(2), 16))
    assert len(glue) == 57

    def scan_vtable_imm(start, span=0x100):
        """返回 [(写位移字节, imm)]；C7 /0 三形解码（mod=0 disp0 / mod=1 disp8 / mod=2 disp32）。"""
        _, off = va2sec_off(start)
        found = []
        i = 0
        while i < span - 6:
            if blob[off + i] != 0xC7:
                i += 1
                continue
            m = blob[off + i + 1]
            mod, rm = m >> 6, m & 7
            if mod == 3 or rm == 4:  # reg 目标或 SIB：跳（vtable 写必为内存写）
                i += 1
                continue
            disp_len = {0: 0, 1: 1, 2: 4}[mod]
            imm_at = 2 + disp_len
            disp = int.from_bytes(blob[off + i + 2:off + i + imm_at], "little") if disp_len else 0
            imm = struct.unpack_from("<I", blob, off + i + imm_at)[0]
            if VT_LO <= imm < VT_HI:
                found.append((disp, imm))
                i += imm_at + 4
            else:
                i += 1
        return found

    def read_vt(va):
        slots, endv = [], None
        for k in range(160):
            _, off = va2sec_off(va + 4 * k)
            v = struct.unpack_from("<I", blob, off)[0]
            try:
                sec = va2sec_off(v)[0]
            except ValueError:
                sec = None
            if sec != ".text":
                endv = v
                break
            slots.append(v)
        return slots, endv

    def rtti_name_of(end_dword):
        """表尾 dword 若为 COL（.rdata、sig==0、td 链有效）→ 返回类名；否则 None。E-0031 链。"""
        if end_dword is None:
            return None
        try:
            sec, off = va2sec_off(end_dword)
            if sec != ".rdata":
                return None
            sig, _coff, _cd, td, _chd = struct.unpack_from("<IIIII", blob, off)
            if sig != 0:
                return None
            _, toff = va2sec_off(td)
            raw = blob[toff + 8:toff + 8 + 64].split(b"\0")[0].decode("ascii", "replace")
            return raw if raw.startswith(".?A") else None
        except Exception:
            return None

    out = []
    out.append("E-0064 探针摘要（probe_e0064_screen_vtables.py v3，零桥本地提取）")
    out.append("目标: Game.dll sha256 %s" % h)
    out.append("")
    out.append("== 屏 vtable 主表定案（ctor 内全部 C7 imm 候选 → 各自 RTTI 类名；主表=类名与 E-0020 类归属匹配者）==")
    vt_of, members_of = {}, {}
    for enum, name, cls, addr in SCREENS:
        hits = scan_vtable_imm(addr)  # [(disp, imm)] 位置序
        pos_of = {}
        for idx, (disp, imm) in enumerate(hits):
            pos_of.setdefault(imm, {})[disp] = idx
        cand_info = {}
        for imm in pos_of:
            slots, endv = read_vt(imm)
            cand_info[imm] = (len(slots), rtti_name_of(endv), endv)
        want = ".?AV%s@@" % cls
        matched = [im for im, (n, nm, _) in cand_info.items() if nm == want]
        assert matched, "%s no RTTI match cands=%s" % (name, [(hex(i), cand_info[i][1]) for i in cand_info])
        if len(matched) > 1:
            # 多继承：同类名主表+次表并存；主表=disp 0 写入者（*this 槽）
            d0 = [im for im in matched if 0 in pos_of[im]]
            assert len(d0) == 1, "%s multi-match no unique disp0: %s" % (name, [hex(x) for x in matched])
            primary = d0[0]
        else:
            primary = matched[0]
        vt_of[enum] = primary
        vt_of[(enum, "slots")] = []
        slots, endv = read_vt(primary)
        vt_of[(enum, "slots")] = slots
        vt_of[(enum, "end")] = endv
        members_of[enum] = sorted((im, sorted(ds), cand_info[im][0], cand_info[im][1] or "?") for im, ds in pos_of.items() if im != primary)
        out.append("%2d %-24s %-28s vtable 0x%08x（%d 槽，RTTI %s）" % (enum, name, cls, primary, len(slots), cand_info[primary][1]))
        for im, ds, n, nm in members_of[enum]:
            out.append("     · 内嵌/次表 0x%08x @disp%s %d 槽 RTTI=%s" % (im, [hex(d) for d in ds], n, nm))
    out.append("")
    out.append("== 槽数普查与接口族 ==".encode("ascii", "replace").decode())
    cnts = Counter(len(vt_of[(e, "slots")]) for e, *_ in SCREENS)
    out.append("  槽数分布: %s（CGlueMgr=57 对照）" % dict(sorted(cnts.items())))
    fam = {}
    for enum, name, cls, _ in SCREENS:
        fam.setdefault(len(vt_of[(enum, "slots")]), []).append(name)
    for n in sorted(fam):
        out.append("  %d 槽族(%d 屏): %s" % (n, len(fam[n]), ", ".join(fam[n])))
    # 只对 57 槽主族（CFrame 直系屏）做同位对表
    nslot = 57
    fam57 = [e for e, *_ in SCREENS if len(vt_of[(e, "slots")]) == nslot]
    out.append("")
    out.append("== 57 槽族同位对表（逐槽多数票=族基线；偏差=逐屏覆写面）==")
    base = []
    for k in range(nslot):
        vals = [vt_of[(e, "slots")][k] for e in fam57]
        base.append(Counter(vals).most_common(1)[0][0])
    overrides = {}
    for enum, name, cls, _ in SCREENS:
        if enum not in fam57:
            continue
        slots = vt_of[(enum, "slots")]
        dev = [(k, slots[k]) for k in range(nslot) if slots[k] != base[k]]
        overrides[enum] = dev
        out.append("%2d %-24s 覆写 %d 处:%s" % (enum, name, len(dev),
                   " ".join("%d:0x%08x" % (k, v) for k, v in dev) or " 无"))
    out.append("")
    out.append("== 族基线 vs CGlueMgr（57 槽对照，glue 自覆写应浮出）==")
    gdev = [(k, glue[k], base[k]) for k in range(57) if glue[k] != base[k]]
    out.append("  偏差 %d 处: %s" % (len(gdev), " ".join("%d:glue=0x%x/族基线=0x%x" % t for t in gdev) or "无"))
    out.append("")
    out.append("== 非 57 槽族（接口族分离，不做跨族同位比较）==")
    for enum, name, cls, _ in SCREENS:
        n = len(vt_of[(enum, "slots")])
        if n == 57:
            continue
        slots = vt_of[(enum, "slots")]
        # 族内基线（若族内≥2 屏则做族内对表，否则仅登记表基址+槽数）
        peers = [e2 for e2, n2, *_ in [(e, len(vt_of[(e, "slots")])) for e, *_ in SCREENS] if n2 == n]
        out.append("%2d %-24s %d 槽 vtable=0x%08x 表尾=0x%x 族内=%s" % (enum, name, n, vt_of[enum], vt_of[(enum, "end")], [SCREENS[p][1] for p in peers]))
    out.append("")
    out.append("== 57 槽族覆写地址去重池（投桥候选；带=地址前缀）==")
    pool = sorted({v for dev in overrides.values() for _, v in dev})
    for v in pool:
        who = [name for enum, name, cls, _ in SCREENS if enum in overrides and any(vv == v for _, vv in overrides[enum])]
        out.append("  0x%08x  band=0x%03x  %s" % (v, v >> 16, ",".join(who)))
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print("OK screens=%d pool=%d slotmax=%d" % (len(SCREENS), len(pool), nslot))


if __name__ == "__main__":
    main()
