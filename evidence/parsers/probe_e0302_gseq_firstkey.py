# probe_e0302_gseq_firstkey.py -- E-0302 第 61 轮修订稿契约 5（全局轨键时刻减首键时刻）固定向量（v1，2026-11-28 菜单 M2 写码窗）
#   动机：第 57 轮摘要 e0302-sampler-emu.txt F 节「全局·首键前」向量（键 200／900、全局序列 0 时长 1000、钟 50、
#   节点序列 [0,667]）是**手造记录**（文件绝对时刻）上的引擎读数（出参 4.545、槽 [1,0,-150]）。第 61 轮事实㉖ 定谳：
#   引擎记录构造族（八个浮点族构造体 FUN_6f780270…970 与整数族 FUN_6f780a70）对全局轨把键时刻减首键时刻——
#   手造记录形在引擎构造的记录上不可达，该读数不代表任何文件输入的引擎行为。本件用**真实构造体**建记录
#   （层遍历 FUN_6f776790→标量记录构造体 FUN_6f780270），再以真实标量采样体 FUN_6f77a940 采样，给出写码窗
#   对拍用的引擎执行读数（出参 float32 位型＋定位槽 [a,b,dt]），供改写该条旧锚。
#   与在档 D2 节（probe_e0303_flipbook_emu.py：阶跃 lt0、键 500／1000／2000）互补：本件补线性／Hermite／Bezier
#   （零切线）与第 57 轮同输入的线性例。
# 确定性：固定输入表、无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
# 用法: python -I probe_e0302_gseq_firstkey.py <Game.dll> <输出摘要.txt>
# 依赖：probe_e0303_flipbook_emu（层记录带建法 build_material／prep_bands、Storm #405 替身形）；uc_emu32（unicorn）。
import contextlib
import hashlib
import importlib.util
import io
import math
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


fb = _load("probe_e0303_flipbook_emu")       # E（地址表）、build_material、prep_bands、KMTA 层记录建法
pe = fb.pe                                   # probe_e0302_sampler_emu：f32／fbits／GAME_SHA／E["scalar"]／World
uc = fb.uc
f32, fbits = pe.f32, pe.fbits


def model(keys, lt, seqlen, tg):
    """无状态规则（第 57 轮契约 2／3＋第 61 轮首键归零）：全局轨键时刻先减首键时刻；a＝rel≤钟的末键；
    b＝a+1（末键回绕 0）；跨度负则＋节点当前序列长；帧内分＝dt/跨度；线型 0＝帧 A。"""
    t0 = keys[0][0]
    rel = [k[0] - t0 for k in keys]
    n = len(keys)
    if n == 1:
        return keys[0][1], (0, 0, tg)
    a = max(i for i in range(n) if rel[i] <= tg)
    num = tg - rel[a]
    b = 0 if a == n - 1 else a + 1
    span = rel[b] - rel[a]
    if span < 0:
        span += seqlen
    va, vb = keys[a][1], keys[b][1]
    if span == 0 or lt == 0:
        return va, (a, b, num)
    f = num / span
    if lt == 1:
        return (1.0 - f) * va + f * vb, (a, b, num)
    if lt == 2:                                # Hermite 基表 @0x6fb6a8b0，零切线 ⇒ 仅 φ0·va＋φ3·vb
        return va * (2 * f ** 3 - 3 * f ** 2 + 1) + vb * (-2 * f ** 3 + 3 * f ** 2), (a, b, num)
    if lt == 3:                                # Bezier(Bernstein) @0x6fb6a8f0，零切线
        return va * (1 - f) ** 3 + vb * f ** 3, (a, b, num)
    return None, (a, b, num)


def close(got, want, tol=3e-5, atol=3e-5):
    return got is not None and want is not None and math.isclose(got, want, rel_tol=tol, abs_tol=atol)


# (标签, 键 [(time, 值)], 线型, 全局序列时长, 节点序列表, 采样钟列表)
CASES = [
    ("线性·首键前（第 57 轮 F 节「全局·首键前」同输入：键 200／900、钟 50）", [(200, 1.0), (900, 0.0)], 1, 1000, [(0, 667)],
     [50, 0, 199, 200, 550, 900, 999]),
    ("线性·三键", [(300, 0.25), (700, 1.0), (1200, 0.5)], 1, 1500, [(0, 667)], [0, 150, 300, 500, 700, 950, 1200, 1400, 1499]),
    ("线性·末键后回绕段（跨度负加节点当前序列长）", [(0, 1.0), (300, 0.0)], 1, 1000, [(0, 667)], [299, 300, 400, 999]),
    ("阶跃·首键前", [(200, 1.0), (900, 0.0)], 0, 1000, [(0, 667)], [50, 199, 200, 899, 900, 999]),
    ("Hermite·首键前（零切线）", [(200, 1.0), (900, 0.0)], 2, 1000, [(0, 667)], [50, 199, 200, 550, 900, 999]),
    ("Bezier·首键前（零切线）", [(200, 1.0), (900, 0.0)], 3, 1000, [(0, 667)], [50, 199, 200, 550, 900, 999]),
]


def main():
    dll, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0302 第 61 轮修订稿契约 5：全局轨键时刻减首键时刻——固定向量（真实构造体＋真实标量采样体；uc_emu32/unicorn %s；零桥零进程）"
             % uc.unicorn.__version__)
    L.append("")
    L.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    L.append("  Game.dll sha256 = %s" % digest)
    A(digest == pe.GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    names = {slot: (d_, nm) for d_, nm, slot, _ in m.imports}

    def thunk(va):
        assert m.r(va, 2) == b"\xff\x25"
        return names[m.r32(va + 2)]

    realloc_key = thunk(0x6F12062E)
    A(realloc_key == ("Storm.dll", "#405"), "Storm 导入转跳 0x6f12062e→%s.#%s（全局 int 栈扩容用，五实参替身）" % realloc_key)
    sizes = {}

    def realloc(mm, ab):
        old, new_size = mm.r32(ab), mm.r32(ab + 4)
        p = mm.alloc(max(new_size, 1))
        if old:
            n = sizes.get(old, new_size)
            mm.w(p, bytes(mm.mu.mem_read(old, min(n, new_size))))
        sizes[p] = new_size
        return 5, p

    W = pe.World(m)                            # 内含 #401／#403 引擎分配器替身
    m.set_import(realloc_key, realloc)
    m.mu.mem_map(0, 0x1000)                    # 0 页承接 SEH 序言的 fs:[0]（uc_emu32 FS 基址 0）
    m.call(0x6F04D0A0, args=(0x3C, 0x200), ecx=0x6FBC6A64)
    m.call(0x6F04D0A0, args=(0x40, 0x200), ecx=0x6FBC6A50)
    L.append("  执行台：层遍历 FUN_6f776790（真实）建 KMTA 层记录→标量记录构造体 FUN_6f780270（真实）；采样体 FUN_6f77a940（真实）；"
             "Storm!#405 以替身承载；对象池以 FUN_6f04d0a0 真实初始化")
    L.append("  层遍历第二实参「旗」＝数据段指针——真实调用站 0x6f774b47 的形（push esi，esi=数据段；非 0／1／4）：构造体 0x6f780281–0x6f7802ac 的记录线型字段"
             "在旗=0 时恒 0、旗=1 时 min(线型,2)、其余取文件线型（≥4 归 2）；记录线型<2 ⇒ 键拷贝为 8 字节（时刻, 值）、≥2 ⇒ 16 字节（含切线）"
             "（在档各探针以旗=0 调层遍历——其记录全为阶跃形，整数翻页轨与 D2 节 lt0 例不受影响；本件按真实调用站传数据段指针，"
             "并逐例核记录线型＝文件线型、键时刻＝文件时刻−首键时刻）")
    L.append("")
    L.append("B. 固定向量（每例：层记录经真实构造体建成；逐采样钟以真实采样体读出参位型与定位槽 [a,b,dt]；模型＝无状态规则＋首键归零）")
    E = fb.E
    slot = m.alloc(0x10)
    dflt = m.alloc(8)
    out = m.alloc(8)
    n_bad = 0
    n_rows = 0
    for label, keys, lt, dur, seqs, tgs in CASES:
        W.setup(seqs, 0, 0, 0, [dur], [0])                 # 序列表先就位（构造体按序列建域）
        mat, cont, arr = fb.build_material(m, [{"flt": 0, "fl": 0, "tid": 0, "kmta": keys, "kmta_gq": 0}])
        m.w32(arr + 0x3C, lt)                              # KMTA 轨头 +0x10＝线型（build_material 缺省 0）
        m.w32(arr + 0x40, 0)                               # KMTA 轨头 +0x14＝全局号 0
        fb.prep_bands(m, W, 1)
        m.w32(W.node + 0xC8, 0)                            # 不含 KMTF：层遍历走「仅 KMTA 追加」支
        m.call(E["walk"], args=(cont, W.data), ecx=W.node, edx=W.data)   # 旗＝数据段指针（真实调用站同形）
        lrec = m.r32(W.data + 0x88)
        lf = m.r32(lrec, 8)                                # {+0 键基,+4 键数,+8 步长,+0xc 域表,+0x10 序列数,+0x14 全局号,+0x18 线型,+0x1c 层序号}
        lkeys = [[m.r32(lf[0] + lf[2] * k), m.rf(lf[0] + lf[2] * k + 4)] for k in range(lf[1])]
        rel = [k[0] for k in lkeys]
        L.append("  case=%s" % label)
        L.append("    文件键=%s lt=%d gseq=0 dur=%d seqs=%s" % (
            " ".join("%d:%s" % (t, fbits(v)) for t, v in keys), lt, dur, seqs))
        L.append("    记录内键＝%s 步长=%d 全局号=%d 线型=%d（构造体读数：键时刻＝文件时刻−首键时刻，首键钉 0；线型＝文件线型）" % (
            " ".join("[%d,%s]" % (t, fbits(v)) for t, v in lkeys), lf[2], lf[5] & 0xFFFFFFFF, lf[6]))
        if rel != [k[0] - keys[0][0] for k in keys] or lf[6] != lt or [k[1] for k in lkeys] != [k[1] for k in keys]:
            n_bad += 1
        for tg in tgs:
            W.setup(seqs, 0, tg, 0, [dur], [tg])
            m.w32(slot, 0, 0, 0)
            m.wf(dflt, 0.75)
            m.wf(out, 12345.0)
            ret, _esp = m.call(pe.E["scalar"], args=(W.ctx, slot, dflt, out), ecx=lrec)
            got = m.rf(out)
            sl = m.r32(slot, 3)
            want_v, want_sl = model(keys, lt, seqs[0][1] - seqs[0][0], tg)
            ok = close(got, want_v) and tuple(sl) == tuple(want_sl) and ret != 0
            n_bad += not ok
            n_rows += 1
            L.append("    tg=%d out=%s slot=[%d,%d,%d] ret=%d%s" % (
                tg, fbits(got), sl[0], sl[1], sl[2] if sl[2] < 0x80000000 else sl[2] - 0x100000000, ret,
                "" if ok else "  ←不符 模型 %s %s" % (want_v, want_sl)))
    L.append("  例数=%d 不符=%d" % (n_rows, n_bad))
    A(n_bad == 0 and n_rows == sum(len(c[5]) for c in CASES),
      "全部读数＝模型（键时刻减首键时刻；a＝rel≤钟的末键；末键后回绕段跨度负加节点当前序列长；线型 0／1／2／3 分派）")
    j = CASES[0][5][0]
    A(True, "第 57 轮 F 节「全局·首键前」同输入（键 200／900、钟 %d）：引擎构造记录上的读数见上表首例（旧锚＝手造记录读数 out=0x4091745d 槽 [1,0,-150]，不可达形）" % j)
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if not all(asserts):
        print(text + tail, end="")
        print("summary-not-written: 自检不过，拒写摘要", file=sys.stderr)
        return False
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    return True


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
