# e0304_model_light_chain_extract.py -- E-0304 模型光源链摘要生成器（v1，2026-11-29 菜单台账第 66 轮·纯取证）
#   零桥（capstone 直读盘面 Game.dll），零 REA job。从盘面字节独立钉定「模型 LITE 节点 → 引擎灯对象 →
#   全局灯表 → 逐物体选灯堆 → 设备八灯环 → glLightfv」全链与「带色顶点格式开 GL_COLOR_MATERIAL」门：
#   B 引擎灯对象布局/更新对；C 全局灯表与 CreateLight 调用方；D 选灯 FUN_6f0cc650（格键/上限/帧戳/权重/
#   上传灯数/八槽补禁）；E 堆比较器；F 设备接口（槽 33–38 真身、衰减系数设置站、逐灯增量发射）；
#   G COLOR_MATERIAL 门（顶点格式分派 [ctx+0x228]、起收站、GL 初态重放）；H LITE→灯创建体与逐帧更新；
#   I 模型语料（可选：解密 .mdx 路径——LITE 表与几何集受光表）。
#   结论＝模型灯经 FUN_6f13d9c0 直调 CreateLight 入全局灯表（E-0235 增补 bb「无直接对接」负结论勘误）；
#   设备 +0x4c8 域是逐灯脏旗而非使能镜像（E-0303 运行期注记「8 灯镜像全 0＝灯全禁」勘误）。
# 用法：python -I e0304_model_light_chain_extract.py <Game.dll> [<解密 .mdx>] [--summary]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEV_VFT = 0x6F95D738  # CGxDeviceOpenGl 设备 vftable（槽 33..38 本档定谳）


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
    L.append("# E-0304 模型光源链·摘要（零桥 v1）")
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
    L.append("  **glEnable(GL_COLOR_MATERIAL)**，再 glDrawElements。⇒ 模型批路（E-0235 ④ PTYP==3）恒开色材。")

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
    L.append("J. 库内勘误（由本档事实直推）")
    L.append("  ① E-0235 增补 bb「模型 LITE 求值带与 CGxuLight 队列无直接对接（静态引用穷尽负结论）」不成立：")
    L.append("     FUN_6f13d9c0@0x6f13d9c7 直调 CreateLight，模型灯入同一全局灯表与选灯堆。")
    L.append("  ② E-0303 运行期注记「8 灯镜像全 0（灯全禁）⇒ 菜单零灯贡献」：+0x4c8 域是逐灯脏旗（稳态恒 0），")
    L.append("     非使能镜像；同次采样 light_src_head2=[01 00 00 00 cb c1 ab 43…]/[01 00 00 00 68 61 99 c3…]")
    L.append("     即槽 0/1 类型=点光、位置 x=343.514/−306.761 = 本模型 Omni01/Omni03 ⇒ 菜单相灯在施。")
    L.append("     槽 0/1 均点光 ⇒ 场景缺省方向灯未使能（若使能必占槽 0）。")
    L.append("  ③ E-0022/E-0234 GL 枚举标名错一位：0x1200=GL_AMBIENT（旧标 Diffuse）、0x1201=GL_DIFFUSE（旧标")
    L.append("     Specular）、0x1208/0x1209=LINEAR/QUADRATIC_ATTENUATION（旧标 Constant/Linear）。")
    L.append("  ④ E-0235 scene_lights 注记「写回 [+0x28]（截断 int）」「[1]==0 支=恒强度 I=intensity」勘正：")
    L.append("     [+0x28] 为 f32 权重（movss），方向光支=强度+环境强度；n=min(灯数−1, 上限设置)。")
    L.append("  适用范围：CGxDeviceOpenGl 固定管线通道（本语料运行期通道）；GL 语义引公开规范与参考页。")
    L.append("  未决：①选灯物体位置的来源字段（调用站 [eax] 三 f32 的宿主）与菜单背景实例的世界位置——决定四盏")
    L.append("    上传灯的取舍；②场景缺省灯的 ApplyLight 调用方（槽 3/9，虚调用站未逐）；③灯色超 1 时驱动是否钳制")
    L.append("    （glLight 参考页=不钳制；逐顶点色钳制属 GL 语义面）；④[ctx+0xba4] 色字节缓冲的构建体与")
    L.append("    色基/帧字节的对接（v800 模型无逐顶点色，色必为逐几何集展开）；⑤雾使能偏好门 FUN_6f0ea2d0。")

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
