# probe_menu_ev20_slotband_census.py v1 -- 菜单线纯取证（MENU-EV20 Skirmish 槽带初值来源，2026-12-12）：
#   槽带四体普查＋Play 面逐槽写链字节定谳——零桥 byte-scan（复用 R194/R198 五原语单源基建；REA 侧仅
#   menu-ev20a/menu-ev20b 两批 job 在档 raw 为宿主体界与四体伪码/汇编；零 War3.exe；零运行期探针；
#   零视觉判读；零 crates/ 触碰）：
#   ①FUN_6f2eb0a0（装载屏玩家槽带构造＝fill_band 对应体）全节四通道普查＝E8 恰 1 站 0x6f2bd92b
#     （∈FUN_6f2bd430 CLoading ctor 体 [0x6f2bd430,0x6f2bd9d7) 1448B＝E-0124 勘误② 同数）/E9 零/
#     dword（rdata/data＋全节）零＝非虚分派非死代码非间接形＝「fill_band 零生产调用点」成因定性：
#     原版恰一站生产调用（CLoading ctor 近战路门臂，门 [stat+0xa0]>>9 在档 E-0287 增补二 0x6f2bd879-88f），
#     产品侧零调用＝该门臂编排接线缺口。
#   ②FUN_6f29d270（42B/体 [0x6f29d270,0x6f29d29a)）＝界检查逐槽 SetText 分派壳：[+0x17c] 计数门→
#     [+0x180] 8B 步长数组 entry[idx]+4 对象→call 0x6f0aa130（CTextFrame::SetText，E-0166 定谳）；
#     E8 恰 1 站 0x6f2c3399∈FUN_6f2c3160（662B＝E-0338 G3 extent 全等）/E9 零/dword 零。
#   ③FUN_6f282b40（AUSLOT_GAMESETUP_WAR3_0003_Net 9B 槽带记录重建体，伪码 3381B 在库 e109c）
#     E8 恰 3 站 {0x6f281441∈FUN_6f281330(-loadfile 尾段 295B＝E-0338 G3-1)/0x6f28186f∈FUN_6f281770
#     (下载初始化 402B，E-0109)/0x6f2c32be∈FUN_6f2c3160}；E9 零/dword 零；Play 站形＝
#     (ECX=FUN_6f2821e0()＝DAT_6fbe4fe0 单例, 0, 1, 0)＝0 槽复位＋fire。
#   ④FUN_6f22fb40（CSaveGame vt slot15 联机 GameSetup 槽位/哈希注册族，E-0076）E8 恰 17 站/16 宿主
#     （FUN_6f1c9bf0 双站 0x6f1c9d38+0x6f1c9e3b，体 [0x6f1c9bf0,0x6f1c9e9e) 687B；REA menu-ev20b 体界）/
#     E9 零/dword 恰 1＝0x6f965c9c＝0x6f965c60+0x3c＝CSaveGame 主虚表槽15 承载（E-0076 对合）。
#   ⑤Play 面成功支序（0x6f2c3295..0x6f2c33f6）逐站字节复钉：6f29f8c0([ebx+0x2e4])→6f281680→
#     6f281460(ecx=0,edx=2)→6f2821e0→6f282b40(0,1,0)→6f29a860→6f29a520→vt+0xd4→6f1bb730→
#     6f76e060(ecx=路径,edx=&w3i[-0x3994],{&out1[-0x39b8],&out2[-0x39a4],0}；E-0165 事实② 站表对合)→
#     逐槽循环（count=[ebp-0x39a0]/表=[ebp-0x399c]＝out2 域＝'AUWEForceData' 表；SetText 串＝record+8；
#     循环 ECX＝[[ebp-0x39a8]+0x2e4]＝[this+0x2e4]（prologue 0x6f2c3194 存 this，非出参域）→
#     Ordinal_403 双 RTTI 标签释放 {0x6fb89068='AUWEForceData' 于 [ebp-0x399c]／0x6fb8904c=
#     'AUWEPlayerData' 于 [ebp-0x39b0]＝out1 域}——out1[2]=PlayerData 表/out2[2]=ForceData 表归属定谳。
# 用法：
#   python -I evidence/parsers/probe_menu_ev20_slotband_census.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/menu-ev20-slotband-census.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
from probe_e0325n_focusxref_ev import rel_callers  # noqa: E402
from probe_e0325m_focusres_ev import data_refs  # noqa: E402
from probe_e0325l_tabring_ev import int3_end  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "menu-ev20-slotband-census.txt"))

BAND_FILL = 0x6F2EB0A0    # 装载屏玩家槽带构造（fill_band 对应体）
SLOT_DISPATCH = 0x6F29D270  # 界检查逐槽 SetText 分派壳
SLOT_REBUILD = 0x6F282B40   # GAMESETUP_WAR3_0003_Net 9B 记录重建体
SAVE_SLOTS = 0x6F22FB40     # CSaveGame vt slot15 联机 GameSetup 注册族
SETTEXT = 0x6F0AA130        # CTextFrame::SetText（E-0166）

E8_BAND = [0x6F2BD92B]
E8_DISPATCH = [0x6F2C3399]
E8_REBUILD = [0x6F281441, 0x6F28186F, 0x6F2C32BE]
E8_SAVE = [0x6F1C7388, 0x6F1C99E0, 0x6F1C9D38, 0x6F1C9E3B, 0x6F283F63, 0x6F2CB343,
           0x6F2CB663, 0x6F2CB983, 0x6F2CBCA3, 0x6F2CBFC3, 0x6F2CC2E3, 0x6F2DB4BC,
           0x6F2DBC10, 0x6F2DBE89, 0x6F2DBF9C, 0x6F392A12, 0x6F39F673]
DW_SAVE = [0x6F965C9C]  # CSaveGame 主虚表 0x6f965c60 + 0x3c = 槽15

# 宿主体界（REA menu-ev20b job procedure_info body.ranges，provider 权威界）
BODY = {
    0x6F2BD430: 0x6F2BD9D7,   # CLoading ctor 1448B（E-0124 勘误② 同数）
    0x6F2EB0A0: 0x6F2EB4F3,   # 槽带构造体
    0x6F29D270: 0x6F29D29A,   # 分派壳 42B
    0x6F2C3160: 0x6F2C33F6,   # Play 面 662B（E-0338 G3 全等）
    0x6F281330: 0x6F281456,   # -loadfile 尾段 295B（E-0338 G3-1 同数）
    0x6F281770: 0x6F281901,   # 下载初始化 402B（E-0109）
    0x6F1C71C0: 0x6F1C752F,
    0x6F1C9940: 0x6F1C9AD3,
    0x6F1C9BF0: 0x6F1C9E9E,   # 双站宿主 687B
    0x6F283E00: 0x6F284112,
    0x6F2CB1E0: 0x6F2CB4FA,
    0x6F2CB500: 0x6F2CB81A,
    0x6F2CB820: 0x6F2CBB3A,
    0x6F2CBB40: 0x6F2CBE5A,
    0x6F2CBE60: 0x6F2CC17A,
    0x6F2CC180: 0x6F2CC49A,
    0x6F2DB440: 0x6F2DB531,
    0x6F2DBB90: 0x6F2DBCBB,
    0x6F2DBD00: 0x6F2DBF13,
    0x6F2DBF20: 0x6F2DC011,
    0x6F392990: 0x6F392BEC,
    0x6F39F510: 0x6F39F82A,
}


def rd_bytes(pe, va, n):
    for _name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        lo = pe.base + vaddr
        if lo <= va and va + n <= lo + rawsize:
            k = va - lo
            return pe.raw[rawptr + k:rawptr + k + n]
    return None


def rel_target(pe, va):
    b = rd_bytes(pe, va, 5)
    if b is None or b[0] not in (0xE8, 0xE9):
        return None
    return va + 5 + struct.unpack("<i", b[1:5])[0]


def all_section_dwords(pe, target):
    pat = struct.pack("<I", target)
    hits = []
    for _name, vaddr, _vsize, rawptr, rawsize in pe.secs:
        blob = pe.raw[rawptr:rawptr + rawsize]
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            hits.append(pe.base + vaddr + k)
            pos = k + 1
    return hits


def in_body(site):
    for start, end in BODY.items():
        if start <= site < end:
            return start
    return None


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    mode = "check" if "--check" in sys.argv else ("write" if "--write" in sys.argv else "run")
    dll_path = args[0] if args else os.path.normpath(os.path.join(
        HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
    pe = PE(dll_path)
    rep = Report()
    rep.head("# menu-ev20-slotband-census -- MENU-EV20 Skirmish 槽带初值来源（四体普查＋Play 面写链字节定谳；零桥 byte-scan；Game.dll）")
    rep.head("Game.dll sha256=" + GAME_DLL_SHA256)

    # G0
    digest = hashlib.sha256(pe.raw).hexdigest()
    rep.check(digest == GAME_DLL_SHA256, "G0 Game.dll sha256 对基线", digest)

    # C1 FUN_6f2eb0a0 四通道全谱＝恰 1 站
    e8 = rel_callers(pe, BAND_FILL, 0xE8)
    e9 = rel_callers(pe, BAND_FILL, 0xE9)
    dr = data_refs(pe, BAND_FILL)
    alldw = all_section_dwords(pe, BAND_FILL)
    rep.check(e8 == E8_BAND and e9 == [] and dr == [] and alldw == [],
              "C1 FUN_6f2eb0a0 E8 恰 1 站 0x6f2bd92b＋E9 零＋dword 零＝单站全谱（非虚分派/非死代码/非间接形）",
              "E8=%s E9=%d dw=%s/%s" % ([hex(s) for s in e8], len(e9), [hex(s) for s in dr], [hex(s) for s in alldw]))

    # C2 站 0x6f2bd92b 字节＋宿主体界＋站前门臂尾序（SetText→test edi→jz→mov ecx,ebx）
    ok = rd_bytes(pe, 0x6F2BD92B, 5) == bytes.fromhex("e870d70200")
    ok = ok and rel_target(pe, 0x6F2BD92B) == BAND_FILL
    ok = ok and BODY[0x6F2BD430] == 0x6F2BD9D7 and 0x6F2BD430 <= 0x6F2BD92B < 0x6F2BD9D7
    ok = ok and rd_bytes(pe, 0x6F2BD920, 12) == bytes.fromhex("e80bc8deff85ff74078bcbe8")
    ok = ok and rel_target(pe, 0x6F2BD920) == SETTEXT
    ok = ok and int3_end(pe, BAND_FILL) == BODY[BAND_FILL]
    rep.check(ok, "C2 站 0x6f2bd92b∈FUN_6f2bd430 CLoading ctor [0x6f2bd430,0x6f2bd9d7) 1448B（E-0124 勘误② 同数）＋站前 SetText/test edi/门臂尾序",
              "site bytes e870d70200→0x6f2eb0a0")

    # C3 FUN_6f29d270 全体 42B 字节复钉＋分派链目标
    body42 = bytes.fromhex(
        "558bec"
        "8b817c010000"      # mov eax,[ecx+0x17c]
        "85c0" "7419"       # test/jz
        "8b5508" "3bd0" "7312"
        "8b8980010000"      # mov ecx,[ecx+0x180]
        "ff750c"
        "8b4cd104"          # mov ecx,[ecx+edx*8+4]
        "e89acee0ff"        # call SETTEXT
        "5d" "c20800")
    ok = rd_bytes(pe, SLOT_DISPATCH, 42) == body42
    ok = ok and rel_target(pe, 0x6F29D291) == SETTEXT
    ok = ok and int3_end(pe, SLOT_DISPATCH) == BODY[SLOT_DISPATCH]
    d8 = rel_callers(pe, SLOT_DISPATCH, 0xE8)
    d9 = rel_callers(pe, SLOT_DISPATCH, 0xE9)
    ddw = all_section_dwords(pe, SLOT_DISPATCH)
    ok = ok and d8 == E8_DISPATCH and d9 == [] and ddw == []
    ok = ok and 0x6F2C3160 <= 0x6F2C3399 < BODY[0x6F2C3160]
    rep.check(ok, "C3 FUN_6f29d270 42B 全体字节复钉＝[+0x17c] 门/[+0x180] 表/[idx*8+4] 取对象/call 0x6f0aa130(CTextFrame::SetText)/ret 8；E8 恰 1 站 0x6f2c3399∈FUN_6f2c3160；E9/dword 零",
              "body=[0x6f29d270,0x6f29d29a)")

    # C4 FUN_6f282b40 三站全谱＋Play 站调用形
    r8 = rel_callers(pe, SLOT_REBUILD, 0xE8)
    r9 = rel_callers(pe, SLOT_REBUILD, 0xE9)
    rdw = all_section_dwords(pe, SLOT_REBUILD)
    ok = r8 == E8_REBUILD and r9 == [] and rdw == []
    ok = ok and BODY[0x6F281330] == 0x6F281456 and 0x6F281330 <= 0x6F281441 < 0x6F281456
    ok = ok and BODY[0x6F281770] == 0x6F281901 and 0x6F281770 <= 0x6F28186F < 0x6F281901
    ok = ok and rd_bytes(pe, 0x6F2C32B1, 18) == bytes.fromhex("e82aeffbff6a006a016a00 8bc8 e87df8fbff".replace(" ", ""))
    ok = ok and rel_target(pe, 0x6F2C32B1) == 0x6F2821E0 and rel_target(pe, 0x6F2C32BE) == SLOT_REBUILD
    rep.check(ok, "C4 FUN_6f282b40 E8 恰 3 站 {-loadfile 尾段 295B＝E-0338 G3-1/下载初始化 402B＝E-0109/Play 面}＋E9/dword 零；Play 站形 (ECX=6f2821e0()=DAT_6fbe4fe0 单例, 0,1,0)＝0 槽复位＋fire",
              "E8=%s" % [hex(s) for s in r8])

    # C5 FUN_6f22fb40 17 站/16 宿主＋vt 槽15 承载
    s8 = rel_callers(pe, SAVE_SLOTS, 0xE8)
    s9 = rel_callers(pe, SAVE_SLOTS, 0xE9)
    sdw = all_section_dwords(pe, SAVE_SLOTS)
    ok = s8 == E8_SAVE and s9 == [] and sdw == DW_SAVE
    ok = ok and DW_SAVE[0] == 0x6F965C60 + 0x3C
    hosts = {}
    dup = []
    for site in s8:
        h = in_body(site)
        if h is None:
            ok = False
        else:
            if h in hosts.values():
                dup.append(h)
            hosts[site] = h
    ok = ok and dup == [0x6F1C9BF0] and sorted(x for x in [hosts[s] for s in s8]) .count(0x6F1C9BF0) == 2
    ok = ok and 0x6F1C9D38 in s8 and 0x6F1C9E3B in s8 and BODY[0x6F1C9BF0] == 0x6F1C9E9E
    rep.check(ok, "C5 FUN_6f22fb40 E8 恰 17 站/16 宿主（FUN_6f1c9bf0 双站 0x6f1c9d38+0x6f1c9e3b，体 687B）＋E9 零＋dword 恰 1＝0x6f965c9c＝CSaveGame 主虚表+0x3c 槽15 承载（E-0076 对合）",
              "E8=%d 站 hosts=%d dw=%s" % (len(s8), len(set(hosts.values())), [hex(x) for x in sdw]))

    # C6 Play 面成功支序逐站字节复钉
    ok = rd_bytes(pe, 0x6F2C3295, 6) == bytes.fromhex("8b8be4020000") and rel_target(pe, 0x6F2C329B) == 0x6F29F8C0
    ok = ok and rel_target(pe, 0x6F2C32A0) == 0x6F281680
    ok = ok and rd_bytes(pe, 0x6F2C32A5, 7) == bytes.fromhex("ba0200000033c9") and rel_target(pe, 0x6F2C32AC) == 0x6F281460
    ok = ok and rd_bytes(pe, 0x6F2C32C3, 22) == bytes.fromhex("8b8be4020000e89275fdff 8b8be4020000e84772fdff".replace(" ", ""))
    ok = ok and rel_target(pe, 0x6F2C32C9) == 0x6F29A860 and rel_target(pe, 0x6F2C32D4) == 0x6F29A520
    ok = ok and rd_bytes(pe, 0x6F2C32D9, 14) == bytes.fromhex("8b8be40200008b01ff90d4000000")
    ok = ok and rd_bytes(pe, 0x6F2C3349, 28) == bytes.fromhex("6a00 8d855cc6ffff c645fc01 50 8d8548c6ffff 8bcf 50 8d956cc6ffff".replace(" ", ""))
    ok = ok and rel_target(pe, 0x6F2C3365) == 0x6F76E060
    rep.check(ok, "C6 Play 面成功支序字节复钉：6f29f8c0([ebx+0x2e4])→6f281680→6f281460(ecx=0,edx=2)→[C4 串]→6f29a860→6f29a520→vt+0xd4→6f1bb730→6f76e060(ecx=路径,edx=&w3i[-0x3994],{&out1[-0x39b8],&out2[-0x39a4],0}＝E-0165 事实② 站表对合)",
              "sites 0x6f2c3295..0x6f2c3365")

    # C7 逐槽循环字节＋ECX 源＝prologue 存 this＋Ordinal_403 双标签
    ok = rd_bytes(pe, 0x6F2C3192, 8) == bytes.fromhex("8bd9 899d58c6ffff".replace(" ", ""))
    ok = ok and rd_bytes(pe, 0x6F2C3380, 25) == bytes.fromhex(
        "8b8564c6ffff 83c008 03c7 50 8b8558c6ffff 56 8b88e4020000".replace(" ", ""))
    ok = ok and rd_bytes(pe, 0x6F2C3399, 5) == bytes.fromhex("e8d29efdff") and rel_target(pe, 0x6F2C3399) == SLOT_DISPATCH
    ok = ok and rd_bytes(pe, 0x6F2C33A6, 20) == bytes.fromhex("8b8564c6ffff 85c0 740f 6a00 6afe 686890b86f 50".replace(" ", ""))
    ok = ok and rd_bytes(pe, 0x6F2C33BF, 20) == bytes.fromhex("8b8550c6ffff 85c0 740f 6a00 6afe 684c90b86f 50".replace(" ", ""))
    ok = ok and rd_bytes(pe, 0x6F2C33BA, 1) == b"\xe8" and rd_bytes(pe, 0x6F2C33D3, 1) == b"\xe8"
    rep.check(ok, "C7 循环体字节：count=[ebp-0x39a0]（out2 域）/表=[ebp-0x399c]（out2[2]）/SetText 串=record+8+i*0x6c/循环 ECX=[[ebp-0x39a8]+0x2e4]（0x6f2c3194 prologue 存 this＝非出参域写＝[this+0x2e4] TeamSetup pane）/Ordinal_403 双 RTTI 标签 {0x6fb89068 ForceData 于 [ebp-0x399c]＝out2 域, 0x6fb8904c PlayerData 于 [ebp-0x39b0]＝out1 域}",
              "loop 0x6f2c3380..0x6f2c33a4")

    # C8 体界表 int3 复核（int3 可判体端界 ∈{end, end+1}；紧排无 pad 体 int3 短读＝盲区，以 REA 体界为权威）
    ok = True
    blind = []
    for va, end in sorted(BODY.items()):
        got_end = int3_end(pe, va)
        if got_end < end:
            blind.append(va)
        elif got_end not in (end, end + 1):
            ok = False
    expected_blind = [0x6F1C71C0, 0x6F1C9940, 0x6F281330, 0x6F281770, 0x6F283E00, 0x6F2BD430, 0x6F2CC180]
    ok = ok and blind == expected_blind
    rep.check(ok, "C8 宿主体界 int3 复核＝int3 可判体端界全一致（∈{REA 端,REA 端+1}）；七紧排无 pad 宿主 {0x6f1c71c0,0x6f1c9940,0x6f281330,0x6f281770,0x6f283e00,0x6f2bd430,0x6f2cc180} int3 短读＝盲区（R198 host_of 55 8B EC 盲区同族），以 REA menu-ev20b procedure_info 体界为权威",
              "blind=%s" % sorted(hex(v) for v in blind))

    rep.head("")
    rep.head("-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    rep.note("定谳：①FUN_6f2eb0a0（fill_band 对应体）四通道全谱＝E8 恰 1 站 0x6f2bd92b∈FUN_6f2bd430 CLoading ctor 近战路门臂／E9 零/dword 零＝非虚分派非死代码非间接形——「fill_band 零生产调用点」成因定性＝产品侧编排接线缺口（唯一生产站＝装载屏构造近战路分支，门 [stat+0xa0]>>9 在档 E-0287 增补二）。②FUN_6f29d270 体级翻面＝42B 界检查逐槽 SetText 分派壳（[+0x17c] 计数门/[+0x180] 8B 步长表 entry[i]+4→CTextFrame::SetText），非「0x6c→9B 记录转换」——e0287 消费注记三未决 4 与消费注记二未决 5 的该前置读法勘正；direct caller 全谱恰 1 站＝Skirmish Play 循环。③槽带初值来源链（Play 时刻）：FUN_6f2da110→FUN_6f2c3160→[TeamSetup 委托注册 6f29a860＋行创建 6f29a520＋vt+0xd4]→FUN_6f76e060(ecx=路径,edx=&w3i,{&out1,&out2,0})→out2 域＝'AUWEForceData' 表（count=[out2+4]/表=[out2+8]，0x6c 步长）→FUN_6f29d270(i, rec_i+8)→SetText＝TeamSetup 行 i 文本帧←ForceData 记录 +8 串（队伍名）；槽带 9B 记录域＝FUN_6f282b40(0,1,0) Play 时刻 0 槽复位＋fire（真填面＝-loadfile [ecx+0x264]/下载初始化 gate，三站全谱）；存档面归一＝FUN_6f22fb40（0001@7B→9B 尾标 1/100／0002@8B→9B 尾标 100，E-0109 对合；17 站全谱＋vt 槽15 承载）。④装载屏槽带行初值（name/team/race/handicap 显示面）＝FUN_6f2eb0a0 读 CGameState 槽表（FUN_6f1c3330 +0x58+i*4；+0x268∈{0,1}/+0x270/+0x278 属主），行发射 FUN_6f2ddcc0（E-0287 事实⑫–⑲ 在档）——CGameState 槽对象域的写方（联机/会话面）不在本窗四体内＝沿留。")

    out = "\n".join(rep.lines) + "\n"
    if mode == "write":
        if rep.failed:
            print("FAIL=%d -- 未写摘要" % rep.failed)
            sys.exit(1)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out.encode("utf-8"))
        print("WROTE %s PASS=%d FAIL=%d SKIP=%d" % (SUMMARY_OUT, rep.passed, rep.failed, rep.skipped))
    elif mode == "check":
        with open(SUMMARY_OUT, "rb") as f:
            prev = f.read()
        same = prev == out.encode("utf-8")
        print("CHECK %s" % ("SAME" if same else "DIFF"))
        sys.exit(0 if same else 1)
    else:
        print("PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))


if __name__ == "__main__":
    main()
