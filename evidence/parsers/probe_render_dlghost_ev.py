# -*- coding: utf-8 -*-
"""RENDER-DLGHOST-EV 探针（render worldrender 台账 R185）：R184 沿留③④⑦闭合＝
对话框族宿主 FUN_6f6d7600／FUN_6f6da700／FUN_6f6f5c40 own-body＋文本规范体 FUN_6f704c00
（跳表体·双表数据区 dword/byte 实读）＋存活候选链三层起（FUN_6f7032a0 七宿主可达性）＋
FUN_6f6ea070 own-body（容器拆卸原语）＋FUN_6f746910／FUN_6f727fd0 own-body（E-0313 join）。

用法：
  python -I evidence/parsers/probe_render_dlghost_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_dlghost_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_dlghost_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝八体 own-body 全库零登记〔增补四十四/四十九/五十均站级〕＝空洞补钉。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉
判读；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f6d7600＝并体（体间零 cc 直贴）＝体 A [0x6f6d7600,0x6f6d7640) 64B/19 条 SoundChannels
     容器拆卸体＋体 B [0x6f6d7640,0x6f6d79ad) 877B/246 条 SoundInfo 条目装载体（五键
     SoundName/DirectoryBase/EAXFlags/FileNames/Flags＋14 字段 Volume..OrientationZ＋WANT3D
     布尔＋version 串·路径表 0x6fa50dfc 7 项 UI\\SoundInfo\\*Sounds·报告站 0x6f6d7676）。
  ② FUN_6f6da700＝并体＝体 A [0x6f6da700,0x6f6daae0) 1015B/270 条 TriggerTypes 三表装载体
     （条目 stride 0x1a0·PARAMWITHBADTYPE 站 0x6f6da98b）＋体 B [0x6f6daae0,0x6f6daaf7) 23B/10 条
     vt slot5 转发小体（第三参恒 2）。
  ③ FUN_6f6f5c40＝[0x6f6f5c40,0x6f6f5cf2) 178B/59 条 档内文件读长查询体（Storm!279 出参长度直返
     ＋失败 'Scripts\\' 前缀重试＋再败弹 CANTOPEN）＝宿主 FUN_6f6fc280＝E-0211 AI 脚本装载驱动。
  ④ FUN_6f704c00＝文本规范体＝代码 [0x6f704c00,0x6f704e2c)（尾 mov edi,edi 热补丁垫）＋双表数据
     区 56B＝3 dword 跳表 [|c→剥 9/|n→换行/其余→跳 2]＋44B byte 重映射表＝'|c'/'|C' 颜色码剥除
     ＋'|n'/'|N' 换行＋'<name,flag>' 属性替换器（'*' ×100.0f/'+' abs/'%d' 格式化）＝E8 恰 7。
  ⑤ FUN_6f7032a0 存活候选链三层起＝七写壳宿主（e0241 七对表第二列 join）·末站真宿主
     FUN_6f75b830（E-0241 .doo 写壳·既档 extent 45B 全等）＝cc 回扫假宿主 0x6f75b669 勘正。
  ⑥ FUN_6f6ea070＝[0x6f6ea070,0x6f6ea13e) 206B/81 条 CRegion [+0x98] 容器拆卸原语（元素 stride
     0x50·Storm!403 四 RTTI 描述符）＝caller E8 恰 4＋E9 桩双形（孤儿桩＋EH funclet 桩双站）。
  ⑦ FUN_6f746910＝[0x6f746910,0x6f7469bc) 172B/65 条＝E-0313 C2 RemoveWeatherEffect 执行体
     （FUN_6f745b10 定位→记录槽表 swap-with-last·stride 0x2c·FUN_6f746d70 收缩）。
  ⑧ FUN_6f727fd0＝[0x6f727fd0,0x6f72806e) 158B/49 条＝E-0313 C1 天气管理器惰建取值体
     （世界 [+0x78c] 槽·Storm!301 分配 0x48B→ctor FUN_6f7445a0→总开关 [+0x970]>>12&1）＝
     caller E8 恰 7（假宿主 0x6f6ffb90→真身 FUN_6f6ffbf0 归容勘正复验）。
"""
import hashlib
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-dlghost-ev.txt")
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


def pad(va):
    """va 起连续 int3 (0xCC) 字节数。"""
    k = 0
    while rb(va + k, 1) == b"\xcc":
        k += 1
    return k


def cstr(va):
    return rb(va, 96).split(b"\x00")[0]


def iat_name(slot):
    """IAT 槽绑定前 dword＝Hint/Name RVA（按名导入）或 0x8000xxxx（按序数导入→None）。"""
    v = struct.unpack_from("<I", rb(slot, 4), 0)[0]
    if v & 0x80000000:
        return None
    return rb(base + v + 2, 64).split(b"\x00")[0]


def thunk_ordinal(va):
    """`jmp dword ptr [slot]` 桩→槽 dword 低 16 位序数（非序数导入返回 None）。"""
    x = next(md.disasm(rb(va, 8), va))
    if x.mnemonic != "jmp" or "dword ptr [" not in x.op_str:
        return None
    v = struct.unpack_from("<I", rb(int(x.op_str.split("[")[1].rstrip("]"), 16), 4), 0)[0]
    return v & 0xFFFF if v & 0x80000000 else None


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]


def scan_xrefs(target):
    """E8/E9 rel32＋imm32 三通道全 .text 扫描。"""
    e8 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE8
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    e9 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    imm = [sva + i for i in range(len(raw_text) - 4)
           if struct.unpack_from("<I", raw_text, i)[0] == target]
    return e8, e9, imm


def host_extent(site):
    """cc 边界起点→线性解码到 cc 填充带（jmp 不断流·合法早退 ret 非界）。"""
    q = site - sva
    while q > 0 and raw_text[q - 1] != 0xCC:
        q -= 1
    start = sva + q
    ins = {}
    order = []
    va = start
    while va - sva < len(raw_text) and raw_text[va - sva] != 0xCC:
        x = next(md.disasm(rb(va, 16), va, 1), None)
        if x is None:
            break
        ins[x.address] = (x.mnemonic, x.op_str)
        order.append(x.address)
        va += x.size
    return start, va, ins, order


def fmt_sites(lst):
    return "[" + "/".join("%#x" % x for x in lst) + "]"


def find_all(buf, pat):
    out = []
    i = buf.find(pat)
    while i != -1:
        out.append(i)
        i = buf.find(pat, i + 1)
    return out


def census(target):
    """通道 0 前置填充／1 E8／2 E9／3 push-imm32／4 .rdata+.data+_RDATA dword／
    8 全文件 literal（剔 E8/E9/push 目标场）／10 RVA 形 literal（二进制级 5/6/7/9＝R177 全局既钉）。"""
    e8, e9, imm = scan_xrefs(target)
    push = [x - 1 for x in imm if x - 1 >= sva and raw_text[x - 1 - sva] == 0x68]
    fields = {x + 1 for x in e8} | {x + 1 for x in e9} | {x + 1 for x in push}
    lit = [sva + x for x in imm if sva + x not in fields]
    lit8 = [i for i in find_all(data, struct.pack("<I", target)) if not (sva <= i < sva + ssize)]
    lit10 = find_all(data, struct.pack("<I", target - base))
    dw = []
    for nm, va0, vsz, so, ss in secs:
        if nm in (".rdata", ".data", "_RDATA"):
            dw += ["%s+%#x" % (nm, va0 + i) for i in find_all(data[so:so + ss], struct.pack("<I", target))]
    k = 0
    while k < 16 and rb(target - k - 1, 1) == b"\xcc":
        k += 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "lit8": lit8, "lit10": lit10, "dw": dw, "pad": k}


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def vft_in(start, site):
    """站归容＝自真体起线性解码到 int3 的指令边界包含。"""
    a = start
    while rb(a, 1) != b"\xcc":
        if a == site:
            return True
        if a > site:
            return False
        x = next(md.disasm(rb(a, 16), a, 1), None)
        if x is None:
            return False
        a += x.size
    return False


# ---------- 钉值表（gen_tables.py 机械解码生成·零手抄） ----------
SEQ_D1A = [
    (0X6F6D7600, ("mov", "eax, dword ptr [ecx + 0x50]")),
    (0X6F6D7603, ("push", "esi")),
    (0X6F6D7604, ("lea", "esi, [ecx + 0x48]")),
    (0X6F6D7607, ("test", "eax, eax")),
    (0X6F6D7609, ("je", "0x6f6d761a")),
    (0X6F6D760B, ("push", "0")),
    (0X6F6D760D, ("push", "-2")),
    (0X6F6D760F, ("push", "0x6fbb2be0")),
    (0X6F6D7614, ("push", "eax")),
    (0X6F6D7615, ("call", "0x6f1205ce")),
    (0X6F6D761A, ("push", "esi")),
    (0X6F6D761B, ("mov", "edx, 0x6f6e7be0")),
    (0X6F6D7620, ("mov", "dword ptr [esi], 0")),
    (0X6F6D7626, ("mov", "ecx, 0x6fa52dbc")),
    (0X6F6D762B, ("mov", "dword ptr [esi + 4], 0")),
    (0X6F6D7632, ("mov", "dword ptr [esi + 8], 0")),
    (0X6F6D7639, ("call", "0x6f701b70")),
    (0X6F6D763E, ("pop", "esi")),
    (0X6F6D763F, ("ret", "")),
]  # 19 ins [0x6f6d7600,0x6f6d7640)
SEQ_D1B = [
    (0X6F6D7640, ("push", "ebp")),
    (0X6F6D7641, ("mov", "ebp, esp")),
    (0X6F6D7643, ("sub", "esp, 0x60")),
    (0X6F6D7646, ("push", "ebx")),
    (0X6F6D7647, ("mov", "ebx, dword ptr [ebp + 8]")),
    (0X6F6D764A, ("xor", "edx, edx")),
    (0X6F6D764C, ("mov", "dword ptr [ebp - 0x24], ecx")),
    (0X6F6D764F, ("push", "edi")),
    (0X6F6D7650, ("mov", "ecx, dword ptr [ebx*4 + 0x6fa50dfc]")),
    (0X6F6D7657, ("call", "0x6f17c020")),
    (0X6F6D765C, ("mov", "edi, eax")),
    (0X6F6D765E, ("mov", "dword ptr [ebp - 8], edi")),
    (0X6F6D7661, ("test", "edi, edi")),
    (0X6F6D7663, ("jne", "0x6f6d7683")),
    (0X6F6D7665, ("push", "dword ptr [ebx*4 + 0x6fa50dfc]")),
    (0X6F6D766C, ("mov", "edx, 0x6fa52ca8")),
    (0X6F6D7671, ("mov", "ecx, 0x6fa52cc0")),
    (0X6F6D7676, ("call", "0x6f702890")),
    (0X6F6D767B, ("pop", "edi")),
    (0X6F6D767C, ("pop", "ebx")),
    (0X6F6D767D, ("mov", "esp, ebp")),
    (0X6F6D767F, ("pop", "ebp")),
    (0X6F6D7680, ("ret", "4")),
    (0X6F6D7683, ("lea", "ecx, [ebp - 0x60]")),
    (0X6F6D7686, ("mov", "dword ptr [ebp - 0x34], 0")),
    (0X6F6D768D, ("mov", "dword ptr [ebp - 0x30], 0")),
    (0X6F6D7694, ("mov", "dword ptr [ebp - 0x2c], 0")),
    (0X6F6D769B, ("call", "0x6f6ce160")),
    (0X6F6D76A0, ("mov", "edx, 0x6fa52cc8")),
    (0X6F6D76A5, ("mov", "ecx, edi")),
    (0X6F6D76A7, ("call", "0x6f17bdf0")),
    (0X6F6D76AC, ("mov", "ebx, eax")),
    (0X6F6D76AE, ("mov", "edx, 0x6fa52cd4")),
    (0X6F6D76B3, ("mov", "ecx, edi")),
    (0X6F6D76B5, ("mov", "dword ptr [ebp - 0x10], ebx")),
    (0X6F6D76B8, ("call", "0x6f17bdf0")),
    (0X6F6D76BD, ("mov", "edx, 0x6fa52ce4")),
    (0X6F6D76C2, ("mov", "dword ptr [ebp - 0x18], eax")),
    (0X6F6D76C5, ("mov", "ecx, edi")),
    (0X6F6D76C7, ("call", "0x6f17bdf0")),
    (0X6F6D76CC, ("mov", "edx, 0x6fa52cf0")),
    (0X6F6D76D1, ("mov", "dword ptr [ebp - 0x1c], eax")),
    (0X6F6D76D4, ("mov", "ecx, edi")),
    (0X6F6D76D6, ("call", "0x6f17bdf0")),
    (0X6F6D76DB, ("mov", "edx, 0x6fa52cfc")),
    (0X6F6D76E0, ("mov", "dword ptr [ebp - 0x20], eax")),
    (0X6F6D76E3, ("mov", "ecx, edi")),
    (0X6F6D76E5, ("call", "0x6f17bdf0")),
    (0X6F6D76EA, ("mov", "ecx, edi")),
    (0X6F6D76EC, ("mov", "dword ptr [ebp - 0x14], eax")),
    (0X6F6D76EF, ("call", "0x6f17bfa0")),
    (0X6F6D76F4, ("mov", "ecx, eax")),
    (0X6F6D76F6, ("mov", "eax, 1")),
    (0X6F6D76FB, ("mov", "dword ptr [ebp - 0x28], ecx")),
    (0X6F6D76FE, ("mov", "dword ptr [ebp - 0xc], eax")),
    (0X6F6D7701, ("cmp", "ecx, eax")),
    (0X6F6D7703, ("jle", "0x6f6d7977")),
    (0X6F6D7709, ("push", "esi")),
    (0X6F6D770A, ("lea", "ebx, [ebx]")),
    (0X6F6D7710, ("mov", "edx, eax")),
    (0X6F6D7712, ("mov", "ecx, edi")),
    (0X6F6D7714, ("call", "0x6f17bc80")),
    (0X6F6D7719, ("mov", "esi, eax")),
    (0X6F6D771B, ("mov", "edx, ebx")),
    (0X6F6D771D, ("mov", "ecx, esi")),
    (0X6F6D771F, ("mov", "dword ptr [ebp - 4], esi")),
    (0X6F6D7722, ("call", "0x6f17c1a0")),
    (0X6F6D7727, ("mov", "edx, dword ptr [ebp - 0x18]")),
    (0X6F6D772A, ("mov", "ecx, esi")),
    (0X6F6D772C, ("mov", "ebx, eax")),
    (0X6F6D772E, ("call", "0x6f17c1a0")),
    (0X6F6D7733, ("mov", "edx, dword ptr [ebp - 0x1c]")),
    (0X6F6D7736, ("mov", "ecx, esi")),
    (0X6F6D7738, ("mov", "edi, eax")),
    (0X6F6D773A, ("call", "0x6f17c1a0")),
    (0X6F6D773F, ("mov", "edx, dword ptr [ebp - 0x20]")),
    (0X6F6D7742, ("mov", "esi, eax")),
    (0X6F6D7744, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0X6F6D7747, ("call", "0x6f17c1a0")),
    (0X6F6D774C, ("mov", "ecx, dword ptr [ebp - 0x24]")),
    (0X6F6D774F, ("push", "eax")),
    (0X6F6D7750, ("push", "esi")),
    (0X6F6D7751, ("push", "edi")),
    (0X6F6D7752, ("push", "ebx")),
    (0X6F6D7753, ("call", "0x6f6c5b90")),
    (0X6F6D7758, ("mov", "ebx, dword ptr [ebp - 4]")),
    (0X6F6D775B, ("mov", "esi, eax")),
    (0X6F6D775D, ("mov", "edi, dword ptr [ebp - 8]")),
    (0X6F6D7760, ("test", "esi, esi")),
    (0X6F6D7762, ("je", "0x6f6d795c")),
    (0X6F6D7768, ("mov", "eax, dword ptr [ebp + 8]")),
    (0X6F6D776B, ("mov", "edx, ebx")),
    (0X6F6D776D, ("push", "0")),
    (0X6F6D776F, ("push", "0x6fa4dbd8")),
    (0X6F6D7774, ("mov", "ecx, edi")),
    (0X6F6D7776, ("mov", "dword ptr [esi + 4], eax")),
    (0X6F6D7779, ("call", "0x6f6e7db0")),
    (0X6F6D777E, ("push", "dword ptr [ebp - 0x60]")),
    (0X6F6D7781, ("mov", "edx, ebx")),
    (0X6F6D7783, ("mov", "dword ptr [esi], eax")),
    (0X6F6D7785, ("push", "0x6fa52d04")),
    (0X6F6D778A, ("mov", "ecx, edi")),
    (0X6F6D778C, ("call", "0x6f6e7db0")),
    (0X6F6D7791, ("movss", "xmm0, dword ptr [ebp - 0x5c]")),
    (0X6F6D7796, ("mov", "edx, ebx")),
    (0X6F6D7798, ("push", "ecx")),
    (0X6F6D7799, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D779E, ("mov", "ecx, edi")),
    (0X6F6D77A0, ("push", "0x6fa52d0c")),
    (0X6F6D77A5, ("mov", "dword ptr [esi + 0xcc], eax")),
    (0X6F6D77AB, ("call", "0x6f6e7d60")),
    (0X6F6D77B0, ("movss", "xmm0, dword ptr [ebp - 0x58]")),
    (0X6F6D77B5, ("mov", "edx, ebx")),
    (0X6F6D77B7, ("push", "ecx")),
    (0X6F6D77B8, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D77BD, ("mov", "ecx, edi")),
    (0X6F6D77BF, ("fstp", "dword ptr [esi + 0xd0]")),
    (0X6F6D77C5, ("push", "0x6fa52d14")),
    (0X6F6D77CA, ("call", "0x6f6e7d60")),
    (0X6F6D77CF, ("push", "dword ptr [ebp - 0x54]")),
    (0X6F6D77D2, ("mov", "edx, ebx")),
    (0X6F6D77D4, ("mov", "ecx, edi")),
    (0X6F6D77D6, ("push", "0x6fa52d24")),
    (0X6F6D77DB, ("fstp", "dword ptr [esi + 0xd4]")),
    (0X6F6D77E1, ("call", "0x6f6e7db0")),
    (0X6F6D77E6, ("push", "dword ptr [ebp - 0x50]")),
    (0X6F6D77E9, ("mov", "edx, ebx")),
    (0X6F6D77EB, ("mov", "dword ptr [esi + 0xd8], eax")),
    (0X6F6D77F1, ("push", "0x6fa52d30")),
    (0X6F6D77F6, ("mov", "ecx, edi")),
    (0X6F6D77F8, ("call", "0x6f6e7db0")),
    (0X6F6D77FD, ("movss", "xmm0, dword ptr [ebp - 0x4c]")),
    (0X6F6D7802, ("mov", "edx, ebx")),
    (0X6F6D7804, ("push", "ecx")),
    (0X6F6D7805, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D780A, ("mov", "ecx, edi")),
    (0X6F6D780C, ("push", "0x6fa52d38")),
    (0X6F6D7811, ("mov", "dword ptr [esi + 0xdc], eax")),
    (0X6F6D7817, ("call", "0x6f6e7d60")),
    (0X6F6D781C, ("movss", "xmm0, dword ptr [ebp - 0x48]")),
    (0X6F6D7821, ("mov", "edx, ebx")),
    (0X6F6D7823, ("push", "ecx")),
    (0X6F6D7824, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D7829, ("mov", "ecx, edi")),
    (0X6F6D782B, ("fstp", "dword ptr [esi + 0xe0]")),
    (0X6F6D7831, ("push", "0x6fa52d44")),
    (0X6F6D7836, ("call", "0x6f6e7d60")),
    (0X6F6D783B, ("movss", "xmm0, dword ptr [ebp - 0x44]")),
    (0X6F6D7840, ("mov", "edx, ebx")),
    (0X6F6D7842, ("push", "ecx")),
    (0X6F6D7843, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D7848, ("mov", "ecx, edi")),
    (0X6F6D784A, ("fstp", "dword ptr [esi + 0xe4]")),
    (0X6F6D7850, ("push", "0x6fa52d50")),
    (0X6F6D7855, ("call", "0x6f6e7d60")),
    (0X6F6D785A, ("movss", "xmm0, dword ptr [ebp - 0x40]")),
    (0X6F6D785F, ("mov", "edx, ebx")),
    (0X6F6D7861, ("push", "ecx")),
    (0X6F6D7862, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D7867, ("mov", "ecx, edi")),
    (0X6F6D7869, ("fstp", "dword ptr [esi + 0xe8]")),
    (0X6F6D786F, ("push", "0x6fa52d60")),
    (0X6F6D7874, ("call", "0x6f6e7d60")),
    (0X6F6D7879, ("movss", "xmm0, dword ptr [ebp - 0x3c]")),
    (0X6F6D787E, ("mov", "edx, ebx")),
    (0X6F6D7880, ("push", "ecx")),
    (0X6F6D7881, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D7886, ("mov", "ecx, edi")),
    (0X6F6D7888, ("fstp", "dword ptr [esi + 0xec]")),
    (0X6F6D788E, ("push", "0x6fa52d6c")),
    (0X6F6D7893, ("call", "0x6f6e7d60")),
    (0X6F6D7898, ("push", "dword ptr [ebp - 0x38]")),
    (0X6F6D789B, ("mov", "edx, ebx")),
    (0X6F6D789D, ("mov", "ecx, edi")),
    (0X6F6D789F, ("push", "0x6fa52d7c")),
    (0X6F6D78A4, ("fstp", "dword ptr [esi + 0xf0]")),
    (0X6F6D78AA, ("call", "0x6f6e7db0")),
    (0X6F6D78AF, ("movss", "xmm0, dword ptr [ebp - 0x34]")),
    (0X6F6D78B4, ("mov", "edx, ebx")),
    (0X6F6D78B6, ("push", "ecx")),
    (0X6F6D78B7, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D78BC, ("mov", "ecx, edi")),
    (0X6F6D78BE, ("push", "0x6fa52d8c")),
    (0X6F6D78C3, ("mov", "dword ptr [esi + 0xf4], eax")),
    (0X6F6D78C9, ("call", "0x6f6e7d60")),
    (0X6F6D78CE, ("movss", "xmm0, dword ptr [ebp - 0x30]")),
    (0X6F6D78D3, ("mov", "edx, ebx")),
    (0X6F6D78D5, ("push", "ecx")),
    (0X6F6D78D6, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D78DB, ("mov", "ecx, edi")),
    (0X6F6D78DD, ("fstp", "dword ptr [esi + 0xf8]")),
    (0X6F6D78E3, ("push", "0x6fa52d9c")),
    (0X6F6D78E8, ("call", "0x6f6e7d60")),
    (0X6F6D78ED, ("movss", "xmm0, dword ptr [ebp - 0x2c]")),
    (0X6F6D78F2, ("mov", "edx, ebx")),
    (0X6F6D78F4, ("push", "ecx")),
    (0X6F6D78F5, ("movss", "dword ptr [esp], xmm0")),
    (0X6F6D78FA, ("mov", "ecx, edi")),
    (0X6F6D78FC, ("fstp", "dword ptr [esi + 0xfc]")),
    (0X6F6D7902, ("push", "0x6fa52dac")),
    (0X6F6D7907, ("call", "0x6f6e7d60")),
    (0X6F6D790C, ("mov", "edx, dword ptr [ebp - 0x14]")),
    (0X6F6D790F, ("mov", "ecx, ebx")),
    (0X6F6D7911, ("fstp", "dword ptr [esi + 0x100]")),
    (0X6F6D7917, ("mov", "dword ptr [esi + 0xb8], 0")),
    (0X6F6D7921, ("call", "0x6f17c1a0")),
    (0X6F6D7926, ("test", "eax, eax")),
    (0X6F6D7928, ("je", "0x6f6d793e")),
    (0X6F6D792A, ("push", "1")),
    (0X6F6D792C, ("mov", "edx, 0x6f98a1c8")),
    (0X6F6D7931, ("mov", "ecx, eax")),
    (0X6F6D7933, ("call", "0x6f705b70")),
    (0X6F6D7938, ("mov", "dword ptr [esi + 0xb8], eax")),
    (0X6F6D793E, ("movss", "xmm0, dword ptr [esi + 0xd0]")),
    (0X6F6D7946, ("xorps", "xmm1, xmm1")),
    (0X6F6D7949, ("ucomiss", "xmm0, xmm1")),
    (0X6F6D794C, ("lahf", "")),
    (0X6F6D794D, ("test", "ah, 0x44")),
    (0X6F6D7950, ("jp", "0x6f6d795c")),
    (0X6F6D7952, ("mov", "dword ptr [esi + 0xd0], 0x3f800000")),
    (0X6F6D795C, ("mov", "ecx, ebx")),
    (0X6F6D795E, ("call", "0x6f17bc40")),
    (0X6F6D7963, ("mov", "eax, dword ptr [ebp - 0xc]")),
    (0X6F6D7966, ("mov", "ebx, dword ptr [ebp - 0x10]")),
    (0X6F6D7969, ("inc", "eax")),
    (0X6F6D796A, ("mov", "dword ptr [ebp - 0xc], eax")),
    (0X6F6D796D, ("cmp", "eax, dword ptr [ebp - 0x28]")),
    (0X6F6D7970, ("jl", "0x6f6d7710")),
    (0X6F6D7976, ("pop", "esi")),
    (0X6F6D7977, ("mov", "ecx, dword ptr [ebp - 0x14]")),
    (0X6F6D797A, ("call", "0x6f17bc50")),
    (0X6F6D797F, ("mov", "ecx, ebx")),
    (0X6F6D7981, ("call", "0x6f17bc50")),
    (0X6F6D7986, ("mov", "ecx, dword ptr [ebp - 0x18]")),
    (0X6F6D7989, ("call", "0x6f17bc50")),
    (0X6F6D798E, ("mov", "ecx, dword ptr [ebp - 0x1c]")),
    (0X6F6D7991, ("call", "0x6f17bc50")),
    (0X6F6D7996, ("mov", "ecx, dword ptr [ebp - 0x20]")),
    (0X6F6D7999, ("call", "0x6f17bc50")),
    (0X6F6D799E, ("mov", "ecx, edi")),
    (0X6F6D79A0, ("call", "0x6f17bc30")),
    (0X6F6D79A5, ("pop", "edi")),
    (0X6F6D79A6, ("pop", "ebx")),
    (0X6F6D79A7, ("mov", "esp, ebp")),
    (0X6F6D79A9, ("pop", "ebp")),
    (0X6F6D79AA, ("ret", "4")),
]  # 246 ins [0x6f6d7640,0x6f6d79ad)
SEQ_D2A = [
    (0X6F6DA700, ("push", "ebp")),
    (0X6F6DA701, ("mov", "ebp, esp")),
    (0X6F6DA703, ("push", "-1")),
    (0X6F6DA705, ("push", "0x6f9310bb")),
    (0X6F6DA70A, ("mov", "eax, dword ptr fs:[0]")),
    (0X6F6DA710, ("push", "eax")),
    (0X6F6DA711, ("sub", "esp, 0x188")),
    (0X6F6DA717, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0X6F6DA71C, ("xor", "eax, ebp")),
    (0X6F6DA71E, ("mov", "dword ptr [ebp - 0x10], eax")),
    (0X6F6DA721, ("push", "ebx")),
    (0X6F6DA722, ("push", "esi")),
    (0X6F6DA723, ("push", "edi")),
    (0X6F6DA724, ("push", "eax")),
    (0X6F6DA725, ("lea", "eax, [ebp - 0xc]")),
    (0X6F6DA728, ("mov", "dword ptr fs:[0], eax")),
    (0X6F6DA72E, ("mov", "ebx, ecx")),
    (0X6F6DA730, ("lea", "esi, [ebx + 0x18]")),
    (0X6F6DA733, ("mov", "ecx, esi")),
    (0X6F6DA735, ("call", "0x6f6c14c0")),
    (0X6F6DA73A, ("push", "esi")),
    (0X6F6DA73B, ("mov", "edx, 0x6f6e8630")),
    (0X6F6DA740, ("mov", "dword ptr [esi], 0")),
    (0X6F6DA746, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA74B, ("mov", "dword ptr [esi + 4], 0")),
    (0X6F6DA752, ("mov", "dword ptr [esi + 8], 0")),
    (0X6F6DA759, ("call", "0x6f701b70")),
    (0X6F6DA75E, ("cmp", "dword ptr [ebx + 0x1c], 0")),
    (0X6F6DA762, ("mov", "dword ptr [ebp - 0x17c], 0")),
    (0X6F6DA76C, ("jbe", "0x6f6da8da")),
    (0X6F6DA772, ("xor", "edi, edi")),
    (0X6F6DA774, ("mov", "esi, dword ptr [ebx + 0x20]")),
    (0X6F6DA777, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA77C, ("push", "0")),
    (0X6F6DA77E, ("lea", "edx, [esi + 4]")),
    (0X6F6DA781, ("add", "edx, edi")),
    (0X6F6DA783, ("call", "0x6f701fb0")),
    (0X6F6DA788, ("mov", "dword ptr [esi + edi], eax")),
    (0X6F6DA78B, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA790, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA793, ("add", "edx, 4")),
    (0X6F6DA796, ("push", "1")),
    (0X6F6DA798, ("add", "edx, edi")),
    (0X6F6DA79A, ("call", "0x6f701ce0")),
    (0X6F6DA79F, ("mov", "ecx, dword ptr [ebx + 0x20]")),
    (0X6F6DA7A2, ("push", "2")),
    (0X6F6DA7A4, ("mov", "dword ptr [edi + ecx + 0x180], eax")),
    (0X6F6DA7AB, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA7B0, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA7B3, ("add", "edx, 4")),
    (0X6F6DA7B6, ("add", "edx, edi")),
    (0X6F6DA7B8, ("call", "0x6f701ce0")),
    (0X6F6DA7BD, ("mov", "ecx, dword ptr [ebx + 0x20]")),
    (0X6F6DA7C0, ("push", "3")),
    (0X6F6DA7C2, ("push", "0x64")),
    (0X6F6DA7C4, ("mov", "dword ptr [edi + ecx + 0x184], eax")),
    (0X6F6DA7CB, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA7D0, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA7D3, ("add", "edx, edi")),
    (0X6F6DA7D5, ("lea", "eax, [edx + 0x2c]")),
    (0X6F6DA7D8, ("add", "edx, 4")),
    (0X6F6DA7DB, ("push", "eax")),
    (0X6F6DA7DC, ("call", "0x6f7020d0")),
    (0X6F6DA7E1, ("mov", "eax, dword ptr [ebx + 0x20]")),
    (0X6F6DA7E4, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA7E9, ("push", "4")),
    (0X6F6DA7EB, ("push", "0x28")),
    (0X6F6DA7ED, ("mov", "byte ptr [edi + eax + 0x158], 0")),
    (0X6F6DA7F5, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA7F8, ("add", "edx, edi")),
    (0X6F6DA7FA, ("lea", "eax, [edx + 0x158]")),
    (0X6F6DA800, ("add", "edx, 4")),
    (0X6F6DA803, ("push", "eax")),
    (0X6F6DA804, ("call", "0x6f7020d0")),
    (0X6F6DA809, ("mov", "eax, dword ptr [ebx + 0x20]")),
    (0X6F6DA80C, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA811, ("push", "5")),
    (0X6F6DA813, ("push", "0x104")),
    (0X6F6DA818, ("mov", "dword ptr [edi + eax + 0x18c], 0xffffffff")),
    (0X6F6DA823, ("lea", "eax, [ebp - 0x178]")),
    (0X6F6DA829, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA82C, ("add", "edx, 4")),
    (0X6F6DA82F, ("push", "eax")),
    (0X6F6DA830, ("add", "edx, edi")),
    (0X6F6DA832, ("call", "0x6f7020d0")),
    (0X6F6DA837, ("test", "eax, eax")),
    (0X6F6DA839, ("je", "0x6f6da850")),
    (0X6F6DA83B, ("mov", "esi, dword ptr [ebx + 0x20]")),
    (0X6F6DA83E, ("lea", "ecx, [ebp - 0x178]")),
    (0X6F6DA844, ("call", "0x6f6d3a40")),
    (0X6F6DA849, ("mov", "dword ptr [esi + edi + 0x18c], eax")),
    (0X6F6DA850, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA853, ("mov", "ecx, 0x6fa521c4")),
    (0X6F6DA858, ("add", "edx, 4")),
    (0X6F6DA85B, ("push", "6")),
    (0X6F6DA85D, ("add", "edx, edi")),
    (0X6F6DA85F, ("call", "0x6f701ce0")),
    (0X6F6DA864, ("mov", "ecx, dword ptr [ebx + 0x20]")),
    (0X6F6DA867, ("push", "0")),
    (0X6F6DA869, ("push", "0x64")),
    (0X6F6DA86B, ("mov", "dword ptr [edi + ecx + 0x188], eax")),
    (0X6F6DA872, ("mov", "ecx, 0x6fa521d4")),
    (0X6F6DA877, ("mov", "eax, dword ptr [ebx + 0x20]")),
    (0X6F6DA87A, ("mov", "byte ptr [edi + eax + 0x90], 0")),
    (0X6F6DA882, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA885, ("add", "edx, edi")),
    (0X6F6DA887, ("lea", "eax, [edx + 0x90]")),
    (0X6F6DA88D, ("add", "edx, 4")),
    (0X6F6DA890, ("push", "eax")),
    (0X6F6DA891, ("call", "0x6f7020d0")),
    (0X6F6DA896, ("mov", "eax, dword ptr [ebx + 0x20]")),
    (0X6F6DA899, ("mov", "ecx, 0x6fa521d4")),
    (0X6F6DA89E, ("push", "1")),
    (0X6F6DA8A0, ("push", "0x64")),
    (0X6F6DA8A2, ("mov", "byte ptr [edi + eax + 0xf4], 0")),
    (0X6F6DA8AA, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA8AD, ("add", "edx, edi")),
    (0X6F6DA8AF, ("lea", "eax, [edx + 0xf4]")),
    (0X6F6DA8B5, ("add", "edx, 4")),
    (0X6F6DA8B8, ("push", "eax")),
    (0X6F6DA8B9, ("call", "0x6f7020d0")),
    (0X6F6DA8BE, ("mov", "eax, dword ptr [ebp - 0x17c]")),
    (0X6F6DA8C4, ("add", "edi, 0x1a0")),
    (0X6F6DA8CA, ("inc", "eax")),
    (0X6F6DA8CB, ("mov", "dword ptr [ebp - 0x17c], eax")),
    (0X6F6DA8D1, ("cmp", "eax, dword ptr [ebx + 0x1c]")),
    (0X6F6DA8D4, ("jb", "0x6f6da774")),
    (0X6F6DA8DA, ("mov", "dword ptr [ebp - 0x194], 0")),
    (0X6F6DA8E4, ("mov", "dword ptr [ebp - 0x190], 0")),
    (0X6F6DA8EE, ("mov", "dword ptr [ebp - 0x18c], 0")),
    (0X6F6DA8F8, ("mov", "dword ptr [ebp - 0x188], 0")),
    (0X6F6DA902, ("lea", "eax, [ebp - 0x194]")),
    (0X6F6DA908, ("mov", "dword ptr [ebp - 4], 0")),
    (0X6F6DA90F, ("push", "eax")),
    (0X6F6DA910, ("mov", "edx, 0x6f6e83b0")),
    (0X6F6DA915, ("mov", "ecx, 0x6fa521e8")),
    (0X6F6DA91A, ("call", "0x6f701b70")),
    (0X6F6DA91F, ("xor", "esi, esi")),
    (0X6F6DA921, ("mov", "dword ptr [ebp - 0x184], esi")),
    (0X6F6DA927, ("cmp", "dword ptr [ebp - 0x190], esi")),
    (0X6F6DA92D, ("jbe", "0x6f6daaab")),
    (0X6F6DA933, ("xor", "ecx, ecx")),
    (0X6F6DA935, ("lea", "edi, [esi + 1]")),
    (0X6F6DA938, ("mov", "dword ptr [ebp - 0x17c], ecx")),
    (0X6F6DA93E, ("mov", "edi, edi")),
    (0X6F6DA940, ("mov", "edx, dword ptr [ebp - 0x18c]")),
    (0X6F6DA946, ("lea", "eax, [ebp - 0x74]")),
    (0X6F6DA949, ("push", "1")),
    (0X6F6DA94B, ("add", "edx, 4")),
    (0X6F6DA94E, ("push", "0x64")),
    (0X6F6DA950, ("add", "edx, ecx")),
    (0X6F6DA952, ("mov", "ecx, 0x6fa521e8")),
    (0X6F6DA957, ("push", "eax")),
    (0X6F6DA958, ("call", "0x6f7020d0")),
    (0X6F6DA95D, ("lea", "eax, [ebp - 0x180]")),
    (0X6F6DA963, ("mov", "dword ptr [ebp - 0x180], 0")),
    (0X6F6DA96D, ("push", "eax")),
    (0X6F6DA96E, ("lea", "eax, [ebp - 0x74]")),
    (0X6F6DA971, ("mov", "ecx, ebx")),
    (0X6F6DA973, ("push", "eax")),
    (0X6F6DA974, ("call", "0x6f6cc950")),
    (0X6F6DA979, ("test", "eax, eax")),
    (0X6F6DA97B, ("jne", "0x6f6da995")),
    (0X6F6DA97D, ("lea", "eax, [ebp - 0x74]")),
    (0X6F6DA980, ("mov", "edx, 0x6fa521f8")),
    (0X6F6DA985, ("push", "eax")),
    (0X6F6DA986, ("mov", "ecx, 0x6f96703c")),
    (0X6F6DA98B, ("call", "0x6f702890")),
    (0X6F6DA990, ("jmp", "0x6f6daa86")),
    (0X6F6DA995, ("imul", "ecx, dword ptr [ebp - 0x180], 0x1a0")),
    (0X6F6DA99F, ("mov", "edx, dword ptr [ebx + 0x20]")),
    (0X6F6DA9A2, ("add", "ecx, 0x190")),
    (0X6F6DA9A8, ("add", "edx, ecx")),
    (0X6F6DA9AA, ("mov", "dword ptr [ebp - 0x180], edx")),
    (0X6F6DA9B0, ("mov", "esi, dword ptr [edx + 4]")),
    (0X6F6DA9B3, ("inc", "esi")),
    (0X6F6DA9B4, ("cmp", "esi, dword ptr [edx]")),
    (0X6F6DA9B6, ("jbe", "0x6f6daa0d")),
    (0X6F6DA9B8, ("mov", "ecx, dword ptr [edx + 0xc]")),
    (0X6F6DA9BB, ("test", "ecx, ecx")),
    (0X6F6DA9BD, ("jne", "0x6f6da9ed")),
    (0X6F6DA9BF, ("mov", "ecx, esi")),
    (0X6F6DA9C1, ("cmp", "esi, 8")),
    (0X6F6DA9C4, ("jae", "0x6f6da9e1")),
    (0X6F6DA9C6, ("lea", "eax, [esi - 1]")),
    (0X6F6DA9C9, ("and", "eax, esi")),
    (0X6F6DA9CB, ("je", "0x6f6da9d9")),
    (0X6F6DA9CD, ("lea", "ecx, [ecx]")),
    (0X6F6DA9D0, ("mov", "ecx, eax")),
    (0X6F6DA9D2, ("lea", "eax, [ecx - 1]")),
    (0X6F6DA9D5, ("and", "eax, ecx")),
    (0X6F6DA9D7, ("jne", "0x6f6da9d0")),
    (0X6F6DA9D9, ("cmp", "ecx, 1")),
    (0X6F6DA9DC, ("cmovb", "ecx, edi")),
    (0X6F6DA9DF, ("jmp", "0x6f6da9ed")),
    (0X6F6DA9E1, ("mov", "dword ptr [edx + 0xc], 8")),
    (0X6F6DA9E8, ("mov", "ecx, 8")),
    (0X6F6DA9ED, ("xor", "edx, edx")),
    (0X6F6DA9EF, ("mov", "eax, esi")),
    (0X6F6DA9F1, ("div", "ecx")),
    (0X6F6DA9F3, ("test", "edx, edx")),
    (0X6F6DA9F5, ("je", "0x6f6da9fb")),
    (0X6F6DA9F7, ("sub", "ecx, edx")),
    (0X6F6DA9F9, ("add", "esi, ecx")),
    (0X6F6DA9FB, ("mov", "ecx, dword ptr [ebp - 0x180]")),
    (0X6F6DAA01, ("push", "esi")),
    (0X6F6DAA02, ("call", "0x6f6e0320")),
    (0X6F6DAA07, ("mov", "edx, dword ptr [ebp - 0x180]")),
    (0X6F6DAA0D, ("mov", "eax, dword ptr [edx + 4]")),
    (0X6F6DAA10, ("mov", "ecx, dword ptr [ebp - 0x17c]")),
    (0X6F6DAA16, ("imul", "edi, eax, 0x150")),
    (0X6F6DAA1C, ("add", "ecx, 4")),
    (0X6F6DAA1F, ("inc", "eax")),
    (0X6F6DAA20, ("mov", "dword ptr [edx + 4], eax")),
    (0X6F6DAA23, ("mov", "eax, dword ptr [ebp - 0x18c]")),
    (0X6F6DAA29, ("push", "0x7fffffff")),
    (0X6F6DAA2E, ("add", "edi, dword ptr [edx + 8]")),
    (0X6F6DAA31, ("add", "eax, ecx")),
    (0X6F6DAA33, ("push", "eax")),
    (0X6F6DAA34, ("lea", "esi, [edi + 4]")),
    (0X6F6DAA37, ("push", "esi")),
    (0X6F6DAA38, ("call", "0x6f120634")),
    (0X6F6DAA3D, ("push", "0")),
    (0X6F6DAA3F, ("mov", "edx, esi")),
    (0X6F6DAA41, ("mov", "ecx, 0x6fa521e8")),
    (0X6F6DAA46, ("call", "0x6f701fb0")),
    (0X6F6DAA4B, ("push", "2")),
    (0X6F6DAA4D, ("mov", "dword ptr [edi], eax")),
    (0X6F6DAA4F, ("mov", "edx, esi")),
    (0X6F6DAA51, ("push", "0x96")),
    (0X6F6DAA56, ("lea", "eax, [edi + 0x54]")),
    (0X6F6DAA59, ("mov", "ecx, 0x6fa521e8")),
    (0X6F6DAA5E, ("push", "eax")),
    (0X6F6DAA5F, ("call", "0x6f7020d0")),
    (0X6F6DAA64, ("push", "3")),
    (0X6F6DAA66, ("push", "0x64")),
    (0X6F6DAA68, ("lea", "eax, [edi + 0xea]")),
    (0X6F6DAA6E, ("mov", "edx, esi")),
    (0X6F6DAA70, ("push", "eax")),
    (0X6F6DAA71, ("mov", "ecx, 0x6fa521e8")),
    (0X6F6DAA76, ("call", "0x6f7020d0")),
    (0X6F6DAA7B, ("mov", "esi, dword ptr [ebp - 0x184]")),
    (0X6F6DAA81, ("mov", "edi, 1")),
    (0X6F6DAA86, ("mov", "ecx, dword ptr [ebp - 0x17c]")),
    (0X6F6DAA8C, ("inc", "esi")),
    (0X6F6DAA8D, ("add", "ecx, 0x150")),
    (0X6F6DAA93, ("mov", "dword ptr [ebp - 0x184], esi")),
    (0X6F6DAA99, ("mov", "dword ptr [ebp - 0x17c], ecx")),
    (0X6F6DAA9F, ("cmp", "esi, dword ptr [ebp - 0x190]")),
    (0X6F6DAAA5, ("jb", "0x6f6da940")),
    (0X6F6DAAAB, ("mov", "eax, dword ptr [ebp - 0x18c]")),
    (0X6F6DAAB1, ("test", "eax, eax")),
    (0X6F6DAAB3, ("je", "0x6f6daac4")),
    (0X6F6DAAB5, ("push", "0")),
    (0X6F6DAAB7, ("push", "-2")),
    (0X6F6DAAB9, ("push", "0x6fbb2a5c")),
    (0X6F6DAABE, ("push", "eax")),
    (0X6F6DAABF, ("call", "0x6f1205ce")),
    (0X6F6DAAC4, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0X6F6DAAC7, ("mov", "dword ptr fs:[0], ecx")),
    (0X6F6DAACE, ("pop", "ecx")),
    (0X6F6DAACF, ("pop", "edi")),
    (0X6F6DAAD0, ("pop", "esi")),
    (0X6F6DAAD1, ("pop", "ebx")),
    (0X6F6DAAD2, ("mov", "ecx, dword ptr [ebp - 0x10]")),
    (0X6F6DAAD5, ("xor", "ecx, ebp")),
    (0X6F6DAAD7, ("call", "0x6f771125")),
    (0X6F6DAADC, ("mov", "esp, ebp")),
    (0X6F6DAADE, ("pop", "ebp")),
    (0X6F6DAADF, ("ret", "")),
]  # 270 ins [0x6f6da700,0x6f6daae0)
SEQ_D2B = [
    (0X6F6DAAE0, ("push", "ebp")),
    (0X6F6DAAE1, ("mov", "ebp, esp")),
    (0X6F6DAAE3, ("push", "dword ptr [ebp + 0x10]")),
    (0X6F6DAAE6, ("mov", "eax, dword ptr [ecx]")),
    (0X6F6DAAE8, ("push", "dword ptr [ebp + 0xc]")),
    (0X6F6DAAEB, ("push", "2")),
    (0X6F6DAAED, ("push", "dword ptr [ebp + 8]")),
    (0X6F6DAAF0, ("call", "dword ptr [eax + 0x14]")),
    (0X6F6DAAF3, ("pop", "ebp")),
    (0X6F6DAAF4, ("ret", "0xc")),
]  # 10 ins [0x6f6daae0,0x6f6daaf7)
SEQ_D3 = [
    (0X6F6F5C40, ("push", "ebp")),
    (0X6F6F5C41, ("mov", "ebp, esp")),
    (0X6F6F5C43, ("sub", "esp, 0x110")),
    (0X6F6F5C49, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0X6F6F5C4E, ("xor", "eax, ebp")),
    (0X6F6F5C50, ("mov", "dword ptr [ebp - 4], eax")),
    (0X6F6F5C53, ("push", "esi")),
    (0X6F6F5C54, ("push", "0")),
    (0X6F6F5C56, ("push", "1")),
    (0X6F6F5C58, ("lea", "eax, [ebp - 0x110]")),
    (0X6F6F5C5E, ("mov", "esi, ecx")),
    (0X6F6F5C60, ("push", "eax")),
    (0X6F6F5C61, ("lea", "eax, [ebp - 0x10c]")),
    (0X6F6F5C67, ("push", "eax")),
    (0X6F6F5C68, ("push", "esi")),
    (0X6F6F5C69, ("call", "0x6f12069a")),
    (0X6F6F5C6E, ("test", "eax, eax")),
    (0X6F6F5C70, ("je", "0x6f6f5c87")),
    (0X6F6F5C72, ("mov", "eax, dword ptr [ebp - 0x10c]")),
    (0X6F6F5C78, ("pop", "esi")),
    (0X6F6F5C79, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0X6F6F5C7C, ("xor", "ecx, ebp")),
    (0X6F6F5C7E, ("call", "0x6f771125")),
    (0X6F6F5C83, ("mov", "esp, ebp")),
    (0X6F6F5C85, ("pop", "ebp")),
    (0X6F6F5C86, ("ret", "")),
    (0X6F6F5C87, ("push", "0x7fffffff")),
    (0X6F6F5C8C, ("push", "0x6fa57ed8")),
    (0X6F6F5C91, ("lea", "eax, [ebp - 0x108]")),
    (0X6F6F5C97, ("push", "eax")),
    (0X6F6F5C98, ("call", "0x6f120634")),
    (0X6F6F5C9D, ("push", "0x7fffffff")),
    (0X6F6F5CA2, ("push", "esi")),
    (0X6F6F5CA3, ("lea", "eax, [ebp - 0x108]")),
    (0X6F6F5CA9, ("push", "eax")),
    (0X6F6F5CAA, ("call", "0x6f12063a")),
    (0X6F6F5CAF, ("push", "0")),
    (0X6F6F5CB1, ("push", "1")),
    (0X6F6F5CB3, ("lea", "eax, [ebp - 0x110]")),
    (0X6F6F5CB9, ("push", "eax")),
    (0X6F6F5CBA, ("lea", "eax, [ebp - 0x10c]")),
    (0X6F6F5CC0, ("push", "eax")),
    (0X6F6F5CC1, ("lea", "eax, [ebp - 0x108]")),
    (0X6F6F5CC7, ("push", "eax")),
    (0X6F6F5CC8, ("call", "0x6f12069a")),
    (0X6F6F5CCD, ("test", "eax, eax")),
    (0X6F6F5CCF, ("jne", "0x6f6f5c72")),
    (0X6F6F5CD1, ("push", "esi")),
    (0X6F6F5CD2, ("mov", "edx, 0x6fa52ca8")),
    (0X6F6F5CD7, ("mov", "ecx, 0x6f956938")),
    (0X6F6F5CDC, ("call", "0x6f702890")),
    (0X6F6F5CE1, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0X6F6F5CE4, ("xor", "eax, eax")),
    (0X6F6F5CE6, ("xor", "ecx, ebp")),
    (0X6F6F5CE8, ("pop", "esi")),
    (0X6F6F5CE9, ("call", "0x6f771125")),
    (0X6F6F5CEE, ("mov", "esp, ebp")),
    (0X6F6F5CF0, ("pop", "ebp")),
    (0X6F6F5CF1, ("ret", "")),
]  # 59 ins [0x6f6f5c40,0x6f6f5cf2)
SEQ_D4 = [
    (0X6F704C00, ("push", "ebp")),
    (0X6F704C01, ("mov", "ebp, esp")),
    (0X6F704C03, ("sub", "esp, 0x328")),
    (0X6F704C09, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0X6F704C0E, ("xor", "eax, ebp")),
    (0X6F704C10, ("mov", "dword ptr [ebp - 4], eax")),
    (0X6F704C13, ("push", "esi")),
    (0X6F704C14, ("push", "edi")),
    (0X6F704C15, ("mov", "edi, ecx")),
    (0X6F704C17, ("mov", "dword ptr [ebp - 0x318], edx")),
    (0X6F704C1D, ("push", "edi")),
    (0X6F704C1E, ("call", "0x6f1206e2")),
    (0X6F704C23, ("mov", "edx, eax")),
    (0X6F704C25, ("xor", "ecx, ecx")),
    (0X6F704C27, ("xor", "esi, esi")),
    (0X6F704C29, ("mov", "dword ptr [ebp - 0x320], edx")),
    (0X6F704C2F, ("mov", "dword ptr [ebp - 0x314], ecx")),
    (0X6F704C35, ("test", "edx, edx")),
    (0X6F704C37, ("jle", "0x6f704cac")),
    (0X6F704C39, ("lea", "esp, [esp]")),
    (0X6F704C40, ("mov", "al, byte ptr [edi + esi]")),
    (0X6F704C43, ("cmp", "al, 0x7c")),
    (0X6F704C45, ("jne", "0x6f704c82")),
    (0X6F704C47, ("movsx", "eax, byte ptr [edi + esi + 1]")),
    (0X6F704C4C, ("add", "eax, -0x43")),
    (0X6F704C4F, ("cmp", "eax, 0x2b")),
    (0X6F704C52, ("ja", "0x6f704c7c")),
    (0X6F704C54, ("movzx", "eax, byte ptr [eax + 0x6f704e38]")),
    (0X6F704C5B, ("jmp", "dword ptr [eax*4 + 0x6f704e2c]")),
    (0X6F704C62, ("mov", "eax, dword ptr [ebp - 0x318]")),
    (0X6F704C68, ("mov", "byte ptr [eax + ecx], 0xa")),
    (0X6F704C6C, ("inc", "ecx")),
    (0X6F704C6D, ("mov", "dword ptr [ebp - 0x314], ecx")),
    (0X6F704C73, ("inc", "esi")),
    (0X6F704C74, ("jmp", "0x6f704e0b")),
    (0X6F704C79, ("add", "esi, 8")),
    (0X6F704C7C, ("inc", "esi")),
    (0X6F704C7D, ("jmp", "0x6f704e0b")),
    (0X6F704C82, ("cmp", "al, 0x3c")),
    (0X6F704C84, ("jne", "0x6f704df5")),
    (0X6F704C8A, ("inc", "esi")),
    (0X6F704C8B, ("xor", "eax, eax")),
    (0X6F704C8D, ("cmp", "esi, edx")),
    (0X6F704C8F, ("jge", "0x6f704cac")),
    (0X6F704C91, ("mov", "cl, byte ptr [edi + esi]")),
    (0X6F704C94, ("cmp", "cl, 0x2c")),
    (0X6F704C97, ("je", "0x6f704cc8")),
    (0X6F704C99, ("mov", "byte ptr [ebp + eax - 0x20c], cl")),
    (0X6F704CA0, ("inc", "esi")),
    (0X6F704CA1, ("inc", "eax")),
    (0X6F704CA2, ("cmp", "esi, edx")),
    (0X6F704CA4, ("jl", "0x6f704c91")),
    (0X6F704CA6, ("mov", "ecx, dword ptr [ebp - 0x314]")),
    (0X6F704CAC, ("mov", "eax, dword ptr [ebp - 0x318]")),
    (0X6F704CB2, ("pop", "edi")),
    (0X6F704CB3, ("pop", "esi")),
    (0X6F704CB4, ("mov", "byte ptr [eax + ecx], 0")),
    (0X6F704CB8, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0X6F704CBB, ("xor", "ecx, ebp")),
    (0X6F704CBD, ("call", "0x6f771125")),
    (0X6F704CC2, ("mov", "esp, ebp")),
    (0X6F704CC4, ("pop", "ebp")),
    (0X6F704CC5, ("ret", "4")),
    (0X6F704CC8, ("cmp", "eax, 0x104")),
    (0X6F704CCD, ("jae", "0x6f704e25")),
    (0X6F704CD3, ("inc", "esi")),
    (0X6F704CD4, ("mov", "byte ptr [ebp + eax - 0x20c], 0")),
    (0X6F704CDC, ("xor", "ecx, ecx")),
    (0X6F704CDE, ("cmp", "esi, edx")),
    (0X6F704CE0, ("jge", "0x6f704ca6")),
    (0X6F704CE2, ("mov", "al, byte ptr [edi + esi]")),
    (0X6F704CE5, ("cmp", "al, 0x2c")),
    (0X6F704CE7, ("je", "0x6f704cfc")),
    (0X6F704CE9, ("cmp", "al, 0x3e")),
    (0X6F704CEB, ("je", "0x6f704cfc")),
    (0X6F704CED, ("mov", "byte ptr [ebp + ecx - 0x310], al")),
    (0X6F704CF4, ("inc", "esi")),
    (0X6F704CF5, ("inc", "ecx")),
    (0X6F704CF6, ("cmp", "esi, edx")),
    (0X6F704CF8, ("jl", "0x6f704ce2")),
    (0X6F704CFA, ("jmp", "0x6f704ca6")),
    (0X6F704CFC, ("cmp", "ecx, 0x104")),
    (0X6F704D02, ("jae", "0x6f704e25")),
    (0X6F704D08, ("mov", "al, byte ptr [edi + esi]")),
    (0X6F704D0B, ("inc", "esi")),
    (0X6F704D0C, ("mov", "byte ptr [ebp + ecx - 0x310], 0")),
    (0X6F704D14, ("mov", "dword ptr [ebp - 0x328], 0")),
    (0X6F704D1E, ("mov", "dword ptr [ebp - 0x31c], 0")),
    (0X6F704D28, ("cmp", "al, 0x2c")),
    (0X6F704D2A, ("jne", "0x6f704d4d")),
    (0X6F704D2C, ("xor", "ecx, ecx")),
    (0X6F704D2E, ("cmp", "byte ptr [edi + esi], 0x25")),
    (0X6F704D32, ("sete", "cl")),
    (0X6F704D35, ("mov", "dword ptr [ebp - 0x328], ecx")),
    (0X6F704D3B, ("xor", "ecx, ecx")),
    (0X6F704D3D, ("cmp", "byte ptr [edi + esi], 0x2b")),
    (0X6F704D41, ("sete", "cl")),
    (0X6F704D44, ("add", "esi, 2")),
    (0X6F704D47, ("mov", "dword ptr [ebp - 0x31c], ecx")),
    (0X6F704D4D, ("lea", "edx, [ebp - 0x310]")),
    (0X6F704D53, ("dec", "esi")),
    (0X6F704D54, ("lea", "ecx, [ebp - 0x20c]")),
    (0X6F704D5A, ("call", "0x6f7023a0")),
    (0X6F704D5F, ("cmp", "dword ptr [ebp - 0x328], 0")),
    (0X6F704D66, ("fstp", "dword ptr [ebp - 0x324]")),
    (0X6F704D6C, ("movss", "xmm0, dword ptr [ebp - 0x324]")),
    (0X6F704D74, ("je", "0x6f704d7e")),
    (0X6F704D76, ("mulss", "xmm0, dword ptr [0x6f9517b8]")),
    (0X6F704D7E, ("cmp", "dword ptr [ebp - 0x31c], 0")),
    (0X6F704D85, ("je", "0x6f704d96")),
    (0X6F704D87, ("cvtps2pd", "xmm0, xmm0")),
    (0X6F704D8A, ("andpd", "xmm0, xmmword ptr [0x6f95a890]")),
    (0X6F704D92, ("cvtpd2ps", "xmm0, xmm0")),
    (0X6F704D96, ("cvttss2si", "eax, xmm0")),
    (0X6F704D9A, ("push", "eax")),
    (0X6F704D9B, ("push", "0x6f952fb0")),
    (0X6F704DA0, ("lea", "eax, [ebp - 0x108]")),
    (0X6F704DA6, ("push", "0x104")),
    (0X6F704DAB, ("push", "eax")),
    (0X6F704DAC, ("call", "0x6f1205d4")),
    (0X6F704DB1, ("add", "esp, 0x10")),
    (0X6F704DB4, ("lea", "eax, [ebp - 0x108]")),
    (0X6F704DBA, ("push", "eax")),
    (0X6F704DBB, ("call", "0x6f1206e2")),
    (0X6F704DC0, ("mov", "ecx, dword ptr [ebp - 0x314]")),
    (0X6F704DC6, ("mov", "dword ptr [ebp - 0x31c], eax")),
    (0X6F704DCC, ("test", "eax, eax")),
    (0X6F704DCE, ("jle", "0x6f704e05")),
    (0X6F704DD0, ("add", "ecx, dword ptr [ebp - 0x318]")),
    (0X6F704DD6, ("push", "eax")),
    (0X6F704DD7, ("lea", "eax, [ebp - 0x108]")),
    (0X6F704DDD, ("push", "eax")),
    (0X6F704DDE, ("push", "ecx")),
    (0X6F704DDF, ("call", "0x6f771a66")),
    (0X6F704DE4, ("mov", "ecx, dword ptr [ebp - 0x314]")),
    (0X6F704DEA, ("add", "esp, 0xc")),
    (0X6F704DED, ("add", "ecx, dword ptr [ebp - 0x31c]")),
    (0X6F704DF3, ("jmp", "0x6f704dff")),
    (0X6F704DF5, ("mov", "edx, dword ptr [ebp - 0x318]")),
    (0X6F704DFB, ("mov", "byte ptr [edx + ecx], al")),
    (0X6F704DFE, ("inc", "ecx")),
    (0X6F704DFF, ("mov", "dword ptr [ebp - 0x314], ecx")),
    (0X6F704E05, ("mov", "edx, dword ptr [ebp - 0x320]")),
    (0X6F704E0B, ("mov", "eax, dword ptr [ebp + 8]")),
    (0X6F704E0E, ("dec", "eax")),
    (0X6F704E0F, ("cmp", "ecx, eax")),
    (0X6F704E11, ("jge", "0x6f704cac")),
    (0X6F704E17, ("inc", "esi")),
    (0X6F704E18, ("cmp", "esi, edx")),
    (0X6F704E1A, ("jl", "0x6f704c40")),
    (0X6F704E20, ("jmp", "0x6f704cac")),
    (0X6F704E25, ("call", "0x6f771d5e")),
    (0X6F704E2A, ("mov", "edi, edi")),
]  # 153 ins [0x6f704c00,0x6f704e2c)
SEQ_D6 = [
    (0X6F6EA070, ("push", "ebp")),
    (0X6F6EA071, ("mov", "ebp, esp")),
    (0X6F6EA073, ("sub", "esp, 0xc")),
    (0X6F6EA076, ("push", "ebx")),
    (0X6F6EA077, ("xor", "ebx, ebx")),
    (0X6F6EA079, ("mov", "dword ptr [ebp - 0xc], ecx")),
    (0X6F6EA07C, ("mov", "dword ptr [ebp - 4], ebx")),
    (0X6F6EA07F, ("cmp", "dword ptr [ecx + 4], ebx")),
    (0X6F6EA082, ("jbe", "0x6f6ea123")),
    (0X6F6EA088, ("xor", "eax, eax")),
    (0X6F6EA08A, ("push", "esi")),
    (0X6F6EA08B, ("mov", "dword ptr [ebp - 8], eax")),
    (0X6F6EA08E, ("push", "edi")),
    (0X6F6EA08F, ("nop", "")),
    (0X6F6EA090, ("mov", "esi, dword ptr [ecx + 8]")),
    (0X6F6EA093, ("xor", "edi, edi")),
    (0X6F6EA095, ("add", "esi, eax")),
    (0X6F6EA097, ("cmp", "dword ptr [esi + 0x44], edi")),
    (0X6F6EA09A, ("jbe", "0x6f6ea0c6")),
    (0X6F6EA09C, ("xor", "ebx, ebx")),
    (0X6F6EA09E, ("mov", "edi, edi")),
    (0X6F6EA0A0, ("mov", "eax, dword ptr [esi + 0x48]")),
    (0X6F6EA0A3, ("mov", "eax, dword ptr [eax + ebx + 0x10]")),
    (0X6F6EA0A7, ("test", "eax, eax")),
    (0X6F6EA0A9, ("je", "0x6f6ea0ba")),
    (0X6F6EA0AB, ("push", "0")),
    (0X6F6EA0AD, ("push", "-2")),
    (0X6F6EA0AF, ("push", "0x6fb7e030")),
    (0X6F6EA0B4, ("push", "eax")),
    (0X6F6EA0B5, ("call", "0x6f1205ce")),
    (0X6F6EA0BA, ("inc", "edi")),
    (0X6F6EA0BB, ("add", "ebx, 0x18")),
    (0X6F6EA0BE, ("cmp", "edi, dword ptr [esi + 0x44]")),
    (0X6F6EA0C1, ("jb", "0x6f6ea0a0")),
    (0X6F6EA0C3, ("mov", "ebx, dword ptr [ebp - 4]")),
    (0X6F6EA0C6, ("mov", "eax, dword ptr [esi + 0x48]")),
    (0X6F6EA0C9, ("test", "eax, eax")),
    (0X6F6EA0CB, ("je", "0x6f6ea0dc")),
    (0X6F6EA0CD, ("push", "0")),
    (0X6F6EA0CF, ("push", "-2")),
    (0X6F6EA0D1, ("push", "0x6fbb3630")),
    (0X6F6EA0D6, ("push", "eax")),
    (0X6F6EA0D7, ("call", "0x6f1205ce")),
    (0X6F6EA0DC, ("mov", "eax, dword ptr [esi + 0x38]")),
    (0X6F6EA0DF, ("test", "eax, eax")),
    (0X6F6EA0E1, ("je", "0x6f6ea0f2")),
    (0X6F6EA0E3, ("push", "0")),
    (0X6F6EA0E5, ("push", "-2")),
    (0X6F6EA0E7, ("push", "0x6fb7e010")),
    (0X6F6EA0EC, ("push", "eax")),
    (0X6F6EA0ED, ("call", "0x6f1205ce")),
    (0X6F6EA0F2, ("mov", "eax, dword ptr [esi + 0x28]")),
    (0X6F6EA0F5, ("test", "eax, eax")),
    (0X6F6EA0F7, ("je", "0x6f6ea108")),
    (0X6F6EA0F9, ("push", "0")),
    (0X6F6EA0FB, ("push", "-2")),
    (0X6F6EA0FD, ("push", "0x6fb7df54")),
    (0X6F6EA102, ("push", "eax")),
    (0X6F6EA103, ("call", "0x6f1205ce")),
    (0X6F6EA108, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0X6F6EA10B, ("inc", "ebx")),
    (0X6F6EA10C, ("mov", "eax, dword ptr [ebp - 8]")),
    (0X6F6EA10F, ("add", "eax, 0x50")),
    (0X6F6EA112, ("mov", "dword ptr [ebp - 4], ebx")),
    (0X6F6EA115, ("mov", "dword ptr [ebp - 8], eax")),
    (0X6F6EA118, ("cmp", "ebx, dword ptr [ecx + 4]")),
    (0X6F6EA11B, ("jb", "0x6f6ea090")),
    (0X6F6EA121, ("pop", "edi")),
    (0X6F6EA122, ("pop", "esi")),
    (0X6F6EA123, ("mov", "eax, dword ptr [ecx + 8]")),
    (0X6F6EA126, ("pop", "ebx")),
    (0X6F6EA127, ("test", "eax, eax")),
    (0X6F6EA129, ("je", "0x6f6ea13a")),
    (0X6F6EA12B, ("push", "0")),
    (0X6F6EA12D, ("push", "-2")),
    (0X6F6EA12F, ("push", "0x6fbb354c")),
    (0X6F6EA134, ("push", "eax")),
    (0X6F6EA135, ("call", "0x6f1205ce")),
    (0X6F6EA13A, ("mov", "esp, ebp")),
    (0X6F6EA13C, ("pop", "ebp")),
    (0X6F6EA13D, ("ret", "")),
]  # 81 ins [0x6f6ea070,0x6f6ea13e)
SEQ_D7 = [
    (0X6F746910, ("push", "ebp")),
    (0X6F746911, ("mov", "ebp, esp")),
    (0X6F746913, ("push", "ecx")),
    (0X6F746914, ("push", "edi")),
    (0X6F746915, ("push", "1")),
    (0X6F746917, ("push", "dword ptr [ebp + 8]")),
    (0X6F74691A, ("mov", "edi, ecx")),
    (0X6F74691C, ("call", "0x6f745b10")),
    (0X6F746921, ("cmp", "eax, -1")),
    (0X6F746924, ("je", "0x6f7469b5")),
    (0X6F74692A, ("push", "ebx")),
    (0X6F74692B, ("imul", "ebx, eax, 0x2c")),
    (0X6F74692E, ("mov", "eax, dword ptr [edi + 0x3c]")),
    (0X6F746931, ("add", "eax, ebx")),
    (0X6F746933, ("push", "esi")),
    (0X6F746934, ("xor", "esi, esi")),
    (0X6F746936, ("mov", "ecx, dword ptr [eax + 4]")),
    (0X6F746939, ("mov", "dword ptr [ebp + 8], ecx")),
    (0X6F74693C, ("cmp", "dword ptr [eax + 0xc], esi")),
    (0X6F74693F, ("jbe", "0x6f74695b")),
    (0X6F746941, ("push", "ecx")),
    (0X6F746942, ("mov", "ecx, dword ptr [eax + 0x10]")),
    (0X6F746945, ("mov", "ecx, dword ptr [ecx + esi*4]")),
    (0X6F746948, ("call", "0x6f746850")),
    (0X6F74694D, ("mov", "eax, dword ptr [edi + 0x3c]")),
    (0X6F746950, ("inc", "esi")),
    (0X6F746951, ("mov", "ecx, dword ptr [ebp + 8]")),
    (0X6F746954, ("add", "eax, ebx")),
    (0X6F746956, ("cmp", "esi, dword ptr [eax + 0xc]")),
    (0X6F746959, ("jb", "0x6f746941")),
    (0X6F74695B, ("mov", "ecx, dword ptr [edi + 0x38]")),
    (0X6F74695E, ("add", "ebx, dword ptr [edi + 0x3c]")),
    (0X6F746961, ("dec", "ecx")),
    (0X6F746962, ("mov", "dword ptr [ebp - 4], ecx")),
    (0X6F746965, ("imul", "ecx, ecx, 0x2c")),
    (0X6F746968, ("add", "ecx, dword ptr [edi + 0x3c]")),
    (0X6F74696B, ("mov", "dword ptr [ebp + 8], ecx")),
    (0X6F74696E, ("mov", "eax, dword ptr [ecx]")),
    (0X6F746970, ("lea", "esi, [ecx + 8]")),
    (0X6F746973, ("mov", "dword ptr [ebx], eax")),
    (0X6F746975, ("mov", "eax, dword ptr [ecx + 4]")),
    (0X6F746978, ("mov", "dword ptr [ebx + 4], eax")),
    (0X6F74697B, ("lea", "eax, [ebx + 8]")),
    (0X6F74697E, ("cmp", "eax, esi")),
    (0X6F746980, ("je", "0x6f746992")),
    (0X6F746982, ("push", "dword ptr [esi + 8]")),
    (0X6F746985, ("mov", "ecx, eax")),
    (0X6F746987, ("push", "dword ptr [esi + 4]")),
    (0X6F74698A, ("call", "0x6f746c60")),
    (0X6F74698F, ("mov", "ecx, dword ptr [ebp + 8]")),
    (0X6F746992, ("mov", "eax, dword ptr [esi + 0xc]")),
    (0X6F746995, ("push", "dword ptr [ebp - 4]")),
    (0X6F746998, ("mov", "dword ptr [ebx + 0x14], eax")),
    (0X6F74699B, ("movdqu", "xmm0, xmmword ptr [ecx + 0x18]")),
    (0X6F7469A0, ("movdqu", "xmmword ptr [ebx + 0x18], xmm0")),
    (0X6F7469A5, ("mov", "eax, dword ptr [ecx + 0x28]")),
    (0X6F7469A8, ("lea", "ecx, [edi + 0x34]")),
    (0X6F7469AB, ("mov", "dword ptr [ebx + 0x28], eax")),
    (0X6F7469AE, ("call", "0x6f746d70")),
    (0X6F7469B3, ("pop", "esi")),
    (0X6F7469B4, ("pop", "ebx")),
    (0X6F7469B5, ("pop", "edi")),
    (0X6F7469B6, ("mov", "esp, ebp")),
    (0X6F7469B8, ("pop", "ebp")),
    (0X6F7469B9, ("ret", "4")),
]  # 65 ins [0x6f746910,0x6f7469bc)
SEQ_D8 = [
    (0X6F727FD0, ("push", "ebp")),
    (0X6F727FD1, ("mov", "ebp, esp")),
    (0X6F727FD3, ("push", "-1")),
    (0X6F727FD5, ("push", "0x6f932c81")),
    (0X6F727FDA, ("mov", "eax, dword ptr fs:[0]")),
    (0X6F727FE0, ("push", "eax")),
    (0X6F727FE1, ("push", "ecx")),
    (0X6F727FE2, ("push", "esi")),
    (0X6F727FE3, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0X6F727FE8, ("xor", "eax, ebp")),
    (0X6F727FEA, ("push", "eax")),
    (0X6F727FEB, ("lea", "eax, [ebp - 0xc]")),
    (0X6F727FEE, ("mov", "dword ptr fs:[0], eax")),
    (0X6F727FF4, ("mov", "esi, ecx")),
    (0X6F727FF6, ("cmp", "dword ptr [ebp + 8], 0")),
    (0X6F727FFA, ("je", "0x6f728056")),
    (0X6F727FFC, ("cmp", "dword ptr [esi + 0x78c], 0")),
    (0X6F728003, ("jne", "0x6f728056")),
    (0X6F728005, ("push", "0")),
    (0X6F728007, ("push", "0x112")),
    (0X6F72800C, ("push", "0x6fa58b58")),
    (0X6F728011, ("push", "0x48")),
    (0X6F728013, ("call", "0x6f120628")),
    (0X6F728018, ("mov", "dword ptr [ebp + 8], eax")),
    (0X6F72801B, ("mov", "dword ptr [ebp - 0x10], eax")),
    (0X6F72801E, ("mov", "dword ptr [ebp - 4], 0")),
    (0X6F728025, ("test", "eax, eax")),
    (0X6F728027, ("je", "0x6f728035")),
    (0X6F728029, ("push", "esi")),
    (0X6F72802A, ("mov", "ecx, eax")),
    (0X6F72802C, ("call", "0x6f7445a0")),
    (0X6F728031, ("mov", "ecx, eax")),
    (0X6F728033, ("jmp", "0x6f728037")),
    (0X6F728035, ("xor", "ecx, ecx")),
    (0X6F728037, ("mov", "eax, dword ptr [esi + 0x970]")),
    (0X6F72803D, ("shr", "eax, 0xc")),
    (0X6F728040, ("and", "eax, 1")),
    (0X6F728043, ("mov", "dword ptr [ebp - 4], 0xffffffff")),
    (0X6F72804A, ("push", "eax")),
    (0X6F72804B, ("mov", "dword ptr [esi + 0x78c], ecx")),
    (0X6F728051, ("call", "0x6f745ac0")),
    (0X6F728056, ("mov", "eax, dword ptr [esi + 0x78c]")),
    (0X6F72805C, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0X6F72805F, ("mov", "dword ptr fs:[0], ecx")),
    (0X6F728066, ("pop", "ecx")),
    (0X6F728067, ("pop", "esi")),
    (0X6F728068, ("mov", "esp, ebp")),
    (0X6F72806A, ("pop", "ebp")),
    (0X6F72806B, ("ret", "4")),
]  # 49 ins [0x6f727fd0,0x6f72806e)


# ---------- X 指令级小解释器（纯 python·步数上限护栏·零 unicorn/执行台） ----------
import re

M32 = 0xFFFFFFFF
REGS = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
R8 = {"al": ("eax", 0), "cl": ("ecx", 0), "dl": ("edx", 0), "bl": ("ebx", 0)}
SENTINEL = 0xDEAD0000
STACK_TOP = 0x30008000
POISON = 0xCD


def norm(tok):
    return tok.replace("fs:[", "[")


class Emu:
    """只实现本刀钉值表路径用到的指令形（byte/dword/xmm16 内存·8 位寄存器 al/cl）。"""

    def __init__(self, tables, stubs):
        self.code = {}
        self.nxt = {}
        self.entries = set()
        for seq in tables:
            self.entries.add(seq[0][0])
            for k, (a, ins) in enumerate(seq):
                self.code[a] = ins
                self.nxt[a] = seq[k + 1][0] if k + 1 < len(seq) else None
        self.stubs = stubs
        self.regs = {r: 0 for r in REGS}
        self.xmm = {}
        self.mem = {}
        self.flags = {"zf": False, "sf": False, "of": False, "cf": False}
        self.calls = []
        self.steps = 0

    def rb(self, a):
        return self.mem.get(a & M32, 0)

    def rd(self, a):
        a &= M32
        m = self.mem
        return m.get(a, 0) | m.get(a + 1, 0) << 8 | m.get(a + 2, 0) << 16 | m.get(a + 3, 0) << 24

    def rd16(self, a):
        a &= M32
        return bytes(self.rb(a + k) for k in range(16))

    def wrb(self, a, v):
        self.mem[a & M32] = v & 0xFF

    def wr(self, a, v):
        a &= M32
        for k in range(4):
            self.mem[a + k] = (v >> (8 * k)) & 0xFF

    def wr16(self, a, b):
        for k in range(16):
            self.wrb(a + k, b[k])

    def push(self, v):
        self.regs["esp"] = (self.regs["esp"] - 4) & M32
        self.wr(self.regs["esp"], v)

    def pop(self):
        v = self.rd(self.regs["esp"])
        self.regs["esp"] = (self.regs["esp"] + 4) & M32
        return v

    def mem_addr(self, s):
        bases = []
        index = None
        scale = 1
        disp = 0
        for tok in re.sub(r"\s+", "", s).replace("-", "+-").split("+"):
            if not tok:
                continue
            if "*" in tok:
                r, sc = tok.split("*")
                index = r.strip()
                scale = int(sc)
            elif tok in REGS:
                bases.append(tok)
            else:
                disp += int(tok, 0)
        a = disp
        for b in bases:
            a += self.regs[b]
        if index:
            a += self.regs[index] * scale
        return a & M32

    def val(self, tok):
        tok = norm(tok).strip()
        if tok in REGS:
            return self.regs[tok]
        if tok in R8:
            p, sh = R8[tok]
            return (self.regs[p] >> sh) & 0xFF
        if tok.startswith("dword ptr ["):
            return self.rd(self.mem_addr(tok[11:-1]))
        if tok.startswith("byte ptr ["):
            return self.rb(self.mem_addr(tok[10:-1]))
        if tok.startswith("xmmword ptr ["):
            return int.from_bytes(self.rd16(self.mem_addr(tok[13:-1])), "little")
        return int(tok, 0) & M32

    def dst(self, tok):
        tok = norm(tok).strip()
        if tok in REGS:
            return ("r", tok, 4)
        if tok in R8:
            return ("r8", tok, 1)
        if tok.startswith("xmm"):
            return ("xmm", tok, 16)
        if tok.startswith("byte ptr ["):
            return ("m", self.mem_addr(tok[10:-1]), 1)
        if tok.startswith("xmmword ptr ["):
            return ("m16", self.mem_addr(tok[13:-1]), 16)
        return ("m", self.mem_addr(tok[11:-1]), 4)

    def setf(self, res, x=None, y=None):
        res &= M32
        self.flags["zf"] = res == 0
        self.flags["sf"] = bool(res >> 31)
        self.flags["of"] = False
        self.flags["cf"] = False if x is None else (x & M32) < (y & M32)

    def store(self, d, v):
        if d[0] == "r":
            self.regs[d[1]] = v & M32
        elif d[0] == "r8":
            p, sh = R8[d[1]]
            cur = self.regs[p]
            self.regs[p] = (cur & ~(0xFF << sh) | (v & 0xFF) << sh) & M32
        elif d[0] == "xmm":
            self.xmm[d[1]] = v & ((1 << 128) - 1)
        elif d[2] == 1:
            self.wrb(d[1], v)
        elif d[0] == "m16":
            self.wr16(d[1], (v & ((1 << 128) - 1)).to_bytes(16, "little"))
        else:
            self.wr(d[1], v)

    def run(self, entry, max_steps=200000):
        pc = entry
        while pc != SENTINEL:
            self.steps += 1
            if self.steps > max_steps:
                raise RuntimeError("step cap")
            mn, ops = self.code[pc]
            ops = norm(ops)
            a = [t.strip().rstrip(",") for t in ops.split(",")] if ops else []
            naddr = self.nxt[pc]
            if mn == "push":
                self.push(self.val(ops))
            elif mn == "pop":
                self.regs[ops] = self.pop()
            elif mn == "mov":
                self.store(self.dst(a[0]), self.val(a[1]))
            elif mn in ("movzx", "movsx"):
                v = self.val(a[1])
                if mn == "movsx" and "byte" in a[1]:
                    v = v - 0x100 if v >= 0x80 else v
                else:
                    v &= 0xFF
                self.store(self.dst(a[0]), v)
            elif mn == "lea":
                self.regs[a[0]] = self.mem_addr(a[1][1:-1])
            elif mn in ("add", "sub", "xor", "and", "cmp", "test"):
                x, y = self.val(a[0]), self.val(a[1])
                r = {"add": x + y, "sub": x - y, "xor": x ^ y, "and": x & y,
                     "cmp": x - y, "test": x & y}[mn]
                self.setf(r, x, y)
                if mn not in ("cmp", "test"):
                    self.store(self.dst(a[0]), r)
            elif mn == "imul":
                self.regs[a[0]] = (self.val(a[1]) * self.val(a[2])) & M32
            elif mn in ("dec", "inc"):
                r = self.val(ops) + (-1 if mn == "dec" else 1)
                self.setf(r)
                self.store(self.dst(ops), r)
            elif mn == "shl":
                self.regs[a[0]] = (self.val(a[0]) << (self.val(a[1]) & 31)) & M32
            elif mn == "shr":
                self.regs[a[0]] = (self.val(a[0]) & M32) >> (self.val(a[1]) & 31)
            elif mn == "nop":
                pass
            elif mn == "cmovne":
                if not self.flags["zf"]:
                    self.regs[a[0]] = self.val(a[1])
            elif mn == "jmp":
                naddr = self.val(ops)
            elif mn in ("jne", "je", "jle", "jg", "jl", "jge", "ja", "jae", "jb", "jbe"):
                f = self.flags
                taken = {"jne": not f["zf"], "je": f["zf"],
                         "jle": f["zf"] or (f["sf"] != f["of"]),
                         "jg": (not f["zf"]) and (f["sf"] == f["of"]),
                         "jl": f["sf"] != f["of"], "jge": f["sf"] == f["of"],
                         "ja": (not f["cf"]) and (not f["zf"]), "jae": not f["cf"],
                         "jb": f["cf"], "jbe": f["cf"] or f["zf"]}[mn]
                if taken:
                    naddr = self.val(ops)
            elif mn == "movdqu":
                if "[" not in a[0]:
                    self.xmm[a[0]] = int.from_bytes(self.rd16(self.mem_addr(norm(a[1])[13:-1])), "little")
                else:
                    self.wr16(self.mem_addr(norm(a[0])[13:-1]), self.xmm[a[1]].to_bytes(16, "little"))
            elif mn == "call":
                if ops.startswith("0x"):
                    key = ("fn", int(ops, 0))
                else:
                    key = ("iat", self.mem_addr(ops[11:-1]))
                self.calls.append((key[1], self.regs["ecx"], self.regs["edx"]))
                self.push(naddr)
                naddr = key[1] if key[1] in self.entries else self.stubs[key](self)
            elif mn.startswith("ret"):
                naddr = self.pop()
                if ops:
                    self.regs["esp"] = (self.regs["esp"] + int(ops, 0)) & M32
            else:
                raise RuntimeError("unsupported " + mn)
            pc = naddr
        return self.regs["eax"]


def stub_rec(rec, name, ret, clean, argc=0, action=None):
    """桩：记 (名, ecx, edx, 栈参表)，弹返回址＋清 clean 字节，写 eax。"""
    def fn(e):
        esp = e.regs["esp"]
        ret_addr = e.rd(esp)
        args = [e.rd(esp + 4 + 4 * k) for k in range(argc)]
        rec.append((name, e.regs["ecx"], e.regs["edx"], args))
        if action is not None:
            action(e, args)
        if ret is not None:
            if callable(ret):
                rv = ret(e, args)
            elif ret == "arg0":
                rv = args[0]
            else:
                rv = ret
            e.regs["eax"] = rv & M32
        e.regs["esp"] = (esp + 4 + clean) & M32
        return ret_addr
    return fn


def start(tables, stubs, ecx=0, edx=0, pushes=()):
    e = Emu(tables, stubs)
    e.regs["esp"] = STACK_TOP
    for v in reversed(pushes):
        e.push(v)
    e.push(SENTINEL)   # 返回址压在栈参之上＝真 call 入口形
    e.regs["ecx"] = ecx
    e.regs["edx"] = edx
    return e


def names(rec):
    return [r[0] for r in rec]


# ---------- D1 FUN_6f6d7600 并体＝SoundChannels 容器拆卸体＋SoundInfo 条目装载体 ----------
c1 = census(0x6F6D7600)
sA1 = ins_map(0x6F6D7600, 0x40)
sB1 = ins_map(0x6F6D7640, 0x36D)
KEYS_5 = [cstr(v) for v in (0x6FA52CC8, 0x6FA52CD4, 0x6FA52CE4, 0x6FA52CF0, 0x6FA52CFC)]
FIELDS_14 = [cstr(v) for v in (0x6FA52D04, 0x6FA52D0C, 0x6FA52D14, 0x6FA52D24, 0x6FA52D30,
                               0x6FA52D38, 0x6FA52D44, 0x6FA52D50, 0x6FA52D60, 0x6FA52D6C,
                               0x6FA52D7C, 0x6FA52D8C, 0x6FA52D9C, 0x6FA52DAC)]
PATHS_7 = [cstr(u32(0x6FA50DFC + k * 4)) for k in range(7)]
ok1a = (len(SEQ_D1A) == 19 and all(sA1.get(a) == e for a, e in SEQ_D1A)
        and SEQ_D1A[-1] == (0x6F6D763F, ("ret", "")) and c1["pad"] == 3
        and sA1.get(0x6F6D7615) == ("call", "0x6f1205ce")
        and sA1.get(0x6F6D7639) == ("call", "0x6f701b70")
        and sA1.get(0x6F6D761B) == ("mov", "edx, 0x6f6e7be0")
        and sA1.get(0x6F6D7626) == ("mov", "ecx, 0x6fa52dbc")
        and cstr(0x6FA52DBC) == b"SoundChannels"
        and rb(0x6F6E7BE0, 3) == b"\x55\x8b\xec"   # edx＝元素析构函数真身序言
        and rb(0x6F6D7640, 3) == b"\x55\x8b\xec")  # 体 B 序言零 cc 直贴＝并体
check("D1a.fun6f6d7600A", ok1a,
      "FUN_6f6d7600 体 A＝[0x6f6d7600,0x6f6d7640) 64B·19 条·无序言形 mov eax,[ecx+0x50] 起·裸 ret "
      "@0x6f6d763f·前垫 3 int3＝thiscall (ecx=通道组)＝[ecx+0x50] 非零→Storm!403(ptr,'.?AUSoundDB"
      "Channel@@' 0x6fbb2be0,-2,0)→esi=[ecx+0x48] 容器→三 dword 清零→FUN_6f701b70(ecx=0x6fa52dbc "
      "'SoundChannels', edx=0x6f6e7be0 元素析构函数真身〔55 8b ec 序言〕, push 容器)＝**SoundChannels "
      "容器拆卸体（e0281 表引擎尾注册步既档 callee·元素析构回调形）**；体 A ret 后零 cc 直贴体 B 序言"
      "＝并体形态（增补四十四「941B·265 条·无序言形」沿留措辞勘正＝并体两体）")

ok1b = (len(SEQ_D1B) == 246 and all(sB1.get(a) == e for a, e in SEQ_D1B)
        and SEQ_D1B[-1] == (0x6F6D79AA, ("ret", "4")) and pad(0x6F6D79AD) == 3
        and sB1.get(0x6F6D7650) == ("mov", "ecx, dword ptr [ebx*4 + 0x6fa50dfc]")
        and sB1.get(0x6F6D766C) == ("mov", "edx, 0x6fa52ca8")
        and sB1.get(0x6F6D7671) == ("mov", "ecx, 0x6fa52cc0")
        and sB1.get(0x6F6D7676) == ("call", "0x6f702890")
        and sB1.get(0x6F6D7680) == ("ret", "4")
        and KEYS_5 == [b"SoundName", b"DirectoryBase", b"EAXFlags", b"FileNames", b"Flags"]
        and FIELDS_14 == [b"Volume", b"Pitch", b"PitchVariance", b"Priority", b"Channel",
                          b"MinDistance", b"MaxDistance", b"DistanceCutoff", b"InsideAngle",
                          b"OutsideAngle", b"OutsideVolume", b"OrientationX", b"OrientationY",
                          b"OrientationZ"]
        and PATHS_7 == [b"UI\\SoundInfo\\UnitAckSounds", b"UI\\SoundInfo\\UnitCombatSounds",
                        b"UI\\SoundInfo\\UISounds", b"UI\\SoundInfo\\AmbienceSounds",
                        b"UI\\SoundInfo\\AnimSounds", b"UI\\SoundInfo\\AbilitySounds",
                        b"UI\\SoundInfo\\DialogSounds"]
        and cstr(0x6FA4DBD8) == b"version" and cstr(0x6F98A1C8) == b"WANT3D"
        and vft_in(0x6F6D7640, 0x6F6D7676))
check("D1b.fun6f6d7600B", ok1b,
      "FUN_6f6d7600 体 B＝[0x6f6d7640,0x6f6d79ad) 877B·246 条·55 8b ec＋sub esp,0x60＋帧·栈参 idx "
      "[ebp+8]·ret 4 @0x6f6d79aa·尾垫 3 int3＝**SoundInfo 条目装载体**＝路径表 0x6fa50dfc[idx×4] "
      "（7 项 UI\\SoundInfo\\*Sounds·机器读表）→FUN_6f17c020 测长→零→报告站 0x6f6d7676 '%s \\'%s\\''"
      "×CANTOPEN（增补四十四 B4 既钉站）→非零→五键 get-or-create HDBFIELD（FUN_6f17bdf0·e0229 既档"
      "·caller 21 站含 0x6f6d7640 本体）SoundName/DirectoryBase/EAXFlags/FileNames/Flags→条数环 "
      "FUN_6f17bc80/FUN_6f17c1a0 取列→FUN_6f6c5b90 建条目→14 字段 setter 环（FUN_6f6e7db0 串/"
      "FUN_6f6e7d60 浮点·字段名 14 串机器读表·[esi+0xcc..0x100] 布局）→version 串字段→WANT3D 布尔"
      "（FUN_6f705b70·[esi+0xb8]）→[esi+0xd0] 零→1.0f 缺省（ucomiss+lahf+jp 形）→尾五键释放 "
      "FUN_6f17bc50×5＋FUN_6f17bc30＝**语义正名＝SoundInfo 音效条目装载器（增补四十四 B4 站级空洞"
      "本刀 own-body 补钉）**")

e81, e91, imm1 = scan_xrefs(0x6F6D7600)
hs = host_extent(0x6F6BFEF5)
ok1c = (e81 == [0x6F6BFEF5] and e91 == [] and imm1 == []
        and hs[0] == 0x6F6BFE00 and hs[1] == 0x6F6BFF1B and len(hs[3]) == 69
        and rb(0x6F6BFE00, 3) == b"\x55\x8b\xec" and pad(0x6F6BFF1B) >= 2
        and vft_in(0x6F6BFE00, 0x6F6BFEF5))
check("D1c.fun6f6d7600caller", ok1c,
      "FUN_6f6d7600 caller 谱＝E8 恰 1（E9/imm32 零）＝0x6f6bfef5∈FUN_6f6bfe00 [0x6f6bfe00,"
      "0x6f6bff1b) 283B·69 条·55 8b ec 序言·前垫 4 int3＝**宿主 FUN_6f6bfe00（新钉·全库零在档）**"
      "＝SoundChannels 通道组生命周期宿主（构造/拆卸对语境）")

# ---------- D2 FUN_6f6da700 并体＝TriggerTypes 三表装载体＋vt 转发小体 ----------
c2 = census(0x6F6DA700)
sA2 = ins_map(0x6F6DA700, 0x3E0)
sB2 = ins_map(0x6F6DAAE0, 0x17)
ok2a = (len(SEQ_D2A) == 270 and all(sA2.get(a) == e for a, e in SEQ_D2A)
        and SEQ_D2A[-1] == (0x6F6DAADF, ("ret", "")) and c2["pad"] == 3
        and sA2.get(0x6F6DA705) == ("push", "0x6f9310bb")
        and sA2.get(0x6F6DA73B) == ("mov", "edx, 0x6f6e8630")
        and sA2.get(0x6F6DA746) == ("mov", "ecx, 0x6fa521c4")
        and sA2.get(0x6F6DA910) == ("mov", "edx, 0x6f6e83b0")
        and sA2.get(0x6F6DA915) == ("mov", "ecx, 0x6fa521e8")
        and sA2.get(0x6F6DA98B) == ("call", "0x6f702890")
        and cstr(0x6FA521C4) == b"TriggerTypes" and cstr(0x6FA521D4) == b"TriggerTypeDefaults"
        and cstr(0x6FA521E8) == b"TriggerParams"
        and cstr(0x6FA521F8) == b"WESTRING_ERROR_PARAMWITHBADTYPE"
        and cstr(0x6F96703C) == b"%s (%s)"
        and rb(0x6F6E8630, 3) == b"\x55\x8b\xec" and rb(0x6F6E83B0, 3) == b"\x55\x8b\xec"
        and cstr(0x6FBB2A5C) == b".?AUTrigParamInfo@@"
        and vft_in(0x6F6DA700, 0x6F6DA98B))
check("D2a.fun6f6da700A", ok2a,
      "FUN_6f6da700 体 A＝[0x6f6da700,0x6f6daae0) 1015B·270 条·SEH 帧（短桩 0x6f9310bb）＋cookie·"
      "裸 ret @0x6f6daadf·前垫 3 int3＝thiscall (ecx=触发器库)·零栈参＝**TriggerTypes 三表装载体**＝"
      "[ebx+0x18] 容器复位（FUN_6f6c14c0→FUN_6f701b70(ecx='TriggerTypes', edx=0x6f6e8630 元素析构·"
      "push 容器)）→环 1（计数 [ebx+0x1c]·条目 stride 0x1a0）：TriggerTypes 7 列（FUN_6f701fb0/"
      "6f701ce0/6f7020d0·[+0]/[+0x180]/[+0x184]/0x2c 长串→[+0x28]/0x28→[+0x138]/0x104 名→"
      "FUN_6f6d3a40→[+0x18c] 缺省 -1/[+0x188]）＋TriggerTypeDefaults 2 列（表 0x6fa521d4→[+0x90]/"
      "[+0xf4]）→环 2：TriggerParams 按名查（FUN_6f6cc950）→零→**报告站 0x6f6da98b '%s (%s)'×"
      "'WESTRING_ERROR_PARAMWITHBADTYPE'**（增补四十四 B4 既钉）→非零→槽 [entry_i+0x190] 容量"
      "2 的幂对齐增长（FUN_6f6e0320）→条目 [slot+8]+esi*0x150 数组（Storm!501 拷名＋FUN_6f701fb0 "
      "id＋TriggerParams 2/3 列→[+0x54] 0x96/[+0xea] 0x64）→尾 Storm!403(desc '.?AUTrigParamInfo@@'"
      " 0x6fbb2a5c)＝**语义正名＝WorldEdit 触发器类型/参数定义装载体（增补四十四 B4 站级空洞本刀 "
      "own-body 补钉）**；体 A ret 后零 cc 直贴体 B")

ok2b = (len(SEQ_D2B) == 10 and all(sB2.get(a) == e for a, e in SEQ_D2B)
        and SEQ_D2B[-1] == (0x6F6DAAF4, ("ret", "0xc")) and pad(0x6F6DAAF7) == 9
        and sB2.get(0x6F6DAAF0) == ("call", "dword ptr [eax + 0x14]"))
check("D2b.fun6f6da700B", ok2b,
      "FUN_6f6da700 体 B＝[0x6f6daae0,0x6f6daaf7) 23B·10 条·55 8b ec·ret 0xc·尾垫 9 int3＝"
      "push [ebp+0x10]→eax=[ecx] 虚表→push [ebp+0xc]→push 2→push [ebp+8]→call [eax+0x14]（vt "
      "slot5）＝**vt slot5 转发小体（第三参恒 2·3 栈参透传）＝并体尾部伴生件**")

e82, e92, imm2 = scan_xrefs(0x6F6DA700)
hs2 = host_extent(0x6F6C029C)
ok2c = (e82 == [0x6F6C029C] and e92 == [] and imm2 == []
        and hs2[0] == 0x6F6C0200 and hs2[1] == 0x6F6C02DA and len(hs2[3]) == 58
        and pad(0x6F6C02DA) >= 2 and vft_in(0x6F6C0200, 0x6F6C029C))
check("D2c.fun6f6da700caller", ok2c,
      "FUN_6f6da700 caller 谱＝E8 恰 1（E9/imm32 零）＝0x6f6c029c∈FUN_6f6c0200 [0x6f6c0200,"
      "0x6f6c02da) 218B·58 条·前垫 8 int3＝**宿主 FUN_6f6c0200（新钉·全库零在档）**＝触发器库"
      "装载编排宿主（CWEDatabase ctor FUN_6f6c0670 e0229 既档同簇 0x6f6c0380..04e0 七数据库域）")

# ---------- D3 FUN_6f6f5c40 own-body＝档内文件读长查询体（Scripts\\ 前缀回落） ----------
c3 = census(0x6F6F5C40)
sD3 = ins_map(0x6F6F5C40, 0xB2)
ok3a = (len(SEQ_D3) == 59 and all(sD3.get(a) == e for a, e in SEQ_D3)
        and SEQ_D3[-1] == (0x6F6F5CF1, ("ret", "")) and c3["pad"] == 10 and pad(0x6F6F5CF2) == 14
        and sD3.get(0x6F6F5C69) == ("call", "0x6f12069a")
        and sD3.get(0x6F6F5C98) == ("call", "0x6f120634")
        and sD3.get(0x6F6F5CAA) == ("call", "0x6f12063a")
        and sD3.get(0x6F6F5CC8) == ("call", "0x6f12069a")
        and sD3.get(0x6F6F5CDC) == ("call", "0x6f702890")
        and cstr(0x6FA57ED8) == b"Scripts\\"
        and cstr(0x6FA52CA8) == b"WESTRING_ERROR_CANTOPEN"
        and cstr(0x6F956938) == b"%s: %s")
check("D3a.fun6f6f5c40", ok3a,
      "FUN_6f6f5c40 own-body＝[0x6f6f5c40,0x6f6f5cf2) 178B·59 条·cookie SEH 形·双出口 ret·前垫 10 "
      "int3·尾垫 14 int3＝thiscall (ecx=档内名)·eax=读长或 0＝**档内文件读长查询体**＝Storm!279"
      "（thunk 0x6f12069a·增补四十三既钉）(名,&[ebp-0x10c],&[ebp-0x110],1,0) 返非零→eax=[ebp-0x10c]"
      " 出参长度直返→返零→Storm!501 拷 'Scripts\\'（0x6fa57ed8·新钉串）入 [ebp-0x108]→Storm!502"
      "（thunk 0x6f12063a）拼接档内名→Storm!279(拼名,…) 重试→非零同返→再零→报告站 0x6f6f5cdc "
      "'%s: %s'×CANTOPEN（增补四十四 B4 既钉）→eax=0＝**Storm!279 读失败带 Scripts\\ 前缀回落**"
      "（e0211 L221 FUN_6f1f0910「先按名直查后 scripts\\ 前缀回落」同族机制·STORM 读路径独立实例）")

e83, e93, imm3 = scan_xrefs(0x6F6F5C40)
hs3 = host_extent(0x6F6FC2A5)
ok3b = (e83 == [0x6F6FC2A5, 0x6F6FC2D4] and e93 == [] and imm3 == []
        and hs3[0] == 0x6F6FC280 and hs3[1] == 0x6F6FC388 and len(hs3[3]) == 89
        and pad(0x6F6FC388) >= 2 and vft_in(0x6F6FC280, 0x6F6FC2A5)
        and vft_in(0x6F6FC280, 0x6F6FC2D4))
check("D3b.fun6f6f5c40caller", ok3b,
      "FUN_6f6f5c40 caller 谱＝E8 恰 2（E9/imm32 零）＝0x6f6fc2a5/0x6f6fc2d4 同宿主 FUN_6f6fc280 "
      "[0x6f6fc280,0x6f6fc388) 264B·89 条＝**宿主＝E-0211/E-0212 既档 AI 脚本装载驱动**"
      "（Ordinal_501 拷 AI 脚本名→FUN_6f7eacd0 编译·common.j/common.ai 族）＝FUN_6f6f5c40 两站"
      "（脚本名读长＋Scripts\\ 回落读长）＝AI 脚本装载前读语境 join 闭合")

# ---------- D4 FUN_6f704c00 own-body＝文本规范体（跳表·热补丁垫接双表数据区） ----------
c4 = census(0x6F704C00)
sD4 = ins_map(0x6F704C00, 0x22C)
ok4a = (len(SEQ_D4) == 153 and all(sD4.get(a) == e for a, e in SEQ_D4)
        and SEQ_D4[-1] == (0x6F704E2A, ("mov", "edi, edi")) and c4["pad"] == 0
        and pad(0x6F704E2C) == 0
        and sD4.get(0x6F704C03) == ("sub", "esp, 0x328")
        and sD4.get(0x6F704C1E) == ("call", "0x6f1206e2")
        and sD4.get(0x6F704C43) == ("cmp", "al, 0x7c")
        and sD4.get(0x6F704C54) == ("movzx", "eax, byte ptr [eax + 0x6f704e38]")
        and sD4.get(0x6F704C5B) == ("jmp", "dword ptr [eax*4 + 0x6f704e2c]")
        and sD4.get(0x6F704C82) == ("cmp", "al, 0x3c")
        and sD4.get(0x6F704D5A) == ("call", "0x6f7023a0")
        and sD4.get(0x6F704D76) == ("mulss", "xmm0, dword ptr [0x6f9517b8]")
        and sD4.get(0x6F704D8A) == ("andpd", "xmm0, xmmword ptr [0x6f95a890]")
        and sD4.get(0x6F704D9B) == ("push", "0x6f952fb0")
        and sD4.get(0x6F704DAC) == ("call", "0x6f1205d4")
        and sD4.get(0x6F704DDF) == ("call", "0x6f771a66")
        and sD4.get(0x6F704E25) == ("call", "0x6f771d5e")
        and cstr(0x6F952FB0) == b"%d"
        and struct.unpack_from("<f", rb(0x6F9517B8, 4), 0)[0] == 100.0
        and rb(0x6F95A890, 16) == bytes.fromhex("ffffffffffffff7fffffffffffffff7f"))
check("D4a.fun6f704c00", ok4a,
      "FUN_6f704c00 own-body＝文本规范体＝代码 [0x6f704c00,0x6f704e2c) 556B·153 条（尾 mov edi,edi "
      "热补丁垫·零 cc 直落数据区）·前垫 0 int3（增补四十九方法坑①同形·真体线性定界）＝fastcall "
      "(ecx=文本 edi, edx=出参 [ebp-0x318])·栈参容量 [ebp+8]·ret 4＝Storm!506 测长（thunk "
      "0x6f1206e2）→主环逐字节：0x7c '|' 门→次字节 movsx−0x43 界门 [0,0x2b]→byte 重映射→**jmp "
      "dword ptr [eax*4+0x6f704e2c] 三臂跳表**；0x3c '<' 门→'<name[,flag][%][+]' 属性替换器"
      "（FUN_6f7023a0 解析（未转录 callee·站级）→fstp→'*' 旗×100.0f（0x6f9517b8·浮点实读）→"
      "'+' 旗 andpd ffffffffffffff7f…＝abs 掩码（0x6f95a890 16B 实读）→cvttss2si 取整→Storm!578 "
      "'%d' 格式化（thunk 0x6f1205d4·增补四十三既钉）→FUN_6f771a66 拷入）；越界 ≥0x104→call "
      "0x6f771d5e 断言；普通字符直拷；终局 [ebp-0x318]+[ebp-0x314]=0→cookie→ret 4")

JT = [u32(0x6F704E2C + k * 4) for k in range(3)]
BYTETAB = list(rb(0x6F704E38, 44))
ok4b = (JT == [0x6F704C79, 0x6F704C62, 0x6F704C7C]
        and BYTETAB == [0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
                        2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1]
        and all(vft_in(0x6F704C00, t) for t in JT)
        and pad(0x6F704E64) == 12)
check("D4b.fun6f704c00tables", ok4b,
      "跳表双表数据区 dword/byte 实读（extent 外紧邻·教训 140 热补丁垫接表形）＝跳表 3 dword "
      "[0x6f704e2c,0x6f704e38)＝jt[0]=0x6f704c79（**'|c'/'|C' 臂：esi+=8·加主环 inc 共跳 9＝|c"
      "＋8 hex 颜色码剥除**·byte 表 idx 0/'C'=0·idx 32/'c'=0）/jt[1]=0x6f704c62（**'|n'/'|N' 臂："
      "写 0xa 换行**·idx 43/'n'=1·idx 11/'N'=1）/jt[2]=0x6f704c7c（**其余 |X 臂：esi+=1＝'|X' 共"
      "跳 2 剥除**·idx 1..9/13..31/33..42=2）＝**44B byte 重映射表 [0x6f704e38,0x6f704e64) 机械"
      "读全表**＝三臂地址全落代码段线性域＝文本规范器 '|cAARRGGBB' 剥色＋'|n' 换行＋非法转义剥除"
      "＝war3 FDF/WESTRING 文本转义规范（数据区尾垫 12 int3）")

SITES7 = [(0x6F6C53F2, 0x6F6C53D7, 0x6F6C5408, 16), (0x6F6CA42F, 0x6F6CA418, 0x6F6CA446, 15),
          (0x6F6D5D4E, 0x6F6D5D37, 0x6F6D5D65, 15), (0x6F6E667F, 0x6F6E6610, 0x6F6E6696, 45),
          (0x6F7008E9, 0x6F7008A0, 0x6F700AC1, 160), (0x6F702929, 0x6F7028E0, 0x6F702994, 58),
          (0x6F705A14, 0x6F705960, 0x6F705A2B, 59)]
ok4c = (c4["e8"] == [x[0] for x in SITES7] and c4["e9"] == [] and not c4["push"]
        and all(host_extent(s)[0] == st and host_extent(s)[1] == en and len(host_extent(s)[3]) == n
                for s, st, en, n in SITES7)
        and all(vft_in(st, s) for s, st, en, n in SITES7))
check("D4c.fun6f704c00hosts", ok4c,
      "FUN_6f704c00 caller 谱＝E8 恰 7（E9/push-imm32 零）＝增补四十四 B2 站级「文本规范体 E8 恰 7」"
      "机械复验＋七宿主 extent 全表（本刀新钉）＝0x6f6c53d7 49B/16·0x6f6ca418 46B/15·0x6f6d5d37 "
      "46B/15·0x6f6e6610 134B/45·0x6f7008a0 545B/160·**0x6f7028e0 180B/58＝增补四十四 B2 模态错误"
      "对话框体既钉 extent 全等复验**·0x6f705960 203B/59＝站归容全落七宿主线性域＝文本规范器消费带"
      "（对话框链＋五新宿主）")

# ---------- D5 FUN_6f7032a0 存活候选链三层起＝七写壳宿主可达性 ----------
c5 = census(0x6F7032A0)
HS7 = [(0x6F6E2E9A, 0x6F6E2E60, 0x6F6E2EA4, 25), (0x6F6EC677, 0x6F6EC660, 0x6F6EC856, 136),
       (0x6F6F100D, 0x6F6F0FF0, 0x6F6F1018, 14), (0x6F6F19E7, 0x6F6F19D0, 0x6F6F1C5F, 180),
       (0x6F6FE127, 0x6F6FE110, 0x6F6FE383, 183), (0x6F73A281, 0x6F73A270, 0x6F73A28A, 9),
       (0x6F75B852, 0x6F75B830, 0x6F75B85D, 17)]
HS7_ZERO = []
for site, st, en, n in HS7:
    e8h, e9h, immh = scan_xrefs(st)
    HS7_ZERO.append((not e8h and not e9h and not immh))
ok5 = (len(c5["e8"]) == 7 and c5["e9"] == []
       and [x[0] for x in HS7] == c5["e8"]
       and all(host_extent(site)[0] == 0x6F75B669 if site == 0x6F75B852 else host_extent(site)[0] == st
               for site, st, en, n in HS7)
       and all(vft_in(st, site) for site, st, en, n in HS7)
       and all(HS7_ZERO)
       and rb(0x6F75B830, 3) == b"\x55\x8b\xec" and pad(0x6F75B85D) >= 2
       and host_extent(0x6F75B852)[0] == 0x6F75B669
       and rb(0x6F75B82D, 3) == b"\xc2\x08\x00")
check("D5.fun6f7032a0hosts", ok5,
      "存活候选链三层起（R178 沿留②·增补四十四 F2 站级→本刀可达性定谳）＝第一层 FUN_6f705af0 "
      "E8 恰 2（既钉）→第二层 FUN_6f7032a0 E8 恰 7＝**七写壳宿主 extent 全表**＝0x6f6e2e60 68B/25·"
      "0x6f6ec660 502B/136·0x6f6f0ff0 40B/14·0x6f6f19d0 655B/180·0x6f6fe110 627B/183·0x6f73a270 "
      "26B/9·0x6f75b830 45B/17＝**e0241 写壳七对表第二列 join**（{6f6d7e50,6f6e2e60}/…/{6f756c00,"
      "6f75b830}·war3map 六档＋.wts 写走查底座）＝**第三层七写壳宿主 E8/E9/imm32 三通道全零直调**"
      "（机器读数·与 E-0241 未决④「FUN_6f75b830 .doo 写壳零直调＋非 vtable 槽」全谱一致＝写走查"
      "引擎引用通道静态面零·写侧活性沿留维持 E-0241 未决④）＝**勘正：末站 0x6f75b852 cc 回扫假宿主"
      " 0x6f75b669（前体 [0x6f75b669,0x6f75b830) 455B·前体尾 ret 8 @0x6f75b82e 后零 cc 直贴真宿主"
      " 55 8b ec 序言＝序言直贴假宿主形态·R183 FUN_6f6ffbf0 同族第三例）**＝增补四十四 F2 七宿主"
      "列表末项 0x6f75b669→真宿主 FUN_6f75b830（E-0241 既档 45B 全等复验）·原文不回改本刀勘正位")

# ---------- D6 FUN_6f6ea070 own-body＝CRegion [+0x98] 容器拆卸原语 ----------
c6 = census(0x6F6EA070)
sD6 = ins_map(0x6F6EA070, 0xCE)
ok6a = (len(SEQ_D6) == 81 and all(sD6.get(a) == e for a, e in SEQ_D6)
        and SEQ_D6[-1] == (0x6F6EA13D, ("ret", "")) and c6["pad"] == 3 and pad(0x6F6EA13E) == 2
        and sD6.get(0x6F6EA07F) == ("cmp", "dword ptr [ecx + 4], ebx")
        and sD6.get(0x6F6EA090) == ("mov", "esi, dword ptr [ecx + 8]")
        and sD6.get(0x6F6EA0AF) == ("push", "0x6fb7e030")
        and sD6.get(0x6F6EA0D1) == ("push", "0x6fbb3630")
        and sD6.get(0x6F6EA0E7) == ("push", "0x6fb7e010")
        and sD6.get(0x6F6EA0FD) == ("push", "0x6fb7df54")
        and sD6.get(0x6F6EA135) == ("call", "0x6f1205ce")
        and cstr(0x6FBB3630) == b".?AURegionGeoset@@"
        and cstr(0x6FB7E010) == b".?AVC2Vector@NTempest@@"
        and cstr(0x6FB7DF54) == b".?AVC3Vector@NTempest@@"
        and cstr(0x6FBB354C) == b".?AURegionModelArea@@"
        and rb(0x6FB7E030, 16) == bytes.fromhex("2e4700009caaa56f000000002e504155"))
check("D6a.fun6f6ea070", ok6a,
      "FUN_6f6ea070 own-body＝容器拆卸原语＝[0x6f6ea070,0x6f6ea13e) 206B·81 条·cookie SEH 形·双 "
      "pop·裸 ret @0x6f6ea13d·前垫 3 int3·尾垫 2 int3＝thiscall (ecx=容器 {+4 计数,+8 数组基})·"
      "无显式返回值（出口 eax＝Storm!403 残余/数组基判空残余）＝元素 stride 0x50 主环（计数 "
      "[ecx+4]·jbe 空容器短路）：元素 [+0x44] 纹理槽数×[+0x48] 槽表（stride 4·槽 [+0x10] 指针环）"
      "→**Storm!403 释放原语（thunk 0x6f1205ce·增补四十三 B③ 既钉）四站＋尾站**＝槽指针(desc 块 "
      "0x6fb7e030 16B 头 2e470000 9caaa56f 00000000 2e504155·非 RTTI 名串形)→槽表本体 '.?AURegion"
      "Geoset@@'（0x6fbb3630）→[+0x38] '.?AVC2Vector@NTempest@@'（0x6fb7e010）→[+0x28] "
      "'.?AVC3Vector@NTempest@@'（0x6fb7df54）→尾数组本体 '.?AURegionModelArea@@'（0x6fbb354c）"
      "＝**语义正名＝CRegion [+0x98] 容器（RegionGeoset 元素带 C2/C3Vector 域）逐成员拆卸原语**"
      "（R183 沿留①·caller 恰 6 既钉复验＝E8 恰 4＋E9 恰 2）")

e86, e96, imm6 = scan_xrefs(0x6F6EA070)
hs6 = host_extent(0x6F6EB3A6)
hs6b = host_extent(0x6F6ECAF3)
e8s1, e9s1, imms1 = scan_xrefs(0x6F6EA520)
e8s2, e9s2, imms2 = scan_xrefs(0x6F6EAD70)
hsf1 = host_extent(0x6F9312E9)
hsf2 = host_extent(0x6F9313F9)
ok6b = (e86 == [0x6F6EAA38, 0x6F6EB3A6, 0x6F6ECAF3, 0x6F6ECC09] and e96 == [0x6F6EA520, 0x6F6EAD70]
        and imm6 == []
        and vft_in(0x6F6EA9F0, 0x6F6EAA38) and vft_in(0x6F6ECC00, 0x6F6ECC09)
        and hs6[0] == 0x6F6EB3A0 and hs6[1] == 0x6F6EB3CB and len(hs6[3]) == 18
        and hs6b[0] == 0x6F6ECAF0 and hs6b[1] == 0x6F6ECB0E and len(hs6b[3]) == 8
        and rb(0x6F6EA520, 5) == bytes.fromhex("e94bfbffff")
        and rb(0x6F6EAD70, 5) == bytes.fromhex("e9fbf2ffff")
        and e8s1 == [] and e9s1 == [] and imms1 == []
        and e9s2 == [0x6F9312E9, 0x6F9313F9] and e8s2 == []
        and hsf1[0] == 0x6F9312E0 and hsf1[1] == 0x6F931309
        and hsf2[0] == 0x6F9313F0 and hsf2[1] == 0x6F931419
        and pad(0x6F6EA525) >= 2 and pad(0x6F6EAD75) >= 2)
check("D6b.fun6f6ea070reach", ok6b,
      "FUN_6f6ea070 可达性谱（E8 恰 4＋E9 桩双形＝R183 既钉复验·本刀宿主归容）＝E8 四站＝"
      "0x6f6eaa38∈拆卸体 FUN_6f6ea9f0（增补四十九 D2 死码既钉）＋0x6f6ecc09∈清零体 FUN_6f6ecc00"
      "（增补四十九 D3 死码既钉）＋**0x6f6eb3a6∈FUN_6f6eb3a0 [0x6f6eb3a0,0x6f6eb3cb) 43B/18＋"
      "0x6f6ecaf3∈FUN_6f6ecaf0 [0x6f6ecaf0,0x6f6ecb0e) 30B/8（本刀新钉两小体·E8/E9/imm 三通道全零"
      "直调＝零引用孤儿对·COMDAT 残段族）**＝E9 双桩＝**0x6f6ea520 [0x6f6ea520,0x6f6ea525) 5B "
      "jmp FUN_6f6ea070＝孤儿桩（全通道零引用）＋0x6f6ead70 [0x6f6ead70,0x6f6ead75) 5B＝EH "
      "funclet 桩（E9 恰 2＝0x6f9312e9∈[0x6f9312e0,0x6f931309)／0x6f9313f9∈[0x6f9313f0,0x6f931419)"
      " 41B×2 funclet＝构造体短桩 0x6f9312ee／拆卸体短桩 0x6f9313fe 既钉邻域＝异常展开路径伴生"
      " funclet 调容器拆卸）**＝**裁定：容器拆卸原语静态面可达＝死码带（拆卸/清零既钉）＋孤儿对"
      "＋SEH 展开伴生＝无活构造路直调链（与 R184「CRegion 全家族静态面死码闭链·无活构造路」全"
      "自洽·非独占单站点不入带扩）**")

# ---------- D7 FUN_6f746910 own-body＝RemoveWeatherEffect 执行体（E-0313 C2 join） ----------
c7 = census(0x6F746910)
sD7 = ins_map(0x6F746910, 0xAC)
ok7 = (len(SEQ_D7) == 65 and all(sD7.get(a) == e for a, e in SEQ_D7)
       and SEQ_D7[-1] == (0x6F7469B9, ("ret", "4")) and c7["pad"] == 15 and pad(0x6F7469BC) == 4
       and sD7.get(0x6F74691C) == ("call", "0x6f745b10")
       and sD7.get(0x6F746921) == ("cmp", "eax, -1")
       and sD7.get(0x6F74692B) == ("imul", "ebx, eax, 0x2c")
       and sD7.get(0x6F74692E) == ("mov", "eax, dword ptr [edi + 0x3c]")
       and sD7.get(0x6F746948) == ("call", "0x6f746850")
       and sD7.get(0x6F74698A) == ("call", "0x6f746c60")
       and sD7.get(0x6F74699B) == ("movdqu", "xmm0, xmmword ptr [ecx + 0x18]")
       and sD7.get(0x6F7469AE) == ("call", "0x6f746d70")
       and c7["e8"] == [0x6F6ECC51, 0x6F76F054] and c7["e9"] == [] and not c7["push"]
       and vft_in(0x6F6ECC30, 0x6F6ECC51) and vft_in(0x6F76F040, 0x6F76F054)
       and host_extent(0x6F76F054)[1] == 0x6F76F05B)
check("D7.fun6f746910", ok7,
      "FUN_6f746910 own-body＝[0x6f746910,0x6f7469bc) 172B·65 条·帧序言·ret 4 @0x6f7469b9·前垫 15 "
      "int3·尾垫 4 int3＝thiscall (ecx=edi=管理器 mgr, 栈=句柄)＝**E-0313 C2 join＝"
      "RemoveWeatherEffect 执行体（0x6f1f3000→FUN_6f746910 既档对合·R183 沿留②）**＝FUN_6f745b10"
      "(mgr,句柄,1) 定位（E-0313 既档 callee）→-1 直退→**记录槽表 swap-with-last 删除**＝槽基 "
      "[mgr+0x3c]·stride 0x2c：[槽+0xc] 计数×[槽+0x10] 子表环 FUN_6f746850（E-0313 记录桩既档）→"
      "[mgr+0x38]-1 尾槽→+0/+4 dword 直拷＋{+8..+0x13} FUN_6f746c60(被删槽+8, [尾+0x10],[尾+0xc])"
      "（同槽 je 短路）＋[+0x14] dword＋**movdqu 16B [+0x18..+0x27]**＋[+0x28] dword＝全形 0x2c "
      "复制→FUN_6f746d70(&[mgr+0x34], 新计数) 收缩（lea 取址＝计数列表内嵌 mgr+0x34·执行对拍证明）＝**语义正名＝CRegion 释放对体 FUN_6f6ecc30 按"
      "跟踪索引 [+0xe4] 释放天气效果记录的执行末梢（mgr+0x3c 槽表·mgr+0x34 计数容器）＝天气记录"
      "生命周期对合（登记 C1 惰建／使能 C2 EnableWeatherEffect／释放 FUN_6f746910）**＝caller E8 "
      "恰 2＝释放对体（增补四十九 D4 存活宿主）＋0x6f76f054∈FUN_6f76f040 [0x6f76f040,0x6f76f05b) "
      "27B/11（本刀新钉＝天气 API 编排小体·与 FUN_6f727fd0 共宿主）")

# ---------- D8 FUN_6f727fd0 own-body＝天气管理器惰建取值体（E-0313 C1 join） ----------
c8 = census(0x6F727FD0)
sD8 = ins_map(0x6F727FD0, 0x9E)
ok8 = (len(SEQ_D8) == 49 and all(sD8.get(a) == e for a, e in SEQ_D8)
       and SEQ_D8[-1] == (0x6F72806B, ("ret", "4")) and c8["pad"] == 15 and pad(0x6F72806E) == 2
       and sD8.get(0x6F727FD5) == ("push", "0x6f932c81")
       and sD8.get(0x6F727FF6) == ("cmp", "dword ptr [ebp + 8], 0")
       and sD8.get(0x6F727FFC) == ("cmp", "dword ptr [esi + 0x78c], 0")
       and sD8.get(0x6F72800C) == ("push", "0x6fa58b58")
       and sD8.get(0x6F728013) == ("call", "0x6f120628")
       and sD8.get(0x6F72802C) == ("call", "0x6f7445a0")
       and sD8.get(0x6F72803D) == ("shr", "eax, 0xc")
       and sD8.get(0x6F728051) == ("call", "0x6f745ac0")
       and c8["e8"] == [0x6F6ECC44, 0x6F6FFC19, 0x6F76D8EF, 0x6F76E947, 0x6F76F04C, 0x6F76F223,
                        0x6F76FA7F]
       and c8["e9"] == [] and not c8["push"]
       and vft_in(0x6F6ECC30, 0x6F6ECC44) and vft_in(0x6F6FFBF0, 0x6F6FFC19)
       and host_extent(0x6F6FFC19)[0] == 0x6F6FFB90
       and host_extent(0x6F76D8EF)[1] == 0x6F76D916
       and host_extent(0x6F76E947)[1] == 0x6F76E95F
       and host_extent(0x6F76F04C)[1] == 0x6F76F05B
       and host_extent(0x6F76F223)[1] == 0x6F76F238
       and host_extent(0x6F76FA7F)[1] == 0x6F76FAA8)
check("D8.fun6f727fd0", ok8,
      "FUN_6f727fd0 own-body＝[0x6f727fd0,0x6f72806e) 158B·49 条·SEH 帧（短桩 0x6f932c81）＋"
      "cookie·ret 4 @0x6f72806b·前垫 15 int3·尾垫 2 int3＝thiscall (ecx=esi=世界对象, 栈=旗)＝"
      "**E-0313 C1 join＝天气管理器惰建取值体（R183/R184 沿留②·E-0313 C1 逐站对合：旗==0 或 "
      "[世界+0x78c]≠0 双门短路直取→惰建支 Storm!301 分配桩 thunk 0x6f120628 (0x48, desc "
      "0x6fa58b58, 行 0x112, 0)→ctor FUN_6f7445a0(mgr,世界)（E-0313 既档：[mgr+0]=世界/"
      "[mgr+4..0x10]=地图界 16B/[mgr+0x44]=1）→总开关 eax=[世界+0x970]>>12&1→FUN_6f745ac0(mgr,"
      "开关)（E-0313 既档·117 格 512 网格建后置总开关）→[世界+0x78c]=mgr→eax=mgr）＝**读法精化："
      "CRegion [+0x94]＝世界对象（惰建入口·非管理器本体）·管理器驻 [世界+0x78c]＝R184「[+0x94]="
      "天气管理器」措辞的承载机制精化（机器读数为准·原文不回改）**＝caller E8 恰 7＝释放对体＋"
      "**0x6f6ffc19＝cc 回扫假宿主 0x6f6ffb90（R183 既钉形态复验）→真身应用体 FUN_6f6ffbf0 "
      "[0x6f6ffbf0,0x6f6ffc75) 归容（vft_in 真身包含断言）**＋FUN_6f76d8e0 [0x6f76d8e0,0x6f76d916)"
      " 54B/25（E-0313 C1 AddWeatherEffect 域真字节既档）＋FUN_6f76e8d0 143B/59＋FUN_6f76f040 "
      "27B/11（FUN_6f746910 同宿主）＋FUN_6f76f1d0 104B/40＋FUN_6f76fa70 56B/24（后四者本刀新钉"
      " extent·天气 API 编排域宿主带）＝七宿主全表")

# ---------- X1 FUN_6f6ea070 执行对拍（容器拆卸原语·释放序） ----------
CNT, ARR = 0x21000000, 0x21001000
E0, E1 = ARR, ARR + 0x50
P28A, P38A, P38B, TEXARR, PT0 = 0x21100028, 0x21100038, 0x21100048, 0x21100050, 0x21100060
rec403 = []
e = start([SEQ_D6], {("fn", 0x6F1205CE): stub_rec(rec403, "free", 0x1234, 16, 4)}, ecx=CNT)
e.wr(CNT + 4, 2)
e.wr(CNT + 8, ARR)
e.wr(E0 + 0x28, P28A)
e.wr(E0 + 0x38, P38A)
e.wr(E0 + 0x44, 2)
e.wr(E0 + 0x48, TEXARR)
e.wr(TEXARR + 0x10, PT0)      # 槽 0 指针非零
e.wr(TEXARR + 0x10 + 4, 0)    # 槽 1 指针零
e.wr(E1 + 0x28, 0)
e.wr(E1 + 0x38, P38B)
e.wr(E1 + 0x44, 0)
e.wr(E1 + 0x48, 0)
e.wr(ARR, 0x5A5A5A5A)         # 尾数组本体非零
got = e.run(0x6F6EA070)
okx1 = ([r[3] for r in rec403] ==
        [[PT0, 0x6FB7E030, 0xFFFFFFFE, 0],
         [TEXARR, 0x6FBB3630, 0xFFFFFFFE, 0],
         [P38A, 0x6FB7E010, 0xFFFFFFFE, 0],
         [P28A, 0x6FB7DF54, 0xFFFFFFFE, 0],
         [P38B, 0x6FB7E010, 0xFFFFFFFE, 0],
         [ARR, 0x6FBB354C, 0xFFFFFFFE, 0]]
        and got == 0x1234 and e.regs["esp"] == STACK_TOP)
check("X1.contteardown_exec", okx1,
      "容器拆卸原语指令级执行对拍＝两元素容器（e0 全域＋e1 半空）＝释放序机械证明＝e0：纹理槽 0 "
      "指针（desc 块 0x6fb7e030）→纹理槽表本体（RegionGeoset）→[+0x38]（C2Vector）→[+0x28]"
      "（C3Vector）／e1：[+0x38]（C2Vector·零域短路）／尾：数组本体（RegionModelArea）＝六站 "
      "Storm!403 全 (ptr,desc,-2,0) 形·零域 je 逐站短路·esp 回哨兵位")

# ---------- X2 FUN_6f746910 执行对拍（swap-with-last 全形） ----------
MGR, SLOTS = 0x22000000, 0x22001000
S0, S1 = SLOTS, SLOTS + 0x2C
CNT2 = 0x22002000
rec850, recC60, recD70 = [], [], []
e = start([SEQ_D7], {("fn", 0x6F745B10): stub_rec(rec850, "locate", 0, 8, 2),
                     ("fn", 0x6F746850): stub_rec(rec850, "percell", 0, 4, 1),
                     ("fn", 0x6F746C60): stub_rec(recC60, "copymid", 0, 8, 2),
                     ("fn", 0x6F746D70): stub_rec(recD70, "shrink", 0, 4, 1)},
          ecx=MGR)
e.wr(MGR + 0x38, 2)
e.wr(MGR + 0x3C, SLOTS)
e.wr(MGR + 0x34, CNT2)
e.wr(S0 + 0xC, 2)            # 被删槽子表计数
e.wr(S0 + 0x10, 0x22003000)  # 被删槽子表
e.wr(0x22003000, 0x11111111)
e.wr(0x22003004, 0x22222222)
e.wr(S1 + 0x0, 0x0F0F0F0F)
e.wr(S1 + 0x4, 0x0E0E0E0E)
e.wr(S1 + 0xC, 0x0D0D0D0D)
e.wr(S1 + 0x10, 0x0C0C0C0C)
e.wr(S1 + 0x14, 0xA9)
e.wr(S1 + 0x18, 0xB9)
e.wr(S1 + 0x1C, 0xBA)
e.wr(S1 + 0x20, 0xBB)
e.wr(S1 + 0x24, 0xBC)
e.wr(S1 + 0x28, 0xC9)
rec850.clear()
e.run(0x6F746910)
swapped = (e.rd(S0 + 0x0) == 0x0F0F0F0F and e.rd(S0 + 0x4) == 0x0E0E0E0E
           and e.rd(S0 + 0x14) == 0xA9 and e.rd(S0 + 0x28) == 0xC9
           and e.rd16(S0 + 0x18) == bytes.fromhex("b9000000ba000000bb000000bc000000"))
okx2 = (rec850 == [("locate", MGR, 0, [0, 1]), ("percell", 0x11111111, 0, [0]),
                   ("percell", 0x22222222, 0, [0])]
        and recC60 == [("copymid", S0 + 8, 0, [0x0D0D0D0D, 0x0C0C0C0C])]
        and recD70 == [("shrink", MGR + 0x34, 0, [1])]
        and swapped and e.regs["esp"] == STACK_TOP + 4)
check("X2.swapremove_exec", okx2,
      "RemoveWeatherEffect 执行体指令级执行对拍＝FUN_6f745b10 桩返槽 0（两槽表·删槽 0）＝"
      "子表环 FUN_6f746850 逐项→尾槽 1 全形 swap-with-last＝+0/+4 dword 直拷＋{+8..+0x13} "
      "FUN_6f746c60(dst=被删槽+8, [尾+0x10],[尾+0xc]) 桩对合＋[+0x14] dword＋movdqu 16B "
      "[+0x18..+0x27] 字节级全等＋[+0x28] dword→FUN_6f746d70(ecx=&[mgr+0x34], 新计数 1·lea 取址)＝"
      "0x2c 记录全形复制机械证明·esp 回哨兵位")

# ---------- X3 FUN_6f704c00 执行对拍（'|' 转义域·三臂跳表语义） ----------
INBUF, OUTBUF = 0x23000000, 0x23001000
SRC_TEXT = b"A|nB|cDEADBEEFtail|zX|C1234567Y"
JTB, BTB = 0x6F704E2C, 0x6F704E38
rec506 = []
e = start([SEQ_D4], {("fn", 0x6F1206E2): stub_rec(rec506, "strlen", len(SRC_TEXT), 4, 1),
                     ("fn", 0x6F771125): stub_rec(rec506, "cookie", None, 0)},
          ecx=INBUF, edx=OUTBUF, pushes=[0x104])
for k in range(3):
    e.wr(JTB + k * 4, JT[k])
for k, v in enumerate(BYTETAB):
    e.wrb(BTB + k, v)
for k, ch in enumerate(SRC_TEXT):
    e.wrb(INBUF + k, ch)
e.wrb(INBUF + len(SRC_TEXT), 0)
got = e.run(0x6F704C00)
out = bytes(e.rb(OUTBUF + k) for k in range(12))
okx3 = (out == b"A\nBtailX" + b"\x00" * 4 and got == OUTBUF
        and e.regs["esp"] == STACK_TOP)
check("X3.textnormalize_exec", okx3,
      "文本规范体指令级执行对拍＝输入 'A|nB|cDEADBEEFtail|zX|C1234567Y'（31B）＝'|n'→0xa（jt[1]"
      " 臂·位移 2）＋'|cDEADBEEF' 全剥 10（jt[0] 臂 esi+=8＋jt[2] 臂 inc＋主环 inc＝|c+8hex）＋"
      "'|z' 剥 2（movsx−0x43=0x37>0x2b 越界 ja→inc esi 臂）＋'|C1234567Y' 全剥 10（jt[0] 臂·尾"
      " 'Y' 即 hex 第 8 位）＝**跳表三臂语义机械证明**＝输出 'A\\nBtailX'+NUL·ret 4 清栈参·esp "
      "回位（'<' 属性替换支留站级＝浮点段非本拍范围）")

# ---------- X4 FUN_6f727fd0 执行对拍（惰建两支） ----------
WORLD, NEWMGR = 0x24000000, 0x24001000
rec301, recCtor, recAc0 = [], [], []
e = start([SEQ_D8], {("fn", 0x6F120628): stub_rec(rec301, "alloc", NEWMGR, 16, 4),
                     ("fn", 0x6F7445A0): stub_rec(recCtor, "ctor", NEWMGR, 0),
                     ("fn", 0x6F745AC0): stub_rec(recAc0, "setswitch", 0, 4, 1)},
          ecx=WORLD, pushes=[0])   # 旗=0
e.wr(WORLD + 0x78C, 0xBEEF)
got = e.run(0x6F727FD0)
okx4a = (got == 0xBEEF and rec301 == [] and recCtor == [] and recAc0 == []
         and e.regs["esp"] == STACK_TOP)
e = start([SEQ_D8], {("fn", 0x6F120628): stub_rec(rec301, "alloc", NEWMGR, 16, 4),
                     ("fn", 0x6F7445A0): stub_rec(recCtor, "ctor", NEWMGR, 0),
                     ("fn", 0x6F745AC0): stub_rec(recAc0, "setswitch", 0, 4, 1)},
          ecx=WORLD, pushes=[1])   # 旗=1
e.wr(WORLD + 0x78C, 0)
e.wr(WORLD + 0x970, 0x1000)      # >>12 & 1 = 1
got = e.run(0x6F727FD0)
okx4b = (got == NEWMGR and rec301 == [("alloc", WORLD, 0, [0x48, 0x6FA58B58, 0x112, 0])]
         and recCtor == [("ctor", NEWMGR, 0, [])]
         and recAc0 == [("setswitch", NEWMGR, 0, [1])]
         and e.rd(WORLD + 0x78C) == NEWMGR and e.regs["esp"] == STACK_TOP)
check("X4.lazybuild_exec", ok4x := (okx4a and okx4b),
      "天气管理器惰建取值体指令级执行对拍＝支 1（旗 0）双门短路直取 eax=[世界+0x78c]·桩零调用＝"
      "支 2（旗 1＋空槽）惰建＝Storm!301 分配桩 (0x48, desc 0x6fa58b58, 行 0x112, 0)→ctor 桩 "
      "(ecx=NEWMGR, edx=WORLD)→总开关 [世界+0x970]>>12&1=1→FUN_6f745ac0 桩 (ecx=mgr, 栈=1)"
      "→[世界+0x78c]=mgr·eax=mgr＝E-0313 C1 惰建序机械证明·ret 4 清旗栈参·esp 回位")

# ---------- X5 FUN_6f6f5c40 执行对拍裁定 ----------
check("X5.skip", True,
      "FUN_6f6f5c40 执行对拍＝本窗裁定省略（三支控制流已由 SEQ 全表＋串带＋caller 谱静态钉死；"
      "Storm!279 桩出参写址依栈布局·执行对拍增量价值低）＝沿留登记：如需运行形对拍归后续批")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  本刀＝R184 沿留③④⑦闭合＝八体 own-body 全库零登记（grep docs/evidence＋summaries＋parsers）")
emit("  E-0313 C1/C2 join＝FUN_6f727fd0 惰建取值体／FUN_6f746910 RemoveWeatherEffect 执行体（既档站级不重证）")
emit("  E-0241 写壳七对 join＝FUN_6f7032a0 七宿主＝写壳列（读侧 FUN_6f702d60 七 callers 既档·写侧零直调补钉）")
emit("  E-0211/E-0212 join＝FUN_6f6fc280 AI 脚本装载驱动（FUN_6f6f5c40 宿主语境）")
emit("  e0229 join＝FUN_6f17bdf0 get-or-create HDBFIELD（caller 21 站含 0x6f6d7640）＝SoundInfo 装载体字段机制")
emit("  e0281 join＝FUN_6f701b70 表引擎尾注册步（edx＝元素析构回调形·本刀两站对合 0x6f6e7be0/0x6f6e8630/0x6f6e83b0）")
emit("  盲区声明＝死码/孤儿为静态面裁定·运行期算术合成地址不在通道内；FUN_6f7023a0（'<' 属性解析）与")
emit("    FUN_6f6e7db0/6f6e7d60（字段 setter）/FUN_6f6c5b90（条目工厂）＝未转录 callee 站级·按需沿留")
emit("  沿留移交（第 186 轮起）＝①FUN_6f7023a0 own-body（'<' 属性解析体·文本规范器消费末梢·按需）")
emit("    ②FUN_6f6e7db0/FUN_6f6e7d60/FUN_6f6c5b90 own-body（SoundInfo 条目字段域·按需）③七写壳宿主")
emit("    活性引用通道（非 E8/E9/imm 通道·E-0241 未决④全谱沿留维持）④FUN_6f6eb3a0/FUN_6f6ecaf0 孤儿")
emit("    对 own-body（按需·零引用已钉）⑤R184 沿留①②⑤⑥⑧⑨⑩原样承（FUN_6f6ff420 大体／FUN_6f6eebd0")
emit("    ＝SKIRT25 窗／R182 沿留①②③按需／R181 余项／Storm!264＝Storm 域窗／FUN_6f0e3830 待桥／增补九 I 其余）")
emit("  本刀面（R184 沿留③④⑦）就此闭合＝沿留清单外新钉（七宿主 extent 表／E9 桩双形／假宿主勘正两笔）")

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
