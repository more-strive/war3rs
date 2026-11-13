# e0227-storm-gmfa.py v1 — E-0227 Shell 面：Storm.dll GetModuleFileNameA 调用带逐体（零桥）
#
# 刀面：E-0218 未决①（其余 ~10 处 GMFA 调用站宿主未逐体）+ 认领块「12 处 GetModuleFileNameA
# 带逐句」。归属判别：E-0218 事实② 13 站全部位于 Storm.dll（0x150xxxxx 带）——Storm 域，
# 按本窗红线走零桥本地 PE 探针，不走桥。
#
# 做法（纯字节，不投共享队列）：
#   1. 断言 Storm.dll sha256 = f8f519cf…48e63eb（E-0033/E-0058/E-0218 同锚）。
#   2. 导入表定位 KERNEL32.DLL::GetModuleFileNameA IAT 槽 VA。
#   3. .text 全扫 FF 15/FF 25 + 槽地址（复用 parse_e0033_imports.Pe.scan_call_slots）：
#      FF 15=直接调用站；FF 25=thunk 桩（桩再被 E8 rel32 call 引用，二跳展开）。
#   4. 每真调用站：向上回溯宿主函数头（CC 填充边界判据），decode_linear（E-0034 解码器）
#      解出宿主头→调用站指令序列，dump 调用站上下文；宿主区间内扫 imm32 串引用（.rdata/.data
#      可打印 ASCII）定性线索（bnupdate/互斥名/日志族假设检验）。
#   5. 与 E-0218 事实② 13 站对合：并集/差集如实登记。
# 确定性：无时间戳，UTF-8+LF；双跑同哈希。
# 用法: python -I e0227-storm-gmfa.py <Storm.dll 路径> <输出摘要.txt>

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                              # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable       # noqa: E402

STORM_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

# E-0218 事实②：EXTERNAL xrefs 权威 13 站（0x150 基）。
E218_SITES = [0x150082eb, 0x15008be8, 0x15008f55, 0x15009932, 0x1501bd80,
              0x1501c82b, 0x1501f325, 0x1502248a, 0x15029833, 0x1502fb04,
              0x150312a8, 0x15033925, 0x15041140]
# E-0218 事实③ 已逐体三体的两站（gamedir 懒构建两体；Storm!270/FUN_150236c0 无 GMFA 调用）。
E218_DONE = {0x1501f325, 0x1502248a}

BACKTRACK_LIMIT = 0x800      # 宿主头回溯上限
CONTEXT_AFTER = 6            # 调用站后解码条数


def printable(bs):
    return all(32 <= c < 127 for c in bs)


def section_of(pe, rva):
    for name, vaddr, span, raddr, rsize in pe.sections:
        if vaddr <= rva < vaddr + span:
            return name, vaddr, span, raddr, rsize
    return None


def find_host_head(blob, text_vaddr, site_rva):
    """从调用站向上找 CC 填充边界后的函数头（保守：连续 2 个 CC）。"""
    i = site_rva - text_vaddr
    j = i - 1
    lo = max(0, i - BACKTRACK_LIMIT)
    while j >= lo:
        if blob[j] == 0xCC and blob[j - 1] == 0xCC:
            return text_vaddr + j + 1
        j -= 1
    return None


def imm32_string_refs(pe, blob, text_vaddr, head_rva, end_rva):
    """宿主区间内 push imm32 / mov r32,imm32 的串引用（.rdata/.data 可打印 ≥4）。"""
    out = []
    i = head_rva - text_vaddr
    stop = min(end_rva - text_vaddr, len(blob))
    while i < stop:
        try:
            n, mnem, args = decode_one(blob, i, text_vaddr + i)
        except Exception:
            i += 1
            continue
        if mnem in ("push", "mov") and "," in args:
            imm = args.split(",")[-1].strip()
            if imm.startswith("0x"):
                try:
                    v = int(imm, 16)
                except ValueError:
                    v = None
                if v is not None and v >= pe.image_base:
                    rva = v - pe.image_base
                    sec = section_of(pe, rva)
                    if sec and sec[0] in (".rdata", ".data"):
                        try:
                            s = pe.cstr(rva)
                        except Exception:
                            s = None
                        if s and len(s) >= 4 and printable(s.encode("latin1")):
                            out.append((text_vaddr + i, v, s[:80]))
        i += n if n > 0 else 1
    return out


def main():
    storm = Path(sys.argv[1])
    out_path = Path(sys.argv[2])
    data = storm.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == STORM_SHA256, "Storm.dll 哈希不符: %s" % sha

    pe = Pe(str(storm))
    text_vaddr, _raddr, rsize = pe.text_span()
    blob = data[pe.off(text_vaddr):pe.off(text_vaddr) + rsize]

    # 1) IAT 槽
    slot = None
    for dll, items in pe.imports():
        if dll.lower().startswith("kernel32"):
            for kind, key, slot_va in items:
                if kind == "name" and key == "GetModuleFileNameA":
                    slot = slot_va
    assert slot is not None, "导入表无 GetModuleFileNameA"
    slot_rva = slot - pe.image_base

    # 2) FF15/FF25 全扫（scan_call_slots 返回真 RVA，op 为 hex str）
    hits = pe.scan_call_slots([slot])   # [(rva, slot_va, op_hex)]
    calls, thunks = [], []
    for rva, _sv, op in hits:
        (calls if op == "ff15" else thunks).append(rva)

    # 3) thunk 桩（FF 25，RVA 域）→ E8 rel32 调用站（RVA 域对齐比较）
    real_calls = set(calls)
    for t in thunks:
        i = 0
        while True:
            p = blob.find(b"\xe8", i)
            if p < 0:
                break
            if p + 5 <= len(blob):
                rel = struct.unpack_from("<i", blob, p + 1)[0]
                if text_vaddr + p + 5 + rel == t:
                    real_calls.add(text_vaddr + p)
            i = p + 1

    L = []
    A = L.append
    A("E-0227 Storm.dll GetModuleFileNameA 调用带逐体（零桥 PE 直读，E-0218 未决①）")
    A("目标: %s" % storm)
    A("sha256: %s（与 E-0033/E-0058/E-0218 登记锚一致，断言通过）" % sha)
    A("image_base=0x%x .text=0x%x..0x%x IAT 槽 GetModuleFileNameA=0x%x (RVA 0x%x)"
      % (pe.image_base, text_vaddr, text_vaddr + rsize, slot, slot_rva))
    A("")
    A("扫描: FF15 直接调用 %d 站 + FF25 桩 %d 个（桩 E8 二跳展开后并入调用站集）"
      % (len(calls), len(thunks)))
    A("")

    all_sites = sorted(real_calls)
    site_vas = [pe.image_base + r for r in all_sites]
    A("调用站全集（RVA→VA）: %s" % ", ".join("0x%x" % v for v in site_vas))
    e218_set = set(E218_SITES)
    our_set = set(site_vas)
    A("")
    A("[对合 E-0218 事实② 13 站] 交集 %d；E-0218 有而本扫无: %s；本扫有而 E-0218 无: %s"
      % (len(e218_set & our_set),
         ", ".join("0x%x" % v for v in sorted(e218_set - our_set)) or "无",
         ", ".join("0x%x" % v for v in sorted(our_set - e218_set)) or "无"))
    A("")

    # 4) 每站逐体
    for va in sorted(our_set):
        rva = va - pe.image_base
        mark = "（E-0218 已逐体，gamedir）" if va in E218_DONE else ""
        A("== 站 0x%x RVA 0x%x %s ==" % (va, rva, mark))
        head = find_host_head(blob, text_vaddr, rva)
        if head is None:
            A("   宿主头: 回溯 0x%x 内无 CC 边界（沿留，仅站点上下文）" % BACKTRACK_LIMIT)
            head = rva
        else:
            A("   宿主头: 0x%x（RVA 0x%x，CC 边界回溯）" % (head + pe.image_base, head))
        # 头→站 线性解码（失败如实停）
        i = head - text_vaddr
        insts = []
        decode_stop = None
        try:
            while i < (rva - text_vaddr) + 8 and len(insts) < 600:
                n, mnem, args = decode_one(blob, i, text_vaddr + i)
                insts.append((text_vaddr + i, blob[i:i + n].hex(" "), mnem, args))
                i += n
        except (Undecodable, Exception) as e:  # noqa: B014
            decode_stop = (text_vaddr + i, str(e))
        # 打印调用站前 4 后 CONTEXT_AFTER 条
        call_idx = next((k for k, (v, _r, m, _a) in enumerate(insts)
                         if v == va and m == "call"), None)
        if call_idx is not None:
            lo = max(0, call_idx - 4)
            for v, raw, mnem, args in insts[lo: call_idx + 1 + CONTEXT_AFTER]:
                A("   0x%-10x %-22s %-7s %s" % (v, raw, mnem, args))
        else:
            if decode_stop:
                A("   线性解码停于 0x%x（%s）——共享解码器已知缺口（E-0180/E-0184 SSE 形态），不猜后续"
                  % (pe.image_base + decode_stop[0], decode_stop[1]))
            # 字节级 fallback：站前 0x30..后 0x20 原始字节 + 宿主头 16B
            pre = blob[rva - text_vaddr - 0x30: rva - text_vaddr + 6 + 0x20]
            A("   字节上下文（站前 0x30 .. 站后 0x20，调用=ff 15 40 11 04 15）:")
            for k in range(0, len(pre), 16):
                A("     0x%-10x %s" % (pe.image_base + rva - 0x30 + k,
                                       pre[k:k + 16].hex(" ")))
            A("   宿主头 16B @0x%x: %s" % (pe.image_base + head,
                                           blob[head - text_vaddr: head - text_vaddr + 16].hex(" ")))
        # 串引用：解码成功用解码区间；失败用站前 0x200 手扫 push imm32（68 xx）
        if call_idx is not None:
            end_rva = (insts[-1][0] - text_vaddr + 8)
            refs = imm32_string_refs(pe, blob, text_vaddr, head, end_rva)
        else:
            refs = []
            lo = max(0, rva - text_vaddr - 0x200)
            j = lo
            while j < rva - text_vaddr + 0x20:
                if blob[j] == 0x68 and j + 5 <= len(blob):
                    v = struct.unpack_from("<I", blob, j + 1)[0]
                    if v >= pe.image_base:
                        rr = v - pe.image_base
                        sec = section_of(pe, rr)
                        if sec and sec[0] in (".rdata", ".data"):
                            try:
                                s = pe.cstr(rr)
                            except Exception:
                                s = None
                            if s and len(s) >= 4 and printable(s.encode("latin1")):
                                refs.append((pe.image_base + text_vaddr + j, v, s[:80]))
                    j += 5
                    continue
                j += 1
        for site, v, s in refs[:12]:
            A("   串引用 0x%x → 0x%x: %r" % (site, v, s))
        if not refs:
            A("   串引用: 区间内无 .rdata/.data 可打印 imm32 引用")
        A("")

    text = "\n".join(L) + "\n"
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    out_path.write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("[written] %s sha256=%s" % (out_path, hashlib.sha256(text.encode()).hexdigest()))


if __name__ == "__main__":
    main()
