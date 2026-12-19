# -*- coding: utf-8 -*-
# R222 探针（RENDER-SDBHOST14-EV 续棒·probe_render_sdbhost22_ev.py）：R221 沿留①＋③闭合
# ＝①UNRES 2 站（0x6f7fac7a/0x6f7fac84 伴站对·E8→0x6f7ea9b0）函数级宿主＝FUN_6f7f9070
#   （e0211 增补A 既档「表驱动 LR 归约主环」33998B·extent 包含机核＋entry 序言机读＋站窗局部线性解码）
# ＋③0x6f0a1f40 own-body（55B/15·26 类 UI Frame 族共享 slot27·e0178/e0209 槽值既录 join）
#   ＋0x6f0cab80 thunk（5B/1→0x6f0cab90）＋0x6f0cab90 own-body（87B/36·e0297 语义既档「走查泵」join）。
# 零桥 capstone＋PE 直读；期望值＝builder bp22.py 自 recon_out22.json 机械注入（零手抄）；
# --write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/运行期探针。
import hashlib
import os
import struct
import sys
from collections import Counter

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost22-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def u32(va):
    return struct.unpack("<I", rb(va, 4))[0]


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=12000):
    seq = []
    va = start
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob"
        if b[0] == 0xCC:
            return seq, va, "hit_cc"
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode"
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            ok = True
            for (a, hx_, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and a + ins.size == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless"
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc
            nb3 = rb(nxt, 3) or b""
            if ok and nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue"
            va = nxt
            continue
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long"


def body_facts(start):
    seq, iend, kind = walk(start)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind,
            "seq": seq, "sha": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


IDX8, IDX9, IDXJ = {}, {}, {}
for _nm, _va0, _vs, _ro, _rs in secs:
    blob = data[_ro:_ro + _rs]
    n = len(blob)
    for op, idx in ((0xE8, IDX8), (0xE9, IDX9)):
        i = blob.find(bytes([op]))
        while i >= 0:
            if i <= n - 5:
                idx.setdefault(_va0 + i + 5 + struct.unpack_from("<i", blob, i + 1)[0], []).append(_va0 + i)
            i = blob.find(bytes([op]), i + 1)
    i = blob.find(b"\x0f")
    while i >= 0:
        if i <= n - 6 and 0x80 <= blob[i + 1] <= 0x8F:
            IDXJ.setdefault(_va0 + i + 6 + struct.unpack_from("<i", blob, i + 2)[0], []).append(_va0 + i)
        i = blob.find(b"\x0f", i + 1)


def dws(target):
    tb = struct.pack("<I", target)
    out = []
    for _nm, va0, _vs, ro, rs in secs:
        blob = data[ro:ro + rs]
        i = blob.find(tb)
        while i >= 0:
            if i <= len(blob) - 5:
                out.append(va0 + i)
            i = blob.find(tb, i + 1)
    return sorted(out)


def rtti_name(vt_slot):
    for k in range(0, 96):
        b2 = vt_slot - 4 * k
        col = u32(b2 - 4)
        if va2off(secs, col) is None:
            continue
        sig = u32(col)
        if sig not in (0, 1):
            continue
        td = u32(col + 12)
        if va2off(secs, td) is None:
            continue
        nm = rb(td + 8, 200).split(b"\0")[0].decode("ascii", "replace")
        if not nm.startswith(".?A"):
            continue
        return {"slot": hx(vt_slot), "base": hx(b2), "idx": k, "name": nm}
    return {"slot": hx(vt_slot), "base": None, "idx": -1, "name": None}


ALO, AHI = 0x6F001000, 0x70000000

EMIT_LINES = []
CHECKS = []


def emit(s):
    EMIT_LINES.append(s)


z_hx = hx


def check(key, ok, msg):
    CHECKS.append((key, bool(ok)))
    emit("[%s] %s  %s" % ("PASS" if ok else "FAIL", key, msg))

# ---- 期望值＝侦察读数直拷（builder bp22.py 机械注入·零手抄）----
EXP = {'sha': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', 'host': {'addr': '0x6f7f9070', 'entry16': '558bec6aff6853b3936f64a100000000', 'size_arch': 33998, 'iend_arch': '0x6f80153e', 'naive_walk': {'size': 6596, 'kind': 'bad_decode', 'iend': '0x6f7faa34'}}, 'stations': {'st1': '0x6f7fac7a', 'st2': '0x6f7fac84', 'bytes1': 'e831fdfeff', 'bytes2': 'e827fdfeff', 'misalign': {'byte_0x6f7fa816': 'cc', 'bytes_0x6f7fa817': 'e8ffff8b46'}, 'pre1': ['0x6f7fac6e', '6a008d4e04'], 'pre2': ['0x6f7fac7f', '6a008d4e2c']}, '0x6f7ea9b0': {'size': 143, 'count': 59, 'kind': 'ret_cc1', 'pre_cc': 6, 'sha': '0e5ce8eac9c4d3b73eb35ad1148a370aaf39c91e8d70dd507cab7add0e6db8be', 'e8': ['0x6f7e8ae8', '0x6f7e8d66', '0x6f7e8d70', '0x6f7e9102', '0x6f7ea4e5', '0x6f7f88eb', '0x6f7f943e', '0x6f7f95c1', '0x6f7fac7a', '0x6f7fac84'], 'e9': [], 'dw': [], 'jcc': []}, '0x6f0a1f40': {'size': 55, 'count': 15, 'kind': 'ret_cc9', 'pre_cc': 2, 'sha': '190413591d9042676d7f2b969215cb5d21f667817a3e9f57442bbf7abc5db819', 'seq': [['0x6f0a1f40', '56', 'push', 'esi'], ['0x6f0a1f41', '8bf1', 'mov', 'esi, ecx'], ['0x6f0a1f43', '8b8e20010000', 'mov', 'ecx, dword ptr [esi + 0x120]'], ['0x6f0a1f49', '85c9', 'test', 'ecx, ecx'], ['0x6f0a1f4b', '7409', 'je', '0x6f0a1f56'], ['0x6f0a1f4d', 'ff4904', 'dec', 'dword ptr [ecx + 4]'], ['0x6f0a1f50', '7504', 'jne', '0x6f0a1f56'], ['0x6f0a1f52', '8b01', 'mov', 'eax, dword ptr [ecx]'], ['0x6f0a1f54', 'ff10', 'call', 'dword ptr [eax]'], ['0x6f0a1f56', '8d8eb4000000', 'lea', 'ecx, [esi + 0xb4]'], ['0x6f0a1f5c', 'c7862001000000000000', 'mov', 'dword ptr [esi + 0x120], 0'], ['0x6f0a1f66', 'e8d5ac0100', 'call', '0x6f0bcc40'], ['0x6f0a1f6b', 'c7861c01000001000000', 'mov', 'dword ptr [esi + 0x11c], 1'], ['0x6f0a1f75', '5e', 'pop', 'esi'], ['0x6f0a1f76', 'c3', 'ret', '']], 'e8': ['0x6f0ca344', '0x6f297543', '0x6f2975a3', '0x6f2d7063', '0x6f2d7143', '0x6f2d7163', '0x6f2d717d', '0x6f367b6c', '0x6f3a2ad3', '0x6f3a2ae0', '0x6f3c42b3'], 'e9': ['0x6f0a357e', '0x6f0a443e', '0x6f0ac087', '0x6f0c9b3b', '0x6f2d6dfb', '0x6f2d6e2b', '0x6f2d6fd1', '0x6f2d7011', '0x6f2d7122', '0x6f2d72b2', '0x6f3a2af0', '0x6f3a2b60', '0x6f3a2c71', '0x6f3c1310'], 'dw': ['0x6f95a7cc', '0x6f95aa40', '0x6f95ae40', '0x6f95af94', '0x6f95c7d4', '0x6f977424', '0x6f97cb9c', '0x6f97cd0c', '0x6f97d378', '0x6f97fdf0', '0x6f9835dc', '0x6f983e60', '0x6f983fc4', '0x6f9842a8', '0x6f984410', '0x6f9846e0', '0x6f98484c', '0x6f9849b8', '0x6f984b18', '0x6f98eda8', '0x6f990234', '0x6f9924b8', '0x6f993718', '0x6f994270', '0x6f99457c', '0x6f994f78'], 'jcc': []}, '0x6f0cab80': {'size': 5, 'count': 1, 'kind': 'jmp_tail_cc11', 'pre_cc': 7, 'sha': 'ec7d2aa54ab353ae3e298f2752ca2bce4eae1ebdb8c1ddeefde03cd044576859', 'seq': [['0x6f0cab80', 'e90b000000', 'jmp', '0x6f0cab90']], 'e8': ['0x6f0a354b', '0x6f0a36fa', '0x6f368ea9', '0x6f368eb4', '0x6f368ebf', '0x6f3a466a', '0x6f3a4675'], 'e9': [], 'dw': [], 'jcc': []}, '0x6f0cab90': {'size': 87, 'count': 36, 'kind': 'ret_cc9', 'pre_cc': 11, 'sha': '1e9e39a89f3df20393f3cb754e9cc957ae666795ab06a1ed6c86b12b74b56b63', 'seq': [['0x6f0cab90', '56', 'push', 'esi'], ['0x6f0cab91', '8bf1', 'mov', 'esi, ecx'], ['0x6f0cab93', '57', 'push', 'edi'], ['0x6f0cab94', '33ff', 'xor', 'edi, edi'], ['0x6f0cab96', '397e14', 'cmp', 'dword ptr [esi + 0x14], edi'], ['0x6f0cab99', '7619', 'jbe', '0x6f0cabb4'], ['0x6f0cab9b', '53', 'push', 'ebx'], ['0x6f0cab9c', '33db', 'xor', 'ebx, ebx'], ['0x6f0cab9e', '8bff', 'mov', 'edi, edi'], ['0x6f0caba0', '8b4e0c', 'mov', 'ecx, dword ptr [esi + 0xc]'], ['0x6f0caba3', '03cb', 'add', 'ecx, ebx'], ['0x6f0caba5', 'e896020000', 'call', '0x6f0cae40'], ['0x6f0cabaa', '47', 'inc', 'edi'], ['0x6f0cabab', '83c318', 'add', 'ebx, 0x18'], ['0x6f0cabae', '3b7e14', 'cmp', 'edi, dword ptr [esi + 0x14]'], ['0x6f0cabb1', '72ed', 'jb', '0x6f0caba0'], ['0x6f0cabb3', '5b', 'pop', 'ebx'], ['0x6f0cabb4', '8b5618', 'mov', 'edx, dword ptr [esi + 0x18]'], ['0x6f0cabb7', '8b4608', 'mov', 'eax, dword ptr [esi + 8]'], ['0x6f0cabba', 'c1e206', 'shl', 'edx, 6'], ['0x6f0cabbd', '2b5618', 'sub', 'edx, dword ptr [esi + 0x18]'], ['0x6f0cabc0', '035614', 'add', 'edx, dword ptr [esi + 0x14]'], ['0x6f0cabc3', 'c1ea06', 'shr', 'edx, 6'], ['0x6f0cabc6', 'd1e8', 'shr', 'eax, 1'], ['0x6f0cabc8', '895618', 'mov', 'dword ptr [esi + 0x18], edx'], ['0x6f0cabcb', '394614', 'cmp', 'dword ptr [esi + 0x14], eax'], ['0x6f0cabce', '730d', 'jae', '0x6f0cabdd'], ['0x6f0cabd0', '3bd0', 'cmp', 'edx, eax'], ['0x6f0cabd2', '7309', 'jae', '0x6f0cabdd'], ['0x6f0cabd4', '50', 'push', 'eax'], ['0x6f0cabd5', '8d4e04', 'lea', 'ecx, [esi + 4]'], ['0x6f0cabd8', 'e883070000', 'call', '0x6f0cb360'], ['0x6f0cabdd', '5f', 'pop', 'edi'], ['0x6f0cabde', 'c7461400000000', 'mov', 'dword ptr [esi + 0x14], 0'], ['0x6f0cabe5', '5e', 'pop', 'esi'], ['0x6f0cabe6', 'c3', 'ret', '']], 'e8': [], 'e9': ['0x6f0cab80'], 'dw': [], 'jcc': []}, 'dw26_names': ['.?AVCAdvancedOptionsDisplay@@', '.?AVCAdvancedOptionsPane@@', '.?AVCAllianceSlot@@', '.?AVCBattleNetSubPanel@@', '.?AVCEscMenuMainPanel@@', '.?AVCFrame@@', '.?AVCGlueToolTipWar3@@', '.?AVCHighlightFrame@@', '.?AVCLoadSavedGameScreen@@', '.?AVCLoadingPlayerSlot@@', '.?AVCLocalMultiplayerCreate@@', '.?AVCLocalMultiplayerLoad@@', '.?AVCMapInfoPane@@', '.?AVCMessageFrame@@', '.?AVCMinimap@@', '.?AVCMultiboardListBoxElement@@', '.?AVCQuestDialog@@', '.?AVCSaveReplayPanel@@', '.?AVCScoreScreen@@', '.?AVCScrollFrame@@', '.?AVCSimpleTop@@', '.?AVCSinglePlayerMenu@@', '.?AVCSkirmish@@', '.?AVCSuspendPlayerSlot@@', '.?AVCTimeCover@@', '.?AVCViewReplayScreen@@'], 'layer3': {'0x6f0bcc40': {'size': 91, 'count': 37, 'kind': 'jmp_tail_cc5', 'pre_cc': 6, 'sha': '4e11f9bf45485b27116e4bd4e30c95d36dab0facb6fca6b6c7f783b9546f52d9', 'e8': ['0x6f0a1f66', '0x6f0bc6b7'], 'e9': [], 'dw': [], 'jcc': []}, '0x6f0cae40': {'size': 54, 'count': 14, 'kind': 'ret_cc10', 'pre_cc': 0, 'sha': 'aee26a29758b3c44badd53e369dec32124bf0073eecb25eacf02e88ad143197f', 'e8': ['0x6f0a2d45', '0x6f0a2da5', '0x6f0a2e36', '0x6f0a2f46', '0x6f0a3026', '0x6f0a3135', '0x6f0caba5', '0x6f0cae25', '0x6f0cb1c5', '0x6f0cb287', '0x6f0cb409'], 'e9': ['0x6f0a2ef0'], 'dw': [], 'jcc': []}, '0x6f0cb360': {'size': 198, 'count': 77, 'kind': 'ret_cc10', 'pre_cc': 3, 'sha': 'ecffb8aa5c750f326e0f21d698d6c3677a557723abd06d49d9a65defa030cff1', 'e8': ['0x6f0cabd8'], 'e9': [], 'dw': [], 'jcc': []}}, 'archive': ['A 组（own-body/extent 级既档·引用即闭＋本刀复钉）＝FUN_6f7f9070＝e0211 增补A「表驱动 LR 归约主环」（34KB 全文 raw a#0·token 流×值栈双栈·e0211i-bridge REA pc 33998B＋calls(50) 名单既含 0x6f7ea9b0＝宿主权威 join）＋0x6f0cab90＝e0297 语义简形「走查泵（0x14 计数环 FUN_6f0cae40＋0x18 容量步进 ×63/64 收缩——E-0244 hitwalk 带邻族）」（e0070-override-semantics／e0277／e0293／e0333 调用面既档＝thunk_FUN_6f0cab90 渲染管线语境）', 'B 组（槽值级既录·join 扩展）＝0x6f0a1f40＝e0178（CFrame 57 槽类 slot27 值＋CDialog 覆写 0x6f0ac050＝「族共享槽3/27」机制根）＋e0209（值级 5 类既录＋「次级共享槽值族未逐槽定性」）＝本刀 26 站机读 RTTI join 扩展（26 类全 idx27·e0209 之 ChatDialog 值级记录与本刀 dw 站集差异＝继承/覆写面·零冲突·归 e0209 域窗沿留）', 'C 组（零在档新钉）＝0x6f0a1f40 own-body／0x6f0cab80 thunk own-body／0x6f0bcc40（零命中）／0x6f0cb360（零命中）＝census 级登记；0x6f7fac7a／0x6f7fac84／0x6f7fa817＝仅 R220/R221 世系自身行命中（e0300＋sdbhost20/21 摘要＋台账）＝UNRES 宿主闭合为本刀新登记', '阳性对照＝0x6fbede70 146 命中／0x6f6ed970 28 命中（corpus 2909 文件 56,711,729B）＝grep 通道有效'], 'narrative': ['R221 沿留①闭合＝UNRES 2 站＝{0x6f7fac7a, 0x6f7fac84}（伴站对·相距 10B·双站 E8→0x6f7ea9b0＝slot1 节点重挂核 143B/59 ret_cc1〔R220/R221 既钉复钉〕·arg 序列 `push 0; lea ecx,[esi+4]`／`push 0; lea ecx,[esi+0x2c]`＝arg=0 支〔逐节点虚调 slot0〕·EH 态写 [ebp-4]=1 语境＝teardown 区）＝**函数级宿主＝FUN_6f7f9070＝e0211 增补A 既档「表驱动 LR 归约主环」（JASS 编译器·34KB＝33998B·extent [0x6f7f9070,0x6f80153e) 双站包含机核＋entry 16B 序言机读 558bec6aff68…＋e0211i-bridge REA calls(50) 名单既含 0x6f7ea9b0 互证＋双站 0x20 窗局部线性解码干净**＝巨函数线性走查 6596B/1963 条止于 bad_decode @0x6f7faa34（跳表/分支区·故宿主归容走既档 extent 包含＝R7 式补钉）＝0x6f7fa817「块域」精化＝0x6f7fa816＝e9（0x6f7fa817 落 E9 imm 场·自该址解码 e8 ff ff… 靶 0xb60ba81b 出映像＝伪解码界机器坐实·真宿主即巨函数体内）', 'R221 沿留③闭合＝**0x6f0a1f40 own-body 新钉**＝[0x6f0a1f40,0x6f0a1f77) 55B/15 ret_cc9 前界 cc×2＝[esi+0x120] 非零→[ecx+4] 引用计数减一·归零→call [[ecx]] slot0 虚调析构→[esi+0x120]=0→0x6f0bcc40(ecx=[esi+0xb4])→[esi+0x11c]=1→ret＝「持引用对象释放＋子对象清理＋置旗」步骤体·census E8 11 站／E9 14 站／dw 26 站全在虚表 idx27＝CFrame 基 UI Frame 族 26 类共享 slot27（e0178 槽值＋CDialog 覆写 0x6f0ac050 机制根·e0209 值级 5 类既录→本刀 26 站机读扩展）＝**0x6f0cab80 thunk own-body 新钉**＝5B/1 裸 jmp→0x6f0cab90（E8 7 站 {0x6f0a354b〔0x6f0a3540 体·R221 既钉〕,0x6f0a36fa,0x6f368ea9/b4/bf,0x6f3a466a/75}）＝**0x6f0cab90 own-body 新钉**＝[0x6f0cab90,0x6f0cabe7) 87B/36 ret_cc9 前界 cc×11＝[esi+0x14] 计数门→0x18 步长逐元素 call 0x6f0cae40→缩容公式 edx＝(63·[esi+0x18]+[esi+0x14])>>6 对 [esi+8]>>1 半容量门→0x6f0cb360(this+4, half) 重配→[esi+0x14]=0＝「逐元素析构＋摊还缩容」清空体·census E8 0／E9 恰 1＝thunk 独占进入／dw 0（e0297 语义简形「走查泵」既档 join·本刀 byte 级＋缩容重配支全形补全）＝层三 callee 站级＝0x6f0bcc40 91B/37 jmp_tail_cc5（E8 恰 2·零在档）／0x6f0cae40 54B/14 ret_cc10（e0297 短引）／0x6f0cb360 198B/77 ret_cc10（零在档）＝census 级登记不转录', '方法注记＝巨函数（33998B）宿主归容＝naive 线性走查不可达站（跳表截断 6596B）→三证改走〔①entry 序言机读②既档 extent 区间包含③站窗 0x20 局部线性解码＋REA calls 名单互证〕＝R7 式「UNRES 由既档 extent 包含补钉」成法；伪解码界判定＝前字节 e9＋自址解码靶出映像双机证；thunk 链闭合判定＝真体 E9 恰 1＝thunk 独占＋thunk E8 表全解析', '沿留移交（第 223 轮起·按需域窗）＝①0x6f0a1f40 的 E8 11 站宿主面全表（census 在档·归容未逐件登记）②0x6f0cab80 E8 7 站余 6 站宿主归容（0x6f0a354b 既档 R221·余 6 站 0x6f36 域×3／0x6f3a 域×2／0x6f0a36fa）③层三 own-body 按需（0x6f0bcc40／0x6f0cae40／0x6f0cb360 三件 census 在档）④e0209 ChatDialog 值级记录与本刀 dw 站集差异归其域窗⑤0x6f7f9070 内环站语义（arg=0 拆除对 =4/+0x2c 两子表的业务名·归 e0211 域窗）＝承原样＝R221 沿留②④⑤⑥＋R220 沿留②④⑤＋R219 沿留①②③⑤〔台账序〕＋R219 新增⑥余项＋R218②③④⑦＋R217②④＋R215③④⑤＋R214②③＋R213③⑥＋R212②③④＋R211④＋R209⑤＋R208④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R221 沿留①③〔＝R220 沿留①③〕就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R222 节「R221 沿留①③就此闭合」句核落库＝提交后收班']}
# ================= R1 沿留①＝UNRES 2 站函数级宿主＝FUN_6f7f9070 =================
emit("")
emit("[S0] 目标＝Game.dll sha256 " + GAME_DLL_SHA256 + "＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝bp22 自 recon_out22.json 机械注入；本窗＝R222 续棒（R221 沿留①＋③闭合）")
H = EXP["host"]
f = body_facts(int(H["addr"], 16))
seq_h = f.pop("seq")
check("R1.host_entry", rb(int(H["addr"], 16), 16).hex() == H["entry16"],
      "FUN_6f7f9070 entry 16B 机读＝" + H["entry16"] + "＝push ebp; mov ebp,esp; push -1; push seh; …（e0211 增补A「表驱动 LR 归约主环」既档入口）")
ha = int(H["addr"], 16)
ext_lo, ext_hi = ha, ha + H["size_arch"]
in1 = ext_lo <= int(EXP["stations"]["st1"], 16) < ext_hi
in2 = ext_lo <= int(EXP["stations"]["st2"], 16) < ext_hi
check("R1.host_extent", H["size_arch"] == 33998 and in1 and in2,
      "既档 extent [0x6f7f9070," + H["iend_arch"] + ") 33998B 双站包含＝0x6f7fac7a／0x6f7fac84 皆在区间（e0211i-bridge REA pc 33998B 权威 join）")
check("R1.host_naive_walk", f["size"] == H["naive_walk"]["size"] and f["kind"] == H["naive_walk"]["kind"] and z_hx(f["iend"]) == H["naive_walk"]["iend"],
      "入口线性走查 " + str(f["size"]) + "B/" + str(f["count"]) + " 止于 " + f["kind"] + " @" + z_hx(f["iend"]) + "＝跳表/分支区截断（巨函数线性不可达站·故宿主归容走既档 extent 包含）")
M = EXP["stations"]["misalign"]
b17 = rb(int("0x6f7fa817", 16), 5)
mis_rel = struct.unpack_from("<i", bytes.fromhex(b17.hex()), 1)[0]
mis_call = int("0x6f7fa817", 16) + 5 + mis_rel
check("R1.misalign_6f7fa817", rb(int("0x6f7fa816", 16), 1) == bytes.fromhex(M["byte_0x6f7fa816"]) and b17.hex() == M["bytes_0x6f7fa817"] and not (ALO <= mis_call < AHI),
      "0x6f7fa816＝e9（E9 指令起）→0x6f7fa817＝其 imm 场内＝R220「块域」起实为伪解码界（自该址解 e8 ff ff… 得靶 " + z_hx(mis_call) + " 出映像＝机器坐实·真宿主＝FUN_6f7f9070 体内）")
S = EXP["stations"]
for st, prek in (("st1", "pre1"), ("st2", "pre2")):
    sa = int(S[st], 16)
    b5 = rb(sa, 5)
    tgt = sa + 5 + struct.unpack_from("<i", bytes.fromhex(b5.hex()), 1)[0]
    p0, p5 = S[prek]
    check("R1." + st, b5.hex() == S["bytes" + st[-1]] and z_hx(tgt) == "0x6f7ea9b0" and rb(int(p0, 16), 5).hex() == p5,
          "站 " + z_hx(sa) + "＝e8 rel32→0x6f7ea9b0（slot1 节点重挂核）＋前置 " + p0 + "＝" + p5 + "（push 0; lea ecx,[esi+4]/[esi+0x2c]＝arg=0 支·parser ctx 子表拆除）")
C = EXP["0x6f7ea9b0"]
fc = body_facts(int("0x6f7ea9b0", 16))
fc.pop("seq")
e8 = [z_hx(x) for x in sorted(IDX8.get(int("0x6f7ea9b0", 16), []))]
check("R1.callee", fc["size"] == C["size"] and fc["count"] == C["count"] and fc["kind"] == C["kind"] and fc["pre_cc"] == C["pre_cc"] and fc["sha"] == C["sha"]
      and S["st1"] in e8 and S["st2"] in e8,
      "0x6f7ea9b0＝slot1 重挂核（143B/59 ret_cc1·R220/R221 既钉复钉）·E8 census " + str(len(e8)) + " 站含双新站＝宿主面扩展")

# ================= R2 沿留③＝0x6f0a1f40 own-body＋0x6f0cab80 thunk→0x6f0cab90 =================
emit("")
emit("  [R2] 0x6f0a1f40 own-body＝[esi+0x120] 引用计数门→虚调 slot0＋[esi+0xb4]→0x6f0bcc40＋[esi+0x11c]=1（R220 沿留③·e0178/e0209 槽值既录 join·本刀 byte 级新钉）")
L = EXP["0x6f0a1f40"]
f = body_facts(int("0x6f0a1f40", 16))
seq1 = [(z_hx(a), h, m, o) for a, h, m, o in f["seq"]]
c1 = {
    "e8": [z_hx(x) for x in sorted(IDX8.get(0x6f0a1f40, []))],
    "e9": [z_hx(x) for x in sorted(IDX9.get(0x6f0a1f40, []))],
    "dw": [z_hx(x) for x in dws(0x6f0a1f40)],
    "jcc": [z_hx(x) for x in sorted(IDXJ.get(0x6f0a1f40, []))],
}
check("R2.left1", f["size"] == L["size"] and f["count"] == L["count"] and f["kind"] == L["kind"] and f["pre_cc"] == L["pre_cc"]
      and f["sha"] == L["sha"] and seq1 == [tuple(x) for x in L["seq"]]
      and c1["e8"] == L["e8"] and c1["e9"] == L["e9"] and c1["dw"] == L["dw"] and c1["jcc"] == L["jcc"],
      "extent [0x6f0a1f40,0x6f0a1f77) " + str(L["size"]) + "B/" + str(L["count"]) + " " + L["kind"] + " 前界 cc×" + str(L["pre_cc"])
      + "·SEQ " + str(L["count"]) + " 条逐元组全符·census E8 " + str(len(L["e8"])) + " E9 " + str(len(L["e9"])) + " dw " + str(len(L["dw"])) + " jcc 0")
emit("  0x6f0a1f40 SEQ〔" + str(L["count"]) + " 条·capstone 机器解码零手抄〕")
for a, h, m, o in seq1:
    emit("   " + a + "  " + h.ljust(14) + " " + m + (" " + o if o else ""))
vt_ok = True
names = []
for ds in c1["dw"]:
    v = rtti_name(int(ds, 16))
    names.append(v["name"])
    if v["idx"] != 27:
        vt_ok = False
check("R2.dw26", vt_ok and sorted(names) == sorted(EXP["dw26_names"]) and len(names) == 26,
      "dw 26 站全在虚表 idx27（26 类名集合与侦察读数恒等）＝CFrame 基 UI Frame 族共享 slot27（e0209 值级既录 5 类→本刀 26 站机读扩展）")
emit("  26 类＝" + "／".join(n[5:].split("@@")[0] for n in sorted(names)))
T = EXP["0x6f0cab80"]
ft = body_facts(int("0x6f0cab80", 16))
s_th = [(z_hx(a), h, m, o) for a, h, m, o in ft["seq"]]
check("R2.thunk", ft["size"] == 5 and ft["count"] == 1 and ft["kind"] == "jmp_tail_cc11" and s_th == [("0x6f0cab80", "e90b000000", "jmp", "0x6f0cab90")]
      and [z_hx(x) for x in sorted(IDX8.get(0x6f0cab80, []))] == T["e8"] and not IDX9.get(0x6f0cab80),
      "0x6f0cab80＝5B/1 裸 jmp→0x6f0cab90（jmp_tail_cc11）·E8 7 站 {0x6f0a354b〔0x6f0a3540 体·R221 既钉〕,0x6f0a36fa,0x6f368ea9/b4/bf,0x6f3a466a/75}·E9 0")
B = EXP["0x6f0cab90"]
fb = body_facts(int("0x6f0cab90", 16))
s_bd = [(z_hx(a), h, m, o) for a, h, m, o in fb["seq"]]
c_b = {
    "e8": [z_hx(x) for x in sorted(IDX8.get(0x6f0cab90, []))],
    "e9": [z_hx(x) for x in sorted(IDX9.get(0x6f0cab90, []))],
    "dw": [z_hx(x) for x in dws(0x6f0cab90)],
    "jcc": [z_hx(x) for x in sorted(IDXJ.get(0x6f0cab90, []))],
}
check("R2.body", fb["size"] == B["size"] and fb["count"] == B["count"] and fb["kind"] == B["kind"] and fb["pre_cc"] == B["pre_cc"]
      and fb["sha"] == B["sha"] and s_bd == [tuple(x) for x in B["seq"]]
      and c_b["e8"] == B["e8"] and c_b["e9"] == B["e9"] and c_b["dw"] == B["dw"] and c_b["jcc"] == B["jcc"],
      "0x6f0cab90 extent [0x6f0cab90,0x6f0cabe7) 87B/36 ret_cc9 前界 cc×11·SEQ 逐元组全符·census E8 0／E9 恰 1＝thunk 独占进入／dw 0（e0297 语义既档「走查泵·E-0244 hitwalk 邻族」join·本刀 byte 级新钉）")
emit("  0x6f0cab90 SEQ〔" + str(B["count"]) + " 条·capstone 机器解码零手抄〕")
for a, h, m, o in s_bd:
    emit("   " + a + "  " + h.ljust(14) + " " + m + (" " + o if o else ""))
pins = dict((z_hx(a), (m, o)) for a, h, m, o in fb["seq"])
check("R2.body_pins", pins.get("0x6f0caba5") == ("call", "0x6f0cae40") and pins.get("0x6f0cabab") == ("add", "ebx, 0x18")
      and pins.get("0x6f0cabba") == ("shl", "edx, 6") and pins.get("0x6f0cabd8") == ("call", "0x6f0cb360")
      and any(m == "mov" and o == "dword ptr [esi + 0x14], 0" for a, (m, o) in pins.items()),
      "结构钉＝0x6f0caba5 call 0x6f0cae40（元素 dtor）／0x18 步长／×63/64 缩容公式（shl 6−sub−add−shr 6）／0x6f0cabd8 call 0x6f0cb360（半容量重配·[esi+8]>>1 门）／[esi+0x14]=0")
L3 = EXP["layer3"]
ok3 = True
for k, ex in L3.items():
    fl = body_facts(int(k, 16))
    fl.pop("seq")
    e8l = [z_hx(x) for x in sorted(IDX8.get(int(k, 16), []))]
    if not (fl["size"] == ex["size"] and fl["count"] == ex["count"] and fl["kind"] == ex["kind"] and fl["sha"] == ex["sha"] and e8l == ex["e8"]):
        ok3 = False
check("R2.layer3", ok3 and L3["0x6f0bcc40"]["e8"] == ["0x6f0a1f66", "0x6f0bc6b7"],
      "层三 callee 站级＝0x6f0bcc40 91B/37 jmp_tail_cc5（E8 恰 2 {0x6f0a1f66〔本刀体〕,0x6f0bc6b7}·零在档）／0x6f0cae40 54B/14 ret_cc10（元素 dtor·e0297 短引）／0x6f0cb360 198B/77 ret_cc10（重配·零在档）＝census 级登记不转录")

# ================= R3 档案分类登记 =================
emit("")
emit("  [R3] 查库登记（2909 文件·阳性对照 0x6fbede70 146／0x6f6ed970 28 全符）")
for line in EXP["archive"]:
    emit("  " + line)
# ================= 叙事与收尾 =================
emit("")
for line in EXP["narrative"]:
    emit("  " + line)
emit("")
emit("")
emit("TOTAL " + str(len(CHECKS)) + "  PASS " + str(sum(1 for _, ok in CHECKS if ok)) + "  FAIL "
     + str(sum(1 for _, ok in CHECKS if not ok)))
print(NL.join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED" + NL)
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print("summary written: " + path + " (" + str(len(payload)) + " bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF", hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
