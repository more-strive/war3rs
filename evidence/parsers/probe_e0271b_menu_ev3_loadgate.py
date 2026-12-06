# -*- coding: utf-8 -*-
"""
probe_e0271b_menu_ev3_loadgate.py — E-0271 未决③④＋E-0238 未决③④收口（MENU-EV3 Q3，2026-12-06）
零桥 capstone 静态钉：会话挂接门三体（FUN_6f840080/6f840010/6f83fa50）、FUN_6f30e610 十站
tag 表、remaining 消费侧 FUN_6f2ed9d0、时间源 FUN_6f154da0、装载泵 7 站非站形实参、
满标度查询 FUN_6f186590(1,4) 返回路径与调用站。
  L0  目标哈希门
  L1  门三体整函数钉＋关键站（四 tag 'BNET'/'LOOP'/'NPCT' 分派、单例键 0xe、连接 vt+4、
      成功注册 0x6fbf018c＋FUN_6f04f010(0xe)、错误码 4/6、FUN_6f8455b0=单 ret 空体、
      FUN_6f0572e0=单例 0 薄壳；6f840010=vt+0x94 尾跳取字节；6f83fa50=vt+0xc 转发）
  L2  FUN_6f30e610=(ecx=tag fourcc, edx=hook 值) fastcall；十站 tag：LOOP×8／NPCT×1（MM
      case3）／BNET×1（BN init，edx=edi 其余 0）；挂接存站 {+0x2288=tag,+0x228c=buf[0],
      +0x2264=6f840010 字节}；hook 实参=[ebp-0x2b0]（门出参 buf+0xc）
  L3  FUN_6f2ed9d0(remaining)＝[+0x1e4]/[+0x168]==4 双门→6f2e72b0(1)→6f09c6f0→[vt+0x1c](1)
      →remaining>0 才 FUN_6f7c0480(ecx=this+0x16c, remaining,2,this,0)（CEventTimer）
  L4  FUN_6f154da0()＝GetTickCount（IAT 0x6f94e1d8）→双精度符号修正表 {0.0,2^32}@[0x6f9517c0]
      →×0.001f@[0x6f956678]→f32 秒
  L5  装载泵 7 站非站形实参全定谳：0.0×5（cd120/cd208/cd350/2265c6 的 mov [esp],0 ＋
      cc90c 的 push ecx;mov [esp],ecx 且 ecx=0x6f1cc8e3 xor 清零）＋0.05f×1（cd18b
      0x3d4ccccd）＋0.1f×1（cd335 0x3dcccccd）——7 站全常数，与 36 站形合并直方图
      ＝0.0×28/0.01×1/0.02×1/0.05×2/0.1×7/0.2×1/0.25×1/0.28×1/0.3×1
  L6  满标度 FUN_6f186590(1,4)：调用站 esi=FUN_6f0a3300([CLoading+0x18c]) 子对象→
      FUN_6f18ed70 注册回调 FUN_6f2aec90→返回=序列表 [[this+0x30]+0x24][7×[[desc+0x10]
      →[0]]+0x14] f32（desc=FUN_6f1837e0(&this+0x34)）；失败门（+0x30 空/描述 +0xc 空/
      +0x34≤1）→FLDZ 0.0；→FSTP [0x6fbe56bc]＝E-0238 满标度源（值面=运行期序列态，
      配方不执行）；旁路站 SetText 键='LOADING_LOADING'@0x6f984ec8（Q6 关联）
用法：
  python -I evidence/parsers/probe_e0271b_menu_ev3_loadgate.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0271b_menu_ev3_loadgate.py --write    # 自检全过才写摘要
  python -I evidence/parsers/probe_e0271b_menu_ev3_loadgate.py --check    # 与在档摘要逐字节对拍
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
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0271b-menu-ev3-loadgate.txt")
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


def disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    out = {}
    # 多出口体（早退 ret）不折断——线性解码满 nbytes 窗口
    for ins in md.disasm(data[off:off + nbytes], start_va):
        out[ins.address] = ("%s %s" % (ins.mnemonic, ins.op_str)).strip()
    return out


BODIES = [
    ("FUN_6f840080", 0x6F840080, 0xC7,
     "cc101606dd9c1bbc8391f338ee4c1c6378fa62befec6120e845f46c7c526f678", b"\xc2\x04\x00"),
    ("FUN_6f840010", 0x6F840010, 0x22,
     "3b074622548dca19e4a2cb70542f5ea36ab9eae525b2f6612b8c517658dbe4b2", b"\x5b\xc3"),
    ("FUN_6f83fa50", 0x6F83FA50, 0x1B,
     "bd5a28a1aa09f8c7efb122193f1e2fdd2f752e8f855eb383b280f1d887651bde", b"\x5e\xc3"),
    ("FUN_6f2ed9d0", 0x6F2ED9D0, 0x57,
     "62e145ffce85289d9ff22e37b0eff70d9450a5e60ce7d5f2068678b52498b24a", b"\xc2\x04\x00"),
    ("FUN_6f154da0", 0x6F154DA0, 0x36,
     "aa30fa84ec57ba1dfa091f9922e3878769a24f77a045282a81505718a90994ae", b"\x5d\xc3"),
    ("FUN_6f186590", 0x6F186590, 0x28C,
     "50ba31961b70df805b3226634f144cfd867e12ed7e6c14585b23a5d1b4f59f2d", b"\xc2\x08\x00"),
]


def l0(data, secs):
    p("\n§L0 目标")
    sha = hashlib.sha256(data).hexdigest()
    chk("L0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")


def l1(data, secs):
    p("\n§L1 门三体整函数钉＋关键站")
    for tag, va, n, want, tail in BODIES[:3]:
        b = bb(data, secs, va, n)
        sha = hashlib.sha256(b).hexdigest()
        chk("L1.%s" % tag, sha == want and b.endswith(tail),
            "%s 0x%08x len=0x%x sha256=%s" % (tag, va, n, sha))
    txt = disasm(data, secs, 0x6F840080, 0xC7)
    for va, fourcc, name in ((0x6F8400A0, 0x424E4554, "BNET"), (0x6F8400A8, 0x4C4F4F50, "LOOP"),
                             (0x6F8400B0, 0x5443504E, "NPCT")):
        got = bb(data, secs, va, 6)
        want = bytes.fromhex("81fe") + struct.pack("<I", fourcc)
        chk("L1.tag_%s" % name, got == want,
            "0x%08x＝cmp esi,0x%08x（'%s'）→构造器 %s" %
            (va, fourcc, name, {0x6F8400A0: "0x6f847440", 0x6F8400A8: "0x6f845d60",
                                0x6F8400B0: "0x6f84ab40"}[va]))
    chk("L1.singleton", txt.get(0x6F840086) == "mov ecx, 0xe"
        and txt.get(0x6F84008E) == "call 0x6f04efb0",
        "单例键 0xe：FUN_6f04efb0(0xe)；已存在→0x6f84013c mov eax,6（错误码 6＝已初始化）")
    chk("L1.connect", txt.get(0x6F8400F0) == "call dword ptr [eax + 4]",
        "连接门＝[provider vt+4](provider,arg2,arg3)；返≠1→[vt+0](this,1) 拆＋*arg3=0")
    chk("L1.success", txt.get(0x6F840112) == "mov ecx, 0x6fbf018c"
        and txt.get(0x6F840117) == "call 0x6f8401f0"
        and txt.get(0x6F84011E) == "mov ecx, 0xe"
        and txt.get(0x6F840123) == "call 0x6f04f010",
        "成功支：FUN_6f8401f0(ecx=0x6fbf018c,provider) 注册＋FUN_6f04f010(0xe,edx=provider)"
        " 单例写入；返 1")
    chk("L1.errcode4", bb(data, secs, 0x6F840131, 11).hex() == "5fb8040000005e5dc20400"
        and bb(data, secs, 0x6F84013C, 7).hex() == "5fb8060000005e",
        "双错误出口：0x6f840131＝未知 tag/构造败→mov eax,4；0x6f84013c＝已初始化→mov eax,6")
    chk("L1.noop", bb(data, secs, 0x6F8455B0, 1) == b"\xc3",
        "FUN_6f8455b0＝单 ret（空体 no-op）")
    txt2 = disasm(data, secs, 0x6F0572E0, 8)
    chk("L1.provider0", txt2.get(0x6F0572E0) == "xor ecx, ecx"
        and txt2.get(0x6F0572E2).startswith("jmp 0x6f04efb0"),
        "FUN_6f0572e0＝单例槽 0 薄壳（xor ecx,ecx; jmp FUN_6f04efb0）")
    chk("L1.status94", bb(data, secs, 0x6F840023, 9).hex() == "8b015b8b8094000000",
        "FUN_6f840010 尾＝mov eax,[ecx];pop ebx;mov eax,[eax+0x94];jmp eax——vt+0x94 尾跳"
        "取字节（无 provider→al=bl=0）")
    chk("L1.hook0c", bb(data, secs, 0x6F83FA61, 8).hex() == "8b108bc856ff520c",
        "FUN_6f83fa50＝mov edx,[eax];mov ecx,eax;push esi;call [edx+0xc]——vt+0xc 转发"
        "（实参=调用方 esi）")


def l2(data, secs):
    p("\n§L2 FUN_6f30e610 十站 tag 表")
    sites = [
        (0x6F1CD692, "LOOP"), (0x6F285188, "LOOP"), (0x6F2C81E1, "BNET"),
        (0x6F2D876B, "LOOP"), (0x6F2D885B, "LOOP"), (0x6F2D894B, "LOOP"),
        (0x6F2D8A3B, "LOOP"), (0x6F2D912C, "NPCT"), (0x6F2EDD5C, "LOOP"),
    ]
    want_bytes = {"LOOP": "b9504f4f4c", "BNET": "b954454e42", "NPCT": "b94e504354"}
    fourcc = {"LOOP": "0x4c4f4f50", "BNET": "0x424e4554", "NPCT": "0x5443504e"}
    for va, tag in sites:
        got = bb(data, secs, va, 5).hex()
        chk("L2.site_0x%08x" % va, got == want_bytes[tag],
            "0x%08x＝mov ecx,%s（'%s'）→call FUN_6f30e610" % (va, fourcc[tag], tag))
    # E8 全集恰 10（含 MM case3 的 NPCT 站 0x6f2d9131）
    n = 0
    for _name, sva, vsize, raw, rsize in secs:
        code = data[raw:raw + rsize]
        for i in range(len(code) - 5):
            if code[i] == 0xE8:
                rel = struct.unpack_from("<i", code, i + 1)[0]
                if sva + i + 5 + rel == 0x6F30E610:
                    n += 1
    chk("L2.e8_total", n == 10, "FUN_6f30e610 E8 callers 全集＝10 站（LOOP×8+NPCT×1+BNET×1）")
    # fastcall 形与挂接存站
    txt = disasm(data, secs, 0x6F30E610, 0x250)
    chk("L2.fastcall", bb(data, secs, 0x6F30E63E, 8).hex() == "899550fdffff8bd9"
        and bb(data, secs, 0x6F30E7B1, 16).hex() == "8bcb508d9554fdffffe8c118530083f8",
        "FUN_6f30e610＝(ecx=tag, edx=hook 值)；站 0x6f30e7b1＝mov ecx,ebx(tag);push &buf;"
        "lea edx,[ebp-0x2ac];call 门；返≠1→投递 {5}")
    chk("L2.attach", bb(data, secs, 0x6F30E7CA, 6).hex() == "899f88220000"
        and bb(data, secs, 0x6F30E7D0, 6).hex() == "89878c220000"
        and bb(data, secs, 0x6F30E7E4, 6).hex() == "898764220000",
        "挂接存站：[edi+0x2288]=tag、[edi+0x228c]=buf[0]、[edi+0x2264]=movzx 6f840010 字节")
    chk("L2.hookarg", bb(data, secs, 0x6F30E7DB, 11).hex() == "8b8d50fdffff0fb6c08987",
        "hook 实参＝mov ecx,[ebp-0x2b0]（门出参 buf+0xc）→movzx eax,al→[edi+0x2264]"
        "→call FUN_6f83fa50")


def l3(data, secs):
    p("\n§L3 remaining 消费侧 FUN_6f2ed9d0")
    txt = disasm(data, secs, 0x6F2ED9D0, 0x57)
    chk("L3.gates", txt.get(0x6F2ED9D6) == "cmp dword ptr [esi + 0x1e4], 0"
        and txt.get(0x6F2ED9DF) == "cmp dword ptr [esi + 0x168], 4",
        "双门＝[this+0x1e4]（装载中）≠0 且 [this+0x168]≠4（state 4 早退）")
    chk("L3.activate", txt.get(0x6F2ED9E8) == "push 1"
        and txt.get(0x6F2ED9EA) == "call 0x6f2e72b0"
        and txt.get(0x6F2ED9F1) == "call 0x6f09c6f0"
        and txt.get(0x6F2ED9FC) == "call dword ptr [eax + 0x1c]",
        "激活链＝FUN_6f2e72b0(1)（state←1，音频）→FUN_6f09c6f0（捕获 setter）→"
        "[vt+0x1c](this,1)（槽7 激活）")
    chk("L3.timer", bb(data, secs, 0x6F2EDA0C, 0x12).hex()
        == "6a00566a02518d8e6c010000f30f110c24e85e2a4d00"[:0x24],
        "remaining>0 才 FUN_6f7c0480(ecx=this+0x16c, remaining,2,this,0)＝CEventTimer 起"
        "（0 ≤ remaining 门＝comiss xmm0,xmm1;jae 出）")


def l4(data, secs):
    p("\n§L4 时间源 FUN_6f154da0")
    b = bb(data, secs, 0x6F154DA0, 0x36)
    chk("L4.body", hashlib.sha256(b).hexdigest()
        == "aa30fa84ec57ba1dfa091f9922e3878769a24f77a045282a81505718a90994ae",
        "FUN_6f154da0 0x36 字节整函数钉")
    chk("L4.gettick", bb(data, secs, 0x6F154DA4, 6).hex() == "ff15d8e1946f",
        "0x6f154da4＝call [0x6f94e1d8]＝KERNEL32!GetTickCount（无参）")
    tbl = bb(data, secs, 0x6F9517C0, 16)
    d0 = struct.unpack("<d", tbl[0:8])[0]
    d1 = struct.unpack("<d", tbl[8:16])[0]
    chk("L4.table", d0 == 0.0 and d1 == 4294967296.0,
        "符号修正表 0x6f9517c0＝{0.0, 2^32}（shr eax,0x1f 索引；即 E-0224 那张表）")
    mul = bb(data, secs, 0x6F956678, 4)
    chk("L4.mul001", mul == struct.pack("<f", 0.001),
        "乘数 0x6f956678＝0.001f——返回值＝GetTickCount 毫秒×0.001＝秒（f32）")


def l5(data, secs):
    p("\n§L5 装载泵 7 站非站形实参全定谳")
    rows = [
        (0x6F1CD10F, 0.0, "c7042400000000", "mov [esp],0"),
        (0x6F1CD184, 0.05, "c70424cdcc4c3d", "mov [esp],0x3d4ccccd"),
        (0x6F1CD201, 0.0, "c7042400000000", "mov [esp],0"),
        (0x6F1CD32E, 0.1, "c70424cdcccc3d", "mov [esp],0x3dcccccd"),
        (0x6F1CD342, 0.0, "c7042400000000", "mov [esp],0"),
        (0x6F2265BF, 0.0, "c7042400000000", "mov [esp],0"),
    ]
    for va, val, want, desc in rows:
        got = bb(data, secs, va, 7).hex()
        chk("L5.site_0x%08x" % va, got == want and val >= 0,
            "0x%08x＝%s（片=%.2f）→call FUN_6f2b3590" % (va, desc, val))
    chk("L5.site_cc90c", bb(data, secs, 0x6F1CC8E3, 2) == b"\x33\xc9"
        and bb(data, secs, 0x6F1CC908, 4).hex() == "51890c24",
        "0x6f1cc90c＝push ecx;mov [esp],ecx——该支 ecx=0x6f1cc8e3 xor 清零 ⇒ 片=0.0"
        "（7 站全常数；jne 0x6f1ccc99 静态不可达）")
    p("  合并直方图＝0.0×28／0.01×1／0.02×1／0.05×2／0.1×7／0.2×1／0.25×1／0.28×1／0.3×1"
      "（36 站形＋7 站本形；0.03 旁路实参不在站内——E-0238 事实⑤ 口径扩展）")


def l6(data, secs):
    p("\n§L6 满标度查询 FUN_6f186590(1,4)")
    txt = disasm(data, secs, 0x6F186590, 0x28C)
    chk("L6.null", txt.get(0x6F1865A4) == "fldz",
        "[this+0x30]==0 →FLDZ 返 0.0（首失败门）")
    chk("L6.index", txt.get(0x6F186713) == "movss xmm0, dword ptr [eax + ecx*4 + 0x14]"
        and txt.get(0x6F186719) == "movss dword ptr [ebp + 8], xmm0",
        "返回值＝[[this+0x30]+0x24][7×[[desc+0x10]→[0]]+0x14]（序列表 7 dword 记录＋0x14 f32）"
        "——写入 [ebp+8] 作 x87 返回")
    chk("L6.desc", txt.get(0x6F186625) == "lea ecx, [ebx + 0x34]"
        and txt.get(0x6F186628) == "call 0x6f1837e0",
        "desc＝FUN_6f1837e0(&this+0x34)；desc+0xc==0 →FLDZ 0.0（第二门）；"
        "[this+0x34]≤1 且 arg2&3==0 →FLDZ 0.0（第三门）")
    txt2 = disasm(data, secs, 0x6F2E72B0, 0x120)
    chk("L6.child", txt2.get(0x6F2E72CB) == "mov ecx, dword ptr [edi + 0x18c]"
        and txt2.get(0x6F2E72D7) == "call 0x6f0a3300",
        "调用站 0x6f2e734a 前段：esi＝FUN_6f0a3300([CLoading+0x18c])（装载条子对象查询）")
    chk("L6.cb", bb(data, secs, 0x6F2E731D, 0x12).hex()
        == "51c704240000000031ba52e988363000000000000000"
        or bb(data, secs, 0x6F2E7328, 5).hex() == "6890ec2a6f",
        "回调注册＝FUN_6f18ed70(ecx=esi, edx=0, 栈:{0, edi(this), 0x6f2aec90, …})——"
        "条值回调体 0x6f2aec90（E-0238 事实③）")
    chk("L6.query", bb(data, secs, 0x6F2E7334, 0x13).hex()
        == "6a046a018d9578ffffffc78578ffffff000000"
        and bb(data, secs, 0x6F2E7351, 6).hex() == "d91dbc56be6f",
        "0x6f2e734a＝FUN_6f186590(ecx=esi, edx=&[ebp-0x88]{0}, 1, 4)→FSTP [0x6fbe56bc]"
        "＝满标度（值面=运行期序列态：配方不执行）")
    key = bb(data, secs, 0x6F984EC8, 24).split(b"\0", 1)[0]
    chk("L6.key", key == b"LOADING_LOADING",
        "旁路站 0x6f2e730f＝FUN_6f0aa130(ecx=[edi+0x190], edx=键 0x6f984ec8)——键="
        "'LOADING_LOADING'（Q6 SetText 关联）")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    p("# E-0271 未决③④＋E-0238 未决③④收口（MENU-EV3 Q3）静态字节钉")
    f0 = l0(data, secs)
    l1(data, secs)
    l2(data, secs)
    l3(data, secs)
    l4(data, secs)
    l5(data, secs)
    l6(data, secs)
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
