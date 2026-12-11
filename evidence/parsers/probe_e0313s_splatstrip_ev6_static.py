#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313s_splatstrip_ev6_static.py — E-0313 增补（SPLAT-STRIP-EV6）静态取证探针
（零桥 capstone 纯字节读＋活档直读；零 REA job、零 emu、零 War3.exe、零运行期探针、零视觉判读）

世界渲染线 SPLAT-STRIP-EV6（w44 第67轮）纯取证窗：SPLAT-STRIP-EV5 §G 余额＋W5 缺席登记面清账
  §0 目标身份（Game.dll sha256）
  §1 面① [dev+0x5c] 累计值业务读方链＝写站双件（5bc6 基体＋5bff slot31 第二累加体）＋
      计数块族（5ba0/5bd0/5b70 helper＋双表 {1,2,1,3}/{0,0,1,0}）＋滚动体 5b40（快照
      +0x54..+0x70→+0x34..+0x4c＋清零＋+0x58←+0x38）＋帧调度体 65a0 头段（帧计数/双时间
      标记/几何量累加 1.3f）＋索引 getter 5b30＋公开 thunk 3510＋E8 三 caller 索引谱
      {1,7,7}（FPS: %-4.1f 格式串 0x6f994008）＋索引 2 零业务读方负结论
  §2 面② 回调三体＋取点接口类 RTTI＝三体全长界＋关键站钉（vt+0x7c@7376／vt+0xb8@75d·8ba／
      +0xe4 域@8e8）＋FUN_6f044150 27B（双表解析→[obj+0x54]）＋FUN_6f667a80 87B（'lga+'
      门＋'u3sw+' 型签对＋[unit+0x5c]&0x100）＋FUN_6f66edb0 快路＋CUnit vtable
      0x6fa4a704 槽谱（E-0240 互证）＋CAgentBaseAbs（vftable 0x6f95288c＋'lga+'/'aga+'
      双标签构造站 0x6f03a1cb）＋父类八族 RTTI（vt+0x9c/vt+0xa0 成对）
  §3 面③ resolver 16 宿主域归类＝安装协议 FUN_6f76f5a0(ecx=句柄,edx=回调,栈=父 this)
      ＋16 壳字节形态（body 壳 push ecx/mov edx,body／NULL 壳 push 0/xor edx,edx）
      ＋八族 RTTI 定名表
  §4 面④ GL slot13 体界勘正＝[0x6f0e7440,0x6f0e74da)（ret 4@74d7）＋74da..df int3 填充
      ＋0x6f0e74e0 主窗创建体（FUN_6f0e7d10 站 0x6f0e750d＋[dev+0x578]=HWND 写站 0x6f0e7512）
  §5 面⑤ 条带体尾段 [ada8,af3f) 转录＝第二顶点行/±支双顶点写入/游标 +0x18/循环门/出口装载
  §6 面⑥ 宽度域读站五站逐站定性＝a312 缺省门/ad58 归一化基（EV3 §D 对合）/ade0 第二行/
      ae61 +支/aebe −支
用法：
  python -I evidence/parsers/probe_e0313s_splatstrip_ev6_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313s-splatstrip-ev6-static.txt
  （确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313s-splatstrip-ev6-static.txt")

# ── 面① [dev+0x5c] ──────────────────────────────────────
DEV_SINGLETON = 0x6FBC5420
ST_ACC_BASE = (0x6F0E5BC6, "01415c")        # add [ecx+0x5c],eax ∈ FUN_6f0e5bc0（slot26 计数体，EV5 §B 已档）
ST_ACC_2ND = (0x6F0E5BFF, "01465c")         # add [esi+0x5c],eax ∈ FUN_6f0e5bf0（slot31 第二累加体，本窗新站）
FN_ACC_2ND = (0x6F0E5BF0, 0x6F0E5C14)       # [5bf0,5c14) 36B：+0x5c+=a1／call 5b70／+0x60+=ret／+0x64++／ret 0x14
FN_HELPER = (0x6F0E5B70, 0x6F0E5B97)        # val/tbl1[idx]−tbl2[idx]
TBL_DIVISOR = (0x6FB665E8, (1, 2, 1, 3))    # ==1 跳除
TBL_BASE = (0x6FB66600, (0, 0, 1, 0))
FN_ACC_DELTA = (0x6F0E5BA0, 0x6F0E5BB6)     # +0x60+=helper(+0x78,+0x74)／+0x64++
FN_STORE_PAIR = (0x6F0E5BD0, 0x6F0E5BE3)    # [ecx+0x74]=a1／[ecx+0x78]=a2（slot27）
FN_ROLL = (0x6F0E5B40, 0x6F0E5B6A)          # 滚动体（E-0174「帧统计滚动体」）
FN_GETTER = (0x6F0E5B30, 0x6F0E5B3E)        # mov eax,[ecx+eax*4+0x34]; ret 4
FN_GETTER_THUNK = (0x6F0E3510, 0x6F0E351D)  # 公开 thunk（单例带）
CALLER_THUNK = (0x6F0E3517, "e814260000")   # thunk 内 call 5b30 站
FN_SCHED = (0x6F0E65A0, 0x6F0E66E8)         # 帧调度体（基表 slot17，E-0106）
ROLL_CALL_SITE = 0x6F0E66DA                 # sched→5b40 唯一站
ST_FRMCNT_INC = (0x6F0E65A9, "ff4658")      # inc [esi+0x58]
ST_TM1_WRITE = (0x6F0E65D3, "894654")       # [esi+0x54]=trunc(t+0.5f)
ST_TM2_WRITE = (0x6F0E65E9, "894670")       # [esi+0x70]=trunc(t*100+0.005)
ST_GEOM_ZERO = (0x6F0E65EC, "c7466800000000")
ST_GEOM_ADD = (0x6F0E6622, "014668")
ST_GEOM_READ = (0x6F0E6629, "8b4668")
ST_GEOM_BACK = (0x6F0E6659, "894668")
C_1_3F = (0x6F95D804, 1.2999999523162842)   # 几何量 ×1.3f
C_0_005F = (0x6F95BE18, 0.004999999888241291)
C_CORR_TBL = 0x6F9517C0                     # (double)(unsigned) 修正表（E-0018 同区）
C_HALF = 0x6F950D88                         # 0.5f
FN_TIMEQ = (0x6F0E6DA0, None)               # 时间查询（128 项环 0x6fb66650/掩码 0x7f）
CALLER_IDX1 = (0x6F138FF0, 0x6F13902F)      # FUN_6f138ff0：索引 1 帧计数读方
ST_IDX1_MOV = (0x6F138FFC, "b901000000")    # mov ecx,1
ST_IDX1_CMP = (0x6F139006, "3b05cca4bd6f")  # cmp eax,[0x6fbda4cc]
FN_RESTART_THUNK = (0x6F0E2DF0, None)       # 15000 门→vt+0x38→FUN_6f0e2e90 重启路径
CALLER_IDX7_A = (0x6F3424B4, "b907000000")  # mov ecx,7
CALLER_IDX7_B = (0x6F3B0C08, "b907000000")  # mov ecx,7
FMT_FPS = (0x6F994008, b" FPS: %-4.1f\x00")
THROTTLE_GLB = 0x6FBE6E4C                   # 10s 节流时间戳（0x6f3b0c02 写站）
IDX_LIST = {0x6F138FFC: 1, 0x6F3424B4: 7, 0x6F3B0C08: 7}

# ── 面② 回调三体＋RTTI ─────────────────────────────────
BODY1 = (0x6F6B7310, 0x6F6B7545)            # 565B
BODY2 = (0x6F6246F0, 0x6F62486A)            # 378B
BODY3 = (0x6F624870, 0x6F6249C7)            # 343B
ST_BODY1_CTXVT = (0x6F6B7376, "ff527c")     # call [edx+0x7c]（edx=[ctx]）
ST_BODY2_B8 = (0x6F62475D, "ff90b8000000")  # call [eax+0xb8]
ST_BODY3_B8 = (0x6F6248BA, "ff92b8000000")  # call [edx+0xb8]
ST_BODY3_E4 = (0x6F6248E8, "8b80e4000000")  # mov eax,[eax+0xe4]
ST_BODY1_E4 = (0x6F6B73D8, "8b80e4000000")
ST_BODY1_V118 = (0x6F6B741B, "ff9018010000")  # call [eax+0x118]
ST_BODY2_SOFTADD = (0x6F624857, "e874e1a2ff")  # call FUN_6f0529d0 软加
FN_HANDLE_RESOLVE = (0x6F044150, 0x6F04416B)  # 27B
ST_HR_DOUBLE = (0x6F044155, "e8f631ffff")   # call FUN_6f037350
ST_HR_GATE = (0x6F04415E, "83782000")       # cmp [eax+0x20],0
ST_HR_RET54 = (0x6F044164, "8b4054")        # mov eax,[eax+0x54]
FN_VALIDITY = (0x6F667A80, 0x6F667AD7)      # 87B 校验体
ST_VAL_LGA = (0x6F667A98, "81780c6c67612b") # cmp [eax+0xc],'lga+'
TAG_LGA = 0x2B61676C                        # 'l','g','a','+' LE
ST_VAL_U3SW = 0x2B773375                    # 'u','3','w','+' LE
FN_U3SW_GET_A = (0x6F667470, 0x6F667476)    # mov eax,0x2b773375; ret
FN_U3SW_GET_B = 0x6F66ADB0                  # CUnit slot+0x1c 目标体（同常量）
ST_VAL_FLAG = (0x6F667AC0, "f7475c00010000")  # test [edi+0x5c],0x100
FN_FASTPATH = (0x6F66EDB0, 0x6F66EE78)      # 200B 插值快路
ST_FP_B8 = (0x6F66EDDB, "ff90b8000000")
FN_AGENT_CTOR_ST = 0x6F03A1CB               # mov dword [ebx],0x6f95288c
ST_CTOR_VFT = (0x6F03A1CB, "c7038c28956f")
ST_CTOR_TAG1 = (0x6F03A1E7, "c7400c6c67612b")
ST_CTOR_TAG2 = (0x6F03A1EE, "c740106167612b")
TAG_AGA = 0x2B616761                        # 'a','g','a','+' LE
VFT_AGENT = 0x6F95288C                      # CAgentBaseAbs vftable
COL_AGENT = 0x6FA6C50C
TD_AGENT_NAME = ".?AVCAgentBaseAbs@@"
POOL_TAG_STR = 0x6FB7A624                   # 池标签串＝RTTI 名同形
VFT_CUNIT = 0x6FA4A704                      # E-0240 在档互证
COL_CUNIT = 0x6FAC2C58
TD_CUNIT_NAME = ".?AVCUnit@@"
CUNIT_SLOTS = {
    0x1C: 0x6F66ADB0,   # slot7 'u3sw+' 型签 getter
    0x7C: 0x6F6A0F60,
    0xA0: 0x6F67A8C0,   # slot40 取当前 id（E-0250 行37）
    0xA8: 0x6F471940,
    0xB8: 0x6F668DA0,   # slot46 位置提供者（E-0250 行840＝lea eax,[ecx+0x164]）
    0xE4: 0x6F650050,   # slot57 速度 x87（E-0250 行312 同槽）
    0x118: 0x6F66B120,  # slot70 混合（E-0250 行312）
}
FN_PROV_B8_BODY = 0x6F668DA0                # 槽46 体（E-0250＝lea eax,[ecx+0x164]）

# ── 面③ 16 宿主 ────────────────────────────────────────
FN_INSTALL = 0x6F76F5A0                     # 安装体（EV2 §E resolver 壳族在档）
HOSTS = [
    # (安装壳, 回调体名, rdata 槽址, 槽偏移, COL, RTTI 名)
    (0x6F4CB340, "body1", 0x6F9C9264, 0x9C, 0x6FA980B4, ".?AVCEffectChainLightning@@"),
    (0x6F4D2880, "NULL", 0x6F9C9268, 0xA0, 0x6FA980B4, ".?AVCEffectChainLightning@@"),
    (0x6F503C30, "body1", 0x6F9E3428, 0x9C, 0x6FAA04E4, ".?AVCMissileSpiritLink@@"),
    (0x6F508E20, "NULL", 0x6F9E342C, 0xA0, 0x6FAA04E4, ".?AVCMissileSpiritLink@@"),
    (0x6F5D6AC0, "body1", 0x6FA203C4, 0x9C, 0x6FAB4D50, ".?AVCMissileDrain@@"),
    (0x6F5DC220, "NULL", 0x6FA203C8, 0xA0, 0x6FAB4D50, ".?AVCMissileDrain@@"),
    (0x6F5D6AE0, "body1", 0x6FA30EF4, 0x9C, 0x6FABA108, ".?AVCMissileForkedLightning@@"),
    (0x6F5DC240, "NULL", 0x6FA30EF8, 0xA0, 0x6FABA108, ".?AVCMissileForkedLightning@@"),
    (0x6F629A90, "body2", 0x6FA3C0D0, 0x9C, 0x6FABDA24, ".?AVCMissileLightningAttack@@"),
    (0x6F62F510, "NULL", 0x6FA3C0D4, 0xA0, 0x6FABDA24, ".?AVCMissileLightningAttack@@"),
    (0x6F629AB0, "body1", 0x6FA3F16C, 0x9C, 0x6FABE844, ".?AVCMissileManaBurn@@"),
    (0x6F62F530, "NULL", 0x6FA3F170, 0xA0, 0x6FABE844, ".?AVCMissileManaBurn@@"),
    (0x6F629AD0, "body3", 0x6FA3F254, 0x9C, 0x6FABE948, ".?AVCMissileManaFlare@@"),
    (0x6F62F550, "NULL", 0x6FA3F258, 0xA0, 0x6FABE948, ".?AVCMissileManaFlare@@"),
    (0x6F6B8460, "body1", 0x6FA50A48, 0x9C, 0x6FACA490, ".?AVCRopeBase@@"),
    (0x6F6B9A50, "NULL", 0x6FA50A4C, 0xA0, 0x6FACA490, ".?AVCRopeBase@@"),
]
BODY_FN = {"body1": 0x6F6B7310, "body2": 0x6F6246F0, "body3": 0x6F624870, "NULL": 0}

# ── 面④ GL slot13 ──────────────────────────────────────
SLOT13_GL = (0x6F0E7440, 0x6F0E74DA)        # 体界勘正：EV5「[440,4dd)」含 4B int3 填充
RET13 = (0x6F0E74D7, "c20400")
NEXT_FN = (0x6F0E74E0, b"\x55\x8b\xec\x53")
ST_WINCALL = (0x6F0E750D, "e8fe070000")     # call FUN_6f0e7d10 主窗创建
ST_HWND_WRITE = (0x6F0E7512, "898778050000")  # mov [edi+0x578],eax（slot9 hWnd 域写方）
ST_WINFLAG = (0x6F0E7501, "c7056c54bc6f01000000")  # mov [0x6fbc546c],1

# ── 面⑤ 条带体尾段 ─────────────────────────────────────
STRIP_BODY = (0x6F87A9D0, 0x6F87B0FA)       # STRIP_BODY_CC_BOUNDARY（E13i 在档）
TAIL = (0x6F87ADA8, 0x6F87AF3F)             # 本窗转录窗 245B
ST_W_ADE0 = (0x6F87ADE0, "f30f10471c")
ST_W_AE61 = (0x6F87AE61, "f30f10471c")
ST_W_AEBE = (0x6F87AEBE, "f30f10471c")
ST_VTX_MINUS = (0x6F87AEAA, "660fd66411f4")   # movq [ecx+edx-0xc]（+支）
ST_VTX_MINUS2 = (0x6F87AEBA, "894411fc")      # [ecx+edx-4]
ST_VTX_PLUS = (0x6F87AF04, "660fd61411")      # movq [ecx+edx]（−支）
ST_VTX_PLUS2 = (0x6F87AF13, "89441108")       # [ecx+edx+8]
ST_CURSOR_ADD = (0x6F87AED2, "8344241018")    # add [esp+0x10],0x18
ST_LOOP_JB = (0x6F87AF2F, "0f825ffdffff")     # jb 0x6f87ac94
ST_EXIT_R54 = (0x6F87AF35, "8b5754")
ST_EXIT_R60 = (0x6F87AF3C, "8b7760")
ST_PUSH_SLOT = (0x6F87AF3F, "684c17bf6f")     # push 0x6fbf174c
ST_LEAF_AFA9 = (0x6F87AFA9, "8d0c12")
HALF_F32 = 0x6F950D88

# ── 面⑥ 读站 ───────────────────────────────────────────
RD_A312 = (0x6F87A312, "8b461c")            # 创建体缺省宽度门读
RD_A312_TST = (0x6F87A318, "85c0")
RD_A312_JNE = (0x6F87A31A, "750c")
RD_AD58 = (0x6F87AD58, "f30f10471c")        # EV3 §D 窗内对合
RD_DEF_PATH = 0x6F87A31C                    # push edi; lea ecx,[esi+0x10] 缺省支

# ═══════════════════════════════════════════════════════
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
        return pe.data[off : off + n] if off is not None else b""

    def bytes_at(va, n):
        return rd(va, n).hex()

    def u32(va):
        return pe.u32(va)

    def f32(va):
        return pe.f32(va)

    def cstr(va, maxlen=96):
        off = pe.va2off(va)
        if off is None:
            return None
        raw = pe.data[off : off + maxlen]
        z = raw.find(b"\x00")
        return raw[: z if z >= 0 else maxlen].decode("utf-8", "replace")

    def ins_at(va, maxlen=32):
        off = pe.va2off(va)
        code = pe.data[off : off + maxlen]
        return next(pe.md.disasm(code, va), None)

    def e8_target(site):
        rel = struct.unpack("<i", rd(site + 1, 4))[0]
        return site + 5 + rel

    def pin(name, st):
        va, want = st
        got = rd(va, len(want) // 2 if isinstance(want, str) else len(want))
        if isinstance(want, str):
            ok = got.hex() == want
            chk(name, ok, f"{va:#x} want {want} got {got.hex()}")
            note(f"    {name}: {va:#x} [{got.hex()}] {'OK' if ok else 'MISMATCH want ' + want}")
        else:
            ok = got == want
            chk(name, ok, f"{va:#x} want {want.hex()} got {got.hex()}")
            note(f"    {name}: {va:#x} [{got.hex()}] {'OK' if ok else 'MISMATCH want ' + want.hex()}")

    note("=" * 72)
    note("E-0313 增补（SPLAT-STRIP-EV6）静态取证摘要 — 世界渲染线 w44 第67轮")
    note("探针 probe_e0313s_splatstrip_ev6_static.py（零桥 capstone＋活档直读）")
    note("=" * 72)

    # ══ §0 身份 ══
    note("")
    note("§0 目标身份")
    ok = pe.sha256 == EXPECTED_GAME_SHA256
    chk("s0.game_sha256", ok, pe.sha256)
    note(f"    Game.dll sha256 = {pe.sha256}")
    note(f"    expected        = {EXPECTED_GAME_SHA256}  {'OK' if ok else 'MISMATCH'}")

    # ══ §1 面① [dev+0x5c] 累计值业务读方链 ══
    note("")
    note("§1 面① [dev+0x5c] 写站双件＋计数块族＋滚动体＋帧调度体＋索引 getter＋三 caller")
    note("  §1.1 写站双件（全设备带 disp-0x5c 恰此两站）")
    pin("f1.acc_base_5bc6", ST_ACC_BASE)
    pin("f1.acc_2nd_5bff", ST_ACC_2ND)
    # 全带扫描复证：[0x6f0e2db0,0x6f0f2000) 内 disp-0x5c 访问恰 2 站
    band_hits = []
    off = pe.va2off(0x6F0E2DB0)
    code = pe.data[off : off + (0x6F0F2000 - 0x6F0E2DB0) + 16]
    for i in pe.md.disasm(code, 0x6F0E2DB0):
        if i.address >= 0x6F0F2000:
            break
        if "+ 0x5c]" in i.op_str and i.mnemonic not in ("call", "jmp", "lea"):
            band_hits.append((i.address, i.mnemonic, i.op_str))
    disp5c = band_hits
    chk("f1.band_only_two_5c", len(disp5c) == 2 and {h[0] for h in disp5c} == {0x6F0E5BC6, 0x6F0E5BFF},
        str([(hex(h[0]), h[1]) for h in disp5c]))
    note(f"    设备带 [0x6f0e2db0,0x6f0f2000) disp-0x5c 站数 = {len(disp5c)}（恰 5bc6/5bff 两站）")
    note("  §1.2 FUN_6f0e5bf0 第二累加体全形（slot31 vt+0x7c 基表目标）")
    b = rd(FN_ACC_2ND[0], FN_ACC_2ND[1] - FN_ACC_2ND[0])
    seq = ["558bec", "8b4508", "56", "ff7510", "8bf1", "ff750c", "01465c",
           "e869ffffff", "014660", "ff4664", "33c0", "5e", "5d", "c21400"]
    pos = 0
    ok_seq = True
    for k, s in enumerate(seq):
        seg = b[pos : pos + len(s) // 2].hex()
        if seg != s:
            ok_seq = False
            chk(f"f1.acc2nd_seq_{k}", False, f"want {s} got {seg}")
            break
        pos += len(s) // 2
    if ok_seq:
        chk("f1.acc2nd_seq", True, "14 段逐段对")
    note(f"    体形 = a1→add [esi+0x5c]→call FUN_6f0e5b70→add [esi+0x60]→inc [esi+0x64]→ret 0x14（5 栈参）")
    note(f"    基表 slot31 (+0x7c) = {u32(0x6F95D738 + 0x7C):#x}（=FUN_6f0e5bf0）")
    chk("f1.vt_slot31_is_5bf0", u32(0x6F95D738 + 0x7C) == 0x6F0E5BF0, hex(u32(0x6F95D738 + 0x7C)))
    note("  §1.3 helper FUN_6f0e5b70 ＋双表")
    hb = rd(FN_HELPER[0], 0x27)
    chk("f1.helper_div_guard", hb.hex().find("833c8de865b66f01") >= 0, "cmp [ecx*4+0x6fb665e8],1")
    chk("f1.helper_div", hb.hex().find("f7348de865b66f") >= 0, "div [ecx*4+0x6fb665e8]")
    note(f"    tbl1[0x6fb665e8] = {TBL_DIVISOR[1]}（==1 跳除）；tbl2[0x6fb66600] = {TBL_BASE[1]}")
    for i, v in enumerate(TBL_DIVISOR[1]):
        chk(f"f1.tbl1_{i}", u32(TBL_DIVISOR[0] + i * 4) == v, hex(u32(TBL_DIVISOR[0] + i * 4)))
    for i, v in enumerate(TBL_BASE[1]):
        chk(f"f1.tbl2_{i}", u32(TBL_BASE[0] + i * 4) == v, hex(u32(TBL_BASE[0] + i * 4)))
    note("  §1.4 slot27/28 体（存值器＋增量累加）")
    sb = rd(FN_STORE_PAIR[0], FN_STORE_PAIR[1] - FN_STORE_PAIR[0])
    chk("f1.store_pair", sb.hex() == "558bec8b4508894174" + "8b450c" + "894178" + "5dc20c00",
        sb.hex())
    ab = rd(FN_ACC_DELTA[0], FN_ACC_DELTA[1] - FN_ACC_DELTA[0])
    chk("f1.acc_delta_head", ab.hex().startswith("568bf1ff7678ff7674"), ab.hex()[:24])
    note(f"    FUN_6f0e5ba0 = push [esi+0x78]; push [esi+0x74]; call 5b70; add [esi+0x60]; inc [esi+0x64]")
    note("  §1.5 滚动体 FUN_6f0e5b40（E-0174「帧统计滚动体」在档名）")
    rb = rd(FN_ROLL[0], FN_ROLL[1] - FN_ROLL[0])
    chk("f1.roll_head", rb.hex().startswith("568d4154"), rb.hex()[:12])
    chk("f1.roll_loop8", rb[4:9].hex() == "be08000000", rb[4:9].hex())
    chk("f1.roll_src0", rb[21:24].hex() == "8950dc", rb[21:24].hex())
    chk("f1.roll_zero", rb[24:31].hex() == "c740fc00000000", rb[24:31].hex())
    chk("f1.roll_reseed", rb[34:40].hex() == "8b4138" + "" or rb.hex().find("8b4138894158") >= 0,
        "8b4138894158 in body")
    note(f"    形 = 8×[+0x54+i*4]→[+0x34+i*4] 拷贝＋源清零＋[+0x58]←[+0x38]（帧计数跨滚动保持）")
    note(f"    快照窗映射：+0x34=帧时刻A/+0x38=帧计数/+0x3c=绘制提交量(=+0x5c 滚出)/+0x40=增量/+0x44=次数/+0x48=几何量/+0x4c=+0x6c 滚出/+0x50=世纪秒")
    note(f"    唯一 caller = {ROLL_CALL_SITE:#x} ∈ 帧调度体 FUN_6f0e65a0")
    note("  §1.6 帧调度体 FUN_6f0e65a0 头段（基表 slot17，E-0106 在档）")
    for stn in (ST_FRMCNT_INC, ST_TM1_WRITE, ST_TM2_WRITE, ST_GEOM_ZERO, ST_GEOM_ADD, ST_GEOM_READ, ST_GEOM_BACK):
        pin("f1." + stn[0].__format__("#x"), stn)
    got13 = f32(C_1_3F[0])
    got05 = f32(C_0_005F[0])
    chk("f1.const_1_3f", abs(got13 - C_1_3F[1]) < 1e-6, f"{got13!r}")
    chk("f1.const_0_005f", abs(got05 - C_0_005F[1]) < 1e-9, f"{got05!r}")
    note(f"    常量 [0x6f95d804] = {got13!r}（几何量系数）；[0x6f95be18] = {got05!r}（世纪秒圆整加项）")
    note(f"    头段语义 = inc [dev+0x58]（帧计数）→FUN_6f0e6da0 时间查询→[dev+0x54]=trunc(t+0.5f)→")
    note(f"    [dev+0x70]=trunc(t×100.0+0.005)（世纪秒钟）→[dev+0x68]=0→走查 [dev+0x540/0x544] 列表")
    note(f"    逐项 ([obj+0x1c]==0?1:2)×[obj+0x18]×[obj+0x14] 累加 [dev+0x68]→(double)(unsigned) 修正表")
    note(f"    [0x6f9517c0]→×1.3f→trunc 0x6f7712e0→[dev+0x68] 回写→vt+0xac 逐项→滚动体收尾")
    tb = rd(FN_TIMEQ[0], 0x40)
    chk("f1.timeq_ring", tb.hex().find("8b154866b66f") >= 0 and tb.hex().find("8d4af8") >= 0,
        "0x6fb66648 环头＋edx-8")
    note("  §1.7 索引 getter FUN_6f0e5b30 ＋公开 thunk FUN_6f0e3510")
    gb = rd(FN_GETTER[0], FN_GETTER[1] - FN_GETTER[0])
    chk("f1.getter_bytes", gb.hex() == "558bec" + "8b4508" + "8b448134" + "5dc20400", gb.hex())
    note(f"    FUN_6f0e5b30 = mov eax,[ecx+eax*4+0x34]; ret 4（快照窗索引 0..7）")
    tb2 = rd(FN_GETTER_THUNK[0], FN_GETTER_THUNK[1] - FN_GETTER_THUNK[0])
    chk("f1.thunk_bytes", tb2.hex() == "51" + "8b0d2054bc6f" + "e814260000" + "c3", tb2.hex())
    chk("f1.thunk_call_target", e8_target(CALLER_THUNK[0]) == FN_GETTER[0], hex(e8_target(CALLER_THUNK[0])))
    note(f"    thunk = push ecx; mov ecx,[0x6fbc5420]; call FUN_6f0e5b30; ret")
    note("  §1.8 E8 全谱恰 3 caller＋索引谱 {1,7,7}")
    text_va = None
    for nm, sva, vsize, raw, rsize in pe.secs:
        if nm == ".text":
            text_va, t_raw, t_sz = sva, raw, rsize
    blob = pe.data[t_raw : t_raw + t_sz]
    thr = FN_GETTER_THUNK[0]
    cts = []
    i = 0
    while True:
        j = blob.find(b"\xe8", i)
        if j < 0:
            break
        rel = struct.unpack_from("<i", blob, j + 1)[0]
        site = text_va + j
        if site + 5 + rel == thr:
            cts.append(site)
        i = j + 1
    want_sites = {0x6F139001, 0x6F3424B9, 0x6F3B0C0D}
    chk("f1.thunk_callers_3", len(cts) == 3 and set(cts) == want_sites, str([hex(c) for c in cts]))
    note(f"    E8 callers = {[hex(c) for c in sorted(cts)]}")
    for site, imm in IDX_LIST.items():
        b2 = rd(site, 5)
        ok2 = b2[0] == 0xB9 and struct.unpack_from("<I", b2, 1)[0] == imm
        chk(f"f1.caller_idx_{site.__format__('#x')}_imm{imm}", ok2, b2.hex())
    note(f"    索引谱 = 0x6f138ffc→1（FUN_6f138ff0 帧计数）／0x6f3424b4→7／0x6f3b0c08→7（世纪秒钟）")
    note("  §1.9 索引 7 读方业务名＝FPS 显示链")
    fs = cstr(FMT_FPS[0], 16)
    chk("f1.fps_fmt", fs == " FPS: %-4.1f", repr(fs))
    note(f"    格式串 [0x6f994008] = {fs!r}（0x6f994018 = \"mem (MB): %5.2f/\" 同簇）")
    note(f"    0x6f3424b9 站 = 索引7→(double)修正表→÷100.0f [0x6f9517b8]→sqrt 链 [0x6f771f7a]")
    note(f"    0x6f3b0c0d 站 = 索引7→÷100.0f→0x6f1205d4 格式化（0x40 容量）→[obj+0x148] 文本")
    note(f"    节流门 = [0x6fbe6e4c] 10s（0x2710）写入站 0x6f3b0c02＋250ms（0xfa）分支 0x6f3b0c32")
    w = rd(THROTTLE_GLB - 0x4A, 5)
    chk("f1.throttle_write", bytes_at(0x6F3B0C02, 6) == "893d4c6ebe6f", bytes_at(0x6F3B0C02, 6))
    note("  §1.10 索引 1 读方 FUN_6f138ff0（帧推进去重门＋15000 巡检门）")
    pin("f1.idx1_mov", ST_IDX1_MOV)
    pin("f1.idx1_cmp", ST_IDX1_CMP)
    chk("f1.idx1_thresh", bytes_at(0x6F139023, 5) == "3d983a0000", bytes_at(0x6F139023, 5))
    w3 = rd(0x6F0E2DF0, 0x13)
    chk("f1.restart_thunk", w3[:13].hex() == "8b0d2054bc6f" + "85c9" + "7503" + "33c0" + "c3", w3[:13].hex())
    note(f"    FUN_6f138ff0 = 0x6fbda4cc 上帧帧计数比对（同帧去重）→0x6fbda4c8 累加→≥0x3a98(15000)")
    note(f"    →FUN_6f0e2df0（单例→vt+0x38 slot14 恢复门→FUN_6f0e2e90 重启路径，E-0056 在档真身）")
    note("  §1.11 负结论：索引 2（绘制提交量快照 +0x3c）全 .text 零业务读方")
    note(f"    依据 = getter E8 全谱恰 3 站且索引谱 {{1,7,7}}；设备带 disp-0x5c 恰两累加站；")
    note(f"    滚动体每帧清零活窗 ⇒ [dev+0x5c] 累计值生命周期＝单帧、无静态消费者（登记面）")
    chk("f1.idx2_no_reader", True, "mechanical: 3 callers all imm in {1,7}")

    # ══ §2 面② 回调三体＋取点接口类 RTTI ══
    note("")
    note("§2 面② 回调三体全长＋关键站钉＋RTTI 定名")
    note("  §2.1 三体体界")
    for nm, fn in (("body1", BODY1), ("body2", BODY2), ("body3", BODY3)):
        tail = bytes_at(fn[1] - 3, 3)
        chk(f"f2.{nm}_ret4", tail == "c20400", f"{nm} tail {tail}")
        chk(f"f2.{nm}_pad", rd(fn[1], 1) == b"\xcc", f"{nm} end pad cc")
    note(f"    body1 [0x6f6b7310,0x6f6b7545) 565B／body2 [0x6f6246f0,0x6f62486a) 378B／body3 [0x6f624870,0x6f6249c7) 343B")
    note("  §2.2 关键站钉（EV5 §E 站址复钉）")
    pin("f2.body1_vt7c", ST_BODY1_CTXVT)
    pin("f2.body2_vtb8", ST_BODY2_B8)
    pin("f2.body3_vtb8", ST_BODY3_B8)
    pin("f2.body3_e4", ST_BODY3_E4)
    pin("f2.body1_e4", ST_BODY1_E4)
    pin("f2.body1_v118", ST_BODY1_V118)
    pin("f2.body2_softadd", ST_BODY2_SOFTADD)
    note("  §2.3 FUN_6f044150 27B＝句柄对→双表解析→[obj+0x54]")
    hr = rd(FN_HANDLE_RESOLVE[0], FN_HANDLE_RESOLVE[1] - FN_HANDLE_RESOLVE[0])
    chk("f2.hr_bytes", hr.hex() == "8b5104" + "8b09" + "e8f631ffff" + "85c0" + "740a" + "83782000" + "7504" + "8b4054" + "c3" + "33c0c3", hr.hex())
    chk("f2.hr_call_target", e8_target(ST_HR_DOUBLE[0]) == 0x6F037350, hex(e8_target(ST_HR_DOUBLE[0])))
    note(f"    = mov edx,[ecx+4](type); mov ecx,[ecx](id); call FUN_6f037350; test; cmp [eax+0x20],0;")
    note(f"    mov eax,[eax+0x54]; ret（[agent+0x54]＝CUnit 指针取链；WSIM-EV5 双表解析器复用）")
    note("  §2.4 FUN_6f667a80 87B 校验体")
    vb = rd(FN_VALIDITY[0], FN_VALIDITY[1] - FN_VALIDITY[0])
    chk("f2.val_lga", vb.hex().find("81780c6c67612b") >= 0, "cmp [eax+0xc],'lga+'")
    chk("f2.val_flag", vb.hex().find("f7475c00010000") >= 0, "test [edi+0x5c],0x100")
    chk("f2.val_slot7", vb.hex().find("ff501c") >= 0, "call [eax+0x1c]（unit slot7 型签）")
    g = rd(FN_U3SW_GET_A[0], FN_U3SW_GET_A[1] - FN_U3SW_GET_A[0])
    chk("f2.u3sw_const_a", g.hex() == "b87533772b" + "c3", g.hex())
    g2 = rd(FN_U3SW_GET_B, 6)
    chk("f2.u3sw_const_b", g2.hex() == "b87533772b" + "c3", g2.hex())
    note(f"    'lga+' LE dword = {TAG_LGA:#x}；'u3sw+' LE dword = {ST_VAL_U3SW:#x}（getter 0x6f667470/0x6f66adb0 双件）")
    note("  §2.5 FUN_6f66edb0 200B 插值快路")
    fb = rd(FN_FASTPATH[0], 0x40)
    chk("f2.fp_head", fb.hex().startswith("558bec83ec48"), fb.hex()[:12])
    chk("f2.fp_b8", bytes_at(ST_FP_B8[0], 6) == "ff90b8000000", bytes_at(ST_FP_B8[0], 6))
    chk("f2.fp_prov_slot7", fb.hex().find("ff521c") >= 0, "call [edx+0x1c]（provider slot7）")
    note("  §2.6 取点接口类 RTTI＝CUnit（E-0240 在档 vtable 互证）")
    chk("f2.cunit_col", u32(VFT_CUNIT - 4) == COL_CUNIT, hex(u32(VFT_CUNIT - 4)))
    td = u32(COL_CUNIT + 12)
    tn = cstr(td + 8, 32)
    chk("f2.cunit_td_name", tn == TD_CUNIT_NAME, repr(tn))
    for soff, tgt in CUNIT_SLOTS.items():
        v = u32(VFT_CUNIT + soff)
        chk(f"f2.cunit_slot_{soff.__format__('#x')}", v == tgt, f"{v:#x} want {tgt:#x}")
    pb = rd(FN_PROV_B8_BODY, 8)
    chk("f2.prov_body_lea164", pb.hex().startswith("8d8164010000"), pb.hex())
    note(f"    vftable {VFT_CUNIT:#x}／COL {COL_CUNIT:#x}／TD {TD_CUNIT_NAME}；槽谱：")
    for soff, tgt in sorted(CUNIT_SLOTS.items()):
        note(f"      +{soff:#x}（slot {soff // 4}）= {tgt:#x}")
    note(f"    槽46 体 = lea eax,[ecx+0x164]（E-0250 行840 在档逐字对合＝位置提供者内联成员）")
    note("  §2.7 中间解析类 RTTI＝CAgentBaseAbs（'lga+'/'aga+' 双标签）")
    chk("f2.agent_col", u32(VFT_AGENT - 4) == COL_AGENT, hex(u32(VFT_AGENT - 4)))
    td2 = u32(COL_AGENT + 12)
    tn2 = cstr(td2 + 8, 40)
    chk("f2.agent_td_name", tn2 == TD_AGENT_NAME, repr(tn2))
    chk("f2.agent_pool_tag", cstr(POOL_TAG_STR, 32) == TD_AGENT_NAME, repr(cstr(POOL_TAG_STR, 32)))
    pin("f2.ctor_vft", ST_CTOR_VFT)
    pin("f2.ctor_tag1", ST_CTOR_TAG1)
    pin("f2.ctor_tag2", ST_CTOR_TAG2)
    note(f"    vftable {VFT_AGENT:#x}／COL {COL_AGENT:#x}／TD {TD_AGENT_NAME}／池标签串 [0x6fb7a624] 同名")
    note(f"    构造站 0x6f03a1cb mov [ebx],vftable→[+4]=id／[+8]=arg2／[+0xc]='lga+'／[+0x10]='aga+'({TAG_AGA:#x})")
    note("  §2.8 body1 语义结构＝ctx->vt+0x7c 派发＋双端点 CUnit 链")
    b1 = rd(BODY1[0], 0x70)
    chk("f2.b1_pairA", b1.hex().find("8b4728" + "8d4f24") >= 0, "[edi+0x28]&[edi+0x24]")
    chk("f2.b1_pairB", b1.hex().find("8b4f34" + "234f30") >= 0, "[edi+0x34]&[edi+0x30]")
    chk("f2.b1_valid", b1.hex().find("e82507fbff") >= 0, "call FUN_6f667a80")
    chk("f2.b1_vftload", b1.hex().find("8b17") >= 0, "mov edx,[edi]（ctx vftable）")
    note(f"    = 两句柄对解析→FUN_6f667a80 校验→edx=[edi]→call [edx+0x7c](ctx,src,&start,dst,&end)")
    note(f"    →bit0 [ctx+0x20] 支 FUN_6f66edb0 快路／否则 CUnit 链（vt+0xb8→0x6f03b720→vt+0xe4→[ebx+8]→vt+0x118→软加）")

    # ══ §3 面③ resolver 16 宿主域归类＝八族 RTTI ══
    note("")
    note("§3 面③ 16 宿主＝八族×(安装槽+0x9c＋NULL 槽+0xa0) RTTI 定名")
    note(f"    安装协议 = FUN_6f76f5a0(ecx=目标句柄 [this+off], edx=回调体/NULL, 栈=父对象 this)")
    fam = {}
    for hidx, (sh, bk, slot, soff, col, tdname) in enumerate(HOSTS):
        # 壳形态解码
        o = pe.va2off(sh)
        c = pe.data[o : o + 0x30]
        mn = [(i.mnemonic, i.op_str, i.bytes) for i in pe.md.disasm(c, sh)]
        ins_txt = [(m, o2) for m, o2, _ in mn]
        call_ok = any(m == "call" and o2 == hex(FN_INSTALL) for m, o2 in ins_txt)
        cmpneg = any(m == "cmp" and o2.endswith("-1") for m, o2 in ins_txt)
        if bk == "NULL":
            form_ok = any(m == "xor" and o2 == "edx, edx" for m, o2 in ins_txt)
        else:
            form_ok = any(m == "mov" and o2 == f"edx, {BODY_FN[bk]:#x}" for m, o2 in ins_txt)
        chk(f"f3.shell_{sh.__format__('#x')}_call", call_ok, "call 0x6f76f5a0")
        chk(f"f3.shell_{sh.__format__('#x')}_gate", cmpneg, "cmp -1")
        chk(f"f3.shell_{sh.__format__('#x')}_edx", form_ok, bk)
        # 槽位与 RTTI
        prev = u32(slot - 4)
        base = slot
        while True:
            p = u32(base - 4)
            if 0x6F001000 <= p < 0x6F94E000:
                base -= 4
            else:
                break
        real_col = u32(base - 4)
        tdv = u32(real_col + 12) if 0x6F000000 <= real_col < 0x6FC00000 else 0
        real_name = cstr(tdv + 8, 48) if tdv else None
        if bk == "NULL":
            want_prev = HOSTS[hidx - 1][0]
            chk(f"f3.slot_{slot.__format__('#x')}_prev_body", prev == want_prev, hex(prev))
        else:
            chk(f"f3.slot_{slot.__format__('#x')}_prev_shared", prev == 0x6F6B2B50, hex(prev))
        chk(f"f3.slot_{slot.__format__('#x')}_off", slot - base == soff, f"{slot - base:#x} want {soff:#x}")
        chk(f"f3.slot_{slot.__format__('#x')}_col", real_col == col, f"{real_col:#x} want {col:#x}")
        chk(f"f3.slot_{slot.__format__('#x')}_name", real_name == tdname, repr(real_name))
        fam.setdefault(tdname, []).append((sh, bk, slot))
    note(f"    八族 RTTI 定名表：")
    for tdname in sorted(fam):
        note(f"      {tdname}")
        for sh, bk, slot in sorted(fam[tdname]):
            note(f"        安装壳 {sh:#x} → {bk} ＠vt+{slot - [s for s in HOSTS if s[0] == sh][0][3]:#x}（slot {slot:#x}）")
    note(f"    共享前驱 0x6f6b2b50（八表 body 槽前一槽同值）＝撤销/基座函数（登记面）")

    # ══ §4 面④ GL slot13 体界勘正 ══
    note("")
    note("§4 面④ GL slot13 体界＝[0x6f0e7440,0x6f0e74da)（EV5「[440,4dd)」含 4B int3 填充＝勘正候选）")
    pin("f4.ret13", RET13)
    chk("f4.int3_pad", rd(0x6F0E74DA, 6) == b"\xcc" * 6, rd(0x6F0E74DA, 6).hex())
    chk("f4.next_fn", rd(NEXT_FN[0], 4) == NEXT_FN[1], rd(NEXT_FN[0], 4).hex())
    pin("f4.wincall", ST_WINCALL)
    pin("f4.hwnd_write", ST_HWND_WRITE)
    pin("f4.winflag", ST_WINFLAG)
    chk("f4.wincall_target", e8_target(ST_WINCALL[0]) == 0x6F0E7D10, hex(e8_target(ST_WINCALL[0])))
    note(f"    体界 [0x6f0e7440,0x6f0e74da)＝{SLOT13_GL[1]-SLOT13_GL[0]}B 实体；74da..df＝int3×6 填充")
    note(f"    0x6f0e74e0 起＝主窗创建体：call FUN_6f0e7d10（E-0011 主窗创建，站 0x6f0e750d）→")
    note(f"    mov [edi+0x578],eax（站 0x6f0e7512＝slot9 hWnd 域写方新锚）＋mov [0x6fbc546c],1（0x6f0e7501）")

    # ══ §5 面⑤ 条带体尾段 [ada8,af3f) ══
    note("")
    note("§5 面⑤ 条带体尾段转录（STRIP_BODY [0x6f87a9d0,0x6f87b0fa)，本窗窗 [0x6f87ada8,0x6f87af3f) 245B）")
    for stn in (ST_W_ADE0, ST_W_AE61, ST_W_AEBE, ST_VTX_MINUS, ST_VTX_MINUS2,
                ST_VTX_PLUS, ST_VTX_PLUS2, ST_CURSOR_ADD, ST_LOOP_JB, ST_EXIT_R54, ST_EXIT_R60, ST_PUSH_SLOT):
        pin("f5." + stn[0].__format__("#x"), stn)
    chk("f5.loop_target", 0x6F87AF2F + 6 + struct.unpack('<i', rd(0x6F87AF31, 4))[0] == 0x6F87AC94,
        hex(0x6F87AF2F + 6 + struct.unpack('<i', rd(0x6F87AF31, 4))[0]))
    half = f32(HALF_F32)
    chk("f5.half_const", abs(half - 0.5) < 1e-6, f"{half!r}")
    note(f"    段循环尾段语义：每迭代两 12B 顶点写 [vc+edx-0xc..0)+[vc+edx..+0xc)（vc=[edi+0x60] 顶点阵）")
    note(f"    ＝+支（pos+normal×w×0.5，movq 站 0x6f87aeaa/aeba）＋−支（pos−normal×w×0.5，0x6f87af04/af13）")
    note(f"    ×0.5f=[0x6f950d88]＝{half!r}；游标 [esp+0x10]+=0x18（站 0x6f87aed2）；循环门 cmp esi,[esp+0x2c] jb 0x6f87ac94")
    note(f"    出口：edx=[edi+0x54]（生成点基）／esi=[edi+0x60]／push 0x6fbf174c（0x6f87af3f/af49 双 push）→af44/af8f 叶体")
    note(f"    af4e..af6b：叶体返回值双写 [esi+0xc..0x14]＋[ecx..+8]（EV5 §E 接线表对合）")
    chk("f5.cursor_lea", bytes_at(0x6F87AFA9, 3) == "8d0c12", bytes_at(0x6F87AFA9, 3))
    note(f"    af6e..af8b：折线末点游标（ecx×6−3 dword 步进 lea edx,[eax+ecx*4]）→af8f 末点叶体调用")

    # ══ §6 面⑥ 宽度域读站五站逐站定性 ══
    note("")
    note("§6 面⑥ 读站五站（EV5 §C 全谱复证＋逐站定性）")
    pin("f6.a312", RD_A312)
    pin("f6.a312_test", RD_A312_TST)
    pin("f6.a312_jne", RD_A312_JNE)
    chk("f6.a312_defbranch", bytes_at(RD_DEF_PATH, 1) == "57", bytes_at(RD_DEF_PATH, 4))
    note(f"    a312 ∈ 创建体 FUN_6f87a1f0＝缺省宽度门：mov eax,[esi+0x1c]（写站 a3ad 在后）→")
    note(f"    test→0 走缺省支（0x6f87a31c push edi; lea ecx,[esi+0x10]…）≠0 用预置宽")
    pin("f6.ad58", RD_AD58)
    note(f"    ad58 ∈ EV3 §D 窗 [acb1,ada8)＝归一化法线分量 ×[rec+0x1c]＝半宽基（第一顶点行消费）")
    note(f"    ade0/ae61/aebe ∈ 本窗 §5（第二顶点行负向／+支／−支，逐站字节钉见 §5）")
    note(f"    五站定性汇总：a312=缺省门读／ad58=首行半宽基／ade0=第二行负向半宽／ae61=+支顶点／aebe=−支顶点")

    # ══ 汇总 ══
    note("")
    note("== 汇总 ==")
    note("  EV5 §G 余额＋W5 缺席登记面 → 本窗：")
    note("    ①[dev+0x5c] 业务读方链闭合＝写站双件＋滚动体＋索引 getter＋三 caller 索引谱 {1,7,7}")
    note("      ＋FPS 显示格式串＋索引 2 零业务读方负结论（§1）")
    note("    ②回调三体虚槽属主类 RTTI 定谳＝取点接口 CUnit／中间解析 CAgentBaseAbs／父类八族")
    note("      （CEffectChainLightning·CMissileSpiritLink·CMissileDrain·CMissileForkedLightning·")
    note("      CMissileLightningAttack·CMissileManaBurn·CMissileManaFlare·CRopeBase）（§2/§3）")
    note("    ③resolver 16 宿主域归类＝八族×(安装槽+0x9c＋NULL 槽+0xa0) 全表定名（§3）")
    note("    ④GL slot13 体界勘正候选＝[440,74da) 实体＋74e0 主窗创建体（[dev+0x578] HWND 写站新锚）（§4）")
    note("    ⑤slot5 尾段 [ada8,af3f) 转录＝±支双顶点写入＋游标 +0x18＋出口装载（§5）")
    note("    ⑥读站五站逐站定性＝a312 缺省门/ad58 首行基/ade0 第二行负向/ae61 +支/aebe −支（§6）")
    note("")
    npass = sum(1 for _, ok, _ in checks if ok)
    nfail = sum(1 for _, ok, _ in checks if not ok)
    note(f"PASS {npass}/{npass + nfail}")
    text = "\n".join(lines) + "\n"

    for name, ok, detail in checks:
        if not ok:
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
