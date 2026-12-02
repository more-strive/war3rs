# probe_e0320_sp_pages_emu.py v1 -- E-0320 单人四子页共享列表与战役选择全链
#   静态字节校验 + Unicorn 真字节执行台对拍探针（零桥、零启动 War3.exe、双跑同哈希）。
# 覆盖（闭 E-0243 未决②③；M19 单人四子页写码消费前置面）：
#   Q1: FUN_6f2910d0 四模式目录根表（0=Maps\, 1=FUN_6f2a2070 三分支 Save 路径, 2=Replay\,
#       3=Campaigns\, >3 早退）Unicorn 真字节执行
#   Q2: FUN_6f29e5b0 共享列表初始化（+0x658/+0x244/+0x348/+0x44c 清空/+0x550=0/脏旗）
#       ＋ CMapList ctor 设 +0x65c=0x4f（不回写偏好）静态＋Unicorn 真字节执行
#   Q3: CustomCampaign(6) mode=3 / LoadSaved(14) mode=1 / ViewReplay(13) mode=2 三屏
#       slot55 字节直证（模式/事件 6→case2、事件 8→case0/count>1 选 1/面板特殊值）
#   Q4: CampaignMenu(7) slot55 (0x6f2bc760)：CampaignListBox 尺寸与锚点＋DifficultySelect
#       2 项 NORMAL/HARD＋档案难度值 0/1/2/3→菜单下标 0/0/1/0 Unicorn 真字节验证
# 用法：
#   python -I probe_e0320_sp_pages_emu.py <Game.dll> <out.txt>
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


def install_str_stubs(m):
    # Storm#501 strcpy(dst, src, cap) -> 0x6f120634 (stdcall 3)
    def h_strcpy(m_, ab):
        dst, src, cap = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        s = rstr(m_, src, min(cap, 512)).encode("ascii")[: cap - 1] + b"\0"
        m_.mu.mem_write(dst, s)
        return (3, len(s) - 1)

    # Storm#502 strcat(dst, src, cap) -> 0x6f12063a (stdcall 3)
    def h_strcat(m_, ab):
        dst, src, cap = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        cur = rstr(m_, dst, min(cap, 512))
        add = rstr(m_, src, min(cap, 512))
        s = (cur + add).encode("ascii")[: cap - 1] + b"\0"
        m_.mu.mem_write(dst, s)
        return (3, len(s) - 1)

    # Storm#578 snprintf(dst, cap, fmt, ...) -> 0x6f1205d4 (cdecl 0)
    def h_snprintf(m_, ab):
        dst, cap, fmt_p = struct.unpack("<III", m_.mu.mem_read(ab, 12))
        fmt = rstr(m_, fmt_p, 128)
        n_args = fmt.count("%s")
        args = [rstr(m_, r32(m_, ab + 12 + 4 * i), 260) for i in range(n_args)]
        out = fmt
        for a in args:
            out = out.replace("%s", a, 1)
        b = out.encode("ascii")[: cap - 1] + b"\0"
        m_.mu.mem_write(dst, b)
        return (0, len(b) - 1)

    m.add_func_hook(0x6F120634, h_strcpy)
    m.add_func_hook(0x6F12063A, h_strcat)
    m.add_func_hook(0x6F1205D4, h_snprintf)


# ---------------------------------------------------------------------------
# Q1: FUN_6f2910d0 四模式目录根表 + FUN_6f2a2070 三分支 Save 路径
# ---------------------------------------------------------------------------
def run_q1(blob, secs, dll_path, rep):
    rep.line("[Q1] FUN_6f2910d0 4-mode root dirs + FUN_6f2a2070 3-branch Save dir")
    rep.check("Q1-S1 mode0 string = Maps\\", pe_cstr(blob, secs, 0x6F9787A0) == "Maps\\")
    rep.check("Q1-S2 mode2 string = Replay\\", pe_cstr(blob, secs, 0x6F9787A8) == "Replay\\")
    rep.check("Q1-S3 mode3 string = Campaigns\\", pe_cstr(blob, secs, 0x6F9787B0) == "Campaigns\\")
    rep.check("Q1-S4 Save MP fmt", pe_cstr(blob, secs, 0x6F97B6DC) == r"Save\Multiplayer\%s")
    rep.check("Q1-S5 Save Profile fmt", pe_cstr(blob, secs, 0x6F97B6F0) == r"Save\%s\%s")
    rep.check("Q1-S6 Save WorldEdit fmt", pe_cstr(blob, secs, 0x6F97B6FC) == r"Save\WorldEdit\%s")

    def eval_mode(mode, is_mp=0, profile_name=None):
        m = new_machine(dll_path)
        install_str_stubs(m)
        m.add_func_hook(0x6F30E910, lambda m_, ab: (0, is_mp))
        m.add_func_hook(0x6F214220, lambda m_, ab: (0, 0xCAFE))
        m.add_func_hook(0x6F209810, lambda m_, ab: (0, 0xBEEF if profile_name is not None else 0))

        def h_prof_name(m_, ab):
            dst, cap = struct.unpack("<II", m_.mu.mem_read(ab, 8))
            b = profile_name.encode("ascii")[: cap - 1] + b"\0"
            m_.mu.mem_write(dst, b)
            return (2, len(b) - 1)

        m.add_func_hook(0x6F2154E0, h_prof_name)
        buf = m.alloc(0x104)
        m.mu.mem_write(buf, b"SENTINEL\0")
        m.call(0x6F2910D0, args=(0x104,), ecx=mode, edx=buf)
        return rstr(m, buf)

    rep.check("Q1-E1 FUN_6f2910d0(mode=0) -> Maps\\", eval_mode(0) == "Maps\\")
    rep.check("Q1-E2 FUN_6f2910d0(mode=1, mp=1) -> Save\\Multiplayer\\",
              eval_mode(1, is_mp=1) == "Save\\Multiplayer\\")
    rep.check("Q1-E3 FUN_6f2910d0(mode=1, profile=Arthas) -> Save\\Arthas\\",
              eval_mode(1, is_mp=0, profile_name="Arthas") == "Save\\Arthas\\")
    rep.check("Q1-E4 FUN_6f2910d0(mode=1, no profile) -> Save\\WorldEdit\\",
              eval_mode(1, is_mp=0, profile_name=None) == "Save\\WorldEdit\\")
    rep.check("Q1-E5 FUN_6f2910d0(mode=2) -> Replay\\", eval_mode(2) == "Replay\\")
    rep.check("Q1-E6 FUN_6f2910d0(mode=3) -> Campaigns\\", eval_mode(3) == "Campaigns\\")
    rep.check("Q1-E7 FUN_6f2910d0(mode=4) -> early return untouched", eval_mode(4) == "SENTINEL")


# ---------------------------------------------------------------------------
# Q2: FUN_6f29e5b0 共享列表初始化 + CMapList ctor +0x65c=0x4f
# ---------------------------------------------------------------------------
def run_q2(blob, secs, dll_path, rep):
    rep.line("[Q2] FUN_6f29e5b0 shared list init + CMapList ctor pref_id=0x4f")
    # CMapList ctor @ 0x6f288c24: mov dword ptr [esi+0x65c], 0x4f -> c7 86 5c 06 00 00 4f 00 00 00
    b_ctor = blob[va2off(secs, 0x6F288C24) : va2off(secs, 0x6F288C2E)]
    rep.check("Q2-S1 CMapList ctor writes [+0x65c]=0x4f (no pref writeback)",
              b_ctor == b"\xc7\x86\x5c\x06\x00\x00\x4f\x00\x00\x00", b_ctor.hex())

    def run_init(mode):
        m = new_machine(dll_path)
        install_str_stubs(m)
        m.add_func_hook(0x6F30E910, lambda m_, ab: (0, 0))
        m.add_func_hook(0x6F214220, lambda m_, ab: (0, 0xCAFE))
        m.add_func_hook(0x6F209810, lambda m_, ab: (0, 0xBEEF))

        def h_prof(m_, ab):
            dst, cap = struct.unpack("<II", m_.mu.mem_read(ab, 8))
            m_.mu.mem_write(dst, b"Default\0")
            return (2, 7)

        m.add_func_hook(0x6F2154E0, h_prof)

        def h_gamedir(m_, ab):
            # fastcall(ecx=dst, edx=cap)
            dst = m_.mu.reg_read(xr.UC_X86_REG_ECX)
            m_.mu.mem_write(dst, b"C:\\War3\\\0")
            return (0, 8)

        m.add_func_hook(0x6F153F60, h_gamedir)
        m.add_func_hook(0x6F156430, lambda m_, ab: (0, 1))
        obj = m.alloc(0x700)
        m.mu.mem_write(obj + 0x44C, b"STALE\\SUB\\\0")
        w32(m, obj + 0x550, 9)
        m.call(0x6F29E5B0, args=(mode,), ecx=obj)
        return (
            r32(m, obj + 0x658),
            rstr(m, obj + 0x244),
            rstr(m, obj + 0x348),
            rstr(m, obj + 0x44C),
            r32(m, obj + 0x550),
            r32(m, obj + 0x23C),
            r32(m, obj + 0x210),
            r32(m, obj + 0x214),
        )

    rep.check("Q2-E1 FUN_6f29e5b0(mode=2 Replay)",
              run_init(2) == (2, "Replay\\", "C:\\War3\\Replay\\", "", 0, 1, 1, 1))
    rep.check("Q2-E2 FUN_6f29e5b0(mode=3 Campaigns)",
              run_init(3) == (3, "Campaigns\\", "C:\\War3\\Campaigns\\", "", 0, 1, 1, 1))
    rep.check("Q2-E3 FUN_6f29e5b0(mode=1 Save\\Default)",
              run_init(1) == (1, "Save\\Default\\", "C:\\War3\\Save\\Default\\", "", 0, 1, 1, 1))


# ---------------------------------------------------------------------------
# Q3: CustomCampaign(6) / LoadSaved(14) / ViewReplay(13) slot55 静态字节直证
# ---------------------------------------------------------------------------
def run_q3(blob, secs, rep):
    rep.line("[Q3] CustomCampaign(6), LoadSaved(14), ViewReplay(13) slot55 wiring verification")
    # push <mode> before FUN_6f29e5b0
    rep.check("Q3-S1 CustomCampaign(6) push mode=3 @ 0x6f2bcaac",
              blob[va2off(secs, 0x6F2BCAAC) : va2off(secs, 0x6F2BCAAE)] == b"\x6a\x03")
    rep.check("Q3-S2 LoadSaved(14) push mode=1 @ 0x6f2bd2dc",
              blob[va2off(secs, 0x6F2BD2DC) : va2off(secs, 0x6F2BD2DE)] == b"\x6a\x01")
    rep.check("Q3-S3 ViewReplay(13) push mode=2 @ 0x6f2c001c",
              blob[va2off(secs, 0x6F2C001C) : va2off(secs, 0x6F2C001E)] == b"\x6a\x02")

    # 事件接线: 6f29aa70 (type6 -> case2) & 6f29a980 (type8 -> case0)
    rep.check("Q3-S4 CC(6) type6->case2 & type8->case0",
              blob[va2off(secs, 0x6F2BCAE6) : va2off(secs, 0x6F2BCAE8)] == b"\x6a\x02"
              and blob[va2off(secs, 0x6F2BCAF6) : va2off(secs, 0x6F2BCAF8)] == b"\x6a\x00")
    rep.check("Q3-S5 LS(14) type6->case2 & type8->case0",
              blob[va2off(secs, 0x6F2BD316) : va2off(secs, 0x6F2BD318)] == b"\x6a\x02"
              and blob[va2off(secs, 0x6F2BD326) : va2off(secs, 0x6F2BD328)] == b"\x6a\x00")
    rep.check("Q3-S6 VR(13) type6->case2 & type8->case0",
              blob[va2off(secs, 0x6F2C0056) : va2off(secs, 0x6F2C0058)] == b"\x6a\x02"
              and blob[va2off(secs, 0x6F2C0066) : va2off(secs, 0x6F2C0068)] == b"\x6a\x00")

    # count > 1 auto-select idx=1 (cmp dword ptr [ecx+0x1f0], 1 -> 83 b9 f0 01 00 00 01)
    cmp_pat = b"\x83\xb9\xf0\x01\x00\x00\x01"
    rep.check("Q3-S7 CC/LS/VR all auto-select idx=1 when count>1",
              blob[va2off(secs, 0x6F2BCCC8) : va2off(secs, 0x6F2BCCCF)] == cmp_pat
              and blob[va2off(secs, 0x6F2BD3A6) : va2off(secs, 0x6F2BD3AD)] == cmp_pat
              and blob[va2off(secs, 0x6F2C00F5) : va2off(secs, 0x6F2C00FC)] == cmp_pat)

    # LoadSaved MapInfoPane+0x180 = 0x3e29999a (0.165625f)
    ls_f = struct.unpack_from("<I", blob, va2off(secs, 0x6F2BD39C))[0]
    rep.check("Q3-S8 LoadSaved MapInfoPane+0x180 = 0x3e29999a", ls_f == 0x3E29999A, hex(ls_f))
    # CustomCampaign CampaignInfoPane string check
    rep.check("Q3-S9 CustomCampaign CampaignInfoPane/NumMissionsValue strings",
              pe_cstr(blob, secs, 0x6F986208) == "CampaignInfoPane"
              and pe_cstr(blob, secs, 0x6F98627C) == "NumMissionsValue")


# ---------------------------------------------------------------------------
# Q4: CampaignMenu(7) slot55: CampaignListBox 尺寸锚点 + DifficultySelect NORMAL/HARD
# ---------------------------------------------------------------------------
def run_q4(blob, secs, dll_path, rep):
    rep.line("[Q4] CampaignMenu(7) slot55 CampaignListBox layout + DifficultySelect NORMAL/HARD")
    w_bits = struct.unpack_from("<I", blob, va2off(secs, 0x6F2BC812))[0]
    h_bits = struct.unpack_from("<I", blob, va2off(secs, 0x6F2BC831))[0]
    ox_bits = struct.unpack_from("<I", blob, va2off(secs, 0x6F2BC85C))[0]
    oy_bits = struct.unpack_from("<I", blob, va2off(secs, 0x6F2BC855))[0]
    rep.check("Q4-S1 CampaignListBox width=0.28f (0x3e8f5c29) height=0.375f (0x3ec00000)",
              w_bits == 0x3E8F5C29 and h_bits == 0x3EC00000, f"{w_bits:#x}/{h_bits:#x}")
    rep.check("Q4-S2 CampaignListBox RIGHT->RIGHT offset=(-0.01f, +0.0125f)",
              ox_bits == 0xBC23D70A and oy_bits == 0x3C4CCCCD, f"{ox_bits:#x}/{oy_bits:#x}")
    rep.check("Q4-S3 DifficultySelect keys NORMAL / HARD",
              pe_cstr(blob, secs, 0x6F97FF8C) == "NORMAL"
              and pe_cstr(blob, secs, 0x6F982E60) == "HARD")

    # Unicorn 实跑 0x6f2bc926..0x6f2bc93d：档案难度值 -> FUN_6f0b41a0(idx)
    def eval_diff(prof_val):
        m = new_machine(dll_path)
        picked = []
        m.add_func_hook(0x6F0B41A0, lambda m_, ab: (picked.append(r32(m_, ab)), (1, 0))[1])
        # 在 0x6f2bc93d 处放 ret 止步（仅对拍难度映射分叉）
        m.mu.mem_write(0x6F2BC93D, b"\xc3")
        edi = m.alloc(0x420)
        w32(m, edi + 0x3F0, 0x1234)
        tramp = m.alloc(32)
        rel = 0x6F2BC926 - (tramp + 15)
        code = b"\xb8" + struct.pack("<I", prof_val) + b"\xbf" + struct.pack("<I", edi) + b"\xe9" + struct.pack("<i", rel)
        m.mu.mem_write(tramp, code)
        m.call(tramp)
        return picked[0] if picked else None

    rep.check("Q4-E1 profile diff=0 -> idx 0 (NORMAL)", eval_diff(0) == 0)
    rep.check("Q4-E2 profile diff=1 -> idx 0 (NORMAL)", eval_diff(1) == 0)
    rep.check("Q4-E3 profile diff=2 -> idx 1 (HARD)", eval_diff(2) == 1)
    rep.check("Q4-E4 profile diff=3 -> idx 0 (NORMAL)", eval_diff(3) == 0)


def main():
    dll_path = sys.argv[1]
    out_path = sys.argv[2]
    blob = open(dll_path, "rb").read()
    sha = hashlib.sha256(blob).hexdigest()
    assert sha == GAME_DLL_SHA256, f"Game.dll sha256 mismatch: {sha}"
    secs = parse_pe(blob)

    rep = Report()
    rep.line("# E-0320 单人四子页共享列表与战役选择全链真字节对拍摘要")
    rep.line(f"game_dll_sha256={sha}")
    rep.line()

    run_q1(blob, secs, dll_path, rep)
    rep.line()
    run_q2(blob, secs, dll_path, rep)
    rep.line()
    run_q3(blob, secs, rep)
    rep.line()
    run_q4(blob, secs, dll_path, rep)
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
