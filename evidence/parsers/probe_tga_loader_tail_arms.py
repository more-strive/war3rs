# probe_tga_loader_tail_arms.py -- 平台线 TGA 装载域·复位延伸＋分发器终点四轮探针（2026-12-15 平台线续棒四轮）：
#   目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
#   承 probe_tga_loader_alpha_host/dispatch_arms/head_parse 三轮沿留①③闭合。定谳面：
#   ① FUN_6f055600（14 条全形）＝id 段块复位体（FUN_6f054aa0 内部复位延伸）：free [esi+0x1C]
#      （id 块 @tga.cpp:0x1ad）→[esi+8]=0（id 长度清零）→[esi+0x1C]=0。e0231-timerev2 在库名册
#      join＝FUN_6f055090/FUN_6f055600 均在「[reg+0x1c] 写站宿主 136 枚」名册（机械佐证）。
#   ② 0x6f05504f＝分发器码 4..8（TGA 保留 imgtype）共同失败臂＝报错 0xf720007b：
#      push 0xf720007b→Storm!465→xor eax,eax→ret 4。分发器 FUN_6f054f60 函数终点＝0x6f05505d
#      （0x6f055060 起即跳转表/LUT 数据区、0x6f05508c..0x6f05508f int3 填充、0x6f055090 起下函数）
#      ＝三轮「0x6f05504f 体尾未转录沿留」闭合。
#   ③ 码 3 黑白语义注记（机械链）：RLE 码 11 解出后码-=8 变 3（二轮）；码 3 臂＝分发器报错
#      0xf720007a（一轮）——黑白 RLE 装载一次成功后上下文码 3（像素 buffer 就位），同上下文
#      二次调分发器（二次装载）走码 3 臂报错 0xf720007a。
#   ④ FUN_6f193d20 语境查库闭合＝e0223/e0252 双档在库：HTEXTURE 注册链「FUN_6f194270 缓存查
#      →FUN_6f193690 分型→FUN_6f193d20(TGA 路)/6f193b30 装载→FUN_6f194830 插缓存」＋CTgaTexture
#      池对象域（type[2]=0；头 nibble==0→[4]|=1）；「中间跳逐体」沿留在库登记＝域所有权归渲染
#      消费链，本窗不转录（语境定位即沿留②闭合）。
#   用法：python -I probe_tga_loader_tail_arms.py <Game.dll> [--check <基哈希文件>]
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

    # ① FUN_6f055600 id 段块复位体 14 条
    d600 = disasm(data, secs, 0x6F055600, 64)
    ok &= expect(len(d600) == 14, "FUN_6f055600 线性 14 条 (got %d)" % len(d600))
    ok &= expect(bytes_at(data, secs, 0x6F055600, 3).hex() == "568bf1",
                 "FUN_6f055600 prologue 56 8B F1")
    ok &= expect(mnem(d600, 0x6F055603) == "mov eax, dword ptr [esi + 0x1c]",
                 "id 块指针读站 @0x6f055603")
    ok &= expect(mnem(d600, 0x6F05560C) == "push 0x1ad" and mnem(d600, 0x6F055617) == "call 0x6f1205ce",
                 "free 行号 0x1ad + Storm!403 站")
    ok &= expect(bytes_at(data, secs, 0x6F05561C, 4).hex() == "c6460800",
                 "[esi+8]=0 id 长度清零字节（C6 46 08 00）")
    ok &= expect(bytes_at(data, secs, 0x6F055620, 7).hex() == "c7461c00000000",
                 "[esi+0x1C]=0 字节（C7 46 1C ...）")
    ok &= expect(bytes_at(data, secs, 0x6F055627, 2).hex() == "5ec3",
                 "尾 pop esi; ret（裸 ret）")

    # ② 0x6f05504f 码 4..8 失败臂＋分发器终点
    ok &= expect(bytes_at(data, secs, 0x6F05504F, 5).hex() == "687b0020f7",
                 "码 4..8 失败臂 push 0xf720007b 字节（68 7B 00 20 F7）")
    tail = disasm(data, secs, 0x6F05504F, 24)
    ok &= expect(mnem(tail, 0x6F055054) == "call 0x6f120622" and mnem(tail, 0x6F055059) == "xor eax, eax"
                 and mnem(tail, 0x6F05505D) == "ret 4",
                 "Storm!465 报错 + 返 0 + ret 4 三站")
    ok &= expect(bytes_at(data, secs, 0x6F05505D, 4).hex() == "c2040097",
                 "分发器终点 0x6f05505d（C2 04 00）＋数据区首字节 97 @0x6f055060")
    ok &= expect(bytes_at(data, secs, 0x6F05508C, 4).hex() == "cccccccc",
                 "跳转表后 int3 填充 @0x6f05508c..0f")
    ok &= expect(bytes_at(data, secs, 0x6F055090, 3).hex() == "558bec",
                 "下函数 FUN_6f055090 序言 @0x6f055090")

    # ③ 报错码族汇总（六件已钉码复核——零新字节，防漂移）
    for va, code_ in ((0x6F054F97, 0xf7200078), (0x6F054FCC, 0xf720007a),
                      (0x6F05504F, 0xf720007b),
                      (0x6F054E97, 0xf720007f), (0x6F055102, 0xf7200080)):
        want = ("68" + struct.pack("<I", code_).hex())
        ok &= expect(bytes_at(data, secs, va, 5).hex() == want,
                     "报错码 0x%08x 站 0x%08x 复核" % (code_, va))

    text = "tga-loader-tail-arms 探针 %d/%d %s" % (
        sum(1 for s in out if s.startswith("PASS")), len(out), "ALL-GREEN" if ok else "HAS-RED")
    emit(text)
    digest = __import__("hashlib").sha256("\n".join(out).encode("utf-8")).hexdigest()
    emit("SHA256:" + digest)
    print("\n".join(out))
    if check and len(sys.argv) > 3:
        base_hash = open(sys.argv[3], "r", encoding="utf-8").read().strip()
        sys.exit(0 if digest == base_hash else 3)


main()
