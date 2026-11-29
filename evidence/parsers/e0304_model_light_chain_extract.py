# e0304_model_light_chain_extract.py -- E-0304 模型光源链摘要生成器（v4，2026-11-29 菜单台账第 66 轮·纯取证）
#   零桥（capstone 直读盘面 Game.dll），零 REA job。从盘面字节独立钉定「模型 LITE 节点 → 引擎灯对象 →
#   全局灯表 → 逐物体选灯堆 → 设备八灯环 → glLightfv」全链与「带色顶点格式开 GL_COLOR_MATERIAL」门：
#   B 引擎灯对象布局/更新对；C 全局灯表与 CreateLight 调用方；D 选灯 FUN_6f0cc650（格键/上限/帧戳/权重/
#   上传灯数/八槽补禁）；E 堆比较器；F 设备接口（槽 33–38 真身、衰减系数设置站、逐灯增量发射）；
#   G COLOR_MATERIAL 门（顶点格式分派 [ctx+0x228]、起收站、GL 初态重放）；H LITE→灯创建体与逐帧更新；
#   I 模型语料（可选：解密 .mdx 路径——LITE 表与几何集受光表）。
#   v2 增补一（同日续作）：L 选灯位置调用形（CSpriteMini_ 基矩阵 × 对象记录枢轴均值）；M 设备 vtable 基/派生；
#   N 带色顶点格式适用域（v1 事实⑦后半勘正——模型批不走带色格式）；O 雾使能偏好门。
#   v3 增补二：P 模型批顶点流格式恒 2（未决④′闭）＋对象记录枢轴恒零⇒选灯位置＝模型实例世界原点（未决①′收口）。
#   v4 增补三：Q 场景灯 CLight／COmniLight 与胶合灯链（ApplyLight 语义、建灯工厂、登记链、FDF 关键字）——写码刀阻塞点登记。
#   结论＝模型灯经 FUN_6f13d9c0 直调 CreateLight 入全局灯表（E-0235 增补 bb「无直接对接」负结论勘误）；
#   设备 +0x4c8 域是逐灯脏旗而非使能镜像（E-0303 运行期注记「8 灯镜像全 0＝灯全禁」勘误）。
# 用法：python -I e0304_model_light_chain_extract.py <Game.dll> [<解密 .mdx>] [--summary]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEV_VFT = 0x6F95D738  # 设备基类 vftable（派生 0x6f95d960 覆写槽 26–32；槽 33..38 两表同体）


class Bin:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        self.sha256 = hashlib.sha256(d).hexdigest()
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        rva = struct.unpack_from("<I", d, e + 24 + 96 + 8)[0]  # PE32 DataDirectory[1] = import
        self.iat = {}
        i = 0
        while True:
            olt, _ts, _fc, nr, ft = struct.unpack_from("<IIIII", d, self.off(self.base + rva + 20 * i))
            if nr == 0:
                break
            thunk = olt or ft
            j = 0
            while True:
                v = self.word(self.base + thunk + 4 * j)
                if v == 0:
                    break
                if v & 0x80000000:  # 按序号导入
                    self.iat[self.base + ft + 4 * j] = "ordinal#%d" % (v & 0xFFFF)
                else:
                    self.iat[self.base + ft + 4 * j] = self.cstr(self.base + v + 2)
                j += 1
            i += 1

    def off(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + max(vsize, rsize):
                return raw + (va - sva)
        raise SystemExit("VA 0x%x 越界" % va)

    def word(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def f32(self, va):
        return struct.unpack_from("<f", self.data, self.off(va))[0]

    def cstr(self, va):
        o = self.off(va)
        return self.data[o:self.data.index(b"\0", o)].decode("ascii", "replace")

    def ins_map(self, va, n):
        """{地址: 'mnemonic op_str'}（入口起线性反汇编 n 字节）。"""
        o = self.off(va)
        return {i.address: "%s %s" % (i.mnemonic, i.op_str) for i in self.md.disasm(self.data[o:o + n], va)}

    def text_blob(self):
        name, sva, vsize, raw, rsize = self.text
        return sva, self.data[raw:raw + min(vsize, rsize)]

    def call_sites(self, target):
        """.text 内 E8 rel32 直调站（升序）。"""
        sva, blob = self.text_blob()
        hits = []
        for k in range(len(blob) - 5):
            if blob[k] == 0xE8:
                rel = struct.unpack_from("<i", blob, k + 1)[0]
                if sva + k + 5 + rel == target:
                    hits.append(sva + k)
        return hits


def mdx_chunks(d, off, end):
    out = []
    while off + 8 <= end:
        tag = d[off:off + 4]
        n = struct.unpack_from("<I", d, off + 4)[0]
        out.append((tag, off + 8, n))
        off += 8 + n
    return out


def u32(d, o):
    return struct.unpack_from("<I", d, o)[0]


def mdx_lights(d):
    """LITE（v800 无计数字段）：记录 {[incl][genIncl][名 80][objectId][parentId][flags][type][10×f32][键轨子块]}，
    incl 计入自身 4 字节；返回 (记录表, 子块 tag 集, 枢轴表)。"""
    top = {t: (o, n) for t, o, n in mdx_chunks(d, 4, len(d))}
    recs, tags = [], set()
    o, n = top[b"LITE"]
    p = o
    while p + 8 <= o + n:
        incl = u32(d, p)
        name = d[p + 8:p + 88].split(bytes([0]))[0].decode("ascii", "replace")
        oid, pid, flags, ltype = struct.unpack_from("<IIII", d, p + 88)
        # 文件序 f32：衰减起/衰减止/色 r,g,b/强度/环境 r,g,b/环境强度
        f = struct.unpack_from("<10f", d, p + 104)
        q = p + 144
        while q + 8 <= p + incl:
            t, so, sn = mdx_chunks(d, q, p + incl)[0]
            tags.add(t.decode("ascii"))
            q = so + sn
        recs.append((name, oid, pid, flags, ltype, f))
        p += incl
    piv = []
    if b"PIVT" in top:  # v800 无计数字段：n×(f32×3)
        o, n = top[b"PIVT"]
        for k in range(n // 12):
            piv.append(struct.unpack_from("<3f", d, o + 12 * k))
    return recs, sorted(tags), piv


def mdx_geosets(d):
    """GEOS/MTLS（v800 无计数字段）：返回 ([(nv, 材质下标, 层 (filter, shading) 表, UV 集数, 每集 float/顶点)], 材质数)。"""
    top = {t: (o, n) for t, o, n in mdx_chunks(d, 4, len(d))}
    mo, mn = top[b"MTLS"]
    mats = []
    p = mo
    while p + 20 <= mo + mn:
        incl = u32(d, p)
        layers = []
        q = p + 12  # [incl][priorityPlane][flags]
        if d[q:q + 4] == b"LAYS":  # 引擎改写档：层裹在 LAYS{count, n×层}
            q += 8
            for _k in range(u32(d, q - 4)):
                li = u32(d, q)
                fm, sf = struct.unpack_from("<II", d, q + 4)
                layers.append((fm, sf))
                q += li
        mats.append(layers)
        p += incl
    go, gn = top[b"GEOS"]
    elem = {b"VRTX": 12, b"NRMS": 12, b"PTYP": 4, b"PCNT": 4, b"PVTX": 2, b"GNDX": 1, b"MTGC": 4, b"MATS": 4}
    out = []
    p = go
    while p + 8 <= go + gn:
        incl = u32(d, p)
        end = p + incl
        q = p + 4
        nv = nsets = 0
        fpv = []
        while q + 8 <= end:
            tag = d[q:q + 4]
            if tag not in elem:
                break  # 尾段：材质下标起
            cnt = u32(d, q + 4)
            if tag == b"VRTX":
                nv = cnt
            q += 8 + elem[tag] * cnt
        mat_id = u32(d, q)
        # 尾段（引擎改写档 v800）：[材质][选择几何][选择旗][包围球 r+vec3+vec3][序列包围球 count + n×(r+vec3+vec3)]
        q += 12 + 28
        q += 4 + 28 * u32(d, q)
        if q + 8 <= end:
            assert d[q:q + 4] == b"UVAS", "UVAS 期望位非 UVAS"
            r = q + 8
            for _k in range(u32(d, q + 4)):
                assert d[r:r + 4] == b"UVBS", "UVAS 条目非 UVBS"
                cnt = u32(d, r + 4)
                fpv.append(2.0)
                nsets += 1
                r += 8 + 8 * cnt
            assert r == end, "UVAS 末尾未对齐几何集末尾"
        out.append((nv, mat_id, mats[mat_id], nsets, fpv))
        p = end
    return out, len(mats)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    summary_mode = "--summary" in sys.argv[1:]
    b = Bin(args[0])
    asserts = []

    def chk(desc, cond):
        asserts.append((bool(cond), desc))

    def pin(m, addr, expect, tag):
        chk("%s: %s" % (tag, expect), m.get(addr) == expect)

    L = []
    L.append("# E-0304 模型光源链·摘要（零桥 v4）")
    L.append("")
    L.append("A. 目标身份与 GL 导入名")
    L.append("  Game.dll sha256 = %s" % b.sha256)
    chk("Game.dll sha256 = 基准", b.sha256 == GAME_SHA256)
    for slot, want in ((0x6F94E554, "glEnable"), (0x6F94E558, "glEnableClientState"),
                       (0x6F94E548, "glDisable"), (0x6F94E54C, "glDisableClientState"),
                       (0x6F94E4B0, "glColorPointer"), (0x6F94E53C, "glColorMaterial"),
                       (0x6F94E518, "glLightfv"), (0x6F94E51C, "glLightf"), (0x6F94E49C, "glVertexPointer"),
                       (0x6F94E4A4, "glNormalPointer"), (0x6F94E4A0, "glTexCoordPointer"),
                       (0x6F94E4AC, "glDrawElements")):
        got = b.iat.get(slot)
        L.append("  IAT 0x%x = %s" % (slot, got))
        chk("IAT 0x%x = %s" % (slot, want), got == want)

    # ---------------- B 引擎灯对象 ----------------
    L.append("")
    L.append("B. 引擎灯对象 CGxuLight（构造 FUN_6f0e4430／更新对 FUN_6f0cc630·FUN_6f0cc9b0）")
    m = b.ins_map(0x6F0E4430, 0x70)
    for addr, ex in ((0x6F0E4436, "mov dword ptr [ecx + 8], 0"),
                     (0x6F0E4464, "mov dword ptr [ebp - 4], 0x3f800000"),
                     (0x6F0E446E, "mov dword ptr [ecx + 0x10], eax"),
                     (0x6F0E4473, "mov dword ptr [ecx], 0"),
                     (0x6F0E4479, "mov dword ptr [ecx + 4], 0"),
                     (0x6F0E4480, "mov dword ptr [ecx + 0x14], 0xff000000"),
                     (0x6F0E4487, "mov dword ptr [ecx + 0x18], 0xffffffff"),
                     (0x6F0E448E, "mov dword ptr [ecx + 0x1c], 0x3f800000"),
                     (0x6F0E4495, "mov dword ptr [ecx + 0x20], 0x3f800000")):
        pin(m, addr, ex, "e4430")
    L.append("  布局：+0 使能／+4 类型（0=方向光，非 0=点光；构造 0）／+8..+0x10 位置·方向（构造 (0,0,1)）／")
    L.append("        +0x14..+0x17 环境色 BGRA 字节（构造 00 00 00 ff）／+0x18..+0x1b 漫反射色 BGRA（构造 ff×4）／")
    L.append("        +0x1c 环境强度 1.0／+0x20 漫反射强度 1.0／+0x24 更新嵌套计数／+0x28 选灯权重（构造 +inf 0x7f800000）")
    m = b.ins_map(0x6F0CC610, 0x20)
    pin(m, 0x6F0CC616, "call 0x6f0cc630", "cc610")
    pin(m, 0x6F0CC61E, "mov dword ptr [eax], esi", "cc610")
    pin(m, 0x6F0CC621, "jmp 0x6f0cc9b0", "cc610")
    m = b.ins_map(0x6F0CC630, 0x10)
    pin(m, 0x6F0CC630, "inc dword ptr [0x6fbba1b8]", "cc630")
    pin(m, 0x6F0CC638, "inc dword ptr [ecx + 0x24]", "cc630")
    m = b.ins_map(0x6F0CC9B0, 0x10)
    pin(m, 0x6F0CC9B0, "dec dword ptr [ecx + 0x24]", "cc9b0")
    m = b.ins_map(0x6F0CC640, 0x10)
    pin(m, 0x6F0CC640, "mov byte ptr [0x6fb66538], 1", "cc640")
    L.append("  FUN_6f0cc610(灯, v)=置使能（先开更新后收更新）；FUN_6f0cc630(灯)=开更新：帧戳 [0x6fbba1b8]++、灯 +0x24++；")
    L.append("  FUN_6f0cc9b0=收更新（+0x24--）；FUN_6f0cc640=置强制重上传旗 [0x6fb66538]=1")
    L.append("  ⇒ 任何灯改动（逐帧位置写）都抬帧戳 ⇒ 选灯格缓存全失效、逐物体重选重上传")

    # ---------------- C 全局灯表 ----------------
    L.append("")
    L.append("C. 全局灯表与 CreateLight FUN_6f0cc450")
    m = b.ins_map(0x6F0CC450, 0xD2)
    pin(m, 0x6F0CC4A2, "call 0x6f0e4430", "cc450")
    pin(m, 0x6F0CC4A7, "mov dword ptr [esi + 0x24], 0", "cc450")
    pin(m, 0x6F0CC4AE, "mov dword ptr [esi + 0x28], 0x7f800000", "cc450")
    pin(m, 0x6F0CC4B9, "mov eax, dword ptr [0x6fbba150]", "cc450")
    pin(m, 0x6F0CC4C1, "cmp edi, dword ptr [0x6fbba14c]", "cc450")
    pin(m, 0x6F0CC507, "inc eax", "cc450")
    pin(m, 0x6F0CC508, "mov dword ptr [0x6fbba150], eax", "cc450")
    pin(m, 0x6F0CC50F, "mov dword ptr [ecx], esi", "cc450")
    m = b.ins_map(0x6F0CC530, 0x10)
    pin(m, 0x6F0CC536, "inc dword ptr [0x6fbba1b8]", "cc530")
    sites = b.call_sites(0x6F0CC450)
    L.append("  表：[0x6fbba150] 灯数／[0x6fbba154] 灯对象指针数组／[0x6fbba14c] 容量；帧戳 [0x6fbba1b8]")
    L.append("  CreateLight 调用站（E8）= %s" % " ".join("0x%x" % s for s in sites))
    chk("CreateLight 调用站 = 模型装载 0x6f132324·LITE 创建 0x6f13d9c7·场景 ctor 0x6f190ae6·0x6f707e9b",
        sites == [0x6F132324, 0x6F13D9C7, 0x6F190AE6, 0x6F707E9B])
    m = b.ins_map(0x6F190900, 0x240)
    pin(m, 0x6F190AE6, "call 0x6f0cc450", "190900")
    pin(m, 0x6F190AF2, "mov dword ptr [ecx + 0x20], eax", "190900")
    pin(m, 0x6F190B38, "xor edx, edx", "190900")
    pin(m, 0x6F190B3A, "call 0x6f0cc610", "190900")
    L.append("  场景 ctor：建灯存 [场景+0x20]，随即 FUN_6f0cc610(灯, 0)=禁用（场景缺省灯初始禁用）")

    # ---------------- D 选灯 ----------------
    L.append("")
    L.append("D. 逐物体选灯 FUN_6f0cc650(ecx=调用方上限, 栈=物体位置 xyz)  调用站 = %s" %
             " ".join("0x%x" % s for s in b.call_sites(0x6F0CC650)))
    m = b.ins_map(0x6F13A510, 0x90)
    pin(m, 0x6F13A542, "mov ecx, 8", "13a510")
    pin(m, 0x6F13A547, "call 0x6f0cc650", "13a510")
    chk("选灯调用站 = 模型批带 0x6f13a547（ecx=8）+世界带 0x6f73a874",
        b.call_sites(0x6F0CC650) == [0x6F13A547, 0x6F73A874])
    m = b.ins_map(0x6F0CC650, 0x354)
    pin(m, 0x6F0CC659, "cmp dword ptr [0x6fbba150], 0", "cc650")
    pin(m, 0x6F0CC676, "mov eax, dword ptr [0x6fb6653c]", "cc650")
    pin(m, 0x6F0CC67B, "cmp ecx, eax", "cc650")
    pin(m, 0x6F0CC67D, "cmovb eax, ecx", "cc650")
    pin(m, 0x6F0CC687, "mulss xmm0, dword ptr [0x6f95d4d4]", "cc650")
    pin(m, 0x6F0CC6FF, "mov eax, 0x80041", "cc650")
    pin(m, 0x6F0CC717, "imul eax, eax, 0xffffe001", "cc650")
    pin(m, 0x6F0CC786, "cmp dword ptr [ebx + 0x28], eax", "cc650")
    pin(m, 0x6F0CC7A0, "call 0x6f0e3430", "cc650")
    pin(m, 0x6F0CC7BC, "cmp dword ptr [esi], 0", "cc650")
    pin(m, 0x6F0CC7C5, "cmp dword ptr [esi + 4], 0", "cc650")
    pin(m, 0x6F0CC7F0, "ucomiss xmm0, dword ptr [0x6f950d8c]", "cc650")
    pin(m, 0x6F0CC836, "call 0x6f771f7a", "cc650")
    pin(m, 0x6F0CC846, "mulss xmm0, dword ptr [esp + 0x38]", "cc650")
    pin(m, 0x6F0CC84C, "mulss xmm1, dword ptr [esp + 0x34]", "cc650")
    pin(m, 0x6F0CC85E, "movss xmm0, dword ptr [esi + 0x20]", "cc650")
    pin(m, 0x6F0CC863, "divss xmm0, xmm1", "cc650")
    pin(m, 0x6F0CC86E, "addss xmm0, dword ptr [esi + 0x1c]", "cc650")
    pin(m, 0x6F0CC879, "movss dword ptr [esi + 0x28], xmm0", "cc650")
    pin(m, 0x6F0CC87E, "call 0x6f0cc0e0", "cc650")
    pin(m, 0x6F0CC893, "mov eax, dword ptr [0x6fbba178]", "cc650")
    pin(m, 0x6F0CC89C, "dec eax", "cc650")
    pin(m, 0x6F0CC89F, "cmovb esi, eax", "cc650")
    pin(m, 0x6F0CC8E9, "mov dword ptr [ebx + 0x1c], esi", "cc650")
    pin(m, 0x6F0CC8F8, "call 0x6f0cbfa0", "cc650")
    pin(m, 0x6F0CC8FD, "mov dword ptr [esi + edi*4], eax", "cc650")
    pin(m, 0x6F0CC958, "call 0x6f0e3410", "cc650")
    pin(m, 0x6F0CC963, "cmp esi, 8", "cc650")
    pin(m, 0x6F0CC974, "call 0x6f0e33f0", "cc650")
    pin(m, 0x6F0CC992, "ret 0xc", "cc650")
    chk("常量 0x6f95d4d4 = 1/1024", b.f32(0x6F95D4D4) == 0.0009765625)
    chk("常量 0x6f950d8c = 1.0", b.f32(0x6F950D8C) == 1.0)
    m = b.ins_map(0x6F0CC9A0, 0x20)
    pin(m, 0x6F0CC9A0, "mov eax, 8", "cc9a0")
    pin(m, 0x6F0CC9A7, "cmovb eax, ecx", "cc9a0")
    pin(m, 0x6F0CC9AA, "mov dword ptr [0x6fb6653c], eax", "cc9a0")
    chk("上限全局量 [0x6fb6653c] 静态初值 = 8", b.word(0x6FB6653C) == 8)
    sites = b.call_sites(0x6F0CC9A0)
    m = b.ins_map(0x6F023310, 0x1A0)
    pin(m, 0x6F023450, "mov ecx, 8", "23310")
    pin(m, 0x6F02345E, "call 0x6f0cc9a0", "23310")
    pin(m, 0x6F02346F, "mov ecx, 4", "23310")
    pin(m, 0x6F023474, "call 0x6f0cc9a0", "23310")
    pin(m, 0x6F023485, "mov ecx, 1", "23310")
    pin(m, 0x6F02348A, "call 0x6f0cc9a0", "23310")
    chk("上限设置器调用站 = 设置分派体 FUN_6f023310 三站",
        sites == [0x6F02345E, 0x6F023474, 0x6F02348A])
    L.append("  流程：灯数 0 ⇒ 直返；cap=min(ecx,[0x6fb6653c])；格键=(iy<<16)|(ix&0xffff)，ix/iy=floor((pos+")
    L.append("  [0x6fb66540])·1/1024)，桶=键 mod 0x2001；格缓存 [格+0x28]==帧戳 ⇒ 复用，否则重算：")
    L.append("  取全局衰减对 (a,b)=FUN_6f0e3430 → 逐灯（跳过未使能）：点光（+4≠0，位置≠(0,0,1)）权重 =")
    L.append("  [+0x20]/(1 + d·a + d²·b) + [+0x1c]，d=|物体位置−灯位|；方向光（+4==0）权重 = [+0x20]+[0x1c]；")
    L.append("  入堆 FUN_6f0cc0e0。上传灯数 n = min(堆内灯数−1, cap)；弹堆 n 次依次写格表；")
    L.append("  逐槽 FUN_6f0e3410(i, 灯)，i=n..7 补 FUN_6f0e33f0(i, 0)。")
    L.append("  上限：设置值 0→1／1→4／其余→8（设置分派臂：值 0 ⇒ ecx=1，值 1 ⇒ ecx=4，否则 ecx=8），")
    L.append("  设置器再钳 min(v,8)；静态初值 8；模型批带调用入参 ecx=8。")

    # ---------------- E 堆比较器 ----------------
    L.append("")
    L.append("E. 选灯堆 FUN_6f0cc0e0（入堆）／FUN_6f0cbfa0（取堆顶）")
    m = b.ins_map(0x6F0CC0E0, 0x80)
    pin(m, 0x6F0CC0EB, "call 0x6f0cc190", "cc0e0")
    pin(m, 0x6F0CC10A, "mov edi, dword ptr [ebx + 4]", "cc0e0")
    pin(m, 0x6F0CC110, "cmp edi, dword ptr [ecx + 4]", "cc0e0")
    pin(m, 0x6F0CC117, "sete bl", "cc0e0")
    pin(m, 0x6F0CC11C, "movss xmm0, dword ptr [ebx + 0x28]", "cc0e0")
    pin(m, 0x6F0CC121, "comiss xmm0, dword ptr [ecx + 0x28]", "cc0e0")
    pin(m, 0x6F0CC125, "setae bl", "cc0e0")
    m = b.ins_map(0x6F0CBFA0, 0xC0)
    pin(m, 0x6F0CBFAF, "mov edx, dword ptr [eax + 4]", "cbfa0")
    pin(m, 0x6F0CBFB2, "mov eax, dword ptr [eax + ecx*4 - 4]", "cbfa0")
    pin(m, 0x6F0CBFD6, "mov eax, edx", "cbfa0")
    L.append("  比较器：主键=灯 +4（方向光 0 压过点光非 0）；同键比权重 [+0x28]（子≥父上浮，等值后入先出）；")
    L.append("  取堆返回 heap[1]（堆顶）⇒ 上传序＝方向光在前、点光按权重降序。")

    # ---------------- F 设备接口 ----------------
    L.append("")
    L.append("F. 设备接口（vftable 0x%x）" % DEV_VFT)
    slots = [b.word(DEV_VFT + 4 * k) for k in range(33, 39)]
    L.append("  槽33=0x%x 槽34=0x%x 槽35=0x%x 槽36=0x%x 槽37=0x%x 槽38=0x%x" % tuple(slots))
    chk("槽33..38 = 6f0e5690/5660/5760/5140/57e0/5840",
        slots == [0x6F0E5690, 0x6F0E5660, 0x6F0E5760, 0x6F0E5140, 0x6F0E57E0, 0x6F0E5840])
    m = b.ins_map(0x6F0E5760, 0x30)
    pin(m, 0x6F0E5768, "movss dword ptr [ecx + 0x36c], xmm0", "e5760")
    pin(m, 0x6F0E5775, "movss dword ptr [ecx + 0x370], xmm0", "e5760")
    pin(m, 0x6F0E577E, "ret 8", "e5760")
    m = b.ins_map(0x6F0E5740, 0x20)
    pin(m, 0x6F0E5746, "mov edx, dword ptr [ecx + 0x36c]", "e5740")
    pin(m, 0x6F0E5751, "mov ecx, dword ptr [ecx + 0x370]", "e5740")
    m = b.ins_map(0x6F0E3430, 0x20)
    pin(m, 0x6F0E3432, "mov ecx, dword ptr [0x6fbc5420]", "e3430")
    pin(m, 0x6F0E3438, "call 0x6f0e5740", "e3430")
    m = b.ins_map(0x6F0E3440, 0x30)
    pin(m, 0x6F0E3443, "mov ecx, dword ptr [0x6fbc5420]", "e3440")
    pin(m, 0x6F0E3463, "call dword ptr [eax + 0x8c]", "e3440")
    pin(m, 0x6F0E346A, "ret 8", "e3440")
    sites = b.call_sites(0x6F0E3440)
    m = b.ins_map(0x6F027E20, 0x18B)
    pin(m, 0x6F027F94, "mov dword ptr [esp], 0", "27e20")
    pin(m, 0x6F027F8C, "mov dword ptr [esp + 4], 0x3a03126f", "27e20")
    pin(m, 0x6F027F9B, "call 0x6f0e3440", "27e20")
    chk("衰减设置包装唯一调用站 = 设备初始化 FUN_6f027e20@0x6f027f9b", sites == [0x6F027F9B])
    chk("二次衰减常量 0x3a03126f ≈ 0.0005", abs(struct.unpack("<f", struct.pack("<I", 0x3A03126F))[0] - 0.0005) < 1e-9)
    m = b.ins_map(0x6F0E5140, 0x50)
    for addr, ex in ((0x6F0E514B, "movss dword ptr [ecx + 0x378], xmm0"),
                     (0x6F0E5158, "movss dword ptr [ecx + 0x37c], xmm0"),
                     (0x6F0E5165, "mov dword ptr [ecx + 0x374], eax"),
                     (0x6F0E516E, "movss dword ptr [ecx + 0x380], xmm0"),
                     (0x6F0E5176, "mov dword ptr [ecx + 0x384], eax"),
                     (0x6F0E517D, "ret 0x14")):
        pin(m, addr, ex, "e5140")
    m = b.ins_map(0x6F0E3390, 0x54)
    pin(m, 0x6F0E33CA, "call dword ptr [eax + 0x90]", "e3390")
    pin(m, 0x6F0E33D2, "ret 0x10", "e3390")
    L.append("  槽35 FUN_6f0e5760=衰减设置：[ctx+0x36c]=线性、[ctx+0x370]=二次（ret 8）；取值 FUN_6f0e5740→包装")
    L.append("  FUN_6f0e3430(选灯逐物调用)；设置包装 FUN_6f0e3440 唯一调用站=设备初始化：线性=0、二次=0x3a03126f")
    L.append("  （=0.0005）。槽36 FUN_6f0e5140（ret 0x14）=雾五值：[ctx+0x374] 模式 int、+0x378/+0x37c/+0x380 三")
    L.append("  f32、+0x384 色 dword（紧邻基态 0x388）；包装 FUN_6f0e3390（调用站=场景雾施加带）——非衰减。")
    m = b.ins_map(0x6F0EAD80, 0x4B0)
    for addr, ex in ((0x6F0EAD93, "movss xmm1, dword ptr [edi + 0x36c]"),
                     (0x6F0EADA3, "ucomiss xmm0, xmm1"),
                     (0x6F0EADB4, "ucomiss xmm0, dword ptr [edi + 0x370]"),
                     (0x6F0EADEF, "lea edx, [edi + 0x4c8]"),
                     (0x6F0EAE02, "lea esi, [edi + 0x238]"),
                     (0x6F0EAE13, "cmp dword ptr [edx], 0"),
                     (0x6F0EAFD7, "cmp dword ptr [edx], 0"),
                     (0x6F0EAFDA, "je 0x6f0eb178"),
                     (0x6F0EAFEC, "test ecx, ecx"),
                     (0x6F0EAFF0, "call dword ptr [0x6f94e554]"),
                     (0x6F0EAFF8, "call dword ptr [0x6f94e548]"),
                     (0x6F0EB004, "cmp eax, dword ptr [esi + 8]"),
                     (0x6F0EB024, "mulss xmm4, dword ptr [0x6f95fa08]"),
                     (0x6F0EB059, "push 0x1200"),
                     (0x6F0EB08A, "call dword ptr [0x6f94e518]"),
                     (0x6F0EB0B6, "mulss xmm4, dword ptr [0x6f95fa08]"),
                     (0x6F0EB0EB, "push 0x1201"),
                     (0x6F0EB11C, "call dword ptr [0x6f94e518]"),
                     (0x6F0EB18D, "push 0x1208"),
                     (0x6F0EB1AA, "push 0x1209"),
                     (0x6F0EAFC0, "push 0x1203"),
                     (0x6F0EB1CD, "add esi, 0x24"),
                     (0x6F0EB172, "mov dword ptr [edx], 0")):
        pin(m, addr, ex, "ead80")
    chk("常量 0x6f95fa08 = 1/255", abs(b.f32(0x6F95FA08) - 1.0 / 255.0) < 1e-9)
    L.append("  逐灯增量环 FUN_6f0ead80（每 draw 调用）：灯记录=ctx+0x22c+i·0x24（+0 使能/+4 类型/+8..+0x10 位置·")
    L.append("  方向/+0x14 环境强度/+0x18..+0x1a 环境色 BGRA/+0x1c 漫反射强度/+0x20..+0x22 漫反射色 BGRA）；")
    L.append("  +0x4c8+i 是逐灯**脏旗**（应用后清 0），+0x3a8+i·0x24 是已施镜像；灯数硬编码 8。")
    L.append("  发射：GL_POSITION(0x1203)（方向光取负归一 w=0／点光 (x,y,z,1)）→ 使能变化时 glEnable/glDisable")
    L.append("  → GL_AMBIENT(0x1200)=环境色字节×环境强度×1/255；GL_DIFFUSE(0x1201)=漫反射色字节×漫反射强度×1/255；")
    L.append("  衰减对变化时逐灯 glLightf(GL_LINEAR_ATTENUATION 0x1208 / GL_QUADRATIC_ATTENUATION 0x1209)。")
    L.append("  GL 公开枚举：0x1200 AMBIENT／0x1201 DIFFUSE／0x1202 SPOT_DIRECTION／0x1203 POSITION／")
    L.append("  0x1208 LINEAR_ATTENUATION／0x1209 QUADRATIC_ATTENUATION（E-0022/E-0234 旧标 Diffuse/Specular、")
    L.append("  Constant/Linear 均错一位）。glLight 参考页：浮点参数直接映射、**不钳制**。")

    # ---------------- G COLOR_MATERIAL ----------------
    L.append("")
    L.append("G. 带色顶点格式起收站与 GL_COLOR_MATERIAL 门")
    m = b.ins_map(0x6F0F12F0, 0x90)
    for addr, ex in ((0x6F0F12F2, "mov edi, dword ptr [ecx + 0xba4]"),
                     (0x6F0F12F8, "push 0x8076"),
                     (0x6F0F12FD, "call dword ptr [0x6f94e558]"),
                     (0x6F0F1306, "push 0x1401"),
                     (0x6F0F130B, "push 4"),
                     (0x6F0F130D, "call dword ptr [0x6f94e4b0]"),
                     (0x6F0F1313, "push 0xb57"),
                     (0x6F0F1318, "call dword ptr [0x6f94e554]")):
        pin(m, addr, ex, "f12f0")
    m = b.ins_map(0x6F0F1730, 0x20)
    pin(m, 0x6F0F1730, "push 0x8076", "f1730")
    pin(m, 0x6F0F1735, "call dword ptr [0x6f94e54c]", "f1730")
    pin(m, 0x6F0F173B, "push 0xb57", "f1730")
    pin(m, 0x6F0F1740, "call dword ptr [0x6f94e548]", "f1730")
    m = b.ins_map(0x6F0F1370, 0x326)
    pin(m, 0x6F0F1378, "mov eax, dword ptr [esi + 0x224]", "f1370")
    pin(m, 0x6F0F15C0, "mov eax, dword ptr [esi + 0x228]", "f1370")
    pin(m, 0x6F0F15C6, "cmp eax, 5", "f1370")
    pin(m, 0x6F0F15CF, "jmp dword ptr [eax*4 + 0x6f0f1690]", "f1370")
    tbl = [b.word(0x6F0F1690 + 4 * k) for k in range(6)]
    L.append("  顶点格式分派 FUN_6f0f1370：[ctx+0x224] 位置·法线源（0 全局缓冲／1 软件变换）；[ctx+0x228] 六档")
    L.append("  跳表 0x6f0f1690 = %s" % " ".join("0x%x" % t for t in tbl))
    chk("跳表 = 15d6/15f9/161c/163f/1662/166b",
        tbl == [0x6F0F15D6, 0x6F0F15F9, 0x6F0F161C, 0x6F0F163F, 0x6F0F1662, 0x6F0F166B])
    m2 = b.ins_map(0x6F0F15D6, 0x20)
    pin(m2, 0x6F0F15D8, "call 0x6f0f1730", "分派档0")
    m2 = b.ins_map(0x6F0F15F9, 0x20)
    pin(m2, 0x6F0F15FB, "call 0x6f0f12f0", "分派档1")
    m2 = b.ins_map(0x6F0F161C, 0x20)
    pin(m2, 0x6F0F161E, "call 0x6f0f1730", "分派档2")
    m2 = b.ins_map(0x6F0F163F, 0x20)
    pin(m2, 0x6F0F1641, "call 0x6f0f12f0", "分派档3")
    m2 = b.ins_map(0x6F0F1662, 0x20)
    pin(m2, 0x6F0F1664, "call 0x6f0f1730", "分派档4")
    m2 = b.ins_map(0x6F0F166B, 0x20)
    pin(m2, 0x6F0F166D, "call 0x6f0f12f0", "分派档5")
    L.append("  起站 FUN_6f0f12f0：glEnableClientState(GL_COLOR_ARRAY)→glColorPointer(4, GL_UNSIGNED_BYTE, 0,")
    L.append("  [ctx+0xba4])（缓冲 BGRA 逐顶点字节洗牌成 RGBA）→**glEnable(GL_COLOR_MATERIAL)**；收站")
    L.append("  FUN_6f0f1730 关两者。[ctx+0x228] 奇数档（1/3/5）起、偶数档（0/2/4）收。")
    m = b.ins_map(0x6F0EA500, 0x530)
    pin(m, 0x6F0EA9D9, "mov esi, dword ptr [0x6f94e554]", "ea500")
    pin(m, 0x6F0EA9DF, "push 0xb57", "ea500")
    pin(m, 0x6F0EA9E4, "call esi", "ea500")
    pin(m, 0x6F0EA9E6, "push 0x1602", "ea500")
    pin(m, 0x6F0EA9EB, "push 0x408", "ea500")
    pin(m, 0x6F0EA9F0, "call dword ptr [0x6f94e53c]", "ea500")
    L.append("  GL 初态重放 FUN_6f0ea500：glColorMaterial(GL_FRONT 0x408, GL_AMBIENT_AND_DIFFUSE 0x1602) 后")
    L.append("  glEnable(GL_COLOR_MATERIAL)。⇒ 带色顶点几何：逐顶点色接管材质环境/漫反射（引擎 glMaterialfv 的")
    L.append("  AMBIENT_AND_DIFFUSE 对之无效），GL_LIGHTING 合成=EMISSION + 顶点色×(模型环境光[恒黑]+Σ灯)。")
    L.append("  起收站调用站：起=%s；收=%s" % (" ".join("0x%x" % s for s in b.call_sites(0x6F0F12F0)),
                                         " ".join("0x%x" % s for s in b.call_sites(0x6F0F1730))))
    m = b.ins_map(0x6F0F1A40, 0x120)
    for addr, ex in ((0x6F0F1A94, "cmp dword ptr [ebx + 0x228], 3"),
                     (0x6F0F1ABE, "push 0x24"),
                     (0x6F0F1AC7, "call dword ptr [0x6f94e49c]"),
                     (0x6F0F1AD8, "call dword ptr [0x6f94e4a4]"),
                     (0x6F0F1AE9, "push 4"),
                     (0x6F0F1AEB, "call dword ptr [0x6f94e4b0]"),
                     (0x6F0F1AFE, "call dword ptr [0x6f94e4a0]"),
                     (0x6F0F1B0A, "push 0x8075"),
                     (0x6F0F1B11, "push 0x8076"),
                     (0x6F0F1B18, "push 0xb57"),
                     (0x6F0F1B1D, "call dword ptr [0x6f94e554]"),
                     (0x6F0F1B2F, "push 0x1403"),
                     (0x6F0F1B41, "call dword ptr [0x6f94e4ac]")):
        pin(m, addr, ex, "f1a40")
    L.append("  交织绘制站 FUN_6f0f1a40（[ctx+0x228]==3 支）：交织缓冲 [ctx+0xbcc] 步长 0x24={位置 3f, 法线 3f, 色 u8×4")
    L.append("  (+0x18，BGRA 字节洗牌成 RGBA), UV 2f(+0x1c)}；四指针绑定后 glEnableClientState(NORMAL/COLOR_ARRAY)、")
    L.append("  **glEnable(GL_COLOR_MATERIAL)**，再 glDrawElements。（交织路适用域见 N 段——不是模型批路。）")

    # ---------------- H LITE→灯 ----------------
    L.append("")
    L.append("H. LITE→灯创建（FUN_6f13d9c0 内）与逐帧更新步 FUN_6f77f2d0")
    m = b.ins_map(0x6F13D9C0, 0x100)
    for addr, ex in ((0x6F13D9C7, "call 0x6f0cc450"),
                     (0x6F13D9CE, "mov dword ptr [esi], edi"),
                     (0x6F13D9DA, "call 0x6f0cc630"),
                     (0x6F13D9F9, "sete cl"),
                     (0x6F13D9FC, "mov dword ptr [edx + 4], ecx"),
                     (0x6F13DA01, "movss xmm0, dword ptr [ebx + 0x100]"),
                     (0x6F13DA09, "mulss xmm0, xmm1"),
                     (0x6F13DA13, "mov byte ptr [edx + 0x1a], al"),
                     (0x6F13DA16, "movss xmm0, dword ptr [ebx + 0xfc]"),
                     (0x6F13DA26, "mov byte ptr [edx + 0x19], al"),
                     (0x6F13DA29, "movss xmm0, dword ptr [ebx + 0xf8]"),
                     (0x6F13DA39, "mov byte ptr [edx + 0x18], al"),
                     (0x6F13DA3C, "mov eax, dword ptr [ebx + 0x11c]"),
                     (0x6F13DA42, "mov dword ptr [edx + 0x20], eax"),
                     (0x6F13DA45, "movss xmm0, dword ptr [ebx + 0x140]"),
                     (0x6F13DA55, "mov byte ptr [edx + 0x16], al"),
                     (0x6F13DA58, "movss xmm0, dword ptr [ebx + 0x13c]"),
                     (0x6F13DA68, "mov byte ptr [edx + 0x15], al"),
                     (0x6F13DA6B, "movss xmm0, dword ptr [ebx + 0x138]"),
                     (0x6F13DA7B, "mov byte ptr [edx + 0x14], al"),
                     (0x6F13DA7E, "mov eax, dword ptr [ebx + 0x15c]"),
                     (0x6F13DA84, "mov dword ptr [edx + 0x1c], eax"),
                     (0x6F13DA87, "mov dword ptr [edx], 0"),
                     (0x6F13DA8E, "jmp 0x6f0cc9b0")):
        pin(m, addr, ex, "13d9c0")
    chk("常量 0x6f956ab0 = 255.0", b.f32(0x6F956AB0) == 255.0)
    m = b.ins_map(0x6F77F2D0, 0xE0)
    for addr, ex in ((0x6F77F30D, "call 0x6f0cc630"),
                     (0x6F77F31A, "mov dword ptr [ebp - 0xc], 0x3f800000"),
                     (0x6F77F325, "mov dword ptr [ebp - 0x10], 0x3f800000"),
                     (0x6F77F33A, "call 0x6f77d350"),
                     (0x6F77F34B, "movss xmm0, dword ptr [ebp - 0xc]"),
                     (0x6F77F352, "comiss xmm0, dword ptr [0x6f950d84]"),
                     (0x6F77F35C, "mov dword ptr [esi], eax"),
                     (0x6F77F360, "je 0x6f77f3ad"),
                     (0x6F77F36B, "call 0x6f77efe0"),
                     (0x6F77F379, "call 0x6f77f250"),
                     (0x6F77F380, "call 0x6f77f1d0"),
                     (0x6F77F385, "cmp dword ptr [esi + 4], 0"),
                     (0x6F77F38E, "lea edx, [esi + 8]"),
                     (0x6F77F398, "movq qword ptr [edx], xmm0"),
                     (0x6F77F39F, "mov dword ptr [edx + 8], eax")):
        pin(m, addr, ex, "77f2d0")
    L.append("  创建：灯=CreateLight()，存 [灯容器]; 开更新；+4 = (节点+0xa4 类型==0)（Omni ⇒ 点光）；")
    L.append("  漫反射色字节 = int(节点 +0x100/+0xfc/+0xf8 × 255) → +0x1a/+0x19/+0x18 (R,G,B)；+0x20 = 节点 +0x11c")
    L.append("  （强度原值）；环境色字节 = int(+0x140/+0x13c/+0x138 × 255) → +0x16/+0x15/+0x14；+0x1c = 节点 +0x15c；")
    L.append("  +0 = 0（创建即禁用）；收更新。")
    L.append("  逐帧：灯=取自 [ctx+0x48]+0x14]+[节点+0xac]×4；开更新；可见度采样（缺省 1.0）；使能=(可见>0)，")
    L.append("  使能才续跑轨采样三体；点光（+4≠0）位置=[节点世界平移]（3 f32）。无轨缺省 1.0 ⇒ 逐帧使能并更新。")

    # ---------------- I 模型语料 ----------------
    L.append("")
    if len(args) > 1:
        md = open(args[1], "rb").read()
        msha = hashlib.sha256(md).hexdigest()
        L.append("I. 模型语料（解密 .mdx，%d 字节，sha256 %s）" % (len(md), msha))
        chk("mdx 魔数 MDLX", md[:4] == b"MDLX")
        recs, tags, piv = mdx_lights(md)
        L.append("  LITE %d 条（子块 tag 集：%s）" % (len(recs), ",".join(tags) if tags else "无"))
        for name, oid, pid, flags, ltype, f in recs:
            p = piv[oid] if oid < len(piv) else None
            L.append("    %-8s objectId=%d 类型=%d 衰减[%g,%g] 色(%.6g,%.6g,%.6g) 强度=%g 环境(%g,%g,%g,%g) 枢轴=(%g, %g, %g)"
                     % ((name, oid, ltype) + f + (p if p else (0, 0, 0))))
        chk("LITE 5 条、全为类型 0（Omni）", len(recs) == 5 and all(r[4] == 0 for r in recs))
        chk("LITE 强度集 = {240,280,170,265,240}", sorted(r[5][5] for r in recs) == [170, 240, 240, 265, 280])
        chk("LITE 环境强度全 0、环境色全 1", all(r[5][9] == 0.0 and r[5][6:9] == (1.0, 1.0, 1.0) for r in recs))
        chk("LITE 无键轨子块（KLAI/KLAC/KLAV 全无）", not tags)
        geos, nmats = mdx_geosets(md)
        L.append("  MTLS %d 材质；GEOS %d 几何集" % (nmats, len(geos)))
        shaded = []
        for gi, (nv, mid, layers, nsets, fpv) in enumerate(geos):
            unsh = any(sf & 0x1 for _fm, sf in layers)
            if not unsh:
                shaded.append(gi)
            L.append("    gs%-2d 顶点 %-5d 材质 %-2d 层 %s UV 集 %d(%.0f f/顶点) %s"
                     % (gi, nv, mid, " ".join("f%d/s%#x" % l for l in layers), nsets, fpv[0] if fpv else 0,
                        "Unshaded" if unsh else "受光"))
        chk("几何集 18；每集恰 1 套 UV（2 f32/顶点）= 无逐顶点色数据",
            len(geos) == 18 and all(n == 1 and f == [2.0] for _nv, _m, _l, n, f in geos))
        chk("受光几何集 13（层 shading 无 0x1）：gs0–5,8–11,15–17；Unshaded 5：gs6,7,12,13,14",
            shaded == [0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 15, 16, 17])
    else:
        L.append("I. 模型语料：未提供 .mdx 路径（本段跳过；在档摘要以解密档路径重跑）")

    # ---------------- J 勘误 ----------------
    L.append("")
    # ---------------- L 选灯物体位置来源（未决①收窄） ----------------
    L.append("")
    L.append("L. 选灯物体位置来源（调用形）：FUN_6f13a0e0(精灵, 对象) → FUN_6f13a510(精灵, 对象, 对象记录)")
    m = b.ins_map(0x6F13A0E0, 0x60)
    for addr, ex in ((0x6F13A0EC, "cmp dword ptr [edi + 0x10], 0"),
                     (0x6F13A0F6, "mov ebx, dword ptr [edi + 0xc]"),
                     (0x6F13A109, "push ebx"),
                     (0x6F13A10A, "call 0x6f13a510")):
        pin(m, addr, ex, "13a0e0")
    m = b.ins_map(0x6F138210, 0xD0)
    for addr, ex in ((0x6F138279, "mov ecx, dword ptr [eax + 0xc]"),
                     (0x6F13827C, "mov edx, ecx"),
                     (0x6F13827E, "mov ecx, dword ptr [ecx + 0x14]"),
                     (0x6F138281, "call 0x6f13a0e0")):
        pin(m, addr, ex, "138210")
    m = b.ins_map(0x6F13A510, 0x100)
    for addr, ex in ((0x6F13A516, "lea eax, [ecx + 0x64]"),
                     (0x6F13A51E, "mov edi, dword ptr [ebp + 8]"),
                     (0x6F13A521, "mov esi, edx"),
                     (0x6F13A523, "push eax"),
                     (0x6F13A524, "lea edx, [edi + 0x10c]"),
                     (0x6F13A52A, "call 0x6f1aa530"),
                     (0x6F13A542, "mov ecx, 8"),
                     (0x6F13A547, "call 0x6f0cc650")):
        pin(m, addr, ex, "13a510")
    m = b.ins_map(0x6F1AA530, 0x80)
    for addr, ex in ((0x6F1AA533, "mov eax, dword ptr [ebp + 8]"),
                     (0x6F1AA536, "movss xmm2, dword ptr [edx]"),
                     (0x6F1AA547, "mulss xmm0, dword ptr [eax]"),
                     (0x6F1AA558, "movss xmm0, dword ptr [eax + 0x18]"),
                     (0x6F1AA56E, "addss xmm1, dword ptr [eax + 0x24]"),
                     (0x6F1AA573, "movss dword ptr [ecx], xmm1")):
        pin(m, addr, ex, "1aa530")
    m = b.ins_map(0x6F1375C0, 0x200)
    for addr, ex in ((0x6F137620, "lea eax, [ebx + 0x64]"),
                     (0x6F137623, "push eax"),
                     (0x6F137624, "lea edx, [esi + 0x10c]"),
                     (0x6F13762D, "call 0x6f1aa530"),
                     (0x6F137637, "call 0x6f137af0")):
        pin(m, addr, ex, "1375c0")
    L.append("  FUN_6f1aa530(out=ECX, 点=EDX, 3×4 矩阵=栈参)：out = M·点（列主序 3×4，[m+0x18/0x1c/0x20]=平移）。")
    L.append("  FUN_6f13a510：位置 = M([精灵+0x64]) × [对象记录+0x10c]（三 f32）→ FUN_6f0cc650(8, 位置)。")
    L.append("  调用站二：FUN_6f138210 以 [[对象+0xc]+0x14] 为精灵；提交核 FUN_6f1375c0 以同一式喂视锥剔除 FUN_6f137af0")
    L.append("  （半径 [对象记录+0x120]）。")
    vt = 0x6F9646F4
    chk("精灵类 vftable 0x6f9646f4 槽 6 = 0x6f1848a0（3×4 矩阵设置器）", b.word(vt + 4 * 6) == 0x6F1848A0)
    m = b.ins_map(0x6F1848A0, 0x30)
    for addr, ex in ((0x6F1848AA, "movdqu xmmword ptr [ecx + 0x64], xmm0"),
                     (0x6F1848AF, "movdqu xmm0, xmmword ptr [eax + 0x10]"),
                     (0x6F1848B4, "movdqu xmmword ptr [ecx + 0x74], xmm0"),
                     (0x6F1848B9, "mov eax, dword ptr [eax + 0x20]"),
                     (0x6F1848BC, "mov dword ptr [ecx + 0x84], eax"),
                     (0x6F1848C3, "ret 4")):
        pin(m, addr, ex, "1848a0")
    col = b.word(vt - 4)
    td = b.word(col + 0xC)
    name = b.cstr(td + 8)
    L.append("  精灵类 RTTI：COL 0x%x → TD 0x%x 名 %r" % (col, td, name))
    chk("精灵类 RTTI 名 = .?AVCSpriteMini_@@", name == ".?AVCSpriteMini_@@")
    chk("矩阵设置器无 E8 直调（纯虚调用站）", b.call_sites(0x6F1848A0) == [])
    m = b.ins_map(0x6F185B60, 0x70)
    pin(m, 0x6F185BB0, "mov ecx, dword ptr [esi + 0x20]", "185b60")
    pin(m, 0x6F185BB8, "call 0x6f139360", "185b60")
    L.append("  胶合带 FUN_6f185b60：精灵 = [层+0x20] → FUN_6f139360(精灵,…)（矩阵 +0x64 的每帧写方=E-0274 事实")
    L.append("  「FUN_6f12f0a0 拷 3×4 位置/朝向基」）。")
    m = b.ins_map(0x6F131320, 0x760)
    for addr, ex in ((0x6F131649, "mov dword ptr [edi + 0x10c], 0"),
                     (0x6F131653, "mov dword ptr [edi + 0x110], 0"),
                     (0x6F13165D, "mov dword ptr [edi + 0x114], 0"),
                     (0x6F13189F, "movss xmm0, dword ptr [eax + 0x10c]"),
                     (0x6F1318AA, "addss xmm0, dword ptr [edi + 0x10c]"),
                     (0x6F1318B2, "movss dword ptr [edi + 0x10c], xmm0"),
                     (0x6F1318BA, "movss xmm0, dword ptr [eax + 0x110]"),
                     (0x6F1318C2, "addss xmm0, dword ptr [edi + 0x110]"),
                     (0x6F1318CA, "movss dword ptr [edi + 0x110], xmm0"),
                     (0x6F1318D2, "movss xmm0, dword ptr [eax + 0x114]"),
                     (0x6F1318DA, "addss xmm0, dword ptr [edi + 0x114]"),
                     (0x6F1318E2, "movss dword ptr [edi + 0x114], xmm0"),
                     (0x6F1319A7, "mov eax, dword ptr [eax + 4]"),
                     (0x6F1319B5, "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"),
                     (0x6F1319CA, "divss xmm0, xmm1"),
                     (0x6F1319CE, "movss dword ptr [edi + 0x10c], xmm0"),
                     (0x6F1319DE, "divss xmm0, xmm1"),
                     (0x6F1319F2, "divss xmm0, xmm1"),
                     (0x6F1319F6, "movss dword ptr [edi + 0x114], xmm0")):
        pin(m, addr, ex, "131320")
    chk("无符号转浮点双精度表 0x6f9517c0 = {0.0, 2^32}", [b.word(0x6F9517C0 + 4 * k) for k in range(4)] == [0, 0, 0, 0x41F00000])
    m = b.ins_map(0x6F134280, 0x200)
    for addr, ex in ((0x6F134421, "cmp dword ptr [edi], 1"),
                     (0x6F134424, "jbe 0x6f13444f"),
                     (0x6F134429, "mov ecx, ebx"),
                     (0x6F13442B, "call 0x6f131320")):
        pin(m, addr, ex, "134280")
    chk("FUN_6f131320 唯一直调站 = FUN_6f134280@0x6f13442b", b.call_sites(0x6F131320) == [0x6F13442B])
    L.append("  枢轴 +0x10c：FUN_6f131320 置零后逐子对象累加 [子+0x10c]，循环毕除以 (float)[源+4]（子数）；")
    L.append("  唯一调用方 FUN_6f134280 仅对 [表项]>1 的表项调它（子数≥2，无除零）。")

    # ---------------- M 设备 vtable 基/派生 ----------------
    L.append("")
    L.append("M. 设备 vtable：基 0x6f95d738（v1 段 F 所引）与派生 0x6f95d960")
    base_a = [b.word(0x6F95D738 + 4 * k) for k in range(26, 33)]
    base_b = [b.word(0x6F95D960 + 4 * k) for k in range(26, 33)]
    L.append("  槽26..32 基 = %s" % " ".join("0x%x" % v for v in base_a))
    L.append("  槽26..32 派生 = %s" % " ".join("0x%x" % v for v in base_b))
    chk("基槽26..32 = 6f0e5bc0/5bd0/5ba0/5c30/5c50/5bf0/5c40",
        base_a == [0x6F0E5BC0, 0x6F0E5BD0, 0x6F0E5BA0, 0x6F0E5C30, 0x6F0E5C50, 0x6F0E5BF0, 0x6F0E5C40])
    chk("派生槽26..32 = 6f0f17a0/18d0/1750/1a30/1b60/1910/1a40（31=交织 Begin，32=交织 Draw）",
        base_b == [0x6F0F17A0, 0x6F0F18D0, 0x6F0F1750, 0x6F0F1A30, 0x6F0F1B60, 0x6F0F1910, 0x6F0F1A40])
    chk("槽33..38 基/派生同体", [b.word(0x6F95D960 + 4 * k) for k in range(33, 39)] == slots)
    chk("基槽24 = 6f0e7050（位置源设置器）、槽25 = 6f0e7030（顶点格式设置器）",
        b.word(0x6F95D738 + 4 * 24) == 0x6F0E7050 and b.word(0x6F95D738 + 4 * 25) == 0x6F0E7030)
    m = b.ins_map(0x6F0E7050, 0x10)
    pin(m, 0x6F0E7056, "mov dword ptr [ecx + 0x224], eax", "e7050")
    m = b.ins_map(0x6F0E7030, 0x10)
    for addr, ex in ((0x6F0E7033, "mov eax, dword ptr [ebp + 8]"),
                     (0x6F0E7036, "mov dword ptr [ecx + 0x228], eax"),
                     (0x6F0E703D, "ret 4")):
        pin(m, addr, ex, "e7030")
    m = b.ins_map(0x6F0E38E0, 0x10)
    pin(m, 0x6F0E38E9, "call dword ptr [eax + 0x60]", "e38e0")
    m = b.ins_map(0x6F0E38D0, 0x10)
    pin(m, 0x6F0E38D9, "call dword ptr [eax + 0x64]", "e38d0")
    L.append("  派生覆写槽 26–32（GL 实现），槽 33–38 同基。包装 FUN_6f0e38e0→槽24→[ctx+0x224]=位置源；")
    L.append("  包装 FUN_6f0e38d0→槽25→[ctx+0x228]=顶点流格式（分派核 FUN_6f0f1370 的开关域）。")

    # ---------------- N 带色格式适用域（事实⑦勘正） ----------------
    L.append("")
    L.append("N. 带色顶点格式的适用域（v1 事实⑦后半勘正）")
    text_sva, text_blob = b.text_blob()
    starts = []
    k = 1
    while k < len(text_blob):
        if text_blob[k - 1] == 0xCC and text_blob[k] != 0xCC:
            starts.append(text_sva + k)
        k += 1

    def scan_disp(disp):
        """全 .text：以 disp32 寻址该位移的指令站 [(地址, 串)]（从站前 1..7 字节试解；排除栈寻址）。"""
        pat = struct.pack("<I", disp)
        out, k = [], 0
        while True:
            k = text_blob.find(pat, k)
            if k < 0:
                break
            for back in range(1, 8):
                st = k - back
                ins = list(b.md.disasm(text_blob[st:st + 16], text_sva + st))
                if ins and ins[0].address + ins[0].size >= text_sva + k + 4 and ("+ 0x%x]" % disp) in ins[0].op_str:
                    o = ins[0].op_str
                    if "esp" in o or "ebp" in o:
                        break
                    out.append((text_sva + st, "%s %s" % (ins[0].mnemonic, o)))
                    break
            k += 1
        return sorted(set(out))

    def only(disp, sites, what):
        got = sorted(set(a for a, _t in scan_disp(disp)))
        L.append("  位移 +0x%x 指令站 = %s" % (disp, " ".join("0x%x" % v for v in got)))
        chk("%s：+0x%x 站集恰为 %s" % (what, disp, " ".join("0x%x" % v for v in sites)), got == sorted(sites))

    only(0xB84, [0x6F0E8640, 0x6F0F17DF], "独立缓冲槽 0 仅构造清零+收站释放")
    only(0xB90, [0x6F0E865E, 0x6F0F17EB], "独立缓冲槽 1 仅构造清零+收站释放")
    only(0xB9C, [0x6F0E867C, 0x6F0F17F7], "独立缓冲槽 2（色）仅构造清零+收站释放")
    only(0xBA8, [0x6F0E869A, 0x6F0F1803], "独立缓冲槽 3 仅构造清零+收站释放")
    only(0xBB4, [0x6F0E86B8, 0x6F0F180F], "独立缓冲槽 4 仅构造清零+收站释放")
    only(0xB8C, [0x6F0E8654, 0x6F0E8895, 0x6F0F138E, 0x6F0F13E3], "位置缓冲指针（源 1）仅构造清零+析构读+分派核读")
    only(0xB98, [0x6F0E8672, 0x6F0E887C, 0x6F0F13A3, 0x6F0F149A], "法线缓冲指针（源 1）仅构造清零+析构读+分派核读")
    only(0xBA4, [0x6F0E8690, 0x6F0E8863, 0x6F0F12F2], "独立色缓冲指针仅构造清零+析构读+起站读")
    m = b.ins_map(0x6F0E8630, 0x160)
    pin(m, 0x6F0E8690, "mov dword ptr [esi + 0xba4], 0", "e8630")
    m = b.ins_map(0x6F0F17A0, 0xC0)
    pin(m, 0x6F0F17F7, "lea ecx, [esi + 0xb9c]", "f17a0")
    L.append("  ⇒ 五个独立顶点缓冲槽（含色槽）全镜像只有派生构造清零（FUN_6f0e8630）与收站释放（FUN_6f0f17a0），")
    L.append("    **从无喂数站**；位置源 1 的两指针同理。")
    m = b.ins_map(0x6F0F1910, 0x110)
    for addr, ex in ((0x6F0F192D, "call 0x6f0e5bf0"),
                     (0x6F0F1935, "mov dword ptr [eax], 0"),
                     (0x6F0F193E, "mov dword ptr [eax], 0"),
                     (0x6F0F194D, "mov dword ptr [0x6fbc5f74], eax"),
                     (0x6F0F1952, "mov dword ptr [edi + 0xbc0], esi"),
                     (0x6F0F1958, "mov dword ptr [edi + 0xbc4], ebx"),
                     (0x6F0F195E, "call 0x6f0e38f0"),
                     (0x6F0F1966, "imul eax, esi"),
                     (0x6F0F1971, "mov ecx, dword ptr [edi + 0x228]"),
                     (0x6F0F197F, "mov dword ptr [edi + 0xbd0], eax"),
                     (0x6F0F19A3, "push 0x156"),
                     (0x6F0F19A8, "push 0x6f95ff34"),
                     (0x6F0F19B3, "call 0x6f120628"),
                     (0x6F0F19B8, "mov dword ptr [edi + 0xbcc], eax")):
        pin(m, addr, ex, "f1910")
    strides = [b.word(0x6FB665CC + 4 * k) for k in range(6)]
    L.append("  交织 Begin（派生槽 31 FUN_6f0f1910）：[ctx+0xbcc] = 新分配 步长[格式]×顶点数；步长表 0x6fb665cc[0..5] = %s" % strides)
    chk("步长表 = {24,28,32,36,40,44}（格式 3 = 36 = 0x24）", strides == [24, 28, 32, 36, 40, 44])
    chk("交织分配源文件标签 = CGxDeviceOpenGL\\CGxOglPrim.cpp", b.cstr(0x6F95FF34) == "CGxDeviceOpenGL\\CGxOglPrim.cpp")
    only(0xBCC, [0x6F0E876C, 0x6F0E87CF, 0x6F0F1985, 0x6F0F19B8, 0x6F0F1A11, 0x6F0F1A57, 0x6F0F1AA1], "交织缓冲指针")
    chk("独立五槽释放站 FUN_6f0f17a0 = 派生 vtable 槽 26", b.word(0x6F95D960 + 4 * 26) == 0x6F0F17A0)
    m = b.ins_map(0x6F0E3580, 0x30)
    for addr, ex in ((0x6F0E3589, "mov ecx, dword ptr [0x6fbc5420]"),
                     (0x6F0E3599, "call dword ptr [eax + 0x7c]"),
                     (0x6F0E359E, "ret 0xc")):
        pin(m, addr, ex, "e3580")
    chk("交织 Begin 包装 FUN_6f0e3580 唯一调用站 = 0x6f19e180（精灵四边形发射带）", b.call_sites(0x6F0E3580) == [0x6F19E180])
    m = b.ins_map(0x6F138EE0, 0x80)
    for addr, ex in ((0x6F138EE6, "mov edi, edx"),
                     (0x6F138EEA, "mov ecx, dword ptr [edi]"),
                     (0x6F138EEC, "call 0x6f0e38d0")):
        pin(m, addr, ex, "138ee0")
    m = b.ins_map(0x6F13A180, 0x200)
    for addr, ex in ((0x6F13A2CB, "mov ecx, 2"),
                     (0x6F13A2D0, "mov dword ptr [eax], 0"),
                     (0x6F13A2D6, "call 0x6f0e3710"),
                     (0x6F13A305, "call 0x6f138ee0")):
        pin(m, addr, ex, "13a180")
    m = b.ins_map(0x6F134194, 0xD0)
    for addr, ex in ((0x6F134209, "xor ecx, ecx"),
                     (0x6F13420E, "call 0x6f0e38e0"),
                     (0x6F134213, "mov ecx, 2"),
                     (0x6F134218, "call 0x6f0e38d0")):
        pin(m, addr, ex, "134194")
    L.append("  模型批：FUN_6f138ee0(趟记录) → 顶点格式 = [趟记录+0]（E-0274 事实②同读）；FUN_6f13a510 三支均以")
    L.append("  [对象记录+0x104] 设位置源；逐趟绘制 FUN_6f13a180 先发 FUN_6f0e3710(2, 0)=EMISSION 置零再发射；")
    L.append("  暂存带路 0x6f134218 以格式 2（位置+法线+UV）发射。")
    L.append("  **勘正 v1 事实⑦**：GL_COLOR_MATERIAL 只随奇数档（带顶点色 1/3/5）开；独立色槽无喂数 ⇒ 分离数组路")
    L.append("  的奇数档不可用；交织路唯一入口是精灵四边形发射。MDX 模型批的趟记录格式写方未钉（未决），但按上述")
    L.append("  两点**只能取偶数档**（v3 P 段钉实：恒为 2，事实级）⇒ 模型绘制不开色材，材质路径（E-0303 状态 1/2）成立：")
    L.append("  受光层 = 趟色RGB × Σ灯·att·max(N·L,0)；Unshaded 层 A&D=(0,0,0,alpha) ⇒ 仅 EMISSION=趟色（零灯项）。")

    # ---------------- O 雾使能偏好门（未决⑤闭） ----------------
    L.append("")
    L.append("O. 雾使能偏好门 FUN_6f0ea2d0（未决⑤闭）")
    m = b.ins_map(0x6F0EA2D0, 0x40)
    for addr, ex in ((0x6F0EA2D0, "cmp dword ptr [0x6fbc5dd8], 0"),
                     (0x6F0EA2DC, "push 0x6fbc5ddc"),
                     (0x6F0EA2E1, "push 0"),
                     (0x6F0EA2E3, "push 0x6f95f9fc"),
                     (0x6F0EA2E8, "push 0x6f950b94"),
                     (0x6F0EA2ED, "call 0x6f12061c"),
                     (0x6F0EA2F2, "mov dword ptr [0x6fbc5dd8], 1"),
                     (0x6F0EA2FE, "cmp dword ptr [0x6fbc5ddc], eax"),
                     (0x6F0EA304, "cmove eax, esi")):
        pin(m, addr, ex, "ea2d0")
    sec, key = b.cstr(0x6F950B94), b.cstr(0x6F95F9FC)
    L.append("  读键：节 %r 键 %r（缺省 0，一次性缓存于 [0x6fbc5ddc]）" % (sec, key))
    chk("雾门键 = Warcraft III／Gfx NoFog", (sec, key) == ("Warcraft III", "Gfx NoFog"))
    L.append("  返回 = (键值==0) ? 位值 : 0 ⇒ **GL_FOG 使能 = 状态位 ∧ (Gfx NoFog==0)**；键非零=强制关雾。")
    # ---------------- P 模型批顶点格式与枢轴恒零（未决④′闭／①′收口） ----------------
    L.append("")
    L.append("P. 模型批顶点流格式（未决④′闭）与对象记录枢轴恒零（未决①′收口）")
    m = b.ins_map(0x6F1263C0, 0x120)
    for addr, ex in ((0x6F126415, "call 0x6f12b040"),
                     (0x6F12642A, "mov dword ptr [esi + 0x18], ebx"),
                     (0x6F12642D, "mov dword ptr [esi + 8], 1"),
                     (0x6F126439, "mov dword ptr [esi + 0x10], eax"),
                     (0x6F12644E, "mov dword ptr [esi], 2"),
                     (0x6F126456, "mov dword ptr [esi + 4], eax"),
                     (0x6F12648D, "call 0x6f12b100")):
        pin(m, addr, ex, "1263c0")
    chk("FUN_6f1263c0 唯一直调站 = 注册站 0x6f12a6c8", b.call_sites(0x6F1263C0) == [0x6F12A6C8])
    m = b.ins_map(0x6F13A180, 0x200)
    for addr, ex in ((0x6F13A2F7, "mov ebx, dword ptr [ebp + 8]"),
                     (0x6F13A300, "mov edx, dword ptr [ebx + 0x10]"),
                     (0x6F13A303, "add edx, edi")):
        pin(m, addr, ex, "13a180")
    L.append("  注册体 FUN_6f1263c0：槽带条目（0x24 步，FUN_6f12b040 追加）九域 {+0=2, +4=filter&~1, +8=1,")
    L.append("  +0x10=纹理对象, +0x18=混合 fmt, +0x1c=纹理句柄}（E-0303 事实⑥同读；第 47 轮运行期原文")
    L.append("  02000000 00000000 01000000… 同值）。逐趟绘制把 [材质+0x10]+趟×0x24 传给 FUN_6f138ee0 →")
    L.append("  FUN_6f0e38d0([条目+0]) ⇒ **模型批顶点流格式恒为 2**（位置+法线+UV，偶数档）⇒ 不开色材（事实级）。")
    m = b.ins_map(0x6F1216A0, 0x140)
    for addr, ex in ((0x6F121784, "mov dword ptr [ecx + 0x104], 0"),
                     (0x6F12178E, "mov dword ptr [ecx + 0x108], 0"),
                     (0x6F121798, "mov dword ptr [ecx + 0x10c], 0"),
                     (0x6F1217A2, "mov dword ptr [ecx + 0x110], 0"),
                     (0x6F1217AC, "mov dword ptr [ecx + 0x114], 0"),
                     (0x6F1217C0, "mov dword ptr [ecx + 0x11c], 0"),
                     (0x6F1217CA, "mov dword ptr [ecx + 0x120], 0")):
        pin(m, addr, ex, "1216a0")
    def scan_disp_stores(disp):
        """全 .text：寻址 disp32 的**内存写**指令站（按操作码形定界，避开试解错位）：modrm mod=10 无 SIB，
        前导为 C7(立即数)/89(r32)/0F 11·29·7F·13(SIMD 存)/F3 0F 11(movss 存)。"""
        pat = struct.pack("<I", disp)
        out, k = [], 0
        while True:
            k = text_blob.find(pat, k)
            if k < 0:
                break
            modrm = text_blob[k - 1]
            op = text_blob[k - 2]
            st = None
            if modrm & 0xC0 == 0x80 and modrm & 7 != 4 and (modrm >> 3) & 3 == 0:
                if op in (0xC7, 0x89):
                    st = k - 2
                elif op in (0x11, 0x29, 0x7F, 0x13) and text_blob[k - 3] == 0x0F:
                    st = k - 4 if text_blob[k - 4] == 0xF3 else k - 3
            if st is not None:
                ins = list(b.md.disasm(text_blob[st:st + 12], text_sva + st))
                if ins and ins[0].address + ins[0].size >= text_sva + k + 4 and ("+ 0x%x]" % disp) in ins[0].op_str                         and "esp" not in ins[0].op_str and "ebp" not in ins[0].op_str:
                    out.append((text_sva + st, "%s %s" % (ins[0].mnemonic, ins[0].op_str)))
            k += 1
        return sorted(set(out))

    allw = scan_disp_stores(0x10C)
    band = sorted(a for a, _t in allw if 0x6F12E000 <= a < 0x6F13C000)
    L.append("  位移 +0x10c 内存写站（模型带 0x6f12e000..0x6f13c000）= %s" % " ".join("0x%x" % v for v in band))
    chk("模型带 +0x10c 写站恰为 FUN_6f131320 三站（清零＋累加＋除法）", band == [0x6F131649, 0x6F1318B2, 0x6F1319CE])
    for dd in (0x110, 0x114):
        inside = [a for a, _t in scan_disp_stores(dd) if 0x6F131320 <= a < 0x6F131A70]
        chk("枢轴分量 +0x%x 在 FUN_6f131320 内的写站＝清零＋累加＋除法三站" % dd,
            inside == ([0x6F131653, 0x6F1318CA, 0x6F1319E2] if dd == 0x110 else [0x6F13165D, 0x6F1318E2, 0x6F1319F6]))
    m = b.ins_map(0x6F12F0A0, 0xB0)
    for addr, ex in ((0x6F12F0ED, "movdqu xmm0, xmmword ptr [edx]"),
                     (0x6F12F0F3, "movdqu xmmword ptr [esi + 0x64], xmm0"),
                     (0x6F12F0FD, "movdqu xmmword ptr [esi + 0x74], xmm0"),
                     (0x6F12F107, "movdqu xmmword ptr [esi + 0x84], xmm0"),
                     (0x6F12F131, "add dword ptr [0x6fbee648], 0x30"),
                     (0x6F12F138, "call 0x6f780120")):
        pin(m, addr, ex, "12f0a0")
    L.append("  对象记录枢轴 +0x10c：构造清零（FUN_6f1216a0）；模型带唯一写方 FUN_6f131320 只做「子对象 +0x10c")
    L.append("  累加÷子数」，无 PIVT 种子写方 ⇒ **+0x10c 恒 (0,0,0)**（静态读法）。精灵 +0x64 基＝模型世界矩阵")
    L.append("  （FUN_6f12f0a0 把同一 3×4 存 +0x64 并压入模型矩阵栈）⇒ **选灯位置＝模型实例世界原点**。")
    L.append("  运行期互证留给写码窗：第 47 轮槽序 Omni01→Omni03 须由产品侧的世界原点按权重式复现（原点在灯空间")
    L.append("  非零位——若按模型空间原点算则序为 Omni03→Omni04→Omni01→Omni05，与采样不符）。")
    # ---------------- Q 场景灯 CLight 与胶合灯链（写码刀阻塞点登记） ----------------
    L.append("")
    L.append("Q. 场景灯 CLight／COmniLight 与胶合灯链（未决②展开；写码刀阻塞点）")
    chk("CLight vftable 0x6f964b08 槽 3 = 6f191210、槽 9 = 6f191280、槽 5 = 6fa74990",
        b.word(0x6F964B08 + 0xC) == 0x6F191210 and b.word(0x6F964B08 + 0x24) == 0x6F191280
        and b.word(0x6F964B08 + 0x14) == 0x6FA74990)
    chk("CLight RTTI 名 = .?AVCLight@@；COmniLight TD 0x6fb81dfc 名 = .?AVCOmniLight@@",
        b.cstr(b.word(b.word(0x6F964B04) + 0xC) + 8) == ".?AVCLight@@"
        and b.cstr(0x6FB81DFC + 8) == ".?AVCOmniLight@@")
    m = b.ins_map(0x6F191210, 0x80)
    for addr, ex in ((0x6F191218, "mov ecx, dword ptr [edi + 0x20]"),
                     (0x6F19121B, "call 0x6f0cc630"),
                     (0x6F191222, "lea edx, [edi + 0x40]"),
                     (0x6F191228, "mov dword ptr [esi], 1"),
                     (0x6F19122E, "call 0x6f1912b0"),
                     (0x6F191233, "lea edx, [edi + 0x68]"),
                     (0x6F191238, "mov dword ptr [esi + 0x14], ecx"),
                     (0x6F191245, "mov dword ptr [esi + 0x18], eax"),
                     (0x6F191248, "mov eax, dword ptr [edi + 0x90]"),
                     (0x6F19124E, "mov dword ptr [esi + 0x1c], eax"),
                     (0x6F191251, "mov eax, dword ptr [edi + 0xb0]"),
                     (0x6F191257, "mov dword ptr [esi + 0x20], eax"),
                     (0x6F19125A, "movq xmm0, qword ptr [edi + 0xd0]"),
                     (0x6F191262, "movq qword ptr [esi + 8], xmm0"),
                     (0x6F191267, "mov eax, dword ptr [edi + 0xd8]"),
                     (0x6F19126D, "mov dword ptr [esi + 0x10], eax"),
                     (0x6F191273, "call 0x6f0cc9b0")):
        pin(m, addr, ex, "191210")
    m = b.ins_map(0x6F191280, 0x40)
    for addr, ex in ((0x6F191283, "call 0x6f191210"),
                     (0x6F191288, "mov ecx, dword ptr [esi + 0x20]"),
                     (0x6F19128B, "call 0x6f0cc630"),
                     (0x6F191290, "movq xmm0, qword ptr [esi + 0xf8]"),
                     (0x6F191298, "movq qword ptr [eax + 8], xmm0"),
                     (0x6F19129D, "mov ecx, dword ptr [esi + 0x100]"),
                     (0x6F1912A3, "mov dword ptr [eax + 0x10], ecx"),
                     (0x6F1912AA, "jmp 0x6f0cc9b0")):
        pin(m, addr, ex, "191280")
    m = b.ins_map(0x6F1912B0, 0x60)
    pin(m, 0x6F1912B0, "movss xmm1, dword ptr [0x6f956ab0]", "1912b0")
    pin(m, 0x6F1912C1, "push esi", "1912b0")
    pin(m, 0x6F1912C2, "cvttss2si eax, xmm0", "1912b0")
    L.append("  槽 3 FUN_6f191210＝**ApplyLight**：灯=[this+0x20]；开更新；[灯+0]=1（使能）；环境色字节=int([this+0x40..0x48]×255)")
    L.append("  → 灯+0x14；[灯+0x1c]=[this+0x90]（环境强度）；漫反射色字节=int([this+0x68..0x70]×255)→灯+0x18；")
    L.append("  [灯+0x20]=[this+0xb0]（漫反射强度）；灯位置·方向=[this+0xd0..0xdc]；收更新。类型 +4 不写（沿用构造 0＝方向光）。")
    L.append("  槽 9 FUN_6f191280＝ApplyLight 后再把位置·方向改写为 [this+0xf8..0x104]。")
    m = b.ins_map(0x6F190900, 0x260)
    for addr, ex in ((0x6F19098C, "mov dword ptr [esi], 0x6f964b08"),
                     (0x6F1909C9, "mov dword ptr [esi + 0x40], 0x3f800000"),
                     (0x6F1909D0, "mov dword ptr [esi + 0x44], 0x3f800000"),
                     (0x6F1909D7, "mov dword ptr [esi + 0x48], 0x3f800000"),
                     (0x6F190A0E, "mov dword ptr [esi + 0x68], 0x3f800000"),
                     (0x6F190A15, "mov dword ptr [esi + 0x6c], 0x3f800000"),
                     (0x6F190A1C, "mov dword ptr [esi + 0x70], 0x3f800000"),
                     (0x6F190A55, "mov dword ptr [ebx + 0x1c], 0x3f800000"),
                     (0x6F190A91, "mov dword ptr [edi + 0x1c], 0x3f800000"),
                     (0x6F190AB9, "movq qword ptr [esi + 0x1c], xmm0"),
                     (0x6F190ADF, "mov dword ptr [esi + 0x24], eax"),
                     (0x6F190AE6, "call 0x6f0cc450"),
                     (0x6F190AF2, "mov dword ptr [ecx + 0x20], eax"),
                     (0x6F190B38, "xor edx, edx"),
                     (0x6F190B3A, "call 0x6f0cc610")):
        pin(m, addr, ex, "190900")
    m = b.ins_map(0x6F1911A0, 0x80)
    for addr, ex in ((0x6F1911B8, "lea edx, [esi + 0xc4]"),
                     (0x6F1911BE, "lea ecx, [esi + 0xc0]"),
                     (0x6F1911C4, "call 0x6f0e3370"),
                     (0x6F1911C9, "mov eax, dword ptr [esi + 0x3c]"),
                     (0x6F1911D9, "mov eax, dword ptr [esi + 0x5c]"),
                     (0x6F1911DD, "idiv ecx"),
                     (0x6F1911DF, "movss xmm0, dword ptr [esi + 0x7c]"),
                     (0x6F1911EC, "movss xmm0, dword ptr [esi + 0xbc]"),
                     (0x6F1911FA, "movss xmm0, dword ptr [esi + 0x9c]"),
                     (0x6F191207, "call 0x6f0e3390")):
        pin(m, addr, ex, "1911a0")
    L.append("  FUN_6f1911a0（环境块＋雾施加）：FUN_6f0e3370(&[this+0xc0],&[this+0xc4],&[this+0xc8],&[this+0xcc],&[this+0xd0])")
    L.append("  （构造清零＝环境块黑，与第 47 轮探针 ambient=0 互证）；雾 FUN_6f0e3390(模式=[this+0x5c]%3,")
    L.append("  [this+0x9c], [this+0xbc], [this+0x7c], 色=[this+0x3c])。")
    m = b.ins_map(0x6F094E00, 0xC0)
    for addr, ex in ((0x6F094E07, "test al, 0xc"),
                     (0x6F094E09, "jne 0x6f094e14"),
                     (0x6F094E0B, "call 0x6f1913b0"),
                     (0x6F094E14, "test al, 8"),
                     (0x6F094E16, "je 0x6f094e71"),
                     (0x6F094E18, "call 0x6f1913b0"),
                     (0x6F094E71, "call 0x6f191440")):
        pin(m, addr, ex, "094e00")
    m = b.ins_map(0x6F095AC0, 0xC0)
    for addr, ex in ((0x6F095ACC, "mov eax, dword ptr [ebx + 0xbc]"),
                     (0x6F095AE0, "mov ecx, dword ptr [ebx + 0xc0]"),
                     (0x6F095AE8, "call 0x6f094e00"),
                     (0x6F095AF5, "push dword ptr [edi + ecx + 0x3c]"),
                     (0x6F095AFD, "call 0x6f0a12b0"),
                     (0x6F095B09, "add edi, 0x40")):
        pin(m, addr, ex, "095ac0")
    m = b.ins_map(0x6F0A12B0, 0x90)
    pin(m, 0x6F0A12C7, "call 0x6f120628", "0a12b0")
    pin(m, 0x6F0A12F3, "lea edx, [edi + 0x154]", "0a12b0")
    chk("建 CLight 工厂 FUN_6f1913b0 七直调站",
        b.call_sites(0x6F1913B0) == [0x6F094E0B, 0x6F094E18, 0x6F2B9C74, 0x6F2BACEB, 0x6F35F9C8, 0x6F383717, 0x6F393FFB])
    chk("灯登记 FUN_6f0a12b0 六直调站", b.call_sites(0x6F0A12B0)
        == [0x6F095AFD, 0x6F2B9D1A, 0x6F2BADB5, 0x6F35FA1B, 0x6F3837B9, 0x6F3940A1])
    chk("FUN_6f095ac0 唯一直调站 = 0x6f092aef", b.call_sites(0x6F095AC0) == [0x6F092AEF])
    chk("置使能 FUN_6f0cc610 三直调站", b.call_sites(0x6F0CC610) == [0x6F1331FE, 0x6F190B3A, 0x6F702C1B])
    chk("ApplyLight FUN_6f191210 唯一直调站 = FUN_6f191280@0x6f191283", b.call_sites(0x6F191210) == [0x6F191283])
    m = b.ins_map(0x6F2B9AB0, 0x240)
    for addr, ex in ((0x6F2B9C74, "call 0x6f1913b0"),
                     (0x6F2B9C83, "mov dword ptr [esp], 0x3ea8f5c3"),
                     (0x6F2B9C8A, "call 0x6f18ed50"),
                     (0x6F2B9CAC, "call 0x6f18eba0"),
                     (0x6F2B9CC0, "call 0x6f18ed50"),
                     (0x6F2B9CE5, "call 0x6f18eba0")):
        pin(m, addr, ex, "2b9ab0")
    m = b.ins_map(0x6F18ED50, 0x20)
    pin(m, 0x6F18ED57, "push 6", "18ed50")
    pin(m, 0x6F18ED59, "call 0x6f18e7c0", "18ed50")
    m = b.ins_map(0x6F18EBA0, 0x20)
    pin(m, 0x6F18EBA6, "push 2", "18eba0")
    pin(m, 0x6F18EBA8, "call 0x6f18e820", "18eba0")
    chk("0x3ea8f5c3 = 0.33", abs(struct.unpack("<f", struct.pack("<I", 0x3EA8F5C3))[0] - 0.33) < 1e-6)
    L.append("  胶合灯链：精灵帧灯描述（[帧+0xbc] 计数、[帧+0xc0] 数组、0x40 字节/条）→ FUN_6f094e00 按旗建灯")
    L.append("  （旗&0xc==0＝缺省 CLight；旗&8＝带参 CLight；旗&4＝COmniLight）→ FUN_6f0a12b0(收集器, 灯, 键=描述+0x3c)")
    L.append("  挂入收集器 +0x154 链。场景类建灯五站（0x6f2b9c74 等）同走登记；FUN_6f2b9ab0 建 CLight 后设态 kind2=0.33、")
    L.append("  kind0=(1,1,1)、kind3=1.0、kind1=(1,1,1)（kind 语义未逐）。")
    kw = [(0x6F9595A0, "Light"), (0x6F9595A8, "LightDirection"), (0x6F9595B8, "LightFlag"),
          (0x6F9595C4, "LightList"), (0x6F9595D0, "LightPosition"), (0x6F9595E0, "LightAmbientColor"),
          (0x6F9595F4, "LightAmbientIntensity"), (0x6F95960C, "LightDirectionalColor"),
          (0x6F959624, "LightDirectionalIntensity")]
    got = [b.cstr(a) for a, _k in kw]
    L.append("  FDF 灯关键字串：%s" % "／".join(got))
    chk("FDF 灯关键字九串", got == [k for _a, k in kw])
    L.append("  **冲突未闭（阻塞写码刀）**：第 47 轮镜像槽 0/1＝点光 Omni01／Omni03 ⇒ 当时施加集里没有方向光；")
    L.append("  而参考读数比我方无光照渲染更亮，更像有一盏带环境光的场景灯在施。菜单相场景灯的使能与参数未定。")
    L.append("J. 库内勘误（由本档事实直推）")
    L.append("  ① E-0235 增补 bb「模型 LITE 求值带与 CGxuLight 队列无直接对接（静态引用穷尽负结论）」不成立：")
    L.append("     FUN_6f13d9c0@0x6f13d9c7 直调 CreateLight，模型灯入同一全局灯表与选灯堆。")
    L.append("  ② E-0303 运行期注记「8 灯镜像全 0（灯全禁）⇒ 菜单零灯贡献」：+0x4c8 域是逐灯脏旗（稳态恒 0），")
    L.append("     非使能镜像；同次采样 light_src_head2=[01 00 00 00 cb c1 ab 43…]/[01 00 00 00 68 61 99 c3…]")
    L.append("     即槽 0/1 类型=点光、位置 x=343.514/−306.761 = 本模型 Omni01/Omni03 ⇒ 菜单相灯在施。")
    L.append("     槽 0/1 均点光 ⇒ 当时施加集无方向光（若方向灯使能必占槽 0）——与参考亮度的冲突见 Q 段。")
    L.append("  ③ E-0022/E-0234 GL 枚举标名错一位：0x1200=GL_AMBIENT（旧标 Diffuse）、0x1201=GL_DIFFUSE（旧标")
    L.append("     Specular）、0x1208/0x1209=LINEAR/QUADRATIC_ATTENUATION（旧标 Constant/Linear）。")
    L.append("  ④ E-0235 scene_lights 注记「写回 [+0x28]（截断 int）」「[1]==0 支=恒强度 I=intensity」勘正：")
    L.append("     [+0x28] 为 f32 权重（movss），方向光支=强度+环境强度；n=min(灯数−1, 上限设置)。")
    L.append("  适用范围：CGxDeviceOpenGl 固定管线通道（本语料运行期通道）；GL 语义引公开规范与参考页。")
    L.append("  ⑤ 本档 v1 事实⑦后半「模型几何顶点色接管材质」勘正（v2）：色材只随奇数档开，模型批取偶数档（推断级，")
    L.append("     见 N 段）；v1 消费契约 1 的「色基RGB」即趟色 RGB（材质路径），契约 3 改为「Unshaded 层仅 EMISSION=趟色」。")
    L.append("  未决（v4）：①″选灯位置＝模型实例世界原点（P 段）——菜单相世界原点在灯空间的实值与运行期槽序的对合归")
    L.append("    写码窗互证；②′场景灯（CLight）在菜单相的使能与参数——Q 段冲突未闭，**写码刀阻塞**；③灯色超 1 时驱动是否钳制")
    L.append("    （glLight 参考页=不钳制；逐顶点色钳制属 GL 语义面）；⑥菜单相雾参数的实际效果（门=位∧NoFog==0）。")
    L.append("    处置：①公式闭→①′收口（枢轴恒零）余①″；④销案→④′闭（格式恒 2）；⑤闭。")

    L.append("")
    L.append("K. 断言清单（%d 条）" % len(asserts))
    for v, msg in asserts:
        L.append("  [%s] %s" % ("PASS" if v else "FAIL", msg))

    text = "\n".join(L) + "\n"
    ok = all(v for v, _ in asserts)
    n_ok = sum(1 for v, _ in asserts if v)
    verdict = "-- 断言 %d/%d %s；digest %s\n" % (n_ok, len(asserts), "PASS" if ok else "FAIL",
                                                 hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    if summary_mode:
        print(text + verdict, end="")
    else:
        print("asserts %d/%d %s" % (n_ok, len(asserts), "PASS" if ok else "FAIL"))
        for v, msg in asserts:
            if not v:
                print("  [FAIL] %s" % msg)
    sys.exit(0 if ok else 1)


main()
