# -*- coding: utf-8 -*-
"""E-0279c 静态钉模块·乙（AUDIO-EV3）：② 分派臂族音频切片／⑤ 警报体 FUN_6f35a010 与 bc20 控件归属／
① AnimLookups 哈希表机制体。零桥 capstone 真字节；语料断言见主探针（s_corpus）。
"""
import struct

import capstone
import capstone.x86 as X

import e0279c_static_common as S

RTTI_NUL = bytes([0])


def _col_name(img, col):
    """x86 RTTI COL（signature 0，5 字段无自指）→ 类型描述符名。"""
    if img.off(col) is None:
        return None
    sig, off, cd, ptd, pcd = struct.unpack("<5I", img.r(col, 20))
    if sig != 0 or img.off(ptd) is None or img.off(pcd) is None or cd != 0 or off > 0x2000:
        return None
    raw = img.r(ptd + 8, 160)
    z = raw.find(RTTI_NUL)
    nm = raw[:z if z >= 0 else 160]
    return nm.decode("ascii", "replace") if nm.startswith(b".?A") else None


def _vt_owner(img, va):
    """非 .text/.reloc 节内 dword==va 的唯一出现 →（表头, 槽, 类名）。表头＝向前吃到首个非代码 dword。"""
    pat = struct.pack("<I", va)
    _, tv, _, tra, trs = img.text
    for name, v, vs, ra, rs in img.secs:
        if name in (".text", ".reloc"):
            continue
        seg = img.data[ra:ra + rs]
        i = seg.find(pat)
        while i >= 0:
            at = v + i
            start = at
            while img.off(start - 4) is not None and img.text[1] <= img.u32(start - 4) < img.text[1] + img.text[4]:
                start -= 4
            col = img.u32(start - 4)
            nm = _col_name(img, col)
            if nm:
                return start, (at - start) // 4, nm
            i = seg.find(pat, i + 1)
    return None, None, None


def s_arms(img, check, w):
    """② 分派臂族音频切片。"""
    tab = [(0x6F76513A, 0x4C5053), (0x6F765152, 0x545046), (0x6F76516A, 0x444E53), (0x6F765181, 0x4E5053),
           (0x6F765191, 0x524255), (0x6F7651B7, 0x46524D), (0x6F7651C7, 0x44524D)]
    ok = all(S.find(S.dis(img, va, 1, 8), va, "cmp", "%x" % imm) and img.cstr(va + 1, 4)[:3] == tag
             for (va, imm), tag in zip(tab, ("SPL", "FPT", "SND", "SPN", "UBR", "MRF", "MRD")))
    check("a:magic-table-7", ok)
    check("a:spn-jmp-tail", S.pins(img, 0x6F765181, [
        (0x6F765186, "jne", "0x6f765191"), (0x6F765188, "add", "ecx,4"), (0x6F76518C, "jmp", "0x6f76c710"),
        (0x6F765191, "cmp", "eax,0x524255"), (0x6F7651BE, "add", "ecx,4"), (0x6F7651C2, "jmp", "0x6f769380"),
        (0x6F7651C7, "cmp", "eax,0x44524d"), (0x6F7651CE, "add", "ecx,4"), (0x6F7651D2, "jmp", "0x6f7693c0")], span=0xB0))
    check("a:resolver-e8-sites-3", S.e8_sites(img, 0x6F33B210) == [0x6F764AA4, 0x6F765178, 0x6F76C705] and
          S.e9_sites(img, 0x6F33B210) == [], str(S.e8_sites(img, 0x6F33B210)))
    check("a:spl-arm-sound-gate", S.pins(img, 0x6F764A8D, [
        (0x6F764A8D, "call", "0x6f87c410"), (0x6F764A92, "cmp", "[esi+0x35],0x4c4c554e"), (0x6F764A99, "lea", "ecx,[esi+0x35]"),
        (0x6F764A9C, "je", "0x6f764aa9"), (0x6F764A9E, "push", "0"), (0x6F764AA0, "push", "0"), (0x6F764AA2, "mov", "edx,edi"),
        (0x6F764AA4, "call", "0x6f33b210"), (0x6F764ABD, "ret", "8")], span=0x40))
    check("a:spl-arm-head", S.pins(img, 0x6F7646D0, [
        (0x6F7646D3, "sub", "esp,0x9c"), (0x6F7646E3, "movaps", "[0x6f95ac20]"), (0x6F7646EA, "mov", "eax,[ebp+8]"),
        (0x6F7646EF, "mov", "edi,edx"), (0x6F7646F1, "mov", "[ebp-0x4c],eax"), (0x6F7646FB, "mov", "esi,ecx"),
        (0x6F76472E, "call", "0x6f76e630"), (0x6F76475C, "cmp", "[ebp+0xc],0"), (0x6F76476B, "call", "0x6f76e7d0"),
        (0x6F76477E, "call", "0x6f1859d0"), (0x6F764783, "push", "esi"), (0x6F764784, "mov", "ecx,0x6fbee0d4"),
        (0x6F764789, "call", "0x6f76a410"), (0x6F76479D, "call", "0x6f762ef0"), (0x6F7647A5, "cmp", "[esi+0x3c],0"),
        (0x6F7647C9, "call", "0x6f1206e2"), (0x6F7647D9, "call", "0x6f120634"), (0x6F7647E7, "call", "0x6f76a410"),
        (0x6F76480C, "call", "0x6f76e5d0"), (0x6F764809, "mov", "ecx,[esi+0x28]"),
        (0x6F764A70, "mov", "eax,[esi+0x20]"), (0x6F764A79, "mov", "eax,[esi+0x24]"),
        (0x6F764A82, "lea", "eax,[ebp-0x90]"), (0x6F764A89, "lea", "eax,[ebp-0x3c]")], span=0x410))
    check("a:splat-node-tail", S.pins(img, 0x6F76326E, [
        (0x6F76326E, "call", "0x6f769790"), (0x6F763280, "mov", "[eax],esi"), (0x6F763282, "mov", "[esi+0x20],ecx"), (0x6F763288, "mov", "[esi+0x24],ecx"),
        (0x6F76328E, "mov", "[esi+0x28],ecx"), (0x6F763291, "movss", "xmm0,[ebp-0x64]"), (0x6F763296, "movss", "[esi+0x2c],xmm0"),
        (0x6F76329E, "mov", "[esi+0x3c],eax"), (0x6F7632A5, "lea", "eax,[esi+0x30]"), (0x6F7632A9, "call", "0x6f120634"),
        (0x6F7632B4, "lea", "eax,[esi+0x35]"), (0x6F7632B8, "call", "0x6f120634")], span=0x60) and
        S.find(S.dis(img, 0x6F76327E, 1, 8), 0x6F76327E, "push", "5") and
        S.find(S.dis(img, 0x6F7632AE, 1, 8), 0x6F7632AE, "push", "5"))
    check("a:miss-default-node", S.pins(img, 0x6F7632E7, [
        (0x6F7632E7, "xorps", "xmm0,xmm0"), (0x6F763306, "push", "0x6fa5a900"), (0x6F763313, "mov", "[ebp-0x50],0x6fa5a8d0")], span=0x60) and
        img.cstr(0x6FA5A900) == "SUCK" and img.cstr(0x6FA5A8F8) == "NULL")
    # 列解析器 FUN_766dc0：三表列名→槽
    cols = {}
    cur = None
    for ins in img.md.disasm(img.code(0x6F766DC0, 0x420), 0x6F766DC0):
        if ins.mnemonic == "int3":
            break
        if ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x"):
            v = int(ins.op_str.split(", ")[1], 16)
            s = img.cstr(v, 40)
            if s and 2 <= len(s) <= 20:
                cur = s
        if ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr [esi") and ", eax" in ins.op_str:
            import re as _re
            m2 = _re.search(r"esi \+ (0x[0-9a-f]+)\]", ins.op_str)
            off = int(m2.group(1), 16) if m2 else 0
            cols.setdefault(cur, []).append(off)
    check("a:column-sound-offsets",
          sorted(cols.get("Sound") or []) == [0x54, 0x58, 0x74, 0x78] and cols.get("Water") == [0x70] and
          sorted(cols.get("Scale") or []) == [0x10, 0x1C] and cols.get("BirthTime") == [0x14] and
          cols.get("Name") is None, str({k: v for k, v in sorted(cols.items()) if k in ("Sound", "Water", "Scale", "BirthTime", "Name")}))
    check("a:splats-dbs", img.cstr(0x6FA5A8B8) == "Splats\\SplatData" and img.cstr(0x6FA52E30) == "Splats\\SpawnData" and
          img.cstr(0x6FA52EAC) == "Splats\\UberSplatData" and img.cstr(0x6FA5A6D0) == "Splats\\LightningData" and
          S.e8_sites(img, 0x6F17C020)[-4:] == [0x6F765402, 0x6F7655D3, 0x6F765642, 0x6F7656F2],
          str(len(S.e8_sites(img, 0x6F17C020))))
    check("a:open-caller-ecx", [(r[2], r[3], S.norm(r[4])) for r in S.abrefs(img, 0x6FA5A8B8)] ==
          [(0x6F76563D, "mov", "ecx,0x6fa5a8b8")] and
          [(r[2], r[3], S.norm(r[4])) for r in S.abrefs(img, 0x6FA52E30)] ==
          [(0x6F6BFF4F, "push", "0x6fa52e30"), (0x6F7655CE, "mov", "ecx,0x6fa52e30")])
    w("② 音频切片：解析器 FUN_6f33b210 全 .text E8 调用站恰 3（0x6f764aa4 SPL/FPT 臂／0x6f765178 第一站／0x6f76c705 第二站）")
    w("  SPL/FPT 臂音频门＝贴花节点 +0x35（5 字符）≠\"NULL\" 才送解析器（实参 (0,0)、EDX=装载记录）；节点由 FUN_6f762ef0 解析 Splats 数据库建：四 dword(+0x20..+0x2c)+1.0f 级(+0x2c)+就绪门(+0x3c)+ext1(+0x30)/ext2(+0x35) 双 5 字符拷贝；miss 缺省节点 ext2=\"NULL\"（0x6fa5a8f8）/ext1=\"SUCK\"")
    w("  列解析器 FUN_6f766dc0：Sound 列→槽 0x74/0x78（SplatData/SpawnData 两种列族）与 0x54/0x58（UberSplatData 列族）；数据库三件 Splats\\{SplatData,SpawnData,UberSplatData}（0x6f7654c0/0x6f765660）＋LightningData")
    return {}


def s_alert(img, check, w):
    """⑤ 警报体 FUN_6f35a010 与 bc20 控件归属。"""
    check("v:body-pins", S.pins(img, 0x6F35A010, [
        (0x6F35A019, "mov", "ebx,edx"), (0x6F35A01B, "mov", "edi,ecx"), (0x6F35A021, "call", "0x6f34f3a0"),
        (0x6F35A028, "test", "edi,edi"), (0x6F35A038, "cmp", "[ebp+0xc],0"), (0x6F35A03C, "mov", "eax,[0x6fbe4238]"),
        (0x6F35A04F, "call", "[eax+0x64]"), (0x6F35A056, "call", "0x6f1cce70"), (0x6F35A06B, "call", "0x6f666d50"),
        (0x6F35A072, "call", "0x6f34da20"), (0x6F35A07F, "call", "0x6f037810"), (0x6F35A0A2, "call", "0x6f346210"),
        (0x6F35A0C8, "mov", "ecx,[esi+0x3c0]"), (0x6F35A0CE, "call", "0x6f393280"), (0x6F35A0D3, "test", "ebx,ebx"),
        (0x6F35A0D7, "mov", "ecx,ebx"), (0x6F35A0D9, "call", "0x6f33bc20"), (0x6F35A0DE, "mov", "ecx,[ebp+0x10]"),
        (0x6F35A0E9, "mov", "[esp],0x41200000")], span=0x120))
    sites = S.e8_sites(img, 0x6F35A010)
    check("v:callers-17", len(sites) == 17, str([hex(x) for x in sites]))
    # 标签实参三源分类：站前最近的 EDX 定义
    zero, build, virt = [], [], []
    for st in sites:
        h = img.host_entry(st)
        ins = list(img.md.disasm(img.code(h, st - h + 1), h)) if h else list(img.md.disasm(img.code(st - 32, 32), st - 32))
        edx_def = None
        for i in ins:
            if i.address >= st:
                break
            ops = i.operands
            if i.mnemonic == "xor" and len(ops) == 2 and ops[0].reg == X.X86_REG_EDX and ops[1].reg == X.X86_REG_EDX:
                edx_def = ("zero", i.address)
            elif i.mnemonic == "mov" and len(ops) == 2 and ops[0].reg == X.X86_REG_EDX:
                if ops[1].type == X.X86_OP_IMM:
                    edx_def = ("imm", i.address)
                elif ops[1].type == X.X86_OP_REG:
                    edx_def = ("reg", i.address)
        if edx_def and edx_def[0] == "zero":
            zero.append(st)
        else:
            prev = [i for i in ins if i.address < st and i.mnemonic == "call" and i.op_str == "0x6f3255d0"]
            (build if prev else virt).append(st)
    check("v:label-sources", len(zero) == 12 and len(build) == 4 and len(virt) == 1,
          "zero=%d build=%s virt=%s" % (len(zero), [hex(x) for x in build], [hex(x) for x in virt]))
    check("v:builder-sites-4", [hex(x) for x in build] == ["0x6f3e4d47", "0x6f3f0557", "0x6f408d1a", "0x6f408e77"], str([hex(x) for x in build]))
    check("v:virt-site-1", virt == [0x6F40A874] and S.pins(img, 0x6F40A864, [
        (0x6F40A864, "mov", "eax,[ebx]"), (0x6F40A86A, "call", "[eax+0x34c]"), (0x6F40A870, "mov", "edx,eax"),
        (0x6F40A872, "mov", "ecx,edi"), (0x6F40A874, "call", "0x6f35a010")], span=0x20))
    def seq_before(site, pats, span=0x30):
        h = img.host_entry(site)
        ins = list(img.md.disasm(img.code(h, site - h + 1), h)) if h else []
        ctx = [(i.address, i.mnemonic, S.norm(i.op_str)) for i in ins if site - span <= i.address < site]
        k = 0
        for a2, m2, o2 in ctx:
            if k < len(pats) and m2 == pats[k][0] and o2 == S.norm(pats[k][1]):
                k += 1
        return k == len(pats)

    check("v:builder-args", img.cstr(0x6F9A9CE8) == "ResearchComplete" and all(
        seq_before(st, [("mov", "ecx,0x6f9a9ce8"), ("call", "0x6f3255d0"), ("mov", "edx,eax")]) for st in build))
    check("v:builder-body", S.pins(img, 0x6F3255D0, [
        (0x6F3255D0, "dec", "edx"), (0x6F3255D4, "cmp", "edx,4"), (0x6F3255D7, "ja", "0x6f325617"),
        (0x6F3255D9, "jmp", "[edx*4+0x6f32563c]"), (0x6F3255E0, "mov", "edx,0x6f965e98"), (0x6F3255EB, "mov", "edx,0x6f965ea0"),
        (0x6F3255F6, "mov", "edx,0x6f965eb0"), (0x6F325601, "mov", "edx,0x6f965ea4"), (0x6F32560C, "mov", "edx,0x6f965eb8"),
        (0x6F325617, "mov", "ecx,0x6f951c84"), (0x6F32561C, "call", "0x6f326230"), (0x6F325629, "call", "0x6f332a80")], span=0x70) and
        img.cstr(0x6F965E98) == "Human" and img.cstr(0x6F965EA0) == "Orc" and img.cstr(0x6F965EB0) == "Undead" and
        img.cstr(0x6F965EA4) == "NightElf" and img.cstr(0x6F965EB8) == "Demon")
    jt = [img.u32(0x6F32563C + 4 * i) for i in range(5)]
    check("v:builder-jump-table", jt == [0x6F3255E0, 0x6F3255EB, 0x6F3255F6, 0x6F325601, 0x6F32560C], str([hex(x) for x in jt]))
    check("v:skin-chain", S.pins(img, 0x6F324AD0, [
        (0x6F324AD7, "mov", "ecx,[0x6fbe5c6c]"), (0x6F324AE1, "je", "0x6f324b08"), (0x6F324AE4, "push", "0x6f989708"),
        (0x6F324AE9, "call", "0x6f022250"), (0x6F324AF0, "je", "0x6f324b08"), (0x6F324AFA, "push", "0x6f989708"), (0x6F324AFF, "call", "0x6f022160"),
        (0x6F324B08, "test", "ebx,ebx"), (0x6F324B0C, "mov", "ecx,ebx"), (0x6F324B0E, "call", "0x6f326230"), (0x6F324B1E, "push", "edi"),
        (0x6F324B22, "call", "0x6f332a80")], span=0x100) and img.cstr(0x6F989708) == "CustomSkin")
    # bc20 30 站控件归属：RTTI 虚表 7 宿主＋bnet case 臂 4＋其余零 .rdata 引用
    hosts12 = [0x6F296010, 0x6F2964A0, 0x6F2967C0, 0x6F2D2950, 0x6F38BA80, 0x6F38BBF0, 0x6F38BD50]
    owners = {h: _vt_owner(img, h) for h in hosts12}
    check("v:rtti-owners", owners[0x6F296010][1:] == (59, ".?AVCGlueCheckBoxWar3@@") and
          owners[0x6F2964A0][1:] == (3, ".?AVCCheckListBoxItem@@") and
          owners[0x6F2967C0][1:] == (3, ".?AVCMapPreferenceBoxItem@@") and
          owners[0x6F2D2950][1:] == (3, ".?AVCScoreScreen@@") and
          owners[0x6F38BA80][1:] == (9, ".?AVCChatMode@@") and
          owners[0x6F38BBF0][1:] == (9, ".?AVCEscMenu@@") and
          owners[0x6F38BD50][1:] == (9, ".?AVCQuestMode@@"),
          str({hex(k): (v[1], v[2]) for k, v in owners.items()}))
    no_vt = [0x6F2C77B0, 0x6F2C79D0, 0x6F2C9F20, 0x6F2CAA60, 0x6F2DCE30, 0x6F2DD3D0, 0x6F2EC950, 0x6F34E2C0,
             0x6F34F230, 0x6F3515C0, 0x6F357D90, 0x6F358120, 0x6F36DA30, 0x6F36E010, 0x6F36E480, 0x6F375CA0,
             0x6F393280, 0x6F409AA0, 0x6F524870, 0x6F54E550, 0x6F6735C0]
    check("v:non-vtable-hosts-no-rdata", all(_vt_owner(img, h)[0] is None for h in no_vt))
    bnet = [0x6F2C77B0, 0x6F2C9F20, 0x6F2CAA60, 0x6F2DCE30]
    check("v:bnet-cases-zero-vt", all(_vt_owner(img, h)[0] is None for h in bnet))
    w("⑤ 警报体 FUN_6f35a010（ecx=单位，edx=标签，栈参 (ping 色, 文字旗, 文本指针)）：可见性门→位置→ping 写入 FUN_6f393280→标签非空即 FUN_6f33bc20（0x6f35a0d9）→文字警报")
    w("  E8 调用站 17，标签三源：xor edx,edx（仅 ping，12 站）；FUN_6f3255d0('ResearchComplete', 种族 0..4) 4 站（0x6f3e4d47/0x6f3f0557/0x6f408d1a/0x6f408e77）；单位能力虚槽 vt+0x34c 返回值 1 站（0x6f40a874）")
    w("  标签构建 FUN_6f3255d0：种族跳表 {Human,Orc,Undead,NightElf,Demon}→FUN_6f324ad0 版本化名解析（CustomSkin 域对象 0x6fbe5c6c→FUN_6f022250/0x6f022160；miss→FUN_6f326230+FUN_6f332a80）；越界档走全档域")
    w("  bc20 控件归属：30 静态站宿主 7 个为帧类虚表项（RTTI：CGlueCheckBoxWar3 槽59、CCheckListBoxItem/CMapPreferenceBoxItem/CScoreScreen 槽3、CChatMode/CEscMenu/CQuestMode 槽9）")
    w("  其余宿主零 .rdata 虚表引用——0x6f2c77b0/9f20/aa60/dce30 为 bnet ChatPanel 事件 case 臂（E-0118 case 0x35/31/30/2d 弹窗族），非控件；12-03『控件类归属需 FDF 对合』前提改述：部分宿主＝业务体/事件臂，非同类对象")
    return {}


def s_table(img, check, w):
    """① AnimLookups 哈希表机制体。"""
    check("t:ctor", S.pins(img, 0x6F316D20, [
        (0x6F316D27, "mov", "[esi],0x6f9898ec"), (0x6F316D3E, "mov", "[esi+4],0xdddddddd"), (0x6F316D8D, "mov", "[esi+0x24],0xffffffff"),
        (0x6F316D95, "ret", None)], span=0x80) and
        S.pins(img, 0x6F008D30, [
            (0x6F008D30, "mov", "ecx,0x6fbe6094"), (0x6F008D35, "call", "0x6f316d20"), (0x6F008D3F, "mov", "[0x6fbe6094],0x6f989900")], span=0x30))
    vt = [img.u32(0x6F989900 + 4 * i) for i in range(10)]
    check("t:vtable", vt == [0x6F32BAD0, 0x6F32C230, 0x6F31D720, 0x6F321C10, 0x6FA85A1C,
                             0x6F32BCD0, 0x6F32CBB0, 0x6F31E440, 0x6F321E10, 0x6FA86028], str([hex(x) for x in vt]))
    check("t:getoradd", S.pins(img, 0x6F32D290, [
        (0x6F32D298, "cmp", "[esi+0x24],-1"), (0x6F32D29E, "call", "0x6f329cb0"), (0x6F32D2AA, "and", "edi,[esi+0x24]"),
        (0x6F32D2AE, "call", "0x6f32ffe0"), (0x6F32D2BC, "mov", "eax,[esi+0x1c]"), (0x6F32D2BF, "lea", "ecx,[edi+edi*2]"),
        (0x6F32D2C5, "mov", "edx,[esi]"), (0x6F32D2CA, "lea", "eax,[eax+ecx*4]"), (0x6F32D2D0, "call", "[edx+4]"),
        (0x6F32D312, "mov", "ecx,[esi+8]"), (0x6F32D315, "mov", "[edx],ecx"), (0x6F32D320, "mov", "[ecx+4],ebx"),
        (0x6F32D323, "mov", "[esi+8],edx"), (0x6F32D329, "ret", "0xc")], span=0xA0))
    check("t:ensure-bucket", S.pins(img, 0x6F32FFE0, [
        (0x6F32FFE6, "mov", "edi,[edx+0x24]"), (0x6F32FFE9, "cmp", "edi,0x1fff"), (0x6F32FFEF, "jb", "0x6f32fff8"),
        (0x6F32FFF8, "mov", "eax,[edx+0x10]"), (0x6F32FFFB, "cmp", "eax,3"), (0x6F33000F, "mov", "eax,[ebp+8]"),
        (0x6F330013, "lea", "ecx,[eax+eax*2]"), (0x6F330016, "mov", "eax,[edx+0x1c]"), (0x6F330019, "lea", "esi,[eax+ecx*4]"),
        (0x6F33001C, "mov", "ecx,[esi+8]"), (0x6F330021, "jle", "0x6f330040"), (0x6F330023, "inc", "[edx+0x10]"),
        (0x6F330026, "cmp", "[edx+0x10],0xd"), (0x6F33002A, "ja", "0x6f330048"), (0x6F330048, "lea", "eax,[edi*2+2]"),
        (0x6F330059, "call", "0x6f327470"), (0x6F33005F, "mov", "eax,1"), (0x6F330066, "ret", "4")], span=0x90))
    check("t:lazy-build", S.pins(img, 0x6F329CB0, [
        (0x6F329CB9, "push", "4"), (0x6F329CBE, "lea", "ecx,[esi+0x14]"), (0x6F329CC1, "mov", "[esi+0x24],3"),
        (0x6F329CC8, "call", "0x6f337300"), (0x6F329CD1, "mov", "esi,[esi+0x1c]"), (0x6F329CD6, "cmp", "[esi],8"),
        (0x6F329CE5, "mov", "[esi],8"), (0x6F329CEF, "mov", "[esi+8],eax"), (0x6F329CF9, "cmp", "edi,[esi+0x24]")], span=0x60))
    check("t:find-body", S.pins(img, 0x6F3329F0, [
        (0x6F3329F6, "mov", "eax,[esi+0x24]"), (0x6F3329F9, "cmp", "eax,-1"), (0x6F3329FE, "mov", "edx,[ebp+8]"),
        (0x6F332A01, "and", "eax,edx"), (0x6F332A06, "mov", "eax,[esi+0x1c]"), (0x6F332A0C, "mov", "eax,[esi+8]"),
        (0x6F332A13, "cmp", "[eax+4],edx"), (0x6F332A18, "mov", "ecx,[esi]"), (0x6F332A1A, "mov", "eax,[ecx+eax+4]"),
        (0x6F332A26, "ret", "8")], span=0x50))
    check("t:node-factory", S.pins(img, 0x6F32C230, [
        (0x6F32C23F, "mov", "ecx,0x6fbe6314"), (0x6F32C244, "call", "0x6f04d150"), (0x6F32C26E, "mov", "[esi],0x6f989718"),
        (0x6F32C27B, "mov", "edx,[ebx]"), (0x6F32C27D, "add", "edx,esi"), (0x6F32C2B3, "lea", "edi,[ebx+4]"),
        (0x6F32C2B6, "mov", "[edx],edi"), (0x6F32C2D4, "ret", "0xc")], span=0xD0) and
        S.pins(img, 0x6F04F160, [
            (0x6F04F170, "mov", "cl,[edx+esi]"), (0x6F04F175, "je", "0x6f04f18b"), (0x6F04F181, "shl", "eax,8"),
            (0x6F04F186, "cmp", "edx,4")], span=0x40))
    check("t:loader", S.pins(img, 0x6F32F2C0, [
        (0x6F32F2C9, "mov", "ecx,0x6f98915c"), (0x6F32F2CE, "call", "0x6f17c020"), (0x6F32F2E4, "call", "0x6f17bfa0"),
        (0x6F32F2FC, "call", "0x6f323ba0"), (0x6F32F307, "cmp", "byte[edi],0"), (0x6F32F312, "call", "0x6f323ba0"),
        (0x6F32F325, "call", "0x6f04f160"), (0x6F32F32E, "mov", "ecx,0x6fbe6094"), (0x6F32F336, "call", "0x6f32d290"),
        (0x6F32F33B, "push", "0x616"), (0x6F32F342, "push", "0x6f989fb8"), (0x6F32F34A, "mov", "[edi+4],ebx"),
        (0x6F32F34D, "call", "0x6f120688"), (0x6F32F355, "mov", "[edi+0x1c],eax"), (0x6F32F361, "call", "0x6f17bc30"),
        (0x6F32F370, "ret", None)], span=0xB8) and img.cstr(0x6F98915C) == "UI\\SoundInfo\\AnimLookups" and
        img.cstr(0x6F989FB8).endswith("CSoundManagerI.cpp"))
    w("① AnimLookups 哈希表机制（真体字节钉）：宿主 0x6fbe6094＝{+0 虚表 0x6f989900, +4 键偏移 0x10, +8 MRU 链头, +0x1c 桶基, +0x24 掩码}；ctor FUN_6f316d20 置掩码 -1 惰建")
    w("  GetOrAdd FUN_6f32d290：惰建（4 桶、桶头=8、自指哨兵）→保桶 FUN_6f32ffe0（同桶链深 >13 或桶数 ≤0x1fff 时扩容 FUN_6f327470 新桶数=2×(n+1)，上限 0x2000 桶）→vt[1]=FUN_6f32c230 自 ANIMSOUND 池 0x6fbe6314 取/建节点（头插进桶与 MRU 链）——装载器逐行无条件插入、不查重")
    w("  查询 FUN_6f3329f0(this=宿主, 第一栈参=哈希, 第二栈参=0x6fbe61e0)：哈希&掩码→桶→自首柄沿 +0xc 链找 +4==哈希；miss 返 0 ⇒ 同桶异哈希靠完整 32 位哈希区分、重复码解析为链头＝末行")
    w("  键＝FUN_6f04f160 前 ≤4 字节大端打包（NUL 即止）；装载 FUN_6f32f2c0：路径 UI\\SoundInfo\\AnimLookups（FUN_6f17c020 拼 .slk/.db）逐行 X1=码→键、X2=标签→Storm!#507 intern→节点+0x1c（0x616 行号告警）")
    return {}
