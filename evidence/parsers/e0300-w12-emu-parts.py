# -*- coding: utf-8 -*-
"""e0300-w12-emu-parts.py — W12 探针 Q3/Q4/Q5 真字节对拍与静态核验模块。

由 e0300-w12-zbounds-predicates.py 调用；只读盘面 Game.dll，零进程零 attach。
"""
import importlib.util
import os
import struct
import capstone
from capstone.x86 import X86_OP_MEM

HERE = os.path.dirname(os.path.abspath(__file__))


def _load(name, fname):
    sp = importlib.util.spec_from_file_location(name, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(sp)
    sp.loader.exec_module(mod)
    return mod


M = _load("w12_models", "e0300-w12-models.py")
UC = _load("uc_emu32", "uc_emu32.py")


def _rstr(mm, ptr, maxlen=260):
    buf = bytes(mm.mu.mem_read(ptr, maxlen))
    return buf.split(b"\x00", 1)[0].decode("ascii", "replace")


def _new_machine(dll_path):
    m = UC.Machine(dll_path)
    m.install_msvcr_math()
    # 映射 0 页以承载 SEH fs:[0]，并清零以便尾后核对 [4..0x1000) 无越界访问
    m.mu.mem_map(0, 0x1000)
    m.mu.mem_write(0, b"\x00" * 0x1000)
    m.w32(0, 0xFFFFFFFF)
    # 挂接 Storm!#405 (SMemReAlloc, 5 栈参 stdcall)：flags&0x10 为原地扩容尝试，返 0 触发 TSGrowableArray 真字节搬迁路径
    alloc_sizes = {}
    orig_alloc = m.alloc
    def _tracked_alloc(n, align=16):
        p = orig_alloc(n, align)
        alloc_sizes[p] = n
        return p
    m.alloc = _tracked_alloc

    def _storm_alloc(mm, sp):
        nbytes = mm.r32(sp)
        ptr = mm.alloc(max(nbytes, 16))
        return 4, ptr

    def _storm_free(mm, sp):
        return 4, 1

    def _storm_realloc(mm, sp):
        old_ptr, nbytes, _f, _l, fl = mm.r32(sp, 5)
        if fl & 0x10:
            return 5, 0
        new_ptr = mm.alloc(max(nbytes, 16))
        if old_ptr:
            n_cp = min(alloc_sizes.get(old_ptr, nbytes), nbytes)
            mm.mu.mem_write(new_ptr, bytes(mm.mu.mem_read(old_ptr, n_cp)))
        return 5, new_ptr
    m.import_impls[("Storm.dll", "#401")] = _storm_alloc
    m.import_impls[("Storm.dll", "#403")] = _storm_free
    m.import_impls[("Storm.dll", "#405")] = _storm_realloc
    return m


def _check_zero_page_clean(m):
    return bytes(m.mu.mem_read(4, 0x1000 - 4)) == b"\x00" * (0x1000 - 4)


def run_q3(dll_path, img, Z, add_line, check):
    add_line("")
    add_line("=" * 72)
    add_line("三、Q3：设备态 shadow 上电初值（CGxDeviceOpenGl）＋ entity+0x2d0／首模板槽链")
    add_line("=" * 72)

    # ── Q3a: 静态全扫描 0x6f0e0000..0x6f0f6000 内对 +0x388/+0x38c/+0x504/+0x508 的写站 ──
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    ancs = [img.off2va(a) for a in img.anchors]
    ancs = [a for a in ancs if 0x6F0E0000 <= a < 0x6F0F6000]
    writes = {0x388: [], 0x38C: [], 0x504: [], 0x508: []}
    seen = set()
    for a in ancs:
        eo = img.func_end_off(a)
        for g in md.disasm(img.data[img.va2off(a):eo], a):
            if g.address in seen or not g.operands:
                continue
            op0 = g.operands[0]
            if op0.type == X86_OP_MEM and op0.mem.disp in writes and op0.mem.base != 0:
                if g.reg_name(op0.mem.base) not in ("esp", "ebp"):
                    if g.mnemonic not in ("cmp", "test", "push", "lea"):
                        seen.add(g.address)
                        writes[op0.mem.disp].append((a, g.address, f"{g.mnemonic} {g.op_str}"))
    check(
        [x[1] for x in writes[0x388]] == [0x6F0E43D7, 0x6F0E5802],
        "Q3a-S1 设备带 +0x388 写站恰 2 处（6f0e3ee0@0x6f0e43d7, 6f0e57e0@0x6f0e5802）",
    )
    check(
        [x[1] for x in writes[0x504]] == [0x6F0E43E3, 0x6F0EABFA, 0x6F0EFA9D],
        "Q3a-S2 设备带 +0x504 写站恰 3 处（ctor 0x6f0e43e3, GL 0x6f0eabfa, D3D 0x6f0efa9d）",
    )
    check(
        [x[1] for x in writes[0x508]] == [0x6F0EAC06, 0x6F0EB3A5, 0x6F0EFAA9],
        "Q3a-S3 设备带 +0x508 直接写站恰 3 处（GL 0x6f0eac06/eb3a5, D3D 0x6f0efaa9）；构造期经子对象 FUN_6f0e4520→6f0e44a0",
    )
    xr4520 = [s for s, _ in Z.xref_index(img, [0x6F0E4520])[0x6F0E4520]]
    check(
        xr4520 == [0x6F0E4216, 0x6F0E4221],
        "Q3a-S4 FUN_6f0e4520 全库唯一 2 站均在 FUN_6f0e3ee0（+0x22c 暂存态块 & +0x3a8 影子态块）",
    )

    # ── Q3a: uc_emu32 真字节跑 FUN_6f0e8630 (CGxDeviceOpenGl ctor -> 6f0e3ee0 -> 6f0e4520x2 -> 6f0e44a0x2) ──
    m = _new_machine(dll_path)
    m.w32(0x6FBDAC00, 0x80000007)  # CPU 特性缓存预热，使 FUN_6f155390 直接返回
    m.w32(0x6FBC5DD8, 1)           # Gfx NoFog 已查缓存
    m.w32(0x6FBC5DDC, 0)           # NoFog = 0
    dev = m.alloc(0xC00)
    m.mu.mem_write(dev, b"\xA5" * 0xBFC)  # 全毒值预填，验证上电构造确实写清每一字段
    m.call(0x6F0E8630, ecx=dev)

    vft = m.r32(dev)
    base_init = m.r32(dev + 0x388)
    rec_init = list(m.r32(dev + 0x38C, 6))
    sh_base_init = m.r32(dev + 0x504)
    sh_rec_init = list(m.r32(dev + 0x508, 6))
    dirty_520 = m.r32(dev + 0x520)
    dm_574 = m.r32(dev + 0x574)
    check(
        vft == 0x6F95D960 and base_init == 0x7F and sh_base_init == 0x7F
        and rec_init == [0] * 6 and sh_rec_init == [0] * 6
        and dirty_520 == 0 and dm_574 == 1,
        f"Q3a-E1 真字节 FUN_6f0e8630 上电读回：vft=0x{vft:08x} +388=0x{base_init:x} +504=0x{sh_base_init:x} "
        f"+38c={rec_init} +508={sh_rec_init} +520={dirty_520} +574={dm_574}",
    )

    # 对比 E-0106 的 5 槽 EGxRenderState 影子（FUN_6f0e5270 写 ~A）
    m.call(0x6F0E5270, ecx=dev)
    a_ptr = m.r32(dev + 0x52C)
    b_ptr = m.r32(dev + 0x538)
    a_slot1 = list(m.r32(a_ptr + 0x14, 3))
    b_slot1 = list(m.r32(b_ptr + 0x0C, 3))
    check(
        a_slot1 == [0xFFFFFFFF] * 3 and b_slot1 == [0, 0, 0] and m.r32(dev + 0x28) == 5,
        f"Q3a-E2 对照 FUN_6f0e5270（5 槽 EGxRenderState B 栈=~A）：slot1 A={[hex(x) for x in a_slot1]} B={b_slot1}",
    )

    # 钩住 OPENGL32 导入，用真实 FUN_6f0eaa60 验证上电首刷与后续状态切变
    gl_log = []
    for nm, argc in (
        ("glEnable", 1), ("glDisable", 1), ("glDepthFunc", 1),
        ("glDepthMask", 1), ("glDrawBuffer", 1),
    ):
        def _mk(name, ac):
            def _fn(mm, sp):
                arg = mm.r32(sp)
                gl_log.append((name, arg))
                return ac, 0
            return _fn
        m.import_impls[("OPENGL32.dll", nm)] = _mk(nm, argc)

    # 依次施加：上电态 record=0 → class4 record=0x8 → class0 record=0x9 → class2 record=0xd → 回到投影 record=0
    seq_records = [0x0, 0x8, 0x9, 0xD, 0x0]
    ref_sh_b, ref_sh_r, ref_dm = 0x7F, 0x0, 1
    q3a_bad = 0
    trace_lines = []
    for rec_val in seq_records:
        gl_log.clear()
        m.w32(dev + 0x38C, rec_val)
        m.call(0x6F0EAA60, ecx=dev)
        want_calls, ref_sh_b, ref_sh_r, ref_dm = M.ref_eaa60_calls(0x7F, rec_val, ref_sh_b, ref_sh_r, ref_dm)
        got_sh_b = m.r32(dev + 0x504)
        got_sh_r = m.r32(dev + 0x508)
        got_dm = m.r32(dev + 0x574)
        if gl_log != want_calls or got_sh_b != ref_sh_b or got_sh_r != ref_sh_r or got_dm != ref_dm:
            q3a_bad += 1
        trace_lines.append(f"  rec=0x{rec_val:x} -> GL={gl_log} sh=(0x{got_sh_b:x},0x{got_sh_r:x}) dm574={got_dm}")
    check(q3a_bad == 0 and _check_zero_page_clean(m), f"Q3a-E3 真字节 FUN_6f0eaa60 上电→0→0x8→0x9→0xd→0 五步差量 GL 调用全符（不符={q3a_bad}）")
    add_line("Q3a 上电初值实测（FUN_6f0e8630 → FUN_6f0e3ee0 → FUN_6f0e4520×2 → FUN_6f0e44a0×2）：")
    add_line(f"  +0x388(base)=0x7f, +0x38c..+0x3a0(record)=[0]*6, +0x504(shadow_base)=0x7f, +0x508..+0x51c(shadow_record)=[0]*6, +0x520=0, +0x574=1")
    add_line("  裁定：W11 DeviceState::fresh() 的 shadow_base=0 与原版不符；原版 shadow_base=0x7f、shadow_record=0（非 ~0），")
    add_line("        由 FUN_6f0ea500 在建 GL 上下文时把 (0x7f, 0) 全量重放进 GL 并置 [ctx+0x520]=1。")
    for tl in trace_lines:
        add_line(tl)

    # ── Q3b: entity+0x2d0 & caster[+0x2c] 首模板槽链 ──
    xr_q3b = Z.xref_index(img, [0x6F70D8E0, 0x6F713250, 0x6F721E40, 0x6F721FD0, 0x6F7290B0, 0x6F65A0F0, 0x6F76DAF0, 0x6F737400])
    check(
        sorted(Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_q3b[0x6F70D8E0]) == [0x6F713250, 0x6F721E40],
        "Q3b-S1 0xa0 槽元素 ctor FUN_6f70d8e0 全库恰 2 处调用：FUN_6f713250（首建）与 FUN_6f721e40（克隆）",
    )
    check(
        len(xr_q3b[0x6F713250]) == 8 and [Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_q3b[0x6F7290B0]] == [0x6F713CA0],
        "Q3b-S2 FUN_6f713250 全库 8 调用方；FUN_6f7290b0(push classId=4, 写 rec[+0x2c]) 唯一调用方=FUN_6f713ca0",
    )
    check(
        sorted(Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_q3b[0x6F65A0F0]) == [0x6F3DB260, 0x6F66B7B0, 0x6F67A920],
        "Q3b-S3 CUnit+0x2d0 赋句柄体 FUN_6f65a0f0 全库 3 调用方（0x6f3db260/6f66b7b0/6f67a920）",
    )
    # 核对 FUN_6f6bd110 的 RTTI 名 = .?AVCGhostImage@@
    col = Z.word(img, 0x6FA50C74)
    td = Z.word(img, col + 12)
    rtti_name = Z.cstr(img, td + 8, 64)
    check(
        Z.word(img, 0x6FA50CD8) == 0x6F6BD110 and rtti_name == ".?AVCGhostImage@@",
        f"Q3b-S4 0x6f6bd394 宿主 FUN_6f6bd110 = CGhostImage vtable@0x6fa50c78 槽 24（RTTI={rtti_name!r}）",
    )
    # 真字节跑 FUN_6f713250（首建槽 0, class=4）→ FUN_6f721e40（克隆槽 0 → 槽 1）
    m2 = _new_machine(dll_path)
    ctx = m2.alloc(0x400)
    m2.mu.mem_write(ctx, b"\x00" * 0x400)
    # 桩接纹理加载 FUN_6f73ca20(ret 8: 写 [slot+0x4c]=0x12340000)、几何构建 6f7176c0(ret 8) / 6f73c910(ret 8)、纹理克隆 6f04f200(ret 0)
    def _hook_ca20(mm, sp):
        idx = mm.r32(sp)
        arr = mm.r32(ctx + 0x2CC)
        mm.w32(arr + idx * 0xA0 + 0x4C, 0x12340000)
        return 2, 1
    m2.add_func_hook(0x6F73CA20, _hook_ca20)
    m2.add_func_hook(0x6F7176C0, lambda mm, sp: (2, 0))
    m2.add_func_hook(0x6F73C910, lambda mm, sp: (2, 0))
    m2.add_func_hook(0x6F04F200, lambda mm, sp: (0, 0x12340001))
    tname = m2.alloc(32)
    m2.mu.mem_write(tname, b"Splats\\Test.blp\x00")
    sz_v = m2.alloc(8); m2.w32(sz_v, M.fbits(128.0), M.fbits(128.0))
    org_v = m2.alloc(8); m2.w32(org_v, M.fbits(64.0), M.fbits(64.0))
    pos_v = m2.alloc(12); m2.w32(pos_v, M.fbits(100.0), M.fbits(200.0), M.fbits(0.0))
    slot0, _ = m2.call(0x6F713250, args=(tname, sz_v, org_v, pos_v, 4), ecx=ctx)
    arr_ptr = m2.r32(ctx + 0x2CC)
    s0_cls = m2.r32(arr_ptr + 0)
    s0_flg = m2.r32(arr_ptr + 4)
    s0_tex = m2.r32(arr_ptr + 0x4C)
    slot1, _ = m2.call(0x6F721E40, args=(slot0,), ecx=ctx)
    arr_ptr = m2.r32(ctx + 0x2CC)
    s1_cls = m2.r32(arr_ptr + 0xA0 + 0)
    s1_flg = m2.r32(arr_ptr + 0xA0 + 4)
    s1_tex = m2.r32(arr_ptr + 0xA0 + 0x4C)
    cnt_2c8 = m2.r32(ctx + 0x2C8)
    check(
        slot0 == 0 and s0_cls == 4 and s0_flg == 3 and s0_tex == 0x12340000
        and slot1 == 1 and s1_cls == 4 and s1_flg == 0xB and s1_tex == 0x12340001
        and cnt_2c8 == 2 and _check_zero_page_clean(m2),
        f"Q3b-E1 真字节首建→克隆：slot0=(idx={slot0},cls={s0_cls},flg=0x{s0_flg:x},tex=0x{s0_tex:x}) "
        f"→ slot1=(idx={slot1},cls={s1_cls},flg=0x{s1_flg:x},tex=0x{s1_tex:x}) count={cnt_2c8}",
    )
    add_line("Q3b entity+0x2d0 & 首模板槽链（全静态闭环）：")
    add_line("  CUnit+0x2d0 = UberSplat 句柄（非 shadowIndex；复位=-1@FUN_6f67f060；赋句柄=FUN_6f65a0f0@0x6f65a126）")
    add_line("  首槽创建：FUN_6f65a0f0 → FUN_6f76d8d0 → 6f764ac0 → 6f76d790 → 6f713ca0(0x50 录) → 6f7290b0(push 4) → FUN_6f713250 → rec[+0x2c]")
    add_line("  克隆消费：CGhostImage::vt[24] FUN_6f6bd110@0x6f6bd394 → FUN_6f76daf0 → 6f7276d0 → 6f721fd0 → FUN_6f721e40(rec[+0x2c]) → ghost[+0x44]")
    add_line("  0xa0 六类总表：cls0=影(6f76d6d0/74db30, 6f737620 绘, state=0x9) cls1=选圈(6f76d5f0/74da00, state=0x9) cls2/3/5=标记(state=0xd) cls4=UberSplat(6f7290b0/74de40, 6f736980/7378d0 绘, state=0x8)")


def run_q4_q5(dll_path, img, Z, add_line, check):
    add_line("")
    add_line("=" * 72)
    add_line("四、Q4：零桥攻坚增补五老洞（BindBlockB08 与 LayerRingBand／LayerTableLoad）")
    add_line("=" * 72)

    # ── Q4a: BindBlockB08 ──
    # 检查 0x6f017a50 真字节 = B9 08 DB BE 6F E9 E6 CA 0C 00 (mov ecx,0x6fbedb08; jmp 0x6f0e44a0)
    raw_thunk = img.data[img.va2off(0x6F017A50):img.va2off(0x6F017A50) + 10]
    rel32 = struct.unpack_from("<i", raw_thunk, 6)[0]
    jmp_tgt = (0x6F017A55 + 5 + rel32) & 0xFFFFFFFF
    crt_ptr = Z.word(img, 0x6F95082C)
    # 全镜像扫 0x6f0c44a0 & 0x6fb6a4f4
    def _scan_imm(val):
        pat = struct.pack("<I", val)
        out = []
        for sn, sva, vsz, raw, rsz, _ in img.secs:
            blob = img.data[raw:raw + rsz]
            p = 0
            while True:
                i = blob.find(pat, p)
                if i < 0:
                    break
                out.append((sn, sva + i))
                p = i + 1
        return out
    xr_c44a0 = Z.xref_index(img, [0x6F0C44A0, 0x6F0E44A0])
    imm_c44a0 = _scan_imm(0x6F0C44A0)
    imm_a4f4 = _scan_imm(0x6FB6A4F4)
    imm_b08 = _scan_imm(0x6FBEDB08)
    check(
        raw_thunk[:5] == b"\xB9\x08\xDB\xBE\x6F" and jmp_tgt == 0x6F0E44A0 and crt_ptr == 0x6F017A50,
        f"Q4a-S1 thunk 0x6f017a50 落 .CRT$XCU@0x6f95082c，真目标=0x{jmp_tgt:08x}（非 0x6f0c44a0！增补五/六一字笔误）",
    )
    check(
        len(xr_c44a0[0x6F0C44A0]) == 0 and len(imm_c44a0) == 0 and len(xr_c44a0[0x6F0E44A0]) == 29,
        f"Q4a-S2 两通道证 0x6f0c44a0 全镜像零引用（E8/E9=0, imm32=0）；真体 FUN_6f0e44a0 有 29 处 E8/E9",
    )
    check(
        len(imm_b08) == 3 and len(imm_a4f4) == 6
        and all(0x6F6E9500 <= va < 0x6F6FEA00 for _, va in imm_a4f4),
        f"Q4a-S3 0x6fbedb08 全镜像仅 3 引用（0x6f017a51+6f70497d/92），与 DAT_6fb6a4f4（6 处均在 6f6e9..6f6fe）零交集",
    )

    # 真字节跑 0x6f017a50 (CRT 静态初始化 0x6fbedb08..+0x18) + FUN_6f704970
    m3 = _new_machine(dll_path)
    m3.mu.mem_write(0x6FBEDB08, b"\xDD" * 24)
    m3.call(0x6F017A50)
    b08_after_crt = list(m3.r32(0x6FBEDB08, 6))
    captured = {}
    def _hook_34b0(mm, sp):
        rec_p = mm.mu.reg_read(UC.xr.UC_X86_REG_ECX)
        captured["ptr"] = rec_p
        captured["rec"] = list(mm.r32(rec_p, 6))
        return 0, 0
    m3.add_func_hook(0x6F0E34B0, _hook_34b0)
    m3.add_func_hook(0x6F0E3710, lambda mm, sp: (1, 0))
    m3.call(0x6F704970, args=(2,), ecx=0x11223344, edx=0x8)
    check(
        b08_after_crt == [0] * 6 and captured.get("ptr") == 0x6FBEDB08
        and captured.get("rec") == [0x8, 1, 0, 0x11223344, 0, 2],
        f"Q4a-E1 真字节 CRT 0x6f017a50→全零 24B；FUN_6f704970(0x11223344,8,2)→b08={[hex(x) for x in captured.get('rec', [])]}",
    )
    add_line("Q4a BindBlockB08 定谳（可销案）：")
    add_line("  thunk 0x6f017a50（.CRT$XCU@0x6f95082c）= mov ecx,0x6fbedb08; jmp FUN_6f0e44a0（42B，全零 24B/6 dword 构造体）。")
    add_line("  勘误候选：增补五 X／增补六 P④ 将 0x6f0e44a0 误抄为 FUN_6f0c44a0（10B，全镜像零引用）。")
    add_line("  与 DAT_6fb6a4f4 零关联；运行期唯一写者 FUN_6f704970 写 {+0=state,+4=1,+0xc=tex,+0x14=blend}（+8/+0x10 沿用 CRT 0）。")

    # ── Q4b: LayerRingBand / LayerTableLoad ──
    xr_w = Z.xref_index(img, [0x6F72B160, 0x6F73BC40, 0x6F72F180, 0x6F722100, 0x6F7221E0, 0x6F722210])
    check(
        0x6F72EE70 in [Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_w[0x6F72B160]]
        and [Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_w[0x6F73BC40]] == [0x6F72B160]
        and [Z.site_entry(img, img.va2off(s))[0] for s, _ in xr_w[0x6F72F180]] == [0x6F76E960],
        "Q4b-S1 层表装载链闭环：FUN_6f76e960→6f72f180→6f743bf0→6f72ee70→6f72b160→6f73bc40(ctx+0x308)→6f735030(写+0x310)→6f743420",
    )
    cols = [Z.cstr(img, Z.word(img, va), 64) for va in range(0x6FA510D8, 0x6FA5119C, 4)]
    check(
        len(cols) == 49 and cols[0] == "height" and cols[1] == "texFile" and cols[2] == "numTex"
        and cols[5] == "alphaMode" and cols[6] == "lighting" and cols[8] == "cells",
        f"Q4b-S2 CWaterDB 列名表 0x6fa510d8..0x6fa5119c 共 {len(cols)} 列：[0]=height,[1]=texFile,[2]=numTex,[5]=alphaMode,[6]=lighting,[8]=cells",
    )
    check(
        Z.word(img, 0x6F76F148 + 7 * 4) == 0x6F76F0D1 and Z.word(img, 0x6F7140B6) == 0x6F743B20,
        "Q4b-S3 渲染入口：FUN_6f76f060 case 7 → FUN_6f714040 → 延迟回调 0x6f743b20 → FUN_6f737960（非虚分派）",
    )
    # 真字节跑 FUN_6f6c6130 (alphaMode -> blend_mode), FUN_6f743ec0 (tileset -> water 4CC), FUN_6f743420 (WaterLevelInfo 填充)
    m4 = _new_machine(dll_path)
    # (a) FUN_6f6c6130：构造带假 vtable 的 WaterDB，vt+0x18 返当前 alphaMode
    am_box = [0]
    vt_db = m4.alloc(0x40)
    db_obj = m4.alloc(0x20)
    m4.w32(db_obj, vt_db)
    hook_vt18 = 0x6F000010  # 占位改走一个已知小 stub? 不，用堆地址执行不可；用未触函数体当跳板或直接挂已有地址
    # 更干净：直接在 .text 的 0x6f6c613a 处（call [eax+0x18]）设一个无害 dummy target：0x6f0c44a0 并在其上挂钩！
    m4.w32(vt_db + 0x18, 0x6F0C44A0)
    m4.add_func_hook(0x6F0C44A0, lambda mm, sp: (2, am_box[0]))
    bad_am = 0
    am_map = {}
    for am in range(8):
        am_box[0] = am
        got, _ = m4.call(0x6F6C6130, args=(0x4C536861,), ecx=db_obj)
        want = M.ref_water_blend(am)
        am_map[am] = got
        if got != want:
            bad_am += 1
    check(bad_am == 0, f"Q4b-E1 真字节 FUN_6f6c6130 alphaMode 0..7 → blend_mode 对拍：{am_map}（不符={bad_am}）")

    # (b) FUN_6f743ec0：需 Storm#578 (cdecl SStrPrintf(dst, max, "%c%s", ch, suffix))
    def _storm_snprintf(mm, sp):
        dst, mx, fmt_p = mm.r32(sp, 3)
        fmt = _rstr(mm, fmt_p)
        if fmt == "%c%s":
            ch = mm.r32(sp + 12) & 0xFF
            suf = _rstr(mm, mm.r32(sp + 16))
            out = f"{chr(ch)}{suf}".encode("ascii")[:mx - 1] + b"\x00"
        elif fmt == "%s%02d":
            s1 = _rstr(mm, mm.r32(sp + 12))
            num = mm.r32(sp + 16)
            out = f"{s1}{num:02d}".encode("ascii")[:mx - 1] + b"\x00"
        else:
            out = b"\x00"
        mm.mu.mem_write(dst, out)
        return 0, len(out) - 1
    def _storm_strcpy(mm, sp):
        dst, src, mx = mm.r32(sp, 3)
        s = _rstr(mm, src).encode("ascii")[:mx - 1] + b"\x00"
        mm.mu.mem_write(dst, s)
        return 3, len(s) - 1
    m4.import_impls[("Storm.dll", "#578")] = _storm_snprintf
    m4.import_impls[("Storm.dll", "#501")] = _storm_strcpy

    bad_wid = 0
    for tc in ("L", "F", "W"):
        for md_v in (1, 2):
            got, _ = m4.call(0x6F743EC0, ecx=ord(tc), edx=md_v)
            if got != M.ref_water_id(tc, md_v):
                bad_wid += 1
    check(bad_wid == 0, f"Q4b-E2 真字节 FUN_6f743ec0 ('L'/'F'/'W' × mode 1/2) 4CC 生成不符={bad_wid}")

    # (c) FUN_6f743420：对拍 WaterLevelInfo +0x108/+0x10c/+0x110..+0x12c/+0x140/+0x144/+0x154/+0x158
    row_box = [0]
    tex_names = []
    m4.add_func_hook(0x6F727DF0, lambda mm, sp: (0, row_box[0]))
    def _hook_load_tex(mm, sp):
        s = _rstr(mm, mm.mu.reg_read(UC.xr.UC_X86_REG_ECX))
        tex_names.append(s)
        return 2, 0x55000000 + len(tex_names)
    m4.add_func_hook(0x6F6FE6D0, _hook_load_tex)
    bad_pop = 0
    pop_vecs = []
    for (am_mapped, lighting, height_val, cells_val, num_tex) in (
        (2, 1, -0.7 * 128.0, 2, 3),
        (3, 0, -1.0 * 128.0, 4, 2),
    ):
        tex_names.clear()
        wrow = m4.alloc(0x200)
        m4.mu.mem_write(wrow, b"\x00" * 0x200)
        m4.w32(wrow + 0x1C, M.fbits(height_val))
        m4.mu.mem_write(wrow + 0x20, b"ReplaceableTextures\\Water\\W\x00")
        m4.w32(wrow + 0x128, num_tex)
        m4.w32(wrow + 0x12C, M.fbits(20.0))
        m4.w32(wrow + 0x130, 1)
        m4.w32(wrow + 0x134, am_mapped)
        m4.w32(wrow + 0x138, lighting)
        m4.w32(wrow + 0x140, cells_val)
        m4.w32(wrow + 0x144, M.fbits(10.0), M.fbits(20.0), M.fbits(5.0))   # maxX/Y/Z
        m4.w32(wrow + 0x150, M.fbits(-10.0), M.fbits(-20.0), M.fbits(-5.0)) # minX/Y/Z
        m4.w32(wrow + 0x15C, M.fbits(4.0), M.fbits(8.0), M.fbits(2.0))      # rateX/Y/Z
        row_box[0] = wrow
        wli = m4.alloc(0x180)
        m4.mu.mem_write(wli, b"\x00" * 0x180)
        m4.call(0x6F743420, ecx=0x4C536861, edx=wli)
        g_h = m4.r32(wli + 0x108)
        g_cells = m4.r32(wli + 0x10C)
        g_ntex = m4.r32(wli + 0x140)
        g_fmt = m4.r32(wli + 0x154)
        g_st = m4.r32(wli + 0x158)
        g_minx = m4.r32(wli + 0x110)
        want_inv = M.f32(1.0 / M.f32(float(cells_val) * 128.0))
        want_minx = M.fbits(M.f32(M.f32(-10.0) * want_inv))
        if (
            g_h != M.fbits(height_val) or g_cells != cells_val or g_ntex != num_tex
            or g_fmt != am_mapped or g_st != M.ref_water_state(lighting)
            or g_minx != want_minx or len(tex_names) != num_tex
        ):
            bad_pop += 1
        pop_vecs.append(f"  (am={am_mapped},light={lighting},cells={cells_val},nTex={num_tex}) -> +154=0x{g_fmt:x} +158=0x{g_st:x} +108={M.ffrom(g_h):.1f} minX_bits=0x{g_minx:08x} tex={tex_names}")
    check(bad_pop == 0 and _check_zero_page_clean(m4), f"Q4b-E3 真字节 FUN_6f743420 填充 WaterLevelInfo 2 组全符（不符={bad_pop}）")
    add_line("Q4b LayerRingBand / LayerTableLoad 闭合（LayerTableLoad 可销案）：")
    add_line("  装载链：FUN_6f76e960(w3e)→FUN_6f72f180→6f743bf0→6f72ee70→FUN_6f72b160(1)→6f73bc40(ctx+0x308,1)→6f735030(写 ctx+0x310)→6f743420")
    add_line("  ctx+0x964/968/96c：964=波浪总开关(ctor 1/setter 6f722210)；968=悬崖岸波(w3i_flags>>11&1 via 6f722100)；96c=缓坡岸波(w3i_flags>>12&1 via 6f7221e0)")
    add_line("  条目字段来源：+0x154(fmt)=FUN_6f6c6130(Water.slk alphaMode: 0→2,1→3,2→4,3→5,4→1,else→0)；+0x158(state)=(lighting!=0)?8:9；+0x108=height*128")
    for pv in pop_vecs:
        add_line(pv)

    # ── Q5: BLEND_DST[6]=0x2601 / [7]=0x800 表界定谳 ──
    add_line("")
    add_line("=" * 72)
    add_line("五、Q5：BLEND_DST[6]=0x2601／[7]=0x800 表界与索引上限裁定")
    add_line("=" * 72)
    src_disk = tuple(Z.word(img, 0x6FB66C30 + 4 * i) for i in range(6))
    dst_disk = tuple(Z.word(img, 0x6FB66C48 + 4 * i) for i in range(6))
    fog_disk = tuple(Z.word(img, 0x6FB66C60 + 4 * i) for i in range(3))
    aref_disk = tuple(Z.word(img, 0x6FB66618 + 4 * i) for i in range(6))
    after_aref = (Z.word(img, 0x6FB66630), Z.word(img, 0x6FB66634))
    d3d_src = tuple(Z.word(img, 0x6FB66CC8 + 4 * i) for i in range(6))
    d3d_dst = tuple(Z.word(img, 0x6FB66CE0 + 4 * i) for i in range(6))
    refs_fog = [va for sn, va in _scan_imm(0x6FB66C60) if sn == ".text"]
    refs_6630 = [va for sn, va in _scan_imm(0x6FB66630) if sn == ".text"]
    check(
        src_disk == M.BLEND_SRC_6 and dst_disk == M.BLEND_DST_6 and fog_disk == M.FOG_MODE_3
        and refs_fog == [0x6F0EA861, 0x6F0EAC3A],
        f"Q5-S1 BLEND_SRC(6×4B@6fb66c30)+BLEND_DST(6×4B@6fb66c48) 紧邻 FOG_MODE@0x6fb66c60={[hex(x) for x in fog_disk]}（refs={[hex(x) for x in refs_fog]}）",
    )
    check(
        aref_disk == M.ALPHAREF_6 and after_aref == (0x20, 0x0) and refs_6630 == [0x6F0E6FF5, 0x6F0E73F2],
        f"Q5-S2 ALPHAREF@0x6fb66618 同为 6 项；0x6fb66630=0x20 系独立全局色深变量（refs={[hex(x) for x in refs_6630]}）",
    )
    check(
        d3d_src == M.D3D_BLEND_SRC_6 and d3d_dst == M.D3D_BLEND_DST_6,
        "Q5-S3 D3D 对偶表 0x6fb66cc8/ce0 亦各 6 项（mode 0..5），跨后端一致确认表长=6",
    )
    # 真字节跑 FUN_6f0eb230 mode=0..5 验证 glBlendFunc + glAlphaFunc 发射
    m5 = _new_machine(dll_path)
    dev5 = m5.alloc(0xC00)
    m5.mu.mem_write(dev5, b"\x00" * 0xC00)
    m5.w32(dev5 + 0xAC, 0)  # 跳过纹理单元循环，直测混合段
    m5.w32(dev5 + 0x520, 1)
    b_log = []
    m5.import_impls[("OPENGL32.dll", "glEnable")] = lambda mm, sp: (b_log.append(("en", mm.r32(sp))) or (1, 0))
    m5.import_impls[("OPENGL32.dll", "glDisable")] = lambda mm, sp: (b_log.append(("dis", mm.r32(sp))) or (1, 0))
    m5.import_impls[("OPENGL32.dll", "glBlendFunc")] = lambda mm, sp: (b_log.append(("bf", mm.r32(sp), mm.r32(sp + 4))) or (2, 0))
    m5.import_impls[("OPENGL32.dll", "glAlphaFunc")] = lambda mm, sp: (b_log.append(("af", mm.r32(sp), mm.r32(sp + 4))) or (2, 0))
    bad_b = 0
    for mode in range(6):
        b_log.clear()
        m5.w32(dev5 + 0x520, 1)
        m5.w32(dev5 + 0x3A0, mode)
        m5.call(0x6F0EB230, ecx=dev5)
        if mode == 0:
            want = [("dis", 0xBE2), ("dis", 0xBC0)]
        else:
            ref_f = M.fbits(M.f32(M.f32(float(M.ALPHAREF_6[mode])) * M.ffrom(0x3B808081)))
            want = [("en", 0xBE2), ("bf", M.BLEND_SRC_6[mode], M.BLEND_DST_6[mode]), ("en", 0xBC0), ("af", 0x206, ref_f)]
        if b_log != want:
            bad_b += 1
    check(bad_b == 0 and _check_zero_page_clean(m5), f"Q5-E1 真字节 FUN_6f0eb230 mode 0..5 混合+alpha 调用对拍全符（不符={bad_b}）")
    add_line("Q5 裁定：BLEND_SRC／BLEND_DST／ALPHAREF 三表表长均为 6（合法域 mode 0..=5），与 D3D 双表及 Water/LAYS 映射一致。")
    add_line("  0x6fb66c48+24=0x6fb66c60 系相邻 FOG_MODE 表 {GL_LINEAR(0x2601), GL_EXP(0x800), GL_EXP2(0x801)}，")
    add_line("  0x6fb66618+24=0x6fb66630 系独立全局色深变量(0x20)；mode 6/7 属越界读相邻数据，不具备混合语义。")


def verify_cited_pins(img, Z, add_line, check):
    """机械核对增补十一正文引用的其余全部地址钉值（零悬空地址）。"""
    add_line("")
    add_line("=" * 72)
    add_line("六、正文引用全址机械钉核（覆盖 Q1–Q5 全部交叉站／偏移／常量）")
    add_line("=" * 72)

    def _ins(va):
        g = img.decode(va)
        if not g:
            return (None, None, None)
        tgt = img.call_target(g) if g.mnemonic in ("call", "jmp") else None
        return (g.mnemonic, g.op_str, tgt)

    # Q1/Q2 站与边界钉
    b_f370 = Z.body(img, 0x6F71F370)
    check(
        b_f370["end"] == 0x6F71F56A and _ins(0x6F7178B3)[2] == "0x6f71f370"
        and _ins(0x6F7417B3)[2] == "0x6f71f370" and _ins(0x6F71F39A)[2] == "0x6f725030"
        and _ins(0x6F71F447)[2] == "0x6f72e430" and _ins(0x6F721BDF)[2] == "0x6f726430"
        and _ins(0x6F72F1E9)[2] == "0x6f72a230" and _ins(0x6F727A42)[2] == "0x6f726f10"
        and _ins(0x6F729FC0)[0] == "push" and Z.word(img, 0x6FA583C4) == 0
        and Z.word(img, 0x6FA5858C) == 0x40400000,
        "PIN-1 Q1/Q2 站钉：6f71f56a/6f7178b3/6f7417b3/6f725030/6f72e430/6f721b70/6f72f1e0/6f726f10/6f729fc0/6fa583c4/6fa5858c",
    )
    # Q3b 站钉
    check(
        _ins(0x6F6BD435)[0] == "mov" and "[ebx + 0x44]" in _ins(0x6F6BD435)[1]
        and _ins(0x6F7220DD)[0] == "mov" and "[esi + 0x2c]" in _ins(0x6F7220DD)[1]
        and _ins(0x6F7291DC)[0] == "mov" and "[esi + 0x2c]" in _ins(0x6F7291DC)[1]
        and _ins(0x6F722017)[2] == "0x6f70cb70" and _ins(0x6F764ACC)[1] == "ecx, 0x6fbee0fc"
        and _ins(0x6F76DAF6)[2] == "0x6f771060" and _ins(0x6F7369A7)[2] == "0x6f737400"
        and _ins(0x6F7378F5)[2] == "0x6f737400" and _ins(0x6F7378D0)[0] == "push",
        "PIN-2 Q3b 站钉：6f6bd435/6f7220dd/6f7291dc/6f70cb70/6fbee0fc/6f771060/6f7369a7/6f7378d0",
    )
    # Q4a/Q4b 站钉
    check(
        _ins(0x6F6E9510)[0] == "push" and _ins(0x6F6FE9E0)[0] == "cmp"
        and _ins(0x6F704950)[0] == "push" and _ins(0x6F704962)[2] == "0x6f704970"
        and _ins(0x6F72F197)[2] == "0x6f702d60" and _ins(0x6F73BCA0)[2] == "0x6f70e1a0"
        and _ins(0x6F706526)[2] == "0x6f6c0810" and _ins(0x6F727E44)[2] == "0x6f719230"
        and _ins(0x6F76EA43)[0] == "mov" and _ins(0x6F76EA5C)[0] == "mov"
        and _ins(0x6F30D140)[0] == "push" and _ins(0x6F7140BA)[2] == "0x6f1390c0"
        and _ins(0x6F718A70)[0] == "push" and _ins(0x6F71A0F0)[0] == "push"
        and _ins(0x6F737995)[2] == "0x6f72f790" and _ins(0x6F7379A0)[2] == "0x6f72f6e0"
        and _ins(0x6F7379AA)[2] == "0x6f73a830",
        "PIN-3 Q4 站钉：6f6e9510/6f6fe9e0/6f704950/6f702d60/6f70e1a0/6f6c0810/6f719230/6f76ea43/6f76ea5c/6f30d140/6f1390c0/6f718a70/6f71a0f0/6f72f790/6f72f6e0/6f73a830",
    )
    # Q5 站钉
    check(
        _ins(0x6F0EB340)[0] == "push" and "0x6fb66c48" in _ins(0x6F0EB340)[1]
        and _ins(0x6F0EB347)[0] == "push" and "0x6fb66c30" in _ins(0x6F0EB347)[1]
        and _ins(0x6F0E5200)[0] == "push" and _ins(0x6F0E5206)[0] == "mov"
        and "0x6fb66618" in _ins(0x6F0E5206)[1] and Z.word(img, 0x6F0E5209) == 0x6FB66618,
        "PIN-4 Q5 站钉：6f0eb340(6fb66c48)/6f0eb347(6fb66c30)/6f0e5200/6f0e5209(6fb66618)",
    )
