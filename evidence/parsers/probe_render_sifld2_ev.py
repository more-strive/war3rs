# -*- coding: utf-8 -*-
"""RENDER-SIFLD2-EV 探针（render worldrender 线·R192 沿留②）：工厂协作体六件 own-body＝
FUN_6f6de9d0 容器哈希查重体（114B/50 三出口）＋FUN_6f6dc320 SoundDBFile 槽分配体（67B/32·
stride 0x32）＋FUN_6f6dcae0 容器哈希登记体（94B/38·Storm!590+6f6d4f00+Storm!403/507）＋
FUN_6f6dc280 条目记录槽分配体（149B/43·stride 0x104·七域内联清零）＋FUN_6f6c3710 摘要块搬运体
（215B/61·local→entry 0x104 全形）＋FUN_6f6c0a80 局部对象七域清零 ctor（73B/9）。

用法：
  python -I evidence/parsers/probe_render_sifld2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sifld2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sifld2_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝六体 own-body 全库零在档：命中均＝R192 增补五十八站级定性＋沿留措辞＋storm590
caller AGREE 行＝空洞成立。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe
启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sifld2-ev.txt")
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


# ---------- S1 thunk 序号定谳（DD 存无基址 RVA＝+image base 后解析·机器读） ----------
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


emit("")
emit("[S1] thunk 序号定谳表（Storm.dll 按序号导入·jmp 跳板机器解析·DD 存无基址 RVA＋base 还原）")
THUNKS = [0x6F120694, 0x6F120682, 0x6F120688, 0x6F12062E, 0x6F1205CE]
IAT_WANT = {0x6F120694: 590, 0x6F120682: 509, 0x6F120688: 507, 0x6F12062E: 405, 0x6F1205CE: 403}
iat_ok = True
for t in THUNKS:
    r = resolve_thunk(t)
    want = IAT_WANT[t]
    ok = bool(r) and r[0] == "Storm.dll" and r[1] == want
    iat_ok = iat_ok and ok
    emit(f"  thunk {t:#x} → Storm.dll!{r[1] if r else '?'}"
         f"{'  (期望 ' + str(want) + ')' if not ok else ''}")
check("S1.iat_ordinals", iat_ok,
      "五跳板序号全符 {590=哈希,509=串比对,507=串复制,405=realloc,403=释放}·590/509/507＝"
      "e0039/e0134/e0221/e0279/e0283/e0302 解名家族既档同读·405＝e0279:371 realloc 既档同读"
      if iat_ok else "序号漂移见上表")

# ---------- D1 FUN_6f6de9d0 own-body＝容器哈希查重体 ----------
emit("")
emit("[D1] FUN_6f6de9d0 own-body 全形＝容器哈希查重体（R192 沿留②·零既档空洞补钉）")
A1, A1END = 0x6F6DE9D0, 0x6F6DEA42
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.extent", A1END - A1 == 114 and len(seq1) == 50,
      f"[{hex(A1)},{hex(A1END)}) 114B/{len(seq1)} 条·push ebp/ebx＋环内 esi/edi 帧·三出口 ret 4"
      "（0x6f6de9e0 掩码未建/0x6f6dea36 环尽/0x6f6dea3f 命中）·尾垫 14 int3 后邻体 0x6f6dea40 族")
bad1 = pins(A1, A1END, {
    0x6F6DE9D6: ("cmp", "dword ptr [ebx + 0x24], -1"),       # 哈希掩码未初始化门
    0x6F6DE9DC: ("xor", "eax, eax"),
    0x6F6DE9E0: ("ret", "4"),                                 # 出口A 掩码未建→0
    0x6F6DE9E8: ("call", hex(0x6F120694)),                    # Storm!590 哈希
    0x6F6DE9F1: ("and", "ecx, dword ptr [ebx + 0x24]"),       # 桶索引=hash&掩码
    0x6F6DE9FA: ("mov", "esi, dword ptr [ecx + edx*4 + 8]"),  # 桶 [bucket+8] 链头
    0x6F6DEA02: ("cmp", "dword ptr [esi], edi"),              # 节点 [+0] 哈希比对
    0x6F6DEA0B: ("push", "dword ptr [ebp + 8]"),
    0x6F6DEA0E: ("push", "dword ptr [esi + 0x14]"),           # 节点 [+0x14] 名
    0x6F6DEA11: ("call", hex(0x6F120682)),                    # Storm!509 串比对
    0x6F6DEA16: ("test", "eax, eax"),
    0x6F6DEA18: ("je", "0x6f6dea39"),                         # 命中支
    0x6F6DEA25: ("mov", "eax, dword ptr [eax + ecx*4]"),      # 桶走查重载 [bucket+0]
    0x6F6DEA28: ("mov", "esi, dword ptr [eax + esi + 4]"),    # 链步进 [+4] 域
    0x6F6DEA2E: ("jg", "0x6f6dea02"),
    0x6F6DEA32: ("xor", "eax, eax"),
    0x6F6DEA36: ("ret", "4"),                                 # 出口B 环尽→0
    0x6F6DEA3A: ("mov", "eax, esi"),
    0x6F6DEA3F: ("ret", "4"),                                 # 出口C 命中→节点
})
check("D1b.pins", not bad1, "关键站钉值全符" if not bad1 else "漂移站 " + hl(bad1))
emit("  协议定谳＝thiscall (ecx=ebx=哈希容器 {+0x24 掩码,+0x1c 桶表}, 栈 [ebp+8]=名)·ret 4＝"
     "[ebx+0x24]==-1→0｜Storm!590(name) 哈希→桶索引=hash&掩码→[桶表+idx*12+8] 链头（桶 stride "
     "0xc）→链环：节点 [+0]==hash 且 Storm!509([节点+0x14], name, 0x7fffffff)==0→返回节点｜步进 "
     "esi=[桶[+0]重载+esi+4]（+4 链域·带符号 jg）→环尽→0＝**容器按名查重·命中返节点/未中返 0**"
     "（桶表引擎＝e0302「桶表管理五件套」域既档 join·引擎内部 vt 节点分配/偏移寻址形归其域窗）")

# ---------- D2 FUN_6f6dc320 own-body＝SoundDBFile 槽分配体 ----------
emit("")
emit("[D2] FUN_6f6dc320 own-body 全形＝SoundDBFile 槽分配体（R192 沿留②·零既档空洞补钉）")
A2, A2END = 0x6F6DC320, 0x6F6DC363
seq2 = dis_dump(A2, A2END, "D2")
check("D2a.extent", A2END - A2 == 67 and len(seq2) == 32,
      f"[{hex(A2)},{hex(A2END)}) 67B/{len(seq2)} 条·push esi/edi 帧·单出口裸 ret @0x6f6dc362"
      "·尾垫 13 int3 后邻体 0x6f6dc370（同族姊妹分配体不转录）")
bad2 = pins(A2, A2END, {
    0x6F6DC324: ("mov", "edi, dword ptr [esi + 4]"),          # 计数
    0x6F6DC328: ("cmp", "edi, dword ptr [esi]"),              # 容量门
    0x6F6DC32C: ("mov", "ecx, dword ptr [esi + 0xc]"),        # 粒度
    0x6F6DC336: ("call", hex(0x6F6C6B90)),                    # 粒度解析（pow2 取整·[+0xc] 落位）
    0x6F6DC34E: ("call", hex(0x6F6DFD10)),                    # 扩容 0x32 带
    0x6F6DC356: ("imul", "eax, ecx, 0x32"),                   # 步长 0x32
    0x6F6DC35B: ("mov", "dword ptr [esi + 4], ecx"),          # 计数++
    0x6F6DC35E: ("add", "eax, dword ptr [esi + 8]"),          # 基+idx*0x32
    0x6F6DC362: ("ret", ""),                                  # 裸 ret 单出口
})
check("D2b.pins", not bad2, "关键站钉值全符" if not bad2 else "漂移站 " + hl(bad2))
emit("  协议定谳＝thiscall (ecx=esi=槽容器 {+0 容量,+4 计数,+8 基,+0xc 粒度}＝e0279:371 "
     "TSExplicitList 包装既档同布局 join)·无栈参·返回 eax=新记录址＝计数+1>容量→粒度零→"
     "FUN_6f6c6b90 pow2 取整→FUN_6f6dfd10 扩容→eax=[基+计数*0x32]·计数++ 返回＝**SoundDBFile "
     "50B 文件名记录槽分配体（零清零·名字由调用方 Storm!501 拷入）**")

# ---------- D3 FUN_6f6dcae0 own-body＝容器哈希登记体 ----------
emit("")
emit("[D3] FUN_6f6dcae0 own-body 全形＝容器哈希登记体（R192 沿留②·零既档空洞补钉·Storm!507 "
     "尾段新钉＝R192 站级「403 释放」读法精化）")
A3, A3END = 0x6F6DCAE0, 0x6F6DCB3E
seq3 = dis_dump(A3, A3END, "D3")
check("D3a.extent", A3END - A3 == 94 and len(seq3) == 38,
      f"[{hex(A3)},{hex(A3END)}) 94B/{len(seq3)} 条·push ebp/ebx/esi/edi 帧·单出口 ret 0xc "
      "@0x6f6dcb3b·尾垫 2 int3 后邻体 0x6f6dcb40（同族登记变体不转录）")
bad3 = pins(A3, A3END, {
    0x6F6DCAEC: ("call", hex(0x6F120694)),                    # Storm!590 哈希
    0x6F6DCAFC: ("call", hex(0x6F6D4F00)),                    # 桶插入/节点定位（e0302 join）
    0x6F6DCB03: ("mov", "dword ptr [edi], esi"),              # 节点 [+0]=哈希
    0x6F6DCB05: ("mov", "eax, dword ptr [edi + 0x14]"),       # 旧值
    0x6F6DCB08: ("cmp", "eax, ebx"),                          # 同名同指针快路
    0x6F6DCB1D: ("call", hex(0x6F1205CE)),                    # Storm!403 旧值释放（stpl.h 行 0xad7）
    0x6F6DCB2D: ("call", hex(0x6F120688)),                    # Storm!507 新值串复制（行 0xad8）
    0x6F6DCB32: ("mov", "dword ptr [edi + 0x14], eax"),       # 新值登记
    0x6F6DCB35: ("mov", "eax, edi"),                          # 返回节点
    0x6F6DCB3B: ("ret", "0xc"),                               # 单出口
})
check("D3b.pins", not bad3, "关键站钉值全符" if not bad3 else "漂移站 " + hl(bad3))
emit("  协议定谳＝thiscall (ecx=edi=哈希容器, 栈 [ebp+8]=名→ebx/[ebp+0xc]/[ebp+0x10])·ret 0xc＝"
     "Storm!590(name) 哈希→FUN_6f6d4f00(容器, 哈希, 参2, 参3) 桶插入/节点定位（[esi+0x24]==-1→"
     "0x6f6d3d90 惰建·0x6f6db9b0 rehash 触发·vt+4 节点分配＝e0302 桶表域既档 join）→[节点]=哈希→"
     "旧值 [节点+0x14]：==新名指针跳过（同串快路）｜非零→Storm!403(旧, stpl.h 0x6f9518fc, 0xad7, "
     "0) 释放→Storm!507(新名)（thunk 0x6f120688·行 0xad8）复制→[节点+0x14]=新串＝**容器按名登记"
     "（哈希插入＋旧值释放＋新值串复制）**")

# ---------- D4 FUN_6f6dc280 own-body＝条目记录槽分配体（stride 0x104·七域内联清零） ----------
emit("")
emit("[D4] FUN_6f6dc280 own-body 全形＝条目记录槽分配体（R192 沿留②·零既档空洞补钉·R192 站级"
     "「容量对齐 finalize」读法正名＝0x104 步长记录槽分配＋七域内联清零）")
A4, A4END = 0x6F6DC280, 0x6F6DC315
seq4 = dis_dump(A4, A4END, "D4")
check("D4a.extent", A4END - A4 == 149 and len(seq4) == 43,
      f"[{hex(A4)},{hex(A4END)}) 149B/{len(seq4)} 条·push esi/edi 帧·双出口裸 ret"
      "（0x6f6dc311 主尾/0x6f6dc314 基空 xor eax,eax 支）·尾垫 11 int3 后邻体 FUN_6f6dc320")
bad4 = pins(A4, A4END, {
    0x6F6DC284: ("mov", "edi, dword ptr [esi + 4]"),          # 计数
    0x6F6DC296: ("call", hex(0x6F6C6B50)),                    # 粒度解析姊妹
    0x6F6DC2AE: ("call", hex(0x6F6DFC10)),                    # 扩容 0x104 带
    0x6F6DC2B6: ("imul", "ecx, eax, 0x104"),                  # 步长 0x104
    0x6F6DC2C3: ("add", "ecx, dword ptr [esi + 8]"),          # 基+idx*0x104
    0x6F6DC2C7: ("je", "0x6f6dc312"),                         # 基空→0 支
    0x6F6DC2C9: ("mov", "dword ptr [ecx + 0xbc], 0"),         # 七域内联清零起
    0x6F6DC307: ("mov", "dword ptr [ecx + 0x100], 0"),        # 七域末
    0x6F6DC311: ("ret", ""),                                  # 主尾
    0x6F6DC312: ("xor", "eax, eax"),
    0x6F6DC314: ("ret", ""),                                  # 基空支
})
check("D4b.pins", not bad4, "关键站钉值全符" if not bad4 else "漂移站 " + hl(bad4))
emit("  协议定谳＝thiscall (ecx=esi=条目槽容器同 D2 布局)·返回 eax=新 0x104 记录址＝与 D2 同构"
     "扩容前奏（粒度姊妹 0x6f6c6b50/扩容 0x6f6dfc10）→ecx=[基+计数*0x104]·计数++·基空 xor eax,"
     "eax 返 0｜**新记录七域内联清零 {+0xbc/+0xc0/+0xc4/+0xc8/+0xf8/+0xfc/+0x100}**＝与 D6 ctor "
     "清零域集恒等（0x104 条目记录的 {+0xbc 子数组对象四域}＋{+0xcc..+0x104 56B 尾块末 12B}）＝"
     "**SoundInfo 条目记录（0x104 步长）槽分配体**")

# ---------- D5 FUN_6f6c3710 own-body＝摘要块搬运体 ----------
emit("")
emit("[D5] FUN_6f6c3710 own-body 全形＝摘要块搬运体（R192 沿留②·零既档空洞补钉·R192 站级「两 "
     "dword+0x32 拷贝」读法精化＝0x104 记录全形搬运）")
A5, A5END = 0x6F6C3710, 0x6F6C37E7
seq5 = dis_dump(A5, A5END, "D5")
check("D5a.extent", A5END - A5 == 215 and len(seq5) == 61,
      f"[{hex(A5)},{hex(A5END)}) 215B/{len(seq5)} 条·push ebp/ebx/esi/edi 帧·单出口 ret 4 "
      "@0x6f6c37e4·尾垫 9 int3 后邻体 0x6f6c37f0")
bad5 = pins(A5, A5END, {
    0x6F6C371F: ("sub", "esi, edi"),                          # 相对差基（src=dst+(src-dst)）
    0x6F6C3721: ("mov", "ecx, 0x32"),                         # 0x32 环（+8 名域）
    0x6F6C3740: ("mov", "edx, 0x64"),                         # 0x64 环（+0x3a 目录域）
    0x6F6C3757: ("mov", "edx, 0x19"),                         # 0x19 环（+0x9e 后缀域）
    0x6F6C376C: ("mov", "eax, dword ptr [ebx + 0xb8]"),
    0x6F6C3778: ("mov", "dword ptr [edi + 0xb8], eax"),       # +0xb8 dword 搬运
    0x6F6C3788: ("push", "dword ptr [esi + 8]"),
    0x6F6C3790: ("call", hex(0x6F6E3480)),                    # 子 SoundDBFile 数组重建
    0x6F6C3798: ("mov", "dword ptr [edi + 0xc8], eax"),       # 子对象粒度搬运
    0x6F6C37A0: ("movdqu", "xmm0, xmmword ptr [ebx + 0xcc]"),
    0x6F6C37C8: ("movdqu", "xmmword ptr [edi + 0xec], xmm0"),
    0x6F6C37D0: ("movq", "xmm0, qword ptr [ebx + 0xfc]"),
    0x6F6C37D8: ("movq", "qword ptr [edi + 0xfc], xmm0"),
    0x6F6C37E4: ("ret", "4"),                                 # 单出口
})
check("D5b.pins", not bad5, "关键站钉值全符" if not bad5 else "漂移站 " + hl(bad5))
emit("  协议定谳＝thiscall (ecx=edi=条目 0x104 记录〔D4 分配〕, 栈 [ebp+8]=ebx=工厂栈局部对象)·"
     "ret 4＝esi=ebx-edi 相对差基→[+0]/[+4] 双 dword＋[+8..0x3a) 0x32 名域环＋[+0x3a..0x9e) 0x64 "
     "目录域环＋[+0x9e..0xb7) 0x19 后缀域环→[+0xb8] dword→子数组对象 FUN_6f6e3480(条目+0xbc, "
     "[局部子+4] 计数, [局部子+8] 数组基) 重建（Storm!405 realloc·'.?AUSoundDBFile@@' 0x6fbb2b8c"
     "·movdqu 逐 16B 拷贝＝e0279:371 realloc 既档 join）＋[局部子+0xc] 粒度→条目+0xc8→movdqu×3＋"
     "movq ＝局部+0xcc..+0x104 56B 尾块搬运＝**工厂栈局部对象→条目记录 0x104 全形搬运体**"
     "（[局部+0xb8] 工厂体内零写方＝来源未裁定·观察注记沿留）")

# ---------- D6 FUN_6f6c0a80 own-body＝局部对象七域清零 ctor ----------
emit("")
emit("[D6] FUN_6f6c0a80 own-body 全形＝局部对象七域清零 ctor（R192 沿留②·零既档空洞补钉）")
A6, A6END = 0x6F6C0A80, 0x6F6C0AC9
seq6 = dis_dump(A6, A6END, "D6")
check("D6a.extent", A6END - A6 == 73 and len(seq6) == 9,
      f"[{hex(A6)},{hex(A6END)}) 73B/{len(seq6)} 条·无帧·单出口裸 ret @0x6f6c0ac8"
      "·尾垫 7 int3 后邻体 0x6f6c0ad0（ctor 族姊妹不转录）")
bad6 = pins(A6, A6END, {
    0x6F6C0A80: ("mov", "dword ptr [ecx + 0xbc], 0"),         # 七域起
    0x6F6C0A8A: ("mov", "eax, ecx"),                          # this 返回
    0x6F6C0AA0: ("mov", "dword ptr [ecx + 0xc8], 0"),
    0x6F6C0ABE: ("mov", "dword ptr [ecx + 0x100], 0"),        # 七域末
    0x6F6C0AC8: ("ret", ""),                                  # 裸 ret 单出口
})
check("D6b.pins", not bad6, "关键站钉值全符" if not bad6 else "漂移站 " + hl(bad6))
ZERO_DOMAINS = ("0xbc", "0xc0", "0xc4", "0xc8", "0xf8", "0xfc", "0x100")


def extract_zeros(lo, hi):
    out = []
    for _a, _h, mn, op in decode_win(lo, hi):
        if mn == "mov" and op.endswith(", 0") and op.startswith("dword ptr [ecx"):
            fld = op[len("dword ptr [ecx"):-3].replace(" ", "").lstrip("+").rstrip("]")
            if fld:
                out.append(fld)
    return out


z4 = extract_zeros(0x6F6DC2C9, 0x6F6DC315)
z6 = extract_zeros(0x6F6C0A80, 0x6F6C0AC9)
check("D6c.zero_domain_identity", set(z4) == set(z6) == set(ZERO_DOMAINS),
      f"七域集恒等＝D4 内联清零 {sorted(z4)} == D6 ctor {sorted(z6)} == {sorted(set(ZERO_DOMAINS))}"
      "（0x104 条目记录 {+0xbc 子数组对象四域}＋{+0xcc..+0x104 尾块末 12B}·两体同域集独立实现）"
      if set(z4) == set(z6) == set(ZERO_DOMAINS) else f"D4={sorted(z4)} D6={sorted(z6)} 漂移")
emit("  协议定谳＝thiscall (ecx=局部对象基)·eax=ecx 返回＝[ecx+{0xbc,0xc0,0xc4,0xc8,0xf8,0xfc,"
     "0x100}] 七 dword 清零·裸 ret＝**工厂栈局部对象七域清零 ctor**（与 D4 新记录内联清零同域集"
     "＝0x104 条目记录生命起点两实现）")

# ---------- D7 语境闭环＝工厂六协作站序复验＋0x104 记录布局图 ----------
emit("")
emit("[D7] 工厂体内六协作站序复验（FUN_6f6c5b90·R192 既钉站级）＋0x104 条目记录布局图")
FA, FEND = 0x6F6C5B90, 0x6F6C5D84
badd = pins(FA, FEND, {
    0x6F6C5C06: ("call", hex(0x6F6C0A80)),                    # ⑥ ctor
    0x6F6C5CE9: ("call", hex(0x6F6DE9D0)),                    # ① 查重
    0x6F6C5D08: ("call", hex(0x6F6DC320)),                    # ② SoundDBFile 槽分配
    0x6F6C5D2A: ("call", hex(0x6F6DCAE0)),                    # ③ 登记
    0x6F6C5D36: ("call", hex(0x6F6DC280)),                    # ④ 条目记录槽分配
    0x6F6C5D46: ("call", hex(0x6F6C3710)),                    # ⑤ 摘要搬运
})
check("D7.factory_station_pins", not badd, "六协作站序全符（ctor→[查重→槽分配→登记]环→记录槽"
      "分配→摘要搬运＝环序 ⑥→(①→②→③)*→④→⑤）" if not badd else "漂移站 " + hl(badd))
emit("  0x104 条目记录布局图（机器读数综合）＝{+0/+4 双 dword（D5 环首搬运）＋+8 名域 0x32（50B"
     "＝工厂 arg1 Storm!501 拷入域）＋+0x3a 目录域 0x64（100B＝arg2+'\\\\' 拼装域）＋+0x9e 后缀域 "
     "0x19（25B＝arg3 二级域）＋+0xb8 dword＋+0xbc 子 SoundDBFile 数组对象 {容量/计数/基/粒度}"
     "（FUN_6f6e3480 Storm!405 realloc 重建）＋+0xcc..+0x104 56B 尾块（movdqu×3+movq 搬运·D4/D6 "
     "只清零末 12B 0xf8..0x104）}＝SoundInfo 条目完整静态布局面（+0xb8 工厂体内零写方＝观察沿留）")
emit("  0x32 SoundDBFile 记录＝50B 文件名域（D2 分配·Storm!501 拷名·D5 经 FUN_6f6e3480 搬入条目"
     "子对象）＝文件名记录两级布局闭")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R192 沿留②六体处置＝①FUN_6f6de9d0 本刀新钉（114B/50·零既档空洞补钉）②FUN_6f6dc320 本刀"
     "新钉（67B/32）③FUN_6f6dcae0 本刀新钉（94B/38）④FUN_6f6dc280 本刀新钉（149B/43）⑤"
     "FUN_6f6c3710 本刀新钉（215B/61）⑥FUN_6f6c0a80 本刀新钉（73B/9）＝**R192 沿留②就此闭合**")
emit("  R192 站级读法精化三笔（历史节原文不回改·本刀勘正位）＝①FUN_6f6dc280「容器 finalize 形"
     "（容量对齐）」正名＝**条目记录（0x104 步长）槽分配体＋七域内联清零**（工厂环尾调用＝新建条目"
     "对象非容量收尾）；②FUN_6f6dcae0 尾段「Storm!403 行 0xad7/0xad8」精化＝0xad7=Storm!403 旧值"
     "释放·0xad8=**Storm!507 新值串复制**（thunk 0x6f120688·R192 未解 thunk 本刀补钉）；③"
     "FUN_6f6c3710「两 dword+0x32 拷贝」精化＝0x104 记录全形搬运（0x32/0x64/0x19 三环＋+0xb8＋"
     "子数组 FUN_6f6e3480 重建＋movdqu×3+movq 56B 尾块）")
emit("  观察沿留＝[工厂局部+0xb8]（D5 搬运源）工厂体内零写方＝来源未裁定（未初始化读或体外语境"
     "写·条目 +0xb8 域运行期语义归运行期/写方域窗）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  e0302＝「桶表管理五件套」域既档 join（FUN_6f6d4f00 桶插入/FUN_6f6de9d0 链环＝同引擎族·"
     "vt 节点分配/偏移寻址/rehash 触发 0x6f6db9b0 归其域窗）；e0279:371＝TSExplicitList 包装布局 "
     "{+0 容量,+4 计数,+8 基,+0xc 粒度}＋Storm!405 realloc thunk 0x6f12062e 既档 join（D2/D4 "
     "容器与 D5 子数组重建）；e0039/e0134/e0221/e0279/e0283/e0302＝Storm!507/509/590 解名家族既档"
     "序号同读；e0229/e0293/EV20＝6f17 族既档引用承原样；R192 增补五十八＝工厂语境既钉站级复验")
emit("  沿留移交（第 194 轮起）＝①FUN_6f6d4f00 own-body＋0x6f6d3d90 惰建/0x6f6db9b0 rehash 触发/"
     "vt+4 节点分配形（e0302 桶表域窗·本刀站级观察）②FUN_6f6e3480 own-body（Storm!405 realloc 数"
     "组重建·本刀 head 站级·体级按需）③FUN_6f6dfc10/FUN_6f6dfd10 扩容对＋FUN_6f6c6b50/FUN_6f6c6b90"
     " 粒度解析对 own-body（本刀站级·体级按需）④条目记录 {+0xb8 域来源}/{+0xcc..+0xf8 44B 尾块}"
     "运行期写方/语义（写方域窗）⑤0x6f6dea40 族/0x6f6dc370/0x6f6dcb40 三处同族姊妹体（查重/分配/"
     "登记变体·按需）⑥R192 沿留①③–⑦承原样（6f17 族四件/Storm!504·288·503 三原语/两 thunk 序号/"
     "14 字段环余十键/R191 节沿留①–④/R190 沿留③–⑪＋E-0229 d5740）＝**R192 沿留②就此闭合**·本刀"
     "落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R193 节「R192 "
     "沿留②就此闭合」句核落库＝提交后收班")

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
