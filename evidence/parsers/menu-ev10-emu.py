# -*- coding: utf-8 -*-
"""
menu-ev10-emu.py — MENU-EV10（E-0334 增补，2026-12-09）Unicorn 真字节执行对拍
基础设施复用 probe_e0334_menu_text_fonts_emu.py / menu-ev9-emu.py 同款替身策略；各节独立 Machine：
  E1  FUN_6f2a1f40（偏好 0x4e→ChatFont<pref>→回退版本化名解析原始名）真字节全分支矩阵：
      生效 [ChatFonts]（War3Patch 语料表）5 档 pref 0..4 全命中＋pref 5/9/0xff 越界回退
  E2  FUN_6f2a1ee0 键构造真字节：sprintf("%s%u","ChatFont",pref)（%u 变参＝prologue push ecx 溢出位）
      →FUN_6f02a420('ChatFonts', key, buf, size, 0) 五参实录
  E3  ChatFontCount 壳 FUN_6f2a1f90 真字节（edx=[0x6fb68fb0]/ecx=[0x6fb68fac]/push 0→FUN_6f02a380）
      经 fstp 落板读 ST0 返回位型
  E4  ChatFontDisplayName 键构造 FUN_6f2a1fb0 真字节（pref=1→"ChatFontDisplayName1"）
  E5  FUN_6f02a2f0（[FontHeights] 浮点读）真字节双支：命中透传 FUN_6f022010 ST0（0.015f 位型）＋
      缺键重载路径 FUN_6f18b030(&out,default) 管道（缺省实参实录与回读）
  E6  CTimerTextFrame 生命周期真字节：ctor FUN_6f289140 全链（FUN_6f0a9000 基 ctor＋双表写入＋
      FUN_6f7c0290([this+0x250])）／dtor FUN_6f289f20 成员销毁序／删除析构 0x6f28b090 池释放
      （tag 0x6f950b70）／slot3 0x6f296ca0 双支／FUN_6f289fb0 0x30 字节拷
用法：
  python -I evidence/parsers/menu-ev10-emu.py [--write|--check]
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev10-emu.txt")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import probe_e0334_menu_text_fonts_emu as e334  # noqa: E402
from uc_emu32 import xr  # noqa: E402

r32, rf32, w32, wf32, bits, cstr = e334.r32, e334.rf32, e334.w32, e334.wf32, e334.bits, e334.cstr

STATE = {"pass": 0, "fail": 0}
BUF = []
STUBS = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def quiet_boot():
    class _R:
        def check(self, c, l, d=""):
            if not c:
                raise RuntimeError("boot fail: %s %s" % (l, d))
    return e334.boot(GAME_DLL, _R())


def put_cstr(m, s):
    b = s.encode("latin-1") + b"\0"
    ptr = m.alloc(len(b))
    m.mu.mem_write(ptr, b)
    return ptr


def hook_resolve(m, table, log):
    """FUN_6f324ad0 本窗约定（FUN_6f2a1f40 回退站）：ecx=名串 VA、edx=0、栈 1 参=缓冲容量；
    返回 eax=实名串 VA（caller push eax 作 FUN_6f120634 源）。"""
    def impl(mc, ab):
        name = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        res = table.get(name, "")
        log.append((name, res))
        return 1, (put_cstr(mc, res) if res else 0)
    m.add_func_hook(0x6F324AD0, impl)


def hook_copy2(m):
    """FUN_6f120634（Ordinal_503）FUN_6f2a1f40 尾站约定：栈 2 参 (dst, src)——真拷 0x104 字节。"""
    def impl(mc, ab):
        dst, src = r32(mc, ab), r32(mc, ab + 4)
        data = bytes(mc.mu.mem_read(src, 0x104))
        mc.mu.mem_write(dst, data)
        return 2, dst
    m.add_func_hook(0x6F120634, impl)


def hook_faketables(m, loaded=False):
    """FUN_6f04efb0（槽 0xd 管理器）与 FUN_6f021fb0（装载态）替身：合成 mgr/ctx。
    loaded=True ⇒ ctx 旗标非零（走已装载支）；False ⇒ 全零（走缺键重载支）。"""
    mgr = m.alloc(16)
    w32(m, mgr, 0x11110001)
    w32(m, mgr + 4, 0)
    ctx = m.alloc(16)
    w32(m, ctx + 4, 1 if loaded else 0)
    w32(m, ctx + 8, 0)
    m.add_func_hook(0x6F04EFB0, lambda mc, ab: (0, mgr))
    m.add_func_hook(0x6F021FB0, lambda mc, ab: (0, ctx))
    return mgr, ctx


def patch_fld_ret(m, va, slot, ret_n):
    """把函数首字节改为 `fld dword [slot]; ret ret_n`（浮点桩）。"""
    m.mu.mem_write(va, b"\xd9\x05" + struct.pack("<I", slot) + b"\xc2" + struct.pack("<H", ret_n))


def patch_ret(m, va, ret_n, eax=0):
    m.mu.mem_write(va, b"\xb8" + struct.pack("<I", eax) + b"\xc2" + struct.pack("<H", ret_n))


def patch_ret0_nostack(m, va):
    m.mu.mem_write(va, b"\x31\xc0\xc3")


def call_fstp(m, entry, args=(), ecx=None, edx=None):
    """执行 entry 并把 ST(0) fstp 到落板，返回位型 u32。
    栈参在蹦床体内压入（m.call 的 [esp]=MAGIC 约定下，被调方 ret n 清栈后恰好回到蹦床）。"""
    out = m.alloc(4)
    code = m.alloc(0x40)

    def imm(v):
        return int(v) & 0xFFFFFFFF if isinstance(v, int) else bits(v)
    pushes = b"".join(b"\x68" + struct.pack("<I", imm(v)) for v in reversed(args))
    call_site = code + len(pushes)
    body = (pushes + b"\xe8" + struct.pack("<i", entry - (call_site + 5))
            + b"\xd9\x1d" + struct.pack("<I", out) + b"\xc3")
    m.mu.mem_write(code, body)
    m.call(code, ecx=ecx, edx=edx)
    return bits(rf32(m, out))


def load_chatfonts_corpus():
    """读 War3Patch 生效 MiscUI.txt 的 [ChatFonts] 表（真语料）。"""
    import probe_e0130_mpq_effective as e130_  # noqa
    import probe_e0167_fdf_panels as mpqmod_  # noqa
    tables = e334.load_explode_tables()
    ar = mpqmod_.Archive(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "War3Patch.mpq"))
    raw, _ = e334.read_any(ar, "UI\\MiscUI.txt", tables)
    txt = raw.decode("utf-8-sig", "replace")
    fonts, disp = {}, {}
    for line in txt.splitlines():
        s = line.split("//")[0].strip()
        if "=" not in s:
            continue
        k, v = s.split("=", 1)
        k, v = k.strip(), v.strip().strip('"')
        if len(k) == 9 and k.startswith("ChatFont") and k[8:].isdigit():
            fonts[k] = v
        elif k.startswith("ChatFontDisplayName"):
            disp[k] = v
    return fonts, disp


def sec_e1():
    p("\n## E1. FUN_6f2a1f40 真字节全分支矩阵（生效 [ChatFonts] 5 档＋越界回退）")
    fonts, _ = load_chatfonts_corpus()
    m = quiet_boot()
    hook_sprintf(m)
    pref_val = [0]
    skin_log = []
    chat_table = {("ChatFonts", k): v for k, v in sorted(fonts.items())}
    m.add_func_hook(0x6F023E00, lambda mc, ab: (0, 0x22220000))

    def pref_read(mc, ab):
        assert r32(mc, ab) == 0x4E
        w32(mc, r32(mc, ab + 4), pref_val[0])
        return 2, 1

    def cfg_read(mc, ab):
        sec = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        key = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX))
        dst, cap = r32(mc, ab), r32(mc, ab + 4)
        val = chat_table.get((sec, key))
        if val is None:
            return 3, 0
        raw = val.encode("latin-1")[:cap - 1] + b"\0"
        mc.mu.mem_write(dst, raw)
        return 3, 1

    m.add_func_hook(0x6F023ED0, pref_read)
    m.add_func_hook(0x6F02A420, cfg_read)
    hook_resolve(m, {"MasterFont": "Fonts\\dfst-m3u.ttf"}, skin_log)
    hook_copy2(m)
    buf = m.alloc(0x104)
    rows = (
        (0, "Fonts\\dfst-m3u.ttf", False),
        (1, "Fonts\\dffn_b31.ttf", False),
        (2, "Fonts\\frizqt__.ttf", False),
        (3, "Fonts\\tt5500m_.ttf", False),
        (4, "Fonts\\DFHeiMd.ttf", False),
        (5, "Fonts\\dfst-m3u.ttf", True),
        (9, "Fonts\\dfst-m3u.ttf", True),
        (0xFF, "Fonts\\dfst-m3u.ttf", True),
    )
    for idx, want, expect_fallback in rows:
        pref_val[0] = idx
        skin_log.clear()
        m.mu.mem_write(buf, b"\0" * 0x104)
        m.call(0x6F2A1F40, ecx=buf, edx=0x104)
        chk("E1.pref_%d" % idx,
            cstr(m, buf) == want and (len(skin_log) == (1 if expect_fallback else 0)),
            "偏好 0x4e=%d → %r（ChatFonts 表命中=%s，回退版本化名解析原始名=%s）"
            % (idx, cstr(m, buf), not expect_fallback, expect_fallback))
    STUBS.append("E1：FUN_6f023e00/6f023ed0（偏好替身）、FUN_6f02a420（真语料 [ChatFonts] 表替身）、"
                 "FUN_6f324ad0/6f1205d4 替身；FUN_6f2a1f40/FUN_6f2a1ee0 全真字节")


def hook_sprintf(m):
    """Storm!578 / 0x6f1205d4 简易 snprintf 替身：%s%u（cdecl——调用方自 add esp，%u 变参＝
    prologue push ecx 溢出位）。返回 argc=0（不动栈）。"""
    def impl(mc, ab):
        dst, cap = r32(mc, ab), r32(mc, ab + 4)
        fmt = cstr(mc, r32(mc, ab + 8))
        arg1 = cstr(mc, r32(mc, ab + 12))
        val = r32(mc, ab + 16)
        out = (fmt.replace("%s", arg1) % val) if "%u" in fmt else fmt.replace("%s", arg1)
        raw = out.encode("latin-1")[:cap - 1] + b"\0"
        mc.mu.mem_write(dst, raw)
        return 0, len(raw) - 1
    m.add_func_hook(0x6F1205D4, impl)


def sec_e2():
    p("\n## E2. FUN_6f2a1ee0 键构造真字节（sprintf %%s%%u 的 %%u 变参＝prologue push ecx 溢出位）")
    fonts, _ = load_chatfonts_corpus()
    m = quiet_boot()
    hook_sprintf(m)
    log = []

    def cfg_read(mc, ab):
        sec = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        key = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX))
        dst, cap = r32(mc, ab), r32(mc, ab + 4)
        log.append((sec, key))
        val = fonts.get(key)
        if val is None:
            return 3, 0
        mc.mu.mem_write(dst, val.encode("latin-1")[:cap - 1] + b"\0")
        return 3, 1

    m.add_func_hook(0x6F02A420, cfg_read)
    buf = m.alloc(0x104)
    for pref, want_key, want_val in ((0, "ChatFont0", fonts["ChatFont0"]),
                                     (1, "ChatFont1", fonts["ChatFont1"]),
                                     (4, "ChatFont4", fonts["ChatFont4"]),
                                     (255, "ChatFont255", None)):
        log.clear()
        m.mu.mem_write(buf, b"\0" * 0x104)
        m.call(0x6F2A1EE0, args=(0x104,), ecx=pref, edx=buf)
        got = cstr(m, buf)
        chk("E2.pref_%d" % pref,
            log == [("ChatFonts", want_key)] and (got == want_val if want_val else got == ""),
            "pref=%d → FUN_6f02a420('ChatFonts', %r)（五参：buf=0x104 槽位），buf 回读 %r"
            % (pref, want_key, got))
    STUBS.append("E2：FUN_6f1205d4（sprintf 替身，%%u 取溢出位 ecx）、FUN_6f02a420 表替身；"
                 "FUN_6f2a1ee0 全真字节")


def sec_e3():
    p("\n## E3. ChatFontCount 壳 FUN_6f2a1f90 真字节（edx=[0x6fb68fb0]/ecx=[0x6fb68fac]/push 0→"
      "FUN_6f02a380→ST0）")
    m = quiet_boot()
    slot = m.alloc(4)
    wf32(m, slot, 5.0)
    patch_fld_ret(m, 0x6F02A380, slot, 4)
    st = call_fstp(m, 0x6F2A1F90)
    chk("E3.count_wrapper",
        st == bits(5.0),
        "壳真字节（edx=[0x6fb68fb0]='ChatFontCount'/ecx=[0x6fb68fac]='ChatFonts'/push 0 由静态 "
        "S1.count_shell 字节钉承载）经 FUN_6f02a380 落板桩读 ST0 位型=0x%08x（5.0f=0x%08x）"
        % (st, bits(5.0)))
    STUBS.append("E3：FUN_6f02a380（fld 5.0f; ret 4 落板）；FUN_6f2a1f90 全真字节")


def sec_e4():
    p("\n## E4. ChatFontDisplayName 键构造 FUN_6f2a1fb0 真字节（pref=1→\"ChatFontDisplayName1\"）")
    m = quiet_boot()
    hook_sprintf(m)
    log = []

    def cfg_read(mc, ab):
        sec = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        key = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX))
        dst, cap = r32(mc, ab), r32(mc, ab + 4)
        log.append((sec, key))
        mc.mu.mem_write(dst, b"X\0"[:cap - 1])
        return 3, 1

    m.add_func_hook(0x6F02A420, cfg_read)
    buf = m.alloc(0x104)
    m.call(0x6F2A1FB0, args=(0x104,), ecx=1, edx=buf)
    chk("E4.dispname_key",
        log == [("ChatFonts", "ChatFontDisplayName1")] and cstr(m, buf) == "X",
        "pref=1 → FUN_6f02a420('ChatFonts', 'ChatFontDisplayName1')（同槽 0xd 通道），buf 回写 %r"
        % cstr(m, buf))
    STUBS.append("E4：FUN_6f1205d4/6f02a420 替身；FUN_6f2a1fb0 全真字节")


def sec_e5():
    p("\n## E5. FUN_6f02a2f0（[FontHeights] 浮点读）真字节双支：命中透传 ST0＋缺键重载管道")
    m = quiet_boot()
    hook_faketables(m, loaded=True)
    sec_va = put_cstr(m, "FontHeights")
    key_va = put_cstr(m, "ChatroomChatEditBox")
    slot = m.alloc(4)
    wf32(m, slot, 0.015)
    patch_ret(m, 0x6F022250, 8, eax=1)      # 查表命中
    patch_fld_ret(m, 0x6F022010, slot, 0xC)  # 核读：fld 0.015f; ret 0xc
    st = call_fstp(m, 0x6F02A2F0, args=(0,), ecx=sec_va, edx=key_va)
    chk("E5.hit_passthrough",
        st == bits(0.015),
        "命中支：FUN_6f022010 ST0 透传位型=0x%08x（0.015f=0x3c75c28f，即语料 "
        "FontHeights\\ChatroomChatEditBox=0.015 的 f32 读法）" % st)

    m2 = quiet_boot()
    hook_faketables(m2)
    sec_va2 = put_cstr(m2, "FontHeights")
    key_va2 = put_cstr(m2, "MissingKeyProbe")
    log2 = []

    def loader_miss(mc, ab):
        entry = (mc.mu.reg_read(xr.UC_X86_REG_ECX), mc.mu.reg_read(xr.UC_X86_REG_EDX),
                 r32(mc, ab), r32(mc, ab + 4), rf32(mc, ab + 8))
        log2.append(entry)
        wf32(mc, r32(mc, ab + 4), rf32(mc, ab + 8))  # 重载失败把缺省实参写 &out（替身承载管道）
        return 3, 0

    patch_ret(m2, 0x6F022250, 8, eax=0)   # 查表未命中
    patch_ret0_nostack(m2, 0x6F18B1A0)    # 惰性装载失败
    m2.add_func_hook(0x6F18B030, loader_miss)
    st2 = call_fstp(m2, 0x6F02A2F0, args=(1.5,), ecx=sec_va2, edx=key_va2)
    ecx_v, edx_v, a0, a1, a2 = log2[0] if log2 else (None, None, None, None, None)
    chk("E5.miss_default",
        st2 == bits(1.5) and a0 == key_va2 and a1 != 0 and bits(a2) == bits(1.5),
        "缺键支：尾站 FUN_6f18b030 实录 (edx=0x%08x 节, key=0x%08x, &out=0x%08x, default=%s)；"
        "ST0 位型=0x%08x（缺省 1.5f=0x%08x）——[ebp-4] 缺省落点管道闭合"
        % (edx_v, a0, a1, a2, st2, bits(1.5)))
    STUBS.append("E5：FUN_6f022250（命中/未命中两替身）、FUN_6f022010（fld 0.015f; ret 0xc）、"
                 "FUN_6f18b1a0/6f18b030 替身（后者实录管道并写 &out=缺省）；FUN_6f02a2f0 全真字节")


def sec_e6():
    p("\n## E6. CTimerTextFrame 生命周期真字节（ctor 全链／dtor 序／删除析构／slot3 双支／0x30 拷）")
    m = quiet_boot()
    w32(m, 0x6FBE3B74, 0x11110000)
    w32(m, 0x6FBBD358, 600)
    ft_log = []
    m.add_func_hook(0x6F7C0290, lambda mc, ab: ft_log.append(("ctor", mc.mu.reg_read(xr.UC_X86_REG_ECX))) or (0, 0))
    m.add_func_hook(0x6F0A62A0, e334.ret0(5))
    m.add_func_hook(0x6F0BD630, e334.ret0(1))
    m.add_func_hook(0x6F0BD8A0, e334.ret0(6))
    m.add_func_hook(0x6F17FB90, e334.ret0(5))
    m.add_func_hook(0x6F392060, e334.ret0(1))
    parent = e334.new_parent(m)
    obj = m.alloc(0x278)
    m.call(0x6F289140, args=(parent,), ecx=obj)
    chk("E6.ctor_state",
        r32(m, obj) == 0x6F979FBC and r32(m, obj + 0xB4) == 0x6F97A0D0
        and r32(m, obj + 0x244) == 0 and r32(m, obj + 0x248) == 0 and r32(m, obj + 0x24C) == 0
        and ft_log == [("ctor", obj + 0x250)],
        "ctor FUN_6f289140 真字节终态：主表=0x6f979fbc 次表(+0xb4)=0x6f97a0d0 +0x244/248/24c=0；"
        "FUN_6f7c0290 实录 ecx=[this+0x250]=0x%08x" % (obj + 0x250))
    sub = r32(m, obj + 0x1F0)
    chk("E6.base_ctor_fields",
        r32(m, obj + 0x1F4) == 0xFFFFFFFF and r32(m, obj + 0x1F8) == 0xFFFFFFFF
        and r32(m, obj + 0x1FC) == 0xFFFFFFFF and r32(m, obj + 0x200) == 0xFF000000
        and bits(rf32(m, obj + 0x210)) == 0x3C75C28F and bits(rf32(m, obj + 0x214)) == 0xBC75C28F
        and sub != 0 and r32(m, sub) == 0 and r32(m, sub + 4) == 0,
        "基 ctor FUN_6f0a9000 真字节字段：+0x1f4/1f8/1fc=-1 +0x200=0xff000000 "
        "+0x210=0x3c75c28f(0.015f) +0x214=0xbc75c28f(-0.015f)；+0x1f0 池节点=0x%08x 双 dword 清零" % sub)

    # dtor FUN_6f289f20：成员销毁序
    m.add_func_hook(0x6F7C0420, lambda mc, ab: ft_log.append(("c0420", mc.mu.reg_read(xr.UC_X86_REG_ECX))) or (0, 0))
    m.add_func_hook(0x6F7C02E0, lambda mc, ab: ft_log.append(("c02e0", mc.mu.reg_read(xr.UC_X86_REG_ECX))) or (0, 0))
    m.add_func_hook(0x6F0A92B0, lambda mc, ab: ft_log.append(("base_dtor", mc.mu.reg_read(xr.UC_X86_REG_ECX))) or (0, 0))
    ft_log.clear()
    m.call(0x6F289F20, ecx=obj)
    chk("E6.dtor_seq",
        [(k, v) for k, v in ft_log] == [("c0420", obj + 0x250), ("c02e0", obj + 0x250),
                                        ("base_dtor", obj)],
        "dtor FUN_6f289f20 真字节实录：%s（成员 FUN_6f7c0420/6f7c02e0 均 ecx=[this+0x250]，"
        "基 dtor FUN_6f0a92b0 收尾）" % ft_log)

    # 删除析构 slot1：新对象全周期
    obj2 = m.alloc(0x278)
    m.call(0x6F289140, args=(parent,), ecx=obj2)
    free_log = []
    m.add_func_hook(0x6F1205CE, lambda mc, ab: free_log.append(
        (r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8), r32(mc, ab + 0xC))) or (4, 0))
    ft_log.clear()
    m.call(0x6F28B090, args=(1,), ecx=obj2)
    chk("E6.deleting_dtor",
        free_log == [(obj2, 0x6F950B70, 0xFFFFFFFF, 0)]
        and ("c0420", obj2 + 0x250) in ft_log and ("base_dtor", obj2) in ft_log,
        "slot1 0x6f28b090 真字节（flag=1）：FUN_6f1205ce 实录 %s（this, tag 0x6f950b70, -1, 0）＋"
        "dtor 链复跑" % free_log)

    # slot3 双支
    arg0 = m.alloc(8)
    w32(m, arg0 + 8, 0)
    h_log = []
    m.add_func_hook(0x6F299180, lambda mc, ab: h_log.append(mc.mu.reg_read(xr.UC_X86_REG_ECX)) or (0, 0))
    # else 支（arg[+8]==0→call FUN_6f299180）：helper 真体深（内含 Storm!578 域）——以 call 站址
    # 0x6f296cb5 的代码钩＋停机作「分支到达调用站」的机械证明，helper 本体不执行。
    hits = []
    _cb_hold = []

    def _stop_cb(mu, addr, size, ud):
        if addr == 0x6F296CB5:
            hits.append(addr)
            mu.emu_stop()
    import unicorn as _ucmod
    _h = m.mu.hook_add(_ucmod.UC_HOOK_CODE, _stop_cb, begin=0x6F296CB5, end=0x6F296CB5)
    reached = False
    try:
        m.call(0x6F296CA0, args=(arg0,), ecx=obj2)
    except Exception:
        reached = len(hits) == 1
    m.mu.hook_del(_h)
    w32(m, arg0 + 8, 5)
    h_log.clear()
    eax1, _ = m.call(0x6F296CA0, args=(arg0,), ecx=obj2)
    chk("E6.slot3_branches",
        reached and eax1 == 1 and h_log == [],
        "slot3 真字节双支：arg[+8]=0 → 分支到达 0x6f296cb5 调用站（call FUN_6f299180 机械命中，"
        "helper 真体不执行）；arg[+8]=5 → 直返 1（eax=0x%08x）且 helper 零调用" % eax1)

    # FUN_6f289fb0（非虚 0x30 字节拷）
    cp_log = []

    def cp_impl(mc, ab):
        dst, src, n = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        data = bytes(mc.mu.mem_read(src, n))
        mc.mu.mem_write(dst, data)
        cp_log.append((dst, src, n))
        return 3, dst

    m.add_func_hook(0x6F120634, cp_impl)
    srcbuf = m.alloc(0x30)
    m.mu.mem_write(srcbuf, bytes(range(0x30)))
    m.mu.mem_write(obj2, b"\0" * 0x30)
    m.call(0x6F289FB0, args=(srcbuf,), ecx=obj2)
    copied = bytes(mc2 := m.mu.mem_read(obj2, 0x30))
    chk("E6.settext_copy",
        cp_log == [(obj2, srcbuf, 0x30)] and copied == bytes(range(0x30)),
        "FUN_6f289fb0 真字节：FUN_6f120634 实录 (dst=this=0x%08x, src, 0x30)；0x30 字节回读全符"
        % obj2)
    STUBS.append("E6：FUN_6f7c0290/6f7c0420/6f7c02e0/6f0a92b0/6f1205ce/6f299180/6f120634 替身"
                 "（实录参数）＋E5 布局带替身；FUN_6f289140/6f289f20/6f28b090/6f296ca0/6f289fb0/"
                 "FUN_6f0a9000 基 ctor 全真字节")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    p("# MENU-EV10（E-0334 增补）Unicorn 真字节执行对拍")
    chk("E0.game_sha", sha == GAME_DLL_SHA256, "Game.dll sha256=%s" % sha)
    sec_e1()
    sec_e2()
    sec_e3()
    sec_e4()
    sec_e5()
    sec_e6()
    p("")
    p("替身清单：")
    for s in STUBS:
        p("  - %s" % s)
    p("")
    p("总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            print("存在 FAIL，拒绝写入摘要", file=sys.stderr)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(out)
        print("written %s (%d bytes)" % (SUMMARY_OUT, len(out.encode("utf-8"))))
    elif args.check:
        old = open(SUMMARY_OUT, "rb").read()
        new = out.encode("utf-8")
        if old == new:
            print("check MATCH (%d bytes)" % len(new))
        else:
            import difflib
            print("check MISMATCH")
            for ln in list(difflib.unified_diff(old.decode("utf-8").splitlines(),
                                                new.decode("utf-8").splitlines(),
                                                "stored", "current", lineterm=""))[:60]:
                print(ln)
            sys.exit(1)
    else:
        print(out)
    if STATE["fail"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
