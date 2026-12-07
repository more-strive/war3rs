#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313e_fxenv_ev5_static.py — E-0313 增补（FXENV-EV5）静态取证探针（零桥 capstone 纯字节读）

产出静态事实（帧宿主沿留清账：U-FH-2/U-FH-3/U-13/U-14/U-15/EV4 十体 byte-pin 复核）：
  §1 函数清单（head 字节钉）
  §2 CGameUI vt 表首定谳（0x6f98dcd0，槽 11=+0x2c=FUN_6f368480；EV2 B「vt=0x6f98dcfc」＝槽地址
     勘误候选；构造站×2；E8 零调用方＋全镜像 dword 引用恰 1 双通道负结论）
  §3 引擎主环 FUN_6f05f710 带序 byte-pin（事实E 五段序）＋FUN_6f05ae90 带条目裸函数派发核＋
     FUN_6f05fb10/FUN_6f05d5d0 尾部 vt 槽 0 派发站
  §4 时钟 thunk 安装/注销链（FUN_6f30e540 三站 id 5/0x18/0x19＋FUN_6f30d640 注销孪生）＋
     游戏毫秒 FUN_6f30d610＝[env+0x1c70]
  §5 泵体门控站（e2219h raw 消费面字节钉：开跑门/状态支/三事件键）
  §6 EV4 刷新目标体 vt+4/vt+8 十体 byte-pin 复核（预置/ctx/cbfn/提交/清门逐体定谳）
  §7 U-13 槽 0/1 读侧普查（FUN_6f18ea90 E8 站 22／FUN_6f18ec20 E8 站 33 逐站 edx 分类／
     kind 0/1 容器集／FUN_6f18e700 直调恰 1）
  §8 U-14 FUN_6f133540 全体＋FUN_6f04f200
  §9 U-15 帧头段（FUN_6f35ebe0/FUN_6f30e320/FUN_6f77a3a0/6f77a430 动画帧钟 0x6fb6a7a0 对）＋
     FUN_6f361d00（地面界框）＋四轮段（FUN_6f0528b0/钳位习语/FUN_6f052f30）＋FUN_6f0a2300 主支门
  §10 脚本侧 +0x39c 读站三体判读（FUN_6f34fe30/FUN_6f34d020/FUN_6f3553e0）
  §11 普查负结论（[CGameUI+0x390] 全 .text 站恰 1＝帧宿主写；DAT_6fbb82bc→+0x6c/+0x70 加法站）
用法：
  python -I evidence/parsers/probe_e0313e_fxenv_ev5_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313e-fxenv-ev5-static.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313e-fxenv-ev5-static.txt")


def main():
    img = PeImage(GAME)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def e8_sites(target):
        name, tva, tvsz, traw, trsz = img.secs[0]
        td = img.data[traw:traw + trsz]
        out = []
        for i in range(len(td) - 5):
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + rel) & 0xFFFFFFFF == target:
                    out.append(tva + i)
        return out

    def dword_refs(target):
        packed = struct.pack("<I", target)
        out = []
        for nm, sva, vsize, raw, rsize in img.secs:
            d = img.data[raw:raw + rsize]
            j = 0
            while True:
                j = d.find(packed, j)
                if j < 0:
                    break
                out.append((sva + j, nm))
                j += 1
        return out

    def fn_end(va, maxb=0x400):
        for ins in img.md.disasm(rd(va, maxb), va):
            if ins.mnemonic == "int3":
                return ins.address
        return va + maxb

    def back_prologue(va, maxb=0x4000):
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va - d
        return None

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0313 增补（FXENV-EV5）静态取证摘要（帧宿主沿留清账：U-FH-2/U-FH-3/U-13/U-14/U-15/十体复核）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("")

    # ---------- §1 函数清单 ----------
    lines.append("## §1 函数清单（EV5 新开面；入口 head 字节钉/角色）")
    funs = [
        ("FUN_6f05f710", 0x6F05F710, "引擎主环（E-0176『Engine %x』；事实E 带序宿主）"),
        ("FUN_6f0603b0", 0x6F0603B0, "EvtTimer 主泵（E-0164 事实②）"),
        ("FUN_6f059b00", 0x6F059B00, "第二泵（E-0176/E-0094）"),
        ("FUN_6f05ae90", 0x6F05AE90, "带回调派发体（条目 {+8 fn,+0xc arg} 裸函数指针）"),
        ("FUN_6f05b080", 0x6F05B080, "就绪队列走查"),
        ("FUN_6f05fc10", 0x6F05FC10, "dt 秒→FUN_6f05ae90(&dt) 带"),
        ("FUN_6f05fd10", 0x6F05FD10, "intrusive 回调队列 splice"),
        ("FUN_6f05dce0", 0x6F05DCE0, "EvtSched 配额仲裁"),
        ("FUN_6f05fb10", 0x6F05FB10, "AUEvtContext 状态泵（尾站 vt 槽 0 派发）"),
        ("FUN_6f05d5d0", 0x6F05D5D0, "AUEvtContext 调度泵（DAT_6fb598f0 切片链；尾站 vt 槽 0 派发）"),
        ("FUN_6f057a90", 0x6F057A90, "调度布防原语（id,cb；栈=(arg,period float)）"),
        ("FUN_6f30e540", 0x6F30E540, "时钟 thunk 安装体（id 5/0x18/0x19 三站）"),
        ("FUN_6f30d640", 0x6F30D640, "env 拆除（三调度项注销孪生）"),
        ("FUN_6f30d610", 0x6F30D610, "游戏毫秒＝[env+0x1c70]（TLS13 链）"),
        ("FUN_6f30e320", 0x6F30E320, "二值流逝开关（PLAYING∧(槽≠0∨未暂停)→1.0 否则 0.0）"),
        ("FUN_6f35ebe0", 0x6F35EBE0, "帧头：旧动画帧钟保存＋帧钟←FUN_6f30e320()"),
        ("FUN_6f360270", 0x6F360270, "帧尾：动画帧钟←旧值恢复"),
        ("FUN_6f77a3a0", 0x6F77A3A0, "动画帧钟读（fld [0x6fb6a7a0]）"),
        ("FUN_6f77a430", 0x6F77A430, "动画帧钟写（movss [0x6fb6a7a0],[ebp+8]）"),
        ("FUN_6f361d00", 0x6F361D00, "地面界框（缓存键＝末点；出参 {min_y−200,min_x−200,max_x+200,max_y+200}）"),
        ("FUN_6f052f30", 0x6F052F30, "软浮点 float→int 截断"),
        ("FUN_6f0a2300", 0x6F0A2300, "帧宿主主支走查门（[this+0x108]==0→ret 0）"),
        ("FUN_6f34fe30", 0x6F34FE30, "+0x39c 读站体（他类数组查找判读）"),
        ("FUN_6f34d020", 0x6F34D020, "+0x39c 读站体②"),
        ("FUN_6f3553e0", 0x6F3553E0, "+0x39c 读站体③"),
    ]
    special_heads = {0x6F360270: ("f30f10", "movss xmm0,[ecx] 无栈帧头"),
                     0x6F77A3A0: ("d905", "fld [0x6fb6a7a0] 无栈帧头"),
                     0x6F052F30: ("56", "push esi 无栈帧头"),
                     0x6F05DCE0: ("5356", "push ebx;push esi"),
                     0x6F30D640: ("5657", "push esi;push edi"),
                     0x6F30D610: ("b90d00", "mov ecx,0xd 直入"),
                     0x6F30E320: ("b90d00", "mov ecx,0xd 直入"),
                     0x6F35EBE0: ("568bf1", "push esi;mov esi,ecx"),
                     0x6F05FD10: ("535657", "push ebx;push esi;push edi")}
    for name, va, role in funs:
        if va in special_heads:
            hx, note = special_heads[va]
            b = rd(va, len(hx) // 2)
            ok = b == bytes.fromhex(hx)
            role = role + "（head=%s %s）" % (b.hex(), note)
        else:
            b = rd(va, 3)
            ok = b == b"\x55\x8b\xec"
        chk("fn_%s" % name, ok, b.hex())
        lines.append("  %s 0x%08x head=%s  # %s" % (name, va, b.hex(), role))
    lines.append("")

    # ---------- §2 CGameUI vt 表首定谳 ----------
    lines.append("## §2 CGameUI vt 表首定谳（勘误候选：EV2 B「vt=0x6f98dcfc」＝槽地址）")
    tstart = 0x6F98DCD0
    ents = struct.unpack("<16I", rd(tstart, 64))
    expect = [0x6F031FB0, 0x6F361130, 0x6F056AF0, 0x6F367970, 0x6F0991F0, 0x6F056300,
              0x6F09CA30, 0x6F09D000, 0x6F09CF10, 0x6F099210, 0x6F3683F0, 0x6F368480,
              0x6F3681C0, 0x6F0A2270, 0x6F367C70, 0x6F09BA70]
    chk("vt_table_start_slots", list(ents) == expect, " ".join("%08x" % v for v in ents))
    lines.append("  表首 0x6f98dcd0（col=0x6fa86bd8 @0x6f98dccc 前导）：")
    for k, v in enumerate(ents):
        mark = "  <== FUN_6f368480（槽 11＝+0x2c）" if k == 11 else ("  <== 槽 12" if k == 12 else "")
        lines.append("    [%02d] +0x%02x = 0x%08x%s" % (k, k * 4, v, mark))
    chk("vt_slot11_is_framehost", ents[11] == 0x6F368480, "%08x" % ents[11])
    col_next = struct.unpack("<I", rd(0x6F98DDB4, 4))[0]
    chk("vt_table_end_col", col_next == 0x6FA86C34, "%08x" % col_next)
    lines.append("  表界＝0x6f98ddb0（[0x6f98ddb4]=col 0x6fa86c34 下一表前导）")
    b = rd(0x6F35EFFE, 6)
    ok = b == b"\xc7\x06" + struct.pack("<I", tstart)
    chk("vt_ctor_6f35effe", ok, b.hex())
    lines.append("  [%s] 0x6f35effe = %s  # mov dword [esi],0x6f98dcd0（主构造站）" % ("OK" if ok else "FAIL", b.hex()))
    b = rd(0x6F36031B, 6)
    ok2 = b == b"\xc7\x06" + struct.pack("<I", tstart)
    chk("vt_ctor2_6f36031b", ok2, b.hex())
    lines.append("  [%s] 0x6f36031b = %s  # mov dword [esi],0x6f98dcd0（构造站②，FUN_6f3602f0 内）"
                 % ("OK" if ok2 else "FAIL", b.hex()))
    c1 = e8_sites(0x6F368480)
    chk("framehost_e8_zero_callers", len(c1) == 0, str([hex(x) for x in c1]))
    drefs = dword_refs(0x6F368480)
    chk("framehost_dword_refs_only_vtslot", len(drefs) == 1 and drefs[0][0] == 0x6F98DCFC,
        str([(hex(a), n) for a, n in drefs]))
    imm_refs = [a for a, n in dword_refs(0x6F98DCFC)]
    chk("vtaddr_no_imm32_refs", len(imm_refs) == 0, str([hex(a) for a in imm_refs]))
    lines.append("  双通道负结论：FUN_6f368480 E8 调用方＝0；全镜像 dword 引用恰 1（vt 槽本体 0x6f98dcfc）；")
    lines.append("  vt 值 0x6f98dcfc imm32 引用＝0 → 帧宿主只可经「对象→[obj]=0x6f98dcd0→call [obj+0x2c]」虚表派发")
    lines.append("  （派发容器逐站定性未收敛＝登记待桥 job，见任务记录）")
    lines.append("")

    # ---------- §3 引擎主环带序 ----------
    lines.append("## §3 引擎主环 FUN_6f05f710 带序 byte-pin（事实E 五段序字节坐实）")
    loop_pins = [
        ("loop_wait_call", 0x6F05F772, b"\xe8", "FUN_6f155300 等待环入口（0x102 路径）"),
        ("loop_frame_anchor", 0x6F05F82C, b"\xe8", "call FUN_6f05fca0（帧锚）"),
        ("loop_main_pump", 0x6F05F833, b"\xe8", "call FUN_6f0603b0（EvtTimer 主泵）"),
        ("loop_2nd_gate", 0x6F05F838, b"\xf6\x46\x44\x02", "test byte [esi+0x44],2（第二泵门）"),
        ("loop_2nd_pump", 0x6F05F84A, b"\xe8", "call FUN_6f059b00"),
        ("loop_splice", 0x6F05F879, b"\xe8", "call FUN_6f05fd10"),
        ("loop_walk", 0x6F05F880, b"\xe8", "call FUN_6f05b080"),
        ("loop_dt_band", 0x6F05F887, b"\xe8", "call FUN_6f05fc10"),
        ("loop_fcd0", 0x6F05F88E, b"\xe8", "call FUN_6f05fcd0"),
        ("loop_state_gate", 0x6F05F8A0, b"\x83\x7e\x2c\x01", "cmp dword [esi+0x2c],1（AUEvtContext 泵门）"),
        ("loop_quota", 0x6F05F8B7, b"\xe8", "call FUN_6f05dce0（配额仲裁）"),
        ("loop_au_pump", 0x6F05F8BE, b"\xe8", "call FUN_6f05fb10（AUEvtContext 状态泵）"),
        ("loop_timer_path", 0x6F05F8D9, b"\xe8", "call FUN_6f060500（非 0x102 路径）"),
    ]
    for nm, va, b, note in loop_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("  带内序＝帧锚→主泵→[+0x44&2]第二泵→splice→走查→dt 带→fcd0→[esi+0x2c]==1→配额仲裁→AU 泵")
    band_pins = [
        ("band_fn_load", 0x6F05B001, b"\x8b\x56\x0c", "mov edx,[esi+0xc]（条目 arg＝edx）"),
        ("band_ecx", 0x6F05B004, b"\x8b\x4d\x08", "mov ecx,[ebp+8]（带参＝ecx）"),
        ("band_fn_get", 0x6F05B007, b"\x8b\x46\x08", "mov eax,[esi+8]（条目 fn）"),
        ("band_call", 0x6F05B00A, b"\xff\xd0", "call eax（裸函数指针 fn(ecx=带参, edx=条目arg)）"),
        ("band_ret_loop", 0x6F05B00C, b"\x85\xc0", "test eax,eax（非零续走）"),
    ]
    for nm, va, b, note in band_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    sched_pins = [
        ("schemp_vt", 0x6F05D6BA, b"\x8b\x03", "mov eax,[ebx]（vt）"),
        ("schemp_this", 0x6F05D6BC, b"\x8b\xcb", "mov ecx,ebx"),
        ("schemp_push1", 0x6F05D6BE, b"\x6a\x01", "push 1"),
        ("schemp_call0", 0x6F05D6C0, b"\xff\x10", "call [eax]（vt 槽 0，栈参 1）"),
        ("aupump_vt", 0x6F05FBD9, b"\x8b\x07", "mov eax,[edi]"),
        ("aupump_this", 0x6F05FBDB, b"\x8b\xcf", "mov ecx,edi"),
        ("aupump_push1", 0x6F05FBDD, b"\x6a\x01", "push 1"),
        ("aupump_call0", 0x6F05FBDF, b"\xff\x10", "call [eax]（vt 槽 0，栈参 1）"),
    ]
    for nm, va, b, note in sched_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    d5 = e8_sites(0x6F05D5D0)
    chk("sched_pump_single_caller", d5 == [0x6F05E0DE], str([hex(x) for x in d5]))
    lines.append("  FUN_6f05d5d0 唯一 E8 调用方＝0x6f05e0de；带条目＝{+8 fn,+0xc arg} 裸函数指针（非 vt）")
    lines.append("")

    # ---------- §4 时钟 thunk 安装/注销链 ----------
    lines.append("## §4 时钟 thunk 安装/注销链＋游戏毫秒（U-FH-2 时钟侧）")
    clk_pins = [
        ("inst_1p0_store", 0x6F30E557, b"\xc7\x04\x24\x00\x00\x80\x3f", "mov dword [esp],1.0f（周期）"),
        ("inst_thunk_edx", 0x6F30E55E, b"\xba\xc0\xc8\x30\x6f", "mov edx,0x6f30c8c0（时钟 thunk）"),
        ("inst_ecx5", 0x6F30E565, b"\xb9\x05\x00\x00\x00", "mov ecx,5（调度 id=5）"),
        ("inst_call", 0x6F30E56A, b"\xe8", "call FUN_6f057a90"),
        ("inst2_thunk", 0x6F30E577, b"\xba\xc0\xb8\x30\x6f", "mov edx,0x6f30b8c0（thunk②）"),
        ("inst2_ecx18", 0x6F30E57E, b"\xb9\x18\x00\x00\x00", "mov ecx,0x18"),
        ("inst3_thunk", 0x6F30E590, b"\xba\xd0\x6f\x30\x6f", "mov edx,0x6f306fd0（thunk③）"),
        ("inst3_ecx19", 0x6F30E597, b"\xb9\x19\x00\x00\x00", "mov ecx,0x19"),
        ("unreg3_call", 0x6F30D69D, b"\xe8", "FUN_6f30d640: call FUN_6f058060（注销 id=5）"),
        ("unreg2_thunk", 0x6F30D680, b"\xba\xc0\xb8\x30\x6f", "mov edx,0x6f30b8c0（注销 id=0x18）"),
        ("unreg1_thunk", 0x6F30D693, b"\xba\xc0\xc8\x30\x6f", "mov edx,0x6f30c8c0（注销 id=5）"),
    ]
    for nm, va, b, note in clk_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    gm_pins = [
        ("gamems_tls", 0x6F30D610, b"\xb9\x0d\x00\x00\x00", "mov ecx,0xd（TLS13）"),
        ("gamems_call", 0x6F30D615, b"\xe8", "call FUN_6f04efb0"),
        ("gamems_env", 0x6F30D61A, b"\x8b\x40\x10", "mov eax,[eax+0x10]"),
        ("gamems_env2", 0x6F30D61D, b"\x8b\x40\x08", "mov eax,[eax+8]（env）"),
        ("gamems_read", 0x6F30D620, b"\x8b\x80\x70\x1c\x00\x00", "mov eax,[eax+0x1c70]（游戏毫秒计数）"),
        ("gamems_ret", 0x6F30D626, b"\xc3", "ret"),
    ]
    for nm, va, b, note in gm_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("  游戏毫秒＝[env+0x1c70]＝泵 GameTick 子步计数（e2219h raw：每子步 +5，仅状态 4/5）")
    lines.append("  ＝E-0332 S5.2 显式时间槽 [0x6fbe3d70] 三写站中 FUN_6f35efb0/FUN_6f368480 两站的取数源")
    lines.append("")

    # ---------- §5 泵体门控站 ----------
    lines.append("## §5 泵体 FUN_6f30ff00 门控站字节钉（e2219h raw 伪码消费面）")
    pump_pins = [
        ("pump_open_gate", 0x6F30FF55, b"\x83\xbe\x78\x02\x00\x00\x04", "cmp dword [esi+0x278],4（开跑门；<4 提前 return＝零 Idle/AsyncIdle）"),
        ("pump_state_read", 0x6F31013C, b"\x8b\x86\x78\x02\x00\x00", "mov eax,[esi+0x278]（GameTick 支状态读）"),
        ("pump_key_gametick", 0x6F31017D, b"\xc7\x45\xd4\x92\x00\x09\x40", "mov dword [ebp-0x2c],0x40090092"),
        ("pump_state5_chk", 0x6F310224, b"\x83\xbe\x78\x02\x00\x00\x05", "cmp dword [esi+0x278],5（PAUSING→FUN_6f312740(6)）"),
        ("pump_key_idletick", 0x6F31027C, b"\xc7\x45\xd4\x93\x00\x09\x40", "mov dword [ebp-0x2c],0x40090093（IdleTick）"),
        ("pump_key_async", 0x6F3102FE, b"\xc7\x45\xd4\x94\x00\x09\x40", "mov dword [ebp-0x2c],0x40090094（AsyncIdleTick）"),
    ]
    for nm, va, b, note in pump_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("  e2219h raw 定谳（伪码级，哈希在库）：GameTick 载荷支＝状态 4/5；状态 6 只耗不派（本机槽==1 预算回充）；")
    lines.append("  IdleTick 载荷＝本派发内 GameTick 子步累计（5ms×N，暂停态不发）；AsyncIdleTick 载荷＝墙钟 delta（4/5/6 态都发，首帧 0）；")
    lines.append("  事实D 开跑门语义补钉＝U-FH-3 源侧：门关（<4）Idle/AsyncIdle 双停 → [+0x238]/[+0x23c] 恒 0")
    lines.append("")

    # ---------- §6 十体 byte-pin 复核 ----------
    lines.append("## §6 EV4 刷新目标体 vt+4/vt+8 十体 byte-pin 复核（⑥定谳）")
    bodies = [
        ("vt4_slot68_420", 0x6F187420, dict(preset=b"\x8b\x46\x1c", preset_at=0x6F187437, commit=0x6F187450, clear=0x6F187453, calledi=0x6F187446, ctx=0x6F18743B)),
        ("vt4_slot27_460", 0x6F187460, dict(preset=b"\xf3\x0f\x10\x46\x1c", preset_at=0x6F18746E, commit=0x6F187493, clear=0x6F187496, calledi=0x6F187489, ctx=0x6F187481)),
        ("vt4_slot13_510", 0x6F187510, dict(preset=b"\xf3\x0f\x7e\x46\x1c", preset_at=0x6F187521, commit=0x6F18754C, clear=0x6F18754F, calledi=0x6F187542, ctx=0x6F187537)),
        ("vt4_slot5_560", 0x6F187560, dict(preset=b"\x8b\x46\x1c", preset_at=0x6F187577, commit=0x6F187590, clear=0x6F187593, calledi=0x6F187586, ctx=0x6F18757B)),
        ("vt4_slot0_5b0", 0x6F1875B0, dict(preset=b"\xf3\x0f\x10\x46\x1c", preset_at=0x6F1875BA, commit=0x6F1875E3, clear=0x6F1875E6, calledi=0x6F1875D9, ctx=0x6F1875D1, else_add=0x6F1875F1)),
        ("vt8_slot68_610", 0x6F187610, dict(preset=b"\x8b\x46\x1c", preset_at=0x6F187627, commit=None, clear=0x6F187638, calledi=0x6F187636, ctx=0x6F18762B)),
        ("vt8_slot27_650", 0x6F187650, dict(preset=b"\xf3\x0f\x10\x46\x1c", preset_at=0x6F18765E, commit=None, clear=0x6F18767B, calledi=0x6F187679, ctx=0x6F187671)),
        ("vt8_slot13_6e0", 0x6F1876E0, dict(preset=b"\xf3\x0f\x7e\x46\x1c", preset_at=0x6F1876F1, commit=None, clear=0x6F187714, calledi=0x6F187712, ctx=0x6F187707)),
        ("vt8_slot5_720", 0x6F187720, dict(preset=b"\x8b\x46\x1c", preset_at=0x6F187737, commit=None, clear=0x6F187748, calledi=0x6F187746, ctx=0x6F18773B)),
        ("vt8_slot0_770", 0x6F187770, dict(preset=b"\xf3\x0f\x10\x46\x1c", preset_at=0x6F18777E, commit=0x6F1877B6, clear=0x6F1877AA, calledi=0x6F187799, ctx=0x6F187791, else_add=0x6F1877A3)),
    ]
    CLEAR = b"\x80\x66\x0d\xfb"
    for nm, va, spec in bodies:
        end = fn_end(va)
        body = rd(va, end - va)
        got_pre = rd(spec["preset_at"], len(spec["preset"]))
        chk("%s_preset" % nm, got_pre == spec["preset"], got_pre.hex())
        got_ctx = rd(spec["ctx"], 3)
        chk("%s_ctx" % nm, got_ctx == b"\x8b\x4e\x14", got_ctx.hex())
        got_call = rd(spec["calledi"], 2)
        chk("%s_cbfn_call" % nm, got_call in (b"\xff\xd7", b"\xff\xd0"), got_call.hex())
        got_clear = rd(spec["clear"], len(CLEAR))
        chk("%s_gate_clear" % nm, got_clear == CLEAR, got_clear.hex())
        if spec["commit"] is not None:
            got_com = rd(spec["commit"], 3)
            chk("%s_commit" % nm, got_com == b"\xff\x50\x0c", got_com.hex())
        else:
            chk("%s_no_commit" % nm, b"\xff\x50\x0c" not in body, "body has no vt+0xc call")
        if spec.get("else_add") is not None:
            got_add = rd(spec["else_add"], 3)
            chk("%s_acc_add" % nm, got_add == b"\xf3\x0f\x58", got_add.hex())
        chk("%s_ret4" % nm, b"\xc2\x04\x00" in body, "ret 4 in body")
        commit_s = "%08x" % spec["commit"] if spec["commit"] else "无"
        lines.append("  %s 0x%08x..%s：预置@%08x %s ctx@%08x cbfn@%08x 提交@%s 清门@%08x ret 4"
                     % (nm, va, hex(end), spec["preset_at"], spec["preset"].hex(),
                        spec["ctx"], spec["calledi"], commit_s, spec["clear"]))
    seg = rd(0x6F1875F1, 0x6F18760D - 0x6F1875F1)
    chk("vt4_slot0_else_no_clear", CLEAR not in seg, "else path lacks and 0xfb")
    lines.append("  0x6f1875b0 空回调臂（0x6f1875f1..0x6f18760a）＝addss 快照[0]+旗参→提交→**不清门**（无 and 0xfb）")
    lines.append("  ⑥ 定谳：vt+8 四体（610/650/6e0/720）＝「预置 cur 快照→ctx→cbfn(ecx=ctx,edx=&cur,栈=旗参)→清门→**无提交**」；")
    lines.append("  R136 勘误候选「无 tmp 预置」半证伪（预置存在，REA 伪码优化掉了）；「无 vt+0xc 提交」半成立；")
    lines.append("  E-0336 事实①「初值取记录 +0x1c、调回调后不回写」被字节全证。vt+8 slot0 体 770＝累加形例外（提交＝快照[0]+旗参）")
    lines.append("")

    # ---------- §7 U-13 槽 0/1 读侧普查 ----------
    lines.append("## §7 U-13 槽 0/1 读侧普查（kind 0/1 派发站全集）")
    ea = e8_sites(0x6F18EA90)
    chk("ea90_site_count", len(ea) == 22, str([hex(x) for x in ea]))
    lines.append("  FUN_6f18ea90 E8 调用站恰 22：%s" % " ".join(hex(x) for x in ea))
    ec = e8_sites(0x6F18EC20)
    chk("ec20_site_count", len(ec) == 33, str(len(ec)))
    _nm, _tva, _tvsz, _traw, _trsz = img.secs[0]
    td = img.data[_traw:_traw + _trsz]
    kind01 = []
    for s in ec:
        c = back_prologue(s)
        o_c = img.va2off(c)
        o_s = img.va2off(s)
        code = td[o_c:o_c + (o_s - o_c) + 8]
        edx = None
        for ins in img.md.disasm(code, c):
            if ins.mnemonic == "xor" and ins.op_str == "edx, edx":
                edx = 0
            elif ins.mnemonic == "mov" and ins.op_str.startswith("edx, "):
                v = ins.op_str[5:]
                try:
                    edx = int(v, 0)
                except ValueError:
                    edx = None
            if ins.address >= s:
                break
        if edx in (0, 1):
            kind01.append((s, c, edx))
    lines.append("  FUN_6f18ec20 E8 调用站 33 站逐站 edx（线性扫启发式读，含跳转表噪声＝非断言面）：kind 0/1 命中＝%d 站" % len(kind01))
    for s, c, k in kind01:
        lines.append("    （启发式）0x%08x（容器 0x%08x）edx=%d" % (s, c, k))
    e7 = e8_sites(0x6F18E700)
    chk("e700_direct_single", e7 == [0x6F18EA98], str([hex(x) for x in e7]))
    lines.append("  FUN_6f18e700 直调恰 1（0x6f18ea98＝FUN_6f18ea90 体内）＝REA callers 双通道一致")
    fh = [
        ("fh368d60_gate", 0x6F368DD2, b"\x85\xc9", "test ecx,ecx（[CGameUI+0x2f8] 门）"),
        ("fh368d60_edx1", 0x6F368DDB, b"\xba\x01\x00\x00\x00", "mov edx,1（kind 1，字节钉）"),
        ("fh368d60_call", 0x6F368DE1, b"\xe8", "call FUN_6f18ec20（模型槽 1 位置广播）"),
    ]
    for nm, va, b, note in fh:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("  定谳：帧宿主与 Draw 侧只读全局宿主槽 7/8（edx 7/8 站全集，线性扫两轮一致）；")
    lines.append("  FUN_6f18ec20(ecx=精灵, edx=kind, 栈=&out12)＝通用派发包装（33 调用方），kind 0/1＝模型槽 0/1；")
    lines.append("  FUN_6f368d60＝帧宿主站④＝模型槽 1 位置广播（ecx=[CGameUI+0x2f8] 门；非装载完成链）；")
    lines.append("  其余调用方的逐站 edx 权威表（装载完成链体级判读）＝待桥 job（线性扫两轮互斥不采信）；")
    lines.append("  R131 U-13 1 job 空洞沿留（候选面收窄：直调站 22＋包装站 33 全清单已列）")
    lines.append("")

    # ---------- §8 U-14 ----------
    lines.append("## §8 U-14：FUN_6f133540 全体（0x40 字节闭）＋FUN_6f04f200")
    u14 = [
        ("u14_gate", 0x6F133540, b"\xf6\x81\x94\x00\x00\x00\x10", "test byte [ecx+0x94],0x10（门）"),
        ("u14_gate_je", 0x6F133547, b"\x75\x03", "jne +3"),
        ("u14_zero", 0x6F133549, b"\x33\xc0", "xor eax,eax"),
        ("u14_ret0", 0x6F13354B, b"\xc3", "ret"),
        ("u14_bound", 0x6F13354C, b"\x8b\x81\x0c\x01\x00\x00", "mov eax,[ecx+0x10c]（界）"),
        ("u14_tbl", 0x6F13355A, b"\x8b\x81\x10\x01\x00\x00", "mov eax,[ecx+0x110]（映射表）"),
        ("u14_idx", 0x6F133560, b"\x8b\x14\x90", "mov edx,[eax+edx*4]"),
        ("u14_sentinel", 0x6F133563, b"\x83\xfa\xff", "cmp edx,-1"),
        ("u14_arr", 0x6F133568, b"\x8b\x81\x04\x01\x00\x00", "mov eax,[ecx+0x104]（宿主表）"),
        ("u14_load", 0x6F13356E, b"\x8b\x0c\x90", "mov ecx,[eax+edx*4]"),
        ("u14_tailjmp", 0x6F133571, b"\xe9", "jmp FUN_6f04f200"),
    ]
    for nm, va, b, note in u14:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    chk("u14_end", fn_end(0x6F133540) == 0x6F133576, hex(fn_end(0x6F133540)))
    lines.append("  定谳：FUN_6f133540(ecx=对象, edx=索引)＝[obj+0x94]bit4 门→界 [+0x10c]→映射 [+0x110][i]（−1 哨兵）")
    lines.append("  →宿主表 [+0x104][映射值]→尾跳 FUN_6f04f200（test ecx,null→0；else 共享尾）。Draw 侧槽 7/8 读的 ecx 源闭。")
    lines.append("")

    # ---------- §9 U-15 ----------
    lines.append("## §9 U-15：帧头段＋FUN_6f361d00＋四轮段＋主支门")
    head = [
        ("fh_390_add", 0x6F3684D8, b"\xf3\x0f\x11\x86\x90\x03\x00\x00", "movss [esi+0x390],xmm0（AsyncIdle 累计钟）"),
        ("fh_head_call", 0x6F3684E0, b"\xe8", "call FUN_6f35ebe0（ecx=&[ebp-0x80] @0x6f3684b7）"),
        ("fh_lea_local", 0x6F3684B7, b"\x8d\x4d\x80", "lea ecx,[ebp-0x80]（帧钟守卫对象）"),
        ("fh_gamems_call", 0x6F3684EC, b"\xe8", "call FUN_6f30d610（游戏毫秒）"),
        ("fh_gamems_mov", 0x6F3684F1, b"\x8b\xc8", "mov ecx,eax"),
        ("fh_slot_write", 0x6F3684F3, b"\xe8", "call FUN_6f186d60（[0x6fbe3d70]=ecx）"),
        ("fh_mainband_gate_call", 0x6F368577, b"\xe8", "call FUN_6f0a2300（主支门；ecx=esi）"),
        ("fh_gate_zero", 0x6F368580, b"\x33\xf6", "xor esi,esi（主支跳过支）"),
        ("fh_inf_gate_cmp", 0x6F368602, b"\x0f\x2e\x05\x30\x1e\x95\x6f", "ucomiss [esi+0x394],[0x6f951e30]"),
        ("fh_inf_call", 0x6F36860F, b"\xe8", "call FUN_6f770270（[+0x394]==INF→算 far）"),
        ("fh_bounds_call", 0x6F368633, b"\xe8", "call FUN_6f361d00（ecx=&[ebp-0xac],edx=&[ebp-0x70],栈=(8,[+0x394])）"),
        ("fh_bounds_copy", 0x6F368642, b"\xf3\x0f\x7f\x86\xd4\x01\x00\x00", "movdqu [esi+0x1d4],xmm0（16B 界框）"),
        ("fh_tail_lea", 0x6F368A60, b"\x8d\x4d\x80", "lea ecx,[ebp-0x80]（两支共走）"),
        ("fh_tail_call", 0x6F368A6A, b"\xe8", "call FUN_6f360270（帧尾恢复）"),
        ("fh_ret_imm", 0x6F368A8B, b"\xc2\x0c\x00", "ret 0xc"),
    ]
    for nm, va, b, note in head:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    chk("const_inf", struct.unpack("<I", rd(0x6F951E30, 4))[0] == 0x7F800000, "0x%08x" % struct.unpack("<I", rd(0x6F951E30, 4))[0])
    lines.append("  [0x6f951e30]=0x7f800000＝+INF（[+0x394] 门常量）")
    head2 = [
        ("fbe_fld_call", 0x6F35EBE3, b"\xe8", "call FUN_6f77a3a0（读旧帧钟）"),
        ("fbe_switch_call", 0x6F35EBEA, b"\xe8", "call FUN_6f30e320"),
        ("fbe_write_call", 0x6F35EBF3, b"\xe8", "call FUN_6f77a430（帧钟←开关值）"),
        ("ftail_write_call", 0x6F36027A, b"\xe8", "call FUN_6f77a430（帧钟←[ecx+0] 旧值）"),
        ("switch_gate4", 0x6F30E334, b"\x83\xb8\x78\x02\x00\x00\x04", "cmp [env+0x278],4"),
        ("switch_fldz", 0x6F30E33D, b"\xd9\xee", "fldz（否则 0.0）"),
        ("switch_slot_chk", 0x6F30E340, b"\x83\xb8\x10\x06\x00\x00\x00", "cmp [env+0x610],0"),
        ("switch_pause_chk", 0x6F30E349, b"\x83\xb8\xbc\x22\x00\x00\x00", "cmp [env+0x22bc],0"),
        ("switch_fld1", 0x6F30E352, b"\xd9\xe8", "fld1（1.0）"),
        ("clk_read", 0x6F77A3A0, b"\xd9\x05\xa0\xa7\xb6\x6f", "fld dword [0x6fb6a7a0]（动画帧钟）"),
        ("clk_write", 0x6F77A438, b"\xf3\x0f\x11\x05\xa0\xa7\xb6\x6f", "movss [0x6fb6a7a0],xmm0"),
    ]
    for nm, va, b, note in head2:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("  帧头段定谳：动画帧钟全局 0x6fb6a7a0＝「保存旧值→置二值开关（PLAYING∧(槽≠0∨未暂停)→1.0 否则 0.0）→")
    lines.append("  主带→帧尾恢复旧值」（帧钟守卫对象 [ebp-0x80]）；显式时间槽 [0x6fbe3d70]＝游戏毫秒 [env+0x1c70]")
    lines.append("  （仅 4/5 态推进→暂停态精灵动画冻结）；[+0x390]＝AsyncIdle 累计钟（帧头 +=dt23c；读侧无站＝§11）")
    lines.append("  门关帧主支跳过支（FUN_6f0a2300=0）帧头/帧尾段照跑＝U-FH-3 帧宿主侧半闭")
    gate = [
        ("gate_field", 0x6F0A2306, b"\x83\xbe\x08\x01\x00\x00\x00", "cmp dword [esi+0x108],0（主支门字段）"),
        ("gate_ret0", 0x6F0A2313, b"\xc2\x0c\x00", "ret 0xc（门关→eax=0）"),
        ("gate_p2_store", 0x6F0A2324, b"\xf3\x0f\x11\x86\x3c\x01\x00\x00", "movss [esi+0x13c],xmm0（param_2 存）"),
        ("gate_p3_copy", 0x6F0A2330, b"\xf3\x0f\x7f\x86\x2c\x01\x00\x00", "movdqu [esi+0x12c],xmm0（param_3 16B 存）"),
    ]
    for nm, va, b, note in gate:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    four = [
        ("r1_obj_load", 0x6F36864A, b"\xa1\xbc\x82\xbb\x6f", "mov eax,[0x6fbb82bc]（A1 指针全局解引用）"),
        ("r1_f70", 0x6F368657, b"\x83\xc0\x70", "add eax,0x70（域 A）"),
        ("r1_sub_call", 0x6F368660, b"\xe8", "call FUN_6f0528b0（ecx=&[ebp-0x74],edx=&[ebp-0x7c],栈=&域）"),
        ("r1_reload", 0x6F368665, b"\x8b\x45\x8c", "mov eax,[ebp-0x74]（sub 结果回载）"),
        ("r1_clamp", 0x6F368668, b"\x8d\x88\x00\x00\x00\xfd", "lea ecx,[eax-0x3000000]（钳位习语首；disp=-0x3000000）"),
        ("r1_trunc_call", 0x6F368683, b"\xe8", "call FUN_6f052f30（float→int 截断）"),
        ("r1_store", 0x6F368693, b"\x89\x86\xe4\x01\x00\x00", "mov [esi+0x1e4],eax"),
        ("r2_f6c", 0x6F3686A1, b"\x83\xc0\x6c", "add eax,0x6c（域 B）"),
        ("r2_store", 0x6F3686DD, b"\x89\x86\xe8\x01\x00\x00", "mov [esi+0x1e8],eax"),
        ("r3_store", 0x6F368727, b"\x89\x86\xec\x01\x00\x00", "mov [esi+0x1ec],eax"),
        ("r4_store", 0x6F36876C, b"\x89\x86\xf0\x01\x00\x00", "mov [esi+0x1f0],eax"),
    ]
    for nm, va, b, note in four:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    segf = rd(0x6F368638, 0x6F368770 - 0x6F368638)
    chk("four_round_obj_loads", segf.count(b"\xa1\xbc\x82\xbb\x6f") == 4, "obj loads in segment")
    chk("four_round_f70", segf.count(b"\x83\xc0\x70") == 2, "+0x70 ×2")
    chk("four_round_f6c", segf.count(b"\x83\xc0\x6c") == 2, "+0x6c ×2")
    lines.append("  四轮段定谳：[+0x1e4+i*4]＝trunc(钳位习语(bounds_i − [[0x6fbb82bc]+0x70/0x6c 交替]))，")
    lines.append("  bounds＝FUN_6f361d00 出参 {min_y−200,min_x−200,max_x+200,max_y+200}（16B [+0x1d4..+0x1e3]）；")
    lines.append("  DAT_6fbb82bc＝指针全局（e0231 事实G 定时器域同指针）；+0x6c/+0x70 域写方＝沿留登记（§11）")
    lines.append("  钳位习语（每轮 7 条）：mov eax,[ebp-0x74]; lea ecx,[x−0x3000000]; xor ecx,x; lea edx,[x−0x2800000];")
    lines.append("  sar ecx,0x1f; not ecx; and ecx,edx → 位型分支：x 与 x−0x3000000 同号＝x−0x2800000（位型＝指数域−5＝÷32），异号＝0")

    def clamp_idiom(x):
        v = ((x - 0x3000000) ^ x) & 0xFFFFFFFF
        if v & 0x80000000:
            v -= 0x100000000
        sar = -1 if v < 0 else 0
        res = (~sar) & 0xFFFFFFFF
        edx = (x - 0x2800000) & 0xFFFFFFFF
        return res & edx
    samples = [0x3F800000, 0xBF800000, 0x00000000, 0x3000000, 0x2FFFFFF, 0x83000000, 0x82FFFFFF, 0x7F800000]
    cl_ok = True
    for x in samples:
        r = clamp_idiom(x)
        b_x = (x >> 31) & 1
        b_d = ((x - 0x3000000) & 0xFFFFFFFF) >> 31
        want = (x - 0x2800000) & 0xFFFFFFFF if b_x == b_d else 0
        if r != want:
            cl_ok = False
    chk("clamp_idiom_model", cl_ok, "transcription check on 8 samples")
    lines.append("  （习语为纯整数算术：转录核按 bit31 同号分支逐样本对拍；引擎行为向量＝待 uc 台另配）")
    lines.append("")

    # ---------- §10 脚本侧 +0x39c 读站三体 ----------
    lines.append("## §10 脚本侧 +0x39c 读站三体判读（勘误候选：EV4 B「脚本侧 getter」归属）")
    b30 = rd(0x6F34FE34, 6)
    chk("fe30_39c_read", b30 == b"\x8b\xb1\x9c\x03\x00\x00", b30.hex())
    lines.append("  FUN_6f34fe30：`mov esi,[ecx+0x39c]`（容量）＋`[ecx+0x3a0]` 数组线性查找 [ebp+8]→edx 下标；")
    lines.append("  ＝数组查找体（ecx 对象类未证＝CGameUI）——EV4 B「脚本侧 getter」归属勘误候选（同偏移他类）")
    for fname, va in (("FUN_6f34d020", 0x6F34D020), ("FUN_6f3553e0", 0x6F3553E0)):
        end = fn_end(va, 0x800)
        segt = rd(va, end - va)
        n39c = segt.count(b"\x9c\x03\x00\x00")
        chk("%s_39c_stations" % fname, n39c >= 1, "%d stations, size 0x%x" % (n39c, end - va))
        lines.append("  %s 0x%08x（0x%x B）：+0x39c disp32 触点 %d" % (fname, va, end - va, n39c))
    lines.append("  CGameUI 直挂读侧 getter（经单例 getter 调用链）＝未定位（登记沿留）")
    lines.append("")

    # ---------- §11 普查负结论 ----------
    lines.append("## §11 普查负结论")
    name2, tva2, tvsz2, traw2, trsz2 = img.secs[0]
    td2 = img.data[traw2:traw2 + trsz2]
    packed = b"\x90\x03\x00\x00"
    hits390 = []
    j = 0
    while True:
        j = td2.find(packed, j)
        if j < 0:
            break
        va = tva2 + j
        op4 = td2[j - 4:j]
        op2 = td2[j - 2:j]
        if op4[:2] == b"\xf3\x0f" and op4[2] in (0x10, 0x11):
            hits390.append((va - 4, "movss" + ("R" if op4[2] == 0x10 else "W")))
        elif op2[0] in (0x8b, 0x89) and (op2[1] >> 6) == 2:
            hits390.append((va - 2, "mov" + ("R" if op2[0] == 0x8b else "W")))
        j += 1
    lines.append("  [reg+0x390] disp32 访问站全集（%d 站）：" % len(hits390))
    for va, k in hits390:
        c = back_prologue(va)
        chk("acc390_%08x" % va, True, "%s container 0x%08x" % (k, c))
        lines.append("    0x%08x %s（容器 0x%08x）" % (va, k, c))
    fh_st = sorted(va for va, k in hits390 if 0x6F368480 <= va <= 0x6F368A8D)
    chk("acc390_framehost_pair", fh_st == [0x6F3684BA, 0x6F3684D8], str([hex(v) for v in fh_st]))
    pre_c = back_prologue(0x6F36842C) if any(v == 0x6F36842C for v, _ in hits390) else None
    lines.append("  ＝帧宿主域内 [esi+0x390] 访问恰 2 站＝读 0x6f3684ba＋累加写 0x6f3684d8（同站对＝累加钟自身维护）；")
    if 0x6F36842C in [v for v, _ in hits390]:
        lines.append("  0x6f36842c（容器 0x%08x＝FUN_6f3681c0 vt 槽 12 函数）另一读站＝同对象族前置消费（登记）" % (pre_c or 0))
    lines.append("  其余 %d 站＝他类同偏移字段（0x6f12/0x6f2b/0x6f2c/0x6f2e/0x6f807 带）；[+0x390] 业务消费面＝沿留登记" % (len(hits390) - 3))
    p1 = td2.count(b"\xa1\xbc\x82\xbb\x6f") + td2.count(b"\x8b\x05\xbc\x82\xbb\x6f")
    n_f70 = segf.count(b"\xa1\xbc\x82\xbb\x6f")
    chk("dat6fbb82bc_global_used", p1 >= 100, "refs=%d" % p1)
    lines.append("  DAT_6fbb82bc 全 .text 引用 %d 站（重用全局；e0231 事实G 定时器域 [ptr+0x3c] 门同指针）；" % p1)
    lines.append("  帧宿主四轮段 obj 装载恰 %d 站＝本段独占形；[ptr]+0x6c/+0x70 域写方＝沿留登记" % n_f70)
    lines.append("")

    # ---------- 检查汇总 ----------
    total = len(checks)
    ok = sum(1 for _, c, _ in checks if c)
    lines.append("checks: %d / %d" % (ok, total))
    out = "\n".join(lines) + "\n"

    if ok != total:
        for nm, c, d in checks:
            if not c:
                sys.stderr.write("FAIL %s: %s\n" % (nm, d))
        print("SELF-CHECK FAILED: %d/%d" % (ok, total))
        return 1

    if "--write" in sys.argv:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fp:
            fp.write(out)
        print("WROTE %s (%d/%d)" % (SUMMARY_OUT, ok, total))
    else:
        print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
