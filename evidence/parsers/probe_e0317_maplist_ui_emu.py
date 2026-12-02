# probe_e0317_maplist_ui_emu.py v1 -- E-0317 Skirmish 地图列表行渲染/点击导航/MapInfoPane 全链
#   静态字节校验 + Unicorn 真字节执行台对拍探针（零桥、零启动 War3.exe、双跑同哈希）。
# 覆盖（M18 消费刀前置面；含 E-0316① Skirmish 偏好基址 0x42 勘正与 E-0243 未决① 闭环）：
#   Q1: CSkirmish::slot55 (0x6f2bfcd0) 偏好基址 0x42 / LMCreate 0x44 / BNCreate 0x46 字节直证
#       ＋ FUN_6f29b820（自动装载＋失败回落选首非目录项＋滚对位）Unicorn 真字节执行
#   Q2: FUN_6f292200 合法选中谓词 ＋ Skirmish case8 FUN_6f2d9970（选中→MapInfoPane::SetMapPath
#       ＋tick/路径缓存；无效/目录→Clear＋隐藏 TeamSetup）Unicorn 真字节执行
#   Q3: CMapList::vt[3] (0x6f2966d0) 双击跳转表（0..4→基类Play，5→下行，6→上级）＋ Backspace 上级
#       ＋ FUN_6f292190 目录上行（深度1清串/深度>1去末段/深度0早退）Unicorn 真字节执行
#   Q4: CMapListBoxItem::vt[70/71/72] (0x6f2a1020/0x6f29cf60/0x6f291ec0) 行数据绑定/图标表7项/
#       玩家数角标显隐/选中高亮 0x990000ff＋四色规则（普通/聚焦选中/上级/版本不符）Unicorn 真字节执行
#   Q5: CMapInfoPane 14 帧绑定 (0x6f2be7a0)＋图标表（MaxPlayers×3/Auth×4）＋UNKNOWNMAP_*×5
#       ＋ SetMapPath(0x6f2e74c0)/Clear(0x6f2b1530)/Tick 200ms 防抖门(0x6f2d8330) Unicorn 真字节执行
# 用法：
#   python -I probe_e0317_maplist_ui_emu.py <Game.dll> <out.txt>
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = __file__.replace("/", "\\").rsplit("\\", 1)[0]
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def r32(m, va):
    return struct.unpack("<I", m.mu.mem_read(va, 4))[0]


def w32(m, va, v):
    m.mu.mem_write(va, struct.pack("<I", v & 0xFFFFFFFF))


def rstr(m, va, maxlen=260):
    b = bytes(m.mu.mem_read(va, maxlen))
    i = b.find(b"\0")
    if i >= 0:
        b = b[:i]
    return b.decode("ascii", "replace")


def alloc_cstr(m, s):
    b = s.encode("ascii") + b"\0"
    p = m.alloc(len(b))
    m.mu.mem_write(p, b)
    return p


class Report:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.failed = 0

    def line(self, s=""):
        self.lines.append(s)

    def check(self, tag, cond, detail=""):
        if cond:
            self.passed += 1
            self.lines.append(f"  [PASS] {tag}" + (f" ({detail})" if detail else ""))
        else:
            self.failed += 1
            self.lines.append(f"  [FAIL] {tag}" + (f" ({detail})" if detail else ""))


def parse_pe(blob):
    e_lfanew = struct.unpack_from("<I", blob, 0x3C)[0]
    nsec = struct.unpack_from("<H", blob, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", blob, e_lfanew + 20)[0]
    ib = struct.unpack_from("<I", blob, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    secs = []
    for i in range(nsec):
        s = blob[tbl + 40 * i : tbl + 40 * (i + 1)]
        vsize, vaddr, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((ib + vaddr, vsize, raw, rsize))
    return secs


def va2off(secs, va):
    for sva, vsz, raw, rs in secs:
        if sva <= va < sva + min(vsz, rs):
            return raw + (va - sva)
    return None


def pe_cstr(blob, secs, va):
    o = va2off(secs, va)
    if o is None:
        return None
    end = blob.find(b"\x00", o, o + 200)
    return blob[o:end].decode("ascii", "replace")


def new_machine(dll_path):
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    return m


# ---------------------------------------------------------------------------
# Q1: 偏好基址三屏直证 + FUN_6f29b820 自动装载/回落首非目录项
# ---------------------------------------------------------------------------
def run_q1(blob, secs, dll_path, rep):
    rep.line("[Q1] Skirmish/LMCreate/BNCreate pref_id bases + FUN_6f29b820 autoload/fallback")
    b_skir = blob[va2off(secs, 0x6F2BFFA1) : va2off(secs, 0x6F2BFFA4)]
    b_lmcr = blob[va2off(secs, 0x6F2BDD50) : va2off(secs, 0x6F2BDD53)]
    b_bncr = blob[va2off(secs, 0x6F2B8F81) : va2off(secs, 0x6F2B8F84)]
    rep.check("Q1-S1 Skirmish slot55 pref base=0x42", b_skir == b"\x8d\x41\x42", b_skir.hex())
    rep.check("Q1-S2 LMCreate slot55 pref base=0x44", b_lmcr == b"\x8d\x41\x44", b_lmcr.hex())
    rep.check("Q1-S3 BNCreate slot55 pref base=0x46", b_bncr == b"\x8d\x41\x46", b_bncr.hex())

    vt_o = va2off(secs, 0x6F9843A4)
    s3 = struct.unpack_from("<I", blob, vt_o + 3 * 4)[0]
    s55 = struct.unpack_from("<I", blob, vt_o + 55 * 4)[0]
    rep.check("Q1-S4 CSkirmish vt[3]=0x6f2d2ec0 & vt[55]=0x6f2bfcd0",
              s3 == 0x6F2D2EC0 and s55 == 0x6F2BFCD0, f"{s3:#x}/{s55:#x}")

    # Q1-E1: FUN_6f29b820 当 FUN_6f2a16f0 返 1（偏好命中）→ 不走回落
    m = new_machine(dll_path)
    calls = []

    def h_load_pref(m_, ab):
        pid, store, auto = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        calls.append(("load_pref", pid, store, auto))
        return (3, 1)

    m.add_func_hook(0x6F2A16F0, h_load_pref)
    m.add_func_hook(0x6F29B710, lambda m_, ab: (calls.append(("scroll",)), (0, 0))[1])
    obj = m.alloc(0x700)
    w32(m, obj + 0x65C, 0x43)
    m.call(0x6F29B820, ecx=obj)
    rep.check("Q1-E1 autoload hit: calls FUN_6f2a16f0(0x43,0,1) & no fallback",
              calls == [("load_pref", 0x43, 0, 1)], repr(calls))

    # Q1-E2: FUN_6f29b820 当 FUN_6f2a16f0 返 0 → 跳 type=6/5，选中 idx=2 并调 FUN_6f29b710
    m = new_machine(dll_path)
    calls = []

    def h_load_pref_fail(m_, ab):
        pid, store, auto = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        calls.append(("load_pref", pid, store, auto))
        return (3, 0)

    m.add_func_hook(0x6F2A16F0, h_load_pref_fail)
    m.add_func_hook(0x6F29B710, lambda m_, ab: (calls.append(("scroll",)), (0, 0))[1])
    stub_sel = m.alloc(16)
    m.mu.mem_write(stub_sel, b"\xc2\x08\x00")

    def h_sel(m_, ab):
        idx, notify = struct.unpack("<II", m_.mu.mem_read(ab, 8))
        calls.append(("select", idx, notify))
        return (2, 1)

    m.add_func_hook(stub_sel, h_sel)
    vt = m.alloc(0x200)
    w32(m, vt + 0x14C, stub_sel)

    obj = m.alloc(0x700)
    w32(m, obj, vt)
    w32(m, obj + 0x65C, 0x43)
    nodes = [m.alloc(16) for _ in range(3)]
    ents = [m.alloc(0x80) for _ in range(3)]
    for i, tp in enumerate([6, 5, 0]):
        w32(m, ents[i] + 0x48, tp)
        w32(m, nodes[i] + 8, ents[i])
        w32(m, nodes[i] + 4, nodes[i + 1] if i < 2 else 0)
    w32(m, obj + 0x1EC, nodes[0])
    m.call(0x6F29B820, ecx=obj)
    rep.check("Q1-E2 autoload miss: skips type=6/5, selects idx=2 (notify=1) + scroll",
              calls == [("load_pref", 0x43, 0, 1), ("select", 2, 1), ("scroll",)], repr(calls))


# ---------------------------------------------------------------------------
# Q2: FUN_6f292200 谓词 + Skirmish case8 FUN_6f2d9970 + FUN_6f2b3500 分流
# ---------------------------------------------------------------------------
def run_q2(dll_path, rep):
    rep.line("[Q2] FUN_6f292200 selection predicate + Skirmish case8 FUN_6f2d9970")

    def run_pred(entry_type):
        m = new_machine(dll_path)
        obj = m.alloc(0x300)
        if entry_type is not None:
            wrap = m.alloc(16)
            ent = m.alloc(0x100)
            w32(m, ent + 0x48, entry_type)
            w32(m, wrap + 8, ent)
            w32(m, obj + 0x1F4, wrap)
        return m.call(0x6F292200, ecx=obj)[0]

    rep.check("Q2-E1 FUN_6f292200(none)=0", run_pred(None) == 0)
    rep.check("Q2-E2 FUN_6f292200(type=5 dir)=0", run_pred(5) == 0)
    rep.check("Q2-E3 FUN_6f292200(type=6 up)=0", run_pred(6) == 0)
    rep.check("Q2-E4 FUN_6f292200(type=0 map)=1", run_pred(0) == 1)
    rep.check("Q2-E5 FUN_6f292200(type=1 ums)=1", run_pred(1) == 1)

    # Q2-E6: Skirmish case8 有效选中 → SetMapPath(path) + tick=[+0x168] + path=[+0x16c]
    m = new_machine(dll_path)
    events = []
    m.add_func_hook(0x6F30D840, lambda m_, ab: (0, 0))
    m.add_func_hook(0x6F154D30, lambda m_, ab: (0, 0x123456))

    def h_strcpy(m_, ab):
        dst, src, cap = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        s = rstr(m_, src, cap).encode("ascii")[: cap - 1] + b"\0"
        m_.mu.mem_write(dst, s)
        return (3, len(s) - 1)

    m.add_func_hook(0x6F120634, h_strcpy)
    m.add_func_hook(0x6F023E00, lambda m_, ab: (0, 0xCAFE))
    m.add_func_hook(0x6F025930, lambda m_, ab: (2, 1))

    def h_set_map(m_, ab):
        p = r32(m_, ab)
        events.append(("SetMapPath", m_.mu.reg_read(xr.UC_X86_REG_ECX), rstr(m_, p)))
        return (1, 0)

    m.add_func_hook(0x6F2E74C0, h_set_map)
    m.add_func_hook(0x6F2B1530, lambda m_, ab: (events.append(("Clear", m_.mu.reg_read(xr.UC_X86_REG_ECX))), (0, 0))[1])

    skir = m.alloc(0x400)
    mlist = m.alloc(0x700)
    mip = m.alloc(0x400)
    wrap = m.alloc(16)
    ent = m.alloc(0x280)
    path_s = r"Maps\FrozenThrone\(4)LostTemple.w3x"
    w32(m, ent + 0x48, 0)
    m.mu.mem_write(ent + 0x4C, path_s.encode("ascii") + b"\0")
    w32(m, wrap + 8, ent)
    w32(m, mlist + 0x1F4, wrap)
    w32(m, mlist + 0x65C, 0x43)
    w32(m, skir + 0x2E0, mlist)
    w32(m, skir + 0x2EC, mip)
    ret = m.call(0x6F2D9970, ecx=skir)[0]
    rep.check("Q2-E6 case8 valid map -> SetMapPath + tick + cached path",
              ret == 1 and events == [("SetMapPath", mip, path_s)]
              and r32(m, skir + 0x168) == 0x123456 and rstr(m, skir + 0x16C) == path_s,
              f"tick={r32(m, skir+0x168):#x} events={events}")

    # Q2-E7: Skirmish case8 目录选中（type=5）→ Clear + [+0x16c]="" + TeamSetup vt+0xd0 hide
    events.clear()
    w32(m, ent + 0x48, 5)
    m.mu.mem_write(skir + 0x16C, b"OLD\0")
    team = m.alloc(0x40)
    tvt = m.alloc(0x100)
    stub_hide = m.alloc(16)
    m.mu.mem_write(stub_hide, b"\xc3")
    m.add_func_hook(stub_hide, lambda m_, ab: (events.append(("HideTeam", m_.mu.reg_read(xr.UC_X86_REG_ECX))), (0, 0))[1])
    w32(m, tvt + 0xD0, stub_hide)
    w32(m, team, tvt)
    w32(m, skir + 0x2E4, team)
    ret2 = m.call(0x6F2D9970, ecx=skir)[0]
    rep.check("Q2-E7 case8 dir entry -> Clear + clear cached path + hide TeamSetup",
              ret2 == 1 and events == [("Clear", mip), ("HideTeam", team)]
              and bytes(m.mu.mem_read(skir + 0x16C, 1)) == b"\0",
              repr(events))


# ---------------------------------------------------------------------------
# Q3: CMapList::vt[3] (0x6f2966d0) 双击/Backspace 导航 + FUN_6f292190 目录上行
# ---------------------------------------------------------------------------
def run_q3(blob, secs, dll_path, rep):
    rep.line("[Q3] CMapList::vt[3] double-click/Backspace navigation + FUN_6f292190 dir-up")
    jt = [struct.unpack_from("<I", blob, va2off(secs, 0x6F296760 + i * 4))[0] for i in range(7)]
    rep.check("Q3-S1 double-click jump table 0..4=base, 5=descend, 6=up",
              jt == [0x6F296752, 0x6F296752, 0x6F296752, 0x6F296752, 0x6F296752, 0x6F296721, 0x6F296740],
              [hex(x) for x in jt])

    def run_evt(ev_type, ev_key, entry_type, entry_alt="SubDir"):
        m = new_machine(dll_path)
        hit = []
        m.add_func_hook(0x6F0BE360, lambda m_, ab: (1, 1))

        def h_descend(m_, ab):
            p = r32(m_, ab)
            hit.append(("descend", rstr(m_, p)))
            return (1, 0)

        m.add_func_hook(0x6F2920F0, h_descend)
        m.add_func_hook(0x6F292190, lambda m_, ab: (hit.append(("dir_up",)), (0, 0))[1])
        m.add_func_hook(0x6F296640, lambda m_, ab: (hit.append(("base_evt",)), (1, 1))[1])
        obj = m.alloc(0x700)
        wrap = m.alloc(16)
        ent = m.alloc(0x280)
        w32(m, ent + 0x48, entry_type)
        m.mu.mem_write(ent + 0x150, entry_alt.encode("ascii") + b"\0")
        w32(m, wrap + 8, ent)
        w32(m, obj + 0x1F4, wrap)
        ev = m.alloc(0x40)
        w32(m, ev + 8, ev_type)
        w32(m, ev + 0x10, ev_key)
        m.call(0x6F2966D0, args=(ev,), ecx=obj)
        return hit

    rep.check("Q3-E1 dblclick type=5 -> descend(entry+0x150)",
              run_evt(4, 0, 5, "FrozenThrone") == [("descend", "FrozenThrone")])
    rep.check("Q3-E2 dblclick type=6 -> dir_up",
              run_evt(4, 0, 6) == [("dir_up",)])
    rep.check("Q3-E3 dblclick type=0 -> base CListBoxWar3::vt[3] (Play)",
              run_evt(4, 0, 0) == [("base_evt",)])
    rep.check("Q3-E4 Backspace (type=1 key=8) -> dir_up",
              run_evt(1, 8, 0) == [("dir_up",)])
    rep.check("Q3-E5 Backspace (type=3 key=8) -> dir_up",
              run_evt(3, 8, 0) == [("dir_up",)])

    def run_up(depth, sub):
        m = new_machine(dll_path)
        ops = []

        def h_strcpy(m_, ab):
            dst, src, cap = struct.unpack("<III", m_.mu.mem_read(ab, 12))
            s = rstr(m_, src, 260).encode("ascii") + b"\0"
            m_.mu.mem_write(dst, s)
            ops.append(("clear",))
            return (3, len(s) - 1)

        m.add_func_hook(0x6F120634, h_strcpy)

        def h_strip(m_, ab):
            p = m_.mu.reg_read(xr.UC_X86_REG_ECX)
            ops.append(("strip", rstr(m_, p)))
            return (0, 0)

        m.add_func_hook(0x6F154270, h_strip)
        obj = m.alloc(0x700)
        w32(m, obj + 0x550, depth)
        m.mu.mem_write(obj + 0x44C, sub.encode("ascii") + b"\0")
        m.call(0x6F292190, ecx=obj)
        return r32(m, obj + 0x550), rstr(m, obj + 0x44C), r32(m, obj + 0x23C), r32(m, obj + 0x240), ops

    rep.check("Q3-E6 dir_up depth=0 early return", run_up(0, "") == (0, "", 0, 0, []))
    rep.check("Q3-E7 dir_up depth=1 -> depth=0, clear +0x44c, ready=1/1",
              run_up(1, "FrozenThrone\\") == (0, "", 1, 1, [("clear",)]))
    rep.check("Q3-E8 dir_up depth=2 -> depth=1, strip +0x44c, ready=1/1",
              run_up(2, "FrozenThrone\\Scenario\\") == (1, "FrozenThrone\\Scenario\\", 1, 1, [("strip", "FrozenThrone\\Scenario\\")]))


# ---------------------------------------------------------------------------
# Q4: CMapListBoxItem 图标表 7 项 + 五色表 + vt[70/71/72] 行渲染真字节对拍
# ---------------------------------------------------------------------------
def run_q4(blob, secs, dll_path, rep):
    rep.line("[Q4] CMapListBoxItem icon table (7), colors (5), pad (0.015f) + vt[70/71/72]")
    icons = [pe_cstr(blob, secs, struct.unpack_from("<I", blob, va2off(secs, 0x6F9757FC + i * 4))[0]) for i in range(7)]
    expect_icons = [
        r"ui\widgets\glues\icon-file-melee.blp",
        r"ui\widgets\glues\icon-file-ums.blp",
        r"ui\widgets\glues\icon-file-melee.blp",
        r"ui\widgets\glues\icon-file.blp",
        r"ui\widgets\glues\icon-file.blp",
        r"ui\widgets\glues\icon-folder.blp",
        r"ui\widgets\glues\icon-folder-up.blp",
    ]
    rep.check("Q4-S1 7-entry row icon table @ 0x6f9757fc", icons == expect_icons, f"n={len(icons)}")

    cols = {
        "sel_bg": struct.unpack_from("<I", blob, va2off(secs, 0x6FB68EC0))[0],
        "normal": struct.unpack_from("<I", blob, va2off(secs, 0x6FB68EC8))[0],
        "focused_sel": struct.unpack_from("<I", blob, va2off(secs, 0x6FB68ED0))[0],
        "parent_dir": struct.unpack_from("<I", blob, va2off(secs, 0x6FB68F5C))[0],
        "ver_mismatch": struct.unpack_from("<I", blob, va2off(secs, 0x6FB68F60))[0],
    }
    rep.check("Q4-S2 5 ARGB color globals",
              cols == {
                  "sel_bg": 0x990000FF,
                  "normal": 0xFFFFFFFF,
                  "focused_sel": 0xFFFFCC00,
                  "parent_dir": 0xFFAAAAAA,
                  "ver_mismatch": 0xFF666666,
              }, {k: hex(v) for k, v in cols.items()})
    pad_bits = struct.unpack_from("<I", blob, va2off(secs, 0x6F97B46C))[0]
    rep.check("Q4-S3 icon-text pad 0.015f (0x3c75c28f)", pad_bits == 0x3C75C28F, hex(pad_bits))

    def run_bind(entry_type, players, alt_text, ver_a=-1, ver_b=-1, prev_icon=99):
        m = new_machine(dll_path)
        obs = {}
        g_row_w = m.alloc(16)
        m.mu.mem_write(g_row_w, b"\xd9\x05" + struct.pack("<I", g_row_w + 8) + b"\xc3\x00" + struct.pack("<f", 0.30))
        g_ico_w = m.alloc(16)
        m.mu.mem_write(g_ico_w, b"\xd9\x05" + struct.pack("<I", g_ico_w + 8) + b"\xc3\x00" + struct.pack("<f", 0.02))
        vt_row = m.alloc(0x40); w32(m, vt_row + 0x18, g_row_w)
        vt_ico = m.alloc(0x40); w32(m, vt_ico + 0x18, g_ico_w)
        # FUN_6f0999d0 returns float in ST(0) (caller does fstp [esp]); stub pushes fldz + ret
        m.mu.mem_write(0x6F0999D0, b"\xd9\xee\xc3")
        m.add_func_hook(0x6F0999B0, lambda m_, ab: (0, 0xBEEF))

        def h_trunc(m_, ab):
            src = m_.mu.reg_read(xr.UC_X86_REG_ECX)
            # stack: [ab+0]=avail_w, [ab+4]=font_h, [ab+8]=out_buf, [ab+12]=cap
            w_bits, _fh, out_buf, cap = struct.unpack("<IIII", m_.mu.mem_read(ab, 16))
            obs["avail_w"] = round(struct.unpack("<f", struct.pack("<I", w_bits))[0], 4)
            s = rstr(m_, src).encode("ascii") + b"\0"
            m_.mu.mem_write(out_buf, s)
            return (4, 0)

        m.add_func_hook(0x6F2A2540, h_trunc)
        m.add_func_hook(0x6F0AA130, lambda m_, ab: (obs.__setitem__("text", rstr(m_, r32(m_, ab))), (1, 0))[1])
        m.add_func_hook(0x6F0AA0E0, lambda m_, ab: (obs.__setitem__("badge_val", r32(m_, ab)), (1, 0))[1])
        m.add_func_hook(0x6F0A62A0, lambda m_, ab: (obs.__setitem__("icon", rstr(m_, r32(m_, ab))), (5, 0))[1])
        m.add_func_hook(0x6F30E860, lambda m_, ab: (0, 0))

        badge = m.alloc(0x40); bvt = m.alloc(0x100)
        s_hide = m.alloc(8); m.mu.mem_write(s_hide, b"\xc3")
        s_show = m.alloc(8); m.mu.mem_write(s_show, b"\xc3")
        m.add_func_hook(s_hide, lambda m_, ab: (obs.__setitem__("badge_vis", False), (0, 0))[1])
        m.add_func_hook(s_show, lambda m_, ab: (obs.__setitem__("badge_vis", True), (0, 0))[1])
        w32(m, bvt + 0xD0, s_hide); w32(m, bvt + 0xD4, s_show); w32(m, badge, bvt)

        item = m.alloc(0x220)
        ico = m.alloc(0x100)
        txt = m.alloc(0x100)
        w32(m, item + 0xB4, vt_row)
        w32(m, ico + 0xB4, vt_ico)
        w32(m, item + 0x1E4, 1)
        w32(m, item + 0x1EC, txt)
        w32(m, item + 0x1F8, prev_icon)
        w32(m, item + 0x1FC, ico)
        w32(m, item + 0x200, badge)

        ent = m.alloc(0x280)
        w32(m, ent + 0x48, entry_type)
        m.mu.mem_write(ent + 0x150, alt_text.encode("ascii") + b"\0")
        w32(m, ent + 0x254, players)
        w32(m, ent + 0x260, ver_a & 0xFFFFFFFF)
        w32(m, ent + 0x264, ver_b & 0xFFFFFFFF)

        m.call(0x6F2A1020, args=(ent,), ecx=item)
        obs["color"] = r32(m, item + 0x204)
        obs["cached_type"] = r32(m, item + 0x1F8)
        return obs

    o0 = run_bind(0, 4, "(4)LostTemple")
    rep.check("Q4-E1 type=0 melee: avail_w=0.265, badge=4 shown, melee icon, white",
              o0["avail_w"] == 0.265 and o0["text"] == "(4)LostTemple"
              and o0.get("badge_val") == 4 and o0.get("badge_vis") is True
              and o0.get("icon") == r"ui\widgets\glues\icon-file-melee.blp"
              and o0["color"] == 0xFFFFFFFF, repr(o0))
    o5 = run_bind(5, 0, "FrozenThrone")
    rep.check("Q4-E2 type=5 folder: badge hidden, folder icon, white",
              o5.get("badge_vis") is False and o5.get("icon") == r"ui\widgets\glues\icon-folder.blp"
              and o5["color"] == 0xFFFFFFFF, repr(o5))
    o6 = run_bind(6, 0, "..")
    rep.check("Q4-E3 type=6 parent dir: badge hidden, folder-up icon, 0xffaaaaaa",
              o6.get("badge_vis") is False and o6.get("icon") == r"ui\widgets\glues\icon-folder-up.blp"
              and o6["color"] == 0xFFAAAAAA, repr(o6))
    ov = run_bind(0, 8, "RoCOnly", ver_a=0x1A)
    rep.check("Q4-E4 version mismatch (ver_a=0x1a != -1/0x1b) -> 0xff666666",
              ov["color"] == 0xFF666666, hex(ov["color"]))

    def run_sel(selected, focused):
        m = new_machine(dll_path)
        obs = {}
        m.add_func_hook(0x6F0AA210, lambda m_, ab: (obs.__setitem__("text_col", r32(m_, r32(m_, ab))), (1, 0))[1])
        bg = m.alloc(0x40); bgvt = m.alloc(0x100)
        sh = m.alloc(8); m.mu.mem_write(sh, b"\xc3")
        ss = m.alloc(8); m.mu.mem_write(ss, b"\xc3")
        m.add_func_hook(sh, lambda m_, ab: (obs.__setitem__("bg_vis", False), (0, 0))[1])
        m.add_func_hook(ss, lambda m_, ab: (obs.__setitem__("bg_vis", True), (0, 0))[1])
        w32(m, bgvt + 0xD0, sh); w32(m, bgvt + 0xD4, ss); w32(m, bg, bgvt)

        item = m.alloc(0x220)
        ivt = m.alloc(0x140)
        w32(m, ivt + 0x120, 0x6F291EC0)
        w32(m, item, ivt)
        w32(m, item + 0x20, 0xCAFE)
        w32(m, 0x6FBB9D98, 0xCAFE if focused else 0xDEAD)
        w32(m, item + 0x1EC, m.alloc(0x40))
        w32(m, item + 0x1F0, bg)
        w32(m, item + 0x204, 0xFFFFFFFF)
        m.call(0x6F29CF60, args=(selected,), ecx=item)
        return obs

    s1 = run_sel(1, True)
    s2 = run_sel(1, False)
    s0 = run_sel(0, True)
    rep.check("Q4-E5 vt[71] selected+focused -> bg shown + text 0xffffcc00",
              s1 == {"bg_vis": True, "text_col": 0xFFFFCC00}, repr(s1))
    rep.check("Q4-E6 vt[71] selected+unfocused -> bg shown + text 0xffffffff (vt[72])",
              s2 == {"bg_vis": True, "text_col": 0xFFFFFFFF}, repr(s2))
    rep.check("Q4-E7 vt[71] unselected -> bg hidden + text 0xffffffff (vt[72])",
              s0 == {"bg_vis": False, "text_col": 0xFFFFFFFF}, repr(s0))


# ---------------------------------------------------------------------------
# Q5: CMapInfoPane 图标表 + UNKNOWNMAP 键 + SetMapPath/Clear/Tick 200ms 防抖门
# ---------------------------------------------------------------------------
def run_q5(blob, secs, dll_path, rep):
    rep.line("[Q5] CMapInfoPane icon tables, UNKNOWNMAP keys + SetMapPath/Clear/Tick 200ms debounce")
    mp_icons = [pe_cstr(blob, secs, struct.unpack_from("<I", blob, va2off(secs, 0x6F97B948 + i * 4))[0]) for i in range(3)]
    rep.check("Q5-S1 MaxPlayersIcon 3-entry table @ 0x6f97b948",
              mp_icons == [
                  r"ui\widgets\glues\icon-file-melee.blp",
                  r"ui\widgets\glues\icon-file-ums.blp",
                  r"ui\widgets\battlenet\chaticons\bnet-unknown.blp",
              ], repr(mp_icons))
    auth_tbl = []
    for i in range(4):
        k, p = struct.unpack_from("<II", blob, va2off(secs, 0x6F97B954 + i * 8))
        auth_tbl.append((k, pe_cstr(blob, secs, p)))
    rep.check("Q5-S2 AuthIcon 4-entry table @ 0x6f97b954",
              auth_tbl == [
                  (0, r"ui\widgets\glues\Icon-Map-Authenticated.blp"),
                  (1, r"ui\widgets\glues\Icon-Map-Blizzard.blp"),
                  (3, r"ui\widgets\glues\Icon-Map-Unknown.blp"),
                  (4, r"ui\widgets\glues\Icon-Map-AuthentificationFail.blp"),
              ], f"n={len(auth_tbl)}")

    m = new_machine(dll_path)
    now = [1000]
    fired = []
    m.add_func_hook(0x6F154D30, lambda m_, ab: (0, now[0]))

    def h_strcpy(m_, ab):
        dst, src, cap = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        s = rstr(m_, src, cap).encode("ascii")[: cap - 1] + b"\0"
        m_.mu.mem_write(dst, s)
        return (3, len(s) - 1)

    m.add_func_hook(0x6F120634, h_strcpy)
    m.add_func_hook(0x6F2B35B0, lambda m_, ab: (fired.append(("LoadMapInfo", now[0])), (0, 0))[1])
    m.add_func_hook(0x6F0A2300, lambda m_, ab: (3, 0))

    pane = m.alloc(0x420)
    w32(m, pane + 0x3B8, 950)
    p_str = alloc_cstr(m, r"Maps\FrozenThrone\(4)LostTemple.w3x")
    m.call(0x6F2E74C0, args=(p_str,), ecx=pane)
    rep.check("Q5-E1 SetMapPath writes +0x198, refreshes +0x3b8=1000 (within 200ms), dirty +0x3a4=1",
              rstr(m, pane + 0x198) == r"Maps\FrozenThrone\(4)LostTemple.w3x"
              and r32(m, pane + 0x3B8) == 1000 and r32(m, pane + 0x3A4) == 1)

    now[0] = 1200
    m.call(0x6F2D8330, args=(0, 0, 0), ecx=pane)
    rep.check("Q5-E2 Tick at t=1200 (<= 1000+0xc8) does NOT fire LoadMapInfo", fired == [])

    now[0] = 1201
    m.call(0x6F2D8330, args=(0, 0, 0), ecx=pane)
    rep.check("Q5-E3 Tick at t=1201 (> 1000+0xc8) fires LoadMapInfo", fired == [("LoadMapInfo", 1201)])

    m = new_machine(dll_path)
    clr = []
    m.add_func_hook(0x6F0AA130, lambda m_, ab: (clr.append(("txt", m_.mu.reg_read(xr.UC_X86_REG_ECX), rstr(m_, r32(m_, ab)))), (1, 0))[1])
    m.add_func_hook(0x6F294F60, lambda m_, ab: (clr.append(("minimap", r32(m_, ab), r32(m_, ab + 4), r32(m_, ab + 8))), (3, 0))[1])
    pane = m.alloc(0x420)
    m.mu.mem_write(pane + 0x198, b"A\0"); m.mu.mem_write(pane + 0x29C, b"B\0")
    sh = m.alloc(8); m.mu.mem_write(sh, b"\xc3")
    m.add_func_hook(sh, lambda m_, ab: (clr.append(("hide", m_.mu.reg_read(xr.UC_X86_REG_ECX))), (0, 0))[1])
    ivt = m.alloc(0x100); w32(m, ivt + 0xD0, sh)
    frames = {}
    for off in [0x3BC, 0x3C0, 0x3C8, 0x3CC, 0x3E4, 0x3E8, 0x3EC, 0x3F0]:
        f = m.alloc(0x20); w32(m, f, ivt); w32(m, pane + off, f); frames[off] = f
    m.call(0x6F2B1530, ecx=pane)
    rep.check("Q5-E4 Clear zeroes +0x198/+0x29c, hides Auth+MaxPlayers icons, empties 5 texts + minimap",
              bytes(m.mu.mem_read(pane + 0x198, 1)) == b"\0" and bytes(m.mu.mem_read(pane + 0x29C, 1)) == b"\0"
              and clr == [
                  ("hide", frames[0x3BC]),
                  ("hide", frames[0x3C0]),
                  ("txt", frames[0x3C8], ""),
                  ("minimap", 0, 1, 0),
                  ("txt", frames[0x3E4], ""),
                  ("txt", frames[0x3E8], ""),
                  ("txt", frames[0x3EC], ""),
                  ("txt", frames[0x3F0], ""),
              ], f"n={len(clr)}")


def main():
    dll_path = sys.argv[1]
    out_path = sys.argv[2]
    blob = open(dll_path, "rb").read()
    sha = hashlib.sha256(blob).hexdigest()
    assert sha == GAME_DLL_SHA256, f"Game.dll sha256 mismatch: {sha}"
    secs = parse_pe(blob)

    rep = Report()
    rep.line("# E-0317 Skirmish MapListBox 行渲染·导航·MapInfoPane 全链真字节对拍摘要")
    rep.line(f"game_dll_sha256={sha}")
    rep.line()

    run_q1(blob, secs, dll_path, rep)
    rep.line()
    run_q2(dll_path, rep)
    rep.line()
    run_q3(blob, secs, dll_path, rep)
    rep.line()
    run_q4(blob, secs, dll_path, rep)
    rep.line()
    run_q5(blob, secs, dll_path, rep)
    rep.line()
    rep.line(f"SUMMARY passed={rep.passed} failed={rep.failed}")

    text = "\n".join(rep.lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"Wrote {out_path} ({rep.passed}/{rep.passed + rep.failed} PASS, sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()})")
    if rep.failed:
        for ln in rep.lines:
            if "[FAIL]" in ln:
                print(ln)
        sys.exit(1)


if __name__ == "__main__":
    main()
