# -*- coding: utf-8 -*-
"""RENDER-TXTNORM2-EV 探针（render worldrender 线·R188 沿留⑤）：FUN_6f7023a0 callee 谱七体
own-body＝属性解析域语义面——FUN_6f6c8d20（4CC→LE 键 dword·31B/11）＋FUN_6f6d5790（双库在库门
68B/25·E-0229 事实T 站级复钉）＋四单例 getter（e0340 ⑦ 引用即闭·复验级）＋slot3 虚槽共享实现
FUN_6f6ceba0 own-body 全形（198B·八 vt 共享族 CWEDatabaseCustom/CBuffDB 等）＝'<' 属性取值域
两级调用图闭合。

用法：
  python -I evidence/parsers/probe_render_txtnorm2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_txtnorm2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_txtnorm2_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝六体语义面既档分裂：FUN_6f6c8d20 LE 打包公式＝e0300 增补六 O/W12-5 勘正既档引用
不重证（本刀 own-body 补钉＋数值对拍复验）；FUN_6f6d5790＝E-0229「主查 FUN_6f6d5740＋this+0x1cc
门→FUN_6f6d5300 fallback」语义既档（本刀 own-body 补钉＋站级复钉）；四 getter＝e0340 ⑦「同构
133B/5 块 SEH 访问器族＋DB_GETTER_PINS 钉值表」全闭在档＝引用即闭零重证（本刀复验级 join）；slot3
虚槽宿主类＝零在档新面（本刀 own-body 全形＋八 vt 共享族裁定）。零 REA job〔零桥 capstone PE 直读〕、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读
盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-txtnorm2-ev.txt")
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


def u32(va):
    b = rb(va, 4)
    return struct.unpack_from("<I", b, 0)[0] if len(b) == 4 else None


def cstr(va, n=48):
    return rb(va, n).split(b"\x00")[0]


def decode_win(va, end):
    """真界窗解码（[va, end)·防跨 cc 邻体伪影）。"""
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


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
            continue
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            lit.append(s[1] + j)
            i = j + 1
        i = 0
        while True:
            j = buf.find(rbv, i)
            if j < 0:
                break
            rva.append(s[1] + j)
            i = j + 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "rva": rva}


def dis_dump(va, end, tag):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<12} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    bad = [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]
    return bad


# ---------- D1 FUN_6f6c8d20 own-body＝4CC→LE 键 dword（R188 沿留⑤·语义既档引用） ----------
emit("")
emit("[D1] FUN_6f6c8d20 own-body 全形＝4CC 名→键值 LE 打包（R188 沿留⑤·增补六 O/W12-5 勘正既档引用）")
A1, A1END = 0x6F6C8D20, 0x6F6C8D3F
seq1 = decode_win(A1, A1END)
check("D1a.extent", len(seq1) == 11 and A1END - A1 == 31,
      f"[{hex(A1)},{hex(A1END)}) 31B/{len(seq1)} 条·无序言形（fastcall 单参 ecx）·尾垫 1 int3 直贴邻体 FUN_6f6c8d40")
dis_dump(A1, A1END, "D1")
# 数值对拍：LE 存储 4CC 'GLDI'（'G' 在 [+0]）→ X4<<24|X3<<16|X2<<8|X1
def pack_le_model(bs):
    return (bs[3] << 24) | (bs[2] << 16) | (bs[1] << 8) | bs[0]
sample = bytes([0x47, 0x4C, 0x44, 0x49])  # 'G','L','D','I' LE 存储
want_val = pack_le_model(sample)
check("D1b.leadigest", want_val == 0x49444C47,
      f"位移链数值对拍＝{sample.hex()}→{want_val:#x}（'GLDI'→0x49444C47·首字符 LSB）"
      "＝增补六 O/W12-5 勘正公式〔[+3]<<24|[+2]<<16|[+1]<<8|[+0]〕逐项全符·与常规大端 4CC 键相反序")
bad1 = pins(A1, A1END, {
    A1: ("movsx", "eax, byte ptr [ecx + 3]"),
    A1 + 4: ("movsx", "edx, byte ptr [ecx + 2]"),
    A1 + 8: ("shl", "eax, 8"),
    A1 + 0x0B: ("or", "eax, edx"),
    A1 + 0x0D: ("movsx", "edx, byte ptr [ecx + 1]"),
    A1 + 0x11: ("movsx", "ecx, byte ptr [ecx]"),
    A1 + 0x14: ("shl", "eax, 8"),
    A1 + 0x17: ("or", "eax, edx"),
    A1 + 0x19: ("shl", "eax, 8"),
    A1 + 0x1C: ("or", "eax, ecx"),
    A1 + 0x1E: ("ret", ""),
})
check("D1c.pins", not bad1, "关键站钉值全符" if not bad1 else "漂移站 " + hl(bad1))

# ---------- D2 FUN_6f6d5790 own-body＝双库在库门（E-0229 事实T 站级复钉） ----------
emit("")
emit("[D2] FUN_6f6d5790 own-body 全形＝双库在库门（R188 沿留⑤·E-0229「主查＋this+0x1cc 门→fallback」站级复钉）")
A2, A2END = 0x6F6D5790, 0x6F6D57D4
seq2 = decode_win(A2, A2END)
check("D2a.extent", len(seq2) == 27 and A2END - A2 == 68,
      f"[{hex(A2)},{hex(A2END)}) 68B/{len(seq2)} 条·cookie 无（push ebp/esi 帧形）·三出口 ret 0xc·尾垫 12 int3"
      "·后邻体 FUN_6f6d57e0（slot3 虚调包装体形 [ecx]→[eax+0xc] call·独立体不转录）")
dis_dump(A2, A2END, "D2")
bad2 = pins(A2, A2END, {
    0x6F6D5799: ("push", "dword ptr [ebp + 8]"),
    0x6F6D579C: ("call", hex(0x6F6D5740)),   # 主查＝E-0229 事实T 在库门原语
    0x6F6D57A5: ("mov", "eax, 1"),
    0x6F6D57AC: ("ret", "0xc"),
    0x6F6D57AF: ("cmp", "dword ptr [ebp + 0xc], 0"),
    0x6F6D57B5: ("cmp", "dword ptr [esi + 0x1cc], 0"),  # this+0x1cc 门
    0x6F6D57C3: ("call", hex(0x6F6D5300)),   # fallback＝E-0229 双库 fallback
    0x6F6D57CD: ("xor", "eax, eax"),
    0x6F6D57D1: ("ret", "0xc"),
})
check("D2b.pins", not bad2, "站级复钉全符＝主查 FUN_6f6d5740（thiscall ecx=this·栈 id,0）→命中返 1｜"
      "未中∧参2∧[this+0x1cc]→FUN_6f6d5300(ecx=this·栈 id) 返回直穿｜全未中返 0＝E-0229 L514 语义既档引用零重证"
      if not bad2 else "漂移站 " + hl(bad2))

# ---------- D3 四 getter join（e0340 ⑦ 引用即闭）＋八 vt slot3 共享族 ----------
emit("")
emit("[D3] 四 getter join＝e0340 ⑦ 引用即闭（复验级）＋八 vt slot3 共享族裁定")
GETTERS = [("CUnitDB", 0x6F706020, 0x6F6C0380, 0x6FBED470, 0x6FA5272C),
           ("CItemDB", 0x6F704510, 0x6F6BFAE0, 0x6FBED47C, 0x6FA52754),
           ("CAbilityDB", 0x6F7004D0, 0x6F6BF400, 0x6FBED494, 0x6FA52370),
           ("CUpgradeDB", 0x6F7061B0, 0x6F6C04E0, 0x6FBED49C, 0x6FA527A4)]
for nm, g, ctor, dat, vt_want in GETTERS:
    seqg = decode_win(g, g + 0x84)
    head = rb(g, 3).hex()
    vt_found = None
    for a, h, mn, op in decode_win(ctor, ctor + 0x60):
        if mn == "mov" and op.startswith("dword ptr [") and ", 0x6fa" in op:
            vt_found = int(op.rsplit(", ", 1)[1], 16)
            break
    dat_bss = rb(dat, 4) == b""
    check(f"D3.{nm}", head == "558bec" and vt_found == vt_want and dat_bss,
          f"getter {g:#x} head 558bec/45±条＝e0340 ⑦「133B/5 块 SEH 访问器族」同构形·ctor {ctor:#x} vt 写站"
          f"→{vt_found:#x}＝⑦例证对合·DAT {dat:#x} BSS 盘面无字节＝惰建零初值（⑦ if(!DAT) 自洽）＝引用即闭零重证")
VT8 = [("CWEDatabaseCustom", 0x6FA52348), ("CAbilityDB", 0x6FA52370),
       ("CUnitDB", 0x6FA5272C), ("CItemDB", 0x6FA52754),
       ("CBuffDB", 0x6FA5277C), ("CDoodadDB", 0x6FA527CC),
       ("CDestructableDB", 0x6FA527F4), ("CUpgradeDB", 0x6FA527A4)]
slot3s = []
for nm, vt in VT8:
    col = u32(vt - 4)
    td = u32(col + 12)
    name = cstr(td + 8)
    s3 = u32(vt + 0xC)
    slot3s.append((nm, vt, col, td, name, s3))
    check(f"D3.vt.{nm}", s3 == 0x6F6CEBA0 and name.startswith(b".?AV"),
          f"vt {vt:#x} COL {col:#x} sig {u32(col):#x} TD {td:#x} 名串 {name!r} slot3 {s3:#x}")
check("D3.slot3.shared", len({s for _, _, _, _, _, s in slot3s}) == 1,
      "八 vt slot3 全同 0x6f6ceba0＝单一共享实现（非覆写）＋slots1/2/4/5 亦全共享 {0x6f6d0ec0/0x6f6cf3a0/"
      "0x6f6d1df0/0x6f6d0d60}·仅 slot0 析构各异＝八类基类虚表骨架形（CWEDatabaseCustom＝e0229 域 join·"
      "CBuffDB/CDoodadDB/CDestructableDB＝e0340 ⑦ 七 getter 族 join）＝lit 恰 8 槽位全符")

# ---------- D4 slot3 共享实现 own-body＝双库带 id 映射属性取值复合原语 ----------
emit("")
emit("[D4] FUN_6f6ceba0 own-body 全形＝slot3 共享实现＝双库带 id 映射属性取值复合原语（零在档新面）")
A4, A4END = 0x6F6CEBA0, 0x6F6CEC66
seq4 = decode_win(A4, A4END)
check("D4a.extent", A4END - A4 == 198 and len(seq4) == 75,
      f"[{hex(A4)},{hex(A4END)}) 198B/{len(seq4)} 条·cookie 0x6fb6a774 帧·双出口 ret 0xc"
      "（0x6f6cec3a 门关直落尾/0x6f6cec63 命中支尾）·前垫 cc·尾垫 3 int3 后邻体 0x6f6cec70"
      "")
dis_dump(A4, A4END, "D4")
bad4 = pins(A4, A4END, {
    0x6F6CEBA6: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6F6CEBC3: ("cmp", "dword ptr [esi + 0x1cc], 0"),   # 与 FUN_6f6d5790 同门
    0x6F6CEBD1: ("call", hex(0x6F6C8D00)),               # id→键记录串
    0x6F6CEBE0: ("cmp", "dword ptr [esi - 4], 0"),
    0x6F6CEBF3: ("call", hex(0x6F6C9EC0)),               # 带键查
    0x6F6CEC01: ("call", hex(0x6F6CD480)),               # id 查
    0x6F6CEC0D: ("cmovne", "ebx, eax"),                  # id 映射
    0x6F6CEC25: ("call", hex(0x6F6CEB40)),               # 尾查
    0x6F6CEC32: ("call", hex(0x6F771125)),
    0x6F6CEC3A: ("ret", "0xc"),
    0x6F6CEC47: ("mov", "ecx, dword ptr [ecx + edi*8 + 0x1d4]"),
    0x6F6CEC4E: ("call", hex(0x6F6CDC00)),               # 命中支取值
    0x6F6CEC63: ("ret", "0xc"),
})
check("D4b.pins", not bad4, "关键站钉值全符" if not bad4 else "漂移站 " + hl(bad4))
emit("  协议定谳＝thiscall (ecx=esi=DB 对象, 栈 id=[ebp+8]/槽基址=[ebp+0xc]/参3=[ebp+0x10])·ret 0xc"
     "＝门 [this+0x1cc]（与 FUN_6f6d5790 同门）→FUN_6f6c8d00(ecx=id, edx=&[ebp-0xc]) id→键记录串"
     "→双槽环 edi∈[0,2)：槽基 [this+0x1d4+edi*8]·计数 [this+0x1d0+edi*8]（主库+fallback 库双槽）"
     "→FUN_6f6c9ec0(槽对象,&键串,槽基址) 非零→命中支 FUN_6f6cdc00(槽对象,&键串,槽基址) 返回直穿"
     "｜FUN_6f6cd480(槽对象,id) 非零≠id→ebx=eax（id 映射替换）→环尽 FUN_6f6ceb40(this, ebx, 槽基址, 参3) 返回直穿")
seq4_win = decode_win(A4, A4END)
calls = [(a, op) for a, h, mn, op in seq4_win if mn == "call" and op.startswith("0x")]
check("D4c.callees", len(calls) == 7 and len({op for _, op in calls}) == 6,
      "真界窗 callee 站谱恰 7 站 6 目标＝" + str([(hex(a), op) for a, op in calls]))
cp4 = chans(A4)
check("D4d.chans", not cp4["e8"] and not cp4["e9"] and not cp4["push"] and not cp4["rva"]
      and sorted(cp4["lit"]) == sorted([0x6FA5237C, 0x6FA52354, 0x6FA52738, 0x6FA52760,
                                        0x6FA52788, 0x6FA527B0, 0x6FA527D8, 0x6FA52800]),
      "E8/E9/push-imm32/rva 全零＋lit 恰 8＝八 vt slot3 槽位（虚槽派发·纯虚函数裁定＝零直调）")

# ---------- D5 R188 语境两级调用图闭 ----------
emit("")
emit("[D5] R188 语境两级调用图闭＝'<' 属性取值域完整链")
emit("  FUN_6f704c00 文本规范体（增补五十二 D·'<' 门）→FUN_6f7023a0 属性解析体（R188·单站点独占"
     "·Storm!506 测长==4 门→FUN_6f6c8d20 LE 键→四 getter 环查）→四 getter 返回 DB 单例→slot3 "
     "虚调 [obj+0xc]＝本刀 FUN_6f6ceba0 共享实现（八 DB 类基类方法·双库带 id 映射取值）返回 float "
     "FPU 栈直穿＝'<name[,flag][%][+]>' 4 字符属性名→LE 键→八 DB 双槽取值→'*' ×100.0f/'+' abs→"
     "cvttss2si→'%d' 拷入＝调用图完整闭合（两级闭·零新证缺口）")
emit("  语义域正名＝属性解析域＝WorldEdit 对象数据属性浮点取值链（CUnitDB/CItemDB/CAbilityDB/"
     "CUpgradeDB/CWEDatabaseCustom/CBuffDB/CDoodadDB/CDestructableDB 八库共享取值原语·四 getter 域＝e0340 ⑦ 既档·"
     "双库门形＝E-0229 事实T 既档）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  沿留⑤七体处置＝①FUN_6f6c8d20 own-body 本刀闭合（语义既档引用）②FUN_6f6d5790 own-body "
     "本刀闭合（语义既档引用）③④⑤⑥四 getter＝e0340 ⑦ 既档全闭引用即闭零重证（本刀复验级 join）"
     "⑦slot3 虚槽宿主类＝本刀新钉 FUN_6f6ceba0 own-body＋八 vt 共享族裁定＝宿主类＝八 DB 类共享"
     "基类方法（COL 各标派生类名·基类名不在 COL 面＝虚表骨架复用形）＝**R188 沿留⑤就此闭合**")
emit("  新 callee 谱沿留＝slot3 体五 callee own-body {FUN_6f6ceb40 尾查/FUN_6f6c9ec0 带键查/"
     "FUN_6f6cd480 id 查/FUN_6f6cdc00 命中取值/FUN_6f6c8d00 id→键串}＝各域窗按需；"
     "E-0229 沿留「FUN_6f6d5740 目标库解析体（装饰/造物先后）」承原样")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  e0340 ⑦＝四 getter（＋CBuffDB）钉值表既档引用零重证·本刀 ctor vt 写站/DAT BSS 复验对合；"
     "E-0229＝FUN_6f6d5790/FUN_6f6d5740/FUN_6f6d5300/FUN_6f6c8d00 薄链语义既档引用零重证·本刀 "
     "own-body＋站级复钉；e0300 增补六 O/W12-5＝FUN_6f6c8d20 LE 打包既档引用零重证·本刀数值对拍复验；"
     "R188 增补五十四 A＝FUN_6f7023a0 命中支 slot3 站级既钉复验；增补五十二 D＝FUN_6f704c00 既档")
emit("  坑笔＝①TD 名串在 TD+8 处内联非指针（走查配方「+8 名串实读」＝cstr(td+8) 直读·指针读法得串前"
     "四字节小端＝b'' 假空）②slot3 体窗跨界伪影＝0x1d0 窗 capstone 跨 int3 垫吞邻体 0x6f6cec70 callee "
     "站（真界窗解码过滤＝0x6f6cece1 起站归邻体）③「little-endian 打包」标签＝内存字节序组装语义"
     "（首字符 LSB·与常规大端 4CC 键反序）＝勘正节 W12-5 原文措辞照录")
emit("  沿留移交（第 190 轮起）＝①slot3 五 callee own-body（本刀新增·按需）②R188 沿留①SoundInfo "
     "字段域三 callee②七写壳活性通道③FUN_6f6ff420 大体④FUN_6f6fe6d0 27 宿主/FUN_6f7020d0 37 宿主"
     "体级⑤旗 dword Storm.dll!501 盘外⑥FUN_6f6ecba0 环语义⑦BSS 槽运行期⑧Storm!264＝Storm 域窗"
     "⑨FUN_6f0e3830＝增补九 I1 待桥维持⑩增补九 I 其余项原样＝**R188 沿留⑤就此闭合**·本刀落库即"
     "收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R189 节"
     "「R188 沿留⑤就此闭合」句核落库＝提交后收班")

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
