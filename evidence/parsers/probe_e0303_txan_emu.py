# probe_e0303_txan_emu.py -- E-0303 契约 11（TXAN 纹理动画矩阵消费端）「真实字节执行」对拍
#   （v1，2026-11-27 菜单台账第 62 轮取证窗 L2 续班）
#   承接：e0303.md 第 59 轮事实㉔（矩阵环 FUN_6f77c730）、事实㉕（层 +0x24＝纹理动画号）与落码契约第 11 条
#   「TXAN 纹理动画矩阵——消费端未证（阻塞）」、未决「矩阵如何作用于 UV（行向量·M 还是其逆、w 分量）」「KTAT 值域单位未判读」。
#   本件用 uc_emu32 执行 Game.dll 真实字节，闭合消费端整条链：
#     A. 身份：RTTI（CGxDeviceOpenGl／CGxDeviceD3d／CModel／CModelComplex_／CMaterialShared／CMaterial）与两设备虚表槽 23；
#     B. 钉值（线性可达逐指令）＋调用站扫描；
#     C. 环分配体 FUN_6f138ff0：30000 槽×0x30 字节每帧环（帧号＝设备 +0x38；帧内累计≥15000 触发让出体）对拍；
#     D. 查表体 FUN_6f139060；E. 层标签体 FUN_6f13c270；F. 通道计数体 FUN_6f137c80（16 组合）；
#     G. GL 后端装载链 FUN_6f13ac00→FUN_6f137cc0→FUN_6f0e3950→[设备+0x5c]→FUN_6f0f1150（真设备表、真体；OPENGL32 导入与
#        扩展过程指针以替身截获）随机例对拍＋复位体 FUN_6f13a9b0；
#     H. GL 作用式：glLoadMatrixf 的 16 浮点（列主序）乘 (u,v,0,1) ＝ 行向量 (u,v,1)·M3×4 取 x,y；
#     I. D3D9 后端槽 23 FUN_6f0ed840：IDirect3DDevice9::SetTransform(D3DTS_TEXTURE0+单元, D3DMATRIX)，与 GL 同值的独立通道；
#     J. 装载期建组记录 FUN_6f13ca00 → 逐层装载（合成材质 → 组记录／趟记录字段 → 矩阵或恒等）；
#     K. 语料：菜单 8 模型各层 UV 集号／旗标／纹理动画号 → 生效面；
#     L. 验收向量：MainMenu3d TXAN0／TXAN1、MainMenu3D_exp TXAN0 的矩阵环（全局钟 t）→ GL 16 浮点 → UV 作用读数。
#   确定性：固定种子；无时间戳；连续两次运行输出同 sha256。任一断言不过则不写摘要。
# 用法: python -I probe_e0303_txan_emu.py <Game.dll> <安装根目录> <输出摘要.txt>
import hashlib
import importlib.util
import math
import random
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


fb = _load("probe_e0303_flipbook_emu")
uc = fb.uc
pe = fb.pe
K = fb.K
KM = fb.KM
LF = _load("probe_e0297_logo_framepath")
GAME_SHA = pe.GAME_SHA
GSEQ_NONE = pe.GSEQ_NONE
E = {"ring_init": 0x6F1397C0, "ring_alloc": 0x6F138FF0, "lookup": 0x6F139060, "tag": 0x6F13C270, "reset": 0x6F13A9B0,
     "load_layer": 0x6F13AC00, "count": 0x6F137C80, "load_unit": 0x6F137CC0, "dev_load": 0x6F0E3950,
     "store16": 0x6F0E7140, "expand": 0x6F0D0A80, "gl23": 0x6F0F1150, "d3d23": 0x6F0ED840, "texarr": 0x6F0F16B0,
     "ctor_base": 0x6F121880, "ctor_complex": 0x6F1219C0, "flush": 0x6F0E2DF0, "caps": 0x6F0E2DA0,
     "create": 0x6F13CA00, "lay_ctor": 0x6F136AA0, "txring": 0x6F77C730}
G = {"dev": 0x6FBC5420, "ident": 0x6FB66E48, "flags": 0x6FBDA4D8, "nunits_cap": 0x6FBDA4E0, "caps_seen": 0x6FBDA4E4,
     "ring_hdr": 0x6FBC6BC8, "ring_ptr": 0x6FBC6BD0, "ring_cur": 0x6FBC6BE4, "frame_last": 0x6FBDA4CC,
     "frame_sum": 0x6FBDA4C8, "act": 0x6FBC5E88, "cact": 0x6FBC5E8C, "maxunits": 0x6FBC5E04}
VT_GL, VT_D3D = 0x6F95D960, 0x6F95D87C
STUB_ACT, STUB_CACT, STUB_SETX = 0x6F0ED93E, 0x6F0ED93F, 0x6F0ED940     # FUN_6f0ed840 尾后的 int3 填充位＝拦截地址（不执行）
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
N_RING, N_RAND, N_D3D, N_OPS = 4, 400, 100, 600
IDENT12 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
RING_SLOTS, RING_LIMIT, FRAME_QUOTA = 0x7530, 0x7530, 0x3A98
SITES = {      # 调用站（E8/E9 rel32；按地址升序）
    E["load_layer"]: [0x6F13A2EF, 0x6F13A421, 0x6F13A737],
    E["load_unit"]: [0x6F13AC21, 0x6F13AC2C, 0x6F13AC4E, 0x6F13AC61],
    E["ring_alloc"]: [0x6F12E989, 0x6F12FF17, 0x6F12FFC9],
    E["lookup"]: [0x6F12E9AE, 0x6F12FF21, 0x6F12FFD3, 0x6F137D19, 0x6F1386A6, 0x6F13A54F],
    E["dev_load"]: [0x6F0DC3D0, 0x6F0DF423, 0x6F137CD7, 0x6F137CFD, 0x6F137D2C, 0x6F13AA44, 0x6F2D7D8E, 0x6F87B04D, 0x6F87B0EF],
    E["store16"]: [0x6F0ED85C, 0x6F0F115E],
    E["expand"]: [0x6F0D2385, 0x6F0E3A71, 0x6F0E714F, 0x6F0ED99B, 0x6F0EDC37],
    E["gl23"]: [], E["d3d23"]: [],
    E["reset"]: [0x6F1381CD, 0x6F1382BD, 0x6F13964D, 0x6F139796, 0x6F139805, 0x6F139819],
    E["count"]: [0x6F13AC11], E["tag"]: [0x6F13CB45],
    E["ctor_complex"]: [0x6F120823, 0x6F12815F, 0x6F12A5F0],
    E["ctor_base"]: [0x6F120805, 0x6F1219C5, 0x6F128241, 0x6F12A426, 0x6F12A625],
    E["ring_init"]: [0x6F12A7D4], E["lay_ctor"]: [0x6F133C52, 0x6F13CAB4],
    E["texarr"]: [0x6F0F15E3, 0x6F0F15EE, 0x6F0F1606, 0x6F0F1611, 0x6F0F1629, 0x6F0F1634, 0x6F0F164C, 0x6F0F1657,
                  0x6F0F1678, 0x6F0F1683, 0x6F0F1AAD, 0x6F0F1AB8],
}
PINS = {
        0x6F138FF0: 'push esi',
        0x6F138FF1: 'mov esi, ecx',
        0x6F138FF3: 'test esi, esi',
        0x6F138FF5: 'jne 0x6f138ffc',
        0x6F138FF7: 'or eax, 0xffffffff',
        0x6F138FFA: 'pop esi',
        0x6F138FFB: 'ret ',
        0x6F138FFC: 'mov ecx, 1',
        0x6F139001: 'call 0x6f0e3510',
        0x6F139006: 'cmp eax, dword ptr [0x6fbda4cc]',
        0x6F13900C: 'je 0x6f139017',
        0x6F13900E: 'mov dword ptr [0x6fbda4cc], eax',
        0x6F139013: 'xor eax, eax',
        0x6F139015: 'jmp 0x6f13901c',
        0x6F139017: 'mov eax, dword ptr [0x6fbda4c8]',
        0x6F13901C: 'add eax, esi',
        0x6F13901E: 'mov dword ptr [0x6fbda4c8], eax',
        0x6F139023: 'cmp eax, 0x3a98',
        0x6F139028: 'jb 0x6f139039',
        0x6F13902A: 'call 0x6f0e2df0',
        0x6F13902F: 'mov dword ptr [0x6fbda4c8], 0',
        0x6F139039: 'mov ecx, dword ptr [0x6fbc6be4]',
        0x6F13903F: 'xor edx, edx',
        0x6F139041: 'lea eax, [ecx + esi]',
        0x6F139044: 'cmp eax, 0x7530',
        0x6F139049: 'cmova ecx, edx',
        0x6F13904C: 'mov eax, ecx',
        0x6F13904E: 'add ecx, esi',
        0x6F139050: 'mov dword ptr [0x6fbc6be4], ecx',
        0x6F139056: 'pop esi',
        0x6F139057: 'ret ',
        0x6F139060: 'cmp ecx, -1',
        0x6F139063: 'jne 0x6f139068',
        0x6F139065: 'xor eax, eax',
        0x6F139067: 'ret ',
        0x6F139068: 'lea eax, [ecx + ecx*2]',
        0x6F13906B: 'shl eax, 4',
        0x6F13906E: 'add eax, dword ptr [0x6fbc6bd0]',
        0x6F139074: 'ret ',
        0x6F1397C0: 'push 0x7530',
        0x6F1397C5: 'mov ecx, 0x6fbc6bc8',
        0x6F1397CA: 'call 0x6f12fe10',
        0x6F1397CF: 'mov dword ptr [0x6fbda4c8], 0',
        0x6F1397D9: 'mov dword ptr [0x6fbc6be4], 0',
        0x6F1397E3: 'mov dword ptr [0x6fbda4cc], 0',
        0x6F1397ED: 'mov dword ptr [0x6fbda4d0], 1',
        0x6F1397F7: 'ret ',
        0x6F12FE10: 'push ebp',
        0x6F12FE11: 'mov ebp, esp',
        0x6F12FE13: 'push esi',
        0x6F12FE14: 'mov esi, ecx',
        0x6F12FE16: 'push edi',
        0x6F12FE17: 'mov edi, dword ptr [ebp + 8]',
        0x6F12FE1A: 'cmp edi, dword ptr [esi + 4]',
        0x6F12FE1D: 'jbe 0x6f12fec3',
        0x6F12FE23: 'cmp edi, dword ptr [esi]',
        0x6F12FE25: 'jbe 0x6f12fe52',
        0x6F12FE27: 'push ebx',
        0x6F12FE28: 'mov ebx, dword ptr [esi + 0xc]',
        0x6F12FE2B: 'test ebx, ebx',
        0x6F12FE2D: 'jne 0x6f12fe37',
        0x6F12FE2F: 'push edi',
        0x6F12FE30: 'call 0x6f12e680',
        0x6F12FE35: 'mov ebx, eax',
        0x6F12FE37: 'xor edx, edx',
        0x6F12FE39: 'mov eax, edi',
        0x6F12FE3B: 'div ebx',
        0x6F12FE3D: 'mov ecx, edi',
        0x6F12FE3F: 'test edx, edx',
        0x6F12FE41: 'je 0x6f12fe49',
        0x6F12FE43: 'mov ecx, ebx',
        0x6F12FE45: 'sub ecx, edx',
        0x6F12FE47: 'add ecx, edi',
        0x6F12FE49: 'push ecx',
        0x6F12FE4A: 'mov ecx, esi',
        0x6F12FE4C: 'call 0x6f12c2f0',
        0x6F12FE51: 'pop ebx',
        0x6F12FE52: 'mov eax, dword ptr [esi + 4]',
        0x6F12FE55: 'cmp eax, edi',
        0x6F12FE57: 'jae 0x6f12fec3',
        0x6F12FE59: 'lea ecx, [eax + eax*2]',
        0x6F12FE5C: 'mov edx, edi',
        0x6F12FE5E: 'shl ecx, 4',
        0x6F12FE61: 'sub edx, eax',
        0x6F12FE63: 'mov eax, dword ptr [esi + 8]',
        0x6F12FE66: 'add eax, ecx',
        0x6F12FE68: 'je 0x6f12febd',
        0x6F12FE6A: 'mov dword ptr [eax], 0x3f800000',
        0x6F12FE70: 'mov dword ptr [eax + 4], 0',
        0x6F12FE77: 'mov dword ptr [eax + 8], 0',
        0x6F12FE7E: 'mov dword ptr [eax + 0xc], 0',
        0x6F12FE85: 'mov dword ptr [eax + 0x10], 0x3f800000',
        0x6F12FE8C: 'mov dword ptr [eax + 0x14], 0',
        0x6F12FE93: 'mov dword ptr [eax + 0x18], 0',
        0x6F12FE9A: 'mov dword ptr [eax + 0x1c], 0',
        0x6F12FEA1: 'mov dword ptr [eax + 0x20], 0x3f800000',
        0x6F12FEA8: 'mov dword ptr [eax + 0x24], 0',
        0x6F12FEAF: 'mov dword ptr [eax + 0x28], 0',
        0x6F12FEB6: 'mov dword ptr [eax + 0x2c], 0',
        0x6F12FEBD: 'add ecx, 0x30',
        0x6F12FEC0: 'dec edx',
        0x6F12FEC1: 'jne 0x6f12fe63',
        0x6F12FEC3: 'mov dword ptr [esi + 4], edi',
        0x6F12FEC6: 'pop edi',
        0x6F12FEC7: 'pop esi',
        0x6F12FEC8: 'pop ebp',
        0x6F12FEC9: 'ret 4',
        0x6F13C270: 'test byte ptr [ecx + 4], 2',
        0x6F13C274: 'je 0x6f13c27c',
        0x6F13C276: 'mov eax, 0xb',
        0x6F13C27B: 'ret ',
        0x6F13C27C: 'xor eax, eax',
        0x6F13C27E: 'cmp dword ptr [ecx + 0x24], -1',
        0x6F13C282: 'setne al',
        0x6F13C285: 'lea eax, [eax*2 + 0xa]',
        0x6F13C28C: 'ret ',
        0x6F13A9B0: 'push ebp',
        0x6F13A9B1: 'mov ebp, esp',
        0x6F13A9B3: 'push -1',
        0x6F13A9B5: 'push 0x6f8b9a8e',
        0x6F13A9BA: 'mov eax, dword ptr fs:[0]',
        0x6F13A9C0: 'push eax',
        0x6F13A9C1: 'sub esp, 0x50',
        0x6F13A9C4: 'push esi',
        0x6F13A9C5: 'push edi',
        0x6F13A9C6: 'mov eax, dword ptr [0x6fb6a774]',
        0x6F13A9CB: 'xor eax, ebp',
        0x6F13A9CD: 'push eax',
        0x6F13A9CE: 'lea eax, [ebp - 0xc]',
        0x6F13A9D1: 'mov dword ptr fs:[0], eax',
        0x6F13A9D7: 'mov edi, ecx',
        0x6F13A9D9: 'mov eax, dword ptr [0x6fbda4e4]',
        0x6F13A9DE: 'test al, 1',
        0x6F13A9E0: 'jne 0x6f13aa24',
        0x6F13A9E2: 'or eax, 1',
        0x6F13A9E5: 'mov dword ptr [0x6fbda4e4], eax',
        0x6F13A9EA: 'lea eax, [ebp - 0x5c]',
        0x6F13A9ED: 'mov dword ptr [ebp - 4], 0',
        0x6F13A9F4: 'push eax',
        0x6F13A9F5: 'call 0x6f0e2da0',
        0x6F13A9FA: 'mov dword ptr [ebp - 4], 0xffffffff',
        0x6F13AA01: 'movdqu xmm0, xmmword ptr [eax + 0x10]',
        0x6F13AA06: 'movdqu xmm1, xmmword ptr [eax]',
        0x6F13AA0A: 'movdqu xmmword ptr [ebp - 0x24], xmm0',
        0x6F13AA0F: 'movq xmm0, qword ptr [eax + 0x20]',
        0x6F13AA14: 'movd eax, xmm1',
        0x6F13AA18: 'movq qword ptr [ebp - 0x14], xmm0',
        0x6F13AA1D: 'mov dword ptr [0x6fbda4e0], eax',
        0x6F13AA22: 'jmp 0x6f13aa29',
        0x6F13AA24: 'mov eax, dword ptr [0x6fbda4e0]',
        0x6F13AA29: 'xor esi, esi',
        0x6F13AA2B: 'test eax, eax',
        0x6F13AA2D: 'je 0x6f13aa5e',
        0x6F13AA2F: 'nop ',
        0x6F13AA30: 'test edi, edi',
        0x6F13AA32: 'jne 0x6f13aa3d',
        0x6F13AA34: 'cmp dword ptr [esi*4 + 0x6fbda4d8], edi',
        0x6F13AA3B: 'jne 0x6f13aa59',
        0x6F13AA3D: 'mov edx, 0x6fb66e48',
        0x6F13AA42: 'mov ecx, esi',
        0x6F13AA44: 'call 0x6f0e3950',
        0x6F13AA49: 'mov eax, dword ptr [0x6fbda4e0]',
        0x6F13AA4E: 'mov dword ptr [esi*4 + 0x6fbda4d8], 1',
        0x6F13AA59: 'inc esi',
        0x6F13AA5A: 'cmp esi, eax',
        0x6F13AA5C: 'jne 0x6f13aa30',
        0x6F13AA5E: 'mov ecx, dword ptr [ebp - 0xc]',
        0x6F13AA61: 'mov dword ptr fs:[0], ecx',
        0x6F13AA68: 'pop ecx',
        0x6F13AA69: 'pop edi',
        0x6F13AA6A: 'pop esi',
        0x6F13AA6B: 'mov esp, ebp',
        0x6F13AA6D: 'pop ebp',
        0x6F13AA6E: 'ret ',
        0x6F13AC00: 'push ebp',
        0x6F13AC01: 'mov ebp, esp',
        0x6F13AC03: 'push ebx',
        0x6F13AC04: 'push esi',
        0x6F13AC05: 'mov esi, dword ptr [ebp + 8]',
        0x6F13AC08: 'mov ebx, edx',
        0x6F13AC0A: 'push edi',
        0x6F13AC0B: 'mov edi, ecx',
        0x6F13AC0D: 'mov edx, esi',
        0x6F13AC0F: 'mov ecx, ebx',
        0x6F13AC11: 'call 0x6f137c80',
        0x6F13AC16: 'dec eax',
        0x6F13AC17: 'je 0x6f13ac38',
        0x6F13AC19: 'dec eax',
        0x6F13AC1A: 'jne 0x6f13ac66',
        0x6F13AC1C: 'push eax',
        0x6F13AC1D: 'mov edx, esi',
        0x6F13AC1F: 'mov ecx, edi',
        0x6F13AC21: 'call 0x6f137cc0',
        0x6F13AC26: 'push 1',
        0x6F13AC28: 'mov edx, esi',
        0x6F13AC2A: 'mov ecx, edi',
        0x6F13AC2C: 'call 0x6f137cc0',
        0x6F13AC31: 'pop edi',
        0x6F13AC32: 'pop esi',
        0x6F13AC33: 'pop ebx',
        0x6F13AC34: 'pop ebp',
        0x6F13AC35: 'ret 4',
        0x6F13AC38: 'cmp dword ptr [ebx + 0x20], 0',
        0x6F13AC3C: 'je 0x6f13ac5a',
        0x6F13AC3E: 'cmp dword ptr [esi + 0x18], -1',
        0x6F13AC42: 'je 0x6f13ac5a',
        0x6F13AC44: 'mov eax, 1',
        0x6F13AC49: 'mov edx, esi',
        0x6F13AC4B: 'push eax',
        0x6F13AC4C: 'mov ecx, edi',
        0x6F13AC4E: 'call 0x6f137cc0',
        0x6F13AC53: 'pop edi',
        0x6F13AC54: 'pop esi',
        0x6F13AC55: 'pop ebx',
        0x6F13AC56: 'pop ebp',
        0x6F13AC57: 'ret 4',
        0x6F13AC5A: 'xor eax, eax',
        0x6F13AC5C: 'mov edx, esi',
        0x6F13AC5E: 'push eax',
        0x6F13AC5F: 'mov ecx, edi',
        0x6F13AC61: 'call 0x6f137cc0',
        0x6F13AC66: 'pop edi',
        0x6F13AC67: 'pop esi',
        0x6F13AC68: 'pop ebx',
        0x6F13AC69: 'pop ebp',
        0x6F13AC6A: 'ret 4',
        0x6F137C80: 'push esi',
        0x6F137C81: 'xor esi, esi',
        0x6F137C83: 'lea eax, [ecx + 0x1c]',
        0x6F137C86: 'push edi',
        0x6F137C87: 'add edx, 0x14',
        0x6F137C8A: 'lea edi, [esi + 2]',
        0x6F137C8D: 'lea ecx, [ecx]',
        0x6F137C90: 'cmp dword ptr [eax], 0',
        0x6F137C93: 'je 0x6f137ca1',
        0x6F137C95: 'cmp dword ptr [edx], -1',
        0x6F137C98: 'je 0x6f137ca1',
        0x6F137C9A: 'mov ecx, 1',
        0x6F137C9F: 'jmp 0x6f137ca3',
        0x6F137CA1: 'xor ecx, ecx',
        0x6F137CA3: 'add esi, ecx',
        0x6F137CA5: 'add eax, 4',
        0x6F137CA8: 'add edx, 4',
        0x6F137CAB: 'dec edi',
        0x6F137CAC: 'jne 0x6f137c90',
        0x6F137CAE: 'pop edi',
        0x6F137CAF: 'mov eax, esi',
        0x6F137CB1: 'pop esi',
        0x6F137CB2: 'ret ',
        0x6F137CC0: 'push ebp',
        0x6F137CC1: 'mov ebp, esp',
        0x6F137CC3: 'test byte ptr [ecx + 0x94], 0x10',
        0x6F137CCA: 'push edi',
        0x6F137CCB: 'mov edi, edx',
        0x6F137CCD: 'jne 0x6f137ce1',
        0x6F137CCF: 'mov ecx, dword ptr [ebp + 8]',
        0x6F137CD2: 'mov edx, 0x6fb66e48',
        0x6F137CD7: 'call 0x6f0e3950',
        0x6F137CDC: 'pop edi',
        0x6F137CDD: 'pop ebp',
        0x6F137CDE: 'ret 4',
        0x6F137CE1: 'push esi',
        0x6F137CE2: 'mov esi, dword ptr [ebp + 8]',
        0x6F137CE5: 'cmp dword ptr [edi + esi*4 + 0x24], 0xc',
        0x6F137CEA: 'jge 0x6f137d13',
        0x6F137CEC: 'cmp dword ptr [esi*4 + 0x6fbda4d8], 0',
        0x6F137CF4: 'jne 0x6f137d3c',
        0x6F137CF6: 'mov edx, 0x6fb66e48',
        0x6F137CFB: 'mov ecx, esi',
        0x6F137CFD: 'call 0x6f0e3950',
        0x6F137D02: 'mov dword ptr [esi*4 + 0x6fbda4d8], 1',
        0x6F137D0D: 'pop esi',
        0x6F137D0E: 'pop edi',
        0x6F137D0F: 'pop ebp',
        0x6F137D10: 'ret 4',
        0x6F137D13: 'mov ecx, dword ptr [ecx + 0xa0]',
        0x6F137D19: 'call 0x6f139060',
        0x6F137D1E: 'mov ecx, dword ptr [edi + esi*4 + 0xc]',
        0x6F137D22: 'lea edx, [ecx + ecx*2]',
        0x6F137D25: 'mov ecx, esi',
        0x6F137D27: 'shl edx, 4',
        0x6F137D2A: 'add edx, eax',
        0x6F137D2C: 'call 0x6f0e3950',
        0x6F137D31: 'mov dword ptr [esi*4 + 0x6fbda4d8], 0',
        0x6F137D3C: 'pop esi',
        0x6F137D3D: 'pop edi',
        0x6F137D3E: 'pop ebp',
        0x6F137D3F: 'ret 4',
        0x6F0E3950: 'push esi',
        0x6F0E3951: 'mov esi, ecx',
        0x6F0E3953: 'mov ecx, dword ptr [0x6fbc5420]',
        0x6F0E3959: 'push edx',
        0x6F0E395A: 'push esi',
        0x6F0E395B: 'mov eax, dword ptr [ecx]',
        0x6F0E395D: 'call dword ptr [eax + 0x5c]',
        0x6F0E3960: 'pop esi',
        0x6F0E3961: 'ret ',
        0x6F0E7140: 'push ebp',
        0x6F0E7141: 'mov ebp, esp',
        0x6F0E7143: 'sub esp, 0x40',
        0x6F0E7146: 'push esi',
        0x6F0E7147: 'push dword ptr [ebp + 0xc]',
        0x6F0E714A: 'mov esi, ecx',
        0x6F0E714C: 'lea ecx, [ebp - 0x40]',
        0x6F0E714F: 'call 0x6f0d0a80',
        0x6F0E7154: 'mov eax, dword ptr [ebp + 8]',
        0x6F0E7157: 'movdqu xmm0, xmmword ptr [ebp - 0x40]',
        0x6F0E715C: 'shl eax, 6',
        0x6F0E715F: 'movdqu xmmword ptr [eax + esi + 0x1a4], xmm0',
        0x6F0E7168: 'movdqu xmm0, xmmword ptr [ebp - 0x30]',
        0x6F0E716D: 'movdqu xmmword ptr [eax + esi + 0x1b4], xmm0',
        0x6F0E7176: 'movdqu xmm0, xmmword ptr [ebp - 0x20]',
        0x6F0E717B: 'movdqu xmmword ptr [eax + esi + 0x1c4], xmm0',
        0x6F0E7184: 'movdqu xmm0, xmmword ptr [ebp - 0x10]',
        0x6F0E7189: 'movdqu xmmword ptr [eax + esi + 0x1d4], xmm0',
        0x6F0E7192: 'pop esi',
        0x6F0E7193: 'mov esp, ebp',
        0x6F0E7195: 'pop ebp',
        0x6F0E7196: 'ret 8',
        0x6F0D0A80: 'push ebp',
        0x6F0D0A81: 'mov ebp, esp',
        0x6F0D0A83: 'mov edx, dword ptr [ebp + 8]',
        0x6F0D0A86: 'mov eax, dword ptr [edx]',
        0x6F0D0A88: 'mov dword ptr [ecx], eax',
        0x6F0D0A8A: 'mov eax, dword ptr [edx + 4]',
        0x6F0D0A8D: 'mov dword ptr [ecx + 4], eax',
        0x6F0D0A90: 'mov eax, dword ptr [edx + 8]',
        0x6F0D0A93: 'mov dword ptr [ecx + 8], eax',
        0x6F0D0A96: 'mov dword ptr [ecx + 0xc], 0',
        0x6F0D0A9D: 'mov eax, dword ptr [edx + 0xc]',
        0x6F0D0AA0: 'mov dword ptr [ecx + 0x10], eax',
        0x6F0D0AA3: 'mov eax, dword ptr [edx + 0x10]',
        0x6F0D0AA6: 'mov dword ptr [ecx + 0x14], eax',
        0x6F0D0AA9: 'mov eax, dword ptr [edx + 0x14]',
        0x6F0D0AAC: 'mov dword ptr [ecx + 0x18], eax',
        0x6F0D0AAF: 'mov dword ptr [ecx + 0x1c], 0',
        0x6F0D0AB6: 'mov eax, dword ptr [edx + 0x18]',
        0x6F0D0AB9: 'mov dword ptr [ecx + 0x20], eax',
        0x6F0D0ABC: 'mov eax, dword ptr [edx + 0x1c]',
        0x6F0D0ABF: 'mov dword ptr [ecx + 0x24], eax',
        0x6F0D0AC2: 'mov eax, dword ptr [edx + 0x20]',
        0x6F0D0AC5: 'mov dword ptr [ecx + 0x28], eax',
        0x6F0D0AC8: 'mov dword ptr [ecx + 0x2c], 0',
        0x6F0D0ACF: 'mov eax, dword ptr [edx + 0x24]',
        0x6F0D0AD2: 'mov dword ptr [ecx + 0x30], eax',
        0x6F0D0AD5: 'mov eax, dword ptr [edx + 0x28]',
        0x6F0D0AD8: 'mov dword ptr [ecx + 0x34], eax',
        0x6F0D0ADB: 'mov eax, dword ptr [edx + 0x2c]',
        0x6F0D0ADE: 'mov dword ptr [ecx + 0x38], eax',
        0x6F0D0AE1: 'mov eax, ecx',
        0x6F0D0AE3: 'mov dword ptr [ecx + 0x3c], 0x3f800000',
        0x6F0D0AEA: 'pop ebp',
        0x6F0D0AEB: 'ret 4',
        0x6F0F1150: 'push ebp',
        0x6F0F1151: 'mov ebp, esp',
        0x6F0F1153: 'push ebx',
        0x6F0F1154: 'push edi',
        0x6F0F1155: 'push dword ptr [ebp + 0xc]',
        0x6F0F1158: 'mov edi, dword ptr [ebp + 8]',
        0x6F0F115B: 'mov ebx, ecx',
        0x6F0F115D: 'push edi',
        0x6F0F115E: 'call 0x6f0e7140',
        0x6F0F1163: 'cmp dword ptr [ebx + 0xac], 1',
        0x6F0F116A: 'jbe 0x6f0f1182',
        0x6F0F116C: 'push esi',
        0x6F0F116D: 'lea esi, [edi + 0x84c0]',
        0x6F0F1173: 'push esi',
        0x6F0F1174: 'call dword ptr [0x6fbc5e88]',
        0x6F0F117A: 'push esi',
        0x6F0F117B: 'call dword ptr [0x6fbc5e8c]',
        0x6F0F1181: 'pop esi',
        0x6F0F1182: 'push 0x1702',
        0x6F0F1187: 'call dword ptr [0x6f94e4bc]',
        0x6F0F118D: 'shl edi, 6',
        0x6F0F1190: 'lea eax, [ebx + 0x1a4]',
        0x6F0F1196: 'add eax, edi',
        0x6F0F1198: 'push eax',
        0x6F0F1199: 'call dword ptr [0x6f94e4c0]',
        0x6F0F119F: 'pop edi',
        0x6F0F11A0: 'pop ebx',
        0x6F0F11A1: 'pop ebp',
        0x6F0F11A2: 'ret 8',
        0x6F0ED840: 'push ebp',
        0x6F0ED841: 'mov ebp, esp',
        0x6F0ED843: 'sub esp, 0x44',
        0x6F0ED846: 'mov eax, dword ptr [0x6fb6a774]',
        0x6F0ED84B: 'xor eax, ebp',
        0x6F0ED84D: 'mov dword ptr [ebp - 4], eax',
        0x6F0ED850: 'mov eax, dword ptr [ebp + 0xc]',
        0x6F0ED853: 'push esi',
        0x6F0ED854: 'push edi',
        0x6F0ED855: 'mov edi, dword ptr [ebp + 8]',
        0x6F0ED858: 'mov esi, ecx',
        0x6F0ED85A: 'push eax',
        0x6F0ED85B: 'push edi',
        0x6F0ED85C: 'call 0x6f0e7140',
        0x6F0ED861: 'mov ecx, dword ptr [esi + 0x584]',
        0x6F0ED867: 'mov eax, edi',
        0x6F0ED869: 'shl eax, 6',
        0x6F0ED86C: 'mov dword ptr [ebp - 0xc], 0',
        0x6F0ED873: 'mov dword ptr [ebp - 0x10], 0',
        0x6F0ED87A: 'mov dword ptr [ebp - 0x14], 0',
        0x6F0ED881: 'movss xmm0, dword ptr [eax + esi + 0x1a4]',
        0x6F0ED88A: 'movss dword ptr [ebp - 0x44], xmm0',
        0x6F0ED88F: 'movss xmm0, dword ptr [eax + esi + 0x1a8]',
        0x6F0ED898: 'movss dword ptr [ebp - 0x40], xmm0',
        0x6F0ED89D: 'movss xmm0, dword ptr [eax + esi + 0x1ac]',
        0x6F0ED8A6: 'movss dword ptr [ebp - 0x3c], xmm0',
        0x6F0ED8AB: 'movss xmm0, dword ptr [eax + esi + 0x1b4]',
        0x6F0ED8B4: 'movss dword ptr [ebp - 0x34], xmm0',
        0x6F0ED8B9: 'movss xmm0, dword ptr [eax + esi + 0x1b8]',
        0x6F0ED8C2: 'movss dword ptr [ebp - 0x30], xmm0',
        0x6F0ED8C7: 'movss xmm0, dword ptr [eax + esi + 0x1bc]',
        0x6F0ED8D0: 'movss dword ptr [ebp - 0x2c], xmm0',
        0x6F0ED8D5: 'movss xmm0, dword ptr [eax + esi + 0x1d4]',
        0x6F0ED8DE: 'movss dword ptr [ebp - 0x24], xmm0',
        0x6F0ED8E3: 'movss xmm0, dword ptr [eax + esi + 0x1d8]',
        0x6F0ED8EC: 'movss dword ptr [ebp - 0x20], xmm0',
        0x6F0ED8F1: 'movss xmm0, dword ptr [eax + esi + 0x1dc]',
        0x6F0ED8FA: 'lea eax, [ebp - 0x44]',
        0x6F0ED8FD: 'push eax',
        0x6F0ED8FE: 'mov dword ptr [ebp - 0x18], 0',
        0x6F0ED905: 'lea eax, [edi + 0x10]',
        0x6F0ED908: 'mov dword ptr [ebp - 0x28], 0',
        0x6F0ED90F: 'mov dword ptr [ebp - 0x38], 0',
        0x6F0ED916: 'mov dword ptr [ebp - 8], 0x3f800000',
        0x6F0ED91D: 'movss dword ptr [ebp - 0x1c], xmm0',
        0x6F0ED922: 'mov edx, dword ptr [ecx]',
        0x6F0ED924: 'push eax',
        0x6F0ED925: 'push ecx',
        0x6F0ED926: 'call dword ptr [edx + 0xb0]',
        0x6F0ED92C: 'mov ecx, dword ptr [ebp - 4]',
        0x6F0ED92F: 'pop edi',
        0x6F0ED930: 'xor ecx, ebp',
        0x6F0ED932: 'pop esi',
        0x6F0ED933: 'call 0x6f771125',
        0x6F0ED938: 'mov esp, ebp',
        0x6F0ED93A: 'pop ebp',
        0x6F0ED93B: 'ret 8',
        0x6F0F16B0: 'push ebp',
        0x6F0F16B1: 'mov ebp, esp',
        0x6F0F16B3: 'mov eax, dword ptr [ecx + 0xac]',
        0x6F0F16B9: 'push edi',
        0x6F0F16BA: 'mov edi, dword ptr [ebp + 8]',
        0x6F0F16BD: 'cmp edi, eax',
        0x6F0F16BF: 'jb 0x6f0f16c7',
        0x6F0F16C1: 'cmp dword ptr [ebp + 0xc], 0',
        0x6F0F16C5: 'jne 0x6f0f171e',
        0x6F0F16C7: 'cmp eax, 1',
        0x6F0F16CA: 'jbe 0x6f0f16e2',
        0x6F0F16CC: 'push esi',
        0x6F0F16CD: 'lea esi, [edi + 0x84c0]',
        0x6F0F16D3: 'push esi',
        0x6F0F16D4: 'call dword ptr [0x6fbc5e88]',
        0x6F0F16DA: 'push esi',
        0x6F0F16DB: 'call dword ptr [0x6fbc5e8c]',
        0x6F0F16E1: 'pop esi',
        0x6F0F16E2: 'cmp dword ptr [ebp + 0xc], 0',
        0x6F0F16E6: 'je 0x6f0f1713',
        0x6F0F16E8: 'push dword ptr [edi*4 + 0x6fbc5f98]',
        0x6F0F16EF: 'push dword ptr [edi*4 + 0x6fbc5fa0]',
        0x6F0F16F6: 'push 0x1406',
        0x6F0F16FB: 'push 2',
        0x6F0F16FD: 'call dword ptr [0x6f94e4a0]',
        0x6F0F1703: 'push 0x8078',
        0x6F0F1708: 'call dword ptr [0x6f94e558]',
        0x6F0F170E: 'pop edi',
        0x6F0F170F: 'pop ebp',
        0x6F0F1710: 'ret 8',
        0x6F0F1713: 'push 0x8078',
        0x6F0F1718: 'call dword ptr [0x6f94e54c]',
        0x6F0F171E: 'pop edi',
        0x6F0F171F: 'pop ebp',
        0x6F0F1720: 'ret 8',
        0x6F121880: 'push ebp',
        0x6F121881: 'mov ebp, esp',
        0x6F121883: 'mov dword ptr [ecx + 4], 0',
        0x6F12188A: 'mov dword ptr [ecx], 0x6f96173c',
        0x6F121890: 'mov dword ptr [ecx + 8], 0',
        0x6F121897: 'mov dword ptr [ecx + 0xc], 0',
        0x6F12189E: 'mov dword ptr [ecx + 0x10], 0',
        0x6F1218A5: 'mov dword ptr [ecx + 0x14], 0',
        0x6F1218AC: 'mov dword ptr [ecx + 0x18], 0',
        0x6F1218B3: 'mov dword ptr [ecx + 0x1c], 0',
        0x6F1218BA: 'mov dword ptr [ecx + 0x20], 0',
        0x6F1218C1: 'mov dword ptr [ecx + 0x24], 0',
        0x6F1218C8: 'mov eax, dword ptr [ebp + 8]',
        0x6F1218CB: 'mov dword ptr [ecx + 0x28], 0',
        0x6F1218D2: 'mov dword ptr [ecx + 0x2c], 0',
        0x6F1218D9: 'mov dword ptr [ecx + 0x30], 0',
        0x6F1218E0: 'mov dword ptr [ecx + 0x34], 0',
        0x6F1218E7: 'mov dword ptr [ecx + 0x38], 0',
        0x6F1218EE: 'mov dword ptr [ecx + 0x3c], 0',
        0x6F1218F5: 'mov dword ptr [ecx + 0x40], 0',
        0x6F1218FC: 'mov dword ptr [ecx + 0x44], 0',
        0x6F121903: 'mov dword ptr [ecx + 0x48], 0',
        0x6F12190A: 'mov dword ptr [ecx + 0x4c], 0',
        0x6F121911: 'mov dword ptr [ecx + 0x50], 0',
        0x6F121918: 'mov dword ptr [ecx + 0x54], 0',
        0x6F12191F: 'mov dword ptr [ecx + 0x58], 0',
        0x6F121926: 'mov dword ptr [ecx + 0x5c], 0',
        0x6F12192D: 'mov dword ptr [ecx + 0x60], 0',
        0x6F121934: 'mov dword ptr [ecx + 0x64], 0x3f800000',
        0x6F12193B: 'mov dword ptr [ecx + 0x68], 0',
        0x6F121942: 'mov dword ptr [ecx + 0x6c], 0',
        0x6F121949: 'mov dword ptr [ecx + 0x70], 0',
        0x6F121950: 'mov dword ptr [ecx + 0x74], 0x3f800000',
        0x6F121957: 'mov dword ptr [ecx + 0x78], 0',
        0x6F12195E: 'mov dword ptr [ecx + 0x7c], 0',
        0x6F121965: 'mov dword ptr [ecx + 0x80], 0',
        0x6F12196F: 'mov dword ptr [ecx + 0x84], 0x3f800000',
        0x6F121979: 'mov dword ptr [ecx + 0x88], 0',
        0x6F121983: 'mov dword ptr [ecx + 0x8c], 0',
        0x6F12198D: 'mov dword ptr [ecx + 0x90], 0',
        0x6F121997: 'mov dword ptr [ecx + 0x94], eax',
        0x6F12199D: 'mov eax, ecx',
        0x6F12199F: 'mov dword ptr [ecx + 0x98], 0',
        0x6F1219A9: 'mov dword ptr [ecx + 0x9c], 0',
        0x6F1219B3: 'pop ebp',
        0x6F1219B4: 'ret 4',
        0x6F0E5B30: 'push ebp',
        0x6F0E5B31: 'mov ebp, esp',
        0x6F0E5B33: 'mov eax, dword ptr [ebp + 8]',
        0x6F0E5B36: 'mov eax, dword ptr [ecx + eax*4 + 0x34]',
        0x6F0E5B3A: 'pop ebp',
        0x6F0E5B3B: 'ret 4',
        0x6F0E4D00: 'push ebp',
        0x6F0E4D01: 'mov ebp, esp',
        0x6F0E4D03: 'mov eax, dword ptr [ebp + 8]',
        0x6F0E4D06: 'movdqu xmm0, xmmword ptr [ecx + 0xac]',
        0x6F0E4D0E: 'movdqu xmmword ptr [eax], xmm0',
        0x6F0E4D12: 'movdqu xmm0, xmmword ptr [ecx + 0xbc]',
        0x6F0E4D1A: 'movdqu xmmword ptr [eax + 0x10], xmm0',
        0x6F0E4D1F: 'movq xmm0, qword ptr [ecx + 0xcc]',
        0x6F0E4D27: 'movq qword ptr [eax + 0x20], xmm0',
        0x6F0E4D2C: 'pop ebp',
        0x6F0E4D2D: 'ret 4',
        0x6F0E4D30: 'push esi',
        0x6F0E4D31: 'mov esi, ecx',
        0x6F0E4D33: 'mov eax, dword ptr [esi + 8]',
        0x6F0E4D36: 'test eax, eax',
        0x6F0E4D38: 'je 0x6f0e4d49',
        0x6F0E4D3A: 'push 0',
        0x6F0E4D3C: 'push -2',
        0x6F138EE0: 'push ebp',
        0x6F138EE1: 'mov ebp, esp',
        0x6F138EE3: 'push ebx',
        0x6F138EE4: 'push esi',
        0x6F138EE5: 'push edi',
        0x6F138EE6: 'mov edi, edx',
        0x6F138EE8: 'mov esi, ecx',
        0x6F138EEA: 'mov ecx, dword ptr [edi]',
        0x6F138EEC: 'call 0x6f0e38d0',
        0x6F138EF1: 'cmp dword ptr [edi + 0x1c], 0',
        0x6F138EF5: 'mov ebx, dword ptr [ebp + 8]',
        0x6F138EF8: 'mov eax, dword ptr [ebx + 0x14]',
        0x6F138EFB: 'je 0x6f138f11',
        0x6F138EFD: 'cmp eax, -1',
        0x6F138F00: 'je 0x6f138f11',
        0x6F138F02: 'imul ecx, eax, 0x2c',
        0x6F138F05: 'mov eax, dword ptr [esi + 0x94]',
        0x6F138F0B: 'mov edx, dword ptr [ecx + eax + 8]',
        0x6F138F0F: 'jmp 0x6f138f13',
        0x6F138F11: 'xor edx, edx',
        0x6F138F13: 'cmp dword ptr [edi + 0x20], 0',
        0x6F138F17: 'mov eax, dword ptr [ebx + 0x18]',
        0x6F138F1A: 'je 0x6f138f30',
        0x6F138F1C: 'cmp eax, -1',
        0x6F138F1F: 'je 0x6f138f30',
        0x6F138F21: 'imul ecx, eax, 0x2c',
        0x6F138F24: 'mov eax, dword ptr [esi + 0x94]',
        0x6F138F2A: 'mov eax, dword ptr [ecx + eax + 8]',
        0x6F138F2E: 'jmp 0x6f138f32',
        0x6F138F30: 'xor eax, eax',
        0x6F138F32: 'push 8',
        0x6F138F34: 'push eax',
        0x6F138F35: 'mov ecx, dword ptr [esi + 0xc]',
        0x6F138F38: 'xor eax, eax',
        0x6F138F3A: 'cmp dword ptr [esi + 0x48], eax',
        0x6F138F3D: 'push 8',
        0x6F138F3F: 'push edx',
        0x6F138F40: 'mov edx, dword ptr [esi + 0x10]',
        0x6F138F43: 'setne al',
        0x6F138F46: 'push eax',
        0x6F138F47: 'push dword ptr [esi + 0x4c]',
        0x6F138F4A: 'push 0',
        0x6F138F4C: 'push 0',
        0x6F138F4E: 'push 0xc',
        0x6F138F50: 'push dword ptr [esi + 0x58]',
        0x6F138F53: 'push 0xc',
        0x6F138F55: 'call 0x6f0e35b0',
        0x6F138F5A: 'pop edi',
        0x6F138F5B: 'pop esi',
        0x6F138F5C: 'pop ebx',
        0x6F138F5D: 'pop ebp',
        0x6F138F5E: 'ret 4',
        0x6F1219C1: 'push 0x10',
        0x6F1219C5: 'call 0x6f121880',
        0x6F1219CA: 'mov dword ptr [esi], 0x6f96174c',
        0x6F1219D2: 'mov dword ptr [esi + 0xa0], 0xffffffff',
        0x6F12E983: 'mov ecx, dword ptr [ebp - 0x18]',
        0x6F12E986: 'mov ecx, dword ptr [ecx + 0x58]',
        0x6F12E989: 'call 0x6f138ff0',
        0x6F12E98E: 'mov edx, eax',
        0x6F12E995: 'mov dword ptr [eax + 0xa0], edx',
        0x6F12E9AC: 'mov ecx, edx',
        0x6F12E9AE: 'call 0x6f139060',
        0x6F12E9B3: 'mov ecx, dword ptr [ebp - 0x18]',
        0x6F12E9B9: 'mov dword ptr [ebp - 0x58], eax',
        0x6F12E9BC: 'mov eax, dword ptr [ecx + 0x58]',
        0x6F12E9BF: 'mov dword ptr [ebp - 0x54], eax',
        0x6F12EA2B: 'call 0x6f77c260',
        0x6F13CAF0: 'mov dword ptr [ebx + 0xc], eax',
        0x6F13CAF3: 'mov eax, dword ptr [edi]',
        0x6F13CAF5: 'cmp eax, 6',
        0x6F13CB32: 'test byte ptr [edi + 4], 2',
        0x6F13CB3D: 'mov eax, dword ptr [edi + 0x28]',
        0x6F13CB42: 'mov dword ptr [ebx + 0x14], eax',
        0x6F13CB4A: 'mov dword ptr [ebx + 0x24], eax',
        0x6F13CB52: 'mov dword ptr [ebx + 0x20], eax',
        0x6F13CB5E: 'call 0x6f04f200',
        0x6F13CB63: 'mov dword ptr [esi + 0x1c], eax',
        0x6F13CB68: 'mov dword ptr [esi + 0x18], ecx',
        0x6F13CBC8: 'add edi, 0x48',
        0x6F13CBCB: 'mov dword ptr [esi], eax',
        0x6F13CBD3: 'add esi, 0x24',
        0x6F13CBF3: 'mov dword ptr [ecx + 0x38], eax',
        0x6F13A2E1: 'mov eax, dword ptr [ebx + 0x10]',
        0x6F13A2E4: 'add eax, esi',
        0x6F13A2E6: 'push eax',
        0x6F13A2EA: 'mov edx, dword ptr [eax + 0x10]',
        0x6F13A2ED: 'add edx, edi',
        0x6F13A2EF: 'call 0x6f13ac00',
        0x6F13A2FC: 'mov ecx, dword ptr [ebp - 0x14]',
        0x6F13A303: 'add edx, edi',
        0x6F13A305: 'call 0x6f138ee0',
        0x6F13A40D: 'imul edi, esi, 0x2c',
        0x6F13A416: 'add eax, edi',
        0x6F13A418: 'push eax',
        0x6F13A41C: 'mov edx, dword ptr [eax + 0x10]',
        0x6F13A41F: 'add edx, esi',
        0x6F13A421: 'call 0x6f13ac00',
        0x6F0E7568: 'mov ecx, 2',
        0x6F0E756D: 'cmp dword ptr [0x6fbc5e04], ecx',
        0x6F0E7579: 'cmovb ecx, dword ptr [0x6fbc5e04]',
        0x6F0E7580: 'mov dword ptr [edi + 0xac], ecx',
        0x6F0E75A4: 'mov dword ptr [edi + 0xbc], 0',
        0x6F0EBBC8: 'push 0x6fbc5e04',
        0x6F0EBBCD: 'push 0x84e2',
        0x6F0EBBD2: 'call dword ptr [0x6f94e4e8]',
        0x6F0EBD53: 'push 0x6f95fdd4',
        0x6F0EBD58: 'mov dword ptr [0x6fbc5e84], eax',
        0x6F0EBD64: 'mov dword ptr [0x6fbc5e88], eax',
        0x6F0EBD6B: 'mov dword ptr [0x6fbc5e8c], eax',
        0x6F0EBD72: 'mov dword ptr [0x6fbc5e04], 1',
        0x6F0F1822: 'mov dword ptr [0x6fbc5f78], eax',
        0x6F0F1827: 'mov eax, dword ptr [ebp + 0x10]',
        0x6F0F1835: 'mov dword ptr [0x6fbc5f84], eax',
        0x6F0F1845: 'mov dword ptr [0x6fbc5f90], eax',
        0x6F0F184D: 'mov dword ptr [0x6fbc5f94], eax',
        0x6F0F1855: 'mov dword ptr [0x6fbc5fa0], eax',
        0x6F0F185D: 'mov dword ptr [0x6fbc5fa4], eax',
        0x6F0F1872: 'mov dword ptr [0x6fbc5f80], eax',
        0x6F0F1884: 'mov dword ptr [0x6fbc5f88], eax',
        0x6F0F1890: 'mov dword ptr [0x6fbc5f98], eax',
        0x6F0F189D: 'mov dword ptr [0x6fbc5f9c], ecx',
        0x6F0F18A5: 'call 0x6f0f1370',
        0x6F0F18BE: 'call dword ptr [0x6fbc5dfc]',
        0x6F0F15C0: 'mov eax, dword ptr [esi + 0x228]',
        0x6F0F15C6: 'cmp eax, 5',
        0x6F0F15C9: 'ja 0x6f0f1688',
        0x6F0F15CF: 'jmp dword ptr [eax*4 + 0x6f0f1690]',
}


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def s32(v):
    return v - (1 << 32) if v & 0x80000000 else v


def closev(x, y, tol=1e-6):
    return len(x) == len(y) and all(math.isclose(p, q, rel_tol=tol, abs_tol=tol) for p, q in zip(x, y))


def fmt(v, n=6):
    return "[" + ", ".join(("%." + str(n) + "g") % x for x in v) + "]"


def expand12(m12):
    """FUN_6f0d0a80：12 浮点按三组原序落位、每三后补 0、末位 1.0f（GL 列主序 16 浮点）。"""
    return [m12[0], m12[1], m12[2], 0.0, m12[3], m12[4], m12[5], 0.0, m12[6], m12[7], m12[8], 0.0,
            m12[9], m12[10], m12[11], 1.0]


def gl_apply(m16, u, v):
    """OpenGL 固定功能语义：列主序矩阵 M 乘列向量 (s,t,r,q)=(u,v,0,1)（二维纹理坐标数组 r=0、q=1）。"""
    return (m16[0] * u + m16[4] * v + m16[12], m16[1] * u + m16[5] * v + m16[13],
            m16[2] * u + m16[6] * v + m16[14], m16[3] * u + m16[7] * v + m16[15])


def row_apply(m12, u, v):
    """行向量 (u,v,0,1)·M3×4（引擎 12 浮点行主序 3×4）。"""
    return (u * m12[0] + v * m12[3] + m12[9], u * m12[1] + v * m12[4] + m12[10],
            u * m12[2] + v * m12[5] + m12[11], 1.0)


class RingModel:
    """环分配体 FUN_6f138ff0 的手写模型。"""

    def __init__(self):
        self.last, self.cum, self.cursor, self.flush = 0, 0, 0, 0

    def alloc(self, n, frame):
        if n == 0:
            return -1
        run = 0 if frame != self.last else self.cum
        self.last = frame
        self.cum = run + n
        if self.cum >= FRAME_QUOTA:
            self.flush += 1
            self.cum = 0
        old = self.cursor
        if old + n > RING_LIMIT:
            old = 0
        self.cursor = old + n
        return old


def load_events(nunits, unit, m12, store=None):
    ev = []
    if nunits > 1:
        ev += [("glActiveTextureARB", 0x84C0 + unit), ("glClientActiveTextureARB", 0x84C0 + unit)]
    ev += [("glMatrixMode", 0x1702), ("glLoadMatrixf", unit, tuple(expand12(m12)))]
    if store is not None:
        store[unit] = tuple(expand12(m12))
    return ev


def consumer_model(ring, base_flags, P, L, flags, nunits, store=None):
    """逐层装载体 FUN_6f13ac00＋通道装载体 FUN_6f137cc0 的手写模型。
    P＝组记录域 {tex(+0x1c), tex2(+0x20)}；L＝趟记录域 {idx[2](+0xc/+0x10), coord[2](+0x14/+0x18), tag[2](+0x24/+0x28)}；
    flags＝单位旗标表（原地改）；ring＝该实例环块的 12 浮点矩阵列表。"""
    n = (1 if (P["tex"] != 0 and L["coord"][0] != -1) else 0) + (1 if (P["tex2"] != 0 and L["coord"][1] != -1) else 0)
    units = []
    if n == 2:
        units = [0, 1]
    elif n == 1:
        units = [1 if (P["tex2"] != 0 and L["coord"][1] != -1) else 0]
    ev = []
    for u in units:
        if not (base_flags & 0x10):
            ev += load_events(nunits, u, IDENT12, store)
        elif L["tag"][u] < 0xC:
            if flags[u] == 0:
                ev += load_events(nunits, u, IDENT12, store)
                flags[u] = 1
        else:
            ev += load_events(nunits, u, ring[L["idx"][u]], store)
            flags[u] = 0
    return n, units, ev


def reset_model(force, n, flags, nunits):
    """复位体 FUN_6f13a9b0：强制位非 0 → 全装；否则仅旗标为 0（当前持有非恒等矩阵）的单位装恒等。"""
    ev = []
    for u in range(n):
        if force or flags[u] == 0:
            ev += load_events(nunits, u, IDENT12)
            flags[u] = 1
    return ev


def scan_sites(m, targets):
    """E8／E9 rel32 目标＝targets 的站点（全 .text 字节扫描）。"""
    hits = {t: [] for t in targets}
    for name, va, vsize, raw, rsize in m.secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        buf = m.data[raw:raw + n]
        sva = m.base + va
        for op in (0xE8, 0xE9):
            i = buf.find(bytes([op]))
            while i >= 0:
                if i + 5 <= n:
                    tgt = (sva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0]) & 0xFFFFFFFF
                    if tgt in hits:
                        hits[tgt].append(sva + i)
                i = buf.find(bytes([op]), i + 1)
    return hits


def rtti_name(m, vt):
    col = m.r32(vt - 4)
    return fb.cstr(m, m.r32(col + 12) + 8) if m.r32(col) == 0 else "?"


def glbs(payload):
    for t, p in K.chunks(payload):
        if t == "GLBS":
            return list(struct.unpack("<%dI" % (len(p) // 4), p))
    return []


def main():
    dll, root, out_path = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv) > 3 else "")
    L, asserts = [], []

    def say(line=""):
        L.append(line)
        print(line)

    def A(cond, msg):
        asserts.append(bool(cond))
        say("  [%s] %s" % ("PASS" if cond else "FAIL", msg))
        return cond

    say("# E-0303 第 62 轮：契约 11（TXAN 纹理动画矩阵消费端）真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）"
             % uc.unicorn.__version__)
    say("")
    # ================= A =================
    say("A. 身份与结构")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    say("  Game.dll sha256 = %s" % digest)
    A(digest == GAME_SHA, "Game.dll sha256 与基准一致")
    rig = LF.Rig(dll)
    m = rig.m
    dev = rig.dev
    names = {slot: (d_, nm) for d_, nm, slot, _ in m.imports}
    A(m.r32(G["dev"]) == dev and m.r32(dev) == VT_GL, "设备全局 [0x6fbc5420]＝合成设备对象，虚表＝0x6f95d960（CGxDeviceOpenGl 真表）")
    got = [rtti_name(m, vt) for vt in (VT_GL, VT_D3D, 0x6F96173C, 0x6F96174C, 0x6F9616AC, 0x6F9616CC)]
    say("  RTTI：%s" % " ".join("0x%08x=%s" % (v, n) for v, n in zip((VT_GL, VT_D3D, 0x6F96173C, 0x6F96174C, 0x6F9616AC, 0x6F9616CC), got)))
    A(got == [".?AVCGxDeviceOpenGl@@", ".?AVCGxDeviceD3d@@", ".?AVCModel@@", ".?AVCModelComplex_@@", ".?AVCMaterialShared@@", ".?AVCMaterial@@"],
      "虚表类名：0x6f95d960＝CGxDeviceOpenGl、0x6f95d87c＝CGxDeviceD3d、0x6f96173c＝CModel、0x6f96174c＝CModelComplex_、"
      "0x6f9616ac＝CMaterialShared（+0x10 层记录数组 0x2c 步）、0x6f9616cc＝CMaterial（+0x10 组记录数组 0x24 步、+0x38→CMaterialShared）")
    A(m.r32(VT_GL + 0x5C) == E["gl23"] and m.r32(VT_D3D + 0x5C) == E["d3d23"]
      and m.r32(VT_GL + 0x58) == m.r32(VT_D3D + 0x58) and m.r32(VT_GL + 0x60) == m.r32(VT_D3D + 0x60),
      "两设备虚表槽 23（+0x5c）：GL＝FUN_6f0f1150、D3D＝FUN_6f0ed840；槽 22／24 两表同体（表起点对齐互证）")
    ident = m.rf(G["ident"], 12)
    A(closev(ident, IDENT12, 0.0), "常量 0x6fb66e48＝12 浮点 3×4 单位阵 %s" % fmt(ident, 0))
    # ================= B =================
    say("B. 钉值与调用站")
    badp = []
    for a, t in PINS.items():
        ins = next(MD.disasm(bytes(m.mu.mem_read(a, 16)), a), None)
        if ins is None or "%s %s" % (ins.mnemonic, ins.op_str) != t:
            badp.append(a)
    A(not badp, "逐指令断言 %d 条全中（线性可达站点；不符=%s）" % (len(PINS), " ".join(hex(a) for a in badp) or "无"))
    sites = scan_sites(m, list(SITES))
    bads = {hex(t): sites[t] for t in SITES if sites[t] != SITES[t]}
    A(not bads, "调用站（E8/E9 rel32）与预期一致：%s" % ("全中" if not bads else bads))
    say("  环分配体调用站 0x6f12e989／0x6f12ff17／0x6f12ffc9；查表体 6 处；设备装载入口 9 处；槽 23 两体零直呼（虚槽）")
    say("")
    # ================= 执行台 =================
    m.log = []
    m.w32(G["act"], STUB_ACT)
    m.w32(G["cact"], STUB_CACT)

    def act_stub(mm, ab):
        mm.log.append(("act", mm.r32(ab)))
        return 1, 0

    def cact_stub(mm, ab):
        mm.log.append(("cact", mm.r32(ab)))
        return 1, 0

    def mm_stub(mm, ab):
        mm.log.append(("mm", mm.r32(ab)))
        return 1, 0

    def lm_stub(mm, ab):
        p = mm.r32(ab)
        mm.log.append(("lm", p, tuple(mm.rf(p, 16))))
        return 1, 0

    def flush_stub(mm, ab):
        mm.flushes += 1
        return 0, 0

    m.add_func_hook(STUB_ACT, act_stub)
    m.add_func_hook(STUB_CACT, cact_stub)
    m.set_import(("OPENGL32.dll", "glMatrixMode"), mm_stub)
    m.set_import(("OPENGL32.dll", "glLoadMatrixf"), lm_stub)
    m.flushes = 0
    m.add_func_hook(E["flush"], flush_stub)
    NUNITS = 2                            # 设备 +0xac 纹理单元数＝min(2, 能力)（两后端初始化体同式）
    m.w32(dev + 0xAC, NUNITS)
    m.w32(G["maxunits"], NUNITS)

    def ev_engine():
        out = []
        for e in m.log:
            if e[0] == "act":
                out.append(("glActiveTextureARB", e[1]))
            elif e[0] == "cact":
                out.append(("glClientActiveTextureARB", e[1]))
            elif e[0] == "mm":
                out.append(("glMatrixMode", e[1]))
            else:
                out.append(("glLoadMatrixf", (e[1] - dev - 0x1A4) // 64, e[2]))
        return out

    def same_ev(a, b):
        if len(a) != len(b):
            return False
        for x, y in zip(a, b):
            if x[0] != y[0]:
                return False
            if x[0] == "glLoadMatrixf":
                if x[1] != y[1] or not closev(x[2], y[2]):
                    return False
            elif x[1] != y[1]:
                return False
        return True

    rnd = random.Random(0x7A11)
    # ================= C =================
    say("C. 环分配体 FUN_6f138ff0（初始化体 FUN_6f1397c0 真实执行；帧号＝设备 +0x38 经 FUN_6f0e3510 真实直读；让出体以替身计数）")
    m.call(E["ring_init"])
    hdr = [m.r32(G["ring_hdr"] + 4 * k) for k in range(3)]
    allid = m.rf(m.r32(G["ring_ptr"]), 12 * RING_SLOTS)
    A(hdr[1] == RING_SLOTS and hdr[2] != 0 and m.r32(G["ring_cur"]) == 0 and m.r32(G["frame_sum"]) == 0
      and m.r32(G["frame_last"]) == 0 and all(allid[12 * i:12 * i + 12] == IDENT12 for i in range(RING_SLOTS)),
      "初始化：环头 0x6fbc6bc8 定长 30000（容量 %d）、逐槽置 3×4 单位阵、游标／帧内累计／上次帧号清零" % hdr[0])
    mdl = RingModel()
    frame = 0
    m.w32(dev + 0x38, frame)
    m.flushes = 0
    bad_c = 0
    ops = []
    for _ in range(N_OPS):
        if rnd.random() < 0.15:
            frame += 1
            m.w32(dev + 0x38, frame)
        n = rnd.choice([0, rnd.randint(1, 40), rnd.randint(1, 200), rnd.randint(5000, 20000)])
        got_n = m.call(E["ring_alloc"], ecx=n)[0]
        want_n = mdl.alloc(n, frame)
        ops.append((n, frame))
        if got_n != (want_n & 0xFFFFFFFF):
            bad_c += 1
    A(bad_c == 0 and m.r32(G["ring_cur"]) == mdl.cursor and m.r32(G["frame_sum"]) == mdl.cum and m.flushes == mdl.flush
      and m.r32(G["frame_last"]) == frame,
      "环分配＝模型：%d 次调用（n=0→返 −1 不动状态；帧号变→帧内累计归零；累计≥15000→调让出体并清零；"
      "游标+槽超 30000→归 0 再分；返旧游标）不符=%d" % (N_OPS, bad_c))
    say("  终态：游标=%d 帧内累计=%d 让出次数=%d" % (m.r32(G["ring_cur"]), m.r32(G["frame_sum"]), m.flushes))
    say("")
    # ================= D =================
    say("D. 查表体 FUN_6f139060（ECX＝块号）")
    rp = m.r32(G["ring_ptr"])
    got_d = [m.call(E["lookup"], ecx=i)[0] for i in (-1, 0, 1, 29999)]
    A(got_d == [0, rp, rp + 0x30, rp + 29999 * 0x30],
      "块号 −1→0；否则 [0x6fbc6bd0] + 块号×0x30（12 浮点 3×4 矩阵槽；另两处调用站属逐几何集骨矩阵路径，E-0276④）")
    say("")
    # ================= E =================
    say("E. 层标签体 FUN_6f13c270（ECX＝材质层文档对象）")
    dl = m.alloc(0x48)
    bad_e = 0
    for fl in (0, 1, 2, 3, 0x80, 0xA1):
        for tx in (-1, 0, 1, 7):
            m.w32(dl + 4, fl, 0, 0)
            m.w32(dl + 0x24, tx & 0xFFFFFFFF)
            want = 11 if fl & 2 else 10 + 2 * (tx != -1)
            if m.call(E["tag"], ecx=dl)[0] != want:
                bad_e += 1
    A(bad_e == 0, "标签：层旗标 bit1（球面环境贴图）→11；否则 10＋2×[层 +0x24 纹理动画号≠−1]（无动画 10、有动画 12）；24 组合不符=%d" % bad_e)
    say("")
    # ================= F =================
    say("F. 通道计数体 FUN_6f137c80（ECX＝组记录 P，EDX＝趟记录 L）")
    P0 = m.alloc(0x24)
    L0 = m.alloc(0x2C)
    bad_f = 0
    for a in (0, 0x11110000):
        for b in (0, 0x22220000):
            for c in (-1, 0, 3):
                for d in (-1, 0, 2):
                    m.w32(P0 + 0x1C, a, b)
                    m.w32(L0 + 0x14, c & 0xFFFFFFFF, d & 0xFFFFFFFF)
                    want = (1 if (a != 0 and c != -1) else 0) + (1 if (b != 0 and d != -1) else 0)
                    if m.call(E["count"], ecx=P0, edx=L0)[0] != want:
                        bad_f += 1
    A(bad_f == 0, "计数＝[P+0x1c≠0 ∧ L+0x14≠−1]＋[P+0x20≠0 ∧ L+0x18≠−1]；16 组合不符=%d" % bad_f)
    say("")
    # ================= G =================
    say("G. GL 后端装载链 FUN_6f13ac00→FUN_6f137cc0→FUN_6f0e3950→槽 23→FUN_6f0f1150（真设备表＋真体；OPENGL32 导入与扩展过程指针截获）")
    frame += 1
    m.w32(dev + 0x38, frame)
    mdl.alloc(N_RING, frame)
    block = m.call(E["ring_alloc"], ecx=N_RING)[0]
    rbase = m.call(E["lookup"], ecx=block)[0]
    ring = [[f32(rnd.uniform(-4.0, 4.0)) for _ in range(12)] for _ in range(N_RING)]
    for i in range(N_RING):
        m.wf(rbase + 0x30 * i, *ring[i])
    baseobj = m.alloc(0x100)
    Pr = m.alloc(0x24)
    Lr = m.alloc(0x2C)
    esp0 = None
    stats = {"matrix": 0, "ident_cached": 0, "noop": 0, "n2": 0, "unit1": 0, "flag_off": 0, "ident_load": 0}
    bad_g = 0
    n_g = 0
    store = {}
    for _ in range(N_RAND):
        base_flags = rnd.choice([0x10, 0x14, 0x00, 0x04, 0x18, 0x90])
        idx = [rnd.choice([-1, 0, 1, 2, 3]), rnd.choice([-1, 0, 1, 2, 3])]
        tag = [rnd.choice([10, 11, 12]), rnd.choice([10, 11, 12])]
        if (base_flags & 0x10) and ((tag[0] >= 12 and idx[0] < 0) or (tag[1] >= 12 and idx[1] < 0)):
            continue                                   # 语料外：空基址读（构造缺省下标 −1 只配标签 10）
        Pd = {"tex": rnd.choice([0, 0x10001234]), "tex2": rnd.choice([0, 0x10005678])}
        Ld = {"idx": idx, "coord": [rnd.choice([-1, 0, 3]), rnd.choice([-1, 0, 2])], "tag": tag}
        flags = [rnd.randint(0, 1), rnd.randint(0, 1)]
        m.w32(baseobj + 0x94, base_flags, 0, 0, block)       # +0x94 旗标、+0xa0 环块号
        m.w32(Pr + 0x1C, Pd["tex"], Pd["tex2"])
        m.w32(Lr + 0xC, idx[0] & 0xFFFFFFFF, idx[1] & 0xFFFFFFFF, Ld["coord"][0] & 0xFFFFFFFF, Ld["coord"][1] & 0xFFFFFFFF)
        m.w32(Lr + 0x24, tag[0], tag[1])
        m.w32(G["flags"], *flags)
        m.log.clear()
        _, esp = m.call(E["load_layer"], args=(Lr,), ecx=baseobj, edx=Pr)
        esp0 = esp0 or esp
        n, units, want = consumer_model(ring, base_flags, Pd, Ld, flags, NUNITS, store)
        got_ev = ev_engine()
        flags_mem = [m.r32(G["flags"]), m.r32(G["flags"] + 4)]
        n_g += 1
        ok = same_ev(got_ev, want) and flags_mem == flags and esp == esp0
        for u, v16 in store.items():
            ok = ok and closev(m.rf(dev + 0x1A4 + 64 * u, 16), list(v16))
        if not ok:
            bad_g += 1
        if n == 0:
            stats["noop"] += 1
        if n == 2:
            stats["n2"] += 1
        if 1 in units:
            stats["unit1"] += 1
        if not (base_flags & 0x10) and units:
            stats["flag_off"] += 1
        for u in units:
            if base_flags & 0x10 and Ld["tag"][u] >= 12:
                stats["matrix"] += 1
            elif flags_mem[u] == 1:
                stats["ident_load"] += 1
            else:
                stats["ident_cached"] += 1
    A(bad_g == 0 and esp0 is not None,
      "装载链＝模型：%d 例不符=%d（模型：计数 n∉{1,2} 不动；n=2→单位 0、1；n=1→[P+0x20≠0 ∧ L+0x18≠−1] ? 单位 1 : 单位 0；"
      "每单位：基 +0x94 无 bit4→恒等；标签<12→旗标为 0 才装恒等并置 1；否则取 环块[下标] 装载并清旗标；"
      "每装一次＝（单元数>1：glActiveTextureARB／glClientActiveTextureARB(0x84c0+单位)）＋glMatrixMode(0x1702)＋glLoadMatrixf(展开 16 浮点)）"
      % (n_g, bad_g))
    say("  覆盖：取矩阵装载=%d 恒等装载=%d 恒等缓存跳过=%d n=0=%d n=2=%d 含单位 1=%d 基无 bit4=%d" % (
        stats["matrix"], stats["ident_load"], stats["ident_cached"], stats["noop"], stats["n2"], stats["unit1"], stats["flag_off"]))
    A(min(stats["matrix"], stats["ident_load"], stats["ident_cached"], stats["noop"], stats["n2"], stats["unit1"], stats["flag_off"]) >= 10,
      "七类分支各 ≥10 例")
    # 直接调通道装载体：单位 0／1 同式
    bad_u = 0
    m.w32(baseobj + 0x94, 0x10, 0, 0, block)
    m.w32(Lr + 0xC, 1, 2, 0, 0)                     # 下标：单位 0→槽 1，单位 1→槽 2
    m.w32(Lr + 0x24, 12, 11)                        # 标签：单位 0 取矩阵，单位 1 走恒等（缓存位 1 ⇒ 不动）
    steps = ((0, 1, 1, load_events(NUNITS, 0, ring[1]), [0, 1]),       # (单位, 旗标0 初值, 旗标1 初值, 期望事件, 期望旗标)
             (1, 0, 1, [], [0, 1]),                                    # 标签 11 且缓存位 1 ⇒ 不动
             (1, 0, 0, load_events(NUNITS, 1, IDENT12), [0, 1]))       # 标签 11 且缓存位 0 ⇒ 装恒等并置 1
    for u, f0, f1, want, flags_want in steps:
        m.w32(G["flags"], f0, f1)
        m.log.clear()
        m.call(E["load_unit"], args=(u,), ecx=baseobj, edx=Lr)
        if not same_ev(ev_engine(), want) or [m.r32(G["flags"]), m.r32(G["flags"] + 4)] != flags_want:
            bad_u += 1
    A(bad_u == 0, "直调 FUN_6f137cc0(基, L, 单位)：下标＝L[+0xc+4×单位]、标签＝L[+0x24+4×单位]（单位 0 取槽 1 矩阵；"
                  "单位 1 标签 11：缓存位 1 不动、缓存位 0 装恒等并置 1）不符=%d" % bad_u)
    # 复位体
    say("  复位体 FUN_6f13a9b0（能力块经 FUN_6f0e2da0 真实拷贝：循环次数＝设备 +0xac 纹理单元数；首次调用后缓存于 [0x6fbda4e0]）")
    m.w32(G["caps_seen"], m.r32(G["caps_seen"]) & ~1)
    bad_r = 0
    for force, f0, f1 in ((1, 0, 0), (0, 0, 1), (0, 0, 0), (1, 1, 1), (0, 1, 0)):
        flags = [f0, f1]
        m.w32(G["flags"], *flags)
        m.log.clear()
        m.call(E["reset"], ecx=force)
        want = reset_model(force, NUNITS, flags, NUNITS)
        got_r = ev_engine()
        if not (same_ev(got_r, want) and [m.r32(G["flags"]), m.r32(G["flags"] + 4)] == flags
                and m.r32(G["nunits_cap"]) == NUNITS):
            bad_r += 1
    A(bad_r == 0, "复位体：对前「设备 +0xac」个纹理单元——强制位非 0→全装恒等并置旗标；强制位 0→仅旗标为 0（持有非恒等矩阵）的单位（不符=%d）" % bad_r)
    # ================= H =================
    say("H. GL 作用式（16 浮点列主序矩阵乘列向量 (u,v,0,1)）")
    bad_h = 0
    for _ in range(200):
        m12 = [f32(rnd.uniform(-6.0, 6.0)) for _ in range(12)]
        u, v = f32(rnd.uniform(-3.0, 3.0)), f32(rnd.uniform(-3.0, 3.0))
        if not closev(gl_apply(expand12(m12), u, v), row_apply(m12, u, v), 1e-9):
            bad_h += 1
    A(bad_h == 0, "M_gl·(u,v,0,1) 的 x,y ＝ u·m0＋v·m3＋m9、u·m1＋v·m4＋m10（＝行向量 (u,v,1)·M3×4）；z 分量对二维纹理无作用；200 例不符=%d" % bad_h)
    say("")
    # ================= I =================
    say("I. D3D9 后端槽 23 FUN_6f0ed840（同一落域体 FUN_6f0e7140 后组 D3DMATRIX 调 IDirect3DDevice9::SetTransform）")
    dctx = m.alloc(0x800)
    fdev = m.alloc(8)                   # 合成 IDirect3DDevice9：[ctx+0x584]＝设备指针，[设备]＝虚表
    fvt = m.alloc(0x100)
    m.w32(dctx + 0x584, fdev)
    m.w32(fdev, fvt)
    m.w32(fvt + 0xB0, STUB_SETX)
    m.setx = []

    def setx_stub(mm, ab):
        mm.setx.append((mm.r32(ab + 4), tuple(mm.rf(mm.r32(ab + 8), 16))))
        return 3, 0

    m.add_func_hook(STUB_SETX, setx_stub)
    bad_i = 0
    for _ in range(N_D3D):
        m12 = [f32(rnd.uniform(-6.0, 6.0)) for _ in range(12)]
        unit = rnd.randint(0, 1)
        src = m.alloc(48)
        m.wf(src, *m12)
        m.setx.clear()
        m.call(E["d3d23"], args=(unit, src), ecx=dctx)
        wantD = [m12[0], m12[1], m12[2], 0.0, m12[3], m12[4], m12[5], 0.0, m12[9], m12[10], m12[11], 0.0, 0.0, 0.0, 0.0, 1.0]
        if len(m.setx) != 1 or m.setx[0][0] != 0x10 + unit or not closev(list(m.setx[0][1]), wantD):
            bad_i += 1
            continue
        m.log.clear()
        m.call(E["gl23"], args=(unit, src), ecx=dev)
        gl_ev = ev_engine()
        if not (len(gl_ev) == 4 and gl_ev[0] == ("glActiveTextureARB", 0x84C0 + unit)
                and gl_ev[1] == ("glClientActiveTextureARB", 0x84C0 + unit) and gl_ev[2] == ("glMatrixMode", 0x1702)
                and gl_ev[3][0] == "glLoadMatrixf" and gl_ev[3][1] == unit and closev(gl_ev[3][2], expand12(m12), 0.0)):
            bad_i += 1
    A(bad_i == 0, "D3D：SetTransform(0x10+单元, D)（D3DTS_TEXTURE0+单元），D 行主序＝[m0 m1 m2 0｜m3 m4 m5 0｜m9 m10 m11 0｜0 0 0 1]；"
                  "同输入直调 GL 槽 23 得展开 16 浮点（同一份 12 浮点、同一单元号）；%d 例（单元 0／1）不符=%d" % (N_D3D, bad_i))
    say("  注：D3D 的平移在 D 的第 3 行，按行向量读须输入第三坐标为 1 才与 GL 同值；D3D 路径的纹理坐标输入维数与纹理变换标志未取，"
        "D3D 侧最终作用式不在本件立论（项目 harness 走 -opengl，E-0230）")
    # ================= J =================
    say("J. 装载期建组记录 FUN_6f13ca00 → 逐层装载（合成材质 7 层；环块 4 槽）")
    m.call(0x6F04D0A0, args=(0x3C, 0x200), ecx=0x6FBC6A64)
    m.call(0x6F04D0A0, args=(0x40, 0x200), ecx=0x6FBC6A50)
    TX = fb.Tex(m, 10)
    base = m.alloc(0x100)
    m.w32(base + 8, TX.tbl)
    m.w32(base + 0x94, 0x10, 0, 0, block)
    cnt = m.alloc(4)
    m.w32(cnt, 3)
    specs = [{"flt": 0, "fl": 0x00, "tid": 3, "aid": 0, "cid": 0}, {"flt": 1, "fl": 0x10, "tid": 4, "aid": 1, "cid": 0},
             {"flt": 0, "fl": 0x00, "tid": 5, "aid": GSEQ_NONE, "cid": GSEQ_NONE},
             {"flt": 0, "fl": 0x02, "tid": 6, "aid": 0, "cid": 0},
             {"flt": 0, "fl": 0x00, "tid": 7, "aid": GSEQ_NONE, "cid": 4}, {"flt": 0, "fl": 0x80, "tid": 8, "aid": 2, "cid": 0},
             {"flt": 0, "fl": 0x00, "tid": 9, "aid": 3, "cid": 0}]
    mat, _c, _arr = fb.build_material(m, specs)
    batch, _ = m.call(E["create"], args=(mat, cnt), ecx=base, edx=base)
    Parr = m.r32(batch + 0x10)
    Larr = m.r32(m.r32(batch + 0x38) + 0x10)
    bad_j = 0
    rows = []
    want_rows = [(1, 0, "矩阵 槽0"), (1, 0, "矩阵 槽1"), (0, None, "不动"), (0, None, "不动"),
                 (1, 0, "恒等(缓存位清零后装载)"), (1, 0, "矩阵 槽2"), (1, 0, "矩阵 槽3")]
    for i, sp in enumerate(specs):
        P = Parr + 0x24 * i
        Lq = Larr + 0x2C * i
        txan = -1 if sp["aid"] == GSEQ_NONE else sp["aid"]
        cid = -1 if sp["cid"] == GSEQ_NONE else sp["cid"]
        want_tag = 11 if sp["fl"] & 2 else (12 if txan != -1 else 10)
        want_coord = -1 if sp["fl"] & 2 else cid
        ok = (s32(m.r32(Lq + 0xC)) == txan and m.r32(Lq + 0x24) == want_tag and s32(m.r32(Lq + 0x14)) == want_coord
              and m.r32(Lq + 0x10) == 0xFFFFFFFF and m.r32(Lq + 0x28) == 10 and m.r32(Lq + 0x18) == 0
              and m.r32(P + 0x1C) == TX.objs[sp["tid"]] and m.r32(P + 0x20) == 0)
        Pd = {"tex": m.r32(P + 0x1C), "tex2": m.r32(P + 0x20)}
        Ld = {"idx": [s32(m.r32(Lq + 0xC)), s32(m.r32(Lq + 0x10))],
              "coord": [s32(m.r32(Lq + 0x14)), s32(m.r32(Lq + 0x18))], "tag": [m.r32(Lq + 0x24), m.r32(Lq + 0x28)]}
        m.w32(G["flags"], 0, 0)
        m.log.clear()
        m.call(E["load_layer"], args=(Lq,), ecx=base, edx=P)
        flags = [0, 0]
        n, units, want = consumer_model(ring, 0x10, Pd, Ld, flags, NUNITS)
        got_ev = ev_engine()
        ok = ok and same_ev(got_ev, want) and [m.r32(G["flags"]), m.r32(G["flags"] + 4)] == flags
        kind = "不动"
        if n == 1:
            kind = "矩阵 槽%d" % Ld["idx"][0] if Ld["tag"][0] >= 12 else "恒等(缓存位清零后装载)"
        ok = ok and (n, 0 if n == 1 else None, kind) == want_rows[i]
        bad_j += 0 if ok else 1
        rows.append("层%d(fl=0x%x aid=%d cid=%d)→n=%d %s" % (i, sp["fl"], txan, cid, n, kind or "不动"))
    A(bad_j == 0, "装载期字段与逐层装载＝预期；%s" % "；".join(rows))
    say("  装载期：趟记录 L{+0xc←层 +0x24 纹理动画号，+0x10=−1，+0x14←(旗标 bit1 ? −1 : 层 +0x28 UV 集号)，+0x18=0，"
             "+0x24←标签体，+0x28=10}；组记录 P{+0x1c←贴图对象，+0x20=0}")
    say("")
    # ================= K =================
    say("K. 语料读数（菜单 8 模型）：各层 UV 集号／旗标／纹理动画号 → 生效面")
    corpus = {}
    for name, path in K.MODELS:
        arch, data = K.load(root, path)
        chunks = list(K.chunks(data))
        lays = [ly for t, p in chunks if t == "MTLS" for ly in KM.parse_layers_t(p)]
        texs = [p for t, p in chunks if t == "TEXS"]
        tnames = []
        if texs:
            tb = texs[0]
            tnames = [tb[4 + 268 * k:4 + 268 * k + 260].split(b"\0")[0].decode("latin-1") for k in range(len(tb) // 268)]
            tflags = [K.u32(tb, 268 * k + 264) for k in range(len(tb) // 268)]      # TEXS 记录 268 字节：[替换号 u32][名 260][旗标 u32]
        spans = fb.mtls_layer_spans([p for t, p in chunks if t == "MTLS"][0])
        geo = fb.geoset_materials([p for t, p in chunks if t == "GEOS"][0])
        ntx = len([r for t, p in chunks if t == "TXAN" for r in KM.parse_txan(p)])
        uvh = {}
        for ly in lays:
            uvh[ly["uvset"]] = uvh.get(ly["uvset"], 0) + 1
        txl = [(i, ly) for i, ly in enumerate(lays) if ly["f24"] != 0xFFFFFFFF]
        users = {}
        for i, ly in txl:
            mi = [mi for mi, (a, b) in enumerate(spans) if a <= i < b]
            users[i] = [g for g, gm in enumerate(geo) if gm in mi]
        corpus[name] = {"lays": lays, "tnames": tnames, "txl": txl, "uvh": uvh, "users": users, "ntx": ntx}
        say("  %-26s 生效档=%-10s 层 %d；UV 集号直方图=%s；TXAN %d 条" % (name, arch, len(lays), dict(sorted(uvh.items())), ntx))
        for i, ly in txl:
            say("      层%d：滤色=%d 旗标=0x%x 纹理=%d(%s，TEXS 旗标=0x%x) 纹理动画号=%d UV 集号=%d KMTF=%s ⇒ 材质%s←几何集%s" % (
                i, ly["filter"], ly["shading"], ly["tex"], tnames[ly["tex"]] if ly["tex"] < len(tnames) else "?",
                tflags[ly["tex"]] if ly["tex"] < len(tflags) else 0, ly["f24"], ly["uvset"],
                ("%d 键" % len(ly["kmtf"][2])) if ly["kmtf"] else "无",
                [mi for mi, (a, b) in enumerate(spans) if a <= i < b], users[i]))
    tx_all = [ly for c in corpus.values() for _i, ly in c["txl"]]
    A(sum(c["ntx"] for c in corpus.values()) == 3 and len(tx_all) == 3
      and all(ly["uvset"] == 0 and not (ly["shading"] & 2) for ly in tx_all)
      and all(c["ntx"] == 0 for n_, c in corpus.items() if n_ not in ("MainMenu3d", "MainMenu3D_exp")),
      "带纹理动画的层共 3 层（MainMenu3d 层 3／27＝Textures\cloudstile2.blp、MainMenu3D_exp 层 12＝SKY2.blp）：UV 集号皆 0、旗标无 bit1 ⇒ 标签 12、计数 1、单位 0 取矩阵；其余 6 模型零条")
    say("")
    # ================= L =================
    say("L. 验收向量：矩阵环 FUN_6f77c730（真档轨；全局钟 t 与「同键非全局轨@[0,dur) 时刻 t」两读数须相同）→ GL 16 浮点 → UV 作用")
    W = pe.World(m)
    gdur = m.alloc(4 * 64)
    gtime = m.alloc(4 * 64)
    m.w32(W.node + 0x5C, gtime)
    m.w32(W.data + 0x20, gdur)
    doc = m.alloc(0x54)
    rec28 = m.alloc(0x28)
    out12 = m.alloc(48)
    PL = m.alloc(0x24)
    LL = m.alloc(0x2C)
    frame += 1
    m.w32(dev + 0x38, frame)
    mdl.alloc(2, frame)
    block2 = m.call(E["ring_alloc"], ecx=2)[0]
    rbase2 = m.call(E["lookup"], ecx=block2)[0]
    m.w32(baseobj + 0x94, 0x10, 0, 0, block2)
    vecs = []
    bad_l = 0
    for name, txi in (("MainMenu3d", 0), ("MainMenu3d", 1), ("MainMenu3D_exp", 0)):
        arch, data = K.load(root, dict(K.MODELS)[name])
        chunks = list(K.chunks(data))
        rec = [r for t, p in chunks if t == "TXAN" for r in KM.parse_txan(p)][txi]
        durs = glbs(data)
        gqs = {v[1] for v in rec["tracks"].values()}
        gq = gqs.pop()
        dur = durs[gq]
        tk4, lts = {}, {}
        for tag, (lt, _g, keys) in rec["tracks"].items():
            nv = KM.TXD[tag]
            tk4[tag] = [(k[0], k[1], k[2][:nv], k[2][nv:]) if k[2] is not None else k[:2] for k in keys]
            lts[tag] = lt
        say("  %s TXAN[%d]：全局序列 %d（%d ms）；%s" % (name, txi, gq, dur, "；".join(
            "%s lt%d×%d" % (tag, lts[tag], len(tk4[tag])) for tag in ("KTAR", "KTAS", "KTAT") if tag in tk4)))

        def ring_eval(use_global, t):
            m.w(doc, b"\0" * 0x54)
            m.w(rec28, b"\0" * 0x28)
            W.setup([(0, dur)], 0, t, 0)
            m.w32(W.node + 0x60, 64)
            if use_global:
                m.w32(gdur + 4 * gq, dur)
                m.w32(gtime + 4 * gq, t)
            for tag, off in (("KTAT", 0x00), ("KTAR", 0x1C), ("KTAS", 0x38)):
                if tag in tk4:
                    trk = W.track("quat" if KM.TXD[tag] == 4 else "vec3", lts[tag], gq if use_global else GSEQ_NONE, tk4[tag])
                    m.w32(doc + off, *m.r32(trk, 7))
            m.wf(out12, *([7.5] * 12))
            m.call(E["txring"], args=(rec28, out12), ecx=W.ctx, edx=doc)
            return list(m.rf(out12, 12))

        for t in (0, dur // 4, dur // 2, 3 * dur // 4, dur - 1):
            m12 = ring_eval(True, t)
            m12n = ring_eval(False, t)
            model = KM.txan_model({tag: (lts[tag], GSEQ_NONE, tk4[tag]) for tag in tk4}, 0, dur, t)
            m.wf(rbase2 + 0x30 * txi, *m12)
            m.w32(PL + 0x1C, 0x10001234, 0)
            m.w32(LL + 0xC, txi, 0xFFFFFFFF, 0, 0)
            m.w32(LL + 0x24, 12, 10)
            m.w32(G["flags"], 0, 0)
            m.log.clear()
            m.call(E["load_layer"], args=(LL,), ecx=baseobj, edx=PL)
            got_ev = ev_engine()
            ok = (closev(m12, m12n) and closev(m12, model, 1e-6) and len(got_ev) == 4
                  and got_ev[0] == ("glActiveTextureARB", 0x84C0) and got_ev[1] == ("glClientActiveTextureARB", 0x84C0)
                  and got_ev[2] == ("glMatrixMode", 0x1702)
                  and got_ev[3][0] == "glLoadMatrixf" and got_ev[3][1] == 0 and closev(got_ev[3][2], expand12(m12), 0.0))
            bad_l += 0 if ok else 1
            vecs.append((name, txi, gq, dur, t, m12, got_ev[3][2] if len(got_ev) == 4 else None))
    A(bad_l == 0, "15 条向量：全局钟读数＝非全局读数＝第 59 轮模型；装载链在单位 0 装入展开 16 浮点（不符=%d）" % bad_l)
    for name, txi, gq, dur, t, m12, m16 in vecs:
        if m16 is None:
            continue
        corners = " ".join("(%g,%g)→(%s)" % (u, v, ",".join("%.6g" % x for x in gl_apply(m16, u, v)[:2])) for u, v in ((0, 0), (1, 0), (0, 1), (1, 1)))
        say("  %s TXAN%d 全局钟 t=%d ⇒ M3×4=%s；glLoadMatrixf 单位 0＝%s" % (name, txi, t, fmt(m12), fmt(m16)))
        say("      UV 作用（行向量·M 取 x,y）：%s" % corners)
    A(len(vecs) == 15, "TXAN 纹理矩阵验收向量 15 条")
    say("")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    print(tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    if out_path and all(asserts):
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
