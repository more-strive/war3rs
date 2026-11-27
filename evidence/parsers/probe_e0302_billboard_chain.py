# probe_e0302_billboard_chain.py -- E-0302 看板参考向量「上游实参序」跨函数执行对拍＋相机宿主矩阵来源
#   （v1，2026-11-27 菜单台账第 62 轮取证窗 L2 续班；零桥零码）
#   承接：e0302.md 第 59 轮事实⑮（看板参考向量＝相机前向：落点 ctx+0x4c 已执行对拍；「上游实参序」仅指令钉值、
#   「0 路把两对象指针当 vec3、无几何意义」为读法）与第 59 轮未决 1／6（宿主 FUN_6f12f3b0 实参矩阵来源、0 路语义）。
#   本件用 uc_emu32 把整条上游按真实字节串起来执行（替身只落在与本链无关的旁支上）：
#     A. 目标身份与工具；
#     B. 钉值（线性可达逐指令）＋调用站／数据引用扫描＋常量；
#     C. 非 0 路：菜单模型带控制器 FUN_6f2d8110 →(有 CAMS) FUN_6f76f9b0〔相机轨 #8→target、#7→eye〕
#        → FUN_6f7637e0 → FUN_6f12f0a0 → FUN_6f12e900 → FUN_6f77c260 → 行走器 FUN_6f77cc30 → 看板体入口实读：
#        逐站指针同一（eye／target 两局部向量自上而下原指针透传）、帧带 +0x30／+0x34、看板体实读＝normalize(target−eye)、
#        骨调色板条目＝「同输入直调行走器」逐位相同；尺度选择 1.0／1.5；反向对照（两轨对调 ⇒ 参考向量反向）；
#     D. 0 路（无 CAMS）：FUN_6f2d8110 以局部向量 target=(0,0,0)、eye=(0,0,1) 调 FUN_6f76f960 ⇒ 参考向量 (0,0,−1)；
#     E. 精灵路相机宿主 FUN_6f12f3b0：门、压栈换顶、实参、相机记录环入口所见；
#     F. 宿主矩阵的两个生产体（精灵模型绘制 FUN_6f1820c0／FUN_6f182300 的栈矩阵）与 FUN_6f12f410 的不可达性；
#        FUN_6f137170／FUN_6f1ab240／FUN_6f780120 的执行读数；
#     G. 带渲染路相机宿主 FUN_6f12f7e0 → FUN_6f12ec90 → FUN_6f77c280：压栈、栈顶、实参。
#   不含：真实相机轨采样值（相机读取体 FUN_6f18ea90 以替身写入已知向量）、CAMS 有无判定体 FUN_6f185810 的内部、
#   像素读数。确定性：固定种子；无时间戳；连续两次运行输出同 sha256。任一断言不过则不写摘要。
# 用法: python -I probe_e0302_billboard_chain.py <Game.dll> <输出摘要.txt>
import contextlib
import hashlib
import importlib.util
import io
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
xr = uc.xr
bbm = _load("probe_e0302_billboard_emu")
pt = bbm.pt
GAME_SHA = fb.pe.GAME_SHA
E = {"ctrl": 0x6F2D8110, "cam": 0x6F76F9B0, "cam0": 0x6F76F960, "cam0b": 0x6F7668E0, "spawn_get": 0x6F766840,
     "band_render": 0x6F7637E0, "frame_render": 0x6F12F0A0, "per_frame": 0x6F12E900, "anim_entry": 0x6F77C260,
     "walk": 0x6F77CC30, "host": 0x6F12F3B0, "host_ang": 0x6F12F410, "cam_ring_entry": 0x6F77C1D0, "cam_ring": 0x6F77C2F0,
     "copy33": 0x6F137170, "top_set": 0x6F780120, "row_scale": 0x6F1AB240, "post_render": 0x6F12F7E0,
     "sprite_draw_a": 0x6F1820C0, "sprite_draw_b": 0x6F182300, "cam_get": 0x6F18EA90, "band_cam_pass": 0x6F77C280}
SITES = {      # 调用站（E8/E9 rel32；按地址升序）
    E["host"]: [0x6F12F467, 0x6F182199, 0x6F18242B], E["host_ang"]: [],
    E["cam0"]: [0x6F2D8215], E["cam0b"]: [0x6F7706CE], E["cam"]: [0x6F2D8150, 0x6F2D843B], E["ctrl"]: [],
    E["band_render"]: [0x6F7668F7, 0x6F76F97D, 0x6F76FA29],
    E["frame_render"]: [0x6F0A4584, 0x6F0A6DB8, 0x6F12F25A, 0x6F12F2D8, 0x6F1822AB, 0x6F18253D, 0x6F74E9F2, 0x6F74EA54,
                        0x6F752F7E, 0x6F763850],
    E["cam_ring_entry"]: [0x6F12F401], E["anim_entry"]: [0x6F12EA2B, 0x6F12EC2F],
    E["band_cam_pass"]: [0x6F12ECA9],
    E["copy33"]: [0x6F182102, 0x6F182345, 0x6F18265F, 0x6F182795, 0x6F76C877],
    E["post_render"]: [0x6F1822E8, 0x6F1825BD, 0x6F1826B0, 0x6F1827E6, 0x6F76385A],
    E["sprite_draw_a"]: [], E["sprite_draw_b"]: [],
}
G_MAT = 0x6FBEE648
VT_UBER, VT_SPR_A, VT_SPR_A2, VT_UBER2 = 0x6F9647BC, 0x6F964700, 0x6F9648E0, 0x6F96485C
N_CASES, N0, N_HOST, N_AUX = 48, 12, 60, 50
STUBS = ((0x6F190160, (1, 0)), (0x6F139860, (0, 0)), (0x6F139AE0, (1, 0)), (0x6F76D1B0, (0, 0)),
         (0x6F19A2F0, (0, 0)), (0x6F199DD0, (3, 0)), (0x6F12FDC0, (0, 0)), (0x6F12FD20, (0, 0)), (0x6F12FD30, (0, 0)),
         (0x6F04F1A0, (1, 0)), (0x6F12EE90, (0, 1)), (0x6F33D280, (0, 0)), (0x6F878580, (1, 0)), (0x6F0CA3C0, (0, 0)),
         (0x6F18EC20, (3, 0)))
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PINS = {
        0x6F2D8110: 'push ebp',
        0x6F2D8111: 'mov ebp, esp',
        0x6F2D8113: 'sub esp, 0x18',
        0x6F2D8116: 'push esi',
        0x6F2D8117: 'push edi',
        0x6F2D8118: 'mov edi, ecx',
        0x6F2D811A: 'mov ecx, dword ptr [edi + 0x190]',
        0x6F2D8120: 'test ecx, ecx',
        0x6F2D8122: 'je 0x6f2d8292',
        0x6F2D8128: 'call 0x6f0a3300',
        0x6F2D812D: 'xor edx, edx',
        0x6F2D812F: 'mov ecx, eax',
        0x6F2D8131: 'call 0x6f185810',
        0x6F2D8136: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F2D813B: 'mov esi, eax',
        0x6F2D813D: 'push ecx',
        0x6F2D813E: 'movss dword ptr [esp], xmm0',
        0x6F2D8143: 'test esi, esi',
        0x6F2D8145: 'je 0x6f2d81e5',
        0x6F2D814B: 'mov edx, dword ptr [ebp + 0x10]',
        0x6F2D814E: 'mov ecx, esi',
        0x6F2D8150: 'call 0x6f76f9b0',
        0x6F2D8155: 'cmp dword ptr [0x6fbe559c], 0',
        0x6F2D815C: 'je 0x6f2d81d9',
        0x6F2D815E: 'lea eax, [ebp - 0xc]',
        0x6F2D8161: 'mov dword ptr [ebp - 0xc], 0',
        0x6F2D8168: 'push eax',
        0x6F2D8169: 'mov edx, 7',
        0x6F2D816E: 'mov dword ptr [ebp - 8], 0',
        0x6F2D8175: 'mov ecx, esi',
        0x6F2D8177: 'mov dword ptr [ebp - 4], 0',
        0x6F2D817E: 'mov dword ptr [ebp - 0x18], 0',
        0x6F2D8185: 'mov dword ptr [ebp - 0x14], 0',
        0x6F2D818C: 'mov dword ptr [ebp - 0x10], 0',
        0x6F2D8193: 'call 0x6f18ea90',
        0x6F2D8198: 'lea eax, [ebp - 0x18]',
        0x6F2D819B: 'mov edx, 8',
        0x6F2D81A0: 'push eax',
        0x6F2D81A1: 'mov ecx, esi',
        0x6F2D81A3: 'call 0x6f18ea90',
        0x6F2D81A8: 'mov ecx, dword ptr [0x6fbe559c]',
        0x6F2D81AE: 'lea eax, [ebp - 0xc]',
        0x6F2D81B1: 'push 0',
        0x6F2D81B3: 'push eax',
        0x6F2D81B4: 'mov edx, 1',
        0x6F2D81B9: 'call 0x6f18ec20',
        0x6F2D81BE: 'mov ecx, dword ptr [0x6fbe559c]',
        0x6F2D81C4: 'lea eax, [ebp - 0x18]',
        0x6F2D81C7: 'push 0',
        0x6F2D81C9: 'push eax',
        0x6F2D81CA: 'xor edx, edx',
        0x6F2D81CC: 'call 0x6f18ec20',
        0x6F2D81D1: 'lea ecx, [ebp - 0xc]',
        0x6F2D81D4: 'call 0x6f33d280',
        0x6F2D81D9: 'mov ecx, esi',
        0x6F2D81DB: 'call 0x6f04f1a0',
        0x6F2D81E0: 'jmp 0x6f2d8292',
        0x6F2D81E5: 'lea edx, [ebp - 0x18]',
        0x6F2D81E8: 'mov dword ptr [ebp - 0x18], 0',
        0x6F2D81EF: 'lea ecx, [ebp - 0xc]',
        0x6F2D81F2: 'mov dword ptr [ebp - 0x14], 0',
        0x6F2D81F9: 'mov dword ptr [ebp - 0x10], 0',
        0x6F2D8200: 'mov dword ptr [ebp - 0xc], 0',
        0x6F2D8207: 'mov dword ptr [ebp - 8], 0',
        0x6F2D820E: 'mov dword ptr [ebp - 4], 0x3f800000',
        0x6F2D8215: 'call 0x6f76f960',
        0x6F2D821A: 'mov ecx, dword ptr [0x6fbe559c]',
        0x6F2D8220: 'test ecx, ecx',
        0x6F2D8222: 'je 0x6f2d82ac',
        0x6F2D8228: 'push 0',
        0x6F2D822A: 'lea eax, [ebp - 0x18]',
        0x6F2D822D: 'mov dword ptr [ebp - 0x18], 0',
        0x6F2D8234: 'push eax',
        0x6F2D8235: 'mov edx, 1',
        0x6F2D823A: 'mov dword ptr [ebp - 0x14], 0',
        0x6F2D8241: 'mov dword ptr [ebp - 0x10], 0',
        0x6F2D8248: 'call 0x6f18ec20',
        0x6F2D824D: 'mov ecx, dword ptr [0x6fbe559c]',
        0x6F2D8253: 'lea eax, [ebp - 0x18]',
        0x6F2D8256: 'push 0',
        0x6F2D8258: 'push eax',
        0x6F2D8259: 'xor edx, edx',
        0x6F2D825B: 'mov dword ptr [ebp - 0x18], 0',
        0x6F2D8262: 'mov dword ptr [ebp - 0x14], 0',
        0x6F2D8269: 'mov dword ptr [ebp - 0x10], 0',
        0x6F2D8270: 'call 0x6f18ec20',
        0x6F2D8275: 'lea ecx, [ebp - 0x18]',
        0x6F2D8278: 'mov dword ptr [ebp - 0x18], 0',
        0x6F2D827F: 'mov dword ptr [ebp - 0x14], 0',
        0x6F2D8286: 'mov dword ptr [ebp - 0x10], 0',
        0x6F2D828D: 'call 0x6f33d280',
        0x6F2D8292: 'mov ecx, dword ptr [0x6fbe559c]',
        0x6F2D8298: 'test ecx, ecx',
        0x6F2D829A: 'je 0x6f2d82ac',
        0x6F2D829C: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F2D82A1: 'push ecx',
        0x6F2D82A2: 'movss dword ptr [esp], xmm0',
        0x6F2D82A7: 'call 0x6f878580',
        0x6F2D82AC: 'push dword ptr [ebp + 0x10]',
        0x6F2D82AF: 'movss xmm0, dword ptr [ebp + 0xc]',
        0x6F2D82B4: 'mov ecx, edi',
        0x6F2D82B6: 'sub esp, 8',
        0x6F2D82B9: 'movss dword ptr [esp + 4], xmm0',
        0x6F2D82BF: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F2D82C4: 'movss dword ptr [esp], xmm0',
        0x6F2D82C9: 'call 0x6f0ca3c0',
        0x6F2D82CE: 'pop edi',
        0x6F2D82CF: 'pop esi',
        0x6F2D82D0: 'mov esp, ebp',
        0x6F2D82D2: 'pop ebp',
        0x6F2D82D3: 'ret 0xc',
        0x6F76F9B0: 'push ebp',
        0x6F76F9B1: 'mov ebp, esp',
        0x6F76F9B3: 'sub esp, 0x18',
        0x6F76F9B6: 'push esi',
        0x6F76F9B7: 'push edi',
        0x6F76F9B8: 'lea eax, [ebp - 0xc]',
        0x6F76F9BB: 'mov dword ptr [ebp - 0x18], 0',
        0x6F76F9C2: 'mov esi, edx',
        0x6F76F9C4: 'mov dword ptr [ebp - 0x14], 0',
        0x6F76F9CB: 'push eax',
        0x6F76F9CC: 'mov edx, 8',
        0x6F76F9D1: 'mov dword ptr [ebp - 0x10], 0',
        0x6F76F9D8: 'mov edi, ecx',
        0x6F76F9DA: 'mov dword ptr [ebp - 0xc], 0',
        0x6F76F9E1: 'mov dword ptr [ebp - 8], 0',
        0x6F76F9E8: 'mov dword ptr [ebp - 4], 0',
        0x6F76F9EF: 'call 0x6f18ea90',
        0x6F76F9F4: 'lea eax, [ebp - 0x18]',
        0x6F76F9F7: 'mov edx, 7',
        0x6F76F9FC: 'push eax',
        0x6F76F9FD: 'mov ecx, edi',
        0x6F76F9FF: 'call 0x6f18ea90',
        0x6F76FA04: 'push 0',
        0x6F76FA06: 'mov edx, esi',
        0x6F76FA08: 'mov ecx, edi',
        0x6F76FA0A: 'call 0x6f190160',
        0x6F76FA0F: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F76FA14: 'lea eax, [ebp - 0xc]',
        0x6F76FA17: 'push ecx',
        0x6F76FA18: 'movss dword ptr [esp], xmm0',
        0x6F76FA1D: 'push eax',
        0x6F76F960: 'push ebp',
        0x6F76F961: 'mov ebp, esp',
        0x6F76F963: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F76F968: 'push esi',
        0x6F76F969: 'push edi',
        0x6F76F96A: 'push ecx',
        0x6F76F96B: 'mov esi, edx',
        0x6F76F96D: 'movss dword ptr [esp], xmm0',
        0x6F76F972: 'mov edi, ecx',
        0x6F76F974: 'push esi',
        0x6F76F975: 'push edi',
        0x6F76F976: 'call 0x6f766840',
        0x6F76F97B: 'mov ecx, eax',
        0x6F76F97D: 'call 0x6f7637e0',
        0x6F76F982: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F76F987: 'push esi',
        0x6F76F988: 'push edi',
        0x6F76F989: 'push ecx',
        0x6F76F98A: 'movss dword ptr [esp], xmm0',
        0x6F76F98F: 'call 0x6f199dd0',
        0x6F76F994: 'mov ecx, eax',
        0x6F76F996: 'call 0x6f19a2f0',
        0x6F76F99B: 'pop edi',
        0x6F76F99C: 'pop esi',
        0x6F76F99D: 'pop ebp',
        0x6F7668E0: 'push ebp',
        0x6F7668E1: 'mov ebp, esp',
        0x6F7668E3: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F7668E8: 'push ecx',
        0x6F7668E9: 'movss dword ptr [esp], xmm0',
        0x6F7668EE: 'push edx',
        0x6F7668EF: 'push ecx',
        0x6F7668F0: 'call 0x6f766840',
        0x6F7668F5: 'mov ecx, eax',
        0x6F7668F7: 'call 0x6f7637e0',
        0x6F7668FC: 'pop ebp',
        0x6F7668FD: 'ret 4',
        0x6F7637E0: 'push ebp',
        0x6F7637E1: 'mov ebp, esp',
        0x6F7637E3: 'push ebx',
        0x6F7637E4: 'mov ebx, ecx',
        0x6F7637E6: 'push esi',
        0x6F7637E7: 'push edi',
        0x6F7637E8: 'mov esi, dword ptr [ebx + 0xc]',
        0x6F7637EB: 'call 0x6f139860',
        0x6F7637F0: 'xor edi, edi',
        0x6F7637F2: 'cmp dword ptr [ebx + 8], edi',
        0x6F7637F5: 'jbe 0x6f76387f',
        0x6F7637FB: 'add esi, 4',
        0x6F7637FE: 'mov edi, edi',
        0x6F763800: 'cmp dword ptr [esi + 0x30], 0',
        0x6F763804: 'mov ecx, dword ptr [esi - 4]',
        0x6F763807: 'je 0x6f76381e',
        0x6F763809: 'mov dword ptr [esi + 0x30], 0',
        0x6F763810: 'call 0x6f04f1a0',
        0x6F763815: 'mov dword ptr [esi - 4], 0',
        0x6F76381C: 'jmp 0x6f763876',
        0x6F76381E: 'test ecx, ecx',
        0x6F763820: 'je 0x6f763876',
        0x6F763822: 'call 0x6f12ee90',
        0x6F763827: 'test byte ptr [esi + 0x34], 2',
        0x6F76382B: 'je 0x6f763837',
        0x6F76382D: 'movss xmm0, dword ptr [0x6f95d544]',
        0x6F763835: 'jmp 0x6f76383f',
        0x6F763837: 'movss xmm0, dword ptr [0x6f950d8c]',
        0x6F76383F: 'push dword ptr [ebp + 0xc]',
        0x6F763842: 'mov edx, esi',
        0x6F763844: 'push dword ptr [ebp + 8]',
        0x6F763847: 'push ecx',
        0x6F763848: 'mov ecx, dword ptr [esi - 4]',
        0x6F76384B: 'movss dword ptr [esp], xmm0',
        0x6F763850: 'call 0x6f12f0a0',
        0x6F763855: 'mov ecx, dword ptr [esi - 4]',
        0x6F763858: 'mov edx, esi',
        0x6F76385A: 'call 0x6f12f7e0',
        0x6F12F0A0: 'push ebp',
        0x6F12F0A1: 'mov ebp, esp',
        0x6F12F0A3: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F12F0A8: 'xor eax, eax',
        0x6F12F0AA: 'subss xmm0, dword ptr [0x6f950d8c]',
        0x6F12F0B2: 'push esi',
        0x6F12F0B3: 'mov esi, ecx',
        0x6F12F0B5: 'push edi',
        0x6F12F0B6: 'cvtps2pd xmm0, xmm0',
        0x6F12F0B9: 'mov edi, dword ptr [esi + 0x9c]',
        0x6F12F0BF: 'andpd xmm0, xmmword ptr [0x6f95a890]',
        0x6F12F0C7: 'cvtpd2ps xmm1, xmm0',
        0x6F12F0CB: 'movss xmm0, dword ptr [0x6f961838]',
        0x6F12F0D3: 'comiss xmm0, xmm1',
        0x6F12F0D6: 'seta al',
        0x6F12F0D9: 'test eax, eax',
        0x6F12F0DB: 'jne 0x6f12f0e6',
        0x6F12F0DD: 'or dword ptr [esi + 0x94], 4',
        0x6F12F0E4: 'jmp 0x6f12f0ed',
        0x6F12F0E6: 'and dword ptr [esi + 0x94], 0xfffffffb',
        0x6F12F0ED: 'movdqu xmm0, xmmword ptr [edx]',
        0x6F12F0F1: 'mov ecx, edx',
        0x6F12F0F3: 'movdqu xmmword ptr [esi + 0x64], xmm0',
        0x6F12F0F8: 'movdqu xmm0, xmmword ptr [edx + 0x10]',
        0x6F12F0FD: 'movdqu xmmword ptr [esi + 0x74], xmm0',
        0x6F12F102: 'movdqu xmm0, xmmword ptr [edx + 0x20]',
        0x6F12F107: 'movdqu xmmword ptr [esi + 0x84], xmm0',
        0x6F12F10F: 'mov eax, dword ptr [0x6fbee648]',
        0x6F12F114: 'movdqu xmm0, xmmword ptr [eax]',
        0x6F12F118: 'movdqu xmmword ptr [eax + 0x30], xmm0',
        0x6F77C260: 'test byte ptr [ecx + 0x54], 0x80',
        0x6F77C264: 'mov eax, dword ptr [ecx + 0x44]',
        0x6F77C267: 'push edx',
        0x6F77C268: 'mov edx, eax',
        0x6F77C26A: 'je 0x6f77c272',
        0x6F77C26C: 'call 0x6f77cc30',
        0x6F77C271: 'ret ',
        0x6F77C272: 'call 0x6f77cab0',
        0x6F77C277: 'ret ',
        0x6F12F3B0: 'push esi',
        0x6F12F3B1: 'mov esi, ecx',
        0x6F12F3B3: 'cmp dword ptr [esi + 0x98], 0',
        0x6F12F3BA: 'je 0x6f12f40d',
        0x6F12F3BC: 'test byte ptr [esi + 0x94], 0x10',
        0x6F12F3C3: 'je 0x6f12f40d',
        0x6F12F3C5: 'mov eax, dword ptr [0x6fbee648]',
        0x6F12F3CA: 'mov ecx, edx',
        0x6F12F3CC: 'movdqu xmm0, xmmword ptr [eax]',
        0x6F12F3D0: 'movdqu xmmword ptr [eax + 0x30], xmm0',
        0x6F12F3D5: 'movdqu xmm0, xmmword ptr [eax + 0x10]',
        0x6F12F3DA: 'movdqu xmmword ptr [eax + 0x40], xmm0',
        0x6F12F3DF: 'movdqu xmm0, xmmword ptr [eax + 0x20]',
        0x6F12F3E4: 'movdqu xmmword ptr [eax + 0x50], xmm0',
        0x6F12F3E9: 'add dword ptr [0x6fbee648], 0x30',
        0x6F12F3F0: 'call 0x6f780120',
        0x6F12F3F5: 'mov ecx, dword ptr [esi + 0x98]',
        0x6F12F3FB: 'lea edx, [esi + 0xfc]',
        0x6F12F401: 'call 0x6f77c1d0',
        0x6F12F406: 'sub dword ptr [0x6fbee648], 0x30',
        0x6F12F40D: 'pop esi',
        0x6F12F40E: 'ret ',
        0x6F12F410: 'push ebp',
        0x6F12F411: 'mov ebp, esp',
        0x6F12F413: 'sub esp, 0x30',
        0x6F12F416: 'movaps xmm0, xmmword ptr [0x6f95ac20]',
        0x6F12F41D: 'mov eax, edx',
        0x6F12F41F: 'mov edx, dword ptr [ebp + 0xc]',
        0x6F12F422: 'push esi',
        0x6F12F423: 'movups xmmword ptr [ebp - 0x30], xmm0',
        0x6F12F427: 'mov esi, ecx',
        0x6F12F429: 'lea ecx, [ebp - 0x30]',
        0x6F12F42C: 'movaps xmm0, xmmword ptr [0x6f95ac20]',
        0x6F12F433: 'movups xmmword ptr [ebp - 0x20], xmm0',
        0x6F12F437: 'push ecx',
        0x6F12F438: 'movaps xmm0, xmmword ptr [0x6f95ac20]',
        0x6F12F43F: 'sub esp, 8',
        0x6F12F442: 'movups xmmword ptr [ebp - 0x10], xmm0',
        0x6F12F446: 'mov ecx, eax',
        0x6F12F448: 'movss xmm0, dword ptr [ebp + 0x10]',
        0x6F12F44D: 'movss dword ptr [esp + 4], xmm0',
        0x6F12F453: 'movss xmm0, dword ptr [ebp + 8]',
        0x6F12F458: 'movss dword ptr [esp], xmm0',
        0x6F12F45D: 'call 0x6f12e120',
        0x6F12F462: 'lea edx, [ebp - 0x30]',
        0x6F12F465: 'mov ecx, esi',
        0x6F12F467: 'call 0x6f12f3b0',
        0x6F12F46C: 'pop esi',
        0x6F12F46D: 'mov esp, ebp',
        0x6F12F46F: 'pop ebp',
        0x6F12F470: 'ret 0xc',
        0x6F137170: 'push ebp',
        0x6F137171: 'mov ebp, esp',
        0x6F137173: 'mov edx, dword ptr [ebp + 8]',
        0x6F137176: 'mov eax, dword ptr [edx]',
        0x6F137178: 'mov dword ptr [ecx], eax',
        0x6F13717A: 'mov eax, dword ptr [edx + 4]',
        0x6F13717D: 'mov dword ptr [ecx + 4], eax',
        0x6F137180: 'mov eax, dword ptr [edx + 8]',
        0x6F137183: 'mov dword ptr [ecx + 8], eax',
        0x6F137186: 'mov eax, dword ptr [edx + 0xc]',
        0x6F137189: 'mov dword ptr [ecx + 0xc], eax',
        0x6F13718C: 'mov eax, dword ptr [edx + 0x10]',
        0x6F13718F: 'mov dword ptr [ecx + 0x10], eax',
        0x6F137192: 'mov eax, dword ptr [edx + 0x14]',
        0x6F137195: 'mov dword ptr [ecx + 0x14], eax',
        0x6F137198: 'mov eax, dword ptr [edx + 0x18]',
        0x6F13719B: 'mov dword ptr [ecx + 0x18], eax',
        0x6F13719E: 'mov eax, dword ptr [edx + 0x1c]',
        0x6F1371A1: 'mov dword ptr [ecx + 0x1c], eax',
        0x6F1371A4: 'mov eax, dword ptr [edx + 0x20]',
        0x6F1371A7: 'mov dword ptr [ecx + 0x20], eax',
        0x6F1371AA: 'mov eax, ecx',
        0x6F1371AC: 'mov dword ptr [ecx + 0x24], 0',
        0x6F1371B3: 'mov dword ptr [ecx + 0x28], 0',
        0x6F1371BA: 'mov dword ptr [ecx + 0x2c], 0',
        0x6F1371C1: 'pop ebp',
        0x6F1371C2: 'ret 4',
        0x6F780120: 'mov eax, dword ptr [0x6fbee648]',
        0x6F780125: 'movdqu xmm0, xmmword ptr [ecx]',
        0x6F780129: 'movdqu xmmword ptr [eax], xmm0',
        0x6F78012D: 'mov eax, dword ptr [0x6fbee648]',
        0x6F780132: 'movdqu xmm0, xmmword ptr [ecx + 0x10]',
        0x6F780137: 'movdqu xmmword ptr [eax + 0x10], xmm0',
        0x6F78013C: 'mov eax, dword ptr [0x6fbee648]',
        0x6F780141: 'movdqu xmm0, xmmword ptr [ecx + 0x20]',
        0x6F780146: 'movdqu xmmword ptr [eax + 0x20], xmm0',
        0x6F78014B: 'ret ',
        0x6F1AB240: 'push ebp',
        0x6F1AB241: 'mov ebp, esp',
        0x6F1AB243: 'movss xmm0, dword ptr [ecx]',
        0x6F1AB247: 'mov eax, dword ptr [ebp + 8]',
        0x6F1AB24A: 'movss xmm1, dword ptr [eax]',
        0x6F1AB24E: 'mulss xmm0, xmm1',
        0x6F1AB252: 'movss dword ptr [ecx], xmm0',
        0x6F1AB256: 'movss xmm0, dword ptr [ecx + 4]',
        0x6F1AB25B: 'mulss xmm0, xmm1',
        0x6F1AB25F: 'movss dword ptr [ecx + 4], xmm0',
        0x6F1AB264: 'movss xmm0, dword ptr [ecx + 8]',
        0x6F1AB269: 'mulss xmm0, xmm1',
        0x6F1AB26D: 'movss dword ptr [ecx + 8], xmm0',
        0x6F1AB272: 'movss xmm1, dword ptr [eax + 4]',
        0x6F1AB277: 'movss xmm0, dword ptr [ecx + 0xc]',
        0x6F1AB27C: 'mulss xmm0, xmm1',
        0x6F1AB280: 'movss dword ptr [ecx + 0xc], xmm0',
        0x6F1AB285: 'movaps xmm0, xmm1',
        0x6F1AB288: 'mulss xmm0, dword ptr [ecx + 0x10]',
        0x6F1AB28D: 'mulss xmm1, dword ptr [ecx + 0x14]',
        0x6F1AB292: 'movss dword ptr [ecx + 0x10], xmm0',
        0x6F1AB297: 'movss dword ptr [ecx + 0x14], xmm1',
        0x6F1AB29C: 'movss xmm1, dword ptr [eax + 8]',
        0x6F1AB2A1: 'movss xmm0, dword ptr [ecx + 0x18]',
        0x6F1AB2A6: 'mulss xmm0, xmm1',
        0x6F1AB2AA: 'movss dword ptr [ecx + 0x18], xmm0',
        0x6F1AB2AF: 'movss xmm0, dword ptr [ecx + 0x1c]',
        0x6F1AB2B4: 'mulss xmm0, xmm1',
        0x6F1AB2B8: 'movss dword ptr [ecx + 0x1c], xmm0',
        0x6F1AB2BD: 'movss xmm0, dword ptr [ecx + 0x20]',
        0x6F1AB2C2: 'mulss xmm0, xmm1',
        0x6F1AB2C6: 'movss dword ptr [ecx + 0x20], xmm0',
        0x6F1AB2CB: 'pop ebp',
        0x6F1AB2CC: 'ret 4',
        0x6F77C1D0: 'push ebp',
        0x6F77C1D1: 'mov ebp, esp',
        0x6F77C1D3: 'push -1',
        0x6F77C1D5: 'push 0x6f934d08',
        0x6F77C1DA: 'mov eax, dword ptr fs:[0]',
        0x6F77C1E0: 'push eax',
        0x6F77C1E1: 'sub esp, 0x58',
        0x6F77C1E4: 'push esi',
        0x6F77C1E5: 'mov eax, dword ptr [0x6fb6a774]',
        0x6F77C1EA: 'xor eax, ebp',
        0x6F77C1EC: 'push eax',
        0x6F77C1ED: 'lea eax, [ebp - 0xc]',
        0x6F77C1F0: 'mov dword ptr fs:[0], eax',
        0x6F77C1F6: 'mov esi, edx',
        0x6F77C1F8: 'test byte ptr [ecx + 0x54], 0x80',
        0x6F77C1FC: 'je 0x6f77c24b',
        0x6F77C1FE: 'mov dword ptr [ebp - 0x18], 0',
        0x6F77C205: 'mov dword ptr [ebp - 0x14], 0',
        0x6F77C20C: 'mov dword ptr [ebp - 0x10], 0',
        0x6F77C213: 'lea eax, [ebp - 0x18]',
        0x6F77C216: 'mov dword ptr [ebp - 4], 0',
        0x6F77C21D: 'push eax',
        0x6F77C21E: 'push dword ptr [ecx + 0x44]',
        0x6F77C221: 'push ecx',
        0x6F77C222: 'lea ecx, [ebp - 0x64]',
        0x6F77C225: 'call 0x6f77bfe0',
        0x6F77C22A: 'lea ecx, [ebp - 0x64]',
        0x6F77C22D: 'mov dword ptr [ebp - 0x1c], esi',
        0x6F77C230: 'call 0x6f77c2f0',
        0x6F77C235: 'mov eax, dword ptr [ebp - 0x10]',
        0x6F77C238: 'test eax, eax',
        0x6F77C23A: 'je 0x6f77c24b',
        0x6F77C23C: 'push 0',
        0x6F77C23E: 'push -2',
        0x6F77C240: 'push 0x6fb7df54',
        0x6F77C245: 'push eax',
        0x6F77C246: 'call 0x6f1205ce',
        0x6F77C24B: 'mov ecx, dword ptr [ebp - 0xc]',
        0x6F77C24E: 'mov dword ptr fs:[0], ecx',
        0x6F77C255: 'pop ecx',
        0x6F77C256: 'pop esi',
        0x6F77C257: 'mov esp, ebp',
        0x6F77C259: 'pop ebp',
        0x6F77C25A: 'ret ',
        0x6F12F7E0: 'mov eax, dword ptr [0x6fbee648]',
        0x6F12F7E5: 'push esi',
        0x6F12F7E6: 'push edi',
        0x6F12F7E7: 'mov edi, ecx',
        0x6F12F7E9: 'mov ecx, edx',
        0x6F12F7EB: 'movdqu xmm0, xmmword ptr [eax]',
        0x6F12F7EF: 'mov esi, dword ptr [edi + 0x9c]',
        0x6F12F7F5: 'movdqu xmmword ptr [eax + 0x30], xmm0',
        0x6F12F7FA: 'movdqu xmm0, xmmword ptr [eax + 0x10]',
        0x6F12F7FF: 'movdqu xmmword ptr [eax + 0x40], xmm0',
        0x6F12F804: 'movdqu xmm0, xmmword ptr [eax + 0x20]',
        0x6F12F809: 'movdqu xmmword ptr [eax + 0x50], xmm0',
        0x6F12F80E: 'add dword ptr [0x6fbee648], 0x30',
        0x6F12F815: 'call 0x6f780120',
        0x6F12F81A: 'mov edx, esi',
        0x6F12F81C: 'mov ecx, edi',
        0x6F12F81E: 'call 0x6f12ec90',
        0x6F12F823: 'sub dword ptr [0x6fbee648], 0x30',
        0x6F12F82A: 'pop edi',
        0x6F12F82B: 'pop esi',
        0x6F12F82C: 'ret ',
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
        0x6F12E9C2: 'lea eax, [ecx + 0x5c]',
        0x6F12E9C5: 'mov ecx, dword ptr [ebp - 0x1c]',
        0x6F12E9C8: 'mov dword ptr [ebp - 0x50], eax',
        0x6F12EA05: 'mov eax, dword ptr [ebp + 8]',
        0x6F12EA08: 'mov dword ptr [ebp - 0x30], eax',
        0x6F12EA0B: 'mov eax, dword ptr [ebp + 0xc]',
        0x6F12EA0E: 'mov dword ptr [ebp - 0x2c], eax',
        0x6F12EA11: 'lea eax, [edx + 0x48]',
        0x6F12EA14: 'mov dword ptr [ebp - 0x28], eax',
        0x6F12EA17: 'call 0x6f12e820',
        0x6F12EA1C: 'mov dword ptr [ebp - 0x24], eax',
        0x6F12EA1F: 'lea edx, [ebp - 0x60]',
        0x6F12EA22: 'mov eax, dword ptr [ebp - 0x10]',
        0x6F12EA25: 'mov ecx, dword ptr [eax + 0x98]',
        0x6F12EA2B: 'call 0x6f77c260',
        0x6F1820FB: 'lea eax, [edi + 0x64]',
        0x6F1820FE: 'push eax',
        0x6F1820FF: 'lea ecx, [ebp - 0x58]',
        0x6F182102: 'call 0x6f137170',
        0x6F182107: 'movq xmm0, qword ptr [edi + 0x88]',
        0x6F18210F: 'lea edx, [ebp - 0x58]',
        0x6F182112: 'mov eax, dword ptr [edi + 0x90]',
        0x6F182118: 'mov ecx, esi',
        0x6F18211C: 'movq qword ptr [ebp - 0x34], xmm0',
        0x6F182121: 'mov dword ptr [ebp - 0x2c], eax',
        0x6F182193: 'mov ecx, dword ptr [edi + 0x20]',
        0x6F182196: 'lea edx, [ebp - 0x58]',
        0x6F182199: 'call 0x6f12f3b0',
        0x6F18233B: 'lea eax, [edi + 0x108]',
        0x6F182341: 'push eax',
        0x6F182342: 'lea ecx, [ebp - 0x58]',
        0x6F182345: 'call 0x6f137170',
        0x6F18234A: 'movq xmm0, qword ptr [edi + 0xc0]',
        0x6F182352: 'lea edx, [ebp - 0x58]',
        0x6F182355: 'mov eax, dword ptr [edi + 0xc8]',
        0x6F18235B: 'mov ecx, esi',
        0x6F18235F: 'movq qword ptr [ebp - 0x34], xmm0',
        0x6F182364: 'mov dword ptr [ebp - 0x2c], eax',
        0x6F182367: 'call 0x6f139ae0',
        0x6F182425: 'mov ecx, dword ptr [edi + 0x20]',
        0x6F182428: 'lea edx, [ebp - 0x58]',
        0x6F18242B: 'call 0x6f12f3b0',
        0x6F18248E: 'mov edx, 7',
        0x6F182493: 'lea eax, [ebp - 0x10]',
        0x6F182499: 'call 0x6f18ea90',
        0x6F1824A1: 'mov edx, 8',
        0x6F1824A9: 'call 0x6f18ea90',
        0x6F1824D7: 'movdqu xmm0, xmmword ptr [ebp - 0x58]',
        0x6F1824E0: 'movdqu xmmword ptr [ebp - 0x88], xmm0',
        0x6F1824EE: 'movdqu xmm0, xmmword ptr [ebp - 0x48]',
        0x6F1824F3: 'movdqu xmmword ptr [ebp - 0x78], xmm0',
        0x6F1824F8: 'movdqu xmm0, xmmword ptr [ebp - 0x38]',
        0x6F1824FD: 'movdqu xmmword ptr [ebp - 0x68], xmm0',
        0x6F182502: 'movss xmm0, dword ptr [edi + 0xe8]',
        0x6F18250A: 'movss dword ptr [ebp - 0x28], xmm0',
        0x6F18250F: 'movss dword ptr [ebp - 0x24], xmm0',
        0x6F182514: 'movss dword ptr [ebp - 0x20], xmm0',
        0x6F182519: 'call 0x6f1ab240',
        0x6F182526: 'lea eax, [ebp - 0x1c]',
        0x6F18252A: 'lea eax, [ebp - 0x10]',
        0x6F18252D: 'push eax',
        0x6F18252E: 'push ecx',
        0x6F182532: 'lea edx, [ebp - 0x88]',
        0x6F182538: 'movss dword ptr [esp], xmm0',
        0x6F18253D: 'call 0x6f12f0a0',
}


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_f(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def closev(x, y, tol=3e-5, atol=3e-5):
    return len(x) == len(y) and all(math.isclose(p, q, rel_tol=tol, abs_tol=atol) for p, q in zip(x, y))


def same_bits(a, b):
    return [fbits(x) for x in a] == [fbits(y) for y in b]


def fmt(v, n=6):
    return "[" + ", ".join(("%." + str(n) + "g") % x for x in v) + "]"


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


def data_refs(m, targets):
    """非可执行节里等于 targets 的 dword 个数（虚表槽／函数指针表）。"""
    cnt = {t: 0 for t in targets}
    pats = {struct.pack("<I", t): t for t in targets}
    for name, va, vsize, raw, rsize in m.secs:
        if name == ".text":
            continue
        blob = m.data[raw:raw + min(vsize, rsize)]
        for pat, t in pats.items():
            i = 0
            while True:
                i = blob.find(pat, i)
                if i < 0:
                    break
                cnt[t] += 1
                i += 1
    return cnt


def rtti_name(m, vt):
    col = m.r32(vt - 4)
    return fb.cstr(m, m.r32(col + 12) + 8) if m.r32(col) == 0 else "?"


def main():
    dll, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    L, asserts = [], []

    def say(line=""):
        L.append(line)
        print(line)

    def A(cond, msg):
        asserts.append(bool(cond))
        say("  [%s] %s" % ("PASS" if cond else "FAIL", msg))
        return cond

    say("# E-0302 第 62 轮：看板参考向量上游实参序跨函数执行对拍＋相机宿主矩阵来源（uc_emu32/unicorn %s；零桥零进程）"
        % uc.unicorn.__version__)
    say("")
    # ================= A =================
    say("A. 目标身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    say("  Game.dll sha256 = %s" % digest)
    A(digest == GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    m.mu.mem_map(0, 0x1000)                       # SEH 序言读 fs:[0]：0 页承接
    names = {slot: (d_, nm) for d_, nm, slot, _ in m.imports}
    sizes = {}

    def realloc(mm, ab):
        old, new_size = mm.r32(ab), mm.r32(ab + 4)
        p = mm.alloc(max(new_size, 1))
        if old:
            n = sizes.get(old, new_size)
            mm.w(p, bytes(mm.mu.mem_read(old, min(n, new_size))))
        sizes[p] = new_size
        return 5, p

    def memset(mm, ab):
        dst, val, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        mm.w(dst, bytes([val & 0xFF]) * n)
        return 0, dst

    m.set_import(names[m.r32(0x6F12062E + 2)], realloc)       # Storm!#405（int 栈扩容）
    m.set_import(names[m.r32(0x6F7716BA + 2)], memset)        # memset 转跳槽（每帧求值体清旗标字节数组）
    W = bbm.BBWorld(m)                              # 节点世界＋矩阵栈（[0x6fbee648]→W.stack）＋看板体入口探针（c_seen）
    node, data = W.node, W.data
    m.w32(node + 0x44, data)
    m.w32(0x6FBC5420, m.alloc(0x100))              # 设备对象（每帧求值体经 [设备+0x38] 取帧号）
    m.call(0x6F1397C0)                              # 3×4 矩阵环初始化
    rnd = random.Random(0x0C02)
    say("")
    # ================= B =================
    say("B. 钉值、调用站、数据引用与常量")
    badp = []
    for a, t in PINS.items():
        ins = next(MD.disasm(bytes(m.mu.mem_read(a, 16)), a), None)
        if ins is None or "%s %s" % (ins.mnemonic, ins.op_str) != t:
            badp.append(a)
    A(not badp, "逐指令断言 %d 条全中（不符=%s）" % (len(PINS), " ".join(hex(a) for a in badp) or "无"))
    sites = scan_sites(m, list(SITES))
    bads = {hex(t): [hex(a) for a in sites[t]] for t in SITES if sites[t] != SITES[t]}
    A(not bads, "调用站（E8/E9 rel32）与预期一致：%s" % ("全中" if not bads else bads))
    refs = data_refs(m, [E["host_ang"], E["sprite_draw_a"], E["sprite_draw_b"]])
    A(refs[E["host_ang"]] == 0 and refs[E["sprite_draw_a"]] == 2 and refs[E["sprite_draw_b"]] == 2
      and m.r32(VT_UBER + 0xC) == E["sprite_draw_b"] and m.r32(VT_UBER2 + 0xC) == E["sprite_draw_b"]
      and m.r32(VT_SPR_A) == E["sprite_draw_a"] and m.r32(VT_SPR_A2) == E["sprite_draw_a"],
      "FUN_6f12f410（两角度成基调宿主）零调用站、零数据引用＝不可达；FUN_6f1820c0／FUN_6f182300 零直呼、各在两张虚表"
      "（%s 槽 3＝FUN_6f182300）" % rtti_name(m, VT_UBER))
    r1 = next(MD.disasm(bytes(m.mu.mem_read(0x6F766888, 4)), 0x6F766888))
    r2 = next(MD.disasm(bytes(m.mu.mem_read(0x6F766892, 4)), 0x6F766892))
    A("%s %s" % (r1.mnemonic, r1.op_str) == "ret " and "%s %s" % (r2.mnemonic, r2.op_str) == "ret "
      and m.rf(0x6F95D544, 1)[0] == 1.5 and m.rf(0x6F950D8C, 1)[0] == 1.0,
      "FUN_6f766840（CSpawn 单例懒建）两处出口皆裸 ret＝cdecl 不清栈 ⇒ 其 3 个实参留给随后的 FUN_6f7637e0（ret 0xc）；尺度常量 1.5f／1.0f")
    say("")
    # ================= 执行台 =================
    CAM = {"eye": (0.0, 0.0, 0.0), "tgt": (0.0, 0.0, 0.0), "swap": False, "log": []}

    def cam_get(mm, ab):
        out = mm.r32(ab)
        tr = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        is_tgt = (tr == 8)
        if CAM["swap"]:
            is_tgt = not is_tgt
        mm.wf(out, *(CAM["tgt"] if is_tgt else CAM["eye"]))
        CAM["log"].append((tr, out))
        return 1, out

    m.add_func_hook(E["cam_get"], cam_get)
    for a, r in STUBS:
        m.add_func_hook(a, (lambda rr: (lambda mm, ab: rr))(r))
    T = {}                                          # 逐站截获

    def site(tag):
        def h(mm):
            esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
            T.setdefault(tag, []).append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX),
                                          [mm.r32(esp + 4 * k) for k in range(1, 4)]))
        return h

    for a, tag in ((E["ctrl"], "ctrl"), (E["cam"], "cam"), (E["cam0"], "cam0"), (E["band_render"], "band"),
                   (E["frame_render"], "frame"), (E["per_frame"], "per_frame"), (E["walk"], "walk")):
        m.add_site_hook(a, site(tag))

    def at_band(mm):                                # FUN_6f12e900 调 FUN_6f77c260 的站点：帧带入栈
        band = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        T.setdefault("band_ptr", []).append((band, mm.r32(band + 0x30), mm.r32(band + 0x34), mm.r32(band)))

    m.add_site_hook(0x6F12EA2B, at_band)
    B = {}                                          # 带渲染路相机遍历体入口截获

    def at_c280(mm):
        top = mm.r32(G_MAT)
        B.setdefault("c280", []).append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), top - W.stack, mm.rf(top, 12)))

    m.add_func_hook(E["band_cam_pass"], lambda mm, ab: (at_c280(mm), (0, 0))[1])

    def reset_trace():
        T.clear()
        CAM["log"].clear()
        W.c_seen.clear()
    # 合成对象
    base = m.alloc(0x200)                           # 基（CModelComplex_ 最小域）
    inst = m.alloc(0x100)                           # 实例
    m.w32(base + 0xC, 0)
    m.w32(base + 0x2C, 0)
    m.w32(base + 0xC4, 4)
    m.w32(base + 0xD0, 16)
    m.w32(base + 0xD4, m.alloc(64))
    for off in (0x20, 0x48, 0xB4, 0xD8, 0xE4, 0xF0):
        m.w32(base + off, m.alloc(0x40))
    m.w32(inst + 0x58, 0)
    m.w32(inst + 0x64, W.pivots)
    spawn = m.alloc(0x40)                           # 带容器：+8 条目数、+0xc 条目数组（首 4 字节跳过，条目 0x3c 步）
    entries = m.alloc(0x3C * 2 + 8)
    entry = entries + 4
    m.w32(spawn + 8, 1)
    m.w32(spawn + 0xC, entries)
    m.w32(entry - 4, base)
    m.w32(entry + 0x30, 0)
    m.add_func_hook(E["spawn_get"], lambda mm, ab: (0, spawn))
    ctrl = m.alloc(0x200)
    content = m.alloc(0x40)
    host = m.alloc(0x40)
    m.w32(ctrl + 0x190, content)
    OUT = {"cams": host}

    def content_of(mm, ab):
        return 0, content

    def cams_of(mm, ab):
        return 1, OUT["cams"]

    m.add_func_hook(0x6F0A3300, content_of)
    m.add_func_hook(0x6F185810, cams_of)
    roots = m.alloc(8)
    m.w32(data + 0xB0, roots)
    m.w32(data + 0xAC, 1)
    rec_at = m.alloc(0x100)
    band_d = m.alloc(0x80)                          # 直调行走器用的合成帧带
    vb_, va_ = m.alloc(16), m.alloc(16)
    m.w32(band_d, W.palette)
    m.w32(band_d + 0x10, W.piv_obj)
    m.w32(band_d + 0x30, vb_)
    m.w32(band_d + 0x34, va_)

    def prep(Root, fb, t, q, s, P0):
        W.make_rec(rec_at, 0, 3, fb, [(0, tuple(t))], [(0, tuple(q))], [(0, tuple(s))], 3, None)
        m.w32(roots, rec_at)
        m.wf(W.pivots, *P0)
        m.wf(entry, *Root)
        m.w32(base + 0x94, 0x10, node, inst)
        W.setup([(0, 1000)], 0, 0, 0x80)
        m.w32(G_MAT, W.stack)
        m.wf(W.stack, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0)

    def direct(eye, tgt, Root):
        """同输入直调行走器（第 59 轮 I 节口径：合成帧带 +0x30＝eye、+0x34＝target）。"""
        m.wf(vb_, *eye)
        m.wf(va_, *tgt)
        W.setup([(0, 1000)], 0, 0, 0x80)
        m.w32(G_MAT, W.stack)
        m.wf(W.stack, *Root)
        W.c_seen.clear()
        m.call(bbm.E_WALK0, args=(band_d,), ecx=W.node, edx=W.data)
        return list(W.c_seen), m.rf(W.palette + 0x90, 12)

    def chain_palette():
        """链上骨调色板第 3 槽（帧带 +0 所指骨块 + 3×0x30）。"""
        if not T.get("band_ptr"):
            return None
        return m.rf(T["band_ptr"][0][3] + 0x90, 12)

    def pointer_chain_ok(eye_out, tgt_out):
        """逐站指针同一：带渲染／帧渲染／每帧求值体的 (eye, target) 实参＝相机读取体的两个出参地址。"""
        if not (len(T.get("band", [])) == 1 and len(T.get("frame", [])) == 1 and len(T.get("per_frame", [])) == 1
                and len(T.get("band_ptr", [])) == 1 and len(T.get("walk", [])) == 1):
            return False
        b, f, p = T["band"][0], T["frame"][0], T["per_frame"][0]
        band, bp30, bp34, _pal = T["band_ptr"][0]
        w = T["walk"][0]
        return (b[2][0] == eye_out and b[2][1] == tgt_out and f[2][1] == eye_out and f[2][2] == tgt_out
                and p[2][0] == eye_out and p[2][1] == tgt_out and bp30 == eye_out and bp34 == tgt_out
                and w[2][0] == band and w[0] == W.node and w[1] == W.data)
    # ================= C =================
    say("C. 非 0 路：FUN_6f2d8110（有 CAMS）→ FUN_6f76f9b0 → FUN_6f7637e0 → FUN_6f12f0a0 → FUN_6f12e900 → FUN_6f77c260 → 行走器 → 看板体入口")
    bad = {"c": 0, "pal": 0, "ptr": 0, "scale": 0}
    samples = []
    n_swap = 0
    for k in range(N_CASES):
        fb = (0x08, 0x10, 0x20, 0x38)[k % 4]
        Root = bbm.rnd_mat(rnd)
        t, q, s = bbm.rnd_vec(rnd, -20, 20), bbm.rnd_quat(rnd), bbm.rnd_s(rnd)
        P0 = bbm.rnd_vec(rnd, -500, 500)
        EYE = bbm.rnd_vec(rnd, -50, 50)
        TGT = [f32(EYE[i] + c) for i, c in enumerate(bbm.rnd_c(rnd))]
        CAM["eye"], CAM["tgt"] = EYE, TGT
        CAM["swap"] = (k % 4 == 3)
        fl2 = (k % 8 >= 4)
        m.w32(entry + 0x34, 2 if fl2 else 0)
        prep(Root, fb, t, q, s, P0)
        reset_trace()
        m.call(E["ctrl"], args=(fbits(1.25), 0x1111, 0x2222), ecx=ctrl)
        eye_out = [o for tr, o in CAM["log"] if tr == 7][0]
        tgt_out = [o for tr, o in CAM["log"] if tr == 8][0]
        src_eye, src_tgt = (TGT, EYE) if CAM["swap"] else (EYE, TGT)
        c = bbm.ref_vec(src_tgt, src_eye)
        if not ([tr for tr, _o in CAM["log"]] == [8, 7] and len(W.c_seen) == 1 and closev(W.c_seen[0], c)):
            bad["c"] += 1
        if CAM["swap"]:
            n_swap += int(not closev(c, bbm.ref_vec(TGT, EYE)))
        if abs(bits_f(T["frame"][0][2][0]) - (1.5 if fl2 else 1.0)) > 1e-9:
            bad["scale"] += 1
        if not pointer_chain_ok(eye_out, tgt_out):
            bad["ptr"] += 1
        chain_pal = chain_palette()
        _dc, d_pal = direct(src_eye, src_tgt, Root)
        if chain_pal is None or not same_bits(chain_pal, d_pal):
            bad["pal"] += 1
        if k < 3:
            samples.append((src_eye, src_tgt, list(W.c_seen[0]) if W.c_seen else None))
    A(bad == {"c": 0, "pal": 0, "ptr": 0, "scale": 0},
      "跨函数：%d 例（旗标 0x08／0x10／0x20／0x38 轮换；每 4 例 1 例两轨对调）：相机读取体调用序恒「#8→#7」；"
      "带渲染／帧渲染／每帧求值体三站的 eye／target 实参＝两出参原指针；帧带 +0x30＝eye、+0x34＝target；行走器实参＝(节点, 数据段, 帧)；"
      "看板体入口实读＝normalize(target−eye)；骨调色板条目与「同输入直调行走器」逐位相同；尺度＝条目旗标 bit1 ? 1.5f : 1.0f；不符=%s"
      % (N_CASES, bad))
    for EYE, TGT, c in samples:
        say("      样例 eye=%s target=%s ⇒ 看板体实读 c=%s" % (fmt(EYE, 4), fmt(TGT, 4), fmt(c, 6)))
    A(n_swap == N_CASES // 4,
      "反向对照：%d 例两轨对调的参考向量＝normalize(eye−target) 且与未对调值不同（眼位／目标次序可区分，非空转）" % (N_CASES // 4))
    say("")
    # ================= D =================
    say("D. 0 路（无 CAMS）：FUN_6f2d8110 以局部向量调 FUN_6f76f960")
    OUT["cams"] = 0
    bad0 = {"c": 0, "ptr": 0, "pal": 0}
    for k in range(N0):
        fb = (0x08, 0x10, 0x20, 0x38)[k % 4]
        Root = bbm.rnd_mat(rnd)
        t, q, s = bbm.rnd_vec(rnd, -20, 20), bbm.rnd_quat(rnd), bbm.rnd_s(rnd)
        P0 = bbm.rnd_vec(rnd, -500, 500)
        CAM["swap"] = False
        m.w32(entry + 0x34, 0)
        prep(Root, fb, t, q, s, P0)
        reset_trace()
        m.call(E["ctrl"], args=(fbits(1.25), 0x1111, 0x2222), ecx=ctrl)
        unit_z, zero_v = T["cam0"][0][0], T["cam0"][0][1]        # FUN_6f76f960 入口 ECX／EDX
        ok = (len(T.get("cam0", [])) == 1 and not CAM["log"] and len(W.c_seen) == 1
              and closev(W.c_seen[0], [0.0, 0.0, -1.0], 0.0, 1e-9) and m.rf(unit_z, 3) == [0.0, 0.0, 1.0]
              and m.rf(zero_v, 3) == [0.0, 0.0, 0.0] and len(T.get("band", [])) == 1
              and T["band"][0][2][0] == unit_z and T["band"][0][2][1] == zero_v)
        bad0["c"] += 0 if ok else 1
        if not pointer_chain_ok(unit_z, zero_v):
            bad0["ptr"] += 1
        chain_pal = chain_palette()
        _dc, d_pal = direct([0.0, 0.0, 1.0], [0.0, 0.0, 0.0], Root)
        if chain_pal is None or not same_bits(chain_pal, d_pal):
            bad0["pal"] += 1
    A(bad0 == {"c": 0, "ptr": 0, "pal": 0},
      "0 路：%d 例：FUN_6f76f960 的 ECX＝&(0,0,1.0f)、EDX＝&(0,0,0) 两局部向量（不是对象指针）⇒ 带渲染见 eye=(0,0,1)、target=(0,0,0)，"
      "看板体实读 c=(0,0,−1)；指针逐站同一；骨调色板＝同输入直调；相机读取体零调用；不符=%s" % (N0, bad0))
    say("")
    # ================= E =================
    say("E. 相机宿主 FUN_6f12f3b0（ECX=基，EDX=12 浮点矩阵）：门〔基+0x98≠0 ∧ 基+0x94 bit4〕、压栈换顶、实参、相机记录环入口所见")
    H = {}

    def at_c1d0(mm):
        top = mm.r32(G_MAT)
        H["c1d0"] = (mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), top - W.stack, mm.rf(top, 12))

    def at_c2f0(mm):
        top = mm.r32(G_MAT)
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        H["c2f0"] = (mm.r32(ecx + 0x48), top - W.stack, mm.rf(top, 12))

    m.add_site_hook(E["cam_ring_entry"], at_c1d0)
    m.add_site_hook(E["cam_ring"], at_c2f0)
    hbase = m.alloc(0x200)
    camtab = m.alloc(0x40)                          # 基+0xfc：相机表对象 {+4 → 计数指针, +8 → 数组指针}
    m.w32(hbase + 0xFC, camtab)
    m.w32(camtab + 4, m.alloc(4))                   # 计数 0
    bad_h = 0
    for k in range(N_HOST):
        M = [f32(rnd.uniform(-9, 9)) for _ in range(12)]
        old = [f32(rnd.uniform(-3, 3)) for _ in range(12)]
        mode = k % 4
        m.w32(hbase + 0x94, 0x10 if mode in (2, 3) else 0, node if mode else 0)
        m.w32(node + 0x54, 0x80 if mode == 3 else 0)
        src = m.alloc(48)
        m.wf(src, *M)
        m.w32(G_MAT, W.stack)
        m.wf(W.stack, *old)
        H.clear()
        m.call(E["host"], ecx=hbase, edx=src)
        if mode in (0, 1):
            ok = not H and m.r32(G_MAT) == W.stack and m.rf(W.stack, 12) == old
        else:
            got = H.get("c1d0")
            ok = (got is not None and got[0] == node and got[1] == hbase + 0xFC and got[2] == 0x30 and got[3] == M
                  and m.r32(G_MAT) == W.stack and m.rf(W.stack, 12) == old)
            if mode == 3:
                g2 = H.get("c2f0")
                ok = ok and g2 is not None and g2[0] == hbase + 0xFC and g2[1] == 0x30 and g2[2] == M
            else:
                ok = ok and "c2f0" not in H
        bad_h += 0 if ok else 1
    m.w32(node + 0x54, 0x80)
    A(bad_h == 0,
      "宿主 %d 例（四门型轮换）：基+0x98==0 或旗标无 bit4 ⇒ 不动矩阵栈、不进相机记录环；两者皆备 ⇒ 压栈（顶=旧顶拷贝）→ FUN_6f780120 换顶为实参矩阵 → "
      "FUN_6f77c1d0(基+0x98, &基+0xfc)：入口时栈顶＝实参矩阵、栈深 +1；动画对象旗标有 0x80 ⇒ 进相机记录环 FUN_6f77c2f0，其所见栈顶仍＝实参矩阵、"
      "带的相机表＝基+0xfc；返回后栈深与旧顶复原" % N_HOST)
    say("")
    # ================= F =================
    say("F. 宿主矩阵的生产体与辅助体")
    buf9 = m.alloc(36)
    out33 = m.alloc(48)
    bad_f = 0
    for _ in range(N_AUX):
        v9 = [f32(rnd.uniform(-5, 5)) for _ in range(9)]
        m.wf(buf9, *v9)
        m.w32(out33, *([0xDEADBEEF] * 12))
        m.call(E["copy33"], args=(buf9,), ecx=out33)
        bad_f += 0 if m.rf(out33, 12) == v9 + [0.0, 0.0, 0.0] else 1
        M12 = [f32(rnd.uniform(-5, 5)) for _ in range(12)]
        s3 = [f32(rnd.uniform(0.25, 4.0)) for _ in range(3)]
        m.wf(buf9, *s3)
        m.wf(out33, *M12)
        m.call(E["row_scale"], args=(buf9,), ecx=out33)
        want = [f32(M12[3 * i + j] * s3[i]) for i in range(3) for j in range(3)] + M12[9:12]
        bad_f += 0 if m.rf(out33, 12) == want else 1
        m.call(E["top_set"], ecx=out33)
        bad_f += 0 if m.rf(m.r32(G_MAT), 12) == m.rf(out33, 12) else 1
    say("  读数：FUN_6f137170＝出〔源前 9 浮点（3×3）＋平移清零〕；FUN_6f1ab240＝三行各乘缩放向量的一个分量（平移行不动）；"
        "FUN_6f780120＝矩阵栈顶整块 ← *ECX（%d 例）" % N_AUX)
    A(bad_f == 0, "三辅助体执行读数＝上式（不符=%d）" % bad_f)
    say("  生产体（钉值级，未执行）：精灵模型绘制 FUN_6f1820c0／FUN_6f182300 先 FUN_6f137170(&栈矩阵, &精灵+0x64／&精灵+0x108)"
        "（拷 3×3、清平移），再以精灵位置（+0x88／+0xc0，三浮点）填平移行 ⇒ FUN_6f12f3b0(ECX=[精灵+0x20] 模型, EDX=&栈矩阵)；"
        "Uber（FUN_6f182300）随后把同一矩阵拷到 [ebp-0x88]、按 [精灵+0xe8]³ 逐行缩放后作带基传给 FUN_6f12f0a0；"
        "带渲染路（FUN_6f7637e0）的相机宿主另为一体（G 节）")
    say("")
    # ================= G =================
    say("G. 带渲染路的相机宿主 FUN_6f12f7e0（ECX=基，EDX=条目）：压栈、栈顶←条目基、FUN_6f12ec90 → FUN_6f77c280(动画对象, 实例+0x5c)")
    bad_b = 0
    for k in range(N_HOST // 2):
        BASIS = [f32(rnd.uniform(-9, 9)) for _ in range(12)]
        old = [f32(rnd.uniform(-3, 3)) for _ in range(12)]
        mode = k % 2
        m.w32(base + 0x94, 0x10, node if mode else 0, inst)
        m.wf(entry, *BASIS)
        m.w32(G_MAT, W.stack)
        m.wf(W.stack, *old)
        B.clear()
        m.call(E["post_render"], ecx=base, edx=entry)
        if mode == 0:
            ok = not B.get("c280") and m.r32(G_MAT) == W.stack and m.rf(W.stack, 12) == old
        else:
            got = B.get("c280", [None])[0]
            ok = (got is not None and len(B["c280"]) == 1 and got[0] == node and got[1] == inst + 0x5C and got[2] == 0x30
                  and got[3] == BASIS and m.r32(G_MAT) == W.stack and m.rf(W.stack, 12) == old)
        bad_b += 0 if ok else 1
    m.w32(base + 0x94, 0x10, node, inst)
    A(bad_b == 0,
      "带渲染路：%d 例：FUN_6f12f7e0 恒压栈并把栈顶换成条目 +0 的 3×4 基；基+0x98≠0 时 FUN_6f12ec90 以 (动画对象, 实例+0x5c) 调相机遍历体 FUN_6f77c280，"
      "其入口所见栈顶＝条目基、栈深 +1（FUN_6f77c280 以替身截获实参；其内的逐相机体 FUN_6f77cdd0 读同一栈顶＝钉值级）；返回后栈复原" % (N_HOST // 2))
    say("")
    say("  读法：C／D 两节的相机读取体 FUN_6f18ea90 与 CAMS 判定 FUN_6f185810 以替身承载（已知向量／已知分支），其余全链为真实字节；"
        "E 节的相机记录环在相机表计数为 0 的合成对象上跑通入口与出栈")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    print(tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    if out_path and all(asserts):
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
