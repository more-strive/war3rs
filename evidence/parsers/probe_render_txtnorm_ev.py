# -*- coding: utf-8 -*-
"""RENDER-TXTNORM-EV 探针（render worldrender 线·R187 沿留①＋③）：FUN_6f7023a0 own-body 全形
（'<' 属性解析体·文本规范器 FUN_6f704c00 的消费末梢·单站点独占 callee）＋FUN_6f6eb3a0/
FUN_6f6ecaf0 孤儿对 own-body 逐句（零引用五通道复验·CRegion [+0x98] 容器拆卸原语 FUN_6f6ea070
的 E8 孤儿 caller 对·'delete' 带名释放小包装/拆卸+三 dword 复位小包装）。

用法：
  python -I evidence/parsers/probe_render_txtnorm_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_txtnorm_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_txtnorm_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三体 own-body 全库零在档〔e0300 增补五十二只钉 extent/条数/零引用三通道裁定与
FUN_6f704c00 主环站级流程·own-body 未转录＝空洞＝本刀补钉。语义面不重证：FUN_6f704c00 文本
规范体三臂跳表/44 项 byte 重映射/|c 剥色 |n 换行＝增补五十二 D 既档引用。零 REA job〔零桥
capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、
零 unicorn/执行台；只读盘面 Game.dll。）
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-txtnorm-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def cstr(va, n=64):
    return rb(va, n).split(b"\x00")[0]


def decode(va, size):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, size), va)]


def seq_ok(va, size, n_expect):
    seq = decode(va, size)
    return len(seq) == n_expect and seq[-1][0] + 0 == seq[0][0] + size - \
        int(seq[-1][2].startswith("ret") and 0) and sum(1 for _ in seq) == n_expect


def bc(va, size):
    return f"{size}B/{len(decode(va, size))} 条"


def hl(lst):
    return str([hex(x) for x in lst])


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw = data[soff:soff + ssize]


def rel_sites(target, op):
    return sorted(sva + i for i in range(len(raw) - 5) if raw[i] == op
                  and sva + i + 5 + struct.unpack_from("<i", raw, i + 1)[0] == target)


def chans(t):
    e8 = rel_sites(t, 0xE8)
    e9 = rel_sites(t, 0xE9)
    push = [sva + i for i in range(len(raw) - 5) if raw[i] == 0x68
            and struct.unpack_from("<I", raw, i + 1)[0] == t]
    lit, rva = [], []
    tb, rbv = struct.pack("<I", t), struct.pack("<I", t - base)
    for s in secs:
        if s[0] == ".reloc":
            continue  # 重定位表＝结构化 RVA 列表非引用（增补五十方法坑④）
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            lit.append((s[0], s[1] + j))
            i = j + 1
        i = 0
        while True:
            j = buf.find(rbv, i)
            if j < 0:
                break
            rva.append((s[0], s[1] + j))
            i = j + 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "rva": rva}


def dis_dump(va, size, tag):
    emit(f"  {tag} SEQ（capstone 机器解码·零手抄）")
    for a, h, mn, op in decode(va, size):
        emit(f"  {a:#x}  {h:<12} {mn} {op}")


def pins(va, size, want):
    """关键站钉值断言：{addr: (mnemonic, op_str)} 全命中即真。"""
    d = dict((a, (mn, op)) for a, h, mn, op in decode(va, size))
    bad = [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]
    return bad


# ---------- D1 FUN_6f7023a0 own-body＝'<' 属性解析体（①·R186/R187 沿留①） ----------
emit("")
emit("[D1] FUN_6f7023a0 own-body 全形＝'<' 属性解析体（①·文本规范器 FUN_6f704c00 消费末梢）")
P, PSZ, PN = 0x6F7023A0, 0xAB, 73
check("D1a.extent", bc(P, PSZ) == f"{PSZ}B/{PN} 条",
      f"[{hex(P)},{hex(P+PSZ)}) {PSZ}B/{PN} 条·真尾 ret @0x6f70244a（三出口体：0x6f7023d2 短名/0x6f70242a 环尽/0x6f70244a 命中直穿）"
      f"·前垫 14 int3·尾垫 5 int3·后邻体 FUN_6f702450 @0x6f702450（55 8b ec 独立体·零关系不转录）")
dis_dump(P, PSZ, "D1")
bad = pins(P, PSZ, {
    0x6F7023A3: ("sub", "esp, 0x14"),
    0x6F7023A6: ("mov", "eax, dword ptr [0x6fb6a774]"),  # 全局 security cookie
    0x6F7023B7: ("call", hex(0x6F1206E2)),  # Storm!506 测长 thunk
    0x6F7023BC: ("cmp", "eax, 4"),
    0x6F7023C1: ("fldz", ""),
    0x6F7023CA: ("call", hex(0x6F771125)),  # __security_check_cookie
    0x6F7023D6: ("call", hex(0x6F6C8D20)),  # 4CC 名→键值组合
    0x6F7023DD: ("call", hex(0x6F706020)),
    0x6F7023E5: ("call", hex(0x6F704510)),
    0x6F7023ED: ("call", hex(0x6F7061B0)),
    0x6F7023F5: ("call", hex(0x6F7004D0)),
    0x6F702409: ("call", hex(0x6F6D5790)),
    0x6F702435: ("mov", "eax, dword ptr [eax + 0xc]"),  # slot3 虚槽
    0x6F702438: ("call", "eax"),
    0x6F70244A: ("ret", ""),
})
check("D1b.pins", not bad, "关键站钉值全符" if not bad else "漂移站 " + hl(bad))
emit("  协议定谳＝fastcall (ecx=esi=名文本〔恰 4 字符〕, edx=ebx=槽基址透传)·cookie 0x6fb6a774 帧"
     "·返回 float 走 FPU 栈：Storm!506 测长(esi)≠4→fldz 返 0.0f→==4：FUN_6f6c8d20(ecx=名)→edi=键值"
     "·四单例 getter 无参 call {0x6f706020/0x6f704510/0x6f7061b0/0x6f7004d0}→[ebp-0x14..-0x8] 局部表"
     "·环 esi∈[0,4)：FUN_6f6d5790(edi,1,0) test eax→命中支 slot3 虚调 [obj+0xc](edi, ebx, -1)"
     "返回直穿 FPU 栈·环尽 fldz 返 0.0f·cookie check 全出口")

# ---------- D2 caller 谱＝单站点独占＋站上下文互证 ----------
emit("")
emit("[D2] FUN_6f7023a0 caller 谱＝E8 恰 1∈FUN_6f704c00 体内（站宿主归属核验＝区间包含）＋站上下文与增补五十二 D2 互证")
cp = chans(P)
NORM0, NORM1 = 0x6F704C00, 0x6F704E2C
in_norm = [a for a in cp["e8"] if NORM0 <= a < NORM1]
check("D2a.sites", cp["e8"] == [0x6F704D5A] and in_norm == [0x6F704D5A]
      and not cp["e9"] and not cp["push"] and not cp["lit"] and not cp["rva"],
      "e8=" + hl(cp["e8"]) + " e9/push/lit/rva 全零＝单站点独占 callee")
ctx = decode(0x6F704D3D, 0x4D)
bad2 = [a for a, mn, op in [
    (0x6F704D3D, "cmp", "byte ptr [edi + esi], 0x2b"),
    (0x6F704D41, "sete", "cl"),
    (0x6F704D4D, "lea", "edx, [ebp - 0x310]"),
    (0x6F704D5A, "call", hex(P)),
    (0x6F704D66, "fstp", "dword ptr [ebp - 0x324]"),
    (0x6F704D6C, "movss", "xmm0, dword ptr [ebp - 0x324]"),
    (0x6F704D76, "mulss", "xmm0, dword ptr [0x6f9517b8]"),
    (0x6F704D87, "cvtps2pd", "xmm0, xmm0"),
] if ctx and not any(x.address == a and x.mnemonic == mn and x.op_str == op for x in md.disasm(rb(a, 12), a))]
check("D2b.sitectx", not bad2, "站级互证全符：'+' 检测 cmp 0x2b/sete→lea edx=[ebp-0x310]→call→fstp"
      "→'*' 旗 mulss ×100.0f(0x6f9517b8)→'+' 旗 cvtps2pd＝增补五十二 D2 '<name[,flag][%][+]>' 流程机械对合"
      if not bad2 else "漂移站 " + hl(bad2))

# ---------- D3 孤儿 FUN_6f6eb3a0 own-body＝旗门 'delete' 带名重释放小包装（③） ----------
emit("")
emit("[D3] FUN_6f6eb3a0 own-body 全形＝旗门 'delete' 带名重释放小包装（③·增补五十二 F3 既钉 extent 复验＋逐句首录）")
Q1, Q1SZ, Q1N = 0x6F6EB3A0, 0x2B, 18
check("D3a.extent", bc(Q1, Q1SZ) == f"{Q1SZ}B/{Q1N} 条",
      f"[{hex(Q1)},{hex(Q1+Q1SZ)}) {Q1SZ}B/{Q1N} 条＝R186 既钉全等复验·尾垫 cc 直贴邻体 56 8b ec")
dis_dump(Q1, Q1SZ, "D3")
bad3 = pins(Q1, Q1SZ, {
    0x6F6EB3A6: ("call", hex(0x6F6EA070)),  # CRegion [+0x98] 容器拆卸原语
    0x6F6EB3AB: ("test", "byte ptr [ebp + 8], 1"),
    0x6F6EB3B1: ("test", "esi, esi"),
    0x6F6EB3BF: ("call", hex(0x6F1205CE)),  # Storm!403 thunk
    0x6F6EB3C4: ("mov", "eax, esi"),
    0x6F6EB3C8: ("ret", "4"),
})
check("D3b.pins", not bad3, "关键站钉值全符" if not bad3 else "漂移站 " + hl(bad3))
check("D3c.desc", cstr(0x6F950B70) == b"delete", f"Storm!403 实参2 desc 0x6f950b70＝{cstr(0x6f950b70)!r}"
      f"＝'delete' 字面标签（邻串 ' %s_%V%d' 0x6f950b78·'Allow Local Files' 0x6f950b80·非 '.?AU' RTTI 名形）")
emit("  协议定谳＝thiscall (ecx=esi=容器, 栈=[ebp+8]=旗 dword)·ret 4·恒返 ecx（mov eax,esi）"
     "＝拆卸 FUN_6f6ea070(容器)→双门 {旗 bit0〔test [ebp+8],1〕∧容器非零〔test esi,esi〕}→"
     "Storm!403(容器,'delete',-1,0) 带名重释放→门不满足跳 Storm!403 直落返回支")

# ---------- D4 孤儿 FUN_6f6ecaf0 own-body＝拆卸+三 dword 复位小包装（③） ----------
emit("")
emit("[D4] FUN_6f6ecaf0 own-body 全形＝拆卸+容器头三 dword 复位小包装（③·增补五十二 F3 既钉 extent 复验＋逐句首录）")
Q2, Q2SZ, Q2N = 0x6F6ECAF0, 0x1E, 8
check("D4a.extent", bc(Q2, Q2SZ) == f"{Q2SZ}B/{Q2N} 条",
      f"[{hex(Q2)},{hex(Q2+Q2SZ)}) {Q2SZ}B/{Q2N} 条＝R186 既钉全等复验·尾垫 cc 直贴邻体 56 8b ec")
dis_dump(Q2, Q2SZ, "D4")
bad4 = pins(Q2, Q2SZ, {
    0x6F6ECAF3: ("call", hex(0x6F6EA070)),
    0x6F6ECAF8: ("mov", "dword ptr [esi], 0"),
    0x6F6ECAFE: ("mov", "dword ptr [esi + 4], 0"),
    0x6F6ECB05: ("mov", "dword ptr [esi + 8], 0"),
    0x6F6ECB0D: ("ret", ""),
})
check("D4b.pins", not bad4, "关键站钉值全符" if not bad4 else "漂移站 " + hl(bad4))
emit("  协议定谳＝thiscall (ecx=esi=容器)·裸 ret·无返回值约定＝拆卸 FUN_6f6ea070(容器)→"
     "{[esi]/[esi+4]/[esi+8]} 容器头三 dword 全零复位＝「dtor+复位」复合形（无旗门·无条件）"
     "＝与增补四十九 D3 清零体 FUN_6f6ecc00 同族（清零域 [+0xc/+0x10/+0x14] vs 本体 [+0/+4/+8] 头三 dword）")

# ---------- D5 孤儿对零引用五通道复验 ----------
emit("")
emit("[D5] 孤儿对零引用五通道复验（e8/e9/push-imm32/lit/rva·排除 .reloc）")
c1 = chans(Q1)
c2 = chans(Q2)
check("D5a.6f6eb3a0.chans",
      not c1["e8"] and not c1["e9"] and not c1["push"] and not c1["lit"] and not c1["rva"],
      hl(c1["e8"]) + "/" + hl(c1["e9"]) + "/" + hl(c1["push"]) + "/" + str(c1["lit"][:4]) + "/" + str(c1["rva"][:4]))
check("D5b.6f6ecaf0.chans",
      not c2["e8"] and not c2["e9"] and not c2["push"] and not c2["lit"] and not c2["rva"],
      hl(c2["e8"]) + "/" + hl(c2["e9"]) + "/" + hl(c2["push"]) + "/" + str(c2["lit"][:4]) + "/" + str(c2["rva"][:4]))

# ---------- D6 FUN_6f6ea070 E8 站谱恰 4 复验 ----------
emit("")
emit("[D6] FUN_6f6ea070 E8 站谱恰 4＝增补五十二 F3 既钉站表机械复验")
sites = rel_sites(0x6F6EA070, 0xE8)
check("D6a.sites4", sites == [0x6F6EAA38, 0x6F6EB3A6, 0x6F6ECAF3, 0x6F6ECC09],
      hl(sites) + "＝拆卸体 FUN_6f6ea9f0/本孤儿对/清零体 FUN_6f6ecc00 四站全符")

# ---------- X 裁定带账 ----------
emit("")
emit("[X] 裁定带账")
emit("  ①FUN_6f7023a0＝活 callee（E8 恰 1←FUN_6f704c00 存活候选链·增补五十二 D4 七宿主可达）"
     "＝'<' 属性解析消费末梢·不裁死·callee 谱 7 体 own-body＝沿留")
emit("  ③孤儿对两面 73B {FUN_6f6eb3a0 43B＋FUN_6f6ecaf0 30B}＝零引用五通道全零复验成立"
     "＝死码带并账：自 R187 四十面 6376B 基＋两面 73B＝四十二面 6449B"
     "（R186 定性「COMDAT 残段族」零引用·own-body 转录后同 R187 FUN_6f6eab40 孤儿形并账）")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  增补五十二 D＝FUN_6f704c00 文本规范体 own-body（三臂跳表/44 项 byte 重映射/'<' 门流程）"
     "既档引用零重证·本刀补其 '<' 消费末梢 own-body＋站 0x6f704d5a 上下文机械对合；"
     "增补五十二 F3＝孤儿对 extent/条数/零引用三通道既钉复验全符；")
emit("  Storm!506 测长 thunk 0x6f1206e2/Storm!403 释放 thunk 0x6f1205ce＝增补四十三既钉复钉；"
     "cookie 0x6fb6a774/security_check FUN_6f771125＝R187 同批帧形复钉；"
     "0x6f9517b8 ×100.0f 浮点常量＝增补五十二 D2 既钉复钉")
emit("  沿留移交（第 189 轮起）＝①FUN_6f6e7db0/FUN_6f6e7d60/FUN_6f6c5b90 own-body（R186 沿留②·"
     "SoundInfo 条目字段域·按需）②七写壳宿主活性引用通道（R186 沿留④）③FUN_6f6ff420 own-body"
     "（R184 沿留①·大体转录按需）④FUN_6f6fe6d0 27 宿主/FUN_6f7020d0 37 宿主体级语义（各域窗按需）"
     "⑤FUN_6f7023a0 callee 谱 7 体 own-body＝{FUN_6f6c8d20 4CC 名→键值组合/FUN_6f6d5790 注册表环查/"
     "0x6f706020/0x6f704510/0x6f7061b0/0x6f7004d0 四单例 getter/slot3 虚槽宿主类}＝属性解析域语义面"
     "（本刀新增·按需）⑥旗 dword 写方＝Storm.dll!501 落值内业（Storm 域窗·盘外）⑦FUN_6f6ecba0 slot0 "
     "虚析构环业务语义⑧[0x6fbed9ec]/[0x6fbed44c] BSS 槽运行期语义＝运行期窗⑨Storm!264＝Storm 域窗"
     "⑩FUN_6f0e3830＝增补九 I1 待桥维持⑪增补九 I 其余项原样＝**R187 沿留①③就此闭合**·本刀落库即"
     "收班不自任接续〔落库即补位制＋深夜拆小批〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R188 节"
     "「R187 沿留①③就此闭合」句核落库＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
