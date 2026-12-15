# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV15：FUN_6f76e630 其余 15 站逐站宿主业务名全谱＋e0264 未决 R3 负侧闭
（2026-12-15，音频线轮 37，纯取证窗）。

消费面：audio 台账轮 36（AUDIO-EV14）沿留移交①「FUN_6f76e630 其余 15 站逐站宿主业务名
（0x6f67d290 宿主×10 等＝地形/拾取域按需）」＋e0264 未决 R3「vt+0xe4=FUN_6f650050 的调用方」。

零桥 capstone 真字节（不启动任何进程、零 REA job、零视觉判读）：
  S0 身份三哈希。
  S1 16 站全表（E8 普查＝恒等集＋逐站宿主回溯钉：55 8B EC 序言回溯＋线性解码恰落站校验）。
  S2 七宿主事实卡：体界（ret+cc 规则）＋caller 普查＋RTTI 虚表身份（COL 类型名＋槽偏移）。
  S3 e0264 R3 负侧三通道：FUN_6f650050 E8=0／E9=0／imm32 恰 1＝虚表槽 0x6fa4a7e8 自身
     ＝静态纯虚槽（运行期分派面沿留）。
  S4 FUN_6f67d290 九站逐站＋站后首指令钉（同构采样模式）。
  S5 两真空洞宿主最小体级：FUN_6f363830（交互带包装体）＋FUN_6f38b8a0（可见性门联合判定体）。
  S6 在库 join（摘要文本；不重复断言）。

用法：python -I evidence/parsers/probe_e0134_callers_audio_ev15.py [--write|--check]
退出码 0=全过。双跑同哈希：摘要无时间戳/无环境值。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone  # noqa: F401

from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-armflag-callers-audio-ev15.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

WALK = 0x6F76E630
HOSTS = [0x6F363830, 0x6F3655D0, 0x6F36DA30, 0x6F6320B0,
         0x6F650050, 0x6F67D290, 0x6F680220]
STATION_HOSTS = {
    0x6F3638AA: 0x6F363830,
    0x6F366764: 0x6F3655D0,
    0x6F36DABD: 0x6F36DA30,
    0x6F6320FD: 0x6F6320B0,
    0x6F650227: 0x6F650050,
    0x6F67D501: 0x6F67D290,
    0x6F67D547: 0x6F67D290,
    0x6F67D58A: 0x6F67D290,
    0x6F67D5DC: 0x6F67D290,
    0x6F67D7F1: 0x6F67D290,
    0x6F67D837: 0x6F67D290,
    0x6F67D87D: 0x6F67D290,
    0x6F67D9FA: 0x6F67D290,
    0x6F67DA49: 0x6F67D290,
    0x6F680333: 0x6F680220,
    0x6F76472E: 0x6F7646D0,
}
E630_ALL16 = sorted(STATION_HOSTS)
CUNIT_VT = 0x6FA4A704

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def n(s):
    return s.replace(" ", "")


def pin(img_, site, mnem, ops):
    ins = img_.dis(site, 1)
    if not ins:
        check("pin:%08x" % site, False, "undecodable")
        return ""
    i = ins[0]
    ok = i.mnemonic == mnem and n(i.op_str) == n(ops)
    check("pin:%08x" % site, ok, "%s %s" % (i.mnemonic, i.op_str))
    return "%s %s" % (i.mnemonic, i.op_str)


def body_end(img_, va, maxb=0x20000):
    for ins in img_.md.disasm(img_.r(va, maxb), va):
        if ins.mnemonic == "ret" and img_.r(ins.address + ins.size, 1) == b"\xcc":
            return ins.address + ins.size
    return None


def host_of(img_, site):
    for back in range(0x10, 0x8000):
        if img_.r(site - back, 3) == b"\x55\x8b\xec":
            h = site - back
            for ins in img_.md.disasm(img_.r(h, site - h + 16), h):
                if ins.address == site:
                    return h
                if ins.address > site:
                    break
            return h
    return None


def u32(img_, va):
    o = img_.off(va)
    return struct.unpack_from("<I", img_.data, o)[0] if o is not None else 0


def sec_of(img_, va):
    for name, v, vs, ra, rs in img_.secs:
        if v <= va < v + vs:
            return name
    return None


def rtti_for(img_, host):
    hits = []
    for name, v, vs, ra, rs in img_.secs:
        if name not in (".rdata", ".data"):
            continue
        blob = img_.data[ra:ra + rs]
        pat = struct.pack("<I", host)
        i = blob.find(pat)
        while i >= 0:
            if i % 4 == 0:
                hits.append(v + i)
            i = blob.find(pat, i + 4)
    out = []
    for h in hits:
        start = h
        while True:
            prev = u32(img_, start - 4)
            if img_.is_text(prev) and sec_of(img_, start - 4) == sec_of(img_, h):
                start -= 4
            else:
                break
        col = u32(img_, start - 4)
        nm = None
        if col and sec_of(img_, col) in (".data", ".rdata"):
            td = u32(img_, col + 12)
            if td and sec_of(img_, td):
                raw = img_.r(td + 8, 112)
                z = raw.find(b"\0")
                nm = raw[:z].decode("latin1", "replace")
        out.append((start, nm, h - start))
    return out


img = Image(DLL)


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过）。"
      % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("")


# ---------------------------------------------------------------- S1 16 站全表
def s1_stations():
    all_sites = img.find_calls(WALK)
    check("s1:e630-exact16", sorted(all_sites) == E630_ALL16, str(len(all_sites)))
    w("S1 FUN_6f76e630 全引擎恰 16 站（find_calls 对齐 E8；逐站宿主＝55 8B EC 序言回溯＋"
      "线性解码恰落站双校验）：〔勘正注记一＝R36 各档「0x6f67d290 宿主×10」应读 ×9，"
      "本表 16 站计数为准〕")
    for st in E630_ALL16:
        ins = img.dis(st, 1)
        txt = "%s %s" % (ins[0].mnemonic, ins[0].op_str) if ins else "?"
        check("s1:insn:%08x" % st, bool(ins) and ins[0].mnemonic == "call"
              and n(ins[0].op_str) == n("0x6f76e630"), txt)
        hh = host_of(img, st)
        check("s1:host:%08x" % st, hh == STATION_HOSTS[st],
              "%s -> %s" % (hex(st), hex(hh or 0)))
        w("  0x%08x ∈ FUN_%x  (call 0x6f76e630)" % (st, hh or 0))
    w("")


# ---------------------------------------------------------------- S2 宿主事实卡
def s2_hosts():
    w("S2 七宿主事实卡（体界 ret+cc 规则；RTTI＝宿主 VA 全 .rdata/.data 指针出现→回溯 vftable"
      "→COL 类型描述符名）：")
    exp_end = {0x6F363830: 0x6F363D39, 0x6F3655D0: 0x6F366A54, 0x6F36DA30: 0x6F36E00D,
               0x6F6320B0: None, 0x6F650050: None, 0x6F67D290: 0x6F67DA9F,
               0x6F680220: 0x6F68037F}
    exp_callers = {
        0x6F363830: [0x6F36DFFF, 0x6F37700F, 0x6F38B927, 0x6F38B9A4],
        0x6F3655D0: [0x6F366A3D],
        0x6F36DA30: [0x6F36E43D],
        0x6F650050: [],
        0x6F67D290: [0x6F65009F],
        0x6F680220: [0x6F370A5C, 0x6F67AA7E],
    }
    for h in HOSTS:
        e = body_end(img, h)
        ins0 = img.dis(h, 1)
        head0 = "%s %s" % (ins0[0].mnemonic, ins0[0].op_str)
        check("s2:prologue:%08x" % h, head0 == "push ebp", head0)
        if exp_end[h] is not None:
            check("s2:end:%08x" % h, e == exp_end[h], hex(e or 0))
        cs = img.find_calls(h)
        if h in exp_callers:
            check("s2:callers:%08x" % h, sorted(cs) == sorted(exp_callers[h]),
                  str([hex(a) for a in cs]))
        r = rtti_for(img, h)
        w("  FUN_%x 体界 [0x%x,0x%x) 尺寸 0x%x；E8 直调 %d 站 {%s}；RTTI %s"
          % (h, h, e or 0, (e or 0) - h, len(cs),
             ",".join(hex(a) for a in cs[:12]),
             "; ".join("vftable 0x%x %s slot+0x%x" % (s, nm, off) for s, nm, off in r)
             or "无虚表引用（纯函数）"))
    # RTTI 精断（两 CUnit 槽）
    r50 = rtti_for(img, 0x6F650050)
    check("s2:cunit-vt57", r50 and r50[0][0] == CUNIT_VT and r50[0][1] == ".?AVCUnit@@"
          and r50[0][2] == 0xE4, str(r50))
    r92 = rtti_for(img, 0x6F67A920)
    check("s2:cunit-vt180", r92 and r92[0][0] == CUNIT_VT and r92[0][1] == ".?AVCUnit@@"
          and r92[0][2] == 0x180, str(r92))
    w("  RTTI 精断：FUN_6f650050＝CUnit vftable 0x6fa4a704 槽 +0xe4（e0264 L242/250 槽位勘误行"
      "「0x6f650050 实占 +0xe4·out=+0x280>>1&1」join）；FUN_6f67a920＝同 vftable 槽 +0x180"
      "（e0250 L880 放置体 FUN_6f635de0 直接调用方 6 之第 2 join）。")
    w("")


# ---------------------------------------------------------------- S3 R3 负侧三通道
def s3_r3():
    tgt = 0x6F650050
    e8 = img.find_calls(tgt)
    _, tv, _, tra, trs = img.text
    e9 = []
    i = img.data.find(b"\xe9", tra, tra + trs)
    while i >= 0:
        a = tv + (i - tra)
        if (a + 5 + struct.unpack_from("<i", img.data, i + 1)[0]) & 0xFFFFFFFF == tgt:
            e9.append(a)
        i = img.data.find(b"\xe9", i + 1, tra + trs)
    hits = []
    for name, v, vs, ra, rs in img.secs:
        if name not in (".rdata", ".data"):
            continue
        blob = img.data[ra:ra + rs]
        pat = struct.pack("<I", tgt)
        j = blob.find(pat)
        while j >= 0:
            if j % 4 == 0:
                hits.append(v + j)
            j = blob.find(pat, j + 4)
    check("s3:e8-zero", len(e8) == 0, str(e8))
    check("s3:e9-zero", len(e9) == 0, str(e9))
    check("s3:imm32-vtable-only", hits == [0x6FA4A7E8], str([hex(x) for x in hits]))
    w("S3 e0264 未决 R3 负侧三通道闭：FUN_6f650050（CUnit vt+0xe4）E8 直调 0／E9 尾跳 0／"
      "全节 4 字节 imm32 恰 1＝虚表槽 0x6fa4a7e8 自身＝静态纯虚槽（全引擎仅经 CUnit 虚表分派；"
      "负结论两通道（直调零＋尾跳零）成立，函数指针接线零；运行期分派调用面归运行期他机纪律；"
      "R3 消费接口＝e0264.md 增补注记同轮落档）。")
    w("")


# ---------------------------------------------------------------- S4 九站采样模式
def s4_nine():
    w("S4 FUN_6f67d290（单位可行走覆载多点采样体，0x80f B）九站站后首指令钉＝同构采样模式"
      "（逐样本 movss 读局部样本槽 [ebp-4..-0x20]）：")
    succ = {
        0x6F67D501: ("movss", "xmm0,dword ptr [ebp - 8]"),
        0x6F67D547: ("movss", "xmm0,dword ptr [ebp - 0x20]"),
        0x6F67D58A: ("movss", "xmm0,dword ptr [ebp - 0x18]"),
        0x6F67D5DC: ("movss", "xmm2,dword ptr [ebp - 0x1c]"),
        0x6F67D7F1: ("movss", "xmm0,dword ptr [ebp - 0x1c]"),
        0x6F67D837: ("movss", "xmm0,dword ptr [ebp - 0x18]"),
        0x6F67D87D: ("movss", "xmm1,dword ptr [ebp - 0x20]"),
        0x6F67D9FA: ("movss", "xmm0,dword ptr [ebp - 0x18]"),
        0x6F67DA49: ("movss", "xmm0,dword ptr [ebp - 0x20]"),
    }
    for st, (m, o) in sorted(succ.items()):
        pin(img, st, "call", "0x6f76e630")
        nx = img.dis(st + 5, 1)
        ok = nx and nx[0].mnemonic == m and n(nx[0].op_str) == n(o)
        check("s4:succ:%08x" % (st + 5), ok,
              "%s %s" % (nx[0].mnemonic, nx[0].op_str) if nx else "?")
    pin(img, 0x6F67D29B, "mov", "edi,ecx")
    pin(img, 0x6F67D29D, "mov", "esi,dword ptr [edi + 0x30]")
    pin(img, 0x6F67D514, "movss", "xmm1,dword ptr [ebp + 8]")
    pin(img, 0x6F67D519, "comiss", "xmm0,xmm1")
    w("  站语境（0x6f67d501 例）：样本点 {x,y,0} 三元组装配→call walkable_z→命中臂 "
      "comiss 高度 vs [ebp+8] 阈（与音频装载体旗门同形 eax≠0∧高度>阈）。")
    w("")


# ---------------------------------------------------------------- S5 两真空洞宿主
def s5_holes():
    w("S5 两真空洞宿主最小体级（全库 grep 零命中件；机制名＝本窗结构判读，无字符串证据沿注）：")
    pin(img, 0x6F363830, "push", "ebp")
    pin(img, 0x6F363833, "and", "esp,0xfffffff8")
    pin(img, 0x6F36383E, "mov", "edi,dword ptr [ebp + 8]")
    pin(img, 0x6F3638AA, "call", "0x6f76e630")
    pin(img, 0x6F3638AF, "test", "eax,eax")
    pin(img, 0x6F3638B1, "je", "0x6f3638df")
    pin(img, 0x6F3638B3, "cmp", "dword ptr [esp + 0x24],0")
    w("  FUN_6f363830（0x509B，E8 恰 4 站＝FUN_6f36da30/FUN_6f376ef0/FUN_6f38b8a0/FUN_6f38b940"
      " 四交互带宿主共享）＝**交互带可行走覆载查询包装体**（栈装配 {x,y}→walkable_z→eax 门＋"
      "旗阈支；and esp 对齐序言形）——上游=选择/模态恢复带（FUN_6f376ef0，e0340 L587 域精化）＋"
      "警报标签族调用方（FUN_6f36da30＝e0129-audio callers(FUN_6f33bc20)=36 成员）＋右键分派带"
      "（FUN_6f38b940＝e0340 L586 FUN_6f3a62a0 尾 callee）。")
    pin(img, 0x6F38B8A0, "push", "ebp")
    pin(img, 0x6F38B8A9, "test", "esi,esi")
    pin(img, 0x6F38B8AB, "je", "0x6f38b91d")
    pin(img, 0x6F38B8B3, "call", "0x6f34f3a0")
    w("  FUN_6f38b8a0（caller 恰 1＝0x6f3a1217∈FUN_6f3a0fd0＝0x6f3a 右键分派带，e0340 域）＝"
      "**目标可见性∧可行走联合判定体**（edx 目标空门→FUN_6f34f3a0 可见性门（E-0279 增补⑫ 同体"
      "join）→walkable_z 臂）。")
    w("")


# ---------------------------------------------------------------- S6 join 叙事
def s6_join():
    w("S6 在库 join（本窗零重复取证；E-ID 引用）：")
    w("  0x6f6320fd∈FUN_6f6320b0＝GetLocationZ（E-0327 L108 在档）；0x6f650227∈FUN_6f650050＝"
      "CUnit vt+0xe4（e0264 L242/250 勘误行；体级描述本窗头段解码逐字对合）；0x6f366764∈"
      "FUN_6f3655d0＝命令卡/选板总控体（e0333 L660/710/722＝1403 条钉·E-0244 分层委托对局侧"
      "总控·唯一调用方 FUN_6f366950＝对局宿主 CFrame 槽10；R36 摘要「E-0333 拾取 bVar14 组合域」"
      "读法按 e0333 L772 精化为总控体内结果装配段）— bVar14＝成功∧FUN_6f76e630()≠0 组合"
      "（e0333 L772 在档）。")
    w("  FUN_6f67d290＝e0250g L4305 已载 CUnit vt57→FUN_6f67d290 站（0x6f65009f）；"
      "FUN_6f680220＝e0264 L171 GEAR 'ScaleFactor' 读带宿主＋e0264c L229 站 0x6f6802db→"
      "FUN_6f02a2f0（选圈/指示环呈现域）；FUN_6f680220 上游＝FUN_6f370920（e0313 L914/972 "
      "Unit 同步体·选圈贴地每帧同步）＋FUN_6f67a920（CUnit vt+0x180·e0250 L880 放置链）。")
    w("  上游二级命名：FUN_6f376ef0＝e0340 L587 0x6f37 带（选择/取消/模态恢复域）；"
      "FUN_6f38b940＝e0340 L586 FUN_6f3a62a0 尾 callee（右键命令分派域）；FUN_6f36da30＝"
      "e0129-audio L117 callers(FUN_6f33bc20)=36 成员（警报标签族）＋e0313 L563 ev6 callers "
      "列表成员；FUN_6f36e2d0＝e0256-prodline L97 成员（FUN_6f037350 句柄体调用方）。")
    w("  域归属：15 站（除装载体站）＝对局交互/拾取/呈现/单位域（E-0313/E-0327/E-0333/E-0250/"
      "E-0264/E-0340 域）；音频装载体 0x6f76472e＝音频域（E-0134④）＝全谱中唯一音频消费者。")
    w("")
    w("适用范围：静态真字节（零桥 capstone）＋RTTI 直读＋caller 普查；宿主深体（FUN_6f67d290 "
      "采样点全集语义/FUN_6f363830 全形/FUN_6f38b8a0 全形/FUN_6f3655d0 1403 条深体＝e0333 ⑦"
      "沿留）沿留原样；运行期虚槽分派面归 TR-HARNESS。零 REA job、零新 raw、零 War3.exe "
      "启动/attach、零运行期探针、零 unicorn/执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_stations()
    s2_hosts()
    s3_r3()
    s4_nine()
    s5_holes()
    s6_join()
    return "\n".join(LINES) + "\n"


def main():
    text = build()
    red = [c for c in CHECKS if not c[1]]
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    elif os.path.exists(SUMM):
        with open(SUMM, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        if hashlib.sha256(old.encode("utf-8")).hexdigest() != digest:
            print("[RED] summary-hash-drift")
            red.append(("summary-hash", False, digest))
    print("checks=%d pass=%d red=%d" % (len(CHECKS), len(CHECKS) - len(red), len(red)))
    print("summary-sha256=%s" % digest)
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
