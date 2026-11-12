#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0175 F-GAMMA-RES 偏好 gamma 消费链静态残项·本地字节探针（零桥，纯读档）。

五个断言面（详档 docs/evidence/e0175.md）：
E1  FUN_6f023310 调用点全集 50 站/20 宿主：扫 .text 全部 call rel32→0x6f023310，
    回扫「push imm8; [stack-neutral mov]; call」解码状态号；49 常量+1 动态
    （FUN_6f023240 接线站）。状态5 恰两站（0x6f296d2e/0x6f3a760d），其前
    movss 浮点源=滑条帧+0x1f4 → FUN_6f7712e0(ftol) → arg2。
E2  pow 指数实参（FUN_6f0e7750 / FUN_6f0ec0d0 双体同构）：
    CALL [0x6f94e414]=rand(IAT 名直读)→EAX→XMM1→÷32767.0f÷1000.0f+gamma_f
    ⇒ exp = gamma_f + rand()/RAND_MAX/1000.0f（千分位内微扰）。
E3  CGxDeviceD3d::vftable=0x6f95d87c（构造器 FUN_6f0e80f0 mov [esi],imm32 直读）：
    45 槽 dump——槽7=0x6f0ec0d0（与 OGL 表 0x6f95d960 槽7=0x6f0e7750 对偶）；
    表尾内嵌 'CGxDeviceD3d\\CGxDeviceD3d.cpp' + 格式表 {0x16,0x17,0x18}
    （=E-0142 DAT_6f95d930，本刀落位=D3D 表尾内联）。构造器清零
    in_ECX[0x15f/0x160/0x161]（=字节 0x57c/0x580/0x584）。
E4  FUN_6f0e51f0 体：return *(int*)(this+0x9c)==0（字节 8B 81 9C 00 00 00 85 C0）。
E5  this+0x594&0x20000 = D3DCAPS9.Caps2.D3DCAPS2_FULLSCREENGAMMA(0x00020000)：
    pCaps=this+0x588（FUN_6f0ec240 经 this+0x580=IDirect3D9* vt+0x38=
    GetDeviceCaps(0,1,this+0x588) 填），0x594=caps+0xC=Caps2、0x5a4=caps+0x1C=
    DevCaps（&0x1000000=D3DDEVCAPS_PUREDEVICE 转存 this+0xbc）。

RVA→文件偏移按 PE 段表逐段换算（非固定 delta）。
用法：python -I probe_e0175_gamma_res.py <Game.dll 路径>
退出码非 0 = 字节与结论不符。
"""
import hashlib
import struct
import sys

EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
IMAGE_BASE = 0x6F000000
FUN_DISPATCH = 0x6F023310

# 20 宿主（桥侧 procedure_callers 契合，raw out-...-e0175a/b）
CALLERS = [
    0x6F023240, 0x6F1CBF80, 0x6F1F3E80, 0x6F1F48E0, 0x6F28C880,
    0x6F295BF0, 0x6F296D00, 0x6F298240, 0x6F298280, 0x6F2982F0,
    0x6F2986A0, 0x6F298700, 0x6F298FE0, 0x6F2E2790, 0x6F2EDD80,
    0x6F352D70, 0x6F3A0E00, 0x6F3A52B0, 0x6F3A5BC0, 0x6F3A75D0,
]
# 桥侧边界抽查（raw out-...-e0175c）：站点→宿主
BOUNDARY_CHECK = {
    0x6F2982AE: 0x6F298280, 0x6F298313: 0x6F2982F0, 0x6F28CA55: 0x6F28C880,
    0x6F3A5D72: 0x6F3A5BC0, 0x6F1CBFE2: 0x6F1CBF80,
}

VT_D3D = 0x6F95D87C
VT_OGL = 0x6F95D960

failures = []


def check(name, ok, detail=""):
    tag = "PASS" if ok else "FAIL"
    print("  [%s] %s %s" % (tag, name, detail))
    if not ok:
        failures.append(name)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    data = open(sys.argv[1], "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    print("目标: %s sha256=%s (%d B)" % (sys.argv[1], sha, len(data)))
    check("Game.dll 身份", sha == EXPECT_SHA256, sha)

    # PE 段表
    peoff = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, peoff + 6)[0]
    optsz = struct.unpack_from("<H", data, peoff + 20)[0]
    secs = []
    for i in range(nsec):
        b = peoff + 24 + optsz + i * 40
        vs, va, rs, ro = struct.unpack_from("<IIII", data, b + 8)
        secs.append((va, max(vs, rs), ro))
    def va2off(va):
        rva = va - IMAGE_BASE
        for v, sz, ro in secs:
            if v <= rva < v + sz:
                return ro + (rva - v)
        raise ValueError(hex(va))
    def rd(va, n):
        o = va2off(va)
        return data[o:o + n]
    def u32(va):
        return struct.unpack("<I", rd(va, 4))[0]
    def f32(va):
        return struct.unpack("<f", rd(va, 4))[0]

    print("== E3/双虚表 ==")
    d3d = struct.unpack("<45I", rd(VT_D3D, 180))
    ogl = struct.unpack("<45I", rd(VT_OGL, 180))
    check("D3D 槽7=FUN_6f0ec0d0", d3d[7] == 0x6F0EC0D0, hex(d3d[7]))
    check("OGL 槽7=FUN_6f0e7750", ogl[7] == 0x6F0E7750, hex(ogl[7]))
    check("D3D 槽14=FUN_6f0ecb40(ec6b0 caller)", d3d[14] == 0x6F0ECB40, hex(d3d[14]))
    tail = rd(VT_D3D + 180, 64)
    check("D3D 表尾格式表 {16,17,18}", tail[:12] == bytes.fromhex("160000001700000018000000"),
          tail[:12].hex())
    s = tail[12:].split(b"\x00")[0]
    check("D3D 表尾串 CGxDeviceD3d.cpp", s == b"CGxDeviceD3d\\CGxDeviceD3d.cpp", s)
    # 构造器 FUN_6f0e80f0: 56 8B F1 E8(rel32→0x6f0e3ee0) C7 06 7C D8 95 6F
    ctor = rd(0x6F0E80F0, 14)
    check("ctor 调基构造 0x6f0e3ee0", ctor[0] == 0x56 and ctor[1:3] == b"\x8b\xf1"
          and ctor[3] == 0xE8 and 0x6F0E80F0 + 3 + 5 + struct.unpack_from("<i", ctor, 4)[0] == 0x6F0E3EE0)
    check("ctor mov [esi],0x6f95d87c", ctor[8:14] == bytes.fromhex("c7067cd8956f"), ctor[8:14].hex())
    # 构造器清零 in_ECX[0x15f/0x160/0x161]（字节偏移 0x57c/0x580/0x584）
    body = rd(0x6F0E80F0, 0x220)
    seq = bytes.fromhex("c786") + struct.pack("<I", 0x15f * 4) + b"\x00\x00\x00\x00"
    check("ctor 清零 +0x57c (in_ECX[0x15f])", seq in body)
    seq = bytes.fromhex("c786") + struct.pack("<I", 0x160 * 4) + b"\x00\x00\x00\x00"
    check("ctor 清零 +0x580 (in_ECX[0x160])", seq in body)
    seq = bytes.fromhex("c786") + struct.pack("<I", 0x161 * 4) + b"\x00\x00\x00\x00"
    check("ctor 清零 +0x584 (in_ECX[0x161])", seq in body)

    print("== E2/pow 指数与常量 ==")
    check("[0x6f95d870]=32767.0 (RAND_MAX)", f32(0x6F95D870) == 32767.0, hex(u32(0x6F95D870)))
    check("[0x6f95668c]=1000.0", f32(0x6F95668C) == 1000.0, hex(u32(0x6F95668C)))
    check("[0x6f956ab0]=255.0", f32(0x6F956AB0) == 255.0, hex(u32(0x6F956AB0)))
    check("[0x6f95d874]=65535.0", f32(0x6F95D874) == 65535.0, hex(u32(0x6F95D874)))
    check("[0x6f95a884]=FLT_EPSILON", f32(0x6F95A884) == 2.384185791015625e-07)
    # IAT 0x6f94e414 → 导入名 rand
    hint_rva = u32(0x6F94E414)
    name = rd(IMAGE_BASE + hint_rva, 40).split(b"\x00")[0][2:]
    check("IAT[0x6f94e414]=rand", name == b"rand", name)
    # FUN_6f0e7750 关键指令锚
    a = rd(0x6F0E77CF, 6)
    check("7750: CALL [0x6f94e414]", a == bytes.fromhex("ff1514e4946f"), a.hex())
    a = rd(0x6F0E77DE, 8)
    check("7750: DIVSS XMM1,[0x6f95d870]", a == bytes.fromhex("f30f5e0d70d8956f"), a.hex())
    a = rd(0x6F0E7807, 3)
    check("7750: CVTPS2PD XMM1,XMM1", a == bytes.fromhex("0f5ac9"), a.hex())
    a = rd(0x6F0E7815, 5)
    check("7750: CALL pow(0x6f771f98)", a[:1] == b"\xe8" and 0x6F0E7815 + 5 + struct.unpack_from("<i", a, 1)[0] == 0x6F771F98)
    a = rd(0x6F0E785A, 6)
    check("7750: PUSH [EDI+0x57c](HDC)", a == bytes.fromhex("ffb77c050000"), a.hex())
    a = rd(0x6F0E7860, 6)
    check("7750: CALL [0x6f94e0c4](SetDeviceGammaRamp)", a == bytes.fromhex("ff15c4e0946f"), a.hex())
    # FUN_6f0ec0d0 关键指令锚（D3D 版）
    a = rd(0x6F0EC131, 10)
    check("ec0d0: TEST [EDI+0x594],0x20000", a == bytes.fromhex("f7879405000000000200"), a.hex())
    a = rd(0x6F0EC1E3, 3)
    check("ec0d0: MOV EAX,[EDI+0x584]", a == bytes.fromhex("8b8784050000")[:3], a.hex())
    a = rd(0x6F0EC1F7, 3)
    check("ec0d0: CALL [ECX+0x54](SetGammaRamp)", a == bytes.fromhex("ff5154"), a.hex())

    print("== E4/FUN_6f0e51f0 体 ==")
    a = rd(0x6F0E51F0, 8)
    check("51f0: XOR EAX,EAX; CMP [ECX+0x9c],EAX", a == bytes.fromhex("33c039819c000000"), a.hex())

    print("== E1/调用点全集 ==")
    toff = va2off(0x6F001000)
    tsz = va2off(0x6F001000 + 0x94CE9A) - toff
    t = data[toff:toff + tsz]
    sites = []
    for i in range(len(t) - 5):
        if t[i] == 0xE8:
            rel = struct.unpack_from("<i", t, i + 1)[0]
            va = 0x6F001000 + i
            if va + 5 + rel == FUN_DISPATCH:
                sites.append(va)
    check("调用点总数=50", len(sites) == 50, str(len(sites)))
    decoded = []
    for va in sites:
        off = va - 0x6F001000
        w = t[max(0, off - 12):off]
        st = None
        for j in range(len(w) - 1, -1, -1):
            if w[j] == 0x6A:
                rest = w[j + 2:]
                neutral = all(rest[k] in (0x8B, 0x89, 0x88, 0x33, 0x2B, 0x85, 0x87) for k in range(0, len(rest) - len(rest) % 2, 2))
                if neutral:
                    st = w[j + 1]
                    break
            if 0x50 <= w[j] <= 0x57:
                st = "reg"
                break
        decoded.append((va, st))
    consts = [d for d in decoded if isinstance(d[1], int)]
    dyn = [d for d in decoded if not isinstance(d[1], int)]
    check("常量状态站=49/动态=1", len(consts) == 49 and len(dyn) == 1, "%d/%d" % (len(consts), len(dyn)))
    check("唯一动态站=FUN_6f023240 内 0x6f0232e5", dyn[0][0] == 0x6F0232E5, hex(dyn[0][0]))
    st5 = [d for d in decoded if d[1] == 5]
    check("状态5 站=0x6f296d2e/0x6f3a760d", [hex(x[0]) for x in st5] == ["0x6f296d2e", "0x6f3a760d"])
    # 站点→宿主（邻近归属）+边界抽查
    hosts = {}
    for va, st in decoded:
        host = max(h for h in CALLERS if h <= va)
        hosts.setdefault(host, []).append((va, st))
    check("宿主组数=20", len(hosts) == 20, str(len(hosts)))
    for va, want in BOUNDARY_CHECK.items():
        host = max(h for h in CALLERS if h <= va)
        check("边界 %s→%s" % (hex(va), hex(want)), host == want)
    # 状态5 两站浮点源锚：movss xmm0,[eax+0x1f4]（f3 0f 10 80 f4 01 00 00）
    for va in (0x6F296D2E, 0x6F3A760D):
        w = rd(va - 48, 48)
        check("状态5 站 %s 前 48B 窗含 movss [eax+0x1f4]" % hex(va),
              bytes.fromhex("f30f1080f4010000") in w, w.hex())
    # FUN_6f296d00 序言（this+0x238 → +0x1f4 浮点）
    a = rd(0x6F296D00, 19)
    check("296d00: MOV EAX,[ECX+0x238]; MOVSS [EAX+0x1f4]",
          a == bytes.fromhex("558bec518b8138020000" "56f30f1080f4010000"), a.hex())

    print()
    print("== 调用分布（宿主→状态号集合，dec）==")
    for h in CALLERS:
        sts = sorted({st for va, st in hosts.get(h, []) if isinstance(st, int)})
        print("  %s: %s" % (hex(h), sts))

    print()
    if failures:
        print("FAILED: %d 项 -> %s" % (len(failures), failures))
        return 1
    print("ALL PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
