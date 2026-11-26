# e0300-w44-build-summary.py — 增补六摘要构建（v1，2026-11-26 W3 取证窗）。
# 从五份 w44 raw 抽关键体摘录（asm/伪码首段），与本窗零桥钉值合成自足摘要；
# 输出 CRLF 行、UTF-8。双跑须同哈希（内容纯函数于 raw）。
import json
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"

FILES = {
    "a": "out-20261126025921-w44a-contract2-rfrr.json",
    "b": "out-20261126031505-w44b-mdlcore-4or4.json",
    "c": "out-20261126031817-w44c-layertable-gg2j.json",
    "d": "out-20261126032134-w44d-mdlbound-bewf.json",
    "e": "out-20261126032813-w44e-final-jedw.json",
}


def load(tag):
    d = json.loads((RAW / FILES[tag]).read_text(encoding="utf-8"))
    out = {"batch": {}, "asm": {}}
    for r in d.get("results", []):
        t = r.get("result", {}).get("content", [{}])[0].get("text", "")
        try:
            j = json.loads(t)
        except Exception:
            continue
        op = j.get("operation")
        nr = j.get("normalized_result")
        if op == "batch_decompile" and isinstance(nr, dict):
            for it in nr.get("items", []):
                pc = it.get("pseudocode") or ""
                if pc:
                    out["batch"][it["address"]] = pc
        elif op == "procedure_assembly" and isinstance(nr, str) and nr.startswith("0x"):
            out["asm"][nr.split(":")[0]] = nr
    return out


def clip(text, n):
    lines = text.splitlines()
    return "\n".join(lines[:n])


def main():
    A, B, C, D, E = (load(t) for t in "abcde")
    parts = []
    ap = parts.append
    ap("E-0300 增补六摘要（W3 取证窗 2026-11-26：契约 2 收口+增补五余向量批，5 发 55 调用零 isError）")
    ap("")
    ap("== 零桥钉值（Game.dll e04d1716…b09d0c3a，盘面直读）==")
    ap("CCliffDB 名表 0x6fa515c0 12 项：[0]cliffModelDir [1]rampModelDir [2]texDir [3]texFile [4]name")
    ap("  [5]groundTile [6]upperTile [7]cliffClass [8]oldID [9]version [10]Model [11]version")
    ap("常量串：0x6f95ad64='.blp'、0x6fa529e8='%s\\%s%s'；MDLHANDLER::vftable=0x6fa643fc（8 槽）")
    ap("RTTI 域（0x6fbb6c60 带）：.?AU?$MDLHANDLERTYPE@…MDLDATA…@@ / .?AUMDLHANDLER@@ /")
    ap("  .?AUMDLDATA@@（隐含）/ .?AVCMdlScanner@@ / .?AVmdl_scan@@；MDLX 魔数立即数@0x6f819a9b（.text）")
    ap("'H' 站 PUSH 0 实址=0x6f727a3a（6a 00），调用站=0x6f727a42→FUN_6f726f10（全库唯一 E8 站）")
    ap("")
    ap("== 契约 2：列映射 asm 终裁 ==")
    ap(clip(E["asm"]["0x6f6c8280"], 12) + "\n…")
    ap("  ⇒ 字段号=6−(col≠0)：col=1→field5=groundTile、col=0→field6=upperTile；col=0 空/`_`→递归 col=1；col=1 空→0")
    asm190b0 = A["asm"]["0x6f7190b0"]
    i = asm190b0.find("0x6f719150")
    ap(clip(asm190b0[i:] if i >= 0 else asm190b0, 10))
    ap("  ⇒ PUSH 1→[EDI+0x1c]=groundTile、PUSH 0→[EDI+0x20]=upperTile（增补五 W 节反写，勘误成立）")
    ap("")
    ap("== 契约 2：组合路径 ==")
    ap(clip(A["asm"]["0x6f17c1a0"], 8) + "\n…")
    ap("  ⇒ FUN_6f17c1a0(this,+EDX)=this+0x20 对象 vt 槽 5 查询（[EDX+0x24],[ECX+0x24]）→'S' 前缀→[ret+4]")
    ap("FUN_6f6c8430=sprintf(out,size,\"%s\\%s%s\", Q(+0xd8), Q(+0x144), \".blp\")（变参骑栈）")
    ap("  语料对合：texDir\\texFile → 'ReplaceableTextures\\Cliff\\Cliff0.blp'（域绑定=推断标注）")
    ap("FUN_6f6deb20=注册表按名查（mask+0x24/桶+0x1c/0xc 步/strcmp@+0x14）；FUN_6f6c8d20=4CC→dword")
    ap("FUN_6f6cda40(n)=n>0→[+0x114+(n−1)·0x108] else ECX+4；FUN_6f6dcc90=注册表登记（+0x18 赋值）")
    ap("CCliffDB ctor FUN_6f6bf6f0：FUN_6f6c0670(\"TerrainArt\\CliffTypes\",\"cliffID\")+名表前 10 列 FUN_6f6c5880")
    ap("CliffTypes.slk（War3x 胜出 7573B/36 行）12 列序：cliffID,cliffModelDir,rampModelDir,texDir,texFile,")
    ap("  name,groundTile,upperTile,cliffClass,oldID,version,InBeta；upperTile 全 '_' 唯 COrd=Osmb")
    ap("")
    ap("== ⑤ 出参数值命名闭案 ==")
    ap("FUN_6f70a180 asm（首 24 指令）+FUN_6f6fe390 消费数学：池记录 +0x18=mip 指针数组（返回值）、")
    ap("  +0x1c=宽 W（EDX 出参）、+0x20=高 H（栈出参）、+0x24=param_2 出参；行距=W×4B、4B/像素、")
    ap("  裁剪矩形={v0,u0,v1,u1}。⇒ tile 表 +0xc 变体旗=(W>H) 有符号——横向图集位定谳")
    ap("")
    ap("== ④ b08 闭案（零桥）==")
    ap("FUN_6f0c44a0（10B，无序言）：MOV [ECX],0; MOV EAX,ECX; MOV [ECX+4],0; RET")
    ap("  =绑定块基零置原语（thunk 0x6f017a50：MOV ECX,0x6fbedb08; JMP）；非读者")
    ap("")
    ap("== ① 层表/显示配置 ==")
    ap("CTerrain ctor=FUN_6f70be00：全零置+ctx+0x154=CPriorityQ<TerrainLayerPriority> vftable；")
    ap("  显示缺省（asm 钉）：+0x964=1、+0x968=1、+0x96c=0、+0x970=0x7d91（bit0/4/7/8/10/11/12/13/14）、")
    ap("  +0x150=0、+0x93c=1、+0x938=0、+0x73c=0、+0x324=DAT_6fb6a508、+0x950/0x954=0、+0x958=−1")
    ap("ctx+0x988 层上限：+0x980=注册表 float 'MaxHeight'（FUN_6f701dd0(0x6fa58bb8,key)）、")
    ap("  +0x984=+0x980−DAT_6fbede6c、+0x988=int((+0x980−DAT_6fbede6c)/DAT_6fb6a6a4=128.0)、+0xd4/+0xd8 拷贝")
    ap("ctx+0x964 setter=FUN_6f722210（值变→FUN_6f73ed70 全块置脏；thunk 0x6f76f8b0/0x6f770570）")
    ap("FUN_6f7281d0=CPriorityQ push/reserve（{+0x14/+0x18/+0x1c}×8B+FUN_6f73c670）非层表装载")
    ap("FUN_6f725e80=逐点地面类型查询：ctx+0x9c4=ground-type 字节网格（行距=ctx+0xb4）；")
    ap("  FUN_6f7231a0=世界→角 idx；ctx+0x21e0 门×(corner+0xc&0xc0) 旗出参")
    ap("ctx+0x310 层表装载写方：仍未定位（fieldscan 全库零命中；装载级联入口 FUN_6f743bf0=虚分派零直呼）")
    ap("")
    ap("== ⑥ 附加层语义闭案 ==")
    ap("FUN_6f73fa20（逐帧，FUN_6f714d10 域）：time(ctx+0x10)+=FUN_6f7712e0()；逐条目（ctx+4 计数×ctx+8")
    ap("  数组 0x78 步，+4≠0）：{+0xc 循环,+0x34 目标步,+0x38 现步,+0x3c 速率,+0x40 时锚,+0x44 终值,")
    ap("  +0x48 末次更新}→FUN_6f73f7a0(entry,progress)；完成（+0xc==0∧+0x34≤+0x38）→FUN_6f7232a0 终施")
    ap("  （角记录 z 低 14 位量化写+FUN_6f742890 置脏）。条目生产方未逐=三图空集形态维持")
    ap("")
    ap("== ③ MDL 文件体域边界 ==")
    ap("FUN_6f749130（0x72B）=名→条目哈希查重（非解析核；增补五 R 判读修正）：" + clip(B["batch"].get("0x6f749130", ""), 0))
    ap("装载链：FUN_6f748610(ECX=名串,EDX=out)→查重 miss→FUN_6f81a750=MDLHANDLER 惰性获取")
    ap("  （Ordinal_401(0x20,\"HMDLHANDLER\")）→FUN_6f81a820→FUN_6f8193a0(handler,cb=FUN_6f749c10,out,flag)")
    ap("  →FUN_6f748c90 vt+4 工厂插池（0x6fbedf5c）→FUN_6f749a00 深拷贝")
    ap("MDLHANDLER vtable 8 槽：6f819a50(MDLX 分派)/6f0e2170/6f0e1cf0/6facee00/6f81b000/6f81afc0/6f81b010/6f81afa0")
    ap("FUN_6f749c10（5688B/39 块）=CliffGeoset 装配体：MDLDATA{+0x1bb0 数,+0x1bb4 源数组 0xc8 步,")
    ap("  +0xdc8 材质容器 0xa4 步,+0x12f4 串域}→节点三流 +0x34/+0x44/+0x54（0xc 步拷）、组项 0x18 步")
    ap("  {+0 槽,+8 纹理引用,+0xc count,+0x10 u16 索引}、纹理槽 0x18 步 {+0 值,+4 名}（FUN_6f6fe6d0")
    ap("  装载/失败→FUN_6f04f200 纯色）")
    ap("0x6f748-49 簇=可重定位哈希容器族（6f7498c0 重定位修复/6f7496e0 容量/6f748ab0 rehash/6f748e40 探测）")
    ap("缺段=文件体读取器（FUN_6f819a50 全尸+CMdlScanner/mdl_scan→MDLDATA 布局）")
    ap("")
    ap("== 双跑 ==")
    ap("job e 八体 asm 规范化哈希 vs 首轮：6f17c1a0/6f6deb20/6f7190b0/6f722210=ALL-MATCH；")
    ap("6f6c8280 跨会话（11-24 s 档 vs 11-26 e 档）=ALL-MATCH；6f749130/6f749c10/6f725e80=首轮无 asm（单发）")
    sys.stdout.buffer.write(("\r\n".join(parts) + "\r\n").encode("utf-8"))


if __name__ == "__main__":
    main()
