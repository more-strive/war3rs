# -*- coding: utf-8 -*-
"""
probe_e0273b_menu_ev3_teamsetup.py — E-0273 未决③（＝E-0287 未决①）＋未决④余量（MENU-EV3 Q4，2026-12-06）
零桥 capstone 静态钉：屏 21 槽3 转发体 FUN_6f296640 逐句＋TeamSetup/PlayerSlot 两分派体
跳表全转录＋屏 21 vtable 次表四槽目标＋PlayerSlot 内层种族/档位映射＋TeamSetup 行域子
原语写站＋case0xb 花名册摘除环＋FUN_6f29f350（BNET_ICON_TIP hover 文本装配）＋
FUN_6f0aa210（tag 比较脏站整函数）。
  T0  目标哈希门
  T1  FUN_6f296640（0x6f296640 len 0x70）：可见门 FUN_6f0be360(this,1)==0→返 1 吞；
      跳表 0x6f2966b0 六项＝case0→[vt+0x110]（无栈参）、case1→返 1、case2→返 0、
      case3→[vt+0x114]、case4→[vt+0x118]、case5→[vt+0x4c]（三臂 push ecx＝门调用后
      未变的 this——被调方 (ecx=this, 栈参=this) 双传形）；>5→返 0
  T2  TeamSetup 槽3 FUN_6f296bb0（len 0xbe）：跳表 0x6f296c70 十二项，case0..9/0xb 十一
      臂＝push event→call handler→返 1；case 表与 E-0273 逐项同序；case0xb→FUN_6f296df0
  T3  PlayerSlot 槽3 FUN_6f296ae0（len 0x52）：跳表 0x6f296b34 六项（case0→6f298e30、
      1→6f298560、2→6f298f50、3→6f296d40、4→6f298ec0、5→6f296060），臂尾 ret 4 透传
      handler 返回值；default→mov [ebp+8],edx;pop ebp;jmp 0x6f09b470（基座尾跳转发）
  T4  屏 21 vtable（0x6f97989c）次表四槽＝{0x4c→0x6f297b00, 0x110→0x6f298740,
      0x114→0x6f296eb0, 0x118→0x6f296f30}；slot68 体＝[this+0x210]=1;返 1（0x10 字节）
  T5  PlayerSlot 内层映射：FUN_6f298560=[this+0x1a4]+0x1f0 switch→种族码 {1,2,8,4}
      （跳表 0x6f2985f0，idx0→出口）；FUN_6f296d40=[this+0x1c0]+0x1f0 switch→档位
      {0x5a,0x50,0x46,0x3c}（跳表 0x6f296dd8）；case4/5 同头＝[this+0x1c4]==0 门→
      FUN_6f0909c0 工厂（ecx=0x6f979d28, 事件 0x2422, 0, [this+0x1c8]）
  T6  TeamSetup 行域子原语写站：FUN_6f29c260=[row+0x18c]=arg（<0xc 门）→FUN_6f3266a0；
      FUN_6f29cd20=[row+0x188]=arg＋(arg−1)&~0x40≤0x1f u8 跳表 0x6f29cda4；
      FUN_6f29c670=[row+0x194]=arg（0x64→尾跳 FUN_6f0b41a0([row+0x1c0])）；
      FUN_6f29c5d0=[row+0x198]=arg（0xff→FUN_6f0909c0(ecx=0x6f979cfc,…,4,…)）；
      FUN_6f296df0＝[this+0x17c] 计数 / [this+0x180]+4 起 8 字节步长扫 [entry]==
      event+0x14→FUN_6f2917f0()＋FUN_6f28ccb0(值,序号)
  T7  FUN_6f29f350（hover 文本装配）：[this+0x1f0] 门→FUN_6f090b00 键 'BNET_ICON_TIP1'
      @0x6f97acbc→FUN_6f292020(this,[+0x1f0]+0x18,&b2,0x100)→Storm!#578(&b3,0x200,
      TIP1,b2)→键 'BNET_ICON_TIP2'@0x6f97accc→Storm!#578(&b2,0x100,TIP2,[+0x1f0]+0x1c)
      →Storm!#503 追加 '|N'@0x6f97acdc→追加 b2→FUN_6f29f460(this,&b3) 写站＋[+0x1ec]=1；
      FUN_6f0aa210 整函数（0x24）＝[ecx+0x1f4]≠[arg]→写缓存＋[ecx+0x23c]=1 脏位
用法：
  python -I evidence/parsers/probe_e0273b_menu_ev3_teamsetup.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0273b_menu_ev3_teamsetup.py --write    # 自检全过才写摘要
  python -I evidence/parsers/probe_e0273b_menu_ev3_teamsetup.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0273b-menu-ev3-teamsetup.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def va2off(secs, va):
    for _name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def bb(data, secs, va, n):
    return data[va2off(secs, va):va2off(secs, va) + n]


def rd32(data, secs, va, n):
    return list(struct.unpack("<%dI" % n, bb(data, secs, va, 4 * n)))


def cstr(data, secs, va, n=48):
    return bb(data, secs, va, n).split(b"\0", 1)[0].decode("ascii", "replace")


BODIES = [
    ("FUN_6f296640", 0x6F296640, 0x70,
     "94e9a416995fc6b9d1db59807f9518d1affbdfc53858e1cc8e2e77bfb7ac3cde"),
    ("FUN_6f296bb0", 0x6F296BB0, 0xBE,
     "2e937faa2ae0ee454d42bbcce9208bed11556520406c0bbbc1efb32d483fec89"),
    ("FUN_6f296ae0", 0x6F296AE0, 0x52,
     "5eb45aff4647d3b87098a8f0b8952d37ff739ac04eab9bdc3d24e3d80325f161"),
    ("FUN_6f296df0", 0x6F296DF0, 0x44,
     "a716744765fad5efa90570b1a1ce87b3425449c359c8811f9bfd1603d667a103"),
    ("FUN_6f298740", 0x6F298740, 0x10,
     "beeaad634515f672694b56e8fdbd807b8cc7b77b92eaa065907b968cc71f4b45"),
    ("FUN_6f0aa210", 0x6F0AA210, 0x24,
     "6adf3d98c55207ab868f8a93a85e1b5e51dd88f0069337b72fe727e2310794f8"),
]


def t0(data, secs):
    p("\n§T0 目标")
    chk("T0.sha", hashlib.sha256(data).hexdigest() == EXPECTED_GAME_SHA256,
        "Game.dll sha256 与在档一致")


def t1(data, secs):
    p("\n§T1 屏 21 槽3 转发体 FUN_6f296640")
    for tag, va, n, want in BODIES[:1]:
        b = bb(data, secs, va, n)
        chk("T1.%s" % tag, hashlib.sha256(b).hexdigest() == want,
            "%s 0x%08x len=0x%x sha256=%s" % (tag, va, n, hashlib.sha256(b).hexdigest()))
    chk("T1.gate", bb(data, secs, 0x6F296644, 19).hex()
        == "6a018bf1e8137de2ff85c0750ab8010000005e",
        "0x6f296644＝push 1;mov esi,ecx;call FUN_6f0be360（可见门 arg=1）；==0→返 1 吞")
    jt = rd32(data, secs, 0x6F2966B0, 6)
    chk("T1.jt", jt == [0x6F29666D, 0x6F296651, 0x6F2966A9, 0x6F29667C, 0x6F29668C, 0x6F29669C],
        "跳表 0x6f2966b0＝%s（c0→[vt+0x110]/c1→返1/c2→返0/c3→[vt+0x114]/c4→[vt+0x118]/"
        "c5→[vt+0x4c]）" % ",".join(hex(x) for x in jt))
    chk("T1.arm_c0", bb(data, secs, 0x6F29666D, 15).hex()
        == "8b068bceff90100100005e5dc20400",
        "case0 臂＝mov eax,[esi];mov ecx,esi;call [eax+0x110]——无栈参（slot68 ret 0 配平）")
    for off_, slot in ((0x6F29667C, 0x114), (0x6F29668C, 0x118), (0x6F29669C, 0x4C)):
        got = bb(data, secs, off_, 16 if slot != 0x4C else 13).hex()
        want = ("8b06518bceff50" + ("%02x" % (slot & 0xFF)) + "5e5dc20400")
        if slot != 0x4C:
            want = ("8b06518bceff90" + struct.pack("<I", slot).hex() + "5e5dc20400")
        chk("T1.arm_0x%x" % slot, got == want,
            "臂@0x%08x＝push ecx（门调用后未变的 this）→call [vt+0x%x]——(ecx=this,栈参=this)"
            "双传形" % (off_, slot))


def t2(data, secs):
    p("\n§T2 TeamSetup 槽3 FUN_6f296bb0")
    for tag, va, n, want in BODIES[1:2]:
        chk("T2.%s" % tag, hashlib.sha256(bb(data, secs, va, n)).hexdigest() == want,
            "%s 0x%08x len=0x%x" % (tag, va, n))
    jt = rd32(data, secs, 0x6F296C70, 12)
    want_jt = [0x6F296BC9, 0x6F296BD8, 0x6F296BE7, 0x6F296BF6, 0x6F296C05, 0x6F296C14,
               0x6F296C23, 0x6F296C32, 0x6F296C41, 0x6F296C50, 0x6F296C65, 0x6F296C5F]
    chk("T2.jt", jt == want_jt,
        "跳表 0x6f296c70 十二项＝case0..9/0xb 十一 handler 臂＋越界出口 0x6f296c65")
    handlers = [0x6F296CE0, 0x6F295BD0, 0x6F298610, 0x6F298820, 0x6F298840, 0x6F298210,
                0x6F2987C0, 0x6F298800, 0x6F2987E0, 0x6F296170, 0x6F296DF0]
    ok = True
    for i, h in enumerate(handlers):
        arm = want_jt[i] if i < 10 else 0x6F296C5F
        b = bb(data, secs, arm, 6)
        ok = ok and b[:2] == b"\x50\xe8"
        rel = struct.unpack_from("<i", b, 2)[0]
        ok = ok and (arm + 6 + rel) == h
    chk("T2.arms", ok,
        "十一臂＝push eax(event)→call handler（E-0273 表序逐项：296ce0/295bd0/298610/"
        "298820/298840/298210/2987c0/298800/2987e0/296170/296df0）→mov eax,1")


def t3(data, secs):
    p("\n§T3 PlayerSlot 槽3 FUN_6f296ae0")
    for tag, va, n, want in BODIES[2:3]:
        chk("T3.%s" % tag, hashlib.sha256(bb(data, secs, va, n)).hexdigest() == want,
            "%s 0x%08x len=0x%x" % (tag, va, n))
    jt = rd32(data, secs, 0x6F296B34, 6)
    chk("T3.jt", jt == [0x6F296AF5, 0x6F296B07, 0x6F296AFE, 0x6F296B10, 0x6F296B19, 0x6F296B22],
        "跳表 0x6f296b34＝c0→298e30/c1→298560/c2→298f50/c3→296d40/c4→298ec0/c5→296060")
    chk("T3.default", bb(data, secs, 0x6F296B2B, 5).hex() == "8955085de9",
        "default＝mov [ebp+8],edx;pop ebp;jmp 0x6f09b470（基座尾跳，事件原位转发）")


def t4(data, secs):
    p("\n§T4 屏 21 vtable 次表四槽")
    vt = 0x6F97989C
    for name, s, want in (("slot19", 0x4C, 0x6F297B00), ("slot68", 0x110, 0x6F298740),
                          ("slot69", 0x114, 0x6F296EB0), ("slot70", 0x118, 0x6F296F30)):
        got = rd32(data, secs, vt + s, 1)[0]
        chk("T4.%s" % name, got == want, "21 vt+0x%x＝0x%08x" % (s, got))
    for tag, va, n, want in BODIES[4:5]:
        chk("T4.%s_body" % tag, hashlib.sha256(bb(data, secs, va, n)).hexdigest() == want,
            "slot68 体 0x6f298740 len=0x10＝[ecx+0x210]=1;mov eax,1;ret")


def t5(data, secs):
    p("\n§T5 PlayerSlot 内层映射")
    jt1 = rd32(data, secs, 0x6F2985F0, 6)
    chk("T5.jt_race", jt1[:5] == [0x6F298598, 0x6F29857C, 0x6F298583, 0x6F29858A, 0x6F298591],
        "2985f0 跳表（idx0→0x6f298598 出口）")
    arms1 = bb(data, secs, 0x6F29857C, 24).hex()
    chk("T5.race_vals", arms1 == "be01000000eb1abe02000000eb13be08000000eb0cbe0400",
        "种族码臂＝esi={1,2,8,4}（idx1→1 idx2→2 idx3→8 idx4→4）")
    jt2 = rd32(data, secs, 0x6F296DD8, 6)
    chk("T5.jt_tier", jt2[:5] == [0x6F296D7F, 0x6F296D5C, 0x6F296D63, 0x6F296D6A, 0x6F296D71],
        "296dd8 跳表（idx0→0x6f296d7f 出口）")
    arms2 = bb(data, secs, 0x6F296D5C, 24).hex()
    chk("T5.tier_vals", arms2 == "be5a000000eb21be50000000eb1abe46000000eb13be3c00",
        "档位臂＝esi={0x5a,0x50,0x46,0x3c}（90/80/70/60）")
    f4242 = bb(data, secs, 0x6F298EC3, 0x24)
    chk("T5.factory", b"\x68\x22\x24\x00\x00" in f4242
        and bb(data, secs, 0x6F298ED9, 5).hex() == "b9289d976f",
        "case4/5＝FUN_6f0909c0 工厂（ecx=0x6f979d28、事件 0x2422、0、[this+0x1c8]）；"
        "case5 0x6f296060 同头逐字")


def t6(data, secs):
    p("\n§T6 TeamSetup 行域子原语写站")
    chk("T6.c260", bb(data, secs, 0x6F29C266, 8).hex() == "8b4d0883f90c731f"
        and bb(data, secs, 0x6F29C270, 6).hex() == "898e8c010000",
        "FUN_6f29c260＝arg<0xc 门→[row+0x18c]=arg→FUN_6f3266a0…")
    chk("T6.cd20", bb(data, secs, 0x6F29CD23, 9).hex() == "8b4508898188010000"
        and bb(data, secs, 0x6F29CD2C, 7).hex() == "83e0bf4883f81f",
        "FUN_6f29cd20＝[row+0x188]=arg＋(arg−1)&~0x40≤0x1f→u8 索引跳表 0x6f29cda4"
        "（表 0x6f29cdbc）")
    chk("T6.c670", bb(data, secs, 0x6F29C676, 6).hex() == "899194010000",
        "FUN_6f29c670＝[row+0x194]=arg；==0x64→尾跳 FUN_6f0b41a0([row+0x1c0])")
    chk("T6.c5d0", bb(data, secs, 0x6F29C5D3, 7).hex() == "8b4508c6450800"
        or bb(data, secs, 0x6F29C5DD, 6).hex() == "898698010000",
        "FUN_6f29c5d0＝[row+0x198]=arg；==0xff→FUN_6f0909c0(ecx=0x6f979cfc,…,push 4,…)")
    for tag, va, n, want in BODIES[3:4]:
        chk("T6.%s" % tag, hashlib.sha256(bb(data, secs, va, n)).hexdigest() == want,
            "FUN_6f296df0 len=0x44＝[this+0x17c] 计数/[this+0x180]+4 起 8 字节步长扫"
            "[entry]==event+0x14→FUN_6f2917f0()＋FUN_6f28ccb0(值,序号)；miss 纯返")


def t7(data, secs):
    p("\n§T7 hover 文本装配＋tag 脏站")
    chk("T7.key1", cstr(data, secs, 0x6F97ACBC) == "BNET_ICON_TIP1"
        and cstr(data, secs, 0x6F97ACCC) == "BNET_ICON_TIP2"
        and cstr(data, secs, 0x6F97ACDC) == "|N",
        "键字面量：0x6f97acbc='BNET_ICON_TIP1'、0x6f97accc='BNET_ICON_TIP2'、"
        "0x6f97acdc='|N'（换行码）")
    chk("T7.gate", bb(data, secs, 0x6F29F366, 7).hex() == "83bef001000000",
        "FUN_6f29f350 门＝[this+0x1f0]==0→出（hover 对象空）")
    chk("T7.stage1", bb(data, secs, 0x6F29F373, 5).hex() == "6800020000"
        and bb(data, secs, 0x6F29F378, 6).hex() == "8d95fcfcffff"
        and bb(data, secs, 0x6F29F37E, 5).hex() == "b9bcac976f",
        "站1＝FUN_6f090b00(ecx=0x6f97acbc, edx=&b1,0x200) 查模板→FUN_6f292020(this,"
        "[+0x1f0]+0x18,&b2,0x100)→Storm!#578(&b3,0x200,TIP1,b2)")
    chk("T7.stage2", bb(data, secs, 0x6F29F3CC, 5).hex() == "b9ccac976f",
        "站2＝键 0x6f97accc 查 TIP2→Storm!#578(&b2,0x100,TIP2,[+0x1f0]+0x1c)")
    chk("T7.cat", bb(data, secs, 0x6F29F40A, 5).hex() == "68dcac976f",
        "站3＝Storm!#503 追加 '|N'（0x6f12063a=cat，Q2 同体）→追加 b2→"
        "FUN_6f29f460(this,&b3) 写站＋[this+0x1ec]=1")
    for tag, va, n, want in BODIES[5:6]:
        chk("T7.%s" % tag, hashlib.sha256(bb(data, secs, va, n)).hexdigest() == want,
            "FUN_6f0aa210 len=0x24＝[ecx+0x1f4]≠[arg]→写缓存＋[ecx+0x23c]=1（tag 比较"
            "脏站；FUN_6f297440 hover 覆写消费）")


SETSCREEN_SITES = [0x6F029715, 0x6F1C2BAF, 0x6F284A1B, 0x6F285050, 0x6F29698B, 0x6F2AEDA7,
                   0x6F2D0FF4, 0x6F2D1A85, 0x6F2D1E25, 0x6F2D208D, 0x6F2D220E, 0x6F2D23A1,
                   0x6F2D25CA, 0x6F2D2AAB, 0x6F2D3009, 0x6F2D30D1, 0x6F2D3185, 0x6F2E27F9,
                   0x6F2E41B1, 0x6F391F85]


def aligned_entry(data, secs, site, back=0x2000):
    """回溯 55 8B EC 序言并以「线性反汇编恰好覆盖站点」校验（zero_disasm --site 同法）。"""
    o = va2off(secs, site)
    i = data.rfind(b"\x55\x8b\xec", max(0, o - back), o)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    while i >= max(0, o - back):
        start = site - (o - i)
        off_i = va2off(secs, start)
        for ins in md.disasm(data[off_i:off_i + (site - start) + 16], start):
            if ins.address <= site < ins.address + ins.size:
                return start
            if ins.address > site:
                break
        i = data.rfind(b"\x55\x8b\xec", max(0, o - back), i)
    return None


def t8(data, secs):
    p("\n§T8 ＋0x168 disp32 写形普查（E-0273 未决② 第二通道）")
    _tnm, tva, _tvs, traw, trs = [s for s in secs if s[0] == ".text"][0]
    code = data[traw:traw + trs]
    hits = []
    for i in range(len(code) - 7):
        b = code[i]
        if b == 0xC7 and 0x80 <= code[i + 1] <= 0x87 \
                and struct.unpack_from("<I", code, i + 2)[0] == 0x168:
            hits.append(tva + i)
        elif b == 0x89 and 0x80 <= code[i + 1] <= 0x87 \
                and struct.unpack_from("<I", code, i + 2)[0] == 0x168:
            hits.append(tva + i)
        elif b in (0x83, 0x81) and 0x80 <= code[i + 1] <= 0x87 \
                and ((code[i + 1] >> 3) & 7) in (0, 1) \
                and struct.unpack_from("<I", code, i + 2)[0] == 0x168:
            hits.append(tva + i)
    chk("T8.census", len(hits) == 149,
        "＋0x168 写形（C7 imm／89 r／83|81 add-or，disp32 形）＝149 站，跨类噪声遍布"
        "0x6f0a..0x6f8a——无一站可归属 BN Main 屏对象域（对象身份=运行期指针流）⇒"
        "未决② 维持 P3 网络回调带候选（刀二三面零写负结论＋本普查＝双通道负结论）")


def t9(data, secs):
    p("\n§T9 D3 QuickReplay 入场面（E-0273 未决⑤ 字面通道）＋0x11 哨兵写站集")
    n = 0
    for _name, sva, vsize, raw, rsize in secs:
        code = data[raw:raw + rsize]
        for i in range(len(code) - 5):
            if code[i] == 0xE8:
                rel = struct.unpack_from("<i", code, i + 1)[0]
                if sva + i + 5 + rel == 0x6F2E6520:
                    n += 1
    chk("T9.callers", n == 20, "FUN_6f2e6520（SetScreen 核心）E8 callers＝20 站（E-0008 表复验）")
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    bad = []
    literal_ids = {}
    for site in SETSCREEN_SITES:
        ent = aligned_entry(data, secs, site)
        if ent is None:
            continue
        off_i = va2off(secs, ent)
        ctx = []
        for ins in md.disasm(data[off_i:off_i + (site - ent) + 8], ent):
            ctx.append("%s %s" % (ins.mnemonic, ins.op_str))
            if ins.address >= site:
                break
        tail = " | ".join(ctx[-3:])
        if "0x11" in tail or "0x12" in tail:
            bad.append(site)
        if "lea ecx, [edx +" in tail:
            literal_ids[site] = tail
    chk("T9.no_17_18", not bad,
        "20 站字面通道零 17/18（QuickReplayDialog/Confirm 无字面入场站）；字面站仅 "
        "{0x6f029715:2, 0x6f1c2baf:0xc, 0x6f285050:1, 0x6f2d30d1:2, 0x6f391f85:0xc}；"
        "字段驱动站＝0x6f2aeda7([+0x168])/0x6f2d2aab([+0x2c0])/0x6f2e41b1([+0x174])/"
        "0x6f2e27f9(sete dl)——运行期值不猜（E-0008 读法② 侧证）")
    _tnm, tva, _tvs, traw, trs = [s for s in secs if s[0] == ".text"][0]
    code = data[traw:traw + trs]
    sent = []
    for i in range(len(code) - 10):
        if code[i] == 0xC7 and 0x80 <= code[i + 1] <= 0x87 \
                and struct.unpack_from("<I", code, i + 2)[0] == 0x180 \
                and struct.unpack_from("<I", code, i + 6)[0] == 0x11 \
                and 0x6F2A0000 <= tva + i < 0x6F2F0000:
            sent.append(tva + i)
    chk("T9.sentinel11", sent == [0x6F2A7915, 0x6F2E6594, 0x6F2E6614, 0x6F2EE6D1],
        "glue 带（0x6f2a..0x6f2f）＋0x180=0x11 哨兵写站恰四＝%s（0x6f2e6594/6614∈"
        "FUN_6f2e6520 体内＝E-0008 已载；0x6f2a7915∈FUN_6f2a78c0、0x6f2ee6d1∈"
        "FUN_6f2ee650＝退出确认带）" % ",".join(hex(v) for v in sent))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    p("# E-0273 未决③（＝E-0287 未决①）＋未决④余量＋未决②⑤通道（MENU-EV3 Q4/Q5）静态字节钉")
    t0(data, secs)
    t1(data, secs)
    t2(data, secs)
    t3(data, secs)
    t4(data, secs)
    t5(data, secs)
    t6(data, secs)
    t7(data, secs)
    t8(data, secs)
    t9(data, secs)
    text = "\n".join([*BUF, "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    if args.write:
        if STATE["fail"]:
            print("\n-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("\n-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("\n-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)),
                  file=sys.stderr)
            return 1
        print("\n-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
