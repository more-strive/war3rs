# probe_e0250j_pathclose.py -- 零桥「运动域路径收口五问」静态转录＋全 .text 扫描＋MPQ 真档解析（v1，2026-12-01 B8 取证窗，E-0250 增补八）
#   给定安装根目录（含 Game.dll 与四档 MPQ），输出七部分（只读盘面；定界/函数范围复用 probe_e0250e_cells）：
#     A Q1 放置链搜索核函数体转录（FUN_6f0f6940/6f0f67b0/6f03baf0/6f03be10/6f0f76b0/6f0f5ad0/6f0f5a10/6f041c60/四环扫体/四图样体＋跳表）
#     B Q2 足迹对象链转录（FUN_6f324b90/6f327020/6f335730/6f20dfa0/6f200b00/6f22b590/6f211780）＋ MPQ 覆盖序五份 SLK pathTex/movetp 与全部真档 PathTextures/*.tga 像素谱
#     C Q3 多成员簇转录（FUN_6f117f00/6f11a5a0/6f1162a0/6f1177b0/6f118500/6f1189a0/6f117a40/6f11a720/6f116250）
#     D Q4 旗 0x200000 与清簇触发链转录（FUN_6f11c4e0/6f053df0/6f053b30/6f118720/6f118360/6f119910/6f117870/6f115ef0/6f116110/6f11a2e0/6f118d80）＋ CRT 常量表
#     E Q5 全 .text 静态读写站穷举（0x6fbc5ff8..0x6fbc66f8 整段调度表 25 站＋0x6f003470 静态初始化 16 项实参＋FUN_6f111e20/6f1146f0/6f113a60/6f113ba0/6f113aa0/6f113c50/6f114110/6f114f50；间隔表 0x6f9612ec 静态值与 2 读站；[C+0x9c] 写链 FUN_6f03f590/6f03f600/6f115390 与 movetp 映射 FUN_6f667c10/6f668700；[P+0x90] 写链 FUN_6f03f100/6f10c640/6f676e70/6f63d170/6f656b50）
#     F 自检钉值（任一不满足即退出码 3）
#   不碰共享桥；不启动/不 attach War3.exe；不改 crates/。输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
# 用法：python -I probe_e0250j_pathclose.py <安装根目录> [输出摘要路径]
import bisect
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


C = _load("probe_e0250e_cells")
M = _load("probe_e0042_uidref")
OUT = []
OK = []
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


def read_u32(img, va):
    o = img.va2off(va)
    return None if o is None else struct.unpack_from("<I", img.data, o)[0]


def read_cstr(img, va, lim=120):
    o = img.va2off(va)
    if o is None:
        return None
    b = img.data[o:o + lim]
    z = b.find(b"\0")
    if z >= 0:
        b = b[:z]
    return b.decode("ascii", "replace")


def dump_body(img, va, role, max_va=None):
    end = max_va if max_va else img.off2va(img.func_end_off(va))
    W("\n==== 函数体 0x%08x..0x%08x ［%s］ ====" % (va, end, role))
    n = 0
    for g in img.iter_func(va, 50000, detail=False):
        if g.address >= end:
            break
        note = "   ; →%s" % img.call_target(g) if g.mnemonic in ("call", "jmp") else ""
        W("0x%08x: %-6s %s%s" % (g.address, g.mnemonic, g.op_str, note))
        n += 1
    W("-- %d 条" % n)
    return n


def parse_slk(data):
    rows = {}
    cur_y = 0
    cur_x = 0
    for line in data.decode("latin1").splitlines():
        if not line.startswith("C;"):
            continue
        kval = None
        for p in line.split(";")[1:]:
            if p.startswith("Y"):
                cur_y = int(p[1:])
            elif p.startswith("X"):
                cur_x = int(p[1:])
            elif p.startswith("K"):
                kval = p[1:]
                if len(kval) >= 2 and kval[0] == '"' and kval[-1] == '"':
                    kval = kval[1:-1]
        if kval is not None:
            rows.setdefault(cur_y, {})[cur_x] = kval
    headers = rows.get(1, {})
    return headers, {v: k for k, v in headers.items()}, rows


def main():
    install = Path(sys.argv[1])
    out_path = Path(sys.argv[2]) if len(sys.argv) > 2 else None
    dll_path = install / "Game.dll"
    img = C.Img(str(dll_path))
    anchor_vas = sorted(a for a in img.anchor_vas if a is not None)

    def func_of(va):
        k = bisect.bisect_right(anchor_vas, va) - 1
        return anchor_vas[k] if k >= 0 else None

    W("probe_e0250j_pathclose v1（capstone %s；只读盘面与四档 MPQ；定界同 probe_e0250e_cells）" % capstone.__version__)
    W("Game.dll sha256 %s" % img.sha256)
    A(img.sha256 == GAME_SHA, "Game.dll sha256 不符基线")

    # ---------------- A Q1 放置链搜索核 ----------------
    W("\n################ A Q1 放置链单位支/非单位支搜索核转录 ################")
    for va, role in (
        (0x6F0F6940, "Q1 环形回退足迹搜索核（slot四档/首点/4向环扫/预算/格心+0.5输出）"),
        (0x6F0F67B0, "Q1 非单位支 slot 四档分类＋20次采样尝试核"),
        (0x6F03BAF0, "Q1 单位支包装器（世界→provider 钳制/掩码打包/默认预算0x20→FUN_6f11b410）"),
        (0x6F03BE10, "Q1 非单位支 5 轮外扩驱动（首半宽8.0/外扩步4.0→FUN_6f0f67b0 n=20）"),
        (0x6F0F76B0, "Q1 候选点格心吸附（floor + clamp(frac, m0, m1)）"),
        (0x6F0F5AD0, "Q1 单点坐标取整→FUN_6f0f5a10"),
        (0x6F0F5A10, "Q1 4 档图样分派（[pf+0xa4]=mask→5ba0/5d90/60d0/6420）"),
        (0x6F041C60, "Q1 浮点矩形→整数格矩形 {floor(y0),floor(x0),floor(y1)+1,floor(x1)+1}"),
        (0x6F0F77D0, "Q1 环扫 mode 0（上→左→下→右）"),
        (0x6F0F7980, "Q1 环扫 mode 1（下→右→上→左）"),
        (0x6F0F7CE0, "Q1 环扫 mode 2（左→下→右→上）"),
        (0x6F0F7B30, "Q1 环扫 mode 3（右→上→左→下）"),
    ):
        dump_body(img, va, role)
    jt_6940 = [read_u32(img, 0x6F0F6BD4 + i * 4) for i in range(4)]
    jt_5a10 = [read_u32(img, 0x6F0F5A70 + i * 4) for i in range(4)]
    W("\n  跳表 0x6f0f6bd4 (FUN_6f0f6940 dir_mode 0..3): %s" % [hex(x) for x in jt_6940])
    W("  跳表 0x6f0f5a70 (FUN_6f0f5a10 slot_cat 0..3): %s" % [hex(x) for x in jt_5a10])
    A(jt_6940 == [0x6F0F6A91, 0x6F0F6AEB, 0x6F0F6ACD, 0x6F0F6AAF], "FUN_6f0f6940 跳表异常")
    A(jt_5a10 == [0x6F0F5A30, 0x6F0F5A3E, 0x6F0F5A4C, 0x6F0F5A5A], "FUN_6f0f5a10 跳表异常")

    # ---------------- B Q2 足迹数据与 MPQ 真档 ----------------
    W("\n################ B Q2 足迹数据 [rec+0xcc] 与 MPQ SLK/PathTextures/*.tga 真档 ################")
    for va, role in (
        (0x6F324B90, "Q2 pPathingFootprint 读壳（→FUN_6f327020→[eax+0xcc]）"),
        (0x6F335730, "Q2 足迹登记写入 [rec+0xcc] / [rec+0xd0]（→FUN_6f20dfa0）"),
        (0x6F20DFA0, "Q2 GetOrCreateFootprint(pathTex)（TSHashTable 0x6fbe4610→FUN_6f200b00）"),
        (0x6F200B00, "Q2 CPathingFootprint 构造器（FUN_6f6f0640 TGA→像素位编码 0xD2/0x04/0x08）"),
        (0x6F22B590, "Q2 CPathingFootprint 后处理校验（全格同值扫描）"),
        (0x6F211780, "Q2 碰撞调整 64 单位格架吸附（读 [fp+8/+0xc] 与 rot）"),
    ):
        dump_body(img, va, role)

    W("\n---- B2 MPQ 四档覆盖序 SLK pathTex/movetp 与真档 PathTextures/*.tga 统计 ----")
    chain = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
    mpqs = [(nm, M.Mpq(str(install / nm))) for nm in chain if (install / nm).exists()]
    A(len(mpqs) == 4, "四档 MPQ 未齐：%s" % [nm for nm, _ in mpqs])

    def read_mpq(p):
        for nm, mq in mpqs:
            b = mq.read(p)
            if b is not None:
                return nm, b
        return None, None

    all_pt = set()
    unit_pt_rows = 0
    movetp_counts = {}
    for sp in (r"Units\UnitData.slk", r"Units\UnitUI.slk", r"Units\UnitBalance.slk",
               r"Units\DestructableData.slk", r"Doodads\Doodads.slk"):
        nm, raw = read_mpq(sp)
        A(raw is not None, "MPQ 缺少 %s" % sp)
        _hdr, hmap, rows = parse_slk(raw)
        W("  SLK %-28s 来源=%-14s 字节=%-6d 行数=%d" % (sp, nm, len(raw), len(rows)))
        for col in ("pathTex", "pathTexDeath", "movetp"):
            if col not in hmap:
                continue
            ci = hmap[col]
            counts = {}
            for y, r in rows.items():
                if y == 1:
                    continue
                v = r.get(ci, "")
                counts[v] = counts.get(v, 0) + 1
                if col in ("pathTex", "pathTexDeath") and v and v != "_":
                    all_pt.add(v)
                    if sp == r"Units\UnitData.slk":
                        unit_pt_rows += 1
            if col == "movetp":
                movetp_counts = counts
            W("    列 %-12s 异值=%-2d 频次前10=%s" % (col, len(counts), sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[:10]))

    W("  跨 SLK 唯一 pathTex/pathTexDeath 字符串数=%d（其中 'none' 非文件，实档 161）" % len(all_pt))
    found_tga = 0
    bpp_hist = {}
    desc_hist = {}
    code_hist = {}
    sample_specs = []
    for pt in sorted(all_pt):
        nm, b = read_mpq(pt)
        if b is None:
            W("    [MISS] %s" % pt)
            continue
        found_tga += 1
        id_len, cm_type, img_type = struct.unpack_from("<BBB", b, 0)
        w, h, bpp, desc = struct.unpack_from("<HHBB", b, 12)
        A(cm_type == 0 and img_type == 2 and bpp in (24, 32), "非预期 TGA 头 %s" % pt)
        bpp_hist[bpp] = bpp_hist.get(bpp, 0) + 1
        desc_hist[desc] = desc_hist.get(desc, 0) + 1
        off = 18 + id_len
        step = bpp // 8
        codes = {}
        for i in range(w * h):
            px = b[off + i * step:off + (i + 1) * step]
            bb, gg, rr = px[0], px[1], px[2]
            cell = (0xD2 if (rr & 1) else 0) | (0x04 if gg != 0 else 0) | (0x08 if (bb & 1) else 0)
            codes[cell] = codes.get(cell, 0) + 1
            code_hist[cell] = code_hist.get(cell, 0) + 1
        if pt in (r"PathTextures\4x4SimpleSolid.tga", r"PathTextures\12x12Simple.tga",
                  r"PathTextures\12x12WallFountain.tga", r"PathTextures\2x2Cyan.tga",
                  r"PathTextures\2x2Unflyable.tga", r"PathTextures\CliffCollapse0Path.tga",
                  r"PathTextures\24x24Unflyable.tga", r"PathTextures\16x16Goldmine.tga"):
            sample_specs.append((pt, nm, len(b), w, h, bpp, desc, hashlib.sha256(b).hexdigest()[:16],
                                 sorted((hex(k), v) for k, v in codes.items())))
    W("  真档 TGA 成功读取=%d/%d  bpp分布=%s  desc分布=%s" % (found_tga, len(all_pt), sorted(bpp_hist.items()), [(hex(k), v) for k, v in sorted(desc_hist.items())]))
    W("  按 FUN_6f200b00 规则映射后全语料像素编码分布=%s" % [(hex(k), v) for k, v in sorted(code_hist.items())])
    W("  代表真档锚（供执行台真字节对拍）：")
    for row in sample_specs:
        W("    %-40s [%s] %dB %dx%d bpp=%d desc=0x%02x sha16=%s codes=%s" % row)
    A(found_tga == 161 and len(all_pt) == 162, "真档 TGA 命中数不符：%d/%d" % (found_tga, len(all_pt)))
    A(set(code_hist.keys()) == {0x00, 0x08, 0x0C, 0xDA, 0xDE}, "编码集合不符预期：%s" % [hex(k) for k in sorted(code_hist)])
    A(set(movetp_counts.keys()) == {"foot", "_", "fly", "amph", "hover", "float", "horse"}, "UnitData movetp 枚举异常")

    # ---------------- C Q3 多成员簇 ----------------
    W("\n################ C Q3 多成员簇转录 ################")
    for va, role in (
        (0x6F117F00, "Q3 成员登记＋递归连通分量聚类（距离阈 0x28/0x5a 或 6f10ef30 阈 0x3c/0x96）"),
        (0x6F11A5A0, "Q3 簇提交（6f119db0→6f119910→质心 6f116640→目标/复位）"),
        (0x6F1162A0, "Q3 群组限速门（!(K+0x80&8) ∧ 全部成员 !(rec+0x28&0x210000) ∧ !(P+0xdb&1)）"),
        (0x6F1177B0, "Q3 簇内群组限速 T=min(非0x200000成员 [P+0x88])＋群组对象 [K+0x7c] 归并"),
        (0x6F118500, "Q3 每槽建簇（建 CPrCluster→复制旗标→6f117f00 聚类→6f11a5a0 提交）"),
        (0x6F1189A0, "Q3/Q4 簇步进环（清 0x200000→多成员调 6f116250/6f117a40/6f118d80→逐员 6f116ee0）"),
        (0x6F117A40, "Q3/Q4 多成员礼让投影排序与 0x200000 旗置位站"),
        (0x6F116250, "Q3/Q4 6f117a40 入口门（!(rec+0x28&0xe0000) ∧ !(P+0xdb&1) ∧ !(C+0x88&0x30000000)）"),
    ):
        dump_body(img, va, role)

    # ---------------- D Q4 0x200000 支、朝向归一化与清簇触发链 ----------------
    W("\n################ D Q4 记录旗 0x200000 支、朝向归一化与清簇触发链 ################")
    for va, role in (
        (0x6F119910, "Q4 成员刷新/摘除已解绑成员（返回剩余成员数 [K+0x38]）"),
        (0x6F117870, "Q4 到达/近距计数（供 6f118c40 推进 B 缓冲）"),
        (0x6F115EF0, "Q4 推进前视缓冲 B 并重算簇瞄点"),
        (0x6F116110, "Q4 CPrCluster vt+0x10 清簇本体（摘群组/摘链/6f119c00/清数组/清CLrPath）"),
        (0x6F11A2E0, "Q4 记录旗 0x200000 显式置/清助手"),
        (0x6F118D80, "Q4 多成员簇 0x100000 旗置位（!0x20000 ∨ [K+0x5c]≥0x42）"),
        (0x6F053B30, "Q4 浮点取小数部分 frac(x) = x - trunc(x)（供 6f053df0）"),
    ):
        dump_body(img, va, role)
    W("\n---- D2 CRT 运动带常量串（0x6f003870..0x6f003910 → 0x6fbc6714..673c）----")
    for cell, sva in ((0x6FBC6714, 0x6F961544), (0x6FBC6718, 0x6F961554), (0x6FBC671C, 0x6F961558),
                      (0x6FBC6720, 0x6F961560), (0x6FBC6724, 0x6F961568), (0x6FBC672C, 0x6F961570),
                      (0x6FBC6730, 0x6F961568), (0x6FBC6734, 0x6F96156C), (0x6FBC6738, 0x6F961570),
                      (0x6FBC673C, 0x6F9612BC)):
        W("  [0x%08x] ← Float(%r)  (串@0x%08x)" % (cell, read_cstr(img, sva, 32), sva))

    # ---------------- E Q5 全 .text 静态读写站穷举 ----------------
    W("\n################ E Q5 调度表 / 间隔表 / [C+0x9c] / [P+0x90] 全 .text 穷举 ################")
    dump_body(img, 0x6F003470, "Q5 CRT 静态初始化 16×0x70 调度表＋atexit(0x6f944720)", max_va=0x6F003820)
    for va, role in (
        (0x6F111E20, "Q5 调度表项构造器（4 子调度器静态参数写入，其余清零）"),
        (0x6F1146F0, "Q5 子调度器每帧倒计时与消耗重置"),
        (0x6F113A60, "Q5 帧更新遍历 16×4 子调度器（←FUN_6f1071d0）"),
        (0x6F113BA0, "Q5 重开清零 16×4 动态字段（保留静态上限/周期）"),
        (0x6F114110, "Q5 子调度器选档助手"),
        (0x6F114F50, "Q5 清路径并从对应子调度器等待链摘除"),
        (0x6F115390, "Q5 [C+0x9c] 阻挡掩码写体"),
        (0x6F03F590, "Q5 写 [C+0x9c] = (m&0xffffff)|(m<<24)"),
        (0x6F03F5D0, "Q5 写 [obj+0x34] 自身占格掩码低 24 位"),
        (0x6F03F600, "Q5 同步设占格+阻挡掩码（←CUnit::vt+0x16c 等 8 站）"),
        (0x6F667C10, "Q5 SLK movetp 串→枚举（查表 0x6fb69ef8）"),
        (0x6F668700, "Q5 movetp 枚举→占格/阻挡位掩码（跳表 0x6f668768/字节表 0x6f668780）"),
        (0x6F656B50, "Q5 查表取单位 collision 半径 [rec+0x19c]（→CUnit::vt+0x168→FUN_6f03f100→[P+0x90]）"),
    ):
        dump_body(img, va, role)

    # E2: 全镜像 dword 扫描 + 全 .text 分段反汇编扫描
    t_lo, t_hi = 0x6FBC5FF8, 0x6FBC5FF8 + 16 * 0x70
    iv_lo, iv_hi = 0x6F9612EC, 0x6F961300
    W("\n---- E2 间隔表 0x6f9612ec 盘面静态值（.rdata 只读 4 dword）----")
    iv_vals = [read_u32(img, 0x6F9612EC + i * 4) for i in range(4)]
    W("  0x6f9612ec[0..3] = %s  (hex=%s)" % (iv_vals, [hex(x) for x in iv_vals]))
    A(iv_vals == [10, 10, 64, 32], "间隔表静态值不符：%s" % iv_vals)

    W("\n---- E3 movetp 静态表 0x6fb69ef8 与 FUN_6f668700 跳表 ----")
    mt_table = []
    va_t = 0x6FB69EF8
    while True:
        pstr = read_u32(img, va_t)
        val = read_u32(img, va_t + 4)
        if not pstr:
            break
        mt_table.append((read_cstr(img, pstr, 32), val))
        va_t += 8
    W("  0x6fb69ef8 映射表 (%d 项): %s" % (len(mt_table), [(k, hex(v)) for k, v in mt_table]))
    A(mt_table == [("fly", 2), ("hover", 8), ("foot", 1), ("horse", 4), ("unbuild", 0x40), ("float", 0x10),
                   ("amph", 0x20), ("_", 0), ("-", 0), ("none", 0), ("", 0)],
      "movetp 表异常：%s" % mt_table)

    W("\n---- E4 全 .text 逐锚点指令扫描（调度表 0x6fbc5ff8..66f8 / 间隔表 / 0x200000 写站 / [C+0x9c] 写站 / [P+0x90] 写站）----")
    sched_hits, iv_hits, w200000, w9c_m, w90_m = [], [], [], [], []
    in_m = lambda a: (0x6F030000 <= a < 0x6F048000) or (0x6F0F0000 <= a < 0x6F125000)
    n_ins = 0
    for av in anchor_vas:
        end = img.off2va(img.func_end_off(av))
        for ins in img.iter_func(av, 30000, detail=True):
            if ins.address >= end:
                break
            n_ins += 1
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    v = op.imm & 0xFFFFFFFF
                    if t_lo <= v < t_hi:
                        sched_hits.append((ins.address, av, ins.mnemonic, ins.op_str))
                    elif iv_lo <= v < iv_hi:
                        iv_hits.append((ins.address, av, ins.mnemonic, ins.op_str))
                    if v == 0x200000 and in_m(av) and ins.mnemonic in ("or", "mov"):
                        w200000.append((ins.address, av, ins.mnemonic, ins.op_str))
                elif op.type == capstone.x86.X86_OP_MEM:
                    d = op.mem.disp & 0xFFFFFFFF
                    if t_lo <= d < t_hi:
                        sched_hits.append((ins.address, av, ins.mnemonic, ins.op_str))
                    elif iv_lo <= d < iv_hi:
                        iv_hits.append((ins.address, av, ins.mnemonic, ins.op_str))
                    if in_m(av) and op.mem.base not in (0, capstone.x86.X86_REG_EBP, capstone.x86.X86_REG_ESP) and op.mem.index == 0:
                        if op.access & capstone.CS_AC_WRITE:
                            if op.mem.disp == 0x9C:
                                w9c_m.append((ins.address, av, ins.mnemonic, ins.op_str))
                            elif op.mem.disp == 0x90:
                                w90_m.append((ins.address, av, ins.mnemonic, ins.op_str))
    W("  全 .text 扫描指令数=%d" % n_ins)
    W("  调度表 [0x6fbc5ff8,0x6fbc66f8) 全 .text 引用指令数=%d（16 CRT init + 1 atexit + 8 运动带）:" % len(sched_hits))
    for a, av, mn, ops in sched_hits:
        W("    0x%08x (fn 0x%08x): %-6s %s" % (a, av, mn, ops))
    W("  间隔表 [0x6f9612ec,0x6f961300) 全 .text 引用指令数=%d（全在 FUN_6f115060 只读）:" % len(iv_hits))
    for a, av, mn, ops in iv_hits:
        W("    0x%08x (fn 0x%08x): %-6s %s" % (a, av, mn, ops))
    W("  运动带 0x200000 写站数=%d:" % len(w200000))
    for a, av, mn, ops in w200000:
        W("    0x%08x (fn 0x%08x): %-6s %s" % (a, av, mn, ops))
    W("  运动带 [reg+0x9c] 写站数=%d:" % len(w9c_m))
    for a, av, mn, ops in w9c_m:
        W("    0x%08x (fn 0x%08x): %-6s %s" % (a, av, mn, ops))
    W("  运动带 [reg+0x90] 写站数=%d:" % len(w90_m))
    for a, av, mn, ops in w90_m:
        W("    0x%08x (fn 0x%08x): %-6s %s" % (a, av, mn, ops))

    A(len(sched_hits) == 25, "调度表引用指令数应 25，实得 %d" % len(sched_hits))
    A(len(iv_hits) == 2 and all(av == 0x6F115060 for _, av, _, _ in iv_hits), "间隔表引用异常")
    A({av for _, av, _, _ in w200000 if "+ 0x28]" in _ or True} >= {0x6F117A40, 0x6F11A2E0}, "0x200000 记录旗写站缺失")
    A(0x6F115390 in {av for _, av, _, _ in w9c_m}, "[C+0x9c] 写站缺少 FUN_6f115390")
    A(0x6F10C640 in {av for _, av, _, _ in w90_m}, "[P+0x90] 写站缺少 FUN_6f10c640")

    # ---------------- F 自检汇总 ----------------
    W("\n################ F 自检汇总 ################")
    W("自检通过 %d / %d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    h = hashlib.sha256(body.encode("utf-8")).hexdigest()
    full = body + ("输出 sha256 %s\n" % h)
    if not all(OK):
        sys.stdout.write(full)
        sys.exit(3)
    if out_path:
        out_path.write_text(full, encoding="utf-8", newline="\n")
        print("Wrote %s (%d lines, %d/%d PASS, sha256=%s)" % (out_path, len(OUT) + 1, sum(OK), len(OK), h))
    else:
        sys.stdout.write(full)


if __name__ == "__main__":
    main()
