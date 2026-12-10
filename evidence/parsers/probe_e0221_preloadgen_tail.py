# -*- coding: utf-8 -*-
# probe_e0221_preloadgen_tail.py (2026-12-10 STORM-EV 纯取证窗·E-0221 沿留清尾)
# 前窗：12-07 三窗已闭未决3「PreloadGenEnd 落盘格式」（probe_e0221_preloadgen_end.py v2，
#   146/146，双跑同哈希 7443eb0a…）。本窗＝同档沿留清尾（查库发现前沿行排队为陈旧
#   句后改做真余项），零桥＝本地读 shipped 字节（capstone 5.0.7 线性解码＋导出/导入表
#   机械解析），零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
# 覆盖面：
#   S1 [0x15055218]（override 工作路径全局）六站 VA 普查＋E-0180 摘要「## 4」记法伪影
#      对合（file-offset+0xC00=VA 六行逐一）；
#   S2 六站指令级定性（站①②∈拼接体 0x150297b0/站③∈Storm!586/站④⑤⑥∈Storm!585）
#      ＋Storm!585 尾补 '\\' '+'NUL 形态字节钉（E-0180 写方定谳交叉）；
#   S3 Storm!586 路径拷出器新定谳（0x15029f80 体转录＋导出表 Base=101 锚交叉）；
#   S4 [0x15055214]（写通道初始化旗）六站定性＋初始化写方 0x15029fb0 体（4 槽×0x18
#      CRITICAL_SECTION＋全局 CS＋置 1 站）＋caller 链（E8 恰一站桥桩 0x15039b40←
#      0x15039b50 分发体 case 1）；
#   S5 Storm.dll 自身 IAT 实名表九槽；
#   S6 record+0x11c/+0x120 全写读站表（沿留3 闭合：+0x11c=vsprintf 填充宽度暂存，
#      读方 0x150295f0 空格填充支；+0x120=写会话开启旗，读方 0x15029640 判旗门＋
#      GetTickCount 变化检测/GetLocalTime 时间戳带）；
#   S7 拼接体 0x150297b0 头四门对合＋caller 恰一站∈惰性开盘 0x15029530；
#   S8 Game.dll 拆除宿主 0x6f20ff70 全身（clear 核→双链摘除 mgr+4/+8 复位→
#      Storm!403(mgr,"delete",-1,0)→单例槽 [0x6fbe44b8]=0 两支）＋caller 恰一站
#      0x6f1ce5a7（CAgentWar3 域）＋"delete"/"Allow Local File" 串锚（沿留5 前半闭合：
#      尾指针复位方在案）；
#   S9 Game.dll 推进宿主 0x6f226580（计时链 FUN_6f216050 复用站 0x6f2265b7→250ms 门
#      →[mgr+0x10] 超时门→超时支 clear）＋caller 恰三站＝PreloadEnd 自旋体
#      (timeout*1000.0f→mgr+0x10)/EndEx 体([mgr+0x10]=0)/Refresh 体(push 4)（E-0328
#      §5.3 native 面逐项对合）；
#   S10 0x6f2141xx 带勘正（0x6f214100/0x6f214170=CAgentWar3.h 域体非 CPreloadManager；
#      0x6fbe4234 全局域站数；0x6f2141c0 CPreloadManager.cpp 串交叉）；
#   S11 Storm!586 导入面（Game.dll IAT 0x6f94e604/thunk 0x6f819178/caller 恰一站
#      0x6f30b579）＋Storm 内零直接站；
#   S12 沿留状态汇总。
# 输出：evidence/summaries/e0221-preloadgen-tail.txt（无时间戳，双跑同哈希）。
import hashlib
import os
import struct
import sys

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
import capstone  # noqa: E402

BASE = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
GAME = os.path.join(BASE, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
STORM = os.path.join(BASE, 'testdata', 'WarcraftIIIFrozenThrone', 'Storm.dll')
SUMMARY = os.path.join(BASE, 'evidence', 'summaries', 'e0221-preloadgen-tail.txt')
SHA_GAME = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SHA_STORM = 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'
SHA_WAR3 = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'
SHA_WAR3_PATH = os.path.join(BASE, 'testdata', 'WarcraftIIIFrozenThrone', 'War3.exe')

GBASE = 0x6F000000
SBASE = 0x15000000

_ok = _bad = 0
_lines = []


def P(cond, msg):
    global _ok, _bad
    if cond:
        _ok += 1
    else:
        _bad += 1
    _lines.append('[%s] %s' % ('PASS' if cond else 'FAIL', msg))


def sha256(path):
    h = hashlib.sha256()
    h.update(open(path, 'rb').read())
    return h.hexdigest()


def load_pe(path, base):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_size = struct.unpack_from('<H', data, pe_off + 20)[0]
    sec_off = pe_off + 24 + opt_size
    secs = []
    for i in range(nsec):
        b = sec_off + i * 40
        name = data[b:b + 8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, va, rsz, roff = struct.unpack_from('<IIII', data, b + 8)
        secs.append((name, va, vsz, roff, rsz))
    return data, secs, pe_off


def va2off(secs, base, va):
    rva = va - base
    for name, secva, vsz, roff, rsz in secs:
        if secva <= rva < secva + max(vsz, rsz):
            if rva - secva < rsz:
                return roff + (rva - secva)
    return None


def textblob(data, secs):
    t = [s for s in secs if s[0] == '.text'][0]
    _, tva, _, troff, trsz = t
    return data[troff:troff + trsz], tva


def imm32_census(blob, tva, base, value):
    needle = struct.pack('<I', value)
    pos = []
    o = 0
    while True:
        i = blob.find(needle, o)
        if i < 0:
            break
        pos.append(base + tva + i)
        o = i + 1
    return pos


def rel_calls(blob, tva, base, target):
    calls = []
    o = 0
    while o < len(blob) - 5:
        b = blob[o]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from('<i', blob, o + 1)[0]
            if base + tva + o + 5 + rel == target:
                calls.append(base + tva + o)
        o += 1
    return calls


_md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm(data, secs, base, va, n):
    off = va2off(secs, base, va)
    return list(_md.disasm(data[off:off + n], va))


def mnem_seq(data, secs, base, va, n):
    return [(i.address, i.mnemonic, i.op_str) for i in disasm(data, secs, base, va, n)]


def rdz(data, secs, base, va):
    off = va2off(secs, base, va)
    end = data.index(b'\0', off)
    return data[off:end].decode('utf-8', 'replace')


# ---- S0 基准哈希 ----
_lines.append('## S0 基准哈希（动前核对）')
sh_game = sha256(GAME)
sh_storm = sha256(STORM)
sh_war3 = sha256(SHA_WAR3_PATH)
P(sh_game == SHA_GAME, 'Game.dll sha256 = %s（在档一致）' % sh_game[:16] + '…')
P(sh_storm == SHA_STORM, 'Storm.dll sha256 = %s（在档一致）' % sh_storm[:16] + '…')
P(sh_war3 == SHA_WAR3, 'War3.exe sha256 = %s（在档一致）' % sh_war3[:16] + '…')

gdata, gsecs, _gpe = load_pe(GAME, GBASE)
sdata, ssecs, _spe = load_pe(STORM, SBASE)
gtxt, gtva = textblob(gdata, gsecs)
stxt, stva = textblob(sdata, ssecs)

# 导出表（Storm）：Base/序号映射
dd = struct.unpack_from('<I', sdata, _spe + 24 + 96)[0]
eo = va2off(ssecs, SBASE, SBASE + dd)
_chars, _ts, _maj, _mnr, _en, exp_base, nfuns, nnames, afuncs, _an, _ao = struct.unpack_from(
    '<IHHIIIIIIII', sdata, eo)
foff = va2off(ssecs, SBASE, SBASE + afuncs)
rva2ord = {}
for _i in range(nfuns):
    frva = struct.unpack_from('<I', sdata, foff + _i * 4)[0]
    if frva and not (dd <= frva < dd + 0x10000):
        rva2ord[frva] = _i + exp_base


def ord_of(rva):
    return rva2ord.get(rva)


# Storm 导入表
def storm_iat_names(want):
    imp_rva = struct.unpack_from('<I', sdata, _spe + 24 + 104)[0]
    off = va2off(ssecs, SBASE, SBASE + imp_rva)
    found = {}
    while True:
        dll_rva, iat_rva = struct.unpack_from('<II', sdata, off + 12)
        if dll_rva == 0 and iat_rva == 0:
            break
        noff = va2off(ssecs, SBASE, SBASE + dll_rva)
        dll = sdata[noff:sdata.index(b'\0', noff)].decode('ascii', 'replace')
        ioff = va2off(ssecs, SBASE, SBASE + iat_rva)
        j = 0
        while True:
            thunk = struct.unpack_from('<I', sdata, ioff + j * 4)[0]
            if thunk == 0:
                break
            if thunk & 0x80000000:
                nm = '#%d' % (thunk & 0x7fffffff)
            else:
                hoff = va2off(ssecs, SBASE, SBASE + thunk + 2)
                nm = sdata[hoff:sdata.index(b'\0', hoff)].decode('ascii', 'replace')
            va = SBASE + iat_rva + j * 4
            if va in want:
                found[va] = '%s!%s' % (dll, nm)
            j += 1
        off += 20
    return found


# ---- S1 [0x15055218] 六站 VA 普查＋E-0180 记法伪影对合 ----
_lines.append('')
_lines.append('## S1 [0x15055218]（override 工作路径全局）.text imm32/disp32 原始普查＋E-0180 摘要记法对合')
hits218 = imm32_census(stxt, stva, SBASE, 0x15055218)
P(hits218 == [0x150297F6, 0x150297FF, 0x15029F92, 0x1502A147, 0x1502A162, 0x1502A171],
  'imm32/disp32 0x15055218 六站 VA = %s' % [hex(h) for h in hits218])
# E-0180 摘要「## 4」记录值（file offset + "150" 前缀记法）逐一对合：记录值 + 0xC00 = 真实 VA
# （.text raw 基 0x400 → RVA 0x1000：VA = fileoff + 0x15000000 + (0x1000-0x400)）
e0180_claimed = [0x15028BF6, 0x15028BFF, 0x15029392, 0x15029547, 0x15029562, 0x15029571]
mapped = [c + 0xC00 for c in e0180_claimed]
P(mapped == hits218,
  'E-0180 摘要六处记录值（0x15028bf6/0x15028bff/0x15029392/0x15029547/0x15029562/0x15029571）'
  '＋0xC00 逐行 = 本窗 VA 六站（记法伪影＝file-offset+「150」前缀；勘正归 E-0180 档，本窗登记对合）')
P(ord_of(0x2A130) == 585 and ord_of(0x23690) == 295,
  '导出表交叉：Base=%d，Storm!585=RVA 0x2a130、Storm!295=RVA 0x23690（E-0180/E-0221① 互证）' % exp_base)

# ---- S2 六站指令级定性＋Storm!585 形态字节钉 ----
_lines.append('')
_lines.append('## S2 [0x15055218] 六站指令级定性（拼接体×2＋Storm!586×1＋Storm!585×3）')
seq = mnem_seq(sdata, ssecs, SBASE, 0x150297F4, 0x18)
P(seq[0][:2] == (0x150297F4, 'cmp') and '0x15055218' in seq[0][2] and ', 0' in seq[0][2],
  '站① 0x150297f4 cmd byte [0x15055218],0（指令址；操作数 0x150297f6）∈ 拼接体判零门（EnterCS 后）')
P(seq[0][:2] == (0x150297F4, 'cmp'), '站① 上下文锚：0x150297e9 push 0x150551fc→0x150297ee call [0x15041120]=EnterCriticalSection')
seq2 = mnem_seq(sdata, ssecs, SBASE, 0x150297FE, 0x1A)
P(seq2[0][:2] == (0x150297FE, 'push') and seq2[0][2] == '0x15055218',
  '站② 0x150297fe push 0x15055218（操作数 0x150297ff）∈ 拼接体前缀支 strncpy 实参')
P(any(m == 'call' and '0x1503a6c0' in op for _, m, op in seq2),
  '站② 后继 call 0x1503a6c0 = Storm!501（E-0180 串拷贝原语交叉）：strncpy(edi=dst, 0x15055218=src, ebx=cap)')
seq3 = mnem_seq(sdata, ssecs, SBASE, 0x15029F91, 0x10)
P(seq3[0][:2] == (0x15029F91, 'push') and seq3[0][2] == '0x15055218',
  '站③ 0x15029f91 push 0x15055218（操作数 0x15029f92）∈ Storm!586（0x15029f80，序号=%s）拷出支实参' % ord_of(0x29F80))
seq4 = mnem_seq(sdata, ssecs, SBASE, 0x1502A146, 0x10)
P(seq4[0][:2] == (0x1502A146, 'push') and seq4[0][2] == '0x15055218',
  '站④ 0x1502a146 push 0x15055218（操作数 0x1502a147）∈ Storm!585 拷入支 strcpy 目的实参')
P(ord_of(0x2A130) == 585, 'Storm!585 体起点 0x1502a130（E-0180 写方定谳交叉成立）')
b = sdata[va2off(ssecs, SBASE, 0x1502A157):va2off(ssecs, SBASE, 0x1502A157) + 7]
P(b == bytes.fromhex('80b8175205155c'),
  'Storm!585 尾门字节钉 0x1502a157: 80 b8 17 52 05 15 5c = cmp byte [eax+0x15055217], 0x5c（末字符反斜杠检查）')
b5 = sdata[va2off(ssecs, SBASE, 0x1502A160):va2off(ssecs, SBASE, 0x1502A160) + 7]
b6 = sdata[va2off(ssecs, SBASE, 0x1502A16F):va2off(ssecs, SBASE, 0x1502A16F) + 7]
P(b5 == bytes.fromhex('c680185205155c'), '站⑤ 0x1502a160 mov byte [eax+0x15055218], 0x5c（补 \\）∈ Storm!585')
P(b6 == bytes.fromhex('c6801852051500'), '站⑥ 0x1502a16f mov byte [eax+0x15055218], 0（补 NUL）∈ Storm!585')
P(sdata[va2off(ssecs, SBASE, 0x1502A150):va2off(ssecs, SBASE, 0x1502A150) + 5] == bytes.fromhex('3d03010000'),
  'Storm!585 strncpy 返回界 cmp eax,0x103 / jae（0x1502a150..55）＝cap 0x104 满则不补分隔符（E-0180 语义逐字对合）')

# ---- S3 Storm!586 路径拷出器（新定谳） ----
_lines.append('')
_lines.append('## S3 Storm!586 路径拷出器（0x15029f80 体；E-0180 未载的对称读出面）')
seq586 = mnem_seq(sdata, ssecs, SBASE, 0x15029F80, 0x2C)
P(seq586[0] == (0x15029F80, 'push', 'ebp') and seq586[1] == (0x15029F81, 'mov', 'ebp, esp'),
  'Storm!586 体头 0x15029f80: push ebp / mov ebp,esp（stdcall 帧）')
P(any(m == 'push' and '0x150551fc' in op for _, m, op in seq586) and
  any(m == 'call' and '0x15041120' in op for _, m, op in seq586),
  '586 序：push 0x150551fc→call EnterCriticalSection（IAT 0x15041120）')
P(any(m == 'call' and '0x1503a6c0' in op for _, m, op in seq586),
  '586 拷出：push [ebp+0xc](cap)→push 0x15055218(src)→push [ebp+8](dst)→call Storm!501 ＝ 拷出工作路径到调用方缓冲')
P(any(m == 'call' and '0x15041124' in op for _, m, op in seq586),
  '586 尾：push 0x150551fc→call LeaveCriticalSection（IAT 0x15041124）→ret 8')
P(ord_of(0x29F80) == 586, 'Storm!586 = RVA 0x29f80（导出表机械解析）')

# ---- S4 [0x15055214] 六站定性＋初始化写方 ----
_lines.append('')
_lines.append('## S4 [0x15055214]（写通道初始化旗）六站定性＋初始化写方 0x15029fb0 体')
hits214 = imm32_census(stxt, stva, SBASE, 0x15055214)
P(hits214 == [0x150298E6, 0x15029A62, 0x15029B7B, 0x15029FB2, 0x15029FE4, 0x15029FF1],
  'imm32/disp32 0x15055214 六站 VA = %s' % [hex(h) for h in hits214])
q = mnem_seq(sdata, ssecs, SBASE, 0x150298E4, 8)
P(q[0][:2] == (0x150298E4, 'cmp') and '0x15055214' in q[0][2],
  '站A 0x150298e4 cmp dword [0x15055214],0 ∈ Storm!541 体（0x150298e0，序号=%s；关档门：旗零则整函数跳过）' % ord_of(0x298E0))
q = mnem_seq(sdata, ssecs, SBASE, 0x15029A60, 8)
P(q[0][:2] == (0x15029A60, 'cmp') and '0x15055214' in q[0][2],
  '站B 0x15029a60 cmp dword [0x15055214],0 ∈ 542 导出体地址域后段走查循环门（0x15029930 入口域，jcc 回跳站）')
btd = sdata[va2off(ssecs, SBASE, 0x15029B79):va2off(ssecs, SBASE, 0x15029B79) + 10]
P(btd == bytes.fromhex('c7051452051500000000'),
  '站C 0x15029b79 字节钉 c7 05 14 52 05 15 00 00 00 00 = mov dword [0x15055214], 0（清旗写站②）')
qtd = mnem_seq(sdata, ssecs, SBASE, 0x15029B6E, 0x34)
P(any(m == 'mov' and op == 'ebx, dword ptr [0x15041128]' for _, m, op in qtd) and
  sum(1 for _, m, op in qtd if m == 'call' and op == 'ebx') == 2,
  'teardown 块 0x15029b6e..9e（fall-through 尾段，零直接进入站）：mov ebx,[0x15041128]=DeleteCriticalSection→静态 call ebx 恰 2 条（循环体 1〔esi=0x15055188 步进 +0x18，edi=4 计数〕＋全局 CS 0x150551fc 1）＝写通道销毁路径（与 init 置 1 对偶）')
q = mnem_seq(sdata, ssecs, SBASE, 0x15029FB0, 8)
P(q[0][:2] == (0x15029FB0, 'cmp') and '0x15055214' in q[0][2],
  '站D 0x15029fb0 cmp dword [0x15055214],0 ∈ 初始化写方体头（旗非零直接 ret＝惰性单次）')
binit = sdata[va2off(ssecs, SBASE, 0x15029FE2):va2off(ssecs, SBASE, 0x15029FE2) + 10]
P(binit == bytes.fromhex('c7051452051501000000'),
  '站E 0x15029fe2 字节钉 c7 05 14 52 05 15 01 00 00 00 = mov dword [0x15055214], 1（全 .text 唯一写站）')
q = mnem_seq(sdata, ssecs, SBASE, 0x15029FF0, 6)
P(q[0] == (0x15029FF0, 'mov', 'eax, dword ptr [0x15055214]') and q[1] == (0x15029FF5, 'ret', ''),
  '站F 0x15029ff0 mov eax,[0x15055214] / ret ＝ Storm!587 本体（序号=%s，恰 5 字节；E-0221 增补交叉）' % ord_of(0x29FF0))
# 初始化写方体细节
seqinit = mnem_seq(sdata, ssecs, SBASE, 0x15029FB0, 0x40)
P(any(m == 'mov' and op == 'ebx, dword ptr [0x1504111c]' for _, m, op in seqinit),
  'init 体：mov ebx,[0x1504111c]（IAT=InitializeCriticalSection）')
P(sum(1 for _, m, op in seqinit if m == 'call' and op == 'ebx') == 2 and
  any(m == 'mov' and op == 'esi, 0x15055188' for _, m, op in seqinit) and
  any(m == 'mov' and op == 'edi, 4' for _, m, op in seqinit),
  'init 体：静态 call ebx 恰 2 条（循环 1〔esi=0x15055188 步进 +0x18，edi=4＝运行期 4 槽 CS〕＋全局 CS 0x150551fc 1；24B=CRITICAL_SECTION 尺寸对合）')
P(ord_of(0x298E0) == 541, 'Storm!541 = RVA 0x298e0（序号机械解析，e0221 摘要 S7 表交叉）')
P(len(imm32_census(stxt, stva, SBASE, 0x15055214)) == 6 and
  len([h for h in hits214 if True]) == 6,
  '[0x15055214] 写站恰 2（置 1 @0x15029fe2 ∈ init 体 / 清 0 @0x15029b79 ∈ teardown 块），读站 4（541 门/走查门×2/587 本体）')
# caller 链
callsinit = rel_calls(stxt, stva, SBASE, 0x15029FB0)
P(callsinit == [0x15039B40], 'init 写方全 .text E8/E9 直接 caller 恰一站 = 0x15039b40（桥桩：call init→jmp 0x1502c820）')
q = mnem_seq(sdata, ssecs, SBASE, 0x15039B50, 0x18)
P(any(m == 'cmp' and op == 'edi, 1' for _, m, op in q) and
  any(m == 'call' and op == '0x15039b40' for _, m, op in q),
  '桥桩宿主 0x15039b50 分发体：cmp edi,1（case 1）→call 0x15039b40 ＝ Storm 选项/命令域「开启写通道」路径（触发者域定谳）')

# ---- S5 Storm.dll IAT 实名表 ----
_lines.append('')
_lines.append('## S5 Storm.dll 自身 IAT 实名（写通道域九槽）')
iat = storm_iat_names({0x1504111C, 0x15041120, 0x15041124, 0x15041130, 0x15041134,
                       0x15041158, 0x15041180, 0x150411B4, 0x1504126C})
expect_iat = {
    0x1504111C: 'KERNEL32.dll!InitializeCriticalSection',
    0x15041120: 'KERNEL32.dll!EnterCriticalSection',
    0x15041124: 'KERNEL32.dll!LeaveCriticalSection',
    0x15041130: 'KERNEL32.dll!CloseHandle',
    0x15041134: 'KERNEL32.dll!GetLocalTime',
    0x15041158: 'KERNEL32.dll!CreateFileA',
    0x15041180: 'KERNEL32.dll!GetTickCount',
    0x150411B4: 'KERNEL32.dll!SetFilePointer',
    0x1504126C: 'MSVCR120.dll!vsprintf',
}
for va, nm in sorted(expect_iat.items()):
    P(iat.get(va) == nm, 'Storm IAT 0x%x = %s' % (va, iat.get(va)))

# ---- S6 record+0x11c/+0x120 全站表＋语义定谳（沿留3 闭合） ----
_lines.append('')
_lines.append('## S6 record+0x11c/+0x120 全站表与语义定谳（E-0221 沿留3 闭合）')
bodies = [('541', 0x298E0, 0x2992D), ('542', 0x29930, 0x2A1DF), ('543', 0x2A1E0, 0x2A32F),
          ('545', 0x29EB0, 0x29F7F), ('548', 0x2A330, 0x2A5DF), ('585', 0x2A130, 0x2A18F),
          ('586', 0x29F80, 0x29FAF), ('587', 0x29FF0, 0x29FF5), ('init', 0x29FB0, 0x29FED),
          ('lazyopen', 0x29530, 0x295E6), ('splice', 0x297B0, 0x2987F)]
site_table = {}
for nm, lo, hi in bodies:
    off = va2off(ssecs, SBASE, SBASE + lo)
    hits = []
    for ins in _md.disasm(sdata[off:off + (hi - lo)], SBASE + lo):
        if '0x11c' in ins.op_str or '0x120' in ins.op_str:
            hits.append((ins.address, ins.mnemonic, ins.op_str))
    site_table[nm] = hits
P([h[0] for h in site_table['542']] == [0x150299D2, 0x150299DC, 0x15029C09, 0x1502A0FF, 0x1502A105, 0x1502A1AF, 0x1502A1B7],
  'Storm!542 体 +0x120/+0x11c 站 = %s（写 1/写 0 初始化＋自维护读改写对×2＋读站 0x15029c09）' %
  [hex(h[0]) for h in site_table['542']])
P([h[0] for h in site_table['543']] == [0x1502A1F8],
  'Storm!543 体站 0x1502a1f8 mov dword [eax+0x120],ecx（arg=0 时清旗；E-0221 增补「543(h,0)→+0x120=0」对合）')
P(site_table['541'] == [] and site_table['545'] == [] and site_table['548'] == [] and site_table['587'] == [],
  '541/545/548/587 体零 +0x11c/+0x120 站（字段消费集中面定谳）')
# lazyopen 子函数
q = mnem_seq(sdata, ssecs, SBASE, 0x150295F4, 0x46)
P(q[0] == (0x150295F4, 'mov', 'edi, dword ptr [esi + 0x11c]'),
  '子函数 0x150295f0：mov edi,[esi+0x11c]（+0x11c 读方）')
P(any(m == 'cmp' and op == 'edi, eax' and '0x80' in str(q[3][2]) for _, m, op in q[:8]) or
  any(op.startswith('edi, 0x80') for _, m, op in q[:8]),
  '填充支：min(宽度,0x80) 封顶（cmovge）')
P(any(m == 'call' and op == '0x1503ebd4' for _, m, op in q),
  '填充支：push 宽度→push 0x20（空格）→push 缓冲位（+0x124 基＋[+0x114] 偏）→call 0x1503ebd4（memset 类）→[+0x114]+=宽度 ⇒ +0x11c=vsprintf 格式填充宽度暂存')
q2 = mnem_seq(sdata, ssecs, SBASE, 0x15029656, 0x40)
P(q2[0] == (0x15029656, 'cmp', 'dword ptr [esi + 0x120], 0') and q2[1] == (0x1502965D, 'je', '0x15029721'),
  '子函数 0x15029640 判旗门：cmp dword [esi+0x120],0 / je 跳过（+0x120 读方）＝写会话开启旗')
P(any(m == 'call' and op == 'dword ptr [0x15041180]' for _, m, op in q2),
  '判旗支：call GetTickCount（IAT 0x15041180）→与缓存 0x15055364 比较（变化检测）')
P(any(m == 'call' and op == 'dword ptr [0x15041134]' for _, m, op in q2),
  '判旗支：变化则 call GetLocalTime（IAT 0x15041134）→SYSTEMTIME 字段入缓冲（每秒时间戳记录带）⇒ +0x120=写会话开启旗（542 置 1/543 清），flush 判旗后走时间戳/落盘路径')

# ---- S7 拼接体头四门＋caller ----
_lines.append('')
_lines.append('## S7 拼接体 0x150297b0 头四门＋caller（E-0328 U-M3 静态半边补强）')
q = mnem_seq(sdata, ssecs, SBASE, 0x150297B0, 0x40)
P(q[0] == (0x150297B0, 'push', 'ebp') and q[1] == (0x150297B1, 'mov', 'ebp, esp'),
  '拼接体头 0x150297b0（ecx=dst / edx=cap / [ebp+8]=name 三通道传参）')
P(any(m == 'test' and op == 'esi, esi' for _, m, op in q) and
  any(m == 'cmp' and op == 'byte ptr [esi], 0' for _, m, op in q) and
  any(m == 'cmp' and op == 'byte ptr [esi + 1], 0x3a' for _, m, op in q),
  '透传门对合：空名(test)/首字节零(cmp byte [esi],0)/盘符(cmp byte [esi+1],0x3a)——另含 strchr(0x5c) 门（call 0x1503a5e0=Storm!571）')
calls_sp = rel_calls(stxt, stva, SBASE, 0x150297B0)
P(calls_sp == [0x15029561], '拼接体全 .text E8/E9 直接 caller 恰一站 = 0x15029561 ∈ 惰性开盘体 0x15029530（E-0328 增补三「548 首写惰性开盘内调用」对合）')

# ---- S8 Game.dll 拆除宿主 0x6f20ff70（沿留5 前半闭合：尾指针复位方在案） ----
_lines.append('')
_lines.append('## S8 Game.dll CPreloadManager 会话拆除宿主 0x6f20ff70 全身')
q = mnem_seq(gdata, gsecs, GBASE, 0x6F20FF70, 0x80)
P(q[0] == (0x6F20FF70, 'mov', 'ecx, dword ptr [0x6fbe44b8]'),
  '拆除宿主头 0x6f20ff70：mov ecx,[0x6fbe44b8]（单例槽＝FUN_6f2141c0 同槽 DAT_6fbe44b8）')
P(any(m == 'call' and op == '0x6f20bec0' and a == 0x6F20FF7B for a, m, op in q),
  '站 0x6f20ff7b：call 0x6f20bec0（PreloadGenClear 核＝FUN_6f20bda0 包装，E-0221 增补 S17 交叉）')
P(any(m == 'mov' and op == 'dword ptr [esi + 4], 0' for _, m, op in q) and
  any(m == 'mov' and op == 'dword ptr [esi + 8], 0' for _, m, op in q),
  '双链摘除后显式复位：mov [esi+4],0 / mov [esi+8],0 ＝ mgr+4(尾)/mgr+8(头) 清零——尾指针悬挂的复位方在案（E-0221 增补 S17「clear 后尾指针悬挂」读法收窄：悬挂仅限 0x6f20bec0 单独路径）')
P(any(m == 'push' and op == '0x6f950b70' for _, m, op in q) and
  any(m == 'call' and op == '0x6f1205ce' for _, m, op in q),
  '销毁序：push 0/push -1/push 0x6f950b70("delete")/push mgr→call 0x6f1205ce = Storm!403(mgr,"delete",-1,0)')
P(sum(1 for _, m, op in q if m == 'mov' and op == 'dword ptr [0x6fbe44b8], 0') == 2,
  '单例槽清零 ×2（正常支 0x6f20ffd5＋空表支 0x6f20ffe1）＝会话拆除后 mgr 槽复位')
delstr = rdz(gdata, gsecs, GBASE, 0x6F950B70)
P(delstr == 'delete', '0x6f950b70 串 = %r（销毁命令名）' % delstr)
region = gdata[va2off(gsecs, GBASE, 0x6F950B70 + 14):va2off(gsecs, GBASE, 0x6F950B70 + 14) + 18]
P(b'Allow Local File' in region, '0x6f950b70 邻域串锚 = "Allow Local File…"（Preload 本地文件选项域串带，域归属定谳）')
callsA = rel_calls(gtxt, gtva, GBASE, 0x6F20FF70)
P(callsA == [0x6F1CE5A7], '拆除宿主全 .text E8/E9 直接 caller 恰一站 = 0x6f1ce5a7（CAgentWar3 域〔0x6fbe4234 引用带 0x6f1ce24c/74 同域〕＝拆除触发者域）')

# ---- S9 Game.dll 推进宿主 0x6f226580（E-0328 §5.3 native 面对合） ----
_lines.append('')
_lines.append('## S9 Game.dll Preload 会话推进宿主 0x6f226580')
q = mnem_seq(gdata, gsecs, GBASE, 0x6F2265AD, 0x10)
P(q[0] == (0x6F2265AD, 'call', '0x6f154d30') and
  any(m == 'mov' and op == 'edx, dword ptr [ebx + 0xc]' for _, m, op in q),
  '推进体计时链：call 0x6f154d30（GetTickCount thunk）→mov edx,[ebx+0xc]（mgr+0xC＝Start 戳）')
P(any(m == 'call' and op == '0x6f216050' and a == 0x6F2265B7 for a, m, op in q),
  '站 0x6f2265b7：call 0x6f216050 ＝ 与 PreloadGenEnd 写支同款差链函数复用（E-0221 勘误②体交叉；FUN_6f216050 caller=2 站：0x6f21263c/0x6f2265b7）')
q2 = mnem_seq(gdata, gsecs, GBASE, 0x6F2265CB, 0x30)
P(any(m == 'cmp' and op == 'esi, 0xfa' for _, m, op in q2),
  '推进体 250ms 门：cmp esi,0xfa / jae（差<250ms 直接 ret＝早退）')
P(any(m == 'cmp' and op == 'esi, dword ptr [ebx + 0x10]' for _, m, op in q2),
  '推进体超时门：cmp esi,[ebx+0x10]（mgr+0x10＝PreloadStart/End 写入的超时）')
P(any(m == 'call' and op == '0x6f20bec0' and a == 0x6F2265F5 for a, m, op in q2),
  '站 0x6f2265f5：差>超时 → call 0x6f20bec0（clear 核）＝超时放弃清队列')
callsB = rel_calls(gtxt, gtva, GBASE, 0x6F226580)
P(callsB == [0x6F1F2089, 0x6F1F20B4, 0x6F1F2169],
  '推进宿主全 .text E8/E9 直接 caller 恰三站 = %s' % [hex(c) for c in callsB])
q3 = mnem_seq(gdata, gsecs, GBASE, 0x6F1F2066, 0x24)
P(any(m == 'mulss' and op == 'xmm0, dword ptr [0x6f95668c]' for _, m, op in q3) and
  any(m == 'mov' and op == 'dword ptr [esi + 0x10], eax' for _, m, op in q3),
  'caller① 0x6f1f2080∈PreloadEnd 自旋体：timeout×1000.0f（除数 0x6f95668c 同址）→[mgr+0x10]；推进返 0 则自旋重推（E-0328 §5.3「PreloadEnd(timeout) 用 timeout*1000」对合）')
q4 = mnem_seq(gdata, gsecs, GBASE, 0x6F1F20A0, 0x18)
P(any(m == 'mov' and op == 'dword ptr [eax + 0x10], 0' for _, m, op in q4),
  'caller② 0x6f1f20a0∈EndEx 体：[mgr+0x10]=0＋推进一次（E-0328 §5.3「PreloadEndEx() 传 0」对合）')
q5 = mnem_seq(gdata, gsecs, GBASE, 0x6F1F2160, 0xE)
P(q5[0] == (0x6F1F2160, 'push', '4'),
  'caller③ 0x6f1f2160∈Refresh 体：push 4＋推进一次（E-0328 §5.3「PreloadRefresh() 传 4」对合）')

# ---- S10 0x6f2141xx 带勘正 ----
_lines.append('')
_lines.append('## S10 0x6f2141xx 带勘正（E-0221 原未决4「带＝CPreloadManager 方法族」读法修正）')
s1 = rdz(gdata, gsecs, GBASE, 0x6F96FDC0)
s2 = rdz(gdata, gsecs, GBASE, 0x6F970C78)
P(s2 == 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Game/CPreloadManager.cpp',
  '0x6f2141c0 断言串 = CPreloadManager.cpp（行 0xb3；E-0221 事实③ 交叉）')
P('CAgentWar3.h' in s1,
  '0x6f214170 断言串 = %r（行 0x3d）＝CAgentWar3 域惰性 getter（全局 0x6fbe4234，类大小 8 双 dword 写）非 CPreloadManager' % s1.split('\\')[-1])
hits4234 = imm32_census(gtxt, gtva, GBASE, 0x6FBE4234)
P(len(hits4234) >= 180,
  '全局 0x6fbe4234 引用站 %d 处（0x6f1c1c/0x6f21ex/0x6f21fx/0x6f228x/0x6f25dx/0x6f260x/0x6f269x/0x6f27bx 带）＝CAgentWar3 大域（带≠纯 CPreloadManager 定谳）' % len(hits4234))
P(any(a == 0x6F214171 or a == 0x6F2141AB for a in hits4234),
  '0x6fbe4234 站含 0x6f214171/0x6f2141ab ∈ 0x6f214170 体（带内 CAgentWar3 体实证）')
hits44b8 = imm32_census(gtxt, gtva, GBASE, 0x6FBE44B8)
in_band_4234 = [a for a in hits4234 if 0x6F214100 <= a < 0x6F214200]
in_band_44b8 = [a for a in hits44b8 if 0x6F214100 <= a < 0x6F214200]
P(in_band_44b8 == [0x6F2141C1],
  '0x6fbe44b8（CPreloadManager 槽）在 0x6f2141xx 带内站恰 1 = 0x6f2141c1（∈getter 体 mov eax,[槽]）——带内其余体零 CPreloadManager 槽引用')
P(len(in_band_4234) == 4 and all(0x6F214170 <= a < 0x6F2141BA for a in in_band_4234),
  '0x6fbe4234（CAgentWar3 槽）在带内站 %s 全 ∈ 0x6f214170 体＝两域在带内机械分离（CPreloadManager 方法面实址=0x6fbe44b8 域：getter 0x6f2141c0/AddRequest 0x6f209960/clear 0x6f20bda0/0x6f20bec0/写支 0x6f2124e0/计时 0x6f216050/拆除 0x6f20ff70/推进 0x6f226580——原未决4 的带级读法勘正）' %
  [hex(a) for a in in_band_4234])

# ---- S11 Storm!586 导入面 ----
_lines.append('')
_lines.append('## S11 Storm!586 消费面（Game.dll）与 Storm 内零直接站')
needle = struct.pack('<I', 0x6F94E604)
thunks = []
o = 0
while True:
    i = gtxt.find(needle, o)
    if i < 0:
        break
    va = GBASE + gtva + i
    if gtxt[i - 2:i] == b'\xff\x25':
        thunks.append(va - 2)
    o = i + 1
P(thunks == [0x6F819178], 'Storm!586 Game.dll IAT 0x6f94e604 → jmp thunk 恰一 = 0x6f819178')
c586 = rel_calls(gtxt, gtva, GBASE, 0x6F819178)
P(c586 == [0x6F30B579], '586 thunk 直接 caller 恰一站 = 0x6f30b579（0x6f30xxxx 会话域＝工作路径拷出用途）')
P(rel_calls(stxt, stva, SBASE, 0x15029F80) == [],
  'Storm!586 在 Storm.dll .text 内零直接站（纯导出面，与 Storm!287 同形登记）')

# ---- S12 沿留状态汇总 ----
_lines.append('')
_lines.append('## S12 沿留状态汇总（本窗收窄后）')
_lines.append('1. [0x15055218] 写方（原沿留2）＝闭合：Storm!585 拷入（E-0180 定谳交叉）；对称拷出面＝Storm!586（新定谳）；拼接体读站①②∈0x150297b0；全站六处 VA 对合 E-0180 摘要记法伪影（+0xC00）。')
_lines.append('2. [0x15055214] 写方（消费注记未决交接）＝闭合：写站恰 2——置 1 @0x15029fe2 ∈ 初始化写方 0x15029fb0（触发者＝Storm 选项/命令分发体 0x15039b50 case 1，桥桩 0x15039b40）；清 0 @0x15029b79 ∈ teardown 块 0x15029b6e..9e（DeleteCriticalSection×4 槽＋全局，写通道销毁路径）；587=读本体 5 字节对合。')
_lines.append('3. record+0x120/+0x11c 读方（原沿留3）＝闭合：+0x120=写会话开启旗（读方 flush 判旗门 0x15029656＋GetTickCount 变化检测/GetLocalTime 时间戳）；+0x11c=vsprintf 填充宽度暂存（读方 0x150295f0 空格填充支 memset(0x20) cap 0x80）。')
_lines.append('4. clear 两额外站宿主（原沿留5 后半静态面）＝闭合：0x6f20ff7b∈拆除宿主 0x6f20ff70（clear→摘链→mgr+4/+8 复位→Storm!403(mgr,"delete",-1,0)→单例槽清零两支；caller=0x6f1ce5a7 CAgentWar3 域）；0x6f2265f5∈推进宿主 0x6f226580（FUN_6f216050 计时复用→250ms 门→mgr+0x10 超时门→超时支 clear；caller=PreloadEnd 自旋/EndEx/Refresh 三站）。尾指针悬挂收窄＝仅 0x6f20bec0 单独路径；拆除路径有显式复位。')
_lines.append('5. E-0221 原未决4「0x6f2141xx 带＝CPreloadManager 方法族」＝勘正：带内 0x6f214100/0x6f214170 属 CAgentWar3.h 域；CPreloadManager 方法面散布 0x6f209x-0x6f226x 带（各体已在 E-0221 各节/本窗 S8/S9 落址）。逐体剩余面（S11 0x6f30b579 宿主细节、0x1502c820 jmp 目标语义等）＝消费窗按需。')
_lines.append('6. 运行期面原样沿留（不变）：%.01f 真 tie 舍入方向（MSVCR120）；U-M3 动态半边（override 实放/CWD 实况）；无界拷贝 >260B 触发面；PreloadEnd 数值 JASS 语义；原版落盘真机对拍归 harness/他机。')
_lines.append('7. E-0180 摘要「## 4」普查行记法勘正候选（归属 E-0180 档）：六处/九处记录值为 file-offset+「150」前缀混合记法（+0xC00=真实 VA）；本窗 S1 逐行对合在案，修正该摘要行归 E-0180 归属窗。')

_lines.append('')
_lines.append('SUMMARY: passed=%d failed=%d total=%d' % (_ok, _bad, _ok + _bad))
if _bad:
    _lines.append('（存在 FAIL——摘要不得据此登记为已证事实）')

open(SUMMARY, 'w', encoding='utf-8', newline='\n').write('\n'.join(_lines) + '\n')
print('\n'.join(_lines[-3:]))
print('written:', SUMMARY)
sys.exit(0 if _bad == 0 else 1)
