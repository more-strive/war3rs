# probe_tga_loader_alpha_host.py -- 平台线 TGA 装载域·α 承载真身零桥探针（2026-12-15 平台线复活轮取证窗）：
#   目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
#   域=图像装载上下文域（源文件锚 tga.cpp @0x6f9564f8）。零桥零 job：capstone 线性反汇编＋
#   PE 节表 VA↔offset＋E8/E9 双码 caller 普查＋imm32 引用扫描＋IAT 导入解析＋跳转表/LUT 直读。
#   定谳面：
#   ① FUN_6f0549c0=TGA 上下文像素 buffer 装载体（62 条）：FUN_6f054e90 校验→格式码 [this+0xA]
#      ∈[9,0xB] 报错 Storm!465(0xf7200083)→desc 低4位≠0 调 FUN_6f055540（恰 1 站）→分配
#      (ceil(bpp/8)+1)*w*h @tga.cpp:321（Storm!401）→FUN_6f0548c0(新,旧,旗)→Storm!403 释放旧
#      @tga.cpp:325→[this+4]=新 返 1。
#   ② FUN_6f0548c0=像素装载核（94 条）＝α 承载真身：arg3==0 支逐像素 memmove(ceil(bpp/8))+
#      *dst++=0xFF（α 承载 0xFF 定谳＝e0046 消费注记「α 承载声明」字节级闭合）；arg3≠0 支同
#      copy＋第 ceil(bpp/8)+1 字节从源流搬运；尾段 bpp:=0x20、desc:=(desc&0xF8)|8、
#      [this+0x3C]=w*h*4。恰 3 站（FUN_6f0549c0/FUN_6f055340/FUN_6f055410）全站旗 0→
#      arg3≠0 支零静态到达＝死支候选（寄存器间接形不可静态排除，同 FUN_6f286d50 判法先例）。
#   ③ FUN_6f055540=desc 低4位（α 深度域）归一体（76 条）：低4位==0∧bpp==0x18→直通返 1；
#      ==0∧bpp≠0x18→Storm!465(0x8720012d)＋低4位清 0；≠0∧≠8→Storm!465(0xf7200082) 返 0；
#      ==8→bpp-=8、低4位清 0、旧 buffer 逐像素 memmove(dst=i*bytes', src=i*(bytes'+1),
#      size=bytes')（src 快 dst 慢＝源流每像素尾随字节剥离重排，bytes'=ceil((bpp-8)/8)，
#      循环 w*h 次；被剥字节语义沿留不猜）。
#   ④ FUN_6f054f60=格式分发器：LUT 0x6f055078=[0,1,2,3,5,5,5,5,5,1,4,3]（格式码→索引）＋
#      跳转表 0x6f055060 六有效项＝码0→Storm!465(0xf7200078)／码1,9→[this+9]==1 门
#      FUN_6f0552e0（败→0xf7200084）／码2→尺寸 [this+0x3C]=ceil(bpp/8)*h*w→FUN_6f055340／
#      码3,11→Storm!465(0xf720007a)／码10→同形→FUN_6f055410／码4..8→0x6f05504f。
#   ⑤ FUN_6f055340=码 2 装载臂（80 条 @tga.cpp:0xe4）：arg1&1∧desc 低4位==0→ebx=1 扩容旗；
#      分配 w*h*(ceil(bpp/8)+ebx)；Storm!269 流读入 buffer 偏移 w*h*ebx（ebx=1 时前 w*h 字节
#      ＝α 槽区）；ebx=1→FUN_6f0548c0(this, buffer 头, buffer+w*h, 0) 原地前移展开＋α=0xFF。
#      FUN_6f055410（码 10 臂）站前窗与 FUN_6f055340 逐字节同构（0x6f055525 站旗 0）。
#   ⑥ FUN_6f0549c0 恰 3 站旗全 0（字节窗钉）：0x6f02fa45∈FUN_6f02f680（在库 E-0250G/e0254
#      地图装载体 Agile.cpp·TGA 回退支·e0298 事实⑥ join）／0x6f195a32∈FUN_6f195900（业务名
#      沿留；caller 0x6f195c7e∈FUN_6f195b50 恰 1 站）／0x6f6f039a∈FUN_6f6f0260（e0046 在库
#      WorldEdit 族带）。
#   ⑦ IAT：0x6f94e46c=MSVCR120!memmove；0x6f94e674=Storm!465（报错，在库 Ordinal_465(0x57)
#      对合·Storm 侧语义维持 E-0092 未决⑥）；0x6f94e678=Storm!401（分配，在库 e0039 对合）；
#      0x6f94e5c8=Storm!403（释放，在库 e0232/e0300 对合）；0x6f94e72c=Storm!271／
#      0x6f94e728=Storm!269（流原语新观察，Storm 侧语义沿留）。
#   用法：python -I probe_tga_loader_alpha_host.py <Game.dll> [--check]
#   摘要双跑同哈希；--check 与基准哈希比对（哈希见输出首行）。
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


def iat_table(data, secs, base):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 0x60 + 8)[0]
    off = va2off(secs, base + imp_rva)
    table = {}
    idx = 0
    while True:
        _, _, _, name_rva, thunk_rva = struct.unpack_from("<IIIII", data, off + idx * 20)
        if name_rva == 0:
            break
        dll = data[va2off(secs, base + name_rva):va2off(secs, base + name_rva) + 64].split(b"\0")[0].decode("ascii", "replace")
        toff = va2off(secs, base + thunk_rva)
        j = 0
        while True:
            v = struct.unpack_from("<I", data, toff + j * 4)[0]
            if v == 0:
                break
            if v & 0x80000000:
                fname = "ordinal %d" % (v & 0xFFFF)
            else:
                noff = va2off(secs, base + v)
                fname = data[noff + 2:noff + 80].split(b"\0")[0].decode("ascii", "replace")
            table[base + thunk_rva + j * 4] = "%s!%s" % (dll, fname)
            j += 1
        idx += 1
    return table


def cstr(data, secs, va, cap=96):
    off = va2off(secs, va)
    return data[off:off + cap].split(b"\0")[0].decode("ascii", "replace")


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
    iat = iat_table(data, secs, base)
    out = []

    def emit(s):
        out.append(s)

    def expect(cond, label):
        emit(("PASS" if cond else "FAIL") + " " + label)
        return cond

    ok = True

    # 源文件锚
    anchor = cstr(data, secs, 0x6F9564F8)
    ok &= expect(anchor == "tga.cpp", "源文件锚 0x6f9564f8 == 'tga.cpp' (got %r)" % anchor)

    # ① FUN_6f0549c0 装载体 62 条
    d9c0 = disasm(data, secs, 0x6F0549C0, 200)
    ok &= expect(len(d9c0) == 62, "FUN_6f0549c0 线性 62 条 (got %d)" % len(d9c0))
    ok &= expect(bytes_at(data, secs, 0x6F0549C0, 4).hex() == "558bec56",
                 "FUN_6f0549c0 prologue 55 8B EC 56")
    ok &= expect(mnem(d9c0, 0x6F0549DA) == "push 0xf7200083",
                 "格式码报错站 push 0xf7200083 @0x6f0549da")
    ok &= expect(mnem(d9c0, 0x6F054A1A) == "push 0x141" and mnem(d9c0, 0x6F054A46) == "push 0x145",
                 "分配/释放行号锚 0x141/0x145 双站")
    ok &= expect(mnem(d9c0, 0x6F054A3F) == "call 0x6f0548c0",
                 "装载核调用站 0x6f054a3f→FUN_6f0548c0")
    ok &= expect(mnem(d9c0, 0x6F0549F3) == "call 0x6f055540",
                 "desc 低4位支站 0x6f0549f3→FUN_6f055540")
    ok &= expect(mnem(d9c0, 0x6F054A58) == "mov dword ptr [esi + 4], edi",
                 "[this+4]=新 buffer 站 0x6f054a58")
    ok &= expect(d9c0[-1][2] == "ret" and d9c0[-1][3] == "4",
                 "FUN_6f0549c0 尾 ret 4")

    # 分配大小公式站: (ceil(bpp/8)+1)*w*h —— inc eax @0x6f054a16 在 sar 3 与 imul 之间
    ok &= expect(mnem(d9c0, 0x6F054A11) == "sar eax, 3" and mnem(d9c0, 0x6F054A16) == "inc eax"
                 and mnem(d9c0, 0x6F054A17) == "imul eax, ecx",
                 "分配公式 sar3→inc→imul 三站 (ceil(bpp/8)+1)*w*h")

    # ② FUN_6f0548c0 装载核 94 条
    d8c0 = disasm(data, secs, 0x6F0548C0, 256)
    ok &= expect(len(d8c0) == 94, "FUN_6f0548c0 线性 94 条 (got %d)" % len(d8c0))
    ok &= expect(bytes_at(data, secs, 0x6F054986, 3).hex() == "c607ff",
                 "α=0xFF 预填站 mov byte [edi],0xFF @0x6f054986 (C6 07 FF)")
    ok &= expect(mnem(d8c0, 0x6F054986) == "mov byte ptr [edi], 0xff",
                 "α=0xFF 站助记复核")
    ok &= expect(bytes_at(data, secs, 0x6F054996, 4).hex() == "0c08c646",
                 "or al,8 + mov [esi+0x18] 尾段字节 @0x6f054996 (0C 08 C6 46)")
    ok &= expect(mnem(d8c0, 0x6F054996) == "or al, 8" and mnem(d8c0, 0x6F054998) == "mov byte ptr [esi + 0x18], 0x20",
                 "尾段 desc|8 @0x6f054996 + bpp:=0x20 @0x6f054998")
    ok &= expect(mnem(d8c0, 0x6F0549A7) == "shl ecx, 2" and mnem(d8c0, 0x6F0549AA) == "mov dword ptr [esi + 0x3c], ecx",
                 "[this+0x3C]=w*h*4 站 (shl 2 @0x6f0549a7)")
    ok &= expect(bytes_at(data, secs, 0x6F054903, 6).hex() == "ff156ce4946f"
                 and bytes_at(data, secs, 0x6F054963, 6).hex() == "ff156ce4946f",
                 "memmove 间接调用 FF 15 6C E4 94 6F 双支同址")
    ok &= expect(d8c0[-1][2] == "ret" and d8c0[-1][3] == "0xc",
                 "FUN_6f0548c0 尾 ret 0xC (三栈参)")

    # ③ FUN_6f054e90 校验原语 7 条
    de90 = disasm(data, secs, 0x6F054E90, 32)
    ok &= expect(len(de90) == 7 and mnem(de90, 0x6F054E90) == "mov eax, dword ptr [ecx + 4]"
                 and mnem(de90, 0x6F054E97) == "push 0xf720007f",
                 "FUN_6f054e90=[ecx+4] 校验 + 报错 0xf720007f (7 条)")

    # ④ FUN_6f055540 归一体 76 条
    d540 = disasm(data, secs, 0x6F055540, 256)
    ok &= expect(len(d540) == 76, "FUN_6f055540 线性 76 条 (got %d)" % len(d540))
    ok &= expect(mnem(d540, 0x6F055556) == "cmp byte ptr [esi + 0x18], 0x18"
                 and mnem(d540, 0x6F055560) == "push 0x8720012d",
                 "低4位==0∧bpp==0x18 门 + 报错 0x8720012d")
    ok &= expect(mnem(d540, 0x6F055582) == "push 0xf7200082",
                 "α 深度≠8 报错 0xf7200082")
    ok &= expect(mnem(d540, 0x6F05559A) == "add byte ptr [esi + 0x18], 0xf8",
                 "bpp-=8 站 @0x6f05559a (80 46 18 F8)")
    ok &= expect(mnem(d540, 0x6F0555AD) == "mov byte ptr [esi + 0x19], cl"
                 and mnem(d540, 0x6F055597) == "and cl, 0xf0",
                 "desc 低4位清 0 站 (and cl,0xF0 → [esi+0x19])")
    ok &= expect(mnem(d540, 0x6F0555CB) == "call dword ptr [0x6f94e46c]",
                 "剥离 memmove 站 @0x6f0555cb call [0x6f94e46c]")
    ok &= expect(mnem(d540, 0x6F0555E5) == "sar eax, 3" and mnem(d540, 0x6F0555E8) == "add ecx, eax"
                 and mnem(d540, 0x6F0555EA) == "add ebx, eax",
                 "剥离循环步进 src+=bytes'/dst+=bytes'+1 尾三站")

    # ⑤ FUN_6f055340 码 2 装载臂 80 条
    d340 = disasm(data, secs, 0x6F055340, 256)
    ok &= expect(len(d340) == 80, "FUN_6f055340 线性 80 条 (got %d)" % len(d340))
    ok &= expect(mnem(d340, 0x6F055343) == "test byte ptr [ebp + 8], 1",
                 "arg1 位0 扩容旗门 @0x6f055343")
    ok &= expect(mnem(d340, 0x6F05539B) == "push 0xe4",
                 "行号锚 0xe4 @tga.cpp:228")
    ok &= expect(mnem(d340, 0x6F0553A8) == "imul esi, ebx" and mnem(d340, 0x6F0553AE) == "add esi, eax",
                 "分配 w*h*(bytes+ebx) 合成站 (imul esi,ebx → add esi,eax)")
    ok &= expect(mnem(d340, 0x6F0553B8) == "mov dword ptr [edi + 4], edx",
                 "[this+4]=新 buffer @0x6f0553b8")
    ok &= expect(mnem(d340, 0x6F0553DA) == "call 0x6f120724",
                 "流读取站 0x6f0553da→Storm!269 thunk")
    ok &= expect(mnem(d340, 0x6F0553FD) == "call 0x6f0548c0",
                 "装载站 0x6f0553fd→FUN_6f0548c0")
    ok &= expect(bytes_at(data, secs, 0x6F0553F5, 8).hex() == "6a0003ca51528bcf",
                 "旗 0 字节窗 push 0;add ecx,edx;push ecx;push edx;mov edi,ecx")

    # ⑤' FUN_6f055410 同构站字节窗
    ok &= expect(bytes_at(data, secs, 0x6F055525 - 8, 8).hex() == "6a0003ca51528bcf",
                 "FUN_6f055410 站 0x6f055525 前窗与 FUN_6f055340 逐字节同构")

    # ⑥ 分发器 LUT + 跳转表
    lut = bytes_at(data, secs, 0x6F055078, 12)
    ok &= expect(list(lut) == [0, 1, 2, 3, 5, 5, 5, 5, 5, 1, 4, 3],
                 "LUT 0x6f055078 十二路 = [0,1,2,3,5,5,5,5,5,1,4,3]")
    jt = [struct.unpack_from("<I", data, va2off(secs, 0x6F055060) + i * 4)[0] for i in range(6)]
    ok &= expect(jt == [0x6F054F97, 0x6F054FA8, 0x6F054FDD, 0x6F054FCC, 0x6F055016, 0x6F05504F],
                 "跳转表 0x6f055060 六有效项")
    ok &= expect(mnem(disasm(data, secs, 0x6F054F97, 8), 0x6F054F97) == "push 0xf7200078",
                 "码 0 臂报错 0xf7200078")
    ok &= expect(mnem(disasm(data, secs, 0x6F054FCC, 8), 0x6F054FCC) == "push 0xf720007a",
                 "码 3,11 臂报错 0xf720007a")
    ok &= expect(mnem(disasm(data, secs, 0x6F054FAE, 8), 0x6F054FAE) == "push 0xf7200084",
                 "码 1,9 门败报错 0xf7200084")
    ok &= expect(mnem(disasm(data, secs, 0x6F054F66, 8), 0x6F054F66) == "cmp dword ptr [esi], 0"
                 and mnem(disasm(data, secs, 0x6F054F6B, 8), 0x6F054F6B) == "push 0xf720007e",
                 "分发器 [esi]==0 报错 0xf720007e")

    # ⑦ caller 普查（E8/E9 双码 + imm32）
    sites9c0 = e8e9_sites(data, secs, 0x6F0549C0)
    ok &= expect(sorted(a for a, _ in sites9c0) == [0x6F02FA45, 0x6F195A32, 0x6F6F039A]
                 and all(op == "e8" for _, op in sites9c0),
                 "FUN_6f0549c0 E8 恰 3 站 {0x6f02fa45,0x6f195a32,0x6f6f039a}")
    ok &= expect(imm32_refs(data, secs, 0x6F0549C0) == [],
                 "FUN_6f0549c0 imm32 零引用")
    sites8c0 = e8e9_sites(data, secs, 0x6F0548C0)
    ok &= expect(sorted(a for a, _ in sites8c0) == [0x6F054A3F, 0x6F0553FD, 0x6F055525]
                 and all(op == "e8" for _, op in sites8c0),
                 "FUN_6f0548c0 E8 恰 3 站 {0x6f054a3f,0x6f0553fd,0x6f055525}")
    ok &= expect(imm32_refs(data, secs, 0x6F0548C0) == [],
                 "FUN_6f0548c0 imm32 零引用")
    sites540 = e8e9_sites(data, secs, 0x6F055540)
    ok &= expect([a for a, _ in sites540] == [0x6F0549F3] and imm32_refs(data, secs, 0x6F055540) == [],
                 "FUN_6f055540 恰 1 站 0x6f0549f3 + imm32 零")
    ok &= expect(mnem(disasm(data, secs, 0x6F0551E0, 8), 0x6F0551E0) == "push esi",
                 "FUN_6f0551e0 非 thunk（prologue push esi）")

    # 三站旗字节窗（push 0 立即数=0x00）
    ok &= expect(bytes_at(data, secs, 0x6F02FA40, 5).hex() == "6a008d4dac",
                 "站 0x6f02fa45 旗字节窗 6a 00 8d 4d ac")
    ok &= expect(bytes_at(data, secs, 0x6F195A2A, 8).hex() == "6a008d8da8feffff",
                 "站 0x6f195a32 旗字节窗 6a 00 8d 8d a8 fe ff ff")
    ok &= expect(bytes_at(data, secs, 0x6F6F0395, 5).hex() == "6a008d4dac",
                 "站 0x6f6f039a 旗字节窗 6a 00 8d 4d ac")

    # ⑧ IAT 身份
    for slot, want in ((0x6F94E46C, "MSVCR120.dll!memmove"),
                       (0x6F94E674, "Storm.dll!ordinal 465"),
                       (0x6F94E678, "Storm.dll!ordinal 401"),
                       (0x6F94E5C8, "Storm.dll!ordinal 403"),
                       (0x6F94E72C, "Storm.dll!ordinal 271"),
                       (0x6F94E728, "Storm.dll!ordinal 269")):
        ok &= expect(iat.get(slot) == want, "IAT 0x%x == %s (got %s)" % (slot, want, iat.get(slot)))

    # thunk 形复核（jmp dword ptr [IAT]）
    for thunk, slot in ((0x6F120622, 0x6F94E674), (0x6F120628, 0x6F94E678),
                        (0x6F1205CE, 0x6F94E5C8), (0x6F12072A, 0x6F94E72C),
                        (0x6F120724, 0x6F94E728)):
        ok &= expect(bytes_at(data, secs, thunk, 6).hex() == ("ff25" + struct.pack("<I", slot).hex()),
                     "thunk 0x%x = jmp dword ptr [0x%x] (FF 25 绝对间接形)" % (thunk, slot))

    text = "tga-loader-alpha-host 探针 %d/%d %s" % (
        sum(1 for s in out if s.startswith("PASS")), len(out), "ALL-GREEN" if ok else "HAS-RED")
    emit(text)
    digest = __import__("hashlib").sha256("\n".join(out).encode("utf-8")).hexdigest()
    emit("SHA256:" + digest)
    print("\n".join(out))
    if check:
        if len(sys.argv) > 3:
            base_hash = open(sys.argv[3], "r", encoding="utf-8").read().strip()
            sys.exit(0 if digest == base_hash else 3)


main()
