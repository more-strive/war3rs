# -*- coding: utf-8 -*-
"""RENDER-SDBHOST7-EV 探针（render worldrender 线·R207 沿留①②③＝另批成段）：
① 三大体余段 SEQ＝c6540 [0x6f6c6622,0x6f6c6862)＋fe390 [0x6f6fe4d4,0x6f6fe6cb)＋014d0
[0x6f701544,0x6f701608)（c6540/fe390 沿留起点非指令边界＝重同步勘正候选）；② 零在档
callee own-body＝26 件清单中 0f771234 已被 e0278 R542 消费（引用即闭剔除）＝余 25 体转录；
③ 全局域余量＝五单例＋0x6fbedaa8 带＋CImVector 对＋0x6fbeda80 第六域＋0x6fbed44c profile
带＝写方 census＋COL→RTTI 业务名。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost7_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost7_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost7_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost7-ev.txt")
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


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    if expect is not None:
        check(f"{tag}.count", len(seq) == expect, f"{len(seq)} 条（期望 {expect}）")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def census(target):
    e8h, e9h, dwh = [], [], []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va0 + i + 5 + rel == target:
                    (e8h if op == 0xE8 else e9h).append(va0 + i)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dwh.append(va0 + i)
    return e8h, e9h, dwh


def true_end(start):
    end = start
    for x in md.disasm(rb(start, 0x4000), start):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            break
        end = x.address + x.size
    return end


def read_cstr(va, cap=96):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    if end == -1:
        end = o + cap
    return data[o:end]


def rd32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def col_name(vt):
    """vt−4 → COL（绝对 VA·sig 0）→ +12 TD → TD+8 名串（142 号配方机器走查）"""
    col = rd32(vt - 4)
    if col is None or rd32(col) != 0:
        return None
    td = rd32(col + 12)
    if td is None:
        return None
    return read_cstr(td + 8, 96)


def call_hosts(stations):
    """E8/E9 站（指令起点）cc 回扫宿主＝最后候选回溯线性可达"""
    out = []
    for st in stations:
        lo = st - 0x800
        b = rb(lo, 0x800)
        cands = [lo + i for i in range(2, len(b))
                 if b[i - 2] == 0xCC and b[i - 1] == 0xCC and b[i] != 0xCC and lo + i <= st]
        got = None
        for cand in reversed(cands):
            for x in md.disasm(rb(cand, st - cand + 16), cand):
                if x.mnemonic == "int3" or x.mnemonic == "(bad)":
                    break
                if x.address == st:
                    got = cand
                    break
            if got is not None:
                break
        out.append(got)
    return out


def dw_host(station):
    """dw 站（imm 场址非指令起点·152 号坑）＝候选体线性解码指令区间包含"""
    lo = station - 0xC00
    b = rb(lo, 0xC00)
    cands = [lo + i for i in range(2, len(b))
             if b[i - 2] == 0xCC and b[i - 1] == 0xCC and b[i] != 0xCC and lo + i <= station]
    for cand in reversed(cands):
        for x in md.disasm(rb(cand, station - cand + 16), cand):
            if x.mnemonic == "int3" or x.mnemonic == "(bad)":
                break
            if x.address <= station < x.address + x.size:
                return cand, x.address, x.mnemonic, x.op_str
    return None, None, None, None


def body_block(name, va, size, cnt, e8n, e9n, dwn, want, semantic):
    end = va + size
    emit("")
    emit(f"[{name}] FUN_{name[1:]} own-body [{va:#x},{end:#x}) {size}B＝{semantic}")
    seq = decode_win(va, end)
    check(f"{name}.extent", len(rb(va, size)) == size and len(seq) == cnt,
          f"{len(seq)} 条（期望 {cnt}）·{size}B")
    e8, e9, dw = census(va)
    check(f"{name}.census", (len(e8), len(e9), len(dw)) == (e8n, e9n, dwn),
          f"E8={len(e8)}{hl(e8)} E9={len(e9)}{hl(e9)} dw={len(dw)}{hl(dw)}")
    bad = pins(va, end, want)
    check(f"{name}.pins", not bad, "关键站钉值全符（%d 站）" % len(want))
    return seq


# ---------- R1/R2/R3 三大体余段 SEQ（R207 沿留①·另批成段） ----------
emit("[R1] FUN_6f6c6540 余段 [0x6f6c6622,0x6f6c6862)＝WEUStringList 条目装载环后段＋行推进＋尾板"
     "（R207 沿留①「0x6f6c6620」非指令边界＝0x6f6c661f 3B test-cmp 指令横跨＝重同步勘正候选·"
     "机器读数为准·历史节原文不回改）")
seq_r1 = dis_dump(0x6F6C6622, 0x6F6C6862, "R1", expect=149)
bad_r1 = pins(0x6F6C6622, 0x6F6C6862, {
    0x6F6C6622: ("test", "eax, eax"),
    0x6F6C662A: ("cmovg", "ecx, eax"),
    0x6F6C664B: ("jle", "0x6f6c681a"),
    0x6F6C668C: ("call", "0x6f6cae10"),
    0x6F6C66AD: ("call", "0x6f1205d4"),
    0x6F6C66BE: ("call", "0x6f6de8d0"),
    0x6F6C66D0: ("call", "0x6f120694"),
    0x6F6C66E0: ("call", "0x6f6d4dc0"),
    0x6F6C66ED: ("mov", "dword ptr [esi], edi"),
    0x6F6C6707: ("call", "0x6f1205ce"),
    0x6F6C671D: ("call", "0x6f120688"),
    0x6F6C672B: ("mov", "dword ptr [esi + 0x18], 0"),
    0x6F6C673B: ("call", "0x6f6de410"),
    0x6F6C6743: ("jne", "0x6f6c67d9"),
    0x6F6C6769: ("call", "0x6f6d02f0"),
    0x6F6C67A9: ("call", "0x6f7057e0"),
    0x6F6C67D2: ("call", "0x6f1205ce"),
    0x6F6C67EE: ("call", "0x6f6de580"),
    0x6F6C682C: ("add", "ecx, 0x418"),
    0x6F6C683E: ("jne", "0x6f6c65e0"),
    0x6F6C6857: ("call", "0x6f771125"),
    0x6F6C685F: ("ret", "4"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（22 站）＝0f6cae10 canonical＋0f6de8d0 名域查＋"
      "0f6d4dc0 桶节点＋stpl.h 0xad7/0xad8 键槽＋0f6de410 槽号＋0f6d02f0/0f7057e0 LE 键构造＋"
      "'.?AUWEUStringListEntry@@'@0x6fbb2c40 释放（0x6f6c67d2 站）＋0x418 行步长推进回前段"
      " 0x6f6c65e0＋尾板 ret 4＝c6540 拆段全 SEQ 闭＝前段（R207 65 条）＋余段 149 条＝214 条全形")

emit("")
emit("[R2] FUN_6f6fe390 余段 [0x6f6fe4d4,0x6f6fe6cb)＝视域比例算＋c9f0 双站＋行拷环＋重缩放站＋"
     "出参 realloc＋释放臂（R207 沿留①「0x6f6fe4d0」非指令边界＝0x6f6fe4ce 6B je 指令横跨＝"
     "重同步勘正候选·机器读数为准·历史节原文不回改）")
seq_r2 = dis_dump(0x6F6FE4D4, 0x6F6FE6CB, "R2", expect=165)
bad_r2 = pins(0x6F6FE4D4, 0x6F6FE6CB, {
    0x6F6FE4D4: ("movd", "xmm0, esi"),
    0x6F6FE4EE: ("movss", "xmm0, dword ptr [edx + 4]"),
    0x6F6FE518: ("mov", "ecx, 0x6fbeda70"),
    0x6F6FE553: ("call", "0x6f6fc9f0"),
    0x6F6FE584: ("mov", "ecx, dword ptr [0x6fbeda78]"),
    0x6F6FE5E5: ("mov", "ecx, 0x6fbeda60"),
    0x6F6FE5EB: ("call", "0x6f6fc9f0"),
    0x6F6FE60A: ("push", "dword ptr [0x6fbeda68]"),
    0x6F6FE613: ("call", "0x6f0d20d0"),
    0x6F6FE618: ("mov", "eax, dword ptr [0x6fbeda68]"),
    0x6F6FE644: ("push", "0x6fb7dfec"),
    0x6F6FE652: ("call", "0x6f12062e"),
    0x6F6FE6B2: ("call", "0x6f197ab0"),
    0x6F6FE6C8: ("ret", "0x1c"),
})
check("R2.pins", not bad_r2, "关键站钉值全符（14 站）＝edx 视域矩形比例算→宽×高 push→"
      "**call c9f0 首站 0x6f6fe553（ecx=0x6fbeda70 裁剪缓冲 SetCount）**→[0x6fbeda78] 行拷环→"
      "尺寸变门→**call c9f0 二站 0x6f6fe5eb（ecx=0x6fbeda60）**→**call d20d0 重缩放九参站 "
      "0x6f6fe613（源 [0x6fbeda68]）**→出参 Storm!405 realloc（'.?AVCImVector@NTempest@@'"
      "@0x6fb7dfec tag）→[ebp-0x34]≠0（70a180 注册表路）臂 **call 197ab0 释放 0x6f6fe6b2**"
      "＝fe390 拆段全 SEQ 闭＝前段（R207 97 条）＋余段 165 条＝262 条全形")

emit("")
emit("[R3] FUN_6f7014d0 余段 [0x6f701544,0x6f701608)＝逐像素三通道混合环尾＋行推进＋尾板"
     "（R207 沿留①起点边界干净成立）")
seq_r3 = dis_dump(0x6F701544, 0x6F701608, "R3", expect=59)
bad_r3 = pins(0x6F701544, 0x6F701608, {
    0x6F701544: ("movzx", "eax, byte ptr [esi + ecx + 1]"),
    0x6F701580: ("mov", "byte ptr [ecx], al"),
    0x6F7015D6: ("add", "ecx, 4"),
    0x6F7015DB: ("jl", "0x6f701544"),
    0x6F7015E1: ("mov", "ebx, dword ptr [ebp + 8]"),
    0x6F7015F9: ("jne", "0x6f701530"),
    0x6F701605: ("ret", "0x10"),
})
check("R3.pins", not bad_r3, "关键站钉值全符（7 站）＝xmm 三字节逐像素混合写回 {+1,+0,−1} 三站→"
      "ecx+=4 行内推进→行推进回前段 0x6f701530→ret 0x10＝014d0 拆段全 SEQ 闭＝前段（R207 36 条）"
      "＋余段 59 条＝95 条全形")

# ---------- R4..R8 零在档 callee own-body（R207 沿留②·26 件清单−0f771234 已消费＝25 件） ----------
emit("")
emit("[R4] FUN_6f6bfde0 own-body＝CSkinMetaDB ctor 薄壳＝'.?AVCSkinMetaDB@@'@vt 0x6fa526e0 "
     "（COL 0x6facb2dc→TD 0x6fbb3178 机器走查）＋ctor 参 ('UI\\\\SkinMetaData'@0x6fa533d8,"
     "'ID'@0x6f95956c)＝[0x6fbed4d0] 单例供给核（R207 C1 05450 getter join·caller E8 恰 1）")
body_block("R4", 0x6F6BFDE0, 28, 9, 1, 0, 0, {
    0x6F6BFDE6: ("push", "0x6fa533d8"),
    0x6F6BFDED: ("call", "0x6f6bfd30"),
    0x6F6BFDF2: ("mov", "dword ptr [esi], 0x6fa526e0"),
    0x6F6BFDFB: ("ret", ""),
}, "0f6bfd30 装载器转发（零在档 callee 新登记）＋vt 写＋ret；caller 0x6f7054a6∈05450")

emit("")
emit("[R5] FUN_6f6bfb60 own-body＝CMiscMetaDB ctor 薄壳＝'.?AVCMiscMetaDB@@'@vt 0x6fa52694 "
     "（COL 0x6facb28c→TD 0x6fbb315c 机器走查）＋ctor 参 ('Units\\\\MiscMetaData'@0x6fa533c4,"
     "'ID')＝[0x6fbed4cc] 单例供给核（R207 C1 049c0 getter join·caller E8 恰 1）")
body_block("R5", 0x6F6BFB60, 28, 9, 1, 0, 0, {
    0x6F6BFB66: ("push", "0x6fa533c4"),
    0x6F6BFB6D: ("call", "0x6f6bfd30"),
    0x6F6BFB72: ("mov", "dword ptr [esi], 0x6fa52694"),
    0x6F6BFB7B: ("ret", ""),
}, "同 R4 孪生形；caller 0x6f704a16∈049c0")

emit("")
emit("[R6] FUN_6f6c9dd0 own-body＝键存在布尔包装＝真查器 0f6cb5e0 转发（零在档 callee 新登记）"
     "＝R207 C5「0f6c9dd0 键查」体级化（caller E8 恰 7）")
body_block("R6", 0x6F6C9DD0, 28, 11, 7, 0, 0, {
    0x6F6C9DD9: ("call", "0x6f6cb5e0"),
    0x6F6C9DE0: ("cmp", "eax, -1"),
    0x6F6C9DE3: ("setne", "cl"),
    0x6F6C9DE9: ("ret", "8"),
}, "push {[ebp+0xc],[ebp+8]}→call 6cb5e0→eax==-1 门 setne→ret 8；callers {0x6f6961e4∈6f6961c0/"
   "0x6f6c8d95∈c8d40〔R207 extent 包含〕/0x6f6cd404+0x6f6cd416∈6f6cd2f0/0x6f6d010f∈6f6d0090/"
   "0x6f6d533f∈6f6d5300/0x6f6ddd94∈6f6ddd80}＝活面七站（零在档宿主新登记六体＋c8d40 既档 join）")

emit("")
emit("[R7] 桶链摘除原语四实例同构族＝FUN_6f6e6d10/FUN_6f6e6e00/FUN_6f73e7b0/FUN_6f73e850 "
     "67B/29×4＝桶环 [edi]＋count [edi+8] 逐桶链头摘除（[eax+4]≤0→not 尾编码反向链形＝R198 族谱"
     "同形）＋桶清零；R207 C6「0f6e6d10 双链清零」/C11「链表 init 三件」称谓精化＝四体字节恒等机器实证")
seq_fam = [decode_win(v, v + 0x43) for v in (0x6F6E6D10, 0x6F6E6E00, 0x6F73E7B0, 0x6F73E850)]
fam_bytes = [rb(v, 0x43) for v in (0x6F6E6D10, 0x6F6E6E00, 0x6F73E7B0, 0x6F73E850)]
check("R7.bytes_identical", fam_bytes[0] == fam_bytes[1] == fam_bytes[2] == fam_bytes[3],
      "四体 67B 原始字节恒等（机器读数）")
fam_shapes = [[(h, mn) for _, h, mn, _ in s] for s in seq_fam]
check("R7.count29x4", all(len(s) == 29 for s in seq_fam), "29 条×4（机器读）")
fam_ops = [[op for _, _, _, op in s] for s in seq_fam]
same_mn = all(fam_shapes[0][i][1] == f[i][1] for f in fam_shapes[1:] for i in range(29))
check("R7.mnemonic_identity", same_mn, "指令形状恒等（jcc/jmp 相对目标＝站址位移伪差·元组比对剔除）")
bad_r7 = pins(0x6F6E6D10, 0x6F6E6D53, {
    0x6F6E6D14: ("mov", "edx, dword ptr [edi + 8]"),
    0x6F6E6D19: ("jle", "0x6f6e6d50"),
    0x6F6E6D2C: ("not", "edx"),
    0x6F6E6D37: ("mov", "dword ptr [edx], esi"),
    0x6F6E6D41: ("mov", "dword ptr [eax], 0"),
    0x6F6E6D4E: ("jmp", "0x6f6e6d14"),
    0x6F6E6D52: ("ret", ""),
})
check("R7.pins", not bad_r7, "关键站钉值全符（7 站）＝test edx→链头 [eax]→[eax+4]>0 正向 else "
      "not 反向→[edx]=esi 链摘→桶 {+0,+4} 双清零→jmp 回环＝桶链整体摘除原语（非「init」——"
      "机器读语义精化注记）")
FAM_HOSTS = {
    "R7a": [0x6F6BEDA0, 0x6F6C0FB0, 0x6F6C16D0, 0x6F6C21F0, 0x6F6C28F0, 0x6F6C3C10,
            0x6F6C7480, 0x6F6D2540, 0x6F6D3CD0, None, None, None, 0x6F6E3D60],
    "R7b": [0x6F6BEF20, 0x6F6C1070, 0x6F6C1850, 0x6F6C21F0, 0x6F6C29B0, 0x6F6C3C10,
            0x6F6C7510, 0x6F6D2BD0, 0x6F6D3DF0, None, None, None, 0x6F6E4060],
    "R7c": [0x6F70B850, 0x6F70E3E0, 0x6F70EB60, None, 0x6F70F960, 0x6F711170,
            0x6F71B520, 0x6F728480, 0x6F72B5B0, None, None, None, 0x6F73BE10],
    "R7d": [0x6F70B950, 0x6F70E460, 0x6F70EC60, None, 0x6F70F9E0, 0x6F711170,
            0x6F71B580, 0x6F7288E0, 0x6F72B670, None, None, None, 0x6F73C010],
}
for tag, v in [("R7a", 0x6F6E6D10), ("R7b", 0x6F6E6E00), ("R7c", 0x6F73E7B0), ("R7d", 0x6F73E850)]:
    e8, e9, dw = census(v)
    hosts = call_hosts(e8)
    if tag == "R7d":
        check(f"{tag}.census", len(e8) == 13 and len(e9) == 0 and
              dw == [0x6F8D2A87, 0x6F912A87],
              f"E8=13 E9=0 dw={hl(dw)}＝**push imm32 地址引用站双站（ctx `68 50 e8 73 6f` 机器读"
              "＝imm32 通道站·非调用）＝宿主域 6f8d2a80/6f912a80 新登记沿留**")
    else:
        check(f"{tag}.census", len(e8) == 13 and len(e9) == 0 and len(dw) == 0,
              f"E8=13 E9=0 dw=0")
    check(f"{tag}.hosts", hosts == FAM_HOSTS[tag],
          "hosts=" + " ".join(hex(h) if h else "UNRES" for h in hosts))
emit("  R7 caller 归属注记＝R7a 站 0x6f6d4147∈FUN_6f6d4130〔R207 C6 join·cc 回扫 UNRES 由既档"
     " extent 包含补钉〕；R7b 站 0x6f6bef74∈FUN_6f6bef20〔R207 C11 join〕；R7c 站 0x6f70b8a4∈"
     "FUN_6f70b850〔R207 C11 join〕；R7d 站 0x6f70b9a4∈FUN_6f70b950〔R207 C11 join〕＝四实例"
     "宿主面机器对合；UNRES 四站/体＝宿主域零在档沿留（cc 回扫多候选回溯仍未达＝域内共享 cookie 形）")

emit("")
emit("[R8] FUN_6f0d0af0 own-body＝4×4 单位矩阵初值化原语＝**R207 C12「0f0d0af0 链表 init」称谓"
     "勘正候选＝非链表 init（机器读数为准·0x3f800000 四对角机器钉）**（caller E8 恰 29＝广域活）")
body_block("R8", 0x6F0D0AF0, 114, 18, 29, 0, 0, {
    0x6F0D0AF0: ("mov", "dword ptr [ecx], 0x3f800000"),
    0x6F0D0B14: ("mov", "dword ptr [ecx + 0x14], 0x3f800000"),
    0x6F0D0B37: ("mov", "dword ptr [ecx + 0x28], 0x3f800000"),
    0x6F0D0B5A: ("mov", "dword ptr [ecx + 0x3c], 0x3f800000"),
    0x6F0D0B61: ("ret", ""),
}, "18 连 store＝{+0,+0x14,+0x28,+0x3c}=1.0f 余零＝4×4 identity；callers 29 站 25 体"
   "（{0x6f70de7f∈0de50〔R207 C12 join〕/0x6f73e141∈73e110}＋0d/0e/13/18/19/34-3a/87 域"
   "广域·0x6f37b00e 宿主未归属）＝单位矩阵供给核广域活面")

emit("")
emit("[R9] FUN_6f755610 own-body＝三桶初始表惰建器＝[esi+0x24]=3 桶数＋[esi+0x14] 分配器 "
     "0f75c320（零在档 callee 新登记）＋桶环 stride 0xc 桶头空链自指 init（tag=4·[esi+4]=self·"
     "[esi+8]=not(eax) 反向尾编码）＝R207 C9「0f755610 惰建」体级化（caller E8 恰 1 站 0x6f755bae"
     "∈755ba0〔R207 C9 join〕）")
body_block("R9", 0x6F755610, 85, 36, 1, 0, 0, {
    0x6F755621: ("mov", "dword ptr [esi + 0x24], 3"),
    0x6F755628: ("call", "0x6f75c320"),
    0x6F755636: ("cmp", "dword ptr [esi], 4"),
    0x6F75563D: ("call", "0x6f75d630"),
    0x6F755645: ("mov", "dword ptr [esi], 4"),
    0x6F75564B: ("mov", "dword ptr [eax], eax"),
    0x6F75564D: ("not", "eax"),
    0x6F75564F: ("mov", "dword ptr [esi + 8], eax"),
    0x6F755656: ("add", "ebx, 0xc"),
    0x6F755664: ("ret", ""),
}, "0f75d630 桶头构造器（零在档 callee 新登记）＝0x6fbedf94 域 4eb70 供给核惰建臂")

emit("")
emit("[R10] FUN_6f757bc0 own-body＝桶深巡检＋渐进 rehash 触发器＝[edx+0x24] 桶数 ≥0x1fff 退 0 "
     "＋[edx+0x10] 延迟计数 −3 门＋桶链深巡 [esi+8]→>0xd（13）→2n+2 扩容 call 0f754de0（零在档 "
     "callee 新登记）＝R207 C9「0f757bc0 掩码规整」语义体级精化＝**渐进式 rehash 触发器家族既档"
     "（R143-R154 NameHash 四实例）同形新实例候选**（caller E8 恰 1 站 0x6f755bbe∈755ba0）")
body_block("R10", 0x6F757BC0, 137, 53, 1, 0, 0, {
    0x6F757BC9: ("cmp", "edi, 0x1fff"),
    0x6F757BDE: ("jbe", "0x6f757be8"),
    0x6F757BFC: ("mov", "ecx, dword ptr [esi + 8]"),
    0x6F757C06: ("cmp", "dword ptr [edx + 0x10], 0xd"),
    0x6F757C28: ("lea", "eax, [edi*2 + 2]"),
    0x6F757C39: ("call", "0x6f754de0"),
    0x6F757C3F: ("mov", "eax, 1"),
    0x6F757C46: ("ret", "4"),
}, "桶深 13 阈值→rehash 扩容返 1；未超→延迟计数恢复返 0")

emit("")
emit("[R11] FUN_6f1a6fa0 own-body＝NTempest::CMemBlock 基 ctor 薄壳＝'.?AVCMemBlock@NTempest@@'"
     "@vt 0x6f964df8（COL 0x6fa74f9c→TD 0x6fb7a518 机器走查）＝[esi]=vt＋[esi+4]=0＋尾传 4 参 "
     "0f1a7240（零在档 callee 新登记·ret 0x10）＝R207 C10「0f1a6fa0 基 ctor」RTTI 名级闭合"
     "（caller E8 恰 65＝广域活基类原语）")
body_block("R11", 0x6F1A6FA0, 43, 15, 65, 0, 0, {
    0x6F1A6FAF: ("mov", "dword ptr [esi], 0x6f964df8"),
    0x6F1A6FB8: ("mov", "dword ptr [esi + 4], 0"),
    0x6F1A6FBF: ("call", "0x6f1a7240"),
    0x6F1A6FC8: ("ret", "0x10"),
}, "65 站 59 体宿主（7 站 UNRES）＝{0f02c×3/0f03b/0f042×2/0f0cb×2/0f0f2×2/0f0f3×5/0f0f8×6/"
   "0f0fb×9/0f102×3/0f103×3/0f19c×2/0f1a7×2/0f2a4×2/0f35e×8/0f371×2/0f876×2/0f88b}＋"
   "**0x6f70a791/0x6f70a7e9∈FUN_6f70a760〔R207 C10 join〕**＝CMemBlock 广域供给核")

emit("")
emit("[R12] FUN_6f721280 own-body＝分块遍历器 A＝[esi+0x100] 块数×[esi+0x104] 基址 stride 0x94 "
     "逐块 call 0f7216e0＝e0298「分块×FUN_6f7216e0」既档语义体级化（caller E8 恰 1 站 0x6f732845"
     "∈7326e0 分派块〔R26 勘正后宿主形〕）")
body_block("R12", 0x6F721280, 52, 21, 1, 0, 0, {
    0x6F721286: ("cmp", "dword ptr [esi + 0x100], edi"),
    0x6F72129C: ("call", "0x6f7216e0"),
    0x6F7212A2: ("add", "ebx, 0x94"),
    0x6F7212B3: ("ret", ""),
}, "stride 0x94 机器钉")

emit("")
emit("[R13] FUN_6f721240 own-body＝分块遍历器 B＝R12 孪生形 callee 换 0f7213c0＝e0298「0x94 分块"
     "×FUN_6f7213c0」既档语义体级化（caller E8 恰 1 站 0x6f732868∈7326e0）")
body_block("R13", 0x6F721240, 52, 21, 1, 0, 0, {
    0x6F721246: ("cmp", "dword ptr [esi + 0x100], edi"),
    0x6F72125C: ("call", "0x6f7213c0"),
    0x6F721262: ("add", "ebx, 0x94"),
    0x6F721273: ("ret", ""),
}, "与 R12 差唯 call 目标＝52B 孪生对")

emit("")
emit("[R14] FUN_6f721700 own-body＝三缓冲拆卸器＝{+0x174/78/7c tag '.I'@0x6fb7b868}＋{+0x184/88/8c "
     "tag '.?AUDoodadPathing@@'@0x6fbb3afc}＋{+0x1a4/a8/ac tag '.E'@0x6fb7a8b4} 三组各 Storm!403 "
     "释放＋三 dword 清零＝R207 C15「WE 旗门 0f721700」体级化（门在 caller 32820 块·e0298 "
     "DAT_6fbed448==0 join）（caller E8 恰 2 {0x6f7211f3∈FUN_6f721020 新登记/0x6f732855∈7326e0}）")
body_block("R14", 0x6F721700, 170, 37, 2, 0, 0, {
    0x6F721711: ("push", "0x6fb7b868"),
    0x6F721717: ("call", "0x6f1205ce"),
    0x6F721748: ("push", "0x6fbb3afc"),
    0x6F72174E: ("call", "0x6f1205ce"),
    0x6F72177F: ("push", "0x6fb7a8b4"),
    0x6F721785: ("call", "0x6f1205ce"),
    0x6F7217A9: ("ret", ""),
}, "DoodadPathing 中缓冲＝路径显示域面（e0298「路径显示开关头号候选」join 体级化）")

emit("")
emit("[R15] FUN_6f73d8b0 own-body＝世界边界雾旗 setter＝[ecx+0x21e0]==arg 门→写→call 0f73ede0 "
     "全块标脏（e0300 既档 join·零在档 callee 沿留）＝e0259/e0323「写世界边界雾标志 +0x21e0」"
     "既档语义体级化（caller E8 恰 3 {0x6f732888∈7326e0/0x6f76db18∈FUN_6f76db10〔e0259 join〕/"
     "0x6f770468∈FUN_6f770450 新登记}）")
body_block("R15", 0x6F73D8B0, 29, 9, 3, 0, 0, {
    0x6F73D8B6: ("cmp", "dword ptr [ecx + 0x21e0], eax"),
    0x6F73D8BE: ("mov", "dword ptr [ecx + 0x21e0], eax"),
    0x6F73D8C4: ("call", "0x6f73ede0"),
    0x6F73D8CA: ("ret", "4"),
}, "值变才写＋全块标脏＝脏位链闭环")

emit("")
emit("[R16] FUN_6f745ac0 own-body＝显示模式批量应用器＝[edi+0x44]==arg 短路门→写→[edi+0x38] 计数"
     "×[edi+0x3c] 表 stride 0x2c 逐条 [entry+0x28]!=0 门 call 0f746fd0(idx,mode)＝e0298「显示模式 "
     "setter this+0x44 写+this+0x38 计数×0x2c 步逐条 FUN_6f746fd0」既档语义体级化＋E-0313 总开关 "
     "join（caller E8 恰 1 站 0x6f728051∈FUN_6f727fd0 新登记＋E9 恰 1 站 0x6f7328b4∈7326e0 尾跳臂"
     "〔R207 C15 0x1000 臂 join〕）")
body_block("R16", 0x6F745AC0, 70, 32, 1, 1, 0, {
    0x6F745AC9: ("cmp", "dword ptr [edi + 0x44], eax"),
    0x6F745ACF: ("mov", "dword ptr [edi + 0x44], eax"),
    0x6F745AE4: ("cmp", "dword ptr [eax + ebx + 0x28], 0"),
    0x6F745AF1: ("call", "0x6f746fd0"),
    0x6F745AF7: ("add", "ebx, 0x2c"),
    0x6F745B03: ("ret", "4"),
}, "0x2c 步长＋[+0x28] 激活门机器钉")

emit("")
emit("[R17] FUN_6f70a180 own-body＝图像装载缓存域查＋登记器（注册表路）＝0f197830 前置（零在档 "
     "callee 新登记）→**[0x6fbeda80] 名域查 call 0f6f30c0（零在档 callee 新登记）**→miss→call "
     "0f197890 文件路薄壳→0f120694 串复制→call 0f6efab0 条目登记（零在档 callee 新登记）→条目 "
     "{+0 键,+0x14 键串 stpl.h 0xad7/0xad8 形,+0x18 缓冲,+0x1c/20/24 宽高三元}＝**0x6fbeda80 "
     "第六域（R207 沿留③五单例清单外新发现）业务名＝图像装载缓存名域**（caller E8 恰 4 "
     "{6f6e9510/6f6ecf00/6f6fe390〔R207 C16 join〕/6f6fe930〔R206 新登记宿主〕}）")
body_block("R17", 0x6F70A180, 222, 83, 4, 0, 0, {
    0x6F70A18E: ("call", "0x6f197830"),
    0x6F70A195: ("mov", "ecx, 0x6fbeda80"),
    0x6F70A19E: ("call", "0x6f6f30c0"),
    0x6F70A1B9: ("call", "0x6f197890"),
    0x6F70A1C1: ("call", "0x6f120694"),
    0x6F70A1D2: ("call", "0x6f6efab0"),
    0x6F70A20E: ("mov", "dword ptr [edi + 0x18], ebx"),
    0x6F70A25B: ("ret", "8"),
}, "命中臂取缓存 {+0x18,+0x1c,+0x20,+0x24} 直出＝宽高三元出参 {edx,[ebp+8],[ebp+0xc]}")

emit("")
emit("[R18] FUN_6f197890 own-body＝文件路装载薄壳＝vt [eax+8] 槽 2 虚调→call 0f1978c0（e0333 "
     "既档 join·像素缓冲生成）＝R207 C16「0f197890 文件路」体级化（caller E8 恰 5 "
     "{6f6e9510/6f6ecf00/6f6fe390〔join〕/6f6fe930/**0x6f70a1b9∈R17**}）")
body_block("R18", 0x6F197890, 38, 17, 5, 0, 0, {
    0x6F1978A5: ("call", "dword ptr [eax + 8]"),
    0x6F1978AC: ("call", "0x6f1978c0"),
    0x6F1978B3: ("ret", "0xc"),
}, "虚调槽 2→1978c0 二段链机器钉")

emit("")
emit("[R19] FUN_6f197ab0 own-body＝像素缓冲释放器＝test ecx 空 spy→Storm!403 释放（line 0x3c5=965·"
     "源 'Texture.cpp'@0x6f964b60 机器读）＝e0333「由 FUN_6f197ab0 释放」既档语义体级化＋R2 释放臂 "
     "join（caller E8 恰 14 {0x6f3913b0×6 站/0x6f3984f0/0f6eadc0/0f6eb6d0/0f6ecf00/0f6ed8b0/"
   "UNRES(0x6f6ef8a4∈FUN_6f6ef870 域)/6f6fe390〔R2 join〕/6f6fe930}）")
body_block("R19", 0x6F197AB0, 23, 8, 14, 0, 0, {
    0x6F197AB6: ("push", "0x3c5"),
    0x6F197ABB: ("push", "0x6f964b60"),
    0x6F197AC1: ("call", "0x6f1205ce"),
    0x6F197AC6: ("ret", ""),
}, "Texture.cpp:965 机器读＝源码级标签首例族（R187 'delete' 族同形）")

emit("")
emit("[R20] FUN_6f6fc9f0 own-body＝粒度对齐 SetCount＝**R207 C16「0f6fc9f0 gcd」称谓勘正候选＝"
     "非 gcd（机器读数为准·历史节原文不回改）**＝esi>[edi+4] count 门→esi>[edi] cap 门→"
     "[edi+0xc] 粒度零取 call 0f6ebd30（零在档 callee 新登记）→div ebx 上取整→push→call 0f6f3510 "
     "扩容（零在档 callee 新登记）→新槽 dword 清零环→[edi+4]=esi（caller E8 恰 3 {0x6f6fe553/"
   "0x6f6fe5eb 双站∈fe390〔R2 join〕/0x6f707987∈FUN_6f7078b0 新登记}）")
body_block("R20", 0x6F6FC9F0, 99, 46, 3, 0, 0, {
    0x6F6FC9FA: ("cmp", "esi, dword ptr [edi + 4]"),
    0x6F6FC9FF: ("cmp", "esi, dword ptr [edi]"),
    0x6F6FCA0C: ("call", "0x6f6ebd30"),
    0x6F6FCA17: ("div", "ebx"),
    0x6F6FCA28: ("call", "0x6f6f3510"),
    0x6F6FCA3F: ("mov", "dword ptr [eax], 0"),
    0x6F6FCA4A: ("mov", "dword ptr [edi + 4], esi"),
    0x6F6FCA50: ("ret", "4"),
}, "{+0 cap,+4 count,+8 data,+0xc 粒度} 布局机器钉＝CImVector 对 SetCount 原语"
   "（0x6fbeda60/70 两实例·见 R27）")

emit("")
emit("[R21] FUN_6f0d20d0 own-body＝重缩放分派薄壳＝edx==0∧[ebp+0x24]==0 门→0f0d0960 直拷臂／"
     "else→0f0d08d0 真重缩放臂（push {0,0}+7 参重排·两 callee 零在档新登记·ret 0x20 八栈参）＝"
     "R207 C16「0f0d20d0 重缩放〔既档〕」体级化（caller E8 恰 6 {0f6edc20/0f6edd30/0f6ede80 "
     "像装域三体/0x6f6fe613∈fe390〔R2 join〕/0f7078b0/0f7082b0}）")
body_block("R21", 0x6F0D20D0, 78, 30, 6, 0, 0, {
    0x6F0D20D3: ("test", "edx, edx"),
    0x6F0D20F3: ("call", "0x6f0d0960"),
    0x6F0D2115: ("call", "0x6f0d08d0"),
    0x6F0D211B: ("ret", "0x20"),
}, "二路分派机器钉")

emit("")
emit("[R22] FUN_6f0d6dd0 own-body＝2 的幂上取整粒度器＝[ebp+8]≥0x40 短路（[ecx+0xc]=0x40 写回＋"
     "返 0x40）→x&(x-1) 迭代归约 pow2→<1 钳 1（cmovb）＝R207 C17「0f0d6dd0 粒度」体级化"
     "（caller E8 恰 4 {0f0d65e0/0f0da870/0f0df7e0/**0x6f0e05ec∈FUN_6f0e05d0〔R207 C17 join〕**}）")
body_block("R22", 0x6F0D6DD0, 57, 21, 4, 0, 0, {
    0x6F0D6DD6: ("cmp", "eax, 0x40"),
    0x6F0D6DDE: ("and", "ecx, eax"),
    0x6F0D6DF9: ("mov", "dword ptr [ecx + 0xc], 0x40"),
    0x6F0D6DF2: ("cmovb", "eax, ecx"),
    0x6F0D6E06: ("ret", "4"),
}, "cap 0x40 机器钉")

emit("")
emit("[R23] FUN_6f0deae0 own-body＝CImVector 数组容量 grow＝[ebx]=n＋esi=n*4→旧 [ebx+8] 保存→"
     "Storm!405(0x6f12062e) realloc（**'.?AVCImVector@NTempest@@'@0x6fb7dfec tag 机器读＝R206"
     "「CImVector 清零器」既档名 RTTI 级坐实**）→零退 Storm! 分配 0f120628→旧拷 min(n,[ebx+4]) "
     "环→Storm!403 释放旧＝R207 C17「0f0deae0 grow」体级化（caller E8 恰 13 {0f0d65e0/0f0da870×3/"
   "0f0df7e0/**0x6f0e0608∈FUN_6f0e05d0〔R207 C17 join〕**/0f0f1cf0/0f1f4470/0f1f4620/0f37f8f0×3/"
   "0f718a70}＋E9 恰 1 站 0x6f0df931∈FUN_6f6f920 新登记）")
body_block("R23", 0x6F0DEAE0, 129, 52, 13, 1, 0, {
    0x6F0DEAF6: ("push", "0x6fb7dfec"),
    0x6F0DEB02: ("call", "0x6f12062e"),
    0x6F0DEB17: ("call", "0x6f120628"),
    0x6F0DEB55: ("call", "0x6f1205ce"),
    0x6F0DEB5E: ("ret", "4"),
}, "fail 分配→旧拷→旧释放三段机器钉")

emit("")
emit("[R24] FUN_6f6f0640 own-body＝图像名解析器（.tga/.blp 双后缀试）＝安全串拷 0x110 缓冲"
     "（0x7fffffff cap·0f120634/0f1206e2）→尾向扫 '.'(0x2e) 截断/'\\\\'(0x5c) 停→后缀双试环 "
     "esi 0x6fa53854→0x6fa5385e 步 5（'.tga'@0x6fa53854/'.blp'@0x6fa53859 机器读）→call 0f6f0260 "
     "双格式装载器（E-0046 既档 join·PDB 锚 WorldEdit/TextureUtilities.cpp:0x2b3）＝R207 C18 "
     "「0f6f0640 解析」体级化（caller E8 恰 12 {0x6f200bae∈FUN_6f200b00〔e0250 join〕/0f335e90/"
   "0f6e90d0/0f6edc20/0f6edd30/0f6ede80/0f707b40/0f7082b0/**0x6f70853a∈FUN_6f7084d0〔R207 C18 "
   "join〕**/0f72ef80/0f72f200/0f7554f0}）")
body_block("R24", 0x6F6F0640, 230, 74, 12, 0, 0, {
    0x6F6F0677: ("call", "0x6f120634"),
    0x6F6F0683: ("call", "0x6f1206e2"),
    0x6F6F0697: ("cmp", "cl, 0x2e"),
    0x6F6F069C: ("cmp", "cl, 0x5c"),
    0x6F6F06C0: ("mov", "esi, 0x6fa53854"),
    0x6F6F06E7: ("call", "0x6f6f0260"),
    0x6F6F06F3: ("cmp", "esi, 0x6fa5385e"),
    0x6F6F070B: ("ret", "8"),
}, "后缀双试 0x5 步长机器钉＝E-0046「Ordinal_501/506 拼 .tga/.blp 后缀逐一尝试」体级闭环")

emit("")
emit("[R25] FUN_6f704e90 own-body＝rand(0,255) 固定参 thunk＝mov edx,0xff＋xor ecx,ecx＋jmp "
     "0x6f704ee0＝e0134「18 条随机原语」既档体固定参入口＝R207 C18「0f704e90 rand×3 色填充」"
     "体级化＋R207 C21 census 站 0x6f704e97 语义坐实（caller E8 恰 6 {0x6f6ede08/14/20 三连发∈"
   "FUN_6f6edd30/**0x6f70857a/85/90 三连发∈FUN_6f7084d0〔R207 C18 rand×3 join〕**}）")
body_block("R25", 0x6F704E90, 12, 3, 6, 0, 0, {
    0x6F704E90: ("mov", "edx, 0xff"),
    0x6F704E95: ("xor", "ecx, ecx"),
    0x6F704E97: ("jmp", "0x6f704ee0"),
}, "thunk 12B＝尾跳进既档 18 条原语体（lo=0/hi=0xff 固定参机器钉）")

# ---------- R26 32820 宿主面勘正（R207 C15 沿守·勘正候选） ----------
emit("")
emit("[R26] FUN_6f732820 宿主面勘正块＝R207 C15「0f732820 own-body 153B/50」实为 FUN_6f7326e0 "
     "体内无缝分派块（机器读数为准·历史节原文不回改·R207 extent 读数沿守）")
pre = rb(0x6F73281C, 4)
check("R26.pre_bytes", pre.hex() == "75f25ec3",
      f"0x6f73281c 前四字节 {pre.hex()}＝jne/push esi/pop esi/ret 活代码尾＝非 cc 垫＝无缝中体形态")
te7 = true_end(0x6F7326E0)
seq7 = decode_win(0x6F7326E0, te7)
check("R26.host_body", te7 == 0x6F7328B9 and len(seq7) == 165,
      f"FUN_6f7326e0 own-body [0x6f7326e0,{te7:#x}) {te7-0x6F7326E0}B/{len(seq7)} 条＝"
      "32820 块 [0x6f732820,0x6f7328b9) 为其体内尾段（两界同尾）＋尾 jmp 0x6f745ac0"
      "〔R207 C15 尾跳臂 join〕")
e8h7, e9h7, dwh7 = census(0x6F7326E0)
check("R26.host_census", (len(e8h7), len(e9h7), len(dwh7)) == (2, 0, 0),
      f"E8={hl(e8h7)} E9={hl(e9h7)} dw={hl(dwh7)}＝FUN_6f7326e0 own-body 零在档新登记沿留"
      "（宿主域双入口）")
h_328 = call_hosts([0x6F732845, 0x6F732855, 0x6F732868, 0x6F732888, 0x6F7328B4])
check("R26.stations_host", h_328 == [0x6F7326E0] * 5,
      "32820 五 callee 站 {721280/721700/721240/73d8b0/745ac0 尾跳} 宿主全＝FUN_6f7326e0"
      "（R12-R16 caller join 同源）＝**分派块宿主机器对合**")

# ---------- R27 caller 宿主表（② 面余件·多候选回溯算法机器读） ----------
emit("")
emit("[R27] ② 面余件 caller 宿主表（call_hosts 多候选回溯·UNRES＝宿主域零在档沿留）")
HOST_TABLE = {
    "R6.c9dd0": ([0x6F6961E4, 0x6F6C8D95, 0x6F6CD404, 0x6F6CD416, 0x6F6D010F, 0x6F6D533F,
                  0x6F6DDD94],
                 [0x6F6961C0, None, 0x6F6CD2F0, 0x6F6CD2F0, 0x6F6D0090, 0x6F6D5300, 0x6F6DDD80]),
    "R8.0d0af0": ([0x6F0D2160, 0x6F0D46E0, 0x6F0D6999, 0x6F0DEEE0, 0x6F0DEF1F, 0x6F0DF43F,
                   0x6F0E3A40, 0x6F0E3FDB, 0x6F139869, 0x6F18FDE7, 0x6F190083, 0x6F190222,
                   0x6F34778B, 0x6F358FBA, 0x6F368543, 0x6F373A44, 0x6F3788C2, 0x6F3788FB,
                   0x6F37B00E, 0x6F39B3D0, 0x6F3A31B5, 0x6F3A3312, 0x6F3ACD3E, 0x6F3ACDAC,
                   0x6F70DE7F, 0x6F73E141, 0x6F876521, 0x6F8765BF, 0x6F87CEC3],
                  [0x6F0D2120, 0x6F0D46B0, 0x6F0D6990, 0x6F0DEE80, 0x6F0DEE80, 0x6F0DF3F0,
                   0x6F0E3A10, 0x6F0E3EE0, 0x6F139860, 0x6F18FB70, 0x6F190000, 0x6F190210,
                   0x6F3474E0, 0x6F358F90, 0x6F368480, 0x6F3739E0, 0x6F378850, 0x6F378850,
                   0x6F37A900, None, 0x6F3A3120, 0x6F3A3120, 0x6F3ACCF0, 0x6F3ACCF0,
                   0x6F70DE50, 0x6F73E110, 0x6F8764C0, 0x6F876550, 0x6F87CE90]),
    "R11.1a6fa0": ([0x6F02C461, 0x6F02C4C1, 0x6F02C521, 0x6F02C639, 0x6F02C679, 0x6F02C6B9,
                    0x6F039AC1, 0x6F039B89, 0x6F03B2B1, 0x6F03B309, 0x6F0421B1, 0x6F042209,
                    0x6F0CB531, 0x6F0CB589, 0x6F0F2060, 0x6F0F20BC, 0x6F0F3AB1, 0x6F0F3B10,
                    0x6F0F3B70, 0x6F0F3BC9, 0x6F0F3C0C, 0x6F0F3C4C, 0x6F0F8761, 0x6F0F87C1,
                    0x6F0F8821, 0x6F0F8879, 0x6F0F88B9, 0x6F0F88F9, 0x6F0FB8F1, 0x6F0FB94B,
                    0x6F0FB9B1, 0x6F0FBA10, 0x6F0FBA6B, 0x6F0FBAE9, 0x6F0FBB27, 0x6F0FBB69,
                    0x6F0FBBAC, 0x6F0FBBE7, 0x6F102831, 0x6F102891, 0x6F1028F1, 0x6F103099,
                    0x6F1030D9, 0x6F103119, 0x6F19C931, 0x6F19C989, 0x6F1A7A1D, 0x6F1A7A79,
                    0x6F2A4D81, 0x6F2A4E39, 0x6F35E481, 0x6F35E4E0, 0x6F35E540, 0x6F35E5A0,
                    0x6F35E5F9, 0x6F35E63C, 0x6F35E67C, 0x6F35E6BC, 0x6F3715B1, 0x6F371609,
                    0x6F70A791, 0x6F70A7E9, 0x6F8762F1, 0x6F876349, 0x6F88B554],
                   [0x6F02C430, 0x6F02C490, 0x6F02C4F0, 0x6F02C610, 0x6F02C650, 0x6F02C690,
                    None, None, None, 0x6F03B2E0, 0x6F042180, 0x6F0421E0, 0x6F0CB500,
                    0x6F0CB560, 0x6F0F2030, 0x6F0F2090, 0x6F0F3A80, 0x6F0F3AE0, 0x6F0F3B40,
                    0x6F0F3BA0, 0x6F0F3BE0, None, 0x6F0F8730, 0x6F0F8790, 0x6F0F87F0,
                    0x6F0F8850, 0x6F0F8890, 0x6F0F88D0, 0x6F0FB8C0, 0x6F0FB920, 0x6F0FB980,
                    0x6F0FB9E0, 0x6F0FBA40, 0x6F0FBAC0, 0x6F0FBB00, 0x6F0FBB40, 0x6F0FBB80,
                    None, 0x6F102800, 0x6F102860, 0x6F1028C0, 0x6F103070, 0x6F1030B0,
                    0x6F1030F0, 0x6F19C900, 0x6F19C960, 0x6F1A79F0, 0x6F1A7A50, 0x6F2A4D50,
                    0x6F2A4E10, 0x6F35E450, 0x6F35E4B0, 0x6F35E510, 0x6F35E570, 0x6F35E5D0,
                    0x6F35E610, None, None, 0x6F371580, 0x6F3715E0, 0x6F70A760, 0x6F70A7C0,
                    0x6F8762C0, 0x6F876320, 0x6F88B520]),
    "R17.70a180": ([0x6F6E9539, 0x6F6ECF50, 0x6F6FE3DE, 0x6F6FE982],
                   [0x6F6E9510, 0x6F6ECF00, 0x6F6FE390, 0x6F6FE930]),
    "R18.197890": ([0x6F6E955E, 0x6F6ECF6D, 0x6F6FE3F9, 0x6F6FE997, 0x6F70A1B9],
                   [0x6F6E9510, 0x6F6ECF00, 0x6F6FE390, 0x6F6FE930, 0x6F70A180]),
    "R19.197ab0": ([0x6F3913C3, 0x6F3913DC, 0x6F3913F5, 0x6F39140E, 0x6F391427, 0x6F391440,
                    0x6F3984FD, 0x6F6EADF7, 0x6F6EB707, 0x6F6ED0B7, 0x6F6ED8F8, 0x6F6EF8A4,
                    0x6F6FE6B2, 0x6F6FE9BA],
                   [0x6F3913B0, 0x6F3913B0, 0x6F3913B0, 0x6F3913B0, 0x6F3913B0, 0x6F3913B0,
                    0x6F3984F0, 0x6F6EADC0, 0x6F6EB6D0, 0x6F6ECF00, 0x6F6ED8B0, None,
                    0x6F6FE390, 0x6F6FE930]),
    "R20.c9f0": ([0x6F6FE553, 0x6F6FE5EB, 0x6F707987],
                 [0x6F6FE390, 0x6F6FE390, 0x6F7078B0]),
    "R21.d20d0": ([0x6F6EDCDD, 0x6F6EDDEE, 0x6F6EDF5D, 0x6F6FE613, 0x6F7079B2, 0x6F7083F2],
                  [0x6F6EDC20, 0x6F6EDD30, 0x6F6EDE80, 0x6F6FE390, 0x6F7078B0, 0x6F7082B0]),
    "R22.d6dd0": ([0x6F0D65FE, 0x6F0DA90A, 0x6F0DF801, 0x6F0E05EC],
                  [0x6F0D65E0, 0x6F0DA870, 0x6F0DF7E0, 0x6F0E05D0]),
    "R23.eae0": ([0x6F0D6616, 0x6F0DA92C, 0x6F0DAAEB, 0x6F0DACA9, 0x6F0DF819, 0x6F0E0608,
                  0x6F0F1D33, 0x6F1F44E7, 0x6F1F4677, 0x6F37FAC5, 0x6F37FAF9, 0x6F37FB2D,
                  0x6F718C2B],
                 [0x6F0D65E0, 0x6F0DA870, 0x6F0DA870, 0x6F0DA870, 0x6F0DF7E0, 0x6F0E05D0,
                  0x6F0F1CF0, 0x6F1F4470, 0x6F1F4620, 0x6F37F8F0, 0x6F37F8F0, 0x6F37F8F0,
                  0x6F718A70]),
    "R24.f0640": ([0x6F200BAE, 0x6F3360B2, 0x6F6E9266, 0x6F6EDCA6, 0x6F6EDDB7, 0x6F6EDF14,
                   0x6F707BA4, 0x6F70838A, 0x6F70853A, 0x6F72EFE2, 0x6F72F277, 0x6F755556],
                  [0x6F200B00, 0x6F335E90, 0x6F6E90D0, 0x6F6EDC20, 0x6F6EDD30, 0x6F6EDE80,
                   0x6F707B40, 0x6F7082B0, 0x6F7084D0, 0x6F72EF80, 0x6F72F200, 0x6F7554F0]),
    "R25.704e90": ([0x6F6EDE08, 0x6F6EDE14, 0x6F6EDE20, 0x6F70857A, 0x6F708585, 0x6F708590],
                   [0x6F6EDD30, 0x6F6EDD30, 0x6F6EDD30, 0x6F7084D0, 0x6F7084D0, 0x6F7084D0]),
    "R14.721700": ([0x6F7211F3, 0x6F732855], [0x6F721020, 0x6F7326E0]),
    "R15.73d8b0": ([0x6F732888, 0x6F76DB18, 0x6F770468], [0x6F7326E0, 0x6F76DB10, 0x6F770450]),
    "R16.745ac0": ([0x6F728051], [0x6F727FD0]),
    "R16.745ac0E9": ([0x6F7328B4], [0x6F7326E0]),
    "R12.721280": ([0x6F732845], [0x6F7326E0]),
    "R13.721240": ([0x6F732868], [0x6F7326E0]),
    "R9.755610": ([0x6F755BAE], [0x6F755BA0]),
    "R10.757bc0": ([0x6F755BBE], [0x6F755BA0]),
    "R4.bfde0": ([0x6F7054A6], [0x6F705450]),
    "R5.bfb60": ([0x6F704A16], [0x6F7049C0]),
}
for tag, (sts, want_hosts) in HOST_TABLE.items():
    got = call_hosts(sts)
    check(f"H.{tag}", got == want_hosts,
          "stations=%d hosts=" % len(sts) + " ".join(hex(h) if h else "UNRES" for h in got))

# ---------- R28 ③ 全局域余量 census＋dw 站宿主归类（R207 沿留③） ----------
emit("")
emit("[R28] ③ 全局域余量＝五单例＋0x6fbedaa8 色表带＋CImVector 对（0x6fbeda60/70）＋0x6fbeda80 "
     "第六域新发现＋0x6fbed44c profile 带＝dw 直存形 census（全零 E8/E9）＋dw 站宿主归类"
     "（dw 站＝imm 场址非指令起点·dw_host 指令区间包含判定）")
GLOBALS = {
    "0x6fbed4cc(MiscMetaDB)": (0x6FBED4CC, [0x6F7049E6, 0x6F704A1C, 0x6F704A32, 0x6F707659,
                                            0x6F70766A]),
    "0x6fbed4d0(SkinMetaDB)": (0x6FBED4D0, [0x6F705476, 0x6F7054AC, 0x6F7054C2, 0x6F707674,
                                            0x6F707684]),
    "0x6fbedea8(基带1)": (0x6FBEDEA8, [0x6F017D01, 0x6F7190DF, 0x6F71D453, 0x6F94C864,
                                       0x6F94C86F]),
    "0x6fbeded0(基带2)": (0x6FBEDED0, [0x6F017D21, 0x6F7191AF, 0x6F73DF93, 0x6F94C914,
                                       0x6F94C91F]),
    "0x6fbedef8(基带3)": (0x6FBEDEF8, [0x6F017D41, 0x6F719264, 0x6F742F13, 0x6F94C9C4,
                                       0x6F94C9CF]),
    "0x6fbedaa8(色表带)": (0x6FBEDAA8, [0x6F017ABF, 0x6F708522, 0x6F94C61A]),
    "0x6fbedac8(色表带槽)": (0x6FBEDAC8, [0x6F703BF5, 0x6F703C0A]),
    "0x6fbeda60(CImVector1)": (0x6FBEDA60, [0x6F6FE5E6, 0x6F707982]),
    "0x6fbeda68(CImVector1.data)": (0x6FBEDA68, [0x6F6FE60C, 0x6F6FE619, 0x6F7079AB, 0x6F7079B8,
                                                 0x6F94C5F1]),
    "0x6fbeda70(CImVector2)": (0x6FBEDA70, [0x6F6FE519]),
    "0x6fbeda78(CImVector2.data)": (0x6FBEDA78, [0x6F6FE586, 0x6F6FE5C0, 0x6F94C571]),
    "0x6fbeda80(图像缓存域)": (0x6FBEDA80, [0x6F017AE1, 0x6F6FE9D3, 0x6F70A196, 0x6F70A1CB,
                                           0x6F94C654, 0x6F94C65F]),
    "0x6fbed44c(profile带)": (0x6FBED44C, [0x6F701B78, 0x6F701B8F, 0x6F701C3C, 0x6F701CF7,
                                           0x6F701DE7, 0x6F701FC7, 0x6F7020B5, 0x6F7020C1,
                                           0x6F7020E2, 0x6F702290, 0x6F702327, 0x6F709EC2,
                                           0x6F709ED1, 0x6F709F37, 0x6F709F5B]),
}
for tag, (va, want_dw) in GLOBALS.items():
    e8, e9, dw = census(va)
    check(f"G{tag}.census", len(e8) == 0 and len(e9) == 0 and dw == want_dw,
          f"E8=0 E9=0 dw={hl(dw)}")
    emit(f"  {tag} dw 站宿主归类：")
    for st in dw:
        host, ia, mn, op = dw_host(st)
        emit(f"    {st:#x} -> 宿主 {hex(host) if host else 'UNRES'}  "
             f"{hex(ia) if ia else '—'} {mn or ''} {op or ''}")

emit("")
emit("[R28a] ③ 关键写方/清零站机器钉（dw_host 指令串断言）")
KEY_DW = [
    (0x6F70766A, 0x6F7073E0, "mov", "dword ptr [0x6fbed4cc], 0"),
    (0x6F707684, 0x6F7073E0, "mov", "dword ptr [0x6fbed4d0], 0"),
    (0x6F709ED1, 0x6F709EC0, "mov", "dword ptr [0x6fbed44c], 0"),
    (0x6F709F37, 0x6F709F30, "mov", "dword ptr [0x6fbed44c], eax"),
    (0x6F703BF5, 0x6F703B90, "mov", "dword ptr [esi*4 + 0x6fbedac8], eax"),
    (0x6F708522, 0x6F7084D0, "lea", "esi, [edi + 0x6fbedaa8]"),
    (0x6F94C654, 0x6F94C630, "mov", "dword ptr [0x6fbeda80], 0x6fa56f98"),
    (0x6F704A1C, 0x6F7049C0, "mov", "dword ptr [0x6fbed4cc], eax"),
    (0x6F7054AC, 0x6F705450, "mov", "dword ptr [0x6fbed4d0], eax"),
]
for st, host_want, mn_want, op_want in KEY_DW:
    host, ia, mn, op = dw_host(st)
    check(f"GK.{st:#x}", host == host_want and mn == mn_want and op == op_want,
          f"{st:#x} -> {hex(host) if host else 'UNRES'} {ia:#x} {mn} {op}")
emit("  R28a 归类读法＝**FUN_6f7073e0＝双 MetaDB 单例拆卸器（双清零站·own-body 零在档新登记"
     "沿留）**；**FUN_6f709f30＝profile 带写方＋FUN_6f709ec0＝profile 带清零方（own-body 零在档"
     "新登记沿留·e0264/e-0095 profile 带既档域）**；**FUN_6f703b90＝色表带 ac8 槽写/读方"
     "（[esi*4+0x6fbedac8] 变址·own-body 零在档新登记沿留）**；0x6f94c630＝0x6fbeda80 静态种子站"
     "（`mov dword ptr [0x6fbeda80], 0x6fa56f98`＝[0x6fa56f98]=0x6f6ef870 函数指针形机器读"
     "＝.text 代码区静态初始化形·种子节点语义沿留）；049c0/05450 getter 三站〔R207 C1 join〕；"
     "R28 15 站 profile 带读者域 {6f701b70/6f7020b0/01dd0〔R207 C13 join〕/01fb0〔R207 C13 join〕/"
     "6f709ec0/6f709f30}＝020d0 'WorldEditArt' 键查器既档 join 体级化")

# ---------- R29 串读＋COL→RTTI 业务名（③ 面机器走查） ----------
emit("")
emit("[R29] 串读＋COL→RTTI 业务名机器走查（142 号配方）")
STRINGS = [
    (0x6FA533D8, b"UI\\SkinMetaData"), (0x6FA533C4, b"Units\\MiscMetaData"),
    (0x6F95956C, b"ID"), (0x6F964B60, b"Texture.cpp"), (0x6FB7DFEC, b".?AVCImVector@NTempest@@"),
    (0x6FBB2C40, b".?AUWEUStringListEntry@@"), (0x6FA53854, b".tga"), (0x6FA53859, b".blp"),
    (0x6F9518FC, b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h"),
    (0x6FBB3AFC, b".?AUDoodadPathing@@"), (0x6FB7B868, b".I"), (0x6FB7A8B4, b".E"),
]
for va, want in STRINGS:
    s = read_cstr(va)
    check(f"S.{va:#x}", s == want, f"{va:#x} = {s!r}")
COLS = [
    (0x6FA526E0, b".?AVCSkinMetaDB@@"), (0x6FA52694, b".?AVCMiscMetaDB@@"),
    (0x6F964DF8, b".?AVCMemBlock@NTempest@@"),
]
for vt, want in COLS:
    nm = col_name(vt)
    check(f"C.vt{vt:#x}", nm == want, f"vt {vt:#x} −4→COL→TD 名 = {nm!r}")

# ---------- R30 勘正汇总 ----------
emit("")
emit("[R30] 勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① c6540 余段起点勘正候选＝R207 沿留①「[0x6f6c6620,」非指令边界（0x6f6c661f 3B test 指令"
     "横跨）＝真起点 0x6f6c6622（本刀 R1 SEQ 149 条即自真界起）")
emit("  ② fe390 余段起点勘正候选＝R207 沿留①「[0x6f6fe4d0,」非指令边界（0x6f6fe4ce 6B je 指令"
     "横跨）＝真起点 0x6f6fe4d4（本刀 R2 SEQ 165 条即自真界起）")
emit("  ③ R207 沿留② 26 件清单勘正＝0x6f771234 已消费（e0278 R542/BATTLE-CARRY9 续棒二定谳①＝"
     "own-body 6B ff25 IAT thunk＝MSVCR120.dll!__CxxFrameHandler3 [0x6f771234,0x6f77123a) 在档）"
     "＝引用即闭剔除＝本刀实做 25 件")
emit("  ④ R207 C16「0f6fc9f0 gcd」称谓勘正候选＝粒度对齐 SetCount（R20 机器读数）")
emit("  ⑤ R207 C12「0f0d0af0 链表 init」称谓勘正候选＝4×4 单位矩阵初值化原语（R8 机器读数）")
emit("  ⑥ R207 C15「0f732820 own-body」宿主面勘正候选＝FUN_6f7326e0 体内无缝分派块（R26 前字节"
     "活代码尾机器读·FUN_6f7326e0 own-body [0x6f7326e0,0x6f7328b9) 473B/165 零在档新登记沿留）")
emit("  ⑦ R207 D1「0x6f94cc14+0x6f94cc1f .rdata 指针带」节表归属勘正候选＝0x6f94xxxx ∈ .text"
     "（0x6f001000-0x6f94de9a·本刀 94c 站群机器读节表）＝同域 0x6f94c5xx-94c6xx 站群为 .text "
     "代码站（非 .rdata 数据带）")
emit("  ⑧ R206「CImVector 清零器」既档名 RTTI 级坐实＝'.?AVCImVector@NTempest@@'@0x6fb7dfec"
     "（R23/R2 realloc tag 机器读）＝0x6fbeda60/70 两实例 16B 布局 {cap@+0,count@+4,data@+8,"
     "粒度@+0xc}（R20 布局机器钉）＝R207「CImVector 带四枚」称谓精化＝两枚结构体对（60/68 与 "
     "70/78 相邻 data 槽）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R205/R206/R207 增补七十一/七十二/七十三（SDBHOST 世系三棒全部面）＋e0134"
     "（704ee0 18 条/704e90 thunk join）＋e0278 R542（f771234 own-body 已消费剔除）＋e0264"
     "（01dd0/01fb0 profile 带转发壳既档）＋e0259/e0323（73d8b0 雾旗既档）＋e0298（721280/721240/"
     "721700/745ac0 既档语义）＋e0333（1978c0/197ab0 像素缓冲既档）＋e0300（0f6f870 域/ede0 全块"
     "标脏/020d0 WorldEditArt 键查/0e05d0 同形族/R201 6f719180）＋E-0046（f0640/f0260 PDB 锚）＋"
     "e0281（c9dd0 键查/cd480 id 查族）＋e0250（200b00 CPathingFootprint）＝零重证")
emit("  沿留移交（第 209 轮起·按需域窗）＝①FUN_6f7326e0 own-body 全走查（473B/165 真界已钉·SEQ "
     "沿留）②零在档宿主/新 callee own-body＝6f7073e0 双 MetaDB 拆卸器/6f709f30+6f709ec0+6f701b70"
     "+6f7020b0 profile 带域/6f703b90 色表带域/6f7078b0 CImVector 域/6f7190a0+6f719230 三基带读者"
     "域/6f721020+6f727fd0+6f770450+6f335e90+6f707b40+6f7082b0+6f72ef80+6f72f200+6f7554f0+6f6e90d0"
     "+6f6edc20+6f6edd30+6f6ede80+6f6e9510+6f6ecf00+6f6fe930+6f6d0090+6f6d5300+6f6ddd80+6f6cd2f0"
     "+6f6961c0 装载域宿主带③新 callee own-body＝0f6bfd30 MetaDB 装载器/0f6cb5e0 键真查器/"
     "0f197830/0f6f30c0/0f6efab0/0f6f3510/0f6ebd30/0f75c320/0f75d630/0f754de0/0f1a7240/0f0d0960/"
     "0f0d08d0/0f7216e0/0f7213c0/0f746fd0/0f73ede0（多数有 e-ID 语义 join·own-body 零在档）"
     "④0x6fbeda80 静态种子节点 0x6fa56f98 语义（[0x6fa56f98]=0x6f6ef870 函数指针形）⑤死码候选"
     "七件运行期判别归他机（承原样）⑥E-0134 域窗复核两记法（承原样）＝承原样＝R207 沿留④⑤＋"
     "R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 "
     "+0xb7＋R200 新增按需①④＝**R207 沿留①②③就此闭合**·本刀落库即收班不自任接续〔落库即补位"
     "制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R208 节「R207 沿留①②③就此闭合」句核落库"
     "＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  "
     f"FAIL {sum(1 for _, ok in CHECKS if not ok)}")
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



