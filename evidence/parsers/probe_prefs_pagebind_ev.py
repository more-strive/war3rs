# probe_prefs_pagebind_ev.py v1 — PREFS-PAGEBIND-EV CPlayerSlot 十帧 pagebind 绑定面＋FUN_6f2998f0 建帧后调用链取证窗
#   （menu 台账·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（E-0287 增补 F 事实㉓「附着 FUN_6f0bf020(0xb,cont,1)＋FUN_6f0bd8a0(0,cont+0xb4,…)」之后未逐句的一段
#   ＋R201 沿留「CPlayerSlot 十帧绑定面（+0x19c..+0x1c0 帧指针来源＝pagebind 面）未逐句」）：
#   ① pagebind 在原版里对应哪个调用＝事件注册原语 FUN_6f0bf020（类别键 0x40090064）与同形兄弟 FUN_6f0b4070（0x40130064）；
#   ② FUN_6f2998f0（CTeamSetup 行排布刷新体）建帧站 0x6f299b40 之后的整串调用逐站：被调体、实参、站址；
#   ③ 清除对偶 FUN_6f28d070（反注册 0xb→卸载→释放表）；
#   ④ 十帧来源＝CPlayerSlot 槽55 FUN_6f290c90 十连查站＋字段写站＋注册对（FUN_6f2998f0 对十帧零生产零查名）；
#   ⑤ 虚表槽/跳表/常量/谓词。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_pagebind_ev.py [--write|--check]
import hashlib
import importlib.util
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))


def _load(dashname, fname):
    spec = importlib.util.spec_from_file_location(dashname, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(spec)
    mod.__file__ = os.path.join(HERE, fname)
    spec.loader.exec_module(mod)
    return mod


C = _load("cells", "probe_e0250e_cells.py")

SUMMARY = os.path.join(HERE, "..", "summaries", "prefs-pagebind-ev.txt")
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
TVA = img.tva
TOFF = img.va2off(TVA)
traw = img.data[TOFF: TOFF + 9752576]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off: off + n]


def u32(va):
    return struct.unpack("<I", read_bytes(va, 4))[0]


def f32(va):
    return struct.unpack("<f", read_bytes(va, 4))[0]


def cstr(va, n=80):
    b = read_bytes(va, n)
    z = b.find(b"\0")
    return b[: z if z >= 0 else n]


def rel(site):
    """E8/E9 rel32 站→目标。"""
    return site + 5 + struct.unpack("<i", read_bytes(site + 1, 4))[0]


def jcc(site, n):
    """jcc rel32/rel8 站→目标（n= opcode 长）。"""
    k = 4 if n == 2 else 1
    return site + n + k + struct.unpack({4: "<i", 1: "<b"}[k], read_bytes(site + n, k))[0]


def e8_callers(target, op=0xE8):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == op:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


def linear(entry, maxbytes=0x2000):
    """入口起线性反汇编到「ret 后紧跟 CC」；返回指令表（站址归属以此为准——cc_entry 回溯会被指令体内 0xCC 字节误导）。"""
    off = img.va2off(entry)
    code = img.data[off: off + maxbytes]
    out = []
    for ins in md.disasm(code, entry):
        out.append(ins)
        if ins.mnemonic == "ret":
            nxt = code[ins.address - entry + ins.size: ins.address - entry + ins.size + 1]
            if nxt == b"\xcc":
                break
    return out


def rtti(vft):
    """vftable-4 → COL → TD+8 装饰名。"""
    td = u32(u32(vft - 4) + 0xC)
    return td, cstr(td + 8)


lines = []
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        lines.append("PASS %s %s" % (name, detail))
    else:
        bad += 1
        lines.append("FAIL %s %s" % (name, detail))


lines.append("== 基准 ==")
sha = img.sha256
lines.append("Game.dll sha256 %s" % sha)
check("base-sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ---------- 钉值表（真字节誊写；站字节见 evidence/summaries 与本档增补节） ----------
PINS = [
    # 面① 事件注册原语 FUN_6f0bf020（pagebind 本体·E-0101 事实②／E-0133 在库）
    ("r-gate3", 0x6F0BF023, "837d1000", "cmp [ebp+0x10],0（arg3 旗）"),
    ("r-edx", 0x6F0BF027, "8b550c", "mov edx,[ebp+0xc]（观察者）"),
    ("r-gate2", 0x6F0BF02C, "85d27412", "test edx,edx; je 反注册支 0x6f0bf042"),
    ("r-vt", 0x6F0BF030, "8b0152ff75086864000940ff5008", "mov eax,[ecx]; push edx; push [ebp+8]; push 0x40090064; call [eax+8]（控件槽2）"),
    ("r-ret", 0x6F0BF03E, "5dc20c00", "pop ebp; ret 0xc"),
    ("r-unreg", 0x6F0BF042, "526864000940e8b37df9ff", "push edx; push 0x40090064; call FUN_6f056e00（反注册）"),
    ("r-sib-key", 0x6F0B4086, "6864001340", "FUN_6f0b4070 push 0x40130064（下拉选定通知键·同形兄弟体）"),
    # 面② FUN_6f2998f0 序段
    ("p-this", 0x6F29991E, "8bf9", "mov edi,ecx（this=CTeamSetup）"),
    ("p-gs", 0x6F299926, "e8b588feff", "call FUN_6f2821e0（[0x6fbe4fe0] GS getter）"),
    ("p-vt-layout", 0x6F299935, "8b97b40000008d8dacfeffff", "mov edx,[edi+0xb4]; lea ecx,[ebp-0x154]（16B 矩形出参）"),
    ("p-rect", 0x6F299952, "ff5210", "call [edx+0x10]（this+0xb4 布局槽4 GetRect）"),
    ("p-width", 0x6F29995D, "f30f1085b8feffff8bcff30f5c85b0fefffff30f1185e8feffff", "容器宽=c[3]−c[1]→[ebp-0x118]（中间 mov ecx,edi）"),
    ("p-clear", 0x6F299977, "e8f436ffff", "call FUN_6f28d070（先清旧标题表）"),
    ("p-core", 0x6F29997C, "e86f88feff", "call FUN_6f2821f0（[0x6fbe5358] 数据核）"),
    ("p-pred", 0x6F29998B, "e84091feff85c00f8480040000", "call FUN_6f282ad0; test eax,eax; je 标准模式 0x6f299e18"),
    ("p-y0", 0x6F299998, "f30f100554b4976f", "分组模式 y 起点 [0x6f97b454]"),
    ("p-band", 0x6F299A3E, "e83dd8feff", "call FUN_6f287280（9B 带基）"),
    ("p-rows", 0x6F299A5D, "399f6c010000", "cmp [edi+0x16c],ebx（槽行计数）"),
    ("p-rowobj", 0x6F299AA4, "8b8770010000", "mov eax,[edi+0x170]（槽行数组）"),
    ("p-team", 0x6F299AC2, "0fb64410043bc10f85fb020000", "movzx eax,byte[eax+edx+4]（rec+4 team）; cmp eax,ecx; jne 下一行"),
    ("p-first", 0x6F299ACF, "83bdfcfeffff000f8560020000", "cmp [ebp-0x104],0; jne 本队标题已建 0x6f299d3c"),
    ("p-count", 0x6F299B2D, "894704", "mov [edi+4],eax（count++·EDI=this+0x178）"),
    # 面② 建帧后调用链（本刀主体）
    ("c-create", 0x6F299B3C, "8bcf6a00e81bfae0ff", "mov ecx,edi; push 0; call FUN_6f0a9560（this=CTeamSetup）"),
    ("c-frame", 0x6F299B4B, "8bf0", "mov esi,eax（新标题帧）"),
    ("c-h-sec", 0x6F299B45, "8b0db88fb66f", "mov ecx,[0x6fb68fb8]（节名 'FontHeights'）"),
    ("c-h-key", 0x6F299B4D, "6a00ba8c9f976f", "push 0（缺省）; mov edx,'ChatroomHeaders'"),
    ("c-h-read", 0x6F299B54, "89b5c4feffffe89107d9ffd80558b4976f", "mov [ebp-0x13c],esi; call FUN_6f02a2f0; fadd [0x6f97b458]（+0.003）"),
    ("c-h-set", 0x6F299B65, "518d8eb4000000d91c24e84c3ce2ff", "push ecx; lea ecx,[esi+0xb4]; fstp [esp]; call FUN_6f0bd7c0（SetHeight）"),
    ("c-bind", 0x6F299B74, "6a01576a0b8bcee8a054e2ff", "push 1; push edi; push 0xb; mov ecx,esi; call FUN_6f0bf020（pagebind 站）"),
    ("c-h-sec2", 0x6F299B80, "8b0db88fb66fba8c9f976f6a00e85e07d9ff", "mov ecx,[0x6fb68fb8]; mov edx,'ChatroomHeaders'; push 0; call FUN_6f02a2f0"),
    ("c-prepush", 0x6F299B92, "6a0051d99d08ffffff", "push 0; push ecx（占位）; fstp [ebp-0xf8]"),
    ("c-font", 0x6F299BA3, "33d2b96c75976ff30f110424e81caf0800", "xor edx,edx; mov ecx,'MasterFont'; movss [esp],xmm0; call FUN_6f324ad0"),
    ("c-setfont", 0x6F299BB4, "508bcee8a432e0ff", "push eax; mov ecx,esi; call FUN_6f09ce60（SetFont·消费上述两预压栈）"),
    ("c-justv", 0x6F299BBC, "6a018bcee8eb06e1ff", "push 1; mov ecx,esi; call FUN_6f0aa2b0（JustV=1）"),
    ("c-col-main", 0x6F299BCB, "c78508ffffff12d3feff508bcee83306e1ff", "主色 0xfffed312→FUN_6f0aa210"),
    ("c-col-hi", 0x6F299BE3, "c78508ffffffffffffff508bcee88b06e1ff", "高亮色 0xffffffff→FUN_6f0aa280"),
    ("c-col-dis", 0x6F299BFB, "c78508ffffff666666ff508bcee83306e1ff", "禁用色 0xff666666→FUN_6f0aa240"),
    ("c-flags", 0x6F299C0D, "68000200008bcee8c7f7e0ff6a088bcee8bef7e0ff", "字体旗 0x200／8→FUN_6f0a93e0×2"),
    ("c-shadow", 0x6F299C22, "8d85bcfeffffc785bcfeffff6f12833a50518bc4c785c0feffff6f1283ba8bcec700000000ffe843f7e0ff", "影色 0xff000000＋偏移 {0x3a83126f,0xba83126f}→FUN_6f0a9390"),
    ("c-anchor", 0x6F299C55, "6a0183ec08f30f11442404c70424000000006a008d87b4000000506a008d8eb4000000e8233ce2ff", "SetPoint(&标题帧+0xb4, 0, &cont+0xb4, 0, {0,y}, 1)"),
    ("c-obs", 0x6F299C83, "6a2083fe0c750f8d55d0b99c9f976fe8696edfff", "push 0x20; cmp esi,0xc; jne; 'COLON_OBSERVERS'→FUN_6f090b00"),
    ("c-force", 0x6F299C99, "3bb5d8feffff731a8b85dcfeffff6bce6c83c00803c1508d45d050e87b69e8ff", "cmp esi,[ebp-0x128]（势力数）; jae 回退; 名=forceTable+8+idx*0x6c; 串拷贝 FUN_6f120634"),
    ("c-fallback", 0x6F299CBB, "8d55b0b9ac9f976fe8386edfff8d4601508d45b0508d45d06a2050e8f968e8ff83c410", "'TEAM_FORMAT' 取串; snprintf(行缓冲,0x20,格式,team+1) FUN_6f1205d4; add esp,0x10"),
    ("c-settext", 0x6F299CDE, "8bb5c4feffff8d45d0508bcee84104e1ff", "mov esi,[ebp-0x13c]; lea eax,[ebp-0x30]; push eax; mov ecx,esi; call FUN_6f0aa130（SetText）"),
    ("c-h-get", 0x6F299CEF, "8b86b40000008d8eb40000008b401cffd0", "mov eax,[esi+0xb4]; lea ecx,[esi+0xb4]; mov eax,[eax+0x1c]; call eax（布局槽7 高）"),
    ("c-entry", 0x6F299D06, "8b8dc8feffff8b95ccfeffff8b877c01000048d99d00ffffff", "mov ecx,[ebp-0x138]（旧行号）; mov edx,[ebp-0x134]（表基）; mov eax,[edi+0x17c]; dec eax; fstp [ebp-0x100]"),
    ("c-store", 0x6F299D27, "8974ca048bb5ecfeffff8904ca", "mov [edx+ecx*8+4],esi（帧）; mov esi,[ebp-0x114]（槽行）; mov [edx+ecx*8],eax（行号=count−1）"),
    ("c-row-show", 0x6F299D3C, "8b068bceff90d4000000", "mov eax,[esi]; mov ecx,esi; call [eax+0xd4]（槽53 显示）"),
    ("c-row-width", 0x6F299D46, "f30f1085e8feffff81c6b4000000518bcef30f110424e8ff3be2ff", "xmm0=容器宽; add esi,0xb4; push ecx; mov ecx,esi; movss [esp],xmm0; call FUN_6f0bd960（SetWidth）"),
    ("c-row-anchor", 0x6F299D61, "f30f1085f8feffff8d87b40000006a0183ec088bcef30f11442404c70424000000006a00506a00e8133be2ff", "SetPoint(&槽行+0xb4, 0, &cont+0xb4, 0, {0,y}, 1)"),
    ("c-row-h", 0x6F299D8D, "8b068bce8b401cffd0", "mov eax,[esi]; mov ecx,esi; mov eax,[eax+0x1c]; call eax（槽行布局槽7 高）"),
    ("c-row-hide", 0x6F299DB4, "8b068bceff90d0000000", "mov eax,[esi]; mov ecx,esi; call [eax+0xd0]（槽52 隐藏）"),
    ("c-std-y", 0x6F299E18, "f30f100db4b4976f33dbf30f118dfcfefffff30f118d04ffffff", "标准模式 y 起点 [0x6f97b4b4]; xor ebx,ebx"),
    ("c-std-show", 0x6F299E7F, "ff90d4000000", "call [eax+0xd4]"),
    ("c-std-width", 0x6F299EA1, "e8ba3ae2ff", "call FUN_6f0bd960"),
    ("c-std-anchor", 0x6F299ECD, "e8ce39e2ff", "call FUN_6f0bd8a0"),
    ("c-std-h", 0x6F299ED9, "ffd0", "call eax"),
    ("c-std-hide", 0x6F299EFF, "ff90d0000000", "call [eax+0xd0]"),
    # 同形宿主：装载屏标题链 FUN_6f288840（本档 MENU-E0287-EV2 增补所记体·同一预压栈形）
    ("l-prepush", 0x6F288981, "6a0051d95d08f30f10450833d2b96c75976ff30f110424e833c10900", "push 0; push ecx; fstp [ebp+8]; movss; xor edx,edx; mov ecx,'MasterFont'; movss [esp],xmm0; call FUN_6f324ad0"),
    ("l-setfont", 0x6F28899D, "8b8e6c01000050e8b744e1ff", "mov ecx,[esi+0x16c]; push eax; call FUN_6f09ce60"),
    # case0xb 处理体 FUN_6f296df0：查表键＝条目帧指针字段 对 event+0x14（同班勘误追记钉）
    ("h-count", 0x6F296DF6, "8b917c010000", "mov edx,[ecx+0x17c]（表计数）"),
    ("h-key", 0x6F296E00, "8b7814", "mov edi,[eax+0x14]（匹配值＝event+0x14）"),
    ("h-base", 0x6F296E07, "8b818001000083c004", "mov eax,[ecx+0x180]; add eax,4（自条目帧指针字段起）"),
    ("h-loop", 0x6F296E10, "3938740e4683c0083bf272f4", "cmp [eax],edi; je 命中; inc esi; add eax,8; cmp esi,edx; jb"),
    ("h-hit", 0x6F296E22, "e8c9a9ffff568bc8e8815effff", "call FUN_6f2917f0; push esi（条目下标）; mov ecx,eax; call FUN_6f28ccb0"),
    # 面③ 清除对偶 FUN_6f28d070
    ("x-count", 0x6F28D077, "8b9e7c010000", "mov ebx,[esi+0x17c]"),
    ("x-unreg", 0x6F28D087, "6a00566a0b8b4cf904e88b1fe3ff", "push 0; push esi; push 0xb; mov ecx,[ecx+edi*8+4]; call FUN_6f0bf020（反注册）"),
    ("x-unload", 0x6F28D09B, "6a018b4cf8048b01ff90d8000000", "push 1; mov ecx,[eax+edi*8+4]; mov eax,[ecx]; call [eax+0xd8]（槽54 卸载）"),
    ("x-null", 0x6F28D0AF, "c744f80400000000", "mov [eax+edi*8+4],0"),
    ("x-free", 0x6F28D0C6, "6a006afe68e891b86f50e8f934e9ff", "push 0; push -2; push 0x6fb891e8; push eax; call FUN_6f1205ce"),
    ("x-reset", 0x6F28D0D6, "c7867801000000000000c7867c01000000000000c7868001000000000000", "+0x178/+0x17c/+0x180 三字段清零"),
    # 面④ 被调体
    ("k-setpoint-old", 0x6F0BD8AB, "8b749f08", "mov esi,[edi+ebx*4+8]（旧锚依赖）"),
    ("k-setpoint-new", 0x6F0BD8EB, "e880cd00008b4d0c6a0f5789449f08e821fcffff", "call FUN_6f0ca670（建锚）; mov [edi+ebx*4+8],eax; call FUN_6f0bd520"),
    ("k-setpoint-ret", 0x6F0BD8FF, "837d1c0074096a008bcfe822fdffff5f5e5b5dc21800", "cmp [ebp+0x1c],0; je; push 0; call FUN_6f0bd630; pop…; ret 0x18"),
    ("k-seth", 0x6F0BD7C3, "f30f104508f30f11415cc74508000000005de956feffff", "SetHeight: movss [ecx+0x5c],xmm0; … jmp FUN_6f0bd630"),
    ("k-setw", 0x6F0BD963, "f30f104508f30f114158c74508000000005de9b6fcffff", "SetWidth: movss [ecx+0x58],xmm0"),
    ("k-read-this", 0x6F02A2F9, "8bf98bf2", "mov edi,ecx（节名）; mov esi,edx（键）"),
    ("k-read-tail", 0x6F02A363, "ff75088d45fc8bd75056e8be0c1600d945fc", "push [ebp+8]; lea eax,[ebp-4]; mov edx,edi; push eax; push esi; call FUN_6f18b030; fld [ebp-4]"),
    ("k-read-ret", 0x6F02A37B, "c20400", "ret 4（单栈参=缺省值）"),
    ("k-res-reg", 0x6F324AD3, "8bf933f68b0d6c5cbe6f8bda", "mov edi,ecx（名）; xor esi,esi; mov ecx,[0x6fbe5c6c]; mov ebx,edx"),
    ("k-res-node", 0x6F324B2F, "8b701c", "mov esi,[eax+0x1c]（注册表节点柄）"),
    ("k-res-ret", 0x6F324B61, "c3", "ret（零清栈·不消费栈参）"),
    ("k-font-old", 0x6F09CE66, "8b4e3085c97405e82e23fbff", "mov ecx,[esi+0x30]; test; je; call FUN_6f04f1a0（释旧柄）"),
    ("k-font-new", 0x6F09CE72, "f30f10450c8b5510518b4d08f30f110424e838ccffff8b168bce50894630ff527c5e5dc20c00", "call FUN_6f099ac0(名,高,旗); mov [esi+0x30],eax; call [edx+0x7c]; ret 0xc"),
    ("k-new-alloc", 0x6F0A958B, "6a0068bc0100006888b1956f6840020000e887700700", "push 0; push 0x1bc; push 'CTextFrame.cpp'; push 0x240; call FUN_6f120628"),
    ("k-new-ctor", 0x6F0A95B9, "e842faffff", "call FUN_6f0a9000（CTextFrame ctor）"),
    ("k-vt-text", 0x6F0A904C, "c70650b0956fc786b400000064b1956f", "ctor 装双虚表 0x6f95b050／+0xb4 0x6f95b164"),
    ("k-lookup", 0x6F09EF43, "518d45fc506a00e8b100000085c074078b4018", "查帧: push ecx(名); … call FUN_6f09f000; test; je; mov eax,[eax+0x18]"),
    ("t-justv", 0x6F0AA2B6, "89811c020000c78124020000010000005dc20400", "JustV: [ecx+0x21c]=arg; [ecx+0x224]=1; ret 4"),
    ("t-col", 0x6F0AA218, "3981f401000074108981f4010000c7813c02000001000000", "主色: 变值才写 [ecx+0x1f4]＋脏 [ecx+0x23c]"),
    ("t-hi", 0x6F0AA28D, "8986f8010000e868400100c7863c02000001000000", "高亮色: [esi+0x1f8]; FUN_6f0be300(1); 脏"),
    ("t-dis", 0x6F0AA24D, "8986fc010000e8a840010068800000008bcee87cf1ffff", "禁用色: [esi+0x1fc]; FUN_6f0be300(1); FUN_6f0a93e0(0x80)"),
    ("t-flags", 0x6F0A93E6, "8b86f00100008b108b48040bca0b4d08890833ca7408518bcee86c0a0000", "字体旗: [块]|=arg|mask; delta→FUN_6f0a9e70"),
    ("t-shadow", 0x6F0A939E, "8986000200008b028986100200008b4204898614020000e8260000006a018d8eb4000000e869420100c7863c020000010000005e5dc20800", "影色 [esi+0x200]＋偏移 [esi+0x210/0x214]; FUN_6f0a93e0(4); ret 8"),
]

# ---------- 面① 事件注册原语 ----------
lines.append("")
lines.append("== 面① pagebind 本体＝事件注册原语 FUN_6f0bf020（类别键 0x40090064）＋同形兄弟 FUN_6f0b4070（0x40130064） ==")
check("r-e8", rel(0x6F0BF048) == 0x6F056E00, "反注册支 call FUN_6f056e00（站 0x6f0bf048）")
check("r-pad", read_bytes(0x6F0BF051, 4) == b"\xcc\xcc\xcc\xcc" and read_bytes(0x6F0BF020, 1) == b"\x55", "体 [0x6f0bf020,0x6f0bf051) 49B·后随 CC")
a, b = read_bytes(0x6F0BF020, 0x31), read_bytes(0x6F0B4070, 0x31)
mask = bytearray(a)
for s, e in ((0x16, 0x1B), (0x23, 0x28), (0x29, 0x2D)):
    mask[s:e] = b"\0" * (e - s)
mask2 = bytearray(b)
for s, e in ((0x16, 0x1B), (0x23, 0x28), (0x29, 0x2D)):
    mask2[s:e] = b"\0" * (e - s)
check("r-sib-shape", mask == mask2 and rel(0x6F0B4098) == 0x6F056E00, "两原语体仅类别键与反注册 rel32 不同（同形）")
check(
    "r-sib-key",
    u32(0x6F0B4087) == 0x40130064 and u32(0x6F0B4094) == 0x40130064,
    "FUN_6f0b4070 两站类别键均 0x40130064",
)

# ---------- 面② FUN_6f2998f0 站级 ----------
lines.append("")
lines.append("== 面② FUN_6f2998f0（CTeamSetup 行排布刷新体）建帧后调用链站级 ==")
ENTRY = 0x6F2998F0
ins = linear(ENTRY, 0x700)
addrs = [i.address for i in ins]
check("f-extent", ins[-1].address == 0x6F299F3C and ins[-1].mnemonic == "ret" and read_bytes(0x6F299F3D, 3) == b"\xcc\xcc\xcc", "线性反汇编 %d 条·尾 RET 0x6f299f3c·后随 CC×3" % len(ins))
check("f-producer", e8_callers(ENTRY) == [0x6F29A5B7] and e8_callers(ENTRY, 0xE9) == [], "E8 恰 1 站 0x6f29a5b7（唯一生产站·事实㉓）／E9 零")
E8WANT = [
    (0x6F299926, 0x6F2821E0), (0x6F299977, 0x6F28D070), (0x6F29997C, 0x6F2821F0), (0x6F29998B, 0x6F282AD0), (0x6F2999E1, 0x6F286B80), (0x6F2999E8, 0x6F30E890),
    (0x6F2999F3, 0x6F282AF0), (0x6F299A1B, 0x6F282140), (0x6F299A37, 0x6F76E060), (0x6F299A3E, 0x6F287280), (0x6F299B01, 0x6F28CC30), (0x6F299B19, 0x6F29A360),
    (0x6F299B40, 0x6F0A9560), (0x6F299B5A, 0x6F02A2F0), (0x6F299B6F, 0x6F0BD7C0), (0x6F299B7B, 0x6F0BF020), (0x6F299B8D, 0x6F02A2F0), (0x6F299BAF, 0x6F324AD0),
    (0x6F299BB7, 0x6F09CE60), (0x6F299BC0, 0x6F0AA2B0), (0x6F299BD8, 0x6F0AA210), (0x6F299BF0, 0x6F0AA280), (0x6F299C08, 0x6F0AA240), (0x6F299C14, 0x6F0A93E0),
    (0x6F299C1D, 0x6F0A93E0), (0x6F299C48, 0x6F0A9390), (0x6F299C78, 0x6F0BD8A0), (0x6F299C92, 0x6F090B00), (0x6F299CB4, 0x6F120634), (0x6F299CC3, 0x6F090B00),
    (0x6F299CD6, 0x6F1205D4), (0x6F299CEA, 0x6F0AA130), (0x6F299D5C, 0x6F0BD960), (0x6F299D88, 0x6F0BD8A0), (0x6F299E0E, 0x6F1205CE), (0x6F299EA1, 0x6F0BD960),
    (0x6F299ECD, 0x6F0BD8A0), (0x6F299F34, 0x6F771125),
]
e8 = [(i.address, rel(i.address)) for i in ins if i.bytes[0] == 0xE8 and i.mnemonic == "call"]
check("f-e8-table", e8 == E8WANT, "E8 直调站序全表 %d 站（站→被调体）" % len(E8WANT))
IND = [(0x6F299952, "call dword ptr [edx + 0x10]"), (0x6F299CFE, "call eax"), (0x6F299D40, "call dword ptr [eax + 0xd4]"), (0x6F299D94, "call eax"),
       (0x6F299DB8, "call dword ptr [eax + 0xd0]"), (0x6F299E7F, "call dword ptr [eax + 0xd4]"), (0x6F299ED9, "call eax"), (0x6F299EFF, "call dword ptr [eax + 0xd0]")]
ind = [(i.address, "%s %s" % (i.mnemonic, i.op_str)) for i in ins if i.mnemonic == "call" and i.bytes[0] != 0xE8]
check("f-indirect", ind == IND, "间接调用站 8（矩形槽4×1／布局槽7 高×3／槽53 显示×2／槽52 隐藏×2）")
check("f-no-ten", [s for s, t in e8 if t in (0x6F09EF40, 0x6F0B4070)] == [] and [s for s, t in e8 if t == 0x6F0BF020] == [0x6F299B7B], "对十帧零生产：查帧 FUN_6f09ef40 零站／注册仅 0x6f299b7b 一站（0xb）")
check(
    "f-jcc",
    jcc(0x6F299992, 2) == 0x6F299E18 and jcc(0x6F299AB3, 2) == 0x6F299DB4 and jcc(0x6F299AC9, 2) == 0x6F299DCA and jcc(0x6F299AD6, 2) == 0x6F299D3C,
    "四条件跳转目标（标准模式／隐藏行／下一行／标题已建）",
)
check("f-step", [hex(a) for a in addrs if a in (0x6F299D00, 0x6F299D96, 0x6F299EDB)] == ["0x6f299d00", "0x6f299d96", "0x6f299edb"], "y 步进 fsubr 三站（标题帧后／槽行后／标准模式槽行后）")
# SetFont 预压栈证明
check(
    "f-prepush",
    read_bytes(0x6F299BB4, 3) == b"\x50\x8b\xce"
    and read_bytes(0x6F324B61, 2) == b"\xc3\xcc"
    and read_bytes(0x6F09CE95, 3) == b"\xc2\x0c\x00",
    "FUN_6f324ad0 调用与 FUN_6f09ce60 调用之间无 add esp；6f324ad0 尾 ret（零清栈）；6f09ce60 ret 0xc＝两预压栈归 SetFont",
)
check(
    "f-setfont-order",
    read_bytes(0x6F299B92, 6) == b"\x6a\x00\x51\xd9\x9d\x08" and read_bytes(0x6F299BA3, 12) == b"\x33\xd2\xb9\x6c\x75\x97\x6f\xf3\x0f\x11\x04\x24",
    "push 0（旗）→push 占位（后由 fstp 覆写为高）→call 6f324ad0→push eax（名）→SetFont(名,高,旗)",
)
check(
    "f-load-same",
    rel(0x6F288998) == 0x6F324AD0 and rel(0x6F2889A4) == 0x6F09CE60 and read_bytes(0x6F28899D, 3) == b"\x8b\x8e\x6c",
    "装载屏宿主 FUN_6f288840 同形：站 0x6f288998→FUN_6f324ad0 后无 add esp 即 0x6f2889a4→FUN_6f09ce60（本档 EV2 增补「三参」记法＝同一预压栈）",
)
for s, t in ((0x6F299B40, 0x6F0A9560), (0x6F299B7B, 0x6F0BF020), (0x6F299C78, 0x6F0BD8A0), (0x6F299D88, 0x6F0BD8A0), (0x6F299ECD, 0x6F0BD8A0)):
    lines.append("  站 0x%x→%s" % (s, hex(t)))

# ---------- 面③ 清除对偶 ----------
lines.append("")
lines.append("== 面③ 清除对偶 FUN_6f28d070（反注册 0xb→槽54 卸载→释放表→三字段清零） ==")
check("x-caller", e8_callers(0x6F28D070) == [0x6F299977] and e8_callers(0x6F28D070, 0xE9) == [], "E8 恰 1 站 0x6f299977∈FUN_6f2998f0／E9 零")
xins = linear(0x6F28D070, 0x100)
check("x-extent", xins[-1].address == 0x6F28D0F6 and xins[-1].mnemonic == "ret" and read_bytes(0x6F28D0F7, 4) == b"\xcc\xcc\xcc\xcc", "体 [0x6f28d070,0x6f28d0f7)·尾 ret·后随 CC")
check("x-unreg-site", rel(0x6F28D090) == 0x6F0BF020 and rel(0x6F28D0D0) == 0x6F1205CE, "站 0x6f28d090→FUN_6f0bf020／站 0x6f28d0d0→FUN_6f1205ce")
check("x-free-type", cstr(0x6FB891E8, 48) == b".?AUTEAM_HEADER@@" and u32(0x6FB891E4) == 0 and u32(0x6FB891E0) == 0x6FA5AA9C, "释放标签 0x6fb891e8＝类型描述符名域指针（TD 0x6fb891e0+8）·装饰名 %r" % cstr(0x6FB891E8, 48))

# ---------- 面④ 十帧来源＝FUN_6f290c90 十连查 ----------
lines.append("")
lines.append("== 面④ 十帧来源＝CPlayerSlot 槽55 FUN_6f290c90 十连查站＋字段写站 ==")
TEN = [
    (b"DownloadValue", 0x6F979D48, 0x6F290CB7, 0x6F290CBE, 0x19C),
    (b"NameMenu", 0x6F979D58, 0x6F290CC9, 0x6F290CD0, 0x1A0),
    (b"RaceMenu", 0x6F979D64, 0x6F290CDB, 0x6F290CE2, 0x1A4),
    (b"TeamButton", 0x6F979D70, 0x6F290CED, 0x6F290CF4, 0x1A8),
    (b"TeamButtonTitle", 0x6F979D7C, 0x6F290CFF, 0x6F290D06, 0x1B0),
    (b"TeamButtonArrow", 0x6F979D8C, 0x6F290D11, 0x6F290D18, 0x1AC),
    (b"ColorButton", 0x6F979D9C, 0x6F290D23, 0x6F290D2A, 0x1B4),
    (b"ColorButtonValue", 0x6F979DA8, 0x6F290D35, 0x6F290D3C, 0x1B8),
    (b"ColorButtonArrow", 0x6F979DBC, 0x6F290D47, 0x6F290D4E, 0x1BC),
    (b"HandicapMenu", 0x6F979DD0, 0x6F290D59, 0x6F290D64, 0x1C0),
]
tenok = True
for k, (nm, nva, look, store, fld) in enumerate(TEN):
    got = cstr(nva)
    cx = look - 11 if k == 0 else look - 5  # 首查前插 mov [edi+0x1c8],esi（builder 存站 0x6f290cb1）
    good = (
        got == nm
        and read_bytes(cx, 1) == b"\xb9" and u32(cx + 1) == nva
        and rel(look) == 0x6F09EF40
        and read_bytes(store, 2) == b"\x89\x87" and u32(store + 2) == fld
    )
    if k == 0:
        good = good and read_bytes(0x6F290CA7, 2) == b"\x8b\xd6" and read_bytes(0x6F290CB1, 6) == b"\x89\xb7\xc8\x01\x00\x00"
    else:
        good = good and read_bytes(look - 13, 2) == b"\x8b\xd6"  # mov edx,esi→mov [edi+上一字段],eax→mov ecx,名→call
    tenok = tenok and good
    lines.append("  %-18s 名 0x%x 查站 0x%x 写站 0x%x → +0x%x" % (nm.decode(), nva, look, store, fld))
check("ten-lookups", tenok, "十连查：mov edx,esi(builder)→mov ecx,名→call FUN_6f09ef40→mov [edi+字段],eax")
GATE = [0x6F290D6C, 0x6F290D79, 0x6F290D86, 0x6F290D93, 0x6F290DA0, 0x6F290DAD, 0x6F290DBA, 0x6F290DC7, 0x6F290DD4, 0x6F290DDC]
check("ten-gate", all(jcc(s, 2) == 0x6F290F95 for s in GATE), "十帧全在场门：十处 je 同落出口 0x6f290f95（xor eax,eax）")
check("ten-first-hide", read_bytes(0x6F290DE4, 6) == b"\xff\x90\xd0\x00\x00\x00", "首帧 [edi+0x19c]→[vt+0xd0]（隐藏 DownloadValue）")
REG = [(0x6F290EDD, 0x1A0, 0, 0x6F0B4070), (0x6F290EED, 0x1A4, 1, 0x6F0B4070), (0x6F290EFD, 0x1A8, 4, 0x6F0BF020), (0x6F290F0D, 0x1B4, 5, 0x6F0BF020), (0x6F290F1D, 0x1C0, 3, 0x6F0B4070)]
regok = True
for st, fld, ev, prim in REG:
    good = read_bytes(st, 6) == b"\x8b\x8f" + struct.pack("<I", fld) and read_bytes(st + 6, 2) == b"\x6a\x01" and read_bytes(st + 8, 1) == b"\x57" \
        and read_bytes(st + 9, 2) == b"\x6a" + bytes([ev]) and rel(st + 11) == prim
    regok = regok and good
    lines.append("  注册对 站 0x%x：帧 [+0x%x]→%s(事件 %d, this, 1)" % (st + 11, fld, "FUN_6f0b4070" if prim == 0x6F0B4070 else "FUN_6f0bf020", ev))
check("ten-reg", regok, "五注册对：mov ecx,[edi+字段]; push 1; push edi; push 事件号; call 原语")
sins = linear(0x6F290C90, 0x1000)
se8 = [i.address for i in sins if i.bytes[0] == 0xE8 and i.mnemonic == "call"]
check("ten-extent", sins[-1].address == 0x6F290FA6 and sins[-1].mnemonic == "ret" and read_bytes(0x6F290FA9, 7) == b"\xcc" * 7 and read_bytes(0x6F290FB0, 1) == b"\x55", "线性反汇编 %d 条·体 [0x6f290c90,0x6f290fa9) %dB·尾 ret 8·后随 CC×7" % (len(sins), 0x6F290FA9 - 0x6F290C90))
check(
    "ten-prims",
    [a for a in se8 if rel(a) == 0x6F0B4070] == [0x6F290EE8, 0x6F290EF8, 0x6F290F28] and [a for a in se8 if rel(a) == 0x6F0BF020] == [0x6F290F08, 0x6F290F18]
    and len([a for a in se8 if rel(a) == 0x6F09EF40]) == 10,
    "FUN_6f0b4070 恰 3 站（事件 0/1/3）／FUN_6f0bf020 恰 2 站（事件 4/5＝E-0102[20] direct 4/5）／查帧恰 10 站",
)

# ---------- 面⑤ 虚表槽与跳表 ----------
lines.append("")
lines.append("== 面⑤ 虚表槽与跳表 ==")
PS_VT, TS_VT, TF_VT = 0x6F979B94, 0x6F979E74, 0x6F95B050
check("v-ps-rtti", rtti(PS_VT)[1] == b".?AVCPlayerSlot@@" and read_bytes(0x6F288F14, 6) == b"\xc7\x06" + struct.pack("<I", PS_VT), "CPlayerSlot vftable 0x6f979b94（ctor 站 0x6f288f14 装表）")
check(
    "v-ps-slots",
    (u32(PS_VT + 0xD0), u32(PS_VT + 0xD4), u32(PS_VT + 0xD8), u32(PS_VT + 0xDC)) == (0x6F09A320, 0x6F09D450, 0x6F0A1870, 0x6F290C90),
    "槽52=0x6f09a320（隐藏）／槽53=0x6f09d450（显示）／槽54=0x6f0a1870（卸载·E-0059）／槽55=0x6f290c90（FDF 初始化）",
)
check("v-ps-layout", read_bytes(0x6F288F1C, 10) == b"\xc7\x86\xb4\x00\x00\x00" + struct.pack("<I", 0x6F979C7C), "CPlayerSlot +0xb4 布局虚表 0x6f979c7c（ctor 站 0x6f288f1c）")
check(
    "v-layout-slots",
    (u32(0x6F979C7C + 0x10), u32(0x6F979C7C + 0x1C)) == (0x6F0BCE10, 0x6F0BCDF0)
    and (u32(0x6F979F5C + 0x10), u32(0x6F979F5C + 0x1C)) == (0x6F0BCE10, 0x6F0BCDF0)
    and (u32(0x6F95B164 + 0x10), u32(0x6F95B164 + 0x1C)) == (0x6F0BCE10, 0x6F0A9770),
    "布局槽4=GetRect FUN_6f0bce10×3；槽7：CPlayerSlot/CTeamSetup=FUN_6f0bcdf0（[+0x60]×[+0x5c]）／CTextFrame=FUN_6f0a9770（文本高覆写）",
)
check("v-ts", rtti(TS_VT)[1] == b".?AVCTeamSetup@@" and (u32(TS_VT + 8), u32(TS_VT + 0xC), u32(TS_VT + 0xD4), u32(TS_VT + 0xDC)) == (0x6F056AF0, 0x6F296BB0, 0x6F09D450, 0x6F2910C0), "CTeamSetup 槽2=0x6f056af0（CControl 槽2）／槽3=0x6f296bb0／槽53=0x6f09d450／槽55=0x6f2910c0")
check("v-ts-layout", read_bytes(0x6F2890BC, 10) == b"\xc7\x86\xb4\x00\x00\x00" + struct.pack("<I", 0x6F979F5C), "CTeamSetup +0xb4 布局虚表 0x6f979f5c（ctor 站 0x6f2890bc）")
check("v-tf-rtti", rtti(TF_VT)[1] == b".?AVCTextFrame@@", "CTextFrame vftable 0x6f95b050 RTTI")
jt = struct.unpack("<12I", read_bytes(0x6F296C70, 48))
check("v-ts-jt", jt[11] == 0x6F296C5F and jt[10] == 0x6F296C65 and read_bytes(0x6F296BB9, 16) == bytes.fromhex("83fa0b0f87a3000000ff2495706c296f"), "TeamSetup 槽3：cmp edx,0xb; ja 出口; jmp [edx*4+0x6f296c70]·case0xb→0x6f296c5f（case0xa 与越界同落出口 0x6f296c65）")
check("v-ts-case11", read_bytes(0x6F296C5F, 6) == b"\x50\xe8\x8b\x01\x00\x00" and rel(0x6F296C60) == 0x6F296DF0, "case0xb 臂 push eax(event)→call FUN_6f296df0（线性查行选中·E-0273）")
check(
    "v-ts-case11-key",
    rel(0x6F296E22) == 0x6F2917F0 and rel(0x6F296E2A) == 0x6F28CCB0 and jcc(0x6F296E12, 1) == 0x6F296E22 and jcc(0x6F296E1A, 1) == 0x6F296E10
    and read_bytes(0x6F296E1F, 3) == b"\xc2\x04\x00" and read_bytes(0x6F296E0D, 3) == b"\x83\xc0\x04",
    "查表键＝条目帧指针字段（表基+4 起 8 字节步进）对 event+0x14；命中以条目下标调 FUN_6f28ccb0；未命中纯返（条目 +0 行号字段本处理体零读）",
)

# ---------- 面⑥ 常量 ----------
lines.append("")
lines.append("== 面⑥ 常量（串／浮点／色） ==")
STRS = [(0x6F979F8C, b"ChatroomHeaders"), (0x6F979F9C, b"COLON_OBSERVERS"), (0x6F979FAC, b"TEAM_FORMAT"), (0x6F97756C, b"MasterFont"), (0x6F95B188, b"CTextFrame.cpp")]
check("k-strs", all(cstr(v) == s for v, s in STRS), " ".join("%s=%r" % (hex(v), s.decode()) for v, s in STRS))
check("k-fontsec", cstr(0x6F97B4B8) == b"FontHeights", "[0x6fb68fb8]→节名 'FontHeights'@0x6f97b4b8（E-0223）")
FL = [(0x6F97B454, 0.0025), (0x6F97B458, 0.003), (0x6F97B4B4, -0.0025)]
BITS = [(0x3A83126F, 0.001), (0xBA83126F, -0.001)]
dec = lambda v: struct.unpack("<f", struct.pack("<I", v))[0]
check(
    "k-f32",
    all(abs(f32(v) - w) < 1e-9 for v, w in FL) and all(abs(dec(v) - w) < 1e-9 for v, w in BITS),
    " ".join("0x%x=%r" % (v, f32(v)) for v, _ in FL) + "；影偏位型 0x3a83126f/0xba83126f=%r/%r" % (dec(0x3A83126F), dec(0xBA83126F)),
)
check("k-colors", (u32(0x6F299BD1), u32(0x6F299BE9), u32(0x6F299C01)) == (0xFFFED312, 0xFFFFFFFF, 0xFF666666), "主色 0xfffed312／高亮 0xffffffff／禁用 0xff666666（站内 imm32·形如 0xAARRGGBB·E-0223 先例记法）")

# ---------- 面⑦ 谓词与单例 ----------
lines.append("")
lines.append("== 面⑦ 谓词与单例 getter ==")
check("g-pred", read_bytes(0x6F282AD0, 8) == bytes.fromhex("0fb6412883e001c3") and read_bytes(0x6F282AE0, 8) == bytes.fromhex("0fb6412883e002c3"), "FUN_6f282ad0=[GS+0x28]&1（分组门）／FUN_6f282ae0=&2（兄弟 getter）")
check("g-ac", read_bytes(0x6F282AF0, 7) == bytes.fromhex("8b81ac000000c3"), "FUN_6f282af0=[GS+0xac]")
check("g-single", read_bytes(0x6F2821E0, 6) == bytes.fromhex("a1e04fbe6fc3") and read_bytes(0x6F2821F0, 6) == bytes.fromhex("a15853be6fc3"), "FUN_6f2821e0=[0x6fbe4fe0]（GS）／FUN_6f2821f0=[0x6fbe5358]（数据核·E-0109）")
check("g-hide-show", read_bytes(0x6F09A323, 13) == bytes.fromhex("8b87b0000000a801753a83c801") and read_bytes(0x6F09D453, 13) == bytes.fromhex("8b87b0000000a801743783e0fe"), "槽52 FUN_6f09a320：[+0xb0] 位0 已置即返，否则 or 1／槽53 FUN_6f09d450：位0 未置即返，否则 and ~1（E-0169 位0 自隐藏）")

# ---------- 字节钉值汇总 ----------
lines.append("")
lines.append("== 字节钉值 ==")
pinbad = []
for name, va, hx, desc in PINS:
    want = bytes.fromhex(hx)
    got = read_bytes(va, len(want))
    if got != want:
        pinbad.append((name, hex(va), hx, got.hex()))
check("pins", not pinbad, "%d 钉全符" % len(PINS) if not pinbad else "不符 %s" % pinbad)

# ---------- 汇总 ----------
lines.append("")
lines.append("PASS %d FAIL %d" % (ok, bad))
text = "\n".join(lines) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("sha256 " + digest + "\n" + text)
    print("WROTE", SUMMARY)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
    sys.exit(1 if bad else 0)
elif "--check" in sys.argv:
    with open(SUMMARY, "rb") as f:
        old = f.read().decode("utf-8")
    want = "sha256 " + digest
    okc = old.split("\n")[0] == want
    print("CHECK", "PASS" if okc else "FAIL", want)
    sys.exit(0 if okc else 1)
else:
    print(text)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
