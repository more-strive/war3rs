# probe_tga_loader_dispatch_arms.py -- 平台线 TGA 装载域·分发臂六体续探针（2026-12-15 平台线续棒二轮）：
#   目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
#   承 probe_tga_loader_alpha_host.py（一轮 α 承载真身）沿留①铺面＝FUN_6f054f60 分发器六臂
#   余体＋邻接体零桥全形。定谳面：
#   ① FUN_6f055410（110 条）＝码 10/11 压缩装载臂 @tga.cpp:0xf8/0xfe/0x109：arg1 位0∧desc 低4位
#      ==0→ebx=1 扩容旗；分配 w×h×(ceil(bpp/8)+ebx)→[this+4]；Storm!265（thunk 0x6f12071e）
#      tell−FUN_6f0551e0 尺寸==−1 门；Storm!269 读压缩块→FUN_6f055220(this,块,buffer+w×h×ebx)
#      展开→Storm!403 free→ebx=1→FUN_6f0548c0 α 扩展。
#   ② FUN_6f055220（80 条）＝TGA 标准 RLE 解码核＝**RLE 路径真身（e0046「RLE 零证据」换证）**：
#      控制字节符号位分派（负＝游程重复 (bl&0x7f)+1 次/正＝字面 bl+1 个）；像素计数 w×h 递减，
#      溢出报错 0xf7200077 返 0；完成尾 [this+0xA]-=8（格式码 10→2/11→3＝与 TGA imgtype 直通）。
#   ③ FUN_6f0552e0（38 条）＝码 1/9 二级分发：尺寸 [this+0x3C]→码<9→FUN_6f055340/码≥9→
#      FUN_6f055410（＝色映射 RLE 码 9 先解 RLE）；栈参位 1∧码==1→FUN_6f054c60 色映射展开。
#   ④ FUN_6f055a20（17 条）＝装载前格式自证：bpp−(desc&0xF)==0x18 才放行；败时报错码
#      0xf720007c(bpp==0x10)/0xf720007d(其他)＝**16bpp 拒绝报错码实证（e0046 沿留换证）**。
#   ⑤ FUN_6f0551e0（25 条）＝源流尺寸计算器：min([this+0xF]/3,8)*3 行宽 ceil/8×[this+0xD]
#      +[this+8]+0x12（0x12=TGA 头 18 字节偏移；0x55555556 魔法数＝有符号 ÷3）。
#   ⑥ FUN_6f054c60（117 条）＝色映射→真彩展开核 @tga.cpp:0x72/0x7c/0x7d＝**色映射路径真身
#      （e0046 沿留换证）**：[this+0x40] 色映射表基址＋[this+0xB] 首索引 origin 查表 memcpy；
#      目标深度=(desc&0xF)+0x18（24/32）；尾段 bpp:=深度、free 色映射表、[this+9]:=0x200、
#      [this+0xD]:=0；返 0 被调用方 FUN_6f0552e0 丢弃（用装载臂返回值）。
#   ⑦ 分发器 FUN_6f054f60 恰 4 站 imm32 零＝0x6f02fa0f∈FUN_6f02f680/0x6f195a14∈FUN_6f195900/
#      **0x6f195ba8∈FUN_6f195b50（旗 3＝位 0 扩容真身调用者·上轮 ebx=1 悬案闭合；其
#      [ebp+0x14] 出参写 desc 低4位==0＝α 存在性查询）**/0x6f6f0364∈FUN_6f6f0260。
#      旗语义闭合＝位 0 扩容/位 1 色映射后处理（FUN_6f0552e0 test bl,2）。
#   ⑧ caller 普查：FUN_6f195b50 恰 2 站 {0x6f195d66,0x6f197fed}（业务名沿留）/FUN_6f195900
#      恰 1 站 {0x6f195c7e}（∈FUN_6f195b50）。
#   ⑨ 0x6f771a66=FF 25 thunk→IAT 0x6f94e468=MSVCR120!memcpy；FUN_6f055220 RLE 循环三参拷贝
#      走此 thunk 双站。
#   用法：python -I probe_tga_loader_dispatch_arms.py <Game.dll> [--check <基哈希文件>]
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

    # ① FUN_6f055410 码 10/11 压缩装载臂 110 条
    d410 = disasm(data, secs, 0x6F055410, 384)
    ok &= expect(len(d410) == 110, "FUN_6f055410 线性 110 条 (got %d)" % len(d410))
    ok &= expect(bytes_at(data, secs, 0x6F055410, 4).hex() == "558becf6",
                 "FUN_6f055410 prologue（55 8B EC F6=test 位0 门首字节）")
    ok &= expect(mnem(d410, 0x6F05544D) == "push 0xf8" and mnem(d410, 0x6F055490) == "push 0xfe"
                 and mnem(d410, 0x6F0554EF) == "push 0x109",
                 "行号锚 0xf8/0xfe/0x109 三站")
    ok &= expect(mnem(d410, 0x6F055479) == "call 0x6f12071e" and mnem(d410, 0x6F055482) == "call 0x6f0551e0",
                 "Storm!265 tell 站 0x6f055479 + 尺寸站 0x6f055482")
    ok &= expect(mnem(d410, 0x6F055489) == "cmp esi, -1",
                 "tell−尺寸==−1 门 @0x6f055489")
    ok &= expect(mnem(d410, 0x6F0554CA) == "call 0x6f120724" and mnem(d410, 0x6F0554E8) == "call 0x6f055220",
                 "Storm!269 读块站 + RLE 展开站 0x6f0554e8")
    ok &= expect(mnem(d410, 0x6F0554FE) == "call 0x6f1205ce",
                 "压缩块 free 站 @0x6f0554fe")
    ok &= expect(mnem(d410, 0x6F055525) == "call 0x6f0548c0",
                 "α 扩展尾站 0x6f055525")
    ok &= expect(d410[-1][2] == "ret" and d410[-1][3] == "4", "FUN_6f055410 尾 ret 4")

    # ② FUN_6f055220 RLE 解码核 80 条
    d220 = disasm(data, secs, 0x6F055220, 256)
    ok &= expect(len(d220) == 80, "FUN_6f055220 线性 80 条 (got %d)" % len(d220))
    ok &= expect(mnem(d220, 0x6F055256) == "movzx ebx, byte ptr [edi]",
                 "控制字节读站 @0x6f055256")
    ok &= expect(mnem(d220, 0x6F05525C) == "jns 0x6f05528a",
                 "符号位分派 jns @0x6f05525c")
    ok &= expect(mnem(d220, 0x6F05525E) == "and ebx, 0x7f" and mnem(d220, 0x6F055261) == "inc ebx",
                 "游程长 (bl&0x7F)+1 双站")
    ok &= expect(mnem(d220, 0x6F05528A) == "inc ebx",
                 "字面长 bl+1 @0x6f05528a")
    ok &= expect(mnem(d220, 0x6F055273) == "call 0x6f771a66" and mnem(d220, 0x6F055296) == "call 0x6f771a66",
                 "memcpy thunk 双站（游程 0x6f055273/字面 0x6f055296）")
    ok &= expect(mnem(d220, 0x6F0552A8) == "test ecx, ecx",
                 "像素计数尾站 @0x6f0552a8")
    ok &= expect(mnem(d220, 0x6F0552B1) == "add byte ptr [ebx + 0xa], 0xf8",
                 "完成尾格式码 -=8 @0x6f0552b1（10→2/11→3）")
    ok &= expect(mnem(d220, 0x6F0552C3) == "push 0xf7200077",
                 "溢出报错 0xf7200077 @0x6f0552c3")
    ok &= expect(d220[-1][2] == "ret" and d220[-1][3] == "8", "FUN_6f055220 尾 ret 8")

    # ③ FUN_6f0552e0 码 1/9 二级分发 38 条
    d2e0 = disasm(data, secs, 0x6F0552E0, 192)
    ok &= expect(len(d2e0) == 38, "FUN_6f0552e0 线性 38 条 (got %d)" % len(d2e0))
    ok &= expect(mnem(d2e0, 0x6F05530C) == "cmp byte ptr [esi + 0xa], 9"
                 and mnem(d2e0, 0x6F055313) == "jae 0x6f05531c",
                 "码 9 分派门（<9→码 2 臂/≥9→RLE 臂）")
    ok &= expect(mnem(d2e0, 0x6F055315) == "call 0x6f055340" and mnem(d2e0, 0x6F05531C) == "call 0x6f055410",
                 "二级分发双站")
    ok &= expect(mnem(d2e0, 0x6F055323) == "test bl, 2",
                 "栈参位 1 色映射后处理旗 @0x6f055323")
    ok &= expect(mnem(d2e0, 0x6F055328) == "cmp byte ptr [esi + 0xa], 1"
                 and mnem(d2e0, 0x6F055330) == "call 0x6f054c60",
                 "码 1 色映射展开站 0x6f055330")
    ok &= expect(d2e0[-1][2] == "ret" and d2e0[-1][3] == "4", "FUN_6f0552e0 尾 ret 4")

    # ④ FUN_6f055a20 格式自证 17 条
    da20 = disasm(data, secs, 0x6F055A20, 64)
    ok &= expect(len(da20) == 17, "FUN_6f055a20 线性 17 条 (got %d)" % len(da20))
    ok &= expect(mnem(da20, 0x6F055A27) == "and ecx, 0xf",
                 "desc 低4位提取 @0x6f055a27")
    ok &= expect(mnem(da20, 0x6F055A2D) == "sub eax, ecx" and mnem(da20, 0x6F055A2F) == "cmp eax, 0x18",
                 "bpp−α深度==0x18 门双站")
    ok &= expect(mnem(da20, 0x6F055A3C) == "cmp dl, 0x10" and mnem(da20, 0x6F055A3F) == "setne al"
                 and mnem(da20, 0x6F055A42) == "add eax, 0xf720007c",
                 "16bpp 分派报错 0xf720007c/0xf720007d 三站")
    ok &= expect(mnem(da20, 0x6F055A48) == "call 0x6f120622",
                 "Storm!465 报错站 @0x6f055a48")

    # ⑤ FUN_6f0551e0 源流尺寸计算器 25 条
    d1e0 = disasm(data, secs, 0x6F0551E0, 96)
    ok &= expect(len(d1e0) == 25, "FUN_6f0551e0 线性 25 条 (got %d)" % len(d1e0))
    ok &= expect(mnem(d1e0, 0x6F0551E3) == "mov eax, 0x55555556",
                 "÷3 魔法数 @0x6f0551e3")
    ok &= expect(mnem(d1e0, 0x6F0551E9) == "movzx edx, byte ptr [esi + 0xf]"
                 and mnem(d1e0, 0x6F0551ED) == "movzx edi, byte ptr [esi + 8]"
                 and mnem(d1e0, 0x6F0551F3) == "add edi, 0x12",
                 "[this+0xF] 深度/[this+8] 基址/0x12 头偏移三站")
    ok &= expect(mnem(d1e0, 0x6F055204) == "cmovl eax, ecx",
                 "min(深度/3, 8) 钳 @0x6f055204")
    ok &= expect(mnem(d1e0, 0x6F055207) == "movzx ecx, word ptr [esi + 0xd]",
                 "[this+0xD] 维度读 @0x6f055207")

    # ⑥ FUN_6f054c60 色映射展开核 117 条
    dc60 = disasm(data, secs, 0x6F054C60, 384)
    ok &= expect(len(dc60) == 117, "FUN_6f054c60 线性 117 条 (got %d)" % len(dc60))
    ok &= expect(mnem(dc60, 0x6F054C6D) == "push 0x72" and mnem(dc60, 0x6F054D50) == "push 0x7c"
                 and mnem(dc60, 0x6F054D5F) == "push 0x7d",
                 "行号锚 0x72/0x7c/0x7d 三站")
    ok &= expect(mnem(dc60, 0x6F054C7E) == "add ebx, 0x18",
                 "目标深度=α深度+24 @0x6f054c7e")
    ok &= expect(mnem(dc60, 0x6F054D12) == "mov eax, dword ptr [esi + 0x40]",
                 "色映射表基址 [this+0x40] @0x6f054d12")
    ok &= expect(mnem(dc60, 0x6F054CE3) == "movzx eax, word ptr [esi + 0xb]"
                 and mnem(dc60, 0x6F054CEA) == "sub ebx, eax",
                 "首索引 origin [this+0xB] 偏移双站")
    ok &= expect(mnem(dc60, 0x6F054D1C) == "call 0x6f771a66",
                 "查表 memcpy 站 @0x6f054d1c")
    ok &= expect(mnem(dc60, 0x6F054D8E) == "mov word ptr [esi + 9], 0x200",
                 "[this+9]:=0x200 尾段 @0x6f054d8e")
    ok &= expect(mnem(dc60, 0x6F054D85) == "mov dword ptr [esi + 0x40], 0",
                 "色映射表清 @0x6f054d85")
    ok &= expect(mnem(dc60, 0x6F054D72) == "xor eax, eax",
                 "返 0（调用方丢弃）@0x6f054d72")

    # ⑦ 分发器 4 站
    sites = e8e9_sites(data, secs, 0x6F054F60)
    ok &= expect(sorted(a for a, _ in sites) == [0x6F02FA0F, 0x6F195A14, 0x6F195BA8, 0x6F6F0364]
                 and all(op == "e8" for _, op in sites),
                 "FUN_6f054f60 E8 恰 4 站 {0x6f02fa0f,0x6f195a14,0x6f195ba8,0x6f6f0364}")
    ok &= expect(imm32_refs(data, secs, 0x6F054F60) == [],
                 "FUN_6f054f60 imm32 零")
    ok &= expect(bytes_at(data, secs, 0x6F195BA4, 2).hex() == "6a03",
                 "FUN_6f195b50 旗 3 站字节 6A 03 @0x6f195ba4")
    ok &= expect(mnem(disasm(data, secs, 0x6F195B95, 16), 0x6F195B9E) == "sete al",
                 "α 存在性出参 sete @0x6f195b9e")

    # ⑧ caller 普查
    sb50 = e8e9_sites(data, secs, 0x6F195B50)
    ok &= expect(sorted(a for a, _ in sb50) == [0x6F195D66, 0x6F197FED] and imm32_refs(data, secs, 0x6F195B50) == [],
                 "FUN_6f195b50 恰 2 站 {0x6f195d66,0x6f197fed} + imm32 零")
    s900 = e8e9_sites(data, secs, 0x6F195900)
    ok &= expect([a for a, _ in s900] == [0x6F195C7E] and imm32_refs(data, secs, 0x6F195900) == [],
                 "FUN_6f195900 恰 1 站 0x6f195c7e + imm32 零")

    # ⑨ thunk/IAT
    ok &= expect(bytes_at(data, secs, 0x6F771A66, 6).hex() == ("ff25" + struct.pack("<I", 0x6F94E468).hex()),
                 "0x6f771a66 = FF 25 thunk→0x6f94e468")
    ok &= expect(iat_of(data, secs, base, 0x6F94E468) == "MSVCR120.dll!memcpy",
                 "IAT 0x6f94e468 == MSVCR120!memcpy")
    ok &= expect(iat_of(data, secs, base, 0x6F94E718) == "Storm.dll!ordinal 265",
                 "IAT 0x6f94e718 == Storm!265（tell 候选）")

    text = "tga-loader-dispatch-arms 探针 %d/%d %s" % (
        sum(1 for s in out if s.startswith("PASS")), len(out), "ALL-GREEN" if ok else "HAS-RED")
    emit(text)
    digest = __import__("hashlib").sha256("\n".join(out).encode("utf-8")).hexdigest()
    emit("SHA256:" + digest)
    print("\n".join(out))
    if check and len(sys.argv) > 3:
        base_hash = open(sys.argv[3], "r", encoding="utf-8").read().strip()
        sys.exit(0 if digest == base_hash else 3)


main()
