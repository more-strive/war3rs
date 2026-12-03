# probe_e0328_um18_rng_static.py -- E-0328 U-M18 终裁／E-0253 增补二静态面（2026-12-03 RNG-EV 纯取证窗，对局线）。
#   只读盘面 Game.dll，不碰共享桥、不启动任何进程（零桥 capstone 线性解码；PE 映射与 zero_disasm_cs.py 同式）。
#   终裁对象：`GetRandomInt`／`GetRandomReal`／`SetRandomSeed` 背后的随机发生器——产品 `JassRng`（E-0253 §7 转录）
#   与 `StormRng`（E-0322／E-0326）两模型相抵。本件给静态通道的事实钉（执行通道见 probe_e0328_um18_rng_emu.py）：
#     S1. `FUN_6f199400` 核逐句：四处表读全部是 `[reg + 0x6f964e48]`（字节位移，无比例因子）⇒ 索引字节＝字节偏移。
#     S2. `FUN_6f1ae7e0` 初始化体：魔数无符号除、四素数取模、字节打包、`ret 4`。
#     S3. 表区字节扫：`0x6f964e48` 起 64 词随机表、`0x6f964f48` 起浮点坡道表、随后 CRC-32 表；邻界锚点集合。
#     S4. 同核三处副本（`0x6f199400`／`0x6f1ae890` 批量形／`0x6f675fe0` 45 流补料）表读形一致。
#     S5. `SetRandomSeed@0x6f1f64b0` 注册站与通道；`0x6f675fe0`（45 次循环）；`0x6f675f30`（流索引抽取）。
#     S6. 状态指针：TLS 访问器 `0x6f04efb0`→`TlsGetValue`；CIpse 会话管理器创建／销毁链与种子常量 `0x69707365`。
#     S7. `GetRandomInt`／`GetRandomReal` 包装 asm 钉点。
#     S8. CRT 静态初始化器 `0x6f001d80`：`[0x6fbb81d0]` 运行期＝-1.0f（文件镜像为零）。
#     S9. xref 普查：`0x6f199400`／`0x6f1ae7e0`／`0x6f8806a0` 调用站、`[0x6fbc5fb0]` 写方、JASS 流取用站。
#     S10. 在档 Ghidra 伪码读法核对：四处表读的原文形（`*(uint *)(&DAT_6f964e48 + uVar)`＝地址字节偏移）。
# 用法：python -I probe_e0328_um18_rng_static.py [Game.dll]  → 摘要打印到 stdout
# 依赖：capstone 5.x（.local/pylib 自装，import 失败时自动加该路径）。
import hashlib
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))
    import capstone

GAME_DLL = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_E0253 = os.path.join(ROOT, "evidence", "raw", "out-20261117042954-ev-p2-melee71-e-round2-zlzy.json")
NATIVES_TXT = os.path.join(ROOT, "evidence", "summaries", "e0211-natives.txt")

TABLE = 0x6F964E48
SINGLETON = 0x6FBC5FB0
REGS = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
BYTE_FORM = re.compile(r"\[(eax|ecx|edx|ebx|esi|edi) \+ 0x6f964e48\]$")
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

NAMES = {
    0x6F199400: "rng_step(FUN_6f199400)",
    0x6F1AE7E0: "rng_init(FUN_6f1ae7e0,ret 4)",
    0x6F1AE890: "rng_fill(FUN_6f1ae890,ret 4)",
    0x6F675FE0: "seed_45_streams(0x6f675fe0,fastcall ecx)",
    0x6F8806A0: "rand_threshold(0x6f8806a0,ret 0xc)",
    0x6F04EFB0: "tls_slot_getter(0x6f04efb0,ecx=slot)",
    0x6F158A30: "tls_value_get(0x6f158a30)",
    0x6F0527E0: "soft_mul(FUN_6f0527e0)",
    0x6F0528B0: "soft_sub(FUN_6f0528b0)",
    0x6F0529D0: "soft_add(FUN_6f0529d0)",
    0x6F053B90: "int_to_f32(FUN_6f053b90)",
    0x6F031CE0: "ipse_create_session(0x6f031ce0)",
    0x6F0337F0: "ipse_alloc_new(0x6f0337f0)",
    0x6F103D60: "CIpse_ctor(0x6f103d60)",
    0x6F120628: "engine_alloc(thunk)",
    0x6F1205CE: "engine_free(thunk)",
    0x6F105930: "CIpse_dtor(0x6f105930)",
    0x6F7E3710: "native_register(0x6f7e3710)",
    0x6F632270: "seed_all_stub(call 0x6f675fe0; jmp 0x6f656d90)",
    0x6F656D90: "ret_thunk",
    0x6F280340: "engine_seed_site_A(0x6f280340)",
    0x6F280690: "engine_seed_site_B(0x6f280690)",
    0x6F1AF940: "sbox_mix_64words(0x6f1af940)",
}


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def words(data, secs, va, n):
    off = va2off(secs, va)
    return list(struct.unpack_from("<%dI" % n, data, off))


def cstr(data, secs, va):
    off = va2off(secs, va)
    return data[off:off + 64].split(b"\0", 1)[0].decode("ascii", "replace")


def f32(u):
    return struct.unpack("<f", struct.pack("<I", u))[0]


def ins_text(ins):
    return ("%s %s" % (ins.mnemonic, ins.op_str)).strip()


def decode(data, secs, va, nbytes):
    off = va2off(secs, va)
    return list(md.disasm(data[off:off + nbytes], va))


def disasm(data, secs, va, n, stop_ret=True):
    """整函数反汇编（到 ret 止或 n 字节），返回 [(ins, 行)] 并打印。"""
    off = va2off(secs, va)
    if off is None:
        print("  (0x%08x 不在原始数据内)" % va)
        return []
    out = []
    for ins in md.disasm(data[off:off + n], va):
        note = ""
        if ins.op_str.startswith("0x") and ins.mnemonic in ("call", "jmp"):
            tgt = int(ins.op_str, 16)
            if tgt in NAMES:
                note = "  ; " + NAMES[tgt]
        out.append((ins, "%08x  %-22s %s %s%s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str, note)))
        if stop_ret and ins.mnemonic == "ret":
            break
    for _, ln in out:
        print("    " + ln)
    return out


def at(ins_list, va):
    for ins, _ in ins_list:
        if ins.address == va:
            return ins_text(ins)
    return None


def pins_check(chk, tag, body, pins):
    for va in sorted(pins):
        got = at(body, va)
        chk("%s 0x%08x" % (tag, va), got == pins[va],
            "%s" % (got if got == pins[va] else "期望「%s」实得「%s」" % (pins[va], got)))


def imports(data, secs):
    """IAT 槽 VA → (dll, name)。"""
    e = struct.unpack_from("<I", data, 0x3C)[0]
    opt = e + 24
    base = struct.unpack_from("<I", data, opt + 28)[0]
    imp_rva = struct.unpack_from("<I", data, opt + 96 + 8)[0]
    res = {}
    p = base + imp_rva
    while True:
        oft, _ts, _fc, name_rva, ft = struct.unpack_from("<5I", data, va2off(secs, p))
        if not (oft or name_rva or ft):
            break
        dll = cstr(data, secs, base + name_rva)
        j = 0
        while True:
            v = struct.unpack_from("<I", data, va2off(secs, base + (oft or ft)) + 4 * j)[0]
            if v == 0:
                break
            nm = "#%d" % (v & 0xFFFF) if v & 0x80000000 else cstr(data, secs, base + v + 2)
            res[base + ft + 4 * j] = (dll, nm)
            j += 1
        p += 20
    return res


def prologue_entry(data, secs, va, maxback=0x8000):
    """序言回溯：RET/INT3/NOP 之后的 55 8B EC；找不到返回 None。"""
    off = va2off(secs, va)
    lo = max(0, off - maxback)
    i = off
    while i > lo:
        if data[i:i + 3] == b"\x55\x8b\xec" and i > 0 and data[i - 1] in (0xC3, 0xCC, 0x90):
            for name, sva, _v, raw, _r in secs:
                if raw <= i < raw + _r:
                    return sva + (i - raw)
        i -= 1
    return None


def decode_hit(data, secs, off):
    """命中（imm32 首字节文件偏移）所属指令文本。口径一：自序言入口线性解码恰好落在命中；
    口径二（无序言/落不上）：多起点解码取候选指令起点，以「独立解码链落在该起点」的确认数择优。"""
    for name, sva, _v, raw, _r in secs:
        if raw <= off < raw + _r:
            base_off, base_va = raw, sva
            break
    else:
        return None

    def off_of(va):
        return base_off + (va - base_va)

    va = base_va + (off - base_off)
    pe = prologue_entry(data, secs, va, maxback=0x2000)
    if pe is not None:
        for x in md.disasm(data[off_of(pe):off + 16], pe):
            xo = off_of(x.address)
            if xo <= off < xo + x.size:
                if xo + x.size >= off + 4:
                    return ins_text(x)
                break

    def chain_start(s, limit):
        out = []
        for x in md.disasm(data[s:limit], base_va + (s - base_off)):
            out.append(x)
            if len(out) >= 48 or x.address + x.size >= limit:
                break
        return out

    cands = {}
    for back in range(1, 40):
        s = off - back
        for x in chain_start(s, off + 16):
            xo = off_of(x.address)
            if xo <= off < xo + x.size:
                if xo + x.size >= off + 4:
                    cands[xo] = ins_text(x)
                break
    if not cands:
        return None

    def confirm(start):
        n = 0
        for back in range(1, 40):
            s = start - back
            for x in chain_start(s, start + 16):
                xo = off_of(x.address)
                if xo >= start:
                    if xo == start:
                        n += 1
                    break
        return n

    best = max(cands, key=lambda st: (confirm(st), -st))
    return cands[best]


def scan_imm_range(data, secs, lo, hi, decode_hits=True):
    """节内 imm32 落在 [lo,hi)（同一 64K 页）的全部命中：[(va, value, 指令文本|None)]。"""
    assert (lo >> 16) == ((hi - 1) >> 16)
    top = struct.pack("<H", (lo >> 16) & 0xFFFF)
    res = []
    for name, sva, _v, raw, rsize in secs:
        blob = data[raw:raw + rsize]
        k = blob.find(top)
        while k >= 0:
            if 2 <= k <= len(blob) - 2:
                v = struct.unpack_from("<I", blob, k - 2)[0]
                if lo <= v < hi:
                    txt = decode_hit(data, secs, raw + k - 2) if decode_hits else None
                    res.append((sva + k - 2, v, txt))
            k = blob.find(top, k + 1)
    return sorted(res)


def call_sites(data, secs, target):
    """E8/E9 rel32 → target 的调用站，多起点解码校验；返回 [(va, 'call'|'jmp')]。"""
    res = []
    for name, sva, _v, raw, rsize in secs:
        if name != ".text":
            continue
        blob = data[raw:raw + rsize]
        for op in (0xE8, 0xE9):
            k = blob.find(bytes([op]))
            while k >= 0:
                if k + 5 <= len(blob) and (sva + k + 5 + struct.unpack_from("<i", blob, k + 1)[0]) & 0xFFFFFFFF == target:
                    txt = decode_hit(data, secs, raw + k)
                    if txt and txt.startswith("call " if op == 0xE8 else "jmp "):
                        res.append((sva + k, "call" if op == 0xE8 else "jmp"))
                k = blob.find(bytes([op]), k + 1)
    return sorted(res)


def imm_refs(data, secs, value):
    """imm32==value 的 .text 全部命中：[(va, 指令文本|None)]。"""
    res = []
    for name, sva, _v, raw, rsize in secs:
        if name != ".text":
            continue
        blob = data[raw:raw + rsize]
        pat = struct.pack("<I", value)
        k = blob.find(pat)
        while k >= 0:
            res.append((sva + k, decode_hit(data, secs, raw + k)))
            k = blob.find(pat, k + 1)
    return sorted(res)


def part_s1_s4(gdata, gsecs, chk):
    # ---------- S1 核 ----------
    print("\n## S1 FUN_6f199400 核逐句（thiscall ecx=状态 {+0 值, +4 索引字}）")
    core = disasm(gdata, gsecs, 0x6F199400, 0x100)
    pins_check(chk, "S1", core, {
        0x6F19940B: "mov edx, dword ptr [eax + 4]",
        0x6F199433: "mov eax, dword ptr [eax]",
        0x6F19942D: "sub edx, 0xc",
        0x6F199430: "sub ecx, 4",
        0x6F19943A: "add ecx, 0xbc",
        0x6F199440: "sub esi, 0x18",
        0x6F199447: "add edx, 0xd4",
        0x6F19944D: "mov ebx, dword ptr [ecx + 0x6f964e48]",
        0x6F199453: "sub edi, 0x1c",
        0x6F19945A: "add esi, 0xec",
        0x6F199460: "mov eax, dword ptr [edx + 0x6f964e48]",
        0x6F199466: "rol ebx, 1",
        0x6F19946F: "add edi, 0xf4",
        0x6F199475: "mov eax, dword ptr [esi + 0x6f964e48]",
        0x6F19947B: "rol dword ptr [ebp - 4], 2",
        0x6F19947F: "rol eax, 3",
        0x6F199482: "xor eax, dword ptr [ebp - 4]",
        0x6F199485: "xor eax, dword ptr [edi + 0x6f964e48]",
        0x6F19948E: "xor eax, ebx",
        0x6F199498: "add ebx, eax",
        0x6F1994A6: "mov dword ptr [edx], ebx",
        0x6F1994AA: "mov dword ptr [edx + 4], ecx",
        0x6F1994B1: "ret",
    })
    tbl_reads = [ins_text(i) for i, _ in core if "0x6f964e48" in i.op_str]
    chk("S1 表读形", len(tbl_reads) == 4 and all(BYTE_FORM.search(t) for t in tbl_reads),
        "四处表读＝%s（位移寻址、无 *4 比例 ⇒ 索引字节直接当字节偏移）" % tbl_reads)
    adds = sorted(int(ins_text(i).split(", ")[1], 16) for i, _ in core
                  if i.mnemonic == "add" and re.match(r"^add e(ax|cx|dx|si|di), 0x", ins_text(i)))
    chk("S1 回绕常量", adds == [0xBC, 0xD4, 0xEC, 0xF4],
        "回绕加数＝%s（＝47/53/59/61×4 字节；b24/b16/b8/b0 对应 0xbc/0xd4/0xec/0xf4）" % ["0x%x" % a for a in adds])

    # ---------- S2 初始化体 ----------
    print("\n## S2 FUN_6f1ae7e0 初始化体（thiscall ecx=状态，栈参=seed，ret 4）")
    init = disasm(gdata, gsecs, 0x6F1AE7E0, 0x80)
    pins_check(chk, "S2", init, {
        0x6F1AE7E6: "mov edi, dword ptr [ebp + 8]",
        0x6F1AE7E9: "mov eax, 0x22b63cbf",
        0x6F1AE7F9: "imul eax, edx, 0x3b",
        0x6F1AE7FC: "mov dword ptr [ebx], edi",
        0x6F1AE800: "mov eax, 0x4325c53f",
        0x6F1AE80D: "imul eax, edx, 0x3d",
        0x6F1AE812: "mov eax, 0x3521cfb3",
        0x6F1AE82B: "imul eax, eax, 0x35",
        0x6F1AE830: "mov eax, 0xae4c415d",
        0x6F1AE848: "shl eax, 0x1a",
        0x6F1AE84E: "mov dword ptr [ebx + 4], esi",
        0x6F1AE854: "ret 4",
    })
    magic_ok = (0x4325C53F == (1 << 36) // 61 + 1 and 0x22B63CBF == (1 << 35) // 59 + 1
                and 0x3521CFB3 == (1 << 38) // 53 + 1 - (1 << 32) and 0xAE4C415D == (1 << 37) // 47 + 1)
    div_ok = True
    ns = list(range(0, 4096)) + [2 ** 31 - 1, 2 ** 31, 2 ** 32 - 1, 0x80000001]
    for d, mg, sh in ((61, 0x4325C53F, 4), (59, 0x22B63CBF, 3), (47, 0xAE4C415D, 5)):
        div_ok = div_ok and all(((mg * n) >> (32 + sh)) == n // d for n in ns + [(2 ** 32 - 1) // d * d + k for k in range(d)])
    for n in ns + [(2 ** 32 - 1) // 53 * 53 + k for k in range(53)]:
        hi = (0x3521CFB3 * n) >> 32
        div_ok = div_ok and (((n - hi) >> 1) + hi) >> 5 == n // 53
    chk("S2 魔数域", magic_ok and div_ok,
        "四魔数＝⌊2^(32+s)/d⌋+1：0x4325c53f(s=4,d=61)、0x22b63cbf(s=3,d=59)、0x3521cfb3(加法形,d=53)、0xae4c415d(s=5,d=47)；整数复核 %d 个 n 全等于 n//d" % (
            4 * (len(ns) + 61) + len(ns) + 53))
    shifts = [ins_text(i) for i, _ in init if ins_text(i) in ("shl esi, 0xa", "shl ecx, 2", "shl ecx, 0x12", "shl eax, 0x1a")]
    chk("S2 字节打包", shifts == ["shl esi, 0xa", "shl ecx, 2", "shl ecx, 0x12", "shl eax, 0x1a"],
        "打包移位＝%s（b0=(seed %% 61)×4、b8=(seed %% 59)×4、b16=(seed %% 53)×4、b24=(seed %% 47)×4）" % shifts)

    # ---------- S3 表区字节扫 ----------
    print("\n## S3 表区字节扫（0x6f964e48 起逐词分类）")
    t = words(gdata, gsecs, TABLE, 272)
    print("    [ 0..63] " + " ".join("%08x" % v for v in t[:32]))
    print("            " + " ".join("%08x" % v for v in t[32:64]))
    print("    [64..95] " + " ".join("%08x" % v for v in t[64:96]))
    print("    [96..144]" + " " + " ".join("%08x" % v for v in t[96:145]))
    print("    [145..176]（CRC-32 表起）" + " ".join("%08x" % v for v in t[145:177]) + " …")
    sha244 = hashlib.sha256(struct.pack("<61I", *t[:61])).hexdigest()
    sha256b = hashlib.sha256(struct.pack("<64I", *t[:64])).hexdigest()
    print("    sha256(前 244B/61 词)=%s" % sha244)
    print("    sha256(前 256B/64 词)=%s" % sha256b)
    chk("S3 表头", cstr(gdata, gsecs, TABLE - 0x20) == "%s/0x%08X" and words(gdata, gsecs, TABLE - 4, 1)[0] == 0,
        "表头前＝格式串 0x6f964e28 \"%s/0x%08X\" 与零填充 0x6f964e44（.rdata 常量区）")
    chk("S3 E-0326 哈希", sha244 == "6f63efe3b2f5671f17cdaf261b0696182ded0927e787a30ab2da6e2ca1e67eed",
        "前 244B sha256 与 E-0326 事实④ 所载一致")
    ramp16 = [f32(v) for v in t[64:80]]
    chk("S3 +0x100 浮点坡道", t[64] == 0xBF800000 and all(x < y for x, y in zip(ramp16, ramp16[1:])) and ramp16[-1] == 1.0,
        "[0x6f964f48 起 16 个 f32 严格递增 -1.0→1.0（数据类型在此切换）")
    std = []
    for n in range(256):
        c = n
        for _b in range(8):
            c = (c >> 1) ^ (0xEDB88320 if c & 1 else 0)
        std.append(c)
    crc_at = [k for k in range(64, len(t) - 1) if t[k] == std[0] and t[k + 1] == std[1]]
    crc_ok = bool(crc_at) and t[crc_at[0]:] == std[:len(t) - crc_at[0]]
    chk("S3 CRC-32 表", crc_ok, "第 %s 词（0x%08x）起为标准 CRC-32（多项式 0xEDB88320）表前缀 %d 词 ⇒ E-0269 的 272 词 dump＝随机表 64 词＋浮点坡道 %d 词＋CRC-32 表 %d 词" % (
        crc_at[0] if crc_at else "?", TABLE + 4 * crc_at[0] if crc_at else 0, len(t) - crc_at[0] if crc_at else 0,
        crc_at[0] - 64 if crc_at else 0, len(t) - crc_at[0] if crc_at else 0))
    anchors = scan_imm_range(gdata, gsecs, TABLE, TABLE + 0x110, decode_hits=False)
    text_anchors = sorted(set(v for va, v, _ in anchors if va < 0x6F94E000))
    data_anchors = sorted(set((va, v) for va, v, _ in anchors if va >= 0x6F94E000 and va % 4 == 0))
    chk("S3 邻界锚点", text_anchors == [0x6F964E48, 0x6F964F48],
        "[0x6f964e48,0x6f964f58) 内 .text 引用的地址只有 %s（表基＋其后浮点坡道表基）；区间内部零引用；.rdata/.data 对齐指针命中 %d 处" % (
            ["0x%08x" % a for a in text_anchors], len(data_anchors)))
    refs = imm_refs(gdata, gsecs, TABLE)
    by_form = {}
    for va, txt in refs:
        key = re.sub(r"\[\w+ \+ 0x6f964e48\]", "[reg+T]", re.sub(r"\[\w+\*\d \+ 0x6f964e48\]", "[reg*n+T]", txt or "UNVALIDATED"))
        key = re.sub(r"^(\w+) (\w+), ", r"\1 ", key)
        by_form[key] = by_form.get(key, 0) + 1
    print("    表基 imm32 引用形（.text 全节 %d 处）：%s" % (len(refs), "；".join(
        "%s×%d" % kv for kv in sorted(by_form.items(), key=lambda kv: -kv[1]))))
    chk("S3 表基引用", len(refs) > 0 and all(txt for _, txt in refs), "表基 %d 处引用全部可解码" % len(refs))
    funcs = sorted(set(prologue_entry(gdata, gsecs, va) or 0 for va, _ in refs))
    print("    引用方函数入口：%s" % " ".join("0x%08x" % v for v in funcs))
    reach_ok, maxoff = True, 0
    for p, step, wrap in ((61, 0x1C, 0xF4), (59, 0x18, 0xEC), (53, 0x0C, 0xD4), (47, 0x04, 0xBC)):
        for r in range(p):
            x = r * 4
            for _ in range(3 * p):
                x -= step
                if x < 0:
                    x += wrap
                reach_ok = reach_ok and 0 <= x < wrap and x % 4 == 0
                maxoff = max(maxoff, x)
    chk("S3 可达上界", reach_ok and maxoff == 0xF0,
        "四计数器轨道（初值＝4 的倍数）全程＝4 的倍数且 < 回绕常量；最大偏移 0xf0、末字节 0xf3 ⇒ 核可达 61 词/244B（物理数组 64 词）")

    sb = disasm(gdata, gsecs, 0x6F1AF940, 0x120)
    pins_check(chk, "S3b 混合族取用", sb, {
        0x6F1AF99B: "and eax, 0xfc",
        0x6F1AF9A0: "mov esi, dword ptr [eax + 0x6f964e48]",
        0x6F1AF9AB: "and eax, 0xfc",
        0x6F1AF9B3: "mov eax, dword ptr [eax + 0x6f964e48]",
        0x6F1AF9C6: "and eax, 0xfc",
        0x6F1AF9CB: "mov eax, dword ptr [eax + 0x6f964e48]",
        0x6F1AF9C3: "and ecx, 0x3f",
        0x6F1AF9D5: "xor esi, dword ptr [ecx*4 + 0x6f964e48]",
    })
    chk("S3b 物理表长", words(gdata, gsecs, TABLE + 61 * 4, 1)[0] == t[61] and words(gdata, gsecs, TABLE + 63 * 4, 1)[0] == t[63],
        "0x6f1af940：`and ecx, 0x3f` 后 `[ecx*4 + 0x6f964e48]` ⇒ 下标域 [0,64) 全 64 词可取（含核不可达的第 61..63 词）；"
        "另有三处 `and eax, 0xfc` 后 `[eax + 0x6f964e48]` ⇒ 字节偏移域 {0,4,…,0xfc} ⇒ 物理表恰 64 词/256B，其后 0x6f964f48 起为浮点坡道表")
    scaled = {}
    for va, txt in refs:
        if txt and "*4 + 0x6f964e48" in txt:
            scaled.setdefault(prologue_entry(gdata, gsecs, va) or 0, []).append(va)
    family = [0x6F1AF940, 0x6F1AFF20, 0x6F1B0040, 0x6F1B0280, 0x6F1B07B0, 0x6F1B0D40, 0x6F1B0EE0, 0x6F1B13A0]
    chk("S3b 比例形归属", sorted(scaled) == family and not any(
        0x6F199400 <= v < 0x6F199500 or 0x6F1AE890 <= v < 0x6F1AE980 or 0x6F675FE0 <= v < 0x6F6760D0 for vs in scaled.values() for v in vs),
        "带 *4 比例的表读 %d 处全部落在混合/散列族 %s；核三副本（0x6f199400/0x6f1ae890/0x6f675fe0）零处带比例"
        "（0x6f1af850＝字节流密码：rng_init 局部状态后内联步进、字节位移表读，属核族）" % (
            sum(len(v) for v in scaled.values()), " ".join("0x%08x×%d" % (k, len(scaled[k])) for k in sorted(scaled))))

    # ---------- S4 同核三处副本 ----------
    print("\n## S4 同核三处副本的表读形一致（0x6f1ae890 批量形 / 0x6f675fe0 45 流补料）")
    fill = disasm(gdata, gsecs, 0x6F1AE890, 0x100)
    s45 = disasm(gdata, gsecs, 0x6F675FE0, 0x100)
    for label, body in (("0x6f199400", core), ("0x6f1ae890", fill), ("0x6f675fe0", s45)):
        forms = [ins_text(i) for i, _ in body if "0x6f964e48" in i.op_str]
        adds = sorted(int(ins_text(i).split(", ")[1], 16) for i, _ in body
                      if i.mnemonic == "add" and re.match(r"^add e(ax|cx|dx|si|di), 0x", ins_text(i)))
        chk("S4 %s" % label, len(forms) == 4 and all(BYTE_FORM.search(f) for f in forms) and adds == [0xBC, 0xD4, 0xEC, 0xF4],
            "四处表读＝%s；回绕加数＝%s" % (forms, ["0x%x" % a for a in adds]))
    chk("S4 批量形输出数组", at(fill, 0x6F1AE945) == "mov dword ptr [eax + ecx*4], ebx" and at(fill, 0x6F1AE952) == "jb 0x6f1ae8d5",
        "0x6f1ae890：`[eax + ecx*4]` 是输出数组 dst[i]（非表读）；循环到 count 止，末写回状态")
    return core, init, s45, fill


def part_s5_s8(gdata, gsecs, chk, s45):
    # ---------- S5 SetRandomSeed 通道 ----------
    print("\n## S5 SetRandomSeed@0x6f1f64b0 注册站与通道；0x6f675fe0（45 次循环）；0x6f675f30（流索引抽取）")
    reg = [(i, "") for i in decode(gdata, gsecs, 0x6F1EDB69, 0x18)]
    for i, _ in reg:
        print("    %08x  %-22s %s %s" % (i.address, i.bytes.hex(), i.mnemonic, i.op_str))
    pins_check(chk, "S5 注册站", reg, {
        0x6F1EDB69: "push 0x6f967900",
        0x6F1EDB6E: "mov edx, 0x6f96d40c",
        0x6F1EDB73: "mov ecx, 0x6f1f64b0",
        0x6F1EDB78: "call 0x6f7e3710",
    })
    chk("S5 名串", cstr(gdata, gsecs, 0x6F96D40C) == "SetRandomSeed" and cstr(gdata, gsecs, 0x6F967900) == "(I)V",
        "名串 0x6f96d40c=\"%s\"；签名串 0x6f967900=\"%s\"" % (cstr(gdata, gsecs, 0x6F96D40C), cstr(gdata, gsecs, 0x6F967900)))
    srs = disasm(gdata, gsecs, 0x6F1F64B0, 0x30)
    pins_check(chk, "S5", srs, {
        0x6F1F64B4: "mov esi, dword ptr [0x6fbc5fb0]",
        0x6F1F64BA: "mov ecx, esi",
        0x6F1F64BC: "push dword ptr [ebp + 8]",
        0x6F1F64BF: "call 0x6f1ae7e0",
        0x6F1F64C4: "mov ecx, esi",
        0x6F1F64C6: "call 0x6f199400",
        0x6F1F64CB: "mov ecx, eax",
        0x6F1F64CF: "jmp 0x6f675fe0",
    })
    nat = []
    if os.path.exists(NATIVES_TXT):
        with open(NATIVES_TXT, encoding="utf-8") as f:
            nat = [ln.split() for ln in f if any(k in ln for k in ("SetRandomSeed", "GetRandomInt", "GetRandomReal")) and "0x6f1" in ln]
    chk("S5 名表", sorted((r[2], r[3]) for r in nat) == [("GetRandomInt", "0x6f1e43e0"), ("GetRandomReal", "0x6f1e4420"), ("SetRandomSeed", "0x6f1f64b0")],
        "e0211-natives.txt：%s" % "；".join("%s=%s%s" % (r[2], r[3], r[4]) for r in nat))
    other = decode(gdata, gsecs, 0x6F1F6E30, 0x100)
    rng_refs = [ins_text(i) for i in other if any(k in i.op_str for k in ("0x6fbc5fb0", "0x6f1ae7e0", "0x6f675fe0", "0x6f199400"))]
    chk("S5 叙述地址", not rng_refs, "0x6f1f6e30 体内零处引用 RNG 四址（E-0328 §4.1 所记 0x6f1f6e30≠名表 0x6f1f64b0，属 U-M17 叙述 VA 出入）")
    pins_check(chk, "S5 45流", s45, {
        0x6F675FE9: "mov edi, ecx",
        0x6F675FEB: "mov ecx, 0xd",
        0x6F675FF0: "call 0x6f04efb0",
        0x6F675FF5: "push edi",
        0x6F675FF9: "mov eax, dword ptr [eax + 0x10]",
        0x6F675FFC: "mov esi, dword ptr [eax + 0xc]",
        0x6F675FFF: "call 0x6f1ae7e0",
        0x6F676004: "add esi, 4",
        0x6F676007: "mov dword ptr [ebp - 0xc], 0x2d",
        0x6F6760A2: "push ecx",
        0x6F6760A8: "call 0x6f1ae7e0",
        0x6F6760AD: "add ebx, 8",
        0x6F6760B0: "dec dword ptr [ebp - 0xc]",
        0x6F6760B6: "jne 0x6f676011",
        0x6F6760C2: "ret",
    })
    print("    ⇒ 基＝[[tls(13)+0x10]+0xc]，流 i＝基+4+i*8（{+0 值,+4 索引字}）；局部状态 init(首抽) 后每轮内联步进一次、以新值 init(流 i)，共 45 轮；裸 ret（fastcall 无栈参）")
    s30 = disasm(gdata, gsecs, 0x6F675F30, 0x30)
    pins_check(chk, "S5 流抽取", s30, {
        0x6F675F31: "mov esi, ecx",
        0x6F675F33: "mov ecx, 0xd",
        0x6F675F39: "mov edi, edx",
        0x6F675F3B: "call 0x6f04efb0",
        0x6F675F40: "lea ecx, [esi*8 + 4]",
        0x6F675F4A: "mov eax, dword ptr [eax + 0xc]",
        0x6F675F4D: "add ecx, eax",
        0x6F675F4F: "call 0x6f199400",
        0x6F675F54: "mul edi",
        0x6F675F57: "mov eax, edx",
    })
    print("    ⇒ stream_range_index(idx, n)＝(step(流 idx) × n) >> 32（无符号）")

    # ---------- S5b 引擎侧补料 ----------
    print("\n## S5b 引擎侧补料：开局初始化 0x6f280690 / 0x6f280340 → 存根 0x6f632270 → 0x6f675fe0")
    st = disasm(gdata, gsecs, 0x6F632270, 0xa)
    pins_check(chk, "S5b 存根", st, {0x6F632270: "call 0x6f675fe0", 0x6F632275: "jmp 0x6f656d90"})
    chk("S5b 存根尾", ins_text(decode(gdata, gsecs, 0x6F656D90, 4)[0]) == "ret", "0x6f656d90＝裸 ret ⇒ 存根 0x6f632270 等效 seed_45_streams(ecx) 后返回")
    site_a = [(i, "") for i in decode(gdata, gsecs, 0x6F280632, 0x20)]
    pins_check(chk, "S5b 站点A", site_a, {
        0x6F280632: "push dword ptr [ebp - 0x1c8]",
        0x6F280638: "mov ecx, dword ptr [0x6fbc5fb0]",
        0x6F28063E: "call 0x6f1ae7e0",
        0x6F280643: "mov ecx, dword ptr [ebp - 0x1c8]",
        0x6F280649: "call 0x6f632270",
    })
    site_b = [(i, "") for i in decode(gdata, gsecs, 0x6F280F94, 0x40)]
    pins_check(chk, "S5b 站点B", site_b, {
        0x6F280F94: "mov eax, dword ptr [ecx + 0x30]",
        0x6F280F97: "mov ecx, dword ptr [0x6fbc5fb0]",
        0x6F280F9D: "test dword ptr [eax + 0x38], 0x8000",
        0x6F280FA4: "jbe 0x6f280fb7",
        0x6F280FA6: "push 0x77617233",
        0x6F280FAB: "call 0x6f1ae7e0",
        0x6F280FB0: "mov ecx, 0x77617233",
        0x6F280FB5: "jmp 0x6f280fc5",
        0x6F280FB7: "mov esi, dword ptr [ebp - 0x3c50]",
        0x6F280FBD: "push esi",
        0x6F280FBE: "call 0x6f1ae7e0",
        0x6F280FC3: "mov ecx, esi",
        0x6F280FC5: "call 0x6f632270",
    })
    chk("S5b 定值种子", struct.pack("<I", 0x77617233) == b"3raw" and bytes(reversed(struct.pack("<I", 0x77617233))) == b"war3",
        "定值种子 0x77617233 的小端字节序＝b\"3raw\"，FourCC 大端读法＝'war3'")
    acc = [(i, "") for i in decode(gdata, gsecs, 0x6F2807E9, 0x2c0)]
    pins_check(chk, "S5b 种子累加器", acc, {
        0x6F2807EF: "mov dword ptr [ebp - 0x3c50], 0",
        0x6F280931: "call 0x6f27f870",
        0x6F280954: "mov eax, dword ptr [ebp - 0x3ca8]",
        0x6F28095A: "xor eax, dword ptr [ebp - 0x3c50]",
        0x6F280960: "rol eax, 3",
        0x6F280963: "mov dword ptr [ebp - 0x3c50], eax",
        0x6F280A7E: "push dword ptr [ebp - 0x3c50]",
        0x6F280A8A: "call 0x6f1ae7e0",
    })
    c_stub, c_a, c_b = (call_sites(gdata, gsecs, a) for a in (0x6F632270, 0x6F280340, 0x6F280690))
    chk("S5b 调用链", c_stub == [(0x6F280649, "call"), (0x6F280FC5, "call")] and c_a == [(0x6F284A74, "call")] and c_b == [(0x6F285022, "call")]
        and not call_sites(gdata, gsecs, 0x6F2848D0) and not call_sites(gdata, gsecs, 0x6F284EA0),
        "0x6f632270←{0x6f280649（函数 0x6f280340）, 0x6f280fc5（函数 0x6f280690）}；0x6f280340←0x6f284a74（函数 0x6f2848d0）；"
        "0x6f280690←0x6f285022（函数 0x6f284ea0，条件 [edi+0x10]==0）；0x6f2848d0/0x6f284ea0 的 E8/E9 直调零站（疑虚表派发，未追）")
    print("    ⇒ 站点B（开局初始化 0x6f280690 末段）：地图旗 [[host+0x30]+0x38] 位 0x8000 置位 ⇒ 种子＝定值 0x77617233；否则种子＝局部累加器 [ebp-0x3c50]"
          "（0x6f2807ef 清零；每轮 acc＝rol(acc ^ [ebp-0x3ca8], 3)；本轮取值经 0x6f27f870/0x6f04d4f0 自数据读出器读 4 字节——块的来源与取值语义未追）")
    print("    ⇒ 两站点同形：rng_init(JASS 单例, 种子)（首抽不消耗）→ ecx=种子 → seed_45_streams(种子)；与 SetRandomSeed 的差别＝后者以 JASS 首抽值给 45 流补料")

    # ---------- S6 状态指针 ----------
    print("\n## S6 状态指针：TLS 访问器、CIpse 创建/销毁链、种子常量")
    imp = imports(gdata, gsecs)
    tls = disasm(gdata, gsecs, 0x6F04EFB0, 0x20)
    tget, tlast = imp.get(0x6F94E2F4, ("?", "?")), imp.get(0x6F94E198, ("?", "?"))
    pins_check(chk, "S6 TLS", tls, {
        0x6F04EFB3: "mov ecx, dword ptr [0x6fbb8628]",
        0x6F04EFB9: "call 0x6f158a30",
        0x6F04EFC2: "mov eax, dword ptr [eax + esi*4]",
    })
    tvi = decode(gdata, gsecs, 0x6F158A30, 0x30)
    chk("S6 TlsGetValue", any(ins_text(i) == "call dword ptr [0x6f94e2f4]" for i in tvi)
        and any(ins_text(i) == "call dword ptr [0x6f94e198]" for i in tvi) and tget == ("KERNEL32.dll", "TlsGetValue"),
        "0x6f158a30：call [0x6f94e2f4]=%s!%s；call [0x6f94e198]=%s!%s ⇒ tls(slot)＝[TlsGetValue([0x6fbb8628])[slot]]（每线程一份）" % (
            tget[0], tget[1], tlast[0], tlast[1]))
    crt = disasm(gdata, gsecs, 0x6F031CE0, 0x100)
    pins_check(chk, "S6 种子", crt, {
        0x6F031D07: "mov edi, ecx",
        0x6F031D09: "mov ecx, 0x69707365",
        0x6F031D0E: "call 0x6f0337f0",
    })
    alloc = disasm(gdata, gsecs, 0x6F0337F0, 0xa0)
    pins_check(chk, "S6 alloc", alloc, {
        0x6F033819: "push 8",
        0x6F033825: "push 0x978",
        0x6F03382A: "call 0x6f120628",
        0x6F033840: "push esi",
        0x6F033843: "call 0x6f103d60",
        0x6F033861: "call 0x6f105930",
        0x6F033875: "mov dword ptr [0x6fbc5fb0], esi",
    })
    ctor = disasm(gdata, gsecs, 0x6F103D60, 0x40)
    pins_check(chk, "S6 ctor", ctor, {
        0x6F103D87: "mov edi, ecx",
        0x6F103D8C: "push dword ptr [ebp + 8]",
        0x6F103D8F: "call 0x6f1ae7e0",
    })
    print("    ⇒ 0x6f031ce0 以常量 0x69707365（小端字节 \"espi\"＝类名 CIpse 的 FourCC 'ipse'）调 alloc_new；alloc_new 分配 0x978B→ctor(this, 0x69707365)→旧对象析构释放→[0x6fbc5fb0]=新对象；ctor 首段 rng_init(this, 入参)")
    writers = [(va, txt) for va, txt in imm_refs(gdata, gsecs, SINGLETON) if txt and txt.startswith("mov dword ptr [0x6fbc5fb0], ")]
    chk("S6 单例写方", [(v, t) for v, t in writers] == [
        (0x6F032583, "mov dword ptr [0x6fbc5fb0], 0"), (0x6F033877, "mov dword ptr [0x6fbc5fb0], esi"),
        (0x6F036172, "mov dword ptr [0x6fbc5fb0], 0"), (0x6F036D66, "mov dword ptr [0x6fbc5fb0], edi")],
        "写 [0x6fbc5fb0] 共 %d 处：%s" % (len(writers), "；".join("0x%08x %s" % w for w in writers)))
    ca, cs, cc = (call_sites(gdata, gsecs, a) for a in (0x6F0337F0, 0x6F031CE0, 0x6F103D60))
    chk("S6 调用链", [hex(v) for v, _ in ca] == ["0x6f031d0e"] and [hex(v) for v, _ in cs] == ["0x6f02cfbd", "0x6f0361e8"]
        and [hex(v) for v, _ in cc] == ["0x6f033843"],
        "alloc_new←0x6f031d0e；create_session←{0x6f02cfbd（0x6f02cf00 Agile mgr ctor，E-0231/E-0239）, 0x6f0361e8（0x6f035f30 重建支）}；ctor←0x6f033843 唯一")
    d1 = decode(gdata, gsecs, 0x6F032560, 0x30)
    d2 = decode(gdata, gsecs, 0x6F036D40, 0x30)
    chk("S6 销毁/挂接", any(ins_text(i) == "mov dword ptr [0x6fbc5fb0], 0" for i in d1) and any(ins_text(i) == "mov dword ptr [0x6fbc5fb0], edi" for i in d2)
        and any(ins_text(i) == "mov edi, ecx" for i in d2) and not call_sites(gdata, gsecs, 0x6F036D40),
        "0x6f032560＝析构后清零；0x6f036d40＝析构旧对象后挂入 ecx 实参（E8/E9 直调零站）")

    # ---------- S6b JASS 流状态的只读取用（状态哈希） ----------
    print("\n## S6b JASS 流状态的只读取用：0x6f30d9c0 → 0x6f3131a0（状态 8 字节逐字节混入累加器）")
    hs = disasm(gdata, gsecs, 0x6F3131A0, 0xd0)
    pins_check(chk, "S6b 状态哈希", hs, {
        0x6F3131A9: "mov edi, ecx",
        0x6F3131AB: "mov dword ptr [ebp - 4], edx",
        0x6F3131AE: "mov ebx, dword ptr [edi]",
        0x6F3131C3: "imul eax, esi, 0x7a2d",
        0x6F3131FF: "mov eax, dword ptr [edi + 4]",
        0x6F313256: "mov dword ptr [edi], eax",
    })
    stores = sorted(ins_text(i) for i, _ in hs if i.mnemonic in ("mov", "add") and i.op_str.startswith("dword ptr ["))
    chk("S6b 只读", not any(i.mnemonic == "call" for i, _ in hs) and stores == sorted([
        "mov dword ptr [ebp - 4], edx", "mov dword ptr [ebp - 8], eax", "mov dword ptr [esi], edx", "add dword ptr [esi], eax",
        "mov dword ptr [esi], edx", "mov dword ptr [edi], eax"]) and [ins_text(i) for i, _ in hs if "+ 4]" in i.op_str] == ["mov eax, dword ptr [edi + 4]"],
        "0x6f3131a0：零 call（不步进）；对状态 +4 的唯一访存＝读；全部写指令 6 条只落 [esi]/[edi]（esi＝edx 入参累加器；edi 在 0x6f313215 改指 [ebp-4] 累加器后才有写）⇒ 对 RNG 状态纯读")
    h8 = [(i, "") for i in decode(gdata, gsecs, 0x6F30D9C0, 0x90)]
    pins_check(chk, "S6b 取用站", h8, {
        0x6F30D9E1: "mov edi, dword ptr [0x6fbc5fb0]",
        0x6F30D9F3: "call 0x6f1ae7e0",
        0x6F30D9FE: "call 0x6f3131a0",
        0x6F30DA3B: "mov ecx, edi",
        0x6F30DA3D: "call 0x6f3131a0",
    })
    chk("S6b 取用站 xref", not call_sites(gdata, gsecs, 0x6F30D9C0) and not imm_refs(gdata, gsecs, 0x6F30D9C0) and [
        hex(v) for v, _ in call_sites(gdata, gsecs, 0x6F3131A0)] == ["0x6f30d9fe", "0x6f30da1d", "0x6f30da33", "0x6f30da3d", "0x6f31313c"],
        "0x6f30d9c0：E8/E9 直调零站、.text 无 imm32 取址（疑虚表派发或死码，未追）；0x6f3131a0←0x6f30d9c0×4＋0x6f3130c0×1")
    print("    ⇒ 0x6f30d9c0 把三个局部状态（init(0x6f025d00 取值)／init([esi+0x40] 或 [esi+0x1c])／init([esi+0x50])，esi=[0x6fbe40a4]）"
          "与 JASS 单例状态依次经 0x6f3131a0 混入累加器 [ebp-4] 并返回——JASS 流状态的只读快照参与某校验/指纹；语义名未追")

    # ---------- S7 包装 ----------
    print("\n## S7 GetRandomInt 0x6f1e43e0 / GetRandomReal 0x6f1e4420 包装 asm")
    gri = disasm(gdata, gsecs, 0x6F1E43E0, 0x40, stop_ret=False)
    grr = disasm(gdata, gsecs, 0x6F1E4420, 0xb0, stop_ret=False)
    pins_check(chk, "S7 Int", gri, {
        0x6F1E43E3: "mov eax, dword ptr [ebp + 0xc]",
        0x6F1E43E7: "mov edi, dword ptr [ebp + 8]",
        0x6F1E43EA: "cmp edi, eax",
        0x6F1E43EE: "mov eax, edi",
        0x6F1E43F6: "jle 0x6f1e43fe",
        0x6F1E43F8: "mov esi, edi",
        0x6F1E43FA: "sub esi, eax",
        0x6F1E43FE: "mov esi, eax",
        0x6F1E4400: "sub esi, edi",
        0x6F1E4402: "mov ecx, dword ptr [0x6fbc5fb0]",
        0x6F1E4408: "inc esi",
        0x6F1E4409: "call 0x6f199400",
        0x6F1E440E: "mul esi",
        0x6F1E4411: "lea eax, [edi + edx]",
    })
    chk("S7 Int 等值臂", not any(0x6F1E43EC <= i.address < 0x6F1E43F3 and i.mnemonic == "call" for i, _ in gri),
        "a==b 臂（0x6f1e43ee..f2）直接返回 a，不步进；主臂基址＝EDI＝首参")
    pins_check(chk, "S7 Real", grr, {
        0x6F1E4427: "mov esi, dword ptr [ebp + 8]",
        0x6F1E442E: "mov edi, dword ptr [ebp + 0xc]",
        0x6F1E4431: "mov edx, esi",
        0x6F1E4434: "call 0x6f0528b0",
        0x6F1E4443: "and ecx, 0x7fffffff",
        0x6F1E444C: "comiss xmm0, dword ptr [ebp - 4]",
        0x6F1E4450: "jbe 0x6f1e445a",
        0x6F1E4452: "mov eax, dword ptr [esi]",
        0x6F1E445E: "comiss xmm0, dword ptr [edi]",
        0x6F1E4461: "jbe 0x6f1e446b",
        0x6F1E4471: "call 0x6f0528b0",
        0x6F1E4476: "mov ecx, dword ptr [0x6fbc5fb0]",
        0x6F1E447E: "mov dword ptr [ebp - 0xc], eax",
        0x6F1E4481: "call 0x6f199400",
        0x6F1E4486: "and eax, 0x7fffff",
        0x6F1E448B: "lea edx, [ebp - 4]",
        0x6F1E448E: "or eax, 0x3f800000",
        0x6F1E4493: "lea ecx, [ebp - 8]",
        0x6F1E4496: "push 0x6fbb81d0",
        0x6F1E449B: "mov dword ptr [ebp - 4], eax",
        0x6F1E449E: "call 0x6f0529d0",
        0x6F1E44A7: "lea edx, [ebp - 0xc]",
        0x6F1E44AD: "call 0x6f0527e0",
        0x6F1E44B3: "mov edx, esi",
        0x6F1E44B8: "call 0x6f0529d0",
        0x6F1E44BF: "mov eax, dword ptr [eax]",
    })
    chk("S7 Real 基址", at(grr, 0x6F1E44B3) == "mov edx, esi" and at(grr, 0x6F1E4427) == "mov esi, dword ptr [ebp + 8]",
        "末次软加（soft_add）的基址实参＝ESI＝首参指针（与两参大小序无关）⇒ 结果＝*首参＋|*b−*a|×u")
    chk("S7 Real 退化门", words(gdata, gsecs, 0x6FB59468, 1)[0] == 0x3456BF95,
        "退化门常数 [0x6fb59468]=0x3456bf95（%r）：|*a−*b| 小于它 ⇒ 返 *首参、不步进" % f32(0x3456BF95))

    # ---------- S8 CRT 初始化器 ----------
    print("\n## S8 CRT 静态初始化器（文件镜像为零；值＝int_to_f32(N)）")
    ini = [ins_text(i) for i in decode(gdata, gsecs, 0x6F001D80, 16)[:3]]
    chk("S8", ini == ["or edx, 0xffffffff", "mov ecx, 0x6fbb81d0", "jmp 0x6f053b90"],
        "0x6f001d80：or edx,-1；mov ecx,&[0x6fbb81d0]；jmp int_to_f32 ⇒ 运行期 [0x6fbb81d0]=−1.0f；该槽在 .data 虚长部（文件镜像无此地址＝BSS 零）")
    return gri, grr


def walk_strings(o):
    if isinstance(o, dict):
        for v in o.values():
            yield from walk_strings(v)
    elif isinstance(o, list):
        for v in o:
            yield from walk_strings(v)
    elif isinstance(o, str):
        yield o


def jass_draw_sites(gdata, secs):
    """取 [0x6fbc5fb0]（mov reg,[imm] 或 push [imm] 精确编码）后 16 条内 call rng_step / rand_threshold 的站点。"""
    res = []
    for name, sva, _v, raw, rsize in secs:
        if name != ".text":
            continue
        blob = gdata[raw:raw + rsize]
        pat = struct.pack("<I", SINGLETON)
        k = blob.find(pat)
        while k >= 0:
            if gdata[raw + k - 2] == 0x8B and (gdata[raw + k - 1] & 0xC7) == 0x05:
                reg = REGS[(gdata[raw + k - 1] >> 3) & 7]
                form, start = "mov %s,[0x6fbc5fb0]" % reg, sva + k + 4
            elif gdata[raw + k - 2:raw + k] == b"\xff\x35":
                reg, form, start = None, "push [0x6fbc5fb0]", sva + k + 4
            else:
                reg = form = None
                start = 0
            if form:
                for x in decode(gdata, secs, start, 96)[:16]:
                    if x.mnemonic == "call" and x.op_str in ("0x6f199400", "0x6f8806a0"):
                        res.append((sva + k - 2, form, "call " + x.op_str))
                        break
                    if x.mnemonic == "jmp" and x.op_str.startswith("0x"):
                        break
            k = blob.find(pat, k + 1)
    return sorted(res)


def part_s9_s10(gdata, gsecs, chk):
    print("\n## S9 xref 普查（E8/E9 rel32 全 .text 字节扫描＋多起点解码校验）")

    def show(label, target):
        cs = call_sites(gdata, gsecs, target)
        print("    %s 0x%08x：%d 处＝%s" % (label, target, len(cs), " ".join(
            "0x%08x%s" % (v, "" if k == "call" else "(jmp)") for v, k in cs)))
        return cs

    cs_step = show("rng_step", 0x6F199400)
    cs_init = show("rng_init", 0x6F1AE7E0)
    cs_45 = show("seed_45_streams", 0x6F675FE0)
    show("stream_range_index", 0x6F675F30)
    cs_thr = show("rand_threshold", 0x6F8806A0)
    chk("S9 seed_45_streams 调用站", cs_45 == [(0x6F1F64CF, "jmp"), (0x6F632270, "call")],
        "0x6f675fe0 直达站 2 处：SetRandomSeed 尾跳 0x6f1f64cf（JMP）＋存根 0x6f632270（CALL；见 S5b 引擎侧补料）")
    chk("S9 rand_threshold 调用站", [hex(v) for v, _ in cs_thr] == [
        "0x6f222898", "0x6f222988", "0x6f22f6dd", "0x6f57d982", "0x6f636a73", "0x6f636ab2", "0x6f675fbe"],
        "rand_threshold 7 站：0x6f222820/0x6f222910/0x6f57d920/0x6f636960 压 JASS 单例；0x6f22f6c0 用成员 rng（ecx 实参）；0x6f675f70 用 TLS 流")
    sites = jass_draw_sites(gdata, gsecs)
    for va, form, tgt in sites:
        pe = prologue_entry(gdata, gsecs, va) or 0
        print("    0x%08x  %-26s → %s  （函数 0x%08x）" % (va, form, tgt, pe))
    chk("S9 JASS 流取用站", sites == [
        (0x6F1CC3DA, "mov ecx,[0x6fbc5fb0]", "call 0x6f199400"),
        (0x6F1E4402, "mov ecx,[0x6fbc5fb0]", "call 0x6f199400"),
        (0x6F1E4476, "mov ecx,[0x6fbc5fb0]", "call 0x6f199400"),
        (0x6F1F64B4, "mov esi,[0x6fbc5fb0]", "call 0x6f199400"),
        (0x6F222875, "push [0x6fbc5fb0]", "call 0x6f8806a0"),
        (0x6F222965, "push [0x6fbc5fb0]", "call 0x6f8806a0"),
        (0x6F26C8A0, "mov ecx,[0x6fbc5fb0]", "call 0x6f199400"),
        (0x6F57D95D, "push [0x6fbc5fb0]", "call 0x6f8806a0"),
        (0x6F636A4E, "push [0x6fbc5fb0]", "call 0x6f8806a0"),
        (0x6F636A95, "push [0x6fbc5fb0]", "call 0x6f8806a0"),
        (0x6F770CB2, "mov ecx,[0x6fbc5fb0]", "call 0x6f199400"),
    ], "JASS 单例直接取用并步进 RNG 的站点 %d 处/10 函数（判据：取值后 16 条内 call rng_step 或 rand_threshold；窗口启发式，经指针转传的间接取用不在此列——非穷尽，不作负结论）" % len(sites))
    init_entries = {}
    for v, _k in cs_init:
        pe = prologue_entry(gdata, gsecs, v)
        init_entries.setdefault(pe or 0, []).append(v)
    print("    rng_init 调用站按函数：%s" % "；".join(
        "0x%08x×%d" % (pe, len(vs)) for pe, vs in sorted(init_entries.items())))
    step_entries = {}
    for v, _k in cs_step:
        pe = prologue_entry(gdata, gsecs, v)
        step_entries.setdefault(pe or 0, []).append(v)
    print("    rng_step 调用站按函数（%d 函数）：%s" % (len(step_entries), "；".join(
        "0x%08x×%d" % (pe, len(vs)) for pe, vs in sorted(step_entries.items()))))
    chk("S9 rng_init 调用站", [hex(v) for v, _ in cs_init] == [
        "0x6f005567", "0x6f005597", "0x6f00560a", "0x6f008e37", "0x6f009667", "0x6f019207", "0x6f0f8a8e", "0x6f0f8ab9",
        "0x6f0f9133", "0x6f103d8f", "0x6f19cb03", "0x6f19cc45", "0x6f19cce3", "0x6f19ce36", "0x6f1ae871", "0x6f1af862",
        "0x6f1f64bf", "0x6f28063e", "0x6f280a8a", "0x6f280fab", "0x6f280fbe", "0x6f30d9f3", "0x6f30da12", "0x6f30da28",
        "0x6f339e8e", "0x6f382d3b", "0x6f63f104", "0x6f6431a7", "0x6f649942", "0x6f675fff", "0x6f6760a8", "0x6f87ba15",
        "0x6f87baae", "0x6f88072a"], "rng_init 全部 %d 调用站（多实例：CRT 静态对象、粒子发射器、各域对象、CIpse ctor、SetRandomSeed、45 流补料）" % len(cs_init))

    print("\n## S10 在档 Ghidra 伪码读法核对（raw：out-20261117042954-ev-p2-melee71-e-round2-zlzy.json，E-0253 §7 出处）")
    pseudo = None
    if os.path.exists(RAW_E0253):
        with open(RAW_E0253, encoding="utf-8") as f:
            cands = [s for s in walk_strings(json.load(f)) if "\nint FUN_6f199400(void)" in s and "in_ECX" in s]
            if cands:
                pseudo = min(cands, key=len)
    chk("S10 伪码在档", pseudo is not None, "raw 内取到 FUN_6f199400 伪码（%d 字符）" % (len(pseudo) if pseudo else 0))
    if pseudo:
        lines = [ln.strip() for ln in pseudo.splitlines() if "DAT_6f964e48" in ln]
        for ln in lines:
            print("    伪码原文｜" + ln)
        vs = sorted(set(re.findall(r"&DAT_6f964e48 \+ (\w+)\)", pseudo)))
        n_addr = pseudo.count("(&DAT_6f964e48 + ")
        n_idx = pseudo.count("DAT_6f964e48[")
        chk("S10 表读原文形", vs == ["iVar2", "uVar3", "uVar4", "uVar7"] and n_addr == 7 and n_idx == 0,
            "四处表读（%d 变量/%d 处文本）全部写作 `*(uint *)(&DAT_6f964e48 + uVar)`（取数组符号地址再加字节偏移），`DAT_6f964e48[` 元素下标形 %d 处" % (
                len(vs), n_addr, n_idx))
        roles = [
            ("uVar7", " << 3 |", "rol3"), ("uVar4", " << 2 |", "rol2"), ("uVar3", " ^", "plain"), ("iVar2", " << 1 |", "rol1"),
        ]
        joined = " ".join(lines)
        chk("S10 角色映射", all(("&DAT_6f964e48 + %s)%s" % (v, suffix)) in joined for v, suffix, _ in roles),
            "rol3←uVar7(b8) rol2←uVar4(b16) plain←uVar3(b0) rol1←iVar2(b24)（E-0253 §7 角色与旋转量读对）")
        wrap_lines = [ln.strip() for ln in pseudo.splitlines() if "+ 0x" in ln and ("iVar2 = " in ln or "uVar" in ln and "+ 0x" in ln)]
        chk("S10 回绕原文形", "+ 0xb8;" in pseudo and "+ 200;" in pseudo and "+ 0xd4;" in pseudo and "+ 0xd8;" in pseudo,
            "回绕原文＝原值 + {0xb8,200,0xd4,0xd8}（＝模数−步长：0xbc−4/0xd4−0xc/0xec−0x18/0xf4−0x1c），单位随表读为字节")
        print("    ⇒ 读法裁定：`&DAT + u` 是「数组符号地址＋字节偏移」，被读成「dword 元素下标」即错在此一步（由回绕常量推出「≥244 项」实为 ≥244 字节＝61 词）")


def main():
    gdata = open(GAME_DLL, "rb").read()
    gsha = hashlib.sha256(gdata).hexdigest()
    results = []

    def chk(vid, ok, msg):
        results.append(bool(ok))
        print("  [%s] %s  %s" % ("PASS" if ok else "FAIL", vid, msg))

    gbase, gsecs = sections(gdata)
    print("Game.dll  size=%d sha256=%s ImageBase=0x%08x" % (len(gdata), gsha, gbase))
    chk("S0", gsha == GAME_SHA256, "Game.dll sha256 与基线一致" if gsha == GAME_SHA256 else "sha256 不符")

    core, init, s45, fill = part_s1_s4(gdata, gsecs, chk)
    gri, grr = part_s5_s8(gdata, gsecs, chk, s45)
    part_s9_s10(gdata, gsecs, chk)

    n_ok = sum(results)
    print("\n== 合计 %d/%d" % (n_ok, len(results)))
    return n_ok == len(results)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
