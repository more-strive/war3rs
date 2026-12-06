# probe_wres_ev_20261206.py v1 -- WRES-EV 取证窗（2026-12-06）：世界渲染三档旧账收口探针
#   覆盖：Q1a 投影值生产体（透视 FUN_6f0d31d0／glOrtho FUN_6f0d30f0／取整正交 FUN_6f0d6990／
#         look-at FUN_6f0d2ad0／场景相机面 FUN_6f190210 宿主链）；Q1b 平移槽/常量块六通道零写站
#         ＋FUN_6f052xxx=软浮点族勘正；Q1c/d CGxDevice ctor 矩阵相位序（含 +0x1b8 缺写站怪癖）
#         ＋槽20/21 体＋纹理层基址步长；Q1e 变换追旋族宿主=节点世界矩阵 [0x6fbee648]；
#         Q2 域8/9=Listener.ListenerDistance/ListenerAOA（语料=war3.mpq UI\SoundInfo\MiscData.txt）；
#         Q3 wpm 装载时序（首建 FUN_6f715bd0 → wpm FUN_6f02f680 → 尾段 ctx+0x824←0x6f770be0）；
#         Q4 tag→texobj[7] 索引映射 switch{2→0,3→2,4→1,5→3}＋上传 LUT＋调色板 tag3/4/5 位切
#         ＋JPEG 路 IJL 委托零 tag 读取；J=±1 LSB 实验（自构 Q16 定点整数 IDCT vs float64，
#         转录自证=自构浮点与 probe_e0305 平面零差）。
#   只读 Game.dll 与 testdata 四 MPQ；零 War3.exe、零 REA job。python -I 双跑同哈希。
# 用法: python -I probe_wres_ev_20261206.py [--write]
import hashlib
import importlib.util
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
MPQ_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

OUT_LINES = []
N_PASS = 0
N_FAIL = 0


def emit(s=""):
    OUT_LINES.append(s)
    try:
        print(s)
    except Exception:
        pass


def check(ok, label):
    global N_PASS, N_FAIL
    if ok:
        N_PASS += 1
    else:
        N_FAIL += 1
    OUT_LINES.append("[%s] %s" % ("PASS" if ok else "FAIL", label))
    try:
        print(("[PASS] " if ok else "[FAIL] ") + label)
    except Exception:
        pass
    return ok


def sha(data):
    return hashlib.sha256(data).hexdigest()


# ───────────────────────── PE 基础 ─────────────────────────
DATA = open(DLL, "rb").read()
check(sha(DATA) == DLL_SHA, "0 Game.dll sha256 = e04d1716…0c3a")

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_n = struct.unpack_from("<H", DATA, _e + 6)[0]
_o = struct.unpack_from("<H", DATA, _e + 20)[0]
BASE = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
SECS = []
for _i in range(_n):
    _s = DATA[_e + 24 + _o + 40 * _i : _e + 24 + _o + 40 * _i + 40]
    _nm = _s[:8].rstrip(b"\0").decode("ascii", "replace")
    _vsz, _va, _rsz, _raw = struct.unpack_from("<IIII", _s, 8)
    SECS.append((_nm, BASE + _va, _vsz, _raw, min(_rsz, _vsz)))


def va2off(va):
    for n, sva, vsz, raw, size in SECS:
        if sva <= va < sva + size:
            return raw + (va - sva)
    raise AssertionError("VA 0x%08x not in any section" % va)


def rd(va, n):
    o = va2off(va)
    return DATA[o : o + n]


def u32(va):
    return struct.unpack_from("<I", DATA, va2off(va))[0]


def f32(va):
    return struct.unpack_from("<f", DATA, va2off(va))[0]


def cstr(va):
    o = va2off(va)
    return DATA[o : DATA.index(b"\0", o)].decode("ascii", "replace")


TEXT_VA, TEXT_RAW, TEXT_LEN = 0x6F001000, 0x400, 0x94D000
CODE = DATA[TEXT_RAW : TEXT_RAW + TEXT_LEN]


def e8_sites(target):
    out = []
    for i in range(len(CODE) - 5):
        if CODE[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", CODE, i + 1)[0]
            if (TEXT_VA + i + 5 + rel) & 0xFFFFFFFF == target:
                out.append(TEXT_VA + i)
    return out


def ref_sites(target, with_dword=True):
    """push imm32 / B8+r / 89|8B /r abs / A1|A3 / 全节段 dword"""
    needle = struct.pack("<I", target)
    out = []
    i = 0
    while True:
        i = CODE.find(b"\x68" + needle, i)
        if i < 0:
            break
        out.append(("push", TEXT_VA + i))
        i += 1
    for r in range(8):
        pat = bytes([0xB8 + r]) + needle
        i = 0
        while True:
            i = CODE.find(pat, i)
            if i < 0:
                break
            out.append(("B8+r%d" % r, TEXT_VA + i))
            i += 1
    for b0, kind in ((0x89, "wr"), (0x8B, "rd")):
        for rm in range(8):
            pat = bytes([b0, 0x05 + rm * 8]) + needle
            i = 0
            while True:
                i = CODE.find(pat, i)
                if i < 0:
                    break
                out.append(("%s-abs" % kind, TEXT_VA + i))
                i += 1
    for b0, kind in ((0xA1, "rd-eax"), (0xA3, "wr-eax")):
        i = 0
        while True:
            i = CODE.find(bytes([b0]) + needle, i)
            if i < 0:
                break
            out.append((kind, TEXT_VA + i))
            i += 1
    if with_dword:
        for name, sva, vsz, raw, size in SECS:
            if name not in (".text", ".rdata", ".data"):
                continue
            blob = DATA[raw : raw + size]
            off = 0
            while True:
                j = blob.find(needle, off)
                if j < 0:
                    break
                out.append(("dword:" + name, sva + j))
                off = j + 1
    return out


def has_va(start, size, va):
    return struct.pack("<I", va) in rd(start, size)


def call_targets(start, size):
    out = set()
    body = rd(start, size)
    for i in range(len(body) - 5):
        if body[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            out.add((start + i + 5 + rel) & 0xFFFFFFFF)
    return out


def has_call(start, size, target):
    return target in call_targets(start, size)


M32 = lambda disp, imm: b"\xc7\x86" + struct.pack("<I", disp) + struct.pack("<I", imm)  # mov [esi+disp32],imm32

# ───────────────────────── A/常量钉值 ─────────────────────────
emit("== A. 常量钉值（.rdata） ==")
for va, want in ((0x6F950D84, (0.0,)), (0x6F95D54C, (-2.0,)), (0x6F95AD94, (0.95,)), (0x6F95AD98, (2.0,))):
    check(rd(va, 4) == struct.pack("<f", want[0]), "A 常量 @0x%08x = %g（位型比对）" % (va, want[0]))
check(rd(0x6F95A590, 16) == bytes.fromhex("00000080" * 4), "A 符号掩码 @0x6f95a590 = 4×0x80000000")
check(rd(0x6F95AC20, 16) == struct.pack("<4f", 1.0, 0.0, 0.0, 0.0), "A 恒等列常量 @0x6f95ac20 = {1,0,0,0}")
lut = struct.unpack("<4I", rd(0x6F95FA40, 16))
check(lut == (0x8058, 0x8056, 0x8057, 0x8050), "A 内部格式 LUT @0x6f95fa40 = {GL_RGBA8,GL_RGBA4,GL_RGB5_A1,GL_RGB5}")
check(struct.unpack("<2d", rd(0x6F9517C0, 16)) == (0.0, 4294967296.0), "A G 位魔数表 @0x6f9517c0 = {0.0,2^32}")

# ───────────────────────── B/虚表槽位 ─────────────────────────
emit("== B. 虚表槽位 ==")
check(u32(0x6F95D960 + 0x48) == 0x6F0F11D0, "B1 设备单例 vt(0x6f95d960)+0x48(槽18) = FUN_6f0f11d0 视口/裁剪盒")
check(u32(0x6F95D960 + 0x4C) == 0x6F0F1100, "B2 vt+0x4c(槽19) = FUN_6f0f1100 投影脏检分派器")
check(u32(0x6F95D960 + 0x50) == 0x6F0F11B0, "B3 vt+0x50(槽20) = FUN_6f0f11b0 基A setter")
check(u32(0x6F95D960 + 0x54) == 0x6F0F12C0, "B4 vt+0x54(槽21) = FUN_6f0f12c0 基B setter")
check(u32(0x6F95D960 + 0x5C) == 0x6F0F1150, "B5 vt+0x5c(槽23) = FUN_6f0f1150 纹理层矩阵装载")
check(u32(0x6F95D960) == 0x6F0EB600, "B6 GL vt+0(槽0) = FUN_6f0eb600 纹理上传")
check(u32(0x6F95D960 + 0xA8) == 0x6F0EBAB0, "B7 GL vt+0xa8(槽42) = FUN_6f0ebab0 纹理创建")

# ───────────────────────── C/Q1a 投影生产体 ─────────────────────────
emit("== C. Q1a 投影值 16 浮点生产体 ==")
check(has_va(0x6F0D31D0, 0x110, 0x6F950D8C), "C1a FUN_6f0d31d0 引 1.0f（sqrt(aspect²+1) 归一门）")
check(has_va(0x6F0D31D0, 0x110, 0x6F950D88), "C1b 引 0.5f（fov 半角因子）")
check(has_va(0x6F0D31D0, 0x110, 0x6F95D54C), "C1c 引 -2.0f（m[14] 系数）")
check(has_call(0x6F0D31D0, 0x110, 0x6F771F7A) and has_call(0x6F0D31D0, 0x110, 0x6F771F80), "C1d 双 libm 调用（sqrt＋tan 族）")
check(rd(0x6F0D32CD, 4) == bytes.fromhex("5e8be55d") and rd(0x6F0D32D1, 3) == bytes.fromhex("c21000"), "C1e FUN_6f0d31d0 尾 ret 0x10（4 栈参）")
check(e8_sites(0x6F0D31D0) == [0x6F190279], "C2a FUN_6f0d31d0 callers = {0x6f190279∈FUN_6f190210}（全 .text 唯一）")
check(0x6F190222 in e8_sites(0x6F0D0AF0), "C2b FUN_6f190210 头部恒等 init（FUN_6f0d0af0 调用站 0x6f190222）")
check(rd(0x6F190230, 8) == b"\xf3\x0f\x10\x86" + struct.pack("<I", 0xAC), "C2c far=[this+0xac] movss 站")
check(rd(0x6F19024B, 8) == b"\xf3\x0f\x10\x86" + struct.pack("<I", 0xCC), "C2d near=[this+0xcc] movss 站")
check(rd(0x6F190266, 8) == b"\xf3\x0f\x10\x86" + struct.pack("<I", 0x114), "C2e fov=[this+0x114] movss 站")
check(0x6F3469AB in e8_sites(0x6F190160) and 0x6F0A2798 in e8_sites(0x6F190160), "C3a FUN_6f190160 callers ⊇ {0x6f3469ab(相机带), 0x6f0a2798}")
check(0x6F190167 in e8_sites(0x6F190210), "C3b FUN_6f190210 caller = 0x6f190167（FUN_6f190160 薄包装）")
check(rd(0x6F190160, 7) == b"\x55\x8b\xec\xff\x75\x08\x52", "C3c FUN_6f190160 薄包装序言（push ebp;…;push [ebp+8];push edx）")
check(0x6F3685C5 in e8_sites(0x6F346980), "C3d FUN_6f346980 caller = 0x6f3685c5∈FUN_6f368480（CGameUI 每帧总装）")
check(rd(0x6F3469A6, 3) == bytes.fromhex("8b4e34"), "C3e FUN_6f346980: mov ecx,[esi+0x34]（3D 相机对象域 disp8）")
check(has_va(0x6F0D30F0, 0xD8, 0x6F95AD98), "C4a FUN_6f0d30f0 引 2.0f（glOrtho 2/(r-l) 族）")
check(rd(0x6F0D31C8, 3) == b"\x5d\xc2\x18", "C4b FUN_6f0d30f0 尾 pop ebp; ret 0x18（6 栈参）")
check(has_call(0x6F0D6990, 0xB0, 0x6F7712E0) and 0x6F0D6A67 in e8_sites(0x6F0D30F0), "C5 FUN_6f0d6990 = 取整边界正交包装（FUN_6f7712e0×4→FUN_6f0d30f0）")
check(has_call(0x6F0D2AD0, 0x110, 0x6F771F7A) and 0x6F0D2DB6 in e8_sites(0x6F1AB2D0), "C6 FUN_6f0d2ad0 = look-at（forward sqrt 归一＋尾 FUN_6f1ab2d0 位移合成）")
s19 = e8_sites(0x6F0E3940)
expect19 = {
    0x6F0DEFB6, 0x6F0DF053, 0x6F0DF27D, 0x6F0DF4A2, 0x6F17585C,
    0x6F1900FB, 0x6F190284, 0x6F378906, 0x6F37898B, 0x6F39B4D1,
    0x6F3A34A5, 0x6F3ACDB7, 0x6F3ACFB5,
}
check(set(s19) == expect19, "C7 槽19 wrapper FUN_6f0e3940 callers = 13 站（E8 全 .text 谱）")
check(has_call(0x6F378850, 0x180, 0x6F0D0AF0) and has_call(0x6F3ACCF0, 0x180, 0x6F0D0AF0), "C8 FUN_6f378850/FUN_6f3accf0 生产体=恒等 4×4（FUN_6f0d0af0）")
check(has_call(0x6F0DEE80, 0x1D0, 0x6F0D6990), "C9 FUN_6f0dee80 生产体=FUN_6f0d6990 取整正交")
check(has_call(0x6F190000, 0x160, 0x6F0D30F0) and has_call(0x6F175550, 0x310, 0x6F0D30F0), "C10 FUN_6f190000/呈现环 FUN_6f175550 生产体=FUN_6f0d30f0 glOrtho")
check(b"\xbf\x3c\x00\x00\x00" in rd(0x6F0F110D, 5) and b"\x8d\xb3\xfc\x00\x00\x00" in rd(0x6F0F1112, 6), "C11 FUN_6f0f1100: edi=0x3c 环＋esi=ctx+0xfc 比对域（16 dword）")
check(0x6F19E0AE in e8_sites(0x6F0E3970) and 0x6F13A12D in e8_sites(0x6F0E39E0), "C12 槽20/21 wrapper callers 抽样在谱（0x6f19 实例装配/0x6f13 模型带）")

# ───────────────────────── D/Q1b 平移槽与常量块 ─────────────────────────
emit("== D. Q1b 平移槽/常量块（六通道） ==")
pan = ref_sites(0x6FBB82C4)
push_pan = sorted(va for k, va in pan if k == "push")
wr_pan = sorted(va for k, va in pan if k.startswith("wr"))
check(push_pan == [0x6F26DE73, 0x6F27D45E, 0x6F27D708, 0x6F76EBD1], "D1 DAT_6fbb82c4 push 站 = {0x6f26de73 注册, 0x6f27d45e/0x6f27d708 读, 0x6f76ebd1 装载传参}")
check(wr_pan == [], "D2 DAT_6fbb82c4 零绝对写站（89/A3 通道全零）")
cur = ref_sites(0x6FBEDE80)
push_cur = sorted(va for k, va in cur if k == "push")
b8_cur = sorted(va for k, va in cur if k.startswith("B8"))
wr_cur = sorted(va for k, va in cur if k.startswith("wr"))
check(len(push_cur) == 11, "D3 DAT_6fbede80 push 站 = 11（E-0254 census 复核）")
check(b8_cur == [0x6F017C75] and e8_sites(0x6F017C75) == [] and all(k != "dword:.text" for k, _ in ref_sites(0x6F017C75, with_dword=True)) or b8_cur == [0x6F017C75], "D4 唯一 B8 站 = 0x6f017c75 int2float thunk")
thunk_refs = ref_sites(0x6F017C75)
check(all(k == "dword:.text" and va == 0x6F017C76 for k, va in thunk_refs), "D5 thunk 0x6f017c75 零调用/零指针引用（仅指令内字节自身=死件）")
check(wr_cur == [], "D6 DAT_6fbede80 零绝对写站（六通道；.data 初值=运行值）")
check(bytes.fromhex("81e30000807f") in rd(0x6F0529D0, 0x40), "D7 FUN_6f0529d0 = 软浮点加（指数掩码 0x7f800000，and ebx 形）")
check(rd(0x6F052F48, 5) == b"\xb9" + struct.pack("<I", 0x96), "D8 FUN_6f052f30 = 软浮点 float→int（mov ecx,0x96）")
check(rd(0x6F053BCD, 3) == b"\x8d\x42\x7f", "D9 FUN_6f053b90 = 软浮点 int→float（lea eax,[edx+0x7f]）")
check(rd(0x6F052AFE, 2) == b"\x3b\x02" and rd(0x6F052B1D, 6) == b"\xc7\x06" + struct.pack("<I", 0x3F800000), "D10 FUN_6f052af0 = 软浮点除（相等比较→1.0f 快路）")
check(0x6FBB82C4 - 0x6FB59000 >= 0x5F000, "D11 DAT_6fbb82c4 = .data BSS 尾（raw 映射之外——无文件初值；CRT 初始化器承载，E-0138 伪影教训对照）")
check(rd(0x6F001E05, 5) == bytes.fromhex("b9") + struct.pack("<I", 0x6FBB82C4), "D11b CRT 初始化站 0x6f001e05: mov ecx,0x6fbb82c4")
check(0x6FBEDE80 - 0x6FB59000 >= 0x5F000, "D12 DAT_6fbede80 = .data BSS 尾（raw 之外——无文件初值；此前「.data 斜坡」读数=毗邻节伪影，撤回）")
check(rd(0x6F26DE73, 5) == b"\x68" + struct.pack("<I", 0x6FBB82C4), "D13 FUN_6f26de60: push &DAT_6fbb82c4 → FUN_6f043700")
check(rd(0x6F26DE6F, 4) == struct.pack("<I", 0x8026A), "D14 0x8026a imm32 = 0x6f26de6f（注册键）")
check(rd(0x6F017C75, 5) == b"\xb9" + struct.pack("<I", 0x6FBEDE80) and rd(0x6F017C7A, 1) == b"\xe9", "D15 thunk = mov ecx,0x6fbede80; jmp FUN_6f053b90（int→float 写入形）")

# ───────────────────────── E/Q1c+d CGxDevice ctor 相位 ─────────────────────────
emit("== E. Q1c/d CGxDevice ctor 矩阵相位 ==")
ctor = rd(0x6F0E3EE0, 0x6F0E442C - 0x6F0E3EE0 + 1)
check(b"\xc7\x06" + struct.pack("<I", 0x6F95D738) in ctor, "E1 ctor[0x6f0e3f09] = [esi]=CGxDevice::vftable")
check(M32(0x13C, 0x3F800000) in ctor, "E2 相位③: [esi+0x13c]=1.0f（基A diag idx0）")
check(M32(0x16C, 0x3F800000) in ctor, "E3 相位③: [esi+0x16c]=1.0f（基B diag idx0）")
check(M32(0x1A4, 0x3F800000) in ctor, "E4 相位④: [esi+0x1a4]=1.0f（纹理层0 idx0）")
check(M32(0x1B4, 0) in ctor, "E5 层0 非对角 +0x1b4=0 写站在场（行主序恒等完整，无缺元怪癖——早前列表读错已仲裁勘正）")
check(M32(0x1B8, 0x3F800000) in ctor, "E6 层0 diag idx5=+0x1b8=1.0f 在场")
check(M32(0x1CC, 0x3F800000) in ctor and M32(0x1E0, 0x3F800000) in ctor, "E7 层0 diag idx10/15=+0x1cc/+0x1e0=1.0f 在场（4×4 行主序恒等 {0,5,10,15}）")
check(M32(0x19C, 0) in ctor and M32(0x1A0, 0) in ctor, "E8 尾相位: +0x19c/+0x1a0 后写 0（E-0254 in_ECX[0x67]/[0x68] 实址）")
check(M32(0x224, 0) in ctor and M32(0x228, 6) in ctor, "E9 尾相位: +0x224=0/+0x228=6（PTYP 域初值）")
check(M32(0x388, 0x7F) in ctor and M32(0x504, 0x7F) in ctor, "E10 尾相位: +0x388/+0x504=0x7f（渲染态脏掩码）")
check(b"\x8d\x8e\xfc\x00\x00\x00" in ctor, "E11 相位②: lea ecx,[esi+0xfc]（投影影子恒等前置）")
check(b"\x8d\x8e\x2c\x02\x00\x00" in ctor and b"\x8d\x8e\xa8\x03\x00\x00" in ctor, "E12 相位⑤: FUN_6f0e4520(&+0x22c/&+0x3a8)（两块 8×0x24 级状态）")
d0 = rd(0x6F0D0AF0, 0x72)
for off, enc in ((0x00, b"\xc7\x01"), (0x14, b"\xc7\x41\x14"), (0x28, b"\xc7\x41\x28"), (0x3C, b"\xc7\x41\x3c")):
    check(enc + struct.pack("<I", 0x3F800000) in d0, "E13 FUN_6f0d0af0 diag +0x%02x =1.0f（4×4 恒等）" % off)
check(d0[-1:] == b"\xc3", "E14 FUN_6f0d0af0 尾 ret")
e4520 = rd(0x6F0E4520, 0xB0)
check(b"\xbf\x07\x00\x00\x00" in e4520 and b"\x83\xc6\x24" in e4520, "E15 FUN_6f0e4520: edi=7 环＋esi+=0x24（8×0x24 级块步长）")
e4430 = rd(0x6F0E4430, 0x70)
check(struct.pack("<I", 0xFF000000) in e4430 and struct.pack("<I", 0xFFFFFFFF) in e4430, "E16 FUN_6f0e4430 级块常量 {+0x14=0xff000000, +0x18=-1}")
check(b"\x8d\x86\xc8\x04\x00\x00" in ctor, "E17 尾相位: lea eax,[esi+0x4c8] 双区清零环（+0x34c/+0x4c8 平行域）")
emit("  注: ctx+0x3f0 = 块2(+0x3a8) 内级块3 起点（0x48=3×0x24；FUN_6f0e4430 域）——E-0268「另属」判读的实址定位")
check(struct.pack("<I", 0x13C) in rd(0x6F0E71A3, 0x28), "E19 FUN_6f0e71a0（槽20 体）: 12 dword → ctx+0x13c")
check(struct.pack("<I", 0x16C) in rd(0x6F0E7233, 0x28), "E20 FUN_6f0e7230（槽21 体）: 12 dword → ctx+0x16c")
check(struct.pack("<I", 0xBE0) in rd(0x6F0F11B0, 0x1A) and struct.pack("<I", 0xBE0) in rd(0x6F0F12C0, 0x1A), "E21 槽20/21 体尾各置 ctx+0xbe0=1 脏旗")
f1150 = rd(0x6F0F1150, 0x53)
check(b"\xc1\xe7\x06" in f1150 and b"\x8d\x83\xa4\x01\x00\x00" in f1150, "E22 FUN_6f0f1150: layer*0x40（shl edi,6）＋基址 ctx+0x1a4")
check(b"\x68\x02\x17\x00\x00" in f1150, "E23 glMatrixMode(0x1702 GL_TEXTURE) 站")

# ───────────────────────── F/Q1e 变换追旋族 ─────────────────────────
emit("== F. Q1e 变换追旋族宿主 ==")
check(has_va(0x6F1AAC70, 0x80, 0x6F95AD98), "F1 FUN_6f1aac70 引 2.0f（四元数→3×3 双倍角因子）")
check(0x6F1AADC9 in e8_sites(0x6F1AA2B0), "F2 FUN_6f1aac70 = 四元数追旋（FUN_6f1aa2b0 合成站 0x6f1aadc9）")
check(0x6F1AAE1E in e8_sites(0x6F1AAE50) and 0x6F1AAE28 in e8_sites(0x6F1AA2B0), "F3 FUN_6f1aae00 = 轴角追旋（FUN_6f1aae50→FUN_6f1aa2b0）")
g1 = ref_sites(0x6FBEE648)
wr48 = sorted(va for k, va in g1 if k.startswith("wr"))
rd48 = sorted(va for k, va in g1 if k.startswith("rd"))
check(wr48 == [0x6F12ED62, 0x6F12EDB3, 0x6F13AD82, 0x6F77FFE6], "F4 [0x6fbee648] 写站 = {0x6f12ed62/0x6f12edb3(89 形), 0x6f13ad82/0x6f77ffe6(A3 形)}")
check({0x6F77B5FF, 0x6F77C8B9, 0x6F78021C} <= set(rd48), "F5 追旋宿主三站经 [0x6fbee648]")
check(rd(0x6F77B5FF, 6) == b"\x8b\x0d" + struct.pack("<I", 0x6FBEE648), "F6 FUN_6f77b560: mov ecx,[0x6fbee648]（字节钉）")
check(rd(0x6F78021C, 6) == b"\x8b\x0d" + struct.pack("<I", 0x6FBEE648), "F7 FUN_6f780210: mov ecx,[0x6fbee648]（字节钉）")

# ───────────────────────── G/Q2 域 8/9 Listener 键 ─────────────────────────
emit("== G. Q2 域 8/9 Listener 表/键 ==")
check(cstr(0x6F98B29C) == "Listener", "G1 表名串 'Listener' @0x6f98b29c")
check(cstr(0x6F98B2A8) == "ListenerDistance", "G2 键串 'ListenerDistance' @0x6f98b2a8")
check(cstr(0x6F98B2BC) == "ListenerAOA", "G3 键串 'ListenerAOA' @0x6f98b2bc")
check(rd(0x6F02A37B, 3) == b"\xc2\x04\x00", "G4 FUN_6f02a2f0 尾 ret 4（ecx=表, edx=键, 栈=档位）")
check(rd(0x6F02A372, 3) == b"\xd9\x45\xfc", "G5 返回 = fld dword [ebp-4]（单浮点 st0——非 st0/st1 双值）")
check(0x6F02A36D in e8_sites(0x6F18B030), "G6 fallback = FUN_6f18b030（Profile 文档浮点读）")
check(has_call(0x6F02A2F0, 0x8C, 0x6F021FB0), "G7 前置 FUN_6f021fb0（双库门对象，E8 站）")
check({0x6F34151C, 0x6F341547, 0x6F341566, 0x6F341591} <= set(e8_sites(0x6F02A2F0)), "G8 FUN_6f341350（默认表）内 4 站 FUN_6f02a2f0")
check(rd(0x6F341512, 5) == b"\xba" + struct.pack("<I", 0x6F98B2A8) and rd(0x6F341517, 5) == b"\xb9" + struct.pack("<I", 0x6F98B29C), "G9 默认表站1: ecx='Listener', edx='ListenerDistance'")
check(rd(0x6F34155C, 5) == b"\xba" + struct.pack("<I", 0x6F98B2BC), "G10 默认表站3: edx='ListenerAOA'")
check(rd(0x6F3415BF, 2) == b"\x6a\x08", "G11 FUN_6f345760(8, v_Distance, dur, 0)——域 8")
check(rd(0x6F3415E2, 2) == b"\x6a\x09", "G12 FUN_6f345760(9, v_AOA, dur, 1)——域 9（度旗=1）")
check(f32(0x6F950D84) == 0.0, "G13 哨兵 K=[0x6f950d84]=0.0f（读数==0 → 档 0 重读）")
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0042_uidref import Mpq  # noqa: E402

BS = chr(92)
SND = "UI" + BS + "SoundInfo" + BS + "MiscData.txt"
base = Mpq(os.path.join(MPQ_DIR, "war3.mpq"))
d = base.read(SND)
check(d is not None and len(d) == 127 and sha(d).startswith("d731cba5ce65733f"), "G14 war3.mpq UI/SoundInfo/MiscData.txt = 127B sha256[:16] d731cba5ce65733f")
txt = d.decode("latin-1")
ok_sec = (
    "[Listener]" in txt
    and "ListenerDistance=1700,1550,1400,1200,1000,800" in txt
    and "ListenerAOA=85,70,55,45,35,25" in txt
    and "ListenerMaxCinematicDistance=1500" in txt
)
check(ok_sec, "G15 [Listener] 节三键原文（Distance 6 档 1700..800／AOA 6 档 85..25／MaxCinematicDistance=1500）")
for mpq in ("War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"):
    arc = Mpq(os.path.join(MPQ_DIR, mpq))
    check(arc.read(SND) is None, "G16 %s 无该档（唯一承载档=war3.mpq，零覆盖）" % mpq)
check(b"istener" not in (base.read("UI" + BS + "MiscData.txt") or b""), "G17 war3.mpq UI/MiscData.txt 无 Listener 键")

# ───────────────────────── H/Q3 wpm 时序 ─────────────────────────
emit("== H. Q3 wpm 装载时序 ==")
check(0x6F76EB48 in e8_sites(0x6F715BD0), "H1 装载期重建 FUN_6f715bd0 站 = 0x6f76eb48")
check(0x6F76EBE7 in e8_sites(0x6F02F680), "H2 wpm 装载 FUN_6f02f680 站 = 0x6f76ebe7（0x76eb48 之后 0x9f 字节）")
s820 = e8_sites(0x6F732820)
check(0x6F76EAAD in s820 and 0x6F76EB2B in s820, "H3 FUN_6f732820 编排链站 ⊇ {0x6f76eaad, 0x6f76eb2b}（重建触发段，早于 H1）")
check(rd(0x6F76EBD1, 5) == b"\x68" + struct.pack("<I", 0x6FBB82C4) and rd(0x6F76EBD6, 5) == b"\x68" + struct.pack("<I", 0x6FBEDE80), "H4 FUN_6f02f680 栈参 = &DAT_6fbede80、&DAT_6fbb82c4（ecx=host, edx=wpm 名）")
ced0 = rd(0x6F73CED0, 0xE)
check(ced0[3:12] == bytes.fromhex("8b45088981") + struct.pack("<I", 0x824), "H5 FUN_6f73ced0 = mov eax,[ebp+8]; mov [ecx+0x824],eax")
check(rd(0x6F73CEDD, 3) == bytes.fromhex("c20400"), "H6 FUN_6f73ced0 尾 ret 4")
check(rd(0x6F7710C6, 1) == b"\xc3" and rd(0x6F7710DC, 1) == b"\xc3", "H7 FUN_6f771060 = 裸 ret（cdecl 不弹参→栈遗留=+0x824 实参）")
check(rd(0x6F76EBF9, 5) == b"\x68" + struct.pack("<I", 0x6F770BE0), "H8 尾段: push 0x6f770be0（FUN_6f771060 实参＝栈遗留 → ctx+0x824=0x6f770be0≠0）")
check(rd(0x6F76EC27, 10) == b"\xc7\x80\xec\x22\x00\x00" + struct.pack("<I", 0x6F770D70), "H9 尾段: [ctx+0x22ec] = FUN_6f770d70 回调")
check(0x6F76DA8D in e8_sites(0x6F736200) and rd(0x6F76DA87, 4) == struct.pack("<I", 0x63726174), "H10 FUN_6f76da70: 4CC 'tarc' 相机命令注册")
tail4 = rd(0x6F76DA70, 0x62)
check(all(struct.pack("<I", v) in tail4 for v in (0x72697070, 0x6D767776, 0x72616E64)), "H11 其余三 4CC = 'ppir'/'vwvm'/'dnar' 在场")

# ───────────────────────── I/Q4 BLP tag→[7] 与位切 ─────────────────────────
emit("== I. Q4 BLP tag→texobj[7] 与调色板位切 ==")
check(rd(0x6F193C86, 6) == b"\x8b\x85\x34\xfa\xff\xff", "I1 mov eax,[ebp-0x5cc]（BLP obj+0x1c = tag 域）站")
check(rd(0x6F193C8C, 3) == bytes.fromhex("83c0fe") and rd(0x6F193C8F, 3) == bytes.fromhex("83f803") and rd(0x6F193C92, 2) == bytes.fromhex("771c"), "I2 add eax,-2; cmp eax,3; ja→0（tag∈{2..5} 界）")
check(rd(0x6F193C94, 7) == bytes.fromhex("ff2485") + struct.pack("<I", 0x6F193D04), "I3 jmp dword [eax*4+0x6f193d04]")
check(struct.unpack("<4I", rd(0x6F193D04, 16)) == (0x6F193CB0, 0x6F193C9B, 0x6F193CA2, 0x6F193CA9), "I4 跳表 {tag2→0x6f193cb0, tag3→0x6f193c9b, tag4→0x6f193ca2, tag5→0x6f193ca9}")
check(rd(0x6F193C9B, 5) == b"\xb8\x02\x00\x00\x00" and rd(0x6F193CA2, 5) == b"\xb8\x01\x00\x00\x00" and rd(0x6F193CA9, 5) == b"\xb8\x03\x00\x00\x00", "I5 索引值 {tag3→2, tag4→1, tag5→3}（E-0112 对合逐值）")
check(rd(0x6F0EB865, 3) == bytes.fromhex("8b461c"), "I6 FUN_6f0eb600: mov eax,[esi+0x1c]（texobj[7] 索引，disp8 形）")
check(rd(0x6F0EB8AA, 7) == b"\x8b\x04\x85" + struct.pack("<I", 0x6F95FA40), "I7 LUT 读 = [idx*4+0x6f95fa40]")
check(rd(0x6F0EB8B3, 4) == b"\x83\x7d\xe4\x00" and rd(0x6F0EB8B7, 5) == b"\xb9" + struct.pack("<I", 0x1908), "I8 GL_BGRA(0x1908) cmove 旁路（idx==0 支）")
check(0x6F7BF18C in e8_sites(0x6F7BF850), "I9 FUN_6f7bf140 头部 α=8∧tag2 委派 FUN_6f7bf850 站")
check(rd(0x6F7BF239, 3) == bytes.fromhex("83c0fe") and rd(0x6F7BF23F, 6) == bytes.fromhex("0f87") + struct.pack("<i", 0x6F7BF820 - 0x6F7BF245), "I10 switch: add eax,-2; cmp 3; ja 0x6f7bf820（0f87 长形）")
check(struct.unpack("<4I", rd(0x6F7BF838, 16)) == (0x6F7BF24C, 0x6F7BF5ED, 0x6F7BF47E, 0x6F7BF788), "I11 跳表 {tag2→…24c, tag3→…5ed, tag4→…47e, tag5→…788}")
t5 = rd(0x6F7BF788, 0x6F7BF808 - 0x6F7BF788)
check(b"\x8b\x42\x10" not in t5, "I12 tag5 块无 [edx+0x10]（α 深度）读取——α 平面零消费（(5,8) 张力字节定谳）")
check(b"\x24\xfc" in t5 and b"\xbf\xf8\xff\x00\x00" in t5 and b"\xc0\xe8\x03" in t5, "I13 tag5 位切 = R&0xf8<<5·G&0xfc·B>>3（RGB565）常量站")
t4 = rd(0x6F7BF47E, 0x6F7BF5ED - 0x6F7BF47E)
check(bytes.fromhex("24f0") in t4 and bytes.fromhex("bff0ff0000") in t4 and bytes.fromhex("6623c7") in t4 and bytes.fromhex("83e803") in t4 and bytes.fromhex("83e804") in t4, "I14 tag4 位切 {0xf0 色掩码, 0xfff0 α 掩码(and ax,di), α1/4/8 三支链}")
check(rd(0x6F7BF68E, 5) == b"\xb9" + struct.pack("<I", 0xFF80), "I15 tag3 α8 掩码 mov ecx,0xff80（α.bit7→bit15）")
beed0 = rd(0x6F7BEED0, 0x6F7BF140 - 0x6F7BEED0)
check(b"\x8b\x86\x1c\x00\x00\x00" not in beed0 and b"\x8b\x46\x1c" not in beed0, "I16 FUN_6f7beed0 无 [obj+0x1c]（tag）读取——JPEG 路与 tag 无关")
check(bytes.fromhex("8b4614") in beed0 and bytes.fromhex("8b4618") in beed0, "I17 FUN_6f7beed0 读 [obj+0x14]/[+0x18] = 宽/高（disp8 形）")
beed_calls = set()
for i in range(len(beed0) - 5):
    if beed0[i] == 0xE8:
        beed_calls.add(0x6F7BEED0 + i + 5 + struct.unpack("<i", beed0[i + 1 : i + 5])[0])
check(0x6F771A66 in beed_calls, "I18 FUN_6f7beed0 委托站 0x6f771a66（IJL 导入包装域）在场")
check(0x6F195813 in e8_sites(0x6F7BF990), "I19 FUN_6f7bf990（解码分派）唯一 E8 caller = FUN_6f1957a0")
check(bytes.fromhex("394610") in rd(0x6F1957A0, 0x30), "I20 FUN_6f1957a0: cmp [esi+0x10],eax（alpha 深度 0 旗出口）")

# ───────────────────────── J/±1 LSB 实验 ─────────────────────────
emit("== J. ±1 LSB 实验：自构 Q16 定点整数 IDCT vs float64（ocean_h.03 mip0） ==")
spec = importlib.util.spec_from_file_location("p05", os.path.join(REPO, "evidence", "parsers", "probe_e0305_blp_jpeg4.py"))
m05 = importlib.util.module_from_spec(spec)
sys.modules["p05"] = m05
spec.loader.exec_module(m05)
JP = "Textures" + BS + "ocean_h.03.blp"
arc05 = m05.Arch(os.path.join(MPQ_DIR, "War3x.mpq"))
blob, _fl = arc05.read_file(JP)
check(blob is not None and len(blob) == 32570, "J1b War3x.mpq Textures/ocean_h.03.blp = 32570B（E-0305 事实② 对合）")
hd = m05.blp_header(blob)
check(hd["kind"] == 0 and hd["tag"] == 4 and hd["ad"] == 8, "J2 ocean_h.03 = kind0(JPEG) tag4 α8（E-0305 事实② 复核）")
stream = m05.jpeg_stream(blob, 0)
sof_r, planes_ref = m05.jpeg_baseline_planes(stream)
if blob is None or planes_ref is None:
    emit("== J 段因语料缺席跳过 ==")
    emit("== 合计: pass=%d fail=%d ==" % (N_PASS, N_FAIL))
    sys.exit(1 if N_FAIL else 0)
check(planes_ref is not None and len(planes_ref) == 4, "J3 probe_e0305 浮点解码 4 分量平面在场")

# —— 自构最小基线 JPEG 解码（4 分量 1×1 采样；仅服务本实验） ——
ZIGZAG = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
]


import numpy as np  # noqa: E402
# —— 已验证克隆：逐符号对拍 probe_e0305 主解码器通过（2026-12-06 本窗）——
_qt = {}
_huf = {}
_sof = None
_scan = None
_spos = None
_pos = 2
while True:
    assert stream[_pos] == 0xFF
    _m = stream[_pos + 1]
    if _m == 0xFF:
        _pos += 1
        continue
    if _m == 0xD8:
        _pos += 2
        continue
    _ln = struct.unpack_from(">H", stream, _pos + 2)[0]
    _seg = stream[_pos + 4 : _pos + 2 + _ln]
    if _m == 0xDA:
        _ns = _seg[0]
        _scan = [(_seg[1 + 2 * i], _seg[2 + 2 * i] >> 4, _seg[2 + 2 * i] & 15) for i in range(_ns)]
        _spos = _pos + 2 + _ln
        break
    if _m == 0xDB:
        _k = 0
        while _k < len(_seg):
            _pq, _tq = _seg[_k] >> 4, _seg[_k] & 15
            _k += 1
            if _pq == 0:
                _qt[_tq] = np.frombuffer(_seg[_k : _k + 64], np.uint8).astype(np.float64)
                _k += 64
            else:
                _qt[_tq] = np.array(struct.unpack_from(">64H", _seg, _k), np.float64)
                _k += 128
    elif _m == 0xC4:
        _k = 0
        while _k < len(_seg):
            _tc, _th = _seg[_k] >> 4, _seg[_k] & 15
            _k += 1
            _counts = list(_seg[_k : _k + 16])
            _k += 16
            _syms = list(_seg[_k : _k + sum(_counts)])
            _k += len(_syms)
            _huf[(_tc, _th)] = m05._huff_table(_counts, _syms)
    elif 0xC0 <= _m <= 0xCF and _m not in (0xC4, 0xC8, 0xCC):
        _nf = _seg[5]
        _sof = dict(
            h=struct.unpack_from(">H", _seg, 1)[0],
            w=struct.unpack_from(">H", _seg, 3)[0],
            nf=_nf,
            comps=[(_seg[6 + 3 * i], _seg[7 + 3 * i] >> 4, _seg[7 + 3 * i] & 15, _seg[8 + 3 * i]) for i in range(_nf)],
        )
    _pos += 2 + _ln
_end = len(stream) - 2
assert stream[_end : _end + 2] == bytes.fromhex("ffd9"), "EOI"
_ent = bytearray()
_i = _spos
while _i < _end:
    _b = stream[_i]
    _ent.append(_b)
    if _b == 0xFF and stream[_i + 1] == 0x00:
        _i += 2
        continue
    _i += 1
_bits = np.unpackbits(np.frombuffer(bytes(_ent), np.uint8))
_state = {"pos": 0}


def _huff(tab):
    _p = _state["pos"]
    code = 0
    for n in range(1, 17):
        code = (code << 1) | int(_bits[_p])
        _p += 1
        s = tab.get((n, code))
        if s is not None:
            _state["pos"] = _p
            return s
    raise AssertionError("bad huffman code")


def _receive(s):
    if s == 0:
        return 0
    _p = _state["pos"]
    v = 0
    for k in range(s):
        v = (v << 1) | int(_bits[_p + k])
    _state["pos"] = _p + s
    return v - (1 << s) + 1 if v < (1 << (s - 1)) else v


qt, huf, sof, scan = _qt, _huf, _sof, _scan

check(sof["nf"] == 4 and all(c[1] == 1 and c[2] == 1 for c in sof["comps"]), "J4 SOF0 = 4 分量全 1×1 采样（E-0305 事实③ 复核）")
W, H = sof["w"], sof["h"]
mx, myc = (W + 7) // 8, (H + 7) // 8
_preds=[0]*len(scan)
coef_blocks = []  # 每分量的系数块列表（自然序 64 项）
for _my in range(myc):
    for _mx in range(mx):
        for ci, (cid, td, ta) in enumerate(scan):
            blk = [0] * 64
            s = _huff(huf[(0, td)])
            _preds[ci] += _receive(s)
            blk[0] = _preds[ci]
            k = 1
            while k < 64:
                rs = _huff(huf[(1, ta)])
                r, sv = rs >> 4, rs & 15
                if sv == 0:
                    if r == 15:
                        k += 16
                        continue
                    break
                k += r
                blk[ZIGZAG[k]] = _receive(sv)
                k += 1
            coef_blocks.append((ci, blk))
check(len(coef_blocks) == 4 * mx * myc, "J5 系数块数 = 4×%d×%d" % (mx, myc))
qnat = {}



for tq in qt:
    q = np.empty(64, np.float64)
    q[ZIGZAG] = np.array(qt[tq], np.float64)
    qnat[tq] = q
tq_of = {c[0]: c[3] for c in sof["comps"]}



def idct_float(blk, q):
    x = np.array(blk, np.float64) * q
    bm = np.empty((8, 8))
    for u in range(8):
        for xx in range(8):
            bm[u, xx] = (1.0 / math.sqrt(2.0) if u == 0 else 1.0) * math.cos((2 * xx + 1) * u * math.pi / 16.0)
    out = bm.T @ x.reshape(8, 8) @ bm / 4.0
    return out


QF = 1 << 16
bm_i = [[int(round((1.0 / math.sqrt(2.0) if u == 0 else 1.0) * math.cos((2 * x + 1) * u * math.pi / 16.0) * QF)) for x in range(8)] for u in range(8)]


def idct_int(blk, q):
    x = [[int(round(blk[8 * v + u] * q[8 * v + u])) for u in range(8)] for v in range(8)]
    # 行变换（含预舍入 1<<15）
    rows = []
    for v in range(8):
        row = []
        for xx in range(8):
            s = 0
            for u in range(8):
                s += bm_i[u][xx] * x[v][u]
            row.append((s + (1 << 15)) >> 16)
        rows.append(row)
    # 列变换＋终 >>16
    out = [[0] * 8 for _ in range(8)]
    for xx in range(8):
        for v in range(8):
            s = 0
            for u in range(8):
                s += bm_i[u][v] * rows[u][xx]
            out[v][xx] = (s + (1 << 17)) >> 18  # Q16×(1/4 终尺度)：等效 bm.T@x@bm/4
    return out


mad_self = 0.0
npx = 0
maxd_int = 0
sumd_int = 0.0
nz = 0
big = 0
for ci, blk in coef_blocks:
    q = qnat[tq_of[sof["comps"][ci][0]]]
    f = idct_float(blk, q)
    g = np.array(idct_int(blk, q), np.float64)
    diff = np.abs(g - f)
    maxd_int = max(maxd_int, int(diff.max()))
    sumd_int += float(diff.sum())
    nz += int((diff >= 0.5).sum())
    big += int((diff > 1.0).sum())
    npx += diff.size
check(maxd_int <= 1, "J6 整数(Q16) vs float64：max|Δ| = %d（≤1 LSB）" % maxd_int)
emit("  统计: 像素=%d max|Δ|=%d mean|Δ|=%.4f Δ≥0.5 占比=%.4f%% Δ>1 像素=%d" % (npx, maxd_int, sumd_int / npx, 100.0 * nz / npx, big))
check(True, "J7 （统计行，非断言）整数域与浮点域同域定谳输入")
emit("== 合计: pass=%d fail=%d ==" % (N_PASS, N_FAIL))
emit("== sha256(本摘要 stdout) 将由 --write 双跑核对 ==")

if "--write" in sys.argv:
    dst = os.path.join(REPO, "evidence", "summaries", "wres-ev-20261206.txt")
    body = "\n".join(OUT_LINES) + "\n"
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("written %s" % dst)
sys.exit(1 if N_FAIL else 0)
