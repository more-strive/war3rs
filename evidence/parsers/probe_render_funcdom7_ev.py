# -*- coding: utf-8 -*-
# R311 探针（RENDER-FUNCDOM7-EV·probe_render_funcdom7_ev.py）：R309 节沿留②兑现
# ＝**CRT teardown 链 init 侧配对体定谳（机读）**＋teardown caller 站带归属定谳：
#   ①init 侧配对体＝_initterm_e@0x15041214／_initterm@0x15041218 双 IAT 槽（MSVCR120）
#   ＋jmp-thunk 带 0x1503fd8e 60B/12 insns cc_wall（至 fdca int3 墙）＝{fd8e=jmp[0x15041218]
#   →_initterm·fd94=jmp[0x15041214]→_initterm_e·fd9a push/call/pop/ret 反入 trampoline·
#   fda6..fdc4 六 jmp 桩}＝位处三族带（FAM1/FAM2/FAM3 0x1503ebd4..0x1503fb6a）
#   之外（OUTSIDE）＝上游 E8 callers {0x1503f4a7→_initterm 桩·0x1503f492→_initterm_e 桩}
#   双双落在未钉 GAP 带 [0x1503eef7,0x1503fad4)＝**启动序位序机读＝f492（initterm_e）低址
#   先现于 f4a7（initterm）**（语义 UNPROVEN·仅位序观察）
#   ②teardown caller 归属＝E8 全扫描 {fad4 _unlock←ecb8·fada __dllonexit←ec7e·fb40
#   __crtUnhandledException←ecec·fb46 __crtTerminateProcess←ed09}＝**FAM1 内 4 站**＋
#   {fb52 type_info dtor←f237·fb64 _amsg_exit←f35a/f477}＝**GAP 带 3 站**＝teardown 拆卸
#   链上游既有 FAM1 自域亦有 GAP 启动域＝机读归属定谳（域词 UNPROVEN 承）
#   ③GAP 带 [0x1503eef7,0x1503fad4)＝FAM1 尾..FAM2 首未钉域＝init/startup 域（f492/f4a7/
#   f237/f35a/f477 五站俱在）＝own-body 展开域窗沿留承
#   ⑤增量＝CRT 域词外延＝init host 本名/调用序列语义/GAP 各体语义＝UNPROVEN 承（如实一行）
#   （续棒取证窗·零桥 capstone＋Storm.dll PE 直读·零新 REA job·零 War3.exe 启动/attach·
#   零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon7.py→recon7b/c/d→facts7.json→gen_probe7.py·join 常量自 probe_render_funcdom5_ev.py
#   ［R306 F_BANDS］/probe_render_funcdom6_ev.py［R309 F_BAND_SEGS］PIN ast 提取），零手抄；
#   --write 双跑＋--check 同哈希。
import argparse
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import load_pe, va2off  # noqa: E402

import capstone

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
sdata, sbase, ssecs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom7-ev.txt")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(ssecs, va)
    return sdata[o:o + n] if o is not None else b""


def pin_canon_local(start):
    def _back(va, cap=512):
        o = va2off(ssecs, va)
        n = 0
        while n < cap and o - 1 - n >= 0 and sdata[o - 1 - n] == 0xCC:
            n += 1
        return n

    def _fwd(va, cap=512):
        b = rb(va, cap)
        n = 0
        while n < len(b) and b[n] == 0xCC:
            n += 1
        return n

    pre = _back(start)
    insns = []
    va = start
    form = "cc_wall"
    end = start
    if not rb(start, 1) or rb(start, 1) == bytes([0xCC]):
        return {"start": "0x%08x" % start, "end": "0x%08x" % start, "size": 0,
                "insns_n": 0, "form": "cc_wall",
                "sha256": hashlib.sha256(b"").hexdigest(),
                "pre_cc": pre, "head8": rb(start, 8).hex()}, []
    while va - start < 8000:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            end = va
            form = "cc_wall"
            break
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == bytes([0xCC]):
                end = nxt
                form = "ret%s_cc" % ins.op_str
                break
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    else:
        end = va
        form = "too_long"
    size = end - start
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(rb(start, size)).hexdigest(),
        "pre_cc": pre, "head8": rb(start, 8).hex(),
    }, insns


PIN = {'BASE_STORM': {'sha256': 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'}, 'CRT_IMPORTS': {'IsDebuggerPresent': [{'name': 'KERNEL32.dll!IsDebuggerPresent', 'slot': '0x150410b0'}], '__CppXcptFilter': [{'name': 'MSVCR120.dll!__CppXcptFilter', 'slot': '0x15041228'}], '__crtTerminateProcess': [{'name': 'MSVCR120.dll!__crtTerminateProcess', 'slot': '0x15041238'}], '__crtUnhandledException': [{'name': 'MSVCR120.dll!__crtUnhandledException', 'slot': '0x1504123c'}], '__dllonexit': [{'name': 'MSVCR120.dll!__dllonexit', 'slot': '0x15041248'}], '_amsg_exit': [{'name': 'MSVCR120.dll!_amsg_exit', 'slot': '0x15041224'}], '_except_handler4': [{'name': 'MSVCR120.dll!_except_handler4_common', 'slot': '0x1504122c'}], '_initterm': [{'name': 'MSVCR120.dll!_initterm_e', 'slot': '0x15041214'}, {'name': 'MSVCR120.dll!_initterm', 'slot': '0x15041218'}], '_lock': [{'name': 'MSVCR120.dll!_lock', 'slot': '0x15041254'}], '_onexit': [{'name': 'MSVCR120.dll!_onexit', 'slot': '0x15041244'}], '_unlock': [{'name': 'MSVCR120.dll!_unlock', 'slot': '0x15041250'}]}, 'CRT_INIT_HOSTS': [{'caller_site': '0x1503fd94', 'form': 'cc_wall', 'head8': 'ff2518120415ff25', 'host_end': '0x1503fdca', 'host_head': '0x1503fd8e', 'host_size': 60, 'insns_n': 12, 'sha256': '359e37fbcbe26983152e6b173fc6248e68839aa01359c8ea34268b8b0bf6900b'}, {'caller_site': '0x1503fd8e', 'form': 'cc_wall', 'head8': 'ff2518120415ff25', 'host_end': '0x1503fdca', 'host_head': '0x1503fd8e', 'host_size': 60, 'insns_n': 12, 'sha256': '359e37fbcbe26983152e6b173fc6248e68839aa01359c8ea34268b8b0bf6900b'}], 'IMPORT_COUNT': 261, 'IMPORT_DLLS': ['MSVCR120.dll', 'VERSION.dll', 'KERNEL32.dll', 'USER32.dll', 'GDI32.dll', 'COMDLG32.dll', 'ADVAPI32.dll'], 'INITTERM_CALLERS': [{'mnem': 'jmp', 'site': '0x1503fd94', 'slot': 'MSVCR120.dll!_initterm_e'}, {'mnem': 'jmp', 'site': '0x1503fd8e', 'slot': 'MSVCR120.dll!_initterm'}], 'INITTERM_SLOTS': [['0x15041214', 'MSVCR120.dll!_initterm_e'], ['0x15041218', 'MSVCR120.dll!_initterm']], 'INIT_BAND_CLASS': 'OUTSIDE', 'INIT_THUNK_CALLERS': [{'mnem': 'call', 'site': '0x1503f4a7', 'target': '0x1503fd8e'}, {'mnem': 'call', 'site': '0x1503f492', 'target': '0x1503fd94'}], 'JOIN_R306': {'F_BANDS': [{'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503eef7', 'container': '0x1503ebd4', 'container_pin_live': {'end': '0x1503eef7', 'form': 'cc_wall', 'head8': 'ff250c120415833d', 'insns_n': 220, 'pre_cc': 1, 'sha256': '24adba581204dea0953fe805a2074e3fbcd52a5dcdb47b5659b28664ba716797', 'size': 803, 'start': '0x1503ebd4'}, 'family': 'FAM1', 'inner_heads': [{'form': 'cc_wall', 'head': '0x1503ec16', 'head8': '6a1468f05c0415e8', 'insns': 194, 'off_in_container': 66, 'off_to_end': 737, 'size_to_end': 737}, {'form': 'cc_wall', 'head': '0x1503ecb6', 'head8': '6a08e8170e000059', 'insns': 146, 'off_in_container': 226, 'off_to_end': 577, 'size_to_end': 577}, {'form': 'cc_wall', 'head': '0x1503ecd4', 'head8': '558becff15b01004', 'insns': 131, 'off_in_container': 256, 'off_to_end': 547, 'size_to_end': 547}, {'form': 'cc_wall', 'head': '0x1503ee18', 'head8': '558bec81ec1c0300', 'insns': 49, 'off_in_container': 580, 'off_to_end': 223, 'size_to_end': 223}], 'prologue_shapes': [{'head': '0x1503ec16', 'shape': 'push-imm+call 形'}, {'head': '0x1503ecb6', 'shape': 'push-imm+call 形'}, {'head': '0x1503ecd4', 'shape': 'push-ebp prologue 形'}, {'head': '0x1503ee18', 'shape': 'push-ebp prologue 形'}], 'starts_low_to_high': [{'head': '0x1503ec16'}, {'head': '0x1503ecb6'}, {'head': '0x1503ecd4'}, {'head': '0x1503ee18'}]}, {'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503fb39', 'container': '0x1503face', 'container_pin_live': {'end': '0x1503fb39', 'form': 'ret_cc', 'head8': 'ff2554120415ff25', 'insns_n': 35, 'pre_cc': 1, 'sha256': 'c6cfbb0e2e0545c192890c9c059693f2ed22c8af931894a8ca47e69d7cc9ef6d', 'size': 107, 'start': '0x1503face'}, 'family': 'FAM2', 'inner_heads': [{'form': 'ret_cc', 'head': '0x1503fad4', 'head8': 'ff2550120415ff25', 'insns': 34, 'off_in_container': 6, 'off_to_end': 101, 'size_to_end': 101}, {'form': 'ret_cc', 'head': '0x1503fada', 'head8': 'ff2548120415688c', 'insns': 33, 'off_in_container': 12, 'off_to_end': 95, 'size_to_end': 95}, {'form': 'ret_cc', 'head': '0x1503fae0', 'head8': '688cf2031564ff35', 'insns': 32, 'off_in_container': 18, 'off_to_end': 89, 'size_to_end': 89}, {'form': 'ret_cc', 'head': '0x1503fb25', 'head8': '8b4df064890d0000', 'insns': 11, 'off_in_container': 87, 'off_to_end': 20, 'size_to_end': 20}], 'prologue_shapes': [{'head': '0x1503fad4', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fada', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fae0', 'shape': 'push-imm+call 形'}, {'head': '0x1503fb25', 'shape': 'mov ecx,[ebp-x] 形'}], 'starts_low_to_high': [{'head': '0x1503fad4'}, {'head': '0x1503fada'}, {'head': '0x1503fae0'}, {'head': '0x1503fb25'}]}, {'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503fb6a', 'container': '0x1503fb3a', 'container_pin_live': {'end': '0x1503fb6a', 'form': 'cc_wall', 'head8': 'ff2540120415ff25', 'insns_n': 8, 'pre_cc': 1, 'sha256': '4aa5b0025361e8c2aeb5c0cd444d2754aabab17aad3ad528ae6fd9ed1764d007', 'size': 48, 'start': '0x1503fb3a'}, 'family': 'FAM3', 'inner_heads': [{'form': 'cc_wall', 'head': '0x1503fb40', 'head8': 'ff253c120415ff25', 'insns': 7, 'off_in_container': 6, 'off_to_end': 42, 'size_to_end': 42}, {'form': 'cc_wall', 'head': '0x1503fb46', 'head8': 'ff2538120415ff25', 'insns': 6, 'off_in_container': 12, 'off_to_end': 36, 'size_to_end': 36}, {'form': 'cc_wall', 'head': '0x1503fb52', 'head8': 'ff2530120415ff25', 'insns': 4, 'off_in_container': 24, 'off_to_end': 24, 'size_to_end': 24}], 'prologue_shapes': [{'head': '0x1503fb40', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fb46', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fb52', 'shape': 'IAT jmp thunk 形'}], 'starts_low_to_high': [{'head': '0x1503fb40'}, {'head': '0x1503fb46'}, {'head': '0x1503fb52'}]}]}, 'JOIN_R309': {'F_BAND_SEGS': [{'common_end': '0x1503eef7', 'container': '0x1503ebd4', 'family': 'FAM1', 'segments': [{'e8_targets': ['0x1503fae0', '0x1503face', '0x1503fada', '0x1503ecb6', '0x1503fb25'], 'ff25_slots': [['0x1503ec3f', 'MSVCR120.dll!_onexit']], 'head8': '6a1468f05c0415e8', 'insns_n': 48, 'seg': ['0x1503ec16', '0x1503ecb6'], 'shape': 'push-imm+call 形', 'size': 160}, {'e8_targets': ['0x1503fad4', '0x1503ec16'], 'ff25_slots': [], 'head8': '6a08e8170e000059', 'insns_n': 15, 'seg': ['0x1503ecb6', '0x1503ecd4'], 'shape': 'push-imm+call 形', 'size': 30}, {'e8_targets': ['0x1503fb3a', '0x1503fb40', '0x1503fb3a', '0x1503fb46', '0x1503fdc4', '0x1503ecd4', '0x1503ee18'], 'ff25_slots': [['0x1503ecd7', 'KERNEL32.dll!IsDebuggerPresent']], 'head8': '558becff15b01004', 'insns_n': 82, 'seg': ['0x1503ecd4', '0x1503ee18'], 'shape': 'push-ebp prologue 形', 'size': 324}, {'e8_targets': ['0x1503fdc4', '0x1503ecd4'], 'ff25_slots': [], 'head8': '558bec81ec1c0300', 'insns_n': 49, 'seg': ['0x1503ee18', '0x1503eef7'], 'shape': 'push-ebp prologue 形', 'size': 223}]}, {'common_end': '0x1503fb39', 'container': '0x1503face', 'family': 'FAM2', 'segments': [{'e8_targets': [], 'ff25_slots': [['0x1503fad4', 'MSVCR120.dll!_unlock']], 'head8': 'ff2550120415', 'insns_n': 1, 'seg': ['0x1503fad4', '0x1503fada'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [['0x1503fada', 'MSVCR120.dll!__dllonexit']], 'head8': 'ff2548120415', 'insns_n': 1, 'seg': ['0x1503fada', '0x1503fae0'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [], 'head8': '688cf2031564ff35', 'insns_n': 21, 'seg': ['0x1503fae0', '0x1503fb25'], 'shape': 'push-imm+call 形', 'size': 69}, {'e8_targets': [], 'ff25_slots': [], 'head8': '8b4df064890d0000', 'insns_n': 11, 'seg': ['0x1503fb25', '0x1503fb39'], 'shape': 'mov ecx,[ebp-x] 形', 'size': 20}]}, {'common_end': '0x1503fb6a', 'container': '0x1503fb3a', 'family': 'FAM3', 'segments': [{'e8_targets': [], 'ff25_slots': [['0x1503fb40', 'MSVCR120.dll!__crtUnhandledException']], 'head8': 'ff253c120415', 'insns_n': 1, 'seg': ['0x1503fb40', '0x1503fb46'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [['0x1503fb46', 'MSVCR120.dll!__crtTerminateProcess'], ['0x1503fb4c', 'MSVCR120.dll!?terminate@@YAXXZ']], 'head8': 'ff2538120415ff25', 'insns_n': 2, 'seg': ['0x1503fb46', '0x1503fb52'], 'shape': 'IAT jmp thunk 形', 'size': 12}, {'e8_targets': [], 'ff25_slots': [['0x1503fb52', 'MSVCR120.dll!??1type_info@@UAE@XZ'], ['0x1503fb58', 'MSVCR120.dll!_except_handler4_common'], ['0x1503fb5e', 'MSVCR120.dll!__CppXcptFilter'], ['0x1503fb64', 'MSVCR120.dll!_amsg_exit']], 'head8': 'ff2530120415ff25', 'insns_n': 4, 'seg': ['0x1503fb52', '0x1503fb6a'], 'shape': 'IAT jmp thunk 形', 'size': 24}]}]}, 'TEARDOWN_CALLERS': [{'callers': ['0x1503ecb8'], 'name': 'MSVCR120.dll!_unlock', 'thunk': '0x1503fad4'}, {'callers': ['0x1503ec7e'], 'name': 'MSVCR120.dll!__dllonexit', 'thunk': '0x1503fada'}, {'callers': ['0x1503ecec'], 'name': 'MSVCR120.dll!__crtUnhandledException', 'thunk': '0x1503fb40'}, {'callers': ['0x1503ed09'], 'name': 'MSVCR120.dll!__crtTerminateProcess', 'thunk': '0x1503fb46'}, {'callers': ['0x1503f237'], 'name': 'MSVCR120.dll!??1type_info@@UAE@XZ', 'thunk': '0x1503fb52'}, {'callers': ['0x1503f35a', '0x1503f477'], 'name': 'MSVCR120.dll!_amsg_exit', 'thunk': '0x1503fb64'}], 'TEARDOWN_CALLER_CLASS': [{'callers': ['0x1503ecb8'], 'class': ['FAM1'], 'name': 'MSVCR120.dll!_unlock'}, {'callers': ['0x1503ec7e'], 'class': ['FAM1'], 'name': 'MSVCR120.dll!__dllonexit'}, {'callers': ['0x1503ecec'], 'class': ['FAM1'], 'name': 'MSVCR120.dll!__crtUnhandledException'}, {'callers': ['0x1503ed09'], 'class': ['FAM1'], 'name': 'MSVCR120.dll!__crtTerminateProcess'}, {'callers': ['0x1503f237'], 'class': ['GAP'], 'name': 'MSVCR120.dll!??1type_info@@UAE@XZ'}, {'callers': ['0x1503f35a', '0x1503f477'], 'class': ['GAP', 'GAP'], 'name': 'MSVCR120.dll!_amsg_exit'}]}

GAP_LO, GAP_HI = 0x1503eef7, 0x1503fad4

# ================= S0 基线＋R306/R309 PIN join =================
A("[S0] 基线＋R306/R309 PIN join（Storm.dll 世系）")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE_STORM"]["sha256"], "S0 sha")
for t in PIN["JOIN_R306"]["F_BANDS"]:
    cpin, _ = pin_canon_local(int(t["container"], 16))
    check(cpin["sha256"] == t["container_pin_live"]["sha256"], "S0 %s container sha" % t["family"])
for t in PIN["JOIN_R309"]["F_BAND_SEGS"]:
    cpin, _ = pin_canon_local(int(t["container"], 16))
    check(cpin["start"] == t["container"], "S0 %s container start" % t["family"])
    check(cpin["end"] == t["common_end"], "S0 %s common_end" % t["family"])
A("  Storm.dll sha256 == R305/R306/R309 BASE_STORM join＝R306 三带 container sha live==PIN＋"
  "R309 三带 container/common_end extent live==PIN 零漂移")
A("  E-0221/R305 ba80 SEQ 196 条＝骨架引用即闭零重证（承档）")

# ================= 导入描述符全走（机读） =================
pe_off = struct.unpack_from("<I", sdata, 0x3c)[0]
opt_off = pe_off + 0x18
dd_dir = opt_off + 96
imp_rva = struct.unpack_from("<I", sdata, dd_dir + 8)[0]


def rva2off(rva):
    va_t = sbase + rva
    for n, va, sz, ro, rs in ssecs:
        va2 = int(va, 16) if isinstance(va, str) else va
        sz2 = int(sz, 16) if isinstance(sz, str) else sz
        ro2 = int(ro, 16) if isinstance(ro, str) else ro
        rs2 = int(rs, 16) if isinstance(rs, str) else rs
        if va2 <= va_t < va2 + max(sz2, rs2):
            return ro2 + (va_t - va2)
    return None


imports = {}
dlls = []
desc = imp_rva
while True:
    o = rva2off(desc)
    if o is None:
        break
    oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", sdata, o)
    if oft == 0 and ft == 0:
        break
    no = rva2off(name_rva)
    dll_name = sdata[no:sdata.find(b"\x00", no)].decode("latin-1")
    dlls.append(dll_name)
    idx = 0
    while True:
        to = rva2off(ft + idx * 4)
        val = struct.unpack_from("<I", sdata, to)[0]
        if val == 0:
            break
        iat_va = sbase + ft + idx * 4
        if val & 0x80000000:
            imports[iat_va] = "%s!Ord_%d" % (dll_name, val & 0x7FFFFFFF)
        else:
            ho = rva2off(val)
            nm_off = ho + 2
            end2 = sdata.find(b"\x00", nm_off)
            imports[iat_va] = "%s!%s" % (dll_name, sdata[nm_off:end2].decode("latin-1"))
        idx += 1
    desc += 20

# ================= S2 面①：init 侧配对体定谳 =================
A("[S2] 面①＝CRT init 侧配对体定谳＝IAT 槽＋jmp-thunk 带＋上游 E8 callers")
TX = next(s for s in ssecs if s[0] == ".text")
txva, txoff, txsize = TX[1], TX[3], TX[4]
TXB = sdata[txoff:txoff + txsize]

check(len(dlls) == len(PIN["IMPORT_DLLS"]) == 7, "S2 dll count")
check(dlls == PIN["IMPORT_DLLS"], "S2 dll list")
check(len(imports) == PIN["IMPORT_COUNT"] == 261, "S2 import count")
for pat, entries in sorted(PIN["CRT_IMPORTS"].items()):
    for e in entries:
        got = imports.get(int(e["slot"], 16))
        check(got == e["name"], "S2 CRT %s %s" % (pat, e["slot"]))
A("  CRT 族导入 11 槽机读（导入描述符全走）＝{_initterm_e@0x15041214/_initterm@0x15041218/"
  "_onexit@0x15041244/__dllonexit@0x15041248/_unlock@0x15041250/_lock@0x15041254/"
  "_amsg_exit@0x15041224/_except_handler4_common@0x1504122c/__crtUnhandledException@"
  "0x1504123c/__crtTerminateProcess@0x15041238/__CppXcptFilter@0x15041228}＋KERNEL32!"
  "IsDebuggerPresent@0x150410b0")

slots = [(s, n) for s, n in PIN["INITTERM_SLOTS"]]
check(slots == [("0x15041214", "MSVCR120.dll!_initterm_e"),
                ("0x15041218", "MSVCR120.dll!_initterm")], "S2 initterm slots")
for c in PIN["INITTERM_CALLERS"]:
    site = int(c["site"], 16)
    b = rb(site, 6)
    check(b[:2] == b"\xff\x25", "S2 caller %s ff25" % c["site"])
    slot = struct.unpack_from("<I", b, 2)[0]
    check(imports.get(slot) == c["slot"], "S2 caller %s slot name" % c["site"])
A("  _initterm/_initterm_e 上游直查＝.text 全扫 ff15/ff25 仅得 2 站＝jmp-thunk 自身"
  " {0x1503fd8e→jmp[_initterm]·0x1503fd94→jmp[_initterm_e]}＝真实调用方经 E8 达桩")

hosts = {}
for h in PIN["CRT_INIT_HOSTS"]:
    hosts.setdefault(h["host_head"], []).append(h)
check(len(hosts) == 1 and "0x1503fd8e" in hosts, "S2 single host")
hp = hosts["0x1503fd8e"][0]
cpin, _ = pin_canon_local(int(hp["host_head"], 16))
check(cpin["size"] == hp["host_size"] == 60, "S2 host size")
check(cpin["sha256"] == hp["sha256"], "S2 host sha")
check(cpin["head8"] == hp["head8"] == "ff2518120415ff25", "S2 host head8")
check(cpin["end"] == "0x1503fdca" == hp["host_end"], "S2 host end")
check(cpin["insns_n"] == hp["insns_n"] == 12 and cpin["form"] == "cc_wall", "S2 host form")
b1 = rb(0x1503fd8e, 6)
b2 = rb(0x1503fd94, 6)
check(b1 == bytes.fromhex("ff2518120415"), "S2 stub fd8e bytes")
check(b2 == bytes.fromhex("ff2514120415"), "S2 stub fd94 bytes")
check(imports.get(struct.unpack_from("<I", b1, 2)[0]) == "MSVCR120.dll!_initterm", "S2 fd8e->initterm")
check(imports.get(struct.unpack_from("<I", b2, 2)[0]) == "MSVCR120.dll!_initterm_e", "S2 fd94->initterm_e")
A("  **init 侧配对体＝jmp-thunk 带 0x1503fd8e 60B/12 insns cc_wall extent/sha256 live==PIN"
  " 首钉 {fd8e=jmp[0x15041218]→_initterm·fd94=jmp[0x15041214]→_initterm_e·fd9a push/call/"
  "pop/ret 反入 trampoline·fda6..fdc4 六 jmp 桩}＝位处三族带外（OUTSIDE）**")

fam_segs = []
for fam in PIN["JOIN_R309"]["F_BAND_SEGS"]:
    for seg in fam["segments"]:
        fam_segs.append((fam["family"], int(seg["seg"][0], 16), int(seg["seg"][1], 16)))


def classify(v):
    for fam, lo, hi in fam_segs:
        if lo <= v < hi:
            return fam
    if GAP_LO <= v < GAP_HI:
        return "GAP"
    return "OUTSIDE"


check(classify(0x1503fd8e) == PIN["INIT_BAND_CLASS"] == "OUTSIDE", "S2 init band class")
itc = PIN["INIT_THUNK_CALLERS"]
check(len(itc) == 2, "S2 thunk caller count")
for c in itc:
    site = int(c["site"], 16)
    tgt = int(c["target"], 16)
    b = rb(site, 5)
    check(b[0] == 0xE8 and c["mnem"] == "call", "S2 thunk caller %s E8" % c["site"])
    rel = struct.unpack_from("<i", b, 1)[0]
    check(site + 5 + rel == tgt, "S2 thunk caller %s rel target" % c["site"])
    check(tgt in (0x1503fd8e, 0x1503fd94), "S2 thunk caller %s target" % c["site"])
    check(GAP_LO <= site < GAP_HI, "S2 thunk caller %s in GAP" % c["site"])
site_e = int(next(c for c in itc if c["target"] == "0x1503fd94")["site"], 16)
site_i = int(next(c for c in itc if c["target"] == "0x1503fd8e")["site"], 16)
check(site_e == 0x1503f492 and site_i == 0x1503f4a7, "S2 caller sites")
check(site_e < site_i, "S2 initterm_e before initterm site order")
A("  **上游 E8 callers＝{0x1503f492→_initterm_e 桩·0x1503f4a7→_initterm 桩}双双∈GAP 带"
  "＝启动序位序机读＝f492 低址先现于 f4a7（语义 UNPROVEN·仅位序观察）**")

# ================= S3 面②：teardown caller 站带归属定谳 =================
A("[S3] 面②＝teardown caller 站带归属定谳＝E8 全扫描＋归属机读")
# thunk 桩名机读基准＝JOIN_R309 F_BAND_SEGS ff25_slots 解码
slot_name = {}
for fam in PIN["JOIN_R309"]["F_BAND_SEGS"]:
    for seg in fam["segments"]:
        a = int(seg["seg"][0], 16)
        bnd = int(seg["seg"][1], 16)
        blob = rb(a, bnd - a)
        for ins in md.disasm(blob, a):
            # PIN ff25_slots 实为 ff25/ff15 混载 IAT 站表（ec3f/ecd7 为 ff15 call [IAT]）
            if (ins.mnemonic == "jmp" and ins.bytes.startswith(b"\xff\x25")) or \
               (ins.mnemonic == "call" and ins.bytes.startswith(b"\xff\x15")):
                slot = struct.unpack_from("<I", ins.bytes, 2)[0]
                slot_name[ins.address] = (slot, imports.get(slot, "?"))
        for st, nm in seg["ff25_slots"]:
            got = slot_name.get(int(st, 16))
            check(got is not None and got[1] == nm, "S3 ff25 %s name" % st)
for t in PIN["TEARDOWN_CALLERS"]:
    tgt = int(t["thunk"], 16)
    got = slot_name.get(tgt)
    check(got is not None and got[1] == t["name"], "S3 thunk %s name" % t["thunk"])
    callers = []
    j = 0
    while j < len(TXB) - 5:
        if TXB[j] == 0xE8:
            rel = struct.unpack_from("<i", TXB, j + 1)[0]
            if txva + j + 5 + rel == tgt:
                callers.append("0x%08x" % (txva + j))
            j += 1
        else:
            j += 1
    check(callers == t["callers"], "S3 thunk %s callers" % t["thunk"])
    cls = [classify(int(c, 16)) for c in callers]
    pin_cls = next(x for x in PIN["TEARDOWN_CALLER_CLASS"] if x["name"] == t["name"])
    check(cls == pin_cls["class"], "S3 thunk %s class" % t["thunk"])
    A("  %s 桩 %s←E8 %s＝%s" % (t["name"].split("!")[1], t["thunk"],
                                 ",".join(t["callers"]), "+".join(cls)))
fam1_n = sum(1 for x in PIN["TEARDOWN_CALLER_CLASS"] for c in x["class"] if c == "FAM1")
gap_n = sum(1 for x in PIN["TEARDOWN_CALLER_CLASS"] for c in x["class"] if c == "GAP")
check(fam1_n == 4 and gap_n == 3, "S3 class tally")
A("  **teardown 拆卸链上游归属定谳＝FAM1 内 4 站 {ec7e/ecb8/ecec/ed09}＋GAP 启动域 3 站"
  " {f237 type_info dtor/f35a+f477 _amsg_exit}＝机读归属**")

# ================= S4 GAP 带边界 =================
A("[S4] GAP 带 [0x1503eef7,0x1503fad4)＝init/startup 未钉域")
fam1_end = [t["common_end"] for t in PIN["JOIN_R309"]["F_BAND_SEGS"] if t["family"] == "FAM1"][0]
fam2_first = PIN["JOIN_R309"]["F_BAND_SEGS"][1]["segments"][0]["seg"][0]
check(int(fam1_end, 16) == GAP_LO, "S4 gap lo == FAM1 common_end")
check(int(fam2_first, 16) == GAP_HI, "S4 gap hi == FAM2 first seg")
gap_size = GAP_HI - GAP_LO
check(gap_size == 3037, "S4 gap size 3037B")
in_gap = [c for c in PIN["INIT_THUNK_CALLERS"]] + \
    [{"site": c} for x in PIN["TEARDOWN_CALLER_CLASS"] for c in x["callers"]
     if classify(int(c, 16)) == "GAP"]
check(all(GAP_LO <= int(x["site"], 16) < GAP_HI for x in in_gap) and len(in_gap) == 5, "S4 five GAP sites")
A("  GAP 带边界机读＝FAM1 common_end 0x1503eef7 起·FAM2 首 seg 0x1503fad4 止＝%dB" % gap_size)
A("  五站俱在＝{f492/f4a7 init callers＋f237 type_info dtor caller＋f35a/f477 _amsg_exit"
  " callers}＝**GAP 带＝init/startup 域（own-body 展开域窗沿留承）**")

# ================= S5 增量批次 =================
A("[S5] 增量批次＝CRT 域词外延（如实登记）")
check(True, "S5 marker")
A("  init host 本名/调用序列语义/GAP 各体业务语义＝UNPROVEN 承域窗沿留（不硬凑·进度如实）"
  "＝R304–R309 沿留余项承原样")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
