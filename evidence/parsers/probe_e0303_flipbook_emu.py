# probe_e0303_flipbook_emu.py -- E-0303 契约 10（KMTF 层纹理翻页轨）消费链「真实字节执行」对拍
#   （v1，2026-11-27 菜单台账第 61 轮取证窗 L2 续班）
#   承接：e0303.md 第 56 轮事实⑯（KMTF＝层纹理号键轨，读体 FUN_6f826ed0→层+0xc）、第 59 轮事实㉕与
#   落码契约第 10 条「KMTF 纹理号轨——消费侧未证（阻塞）」。本件用 uc_emu32 执行 Game.dll 真实字节，闭合整条消费链：
#     C. 启用门：预计数体 FUN_6f775c90（总层数／KMTA 层数／含 KMTF 旗）→ 有无动画判定 FUN_6f776660（edx 透传）
#        → 工厂实参 3＝「含 KMTF ? 总层数 : 0」→ 动画对象 +0xc8（指令钉值）；
#     D. 层遍历 FUN_6f776790 执行：+0xc8>0 支逐层追加「翻页轨记录」（CAnimFlipbookObj，0x1c 步）并以
#        FUN_6f780a70 构造（键数组重排／键数／步长 8／全局号；线型字段恒置 0；非全局轨建逐序列域）；+0xc8==0 支不追加；
#     D2. 记录构造族对全局轨的键时刻归零：标量记录构造体 FUN_6f780270 真实执行＋标量采样体 FUN_6f77a940（九个构造体同式钉值）；
#     E. 采样器 FUN_6f77c700→FUN_6f77d290（→定位 FUN_6f789eb0／单键 FUN_6f77d330／双键 FUN_6f77cf60）对拍两套模型：
#        模型一＝定位缓存感知的逐指令转写；模型二＝第 57 轮无状态规则（pe.model）。协议＝引擎不变量（切序列经置序列体
#        ⇒ 首遍旗清；全局钟已对时长取模），两模型均须全等；
#     E2. 置序列体 FUN_6f77b8e0 执行：写序列号、置 0x40、清已求值旗 bit0 与 bit1、全局钟数组复位；
#     E3. 反例（语料外合成）：绕过置序列体直接改序列号且旗不清 ⇒ 非全局轨沿用旧域槽、读到旧域键；
#     F. 记录环 FUN_6f77c360：出参块 [0, 记录数) 逐条先置 −1 再采样；其余槽不动；
#     G. 整数插值体 FUN_6f789b80／9aa0／99f0＝`ret 0x10` 空桩；记录线型字段注入 1..3（语料外合成）⇒ 采样不写；
#     H. 装载期逐层建组记录 FUN_6f13ca00（组记录贴图＝节点纹理表[层静态纹理号]）＋逐帧换贴图体 FUN_6f12ede0
#        （槽值≠−1 且与当前贴图对象不同 ⇒ Release 旧、AddRef 新、+0x10←贴图对象+0xc）对拍；
#     I. 临时块：槽位数 FUN_6f12e8b0＝Σ批内组记录数；全局 int 栈 FUN_6f12e7b0／FUN_6f12e820；预填 −1 FUN_6f12e890；
#     J. 端到端：单序列内逐帧「int 栈取块→预填 −1→记录环→换贴图体」，层的有效贴图＝采样写入值（不写沿留上一帧）；
#     K. 语料：MainMenu3D_exp 层 13 的翻页轨在 SEQS[0]（Stand）各时刻的引擎采样纹理号（验收向量）；
#     K2. 语料普查：菜单 8 模型全部全局序列轨的首键时刻（D2 归零规则的波及面）；
#     K3. 波及面：翻页层被哪些几何集使用（几何集材质索引、GEOA 可见度、TEXS 名）。
#   执行台补充：SEH 序言函数读 fs:[0]——unicorn 的 FS 基址为 0，本件映射 0 页承接帧链读写（内容无语义）；
#   Storm!#405（SMemReAlloc，5 实参）以替身承载（全局 int 栈的动态数组扩容）。
#   确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0303_flipbook_emu.py <Game.dll> <安装根目录> <输出摘要.txt>
import contextlib
import hashlib
import importlib.util
import io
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


pe = _load("probe_e0302_sampler_emu")
uc = pe.uc
K = _load("probe_e0302_keyrange_corpus")
KM = _load("probe_e0303_kmta_emu")
GSEQ_NONE = pe.GSEQ_NONE
E = {
    "count": 0x6F775C90, "hasanim": 0x6F776660, "walk": 0x6F776790, "app_fb": 0x6F785DB0, "wrap": 0x6F786020,
    "ctor": 0x6F780A70, "alloc_fb": 0x6F7874F0, "alloc_st_fb": 0x6F7875E0, "ring": 0x6F77C360, "one": 0x6F77C700,
    "samp": 0x6F77D290, "interp": 0x6F77CF60, "single": 0x6F77D330, "locate": 0x6F789EB0, "slots": 0x6F12E8B0,
    "arena_alloc": 0x6F12E7B0, "arena_ptr": 0x6F12E820, "arena_fill": 0x6F12E890, "create": 0x6F13CA00,
    "swap": 0x6F12EDE0, "setseq": 0x6F77B8E0,
}
N1 = 1200
N_SWAP = 600
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True
RET = 0x6F04F1E2        # 映像内单条 ret（FUN_6f04f1e0 的 ret；作析构桩）
ARENA_TOP = 0x6FBC6B7C   # 全局 int 栈顶（动态数组对象 0x6fbc6b68 的 +0x14）
BAND = (0x6F770000, 0x6F78B000)     # 动画带
PINS = {
        0x6F77CD41: 'mov edx, dword ptr [esi + 0x3c]',
        0x6F77CD44: 'lea ecx, [esp + 0x28]',
        0x6F77CD48: 'call 0x6f77c360',
        0x6F77C366: 'mov eax, dword ptr [ecx]',
        0x6F77C36A: 'mov esi, dword ptr [ecx + 4]',
        0x6F77C370: 'mov ecx, dword ptr [eax + 0xc4]',
        0x6F77C377: 'cmp dword ptr [esi + 0x94], 0',
        0x6F77C380: 'mov ebx, dword ptr [esi + 0x90]',
        0x6F77C39B: 'call 0x6f77c700',
        0x6F77C3A3: 'add edi, 4',
        0x6F77C3AD: 'add ebx, 0x1c',
        0x6F77C3B0: 'add ecx, 0x10',
        0x6F77C3B9: 'cmp edx, dword ptr [eax + 0x94]',
        0x6F77C703: 'mov eax, dword ptr [ebp + 0xc]',
        0x6F77C706: 'push eax',
        0x6F77C707: 'mov dword ptr [ebp + 0xc], 0',
        0x6F77C70E: 'mov dword ptr [eax], 0xffffffff',
        0x6F77C714: 'lea eax, [ebp + 0xc]',
        0x6F77C717: 'push eax',
        0x6F77C718: 'push dword ptr [ebp + 8]',
        0x6F77C71B: 'push ecx',
        0x6F77C71E: 'call 0x6f77d290',
        0x6F77D296: 'cmp dword ptr [esi + 4], 0',
        0x6F77D2AD: 'call 0x6f789eb0',
        0x6F77D2B2: 'cmp eax, 1',
        0x6F77D2B5: 'ja 0x6f77d2f4',
        0x6F77D2B7: 'mov ecx, dword ptr [edi]',
        0x6F77D2B9: 'test byte ptr [ecx + 0x54], 1',
        0x6F77D2C8: 'test eax, eax',
        0x6F77D2CA: 'jne 0x6f77d2e2',
        0x6F77D2CC: 'mov eax, dword ptr [ebp + 0x10]',
        0x6F77D2D2: 'mov ecx, dword ptr [eax]',
        0x6F77D2D7: 'mov dword ptr [eax], ecx',
        0x6F77D2E2: 'push dword ptr [ebp + 0x14]',
        0x6F77D2E8: 'call 0x6f77d330',
        0x6F77D2F4: 'mov eax, dword ptr [edi]',
        0x6F77D2F9: 'movzx eax, byte ptr [eax + 0x58]',
        0x6F77D2FD: 'imul ecx, eax, 0x8c',
        0x6F77D303: 'mov eax, dword ptr [edi + 4]',
        0x6F77D306: 'add ecx, dword ptr [eax + 0x18]',
        0x6F77D309: 'mov eax, dword ptr [ecx + 4]',
        0x6F77D30C: 'sub eax, dword ptr [ecx]',
        0x6F77D312: 'call 0x6f77cf60',
        0x6F77D319: 'mov eax, 1',
        0x6F77CF6D: 'call 0x6f789940',
        0x6F77CF79: 'call 0x6f789940',
        0x6F77CF87: 'call 0x6f78a1b0',
        0x6F77CF8C: 'test eax, eax',
        0x6F77CF8E: 'je 0x6f77cfb4',
        0x6F77CF9A: 'cvtdq2ps xmm0, xmm0',
        0x6F77CF9D: 'movd xmm1, dword ptr [edx + 8]',
        0x6F77CFA5: 'divss xmm1, xmm0',
        0x6F77CFA9: 'cmp ecx, 3',
        0x6F77CFAC: 'ja 0x6f77d04b',
        0x6F77CFB2: 'jmp 0x6f77cfb9',
        0x6F77CFB6: 'xorps xmm1, xmm1',
        0x6F77CFB9: 'jmp dword ptr [ecx*4 + 0x6f77d054]',
        0x6F77CFC3: 'call 0x6f77fae0',
        0x6F77CFCB: 'mov ecx, dword ptr [eax + 4]',
        0x6F77CFD1: 'mov dword ptr [eax], ecx',
        0x6F77CFE3: 'call 0x6f77fae0',
        0x6F77CFEC: 'call 0x6f77fae0',
        0x6F77CFF4: 'call 0x6f789b80',
        0x6F77D00C: 'call 0x6f77fb10',
        0x6F77D015: 'call 0x6f77fb10',
        0x6F77D01D: 'call 0x6f789aa0',
        0x6F77D035: 'call 0x6f77fb10',
        0x6F77D03E: 'call 0x6f77fb10',
        0x6F77D046: 'call 0x6f7899f0',
        0x6F77D333: 'mov eax, dword ptr [ebp + 8]',
        0x6F77D336: 'push dword ptr [eax]',
        0x6F77D338: 'call 0x6f789940',
        0x6F77D33D: 'mov ecx, dword ptr [eax + 4]',
        0x6F77D343: 'mov dword ptr [eax], ecx',
        0x6F77FAE3: 'mov eax, dword ptr [ebp + 8]',
        0x6F77FAE6: 'pop ebp',
        0x6F77FB13: 'mov eax, dword ptr [ebp + 8]',
        0x6F77FB16: 'pop ebp',
        0x6F789943: 'mov eax, dword ptr [ecx + 8]',
        0x6F789946: 'imul eax, dword ptr [ebp + 8]',
        0x6F78994A: 'add eax, dword ptr [ecx]',
        0x6F78994C: 'pop ebp',
        0x6F78A1B9: 'mov eax, dword ptr [eax]',
        0x6F78A1BB: 'sub eax, dword ptr [ecx]',
        0x6F78A1BF: 'add eax, dword ptr [ebp + 0x10]',
        0x6F78A1C2: 'pop ebp',
        0x6F780A7D: 'cmp dword ptr [edi + 4], 0',
        0x6F780A81: 'je 0x6f780ae9',
        0x6F780A83: 'cmp dword ptr [eax + 0x1c], 0',
        0x6F780A87: 'je 0x6f780ae9',
        0x6F780A89: 'mov eax, dword ptr [edi + 0x14]',
        0x6F780A94: 'mov dword ptr [ebx + 0x14], eax',
        0x6F780A97: 'cmp eax, -1',
        0x6F780A9A: 'je 0x6f780aa3',
        0x6F780A9C: 'mov eax, dword ptr [esi]',
        0x6F780AA3: 'mov dword ptr [ebp + 8], 0',
        0x6F780AAA: 'mov dword ptr [ebx + 0x18], 0',
        0x6F780AB3: 'push dword ptr [edi + 4]',
        0x6F780AB6: 'call 0x6f788bf0',
        0x6F780AC2: 'lea eax, [esi + 4]',
        0x6F780AC5: 'mov ecx, ebx',
        0x6F780ACA: 'sub eax, dword ptr [ebp + 8]',
        0x6F780ACE: 'call 0x6f784e70',
        0x6F780AD3: 'lea esi, [esi + 8]',
        0x6F780ADE: 'add eax, 0x18',
        0x6F780AE2: 'call 0x6f78a090',
        0x6F781B00: 'mov dword ptr [ecx], 0',
        0x6F781B08: 'mov dword ptr [ecx + 4], 0',
        0x6F781B0F: 'mov dword ptr [ecx + 0xc], 0',
        0x6F781B16: 'mov dword ptr [ecx + 0x10], 0',
        0x6F781B1D: 'mov dword ptr [ecx + 0x14], 0xffffffff',
        0x6F781B24: 'mov dword ptr [ecx + 0x18], 1',
        0x6F785DB3: 'mov ecx, dword ptr [esi + 0x94]',
        0x6F785DB9: 'mov eax, dword ptr [esi + 0x90]',
        0x6F785DBF: 'lea edx, [ecx*8]',
        0x6F785DC8: 'inc ecx',
        0x6F785DC9: 'mov dword ptr [esi + 0x94], ecx',
        0x6F785DD0: 'lea eax, [eax + edx*4]',
        0x6F786023: 'push dword ptr [ebp + 8]',
        0x6F786026: 'push dword ptr [ebp + 0xc]',
        0x6F786029: 'call 0x6f780a70',
        0x6F7767AE: 'cmp dword ptr [eax + 0xc8], esi',
        0x6F7767B4: 'jbe 0x6f77682b',
        0x6F7767DE: 'call 0x6f785260',
        0x6F7767EA: 'call 0x6f785db0',
        0x6F7767EF: 'lea ecx, [edi + 0xc]',
        0x6F7767F9: 'call 0x6f786020',
        0x6F77684C: 'call 0x6f785260',
        0x6F775C9E: 'mov dword ptr [ebx], 0',
        0x6F775CA4: 'mov dword ptr [esi], 0',
        0x6F775CAA: 'mov dword ptr [edi], 0',
        0x6F775CD0: 'add eax, 0x10',
        0x6F775CD3: 'inc dword ptr [edi]',
        0x6F775CD6: 'cmp dword ptr [eax + 0x20], 0',
        0x6F775CDC: 'inc dword ptr [esi]',
        0x6F775CDE: 'cmp dword ptr [eax], 0',
        0x6F775CE3: 'mov dword ptr [ebx], 1',
        0x6F774C3B: 'lea eax, [ebp - 0x34]',
        0x6F774C41: 'lea eax, [ebp - 0x38]',
        0x6F774C45: 'lea edx, [ebp - 0x30]',
        0x6F774C48: 'call 0x6f775c90',
        0x6F774C76: 'mov edi, dword ptr [ebp - 0x38]',
        0x6F774C79: 'mov edx, dword ptr [ebp - 0x30]',
        0x6F774CC8: 'test edx, edx',
        0x6F774CD0: 'cmovne eax, dword ptr [ebp - 0x34]',
        0x6F774CD4: 'push eax',
        0x6F774CD5: 'push edi',
        0x6F774CD6: 'push dword ptr [esi + 0x4548]',
        0x6F774CDC: 'call 0x6f7855c0',
        0x6F776677: 'test edx, edx',
        0x6F776679: 'jne 0x6f7766a4',
        0x6F7766A4: 'mov eax, 1',
        0x6F7766A9: 'pop ebp',
        0x6F7856F2: 'push dword ptr [ebp + 0xc]',
        0x6F7856F5: 'lea ecx, [esi + 0x88]',
        0x6F7856FB: 'call 0x6f787a40',
        0x6F785700: 'push dword ptr [ebp + 0x10]',
        0x6F785703: 'lea ecx, [esi + 0x90]',
        0x6F785709: 'call 0x6f7874f0',
        0x6F78581B: 'call 0x6f786f20',
        0x6F785820: 'mov eax, dword ptr [ebp + 8]',
        0x6F785823: 'lea ecx, [ebx + 0xbc]',
        0x6F785829: 'push dword ptr [ebp + 0xc]',
        0x6F78582C: 'mov dword ptr [ebx + 0xb0], eax',
        0x6F785832: 'call 0x6f787820',
        0x6F785837: 'mov eax, dword ptr [ebp + 0xc]',
        0x6F78583A: 'lea ecx, [ebx + 0xc4]',
        0x6F785840: 'push dword ptr [ebp + 0x10]',
        0x6F785843: 'mov dword ptr [ebx + 0xc0], eax',
        0x6F785849: 'call 0x6f7875e0',
        0x6F785854: 'mov eax, dword ptr [ebp + 0x10]',
        0x6F785857: 'mov dword ptr [ebx + 0xc8], eax',
        0x6F78760F: 'mov edx, 0x10',
        0x6F78761F: 'push 0x6fbb50fc',
        0x6F787626: 'push ecx',
        0x6F787641: 'mov dword ptr [ecx - 8], 0',
        0x6F787648: 'mov dword ptr [ecx - 4], 0',
        0x6F787652: 'mov dword ptr [ecx - 0x10], 0',
        0x6F787659: 'mov byte ptr [ecx - 0xc], 0',
        0x6F78784F: 'mov edx, 0x10',
        0x6F78785F: 'push 0x6fbb50dc',
        0x6F787866: 'push ecx',
        0x6F787881: 'mov dword ptr [ecx - 8], 0',
        0x6F787888: 'mov dword ptr [ecx - 4], 0',
        0x6F787892: 'mov dword ptr [ecx - 0x10], 0',
        0x6F787899: 'mov byte ptr [ecx - 0xc], 0',
        0x6F787563: 'mov dword ptr [ebp + 8], 0x6fbb4f80',
        0x6F78756C: 'mov edx, 0x1c',
        0x6F787583: 'push 0x6fbb4f80',
        0x6F787590: 'call 0x6f120628',
        0x6F7875A3: 'push 0x6f7838a0',
        0x6F7875A8: 'push 0x6f781b00',
        0x6F7875B3: 'push 0x1c',
        0x6F7875B5: 'push ebx',
        0x6F7875B6: 'call 0x6f771ab4',
        0x6F12EDE6: 'cmp dword ptr [ebp + 8], 0',
        0x6F12EDEB: 'mov edi, edx',
        0x6F12EE08: 'mov eax, dword ptr [eax]',
        0x6F12EE0A: 'mov ebx, dword ptr [eax + 0xc]',
        0x6F12EE0D: 'mov esi, dword ptr [eax + 0x10]',
        0x6F12EE14: 'add esi, 0x1c',
        0x6F12EE17: 'mov edx, dword ptr [edi]',
        0x6F12EE1A: 'cmp edx, -1',
        0x6F12EE1D: 'je 0x6f12ee5a',
        0x6F12EE1F: 'mov eax, dword ptr [ecx + 0x40]',
        0x6F12EE22: 'mov ecx, dword ptr [esi]',
        0x6F12EE24: 'mov edx, dword ptr [eax + edx*4]',
        0x6F12EE27: 'call 0x6f04f220',
        0x6F12EE2C: 'test eax, eax',
        0x6F12EE2E: 'jne 0x6f12ee57',
        0x6F12EE30: 'mov ecx, dword ptr [esi]',
        0x6F12EE32: 'test ecx, ecx',
        0x6F12EE36: 'call 0x6f04f1a0',
        0x6F12EE3B: 'mov eax, dword ptr [ebp - 4]',
        0x6F12EE3E: 'mov ecx, dword ptr [edi]',
        0x6F12EE40: 'mov eax, dword ptr [eax + 0x40]',
        0x6F12EE43: 'mov ecx, dword ptr [eax + ecx*4]',
        0x6F12EE46: 'call 0x6f04f200',
        0x6F12EE4B: 'mov ecx, eax',
        0x6F12EE4D: 'mov dword ptr [esi], eax',
        0x6F12EE4F: 'call 0x6f197840',
        0x6F12EE54: 'mov dword ptr [esi - 0xc], eax',
        0x6F12EE57: 'mov ecx, dword ptr [ebp - 4]',
        0x6F12EE5A: 'add edi, 4',
        0x6F12EE5D: 'add esi, 0x24',
        0x6F12EE7F: 'ret 4',
        0x6F04F220: 'xor eax, eax',
        0x6F04F222: 'cmp ecx, edx',
        0x6F04F224: 'sete al',
        0x6F04F1E0: 'mov eax, ecx',
        0x6F04F1E2: 'ret ',
        0x6F04F200: 'test ecx, ecx',
        0x6F04F202: 'jne 0x6f04f207',
        0x6F04F204: 'xor eax, eax',
        0x6F04F207: 'call 0x6f04f1e0',
        0x6F04F20C: 'inc dword ptr [eax + 4]',
        0x6F04F20F: 'ret ',
        0x6F04F1A0: 'call 0x6f04f1e0',
        0x6F04F1A5: 'dec dword ptr [eax + 4]',
        0x6F04F1A8: 'jne 0x6f04f1b1',
        0x6F04F1AA: 'mov edx, dword ptr [eax]',
        0x6F04F1AC: 'mov ecx, eax',
        0x6F04F1AE: 'jmp dword ptr [edx + 4]',
        0x6F197840: 'mov eax, dword ptr [ecx + 0xc]',
        0x6F197843: 'ret ',
        0x6F12E961: 'call 0x6f12e8b0',
        0x6F12E96A: 'call 0x6f12e7b0',
        0x6F12E96F: 'mov esi, eax',
        0x6F12E971: 'push ebx',
        0x6F12E972: 'mov ecx, esi',
        0x6F12E974: 'call 0x6f12e820',
        0x6F12E97E: 'call 0x6f12e890',
        0x6F12EA17: 'call 0x6f12e820',
        0x6F12EA1C: 'mov dword ptr [ebp - 0x24], eax',
        0x6F12EA1F: 'lea edx, [ebp - 0x60]',
        0x6F12EA22: 'mov eax, dword ptr [ebp - 0x10]',
        0x6F12EA25: 'mov ecx, dword ptr [eax + 0x98]',
        0x6F12EA2B: 'call 0x6f77c260',
        0x6F12EA58: 'call 0x6f12ede0',
        0x6F12E7B7: 'mov eax, dword ptr [0x6fbc6b7c]',
        0x6F12E7BD: 'lea esi, [eax + ecx]',
        0x6F12E7C0: 'cmp dword ptr [0x6fbc6b6c], esi',
        0x6F12E80B: 'mov dword ptr [0x6fbc6b6c], esi',
        0x6F12E811: 'mov dword ptr [0x6fbc6b7c], esi',
        0x6F12E818: 'ret ',
        0x6F12E820: 'cmp dword ptr [0x6fbc6b6c], 0',
        0x6F12E827: 'jne 0x6f12e82c',
        0x6F12E829: 'xor eax, eax',
        0x6F12E82B: 'ret ',
        0x6F12E82C: 'mov eax, dword ptr [0x6fbc6b70]',
        0x6F12E831: 'lea eax, [eax + ecx*4]',
        0x6F12E834: 'ret ',
        0x6F12E893: 'mov ecx, dword ptr [ebp + 8]',
        0x6F12E896: 'test ecx, ecx',
        0x6F12E898: 'je 0x6f12e8a3',
        0x6F12E89B: 'or eax, 0xffffffff',
        0x6F12E89E: 'mov edi, edx',
        0x6F12E8A0: 'rep stosd dword ptr es:[edi], eax',
        0x6F12E8A4: 'ret 4',
        0x6F12E8B5: 'mov ebx, dword ptr [ecx + 0x2c]',
        0x6F12E8BA: 'mov ecx, dword ptr [ecx + 0x30]',
        0x6F12E8D6: 'mov eax, dword ptr [ecx]',
        0x6F12E8D8: 'add esi, dword ptr [eax + 0xc]',
        0x6F12E8FE: 'ret ',
        0x6F13CAA6: 'push dword ptr [esi + 4]',
        0x6F13CAA9: 'call 0x6f136970',
        0x6F13CAAE: 'push dword ptr [esi + 4]',
        0x6F13CAB1: 'lea ecx, [edi + 8]',
        0x6F13CAB4: 'call 0x6f136aa0',
        0x6F13CAD7: 'mov eax, dword ptr [edi + 8]',
        0x6F13CADA: 'lea edx, [eax*4]',
        0x6F13CAE4: 'mov eax, dword ptr [eax + 8]',
        0x6F13CAE7: 'mov eax, dword ptr [edx + eax]',
        0x6F13CAEA: 'mov dword ptr [ebx + 4], eax',
        0x6F13CAED: 'mov eax, dword ptr [edi + 0x24]',
        0x6F13CAF0: 'mov dword ptr [ebx + 0xc], eax',
        0x6F13CAF3: 'mov eax, dword ptr [edi]',
        0x6F13CAF5: 'cmp eax, 6',
        0x6F13CB2B: 'mov eax, dword ptr [ecx]',
        0x6F13CB2D: 'mov dword ptr [ebx + 0x1c], eax',
        0x6F13CB30: 'inc dword ptr [ecx]',
        0x6F13CB32: 'test byte ptr [edi + 4], 2',
        0x6F13CB3D: 'mov eax, dword ptr [edi + 0x28]',
        0x6F13CB42: 'mov dword ptr [ebx + 0x14], eax',
        0x6F13CB45: 'call 0x6f13c270',
        0x6F13CB4A: 'mov dword ptr [ebx + 0x24], eax',
        0x6F13CB4D: 'call 0x6f13c1b0',
        0x6F13CB52: 'mov dword ptr [ebx + 0x20], eax',
        0x6F13CB55: 'mov eax, dword ptr [ebp - 0x10]',
        0x6F13CB58: 'mov ecx, dword ptr [eax + 8]',
        0x6F13CB5B: 'mov ecx, dword ptr [ecx + edx]',
        0x6F13CB5E: 'call 0x6f04f200',
        0x6F13CB63: 'mov dword ptr [esi + 0x1c], eax',
        0x6F13CB66: 'mov ecx, dword ptr [ebx]',
        0x6F13CB68: 'mov dword ptr [esi + 0x18], ecx',
        0x6F13CB6D: 'mov dword ptr [esi + 8], 1',
        0x6F13CB74: 'call 0x6f197840',
        0x6F13CB79: 'mov dword ptr [esi + 0x10], eax',
        0x6F13CBC8: 'add edi, 0x48',
        0x6F13CBCD: 'add ebx, 0x2c',
        0x6F13CBF3: 'mov dword ptr [ecx + 0x38], eax',
        0x6F13CBF6: 'call 0x6f04f1c0',
        0x6F13CC01: 'ret 8',
        0x6F0046E0: 'push 0x200',
        0x6F0046E5: 'push 0x3c',
        0x6F0046E7: 'mov ecx, 0x6fbc6a64',
        0x6F0046EC: 'call 0x6f04d0a0',
        0x6F004700: 'push 0x200',
        0x6F004705: 'push 0x40',
        0x6F004707: 'mov ecx, 0x6fbc6a50',
        0x6F00470C: 'call 0x6f04d0a0',
        0x6F789EB9: 'mov edx, dword ptr [edi + 0x14]',
        0x6F789EBC: 'cmp edx, -1',
        0x6F789EBF: 'je 0x6f789ef8',
        0x6F789EC1: 'cmp dword ptr [edi + 4], 0',
        0x6F789EC5: 'jne 0x6f789ed0',
        0x6F789EDC: 'push dword ptr [eax + edx*4]',
        0x6F789EE3: 'mov eax, dword ptr [eax + 0x5c]',
        0x6F789EE6: 'push dword ptr [eax + edx*4]',
        0x6F789EE9: 'call 0x6f789960',
        0x6F789EEE: 'mov eax, dword ptr [edi + 4]',
        0x6F789EF5: 'ret 8',
        0x6F789F02: 'movzx ebx, byte ptr [esi + 0x58]',
        0x6F789F12: 'test eax, eax',
        0x6F789F14: 'jne 0x6f789f1f',
        0x6F789F49: 'mov eax, dword ptr [esi + 0x54]',
        0x6F789F4F: 'not eax',
        0x6F789F51: 'test al, 1',
        0x6F789F53: 'je 0x6f789f73',
        0x6F789F58: 'mov edx, dword ptr [edx]',
        0x6F789F5A: 'mov dword ptr [esi], edx',
        0x6F789F69: 'cmp edx, eax',
        0x6F789F70: 'mov dword ptr [esi + 4], ecx',
        0x6F789F7B: 'call 0x6f789830',
        0x6F789F83: 'mov dword ptr [esi], eax',
        0x6F789F95: 'mov dword ptr [esi + 8], ecx',
        0x6F789F98: 'cmp edx, 1',
        0x6F789F9F: 'mov dword ptr [esi + 4], eax',
        0x6F789FB2: 'cmp ecx, dword ptr [eax + ebx*8]',
        0x6F789FBD: 'cmp dword ptr [eax], edx',
        0x6F789FC2: 'jle 0x6f789fd5',
        0x6F789FCB: 'call 0x6f789830',
        0x6F789FD3: 'mov dword ptr [esi], eax',
        0x6F789FEB: 'mov dword ptr [esi + 4], ecx',
        0x6F789847: 'cmp eax, 1',
        0x6F78984A: 'jne 0x6f789856',
        0x6F78984C: 'mov eax, dword ptr [esi]',
        0x6F789863: 'cmp ecx, dword ptr [eax]',
        0x6F789867: 'mov dword ptr [ebp + 8], eax',
        0x6F78986A: 'jge 0x6f789870',
        0x6F78986C: 'mov edi, eax',
        0x6F789870: 'dec eax',
        0x6F789871: 'add eax, dword ptr [esi + 4]',
        0x6F789876: 'jae 0x6f7898af',
        0x6F789888: 'jl 0x6f7898ad',
        0x6F789896: 'cmp esi, ecx',
        0x6F789898: 'je 0x6f7898ad',
        0x6F7898A6: 'cmp ecx, dword ptr [eax]',
        0x6F7898AB: 'jge 0x6f789894',
        0x6F7898AD: 'mov eax, edi',
        0x6F7898CA: 'cmp esi, 1',
        0x6F7898E4: 'cmp ecx, dword ptr [eax]',
        0x6F7898E6: 'jge 0x6f7898ec',
        0x6F7898E8: 'xor edi, edi',
        0x6F7898F1: 'jae 0x6f78992b',
        0x6F7898FE: 'mov ecx, dword ptr [ebp + 0xc]',
        0x6F789903: 'jl 0x6f789929',
        0x6F789927: 'jge 0x6f789910',
        0x6F789929: 'mov eax, edi',
        0x6F789971: 'call 0x6f7898c0',
        0x6F78997C: 'mov dword ptr [esi], eax',
        0x6F789983: 'cmp dword ptr [ebx + 4], 1',
        0x6F7899A3: 'test eax, eax',
        0x6F7899A5: 'jne 0x6f7899bb',
        0x6F7899A7: 'cmp dword ptr [ecx], edi',
        0x6F7899A9: 'jle 0x6f7899bb',
        0x6F7899AB: 'push dword ptr [ebp + 0xc]',
        0x6F7899B0: 'push eax',
        0x6F7899B1: 'call 0x6f7898c0',
        0x6F7899B9: 'mov dword ptr [esi], eax',
        0x6F7899BB: 'sub edi, dword ptr [ecx]',
        0x6F7899BF: 'mov dword ptr [esi + 8], edi',
        0x6F7781C3: 'call 0x6f154930',
        0x6F7781C8: 'and dword ptr [esi + 0x54], 0xffffffbe',
        0x6F785BD4: 'call 0x6f7781c0',
        0x6F77CF50: 'or dword ptr [ecx + 0x54], 1',
        0x6F77CF54: 'ret ',
        0x6F77B8F4: 'cmp edi, dword ptr [esi + 0xc]',
        0x6F77B8F7: 'jae 0x6f77ba26',
        0x6F77B900: 'test dl, 8',
        0x6F77B905: 'or dword ptr [esi + 0x54], 0x20',
        0x6F77B92D: 'and ecx, 0x40',
        0x6F77B935: 'test al, 0x10',
        0x6F77B93F: 'or eax, 0x40',
        0x6F77B942: 'mov byte ptr [esi + 0x58], cl',
        0x6F77B945: 'mov dword ptr [esi + 0x54], eax',
        0x6F77B961: 'mov eax, dword ptr [esi + 0xe4]',
        0x6F77B967: 'mov dword ptr [ebp + 8], eax',
        0x6F77B9C3: 'mov dword ptr [eax + ecx*4], edx',
        0x6F77B9E5: 'call 0x6f77a5b0',
        0x6F77BA22: 'and dword ptr [esi + 0x54], 0xfffffffa',
        0x6F780FE6: 'mov byte ptr [ecx + 0x58], 0',
        0x6F7802D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7802E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7802E3: 'cmp eax, -1',
        0x6F7802E8: 'mov eax, dword ptr [esi]',
        0x6F7802EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7802EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780321: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78033E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7803D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7803E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7803E3: 'cmp eax, -1',
        0x6F7803E8: 'mov eax, dword ptr [esi]',
        0x6F7803EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7803EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780421: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78043E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7804D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7804E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7804E3: 'cmp eax, -1',
        0x6F7804E8: 'mov eax, dword ptr [esi]',
        0x6F7804EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7804EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780521: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78053E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7805D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7805E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7805E3: 'cmp eax, -1',
        0x6F7805E8: 'mov eax, dword ptr [esi]',
        0x6F7805EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7805EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780621: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78063E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7806D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7806E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7806E3: 'cmp eax, -1',
        0x6F7806E8: 'mov eax, dword ptr [esi]',
        0x6F7806EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7806EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780721: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78073E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7807D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7807E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7807E3: 'cmp eax, -1',
        0x6F7807E8: 'mov eax, dword ptr [esi]',
        0x6F7807EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7807EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780821: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78083E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7808D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7808E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7808E3: 'cmp eax, -1',
        0x6F7808E8: 'mov eax, dword ptr [esi]',
        0x6F7808EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7808EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780921: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78093E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F7809D5: 'mov eax, dword ptr [edi + 0x14]',
        0x6F7809E0: 'mov dword ptr [ebx + 0x14], eax',
        0x6F7809E3: 'cmp eax, -1',
        0x6F7809E8: 'mov eax, dword ptr [esi]',
        0x6F7809EA: 'mov dword ptr [ebp + 0x10], eax',
        0x6F7809EF: 'mov dword ptr [ebp + 0x10], 0',
        0x6F780A21: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F780A3E: 'sub eax, dword ptr [ebp + 0x10]',
        0x6F78433D: 'mov byte ptr [edi + 0x58], al',
}
PIN_ENTRIES = ((0x6F77CC30, 0x1000), (E["ring"], 0x80), (E["one"], 0x40), (E["samp"], 0xA0), (E["interp"], 0x100),
               (E["single"], 0x20), (0x6F77FAE0, 0x40), (0x6F789940, 0x10), (0x6F78A1B0, 0x20), (E["ctor"], 0x90),
               (0x6F781B00, 0x30), (E["app_fb"], 0x40), (E["wrap"], 0x10), (E["walk"], 0x100), (E["count"], 0x80),
               (0x6F774C20, 0xE0), (E["hasanim"], 0x4C), (0x6F7855C0, 0x300), (E["alloc_st_fb"], 0x80),
               (0x6F787820, 0x80), (E["alloc_fb"], 0x100), (E["swap"], 0x100), (0x6F04F220, 0x10), (0x6F04F1E0, 0x8),
               (0x6F04F200, 0x18), (0x6F04F1A0, 0x20), (0x6F197840, 0x10), (0x6F12E900, 0x200), (E["arena_alloc"], 0x70),
               (E["arena_ptr"], 0x18), (E["arena_fill"], 0x20), (E["slots"], 0x60), (E["create"], 0x210),
               (0x6F0046E0, 0x20), (0x6F004700, 0x18), (E["locate"], 0x150), (0x6F789830, 0x90), (0x6F7898C0, 0x70),
               (0x6F789960, 0x90), (0x6F7781C0, 0x30), (0x6F785B30, 0xE0), (0x6F77CF50, 0x10), (E["setseq"], 0x160),
               (0x6F780F50, 0x100), (0x6F784260, 0x200)) + tuple((0x6F780270 + 0x100 * k, 0x100) for k in range(8))


def ins_at(m, entry, addrs, span):
    """自函数入口线性反汇编（不做回溯补救：到不了即不符）。"""
    code = bytes(m.mu.mem_read(entry, span))
    got = {}
    want = set(addrs)
    for ins in MD.disasm(code, entry):
        if ins.address in want:
            got[ins.address] = "%s %s" % (ins.mnemonic, ins.op_str)
    return got


def scan_sites(m, targets):
    hits = {t: [] for t in targets}
    for name, va, vsize, raw, rsize in m.secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        buf = m.data[raw:raw + n]
        sva = m.base + va
        i = buf.find(b"\xe8")
        while i >= 0:
            if i + 5 <= n:
                tgt = (sva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0]) & 0xFFFFFFFF
                if tgt in hits:
                    hits[tgt].append(sva + i)
            i = buf.find(b"\xe8", i + 1)
    return hits


def scan_field(m, disp, kinds):
    """全 .text 字节模式先筛再在站点解码核实：kinds＝{操作码: (modrm 掩码, modrm 值, 助记符)}，
    目标操作数＝[reg+disp8]（mod=01）。返回 [(地址, 指令文本, 目标操作数大小)]。"""
    out = []
    for name, va, vsize, raw, rsize in m.secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        buf = m.data[raw:raw + n]
        sva = m.base + va
        for i in range(n - 7):
            spec = kinds.get(buf[i])
            if spec is None:
                continue
            mask, val, mnem = spec
            if (buf[i + 1] & mask) != val or buf[i + 2] != disp:
                continue
            ins = next(MD.disasm(buf[i:i + 8], sva + i), None)
            if ins is not None and ins.mnemonic == mnem and "ptr [%s + 0x%x]" % (
                    ins.reg_name(ins.operands[0].mem.base), disp) in ins.op_str.replace("dword ptr [", "ptr [").replace(
                    "byte ptr [", "ptr [").replace("word ptr [", "ptr ["):
                out.append((sva + i, "%s %s" % (ins.mnemonic, ins.op_str), ins.operands[0].size))
    return out


def cstr(m, va):
    return bytes(m.mu.mem_read(va, 64)).split(b"\0")[0].decode("ascii", "replace")


def fbits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def search_fwd(keys, start, time, lo, hi1):
    """FUN_6f789830（序列域：lo／hi1＝域首／域末）与 FUN_6f7898c0（全局：lo=0／hi1=n−1）的公共形（逐指令转写）：
    自 start 前向找「时刻≤time 的末键」；time < keys[start] 时刻 ⇒ 自 lo 重扫；start 已在 hi1 且 time ≥ 其键时刻 ⇒ 原样返回 start。"""
    i = start
    if time >= keys[i][0]:
        if i >= hi1:
            return i
    else:
        i = lo
    if time < keys[i + 1][0]:
        return i
    i += 1
    while True:
        if i == hi1:
            return i
        if time < keys[i + 1][0]:
            return i
        i += 1


def flip_step(keys, gq, seqs, seq, t, flags, durs, gtimes, slot):
    """模型一：整数轨采样一步（FUN_6f77d290＋定位体 FUN_6f789eb0 的逐指令转写）。返回 (出参 dword, 新槽 [a,b,dt] 或 None＝未触槽)。
    键=[(time, value)]（文件时刻）；域＝游标单调闭区间（pe.rng_cursor，＝引擎 FUN_6f78a090 的建域）；
    全局轨的记录键时刻＝文件时刻−首键时刻（构造体 FUN_6f780a70／780270 同式，见 D2）。"""
    if not keys:
        return 0xFFFFFFFF, None
    if gq != GSEQ_NONE:
        # 全局轨：构造体把键时刻减去首键时刻（首键钉在时钟 0），定位体直接拿全局钟比较 ⇒ 无「首键前回绕」
        n = len(keys)
        tg = gtimes[gq]
        toff = keys[0][0]
        if n == 1:
            return (0xFFFFFFFF if flags & 1 else keys[0][1] & 0xFFFFFFFF), [0, 0, tg]
        a = search_fwd([(k[0] - toff, k[1]) for k in keys], slot[0], tg, 0, n - 1)
        slot = [a, 0 if a == n - 1 else a + 1, tg - (keys[a][0] - toff)]
        return keys[a][1] & 0xFFFFFFFF, slot
    lo, cnt = pe.rng_cursor(keys, seqs)[seq]
    if cnt == 0:
        n = 0
    else:
        hi1 = lo + cnt - 1
        if not (flags & 1):                                  # 已求值旗清：槽钳位到域首
            slot = [lo, lo if cnt == 1 else lo + 1, slot[2]]
        if cnt == 1:                                         # 域内单键：搜索体直接回域首（不看槽）
            a = lo
            slot = [a, a, t - keys[a][0]]
        else:
            a = search_fwd(keys, slot[0], t, lo, hi1)
            dt = t - keys[a][0]
            if a == lo and keys[lo][0] > t:
                a = search_fwd(keys, a, seqs[seq][1], lo, hi1)
            slot = [a, lo if a == hi1 else a + 1, dt]
        n = cnt
    if n > 1:
        return keys[slot[0]][1] & 0xFFFFFFFF, slot
    if flags & 1:
        return 0xFFFFFFFF, slot
    if n == 0:
        return 0, slot
    return keys[slot[0]][1] & 0xFFFFFFFF, slot


def flip_model(keys, gq, seqs, seq, t, flags, durs, gtimes):
    """模型二：第 57 轮无状态规则（pe.model 标量族 M2）取线型 0。返回出参 dword。"""
    t0 = keys[0][0] if (keys and gq != GSEQ_NONE) else 0        # 全局轨：同模型一的首键归零（首键在 0 ⇒ 规则内的首键前回绕不触发）
    r = pe.model("scalar", [(a[0] - t0, (a[1],)) for a in keys], 0, gq, seqs, seq, t, flags, durs, gtimes, 0, True)
    v = r["value"]
    return 0xFFFFFFFF if v is None else (0 if v == "default" else v[0] & 0xFFFFFFFF)


def build_layer(m, a, flt, fl, tid, kmtf=None, kmta=None, aid=GSEQ_NONE, cid=GSEQ_NONE, kmta_gq=GSEQ_NONE):
    """层（0x48 步，地址 a）：{+0 滤色,+4 旗标,+8 纹理号；+0xc KMTF 轨头{容量,键数,键基,粒度,线型,全局号}；
    +0x24 纹理动画号,+0x28 坐标号；+0x2c KMTA 轨头}。kmtf=(键[(time,值)],线型,全局号)；kmta=键[(time,alpha)]。"""
    m.w32(a, flt, fl, tid, 0, 0, 0, 0, 0, 0, aid, cid, 0, 0, 0, 0, 0, 0, 0)
    m.w32(a + 0x14, GSEQ_NONE)
    m.w32(a + 0x40, GSEQ_NONE)
    if kmtf:
        keys, lt, gq = kmtf
        base = m.alloc(8 * (len(keys) + 1))
        for i, (tm, v) in enumerate(keys):
            m.w32(base + 8 * i, tm & 0xFFFFFFFF, v & 0xFFFFFFFF)
        m.w32(a + 0xC, len(keys), len(keys), base, 8, lt, gq)
    if kmta:
        base = m.alloc(16 * (len(kmta) + 1))                # 标量族键恒 16 字节步（time, 值, inTan, outTan），与线型无关
        for i, (tm, v) in enumerate(kmta):
            m.w32(base + 16 * i, tm, fbits(v))
        m.w32(a + 0x2C, len(kmta), len(kmta), base, 16, 0, kmta_gq)


def build_material(m, specs):
    """单材质：{+4 层数,+8 层数组}；容器 {+4 材质数,+8 材质带}（带内 0xa4 步、+4 起为记录 {层数,层数组}）。"""
    arr = m.alloc(0x48 * len(specs))
    for i, sp in enumerate(specs):
        build_layer(m, arr + 0x48 * i, **sp)
    mat = m.alloc(16)
    m.w32(mat + 4, len(specs), arr)
    bandc = m.alloc(0xA4)
    m.w32(bandc + 4, len(specs), arr)
    cont = m.alloc(12)
    m.w32(cont + 4, 1, bandc)
    return mat, cont, arr


def prep_bands(m, W, n_layers):
    """数据段两条记录带：+0x88 KMTA 记录带（0x20 步，清计数）、+0x90 翻页记录带（真实分配器＋逐元素构造体）。"""
    m.w32(W.data + 0x88, m.alloc(0x20 * n_layers))
    m.w32(W.data + 0x8C, 0)
    m.call(E["alloc_fb"], args=(n_layers,), ecx=W.data + 0x90)
    m.w32(W.data + 0x94, 0)
    return m.r32(W.data + 0x90)


def rnd_seqs(rnd):
    cuts = sorted(rnd.sample(range(1, 9000), 5))
    return [(0, cuts[0]), (cuts[1], cuts[2]), (cuts[3], cuts[4])]


def geoset_materials(payload):
    """GEOS 逐集尾直读段首 u32＝材质索引（E-0235 事实⑫；子块 VRTX／NRMS／TANG 12 字节×n、PTYP／PCNT／MTGC／MATS 4×n、
    PVTX 2×n、GNDX 1×n、UVAS 内 UVBS 8 字节/顶点）。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = K.u32(payload, pos)
        end = pos + size
        p = pos + 4
        while p + 8 <= end:
            tg = K.tag(K.u32(payload, p))
            cnt = K.u32(payload, p + 4)
            if not tg.isalpha():
                break
            p += 8
            if tg in ("VRTX", "NRMS", "TANG"):
                p += 12 * cnt
            elif tg in ("PTYP", "PCNT", "MTGC", "MATS"):
                p += 4 * cnt
            elif tg == "PVTX":
                p += 2 * cnt
            elif tg == "GNDX":
                p += cnt
            elif tg == "UVAS":
                for _ in range(cnt):
                    p += 8
                    p += 8 * K.u32(payload, p - 4)
            else:
                break
        out.append(K.u32(payload, p))
        pos = end
    return out


def mtls_layer_spans(payload):
    """MTLS 逐材质的全局层号区间 [起,止)：定长头 12 字节后按 [tag][incl] 走到 incl 耗尽，LAYS 内逐层按 incl 推进。"""
    spans = []
    g = 0
    pos = 0
    while pos + 4 <= len(payload):
        incl = K.u32(payload, pos)
        end = pos + incl
        p = pos + 12
        while p + 8 <= end:
            tg = K.tag(K.u32(payload, p))
            cnt = K.u32(payload, p + 4)
            p += 8
            if tg == "LAYS":
                for _ in range(cnt):
                    p += K.u32(payload, p)
                spans.append((g, g + cnt))
                g += cnt
            else:
                p += cnt
        assert p == end, "MTLS 材质未精确耗尽"
        pos = end
    return spans


class Tex:
    """节点纹理表：贴图对象 {+0 vtable, +4 引用计数, +8 0, +0xc 标识}；析构桩＝映像内 ret。"""

    def __init__(self, m, n, rc=5):
        self.m = m
        vt = m.alloc(8)
        m.w32(vt, RET, RET)
        self.objs = []
        for i in range(n):
            o = m.alloc(0x20)
            m.w32(o, vt, rc, 0, 0x1000 + i)
            self.objs.append(o)
        self.tbl = m.alloc(4 * n)
        m.w32(self.tbl, *self.objs)
        self.n = n

    def rc(self):
        return [self.m.r32(o + 4) for o in self.objs]


def main():
    dll, root, out_path = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv) > 3 else "")
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0303 第 61 轮：契约 10（KMTF 层纹理翻页轨）消费链真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）"
             % uc.unicorn.__version__)
    L.append("")
    # ================= A =================
    L.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    L.append("  Game.dll sha256 = %s" % digest)
    A(digest == pe.GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    names = {slot: (d_, nm) for d_, nm, slot, _ in m.imports}

    def thunk(va):
        assert m.r(va, 2) == b"\xff\x25"
        return names[m.r32(va + 2)]

    realloc_key = thunk(0x6F12062E)
    L.append("  Storm 导入转跳：0x6f120628→%s；0x6f1205ce→%s；0x6f12062e→%s" % (
        ".".join(thunk(0x6F120628)), ".".join(thunk(0x6F1205CE)), ".".join(realloc_key)))
    A(realloc_key == ("Storm.dll", "#405"), "#405 转跳槽（全局 int 栈扩容用）")
    sizes = {}

    def realloc(mm, ab):
        old, new_size = mm.r32(ab), mm.r32(ab + 4)
        p = mm.alloc(max(new_size, 1))
        if old:
            n = sizes.get(old, new_size)
            mm.w(p, bytes(mm.mu.mem_read(old, min(n, new_size))))
        sizes[p] = new_size
        return 5, p
    W = pe.World(m)                      # 内含 #401／#403 引擎分配器替身
    m.set_import(realloc_key, realloc)
    m.mu.mem_map(0, 0x1000)
    L.append("  执行台补充：映射 0 页承接 SEH 序言的 fs:[0] 读写（unicorn FS 基址 0；帧链内容无语义）；#405 五实参替身")
    m.call(0x6F04D0A0, args=(0x3C, 0x200), ecx=0x6FBC6A64)
    m.call(0x6F04D0A0, args=(0x40, 0x200), ecx=0x6FBC6A50)
    rnd = random.Random(0x60A1)
    L.append("")
    # ================= B =================
    L.append("B. 字节级钉值（capstone；地址＝Game.dll 首选基址）")
    got = {}
    for ent, span in PIN_ENTRIES:
        got.update(ins_at(m, ent, [a for a in PINS if ent <= a < ent + span], span))
    miss = sorted(a for a in PINS if got.get(a) != PINS[a])
    A(not miss, "逐指令断言 %d 条全中%s" % (len(PINS), "" if not miss else "；不符=" + " ".join(
        "0x%08x:%r≠%r" % (a, got.get(a), PINS[a]) for a in miss)))
    cls = {0x6FBB4F80: ".?AUCAnimFlipbookObj@@", 0x6FBB50FC: ".?AUCAnimFlipbookStatus@@",
           0x6FBB50DC: ".?AUCAnimLayerStatus@@", 0x6FBB4F5C: ".?AUCAnimMaterialLayer@@"}
    bad = [hex(a) for a, s in cls.items() if cstr(m, a) != s]
    A(not bad, "类名串：数据段+0x90 带＝CAnimFlipbookObj（0x1c 步）；动画对象+0xc4 带＝CAnimFlipbookStatus（0x10 步）；"
               "+0xbc 带＝CAnimLayerStatus；数据段+0x88 带＝CAnimMaterialLayer%s" % ("" if not bad else "；不符=" + " ".join(bad)))
    stubs = (0x6F789B80, 0x6F789AA0, 0x6F7899F0)
    A(all(bytes(m.mu.mem_read(a, 4)) == b"\xc2\x10\x00\xcc" for a in stubs),
      "整数插值体 FUN_6f789b80／9aa0／99f0 的字节＝c2 10 00 cc（ret 0x10 空桩）")
    A(all(bytes(m.mu.mem_read(a, 3)) == b"\x55\x8b\xec" for a in (0x6F789BF0, 0x6F789B10, 0x6F789C20, 0x6F789B40)),
      "对照：vec3／四元数的线性体 FUN_6f789bf0／9b10／9c20／9b40 均有真实函数体（55 8b ec 序言）——空桩仅整数族")
    jt = list(struct.unpack("<4I", bytes(m.mu.mem_read(0x6F77D054, 16))))
    A(jt == [0x6F77CFC0, 0x6F77CFD7, 0x6F77D000, 0x6F77D029], "FUN_6f77cf60 线型跳转表 @0x6f77d054＝%s" % [hex(x) for x in jt])
    wr = []
    for i in MD.disasm(bytes(m.mu.mem_read(E["hasanim"], 0x4C)), E["hasanim"]):
        for op in i.operands:
            if op.type == capstone.x86.X86_OP_REG and (op.access & capstone.CS_AC_WRITE) and \
                    MD.reg_name(op.reg) in ("edx", "dx", "dl", "dh"):
                wr.append("0x%08x %s %s" % (i.address, i.mnemonic, i.op_str))
    A(not wr, "FUN_6f776660 全体不写 edx（调用方的「含 KMTF 旗」经 edx 透传到 cmovne）%s" % (
        "" if not wr else "；写站=" + "; ".join(wr)))
    inband = lambda a: BAND[0] <= a < BAND[1]
    ands = scan_field(m, 0x54, {0x80: (0xF8, 0x60, "and"), 0x83: (0xF8, 0x60, "and"), 0x81: (0xF8, 0x60, "and")})
    clear0 = sorted(a for a, t, sz in ands if inband(a) and int(t.split(", ")[1], 16) & 1 == 0)
    A(clear0 == [0x6F7781C8, 0x6F77BA22],
      "动画对象 +0x54 的 AND 站（全 .text 字节／字两形先筛后核；动画带 0x6f770000..0x6f78b000）：清 bit0（已求值旗）的只有两处＝"
      "0x6f7781c8（Reset，&0xffffffbe）与 0x6f77ba22（置序列体收尾，&0xfffffffa）；带内其余 AND＝%s" % " ".join(
          "0x%08x(&%s)" % (a, t.split(", ")[1]) for a, t, _s in sorted(ands) if inband(a) and a not in clear0))
    movs = scan_field(m, 0x54, {0xC6: (0xF8, 0x40, "mov"), 0xC7: (0xF8, 0x40, "mov")})
    L.append("  带内对 +0x54 的立即数赋值站：%s" % " ".join("0x%08x %s" % (a, t) for a, t, _s in movs if inband(a)))
    seqw = scan_field(m, 0x58, {0x88: (0xC0, 0x40, "mov"), 0xC6: (0xF8, 0x40, "mov")})
    seqb = sorted((a, t) for a, t, sz in seqw if sz == 1 and inband(a))
    L.append("  带内对序列号 byte [+0x58] 的赋值站：%s" % " ".join("0x%08x %s" % x for x in seqb))
    A([a for a, _t in seqb] == [0x6F77B942, 0x6F780FE6, 0x6F782012, 0x6F78433D],
      "序列号 byte 的写站（带内）只有四处：两处构造清零（0x6f780fe6 基类构造、0x6f782012）、克隆拷贝（0x6f78433d）、"
      "置序列体（0x6f77b942）⇒ 活对象的换序列必经 FUN_6f77b8e0")
    sites = scan_sites(m, [E[k] for k in ("ring", "one", "samp", "interp", "single", "wrap", "app_fb", "ctor", "swap",
                                          "alloc_fb", "create", "count", "hasanim", "walk", "arena_alloc", "arena_ptr",
                                          "slots", "arena_fill", "locate", "setseq")] + [
        0x6F04F220, 0x6F7855C0, 0x6F77FAE0, 0x6F77FB10, 0x6F789830, 0x6F7898C0, 0x6F789960, 0x6F7781C0, 0x6F785B30,
        0x6F77CF50, 0x6F77A5B0])
    L.append("  直呼站：" + "；".join("0x%08x←%s" % (k, ",".join("0x%08x" % a for a in v)) for k, v in sorted(sites.items())))
    A(sites[E["ring"]] == [0x6F77CD48] and sites[E["one"]] == [0x6F77C39B] and sites[E["samp"]] == [0x6F77C71E, 0x6F77F9A0]
      and sites[E["interp"]] == [0x6F77D312] and sites[E["single"]] == [0x6F77D2E8] and sites[E["wrap"]] == [0x6F7767F9]
      and sites[E["app_fb"]] == [0x6F7767EA] and sites[E["ctor"]] == [0x6F786029] and sites[E["swap"]] == [0x6F12EA58]
      and sites[0x6F04F220] == [0x6F12EE27, 0x6F182C68] and sites[E["alloc_fb"]] == [0x6F785709]
      and sites[E["create"]] == [0x6F13C90E] and sites[E["count"]] == [0x6F774C48] and sites[E["hasanim"]] == [0x6F774CBA]
      and sites[E["walk"]] == [0x6F774B47] and sites[0x6F7855C0] == [0x6F774CDC]
      and sites[E["arena_alloc"]] == [0x6F12E96A, 0x6F12EBA8] and sites[E["slots"]] == [0x6F12E961, 0x6F12EB9F]
      and sites[E["arena_fill"]] == [0x6F12E97E, 0x6F12EBBC] and 0x6F12EA17 in sites[E["arena_ptr"]]
      and sites[0x6F77FAE0] == [0x6F77CFC3, 0x6F77CFE3, 0x6F77CFEC]
      and sites[0x6F77FB10] == [0x6F77D00C, 0x6F77D015, 0x6F77D035, 0x6F77D03E]
      and sites[E["locate"]] == [0x6F77A95D, 0x6F77A9FD, 0x6F77CE7A, 0x6F77D2AD, 0x6F77D377, 0x6F77D401, 0x6F77D48B]
      and sites[0x6F789830] == [0x6F77AC1F, 0x6F77AC74, 0x6F77AF57, 0x6F77AFAD, 0x6F789F7B, 0x6F789FCB]
      and sites[0x6F7898C0] == [0x6F789971, 0x6F7899B1] and sites[0x6F789960] == [0x6F789EE9]
      and sites[0x6F7781C0] == [0x6F785BD4] and sites[0x6F785B30] == [0x6F130CE4]
      and sites[0x6F77CF50] == [0x6F77CC14, 0x6F77CDB4] and sites[E["setseq"]] == [0x6F77A489, 0x6F77A4D3]
      and sites[0x6F77A5B0] == [0x6F77B9E5],
      "调用链：记录环←仅行走器 FUN_6f77cc30@0x6f77cd48；逐记录体←仅记录环；整数采样体←逐记录体与 FUN_6f77f970（粒子发射器求值，两用）；"
      "定位体←标量采样体两站、FUN_6f77ce7a、vec3／四元数／整数三个记录采样体（七站）；层遍历两分支＝+0xc8>0 支〔KMTA 追加→翻页追加→构造〕／否则支〔仅 KMTA 追加〕；换贴图体←仅节点更新"
      " FUN_6f12e900@0x6f12ea58；已求值旗置位←行走器两支收尾；Reset←仅克隆构造 FUN_6f785b30@0x6f785bd4（其直呼站 0x6f130ce4，"
      "另有尾跳 0x6f775c71 不在本 E8 扫描内）；置序列体←两包装站")
    fam_sites = scan_sites(m, [0x6F780270 + 0x100 * k for k in range(8)])
    fam_all = [a for v in fam_sites.values() for a in v]
    A(len(fam_all) == 36 and all(0x6F785000 <= a < 0x6F786400 for a in fam_all),
      "记录构造族八个浮点构造体（FUN_6f780270／370／470／570／670／770／870／970）的直呼站 %d 处全在 0x6f785000..0x6f786400"
      "（序列步／骨步／相机步／层步的记录构建带）⇒ 节点轨、相机轨、层 alpha 轨、几何集动画轨同出此族" % len(fam_all))
    L.append("")
    # ================= C =================
    L.append("C. 启用门执行：预计数体 FUN_6f775c90 ＋ 有无动画判定 FUN_6f776660（合成材质/层；N=200）")
    bad_c = 0
    for _ in range(200):
        nm = rnd.randint(1, 4)
        mats = []
        for _mi in range(nm):
            nl = rnd.randint(0, 5)
            arr = m.alloc(0x48 * max(nl, 1))
            for j in range(nl):
                a = arr + 0x48 * j
                m.w32(a, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
                m.w32(a + 0x10, rnd.choice([0, 0, 1, 30]))       # KMTF 键数（轨头 +4）
                m.w32(a + 0x14, GSEQ_NONE)
                m.w32(a + 0x30, rnd.choice([0, 0, 7]))            # KMTA 键数
                m.w32(a + 0x40, GSEQ_NONE)
            mats.append((nl, arr))
        bandc = m.alloc(0xA4 * nm)
        for i, (nl, arr) in enumerate(mats):
            m.w32(bandc + 0xA4 * i + 4, nl, arr)
        doc = m.alloc(0x100)
        m.w32(doc + 0xDC4, nm, bandc)
        out3 = m.alloc(12)
        m.w32(out3, 0x5A5A5A5A, 0x5A5A5A5A, 0x5A5A5A5A)
        m.call(E["count"], args=(out3 + 8, out3 + 4), ecx=doc, edx=out3)
        flag, total, kmta = m.r32(out3, 3)
        want = (1 if any(m.r32(arr + 0x48 * j + 0x10) for nl, arr in mats for j in range(nl)) else 0,
                sum(nl for nl, arr in mats),
                sum(1 for nl, arr in mats for j in range(nl) if m.r32(arr + 0x48 * j + 0x30)))
        if (flag, total, kmta) != want:
            bad_c += 1
        s = m.alloc(0x5000)
        arg_b = rnd.randint(0, 7)
        eax, _ = m.call(E["hasanim"], args=(arg_b, kmta), ecx=s, edx=flag)
        edx_after = m.mu.reg_read(uc.xr.UC_X86_REG_EDX)
        if eax != (1 if (flag or arg_b or (kmta & 8)) else 0) or edx_after != flag:
            bad_c += 1
    A(bad_c == 0, "预计数体：出参 {含 KMTF 旗, 总层数, KMTA 层数}＝{任一层 [层+0x10]≠0, 层数, [层+0x30]≠0 的层数}；"
                  "有无动画判定：其余计数为零时 eax＝(旗≠0 或 实参 1≠0 或 实参 2 含 bit3)，edx 原样透传；不符=%d" % bad_c)
    L.append("  ⇒ 工厂实参 (相机数, KMTA 层数, 含 KMTF ? 总层数 : 0)；[动画对象+0xc8]＝实参 3 ⇒ 含 KMTF 的模型逐层入翻页记录带")
    L.append("")
    # ================= D =================
    L.append("D. 层遍历 FUN_6f776790 执行（真实追加体／构造体／分配器；+0xc8>0 与 ==0 两支）")
    D_SEQS = [(0, 3000), (2000, 5000), (5000, 6000)]
    D_DURS = [4000, 0]
    W.setup(D_SEQS, 0, 0, 0, D_DURS, [0, 0])
    D_LAYS = [
        {"flt": 0, "fl": 0, "tid": 2, "kmtf": ([(100, 5), (700, 9), (4500, 3)], 0, GSEQ_NONE)},
        {"flt": 1, "fl": 0, "tid": 5},
        {"flt": 2, "fl": 0, "tid": 0, "kmtf": ([(0, 11), (1000, 12)], 1, 0)},
        {"flt": 0, "fl": 0, "tid": 1, "kmtf": ([(50, 21), (900, 22), (5000, 23)], 2, 1)},
    ]
    matd, contd, arrd = build_material(m, D_LAYS)
    band = prep_bands(m, W, len(D_LAYS))
    for c8 in (len(D_LAYS), 0):
        m.w32(W.data + 0x94, 0)
        m.w32(W.node + 0xC8, c8)
        m.call(E["walk"], args=(contd, 0), ecx=W.node, edx=W.data)
        L.append("  +0xc8=%d ⇒ 数据段+0x94（翻页记录数）=%d；+0x8c（KMTA 记录数）=%d" % (c8, m.r32(W.data + 0x94), m.r32(W.data + 0x8C)))
        if c8:
            A(m.r32(W.data + 0x94) == len(D_LAYS), "含 KMTF（+0xc8>0）：逐层各追加一条翻页记录（层数 %d ⇒ 记录数 %d）" % (len(D_LAYS), len(D_LAYS)))
        else:
            A(m.r32(W.data + 0x94) == 0, "不含 KMTF（+0xc8==0）：不追加翻页记录（记录数 0 ⇒ 记录环零次循环）")
    for i, sp in enumerate(D_LAYS):
        rec = band + 0x1C * i
        f = m.r32(rec, 7)
        keys, lt, gq = sp["kmtf"] if "kmtf" in sp else ([], 0, GSEQ_NONE)
        rebuilt = [m.r32(f[0] + 8 * k, 2) for k in range(f[1])] if keys else None
        want_keys = [[tm - (keys[0][0] if gq != GSEQ_NONE else 0), v & 0xFFFFFFFF] for tm, v in keys]
        L.append("  层%d（键 %s，文件线型 %d，全局号 %d）记录＝{键基 0x%x, 键数 %d, 步长 %d, 域表 0x%x, 序列数 %d, 全局号 %d, 线型字段 %d}" % (
            i, keys, lt, gq, f[0], f[1], f[2], f[3], f[4], f[5] & 0xFFFFFFFF, f[6]))
        A((f[1] == len(keys) and f[2] == 8 and f[5] == gq & 0xFFFFFFFF and f[6] == 0 and rebuilt == want_keys
           and f[0] != m.r32(arrd + 0x48 * i + 0x14)) if keys else tuple(f) == (0, 0, 0, 0, 0, GSEQ_NONE, 1),
          "  层%d 记录字段＝构造体读数%s" % (
              i, "（键数组经构造体重排到新址：时刻＝文件时刻%s、值原样；键数／步长 8／全局号照抄；线型字段恒 0——文件线型不进记录）" % (
                  "（非全局轨原值）" if gq == GSEQ_NONE else "−首键时刻（全局轨首键钉在时钟 0）") if keys
              else "（无键：保持元素构造缺省 {0,0,0,0,0,−1,1}，键数 0 ⇒ 采样器不写）"))
    r0 = m.r32(band + 0xC)
    rng0 = [(m.r32(r0 + 8 * k), m.r32(r0 + 8 * k + 4)) for k in range(m.r32(band + 0x10))]
    A(rng0 == [(0, 2), (2, 1), (3, 0)], "层0（非全局）逐序列域＝[(首键,键数)]×序列：键 100／700／4500 对序列 [0,3000]／[2000,5000]／[5000,6000] ⇒ %s" % rng0)
    A(all(m.r32(band + 0x1C * i + 0xC) == 0 and m.r32(band + 0x1C * i + 0x10) == 0 for i in (2, 3)),
      "全局轨（全局号 0／1）不建逐序列域（域表指针与序列数皆 0）")
    matx, contx, arrx = build_material(m, [{"flt": 0, "fl": 0, "tid": 0, "kmtf": ([(100, 11), (700, 22)], 0, GSEQ_NONE), "kmta": [(50, 0.25)]},
                                          {"flt": 0, "fl": 0, "tid": 1, "kmta": [(60, 0.5), (900, 1.0)]}])
    band = prep_bands(m, W, 2)
    m.w32(W.node + 0xC8, 2)
    m.call(E["walk"], args=(contx, 0), ecx=W.node, edx=W.data)
    L.append("  共存例（层0 带 KMTF＋KMTA、层1 仅 KMTA）：翻页记录数=%d；KMTA 记录数=%d" % (m.r32(W.data + 0x94), m.r32(W.data + 0x8C)))
    A(m.r32(W.data + 0x94) == 2 and m.r32(W.data + 0x8C) == 2 and m.r32(band + 0x1C + 4) == 0,
      "共存：翻页记录逐层一条（含无 KMTF 键的层1，键数 0）；KMTA 记录逐「带 KMTA 键的层」一条（两带互不干扰）")
    L.append("")
    # ================= D2 =================
    L.append("D2. 记录构造族对全局轨的键时刻归零（标量记录构造体 FUN_6f780270 真实执行＋标量采样体 FUN_6f77a940；KMTA 层记录带；"
             "族内九体同式见 B 钉值）")
    W.setup([(0, 4000)], 0, 0, 0, [4000], [0])
    GK = [(500, 1.0), (1000, 2.0), (2000, 3.0)]
    matg, contg, arrg = build_material(m, [{"flt": 0, "fl": 0, "tid": 0, "kmta": GK, "kmta_gq": 0}])
    prep_bands(m, W, 1)
    m.w32(W.node + 0xC8, 0)                      # 不含 KMTF：层遍历走「仅 KMTA 追加」支
    m.call(E["walk"], args=(contg, 0), ecx=W.node, edx=W.data)
    lrec = m.r32(W.data + 0x88)
    lf = m.r32(lrec, 8)
    lk = [[m.r32(lf[0] + 8 * k), m.rf(lf[0] + 8 * k + 4)] for k in range(lf[1])]
    L.append("  KMTA 层记录（文件键 %s，全局序列 0 时长 4000）＝{键基 0x%x, 键数 %d, 步长 %d, 域表 0x%x, 序列数 %d, 全局号 %d, 线型 %d, 层序号 %d}；记录内键＝%s" % (
        GK, lf[0], lf[1], lf[2], lf[3], lf[4], lf[5] & 0xFFFFFFFF, lf[6], lf[7], [[a, round(b, 3)] for a, b in lk]))
    slotg = m.alloc(0x10)
    dfltg = m.alloc(8)
    outg = m.alloc(8)
    smp = []
    for tg in (0, 100, 499, 500, 1499, 1500, 3999):
        W.setup([(0, 4000)], 0, tg, 0, [4000], [tg])
        m.w32(slotg, 0, 0, 0)
        m.wf(dfltg, 0.75)
        m.wf(outg, 12345.0)
        m.call(pe.E["scalar"], args=(W.ctx, slotg, dfltg, outg), ecx=lrec)
        smp.append((tg, m.rf(outg)))
    trk_abs = W.track("scalar", 0, 0, [(a, (b,)) for a, b in GK])      # 对照：手造记录保留文件绝对时刻
    ctl = []
    for tg in (100, 1500):
        W.setup([(0, 4000)], 0, tg, 0, [4000], [tg])
        ctl.append((tg, W.sample("scalar", trk_abs, 0, 0, 0.75)[1][0]))
    L.append("  引擎采样（全局钟 tg→值）：%s；对照（绝对时刻手造记录）：%s" % (
        " ".join("%d→%.0f" % x for x in smp), " ".join("%d→%.0f" % x for x in ctl)))
    A([a for a, _b in lk] == [0, 500, 1500] and [round(b, 3) for _a, b in lk] == [1.0, 2.0, 3.0]
      and [round(b, 5) for _t, b in smp] == [1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0] and [round(b, 5) for _t, b in ctl] == [3.0, 2.0],
      "记录内键时刻＝文件时刻−首键时刻（500／1000／2000 → 0／500／1500）；采样以全局钟直接比较 ⇒ tg<首键偏移取首键值、末键后保持到时钟回绕；"
      "按文件绝对时刻读则 tg=100 应回绕到末键 3、tg=1500 应取 2——引擎读数与之不同 ⇒ 全局轨＝首键钉在时钟 0"
      "（构造体 FUN_6f780270 执行确认；整数构造体 FUN_6f780a70 见 D；八个浮点族构造体 0x6f780270…970 逐指令同形＝钉值）")
    L.append("")
    # ================= E =================
    L.append("E. 采样器 FUN_6f77c700→FUN_6f77d290 对拍（层遍历真实建记录；每例 6 帧随机协议：序列可切换〔切换帧按置序列体语义旗清〕、"
             "时刻可回退、首帧旗清、后 5 帧旗 0/1 随机、槽状态跨帧延续、全局钟已对时长取模〔走时钟的不变量〕；文件线型 0..5；N=%d）" % N1)
    L.append("   模型一（定位缓存感知，逐指令转写）出参与槽 [a,b,dt] 须全等；模型二（第 57 轮无状态规则）出参须全等")
    st = m.alloc(0x10 * 4)
    out = m.alloc(16)
    bad_e = bad2 = 0
    switch_frames = 0
    cat = {"n>1 写帧A": 0, "n==1 首遍写": 0, "n==0 首遍写缺省0": 0, "不写": 0}
    for _c in range(N1):
        seqs = rnd_seqs(rnd)
        nk = rnd.choice([0, 1, 2, 3, 5, 8])
        ts = sorted(rnd.sample(range(0, 9500), nk))
        keys = [(t, rnd.choice([rnd.randint(0, 60), rnd.randint(1 << 20, 1 << 30)])) for t in ts]
        lt = rnd.randint(0, 5)
        durs = [rnd.choice([0, rnd.randint(1, 9000)]), rnd.randint(1, 9000)]
        gq = GSEQ_NONE if rnd.random() < 0.5 else rnd.randint(0, 1)
        W.setup(seqs, 0, 0, 0, durs, [0, 0])                 # 序列表先就位（构造体按序列建域）
        mat, cont, arr = build_material(m, [{"flt": 0, "fl": 0, "tid": 0, "kmtf": (keys, lt, gq)}])
        prep_bands(m, W, 1)
        m.w32(W.node + 0xC8, 1)
        m.call(E["walk"], args=(cont, 0), ecx=W.node, edx=W.data)
        rec = m.r32(W.data + 0x90)
        if m.r32(W.data + 0x94) != 1 or (keys and m.r32(rec + 0x18) != 0):
            bad_e += 1
        m.w32(st, 0, 0, 0, 0)
        slot = [0, 0, 0]
        prev_seq = None
        for fr in range(6):
            seq = rnd.randrange(3)
            t = rnd.randint(seqs[seq][0], seqs[seq][1])
            gt = [r % d if d else 0 for r, d in zip([rnd.randint(0, 20000) for _ in durs], durs)]
            flags = 0 if fr == 0 else rnd.choice([0, 1])
            if fr and seq != prev_seq:
                flags &= ~1                                 # 置序列体收尾清已求值旗 ⇒ 切换后首遍旗清
                switch_frames += 1
            prev_seq = seq
            W.setup(seqs, seq, t, flags, durs, gt)
            m.w32(out, 0xDEADBEEF)
            m.call(E["one"], args=(st, out), ecx=W.ctx, edx=rec)
            wantv, wslot = flip_step(keys, gq, seqs, seq, t, flags, durs, gt, slot)
            gotv = m.r32(out)
            if wslot is not None:
                slot = wslot
            if gotv != wantv or (wslot is not None and m.r32(st, 3) != [x & 0xFFFFFFFF for x in wslot]):
                bad_e += 1
                if bad_e <= 5:
                    L.append("    不符例：键=%s gq=%d seq=%d t=%d gt=%s 旗=%d ⇒ 引擎 0x%x 槽 %s ｜ 模型一 0x%x 槽 %s" % (
                        keys, gq, seq, t, gt, flags, gotv, m.r32(st, 3), wantv, wslot))
            if gotv != flip_model(keys, gq, seqs, seq, t, flags, durs, gt):
                bad2 += 1
            if keys:
                n = len(keys) if gq != GSEQ_NONE else (lambda lh: lh[1] - lh[0])(pe.rng_cursor(keys, seqs)[seq])
                if wantv == 0xFFFFFFFF:
                    cat["不写"] += 1
                elif n > 1:
                    cat["n>1 写帧A"] += 1
                elif n == 1:
                    cat["n==1 首遍写"] += 1
                else:
                    cat["n==0 首遍写缺省0"] += 1
    L.append("  帧数=%d（含切序列帧 %d）；模型一不符=%d；模型二不符=%d；模型一分类计数=%s" % (N1 * 6, switch_frames, bad_e, bad2, cat))
    A(bad_e == 0 and min(cat.values()) > 0, "模型一全等：键数 0 不写（出参保持 −1）；域内 n>1 ⇒ 帧 A 键值；n==1 ⇒ 首遍写键值、其后不写；"
                                            "n==0 ⇒ 首遍写缺省 0、其后不写；全局轨取累加钟；文件线型 0..5 不影响读数；四类均有样本")
    A(bad2 == 0 and switch_frames > 100, "模型二全等 ⇒ 第 57 轮契约 2／3 的无状态读法在引擎不变量下成立（切序列帧 %d 个）" % switch_frames)
    L.append("")
    # ================= E2 置序列体 =================
    L.append("E2. 置序列体 FUN_6f77b8e0 执行（动画对象：旗 0x81＝已求值＋0x80，当前序列 0 → 置序列 1）")
    X_SEQS = [(0, 3000), (2000, 5000), (5000, 6000)]
    W.setup(X_SEQS, 0, 800, 0x81)
    m.w32(W.node + 0xC, 3)
    m.w32(W.node + 0xE4, 0x55)
    garr = m.alloc(8)
    m.w32(garr, 11, 22)
    m.w32(W.node + 0x70, garr)
    m.w32(W.node + 0x74, 2)
    m.call(E["setseq"], args=(1, 0), ecx=W.node, edx=W.data)
    L.append("  执行后：序列号 %d；旗 0x%x；+0x70 数组 %s；序列1 当前时刻 %d" % (
        m.r32(W.node + 0x58) & 0xFF, m.r32(W.node + 0x54), m.r32(garr, 2), m.r32(W.srects + 0x10)))
    A(m.r32(W.node + 0x58) & 0xFF == 1 and m.r32(W.node + 0x54) == 0xC0 and m.r32(garr, 2) == [0, 0]
      and m.r32(W.srects + 0x10) == 2000,
      "置序列体：写序列号 byte、旗 ← (旧旗|0x40)&~6（清已求值旗 bit0 与 bit1、置 0x40、保留 0x80）、+0x70 数组逐项清零、"
      "新序列当前时刻＝区间起点 ⇒ 切序列后的第一遍是旗清首遍，定位槽重新钳位到新域")
    L.append("")
    # ================= E3 反例 =================
    L.append("E3. 反例（语料外合成）：绕过置序列体、直接改序列号且旗不清 ⇒ 旧域槽沿用")
    X_KEYS = [(100, 5), (700, 9), (4500, 3), (4900, 4)]
    W.setup(X_SEQS, 0, 0, 0)
    matx, contx, arrx = build_material(m, [{"flt": 0, "fl": 0, "tid": 0, "kmtf": (X_KEYS, 0, GSEQ_NONE)}])
    band = prep_bands(m, W, 1)
    m.w32(W.node + 0xC8, 1)
    m.call(E["walk"], args=(contx, 0), ecx=W.node, edx=W.data)
    rec = m.r32(W.data + 0x90)
    sx = m.alloc(0x10)
    rd = []
    for seq, t, flags in ((0, 800, 0), (1, 2500, 1)):
        W.setup(X_SEQS, seq, t, flags)
        m.call(E["one"], args=(sx, out), ecx=W.ctx, edx=rec)
        rd.append((seq, t, flags, m.r32(out), m.r32(sx, 3), flip_model(X_KEYS, GSEQ_NONE, X_SEQS, seq, t, flags, [], [])))
    L.append("  键 %s；序列 %s（域：序列0＝键 100／700，序列1＝键 4500／4900）" % (X_KEYS, X_SEQS))
    for seq, t, flags, v, sl, v2 in rd:
        L.append("    序列%d t=%d 旗=%d ⇒ 引擎 %d（槽 %s）｜无状态规则 %d%s" % (
            seq, t, flags, v, sl, v2, "  ← 旧域键 700 的值" if v != v2 else ""))
    A([r[3] for r in rd] == [9, 9] and [r[5] for r in rd] == [9, 4],
      "旗不清直接换序列：槽沿用上一序列的键下标（键 700，不在新域内），自它前向找不到「时刻≤2500」的新域键 ⇒ 取旧域键值 9；"
      "无状态规则取域末键 4（引擎实际不发生——换序列必经置序列体清旗）")
    # 经置序列体后的同一状态
    W.setup(X_SEQS, 0, 800, 0x81)
    m.w32(W.node + 0xC, 3)
    m.w32(W.node + 0x74, 0)
    m.call(E["setseq"], args=(1, 0), ecx=W.node, edx=W.data)
    fl = m.r32(W.node + 0x54)
    W.setup(X_SEQS, 1, 2500, fl)
    m.call(E["one"], args=(sx, out), ecx=W.ctx, edx=rec)
    L.append("    经置序列体后同一状态（旗 0x%x）⇒ 引擎 %d" % (fl, m.r32(out)))
    A(m.r32(out) == 4, "经置序列体：旗清首遍把槽钳位回新域 ⇒ 读数与无状态规则一致（4）")
    L.append("")
    # ================= F =================
    L.append("F. 记录环 FUN_6f77c360：出参块 [0, 记录数) 逐条先置 −1 再采样，其余槽不动")
    matd, contd, arrd = build_material(m, D_LAYS)
    band = prep_bands(m, W, len(D_LAYS))
    m.w32(W.node + 0xC8, len(D_LAYS))
    m.call(E["walk"], args=(contd, 0), ecx=W.node, edx=W.data)
    m.call(E["alloc_st_fb"], args=(4,), ecx=W.node + 0xC4)
    st4 = m.r32(W.node + 0xC4)
    A(m.r32(st4, 16) == [0] * 16 and m.r32(W.data + 0x94) == 4, "状态带（CAnimFlipbookStatus，0x10 步×4）经真实分配器分配后全零；记录数 4")
    W.setup(D_SEQS, 0, 300, 0, D_DURS, [137, 137])
    blk = m.alloc(64)
    m.w32(blk, *([0xDEADBEEF] * 16))
    m.call(E["ring"], ecx=W.ctx, edx=blk)
    rg = m.r32(blk, 6)
    L.append("  序列 0 @t=300、全局时 137：块＝%s" % [hex(x) for x in rg])
    A(rg == [5, 0xFFFFFFFF, 11, 21, 0xDEADBEEF, 0xDEADBEEF],
      "记录环读数：层0→5（帧 A＝键 100）、层1→−1（无键不写）、层2→11、层3→21；第 5 槽起保持预填值")
    m.w32(W.data + 0x94, 0)
    m.w32(blk, *([0xDEADBEEF] * 16))
    m.call(E["ring"], ecx=W.ctx, edx=blk)
    A(m.r32(blk, 4) == [0xDEADBEEF] * 4, "记录数 0：记录环不触块")
    L.append("")
    # ================= G =================
    L.append("G. 整数插值空桩与线型字段注入（语料外合成）")
    rec0 = band
    gb = True
    for a in stubs:
        m.w32(out, 0x13572468)
        m.call(a, args=(0, 0, 0, out), ecx=rec0)
        gb &= m.r32(out) == 0x13572468
    A(gb, "FUN_6f789b80／9aa0／99f0 带出参直调：出参不动（ret 0x10）")
    inj = True
    for ty in (1, 2, 3):
        m.w32(rec0 + 0x18, ty)
        m.w32(st4, 0, 0, 0, 0)
        m.w32(out, 0xDEADBEEF)
        m.call(E["one"], args=(st4, out), ecx=W.ctx, edx=rec0)
        inj &= m.r32(out) == 0xFFFFFFFF
    m.w32(rec0 + 0x18, 0)
    A(inj, "域内 n>1 的记录把线型字段改成 1／2／3 ⇒ 采样不写（出参保持 c700 预置的 −1）⇒ 整数轨任何线型都只出帧 A 键值或不出值")
    L.append("")
    # ================= H =================
    L.append("H. 装载期建组记录 FUN_6f13ca00＋逐帧换贴图体 FUN_6f12ede0 对拍（%d 帧随机块）" % N_SWAP)
    TX = Tex(m, 10)
    cont = m.alloc(0x40)
    m.w32(cont + 8, TX.tbl)
    cnt = m.alloc(4)
    m.w32(cnt, 3)
    H_LAYS = [{"flt": rnd.randint(0, 2), "fl": rnd.randint(0, 0x7F), "tid": rnd.randrange(TX.n), "aid": GSEQ_NONE,
               "cid": rnd.choice([GSEQ_NONE, 4])} for _ in range(6)]
    hmat, _hcont, harr = build_material(m, H_LAYS)
    batch, _ = m.call(E["create"], args=(hmat, cnt), ecx=cont, edx=cont)
    g = m.r32(batch + 0x10)
    cur = [m.r32(g + 0x24 * j + 0x1C) for j in range(6)]
    A(cur == [TX.objs[sp["tid"]] for sp in H_LAYS] and m.r32(cnt) == 9 and m.r32(batch + 0xC) == 6,
      "装载期：组记录 +0x1c＝纹理表[层静态纹理号]（AddRef 后同指针）；趟记录帧字节序号＝计数器递增（3→9）；批内组记录数＝层数 6")
    tp = m.r32(m.r32(batch + 0x38) + 0x10)
    A([m.r32(tp + 0x2C * j + 0x1C) for j in range(6)] == [3, 4, 5, 6, 7, 8],
      "趟记录（0x2c 步，挂在批 +0x38）+0x1c＝帧字节序号 3..8（层序）")
    rc = {o: 5 for o in TX.objs}
    for sp in H_LAYS:
        rc[TX.objs[sp["tid"]]] += 1
    rnode = m.alloc(0x80)
    barr = m.alloc(4)
    m.w32(barr, batch)
    m.w32(rnode + 0x2C, 1, barr)
    m.w32(rnode + 0x40, TX.tbl)
    A(m.call(E["slots"], ecx=rnode)[0] == 6, "槽位数 FUN_6f12e8b0＝Σ批内组记录数＝6")
    bad_h = 0
    swaps = 0
    for _f in range(N_SWAP):
        vals = []
        for j in range(6):
            r = rnd.random()
            if r < 0.4:
                vals.append(0xFFFFFFFF)                      # 不写
            elif r < 0.6:
                vals.append(TX.objs.index(cur[j]))           # 与当前同号
            else:
                vals.append(rnd.randrange(TX.n))
        m.w32(blk, *(vals + [0xDEADBEEF] * 10))
        m.call(E["swap"], args=(6,), ecx=rnode, edx=blk)
        for j, v in enumerate(vals):
            if v == 0xFFFFFFFF:
                continue
            tex = TX.objs[v]
            if tex != cur[j]:
                swaps += 1
                if cur[j]:
                    rc[cur[j]] -= 1
                rc[tex] += 1
                cur[j] = tex
        if [m.r32(g + 0x24 * j + 0x1C) for j in range(6)] != cur or \
                [m.r32(g + 0x24 * j + 0x10) for j in range(6)] != [m.r32(c + 0xC) for c in cur] or TX.rc() != [rc[o] for o in TX.objs]:
            bad_h += 1
    L.append("  帧数=%d 实换次数=%d 不符=%d" % (N_SWAP, swaps, bad_h))
    A(bad_h == 0 and swaps > 100, "换贴图体＝模型：槽值 −1 不动；否则取纹理表[槽值]，与当前贴图对象不同 ⇒ Release 旧（非空才放）、"
                                  "AddRef 新写入组记录 +0x1c、+0x10←新贴图对象 +0xc；相同贴图对象不动、引用计数不变")
    m.w32(blk, 99, *([0xFFFFFFFF] * 5 + [0xDEADBEEF] * 10))
    m.call(E["swap"], args=(6,), ecx=rnode, edx=blk)
    L.append("  越界纹理号 99（合成表 10 项，表外读到 0）：层0 组记录贴图=%s、+0x10=%s ⇒ 无钳位（语料外输入，不立契约）" % (
        hex(m.r32(g + 0x1C)), hex(m.r32(g + 0x10))))
    L.append("")
    # ================= I =================
    L.append("I. 临时块：全局 int 栈 FUN_6f12e7b0／FUN_6f12e820 与预填 FUN_6f12e890（节点更新 FUN_6f12e900 的接线见 B）")
    m.w32(ARENA_TOP, 0)
    i0, _ = m.call(E["arena_alloc"], ecx=6)
    p0, _ = m.call(E["arena_ptr"], ecx=i0)
    m.w32(p0, *([0x7A] * 6))
    m.call(E["arena_fill"], args=(3,), edx=p0)
    i1, _ = m.call(E["arena_alloc"], ecx=5)
    p1, _ = m.call(E["arena_ptr"], ecx=i1)
    A(i0 == 0 and m.r32(p0, 6) == [0xFFFFFFFF] * 3 + [0x7A] * 3 and i1 == 6 and p1 == m.r32(0x6FBC6B70) + 24,
      "int 栈：申请 n 槽返回起始下标；指针＝数据基+下标×4；预填只写前 count 槽为 −1；再申请紧接其后")
    keep = m.r32(0x6FBC6B6C)
    m.w32(0x6FBC6B6C, 0)
    z, _ = m.call(E["arena_ptr"], ecx=7)
    m.w32(0x6FBC6B6C, keep)
    z0, _ = m.call(E["arena_alloc"], ecx=0)
    A(z == 0 and z0 == 0, "栈计数 0 时取指针得 0；申请 0 槽返回 0")
    L.append("")
    # ================= J =================
    L.append("J. 端到端：层遍历建记录→单序列内逐帧「int 栈取块→预填 −1→记录环→换贴图体」，对拍「有效纹理号沿留」模型")
    TJ = Tex(m, 8)
    jseqs = rnd_seqs(rnd)
    jdurs = [rnd.randint(1, 9000), rnd.randint(1, 9000)]
    J_LAYS = [
        {"flt": 0, "fl": 0, "tid": 1, "kmtf": ([(300, 5), (1500, 2), (jseqs[0][1] - 10, 7)], 0, GSEQ_NONE)},
        {"flt": 0, "fl": 0, "tid": 4},
        {"flt": 0, "fl": 0, "tid": 6, "kmtf": ([(jseqs[0][0] + 5, 3)], 1, GSEQ_NONE)},
        {"flt": 0, "fl": 0, "tid": 0, "kmtf": ([(0, 2), (700, 6), (2000, 1), (jdurs[0] - 1, 5)], 0, 0)},
        {"flt": 0, "fl": 0, "tid": 3, "kmtf": ([(9900, 7)], 0, GSEQ_NONE)},      # 键在全部序列之外 ⇒ 域内 n==0
    ]
    W.setup(jseqs, 0, 0, 0, jdurs, [0, 0])
    jmat, jcont, jarr = build_material(m, J_LAYS)
    band = prep_bands(m, W, len(J_LAYS))
    m.w32(W.node + 0xC8, len(J_LAYS))
    m.call(E["walk"], args=(jcont, 0), ecx=W.node, edx=W.data)
    m.call(E["alloc_st_fb"], args=(len(J_LAYS),), ecx=W.node + 0xC4)
    jc = m.alloc(4)
    m.w32(cont + 8, TJ.tbl)
    batch, _ = m.call(E["create"], args=(jmat, jc), ecx=cont, edx=cont)
    g = m.r32(batch + 0x10)
    rnode = m.alloc(0x80)
    m.w32(barr, batch)
    m.w32(rnode + 0x2C, 1, barr)
    m.w32(rnode + 0x40, TJ.tbl)
    eff = [sp["tid"] for sp in J_LAYS]
    jslot = {}
    bad_j = 0
    for fr in range(40):
        t = rnd.randint(jseqs[0][0], jseqs[0][1])
        gt = [r % d for r, d in zip([rnd.randint(0, 20000) for _ in jdurs], jdurs)]
        flags = 0 if fr == 0 else 1                      # 首遍旗清；其后已求值旗保持置位（行走器收尾 FUN_6f77cf50 置位）
        W.setup(jseqs, 0, t, flags, jdurs, gt)
        m.w32(ARENA_TOP, 0)
        n, _ = m.call(E["slots"], ecx=rnode)
        idx, _ = m.call(E["arena_alloc"], ecx=n)
        blkj, _ = m.call(E["arena_ptr"], ecx=idx)
        m.call(E["arena_fill"], args=(n,), edx=blkj)
        m.call(E["ring"], ecx=W.ctx, edx=blkj)
        m.call(E["swap"], args=(n,), ecx=rnode, edx=blkj)
        for j, sp in enumerate(J_LAYS):
            if "kmtf" in sp:
                keys, lt, gq = sp["kmtf"]
                v, wslot = flip_step(keys, gq, jseqs, 0, t, flags, jdurs, gt, jslot.get(j, [0, 0, 0]))
                if wslot is not None:
                    jslot[j] = wslot
                if v != 0xFFFFFFFF:
                    eff[j] = v
        if [m.r32(g + 0x24 * j + 0x1C) for j in range(5)] != [TJ.objs[v] for v in eff]:
            bad_j += 1
    L.append("  序列 %s；帧数=40 不符=%d；末帧有效纹理号＝%s（静态 %s）" % (jseqs[0], bad_j, eff, [sp["tid"] for sp in J_LAYS]))
    A(bad_j == 0, "端到端：每层有效贴图＝本帧采样写入值；不写沿留上一帧；无 KMTF 键的层恒为静态纹理号")
    L.append("")
    # ================= K 语料 =================
    L.append("K. 语料读数：MainMenu3D_exp 层 13 的翻页轨（全局序列 21）在 SEQS[0]（Stand）的引擎采样纹理号")
    vecs = []
    arch, data = K.load(root, dict(K.MODELS)["MainMenu3D_exp"])
    chunks = list(K.chunks(data))                # 生成器只能遍一次：先物化
    lays = [ly for t, p in chunks if t == "MTLS" for ly in KM.parse_layers_t(p)]
    texs = [p for t, p in chunks if t == "TEXS"]
    n_tex = len(texs[0]) // 268 if texs else 0
    A(bool(texs) and len(texs[0]) % 268 == 0, "TEXS 记录 268 字节整除（纹理解引用数 %d）" % n_tex)
    glbs_p = [p for t, p in chunks if t == "GLBS"][0]
    A(len(glbs_p) % 4 == 0, "GLBS＝扁平 u32 时长数组（无计数字段；%d 字节 ⇒ %d 条）" % (len(glbs_p), len(glbs_p) // 4))
    glbs = list(struct.unpack("<%dI" % (len(glbs_p) // 4), glbs_p))
    seqs = K.parse_seqs([p for t, p in chunks if t == "SEQS"][0])
    kf = [(li, ly) for li, ly in enumerate(lays) if ly["kmtf"]]
    L.append("  生效档=%s；层 %d；TEXS %d；GLBS %d；SEQS %d（SEQS[0]=%s [%d,%d)）；含 KMTF 的层＝%s" % (
        arch, len(lays), n_tex, len(glbs), len(seqs), seqs[0]["name"], seqs[0]["start"], seqs[0]["end"], [li for li, _ in kf]))
    A(len(kf) == 1 and kf[0][0] == 13, "语料：仅层 13 含 KMTF 轨（⇒ 含 KMTF 旗＝1 ⇒ 工厂实参 3＝总层数，全部 14 层入翻页记录带）")
    li, ly = kf[0]
    lt, gq, keys_f = ly["kmtf"]
    keys = [(k[0], fbits(k[1][0])) for k in keys_f]
    dur = glbs[gq]
    L.append("  层 13：静态纹理号 %d、纹理动画号 %d；KMTF 线型 %d、全局序列 %d（时长 %d）、键 %d：%s" % (
        ly["tex"], ly["f24"], lt, gq, dur, len(keys), " ".join("%d→%d" % kv for kv in keys)))
    A(lt == 0 and gq == 21 and len(keys) == 30 and sorted(set(v for _, v in keys)) == list(range(18, 48)) and ly["tex"] == 0
      and all(0 <= v < n_tex for _, v in keys),
      "KMTF 轨＝线型 0、全局序列 21、30 键、纹理号 18..47 各一次且均在 TEXS 范围内；层静态纹理号 0（不在键值集合内）")
    W.gdur = m.alloc(4 * len(glbs))                     # 全局序列 37 条，超出 pe.World 预留的 16 项：换大数组并重新接线
    W.gtime = m.alloc(4 * len(glbs))
    m.w32(W.data + 0x20, W.gdur)
    m.w32(W.node + 0x5C, W.gtime)
    m.w32(W.node + 0x60, len(glbs))
    m.w32(W.gdur, *glbs)
    W.setup([(seqs[0]["start"], seqs[0]["end"])], 0, 0, 0)      # 只写序列表（不带全局参，不动上面接线）
    kspecs = [{"flt": ly["filter"], "fl": ly["shading"], "tid": ly["tex"], "aid": ly["f24"], "cid": ly["uvset"],
               "kmtf": (keys, lt, gq)}]
    kmat, kcont, karr = build_material(m, kspecs)
    prep_bands(m, W, 1)
    m.w32(W.node + 0xC8, 1)
    m.call(E["walk"], args=(kcont, 0), ecx=W.node, edx=W.data)
    krec = m.r32(W.data + 0x90)
    m.call(E["alloc_st_fb"], args=(1,), ecx=W.node + 0xC4)
    stk = m.r32(W.node + 0xC4)
    m.w32(stk, 0, 0, 0, 0)
    kslot = None
    ids = []
    for t in (0, 42, 43, 85, 86, 214, 258, 645, 689, 1289, 1290, 1333, 6449, 33332):
        tg = t % dur                                    # 全局钟自 0 起与序列同步累加（契约 5；走时钟保证 <时长）
        m.w32(W.srects, t)
        m.w32(W.node + 0x58, 0)
        m.w32(W.node + 0x54, 0 if kslot is None else 1)   # 首遍旗清（Reset 后），其后已求值旗置位
        m.w32(W.gtime, *([0] * gq + [tg]))
        m.call(E["one"], args=(stk, out), ecx=W.ctx, edx=krec)
        want, kslot = flip_step(keys, gq, [(seqs[0]["start"], seqs[0]["end"])], 0, t, m.r32(W.node + 0x54), glbs,
                                [0] * gq + [tg], kslot or [0, 0, 0])
        ids.append(m.r32(out))
        vecs.append((t, m.r32(out), want))
    L.append("  采样（Stand，全局钟＝t mod %d）：%s" % (dur, "；".join("t=%d→%d" % (a, b) for a, b, _w in vecs)))
    chk = {0: 18, 43: 19, 86: 20, 214: 22, 258: 24, 645: 33, 689: 34, 1289: 47, 1290: 18, 1333: 19, 6449: 47, 33332: 43}
    A(all(v == w for _t, v, w in vecs) and all(dict(vecs and [(a, b) for a, b, _w in vecs])[t] == v for t, v in chk.items()),
      "采样读数随全局钟换页且＝模型一：t=0→18、43→19、86→20、214→22、258→24、645→33、689→34、1289→47、1290（回绕）→18、"
      "1333→19、6449→47、33332→43")
    A(all(v == next(k[1] for k in reversed(keys) if k[0] <= t % dur) for t, v, _w in vecs),
      "读数＝「时刻≤t mod 1290 的末键」值（文件数据域独立复算）")
    L.append("")
    # ================= K2 语料普查 =================
    L.append("K2. 语料普查：菜单 8 模型全部「全局序列轨」的首键时刻（D2 归零规则的波及面）")
    tot = {}
    nz = []
    for name, inner in K.MODELS:
        arch, data = K.load(root, inner)
        ch = list(K.chunks(data))
        cnt = {}

        def tally(tag, tracks, _c=cnt):
            for _lt, gq, keys in tracks:
                if gq != GSEQ_NONE and keys:
                    _c[tag] = _c.get(tag, 0) + 1
                    if keys[0][0] != 0:
                        nz.append((name, tag, gq, keys[0][0]))

        for tt in ("BONE", "HELP"):
            tally(tt, [tr for t_, p_ in ch if t_ == tt for o in K.parse_gen_objects(p_, bone=(tt == "BONE")) for tr in o["tracks"].values()])
        n_lite = 0
        for t_, p_ in ch:                      # LITE：定长头 144 字节＝名 80＋类型／对象号／父号／旗标各 u32＋衰减起止 f32×2＋颜色 vec3＋强度 f32＋环境色 vec3＋环境强度 f32
            if t_ != "LITE":                   # （不走通用 96 字节头）；其内子块＝无尺寸域的轨块 [tag][count][lineType][globalSeq][keys]
                continue
            pos = 0
            while pos + 4 <= len(p_):
                size = K.u32(p_, pos)
                q = pos + 144
                while q < pos + size:
                    tg = K.tag(K.u32(p_, q))
                    assert tg.startswith("KL"), "LITE 子块非轨块 %s %s" % (name, tg)
                    lt_, gq_, keys_, q = K.read_track(p_, q + 4, 3 if tg in ("KLAC", "KLBC") else 1)
                    tally("LITE", [(lt_, gq_, keys_)])
                assert q == pos + size, "LITE 记录未精确耗尽 %s" % name
                pos += size
                n_lite += 1
        L.append("    %s LITE 对象 %d 个（144 字节定长头逐条精确耗尽）" % (name, n_lite))
        tally("GEOA", [tr for t_, p_ in ch if t_ == "GEOA" for g in K.parse_geoa(p_) for tr in (g["kgao"], g["kgac"]) if tr])
        tally("LAYS", [tr for t_, p_ in ch if t_ == "MTLS" for ly in KM.parse_layers_t(p_) for tr in (ly["kmta"], ly["kmtf"]) if tr])
        if cnt:
            tot[name] = cnt
        L.append("  %-26s %-14s 全局轨：%s" % (name, arch, cnt if cnt else "无"))
    L.append("  合计 %d 条；首键时刻≠0 的：%d 条%s" % (sum(sum(c.values()) for c in tot.values()), len(nz), "" if not nz else " " + str(nz[:10])))
    A(len(nz) == 0 and tot.get("MainMenu3d") == {"BONE": 258, "HELP": 6} and tot.get("MainMenu3D_exp") == {"BONE": 247, "HELP": 11, "LAYS": 1}
      and all("GEOA" not in c and "LITE" not in c for c in tot.values()),
      "菜单 8 模型的全局轨只在 MainMenu3d（BONE 258／HELP 6）与 MainMenu3D_exp（BONE 247／HELP 11／LAYS 1），几何集动画与灯光无全局轨，"
      "首键时刻全为 0 ⇒ D2 的首键归零在菜单语料上不改变任何读数；对局线消费全局轨时须带上该规则")
    L.append("")
    # ================= K3 波及面 =================
    L.append("K3. 波及面：翻页层被哪些几何集使用（文件数据域）")
    gm = geoset_materials([p_ for t_, p_ in chunks if t_ == "GEOS"][0])
    spans = mtls_layer_spans([p_ for t_, p_ in chunks if t_ == "MTLS"][0])
    texs_p = texs[0]

    def tname(i):
        return texs_p[i * 268 + 4:i * 268 + 264].split(bytes([0]))[0].decode("latin-1")

    users = [gi for gi, mi in enumerate(gm) if spans[mi][0] <= li < spans[mi][1]]
    geo = {g["gid"]: g for g in K.parse_geoa([p_ for t_, p_ in chunks if t_ == "GEOA"][0])}
    nverts = [g["nverts"] for g in K.parse_geosets_bind([p_ for t_, p_ in chunks if t_ == "GEOS"][0])]
    L.append("  18 个几何集的材质索引＝%s；材质 14 个各 1 层（材质 %d ↔ 全局层 %d）；使用层 %d 的几何集＝%s" % (
        gm, li, li, li, users))
    for gi in users:
        g = geo.get(gi)
        L.append("    几何集 %d：%d 顶点；GEOA 静态 alpha %.3f、KGAO 键 %s" % (
            gi, nverts[gi], g["alpha"], [(k[0], tuple(round(x, 3) for x in k[1])) for k in g["kgao"][2]] if g["kgao"] else None))
    kmin, kmax = min(v for _, v in keys), max(v for _, v in keys)
    L.append("    TEXS[%d]＝%s；TEXS[%d]＝%s；TEXS[%d]＝%s（共 %d 项）" % (ly["tex"], tname(ly["tex"]), kmin, tname(kmin), kmax, tname(kmax), n_tex))
    A(gm == [8, 3, 13, 3, 0, 1, 2, 4, 5, 6, 7, 9, 10, 11, 12, 6, 0, 1] and len(spans) == 14 and spans[13] == (13, 14)
      and users == [2] and geo[2]["alpha"] == 1.0 and [k[0] for k in geo[2]["kgao"][2]] == [95333]
      and tname(ly["tex"]).endswith("Iceberg_New.blp") and tname(kmin).endswith("ocean_h.01.blp")
      and tname(kmax).endswith("ocean_h.30.blp"),
      "几何集材质索引＝E-0235 事实⑫ 同值；翻页层 13＝材质 13 的唯一层，被几何集 2（全模型最大）使用：静态 alpha 1.0、"
      "KGAO 仅 95333 一键（Stand 域内无键 ⇒ 缺省可见）；层静态纹理号 0＝Iceberg_New.blp，翻页键值 18..47＝ocean_h.01..30.blp ⇒ 原版该面逐帧翻 30 帧海面贴图，"
      "产品现行取静态纹理号（像素后果须落码后同口径读数判定，本窗不预设）")
    L.append("")
    L.append("L. 验收向量（引擎执行读数；写码窗按同输入对拍）")
    for t, v, _w in vecs:
        L.append("  MainMenu3D_exp 层13 KMTF Stand @t=%d（全局序列 21 时钟=%d）⇒ 纹理号 %d" % (t, t % dur, v))
    A(len(vecs) == 14, "翻页轨纹理号验收向量 14 条")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
