# probe_prefs_datacore_ev.py v1 — PREFS-DATACORE-EV 数据核 [CSaveGame+0x3f0/+0x3f4] 两判定谳取证窗
#   （menu 台账·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（E-0287 增补 M 沿留②＝R419 沿留②：数据核 [+0x3f4] 字节阵列两判业务名/调用语境/语义
#   ＋顺带 R415 沿留⑥ NONE 名→网络支极性业务语义）：
#   ① 核心身份：懒建工厂 FUN_6f287160→Ordinal_401(0x44c)→ctor FUN_6f1bb0f0→RTTI=CSaveGame；
#   ② 槽列表结构：核 +0x3ec {flag,count,base,max(byte)}＝FUN_6f22fb40 尾段校验站实锤＋FUN_6f2834c0 校验体
#      （占位记录 玩家号(+0)与电脑旗(+3) 恰一非零＋玩家号查重＋count≤max）；
#   ③ 两判站字节：分组支 0x6f299a87（玩家号≠0→可见）／标准支 0x6f299e5d（槽状态==2→可见）；
#   ④ 记录集装载：slot15 体 0x17ab 版本门＋旧 7B→9B 补 {byte7=1,byte8=0x64}／新 8B→9B 补 byte8=0x64
#      ＋Ordinal_402 注册键 0x6fb84bd8/0x6fb8278c（IAT 外部 thunk＝写方静态未闭合沿留）；
#   ⑤ GS 镜像带 GS+0x18 {+0x1c count, +0x20 base}＝FUN_6f286670 换队申请体同构互证；
#   ⑥ NONE 极性：FUN_6f30e890 会话活性门（'NONE'→1）→正常申请支 FUN_6f286670（GS 槽4 fire）／
#      活性不成立支 FUN_6f286a10（0xfe 型清槽事件 vt 0x6f97548c）。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_datacore_ev.py [--write|--check]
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

SUMMARY = os.path.join(HERE, "..", "summaries", "prefs-datacore-ev.txt")
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
TVA = img.tva
TOFF = img.va2off(TVA)
traw = img.data[TOFF: TOFF + 9752576]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

CORE_SLOT = 0x6FBE5358          # 数据核单例槽
FN_CORE_GET = 0x6F2821F0        # mov eax,[0x6fbe5358]; ret
FN_GS_GET = 0x6F2821E0          # mov eax,[0x6fbe4fe0]; ret
FN_FACTORY = 0x6F287160         # 数据核懒建工厂
FN_CTOR = 0x6F1BB0F0            # CSaveGame ctor（0x44c）
FN_DTOR = 0x6F2816B0            # 销毁（清槽）
FN_SLOTLIST_REG = 0x6F22FB40    # 核心 vtable slot15＝存档流装载/注册体
FN_VALIDATE = 0x6F2834C0        # 槽记录集校验体（this=槽列表结构）
FN_PRED_BLOCK = 0x6F283400      # 玩家记录块谓词（this=核+0x348）
FN_ROW_BUILD = 0x6F2998F0       # CTeamSetup slot55 行构造体（两判宿主）
FN_BAND_GET = 0x6F287280        # GS+0x18 带取址体
FN_MODE_GET = 0x6F282AD0        # GS+0x28 位0 读器
FN_BAND_COUNT = 0x6F282DF0      # [GS+0x1c] 槽记录数 getter
FN_REQ_TEAM = 0x6F286670        # 换队申请处理体（GS 槽记录镜像 [GS+0x20]）
FN_CLEAR_SLOT = 0x6F286A10      # 清槽事件发送体（0xfe）
FN_GATE = 0x6F30E890            # 会话活性门（'NONE'→1）
ORD_401 = 0x6F120628            # jmp [0x6f94e678]
ORD_402 = 0x6F1205CE            # jmp [0x6f94e5c8]
VT_CORE = 0x6F965C60            # CSaveGame vftable
COL_CORE = 0x6FA75054           # CSaveGame COL（vftable-4）
COL_GAMEWAR3 = 0x6FA7511C       # CGameWar3 COL
TD_GAMEWAR3_STR = b".?AVCGameWar3@@"
TD_MAPSETUP_STR = b".?AVCMapSetupWar3@@"
TD_HASHTABLE_STR = b".?AV?$TSHashTable@UIdReg@@VHASHKEY_STRIPACKED@@@@"


def rb(va, n):
    off = img.va2off(va)
    return img.data[off: off + n]


def u32(va):
    return struct.unpack("<I", rb(va, 4))[0]


def rel(site):
    return site + 5 + struct.unpack("<i", rb(site + 1, 4))[0]


def e8_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


def moffs_sites(moffs_va):
    pat = b"\xa1" + struct.pack("<I", moffs_va)
    out = []
    i = 0
    while True:
        i = traw.find(pat, i)
        if i < 0:
            break
        out.append(TVA + i)
        i += 1
    return out


def stores_imm(moffs_va):
    pat = b"\xc7\x05" + struct.pack("<I", moffs_va)
    out = []
    i = 0
    while True:
        i = traw.find(pat, i)
        if i < 0:
            break
        out.append(TVA + i)
        i += 1
    return out


def stores_reg(moffs_va):
    """89 /d 形 moffs 存储站（89 0d/15/25/35/3d）。"""
    out = []
    for modrm in (0x0D, 0x15, 0x25, 0x35, 0x3D):
        pat = bytes([0x89, modrm]) + struct.pack("<I", moffs_va)
        i = 0
        while True:
            i = traw.find(pat, i)
            if i < 0:
                break
            out.append(TVA + i)
            i += 1
    return out


def linear(entry, maxbytes=0x4000):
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


def ins_at(entry, va):
    for i in linear(entry):
        if i.address == va:
            return i
        if i.address > va:
            break
    return None


def form(i):
    o = f"{i.mnemonic} {i.op_str}"
    for p in ("dword ptr ", "word ptr ", "byte ptr ", "xmmword ptr "):
        o = o.replace(p, "")
    return o.replace(" ", "")


def rtti_name(col):
    td = u32(col + 0xC)
    b = rb(td + 8, 80)
    z = b.find(b"\0")
    return b[: z if z >= 0 else 80]


lines = []
ok = 0
bad = 0


def emit(s):
    lines.append(s)


def ck(cond, msg):
    global ok, bad
    if cond:
        ok += 1
    else:
        bad += 1
        emit(f"FAIL {msg}")


def pin(va, want_hex, msg):
    va = int(va, 16) if isinstance(va, str) else va
    ck(rb(va, len(bytes.fromhex(want_hex))).hex() == want_hex.lower(), f"{msg} @{hex(va)}")


def pin_form(entry, va, want, msg):
    i = ins_at(entry, va)
    w = want
    for p in ("dword ptr ", "word ptr ", "byte ptr ", "xmmword ptr "):
        w = w.replace(p, "")
    w = w.replace(" ", "")
    ck(i is not None and form(i) == w, f"{msg} @{hex(va)} want={w} got={form(i) if i else None}")


# ---------------------------------------------------------------- S1 核心身份
emit("== S1 数据核身份（懒建工厂→ctor→RTTI） ==")
pin("6f2821f0", "a15853be6fc3", "核心 getter FUN_6f2821f0=[0x6fbe5358]")
pin("6f2821e0", "a1e04fbe6fc3", "GS getter FUN_6f2821e0=[0x6fbe4fe0]")
pin("6f287188", "8b0d5853be6f", "工厂读槽 mov ecx,[0x6fbe5358]")
pin("6f28719d", "684c040000", "工厂 push 0x44c")
ck(rel(0x6F2871A2) == ORD_401, "工厂 call Ordinal_401 目标")
ck(rel(0x6F2871BA) == FN_CTOR, "工厂 call ctor FUN_6f1bb0f0")
pin("6f2871cc", "890d5853be6f", "工厂写槽 mov [0x6fbe5358],ecx")
pin("6f2871d5", "ff503c", "工厂 call [eax+0x3c]（slot15 注册体）")
ck(rel(0x6F2871DE) == FN_DTOR, "工厂失败支 call 销毁 FUN_6f2816b0")
pin("6f120628", "ff2578e6946f", "Ordinal_401 thunk jmp [0x6f94e678]")
pin("6f1205ce", "ff25c8e5946f", "Ordinal_402 thunk jmp [0x6f94e5c8]（外部模块）")
ck(u32(VT_CORE - 4) == COL_CORE, "核心 vftable-4=COL 0x6fa75054")
ck(rtti_name(COL_CORE) == b".?AVCSaveGame@@", "RTTI=CSaveGame")
ck(u32(VT_CORE + 0x3C) == FN_SLOTLIST_REG, "核心 vtable slot15=FUN_6f22fb40")

# ---------------------------------------------------------------- S2 ctor 字节级
emit("== S2 CSaveGame ctor FUN_6f1bb0f0 字节级 ==")
pin_form(FN_CTOR, 0x6F1BB127, "mov[esi],0x6f965c60", "ctor 写 vtable")
for off, tag in ((0x348, "+0x348"), (0x368, "+0x368"), (0x39C, "+0x39c"), (0x3D2, "+0x3d2")):
    i = ins_at(FN_CTOR, 0x6F1BB12D + {0x348: 0, 0x368: 7, 0x39C: 14, 0x3D2: 21}[off])
    ck(i is not None and i.mnemonic == "mov" and f"[esi+{hex(off)}]" in i.op_str.replace(" ", "")
       and "0" in i.op_str, f"ctor byte 清零 {tag}")
pin_form(FN_CTOR, 0x6F1BB150, "mov[esi+0x3ec],0", "ctor dword 清零 +0x3ec")
pin_form(FN_CTOR, 0x6F1BB15A, "mov[esi+0x3f0],0", "ctor dword 清零 +0x3f0（槽记录数）")
pin_form(FN_CTOR, 0x6F1BB164, "mov[esi+0x3f4],0", "ctor dword 清零 +0x3f4（槽记录基址）")
pin_form(FN_CTOR, 0x6F1BB174, "mov[esi+0x400],0", "ctor dword 清零 +0x400（装载完成旗）")
pin_form(FN_CTOR, 0x6F1BB16E, "lea ecx,[esi+0x40c]", "ctor 子对象1 +0x40c")
pin_form(FN_CTOR, 0x6F1BB1A0, "lea ecx,[esi+0x418]", "ctor 子对象2 +0x418")
pin_form(FN_CTOR, 0x6F1BB1C8, "lea ecx,[esi+0x424]", "ctor 子对象3 +0x424")
pin_form(FN_CTOR, 0x6F1BB188, "mov[ecx],0x6f952f7c", "子对象 vt=0x6f952f7c")

# ---------------------------------------------------------------- S3 槽列表结构（核+0x3ec）
emit("== S3 槽列表结构＝slot15 尾段校验站 + FUN_6f2834c0 校验体 ==")
pin_form(FN_SLOTLIST_REG, 0x6F22FF6F, "lea ecx,[edi+0x348]", "装载尾 lea 核+0x348（玩家记录块）")
pin_form(FN_SLOTLIST_REG, 0x6F22FF80, "lea ecx,[edi+0x3ec]", "装载尾 lea 核+0x3ec（槽列表结构）★")
pin_form(FN_SLOTLIST_REG, 0x6F22FF7B, "call0x6f283400", "call 玩家记录块谓词")
pin_form(FN_SLOTLIST_REG, 0x6F22FF8E, "call0x6f2834c0", "call 槽记录集校验体★")
pin_form(FN_SLOTLIST_REG, 0x6F22FF9B, "mov[edi+0x400],1", "成功置 [核+0x400]=1")
ck(u32(0x6F22FF80 + 2) == 0x3EC, "lea disp32=0x3ec 字节核")
# 校验体
pin("6f2834d0", "8b5604", "校验体 count=[this+4]")
pin("6f2834d7", "0fb64611", "校验体 max=byte[this+0x11]")
pin("6f2834e0", "8b7e08", "校验体 base=[this+8]")
pin("6f2834e4", "8d34d7", "校验体 end=base+count*8（lea）")
pin("6f2834e7", "03f2", "校验体 end+=count（add esi,edx＝base+count*9）★9B 步进")
pin("6f2834f0", "8d76f7", "校验体 rec=end-9（倒走）")
pin("6f2834f4", "807e0202", "校验体 cmp byte[rec+2],2（槽状态==2 占位）★")
pin("6f2834fa", "8a1e", "校验体 bl=byte[rec+0]（玩家号）")
pin("6f283500", "385e03", "校验体 cmp byte[rec+3],bl（id=0 支）")
pin("6f28350b", "807e0300", "校验体 cmp byte[rec+3],0（id≠0 支）")
pin("6f283520", "80780202", "查重扫 cmp byte[rec+2],2")
pin("6f283526", "3a18", "查重扫 cmp bl,[eax]（玩家号重复→0）")
pin("6f28352b", "83c009", "查重扫 add eax,9（9B 步进互证）★")
pin("6f283538", "b801000000", "校验全过返 1")

# ---------------------------------------------------------------- S4 装载与记录转换（slot15 体）
emit("== S4 slot15 装载体：版本门＋7B/8B→9B 转换＋Ordinal_402 注册 ==")
pin_form(FN_SLOTLIST_REG, 0x6F22FB7D, "mov edx,0x17ab", "版本上限 0x17ab")
pin_form(FN_SLOTLIST_REG, 0x6F22FBFC, "cmp ebx,0x178b", "版本门 0x178b（第三串）")
pin_form(FN_SLOTLIST_REG, 0x6F22FC4C, "cmp ebx,0x1770", "版本门 0x1770（记录集读法分流）")
pin_form(FN_SLOTLIST_REG, 0x6F22FCDC, "cmp ebx,0x11dc", "版本门 0x11dc（旧/新记录格式分流）★")
pin_form(FN_SLOTLIST_REG, 0x6F22FEF3, "cmp ebx,0x17aa", "版本门 0x17aa（+0x438 块）")
pin_form(FN_SLOTLIST_REG, 0x6F22FC65, "mov[ebp-0x1194],0x6f95211c", "栈上记录集 vt=0x6f95211c")
pin_form(FN_SLOTLIST_REG, 0x6F22FC7F, "mov[ebp-0x1188],0xffffffff", "栈上哨兵 -1")
pin_form(FN_SLOTLIST_REG, 0x6F22FD26, "lea edi,[edi+7]", "旧格式源步进 7B★")
pin_form(FN_SLOTLIST_REG, 0x6F22FD2F, "lea esi,[esi+9]", "内部格式目标步进 9B★")
pin_form(FN_SLOTLIST_REG, 0x6F22FD4C, "mov[esi+eax-2],1", "旧格式补 byte7=1（电脑类型缺省）★")
pin_form(FN_SLOTLIST_REG, 0x6F22FD57, "mov[esi+eax-1],0x64", "旧格式补 byte8=0x64（handicap 缺省 100）★")
pin_form(FN_SLOTLIST_REG, 0x6F22FDFF, "lea edx,[eax+ebx*8]", "新格式源步进 8B（ebx*8）★")
pin_form(FN_SLOTLIST_REG, 0x6F22FE1A, "mov[esi+eax-1],0x64", "新格式补 byte8=0x64（handicap 缺省 100）★")
pin("6f22fda1", "68d84bb86f", "Ordinal_402 注册键1 push 0x6fb84bd8（blob 基）")
pin("6f22fe61", "68044cb86f", "Ordinal_402 注册键2 push 0x6fb84c04（新格式 blob 基）")
pin("6f22fe8b", "688c27b86f", "Ordinal_402 注册键3 push 0x6fb8278c（转换后记录集基）")
ck(rel(0x6F22FE67) == ORD_402 and rel(0x6F22FE91) == ORD_402, "两站 call Ordinal_402 thunk")
# 装载读原语与字符串子对象
pin_form(FN_SLOTLIST_REG, 0x6F22FBE1, "cmp[ebp-0x810],0", "串缓冲空判")
pin_form(FN_SLOTLIST_REG, 0x6F22FBF1, "lea ecx,[edi+0x418]", "串→核+0x418")
pin_form(FN_SLOTLIST_REG, 0x6F22FC27, "lea ecx,[edi+0x424]", "串→核+0x424")
pin_form(FN_SLOTLIST_REG, 0x6F22FF64, "lea ecx,[edi+0x40c]", "串→核+0x40c")
pin_form(FN_SLOTLIST_REG, 0x6F22FED7, "lea eax,[edi+0x430]", "dword→核+0x430")
pin_form(FN_SLOTLIST_REG, 0x6F22FF25, "lea eax,[edi+0x404]", "byte→核+0x404")
pin_form(FN_SLOTLIST_REG, 0x6F22FF33, "lea eax,[edi+0x408]", "dword→核+0x408")

# ---------------------------------------------------------------- S5 两判站（主面）
emit("== S5 两判站＝分组支玩家号门 / 标准支槽状态门（FUN_6f2998f0） ==")
ck(rel(0x6F29997C) == FN_CORE_GET, "行构造体取核心 call 站 0x6f29997c")
pin_form(FN_ROW_BUILD, 0x6F299981, "mov esi,eax", "esi=核心")
# 分组支
pin_form(FN_ROW_BUILD, 0x6F299A71, "mov[ebp-0xf8],1", "分组支 可见旗默认 1")
pin_form(FN_ROW_BUILD, 0x6F299A7B, "test esi,esi", "分组支 核心判空")
pin_form(FN_ROW_BUILD, 0x6F299A7F, "cmp ebx,[esi+0x3f0]", "分组支 行号 vs [核+0x3f0] 记录数★")
pin_form(FN_ROW_BUILD, 0x6F299A87, "mov eax,[esi+0x3f4]", "分组支 eax=[核+0x3f4] 记录基址★")
pin_form(FN_ROW_BUILD, 0x6F299A8D, "cmp[edx+eax],0", "分组支 byte[基+9·行]==玩家号判零★")
pin_form(FN_ROW_BUILD, 0x6F299A91, "jne0x6f299a9d", "≠0→可见保持")
pin_form(FN_ROW_BUILD, 0x6F299A93, "mov[ebp-0xf8],0", "→不可见")
pin_form(FN_ROW_BUILD, 0x6F299AB3, "je0x6f299db4", "不可见→隐藏支（槽52 隐藏站 0x6f299db8）")
# 记录 team 匹配（同 9B 带）
pin_form(FN_ROW_BUILD, 0x6F299A45, "mov[ebp-0x130],eax", "带指针=[GS+0x18]（FUN_6f287280 返回）")
ck(rel(0x6F299A3E) == FN_BAND_GET, "call FUN_6f287280 带取址体")
pin_form(FN_ROW_BUILD, 0x6F299AB9, "mov eax,[ebp-0x130]", "带指针读")
pin_form(FN_ROW_BUILD, 0x6F299ABF, "mov eax,[eax+8]", "记录基=[带+8]（=[GS+0x20]）")
pin_form(FN_ROW_BUILD, 0x6F299AC2, "movzx eax,[eax+edx+4]", "team=byte[记录+9·行+4]★")
pin_form(FN_ROW_BUILD, 0x6F299AC9, "jne0x6f299dca", "team≠外层→下一行")
pin_form(FN_ROW_BUILD, 0x6F299DD1, "add edx,9", "分组支 行步进 add edx,9★")
pin_form(FN_ROW_BUILD, 0x6F299DDA, "cmp ebx,[edi+0x16c]", "行界=[CTeamSetup+0x16c]")
# 标准支
pin_form(FN_ROW_BUILD, 0x6F299E46, "mov edx,1", "标准支 可见旗默认 1")
pin_form(FN_ROW_BUILD, 0x6F299E4F, "cmp ebx,[esi+0x3f0]", "标准支 行号 vs [核+0x3f0]★")
pin_form(FN_ROW_BUILD, 0x6F299E57, "mov eax,[esi+0x3f4]", "标准支 eax=[核+0x3f4]★")
pin_form(FN_ROW_BUILD, 0x6F299E5D, "cmp[eax+ecx+2],2", "标准支 byte[基+9·行+2]==2 槽状态门★")
pin_form(FN_ROW_BUILD, 0x6F299E62, "je0x6f299e66", "==2→可见保持")
pin_form(FN_ROW_BUILD, 0x6F299E64, "xor edx,edx", "→不可见")
pin_form(FN_ROW_BUILD, 0x6F299E79, "je0x6f299eff", "不可见→隐藏支（0x6f299eff）")
pin_form(FN_ROW_BUILD, 0x6F299E7F, "call[eax+0xd4]", "可见→槽53 显示站")
pin_form(FN_ROW_BUILD, 0x6F299F0C, "add ecx,9", "标准支 行步进 add ecx,9★")
pin_form(FN_ROW_BUILD, 0x6F299F1B, "jb0x6f299e46", "标准支 行环回")
# 模式选择
ck(rel(0x6F29998B) == FN_MODE_GET, "模式选择 call FUN_6f282ad0")
pin("6f282ad0", "0fb6412883e001c3", "FUN_6f282ad0=movzx eax,[GS+0x28];and 1（GS+0x28 位0）")
ck(rel(0x6F2999E1) == 0x6F286B80 and rel(0x6F2999E8) == FN_GATE, "序段门链 FUN_6f286b80→FUN_6f30e890")
ck(rel(0x6F299A1B) == 0x6F282140, "序段 玩家记录装载体 FUN_6f282140")
pin("6f287280", "8d4118c3", "FUN_6f287280=lea eax,[ecx+0x18]（GS+0x18 带）")
pin("6f282df0", "8b411cc3", "FUN_6f282df0=mov eax,[ecx+0x1c]（[GS+0x1c] 带记录数）")

# ---------------------------------------------------------------- S6 GS 镜像带互证＋NONE 极性
emit("== S6 GS 槽记录镜像带＋会话活性门两支 ==")
pin_form(FN_REQ_TEAM, 0x6F28669A, "mov ecx,[esi+0x2c]", "申请体读 [GS+0x2c] 本地序号")
ck(rel(0x6F28669D) == FN_GATE, "申请体重查活性门")
pin_form(FN_REQ_TEAM, 0x6F2866FC, "lea eax,[edi+edi*8]", "GS 镜像记录 slot*8")
pin_form(FN_REQ_TEAM, 0x6F2866FF, "add eax,[esi+0x20]", "GS 镜像记录基=[GS+0x20]（带+8 同构）★")
pin_form(FN_REQ_TEAM, 0x6F286705, "cmp[eax+2],2", "镜像 byte+2==2 占位判★")
pin_form(FN_REQ_TEAM, 0x6F28670B, "cmp[eax+3],0", "镜像 byte+3 电脑旗判★")
pin_form(FN_REQ_TEAM, 0x6F28671A, "movzx eax,[eax+4]", "镜像 team=byte+4★")
ck(rel(0x6F286723) == FN_MODE_GET, "镜像支再查模式 FUN_6f282ad0")
pin_form(FN_REQ_TEAM, 0x6F286785, "call[eax+0x10]", "正常支 GS slot4 fire")
# 清槽支
pin_form(FN_CLEAR_SLOT, 0x6F286A57, "mov[ebp-0x28],0x6f97548c", "清槽事件 vt=0x6f97548c")
pin_form(FN_CLEAR_SLOT, 0x6F286A3C, "mov[ebp-0x20],0xb0011", "清槽事件 +8=0xb0011")
pin_form(FN_CLEAR_SLOT, 0x6F286A4A, "mov[ebp-0x18],2", "清槽事件 +0x10=2")
pin_form(FN_CLEAR_SLOT, 0x6F286A51, "mov[ebp-0x14],0x11", "清槽事件 word+0x14=0x11")
pin_form(FN_CLEAR_SLOT, 0x6F286A5E, "push[ecx+0x2c]", "清槽 push [GS+0x2c]")
pin_form(FN_CLEAR_SLOT, 0x6F286A67, "mov cl,0xfe", "清槽 type=0xfe")
pin_form(FN_CLEAR_SLOT, 0x6F286A70, "mov[ebp-0x10],al", "清槽事件 slot 字节=arg1")
ck(rel(0x6F286A73) == 0x6F27E5E0, "清槽 call FUN_6f27e5e0")

# ---------------------------------------------------------------- S7 RTTI 族与异类判读
emit("== S7 RTTI 族（异类异位判定） ==")
ck(rtti_name(COL_GAMEWAR3) == TD_GAMEWAR3_STR, "COL 0x6fa7511c=CGameWar3")
_td_map = u32(0x6FA75168 + 0xC)
ck(rb(_td_map + 8, len(TD_MAPSETUP_STR)) == TD_MAPSETUP_STR, "COL 0x6fa75168=CMapSetupWar3")
_td_h = u32(0x6FA755C0 + 0xC)
ck(rb(_td_h + 8, len(TD_HASHTABLE_STR)) == TD_HASHTABLE_STR, "COL 0x6fa755c0=TSHashTable<IdReg>")
ck(u32(VT_CORE + 0x10) == 0x6F1BF1F0 and u32(VT_CORE + 0x14) == 0x6F1C32C0, "核心 slot4/slot5 锚")
# CGameWar3 的 +0x3f0 三元组（字符串数组）与核心异位：其 save/load 对在 vtable 0x6f965d58 slot4/5
ck(u32(0x6F965D58 + 0x10) == 0x6F1CAA20 and u32(0x6F965D58 + 0x14) == 0x6F1C58B0,
   "CGameWar3 vtable slot4/5=save/load 对（0x6f1caa20/0x6f1c58b0）")
ck(u32(0x6F965D54) == COL_GAMEWAR3, "CGameWar3 vftable-4=COL")

# ---------------------------------------------------------------- S8 普查（结构性负结论）
emit("== S8 普查：核心 getter 全调用方／槽写站负结论 ==")
want_callers = sorted([0x6F2830BE, 0x6F283655, 0x6F284961, 0x6F2858CB, 0x6F29997C,
                       0x6F2D482F, 0x6F2D48B4, 0x6F2D64FE, 0x6F2D657D, 0x6F2D699D])
got_callers = sorted(e8_callers(FN_CORE_GET))
ck(got_callers == want_callers, f"核心 getter E8 调用方恰 10 站 got={[hex(x) for x in got_callers]}")
ck(sorted(moffs_sites(CORE_SLOT)) == [0x6F282153, 0x6F2821F0],
   "moffs 读槽恰 2 站（FUN_6f282140/getter）")
ck(sorted(stores_imm(CORE_SLOT) + stores_reg(CORE_SLOT)) == [0x6F2816C1, 0x6F2871CC],
   "写槽恰 2 站（销毁清零/工厂换装）")
# disp32 +0x3f4 写站普查（mod=10 解码形）：核心可达域（getter 调用方段 0x6f28/0x6f29/0x6f2d）内零写站
wr = []
pat = struct.pack("<i", 0x3F4)
i = 0
while True:
    i = traw.find(pat, i)
    if i < 0:
        break
    if i >= 1 and (traw[i - 1] & 0xC0) == 0x80:
        for back in (1, 2):
            s = i - back
            ins = next(iter(md.disasm(traw[s: s + 16], TVA + s)), None)
            if ins is not None and ins.address == TVA + s and ins.address + ins.size >= TVA + i + 4:
                f_ = form(ins)
                if f_.startswith("mov") and "," in f_ and f_.split(",")[0].endswith("+0x3f4]"):
                    wr.append(ins.address)
                break
    i += 1
core_zone_wr = [a for a in wr if any(lo <= a < hi for lo, hi in
                                     ((0x6F280000, 0x6F2A0000), (0x6F2D0000, 0x6F2E0000)))]
ck(core_zone_wr == [], f"核心可达段 disp32+0x3f4 写站零命中 got={[hex(x) for x in core_zone_wr]}")
# disp32 +0x3ec/+0x3f0 核心域读站
hits_3ec = [0x6F22FF80]
i = 0
cnt_lea_3ec = 0
while True:
    i = traw.find(pat_ := struct.pack("<I", 0x3EC), i)
    if i < 0:
        break
    if i >= 1 and (traw[i - 1] & 0xC0) == 0x80 and TVA + i - 1 == 0x6F22FF81:
        cnt_lea_3ec += 1
    i += 1
ck(cnt_lea_3ec == 1, "lea [edi+0x3ec] 站字节核（全镜像恰 1 处该形）")

# ---------------------------------------------------------------- 汇总
emit("")
emit(f"PASS {ok} / FAIL {bad}")
summary_text = "\n".join(lines) + "\n"
digest = hashlib.sha256(summary_text.encode("utf-8")).hexdigest()
emit(f"sha256 {digest}")

mode = "--write" if "--write" in sys.argv else ("--check" if "--check" in sys.argv else "--write")
if mode == "--write":
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary_text)
    print(f"WRITE {SUMMARY} lines={len(lines)} PASS={ok} FAIL={bad}")
    print(f"sha256 {digest}")
else:
    old = open(SUMMARY, encoding="utf-8", newline="\n").read() if os.path.exists(SUMMARY) else ""
    same = old == summary_text
    print(f"CHECK same={same} PASS={ok} FAIL={bad}")
    if not same:
        print(f"sha256 new {digest}")
    sys.exit(0 if same and bad == 0 else 1)
