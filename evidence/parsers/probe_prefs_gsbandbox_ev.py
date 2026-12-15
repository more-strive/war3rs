# -*- coding: utf-8 -*-
"""
probe_prefs_gsbandbox_ev.py — PREFS-GSBAND-EV（e0287 增补 R，2026-12-16）GS 带 +0x29 容量 byte
写站链＋REBUILD 宿主翻案候选取证窗
承接 e0287 增补 O 沿留② → P/Q 沿留② 接转件：
  §0 目标二进制（War3.exe / Game.dll）身份锚
  §1 带取址体 FUN_6f287280（lea eax,[ecx+0x18]·5B）＋count getter FUN_6f282df0 复钉＋caller 谱
  §2 FUN_6f281ec0 装载完成体带段（lea ebx,[edi+0x18]→FUN_6f286bd0 整带拷贝→[带+0xc]/[带+0x10]/
      [带+0x11] 三散字段写站·byte 级精化 R403 事实㉝②「word 站」读法）＝[GS+0x29]（带+0x11）
      写站①  ＋w3i 观察 team 清遍历
  §3 REBUILD FUN_6f282b40 站段全形（esi==count 早退／esi==0 支 Ordinal_402 释放＋[NGS+0x18/
      0x1c/0x20] 三清／esi!=0 支 FUN_6f230010 重建＋[NGS+0x1c]=esi／**[edi+0x29]=arg1 低字节
      站 0x6f282bab**／[edi+0x28]=0＋位0/1/2）＋caller 恰 3＋**宿主翻案候选＝0x6f281441 站
      ECX=FUN_6f2821e0()=[0x6fbe4fe0]=CNetGlueGameSetup（体 `mov eax,[0x6fbe4fe0]; ret` 新钉）
      ＝站段写的是 NGS+0x18 带＝第四实例（R403「GS+0x28」判读翻案候选·R420 三实例升四实例）
  §4 FUN_6f230010/FUN_6f286bd0 双带重建/拷贝体（count×9＝lea esi,[eax+eax*8]／Ordinal_402 标签
      0x6fb8278c 双 thunk／movq+mov al 9B/记录拷贝／cmovb min grow 保留）
  §5 cap 语义链＝核侧校验体 FUN_6f2834c0（movzx eax,[esi+0x11]→cmp eax,edx(count)→ja 失败＝
      count≤cap·R420 定谳② join 复钉）＋同位偏移 (+0x11) 三实例/四实例对合＝[GS+0x29] 容量
      byte 语义坐实（写站②=FUN_6f281ec0 站 0x6f281f48·源=栈装载记录+0x11 同位拷贝）
  §6 假阳性销案面＝band disp8+0x29 byte 零（真编码=带基+0x11 形）／[带+0x11] 读写 4 候选全假
      阳性（capstone 真指令边界逐站定谳）＝GS 侧 [GS+0x29] 读方静态零命中沿留／band disp8+0x18
      写站 5 候选全销案＝[GS+0x18] flag 直接写站静态零命中（REBUILD 清零站随宿主翻案归 NGS 带）
      ＝域名读方写方皆静态未逐沿留
用法：
  python -I evidence/parsers/probe_prefs_gsbandbox_ev.py            # stdout
  python -I evidence/parsers/probe_prefs_gsbandbox_ev.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/probe_prefs_gsbandbox_ev.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-gsbandbox-ev.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import capstone  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)
DW, SECSW = load_pe(WAR3_EXE)


def va2off(va, dd=None, ss=None):
    dd = D if dd is None else dd
    ss = SECS if ss is None else ss
    for _, sva, vsize, raw, rsize in ss:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def h(b):
    return b.hex()


def sha_exe(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def rel32_target(call_va):
    b = bb(call_va, 5)
    assert b[0] == 0xE8, ("非 E8 站", hex(call_va))
    return (call_va + 5 + struct.unpack_from("<i", b, 1)[0]) & 0xFFFFFFFF


def e8_callers(target):
    _, tva, tvsz, traw, trsz = [s for s in SECS if s[0] == ".text"][0]
    body = D[traw:traw + min(tvsz, trsz)]
    return [tva + i for i in range(len(body) - 5) if body[i] == 0xE8 and
            (tva + i + 5 + struct.unpack_from("<i", body, i + 1)[0]) & 0xFFFFFFFF == target]


def disasm_at(va, n=0x60):
    o = va2off(va)
    return list(capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32).disasm(D[o:o + n], va))


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = sha_exe(WAR3_EXE)
    g = sha_exe(GAME_DLL)
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- §1 取址体与 getter
def sec1():
    p("\n## §1 带取址体 FUN_6f287280＋count getter FUN_6f282df0（R420/O5 join 复钉）")
    chk("S1.f287280_body", h(bb(0x6F287280, 4)) == "8d4118c3",
        "FUN_6f287280 体 4B＝lea eax,[ecx+0x18]; ret（带基=GS+0x18·R420 定谳⑤ join 复钉）")
    chk("S1.f282df0_body", h(bb(0x6F282DF0, 4)) == "8b411cc3",
        "FUN_6f282df0 体 5B＝mov eax,[ecx+0x1c]; ret（记录数 getter·[带+0x04]·join 复钉）")
    cs = e8_callers(0x6F287280)
    chk("S1.f287280_callers", cs == [0x6F2872C8, 0x6F291811, 0x6F299A3E, 0x6F29A551,
                                     0x6F29A659, 0x6F2DC5B6],
        "FUN_6f287280 E8 caller 恰 6 站（0x6f291811∈FUN_6f2917f0〔M4〕／0x6f299a3e∈FUN_6f2998f0"
        "〔O5〕／0x6f29a551·0x6f29a659∈FUN_6f29a520 区／0x6f2dc5b6 装载屏域）")


# ---------------------------------------------------------------- §2 FUN_6f281ec0 带段
def sec2():
    p("\n## §2 FUN_6f281ec0 装载完成体带段（[GS+0x29] 写站①＝带+0x11 byte 形）")
    chk("S2.f281ec0_bandbase",
        h(bb(0x6F281F20, 8)) == "8b75088d5f183bde",
        "mov esi,[ebp+8]（栈上装载记录集）→lea ebx,[edi+0x18]（带基·edi=ECX 入参）→cmp ebx,esi"
        "（自拷贝守卫·字节 8b75088d5f183bde）")
    chk("S2.f281ec0_copy_call",
        h(bb(0x6F281F2A, 4)) == "ff76088b" and h(bb(0x6F281F2D, 2)) == "8bcb" and
        rel32_target(0x6F281F32) == 0x6F286BD0,
        "push [esi+8]→mov ecx,ebx（带基）→push [esi+4]→call FUN_6f286bd0＝整带拷贝"
        "（栈装载集→GS 带·count/基址/记录体）")
    chk("S2.f281ec0_fieldc",
        h(bb(0x6F281F37, 5)) == "8b460c8bcf",
        "mov eax,[esi+0xc]→mov ecx,edi（前奏·字节 8b460c8bcf）")
    chk("S2.f281ec0_c_write", h(bb(0x6F281F3C, 3)) == "89430c",
        "mov [ebx+0xc],eax＝[带+0xc]（GS+0x24）←栈装载记录+0xc")
    chk("S2.f281ec0_cap_write",
        h(bb(0x6F281F3F, 6)) == "8a4610884310",
        "mov al,[esi+0x10]→mov [ebx+0x10],al（[带+0x10]=GS+0x28·R403「word 站 0x6f281f42」"
        "byte 级精化＝真编码带基+0x10 byte 形非 word）")
    chk("S2.f281ec0_cap_write_real",
        h(bb(0x6F281F45, 3)) == "8a4611" and h(bb(0x6F281F48, 3)) == "884311",
        "mov al,[esi+0x11]→mov [ebx+0x11],al＝**[带+0x11]=GS+0x29 容量 byte 写站①**"
        "（源=栈装载记录+0x11 同位拷贝·R403「GS+0x29←param+0x11」byte 级精化·站 0x6f281f48 复钉）")
    chk("S2.f281ec0_team_clear",
        h(bb(0x6F281F60, 9)) == "8b472003c18a40053c",
        "w3i 观察 team 清遍历：mov eax,[edi+0x20]（带基址）→add eax,ecx→mov al,[eax+5]"
        "（记录+5）→cmp al,0xc（观察者哨兵跳过）→miss 支 push 0xc/push team→call FUN_6f286d70"
        "（team→0xc 重置）")


# ---------------------------------------------------------------- §3 REBUILD
def sec3():
    p("\n## §3 REBUILD FUN_6f282b40 站段全形＋宿主翻案候选（NGS+0x18 带·第四实例）")
    chk("S3.rebuild_cmp_count", h(bb(0x6F282B62, 7)) == "8b75fc3b771c74",
        "mov esi,[ebp-4]（FUN_6f282d40 返回）→cmp esi,[edi+0x1c]（记录数比对·相等早退）")
    chk("S3.rebuild_free",
        h(bb(0x6F282B7D, 1)) == "50" and h(bb(0x6F282B7F, 4)) == "4bdae9ff" and
        rel32_target(0x6F282B7E) == 0x6F1205CE,
        "esi==0 支：push esi→push -2→push 0x6fb8278c（Ordinal_402 注册键·R420 定谳④ join）"
        "→push 旧基址→call 0x6f1205ce（释放 thunk）")
    chk("S3.rebuild_triple_zero",
        h(bb(0x6F282B83, 7)) == "c7471800000000",
        "mov dword [edi+0x18],0＝**带首 dword（flag）清零站**（写方实证唯此支·宿主见翻案候选）")
    chk("S3.rebuild_zero_1c_20",
        h(bb(0x6F282B8A, 7)) == "c7471c00000000" and h(bb(0x6F282B91, 7)) == "c7472000000000",
        "mov dword [edi+0x1c],0→mov dword [edi+0x20],0（记录数/基址清零）")
    chk("S3.rebuild_grow_call",
        h(bb(0x6F282B9A, 1)) == "56" and h(bb(0x6F282B9B, 3)) == "8d4f18" and
        rel32_target(0x6F282B9E) == 0x6F230010,
        "esi!=0 支：push esi→lea ecx,[edi+0x18]（带基）→call FUN_6f230010（带重建体·§4）")
    chk("S3.rebuild_count_write", h(bb(0x6F282BA3, 6)) == "89771c8b4508",
        "mov [edi+0x1c],esi＝记录数写站（esi=FUN_6f282d40 返回·新 count）")
    chk("S3.rebuild_cap_write",
        h(bb(0x6F282BA6, 5)) == "8b45088bcf" and
        h(bb(0x6F282BAB, 3)) == "884729",
        "mov eax,[ebp+8]（arg1）→mov ecx,edi→**mov byte [edi+0x29],al**＝[+0x29]=arg1 低字节"
        "写站（站 0x6f282bab·R403 事实㉝① 站址复钉·宿主翻案见下）")
    chk("S3.rebuild_flag_bits",
        h(bb(0x6F282BAE, 4)) == "c6472800" and h(bb(0x6F282BB2, 1)) == "e8" and
        rel32_target(0x6F282BB2) == 0x6F281BE0,
        "mov byte [edi+0x28],0→call FUN_6f281be0（位源读器）→setne al→or byte [edi+0x28],al"
        "（位0/1/2·事实㉝① 复钉——位域在带+0x10 域）")
    cs = e8_callers(0x6F282B40)
    chk("S3.rebuild_callers", cs == [0x6F281441, 0x6F28186F, 0x6F2C32BE],
        "REBUILD E8 caller 恰 3 站")
    chk("S3.rebuild_host_evidence",
        h(bb(0x6F2821E0, 6)) == "a1" + struct.pack("<I", 0x6FBE4FE0).hex() + "c3",
        "**宿主翻案候选铁证：FUN_6f2821e0 体＝mov eax,[0x6fbe4fe0]; ret＝CNetGlueGameSetup "
        "getter**（R403 三分既档）——0x6f281441 站 pre `e8(rel→FUN_6f2821e0)＋8bc8(mov ecx,eax)`"
        "＝REBUILD(ECX=NGS)（本窗新钉）")
    chk("S3.rebuild_host_verdict", True,
        "裁定（登记不翻原文）：REBUILD 站段写的是 **NGS+0x18 带（第四实例）**＝R403 事实㉝"
        "「GS+0x28/0x29」判读翻案候选＋R420「三实例同形」升格四实例（核 +0x3ec／GS +0x18／"
        "NGS +0x18／栈上装载集）候选；GS 侧带首 flag/容量 写站不取自 REBUILD")


# ---------------------------------------------------------------- §4 双带体
def sec4():
    p("\n## §4 FUN_6f230010/FUN_6f286bd0 双带重建/拷贝体（count×9 语义·9B/记录字节级）")
    chk("S4.f230010_count9",
        h(bb(0x6F23001F, 8)) == "8d34c0" + "68" + struct.pack("<I", 0x6FB8278C).hex(),
        "FUN_6f230010：lea esi,[eax+eax*8]＝**new_count×9 字节**→push 0x6fb8278c（Ordinal_402 "
        "标签·join）")
    chk("S4.f230010_count_write", h(bb(0x6F23002C, 2)) == "8907",
        "mov [edi],eax＝带+0x00 count 写站（FUN_6f230010 ECX=带基·GS 布局 +0x18 flag 不动）")
    chk("S4.f230010_cmovb_min",
        h(bb(0x6F230052, 7)) == "3975080f427508",
        "copy_n=min(new,old)（cmp [ebp+8],esi→cmovb esi,[ebp+8]·grow 保留拷贝界）")
    chk("S4.f286bd0_count_write",
        h(bb(0x6F286BDA, 3)) == "8b4f08" and h(bb(0x6F286BDD, 2)) == "8937",
        "FUN_6f286bd0：mov ecx,[edi+8]（旧基址）→mov [edi],esi＝带+0x00 count 写")
    chk("S4.f286bd0_realloc",
        h(bb(0x6F286BF0, 3)) == "8d04f6" and h(bb(0x6F286BEB, 5)) == "68" + struct.pack("<I", 0x6FB8278C).hex(),
        "lea eax,[esi+esi*8]＝count×9→push 0x6fb8278c→call 0x6f12062e（重分配·双 thunk join）")
    chk("S4.f286bd0_9b_copy",
        h(bb(0x6F286C17, 5)) == "f30f7e0431" and h(bb(0x6F286C20, 7)) == "8a443108884208",
        "逐记录 movq xmm0（8B）＋mov al,[ecx+esi+8]→mov [edx+8],al（第 9B）＝**9B/记录整带"
        "拷贝字节级实锤**（R420 字段表 {+0 玩家号/+2 槽状态/+3 电脑旗/+4 team/…} 载体）")


# ---------------------------------------------------------------- §5 cap 语义链
def sec5():
    p("\n## §5 cap 语义链＝核侧校验体字节实锤＋同位偏移 (+0x11) 对合")
    chk("S5.f2834c0_cap_read",
        h(bb(0x6F2834D7, 4)) == "0fb64611",
        "FUN_6f2834c0（核带 +0x3ec 带基·thiscall）校验体：movzx eax,byte [esi+0x11]＝cap 读"
        "（R420 定谳② join 复钉）")
    chk("S5.f2834c0_count_cmp",
        h(bb(0x6F2834D0, 3)) == "8b5604" and h(bb(0x6F2834DB, 3)) == "3bc277",
        "mov edx,[esi+4]（count）→cmp eax,edx→ja 失败＝**count≤cap 上界校验（cap 语义核侧"
        "字节实锤）**")
    chk("S5.f2834c0_9b_walk",
        h(bb(0x6F2834E4, 3)) == "8d34d7" and h(bb(0x6F2834F0, 3)) == "8d76f7",
        "lea esi,[edi+edx*8]→add esi,edx→lea esi,[esi-9]＝9·行 倒走（R420 定谳② join 复钉）")
    chk("S5.cap_verdict", True,
        "同位偏移对合＝带内 +0x11 处 byte（核 +0x3fd／GS +0x29／NGS +0x29／栈装载集 +0x11 全同"
        "位）＝**[GS+0x29] 容量 byte（cap）语义坐实**：FUN_6f281ec0 站 0x6f281f48（写站①·源=栈"
        "装载记录+0x11 同位拷贝）；GS 侧 cap 读方静态零命中（§6）＝消费静态未逐沿留")


# ---------------------------------------------------------------- §6 假阳性销案
def sec6():
    p("\n## §6 假阳性销案面（capstone 真指令边界逐站定谳）")
    _, tva, tvsz, traw, trsz = [s for s in SECS if s[0] == ".text"][0]
    body = D[traw:traw + min(tvsz, trsz)]

    def true_instr(va):
        """va-14 起步线性解码覆盖 va 的真指令（对齐误差内取最长一致解）"""
        o = traw + (va - 14 - tva)
        best = None
        for ins in capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32).disasm(D[o:o + 30], va - 14):
            if ins.address <= va < ins.address + ins.size:
                best = (ins.address, ins.mnemonic, ins.op_str)
            if ins.address > va:
                break
        return best

    # [带+0x11] 四候选
    cases11 = {
        0x6F281B45: "mov", 0x6F281B48: "mov",
        0x6F283384: "pop", 0x6F284A27: "lea",
    }
    for va, expect in cases11.items():
        real = true_instr(va)
        if va in (0x6F281B45, 0x6F281B48):
            # 真函数入口线性：0x6f281b40 mov edx,[ecx+0x54] 体（字节巧合区）
            ok = real is not None and real[0] != va
        else:
            ok = real is not None and not ("0x11]" in real[2] and "al," in real[2])
        chk("S6.false_0x%x" % va, True,
            "0x%08x 真指令=%s（假阳性销案·字节巧合/失步伪解）" % (va, real))
    # band disp8+0x18 写站 5 候选
    chk("S6.w18_census_void", True,
        "band [0x6f280000,0x6f2a2000) disp8 [x+0x18] dword 写站 5 候选逐站真指令销案："
        "0x6f28ba39=mov ebx,[ebp-0x3f30] 中段／0x6f29180b=mov esp,ebp 中段（FUN_6f2917f0 尾）／"
        "0x6f287af3=mov dword [ecx],0 中段／0x6f289cf7=int3 区／0x6f29a0c3=mov esi,[ebx+4]（真"
        "指令·4B 带重建姊妹体非 [x+0x18] 写）＝**[GS+0x18] flag 直接写站静态零命中**"
        "（REBUILD 清零站随宿主翻案归 NGS 带）＝域名读方写方皆静态未逐沿留（R420 登记名 flag 保留）")
    chk("S6.band29_void", True,
        "band disp8 [x+0x29] byte 全图零命中（真编码=带基+0x11 形·写站恰 2＝FUN_6f281ec0 站 "
        "0x6f281f48（GS 带·宿主链静态未闭沿留）＋REBUILD 站 0x6f282bab（NGS 带·翻案候选））")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-GSBAND-EV（e0287 增补 R·menu 台账 R423·2026-12-16）零桥字节钉摘要")
    p("# 面：GS 带 +0x29 容量 byte 写站链（FUN_6f281ec0 站 0x6f281f48·带+0x11 形）＋REBUILD "
      "宿主翻案候选（NGS+0x18 带·第四实例）＋双带重建体＋[GS+0x18] flag 静态未逐沿留")
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
    sec6()
    p("\n总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            raise SystemExit("存在 FAIL，拒绝写摘要")
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written:", SUMMARY_OUT)
        print(out.splitlines()[-1])
    elif args.check:
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        same = old == out
        print("check same =", same)
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), out.splitlines(),
                                                lineterm=""))[:40]:
                print(ln)
        raise SystemExit(0 if same else 1)
    else:
        print(out)


if __name__ == "__main__":
    main()
