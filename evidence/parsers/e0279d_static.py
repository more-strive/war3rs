# -*- coding: utf-8 -*-
"""E-0279d 静态钉模块（AUDIO-EV4 纯取证窗 2026-12-09）：增补沿留可静态四项清账——
  S1 ②FUN_6f33d2c0 两寄存器掩码站宿主语义（世界启动编排静音带＝勘正）＋FUN_6f3208a0 两登记站回调宿主
     （控制台命令族 SM*＝勘正）＋三站宿主语义；
  S2 ①FUN_6f76a410 宿主 0x6fbee0d4（TSHashTable<CSplatKeys,HASHKEY_STRI>）构造/懒建/装载/写方全链；
  S3 ③位字消费站全表（22 引用逐站语义）＋偏好键对位收口（执行台在 e0279d_bench）；
  S4 ④回调 A 0x6f76c6d0 触发语义（FUN_6f77ba30 绘制期推进体＋移除旗链）＋0x6f816458 宿主域（MDX '@@@@' 终校验）。
全部零桥 capstone 真字节（Game.dll e04d1716…，哈希门在主探针）；每条结论由前面的断言布尔值推出。
"""
import struct

import capstone.x86 as X

import e0279c_static_common as S

CAT = 0x6FB694A4
REG = 0x6FBEE0D4          # TSHashTable<CSplatKeys> 宿主
NODE_VT = 0x6FA5A8D0      # CSplatKeys 节点虚表
REG_VT = 0x6FA5A8E0       # 宿主虚表
CMDTAB = 0x6FBE3C8C       # 控制台命令表宿主
WORLD_START = 0x6F1C7FE0  # 世界启动编排本体（E-0211 J3 正名）


def s1_silence_band(img, check, w):
    """②甲：FUN_6f33d2c0 两寄存器掩码站宿主＝世界启动编排静音带（勘正「存档带/回放带域」）。"""
    # 保存体 FUN_6f1bb270：位字 bit3 → 局部、再关 sfx
    check("1a:save-body", S.pins(img, 0x6F1BB270, [
        (0x6F1BB273, "mov", "ecx,8"), (0x6F1BB278, "call", "0x6f33a240"),
        (0x6F1BB27D, "xor", "edx,edx"), (0x6F1BB27F, "mov", "[esi],eax"),
        (0x6F1BB281, "push", "0"), (0x6F1BB283, "lea", "ecx,[edx+8]"),
        (0x6F1BB286, "call", "0x6f33d2c0"), (0x6F1BB28B, "mov", "eax,esi"),
        (0x6F1BB28D, "pop", "esi"), (0x6F1BB28E, "ret", None)], span=0x20))
    # 恢复体 FUN_6f1bd9e0：局部值回写 sfx 位
    check("1a:restore-body", S.pins(img, 0x6F1BD9E0, [
        (0x6F1BD9E0, "mov", "edx,[ecx]"), (0x6F1BD9E2, "mov", "ecx,8"),
        (0x6F1BD9E7, "push", "0"), (0x6F1BD9E9, "call", "0x6f33d2c0"),
        (0x6F1BD9EE, "ret", None)], span=0x10))
    # 位读取原语 FUN_6f33a240
    check("1a:bit-getter", S.pins(img, 0x6F33A240, [
        (0x6F33A240, "mov", "eax,[0x6fb694a4]"), (0x6F33A245, "and", "eax,ecx"),
        (0x6F33A247, "ret", None)], span=0x10))
    # 两体均无 55 8B EC 序言（push esi/push ebx 起步）——宿主以 int3 头自体定位；调用站宿主（有序言）＝世界启动编排
    check("1a:sites-in-world-start",
          S.locate(img, 0x6F1BB286)[0] == 0x6F1BB270 and S.locate(img, 0x6F1BD9E9)[0] == 0x6F1BD9E0 and
          img.host_entry(0x6F1C802E) == WORLD_START and img.host_entry(0x6F1C83E0) == WORLD_START,
          "%s %s %s %s" % (S.locate(img, 0x6F1BB286)[0], S.locate(img, 0x6F1BD9E9)[0],
                           img.host_entry(0x6F1C802E), img.host_entry(0x6F1C83E0)))
    check("1a:save-call-site", S.pins(img, 0x6F1C8021, [
        (0x6F1C8021, "xor", "ecx,ecx"), (0x6F1C8026, "call", "0x6f339520"),
        (0x6F1C802B, "lea", "ecx,[ebp-0x18]"), (0x6F1C802E, "call", "0x6f1bb270")], span=0x14))
    check("1a:restore-call-site", S.pins(img, 0x6F1C83D6, [
        (0x6F1C83D6, "lea", "ecx,[ebp-0x18]"), (0x6F1C83D9, "mov", "[ebp-4],0xffffffff"),
        (0x6F1C83E0, "call", "0x6f1bd9e0")], span=0x10))
    # 异常展开函子：同一恢复体（try 块展开助手地址 0x6f8bde48 随序言进栈帧）
    check("1a:unwind-funclet", S.pins(img, 0x6F8BDE40, [
        (0x6F8BDE40, "lea", "ecx,[ebp-0x18]"), (0x6F8BDE43, "jmp", "0x6f1bd9e0")], span=0x8) and
        S.pins(img, 0x6F1C7FE3, [(0x6F1C7FE5, "push", "0x6f8bde48")], span=0x10))
    # 保存体/恢复体调用面：恰此二站（含展开函子尾跳）
    check("1a:save-callers", S.e8_sites(img, 0x6F1BB270) == [0x6F1C802E] and
          S.e8_sites(img, 0x6F1BD9E0) == [0x6F1C83E0] and
          S.e9_sites(img, 0x6F1BD9E0) == [0x6F8BDE43] and S.e9_sites(img, 0x6F1BB270) == [])
    # FUN_6f339520＝[0x6fb69498] 写体（进度域置 0 的姊妹全局），3 站宿主列钉
    check("1a:progress-setter", S.pins(img, 0x6F339520, [
        (0x6F339520, "mov", "[0x6fb69498],ecx"), (0x6F339526, "ret", None)], span=0x8) and
        S.e8_sites(img, 0x6F339520) == [0x6F1C5BE8, 0x6F1C8026, 0x6F352A24])
    w("②甲 FUN_6f33d2c0 两寄存器掩码站宿主＝FUN_6f1c7fe0 世界启动编排（勘正 12-09『存档带/回放带域』读法）：")
    w("  0x6f1bb286∈入口保存体 FUN_6f1bb270（FUN_6f33a240 读位字 bit3→[局部]；再 FUN_6f33d2c0(ecx=8,edx=0,push 0)=关 sfx）、")
    w("  0x6f1bd9e9∈出口恢复体 FUN_6f1bd9e0（[局部]→FUN_6f33d2c0(ecx=8,edx=值)）——两站宿主同一 FUN_6f1c7fe0；")
    w("  保存站 0x6f1c802e（世界初始化 FUN_6f76e960 之前）、恢复站 0x6f1c83e0（credits 四图检查/跑 main 之后）；")
    w("  异常展开函子 0x6f8bde40（SEH 范围表 0x6f8bde48[1]）同尾跳恢复体＝异常路亦还原；")
    w("  ⇒ 语义＝世界启动全程（含跑 main）sfx（bit3）静音、退出（含异常展开）还原。")
    return {}


def s1_console(img, check, w):
    """②乙：FUN_6f3208a0 两登记站回调宿主＝控制台命令族（勘正）。"""
    # SMDisable 处理函数（按位序清位 API）
    check("1b:smdisable-body", S.pins(img, 0x6F3208A0, [
        (0x6F3208A3, "mov", "ecx,[ebp+8]"), (0x6F3208A6, "mov", "eax,1"),
        (0x6F3208AB, "shl", "eax,cl"), (0x6F3208AD, "xor", "edx,edx"),
        (0x6F3208AF, "mov", "ecx,eax"), (0x6F3208B1, "call", "0x6f3399d0"),
        (0x6F3208B6, "xor", "eax,eax"), (0x6F3208B8, "pop", "ebp"),
        (0x6F3208B9, "ret", None)], span=0x20))
    # 两登记站宿主：重建体（注册，有序言）与拆除体（注销，push ebx 起步无标准序言）
    check("1b:reg-sites-hosts", img.host_entry(0x6F33A0F8) == 0x6F339DF0 and
          S.locate(img, 0x6F33D3ED)[0] == 0x6F33D380)
    # 注册体 FUN_6f179ce0（0x14 栈参）：名串 ecx=名/edx=flags/栈参(回调,?,disp,1,0)→FUN_6f179d50
    check("1b:register-body", S.pins(img, 0x6F179CE0, [
        (0x6F179CE8, "mov", "edi,ecx"), (0x6F179CEA, "mov", "esi,edx"),
        (0x6F179CFF, "call", "0x6f819136"), (0x6F179D04, "push", "edx"),
        (0x6F179D06, "mov", "edx,esi"), (0x6F179D08, "mov", "ecx,edi"),
        (0x6F179D0A, "call", "0x6f179d50"), (0x6F179D12, "ret", "0x14")], span=0x40))
    # 注销体 FUN_6f179e60：[0x6fbe3c98] 计数、[esi+0x40]==ecx 匹配、FUN_6f179980 回调、FUN_6f17a2a0 摘除、虚槽释放
    check("1b:unregister-body", S.pins(img, 0x6F179E60, [
        (0x6F179E62, "mov", "esi,[0x6fbe3c98]"), (0x6F179E68, "mov", "ebx,ecx"),
        (0x6F179E70, "cmp", "[esi+0x40],ebx"), (0x6F179E75, "push", "[esi+0x34]"),
        (0x6F179E78, "mov", "ecx,[esi+0x3c]"), (0x6F179E7B, "push", "[esi+0x30]"),
        (0x6F179E7E, "call", "0x6f179980"), (0x6F179E8D, "push", "esi"),
        (0x6F179E99, "call", "0x6f17a2a0"), (0x6F179EA9, "call", "dword ptr [eax]")], span=0x50))
    # 分发体 FUN_6f179230＝E-0328「Cheat native 0x6f1db0e0→0x6f179230」执行面
    check("1b:dispatch-body", S.pins(img, 0x6F179230, [
        (0x6F17924B, "push", "0x6f9643f4"), (0x6F17925A, "cmp", "byte ptr [0x6fbe3b88],al"),
        (0x6F179266, "mov", "esi,0x6fbe3b88"), (0x6F17927D, "push", "eax"),
        (0x6F179285, "call", "0x6f12068e"), (0x6F1792BB, "mov", "ecx,0x6fbe3c8c"),
        (0x6F1792C0, "call", "0x6f1793b0"), (0x6F1792CF, "push", "0x6f964400"),
        (0x6F179331, "push", "[edi+0x24]"), (0x6F179337, "call", "0x6f78a8c0"),
        (0x6F17934D, "call", "0x6f1772e0"), (0x6F17938E, "push", "0x6fbe3b88"),
        (0x6F179393, "call", "0x6f120634")], span=0x180) and
        img.cstr(0x6F9643C0) == "CONSOLE.CPP" and img.cstr(0x6F964400) == "Invalid command %s." and
        img.cstr(0x6F9643F4) == "=" and img.cstr(0x6F9643F8) == ' ,;()"\t')
    # 回调调用体 FUN_6f1772e0：eax=[cmd+0x40]（回调）、上下文转换后 call
    check("1b:invoke-body", S.pins(img, 0x6F1772E0, [
        (0x6F1772F0, "mov", "eax,[ebp+8]"), (0x6F1772F3, "mov", "eax,[eax+0x40]"),
        (0x6F1772F6, "mov", "[ebp-0xc],eax"), (0x6F177303, "call", "0x6f7720d0"),
        (0x6F177319, "call", "0x6f178cb0"), (0x6F177321, "call", "dword ptr [ebp-0xc]")], span=0x60))
    # 命令表 GetOrAdd/查表体（与 TSHashTable<CSplatKeys> 同构）
    check("1b:cmdtab-getoradd", S.pins(img, 0x6F178730, [
        (0x6F17873C, "jne", "0x6f178743"), (0x6F17873E, "call", "0x6f178090"),
        (0x6F17874E, "call", "0x6f178cd0"), (0x6F178770, "call", "dword ptr [edx+4]")], span=0x60) and
        S.pins(img, 0x6F1793B0, [
            (0x6F1793B5, "mov", "eax,[edx+0x24]"), (0x6F1793BB, "jne", "0x6f1793c3"),
            (0x6F1793BD, "xor", "eax,eax"), (0x6F1793E4, "mov", "ecx,[eax+0x18]"),
            (0x6F1793EB, "mov", "ecx,[eax+0x1c]")], span=0x50))
    # SM 命令族回调对：每回调恰 2 个 imm32 引用＝注册体 push（0x6f33a0xx 带）＋拆除体 mov（0x6f33d3xx 带）
    sm_cbs = [0x6F320970, 0x6F320920, 0x6F320950, 0x6F320900, 0x6F320980, 0x6F3208C0,
              0x6F3208A0, 0x6F320880, 0x6F3208E0, 0x6F320860]
    bad = []
    for cb in sm_cbs:
        kinds = [(r[2], r[3]) for r in S.abrefs(img, cb)]
        if len(kinds) != 2 or kinds[0][1] != "push" or not (0x6F33A000 <= kinds[0][0] < 0x6F33A200) or \
                kinds[1][1] != "mov" or not (0x6F33D380 <= kinds[1][0] < 0x6F33D420):
            bad.append((hex(cb), kinds))
    check("1b:sm-band-10-cb-pairs", not bad, str(bad))
    check("1b:smdisable-pair", [(r[2], r[3]) for r in S.abrefs(img, 0x6F3208A0)] ==
          [(0x6F33A0F8, "push"), (0x6F33D3ED, "mov")],
          str([(hex(r[2]), r[3]) for r in S.abrefs(img, 0x6F3208A0)]))
    # 0x6f33d2e0＝类别位回调登记表（0x6fbe5f50）；0x6f2ed604 站宿主先登记再按位字补关
    check("1b:cat-cb-table", S.pins(img, 0x6F33D2E0, [
        (0x6F33D2E0, "mov", "eax,[0x6fbe5f74]"), (0x6F33D2EE, "je", "0x6f33d312"),
        (0x6F33D2F5, "mov", "eax,[0x6fbe5f6c]"), (0x6F33D304, "cmp", "[eax],esi"),
        (0x6F33D317, "mov", "ecx,0x6fbe5f50"), (0x6F33D31C, "call", "0x6f32d830"),
        (0x6F33D321, "mov", "[eax],esi"), (0x6F33D326, "mov", "[eax+0x1c],edi")], span=0x50))
    check("1b:sfx-reassert-host", S.pins(img, 0x6F2ED5E0, [
        (0x6F2ED5E2, "mov", "ecx,0x6f2e2af0"), (0x6F2ED5E7, "call", "0x6f33d2e0"),
        (0x6F2ED5EC, "mov", "ecx,[0x6fb694a4]"), (0x6F2ED5F2, "test", "cl,8"),
        (0x6F2ED5F5, "je", "0x6f2ed609"), (0x6F2ED5F9, "and", "ecx,0xfffffdf7"),
        (0x6F2ED5FF, "mov", "edx,1"), (0x6F2ED604, "call", "0x6f33d2c0")], span=0x30))
    # 选项屏 0x6f2981c8 站：music 位（0x200）写 1＋FUN_6f2ed5e0 复核
    check("1b:options-music-station", S.pins(img, 0x6F2981BF, [
        (0x6F2981BF, "push", "1"), (0x6F2981C1, "mov", "edx,esi"),
        (0x6F2981C3, "mov", "ecx,0x200"), (0x6F2981C8, "call", "0x6f33d2c0"),
        (0x6F2981CD, "call", "0x6f2ed5e0")], span=0x18))
    # 0x6f332149/0x6f33218f 宿主＝音乐/音效音量滑条（pref 0x1a/0x1c 读改写）
    check("1b:volume-slider-stations", S.pins(img, 0x6F33211D, [
        (0x6F332123, "push", "0x1a"), (0x6F332125, "call", "0x6f023ed0"),
        (0x6F33213A, "call", "0x6f025a70"), (0x6F332142, "mov", "ecx,0x200"),
        (0x6F332147, "push", "0"), (0x6F332149, "call", "0x6f33d2c0")], span=0x40) and
        S.pins(img, 0x6F332163, [
            (0x6F332169, "push", "0x1c"), (0x6F33217B, "push", "0x1c"),
            (0x6F332180, "call", "0x6f025a70"), (0x6F332188, "mov", "ecx,8"),
            (0x6F33218D, "push", "0"), (0x6F33218F, "call", "0x6f33d2c0")], span=0x90))
    w("②乙 FUN_6f3208a0 两登记站回调宿主＝控制台命令族（勘正）：")
    w("  FUN_6f3208a0(位序)＝'SMDisable' 命令处理函数（shl 掩码→FUN_6f3399d0 清位）；imm32 引用恰 2＝")
    w("  0x6f33a0f8 push∈重建体 FUN_6f339df0（注册）、0x6f33d3ed mov∈拆除体 FUN_6f33d380（注销）。")
    w("  注册体 FUN_6f179ce0(0x14 栈参)→FUN_6f179d50 写 TSHashTable<..> 0x6fbe3c8c 节点{+0x30/34/38 名三拷,+0x3c 缺省串,+0x40 回调,+0x24/28/2c 帮助串}；")
    w("  注销体 FUN_6f179e60 按 [节点+0x40]==ecx 匹配摘除；分发体 FUN_6f179230＝E-0328 Cheat native 落点（'=' 复用 0x6fbe3b88、")
    w("  分词 ' ,;()\"\\t'、FUN_6f78a8c0 参数解析、FUN_6f1772e0 调 [节点+0x40]、'Invalid command %s.'）；")
    w("  重建体 SM 命令族 9 站＝{SMUnloadCustomSLK/SMEnable/SMDisable/ChannelVolume/SMEnvironment/ChannelVolumes/")
    w("  ChannelVolume(0x6f3208a0)/SMReloadCustomSLK/SMAmbience}，拆除体同表 9 回调注销；")
    w("  0x6f2ed604 站宿主 FUN_6f2ed5e0＝先 FUN_6f33d2e0 把 0x6f2e2af0 登记进类别位回调表 0x6fbe5f50、bit3 已清时再 and ~8 补关 sfx；")
    w("  0x6f2981c8＝选项屏 music 位(0x200)写 1 后 FUN_6f2ed5e0 复核；0x6f332149/0x6f33218f＝音乐(0x1a)/音效(0x1c)音量滑条站。")
    return {"sm_band": len(sm_cbs)}


def s2_splat_registry(img, check, w):
    """①贴花名注册表宿主 0x6fbee0d4：构造（双通道）/懒建/装载/查询/GetOrAdd/扩容/写方/列映射。"""
    # 构造双通道：静态初始化器 + CRT 动态初始化器（atexit）
    check("2a:crt-init", S.pins(img, 0x6F018070, [
        (0x6F018070, "mov", "ecx,0x6fbee0d4"), (0x6F018075, "call", "0x6f75ef50"),
        (0x6F01807A, "push", "0x6f94d090"), (0x6F01807F, "call", "0x6f77121f"),
        (0x6F018084, "pop", "ecx"), (0x6F018085, "ret", None)], span=0x18))
    check("2a:atexit-thunk", S.pins(img, 0x6F94D090, [
        (0x6F94D0B2, "mov", "[0x6fbee0d4],0x6fa5a8e0"), (0x6F94D0BC, "push", "1"),
        (0x6F94D0BE, "mov", "ecx,0x6fbee0d4"), (0x6F94D0CA, "call", "0x6f767850"),
        (0x6F94D0CF, "mov", "ecx,0x6fbee0e8"), (0x6F94D0D4, "call", "0x6f760200"),
        (0x6F94D0D9, "mov", "ecx,0x6fbee0d8"), (0x6F94D0DE, "call", "0x6f76cdf0")], span=0x60))
    # 宿主构造 FUN_6f75ef50：虚表/掩码 -1/MRU 链自指哨兵（0x14 节点）
    check("2a:host-ctor", S.pins(img, 0x6F75EF50, [
        (0x6F75EF57, "mov", "[esi],0x6fa5a8e0"), (0x6F75EF6E, "mov", "[esi+4],0xdddddddd"),
        (0x6F75EF75, "mov", "[esi+0xc],eax"), (0x6F75EF7F, "mov", "[esi+0x18],0"),
        (0x6F75EF94, "mov", "[esi+0x10],0"), (0x6F75EF9B, "cmp", "[esi+4],0x14"),
        (0x6F75EFAC, "mov", "[esi+4],0x14"), (0x6F75EFBD, "mov", "[esi+0x24],0xffffffff")], span=0x80))
    # RTTI：宿主虚表 -4 → COL → 类型名
    col = img.u32(REG_VT - 4)
    td = img.u32(col + 0xC)
    check("2a:host-rtti", img.u32(col) == 0 and img.cstr(td + 8, 64) ==
          ".?AV?$TSHashTable@UCSplatKeys@@VHASHKEY_STRI@@@@",
          img.cstr(td + 8, 64) if td else "?")
    # 节点虚表与节点 ctor
    col_n = img.u32(NODE_VT - 4)
    td_n = img.u32(col_n + 0xC)
    col_h = img.u32(REG_VT - 4)
    td_h = img.u32(col_h + 0xC)
    check("2a:node-vtable-rtti", img.u32(NODE_VT) == 0x6F762300 and img.u32(col_n) == 0 and
          img.cstr(td_n + 8, 64) == ".?AUCSplatKeys@@" and
          img.u32(col_h) == 0 and img.cstr(td_h + 8, 64) ==
          ".?AV?$TSHashTable@UCSplatKeys@@VHASHKEY_STRI@@@@",
          "%s | %s" % (img.cstr(td_n + 8, 40), img.cstr(td_h + 8, 64)))
    check("2a:node-ctor", S.pins(img, 0x6F75F8B0, [
        (0x6F75F8DC, "mov", "[ecx],0x6fa5a8d0"), (0x6F75F8FE, "mov", "[ecx+0x3c],0"),
        (0x6F75F90C, "mov", "byte ptr [ecx+0x34],0"), (0x6F75F910, "mov", "[ecx+0x35],0"),
        (0x6F75F917, "mov", "byte ptr [ecx+0x39],0"), (0x6F75F91B, "ret", None)], span=0x90) and
        img.cstr(0x6FBB4614, 40) == ".?AUCSplatKeys@@" and img.cstr(0x6FBB4630, 40) == ".?AUCUberSplatInfo@@")
    # 查询 FUN_6f76a410（thiscall ecx=宿主＋1 栈参名，ret 4；真 asm）
    check("2b:query-body", S.pins(img, 0x6F76A410, [
        (0x6F76A414, "mov", "ebx,ecx"), (0x6F76A416, "cmp", "[ebx+0x24],-1"),
        (0x6F76A41A, "jne", "0x6f76a423"), (0x6F76A41C, "xor", "eax,eax"),
        (0x6F76A420, "ret", "4"), (0x6F76A428, "call", "0x6f120694"),
        (0x6F76A42D, "mov", "edi,eax"), (0x6F76A431, "and", "ecx,[ebx+0x24]"),
        (0x6F76A43A, "mov", "esi,[ecx+edx*4+8]"), (0x6F76A442, "cmp", "[esi+8],edi"),
        (0x6F76A44F, "push", "[esi+0x1c]"), (0x6F76A452, "call", "0x6f120682"),
        (0x6F76A469, "mov", "esi,[eax+esi+4]"), (0x6F76A47B, "mov", "eax,esi"),
        (0x6F76A480, "ret", "4")], span=0x74) and
        S.e8_sites(img, 0x6F76A410) == [0x6F764789, 0x6F7647E7] and
        all(img.host_entry(x) == 0x6F7646D0 for x in S.e8_sites(img, 0x6F76A410)))
    # GetOrAdd FUN_6f7682d0：掩码惰建 grow/桶定位/vt+4 节点工厂/MRU 链重挂
    check("2b:getoradd-body", S.pins(img, 0x6F7682D0, [
        (0x6F7682D8, "cmp", "[esi+0x24],-1"), (0x6F7682DC, "jne", "0x6f7682e3"),
        (0x6F7682DE, "call", "0x6f767470"), (0x6F7682ED, "push", "edi"),
        (0x6F7682EE, "call", "0x6f7690b0"), (0x6F768310, "call", "dword ptr [edx+4]"),
        (0x6F768352, "mov", "ecx,[esi+8]"), (0x6F768363, "mov", "[esi+8],edx")], span=0xA0))
    # GetOrCreate FUN_6f769790：哈希→GetOrAdd→+8=哈希→+0x1c intern（stpl.h 断言）
    check("2b:getorcreate-body", S.pins(img, 0x6F769790, [
        (0x6F769799, "push", "ebx"), (0x6F76979C, "call", "0x6f120694"),
        (0x6F7697AC, "call", "0x6f7682d0"), (0x6F7697B3, "mov", "[edi+8],esi"),
        (0x6F7697C3, "push", "0xad7"), (0x6F7697C8, "push", "0x6f9518fc"),
        (0x6F7697D3, "push", "0xad8"), (0x6F7697D8, "push", "0x6f9518fc"),
        (0x6F7697DD, "push", "ebx"), (0x6F7697DE, "call", "0x6f120688"),
        (0x6F7697E3, "mov", "[edi+0x1c],eax"), (0x6F7697EC, "ret", "0xc")], span=0x100) and
        img.cstr(0x6F9518FC, 80) == "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h")
    # 扩容决策 FUN_6f7690b0：掩码 0x1fff 上限/链深缓存 [+0x10]>13 → FUN_6f765b80(2n+2)
    check("2b:grow-decision", S.pins(img, 0x6F7690B0, [
        (0x6F7690B6, "mov", "edi,[edx+0x24]"), (0x6F7690B9, "cmp", "edi,0x1fff"),
        (0x6F7690BF, "jb", "0x6f7690c8"), (0x6F7690C1, "xor", "eax,eax"),
        (0x6F7690C8, "mov", "eax,[edx+0x10]"), (0x6F7690CB, "cmp", "eax,3"), (0x6F7690FA, "ja", "0x6f769118"),
        (0x6F769118, "lea", "eax,[edi*2+2]"), (0x6F76911F, "mov", "[edx+0x10],0"),
        (0x6F769129, "call", "0x6f765b80"), (0x6F76912F, "mov", "eax,1")], span=0xA0))
    # 惰建 grow FUN_6f767470：4 桶/掩码 3/桶自指哨兵
    check("2b:lazy-grow", S.pins(img, 0x6F767470, [
        (0x6F767479, "push", "4"), (0x6F76747E, "lea", "ecx,[esi+0x14]"),
        (0x6F767481, "mov", "[esi+0x24],3"), (0x6F767488, "call", "0x6f76be60"),
        (0x6F767496, "cmp", "[esi],0xc"), (0x6F76749D, "call", "0x6f76cdf0"),
        (0x6F7674A5, "mov", "[esi],0xc")], span=0x60))
    # 宿主清空 FUN_6f767850（deleter 虚槽 vt0 按旗走）
    check("2b:clear-body", S.pins(img, 0x6F767850, [
        (0x6F76785D, "lea", "ecx,[esi+4]"), (0x6F767860, "mov", "[esi+0x10],0"),
        (0x6F767867, "call", "0x6f76cdf0"), (0x6F767881, "cmp", "[ebp+8],0"),
        (0x6F7678C9, "call", "dword ptr [eax]")], span=0x90))
    # 写方 FUN_6f762ef0：宿主惰建（FUN_6f765610：0x7cB 分配+开 Splats\SplatData+列映射）
    check("2c:lazydb-body", S.pins(img, 0x6F765610, [
        (0x6F765610, "mov", "eax,[0x6fbee130]"), (0x6F765617, "jne", "0x6f765658"),
        (0x6F76561C, "push", "0x6f952094"), (0x6F765623, "call", "0x6f120628"),
        (0x6F765632, "jmp", "0x6f765636"), (0x6F76563D, "mov", "ecx,0x6fa5a8b8"),
        (0x6F765642, "call", "0x6f17c020"), (0x6F76564E, "call", "0x6f766dc0")], span=0x50) and
        img.cstr(0x6FA5A8B8, 40) == "Splats\\SplatData")
    check("2c:lazydb-name", img.cstr(0x6FA5A8B8, 40) == "Splats\\SplatData" and
          img.cstr(0x6FA52EAC, 40) == "Splats\\UberSplatData" and img.cstr(0x6FA5A8F0, 8) == "INIT")
    # 写方成功段：建节点+四域+双 ext+out 指针；miss 支：缺省节点（SUCK/NULL）
    check("2c:writer-success", S.pins(img, 0x6F763258, [
        (0x6F763258, "push", "0"), (0x6F76325C, "push", "[ebp-0x120]"),
        (0x6F763262, "mov", "ecx,0x6fbee0d4"), (0x6F76326E, "call", "0x6f769790"),
        (0x6F76327E, "push", "5"), (0x6F763282, "mov", "[esi+0x20],ecx"),
        (0x6F763288, "mov", "[esi+0x24],ecx"), (0x6F76328E, "mov", "[esi+0x28],ecx"),
        (0x6F763296, "movss", "[esi+0x2c],xmm0"), (0x6F76329E, "mov", "[esi+0x3c],eax"),
        (0x6F7632B4, "lea", "eax,[esi+0x35]"), (0x6F7632C3, "call", "0x6f04f1a0")], span=0x70))
    check("2c:writer-miss-default", S.pins(img, 0x6F7632E7, [
        (0x6F7632FD, "mov", "[ebp-0x4c],0"), (0x6F763306, "push", "0x6fa5a900"),
        (0x6F763313, "mov", "[ebp-0x50],0x6fa5a8d0"), (0x6F763344, "push", "0x6fa5a8f8"),
        (0x6F763363, "mov", "ecx,0x6fbee0d4"), (0x6F76336B, "call", "0x6f7682d0"),
        (0x6F763372, "mov", "[edi+8],esi"), (0x6F7633B2, "mov", "[edi+0x20],eax"),
        (0x6F7633D5, "lea", "eax,[edi+0x30]"), (0x6F7633E4, "lea", "eax,[edi+0x35]")], span=0x120) and
        img.cstr(0x6FA5A900, 8) == "SUCK" and img.cstr(0x6FA5A8F8, 8) == "NULL")
    # 列映射两体（真实配对，2026-12-10 勘正）：槽=4×1 基 SLK 列号；Sound 单槽
    # （SplatData 0x78、0x74=Water；UberSplatData 0x58、0x54=EndA）——旧「Sound→0x74/0x78
    # /0x54/0x58 双槽」＝错位解析伪影；与语料 hdr（col29=Water/col30=Sound）互证。
    slots_a = {a: (img.cstr(v, 32) if v is not None else None) for a, v in _slot_map(img, 0x6F766DC0)}
    slots_b = {a: (img.cstr(v, 32) if v is not None else None) for a, v in _slot_map(img, 0x6F766F90)}
    check("2d:column-map-splatdata", slots_a.get(0x78) == "Sound" and slots_a.get(0x74) == "Water" and
          slots_a.get(0x00) is None and slots_a.get(0x04) == "Name" and
          slots_a.get(0x08) == "comment" and slots_a.get(0x0C) == "Dir" and
          slots_a.get(0x10) == "file" and slots_a.get(0x70) == "EndA", str(sorted(slots_a.items())[:8]))
    check("2d:column-map-uber", slots_b.get(0x58) == "Sound" and slots_b.get(0x54) == "EndA" and
          slots_b.get(0x00) is None and slots_b.get(0x04) == "Name" and
          slots_b.get(0x14) == "Scale" and slots_b.get(0x1C) == "PauseTime" and
          slots_b.get(0x20) == "Decay", str(sorted(slots_b.items())[:8]))
    # 写方消费站：FUN_6f762ef0 读记录 [+0x78]（Sound）@0x6F7631FE、[+0x74]（Water）@0x6F763214；
    # 经 0x6f17c1a0 包装后 → 装载拼装体 FUN_6f75f7f0（ret 0x1c：栈参 5/6 = 两 5 字符 ext 源，
    # ext1(+0x30)←[ebp+0x18]=Water 容器、ext2(+0x35)←[ebp+0x1c]=Sound 容器；miss 支缺省
    # ext1="SUCK"/ext2="NULL" 与成功支同位）。
    check("2d:writer-slot-reads", S.pins(img, 0x6F7631FE, [
        (0x6F7631FE, "mov", "edx,[edx+0x78]"), (0x6F763201, "call", "0x6f17c1a0"),
        (0x6F763214, "mov", "edx,[eax+0x74]"), (0x6F763217, "call", "0x6f17c1a0")], span=0x20) and
        S.pins(img, 0x6F75F861, [
            (0x6F75F864, "push", "5"), (0x6F75F866, "push", "[ebp+0x18]"),
            (0x6F75F86C, "lea", "eax,[esi+0x30]"), (0x6F75F86F, "push", "eax"),
            (0x6F75F87F, "call", "0x6f120634"), (0x6F75F884, "push", "5"),
            (0x6F75F886, "push", "[ebp+0x1c]"), (0x6F75F889, "lea", "eax,[esi+0x35]"),
            (0x6F75F88D, "call", "0x6f120634"), (0x6F75F8A3, "ret", "0x1c")], span=0x50))
    # 装载记录拼装体 FUN_6f75f7f0 的调用站（成功段唯一）
    check("2d:loader-record-call", S.e8_sites(img, 0x6F75F7F0) == [0x6F763253] and
          S.e9_sites(img, 0x6F75F7F0) == [], str(S.e8_sites(img, 0x6F75F7F0)))
    w("① 贴花名注册表宿主 0x6fbee0d4＝TSHashTable<CSplatKeys,HASHKEY_STRI>（RTTI 定谳）：")
    w("  构造双通道＝静态初始化器 0x6f018070（FUN_6f75ef50+atexit 登记 0x6f94d090）与 CRT 动态初始化器 0x6f94d090")
    w("  （[0x6fbee0d4]=0x6fa5a8e0＋FUN_6f767850(1) 清空＋0x6fbee0e8/0x6fbee0d8 两邻域构造）；")
    w("  宿主 {+0 虚表,+4 0xdddddddd 哨兵,+8/+0xc MRU 链自指,+0x10 链深缓存,+0x14 桶基（ctor 4 桶）,+0x24 掩码 -1 惰建}；")
    w("  节点 CSplatKeys {+0 虚表 0x6fa5a8d0,+8 哈希,+0x1c 名 intern,+0x30/+0x35 双 5 字符 ext,+0x3c 记录 dword}；")
    w("  查询 FUN_6f76a410 两调用站全在 SPL/FPT 臂 FUN_6f7646d0（E-0293① 对合）；GetOrAdd FUN_6f7682d0＝掩码 -1 惰建")
    w("  （FUN_6f767470：4 桶/掩码 3）→FUN_6f7690b0 保桶（链深缓存>13 或掩码<0x1fff 时 FUN_6f765b80(2n+2) 扩容）→vt+4")
    w("  节点工厂 FUN_6f767db0（Ordinal_401(0x40+名长)）→MRU 链重挂；GetOrCreate FUN_6f769790＝哈希+intern（stpl.h 0xad7/0xad8）；")
    w("  写方 FUN_6f762ef0 成功段＝FUN_6f769790 建节点+装载记录四 dword（+0x20..+0x2c）+双 ext（+0x30/+0x35）+记录（+0x3c）；")
    w("  写方消费站：读记录 [+0x78]（Sound@0x6F7631FE）／[+0x74]（Water@0x6F763214）经 0x6f17c1a0 包装进装载拼装体")
    w("  FUN_6f75f7f0（ext1←[ebp+0x18]＝Water 容器、ext2←[ebp+0x1c]＝Sound 容器，各 strncpy cap 5）；")
    w("  miss 支＝缺省节点四域 0+ext1=\"SUCK\"（Water 侧缺省）+ext2=\"NULL\"（Sound 侧缺省，恰为语料 Sound 众数）；")
    w("  宿主惰建 FUN_6f765610（0x7cB 分配+FUN_6f17c020 开 Splats\\SplatData+列映射 FUN_6f766dc0：Sound 列→槽 0x78、")
    w("  Water 列→槽 0x74〔槽=4×1 基列号；2026-12-10 勘正：旧「Sound→0x74/0x78 双槽」＝列映射体 edx→call→store 错位一格的解析伪影，")
    w("  真实配对＝store 吃其前置 call 的返回；与语料 hdr col29=Water/col30=Sound 互证〕；")
    w("  UberSplatData 体 FUN_6f766f90：Sound 列→槽 0x58、EndA→0x54〔旧「Sound→0x54/0x58 双槽」同勘〕）。")
    return {"slots_a": len(slots_a), "slots_b": len(slots_b)}


def _slot_map(img, entry):
    """列映射体真实配对（2026-12-10 勘正）：`mov edx,串` 供其后的 FUN_6f17bdf0 调用，该调用的返回值
    流入**后继**的 `mov [esi+槽],eax`——即「edx→call→后继 store 吃返回」三站一组；槽 0 存原始实参
    （`mov [esi],ecx`，非 intern）。→ [(槽, 名串地址或 None)]。旧读法把 edx 与 call **前**的 store 配对
    ＝错位一格（Sound 槽被读成 0x74/0x78 双槽等伪影皆源于此）。"""
    out = []
    arg = None      # 最近 mov edx 的串（下一次 FUN_6f17bdf0 的实参）
    result = None   # 最近一次 FUN_6f17bdf0 的被 intern 串（返回值流入下一 store）
    for ins in S.body(img, entry):
        if ins.mnemonic.startswith("ret"):
            break
        if ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x") and \
                int(ins.op_str.split(", ")[1], 16) >= 0x6F000000:
            arg = int(ins.op_str.split(", ")[1], 16)
        elif ins.mnemonic == "call" and "0x6f17bdf0" in ins.op_str:
            result = arg
            arg = None
        elif ins.mnemonic == "mov" and ins.op_str == "dword ptr [esi], ecx":
            out.append((0, None))
        elif ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr [esi + ") and \
                ins.op_str.endswith("], eax"):
            slot = int(ins.op_str.split("[esi + ")[1].split("]")[0], 16)
            out.append((slot, result))
            result = None
    return out


def s3_consumers(img, check, w):
    """③位字消费站全表（22 引用逐站语义）＋偏好键对位收口。"""
    refs = S.abrefs(img, CAT)
    check("3:ref-count-22", len(refs) == 22, str(len(refs)))
    by_site = {r[2]: r for r in refs}
    # 写站恰 2（FUN_6f3399d0/6f339a60，E-0279 增补⑮已钉）——本班钉宿主名
    wstations = sorted(r[2] for r in refs if r[5] == "W")
    check("3:writers-two", wstations == [0x6F3399ED, 0x6F339A7E], str([hex(x) for x in wstations]))
    # 消费站两形（2026-12-10 勘正形）：甲＝直接 `test [CAT],bit`（abrefs 直读，6 站）；
    # 乙＝「前置 `mov reg,[CAT]`→寄存器 `test reg,bit`」两指令形（7 站）——寄存器 test 本身
    # 不是 CAT 直接引用（不在 abrefs），门站钉其前置读站宿主＋test 位立即数＋寄存器与 mov 目的一致。
    gates_sem = {
        0x6F32DA23: "播放核 master 门",
        0x6F33B304: "种族警报广播门（bit6）",
        0x6F33B343: "ConstructingBuilding 包装门（bit5）",
        0x6F33B43F: "单位响应族 master 门",
        0x6F33B6BF: "屏乐门（bit9）＋0x6fb6949c 使能",
        0x6F33B89C: "通道总门 master",
        0x6F33B95A: "循环样本停止 master 门（bit10→类 6/3 分派）",
        0x6F33BA30: "样本启动 master 门＋记录旗组合",
        0x6F33BBC8: "循环帧音重建 master 门",
        0x6F33BC25: "点击音 master 门",
        0x6F33BC65: "点击音（皮肤版名）master 门",
        0x6F33BCC3: "ack 族组合 master 门",
        0x6F33BD91: "ack 族 bit5 门（ConstructingBuilding 臂）",
    }
    direct_gates = {
        0x6F32DA23: (0x6F32DA10, 0x8),
        0x6F33B343: (0x6F33B330, 0x20),
        0x6F33B6BF: (0x6F33B670, 0x200),
        0x6F33BBC8: (0x6F33BB90, 0x8),
        0x6F33BCC3: (0x6F33BCB0, 0x8),
        0x6F33BD91: (0x6F33BCB0, 0x20),
    }
    reg_gates = {
        # 门站(test reg,bit): (前置 mov 站, 宿主, 位, 期望寄存器)
        0x6F33B304: (0x6F33B2E0, 0x6F33B2E0, 0x40, "al"),
        0x6F33B43F: (0x6F33B435, 0x6F33B420, 0x8, "dl"),
        0x6F33B89C: (0x6F33B896, 0x6F33B890, 0x8, "cl"),
        0x6F33B95A: (0x6F33B955, 0x6F33B940, 0x8, "al"),
        0x6F33BA30: (0x6F33BA2B, 0x6F33BA00, 0x8, "al"),
        0x6F33BC25: (0x6F33BC20, 0x6F33BC20, 0x8, "al"),
        0x6F33BC65: (0x6F33BC60, 0x6F33BC60, 0x8, "al"),
    }
    for site, (host, bit) in sorted(direct_gates.items()):
        r = by_site.get(site)
        tail = r[4].rstrip() if r else ""
        okbit = tail.endswith(", 0x%x" % bit) or tail.endswith(", %d" % bit)
        check("3:gate-0x%x" % site, r is not None and r[6] == host and okbit,
              str((hex(site), r[3] if r else None, r[4] if r else None, hex(r[6]) if r else None)))
    for site, (movsite, host, bit, reg) in sorted(reg_gates.items()):
        rmov = by_site.get(movsite)
        _, ins = S.locate(img, site)
        ok = (rmov is not None and rmov[6] == host and ins is not None and
              ins.mnemonic == "test" and ins.op_str.startswith(reg + ", ") and
              (ins.op_str.endswith(", 0x%x" % bit) or ins.op_str.endswith(", %d" % bit)))
        check("3:gate-0x%x" % site, ok,
              str((hex(site), hex(rmov[6]) if rmov else None, rmov[4] if rmov else None,
                   (ins.mnemonic + " " + ins.op_str) if ins else None)))
    # 非门读站（全量读＋后续位拆、写体/原语/分派宿主）列钉
    misc = [0x6F2ED5EC, 0x6F3399D1, 0x6F339A0E, 0x6F339A61, 0x6F339A9F, 0x6F33A240, 0x6F33B243,
            0x6F33B2E0, 0x6F33B435, 0x6F33B896, 0x6F33B955, 0x6F33BA2B, 0x6F33BC20, 0x6F33BC60]
    for site in misc:
        check("3:misc-0x%x" % site, site in by_site, hex(site))
    check("3:all-covered", set(by_site) == set(misc) | set(direct_gates) | {0x6F3399ED, 0x6F339A7E},
          str(sorted(set(by_site) ^ (set(misc) | set(direct_gates) | {0x6F3399ED, 0x6F339A7E}))))
    check("3:gate-sem-13", set(gates_sem) == set(direct_gates) | set(reg_gates))
    w("③ 位字消费站全表 22 直接引用＝写 2＋直接 test 门 6＋misc 读 14；另有寄存器 test 门 7 站")
    w("  （mov reg,[CAT] 前置读＋test reg,bit 两指令形，非直接引用故不在 22 内）：")
    for site in sorted(gates_sem):
        w("  0x%08x＝%s" % (site, gates_sem[site]))


def s4_callback_a(img, check, w):
    """④回调 A 0x6f76c6d0 触发语义（绘制期推进体＋移除旗链）＋0x6f816458 宿主域（MDX '@@@@' 终校验）。"""
    # 回调 A 体：push ecx（触发上下文＝条目号，穿为上界门的栈参）→getter→上界门→恒返 1
    check("4a:callback-body", S.pins(img, 0x6F76C6D0, [
        (0x6F76C6D0, "push", "ecx"), (0x6F76C6D1, "call", "0x6f76e5c0"),
        (0x6F76C6D6, "mov", "ecx,eax"), (0x6F76C6D8, "call", "0x6f764c00"),
        (0x6F76C6DD, "mov", "eax,1"), (0x6F76C6E2, "ret", None)], span=0x14))
    # 会话带 getter＝thunk jmp 0x6f766840；getter 惰建 0x14 带对象（vt 0x6fa5a7a0）、裸 ret（cdecl，
    # 故回调 A 的 push ecx 不被其吞掉、恰成上界门 [ebp+8]）
    check("4a:getter-thunk", S.pins(img, 0x6F76E5C0, [(0x6F76E5C0, "jmp", "0x6f766840")], span=0x8))
    check("4a:getter-body", S.pins(img, 0x6F766840, [
        (0x6F766841, "call", "0x6f770f50"), (0x6F766848, "cmp", "dword ptr [esi+0x2c],0"),
        (0x6F766862, "mov", "dword ptr [eax],0x6fa5a7a0"), (0x6F766884, "mov", "[esi+0x2c],eax"),
        (0x6F766888, "ret", None), (0x6F76688E, "mov", "eax,dword ptr [esi+0x2c]"),
        (0x6F766892, "ret", None)], span=0x60))
    # 上界门 FUN_6f764c00：idx=[ebp+8] vs [ecx+8] 计数（ja 越界跳过）；edx=idx*15（条目步 0x3c）；
    # entries=[ecx+0xc]；[entries+idx*0x3c+0x34]=1＝移除请求旗；ret 4
    check("4a:upper-gate-body", S.pins(img, 0x6F764C00, [
        (0x6F764C03, "mov", "eax,dword ptr [ebp+8]"), (0x6F764C06, "cmp", "eax,dword ptr [ecx+8]"),
        (0x6F764C09, "ja", None), (0x6F764C0B, "mov", "edx,eax"), (0x6F764C0D, "shl", "edx,4"),
        (0x6F764C10, "sub", "edx,eax"),
        (0x6F764C12, "mov", "eax,dword ptr [ecx+0xc]"),
        (0x6F764C15, "mov", "dword ptr [eax+edx*4+0x34],1"), (0x6F764C1E, "ret", "4")], span=0x24))
    # 安装链七站（宿主 FUN_6f76c710）：getter→FUN_6f7625e0 注册返 idx（E-0297⑰）→getter→
    # FUN_6f765260 取条目→push idx／edx=回调→ecx=[条目+0]（渲染对象外壳）→FUN_6f12fa50
    check("4a:install-chain", S.pins(img, 0x6F76C8C4, [
        (0x6F76C8C4, "call", "0x6f76e5c0"), (0x6F76C8CB, "call", "0x6f7625e0"),
        (0x6F76C8D2, "push", "esi"), (0x6F76C8DA, "call", "0x6f765260"),
        (0x6F76C8DF, "push", "esi"), (0x6F76C8E0, "mov", "edx,0x6f76c6d0"),
        (0x6F76C8E5, "mov", "ecx,dword ptr [eax]"), (0x6F76C8E7, "call", "0x6f12fa50")], span=0x30))
    # 回调 imm32 全 .text 恰 1 站＝0x6F76C8E1（安装站）
    _d = img.data
    _tv, _tra, _trs = img.text[1], img.text[3], img.text[4]
    _pat = (0x6F76C6D0).to_bytes(4, "little")
    _sites = []
    _i = _d.find(_pat, _tra, _tra + _trs)
    while _i >= 0:
        _sites.append(_tv + (_i - _tra))
        _i = _d.find(_pat, _i + 1, _tra + _trs)
    check("4a:cb-imm32-census-1", _sites == [0x6F76C8E1], [hex(x) for x in _sites])
    # SPN 臂 FUN_6f12fa50＝[ecx+0x98] 内容体空门→尾跳安装体（通用臂；另一实参族 0x6f183970＝
    # E-0332⑥ 动画对象推进回调同臂）；安装体 FUN_6f778410＝[ecx+0x3c]=edx(回调)/[ecx+0x40]=[ebp+8](idx)、ret 4
    check("4a:spn-arm", S.pins(img, 0x6F12FA50, [
        (0x6F12FA53, "mov", "ecx,dword ptr [ecx+0x98]"), (0x6F12FA5B, "je", None),
        (0x6F12FA5E, "jmp", "0x6f778410")], span=0x18))
    check("4a:setter-body", S.pins(img, 0x6F778410, [
        (0x6F778413, "mov", "eax,dword ptr [ebp+8]"),
        (0x6F778416, "mov", "dword ptr [ecx+0x3c],edx"),
        (0x6F778419, "mov", "dword ptr [ecx+0x40],eax"), (0x6F77841D, "ret", "4")], span=0x10))
    # 触发站普查：`mov eax,[edi+0x3c]; test eax,eax; je …`＋16B 内 `mov ecx,[edi+0x40]; call eax`
    # 全 .text 恰 1 站＝0x6F77BAF4（FUN_6f77ba30 绘制期序列时间推进体）
    _pat1 = bytes((0x8b, 0x47, 0x3c, 0x85, 0xc0, 0x74))
    _pat2 = bytes((0x8b, 0x4f, 0x40, 0xff, 0xd0))
    _hits = []
    _i = _d.find(_pat1, _tra, _tra + _trs)
    while _i >= 0:
        if 0 <= _d[_i:_i + 24].find(_pat2) <= 16:
            _hits.append(_tv + (_i - _tra))
        _i = _d.find(_pat1, _i + 1, _tra + _trs)
    check("4a:trigger-census-1", _hits == [0x6F77BAF4], [hex(x) for x in _hits])
    check("4a:trigger-body", S.pins(img, 0x6F77BAF4, [
        (0x6F77BAF4, "mov", "eax,dword ptr [edi+0x3c]"), (0x6F77BAF7, "test", "eax,eax"),
        (0x6F77BAFB, "mov", "ecx,dword ptr [edi+0x40]"), (0x6F77BAFE, "call", "eax"),
        (0x6F77BB00, "test", "eax,eax"), (0x6F77BB02, "jne", None)], span=0x10))
    # 带驱动 FUN_6f7637e0（ret 0xc）：条目步 0x3c（esi=base+4+idx*0x3c，[esi-4]=entry+0 渲染对象、
    # esi+0x30=entry+0x34 旗域）；旗≠0→清旗+FUN_6f04f1a0 释放渲染对象+entry+0=0；
    # 否则渲染推进尾站 `ecx=[flag]; xor ecx,eax; and ecx,1; xor [flag],ecx`＝flag bit0^=FUN_6f139ae0(…,1) 返值
    check("4a:band-driver", S.pins(img, 0x6F7637E0, [
        (0x6F7637E8, "mov", "esi,dword ptr [ebx+0xc]"), (0x6F763800, "cmp", "dword ptr [esi+0x30],0"),
        (0x6F763804, "mov", "ecx,dword ptr [esi-4]"), (0x6F763809, "mov", "dword ptr [esi+0x30],0"),
        (0x6F763810, "call", "0x6f04f1a0"), (0x6F763815, "mov", "dword ptr [esi-4],0"),
        (0x6F763827, "test", "byte ptr [esi+0x34],2"), (0x6F763864, "push", "1"),
        (0x6F763866, "call", "0x6f139ae0"), (0x6F76386B, "mov", "ecx,dword ptr [esi+0x34]"),
        (0x6F76386E, "xor", "ecx,eax"), (0x6F763870, "and", "ecx,1"),
        (0x6F763873, "xor", "dword ptr [esi+0x34],ecx"), (0x6F763877, "add", "esi,0x3c"),
        (0x6F763883, "ret", "0xc")], span=0xB0))
    # 渲染记录 ctor FUN_6f75fd20 显式清 [+0x34]（勘正候选「+0x34 初值＝栈残差」不成立）
    check("4a:record-ctor-clear", S.pins(img, 0x6F75FD80, [
        (0x6F75FD80, "mov", "dword ptr [ecx+0x34],0")], span=0x8))
    # MDX 侧：0x6f816458 宿主＝FUN_6f8163f0（文档记录终校验）：四标志字节 [esi+0x115..0x118]
    # 任一零→edx=0x405 走 FUN_6f7ff0d0；[esi+0x104]&0x20000000 门不过→0x425；站 0x6F816458＝
    # eax=[esi+0xcc]（getter 面）→非空调用（两栈参，al 判形）→al==0→ecx=esi、edx=0x388
    check("4b:mdx-validator", S.pins(img, 0x6F8163F0, [
        (0x6F8163F6, "cmp", "byte ptr [esi+0x115],0"), (0x6F81641E, "mov", "edx,0x405"),
        (0x6F816423, "call", "0x6f7ff0d0"), (0x6F816428, "mov", "eax,0x405"),
        (0x6F816432, "mov", "edx,dword ptr [esi+0x104]"),
        (0x6F816438, "test", "edx,0x20000000"), (0x6F816444, "mov", "edx,0x425"),
        (0x6F816458, "mov", "eax,dword ptr [esi+0xcc]"), (0x6F816468, "call", "eax"),
        (0x6F81646A, "test", "al,al"), (0x6F816472, "mov", "edx,0x388"),
        (0x6F816479, "call", "0x6f7ff0d0")], span=0x100))
    # [ctx+0xcc] 类域（tag 0x52530a0a）访问面：setter FUN_6f7fe360（tag 门→写 +0xcc、返 0；错类返 2）
    # ／getter FUN_6f7fe0e0（tag 门→读 +0xcc）；类 ctor 0x6f7fcf30 写 [esi]=tag＋清 [+0xcc]
    check("4b:setter-getter", S.pins(img, 0x6F7FE360, [
        (0x6F7FE364, "cmp", "dword ptr [ecx],0x52530a0a"), (0x6F7FE36C, "mov", "dword ptr [ecx+0xcc],edx"),
        (0x6F7FE372, "xor", "eax,eax"), (0x6F7FE374, "ret", None),
        (0x6F7FE375, "mov", "eax,2"), (0x6F7FE37A, "ret", None)], span=0x20) and
        S.pins(img, 0x6F7FE0E0, [
            (0x6F7FE0E4, "cmp", "dword ptr [ecx],0x52530a0a"),
            (0x6F7FE0EC, "mov", "eax,dword ptr [ecx+0xcc]"), (0x6F7FE0F2, "ret", None),
            (0x6F7FE0F3, "xor", "eax,eax"), (0x6F7FE0F5, "ret", None)], span=0x18) and
        S.pins(img, 0x6F7FCF30, [
            (0x6F7FCFAF, "mov", "dword ptr [esi],0x52530a0a"),
            (0x6F7FD053, "mov", "dword ptr [esi+0xcc],0")], span=0x140))
    # setter 全 .text 零 E8 调用方＝静态死支 ⇒ 静态面 [ctx+0xcc] 恒 0（0x6f816458 回调支 je 恒走）
    check("4b:setter-no-callers", S.e8_sites(img, 0x6F7FE360) == [], str(S.e8_sites(img, 0x6F7FE360)))
    w("④ 回调 A 0x6f76c6d0＝条目号穿透的移除请求登记器：")
    w("  体＝push ecx（触发上下文＝条目号，getter 裸 ret 故穿为上界门栈参）→FUN_6f76e5c0(jmp FUN_6f766840) 会话带 getter")
    w("  （[session+0x2c] 惰建 0x14 带对象 vt 0x6fa5a7a0）→FUN_6f764c00 上界门（idx vs [带+8] 计数，ja 跳过）→")
    w("  [entries+idx*0x3c+0x34]=1（条目步 0x3c；+0x34=移除请求旗）→恒返 1（触发站 test eax 后 jne 短路后续推进）。")
    w("  安装链七站＝宿主 FUN_6f76c710 0x6F76C8C4..E7：getter→FUN_6f7625e0 注册返 idx（E-0297⑰）→getter→")
    w("  FUN_6f765260 取条目→[条目+0]=渲染对象外壳→FUN_6f12fa50(ecx,edx=0x6f76c6d0,栈=idx)＝[ecx+0x98] 内容体门")
    w("  →尾跳 FUN_6f778410 写内容体 +0x3c=回调/+0x40=条目下标；回调 imm32 全 .text 恰 1 站＝安装站 0x6F76C8E1。")
    w("  FUN_6f12fa50＝通用安装臂（另一实参族 edx=0x6f183970＝E-0332⑥ 动画对象推进回调同臂）。")
    w("  触发＝FUN_6f77ba30 绘制期序列时间推进体：`mov eax,[edi+0x3c]; test; mov ecx,[edi+0x40]; call eax`")
    w("  全 .text 恰 1 站＝0x6F77BAF4（E-0332⑥『[+0x3c] 回调』触发链闭合）；返非 0 即跳过本条推进。")
    w("  带驱动 FUN_6f7637e0 每趟：entry+0x34 旗≠0→清旗+FUN_6f04f1a0 释放渲染对象+entry+0=0；否则渲染推进")
    w("  （FUN_6f12ee90 门→旗 bit1 择时标 0x6f95d544/0x6f950d8c→FUN_6f12f0a0/FUN_6f12f7e0→FUN_6f139ae0(…,1)）")
    w("  尾站 flag ^= (返值&1)；渲染记录 ctor FUN_6f75fd20 显式清 +0x34=0@0x6F75FD80（勘正候选「+0x34 初值＝栈残差」不成立）。")
    w("  0x6f816458 宿主域＝FUN_6f8163f0 MDX 文档记录终校验（勘正候选：『他类双栈参 AL 判形』归属改述于此）：")
    w("  四标志字节 [esi+0x115..0x118] 任一零→0x405、[esi+0x104]&0x20000000 门不过→0x425、回调返 al=0→0x388，")
    w("  三路全走 FUN_6f7ff0d0；站 0x6F816458＝eax=[esi+0xcc]→非空则以两栈参调用、al 判形。")
    w("  [ctx+0xcc] 类域（tag 0x52530a0a）写面＝ctor 清零 0x6F7FD053＋setter FUN_6f7fe360；setter 全 .text")
    w("  零 E8 调用方（静态死支）⇒ 静态面 [ctx+0xcc] 恒 0、0x6f816458 回调支恒空——与模型内容体每事件回调槽异类同偏移。")
    return {}
