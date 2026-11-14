# E-0232 面A 零桥探针——War3.exe 壳尾部残项（CRT 退出门控/0x4769 MZ 自检/RTC 终结器/
# 表2 非注册形初始化器/blizzard.ax 降级支/BN CheckRevision·ExtraWork 装载宿主可达性）。
#
# 依赖：parse_e0033_imports.Pe、probe_e0046_boot_outer 的解码器/E8 调用方扫描/覆盖验证
# （E-0049 同源，均带 __main__ 守卫零副作用）。
# 运行：python -I probe_e0232_shell_tail.py（双跑 sha256 一致为过）。
# 输入未决：E-0049②③④/E-0171③④⑤/E-0034 增补（blizzard.ax 降级分支面）。
# 坐标约定（e0046 解码器族同口径）：代码地址=RVA（image_base 0x400000），数据操作数=VA。
import hashlib
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from parse_e0033_imports import Pe  # noqa: E402
from probe_e0046_boot_outer import (  # noqa: E402
    decode_to_end,
    find_e8_callers,
    verify_covers,
)

CORPUS = HERE.resolve().parents[1] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = HERE.parent / "summaries" / "e0232-shell-tail.txt"
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

LINES = []
PASS = 0


def check(cond, msg):
    global PASS
    if not cond:
        raise SystemExit(f"FAIL: {msg}")
    PASS += 1


def sec(t):
    LINES.append("")
    LINES.append(t)


def disasm(blob, tv, va, limit=400, first_ret=False):
    return decode_to_end(blob, tv, va, limit, first_ret)


def call_targets(insns):
    out = []
    for va, hx, mnem, args in insns:
        if mnem in ("call", "jmp") and args.startswith("0x"):
            try:
                out.append((va, mnem, int(args, 16)))
            except ValueError:
                pass
    return out


def find_ptr_refs(blob, tv, va):
    """imm32/disp32 形式的 4 字节等值引用点（返回 RVA 位置）。"""
    pat = struct.pack("<I", va)
    hits, pos = [], 0
    while True:
        p = blob.find(pat, pos)
        if p < 0:
            return hits
        hits.append(tv + p)
        pos = p + 1


def find_jmp_callers(blob, tv, target):
    """E8/E9 rel32 直调/直跳调用方（target=RVA）。"""
    out = []
    for op in (b"\xe8", b"\xe9"):
        pos = 0
        while True:
            p = blob.find(op, pos)
            if p < 0 or p + 5 > len(blob):
                break
            pos = p + 1
            rel = struct.unpack_from("<i", blob, p + 1)[0]
            if tv + p + 5 + rel == target:
                out.append((tv + p, "call" if op == b"\xe8" else "jmp"))
    return out


MEM_PREFIX = {
    (0x83, 0x3D): "cmp dword [mem], imm8",
    (0x89, 0x05): "mov [mem], eax",
    (0x89, 0x0D): "mov [mem], ecx",
    (0x89, 0x15): "mov [mem], edx",
    (0x89, 0x1D): "mov [mem], ebx",
    (0x89, 0x35): "mov [mem], esi",
    (0x89, 0x3D): "mov [mem], edi",
    (0x8B, 0x05): "mov eax, [mem]",
    (0x8B, 0x35): "mov esi, [mem]",
    (0xA1, None): "mov eax, [mem]",
    (0xA3, None): "mov [mem], eax",
    (0xFF, 0x35): "push [mem]",
    (0xC7, 0x05): "mov dword [mem], imm32",
    (0x83, 0x05): "add dword [mem], imm8",
}


def classify_mem_ref(blob, tv, hit_rva):
    p = hit_rva - tv
    for (op, mod), name in MEM_PREFIX.items():
        if mod is None:
            if p >= 1 and blob[p - 1] == op:
                return name
        else:
            if p >= 2 and blob[p - 2] == op and blob[p - 1] == mod:
                return name
    return "其他/上下文"


def host_of(blob, tv, addr):
    """调用点所属函数头：回溯最近的 `55 8b ec` 且线性覆盖验证。"""
    p = addr - tv
    tried = 0
    while p > 0 and tried < 60:
        idx = blob.rfind(b"\x55\x8b\xec", 0, p)
        if idx < 0:
            return None
        ok, _why = verify_covers(blob, tv, tv + idx, addr)
        if ok:
            return tv + idx
        p = idx
        tried += 1
    return None


def main():
    exe = CORPUS / "War3.exe"
    raw = exe.read_bytes()
    check(hashlib.sha256(raw).hexdigest() == WAR3_SHA, "War3.exe sha256")
    pe = Pe(str(exe))
    IB = pe.image_base
    check(IB == 0x400000, "image base 0x400000")
    tv, traddr, trsize = pe.text_span()
    blob = raw[traddr:traddr + trsize]

    LINES.append("# E-0232 面A War3.exe 壳尾部零桥探针（确定性重生成）")
    LINES.append(f"War3.exe sha256={WAR3_SHA}")
    LINES.append(f".text RVA={tv:#x} size={trsize:#x}；坐标约定：代码=RVA，数据操作数=VA")

    # ---- A1 CRT 退出门控两标志的引用全景 ----
    sec("## A1 0x46c214/0x46c218/0x46c210 引用全景（disp32 扫描+形态分类；位置=disp 字节 RVA）")
    for flag in (0x46C214, 0x46C218, 0x46C210):
        refs = find_ptr_refs(blob, tv, flag)
        LINES.append(f"### {flag:#x}：{len(refs)} 处 .text 引用")
        for h in refs:
            LINES.append(f"  {h:#x}  {classify_mem_ref(blob, tv, h)}")
    w218 = [h for h in find_ptr_refs(blob, tv, 0x46C218)
            if classify_mem_ref(blob, tv, h) in ("mov [mem], eax", "mov dword [mem], imm32")]
    w210 = [h for h in find_ptr_refs(blob, tv, 0x46C210)
            if classify_mem_ref(blob, tv, h).startswith("mov [mem], ")]
    check(w218 == [0x44E9], "0x46c218 写站唯一（disp 位 0x44e9=指令 0x44e8 mov [..],eax）")
    check(w210 == [0x4648], "0x46c210 写站唯一（disp 位 0x4648=指令 0x4646 mov [..],esi）")
    LINES.append("（0x46c214 双写一读=E-0154 在档复现；0x46c218/0x46c210 各唯一写站、读站=cmp 形）")

    # ---- A2 0x46c218 写站宿主（表1 首成员 0x44a0 内联自检）+ 0x4769 死码判定 + PE 头取值 ----
    sec("## A2 0x46c218 写站宿主 0x44a0（内联 PE 自检）+ 0x4769 引用负证据 + PE 头静态取值")
    t1 = [pe.u32(0x45C960 - IB + 4 * i) for i in range(4)]
    t1 = [v for v in t1 if v]
    LINES.append(f"_initterm_e 表1 0x45c960..0x45c970 = {[hex(v) for v in t1]}")
    host = None
    for v in t1:
        ins, _, _ = disasm(blob, tv, v - IB, 240, first_ret=True)
        hit = any(mnem == "mov" and "0x46c218" in args for _va, _hx, mnem, args in ins)
        if hit:
            host = v
            LINES.append(f"0x46c218 写站宿主=表1 成员 {v:#x}（first_ret，{len(ins)} 条）：")
            for va, hx, mnem, args in ins:
                LINES.append(f"  {va:#x}  {mnem} {args}")
    check(host == 0x4044A0, "0x46c218 写站宿主=0x4044a0（表1 首成员，E-0171 登记）")
    ins4769, _end, tr = disasm(blob, tv, 0x4769, 120, first_ret=True)
    LINES.append(f"FUN_0x4769 体（first_ret，{len(ins4769)} 条，截断={tr}）：")
    for va, hx, mnem, args in ins4769:
        LINES.append(f"  {va:#x}  {mnem} {args}")
    callers4769 = find_jmp_callers(blob, tv, 0x4769)
    ptr4769 = find_ptr_refs(blob, tv, 0x404769)
    pat4769 = struct.pack("<I", 0x404769)
    file4769, pos = [], 0
    while True:
        q = raw.find(pat4769, pos)
        if q < 0:
            break
        file4769.append(q)
        pos = q + 1
    LINES.append(f"0x4769 E8/E9 直调 {len(callers4769)} 处；.text 指针引用 {len(ptr4769)} 处；"
                 f"全文件 4 字节等值 {len(file4769)} 处")
    check(not callers4769 and not ptr4769 and not file4769,
          "0x4769 三面零引用（0x44a0 内联同型自检=活体，0x4769=死码副本）")
    peoff = struct.unpack_from("<I", raw, 0x3C)[0]
    opt = peoff + 24
    magic = struct.unpack_from("<H", raw, opt)[0]
    nrva = struct.unpack_from("<I", raw, opt + 92)[0]
    com_va = struct.unpack_from("<I", raw, opt + 96 + 14 * 8)[0]
    com_sz = struct.unpack_from("<I", raw, opt + 96 + 14 * 8 + 4)[0]
    LINES.append(f"PE magic={magic:#x} NumberOfRvaAndSizes={nrva} "
                 f"DataDirectory[14](COM) VA={com_va:#x} size={com_sz:#x}")
    check(nrva == 16, "NumberOfRvaAndSizes=16")
    check(com_va == 0 and com_sz == 0, "COM 描述符目录空")

    # ---- A1b 0x46c210 写站上下文（启动体线性流 0x45f0..0x4700） ----
    sec("## A1b 启动体线性流 0x45f0..0x4700（0x46c210 写站上下文）")
    insS, _, _trS = disasm(blob, tv, 0x45AB, 300)
    for va, hx, mnem, args in insS:
        if 0x45F0 <= va <= 0x4700:
            LINES.append(f"  {va:#x}  {mnem} {args}")

    # ---- A3 h4 第二比较点负证据 ----
    sec("## A3 blizzard.ax 摘要 h4（尾 4 字节）第二比较点负扫描")
    tail4 = bytes.fromhex("6afceede")
    hits, pos = [], 0
    while True:
        q = blob.find(tail4, pos)
        if q < 0:
            break
        hits.append(tv + q)
        pos = q + 1
    LINES.append(f".text 内 `6a fc ee de` 出现 {len(hits)} 处: {[hex(h) for h in hits]}")
    check(len(hits) == 1 and hits[0] == 0x22DB,
          "h4 立即数仅桩内 c7 45 写入点（指令 0x22d8+3），无第二比较点")
    LINES.append("（比较循环 0x2343..0x2352 覆盖 h0..h3=16B，E-0049 登记复现；h4 无消费站）")

    # ---- A4 0x4e3a（atexit 注册目标） ----
    sec("## A4 0x4e3a 体全解（E-0171 未决④）")
    ins4e3a, _, tr3 = disasm(blob, tv, 0x4E3A, 200, first_ret=True)
    LINES.append(f"FUN_0x4e3a（first_ret，{len(ins4e3a)} 条，截断={tr3}）:")
    for va, hx, mnem, args in ins4e3a:
        LINES.append(f"  {va:#x}  {mnem} {args}")
    refs4e3a = find_ptr_refs(blob, tv, 0x404E3A)
    LINES.append(f"指针引用（push imm32，disp 位）: {[hex(h) for h in refs4e3a]}")
    check(refs4e3a == [0x455A], "0x404e3a 唯一引用（disp 位 0x455a=指令 0x4559 push）")

    # ---- A5 表2 非注册形初始化器 ----
    sec("## A5 _initterm 表2（0x45c7fc..0x45c95c，88 槽）非注册形成员")
    t2 = [pe.u32(0x45C7FC - IB + 4 * i) for i in range(88)]
    nonzero = [v for v in t2 if v]
    LINES.append(f"表2 非零 {len(nonzero)}/{len(t2)}，首项={nonzero[0]:#x}")
    with4469, without = [], []
    for v in nonzero:
        ins, _, _ = disasm(blob, tv, v - IB, 80, first_ret=True)
        tgts = [t for _v, _m, t in call_targets(ins)]
        (with4469 if 0x4469 in tgts else without).append((v, tgts))
    LINES.append(f"含 call 0x4469：{len(with4469)} 项；不含：{len(without)} 项")
    check(len(with4469) == 82, "含 0x4469 者=82（E-0171 登记）")
    check(len(without) == 5, "非注册形=5 项（E-0171 未决⑤）")
    for v, tgts in without:
        ins, _, tr5 = disasm(blob, tv, v - IB, 80, first_ret=True)
        rva = v - IB
        off = traddr + (rva - tv)
        LINES.append(f"### 非注册形 {v:#x}（RVA {rva:#x}；解码 {len(ins)} 条，截断={tr5}）：")
        for va, hx, mnem, args in ins:
            LINES.append(f"  {va:#x}  {mnem} {args}")
        LINES.append(f"  入口 24B（SSE 缺口=字节级登记）: {raw[off:off + 24].hex(' ')}")
        LINES.append(f"  直调目标: {[hex(t) for t in tgts]}")

    # ---- A6 blizzard.ax 降级支 ----
    sec("## A6 装载桩 0x2280..0x2390 线性解码（blizzard.ax 读失败/摘要不等降级支）")
    insA, _endA, _tr6 = disasm(blob, tv, 0x2280, 300)
    for va, hx, mnem, args in insA:
        if 0x2280 <= va <= 0x2390:
            LINES.append(f"  {va:#x}  {mnem} {args}")

    # ---- A7 BN CheckRevision/ExtraWork 装载宿主可达性 ----
    sec("## A7 BN 装载宿主（0x31040/0x311f0/0x30a80）启动链可达性（E-0171 未决③）")
    roots = {0x45AB, 0x2280} | {v - IB for v in t1} | {v - IB for v in nonzero}
    LINES.append(f"启动根集（RVA）：EP 0x45ab ∪ 桩 0x2280 ∪ 表1({len(t1)}) ∪ 表2 非零({len(nonzero)})"
                 f" = {len(roots)} 项")

    def ancestors(target, depth=10):
        seen, frontier = {target}, [target]
        for _ in range(depth):
            nxt = []
            for t in frontier:
                for src, _k in find_jmp_callers(blob, tv, t):
                    h = host_of(blob, tv, src)
                    key = h if h is not None else src
                    if key not in seen:
                        seen.add(key)
                        nxt.append(key)
            frontier = nxt
            if not frontier:
                break
        return seen

    for tgt in (0x31040, 0x311F0, 0x30A80):
        direct = find_jmp_callers(blob, tv, tgt)
        ptrs = find_ptr_refs(blob, tv, tgt + IB)
        pat = struct.pack("<I", tgt + IB)
        file_hits, pos = [], 0
        while True:
            q = raw.find(pat, pos)
            if q < 0:
                break
            file_hits.append(q)
            pos = q + 1
        anc = ancestors(tgt)
        inter = anc & roots
        LINES.append(f"### 0x{tgt:x}：E8/E9 直调 {len(direct)} 处 "
                     f"{[(hex(s), k) for s, k in direct]}")
        LINES.append(f"  .text 指针引用 {len(ptrs)} 处 {[hex(x) for x in ptrs]}；"
                     f"全文件 4 字节等值 {len(file_hits)} 处（文件偏移 {[hex(x) for x in file_hits]}）")
        LINES.append(f"  祖先闭包 {len(anc)} 项（函数头 RVA）: {[hex(x) for x in sorted(anc)]}")
        LINES.append(f"  祖先闭包 ∩ 启动根集 = {[hex(x) for x in sorted(inter)]}")
    LINES.append("（口径=E8/E9 直调图祖先闭包+imm32 指针引用的保守上界；虚表/回调等间接边不含）")

    LINES.append("")
    LINES.append(f"PASS={PASS}")
    LINES.append("（双跑 sha256 一致为验收；语义结论见 e0232.md）")
    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8", newline="\n")
    print(f"PASS={PASS} -> {OUT}")


if __name__ == "__main__":
    main()
