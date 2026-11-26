# probe_e0250g_agile.py -- 零桥「地图域下界来源／装配期挂接引擎读点／运动域沿留」转录（v2，2026-11-27 T1 取证窗，E-0250 增补五）
#   v2（同日）：八补 8.9 位置包装器族 vtable 与写站、8.10 速度读出链、8.11 请求类 vtable；新增十一「施加核静态可达面」与自检 h..k。
#   复用 probe_e0250e_cells.py 的 PE/定界/函数范围/软浮点位级模型（importlib 同目录加载），分段转录：
#     一  宿主指针槽 DAT_6fbb82bc 全镜像出现点与访问形态（读/写/取址），函数归属
#     二  Agile 对象身份：构造入口 FUN_6f02fb10 / 对象构造器 FUN_6f02cf00（vftable→RTTI）/ 析构 FUN_6f02f1f0
#     三  Agile 指针别名追踪（寄存器别名、lea 偏移副本、栈槽中转）：经别名访问的全部字段、写站全表、
#         字段地址传出站（lea/push 落寄存器→其后首个 call 的被调）、逃逸站
#     四  地图矩形写方甲（读档）：FUN_6f02fcf0 尾窗 + 流读原语 FUN_6f0527b0 / FUN_6f04d460 + 存档侧 FUN_6f030b50 头
#     五  地图矩形写方乙（地图装载）：FUN_6f02f680 头段 + 调用站 FUN_6f76e960 尾窗 + 矩形生产链
#         FUN_6f76d960 / FUN_6f724e60 / FUN_6f7203e0 / FUN_6f726b80 / FUN_6f729920 + 地形表装载 FUN_6f733490 窗 +
#         数组预留 FUN_6f73c260 尾 + 世界→格 FUN_6f7231a0
#     六  静态常量：写站 thunk（_initterm 指针表收录）+ 软浮点模型算出的位型；.rdata 常量窗
#     七  世界域↔provider 域两条换算位形的字节级全库扫描（站点/函数全表）+ 两向换算体转录
#     八  装配期挂接的引擎读点：单位创建核心/初始化器关键窗、放置体、CUnit 构造器关键字段写、
#         句柄对门体与解析体、速度读出器与类型表项 getter、运动组件惰性创建链、CPoPos 族构造器、工厂分派键、
#         位置包装器族（Position/SmartPosition/ProjectilePosition）vtable 与写站、速度读出链（[unit+0x1ec] 子对象）、
#         请求类（CMoveReq/MovementRequest/MovementGroup）vtable
#     九  沿留：缩放支两体、'e~jp' 条目消费链、复位站四调用站、类型 #1 队列体归一化比对、
#         枚举查询跳表 32 臂、弹道更新体 callee、vtable 归属扫描、调用站表
#     十  Booty Bay 期望值（输入=在库锚值，经本档公式推导）
#     十一 施加核静态可达面（适用范围）：施加核与上游体的调用站/函数指针字、再施加体与投射包装器施加体全文、
#         四个弹道调用站窗、行为创建路径、vt+0x0c 调用者惯用法扫描、单位移动订单侧各体、
#         路径带出向调用直方图、provider 原语的调用方直方图
#     十二 验收向量（位级模型算出）：软开方族三体全文、按上限缩放向量、世界↔provider 位型向量、
#         地图装载流程的文件串与调用站
#   自检（不满足即退出码 3）：
#     a) 已知读点（mov eax,[DAT_6fbb82bc]@0x6f773c5e，disp32 字段在 0x6f773c5f）定界=指令 0x6f773c5e、函数 0x6f773bf0
#     b) 下界常量 thunk 0x6f017d60 的指针槽落在 _initterm 表 [0x6f94eb54,0x6f950a94) 内；表尾取用站唯一
#     c) DAT_6fbb82bc 的 .text 出现点零未解析；写指针槽本体者恰两站
#     d) 软浮点模型锚（Float(int)/rcp/mul/div）
#     e) 两条换算位形扫描各含已知锚站
#     f) vtable 槽钉值与 RTTI 名（CUnit/CBhPoProjectile/CMissileBounce/CPoPosCl/UAGILE_DATA）
#     g) 调用站计数与归属钉值（探针自带的调用站定界通道）
#     h) 施加核 FUN_6f11fba0 / FUN_6f11fde0 / FUN_6f773bf0 / FUN_6f6b6700 的直接站数、站所在函数、函数指针字为零
#     i) 路径带 [0x6f112000,0x6f11a000) 对施加核四体、弹道带、胶水带的直接站为零；指向 0x6f77 页者只有两个 CRT 辅助体
#     j) 包装器/请求类 vtable 槽钉值（ProjectilePosition vt+0x0c、SmartPosition vt+0x0c、CUnit vt+0xb8、
#        MovementRequest vt+0x0c 及其尾跳目标）
#     k) FUN_6f773930 的函数指针字恰一处且=ProjectilePosition vt+0x0c 槽
#     l) provider 挂行为体 FUN_6f11efa0 的直接站唯一且=FUN_6f773930；CMoveReq vt+0x0c 的门通过支尾跳 FUN_6f7737f0
#     m) 初始化器→FUN_6f03ec80→FUN_6f11d1f0→工厂臂 'ap^l'→池取→CLrPath 构造器 链上直接站钉值与 RTTI
#     n) 属性工厂两条创建链：'hbp`'→CPoPosBh、'ucp`'→CPoPosCl（直接站各唯一；RTTI 钉值）
#     o) 整数开方模型 FUN_6f054340 对 math.isqrt 零不符
#     p) 软开方模型 FUN_6f054290 七锚（由 asm 常量推出）且对 IEEE 采样误差 <1e-4
#     q) 世界↔provider 位型模型十枚钉值且十个世界点（Booty Bay 下界）往返逐位相等
#     r) 软开方体 63 条且含 0x6f054317 `or eax,ecx`；整数开方 27 条；软倒数 42 条
#     s) 地图装载流程 FUN_6f76e960 含 'war3map'/'.w3e'/'.wpm'/'Path.tga' 串锚且直接站两处；地形表装载直接站唯一
#   局限（如实）：别名追踪是函数内线性数据流（汇合取并集至不动点；不跟间接转移后继、不跟 push/pop 中转副本）；
#   「字段地址传出」只认 lea/push 落寄存器或栈，其后首个 call 的被调按线性前视；换算位形扫描只认六指令/五指令的
#   紧邻形（编译器插入其它指令的变体不在表内）；只经间接转移到达的函数尾段会被函数范围规则截断（跳表臂用
#   band 从指定地址另起转录）。调用站表是字节级 E8/E9 rel32 扫描（站所在函数经多锚点定界；定不出者记「未定界」，
#   按站点地址归带），不覆盖经寄存器/栈中转的间接转移；「某带对某体零直接站」只在该意义下成立。
#   只读盘面文件；不碰共享桥；不启动/不 attach 任何进程。输出确定性。
# 用法：python -I probe_e0250g_agile.py <Game.dll>
import hashlib
import importlib.util
import re
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物的哈希跨机一致

_spec = importlib.util.spec_from_file_location("cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

AG = 0x6FBB82BC            # 宿主（UAGILE_DATA）指针槽
RECT = (0x6C, 0x70, 0x74, 0x78, 0x7C, 0x80)
CELL_C, CELL_C_THUNK = 0x6FBEDE8C, 0x6F017D60       # 角坐标→世界 常量 C 及其写站 thunk
INIT_LO, INIT_HI = 0x6F94EB54, 0x6F950A94
EAX, ECX, EDX = capstone.x86.X86_REG_EAX, capstone.x86.X86_REG_ECX, capstone.x86.X86_REG_EDX
EBP, ESP = capstone.x86.X86_REG_EBP, capstone.x86.X86_REG_ESP
CALLER_SAVED = {EAX, ECX, EDX}


def rtti(img, vft):
    """MSVC RTTI：vft−4 → 完整对象定位器 → 类型名串（规则同 probe_e0250e_bodies.rtti）。"""
    if img.va2off(vft - 4) is None:
        return None
    prev = img.words(vft - 4, 1)[0]
    if img.va2off(prev) is None:
        return None
    sig, off, cd, ptd, pcd = img.words(prev, 5)
    if sig != 0 or img.va2off(ptd + 8) is None:
        return None
    o = img.va2off(ptd + 8)
    name = img.data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def td_name(img, td):
    """类型描述符（TD）：+8 起内联名串。"""
    o = img.va2off(td + 8)
    if o is None:
        return None
    return img.data[o:o + 200].split(b"\0", 1)[0].decode("ascii", "replace")


def cstr(img, va):
    """VA 处的 C 串（池分配体传给分配器的标签＝类型名字符串的地址）。"""
    o = img.va2off(va)
    if o is None:
        return None
    return img.data[o:o + 200].split(b"\0", 1)[0].decode("ascii", "replace")


def f32(bits):
    return struct.unpack("<f", struct.pack("<I", bits & 0xFFFFFFFF))[0]


PATH_LO, PATH_HI = 0x6F112000, 0x6F11A000          # 路径带（MovementRequest vt+0x0c 尾跳目标所在）
MSL_LO, MSL_HI = 0x6F6B0000, 0x6F6C0000            # 弹道带（CMissile 族）
GLUE_LO, GLUE_HI = 0x6F773000, 0x6F774000          # 胶水带（0x6f773xxx 各体；同页 0x6f771xxx 是 CRT 辅助体，不计入）
APPLY = (0x6F11FBA0, 0x6F11FDE0, 0x6F773BF0, 0x6F6B6700)   # 施加核与上游（自检 h/i 用）
CRT_771 = (0x6F771125, 0x6F771B16)                   # 0x6f771 页 CRT 体：栈 cookie 校验／向量析构迭代（对照用）


def band_of(va):
    """地址带标签（只用于调用站来源/目标的分组；非函数归属证据）。"""
    if va is None:
        return "未定界"
    if MSL_LO <= va < MSL_HI:
        return "弹道带0x6f6b"
    if PATH_LO <= va < PATH_HI:
        return "路径带0x6f112-119"
    if 0x6F11A000 <= va < 0x6F121000:
        return "投射行为带0x6f11a-120"
    if 0x6F0F0000 <= va < 0x6F112000:
        return "位置行为带0x6f0f-111"
    if 0x6F030000 <= va < 0x6F050000:
        return "包装器带0x6f03-04f"
    if GLUE_LO <= va < GLUE_HI:
        return "胶水带0x6f773"
    if 0x6F5D0000 <= va < 0x6F700000:
        return "单位带0x6f5d-6f"
    return "0x%04x" % (va >> 16)


class P:
    def __init__(self, img):
        self.img = img
        self.fails = []
        self._fn = {}       # entry -> [ins]
        self._ent = {}      # hit_off -> 函数入口（调用站定界缓存）
        self.dumped = set()  # 本产物转录过的函数入口

    def w(self, s=""):
        print(s)

    # ---------- 转录 ----------
    def fn_ins(self, entry):
        if entry not in self._fn:
            out = []
            if self.img.va2off(entry) is not None:
                end = self.img.off2va(self.img.func_end_off(entry))
                for g in self.img.iter_func(entry, 40000, detail=True):
                    if g.address >= end:
                        break
                    out.append(g)
            self._fn[entry] = out
        return self._fn[entry]

    def line(self, g, tag="  "):
        note = ""
        if g.mnemonic in ("call", "jmp"):
            note = "   ; →%s" % self.img.call_target(g)
        imm = ""
        if g.mnemonic == "mov" and g.op_str.startswith("dword ptr [") and ", 0x" in g.op_str:
            r = rtti(self.img, int(g.op_str.split(", 0x")[1], 16))
            if r:
                imm = "   ; vftable %s" % r
        return "%s0x%08x: %-6s %s%s%s" % (tag, g.address, g.mnemonic, g.op_str, note, imm)

    def dump(self, entry, lo=None, hi=None, title=None, maxlines=None):
        """函数体（自入口线性到函数范围末）全文或地址窗 [lo,hi] 内的指令；maxlines=只取前 N 条。"""
        img = self.img
        if img.va2off(entry) is None:
            self.w("\n==== %s：0x%08x 不在盘面 ====" % (title or "函数体", entry))
            return []
        ins = self.fn_ins(entry)
        end = img.off2va(img.func_end_off(entry))
        sel = [g for g in ins if (lo is None or g.address >= lo) and (hi is None or g.address <= hi)]
        cut = maxlines is not None and len(sel) > maxlines
        if cut:
            sel = sel[:maxlines]
        self.dumped.add(entry)
        self.w("\n==== 函数体 0x%08x..0x%08x%s（%d 条；体共 %d 条%s）%s====" % (
            entry, end, " 窗 [0x%08x..0x%08x]" % (lo, hi) if lo is not None else "", len(sel), len(ins),
            "；只取前 %d 条，余略" % maxlines if cut else "",
            ("  《%s》" % title) if title else ""))
        for g in sel:
            self.w(self.line(g))
        self.w("-- %d 条" % len(sel))
        return sel

    def band(self, lo, hi, start=None, tag="尾段"):
        """自 start（缺省 lo）线性反汇编到 hi（不含）；不经锚点，全部按给定 tag 标注。"""
        img = self.img
        pos = img.va2off(start if start is not None else lo)
        n = 0
        self.w("\n==== %s线性转录 [0x%08x,0x%08x) 自 0x%08x 起 ====" % (tag, lo, hi, start if start is not None else lo))
        while pos is not None and pos < img.va2off(hi):
            g = img.decode(img.off2va(pos), 16)
            if g is None:
                self.w("    0x%08x: 无法解码" % img.off2va(pos))
                break
            self.w(self.line(g, tag="    "))
            pos += g.size
            n += 1
        self.w("-- %d 条" % n)

    # ---------- 调用站定界（同 probe_e0250e_cells.resolve 的三通道，只校验首指令形态） ----------
    def entry_of(self, hit_off, check):
        if hit_off in self._ent:
            return self._ent[hit_off]
        img = self.img
        hva = img.off2va(hit_off)
        votes = {}
        for aoff in img.prev_anchors(hit_off, 16):
            starts, failed = img.sweep(aoff, hit_off + 1)
            if failed or hva not in starts:
                continue
            ins = img.decode(hva, 16)
            if ins is None or not check(ins):
                continue
            votes.setdefault(hva, []).append(aoff)
        votes_all = dict(votes)
        votes = {s: who for s, who in votes.items() if len(who) >= 2}
        if not votes:
            # 单锚点支持：独立通道复核——回溯到「RET/INT3/NOP 填充后的 55 8B EC 序言」入口，自该入口线性扫描须落在同一指令起点
            singles = {s: who for s, who in votes_all.items() if len(who) == 1}
            if singles:
                s0, who0 = max(singles.items(), key=lambda kv: -kv[1][-1])
                p = img.prologue_entry(hit_off)
                if p is not None:
                    pstarts, pf = img.sweep(p, hit_off + 1)
                    if not pf and s0 in pstarts:
                        votes = {s0: [p] + list(who0)}
        ent = None
        if votes:
            s, who = max(votes.items(), key=lambda kv: -kv[1][-1])
            ent = img.entry_label(who[-1], hva)
            p = img.prologue_entry(hit_off)
            if p is not None:
                pstarts, pf = img.sweep(p, hit_off + 1)
                if not pf and s in pstarts:
                    ent = max(ent, img.off2va(p))
        self._ent[hit_off] = ent
        return ent

    def _is_call5(self, g):
        return g.mnemonic in ("call", "jmp") and g.size == 5 and g.op_str.startswith("0x")

    def callers(self, va, title="调用站"):
        """直接 call/jmp rel32 站（字节级 E8/E9 扫描+站点定界）与函数指针字出现点。"""
        img = self.img
        tb = img.data[img.traw:img.traw + img.tn]
        self.w("\n---- 0x%08x 的直接调用/尾跳站与函数指针字出现点（%s）----" % (va, title))
        res = {}
        for opc, nm in ((0xE8, "call"), (0xE9, "jmp")):
            sites = []
            i = tb.find(bytes([opc]))
            while i >= 0:
                if i + 5 <= len(tb) and img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0] == va:
                    sites.append(img.traw + i)
                i = tb.find(bytes([opc]), i + 1)
            rows = [(img.off2va(off), self.entry_of(off, self._is_call5)) for off in sites]
            res[nm] = rows
            self.w("  %s 站 %d：%s" % (nm, len(rows), " ".join(
                "0x%08x@%s" % (s, "0x%08x" % e if e is not None else "未定界") for s, e in sorted(rows))))
        ptr = img.find_dwords(va)
        self.w("  dword 字出现点 %d：%s" % (len(ptr), " ".join("%s:0x%08x" % (s[0], img.off2va(o)) for s, o in ptr[:16])))
        return res

    # ---------- 归一化同构比对（规则同 probe_e0250e_bodies --same） ----------
    def nbody(self, va):
        img = self.img
        out = []
        if img.va2off(va) is None:
            return out
        end = img.off2va(img.func_end_off(va))
        for g in img.iter_func(va, 20000, detail=False):
            if g.address >= end:
                break
            ops = g.op_str.split("   ;")[0].strip()
            rel = g.address - va
            if g.mnemonic[:1] == "j" and re.fullmatch(r"0x[0-9a-f]{8}", ops):
                out.append("%04x %s REL%+d" % (rel, g.mnemonic, int(ops, 16) - va - rel))
            else:
                out.append("%04x %s %s" % (rel, g.mnemonic, re.sub(r"0x[0-9a-f]{8}", "ABS", ops)))
        return out

    def same(self, ref, others):
        self.w("\n==== 归一化同构比对：基准 0x%08x（%d 条）====" % (ref, len(self.nbody(ref))))
        for o in others:
            rb, ob = self.nbody(ref), self.nbody(o)
            nd = sum(1 for x, y in zip(rb, ob) if x != y) + abs(len(rb) - len(ob))
            self.w("  0x%08x：%d 条，归一化后不同 %d 条" % (o, len(ob), nd))
            for k, (x, y) in enumerate(zip(rb, ob)):
                if x != y:
                    self.w("    #%d 基准[%s]  本体[%s]" % (k, x, y))
        for o in [ref] + others:
            cs = ["#%d→%s" % (k, self.img.call_target(g)) for k, g in enumerate(self.fn_ins(o)) if g.mnemonic == "call"]
            self.w("    0x%08x 的 call 目标：%s" % (o, " ".join(cs)))

    # ---------- 带内字段访问扫描（规则同 probe_e0250e_bodies --fieldscan-any：整带单次线性扫描，解码中断在下一锚点重同步）----------
    def fieldscan_any(self, lo, hi, disps, base_excl=("ebp", "esp")):
        img = self.img
        lo_off, hi_off = img.va2off(lo), img.va2off(hi)
        starts = sorted(x for x in img.anchors if lo_off <= x < hi_off)
        out = []
        k, pos_off = 0, (starts[0] if starts else hi_off)
        segs, resync = 0, 0
        while pos_off < hi_off:
            img.sweep(pos_off, hi_off)
            st = img.sweeps[pos_off]
            for va, size, mn, tgt in st["ins"]:
                g = img.decode(va, 16)
                if g is None or g.size != size:
                    continue
                for op in g.operands:
                    if op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp in disps and op.mem.base != 0 \
                            and g.reg_name(op.mem.base) not in base_excl:
                        out.append((img.entry_label(pos_off, va), va, mn, g.op_str,
                                    "W" if op.access & capstone.CS_AC_WRITE else "R"))
            segs += 1
            if not st["failed"]:
                break
            while k < len(starts) and starts[k] <= st["pos"]:
                k += 1
            if k >= len(starts):
                break
            pos_off = starts[k]
            resync += 1
        return out, segs, resync, len(starts)

    def chk(self, ok, name):
        self.w("自检 %s：%s" % (name, "OK" if ok else "FAIL"))
        if not ok:
            self.fails.append(name)

    # ---------- 直接 call/jmp rel32 站全库索引（按目标或按站点地址取用）----------
    def rel_sites(self):
        if getattr(self, "_rel", None) is None:
            img = self.img
            tb = img.data[img.traw:img.traw + img.tn]
            rows = []
            for opc in (0xE8, 0xE9):
                i = tb.find(bytes([opc]))
                while i >= 0:
                    if i + 5 <= len(tb):
                        site = img.tva + i
                        rows.append((site, opc, site + 5 + struct.unpack_from("<i", tb, i + 1)[0]))
                    i = tb.find(bytes([opc]), i + 1)
            self._rel = rows
        return self._rel

    def callers_band(self, va, title="", show=None):
        """0x%08x 的直接 call/jmp rel32 站：按站点地址带汇总；show（带名后缀列表）内的来源带逐站列出并定界。"""
        rows = [(s, o) for s, o, t in self.rel_sites() if t == va]
        cnt, per, unk = {}, {}, 0
        for s, o in rows:
            k = "%s@%s" % ("call" if o == 0xE8 else "jmp", band_of(s))
            cnt[k] = cnt.get(k, 0) + 1
            per.setdefault(k, []).append(s)
        self.w("\n---- 0x%08x 的直接 call/jmp rel32 站 %d 处（按站点地址带）%s----" % (
            va, len(rows), "《%s》" % title if title else ""))
        self.w("  " + (" ".join("%s×%d" % kv for kv in sorted(cnt.items())) or "无"))
        for k in sorted(per):
            if show is None or any(x in k for x in show):
                ents = []
                for s in sorted(per[k]):
                    e = self.entry_of(self.img.va2off(s), self._is_call5)
                    unk += e is None
                    ents.append("0x%08x@%s" % (s, "0x%08x" % e if e is not None else "?"))
                self.w("  [%s] %s" % (k, " ".join(ents)))
        ptr = self.img.find_dwords(va)
        self.w("  函数指针字出现点 %d：%s" % (
            len(ptr), " ".join("%s:0x%08x" % (s[0], self.img.off2va(o)) for s, o in ptr[:12])))
        return rows, ptr

    def band_calls(self, lo, hi, title, watch, watch_bands):
        """站点地址 ∈ [lo,hi) 的全部直接 call/jmp rel32 站（字节级扫描，含非指令字节的假站）：
        站所在函数定界成功者按目标带汇总；目标 ∈ watch 或 ∈ watch_bands 的逐站定界；未定界站逐站列出（站｜目标）。"""
        rows = [(s, o, t) for s, o, t in self.rel_sites() if lo <= s < hi]
        cnt, per, sites, unk, unres = {}, {}, {}, 0, []
        for s, o, t in rows:
            e = self.entry_of(self.img.va2off(s), self._is_call5)
            if e is None:
                unk += 1
                unres.append((s, o, t))
                continue
            b = band_of(t)
            cnt[b] = cnt.get(b, 0) + 1
            d = per.setdefault(b, {})
            d[t] = d.get(t, 0) + 1
            if t in watch or b in watch_bands:
                sites.setdefault(t, []).append((s, e))
        self.w("\n==== %s：站点 ∈ [0x%08x,0x%08x) 的直接 call/jmp rel32 字节命中 %d 处（已定界 %d／未定界 %d），目标按带 ====" % (
            title, lo, hi, len(rows), len(rows) - unk, unk))
        for b, n in sorted(cnt.items(), key=lambda kv: (-kv[1], kv[0])):
            self.w("  %-22s ×%-5d（不同目标 %d 个）" % (b, n, len(per[b])))
        self.w("-- 各带的不同目标（地址×站数）--")
        for b in sorted(cnt, key=lambda k: (-cnt[k], k)):
            self.w("  [%s] %s" % (b, " ".join("0x%08x×%d" % (t, n) for t, n in sorted(per[b].items()))))
        self.w("-- 盯视目标逐站（目标 ← 站@站所在函数）--")
        for t in sorted(sites):
            self.w("  0x%08x ← %s" % (t, " ".join("0x%08x@0x%08x" % (s, e) for s, e in sorted(sites[t]))))
        self.w("-- 未定界站（站｜call/jmp｜目标｜目标带）%d 处：字节级扫描的全部命中均已计入负结论 --" % len(unres))
        for s, o, t in sorted(unres):
            self.w("  0x%08x  %s  → 0x%08x  %s" % (s, "call" if o == 0xE8 else "jmp", t, band_of(t)))
        return rows, cnt, sites

    # ---------- 含立即数的指令定位（dword 字段在 off）与其所在函数窗 ----------
    def imm_site(self, off, imm, before=0):
        """操作数以立即数 imm 结尾、imm 的 dword 字段在 off 的指令：返回 (指令起点偏移, 函数入口) 或 (None, None)。"""
        img = self.img
        found = None
        for k in range(1, 11):
            g = img.decode(img.off2va(off - k), 16)
            if g is None or g.size < k + 4 or not g.op_str.lower().endswith("0x%08x" % imm):
                continue
            e = self.entry_of(off - k, lambda i: i.address == img.off2va(off - k))
            if e is not None:
                found = (off - k, e, g)      # 取最长（含前缀）的可定界解码
        if found is None:
            return None, None, None
        st, e, g = found
        if before:
            for h in [x for x in self.fn_ins(e) if x.address < img.off2va(st)][-before:]:
                self.w("        " + self.line(h).strip())
        self.dumped.add(e)
        return st, e, g

    def imm_sites(self, imm, title, before=0, only=None):
        """立即数 imm 的 .text 全部 dword 出现点：指令、所在函数（、之前 before 条）。only=节名过滤。"""
        img = self.img
        self.w("\n---- 立即数 0x%08x 的 %s dword 出现点（指令｜函数｜指令文本）%s----" % (
            imm, "非执行节" if only else ".text", "《%s》" % title if title else ""))
        out = []
        for s, off in img.find_dwords(imm, only or [img.text]):
            va = img.off2va(off)
            if only:
                o4 = va & ~3
                self.w("  %-8s 字段 0x%08x；对齐字 0x%08x：%s" % (
                    s[0], va, o4, " ".join("%08x" % x for x in img.words(o4 - 8, 6)) if img.va2off(o4 - 8) is not None
                    else "（贴近节首，窗略）"))
                out.append((s[0], va))
                continue
            st, e, g = self.imm_site(off, imm, before)
            self.w("  字段 0x%08x  指令 %s  fn=%s  %s" % (
                va, "0x%08x" % img.off2va(st) if st is not None else "未定出",
                "0x%08x" % e if e is not None else "未定界", "%s %s" % (g.mnemonic, g.op_str) if g is not None else ""))
            out.append((va, st, e))
        self.w("  合计 %d 处" % len(out))
        return out

    def vt_table(self, vt, n, name):
        """vtable 前 n 槽与 RTTI 名。"""
        img = self.img
        self.w("\n  vtable 0x%08x《%s》RTTI=%s：%s" % (
            vt, name, rtti(img, vt), " ".join("+0x%03x=0x%08x" % (o, img.words(vt + o, 1)[0]) for o in range(0, n, 4))))

    def around(self, va, before=0, after=0, title=""):
        """指令 va 所在函数内，之前 before 条、之后 after 条。"""
        img = self.img
        e = self.entry_of(img.va2off(va), lambda i: True)
        if e is None:
            self.w("\n  [0x%08x 未定界]" % va)
            return []
        ins = self.fn_ins(e)
        k = next((i for i, g in enumerate(ins) if g.address == va), None)
        if k is None:
            self.w("\n  [0x%08x 不在函数 0x%08x 的线性体内]" % (va, e))
            return []
        self.dumped.add(e)
        sel = ins[max(0, k - before):k + after + 1]
        self.w("\n  《%s》函数 0x%08x 内 0x%08x 前 %d 条后 %d 条：" % (title, e, va, before, after))
        for g in sel:
            self.w("    " + self.line(g).strip() + ("   ←" if g.address == va else ""))
        return sel


# ======================================================================================
def section_slot(p):
    """一：指针槽出现点与访问形态。"""
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 一、宿主指针槽 DAT_6fbb82bc：全镜像出现点与访问形态")
    W("######################################################################")
    W("DAT_6fbb82bc 磁盘：%s" % ("位于 raw 数据之后（加载清零区）" if img.va2off(AG) is None
                              else "0x%08x" % img.words(AG, 1)[0]))
    hits = img.find_dwords(AG)
    per = {}
    for s, off in hits:
        per[s[0]] = per.get(s[0], 0) + 1
    W("全镜像出现点=%d 按节=%s" % (len(hits), " ".join("%s:%d" % kv for kv in sorted(per.items()))))
    img._target = AG
    rows, unres, fns = [], [], {}
    for s, off in hits:
        if s[0] != ".text":
            W("  [非 .text] %-8s va=0x%08x" % (s[0], img.off2va(off)))
            continue
        r = img.resolve(off)
        if r is None:
            unres.append(img.off2va(off))
            continue
        cls, sub = img.classify(r["ins"], r["va"])
        rows.append((r["start"], r["entry"], cls, r["ins"].mnemonic + " " + r["ins"].op_str, r["weak"]))
        fns.setdefault(r["entry"], []).append(r["start"])
    W(".text 出现点 %d，未解析 %d，涉及函数 %d 个" % (len(rows), len(unres), len(fns)))
    cnt = {}
    for row in rows:
        cnt[row[2]] = cnt.get(row[2], 0) + 1
    W("分类计数=%s" % " ".join("%s:%d" % kv for kv in sorted(cnt.items())))
    W("-- 全部站点（指令地址｜函数入口｜类｜指令）--")
    for row in sorted(rows):
        W("  0x%08x  fn=0x%08x  %-8s %s%s" % (row[0], row[1], row[2], row[3],
                                             "  （单锚点+序言回溯一致）" if row[4] else ""))
    W("-- 引用函数入口全表（%d 个）--" % len(fns))
    W("  " + " ".join("0x%08x" % e for e in sorted(fns)))
    return fns, rows, unres


def section_identity(p):
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 二、Agile 对象身份（构造入口／对象构造器／析构）")
    W("######################################################################")
    p.dump(0x6F02FB10, title="AgileInitializeContext（分配 0x8c 字节→构造→装指针槽）")
    p.dump(0x6F02CF00, title="UAGILE_DATA 对象构造器")
    p.dump(0x6F02F1F0, title="析构（经 vftable 槽 0 标量删除后清指针槽）")
    p.dump(0x6F031CE0, lo=0x6F031D79, hi=0x6F031DE7, title="构造器内调的族对象装配体（只写 +0x40/+0x44）")
    W("vftable 0x6f95221c RTTI=%s；vftable 0x6f952208 RTTI=%s" % (rtti(img, 0x6F95221C), rtti(img, 0x6F952208)))


def section_alias(p, fns):
    """三：Agile 指针别名追踪（寄存器别名+lea 偏移+栈槽中转）。"""
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 三、Agile 指针别名追踪：经别名访问的字段、写站全表、字段地址传出站、逃逸站")
    W("######################################################################")
    writes, acc, out_gr, esc = [], [], {}, []
    for entry in sorted(fns):
        al, sl = {}, {}
        ins_list = p.fn_ins(entry)
        for k, g in enumerate(ins_list):
            ops, mn = g.operands, g.mnemonic
            for op in ops:
                if op.type == X86_OP_MEM and op.mem.base in al and op.mem.index == 0:
                    off = (al[op.mem.base] + op.mem.disp) & 0xFFFFFFFF
                    rw = "W" if op.access & capstone.CS_AC_WRITE else "R"
                    acc.append((entry, g.address, off, rw, "%s %s" % (mn, g.op_str)))
                    if rw == "W":
                        writes.append((entry, g.address, off, "%s %s" % (mn, g.op_str)))
            newal, newsl = dict(al), dict(sl)
            if mn == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG:
                d = ops[0].reg
                if ops[1].type == X86_OP_MEM and ops[1].mem.base == 0 and ops[1].mem.index == 0 \
                        and ops[1].mem.disp == AG and ops[1].mem.segment == 0:
                    newal[d] = 0
                elif ops[1].type == X86_OP_REG and ops[1].reg in al:
                    newal[d] = al[ops[1].reg]
                elif ops[1].type == X86_OP_MEM and ops[1].mem.base == EBP and ops[1].mem.index == 0 \
                        and (EBP, ops[1].mem.disp) in sl:
                    newal[d] = sl[(EBP, ops[1].mem.disp)]
                else:
                    newal.pop(d, None)
            elif mn == "mov" and len(ops) == 2 and ops[0].type == X86_OP_MEM and ops[1].type == X86_OP_REG \
                    and ops[1].reg in al and ops[0].mem.index == 0:
                m = ops[0].mem
                if m.base in (EBP, ESP):
                    newsl[(m.base, m.disp)] = al[ops[1].reg]
                else:
                    esc.append((entry, g.address, al[ops[1].reg], "%s %s" % (mn, g.op_str)))
            elif mn == "mov" and len(ops) == 2 and ops[0].type == X86_OP_MEM and ops[0].mem.index == 0 \
                    and ops[0].mem.base in (EBP, ESP):
                newsl.pop((ops[0].mem.base, ops[0].mem.disp), None)
            elif mn == "lea" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM \
                    and ops[1].mem.index == 0 and ops[1].mem.base in al:
                newal[ops[0].reg] = (al[ops[1].mem.base] + ops[1].mem.disp) & 0xFFFFFFFF
            elif mn in ("add", "sub") and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[0].reg in al \
                    and ops[1].type == X86_OP_IMM:
                v = ops[1].imm & 0xFFFFFFFF
                newal[ops[0].reg] = (al[ops[0].reg] + (v if mn == "add" else -v)) & 0xFFFFFFFF
            else:
                _, wrs = g.regs_access()
                for r in wrs:
                    newal.pop(r, None)
                if mn == "call":
                    for r in CALLER_SAVED:
                        newal.pop(r, None)
            al, sl = newal, newsl
            # 字段地址传出：lea r,[alias+disp]（r 非栈基）→ 其后首个 call 的被调；push alias → 其后首个 call 的被调
            if mn == "lea" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM \
                    and ops[1].mem.index == 0 and ops[1].mem.base in al and ops[0].reg not in (EBP, ESP):
                off = (al[ops[1].mem.base] + ops[1].mem.disp) & 0xFFFFFFFF
                callee = None
                for h in ins_list[k + 1:k + 60]:
                    if h.mnemonic == "call":
                        callee = img.call_target(h)
                        break
                    if h.mnemonic == "ret" or (h.mnemonic == "jmp" and not h.op_str.startswith("0x")):
                        break
                out_gr.setdefault((off, g.reg_name(ops[0].reg), "lea", callee), []).append((entry, g.address))
            if mn == "push" and ops and ops[0].type == X86_OP_REG and ops[0].reg in al:
                callee = None
                for h in ins_list[k + 1:k + 40]:
                    if h.mnemonic == "call":
                        callee = img.call_target(h)
                        break
                out_gr.setdefault((al[ops[0].reg], "push", "push", callee), []).append((entry, g.address))
    W("---- 经 Agile 指针别名（含栈槽中转）的全部写站（函数｜指令｜字段｜指令文本）----")
    for wv in sorted(writes, key=lambda x: (x[2], x[1])):
        W("  fn=0x%08x  0x%08x  +0x%03x  %s" % wv)
    wr_rect = [w for w in writes if w[2] in RECT]
    W("-- 写站合计 %d 处；其中矩形族字段 +0x6c..+0x80：%d 处（函数 %s）--" % (
        len(writes), len(wr_rect), " ".join(sorted({"0x%08x" % w[0] for w in wr_rect}))))
    W("---- 矩形族字段 +0x6c..+0x80 的全部访问（读/写）----")
    for a in acc:
        if a[2] in RECT:
            W("  fn=0x%08x  0x%08x  +0x%03x %s  %s" % a)
    W("---- 字段地址传出站（字段｜落点寄存器｜形｜其后首个 call 的被调 → 站点）----")
    for key in sorted(out_gr, key=lambda k: (k[0], k[2], str(k[3]))):
        if key[0] in RECT or key[0] == 0:
            st = out_gr[key]
            W("  +0x%03x 落 %-4s %-4s callee=%-22s ×%d  站=%s" % (
                key[0], key[1], key[2], str(key[3]), len(st),
                " ".join("0x%08x@0x%08x" % (e, s) for e, s in st[:6]) + (" …" if len(st) > 6 else "")))
    W("---- 逃逸站（Agile 指针或其偏移副本存入非栈内存）：%d 处 ----" % len(esc))
    for e in esc:
        W("  fn=0x%08x  0x%08x  +0x%03x  %s" % e)
    return writes, out_gr


def section_load(p):
    W = p.w
    W("\n\n######################################################################")
    W("# 四、地图矩形写方甲：读档路径 FUN_6f02fcf0")
    W("######################################################################")
    p.dump(0x6F02FCF0, lo=0x6F02FCF0, hi=0x6F02FD90, title="读档体头段")
    p.dump(0x6F02FCF0, lo=0x6F02FF3C, hi=0x6F02FFB8,
           title="读档体字段读入窗（+0x38/+0x3c/+0x54 经 FUN_6f04d460；矩形族经 FUN_6f0527b0）")
    p.dump(0x6F0527B0, title="流读 4 字节→经 EDX 写穿")
    p.dump(0x6F04D460, title="流读 dword→经栈参指针写穿")
    p.dump(0x6F04D490, title="流读 dword 到栈槽（上面两体的内层）")
    p.dump(0x6F030B50, lo=0x6F030B50, hi=0x6F030BE4, title="存档侧头段（对照：读档所读即存档所写）")
    p.callers(0x6F02FCF0, "读档体调用站")


def section_mapload(p):
    W = p.w
    W("\n\n######################################################################")
    W("# 五、地图矩形写方乙：地图装载 FUN_6f02f680 与矩形生产链")
    W("######################################################################")
    p.dump(0x6F02F680, lo=0x6F02F680, hi=0x6F02F7C7, title="地图装载体头段（矩形族五连写 + 网格尺寸派生）")
    p.callers(0x6F02F680, "地图装载体调用站")
    p.dump(0x6F76E960, lo=0x6F76EB5A, hi=0x6F76EBF9, title="调用站所在窗（param_2≠0 支；矩形=FUN_6f76d960(&rect,0)）")
    p.dump(0x6F76D960, title="界族分派器（EDX==0→FUN_6f724e60；≠0→FUN_6f726b80；拷 16 字节）")
    p.dump(0x6F724E60, title="地形表四界 getter（EDX==0 支，本调用站所走）")
    p.dump(0x6F7203E0, title="角坐标 n → 世界坐标：Float(128·n)+C")
    p.dump(0x6F726B80, title="配置读取版四界（EDX≠0 支，本调用站不走）")
    p.dump(0x6F729920, title="地图角世界界缓存（写地形管理器 +0xc4..+0xd0；同一常量 98304）")
    p.dump(0x6F733490, lo=0x6F733490, hi=0x6F733544,
           title="地形表装载头（宽/高→+0xb4/+0xb8；原点 x/y；计数=宽×高→数组预留）")
    p.dump(0x6F733490, lo=0x6F73358B, hi=0x6F733679, title="逐 tile 打包循环（角坐标量化→dword0）")
    p.dump(0x6F73C260, lo=0x6F73C260, hi=0x6F73C278, title="数组预留头")
    p.dump(0x6F73C260, lo=0x6F73C392, hi=0x6F73C3A5, title="数组预留尾（[this+4]=count ⇒ 管理器 +0xe0）")
    p.dump(0x6F7231A0, title="世界→格索引（x 减管理器 +0xc8、y 减 +0xc4；界 +0xb4/+0xb8）")


def section_consts(p):
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 六、静态常量：写站 thunk（_initterm 指针表收录）与位型")
    W("######################################################################")
    tab = img.words(C.RCP_TAB_VA, 1025)
    sf = C.Soft(tab)
    anchors = [
        ("Float(0)", C.m_int(0), 0x00000000), ("Float(1)", C.m_int(1), 0x3F800000),
        ("Float(-1)", C.m_int(-1), 0xBF800000), ("Float(32)", C.m_int(32), 0x42000000),
        ("Float(299)", C.m_int(299), 0x43958000), ("Float((1<<24)+1) 截断", C.m_int((1 << 24) + 1), 0x4B800000),
        ("rcp(1.0)", sf.rcp(0x3F800000), 0x3F800000), ("rcp(2.0)", sf.rcp(0x40000000), 0x3F000000),
        ("mul(1.0,3.5)", sf.mul(0x3F800000, 0x40600000), 0x40600000),
        ("div(7.0,7.0)", sf.div(0x40E00000, 0x40E00000), 0x3F800000),
    ]
    W("软浮点模型锚：")
    for nm, got, exp in anchors:
        W("  锚 %-22s = 0x%08x（期望 0x%08x）%s" % (nm, got, exp, "" if got == exp else "  ← 不符"))
    p.chk(all(g == e for _, g, e in anchors), "d 软浮点模型锚")
    val = {}
    for cell, thunk, note in ((CELL_C, CELL_C_THUNK, "角坐标→世界 常量 C"), (0x6FBB8238, 0x6F001C20, "地图域余量 cell"),
                              (0x6FBEDE70, 0x6F017B90, "配置版四界乘子 cell"), (0x6FBB8280, 0x6F001D00, "管理器 +8 初值 cell")):
        W("\n-- cell 0x%08x（%s）--" % (cell, note))
        W("  磁盘：%s" % ("位于 raw 数据之后（加载清零区）" if img.va2off(cell) is None else "0x%08x" % img.words(cell, 1)[0]))
        hits = img.find_dwords(cell, [img.text])
        cls_cnt = {}
        for _, off in hits:
            img._target = cell
            r = img.resolve(off)
            if r is None:
                W("  UNRESOLVED 0x%08x" % img.off2va(off))
                continue
            c, _ = img.classify(r["ins"], r["va"])
            cls_cnt[c] = cls_cnt.get(c, 0) + 1
            if c != "R":
                W("  %-7s 0x%08x  fn=0x%08x  %s %s" % (c, r["start"], r["entry"], r["ins"].mnemonic, r["ins"].op_str))
        W("  分类计数=%s" % " ".join("%s:%d" % kv for kv in sorted(cls_cnt.items())))
        p.dump(thunk, title="写站 thunk")
        inside = []
        for s, o in img.find_dwords(thunk, [x for x in img.secs if not (x[5] & 0x20000000)]):
            W("  指针表收录：%s va=0x%08x" % (s[0], img.off2va(o)))
            inside.append(INIT_LO <= img.off2va(o) < INIT_HI)
        exp, wr, last, expr = C.interpret_thunk(list(img.iter_func(thunk, 16, detail=True)), img, sf)
        if exp:
            for wa, v in wr:
                W("  解释：式=%s → 写入 [0x%08x]=0x%08x（IEEE 解释 %r）" % ("→".join(expr), wa, v, f32(v)))
                if wa == cell:
                    val[cell] = v
        else:
            W("  解释：未解释（式=%s）" % "→".join(expr))
        if cell == CELL_C:
            p.chk(bool(inside) and all(inside) and CELL_C in val, "b 下界常量 thunk 指针槽在 _initterm 表内且解释出的写入目标=该 cell")
    W("\n-- .rdata 常量窗（按节映射直读；IEEE 解释仅供参考）--")
    for va, nm in ((0x6FA59554, "地形角界 K"), (0x6FA59550, "定点化加数"), (0x6FB593E8, "装载体除数"),
                   (0x6F952108, "1/128"), (0x6F950D88, "0.5"), (0x6F95D80C, "128.0"), (0x6FA5954C, "32768.0"),
                   (0x6FB59478, "FLT_MAX"), (0x6FB59394, "1e-4")):
        ws = img.words(va, 4)
        W("  0x%08x %-14s %s   %s" % (va, nm, " ".join("%08x" % x for x in ws), " ".join("%-13.9g" % f32(x) for x in ws)))
    W("\n-- 角坐标→世界 换算的机械推导（逐位转录 FUN_6f7203E0：bits=(n|0x11e00)<<14；a=f32(bits)；T=软加(a,C)）--")
    W("   FUN_6f7203E0：push ecx; or edx,0x11e00; shl edx,0xe; [ebp-4]=edx; push &C; lea edx,[ebp-4]; call FUN_6f0529d0（*dst=*a+*b）")
    W("   FUN_6f729920 同值构造：bits2=(n<<14)|0x47800000（地形管理器角界缓存所减常量=0x6fa59554）")

    def world_bits(n):
        return ((n | 0x11E00) << 14) & 0xFFFFFFFF

    ok_two = all(world_bits(n) == (((n << 14) | 0x47800000) & 0xFFFFFFFF) for n in range(512))
    p.chk(ok_two, "d 两种位构造 (n|0x11e00)<<14 与 (n<<14)|0x47800000 对 n=0..511 逐位相等")
    exact = True
    if CELL_C in val:
        cb = val[CELL_C]
        for n in (0, 158, 206, 350, 302, 511):
            ab = world_bits(n)
            a, s = f32(ab), f32(ab) + f32(cb)
            exact = exact and s == float(int(s)) and int(s) == int(a) + int(f32(cb))
            sb = struct.unpack("<I", struct.pack("<f", s))[0]
            W("  T(%3d): bits=0x%08x（%r）  +C=0x%08x（%r）  = 0x%08x（%r）" % (n, ab, a, cb, f32(cb), sb, s))
    p.chk(exact, "d 软加在所列 n 上无舍入（两操作数与和均为精确整数）")
    return val


def world_of(n, cb):
    """角坐标 n（9 位）→ 世界坐标：逐位转录 FUN_6f7203E0（bits=(n|0x11e00)<<14）再加常量 C。"""
    return f32(((n | 0x11E00) << 14) & 0xFFFFFFFF) + f32(cb)


def sar(v, n):
    """32 位算术右移。"""
    return ((((v & 0xFFFFFFFF) ^ 0x80000000) - 0x80000000) >> n) & 0xFFFFFFFF


def flush_div32(bits):
    """世界→provider 的六指令位型（如 FUN_6f773630 0x6f773673..0x6f773685）：指数域减 5（÷32），指数域 <6 冲零。
    入参 bits＝软减 (w−下界) 的位型。"""
    c = ((bits - 0x03000000) & 0xFFFFFFFF) ^ bits
    a = (bits + 0xFD800000) & 0xFFFFFFFF
    return ((~sar(c, 31)) & 0xFFFFFFFF) & a


def flush_mul32(bits):
    """provider→世界的五指令位型（如 FUN_6f773860 0x6f7738ac..0x6f7738bf）：指数域非零则加 5（×32），零／次正规保持。"""
    if (bits & 0x7F800000) == 0:          # neg 0 不借位 → sbb 得 0 → 加 0
        return bits & 0xFFFFFFFF
    return (bits + 0x02800000) & 0xFFFFFFFF


def isqrt32(x):
    """逐位转录 FUN_6f054340：16 轮逐位恢复整数开方，返回 floor(sqrt(x))。
    每轮 r=4r+x 高两位、x 左移 2 位、q 翻倍（q=2·已得根）；q<r（即 r≥q+1=4R+1）则 r−=q+1、q+=2；末尾 q>>1。"""
    ebx, esi, eax = x & 0xFFFFFFFF, 0, 0
    for _ in range(16):
        edx = (ebx >> 30) & 3
        esi = ((esi * 4) & 0xFFFFFFFF) | edx
        ebx = (ebx << 2) & 0xFFFFFFFF
        eax = (eax + eax) & 0xFFFFFFFF
        if eax < esi:
            esi = (esi + ((0xFFFFFFFF - eax) & 0xFFFFFFFF)) & 0xFFFFFFFF     # r −= q + 1
            eax = (eax + 2) & 0xFFFFFFFF
    return eax >> 1


def soft_sqrt_bits(sf, x):
    """逐位转录 FUN_6f054290（软开方）：x≤0→0；否则 尾数部=0x3f800000|((isqrt(idx)−0xb504)·0xb505>>8)，
    指数域=(((e−127)−odd) 算术右移 1 位＋127)<<23 | (odd ? 0x3504f3 : 0)，odd=(e−127)&1（`shl ecx,0x1f; sar ecx,0x1f`
    是 ESI 最低位的符号扩展，不是符号位）；二者软乘。idx=0x80000000|(m<<8)|(m>>15)。"""
    x &= 0xFFFFFFFF
    if ((((x + x) & 0xFFFFFFFF) & ((~sar(x, 31)) & 0xFFFFFFFF)) & 0xFFFFFFFF) == 0:
        return 0
    m = x & 0x7FFFFF
    e = x >> 23
    idx = (0x80000000 | ((m << 8) & 0xFFFFFFFF) | (m >> 15)) & 0xFFFFFFFF
    r = isqrt32(idx)
    c1 = ((((r - 0xB504) & 0xFFFFFFFF) * 0xB505) & 0xFFFFFFFF) >> 8
    c1 |= 0x3F800000
    esi = (e - 0x7F) & 0xFFFFFFFF
    odd = esi & 1
    ecx = (0xFFFFFFFF if odd else 0) & 0xFFFFFFFF           # shl ecx,0x1f; sar ecx,0x1f → −odd
    eax = (ecx + esi) & 0xFFFFFFFF                            # lea eax,[ecx+esi] → (e−127)−odd
    edx = 0xFFFFFFFF if sar(eax, 31) & 1 else 0                # cdq：符号扩展
    eax = (eax - edx) & 0xFFFFFFFF                             # sub eax,edx：负数加一
    ecx &= 0x3504F3
    c2 = ((((sar(eax, 1) + 0x7F) & 0xFFFFFFFF) << 23) & 0xFFFFFFFF) | ecx
    return sf.mul(c2, c1)


def fbits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def scale_to_cap(sf, vx, vy, cap):
    """逐位转录 FUN_6f10c3c0：k=cap·rcp(软开方(vx²+vy²))；v'=v·k。
    平方、k、缩放用模型的软乘／软倒数／软开方；两平方之和在 9.1 所列向量上可被 float 精确表示，加法取 IEEE。"""
    sq = fbits(f32(sf.mul(vx, vx)) + f32(sf.mul(vy, vy)))
    k = sf.mul(cap, sf.rcp(soft_sqrt_bits(sf, sq)))
    return sq, k, sf.mul(vx, k), sf.mul(vy, k)


def scan_idioms(p):
    """七：两条换算位形的字节级全库扫描 + 换算体转录。"""
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 七、世界域↔provider 域两条换算位形：字节级全库扫描")
    W("######################################################################")
    tb = img.data[img.traw:img.traw + img.tn]

    def dis(off, n):
        out, pos = [], off
        for _ in range(n):
            g = img.decode(img.off2va(pos), 16)
            if g is None:
                break
            out.append((g.mnemonic, g.op_str, g.size))
            pos += g.size
        return out

    def report(title, starts, check):
        per, unk = {}, 0
        for off in starts:
            ent = p.entry_of(off, check)
            if ent is None:
                unk += 1
            per.setdefault(ent, []).append(img.off2va(off))
        W("\n==== %s ====" % title)
        W("-- 命中 %d 处；函数 %d 个；未定界站点 %d 处 --" % (len(starts), len(per) - (None in per), unk))
        for ent in sorted(per, key=lambda e: (e is None, e or 0)):
            W("  fn=%s  ×%d  站=%s" % ("0x%08x" % ent if ent is not None else "未定界", len(per[ent]),
                                     " ".join("0x%08x" % v for v in sorted(per[ent]))))
        return per

    w2p = []
    i = tb.find(bytes.fromhex("00 00 00 fd"))
    while i >= 0:
        if i >= 2 and tb[i - 2] == 0x8D and ((tb[i - 1] >> 6) == 2) and (tb[i - 1] & 7) != 4:
            ins = dis(img.traw + i - 2, 6)
            if len(ins) >= 6 and ins[1][0] in ("xor", "and") and ins[2][0] == "add" and "0xfd800000" in ins[2][1] \
                    and ins[3][0] == "sar" and ins[3][1].endswith("0x1f") and ins[4][0] == "not" \
                    and ins[5][0] in ("and", "or"):
                w2p.append(img.traw + i - 2)
        i = tb.find(bytes.fromhex("00 00 00 fd"), i + 1)
    per1 = report("W2P（世界→provider）：lea rC,[rX-0x3000000]; xor/and rC,rX; add rX,0xfd800000; sar rC,0x1f; not rC; and rC,rX",
                  w2p, lambda g: g.mnemonic == "lea" and "- 0x3000000" in g.op_str)
    p2w = []
    i = tb.find(bytes.fromhex("00 00 80 7f"))
    while i >= 0:
        if i >= 2 and tb[i - 2] == 0x81 and (tb[i - 1] & 0xF8) == 0xE0:
            ins = dis(img.traw + i - 2, 5)
            if len(ins) >= 5 and ins[0][0] == "and" and ins[1][0] == "neg" and ins[2][0] == "sbb" \
                    and ins[3][0] == "and" and "0x2800000" in ins[3][1] and ins[4][0] == "add":
                p2w.append(img.traw + i - 2)
        i = tb.find(bytes.fromhex("00 00 80 7f"), i + 1)
    per2 = report("P2W（provider→世界）：and rC,0x7f800000; neg rC; sbb rC,rC; and rC,0x2800000; add rC,rY",
                  p2w, lambda g: g.mnemonic == "and" and "0x7f800000" in g.op_str)

    def has(per, site):
        return any(site in v for v in per.values())
    p.chk(has(per1, 0x6F773C4A) and has(per1, 0x6F03D4F1) and has(per1, 0x6F03F052), "e W2P 扫描含已知锚站")
    p.chk(has(per2, 0x6F77390D) and has(per2, 0x6F03D4A4), "e P2W 扫描含已知锚站")
    W("\n---- 换算体转录 ----")
    p.dump(0x6F02F150, title="地图域钳制 FUN_6f02f150（世界坐标→矩形内，上界减余量 cell）")
    p.dump(0x6F773630, title="关系子对象：世界点→provider 点（减下界、÷2^5）")
    p.dump(0x6F773860, title="关系子对象：provider 点→世界点（×32 加下界）")
    p.dump(0x6F02F470, title="Agile 域点查询体（世界点→provider 点后查管理器格）")
    p.dump(0x6F03D790, title="GetUnitX/Y 核心：provider 现位→世界（×32 加下界）")
    p.dump(0x6F03EBF0, title="provider 参数化现位读（基点+速度·v）")
    p.dump(0x6F03F020, title="设置位置核心：世界→provider 增量→FUN_6f10bf00")
    p.dump(0x6F03E260, title="另一消费体（世界点→provider 点比较）")
    p.dump(0x6F1E66B0, title="native GetUnitX")
    p.dump(0x6F1E66F0, title="native GetUnitY")
    p.dump(0x6F03B720, title="位置读壳（清零→FUN_6f03d790）")
    p.dump(0x6F1F7C70, title="native SetUnitX（读现位→改 x→FUN_6f03b630）")
    p.dump(0x6F03B630, title="位置写壳（flag=1→FUN_6f03f020）")
    p.dump(0x6F03D5C0, title="朝向设置（provider vt+0x4c；flag→vt+0x58）")
    p.dump(0x6F10C720, title="CPoPos vt+0x4c：朝向规范化到 [0,2π) 写 [prov+0x8c]")
    p.dump(0x6F11D8C0, title="CPoPosCl vt+0x4c")


def section_attach(p):
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 八、装配期挂接的引擎读点")
    W("######################################################################")
    W("---- 8.1 单位创建核心 FUN_6f65a140（全尸在库=E-0250 主班 _dump/e0250-mov-a3/asm_0x6f65a140.txt；此处取关键窗）----")
    p.dump(0x6F65A140, lo=0x6F65A16E, hi=0x6F65A1DD, title="创建核心头（描述块缺省构造+类型填充调用）")
    p.dump(0x6F65A140, lo=0x6F65A2C2, hi=0x6F65A38D, title="描述块 {x,y,z,face} 落位")
    p.dump(0x6F65A140, lo=0x6F65A38D, hi=0x6F65A3C4,
           title="创建旗 0x10000/0x20000 → OR 进 +0x5c 的 bit30/bit25；vt+0x1ac 初始化调用(this,?,&描述块,…)")
    p.callers(0x6F630F20, "单位工厂入口（CreateUnit native 所调）")
    p.dump(0x6F630F20, title="单位工厂入口")
    p.dump(0x6F638010, title="创建描述块缺省构造")
    W("---- 8.2 CUnit 初始化器 FUN_6f66c930（vt+0x1ac；全尸 1251 条，此处取关键窗）----")
    p.dump(0x6F66C930, lo=0x6F66C930, hi=0x6F66CA86, title="头段（+0x30=类型记录；+0x5c 旗；朝向；调用放置体 FUN_6f634ef0）")
    p.dump(0x6F66C930, lo=0x6F66CAA0, hi=0x6F66CAE0, title="+0x5c bit12/bit9 取自描述块 +0x19c")
    p.dump(0x6F66C930, lo=0x6F66CDA4, hi=0x6F66CF00,
           title="速度域与混合对（+0x228←描述块+0x88；+0x22c←类型表项；+0xe4←描述块+0x154）")
    p.dump(0x6F66C930, lo=0x6F66D83D, hi=0x6F66D863, title="+0x5c|=0x40000 支")
    p.dump(0x6F66C930, lo=0x6F66D90E, hi=0x6F66D98C, title="尾段（经 vt+0xb8 读回现位→unit+0x164 包装器重设）")
    W("-- 初始化器与创建核心全文内对 +0x5c 的全部写（不限于上面的窗）--")
    for fn, nm in ((0x6F66C930, "初始化器"), (0x6F65A140, "创建核心")):
        p.dumped.add(fn)
        rows = [g for g in p.fn_ins(fn) if any(op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp == 0x5C
                                             and op.access & capstone.CS_AC_WRITE for op in g.operands)]
        W("  %s 0x%08x：体共 %d 条，写 +0x5c 的 %d 条" % (nm, fn, len(p.fn_ins(fn)), len(rows)))
        for g in rows:
            W("    " + p.line(g).strip())
    p.dump(0x6F03EC80, title="解出包装器的 provider→FUN_6f11d1f0(provider,flag)→FUN_6f114f50([prov+0xa8])→置/清其 +0x88 bit23"
                             "（直接站六处：单位初始化器 &unit[+0x164]／弹道带四处／0x6f8a7ea0 &this[+0x44]）")
    for site in (0x6F66C98A, 0x6F6B2085, 0x6F6B280F, 0x6F6B59CA, 0x6F6B5A9A, 0x6F8A7ECF):
        p.around(site, before=5, after=0, title="call FUN_6f03ec80")
    W("---- 8.2b 单位 provider 的 +0xa8＝CLrPath（初始化即建；工厂键 'ap^l'；不经行为数组，计数 +0xb8 不动）----")
    for fn, title in ((0x6F11D1F0, "[prov+0xa8]==0 则经工厂臂 FUN_6f0fb3b0 把 CLrPath 指针直接写入 [prov+0xa8]；随后路径带初始化四调"),
                      (0x6F0FB3B0, "工厂臂（键 'ap^l'）：池宿主 FUN_6f112880→池取 FUN_6f0fd4b0→vt+0x0c(arg)"),
                      (0x6F0FD4B0, "CLrPath 池取体（分配标签 0x6fb7f004＝类型名字符串地址→构造器 FUN_6f111f10；类型键写 +0xc/+0x10）"),
                      (0x6F111F10, "CLrPath 构造器（vftable 0x6f961300）"),
                      (0x6F1152B0, "CLrPath：+0xa0←参数（调用处传 [prov+0x98]）"),
                      (0x6F115320, "CLrPath：+0xa4←参数（调用处传 0）"),
                      (0x6F1152D0, "CLrPath：起止记录←零元对；FUN_6f114e90(−1,1,0,1)"),
                      (0x6F114F50, "CLrPath：按 +0x88 旗位与尺寸字选表并清 bit25"),
                      (0x6F6355E0, "初始化器首调：单位↔驱动体绑定（类别键 0xd01a1）")):
        p.dump(fn, title=title)
    W("  类型键 0x%08x → %r" % (0x6C5E7061, struct.pack("<I", 0x6C5E7061)))
    p.vt_table(0x6F961300, 0x30, "CLrPath")
    for fn, nm in ((0x6F03EC80, "FUN_6f03ec80"), (0x6F11D1F0, "FUN_6f11d1f0"), (0x6F0FB3B0, "工厂臂 'ap^l'"),
                   (0x6F0FD4B0, "CLrPath 池取体"), (0x6F111F10, "CLrPath 构造器")):
        p.callers(fn, nm + " 调用站")
    W("---- 8.3 放置链：FUN_6f634ef0 → unit vt+0xd8 ----")
    p.dump(0x6F634EF0, lo=0x6F634EF0, hi=0x6F634F43, title="放置与朝向设置头段")
    p.dump(0x6F635DE0, title="CUnit vt+0xd8 放置体")
    p.dump(0x6F661D60, title="CUnit vt+0xdc 邻位搜索（p5==−1 时按格哈希取种子）")
    p.dump(0x6F633EC0, title="邻位搜索核（vt+0xdc 所调）")
    W("---- 8.4 CUnit 构造器 FUN_6f643580（关键字段写）----")
    ins = p.fn_ins(0x6F643580)
    p.dumped.add(0x6F643580)
    W("函数体 0x6f643580（%d 条；只列关键字段写与 vftable 写）" % len(ins))
    keys = {0x5C, 0x68, 0x70, 0x78, 0x7C, 0xE4, 0x164, 0x19C, 0x1A0, 0x1DC, 0x1E0, 0x1FC, 0x228, 0x22C}
    for g in ins:
        hit = any(op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp in keys
                  and op.access & capstone.CS_AC_WRITE for op in g.operands)
        if hit or "vftable" in p.line(g):
            W(p.line(g))
    W("---- 8.5 订单门「掩码对」实为句柄对：门体、解析体、同型站、析构释放、读档整对、存档两字 ----")
    p.dump(0x6F680620, lo=0x6F680620, hi=0x6F68063E, title="点单推入体门段")
    p.dump(0x6F044150, title="句柄对解析体（ECX=&{lo,hi}→对象→门[+0x20]==0→[+0x54]）")
    p.dump(0x6F6689A0, title="第三对（unit+0x38/+0x3c）同型门")
    p.band(0x6F654768, 0x6F654780, start=0x6F654768, tag="同型站")
    p.band(0x6F660ADD, 0x6F660AF6, start=0x6F660ADD, tag="同型站")
    p.band(0x6F65503D, 0x6F655064, start=0x6F65503D, tag="析构释放窗")
    p.dump(0x6F66F310, lo=0x6F66F52D, hi=0x6F66F580, title="读档 vt+0x3c：整对 movq 读入")
    p.dump(0x6F678D60, lo=0x6F678EC5, hi=0x6F678EEC, title="存档侧：push 两字")
    W("-- 单位带 [0x6f5d0000,0x6f700000) 内对 +0x1dc/+0x1e0 的全部访问（读+写；整带单次线性扫描，解码中断在下一锚点重同步）--")
    acc, segs, resync, nanch = p.fieldscan_any(0x6F5D0000, 0x6F700000, {0x1DC, 0x1E0})
    for fn, va, mn, ops, rw in acc:
        W("  fn=0x%08x  0x%08x: %-6s %s   [%s]" % (fn, va, mn, ops, rw))
    W("-- %d 处（扫描段 %d，重同步 %d 次，带内锚点 %d 个）--" % (len(acc), segs, resync, nanch))
    W("-- 同法扫单位带内对 +0x5c 的写，按指令语义分其对 bit8（0x100）的作用；置位站全列（站所在函数经多锚点定界）--")
    acc5, segs5, resync5, nanch5 = p.fieldscan_any(0x6F5D0000, 0x6F700000, {0x5C})

    def effect8(g):
        """指令对 bit8 的作用：置位／清位／保持／整写=1／整写=0／未知（寄存器源等）。"""
        ops = g.operands
        imms = [op.imm & 0xFFFFFFFF for op in ops if op.type == X86_OP_IMM]
        if g.mnemonic == "or" and imms:
            return "置位" if imms[0] & 0x100 else "保持"
        if g.mnemonic == "and" and imms:
            return "清位" if not imms[0] & 0x100 else "保持"
        if g.mnemonic == "mov" and imms:
            return "整写=1" if imms[0] & 0x100 else "整写=0"
        if g.mnemonic == "bts":
            return "置位" if imms and imms[0] == 8 else "保持"
        if g.mnemonic == "btr":
            return "清位" if imms and imms[0] == 8 else "保持"
        return "未知"
    cls, sets = {}, []
    for fn, va, mn, ops, rw in acc5:
        if rw != "W":
            continue
        g = img.decode(va, 16)
        e = effect8(g)
        cls[e] = cls.get(e, 0) + 1
        if e in ("置位", "整写=1"):
            ent = p.entry_of(img.va2off(va), lambda i: i.mnemonic == mn)
            sets.append((e, va, ent, "%s %s" % (g.mnemonic, g.op_str)))
    W("  +0x5c 读 %d／写 %d（扫描段 %d，重同步 %d 次）；写站对 bit8 的作用计数：%s" % (
        len(acc5) - sum(cls.values()), sum(cls.values()), segs5, resync5,
        " ".join("%s×%d" % kv for kv in sorted(cls.items()))))
    for e, va, ent, txt in sorted(sets, key=lambda x: (x[0], x[1])):
        W("    %-5s 0x%08x  fn=%s  %s" % (e, va, "0x%08x" % ent if ent is not None else "未定界", txt))
    W("  （适用范围=单位带内一切对象的 +0x5c 字段，对象类型未核；其余地址带未扫）")
    W("-- bit8 置位四站所在体（死亡域旁证：置位后紧跟 [[this]->vt+0xa0](this,0)，并对 &this[+0x164] 包装器操作）--")
    for fn, title in ((0x6F67B190, "置位站一（整体 5 条）"), (0x6F67EDD0, "置位站二（整体 29 条）")):
        p.dump(fn, title=title)
        p.callers(fn, "置位站所在体调用站")
    p.dump(0x6F652940, lo=0x6F652940, hi=0x6F652960, title="置位站三窗")
    p.dump(0x6F65C480, lo=0x6F65C4B2, hi=0x6F65C4D0, title="置位站四窗")
    for fn in (0x6F652940, 0x6F65C480):
        p.callers(fn, "置位站所在体调用站")
    W("---- 8.6 速度读出链 ----")
    p.dump(0x6F66B120, title="CUnit vt+0x118：混合双域读出器")
    p.dump(0x6F667710, title="类型表项 getter（命中→entry[+0x210]；miss→零元）")
    p.dump(0x6F667780, title="类型表项 getter（命中→entry[+0x214]；miss→零元）")
    p.dump(0x6F650050, title="CUnit vt+0xe4（0x6f650050）：给定点的高程读出（含地形基面高支），不是速度 getter")
    p.dump(0x6F65AEA0, lo=0x6F65AEA0, hi=0x6F65AF42, title="描述块类型填充头（表 0x6fbec48c/掩码 0x6fbec494 查类型表项）")
    p.dump(0x6F65AEA0, lo=0x6F65AFB4, hi=0x6F65B011, title="描述块 +0x88←FUN_6f667710；+0x154←FUN_6f64da20；+0x6c←FUN_6f65b3c0")
    p.dump(0x6F65AEA0, lo=0x6F65AF9F, hi=0x6F65AFC7, title="描述块 +0x88 第二次写（FUN_6f65a770(type,player)）")
    p.dump(0x6F64DA20, title="描述块 +0x154 的 getter")
    W("---- 8.7 运动组件惰性创建链（provider=CPoPosCl；行为数组 +0xa8）----")
    p.dump(0x6F773930, title="包装器方法：取/惰建首个行为（CBhPoProjectile）并挂到 provider 槽 0")
    p.dump(0x6F0FB380, title="行为创建壳（池取→构造→vt+0x0c(arg)）")
    p.dump(0x6F11F7C0, title="行为池宿主 getter（管理器+0x858）")
    p.dump(0x6F0FD450, title="行为池取体（分配标签 0x6fb7ecb4＝类型名字符串地址→构造器 FUN_6f0fbc40）")
    p.dump(0x6F11EFA0, title="provider 挂行为：[prov+0xa8][slot]=行为；行为+0x24/+0x28←prov+0x14/+0x18")
    p.dump(0x6F11EE80, title="行为指针数组增长")
    p.dump(0x6F0FB5F0, title="provider 创建壳（池取→构造→vt+0x0c(arg)）")
    p.dump(0x6F0FDA10, title="provider 池取体（分配标签 0x6fb7ecd8＝类型名字符串地址→构造器 FUN_6f0fc190＝CPoPosCl；类型键对写 +0xc/+0x10）")
    W("---- 8.7b 两种 provider：属性工厂键对 → 创建壳 → 池取 → 构造器（RTTI）----")
    W("  分派臂（见本节末「工厂分派键」表）：键对 0x%08x/0x%08x → FUN_6f0fb5c0；键对 0x%08x/0x%08x → FUN_6f0fb5f0" % (
        0x5E70726F, 0x60706268, 0x5E70726F, 0x60706375))
    for fn, title in ((0x6F0FB5C0, "创建壳（'hbp`'）：池宿主 FUN_6f11ea90→池取 FUN_6f0fd970→vt+0x0c(arg)"),
                      (0x6F11EA90, "池宿主 getter（[0x6fbc5fb0]+0x818）"),
                      (0x6F0FD970, "池取体（分配标签 0x6fb7ec70＝类型名字符串地址→构造器 FUN_6f0fc0b0＝CPoPosBh）")):
        p.dump(fn, title=title)
        p.callers(fn, "0x%08x 调用站" % fn)
    for vt, nm in ((0x6F9609D4, "CPoPosBh"), (0x6F96095C, "CPoPosCl"), (0x6F9607A8, "CPoPos")):
        W("  vftable 0x%08x《%s》RTTI=%s" % (vt, nm, rtti(img, vt)))
    W("池分配标签（传给分配器的类型名字符串地址；C 串直读）：%s" % "；".join(
        "0x%08x=%r" % (lb, cstr(img, lb)) for lb in (0x6FB7EC70, 0x6FB7ECB4, 0x6FB7ECD8, 0x6FB7F004)))
    p.dump(0x6F0FC040, title="CPoPos 构造器（+0x88←FLT_MAX）")
    p.dump(0x6F0FC190, title="CPoPosCl 构造器（行为数组头 +0x9c..；+0xa8=0；+0xb8=零元）")
    p.dump(0x6F0FC0B0, title="CPoPosBh 构造器（对照）")
    p.dump(0x6F0FC330, title="CPrBehavior 基构造器（E-0250 增补四事实V 在库；复录供对照 comp+0x24/+0x28 初值）")
    W("-- 工厂分派键（两体只列键比较行与其后的分派 call）--")
    pending_cmp = []
    for fn, nm in ((0x6F102450, "属性工厂"), (0x6F102000, "行为工厂")):
        W("  %s FUN_0x%08x 的分派臂：" % (nm, fn))
        for g in p.fn_ins(fn):
            if g.mnemonic == "cmp" and ", 0x" in g.op_str:
                v = int(g.op_str.split(", 0x")[1], 16)
                if 0x3E000000 <= v <= 0x7F000000:
                    pending_cmp.append(v)
                    W("    " + p.line(g).strip() + "   ; 键=%r" % struct.pack("<I", v))
            elif g.mnemonic == "call" and pending_cmp and img.call_target(g).startswith("0x"):
                W("      " + p.line(g).strip() + "   ; ← 键对 %s" % "/".join("%08x" % x for x in pending_cmp))
                pending_cmp = []
            elif g.mnemonic == "call":
                pending_cmp = []
    p.dumped.update((0x6F102450, 0x6F102000))
    W("---- 8.8 CUnit vtable 0x6fa4a704 关键槽 ----")
    for off in (0x03C, 0x0B8, 0x0BC, 0x0C0, 0x0C8, 0x0D8, 0x0DC, 0x0E0, 0x0E4, 0x0E8, 0x118, 0x16C, 0x1AC):
        W("  vt+0x%03x = 0x%08x" % (off, img.words(0x6FA4A704 + off, 1)[0]))
    W("  RTTI=%s" % rtti(img, 0x6FA4A704))
    for vt, nm in ((0x6F96095C, "CPoPosCl"), (0x6F9607A8, "CPoPos"), (0x6F960AF8, "CBhPoProjectile")):
        W("  %s vftable 0x%08x：RTTI=%s；槽 %s" % (
            nm, vt, rtti(img, vt), " ".join("+0x%02x=0x%08x" % (o, img.words(vt + o, 1)[0])
                                          for o in range(0, 0x4C if nm == "CBhPoProjectile" else 0x5C, 4))))
    for t, nm in ((0x6F0FC040, "CPoPos 构造器"), (0x6F0FC190, "CPoPosCl 构造器"), (0x6F0FC0B0, "CPoPosBh 构造器")):
        p.callers(t, nm + "调用站")


def section_pending(p):
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 九、沿留逐项")
    W("######################################################################")
    W("---- 9.1 ce30 超限缩放支 ----")
    p.dump(0x6F054380, title="模长倒数：*dst = rcp(sqrt(*src))")
    p.dump(0x6F10C3C0, title="按上限缩放：v = v·(cap·rcp(|v|))")
    p.callers(0x6F054380, "模长倒数调用站")
    p.callers(0x6F10C3C0, "缩放体调用站")
    W("---- 9.2 'e~jp' 后续请求条目的到期消费链 ----")
    p.dump(0x6F1203A0, title="惰建后续请求（[comp+0x20]==0→FUN_6f11df40(comp,&零元,0x706a7e65)）")
    p.dump(0x6F11DF40, title="后续请求入队（与定时入队同队同堆，仅存槽 +0x20）")
    p.dump(0x6F11DFC0, title="定时入队（存槽 +0x1c；对照）")
    p.same(0x6F11DFC0, [0x6F11DF40])
    p.dump(0x6F11E410, title="入队核（entry+0x18=comp；entry+0x1c=*argC）")
    p.dump(0x6F037140, title="类型 #1 队列派发（obj=[entry+0x18]→vt+0x48(&entry)）")
    p.dump(0x6F120440, title="CBhPoProjectile vt+0x48 目标体（注意 call FUN_6f11e040 时 ECX 仍=this）")
    p.dump(0x6F11E040, title="摘 this+0x20 槽条目（抑制位|=0x10000）")
    p.dump(0x6F1204B0, title="监听者通知（记录={this+0xc,this+0x10,EDX,prov,0,0,−1,−1}→[[prov+0x30]->vt+0x20]）")
    p.dump(0x6F03A3B0, title="代理事件码过滤体（vt+0x20）：记录+8∈码集→[[this+0x54]->vt+0x18](code,&记录)")
    W("  事件码 0x706a7e65 的 dword 出现点：")
    for s, o in img.find_dwords(0x706A7E65):
        W("    %-8s va=0x%08x" % (s[0], img.off2va(o)))
    p.dump(0x6F038EB0, lo=0x6F038EB0, hi=0x6F038FF0, title="事件码分发器头段（slot6；含 0x706a7e65 比较）")
    W("---- 9.3 复位站 FUN_6f11da90 的四个调用站（各取 call 前 22 条 + 函数头 14 条）----")
    for name, entry, site in (("FUN_6f03d3e0", 0x6F03D3E0, 0x6F03D584), ("FUN_6f03e790", 0x6F03E790, 0x6F03E96F),
                              ("FUN_6f03f870", 0x6F03F870, 0x6F03F8A6), ("FUN_6f119c30", 0x6F119C30, 0x6F119C8A)):
        p.dumped.add(entry)
        ins = [g for g in p.fn_ins(entry) if g.address <= site]
        W("\n  %s：call 0x6f11da90 @0x%08x，前 22 条：" % (name, site))
        for g in ins[-22:]:
            W("    " + p.line(g).strip())
        W("    %s 头 14 条：" % name)
        for g in p.fn_ins(entry)[:14]:
            W("    " + p.line(g).strip())
    p.callers(0x6F11DA90, "复位站调用站")
    p.dump(0x6F11DA90, lo=0x6F11DA90, hi=0x6F11DB45, title="复位站本体头段（this=provider）")
    W("---- 9.4 类型 #1 队列体与类型 #2 对应体的归一化比对 ----")
    p.same(0x6F0321E0, [0x6F0320D0])
    p.same(0x6F035010, [0x6F034FD0])
    p.same(0x6F0351A0, [0x6F035150])
    p.same(0x6F035BA0, [0x6F035B40])
    p.same(0x6F036530, [0x6F0364C0])
    W("---- 9.5 枚举查询 FUN_6f661060：跳表 32 臂 ----")
    p.dump(0x6F661060, title="枚举查询头段（查询记录初值；变参循环至间接 jmp）")
    W("跳转表 [0x6f661bf0, 0x6f661c70) 共 32 项（变参值 ≤0x1f 即查表）：")
    tbl = img.words(0x6F661BF0, 32)
    for i, t in enumerate(tbl):
        W("  选择子 0x%02x → 0x%08x" % (i, t))
    p.band(0x6F661173, 0x6F661BF0, start=0x6F661173, tag="FUN_6f661060 尾段（跳表臂与枚举主循环；起于间接 jmp 0x6f66116c 之后）")
    W("---- 9.6 弹道更新体 FUN_6f6afb60（CMissileBounce vt+0xb4）的 callee 表与各 callee 体（各至多 220 条）----")
    calls = [(g.address, img.call_target(g)) for g in p.fn_ins(0x6F6AFB60) if g.mnemonic == "call"]
    for a, t in calls:
        W("  0x%08x  call %s" % (a, t))
    tg = sorted(set(t for _, t in calls if t.startswith("0x")))
    W("-- 共 %d 处 call；直接目标：%s --" % (len(calls), " ".join(tg)))
    p.dump(0x6F6AFB60, lo=0x6F6AFB60, hi=0x6F6AFC10, title="弹道更新体头段")
    for t in tg:
        p.dump(int(t, 16), maxlines=220, title="弹道更新体的直接 callee")
    p.dump(0x6F6B8B20, title="驱动体↔单位绑定（FUN_6f6356a0(unit,mover,1)；+0xa0/+0xa4←单位句柄对）")
    p.dump(0x6F6B57D0, lo=0x6F6B57D0, hi=0x6F6B5830, title="vt+0xc0 发射槽头段")
    W("---- 9.7 vtable 归属扫描（函数指针→所在 vtable 与类名）----")
    rd = [s for s in img.secs if not (s[5] & 0x20000000)]
    for t in (0x6F6AFB60, 0x6F6B2480, 0x6F6B57D0, 0x6F6AF9F0, 0x6F6AFCB0, 0x6F6B4DE0, 0x6F6B8B20, 0x6F6B2C70,
              0x6F0FB380, 0x6F0FD450, 0x6F11EFA0, 0x6F11D8C0, 0x6F10C720, 0x6F120440, 0x6F0FBC40, 0x6F0FC040,
              0x6F0FC190, 0x6F0FC0B0, 0x6F635DE0, 0x6F661D60, 0x6F66C930, 0x6F66B120, 0x6F650050):
        seen = set()
        for s, o in img.find_dwords(t, rd):
            st = o
            while st - 4 >= s[3] and img.in_text(img.words(img.off2va(st - 4), 1)[0]):
                st -= 4
            nm = rtti(img, img.off2va(st))
            if nm:
                seen.add((img.off2va(st), o - st, nm))
        for vtv, off, nm in sorted(seen):
            W("  0x%08x ∈ vtable 0x%08x 槽 +0x%03x  %s" % (t, vtv, off, nm))
    W("---- 9.8 类构造器/分配体的调用站与池类记录 ----")
    for va, nm in ((0x6F0FBC40, "CBhPoProjectile 构造器"), (0x6F51C5C0, "CMissileBounce 构造器"),
                   (0x6F6B3BD0, "池分配体甲"), (0x6F6B4320, "池分配体乙"), (0x6F6B2C70, "装载 setup 甲"),
                   (0x6F6B6700, "再施加体"), (0x6F6AF9F0, "CArtillery 族 +0xb4"), (0x6F0FB5F0, "provider 创建壳"),
                   (0x6F6AFB60, "CMissileBounce +0xb4 更新体"), (0x6F6B2480, "CMissileBounce +0xbc")):
        p.callers(va, nm)
    p.dump(0x6F51C5C0, lo=0x6F51C5C0, hi=0x6F51C602, title="CMissileBounce 构造器头（调基构造→写 vftable）")
    p.dump(0x6F6B3BD0, title="池分配体甲")
    W("池类记录（.rdata 0x6fa50658 起，每记录 16 字：{a,b,TD,c}）：")
    for va in range(0x6FA50658, 0x6FA506B0, 16):
        ws = img.words(va, 4)
        W("  0x%08x: %s   TD 0x%08x=%r" % (va, " ".join("%08x" % x for x in ws), ws[2], td_name(img, ws[2])))
    W("池标签 TD 名：CMissileBounce 0x6fb9c358=%r；CBhPoProjectile 0x6fb7ecac=%r；CPoPosCl 0x6fb7ecd0=%r" % (
        td_name(img, 0x6FB9C358), td_name(img, 0x6FB7ECAC), td_name(img, 0x6FB7ECD0)))


def section_attach2(p):
    """八·续：位置包装器族、速度读出链、请求类 vtable。"""
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 八（续）、装配期挂接的引擎读点：位置包装器族／速度读出链／请求类")
    W("######################################################################")
    W("---- 8.9 位置包装器族：vtable 槽、.text 写站（内嵌偏移与所在构造器）、共享槽体 ----")
    for vt, n, nm in ((0x6F98B2EC, 0x20, "Position"), (0x6F995710, 0x24, "SmartPosition"),
                      (0x6F995738, 0x1C, "ProjectilePosition")):
        p.vt_table(vt, n, nm)
        p.imm_sites(vt, "vftable 0x%08x《%s》.text 写站" % (vt, nm), before=3)
    W("类型键（模型解出的小端字节串；工厂分派与包装器描述记录用）：")
    for k in (0x5E70726F, 0x60706375, 0x60706268, 0x3E202062, 0x3E70726A, 0x706A7E65):
        W("  0x%08x → %r" % (k, struct.pack("<I", k)))
    for fn, title in ((0x6F668DA0, "CUnit vt+0xb8：返回 &unit[+0x164]（内嵌 SmartPosition 包装器）"),
                      (0x6F031FB0, "vt+0x00（三族共享）"), (0x6F043E10, "vt+0x08（三族共享）"),
                      (0x6F043D80, "vt+0x0c（Position／SmartPosition）"), (0x6F043E40, "vt+0x10（三族共享）"),
                      (0x6F043E60, "vt+0x14（三族共享）"),
                      (0x6F03F380, "Position vt+0x18"), (0x6F03D880, "Position vt+0x1c"),
                      (0x6F03F3E0, "SmartPosition vt+0x18"), (0x6F03D8A0, "SmartPosition vt+0x1c"),
                      (0x6F03C210, "SmartPosition vt+0x20"),
                      (0x6F773A40, "ProjectilePosition vt+0x18"),
                      (0x6F773B90, "ProjectilePosition 非虚：取行为（句柄解→+0xb8 门→+0xa8）")):
        p.dump(fn, title=title)
    W("---- 8.10 速度读出链：native 取当前移动速度 → [unit+0x1ec] 子对象 ----")
    for fn, title in ((0x6F1E62E0, "native 甲（单位→门→FUN_6f667be0；否则取 cell 0x6fbb81d4）"),
                      (0x6F667BE0, "CUnit：ecx=[unit+0x1ec]；空→零元；否则 FUN_6f5df170(子对象,&out)"),
                      (0x6F5DF170, "子对象：[this+0x7c]!=0→零元；否则 FUN_6f5df1e0"),
                      (0x6F5DF1E0, "子对象速度计算（基值 +0x70／增量 +0x78／类型表项限幅／旗位）"),
                      (0x6F667BC0, "[unit+0x1f0] 子对象的取值壳（native 乙所加项）"),
                      (0x6F1E6040, "native 乙（类型记录 FUN_6f64d5f0＋条件加 [unit+0x1f0] 项）")):
        p.dump(fn, title=title)
    W("速度链读到的 cell：")
    for cell in (0x6FBB81D4, 0x6FBEC450, 0x6FBEC454, 0x6FBEC458, 0x6FBEC45C, 0x6FBEC460, 0x6FBEC464,
                 0x6FBEC468, 0x6FBEC46C, 0x6FBEB5CC, 0x6FBEB5C8):
        o = img.va2off(cell)
        W("  0x%08x：%s" % (cell, "0x%08x（%r）" % (img.words(cell, 1)[0], f32(img.words(cell, 1)[0])) if o is not None
                         else "位于 raw 数据之后（加载清零区；静态值=0，运行期值由写站给）"))
    for fn, nm in ((0x6F1E62E0, "速度 native 甲"), (0x6F667BE0, "CUnit 速度壳"), (0x6F5DF170, "子对象速度壳"),
                   (0x6F5DF1E0, "子对象速度计算"), (0x6F1E6040, "速度 native 乙")):
        p.callers(fn, nm + "调用站")
    W("---- 8.11 请求类 vtable：CMoveReq／MovementRequest／MovementGroup ----")
    for vt, n, nm in ((0x6F970788, 0x18, "CMoveReq"), (0x6F96FDA4, 0x18, "MovementRequest"), (0x6FA5CEA8, 0xC, "MovementGroup")):
        p.vt_table(vt, n, nm)
        p.imm_sites(vt, "vftable 0x%08x《%s》.text 写站" % (vt, nm), before=2)
    for fn, title in ((0x6F200970, "CMoveReq 构造器（+4=引用计数 0；+8/+0xc=句柄对 −1/−1）"),
                      (0x6F22BF30, "CMoveReq vt+0x0c：全局 [0x6fbe4238]+0x3e0 非零才尾跳 FUN_6f7737f0（→路径带）"),
                      (0x6F201F10, "MovementRequest 构造器（+4=0；+8/+0xc=−1/−1）"),
                      (0x6F773150, "MovementRequest 析构器（句柄对在→vt+0x08；复位 vftable=TRefCnt）"),
                      (0x6F773120, "MovementGroup 析构器（vt+0x04 所调）"),
                      (0x6F6356A0, "单位↔驱动体绑定（类别键 0xd01a4；62 处调用站，见下）")):
        p.dump(fn, title=title)
    W("cell 0x6fbe4238：%s" % ("0x%08x" % img.words(0x6FBE4238, 1)[0] if img.va2off(0x6FBE4238) is not None
                             else "位于 raw 数据之后（加载清零区；运行期由写站给）"))
    r = p.callers(0x6F6356A0, "绑定体调用站")
    W("  其中落在弹道带/胶水带/单位带初始化器的：%s" % " ".join(
        "0x%08x@0x%08x" % (s, e) for s, e in r["call"]
        if e in (0x6F66C930, 0x6F6B8B20, 0x6F5DE780) or 0x6F6B0000 <= e < 0x6F6C0000 or 0x6F770000 <= e < 0x6F780000))


def vt0c_invokers(p):
    """call [r+0xc]（disp8 形）站全表按带计数；其中 r 的来源链在此前 12 条内追溯到 mov r,[b+0x78]（经 mov r2,r／
    mov r2,[r] 中转）者逐站列出。"""
    img, W = p.img, p.w
    tb = img.data[img.traw:img.traw + img.tn]
    allc, hits, unk = {}, [], 0
    i = tb.find(bytes.fromhex("ff"))
    while i >= 0:
        if i + 3 <= len(tb) and 0x50 <= tb[i + 1] <= 0x57 and tb[i + 2] == 0x0C:
            g = img.decode(img.off2va(img.traw + i), 16)
            if g is not None and g.mnemonic == "call" and g.operands and g.operands[0].type == X86_OP_MEM \
                    and g.operands[0].mem.disp == 0xC and g.operands[0].mem.index == 0:
                e = p.entry_of(img.traw + i, lambda x: x.mnemonic == "call")
                b = band_of(e)
                allc[b] = allc.get(b, 0) + 1
                if e is None:
                    unk += 1
                else:
                    # 线性回溯：origin[reg]=「+0x78 取得指令地址」；mov r,[b+0x78] 置源；mov r2,r／mov r2,[r] 传递；其余写该寄存器者清源
                    origin = {}
                    for h in [x for x in p.fn_ins(e) if x.address < g.address][-12:]:
                        ops = h.operands
                        src = None
                        if h.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM \
                                and ops[1].mem.index == 0 and ops[1].mem.base != 0 and ops[1].mem.disp == 0x78 \
                                and h.reg_name(ops[1].mem.base) not in ("ebp", "esp"):
                            src = h.address
                        elif h.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_REG \
                                and ops[1].reg in origin:
                            src = origin[ops[1].reg]
                        elif h.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM \
                                and ops[1].mem.index == 0 and ops[1].mem.disp == 0 and ops[1].mem.base in origin:
                            src = origin[ops[1].mem.base]      # mov r2,[r]：取 vtable 指针，来源随 r
                        else:
                            _, wrs = h.regs_access()
                            for r in wrs:
                                origin.pop(r, None)
                            if h.mnemonic in ("call", "jmp"):
                                origin.clear()
                            continue
                        _, wrs = h.regs_access()
                        for r in wrs:
                            origin.pop(r, None)
                        origin[ops[0].reg] = src
                    reg = g.operands[0].mem.base
                    if reg in origin:
                        hits.append((g.address, e, origin[reg]))
        i = tb.find(bytes.fromhex("ff"), i + 1)
    return allc, hits, unk


def section_scope(p):
    """十一：施加核静态可达面（适用范围）。"""
    img, W = p.img, p.w
    W("\n\n######################################################################")
    W("# 十一、施加核静态可达面（适用范围）：步进核 FUN_6f11fba0／FUN_6f11fde0 的全部静态来路，与单位移动订单侧的对照")
    W("######################################################################")
    W("---- 11.1 施加核与上游体、步进合成体、装速体的直接站与函数指针字 ----")
    ap = {}
    for va, nm in ((0x6F11FBA0, "步进核甲（param_9==0 臂）"), (0x6F11FDE0, "步进核乙（param_9!=0 臂）"),
                   (0x6F773BF0, "投射包装器施加体（世界→钳制→provider 点）"), (0x6F6B6700, "再施加体（读弹道 +0x54/+0x8c）"),
                   (0x6F11FF20, "步进合成体"), (0x6F120320, "装速体"), (0x6F773B90, "取行为体")):
        ap[va] = p.callers_band(va, nm)
    W("---- 11.2 再施加体与投射包装器施加体全文 ----")
    p.dump(0x6F6B6700, title="再施加体 FUN_6f6b6700（this=弹道对象；this+0x78=内嵌 ProjectilePosition）")
    p.dump(0x6F773BF0, title="投射包装器施加体 FUN_6f773bf0（this=ProjectilePosition；钳制→世界点减 [Agile+0x6c/0x70]→步进核）")
    W("---- 11.3 再施加体的四个调用站（各取 call 前 26 条、后 2 条）----")
    for site in (0x6F6B2698, 0x6F6B2DBD, 0x6F6B2EE1, 0x6F6B5863):
        p.around(site, before=26, after=2, title="call FUN_6f6b6700")
    W("---- 11.4 行为 CBhPoProjectile 的创建路径 ----")
    for va, nm in ((0x6F0FBC40, "CBhPoProjectile 构造器"), (0x6F0FD450, "行为池取体"), (0x6F0FB380, "行为创建壳"),
                   (0x6F101380, "工厂臂构造壳"), (0x6F102000, "行为工厂"), (0x6F101280, "工厂前门"),
                   (0x6F108980, "流读描述记录循环（键对＋两浮点）→工厂前门"), (0x6F773930, "ProjectilePosition vt+0x0c（取/惰建行为）")):
        p.callers_band(va, nm, show=("路径带", "单位带", "胶水带", "弹道带", "包装器带"))
    for fn, title in ((0x6F101380, "工厂臂构造壳"), (0x6F101280, "工厂前门（[[0x6fbc5fb0]+0x10]() 探针为 0 才进工厂）"),
                      (0x6F108980, "流读描述记录循环"), (0x6F1A76F0, "工厂产物的初始化（&记录）")):
        p.dump(fn, title=title)
    p.imm_sites(0xD019C, "内部键 d019c 的非执行节出现点（静态描述记录是否存在）",
                only=[s for s in img.secs if not (s[5] & 0x20000000)])
    for k in (0x3E202062, 0x3E70726A):
        p.imm_sites(k, "CBhPoProjectile 描述键 0x%08x 的 .text 出现点" % k)
        p.imm_sites(k, "CBhPoProjectile 描述键 0x%08x 的非执行节出现点" % k,
                    only=[s for s in img.secs if not (s[5] & 0x20000000)])
    W("---- 11.5 ProjectilePosition vt+0x0c 的调用者：call [r+0xc] 站全表与「[b+0x78] 取得→call」惯用法 ----")
    allc, hits, unk = vt0c_invokers(p)
    W("call [r+0xc]（disp8 形）全库 %d 处，站所在函数按带：%s；未定界 %d 处" % (
        sum(allc.values()), " ".join("%s×%d" % kv for kv in sorted(allc.items(), key=lambda kv: (-kv[1], kv[0]))), unk))
    W("其中 r 的来源链在此前 12 条内追溯到 mov r,[b+0x78] 者：%d 处（站｜站所在函数｜取得指令）" % len(hits))
    inv = []
    for a, e, h in sorted(hits):
        g = img.decode(h, 16)
        W("  call 0x%08x  fn=0x%08x  取得 0x%08x  %s %s" % (a, e, h, g.mnemonic if g else "?", g.op_str if g else ""))
        if e not in inv:
            inv.append(e)
    for e in inv:
        p.around(next(a for a, ee, _ in sorted(hits) if ee == e), before=10, after=2, title="vt+0x0c 调用站")
        p.callers_band(e, "vt+0x0c 调用者 0x%08x 的调用方" % e)
    W("---- 11.6 单位移动订单侧：订单体→CMoveReq→MovementRequest vt+0x0c→路径带 ----")
    p.imm_sites(0x6F5DD3D0, "订单体 FUN_6f5dd3d0 的函数指针字", before=6)
    for fn, title in ((0x6F5DD230, "订单处理登记体（push 订单码／回调 FUN_6f5dd3d0；取 &unit[+0x164]）"),
                      (0x6F11C9F0, "取单位路径对象（[unit+0x9c/+0xa0] 句柄对→对象）"),
                      (0x6F7732D0, "CMoveReq 绑路径对象（FUN_6f03b250→FUN_6f11a570→+0x14/+0x18 存 +8/+0xc）"),
                      (0x6F773230, "CMoveReq：路径对象→FUN_6f115d70(对象,单位,0)"),
                      (0x6F773750, "CMoveReq：路径对象→FUN_6f119fa0(对象,单位,1)→vt+0x0c"),
                      (0x6F7737F0, "MovementRequest vt+0x0c：句柄对→对象→尾跳 FUN_6f118440"),
                      (0x6F7733B0, "MovementRequest vt+0x08：取消（对象 vt+0x10(0) 后复位句柄对）"),
                      (0x6F115D70, "路径带：登记单位（槽内 +0x1c/+0x20=单位句柄对；+0xac 数组=单位或 −1）"),
                      (0x6F119FA0, "路径带：改登记位（+0xac 数组）"),
                      (0x6F118440, "路径带：请求执行体（FUN_6f118740→vt+0x10；FUN_6f1163a0；12×FUN_6f118500）")):
        p.dump(fn, title=title)
    for va, nm in ((0x6F773630, "设目标（世界点→provider 点；CMoveReq 与投射行为共用）"), (0x6F11C9F0, "取单位路径对象"),
                   (0x6F5DD3D0, "订单体"), (0x6F118440, "请求执行体"), (0x6F200970, "CMoveReq 构造器"),
                   (0x6F115D70, "路径带登记单位"), (0x6F119FA0, "路径带改登记位")):
        p.callers_band(va, nm)
    W("---- 11.7 路径带出向直接调用直方图 ----")
    watch = set(APPLY) | {0x6F10BF00, 0x6F10BF30, 0x6F10CB20, 0x6F10D790, 0x6F10B6C0, 0x6F10C640, 0x6F10C690, 0x6F10C980,
                          0x6F11C9F0, 0x6F773630}
    prow, pcnt, psites = p.band_calls(PATH_LO, PATH_HI, "路径带出向调用", watch, ("弹道带0x6f6b", "胶水带0x6f773"))
    W("-- 对照：路径带调用的 0x6f77 页非胶水目标（CRT 辅助体，全文）--")
    for fn, title in ((0x6F771125, "栈 cookie 校验体（cmp ecx,[0x6fb6a774]；不符→0x6f771c63）"),
                      (0x6F771B16, "向量析构迭代体（自末向前逐元素调回调 [ebp+0x14]；SEH 包裹）")):
        p.dump(fn, title=title)
    W("路径带指向 0x6f77 页各目标的站：%s" % " ".join(
        "0x%08x×%d" % (t, sum(1 for _, _, x in prow if x == t)) for t in sorted({t for _, _, t in prow if 0x6F770000 <= t < 0x6F780000})))
    p.dump(0x6F115650, title="路径带内写 provider 位的体 FUN_6f115650（现位读→减位移→FUN_6f10bf00；读站同在此体）")
    p.callers_band(0x6F115650, "路径带写位体的调用方")
    W("---- 11.8 provider 原语与行为挂接体的调用方直方图 ----")
    for va, nm in ((0x6F10BF00, "provider 写位＋通知"), (0x6F10BF30, "provider 超限缩放支（ce30）"), (0x6F10CB20, "provider 原语 cb20"),
                   (0x6F10D790, "provider 现位读"), (0x6F11F9D0, "预步 f9d0"), (0x6F120130, "FUN_6f120130（调步进合成体）"),
                   (0x6F10B6C0, "provider 原语 b6c0"), (0x6F10C640, "provider 原语 c640"), (0x6F10C690, "provider 原语 c690（调 ce30）"),
                   (0x6F10C980, "provider 原语 c980（调 ce30）"), (0x6F10C720, "provider 朝向写 vt+0x4c"),
                   (0x6F11EFA0, "provider 挂行为（+0xa8 数组）"), (0x6F11EE80, "行为指针数组增长"),
                   (0x6F0FB5F0, "provider 创建壳"), (0x6F0FDA10, "provider 池取体")):
        p.callers_band(va, nm, show=("路径带", "单位带", "胶水带", "弹道带"))
    return {"ap": ap, "prow": prow, "pcnt": pcnt, "psites": psites}


def section_vectors(p, val):
    """十二：验收向量（位级模型算出）——软开方／按上限缩放／世界↔provider 位型。放在产物末尾，前文行号不受影响。"""
    import math
    import random
    img, W = p.img, p.w
    sf = C.Soft(img.words(C.RCP_TAB_VA, 1025))
    W("\n\n######################################################################")
    W("# 十二、验收向量（位级模型算出；写码窗对拍用）")
    W("######################################################################")
    W("---- 12.1 软开方族三体全文（FUN_6f054380 所调；0x6f054317 `or eax,ecx` 是奇次幂的 √2 校正项）----")
    for fn, title in ((0x6F054290, "软开方 FUN_6f054290（63 条）"),
                      (0x6F054340, "整数开方 FUN_6f054340（16 轮逐位恢复；floor(sqrt(x))）"),
                      (0x6F053FF0, "软倒数 FUN_6f053ff0（查表 0x6f952fc0）")):
        p.dump(fn, title=title)
    try:
        lib = (Path(__file__).resolve().parent.parent.parent / "evidence/parsers/_dump/e0250-c3/asm_6f054290.txt") \
            .read_text(encoding="utf-8", errors="replace").upper()
        lib_note = "库内 R34 转储 e0250-c3/asm_6f054290.txt 含 0x6f054317 `or eax,ecx` 行（与本产物一致）" \
            if "0X6F054317: OR EAX, ECX" in lib else "库内转储无 0x6f054317 的 `or eax,ecx` 行（与本产物不一致）"
    except OSError as ex:
        lib_note = "不可读（%s）" % ex.__class__.__name__
    W("库内转储对照：%s" % lib_note)
    W("---- 12.2 模型锚与采样误差（对照 IEEE 只作合理性上界；验收值以下列位型为准）----")
    for v in (0.0, -4.0, 1.0, 2.0, 4.0, 9.0, 25.0, 0.25, 190.0 ** 2, 2.0 ** -100, 2.0 ** 100):
        b = fbits(v)
        s = soft_sqrt_bits(sf, b)
        W("  sqrt(%r) = 0x%08x（%r）  IEEE %r" % (v, s, f32(s), math.sqrt(v) if v > 0 else 0.0))
    rnd = random.Random(20261127)
    mx, worst = 0.0, None
    for _ in range(200000):
        x = rnd.randrange(0x00800000, 0x7F000000)
        m, ie = f32(soft_sqrt_bits(sf, x)), math.sqrt(f32(x))
        r = abs(m - ie) / ie
        if r > mx:
            mx, worst = r, (x, m, ie)
    W("  规格数随机采样 200000 点（种子 20261127）：模型对 IEEE 最大相对误差 %.9g（最差点 0x%08x：模型 %r，IEEE %r）" % (
        mx, worst[0], worst[1], worst[2]))
    bad = 0
    for x in list(range(0, 70000)) + [rnd.randrange(0, 1 << 32) for _ in range(20000)] + [rnd.randrange(0, 1 << 31) for _ in range(20000)]:
        bad += isqrt32(x) != math.isqrt(x)
    W("  整数开方模型对 math.isqrt：11 万点不符 %d 处" % bad)
    W("---- 12.3 按上限缩放 FUN_6f10c3c0 向量（k=cap·rcp(软开方(vx²+vy²))；v'=v·k）----")
    W("  %-34s %-12s %-12s %-12s %-12s" % ("(vx,vy,cap)", "|v|²", "k", "v'x", "v'y"))
    vecs = []
    for a, b, c in ((3.0, 4.0, 2.5), (52.2, 0.0, 5.0), (190.0, 0.0, 100.0), (1.0, 1.0, 1.0), (0.1, -0.3, 0.05),
                    (7.0, -24.0, 6.0), (-190.0, 190.0, 150.0), (0.03, 0.04, 0.025)):
        sq, k, x2, y2 = scale_to_cap(sf, fbits(a), fbits(b), fbits(c))
        vecs.append((sq, k, x2, y2))
        W("  (%r,%r,cap=%r)%s 0x%08x  0x%08x  0x%08x  0x%08x   (%r,%r,%r,%r)" % (
            a, b, c, " " * max(0, 14 - len("(%r,%r,%r)" % (a, b, c))), sq, k, x2, y2, f32(sq), f32(k), f32(x2), f32(y2)))
    W("---- 12.4 世界↔provider 位型向量（W2P＝软减下界后 flush_div32；P2W＝flush_mul32 后软加下界）----")
    W("  W2P 六指令：c=(bits−0x03000000)^bits；a=bits−0x02800000；c 算术右移 31 取反后与 a —— 位型≥0x03000000（指数域≥6）保留并指数减 5，否则冲零。")
    W("  P2W 五指令：指数域非零则 bits+0x02800000，否则原样。下界取 Booty Bay 期望（十节）：x_lo=T(158)、y_lo=T(206)；角坐标常量 C=0x%08x" % val[CELL_C])
    wv = []
    cases = ((158, -8256.0), (158, 12000.0), (158, -12544.0), (158, -12544.0 + 0.5), (158, 12032.0), (158, 0.0),
             (206, 1568.0), (206, 5856.0), (206, 5888.0), (206, 0.0))
    for n, w in cases:
        lo_f = world_of(n, val[CELL_C])
        wf = struct.unpack("<f", struct.pack("<f", w))[0]
        sub = fbits(wf - lo_f)
        pb = flush_div32(sub)
        back = fbits(f32(flush_mul32(pb)) + lo_f)
        wv.append((fbits(wf), sub, pb, back))
        W("  下界 T(%d)=%r，w=%r：w−lo=0x%08x（%r） → provider 0x%08x（%r） → 回 0x%08x（%r）%s" % (
            n, lo_f, w, sub, f32(sub), pb, f32(pb), back, f32(back), "" if back == fbits(wf) else "  ←不往返"))
    for sub in (0x03000000, 0x02FFFFFF, 0x02800000, 0x02000000, 0x00800000, 0x00400000, 0x00000000, 0x80000000,
                0xC5860000, 0xC1C80000, 0x45860000):
        pb = flush_div32(sub)
        back = flush_mul32(pb)
        W("  边界：软减位型 0x%08x（%r） → W2P 0x%08x（%r） → P2W 0x%08x（%r）" % (sub, f32(sub), pb, f32(pb), back, f32(back)))
    W("  注：边界行的 P2W 只做 ×32，不加下界。")
    W("---- 12.5 地图装载流程 FUN_6f76e960 的文件串与调用站；地形表装载 FUN_6f733490 的调用站 ----")
    strhits = []
    for g in p.fn_ins(0x6F76E960):
        for op in g.operands:
            if op.type == X86_OP_IMM and 0x6F94E000 <= (op.imm & 0xFFFFFFFF) < 0x6FBFB000:
                o = img.va2off(op.imm & 0xFFFFFFFF)
                if o is None:
                    continue
                s = img.data[o:o + 40].split(b"\0", 1)[0]
                if 3 <= len(s) <= 40 and all(32 <= c < 127 for c in s):
                    strhits.append((g.address, op.imm & 0xFFFFFFFF, s.decode()))
    for a, v, s in strhits:
        W("  0x%08x: 立即数 0x%08x → 串 %r" % (a, v, s))
    for fn, nm in ((0x6F76E960, "地图装载流程"), (0x6F733490, "地形表装载"), (0x6F72EE70, "地形表装载的调用方")):
        p.callers(fn, nm + "调用站")
    return {"sq_max": mx, "isqrt_bad": bad, "scale": vecs, "w2p": wv, "strs": strhits}


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    img = C.Img(sys.argv[1])
    p = P(img)
    W = p.w
    W("probe_e0250g_agile v2（零桥 capstone %s；只读盘面文件；定界/函数范围/软浮点模型同 probe_e0250e_cells）" % capstone.__version__)
    W("Game.dll sha256 %s" % img.sha256)
    for name, va, vsize, raw, rsize, chars in img.secs:
        W("  %-8s va=0x%08x vsize=0x%06x raw=0x%08x rsize=0x%06x chars=0x%08x" % (name, va, vsize, raw, rsize, chars))
    fns, rows, unres = section_slot(p)
    section_identity(p)
    writes, out_gr = section_alias(p, fns)
    section_load(p)
    section_mapload(p)
    val = section_consts(p)
    scan_idioms(p)
    section_attach(p)
    section_pending(p)
    section_attach2(p)

    # ---- Booty Bay 期望（由在库锚值经本档公式推导；锚值非本产物所测）----
    W("\n\n######################################################################")
    W("# 十、Booty Bay 期望值（输入=在库锚值：宽 193 高 97、首角 X9=158/Y=206，E-0249/E-0268/E-0298）")
    W("######################################################################")
    if CELL_C in val and 0x6FBB8238 in val:
        def T(n):
            return world_of(n, val[CELL_C])
        x0, y0, x1, y1 = T(158), T(206), T(158 + 192), T(206 + 96)
        W("  地形表记录数=193×97=%d ⇒ 末记录=(行 96,列 192)；首记录=(0,0)" % (193 * 97))
        W("  [Agile+0x6c] x_min=T(158)=%r；[Agile+0x70] y_min=T(206)=%r" % (x0, y0))
        W("  [Agile+0x74] x_max=T(350)=%r；[Agile+0x78] y_max=T(302)=%r" % (x1, y1))
        mg = f32(val[0x6FBB8238])
        W("  地图域钳制（FUN_6f02f150）：x∈[%r, %r]，y∈[%r, %r]" % (x0, x1 - mg, y0, y1 - mg))
        W("  provider 域（÷2⁵、原点=左下角）：x∈[0, %r]、y∈[0, %r]（=(宽−1)×4、(高−1)×4，与 wpm 网格同数）" % (
            (x1 - x0) / 32.0, (y1 - y0) / 32.0))
        sx, sy = -8256.0, 1568.0
        W("  R35 e2e 起点 (%r,%r)：provider=(%r,%r)；%s" % (
            sx, sy, (sx - x0) / 32.0, (sy - y0) / 32.0,
            "在矩形内（钳制不改变）" if (x0 <= sx <= x1 - mg and y0 <= sy <= y1 - mg) else "在矩形外"))
    sc = section_scope(p)
    vec = section_vectors(p, val)

    # ---- 自检 ----
    W("\n\n######################################################################")
    W("# 自检")
    W("######################################################################")
    img._target = AG
    r = img.resolve(img.va2off(0x6F773C5F))   # resolve 的入参=操作数字段起点（disp32 在指令 0x6f773c5e 的 +1）
    ok_a = r is not None and r["start"] == 0x6F773C5E and r["entry"] == 0x6F773BF0 \
        and r["ins"].mnemonic == "mov" and r["ins"].op_str == "eax, dword ptr [0x6fbb82bc]"
    p.chk(ok_a, "a 已知读点 0x6f773c5e 定界")
    if r is not None:
        W("   指令=0x%08x %s %s；函数=0x%08x；投票锚点数 %d" % (
            r["start"], r["ins"].mnemonic, r["ins"].op_str, r["entry"], r["votes"]))
    tail_sites = img.find_dwords(INIT_HI, [img.text])
    img._target = INIT_HI
    ok_b = len(tail_sites) == 1 and img.words(INIT_LO, 1)[0] == 0
    for s, o in tail_sites:
        rr = img.resolve(o)
        W("   表尾 0x%08x 取用站：0x%08x fn=%s %s %s" % (
            INIT_HI, img.off2va(o), "0x%08x" % rr["entry"] if rr else "?",
            rr["ins"].mnemonic if rr else "", rr["ins"].op_str if rr else ""))
    p.chk(ok_b, "b _initterm 表尾 0x6f950a94 取用站唯一且表首项为 NULL")
    p.chk(len(unres) == 0 and len([x for x in rows if x[2] == "W"]) == 2, "c 指针槽出现点零未解析且写槽本体者恰两站")
    pins = ((0x6FA4A704, 0x1AC, 0x6F66C930), (0x6FA4A704, 0x0D8, 0x6F635DE0), (0x6FA4A704, 0x0DC, 0x6F661D60),
            (0x6FA4A704, 0x0E4, 0x6F650050), (0x6FA4A704, 0x118, 0x6F66B120), (0x6FA4A704, 0x03C, 0x6F66F310),
            (0x6F960AF8, 0x48, 0x6F120440), (0x6F960AF8, 0x0C, 0x6F11F730), (0x6F9EBE4C, 0xBC, 0x6F6B2480),
            (0x6F9EBE4C, 0xB4, 0x6F6AFB60), (0x6F9EBE4C, 0xC0, 0x6F6B57D0), (0x6F96095C, 0x4C, 0x6F11D8C0),
            (0x6F9607A8, 0x4C, 0x6F10C720))
    bad = [(hex(vt), hex(off), hex(exp), hex(img.words(vt + off, 1)[0])) for vt, off, exp in pins
           if img.words(vt + off, 1)[0] != exp]
    p.chk(not bad, "f vtable 槽钉值")
    if bad:
        W("   不符：%s" % bad)
    p.chk(rtti(img, 0x6F95221C) == ".?AUAGILE_DATA@@" and rtti(img, 0x6FA4A704) == ".?AVCUnit@@"
          and rtti(img, 0x6F96095C) == ".?AVCPoPosCl@NIpse@@" and rtti(img, 0x6F9EBE4C) == ".?AVCMissileBounce@@",
          "f RTTI 名钉值")
    r = p.callers(0x6F0FBC40, "CBhPoProjectile 构造器调用站（自检 g）")
    p.chk(len(r["call"]) == 2 and {e for _, e in r["call"]} == {0x6F0FD450, 0x6F101380}, "g 调用站（CBhPoProjectile 构造器）")
    r = p.callers(0x6F11DA90, "复位站调用站（自检 g）")
    p.chk(len(r["call"]) == 4 and {e for _, e in r["call"]} == {0x6F03D3E0, 0x6F03E790, 0x6F03F870, 0x6F119C30},
          "g 调用站（复位站）")
    r = p.callers(0x6F02F680, "地图装载体调用站（自检 g）")
    p.chk(len(r["call"]) == 1 and {e for _, e in r["call"]} == {0x6F76E960}, "g 调用站（地图装载体）")
    r = p.callers(0x6F02FCF0, "读档体调用站（自检 g）")
    p.chk(len(r["call"]) == 1 and {e for _, e in r["call"]} == {0x6F1C5BB0}, "g 调用站（读档体）")
    # 不手算位型：C 的模型值须与 .rdata 静态常量 0x6fa59554（地形管理器角界所减的 K）互为相反数
    p.chk(CELL_C in val and (val[CELL_C] >> 31) == 1 and (val[CELL_C] & 0x7FFFFFFF) == img.words(0x6FA59554, 1)[0],
          "b 下界常量 C＝−(0x6fa59554 常量)：符号位=1、绝对位型与 .rdata 常量逐位相等（模型算出）")
    # h：施加核四体的直接站数、站所在函数、函数指针字
    ap = sc["ap"]
    ents = {va: sorted({p.entry_of(img.va2off(s), p._is_call5) for s, _ in rows}) for va, (rows, _) in ap.items()}
    exp = {0x6F11FBA0: (2, {0x6F11FDE0, 0x6F773BF0}), 0x6F11FDE0: (1, {0x6F773BF0}), 0x6F773BF0: (1, {0x6F6B6700})}
    ok_h = all(len(ap[va][0]) == n and set(ents[va]) == who for va, (n, who) in exp.items())
    ok_h = ok_h and len(ap[0x6F6B6700][0]) == 4 and all(MSL_LO <= s < MSL_HI for s, _ in ap[0x6F6B6700][0])
    ok_h = ok_h and all(len(ap[va][1]) == 0 for va in APPLY)
    for va in APPLY:
        W("   0x%08x：直接站 %d（函数 %s）；函数指针字 %d" % (
            va, len(ap[va][0]), " ".join("0x%08x" % e if e is not None else "?" for e in ents[va]) or "无", len(ap[va][1])))
    p.chk(ok_h, "h 施加核四体直接站数/站所在函数/函数指针字为零")
    # i：路径带对施加核四体、弹道带、胶水带的直接站为零；指向 0x6f77 页者只有两个 CRT 辅助体
    bad_i = [t for _, _, t in sc["prow"] if t in APPLY or band_of(t) in ("弹道带0x6f6b", "胶水带0x6f773")]
    pg = sorted({t for _, _, t in sc["prow"] if 0x6F770000 <= t < 0x6F780000})
    W("   路径带直接站 %d 处；其中指向施加核四体/弹道带/胶水带的 %d 处；指向 0x6f77 页的目标 %s" % (
        len(sc["prow"]), len(bad_i), " ".join("0x%08x" % t for t in pg) or "无"))
    p.chk(len(sc["prow"]) > 900 and not bad_i, "i 路径带对施加核四体、弹道带、胶水带零直接站（扫描量下限 900 处）")
    p.chk(set(pg) == set(CRT_771), "i 路径带指向 0x6f77 页的目标恰为两个 CRT 辅助体（栈 cookie 校验／向量析构迭代）")
    # j：包装器/请求类 vtable 槽钉值与尾跳目标
    pins2 = ((0x6F995738, 0x0C, 0x6F773930), (0x6F995710, 0x0C, 0x6F043D80), (0x6F98B2EC, 0x0C, 0x6F043D80),
             (0x6FA4A704, 0x0B8, 0x6F668DA0), (0x6F96FDA4, 0x0C, 0x6F7737F0), (0x6F96FDA4, 0x08, 0x6F7733B0),
             (0x6FA5CEA8, 0x08, 0x6F7733A0))
    bad = [(hex(vt), hex(off), hex(x), hex(img.words(vt + off, 1)[0])) for vt, off, x in pins2 if img.words(vt + off, 1)[0] != x]
    p.chk(not bad, "j 包装器/请求类 vtable 槽钉值")
    if bad:
        W("   不符：%s" % bad)
    p.chk(rtti(img, 0x6F98B2EC) == ".?AVPosition@@" and rtti(img, 0x6F995710) == ".?AVSmartPosition@@"
          and rtti(img, 0x6F995738) == ".?AVProjectilePosition@@" and rtti(img, 0x6F96FDA4) == ".?AVMovementRequest@@"
          and rtti(img, 0x6FA5CEA8) == ".?AVMovementGroup@@" and rtti(img, 0x6F970788) == ".?AVCMoveReq@@",
          "j 包装器/请求类 RTTI 名钉值")
    g7737f0 = img.decode(0x6F7737FD, 16)
    p.chk(g7737f0 is not None and g7737f0.mnemonic == "jmp" and img.call_target(g7737f0) == "0x6f118440"
          and PATH_LO <= 0x6F118440 < PATH_HI, "j MovementRequest vt+0x0c 在 0x6f7737fd 尾跳路径带 FUN_6f118440")
    # k：取/惰建行为体 FUN_6f773930 的函数指针字恰一处且=ProjectilePosition vt+0x0c 槽
    ptr930 = img.find_dwords(0x6F773930)
    p.chk(len(ptr930) == 1 and ptr930[0][0][0] == ".rdata" and img.off2va(ptr930[0][1]) == 0x6F995738 + 0x0C,
          "k FUN_6f773930 函数指针字恰一处且=ProjectilePosition vt+0x0c 槽")
    for s, o in ptr930:
        W("   FUN_6f773930 指针字：%s:0x%08x" % (s[0], img.off2va(o)))
    # l：provider 挂行为体的直接站唯一且=取/惰建行为体；CMoveReq vt+0x0c 与 MovementRequest vt+0x0c 同一尾跳体
    r = p.callers(0x6F11EFA0, "provider 挂行为体调用站（自检 l）")
    p.chk(len(r["call"]) == 1 and r["call"][0][1] == 0x6F773930 and not r["jmp"]
          and not img.find_dwords(0x6F11EFA0), "l provider 挂行为体 FUN_6f11efa0 的直接站唯一且=FUN_6f773930（ProjectilePosition vt+0x0c）")
    g22 = img.decode(0x6F22BF40, 16)
    p.chk(img.words(0x6F970788 + 0x0C, 1)[0] == 0x6F22BF30 and g22 is not None and g22.mnemonic == "jne"
          and img.call_target(g22) == "0x6f7737f0", "l CMoveReq vt+0x0c=FUN_6f22bf30 且其门通过支尾跳 FUN_6f7737f0")
    # m：初始化器→FUN_6f03ec80→FUN_6f11d1f0→工厂臂 'ap^l'→池取→CLrPath 构造器 链上直接站钉值与 RTTI
    r = p.callers(0x6F03EC80, "FUN_6f03ec80 调用站（自检 m）")
    ok_m = len(r["call"]) == 6 and {e for _, e in r["call"]} == {
        0x6F66C930, 0x6F6B1EA0, 0x6F6B26C0, 0x6F6B5970, 0x6F6B5A40, 0x6F8A7EA0} and not r["jmp"] \
        and not img.find_dwords(0x6F03EC80)
    g = img.decode(0x6F66C97F, 16)
    ok_m = ok_m and g is not None and g.mnemonic == "lea" and g.op_str == "ecx, [ebx + 0x164]"
    r = p.callers(0x6F11D1F0, "FUN_6f11d1f0 调用站（自检 m）")
    ok_m = ok_m and len(r["call"]) == 1 and r["call"][0][1] == 0x6F03EC80 and not r["jmp"]
    r = p.callers(0x6F0FB3B0, "工厂臂 'ap^l' 调用站（自检 m）")
    ok_m = ok_m and len(r["call"]) == 3 and {e for _, e in r["call"]} == {0x6F102000, 0x6F115F90, 0x6F11D1F0}
    r = p.callers(0x6F0FD4B0, "CLrPath 池取体调用站（自检 m）")
    ok_m = ok_m and len(r["call"]) == 1 and r["call"][0][1] == 0x6F0FB3B0
    r = p.callers(0x6F111F10, "CLrPath 构造器调用站（自检 m）")
    ok_m = ok_m and len(r["call"]) == 2 and {e for _, e in r["call"]} == {0x6F0FD4B0, 0x6F1013D0}
    ins = p.fn_ins(0x6F111F10)
    ok_m = ok_m and any(g.mnemonic == "mov" and g.op_str == "dword ptr [esi], 0x6f961300" for g in ins) \
        and rtti(img, 0x6F961300) == ".?AVCLrPath@NIpse@@" \
        and any(g.mnemonic == "mov" and g.op_str == "dword ptr [eax + 0xc], 0x6c5e7061" for g in p.fn_ins(0x6F0FD4B0))
    p.chk(ok_m, "m 初始化器→FUN_6f03ec80→FUN_6f11d1f0→工厂臂 'ap^l'→池取→CLrPath 构造器（vftable RTTI）链上直接站钉值")
    # n：两种 provider 的创建链（'hbp`'→CPoPosBh；'ucp`'→CPoPosCl）与调用站
    r = p.callers(0x6F0FB5C0, "创建壳 'hbp`' 调用站（自检 n）")
    ok_n = len(r["call"]) == 1 and r["call"][0][1] == 0x6F102450 and not r["jmp"] and not img.find_dwords(0x6F0FB5C0)
    r = p.callers(0x6F0FD970, "池取体（CPoPosBh）调用站（自检 n）")
    ok_n = ok_n and len(r["call"]) == 1 and r["call"][0][1] == 0x6F0FB5C0 and not r["jmp"]
    r = p.callers(0x6F0FDA10, "池取体（CPoPosCl）调用站（自检 n）")
    ok_n = ok_n and len(r["call"]) == 1 and r["call"][0][1] == 0x6F0FB5F0 and not r["jmp"]
    ok_n = ok_n and rtti(img, 0x6F9609D4) == ".?AVCPoPosBh@NIpse@@" and rtti(img, 0x6F96095C) == ".?AVCPoPosCl@NIpse@@" \
        and any(g.mnemonic == "call" and img.call_target(g) == "0x6f0fc0b0" for g in p.fn_ins(0x6F0FD970)) \
        and any(g.mnemonic == "call" and img.call_target(g) == "0x6f0fc190" for g in p.fn_ins(0x6F0FDA10))
    p.chk(ok_n, "n 属性工厂臂→创建壳→池取→构造器两条链：'hbp`'→CPoPosBh、'ucp`'→CPoPosCl（直接站各唯一；RTTI 钉值）")
    # o..r：位级模型（十二节）
    sf = C.Soft(img.words(C.RCP_TAB_VA, 1025))
    p.chk(vec["isqrt_bad"] == 0, "o 整数开方模型 FUN_6f054340 对 math.isqrt 11 万点零不符")
    anchors = ((0.0, 0x00000000), (-4.0, 0x00000000), (1.0, 0x3F800000), (4.0, 0x40000000), (2.0, 0x3FB504F3),
               (0.25, 0x3F000000), (0.125, 0x3EB504F3))
    bad = [(v, "0x%08x" % e, "0x%08x" % soft_sqrt_bits(sf, fbits(v))) for v, e in anchors if soft_sqrt_bits(sf, fbits(v)) != e]
    W("   软开方锚：%s；采样最大相对误差 %.9g" % ("；".join("sqrt(%r)=0x%08x" % (v, soft_sqrt_bits(sf, fbits(v))) for v, _ in anchors),
                                                vec["sq_max"]))
    p.chk(not bad and vec["sq_max"] < 1e-4, "p 软开方模型 FUN_6f054290 七锚（由 asm 常量 0x3f800000／0x3504f3／指数折半推出）且采样误差 <1e-4")
    if bad:
        W("   不符：%s" % bad)
    pinsq = ((0x45860000, 0x43060000), (0x03000000, 0x00800000), (0x02FFFFFF, 0x00000000), (0x00000000, 0x00000000),
             (0xC5860000, 0xC3060000))
    pinpw = ((0x43060000, 0x45860000), (0x00800000, 0x03000000), (0x00000000, 0x00000000), (0x00400000, 0x00400000),
             (0xC3060000, 0xC5860000))
    badq = [(hex(a), hex(e), hex(flush_div32(a))) for a, e in pinsq if flush_div32(a) != e] + \
           [(hex(a), hex(e), hex(flush_mul32(a))) for a, e in pinpw if flush_mul32(a) != e]
    okq = not badq and all(back == w for w, _, _, back in vec["w2p"])
    W("   W2P/P2W 钉值不符 %d 处；十个世界点往返：%s" % (len(badq), "全部逐位回到原值" if all(back == w for w, _, _, back in vec["w2p"]) else "有不往返"))
    p.chk(okq and len(vec["w2p"]) == 10, "q 世界↔provider 位型模型：十枚钉值（指数域减 5／加 5／冲零保持）且十个世界点（Booty Bay 下界）往返逐位相等")
    if badq:
        W("   不符：%s" % badq)
    g290 = p.fn_ins(0x6F054290)
    p.chk(len(g290) == 63 and any(g.address == 0x6F054317 and g.mnemonic == "or" and g.op_str == "eax, ecx" for g in g290)
          and len(p.fn_ins(0x6F054340)) == 27 and len(p.fn_ins(0x6F053FF0)) == 42,
          "r 软开方 FUN_6f054290 共 63 条且 0x6f054317 为 `or eax,ecx`；整数开方 27 条；软倒数 42 条")
    r = p.callers(0x6F76E960, "地图装载流程调用站（自检 s）")
    ok_s = len(r["call"]) == 2 and {e for _, e in r["call"]} == {0x6F1C5BB0, 0x6F1C7FE0} and not r["jmp"]
    r = p.callers(0x6F733490, "地形表装载调用站（自检 s）")
    ok_s = ok_s and len(r["call"]) == 1 and r["call"][0][1] == 0x6F72EE70 and not r["jmp"]
    got = {s for _, _, s in vec["strs"]}
    p.chk(ok_s and {".w3e", ".wpm", "war3map", "Path.tga"} <= got,
          "s 地图装载流程 FUN_6f76e960 含 'war3map'/'.w3e'/'.wpm'/'Path.tga' 串锚且直接站两处；地形表装载 FUN_6f733490 直接站唯一")
    if p.fails:
        W("自检失败：%s" % p.fails)
        return 3
    W("自检全过")
    return 0


if __name__ == "__main__":
    sys.exit(main())
