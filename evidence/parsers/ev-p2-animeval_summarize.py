# -*- coding: utf-8 -*-
"""ev-p2-animeval 摘要生成（E-0235 增补·动画求值真身班 ak，2026-11-17）。

输入：evidence/raw/out-*-e235ak-animeval-*.json（13 件，班 A..M）
输出：evidence/summaries/e0235ak-animeval-hunt.txt（自足摘要=事实链正文+机械对账段）
双跑同哈希（python -I ev-p2-animeval_summarize.py）。
"""
import glob
import hashlib
import json
import os
import struct

RAW_DIR = os.path.join(os.path.dirname(__file__), "..", "raw")
OUT = os.path.join(os.path.dirname(__file__), "..", "summaries", "e0235ak-animeval-hunt.txt")

FACTS = """E-0235 增补·动画求值真身班 ak（ev-p2-animeval，2026-11-17，纯取证零码）
====================================================================
目标：沿留①②③（渲染槽猎捕各班合并下一窗入口）——对象类 vtable 槽
0x10c=动画求值真身。13 job 共享热桥 driver 24588 零冷桥，subject=
Game.dll e04d1716…（班前核对吻合）。

事实链（ak 班推进 4 跳）
------------------------
ak-1【管理器静态对象定谳】FUN_6f748610@0x6f7486e3 `MOV ECX,0x6fbedf5c`
后 CALL 6f748c90——管理器=0x6fbedf5c 静态对象；.bss 初始全零
（read_bytes 64B 零），vtable 由 ctor 安装。
ak-2【管理器真身=TSHashTable<CliffModelHash,HASHKEY_STRI>】FUN_6f94ca70
（0x6fbedf5c 相邻双 xref 站容器）ctor：`MOV [0x6fbedf5c],0x6fa59a74`；
find_xrefs_to_name 双证 vftable=0x6fa59a74，xrefs 三站
{0x6f747987, 0x6f747c99, 0x6f94ca92}。
ak-3【vtable 槽位表】0x6fa59a74 前四槽：0x6f748bc0（清空析构对：
FUN_6f747e00+Ordinal_403）/0x6f748be0（槽1=节点工厂）/0x6f7481b0
（FUN_6f747c70+条件释放）/0x6f748800（全清：FUN_6f748b30(1)+域复位）。
ak-4【哈希节点=AUCliffModelHash（RTTI 直名）】槽1 FUN_6f748be0：
Ordinal_401(param_2+0x3c,"AUCliffModelHash",0xfffffffe,param_3|8) 分配
→FUN_6f747aa0() 查重→侵入式双链插入（{+0 next,+4 prev} 形）。
intern 对体 FUN_6f748f50/fb0（ag 班沿留收口）：GetOrAdd 后
`[节点]=键`、`[节点+0x14]=Ordinal_507(intern)`（Ordinal_403 旧值释放，
stpl.h@0xad7/0xad8）；fb0 先 Ordinal_590(param_1) 产键。
班A 同证：FUN_6f120694=Ordinal_590（jumptable 恢复失败直读为同体）。
ak-5【节点+0x18=内嵌模型数据对象】装载编排体 0x6f748724..72a：
`MOV ECX,[EBP-0x10]`（MDL 文档对象）`LEA EDX,[EBX+0x18]`（哈希节点
+0x18）`CALL 0x6f749a00`——CliffGeoset 构建工作体以节点+0x18 为模型
数据对象基址。
ak-6【FUN_6f749a00 全尸（121 行；装载期数据拷贝三段）】①geoset 环
（ECX+0x1c 链）→FUN_6f04d150(0,"AUCliffGeoset") 分配+侵入双链插入
[模型对象+0x18]+三数组 FUN_6f0dfbe0 数组替换（源 {+0x30,+0x40,+0x50}
三对 →槽 {+0x38,+0x3c,+0x48,+0x58} 形）；②序列环：源 [文档+0xc] 计数
0x18 步长 6 dword 记录拷贝；③【矩阵组带=GNDX 装载侧】源 [文档+0x70]
计数/[+0x74] 数组基，0x18 步长记录 {+0 值,+0xc 数组长,+0x10 u16 指针}
（Ordinal_405 分配 u16 拷贝环）→槽 [piVar5+0x1d*4]=[模型对象+0x74]。
与 ac 班事实⑭（CliffGeoset 准备体 +0x1bb0 带）互补：⑭=装载期一次性
静态上传的详细版坐实。
ak-7【渲染分派精确形】FUN_6f7c0c20 全伪码复核：for(节点=[this+8];
0<节点;节点=[节点+4]) `(**(code**)(**(int**)(节点+0x10)+0x10c))
(param_1,cookie)`——节点{+4 next,+0x10 对象指针}；虚调=对象 vtable
槽 0x10c（67），二参=帧令牌+GS cookie。this=[帧对象+4]（班H asm：
0x6f285160 `MOV ECX,[ESI+4]` → 6f7c0f10(材质化) → 6f7c0c20(渲染)）。
ak-8【帧对象域（FUN_6f2850c0 全伪码）】{+0=帧令牌, +4=param_8=渲染
宿主(调用方传入), +0xc=flags, +0x10=param_4, +0x14=模型路径 0x104 串
(Ordinal_501), +0x128/+0x12c=param_6/7}；param_3&0x200 门分
FUN_6f76ed90（资源获取）vs Ordinal_289(0,param_2,1) 双支；尾
FUN_6f30eda0/FUN_6f30e610（通道通知对）。62 callers 站址表（glue 屏带
全景）在 raw L 件。
ak-9【材质化 walker 域】FUN_6f7c0f10：遍历同链表，`[节点+8]=
FUN_6f0be360(1)`、`[节点+0xc]=(byte[*(节点+0x10)+0xb0]&3)==0`——
对象+0xb0 域（渲染旗标）双写。
ak-10【矩阵组游标本体（事实⑭沿留收口）】FUN_6f7499e0：隐参 ECX
映射 4→3/5→4/其余→0（16B 小体=渲染档位映射，非游标推进器；ac 班
「游标对」措辞收窄）。
ak-11【静态初始化桩（负观察）】0x6f017e30 字节 b95cdfbe6f e846fb7200
6870ca946f e8db937500 59 c3：`MOV ECX,0x6fbedf5c; CALL 0x6f31797b;
PUSH 0x6f94ca70; CALL 0x6f97121a; POP ECX; RET`——0x6fbedf5c 对象
ctor（0x6f94ca70）经初始化器表注册（E-0232 表2 同族）；not_in_
procedure 如实（数据段桩）。
ak-12【负观察两则】①FUN_6f748b30（ctor 首 callee）：param_1=0 支
逐桶 `(**(code**)*in_ECX)(count)`（vtable 槽 0=析构虚调形）、=1 支
侵入双链摘除——清空体非初始化体；②FUN_6f76ed90 反编译 GS 尾伪影：
FUN_6f771125 字节直读=`CMP ECX,[0x6fb6a774]; JNZ; RET; JMP
0x6f771c63`，0x6f771c63 反编译=VS2015 ___report_gsfailure 库函数
本体——6f76ed90 伪码「Subroutine does not return」段为 GS 检查流
联到库桩的伪影，其 spawn 侧真体不可由该伪码采信；FUN_6f770f50=
`return &DAT_6fbee150`（全局模型路径缓冲 0x104 单例）。

结论与下一窗向量
----------------
- 沿留③（文档对象 ctor）收窄：MDL 文档对象=FUN_6f748610 栈局部
  [EBP-0x10] 域（装载带内构造）。
- 槽 0x10c 求值真身本体未达（渲染链对象 ctor 两跳负结果）：下一向量=
  62 callers 典型站（raw L 件站址表，如 0x6f2982c0/0x6f2b3110/0x6f2d30e0）
  反推帧对象 spawn 点与 [帧对象+4] 渲染宿主类 → 插入站 → 对象 ctor →
  vtable → 槽 0x10c 体。备选=GNDX 矩阵组带消费方（模型对象+0x70/+0x74，
  蒙皮喂送侧与求值体同域）。
- 多骨组合语义（沿留④）维持：装载侧矩阵组带布局已闭（ak-6③），组合
  算法在求值体。

机械对账段（脚本产）
--------------------
"""


def one(path):
    d = json.load(open(path, encoding="utf-8"))
    rows = []
    for r in d.get("results", []):
        tool = r["call"]["tool"]
        try:
            nr = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
        except Exception:
            rows.append((tool, "PARSE_FAIL", ""))
            continue
        if isinstance(nr, str):
            rows.append((tool, "text", nr))
        elif isinstance(nr, dict):
            rows.append((tool, "json", json.dumps(nr, ensure_ascii=False, sort_keys=True)))
        else:
            rows.append((tool, "json", json.dumps(nr, ensure_ascii=False, sort_keys=True)))
    return rows


def main():
    files = sorted(glob.glob(os.path.join(RAW_DIR, "out-*-e235ak-animeval-*.json")))
    out = [FACTS]
    out.append(f"raw 件数: {len(files)}")
    for p in files:
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        out.append(f"\n== {os.path.basename(p)} sha256[{h[:16]}] ==")
        for tool, kind, body in one(p):
            lines = body.splitlines() if body else []
            out.append(f"  [{tool}] {kind} lines={len(lines)}")
            keep = [
                l for l in lines
                if any(
                    k in l
                    for k in (
                        "6fbedf5c", "6fa59a74", "AUCliffModelHash", "AUCliffGeoset",
                        "0x10c", "Ordinal_401", "Ordinal_507", "Ordinal_590",
                        "report_gsfailure", "6fbee150", "MOV ECX, 0x6fbedf5c",
                        "vftable", "not_in_procedure", "procedure",
                    )
                )
            ]
            for l in keep[:24]:
                out.append("    " + l.strip()[:180])
    text = "\n".join(out) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())
    print("lines:", text.count("\n"))


if __name__ == "__main__":
    main()
