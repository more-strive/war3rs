# -*- coding: utf-8 -*-
"""RENDER-SKIRT3-EV 探针（render worldrender 台账 R159）：R158 沿留③闭合＝
[esi+0x268]/[esi+0x278] 双容器布局全图（terrain ctx ShadowTexture[] 成员组前两容器）。

用法：
  python -I evidence/parsers/probe_render_skirt3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝双容器布局全图全库零在档〔仅 R155 增补二十三 D 节 reserve 形＋R158 沿留③
条目〕＝空洞维持；e0134 既档 join＝FUN_6f70be00=CTerrain ctor／FUN_6f70fc70=地形大析构体／
成员构造序 +0x268/+0x278/+0x288=ShadowTexture[]；e0213 既档 join＝FUN_6f0355e0={+0 容量,
+4 用量,+8 指针} 容器扩容原语〔内部写回返回值不消费〕／FUN_6f031430=粒度缺省器。零 REA
job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 容器布局＝A={+0x268 容量,+0x26c 需求,+0x270 数据指针,+0x274 粒度}／
     B={+0x278,+0x27c,+0x280(=脏窗数组·增补二十三 B2/羽化体连接),+0x284}；
     reserve 写形＝FUN_6f73fe30 尾段两容器对称（需求>两槽→粒度缺省→div 对齐→
     FUN_6f0355e0 扩容→[容器+4]=需求）；[esi+0x280]＝B+8＝增补二十三 B2/羽化体读的
     脏窗数组基址（布局连接闭合）。
  D2 ctor 零初始化站串＝FUN_6f70be00（CTerrain ctor·e0134 既档）+0x260..+0x28c
     每槽 1 W（0x6f70c273..0x6f70c2e1 步进 0xa·mov dword [ebx+disp],0）＝本刀补钉段
     （e0134 ⑤ 零值初始化带未列此段）。
  D3 消费方站表（disp32 普查·terrain 带 0x6f70..0x6f76）＝A 指针 {dtor 6f70fc70/
     混合核 6f71e670/6f740500}；B 指针 {dtor/羽化体 6f715ae0×2/混合核/填充体
     6f727210/6f73dca0}；需求累加站＝FUN_6f730a70（add 两容器需求域）。
  D4 边界发现＝+0x288＝第三同构容器（e0134 成员组标注·掩码创建体 FUN_6f72abd0
     lea 站 0x6f72abf0＝增补九 B1 既档）＝本刀面到 +0x287 为止。
  D5 盲区＝寄存器间接二级寻址（lea ecx,[esi+0x268] 后 [ecx+0xc]）disp32 扫描天然
     盲区＝由 R155 增补二十三 D 节指令级转录补齐（两站既钉）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt3-ev.txt")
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


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- D1 reserve 段指令钉（两容器对称形） ----------
s1 = ins_map(0x6F73FFE7, 0x9D)
A_SEQ = [
    (0x6F73FFE7, ("lea", "ecx, [esi + 0x268]")),
    (0x6F73FFED, ("cmp", "edi, dword ptr [ecx + 4]")),
    (0x6F73FFF0, ("jbe", "0x6f740031")),
    (0x6F73FFF2, ("cmp", "edi, dword ptr [ecx]")),
    (0x6F73FFF6, ("mov", "eax, dword ptr [ecx + 0xc]")),
    (0x6F73FFFC, ("test", "eax, eax")),
    (0x6F740000, ("push", "edi")),
    (0x6F740001, ("call", "0x6f031430")),
    (0x6F74000F, ("xor", "edx, edx")),
    (0x6F740011, ("mov", "eax, edi")),
    (0x6F740013, ("div", "dword ptr [ebp - 4]")),
    (0x6F740025, ("push", "eax")),
    (0x6F740026, ("call", "0x6f0355e0")),
    (0x6F74002B, ("lea", "ecx, [esi + 0x268]")),
    (0x6F740031, ("mov", "dword ptr [ecx + 4], edi")),
]
ok_a = all(s1.get(a) == e for a, e in A_SEQ)
check("D1.reserveA", ok_a,
      "容器 A reserve 形＝需求>[+4]∧>[+0] 两槽才走；粒度 [+0xc] 零→FUN_6f031430 缺省器"
      "（e0213 既档·<0x100 取 2 幂/≥0x100 钳 0x100）；div 对齐补齐→FUN_6f0355e0 扩容"
      "（{+0 容量,+4 用量,+8 指针} 原语·内部写回返回值不消费）；[+4]=需求尾写")

B_SEQ = [
    (0x6F740034, ("lea", "ecx, [esi + 0x278]")),
    (0x6F74003D, ("jbe", "0x6f74007e")),
    (0x6F740043, ("mov", "eax, dword ptr [ecx + 0xc]")),
    (0x6F74004E, ("call", "0x6f031430")),
    (0x6F740073, ("call", "0x6f0355e0")),
    (0x6F740078, ("lea", "ecx, [esi + 0x278]")),
    (0x6F74007E, ("mov", "dword ptr [ecx + 4], edi")),
]
ok_b = all(s1.get(a) == e for a, e in B_SEQ)
check("D1.reserveB", ok_b, "容器 B reserve 形＝与 A 逐指令同构（0x6f740034..7e）")

check("D1.link280", s1.get(0x6F74007E) == ("mov", "dword ptr [ecx + 4], edi")
      and rb(0x6F715B11, 6).hex() == "8b8080020000",
      "布局连接＝B+8=[esi+0x280]＝增补二十三 B2 公式与羽化体 FUN_6f715ae0 读的脏窗数组基址"
      "（0x6f715b11 字节 8b 80 28 03 00 00＝mov eax,[eax+0x280] 既钉复验）")
check("D1.e0213join", s1.get(0x6F740001) == ("call", "0x6f031430")
      and s1.get(0x6F740026) == ("call", "0x6f0355e0"),
      "e0213 既档 join＝6f031430 粒度缺省器／6f0355e0 {+0,+4,+8} 容器扩容原语（引用不重证）")


# ---------- D2 ctor 零初始化站串 ----------
s2 = ins_map(0x6F70C273, 0x78)
CTOR = [(0x6F70C273, "0x260"), (0x6F70C27D, "0x264"), (0x6F70C287, "0x268"),
        (0x6F70C291, "0x26c"), (0x6F70C29B, "0x270"), (0x6F70C2A5, "0x274"),
        (0x6F70C2AF, "0x278"), (0x6F70C2B9, "0x27c"), (0x6F70C2C3, "0x280"),
        (0x6F70C2CD, "0x284"), (0x6F70C2D7, "0x288"), (0x6F70C2E1, "0x28c")]
ok_ctor = all(s2.get(a) == ("mov", f"dword ptr [ebx + {d}], 0") for a, d in CTOR)
check("D2.ctorwipe", ok_ctor,
      "FUN_6f70be00（CTerrain ctor·e0134 既档）+0x260..+0x28c 每槽 1 W＝mov dword [ebx+disp],0"
      "（站步进 0xa·12 站串 0x6f70c273..e1）＝本刀补钉段（e0134 ⑤ 零值带未列此段）"
      "＝容器全域 ctor 清零（含第三容器 +0x288/+0x28c）")


# ---------- D3 消费方站表（disp32 普查 terrain 带） ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
md_d = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md_d.detail = True

BAND_LO, BAND_HI = 0x6F700000, 0x6F770000


def census_multi(disps):
    """单次全 .text 线性反汇编收集多 disp 的站（terrain 带过滤在 host_of 后做）。"""
    hits = {d: [] for d in disps}
    pos = 0
    while pos < len(raw_text):
        chunk = raw_text[pos:pos + 0x40000]
        va0 = sva + pos
        insns = list(md_d.disasm(chunk, va0))
        if not insns:
            pos += 1
            continue
        for x in insns:
            for op in x.operands:
                if op.type == capstone.x86.X86_OP_MEM:
                    m = op.mem
                    if m.base != 0 and m.index == 0 and m.disp in hits and m.segment == 0:
                        hits[m.disp].append((x.address, bool(op.access & capstone.CS_AC_WRITE), x.mnemonic))
        last = insns[-1]
        pos = (last.address - sva) + max(last.size, 1)
    return hits


def host_of(site):
    """站址向前找最近 55 8B EC 序言（≤0x2000）。"""
    i = site - 3 - sva
    while i >= 0 and (site - sva - i) <= 0x2000:
        if raw_text[i] == 0x55 and raw_text[i + 1] == 0x8B and raw_text[i + 2] == 0xEC:
            return sva + i
        i -= 1
    return 0


A_PTR, B_PTR, REQ_A, REQ_B, THIRD = 0x270, 0x280, 0x26C, 0x27C, 0x288
ALL = census_multi([A_PTR, B_PTR, REQ_A, REQ_B, THIRD])


def band_rows(disp):
    out = []
    for site, is_w, mn in ALL[disp]:
        host = host_of(site)
        if BAND_LO <= host < BAND_HI:
            out.append((host, is_w, mn, site))
    return out


rows_a = band_rows(A_PTR)
hosts_a = sorted({h for h, w, m, s in rows_a})
check("D3.Aptr", hosts_a == [0x6F70BE00, 0x6F70FC70, 0x6F71E670, 0x6F740500],
      f"容器 A 指针 [+0x270] 读方三宿主＝{[hex(h) for h in hosts_a]}"
      "＝dtor（e0134 既档·释放臂）/混合核 6f71e670/6f740500（处理体候选）")

rows_b = band_rows(B_PTR)
hosts_b = sorted({h for h, w, m, s in rows_b})
check("D3.Bptr", hosts_b == [0x6F70BE00, 0x6F70FC70, 0x6F715AE0, 0x6F71E670, 0x6F727210, 0x6F73DCA0],
      f"容器 B 指针 [+0x280] 读方五宿主＝{[hex(h) for h in hosts_b]}"
      "＝dtor/羽化体（增补二十三既钉×2）/混合核/填充体 6f727210（B2 生态）/6f73dca0（新读方站级）")

hosts_rq = sorted({h for h, w, m, s in band_rows(REQ_A)})
check("D3.reqA", hosts_rq == [0x6F70BE00, 0x6F730A70],
      f"需求域 [+0x26c] terrain 带站＝{[hex(h) for h in hosts_rq]}"
      "＝ctor 清零＋FUN_6f730a70（add 累加站·新站级）")
sites_rq = sorted(s for h, w, m, s in band_rows(REQ_B) if h == 0x6F730A70)
check("D3.reqB", sites_rq == [0x6F730C57],
      f"需求域 [+0x27c] 的 6f730a70 add 站＝{[hex(s) for s in sites_rq]}（与 [+0x26c]@0x6f730c5d 对·同体双容器累加）")


# ---------- D4 边界发现（+0x288 第三容器） ----------
hosts_c = sorted({h for h, w, m, s in band_rows(THIRD)})
check("D4.third", 0x6F72ABD0 in hosts_c and 0x6F7217B0 in hosts_c,
      f"+0x288 terrain 带宿主＝{[hex(h) for h in hosts_c]}"
      "＝掩码创建体 FUN_6f72abd0（增补九 B1 既档·lea 站 0x6f72abf0）＋FUN_6f7217b0"
      "＝第三同构容器（e0134 成员组标注 ShadowTexture[]·本刀面到 +0x287 为止）")


# ---------- J 在档 join 与盲区声明 ----------
emit("")
emit("[J] 在档 join 与盲区")
emit("  FUN_6f70be00＝e0134 ⑤ 既档（CTerrain ctor·零值初始化带）＝引用不重证；本刀补钉 +0x260..+0x28c 段站串")
emit("  FUN_6f70fc70＝e0134 ④ 既档（地形大析构体·EH unwind 目录 B）＝A/B 容器释放臂正名")
emit("  FUN_6f031430/FUN_6f0355e0＝e0213 定谳③ 既档（粒度缺省器／{+0,+4,+8} 扩容原语）＝引用不重证")
emit("  FUN_6f72abd0＝增补九 B1 既档（掩码贴图创建体·拆卸后全量重建）＝+0x288 容器归属既档对合")
emit("  盲区＝寄存器间接二级寻址（lea ecx,[esi+0x268] 后 [ecx+0xc]）＝disp32 扫描天然盲区，")
emit("    由增补二十三 D 节指令级转录补齐（0x6f73fff6/0x6f740043 两站既钉）")
emit("  R155 沿留②核转＝6f740500（本刀升级＝A 缓冲处理体候选·站级 +0x258/+0x25c/+0x270/+0x280")
emit("    四读站补钉）／6f7400f0／6f73fc30 own-body 全库零转录面维持＝沿留按需")
emit("  R158 沿留④（73fe30 own-body 197+ 条全形）＝维持沿留（本刀只消费其尾段既钉）")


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
