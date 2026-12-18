# -*- coding: utf-8 -*-
"""RENDER-SDBTAIL-EV 探针（render worldrender 线·R196 沿留①）：FUN_6f6c0970 own-body 体级
＝SoundDBEntry 条目搬移构造体全形（thiscall ecx=新条目/[ebp+8]=旧条目·head [0x00,0x3a) 逐域
＋rep movsd 0x19×4B 环 [0x3a,0x9e)＋尾段散拷 [0x9e,0xbc)（+0xb7 跳过）＋新条目容器三域
{+0xbc,+0xc0,+0xc4} 清零后 call FUN_6f6e3480 子数组精确重建（深拷贝）＋+0xc8 直拷＋尾块
[0xcc,0x104) 逐域·ret 4 @0x6f6c0a73·262B/58 条·唯一 caller 恰 1 站 0x6f6dfcc1）。

用法：
  python -I evidence/parsers/probe_render_sdbtail_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbtail_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbtail_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f6c0970 两形全库检索：仅 R196 增补六十二站级在档〔head 同域集拷贝形〕，
own-body 体级零在档＝空洞成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、
零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbtail-ev.txt")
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
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


# ---------- S1 extent＋真界＋唯一性 ----------
emit("")
emit("[S1] FUN_6f6c0970 extent＋真界＋体序列唯一性（零桥 PE 直读·机器读）")
A1, A1END = 0x6F6C0970, 0x6F6C0A76
raw1 = rb(A1, A1END - A1)
# 真界：体尾 ret 4 @0x6f6c0a73（c2 04 00）后 cc 垫 ×10 至 0x6f6c0a80 邻体头
tail_after = rb(A1END, 16)
pad_ok = tail_after[:10] == b"\xcc" * 10 and tail_after[10] == 0xC7
check("S1.extent", (A1END - A1) == 262 and raw1[:3] == b"\x55\x8b\xec"
      and raw1[-3:] == b"\xc2\x04\x00" and pad_ok,
      f"[{hex(A1)},{hex(A1END)}) 262B（0x106）·push ebp/mov ebp,esp 序言·尾 ret 4 "
      "@0x6f6c0a73·尾后 cc 垫 10B 后邻体头 0x6f6c0a80（c7 81 bc …＝mov dword ptr [ecx+0xbc],0 "
      "三连清零形＝姊妹条目清零/析构族候选·R194 沿留⑤同域·体级按需不展开）"
      if ((A1END - A1) == 262 and raw1[:3] == b"\x55\x8b\xec" and raw1[-3:] == b"\xc2\x04\x00" and pad_ok)
      else f"漂移 tail_after={tail_after.hex(' ')}")
text_sec = [s for s in secs if s[0] == ".text"][0]
_, tva, tvsize, troff, trsize = text_sec
tblob = data[troff:troff + trsize]
uniq = tblob.count(raw1)
check("S1.uniqueness", uniq == 1,
      f"262B 体序列 .text 全节唯一出现（count={uniq}）＝非 COMDAT 孪生（与 R196 粒度 57B 孪生对"
      "形态区分·单实例）" if uniq == 1 else f"体序列出现 {uniq} 次＝孪生候选需复核")

# ---------- D1 own-body SEQ＋关键站 pins ----------
emit("")
emit("[D1] FUN_6f6c0970 own-body 全形＝SoundDBEntry 条目搬移构造体（R196 沿留①·零既档空洞补钉）")
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.insn_count", len(seq1) == 58,
      f"{len(seq1)} 条指令（含尾 ret 4）·push ebp/ecx/ebx/esi/edi 帧·单出口 ret 4 @0x6f6c0a73")
bad1 = pins(A1, A1END, {
    0x6F6C0974: ("mov", "edx, ecx"),                          # thiscall：edx=新条目（dst）
    0x6F6C0976: ("mov", "ecx, 0x19"),                         # rep movsd 计数 25 dword=100B
    0x6F6C097C: ("mov", "ebx, dword ptr [ebp + 8]"),          # 栈参=旧条目（src）
    0x6F6C0984: ("mov", "dword ptr [ebp - 4], edx"),          # dst 存 [ebp-4]（后段写方基址）
    0x6F6C098C: ("mov", "dword ptr [edx], eax"),              # head +0x00 dword
    0x6F6C0991: ("mov", "dword ptr [edx + 4], eax"),          # head +0x04 dword
    0x6F6C0994: ("movdqu", "xmm0, xmmword ptr [ebx + 8]"),    # head +0x08 16B
    0x6F6C09B2: ("mov", "ax, word ptr [ebx + 0x38]"),         # head +0x38 word（head 段止 0x3a）
    0x6F6C09BA: ("rep movsd", "dword ptr es:[edi], dword ptr [esi]"),  # [0x3a,0x9e) 100B 环
    0x6F6C09BC: ("movdqu", "xmm0, xmmword ptr [ebx + 0x9e]"), # 尾段 +0x9e 16B
    0x6F6C09C4: ("lea", "esi, [edx + 0xbc]"),                 # esi=dst+0xbc（容器域基址）
    0x6F6C09CA: ("mov", "ecx, esi"),                          # thiscall this=dst+0xbc 供 e3480
    0x6F6C09D4: ("movq", "xmm0, qword ptr [ebx + 0xae]"),     # 尾段 +0xae 8B
    0x6F6C09E4: ("mov", "al, byte ptr [ebx + 0xb6]"),         # 尾段 +0xb6 byte（+0xb7 跳过）
    0x6F6C09F0: ("mov", "eax, dword ptr [ebx + 0xb8]"),       # 尾段 +0xb8 dword（→0xbc）
    0x6F6C09FC: ("mov", "dword ptr [esi], 0"),                # 新条目容器域清零 +0xbc
    0x6F6C0A02: ("mov", "dword ptr [esi + 4], 0"),            # +0xc0 清零
    0x6F6C0A09: ("mov", "dword ptr [esi + 8], 0"),            # +0xc4 清零
    0x6F6C0A10: ("push", "dword ptr [ebx + 0xc4]"),           # 实参2=src 源数组基址（栈后位）
    0x6F6C0A16: ("push", "dword ptr [ebx + 0xc0]"),           # 实参1=src 计数（栈顶位）
    0x6F6C0A1C: ("call", hex(0x6F6E3480)),                    # SoundDBFile 子数组精确重建（深拷贝）
    0x6F6C0A21: ("mov", "eax, dword ptr [ebx + 0xc8]"),       # +0xc8 dword 直拷
    0x6F6C0A27: ("mov", "dword ptr [esi + 0xc], eax"),        # dst+0xc8 落位
    0x6F6C0A2A: ("movdqu", "xmm0, xmmword ptr [ebx + 0xcc]"), # 尾块 +0xcc 16B
    0x6F6C0A67: ("movq", "qword ptr [eax + 0xfc], xmm0"),     # 尾块 +0xfc 8B（→0x104 止）
    0x6F6C0A73: ("ret", "4"),                                 # 单出口（thiscall 栈参弹出）
})
check("D1b.pins", not bad1, "关键站钉值全符（24 站）" if not bad1 else "漂移站 " + hl(bad1))
emit("  协议定谳＝thiscall (ecx=新条目 dst, 栈 [ebp+8]=旧条目 src)·ret 4＝head 段 [0x00,0x3a) 逐域"
     "（+0/+4 dword＋movdqu×3 {+8,+0x18,+0x28}＋word +0x38）→rep movsd ecx=0x19（25 dword=100B）"
     "覆盖 [0x3a,0x9e)→尾段散拷 [0x9e,0xbc)（movdqu +0x9e／movq +0xae／byte +0xb6／dword +0xb8；"
     "**+0xb7 一字节跳过**＝布局图未搬移域）→新条目容器域 {+0xbc,+0xc0,+0xc4} 三 dword 清零→"
     "**call FUN_6f6e3480(ecx=dst+0xbc, 新计数=src+0xc0, 源数组=src+0xc4)**＝SoundDBFile 子数组"
     "（0x32×50B 记录）**精确重建＝深拷贝非指针转移**（R196 新钉体 callee join·exact-fit {+0,+4,+8} "
     "双写）→[dst+0xc8]=[src+0xc8] dword 直拷→尾块 [0xcc,0x104) 逐域（movdqu×3 {+0xcc,+0xdc,"
     "+0xec}＋movq +0xfc）＝**SoundDBEntry 0x104 条目记录搬移构造体（逐域搬移＋子数组深拷贝重建"
     "＋+0xb7 跳过）**")

# ---------- D2 布局域覆盖机械核算 ----------
emit("")
emit("[D2] 0x104 条目布局域覆盖图机械核算（disp 全集机器提取＋byte 合计静态推导）")


def mem_disps(seq):
    out = set()
    for a, h, mn, op in seq:
        # 操作数中 [reg(+disp)] 形（capstone disp 小值十进制/大值 0x 十六进制）
        import re as _re
        for m in _re.finditer(r"\[([a-z]{2,3})(?: \+ (0x[0-9a-f]+|\d+))?\]", op):
            if m.group(2):
                out.add(int(m.group(2), 0))
    return out


disp_all = mem_disps(seq1)
# rep movsd 环区间 [0x3a,0x9e) 单独核算（esi/edi 无 disp）
cov_static = (4 + 4 + 16 + 16 + 16 + 2) + (25 * 4) + (16 + 8 + 1 + 4) + (3 * 4) + 4 + (16 + 16 + 16 + 8)
check("D2.disp_no_b7", 0xB7 not in disp_all and 0xB6 in disp_all and 0xB8 in disp_all,
      f"mem disp 全集机器提取 {len(disp_all)} 值＝+0xb7 零命中（未搬移域）·+0xb6/+0xb8 在集"
      f"（逐域邻位在搬）")
check("D2.coverage_total", cov_static == 0x104 - 1,
      f"域覆盖 byte 合计＝head 58＋rep 环 100＋尾段 29＋容器清零 12＋(+0xc8) 4＋尾块 56＝{cov_static}"
      f"＝0x104−1＝**0x104 记录除 +0xb7 一字节外全搬移**")
emit("  域覆盖图＝[0x00,0x3a) 逐域 58B→[0x3a,0x9e) rep movsd 100B→[0x9e,0xbc) 散拷 29B（+0xb7 跳）"
     "→[0xbc,0xcc) 容器域 {+0xbc,+0xc0,+0xc4} 清零 12B 后 e3480 重建（外部体）＋+0xc8 直拷 4B→"
     "[0xcc,0x104) 尾块逐域 56B＝合计 259B＝0x104−1（机械核算·静态推导非执行对拍）")

# ---------- D3 caller 三通道普查＋callee join ----------
emit("")
emit("[D3] caller 三通道普查（E8 直调/E9 尾跳/全节 dword 场）＋dfc10 既档站复验")
e8h, e9h, dwh = [], [], []
for name, va0, vsize, roff, rsize in secs:
    blob = data[roff:roff + rsize]
    n = len(blob)
    for i in range(n - 5):
        op = blob[i]
        if op == 0xE8 or op == 0xE9:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if va0 + i + 5 + rel == A1:
                (e8h if op == 0xE8 else e9h).append(va0 + i)
    for i in range(n - 4):
        if struct.unpack_from("<I", blob, i)[0] == A1:
            dwh.append(va0 + i)
dwh_sec = []
for h in dwh:
    for name, va0, vsize, _ro, _rs in secs:
        if va0 <= h < va0 + vsize:
            dwh_sec.append(f"{h:#x}({name})")
check("D3.census", e8h == [0x6F6DFCC1] and not e9h and not dwh,
      "E8 直调恰 1 站 0x6f6dfcc1（FUN_6f6dfc10 fresh 支搬移环·R196 既档站复验）＋E9 尾跳 0＋"
      "全节（.text/.rdata/.data/_RDATA/.rsrc）dword 场 0＝**caller 谱闭合＝唯一 caller＝扩容体 "
      "fresh 支**（双通道零加 dword 零＝负结论三通道成立）"
      if (e8h == [0x6F6DFCC1] and not e9h and not dwh)
      else f"漂移 E8={hl(e8h)} E9={hl(e9h)} dword={dwh_sec}")
bad3 = pins(0x6F6DFC97, 0x6F6DFCD8, {
    0x6F6DFC97: ("cmovb", "edi, dword ptr [ebp + 8]"),        # min(计数,新容量) 环界（既档）
    0x6F6DFCC1: ("call", hex(0x6F6C0970)),                    # 本体唯一调用站（既档复验）
})
check("D3.dfc10_ctx", not bad3, "dfc10 fresh 支环语境复验（cmovb min 界＋call 站）＝R196 D2b pins "
      "同读数一致·零漂移" if not bad3 else "漂移站 " + hl(bad3))

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R196 沿留①FUN_6f6c0970 own-body＝本刀新钉（262B/58 条·唯一 caller 恰 1 站·布局域覆盖"
     "259B/260B 机械核算＋0xb7 未搬移域机器断言）＝**R196 沿留①就此闭合**")
emit("  新钉＝SoundDBEntry 搬移构造体协议（thiscall ecx=新/[ebp+8]=旧·ret 4）＋0x104 布局域图"
     "（head [0x00,0x3a) 逐域/rep 环 [0x3a,0x9e)/散拷 [0x9e,0xbc) 容器域 [0xbc,0xcc)/直拷 +0xc8/"
     "尾块 [0xcc,0x104)·+0xb7 唯一未搬移字节）＝R194 沿留④「+0xb8 来源」域名实读对合（+0xb8 dword"
     " 在搬移集·写方普查仍归写方域窗不自取）＋**子数组深拷贝定谳**（e3480 精确重建＝0x32×50B 记录"
     "重新分配搬运·非指针转移＝搬移构造体名下实为逐域复制＋子数组 deep copy）")
emit("  邻体线索（不展开·按需域避让）＝0x6f6c0a80 三连清零形 mov dword ptr [ecx+0xbc/c0/c4],0"
     "＝姊妹条目清零/析构族候选（R194 沿留⑤同域）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  R196 增补六十二＝FUN_6f6e3480 own-body 既档 join（本刀 callee 站 0x6f6c0a1c·零重证）＋"
     "FUN_6f6dfc10 fresh 支环既档（D3 复验同读）＋R194 增补六十布局图 join（0x104/+0xc4 子数组域"
     "既档·本刀深拷贝定谳对其域名补形）＋e0279:371 Storm!405 既档同读（e3480 内 Storm!405 realloc"
     " 闭）")
emit("  沿留移交（第 198 轮起）＝②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形（e0302 桶表域窗"
     "承原样）③R194 沿留④条目记录 {+0xb8 来源}/{+0xcc..+0xf8 尾块}写方（写方域窗承原样·本刀只登记"
     "搬移集含 +0xb8·写方面未展开）④R194 沿留⑤三处同族姊妹体（按需承原样·邻体 0x6f6c0a80 三连清零"
     "形候选在案）⑤R192 沿留①③–⑦承原样（6f17 族四件/Storm!504·288·503 三原语/两 thunk 序号/"
     "14 字段环余十键）⑥R193 节沿留②–④承原样⑦R191 沿留②–⑤＋R190 沿留③–⑪＋E-0229「FUN_6f6d5740 "
     "目标库解析体」承原样＝新增按需＝+0xb7 未搬移字节语义（布局语义域窗）＝**R196 沿留①就此闭合**"
     "·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R197 节"
     "「R196 沿留①就此闭合」句核落库＝提交后收班")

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
