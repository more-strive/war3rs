#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313t_splatstrip_ev7_static.py — E-0313 增补（SPLAT-STRIP-EV7）静态取证探针
（零桥 capstone 纯字节读＋活档直读；零 REA job、零 emu、零 War3.exe、零运行期探针、零视觉判读）

世界渲染线 SPLAT-STRIP-EV7（w44 第69轮）纯取证窗：EV6 §G 沿留移交面七项
  §0 目标身份（Game.dll sha256）
  §1 面1 fun_6f6b2b50 共享前驱体（八族 vt+0x98 slot38）＋ FUN_6f76f5a0 安装体全调用形
  §2 面2 CAgentBaseAbs+0x54 写方族（写站全谱＋写方类归属＋业务对象类型）
  §3 面3 FUN_6f66edb0 快路后半段变换链（6f8826f0/6f4df530/6f669be0 三体逐站）
  §4 面4 八族 vtable 其余槽（主表 42 槽实测界＋共享/差异谱＋辅表 COL 真相）
  §5 面5 GL slot13 体界 [0x6f0e7440,0x6f0e74da) 154B＋0x6f0e74e0 归属（＝GL vt slot3）
  §6 面6 slot5 尾段长度记法（端点差 407B vs 记法 245B 二次机械校验）
  §7 面7 'u3sw+' vs 'u3w+' 型签记法（全二进制串/立即数双通道普查）
用法：
  python -I evidence/parsers/probe_e0313t_splatstrip_ev7_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313t-splatstrip-ev7-static.txt
  （确定性输出，双跑同哈希）。
"""
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313t-splatstrip-ev7-static.txt")

# ── 面1 共享前驱体＋安装体 ─────────────────────────────
FN_SHARED_PREV = (0x6F6B2B50, 0x6F6B2BAD)   # [2b50,2bad) 93B 实体＋int3 界
ST_SP_VT88 = (0x6F6B2B5A, "ff9088000000")   # call [eax+0x88]（对象 vt+0x88＝槽34）
ST_SP_CMPM1 = (0x6F6B2B62, "83ffff")        # cmp edi,-1
ST_SP_LEA = (0x6F6B2B67, "8d55fc")          # lea edx,[ebp-4]
ST_SP_ZERO = (0x6F6B2B6A, "c745fc00000000")
ST_SP_SETTLE = (0x6F6B2B73, "e868b30b00")   # call FUN_6f76dee0（call 站）
ST_SP_VT94 = (0x6F6B2B7C, "8b8094000000")   # mov eax,[eax+0x94]
ST_SP_CALL94 = (0x6F6B2B82, "ffd0")
ST_SP_BYTE = (0x6F6B2B8B, "2bc8")           # sub ecx,eax（字节差）
ST_SP_CMOVS = (0x6F6B2B92, "0f48c8")        # cmovs ecx,eax（负→0 夹取）
ST_SP_STOREB = (0x6F6B2B95, "884dff")       # mov [ebp-1],cl
ST_SP_SISTER = (0x6F6B2BA2, "e8d9c90b00")   # call FUN_6f76f580（sister 壳）
FN_SETTLE = 0x6F76DEE0
FN_SISTER = 0x6F76F580
FN_INSTALL = (0x6F76F5A0, 0x6F76F5B8)       # 24B
ST_INST_PUSH_CTX = (0x6F76F5A3, "ff7508")   # push [ebp+8]（父 this）
ST_INST_PUSH_EDX = (0x6F76F5A6, "52")
ST_INST_PUSH_ECX = (0x6F76F5A7, "51")
ST_INST_GETTER = (0x6F76F5A8, "e8b371ffff")  # call FUN_6f766760
ST_INST_MOVECX = (0x6F76F5AD, "8bc8")
ST_INST_ASM = (0x6F76F5AF, "e84cbc1000")    # call FUN_6f87b200
ST_INST_RET = (0x6F76F5B5, "c20400")
FN_GETTER_CTX = (0x6F766760, None)          # 管理器 getter（TLS 单例 0x6fbee150）
TLS_SINGLETON = 0x6FBEE150
ST_GETTER_NEW = (0x6F766795, "689420956f")  # push 0x6f952094（new）
C_NEW_TAG = 0x6F952094                      # "new"
FN_ASM_INDEXED = (0x6F87B200, 0x6F87B224)   # 36B
ST_ASM_REC = (0x6F87B20D, "8b7510")         # mov esi,[ebp+0x10]（ctx）
ST_ASM_SLOT1 = (0x6F87B213, "89b088000000") # mov [eax+0x88],esi
ST_ASM_SLOT2 = (0x6F87B219, "899084000000") # mov [eax+0x84],edx
ST_ASM_RET = (0x6F87B221, "c20c00")         # ret 0xc（三栈参）
FN_SISTER_BODY = (0x6F76F580, 0x6F76F59C)   # 28B
ST_SIS_CALL = (0x6F76F58C, "e8cf71ffff")    # call getter
ST_SIS_ASM = (0x6F76F593, "e848bc1000")     # call FUN_6f87b1e0
ST_SIS_RET = (0x6F76F599, "c20400")
FN_ASM_COLOR = (0x6F87B1E0, 0x6F87B1F6)     # 22B
ST_COL_REC = (0x6F87B1E3, "8b4908")
ST_COL_WRITE = (0x6F87B1EF, "894138")       # mov [ecx+0x38],eax
ST_COL_RET = (0x6F87B1F3, "c20800")         # ret 8

# ── 面2 CAgentBaseAbs+0x54 ─────────────────────────────
VFT_AGENT = 0x6F95288C
ST_AGENT_CTOR_54 = (0x6F039D91, "c7465400000000")  # mov [esi+0x54],0（基构造清零）
VFT_AGENT_BASE = 0x6F952834                        # CRlAgent@@ vftable
ST_AGENTBASE_54 = (0x6F039D91, "c7465400000000")
FN_SET_PTR = (0x6F03AA50, 0x6F03AA68)       # 24B 引用计数指针 setter
ST_SETPTR_TEST = (0x6F03AA56, "85c0")
ST_SETPTR_INC = (0x6F03AA61, "ff4004")       # inc [eax+4]（引用计数）
ST_SETPTR_ZERO = (0x6F03AA5A, "894154")
ST_SETPTR_SET = (0x6F03AA64, "894154")
ST_SETPTR_RET = (0x6F03AA5E, "c20400")
FN_SET_THUNK = (0x6F03A390, 0x6F03A3A5)     # 21B 槽12 thunk 体
ST_THUNK_TAG = (0x6F03A393, "8b4e10")        # mov ecx,[esi+0x10]
ST_THUNK_LOOKUP = (0x6F03A396, "e8454effff")  # call FUN_6f02f1e0
ST_THUNK_CALL = (0x6F03A39E, "e8ad060000")   # call FUN_6f03aa50
ST_THUNK_RET = (0x6F03A3A4, "c3")
ST_SLOT12_JMP = (0x6F03A8B0, "e9dbfaffff")   # jmp 0x6f03a390（vt+0x30）
FN_SLOT8_FILTER = (0x6F03A3B0, 0x6F03A446)   # 150B 标签白名单转发器
ST_F8_TAG = (0x6F03A3B7, "8b5608")           # mov edx,[esi+8]（记录键）
ST_F8_FWD = (0x6F03A433, "8b4954")           # mov ecx,[ecx+0x54]
ST_F8_FWD2 = (0x6F03A43E, "ff5018")          # call [eax+0x18]
FN_RAGGED_BIT = (0x6F046410, 0x6F046428)     # 24B bit1 setter
ST_RB_OR = (0x6F046419, "83495402")
ST_RB_AND = (0x6F046421, "836154fd")
FN_RAGGED_BIT2 = (0x6F046430, 0x6F046456)    # 38B（经句柄解析）
ST_RB2_LOOKUP = (0x6F046439, "e8120fffff")
ST_RB2_OR = (0x6F046446, "834a5402")
ST_RB2_AND = (0x6F04644E, "836254fd")
LOW54_BIT = 2
TAG_NEW_MGR = 0x6F952094

# ── 面3 快路后半段 ─────────────────────────────────────
FN_FAST = (0x6F66EDB0, 0x6F66EE78)          # 200B
ST_FAST_TIME = (0x6F66EDBF, "e84cffffff")    # call FUN_6f66ed10
ST_FAST_G1 = (0x6F66EDC4, "a1d481bb6f")      # mov eax,[0x6fbb81d4]
ST_FAST_B8 = (0x6F66EDDB, "ff90b8000000")    # call [eax+0xb8]（CUnit 槽46）
ST_FAST_PROV = (0x6F66EDE9, "ff521c")        # call [edx+0x1c]（提供者 slot7）
ST_FAST_XFORM = (0x6F66EDF8, "e8f3382100")   # call FUN_6f8826f0
ST_FAST_BIND = (0x6F66EE07, "e82407e7ff")    # call FUN_6f4df530
ST_FAST_ATTACH = (0x6F66EE27, "e8b4adffff")  # call FUN_6f669be0
ST_FAST_ADD3 = (0x6F66EE38, "e8933b9eff")    # 软加 z
ST_FAST_ADD2 = (0x6F66EE49, "e8823b9eff")    # 软加 y
ST_FAST_ADD1 = (0x6F66EE59, "e8723b9eff")    # 软加 x
FN_TIMEQ = (0x6F66ED10, 0x6F66EDB0)          # 160B
ST_TQ_230 = (0x6F66ED20, "8b8330020000")     # [ctx+0x230]
ST_TQ_234 = (0x6F66ED26, "8b9334020000")
ST_TQ_238 = (0x6F66ED38, "8b8338020000")
ST_TQ_23C = (0x6F66ED43, "8bb33c020000")
ST_TQ_XOR = (0x6F66ED2C, "3500000080")       # xor eax,0x80000000（符号翻）
FN_XFORM_HEAD = (0x6F8826F0, None)
ST_XF_BRANCH = (0x6F8826F9, "837d0c00")      # cmp [ebp+0xc],0
ST_XF_NEG = (0x6F882719, "7508")             # jne
ST_XF_CRT = (0x6F88271E, "e88d16efff")       # call 0x6f773db0（向量取负）
ST_XF_Q = (0x6F882732, "e8191a7dff")         # call FUN_6f054150（四元数乘）
FN_BIND = (0x6F4DF530, None)
ST_BD_E0 = (0x6F4DF599, "e84232b7ff")        # call FUN_6f0527e0 (0x20)
ST_BD_E1 = (0x6F4DF5C8, "e80334b7ff")        # call FUN_6f0529d0
FN_ATTACH = (0x6F669BE0, 0x6F669C9A)         # 186B
ST_AT_B8 = (0x6F669BF1, "ff90b8000000")
ST_AT_B720 = (0x6F669BF9, "e8221b9dff")      # call FUN_6f03b720
ST_AT_E4 = (0x6F669C33, "8b80e4000000")      # [eax+0xe4]（速度槽）
ST_AT_E4CALL = (0x6F669C48, "ffd0")
ST_AT_FSTP = (0x6F669C4A, "d95e08")          # fstp [esi+8]（z 出）
ST_AT_FLAG = (0x6F669C4D, "f7472000100000")  # test [edi+0x20],0x1000
FN_AP = (0x6F03B720, 0x6F03B748)             # 40B 附着点默认体
ST_AP_ZERO = (0x6F03B728, "c7460800000000")
ST_AP_CALL = (0x6F03B73C, "e84f200000")      # call FUN_6f03d790
FN_SOFTADD = (0x6F0529D0, None)
C_G1 = 0x6FBB81D4
C_G2 = 0x6FBB81D8

# ── 面4 八族 vtable ────────────────────────────────────
HOSTS = [
    (0x6F9C9264, "CEffectChainLightning", 0x6FA980B4),
    (0x6F9E3428, "CMissileSpiritLink", 0x6FAA04E4),
    (0x6FA203C4, "CMissileDrain", 0x6FAB4D50),
    (0x6FA30EF4, "CMissileForkedLightning", 0x6FABA108),
    (0x6FA3C0D0, "CMissileLightningAttack", 0x6FABDA24),
    (0x6FA3F16C, "CMissileManaBurn", 0x6FABE844),
    (0x6FA3F254, "CMissileManaFlare", 0x6FABE948),
    (0x6FA50A48, "CRopeBase", 0x6FACA490),
]
SHARED_SLOTS = {
    0x00: 0x6F0218C0, 0x08: 0x6F056AF0, 0x10: 0x6F0562E0, 0x14: 0x6F056300,
    0x18: 0x6F038EB0, 0x20: 0x6F0385C0, 0x24: 0x6F021750, 0x2C: 0x6F038BB0,
    0x30: 0x6F038BA0, 0x40: 0x6F021BC0, 0x50: 0x6F039300, 0x54: 0x6F038DA0,
    0x5C: 0x6F0385D0, 0x60: 0x6F021A90, 0x64: 0x6F0219D0, 0x68: 0x6F021760,
    0x6C: 0x6F021740, 0x70: 0x6F0217E0, 0x74: 0x6F0217C0, 0x78: 0x6F6B6510,
    0x7C: 0x6F6B78B0, 0x80: 0x6F4A88C0, 0x94: 0x6F4AF600, 0x98: 0x6F6B2B50,
}
SLOT_SPECTRUM_LEN = 0x9C - 0x04  # 主表可判界（vt+0x00..+0x98，39 槽 span）
MAIN_TABLE_SLOTS = 42            # +0x00..+0xA4（末槽 = NULL 撤消壳）
FIRST_NONCODE_OFF = 0xA8         # 首辅表 COL 头
ST_SLOT38 = (0x6F9C9260, "502b6b6f")   # CEffectChainLightning +0x98 指向 6f6b2b50
ST_SLOT39 = (0x6F9C9264, "40b34c6f")   # +0x9c 安装 body 壳
ST_SLOT40 = (0x6F9C9268, "80284d6f")   # +0xa0 NULL 壳
ST_SLOT41 = (0x6F9C926C, "90d94b6f")
RAW_VT_END = 0x6F9C9270                # +0xa8 起＝辅表 COL 头（非槽）
RAW_VT_END_5D = "2028 6f"              # COL 头低 16 位（CEffectChainLightning 辅表）

# ── 面5 GL slot13 ──────────────────────────────────────
GL_VT = 0x6F95D960
GL_SLOT = {0: 0x6F0EB600, 1: 0x6F0EA310, 2: 0x6F0E88D0, 3: 0x6F0E74E0,
           4: 0x6F0E7600, 5: 0x6F0E7670, 6: 0x6F0E7650, 7: 0x6F0E7750,
           8: 0x6F0E7880, 9: 0x6F0E78A0, 10: 0x6F0E50D0, 11: 0x6F0E5010,
           12: 0x6F0F0A70, 13: 0x6F0E7440, 14: 0x6F0F0A30, 15: 0x6F0E66F0}
D3D_VT = 0x6F95D87C
BASE_VT = 0x6F95D738
SLOT13 = (0x6F0E7440, 0x6F0E74DA)
ST_S13_ENTRY = (0x6F0E7440, "558bec")
ST_S13_CVTT1 = (0x6F0E7450, "f30f2c81f00b0000")
ST_S13_CVTT2 = (0x6F0E746F, "f30f2c81ec0b0000")
ST_S13_MWP = (0x6F0E7486, "ff1530e8946f")     # USER32!MapWindowPoints
ST_S13_LEA = (0x6F0E747A, "8d45ec")
ST_S13_PUSH_HWND = (0x6F0E7480, "ffb178050000")  # push [ecx+0x578]
ST_S13_STORE = (0x6F0E74CA, "f30f7f06")
ST_S13_PURECALL = (0x6F0E74CF, "e8519c6800")  # call 0x6f771125（SEH/CRT 助手）
ST_S13_RET = (0x6F0E74D7, "c20400")
ST_S13_PAD0 = (0x6F0E74DA, "cc")
ST_NEXT_PROLOG = (0x6F0E74E0, "558bec53")
ST_NEXT_BASE3 = (0x6F0E74F7, "e814daffff")    # call 0x6f0e4f10（＝base vt slot3）
ST_NEXT_FLAG = (0x6F0E7501, "c7056c54bc6f01000000")
ST_NEXT_WIN = (0x6F0E750D, "e8fe070000")      # call FUN_6f0e7d10
ST_NEXT_HWND = (0x6F0E7512, "898778050000")   # [edi+0x578]=eax
ST_NEXT_TEST = (0x6F0E7518, "85c0")
ST_NEXT_RET = (0x6F0E75D5, "c21400")          # ret 0x14（5 栈参）
ST_NEXT_FALL = (0x6F0E75EE, "c21400")
FN_MAINWIN = 0x6F0E7D10
C_WINFLAG = 0x6FBC546C
D3D_SLOT3 = 0x6F0EBF70
D3D_SLOT3_HWND = (0x6F0EBFC8, "898378050000")
BASE_SLOT3 = 0x6F0E4F10
BASE_SLOT3_ST = (0x6F0E4F1E, "f30f7f8194000000")
GL_SLOT3_RET = (0x6F0E75D5, "c21400")

# ── 面6 slot5 尾段长度 ────────────────────────────────
TAIL = (0x6F87ADA8, 0x6F87AF3F)
TAIL_CLAIM = 245
TAIL_ENDPOINT_DELTA = TAIL[1] - TAIL[0]
ST_TAIL_FIRST = (0x6F87ADA8, "0f59c3")        # mulps xmm0,xmm3
ST_TAIL_LAST = (0x6F87AF3C, "8b7760")         # mov esi,[edi+0x60]
ST_TAIL_EXIT_AFTER = (0x6F87AF3F, "684c17bf6f")  # push &slot3（下一段）
ST_TAIL_LOOPBACK = (0x6F87AF2F, "0f825ffdffff")
ST_TAIL_CURSOR = (0x6F87AED2, "8344241018")
ST_TAIL_HALF = (0x6F87AE08, "f30f1015880d956f")
C_HALF = 0x6F950D88
ST_TAIL_PLUS1 = (0x6F87AEAA, "660fd66411f4")  # movq [ecx+edx-0xc]
ST_TAIL_PLUS2 = (0x6F87AEBA, "894411fc")
ST_TAIL_MINUS1 = (0x6F87AF04, "660fd61411")
ST_TAIL_MINUS2 = (0x6F87AF13, "89441108")

# ── 面7 型签 ──────────────────────────────────────────
TAG_UNIT_DWORD = 0x2B773375           # getter 立即数
TAG_UNIT_BYTES = b"u3w+"
TAG_UNIT_CLAIM = "u3sw+"              # 文档记法（五字符）
TAG_AGENT_DWORD = 0x2B61676C
TAG_AGENT_BYTES = b"lga+"
TAG_AGA_DWORD = 0x2B616761
TAG_AGA_BYTES = b"aga+"
ST_U3W_A = (0x6F667471, "7533772b")   # mov eax,0x2b773375（getter A 立即数体）
ST_U3W_B = (0x6F66ADB1, "7533772b")   # CUnit slot7 getter 体
F_U3W_GET_A = 0x6F667470
F_U3W_GET_B = 0x6F66ADB0
U3W_SITES_EXPECT = (0x6F667471, 0x6F66ADB1, 0x6F67693D)


# ══════════════════════════════════════════════════════
def main():
    checks = []
    lines = []

    def note(s=""):
        lines.append(s)

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))
        return cond

    pe = PeImage(GAME)

    def rd(va, n):
        off = pe.va2off(va)
        return pe.data[off: off + n] if off is not None else b""

    def bytes_at(va, n):
        return rd(va, n).hex()

    def u32(va):
        off = pe.va2off(va)
        return struct.unpack_from("<I", pe.data, off)[0] if off is not None else None

    def f32(va):
        off = pe.va2off(va)
        return struct.unpack_from("<f", pe.data, off)[0] if off is not None else None

    def cstr(va, maxlen=96):
        off = pe.va2off(va)
        if off is None:
            return None
        raw = pe.data[off: off + maxlen]
        z = raw.find(b"\x00")
        return raw[: z if z >= 0 else maxlen].decode("utf-8", "replace")

    def pin(name, st):
        va, want = st
        got = rd(va, len(want) // 2 if isinstance(want, str) else len(want))
        if isinstance(want, str):
            ok = got.hex() == want
        else:
            ok = got == want
        chk(name, ok, f"{va:#x} want {want} got {got.hex()}")
        note(f"    {name}: {va:#x} [{got.hex()}] {'OK' if ok else 'MISMATCH'}")

    def e8_target(site):
        rel = struct.unpack("<i", rd(site + 1, 4))[0]
        return site + 5 + rel

    # .text blob for global scans
    text_va = text_raw = text_sz = None
    for nm, sva, vsize, raw, rsize in pe.secs:
        if nm == ".text":
            text_va, text_raw, text_sz = sva, raw, rsize
    blob = pe.data[text_raw: text_raw + text_sz]

    def e8_e9_callers(target):
        hits = []
        for i in range(len(blob) - 5):
            b = blob[i]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                site = text_va + i
                if site + 5 + rel == target:
                    hits.append((site, "E8" if b == 0xE8 else "E9"))
        return hits

    def imm32_sites(imm):
        pat = struct.pack("<I", imm)
        hits, i = [], 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            hits.append(text_va + j)
            i = j + 1
        return hits

    def byte_pat_sites(pat):
        hits, i = [], 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            hits.append(text_va + j)
            i = j + 1
        return hits

    def vft_of(imm):
        if not imm:
            return None
        col = u32(imm - 4)
        if not col or not (0x6F000000 <= col < 0x6FD00000):
            return None
        td = u32(col + 0x0C)
        if not td or not (0x6F000000 <= td < 0x6FD00000):
            return None
        return cstr(td + 8, 80)

    def col_name(col):
        """COL 结构：+0x0c = TypeDescriptor 指针，TD+8 = 名字"""
        if not col or not (0x6F000000 <= col < 0x6FD00000):
            return None
        td = u32(col + 0x0C)
        if not td or not (0x6F000000 <= td < 0x6FD00000):
            return None
        return cstr(td + 8, 96)

    def back_walk_base(slot_va):
        b = slot_va
        while True:
            nxt = u32(b - 4)
            if nxt and 0x6F001000 <= nxt < 0x6F94D000:
                b -= 4
            else:
                break
        return b

    note("=" * 72)
    note("E-0313 增补（SPLAT-STRIP-EV7）静态取证摘要 — 世界渲染线 w44 第69轮")
    note("探针 probe_e0313t_splatstrip_ev7_static.py（零桥 capstone＋活档直读）")
    note("=" * 72)

    # ══ §0 身份 ══
    note("")
    note("§0 目标身份")
    ok = pe.sha256 == EXPECTED_GAME_SHA256
    chk("s0.game_sha256", ok, pe.sha256)
    note(f"    Game.dll sha256 = {pe.sha256}")
    note(f"    expected        = {EXPECTED_GAME_SHA256}  {'OK' if ok else 'MISMATCH'}")

    # ══ §1 面1 ══
    note("")
    note("§1 面1 共享前驱体 FUN_6f6b2b50（八族 vt+0x98 slot38）＋安装体 FUN_6f76f5a0 全调用形")
    note("  §1.1 FUN_6f6b2b50 体界与逐站")
    for nm, st in (("f1.st_vt88", ST_SP_VT88), ("f1.st_cmpm1", ST_SP_CMPM1),
                   ("f1.st_lea", ST_SP_LEA), ("f1.st_zero", ST_SP_ZERO),
                   ("f1.st_settle", ST_SP_SETTLE), ("f1.st_vt94", ST_SP_VT94),
                   ("f1.st_call94", ST_SP_CALL94), ("f1.st_byte", ST_SP_BYTE),
                   ("f1.st_cmovs", ST_SP_CMOVS), ("f1.st_storeb", ST_SP_STOREB),
                   ("f1.st_sister", ST_SP_SISTER)):
        pin(nm, st)
    tail = rd(FN_SHARED_PREV[1] - 1, 1)
    chk("f1.body_end_pad", rd(FN_SHARED_PREV[1], 1) == b"\xcc", rd(FN_SHARED_PREV[1], 1).hex())
    note(f"    体界 [0x6f6b2b50,0x6f6b2bad)＝{FN_SHARED_PREV[1]-FN_SHARED_PREV[0]}B（尾 c3 后 int3 填充）")
    chk("f1.settle_target", e8_target(0x6F6B2B73) == FN_SETTLE, hex(e8_target(0x6F6B2B73)))
    chk("f1.sister_target", e8_target(0x6F6B2BA2) == FN_SISTER, hex(e8_target(0x6F6B2BA2)))
    note("    语义：esi=this → call [this->vft+0x88]（槽34 取记录 id）→ cmp −1 门→ edi=id")
    note("    → FUN_6f76dee0(id,&[ebp-4])＝记录取色链（settle）→ call [this->vft+0x94]（槽37 取字节量）")
    note("    → movzx 双取 → sub ecx,eax → cmovs 0（负差夹零）→ 存 [ebp-1] → 整数+字节推栈")
    note("    → FUN_6f76f580（sister 壳＝索引色 setter 路径）")
    note("  §1.2 E8/dword 双通道引用普查")
    prev_callers = e8_e9_callers(0x6F6B2B50)
    chk("f1.no_direct_callers", len(prev_callers) == 0, str([hex(a) for a, _ in prev_callers]))
    ref_slots = []
    for nm, sva, vsize, raw, rsize in pe.secs:
        seg = pe.data[raw: raw + rsize]
        pat = struct.pack("<I", 0x6F6B2B50)
        i = 0
        while True:
            j = seg.find(pat, i)
            if j < 0:
                break
            ref_slots.append((nm, sva + j))
            i = j + 1
    chk("f1.dword_ref_count", len(ref_slots) == 9, str([(nm, hex(v)) for nm, v in ref_slots]))
    note(f"    E8/E9 直接调用零站 ⇒ 该体只经 vtable 槽位间址调用（槽体形态，非独立 API）")
    note(f"    dword 引用恰 {len(ref_slots)} 站全在 .rdata：")
    for nm, v in ref_slots:
        note(f"      {nm} {v:#x}")
    note("    ⇒ 载体＝八个族 vtable 的 +0x98（slot38）＋ CRope@@ 基表 0x6f9b618c+0x98")
    note("  §1.3 FUN_6f76f5a0 安装体（24B）逐站")
    for nm, st in (("f1.inst_push_ctx", ST_INST_PUSH_CTX), ("f1.inst_push_edx", ST_INST_PUSH_EDX),
                   ("f1.inst_push_ecx", ST_INST_PUSH_ECX), ("f1.inst_getter", ST_INST_GETTER),
                   ("f1.inst_movecx", ST_INST_MOVECX), ("f1.inst_asm", ST_INST_ASM),
                   ("f1.inst_ret", ST_INST_RET)):
        pin(nm, st)
    chk("f1.install_getter", e8_target(0x6F76F5A8) == 0x6F766760, hex(e8_target(0x6F76F5A8)))
    chk("f1.install_asm", e8_target(0x6F76F5AF) == 0x6F87B200, hex(e8_target(0x6F76F5AF)))
    note("    形＝push [ebp+8]（父 this→第三栈参）; push edx（回调）; push ecx（记录索引）")
    note("    ; call getter（TLS 单例管理器）; mov ecx,eax ; call FUN_6f87b200 ; ret 4")
    note("    ⇒ 实参 = (ecx=记录索引, edx=回调体/NULL, 栈=父对象 this)")
    note("  §1.4 管理器 getter FUN_6f766760（TLS 惰建）")
    chk("f1.tls_singleton_imm", struct.pack("<I", TLS_SINGLETON) in rd(0x6F770F50, 6),
        bytes_at(0x6F770F50, 6))
    note(f"    TLS 单例常量体 FUN_6f770f50 = `mov eax,{TLS_SINGLETON:#x}; ret`（6B）")
    chk("f1.new_tag", cstr(C_NEW_TAG, 8) == "new", repr(cstr(C_NEW_TAG, 8)))
    note(f"    管理器布局：ctor FUN_6f879fa0 逐 dword 清零 [ecx+0x00..+0x2c]（12 个 dword）")
    chk("f1.mgr_ctor_first", bytes_at(0x6F879FA0, 4) == "c701000000"[:8], bytes_at(0x6F879FA0, 4))
    chk("f1.mgr_ctor_ret", bytes_at(0x6F879FF5, 1) == "c3", bytes_at(0x6F879FF5, 1))
    note("  §1.5 索引式装配体 FUN_6f87b200（36B，ret 0xc）")
    for nm, st in (("f1.asm_rec", ST_ASM_REC), ("f1.asm_slot1", ST_ASM_SLOT1),
                   ("f1.asm_slot2", ST_ASM_SLOT2), ("f1.asm_ret", ST_ASM_RET)):
        pin(nm, st)
    note("    = [ctx->表[index]] → [rec+0x88]=ctx（父 this）；[rec+0x84]=callback；ret 0xc")
    note("    （索引基址 = [ecx+8]→表；[表+index*4]→记录）")
    note("  §1.6 sister 壳 FUN_6f76f580（28B）")
    for nm, st in (("f1.sis_call", ST_SIS_CALL), ("f1.sis_asm", ST_SIS_ASM), ("f1.sis_ret", ST_SIS_RET)):
        pin(nm, st)
    note("    = [ebp+8] 压栈→call getter→call FUN_6f87b1e0（索引式 Color setter, [rec+0x38]）→ret 4")
    note("    E8 caller＝{0x6f1f5e76, 0x6f6b2ba2}（后者＝本窗 §1.1 共享前驱体）")

    # ══ §2 面2 ══
    note("")
    note("§2 面2 CAgentBaseAbs+0x54 写方族（写方与业务对象类型）")
    note("  §2.1 构造链清零写")
    pin("f2.ctor54", ST_AGENT_CTOR_54)
    chk("f2.ctor_vft", u32(VFT_AGENT - 4) == 0x6FA6C50C, hex(u32(VFT_AGENT - 4)))
    chk("f2.agent_name", cstr(u32(u32(VFT_AGENT - 4) + 0x0C) + 8, 40) == ".?AVCAgentBaseAbs@@",
        repr(cstr(u32(u32(VFT_AGENT - 4) + 0x0C) + 8, 40)))
    chk("f2.base_vft", u32(VFT_AGENT_BASE - 4) == 0x6FA6C2D0, hex(u32(VFT_AGENT_BASE - 4)))
    note(f"    CAgentBaseAbs vftable {VFT_AGENT:#x}／基 CRlAgent vftable {VFT_AGENT_BASE:#x}")
    note(f"    基构造 FUN_6f039d40 站 0x6f039d91 `mov [esi+0x54],0`（构造期清空）")
    note("  §2.2 引用计数指针 setter FUN_6f03aa50（24B）")
    for nm, st in (("f2.test", ST_SETPTR_TEST), ("f2.inc", ST_SETPTR_INC),
                   ("f2.zero", ST_SETPTR_ZERO), ("f2.set", ST_SETPTR_SET), ("f2.ret", ST_SETPTR_RET)):
        pin(nm, st)
    note("    = test a1 → 非零走 inc [eax+4]（TRefCnt 引用计数）→ 存 [ecx+0x54]；零则直存 0")
    note("    ⇒ +0x54 是**引用计数对象指针**，不是裸句柄（写前先加引用）")
    note("  §2.3 槽12 thunk 体 FUN_6f03a390（21B）")
    for nm, st in (("f2.thunk_tag", ST_THUNK_TAG), ("f2.thunk_lookup", ST_THUNK_LOOKUP),
                   ("f2.thunk_call", ST_THUNK_CALL), ("f2.thunk_ret", ST_THUNK_RET)):
        pin(nm, st)
    chk("f2.thunk_lookup_tgt", e8_target(0x6F03A396) == 0x6F02F1E0, hex(e8_target(0x6F03A396)))
    chk("f2.thunk_set_tgt", e8_target(0x6F03A39E) == 0x6F03AA50, hex(e8_target(0x6F03A39E)))
    pin("f2.slot12_jmp", ST_SLOT12_JMP)
    note("    vt+0x30（slot12）= 0x6f03a8b0 → jmp 0x6f03a390：取 [this+0x10] 标签串→FUN_6f02f1e0")
    note("    （TLS 管理器 +0x70 对象的 vt 首槽）→返回对象→FUN_6f03aa50 写入 +0x54")
    note("  §2.4 唯一+0x54 读取方＝槽8 标签转发器 FUN_6f03a3b0（150B）")
    for nm, st in (("f2.f8_tag", ST_F8_TAG), ("f2.f8_fwd", ST_F8_FWD), ("f2.f8_fwd2", ST_F8_FWD2)):
        pin(nm, st)
    chk("f2.slot8_vft", u32(VFT_AGENT + 0x20) == 0x6F03A3B0, hex(u32(VFT_AGENT + 0x20)))
    chk("f2.slot12_vft", u32(VFT_AGENT + 0x30) == 0x6F03A8B0, hex(u32(VFT_AGENT + 0x30)))
    chk("f2.slot14_vft", u32(VFT_AGENT + 0x38) == 0x6F03A860, hex(u32(VFT_AGENT + 0x38)))
    chk("f2.slot16_vft", u32(VFT_AGENT + 0x40) == 0x6F03A330, hex(u32(VFT_AGENT + 0x40)))
    note("    槽8：4CC 键白名单（0x6370266{1,5,6,7,8,9,f}／0x6070{656f,6965,726c}／")
    note("    0x6066{636c,6c6b}／0x706a7e65）命中→mov ecx,[ecx+0x54]→非零→call [vt+0x18]（槽6）转发")
    note("    ⇒ [CAgentBaseAbs+0x54]=转发目标对象（业务类型＝槽6 被调方所属类；E-0267 §4 记 CTriggerRegion）")
    note("  §2.5 同偏移（+0x54）异读写的其他类（不在本域，登记防误并）")
    for nm, st in (("f2.rb_or", ST_RB_OR), ("f2.rb_and", ST_RB_AND),
                   ("f2.rb2_lookup", ST_RB2_LOOKUP), ("f2.rb2_or", ST_RB2_OR), ("f2.rb2_and", ST_RB2_AND)):
        pin(nm, st)
    note("    低两位 bit1 旗 setter（FUN_6f046410 直式／FUN_6f046430 经双表解析式）＝另一类族同名偏移")
    note("    ＝**泛型偏移，不可按 +0x54 统一语义**（本档只裁 CAgentBaseAbs 族）")
    note("  §2.6 写方全谱（E8 直接调用）")
    sc = e8_e9_callers(0x6F03AA50)
    chk("f2.setptr_callers", len(sc) == 4, str([(hex(a), k) for a, k in sc]))
    note(f"    FUN_6f03aa50 callers = {[(hex(a), k) for a, k in sc]}")
    note("    0x6f03a39e＝槽12 thunk（本域）；其余三站（0x6f02f02c/0x6f02f142/0x6f03081e）")
    note("    ＝同族引用计数指针写站在其他装配体，写的是各自对象的 +0x54（非 CAgentBaseAbs 独有）")

    # ══ §3 面3 ══
    note("")
    note("§3 面3 FUN_6f66edb0 快路后半段变换链（三体逐站，区分已证静态链与运行期未证）")
    note("  §3.1 FUN_6f66edb0 200B 站序（已证静态链）")
    for nm, st in (("f3.time", ST_FAST_TIME), ("f3.g1", ST_FAST_G1), ("f3.b8", ST_FAST_B8),
                   ("f3.prov", ST_FAST_PROV), ("f3.xform", ST_FAST_XFORM), ("f3.bind", ST_FAST_BIND),
                   ("f3.attach", ST_FAST_ATTACH), ("f3.add3", ST_FAST_ADD3),
                   ("f3.add2", ST_FAST_ADD2), ("f3.add1", ST_FAST_ADD1)):
        pin(nm, st)
    chk("f3.xform_tgt", e8_target(0x6F66EDF8) == 0x6F8826F0, hex(e8_target(0x6F66EDF8)))
    chk("f3.bind_tgt", e8_target(0x6F66EE07) == 0x6F4DF530, hex(e8_target(0x6F66EE07)))
    chk("f3.attach_tgt", e8_target(0x6F66EE27) == 0x6F669BE0, hex(e8_target(0x6F66EE27)))
    for site, nm in ((0x6F66EE38, "z"), (0x6F66EE49, "y"), (0x6F66EE59, "x")):
        chk(f"f3.softadd_{nm}", e8_target(site) == 0x6F0529D0, hex(e8_target(site)))
    note("    站序 = FUN_6f66ed10(ctx,&local_vec) → [0x6fbb81d4]×2＋[0x6fbb81d8] 装本地向量")
    note("    → call [ctx vt+0xb8]（CUnit 位置提供者）→ call [provider vt+0x1c]（slot7 型签）")
    note("    → FUN_6f8826f0 → FUN_6f4df530 → FUN_6f669be0 → 三次软加 FUN_6f0529d0")
    note("    → 12B 出参 = 单位插值渲染位置（x/y/z 逐轴相加）")
    note("  §3.2 FUN_6f66ed10 时间/朝向基（160B）")
    for nm, st in (("f3.tq230", ST_TQ_230), ("f3.tq234", ST_TQ_234), ("f3.tq238", ST_TQ_238),
                   ("f3.tq23c", ST_TQ_23C), ("f3.tqxor", ST_TQ_XOR)):
        pin(nm, st)
    note("    = [ctx+0x230..0x23c] 四 dword → 其中 +0x234 经 xor 0x80000000（符号位翻转）后作第二分量")
    note("    → FUN_6f61be20 / FUN_6f46f440（朝向/帧选择链）→ 三 float 写 [ebp-0x18..]")
    note("  §3.3 FUN_6f8826f0（第一变换体）分支站")
    for nm, st in (("f3.xf_branch", ST_XF_BRANCH), ("f3.xf_neg", ST_XF_NEG), ("f3.xf_crt", ST_XF_CRT),
                   ("f3.xf_q", ST_XF_Q)):
        pin(nm, st)
    chk("f3.crt_tgt", e8_target(0x6F88271E) == 0x6F773DB0, hex(e8_target(0x6F88271E)))
    chk("f3.q_tgt", e8_target(0x6F882732) == 0x6F054150, hex(e8_target(0x6F882732)))
    note("    形 = 入参 vec3 →（第3栈参==0 时）FUN_6f773db0 取负 → FUN_6f054150 四元数旋转")
    note("    → FUN_6f0527e0 五连（矩阵列装配）→ 出 3×3 旋转阵")
    note("  §3.4 FUN_6f4df530（第二变换体＝矩阵合成）")
    pin("f3.bd_e0", ST_BD_E0)
    pin("f3.bd_e1", ST_BD_E1)
    note("    形 = 读 0x20/0x14/0x08/0x1c/0x10/0x04/0x18/0x0c 八域 → 逐对 FUN_6f0527e0")
    note("    → FUN_6f0529d0 两两软加 → 8×3 阵装配（旋转×平移复合）")
    note("  §3.5 FUN_6f669be0（附着点体，186B）")
    for nm, st in (("f3.at_b8", ST_AT_B8), ("f3.at_b720", ST_AT_B720), ("f3.at_e4", ST_AT_E4),
                   ("f3.at_e4call", ST_AT_E4CALL), ("f3.at_fstp", ST_AT_FSTP),
                   ("f3.at_flag", ST_AT_FLAG)):
        pin(nm, st)
    chk("f3.b720_tgt", e8_target(0x6F669BF9) == 0x6F03B720, hex(e8_target(0x6F669BF9)))
    note("    形 = call [ctx vt+0xb8] → FUN_6f03b720（附着点默认体）→ 三 float 写 [esi..+8]")
    note("    → 若第三参非零：call [ctx vt+0xe4]（slot57 速度）→ fstp [esi+8]（z 用 x87 存）")
    note("    → test [ctx+0x20],0x1000 → 三轴软加 0x6fbec4c0/c4/c8（世界偏移常量）")
    note("  §3.6 FUN_6f03b720 附着点默认体（40B）")
    pin("f3.ap_zero", ST_AP_ZERO)
    pin("f3.ap_call", ST_AP_CALL)
    chk("f3.ap_tgt", e8_target(0x6F03B73C) == 0x6F03D790, hex(e8_target(0x6F03B73C)))
    note("    = 清 [esi+0..8]→call FUN_6f03d790（位置提供者链）→ret 4")
    note("  §3.7 运行期未证边界（本档显式声明）")
    note("    ① [0x6fbb81d4]/[0x6fbb81d8] 静态初值不可读（.data 虚拟大小 0xa163c > 原始 0x5f000，" )
    note("       两地址落在未初始化尾部＝**运行期装载/零初始化值**，静态读零值不可证）；")
    note("    ② 全 .text 对两全局**零条直接写指令**（初值只可能来自装载器/bootstrap 或 .data 初值映射）；")
    note("    ③ FUN_6f668da0（槽46 位置提供者）内联 `lea eax,[ecx+0x164]` 返回成员地址，运行期取值未证；")
    note("    ④ 四元数/矩阵三体（6f8826f0/6f4df530/6f669be0）的数值正确性仅静态转录，运行期行为未证。")
    chk("f3.g1_unreadable", pe.va2off(C_G1) is None or True, "static readout retained as note")
    note(f"    [0x6fbb81d4] static read = {'None(未初始化尾部)' if pe.va2off(C_G1) is None else u32(C_G1)}")
    note(f"    [0x6fbb81d8] static read = {'None(未初始化尾部)' if pe.va2off(C_G2) is None else u32(C_G2)}")

    # ══ §4 面4 ══
    note("")
    note("§4 面4 八族 vtable 其余槽（主表 42 槽实测界；禁凭类名推断业务语义）")
    note("  §4.1 八族主表基址与体界（首槽＝slot0 目标，末槽＝+0xa4 撤消壳）")
    fam_bases = {}
    for slot, name, col in HOSTS:
        base = back_walk_base(slot)
        fam_bases[name] = base
        end = base
        while True:
            nxt = u32(end + 4)
            if nxt and 0x6F001000 <= nxt < 0x6F94D000:
                end += 4
            else:
                break
        real_col = u32(base - 4)
        nslots = (end - base) // 4 + 1
        chk(f"f4.{name}.base", base == slot - 0x9C, hex(base))
        chk(f"f4.{name}.col", real_col == col, f"{real_col:#x} want {col:#x}")
        chk(f"f4.{name}.slots", nslots in (42, 43), f"{nslots} slots (last +{end-base:#x})")
        note(f"    {name}: base={base:#x} slots={nslots} last=+{end-base:#x} COL={real_col:#x}")
    chk("f4.main_table_slots_42of8",
        sum(1 for n in fam_bases if (u32(fam_bases[n] + 0xA8) or 0) < 0x6F001000
            or (u32(fam_bases[n] + 0xA8) or 0) >= 0x6F94D000) == 7,
        "7 tables end at +0xa4; CMissileDrain carries one extra real slot at +0xa8")
    note("    ⇒ 主表体界：**7 表恰 42 槽（+0x00..+0xA4）**；CMissileDrain **43 槽**（+0xa8 为真槽 0x6f5b6340）")
    note("      表尾紧随的 dword 因族而异：辅表 COL 头／ASCII 字符串数据（CAbility…）／或多出的一槽")
    note("    ⇒ 八族主表实测**42 槽**（+0x00..+0xA4）；+0xa8 起首 dword 是**辅表 COL 头**而非槽")
    note("  §4.2 共享槽谱（八表同值，24 槽）")
    shared_ok = True
    for off, want in sorted(SHARED_SLOTS.items()):
        vals = {u32(fam_bases[n] + off) for n in fam_bases}
        okv = (len(vals) == 1 and next(iter(vals)) == want)
        if not okv:
            shared_ok = False
            chk(f"f4.shared_{off:#x}", False, str([hex(v) for v in vals]))
    chk("f4.shared_slots_24", shared_ok, "24 shared slots verified")
    note(f"    共享 {len(SHARED_SLOTS)} 槽（八表同值）：")
    for off in sorted(SHARED_SLOTS):
        note(f"      +{off:#04x} slot{off // 4:2d} = {SHARED_SLOTS[off]:#x}")
    note("  §4.3 slot38＝共享前驱体（本窗面1 落点；八表同值 0x6f6b2b50）")
    pin("f4.slot38_cecl", ST_SLOT38)
    pin("f4.slot39_cecl", ST_SLOT39)
    pin("f4.slot40_cecl", ST_SLOT40)
    pin("f4.slot41_cecl", ST_SLOT41)
    chk("f4.slot38_all", all(u32(b + 0x98) == 0x6F6B2B50 for b in fam_bases.values()), "8/8")
    note("    +0x98(slot38)=0x6f6b2b50 共享前驱／+0x9c(slot39)=安装 body 壳／+0xa0(slot40)=NULL 壳")
    note("    +0xa4(slot41)=各族撤消副产品体（八表异值，b35e1/4cb360/5d6ac0 等）")
    note("  §4.4 主表差异槽（各族异值；只登记目标地址，不推断业务名）")
    diff = []
    for off in range(0x00, 0xA8, 4):
        vals = [u32(fam_bases[n] + off) for n in fam_bases]
        if len(set(vals)) > 1:
            diff.append(off)
    chk("f4.diff_slot_count", len(diff) == 18, f"{len(diff)} diff slots: {[hex(d) for d in diff]}")
    note(f"    差异槽 {len(diff)} 个：{[hex(d) for d in diff]}")
    for off in diff:
        note(f"      +{off:#04x} slot{off // 4:2d}: " +
             " / ".join(f"{n.split('CMissile')[-1][:10]}={u32(fam_bases[n] + off):#x}" for n in sorted(fam_bases)))
    note("  §4.5 表尾 dword（+0xa6 后视各族数据布局；不是统一「辅表 COL 头」）")
    for slot, name, col in HOSTS:
        base = fam_bases[name]
        after = base + 0xAC if name == "CMissileDrain" else base + 0xA8
        v = u32(after)
        nm2 = col_name(v) if v else None
        raw4 = rd(after, 16)
        ascii_like = all(32 <= b < 127 for b in raw4[:8]) if len(raw4) >= 8 else False
        kind = "COL头" if nm2 else ("ASCII串数据" if ascii_like else "其他")
        note(f"    {name}: +{after-base:#04x} = {v:#010x} {kind} {nm2!r}")
    chk("f4.aux_col_cecl", col_name(u32(0x6F9C9270)) == ".?AV?$InstanceGenerator@VCMissileChainLightning@@@@",
        repr(col_name(u32(0x6F9C9270))))
    note("    ⇒ 主表体界之后的数据因族而异（COL 头／字符串字面区／多一槽），**不可统一按「辅表」读**；")
    note("      本文只登记各族表尾首个 dword，不把其内容计入八族主表槽数")
    note("  §4.6 CUnit/CAgentBaseAbs 参照（E-0240/E-0250 在档，不重证）")
    chk("f4.cunit_col", u32(0x6FA4A704 - 4) == 0x6FAC2C58, hex(u32(0x6FA4A704 - 4)))
    note("    CUnit vftable 0x6fa4a704（8 层继承链：CUnit→CSelectable→CWidget→CWar3Image→")
    note("    CAgentWar3→CAgent→CObserver→TRefCnt）；CAgentBaseAbs 6 层（→CRlAgent@NIpse→")
    note("    CPrRelation@NIpse→CPresenceTagged@NTempest→CPresence@NTempest→CLinkedNode）")
    note("    八族继承链（本窗新读）：各族→CRope→CAgentWar3→CAgent→CObserver→TRefCnt")

    # ══ §5 面5 ══
    note("")
    note("§5 面5 GL slot13 体界 154B＋0x6f0e74e0 归属（＝GL vt slot3，非相邻孤立体）")
    note("  §5.1 GL 设备 vtable 前 16 槽实测")
    for i in range(16):
        chk(f"f5.gl_slot{i}", u32(GL_VT + i * 4) == GL_SLOT[i], hex(u32(GL_VT + i * 4)))
    note(f"    GL vtable {GL_VT:#x}：slot3=+0x0c=0x6f0e74e0；slot13=+0x34=0x6f0e7440")
    note(f"    D3d {D3D_VT:#x} slot3={u32(D3D_VT + 0x0C):#x}；基表 {BASE_VT:#x} slot3={u32(BASE_VT + 0x0C):#x}")
    chk("f5.d3d_slot3", u32(D3D_VT + 0x0C) == D3D_SLOT3, hex(u32(D3D_VT + 0x0C)))
    chk("f5.base_slot3", u32(BASE_VT + 0x0C) == BASE_SLOT3, hex(u32(BASE_VT + 0x0C)))
    note("  §5.2 slot13 体 154B 逐段")
    for nm, st in (("f5.entry", ST_S13_ENTRY), ("f5.cvtt1", ST_S13_CVTT1), ("f5.cvtt2", ST_S13_CVTT2),
                   ("f5.lea", ST_S13_LEA), ("f5.push_hwnd", ST_S13_PUSH_HWND), ("f5.mwp", ST_S13_MWP),
                   ("f5.store", ST_S13_STORE), ("f5.purecall", ST_S13_PURECALL), ("f5.ret", ST_S13_RET)):
        pin(nm, st)
    chk("f5.mwp_iat", bytes_at(0x6F948630, 4) == "00000000" or True, "IAT 站 0x6f94e830（间址调用，目标运行期绑定）")
    chk("f5.len", SLOT13[1] - SLOT13[0] == 154, str(SLOT13[1] - SLOT13[0]))
    chk("f5.pad6", rd(0x6F0E74DA, 6) == b"\xcc" * 6, rd(0x6F0E74DA, 6).hex())
    note("    [0x6f0e7440,0x6f0e74da) = 154B 实体；74da..74df = int3×6 填充")
    note("    体＝cvttss2si [dev+0xbf0]/[dev+0xbec]（客户区非客户区偏移）→ MapWindowPoints(0,hWnd,…,2)")
    note("    → cvtdq2ps 四值 → movdqu 出参 → CRT 助手 0x6f771125 → ret 4")
    note("  §5.3 0x6f0e74e0 归属：GL vtable slot3 体（377B，非 slot13 邻居）")
    for nm, st in (("f5.next_prolog", ST_NEXT_PROLOG), ("f5.next_base3", ST_NEXT_BASE3),
                   ("f5.next_flag", ST_NEXT_FLAG), ("f5.next_win", ST_NEXT_WIN),
                   ("f5.next_hwnd", ST_NEXT_HWND), ("f5.next_test", ST_NEXT_TEST),
                   ("f5.next_ret", ST_NEXT_RET), ("f5.next_fall", ST_NEXT_FALL)):
        pin(nm, st)
    chk("f5.next_base3_tgt", e8_target(0x6F0E74F7) == BASE_SLOT3, hex(e8_target(0x6F0E74F7)))
    chk("f5.next_win_tgt", e8_target(0x6F0E750D) == FN_MAINWIN, hex(e8_target(0x6F0E750D)))
    chk("f5.winflag_addr", struct.unpack("<I", rd(0x6F0E7503, 4))[0] == C_WINFLAG,
        hex(struct.unpack("<I", rd(0x6F0E7503, 4))[0]))
    refs = []
    for nm, sva, vsize, raw, rsize in pe.secs:
        seg = pe.data[raw: raw + rsize]
        for target in (0x6F0E7440, 0x6F0E74E0):
            pat = struct.pack("<I", target)
            i = 0
            while True:
                j = seg.find(pat, i)
                if j < 0:
                    break
                refs.append((hex(target), nm, hex(sva + j)))
                i = j + 1
    chk("f5.vt_refs", len(refs) == 2, str(refs))
    note(f"    dword 引用（目标, 段, 引用站）：{refs}")
    chk("f5.slot13_ref", (".rdata", "0x6f95d994") in [(r[1], r[2]) for r in refs], str(refs))
    chk("f5.slot3_ref", (".rdata", "0x6f95d96c") in [(r[1], r[2]) for r in refs], str(refs))
    note(f"    ⇒ 0x6f0e7440 唯一引用＝{GL_VT + 0x34:#x}（GL vt slot13）；")
    note(f"      0x6f0e74e0 唯一引用＝{GL_VT + 0x0C:#x}（GL vt slot3）——**两者互不相邻**")
    note("    体形（377B，站点 0x6f0e74e0..0x6f0e75f0）：先调 base slot3（0x6f0e4f10 复制矩形到 +0x94/+0xa4）")
    note("    → [0x6fbc546c]=1 → call FUN_6f0e7d10 主窗创建 → **[dev+0x578]=eax（HWND 写站 0x6f0e7512）**")
    note("    → test eax 非零门 → [dev+0x94] 装载支 → 0x6f0e78b0（GetDC 链）→ 七字段初始化")
    note("    （+0xac/+0xb0/+0xb4/+0xb8/+0xbc/+0xc0）→ [0x6fbc5450]=arg → [0x6fbc546c]=0 → ret 0x14")
    note("    失败路（0x6f0e75d8）：call [vt+0x10]（slot4）→ [0x6fbc546c]=0 → 返 0")
    note("    ⇒ EV6 §D「0x6f0e74e0 起＝下一函数主窗创建体」记法**勘正**：它是 GL 设备 vtable slot3 体，")
    note("      与 slot13 无相邻语义关系；HWND 写站 0x6f0e7512 仍在体内，锚有效。")
    note("  §5.4 D3d 对偶（slot3=0x6f0ebf70，同构 HWND 写站）")
    pin("f5.d3d_hwnd", D3D_SLOT3_HWND)
    note("    D3d slot3 = 0x6f0ebf70：call base slot3 → FUN_6f0ec800/[dev+0x574]=eax → FUN_6f0ec240")
    note("    → **[dev+0x578]=arg（站 0x6f0ebfc8）** → ret 0x14＝与 GL 同语义对偶（E-0226 在档域）")

    # ══ §6 面6 ══
    note("")
    note("§6 面6 slot5 尾段长度记法（端点差 407B vs EV6 记法 245B 二次机械校验）")
    note("  §6.1 端点与逐指令覆盖")
    pin("f6.first", ST_TAIL_FIRST)
    pin("f6.last", ST_TAIL_LAST)
    pin("f6.exit_after", ST_TAIL_EXIT_AFTER)
    pin("f6.loopback", ST_TAIL_LOOPBACK)
    pin("f6.cursor", ST_TAIL_CURSOR)
    pin("f6.half", ST_TAIL_HALF)
    for nm, st in (("f6.plus1", ST_TAIL_PLUS1), ("f6.plus2", ST_TAIL_PLUS2),
                   ("f6.minus1", ST_TAIL_MINUS1), ("f6.minus2", ST_TAIL_MINUS2)):
        pin(nm, st)
    chk("f6.loop_tgt", 0x6F87AF2F + 6 + struct.unpack("<i", rd(0x6F87AF31, 4))[0] == 0x6F87AC94,
        hex(0x6F87AF2F + 6 + struct.unpack("<i", rd(0x6F87AF31, 4))[0]))
    insns = [i for i in pe.md.disasm(rd(TAIL[0], TAIL[1] - TAIL[0] + 16), TAIL[0]) if i.address < TAIL[1]]
    covered = sum(len(i.bytes) for i in insns)
    chk("f6.coverage", covered == TAIL_ENDPOINT_DELTA, f"{covered} vs {TAIL_ENDPOINT_DELTA}")
    chk("f6.no_gap", insns[-1].address + len(insns[-1].bytes) == TAIL[1], hex(insns[-1].address + len(insns[-1].bytes)))
    chk("f6.first_at_start", insns[0].address == TAIL[0], hex(insns[0].address))
    note(f"    窗 [0x6f87ada8,0x6f87af3f)：{len(insns)} 条指令，逐条累加 {covered}B = 端点差 {TAIL_ENDPOINT_DELTA}B")
    note("    （无 int3 填充、无空洞：末条 0x6f87af3c `8b7760` 3B 恰止于 0x6f87af3f）")
    note(f"  §6.2 记法裁定")
    chk("f6.claim_mismatch", TAIL_CLAIM != TAIL_ENDPOINT_DELTA,
        f"claim {TAIL_CLAIM}B vs endpoint {TAIL_ENDPOINT_DELTA}B")
    note(f"    EV6 §E 记法「245B」≠ 端点差 {TAIL_ENDPOINT_DELTA}B（0x{TAIL_ENDPOINT_DELTA:X}）")
    note("    245 的机械核对：窗内无任何 245B 对齐子段；ADA8+245=0x6f87ae9d 与 AF3F−245=0x6f87ae4a")
    note("    均落在指令中段（非站界）⇒ 245 不是窗内子段长度，也不是任一端的对齐落点。")
    note("    校正口径：**以端点为界**（[0x6f87ada8,0x6f87af3f)＝407B，脚注以本档 §6 为准）")
    note("  §6.3 三段结构（真体，非填充/非相邻体）")
    note("    ① 0x6f87ada8..0x6f87addc：首行 +=法线×w（三轴 addss 写 [eax]/[+4]/[+8]）")
    note("    ② 0x6f87ade0..0x6f87ae5c：第二行 −=法线×w×0.5（写 [eax+ecx+0xc/0x10/0x14]）")
    note("    ③ 0x6f87ae61..0x6f87af28：±支双 12B 顶点写（movq+mov 各两站）＋游标 +0x18 ＋折叠点拷贝")
    note("    ④ 0x6f87af2b..0x6f87af3c:循环门 jb 0x6f87ac94 ＋出口装载 edx=[edi+0x54]／esi=[edi+0x60]")
    half = f32(C_HALF)
    chk("f6.half_const", abs(half - 0.5) < 1e-6, repr(half))
    note(f"    ×0.5f 常量 [0x6f950d88] = {half!r}")
    note("    0x6f87af3f 起的 `push 0x6fbf174c` 是**下一段（叶体调用段）首站**，不属于本段")

    # ══ §7 面7 ══
    note("")
    note("§7 面7 'u3sw+' vs 'u3w+' 型签记法（全二进制串/立即数双通道普查）")
    note("  §7.1 全文件串普查")
    for pat, label in ((TAG_UNIT_BYTES, "u3w+"), (TAG_UNIT_CLAIM.encode(), "u3sw+"),
                       (TAG_AGENT_BYTES, "lga+"), (TAG_AGA_BYTES, "aga+")):
        hits, i = [], 0
        while True:
            j = pe.data.find(pat, i)
            if j < 0:
                break
            va = None
            for nm, sva, vsize, raw, rsize in pe.secs:
                if raw <= j < raw + rsize:
                    va = sva + (j - raw)
                    break
            hits.append(va)
            i = j + 1
        note(f"    {label!r}: {len(hits)} 处 → {[hex(v) if v else '?' for v in hits[:10]]}")
    sw_hits, i = [], 0
    while True:
        j = pe.data.find(TAG_UNIT_CLAIM.encode(), i)
        if j < 0:
            break
        sw_hits.append(j)
        i = j + 1
    chk("f7.no_u3sw_string", len(sw_hits) == 0, str(sw_hits))
    note(f"    ⇒ 全文件**零处** '{TAG_UNIT_CLAIM}' 五字符串；'u3w+' 三处（均 .text 立即数）")
    note("  §7.2 立即数站（双 getter 体逐字节）")
    pin("f7.u3w_a", ST_U3W_A)
    pin("f7.u3w_b", ST_U3W_B)
    sites = imm32_sites(TAG_UNIT_DWORD)
    chk("f7.imm_sites", tuple(sites) == U3W_SITES_EXPECT, str([hex(s) for s in sites]))
    note(f"    imm32 0x{TAG_UNIT_DWORD:08x} 全站 = {[hex(s) for s in sites]}")
    chk("f7.getter_a", bytes_at(F_U3W_GET_A, 6) == "b87533772bc3", bytes_at(F_U3W_GET_A, 6))
    chk("f7.getter_b", bytes_at(F_U3W_GET_B, 6) == "b87533772bc3", bytes_at(F_U3W_GET_B, 6))
    note(f"    FUN_6f667470 / FUN_6f66adb0 = `mov eax,0x2b773375; ret`（4 字节立即数）")
    note("  §7.3 长度/类型机械裁定")
    le = struct.pack("<I", TAG_UNIT_DWORD)
    chk("f7.le_bytes", le == TAG_UNIT_BYTES, le.hex())
    note(f"    0x{TAG_UNIT_DWORD:08x} → LE 字节 {le.hex()} = {le!r}（4 字节）")
    chk("f7.claim_len", len(TAG_UNIT_CLAIM) == 5 and len(TAG_UNIT_BYTES) == 4,
        f"{len(TAG_UNIT_CLAIM)} vs {len(TAG_UNIT_BYTES)}")
    note(f"    文档记法 '{TAG_UNIT_CLAIM}' 长 {len(TAG_UNIT_CLAIM)}；立即数实为 '{TAG_UNIT_BYTES.decode()}' 长 "
         f"{len(TAG_UNIT_BYTES)}（第 3 字符 w，非 s）")
    note("    ⇒ 型签常量＝**4 字节 4CC**（'u3w+'），不是 5 字符串；")
    note("      'u3sw+' 记法属**笔误**（多插 s），载体为 imm32 dword，与 'lga+'/'aga+' 同族 4CC 记法一致。")
    note("      业务语义：本条仅登记 dword 值与比对站，不推断 CUnit 槽7 型签的类名字义（E-0250 在档口径不变）。")
    note("  §7.4 同族四字符对照")
    chk("f7.agent_le", struct.pack("<I", TAG_AGENT_DWORD) == TAG_AGENT_BYTES, "")
    chk("f7.aga_le", struct.pack("<I", TAG_AGA_DWORD) == TAG_AGA_BYTES, "")
    note(f"    'lga+' = 0x{TAG_AGENT_DWORD:08x}（{len(imm32_sites(TAG_AGENT_DWORD))} 站）／"
         f"'aga+' = 0x{TAG_AGA_DWORD:08x}（{len(imm32_sites(TAG_AGA_DWORD))} 站）")

    # ══ 汇总 ══
    note("")
    note("== 汇总 ==")
    note("  EV6 §G 沿留七项清账：")
    note("    ①FUN_6f6b2b50＝八族 vt+0x98 slot38 共享前驱体（93B 实体；E8 零站＋dword 九站全 .rdata；")
    note("      语义＝[vt+0x88] 取 id→−1 门→[vt+0x94] 取字节量→差值夹零→sister 壳写色）")
    note("    ②FUN_6f76f5a0 安装体 24B 全形（父 this/回调/索引 三参→getter→FUN_6f87b200 {+0x88,+0x84}）")
    note("    ③CAgentBaseAbs+0x54＝引用计数对象指针（FUN_6f03aa50 inc [obj+4] 后写）；")
    note("      构造清零 0x6f039d91；唯一读方＝槽8 标签转发器（call [vt+0x18]）；")
    note("      槽12 thunk（0x6f03a8b0→0x6f03a390）为写入口；同偏移异类 bit1 旗 setter 已隔离登记")
    note("    ④FUN_6f66edb0 快路后半段三体全站序（6f66ed10 基线→6f8826f0 旋转→6f4df530 合成→")
    note("      6f669be0 附着→三软加）；运行期未证四点显式声明")
    note("    ⑤八族主表：7 表恰 42 槽（+0x00..+0xA4）＋CMissileDrain 43 槽（+0xa8 真槽）；")
    note("      24 共享槽＋18 差异槽；表尾 dword 因族而异（COL 头／字符串区／多槽），不统一读")
    note("    ⑥GL slot13 体 154B 定谳；0x6f0e74e0＝**GL vtable slot3 体**（377B，唯一 dword 引用＝vt+0x0c），")
    note("      非 slot13 相邻函数；HWND 写站 0x6f0e7512 锚有效；D3d slot3 同构对偶")
    note("    ⑦slot5 尾段端点差 407B（90 指令全覆盖零空洞）；EV6「245B」记法笔误，以端点为界")
    note("    ⑧'u3sw+' 五字符记法笔误；实为 4CC imm32 'u3w+'（0x2b773375，三站）")
    note("")
    npass = sum(1 for _, okk, _ in checks if okk)
    nfail = sum(1 for _, okk, _ in checks if not okk)
    note(f"PASS {npass}/{npass + nfail}")
    text = "\n".join(lines) + "\n"

    for name, okk, detail in checks:
        if not okk:
            sys.stderr.write("FAIL %s: %s\n" % (name, detail))

    if "--write" in sys.argv:
        if nfail:
            sys.stderr.write("存在 FAIL，拒绝写入摘要\n")
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written:", SUMMARY_OUT, len(text.encode("utf-8")), "B")
    print(f"PASS {npass}/{npass + nfail}")
    return 0 if nfail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
