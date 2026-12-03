# probe_e0328_supp1_static.py -- E-0328 增补一静态摘录（2026-12-03 对局线 R80 写码窗「补录」循环）。
#   只读盘面 Game.dll，不碰共享桥、不启动任何进程（零桥定点反汇编，capstone 线性解码；
#   与 zero_disasm_cs.py 同式 PE 映射）。给消费侧钉三类事实：
#     S1. 盘上浮点常量位型（DisplayTextToPlayer / PreloadEnd / CreateCorpse 三调用点操作数）。
#     S2. CRT BSS 浮点常量的静态初始化器：`mov edx,N ; mov ecx,&const ; jmp int_to_f32(0x6f053b90)`
#         ⇒ 值＝(float)N（-1.0f 经 `or edx,-1`、0.0f 经 `xor edx,edx`）。文件镜像里这些槽为零。
#     S3. 三调用点的算术通道反汇编：
#         DisplayTextToPlayer 0x6f1dfce0 —— SSE 标量链（cvtdq2pd/addsd/cvtpd2ps/mulss/addss）；
#         PreloadEnd 0x6f1f2050 —— mulss [0x6f95668c] 后 call 0x6f7712e0（CRT 浮点转整体）；
#         CreateCorpse 0x6f1ddab0 —— call 0x6f0527e0（软浮点乘，截断式）。
#         另附荒地格映射线索（未取证，仅给后续取证窗定位）：SetBlight 0x6f1f3f20 /
#         SetBlightPoint 0x6f1f3fe0 / 0x6f472160 / 0x6f472320 / 0x6f1ce680 / 0x6f473a70 / 0x6f473180。
# 用法：python -I probe_e0328_supp1_static.py [Game.dll]  → 摘要打印到 stdout
# 依赖：capstone 5.x（.local/pylib 自装，import 失败时自动加该路径）。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))
    import capstone

GAME_DLL = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

NAMES = {
    0x6F0527E0: "soft_mul(FUN_6f0527e0,截断式)",
    0x6F0528B0: "soft_sub(FUN_6f0528b0)",
    0x6F0529D0: "soft_add(FUN_6f0529d0)",
    0x6F052AF0: "soft_div(FUN_6f052af0)",
    0x6F053B90: "int_to_f32(FUN_6f053b90)",
    0x6F053DF0: "fmod_0x6f053df0(out,a,const)",
    0x6F052F30: "f32_trunc_to_i32_0x6f052f30",
    0x6F7712E0: "crt_float_to_int_0x6f7712e0",
    0x6F771125: "__security_check_cookie",
    0x6F1206E2: "Storm!#506 thunk(SStrLen)",
    0x6F357640: "msg_emit_0x6f357640",
    0x6F34F3A0: "text_layout_0x6f34f3a0",
    0x6F249300: "is_local_player_0x6f249300",
    0x6F1D03D0: "resolve_player_0x6f1d03d0",
    0x6F1FBA20: "resolve_string_0x6f1fba20",
    0x6F2141C0: "preload_mgr_getter_0x6f2141c0",
    0x6F22BF50: "preload_mgr_method_0x6f22bf50",
    0x6F226580: "preload_iterate_0x6f226580",
    0x6F630F20: "create_unit_by_id_0x6f630f20",
    0x6F02F150: "clamp_to_map_bounds_0x6f02f150",
    0x6F472160: "blight_disc_writer_0x6f472160",
    0x6F472320: "blight_point_writer_0x6f472320",
    0x6F473180: "blight_tile_core_0x6f473180",
    0x6F473A70: "grid_rect_write_0x6f473a70",
    0x6F1CE680: "world_to_grid_cell_0x6f1ce680",
    0x6F0304F0: "pathing_query_0x6f0304f0",
    0x6F76D960: "corner_fetch_0x6f76d960",
    0x6F724E60: "corner_record_read_0x6f724e60",
}


def f32u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def disasm(data, secs, va, n, stop_ret=True):
    off = va2off(secs, va)
    if off is None:
        print("  (0x%08x 不在原始数据内)" % va)
        return
    out = []
    for ins in md.disasm(data[off:off + n], va):
        note = ""
        if ins.op_str.startswith("0x") and ins.mnemonic in ("call", "jmp"):
            tgt = int(ins.op_str, 16)
            if tgt in NAMES:
                note = "  ; " + NAMES[tgt]
        line = "%08x  %-22s %s %s%s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str, note)
        out.append(line)
        if stop_ret and ins.mnemonic == "ret":
            break
    for ln in out:
        print("  " + ln)


def main():
    gdata = open(GAME_DLL, "rb").read()
    gsha = hashlib.sha256(gdata).hexdigest()
    results = []

    def chk(vid, ok, msg):
        results.append(ok)
        print("  [%s] %s  %s" % ("PASS" if ok else "FAIL", vid, msg))

    gbase, gsecs = sections(gdata)
    print("Game.dll  size=%d sha256=%s ImageBase=0x%08x" % (len(gdata), gsha, gbase))

    print("\n## S1 盘上浮点常量位型")
    consts = [
        (0x6F96FC34, "f", "DisplayTextToPlayer 每字系数", 0.1),
        (0x6F95FE7C, "f", "DisplayTextToPlayer 时长基数", 3.0),
        (0x6F95668C, "f", "PreloadEnd 毫秒系数", 1000.0),
        (0x6FB5943C, "f", "CreateCorpse 度→弧系数", None),
        (0x6F9517C0, "d", "cvtdq2pd 无符号修正表[0]（double）", 0.0),
        (0x6F9517C8, "d", "cvtdq2pd 无符号修正表[1]（double，`addsd [eax*8+0x6f9517c0]`）", 4294967296.0),
    ]
    for va, kind, what, expect in consts:
        off = va2off(gsecs, va)
        raw = gdata[off:off + (8 if kind == "d" else 4)]
        val = struct.unpack("<" + kind, raw)[0]
        u = struct.unpack("<I" if kind == "f" else "<Q", raw)[0]
        chk("S1 0x%08x" % va, expect is None or f32u(val) == f32u(expect),
            "%s = 0x%0*x (%r)" % (what, 8 if kind == "f" else 16, u, val))

    print("\n## S2 CRT BSS 浮点常量静态初始化器（文件镜像为零；值＝int_to_f32(N)）")
    init_sites = [
        (0x6F001D80, 0x6FBB81D0, -1.0, "or edx,-1"),
        (0x6F001A30, 0x6FBB81D4, 0.0, "xor edx,edx"),
        (0x6F001B30, 0x6FBB81D8, 1.0, "mov edx,1"),
        (0x6F001BE0, 0x6FBB81DC, 2.0, "mov edx,2"),
        (0x6F001C30, 0x6FBB81E0, 3.0, "mov edx,3"),
        (0x6F001C20, 0x6FBB8238, 32.0, "mov edx,0x20"),
        (0x6F001A60, 0x6FBB8248, 100.0, "mov edx,0x64"),
        (0x6F017B90, 0x6FBEDE70, 128.0, "mov edx,0x80"),
        (0x6F017BA0, 0x6FBEDE74, 64.0, "mov edx,0x40"),
    ]
    for site, const, want, note in init_sites:
        # 自 site 起解码三条：{mov edx,N | or edx,-1 | xor edx,edx} ; mov ecx,&const ; jmp int_to_f32
        off = va2off(gsecs, site)
        ins = list(md.disasm(gdata[off:off + 16], site))[:3]
        seq_ok = (len(ins) == 3 and ins[1].mnemonic == "mov" and ins[1].op_str == "ecx, 0x%08x" % const
                  and ins[2].mnemonic == "jmp" and ins[2].op_str == "0x6f053b90")
        head_ok = ins and ((ins[0].mnemonic == "mov" and ins[0].op_str.startswith("edx, "))
                           or (site == 0x6F001D80 and ins[0].mnemonic == "or" and ins[0].op_str == "edx, 0xffffffff")
                           or (site == 0x6F001A30 and ins[0].mnemonic == "xor" and ins[0].op_str == "edx, edx"))
        slot_off = va2off(gsecs, const)
        in_file = struct.unpack("<f", gdata[slot_off:slot_off + 4])[0] if slot_off else None
        chk("S2 0x%08x" % const, bool(seq_ok and head_ok),
            "初始化器 @0x%08x（%s）→ [0x%08x] = %r ；文件镜像值＝%r" % (site, note, const, want, in_file))

    print("\n## S3-a DisplayTextToPlayer 0x6f1dfce0（SSE 标量链； Storm!#506 取长）")
    disasm(gdata, gsecs, 0x6F1DFCE0, 0xb0)
    print("\n## S3-b PreloadEnd 0x6f1f2050 / PreloadEndEx 0x6f1f20a0 / PreloadRefresh 0x6f1f2160 / PreloadStart 0x6f1f2170")
    disasm(gdata, gsecs, 0x6F1F2050, 0x50)
    disasm(gdata, gsecs, 0x6F1F20A0, 0x1a)
    disasm(gdata, gsecs, 0x6F1F2160, 0xe)
    disasm(gdata, gsecs, 0x6F1F2170, 0x1c)
    print("\n## S3-c CreateCorpse 0x6f1ddab0（软浮点乘 FUN_6f0527e0）")
    disasm(gdata, gsecs, 0x6F1DDAB0, 0xb0)
    print("\n## S3-d CRT 浮点转整体 0x6f7712e0（入口段；执行语义见 e0328-supp1-sse-crt-emu.txt FTOUI-01..17）")
    disasm(gdata, gsecs, 0x6F7712E0, 0x190, stop_ret=False)
    print("\n## S3-e 软浮点乘 FUN_6f0527e0 序言（实参约定：ecx=&dst, edx=&a, 栈=&b）")
    disasm(gdata, gsecs, 0x6F0527E0, 0x20, stop_ret=False)

    print("\n## S4 荒地格映射线索（未取证：仅定位，不构成判式）")
    print("  SetBlight 0x6f1f3f20:")
    disasm(gdata, gsecs, 0x6F1F3F20, 0x60)
    print("  SetBlightPoint 0x6f1f3fe0:")
    disasm(gdata, gsecs, 0x6F1F3FE0, 0x50)
    print("  blight_point_writer 0x6f472320（至 0x6f4724c9 止）:")
    disasm(gdata, gsecs, 0x6F472320, 0x1a9, stop_ret=False)
    print("  blight_disc_writer 0x6f472160（前段，至取 [game+0x34] 止）:")
    disasm(gdata, gsecs, 0x6F472160, 0x100, stop_ret=False)
    print("  blight_tile_core 0x6f473180（前段）:")
    disasm(gdata, gsecs, 0x6F473180, 0x180, stop_ret=False)
    print("  world_to_grid_cell 0x6f1ce680（前段）:")
    disasm(gdata, gsecs, 0x6F1CE680, 0x92, stop_ret=False)
    print("  grid_rect_write 0x6f473a70（前段）:")
    disasm(gdata, gsecs, 0x6F473A70, 0x60, stop_ret=False)
    print("  clamp_to_map_bounds 0x6f02f150（前段）:")
    disasm(gdata, gsecs, 0x6F02F150, 0x70, stop_ret=False)

    n_ok = sum(1 for ok in results if ok)
    print("\n== 合计 %d/%d" % (n_ok, len(results)))


main()
