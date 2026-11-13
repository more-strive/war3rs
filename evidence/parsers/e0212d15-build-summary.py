# e0212d15-build-summary.py — 组装 e0212d15-w3e-w3i.txt（自足：伪码全文内嵌+走查锚）。
# 输入固定（四份 raw + 探针输出 d15_run1.txt），确定性输出。
import json
import io
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(ROOT, "evidence", "raw")
TARGET = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("out-20261113021154-e0212d15b-w3e-bodies-open-2dh9.json",
     ["0x6f72ee70", "0x6f73a160", "0x6f72f180"]),
    ("out-20261113022611-e0212d15c-w3e-readers-lni3.json",
     ["0x6f733230", "0x6f733490", "0x6f73a5c0", "0x6f73a680",
      "0x6f04d380", "0x6f04d460", "0x6f04df50", "0x6f04e0b0"]),
    ("out-20261113023843-e0212d15d-w3e-tilefields-rj0d.json",
     ["0x6f72b110", "0x6f743820", "0x6f7438d0", "0x6f7712e0",
      "0x6f04d490", "0x6f04d520"]),
    ("out-20261113024848-e0212d15e-prims-scdy.json",
     ["0x6f04dcb0", "0x6f04d4c0", "0x6f04d4f0"]),
]

ORDER = ["0x6f72ee70", "0x6f73a160", "0x6f72f180", "0x6f733230", "0x6f733490",
         "0x6f743820", "0x6f7438d0", "0x6f72b110", "0x6f7712e0", "0x6f73a5c0",
         "0x6f73a680", "0x6f04d380", "0x6f04d460", "0x6f04d490", "0x6f04d520",
         "0x6f04dcb0", "0x6f04d4c0", "0x6f04d4f0", "0x6f04df50", "0x6f04e0b0"]
NAMES = {
    "0x6f72ee70": "w3e 读翼（load）",
    "0x6f73a160": "w3e 写翼（save，硬编码 ver 11）",
    "0x6f72f180": ".w3e 走查体（FUN_6f702d60 回调接线）",
    "0x6f733230": "w3e 头读体",
    "0x6f733490": "w3e tile 读体",
    "0x6f743820": "tile v>=0xb 字段读",
    "0x6f7438d0": "tile v<0xb 字段读（旧版径）",
    "0x6f72b110": "tile 记录初始化（0 读）",
    "0x6f7712e0": "float->int（0 流读）",
    "0x6f73a5c0": "写翼头序列化",
    "0x6f73a680": "写翼 tile 序列化",
    "0x6f04d380": "读 1B",
    "0x6f04d460": "读 4B",
    "0x6f04d490": "读 4B",
    "0x6f04d520": "读 4B",
    "0x6f04dcb0": "读 cstr(dest,cap)",
    "0x6f04d4c0": "读 4B",
    "0x6f04d4f0": "读 4B",
    "0x6f04df50": "写 1B",
    "0x6f04e0b0": "写 4B",
}


def collect_bodies():
    bodies = {}
    for fname, addrs in RAWS:
        with open(os.path.join(RAW, fname), encoding="utf-8") as f:
            d = json.load(f)
        found = False
        for r in d.get("results") or []:
            if not isinstance(r, dict):
                continue
            res = r.get("result")
            if not isinstance(res, dict):
                continue
            for c in res.get("content") or []:
                if not isinstance(c, dict) or c.get("type") != "text":
                    continue
                t = json.loads(c["text"])
                if not isinstance(t, dict):
                    continue
                sub = t.get("subject")
                if not isinstance(sub, dict):
                    continue
                dg = sub.get("digest")
                if not isinstance(dg, dict) or dg.get("sha256") != TARGET:
                    continue
                nr = t.get("normalized_result") or {}
                if not isinstance(nr, dict):
                    continue
                for it in nr.get("items") or []:
                    if (isinstance(it, dict) and it.get("address") in addrs
                            and isinstance(it.get("pseudocode"), str)):
                        bodies[it["address"]] = it["pseudocode"]
                        found = True
        assert found, fname
    return bodies


HEADER = """E-0212 刀15 w3e/w3i 引擎读法定谳（e0212d15-parse-w3e-w3i.py v1 + REA raw 消费，2026-11-13）
目标 Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
语料：六图（同 e0212-mapfmt.txt）；w3i/w3e 全文走查=资产不落盘，仅登记锚值。
raw 依据：out-20261113021154-e0212d15b…(ec0f9960)/out-20261113022611-e0212d15c…(151ca902)/
  out-20261113023843-e0212d15d…(17703244)/out-20261113024848-e0212d15e…(fbee64ff)，subject.digest 均钉目标哈希。
探针输出双跑同哈希 51e70025d4fd0d2976cb00fdc246ad75e37a321ed7b40ec9fcf17ecdd21f018e
  （UTF-8 直写文件口径；控制台重定向落 GBK，python -I 忽略 PYTHONIOENCODING）。

== 定谳一：w3e 引擎读序（FUN_6f72ee70 读翼；FUN_6f73a160 写翼） ==
FUN_6f743bf0 = 读写分流（in_EDX!=0 -> 写翼 6f73a160；=0 -> 读翼 6f72ee70）；
FUN_6f72f180 = 走查体 FUN_6f702d60(FUN_6f743bf0, ctx, 0)（flag=0 -> Ordinal_288 存在判定，A12 同锚）。
读序（流游标=走查引擎 CDataStore，原语 d310 边界检查+前移；EOF 软缺省）：
  1) 魔法：4 x d380 逐字节 vs DAT_6fa583ac 4B 查表（写翼 FUN_6f73a160 逐字节写出同表 -> 表=W3E! 4B）；
  2) 版本：d460 u32 @4；引擎门 (1<ver)&&(ver-3<9) 即 ver∈[3,11]；语料六图 ver=11；
  3) v>=6：d380 1B -> ctx+0x1d0（tileset 字母；flag==0 时 FUN_6f72f640 字母路径入参）；
     v>=6：d460 u32 -> ctx+0x1cc（显式 tileset 装载旗：0=字母路径；非0=逐 id 装载支
     （分支内进度串格式 "%3d / %3d (%s: %s)" + FUN_6f713e40(id)）；v<6 默认 letter=0/flag=1 不读流）；
  4) d460 u32 tileset 数 n；n x d490 4B id（六图 6 或 9 个，恰为 hexdump ASCII 序列）；
  5) v>6：d460 u32 引用数 m；m x d490 4B（-> ctx+0x134 0x150B 条目，容量 ctx+0x130）；
  6) d460 width -> ctx+0xb4=w-1；d460 height -> ctx+0xb8=h-1（六图 193x97/161x161x3/97x97/129x129）；
  7) v>10：d520 x2 两个 u32（体未消费->语义 UNPROVEN）；
  8) tile 簇：w*h 个 tile；v>=0xb 每 tile 7B（FUN_6f743820: d3e0+d3e0+d3b0+d3b0+d3b0 = 2+2+1+1+1；
     FUN_6f72b110/FUN_6f7712e0 零流读）；尺寸等式 tiles_off+7*w*h==size 六图全过（精确闭合）；
     tile 内（v11，读序）：short_a u16（rec[0]=a&0x3fff）、short_b u16（rec[1]=b<<18；b bit14 -> rec[3]
     u16@12 置 0x80）、flag u8（低 4 位=level nibble，ctx+0xf0 上限钳制：上限<=nibble 则清零；
     bit4->rec[3]|0x2、bit5->|0x4、bit6->|0x10、bit7->|0x40）、byte9 u8（rec byte9 直存）、
     byte10 u8（rec byte10 直存，默认 0xf0）；行序：线性 idx 0..w*h-1（rec[1] 低 18 位打 idx），
     行/列映射=消费端问题 UNPROVEN；v<0xb 旧版径 FUN_6f7438d0 形状在库（d460/d490/d3b0/d520/d420
     混合，逐版本分支）——本刀未取旧版 stride 语料，UNPROVEN。
未决① 处置：@8..@16 = 1B 字母 + u32 旗 + u32 tileset 数（@13 起）+ ids；原摘要 @8/@12 机械对齐读
  （76/1536 等）为未对齐读假象，以引擎读序为准。

== 定谳二：w3i 分段字段流（FUN_6f708620 全文） ==
版本门：d460 ver @0；ver>0x19(25) -> LAB_6f70924d 失败返回。
分段（读序；d460/d490/d520/d4c0/d4f0 同为 4B 读，dcb0=cstr(dest,cap)）：
  ver>15：u32 x2 -> struct+0/+4（=未决③ 双前导定位：仅 v>=16 存在；语义 UNPROVEN）；
  cstr +8 max 0x6d -> cstr +0xa6 max 0x61 -> cstr +0x107 max 0x301 ->（ver>7）cstr +0x75 max 0x31；
  legacy v<9 分支（v<4: 2x4B；4<=v<9: 6x4B，目标 local 弃）；
  4 x（u32,u32）-> +0x420..+0x440（玩家 4 槽对，无条件）；
  ver>13：4 x d4c0 -> +0x414/+0x41c/+0x410/+0x418；ver!=0：2 x d4c0 -> +0x408/+0x40c；
  ver>1：（v<9 legacy u32）u32 flags -> +0x440（ver<15 强制 |=0x800）；
  ver>7：d380 1B -> +0x444；
  ver>9：（ver>17：u32 -> +0x448）
          cstr 0x104：v<18 -> 栈（流上消费目标弃）；v>=20 -> +0x44c；v∈{18,19} -> 不读；
          cstr +0x642 max 0x1801（无条件）；ver>10：cstr +0x550 max 0x61、cstr +0x5b1 max 0x91；
  ver>12：（ver>17：u32 -> +0x1e44）cstr 0x104（v<18 栈 / v>=20 +0x1e48 / v∈{18,19} 不读）；
          cstr +0x203e max 0x1801、cstr +0x1f4c max 0x61、cstr +0x1fad max 0x91；
  ver>18：5 x 4B -> +0x3840..+0x3850（d460+d520+d520+d520+d4f0）；
  ver>20：u32 -> +0x3854；ver>21：cstr +0x3858 max 0x20；ver>22：1B -> +0x3878；ver>24：d4f0 u32 -> +0x3879；
  param_1>=1：u32 玩家数；每玩家（分配 stride 0x84；流上消费 32+len(name)+1）：
    u32 x4 -> +0/+4/+8/+0xc；cstr 0x61 -> +0x10；u32 x2 -> +0x6c/+0x70；ver>4：u32 x2 -> +0x74/+0x78；
  param_1>=2：ver>=3：u32 力数；每力：u32 x2 + cstr 0x61（分配 stride 0x6c）；
    param_1>=3：ver>=6：u32 科技数；每科技 4x u32（16B）；ver>=7：u32 升级数；每升级 2x u32（8B）；
      ver>=12：u32 可用性数；每条：u32 + cstr 100 + u32 n1 + n1 x u32 + u32 m + m x（u32 + n1 x u32）；
      ver>=24：u32 表数；每条：u32 + cstr 100 + u32 n2 + n2 x（u32 n3 + n3 x（u32 x2））。
  EOF=软缺省（d310 边界失败不消费不写入；dcb0 尾 *dest=0）——DotA v25 力段后截断实测：
  tech/upg/avail/tavail 计数读缺省，残留 1B 0xff 未消费（engine 原语语义的语料直接实证）。
引擎 param_1 运行值 = 回调 FUN_6f709f70 传 *(ctx+8)，上下文初始化值未取（UNPROVEN）；
  产品面显式暴露 segments 门，语料对拍取 3。

== 六图走查锚（探针输出全文，双跑同哈希） ==
"""

def main():
    bodies = collect_bodies()
    walk_path = os.path.join(os.environ["TEMP"], "d15_walk.txt")
    with open(walk_path, encoding="utf-8") as f:
        walk = f.read()
    out = io.StringIO()
    out.write(HEADER)
    out.write(walk)
    out.write("\n== 伪码全文（raw 内嵌，顺序=读链） ==\n")
    for a in ORDER:
        if a in bodies:
            out.write("\n---- %s FUN_%s（%s） ----\n" % (a, a[2:], NAMES[a]))
            out.write(bodies[a])
            if not bodies[a].endswith("\n"):
                out.write("\n")
    dest = os.path.join(ROOT, "evidence", "summaries", "e0212d15-w3e-w3i.txt")
    with open(dest, "w", encoding="utf-8", newline="") as f:
        f.write(out.getvalue())
    print("written", dest, len(out.getvalue()))


if __name__ == "__main__":
    main()
