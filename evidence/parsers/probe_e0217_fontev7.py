"""probe_e0217_fontev7.py — E-0217 增补（FONT-EV7）·同窗自任接续刀 v1（2026-12-17 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
两面（FONT-EV6 增补尾「未决沿留」(1)(3)）：
  ⑦ 重排前置门 FUN_6f0d6fb0(font,文本)（dee20/dee80 失效旗消费体内调用，FONT-EV6②）——逐字节实录：text[0] 只作
     空串判别（空→返 1）；自 text[1] 起，非换行字节经 movsx 符号扩展作键在 cache#3（TSHashTable<CHARCODEDESC>）
     桶链查 cell（表未建 mask==-1→返 0；未命中→返 0），查尽（含结尾 NUL→键 0）返 1。caller 恰 2
     （dee20@0x6f0dee3b／dee80@0x6f0deea5）。模型十一向量手推对拍。
  ⑧ 静态 TSExplicitList 五连全景（.data 0x6fb66574 起；每链 CRT 初始化器写 bwd=~&fwd 并 atexit 登记析构）：
     ① 0x6fb66574 A=0   TEXTLINETEXTURE 空闲链（弹出 FUN_6f0dd700／回收 FUN_6f0decc0 尾段／析构 0x6f944390）
     ② 0x6fb66580 A=0   行记录 0x18B 空闲链（FONT-EV6③ 在档）
     ③ 0x6fb6658c A=0   CGxString 空闲链（FONT-EV6 在档）
     ④ 0x6fb66598 A=0   CGxString 全局活链（FONT-EV6 在档）
     ⑤ 0x6fb665a8 A=0x18 STRINGVIEWMATRICES 全局链（0x90B，TD .?AUSTRINGVIEWMATRICES@@；ctor FUN_6f0d46b0；按键=字符：
       全局哈希 0x6fbbd360 命中即返，否则链弹出或 Storm 0x90〔FUN_6f0d9580〕；还链 FUN_6f0d75e0〔表移除→头插〕；
       全链清空 FUN_6f0d72d0；关停段 FUN_6f0da310）
     关停体 FUN_6f0cf420（无序言·call 直起）串行释放 ⑤→③→①→②。
站断言＝字节级钉值（生成器入口对齐解码真字节）＋整段体界 sha256；双跑同 sha256。
用法：python -I probe_e0217_fontev7.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM, X86_REG_EBP, X86_REG_ESP

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0217-fontev7.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()

e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True
M32 = 0xFFFFFFFF


def sgn(v):
    return v - (1 << 32) if v & 0x80000000 else v


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def u32(va):
    return struct.unpack("<I", bytes_at(va, 4))[0]


def cstr(va, m=96):
    b = bytes_at(va, m)
    return None if b is None else b.split(b"\0")[0].decode("latin1")


def rtti_name(vt):
    col = u32(vt - 4)
    td = u32(col + 0xC)
    return cstr(td + 8)


def at(va, hexstr, what):
    b = bytes_at(va, len(hexstr) // 2)
    check(b is not None and b.hex() == hexstr, "%s @0x%08x = %s" % (what, va, hexstr))


def find_callers(target):
    """E8+E9 rel32 direct sites (lesson 35), ascending."""
    out = []
    pos = T_RAW
    end = T_RAW + T_N
    while pos < end - 5:
        op = data[pos]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", data, pos + 1)[0]
            site = T_VA + (pos - T_RAW)
            if site + 5 + rel == target:
                out.append((site, "E8" if op == 0xE8 else "E9"))
        pos += 1
    return out


def dword_refs(target):
    """dword == target in non-.text sections (lesson 90 fourth channel)."""
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        if name == ".text":
            continue
        for k in range(min(vsize, rsize) // 4):
            if struct.unpack_from("<I", data, raw + 4 * k)[0] == target:
                out.append(sva + 4 * k)
    return sorted(out)


def callers_eq(fn, expect, what):
    check(find_callers(fn) == expect, "%s E8/E9 caller 全谱 = %s" % (what, ["0x%08x/%s" % (a, k) for a, k in expect]))


def no_refs(fn, what):
    check(find_callers(fn) == [] and dword_refs(fn) == [], "%s 静态零引用（E8/E9=0 ∧ 非 .text dword=0）" % what)


check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

say("")
say("### S0 类型名（RTTI/TD 串·PE 直读）")
for vt, nm in [(0x6F95D640, ".?AV?$TSHashTable@UGLYPHBITMAPDATA@@VHASHKEY_NONE@@@@"), (0x6F95D654, ".?AV?$TSHashTable@UCHARCODEDESC@@VHASHKEY_NONE@@@@"),
               (0x6F95D668, ".?AV?$TSHashTable@UKERNNODE@@VKERNINGHASHKEY@@@@"), (0x6F95D67C, ".?AV?$TAllocatorHashTable@UKERNNODE@@VKERNINGHASHKEY@@$0IA@@@")]:
    check(rtti_name(vt) == nm, "vft 0x%08x → COL→TD→名 = %s" % (vt, nm))
for va, nm in [(0x6FB7DF74, ".?AUCHARCODEDESC@@"), (0x6FB7DE00, ".?AUCGxString@@"), (0x6FB7E058, ".?AUTEXTURECACHEROW@@")]:
    check(cstr(va) == nm, "TD 0x%08x = %s" % (va, nm))
check(bytes_at(0x6F95D6C4, 15) == b"GxuFontUtil.cpp", "0x6f95d6c4 串 = 'GxuFontUtil.cpp'（Storm 分配/释放文件 tag）")
check(bytes_at(0x6F771F86, 6).hex() == "ff251ce4946f", "0x6f771f86 = jmp [0x6f94e41c]（MSVCR120!ceil thunk，E-0217 FONT-EV4⑤ 在档）")

# ---------------------------------------------------------------- 站钉（生成器出口令对齐真字节）
RANGES = [
    (0x6F0D6FB0, 0x6F0D701F, '409bbcbf1a2dc7281961f1c5a335cb99b2cbdc5b954c6cd0c58587abfef61fa3', [
        (0x6F0D6FB6, '8b7508', 'esi=文本（char*）'),
        (0x6F0D6FBA, '8bf9', 'edi=CGxFont（this）'),
        (0x6F0D6FBF, '803e00', 'cmp byte [esi],0（空串）'),
        (0x6F0D6FC2, '744c', 'je→返 1'),
        (0x6F0D6FC4, '8a5e01', 'bl=下一字节'),
        (0x6F0D6FC7, '8d7601', 'esi++'),
        (0x6F0D6FCA, '80fb0a', 'cmp bl,0xa（换行）'),
        (0x6F0D6FCD, '743d', 'je 跳过（不查）'),
        (0x6F0D6FCF, '8b4768', 'eax=[font+0x68]（cache#3 mask）'),
        (0x6F0D6FD2, '0fbed3', 'movsx edx,bl（★字节符号扩展作键）'),
        (0x6F0D6FD5, '83f8ff', 'cmp eax,-1'),
        (0x6F0D6FD8, '7424', 'je 返 0（表未建）'),
        (0x6F0D6FDA, '23c2', 'and eax,edx（桶号）'),
        (0x6F0D6FDF, '8b4760', 'eax=[font+0x60]（桶数组）'),
        (0x6F0D6FE2, '8d3c88', 'edi=&桶[idx]'),
        (0x6F0D6FE5, '8b4708', 'eax=[桶+8]（头 bwd）'),
        (0x6F0D6FE8, '85c0', 'test eax,eax'),
        (0x6F0D6FEA, '7e12', 'jle 未命中'),
        (0x6F0D6FF0, '3910', 'cmp [eax],edx（键==字符）'),
        (0x6F0D6FF2, '7415', 'je 命中→下一字符'),
        (0x6F0D6FF4, '8b0f', 'ecx=[桶]（A=4）'),
        (0x6F0D6FF6, '8b440104', 'eax=[A+id+4]（沿 bwd 走桶链）'),
        (0x6F0D6FFC, '7ff2', 'jg 续'),
        (0x6F0D7000, '33c0', 'xor eax,eax（未命中→返 0）'),
        (0x6F0D7006, 'c20400', 'ret 4'),
        (0x6F0D7009, '8b7dfc', 'edi=font（恢复）'),
        (0x6F0D700C, '84db', 'test bl,bl'),
        (0x6F0D700E, '75b4', 'jne 下一字符'),
        (0x6F0D7012, 'b801000000', 'mov eax,1（全命中→返 1）'),
        (0x6F0D701B, 'c20400', 'ret 4'),
    ]),
    (0x6F0DD700, 0x6F0DD761, 'e343ff29968ea3cde1237bd055b4d44f9f33a7254b7902fbaa8ab5c90c728fb7', [
        (0x6F0DD701, '8b357c65b66f', 'esi=[0x6fb6657c]（TEXTLINETEXTURE 空闲链 bwd）'),
        (0x6F0DD709, '7e33', 'jle→回落分配'),
        (0x6F0DD70B, '8b16', 'edx=[esi]（fwd）'),
        (0x6F0DD70F, '7429', 'je 原样返回'),
        (0x6F0DD711, '8b4e04', 'ecx=[esi+4]（bwd id）'),
        (0x6F0DD718, 'f7d1', 'not ecx（哨兵→头框）'),
        (0x6F0DD71C, '8bc6', 'mov eax,esi'),
        (0x6F0DD71E, '2b4204', 'sub eax,[edx+4]（A 反推）'),
        (0x6F0DD721, '03c8', 'add ecx,eax'),
        (0x6F0DD723, '8911', '[ecx]=edx（prev.fwd=next）'),
        (0x6F0DD725, '8b16', 'edx=[esi]'),
        (0x6F0DD727, '8b4e04', 'ecx=[esi+4]'),
        (0x6F0DD72A, '894a04', '[edx+4]=ecx（★算址写 next.bwd）'),
        (0x6F0DD72D, 'c70600000000', '[esi]=0'),
        (0x6F0DD733, 'c7460400000000', '[esi+4]=0'),
        (0x6F0DD73A, '8bc6', 'eax=对象（快路返回）'),
        (0x6F0DD73D, 'c3', 'ret'),
        (0x6F0DD740, '68460a0000', 'push 0xa46（行号·回落分配）'),
        (0x6F0DD74A, '6a78', 'push 0x78（TEXTLINETEXTURE 尺寸）'),
        (0x6F0DD74C, 'e8d72e0400', 'call Storm alloc'),
        (0x6F0DD758, 'e9f36fffff', 'jmp d4750（尾跳 ctor）'),
        (0x6F0DD760, 'c3', 'ret（分配失败返 0）'),
    ]),
    (0x6F0DECC0, 0x6F0DED46, '7f6d4836b9e9eef3a838d596105bcef13776a210b325e5d1286005eb9a568c72', [
        (0x6F0DECC4, '6a00', 'push 0'),
        (0x6F0DECC6, '8d4e08', 'ecx=&组+8'),
        (0x6F0DECC9, 'e8c2170000', 'call e0490（组容器清）'),
        (0x6F0DECE4, '8d4e38', 'ecx=&组+0x38'),
        (0x6F0DECE7, 'e894160000', 'call e0380'),
        (0x6F0DECEE, 'c7464c00000000', '[组+0x4c]=0'),
        (0x6F0DECF5, 'ba7865b66f', 'edx=0x6fb66578（TEXTLINETEXTURE 空闲链头框）'),
        (0x6F0DECFA, '0f45d6', 'cmovne edx,esi（框=节点基·A=0）'),
        (0x6F0DECFD, '8b3a', 'edi=[edx]'),
        (0x6F0DED15, '8939', '[ecx]=edi'),
        (0x6F0DED1C, '894104', '[edi+4]=prev'),
        (0x6F0DED1F, 'c70200000000', '[edx]=0'),
        (0x6F0DED25, 'c7420400000000', '[edx+4]=0'),
        (0x6F0DED2C, '8b0d7865b66f', 'ecx=[0x6fb66578]（空闲链头）'),
        (0x6F0DED32, '890a', '[edx]=头（★回收头插）'),
        (0x6F0DED35, '8b4104', 'eax=[头+4]'),
        (0x6F0DED38, '894204', '[edx+4]=头.bwd'),
        (0x6F0DED3B, '897104', '[头+4]=组 id（头=头框时即写 [0x6fb6657c]）'),
        (0x6F0DED3E, '89157865b66f', '[0x6fb66578]=组'),
        (0x6F0DED45, 'c3', 'ret'),
    ]),
    (0x6F0D9580, 0x6F0D969E, 'fc3bbbc4144bfaa63db9fb861afd8b17021a9aad4bbb1f4a1074323990aae3b7', [
        (0x6F0D9580, 'a184d3bb6f', 'eax=[0x6fbbd384]（全局表 mask）'),
        (0x6F0D9586, '8bf9', 'edi=ecx（字符键）'),
        (0x6F0D958B, '7423', 'cmp eax,-1'),
        (0x6F0D958D, '23c7', 'and eax,edi'),
        (0x6F0D9592, 'a17cd3bb6f', 'eax=[0x6fbbd37c]（全局表桶数组）'),
        (0x6F0D9597, '8b4c9008', 'ecx=[桶+8]（头 bwd）'),
        (0x6F0D95A2, '3939', 'cmp [ecx],edi（键==字符）'),
        (0x6F0D95A4, '7433', 'je 命中→返回节点'),
        (0x6F0D95A6, '8b02', 'eax=[桶]（A）'),
        (0x6F0D95A8, '8b4c0804', 'ecx=[A+id+4]（沿 bwd）'),
        (0x6F0D95B2, '8b35b065b66f', 'esi=[0x6fb665b0]（★STRINGVIEWMATRICES 链 bwd）'),
        (0x6F0D95BA, '7e53', 'jle→回落分配'),
        (0x6F0D95BC, '8b15a865b66f', 'edx=[0x6fb665a8]（A=0x18）'),
        (0x6F0D95C2, '03d6', 'add edx,esi（框=节点+0x18）'),
        (0x6F0D95C4, '8b1a', 'ebx=[框]（fwd）'),
        (0x6F0D95C8, '0f84bc000000', 'je 原样返回'),
        (0x6F0D95DD, '8bc2', 'mov eax,edx'),
        (0x6F0D95DF, '2b4304', 'sub eax,[ebx+4]（A 反推）'),
        (0x6F0D95E2, '03c8', 'add ecx,eax'),
        (0x6F0D95E4, '8919', '[ecx]=ebx'),
        (0x6F0D95ED, '894104', '[ebx+4]=prev（★算址写）'),
        (0x6F0D95F0, 'b960d3bb6f', 'ecx=0x6fbbd360（全局表）'),
        (0x6F0D95F5, 'c70200000000', '[框]=0'),
        (0x6F0D95FB, 'c7420400000000', '[框+4]=0'),
        (0x6F0D9602, 'e869270000', 'call dbd70（表插入）'),
        (0x6F0D9607, '893e', '[esi]=edi（键=字符）'),
        (0x6F0D9609, '8bc6', 'eax=节点'),
        (0x6F0D960E, 'c3', 'ret'),
        (0x6F0D960F, '6a08', 'push 8'),
        (0x6F0D9611, '6afe', 'push -2'),
        (0x6F0D9613, '68c8dfb76f', 'push TD STRINGVIEWMATRICES'),
        (0x6F0D9618, '6890000000', 'push 0x90（尺寸）'),
        (0x6F0D961D, 'e806700400', 'call Storm alloc'),
        (0x6F0D9628, 'e883b0ffff', 'call d46b0（ctor）'),
        (0x6F0D9633, '8b15a865b66f', 'edx=[0x6fb665a8]'),
        (0x6F0D9639, '03d6', 'add edx,esi'),
        (0x6F0D963F, 'baac65b66f', 'edx=0x6fb665ac（空链→头框）'),
        (0x6F0D9644, '8b1a', 'ebx=[框]'),
        (0x6F0D965C, '8919', '[ecx]=ebx'),
        (0x6F0D9663, '894104', '[ebx+4]=prev'),
        (0x6F0D9666, 'c70200000000', '[框]=0'),
        (0x6F0D966C, 'c7420400000000', '[框+4]=0'),
        (0x6F0D9673, '8b0dac65b66f', 'ecx=[0x6fb665ac]（链头 fwd）'),
        (0x6F0D9679, '890a', '[edx]=头（★头插进链）'),
        (0x6F0D967E, '894204', '[edx+4]=头.bwd'),
        (0x6F0D9681, '897104', '[头+4]=节点 id'),
        (0x6F0D9684, '8915ac65b66f', '[0x6fb665ac]=框'),
        (0x6F0D968C, 'b960d3bb6f', 'ecx=0x6fbbd360'),
        (0x6F0D9691, 'e8da260000', 'call dbd70'),
        (0x6F0D9696, '893e', '[esi]=edi（键=字符）'),
        (0x6F0D969D, 'c3', 'ret'),
    ]),
    (0x6F0D75E0, 0x6F0D7671, 'bad12006394a113b6b55cf07810f1bad335eb12f9db1d3cbf1a7a801de45fd41', [
        (0x6F0D75E0, 'a184d3bb6f', 'eax=[0x6fbbd384]（全局表 mask）'),
        (0x6F0D75E5, '83f8ff', 'cmp eax,-1'),
        (0x6F0D75E8, '0f8482000000', 'je 退出（表未建）'),
        (0x6F0D75EE, '23c1', 'and eax,ecx'),
        (0x6F0D75F4, 'a17cd3bb6f', 'eax=[0x6fbbd37c]'),
        (0x6F0D75F9, '8b749008', 'esi=[桶+8]'),
        (0x6F0D7604, '390e', 'cmp [esi],ecx（键==字符）'),
        (0x6F0D7606, '740c', 'je 命中'),
        (0x6F0D7608, '8b02', 'eax=[桶]'),
        (0x6F0D760A, '8b743004', 'esi=[A+esi+4]'),
        (0x6F0D7613, 'c3', 'ret（未命中→不还）'),
        (0x6F0D7616, 'b960d3bb6f', 'ecx=0x6fbbd360'),
        (0x6F0D761B, 'e850950000', 'call e0b70（表移除）'),
        (0x6F0D7620, '8b15a865b66f', 'edx=[0x6fb665a8]（A=0x18）'),
        (0x6F0D7626, '03d6', 'add edx,esi（框=节点+0x18）'),
        (0x6F0D7628, '8b3a', 'edi=[框]'),
        (0x6F0D7640, '8939', '[ecx]=edi'),
        (0x6F0D7647, '894104', '[edi+4]=prev'),
        (0x6F0D764A, 'c70200000000', '[框]=0'),
        (0x6F0D7650, 'c7420400000000', '[框+4]=0'),
        (0x6F0D7657, '8b0dac65b66f', 'ecx=[0x6fb665ac]（链头 fwd）'),
        (0x6F0D765D, '890a', '[框]=头（★还链头插）'),
        (0x6F0D7660, '8b4104', 'eax=[头+4]'),
        (0x6F0D7663, '894204', '[框+4]=头.bwd'),
        (0x6F0D7666, '897104', '[头+4]=节点 id'),
        (0x6F0D7669, '8915ac65b66f', '[0x6fb665ac]=框'),
        (0x6F0D7670, 'c3', 'ret'),
    ]),
    (0x6F0D72D0, 0x6F0D7391, '8478cbdba9c32743d87a2aa78f51243db792458be2b8b5e878daf2c8576166ba', [
        (0x6F0D72D5, '8b5308', 'edx=[ctr+8]（链 bwd 端起）'),
        (0x6F0D72DA, '0f8ead000000', 'jle 退出'),
        (0x6F0D72E0, '8b7a18', 'edi=[edx+0x18]（节点 +0x18 框 fwd）'),
        (0x6F0D72F2, '8d4218', 'lea eax,[edx+0x18]（A 反推）'),
        (0x6F0D7305, 'c7421800000000', '[edx+0x18]=0'),
        (0x6F0D730C, 'c7421c00000000', '[edx+0x1c]=0'),
        (0x6F0D7313, '8b7a0c', 'edi=[edx+0xc]（表级链框）'),
        (0x6F0D7338, 'c7420c00000000', '[edx+0xc]=0'),
        (0x6F0D733F, 'c7421000000000', '[edx+0x10]=0'),
        (0x6F0D7346, '8b7a04', 'edi=[edx+4]（桶链框）'),
        (0x6F0D736B, 'c7420400000000', '[edx+4]=0'),
        (0x6F0D7372, 'c7420800000000', '[edx+8]=0'),
        (0x6F0D737D, '68c8dfb76f', 'push TD STRINGVIEWMATRICES'),
        (0x6F0D7383, 'e846920400', 'call Storm free'),
        (0x6F0D7388, 'e948ffffff', 'jmp 72d5（循环）'),
        (0x6F0D7390, 'c3', 'ret'),
    ]),
    (0x6F0DA310, 0x6F0DA341, '367a39a73692cf90bbaa36ea15a9a3b1d730d1d380b7fdd4b6f55c6c4e10a261', [
        (0x6F0DA310, 'b9a865b66f', 'ecx=0x6fb665a8（STRINGVIEWMATRICES 链头）'),
        (0x6F0DA315, 'e8b6cfffff', 'call d72d0（清空全链）'),
        (0x6F0DA31E, '68a0ddb76f', 'push TD 0x6fb7dda0'),
        (0x6F0DA323, 'b9d0a1bb6f', 'ecx=0x6fbba1d0'),
        (0x6F0DA328, 'e8c32df7ff', 'call 0x6f04d0f0（容器关停）'),
        (0x6F0DA331, '68b0dfb76f', 'push TD 0x6fb7dfb0'),
        (0x6F0DA336, 'b9bca1bb6f', 'ecx=0x6fbba1bc'),
        (0x6F0DA33B, 'e8b02df7ff', 'call 0x6f04d0f0'),
        (0x6F0DA340, 'c3', 'ret'),
    ]),
    (0x6F0D46B0, 0x6F0D4749, '162fe376f16b70b16935eac0a1f756847b47220d69ef5d9ab8d30f082765a801', [
        (0x6F0D46B3, 'c7460400000000', '[+4]=0（桶链 fwd）'),
        (0x6F0D46BA, '8d4e20', 'ecx=&this+0x20'),
        (0x6F0D46BD, 'c7460800000000', '[+8]=0（桶链 bwd）'),
        (0x6F0D46C4, 'c7460c00000000', '[+0xc]=0（表级链 fwd）'),
        (0x6F0D46CB, 'c7461000000000', '[+0x10]=0（表级链 bwd）'),
        (0x6F0D46D2, 'c7461800000000', '[+0x18]=0（全局链 fwd）'),
        (0x6F0D46D9, 'c7461c00000000', '[+0x1c]=0（全局链 bwd）'),
        (0x6F0D46E0, 'e80bc4ffff', 'call d0af0（+0x20 矩阵 ctor）'),
        (0x6F0D46E5, 'c746600000803f', '[+0x60]=1.0'),
        (0x6F0D46EE, 'c7466400000000', '[+0x64]=0'),
        (0x6F0D46F5, 'c7466800000000', '[+0x68]=0'),
        (0x6F0D46FC, 'c7466c00000000', '[+0x6c]=0'),
        (0x6F0D4703, 'c746700000803f', '[+0x70]=1.0'),
        (0x6F0D470A, 'c7467400000000', '[+0x74]=0'),
        (0x6F0D4711, 'c7467800000000', '[+0x78]=0'),
        (0x6F0D4718, 'c7467c00000000', '[+0x7c]=0'),
        (0x6F0D471F, 'c786800000000000803f', '[+0x80]=1.0'),
        (0x6F0D4729, 'c7868400000000000000', '[+0x84]=0'),
        (0x6F0D4733, 'c7868800000000000000', '[+0x88]=0'),
        (0x6F0D473D, 'c7868c00000000000000', '[+0x8c]=0'),
        (0x6F0D4748, 'c3', 'ret'),
    ]),
    (0x6F944390, 0x6F9443E1, 'cfbe13ef8c203fae3c74e044eef14866b130b73f25d550243bcfb72940783ec6', [
        (0x6F944390, 'b97465b66f', '静态析构：ecx=0x6fb66574（TEXTLINETEXTURE 空闲链头）'),
        (0x6F944395, 'e816cc79ff', 'call e0fb0（摘清）'),
        (0x6F94439A, '8b157865b66f', 'edx=[0x6fb66578]'),
        (0x6F9443CC, 'c7057865b66f00000000', '[0x6fb66578]=0'),
        (0x6F9443D6, 'c7057c65b66f00000000', '[0x6fb6657c]=0'),
        (0x6F9443E0, 'c3', 'ret'),
    ]),
    (0x6F9444B0, 0x6F944501, 'e8ed961080463a9e535f8e674535894f47de72fcacdc20b796627cd4e7dace6a', [
        (0x6F9444B0, 'b9a865b66f', '静态析构：ecx=0x6fb665a8（STRINGVIEWMATRICES 链头）'),
        (0x6F9444B5, 'e8a6ca79ff', 'call e0f60（摘清）'),
        (0x6F9444BA, '8b15ac65b66f', 'edx=[0x6fb665ac]'),
        (0x6F9444EC, 'c705ac65b66f00000000', '[0x6fb665ac]=0'),
        (0x6F9444F6, 'c705b065b66f00000000', '[0x6fb665b0]=0'),
        (0x6F944500, 'c3', 'ret'),
    ]),
    (0x6F003200, 0x6F003218, '0a5f8f56f5092083a507035cac71801b8998319038741afe282fafa3430fb47c', [
        (0x6F003200, 'b8ac65b66f', 'CRT 初始化器：eax=&0x6fb665ac（STRINGVIEWMATRICES 链头框）'),
        (0x6F003205, 'f7d0', 'not eax'),
        (0x6F003207, '68b044946f', 'push 静态析构 0x6f9444b0'),
        (0x6F00320C, 'a3b065b66f', '[0x6fb665b0]=~头框（空态）'),
        (0x6F003211, 'e809e07600', 'call atexit'),
        (0x6F003217, 'c3', 'ret'),
    ]),
    (0x6F0CF420, 0x6F0CF4E9, 'b88d60e6a6bb81f341394d27e67dc0052ae848dbf4d5565a2c40e8d5d66e8d1e', [
        (0x6F0CF420, 'e8ebae0000', '关停体入口（无序言·call 直起）：call da310（清 STRINGVIEWMATRICES 链与两容器）'),
        (0x6F0CF425, '56', 'push esi'),
        (0x6F0CF426, '8b35a065b66f', 'esi=[0x6fb66594]（CGxString 空闲链）'),
        (0x6F0CF4A2, '8b357c65b66f', 'esi=[0x6fb6657c]（TEXTLINETEXTURE 空闲链）'),
        (0x6F0CF4C4, 'b98065b66f', 'ecx=0x6fb66580（行记录空闲链头）'),
        (0x6F0CF4C9, 'e882f2ffff', 'call ce750（释放全部空闲行记录）'),
        (0x6F0CF4E8, 'c3', 'ret'),
    ]),
    (0x6F0DA870, 0x6F0DB0BA, 'b13e886631badb70356c29ad7d3e4125d435f38d836d3b4f85ad48cc0284a33c', [
        (0x6F0DABB0, '85db', '发射环：test ebx,ebx（剩余字节数为 0→退出）'),
        (0x6F0DABB2, '0f84ef040000', 'je 退出（★结尾 NUL 不入环）'),
        (0x6F0DABE0, 'e89bdbffff', 'call d8780（取下一字符并步进）'),
        (0x6F0DABF0, '83e800', 'sub eax,0（控制码 0）'),
        (0x6F0DABF9, '48', 'dec eax（控制码 1）'),
        (0x6F0DAC00, '48', 'dec eax（控制码 2）'),
        (0x6F0DAC07, 'ff75b4', 'push [ebp-0x4c]（字符码）'),
        (0x6F0DAC0A, '8b4f44', 'ecx=[edi+0x44]（font）'),
        (0x6F0DAC0D, 'e8fe240000', 'call dd110（取 cell）'),
        (0x6F0DAC27, '8b482c', 'ecx=[cell+0x2c]（槽号）'),
        (0x6F0DAC2A, 'ba01000000', 'edx=1'),
        (0x6F0DAC32, 'd3e2', 'shl edx,cl'),
        (0x6F0DAC34, '0910', 'or [eax],edx（★槽位掩码出参累加＝d7e30 的 +0x7c 源）'),
    ]),
]

SECTION = {
    0x6F0D6FB0: "### 面⑦ 重排前置门 FUN_6f0d6fb0(font,文本)＝逐字节查 cache#3 是否每字都有 cell（FONT-EV6 未决(1) 销案）",
    0x6F0DD700: "### 面⑧ 静态链族余两条：TEXTLINETEXTURE 空闲链（头 0x6fb66574，A=0）弹出/回收",
    0x6F0D9580: "面⑧ STRINGVIEWMATRICES 全局链（头 0x6fb665a8，★A=0x18）：按键=字符取（全局哈希 0x6fbbd360 命中→否则链弹出/Storm 0x90）",
    0x6F0D75E0: "面⑧ STRINGVIEWMATRICES 还链（表移除→头插）/全链清空 d72d0",
    0x6F0DA310: "面⑧ STRINGVIEWMATRICES ctor 与关停/静态析构/初始化器",
    0x6F944390: "面⑧ 两链静态析构族（atexit）",
    0x6F0CF420: "面⑧ 关停体（无序言·call 直起；FONT-EV6 已钉其 0x6f0cf480 段）",
    0x6F0DA870: "面⑦ 附：发射环取 cell 与槽位掩码出参累加（d7e30 的 +0x7c 源；结尾 NUL 不入环）",
}
_PRINTED = set()
for lo, hi, sha, pins in RANGES:
    if lo in SECTION and lo not in _PRINTED:
        _PRINTED.add(lo)
        say("")
        say(SECTION[lo])
    b = bytes_at(lo, hi - lo)
    check(hashlib.sha256(b).hexdigest() == sha, "体界 [0x%08x,0x%08x) len=%d sha256=%s…" % (lo, hi, len(b), sha[:16]))
    for va, hx, lab in pins:
        at(va, hx, lab)

say("")
say("### C1 caller／引用普查（E8+E9 双码＋非 .text dword 第四通道）")
callers_eq(0x6F0D6FB0, [(0x6F0DEE3B, "E8"), (0x6F0DEEA5, "E8")], "FUN_6f0d6fb0（重排前置门：dee20/dee80 两消费体各 1 站）")
callers_eq(0x6F0DD700, [(0x6F0DF8C9, "E8")], "FUN_6f0dd700（TEXTLINETEXTURE 弹出体：FUN_6f0df830@0x6f0df8c9）")
callers_eq(0x6F0DECC0, [(0x6F0DEC56, "E8"), (0x6F0DF849, "E8")], "FUN_6f0decc0（行组释放体：回收 TEXTLINETEXTURE）")
callers_eq(0x6F0D9580, [(0x6F0DF1F7, "E8"), (0x6F0E07F8, "E8")], "FUN_6f0d9580（STRINGVIEWMATRICES 按键取）")
callers_eq(0x6F0D75E0, [(0x6F0D56D2, "E8"), (0x6F0D5914, "E8"), (0x6F0DEC03, "E9")], "FUN_6f0d75e0（STRINGVIEWMATRICES 按键还；E9 站＝FUN_6f0deb70 尾跳）")
callers_eq(0x6F0D72D0, [(0x6F0DA315, "E8")], "FUN_6f0d72d0（全链清空）")
callers_eq(0x6F0DA310, [(0x6F0CF420, "E8")], "FUN_6f0da310（关停段）")
callers_eq(0x6F0D46B0, [(0x6F0D9628, "E8"), (0x6F0DC1A8, "E8"), (0x6F0DD6D9, "E8")], "FUN_6f0d46b0（STRINGVIEWMATRICES ctor）")
callers_eq(0x6F0DBD70, [(0x6F0D9602, "E8"), (0x6F0D9691, "E8"), (0x6F0DB28D, "E8")], "FUN_6f0dbd70（全局表插入原语）")
callers_eq(0x6F0E0B70, [(0x6F0D761B, "E8")], "FUN_6f0e0b70（全局表移除原语）")
callers_eq(0x6F0CF420, [(0x6F175E15, "E9")], "FUN_6f0cf420（关停体：E9 尾跳站 0x6f175e15∈FUN_6f175d50）")
check(dword_refs(0x6F0CF420) == [], "FUN_6f0cf420 非 .text dword 引用 = 0")

say("")
say("### C2 静态链族五连全景（.data 0x6fb66574 起·PE 直读）")
HDRS = [(0x6FB66574, 0, "TEXTLINETEXTURE 空闲链"), (0x6FB66580, 0, "行记录 0x18B 空闲链"), (0x6FB6658C, 0, "CGxString 空闲链"),
        (0x6FB66598, 0, "CGxString 全局活链"), (0x6FB665A8, 0x18, "STRINGVIEWMATRICES 全局链")]
ok = True
for h, a, nm in HDRS:
    ok = ok and u32(h) == a and u32(h + 4) == h + 4 and u32(h + 8) == 0
    say("     头 0x%08x {A=0x%x, fwd=&self+4, bwd=0}（文件态）＝%s" % (h, u32(h), nm))
check(ok, "五连链头文件态全中：A∈{0,0,0,0,0x18}·fwd=&self+4·bwd=0（bwd 由各 CRT 初始化器写 ~&fwd）")
INITS = [(0x6F0031A0, 0x6FB66578, 0x6FB6657C, 0x6F944390), (0x6F0031C0, 0x6FB66584, 0x6FB66588, 0x6F9443F0), (0x6F003180, 0x6FB66590, 0x6FB66594, 0x6F944330),
         (0x6F0031E0, 0x6FB6659C, 0x6FB665A0, 0x6F944450), (0x6F003200, 0x6FB665AC, 0x6FB665B0, 0x6F9444B0)]
for ia, fwd, bwd, dtor in INITS:
    o = off(ia)
    tgt = ia + 22 + struct.unpack_from("<i", data, o + 18)[0]
    check(data[o] == 0xB8 and struct.unpack_from("<I", data, o + 1)[0] == fwd and data[o + 5:o + 7] == b"\xf7\xd0" and data[o + 7] == 0x68
          and struct.unpack_from("<I", data, o + 8)[0] == dtor and data[o + 12] == 0xA3 and struct.unpack_from("<I", data, o + 13)[0] == bwd
          and data[o + 17] == 0xE8 and tgt == 0x6F77121F and data[o + 22:o + 24] == b"\x59\xc3",
          "CRT 初始化器 0x%08x：mov eax,&0x%08x → not → push 静态析构 0x%08x → mov [0x%08x],eax → call atexit(0x6f77121f) → pop ecx; ret" % (ia, fwd, dtor, bwd))
for va, nm in [(0x6FB7DDC4, ".?AUTEXTLINETEXTURE@@"), (0x6FB7DFC8, ".?AUSTRINGVIEWMATRICES@@")]:
    check(cstr(va) == nm, "TD 0x%08x = %s" % (va, nm))
for d, bwd in [(0x6F9443D6, 0x6FB6657C), (0x6F9444F6, 0x6FB665B0)]:
    o = off(d)
    check(data[o:o + 2] == b"\xc7\x05" and struct.unpack_from("<I", data, o + 2)[0] == bwd and struct.unpack_from("<I", data, o + 6)[0] == 0,
          "静态析构清零站 0x%08x：mov [0x%08x],0" % (d, bwd))

say("")
say("### M1 重排前置门模型对拍（FUN_6f0d6fb0 逐句转录；期望值手推）")


def has_all_cells(cached_keys, text_bytes, mask):
    """cached_keys＝cache#3 中已有 cell 的键集；text_bytes＝含结尾 NUL 的文本字节串；mask＝[font+0x68]。
    逐句转录：text[0] 只作空串判别；自查 text[1] 起；非换行字节（含结尾 NUL）符号扩展后查键；查尽返 1。"""
    if text_bytes[0] == 0:
        return 1
    i = 0
    while True:
        b = text_bytes[i + 1]
        i += 1
        if b != 0x0A:
            c = b - 256 if b & 0x80 else b          # movsx
            if mask == -1:
                return 0
            if c not in cached_keys:                # 桶链走查未命中
                return 0
        if b == 0:
            return 1


VECS = [({65, 66, 67, 0}, b"AB\nC\x00", 3), ({65, 66, 67}, b"AB\nC\x00", 3), (set(), b"\x00", 3), (set(), b"\n\n\x00", 3),
        ({65}, b"A\x00", -1), ({0xB0, 0xA1}, b"\xb0\xa1\x00", 3), ({-95, 0}, b"\xb0\xa1\x00", 3),
        ({0}, b"A\x00", 3), ({65, 0}, b"AA\x00", 3), ({32, 65, 0}, b"A A\x00", 3), ({0}, b"A B\x00", 3)]
EXP = [1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0]
got = [has_all_cells(*v) for v in VECS]
check(got == EXP, "前置门十一向量（空串/纯换行/结尾 NUL 键 0 缺席/表未建/≥0x80 字节负键/首字节不查）= %s" % got)
say("     语义（字节实录）：返 1＝text[1]..text[n]（含结尾 NUL→键 0）各非换行字节在 cache#3 均有 cell；text[0] 不查；")
say("     键 0 的 cell 缺席时非空文本恒返 0 ⇒ dee20/dee80 的失效旗一置即重跑 d7e30（键 0 cell 是否出现＝运行期取值·他机）")

say("")
say("### 校验计数")
say("断言 %d 项：PASS %d / FAIL %d" % (COUNT[0] + COUNT[1], COUNT[0], COUNT[1]))
if COUNT[1]:
    say("!! 存在 FAIL 项——禁止 --write")
    print("\n".join(OUT))
    sys.exit(1)

body = "\n".join(OUT) + "\n"
sha = hashlib.sha256(body.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8") if os.path.exists(SUMMARY) else None
    if old is not None and old != body:
        print("!! 摘要与既有文件不一致——确定性破坏，拒绝覆写")
        sys.exit(1)
    with open(SUMMARY, "wb") as f:
        f.write(body.encode("utf-8"))
    print("WROTE %s (%d B) sha256=%s" % (SUMMARY, len(body.encode("utf-8")), sha))
elif "--check" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8")
    ok = old == body
    print("CHECK %s sha256=%s" % ("OK" if ok else "MISMATCH", sha))
    if not ok:
        sys.exit(1)
else:
    print(body)
    print("sha256=%s" % sha)
    print("(use --write / --check)")
