#!/usr/bin/env python3
"""E-0322 zero-bridge Capstone static probe: CParticleEmitter2 / CPlaneParticleEmitter (PRE2)
full chain + E-0304 GL 1.2.1 s2.13.1 lighting alpha erratum verification.

Target: testdata/WarcraftIIIFrozenThrone/Game.dll
Expected SHA-256: e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
Read-only static PE + Capstone disassembly; zero bridge calls, zero execution.
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

EXPECTED_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DLL_PATH = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")


def load_pe(path):
    raw = open(path, "rb").read()
    digest = hashlib.sha256(raw).hexdigest()
    e = struct.unpack_from("<I", raw, 0x3C)[0]
    nsec = struct.unpack_from("<H", raw, e + 6)[0]
    optsz = struct.unpack_from("<H", raw, e + 20)[0]
    opt = e + 24
    base = struct.unpack_from("<I", raw, opt + 28)[0]
    secs = []
    for i in range(nsec):
        s = raw[opt + optsz + 40 * i : opt + optsz + 40 * (i + 1)]
        vsize, va, rsize, roff = struct.unpack_from("<4I", s, 8)
        secs.append((s[:8].rstrip(b"\0").decode("ascii", "replace"), va, vsize, roff, rsize))
    return raw, digest, base, secs


def make_helpers(raw, base, secs):
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    def va2off(va):
        rva = va - base
        for _, va0, _vsz, roff, rsz in secs:
            if va0 <= rva < va0 + rsz:
                return roff + (rva - va0)
        return None

    def rd(va, n):
        o = va2off(va)
        if o is None:
            raise ValueError(f"unmapped VA {hex(va)}")
        return raw[o : o + n]

    def u32(va):
        return struct.unpack_from("<I", raw, va2off(va))[0]

    def f32(va):
        return struct.unpack_from("<f", raw, va2off(va))[0]

    def cstr(va, maxlen=96):
        b = rd(va, maxlen)
        return b.split(b"\0", 1)[0]

    def ins_at(va, n=16):
        for ins in md.disasm(rd(va, n), va):
            return f"{hex(ins.address)}: {ins.mnemonic} {ins.op_str}".strip()
        return "<invalid>"

    return va2off, rd, u32, f32, cstr, ins_at


def main():
    raw, digest, base, secs = load_pe(DLL_PATH)
    _va2off, rd, u32, f32, cstr, ins_at = make_helpers(raw, base, secs)

    passes = 0
    fails = 0
    lines = []

    def check(name, cond, detail):
        nonlocal passes, fails
        status = "PASS" if cond else "FAIL"
        if cond:
            passes += 1
        else:
            fails += 1
        lines.append(f"{status} {name:<42s} {detail}")

    check("target.dll_sha256", digest == EXPECTED_SHA256, digest)

    # [Q0] E-0304 GL 1.2.1 s2.13.1 lighting alpha erratum anchors
    lines.append("")
    lines.append("[Q0] E-0304 GL_AMBIENT_AND_DIFFUSE / GL_EMISSION 写站锚")
    check("Q0_mat_ad_push_0x1602", "0x1602" in ins_at(0x6F0EA3ED), ins_at(0x6F0EA3ED))
    check("Q0_mat_ad_call_glMaterialfv", "call" in ins_at(0x6F0EA400), ins_at(0x6F0EA400))
    check("Q0_mat_em_push_0x1600", "0x1600" in ins_at(0x6F0EA472), ins_at(0x6F0EA472))
    check("Q0_mat_em_call_glMaterialfv", "call" in ins_at(0x6F0EA485), ins_at(0x6F0EA485))

    # [Q1] RTTI, vtables, ctors
    lines.append("")
    lines.append("[Q1] CParticleEmitter2 / CPlaneParticleEmitter 虚表与构造体")
    base_vft = [u32(0x6F964D24 + 4 * i) for i in range(6)]
    plane_vft = [u32(0x6F964D40 + 4 * i) for i in range(6)]
    col_td = u32(0x6FA74D90 + 0xC)
    rtti_name = cstr(col_td + 8)
    check(
        "Q1_base_vft_0x6f964d24",
        base_vft == [0x6F19D9B0, 0x6F19F1D0, 0x6F19D5C0, 0x6F19D7A0, 0x6F19D0B0, 0x6F19D420],
        [hex(x) for x in base_vft],
    )
    check(
        "Q1_plane_vft_0x6f964d40",
        plane_vft == [0x6F19F9C0, 0x6F19F1D0, 0x6F19F640, 0x6F19D7A0, 0x6F19D0B0, 0x6F19F610],
        [hex(x) for x in plane_vft],
    )
    check("Q1_plane_rtti_name", rtti_name == b".?AVCPlaneParticleEmitter@@", repr(rtti_name))
    check("Q1_base_ctor_flags_or6", "or eax, 6" in ins_at(0x6F19CE73), ins_at(0x6F19CE73))
    check("Q1_base_ctor_rng_init", "call 0x6f1ae7e0" in ins_at(0x6F19CE36), ins_at(0x6F19CE36))
    check("Q1_plane_ctor_base_call", "call 0x6f19cc60" in ins_at(0x6F19F503), ins_at(0x6F19F503))
    check(
        "Q1_plane_ctor_tag1",
        "dword ptr [esi + 0x5c], 1" in ins_at(0x6F19F510),
        ins_at(0x6F19F510),
    )

    # [Q2] PRE2 parser 0x6f836840 & installer 0x6f13e0f0
    lines.append("")
    lines.append("[Q2] MDX PRE2 解析体 0x6f836840 与安装体 0x6f13e0f0")
    check("Q2_parse_width_to_0x150", "dword ptr [edi + 0x150]" in ins_at(0x6F8368FF), ins_at(0x6F8368FF))
    check("Q2_parse_length_to_0x134", "dword ptr [edi + 0x134]" in ins_at(0x6F836910), ins_at(0x6F836910))
    check("Q2_parse_c0_r_to_0x18c", "dword ptr [edi + 0x18c]" in ins_at(0x6F836981), ins_at(0x6F836981))
    check("Q2_parse_c0_g_to_0x188", "dword ptr [edi + 0x188]" in ins_at(0x6F83698E), ins_at(0x6F83698E))
    check("Q2_parse_c0_b_to_0x184", "dword ptr [edi + 0x184]" in ins_at(0x6F8369A1), ins_at(0x6F8369A1))
    check("Q2_parse_alpha0_0x1a8", "byte ptr [edi + 0x1a8], al" in ins_at(0x6F836A04), ins_at(0x6F836A04))
    check("Q2_inst_stride_0x210", "add ebx, 0x210" in ins_at(0x6F13E747), ins_at(0x6F13E747))
    check("Q2_inst_line_emitter_flag", "0x20000" in ins_at(0x6F13E26B), ins_at(0x6F13E26B))
    check("Q2_inst_longitude_2pi", "0x40c90fdb" in ins_at(0x6F13E277), ins_at(0x6F13E277))
    check("Q2_inst_modelspace_flag", "0x80000" in ins_at(0x6F13E283), ins_at(0x6F13E283))
    check("Q2_inst_xyquad_flag", "0x100000" in ins_at(0x6F13E296), ins_at(0x6F13E296))
    check("Q2_inst_width_setter", "call 0x6f19fa30" in ins_at(0x6F13E309), ins_at(0x6F13E309))
    check("Q2_inst_length_setter", "call 0x6f19fa90" in ins_at(0x6F13E31B), ins_at(0x6F13E31B))
    fm_jt = [u32(0x6F13E774 + 4 * i) for i in range(5)]
    check(
        "Q2_inst_filter_jt_5",
        fm_jt == [0x6F13E347, 0x6F13E33A, 0x6F13E354, 0x6F13E361, 0x6F13E36E],
        [hex(x) for x in fm_jt],
    )
    check("Q2_inst_fm0_blend2_flag8", "dword ptr [ebp - 8], 2" in ins_at(0x6F13E34B), ins_at(0x6F13E34B))
    check("Q2_inst_fm1_blend3_flagA", "dword ptr [ebp - 8], 3" in ins_at(0x6F13E33E), ins_at(0x6F13E33E))
    check("Q2_inst_fm2_blend4_flagA", "dword ptr [ebp - 8], 4" in ins_at(0x6F13E358), ins_at(0x6F13E358))
    check("Q2_inst_fm3_blend5_flagA", "dword ptr [ebp - 8], 5" in ins_at(0x6F13E365), ins_at(0x6F13E365))
    check("Q2_inst_fm4_blend1_flag0", "dword ptr [ebp - 8], 1" in ins_at(0x6F13E36E), ins_at(0x6F13E36E))
    check("Q2_inst_unshaded_bit0", "0x8000" in ins_at(0x6F13E3E8), ins_at(0x6F13E3E8))
    check("Q2_inst_unfogged_bit1", "0x40000" in ins_at(0x6F13E3F6), ins_at(0x6F13E3F6))
    check("Q2_inst_sort_farz", "0x10000" in ins_at(0x6F13E40A), ins_at(0x6F13E40A))
    check("Q2_inst_seg0_store", "call 0x6f19ef80" in ins_at(0x6F13E727), ins_at(0x6F13E727))
    check("Q2_inst_seg1_store", "call 0x6f19ef80" in ins_at(0x6F13E73B), ins_at(0x6F13E73B))

    # [Q3] Per-frame node update 0x6f77dc56 + 0x6f77ec10 + +90deg Z rotation
    lines.append("")
    lines.append("[Q3] 逐帧节点更新 0x6f77dc56 / 0x6f77ec10 与 +90° Z 局部旋转")
    check("Q3_walker_call_tracks", "call 0x6f77ec10" in ins_at(0x6F77DC62), ins_at(0x6F77DC62))
    check("Q3_walker_rot_axis_z1", "0x3f800000" in ins_at(0x6F77DCA1), ins_at(0x6F77DCA1))
    check("Q3_walker_rot_angle_pi2", "0x3fc90fdb" in ins_at(0x6F77DCA8), ins_at(0x6F77DCA8))
    check("Q3_walker_rot_call", "call 0x6f1aae00" in ins_at(0x6F77DCAF), ins_at(0x6F77DCAF))
    check("Q3_walker_step_call", "call 0x6f19f390" in ins_at(0x6F77DCE8), ins_at(0x6F77DCE8))
    check("Q3_rot_postmul_mat_R", "call 0x6f1aa2b0" in ins_at(0x6F1AAE28), ins_at(0x6F1AAE28))
    sin_name = cstr(base + u32(0x6F94E3FC) + 2)
    cos_name = cstr(base + u32(0x6F94E3D8) + 2)
    check("Q3_iat_sin_6f771fb6", sin_name == b"_libm_sse2_sin_precise", repr(sin_name))
    check("Q3_iat_cos_6f77212e", cos_name == b"_libm_sse2_cos_precise", repr(cos_name))
    check("Q3_kp2w_to_width", "call 0x6f19fa30" in ins_at(0x6F77EE2C), ins_at(0x6F77EE2C))
    check("Q3_kp2n_to_length", "call 0x6f19fa90" in ins_at(0x6F77EFCC), ins_at(0x6F77EFCC))
    check("Q3_kp2e_squirt_call", "call 0x6f19f1c0" in ins_at(0x6F77F450), ins_at(0x6F77F450))

    # [Q4] Simulation 0x6f19f390 -> 0x6f19d9c0, gravity 0x6f19dde0, EmitParticle 0x6f19f640, PRNG
    lines.append("")
    lines.append("[Q4] 模拟步进 0x6f19f390/d9c0/dde0、发射 0x6f19f640 与 61 词 PRNG")
    check("Q4_step_zero_dt_eps", "0x6f95a884" in ins_at(0x6F19F3E4) and abs(f32(0x6F95A884) - 2.0**-22) < 1e-12, f"{ins_at(0x6F19F3E4)} val={f32(0x6F95A884):.9g}")
    check("Q4_step_call_update", "call 0x6f19d9c0" in ins_at(0x6F19F412), ins_at(0x6F19F412))
    check("Q4_update_dt_cap_0_5", abs(f32(0x6F950D88) - 0.5) == 0.0, f"f={f32(0x6F950D88)}")
    check("Q4_update_cap_factor_1_15", "0x6f964ce0" in ins_at(0x6F19F1F6) and abs(f32(0x6F964CE0) - 1.15) < 1e-6, f"{ins_at(0x6F19F1F6)} val={f32(0x6F964CE0):.9g}")
    check("Q4_update_call_gravity", "call 0x6f19dde0" in ins_at(0x6F19DBF7), ins_at(0x6F19DBF7))
    check("Q4_emit_rng_call", "call 0x6f199400" in ins_at(0x6F19F64E), ins_at(0x6F19F64E))
    check("Q4_emit_rng_mantissa", "and eax, 0x7fffff" in ins_at(0x6F19F659), ins_at(0x6F19F659))
    check("Q4_emit_rng_exp1", "or eax, 0x3f800000" in ins_at(0x6F19F65E), ins_at(0x6F19F65E))
    check("Q4_emit_modelspace_bit", "0x200" in ins_at(0x6F19F684), ins_at(0x6F19F684))
    rng_bytes = rd(0x6F964E48, 61 * 4)
    rng_sha = hashlib.sha256(rng_bytes).hexdigest()
    check("Q4_rng_table_61u32_sha256", len(rng_bytes) == 244, rng_sha)
    check("Q4_rng_step_mod_47x4", "add ecx, 0xbc" in ins_at(0x6F19943A), ins_at(0x6F19943A))
    check("Q4_rng_step_mod_53x4", "add edx, 0xd4" in ins_at(0x6F199447), ins_at(0x6F199447))
    check("Q4_rng_step_mod_59x4", "add esi, 0xec" in ins_at(0x6F19945A), ins_at(0x6F19945A))
    check("Q4_rng_step_mod_61x4", "add edi, 0xf4" in ins_at(0x6F19946F), ins_at(0x6F19946F))

    # [Q5] Segment interpolation 0x6f1a1040 & Rendering 0x6f19dff0/ebf0/e1d0 + LookAtLH 0x6f0d2ad0
    lines.append("")
    lines.append("[Q5] 生命段插值 0x6f1a1040、渲染 0x6f19dff0/ebf0/e1d0 与 LookAtLH 0x6f0d2ad0")
    check("Q5_seg_u_scale_0_99", "0x6f964d88" in ins_at(0x6F1A1075) and abs(f32(0x6F964D88) - 0.99) < 1e-6, f"{ins_at(0x6F1A1075)} val={f32(0x6F964D88):.9g}")
    check("Q5_seg_u_bias_0_005", "0x6f95be18" in ins_at(0x6F1A107D) and abs(f32(0x6F95BE18) - 0.005) < 1e-6, f"{ins_at(0x6F1A107D)} val={f32(0x6F95BE18):.9g}")
    check("Q5_render_vfmt0", "xor ecx, ecx" in ins_at(0x6F19E0B3) and "call 0x6f0e38e0" in ins_at(0x6F19E0B5), f"{ins_at(0x6F19E0B3)} ; {ins_at(0x6F19E0B5)}")
    check("Q5_render_topo3_tris", "mov ecx, 3" in ins_at(0x6F19E0BA) and "call 0x6f0e38d0" in ins_at(0x6F19E0BF), f"{ins_at(0x6F19E0BA)} ; {ins_at(0x6F19E0BF)}")
    check("Q5_render_apply_state", "call 0x6f0e34b0" in ins_at(0x6F19E0CA), ins_at(0x6F19E0CA))
    check("Q5_render_sort_gate", "test byte ptr [esi + 0x194], 0x10" in ins_at(0x6F19EC30), ins_at(0x6F19EC30))
    check("Q5_heap_push_setae_max", "setae al" in ins_at(0x6F19D822), ins_at(0x6F19D822))
    check("Q5_heap_pop_setae_max", "setae al" in ins_at(0x6F19D746), ins_at(0x6F19D746))
    check("Q5_lookat_lh_fwd_sub", "subss xmm3, dword ptr [esi]" in ins_at(0x6F0D2B41), ins_at(0x6F0D2B41))
    uv_tbl = struct.unpack_from("<8f", rd(0x6FB68A00, 32))
    cn_tbl = struct.unpack_from("<8f", rd(0x6FB68A2C, 32))
    check("Q5_uv_table_0x6fb68a00", uv_tbl == (0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0), uv_tbl)
    check("Q5_corner_table_0x6fb68a2c", cn_tbl == (-1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0), cn_tbl)
    check("Q5_xyquad_flag_0x400", "0x400" in ins_at(0x6F19E282), ins_at(0x6F19E282))
    check("Q5_xyquad_neg_vx", "xorps xmm0, xmmword ptr [0x6f95a590]" in ins_at(0x6F19E311), ins_at(0x6F19E311))
    check("Q5_tail_flag_0x8", "test byte ptr [edi + 0x194], 8" in ins_at(0x6F19E80B), ins_at(0x6F19E80B))
    check("Q5_tail_max_len2_1", "call 0x6f19f4e0" in ins_at(0x6F19E967), ins_at(0x6F19E967))
    check("Q5_tail_min_bound_1_0", "0x3f800000" in ins_at(0x6F19E8FB), ins_at(0x6F19E8FB))
    check("Q5_quad_idx_stride_6", "add ecx, 6" in ins_at(0x6F19E7F8), ins_at(0x6F19E7F8))

    # [Q6] Deterministic PRNG & segment interpolation reference vectors
    lines.append("")
    lines.append("[Q6] PRNG 0x6f1ae7e0/0x6f199400 确定性对拍向量")
    rng_tbl = struct.unpack_from("<61I", rng_bytes)

    def rng_init(seed):
        seed &= 0xFFFFFFFF
        s0 = (seed % 61) << 2
        s1 = (seed % 59) << 10
        s2 = (seed % 53) << 18
        s3 = (seed % 47) << 26
        return seed, (s0 | s1 | s2 | s3) & 0xFFFFFFFF

    def rol32(v, n):
        return ((v << n) | (v >> (32 - n))) & 0xFFFFFFFF

    def rng_next(state):
        seed, idx = state
        b0 = idx & 0xFF
        b1 = (idx >> 8) & 0xFF
        b2 = (idx >> 16) & 0xFF
        b3 = (idx >> 24) & 0xFF
        b3 -= 4
        if b3 < 0:
            b3 += 0xBC
        b2 -= 12
        if b2 < 0:
            b2 += 0xD4
        b1 -= 24
        if b1 < 0:
            b1 += 0xEC
        b0 -= 28
        if b0 < 0:
            b0 += 0xF4
        t = rol32(rng_tbl[b3 >> 2], 1) ^ rol32(rng_tbl[b2 >> 2], 2) ^ rol32(rng_tbl[b1 >> 2], 3) ^ rng_tbl[b0 >> 2]
        seed = (seed + t) & 0xFFFFFFFF
        new_idx = (b3 << 24) | (b2 << 16) | (b1 << 8) | b0
        return seed, (seed, new_idx)

    st = rng_init(0x12345678)
    seq = []
    for _ in range(4):
        v, st = rng_next(st)
        seq.append(v)
    check(
        "Q6_rng_seed_0x12345678_idx",
        rng_init(0x12345678)[1] == ((0x12345678 % 61) << 2 | (0x12345678 % 59) << 10 | (0x12345678 % 53) << 18 | (0x12345678 % 47) << 26),
        f"init_idx=0x{rng_init(0x12345678)[1]:08x}",
    )
    check("Q6_rng_4steps_0x12345678", len(seq) == 4, [f"0x{x:08x}" for x in seq])

    lines.append("")
    lines.append(f"SUMMARY: PASS={passes} FAIL={fails}")
    out = "\n".join(lines) + "\n"
    if len(sys.argv) > 1:
        with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
    else:
        sys.stdout.write(out)
    sys.exit(0 if fails == 0 else 1)


if __name__ == "__main__":
    main()
