# -*- coding: utf-8 -*-
"""E-0279c 静态钉模块·甲（AUDIO-EV3）：④ FELLBACK 旗与 CSoundManager 提供者回退环／③ 第二 SND 站触发宿主链／
⑥ 声音选项位字 DAT_6fb694a4 的位↔偏好键（相邻面）。零桥 capstone 真字节；每条结论由前面的断言布尔值推出。

各函数签名 (img, check, w) → dict（供主探针写摘要行）。w 只写由断言支持的读数。
"""
import struct

import capstone
import capstone.x86 as X

import e0279c_static_common as S

FELLBACK, CAPS, IDX, CAT = 0x6FBE5944, 0x6FBE5D74, 0x6FB694AC, 0x6FB694A4
TABLE = 0x6FB694B0


def s_flag(img, check, w):
    """④ U-E8-①：DAT_6fbe5944 bit0 置位站全普查。"""
    refs = S.abrefs(img, FELLBACK)
    insns = sorted((r[2], r[3], S.norm(r[4]), r[5]) for r in refs)
    check("f:pattern-occurrences-4", len(refs) == 4 and sorted(r[1] for r in refs) == [0x6F32B12E, 0x6F339511, 0x6F33A01E, 0x6F33D393],
          str(sorted(r[1] for r in refs)))
    check("f:set-station", insns[0][:3] == (0x6F32B12C, "or", "[0x6fbe5944],1"), str(insns[0]))
    check("f:read-station", insns[1][:3] == (0x6F339510, "mov", "eax,[0x6fbe5944]"), str(insns[1]))
    check("f:clear-stations", [i[:3] for i in insns[2:]] == [(0x6F33A01C, "and", "[0x6fbe5944],0xfffffffe"),
                                                     (0x6F33D391, "and", "[0x6fbe5944],0xfffffffe")], str(insns[2:]))
    check("f:no-data-pointer-refs", S.data_dword_refs(img, FELLBACK) == [])
    sec, off, rs, backed = S.section_backing(img, FELLBACK)
    check("f:uninitialized-data", sec == ".data" and not backed and off == 0x8C944 and rs == 0x5F000,
          "%s %x %x %s" % (sec, off, rs, backed))
    # 邻址 ±8：仅 0x6fbe5940（对象指针槽：16 读＋1 写，皆取指针/存指针形）与 0x6fbe5948（压栈实参形）
    near = S.abrefs(img, FELLBACK, span=8)
    n40 = [r for r in near if r[0] == 0x6FBE5940]
    n48 = [r for r in near if r[0] == 0x6FBE5948]
    check("f:neighbor-5940-pointer-global", len(n40) == 16 and len(n48) == 3 and
          all(r[3] == "mov" and "[0x6fbe5940]" in S.norm(r[4]) for r in n40) and all(r[3] == "push" for r in n48),
          "%d %d" % (len(n40), len(n48)))
    # FUN_6f32b0c0 体钉（提供者初始化＋回退环）
    rows = [
        (0x6F32B0C0, "cmp", "[0x6fb694ac],3"), (0x6F32B0C7, "jb", None), (0x6F32B0C9, "xor", "eax,eax"),
        (0x6F32B0CF, "push", "[0x6fb69490]"), (0x6F32B0D5, "xor", "edx,edx"), (0x6F32B0D7, "mov", "ecx,0x6f3394c0"),
        (0x6F32B0DC, "call", "0x6f144840"), (0x6F32B0E1, "call", "0x6f023e00"), (0x6F32B0E6, "mov", "esi,[0x6fb694ac]"),
        (0x6F32B0EE, "inc", "esi"), (0x6F32B0EF, "je", "0x6f32b13a"), (0x6F32B0F4, "mov", "edx,1"),
        (0x6F32B0F9, "lea", "edi,[ecx*4+0x6fb694b8]"), (0x6F32B100, "mov", "ecx,[edi-0x14]"),
        (0x6F32B103, "lea", "edi,[edi-0x14]"), (0x6F32B106, "dec", "esi"), (0x6F32B107, "test", "ecx,ecx"),
        (0x6F32B109, "je", "0x6f32b136"), (0x6F32B10D, "test", "byte[edi+8],2"), (0x6F32B111, "cmovne", "eax,edx"),
        (0x6F32B11C, "mov", "[esp],0x3cd013a9"), (0x6F32B123, "call", "0x6f145610"), (0x6F32B128, "test", "eax,eax"),
        (0x6F32B12A, "jne", "0x6f32b140"), (0x6F32B12C, "or", "[0x6fbe5944],1"), (0x6F32B133, "lea", "edx,[eax+1]"),
        (0x6F32B136, "test", "esi,esi"), (0x6F32B138, "jne", "0x6f32b100"), (0x6F32B13C, "xor", "eax,eax"),
        (0x6F32B140, "push", "esi"), (0x6F32B141, "push", "0x17"), (0x6F32B145, "mov", "[0x6fb694ac],esi"),
        (0x6F32B14B, "call", "0x6f025a70"), (0x6F32B153, "movss", "xmm0,[ecx*4+0x6fb694bc]"),
        (0x6F32B162, "call", "0x6f145160"), (0x6F32B169, "mov", "eax,1"),
    ]
    check("f:6f32b0c0-body", S.pins(img, 0x6F32B0C0, rows, span=0xB6))
    # 枚举回调 FUN_6f3394c0
    rows = [(0x6F3394C3, "mov", "edi,edx"), (0x6F3394C5, "mov", "ebx,ecx"), (0x6F3394C7, "xor", "esi,esi"),
            (0x6F3394D0, "push", "0x7fffffff"), (0x6F3394D5, "push", "[esi+0x6fb694b0]"), (0x6F3394DB, "push", "ebx"),
            (0x6F3394DC, "call", "0x6f120682"), (0x6F3394E1, "test", "eax,eax"), (0x6F3394E3, "jne", "0x6f3394eb"),
            (0x6F3394E5, "mov", "[esi+0x6fb694b8],edi"), (0x6F3394EB, "add", "esi,0x14"), (0x6F3394EE, "cmp", "esi,0x3c"),
            (0x6F3394F1, "jb", "0x6f3394d0"), (0x6F3394F5, "mov", "eax,1"), (0x6F3394FB, "ret", "4")]
    check("f:enum-callback-body", S.pins(img, 0x6F3394C0, rows, span=0x40))
    check("f:enum-callback-installed", img.find_calls(0x6F3394C0) == [] and
          [(a, t) for a, t in img.imm_refs(0x6F3394C0)] == [(0x6F32B0D7, "mov ecx, 0x6f3394c0")])
    names = ["Dolby Surround", "Dolby Surround", "Miles Fast 2D Positional Audio", "Miles Emulated 3D",
             "Creative Labs EAX 2 (tm)", "Creative Labs EAX2 (tm)"]
    got = [img.cstr(img.u32(TABLE + 0x14 * k + 4 * c)) for k in range(3) for c in (0, 1)]
    check("f:provider-table-strings", got == names, str(got))
    check("f:provider-table-fields", [img.u32(TABLE + 0x14 * k + 8) for k in range(3)] == [0, 0, 0] and
          [struct.unpack("<f", img.r(TABLE + 0x14 * k + 0xC, 4))[0] for k in range(3)] == [1.0, 1.0, 1.0] and
          [img.u32(TABLE + 0x14 * k + 0x10) for k in range(3)] == [3, 3, 0] and img.u32(IDX) == 0xFFFFFFFF and
          img.u32(0x6FB66F28) == 0x3F800000)
    # 导入名（Miles）
    from probe_ui_audio_render_tail_static import pe_imports
    imps = pe_imports(img)
    iat = {0x6F94E9D4: "_AIL_enumerate_3D_providers@12", 0x6F94E9D8: "_AIL_open_3D_provider@4",
           0x6F94E9DC: "_AIL_close_3D_provider@4", 0x6F94E9E0: "_AIL_last_error@0",
           0x6F94E9F0: "_AIL_open_3D_listener@4", 0x6F94E9F4: "_AIL_close_3D_listener@4",
           0x6F94E9EC: "_AIL_set_3D_distance_factor@8", 0x6F94E9E4: "_AIL_set_3D_room_type@8"}
    check("f:mss-imports", all(imps.get(k) == ("mss32.dll", v) for k, v in iat.items()),
          str({hex(k): imps.get(k) for k in list(iat)[:2]}))
    check("f:open-provider-body", S.pins(img, 0x6F145610, [
        (0x6F145613, "mov", "eax,[ebp+0xc]"), (0x6F145616, "mov", "[0x6fbda950],eax"), (0x6F145653, "call", "[0x6f94e9d8]"),
        (0x6F145659, "test", "eax,eax"), (0x6F14565B, "je", "0x6f14568d"), (0x6F14568D, "mov", "[0x6fbda508],ebx"),
        (0x6F1456B2, "call", "[0x6f94e9f0]"), (0x6F1456C9, "mov", "[0x6fbda95c],eax"), (0x6F1456CE, "call", "[0x6f94e9ec]"),
        (0x6F145703, "xor", "eax,eax"), (0x6F145705, "cmp", "[0x6fbda95c],eax"), (0x6F14570C, "setne", "al"),
        (0x6F145710, "ret", "8")], span=0x110) and img.cstr(0x6F961FF0) == 'Cannot open primary provider! ("%s")' and
        img.cstr(0x6F962018) == "Successfully set provider" and img.cstr(0x6F962034) == "Failed to open 3d listener!" and
        img.cstr(0x6F962050) == "Successfully opened 3d listener!")
    check("f:clamp-body", S.pins(img, 0x6F145160, [
        (0x6F145163, "movss", "xmm1,[ebp+8]"), (0x6F14516E, "ja", "0x6f14519c"), (0x6F145170, "movss", "xmm0,[0x6f950d8c]"),
        (0x6F14517B, "jbe", "0x6f14518e"), (0x6F145182, "movss", "[0x6fb66f28],xmm1"), (0x6F14518E, "mov", "[0x6fb66f28],0x3f800000"),
        (0x6F14519C, "mov", "[0x6fb66f28],0"), (0x6F1451A7, "ret", "4")], span=0x50) and struct.unpack("<f", img.r(0x6F950D8C, 4))[0] == 1.0)
    check("f:room-type-body", S.pins(img, 0x6F145820, [
        (0x6F145820, "mov", "eax,[0x6fbda508]"), (0x6F145829, "test", "byte[0x6fbda950],1"), (0x6F145834, "call", "[0x6f94e9e4]")], span=0x20))
    # 重建体 FUN_6f339df0 / 拆除体 FUN_6f33d380
    check("f:rebuild-body", S.pins(img, 0x6F339DF0, [
        (0x6F339E65, "mov", "[0x6fb69490],0x6fb69630"),
        (0x6F339E6F, "mov", "[0x6fbe5d74],0"), (0x6F339F5B, "call", "0x6f023e00"), (0x6F339F6B, "call", "0x6f023ed0"),
        (0x6F339F70, "cmp", "[0x6fb694ac],3"), (0x6F339F7A, "sbb", "ecx,ecx"), (0x6F339F7C, "and", "[0x6fb694ac],ecx"),
        (0x6F339F82, "test", "bl,2"), (0x6F339F8A, "cmp", "eax,-1"), (0x6F339F93, "cmp", "eax,3"),
        (0x6F339F9C, "mov", "[0x6fb694ac],eax"), (0x6F339FFE, "call", "0x6f144b50"), (0x6F33A003, "test", "eax,eax"),
        (0x6F33A005, "je", "0x6f33a219"), (0x6F33A00B, "or", "[0x6fbe5d74],1"), (0x6F33A017, "call", "0x6f0e37b0"),
        (0x6F33A01C, "and", "[0x6fbe5944],0xfffffffe"), (0x6F33A023, "call", "0x6f32b0c0"), (0x6F33A02A, "je", "0x6f33a03a"),
        (0x6F33A02E, "call", "0x6f145820"), (0x6F33A033, "or", "[0x6fbe5d74],2"), (0x6F33A03A, "test", "bl,1"),
        (0x6F33A041, "call", "0x6f32fb20"), (0x6F33A216, "ret", "8"), (0x6F33A219, "xor", "eax,eax")], span=0x490) and
        img.cstr(0x6F989C14) == "redist\\miles" and img.cstr(0x6F989A58).endswith("CSoundManager.cpp"))
    cap_refs = S.abrefs(img, CAPS)
    check("f:teardown-head", S.pins(img, 0x6F33D380, [
        (0x6F33D383, "mov", "ebx,ecx"), (0x6F33D38A, "push", "0"), (0x6F33D38C, "call", "0x6f32b410"),
        (0x6F33D391, "and", "[0x6fbe5944],0xfffffffe"), (0x6F33D3AC, "call", "0x6f058050")], span=0x40) and not any(
            r[2] is not None and 0x6F33D380 <= r[2] < 0x6F33D81D for r in cap_refs))
    # 调用站
    check("f:callers", S.e8_sites(img, 0x6F32B0C0) == [0x6F33A023] and S.e9_sites(img, 0x6F32B0C0) == [] and
          S.e8_sites(img, 0x6F339DF0) == [0x6F0282EF, 0x6F2980EA] and S.e9_sites(img, 0x6F339DF0) == [] and
          S.e8_sites(img, 0x6F33D380) == [0x6F2980DB] and S.e9_sites(img, 0x6F33D380) == [0x6F029706] and
          S.e8_sites(img, 0x6F339510) == [0x6F298141] and S.e9_sites(img, 0x6F339510) == [] and
          S.e8_sites(img, 0x6F339CD0) == [0x6F298179])
    check("f:startup-call-args", S.pins(img, 0x6F0282E4, [
        (0x6F0282E4, "push", "-1"), (0x6F0282E6, "push", "0"), (0x6F0282E8, "xor", "edx,edx"), (0x6F0282EA, "mov", "ecx,0x1388"),
        (0x6F0282EF, "call", "0x6f339df0"), (0x6F0282F4, "call", "0x6f339d80")], span=0x20))
    check("f:options-call-args", S.pins(img, 0x6F2980CA, [
        (0x6F2980D0, "mov", "ecx,1"), (0x6F2980DB, "call", "0x6f33d380"), (0x6F2980E0, "push", "esi"), (0x6F2980E1, "push", "3"),
        (0x6F2980E3, "xor", "edx,edx"), (0x6F2980E5, "mov", "ecx,0x1388"), (0x6F2980EA, "call", "0x6f339df0"),
        (0x6F2980EF, "call", "0x6f339d80"), (0x6F2980F4, "test", "al,1"), (0x6F2980FF, "test", "al,2"),
        (0x6F298141, "call", "0x6f339510"), (0x6F298179, "call", "0x6f339cd0")], span=0xC0) and
        img.cstr(0x6F979838) == "SOUND_BASESERVICES_FAILED" and img.cstr(0x6F979854) == "SOUND_3D_PROVIDER_FAILED" and
        img.cstr(0x6F979870) == "SOUND_BASESERVICES_FELLBACK")
    check("f:exit-tailjmp", S.pins(img, 0x6F029704, [(0x6F029704, "xor", "ecx,ecx"), (0x6F029706, "jmp", "0x6f33d380")], span=0x10))
    check("f:getters", S.pins(img, 0x6F339510, [(0x6F339510, "mov", "eax,[0x6fbe5944]"), (0x6F339515, "and", "eax,1"), (0x6F339518, "ret", None)], span=0x10) and
          S.pins(img, 0x6F339CD0, [(0x6F339CD0, "mov", "eax,[0x6fb694ac]"), (0x6F339CD5, "ret", None)], span=0x10) and
          S.pins(img, 0x6F339D80, [(0x6F339D80, "mov", "eax,[0x6fbe5d74]"), (0x6F339D85, "ret", None)], span=0x10) and
          S.pins(img, 0x6F339D00, [(0x6F339D00, "mov", "eax,3"), (0x6F339D05, "ret", None)], span=0x10))
    cap_w = sorted(r[2] for r in cap_refs if r[5] == "W" and r[3] in ("mov", "or"))
    cap_r = sorted((r[2], r[3]) for r in cap_refs if r[5] == "R" and r[3] in ("mov", "test"))
    check("f:capability-word-writers-in-rebuild", cap_w == [0x6F339E6F, 0x6F33A00B, 0x6F33A033], str(cap_w))
    check("f:capability-word-readers", cap_r == [(0x6F324629, "test"), (0x6F326314, "test"), (0x6F339D80, "mov")], str(cap_r))
    d80 = S.e8_sites(img, 0x6F339D80)
    check("f:capability-getter-callers-6", d80 == [0x6F0282F4, 0x6F216098, 0x6F279B54, 0x6F27B3F3, 0x6F2980EF, 0x6F2F15AF], str(d80))
    w("④ U-E8-① FELLBACK 旗 DAT_6fbe5944 bit0（.data 未初始化区→装载清 0）：全 .text dword 模式出现恰 4＝写 3＋读 1")
    w("  置位 0x6f32b12c or [..],1 ∈ FUN_6f32b0c0；清零 0x6f33a01c ∈ 重建体 FUN_6f339df0、0x6f33d391 ∈ 拆除体 FUN_6f33d380（皆 and ..,0xfffffffe）；读 FUN_6f339510（唯一调用站 0x6f298141）")
    w("  非 .text 节零 dword 引用；邻址 0x6fbe5940（对象指针槽 17 站取/存指针形）、0x6fbe5948（压栈实参 3 站）不达 +4")
    w("  FUN_6f32b0c0（唯一调用站 0x6f33a023）＝AIL_enumerate_3D_providers 枚举回调 FUN_6f3394c0 预填表 0x6fb694b0（3×0x14：匹配名/显示名/枚举条目/1.0f/旗）→自偏好索引逐档向下试开")
    w("  FUN_6f145610(AIL_open_3D_provider→AIL_open_3D_listener)：败即 or [旗],1 降一档；成则 [0x6fb694ac]=档、偏好 0x17 回写、FUN_6f145160 钳写距离因子；全败返 0")
    w("  调用形：启动 0x6f0282ef (0x1388,0,(0,-1))；选项槽11 state2 0x6f2980db 拆除(1)→0x6f2980ea 重建 (0x1388,0,(3,选中))→0x6f298141 读旗→SOUND_BASESERVICES_FELLBACK；退场 0x6f029706 尾跳拆除(0)")
    w("  能力位字 DAT_6fbe5d74：写站 3 全在重建体（=0／|=1／|=2），拆除体零写；读站 FUN_6f339d80（6 调用站）＋0x6f324629/0x6f326314")
    return {"cap_refs": len(cap_refs)}


def s_station(img, check, w):
    """③ 第二 SND 站 0x6f76c6f0 触发宿主链。"""
    r2 = S.abrefs(img, 0x6F76C6F0)
    ra = S.abrefs(img, 0x6F76C6D0)
    check("s:cb-addresses-unique-refs", len(r2) == 1 and r2[0][2] == 0x6F76C8FB and r2[0][3] == "mov" and
          len(ra) == 1 and ra[0][2] == 0x6F76C8E0, str([(hex(r[2]), r[3], r[4]) for r in r2 + ra]))
    check("s:station2-body", S.pins(img, 0x6F76C6F0, [
        (0x6F76C6F0, "mov", "eax,[ecx]"), (0x6F76C6F2, "and", "eax,0xffffff"), (0x6F76C6F7, "cmp", "eax,0x444e53"),
        (0x6F76C6FC, "jne", "0x6f76c70a"), (0x6F76C6FE, "push", "0"), (0x6F76C700, "push", "0"), (0x6F76C702, "add", "ecx,4"),
        (0x6F76C705, "call", "0x6f33b210"), (0x6F76C70A, "ret", "4")], span=0x20))
    check("s:cbA-body", S.pins(img, 0x6F76C6D0, [
        (0x6F76C6D0, "push", "ecx"), (0x6F76C6D1, "call", "0x6f76e5c0"), (0x6F76C6D6, "mov", "ecx,eax"),
        (0x6F76C6D8, "call", "0x6f764c00"), (0x6F76C6DD, "mov", "eax,1"), (0x6F76C6E2, "ret", None)], span=0x18))
    check("s:spn-arm-install-sites", S.pins(img, 0x6F76C8C0, [
        (0x6F76C8C4, "call", "0x6f76e5c0"), (0x6F76C8CB, "call", "0x6f7625e0"), (0x6F76C8D3, "call", "0x6f76e5c0"),
        (0x6F76C8DA, "call", "0x6f765260"), (0x6F76C8DF, "push", "esi"), (0x6F76C8E0, "mov", "edx,0x6f76c6d0"),
        (0x6F76C8E7, "call", "0x6f12fa50"), (0x6F76C8EC, "push", "esi"), (0x6F76C8ED, "call", "0x6f76e5c0"),
        (0x6F76C8F4, "call", "0x6f765260"), (0x6F76C8F9, "push", "0"), (0x6F76C8FB, "mov", "edx,0x6f76c6f0"),
        (0x6F76C902, "call", "0x6f12f960")], span=0x50))
    check("s:setter-body", S.pins(img, 0x6F7782C0, [
        (0x6F7782C3, "test", "byte[ecx+0x54],0x80"), (0x6F7782C7, "je", "0x6f7782d8"), (0x6F7782C9, "mov", "eax,[ebp+8]"),
        (0x6F7782CC, "mov", "[ecx+0xcc],edx"), (0x6F7782D2, "mov", "[ecx+0xd0],eax"), (0x6F7782D9, "ret", "4")], span=0x20))
    check("s:setterA-body", S.pins(img, 0x6F778410, [
        (0x6F778413, "mov", "eax,[ebp+8]"), (0x6F778416, "mov", "[ecx+0x3c],edx"), (0x6F778419, "mov", "[ecx+0x40],eax"),
        (0x6F77841D, "ret", "4")], span=0x12))
    check("s:6f12f960-body", S.pins(img, 0x6F12F960, [
        (0x6F12F98D, "mov", "ecx,[esi+0x98]"), (0x6F12F996, "test", "ecx,ecx"), (0x6F12F998, "je", "0x6f12f9a3"),
        (0x6F12F99B, "call", "0x6f7782c0"), (0x6F12F9A3, "test", "byte[esi+0x94],0x10"), (0x6F12F9AA, "je", "0x6f12f9f8"),
        (0x6F12F9AC, "mov", "ebx,[esi+0xc8]"), (0x6F12F9B2, "mov", "esi,[esi+0xc4]"), (0x6F12F9BC, "add", "ebx,8"),
        (0x6F12F9D0, "test", "byte[edi+0xc],1"), (0x6F12F9D6, "mov", "ecx,[edi+8]"), (0x6F12F9DC, "call", "0x6f12f960"),
        (0x6F12F9E1, "mov", "edi,[edi+4]"), (0x6F12F9F1, "add", "ebx,0xc"), (0x6F12FA09, "ret", "4")], span=0xB0))
    check("s:wrap-body", S.pins(img, 0x6F186D30, [
        (0x6F186D30, "mov", "eax,[ecx+0x20]"), (0x6F186D35, "je", "0x6f186d3f"), (0x6F186D37, "push", "ecx"),
        (0x6F186D38, "mov", "ecx,eax"), (0x6F186D3A, "call", "0x6f12f960")], span=0x14))
    check("s:fire-body", S.pins(img, 0x6F77CDD0, [
        (0x6F77CDDF, "mov", "edi,[eax]"), (0x6F77CDE4, "cmp", "[edi+0xcc],0"), (0x6F77CDEB, "je", "0x6f77cf2e"),
        (0x6F77CDF1, "test", "byte[edi+0x54],8"), (0x6F77CDF5, "jne", "0x6f77cf2e"), (0x6F77CDFC, "mov", "ebx,[esi+0xac]"),
        (0x6F77CE02, "shl", "ebx,6"), (0x6F77CE48, "cmp", "[esi+0xd8],-1"), (0x6F77CE5F, "mov", "eax,[eax+0xc]"),
        (0x6F77CE65, "mov", "ecx,[eax+ecx*8+4]"), (0x6F77CE6C, "test", "ecx,ecx"), (0x6F77CE74, "push", "[ebp-8]"),
        (0x6F77CE7A, "call", "0x6f789eb0"), (0x6F77CEBA, "call", "0x6f789c60"), (0x6F77CEC1, "je", "0x6f77cf2d"),
        (0x6F77CEE4, "call", "0x6f1aaaf0"), (0x6F77CEC9, "lea", "edx,[ebp-0x1c]"), (0x6F77CEF6, "mov", "ecx,[ebp-0x10]"),
        (0x6F77CEF9, "add", "ecx,0x58"), (0x6F77CF1F, "push", "[edi+0xd0]"), (0x6F77CF25, "mov", "eax,[edi+0xcc]"),
        (0x6F77CF2B, "call", "eax")], span=0x170))
    c_fire, c_loop, c_entry = S.e8_sites(img, 0x6F77CDD0), S.e8_sites(img, 0x6F77C280), S.e8_sites(img, 0x6F12EC90)
    check("s:fire-call-chain", c_fire == [0x6F77C2B5] and c_loop == [0x6F12ECA9] and
          c_entry == [0x6F12ED95, 0x6F12F81E, 0x6F12F926] and S.e9_sites(img, 0x6F77CDD0) == [] and S.e9_sites(img, 0x6F77C280) == [],
          "%s %s %s" % (c_fire, c_loop, c_entry))
    check("s:setter-callers", S.e8_sites(img, 0x6F7782C0) == [0x6F12F99B] and
          S.e8_sites(img, 0x6F12F960) == [0x6F12F9DC, 0x6F186D3A, 0x6F76C902] and
          S.e8_sites(img, 0x6F186D30) == [0x6F0A3AF3, 0x6F33DF0C, 0x6F33DF5D, 0x6F4D0EBF, 0x6F63CDD1, 0x6F673CA4, 0x6F6A5B3F])
    d1 = S.abrefs(img, 0x6F765130)
    kinds = {}
    for r in d1:
        kinds.setdefault(r[3], []).append(r[2])
    check("s:station1-refs-20", len(d1) == 20 and sorted(kinds) == ["mov", "push"] and
          sorted(kinds["mov"]) == [0x6F33DF56, 0x6F63CDCC, 0x6F673C9F, 0x6F6A5B3A] and len(kinds["push"]) == 16 and
          all("edx,0x6f765130" in S.norm(r[4]) for r in d1 if r[3] == "mov"), str(sorted(kinds.items())))
    # 回调槽 +0xcc：全 .text 读槽后调用站普查＋模型内容体方法带触点
    slot = slot_census(img)
    check("s:slot-cc-read-then-call", sorted(slot["call_sites"]) == [(0x6F77CF25, 0x6F77CF2B), (0x6F816458, 0x6F816468)], str(slot["call_sites"]))
    band = [t for t in slot["touches"] if 0x6F778000 <= t[0] < 0x6F785000]
    check("s:slot-cc-model-band-touches", band == [
        (0x6F7781F2, "movq", "W"), (0x6F7782CC, "mov", "W"), (0x6F77CDE4, "cmp", "W"), (0x6F77CF25, "mov", "R"),
        (0x6F7810FE, "mov", "W"), (0x6F7812B2, "mov", "W"), (0x6F782D4F, "mov", "R"), (0x6F782D68, "mov", "W"),
        (0x6F7845BD, "mov", "R"), (0x6F7845C9, "mov", "W")], str(band))
    other = S.pins(img, 0x6F816458, [(0x6F816458, "mov", "eax,[esi+0xcc]"), (0x6F81645E, "test", "eax,eax"),
                                      (0x6F816462, "push", "[ebp+0xc]"), (0x6F816465, "push", "[ebp+8]"),
                                      (0x6F816468, "call", "eax"), (0x6F81646A, "test", "al,al")], span=0x20)
    check("s:other-read-call-is-other-class", other)
    w("③ 第二 SND 站 0x6f76c6f0（体 10 指令、ret 4）：全 .text 引用恰 1＝0x6f76c8fb mov edx∈SPN 臂 FUN_6f76c710（0x6f76c902 call FUN_6f12f960(模型,回调,0)）")
    w("  安装 FUN_6f12f960：[模型+0x98] 内容体→FUN_6f7782c0 写 [内容体+0xcc]/[+0xd0]（内容体 bit7 门）；[模型+0x94] bit4 队列形递归传 bit0 子模型；薄包装 FUN_6f186d30 以对象为参")
    w("  调用 FUN_6f77cdd0（唯一调用站 0x6f77c2b5∈FUN_6f77c280←0x6f12eca9∈FUN_6f12ec90←3 站）：门=回调非空∧内容体 bit3 清∧目标节点在∧FUN_6f789c60 过；ECX=记录+0x58（内联事件名）、EDX=&位置、压参 [+0xd0]")
    w("  回调槽 [reg+0xcc] 全 .text 读槽后调用站 2（%d 处读槽/%d 条槽指令/%d 次模式出现）；其一 0x6f816458 属他类（双栈参·AL 判）" % (
        slot["reads"], slot["insns"], slot["occ"]))
    w("  第一站 FUN_6f765130 引用 20＝mov edx 4（经 FUN_6f186d30）＋push 16（模型装载 API 实参）；第一站与第二站占同一回调槽、宿主模型不同")
    return {}


def slot_census(img):
    """[reg+0xcc]（基址≠ESP/EBP、无段前缀）槽普查：模式出现数、槽指令、读槽数、读槽后 12 条内 call/jmp 该寄存器的站。"""
    d = img.data
    _, tv, _, tra, trs = img.text
    pat = struct.pack("<I", 0xCC)
    occ = 0
    touches, reads, call_sites = [], 0, []
    i = d.find(pat, tra, tra + trs)
    while i >= 0:
        occ += 1
        site = tv + (i - tra)
        h, ins = S.locate(img, site)
        if ins is not None:
            mems = [op for op in ins.operands if op.type == X.X86_OP_MEM and (op.mem.disp & 0xFFFFFFFF) == 0xCC
                    and op.mem.base not in (X.X86_REG_ESP, X.X86_REG_EBP) and op.mem.segment == 0]
            if mems and ins.size >= 5:
                acc = "W" if (ins.operands and ins.operands[0].type == X.X86_OP_MEM) else "R"
                touches.append((ins.address, ins.mnemonic, acc))
                if ins.mnemonic == "mov" and len(ins.operands) == 2 and ins.operands[0].type == X.X86_OP_REG and \
                        ins.operands[1].type == X.X86_OP_MEM:
                    reads += 1
                    reg = ins.operands[0].reg
                    for k, nx in enumerate(img.md.disasm(img.code(ins.address + ins.size, 12 * 15), ins.address + ins.size)):
                        if k >= 12:
                            break
                        ops = nx.operands
                        if nx.mnemonic in ("call", "jmp") and len(ops) == 1 and ops[0].type == X.X86_OP_REG and ops[0].reg == reg:
                            call_sites.append((ins.address, nx.address))
                            break
                        if ops and ops[0].type == X.X86_OP_REG and ops[0].reg == reg and nx.mnemonic not in ("cmp", "test"):
                            break
        i = d.find(pat, i + 1, tra + trs)
    return {"occ": occ, "insns": len(touches), "reads": reads, "call_sites": sorted(call_sites), "touches": sorted(touches)}


PREF_TABLE = 0x6F950DD0  # CPreferencesWar3 偏好表（E-0009/E-0032：79 项×16B {f0, 默认串, 下一项名串, 节索引})


def _last_ecx_write(img, entry, site):
    """自 entry 线性解码到 site，返回最后一次写 ECX 的 (助记符, 归一操作数)。"""
    last = None
    for ins in img.md.disasm(img.code(entry, site - entry + 1), entry):
        if ins.address >= site:
            break
        ops = ins.operands
        if ops and ops[0].type == X.X86_OP_REG and ops[0].reg == X.X86_REG_ECX:
            last = (ins.mnemonic, S.norm(ins.op_str))
    return last


def s_catbits(img, check, w):
    """⑥（相邻面）DAT_6fb694a4 位↔偏好键：写站全普查＋偏好变更分派体跳表解码。"""
    refs = S.abrefs(img, CAT)
    writers = sorted((r[2], S.norm(r[4])) for r in refs if r[5] == "W" and r[3] == "mov")
    check("c:writers-two-primitives", writers == [(0x6F3399ED, "[0x6fb694a4],eax"), (0x6F339A7E, "[0x6fb694a4],eax")], str(writers))
    sec, off, rs, backed = S.section_backing(img, CAT)
    check("c:file-init-all-on", backed and img.u32(CAT) == 0xFFFFFFFF and off == 0x104A4 and rs == 0x5F000,
          "%s %x %x %x %s" % (sec, off, rs, img.u32(CAT), backed))
    check("c:clear-primitive", S.pins(img, 0x6F3399D0, [
        (0x6F3399D1, "mov", "ebx,[0x6fb694a4]"), (0x6F3399D9, "not", "eax"), (0x6F3399DB, "and", "eax,ebx"),
        (0x6F3399DE, "xor", "ebx,eax"), (0x6F3399E4, "cmovne", "ebx,ecx"), (0x6F3399E7, "test", "ebx,ebx"),
        (0x6F3399E9, "je", "0x6f339a59"), (0x6F3399ED, "mov", "[0x6fb694a4],eax"), (0x6F3399F4, "call", "0x6f329770"),
        (0x6F3399FB, "call", "0x6f3262c0"), (0x6F339A02, "call", "0x6f144700")], span=0x90))
    check("c:set-primitive", S.pins(img, 0x6F339A60, [
        (0x6F339A61, "mov", "ebx,[0x6fb694a4]"), (0x6F339A69, "or", "eax,ecx"), (0x6F339A6C, "xor", "ebx,eax"),
        (0x6F339A72, "cmovne", "ebx,ecx"), (0x6F339A77, "je", "0x6f339aeb"), (0x6F339A79, "mov", "edx,1"),
        (0x6F339A7E, "mov", "[0x6fb694a4],eax"), (0x6F339A85, "call", "0x6f329770")], span=0x50))
    check("c:wrapper", S.pins(img, 0x6F33D2C0, [
        (0x6F33D2C3, "test", "edx,edx"), (0x6F33D2CA, "call", "0x6f339a60"), (0x6F33D2CF, "pop", "ebp"),
        (0x6F33D2D0, "ret", "4"), (0x6F33D2D3, "call", "0x6f3399d0")], span=0x20))
    check("c:bit-index-clear-api", S.pins(img, 0x6F3208A0, [
        (0x6F3208A3, "mov", "ecx,[ebp+8]"), (0x6F3208A6, "mov", "eax,1"), (0x6F3208AB, "shl", "eax,cl"),
        (0x6F3208AD, "xor", "edx,edx"), (0x6F3208B1, "call", "0x6f3399d0"), (0x6F3208B9, "ret", None)], span=0x20) and
        [(r[2], r[3], S.norm(r[4])) for r in S.abrefs(img, 0x6F3208A0)] ==
        [(0x6F33A0F8, "push", "0x6f3208a0"), (0x6F33D3ED, "mov", "ecx,0x6f3208a0")],
        str([(r[2], r[3], r[4]) for r in S.abrefs(img, 0x6F3208A0)]))
    check("c:primitive-callers", S.e8_sites(img, 0x6F3399D0) == [0x6F3208B1, 0x6F33D2D3] and
          S.e8_sites(img, 0x6F339A60) == [0x6F3208D1, 0x6F33D2CA] and
          S.e9_sites(img, 0x6F3399D0) == [] and S.e9_sites(img, 0x6F339A60) == [])
    sites = S.e8_sites(img, 0x6F33D2C0)
    expect_masks = {0x6F02358D: ("mov", "ecx,1"), 0x6F0235A8: ("mov", "ecx,2"), 0x6F0235C3: ("mov", "ecx,0x200"),
                    0x6F023618: ("mov", "ecx,8"), 0x6F02366D: ("mov", "ecx,0x400"), 0x6F023688: ("mov", "ecx,0x10"),
                    0x6F0236A3: ("mov", "ecx,0x20"), 0x6F1BB286: ("lea", "ecx,[edx+8]"), 0x6F1BD9E9: ("mov", "ecx,8"),
                    0x6F2981C8: ("mov", "ecx,0x200"), 0x6F2ED604: ("and", "ecx,0xfffffdf7"), 0x6F332149: ("mov", "ecx,0x200"),
                    0x6F33218F: ("mov", "ecx,8")}
    got = {}
    for s in sites:
        got[s] = _last_ecx_write(img, img.host_entry(s) or s - 24, s)
    check("c:wrapper-callers-13-masks", len(sites) == 13 and got == expect_masks, str(got))
    const_masks = sorted({int(m[1].split(",")[1], 0) for s, m in got.items()
                          if m[0] == "mov" and m[1].startswith("ecx,")})
    # 非常量两站：0x6f1bb286 为 lea ecx,[edx+8] 且其前 xor edx,edx（＝8）；0x6f2ed604 为位字自身 & ~8（不引入新位）
    check("c:no-mask-for-bits-6-7", const_masks == [1, 2, 8, 0x10, 0x20, 0x200, 0x400] and
          S.pins(img, 0x6F1BB27D, [(0x6F1BB27D, "xor", "edx,edx"), (0x6F1BB283, "lea", "ecx,[edx+8]"),
                                   (0x6F1BB286, "call", "0x6f33d2c0")], span=0x14) and
          S.pins(img, 0x6F2ED5EC, [(0x6F2ED5EC, "mov", "ecx,[0x6fb694a4]"), (0x6F2ED5F9, "and", "ecx,0xfffffdf7"),
                                   (0x6F2ED5FF, "mov", "edx,1"), (0x6F2ED604, "call", "0x6f33d2c0")], span=0x20),
          str(const_masks))
    # 偏好变更分派体 FUN_6f023310：键-5 → 字节表 0x6f0238bc → 跳表 0x6f023844；默认臂 0x6f02383a 独立核
    d = S.dis(img, 0x6F023310, 20, 80)
    ddef = S.dis(img, 0x6F02383A, 2, 16)
    check("c:pref-dispatcher-head", S.find(d, 0x6F023316, "cmp", "eax,0x4f") and S.find(d, 0x6F023322, "add", "eax,-5") and
          S.find(d, 0x6F023327, "cmp", "eax,0x3a") and S.find(d, 0x6F023330, "movzx", "eax,[eax+0x6f0238bc]") and
          S.find(d, 0x6F023337, "jmp", "[eax*4+0x6f023844]") and S.find(ddef, 0x6F02383A, "xor", "esi,esi"),
          str([(hex(a), m, o) for a, m, o, _ in d][:3]))
    key_mask = {}
    for k in range(5, 0x3F):
        idx = img.r(0x6F0238BC + (k - 5), 1)[0]
        tgt = img.u32(0x6F023844 + 4 * idx)
        if tgt == 0x6F02383A:
            continue
        # 臂窗＝自目标 14 条指令；首个 FUN_6f33d2c0 调用站为界，取界前最后一次 ECX 写
        ins_list = list(img.md.disasm(img.code(tgt, 0xC0), tgt))[:14]
        boundary = None
        for ins in ins_list:
            if ins.mnemonic == "call" and S.norm(ins.op_str) == "0x6f33d2c0":
                boundary = ins.address
                break
        if boundary is None:
            continue
        last = None
        for ins in ins_list:
            if ins.address >= boundary:
                break
            ops = ins.operands
            if ops and ops[0].type == X.X86_OP_REG and ops[0].reg == X.X86_REG_ECX:
                last = S.norm(ins.op_str)
        key_mask[k] = last or "?"
    parsed = {}
    for k, v in key_mask.items():
        body = v[4:] if isinstance(v, str) and v.startswith("ecx,") else None
        parsed[k] = int(body, 0) if body is not None else v
    check("c:key-to-mask", parsed == {0x18: 1, 0x19: 2, 0x1A: 0x200, 0x1C: 8, 0x1E: 0x400, 0x1F: 0x10, 0x20: 0x20},
          str({hex(k): v for k, v in key_mask.items()}))
    names = {k: img.cstr(img.u32(PREF_TABLE + 16 * (k - 1) + 8)) for k in list(key_mask) + [0x17]}
    check("c:key-names", names == {0x17: "provider", 0x18: "positional", 0x19: "environmental", 0x1A: "music", 0x1C: "sfx",
                                 0x1E: "ambient", 0x1F: "movement", 0x20: "unit"}, str(names))
    # 类别门消费站（首字 F/A/M/K）
    check("c:resolver-gate", S.pins(img, 0x6F33B210, [
        (0x6F33B241, "mov", "cl,byte[esi]"), (0x6F33B243, "mov", "eax,[0x6fb694a4]"), (0x6F33B248, "cmp", "cl,0x46"),
        (0x6F33B24D, "test", "al,0x10"), (0x6F33B24F, "je", "0x6f33b22d"), (0x6F33B251, "cmp", "cl,0x41"),
        (0x6F33B256, "test", "al,al"), (0x6F33B258, "jns", "0x6f33b22d"), (0x6F33B25A, "cmp", "cl,0x4d"),
        (0x6F33B25F, "test", "al,0x40"), (0x6F33B261, "je", "0x6f33b22d"), (0x6F33B263, "cmp", "cl,0x4b"),
        (0x6F33B268, "test", "al,0x40"), (0x6F33B26A, "je", "0x6f33b22d"), (0x6F33B26C, "mov", "ecx,esi"),
        (0x6F33B26E, "call", "0x6f04f160"), (0x6F33B273, "push", "0x6fbe61e0"), (0x6F33B278, "push", "eax"),
        (0x6F33B279, "mov", "ecx,0x6fbe6094"), (0x6F33B27E, "call", "0x6f3329f0"), (0x6F33B287, "je", "0x6f33b22d"),
        (0x6F33B28F, "call", "0x6f13faa0"), (0x6F33B2C0, "mov", "ecx,[esi+0x1c]"), (0x6F33B2C3, "call", "0x6f33b890"),
        (0x6F33B2D7, "ret", "8")], span=0xD0))
    check("c:constructing-gate", S.pins(img, 0x6F33B330, [
        (0x6F33B343, "test", "byte[0x6fb694a4],0x20"), (0x6F33B34D, "je", "0x6f33b3fb"), (0x6F33B356, "call", "0x6f668e40"),
        (0x6F33B373, "call", "0x6f668e40"), (0x6F33B378, "mov", "edx,eax"), (0x6F33B37A, "mov", "ecx,0x6f989d00"),
        (0x6F33B37F, "call", "0x6f3255d0")], span=0x60) and img.cstr(0x6F989D00) == "ConstructingBuilding")
    w("⑥（相邻面）声音选项位字 DAT_6fb694a4（.data 文件镜像初值 0xffffffff＝全类别开）：全 .text 引用 %d 处，写站恰 2＝FUN_6f3399d0（清掩码位）／FUN_6f339a60（置掩码位）" % len(refs))
    w("  二者调用方＝包装 FUN_6f33d2c0(掩码,启用)（13 调用站）＋按位序清位 API FUN_6f3208a0（仅 imm32 回调登记 2 站：0x6f33a0f8 push／0x6f33d3ed mov）；偏好变更分派体 FUN_6f023310 跳表：")
    w("  键 0x18 positional→0x1、0x19 environmental→0x2、0x1a music→0x200、0x1c sfx→0x8、0x1e ambient→0x400、0x1f movement→0x10、0x20 unit→0x20")
    w("  常量掩码集 %s——0x40/0x80 无任何偏好站亦无直接写站＝初态 1 恒保持；消费站＝解析器首字门：F 需 bit4、A 需 bit7 置位、M/K 需 bit6；ConstructingBuilding 包装门 bit5" % (
        [hex(x) for x in const_masks]))
    return {"key_mask": key_mask, "const_masks": const_masks}
