# probe_pagebind_fire_ev.py v1 — PAGEBIND-FIRE-EV TeamSetup 行帧事件 fire 链＋槽55 接收对象＋序段门取证窗
#   （menu 台账 R415·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（E-0287 增补 L 沿留①②③＝R415 起前两件＋余力第三件）：
#   ① 事件 +0x14（case0xb 查表匹配值＝事件源帧）在 fire 链上的填充站；条目 +0 行号字段读方普查；
#      命中后 FUN_6f28ccb0(…,条目下标) 的条目下标与队号对合；
#   ② TeamSetup 槽55 委托体 FUN_6f29a860 的 vt+8 十对接收对象语义（E-0102 未决③ 收口）；
#   ③ 序段门三体业务名：FUN_6f286b80（GS+0x2c getter）、FUN_6f282af0（GS+0xac＝下载完成旗）、
#      FUN_6f282140（玩家记录装载体 0xa4B）与 FUN_6f30e890（网络槽门体级）。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_pagebind_fire_ev.py [--write|--check]
import hashlib
import importlib.util
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))


def _load(dashname, fname):
    spec = importlib.util.spec_from_file_location(dashname, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(spec)
    mod.__file__ = os.path.join(HERE, fname)
    spec.loader.exec_module(mod)
    return mod


C = _load("cells", "probe_e0250e_cells.py")

SUMMARY = os.path.join(HERE, "..", "summaries", "pagebind-fire-ev.txt")
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
TVA = img.tva
TOFF = img.va2off(TVA)
traw = img.data[TOFF: TOFF + 9752576]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off: off + n]


def u32(va):
    return struct.unpack("<I", read_bytes(va, 4))[0]


def rel(site):
    """E8/E9 rel32 站→目标。"""
    return site + 5 + struct.unpack("<i", read_bytes(site + 1, 4))[0]


def linear(entry, maxbytes=0x2000):
    """入口起线性反汇编到「ret 后紧跟 CC」；返回指令表。"""
    off = img.va2off(entry)
    code = img.data[off: off + maxbytes]
    out = []
    for ins in md.disasm(code, entry):
        out.append(ins)
        if ins.mnemonic == "ret":
            nxt = code[ins.address - entry + ins.size: ins.address - entry + ins.size + 1]
            if nxt == b"\xcc":
                break
    return out


def e9_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE9:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


def e8_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


def find_start(va):
    """CC 填充＋55 8B EC 序言回溯宿主起点（打包装 0xCC 误导沿零桥纪律以双证为准）。"""
    off = img.va2off(va)
    for k in range(1, 9000):
        q = off - k
        if q < 0:
            break
        if img.data[q] == 0xCC and img.data[q + 1: q + 4] == b"\x55\x8b\xec":
            return va - k + 1
    return None


def disp32_sites(disp, lo, hi):
    """全 .text 内 mod=10 rm!=4 disp32=dereference 站（8b/89/03/2b/3b/39/83/c7 操作码）。"""
    out = []
    for i in range(len(traw) - 6):
        b0 = traw[i]
        modrm = traw[i + 1]
        if (modrm >> 6) != 2 or (modrm & 7) == 4:
            continue
        if b0 in (0x8B, 0x89, 0x03, 0x2B, 0x3B, 0x39, 0x83, 0xC7):
            if struct.unpack_from("<I", traw, i + 2)[0] == disp:
                va = TVA + i
                if lo <= va < hi:
                    out.append(va)
    return out


lines = []
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        lines.append("PASS %s %s" % (name, detail))
    else:
        bad += 1
        lines.append("FAIL %s %s" % (name, detail))


lines.append("== 基准 ==")
sha = img.sha256
lines.append("Game.dll sha256 %s" % sha)
check("base-sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ---------- 字节钉值表（真字节誊写） ----------
PINS = [
    # 面① 点击 fire：FUN_6f0be3a0（CControl 槽59 点击通知 fire 体·E-0244 事实⑥）
    ("fire-key", 0x6f0be3a4, "6864000940", "push 0x40090064"),
    ("fire-q", 0x6f0be3ab, "e82083f9ff", "call FUN_6f0566d0（观察者查询）"),
    ("fire-btn", 0x6f0be3b9, "a33464b66f", "mov [0x6fb66434],eax（A3 moffs·事件+0x10=钮）"),
    ("fire-src", 0x6f0be3be, "89353864b66f", "mov [0x6fb66438],esi（事件+0x14=源控件＝填充站）"),
    ("fire-key2", 0x6f0be3c4, "c7052c64b66f64000940", "mov [0x6fb6642c],0x40090064（事件+8 键）"),
    ("fire-pushev", 0x6f0be3d0, "682464b66f", "push 0x6fb66424（静态事件件）"),
    ("fire-vt", 0x6f0be3d5, "ff5010", "call [eax+0x10]（this 槽4 fire）"),
    # 面① 槽4 桥与转发与守卫与走查
    ("s4-host", 0x6f0991f6, "89480c", "mov [eax+0xc],ecx（event+0xC=分发宿主）"),
    ("s4-jmp", 0x6f0991fd, "e9ded0fbff", "jmp FUN_6f0562e0"),
    ("fw-eax", 0x6f0562e3, "8b4508", "mov eax,[ebp+8]"),
    ("fw-push", 0x6f0562e9, "ff7008", "push [eax+8]（key=event+8 稳定副本）"),
    ("fw-call", 0x6f0562ec, "ff5214", "call [edx+0x14]（槽5）"),
    ("grd-reg", 0x6f056306, "8b4e08", "mov ecx,[esi+8]（惰建观察者注册表）"),
    ("grd-walk", 0x6f056317, "e824000000", "call FUN_6f056340"),
    ("wlk-cnt", 0x6f056379, "0fb74302", "movzx eax,[ebx+2]（注册表计数 word）"),
    ("wlk-mask", 0x6f05637d, "0fb65301", "movzx edx,byte [ebx+1]（掩码字节）"),
    ("wlk-hit", 0x6f05644d, "894108", "mov [ecx+8],eax（event+8=node 载荷覆写）"),
    ("wlk-disp", 0x6f056454, "ff500c", "call [edx+0xc]（观察者槽3 以 event 调用）"),
    # 面② 注册原语 FUN_6f056af0＝FUN_6f0565e0(this,1)＋尾跳 FUN_6f056b10（节点填装）
    ("reg-push", 0x6f056af3, "6a01", "push 1"),
    ("reg-call", 0x6f056af5, "e8e6faffff", "call FUN_6f0565e0（注册表取/建·ECX=this）"),
    ("reg-jmp", 0x6f056afd, "e90e000000", "jmp FUN_6f056b10"),
    ("reg-key", 0x6f056c18, "8b4508", "mov eax,[ebp+8]（arg1=键）"),
    ("reg-nkey", 0x6f056c22, "894704", "mov [edi+4],eax（node+4=键）"),
    ("reg-pay", 0x6f056c25, "8b450c", "mov eax,[ebp+0xc]（arg2=载荷）"),
    ("reg-npay", 0x6f056c28, "89470c", "mov [edi+0xc],eax（node+0xc=载荷）"),
    ("reg-nobs", 0x6f056c42, "895f08", "mov [edi+8],ebx（node+8=观察者 arg3）"),
    ("reg-ret", 0x6f056c5d, "c20c00", "ret 0xc"),
    # 面① case0xb 处理体 FUN_6f296df0（查表键＝条目+4 帧指针·R414 勘误已载）
    ("scan-evt", 0x6f296df3, "8b4508", "mov eax,[ebp+8]"),
    ("scan-cnt", 0x6f296df6, "8b917c010000", "mov edx,[ecx+0x17c]"),
    ("scan-src", 0x6f296e00, "8b7814", "mov edi,[eax+0x14]（键=event+0x14 源帧）"),
    ("scan-tbl", 0x6f296e07, "8b8180010000", "mov eax,[ecx+0x180]"),
    ("scan-add4", 0x6f296e0d, "83c004", "add eax,4"),
    ("scan-cmp", 0x6f296e10, "3938", "cmp [eax],edi（只读条目+4）"),
    ("scan-step", 0x6f296e15, "83c008", "add eax,8"),
    ("scan-hitcall", 0x6f296e22, "e8c9a9ffff", "call FUN_6f2917f0"),
    ("scan-push", 0x6f296e27, "56", "push esi（条目下标）"),
    ("scan-ecx", 0x6f296e28, "8bc8", "mov ecx,eax（接收者=FUN_6f2917f0 返回）"),
    ("scan-apply", 0x6f296e2a, "e8815effff", "call FUN_6f28ccb0"),
    # 面① 本地玩家槽行定位器 FUN_6f2917f0
    ("loc-gs", 0x6f2917fd, "e8de09ffff", "call FUN_6f2821e0"),
    ("loc-band", 0x6f291811, "e86a5affff", "call FUN_6f287280（9B 带基）"),
    ("loc-get2c", 0x6f29181d, "e85e53ffff", "call FUN_6f286b80（GS+0x2c 本地序号）"),
    ("loc-cnt", 0x6f291826, "8b836c010000", "mov eax,[ebx+0x16c]"),
    ("loc-b8", 0x6f291838, "8b4708", "mov eax,[edi+8]（带记录数组 [带+8]）"),
    ("loc-byte", 0x6f29183d, "8a0c18", "mov cl,[eax+ebx]（记录首字节）"),
    ("loc-e020", 0x6f291840, "e8dbc70700", "call FUN_6f30e020"),
    ("loc-db40", 0x6f29184b, "e8f0c20700", "call FUN_6f30db40（本地标识字节）"),
    ("loc-cmp", 0x6f291853, "3bf8", "cmp edi,eax"),
    ("loc-ret0", 0x6f291868, "33c0", "xor eax,eax（零匹配返 0）"),
    ("loc-rowarr", 0x6f291873, "8b8070010000", "mov eax,[eax+0x170]"),
    ("loc-row", 0x6f291879, "8b04b0", "mov eax,[eax+esi*4]（返行帧 [this+0x170][i]）"),
    # 面① 队伍选择入口 FUN_6f28ccb0（对合核心）
    ("tcm-eax", 0x6f28ccbb, "b80c000000", "mov eax,0xc"),
    ("tcm-cmp", 0x6f28ccc0, "3bb368010000", "cmp esi,[ebx+0x168]"),
    ("tcm-cmove", 0x6f28cccc, "0f44f0", "cmove esi,eax（哨兵=势力数→0xc）"),
    ("tcm-push190", 0x6f28ccc6, "ffb390010000", "push [ebx+0x190]（现值显示刷新）"),
    ("tcm-d1c0", 0x6f28cccf, "e8ec040100", "call FUN_6f29d1c0"),
    ("tcm-gs", 0x6f28ccd4, "e80755ffff", "call FUN_6f2821e0"),
    ("tcm-get2c", 0x6f28cce1, "e89a9effff", "call FUN_6f286b80"),
    ("tcm-gate", 0x6f28cce8, "e8a31b0800", "call FUN_6f30e890"),
    ("tcm-push1c8", 0x6f28ccf4, "ffb3c8010000", "push [ebx+0x1c8]"),
    ("tcm-team", 0x6f28ccfa, "e87199ffff", "call FUN_6f286670（网络申请支）"),
    ("tcm-local", 0x6f28cd06, "e8059dffff", "call FUN_6f286a10（本地支）"),
    # 面① 行构造体循环与条目写站（FUN_6f2998f0）
    ("lp-teambyte", 0x6f299ac2, "0fb6441004", "movzx eax,[eax+edx+4]（9B 带 team 字节）"),
    ("lp-cmpteam", 0x6f299ac7, "3bc1", "cmp eax,ecx"),
    ("lp-jne", 0x6f299ac9, "0f85fb020000", "jne 0x6f299dca"),
    ("lp-outer", 0x6f299de6, "41", "inc ecx"),
    ("lp-store", 0x6f299de7, "898df4feffff", "mov [ebp-0x10c],ecx"),
    ("lp-bound", 0x6f299ded, "83f90c", "cmp ecx,0xc"),
    ("lp-jbe", 0x6f299df0, "0f865bfcffff", "jbe 0x6f299a51（外层 team 0..0xc 枚举）"),
    ("lp-step9", 0x6f299dd1, "83c209", "add edx,9（9·行 步进）"),
    ("ent-cnt", 0x6f299d12, "8b877c010000", "mov eax,[edi+0x17c]"),
    ("ent-dec", 0x6f299d18, "48", "dec eax（行号=count-1）"),
    ("ent-w4", 0x6f299d27, "8974ca04", "mov [edx+ecx*8+4],esi（条目+4=帧）"),
    ("ent-w0", 0x6f299d31, "8904ca", "mov [edx+ecx*8],eax（条目+0=行号）"),
    # 面① 标题帧按下标 SetText FUN_6f29d270（只读 +4）
    ("d270-cnt", 0x6f29d273, "8b817c010000", "mov eax,[ecx+0x17c]"),
    ("d270-tbl", 0x6f29d284, "8b8980010000", "mov ecx,[ecx+0x180]"),
    ("d270-ent", 0x6f29d28d, "8b4cd104", "mov ecx,[ecx+edx*8+4]（只读条目+4）"),
    # 面① [row+0x168]=势力数界 写链
    ("c890-cmp", 0x6f29c896, "3b8168010000", "cmp eax,[ecx+0x168]"),
    ("c890-w168", 0x6f29c89e, "898168010000", "mov [ecx+0x168],eax"),
    ("c890-w16c", 0x6f29c8a7, "89816c010000", "mov [ecx+0x16c],eax"),
    ("c890-w170", 0x6f29c8b0, "898170010000", "mov [ecx+0x170],eax"),
    ("c890-ret", 0x6f29c8b7, "c20c00", "ret 0xc"),
    ("e10-get40", 0x6f282e10, "8b4140c3", "mov eax,[ecx+0x40]; ret（GS+0x40 势力数界 getter）"),
    ("a520-l168", 0x6f29a575, "8d8f68010000", "lea ecx,[edi+0x168]"),
    ("a520-c370", 0x6f29a57b, "e8f01d0000", "call FUN_6f29c370"),
    ("a520-c890", 0x6f29a5f5, "e896220000", "call FUN_6f29c890"),
    # 面② 委托体 FUN_6f29a860
    ("del-gs", 0x6f29a864, "e87779feff", "call FUN_6f2821e0"),
    ("del-vt", 0x6f29a86f, "8b16", "mov edx,[esi]（GS vtable）"),
    ("del-ecxi", 0x6f29a871, "8bce", "mov ecx,esi"),
    ("del-pedi", 0x6f29a873, "57", "push edi（观察者=TeamSetup）"),
    ("del-call8", 0x6f29a878, "ff5208", "call [edx+8]（GS slot2=0x6f056af0）"),
    # 面③ 序段门三体
    ("get2c", 0x6f286b80, "8b412cc3", "mov eax,[ecx+0x2c]; ret（GS+0x2c 薄壳 getter）"),
    ("getac", 0x6f282af0, "8b81ac000000c3", "mov eax,[ecx+0xac]; ret（GS+0xac 薄壳 getter）"),
    ("g0c", 0x6f2820b0, "8b410cc3", "mov eax,[ecx+0xc]; ret（GS+0xc getter）"),
    ("gb0", 0x6f281a80, "8b81b0000000c3", "mov eax,[ecx+0xb0]; ret（GS+0xb0 getter）"),
    ("rec-core", 0x6f282153, "a15853be6f", "mov eax,[0x6fbe5358]（数据核）"),
    ("rec-l348", 0x6f282162, "8db048030000", "lea esi,[eax+0x348]"),
    ("rec-29", 0x6f282168, "b929000000", "mov ecx,0x29（41 dwords=0xa4B）"),
    ("rec-rep", 0x6f28216d, "f3a5", "rep movsd"),
    ("rec-ret1", 0x6f282170, "b801000000", "mov eax,1"),
    ("gate-imul", 0x6f30e8bc, "69c704030000", "imul eax,edi,0x304"),
    ("gate-cmp3", 0x6f30e8c2, "83bc307802000003", "cmp [eax+esi+0x278],3"),
    ("gate-r28c", 0x6f30e8cc, "8b84308c020000", "mov eax,[eax+esi+0x28c]"),
    ("gate-none", 0x6f30e8ad, "3d454e4f4e", "cmp eax,0x4e4f4e45（'NONE'）"),
    ("gate-ret1", 0x6f30e8b5, "b801000000", "mov eax,1（NONE→返 1）"),
    ("nm-tab", 0x6f30e2d0, "b90d000000", "mov ecx,0xd（FUN_6f04efb0 表解析·E-0102⑤）"),
    ("nm-f2288", 0x6f30e2e4, "8b8088220000", "mov eax,[eax+0x2288]（会话管理器名域）"),
    ("nm-none", 0x6f30e2eb, "b8454e4f4e", "mov eax,'NONE'（缺省魔数）"),
    ("dl-flag", 0x6f284217, "c787ac00000001000000", "mov dword [edi+0xac],1（下载完成旗写站）"),
    # 面③ FUN_6f2998f0 序段门簇
    ("seq-ad0", 0x6f29998b, "e84091feff", "call FUN_6f282ad0（自定义势力旗）"),
    ("seq-g2c", 0x6f2999e1, "e89ad1feff", "call FUN_6f286b80"),
    ("seq-gate", 0x6f2999e8, "e8a34e0700", "call FUN_6f30e890"),
    ("seq-jne", 0x6f2999ef, "750b", "jne 0x6f2999fc（过门→直接装记录）"),
    ("seq-ac", 0x6f2999f3, "e8f890feff", "call FUN_6f282af0"),
    ("seq-je", 0x6f2999fa, "7440", "je 0x6f299a3c（旗零→跳过装记录）"),
    ("seq-rec", 0x6f299a1b, "e82087feff", "call FUN_6f282140"),
    # 面③ FUN_6f2e1400（屏11 共用体）同簇三站
    ("e1400-rec", 0x6f2e1439, "e8020dfaff", "call FUN_6f282140"),
    ("e1400-ac1", 0x6f2e145f, "e88c16faff", "call FUN_6f282af0"),
    ("e1400-ac2", 0x6f2e14ba, "e83116faff", "call FUN_6f282af0"),
    ("e1400-g0c", 0x6f2e144f, "e85c0cfaff", "call FUN_6f2820b0（GS+0xc==4 态门）"),
    ("e1400-gb0", 0x6f2e146a, "e81106faff", "call FUN_6f281a80"),
    # 面E TeamSetup 槽3 case wrapper 被调
    ("col-bound", 0x6f29c269, "83f90c", "cmp ecx,0xc"),
    ("col-w18c", 0x6f29c270, "898e8c010000", "mov [esi+0x18c],ecx（色域）"),
    ("col-frm", 0x6f29c282, "8b8eb8010000", "mov ecx,[esi+0x1b8]（ColorButtonValue 帧）"),
    ("col-set", 0x6f29c288, "e893a0e0ff", "call FUN_6f0a6320（施色）"),
    ("dl-w198", 0x6f29c5dd, "898698010000", "mov [esi+0x198],eax"),
    ("dl-ff", 0x6f29c5e3, "3dff000000", "cmp eax,0xff"),
    ("dl-str1", 0x6f29c5ef, "b9fc9c976f", "mov ecx,0x6f979cfc（取串键 1）"),
    ("dl-frm", 0x6f29c5f9, "8b8e9c010000", "mov ecx,[esi+0x19c]（DownloadValue 帧）"),
    ("dl-fe", 0x6f29c60d, "3dfe000000", "cmp eax,0xfe（-2 下载错误哨兵）"),
    ("dl-str2", 0x6f29c619, "b9149d976f", "mov ecx,0x6f979d14（取串键 2）"),
    ("dl-pct", 0x6f29c637, "83f864", "cmp eax,0x64（<100 百分比）"),
    ("dl-fmt", 0x6f29c63d, "68344e966f", "push 0x6f964e34（格式串）"),
    ("tm-c0c", 0x6f29d1d7, "83ff0c", "cmp edi,0xc"),
    ("tm-w190", 0x6f29d1e9, "89be90010000", "mov [esi+0x190],edi"),
    ("tm-bound", 0x6f29d1dc, "3bbe68010000", "cmp edi,[esi+0x168]"),
    ("tm-frm", 0x6f29d245, "8b8eb0010000", "mov ecx,[esi+0x1b0]（TeamButtonTitle 帧）"),
    ("w6-row", 0x6f2987c6, "8b8970010000", "mov ecx,[ecx+0x170]（行数组）"),
]

lines.append("")
lines.append("== 字节钉值 ==")
pinbad = []
for name, va, hx, desc in PINS:
    want = bytes.fromhex(hx)
    got = read_bytes(va, len(want))
    if got != want:
        pinbad.append((name, hex(va), hx, got.hex()))
check("pins", not pinbad, "%d 钉全符" % len(PINS) if not pinbad else "不符 %s" % pinbad)

# ---------- 面A 虚表槽与静态事件件组 ----------
lines.append("")
lines.append("== 面A 虚表槽与静态事件件组 ==")
check(
    "vt-gs",
    (u32(0x6F975560), u32(0x6F975564), u32(0x6F975568), u32(0x6F97556C)) == (0x6F056AF0, 0x6F2843D0, 0x6F0562E0, 0x6F056300),
    "GS vtable 0x6f975558 slot2/3/4/5=0x6f056af0/0x6f2843d0/0x6f0562e0/0x6f056300（E-0109 事实①）",
)
check("vt-tgs-slot2", u32(0x6F9755D4) == 0x6F056AF0, "TGS vtable 0x6f9755cc slot2 同体 0x6f056af0")
check(
    "vt-ccontrol",
    (u32(0x6F95CBF4 + 0x10), u32(0x6F95CBF4 + 0x14)) == (0x6F0991F0, 0x6F056300),
    "CControl 0x6f95cbf4 slot4=0x6f0991f0（event+0xC 宿主桥）/slot5=0x6f056300（守卫）",
)
check(
    "vt-ctext",
    (u32(0x6F95B050 + 0x10), u32(0x6F95B050 + 0x14)) == (0x6F0991F0, 0x6F056300),
    "CTextFrame 0x6f95b050 slot4/5 同基类（标题帧 fire 链）",
)
check(
    "static-ev",
    (u32(0x6FB66424), u32(0x6FB6642C), u32(0x6FB6643C), u32(0x6FB66444)) == (0x6F95CD30, 0x40090064, 0x6F95CD3C, 0x40090065),
    "静态事件件组 0x6fb66424{+0 vt,+8=0x40090064}／0x6fb6643c 组 0x40090065",
)

# ---------- 面① 槽4/槽5 调用边 ----------
lines.append("")
lines.append("== 面① fire 链调用边 ==")
check("e-s4jmp", rel(0x6F0991FD) == 0x6F0562E0, "FUN_6f0991f0 尾跳→FUN_6f0562e0")
check("e-grdwalk", rel(0x6F056317) == 0x6F056340, "FUN_6f056300→FUN_6f056340（唯一调用边·E-0102⑤）")
check("e-fireq", rel(0x6F0BE3AB) == 0x6F0566D0, "FUN_6f0be3a0 观察者查询→FUN_6f0566d0")
check("e-hit", rel(0x6F296E22) == 0x6F2917F0, "case0xb 命中→FUN_6f2917f0（本地槽行定位）")
check("e-apply", rel(0x6F296E2A) == 0x6F28CCB0, "case0xb→FUN_6f28ccb0（队伍选择入口）")
check("e-team", rel(0x6F28CCFA) == 0x6F286670, "FUN_6f28ccb0 网络支→FUN_6f286670（R397⑤ 申请原语）")
check("e-local", rel(0x6F28CD06) == 0x6F286A10, "FUN_6f28ccb0 本地支→FUN_6f286a10")
check("e-e020", rel(0x6F291840) == 0x6F30E020, "FUN_6f2917f0 记录标识→FUN_6f30e020")
check("e-db40", rel(0x6F29184B) == 0x6F30DB40, "FUN_6f2917f0 本地标识→FUN_6f30db40")
check("e-d1c0", rel(0x6F28CCCF) == 0x6F29D1C0, "FUN_6f28ccb0 显示刷新→FUN_6f29d1c0（现值）")
check("e-c890", rel(0x6F29A5F5) == 0x6F29C890, "FUN_6f29a520 行尾→FUN_6f29c890（三域写站）")
check("e-c370", rel(0x6F29A57B) == 0x6F29C370, "FUN_6f29a520 行数组计数→FUN_6f29c370")
check("e-e10", rel(0x6F29A5EC) == 0x6F282E10, "FUN_6f29a520→FUN_6f282e10（arg1=[GS+0x40] 势力数界）")

# ---------- 面② 委托十对 ----------
lines.append("")
lines.append("== 面② 委托体十对（FUN_6f29a860→GS slot2） ==")
ins = linear(0x6F29A860, 0x400)
pairs = []
imm = []
for i in ins:
    if i.mnemonic == "push":
        try:
            imm.append(int(i.op_str, 0))
        except ValueError:
            pass
    elif i.mnemonic == "call" and "+ 8]" in i.op_str:
        if len(imm) >= 2:
            pairs.append((imm[-1], imm[-2]))
        imm = []
check("del-pairs", pairs == [(0, 0), (1, 1), (2, 2), (8, 3), (9, 4), (0xA, 5), (0xB, 6), (0xC, 7), (0xD, 8), (4, 9)],
      "十对 (键=NetGlue 事件码, 载荷=本屏槽3 case)=%s" % (pairs,))
check("del-call8", "call dword ptr [edx + 8]" in " ".join(i.op_str for i in ins if i.mnemonic == "call") or any("edx + 8" in i.op_str or "eax + 8" in i.op_str for i in ins if i.mnemonic == "call"),
      "十站 call [GS vt+8]（slot2=0x6f056af0 注册原语）")

# ---------- 面E TeamSetup 槽3 跳表与臂 ----------
lines.append("")
lines.append("== 面E TeamSetup 槽3 跳表 0x6f296c70 十二项与臂被调 ==")
jt = [u32(0x6F296C70 + 4 * i) for i in range(12)]
want_jt = [0x6F296BC9, 0x6F296BD8, 0x6F296BE7, 0x6F296BF6, 0x6F296C05, 0x6F296C14, 0x6F296C23, 0x6F296C32, 0x6F296C41, 0x6F296C50, 0x6F296C65, 0x6F296C5F]
check("jt", jt == want_jt, "跳表=%s（case0xa=共享尾空臂返 1）" % [hex(v) for v in jt])
arms = [0x6F296BCA, 0x6F296BD9, 0x6F296BE8, 0x6F296BF7, 0x6F296C06, 0x6F296C15, 0x6F296C24, 0x6F296C33, 0x6F296C42, 0x6F296C51, 0x6F296C60]
want_arms = [0x6F296CE0, 0x6F295BD0, 0x6F298610, 0x6F298820, 0x6F298840, 0x6F298210, 0x6F2987C0, 0x6F298800, 0x6F2987E0, 0x6F296170, 0x6F296DF0]
got_arms = [rel(a) for a in arms]
check("arms", got_arms == want_arms, "十一臂被调=%s" % [hex(v) for v in got_arms])
check("w-inner", (rel(0x6F2987D5), rel(0x6F298815), rel(0x6F2987F5), rel(0x6F298829), rel(0x6F298863), rel(0x6F29618A)) ==
      (0x6F29C260, 0x6F29CD20, 0x6F29C670, 0x6F29A640, 0x6F29A640, 0x6F29C5D0),
      "wrapper 内层：case6→FUN_6f29c260(色)/case7→0x6f29cd20(种族)/case8→0x6f29c670(残障)/case3→0x6f29a640/case4→0x6f29a640/case9 尾跳 0x6f29c5d0(进度)")
check("w4-first", rel(0x6F298859) == 0x6F29D1C0, "case4 wrapper 先 FUN_6f29d1c0(row,event+0x14) 后 FUN_6f29a640")
check("w5-two", rel(0x6F29821D) == 0x6F29A640 and rel(0x6F298227) == 0x6F29A640, "case5 wrapper FUN_6f29a640 双调(+0x10/+0x14)＝MoveSlot")
check("w9-byte", read_bytes(0x6F296176, 4) == bytes.fromhex("0fb64214"), "case9 wrapper movzx byte [event+0x14]（进度字节）后尾跳")

# ---------- 面① 条目 +0 读方普查（负结论·双证） ----------
lines.append("")
lines.append("== 面① 条目 +0（行号）读方普查＝全像零读方 ==")
sites180 = disp32_sites(0x180, 0x6F288000, 0x6F2A0000)
want_sites = sorted([0x6F289102, 0x6F289EE3, 0x6F28B036, 0x6F29764B, 0x6F296985, 0x6F29D284, 0x6F297065,
                     0x6F28D081, 0x6F28D095, 0x6F28D0A9, 0x6F28D0BC, 0x6F28D0EA, 0x6F296E07, 0x6F29B6CD, 0x6F29E96B])
check("census180", sites180 == want_sites, "0x6f288000..0x6f2a0000 域 disp32 0x180 deref 站 15 处全表=%s" % [hex(v) for v in sites180])
hosts = {s: find_start(s) for s in sites180}
check("census-known",
      0x6F296DF0 <= 0x6F296E07 < 0x6F296E33 and 0x6F29D270 <= 0x6F29D284 < 0x6F29D298
      and 0x6F2890A0 <= 0x6F289102 < 0x6F289200 and all(0x6F28D070 <= s < 0x6F28D0F7 for s in (0x6F28D081, 0x6F28D095, 0x6F28D0A9, 0x6F28D0BC, 0x6F28D0EA)),
      "表族五站体域归置：0x6f296e07∈FUN_6f296df0〔0x6f296df0,0x6f296e33)／0x6f29d284∈FUN_6f29d270（E-0287 增补 E 42B）／"
      "0x6f289102∈CTeamSetup ctor FUN_6f2890a0／清除对偶五站∈FUN_6f28d070〔0x6f28d070,0x6f28d0f7)（R414·两体前缘无 CC 填充＝find_start 启发式不适用）")
fp = sorted(set(hex(v) for s, v in hosts.items() if v is not None and s not in (0x6F296E07, 0x6F29D284, 0x6F289102)
                and not (0x6F28D070 <= s < 0x6F28D0F7)))
check("census-fp", fp == sorted({"0x6f289e30", "0x6f28b030", "0x6f296850", "0x6f297050", "0x6f297630", "0x6f29b6b0", "0x6f29e8f0"}),
      "余站宿主（find_start CC+序言）=%s＝屏对象域假阳性（体含离场旗 0x6fb662e8／音频 FUN_6f3222b0·0x6f3225f0／+0x1a0 屏域，非 CTeamSetup 表族）" % fp)
body296 = linear(0x6F296DF0, 0x100)
cmp_mem = [i.address for i in body296 if i.mnemonic == "cmp" and "[" in i.op_str]
mov_tbl = [i.address for i in body296 if i.mnemonic == "mov" and "ecx + 0x180" in i.op_str]
check("scan-only4", cmp_mem == [0x6F296E10] and mov_tbl == [0x6F296E07],
      "case0xb 体唯一条目内读=cmp [eax],edi@0x6f296e10（eax=表基+4+8i·条目+4）；表基装载唯站 mov eax,[ecx+0x180]@0x6f296e07——条目+0 无读（cmp 站=%s）" % [hex(v) for v in cmp_mem])

# ---------- 面③ 调用方普查 ----------
lines.append("")
lines.append("== 面③ 序段门三体调用方普查（E8+E9 双码） ==")
c_ac = e8_callers(0x6F282AF0)
check("callers-ac", c_ac == [0x6F284FB5, 0x6F2999F3, 0x6F2E145F, 0x6F2E14BA] and not e9_callers(0x6F282AF0),
      "FUN_6f282af0 E8 恰 4 站/E9 零=%s（GS case0 体 0x6f284fb5／行构造体序段／FUN_6f2e1400×2）" % [hex(v) for v in c_ac])
c_2c = e8_callers(0x6F286B80)
check("callers-2c", c_2c == [0x6F28CCE1, 0x6F29181D, 0x6F296DA2, 0x6F2985BB, 0x6F298FA6, 0x6F2999E1, 0x6F29A612, 0x6F29A673] and not e9_callers(0x6F286B80),
      "FUN_6f286b80 E8 恰 8 站/E9 零=%s" % [hex(v) for v in c_2c])
c_rec = e8_callers(0x6F282140)
check("callers-rec", c_rec == [0x6F281826, 0x6F2870EA, 0x6F299A1B, 0x6F2BD0A3, 0x6F2E1439] and not e9_callers(0x6F282140),
      "FUN_6f282140 E8 恰 5 站/E9 零=%s（G3 链 0x6f281826∈FUN_6f281770＝e0338 同站）" % [hex(v) for v in c_rec])
check("dl-host", find_start(0x6F284217) == 0x6F284140, "0x6f284217 宿主=FUN_6f284140（e0109 事实⑥「DistFile 完成+Auth」体）")

# ---------- 汇总 ----------
lines.append("")
lines.append("PASS %d FAIL %d" % (ok, bad))
text = "\n".join(lines) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("sha256 " + digest + "\n" + text)
    print("WROTE", SUMMARY)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
    sys.exit(1 if bad else 0)
elif "--check" in sys.argv:
    with open(SUMMARY, "rb") as f:
        old = f.read().decode("utf-8")
    want = "sha256 " + digest
    okc = old.split("\n")[0] == want
    print("CHECK", "PASS" if okc else "FAIL", want)
    sys.exit(0 if okc else 1)
else:
    print(text)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
