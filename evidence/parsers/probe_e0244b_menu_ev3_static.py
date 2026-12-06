# -*- coding: utf-8 -*-
"""
probe_e0244b_menu_ev3_static.py — E-0244 事实③ 勘误裁决（MENU-EV3 Q1）静态字节钉（2026-12-06）
零桥 capstone 直读盘面 Game.dll，钉「鼠标族投递目标三级优先序」全部六个链位体的整函数字节与
链形指令序列；裁定 E-0244 事实③ 原文「80→8c→90」是否成立。
  S0  目标哈希门＋FUN_6f09b490 分派骨架（cmp 0x400500c8 族/c9..cd 跳表 0x6f09b790 五项/六个臂壳）
  S1  六体整函数 sha256 钉＋四 helper 同构证明（bc80/bbd0/bd40 除 call imm8 单字节外全等；
      bc10 链核与 bc80 链核 20 字节全等）
  S2  四 helper 全指令表逐体断言：80 直取（test/jne）→默认 8c＋cmovne 90 覆盖→全零不派发
  S3  c9 体 FUN_6f09bcc0 双链（主链含 90 项；副链仅 80 vs 8c）＋[9d90]=0 清站＋[事件+0x18]==0 门
  S4  c8 体 FUN_6f09bb60 守卫＋接管激活支（90==0∧新按≠0∧8c≠0→[8c vt+0x1c](1)）＋尾部同链形
  S5  三全局操作数字节 .text 出现计数（8b0d809dbb6f 族）
裁定（字节事实，语义判读归 emu 探针＋登记档）：六体条件装载链生效序一律
DAT_6fbb9d80（捕获）＞DAT_6fbb9d90（活动控件）＞DAT_6fbb9d8c（接管者）；「五臂同构」第五体＝
FUN_6f09bcc0（c9 主派 helper——E-0244 事实③枚举漏 c9 臂；跳表五项 c9..cd 恰对应五 helper，
另有 c8 体 FUN_6f09bb60 共六链位）；E-0244 事实③「80→8c→90」＝嵌套 if 误读成立勘误。
用法：
  python -I evidence/parsers/probe_e0244b_menu_ev3_static.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0244b_menu_ev3_static.py --write    # 自检全过才写摘要，有败即拒写
  python -I evidence/parsers/probe_e0244b_menu_ev3_static.py --check    # 与在档摘要逐字节对拍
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
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0244b-menu-ev3-static.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


# ---------- PE 读取原语（零桥；VA→文件偏移按节表） ----------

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


def disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    out = []
    for ins in md.disasm(data[off:off + nbytes], start_va):
        out.append((ins.address, ins.size, ins.bytes.hex(),
                    "%s %s" % (ins.mnemonic, ins.op_str)))
        if ins.mnemonic == "ret":
            break
    return out


def body_bytes(data, secs, va, n):
    return data[va2off(secs, va):va2off(secs, va) + n]


# ---------- 钉值表 ----------

# (标签, 入口, 全长, vt slot, 整函数 sha256)
BODIES = [
    ("FUN_6f09bb60_c8", 0x6F09BB60, 0x63, 0x38,
     "a0598fc2e84596f87e9f79aa8ae01295862662772638e36cc5637770573d26e9"),
    ("FUN_6f09bcc0_c9", 0x6F09BCC0, 0x76, 0x3C,
     "92f3c668b3ccea38c373c47edb2bbbb4b5c3578558a42e8b378b214a6d03eb14"),
    ("FUN_6f09bc10_ca", 0x6F09BC10, 0x6D, 0x40,
     "228086ea3e41b4fbbde1962ac30f7b3221c6e65c1a45910a31f8f29c442ba7ac"),
    ("FUN_6f09bc80_cb", 0x6F09BC80, 0x32, 0x44,
     "bf829ab608a08a06d8404f53adb84118011f963b742d015c4b4ff04538c4be49"),
    ("FUN_6f09bbd0_cc", 0x6F09BBD0, 0x32, 0x48,
     "979a8a9cc8403e7f0b66ad7fcb90433f1640c4aac935133aabd3cb26f39ced2b"),
    ("FUN_6f09bd40_cd", 0x6F09BD40, 0x32, 0x4C,
     "6321b2c430645261c0bc9d51bd3d88369c51a05ce24c6018ab108aab0f714d40"),
]
# 条件装载链核 20 字节：test ecx,ecx; jne; mov eax,[0x6fbb9d90]; test eax,eax;
# mov ecx,[0x6fbb9d8c]; cmovne ecx,eax —— 生效序 80＞90＞8c 的字节承载
CHAIN_CORE = bytes.fromhex("85c97514a1909dbb6f85c08b0d8c9dbb6f0f45c8")
G_CAP = bytes.fromhex("8b0d809dbb6f")     # mov ecx,[0x6fbb9d80]
G_TAKE = bytes.fromhex("8b0d8c9dbb6f")    # mov ecx,[0x6fbb9d8c]
G_ACT_A1 = bytes.fromhex("a1909dbb6f")    # mov eax,[0x6fbb9d90]
CLEAR_ACT = bytes.fromhex("c705909dbb6f00000000")  # mov dword [0x6fbb9d90],0


def f0(data, secs):
    p("\n§S0 目标与分派骨架")
    sha = hashlib.sha256(data).hexdigest()
    chk("S0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    txt = {a: t for a, _sz, _hx, t in disasm(data, secs, 0x6F09B49D, 12)}
    chk("S0.cmp_c8", txt.get(0x6F09B4A0) == "cmp eax, 0x400500c8",
        "0x6f09b4a0 cmp eax,0x400500c8（c8 族门槛）")
    got = body_bytes(data, secs, 0x6F09B530, 14).hex()
    chk("S0.dispatch_bytes", got == "2dc900054083f8040f87de000000",
        "0x6f09b530 sub eax,0x400500c9;cmp eax,4;ja→0x6f09b61c（got %s）" % got)
    got = body_bytes(data, secs, 0x6F09B53E, 7).hex()
    chk("S0.jmp_jt", got == "ff248590b7096f",
        "0x6f09b53e jmp dword [eax*4+0x6f09b790]（got %s）" % got)
    jt = list(struct.unpack("<5I", body_bytes(data, secs, 0x6F09B790, 20)))
    chk("S0.jt5", jt == [0x6F09B545, 0x6F09B565, 0x6F09B59C, 0x6F09B5B8, 0x6F09B5D4],
        "跳表 0x6f09b790 五项＝c9/cA/cB/cC/cD→0x6f09b545/565/59c/5b8/5d4（got %s）" %
        ",".join("%08x" % v for v in jt))
    # 五个臂壳字节（c9/cb/cc/cd 带 &2 离场门 test byte [0x6fb662e8],2；ca 无门直入镜像）
    for tag, va, n, gate in (("c9", 0x6F09B545, 29, True), ("cA", 0x6F09B565, 52, False),
                             ("cB", 0x6F09B59C, 25, True), ("cC", 0x6F09B5B8, 25, True),
                             ("cD", 0x6F09B5D4, 25, True)):
        has_gate = body_bytes(data, secs, va, n).startswith(bytes.fromhex("f605e862b66f02"))
        chk("S0.arm_%s_gate" % tag, has_gate == gate,
            "%s 臂壳 0x%08x %s&2 离场门（test byte [0x6fb662e8],2）" %
            (tag, va, "带" if has_gate else "无"))
    txt2 = {a: t for a, _sz, _hx, t in disasm(data, secs, 0x6F09B4FF, 29)}
    chk("S0.arm_c8", txt2.get(0x6F09B4FF) == "test byte ptr [0x6fb662e8], 2"
        and any("0x6f09bb60" in t for t in txt2.values()),
        "0x6f09b4ff c8 臂壳：test byte [0x6fb662e8],2→call FUN_6f09bb60")


def f1(data, secs):
    p("\n§S1 六体整函数 sha256 钉＋同构证明")
    dig = {}
    for tag, va, n, slot, want in BODIES:
        b = body_bytes(data, secs, va, n)
        dig[tag] = b
        sha = hashlib.sha256(b).hexdigest()
        tail_ok = b[-4:] == bytes.fromhex("5dc20400")  # pop 调用方保存寄存器位＋ret 4
        chk("S1.%s" % tag, sha == want and tail_ok,
            "%s 0x%08x len=%d sha256=%s（尾 pop ebp/esi＋ret 4；slot=vt+0x%x）" %
            (tag, va, n, sha, slot))
    # bc80/bbd0/bd40 逐字同构：仅 call [eax+imm8] imm8 一字节异（偏移 0x28＝0x44/0x48/0x4c）
    tri = [dig["FUN_6f09bc80_cb"], dig["FUN_6f09bbd0_cc"], dig["FUN_6f09bd40_cd"]]
    same = all(x[:0x28] == tri[0][:0x28] and x[0x29:] == tri[0][0x29:] for x in tri)
    imms = [x[0x28] for x in tri]
    chk("S1.iso3", same and imms == [0x44, 0x48, 0x4C],
        "bc80/bbd0/bd40 除偏移 0x28 一字节（call [eax+imm8]=%s）外逐字节全等＝逐字同构" %
        "/".join("0x%02x" % v for v in imms))
    # bc10 链核与 bc80 链核 20 字节全等（镜像前缀之后；条件装载链同一承载）
    ca, cb = dig["FUN_6f09bc10_ca"], dig["FUN_6f09bc80_cb"]
    chk("S1.iso_ca_chain", ca[0x46:0x5A] == CHAIN_CORE and cb[0x09:0x1D] == CHAIN_CORE,
        "bc10 链核[0x46..0x59]＝bc80 链核[0x09..0x1c]＝20 字节 CHAIN_CORE（80 test/jne 直取→"
        "默认 8c＋cmovne 90 覆盖）；下游 push edx vs push [ebp+8]、slot 0x40 vs 0x44 两形异")


def f2(data, secs):
    p("\n§S2 四 helper 全指令表逐体断言")
    base_tail = ["mov eax, 1", "pop ebp", "ret 4"]
    for tag, va, n, slot, _sha in BODIES:
        if tag in ("FUN_6f09bb60_c8", "FUN_6f09bcc0_c9"):
            continue  # S3/S4 专段
        txts = [t for _a, _sz, _hx, t in disasm(data, secs, va, n)]
        if tag == "FUN_6f09bc80_cb":
            want = (["push ebp", "mov ebp, esp"]
                    + ["mov ecx, dword ptr [0x6fbb9d80]", "test ecx, ecx"]
                    + ["jne 0x%x" % (va + 0x21)]
                    + ["mov eax, dword ptr [0x6fbb9d90]", "test eax, eax",
                       "mov ecx, dword ptr [0x6fbb9d8c]", "cmovne ecx, eax",
                       "test ecx, ecx", "je 0x%x" % (va + 0x29),
                       "mov eax, dword ptr [ecx]", "push dword ptr [ebp + 8]",
                       "call dword ptr [eax + 0x%x]" % slot] + base_tail)
            chk("S2.%s" % tag, txts == want,
                "%s＝序言→80 test/jne 直取→默认 8c＋cmovne 90 覆盖→全零 je 跳过→"
                "push [ebp+8]→call [eax+0x%x]→mov eax,1（恰一站派发）" % (tag, slot))
        elif tag == "FUN_6f09bbd0_cc":
            want = (["push ebp", "mov ebp, esp"]
                    + ["mov ecx, dword ptr [0x6fbb9d80]", "test ecx, ecx",
                       "jne 0x%x" % (va + 0x21),
                       "mov eax, dword ptr [0x6fbb9d90]", "test eax, eax",
                       "mov ecx, dword ptr [0x6fbb9d8c]", "cmovne ecx, eax",
                       "test ecx, ecx", "je 0x%x" % (va + 0x29),
                       "mov eax, dword ptr [ecx]", "push dword ptr [ebp + 8]",
                       "call dword ptr [eax + 0x%x]" % slot] + base_tail)
            chk("S2.%s" % tag, txts == want,
                "%s 与 bc80 逐字同构（仅 slot=0x%x）" % (tag, slot))
        elif tag == "FUN_6f09bd40_cd":
            want = (["push ebp", "mov ebp, esp"]
                    + ["mov ecx, dword ptr [0x6fbb9d80]", "test ecx, ecx",
                       "jne 0x%x" % (va + 0x21),
                       "mov eax, dword ptr [0x6fbb9d90]", "test eax, eax",
                       "mov ecx, dword ptr [0x6fbb9d8c]", "cmovne ecx, eax",
                       "test ecx, ecx", "je 0x%x" % (va + 0x29),
                       "mov eax, dword ptr [ecx]", "push dword ptr [ebp + 8]",
                       "call dword ptr [eax + 0x%x]" % slot] + base_tail)
            chk("S2.%s" % tag, txts == want,
                "%s 与 bc80 逐字同构（仅 slot=0x%x）" % (tag, slot))
        else:  # ca：序言→80 提前装载→事件镜像 12 站→test/jne→默认 8c＋cmovne 90→push edx
            want_head = ["push ebp", "mov ebp, esp", "mov edx, dword ptr [ebp + 8]",
                         "mov ecx, dword ptr [0x6fbb9d80]"]
            want_mid = ["mov eax, dword ptr [0x6fbb9d90]", "test eax, eax",
                        "mov ecx, dword ptr [0x6fbb9d8c]", "cmovne ecx, eax",
                        "test ecx, ecx", "je 0x%x" % (0x6F09BC74),
                        "mov eax, dword ptr [ecx]", "push edx",
                        "call dword ptr [eax + 0x%x]" % slot] + base_tail
            mirror = [t for t in txts if "0x6fb663" in t]
            ok = (txts[:4] == want_head and txts[16:18] == ["test ecx, ecx", "jne 0x%x" % 0x6F09BC6E]
                  and txts[18:] == want_mid and len(mirror) == 6
                  and all(("movdqu" in t) or t.startswith("mov ") for t in txts[4:16]))
            chk("S2.%s" % tag, ok,
                "%s＝序言→mov ecx,[9d80] 提前装载→事件镜像 12 站（0x6fb6630c..0x6fb66338，"
                "13 dword）→test/jne→默认 8c＋cmovne 90 覆盖→全零 je→push edx→"
                "call [eax+0x%x]→mov eax,1" % (tag, slot))


def f3(data, secs):
    p("\n§S3 c9 体 FUN_6f09bcc0（双链＋清站＋事件门）")
    b = body_bytes(data, secs, 0x6F09BCC0, 0x76)
    chk("S3.chain1", b[0x03:0x1E] == bytes.fromhex(
        "8b0d809dbb6f8b15909dbb6f85c9750b8b0d8c9dbb6f85d20f45ca"),
        "链1 0x6f09bcc3＝80(test/jne 直取)→默认 8c＋cmovne 90（90 先取入 edx 变体）")
    chk("S3.primary", b[0x26:0x2C] == bytes.fromhex("8b0156ff503c"),
        "主派 0x6f09bce6＝mov eax,[ecx];push esi;call [eax+0x3c]（slot15）")
    chk("S3.gate", b[0x36:0x3C] == bytes.fromhex("837e18007530"),
        "副派门 0x6f09bcf6＝cmp [esi+0x18],0; jne 尾（[事件+0x18]==0 才走副派）")
    chk("S3.sec94", b[0x3C:0x46] == bytes.fromhex("8b028bcaff9094000000"),
        "副派1 0x6f09bcfc＝mov eax,[edx](=9d90 活控件);mov ecx,edx;call [eax+0x94]"
        "（零栈参·ecx=this）")
    chk("S3.chain2", b[0x46:0x56] == bytes.fromhex("a1809dbb6f85c08b0d8c9dbb6f0f45c8"),
        "链2 0x6f09bd06＝80(test)→默认 8c＋cmovne 80——无 90 项（80 else 8c 两序）")
    chk("S3.clear", b[0x56:0x60] == CLEAR_ACT,
        "0x6f09bd16＝mov dword [0x6fbb9d90],0（清活控件站，副派路径恒执行）")
    chk("S3.sec98", b[0x60:0x6C] == bytes.fromhex("85c974088b01ff9098000000"),
        "副派2 0x6f09bd20＝test ecx,ecx;je;mov eax,[ecx];call [eax+0x98]"
        "（零栈参；胜者=链2 值＝80 else 8c）")


def f4(data, secs):
    p("\n§S4 c8 体 FUN_6f09bb60（守卫＋接管激活支＋尾部同链）")
    b = body_bytes(data, secs, 0x6F09BB60, 0x63)
    chk("S4.guard", b[0x07:0x13] == bytes.fromhex("8b46148b4e18f7d085c17546"),
        "守卫 0x6f09bb67＝mov eax,[esi+0x14];mov ecx,[esi+0x18];not eax;"
        "test ecx,eax;jne 尾——派发条件＝[+0x18] & ~[+0x14]==0（新按⊆已按；越出新按即离场不派）")
    chk("S4.act_gate", b[0x13:0x2A] == bytes.fromhex(
        "a1909dbb6f85c0751c85c974188b158c9dbb6f85d27414"),
        "激活门 0x6f09bb73＝[9d90]==0 ∧ [esi+0x18]≠0 ∧ [9d8c]≠0 三连门")
    chk("S4.act_call", b[0x2A:0x33] == bytes.fromhex("8b028bca6a01ff501c"),
        "激活站 0x6f09bb8a＝mov eax,[edx];mov ecx,edx;push 1;call [eax+0x1c]（接管者槽7(1)）")
    chk("S4.reload", b[0x33:0x38] == G_ACT_A1,
        "0x6f09bb93＝mov eax,[0x6fbb9d90]（激活后重取活控件）")
    chk("S4.chain", b[0x38:0x59] == bytes.fromhex(
        "8b158c9dbb6f8b0d809dbb6f85c9750b85c08bca0f45c885c974068b0156ff5038"),
        "尾链 0x6f09bb98＝edx=8c→ecx=80(test/jne 直取)→否则 8c 默认＋cmovne 90 覆盖→"
        "全零 je→mov eax,[ecx];push esi;call [eax+0x38]（slot14）——与四 helper 同构")


def f5(data, secs):
    p("\n§S5 三全局操作数字节 .text 出现计数")
    text = data[va2off(secs, 0x6F001000):va2off(secs, 0x6F001000) + 0x2A0000]
    for hx, tag, lo in ((G_CAP.hex(), "mov ecx,[0x6fbb9d80]", 5),
                        (G_TAKE.hex(), "mov ecx,[0x6fbb9d8c]", 5),
                        (G_ACT_A1.hex(), "mov eax,[0x6fbb9d90]", 5),
                        (CLEAR_ACT.hex(), "mov dword [0x6fbb9d90],0", 1)):
        cnt = text.count(bytes.fromhex(hx))
        chk("S5.%s" % tag, cnt >= lo, "操作数字节 %s 在 .text 前 2.6MB 出现 %d 次（≥%d）"
            % (hx, cnt, lo))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    p("# E-0244 事实③ 勘误裁决（MENU-EV3 Q1）静态字节钉")
    p("# 零桥 capstone 直读盘面 Game.dll；整函数 sha256＋链形指令逐体断言")
    f0(data, secs)
    f1(data, secs)
    f2(data, secs)
    f3(data, secs)
    f4(data, secs)
    f5(data, secs)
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
