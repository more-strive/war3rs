# e0314_rig.py — E-0314 执行台（uc_emu32 之上的合成世界；T1 取证窗，2026-12-02）。
#   把 Game.dll 真实字节跑在 unicorn 上， surrounding 对象按静态读出的布局合成：
#   地形管理器 CTerrain（[0x6fbee158]，0x22f0B）、形变管理器（CTerrain+0x790，真构造）、
#   路径图（[game+0x24c]，格描述体 pf+0x1c）、JASS 域对象（[0x6fbb82bc] 地图矩形）、
#   句柄表（[0x6fbe40a8]）与四类 Widget 合成对象（真虚表）。
#   只读盘面 Game.dll；不启动进程。凡「替身」一律在 STUBS 表登记并在摘要里列出。
import struct
import sys

sys.path.insert(0, "D:/code/GameCode/war3rs/evidence/parsers")
from uc_emu32 import MAGIC, xr, EmuError, Machine  # noqa: E402

GAME_DLL = "D:/code/GameCode/war3rs/testdata/WarcraftIIIFrozenThrone/Game.dll"

# ---- 引擎地址（全部见 probe_e0314_terrain_widget_static.py 钉值） ----
A = {
    "CTerrain": 0x6FBEE158,          # CTerrain 单例槽
    "JassDomain": 0x6FBB82BC,        # JASS 域对象（+0x6c/0x70/0x74/0x78 地图矩形 f32）
    "Zero": 0x6FBB81D4,              # 0.0f 槽
    "Game": 0x6FBC5FB0,              # 世界对象（+0x24c 路径图）
    "HandleTable": 0x6FBE40A8,       # 句柄表对象（FUN_6f037350）
    "LoadFlag": 0x6FBED448,          # 装载标志
    "RngObj": 0x6FBC5FB0,            # 全局 RNG 状态所在对象指针槽（FUN_6f199400 的 this=[0x6fbc5fb0]）
    "TerrainGet": 0x6F771060,
    "DeformMgrGet": 0x6F725CA0,
    "DeformRegister": 0x6F76DA70,
    "DeformUpdate": 0x6F73FA20,
    "DeformSum": 0x6F725D00,
    "NativeSetTerrainType": 0x6F1F6C90,
    "NativeGetTerrainType": 0x6F1E59C0,
    "NativeGetTerrainVariance": 0x6F1E5A10,
    "NativeGetTerrainCliffLevel": 0x6F1E5920,
    "NativeIsPathable": 0x6F1E8440,
    "NativeSetPathable": 0x6F1F6C60,
    "NativeDeformCrater": 0x6F1F8B00,
    "NativeDeformRandom": 0x6F1F8B60,
    "NativeDeformRipple": 0x6F1F8BC0,
    "NativeDeformWave": 0x6F1F8C60,
    "NativeDeformStop": 0x6F1F8C40,
    "NativeDeformStopAll": 0x6F1F8C50,
    "NativeGetWidgetLife": 0x6F1E6730,
    "NativeGetWidgetX": 0x6F1E6760,
    "NativeGetWidgetY": 0x6F1E67A0,
    "NativeSetWidgetLife": 0x6F1F7DB0,
    "EvalCrater": 0x6F7707D0,
    "EvalWave": 0x6F770920,
    "EvalRandom": 0x6F770C20,
    "EvalRipple": 0x6F770DD0,
    "CornerOf": 0x6F7231A0,
    "WorldClamp": 0x6F02F150,
    "FToI": 0x6F052F30,
    "VT": {"CWidget": 0x6FA49F4C, "CUnit": 0x6FA4A704, "CDestructable": 0x6FA4FFBC, "CItem": 0x6FA4A2EC},
}

# 替身登记：(地址, 参数个数=被调真实体尾部 ret n 的 n//4（裸 ret=0；逐一按字节核过）, 说明)。
#   另：块收集 FUN_6f722b90（见 _install_stubs）与 Widget 句柄解析门 FUN_6f1d17d0（见 _install_resolver）、
#   tile 加表体 FUN_6f713e40（ret 4→1；不加表）。
#   全部为「记录桩」或「脚本化输入」，不替代被测算式。
STUBS = {
    0x6F199400: (0, "全局 RNG FUN_6f199400：脚本化原始返回值（E-0269 在库，本窗不重测 RNG 核）"),
    0x6F14D8B0: (0, "修饰键态 FUN_6f14d8b0(ecx)：GetKeyState 包装，脚本化 0/1"),
    0x6F742890: (2, "角点通知 FUN_6f742890(terrain,key,flags)：记录桩（渲染块脏位/子系统通知边界）"),
    0x6F742250: (1, "块后处理 FUN_6f742250(mgr,list)：记录桩"),
    0x6F723780: (5, "过渡刷新 FUN_6f723780(rec,arr,n,a,b)：记录桩"),
    0x6F741C10: (2, "包围盒通知 FUN_6f741c10(mgr,list,pA)：记录桩"),
    0x6F740E00: (1, "形变矩形通知 FUN_6f740e00(terrain,&rect)：记录桩"),
    0x6F741570: (1, "世界矩形通知 FUN_6f741570(terrain,&rect)：记录桩"),
    0x6F75E0C0: (2, "子系统矩形通知 FUN_6f75e0c0(obj,0,&rect)：记录桩"),
    0x6F75DC10: (2, "子系统角点通知 FUN_6f75dc10(obj,col,row)：记录桩"),
    0x6F757910: (1, "子系统包围盒通知 FUN_6f757910(obj,&rect)：记录桩"),
    0x6F108E10: (4, "属性修正链 FUN_6f108e10(game,&out,obj,&a,b)：*out=1.0f（无修正器；E-0240/E-0255 域）"),
    0x6F108E40: (3, "属性修正链 FUN_6f108e40(game,obj,&a,&b)：记录桩（FUN_6f10d7e0 尾调；E-0240 域）"),
    0x6F10E820: (3, "差报分发 FUN_6f10e820(stat,&old,0)：记录桩（E-0240 域）"),
    0x6F6337A0: (0, "生命变化事件 FUN_6f6337a0(this)：记录桩（键 0xd01e6，E-0240 域）"),
    0x6F6A3BB0: (0, "造物致死处理 FUN_6f6a3bb0(this)：记录桩（死亡域归 E-0247 承接面）"),
    0x6F63A1F0: (1, "物品致死处理 FUN_6f63a1f0(this,x)：记录桩（E-0309 已录为销毁体）"),
}

RECORD = [0x6F722B90, 0x6F742890, 0x6F742250, 0x6F723780, 0x6F741C10, 0x6F740E00,
          0x6F741570, 0x6F75E0C0, 0x6F75DC10, 0x6F757910, 0x6F10E820, 0x6F6337A0, 0x6F6A3BB0, 0x6F63A1F0]
SCRIPTED = (0x6F199400, 0x6F14D8B0)


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


class Rig:
    """合成世界 + 记录桩。w,h = CTerrain+0xb4/+0xb8（格数），角点 (w+1)×(h+1)。"""

    VAR_TABLE = [(0, 5), (1, 3), (2, 2), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]   # 合成权重表（value, weight）
    VAR_COUNT = 8

    def __init__(self, w=15, h=11, ox=-1024.0, oy=-768.0, install_stubs=True):
        self.m = Machine(GAME_DLL)
        m = self.m
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        m.install_msvcr_math()
        self.sizes = {}
        self.log = []            # (addr, [stack args], ecx, edx)
        self.script = {0x6F199400: [], 0x6F14D8B0: []}
        self.script_default = 0
        self.rand_seq = []
        self.rand_default = 0       # CRT rand() 的脚本化缺省返回值（默认变化抽取的输入）
        self.w, self.h = w, h
        self.ox, self.oy = ox, oy
        self.handle_map = {}
        self.widgets = []
        self.resolver_log = []
        self.fake_block = 0
        self._install_storm()
        self._run_static_inits()
        self._build_terrain()
        self._build_pathing()
        self._build_handles()
        if install_stubs:
            self._install_stubs()
            self._install_resolver()

    def _install_resolver(self):
        """Widget 句柄解析门 FUN_6f1d17d0(ecx=句柄) 的替身：E-0211/E-0240 域（句柄表+会话域门+引用计数）。
        句柄 0 → 0（与真体一致）；合成句柄 → 登记的对象指针；未登记 → 0。"""
        m = self.m

        def resolve(mm, ab):
            h = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            self.resolver_log.append(h)
            return 0, self.handle_map.get(h, 0)

        m.add_func_hook(0x6F1D17D0, resolve)
        # 四类未知 tile 加表体（FUN_6f713e40 读 tile 数据库）：替身=不加表
        m.add_func_hook(0x6F713E40, lambda mm, ab: (1, 0))

    # ------------------------------------------------------------------
    # Storm 分配器替身（引擎分配器；非被测算式）
    # ------------------------------------------------------------------
    def _install_storm(self):
        m = self.m
        sizes = self.sizes

        def s_alloc(mm, ab):
            size = mm.r32(ab)
            p = mm.alloc(size)
            sizes[p] = size
            return 4, p

        def s_free(mm, ab):
            sizes.pop(mm.r32(ab), None)
            return 4, 0

        def s_realloc(mm, ab):
            ptr, size = mm.r32(ab, 2)
            new = mm.alloc(size)
            if ptr and ptr in sizes:
                n = min(sizes[ptr], size)
                if n:
                    mm.w(new, mm.r(ptr, n))
            sizes[new] = size
            return 5, new

        m.set_import(("Storm.dll", "#401"), s_alloc)
        m.set_import(("Storm.dll", "#403"), s_free)
        m.set_import(("Storm.dll", "#405"), s_realloc)

        def imp_rand(mm, ab):
            v = self.rand_seq.pop(0) if self.rand_seq else self.rand_default
            return 0, v

        m.set_import(("MSVCR120.dll", "rand"), imp_rand)

        # CRT 内存原语（cdecl：调用方清栈，argc=0）
        def imp_memset(mm, ab):
            dst, val, n = mm.r32(ab, 3)
            if n:
                mm.w(dst, bytes([val & 0xFF]) * n)
            return 0, dst

        def imp_memcpy(mm, ab):
            dst, src, n = mm.r32(ab, 3)
            if n:
                mm.w(dst, mm.r(src, n))
            return 0, dst

        def imp_memcmp(mm, ab):
            a, b, n = mm.r32(ab, 3)
            x, y = mm.r(a, n), mm.r(b, n)
            if x == y:
                return 0, 0
            k = next(i for i in range(n) if x[i] != y[i])
            return 0, (1 if x[k] > y[k] else 0xFFFFFFFF)

        m.set_import(("MSVCR120.dll", "memset"), imp_memset)
        m.set_import(("MSVCR120.dll", "memcpy"), imp_memcpy)
        m.set_import(("MSVCR120.dll", "memcmp"), imp_memcmp)
        # CRT 浮点「非精确」异常处理（FUN_6f7712e0 转整型非精确时经 FUN_6f77147d 调入；屏蔽态直返；先例 e0306b/e0297 rig）
        m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))

    # ------------------------------------------------------------------
    # CTerrain 合成：角点表、tile 表、默认变化表、JASS 域矩形
    # ------------------------------------------------------------------
    def _build_terrain(self):
        m = self.m
        w, h = self.w, self.h
        t = m.alloc(0x22F0)
        self.terrain = t
        m.w32(A["CTerrain"], t)
        m.w32(t + 0xB4, w, h, (w + 1) * 4, (h + 1) * 4)   # +0xb4/+0xb8 格数（W/H）；+0xbc/+0xc0 四分之一格界（32 单位）
        m.wf(t + 0xC4, self.oy, self.ox)          # +0xc4 origin y，+0xc8 origin x
        n = (w + 1) * (h + 1)
        tab = m.alloc(n * 0x1C)
        self.corners = tab
        m.w32(t + 0xE4, tab)
        self.tiles = [("Ldrt", 0), ("Ldro", 1), ("VGrp", 2), ("NotH", 3)]   # (JASS fourCC, index)
        self.tile_table = m.alloc(16 * 16)
        m.w32(t + 0xF0, len(self.tiles))
        m.w32(t + 0xF4, self.tile_table)
        for i, (cc, _) in enumerate(self.tiles):
            m.w32(self.tile_table + 16 * i, fourcc_engine(cc))
        # 默认变化权重表：内联数组对象 mgr+0xa0（FUN_6f71c800：add ecx,0xa0 → FUN_6f7011a0 读 [ecx+4] 计数、[ecx+8] 数据；
        # 条目 {value, weight} 步 8；计数 ≤0 → 恒 0）。运行期内容由地图装载填（本窗未取，合成 8 项）。
        vt = m.alloc(8 * 8)
        m.w32(t + 0xA0, 0, self.VAR_COUNT, vt)       # +0xa0 保留字（未读）、+0xa4 计数、+0xa8 数据指针
        self.var_table = list(self.VAR_TABLE)
        for k, (val, wt) in enumerate(self.var_table):
            m.w32(vt + 8 * k, val, wt)
        self.var_data = vt
        # JASS 域对象：+0x6c minX，+0x70 minY，+0x74 maxX，+0x78 maxY
        dom = m.alloc(0x100)
        m.w32(A["JassDomain"], dom)
        m.wf(dom + 0x6C, self.ox, self.oy, self.ox + 128.0 * w, self.oy + 128.0 * h)
        self.domain = dom

    def set_corner(self, col, row, tile=0, var=0, level=2, r=None, flags=0, x9=None, y9=None, key=None, b3=0):
        """写一条角点记录（0x1cB）：+0 打包(x9<<23|y9<<14|z9)，+4 格键，+8 tile|var<<8|level<<16|b3<<24，+0xc 旗。
        x9/y9 = (世界坐标+32768)/128（X/Y 解码式反推：X=f32((rec0>>9)&0x7fc000|0x47800000)−98304）；
        z9 占 bits 0..8（bits 9..13 须为零，否则 Y 解码被污染）；z = z9/4 − 2048。"""
        m = self.m
        idx = (self.w + 1) * row + col
        rec = self.corners + 0x1C * idx
        x = self.ox + 128.0 * col
        y = self.oy + 128.0 * row
        x9 = int((x + 32768.0) // 128.0) if x9 is None else x9
        y9 = int((y + 32768.0) // 128.0) if y9 is None else y9
        r = 128 if r is None else r
        assert 0 <= r < 512 and 0 <= x9 < 512 and 0 <= y9 < 512, (r, x9, y9)
        m.w32(rec, (x9 << 23) | (y9 << 14) | (r & 0x1FF), idx if key is None else key,
              (tile & 0xF) | ((var & 0x1F) << 8) | ((level & 0xF) << 16) | ((b3 & 0xFF) << 24), flags, 0, 0, 0)
        return rec

    def corner(self, col, row):
        return self.corners + 0x1C * ((self.w + 1) * row + col)

    # ------------------------------------------------------------------
    # 路径图合成：[game+0x24c]=pf；pf+0x1c=描述体{+0x28 cells,+0x3c W,+0x40 H,+0x78 节点表}
    # ------------------------------------------------------------------
    def _build_pathing(self):
        m = self.m
        self.pw, self.ph = self.w * 4, self.h * 4          # 32 单位/格：每 tile 4×4
        game = m.alloc(0x400)
        pf = m.alloc(0x200)
        desc = m.alloc(0x100)
        cells = m.alloc(self.pw * self.ph * 4)
        nodes = m.alloc(8 * 16)
        self.game, self.pf, self.pf_desc, self.pf_cells, self.pf_nodes = game, pf, desc, cells, nodes
        m.w32(A["Game"], game)
        m.w32(game + 0x24C, pf)
        m.w32(pf + 0x1C, desc)
        m.w32(desc + 0x28, cells, 0, 0, 0)
        m.w32(desc + 0x3C, self.pw, self.ph)
        m.w32(desc + 0x78, nodes)
        for i in range(self.pw * self.ph):
            m.w32(cells + 4 * i, 0x00FFFFFF)               # 高字节 0=全通行；低 24=0xffffff 无链
        for i in range(16):
            m.w32(nodes + 8 * i, 0xFFFFFFFF, 0)

    def cell(self, col, row):
        return self.pf_cells + 4 * (self.pw * row + col)

    # ------------------------------------------------------------------
    # 句柄表（FUN_6f037350）：[0x6fbe40a8]→{+0xc 表A,+0x1c 容量}；表项 8B{-2 标记, 对象}；[obj+0x18]==句柄
    # ------------------------------------------------------------------
    def _build_handles(self):
        m = self.m
        ht = m.alloc(0x80)
        self.ht = ht
        m.w32(A["HandleTable"], ht)
        self.h_cap = 4096                              # 容量：Q4 合成对象多（每个 Widget 占 3 个句柄），超出容量的下标查表得 0
        self.h_table = m.alloc(8 * self.h_cap)
        m.w32(ht + 0x0C, self.h_table)
        m.w32(ht + 0x1C, self.h_cap)
        self.h_next = 1

    def add_handle(self, obj):
        m = self.m
        h = self.h_next
        self.h_next += 1
        m.w32(self.h_table + 8 * h, 0xFFFFFFFE, obj)
        m.w32(obj + 0x18, h)
        return h

    # ------------------------------------------------------------------
    # 替身
    # ------------------------------------------------------------------
    def _install_stubs(self):
        m = self.m
        for addr, (argc, _why) in STUBS.items():
            m.add_func_hook(addr, self._make_stub(addr, argc))
        # 块收集替身：合成 1 个假块（0x94B）写入调用方的块表 {+0 容量,+4 计数,+8 数据}，供刷后尾段 `|= 8` 与 FUN_6f742250 消费
        def collect(mm, ab):
            idx, lst, margin = mm.r32(ab, 3)       # FUN_6f722b90(mgr, idx, list, margin)
            self.log.append((0x6F722B90, [idx, lst, margin], 0, 0))
            if mm.r32(lst + 4) == 0:
                if not self.fake_block:
                    self.fake_block = mm.alloc(0x94)
                    self.fake_arr = mm.alloc(4)
                mm.w32(self.fake_arr, self.fake_block)
                mm.w32(lst, 1, 1, self.fake_arr, 0)
            return 3, 0

        m.add_func_hook(0x6F722B90, collect)

    def _make_stub(self, addr, argc):
        def stub(mm, ab):
            args = mm.r32(ab, argc) if argc else []
            ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            self.log.append((addr, args, ecx, edx))
            ret = 0
            if addr == 0x6F108E10:
                mm.wf(args[0], 1.0)
            if addr in SCRIPTED:
                seq = self.script[addr]
                ret = seq.pop(0) if seq else self.script_default
            return argc, ret
        return stub

    def set_key(self, v):
        self.script[0x6F14D8B0] = [v]

    # ------------------------------------------------------------------
    # CRT 静态初始化体（真字节）：浮点常数槽经 FUN_6f053b90(int→f32) 建立
    # ------------------------------------------------------------------
    STATIC_INITS = [  # (全局槽, 初始化体入口, 期望值)
        (0x6FBB81D4, 0x6F001A30, 0.0),    # JASS real 零
        (0x6FBB81D0, 0x6F001D7E, -1.0),
        (0x6FBB81D8, 0x6F001B30, 1.0),
        (0x6FBB81DC, 0x6F001BE0, 2.0),
        (0x6FBB81E0, 0x6F001C30, 3.0),
        (0x6FBB8238, 0x6F001C20, 32.0),   # 地图钳制边距 M（FUN_6f02f150）
    ]

    def _run_static_inits(self):
        m = self.m
        self.static_init_ok = []
        for slot, entry, want in self.STATIC_INITS:
            m.call(entry)
            got = m.rf(slot)
            self.static_init_ok.append((slot, entry, f2u(got), got == want))

    # ------------------------------------------------------------------
    # Widget 合成对象（真虚表；字段按 ctor 读数）
    # ------------------------------------------------------------------
    def make_widget(self, kind, life=100.0, lo=0.0, hi=1000.0, pos=None):
        """返回 (对象指针, 句柄)。pos=(agent_x, agent_y) 为位置代理对象的 provider 域坐标。"""
        m = self.m
        vt = A["VT"][kind]
        if kind == "CWidget":
            obj = m.alloc(0x40)
            m.w32(obj, vt)
            return obj, self.add_handle(obj)
        if kind == "CUnit":
            obj = m.alloc(0x300)
            m.w32(obj, vt)
            stat = m.alloc(0x100)                      # 生命 stat 块：+0x78 当前、+0x7c、+0x80 lo、+0x84 hi
            m.w32(stat + 0x18, self.h_next)            # FUN_6f037350 校验 [obj+0x18]==句柄
            m.wf(stat + 0x78, life, 0.0, lo, hi)
            h = self.add_handle(stat)
            m.w32(obj + 0x98 + 8, h, h)                # unit+0x98 生命 provider{+8 idx,+0xc 句柄}
            agent = m.alloc(0x100)                     # 位置代理：+0x78..+0x84
            m.w32(agent + 0x18, self.h_next)
            m.wf(agent + 0x78, pos[0] if pos else 0.0, pos[1] if pos else 0.0, 0.0, 0.0)
            h2 = self.add_handle(agent)
            m.w32(obj + 0x164 + 8, h2, h2)             # unit+0x164 位置 provider
            m.w32(obj + 0x164, 0x6F98B2EC)             # Position 虚表（ctor 读数；此处仅标识）
            self.widgets.append((obj, kind, stat, agent))
            return obj, self._widget_handle(obj)
        if kind == "CDestructable":
            obj = m.alloc(0x100)
            m.w32(obj, vt)
            m.wf(obj + 0x58, 0.0, 1.0)
            m.w32(obj + 0x60, 0x6F995708)              # FloatMiniB{+4 值,+8 lo,+0xc hi}
            m.wf(obj + 0x64, life, lo, hi)
            m.w32(obj + 0x70, 0x6F98B2EC)              # Position{+4 0,+8 idx,+0xc 句柄}
            m.wf(obj + 0x74, 0.0)
            agent = m.alloc(0x100)
            m.w32(agent + 0x18, self.h_next)
            m.wf(agent + 0x78, pos[0] if pos else 0.0, pos[1] if pos else 0.0, 0.0, 0.0)
            h2 = self.add_handle(agent)
            m.w32(obj + 0x78, h2, h2)
            self.widgets.append((obj, kind, None, agent))
            return obj, self._widget_handle(obj)
        if kind == "CItem":
            obj = m.alloc(0xC0)
            m.w32(obj, vt)
            m.wf(obj + 0x50, 0.0)
            m.w32(obj + 0x54, 0x6F995708)
            m.wf(obj + 0x58, life, lo, hi)
            m.w32(obj + 0x64, 0x6F98B2EC)
            m.wf(obj + 0x68, 0.0)
            agent = m.alloc(0x100)
            m.w32(agent + 0x18, self.h_next)
            m.wf(agent + 0x78, pos[0] if pos else 0.0, pos[1] if pos else 0.0, 0.0, 0.0)
            h2 = self.add_handle(agent)
            m.w32(obj + 0x6C, h2, h2)
            self.widgets.append((obj, kind, None, agent))
            return obj, self._widget_handle(obj)
        raise ValueError(kind)

    def _widget_handle(self, obj):
        """widget 句柄（JASS handle）：登记进解析替身表。"""
        self.handle_map[self.h_next] = obj
        return self.add_handle(obj)

    # ------------------------------------------------------------------
    def call(self, entry, args=(), ecx=None, edx=None):
        eax, esp = self.m.call(entry, args=args, ecx=ecx, edx=edx)
        return eax

    def read_entry(self, i):
        """形变管理器第 i 条（0x78B）字段字典。+0x24=x 中心、+0x28=y 中心（求值体 FUN_6f73f7a0：X−[+0x24]、Y−[+0x28]）。"""
        m = self.m
        dm = m.r32(self.terrain + 0x790)
        e = m.r32(dm + 8) + 0x78 * i
        v = m.r32(e, 0x78 // 4)
        return {
            "handle": v[0], "active": v[1], "permanent": v[2], "negTotal": v[3],
            "rowA": v[4], "colA": v[5], "rowB": v[6], "colB": v[7],
            "flag": v[8], "cx": u2f(v[9]), "cy": u2f(v[10]), "half": u2f(v[11]), "eval": v[12],
            "maxLoops": v[13], "loops": v[14], "total": v[15], "start": v[16], "interval": v[17],
            "lastUpdate": v[18], "keys_n": v[19], "keys_ptr": v[21], "stopping": v[23],
            "fadeDur": v[24], "fadeStart": v[25], "cap": v[26], "count": v[27], "data": v[28], "gran": v[29],
            "keys": [u2f(x) for x in m.r32(m.r32(e + 0x54), v[19])] if v[19] else [],
            "grid": [u2f(x) for x in m.r32(v[28], v[27])] if v[27] else [],
        }

    def deform_count(self):
        return self.m.r32(self.m.r32(self.terrain + 0x790) + 4)


def fourcc_engine(jass_cc):
    """JASS fourCC（首字符在最高字节）→ 引擎内字节序（native 入口 bswap 后的值）。"""
    v = 0
    for ch in jass_cc:
        v = (v << 8) | ord(ch)
    return int.from_bytes(struct.pack("<I", v), "big")
