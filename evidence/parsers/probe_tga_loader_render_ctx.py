# probe_tga_loader_render_ctx.py -- 平台线 TGA 装载域·渲染消费链语境五轮探针（2026-12-15 平台线续棒五轮）：
#   目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
#   承四轮沿留②闭合＝FUN_6f195b50/195900 业务名与 0x6f19 带语境。定谳面：
#   ① FUN_6f197f80＝CTgaTexture 装载回调（e0252 在库点名「FUN_6f0e37e0(0,flags,obj,
#      FUN_6f197f80,obj+3)」第 4 参）＝**零 E8/E9 直调＋imm32 恰 2 引用**＝纯函数指针形：
#      0x6f193e3e∈FUN_6f193d20（e0252 伪码 push 回调指针站 join）＋0x6f197a87（0x6f197 带第二引用）。
#   ② FUN_6f195b50（TGA 装载驱动·旗 3＋α 出参）恰 2 站＝0x6f195d66∈FUN_6f195ce0＋0x6f197fed
#      ∈FUN_6f197f80（三轮钉维持）。
#   ③ FUN_6f195ce0（0x6f195 带平行头解析装载驱动）恰 2 站＝0x6f197929/0x6f197fdf（0x6f197 带；
#      后者紧邻 FUN_6f197f80 尾域）；体内 call FUN_6f055090 站 0x6f195d4c（头解析复用＝与
#      FUN_6f195b50 平行路径）。
#   ④ 语境全图＝0x6f19 带渲染纹理装载成员四体（FUN_6f197f80 回调/6f195b50 驱动/6f195900
#      后处理/6f195ce0 平行驱动）＋上游 FUN_6f193690 分型/FUN_6f193d20 TGA 路（e0223/e0252
#      在库）；业务名精确化（引擎符号名）无 RTTI/串锚直接证据＝沿留（在库 join 命名不深取纪律）。
#   ⑤ 沿留①照录转消费窗登记＝FUN_6f193690/6f194270/6f194830/6f197f80/6f197450 中间跳逐体
#      ＝e0223③沿留在先（域所有权归渲染消费链），本窗零转录零重复取证。
#   用法：python -I probe_tga_loader_render_ctx.py <Game.dll> [--check <基哈希文件>]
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


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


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

    # ① FUN_6f197f80 纯函数指针形
    ok &= expect(e8e9_sites(data, secs, 0x6F197F80) == [],
                 "FUN_6f197f80 E8/E9 零直调")
    refs80 = imm32_refs(data, secs, 0x6F197F80)
    ok &= expect(sorted(va for _, va in refs80) == [0x6F193E3E, 0x6F197A87],
                 "FUN_6f197f80 imm32 恰 2 {0x6f193e3e, 0x6f197a87}")
    ok &= expect(refs80[0][0] == ".text" and refs80[0][1] < 0x6F194270,
                 "imm32 站 0x6f193e3e ∈ FUN_6f193d20 域（< 缓存查入口）")

    # ② FUN_6f195b50 恰 2 站维持
    sb50 = e8e9_sites(data, secs, 0x6F195B50)
    ok &= expect(sorted(a for a, _ in sb50) == [0x6F195D66, 0x6F197FED]
                 and imm32_refs(data, secs, 0x6F195B50) == [],
                 "FUN_6f195b50 恰 2 站 {0x6f195d66∈FUN_6f195ce0, 0x6f197fed∈FUN_6f197f80}")

    # ③ FUN_6f195ce0 恰 2 站＋体内头解析复用
    sce0 = e8e9_sites(data, secs, 0x6F195CE0)
    ok &= expect(sorted(a for a, _ in sce0) == [0x6F197929, 0x6F197FDF]
                 and imm32_refs(data, secs, 0x6F195CE0) == [],
                 "FUN_6f195ce0 恰 2 站 {0x6f197929, 0x6f197fdf}")
    ok &= expect(any(a == 0x6F195D4C and "%s %s" % (m, o) == "call 0x6f055090"
                     for a, m, o in [(i.address, i.mnemonic, i.op_str)
                                     for i in MD.disasm(bytes_at(data, secs, 0x6F195D30, 48), 0x6F195D30)]),
                 "FUN_6f195ce0 体内头解析站 0x6f195d4c→FUN_6f055090")

    # ④ FUN_6f195900 恰 1 站维持（b50 内）
    s900 = e8e9_sites(data, secs, 0x6F195900)
    ok &= expect([a for a, _ in s900] == [0x6F195C7E] and imm32_refs(data, secs, 0x6F195900) == [],
                 "FUN_6f195900 恰 1 站 0x6f195c7e∈FUN_6f195b50 维持")

    text = "tga-loader-render-ctx 探针 %d/%d %s" % (
        sum(1 for s in out if s.startswith("PASS")), len(out), "ALL-GREEN" if ok else "HAS-RED")
    emit(text)
    digest = __import__("hashlib").sha256("\n".join(out).encode("utf-8")).hexdigest()
    emit("SHA256:" + digest)
    print("\n".join(out))
    if check and len(sys.argv) > 3:
        base_hash = open(sys.argv[3], "r", encoding="utf-8").read().strip()
        sys.exit(0 if digest == base_hash else 3)


main()
