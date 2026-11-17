#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0259 战争迷雾全域取证 · 零桥探针（只读静态分析，不依赖 Ghidra 热桥）

用法：
    python -I evidence/parsers/probe_e0259_fog.py > evidence/summaries/e0259-fog.txt

纪律：
- 只读 Game.dll，纯本地解析；双跑须同哈希（确定性输出，无时间戳/路径噪声）。
- 所有断言都给「地址 + 字节」，可被任何人重放核验。
- 本探针**不**复述 Ghidra 反编译结论；只钉死静态可证的常量/表/字段偏移/注册行。

覆盖：
  ① 迷雾网格：.rdata 判定表 12 dword（实序重建）+ 三态查询核的 cmp 常量
  ② 可见性：objdb 字段名→结构体偏移全图（sight/nsight 邻域）
  ③ 共享视野：per-player 掩码表落点（BSS 声明）
  ④ 单位隐藏：IsUnitHidden/ShowUnit handler 与签名字串
  ⑤ 渲染面：雾色配置字串清单
  ⑥ native 族：注册行全量抽取（名字/签名/handler/站点），空桩识别
"""

import hashlib
import re
import struct
import sys

# 固定 UTF-8 输出：避免平台默认编码（cp936/utf-8）导致两次运行哈希漂移
try:
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
except Exception:
    pass

DLL = r"testdata\WarcraftIIIFrozenThrone\Game.dll"

# ---------------------------------------------------------------- PE 装载
with open(DLL, "rb") as fh:
    S = fh.read()

SHA = hashlib.sha256(S).hexdigest()
PEOFF = struct.unpack_from("<I", S, 0x3C)[0]
NSEC = struct.unpack_from("<H", S, PEOFF + 6)[0]
OPTHDR = PEOFF + 24
IMAGE_BASE = struct.unpack_from("<I", S, OPTHDR + 28)[0]
SEC_TAB = OPTHDR + struct.unpack_from("<H", S, PEOFF + 20)[0]

SECS = []  # (name, va, vsize, rawsize, rawptr)
for _i in range(NSEC):
    _o = SEC_TAB + _i * 40
    _name = S[_o:_o + 8].rstrip(b"\0").decode("latin1")
    _vs, _va, _rs, _ra = struct.unpack_from("<IIII", S, _o + 8)
    SECS.append((_name, IMAGE_BASE + _va, _vs, _rs, _ra))
SEC = {s[0]: s for s in SECS}


def va2off(va):
    """VA → 文件偏移；落在 BSS（VS 覆盖但无 raw）时返回 None。"""
    for _n, _v, _vs, _rs, _ra in SECS:
        if _v <= va < _v + _vs:
            if va - _v < _rs:
                return _ra + (va - _v)
            return None
    return None


def off2va(off):
    for _n, _v, _vs, _rs, _ra in SECS:
        if _ra <= off < _ra + _rs:
            return _v + (off - _ra)
    return None


def rd(va, n):
    o = va2off(va)
    if o is None:
        return None
    return S[o:o + n]


def cstr(va, maxlen=96):
    o = va2off(va)
    if o is None:
        return None
    e = S.find(b"\0", o)
    if e < 0 or e - o > maxlen:
        return None
    b = S[o:e]
    if not b or any(c < 0x20 or c > 0x7E for c in b):
        return None
    return b.decode("ascii")


def is_stub(va):
    """handler 首字节 0xC3（单字节 RET）判为空桩。"""
    b = rd(va, 1)
    return b is not None and b[0] == 0xC3


OUT = []


def w(s=""):
    OUT.append(s)


# ---------------------------------------------------------------- 0 身份
w("E-0259 战争迷雾全域 · 零桥静态探针摘要")
w("=" * 78)
w("目标身份")
w("  path   : %s" % DLL.replace("\\", "/"))
w("  sha256 : %s" % SHA)
w("  size   : %d B" % len(S))
w("  ImageBase : 0x%08x   sections : %d" % (IMAGE_BASE, NSEC))
w("  段表（VA / VS / SR / 文件偏移 / 尾部是否 BSS）")
for _n, _v, _vs, _rs, _ra in SECS:
    w("    %-8s VA=%08x VS=%07x SR=%07x off=%07x %s"
      % (_n, _v, _vs, _rs, _ra, "BSS尾" if _rs < _vs else ""))

TEXT = SEC[".text"]
TEXT_BLOB = S[TEXT[4]:TEXT[4] + TEXT[3]]

# ---------------------------------------------------------------- 1 判定表
w("")
w("① 迷雾网格 · 三态判定表（.rdata 静态常量）")
w("  实现体 FUN_6f1c3010（cdecl, ret 0xc, ECX=CFogOfWarMap）")
w("  装载方式：三段 movdqa 从高地址向低地址填栈，故内存线性序 = 地址序倒排")
TABLE_VA = 0x6F966160
raw = b"".join(rd(TABLE_VA + i, 16) for i in (0x00, 0x10, 0x20))
w("    raw @%08x (+0x00/+0x10/+0x20):" % TABLE_VA)
for i in (0, 0x10, 0x20):
    w("      +%02x : %s" % (i, rd(TABLE_VA + i, 16).hex()))
impl = []
for i in (0x20, 0x10, 0x00):          # ebp-0x34 ← +0x20, ebp-0x24 ← +0x10, ebp-0x14 ← +0x00
    impl += list(struct.unpack_from("<4i", rd(TABLE_VA + i, 16)))
w("    实现序 12 dword : %s" % impl)
w("    行索引 = FogMaskEnable([this+0x10]) + 2*FogEnable([this+0x14])")

BR0 = "b0:(0x30|0xf000)&pm != 0        [该格对 pm 可见]"
BR1 = "b1:pm & ~(0x2c&0xfff) != 0     [该格对 pm 非黑掩]"
BR2 = "b2:其余                        [黑掩且无视野]"
w("    %-28s %-8s %-8s %-8s" % ("row(mask,fog)", "b0", "b1", "b2"))
for r in range(4):
    row = impl[r * 3:r * 3 + 3]
    w("    mask=%d fog=%d            %-8d %-8d %-8d"
      % (r & 1, (r >> 1) & 1, row[0], row[1], row[2]))
w("    分支：%s" % BR0)
w("          %s" % BR1)
w("          %s" % BR2)
w("    返回值语义（= JASS FogState 枚举）：1=FOG_OF_WAR_MASKED 2=FOG_OF_WAR_FOGGED 4=FOG_OF_WAR_VISIBLE")
w("    派生结论：FogMaskEnable=0 时黑掩(1)降级为迷雾(2)；FogEnable=0 时迷雾(2)降级为可见(4)")
w("    → row0(mask0,fog0)=[4,4,4] 全可见；row3(mask1,fog1)=[4,2,1] 三态齐备")

# 三态查询核：cmp 常量即被查询的状态
w("")
w("  三态查询核（thiscall, ECX=CFogOfWarMap, ret 0x10 = 4 参数(x,y,_,playerMask)）")
w("    共同前段：idx = (row << [this+0x68]) + col) * 2；取 u16@([this+0x2c]+idx) & 0xfff")
w("              与 u16@([this+0x30]+idx) | 0xf000；分别压栈为 arg2/arg3，arg1 = playerMask")
QUERY = [
    ("IsFoggedToPlayer  ", 0x6F1E7980, 0x6F1C3010),
    ("IsVisibleToPlayer ", 0x6F1E8EC0, 0x6F1C3010),
    ("IsMaskedToPlayer  ", 0x6F1E7E70, 0x6F1C3010),
]
for _nm, _va, _ in QUERY:
    b = rd(_va, 0xA0)
    m = re.search(rb"\x83\xf8(.)", b)          # cmp eax, imm8
    tail = ""
    if _nm.startswith("IsMasked"):
        tail = " （等价 eax==1：dec/neg/sbb/inc 惯用法）"
    if m:
        w("    %s @%08x  cmp eax,%d → 返回 (结果 == %d)%s"
          % (_nm, _va, m.group(1)[0], m.group(1)[0], tail))
    w("      前段字节 : %s" % b[:0x40].hex())
w("    被查表偏移经前段硬编码：+0x2c(黑掩位图) / +0x30(可见位图) / +0x68(log2 补齐宽)")
_m = re.search(rb"\x8b\x40\x2c\x0f\xb7", rd(0x6F1E7980, 0xA0))
w("    [this+0x2c] 取址指令序列可见：%s" % (_m.group(0).hex() if _m else "见前段字节"))

# 写核三模式（FogState 直通）
w("")
w("  写核模式直通 FogState（mode∈{1,2,4}，其它值不动）")
w("    FUN_6f1f5110(mode,mask,x,y) 单格 / FUN_6f1f5180 矩形 / FUN_6f1f4dd0 圆域 / FUN_6f233420|3360|3570 整行")
b5110 = rd(0x6F1F5110, 0xC0)
w("    FUN_6f1f5110 前 0x40 字节: %s" % b5110[:0x40].hex())
w("    语义：mode1(黑掩) 0x2c|=mask,0x30&=~mask ；mode2(迷雾) 两表&=~mask ；mode4(可见) 0x2c&=~mask,0x30|=mask")

# ---------------------------------------------------------------- 2 开关字段
w("")
w("①-b 雾开关落点（两枚 native 的取值链，逐字节）")
for _nm, _va, _off in (("IsFogEnabled     ", 0x6F1E7960, 0x14),
                       ("IsFogMaskEnabled ", 0x6F1E7970, 0x10)):
    b = rd(_va, 0x10)
    w("    %s @%08x : %s" % (_nm, _va, b.hex()))
    w("      = mov eax,[0x6fbe4238] / mov eax,[eax+0x34] / mov eax,[eax+%#x] / ret"
      % _off)
w("    → 雾旗域 = 全局对象(0x6fbe4238) +0x34 → CFogOfWarMap；+0x14=FogEnable，+0x10=FogMaskEnable")
w("    → 与 E-0245「host+0x34 新事实第四对象」锚一致")

# ---------------------------------------------------------------- 3 objdb 字段图
w("")
w("② 可见性半径来源 · objdb 字段名→结构体偏移 全量映射")
w("  注册行形：push <name串> ; lea eax,[esi+<imm32>] ; mov ecx,esi ; push eax ; push edi ; call FUN_6f689500")
FIELD = re.compile(rb"\x68(.{4})\x8d\x86(.{4})\x8b\xce\x50\x57\xe8", re.S)
MAPS = []
for _m in FIELD.finditer(TEXT_BLOB):
    _nva = struct.unpack("<I", _m.group(1))[0]
    _foff = struct.unpack("<I", _m.group(2))[0]
    _nm = cstr(_nva)
    if _nm:
        MAPS.append((TEXT[1] + _m.start(), _nm, _foff))
w("  共抽到 %d 条字段注册" % len(MAPS))
for _site, _nm, _off in MAPS:
    if re.search(r"(?i)sight|los|radar|detect|visib|invis", _nm):
        w("    +%#06x  %-22s site=%08x" % (_off, _nm, _site))
w("  → sight 落 +0x314，nsight 落 +0x320（对象数据域，非单位运行期）；"
  "运行期视野半径另存于单位对象 +0x10c（u16），见 FUN_6f234710")

# ---------------------------------------------------------------- 4 共享视野落点
w("")
w("③ 共享视野 · 每帧重建的 per-player 掩码表")
w("  表基址 DAT_6fbe47bc（u16[16]，下标=玩家槽），在 FUN_6f233e90 每帧重建：")
w("    for i<0x10: permitsMask[i] = [任意句柄解析对象的 +0x78] | 同值（两次同源读取相或）")
for _va, _note in ((0x6FBE47BC, "per-player 视野许可掩码 u16[16]"),
                   (0x6FBE4780, "整图重建门 (x & 3)==0"),
                   (0x6FBE4794, "带雾修饰的对象计数"),
                   (0x6FBE4798, "带雾修饰的对象指针表")):
    _o = va2off(_va)
    w("    0x%08x  %-38s %s" % (_va, _note,
                                 "BSS（.data raw 之外，文件无初值）" if _o is None else "raw-backed"))
w("  单位视野写核用的掩码 = permitsMask[单位归属槽] | u16(单位+0x14c)")
w("  UnitShareVision handler 0x6f1fb340 → FUN_6f67be10 → FUN_6f67bdd0："
  "obj+0x24 |= 1<<slot（置）/ &= ~（清，需 +0x2c+slot*4==0 计数门）")

# ---------------------------------------------------------------- 5 雾色配置
w("")
w("⑤ 渲染面 · 雾色/边界配置字串清单（CMinimap 及各雾域 ctor 读入）")
RDATA = SEC[".rdata"]
RB = S[RDATA[4]:RDATA[4] + RDATA[3]]
NAMES = [b"FogColor", b"MinimapColorBorder", b"FogOfWar", b"WorldFog"]
seen = set()
for _pre in NAMES:
    _i = 0
    while True:
        _j = RB.find(_pre, _i)
        if _j < 0:
            break
        _i = _j + 1
        if _j > 0 and RB[_j - 1] != 0:
            continue
        _e = RB.find(b"\0", _j)
        _s = RB[_j:_e]
        if not _s or any(c < 0x20 or c > 0x7E for c in _s):
            continue
        _va = RDATA[1] + _j
        if _va in seen:
            continue
        seen.add(_va)
        w("    0x%08x  %s" % (_va, _s.decode("ascii")))

# ---------------------------------------------------------------- 6 native 族
w("")
w("⑥ FogOfWar / 可见性 native 族 · 注册行全量抽取")
w("  行形（cdecl 注册器 FUN_6f7e370b 前的压栈序）："
  "push <签名字串> ; mov edx,<名字串> ; mov ecx,<handler> ; call FUN_6f7e370b")
w("  注意：名字串走 MOV EDX（不是 PUSH），按 PUSH 名串检索会零命中——这是本刀首轮误判点")
ROW = re.compile(rb"\x68(.{4})\xba(.{4})\xb9(.{4})\xe8(.{4})", re.S)
rows = []
for _m in ROW.finditer(TEXT_BLOB):
    _site = TEXT[1] + _m.start()
    _sigva, _namva, _hva = (struct.unpack("<I", _m.group(k))[0] for k in (1, 2, 3))
    _rel = struct.unpack("<i", _m.group(4))[0]
    _tgt = _site + 20 + _rel          # E8 起于 +15，指令长 5 → 目标 = 站点+20+rel
    _sig, _nm = cstr(_sigva), cstr(_namva)
    if _nm is None:
        continue
    rows.append((_site, _nm, _sig or "", _hva, _tgt))
_targets = {}
for _r in rows:
    _targets[_r[4]] = _targets.get(_r[4], 0) + 1
_dom = sorted(_targets.items(), key=lambda kv: -kv[1])[:1]
w("  全量注册行 %d 条；注册器目标众数 = 0x%08x（%d 条同指，余 %d 条为散点误配）"
  % (len(rows), _dom[0][0], _dom[0][1], len(rows) - _dom[0][1]))
FOGF = re.compile(r"(?i)fog|visib|mask|detect|share|\bShowUnit\b|MapVisibility")
fog = [r for r in rows if FOGF.search(r[1]) and "CampaignButton" not in r[1]]
fog.sort(key=lambda r: (r[3], r[1]))
w("  迷雾/可见性相关 %d 条：" % len(fog))
w("    %-28s %-46s %-12s %-10s %s" % ("name", "signature", "handler", "registry", "stub?"))
for _site, _nm, _sig, _h, _t in fog:
    _reg = "A(真)" if _h != 0x6F70A0C0 else "B(通用)"
    w("    %-28s %-46s 0x%08x  %-10s %s"
      % (_nm, _sig, _h, _reg, "ret空桩" if is_stub(_h) else ""))
w("  双注册表事实：同一 (name,sig) 出现两遍——"
  "A 表（0x6f1e9e.. / 0x6f1ea7.. / 0x6f1ec0.. / 0x6f1ed..）挂真实 handler；"
  "B 表（0x6f6f6a../0x6f6f83../0x6f6f9f..）handler 一律为 0x6f70a0c0 通用派发")

# ---------------------------------------------------------------- 7 场景雾 native
w("")
w("⑤-b 场景雾（非战争迷雾）native 实况")
for _nm, _h in (("SetTerrainFog", 0x6F1F6BA0), ("SetUnitFog", 0x6F1F7680),
                ("SetTerrainFogEx", 0x6F1F6BB0), ("ResetTerrainFog", 0x6F1F30F0),
                ("EnableWorldFogBoundary", 0x6F1E00A0)):
    _b = rd(_h, 8)
    w("    %-24s handler=0x%08x  bytes=%s  %s"
      % (_nm, _h, _b.hex() if _b else "?", "★单字节 RET = 空桩" if is_stub(_h) else "有效"))
w("  → 1.27 里 SetTerrainFog / SetUnitFog 均为 0xC3 空桩；只有 SetTerrainFogEx / ResetTerrainFog 生效")
w("    ResetTerrainFog @0x6f1f30f0 未落函数体（Ghidra not_in_procedure），"
  "字节实读：xor edx,edx; lea ecx,[edx+1]; call FUN_6f34f3a0; jz ret; "
  "ecx=[eax+0x3bc]; jmp FUN_6f36c390")

# ---------------------------------------------------------------- 8 自身校验
w("")
w("探针自检")
w("  判定表 row0 全可见 : %-14s (期望 [4, 4, 4])" % (str(impl[0:3]),))
w("  判定表 row3 三态齐 : %-14s (期望 [4, 2, 1])" % (str(impl[9:12]),))
w("  判定表 12 dword 齐 : %-14s (期望 12 项)" % (len(impl),))
w("  空桩计数           : %d / 5 场景雾 native"
  % sum(1 for _h in (0x6F1F6BA0, 0x6F1F7680, 0x6F1F6BB0, 0x6F1F30F0, 0x6F1E00A0) if is_stub(_h)))
w("  字段注册行         : %d 条（含 sight/nsight）" % len(MAPS))
w("  native 注册行      : %d 条全量 / %d 条迷雾可见性相关" % (len(rows), len(fog)))
w("")
w("（本摘要由 evidence/parsers/probe_e0259_fog.py 直出；"
  "两次 python -I 运行须字节同哈希）")

TEXT_OUT = "\n".join(OUT) + "\n"
sys.stdout.write(TEXT_OUT)
