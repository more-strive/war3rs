# e0303_matreg_extract.py -- E-0303 增补「模型路径材质注册链＋混合档实参」摘要提取
#   （v1，2026-11-25 进度评估取证窗；零桥：只读盘面 Game.dll，不碰共享 REA 桥）。
# 组成：
#   A. 目标身份：Game.dll sha256（对 EVIDENCE 基准断言）；
#   B. 相对调用扫描：zero_scan_callers.py（E8/E9 rel32 解目标）——
#      自检=已知直呼 0x6f12a6c8→0x6f1263c0（在库汇编 raw e0252-c）必须命中；
#   C. 定点反汇编：zero_disasm_site.py（w64devkit objdump，函数入口对齐校验）；
#   D. 在库共享桥汇编交叉核对：raw out-20261117044003-e0252-c-followups-t5u3.json
#      的 FUN_6f12a6a0 前 17 条——与 C 节零桥反汇编逐条一致方为互证；
#   E. 资源表：tests/menu_bg_material_table_e0303.rs 的输出（产品面 mpq+model 解析器，
#      断言面=该测试；此处只转录其打印行）。
# 用法：仓库根执行 `python -I evidence/parsers/e0303_matreg_extract.py > <摘要>`；双跑须逐字节相同。
import hashlib
import json
import re
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SCAN = "evidence/parsers/zero_scan_callers.py"
DIS = "evidence/parsers/zero_disasm_site.py"
RAW_A6A0 = "evidence/raw/out-20261117044003-e0252-c-followups-t5u3.json"
TABLE_TEST = "menu_bg_material_table_e0303"


def run(args):
    r = subprocess.run(args, capture_output=True)
    return r.returncode, r.stdout.decode("utf-8", "replace"), r.stderr.decode("utf-8", "replace")


def emit(text):
    for line in text.replace("\r\n", "\n").split("\n"):
        print("   " + line)


def main():
    gsha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    print("# E-0303 增补·模型路径材质注册链＋混合档实参（零桥摘要 v1，evidence/parsers/e0303_matreg_extract.py）")
    print()
    print("A. 目标身份")
    print("  Game.dll sha256 = %s %s" % (gsha, "(=EVIDENCE 基准)" if gsha == GAME_SHA else "!! 与基准不符"))
    print()
    print("B. 相对调用扫描（E8/E9 rel32；evidence/parsers/zero_scan_callers.py；逐字节视作操作码，命中由 C 节回读核实）")
    targets = "0x6f1263c0 0x6f12a6a0 0x6f12ae10 0x6f12b040 0x6f12b100 0x6f126250 0x6f128420 0x6f12ad70 0x6f133a20 0x6f183c40 0x6f186220 0x6f1333f0".split()
    rc, so, se = run([sys.executable, "-I", SCAN, GAME] + targets)
    print("  rc=%d" % rc)
    for line in so.replace("\r\n", "\n").split("\n"):
        if line.startswith("ImageBase") or line.startswith("可执行节"):
            print("  " + line)
        elif line.strip():
            print("    " + line.strip())
    print()
    print("C. 定点反汇编（evidence/parsers/zero_disasm_site.py；=> 标站点指令）")
    sites = [
        ("C1 FUN_6f12a6a0 调材质创建体 FUN_6f1263c0 的实参装载（站点=0x6f12a6c8）", "0x6f12a6c8", 14, 0),
        ("C2 FUN_6f133a20 全函数（模型路径材质注册：槽带条目＋趟记录＋0xff 字节槽）", "0x6f133ab1", 47, 28),
        ("C3 FUN_6f183c40（去重回调：请求记录→FUN_6f133a20 三实参）", "0x6f183c94", 35, 3),
        ("C4 FUN_6f186220（包装器：回调=FUN_6f183c40，请求记录拼装）", "0x6f18624c", 16, 5),
        ("C5 调用点 0x6f6a53ad（FUN_6f6a5310 内）", "0x6f6a53ad", 9, 1),
        ("C6 调用点 0x6f6bd78f（FUN_6f6bd6f0 内）", "0x6f6bd78f", 9, 1),
        ("C7 调用点 0x6f6ed819（FUN_6f6ed730 悬崖瓦片带内；P8=fmt=(实参?2:0)，P9=0xd）", "0x6f6ed819", 30, 1),
        ("C8 调用点 0x6f7181ba（FUN_6f7178d0 地面网格重建内；P8=fmt=2，P9=0x9）", "0x6f7181ba", 12, 1),
    ]
    ok_sites = 0
    for title, site, before, after in sites:
        print("-- %s" % title)
        rc, so, se = run([sys.executable, "-I", DIS, GAME, site, str(before), str(after)])
        if rc != 0:
            print("   (失败 rc=%d %s)" % (rc, (se or so).strip()[:160]))
            continue
        ok_sites += 1
        emit(so)
        print()
    print("   站点反汇编成功数=%d/%d" % (ok_sites, len(sites)))
    print()
    print("D. 在库共享桥汇编交叉核对（raw %s）" % RAW_A6A0.split("/")[-1])
    d = json.load(open(RAW_A6A0, "rb"))
    j = json.loads(d["results"][2]["result"]["content"][0]["text"])
    print("   subject sha256 = %s" % j["subject"]["digest"]["sha256"])
    print("   FUN_6f12a6a0 前 17 条：")
    head = j["normalized_result"].replace("\r\n", "\n").split("\n")[:17]
    for line in head:
        print("     " + line)
    print()
    print("E. 资源表（tests/%s.rs 输出转录；断言面在该测试）" % TABLE_TEST)
    rc, so, se = run(["cargo", "test", "--workspace", "--test", TABLE_TEST, "--", "--nocapture"])
    # 不收 `test result:` 行（含墙钟 finished-in，破坏双跑同哈希）。
    keep = re.compile(r"^(MDX bytes=|geosets=|  mat\[|  GEOA|our-eval|test sha256_fips_vector|test menu_bg_material_table_anchor)")
    lines = [line for line in so.replace("\r\n", "\n").split("\n") if keep.match(line)]
    if rc != 0 or not lines:
        print("   <ABSENT: cargo rc=%d %s>" % (rc, se.strip()[:200]))
    else:
        for line in lines:
            print("   " + line)
    print()
    print("F. 判读（供详情档引用；事实以 B–E 节字节为准）")
    print("   F1 槽带条目 +0x18 与趟记录 +0x00=混合档 fmt；条目 +0x04=旗标（&~1）——两实参分立，两条注册路径同构：")
    print("      UI/地形路径 FUN_6f12a6a0→FUN_6f1263c0：EDX=a6a0 第 8 栈参(+0x24，伪码 param_8)=fmt，")
    print("      FUN_6f1263c0 的 param_1=a6a0 第 9 栈参(+0x28，伪码 param_9)=旗标；ECX=第 7 栈参(+0x20)。")
    print("      运行期 ctx+0x38c/+0x3a0 对 (8,2)/(12,2) 与 C7/C8 两站点实参（0x9→8／0xd→12，fmt 2）逐对吻合。")
    print("      模型路径 FUN_6f133a20：arg2=fmt，arg3=旗标（其调用方 FUN_6f183c40 恒传 0）。")
    print("   F2 FUN_6f12a6a0 的直接调用点 12 处／4 函数（背景片×9、UI 片×1、悬崖瓦片带×1、地面网格×1），")
    print("      与 E-0235⑧/E-0299⑦「callers 恰四站且均非 MDL 模型路」一致；E-0303⑥残洞与补刀三发的")
    print("      「调用方 callers 空、静态可达面双零」=共享桥引用库假阴性（相对调用不产生绝对地址字节）。")
    print("   F3 模型路径创建链：FUN_6f133a20←FUN_6f183c40←(回调)FUN_6f1333f0←FUN_6f186220←{0x6f6a53ad,0x6f6bd78f}；")
    print("      两直接调用点实参=(3,3,ecx,2)——fmt=常量 3；逐层 filter_mode 的写入点未在本摘要闭合（未决）。")
    print("   F4 资源侧：加色材质 5 件（filter_mode=3）恰为第 47 轮探针样本带缺席的 5 件——它们非 KGAO 隐藏，")
    print("      而是不在 fmt∈{0,1} 的采样域；13/13 非加色部件 fmt=filter_mode（0→0、1→1）。")


main()
