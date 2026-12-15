# probe_tga_loader_head_parse.py -- 平台线 TGA 装载域·头解析宿主三轮探针（2026-12-15 平台线续棒三轮）：
#   目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
#   承 probe_tga_loader_alpha_host/dispatch_arms 两轮沿留①头解析上游铺面。定谳面：
#   ① FUN_6f055090（123 条全形）＝头解析宿主＝**[this+8] 起 TGA 头 18 字节直通镜像**：
#      FUN_6f054aa0(this) 复位→Storm!267（thunk 0x6f120604）流接入→读 18 字节头入 [this+8..0x19]
#      （+8 id 长度/+9 色映射类型/+0xA imgtype/+0xB 首索引 origin w/+0xD 表长 w/+0xF 项深/
#       +0x14 w/+0x16 h/+0x18 bpp/+0x19 desc）→id 段跳过（分配 @tga.cpp:0x44→[this+0x1C]）→
#      色映射类型门（>1 报错 0xf7200080；==0→[this+0x40]=0；==1→色映射表装载 @tga.cpp:0x51：
#      项字节=ceil(min(项深/3,8)×3/8)×表长→分配→[this+0x40]→读表）→尾段「bpp==24∧desc 低4位==8」
#      矛盾头归一（报错 0x8720012e＋清声明，与 FUN_6f055540 0x8720012d 对偶族）→返 1。
#   ② FUN_6f054ed0（13 条全形）＝像素 buffer 指针 getter＝**bpp==0x20 自证门**（非 0x20→报错
#      0xf720007d 返 0；装载核尾段 bpp:=0x20 的消费侧闭环；0xf720007d 与 FUN_6f055a20 失败码复用）。
#   ③ FUN_6f054aa0（30 条全形）＝上下文复位体：free buffer @tga.cpp:0x1c→[esi+4]=0→流句柄
#      Storm!280 候选释放（thunk 0x6f1205e0）→[esi]=0→FUN_6f055600 内部复位（沿留微项）→
#      free 色映射表 @tga.cpp:0x22→[esi+0x40]=0。
#   ④ caller 普查：FUN_6f055090 恰 5 站 imm32 零＝0x6f02f9f0∈FUN_6f02f680/0x6f193d7d∈FUN_6f193d20
#      （e0252 在库「TGA 路→CTgaTexture 池」join）/0x6f1959e1∈FUN_6f195900/0x6f195d4c∈FUN_6f195b50/
#      0x6f6f0352∈FUN_6f6f0260；FUN_6f054ed0 恰 4 站 imm32 零＝0x6f02fa5a∈FUN_6f02f680（紧跟
#      24bpp 门站＝拷贝环前取指针·e0046-loader 伪码 join）/0x6f195a4a∈FUN_6f195900/
#      0x6f195bdf∈FUN_6f195b50/0x6f6f03cc∈FUN_6f6f0260。
#   ⑤ IAT 新钉：0x6f94e5a0=Storm!267（流接入候选）；0x6f1205e0/0x6f120604 两 thunk 动态解。
#   二轮勘正笔：FUN_6f0551e0 语义精化＝像素数据段文件偏移计算器（头 18＋id＋色映射段跳过），
#   其 [this+0xD]/[this+0xF]＝色映射表长/项深（头镜像域）非「宽/维度」。
#   用法：python -I probe_tga_loader_head_parse.py <Game.dll> [--check <基哈希文件>]
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    n = struct.unpack_from("<H", data, e + 6)[0]
    osz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + osz
    out = []
    for i in range(n):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode()
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def disasm(data, secs, va, nbytes):
    off = va2off(secs, va)
    code = data[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, va):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == "ret":
            nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def bytes_at(data, secs, va, n):
    off = va2off(secs, va)
    return data[off:off + n]


def e8e9_sites(data, secs, target):
    hits = []
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        blob = data[raw:raw + rsize]
        for op in (b"\xe8", b"\xe9"):
            i = blob.find(op)
            while i >= 0:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if sva + i + 5 + rel == target:
                    hits.append((sva + i, op.hex()))
                i = blob.find(op, i + 1)
    return hits


def imm32_refs(data, secs, target):
    needle = struct.pack("<I", target)
    refs = []
    for name, sva, vsize, raw, rsize in secs:
        blob = data[raw:raw + rsize]
        k = blob.find(needle)
        while k >= 0:
            refs.append((name, sva + k))
            k = blob.find(needle, k + 1)
    return refs


def iat_of(data, secs, base, slot):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 0x60 + 8)[0]
    off = va2off(secs, base + imp_rva)
    idx = 0
    while True:
        _, _, _, name_rva, thunk_rva = struct.unpack_from("<IIIII", data, off + idx * 20)
        if name_rva == 0:
            return None
        dll = data[va2off(secs, base + name_rva):va2off(secs, base + name_rva) + 64].split(b"\0")[0].decode("ascii", "replace")
        toff = va2off(secs, base + thunk_rva)
        j = 0
        while True:
            v = struct.unpack_from("<I", data, toff + j * 4)[0]
            if v == 0:
                break
            if base + thunk_rva + j * 4 == slot:
                if v & 0x80000000:
                    return "%s!ordinal %d" % (dll, v & 0xFFFF)
                noff = va2off(secs, base + v)
                return "%s!%s" % (dll, data[noff + 2:noff + 80].split(b"\0")[0].decode("ascii", "replace"))
            j += 1
        idx += 1


def thunk_slot(data, secs, va):
    b = bytes_at(data, secs, va, 6)
    if b[:2] == b"\xff\x25":
        return struct.unpack_from("<I", b, 2)[0]
    return None


def mnem(dis, addr):
    for a, _, m, o in dis:
        if a == addr:
            return "%s %s" % (m, o)
    return None


def main():
    path = sys.argv[1]
    check = "--check" in sys.argv[2:]
    data = open(path, "rb").read()
    base, secs = sections(data)
    out = []

    def emit(s):
        out.append(s)

    def expect(cond, label):
        emit(("PASS" if cond else "FAIL") + " " + label)
        return cond

    ok = True

    # ① FUN_6f055090 头解析宿主 123 条
    d090 = disasm(data, secs, 0x6F055090, 384)
    ok &= expect(len(d090) == 123, "FUN_6f055090 线性 123 条 (got %d)" % len(d090))
    ok &= expect(bytes_at(data, secs, 0x6F055090, 6).hex() == "558bec538bd9",
                 "FUN_6f055090 prologue 55 8B EC 53 8B D9")
    ok &= expect(mnem(d090, 0x6F055096) == "call 0x6f054aa0",
                 "复位体调用站 0x6f055096→FUN_6f054aa0")
    ok &= expect(mnem(d090, 0x6F05509F) == "call 0x6f120604",
                 "Storm!267 流接入站 0x6f05509f")
    ok &= expect(mnem(d090, 0x6F0550B2) == "push 0x12" and mnem(d090, 0x6F0550B4) == "lea esi, [ebx + 8]"
                 and mnem(d090, 0x6F0550BA) == "call 0x6f120724",
                 "18 字节头读入 [this+8] 三站")
    ok &= expect(mnem(d090, 0x6F0550C9) == "mov dword ptr [ebx + 0x1c], 0",
                 "id 段零长支 [this+0x1C]:=0")
    ok &= expect(mnem(d090, 0x6F0550D4) == "push 0x44" and mnem(d090, 0x6F0550EF) == "mov dword ptr [ebx + 0x1c], eax",
                 "id 块分配行号 0x44 + [this+0x1C] 写站")
    ok &= expect(mnem(d090, 0x6F0550FB) == "mov al, byte ptr [ebx + 9]"
                 and mnem(d090, 0x6F0550FE) == "cmp al, 1" and mnem(d090, 0x6F055102) == "push 0xf7200080",
                 "色映射类型门（>1 报错 0xf7200080）")
    ok &= expect(mnem(d090, 0x6F055118) == "mov dword ptr [ebx + 0x40], 0",
                 "无色映射支 [this+0x40]:=0")
    ok &= expect(mnem(d090, 0x6F055145) == "movzx ecx, word ptr [ebx + 0xd]"
                 and mnem(d090, 0x6F055149) == "push 0x51"
                 and mnem(d090, 0x6F055170) == "mov dword ptr [ebx + 0x40], esi"
                 and mnem(d090, 0x6F05519C) == "call 0x6f120724",
                 "色映射表装载四站（表长读/行号 0x51/[this+0x40] 写/读表）")
    ok &= expect(mnem(d090, 0x6F0551AA) == "cmp byte ptr [ebx + 0x18], 0x18"
                 and mnem(d090, 0x6F0551B5) == "and al, 0xf" and mnem(d090, 0x6F0551BB) == "and cl, 0xf0"
                 and mnem(d090, 0x6F0551BE) == "push 0x8720012e",
                 "bpp==24∧α==8 矛盾头归一四站（报错 0x8720012e）")
    ok &= expect(d090[-1][2] == "ret" and d090[-1][3] == "4", "FUN_6f055090 尾 ret 4（返 1）")

    # ② FUN_6f054ed0 getter 13 条
    ded0 = disasm(data, secs, 0x6F054ED0, 64)
    ok &= expect(len(ded0) == 13, "FUN_6f054ed0 线性 13 条 (got %d)" % len(ded0))
    ok &= expect(mnem(ded0, 0x6F054ED0) == "mov eax, dword ptr [ecx + 4]"
                 and mnem(ded0, 0x6F054ED7) == "push 0xf720007f",
                 "getter [ecx+4] 读 + 报错 0xf720007f")
    ok &= expect(mnem(ded0, 0x6F054EE4) == "cmp byte ptr [ecx + 0x18], 0x20"
                 and mnem(ded0, 0x6F054EEA) == "push 0xf720007d",
                 "bpp==0x20 自证门 + 报错 0xf720007d")

    # ③ FUN_6f054aa0 复位体 30 条
    daa0 = disasm(data, secs, 0x6F054AA0, 160)
    ok &= expect(len(daa0) == 30, "FUN_6f054aa0 线性 30 条 (got %d)" % len(daa0))
    ok &= expect(mnem(daa0, 0x6F054AAC) == "push 0x1c" and mnem(daa0, 0x6F054AB4) == "call 0x6f1205ce",
                 "buffer free @tga.cpp:0x1c 双站")
    ok &= expect(mnem(daa0, 0x6F054AC7) == "call 0x6f1205e0",
                 "流句柄释放站 0x6f054ac7（Storm!280 候选 thunk）")
    ok &= expect(mnem(daa0, 0x6F054AD4) == "call 0x6f055600",
                 "内部复位延伸站 0x6f054d4→FUN_6f055600（沿留微项）")
    ok &= expect(mnem(daa0, 0x6F054AE2) == "push 0x22" and mnem(daa0, 0x6F054AEA) == "call 0x6f1205ce"
                 and mnem(daa0, 0x6F054AEF) == "mov dword ptr [esi + 0x40], 0",
                 "色映射表 free @tga.cpp:0x22 + 清站")

    # ④ caller 普查
    s090 = e8e9_sites(data, secs, 0x6F055090)
    ok &= expect(sorted(a for a, _ in s090) == [0x6F02F9F0, 0x6F193D7D, 0x6F1959E1, 0x6F195D4C, 0x6F6F0352]
                 and all(op == "e8" for _, op in s090),
                 "FUN_6f055090 E8 恰 5 站（含 e0252 在库 FUN_6f193d20 join）")
    ok &= expect(imm32_refs(data, secs, 0x6F055090) == [], "FUN_6f055090 imm32 零")
    sed0 = e8e9_sites(data, secs, 0x6F054ED0)
    ok &= expect(sorted(a for a, _ in sed0) == [0x6F02FA5A, 0x6F195A4A, 0x6F195BDF, 0x6F6F03CC]
                 and all(op == "e8" for _, op in sed0),
                 "FUN_6f054ed0 E8 恰 4 站（0x6f02fa5a 拷贝环前取指针 join）")
    ok &= expect(imm32_refs(data, secs, 0x6F054ED0) == [], "FUN_6f054ed0 imm32 零")

    # ⑤ thunk/IAT
    slot_ed0 = thunk_slot(data, secs, 0x6F1205E0)
    ok &= expect(slot_ed0 is not None and iat_of(data, secs, base, slot_ed0) == "Storm.dll!ordinal 253",
                 "thunk 0x6f1205e0 → Storm!253（流关闭候选·新观察序号）(got %s)"
                 % (iat_of(data, secs, base, slot_ed0) if slot_ed0 else "非 thunk"))
    slot_604 = thunk_slot(data, secs, 0x6F120604)
    ok &= expect(slot_604 == 0x6F94E5A0 and iat_of(data, secs, base, 0x6F94E5A0) == "Storm.dll!ordinal 267",
                 "thunk 0x6f120604 → IAT 0x6f94e5a0 = Storm!267")
    ok &= expect(iat_of(data, secs, base, 0x6F94E5C8) == "Storm.dll!ordinal 403",
                 "IAT 0x6f94e5c8 == Storm!403（一轮对合维持）")

    text = "tga-loader-head-parse 探针 %d/%d %s" % (
        sum(1 for s in out if s.startswith("PASS")), len(out), "ALL-GREEN" if ok else "HAS-RED")
    emit(text)
    digest = __import__("hashlib").sha256("\n".join(out).encode("utf-8")).hexdigest()
    emit("SHA256:" + digest)
    print("\n".join(out))
    if check and len(sys.argv) > 3:
        base_hash = open(sys.argv[3], "r", encoding="utf-8").read().strip()
        sys.exit(0 if digest == base_hash else 3)


main()
