# probe_menu_ev19_a520_census.py v1 -- 菜单线纯取证（MENU-EV19 第二站余量定谳，2026-12-12）：
#   FUN_6f29a520（TeamSetup 行创建体，E-0277 事实②）全 caller 普查＋FUN_6f29a860（TeamSetup 委托注册体）
#   全谱＋屏 5 Skirmish 装载体负观察——零桥 byte-scan（复用 R194 五原语单源基建；零 REA job；零 War3.exe；
#   零运行期探针；零视觉判读；零 crates/ 触碰）：
#   ①E8+E9 双码＋.rdata/.data dword＋全节 dword 四通道全域普查＝6f29a520 E8 恰 3 站
#     {0x6f296ce0, 0x6f2bd223, 0x6f2c32d4}/E9 零/dword 零（无 vtable 槽/无 imm32 数据形）。
#   ②站1=8B 独立薄壳真函数 [0x6f296ce0,0x6f296ce8)=call FUN_6f29a520; ret 4（E-0273 case0 字节复钉）；
#     前置邻体 FUN_6f296cc0=[+0x160]/[+0x15c] 双写+尾跳 0x6f0bea90（独立函数非 case0 宿主）。
#   ③站2∈FUN_6f2bcd60 屏11 GameChatroom 装载体 [0x6f2bcd60,0x6f2bd28a)：mov ecx,[edi+0x1f8]→call 行创建
#     →call FUN_6f2e1400→and [0x6fb662e8],~1（E-0331 屏11 尾步序逐指令对合）。
#   ④站3∈FUN_6f2c3160 Skirmish Play 面 [0x6f2c3160,0x6f2c33f6)=662B（E-0338 G3 extent 全等）；委托注册站
#     0x6f2c32c9 相邻 11B、同 mov ecx,[ebx+0x2e4] 取 this。
#   ⑤FUN_6f29a860 E8 恰 2 站 {0x6f2910c0=槽55 薄壳（call 委托; mov eax,1; ret 8，体 13B）, 0x6f2c32c9}、
#     E9 零——委托注册仅屏装载与 Play 时刻两入口。
#   ⑥屏 5 装载体 FUN_6f2bfcd0 体 [0x6f2bfcd0,0x6f2bffc6) 零 6f29a520/零 6f29a860 站＝屏 5 浏览期不发生
#     TeamSetup 行创建/委托注册（R195 沿留普查闭合＝缺口判负）。
# 用法：
#   python -I evidence/parsers/probe_menu_ev19_a520_census.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/menu-ev19-a520-census.txt；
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
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "menu-ev19-a520-census.txt"))

ROW_MAKER = 0x6F29A520   # E-0277 事实② 行创建体
DELEGATE = 0x6F29A860    # E-0277 事实② TeamSetup 委托注册体

E8_STATIONS = [0x6F296CE0, 0x6F2BD223, 0x6F2C32D4]
DELEGATE_STATIONS = [0x6F2910C0, 0x6F2C32C9]

# 体界（int3 真体界原语；端=int3 起始）
BODY = {
    0x6F296CE0: 0x6F296CE8,   # 8B 薄壳（case0）
    0x6F296CC0: 0x6F296CDD,   # 前置邻体（独立函数）
    0x6F2BCD60: 0x6F2BD28A,   # 屏11 GameChatroom 装载体
    0x6F2C3160: 0x6F2C33F6,   # Skirmish Play 面（662B＝E-0338 G3 全等）
    0x6F2910C0: 0x6F2910CD,   # TeamSetup 槽55 薄壳（13B）
    0x6F2BFCD0: 0x6F2BFFC6,   # 屏 5 Skirmish 装载体
    0x6F296BB0: 0x6F296CBE,   # TeamSetup 槽3 handler（case 分派体）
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


def stations_in_window(pe, target, lo, hi):
    """[lo,hi) 窗内 E8/E9 站且解码目标==target。"""
    out = []
    for site in rel_callers(pe, target, 0xE8) + rel_callers(pe, target, 0xE9):
        if lo <= site < hi:
            out.append(site)
    return sorted(out)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    mode = "check" if "--check" in sys.argv else ("write" if "--write" in sys.argv else "run")
    dll_path = args[0] if args else os.path.normpath(os.path.join(
        HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
    pe = PE(dll_path)
    rep = Report()
    rep.head("# menu-ev19-a520-census -- MENU-EV19 第二站余量定谳（FUN_6f29a520 全 caller 普查；零桥 byte-scan；Game.dll）")
    rep.head("Game.dll sha256=" + GAME_DLL_SHA256)

    # G0 目标身份
    digest = hashlib.sha256(pe.raw).hexdigest()
    rep.check(digest == GAME_DLL_SHA256, "G0 Game.dll sha256 对基线", digest)

    # C1/C2/C3 全域普查四通道
    e8 = rel_callers(pe, ROW_MAKER, 0xE8)
    e9 = rel_callers(pe, ROW_MAKER, 0xE9)
    dr = data_refs(pe, ROW_MAKER)
    alldw = all_section_dwords(pe, ROW_MAKER)
    rep.check(e8 == E8_STATIONS, "C1 FUN_6f29a520 E8 恰 3 站",
              "%s" % [hex(s) for s in e8])
    rep.check(e9 == [], "C2 FUN_6f29a520 E9 零站", "%d 站" % len(e9))
    rep.check(dr == [] and alldw == [], "C3 dword 引用零（rdata/data＋全节含 .text 立即数形）",
              "rdata/data=%s all=%s" % ([hex(s) for s in dr], [hex(s) for s in alldw]))

    # C4 站1=8B 薄壳真函数＋前置邻体独立函数
    ok = rel_target(pe, 0x6F296CE0) == ROW_MAKER
    ok = ok and rd_bytes(pe, 0x6F296CE0, 8) == bytes.fromhex("e83b380000" + "c20400")
    ok = ok and rd_bytes(pe, 0x6F296CE8, 4) == b"\xcc" * 4
    ok = ok and rd_bytes(pe, 0x6F296CC0, 3) == b"\x55\x8b\xec"
    ok = ok and rd_bytes(pe, 0x6F296CC3, 10) == bytes.fromhex("c7816001000001000000")   # [+0x160]=1
    ok = ok and rd_bytes(pe, 0x6F296CCD, 10) == bytes.fromhex("c7815c01000001000000")   # [+0x15c]=1
    ok = ok and rd_bytes(pe, 0x6F296CD8, 1) == b"\xe9" and rel_target(pe, 0x6F296CD8) == 0x6F0BEA90
    ok = ok and rd_bytes(pe, 0x6F296CDD, 3) == b"\xcc" * 3
    rep.check(ok, "C4 站1＝8B 薄壳真函数（call 行创建; ret 4）＋邻体 FUN_6f296cc0 独立（双写+尾跳 6f0bea90）",
              "body=[0x6f296ce0,0x6f296ce8)")

    # C5 站2∈屏11 装载体：尾步序逐指令
    ok = rel_target(pe, 0x6F2BD223) == ROW_MAKER
    ok = ok and rd_bytes(pe, 0x6F2BD21D, 6) == bytes.fromhex("8b8ff8010000")            # mov ecx,[edi+0x1f8]
    ok = ok and rel_target(pe, 0x6F2BD218) == 0x6F0BD6B0
    ok = ok and rd_bytes(pe, 0x6F2BD228, 2) == b"\x8b\xcf"                              # mov ecx,edi
    ok = ok and rel_target(pe, 0x6F2BD22A) == 0x6F2E1400
    ok = ok and rd_bytes(pe, 0x6F2BD22F, 7) == bytes.fromhex("8325e862b66ffe")          # and [0x6fb662e8],~1
    rep.check(ok, "C5 站2∈FUN_6f2bcd60 屏11 尾步序（0bd6b0→行创建→2e1400→清挂起旗）",
              "host body=[0x6f2bcd60,0x6f2bd28a)")

    # C6 站3∈FUN_6f2c3160：extent 662B＋委托注册站相邻＋同 this 域
    ok = rel_target(pe, 0x6F2C32D4) == ROW_MAKER
    ok = ok and rd_bytes(pe, 0x6F2C32D4, 5) == bytes.fromhex("e84772fdff")
    ok = ok and rel_target(pe, 0x6F2C32C9) == DELEGATE
    ok = ok and rd_bytes(pe, 0x6F2C32C9, 5) == bytes.fromhex("e89275fdff")
    ok = ok and rd_bytes(pe, 0x6F2C32C3, 6) == bytes.fromhex("8b8be4020000")            # mov ecx,[ebx+0x2e4]（6f29a860 前）
    ok = ok and rd_bytes(pe, 0x6F2C32CE, 6) == bytes.fromhex("8b8be4020000")            # mov ecx,[ebx+0x2e4]（6f29a520 前）
    extent = BODY[0x6F2C3160] - 0x6F2C3160
    ok = ok and extent == 662
    rep.check(ok, "C6 站3∈FUN_6f2c3160（extent 662B＝E-0338 G3 全等；委托注册站相邻 11B；同 [ebx+0x2e4] this）",
              "stations 0x6f2c32c9/0x6f2c32d4")

    # C7 委托注册全谱＋槽55 薄壳字节
    d8 = rel_callers(pe, DELEGATE, 0xE8)
    d9 = rel_callers(pe, DELEGATE, 0xE9)
    ok = d8 == DELEGATE_STATIONS and d9 == []
    ok = ok and rd_bytes(pe, 0x6F2910C0, 13) == bytes.fromhex("e89b970000" + "b801000000" + "c20800")
    ok = ok and rd_bytes(pe, 0x6F2910CD, 3) == b"\xcc" * 3
    rep.check(ok, "C7 FUN_6f29a860 E8 恰 2 站＋槽55 薄壳 13B（call 委托; mov eax,1; ret 8）",
              "E8=%s E9=%d" % ([hex(s) for s in d8], len(d9)))

    # C8 体界全表＋屏 5 负观察
    ok = True
    for va, end in sorted(BODY.items()):
        got = int3_end(pe, va)
        if got != end:
            ok = False
    ok = ok and stations_in_window(pe, ROW_MAKER, 0x6F2BFCD0, 0x6F2BFFC6) == []
    ok = ok and stations_in_window(pe, DELEGATE, 0x6F2BFCD0, 0x6F2BFFC6) == []
    rep.check(ok, "C8 体界表 int3 复核＋屏5 装载体 [0x6f2bfcd0,0x6f2bffc6) 零站负观察",
              "bodies=%s" % {hex(k): hex(v) for k, v in sorted(BODY.items())})

    # C9 三站宿主归属（库内三面对合）
    ok = (0x6F296CE0 <= 0x6F296CE0 < BODY[0x6F296CE0]
          and 0x6F2BCD60 <= 0x6F2BD223 < BODY[0x6F2BCD60]
          and 0x6F2C3160 <= 0x6F2C32D4 < BODY[0x6F2C3160]
          and 0x6F2910C0 <= 0x6F2910C0 < BODY[0x6F2910C0]
          and 0x6F2C3160 <= 0x6F2C32C9 < BODY[0x6F2C3160]
          and 0x6F296BB0 < 0x6F296CE0)  # case0 薄壳位于槽3 handler 体界之后的独立函数
    rep.check(ok, "C9 站宿主归属＝库内三面对合（E-0273 case0/E-0331 屏11/E-0338 G3 Play）", "attribution exact")

    rep.head("")
    rep.head("-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    rep.note("定谳：FUN_6f29a520 全 caller 普查＝E8 恰 3 站/E9 零/dword 零（无 vtable 槽/无 imm 数据形）＝三站全谱；"
             "委托注册 FUN_6f29a860 E8 恰 2 站＝仅屏装载（槽55 薄壳 0x6f2910c0）与 Play 时刻（FUN_6f2c3160）两入口；"
             "屏 5 Skirmish 装载体 FUN_6f2bfcd0 域内零行创建站零委托注册站⇒屏 5 浏览期不发生 TeamSetup 行创建/委托注册，"
             "行创建全谱＝屏11 进入装载序直调＋Skirmish Play 时刻＋TeamSetup 槽3 case0 事件重建三处"
             "（R195 消费注记二沿留普查闭合＝缺口判负）。")

    out = "\n".join(rep.lines) + "\n"
    if mode == "write":
        if rep.failed:
            print("FAIL=%d -- 未写摘要" % rep.failed)
            sys.exit(1)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out.encode("utf-8"))
        print("WROTE %s (%d B) PASS=%d FAIL=%d SKIP=%d" % (
            SUMMARY_OUT, len(out.encode("utf-8")), rep.passed, rep.failed, rep.skipped))
    elif mode == "check":
        raw = open(SUMMARY_OUT, "rb").read()
        same = raw.decode("utf-8") == out
        print("CHECK %s" % ("IDENTICAL" if same else "DIFFERS"))
        if not same:
            sys.exit(1)
    else:
        print(out)
        print("-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
        sys.exit(1 if rep.failed else 0)


if __name__ == "__main__":
    main()
