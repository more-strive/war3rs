# probe_e0303_modecode_emu.py -- E-0303 增补·趟记录模式码两体 FUN_6f13c1b0／FUN_6f13c270 的真实字节执行（v1，2026-11-27 菜单台账第 56 轮续作·取证窗 T3）
#   动机：E-0303 第 56 轮事实⑳「趟记录 +0x20=Unshaded 位、+0x24∈{10,11,12} 模式码」是读 asm 手写的三目式；
#   按项目通用纪律让机器从同一段指令流重新导出：对层旗标字节 [+4] 的全部 256 值 × 层 +0x24∈{−1,0,5} 逐一执行两体，
#   与独立转写的模型对拍。零桥、零进程（uc_emu32/unicorn）。
# 确定性：无随机、无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0303_modecode_emu.py <Game.dll> [输出摘要.txt]
import hashlib
import importlib.util
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


uc = _load("uc_emu32")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
E_UNSHADED = 0x6F13C1B0     # 趟记录 +0x20 ← FUN_6f13c1b0(层)
E_MODE = 0x6F13C270         # 趟记录 +0x24 ← FUN_6f13c270(层)


def model_unshaded(flags):
    return 1 if flags & 1 else 0


def model_mode(flags, tex24):
    if flags & 2:
        return 11
    return 12 if tex24 != 0xFFFFFFFF else 10


def main():
    dll = sys.argv[1]
    out_path = sys.argv[2] if len(sys.argv) > 2 else ""
    lines = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        lines.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    lines.append("# E-0303 第 56 轮续作：趟记录模式码两体真实字节执行（uc_emu32/unicorn %s；零桥零进程）" % uc.unicorn.__version__)
    lines.append("")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    lines.append("  Game.dll sha256 = %s" % digest)
    A(digest == GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    layer = m.alloc(0x40)
    bad_u = bad_m = 0
    table_u = {}
    table_m = {}
    for flags in range(256):
        for tex24 in (0xFFFFFFFF, 0, 5):
            m.w(layer, b"\0" * 0x40)
            m.w(layer + 4, bytes([flags]))
            m.w32(layer + 0x24, tex24)
            eu = m.call(E_UNSHADED, ecx=layer)[0]
            em = m.call(E_MODE, ecx=layer)[0]
            if eu != model_unshaded(flags):
                bad_u += 1
            if em != model_mode(flags, tex24):
                bad_m += 1
            table_u.setdefault((flags & 1, eu), 0)
            table_u[(flags & 1, eu)] += 1
            table_m.setdefault((flags & 2, tex24, em), 0)
            table_m[(flags & 2, tex24, em)] += 1
    n = 256 * 3
    lines.append("  例数=%d（旗标字节 0..255 × 层 +0x24∈{−1,0,5}）：FUN_6f13c1b0 不符=%d  FUN_6f13c270 不符=%d" % (n, bad_u, bad_m))
    A(bad_u == 0, "FUN_6f13c1b0(层)＝(层旗标字节 & 1) ? 1 : 0（只看 bit0=Unshaded；其余 7 位无关）")
    A(bad_m == 0, "FUN_6f13c270(层)＝(旗标 & 2) ? 11 : (层+0x24 != −1 ? 12 : 10)（SphereEnvMap 位优先于贴图槽判断）")
    lines.append("  读数分布 c1b0：(旗标 bit0, 返回值) → %s" % ", ".join("%s:%d" % (k, v) for k, v in sorted(table_u.items())))
    lines.append("  读数分布 c270：(旗标 bit1, 层+0x24, 返回值) → %s" % ", ".join("%s:%d" % (k, v) for k, v in sorted(table_m.items())))
    lines.append("  验收向量：(旗标,层+0x24)⇒(c1b0, c270)：" + "  ".join(
        "(%d,%s)⇒(%d,%d)" % (f, "−1" if t == 0xFFFFFFFF else t, model_unshaded(f), model_mode(f, t))
        for f, t in ((0, 0xFFFFFFFF), (0, 7), (1, 0xFFFFFFFF), (2, 0xFFFFFFFF), (2, 7), (3, 5), (4, 1), (0xFF, 0xFFFFFFFF))))
    lines.append("")
    text = "\n".join(lines) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    sys.exit(0 if all(asserts) else 1)


if __name__ == "__main__":
    main()
