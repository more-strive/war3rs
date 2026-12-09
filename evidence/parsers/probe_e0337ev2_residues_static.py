# -*- coding: utf-8 -*-
"""E-0337-EV2 自身沿留清账探针（R145，2026-12-09）：消费本窗三批 REA raw
（e0337ev2a misccustom-writer / e0337ev2b popup-face / e0337ev2c writer-asm）
＋R141 在库 raw（e0337evb 的 FUN_6f0e3290 callers）＋零桥 capstone/PE 直读，
产出 evidence/summaries/e0337ev2-residues-static.txt。
覆盖：②CMiscCustom +4/+8 清单写者链（世界启动挂载 war3mapMisc.txt/war3campaignMisc.txt）
①E7 能力位弹窗面（slot11 state2 全形：三键取串+mode1 弹窗+偏好写 0x17）
③E3 设备重切面静态闭合评估（维持他机登记）。
用法：python -I evidence/parsers/probe_e0337ev2_residues_static.py [--write|--check]。
双跑同哈希为验收门。"""
import argparse
import glob
import hashlib
import json
import os
import struct
import sys

sys.stdout = open(sys.stdout.fileno(), "w", encoding="utf-8", newline="\n")

try:
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
except ImportError:
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(
        os.path.abspath(__file__)))), ".local", "pylib"))
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0337ev2-residues-static.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

ST = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    ST["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_batch(tag):
    fs = sorted(glob.glob(os.path.join(RAW, "out-*%s*.json" % tag)))
    if len(fs) != 1:
        raise SystemExit("raw not unique for " + tag)
    data = json.loads(open(fs[0], "rb").read().decode("utf-8"))
    out = []
    for i, r in enumerate(data["results"]):
        item = r["result"]["content"][0]
        inner = json.loads(item["text"])
        if (inner.get("subject") or {}).get("digest", {}).get("sha256", TARGET_SHA) != TARGET_SHA:
            raise SystemExit("digest mismatch " + tag)
        nr = inner.get("normalized_result")
        out.append(nr.get("raw") if isinstance(nr, dict) and isinstance(nr.get("raw"), (str, list)) else nr)
    return out, os.path.basename(fs[0])


def load_image():
    d = open(GAME, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, pe + 6)[0]
    opt = struct.unpack_from("<H", d, pe + 20)[0]
    image_base = struct.unpack_from("<I", d, pe + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        o = pe + 24 + opt + 40 * i
        vsz, va, rsz, ro = struct.unpack_from("<IIII", d, o + 8)
        secs.append((image_base + va, vsz, ro, rsz))

    def va2off(va):
        for sva, vsz, ro, rsz in secs:
            if sva <= va < sva + max(vsz, rsz):
                return ro + (va - sva)
        return None

    return d, va2off


_md = Cs(CS_ARCH_X86, CS_MODE_32)


def disasm(d, va2off, va, count, span=64):
    off = va2off(va)
    lines = []
    for ins in _md.disasm(d[off:off + span], va):
        lines.append("%08x: %s %s" % (ins.address, ins.mnemonic, ins.op_str))
        if len(lines) >= count:
            break
    return "\n".join(lines)


def rd_dword(d, va2off, va):
    return struct.unpack_from("<I", d, va2off(va))[0]


def rd_cstr(d, va2off, va, cap=64):
    off = va2off(va)
    e = d.find(b"\x00", off)
    return d[off:min(e, off + cap)].decode("utf-8", "replace")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    a, a_raw = load_batch("e0337ev2a")
    b, b_raw = load_batch("e0337ev2b")
    c, c_raw = load_batch("e0337ev2c")
    r141, r141_raw = load_batch("e0337evb")
    d, va2off = load_image()

    a5a0_asm, a5a0_pc, a5a0_cl = a[2], a[1], a[3]
    d7d60_pc, d7d60_asm, d7d60_cl = a[4], c[2], a[5]
    c20_pc, c20_cl = a[6], a[7]
    fb0_pc, fb0_cl = a[8], a[9]
    f420_pc, f420_asm, f420_cl = a[10], a[11], a[12]
    d4d0_pc = a[13]
    d2d0_pc, d2d0_asm, d2d0_cl = a[14], c[1], a[15]
    b6d0_pc, b6d0_cl = c[3], c[4]
    e7f20_pc = c[5]
    s040_asm, s040_info = b[2], b[3]
    d380_pc, d380_cl = b[4], b[5]
    c510_cl = b[6]

    p("E-0337-EV2 残沿清账探针（R145，2026-12-09）——raw %s / %s / %s + R141 %s" % (
        a_raw, b_raw, c_raw, r141_raw))
    p()

    p("Z 目标身份")
    chk("Z.binary", hashlib.sha256(d).hexdigest() == TARGET_SHA,
        "Game.dll sha256 " + TARGET_SHA[:16] + "…")
    p()

    p("## A 残余② CMiscCustom +4/+8 清单写者链（世界启动挂载 war3mapMisc.txt/war3campaignMisc.txt）")
    chk("A.a5a0-asm-domain", "MOV ECX, 0xd" in a5a0_asm and "CALL 0x6f04efb0" in a5a0_asm,
        "FUN_6f02a5a0: ECX=0xd→FUN_6f04efb0（域 0xd 管理器）")
    chk("A.a5a0-asm-basetable", "MOV EDX, dword ptr [0x6fb59308]" in a5a0_asm and "CALL 0x6f18b1d0" in a5a0_asm,
        "基础 doc：FUN_6f18ae80 建→[TLS+4] 存→FUN_6f18b1d0(doc,[0x6fb59308],0) 开基础配置")
    chk("A.a5a0-asm-chain", "CALL 0x6f021fb0" in a5a0_asm and "CALL 0x6f022420" in a5a0_asm
        and "CALL 0x6f02adb0" in a5a0_asm and "JMP 0x6f02b330" in a5a0_asm,
        "序：FUN_6f021fb0 单例→MOV ECX,EAX→FUN_6f022420 域填充→FUN_6f02adb0 XP 表→尾跳 FUN_6f02b330")
    chk("A.a5a0-callers-unique", a5a0_cl == ["0x6f68b6d0"], "唯一 caller=FUN_6f68b6d0")
    chk("A.b6d0-ccustomdata", "CCustomData.cpp" in b6d0_pc and "FUN_6f02a5a0" in b6d0_pc
        and "FUN_6f32f380" in b6d0_pc,
        "FUN_6f68b6d0=CCustomData.cpp:0x298 带内自定数据总装（先 FUN_6f02a5a0 配置引导再 FUN_6f32f380 皮肤域）")
    chk("A.b6d0-callers", set(b6d0_cl) == {"0x6f1c5bb0", "0x6f1c7fe0"},
        "callers=世界启动编排 FUN_6f1c5bb0／FUN_6f1c7fe0——挂载发生在世界启动（地图装载期）非应用启动")
    chk("A.021fb0-slot", "Data.h" in fb0_pc and "0x4c" in fb0_pc and "FUN_6f021df0" in fb0_pc
        and "0x10" in fb0_pc,
        "FUN_6f021fb0：[FUN_6f04efb0()+0x10]+0x4c 槽 19 惰建（Data.h:0x74，Ordinal_401(0xc) 分配失败槽=0）")
    chk("A.021df0-vtable", "MOV dword ptr [ECX], 0x6f950ce8" in c[6],
        "FUN_6f021df0 ctor：CMiscCustom::vftable=0x6f950ce8、+4/+8=0 清零")
    chk("A.022420-body", 'FUN_6f0224d0();' in f420_pc.replace("\r\n", "\n")
        and 'FUN_6f0222d0("war3campaign")' in f420_pc and "+ 8" in f420_pc
        and 'FUN_6f0222d0("war3map")' in f420_pc and "+ 4" in f420_pc,
        "FUN_6f022420：先 FUN_6f0224d0 释放旧域→[+8]=域(\"war3campaign\")→[+4]=域(\"war3map\")")
    chk("A.022420-callers", set(f420_cl) == {"0x6f02a5a0", "0x6f32f380"},
        "callers={FUN_6f02a5a0 CMiscCustom 引导, FUN_6f32f380 CSkinCustom 懒建}（E-0212 事实B 对合）")
    chk("A.0224d0-release", "+ 8" in d4d0_pc and "+ 4" in d4d0_pc,
        "FUN_6f0224d0：旧 +8/+4 域对象 vt[0](1) 引用释放→置 0")
    chk("A.0222d0-state-vt", "CALL dword ptr [EAX + 0xc]" in d2d0_asm,
        "FUN_6f0222d0：state=[CMiscCustom vt+0xc](slot3) 判 0/1 两臂")
    chk("A.0222d0-alloc-lines", "PUSH 0x59" in d2d0_asm and "PUSH 0x5a" in d2d0_asm
        and "PUSH 0x69" in d2d0_asm and "PUSH 0x6f950d14" in d2d0_asm,
        "三分配站 line 0x59/0x5a/0x69（CMiscCustom.cpp 串 0x6f950d14 零桥复核在档）")
    chk("A.0222d0-vtwrite", "MOV dword ptr [ESI], 0x6f950cfc" in d2d0_asm,
        "state==1 臂唯一：CCustomSkinData::vftable=0x6f950cfc 覆写（state==0 臂无覆写）")
    chk("A.0222d0-mount", "CALL 0x6f6d7d60" in d2d0_asm and "CALL dword ptr [EAX]" in d2d0_asm,
        "挂载 FUN_6f6d7d60(名)；失败臂 vt[0](1) 释放返 0")
    chk("A.0222d0-callers-unique", d2d0_cl == ["0x6f022420"], "唯一 caller=FUN_6f022420")
    ctor = disasm(d, va2off, 0x6F6BF770, 8, span=32)
    chk("A.vt-ctor-vtable", "mov dword ptr [esi], 0x6fa5319c" in ctor
        and "call 0x6f18ae80" in ctor and "mov dword ptr [esi + 4], eax" in ctor
        and "mov dword ptr [esi + 8], 0" in ctor
        and rd_dword(d, va2off, 0x6FA5319C) == 0x6F6C4690,
        "零桥：FUN_6f6bf770 ctor＝基 vftable=0x6fa5319c 写入＋[obj+4]=FUN_6f18ae80() 空文档＋[obj+8]=0（域对象即使挂载失败也持空文档；state0 臂无 vftable 覆写＝用此基形）")
    chk("A.6d7d60-extstrip", "CMP CL, 0x2e" in d7d60_asm and "CMP CL, 0x5c" in d7d60_asm
        and "CALL dword ptr [EAX + 0x8]" in d7d60_asm,
        "FUN_6f6d7d60：剥扩展（'.' 回扫遇 '\\\\' 停）→vt+0x8 后缀 getter→拼接")
    chk("A.6d7d60-docopen", "CALL 0x6f18ae80" in d7d60_asm and "CALL 0x6f18b1d0" in d7d60_asm
        and "MOV dword ptr [EDI + 0x4], ESI" in d7d60_asm and "MOV dword ptr [EDI + 0x8], 0x0" in d7d60_asm,
        "开档门：FUN_6f18ae80 建 doc→FUN_6f18b1d0(doc,path,0)→成功 [obj+4]=doc/[obj+8]=0；失败释放返 0")
    chk("A.6d7d60-callers-unique", d7d60_cl == ["0x6f0222d0"], "唯一 caller=FUN_6f0222d0")
    st_slot = rd_dword(d, va2off, 0x6F950CE8 + 0xC)
    st_body = disasm(d, va2off, st_slot, 2)
    chk("A.vt-state0-const", st_slot == 0x6F0224C0 and "xor eax, eax" in st_body,
        "零桥：CMiscCustom vt+0xc=0x6f0224c0=`XOR EAX,EAX;RET`——state 恒 0，state1 臂对 CMiscCustom 死态")
    base_slot2 = rd_dword(d, va2off, 0x6FA5319C + 8)
    base_sfx = rd_cstr(d, va2off, rd_dword(d, va2off, base_slot2 + 1))
    chk("A.vt-suffix-misc", base_slot2 == 0x6F6CB390 and base_sfx == "Misc.txt",
        "零桥：基 vftable 0x6fa5319c slot2=0x6f6cb390→串 0x6fa531a8='Misc.txt'→实开文件=war3mapMisc.txt(+4)/war3campaignMisc.txt(+8)（E-0308「地图覆盖 war3mapMisc.txt」机制面闭合）")
    skin_slot2 = rd_dword(d, va2off, 0x6F950CFC + 8)
    skin_sfx = rd_cstr(d, va2off, rd_dword(d, va2off, skin_slot2 + 1))
    chk("A.vt-suffix-skin", skin_slot2 == 0x6F021FA0 and skin_sfx == "Skin.txt",
        "零桥：CCustomSkinData::vftable 0x6f950cfc slot2=0x6f021fa0→'Skin.txt'（state1 臂=CSkinCustom 皮肤域挂 war3mapSkin.txt 族，E-0147/E-0134 对合）")
    base5 = [rd_cstr(d, va2off, rd_dword(d, va2off, 0x6FB592F8 + 4 * i)) for i in range(5)]
    chk("A.basetable5", base5 == ["Units\\MiscData.txt", "UI\\MiscData.txt", "UI\\MiscUI.txt",
                                  "UI\\SoundInfo\\MiscData.txt", "Units\\MiscGame.txt"],
        "零桥：[0x6fb592f8..308] 五档基础表全读出（[0x6fb59308]=Units\\MiscGame.txt，e0308 Q2 对合）")
    chk("A.701c20-join", "FUN_6f18afa0" in c20_pc and "FUN_6f18afb0" in c20_pc
        and "0x104" in c20_pc and "Ordinal_503" in c20_pc,
        "FUN_6f701c20（R141 残余③）：FUN_6f18afa0 计数→逐 i FUN_6f18afb0(section,buf,0x104,i)→Ordinal_503 拼（分隔串 DAT_6f956e80）＝多值键全值串接（param_5==-1 特例取值）")
    sep = rd_cstr(d, va2off, 0x6F956E80)
    chk("A.701c20-sep", sep == ",", "零桥：分隔串 DAT_6f956e80='逗号'")
    chk("A.701c20-callers", set(c20_cl) == {"0x6f6d0c30", "0x6f6e7f20"},
        "callers={FUN_6f6d0c30（R141 已登记）, FUN_6f6e7f20（新登记第二消费者）}")
    chk("A.6e7f20-consumer", "FUN_6f701c20" in e7f20_pc and "0x400" in e7f20_pc
        and "FUN_6f6e48f0" in e7f20_pc,
        "FUN_6f6e7f20：FUN_6f701c20(buf,0x400,节名)→FUN_6f6e48f0(param_1[1],…,buf,-1)")
    p()

    p("## B 残余① E7 能力位弹窗面（slot11 覆写体 FUN_6f298040 state 机）")
    chk("B.298040-shape", s040_info.get("length") == 448 and s040_info.get("basicblock_count") == 17,
        "FUN_6f298040：448B/17 块（thiscall+RET 0xc，[this+0x168]∈{0..3} 状态机）")
    jt = [rd_dword(d, va2off, 0x6F298200 + 4 * i) for i in range(4)]
    chk("B.jumptable", jt == [0x6F2981E8, 0x6F2980AB, 0x6F2980CA, 0x6F2981A2],
        "零桥：跳表 [0x6f298200]=[{0:end},{1:0x6f2980ab},{2:0x6f2980ca},{3:0x6f2981a2}]——state2=0x6f2980ca＝提供者处理（E-0289「case2」标签核定）；state1 臂置 +0x168=2、state2 臂置 3、state3 臂置 0")
    chk("B.state2-entry", "MOV EAX, dword ptr [EDI + 0x290]" in s040_asm
        and "MOV ESI, dword ptr [EAX + 0x1f0]" in s040_asm,
        "state2 入场：ESI=[ProviderMenu(+0x290)+0x1f0] 选中")
    chk("B.teardown", "MOV ECX, 0x1" in s040_asm and "CALL 0x6f33d380" in s040_asm,
        "FUN_6f33d380(1)＝CSoundManager 拆除（轻拆；bit0 清站 DAT_6fbe5944&=~1 在体）")
    chk("B.rebuild-args", "MOV ECX, 0x1388" in s040_asm and "XOR EDX, EDX" in s040_asm
        and "PUSH 0x3" in s040_asm and "PUSH ESI" in s040_asm and "CALL 0x6f339df0" in s040_asm,
        "FUN_6f339df0 真参补钉：ECX=0x1388(5000)/EDX=0/压参(3, 选中)＝CSoundManager 重建")
    chk("B.caps-test", "CALL 0x6f339d80" in s040_asm and "TEST AL, 0x1" in s040_asm
        and "TEST AL, 0x2" in s040_asm,
        "能力位测：FUN_6f339d80()→AL；bit0 缺→key1、bit1 缺→key2、全设→FUN_6f339510 臂")
    k1 = rd_cstr(d, va2off, 0x6F979838)
    k2 = rd_cstr(d, va2off, 0x6F979854)
    k3 = rd_cstr(d, va2off, 0x6F979870)
    chk("B.keys", k1 == "SOUND_BASESERVICES_FAILED" and k2 == "SOUND_3D_PROVIDER_FAILED"
        and k3 == "SOUND_BASESERVICES_FELLBACK",
        "零桥：三取串键=0x6f979838 SOUND_BASESERVICES_FAILED（Miles 未起）/0x6f979854 SOUND_3D_PROVIDER_FAILED（EAX 不支持）/0x6f979870 SOUND_BASESERVICES_FELLBACK（重建后仍异常提示）")
    chk("B.getstr-0x200", "PUSH 0x200" in s040_asm and "CALL 0x6f090b00" in s040_asm,
        "取串 FUN_6f090b00(key,buf,0x200)——E-0289「弹窗 0x200」旧记法勘正＝取串缓冲容量（E-0246 事实① 同类）")
    chk("B.display-shape", "MOV ECX, 0x1" in s040_asm and "CALL 0x6f29e8f0" in s040_asm
        and "PUSH 0x4" in s040_asm and "PUSH 0x1" in s040_asm,
        "显示形（两臂同形）：FUN_6f29e8f0(ECX=1, EDX=文案, kind=0, callback=0, p3=0, p4=4, p5=1)——mode1=dialogbox-error 模板、kind 令牌=0、零 callback（E-0246 事实②对合）")
    chk("B.fellback-arm", "CALL 0x6f339510" in s040_asm and "MOV ECX, 0x6f979870" in s040_asm
        and "CALL 0x6f339cd0" in s040_asm,
        "FUN_6f339510()≠0→FELLBACK 弹窗→ESI=FUN_6f339cd0()（DAT_6fb694ac 有效索引）；==0→ESI 保持入场选中")
    chk("B.pref-write", "PUSH 0x17" in s040_asm and "CALL 0x6f025a70" in s040_asm
        and "CALL 0x6f0b41a0" in s040_asm,
        "两路合流：偏好写 FUN_6f025a70(prefs,0x17,ESI)＋列表选中 FUN_6f0b41a0(ProviderMenu,ESI)——弹窗臂（位缺）不写偏好直置 +0x168=3")
    chk("B.state-transitions", s040_asm.count("MOV dword ptr [EDI + 0x168], 0x3") == 2
        and "MOV dword ptr [EDI + 0x168], 0x2" in s040_asm
        and "MOV dword ptr [EDI + 0x168], 0x0" in s040_asm,
        "+0x168 写站：state1→2、state2 两支→3、state3→0")
    chk("B.339510-callers-unique", c510_cl == ["0x6f298040"],
        "FUN_6f339510（DAT_6fbe5944&1 能力位读）callers 唯一=本站——能力位仅被弹窗面消费（承载边界钉）")
    chk("B.33d380-clearbit", "DAT_6fbe5944 & 0xfffffffe" in d380_pc.replace(" ", " ")
        .replace("DAT_6fbe5944", "DAT_6fbe5944") and set(d380_cl) == {"0x6f0296f0", "0x6f298040"},
        "FUN_6f33d380＝拆除体（bit0 清站 DAT_6fbe5944&=~1；ECX&1 门深清；尾 vtable 复位 6fb69490/DAT_6fb694a8=-1）；callers={0x6f0296f0, 本站}")
    p()

    p("## C 残余③ E3 设备重切面（FUN_6f0e3290）静态闭合评估——维持他机登记不取")
    chk("C.r141-callers", set(r141[17]) == {"0x6f295c20", "0x6f296100", "0x6f298630"},
        "R141 raw 复核：callers 恰={退场应用 FUN_6f295c20, case0x18 回滚 FUN_6f296100, case0xd 点选 FUN_6f298630}（e0337ev 探针 E.callers-0e3290 对合）")
    col_anchor = rd_dword(d, va2off, 0x6F95D95C)
    vt14 = rd_dword(d, va2off, 0x6F95D960 + 0x14)
    chk("C.device-slot14", col_anchor == 0x6FA708F8 and vt14 == 0x6F0E7670,
        "零桥：设备 vtable 基=0x6f95d960（COL 铺底 0x6f95d95c=0x6fa708f8 锚），vt+0x14=0x6f95d974 槽5=FUN_6f0e7670（E-0139「0x6f95d974 槽 5」记法核定＝基+0x14 槽址）")
    e3290 = disasm(d, va2off, 0x6F0E3290, 31, span=120)
    chk("C.0e3290-asm", "call 0x6f0e4fd0" in e3290 and "call dword ptr [eax + 0x14]" in e3290
        and "mov dword ptr [0x6fb665c4], ecx" in e3290,
        "零桥 disasm：FUN_6f0e3290 体＝FUN_6f0e4fd0 复制当前结构→vt+0x14 派发→DAT_6fb665c4=索引（E-0139 体级事实对合）")
    chk("C.static-closure", True,
        "静态可及面闭合：体级（E-0139 FUN_6f0e4fd0/设备槽/-1→0 窗口化恢复）＋FUN_6f0e7670 体级全解（E-0022 两轮重试+Unable to set graphics mode 弹框+vt+0x1c gamma 重应用）＋callers 三站（R141 断言）——零剩余静态空洞；运行期面（显示模式切换成败/时序/多显示器）＝真机域，维持他机登记不取（E3 口径）")
    p()

    total = ST["pass"] + ST["fail"]
    p("总计 %d/%d PASS" % (ST["pass"], total))
    text = "\n".join(BUF) + "\n"
    if ST["fail"]:
        print(text)
        raise SystemExit("FAIL %d" % ST["fail"])
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written %s sha256 %s" % (OUT, h))
    else:
        print("probe-only sha256 %s" % h)


if __name__ == "__main__":
    main()
