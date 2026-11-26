# e0300-w44c-mdl-build-summary.py — 增补七摘要构建（v1，2026-11-26 W3 取证窗第③轮）。
# 从 w44f..l 七份 raw 抽关键体摘录，与本窗零桥钉值（判读定谳表）合成自足摘要；
# 输出 CRLF。双跑须同哈希。
import json
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"

FILES = {
    "f": "out-20261126081516-w44f-mdlparse-5vv8.json",
    "g": "out-20261126082136-w44g-mdlwalk-ktbe.json",
    "h": "out-20261126082353-w44h-georec-6el2.json",
    "i": "out-20261126082507-w44i-geobody-abuf.json",
    "j": "out-20261126082602-w44j-geosub-kyy8.json",
    "k": "out-20261126082659-w44k-geofill-qu1d.json",
    "l": "out-20261126082941-w44l-subsec-nke9.json",
}


def bodies(tag):
    d = json.loads((RAW / FILES[tag]).read_text(encoding="utf-8"))
    out = {}
    for r in d.get("results", []):
        t = r.get("result", {}).get("content", [{}])[0].get("text", "")
        try:
            j = json.loads(t)
        except Exception:
            continue
        nr = j.get("normalized_result")
        if isinstance(nr, dict):
            for it in nr.get("items", []):
                if it.get("pseudocode"):
                    out[it["address"]] = it["pseudocode"]
    return out


def clip(text, n):
    return "\n".join(text.splitlines()[:n])


def main():
    F = bodies("f")
    G = bodies("g")
    H = bodies("h")
    I = bodies("i")
    J = bodies("j")
    K = bodies("k")
    L = bodies("l")
    p = []
    ap = p.append
    ap("E-0300 增补七摘要（W3 取证窗 2026-11-26 第③轮：MDL/MDX 文件体读取器面闭合，7 发 job w44f..l 零 isError）")
    ap("")
    ap("== 零桥钉值（Game.dll e04d1716…b09d0c3a）==")
    ap("RTTI 族（0x6fbb6c60 带）：.?AU?$MDLHANDLERTYPE@P6IHABUMDLDATA@@JPBDPAVCStatus@@@Z@@/")
    ap("  .?AU?$MDLHANDLERTYPE@P6IHAAUMDLDATA@@…@@/.?AUMDLHANDLER@@/.?AVCMdlScanner@@/.?AVmdl_scan@@")
    ap("vtable（col 反解互证）：MDLHANDLER=0x6fa643fc（真身 3 槽={vt0=6f819a50 析构,6f0e2170,6f0e1cf0}")
    ap("  ——增补六 Q『8 槽』勘误：槽 4 起实为 CMdlScanner col 0x6facee00@0x6fa64408+CMdlScanner vtable；")
    ap("  CMdlScanner=0x6fa6440c（5 槽）；mdl_scan=0x6fa659ac（5 槽，仅槽 1 异）")
    ap("mdl_scan/CMdlScanner=文本词法扫描器类：ctor FUN_6f81ed70（行缓冲 new[]/行表/行号/输出=stdout）；")
    ap("  槽1=错误上报 fprintf(stderr,\"Error (line %d): %s\\n\")（6f81efb0 大体=它非解析核——勘误）")
    ap("")
    ap("== 装载链（FUN_6f748610 起，全 asm/伪码钉）==")
    ap("池查重(0x6fbedf5c,FUN_6f749130)→FUN_6f81a750=MDLHANDLER get-or-create→FUN_6f81a820→")
    ap("  FUN_6f8193a0=回调注册（Ordinal_401(0x14,RTTI 名) 条目 {+0=callback,+1=param,+2=ctx} 双链表挂接）")
    ap("  ——0x6f749c10=解析器逐 geoset 装配回调（注册者），非装载器")
    ap("FUN_6f81ab30=装载仲裁：FUN_6f819e50 探测→=2 fail/=0 名尾改 'x' 重开→mode1→二进制 FUN_6f819a80；")
    ap("  否则文本路 FUN_6f81ad30（mdl_scan/CMdlScanner 词法）")
    ap("")
    ap("== MDX 二进制容器（FUN_6f819a80 全尸+asm）==")
    ap(clip(G.get("0x6f819a80", ""), 18) + "\n…")
    ap("  ⇒ {magic 'MDLX'} + 循环 {tag u32, len u32, payload}；len 消费=FUN_6f81b330（块分发器）；")
    ap("  恰好消费到尾（overran 检查）→FUN_6f81dd60 收尾；错误串簇 0x6fa64420 起")
    ap("FUN_6f81b330 块表（in_ECX=tag 4CC 直比较，22 块）：VERS→6f820240 MODL→6f8227b0 SEQS→6f8259b0")
    ap("  GLBS→6f825940 TEXS→6f826800 TXAN→6f82a1c0 MTLS→6f828f30 GEOS→6f82df10 GEOA→6f82dd50")
    ap("  BONE→6f82f6e0 LITE→6f8319f0 HELP→6f832300 ATCH→6f832be0 PIVT→6f833050 PREM→6f834910")
    ap("  PRE2→6f836d80 RIBB→6f83b730 EVTS→6f8387e0 CLID→6f839920 SDNS→6f83c390 CAMS→6f837ce0")
    ap("  SNEM→6f83cf00；未知→警告+FUN_6f8ae880(len) 跳过")
    ap("")
    ap("== 块处理器（已取全尸者）==")
    ap("VERS：len==4→u32→MDLDATA+0x3a8；MODL：len==0x174→{+0x208 0x50B,+0x258 0x104B,+0x3a0 float,")
    ap("  +0x388 vec3,+0x394 vec3,+0x3a4 u32}")
    ap(clip(H.get("0x6f826800", ""), 12) + "\n…")
    ap("  ⇒ TEXS：len=N×0x10c；N 条 {u32, char[0x104] 路径, u32}→MDLDATA+0x12f4 数组（0x10c 步）")
    ap("MTLS：N 条 0xa4 材质→MDLDATA{+0xdc0 容量,+0xdc4 计数,+0xdc8 数组}；每材质 {+0..+8 清零,")
    ap("  +0x9c/+0xa0 清零}→u32→FUN_6f828d40 体：{+0x9c,+0xa0}=读 u32×2；循环 tag：LAYS(0x5359414c)→")
    ap("  count→N×0x48 层记录缺省 {+8=-1,+0x24=-1,+0x3c=2,+0x40=-1,+0x44=1.0f}→FUN_6f828c60 层体")
    ap("GEOS：N×200B 记录→MDLDATA{+0x1bb0 计数,+0x1bb4 数组基,+0x1bac 容量}（FUN_6f82df10 循环+")
    ap("  FUN_6f82b3a0 ctor）；记录解析 FUN_6f82dc70：头 u32→FUN_6f82de30（定序表 8 子段）→")
    ap("  {+0x90 材质数,+0xc0,+0xc4,+0xac float,+0x94 vec3,+0xa0 vec3}→FUN_6f82bd00：VRTX=0x1c/顶点")
    ap("  交织 {pos vec3,+0xc nrm vec3,+0x18 float}→记录+0xb8 数组→FUN_6f82be60 可选子块（UVAS=")
    ap("  0x53415655 纹理坐标数组；余=FUN_6f81e7f0 通用跳读）")
    ap("定序表（PTR_s_vertex 0x6fb77fc0 带，8 项 {kind,name,offset,tag}）：NRMS/PTYP@+0x10/PCNT@+0x40/")
    ap("  PVTX@+0x50/GNDX@+0x60/MTGC@+0x30/MATS@+0x70/VRTX@+0x80；handler 五形：")
    ap("  FUN_6f82dbf0=vec3 数组（tag 检查+count+N×12B）；FUN_6f82bff0=PTYP（tag==0x50595450+count+N×u32）；")
    ap("  FUN_6f82aa30=u32 数组；FUN_6f82a980=u16 数组；FUN_6f82a8d0=u8 数组")
    ap("")
    ap("== 消费闭合（FUN_6f749c10 读形互证）==")
    ap("geoset 记录：+4 顶点数/+8 位置数组(0xc)/+0x18 法线/+0x44 组数/+0x58 组引用/+0x68 u16 索引池/")
    ap("  +0x90 材质数；材质 0xa4→层 0x48→纹理 id→TEXS 路径→FUN_6f6fe6d0 装载/失败纯色")
    ap("")
    ap("== 摘录（定序表 runner FUN_6f82de30）==")
    ap(clip(K.get("0x6f82de30", ""), 14))
    p.append("")
    ap("== 摘要正文与体摘录均机械生成；双跑同哈希 ==")
    text = "\r\n".join(p) + "\r\n"
    sys.stdout.buffer.write(text.encode("utf-8"))


if __name__ == "__main__":
    main()
