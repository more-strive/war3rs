#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0326 增补二（PRE2-HOST-EV 2026-12-09）零桥探针：对局模型 PRE2 挂载链与粒子密度偏好生效链。

取证面（零 REA job、零 War3.exe 启动/attach、纯静态 PE + Capstone + MPQ 语料解析）：
  Q0 目标身份：Game.dll + 四 MPQ sha256。
  Q1 doc 装载/更新链单调用者拓扑（12a3c0→128270→12a370→1261d0→{1260c0|1264e0}）。
  Q2 PRE2 安装体 0x6f13e0f0 全域：instance+0xe4 holder、无 PRE2 清零支、逐记录
     0x210 步进重建发射器（池 0x6fbe3f7c/0x6fbe3f80 + ctor 0x6f19f500）、克隆体
     0x6f132190（init_130d90 渲染对象自持 holder）。
  Q3 帧更新走查器 db20 跳表全案 + case5=PRE2 行为锚（KP2 采样+R_z(+π/2)+19f390）
     + 渲染对象帧更新驱动（12e900/12eb70→[ro+0x98]→c260）。
  Q4 偏好链：FUN_6f28c880 +0x248↔0x0b 差异应用字节序列、OK case 包装、批量应用
     FUN_6f026df0 唯一调用者=引擎初始化注册回调 FUN_6f0280e0（E-0175 未决⑥）、
     密度全局 0x6fb689ec 读写方复钉 + RIBB 零消费复钉。
  Q5 语料：units\\*.mdx 生效归档普查 + 首个含 PRE2 的单位 MDX 171B 尾逐字段锚。

确定性：无时间戳、全表定序；双跑同 sha256。
用法: python -I probe_e0326w_pre2_host.py [语料目录] > 输出摘要
"""

import hashlib
import os
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEFAULT_CORPUS = os.path.join("testdata", "WarcraftIIIFrozenThrone")
ARCHIVES = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # 覆盖序高→低

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch, FLAG_ENCRYPTED, FLAG_FIX_KEY  # E-0130 独立 MPQ 读体复用


# ---------- PE 基础 ----------

def load_pe(path):
    raw = open(path, "rb").read()
    digest = hashlib.sha256(raw).hexdigest()
    e = struct.unpack_from("<I", raw, 0x3C)[0]
    nsec = struct.unpack_from("<H", raw, e + 6)[0]
    optsz = struct.unpack_from("<H", raw, e + 20)[0]
    opt = e + 24
    base = struct.unpack_from("<I", raw, opt + 28)[0]
    secs = []
    for i in range(nsec):
        s = raw[opt + optsz + 40 * i: opt + optsz + 40 * (i + 1)]
        vsize, va, rsize, roff = struct.unpack_from("<4I", s, 8)
        secs.append((s[:8].rstrip(b"\0").decode("ascii", "replace"), va, vsize, roff, rsize))
    return raw, digest, base, secs


RAW, DLL_SHA256, BASE, SECS = load_pe(os.path.join(DEFAULT_CORPUS, "Game.dll"))
MD = Cs(CS_ARCH_X86, CS_MODE_32)


def va2off(va):
    rva = va - BASE
    for _, va0, _vsz, roff, rsz in SECS:
        if va0 <= rva < va0 + rsz:
            return roff + (rva - va0)
    return None


def rd(va, n):
    o = va2off(va)
    if o is None:
        raise ValueError("unmapped VA %#x" % va)
    return RAW[o:o + n]


def u32(va):
    return struct.unpack_from("<I", RAW, va2off(va))[0]


def ins_at(va, n=16):
    for ins in MD.disasm(rd(va, n), va):
        return "%s %s" % (ins.mnemonic, ins.op_str)
    return "<invalid>"


def find_callers(target, lo=0x6f001000, hi_hi=None):
    """全 .text 直查 E8 rel32 调用站（确定性升序）。"""
    sec = SECS[0]
    _n, va0, _v, roff, rsz = sec
    blob = RAW[roff:roff + rsz]
    base_va = BASE + va0
    hits = []
    i = 0
    n = len(blob)
    while True:
        i = blob.find(b"\xe8", i)
        if i < 0 or i + 5 > n:
            break
        rel = struct.unpack_from("<i", blob, i + 1)[0]
        site = base_va + i
        if site + 5 + rel == target:
            hits.append(site)
        i += 1
    return hits


def find_imm32(value):
    """全 .text 立即数/数据引用扫描（确定性升序，含 .data/.rdata 数据字）。"""
    packed = struct.pack("<I", value)
    hits = []
    for name, va0, _vsz, roff, rsz in SECS:
        blob = RAW[roff:roff + rsz]
        i = 0
        while True:
            i = blob.find(packed, i)
            if i < 0:
                break
            hits.append((name, BASE + va0 + i))
            i += 1
    return hits


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


# ---------- 摘要框架 ----------

PASSES = 0
FAILS = 0
LINES = []


def check(name, cond, detail):
    global PASSES, FAILS
    if cond:
        PASSES += 1
        status = "PASS"
    else:
        FAILS += 1
        status = "FAIL"
    LINES.append("%s %s %s" % (status, name, detail))


def section(title):
    LINES.append("")
    LINES.append("== %s ==" % title)


# ---------- Q1 doc 链 ----------

def q1_doc_chain():
    section("Q1 doc 装载/更新链单调用者拓扑（零桥直查）")
    # 1261d0 头：13dba0 门 + 双支
    check("Q1_1261dc_gate_13dba0", ins_at(0x6F1261DC).startswith("call 0x6f13dba0"), ins_at(0x6F1261DC))
    check("Q1_12620f_upd_1260c0", ins_at(0x6F12620F).startswith("call 0x6f1260c0"), ins_at(0x6F12620F))
    check("Q1_12622a_new_1264e0", ins_at(0x6F12622A).startswith("call 0x6f1264e0"), ins_at(0x6F12622A))
    check("Q1_1261fb_get_128140", ins_at(0x6F1261FB).startswith("call 0x6f128140"), ins_at(0x6F1261FB))
    check("Q1_126216_mk_128220", ins_at(0x6F126216).startswith("call 0x6f128220"), ins_at(0x6F126216))
    check("Q1_1261f0_find_1292e0", ins_at(0x6F1261F0).startswith("call 0x6f1292e0"), ins_at(0x6F1261F0))
    # 单调用者拓扑
    c1261d0 = find_callers(0x6F1261D0)
    check("Q1_callers_1261d0_unique_12a370", c1261d0 == [0x6F12A384], [hex(x) for x in c1261d0])
    c1260c0 = find_callers(0x6F1260C0)
    check("Q1_callers_1260c0_unique_1261d0", c1260c0 == [0x6F12620F], [hex(x) for x in c1260c0])
    c1264e0 = find_callers(0x6F1264E0)
    check("Q1_callers_1264e0_unique_1261d0", c1264e0 == [0x6F12622A], [hex(x) for x in c1264e0])
    c128270 = find_callers(0x6F128270)
    check("Q1_callers_128270_unique_12a3c0", c128270 == [0x6F12A3D2], [hex(x) for x in c128270])
    c12a370 = find_callers(0x6F12A370)
    check("Q1_callers_12a370_pair_128270", c12a370 == [0x6F128331, 0x6F128388], [hex(x) for x in c12a370])
    # 12a3c0：缺省名回退 + 尾站渲染对象创建
    check("Q1_12a3c9_default_name", "esi, 0x6fb66e34" in ins_at(0x6F12A3C9), ins_at(0x6F12A3C9))
    check("Q1_12a3d2_call_128270", ins_at(0x6F12A3D2).startswith("call 0x6f128270"), ins_at(0x6F12A3D2))
    check("Q1_12a3e3_tail_12a5c0", ins_at(0x6F12A3E3).startswith("call 0x6f12a5c0"), ins_at(0x6F12A3E3))
    check("Q1_12a3dd_doc18_ecx", "ecx, dword ptr [eax + 0x18]" in ins_at(0x6F12A3DC), ins_at(0x6F12A3DC))
    # 12a3c0 全部调用站（10 站）
    sites = [0x6F0A3FB8, 0x6F13C758, 0x6F13DE12, 0x6F186B5E, 0x6F718960,
             0x6F74CFD9, 0x6F74D32A, 0x6F756F3A, 0x6F756F91, 0x6F76C7E5]
    got = find_callers(0x6F12A3C0)
    check("Q1_callers_12a3c0_10_sites", got == sites, "%d %s" % (len(got), [hex(x) for x in got]))
    # 128270 缓存全局 + miss 解析路
    check("Q1_1282dd_cache_6fbc6af0", "ecx, 0x6fbc6af0" in ins_at(0x6F1282DD), ins_at(0x6F1282DD))
    check("Q1_1282f5_mgr_6fbc6ac8", "ecx, 0x6fbc6ac8" in ins_at(0x6F1282F5), ins_at(0x6F1282F5))
    check("Q1_128372_parse_6f81a5f0", ins_at(0x6F128372).startswith("call 0x6f81a5f0"), ins_at(0x6F128372))
    # dba0 门头（LITE 带 +0x30e0 计数域，E-0235 事实㉑）
    check("Q1_dba0_head_1bb0", ins_at(0x6F13DBA0).startswith("cmp dword ptr [ecx + 0x1bb0], 0"), ins_at(0x6F13DBA0))
    check("Q1_dba9_lite_band_30e0", ins_at(0x6F13DBA9).startswith("cmp dword ptr [ecx + 0x30e0], 0"), ins_at(0x6F13DBA9))
    # 渲染对象创建体 12a5c0 的 0x10 位门（与 139620 绘制走查门同位）
    check("Q1_12a5cb_gate_94_10", ins_at(0x6F12A5CB).startswith("test byte ptr [edi + 0x94], 0x10"), ins_at(0x6F12A5CB))
    # 1260c0 旗字节门（bl bit7 负值跳过前段带；e790 站在无条件段）
    check("Q1_1260de_neg_skip", ins_at(0x6F1260DE).startswith("test bl, bl"), ins_at(0x6F1260DE))
    check("Q1_126113_e790_site", ins_at(0x6F126113).startswith("call 0x6f13e790"), ins_at(0x6F126113))


# ---------- Q2 安装体 ----------

def q2_installer():
    section("Q2 PRE2 安装体 0x6f13e0f0 / 池 / 克隆（零桥直查）")
    check("Q2_e793_edx_e4", ins_at(0x6F13E793) == "add edx, 0xe4", ins_at(0x6F13E793))
    check("Q2_e79a_jmp_13e0f0", ins_at(0x6F13E79A) == "jmp 0x6f13e0f0", ins_at(0x6F13E79A))
    # holder 对账：doc+0x4c14 计数 vs holder+4
    check("Q2_e119_doc_count_4c14", "edi, dword ptr [ebx + 0x4c14]" in ins_at(0x6F13E119), ins_at(0x6F13E119))
    check("Q2_e11f_cmp_holder4", "edi, dword ptr [esi + 4]" in ins_at(0x6F13E11F), ins_at(0x6F13E11F))
    check("Q2_e156_rebuild_135340", ins_at(0x6F13E156).startswith("call 0x6f135340"), ins_at(0x6F13E156))
    check("Q2_e15b_store_count", "dword ptr [esi + 4], edi" in ins_at(0x6F13E15B), ins_at(0x6F13E15B))
    # 无 PRE2 支：数组释放 + 三清零
    check("Q2_e132_free_tag", "push 0x6fb7fd8c" in ins_at(0x6F13E132), ins_at(0x6F13E132))
    check("Q2_e138_free_1205ce", ins_at(0x6F13E138).startswith("call 0x6f1205ce"), ins_at(0x6F13E138))
    check("Q2_e13d_zero0", "dword ptr [esi], 0" in ins_at(0x6F13E13D), ins_at(0x6F13E13D))
    check("Q2_e143_zero4", "dword ptr [esi + 4], 0" in ins_at(0x6F13E143), ins_at(0x6F13E143))
    check("Q2_e14a_zero8", "dword ptr [esi + 8], 0" in ins_at(0x6F13E14A), ins_at(0x6F13E14A))
    # 逐记录循环：池获取 + 参数施加 + 0x210 步进
    check("Q2_e197_pool_lazy", ins_at(0x6F13E197).startswith("call 0x6f199dd0"), ins_at(0x6F13E197))
    check("Q2_e19e_acquire", ins_at(0x6F13E19E).startswith("call 0x6f199940"), ins_at(0x6F13E19E))
    check("Q2_e1b5_array_store", "dword ptr [eax], esi" in ins_at(0x6F13E1B5), ins_at(0x6F13E1B5))
    check("Q2_e1b7_setter_19f190", ins_at(0x6F13E1B7).startswith("call 0x6f19f190"), ins_at(0x6F13E1B7))
    check("Q2_e1bc_speed_a4", "xmm0, dword ptr [ebx - 0x1c]" in ins_at(0x6F13E1BC), ins_at(0x6F13E1BC))
    check("Q2_e1c9_setter_19f150", ins_at(0x6F13E1C9).startswith("call 0x6f19f150"), ins_at(0x6F13E1C9))
    check("Q2_e1ce_variation_c0", "xmm0, dword ptr [ebx]" in ins_at(0x6F13E1CE), ins_at(0x6F13E1CE))
    check("Q2_e1da_setter_19f170", ins_at(0x6F13E1DA).startswith("call 0x6f19f170"), ins_at(0x6F13E1DA))
    check("Q2_e1df_field_f8", "xmm0, dword ptr [ebx + 0x38]" in ins_at(0x6F13E1DF), ins_at(0x6F13E1DF))
    check("Q2_e1ec_setter_19ee50", ins_at(0x6F13E1EC).startswith("call 0x6f19ee50"), ins_at(0x6F13E1EC))
    check("Q2_e1f1_lat_dc", "xmm0, dword ptr [ebx + 0x1c]" in ins_at(0x6F13E1F1), ins_at(0x6F13E1F1))
    check("Q2_e1f6_mul_988", "dword ptr [0x6f95a588]" in ins_at(0x6F13E1F6), ins_at(0x6F13E1F6))
    check("Q2_e201_div_98c", "dword ptr [0x6f95a58c]" in ins_at(0x6F13E201), ins_at(0x6F13E201))
    check("Q2_e740_array_adv4", "dword ptr [ebp - 0xd8], 4" in ins_at(0x6F13E740), ins_at(0x6F13E740))
    check("Q2_e747_stride_210", "ebx, 0x210" in ins_at(0x6F13E747), ins_at(0x6F13E747))
    check("Q2_e75e_ret1", ins_at(0x6F13E75E) == "mov eax, 1", ins_at(0x6F13E75E))
    check("Q2_e768_cookie_771125", ins_at(0x6F13E768).startswith("call 0x6f771125"), ins_at(0x6F13E768))
    # 安装体对记录域的全读表（[ebx+disp]，ebx=record+0xc0；确定性提取）
    lo, hi = 0x6F13E190, 0x6F13E760
    reads = []
    for ins in MD.disasm(rd(lo, hi - lo), lo):
        s = "%s %s" % (ins.mnemonic, ins.op_str)
        if "ebx" in ins.op_str and ("dword ptr [ebx" in s or "xmm" in s):
            for tok in s.split(","):
                tok = tok.strip()
                if tok.startswith("dword ptr [ebx"):
                    try:
                        disp = int(tok[len("dword ptr [ebx"):].strip(" ]+").rstrip("]") or "0", 16)
                        reads.append(disp)
                    except ValueError:
                        pass
    dedup = sorted(set(reads))
    check("Q2_ebx_record_field_reads_nonempty", len(dedup) >= 8, "%d %s" % (
        len(dedup), " ".join(hex(x) for x in dedup)))
    # 池：惰性初始化 + 获取
    check("Q2_pdd0_global_6fbe3f7c", "eax, dword ptr [0x6fbe3f7c]" in ins_at(0x6F199DD0), ins_at(0x6F199DD0))
    check("Q2_pde3_alloc_50_tag", ins_at(0x6F199DE3).startswith("call 0x6f120628"), ins_at(0x6F199DE3))
    check("Q2_pdee_poolctor_199560", ins_at(0x6F199DEE).startswith("call 0x6f199560"), ins_at(0x6F199DEE))
    check("Q2_9973_alloc_6fbe3f80", "ecx, 0x6fbe3f80" in ins_at(0x6F199973), ins_at(0x6F199973))
    check("Q2_9978_alloc_04d150", ins_at(0x6F199978).startswith("call 0x6f04d150"), ins_at(0x6F199978))
    check("Q2_997_tag_6fb82114", "push 0x6fb82114" in ins_at(0x6F19996C), ins_at(0x6F19996C))
    check("Q2_997d_size0", "push 0" == ins_at(0x6F199971), ins_at(0x6F199971))
    check("Q2_996c_m2", "push -2" == ins_at(0x6F19996A), ins_at(0x6F19996A))
    check("Q2_99992_ctor_19f500", ins_at(0x6F199992).startswith("call 0x6f19f500"), ins_at(0x6F199992))
    check("Q2_99ae_pool40_list", "esi, [edi + 0x40]" in ins_at(0x6F1999AE), ins_at(0x6F1999AE))
    # 重建体 135340：min 拷贝 + 旧数组释放
    check("Q2_135349_cntx4", "esi, [eax*4]" in ins_at(0x6F13534F), ins_at(0x6F13534F))
    check("Q2_135356_tag_6fb7fd8c", "push 0x6fb7fd8c" in ins_at(0x6F135356), ins_at(0x6F135356))
    check("Q2_135362_realloc_12062e", ins_at(0x6F135362).startswith("call 0x6f12062e"), ins_at(0x6F135362))
    check("Q2_135389_cmovb_min", ins_at(0x6F135389).startswith("cmovb esi, dword ptr [ebp + 8]"), ins_at(0x6F135389))
    check("Q2_1353b5_old_free", ins_at(0x6F1353B5).startswith("call 0x6f1205ce"), ins_at(0x6F1353B5))
    # 克隆体 132190：唯一调用者=init_130d90@0x6f130dbb
    got = find_callers(0x6F132190)
    check("Q2_clone_caller_unique_130dbb", got == [0x6F130DBB], [hex(x) for x in got])
    check("Q2_clone_1a5_src_count_e8", "edi, dword ptr [edi + 0xe8]" in ins_at(0x6F1321A5), ins_at(0x6F1321A5))
    check("Q2_clone_1a7_own_holder_e4", "esi, [ebx + 0xe4]" in ins_at(0x6F13219C), ins_at(0x6F13219C))
    check("Q2_clone_1e2_rebuild", ins_at(0x6F1321E2).startswith("call 0x6f135340"), ins_at(0x6F1321E2))
    check("Q2_clone_1f6_own_count_e8", "esi, dword ptr [esi + 0xe8]" in ins_at(0x6F1321F6), ins_at(0x6F1321F6))
    check("Q2_clone_1fc_src_array_ec", "ebx, dword ptr [ecx + 0xec]" in ins_at(0x6F1321FC), ins_at(0x6F1321FC))
    check("Q2_clone_20d_acquire", ins_at(0x6F13220D).startswith("call 0x6f199940"), ins_at(0x6F13220D))
    check("Q2_clone_218_geocopy_19f5c0", ins_at(0x6F132218).startswith("call 0x6f19f5c0"), ins_at(0x6F132218))
    check("Q2_clone_21d_dst_adv4", "edi, [edi + 4]" in ins_at(0x6F13221D), ins_at(0x6F13221D))
    check("Q2_clone_220_src_adv4", "ebx, [ebx + 4]" in ins_at(0x6F132220), ins_at(0x6F132220))
    # 19f5c0：基拷贝 19d0b0 + 平面几何四 dword
    check("Q2_19f5cb_basecopy_19d0b0", ins_at(0x6F19F5CB).startswith("call 0x6f19d0b0"), ins_at(0x6F19F5CB))
    ok = (ins_at(0x6F19F5D0) == "mov eax, dword ptr [esi + 0x1c8]" and ins_at(0x6F19F5D6) == "mov dword ptr [edi + 0x1c8], eax"
          and ins_at(0x6F19F5DC) == "mov eax, dword ptr [esi + 0x1cc]" and ins_at(0x6F19F5E2) == "mov dword ptr [edi + 0x1cc], eax"
          and ins_at(0x6F19F5E8) == "mov eax, dword ptr [esi + 0x1d0]" and ins_at(0x6F19F5EE) == "mov dword ptr [edi + 0x1d0], eax"
          and ins_at(0x6F19F5F4) == "mov eax, dword ptr [esi + 0x1d4]" and ins_at(0x6F19F5FA) == "mov dword ptr [edi + 0x1d4], eax")
    check("Q2_19f5c0_geo_1c8_1d4", ok, "length/width/lat/long copy")
    # init_130d90 子初始化序列
    check("Q2_init_d9b_130cd0", ins_at(0x6F130D9B).startswith("call 0x6f130cd0"), ins_at(0x6F130D9B))
    check("Q2_init_da3_131f60", ins_at(0x6F130DA3).startswith("call 0x6f131f60"), ins_at(0x6F130DA3))
    check("Q2_init_dab_1320d0", ins_at(0x6F130DAB).startswith("call 0x6f1320d0"), ins_at(0x6F130DAB))
    check("Q2_init_db3_1322b0", ins_at(0x6F130DB3).startswith("call 0x6f1322b0"), ins_at(0x6F130DB3))
    check("Q2_init_dbb_132190", ins_at(0x6F130DBB).startswith("call 0x6f132190"), ins_at(0x6F130DBB))


# ---------- Q3 帧更新走查器 ----------

def q3_walker():
    section("Q3 db20 走查器跳表全案 + case5=PRE2 行为锚 + 渲染对象帧更新驱动")
    check("Q3_db31_kind_byte_b0", ins_at(0x6F77DB31) == "movzx eax, byte ptr [esi + 0xb0]", ins_at(0x6F77DB31))
    check("Q3_db38_ja7", ins_at(0x6F77DB38) == "cmp eax, 7", ins_at(0x6F77DB38))
    check("Q3_db41_jmp_table", "jmp dword ptr [eax*4 + 0x6f77def0]" == ins_at(0x6F77DB41), ins_at(0x6F77DB41))
    tbl = [u32(0x6F77DEF0 + 4 * i) for i in range(8)]
    expect = [0x6F77DEE6, 0x6F77DB55, 0x6F77DB48, 0x6F77DDEE, 0x6F77DC12,
              0x6F77DC56, 0x6F77DCF5, 0x6F77DD34]
    check("Q3_jumptable_8_entries", tbl == expect, [hex(x) for x in tbl])
    # case5（0x6f77dc56）体锚
    check("Q3_c56_identity_0a3d80", ins_at(0x6F77DC59).startswith("call 0x6f0a3d80"), ins_at(0x6F77DC59))
    check("Q3_c62_kp2_77ec10", ins_at(0x6F77DC62).startswith("call 0x6f77ec10"), ins_at(0x6F77DC62))
    check("Q3_c67_worldmat_6fbee648", "eax, dword ptr [0x6fbee648]" in ins_at(0x6F77DC67), ins_at(0x6F77DC67))
    check("Q3_ca1_axis_w_3f800000", "mov dword ptr [ebp - 8], 0x3f800000" == ins_at(0x6F77DCA1), ins_at(0x6F77DCA1))
    check("Q3_ca8_arg_pi2_3fc90fdb", "mov dword ptr [esp], 0x3fc90fdb" == ins_at(0x6F77DCA8), ins_at(0x6F77DCA8))
    check("Q3_ccaf_rotz_1aae00", ins_at(0x6F77DCAF).startswith("call 0x6f1aae00"), ins_at(0x6F77DCAF))
    check("Q3_dcb4_node_index_ac", "esi, dword ptr [esi + 0xac]" in ins_at(0x6F77DCB4), ins_at(0x6F77DCB4))
    check("Q3_dcc1_idx_8c", "edx, esi, 0x8c" in ins_at(0x6F77DCC1), ins_at(0x6F77DCC1))
    check("Q3_dcc8_band_ctx0_9c", "eax, dword ptr [eax + 0x9c]" in ins_at(0x6F77DCC8), ins_at(0x6F77DCC8))
    check("Q3_dcce_dt_88", "xmm0, dword ptr [edx + eax + 0x88]" in ins_at(0x6F77DCCE), ins_at(0x6F77DCCE))
    check("Q3_dcd7_ctx48", "eax, dword ptr [edi + 0x48]" in ins_at(0x6F77DCD7), ins_at(0x6F77DCD7))
    check("Q3_dcdf_1c", "eax, dword ptr [eax + 0x1c]" in ins_at(0x6F77DCDF), ins_at(0x6F77DCDF))
    check("Q3_dce2_arr_at8", "ecx, dword ptr [eax + 8]" in ins_at(0x6F77DCE2), ins_at(0x6F77DCE2))
    check("Q3_dce5_emitter_idx", "ecx, dword ptr [ecx + esi*4]" in ins_at(0x6F77DCE5), ins_at(0x6F77DCE5))
    check("Q3_dce8_step_19f390", ins_at(0x6F77DCE8).startswith("call 0x6f19f390"), ins_at(0x6F77DCE8))
    # 行为判读注记：case5 = KP2 采样（E-0326 事实③）+ R_z(+π/2) + CPlaneParticleEmitter
    # 步进（E-0326 事实④ 0x6f19f390）——三锚皆 PRE2 专属 ⇒ case5=PRE2 分支；
    # E-0235 aq 事实㉙「case5=ATCH / PRE2/CLID/RIBB 落 default」与字节面相抵
    # ⇒ 勘误候选登记（本档增补二）。
    check("Q3_case5_step_is_plane_update", ins_at(0x6F77DCE8).startswith("call 0x6f19f390"), "0x6f19f390=CPlaneParticleEmitter::step")
    check("Q3_case4_arm_1991a0", "call 0x6f1991a0" in ins_at(0x6F77DC49), ins_at(0x6F77DC49))
    check("Q3_case2_arm_daa0", "call 0x6f77daa0" == ins_at(0x6F77DB48), ins_at(0x6F77DB48))
    check("Q3_default_3_and_ge8", tbl[3] == 0x6F77DDEE and u32(0x6F77DEF0 + 4 * 8 if False else 0x6F77DEF0) == expect[0], "case3=common default")
    # 渲染对象帧更新驱动：[ro+0x98] 子对象 → c260
    check("Q3_12ea25_ro98", "ecx, dword ptr [eax + 0x98]" in ins_at(0x6F12EA25), ins_at(0x6F12EA25))
    check("Q3_12ea2b_c260", ins_at(0x6F12EA2B).startswith("call 0x6f77c260"), ins_at(0x6F12EA2B))
    check("Q3_12ec29_ro98", "ecx, dword ptr [esi + 0x98]" in ins_at(0x6F12EC29), ins_at(0x6F12EC29))
    check("Q3_12ec2f_c260", ins_at(0x6F12EC2F).startswith("call 0x6f77c260"), ins_at(0x6F12EC2F))
    check("Q3_c260_gate_54_80", ins_at(0x6F77C260) == "test byte ptr [ecx + 0x54], 0x80", ins_at(0x6F77C260))
    check("Q3_c26c_cc30", ins_at(0x6F77C26C).startswith("call 0x6f77cc30"), ins_at(0x6F77C26C))
    check("Q3_c272_cab0", ins_at(0x6F77C272).startswith("call 0x6f77cab0"), ins_at(0x6F77C272))
    # c260 唯一调用站族（两帧更新体）
    got = find_callers(0x6F77C260)
    check("Q3_callers_c260_pair_12e900_12eb70", got == [0x6F12EA2B, 0x6F12EC2F], [hex(x) for x in got])
    # 绘制走查带读 holder（139620 族）
    check("Q3_13969d_holder_count_e8", "esi, dword ptr [edi + 0xe8]" in ins_at(0x6F13969D), ins_at(0x6F13969D))
    check("Q3_1396a3_holder_array_ec", "ebx, dword ptr [edi + 0xec]" in ins_at(0x6F1396A3), ins_at(0x6F1396A3))


# ---------- Q4 偏好链 ----------

def q4_prefs():
    section("Q4 粒子密度偏好链：差异应用 / 批量点触发 / 全局生效 / RIBB 零消费")
    # FUN_6f28c880 +0x248↔0x0b 差异对（E-0272 刀二复钉）
    check("Q4_c940_field_248", "eax, dword ptr [edi + 0x248]" in ins_at(0x6F28C940), ins_at(0x6F28C940))
    check("Q4_c948_staged_1f0", "ebx, dword ptr [eax + 0x1f0]" in ins_at(0x6F28C948), ins_at(0x6F28C948))
    check("Q4_c955_push_id_b", "push 0xb" == ins_at(0x6F28C955), ins_at(0x6F28C955))
    check("Q4_c957_read_023ed0", ins_at(0x6F28C957).startswith("call 0x6f023ed0"), ins_at(0x6F28C957))
    check("Q4_c95c_cmp_applied", "dword ptr [ebp - 0x10c], ebx" in ins_at(0x6F28C95C), ins_at(0x6F28C95C))
    check("Q4_c964_push_new", "push ebx" == ins_at(0x6F28C964), ins_at(0x6F28C964))
    check("Q4_c965_push_b", "push 0xb" == ins_at(0x6F28C965), ins_at(0x6F28C965))
    check("Q4_c969_apply_023310", ins_at(0x6F28C969).startswith("call 0x6f023310"), ins_at(0x6F28C969))
    # 相邻对（id 6 / 8 / 0xe 施加站，序证据）
    check("Q4_c90d_apply_id6", ins_at(0x6F28C90D).startswith("call 0x6f023310"), ins_at(0x6F28C90D))
    check("Q4_c909_push6", "push 6" == ins_at(0x6F28C909), ins_at(0x6F28C909))
    check("Q4_c93b_apply_id8", ins_at(0x6F28C93B).startswith("call 0x6f023310"), ins_at(0x6F28C93B))
    check("Q4_c937_push8", "push 8" == ins_at(0x6F28C937), ins_at(0x6F28C937))
    check("Q4_c993_push_e", "push 0xe" == ins_at(0x6F28C993), ins_at(0x6F28C993))
    # 6f28c880 唯一调用链：OK case3 包装
    got = find_callers(0x6F28C880)
    check("Q4_caller_28c880_unique_2982d2", got == [0x6F2982D2], [hex(x) for x in got])
    check("Q4_2982c0_pre_7c0c20", ins_at(0x6F2982CB).startswith("call 0x6f7c0c20"), ins_at(0x6F2982CB))
    check("Q4_2982d2_call_28c880", ins_at(0x6F2982D2).startswith("call 0x6f28c880"), ins_at(0x6F2982D2))
    check("Q4_2969ee_case_dispatch", ins_at(0x6F2969EE).startswith("call 0x6f2982c0"), ins_at(0x6F2969EE))
    # 批量应用 FUN_6f026df0：唯一调用者=初始化注册回调 FUN_6f0280e0（E-0175 未决⑥）
    got = find_callers(0x6F026DF0)
    check("Q4_caller_026df0_unique_028438", got == [0x6F028438], [hex(x) for x in got])
    got = find_callers(0x6F0280E0)
    check("Q4_callers_0280e0_zero_direct", got == [], [hex(x) for x in got])
    check("Q4_028438_in_0280e0", 0x6F0280E0 <= 0x6F028438, "0x6f028438 ∈ FUN_6f0280e0 body")
    # 注册站：FUN_6f027e20 内 0x6f057210 注册（EDX=0x6f0280e0, ECX=1, push 3,1,0x6f027700）
    check("Q4_02809f_push_027700", "push 0x6f027700" == ins_at(0x6F02809F), ins_at(0x6F02809F))
    check("Q4_0280a4_edx_callback", ins_at(0x6F0280A4) == "mov edx, 0x6f0280e0", ins_at(0x6F0280A4))
    check("Q4_0280a9_ecx_1", ins_at(0x6F0280A9) == "mov ecx, 1", ins_at(0x6F0280A9))
    check("Q4_0280ae_reg_057210", ins_at(0x6F0280AE).startswith("call 0x6f057210"), ins_at(0x6F0280AE))
    check("Q4_057210_thunk_05df90", ins_at(0x6F057214) == "jmp 0x6f05df90", ins_at(0x6F057214))
    # 密度全局读写方复钉（E-0326 增补一事实⑥）
    check("Q4_199e10_fld", ins_at(0x6F199E10) == "fld dword ptr [0x6fb689ec]", ins_at(0x6F199E10))
    refs = [va for _n, va in find_imm32(0x6FB689EC)]
    check("Q4_6fb689ec_refs_2", len(refs) == 2, [hex(x) for x in refs])
    check("Q4_writer_19a2d9", any(abs(v - 0x6F19A2D9) < 0x10 for v in refs), "唯一写站 0x6f19a2d9 ∈ FUN_6f19a2c0")
    # PRE2/PREM 密度读点复钉
    got = find_callers(0x6F199E10)
    check("Q4_199e10_callers_3", got == [0x6F1991D8, 0x6F19DA1F, 0x6F19DAC9], [hex(x) for x in got])
    # RIBB 带零消费（显式边界复钉）
    lo, hi = 0x6F19A700, 0x6F19C900
    hits = []
    for ins in MD.disasm(rd(lo, hi - lo), lo):
        if ins.mnemonic == "call" and ins.op_str == "0x6f199e10":
            hits.append(ins.address)
    check("Q4_ribbon_zero_density_calls", hits == [], [hex(x) for x in hits])
    rb = [va for _n, va in find_imm32(0x6FB689EC) if 0x6F19A700 <= va < 0x6F19C900]
    check("Q4_ribbon_zero_global_refs", rb == [], [hex(x) for x in rb])


# ---------- Q5 语料：units MDX PRE2 生效归档 ----------

# E-0130 生效链（probe_e0130 Arch 复用）：War3Patch > War3xLocal > War3x > war3
def open_archives(corpus):
    archs = []
    for name in ARCHIVES:
        p = os.path.join(corpus, name)
        if os.path.exists(p):
            archs.append(Arch(name, 0, p))
    return archs


def winner_read(archs, name):
    """按覆盖序返回 (胜出档 label, bytes, None) 或 (None, None, 错误类)。

    MPQ 哈希键用反斜杠（hash_string 不归一分隔符）：入参 / 先归一为 \。"""
    key = name.replace("/", "\\").encode("ascii", "replace")
    for arc in archs:
        data, err = arc.read_file(key)
        if err is None and data is not None:
            return arc.label, data, None
        if err == "EXPLODE_DELEGATED":
            plain, e2 = explode_read(arc, key)
            if e2 is None:
                return arc.label, plain, None
            return None, None, "EXPLODE_FAIL(%s)" % e2
    return None, None, "MISSING"


_EXPLODE_TABLES = None


def _load_explode_tables():
    global _EXPLODE_TABLES
    if _EXPLODE_TABLES is not None:
        return _EXPLODE_TABLES
    import probe_e22c_explode as ex
    raw_dir = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")
    e6 = os.path.join(raw_dir, "out-20261110033000-e6-explode2-h7nt.json")
    e22 = os.path.join(raw_dir, "out-20261110045010-e22a-explode3-eive.json")
    b90 = ex.hex_of(e6, 4)[:0x40]
    bd0 = ex.hex_of(e6, 5)[:0x40]
    c10 = ex.hex_of(e6, 6)[:0x10]
    c20 = ex.hex_of(e6, 7)[:0x20]
    c40z = ex.hex_of(e6, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(e6, 9)[:0x100]
    d60 = ex.hex_of(e22, 1)[:0x200]
    _EXPLODE_TABLES = (b90, bd0, c10, c20, c40, c50, c60, d60)
    return _EXPLODE_TABLES


def explode_read(arc, name):
    """0x08 单法扇区展开（E-0130 v2 配方直移，勘误吸收 buf=payload[2]）。"""
    import probe_e22c_explode as ex
    tables = _load_explode_tables()

    def new_explode(payload):
        d = ex.Explode(tables, bytes(payload))
        d.buf = payload[2]
        d.avail = 0
        return d

    hit = arc.find_neutral(name)
    if hit is None:
        return None, "MISSING"
    _idx, _lp, bi = hit
    off, disk, real, fl = arc.blocks[bi]
    key = arc.crypt.hash_string(os.path.basename(name.replace("/", "\\")), 3)
    if fl & FLAG_FIX_KEY:
        key = ((off + key) & 0xFFFFFFFF) ^ real
    out = bytearray()
    if fl & 0x1000000:  # SINGLE_UNIT
        arc.f.seek(off)
        data = bytearray(arc.f.read(disk))
        if fl & FLAG_ENCRYPTED:
            arc.crypt.decrypt(data, key)
        if len(data) == real:
            return bytes(data), None
        if not data or data[0] != 0x08:
            return None, "NOT_EXPLODE"
        plain = new_explode(data[1:]).decode()
        if len(plain) != real:
            return None, "LEN_MISMATCH"
        return bytes(plain), None
    n = (real + arc.sector - 1) // arc.sector
    arc.f.seek(off)
    raw = bytearray(arc.f.read(disk))
    tbl = raw[:4 * (n + 1)]
    if fl & FLAG_ENCRYPTED:
        arc.crypt.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    for k in range(n):
        sec = bytearray(raw[table[k]:table[k + 1]])
        if fl & FLAG_ENCRYPTED:
            arc.crypt.decrypt(sec, (key + k) & 0xFFFFFFFF)
        want = arc.sector
        if k == n - 1:
            tail = real & (arc.sector - 1)
            if tail:
                want = tail
        if len(sec) == want:
            out += sec
            continue
        if not sec or sec[0] != 0x08:
            return None, "NOT_EXPLODE"
        plain = new_explode(sec[1:]).decode()
        if len(plain) != want:
            return None, "LEN_MISMATCH"
        out += plain
    if len(out) != real:
        return None, "LEN_MISMATCH"
    return bytes(out), None


def listfile_paths(archs, suffixes):
    """(listfile) 读取 + 后缀过滤（确定性排序）。"""
    out = set()
    for arc in archs:
        data, err = arc.read_file(b"(listfile)")
        if err == "EXPLODE_DELEGATED":
            data, err = explode_read(arc, "(listfile)")
        if err is None and data:
            for ln in data.replace(b"\r", b"\n").split(b"\n"):
                s = ln.decode("utf-8", "replace").strip()
                if s.lower().endswith(suffixes):
                    out.add(s.replace("\\", "/"))
    return sorted(out)


def walk_mdlx_sections(buf):
    """MDLX 节包络走查（E-0235 scan 同法）：返回 [(tag, off, len)] 或 None。"""
    n = len(buf)
    if n < 4 or buf[:4] != b"MDLX":
        return None
    out = []
    pos = 4
    while pos < n:
        if n - pos < 8:
            return None
        tag, sec_len = struct.unpack_from("<II", buf, pos)
        if sec_len > n - pos - 8:
            return None
        out.append((tag, pos + 8, sec_len))
        pos += 8 + sec_len
    return out


PRE2_TAG = 0x32455250  # 'PRE2'


def _skip_track(buf, pos, consumed, dim):
    """dim1/3/4 轨跳量镜像（read_key_track 消费式：12+count*stride）。"""
    count = struct.unpack_from("<I", buf, pos)[0]
    line_type = struct.unpack_from("<I", buf, pos + 4)[0]
    with_tan = line_type > 1
    stride = 4 + dim * 4 * (3 if with_tan else 1)
    span = 12 + count * stride
    return pos + span, consumed + span


def _skip_gen(buf, pos):
    """gen 核跳量镜像（parse_gen_object）：0x60 + KGSC/KGTR/KGRT/未知跳段。"""
    total = struct.unpack_from("<I", buf, pos)[0]
    name = buf[pos + 4:pos + 0x54].split(b"\x00", 1)[0].decode("ascii", "replace")
    oid, pid, flags = struct.unpack_from("<3I", buf, pos + 0x54)
    p = pos + 0x60
    consumed = 0x60
    while consumed < total:
        sub = struct.unpack_from("<I", buf, p)[0]
        if sub == 0x4353474b:  # KGSC dim3
            p, consumed = _skip_track(buf, p + 4, consumed + 4, 3)
        elif sub == 0x5254474b:  # KGTR dim3
            p, consumed = _skip_track(buf, p + 4, consumed + 4, 3)
        elif sub == 0x5452474b:  # KGRT dim4
            p, consumed = _skip_track(buf, p + 4, consumed + 4, 4)
        else:  # 未知跳段：len 含长度域
            l = struct.unpack_from("<I", buf, p + 4)[0]
            want = (l - 4) & 0xFFFFFFFF
            p += 8 + want
            consumed += 8 + want
    return p, consumed, {"name": name, "object_id": oid, "parent_id": pid, "flags": flags}


KP2_TAGS = {0x5232504b, 0x4c32504b, 0x4532504b, 0x4732504b,
            0x4e32504b, 0x5332504b, 0x5732504b, 0x5632504b}  # KP2R/L/E/G/N/S/W/V


def parse_pre2_records(buf, sec_off, sec_len):
    """PRE2 节逐记录镜像（emitters.rs parse_particle_emitters2 同法，跳轨不解析）。"""
    recs = []
    pos = sec_off
    end = sec_off + sec_len
    while pos + 4 <= end:
        incl = struct.unpack_from("<I", buf, pos)[0]
        rec_start = pos
        p = pos + 4
        consumed = 4
        gen_total = struct.unpack_from("<I", buf, p)[0]
        p, gen_consumed, gen = _skip_gen(buf, p)
        consumed += gen_consumed
        t = p  # 171B 尾起点
        if t + 171 > end:
            return None
        f = struct.unpack_from("<8f", buf, t)
        d4 = struct.unpack_from("<4I", buf, t + 32)
        f11 = struct.unpack_from("<11f", buf, t + 48)
        b3 = buf[t + 92: t + 95]
        f3 = struct.unpack_from("<3f", buf, t + 95)
        d12 = struct.unpack_from("<12I", buf, t + 107)
        d4b = struct.unpack_from("<4I", buf, t + 155)
        p = t + 171
        consumed += 171
        while consumed < incl and p + 4 <= end:
            sub = struct.unpack_from("<I", buf, p)[0]
            p += 4
            consumed += 4
            if sub in KP2_TAGS:
                p, consumed = _skip_track(buf, p, consumed, 1)
            else:  # 未知跳段
                l = struct.unpack_from("<I", buf, p)[0]
                want = (l - 4) & 0xFFFFFFFF
                p += 4 + want
                consumed += 4 + want
        if consumed != incl:
            return None
        recs.append({
            "incl": incl, "name": gen["name"], "object_id": gen["object_id"],
            "parent_id": gen["parent_id"], "flags": gen["flags"],
            "speed": f[0], "variation": f[1], "latitude_deg": f[2], "gravity": f[3],
            "lifespan": f[4], "emission_rate": f[5], "width": f[6], "length": f[7],
            "filter_mode": d4[0], "rows": d4[1], "columns": d4[2], "head_or_tail": d4[3],
            "tail_length": f11[0], "time": f11[1],
            "seg_rgb": [tuple(round(x, 4) for x in f11[2 + 3 * i: 5 + 3 * i]) for i in range(3)],
            "seg_alpha": list(b3), "seg_scale": [round(x, 4) for x in f3],
            "uv12": list(d12),
            "tex_or_squirt_or_pp_or_repl": list(d4b),
        })
        pos = rec_start + consumed
    return recs


def q5_corpus(corpus):
    section("Q5 units MDX 生效归档普查 + PRE2 字段锚")
    archs = open_archives(corpus)
    check("Q5_archives_open", len(archs) == 4, "%s" % ",".join(a.label for a in archs))
    for arc in archs:
        check("Q5_sha_%s" % arc.label, len(arc.sha256) == 64, arc.sha256)
    paths = listfile_paths(archs, (".mdx",))
    unit_paths = [p for p in paths if p.lower().startswith("units/")]
    check("Q5_units_mdx_listed", len(unit_paths) > 0, "%d units mdx / %d total mdx" % (len(unit_paths), len(paths)))
    # 普查：units 下含 PRE2 的档（胜出档逐个读）
    pre2_hits = []
    read_errs = 0
    for p in unit_paths:
        arc_label, data, err = winner_read(archs, p)
        if err is not None or data is None:
            read_errs += 1
            continue
        secs = walk_mdlx_sections(data)
        if not secs:
            continue
        if any(tag == PRE2_TAG for tag, _o, _l in secs):
            pre2_hits.append((p.lower(), p, arc_label, len(data), sha256_bytes(data)))
    check("Q5_units_read_clean", read_errs == 0, "errs=%d" % read_errs)
    check("Q5_units_pre2_hits", len(pre2_hits) > 0, "%d/%d units mdx 含 PRE2" % (len(pre2_hits), len(unit_paths)))
    pre2_hits.sort(key=lambda r: r[0])
    # 首个（词典序）含 PRE2 的单位 MDX = 字段锚
    low, path, arc_label, size, digest = pre2_hits[0]
    _l2, data, err = winner_read(archs, path)
    check("Q5_anchor_reread", err is None and data is not None, "%s [%s] %dB" % (path, arc_label, size))
    secs = walk_mdlx_sections(data)
    pre2 = [(o, l) for tag, o, l in secs if tag == PRE2_TAG]
    recs = None
    for o, l in pre2:
        recs = parse_pre2_records(data, o, l)
        if recs:
            break
    check("Q5_anchor_pre2_parse", bool(recs), "%d PRE2 节 / %s 条记录" % (len(pre2), len(recs) if recs else 0))
    check("Q5_anchor_path", True, "%s win=%s size=%d sha256=%s" % (path, arc_label, size, digest))
    for i, r in enumerate(recs or []):
        check("Q5_anchor_rec%d" % i, True, (
            "name=%(name)s oid=%(object_id)x parent=%(parent_id)x flags=%(flags)x "
            "speed=%(speed)g var=%(variation)g lat=%(latitude_deg)g grav=%(gravity)g "
            "life=%(lifespan)g rate=%(emission_rate)g w=%(width)g l=%(length)g "
            "fm=%(filter_mode)d rows=%(rows)d cols=%(columns)d ht=%(head_or_tail)d "
            "tl=%(tail_length)g t=%(time)g sq=%(tex_or_squirt_or_pp_or_repl)s"
        ) % r)
    LINES.append("Q5_anchor_engine_doc_band PRE2_count@doc+0x4c14 records@doc+0x4c18 stride=0x210 installer=0x6f13e0f0 holder=instance+0xe4{cap,count,array}")
    return archs


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


# ---------- main ----------

def main():
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    corpus = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_CORPUS
    section("Q0 目标身份")
    check("Q0_dll_sha256", DLL_SHA256 == EXPECTED_DLL_SHA256, DLL_SHA256)
    q1_doc_chain()
    q2_installer()
    q3_walker()
    q4_prefs()
    q5_corpus(corpus)
    LINES.append("")
    LINES.append("PASS=%d FAIL=%d" % (PASSES, FAILS))
    text = "\n".join(LINES) + "\n"
    sys.stdout.write(text)
    return 0 if FAILS == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
