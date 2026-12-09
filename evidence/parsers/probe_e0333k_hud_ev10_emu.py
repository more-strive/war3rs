#!/usr/bin/env python3
"""probe_e0333k_hud_ev10_emu.py — E-0333 增补（HUD-EV10）执行台探针（2026-12-09 HUD-EV10）

对象：消费注记十一（HUD-W10，R200）沿留五面中「读 asm 手推出语义」的环节，一律让机器从同一段真字节重新导出并对拍手写模型
（uc_emu32＝unicorn x86-32 执行 Game.dll 首选基址映射；外部调用替身，argc＝被钩体 ret n÷4）：
  §E1 有序插入 FUN_6f0b7670（排序键=node[+4] 无序比较；层内降序稳定＝高优先级在前；扩容/粒度/重分配字段迁移）＋粒度 FUN_6f0b70e0 对拍
  §E2 登记→出队全链（FUN_6f0b8580→FUN_6f0b7670→FUN_6f0b8280；FUN_6f0b8a80→FUN_6f0b86a0；激活/注销/捕获帧通知）
  §E3 激活/注销 FUN_6f0b74c0／FUN_6f0b73b0（八站布防表＋层 4 汇总旗）
  §E4 八回调遍历（层槽遍历序、合成事件键与类虚表、首非零断链、返回 !handled；树走查捕获帧记帐）
  §E5 锚点九点解析 FUN_6f0ca6d0／FUN_6f0ca7d0（非翻转/翻转/越界 id）
  §E6 基 A 链（FUN_6f0e71a0／FUN_6f0e7340／FUN_6f0f11b0／投影影子读写／FUN_6f0f1100 脏检／thunk 端到端／捕获-恢复往返）
SEH：回调体与事件拷贝 ctor 体内的 fs:[0] 读写由站钩子替身（unicorn 32 位无 FS 基）；cookie 核 FUN_6f771125 替身；
事件拷贝 ctor FUN_6f058560（CMouseEvent，ret 4：+8 键初值 −1、+0x10 嵌源事件头 5 dword、+0x24/+0x28＝源 +0x14/+0x18 经
FUN_6f78a2d0 ×(0.8f,0.6f)〔E-0313 FHDRV-EV5④ 在档互逆常数〕、+0x2c/+0x30＝源 +0x1c/+0x20）跑真字节。
用法：python -I probe_e0333k_hud_ev10_emu.py [--write | --check]
"""
import hashlib
import os
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333k-hud-ev10-emu.txt")
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
import uc_emu32
from uc_emu32 import xr

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
assert hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_SHA, "Game.dll sha256 mismatch"
OUT, COUNT = [], [0, 0]
HANDLER_SLOTS = (14, 16, 17, 18, 19, 20, 21, 22)      # 帧虚槽：带 1 栈参（事件指针）


def say(line=""):
    OUT.append(line)


def check(ok, what, detail=""):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what + ((" :: " + detail) if detail else ""))
    return ok


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def rbits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def u32(v):
    return v & 0xFFFFFFFF


class Rig:
    """层队列执行台：Storm 分配族替身（带尺寸账）、函数钩子日志、fs:[0] 站钩子。"""

    BASE_HOOKS = True

    def __init__(self):
        self.m = uc_emu32.Machine(GAME)
        m = self.m
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

        def thunk_slot(va):
            if m.r(va, 2) != b"\xff\x25":
                raise uc_emu32.EmuError("%#x 不是导入转跳" % va)
            return m.r32(va + 2)

        self.alloc_key = names[thunk_slot(0x6F120628)]
        self.free_key = names[thunk_slot(0x6F1205CE)]
        self.realloc_key = names[thunk_slot(0x6F12062E)]
        self.sizes = {}
        self.alloc_log = []
        self.free_log = []
        self.realloc_log = []

        def alloc(mm, argbase):
            size = mm.r32(argbase)
            p = mm.alloc(size)
            self.sizes[p] = size
            self.alloc_log.append((size, mm.r32(argbase + 8)))
            return 4, p

        def free(mm, argbase):
            self.free_log.append(mm.r32(argbase))
            return 4, 0

        def realloc(mm, argbase):
            ptr, size = mm.r32(argbase, 2)
            old = self.sizes.get(ptr, 0)
            new = mm.alloc(size)
            if ptr and old:
                mm.w(new, mm.r(ptr, min(old, size)))
            self.sizes[new] = size
            self.realloc_log.append((ptr, old, size, new))
            return 5, new

        m.set_import(self.alloc_key, alloc)
        m.set_import(self.free_key, free)
        m.set_import(self.realloc_key, realloc)
        self.hooks = []            # (frame, slot, event 快照 0x44B 或 None)
        self.arm_log = []
        self.activate_log = []
        self.deactivate_log = []
        self.upload_log = []
        self.tib = [0]
        self.sw_handles = []
        self._install_base_hooks()
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.fs_sites = []
        for lo, hi in [(0x6F0B79A0, 0x6F0B7C90), (0x6F0B7F40, 0x6F0B8200), (0x6F058560, 0x6F058610)]:
            for ins in md.disasm(m.r(lo, hi - lo), lo):
                if "fs:[0]" not in ins.op_str:
                    continue
                if ins.op_str.startswith("eax, dword ptr fs:[0]"):
                    m.add_site_hook(ins.address, self._fs_read(ins.address, ins.size))
                elif ins.op_str.startswith("dword ptr fs:[0], eax"):
                    m.add_site_hook(ins.address, self._fs_write(ins.address, ins.size, xr.UC_X86_REG_EAX))
                elif ins.op_str.startswith("dword ptr fs:[0], ecx"):
                    m.add_site_hook(ins.address, self._fs_write(ins.address, ins.size, xr.UC_X86_REG_ECX))
                else:
                    raise uc_emu32.EmuError("未建模 fs 访问 %08x %s %s" % (ins.address, ins.mnemonic, ins.op_str))
                self.fs_sites.append((ins.address, ins.mnemonic, ins.op_str))

    def _install_base_hooks(self):
        m = self.m
        m.add_func_hook(0x6F771125, self._cookie)               # /GS cookie 核（快路 repz ret 不动 eax）
        m.add_func_hook(0x6F057A90, self._arm)                  # 调度布防替身（ret 8）
        m.add_func_hook(0x6F058060, self._unarm)                # 调度注销替身（ret 8）
        m.add_func_hook(0x6F0F1010, self._upload)               # GL 投影上载替身（ret 4）

    def _cookie(self, mm, argbase):
        """__security_check_cookie 替身：argc=0 且 eax 透传现值（真体 repz ret 不动寄存器）。"""
        return 0, mm.mu.reg_read(xr.UC_X86_REG_EAX)

    # ---- SEH fs:[0] 站替身 ----
    def _fs_read(self, addr, size):
        def h(mm):
            mm.mu.reg_write(xr.UC_X86_REG_EAX, self.tib[0])
            mm.mu.reg_write(xr.UC_X86_REG_EIP, addr + size)
        return h

    def _fs_write(self, addr, size, reg):
        def h(mm):
            self.tib[0] = mm.mu.reg_read(reg)
            mm.mu.reg_write(xr.UC_X86_REG_EIP, addr + size)
        return h

    # ---- 外部体替身 ----
    def _copy_ctor(self, mm, argbase):
        src = mm.r32(argbase)
        dst = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        mm.w(dst, mm.r(src, 0x44))
        mm.w32(dst, 0x6F956574)
        return 1, dst

    def _arm(self, mm, argbase):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        self.arm_log.append(("arm", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX),
                             mm.r32(esp + 4), mm.r32(esp + 8)))
        return 2, 0

    def _unarm(self, mm, argbase):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        self.arm_log.append(("unarm", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX),
                             mm.r32(esp + 4), mm.r32(esp + 8)))
        return 2, 0

    def _activate(self, mm, argbase):
        self.activate_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(argbase)))
        return 1, 0

    def _deactivate(self, mm, argbase):
        self.deactivate_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(argbase)))
        return 1, 0

    def _upload(self, mm, argbase):
        self.upload_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(argbase)))
        return 1, 0

    def hook_layer_switch(self, on):
        """on=True：激活/注销走替身（E2）；False：撤替身让真字节跑（E3 起）。自持 unicorn 钩子句柄以便真撤销。"""
        if not on:
            for _addr, h in self.sw_handles:
                self.m.mu.hook_del(h)
            self.sw_handles = []
            return
        for addr, impl in ((0x6F0B74C0, self._activate), (0x6F0B73B0, self._deactivate)):
            def cb(mu, address, size, ud, impl=impl):
                esp = mu.reg_read(xr.UC_X86_REG_ESP)
                ret = self.m.r32(esp)
                argc, eax = impl(self.m, esp + 4)
                mu.reg_write(xr.UC_X86_REG_EAX, eax & 0xFFFFFFFF)
                mu.reg_write(xr.UC_X86_REG_ESP, esp + 4 + 4 * argc)
                mu.reg_write(xr.UC_X86_REG_EIP, ret)
            self.sw_handles.append((addr, self.m.mu.hook_add(uc_emu32.unicorn.UC_HOOK_CODE, cb, begin=addr, end=addr)))

    # ---- 合成对象 ----
    def frame(self, slot_ret, level=7, tag=0):
        """合成帧：[+0]=vt，[+0x84]=层级/优先级；vt+slot*4＝返回 slot_ret[slot] 的桩（事件快照入 hooks）。"""
        m = self.m
        fr = m.alloc(0x100)
        vt = m.alloc(0x80)
        m.w32(fr, vt)
        m.w32(fr + 0x84, level)
        for slot, rv in slot_ret.items():
            stub = m.alloc(0x10)
            m.w32(vt + 4 * slot, stub)
            m.add_func_hook(stub, self._frame_slot(fr, slot, rv, tag))
        return fr

    def _frame_slot(self, fr, slot, rv, tag):
        def h(mm, argbase):
            if slot in HANDLER_SLOTS:
                ev = mm.r32(argbase)
                self.hooks.append((fr, slot, bytes(mm.r(ev, 0x34))))
                return 1, rv
            self.hooks.append((fr, slot, None))
            return 0, rv
        return h

    def keys_of(self, slot):
        """层槽内各节点 {frame, 优先级} 列表（按数组序）。"""
        m = self.m
        _cap, _com, data, _gran, cnt, _res = m.r32(slot, 6)
        out = []
        for i in range(cnt):
            node = m.r32(data + 4 * i)
            out.append((m.r32(node), m.r32(node + 4)))
        return out

    def set_layer(self, top, layer, items):
        """直接铺层槽数组（items＝[(frame, 优先级)]）。"""
        m = self.m
        slot = top + 0x874 + 24 * layer
        if not items:
            m.w32(slot, 0, 0, 0, 0, 0, 0)
            return
        data = m.alloc(4 * len(items))
        nodes = []
        for fr, key in items:
            node = m.alloc(8)
            m.w32(node, fr, u32(key))
            nodes.append(node)
        m.w32(data, *nodes)
        m.w32(slot, len(items), len(items), data, 8, len(items), len(items))


# ---------------------------------------------------------------------------
# 手写模型（独立于字节；键按无序 32 位比较）
# ---------------------------------------------------------------------------
def p2(n):
    """FUN_6f0b70e0 模型：n>=0x40 → 0x40；否则不超过 n 的最大 2 的幂（最小 1）。"""
    if n >= 0x40:
        return 0x40
    while n & (n - 1):
        n &= n - 1
    return max(n, 1)


def roundup(n, g):
    return n if n % g == 0 else n + (g - n % g)


class SlotModel:
    """层槽六域模型：+0 块容量／+4 提交／+8 数据指针／+0xc 粒度／+0x10 计数／+0x14 预留。"""

    def __init__(self, cap=0, com=0, gran=0):
        self.keys = []
        self.cap = cap
        self.com = com
        self.gran = gran
        self.res = 0
        self.reallocs = 0

    def push(self, key):
        key = u32(key)
        n = len(self.keys)
        if n == self.res:
            self.res += 8
            if not (self.res <= self.com or self.res <= self.cap):
                g = self.gran
                if g == 0:
                    g = p2(self.res)
                    if self.res >= 0x40:
                        self.gran = 0x40      # FUN_6f0b70e0 ≥0x40 路才把 0x40 写回槽粒度域（gran≠0 时整函数不被调）
                self.cap = roundup(self.res, g)
                self.reallocs += 1
            self.com = self.res
        # 字节语义（0x6f0b76d6 cmp ebx,[eax+4]；0x6f0b76d9 ja）：新键无序大于现存键即定位其前
        # ⇒ 层内按优先级无序降序（高优先级在前）；相等键落在同键之后（登记序稳定）
        idx = n
        for i, k in enumerate(self.keys):
            if k < key:
                idx = i
                break
        self.keys.insert(idx, key)
        return idx


def run_emu():
    R = Rig()
    m = R.m
    say("# E-0333 增补（HUD-EV10）执行台摘要（uc_emu32：Game.dll 真字节；unicorn %s）" % uc_emu32.unicorn.__version__)
    say("target: Game.dll sha256=%s" % GAME_SHA)
    say("导入替身：alloc=%r free=%r realloc=%r；fs 站钩子 %d 处" % (
        R.alloc_key, R.free_key, R.realloc_key, len(R.fs_sites)))
    say("")

    # ------------------------------------------------------------------
    say("== E1 有序插入 FUN_6f0b7670 ＋ 粒度 FUN_6f0b70e0 ==")
    bad = []
    for n in range(1, 0x51):
        obj = m.alloc(0x20)
        m.w32(obj + 0xC, 0)
        eax, esp = m.call(0x6F0B70E0, args=(n,), ecx=obj)
        want_store = 0x40 if n >= 0x40 else 0
        if eax != p2(n) or m.r32(obj + 0xC) != want_store or esp != uc_emu32.STACK_TOP - 0x100:
            bad.append((n, eax, m.r32(obj + 0xC)))
    check(not bad, "E1.1 粒度 FUN_6f0b70e0 80 点对拍（n≥0x40→0x40 并写回 [+0xc]；否则向下取 2 的幂）不符=%d" % len(bad), str(bad[:4]))
    rnd = random.Random(0x0333)
    bad = []
    total = 0
    seqs = 0
    for trial in range(40):
        slot = m.alloc(0x40)
        m.w32(slot, 0, 0, 0, 0, 0, 0)          # ctor 初值（六域清零）
        mdl = SlotModel()
        seq = [rnd.choice([0, 1, 1, 2, 3, 3, 5, 8, -1, 0x7FFFFFFF, 0x80000000]) for _ in range(rnd.randint(1, 90))]
        for key in seq:
            node = m.alloc(8)
            m.w32(node, 0x11110000 + total, u32(key))
            m.call(0x6F0B7670, args=(node,), ecx=slot)
            mdl.push(key)
            cap, com, data, gran, cnt, res = m.r32(slot, 6)
            got = [m.r32(m.r32(data + 4 * i) + 4) for i in range(cnt)]
            if (got != mdl.keys or cnt != len(mdl.keys) or res != mdl.res or com != mdl.com
                    or cap != mdl.cap or gran != mdl.gran):
                bad.append((trial, total, got[:12], mdl.keys[:12], (cap, com, gran, cnt, res)))
                break
            total += 1
        seqs += 1
    check(not bad, "E1.2 有序插入 %d 序列 %d 步逐步对拍（层内无序降序稳定：新键>现存键即定位其前；容量/提交/粒度/计数/预留）不符=%d" % (seqs, total, len(bad)), str(bad[:2]))
    slot = m.alloc(0x40)
    data = m.alloc(80 * 4)
    R.sizes[data] = 80 * 4                      # 预置块登记尺寸（重分配替身按尺寸账拷贝）
    m.w32(slot, 64, 32, data, 8, 0, 0)
    mdl = SlotModel(cap=64, com=32, gran=8)
    before = len(R.realloc_log)
    bad = 0
    for key in [5, 1, 3, 3, 2] + [9] * 61:
        node = m.alloc(8)
        m.w32(node, 0x22220000, key)
        m.call(0x6F0B7670, args=(node,), ecx=slot)
        mdl.push(key)
        cap, com, _d, gran, cnt, res = m.r32(slot, 6)
        keys = [m.r32(m.r32(m.r32(slot + 8) + 4 * i) + 4) for i in range(cnt)]
        if (cap, com, gran, cnt, res) != (mdl.cap, mdl.com, mdl.gran, len(mdl.keys), mdl.res) or keys != mdl.keys:
            bad += 1
    cur = m.r32(slot, 6)
    keys_tail = [m.r32(m.r32(m.r32(slot + 8) + 4 * i) + 4) for i in range(61, 66)]
    check(bad == 0 and len(R.realloc_log) - before == 1 and keys_tail == [5, 3, 3, 2, 1]
          and cur[0] == 72 and cur[1] == 72 and cur[3] == 8 and cur[4] == 66 and cur[5] == 72 and cur[2] != data,
        "E1.3 预留容量带：66 次插入仅 1 次重分配（预留 64→72 越块容量 64→圆整 72；数据块换址）；末态 (块容量,提交,数据,粒度,计数,预留)＝(72,72,新块,8,66,72)；末五键降序 [5,3,3,2,1]",
        "realloc_delta=%d keys_tail=%s state=%s" % (len(R.realloc_log) - before, keys_tail, cur))
    say("")

    # ------------------------------------------------------------------
    say("== E2 登记→出队全链（真字节 FUN_6f0b8580→FUN_6f0b7670→FUN_6f0b8280；FUN_6f0b8a80→FUN_6f0b86a0） ==")
    R.hook_layer_switch(True)
    top = m.alloc(0x900)
    m.w32(top + 0x870, 1)                       # ctor 汇总旗
    fA = R.frame({24: 0}, level=7)
    fB = R.frame({24: 0}, level=2)
    fC = R.frame({24: 0}, level=5)
    fD = R.frame({24: 0}, level=7)
    for fr, prio in [(fA, 5), (fB, 1), (fC, 3), (fD, -1)]:
        eax, _esp = m.call(0x6F0B8580, args=(fr, 2, prio), ecx=top)
    order = R.keys_of(top + 0x874 + 2 * 24)
    check(order == [(fD, 7), (fA, 5), (fC, 3), (fB, 1)] and R.activate_log == [(top, 2)],
        "E2.1 登记四帧（层 2，优先级 5/1/3/−1）→层内无序降序 [缺省=[frame+0x84]=7,5,3,1]；激活仅首登记一次 FUN_6f0b74c0(top,2)",
        "order=%s activate=%s allocs=%d reallocs=%d" % ([(hex(a), b) for a, b in order], [(hex(a), b) for a, b in R.activate_log], len(R.alloc_log), len(R.realloc_log)))
    m.call(0x6F0B8580, args=(fA, 0, 9), ecx=top)
    check(R.activate_log == [(top, 2), (top, 0)] and m.r32(top + 0x874 + 0x10) == 1 and len(R.keys_of(top + 0x874 + 2 * 24)) == 4,
        "E2.2 同帧可跨层登记：层 0 独立计数 1、独立激活 (top,0)；层 2 不变", str([(hex(a), b) for a, b in R.activate_log]))
    R.deactivate_log.clear()
    R.free_log.clear()
    m.call(0x6F0B8A80, args=(fC, 2), ecx=top)
    order = R.keys_of(top + 0x874 + 2 * 24)
    check(order == [(fD, 7), (fA, 5), (fB, 1)] and len(R.free_log) == 1 and R.deactivate_log == [],
        "E2.3 出队中间帧 (fC,层2)→层内 [7,5,1]、释放节点 1、非唯一节点不注销",
        "order=%s free=%d deact=%s" % ([(hex(a), b) for a, b in order], len(R.free_log), R.deactivate_log))
    m.w32(top + 0x16C, fA)
    R.hooks.clear()
    m.call(0x6F0B8A80, args=(fA, 2), ecx=top)
    check(m.r32(top + 0x16C) == 0 and [(h[0], h[1]) for h in R.hooks if h[1] in (23, 24)] == [(fA, 24)],
        "E2.4 出队帧＝捕获帧 [top+0x16c]→slot24 通知恰 1 次后清零",
        "hooks=%s captured=%#x" % ([(hex(h[0]), h[1]) for h in R.hooks], m.r32(top + 0x16C)))
    m.call(0x6F0B8A80, args=(fB, 2), ecx=top)
    m.call(0x6F0B8A80, args=(fD, 2), ecx=top)
    check(m.r32(top + 0x874 + 2 * 24 + 0x10) == 0 and R.deactivate_log == [(top, 2)],
        "E2.5 末节点出队→注销层 FUN_6f0b73b0(top,2) 恰 1；层 0 不受影响（计数 %d）" % m.r32(top + 0x874 + 0x10),
        "deact=%s" % [(hex(a), b) for a, b in R.deactivate_log])
    fX = R.frame({24: 0}, level=1)
    n_alloc, n_free = len(R.alloc_log), len(R.free_log)
    m.call(0x6F0B8A80, args=(fX, 2), ecx=top)
    m.call(0x6F0B8A80, args=(fX, 1), ecx=top)
    check(len(R.alloc_log) == n_alloc and len(R.free_log) == n_free and R.deactivate_log == [(top, 2)],
        "E2.6 未登记帧/空层出队＝零分配零释放零注销")
    say("")

    # ------------------------------------------------------------------
    say("== E3 激活/注销真字节（FUN_6f057a90／FUN_6f058060 替身记录） ==")
    R.hook_layer_switch(False)                    # 撤激活/注销替身→真字节
    top2 = m.alloc(0x900)
    m.w32(top2 + 0x870, 1)
    m.w32(top2 + 0x884 + 24 * 1, 3)              # 层 1 计数 3
    m.w32(top2 + 0x884 + 24 * 3, 1)              # 层 3 计数 1
    one = rbits(1.0)
    want = {
        0: [("arm", 1, 0x6F0B79A0, top2, one)],
        1: [("arm", 8, 0x6F0B7A50, top2, one), ("arm", 9, 0x6F0B7BD0, top2, one), ("arm", 0xA, 0x6F0B7B10, top2, one)],
        2: [("arm", 0xC, 0x6F0B7FD0, top2, one), ("arm", 0xB, 0x6F0B7F40, top2, one), ("arm", 0xE, 0x6F0B80D0, top2, one)],
        3: [("arm", 0x10, 0x6F0B8160, top2, one)],
    }
    for layer in (0, 1, 2, 3):
        R.arm_log.clear()
        m.call(0x6F0B74C0, args=(layer,), ecx=top2)
        check(R.arm_log == want[layer], "E3.%d 激活层 %d→布防 %s" % (1 + layer, layer, [(a, hex(b)) for _t, a, b, _c, _d in R.arm_log]),
              str([(a, hex(b), hex(c), hex(d)) for _t, a, b, c, d in R.arm_log]))
    R.arm_log.clear()
    m.call(0x6F0B74C0, args=(4,), ecx=top2)
    check(R.arm_log == [] and m.r32(top2 + 0x870) == 1, "E3.5 层 4 汇总旗已置→激活层 4 零布防")
    m.w32(top2 + 0x870, 0)
    R.arm_log.clear()
    m.call(0x6F0B74C0, args=(4,), ecx=top2)
    check(R.arm_log == want[1] + want[3] and m.r32(top2 + 0x870) == 1,
        "E3.6 层 4 汇总：清旗后激活→仅非空层（1、3）逐层布防＋置旗 [top+0x870]=1", "%d rows" % len(R.arm_log))
    unw = {k: [("unarm", a, b, c, 0xFFFFFFFF) for _t, a, b, c, _d in v] for k, v in want.items()}
    R.arm_log.clear()
    m.call(0x6F0B73B0, args=(2,), ecx=top2)
    check(R.arm_log == unw[2], "E3.7 注销层 2→三站对偶注销 (id,cb,ctx,-1)", str([(a, hex(b), hex(d)) for _t, a, b, _c, d in R.arm_log]))
    R.arm_log.clear()
    m.call(0x6F0B73B0, args=(4,), ecx=top2)
    check(R.arm_log == unw[1] + unw[3] and m.r32(top2 + 0x870) == 0,
        "E3.8 注销层 4 汇总：非空层（1、3）逐层注销＋清旗", "%d rows" % len(R.arm_log))
    say("")


    # ------------------------------------------------------------------
    def want_mouse(src, key):
        """真拷贝 ctor FUN_6f058560 的 CMouseEvent 模型（0x34B）＋回调对 +8 的键改写。"""
        s = bytes(m.r(src, 0x24))
        w = bytearray(0x34)
        struct.pack_into("<IIII", w, 0, 0x6F956574, 0, key, 0)
        w[0x10:0x24] = s[0x00:0x14]
        x, y = struct.unpack_from("<ff", s, 0x14)
        struct.pack_into("<ff", w, 0x24, f32(x * f32(0.8)), f32(y * f32(0.6)))
        w[0x2C:0x34] = s[0x1C:0x24]
        return bytes(w)

    say("== E4 八回调遍历（真字节；fs 站钩子／cookie 核替身；事件拷贝 ctor 真字节） ==")
    top3 = m.alloc(0x900)
    src = m.alloc(0x80)
    m.w32(src, 0xDEAD0000, 0x11111111, 0x22222222, 0x33333333, 0x44444444, 0x55555555, 0x66666666, 0x77777777,
          0x12345678, 0x23456789, 0x3456789A, 0x456789AB, 0x56789ABC, 0x6789ABCD, 0x789ABCDE0, 0x89ABCDEF)
    f0 = R.frame({16: 0})
    f1 = R.frame({16: 0})
    f2 = R.frame({16: 1})
    f9 = R.frame({16: 1})
    R.set_layer(top3, 0, [(f0, 2), (f1, 1), (f2, 0)])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B79A0, args=(), ecx=src, edx=top3)
    ev = R.hooks[0][2] if R.hooks else b""
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(f0, 16), (f1, 16), (f2, 16)]
          and struct.unpack_from("<II", ev, 0) == (0x6F95655C, 0) and struct.unpack_from("<II", ev, 8) == (0x40060067, 0)
          and ev[16:28] == bytes(m.r(src, 12)),
        "E4.1 层 0 回调 FUN_6f0b79a0：按数组序（优先级 2>1>0）f0→f1→f2 调帧 slot16（皆返 0 则遍历完）；合成事件 {vt=CCharEvent,+4=0,+8=0x40060067,+0xc=0,+0x10..=源事件前三 dword}；返回 0",
        "hooks=%s ev=%s" % ([(hex(h[0]), h[1]) for h in R.hooks], ev[:28].hex()))
    R.set_layer(top3, 0, [(f0, 2), (f9, 1), (f2, 0)])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B79A0, args=(), ecx=src, edx=top3)
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(f0, 16), (f9, 16)],
        "E4.2 首非零断链：f9 返 1→f2 不再被调；返回 0（已处理）", str([(hex(h[0]), h[1]) for h in R.hooks]))
    R.set_layer(top3, 0, [(f0, 1), (f1, 0)])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B79A0, args=(), ecx=src, edx=top3)
    check(eax == 1 and len(R.hooks) == 2, "E4.3 全帧返 0→返回 1（!handled）")
    R.set_layer(top3, 0, [])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B79A0, args=(), ecx=src, edx=top3)
    check(eax == 1 and R.hooks == [], "E4.4 空层→零调用返回 1")
    fL = R.frame({17: 0, 18: 0, 19: 0})
    R.set_layer(top3, 1, [(fL, 0)])
    for k, (cb, eid, slot) in enumerate([(0x6F0B7A50, 0x40060064, 17), (0x6F0B7B10, 0x40060065, 18), (0x6F0B7BD0, 0x40060066, 19)]):
        R.hooks.clear()
        m.call(cb, args=(), ecx=src, edx=top3)
        ev = R.hooks[0][2] if R.hooks else b""
        check([(h[0], h[1]) for h in R.hooks] == [(fL, slot)]
              and struct.unpack_from("<II", ev, 0) == (0x6F956550, 0) and struct.unpack_from("<II", ev, 8) == (eid, 0)
              and ev[16:32] == bytes(m.r(src, 16)),
            "E4.%d 层 1 回调 %s→帧 slot%d；合成事件 {vt=CKeyEvent,+8=%#x,+0x10..=源事件前四 dword}" % (5 + k, hex(cb), slot, eid),
            ev[:32].hex())
    fT = R.frame({22: 0})
    R.set_layer(top3, 3, [(fT, 0)])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B8160, args=(), ecx=src, edx=top3)
    ev = R.hooks[0][2] if R.hooks else b""
    check(eax == 1 and [(h[0], h[1]) for h in R.hooks] == [(fT, 22)] and ev == want_mouse(src, 0x400500CD),
        "E4.8 层 3 回调 FUN_6f0b8160→帧 slot22（slot22 返 0→handled==0→sete al 返回 1，与层 0 同语义）；事件＝真 CMouseEvent 拷贝 ctor 产物 0x34B 且 +8 改写 0x400500cd（模型逐字节相等）",
        ev.hex())
    # 树走查 FUN_6f0b7fd0
    w0 = R.frame({14: 0})
    w1 = R.frame({14: 1, 23: 0, 24: 0})
    w2 = R.frame({14: 1})
    cold = R.frame({24: 0})
    R.set_layer(top3, 2, [(w0, 2), (w1, 1), (w2, 0)])
    m.w32(top3 + 0x16C, cold)
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B7FD0, args=(), ecx=src, edx=top3)
    ev = R.hooks[1][2] if len(R.hooks) > 1 else b""
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(w0, 14), (w1, 14), (cold, 24), (w1, 23)]
          and m.r32(top3 + 0x16C) == w1 and m.r32(top3 + 0x168) == 1 and m.r32(top3 + 0x170) == 0
          and m.r(top3 + 0x8D4, 0x24) == bytes(m.r(src, 0x24)) and ev == want_mouse(src, 0x400500CA),
        "E4.9 树走查命中：w0.slot14→w1.slot14(返 1 断链)→旧捕获帧 cold.slot24 通知→新捕获 w1.slot23 通知；[top+0x16c]=w1、[top+0x168]=1；源事件 36B 存档 [top+0x8d4..]；事件＝CMouseEvent 拷贝且 +8=0x400500ca；返回 0",
        "hooks=%s" % [(hex(h[0]), h[1]) for h in R.hooks])
    wz = R.frame({14: 0})
    R.set_layer(top3, 2, [(w0, 1), (wz, 0)])
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B7FD0, args=(), ecx=src, edx=top3)
    check(eax == 1 and [(h[0], h[1]) for h in R.hooks] == [(w0, 14), (wz, 14), (w1, 24)] and m.r32(top3 + 0x16C) == 0,
        "E4.10 树走查未命中：遍历完→旧捕获帧 w1.slot24 通知后 [top+0x16c]=0；无 slot23；返回 1",
        str([(hex(h[0]), h[1]) for h in R.hooks]))
    R.set_layer(top3, 2, [(w1, 0)])
    m.w32(top3 + 0x16C, w1)
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B7FD0, args=(), ecx=src, edx=top3)
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(w1, 14)],
        "E4.11 同帧再命中：捕获帧不变→零通知", str([(hex(h[0]), h[1]) for h in R.hooks]))
    cap = R.frame({20: 0})
    dragg = R.frame({21: 0})
    m.w32(top3 + 0x16C, cap)
    m.w32(top3 + 0x170, 0)
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B7F40, args=(), ecx=src, edx=top3)
    ev = R.hooks[0][2] if R.hooks else b""
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(cap, 20)] and m.r32(top3 + 0x170) == cap and ev == want_mouse(src, 0x400500C8),
        "E4.12 回调 FUN_6f0b7f40：捕获帧存在∧无拖拽帧→cap.slot20(事件 +8=0x400500c8)→[top+0x170]=cap；返回 0",
        str([(hex(h[0]), h[1]) for h in R.hooks]))
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B7F40, args=(), ecx=src, edx=top3)
    check(eax == 1 and R.hooks == [], "E4.13 拖拽帧已存在（[top+0x170]≠0）→不再调 slot20；返回 1")
    m.w32(top3 + 0x170, 0)
    m.w32(top3 + 0x16C, 0)
    eax, _esp = m.call(0x6F0B7F40, args=(), ecx=src, edx=top3)
    check(eax == 1 and R.hooks == [], "E4.14 无捕获帧→零调用；返回 1")
    m.w32(top3 + 0x170, dragg)
    R.hooks.clear()
    eax, _esp = m.call(0x6F0B80D0, args=(), ecx=src, edx=top3)
    ev = R.hooks[0][2] if R.hooks else b""
    check(eax == 0 and [(h[0], h[1]) for h in R.hooks] == [(dragg, 21)] and m.r32(top3 + 0x170) == 0 and ev == want_mouse(src, 0x400500C9),
        "E4.15 回调 FUN_6f0b80d0：拖拽帧→dragg.slot21(事件 +8=0x400500c9)→[top+0x170]=0；返回 0",
        str([(hex(h[0]), h[1]) for h in R.hooks]))
    eax, _esp = m.call(0x6F0B80D0, args=(), ecx=src, edx=top3)
    check(eax == 1 and len(R.hooks) == 1, "E4.16 无拖拽帧→零调用；返回 1")
    say("")

    # ------------------------------------------------------------------
    say("== E5 锚点九点解析（真字节 FUN_6f0ca6d0 X／FUN_6f0ca7d0 Y；x87 返回经 fstp 落 f32） ==")
    # X/Y 各用独立 scratch 页：同址自改码会踩 unicorn 翻译块缓存（实测第二跑执行旧 TB＝X 码）
    RECT = tuple(f32(v) for v in (0.1, 0.2, 0.6, 0.9))      # 模型输入一律 f32 舍入（引擎 movss 装载即 f32）
    XOFF = f32(0.03)
    YOFF = f32(-0.05)
    wrapX = m.alloc(0x40)
    wrapY = m.alloc(0x40)

    def call_pt(page, resolver, anchor, scale, out):
        code = bytes.fromhex("558becff750c8b4d08e8") + struct.pack("<i", resolver - (page + 14)) + bytes.fromhex("8b4510d9188be55dc20c00")
        m.w(page, code)
        m.w32(out, 0xDEADBEEF)
        m.call(page, args=(anchor, rbits(scale), out))
        return m.rf(out)

    def rel_frame(rect, flip):
        rel = m.alloc(0x100)
        vt = m.alloc(0x40)
        m.w32(rel, vt)
        stub4 = m.alloc(0x10)
        stub8 = m.alloc(0x10)
        m.w32(vt + 0x10, stub4)
        m.w32(vt + 0x20, stub8)

        def slot4(mm, argbase):
            p = mm.r32(argbase)
            mm.wf(p, *rect)
            return 1, 1

        m.add_func_hook(stub4, slot4)
        m.add_func_hook(stub8, lambda mm, ab: (0, flip))
        return rel


    def model(rect, flip, idv, scale):
        c0, c1, c2, c3 = rect
        if flip:
            c1, c3 = f32(-c1 + c1), f32(-c1 + c3)
            c0, c2 = f32(-c0 + c0), f32(-c0 + c2)
        col, row = idv % 3, idv // 3
        bx = {0: ("x87", c1), 1: ("sse", f32(f32(c1 + c3) * 0.5)), 2: ("x87", c3)}[col]
        by = {0: ("x87", c2), 1: ("sse", f32(f32(c0 + c2) * 0.5)), 2: ("x87", c0)}[row]
        ox, oy = f32(XOFF * scale), f32(YOFF * scale)
        x = f32(XOFF * scale + bx[1]) if bx[0] == "x87" else f32(bx[1] + ox)
        y = f32(YOFF * scale + by[1]) if by[0] == "x87" else f32(by[1] + oy)
        return rbits(x), rbits(y)

    rel0 = rel_frame(RECT, 0)
    rel1 = rel_frame(RECT, 1)
    out = m.alloc(0x10)
    bad = []
    rows = []
    for flip, rel in ((0, rel0), (1, rel1)):
        for scale in (1.0, 0.5):
            for idv in range(13):
                anchor = m.alloc(0x20)
                m.w32(anchor, 0x6F95D470, rel, idv, rbits(XOFF), rbits(YOFF))
                x = call_pt(wrapX, 0x6F0CA6D0, anchor, scale, out)
                y = call_pt(wrapY, 0x6F0CA7D0, anchor, scale, out)
                if idv <= 8:
                    wx, wy = model(RECT, flip, idv, scale)
                    ok = (rbits(x), rbits(y)) == (wx, wy)
                else:
                    d = m.rf(0x6FBBA120)
                    ok = rbits(x) == rbits(d) == rbits(y)
                if not ok:
                    bad.append((flip, scale, idv, x, y))
                if flip == 0 and scale == 1.0 and idv <= 8:
                    rows.append("%d:(%.6g,%.6g)" % (idv, x, y))
    check(not bad, "E5.1 九点解析 52 向量位型对拍（翻转 0/1×尺度 1.0/0.5×id 0..12；越界 id→缺省 [0x6fbba120]）不符=%d" % len(bad),
          " ".join(rows) + (" bad=%s" % bad[:3] if bad else ""))
    default_bits = m.rf(0x6FBBA120)
    say("  [info] E5.2 缺省值 [0x6fbba120]（.data 未初始化区，文件镜像读数）＝%r；id 9..12 越界臂已在 E5.1 对拍该值（运行期初值沿留）" % default_bits)
    say("")

    # ------------------------------------------------------------------
    say("== E6 基 A 链（真字节：FUN_6f0e71a0／FUN_6f0e7340／FUN_6f0f11b0／投影影子／FUN_6f0f1100 脏检／thunk 端到端） ==")
    ctx = m.alloc(0xC00)                        # 设备对象＝CGxDevice ctx 本体：[0]=GL 虚表、+0xfc 投影影子、+0x13c 基 A
    m.w32(ctx, 0x6F95D960)
    m.w32(0x6FBC5420, ctx)
    a1 = m.alloc(0x40)
    m.wf(a1, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, -1.0, -2.0, -3.0, -4.0)
    a2 = m.alloc(0x40)
    m.wf(a2, 0.25, 0.5, 0.75, 1.25, -0.5, -0.25, 0.125, 2.5, 3.25, 6.5, 7.75, 8.125, 0.0, 0.0, 0.0, 0.0)
    out = m.alloc(0x40)
    m.call(0x6F0E71A0, args=(a1,), ecx=ctx)
    check(m.r(ctx + 0x13C, 48) == m.r(a1, 48) and m.r32(ctx + 0xBE0) == 0,
        "E6.1 写入核 FUN_6f0e71a0(ctx,&a1)：ctx[0x13c..0x16b]＝a1 前 12 浮位型（48B 平拷）；脏旗不写")
    m.call(0x6F0E7340, args=(out,), ecx=ctx)
    check(m.r(out, 48) == m.r(a1, 48), "E6.2 读体 FUN_6f0e7340(ctx,&out)：out＝ctx 基 A 48B")
    m.call(0x6F0F11B0, args=(a2,), ecx=ctx)
    check(m.r(ctx + 0x13C, 48) == m.r(a2, 48) and m.r32(ctx + 0xBE0) == 1,
        "E6.3 槽 20 体 FUN_6f0f11b0(ctx,&a2)：基 A←a2 且脏旗 [ctx+0xbe0]=1")
    m.w32(ctx + 0xBE0, 0)
    m.call(0x6F0E3970, args=(), ecx=a1)
    check(m.r(ctx + 0x13C, 48) == m.r(a1, 48) and m.r32(ctx + 0xBE0) == 1,
        "E6.4 thunk 端到端 FUN_6f0e3970(ecx=&a1)：[0x6fbc5420]→真虚表槽 20→基 A←a1＋脏旗 1（13B thunk 不动栈实参）")
    out2 = m.alloc(0x40)
    outp = m.alloc(0x40)
    pmat = m.alloc(0x40)
    pmat2 = m.alloc(0x40)
    m.wf(pmat, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7)
    m.wf(pmat2, -0.1, -0.2, -0.3, -0.4, -0.5, -0.6, -0.7, -0.8, -0.9, -1.1, -1.2, -1.3, -1.4, -1.5, -1.6, -1.7)
    m.call(0x6F0E3A00, args=(), ecx=out2)
    m.call(0x6F0E3910, args=(), ecx=outp)
    check(m.r(out2, 48) == m.r(ctx + 0x13C, 48) and m.r(outp, 64) == m.r(ctx + 0xFC, 64),
        "E6.5 读 thunk：FUN_6f0e3a00(ecx=&out2)＝设备基 A→out2；FUN_6f0e3910(ecx=&outp)＝投影影子 64B→outp")
    m.call(0x6F0E7100, args=(pmat,), ecx=ctx)
    R.upload_log.clear()
    m.call(0x6F0E3940, args=(), ecx=pmat)
    check(m.r(ctx + 0xFC, 64) == m.r(pmat, 64) and R.upload_log == [],
        "E6.6 投影影子写 FUN_6f0e7100(ctx,&pmat)；槽 19 thunk FUN_6f0e3940(&pmat) 与影子逐字相等→零上载")
    m.call(0x6F0E3940, args=(), ecx=pmat2)
    check(m.r(ctx + 0xFC, 64) == m.r(pmat2, 64) and len(R.upload_log) == 1,
        "E6.7 槽 19 thunk 与影子不等→影子←新值＋上载体 FUN_6f0f1010 恰 1 次")
    capA = m.alloc(0x40)
    capP = m.alloc(0x40)
    m.call(0x6F0E3A00, args=(), ecx=capA)          # 捕获基 A（＝a1，E6.4 所置）
    m.call(0x6F0E3910, args=(), ecx=capP)          # 捕获投影影子（＝pmat2，E6.7 所置）
    m.call(0x6F0E3970, args=(), ecx=a2)
    m.call(0x6F0E7100, args=(pmat,), ecx=ctx)
    check(m.r(ctx + 0x13C, 48) == m.r(a2, 48) and m.r(ctx + 0xFC, 64) == m.r(pmat, 64),
        "E6.8 捕获后改写设备（基 A←a2、投影←pmat；捕获先于改写）")
    m.call(0x6F0E3940, args=(), ecx=capP)
    m.call(0x6F0E3970, args=(), ecx=capA)
    check(m.r(ctx + 0x13C, 48) == m.r(a1, 48) and m.r(ctx + 0xFC, 64) == m.r(pmat2, 64),
        "E6.9 恢复往返（Draw 头段 0x6f3a32ba/32c5 捕获→0x6f3a34a5/34b0 恢复同序）：设备基 A／投影逐位回到捕获值")
    say("")
    lines = "\n".join(OUT) + "\n"
    return lines, COUNT[0], COUNT[1]


def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    text, passed, failed = run_emu()
    text = text + "SUMMARY: passed=%d failed=%d\n" % (passed, failed)
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("HUD-EV10 emu probe: passed=%d failed=%d bytes=%d sha256=%s" % (passed, failed, len(text.encode("utf-8")), sha))
    if failed:
        for l in text.splitlines():
            if l.startswith("FAIL"):
                print(l)
        return 1
    if args.write:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("wrote %s" % SUMMARY)
    if args.check:
        cur = open(SUMMARY, "rb").read().decode("utf-8")
        if cur != text:
            print("CHECK MISMATCH")
            return 2
        print("CHECK MATCH")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
