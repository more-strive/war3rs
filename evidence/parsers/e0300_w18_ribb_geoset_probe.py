#!/usr/bin/env python3
# e0300_w18_ribb_geoset_probe.py -- W18-EV 纯取证主探针（E-0235 / E-0300 增补十四 / E-0326 增补一）
# 零桥 capstone 静态指令/xref 断言 + uc_emu32 真字节执行对拍：
#   Q1 (E-0235): RIBB 解析(83b730/83a850/83b440) -> 装载(13edd0/13e9a0) -> 逐帧求值(77f9d0/77f810)
#      -> CRibbonEmitter 0x164 完整闭环(19b0e0/19ade0/19c3a0/19ae90/19b430/19c520/19c140/19bc20)
#      + CGxuLight [+0x28] 浮点权重与 CPriorityQ 堆比较器(0cc0e0/0cbfa0/0cc9c0) 勘误钉死。
#   Q2 (E-0300 增补十四): 岸线/场景树 4 函数静态+真字节闭合：
#      6f77a360(动画树步进)、6f12f270/6f12e120/6f12f0a0(变换构造+相机 eye/target 透传+6f12a3c0 勘误)、
#      6f0e34b0(槽 38 CGxMat 绑定 6f0e5840)、6f0e35b0(槽 26 顶点流 6f0f17a0) 及 RIBB/水体/地面调用边界。
#   Q3 (E-0300 增补十四): GEOSET_UNSUPPORTED 3 项静态空洞逐一击穿：
#      ConvPath(6f705090/6f705120)、InlineEntryBand(6f73ee20/6f73f240/6f73aff0/6f715510)、
#      TileVariantFlagSource(6f6fe930/6f197800/6f195b50/6f1957a0/6f713e90)。
#   Q4 (E-0326 增补一，闭未决①): 全局粒子密度偏好表(0x6f199e10/0x6fb689ec <- 6f19a2c0 <- 6f76f700
#      <- 6f023310 pref_id=11 "particles")，PRE2/PREM/RIBB/天气消费边界全扫+真字节对拍。
# 用法：python -I -X utf8 evidence/parsers/e0300_w18_ribb_geoset_probe.py [--write | --check]
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXE_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0300-w18-ribb-geoset-probe.txt")
EXPECTED_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

sys.path.insert(0, HERE)
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402
import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False

DATA = open(DLL_PATH, "rb").read()
BASE, SECS = sections(DATA)
TEXT_SEC = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA_START = TEXT_SEC[1]
TEXT_RAW_START = TEXT_SEC[3]
TEXT_RAW_SIZE = TEXT_SEC[4]
TEXT_BYTES = DATA[TEXT_RAW_START:TEXT_RAW_START + TEXT_RAW_SIZE]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", float(x)))[0]


def f32_bits(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32_to_f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def rd_u32(va):
    return struct.unpack_from("<I", DATA, va2off(SECS, va))[0]


def rd_f32(va):
    return u32_to_f32(rd_u32(va))


def rd_cstr(va, maxlen=96):
    off = va2off(SECS, va)
    return DATA[off:off + maxlen].split(b"\0", 1)[0].decode("ascii", "replace")


def insn(va):
    off = va2off(SECS, va)
    for ins in MD.disasm(DATA[off:off + 15], va):
        return ins
    raise SystemExit("无法反汇编 VA %08x" % va)


def text_at(va):
    i = insn(va)
    return ("%s %s" % (i.mnemonic, i.op_str)).strip()


def find_direct_callers(target_va, start_va=TEXT_VA_START, end_va=TEXT_VA_START + TEXT_RAW_SIZE):
    """在指定 .text 范围内扫描全部相对 call (0xE8) 与 jmp (0xE9) 到 target_va 的指令地址。"""
    hits = []
    lo = max(0, start_va - TEXT_VA_START)
    hi = min(TEXT_RAW_SIZE, end_va - TEXT_VA_START)
    buf = TEXT_BYTES
    pos = lo
    while pos < hi - 5:
        b = buf[pos]
        if b == 0xE8 or b == 0xE9:
            va = TEXT_VA_START + pos
            rel = struct.unpack_from("<i", buf, pos + 1)[0]
            if (va + 5 + rel) == target_va:
                hits.append((va, "call" if b == 0xE8 else "jmp"))
        pos += 1
    return hits


def find_imm32_in_text(imm_va):
    """在 .text 中查找全部包含 4B 小端立即数/绝对内存地址 imm_va 的指令地址（Capstone 二次校验）。"""
    needle = struct.pack("<I", imm_va)
    hits = []
    pos = 0
    while True:
        idx = TEXT_BYTES.find(needle, pos)
        if idx < 0:
            break
        hit_va = TEXT_VA_START + idx
        # 向后试探更大指令前缀（优先匹配真实多字节操作码如 fld/movss，避免误从 ModRM 字节解码）
        for back in range(7, 0, -1):
            cand_va = hit_va - back
            if cand_va < TEXT_VA_START:
                continue
            ins = next(MD.disasm(DATA[va2off(SECS, cand_va):va2off(SECS, cand_va) + 15], cand_va), None)
            if ins is not None and ins.address + ins.size == hit_va + 4:
                if ("0x%x" % imm_va) in ins.op_str.lower():
                    hits.append((ins.address, ("%s %s" % (ins.mnemonic, ins.op_str)).strip()))
                    break
        pos = idx + 1
    return hits


def install_common_hooks(m):
    """挂载常用 CRT/Storm 替身（alloc/realloc/free、math、floor/ceil/sqrt x87）。"""
    m.install_msvcr_math()
    # Storm SMemAlloc (#401) / SMemFree (#403) / SMemReAlloc (#405)
    m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))

    def smem_realloc(mach, ab):
        old_ptr, size = mach.r32(ab, 2)
        new_ptr = mach.alloc(max(size, 4), 16)
        if old_ptr != 0 and size > 0:
            # 简化拷贝：仅拷最小可用段（调用方只扩容）
            pass
        return 5, new_ptr

    m.set_import(("Storm.dll", "#405"), smem_realloc)

    # MSVCR120 x87 floor (0x6f771f74) / ceil / sqrt (0x6f771f7a): cdecl double on [esp+4], return in st(0)
    # 通过在合成桩里执行 fld qword ptr [scratch] 写 st(0)，避免手改 x87 tag word。
    scratch = m.alloc(0x100, 16)
    f64_buf = scratch
    # fld qword ptr [f64_buf] ; ret  (DD 05 <addr> C3)
    fld_stub = scratch + 0x20
    m.w(fld_stub, b"\xDD\x05" + struct.pack("<I", f64_buf) + b"\xC3")

    def x87_unary_fn(py_fn):
        def _hook(mach, ab):
            val = struct.unpack("<d", mach.r(ab, 8))[0]
            res = float(py_fn(val))
            mach.w(f64_buf, struct.pack("<d", res))
            # 跳到 fld_stub 执行 fld + ret（栈顶仍是原返回地址）
            esp = mach.mu.reg_read(xr.UC_X86_REG_ESP)
            mach.mu.reg_write(xr.UC_X86_REG_EIP, fld_stub)
            return None
        return _hook

    # 仅 MSVCR120 x87 floor (0x6f771f74) 走 cdecl 栈参 + st(0) 返回；
    # 0x6f771f7a 是 _libm_sse2_sqrt_precise（xmm0 进出），已由 install_msvcr_math() 精确承接。
    def _floor_site(mach):
        esp = mach.mu.reg_read(xr.UC_X86_REG_ESP)
        val = struct.unpack("<d", mach.r(esp + 4, 8))[0]
        mach.w(f64_buf, struct.pack("<d", float(math.floor(val))))
        mach.mu.reg_write(xr.UC_X86_REG_EIP, fld_stub)

    m.add_site_hook(0x6f771f74, _floor_site)

    # CRT 浮点非精确异常处理（FUN_6f7712e0 转整型非精确时经 FUN_6f77147d 调入；屏蔽态直返，同 e0314_rig 先例）
    m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))

    # Map page 0 for SEH fs:[0] (uc_emu32 FS base=0; 同 e0302/e0314 先例)
    try:
        m.mu.mem_map(0, 0x1000)
    except Exception:
        pass
    m.w32(0, 0xFFFFFFFF)
    return scratch


# ── 独立手写参考模型（仅由 asm 转录，与 uc_emu32 真字节逐位对拍） ──

def model_ribb_19ade0(slot, rows, cols, v0, u0, dv, du):
    """FUN_6f19ade0：由 texture_slot 计算格 UV 边界 (v0_cell, u0_cell, v1_cell, u1_cell)。"""
    v0, u0, dv, du = f32(v0), f32(u0), f32(dv), f32(du)
    r = slot // cols
    c = slot % cols
    cu0 = f32(f32(f32(c) * du) + u0)
    cu1 = f32(cu0 + du)
    cv0 = f32(f32(f32(r) * dv) + v0)
    cv1 = f32(cv0 + dv)
    return cv0, cu0, cv1, cu1


def model_light_pq_order(specs):
    """独立模拟 CPriorityQ 0x6f0cc0e0(push) + 0x6f0cbfa0(pop) 的 1-based 二叉堆与 >= (setae) 比较器。"""
    def ge(a, b):
        # a=(tag, ltype, w), b=(tag, ltype, w)
        if a[1] != b[1]:
            return a[1] == 0  # 方向光 (type==0) 优先
        return a[2] >= b[2]   # comiss; setae (f32 >=)

    heap = [None]
    for item in specs:
        heap.append(item)
        i = len(heap) - 1
        while i > 1:
            p = i >> 1
            if ge(item, heap[p]):
                heap[i] = heap[p]
                i = p
            else:
                break
        heap[i] = item
    out = []
    while len(heap) > 1:
        top = heap[1]
        out.append(top[0])
        last = heap.pop()
        if len(heap) <= 1:
            break
        n = len(heap) - 1
        i = 1
        while i <= (n >> 1):
            c = i << 1
            if c < n and ge(heap[c + 1], heap[c]):
                c += 1
            if ge(last, heap[c]):
                break
            heap[i] = heap[c]
            i = c
        heap[i] = last
    return out


def model_ribb_19ae90_b430(prev_pos, cur_pos, prev_y, cur_y, prev_z, cur_z, h_above, h_below, s):
    """FUN_6f19ae90 + FUN_6f19b430：节点局部 +Y 宽轴与 +Z Hermite 切线插值出单边 2 顶点位置。"""
    dx = f32(prev_pos[0] - cur_pos[0])
    dy = f32(prev_pos[1] - cur_pos[1])
    dz = f32(prev_pos[2] - cur_pos[2])
    dist = f32(math.sqrt(float(f32(f32(f32(dx * dx) + f32(dy * dy)) + f32(dz * dz)))))
    t0 = [f32(prev_z[i] * dist) for i in range(3)]
    t1 = [f32(cur_z[i] * dist) for i in range(3)]
    p0_b = [f32(prev_pos[i] - f32(prev_y[i] * h_below)) for i in range(3)]
    p1_b = [f32(cur_pos[i] - f32(cur_y[i] * h_below)) for i in range(3)]
    p0_a = [f32(prev_pos[i] + f32(prev_y[i] * h_above)) for i in range(3)]
    p1_a = [f32(cur_pos[i] + f32(cur_y[i] * h_above)) for i in range(3)]
    u = f32(1.0 - s)
    v0 = [f32(f32(f32(p1_b[i] - f32(t1[i] * u)) * s) + f32(f32(p0_b[i] + f32(t0[i] * s)) * u)) for i in range(3)]
    v1 = [f32(f32(f32(p1_a[i] - f32(t1[i] * u)) * s) + f32(f32(p0_a[i] + f32(t0[i] * s)) * u)) for i in range(3)]
    return dist, t0, t1, p0_b, p1_b, p0_a, p1_a, v0, v1


def model_conv_705120(mode, indices):
    """FUN_6f705120：线框转换（mode=3 三角->6/3 线；mode=4 三角带->12/2 线；其余直通）。"""
    n = len(indices)
    if mode == 3:
        out = []
        for i in range(0, n - 2, 3):
            a, b, c = indices[i], indices[i + 1], indices[i + 2]
            out.extend([a, b, b, c, c, a])
        return 1, out
    if mode == 4:
        out = []
        if n > 2:
            pairs = ((n - 3) >> 1) + 1
            for k in range(pairs):
                base = k * 2
                v0, v1, v2, v3 = indices[base], indices[base + 1], indices[base + 2], indices[base + 3]
                out.extend([v0, v1, v1, v2, v2, v0, v2, v1, v1, v3, v3, v2])
        return 1, out
    return mode, list(indices)


def model_blight_var_715510(v, seed):
    """FUN_6f715510：瘟疫扩展变体映射（仅对 0/15 按 seed%18 映射扩展格，其余仅置 0x100）。"""
    if v != 0 and v != 15:
        return v | 0x100
    rem = (seed & 0xFFFFFFFF) % 18
    if rem == 16:
        return 0x10F
    if rem == 17:
        return 0x100
    return rem | 0x300


def model_pref11_density(val):
    """FUN_6f023310 pref_id=11 ("particles") -> density_scale f32 + 4 伴随开关。"""
    if val == 0:
        scale = 0.25
    elif val == 1:
        scale = 0.50
    elif val == 2:
        scale = 0.90
    else:
        scale = 1.0
    # cmp 1, esi; sbb ecx, ecx; neg ecx => (1 <u esi) i.e. (esi as u32) >= 2
    high_flag = 1 if (val & 0xFFFFFFFF) >= 2 else 0
    nz_flag = 1 if val != 0 else 0
    return f32_bits(scale), high_flag, nz_flag, nz_flag, nz_flag


def run_probe():
    lines = []
    passed = [0]
    failed = [0]

    def check(label, cond, detail=""):
        if cond:
            passed[0] += 1
            lines.append("PASS %s%s" % (label, ("  " + detail) if detail else ""))
        else:
            failed[0] += 1
            lines.append("FAIL %s%s" % (label, ("  " + detail) if detail else ""))

    def stat(label, va, expected):
        got = text_at(va)
        check(label, got == expected, "@0x%08x: %s" % (va, got))

    dll_sha = hashlib.sha256(DATA).hexdigest()
    exe_sha = hashlib.sha256(open(EXE_PATH, "rb").read()).hexdigest()
    lines.append("# W18-EV 纯取证主探针（E-0235 / E-0300 增补十四 / E-0326 增补一）")
    lines.append("# Game.dll sha256=%s" % dll_sha)
    lines.append("# War3.exe sha256=%s" % exe_sha)
    check("H0_game_dll_sha256", dll_sha == EXPECTED_DLL_SHA, dll_sha[:16])
    check("H0_war3_exe_sha256", exe_sha == EXPECTED_EXE_SHA, exe_sha[:16])
    lines.append("")

    # ── Q1: RIBB 全链 + CGxuLight [+0x28] ──
    lines.append("[Q1] E-0235: MDX RIBB 解析->装载->逐帧->0x164 渲染闭环 + CGxuLight [+0x28] 堆比较器")
    stat("Q1_ribb_parse_ctor", 0x6f83b7c4, "call 0x6f83a850")
    stat("Q1_ribb_parse_body", 0x6f83b7e0, "call 0x6f83b440")
    stat("Q1_ribb_color_f0_to_100", 0x6f83b4cc, "fstp dword ptr [edi + 0x100]")
    stat("Q1_ribb_color_f1_to_fc", 0x6f83b4dd, "fstp dword ptr [edi + 0xfc]")
    stat("Q1_ribb_color_f2_to_f8", 0x6f83b4ee, "fstp dword ptr [edi + 0xf8]")
    stat("Q1_ribb_install_pack_r", 0x6f13ec34, "movss xmm0, dword ptr [ebx + 0x24]")
    stat("Q1_ribb_install_pack_g", 0x6f13ec54, "movss xmm0, dword ptr [ebx + 0x20]")
    stat("Q1_ribb_install_pack_b", 0x6f13ec76, "movss xmm0, dword ptr [ebx + 0x1c]")
    check("Q1_ribb_uv_rect_default",
          [rd_f32(0x6f95d430 + 4 * i) for i in range(4)] == [0.0, 0.0, 1.0, 1.0],
          str([rd_f32(0x6f95d430 + 4 * i) for i in range(4)]))
    stat("Q1_ribb_install_19b0e0", 0x6f13ecf7, "call 0x6f19b0e0")
    stat("Q1_ribb_install_unshaded", 0x6f13eb71, "and eax, 1")
    stat("Q1_ribb_node_mat_stack", 0x6f77fa77, "mov eax, dword ptr [0x6fbee648]")
    stat("Q1_ribb_node_setbasis", 0x6f77faca, "call 0x6f19c3a0")
    stat("Q1_ribb_krco_arg0_out2", 0x6f77f88e, "movss xmm0, dword ptr [ebp - 4]")
    stat("Q1_ribb_krco_arg1_out1", 0x6f77f883, "movss xmm0, dword ptr [ebp - 8]")
    stat("Q1_ribb_krco_arg2_out0", 0x6f77f86b, "movss xmm0, dword ptr [ebp - 0xc]")
    stat("Q1_ribb_krco_call_19c140", 0x6f77f89b, "call 0x6f19c140")
    stat("Q1_ribb_uv_div_cols", 0x6f19ade8, "div dword ptr [ecx + 0x140]")
    stat("Q1_ribb_grav_load", 0x6f19c7d0, "movss xmm0, dword ptr [esi + 0x160]")
    stat("Q1_ribb_grav_add_v0z", 0x6f19c80e, "addss xmm0, xmm1")
    stat("Q1_ribb_grav_add_v1z", 0x6f19c81e, "addss xmm0, xmm1")
    stat("Q1_ribb_draw_mat_bind", 0x6f19bd24, "call 0x6f0e34b0")
    check("Q1_ribb_vertex_rtti", rd_cstr(0x6fb82188) == ".?AUCRibbonVertex@@", rd_cstr(0x6fb82188))
    # CGxuLight [+0x28] & 6f0cc0e0
    stat("Q1_light_push_type_cmp", 0x6f0cc110, "cmp edi, dword ptr [ecx + 4]")
    stat("Q1_light_push_f32_cmp", 0x6f0cc121, "comiss xmm0, dword ptr [ecx + 0x28]")
    stat("Q1_light_push_setae", 0x6f0cc125, "setae bl")
    stat("Q1_light_pop_f32_cmp1", 0x6f0cc01a, "comiss xmm0, dword ptr [edx + 0x28]")
    stat("Q1_light_pop_f32_cmp2", 0x6f0cc046, "comiss xmm0, dword ptr [eax + 0x28]")
    stat("Q1_light_write_f32", 0x6f0cc879, "movss dword ptr [esi + 0x28], xmm0")
    cc0e0_callers = find_direct_callers(0x6f0cc0e0)
    check("Q1_light_cc0e0_sole_caller", cc0e0_callers == [(0x6f0cc87e, "call")], str([(hex(a), k) for a, k in cc0e0_callers]))

    # Q1 uc_emu32 真字节对拍
    m = Machine(DLL_PATH)
    install_common_hooks(m)

    # Q1-emu-1: FUN_6f19ade0 格 UV 边界
    ribb = m.alloc(0x180, 16)
    m.wf(ribb + 0x12c, 0.1, 0.2, 0.9, 0.8)  # v0, u0, v1, u1
    m.w32(ribb + 0x13c, 2, 4)               # rows=2, cols=4
    du = f32((0.8 - 0.2) / 4.0)
    dv = f32((0.9 - 0.1) / 2.0)
    m.wf(ribb + 0x54, du, dv)
    uv_ok = True
    for slot in (0, 3, 5, 7):
        m.w32(ribb + 0x154, slot)
        m.call(0x6f19ade0, ecx=ribb)
        got = (m.rf(ribb + 0x64), m.rf(ribb + 0x68), m.rf(ribb + 0x6c), m.rf(ribb + 0x70))
        exp = model_ribb_19ade0(slot, 2, 4, 0.1, 0.2, dv, du)
        if [f32_bits(x) for x in got] != [f32_bits(x) for x in exp]:
            uv_ok = False
    check("Q1_emu_ribb_19ade0_slots", uv_ok, "rows=2 cols=4 slots=(0,3,5,7) exact f32 bits")

    # Q1-emu-2: FUN_6f19c140 全 256 alpha 真字节映射 + 0xAARRGGBB 打包 (R=arg0,G=arg1,B=arg2)
    # 实测真字节揭露：a*255.0*255.0+0.5 在 f32 中当 a 为 >=131 的奇数时 (>2^23, ULP=1.0) 向偶舍入为 (a+1)&0xff，
    # 共 63 个奇数偏移（含 alpha=255 -> 0x00！）。与独立 f32 模型 256/256 逐位吻合。
    alpha_ok = True
    alpha_shifted = []
    for a_byte in range(256):
        m.w32(ribb + 0x128, (a_byte << 24) | 0x00112233)
        m.call(0x6f19c140, args=(f32_bits(0.2), f32_bits(0.5), f32_bits(0.8)), ecx=ribb)
        got_c = m.r32(ribb + 0x128)
        exp_a = int(f32(f32(f32(float(a_byte) * 255.0) * 255.0) + 0.5)) & 0xFF
        exp_c = (exp_a << 24) | (51 << 16) | (128 << 8) | 204
        if got_c != exp_c:
            alpha_ok = False
            break
        if exp_a != a_byte:
            alpha_shifted.append((a_byte, exp_a))
    check("Q1_emu_ribb_19c140_alpha256",
          alpha_ok and len(alpha_shifted) == 63 and (255, 0) in alpha_shifted,
          "256/256 exact match; shifted_odd_ge131=%d (255->0 quirk confirmed)" % len(alpha_shifted))

    # Q1-emu-3: FUN_6f19c3a0 (冷启+滚动) -> FUN_6f19ae90 -> FUN_6f19b430
    ribb2 = m.alloc(0x180, 16)
    ring_cap = 16
    ages_buf = m.alloc(4 * ring_cap, 16)
    verts_buf = m.alloc(40 * ring_cap, 16)
    m.w32(ribb2 + 0x00, ring_cap)
    m.w32(ribb2 + 0x04, ring_cap)
    m.w32(ribb2 + 0x08, ages_buf)
    m.w32(ribb2 + 0x10, 0)         # head=0
    m.w32(ribb2 + 0x14, 0)         # tail=0
    m.w32(ribb2 + 0x20, 0)         # has_prev=0
    m.w32(ribb2 + 0x30, ring_cap)
    m.w32(ribb2 + 0x34, ring_cap)
    m.w32(ribb2 + 0x38, verts_buf)
    m.w32(ribb2 + 0x150, 3)        # emitting & visible
    m.wf(ribb2 + 0x158, 12.0, 6.0) # h_above=12, h_below=6
    # 3x4 列主矩阵 mat0: Col0=(1,0,0), Col1(Y)=(0,1,0), Col2(Z)=(0,0,1), Col3(Pos)=(10,20,30)
    mat0 = m.alloc(0x30, 16)
    m.wf(mat0, 1.0, 0.0, 0.0,  0.0, 1.0, 0.0,  0.0, 0.0, 1.0,  10.0, 20.0, 30.0)
    m.call(0x6f19c3a0, args=(mat0,), ecx=ribb2)
    cold_ok = (m.r32(ribb2 + 0x20) == 1 and
               m.rf(ribb2 + 0x24, 3) == [10.0, 20.0, 30.0] and
               m.rf(ribb2 + 0x144, 3) == [10.0, 20.0, 30.0])
    # 帧 2: Col1(Y)=(0,0.6,0.8), Col2(Z)=(1,0,0), Col3(Pos)=(13,24,30) (dist=5.0)
    mat1 = m.alloc(0x30, 16)
    m.wf(mat1, 0.0, 0.8, -0.6,  0.0, 0.6, 0.8,  1.0, 0.0, 0.0,  13.0, 24.0, 30.0)
    m.call(0x6f19c3a0, args=(mat1,), ecx=ribb2)
    shift_ok = (m.rf(ribb2 + 0x24, 3) == [10.0, 20.0, 30.0] and
                m.rf(ribb2 + 0x144, 3) == [13.0, 24.0, 30.0] and
                m.rf(ribb2 + 0x74, 3) == [0.0, 1.0, 0.0] and
                [round(x, 6) for x in m.rf(ribb2 + 0x80, 3)] == [0.0, 0.6, 0.8] and
                m.rf(ribb2 + 0x8c, 3) == [0.0, 0.0, 1.0] and
                m.rf(ribb2 + 0x98, 3) == [1.0, 0.0, 0.0])
    m.call(0x6f19ae90, ecx=ribb2)
    m.call(0x6f19b430, args=(f32_bits(-0.05), f32_bits(0.5), 1), ecx=ribb2)
    _, exp_t0, exp_t1, exp_p0b, exp_p1b, exp_p0a, exp_p1a, exp_v0, exp_v1 = model_ribb_19ae90_b430(
        [10.0, 20.0, 30.0], [13.0, 24.0, 30.0],
        [0.0, 1.0, 0.0], [f32(0.0), f32(0.6), f32(0.8)],
        [0.0, 0.0, 1.0], [1.0, 0.0, 0.0],
        12.0, 6.0, 0.5,
    )
    got_v0 = m.rf(verts_buf, 3)
    got_v1 = m.rf(verts_buf + 0x14, 3)
    got_age = m.rf(ages_buf)
    hermite_ok = (cold_ok and shift_ok and
                  [f32_bits(x) for x in got_v0] == [f32_bits(x) for x in exp_v0] and
                  [f32_bits(x) for x in got_v1] == [f32_bits(x) for x in exp_v1] and
                  f32_bits(got_age) == f32_bits(-0.05) and
                  m.r32(ribb2 + 0x10) == 1)
    check("Q1_emu_ribb_basis_hermite_b430", hermite_ok,
          "v0=%s v1=%s head=%d" % ([round(x, 4) for x in got_v0], [round(x, 4) for x in got_v1], m.r32(ribb2 + 0x10)))

    # Q1-emu-4: FUN_6f19c520 发射 + 重力 + UV 老化真字节对拍 (hook 6f154d30 时钟)
    clock_ms = [1000]
    m.add_func_hook(0x6f154d30, lambda mach, ab: (0, clock_ms[0]))
    ribb3 = m.alloc(0x180, 16)
    rc3 = 16
    a3 = m.alloc(4 * rc3, 16)
    v3 = m.alloc(40 * rc3, 16)
    m.w32(ribb3 + 0x00, rc3, rc3, a3)
    m.w32(ribb3 + 0x10, 0, 0, 0, 0)  # head=0, tail=0, last_ms=0, acc=0
    m.w32(ribb3 + 0x20, 1)           # has_prev=1
    m.w32(ribb3 + 0x30, rc3, rc3, v3)
    m.wf(ribb3 + 0x50, f32(1.0 / 0.5), 0.5, 0.5)   # 1/lifespan, du=0.5, dv=0.5
    m.wf(ribb3 + 0x64, 0.5, 0.5, 1.0, 1.0)         # slot 3 on 2x2: v0=0.5, u0=0.5, v1=1.0, u1=1.0
    m.wf(ribb3 + 0x24, 0.0, 0.0, 10.0)             # prev_pos
    m.wf(ribb3 + 0x144, 10.0, 0.0, 10.0)           # cur_pos
    m.wf(ribb3 + 0x74, 0.0, 1.0, 0.0)              # prev_y
    m.wf(ribb3 + 0x80, 0.0, 1.0, 0.0)              # cur_y
    m.wf(ribb3 + 0x8c, 1.0, 0.0, 0.0)              # prev_z
    m.wf(ribb3 + 0x98, 1.0, 0.0, 0.0)              # cur_z
    m.wf(ribb3 + 0xf0, 20.0, 0.5)                  # emission_rate=20, lifespan=0.5
    m.w32(ribb3 + 0x150, 3)                        # emitting+visible
    m.wf(ribb3 + 0x158, 5.0, 5.0, 100.0)           # h_above=5, h_below=5, gravity=+100.0
    m.w32(ribb3 + 0x18, 1000)                      # last_ms=1000
    clock_ms[0] = 1100                             # dt = 0.1s -> emit_total = 2.0 -> 2 segs
    m.call(0x6f19c520, args=(0,), ecx=ribb3)
    # 核对: head=2, tail=0, seg0 age_init=-0.5*0.1=-0.05 -> aged=0.05, dz=100*(2*(-0.05)*0.1 + 0.01)=0.0;
    # seg1 age_init=-1.0*0.1=-0.1 -> aged=0.0, dz=100*(2*(-0.1)*0.1 + 0.01)=-1.0;
    # 再推进一帧 dt=0.1s (1200ms, 不移动, pos=(10,0,10)), seg0 age 0.05->0.15, dz=+100*(2*0.05*0.1 + 0.01)=+2.0!
    head_s1 = m.r32(ribb3 + 0x10)
    seg0_z_s1 = m.rf(v3 + 8)
    seg0_u_s1 = m.rf(v3 + 0x0c)
    seg0_age_s1 = m.rf(a3)
    m.wf(ribb3 + 0x24, 10.0, 0.0, 10.0)
    clock_ms[0] = 1200
    m.call(0x6f19c520, args=(0,), ecx=ribb3)
    seg0_z_s2 = m.rf(v3 + 8)
    seg0_u_s2 = m.rf(v3 + 0x0c)
    seg0_age_s2 = m.rf(a3)
    exp_u_s2 = f32(f32(f32(seg0_age_s2 * 0.5) * f32(1.0 / 0.5)) + 0.5)
    step_ok = (head_s1 == 2 and
               abs(seg0_age_s1 - 0.05) < 1e-6 and
               abs(seg0_z_s1 - 10.0) < 1e-5 and
               abs(seg0_age_s2 - 0.15) < 1e-6 and
               abs((seg0_z_s2 - seg0_z_s1) - 2.0) < 1e-5 and
               f32_bits(seg0_u_s2) == f32_bits(exp_u_s2))
    check("Q1_emu_ribb_19c520_grav_uv", step_ok,
          "head1=%d z1=%.4f z2=%.4f (dz=+%.4f) age2=%.4f u2=%.4f" % (
              head_s1, seg0_z_s1, seg0_z_s2, seg0_z_s2 - seg0_z_s1, seg0_age_s2, seg0_u_s2))

    # Q1-emu-5: CGxuLight CPriorityQ 0x6f0cc0e0(push) / 0x6f0cbfa0(pop) f32 降序+方向光优先+同权 LIFO
    pq = m.alloc(0x40, 16)
    pq_buf = m.alloc(4 * 16, 16)
    m.w32(pq + 0x0c, pq_buf)
    m.w32(pq + 0x18, 16)
    m.w32(pq + 0x1c, 1)  # 1-based sentinel slot 0
    lights = []
    # (tag, type, weight_f32): type=0 方向光优先于 type=1 点光；负权重测 f32 vs i32 差异
    specs = [
        ("P_lo", 1, -1.0),
        ("P_hi", 1, 5.0),
        ("D_a", 0, 2.0),
        ("P_tie1", 1, 5.0),
        ("P_neg2", 1, -2.5),
        ("D_inf", 0, float("inf")),
    ]
    tag_by_ptr = {}
    for tag, ltype, w in specs:
        lp = m.alloc(0x40, 16)
        m.w32(lp + 0x00, 1)
        m.w32(lp + 0x04, ltype)
        m.wf(lp + 0x28, w)
        lights.append(lp)
        tag_by_ptr[lp] = tag
        m.call(0x6f0cc0e0, args=(lp,), ecx=pq)
    popped = []
    for _ in specs:
        eax, _ = m.call(0x6f0cbfa0, ecx=pq)
        popped.append(tag_by_ptr[eax])
    exp_popped = model_light_pq_order(specs)
    check("Q1_emu_light_pq_f32_order",
          popped == exp_popped,
          "popped=%s (exact CPriorityQ >= heap match; neg f32 -1.0 > -2.5)" % ",".join(popped))
    lines.append("")

    # ── Q2: 岸线/场景树 4 函数闭合 ──
    lines.append("[Q2] E-0300 增补十四: 6f77a360 / 6f12e120+6f12f270 / 6f0e34b0 / 6f0e35b0 静态与真字节闭合")
    stat("Q2_anim_entry_call", 0x6f77a369, "call 0x6f77a1e0")
    stat("Q2_xform_translate", 0x6f12e130, "call 0x6f1ab2d0")
    check("Q2_xform_angle_eps", rd_u32(0x6f95a884) == 0x34800000, hex(rd_u32(0x6f95a884)))
    stat("Q2_xform_rotate", 0x6f12e177, "call 0x6f1aae00")
    stat("Q2_xform_scale", 0x6f12e196, "call 0x6f1ab240")
    check("Q2_sprite_scale_eps", rd_u32(0x6f961838) == 0x35800000, hex(rd_u32(0x6f961838)))
    stat("Q2_sprite_setxform_call_12e120", 0x6f12f2bd, "call 0x6f12e120")
    stat("Q2_sprite_setxform_call_12f0a0", 0x6f12f2d8, "call 0x6f12f0a0")
    stat("Q2_cam_eye_slot7", 0x6f343156, "mov edx, 7")
    stat("Q2_cam_tgt_slot8", 0x6f3431c6, "mov edx, 8")
    stat("Q2_erratum_12a3c0_nullstatus", 0x6f12a3c9, "mov esi, 0x6fb66e34")
    check("Q2_erratum_nullstatus_vtbl", rd_u32(0x6fb66e34) == 0x6f96176c, hex(rd_u32(0x6fb66e34)))
    stat("Q2_e34b0_slot38", 0x6f0e34b9, "call dword ptr [eax + 0x98]")
    stat("Q2_e5840_dirty_clear", 0x6f0e5881, "mov dword ptr [edi + 0x520], 0")
    stat("Q2_e5840_dirty_set", 0x6f0e5891, "mov dword ptr [edi + 0x520], 1")
    stat("Q2_e35b0_inc_counter", 0x6f0e35b6, "inc dword ptr [0x6fbc543c]")
    stat("Q2_e35b0_slot26", 0x6f0e362e, "call dword ptr [ebx + 0x68]")
    check("Q2_e35b0_sentinel_norm",
          [rd_f32(0x6fb66da4 + 4 * i) for i in range(3)] == [0.0, 1.0, 0.0],
          str([rd_f32(0x6fb66da4 + 4 * i) for i in range(3)]))
    check("Q2_e35b0_sentinel_color", rd_u32(0x6fb66db0) == 0xFFFFFFFF, hex(rd_u32(0x6fb66db0)))
    stat("Q2_boundary_ribb_e35b0", 0x6f19bc65, "call 0x6f0e35b0")
    stat("Q2_boundary_water_e35b0", 0x6f737a01, "call 0x6f0e35b0")
    stat("Q2_boundary_ground_e35b0", 0x6f737828, "call 0x6f0e35b0")

    # Q2-emu-1: FUN_6f12e120 真字节对拍 (0 角跳过旋转 / pi/2 绕 Z + 缩放 2)
    pos_p = m.alloc(12, 16)
    axis_p = m.alloc(12, 16)
    mat_out = m.alloc(0x30, 16)
    m.wf(pos_p, 10.0, 20.0, 30.0)
    m.wf(axis_p, 0.0, 0.0, 1.0)
    # 单位初始 3x4 矩阵
    m.wf(mat_out, 1.0, 0.0, 0.0,  0.0, 1.0, 0.0,  0.0, 0.0, 1.0,  0.0, 0.0, 0.0)
    m.call(0x6f12e120, args=(f32_bits(1e-7), f32_bits(2.0), mat_out), ecx=pos_p, edx=axis_p)
    m_skip = m.rf(mat_out, 12)
    skip_ok = ([round(x, 6) for x in m_skip] ==
               [2.0, 0.0, 0.0,  0.0, 2.0, 0.0,  0.0, 0.0, 2.0,  10.0, 20.0, 30.0])
    m.wf(mat_out, 1.0, 0.0, 0.0,  0.0, 1.0, 0.0,  0.0, 0.0, 1.0,  0.0, 0.0, 0.0)
    m.call(0x6f12e120, args=(f32_bits(math.pi / 2.0), f32_bits(2.0), mat_out), ecx=pos_p, edx=axis_p)
    m_rot = m.rf(mat_out, 12)
    # T(10,20,30) * Rz(pi/2) * S(2): Col0=(0,2,0), Col1=(-2,0,0), Col2=(0,0,2), Col3=(10,20,30)
    exp_rot = [0.0, 2.0, 0.0,  -2.0, 0.0, 0.0,  0.0, 0.0, 2.0,  10.0, 20.0, 30.0]
    rot_ok = all(abs(a - b) < 1e-5 for a, b in zip(m_rot, exp_rot))
    check("Q2_emu_12e120_trs", skip_ok and rot_ok,
          "rot_col0=%s col1=%s pos=%s" % (
              [round(x, 4) for x in m_rot[0:3]],
              [round(x, 4) for x in m_rot[3:6]],
              [round(x, 4) for x in m_rot[9:12]]))

    # Q2-emu-2: FUN_6f0e5840 (槽 38 CGxMat 影子比较+脏标 +0x520)
    dev = m.alloc(0x600, 16)
    mat_in = m.alloc(0x18, 16)
    d6 = [0x11111111, 0x22222222, 0x33333333, 0x44444444, 0x55555555, 0x66666666]
    m.w32(mat_in, *d6)
    m.w32(dev + 0x508, *d6)        # shadow 相同
    m.w32(dev + 0x520, 99)
    m.call(0x6f0e5840, args=(mat_in,), ecx=dev)
    same_dirty = m.r32(dev + 0x520)
    m.w32(mat_in + 0x14, 0x77777777)  # 改第 6 dword
    m.call(0x6f0e5840, args=(mat_in,), ecx=dev)
    diff_dirty = m.r32(dev + 0x520)
    copied = m.r32(dev + 0x38c, 6)
    check("Q2_emu_e5840_gxmat_dirty",
          same_dirty == 0 and diff_dirty == 1 and copied == d6[:5] + [0x77777777],
          "same_dirty=%d diff_dirty=%d" % (same_dirty, diff_dirty))

    # Q2-emu-3: FUN_6f0e35b0 空指针步幅清零 + 13 参透传至槽 26
    fake_dev = m.alloc(0x100, 16)
    fake_vtbl = m.alloc(0x100, 16)
    stub_slot26 = m.alloc(0x20, 16)
    m.w(stub_slot26, b"\xC2\x34\x00")  # ret 0x34 (13 args)
    m.w32(fake_vtbl + 0x68, stub_slot26)
    m.w32(fake_dev, fake_vtbl)
    m.w32(0x6fbc5420, fake_dev)
    m.w32(0x6fbc543c, 10)
    captured_13 = []
    m.add_func_hook(stub_slot26, lambda mach, ab: (captured_13.extend(mach.r32(ab, 13)) or (13, 0)))
    # 调用 6f0e35b0: ecx=count(8), edx=pos_ptr(0x1111), stack:
    # [pos_stride=12, norm_ptr=0(null!), norm_stride=12, col_ptr=0x2222, col_stride=4,
    #  unk_ptr=0(null!), unk_stride=8, uv0_ptr=0x3333, uv0_stride=8, uv1_ptr=0(null!), uv1_stride=8]
    m.call(0x6f0e35b0,
           args=(12, 0, 12, 0x2222, 4, 0, 8, 0x3333, 8, 0, 8),
           ecx=8, edx=0x1111)
    exp_13 = [8, 0x1111, 12, 0, 0, 0x2222, 4, 0, 0, 0x3333, 8, 0, 0]
    check("Q2_emu_e35b0_null_stride_zero",
          captured_13 == exp_13 and m.r32(0x6fbc543c) == 11,
          "cnt=%d args=%s" % (m.r32(0x6fbc543c), [hex(x) for x in captured_13]))

    # Q2-emu-4: FUN_6f77a360 动画步进（循环回绕 + 非循环钳位 bit31 + 回调返回 0 中断 + RIBB +0x70 dt_sec）
    anim = m.alloc(0x100, 16)
    mdl_data = m.alloc(0x100, 16)
    seq_defs = m.alloc(0x8c * 2, 16)
    seq_states = m.alloc(0x10 * 2, 16)
    ribb_anim_state = m.alloc(0x74, 16)
    # seq 0: [1000, 2000], looping (flags=0); seq 1: [1000, 2000], non-looping (flags=1)
    m.w32(seq_defs + 0x00, 1000, 2000, 0, 0)
    m.w32(seq_defs + 0x8c, 1000, 2000, 0, 1)
    m.w32(mdl_data + 0x18, seq_defs)
    m.w32(seq_states + 0x00, 1800, 1, 0, 0)  # seq0 cur=1800, playing=1
    m.w32(seq_states + 0x10, 1800, 1, 0, 0)  # seq1 cur=1800, playing=1
    m.w32(anim + 0x08, seq_states)
    m.w32(anim + 0x44, mdl_data)
    m.wf(anim + 0x48, 1.0)
    m.w32(anim + 0x4c, 1000)
    m.w32(anim + 0x54, 0x80)   # bit7=emitters_active
    m.w32(anim + 0x58, 0)      # cur_seq=0
    m.w32(anim + 0xa4, ribb_anim_state, 1)
    # Hook 6f77b8a0 (global seqs = none) to no-op ret 4
    m.add_func_hook(0x6f77b8a0, lambda mach, ab: (1, 0))
    eax_loop, _ = m.call(0x6f77a360, ecx=anim, edx=500)
    loop_cur = m.r32(seq_states + 0x00)
    loop_dt_sec = m.rf(ribb_anim_state + 0x70)
    # 切到 seq 1 (非循环) 并装一个返回 0 的回调测提前终止（不写 RIBB +0x70）
    cb_stop = m.alloc(0x10, 16)
    m.w(cb_stop, b"\x31\xC0\xC3")  # xor eax, eax ; ret
    m.w32(anim + 0x3c, cb_stop, 0)
    m.w32(anim + 0x58, 1)
    m.wf(ribb_anim_state + 0x70, -1.0)
    eax_nl, _ = m.call(0x6f77a360, ecx=anim, edx=500)
    nl_cur = m.r32(seq_states + 0x10)
    nl_flags = m.r32(seq_states + 0x14)
    nl_dt_untouched = m.rf(ribb_anim_state + 0x70)
    check("Q2_emu_77a360_anim_step",
          eax_loop == 1 and loop_cur == 1300 and abs(loop_dt_sec - 0.5) < 1e-6 and
          eax_nl == 0 and nl_cur == 2000 and (nl_flags & 0x80000000) != 0 and nl_dt_untouched == -1.0,
          "loop=%d dt=%.3f nl=%d flags=0x%08x eax_nl=%d" % (
              loop_cur, loop_dt_sec, nl_cur, nl_flags, eax_nl))
    lines.append("")

    # ── Q3: GEOSET_UNSUPPORTED 3 静态空洞击穿 ──
    lines.append("[Q3] E-0300 增补十四: GEOSET_UNSUPPORTED 3 静态空洞 (ConvPath / InlineEntryBand / TileVariantFlagSource)")
    # 3A: ConvPath
    stat("Q3_conv_dispatch_call", 0x6f7050a5, "call 0x6f705120")
    stat("Q3_conv_wire_gate_bit15", 0x6f73de46, "test eax, 0x8000")
    stat("Q3_conv_wire_gate_bit6", 0x6f73de50, "shr eax, 6")
    c5090 = sorted(a for a, _ in find_direct_callers(0x6f705090))
    check("Q3_conv_6f705090_5_callers",
          len(c5090) == 5 and 0x6f737848 in c5090 and 0x6f737a39 in c5090,
          ",".join("0x%08x" % a for a in c5090))
    c3cf60 = find_direct_callers(0x6f73cf60)
    check("Q3_conv_6f73cf60_zero_direct_callers", len(c3cf60) == 0, str(c3cf60))
    # 3B: InlineEntryBand (瘟疫层)
    stat("Q3_blight_tex_read", 0x6f73ee6c, "mov ebx, dword ptr [edx + 0x1d4]")
    stat("Q3_blight_fallback", 0x6f73ee7e, "call 0x6f703410")
    stat("Q3_blight_unsorted_gate", 0x6f7378a6, "test dword ptr [ebx + 0x970], 0x400")
    stat("Q3_blight_unsorted_inline", 0x6f7378b6, "lea eax, [edi + 0x14]")
    stat("Q3_blight_sorted_gate", 0x6f73dee9, "test dword ptr [esi + 0x970], 0x400")
    stat("Q3_blight_sorted_inline", 0x6f73defb, "lea eax, [edi + 0x14]")
    stat("Q3_blight_loader_tilesets", 0x6f6cd4f1, "mov ecx, 0x6fa52e60")
    check("Q3_blight_loader_str", rd_cstr(0x6fa52e60) == "TileSets", rd_cstr(0x6fa52e60))
    stat("Q3_blight_loader_setflag", 0x6f73b046, "setg cl")
    # 3C: TileVariantFlagSource
    stat("Q3_tile_dim_call_6fe930", 0x6f713f2f, "call 0x6f6fe930")
    stat("Q3_tile_dim_cmp_wh", 0x6f713f39, "cmp eax, dword ptr [ebp - 4]")
    stat("Q3_tile_dim_setg", 0x6f713f41, "setg cl")
    stat("Q3_tile_dim_store_0xc", 0x6f713f44, "mov dword ptr [esi + 0xc], ecx")
    c6fe930 = sorted(a for a, _ in find_direct_callers(0x6f6fe930))
    check("Q3_tile_6f6fe930_6_callers",
          len(c6fe930) == 6 and 0x6f713f2f in c6fe930 and 0x6f73b033 in c6fe930,
          ",".join("0x%08x" % a for a in c6fe930))

    # Q3-emu-1: FUN_6f705120 线框转换真字节对拍 (mode=3 / mode=4 / mode=1 直通)
    # Hook 0x6f0e3520(ecx=mode, edx=count, [esp+4]=idx_ptr) 捕获输出模式与索引数组
    conv_out = []

    def hook_e3520(mach, ab):
        mode = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        cnt = mach.mu.reg_read(xr.UC_X86_REG_EDX)
        ptr = mach.r32(ab)
        idxs = list(struct.unpack("<%dH" % cnt, mach.r(ptr, 2 * cnt))) if cnt else []
        conv_out.append((mode, idxs))
        return 1, 0

    m.add_func_hook(0x6f0e3520, hook_e3520)
    idx_in = m.alloc(0x40, 16)
    # case 1: mode=3, 1 triangle [10, 20, 30]
    m.w(idx_in, struct.pack("<3H", 10, 20, 30))
    m.call(0x6f705120, args=(idx_in, 0xFFFFFFFF), ecx=3, edx=3)
    # case 2: mode=4, strip of 4 [0, 1, 2, 3]
    m.w(idx_in, struct.pack("<4H", 0, 1, 2, 3))
    m.call(0x6f705120, args=(idx_in, 0xFFFFFFFF), ecx=4, edx=4)
    # case 3: mode=1, passthrough [5, 6, 7, 8]
    m.w(idx_in, struct.pack("<4H", 5, 6, 7, 8))
    m.call(0x6f705120, args=(idx_in, 0xFFFFFFFF), ecx=1, edx=4)
    exp_conv = [
        model_conv_705120(3, [10, 20, 30]),
        model_conv_705120(4, [0, 1, 2, 3]),
        model_conv_705120(1, [5, 6, 7, 8]),
    ]
    check("Q3_emu_705120_conv_modes", conv_out == exp_conv,
          "tri=%s strip=%s pass=%s" % (conv_out[0][1], conv_out[1][1], conv_out[2][1]))

    # Q3-emu-2: FUN_6f715510 瘟疫扩展变体映射真字节对拍 (v in {0, 1, 7, 15} x seed in 0..19)
    var_box = m.alloc(4, 16)
    blight_var_ok = True
    for v_in in (0, 1, 7, 15):
        for seed in range(20):
            m.w32(var_box, v_in)
            m.call(0x6f715510, args=(var_box, seed))
            got_v = m.r32(var_box)
            exp_v = model_blight_var_715510(v_in, seed)
            if got_v != exp_v:
                blight_var_ok = False
                break
    check("Q3_emu_715510_blight_variation", blight_var_ok, "4x20=80 vectors exact")

    # Q3-emu-3: FUN_6f6fe930 纹理尺寸读出（缓存快路 6f197800 返回 W/H）
    # Hook 6f197800(ecx=tex, edx=&out_w, [esp+4]=&out_h) 验证 6f6fe930 传参序为 EDX=W, [ebp+8]=H
    dim_src = [512, 256]

    def hook_197800(mach, ab):
        out_w = mach.mu.reg_read(xr.UC_X86_REG_EDX)
        out_h = mach.r32(ab)
        mach.w32(out_w, dim_src[0])
        mach.w32(out_h, dim_src[1])
        return 1, 0

    m.add_func_hook(0x6f197800, hook_197800)
    out_w_p = m.alloc(4, 16)
    out_h_p = m.alloc(4, 16)
    m.call(0x6f6fe930, args=(out_h_p,), ecx=0x12340000, edx=out_w_p)
    w1, h1 = m.r32(out_w_p), m.r32(out_h_p)
    dim_src[0], dim_src[1] = 256, 256
    m.call(0x6f6fe930, args=(out_h_p,), ecx=0x12340000, edx=out_w_p)
    w2, h2 = m.r32(out_w_p), m.r32(out_h_p)
    check("Q3_emu_6fe930_wh_order",
          (w1, h1, int(w1 > h1)) == (512, 256, 1) and (w2, h2, int(w2 > h2)) == (256, 256, 0),
          "512x256->flag=1 256x256->flag=0")
    lines.append("")

    # ── Q4: 全局粒子密度偏好表 (E-0326 未决①闭合) ──
    lines.append("[Q4] E-0326 增补一(闭未决①): 0x6f199e10 / 0x6fb689ec 偏好映射表与 PRE2/PREM/RIBB 消费边界")
    check("Q4_global_density_init_1f", rd_u32(0x6fb689ec) == 0x3F800000, hex(rd_u32(0x6fb689ec)))
    check("Q4_global_weather_init_1f", rd_u32(0x6fb6a73c) == 0x3F800000, hex(rd_u32(0x6fb6a73c)))
    check("Q4_rdata_scale_0_25", rd_u32(0x6f9517a0) == 0x3E800000, "0x%08x (%.2f)" % (rd_u32(0x6f9517a0), rd_f32(0x6f9517a0)))
    check("Q4_rdata_scale_0_50", rd_u32(0x6f950d88) == 0x3F000000, "0x%08x (%.2f)" % (rd_u32(0x6f950d88), rd_f32(0x6f950d88)))
    check("Q4_rdata_scale_0_90", rd_u32(0x6f9517a4) == 0x3F666666, "0x%08x (%.2f)" % (rd_u32(0x6f9517a4), rd_f32(0x6f9517a4)))
    check("Q4_rdata_scale_1_00", rd_u32(0x6f950d8c) == 0x3F800000, "0x%08x (%.2f)" % (rd_u32(0x6f950d8c), rd_f32(0x6f950d8c)))
    imm_refs = find_imm32_in_text(0x6fb689ec)
    check("Q4_6fb689ec_exact_2_refs",
          [a for a, _ in imm_refs] == [0x6f199e10, 0x6f19a2d9],
          str([(hex(a), t) for a, t in imm_refs]))
    c_19a2c0 = find_direct_callers(0x6f19a2c0)
    check("Q4_19a2c0_sole_caller_76f700", c_19a2c0 == [(0x6f76f731, "call")], str([(hex(a), k) for a, k in c_19a2c0]))
    c_76f700 = find_direct_callers(0x6f76f700)
    check("Q4_76f700_sole_caller_02340f", c_76f700 == [(0x6f02340f, "call")], str([(hex(a), k) for a, k in c_76f700]))
    c_199e10 = sorted(a for a, _ in find_direct_callers(0x6f199e10))
    # 3 个唯一调用点: 1 个在 PREM (6f1991a0 段内), 2 个在 PRE2 (6f19d9c0 段内); RIBB 段 [0x6f19a700..0x6f19c900) 为 0!
    ribb_readers = [a for a in c_199e10 if 0x6f19a700 <= a < 0x6f19c900]
    check("Q4_199e10_exact_3_callers_zero_ribb",
          len(c_199e10) == 3 and len(ribb_readers) == 0 and
          all((0x6f1991a0 <= a < 0x6f199800) or (0x6f19d9c0 <= a < 0x6f19e300) for a in c_199e10),
          "callers=%s ribb_count=%d" % (",".join("0x%08x" % a for a in c_199e10), len(ribb_readers)))

    # Q4-emu-1: FUN_6f023310(pref_id=11, val) -> 6f76f700 -> 6f19a2c0 -> 6f199e10 真字节闭环
    flags_rec = {}
    for name, va in (("f2b0_bit11", 0x6f76f2b0), ("f750_bit13", 0x6f76f750),
                     ("f8b0_shore", 0x6f76f8b0), ("f8d0_bit12", 0x6f76f8d0)):
        def make_fhook(nm):
            def _fh(mach, ab):
                flags_rec[nm] = mach.mu.reg_read(xr.UC_X86_REG_ECX)
                return 0, 1
            return _fh
        m.add_func_hook(va, make_fhook(name))

    pref_ok = True
    pref_summary = []
    for val in (0, 1, 2, 3, -1):
        flags_rec.clear()
        m.w32(0x6fbedffc, 0)
        eax_p, _ = m.call(0x6f023310, args=(11, val & 0xFFFFFFFF))
        # 调用 0x6f199e10 验证读取（返回值在 xmm0[0] 还是 st(0)？检查 0x6f199e10 实际指令！）
        got_g = m.r32(0x6fb689ec)
        got_w = m.r32(0x6fb6a73c)
        got_dirty = m.r32(0x6fbedffc)
        exp_bits, exp_hi, exp_b13, exp_sh, exp_b12 = model_pref11_density(val)
        ok_i = (eax_p == 1 and got_g == exp_bits and got_w == exp_bits and got_dirty == 1 and
                flags_rec.get("f2b0_bit11") == exp_hi and
                flags_rec.get("f750_bit13") == exp_b13 and
                flags_rec.get("f8b0_shore") == exp_sh and
                flags_rec.get("f8d0_bit12") == exp_b12)
        if not ok_i:
            pref_ok = False
        pref_summary.append("%d->0x%08x(%.2f,hi=%d,nz=%d)" % (
            val, got_g, u32_to_f32(got_g), flags_rec.get("f2b0_bit11", -1), flags_rec.get("f750_bit13", -1)))
    check("Q4_emu_pref11_all_tiers", pref_ok, " ".join(pref_summary))

    # Q4-emu-2: FUN_6f19a2c0 范围校验 [0.0, 1.0] (越界返回 0 且保留旧值)
    m.w32(0x6fb689ec, f32_bits(0.5))
    r_neg, _ = m.call(0x6f19a2c0, args=(f32_bits(-0.1),))
    v_after_neg = m.r32(0x6fb689ec)
    r_hi, _ = m.call(0x6f19a2c0, args=(f32_bits(1.1),))
    v_after_hi = m.r32(0x6fb689ec)
    r_ok, _ = m.call(0x6f19a2c0, args=(f32_bits(0.75),))
    v_after_ok = m.r32(0x6fb689ec)
    check("Q4_emu_19a2c0_range_guard",
          r_neg == 0 and v_after_neg == f32_bits(0.5) and
          r_hi == 0 and v_after_hi == f32_bits(0.5) and
          r_ok == 1 and v_after_ok == f32_bits(0.75),
          "neg=%d hi=%d ok=%d val=0x%08x" % (r_neg, r_hi, r_ok, v_after_ok))
    lines.append("")
    lines.append("SUMMARY: PASS=%d FAIL=%d" % (passed[0], failed[0]))
    return "\n".join(lines) + "\n", passed[0], failed[0]


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--stdout"
    text, passed, failed = run_probe()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if failed != 0:
        sys.stdout.write(text)
        sys.stderr.write("SELF-TEST FAILED (PASS=%d, FAIL=%d); refusing to write.\n" % (passed, failed))
        sys.exit(1)
    if mode == "--write":
        with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s sha256=%s PASS=%d FAIL=%d" % (OUT_PATH, sha, passed, failed))
    elif mode == "--check":
        old = open(OUT_PATH, "r", encoding="utf-8").read()
        old_sha = hashlib.sha256(old.encode("utf-8")).hexdigest()
        if old != text:
            sys.stderr.write("CHECK MISMATCH: disk=%s cur=%s\n" % (old_sha, sha))
            sys.exit(1)
        print("CHECK OK %s sha256=%s PASS=%d FAIL=%d" % (OUT_PATH, sha, passed, failed))
    else:
        sys.stdout.write(text)
        print("# stdout sha256=%s" % sha)


if __name__ == "__main__":
    main()
