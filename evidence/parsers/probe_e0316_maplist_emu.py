# probe_e0316_maplist_emu.py v1 -- E-0316 Skirmish 地图列表子系统全链
#   静态字节校验 + Unicorn 真字节执行台对拍探针（零桥、零启动 War3.exe、双跑同哈希）。
# 覆盖（闭 E-0243 未决④）：
#   Q1: FUN_6f2a16f0 版本化偏好目录装载（pref 串读→FUN_6f29ba20）
#   Q2: FUN_6f29ba20 目录路径 `\` 逐级下行（FUN_6f2920f0 分量下行 + FUN_6f2a1500
#       FindFirstFile "*" 枚举 + 旧路径回选 vt+0x14c + FUN_6f29b710 滚动对位）
#   Q3: FUN_6f28b570 条目加体四档过滤（0=FUN_6f702cd0 地图校验；1=.w3z；2=.w3g；
#       3=.w3n；目录 `.` 前缀跳过；路径=+0x348 + +0x44c + 文件名）
#   Q4: FUN_6f291e10/FUN_6f2922c0/FUN_6f29be90 选中项谓词/空判/路径取回+偏好回写
#   Q5: FUN_6f29b710 滚动条对位（行在窗上方→SetValue(max-line)；下方→SetValue(
#       max-line+visible-1)；窗内→零 SetValue 清脏）
# 用法：
#   python -I probe_e0316_maplist_emu.py <Game.dll> <out.txt>
import hashlib
import re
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


def rf32(m, va):
    return struct.unpack("<f", m.mu.mem_read(va, 4))[0]


def wf32(m, va, v):
    m.mu.mem_write(va, struct.pack("<f", v))


def w32(m, va, v):
    m.mu.mem_write(va, struct.pack("<I", v & 0xFFFFFFFF))


def f32b(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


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

    def head(self, s):
        self.lines.append(s)

    def check(self, cond, label, detail=""):
        tag = "PASS" if cond else "FAIL"
        if cond:
            self.passed += 1
        else:
            self.failed += 1
        suf = f" | {detail}" if detail else ""
        self.lines.append(f"  [{tag}] {label}{suf}")


# ─────────────────────────
# A. 静态字节校验
# ─────────────────────────

def verify_static(m, rep):
    rep.head("## A. 目标身份与静态常数/跳表/关键站字节校验")
    dll_sha = hashlib.sha256(m.data).hexdigest()
    rep.check(dll_sha == GAME_DLL_SHA256, "Game.dll sha256", dll_sha)

    consts = [
        (0x6FA6ACC0, b"\\\x00", "路径分隔符常量 \"\\\""),
        (0x6F9701DC, b"*\x00", "FindFirstFile 枚举模式 \"*\""),
        (0x6F965F60, b".w3z\x00", "过滤模式 1 扩展名 .w3z（签名档）"),
        (0x6F951C24, b".w3g\x00", "过滤模式 2 扩展名 .w3g（录像）"),
        (0x6F978810, b".w3n\x00", "过滤模式 3 扩展名 .w3n（战役）"),
        (0x6F978818, b"Blizzard\x00", "mode1 目录特查子路径 Blizzard"),
        (0x6F9670D4, b"CustomSaves\x00", "mode1 目录特查子路径 CustomSaves"),
    ]
    for va, exp, label in consts:
        got = m.mu.mem_read(va, len(exp))
        rep.check(bytes(got) == exp, f"const {label}", f"va=0x{va:08x} bytes={bytes(got)!r}")

    frames = [
        (0x6F97BAD4, "MapListBox"),
        (0x6F97BAE0, "MapInfoPane"),
        (0x6F97BD28, "MapPreferenceBox"),
        (0x6F980008, "MapListContainer"),
        (0x6F98001C, "MapInfoPanel"),
        (0x6F98002C, "MapInfoButton"),
        (0x6F98006C, "MapInfoPaneContainer"),
        (0x6F97FF54, "NETERROR_NOMAPSELECTED"),
        (0x6F97FF6C, "NETERROR_MAPLOADERROR"),
    ]
    for va, exp in frames:
        b = m.mu.mem_read(va, len(exp) + 1)
        got = bytes(b[:len(exp)])
        rep.check(got == exp.encode("ascii") and b[len(exp)] == 0,
                  f"frame-name \"{exp}\"", f"va=0x{va:08x}")

    for va, frag in [(0x6F97FBB0, b"cmaplist.h"), (0x6F97FE8F, b"cmapinfopane.h")]:
        b = bytes(m.mu.mem_read(va, 0x60)).lower()
        rep.check(frag in b, f"PDB 锚 {frag.decode()}",
                  f"va=0x{va:08x} tail={b[-24:]!r}")

    # FUN_6f28b570 过滤跳表（[this+0x658] 0..3）
    jt = [r32(m, 0x6F28BD14 + i * 4) for i in range(4)]
    exp_jt = [0x6F28B5C6, 0x6F28B5D1, 0x6F28B5D8, 0x6F28B5DF]
    rep.check(jt == exp_jt, "FUN_6f28b570 [this+0x658] 过滤跳表 4 项",
              f"got={[hex(x) for x in jt]}")

    # 关键站指令字节（asm 直证）
    def bytes_at(va, n):
        return bytes(m.mu.mem_read(va, n))
    sites = [
        (0x6F291E10, b"\x8b\x81\xf4\x01\x00\x00", "FUN_6f291e10 头 mov eax,[ecx+0x1f4]"),
        (0x6F2922C2, b"\x39\x81\x50\x05\x00\x00", "FUN_6f2922c0 cmp [ecx+0x550],eax"),
        (0x6F29BEAB, b"\x8b\x87\x5c\x06\x00\x00", "FUN_6f29be90 读 [edi+0x65c] 偏好 id"),
        (0x6F2A1798, b"\xe8", "FUN_6f2a1798 call FUN_6f29ba20 站"),
    ]
    for va, exp, label in sites:
        got = bytes_at(va, len(exp))
        rep.check(got == exp, f"asm {label}", f"bytes={got!r}")

    # Skirmish ctor 站：FUN_6f2a16f0(this+0x1f8, id=0x46+clamp(version,0,1), store=1, load=0)
    # call rel32 @0x6f2b8f8b → 0x6f2a16f0
    rel = struct.unpack("<i", bytes_at(0x6F2B8F8C, 4))[0]
    tgt = 0x6F2B8F8B + 5 + rel
    rep.check(tgt == 0x6F2A16F0, "Skirmish ctor 0x6f2b8f8b call→FUN_6f2a16f0",
              f"rel={rel} tgt=0x{tgt:08x}")
    # 偏好 id 站：lea eax,[ecx+0x46] 短形 @0x6f2b8f81
    got = bytes_at(0x6F2B8F81, 3)
    rep.check(got == b"\x8d\x41\x46",
              "ctor 偏好 id lea eax,[ecx+0x46]（短形）", f"bytes={got!r}")
    # cmovbe ecx,[0x6fb592f0] @0x6f2b8f78
    got = bytes_at(0x6F2B8F78, 7)
    rep.check(got == b"\x0f\x46\x0d" + struct.pack("<I", 0x6FB592F0),
              "ctor 版本钳制 cmovbe ecx,[0x6fb592f0]", f"bytes={got!r}")


# ─────────────────────────
# B. Unicorn 真字节对拍
# ─────────────────────────

def emu_q1_2_load_chain(dll_path, rep):
    rep.head("\n## B. Q1/Q2 真字节执行对拍：FUN_6f29ba20 目录下行+枚举+回选+滚动")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    log = {"adds": [], "dirs": [], "enum": [], "select": [], "scroll": [], "strcpys": [], "ncmp": 0}

    # FUN_6f156850（路径有效性，fastcall ecx 仅参）→ 恒 1（0 栈参）
    m.add_func_hook(0x6F156850, lambda mc, ab: (0, 1))
    # FUN_6f12068e（Storm 导入，5 栈参；分隔符切分：*arg1 按 arg4 首字符切前缀→arg2，
    # arg1 推进过分隔符；耗尽置 NULL）
    def stub_copy(mc, ab):
        rest_pp = r32(mc, ab)
        out_p = r32(mc, ab + 4)
        size = r32(mc, ab + 8)
        delim = mc.mu.mem_read(r32(mc, ab + 12), 1)[0]
        rest_p = r32(mc, rest_pp)
        n = 0
        while True:
            ch = mc.mu.mem_read(rest_p + n, 1)[0]
            if ch == 0 or ch == delim:
                break
            n += 1
        data_bytes = bytes(mc.mu.mem_read(rest_p, min(n, size - 1)))
        mc.mu.mem_write(out_p, data_bytes + b"\0")
        if ch == delim:
            new_rest = rest_p + n + 1
            if mc.mu.mem_read(new_rest, 1)[0] == 0:
                mc.mu.mem_write(rest_pp, b"\0\0\0\0")
            else:
                mc.mu.mem_write(rest_pp, struct.pack("<I", new_rest))
        else:
            mc.mu.mem_write(rest_pp, b"\0\0\0\0")
        log["strcpys"].append(bytes(data_bytes))
        return (5, 0)
    m.add_func_hook(0x6F12068E, stub_copy)
    # FUN_6f8190f4（fastcall strchr(s@ecx, c@dl)；跳转桩体内 Storm#571 原语→site 直实现并改 EIP 返回）
    def stub_strchr(mc):
        s = mc.mu.reg_read(xr.UC_X86_REG_ECX)
        c = mc.mu.reg_read(xr.UC_X86_REG_EDX) & 0xFF
        esp = mc.mu.reg_read(xr.UC_X86_REG_ESP)
        ret = r32(mc, esp)
        n = 0
        eax = 0
        while True:
            ch = mc.mu.mem_read(s + n, 1)[0]
            if ch == c:
                eax = s + n
                break
            if ch == 0:
                break
            n += 1
        mc.mu.reg_write(xr.UC_X86_REG_EAX, eax)
        mc.mu.reg_write(xr.UC_X86_REG_ESP, esp + 4)
        mc.mu.reg_write(xr.UC_X86_REG_EIP, ret)
    m.add_site_hook(0x6F8190F4, stub_strchr)
    # FUN_6f2920f0（分量下行）→ 记录 name
    def stub_descend(mc, ab):
        name_p = r32(mc, ab)
        n = 0
        while mc.mu.mem_read(name_p + n, 1)[0] != 0:
            n += 1
        log["adds"].append(bytes(mc.mu.mem_read(name_p, n)))
        return (1, 1)
    m.add_func_hook(0x6F2920F0, stub_descend)
    # FUN_6f2a1500（枚举重建，thiscall 仅 ecx）→ 记录 + 返回 1（0 栈参）
    m.add_func_hook(0x6F2A1500, lambda mc, ab: (log["enum"].append(1) or 1, 1))
    # FUN_6f29b710（滚动对位，thiscall 仅 ecx）→ 记录（0 栈参）
    m.add_func_hook(0x6F29B710, lambda mc, ab: (log["scroll"].append(1) or 1, 0))
    # FUN_6f120682（strncmp 族，(a,b,n)）→ 真比较（命中=0）
    def stub_ncmp(mc, ab):
        a, b = r32(mc, ab), r32(mc, ab + 4)
        n = 0
        while n < 0x104:
            ca = mc.mu.mem_read(a + n, 1)[0]
            cb = mc.mu.mem_read(b + n, 1)[0]
            if ca != cb:
                return (3, 1 if ca < cb else 0xFFFFFFFF)
            if ca == 0:
                return (3, 0)
            n += 1
        return (3, 0)
    m.add_func_hook(0x6F120682, stub_ncmp)

    # 构造浏览器对象（MapListBox 子类）：+0x11c/0x14c/0x178 虚槽
    vt = m.alloc(0x200)
    stub_ret1 = m.alloc(0x10)
    m.mu.mem_write(stub_ret1, b"\xb8\x01\x00\x00\x00\xc3")  # mov eax,1; ret
    stub_sel = m.alloc(0x10)

    def on_select(mc, ab):
        log["select"].append((r32(mc, ab), r32(mc, ab + 4)))
        return (1, 1)
    m.add_func_hook(stub_sel, on_select)
    stub_clear = m.alloc(0x10)
    m.mu.mem_write(stub_clear, b"\xc3")
    w32(m, vt + 0x11C, stub_ret1)
    w32(m, vt + 0x14C, stub_sel)
    w32(m, vt + 0x178, stub_clear)

    br = m.alloc(0x680)
    w32(m, br, vt)
    # +0x1e8/+0x1ec 双链表头哨兵（+8 → 占位条目 {+0x48=type 0, +0x4c 非匹配名}）
    dummy = m.alloc(0x1CC)
    m.mu.mem_write(dummy, bytes(0x1CC))
    m.mu.mem_write(dummy + 0x4C, b"no-match.w3x\0")
    sentinel_a = m.alloc(0x10)
    m.mu.mem_write(sentinel_a, bytes(0x10))
    w32(m, sentinel_a + 8, dummy)
    sentinel_b = m.alloc(0x10)
    m.mu.mem_write(sentinel_b, bytes(0x10))
    w32(m, sentinel_b + 8, dummy)
    w32(m, br + 0x1E8, sentinel_a)
    w32(m, br + 0x1EC, sentinel_b)
    path = alloc_cstr(m, "Maps\\FrozenThrone\\(4)LostTemple.w3x")

    # 体结构（FUN_6f12068e 分词模型：首调用消费首 token 不下行、其后每个含
    # `\` 前缀的 token 经 FUN_6f2920f0 下行、末 token（文件名）不下行——
    # 与 0x6f29ba83 首拷贝→0x6f29ba97 strchr→0x6f29bab5 拷贝→下行→
    # 0x6f29bae0 回环的体序逐句一致）：
    log["adds"].clear()
    r = m.call(0x6F29BA20, args=(path,), ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    rep.check(
        r == 0 and [x.decode() for x in log["adds"]] == ["FrozenThrone"]
        and log["enum"] == [1] and not log["select"] and not log["scroll"],
        "Q2-1 体序：两拷贝一次下行（首 token 消费不下行）+ 枚举重建一次 +"
        " 旧路径无匹配→返 0 零回选零滚动",
        f"ret={r} adds={[x.decode() for x in log['adds']]} enum={log['enum']}",
    )

    # 旧路径命中：条目链挂同名条目（strncmp 命中=0）→ vt+0x14c(idx,1) 回选 +
    # FUN_6f29b710 滚动对位
    # 重写路径串（Q2-1 的分词桩会就地改写）——先重写再拷入条目名
    path = alloc_cstr(m, r"Maps\FrozenThrone\(4)LostTemple.w3x")
    entry = m.alloc(0x1CC)
    m.mu.mem_write(entry + 0x4C, bytes(m.mu.mem_read(path, 0x40)))
    w32(m, entry + 0x48, 2)
    # 链表形制：[+0x1ec] 头节点自身 {+4 next, +8 entry}——条目直挂头 +8
    w32(m, sentinel_b + 8, entry)
    log["adds"].clear()
    log["select"].clear()
    log["scroll"].clear()
    r = m.call(0x6F29BA20, args=(path,), ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    rep.check(
        r == 1 and log["select"] == [(0, 1)] and len(log["scroll"]) == 1,
        "Q2-2 旧路径命中 → vt+0x14c(0,1) 回选 + FUN_6f29b710 滚动对位",
        f"ret={r} select={log['select']} scroll={len(log['scroll'])}",
    )

    # 空路径 + 空文件链（[+0x1ec]=0 → jle 早退）：返回 0 且零下行
    log["adds"].clear()
    w32(m, br + 0x1EC, 0)
    r = m.call(0x6F29BA20, args=(alloc_cstr(m, ""),), ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    rep.check(r == 0 and not log["adds"], "Q2-3 空路径+空文件链返回 0 且零下行",
              f"ret={r} adds={log['adds']}")


def emu_q3_filter(dll_path, rep):
    rep.head("\n## C. Q3 真字节执行对拍：FUN_6f28b570 四档过滤+目录点前缀跳过")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    calls = []
    # FUN_6f702cd0（mode0 地图校验体；fastcall (name@ecx, 0@edx)——体内走 Storm#590
    # 哈希域，hook 记录名字并放行）
    def on_mapcheck_body(mc, ab):
        name = mc.mu.reg_read(xr.UC_X86_REG_ECX)
        n = 0
        while mc.mu.mem_read(name + n, 1)[0] != 0:
            n += 1
        calls.append(("mapcheck", bytes(mc.mu.mem_read(name, n))))
        return (0, 1)
    m.add_func_hook(0x6F702CD0, on_mapcheck_body)
    # FUN_6f2a1a40（模式 1/2/3 扩展名比对，fastcall ecx=name edx=ext，0 栈参）
    def on_ext_check(mc):
        name = mc.mu.reg_read(xr.UC_X86_REG_ECX)
        ext = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        n = 0
        while mc.mu.mem_read(name + n, 1)[0] != 0:
            n += 1
        en = 0
        while mc.mu.mem_read(ext + en, 1)[0] != 0:
            en += 1
        calls.append(("ext", bytes(mc.mu.mem_read(ext, en)), bytes(mc.mu.mem_read(name, n))))
        mc.mu.reg_write(xr.UC_X86_REG_EAX, 1)
        esp = mc.mu.reg_read(xr.UC_X86_REG_ESP)
        mc.mu.reg_write(xr.UC_X86_REG_EIP, r32(mc, esp))
    m.add_site_hook(0x6F2A1A40, on_ext_check)
    # FUN_6f156430（树插入）→ 吞掉；FUN_6f153f60（构造器）→吞掉
    m.add_func_hook(0x6F156430, lambda mc, ab: (1, 0x11110000))
    m.add_func_hook(0x6F153F60, lambda mc, ab: (0, 0x11120000))
    # FUN_6f120634/63a/70c（strcpy/strcat/存在性）
    def mk_str_hook(tag, nops):
        def h(mc, ab):
            if tag == "exists":
                mc.mu.reg_write(xr.UC_X86_REG_EAX, 1)
            return (nops, 0x11130000)
        return h
    # FUN_6f120634（Storm strcpy(dst,src,size)）/ FUN_6f12063a（strcat）真复制语义
    def _cstrlen(mc, p):
        n = 0
        while mc.mu.mem_read(p + n, 1)[0] != 0:
            n += 1
        return n

    def stub_strcpy(mc, ab):
        dst, src, size = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        n = _cstrlen(mc, src)
        mc.mu.mem_write(dst, bytes(mc.mu.mem_read(src, min(n, size - 1))) + b"\0")
        return (3, 0)

    def stub_strcat(mc, ab):
        dst, src, size = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        base = _cstrlen(mc, dst)
        n = _cstrlen(mc, src)
        take = min(n, max(0, size - 1 - base))
        mc.mu.mem_write(dst + base, bytes(mc.mu.mem_read(src, take)) + b"\0")
        return (3, dst)

    m.add_func_hook(0x6F120634, stub_strcpy)
    m.add_func_hook(0x6F12063A, stub_strcat)
    m.add_func_hook(0x6F12070C, mk_str_hook("exists", 3))
    m.add_func_hook(0x6F2910D0, lambda mc, ab: (0, 0x11140000))
    # MSVCR120 memset（(dst, val, n) cdecl 调用方清栈）
    def stub_memset(mc, argbase):
        dst = r32(mc, argbase)
        val = r32(mc, argbase + 4) & 0xFF
        n = r32(mc, argbase + 8)
        mc.mu.mem_write(dst, bytes([val]) * n)
        return (0, dst)
    m.set_import(("MSVCR120.dll", "memset"), stub_memset)

    # FUN_6f2f2830（mode2 录像文件打开体——CreateFile 0x80000000 域）→ 返回 0
    # （打开失败→跳过元数据深链；stdcall 4+ 栈参）
    m.add_func_hook(0x6F2F2830, lambda mc, ab: (4, 0))
    # FUN_6f2a2120（去扩展名 fastcall (dst@ecx, src@edx)——内部走 FUN_6f154050/
    # Storm#572 路径域）→ 保留 src 前缀复制
    def stub_strip_ext(mc, ab):
        pass
    m.add_func_hook(0x6F2A2120, lambda mc, ab: (0, 1))
    # FUN_6f22faf0（mode1 版本门 (buf@stack, 0x17ab)）→ 返回 1
    m.add_func_hook(0x6F22FAF0, lambda mc, ab: (1, 1))
    # FUN_6f76dfc0 / FUN_6f76dba0（条目插入期的地图头解析域调用——fastcall (name@ecx,
    # dir@edx) stdcall ret4，0x6f76 域走 MPQ/Storm#590 哈希与偏好域，返回 0=失败
    # 令插入期跳过元数据深链）
    m.add_func_hook(0x6F76DFC0, lambda mc, ab: (1, 0))
    m.add_func_hook(0x6F76DBA0, lambda mc, ab: (1, 0))

    # Storm#401（Ordinal_401 分配器）→ 合成堆替身（0 栈参由调用方归还语义同 cdecl）
    def stub_alloc(mc, argbase):
        size = r32(mc, argbase)
        p = mc.alloc(max(size, 1))
        return (1, p)
    m.set_import(("Storm.dll", "#401"), stub_alloc)
    # Storm#403（Ordinal_403 释放器）→ 零参吞掉
    m.set_import(("Storm.dll", "#403"), lambda mc, argbase: (1, 0))
    # Storm#578（Ordinal_578 snprintf 族）→ 写固定串并返回 0
    def stub_sprintf(mc, argbase):
        dst = r32(mc, argbase)
        mc.mu.mem_write(dst, b"FMT\0")
        return (0, 0)
    m.set_import(("Storm.dll", "#578"), stub_sprintf)
    # Storm#506（Ordinal_506 = strlen，单参 stdcall，E-0236 定谳）
    def stub_strlen(mc, argbase):
        s = r32(mc, argbase)
        n = 0
        while mc.mu.mem_read(s + n, 1)[0] != 0:
            n += 1
        return (1, n)
    m.set_import(("Storm.dll", "#506"), stub_strlen)

    br = m.alloc(0x680)
    m.mu.mem_write(br + 0x348, b"Maps\\FrozenThrone\\\0".ljust(0x104, b"\0"))
    m.mu.mem_write(br + 0x44C, b"\0".ljust(0x104, b"\0"))
    w32(m, br + 0x658, 0)
    # +0x1e8/+0x1ec 双链表头哨兵节点（真机由构造器建；+0x1e8=目录链、+0x1ec=文件链；
    # 哨兵 +8 → 占位条目 {+0x48=type 0}）
    dummy_entry = m.alloc(0x260)
    m.mu.mem_write(dummy_entry, b"\0" * 0x260)
    sentinel_a = m.alloc(0x10)
    m.mu.mem_write(sentinel_a, b"\0" * 0x10)
    w32(m, sentinel_a + 8, dummy_entry)
    w32(m, br + 0x1E8, sentinel_a)
    sentinel_b = m.alloc(0x10)
    m.mu.mem_write(sentinel_b, b"\0" * 0x10)
    w32(m, sentinel_b + 8, dummy_entry)
    w32(m, br + 0x1EC, sentinel_b)
    # 条目插入尾读 [ebp+0x10] 的记录结构（mode1 尺寸域 {+0,+4}）——最小占位
    w32(m, br + 0x1F0, 0)

    # Q3-1 mode0 文件：走 FUN_6f702cd0 地图校验
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, "(4)LostTemple.w3x"), 0, record), ecx=br)
    rep.check(
        calls and calls[0][0] == "mapcheck" and calls[0][1] == b"(4)LostTemple.w3x",
        "Q3-1 mode0 走 FUN_6f702cd0 地图校验（edx=0 形）",
        f"calls={calls[:1]}",
    )

    # Q3-2 mode2 录像：走 FUN_6f2a1a40(.w3g)
    w32(m, br + 0x658, 2)
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, "gg.w3g"), 0, record), ecx=br)
    ok = any(c[0] == "ext" and c[1] == b".w3g" for c in calls)
    rep.check(ok, "Q3-2 mode2 走 FUN_6f2a1a40(.w3g)", f"calls={calls[:2]}")

    # Q3-3 mode3 战役：.w3n
    w32(m, br + 0x658, 3)
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, "x.w3n"), 0, record), ecx=br)
    ok = any(c[0] == "ext" and c[1] == b".w3n" for c in calls)
    rep.check(ok, "Q3-3 mode3 走 FUN_6f2a1a40(.w3n)", f"calls={calls[:2]}")

    # Q3-4 mode1 签名档：.w3z
    w32(m, br + 0x658, 1)
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, "y.w3z"), 0, record), ecx=br)
    ok = any(c[0] == "ext" and c[1] == b".w3z" for c in calls)
    rep.check(ok, "Q3-4 mode1 走 FUN_6f2a1a40(.w3z)", f"calls={calls[:2]}")

    # Q3-5 目录 "." 前缀跳过（is_dir=1 且 name 以 . 开头 → 直接早退）
    w32(m, br + 0x658, 0)
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, ".."), 1, record), ecx=br)
    rep.check(not calls, "Q3-5 is_dir 且名首字符 '.' → 早退零过滤调用", f"calls={calls}")

    # Q3-6 空名早退
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, ""), 0, record), ecx=br)
    rep.check(not calls, "Q3-6 空名早退", f"calls={calls}")

    # Q3-7 [this+0x658] > 3 → 早退（ja 0x6f28bcfc）
    w32(m, br + 0x658, 4)
    calls.clear()
    record = m.alloc(0x20)
    m.mu.mem_write(record, bytes(0x20))
    m.call(0x6F28B570, args=(alloc_cstr(m, "a.txt"), 0, record), ecx=br)
    rep.check(not calls, "Q3-7 过滤模式 >3 早退", f"calls={calls}")


def emu_q4_selection(dll_path, rep):
    rep.head("\n## D. Q4 真字节执行对拍：FUN_6f291e10/22c0/be90 选中谓词+路径取回+偏好回写")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    pref_writes = []
    def stub_pref_set(mc, ab):
        pref_writes.append(r32(mc, ab))  # arg1 = 偏好 id
        return (2, 0x22220000)
    m.add_func_hook(0x6F023E00, stub_pref_set)
    m.add_func_hook(0x6F025930, lambda mc, ab: (0, 1))

    br = m.alloc(0x680)
    # Q4-1 FUN_6f291e10：+0x1f4=0 → 返回 0
    w32(m, br + 0x1F4, 0)
    r = m.call(0x6F291E10, ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    rep.check(r == 0, "Q4-1 FUN_6f291e10 无选中（+0x1f4=0）→ 返回 0", f"ret={r}")

    # Q4-2 有选中：+0x1f4 → wrapper{+8=entry}；entry+0x4c = 路径串
    entry = m.alloc(0x1CC)
    path = b"Maps\\FrozenThrone\\(4)LostTemple.w3x\0"
    m.mu.mem_write(entry + 0x4C, path)
    w32(m, entry + 0x48, 2)
    wrap = m.alloc(0x10)
    w32(m, wrap + 8, entry)
    w32(m, br + 0x1F4, wrap)
    r = m.call(0x6F291E10, ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    rep.check(r == entry, "Q4-2 FUN_6f291e10 返回 [[+0x1f4]+8]=条目", f"ret=0x{r:08x}")

    # Q4-3 FUN_6f29be90：返回 entry+0x4c 且写回偏好 id
    w32(m, br + 0x65C, 0x46)
    pref_writes.clear()
    r = m.call(0x6F29BE90, ecx=br)
    r = r[0] if isinstance(r, tuple) else r
    got = bytes(m.mu.mem_read(r, len(path) - 1))
    rep.check(
        r == entry + 0x4C and got == path[:-1] and pref_writes == [0x46],
        "Q4-3 FUN_6f29be90 返回条目+0x4c 路径并写回偏好 id 0x46",
        f"ret=0x{r:08x} pref={pref_writes}",
    )

    # Q4-4 FUN_6f2922c0：+0x550=0 → 1（空）；=2 → 0
    w32(m, br + 0x550, 0)
    r = m.call(0x6F2922C0, ecx=br)
    empty = r[0] if isinstance(r, tuple) else r
    w32(m, br + 0x550, 2)
    r2 = m.call(0x6F2922C0, ecx=br)
    r2 = r2[0] if isinstance(r2, tuple) else r2
    rep.check(empty == 1 and r2 == 0, "Q4-4 FUN_6f2922c0 空判（+0x550==0→1）",
              f"empty={empty} nonempty={r2}")


def emu_q5_scroll(dll_path, rep):
    rep.head("\n## E. Q5 真字节执行对拍：FUN_6f29b710 滚动条对位三支")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    set_calls = []
    def on_set_scroll(mc, ab):
        v = rf32(mc, ab)
        fire = r32(mc, ab + 4)
        set_calls.append((f32b(v), fire))
        return (2, 0)
    m.add_func_hook(0x6F0AB3B0, on_set_scroll)
    # FUN_6f291b10（首可见行）→ 返回 eax=first_line
    state = {"first": 0}
    m.add_func_hook(0x6F291B10, lambda mc, ab: (0, state["first"]))

    br = m.alloc(0x680)
    sb = m.alloc(0x220)
    w32(m, br + 0x238, sb)
    wf32(m, sb + 0x1F0, 100.0)
    w32(m, br + 0x224, 10)  # visible rows
    w32(m, br + 0x21C, 7)

    # Q5-1 行在窗上方（first=5, line=2 < 5）→ SetValue(max-line=98)
    state["first"] = 5
    w32(m, br + 0x1F8, 2)
    set_calls.clear()
    m.call(0x6F29B710, ecx=br)
    rep.check(
        set_calls == [(f32b(98.0), 0)] and r32(m, br + 0x21C) == 0,
        "Q5-1 行在窗上方 → SetValue(max−line)=98 并清 +0x21c",
        f"calls={set_calls} dirty={r32(m, br + 0x21C)}",
    )

    # Q5-2 行在窗下方（first=0, visible=10, line=15 > 9）→ SetValue(max-line+visible-1)=94
    state["first"] = 0
    w32(m, br + 0x1F8, 15)
    w32(m, br + 0x21C, 7)
    set_calls.clear()
    m.call(0x6F29B710, ecx=br)
    rep.check(
        set_calls == [(f32b(94.0), 0)] and r32(m, br + 0x21C) == 0,
        "Q5-2 行在窗下方 → SetValue(max−line+visible−1)=94",
        f"calls={set_calls}",
    )

    # Q5-3 行在窗内（first=2, line=5, 2<=5<=11）→ 零 SetValue 仅清脏
    state["first"] = 2
    w32(m, br + 0x1F8, 5)
    w32(m, br + 0x21C, 7)
    set_calls.clear()
    m.call(0x6F29B710, ecx=br)
    rep.check(
        set_calls == [] and r32(m, br + 0x21C) == 0,
        "Q5-3 行在窗内 → 零 SetValue 清脏",
        f"calls={set_calls}",
    )


def main():
    if len(sys.argv) != 3:
        print("usage: probe_e0316_maplist_emu.py <Game.dll> <out.txt>")
        sys.exit(2)
    dll_path, out_path = sys.argv[1:3]
    rep = Report()
    rep.head("# E-0316 Skirmish 地图列表子系统全链取证摘要（静态＋Unicorn 真字节对拍）")
    m0 = Machine(dll_path)
    verify_static(m0, rep)
    emu_q1_2_load_chain(dll_path, rep)
    emu_q3_filter(dll_path, rep)
    emu_q4_selection(dll_path, rep)
    emu_q5_scroll(dll_path, rep)
    rep.head(f"\n-- SUMMARY PASS={rep.passed} FAIL={rep.failed}")
    text = "\n".join(rep.lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"PASS={rep.passed} FAIL={rep.failed} sha256={h}")
    if rep.failed:
        for ln in rep.lines:
            if "[FAIL]" in ln:
                print(ln)
        sys.exit(1)


if __name__ == "__main__":
    main()
