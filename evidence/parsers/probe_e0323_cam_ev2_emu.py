# -*- coding: utf-8 -*-
"""E-0323 增补（CAM-EV2 2026-12-10）执行台探针（uc_emu32）：未决② 过场相机交接回调真字节 ＋ 未决③ 键名构造 Storm!578 全链真字节。

用法：
  python -I evidence/parsers/probe_e0323_cam_ev2_emu.py          # 运行并打印全部断言
  python -I evidence/parsers/probe_e0323_cam_ev2_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_cam_ev2_emu.py --check  # 校验摘要字节一致

只读盘面 Game.dll 1.27.0.52240 ＋ Storm.dll（f8f519cf…，零桥已定谳 #578=有界 vsprintf）。
零 REA job、零 crates/ 改动、零 War3.exe 启动或 attach；护栏＝FreeVirtualMemory<10GB 不开跑。
声明的替身（非行为主体，仅旁路载体 stat 面与边界投影，同 E-0323 A 系/CAM-EV 先例）：
  FUN_6f03b720（target Vec3 读→定值）、FUN_6f341a70（边界投影+地形采样→恒等回写）、
  FUN_6f03adf0（载体 stat 读→定值 zoffset）、FUN_6f03b630（target Vec3 写→捕获）、
  MSVCR120!_vsnprintf（CRT 格式化→python 等价实现；经 Storm.dll 真本体 IAT 槽注入）。
真字节主体：FUN_6f22f780（键名构造）→ 0x6f1205d4 → Storm!#578（0x1503ae30 断言+尾调）→
  0x1503a3f0（size 门+全局门+IAT 回落）；FUN_6f341c70（槽 4 朝向回调回退支）、
  FUN_6f341d10（槽 3 位置回调全管线）。
"""
import ctypes
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
_PYLIB = os.path.join(ROOT, ".local", "pylib")
if os.path.isdir(_PYLIB) and _PYLIB not in sys.path:
    sys.path.insert(0, _PYLIB)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402
from probe_e0323_camera_fog_emu import make_machine  # noqa: E402
from probe_e0323_camtw_emu import call_std  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-cam-ev2-emu.txt")
STORM_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
EXPECTED_STORM_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
STORM_BASE = 0x15000000
STORM_578_VA = 0x1503AE30
STORM_VSNPRINTF_IAT = 0x15041298
GAME_STORM_IAT_SLOT = 0x6F94E5C4
FN_KEY_FMT = 0x6F22F780
FN_ORIENT_CB = 0x6F341C70
FN_POS_CB = 0x6F341D10


def free_virtual_gb():
    class MEMORYSTATUSEX(ctypes.Structure):
        _fields_ = [("dwLength", ctypes.c_ulong), ("dwMemoryLoad", ctypes.c_ulong),
                    ("ullTotalPhys", ctypes.c_ulonglong), ("ullAvailPhys", ctypes.c_ulonglong),
                    ("ullTotalPageFile", ctypes.c_ulonglong), ("ullAvailPageFile", ctypes.c_ulonglong),
                    ("ullTotalVirtual", ctypes.c_ulonglong), ("ullAvailVirtual", ctypes.c_ulonglong),
                    ("ullAvailExtendedVirtual", ctypes.c_ulonglong)]
    st = MEMORYSTATUSEX()
    st.dwLength = ctypes.sizeof(st)
    ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(st))
    return st.ullAvailVirtual / (1024 ** 3)


def map_storm(m, storm_path):
    """把 Storm.dll 真本体并入同一仿真地址空间（首选基址 0x15000000；文件镜像即首选布局）。"""
    d = open(storm_path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    soi = struct.unpack_from("<I", d, e + 24 + 56)[0]
    img = (soi + 0xFFF) & ~0xFFF
    m.mu.mem_map(STORM_BASE, img)
    m.mu.mem_write(STORM_BASE, d[:0x400])
    tbl = e + 24 + optsz
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        if rsize:
            m.mu.mem_write(STORM_BASE + va, d[raw:raw + rsize])
    return img


def install_vsnprintf(m):
    """Storm!0x1503a3f0 的 IAT 回落槽（0x15041298＝MSVCR120!_vsnprintf）注入 python 等价实现。
    cdecl（0x1503a3f0 调用后 add esp,0x10 自清栈）→ argc=0。
    支持子集：%s / %d / %0Nd / %%；va_ptr 指向连续 dword 变参槽。"""
    idx = len(m.imp_names)
    stub_va = 0x20000000 + idx * 16
    m.imp_names.append(("MSVCR120.dll", "_vsnprintf"))
    m.w32(STORM_VSNPRINTF_IAT, stub_va)

    def _cstr(addr):
        out = bytearray()
        a = addr
        while True:
            ch = m.r(a, 1)
            if ch == b"\x00" or ch == b"":
                break
            out += ch
            a += 1
            if len(out) > 260:
                break
        return bytes(out)

    def _vsnprintf(mm, ab):
        dst, size, fmt_va, va_ptr = (mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12))
        fmt = _cstr(fmt_va)
        out = bytearray()
        vi = 0
        i = 0
        while i < len(fmt) and len(out) < size:
            ch = fmt[i:i + 1]
            if ch != b"%":
                out += ch
                i += 1
                continue
            j = i + 1
            zeros = False
            width = 0
            if fmt[j:j + 1] == b"0":
                zeros = True
                j += 1
            while fmt[j:j + 1].isdigit():
                width = width * 10 + int(fmt[j:j + 1])
                j += 1
            conv = fmt[j:j + 1]
            j += 1
            if conv == b"%":
                out += b"%"
            elif conv == b"s":
                out += _cstr(mm.r32(va_ptr + 4 * vi))
                vi += 1
            elif conv == b"d":
                v = struct.unpack("<i", struct.pack("<I", mm.r32(va_ptr + 4 * vi)))[0]
                vi += 1
                out += ((("%0" + str(width) + "d") if zeros and width else "%d") % v).encode("ascii")
            else:
                out += conv
            i = j
        tail = out[:max(size - 1, 0)]
        if size:
            mm.mu.mem_write(dst, bytes(tail) + b"\x00")
        return 0, len(tail)

    m.set_import(("MSVCR120.dll", "_vsnprintf"), _vsnprintf)


def main():
    lines = []
    emit = lines.append
    n_pass = 0
    n_fail = 0

    def chk(label, cond, detail=""):
        nonlocal n_pass, n_fail
        if cond:
            n_pass += 1
            emit("  [PASS] %s%s" % (label, (" — " + detail) if detail else ""))
        else:
            n_fail += 1
            emit("  [FAIL] %s%s" % (label, (" — " + detail) if detail else ""))

    emit("E-0323 增补 CAM-EV2 执行台探针（未决② 交接回调真字节 ＋ 未决③ Storm!578 键名构造全链）")
    gb = free_virtual_gb()
    chk("[0] 护栏 FreeVirtualMemory ≥ 10GB", gb >= 10.0, "%.1f GB" % gb)

    game = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    storm = PeImage(os.path.join(ROOT, STORM_REL))
    chk("Game.dll sha256", hashlib.sha256(game.data).hexdigest() == EXPECTED_GAME_SHA256)
    chk("Storm.dll sha256", hashlib.sha256(storm.data).hexdigest() == EXPECTED_STORM_SHA256)

    m = make_machine()
    map_storm(m, os.path.join(ROOT, STORM_REL))
    # Game IAT 槽 0x6f94e5c4（原 stub）改指 Storm!#578 真本体；Storm 自身 _vsnprintf 槽注入替身
    m.w32(GAME_STORM_IAT_SLOT, STORM_578_VA)
    install_vsnprintf(m)
    m.w32(0x6fbb81d4, 0)

    # ---------- V1 ③ 键名构造全链 ----------
    emit("")
    emit("[V1] ③ Button%02d 键名构造：FUN_6f22f780 → Storm!#578 → _vsnprintf（真字节链）")
    for idx, want in ((0, "Button00"), (1, "Button01"), (7, "Button07"),
                      (42, "Button42"), (99, "Button99"), (100, "Button100")):
        buf = m.alloc(0x104)
        call_std(m, FN_KEY_FMT, args=(0x104,), ecx=idx, edx=buf, cleanup=False)
        got = m.r(buf, 0x104).split(b"\x00", 1)[0].decode("ascii", "replace")
        chk("Button 键 idx=%d" % idx, got == want, "got=%r" % got)
    buf = m.alloc(0x104)
    call_std(m, FN_KEY_FMT, args=(0x104,), ecx=5, edx=buf, cleanup=False)
    rest = m.r(buf + 9, 0x104 - 9)
    chk("键尾 NUL 终止（idx=5 'Button05' 后全零）", rest == b"\x00" * len(rest))

    # ---------- V2 ② 槽 4 朝向回调回退支（全真字节，零替身） ----------
    emit("")
    emit("[V2] ② FUN_6f341c70 回退支（[cam+0x44]=0 → 拷 [cam+0x60..0x80] 36B 到出参）")
    cam = m.alloc(0x100)
    m.w32(cam, 0)  # +0x44 = 0（无锁定单位）等
    m.w32(cam + 0x44, 0)
    m.w32(cam + 0x48, 0)
    ident = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)
    m.wf(cam + 0x60, *ident)
    out = m.alloc(0x40)
    m.w32(out, 0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF,
          0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF)
    call_std(m, FN_ORIENT_CB, args=(0,), ecx=cam, edx=out, cleanup=False)
    got = m.rf(out, 9)
    chk("槽 4 回退＝36B 朝向矩阵拷贝", got == list(ident), "got=%s" % (got,))
    rz = (0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
    m.wf(cam + 0x60, *rz)
    m.w32(out, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    call_std(m, FN_ORIENT_CB, args=(0,), ecx=cam, edx=out, cleanup=False)
    got = m.rf(out, 9)
    chk("槽 4 回退第二向量（Rz 90° 行主序 9 float 原样透传）", got == list(rz), "got=%s" % (got,))

    # ---------- V3 ② 槽 3 位置回调（FUN_6f341d10 真体＋stat/边界替身） ----------
    emit("")
    emit("[V3] ② FUN_6f341d10 位置回调（替身：6f03b720 定值目标/6f341a70 恒等/6f03adf0 zoffset=12.5/6f03b630 捕获）")
    captured = []
    TARGET = (100.0, 200.0, 300.0)
    ZOFFSET = 12.5

    def hook_b720(mm, ab):
        p = mm.r32(ab)
        mm.wf(p, *TARGET)
        return 1, p

    def hook_identity(mm, ab):
        src, dst = mm.r32(ab), mm.r32(ab + 4)
        mm.w(dst, mm.r(src, 12))
        return 2, dst

    def hook_zoffset(mm, ab):
        p = mm.r32(ab)
        mm.wf(p, ZOFFSET)
        return 1, 0

    def hook_capture(mm, ab):
        p = mm.r32(ab)
        captured.append(mm.rf(p, 3))
        return 1, 0

    m.add_func_hook(0x6F03B720, hook_b720)
    m.add_func_hook(0x6F341A70, hook_identity)
    m.add_func_hook(0x6F03ADF0, hook_zoffset)
    m.add_func_hook(0x6F03B630, hook_capture)

    cam2 = m.alloc(0x200)
    m.w32(cam2 + 0x44, 0)     # 无锁定单位
    m.w32(cam2 + 0x48, 0)
    m.w32(cam2 + 0x1CC, 0)    # pan-with-z 未激活 → z += 载体读值支
    m.wf(cam2 + 0x50, 7.0, 8.0, 9.0)  # 偏移（解锁时不得施加）
    out3 = m.alloc(0x20)
    captured.clear()
    call_std(m, FN_POS_CB, args=(0,), ecx=cam2, edx=out3, cleanup=False)
    got = m.rf(out3, 3)
    exp = (TARGET[0], TARGET[1], TARGET[2] + ZOFFSET)
    chk("位置管线＝目标透传＋zoffset（x/y 无噪声偏置）", got == list(exp), "got=%s exp=%s" % (got, exp))
    chk("解锁时 +0x50..0x58 偏移未施加", got != [TARGET[0] + 7.0, TARGET[1] + 8.0, TARGET[2] + 9.0 + ZOFFSET])
    chk("FUN_6f03b630 写捕获＝出参一致", captured == [list(exp)], "cap=%s" % captured)
    out4 = m.alloc(0x20)
    call_std(m, FN_POS_CB, args=(0,), ecx=cam2, edx=out4, cleanup=False)
    got2 = m.rf(out4, 3)
    chk("第二次调用幂等（替身定值域内逐位同）", got2 == list(exp), "got=%s" % (got2,))

    emit("")
    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        out_path = os.path.join(ROOT, SUMMARY_REL)
        with open(out_path, "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        out_path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(out_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        ok = (disk == out_bytes) and (n_fail == 0)
        print("CHECK %s: %s (sha256=%s, PASS=%d FAIL=%d)" % (
            SUMMARY_REL, "OK" if ok else "MISMATCH", disk_sha, n_pass, n_fail))
        return 0 if ok else 1

    print(out_text)
    print("SHA256=%s" % out_sha)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
