# probe_e0250e_cells.py -- 零桥「运行期 cell 写站」扫描（v1，2026-11-26 B1 取证窗，E-0250 增补四）
#   给定 Game.dll 与一组 32 位绝对地址（本档=.data 尾部未初始化区里的运行期 float cell），
#   在全镜像各节枚举其小端 4 字节出现点；.text 内的出现点用本机 capstone 5.x 定出所属指令、
#   所属函数与访问形态：
#     W    =直接写该地址（内存操作数写访问）
#     R    =读该地址（内存操作数读访问）
#     A:*  =取址（立即数；* =落点 ECX / EDX / 其他寄存器 / push 实参 / 栈实参槽）
#   指令定界：锚点=「INT3 填充后的首个非 CC 字节」，取命中点之前最近 16 个；同一指令起点须≥2 个
#   锚点的线性扫描支持才采信（并取最远锚点所支持者）；仅 1 个锚点支持时用独立通道「序言回溯」
#   （RET/INT3/NOP 之后的 55 8B EC，且自它的线性扫描落在同一指令起点）复核，标「单锚点+序言回溯一致」。
#   函数入口=三个通道各自给出的下界里最靠后者：(a) 最远锚点扫描里前一条指令为 int3 的指令起点；
#   (b) 边界规则（ret/无条件 jmp 之后、且其前没有任何留在函数内的直接转移目标越过它）；(c) 序言回溯。
#   然后对「取址」站追踪该地址值的首用（经寄存器直接解引用读/写、寄存器被改写、尾跳转或其后首个
#   call 的被调）；ECX 落点的被调体做前向数据流（汇合取并集至不动点，call 后清调用方保存寄存器，
#   ECX 的 mov 副本与下游 call/尾跳转递归 3 层）找「经 ECX、位移 0」的写。入口落在初始化 thunk 区
#   的命中整函数转录，并核对该入口是否被函数指针表收录、表尾地址是否与表首成对压栈交给
#   `_initterm`（导入槽按名解析），转录 PE 入口链与（可选）盘面 CRT DLL 的 `_initterm` 体，最后按
#   被调原语 asm 的位级模型解释各 thunk，给出写入 cell 的位型。
#   动机：这些 cell 的磁盘镜像为零（位于 .data raw 数据之后），共享桥伪码只见读点/取址点；
#   写站是只被指针表引用的初始化 thunk，xrefs / procedure_callers 类查询对它们是盲的。
#   自检（不满足即退出码 3）：
#     a) 已知读点 FUN_6f11ff20 内 0x6f11ff72（push DAT_6fbc6a48）函数入口必须=0x6f11ff20；
#     b) 六个任务 cell 在 thunk 区必须各至少一处命中，且各 thunk 解释出的写入地址=该 cell；
#     c) 全部 .text 命中必须已解析（零 UNRESOLVED），且各 cell 直接写/未知访问/经寄存器直接写站点=0；
#     d) 软浮点模型锚：Float(int) 对 IEEE（含截断例）、rcp(1)=1、rcp(2)=0.5、mul(1,y)=y、div(x,x)=1。
#   局限（如实）：取址站「首用」是函数内线性前视启发式（320B 内；内部前跳续追、回跳止），不跟
#   控制流汇合；按址传参（push/栈槽/非 ECX 寄存器）的被调是否写穿该指针未逐体追，只按被调分组列出；
#   「经 ECX 的写」只认 mov 副本、不跟栈槽中转，间接转移后继未知——后两者只用于分流，
#   未命中=该模型内无，不等于全控制流无。函数末判定对只经间接转移到达的尾段会误切。
# 只读盘面文件；不碰共享桥；不启动/不 attach 任何进程。输出确定性（同文件同输出）。
# 用法：python -I probe_e0250e_cells.py <Game.dll> [--crt <msvcr120.dll>]
#          [--thunk-lo 0x6f001000 --thunk-hi 0x6f005000] [--reads] [--extra 0xVA ...]
#   --reads  追加逐条列出 R 类站点（默认只列 W/A 类与计数）
import bisect
import hashlib
import re
import struct
import sys

import capstone
from capstone.x86 import (X86_OP_IMM, X86_OP_MEM, X86_OP_REG, X86_REG_EAX, X86_REG_ECX,
                          X86_REG_EDX)

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物的哈希跨机一致

# (VA, 注记) ——任务书六 cell + E-0250 事实T 同批零镜像留界的 DAT_6fbb8240（旁证面）
CELLS = [
    (0x6FBB81D4, "zero_cell 零元"),
    (0x6FBC6A48, "step_gate 步进门2乘子"),
    (0x6FBC6A4C, "tail_window 尾乘窗"),
    (0x6FBB81D8, "cap_subtrahend 夹取减数"),
    (0x6FBB82D4, "quantum 泵步长"),
    (0x6FBB8238, "map_margin 地图域余量"),
    (0x6FBB8240, "p4（旁证）"),
]
X87_STORE = {"fst", "fstp", "fist", "fistp", "fisttp", "fstcw", "fstenv", "fsave", "fstsw"}
SELF_READ_SITE = 0x6F11FF72  # push offset DAT_6fbc6a48（FUN_6f11ff20 内）
SELF_READ_ENTRY = 0x6F11FF20
# 软浮点原语（E-0250 事实O/增补三在档 asm；本脚本自盘面字节转录后建位级模型）
F_INT, RCP, MUL, DIV = 0x6F053B90, 0x6F053FF0, 0x6F0527E0, 0x6F052AF0
RCP_TAB_VA = 0x6F952FC0


def s32(x):
    x &= 0xFFFFFFFF
    return x - (1 << 32) if x & 0x80000000 else x


# ---------------- 软浮点原语位级模型（自各原语 asm 逐句转录） ----------------

def m_nlz(x):
    """FUN_6f052b50：bsr+neg → 最高置位位到 bit31 的距离（0→0x20）。"""
    return 0x20 if x == 0 else 31 - (x.bit_length() - 1)


def m_int(v):
    """FUN_6f053b90 Float(int)：dst=[ECX]，v=EDX 有符号；abs+bitscan 对阶取高 23 位（截断）。"""
    v &= 0xFFFFFFFF
    if v == 0:
        return 0
    sign = v & 0x80000000
    sm = 0xFFFFFFFF if sign else 0
    a = ((v ^ sm) - sm) & 0xFFFFFFFF
    n = m_nlz(a)
    sh = s32((n - 8) & 0xFFFFFFFF)
    if sh >= 0:
        m = (a << (sh & 0x1F)) & 0xFFFFFFFF
    else:
        m = (s32(a) >> ((-sh) & 0x1F)) & 0xFFFFFFFF
    e = (((0x1F - n + 0x7F) & 0xFFFFFFFF) << 23) & 0xFFFFFFFF
    return (e | (m & 0x7FFFFF) | sign) & 0xFFFFFFFF


class Soft:
    def __init__(self, tab):
        self.T = tab  # rcp 表 0x6f952fc0 起的字数组

    def rcp(self, x):
        """FUN_6f053ff0：idx=尾数>>13、f=(frac<<19)|(frac<<6)|(frac>>7)；
        结果=符号 | (0x7e800000 − 指数域 + T[idx] − hi32((T[idx]−T[idx+1])·f))；指数域<1 冲零。"""
        mant = x & 0x7FFFFF
        frac = mant & 0x1FFF
        esi = (frac << 19) & 0xFFFFFFFF
        idx = mant >> 13
        ecx = (esi >> 13) | esi
        base = self.T[idx]
        eax = (base - self.T[idx + 1]) & 0xFFFFFFFF
        ecx = ((ecx >> 13) | esi) & 0xFFFFFFFF
        hi = ((eax * ecx) & 0xFFFFFFFFFFFFFFFF) >> 32
        edi = (base - hi) & 0xFFFFFFFF
        edi = (edi - (x & 0x7F800000)) & 0xFFFFFFFF
        ebx = (x & 0x80000000) | ((edi + 0x7E800000) & 0xFFFFFFFF)
        edi = (edi + 0x7E800000) & 0xFFFFFFFF
        mask = (~(s32((edi - 0x800000) & 0xFFFFFFFF) >> 31)) & 0xFFFFFFFF
        return mask & ebx

    def mul(self, a, b):
        """FUN_6f0527e0：尾数均非零→24 位有效数 64 位乘、bit31 进位右移 1、>>7 取高 23 位（截断）；
        任一尾数为零且指数域均非零→指数合成、尾数 OR；任一指数域为零→0。指数域<1 冲零。"""
        sign = (a ^ b) & 0x80000000
        ea, eb = a & 0x7F800000, b & 0x7F800000
        ma, mb = a & 0x7FFFFF, b & 0x7FFFFF
        if ma == 0 or mb == 0:
            if ea == 0 or eb == 0:
                return 0
            e = (ea + 0xC0800000 + eb) & 0xFFFFFFFF
            r = (e | mb | ma | sign) & 0xFFFFFFFF
            mask = (~(s32((e + 0xFF800000) & 0xFFFFFFFF) >> 31)) & 0xFFFFFFFF
            return r & mask
        da = ((mb | 0xFF800000) << 8) & 0xFFFFFFFF
        db = ((ma | 0xFF800000) << 8) & 0xFFFFFFFF
        prod = da * db
        esi = (ea + 0xC0800000 + eb) & 0xFFFFFFFF
        hi = prod >> 32
        c = (hi >> 31) & 1
        hi >>= c
        mant = (hi >> 7) & 0x7FFFFF
        r = (mant + ((((c << 23) & 0xFFFFFFFF) + esi) & 0xFFFFFFFF)) & 0xFFFFFFFF
        r = (r | sign) & 0xFFFFFFFF
        mask = (~(s32((esi + 0xFF800000) & 0xFFFFFFFF) >> 31)) & 0xFFFFFFFF
        return r & mask

    def div(self, a, b):
        """FUN_6f052af0：*a==*b（位型）→1.0f；否则 mul(a, rcp(b))。"""
        if a == b:
            return 0x3F800000
        return self.mul(a, self.rcp(b))


def f32(bits):
    return struct.unpack("<f", struct.pack("<I", bits & 0xFFFFFFFF))[0]


# ---------------- PE / capstone ----------------

class Img:
    def __init__(self, path):
        self.path = path
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[e:e + 4] == b"PE\0\0", "非 PE"
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        self.entry = self.base + struct.unpack_from("<I", d, e + 24 + 16)[0]
        tbl = e + 24 + optsz
        self.secs = []  # (name, va, vsize, raw, rsize, chars)
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            chars = struct.unpack_from("<I", s, 36)[0]
            self.secs.append((name, self.base + va, vsize, raw, rsize, chars))
        self.text = self.sec(".text")
        self.tva, self.traw, self.tn = self.text[1], self.text[3], min(self.text[2], self.text[4])
        # 锚点：INT3 填充后的首个非 CC 字节（.text 首字节亦计）。一律存「文件偏移」，
        # 与命中点同基（.text raw 不在文件头，两套偏移混用会让扫描自失步处起步）。
        tb = d[self.traw:self.traw + self.tn]
        anchors = [self.traw] if tb[:1] != b"\xcc" else []
        anchors += [self.traw + m.start() for m in re.finditer(rb"(?<=\xcc)[^\xcc]", tb)]
        self.anchors = anchors
        self.anchor_vas = {self.off2va(a) for a in anchors}
        # 调用目标集合：全 .text 字节级 E8 rel32 解出的目标（call 的目标必为函数入口；
        # 字节级扫描会混入少量落在指令中段的假 E8，其目标只被用来区分「尾调用 jmp」与「内部前跳」）。
        tb2 = self.data[self.traw:self.traw + self.tn]
        ct = set()
        i = tb2.find(b"\xe8")
        while i >= 0:
            if i + 5 <= self.tn:
                ct.add(self.tva + i + 5 + struct.unpack_from("<i", tb2, i + 1)[0])
            i = tb2.find(b"\xe8", i + 1)
        self.call_targets = ct
        self.iat = self._imports()
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.mdd.detail = True
        self.sweeps = {}
        self._frange = {}
        self._wmemo = {}
        self._target = None

    def _imports(self):
        d, base = self.data, self.base
        e = struct.unpack_from("<I", d, 0x3C)[0]
        imp_rva = struct.unpack_from("<I", d, e + 24 + 104)[0]
        iat = {}
        if not imp_rva:
            return iat
        o = self.va2off(base + imp_rva)
        while True:
            oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", d, o)
            if not (oft or ft or name_rva):
                break
            no = self.va2off(base + name_rva)
            dll = d[no:d.index(b"\0", no)].decode("ascii", "replace")
            th = self.va2off(base + (oft or ft))
            i = 0
            while True:
                t = struct.unpack_from("<I", d, th + 4 * i)[0]
                if t == 0:
                    break
                if t & 0x80000000:
                    nm = "#%d" % (t & 0xFFFF)
                else:
                    po = self.va2off(base + t + 2)
                    nm = d[po:d.index(b"\0", po)].decode("ascii", "replace")
                iat[base + ft + 4 * i] = "%s!%s" % (dll, nm)
                i += 1
            o += 20
        return iat

    def sec(self, name):
        for s in self.secs:
            if s[0] == name:
                return s
        raise SystemExit("无节 " + name)

    def off2va(self, off):
        for name, va, vsize, raw, rsize, chars in self.secs:
            if raw <= off < raw + rsize:
                return va + (off - raw)
        return None

    def va2off(self, va):
        for name, sva, vsize, raw, rsize, chars in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def in_text(self, va):
        return self.tva <= va < self.tva + self.tn

    def words(self, va, n):
        o = self.va2off(va)
        return list(struct.unpack_from("<%dI" % n, self.data, o))

    def prev_anchors(self, off, n):
        k = bisect.bisect_left(self.anchors, off)
        return [self.anchors[i] for i in range(k - 1, max(-1, k - 1 - n), -1) if i >= 0]

    def _target_stays_internal(self, mn, tgt):
        """直接转移目标是否「留在本函数内」（用于边界规则的 running max）：
        条件跳转恒是；无条件 jmp 的目标若像是函数入口（在调用目标集合里，或是 CC 填充后的
        指令起点）则按尾调用处理、不计入。"""
        return mn != "jmp" or (tgt not in self.call_targets and tgt not in self.anchor_vas)

    @staticmethod
    def _direct_target(ins):
        """jcc/jmp/call 的直达目标 VA（间接或其他指令→None）。"""
        if (ins.mnemonic == "call" or ins.mnemonic[:1] == "j") \
                and re.fullmatch(r"0x[0-9a-f]+", ins.op_str):
            return int(ins.op_str, 16)
        return None

    def sweep(self, aoff, until):
        """自锚点 aoff 线性反汇编到文件偏移 `until`（不含）；返回 (指令起点 VA 列表, 是否解码中断)。
        同时增量维护：ins=[(VA,长度,助记符,直达目标)]、bl=函数边界（边界指令之后第一条指令的 VA）。
        边界规则：指令为 ret 或无条件 jmp，且它之前没有任何「留在函数内」的直接转移目标落在它之后
        （条件跳转目标恒计入；无条件 jmp 目标仅当不在调用目标集合里=内部前跳时计入，在集合里=尾调用）。"""
        st = self.sweeps.get(aoff)
        if st is None:
            st = {"pos": aoff, "starts": [], "ins": [], "bl": [], "bmax": -1, "failed": False}
            self.sweeps[aoff] = st
        if st["failed"] or st["pos"] >= until:
            return st["starts"], st["failed"]
        code = self.data[st["pos"]:until + 16]
        base_va = self.off2va(st["pos"])
        last = st["pos"]
        for ins in self.md.disasm(code, base_va):
            tgt = self._direct_target(ins)
            mn = ins.mnemonic
            st["ins"].append((ins.address, ins.size, mn, tgt))
            st["starts"].append(ins.address)
            nxt = ins.address + ins.size
            if (mn == "ret" or mn == "jmp") and st["bmax"] < nxt:
                st["bl"].append(nxt)
            if tgt is not None and mn.startswith("j") and self._target_stays_internal(mn, tgt) \
                    and tgt > st["bmax"]:
                st["bmax"] = tgt
            last = self.traw + (ins.address - self.tva) + ins.size
            if last >= until:
                break
        if last < until:
            st["failed"] = True  # 碰到无法解码的字节（内联数据等）
        st["pos"] = last
        return st["starts"], st["failed"]

    def entry_before(self, aoff, hva):
        """锚点 aoff 扫描窗口内、位于 hva 之前的最近函数边界之后的首条指令 VA（跳过 INT3 填充）；
        窗口内无边界则返回锚点 VA。"""
        st = self.sweeps[aoff]
        k = bisect.bisect_right(st["bl"], hva) - 1
        if k < 0:
            return self.off2va(aoff)
        j = bisect.bisect_left(st["starts"], st["bl"][k])
        while j < len(st["ins"]) and st["ins"][j][2] == "int3":
            j += 1
        return st["ins"][j][0] if j < len(st["ins"]) else st["bl"][k]

    def decode(self, va, n=16):
        off = self.va2off(va)
        if off is None:
            return None
        for ins in self.mdd.disasm(self.data[off:off + n], va):
            return ins
        return None

    def resolve(self, hit_off):
        """定出包含 hit_off（disp32/imm32 字段起点）的指令。返回 dict 或 None。
        锚点取命中点之前最近 16 个；同一指令起点须≥2 个锚点支持才采信；多个起点并存时取
        「最远锚点所支持」的那个（最远锚点=真函数入口的把握最大，失步流要走一段才自同步）。
        函数入口标注：最近的投票锚点若不是最远投票锚点扫描里的指令起点，则是落在指令中段的
        假锚点（rel32/disp32 里的 CC 字节），顺延取下一个。"""
        hva = self.off2va(hit_off)
        votes, notes = {}, []
        for aoff in self.prev_anchors(hit_off, 16):
            starts, failed = self.sweep(aoff, hit_off + 1)
            if failed or not starts:
                notes.append("锚点 0x%08x 扫描中断" % self.off2va(aoff))
                continue
            k = bisect.bisect_left(starts, hva)
            if k == 0:
                continue
            s = starts[k - 1]
            ins = self.decode(s)
            if ins is None:
                continue
            ok = False
            for op in ins.operands:
                if op.type == X86_OP_MEM and ins.disp_size == 4 \
                        and ins.address + ins.disp_offset == hva and op.mem.disp == self._target:
                    ok = True
                elif op.type == X86_OP_IMM and ins.imm_size == 4 \
                        and ins.address + ins.imm_offset == hva \
                        and (op.imm & 0xFFFFFFFF) == self._target:
                    ok = True
            if ok:
                votes.setdefault(s, []).append(aoff)
        singles = {s: who for s, who in votes.items() if len(who) == 1}
        votes = {s: who for s, who in votes.items() if len(who) >= 2}
        weak = False
        if not votes:
            # 单锚点支持：用独立通道复核——回溯到「RET/INT3/NOP 填充后的 55 8B EC 序言」入口，
            # 自该入口线性扫描必须把同一指令起点扫出来，才采信。
            if not singles:
                return None
            s0, who0 = max(singles.items(), key=lambda kv: -kv[1][-1])
            p = self.prologue_entry(hit_off)
            if p is None:
                return None
            pstarts, pfailed = self.sweep(p, hit_off + 1)
            if pfailed or s0 not in pstarts:
                return None
            who = [p, who0[0]] if p != who0[0] else list(who0)
            votes = {s0: who}
            weak = True
        s, who = max(votes.items(), key=lambda kv: (-kv[1][-1], len(kv[1])))
        # 函数入口=各通道下界里最靠后者（entry_label）与序言回溯通道：
        #  (c) 序言回溯（RET/INT3/NOP 之后的 55 8B EC，且自它的线性扫描落在同一指令起点）。
        cands = [self.entry_label(who[-1], hva)]
        p = self.prologue_entry(hit_off)
        if p is not None:
            pstarts, pfailed = self.sweep(p, hit_off + 1)
            if not pfailed and s in pstarts:
                cands.append(self.off2va(p))
        entry = max(cands)
        return {
            "va": hva, "start": s, "ins": self.decode(s), "entry": entry,
            "votes": len(who), "notes": notes, "aoff": p if (p is not None and self.off2va(p) == entry)
            else who[-1], "weak": weak,
        }

    def entry_label(self, aoff, hva):
        """扫描窗口（锚点 aoff）内、位于 hva 之前的函数入口下界，取两通道里较靠后者：
        (b) 边界规则（entry_before）；(a) 窗口内 [aoff,hva) 中最后一个「既是指令起点、其前一条
        指令又是 int3」的字节级锚点（CC 是填充而非 `89 45 CC` 这类指令内部的位移字节）。"""
        best = self.entry_before(aoff, hva)
        far = self.sweeps[aoff]
        k0, k1 = bisect.bisect_left(self.anchors, aoff), bisect.bisect_left(self.anchors, self.va2off(hva))
        for a in self.anchors[k0:k1]:
            k = bisect.bisect_left(far["starts"], self.off2va(a))
            if k < len(far["starts"]) and far["starts"][k] == self.off2va(a) \
                    and k >= 1 and far["ins"][k - 1][2] == "int3":
                best = max(best, self.off2va(a))
        return best

    def prologue_entry(self, site_off, maxback=0x8000):
        """独立通道：命中点之前最近的「55 8B EC 且前一字节为 RET/INT3/NOP」入口（文件偏移）。"""
        lo = max(self.traw, site_off - maxback)
        i = site_off
        while i > lo:
            if self.data[i:i + 3] == b"\x55\x8b\xec" and self.data[i - 1] in (0xC3, 0xCC, 0x90):
                return i
            i -= 1
        return None

    def classify(self, ins, hva):
        """返回 (类, 细注)。"""
        Wr, Rd = capstone.CS_AC_WRITE, capstone.CS_AC_READ
        for idx, op in enumerate(ins.operands):
            if op.type == X86_OP_MEM and ins.disp_size == 4 \
                    and ins.address + ins.disp_offset == hva and op.mem.disp == self._target:
                if op.access & Wr or ins.mnemonic in X87_STORE:
                    return "W", "mem[op%d] 写访问" % idx
                if op.access & Rd:
                    return "R", "mem[op%d] 读访问" % idx
                return "R?", "mem[op%d] 访问位未知" % idx
            if op.type == X86_OP_IMM and ins.imm_size == 4 \
                    and ins.address + ins.imm_offset == hva \
                    and (op.imm & 0xFFFFFFFF) == self._target:
                if ins.mnemonic == "push":
                    return "A:push", "push offset"
                if ins.operands[0].type == X86_OP_REG:
                    return "A:" + ins.reg_name(ins.operands[0].reg), "imm→reg"
                return "A:other", "imm 作为非首操作数"
        return "?", "未定位操作数"

    def after(self, r, nbytes=320):
        """站点之后同函数内的后续指令起点（线性前视）。"""
        starts, _ = self.sweep(r["aoff"], self.va2off(r["start"]) + nbytes)
        k = bisect.bisect_left(starts, r["start"])
        return starts[k + 1:]

    def func_range(self, entry_va):
        """函数体末（文件偏移）：自入口按指令线性反汇编，到「指令边界上的 INT3 填充」或首个函数边界
        （ret/无条件 jmp 且其后无函数内直接转移目标——规则同 sweep）为止；解码中断则退回字节级锚点。
        不能用字节级锚点定函数末：rel32/disp32 立即数里会出现 CC 字节（如 call 的负偏移
        `e8 cc fc ff ff`），且函数可以紧跟前一个函数的 ret 而没有填充。
        局限：只经间接转移（switch 表）到达的尾段会被当作另一函数。"""
        if entry_va in self._frange:
            return self._frange[entry_va]
        pos = self.va2off(entry_va)
        if pos is None:
            return (pos, pos)
        limit = min(pos + 0x20000, self.traw + self.tn)
        fell = False
        bmax, end, n = -1, None, 0
        while pos < limit and n < 40000:
            if self.data[pos] == 0xCC:
                break
            ins = next(iter(self.md.disasm(self.data[pos:pos + 16], self.off2va(pos))), None)
            if ins is None:
                fell = True
                break
            tgt, mn = self._direct_target(ins), ins.mnemonic
            nxt = ins.address + ins.size
            pos += ins.size
            n += 1
            # 与 sweep 相同的边界规则：首个「其后无函数内直接转移目标」的 ret/无条件 jmp 即函数末
            if (mn == "ret" or mn == "jmp") and bmax < nxt:
                end = pos
                break
            if tgt is not None and mn.startswith("j") and self._target_stays_internal(mn, tgt) \
                    and tgt > bmax:
                bmax = tgt
        if end is None:
            end = pos  # 到 INT3 填充/上限
        if fell:
            k = bisect.bisect_right(self.anchors, self.va2off(entry_va))
            end = self.anchors[k] if k < len(self.anchors) else self.traw + self.tn
        res = (end, end)
        self._frange[entry_va] = res
        return res

    def func_end_off(self, entry_va):
        """函数体末（文件偏移，不含填充）。"""
        return self.func_range(entry_va)[0]

    def first_use(self, r):
        """取址站之后该地址值的去向（函数内线性前视启发式，见文件头局限）。
        返回 (说明, call 地址, call 目标描述)。无条件 jmp 的目标若落在本函数范围之外按尾调用计。
        经寄存器的直接解引用读/写都会报出（写=间接写站点，单列）。"""
        ins0 = r["ins"]
        reg = None
        if ins0.operands and ins0.operands[0].type == X86_OP_REG:
            reg = ins0.operands[0].reg
        fend = self.func_end_off(r["entry"])
        cond = []
        for s in self.after(r):
            if self.va2off(s) >= fend:
                break
            ins = self.decode(s)
            if ins is None:
                break
            cnote = "（途中条件改写 %s）" % "、".join(cond) if cond else ""
            if ins.mnemonic == "call":
                return "传给其后首个 call" + cnote, s, self.call_target(ins)
            if ins.mnemonic == "jmp":
                if ins.op_str.startswith("0x"):
                    t = self.va2off(int(ins.op_str, 16))
                    if t is None or not (self.va2off(r["entry"]) <= t < fend):
                        return "尾跳转交给 callee" + cnote, s, self.call_target(ins)
                    if t > self.va2off(s):
                        continue  # 函数内前跳（跳过另一分支）：寄存器不受影响，线性续追
                break
            if reg is not None:
                if ins.mnemonic.startswith("cmov") and reg in ins.regs_access()[1]:
                    cond.append("0x%08x %s %s" % (s, ins.mnemonic, ins.op_str))
                    continue
                ops = ins.operands
                if ins.mnemonic == "lea" and len(ops) == 2 and ops[0].type == X86_OP_REG \
                        and ops[0].reg == reg and ops[1].type == X86_OP_MEM \
                        and ops[1].mem.base == reg and ops[1].mem.index == 0:
                    if ops[1].mem.disp != 0:
                        return ("指针经 lea 偏移（0x%08x %s %s）后不再指向该地址" % (
                            s, ins.mnemonic, ins.op_str)) + cnote, None, None
                    continue  # lea r,[r]：空操作
                if ins.mnemonic != "lea":
                    for op in ops:
                        if op.type == X86_OP_MEM and op.mem.base == reg and op.mem.index == 0 \
                                and op.mem.disp == 0 and op.access & capstone.CS_AC_READ:
                            return ("经 %s 直接解引用读（0x%08x %s %s）" % (
                                ins.reg_name(reg), s, ins.mnemonic, ins.op_str)) + cnote, None, None
                for op in ops:
                    if op.type == X86_OP_MEM and op.mem.base == reg and op.mem.index == 0 \
                            and op.mem.disp == 0 and op.access & capstone.CS_AC_WRITE:
                        return ("!!经 %s 直接解引用写（0x%08x %s %s）" % (
                            ins.reg_name(reg), s, ins.mnemonic, ins.op_str)) + cnote, None, None
                if reg in ins.regs_access()[1] and not (ins.mnemonic == "mov" and len(ins.operands) == 2
                                                        and ins.operands[1].type == X86_OP_REG
                                                        and ins.operands[1].reg == reg):
                    return ("寄存器 %s 在 call 前被改写（0x%08x %s %s）" % (
                        ins.reg_name(reg), s, ins.mnemonic, ins.op_str)) + cnote, None, None
        return "320B 内无 call（遇 ret/函数末止）", None, None

    def call_target(self, ins):
        """call/jmp 目标描述：直达地址 / 经导入跳板的 '导入名' / 间接。"""
        if ins.op_str.startswith("0x"):
            t = int(ins.op_str, 16)
            ti = self.decode(t, 8)
            if ti is not None and ti.mnemonic == "jmp" and ti.op_str.startswith("dword ptr [0x"):
                iat = int(ti.op_str[len("dword ptr [0x"):-1], 16)
                return "0x%08x→%s" % (t, self.iat.get(iat, "IAT 0x%08x" % iat))
            return "0x%08x" % t
        if ins.op_str.startswith("dword ptr [0x"):
            iat = int(ins.op_str[len("dword ptr [0x"):-1], 16)
            return self.iat.get(iat, "IAT 0x%08x" % iat)
        return "间接 " + ins.op_str

    def iter_func(self, entry_va, maxins=600, detail=True):
        """自入口线性反汇编（生成 capstone 指令）到 INT3 填充/解码中断/maxins。"""
        pos = self.va2off(entry_va)
        if pos is None:
            return
        md = self.mdd if detail else self.md
        n = 0
        while n < maxins:
            code = self.data[pos:pos + 16]
            va = self.off2va(pos)
            if code[:1] == b"\xcc":
                return
            got = None
            for ins in md.disasm(code, va):
                got = ins
                break
            if got is None:
                return
            yield got
            pos += got.size
            n += 1

    def func_lines(self, entry_va, maxins=96, stop_tail=True, until_va=None):
        """文本转录：到 INT3 填充/解码中断/（stop_tail）首个 ret 或无条件转移/until_va。"""
        out = []
        for got in self.iter_func(entry_va, maxins, detail=False):
            note = ""
            if got.mnemonic in ("call", "jmp"):
                note = "   ; →%s" % self.call_target(got)
            out.append("0x%08x: %-6s %s%s" % (got.address, got.mnemonic, got.op_str, note))
            if until_va is not None and got.address >= until_va:
                break
            if stop_tail and got.mnemonic in ("ret", "jmp"):
                break
        return out

    def writes_via_ecx(self, entry_va, depth=3, _memo=None, maxins=3000):
        """被调体内「经 ECX 及其 mov 副本寄存器、位移 0」的内存写站点（含下游传递）。
        做法：入口线性反汇编出函数体，再以工作表做前向数据流（汇合点取并集，至不动点）；
        ECX 的副本只认 `mov r32, ecx`；call 之后按 ABI 清掉调用方保存寄存器（EAX/ECX/EDX）。
        call/尾跳转 的直达目标若在调用点仍拿到 ECX 别名，则递归查该目标（深度 depth）。
        局限：不跟经栈槽/push-pop 中转的副本；间接 call/jmp 后继未知；递归只认 ECX 实参。
        只用于分流：命中=须人工看；未命中=上述模型内无，不等于全控制流无。
        返回 ([(传递链, 站点 VA, 指令文本)], 本体分析指令数, 是否遇间接转移)。"""
        key = (entry_va, depth)
        if _memo is None:
            _memo = self._wmemo
        if key in _memo:
            return _memo[key]
        if entry_va is None or self.va2off(entry_va) is None or not self.in_text(entry_va):
            return [("（非 .text 直达目标，无体可查）", None, "")], 0, False
        fend = self.func_end_off(entry_va)
        ins_map = {}
        pos = self.va2off(entry_va)
        while pos < fend and len(ins_map) < maxins:
            va = self.off2va(pos)
            ins = self.decode(va, 16)
            if ins is None:
                break
            ins_map[va] = ins
            pos += ins.size
        caller_saved = {X86_REG_EAX, X86_REG_ECX, X86_REG_EDX}
        state = {entry_va: frozenset({X86_REG_ECX})}
        work = [entry_va]
        hits, indirect = [], False
        while work:
            va = work.pop()
            al = state[va]
            ins = ins_map[va]
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.access & capstone.CS_AC_WRITE \
                        and op.mem.base in al and op.mem.index == 0 and op.mem.disp == 0:
                    hits.append(("", va, "%s %s" % (ins.mnemonic, ins.op_str)))
            _, wr = ins.regs_access()
            out = set(al)
            for r in wr:
                out.discard(r)
            ops = ins.operands
            if ins.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG \
                    and ops[1].type == X86_OP_REG and ops[1].reg in al:
                out.add(ops[0].reg)
            if ins.mnemonic == "call":
                out -= caller_saved
                if X86_REG_ECX in al and depth > 0:
                    if ins.op_str.startswith("0x"):
                        t = int(ins.op_str, 16)
                        for ch, a, x in self.writes_via_ecx(t, depth - 1, _memo)[0]:
                            hits.append(("→0x%08x%s" % (t, ch), a, x))
                    else:
                        indirect = True
            out = frozenset(out)
            nxt = va + ins.size
            succ = []
            if ins.mnemonic == "jmp":
                if ins.op_str.startswith("0x"):
                    t = int(ins.op_str, 16)
                    if t in ins_map:
                        succ.append(t)
                    elif X86_REG_ECX in out and depth > 0:
                        for ch, a, x in self.writes_via_ecx(t, depth - 1, _memo)[0]:
                            hits.append(("→0x%08x%s" % (t, ch), a, x))
                else:
                    indirect = True
            elif ins.mnemonic != "ret":
                if ins.mnemonic != "call" and ins.op_str.startswith("0x") \
                        and ins.mnemonic.startswith("j"):
                    t = int(ins.op_str, 16)
                    if t in ins_map:
                        succ.append(t)
                if nxt in ins_map:
                    succ.append(nxt)
            for t in succ:
                if not out <= state.get(t, frozenset()):
                    state[t] = state.get(t, frozenset()) | out
                    work.append(t)
        res = (sorted(set(hits), key=lambda h: (h[1] is None, h[1] or 0, h[0])), len(ins_map), indirect)
        _memo[key] = res
        return res

    def find_dwords(self, va, secs=None):
        """全镜像（或指定节）内小端 dword==va 的出现点 → [(sec, file_off)]。"""
        pat = struct.pack("<I", va)
        res = []
        for s in (secs or self.secs):
            name, sva, vsize, raw, rsize, chars = s
            blob = self.data[raw:raw + rsize]
            i = blob.find(pat)
            while i >= 0:
                res.append((s, raw + i))
                i = blob.find(pat, i + 1)
        return res


def direct_target(desc):
    """call_target 描述 → 直达目标 VA（导入/间接→None）。"""
    if desc and re.fullmatch(r"0x[0-9a-f]{8}", desc):
        return int(desc, 16)
    return None


def crt_initterm(path):
    """盘面 CRT DLL：按导出表取 `_initterm` 的 VA 并转录到首个 ret。"""
    d = open(path, "rb").read()
    sha = hashlib.sha256(d).hexdigest()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vsize, raw, rsize))

    def va2off(va):
        for sva, vsize, raw, rsize in secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def cstr(va):
        o = va2off(va)
        return d[o:d.index(b"\0", o)].decode("ascii", "replace")

    o = va2off(base + struct.unpack_from("<I", d, e + 24 + 96)[0])
    ch, ts, mj, mn, name_rva, base_ord, nn, an, addr_rva, names_rva, ords_rva = \
        struct.unpack_from("<IIHHIIIIIII", d, o)
    out = {"sha256": sha, "base": base, "dll": cstr(base + name_rva), "funcs": {}, "lines": {}}
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    for k in range(an):
        nm = cstr(base + struct.unpack_from("<I", d, va2off(base + names_rva) + 4 * k)[0])
        if nm != "_initterm":
            continue
        ordi = struct.unpack_from("<H", d, va2off(base + ords_rva) + 2 * k)[0]
        va = base + struct.unpack_from("<I", d, va2off(base + addr_rva) + 4 * ordi)[0]
        out["funcs"][nm] = va
        pos = va2off(va)
        lines = []
        for _ in range(64):
            if d[pos] == 0xCC:
                break
            got = None
            for ins in md.disasm(d[pos:pos + 16], va + (pos - va2off(va))):
                got = ins
                break
            if got is None:
                break
            lines.append("0x%08x: %-6s %s" % (got.address, got.mnemonic, got.op_str))
            pos += got.size
            if got.mnemonic == "ret":
                break
        out["lines"][nm] = lines
    return out


def pint(s):
    """capstone 立即数文本（0x1f / 299 / -4）→ 32 位无符号。"""
    return int(s, 0) & 0xFFFFFFFF


def interpret_thunk(lines, img, sf):
    """直线形初始化 thunk 解释器。值带标签：('imm',n)=立即数/全局地址，('loc',k)=[ebp-k] 局部槽，
    ('unk',)=未知。支持：push/pop、mov r,r|imm、xor r,r、lea r,[ebp-k]、call/jmp 到
    Float(int)/rcp/mul/div、mov esp,ebp、sub esp,n、ret。遇到其它指令或未知被调→不解释。
    返回 (explained, 全局写列表[(VA, bits)], 末原语, 文本式)。"""
    regs, stack, loc = {}, [], {}
    writes, last, expr = [], None, []
    for got in lines:
        mn, ops = got.mnemonic, got.op_str
        parts = [p.strip() for p in ops.split(", ")] if ops else []
        imm = re.fullmatch(r"-?(0x[0-9a-f]+|\d+)", parts[1]) if len(parts) == 2 else None
        if mn == "push" and len(parts) == 1 and re.fullmatch(r"-?(0x[0-9a-f]+|\d+)", parts[0]):
            stack.append(("imm", pint(parts[0])))
        elif mn == "push" and len(parts) == 1:
            stack.append(regs.get(parts[0], ("unk",)))
        elif mn == "pop" and len(parts) == 1:
            regs[parts[0]] = stack.pop() if stack else ("unk",)
        elif mn == "mov" and len(parts) == 2:
            if imm:
                regs[parts[0]] = ("imm", pint(parts[1]))
            else:
                regs[parts[0]] = regs.get(parts[1], ("unk",))
        elif mn == "xor" and len(parts) == 2 and parts[0] == parts[1]:
            regs[parts[0]] = ("imm", 0)
        elif mn == "lea" and len(parts) == 2 and re.fullmatch(r"\[ebp - (0x[0-9a-f]+|\d+)\]", parts[1]):
            regs[parts[0]] = ("loc", int(parts[1][7:-1], 0))
        elif mn == "sub" and parts[0] == "esp":
            continue
        elif mn in ("call", "jmp") and parts and re.fullmatch(r"0x[0-9a-f]+", parts[0]):
            t = int(parts[0], 16)
            edx, ecx = regs.get("edx", ("unk",)), regs.get("ecx", ("unk",))

            def deref(p):
                if p[0] == "imm":
                    return img.words(p[1], 1)[0] if img.va2off(p[1]) is not None else None
                if p[0] == "loc":
                    return loc.get(p[1])
                return None

            def store(p, v):
                if p[0] == "imm":
                    writes.append((p[1], v))
                elif p[0] == "loc":
                    loc[p[1]] = v
                return p

            if t == F_INT and edx[0] == "imm" and ecx[0] in ("imm", "loc"):
                v = m_int(edx[1])
                expr.append("Float(%d)" % s32(edx[1]))
            elif t == RCP and ecx[0] in ("imm", "loc"):
                a = deref(edx)
                if a is None:
                    return False, writes, None, expr
                v = sf.rcp(a)
                expr.append("rcp(0x%08x)" % a)
            elif t in (MUL, DIV) and ecx[0] in ("imm", "loc") and stack:
                a, b = deref(edx), deref(stack.pop())
                if a is None or b is None:
                    return False, writes, None, expr
                v = sf.mul(a, b) if t == MUL else sf.div(a, b)
                expr.append("%s(0x%08x, 0x%08x)" % ("mul" if t == MUL else "div", a, b))
            else:
                return False, writes, None, expr
            regs["eax"] = store(ecx, v)
            last = t
            if mn == "jmp":
                break
        elif mn == "ret":
            break
        else:
            return False, writes, None, expr
    return last is not None, writes, last, expr


def main():
    args = sys.argv[2:]
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    lo, hi = 0x6F001000, 0x6F005000
    show_reads = "--reads" in args
    extra, crt_path = [], None
    i = 0
    while i < len(args):
        if args[i] == "--thunk-lo":
            lo = int(args[i + 1], 16)
            i += 2
        elif args[i] == "--thunk-hi":
            hi = int(args[i + 1], 16)
            i += 2
        elif args[i] == "--crt":
            crt_path = args[i + 1]
            i += 2
        elif args[i] == "--extra":
            i += 1
            while i < len(args) and args[i].startswith("0x"):
                extra.append((int(args[i], 16), "extra"))
                i += 1
        else:
            i += 1
    img = Img(sys.argv[1])
    W = print
    W("probe_e0250e_cells v1（零桥 capstone %s；只读盘面文件）" % capstone.__version__)
    W("Game.dll sha256 %s  bytes=%d  ImageBase=0x%08x  AddressOfEntryPoint=0x%08x" % (
        img.sha256, len(img.data), img.base, img.entry))
    for name, va, vsize, raw, rsize, chars in img.secs:
        W("  %-8s va=0x%08x vsize=0x%06x raw=0x%08x rsize=0x%06x chars=0x%08x" % (name, va, vsize, raw, rsize, chars))
    data_sec = img.sec(".data")
    W("thunk 区=[0x%08x,0x%08x)  锚点总数=%d  IAT 槽=%d" % (lo, hi, len(img.anchors), len(img.iat)))
    W(".data raw 数据末 VA=0x%08x（其后至 vsize 末=加载清零区，磁盘无字节）" % (data_sec[1] + data_sec[4]))

    fails = []
    thunks = {}   # entry_va -> cell
    taken = []    # 取址站记录
    per_cell = {}
    for target, note in CELLS + extra:
        img._target = target
        W("\n==== 0x%08x  %s ====" % (target, note))
        off = img.va2off(target)
        if off is None:
            W("  磁盘：位于 raw 数据之后（未初始化区，加载时清零）")
        else:
            W("  磁盘值：0x%08x" % struct.unpack_from("<I", img.data, off)[0])
        hits = img.find_dwords(target)
        per = {}
        for s, o in hits:
            per[s[0]] = per.get(s[0], 0) + 1
        W("  全镜像出现点=%d  按节=%s" % (len(hits), " ".join("%s:%d" % kv for kv in sorted(per.items()))))
        cnt = {}
        for s, o in hits:
            if s[0] != ".text":
                W("  [非 .text] %-8s va=0x%08x" % (s[0], img.off2va(o)))
                continue
            r = img.resolve(o)
            if r is None:
                W("  UNRESOLVED va=0x%08x" % img.off2va(o))
                fails.append("UNRESOLVED 0x%08x@0x%08x" % (target, img.off2va(o)))
                continue
            cls, sub = img.classify(r["ins"], r["va"])
            cnt[cls] = cnt.get(cls, 0) + 1
            if cls in ("W", "?", "R?"):
                fails.append("直接写/未知访问站点 0x%08x@0x%08x %s" % (target, r["start"], cls))
            if cls == "R":
                if show_reads:
                    W("  %-7s 0x%08x  fn=0x%08x(v%d)  %-6s %s   [%s]" % (
                        cls, r["start"], r["entry"], r["votes"], r["ins"].mnemonic, r["ins"].op_str, sub))
                continue
            use, cva, ctgt = img.first_use(r)
            if use.startswith("!!"):
                fails.append("经寄存器直接写站点 0x%08x@0x%08x %s" % (target, r["start"], use))
            W("  %-7s 0x%08x  fn=0x%08x(v%d%s)  %-6s %s   [%s]  →%s%s" % (
                cls, r["start"], r["entry"], r["votes"], "·单锚点+序言回溯一致" if r["weak"] else "",
                r["ins"].mnemonic, r["ins"].op_str, sub, use,
                ("  callee=%s" % ctgt) if ctgt else ""))
            taken.append((target, cls, r["start"], r["entry"], r["ins"].mnemonic + " " + r["ins"].op_str,
                          use, cva, ctgt))
            if lo <= r["entry"] < hi:
                thunks.setdefault(r["entry"], target)
        W("  分类计数=%s" % " ".join("%s:%d" % kv for kv in sorted(cnt.items())))
        per_cell[target] = cnt

    # ---- 取址站去向：ECX 落点逐站 + 其余按去向分组 ----
    W("\n==== 取址站去向（地址值首用；callee=其后首个 call 的目标）====")
    for target, note in CELLS + extra:
        mine = [t for t in taken if t[0] == target]
        if not mine:
            continue
        W("\n-- 0x%08x %s：取址站 %d 处 --" % (target, note, len(mine)))
        W("  [ECX 落点=软浮点 ABI 目的/this 指针，逐站]")
        for t in mine:
            if t[1] != "A:ecx":
                continue
            callee_va = direct_target(t[7])
            if callee_va:
                hitsw, nins, ind = img.writes_via_ecx(callee_va)
                parts = ["%s0x%08x %s" % (ch + " ", a, x) if a is not None else ch
                         for ch, a, x in hitsw]
                desc = "无" if not parts else "；".join(parts)
                desc += "（本体 %d 条%s）" % (nins, "，含间接转移" if ind else "")
            else:
                desc = "<导入/间接，无体内可查>"
            W("    站 0x%08x fn=0x%08x  %s  → %s  callee=%s" % (t[2], t[3], t[4], t[5], t[7]))
            W("      callee 体内经 ECX（及 mov 副本、位移 0）的写：%s" % desc)
        W("  [其余取址站·按 (落点, 首用, callee) 分组]")
        grp = {}
        for t in mine:
            if t[1] == "A:ecx":
                continue
            grp.setdefault((t[1], t[5].split("（")[0], t[7] or "—"), []).append(t)
        for key in sorted(grp, key=lambda k: (-len(grp[k]), k[0], k[1], k[2])):
            ts = grp[key]
            W("    %-9s %-22s callee=%-44s ×%d  站=%s" % (
                key[0], key[1], key[2], len(ts),
                " ".join("0x%08x" % t[2] for t in ts[:6]) + (" …" if len(ts) > 6 else "")))
        W("  [直接解引用读/寄存器改写 站点明细]")
        for t in mine:
            if t[1] != "A:ecx" and t[6] is None:
                W("    %-9s 0x%08x fn=0x%08x  %s  → %s" % (t[1], t[2], t[3], t[4], t[5]))

    # ---- thunk 转录 + 指针表收录 + _initterm 调用站 ----
    W("\n==== 初始化器 thunk 转录（入口=锚点；转录到首个 ret/无条件 jmp）====")
    end_of = {}
    for entry in sorted(thunks):
        cell = thunks[entry]
        W("\n-- thunk 0x%08x（触及 0x%08x）--" % (entry, cell))
        for ln in img.func_lines(entry):
            W("  " + ln)
        ptr = img.find_dwords(entry, [s for s in img.secs if not (s[5] & 0x20000000)])
        if not ptr:
            W("  指针表收录：无（入口地址在非可执行节的 dword 出现点=0）")
            continue
        for s, o in ptr:
            name, sva, vsize, raw, rsize, chars = s
            b = o
            while b + 8 <= raw + rsize and img.in_text(struct.unpack_from("<I", img.data, b + 4)[0]):
                b += 4
            end_va = img.off2va(b) + 4
            end_of[end_va] = True
            W("  指针表收录：%s va=0x%08x；自本项向后连续 .text 指针至表尾 0x%08x（含 %d 项）" % (
                name, img.off2va(o), end_va, (b - o) // 4 + 1))
    W("\n==== 表尾地址的取用站（成对压栈=_initterm 形）与启动链 ====")
    crt_entry = None
    for end_va in sorted(end_of):
        img._target = end_va  # resolve 以 _target 校验操作数：此处查的是表尾地址本身
        for s, o in img.find_dwords(end_va, [img.text]):
            r = img.resolve(o)
            if r is None:
                W("  表尾地址 0x%08x 取用站 0x%08x：未解析" % (end_va, img.off2va(o)))
                continue
            starts, _ = img.sweep(r["aoff"], o + 1)
            k = bisect.bisect_left(starts, r["start"])
            prev_ins = img.decode(starts[k - 1]) if k >= 1 else None
            nxt_starts = img.after(r, 0x40)
            nxt_ins = img.decode(nxt_starts[0]) if nxt_starts else None
            W("  表尾地址 0x%08x 取用站：0x%08x  fn=0x%08x(v%d%s)  %s %s" % (
                end_va, r["start"], r["entry"], r["votes"], "·单锚点+序言回溯一致" if r["weak"] else "",
                r["ins"].mnemonic, r["ins"].op_str))
            nxt_starts = img.after(r, 0x40)
            nxt_ins = [img.decode(x) for x in nxt_starts[:2]]
            if prev_ins is not None:
                W("    前一条：0x%08x  %s %s" % (prev_ins.address, prev_ins.mnemonic, prev_ins.op_str))
            # cdecl 实参自右向左压：_initterm(表首, 表尾) = push 表尾；push 表首；call
            if nxt_ins and nxt_ins[0] is not None:
                W("    后一条：0x%08x  %s %s" % (nxt_ins[0].address, nxt_ins[0].mnemonic, nxt_ins[0].op_str))
                if nxt_ins[0].mnemonic == "push" and nxt_ins[0].op_str.startswith("0x"):
                    st = int(nxt_ins[0].op_str, 16)
                    slots = [img.off2va(po) for e in sorted(thunks)
                             for _, po in img.find_dwords(e, [img.sec(".rdata")])]
                    inside = bool(slots) and all(st <= v < end_va for v in slots)
                    W("    ⇒ 成对实参 (表首=0x%08x, 表尾=0x%08x)，项数=%d；表首项=0x%08x；"
                      "本窗 thunk 的指针槽全在表内=%s" % (
                          st, end_va, (end_va - st) // 4, img.words(st, 1)[0], inside))
            if len(nxt_ins) > 1 and nxt_ins[1] is not None and nxt_ins[1].mnemonic == "call":
                W("    再后一条：0x%08x  %s %s  ⇒ callee=%s" % (
                    nxt_ins[1].address, nxt_ins[1].mnemonic, nxt_ins[1].op_str, img.call_target(nxt_ins[1])))
                crt_entry = r["entry"]
            W("  所在函数自入口到本站之后 26 条的转录：")
            for ln in img.func_lines(r["entry"], maxins=400, stop_tail=False, until_va=r["start"] + 0x30):
                W("    " + ln)
    def pline(g):
        note = ""
        if g.mnemonic in ("call", "jmp"):
            note = "   ; →%s" % img.call_target(g)
        return "0x%08x: %-6s %s%s" % (g.address, g.mnemonic, g.op_str, note)

    W("\n-- PE 入口链（AddressOfEntryPoint=0x%08x）--" % img.entry)
    body_end = img.off2va(img.func_end_off(img.entry))
    W("  [入口体 0x%08x..0x%08x)" % (img.entry, body_end))
    entry_ins = [g for g in img.iter_func(img.entry, 400, detail=False) if g.address < body_end]
    for g in entry_ins:
        W("    " + pline(g))
    callees = sorted({int(g.op_str, 16) for g in entry_ins
                      if g.mnemonic == "call" and g.op_str.startswith("0x")})
    for c in callees:
        cend = img.off2va(img.func_end_off(c))
        cins = [g for g in img.iter_func(c, 2000, detail=False) if g.address < cend]
        reach = crt_entry is not None and any(
            g.mnemonic == "call" and g.op_str == "0x%08x" % crt_entry for g in cins)
        W("  [入口体直调 0x%08x（体至 0x%08x，%d 条）；体内 call CRT 启动体 0x%08x：%s；前 48 条]" % (
            c, cend, len(cins), crt_entry or 0, "有" if reach else "无"))
        for g in cins[:48]:
            W("    " + pline(g))
    crt_sha = "（未给 --crt）"
    if crt_path:
        W("\n-- 盘面 CRT DLL（--crt）导出 `_initterm` 转录 --")
        crt = crt_initterm(crt_path)
        crt_sha = crt["sha256"]
        W("  %s sha256 %s  ImageBase=0x%08x  导出：%s" % (
            crt["dll"], crt["sha256"], crt["base"],
            " ".join("%s=0x%08x" % kv for kv in sorted(crt["funcs"].items()))))
        for nm, lines in crt["lines"].items():
            W("  [%s]" % nm)
            for ln in lines:
                W("    " + ln)

    # ---- 软浮点模型 + thunk 解释 ----
    W("\n==== 软浮点原语位级模型（自 asm 转录）与 thunk 初值 ====")
    tab = img.words(RCP_TAB_VA, 1025)
    sf = Soft(tab)
    W("  rcp 表 @0x%08x：T[0]=0x%08x T[1]=0x%08x（1025 字自盘面读取）" % (RCP_TAB_VA, tab[0], tab[1]))
    anchors = [
        ("Float(0)", m_int(0), 0x00000000), ("Float(1)", m_int(1), 0x3F800000),
        ("Float(2)", m_int(2), 0x40000000), ("Float(-1)", m_int(-1), 0xBF800000),
        ("Float(32)", m_int(32), 0x42000000), ("Float(60)", m_int(60), 0x42700000),
        ("Float(100)", m_int(100), 0x42C80000), ("Float(299)", m_int(299), 0x43958000),
        ("Float(-4)", m_int(-4), 0xC0800000), ("Float(1<<24)", m_int(1 << 24), 0x4B800000),
        ("Float((1<<24)+1) 截断", m_int((1 << 24) + 1), 0x4B800000),
        ("Float(0x7FFFFFFF) 截断", m_int(0x7FFFFFFF), 0x4EFFFFFF),
        ("rcp(1.0)", sf.rcp(0x3F800000), 0x3F800000),
        ("rcp(2.0)", sf.rcp(0x40000000), 0x3F000000),
        ("mul(1.0,3.5)", sf.mul(0x3F800000, 0x40600000), 0x40600000),
        ("div(7.0,7.0)", sf.div(0x40E00000, 0x40E00000), 0x3F800000),
    ]
    for nm, got, exp in anchors:
        ok = got == exp
        W("  锚 %-22s = 0x%08x（期望 0x%08x）%s" % (nm, got, exp, "" if ok else "  ← 不符"))
        if not ok:
            fails.append("模型锚 " + nm)
    W("  thunk 解释（仅支持 Float(int) 与 {rcp,mul,div} 直线链；其余形态只转录不解释）：")
    for entry in sorted(thunks):
        cell = thunks[entry]
        lines = list(img.iter_func(entry, 96, detail=True))
        explained, writes, last, expr = interpret_thunk(lines, img, sf)
        if explained and writes:
            for wa, v in writes:
                W("    cell 0x%08x ← thunk 0x%08x：式=%s  末原语=0x%08x  写入 [0x%08x]=0x%08x（%r）" % (
                    cell, entry, "→".join(expr), last, wa, v, f32(v)))
                if wa != cell:
                    fails.append("thunk 0x%08x 写入 0x%08x≠触及 cell 0x%08x" % (entry, wa, cell))
        else:
            W("    cell 0x%08x ← thunk 0x%08x：未解释（式=%s）" % (cell, entry, "→".join(expr)))
            fails.append("thunk 0x%08x 未解释" % entry)
    W("  CRT sha256=%s" % crt_sha)

    # ---- 自检 ----
    W("\n==== 自检 ====")
    img._target = 0x6FBC6A48
    r = img.resolve(img.va2off(SELF_READ_SITE))
    ok_a = r is not None and r["entry"] == SELF_READ_ENTRY \
        and r["start"] < SELF_READ_SITE < r["start"] + r["ins"].size
    W("a) 已知读点 0x%08x（push offset DAT_6fbc6a48）入口=0x%08x（期望 0x%08x）：%s" % (
        SELF_READ_SITE, r["entry"] if r else 0, SELF_READ_ENTRY, "OK" if ok_a else "FAIL"))
    if r is not None:
        W("   指令=0x%08x %s %s（投票锚点数 %d）" % (r["start"], r["ins"].mnemonic, r["ins"].op_str, r["votes"]))
    if not ok_a:
        fails.append("自检 a")
    have = {c for c in thunks.values()}
    for target, note in CELLS[:6]:
        ok = target in have
        W("b) cell 0x%08x thunk 区写站命中：%s" % (target, "OK" if ok else "FAIL"))
        if not ok:
            fails.append("自检 b 0x%08x" % target)
    n_w = sum(v.get("W", 0) + v.get("?", 0) + v.get("R?", 0) for v in per_cell.values())
    n_un = len([f for f in fails if f.startswith("UNRESOLVED")])
    W("c) 全部 .text 命中已解析（UNRESOLVED=%d）；各 cell 直接写/未知访问站点合计=%d：%s" % (
        n_un, n_w, "OK" if n_un == 0 and n_w == 0 else "FAIL"))
    W("d) 软浮点模型锚不符数=%d" % len([f for f in fails if f.startswith("模型锚")]))
    if fails:
        W("自检失败：%s" % fails)
        return 3
    W("自检全过")
    return 0


if __name__ == "__main__":
    sys.exit(main())
