# -*- coding: utf-8 -*-
"""RENDER-SIFLD3-EV 探针（render worldrender 线·R194 沿留②③）：SoundDB 记录容器原语族五体
own-body＝FUN_6f6e3480 SoundDBFile 数组精确重建体（130B/48·Storm!405+movdqu 50B 环·exact-fit）
＋FUN_6f6dfc10 SoundDBEntry 数组扩容体（241B/88·Storm!405/401·收缩清理环+条目搬移 FUN_6f6c0970）
＋FUN_6f6dfd10 SoundDBFile 数组扩容体（155B/58·纯块拷贝形）＋FUN_6f6c6b50/FUN_6f6c6b90 粒度解析
孪生对 own-body（57B/21×2·字节全等机器断言·floor-pow2 clamp 模型对拍）＝'.?AUSoundDBEntry@@'
0x104 条目记录类名新钉。

用法：
  python -I evidence/parsers/probe_render_sifld3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sifld3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sifld3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝五体 own-body 全库零在档：命中均＝R192/R194 增补五十八/六十站级定性＝空洞成立。
零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、
零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sifld3-ev.txt")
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


def cstr(va, maxn=120):
    o = va2off(secs, va)
    if o is None:
        return None
    e = data.find(b"\0", o, o + maxn)
    return data[o:e].decode("utf-8", "replace") if e > o else ""


def resolve_thunk(thunk_va):
    ins = list(md.disasm(rb(thunk_va, 8), thunk_va))
    if not ins or ins[0].mnemonic != "jmp" or not ins[0].op_str.startswith("dword ptr ["):
        return None
    slot = int(ins[0].op_str[len("dword ptr ["):-1], 16)
    e = struct.unpack_from("<I", data, 0x3C)[0]
    opt = e + 24
    dd_imp = base + struct.unpack_from("<I", data, opt + 104)[0]
    o = va2off(secs, dd_imp)
    i = 0
    while True:
        oft, _tds, _fwd, namerva, ft = struct.unpack_from("<IIIII", data, o + 20 * i)
        if namerva == 0:
            break
        dll = cstr(base + namerva)
        tbl = oft if oft else ft
        j = 0
        while True:
            v = struct.unpack_from("<I", data, va2off(secs, base + tbl + 4 * j))[0]
            if v == 0:
                break
            if base + ft + 4 * j == slot:
                if v & 0x80000000:
                    return (dll, v & 0xFFFF)
                return (dll, cstr(base + v + 2))
            j += 1
        i += 1
    return None


# ---------- S1 thunk 序号＋类名串定谳 ----------
emit("")
emit("[S1] thunk 序号＋类名串定谳（Storm.dll 按序号导入·DD 存无基址 RVA＋base 还原·机器读）")
for t, want in ((0x6F120628, 401), (0x6F12062E, 405)):
    r = resolve_thunk(t)
    ok = bool(r) and r[0] == "Storm.dll" and r[1] == want
    emit(f"  thunk {t:#x} → Storm.dll!{r[1] if r else '?'}{'' if ok else '  (期望 ' + str(want) + ')'}")
    check(f"S1.thunk_{t:#x}", ok, f"Storm!{want}（e0279:371 既档同读·405=realloc/401=realloc 败回落 fresh alloc）"
          if ok else "漂移")
k1, k2 = cstr(0x6FBB2BA8), cstr(0x6FBB2B8C)
check("S1.type_names", k1 == ".?AUSoundDBEntry@@" and k2 == ".?AUSoundDBFile@@",
      f"0x6fbb2ba8={k1!r}（0x104 条目记录数组类名＝本刀新钉）·0x6fbb2b8c={k2!r}（50B 文件名记录既档）")

# ---------- D1 FUN_6f6e3480 own-body＝SoundDBFile 数组精确重建体 ----------
emit("")
emit("[D1] FUN_6f6e3480 own-body 全形＝SoundDBFile 数组精确重建体（R194 沿留②·零既档空洞补钉）")
A1, A1END = 0x6F6E3480, 0x6F6E3502
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.extent", A1END - A1 == 130 and len(seq1) == 48,
      f"[{hex(A1)},{hex(A1END)}) 130B/{len(seq1)} 条·push ebp/ebx/esi＋环内 edi 帧·单出口 ret 8 "
      "@0x6f6e34ff·尾垫 14 int3 后邻体 0x6f6e3510 族")
bad1 = pins(A1, A1END, {
    0x6F6E348D: ("mov", "dword ptr [esi], ebx"),              # [容器+0]=新计数
    0x6F6E3495: ("je", "0x6f6e34f9"),                         # 旧空∧新零→快路尾
    0x6F6E349B: ("imul", "eax, ebx, 0x32"),                   # 新容量×0x32
    0x6F6E349E: ("push", hex(0x6FBB2B8C)),                    # '.?AUSoundDBFile@@'
    0x6F6E34A5: ("call", hex(0x6F12062E)),                    # Storm!405 realloc
    0x6F6E34AA: ("mov", "dword ptr [esi + 8], eax"),          # 新基落位
    0x6F6E34C7: ("movdqu", "xmm0, xmmword ptr [edx + ebx]"),  # 源数组逐记录拷
    0x6F6E34E6: ("mov", "cx, word ptr [edx + ebx + 0x30]"),   # 尾 2B（0x30..0x32）
    0x6F6E34EF: ("add", "edx, 0x32"),                         # 记录步进
    0x6F6E34F9: ("mov", "dword ptr [esi + 4], ebx"),          # [容器+4]=新计数
    0x6F6E34FF: ("ret", "8"),                                 # 单出口
})
check("D1b.pins", not bad1, "关键站钉值全符" if not bad1 else "漂移站 " + hl(bad1))
emit("  协议定谳＝thiscall (ecx=esi=SoundDBFile 容器 {+0/+4/+8}, 栈 [ebp+8]=新计数 ebx/[ebp+0xc]="
     "源数组)·ret 8＝[容器+0]=新计数→旧空∧新零快路→Storm!405 realloc(旧基, 新计数*0x32, "
     "'.?AUSoundDBFile@@', -2, 0)→[容器+8]=新基→逐记录 movdqu×3+word 0x30..0x32（50B/记录）自源"
     "数组搬运→[容器+4]=新计数＝**数组精确重建体（容量=计数 exact-fit·{+0,+4} 双写）**＝R194 工厂"
     "摘要搬运（FUN_6f6c3710 子数组重建站）callee own-body 闭")

# ---------- D2 FUN_6f6dfc10 own-body＝SoundDBEntry 数组扩容体 ----------
emit("")
emit("[D2] FUN_6f6dfc10 own-body 全形＝SoundDBEntry 数组扩容体（R194 沿留③·零既档空洞补钉·"
     "收缩清理环＋条目搬移 FUN_6f6c0970）")
A2, A2END = 0x6F6DFC10, 0x6F6DFD01
seq2 = dis_dump(A2, A2END, "D2")
check("D2a.extent", A2END - A2 == 241 and len(seq2) == 88,
      f"[{hex(A2)},{hex(A2END)}) 241B/{len(seq2)} 条·push ebp/ecx/ebx/esi/edi 帧·单出口 ret 4 "
      "@0x6f6dfcfe·尾垫 15 int3 后邻体 0x6f6dfd10（grow32 姊妹）")
bad2 = pins(A2, A2END, {
    0x6F6DFC24: ("cmp", "eax, dword ptr [ebx + 4]"),          # 新容量 vs 计数（收缩门）
    0x6F6DFC29: ("imul", "eax, eax, 0x104"),                  # 条目步长 0x104
    0x6F6DFC2F: ("add", "eax, 0xc4"),                         # +0xc4 子数组指针域
    0x6F6DFC46: ("call", hex(0x6F1205CE)),                    # Storm!403 被缩条目子数组释放
    0x6F6DFC5D: ("push", "0x10"),                             # realloc 对齐 0x10
    0x6F6DFC5F: ("imul", "esi, eax, 0x104"),
    0x6F6DFC67: ("push", hex(0x6FBB2BA8)),                    # '.?AUSoundDBEntry@@'
    0x6F6DFC6C: ("mov", "dword ptr [ebx], eax"),              # [容器]=新容量
    0x6F6DFC70: ("call", hex(0x6F12062E)),                    # Storm!405 realloc
    0x6F6DFC78: ("test", "eax, eax"),
    0x6F6DFC85: ("call", hex(0x6F120628)),                    # Storm!401 fresh alloc 回落
    0x6F6DFC97: ("cmovb", "edi, dword ptr [ebp + 8]"),        # min(计数, 新容量)
    0x6F6DFCC1: ("call", hex(0x6F6C0970)),                    # 条目搬移构造体（新条目, 旧条目）
    0x6F6DFCD6: ("call", hex(0x6F1205CE)),                    # 旧条目子数组释放
    0x6F6DFCF3: ("call", hex(0x6F1205CE)),                    # 旧块整体释放
    0x6F6DFCFE: ("ret", "4"),                                 # 单出口
})
check("D2b.pins", not bad2, "关键站钉值全符" if not bad2 else "漂移站 " + hl(bad2))
emit("  协议定谳＝thiscall (ecx=ebx=SoundDBEntry 容器, 栈 [ebp+8]=新容量)·ret 4＝新容量<计数→"
     "**收缩清理环**：[旧基+i*0x104+0xc4] 子数组指针非零→Storm!403 释放（'.?AUSoundDBFile@@'）→"
     "Storm!405 realloc(旧基, 新容量*0x104, **'.?AUSoundDBEntry@@' 0x6fbb2ba8**, -2, 0x10)→"
     "[容器]=新容量·[容器+8]=新基｜realloc 败→**Storm!401 fresh alloc 回落**（e0279:371 既档同读"
     "）→fresh 支：min(计数,新容量) 环 FUN_6f6c0970(ecx=新条目, 栈=旧条目) 逐条目搬移→旧条目子数组"
     "Storm!403 释放→旧块 Storm!403 释放（'.?AUSoundDBEntry@@'）＝**SoundDBEntry 0x104 条目数组扩"
     "容体（收缩带子数组级清理·扩容带搬移回落）**")

# ---------- D3 FUN_6f6dfd10 own-body＝SoundDBFile 数组扩容体 ----------
emit("")
emit("[D3] FUN_6f6dfd10 own-body 全形＝SoundDBFile 数组扩容体（R194 沿留③·零既档空洞补钉·纯块拷贝形）")
A3, A3END = 0x6F6DFD10, 0x6F6DFDAB
seq3 = dis_dump(A3, A3END, "D3")
check("D3a.extent", A3END - A3 == 155 and len(seq3) == 58,
      f"[{hex(A3)},{hex(A3END)}) 155B/{len(seq3)} 条·push ebx/esi/edi 帧·单出口 ret 4 "
      "@0x6f6dfda8·尾垫 6 int3 后邻体 0x6f6dfdb0 族")
bad3 = pins(A3, A3END, {
    0x6F6DFD1B: ("imul", "esi, eax, 0x32"),                   # 新容量×0x32
    0x6F6DFD22: ("push", hex(0x6FBB2B8C)),                    # '.?AUSoundDBFile@@'
    0x6F6DFD2C: ("mov", "dword ptr [edi], eax"),              # [容器]=新容量
    0x6F6DFD2E: ("call", hex(0x6F12062E)),                    # Storm!405 realloc
    0x6F6DFD43: ("call", hex(0x6F120628)),                    # Storm!401 fresh alloc 回落
    0x6F6DFD55: ("cmovb", "esi, dword ptr [ebp + 8]"),        # min(计数, 新容量)
    0x6F6DFD67: ("movdqu", "xmm0, xmmword ptr [edx + ebx]"),  # 旧块逐记录拷
    0x6F6DFD8F: ("add", "edx, 0x32"),
    0x6F6DFD9F: ("call", hex(0x6F1205CE)),                    # 旧块释放
    0x6F6DFDA8: ("ret", "4"),                                 # 单出口
})
check("D3b.pins", not bad3, "关键站钉值全符" if not bad3 else "漂移站 " + hl(bad3))
emit("  协议定谳＝thiscall (ecx=edi=SoundDBFile 容器, 栈 [ebp+8]=新容量)·ret 4＝Storm!405 realloc"
     "(旧基, 新容量*0x32, '.?AUSoundDBFile@@', -2, 0)→[容器]=新容量·[容器+8]=新基｜败→Storm!401 "
     "fresh→min(计数,新容量) 环 movdqu×3+word 逐 50B 拷贝→旧块 Storm!403 释放＝**SoundDBFile 数组"
     "扩容体（纯块拷贝·无 per-entry 内部指针清理——50B 记录零内部指针＝与 D2 结构差对合）**")

# ---------- D4/D5 粒度解析孪生对 ----------
emit("")
emit("[D4] FUN_6f6c6b50 own-body 全形＝粒度解析体（R194 沿留③·零既档空洞补钉）")
A4, A4END = 0x6F6C6B50, 0x6F6C6B89
seq4 = dis_dump(A4, A4END, "D4")
check("D4a.extent", A4END - A4 == 57 and len(seq4) == 21,
      f"[{hex(A4)},{hex(A4END)}) 57B/{len(seq4)} 条·双出口 ret 4（0x6f6c6b76 <8 支/0x6f6c6b86 "
      "≥8 支）·尾垫 7 int3 后邻体 FUN_6f6c6b90（字节全等孪生）")
bad4 = pins(A4, A4END, {
    0x6F6C6B56: ("cmp", "eax, 8"),                            # ≥8 门
    0x6F6C6B59: ("jae", "0x6f6c6b79"),
    0x6F6C6B5E: ("and", "ecx, eax"),                          # 最低位隔离环（eax&=eax-1）
    0x6F6C6B72: ("cmovb", "eax, ecx"),                        # clamp ≥1
    0x6F6C6B76: ("ret", "4"),                                 # <8 支（不落 [+0xc]）
    0x6F6C6B79: ("mov", "dword ptr [ecx + 0xc], 8"),          # ≥8 支：[+0xc]=8 落位
    0x6F6C6B80: ("mov", "eax, 8"),
    0x6F6C6B86: ("ret", "4"),                                 # ≥8 支
})
check("D4b.pins", not bad4, "关键站钉值全符" if not bad4 else "漂移站 " + hl(bad4))
emit("  协议定谳＝thiscall (ecx=容器, 栈 [ebp+8]=请求值)·ret 4＝请求 ≥8→[ecx+0xc]=8 落位返 8｜"
     "<8→最低位隔离环（ repeatedly eax&=eax-1 至单比特）→clamp ≥1 返回（**floor-pow2 取整·不落 "
     "[+0xc]**＝调用方按返回值作除数每次重询）＝**容量粒度解析体（cap 8·floor-pow2）**")
emit("")
emit("[D5] FUN_6f6c6b90 own-body 全形＝粒度解析体·孪生第二实例（R194 沿留③·零既档空洞补钉）")
A5, A5END = 0x6F6C6B90, 0x6F6C6BC9
seq5 = dis_dump(A5, A5END, "D5")
check("D5a.extent", A5END - A5 == 57 and len(seq5) == 21,
      f"[{hex(A5)},{hex(A5END)}) 57B/{len(seq5)} 条·双出口 ret 4·与 FUN_6f6c6b50 同构")
bad5 = pins(A5, A5END, {
    0x6F6C6B96: ("cmp", "eax, 8"),
    0x6F6C6B99: ("jae", "0x6f6c6bb9"),
    0x6F6C6B9E: ("and", "ecx, eax"),
    0x6F6C6BB2: ("cmovb", "eax, ecx"),
    0x6F6C6BB6: ("ret", "4"),
    0x6F6C6BB9: ("mov", "dword ptr [ecx + 0xc], 8"),
    0x6F6C6BC0: ("mov", "eax, 8"),
    0x6F6C6BC6: ("ret", "4"),
})
check("D5b.pins", not bad5, "关键站钉值全符" if not bad5 else "漂移站 " + hl(bad5))
b50, b90 = rb(A4, 57), rb(A5, 57)
check("D5c.twin_bytes", b50 == b90,
      "孪生字节全等机器断言＝57B/57B 逐字节恒等（FUN_6f6c6b50≡FUN_6f6c6b90·COMDAT/模板双实例形"
      "＝e0231「59B 字节全等孪生对」同族记法·dc280/dc320 各挂其一无共享）"
      if b50 == b90 else f"字节差 {sum(1 for x, y in zip(b50, b90) if x != y)} 处")

# ---------- D6 粒度语义模型对拍（指令级转写模型·数值 pin） ----------
emit("")
emit("[D6] 粒度语义模型对拍＝floor-pow2 clamp（指令级转写·数值 pin 防漂移）")


def gran_model(req):
    if req >= 8:
        return 8
    eax = req
    while True:
        ecx = (eax - 1) & eax
        if ecx == 0:
            break
        eax = ecx
    return max(eax, 1)


samples = {1: 1, 2: 2, 3: 2, 4: 4, 5: 4, 6: 4, 7: 4, 8: 8, 9: 8, 16: 8, 100: 8, 0: 1}
got = {k: gran_model(k) for k in samples}
check("D6.model_pins", got == samples,
      f"floor-pow2 clamp 模型读数全符 {got}（req≥8→8 cap／req<8→floor-pow2／req=0→clamp 1·"
      "指令级转写模型静态推导·非执行对拍）" if got == samples else f"漂移 {got}")

# ---------- D7 语境闭环＝容器原语族服务面复验 ----------
emit("")
emit("[D7] 容器原语族服务面复验（R192/R194 既钉站级）")
badd = pins(0x6F6DC280, 0x6F6DC315, {
    0x6F6DC296: ("call", hex(0x6F6C6B50)),                    # dc280 粒度（Entry 带）
    0x6F6DC2AE: ("call", hex(0x6F6DFC10)),                    # dc280 扩容 0x104
})
badd2 = pins(0x6F6DC320, 0x6F6DC363, {
    0x6F6DC336: ("call", hex(0x6F6C6B90)),                    # dc320 粒度（File 带）
    0x6F6DC34E: ("call", hex(0x6F6DFD10)),                    # dc320 扩容 0x32
})
badd3 = pins(0x6F6C3710, 0x6F6C37E7, {
    0x6F6C3790: ("call", hex(0x6F6E3480)),                    # c3710 子数组重建
})
check("D7.service_pins", not badd and not badd2 and not badd3,
      "七站全符＝dc280→{gran50, grow104}·dc320→{gran90, grow32}·c3710→{rebuild3480}＝两带容器"
      "（Entry 0x104/File 0x32）各成闭环·互不共享粒度/扩容实例" if not (badd or badd2 or badd3)
      else f"漂移 {hl(badd + badd2 + badd3)}")
emit("  类属定谳＝0x104 条目记录数组='.?AUSoundDBEntry@@'（0x6fbb2ba8 本刀新钉·R192/R194 布局图"
     "类名补钉＝SoundInfo 条目对象类属 SoundDBEntry）＋0x32 文件名记录数组='.?AUSoundDBFile@@'"
     "（0x6fbb2b8c 既档）＝SoundDB 两级记录类名闭")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R194 沿留②③五体处置＝①FUN_6f6e3480 本刀新钉（130B/48·零既档空洞补钉）②FUN_6f6dfc10 本刀"
     "新钉（241B/88）③FUN_6f6dfd10 本刀新钉（155B/58）④FUN_6f6c6b50 本刀新钉（57B/21）⑤FUN_6f6c6b90"
     " 本刀新钉（57B/21·孪生字节全等）＝**R194 沿留②③就此闭合**（沿留① e0302 桶表域窗·④写方域窗"
     "·⑤姊妹体按需＝域避让/按需不自取）")
emit("  新钉＝'.?AUSoundDBEntry@@' 0x6fbb2ba8＝0x104 条目记录数组类名（SoundDBEntry 类属定谳·"
     "R192/R194 布局图类名补钉）＋FUN_6f6c0970 站级＝条目搬移构造体（head 同域集拷贝形 [+0]/[+4]+"
     "movdqu [+8]+0x19 环＝条目布局域复验·体级沿留）＋Storm!401 fresh alloc 回落 thunk 0x6f120628"
     "（e0279:371 既档同读复验）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  e0279:371＝TSExplicitList 包装布局＋Storm!405 realloc/Storm!401 回落既档同读零重证；"
     "e0302＝桶表管理五件套域既档 join（FUN_6f6d4f00/6f6de9d0 引擎族·本刀零触碰）；e0231＝59B 字"
     "节全等孪生对同族记法 join（57B 粒度孪生对）；R192 增补五十八/R194 增补六十＝工厂语境＋容器站"
     "级既钉复验")
emit("  沿留移交（第 196 轮起）＝①FUN_6f6c0970 own-body（条目搬移构造体·本刀 head 站级·体级按需）"
     "②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形（e0302 桶表域窗承原样）③R194 沿留④条目记"
     "录 {+0xb8 来源}/{+0xcc..+0xf8 尾块}写方（写方域窗承原样）④R194 沿留⑤三处同族姊妹体（按需承"
     "原样）⑤R192 沿留①③–⑦承原样（6f17 族四件/Storm!504·288·503 三原语/两 thunk 序号/14 字段环"
     "余十键）⑥R193 节沿留①–④承原样⑦R191 沿留②–⑤＋R190 沿留③–⑪＋E-0229「FUN_6f6d5740 目标库"
     "解析体」承原样＝**R194 沿留②③就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索"
     "锚：本刀按提交哈希（本提交）或台账 R195 节「R194 沿留②③就此闭合」句核落库＝提交后收班")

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
