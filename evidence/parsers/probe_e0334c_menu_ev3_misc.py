# -*- coding: utf-8 -*-
"""
probe_e0334c_menu_ev3_misc.py — E-0334 文末小件四项（MENU-EV3 Q6，2026-12-06）
零桥 capstone 静态钉：
  X1  CTextFrame::SetText（FUN_6f0aa130）整函数钉＋写面枚举＝{+0x1e8,+0x1e4,+0x22c,
      +0x230,+0x224,+0x1ec,+0x23c}，体内零 +0x254——+0x254 唯一写站＝CTextFrame ctor
      FUN_6f0ae290 @0x6f0ae404（mov [esi+0x254],eax；eax=FUN_6f0a9560(ecx,0) 子帧构造
      返回；vt 0x6f95bcbc）＝构造期子帧槽旁路（+0x250/+0x254/+0x258 三子帧槽，
      E-0273 刀二已名 +0x258=光标帧）
  X2  LISTBOXITEM apply[15]（FUN_6f093ef0）+0x244 支定义侧色块＝门 def+0x21c bit1→
      四浮点通道 def+0x20c/+0x210/+0x214/+0x218 ×255.0f（0x6f956ab0）→movzx byte 钳
      →shl 8 累或打包→[item+0x244]；+0x240 支＝门 bit0→def+0x1fc..+0x208（已录面
      复钉）；两支尾各 call [vt+0x108] 脏站
  X3  apply 表唯一性与分派器：FUN_6f093ef0/FUN_6f0947a0 全文件各恰 1 次 dword 出现
      （表 0x6f95a4a0，idx15/23 同表）；分派器 FUN_6f095a50＝索引 [this+0x2c]→
      mov eax,[eax*4+0x6f95a4a0]（站 0x6f095a63；idx=FDF 解析域运行期值——+0x2c 无
      imm 写站，apply[23] 帧型定名止于同表同分派器）；apply[23]（FUN_6f0947a0）体＝
      基 apply idx2（FUN_6f092c50）＋[this+0x1a8]/[+0x1ac] 两子对象 FUN_6f095a50
      透传＋[this+0x1b8] bit0/bit2 门→[arg+0x214]=[this+0x1b0]／[arg+0x20c]=
      [this+0x1b4]＋FUN_6f0b4df0（写 def 色通道两格＝apply[15] 打包源）
  X4  FUN_6f0e2ac0（0x49）＝FUN_6f7c1980() 管理器门→键选择 cmov（arg==0→0xa8、
      ≠0→0xaa）→FUN_6f7c2350(this,键) 存在即 0→FUN_6f7c3a10([this+0x54],0)≠0
      布尔返回（neg/sbb/inc 形）——谓词体非换算算术体
用法：
  python -I evidence/parsers/probe_e0334c_menu_ev3_misc.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0334c_menu_ev3_misc.py --write    # 自检全过才写摘要
  python -I evidence/parsers/probe_e0334c_menu_ev3_misc.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0334c-menu-ev3-misc.txt")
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


def fstruct(data, secs, va):
    return struct.unpack("<f", bb(data, secs, va, 4))[0]


def x0(data, secs):
    p("\n§X0 目标")
    chk("X0.sha", hashlib.sha256(data).hexdigest() == EXPECTED_GAME_SHA256,
        "Game.dll sha256 与在档一致")


def x1(data, secs):
    p("\n§X1 SetText 写面＋+0x254 旁路站")
    b = bb(data, secs, 0x6F0AA130, 0xDE)
    chk("X1.body", hashlib.sha256(b).hexdigest()
        == "e64e3f2294ea772f7bb9f6a0bf1392ef370488ba3136a4769c8123b0110f7005",
        "FUN_6f0aa130 0x6f0aa130 len=0xde sha256=%s（尾 ret 4）"
        % hashlib.sha256(b).hexdigest())
    chk("X1.no254", b"\x54\x02\x00\x00" not in b,
        "SetText 体内零 +0x254 操作数（54 02 00 00 序列不在场）——写面＝"
        "{+0x1e8,+0x1e4,+0x22c,+0x230,+0x224,+0x1ec,+0x23c}＋尾 FUN_6f0bd630(+0xb4 域)")
    chk("X1.tail", bb(data, secs, 0x6F0AA1AC, 15).hex()
        == "c7862c02000001000000c786300200",
        "旗站 0x6f0aa1ac＝[+0x22c]=1、[+0x230]=1、[+0x224]=1、[+0x23c]=1（0x6f0aa1fe）")
    chk("X1.bypass", bb(data, secs, 0x6F0AE404, 6).hex() == "898654020000",
        "旁路站 0x6f0ae404＝mov [esi+0x254],eax（eax=FUN_6f0a9560(ecx,0) 子帧）"
        "——宿主=CTextFrame ctor FUN_6f0ae290（[esi]=vt 0x6f95bcbc）")
    chk("X1.vt", bb(data, secs, 0x6F0AE2CF, 6).hex() == "c706bcbc956f",
        "ctor 0x6f0ae2cf＝mov [esi],0x6f95bcbc（CTextFrame vtable 钉）")
    chk("X1.siblings", bb(data, secs, 0x6F0AE3F9, 6).hex() == "898650020000"
        and bb(data, secs, 0x6F0AE43F, 6).hex() == "898658020000",
        "三子帧槽＝+0x250（0x6f0ae3f9）、+0x254（0x6f0ae404）、+0x258（0x6f0ae43f）"
        "——E-0273 刀二已名 +0x258=光标帧")


def x2(data, secs):
    p("\n§X2 apply[15] +0x244 支定义侧色块")
    b = bb(data, secs, 0x6F093EF0, 0x115)
    chk("X2.body", hashlib.sha256(b).hexdigest()
        == "436e6d94e3487cec18aaac50244944c4f77b40298621e3918d9815fe4aedf567",
        "FUN_6f093ef0 len=0x115（基 apply=FUN_6f092fd0；尾 ret 0xc）")
    chk("X2.scale", fstruct(data, secs, 0x6F956AB0) == 255.0,
        "打包乘数 0x6f956ab0＝255.0f")
    chk("X2.gate240", bb(data, secs, 0x6F093F07, 7).hex() == "f6861c02000001",
        "+0x240 支门＝test byte [esi+0x21c],1（bit0）→def+0x1fc..+0x208（已录面）")
    chk("X2.gate244", bb(data, secs, 0x6F093F8B, 7).hex() == "f6861c02000002",
        "+0x244 支门＝test byte [esi+0x21c],2（bit1）")
    chk("X2.chan244", bb(data, secs, 0x6F093F94, 8).hex() == "f30f10860c020000"
        and bb(data, secs, 0x6F093FA4, 8).hex() == "f30f108610020000"
        and bb(data, secs, 0x6F093FBA, 8).hex() == "f30f108614020000"
        and bb(data, secs, 0x6F093FD2, 8).hex() == "f30f108618020000",
        "+0x244 支四通道＝def+0x20c/+0x210/+0x214/+0x218（×255.0f→cvttss2si→movzx "
        "byte 钳→shl 8 累或）→0x6f093ff1 mov [edi+0x244],eax")
    chk("X2.dirty", bb(data, secs, 0x6F093F7B, 8).hex() == "8b07ff9008010000"
        and bb(data, secs, 0x6F093FF7, 8).hex() == "8b07ff9008010000",
        "两支尾＝call [vt+0x108] 脏站（0x6f093f7d/0x6f093ff9）")


def x3(data, secs):
    p("\n§X3 apply 表唯一性＋分派器＋apply[23]")
    for target, want_idx in ((0x6F093EF0, 15), (0x6F0947A0, 23)):
        needle = struct.pack("<I", target)
        cnt = data.count(needle)
        i = data.find(needle)
        chk("X3.solo_%x" % target, cnt == 1,
            "0x%08x 全文件恰 1 次 dword（表内 idx=%d）" % (target, want_idx))
    chk("X3.dispatch", bb(data, secs, 0x6F095A5C, 4).hex() == "837e3800",
        "分派器 FUN_6f095a50 门＝[this+0x38]==0")
    chk("X3.idxtbl", bb(data, secs, 0x6F095A60, 3).hex() == "8b462c"
        and bb(data, secs, 0x6F095A63, 7).hex() == "8b0485a0a4956f",
        "站 0x6f095a60＝mov eax,[esi+0x2c]→0x6f095a63＝mov eax,[eax*4+0x6f95a4a0]"
        "——apply 索引=FDF 解析域运行期值（+0x2c 无 imm 写站），帧型定名止于同表同分派器")
    b = bb(data, secs, 0x6F0947A0, 0x97)
    chk("X3.a23", hashlib.sha256(b).hexdigest()
        == "0efc328fd8510eaca0a6cec9c1c71f9af1ed3751b22fb97b5ab198e0ff3d9bfb",
        "apply[23] FUN_6f0947a0 len=0x97")
    chk("X3.a23_base", bb(data, secs, 0x6F0947BD, 5).hex() == "e88e6cffff"
        or bb(data, secs, 0x6F0947BD, 1) == b"\xe8",
        "基 apply＝FUN_6f092c50（同表 idx2）；[this+0x1a8]/[+0x1ac] 门→FUN_6f095a50"
        " 透传（[def+0x204]/[def+0x208] 载荷）")
    chk("X3.a23_writes", bb(data, secs, 0x6F094809, 6).hex() == "898614020000"
        and bb(data, secs, 0x6F094825, 6).hex() == "89860c020000",
        "两写站＝[arg+0x214]=[this+0x1b0]（门 +0x1b8 bit1）/ [arg+0x20c]=[this+0x1b4]"
        "（门 bit2）＋FUN_6f0b4df0 各一——写 def 色通道两格＝apply[15] 打包源")


def x4(data, secs):
    p("\n§X4 FUN_6f0e2ac0 谓词体")
    b = bb(data, secs, 0x6F0E2AC0, 0x49)
    chk("X4.body", hashlib.sha256(b).hexdigest()
        == "0302933c6ae91eac9441ff2d2662a3fc885da6555f9cccd1df7cde0679e135fc",
        "FUN_6f0e2ac0 len=0x49")
    chk("X4.mgr", bb(data, secs, 0x6F0E2AC6, 1) == b"\xe8",
        "管理器门＝FUN_6f7c1980()==0→返 0")
    chk("X4.keysel", bb(data, secs, 0x6F0E2AD8, 11).hex() == "837d0800b9aa000000b8a8"
        and bb(data, secs, 0x6F0E2AE1, 5).hex() == "b8a8000000",
        "键选择＝cmp [ebp+8],0；mov ecx,0xaa；mov eax,0xa8；cmovne eax,ecx"
        "（arg≠0→0xaa、arg==0→0xa8）")
    chk("X4.exist", bb(data, secs, 0x6F0E2AEC, 1) == b"\xe8",
        "FUN_6f7c2350(this,键)≠0→返 0（键已在场即假）")
    chk("X4.pred", bb(data, secs, 0x6F0E2AF5, 6).hex() == "8b4e5433d2e8",
        "尾＝FUN_6f7c3a10(ecx=[this+0x54], edx=0)→neg/sbb/inc 布尔返回（≠0⇒1）"
        "——谓词体，非换算算术体")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    p("# E-0334 文末小件四项（MENU-EV3 Q6）静态字节钉")
    x0(data, secs)
    x1(data, secs)
    x2(data, secs)
    x3(data, secs)
    x4(data, secs)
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
