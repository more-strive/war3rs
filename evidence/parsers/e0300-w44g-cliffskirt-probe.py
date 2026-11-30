#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-cliffskirt-probe.py v1 — 世界渲染 w44⑦ 取证窗探针（E-0300 增补九：裙边体／阴影子系统／重放置后处理／设备层调用边界）。

目的：给 w44⑥（W7）登记的五个结构化 Unsupported（CliffSkirt／ShadowProjection／CliffReplacePost／CliffDevicePath／
CliffTypeTexture）铺落码契约。本件把「读 asm 得出的式」交给 unicorn 执行 Game.dll 真实字节对拍（先例 e0300-w44e 的
位级模型），并把门／写方的负结论以两个独立通道钉死。零桥（capstone 直读盘面 Game.dll＋在档 raw 回读），不碰共享 REA 桥、
不启动/不 attach 任何进程。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（不符即停）。
确定性：纯静态读＋合成内存显式初始化＋固定种子；无时间戳；双跑输出逐字节同（--check 对摘要档）。

节次：
  A 身份与工具版本、依赖脚本哈希
  B 函数体全尸（capstone；带 call/jmp 目标与绝对地址操作数注解）
  C 函数体引用到的绝对地址常量
  D 静态表：缺省纯色桶色表/α表、图元模式表、GL 采样参数与内部格式表、常量、初始化 thunk 真身执行值、FogOfWar 配色节
  E 渲染设备三虚表（BASE/GL/D3D）与本窗触及的槽钉
  F 门与写方：裙边门、ctx+0x95c/0x970/0x150 存取站、死码判定、尾跳 thunk、命令表条目、设置分派跳表
  G 调用站（全 .text 字节级 E8/E9 rel32）
  H 跨通道互证：在档 Ghidra 体文本直调序列 vs capstone；在档 Ghidra procedure_assembly vs capstone
  I 手写模型 × 真实字节执行对拍（e0300-w44g-compare.py／compare2.py 全节）＋FogOfWar 配色→LUT 向量＋三图裙边向量
  自检（不符退出码 3；--write 拒写）

用法：python -I e0300-w44g-cliffskirt-probe.py [--write] [--check]
  --write  自检全过后把输出写入 evidence/summaries/e0300-w44g-cliffskirt-probe.txt
  --check  与在档摘要比对输出 sha256（DOUBLE-RUN: ALL-MATCH）
"""
import hashlib
import importlib.util
import json
import re
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SUMMARY = ROOT / "evidence" / "summaries" / "e0300-w44g-cliffskirt-probe.txt"
W44F_SUMMARY = ROOT / "evidence" / "summaries" / "e0300-w44f-cliffband-probe.txt"


def _load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / (name + ".py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


Z = _load("e0300-w44e-zero")
FACTS = _load("e0300-w44e-probe-facts")
E = _load("e0300-w44g-emu")
S = _load("e0300-w44g-scenarios")
M = _load("e0300-w44g-models")
C1 = _load("e0300-w44g-compare")
C2 = _load("e0300-w44g-compare2")
CORPUS = _load("e0300-w44g-corpus")

TERRAIN_LO, TERRAIN_HI = FACTS.TERRAIN_LO, FACTS.TERRAIN_HI

# 函数体分组：(组名, [(入口, 角色)])
GROUPS = [
    ("B1 裙边体与 cliff 带 pass", [
        (0x6F736D50, "裙边体：ECX=地形 ctx，(条目)；ret 4；入口门 cmp [0x6fb6a5f0],0 → je 早退"),
        (0x6F7370A0, "cliff 纹理＋裙边 pass：可见门 FUN_6f73de20→逐可见块 FUN_6f73a830→逐条目 FUN_6f736c20、FUN_6f736d50"),
        (0x6F736C20, "cliff 纹理面绘制：格式 (0,2)；逐节点逐槽绑定＋逐组〔已上传∧有句柄→绑缓冲｜首次→发射→绘制〕"),
        (0x6F736980, "地形主 pass 序：ctx+0x944 门；装载旗≠0 路＝地面→cliff 带→FUN_6f737400(4,0)→FUN_6f737620(1,1,0)→…"),
    ]),
    ("B2 迷雾掩码贴图（引擎名 ShadowTexture／ShadowPixel）与投影 pass", [
        (0x6F72ABD0, "ShadowTexture 数组构建：拆卸→全量重建→逐块创建 16×16"),
        (0x6F7217B0, "ShadowTexture 数组拆卸（延迟释放纹理对象）"),
        (0x6F743E80, "纹理回调：stage==1 → FUN_6f727210(ctx, 记录, &H, &W)"),
        (0x6F727210, "填充体：16×16 texel=LUT[脏窗字节 + 0x100·(边界旗∧网格字节 bit4)]；ctx+0x298≠0 早退"),
        (0x6F7424C0, "记录标脏：FUN_6f0e38a0(对象, 0, (0,0,0))"),
        (0x6F7424E0, "块标脏：[块+0x78]→FUN_6f7424c0"),
        (0x6F73EDE0, "全部块标脏"),
        (0x6F742500, "脏矩形→块列行范围逐块标脏（像素坐标 ÷16）"),
        (0x6F0E38A0, "纹理对象标脏入口（栈上排成 {a1, EDX, a3, a2}）"),
        (0x6F0E3890, "标脏转调"),
        (0x6F0E6BC0, "纹理对象脏矩形并集＋需渲旗"),
        (0x6F737620, "阴影投影 pass 编排 (投影旗, 回退旗, 回退模式)：门 ctx+0x970 bit7 ∧ 可见"),
        (0x6F737500, "块阴影投影绘制：块级 quad＋条目节点，格式 (0,2)，纹理=块+0x78"),
        (0x6F737400, "0xa0 槽对象按类绘制（回退）：(类号, 子模式)"),
        (0x6F737310, "回退单对象绘制：格式 (0,3)＋三角带"),
        (0x6F73D8B0, "ctx+0x21e0 变更→全部标脏"),
        (0x6F729FC0, "FogOfWar 配色读入（UI\\MiscData.txt）＋四表 LUT＋ctx+0x9a4/0x9a8"),
        (0x6F73D850, "ctx+0x21e4（掩码贴图色深）设置→ShadowTexture 重建"),
    ]),
    ("B3 重放置后处理与块级 quad 源", [
        (0x6F721A50, "块脏位分派器"),
        (0x6F741770, "bit0 支：块矩形→法线刷新→FUN_6f740ac0(块,1)→FUN_6f71f370"),
        (0x6F73F750, "块内 CliffModel 重放置（逐条目按 +0x10 bit0 选体）→尾调 FUN_6f73f580"),
        (0x6F73F580, "重放置后处理：ctx+0x150≠0 → 逐条目逐节点逐组 FUN_6f73f430(…,0)"),
        (0x6F7424B0, "尾跳 thunk → FUN_6f718400"),
        (0x6F740DF0, "尾跳 thunk → FUN_6f7160f0"),
        (0x6F741B90, "尾跳 thunk → FUN_6f7178d0"),
        (0x6F718400, "块级槽 UV＋非特殊格索引"),
        (0x6F7160F0, "0x94 cell 装配"),
        (0x6F7178D0, "纯色覆盖层 mesh"),
        (0x6F740AC0, "块级 quad 源（旗≠0→级联 FUN_6f740da0）"),
        (0x6F740DA0, "级联：逐条目 FUN_6f740cb0＋块自身→FUN_6f741610"),
        (0x6F740CB0, "级联单条目"),
        (0x6F741610, "槽上传"),
        (0x6F725030, "块矩形→格范围 r0,c0,r1,c1（钳 ctx+0xb4/0xb8）"),
        (0x6F73F430, "上传体：32B 交织 {位置,法线,UV}＋索引"),
    ]),
    ("B4 设备层调用边界（薄包装与发射分派）", [
        (0x6F0E35B0, "批发射顶点流：ECX=顶点数, EDX=位置, 栈 11 参；指针为 0 则其步长清 0→设备 vt+0x68"),
        (0x6F0E3520, "索引绘制 (mode, count, idx)"),
        (0x6F0E3550, "→设备 vt+0x6c"),
        (0x6F0E3540, "→设备 vt+0x70"),
        (0x6F0E3640, "→设备 vt+0x74"),
        (0x6F0E3670, "结束批发射：→设备 vt+0x78"),
        (0x6F0E38E0, "顶点流格式 A：ECX→设备 vt+0x60"),
        (0x6F0E38D0, "顶点流格式 B：ECX→设备 vt+0x64"),
        (0x6F0E3500, "绑定设备缓冲：ECX→设备 vt+0xa0"),
        (0x6F0E37E0, "创建纹理：ECX=宽, EDX=高, (格式, 旗标, 上下文, 回调, &出参)→设备 vt+0xa8"),
        (0x6F704950, "纹理绑定（值→对象）：ECX=值, EDX, (fmt)"),
        (0x6F197840, "return [ecx+0xc]"),
        (0x6F704970, "纹理绑定（对象）：写绑定块 0x6fbedb08→FUN_6f0e34b0→FUN_6f0e3710(1,&缺省值)"),
        (0x6F0E34B0, "绑定块提交：ECX→设备 vt+0x98"),
        (0x6F0E3710, "辅助纹理级复位"),
        (0x6F0E6530, "辅助纹理级：值变更才 FUN_6f0e53e0"),
        (0x6F705090, "索引绘制分派：(ECX=mode, EDX=count, 栈=索引, 统计桶, conv, 转发参)"),
        (0x6F705120, "线框展开（conv 路径）：mode 3/4 展开为 GL_LINES"),
        (0x6F70A260, "图元计数：mode 3→count/3、4/5→count−2"),
        (0x6F73DE20, "地形可见门：ctx+0x970 bit15→1，否则 bit0"),
        (0x6F73DE40, "conv：ctx+0x970 bit15→0，否则 bit6"),
        (0x6F0E34C0, "创建设备缓冲：ECX=类型, EDX=顶点数, (mode, 索引数)"),
        (0x6F0E34F0, "释放设备缓冲"),
        (0x6F0E57A0, "顶点缓冲 lock"),
        (0x6F0E5790, "索引缓冲 lock"),
        (0x6F0E6D80, "顶点缓冲 unlock"),
        (0x6F0E6D70, "索引缓冲 unlock"),
        (0x6F0E7040, "return [h+8]（顶点数）"),
        (0x6F0E55E0, "return [h+0x18]（索引数）"),
        (0x6F0E5C20, "return [h+0x14]（mode）"),
        (0x6F703B80, "缺省纯色桶：mov edx,3; jmp FUN_6f703410"),
        (0x6F703410, "桶取用"),
        (0x6F703460, "色值：色表[c] 第 4 字节换 α 表[t]"),
        (0x6F0D1200, "纯色纹理创建（8×8，回调 FUN_6f0d3760）"),
        (0x6F0D3760, "纯色像素回调"),
        (0x6F726500, "逐块灯格取点"),
        (0x6F73A830, "逐块灯色施加→FUN_6f0cc650(ECX=8, 栈=向量)"),
    ]),
    ("B5 设备层 GL 侧（E-0106／E-0212 在库面内；只到调用边界）", [
        (0x6F0F17A0, "GL 槽 26：顶点流提交（写流参数→FUN_6f0f1370）"),
        (0x6F0F1370, "顶点数组状态施加：glVertexPointer/glNormalPointer|glNormal3fv/颜色数组/UV"),
        (0x6F0E7050, "GL 槽 24：ctx+0x224:=arg"),
        (0x6F0E7030, "GL 槽 25：ctx+0x228:=arg"),
        (0x6F0F18D0, "GL 槽 27：记 mode/count/idx"),
        (0x6F0F1750, "GL 槽 28：glDrawElements"),
        (0x6F0F1B60, "GL 槽 30：统计"),
        (0x6F0E5BC0, "顶点计数统计（基）"),
        (0x6F0E5BA0, "图元计数统计（基）"),
        (0x6F0E5C50, "批计数统计（基）"),
        (0x6F0E5990, "BASE 槽 40：空体"),
        (0x6F0E5840, "槽 38：绑定块拷入 ctx+0x38c 并与 ctx+0x508 比较"),
        (0x6F0E6980, "纹理对象构造＋登记设备纹理表"),
        (0x6F0E45D0, "纹理对象构造：{需渲=1, 脏矩形 0, 宽, 高, 格式, 旗标, 上下文, 回调,…}"),
        (0x6F0EBAB0, "GL 槽 42：创建→槽 14 视口门→槽 0 上传"),
        (0x6F0F0A30, "GL 槽 14：视口面积门"),
        (0x6F0EB600, "GL 槽 0：上传（采样参数、层链、行变换、glTexImage2D/glTexSubImage2D）"),
        (0x6F0EB9B0, "GL 行变换：32bpp 交换字节 0↔2；16bpp ARGB4444→RGBA8"),
        (0x6F0E5580, "上传尾：清需渲旗"),
        (0x6F0E5040, "BASE 槽 6：写 dev+0xd4（偏好 miplevel）"),
        (0x6F0E7650, "GL 槽 6：写 dev+0xd4→FUN_6f0eb580"),
        (0x6F0EC030, "D3D 槽 6：写 dev+0xd4→FUN_6f0f0240"),
        (0x6F0E3280, "设备槽 6 的全局包装（设置 id 0x09 miplevel）"),
        (0x6F0E6B40, "纹理对象入设备延迟释放队列"),
        (0x6F0E3830, "纹理对象引用释放"),
    ]),
    ("B6 数组分配器", [
        (0x6F0E0490, "C3Vector 数组 reserve：计数:=n（无条件）；n>容量→按粒度取整扩容、新元素清零"),
        (0x6F0DE110, "u16 索引数组 reserve：容量:=n（不取整）、拷旧、释放旧；计数不动"),
        (0x6F0D6B50, "粒度体（cap 0x80）"),
        (0x6F0D6D90, "粒度体（cap 0x15）"),
        (0x6F0D3560, "数组扩容存储"),
        (0x6F0E05D0, "dword 数组 reserve"),
    ]),
    ("B7 偏好／控制台／标志位写方", [
        (0x6F023310, "设置应用总机 FUN_6f023310(id, v)（E-0127）"),
        (0x6F76F820, "texquality≠0 → ctx+0x970 |= 0x4000"),
        (0x6F76F240, "→FUN_6f73d850(ctx, v==0)"),
        (0x6F76F6C0, "unitshadows → ctx+0x970 bit8"),
        (0x6F771060, "地形 ctx 单例 getter：[0x6fbee158]，空则 new 0x22f0→FUN_6f70be00"),
        (0x6F732820, "标志变更通知 FUN_6f732820(ctx, mask)"),
        (0x6F70A6C0, "控制台命令 termesh：翻转 ctx+0x150 并打印"),
        (0x6F73D8D0, "ctx+0x150 设置体"),
        (0x6F742970, "ctx+0x150 getter"),
        (0x6F70E240, "WaterDataCacheNode 字段清零族（位移 0x150 撞面，非地形 ctx）"),
        (0x6F770510, "〔无引用〕ctx+0x970 ^= 0x80"),
        (0x6F76CA70, "〔无引用〕ctx+0x970 ^= mask"),
        (0x6F73CF60, "〔无引用〕通用标志置位"),
        (0x6F73DF60, "〔无引用〕bit1 置/清"),
    ]),
    ("B8 迷雾色 LUT 与配置读入", [
        (0x6F71F040, "色 LUT 构建（表号, &A, &B, &C）"),
        (0x6F71EF30, "32bpp 渐变段"),
        (0x6F71EDE0, "16bpp 渐变段（ARGB4444）"),
        (0x6F701D50, "配置色读入：键的连续 4 个值打包成字节 0..3"),
        (0x6F701FB0, "配置 int 读（节, 键, 序号）"),
        (0x6F18AFF0, "INI int 读"),
        (0x6F1897B0, "键链表按序号取值"),
        (0x6F18AC30, "串转 int／四字符码"),
    ]),
    ("B9 杂项／任务书 Q6／地形 ctx 构造", [
        (0x6F7262B0, "格四角层 min/max（栈参＝列, 行, &min, &max）"),
        (0x6F72C2F0, "双线性 z＋法线"),
        (0x6F714650, "格角吸附"),
        (0x6F722130, "槽索引缓冲重建/释放"),
        (0x6F7209C0, "释放全部块节点缓冲"),
        (0x6F72F0C0, "开关≠0 时对无句柄的组 FUN_6f73f430(…,1)"),
        (0x6F70BE00, "地形 ctx 构造（+0x150=0、+0x95c=−1、+0x970=0x7d91）"),
    ]),
    ("B10 初始化 thunk", [
        (0x6F017BB0, "DAT_6fbede6c = 128.0f × (−2.0f)"),
        (0x6F017BF0, "DAT_6fbede94 初始化"),
        (0x6F017C10, "DAT_6fbede98 初始化"),
    ]),
]

XREF_KEY = [0x6F736D50, 0x6F7370A0, 0x6F736C20, 0x6F736980, 0x6F72ABD0, 0x6F7217B0, 0x6F727210, 0x6F7424C0, 0x6F7424E0,
            0x6F73EDE0, 0x6F742500, 0x6F737620, 0x6F737500, 0x6F737400, 0x6F737310, 0x6F73D8B0, 0x6F729FC0, 0x6F73D850,
            0x6F721A50, 0x6F741770, 0x6F73F750, 0x6F73F580, 0x6F7424B0, 0x6F740DF0, 0x6F741B90, 0x6F740AC0, 0x6F740DA0,
            0x6F725030, 0x6F73F430, 0x6F0E38A0, 0x6F0E37E0, 0x6F705090, 0x6F705120, 0x6F703B80, 0x6F0D1200, 0x6F726500,
            0x6F73A830, 0x6F0E5040, 0x6F0E3280, 0x6F70A6C0, 0x6F73D8D0, 0x6F742970, 0x6F76F820, 0x6F76F240, 0x6F76F6C0,
            0x6F71F040, 0x6F701D50, 0x6F701FB0]

VT = [("BASE", 0x6F95D738), ("D3D", 0x6F95D87C), ("GL", 0x6F95D960)]
GL_SLOT_PINS = {6: 0x6F0E7650, 14: 0x6F0F0A30, 0: 0x6F0EB600, 24: 0x6F0E7050, 25: 0x6F0E7030, 26: 0x6F0F17A0,
                27: 0x6F0F18D0, 28: 0x6F0F1750, 30: 0x6F0F1B60, 38: 0x6F0E5840, 42: 0x6F0EBAB0}
BASE_SLOT_PINS = {6: 0x6F0E5040, 40: 0x6F0E5990}
D3D_SLOT_PINS = {6: 0x6F0EC030, 40: 0x6F0EE890}
THUNK_JMPS = [(0x6F7424B0, 0x6F718400), (0x6F740DF0, 0x6F7160F0), (0x6F741B90, 0x6F7178D0)]
CALL_6F727A69 = 0x6F727660
GATE_SKIRT = 0x6FB6A5F0
GATE_NEIGHBORS = [0x6FB6A5EC, 0x6FB6A5F0, 0x6FB6A5F4, 0x6FB6A5F8, 0x6FB6A608, 0x6FB6A60C, 0x6FB6A610, 0x6FB6A61C,
                  0x6FB6A624, 0x6FB6A628]
DEAD_CANDIDATES = [0x6F770510, 0x6F76CA70, 0x6F7703C0, 0x6F770470, 0x6F770490, 0x6F7704D0, 0x6F770530, 0x6F770550,
                   0x6F770590, 0x6F7703A0, 0x6F76C660, 0x6F73CF60, 0x6F73DF60]
LIVE_SETTERS = [0x6F76F820, 0x6F76F6C0, 0x6F76F240, 0x6F76F2B0, 0x6F76F750, 0x6F76F8D0, 0x6F76F4A0, 0x6F76E960]
CMD_TABLE = (0x6FA58328, 0x6FA58354)       # {名串指针, 处理函数} 对，含 termesh
SETTINGS_TABLE = (0x6F023844, 0x6F0238BC, 5, 0x3B)
FOG_KEYS = [("FoggedTerrain", 0x6FA5902C), ("BoundaryTerrain", 0x6FA5903C), ("FoggedBoundaryTerrain", 0x6FA5904C),
            ("FoggedObject", 0x6FA59064), ("BoundaryObject", 0x6FA59074), ("FoggedBoundaryObject", 0x6FA59084),
            ("DarkMaskedTerrain", 0x6FA5909C), ("DarkMaskedObject", 0x6FA590B0), ("BlackMaskedTerrain", 0x6FA590C4),
            ("BlackMaskedObject", 0x6FA590D8)]
FOG_SECTION_VA = 0x6F98DAAC
COLOR_TABLE_VA, ALPHA_TABLE_VA = 0x6FB6A558, 0x6FA54518
PRIM_MODE_VA, MAG_VA, MIN_VA, IFMT_VA = 0x6FB66D8C, 0x6F95FA30, 0x6F95FA20, 0x6F95FA40
CONSTS = [(0x6FB6A6A4, "裙边长度因子"), (0x6F9517A0, "裙边长度因子"), (0x6FB6A508, "表 2 起点色／辅助纹理级缺省值"),
          (0x6FB6A50C, "FUN_6f7240e0 缺省色"), (0x6FA4D4D8, "ctx+0x9a4（16bpp）"), (0x6FA59530, "ctx+0x9a4（32bpp）"),
          (0x6F956AB0, "255.0"), (0x6F990814, "termesh 打印"), (0x6F990818, "termesh 打印"), (0x6FA58F90, "termesh 格式串"),
          (0x6F95FA50, "GL 纹理源文件名串")]


def collect(L):
    def out(s=""):
        L.append(s)
    return out


def _cstr(m, va):
    return m.r(va, 96).split(b"\0")[0].decode("latin-1") if va else ""


def sha_bytes(b):
    return hashlib.sha256(b).hexdigest()


# ---------------- B／C ----------------

def run_bodies(img, out):
    entries, refs = [], set()
    for title, items in GROUPS:
        out("")
        out("######## %s ########" % title)
        for va, role in items:
            out("")
            out("---- FUN_%08x：%s ----" % (va, role))
            _b, r = Z.dump_body(img, va, out)
            refs.update(r)
            entries.append(va)
    out("")
    out("== C. 函数体引用到的绝对地址常量（按地址序；仅列有原始字节者）==")
    for va in sorted(refs):
        o = img.va2off(va)
        if o is None:
            out("  0x%08x  %s" % (va, Z.describe_ref(img, va)))
            continue
        raw = img.data[o:o + 4]
        w = int.from_bytes(raw, "little")
        out("  0x%08x  %s  bytes=%s  u32=0x%08x  f32=%r  int=%d  %s" % (
            va, Z.sec_of(img, va), raw.hex(), w, Z.f_of(w), int.from_bytes(raw, "little", signed=True),
            Z.describe_ref(img, va)))
    return sorted(set(entries)), refs


# ---------------- D ----------------

def load_fog(mpq, W44D):
    """UI\\MiscData.txt 的 [FogOfWar] 节（生效档＝E-0130 覆盖序首中）。返回 dict(src, size, sha, order, vals)。"""
    src, data, sha = mpq.read("UI" + W44D.BS + "MiscData.txt")
    text = data.decode("latin-1")
    sec = text.split("[FogOfWar]", 1)[1].split("\n[", 1)[0]
    order, vals = [], {}
    for ln in sec.splitlines():
        ln = ln.strip()
        if not ln or ln.startswith("//") or "=" not in ln:
            continue
        k, v = ln.split("=", 1)
        order.append(k.strip())
        vals[k.strip()] = v.strip()
    return dict(src=src, size=len(data), sha=sha, order=order, vals=vals)


def run_tables(img, out, fog):
    out("")
    out("== D. 表与常量（Game.dll 直读；thunk 值＝unicorn 执行真身后的读数）==")
    out("  缺省纯色桶色表 DAT_6fb6a558（22 dword，下标=色类 c）与 α 表 @0x6fa54518（下标 t；FUN_6f703b80 走 t=3）：")
    for c in range(22):
        w = Z.word(img, COLOR_TABLE_VA + 4 * c)
        out("    c=%2d  u32=0x%08x  字节(内存序)=%3d,%3d,%3d  高字节=0x%02x" % (c, w, w & 255, (w >> 8) & 255, (w >> 16) & 255, w >> 24))
    o = img.va2off(ALPHA_TABLE_VA)
    out("  α 表 @0x6fa54518 bytes=%s" % img.data[o:o + 4].hex())
    pm = struct.unpack("<7I", img.data[img.va2off(PRIM_MODE_VA):img.va2off(PRIM_MODE_VA) + 28])
    out("  图元模式表 DAT_6fb66d8c（7 dword；glDrawElements 的 mode 取此表[内部 mode]）=%s" % " ".join("0x%x" % v for v in pm))
    for nm, va in (("MAG", MAG_VA), ("MIN", MIN_VA), ("IFMT", IFMT_VA)):
        t = struct.unpack("<4I", img.data[img.va2off(va):img.va2off(va) + 16])
        out("  GL 采样/内部格式表 %s @0x%08x=%s" % (nm, va, " ".join("0x%04x" % v for v in t)))
    for va, nm in CONSTS:
        s = Z.cstr(img, va)
        out("  const 0x%08x  %-28s %s" % (va, nm, ("str=%r" % s) if s else Z.describe_ref(img, va)))
    r = S.rig()                       # rig() 先执行三初始化 thunk 真身
    for va in (0x6FBEDE6C, 0x6FBEDE94, 0x6FBEDE98):
        out("  初始化 thunk 真身执行后 DAT_%08x bits=%08x f32=%r" % (va, r.m.r32(va), r.m.rf(va)))
    out("  FogOfWar 配色节：UI\\MiscData.txt 生效档=%s size=%d sha256=%s" % (fog["src"], fog["size"], fog["sha"]))
    for k in fog["order"]:
        out("    %-24s = %s" % (k, fog["vals"][k]))
    missing = [k for k, _ in FOG_KEYS if k not in fog["vals"]]
    out("  FUN_6f729fc0 所读 10 键缺失=%s" % (missing or "无"))
    return dict(prim=list(pm), fog_missing=missing, thunk=[r.m.r32(v) for v in (0x6FBEDE6C, 0x6FBEDE94, 0x6FBEDE98)],
                thunk_f=[r.m.rf(v) for v in (0x6FBEDE6C, 0x6FBEDE94, 0x6FBEDE98)])


# ---------------- E ----------------

def run_vtables(img, out):
    out("")
    out("== E. 渲染设备三虚表（.?AVCGxDevice@@／CGxDeviceD3d／CGxDeviceOpenGl）==")
    tabs = {}
    for nm, va in VT:
        t = struct.unpack("<46I", img.data[img.va2off(va):img.va2off(va) + 4 * 46])
        tabs[nm] = t
        rtti = Z.cstr(img, Z.word(img, Z.word(img, va - 4) + 0xC) + 8, 64)
        out("  %-4s vt=0x%08x rtti=%r" % (nm, va, rtti))
        for i in range(46):
            out("    slot %2d +0x%02x  0x%08x" % (i, 4 * i, t[i]))
    return tabs


# ---------------- F ----------------

def _disp_sites(img, lo, hi, disp):
    """位移==disp 的非栈内存操作数站：(宿主入口, 站址, 文本, 是否写, 助记符, 立即数|None)。"""
    def pred(g):
        res = []
        for op in g.operands:
            if op.type == X86_OP_MEM and op.mem.disp == disp and g.reg_name(op.mem.base) not in ("ebp", "esp", "eip"):
                w = bool(op.access & capstone.CS_AC_WRITE)
                imm = None
                for o2 in g.operands:
                    if o2.type == X86_OP_IMM:
                        imm = o2.imm & 0xFFFFFFFF
                res.append("%s %s   [%s]§%s§%s" % (g.mnemonic, g.op_str, "W" if w else "R", g.mnemonic, "" if imm is None else "%x" % imm))
        return res
    out_ = []
    for e, va, t in FACTS._sweep_sites(img, lo, hi, pred):
        head, rest = t.split("   [", 1)
        acc, mn, imms = rest.split("§")
        out_.append((e, va, head + "   [" + acc.rstrip("]") + "]", acc.rstrip("]") == "W", mn, int(imms, 16) if imms else None))
    return out_


def _reachable(img, xr_all, fn):
    return len(xr_all.get(fn, [])), img.data.count(struct.pack("<I", fn))


def run_gates(img, out):
    out("")
    out("== F. 门与写方 ==")
    out("-- F1 裙边门 0x6fb6a5f0：全镜像 dword 出现点与指令级分类（通道①）")
    img._target = GATE_SKIRT
    hits = img.find_dwords(GATE_SKIRT)
    cnt, w_sites, unresolved, class_rows = {}, [], 0, []
    for s, off in hits:
        if s[0] != ".text":
            out("  [非 .text] %s va=%s" % (s[0], ("0x%08x" % img.off2va(off)) if img.off2va(off) is not None else "?"))
            continue
        rr = img.resolve(off)
        if rr is None:
            out("  UNRESOLVED va=0x%08x" % img.off2va(off))
            unresolved += 1
            continue
        cls, sub = img.classify(rr["ins"], rr["va"])
        cnt[cls] = cnt.get(cls, 0) + 1
        if cls == "W":
            w_sites.append(rr["start"])
        class_rows.append((cls, rr["start"], rr["entry"], rr["ins"].mnemonic, rr["ins"].op_str))
        out("  %-8s site=0x%08x fn=0x%08x(v%d%s)  %-6s %s   [%s]" % (
            cls, rr["start"], rr["entry"], rr["votes"], "·单锚点+序言回溯一致" if rr["weak"] else "",
            rr["ins"].mnemonic, rr["ins"].op_str, sub))
    out("  分类计数=%s  UNRESOLVED=%d  写站=%s" % (" ".join("%s:%d" % kv for kv in sorted(cnt.items())), unresolved,
                                              " ".join("0x%08x" % w for w in w_sites) or "无"))
    lo, hi = min(GATE_NEIGHBORS), max(GATE_NEIGHBORS)
    out("-- F1 裙边门邻域静态开关（通道②：全 .text 绝对地址操作数扫描 [0x%08x, 0x%08x]；读/写分列）" % (lo, hi))

    def pred(g):
        res = []
        for op in g.operands:
            va = None
            if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0:
                va = op.mem.disp & 0xFFFFFFFF
            elif op.type == X86_OP_IMM and g.imm_size == 4:
                va = op.imm & 0xFFFFFFFF
            if va is not None and lo <= va <= hi:
                acc = "W" if (op.access & capstone.CS_AC_WRITE) else "R"
                res.append("abs 0x%08x %s  %s %s§0x%08x§%s" % (va, acc, g.mnemonic, g.op_str, va, acc))
        return res
    gate_refs = []
    for e, va, t in FACTS._sweep_sites(img, img.tva, img.tva + img.tn, pred):
        head, va_s, acc = t.split("§")
        gate_refs.append((e, va, head, int(va_s, 16), acc == "W"))
        out("  fn=0x%08x  0x%08x: %s" % (e, va, head))
    gate_writes = [g_ for g_ in gate_refs if g_[4]]
    vals = {}
    for v in GATE_NEIGHBORS:
        vals[v] = Z.word(img, v)
        out("  盘面值 0x%08x = 0x%08x  引用站=%d（写 %d）" % (
            v, vals[v], sum(1 for g_ in gate_refs if g_[3] == v), sum(1 for g_ in gate_writes if g_[3] == v)))
    ptrs = sum(img.data.count(struct.pack("<I", v)) for v in GATE_NEIGHBORS)
    ptr_hits = sum(len(img.find_dwords(v, [s_ for s_ in img.secs if not (s_[5] & 0x20000000)])) for v in GATE_NEIGHBORS)
    out("  邻域地址在全文件的 dword 出现点合计=%d（含上列指令操作数；数据节指针另计=%d）" % (ptrs, ptr_hits))

    out("-- F2 ctx+0x95c（线框替代色类）：全 .text 位移 0x95c 存取站（带外一并列入）")
    s95c = _disp_sites(img, img.tva, img.tva + img.tn, 0x95C)
    for e, va, t, w, mn, imm in s95c:
        out("  fn=0x%08x  0x%08x: %s%s%s" % (e, va, t, "" if imm is None else "  立即数=0x%x" % imm,
                                          "" if TERRAIN_LO <= e < TERRAIN_HI else "   〔宿主在地形地址带外〕"))
    out("  在档体文本互证（通道②）：evidence/raw 全量体文本中含 '+ 0x95c]' 的函数")
    arc95c = archived_disp("+ 0x95c]")
    for a, fs in arc95c:
        out("    0x%s  %s" % (a, " ".join(sorted(fs))))

    out("-- F3 ctx+0x970（地形标志字）：全 .text 位移 0x970 存取站；写站标宿主可达性（E8/E9 站数, 地址 dword 出现数）与立即数")
    s970 = _disp_sites(img, img.tva, img.tva + img.tn, 0x970)
    hosts = sorted(set(e for e, _va, _t, w, _mn, _imm in s970 if w))
    xr_w = Z.xref_index(img, set(hosts) | set(DEAD_CANDIDATES) | set(LIVE_SETTERS))
    reach = {e: _reachable(img, xr_w, e) for e in hosts}
    w970 = []
    for e, va, t, w, mn, imm in s970:
        line = "  fn=0x%08x  0x%08x: %s" % (e, va, t)
        if w:
            ns, nd = reach[e]
            line += "   ⇐ 宿主可达性 E8/E9=%d dword=%d%s" % (ns, nd, "" if imm is None else "  立即数=0x%x" % imm)
            w970.append((e, va, mn, imm, ns + nd))
        out(line)
    # 可达（有静态引用）且非构造的写方：or/mov 立即数＝可置位；and 立即数＝只清位；xor/or 寄存器＝掩码未知
    live_w = [x for x in w970 if x[4] and x[0] != 0x6F70BE00]
    set_bits, unknown = set(), []
    for e, va, mn, imm, _r in live_w:
        if mn in ("or", "mov") and imm is not None:
            set_bits |= set(b for b in range(16) if imm & (1 << b))
        elif mn in ("xor", "or") and imm is None:
            unknown.append((e, va))
    out("  可达非构造写方=%d 站：可置位掩码=0x%04x；掩码未知（寄存器操作数）=%s" % (
        len(live_w), sum(1 << b for b in set_bits), " ".join("0x%08x@0x%08x" % (e, va) for e, va in unknown) or "无"))
    bit_writers = {}
    for b in (6, 7, 15):
        bit_writers[b] = sorted(set("0x%08x" % e for e, _va, mn, imm, r_ in w970
                                    if mn in ("or", "mov", "xor") and ((imm is not None and imm & (1 << b)) or (mn == "xor" and imm is None))))
    bit_live = {b: sorted(set("0x%08x" % e for e, _va, mn, imm, r_ in w970 if r_ and e != 0x6F70BE00 and e in bit_writers[b]))
                for b in (6, 7, 15)}
    out("  位 6/7/15 的全部写方（or/mov/xor 立即数含该位，或 xor 寄存器）＝%s；其中运行期可达（有静态引用且非构造）＝%s" % (
        {b: v for b, v in bit_writers.items()}, {b: v for b, v in bit_live.items()}))

    out("-- F4 ctx+0x150（termesh 开关）：地形地址带 [0x%08x,0x%08x) 位移 0x150 存取站；写站标宿主可达性与对象来源线索"
        % (TERRAIN_LO, TERRAIN_HI))
    s150 = _disp_sites(img, TERRAIN_LO, TERRAIN_HI, 0x150)
    hosts150 = sorted(set(e for e, _va, _t, w, _mn, _imm in s150 if w))
    xr_150 = Z.xref_index(img, set(hosts150) | {0x6F70A6C0, 0x6F771060, 0x6F70BE00})
    w150 = []
    for e, va, t, w, mn, imm in s150:
        line = "  fn=0x%08x  0x%08x: %s" % (e, va, t)
        if w:
            ns, nd = _reachable(img, xr_150, e)
            # 对象来源线索：宿主体内或其调用方（一层）体内是否调用地形单例 getter FUN_6f771060／引用地形 ctx 全局
            # 0x6fbede64／单例槽 0x6fbee158
            own = _terrain_hint(Z.body(img, e))
            callers_ = set()
            for va2, _kind in xr_150.get(e, []):
                ent2, _how = Z.site_entry(img, img.va2off(va2))
                if ent2 is not None:
                    callers_.add(ent2)
            via = sorted(c_ for c_ in callers_ if _terrain_hint(Z.body(img, c_)))
            hint = own + ["调用方 0x%08x" % c_ for c_ in via]
            line += "   ⇐ 宿主可达性 E8/E9=%d dword=%d；地形对象线索=%s" % (ns, nd, "、".join(hint) or "无")
            w150.append((e, va, mn, imm, ns + nd, hint))
        out(line)
    callers = {}
    for fn in (0x6F73D8D0, 0x6F70BE00):
        ents = {}
        for va, kind in xr_150.get(fn, []):
            ent, _how = Z.site_entry(img, img.va2off(va))
            ents.setdefault(ent, []).append(va)
        callers[fn] = sorted(e for e in ents if e is not None)
        out("  FUN_%08x 的调用站宿主入口=%s" % (fn, " ".join("0x%08x" % e for e in callers[fn]) or "无"))

    out("-- F5 无引用函数判定（两通道：全文件地址 dword 出现数=0 ∧ E8/E9 rel32 站数=0）")
    dead = {}
    for fn in DEAD_CANDIDATES:
        dead[fn] = _reachable(img, xr_w, fn)
        out("  FUN_%08x  E8/E9=%d  dword=%d" % (fn, dead[fn][0], dead[fn][1]))
    out("  对照（有引用的设置体与命令处理函数）：")
    live = {}
    for fn in LIVE_SETTERS + [0x6F70A6C0]:
        live[fn] = _reachable(img, xr_w, fn)
        out("  FUN_%08x  E8/E9=%d  dword=%d" % (fn, live[fn][0], live[fn][1]))

    out("-- F6 增量链接形尾跳 thunk（push ebp; mov ebp,esp; pop ebp; jmp rel32）与勘正候选 4 的调用目标（字节直读）")
    th = {}
    for a, target in THUNK_JMPS:
        o_ = img.va2off(a)
        rel = struct.unpack_from("<i", img.data, o_ + 5)[0]
        th[a] = (img.data[o_:o_ + 9].hex(), a + 9 + rel)
        out("  FUN_%08x bytes=%s → 0x%08x（期望 0x%08x）" % (a, th[a][0], a + 9 + rel, target))
    o_ = img.va2off(0x6F727A69)
    rel = struct.unpack_from("<i", img.data, o_ + 1)[0]
    call_tgt = 0x6F727A69 + 5 + rel
    out("  0x6f727a69 bytes=%s → call 0x%08x（期望 0x%08x；0x6f726660 处字节=%s）" % (
        img.data[o_:o_ + 5].hex(), call_tgt, CALL_6F727A69, img.data[img.va2off(0x6F726660):img.va2off(0x6F726660) + 4].hex()))

    out("-- F7 控制台命令表条目（{名串指针, 处理函数} 对）")
    a0, a1 = CMD_TABLE
    cmds = {}
    for va in range(a0, a1 + 1, 8):
        nm = Z.cstr(img, Z.word(img, va))
        h = Z.word(img, va + 4)
        cmds[nm] = h
        out("  0x%08x  %-14r → 0x%08x" % (va, nm, h))

    out("-- F8 设置分派跳表（FUN_6f023310：key−5 的字节索引表 @0x6f0238bc → 目标表 @0x6f023844）")
    jt, ji, base, n = SETTINGS_TABLE
    idx = img.data[img.va2off(ji):img.va2off(ji) + n]
    tg = struct.unpack("<%dI" % (max(idx) + 1), img.data[img.va2off(jt):img.va2off(jt) + 4 * (max(idx) + 1)])
    keys = {}
    for i, b_ in enumerate(idx):
        keys[base + i] = tg[b_]
    for k in (0x08, 0x09, 0x0B, 0x0E):
        out("  key 0x%02x → 0x%08x" % (k, keys[k]))
    return dict(gate_cnt=cnt, gate_rows=class_rows, gate_w=w_sites, gate_unres=unresolved, gate_vals=vals, gate_refs=gate_refs,
                gate_writes=gate_writes, gate_ptr_hits=ptr_hits, s95c=s95c, arc95c=[a for a, _f in arc95c], s970=s970, live_w=live_w,
                set_bits=set_bits, unknown=unknown, bit_writers=bit_writers, bit_live=bit_live, w150=w150, callers=callers,
                dead=dead, live=live, thunks=th, call_tgt=call_tgt, cmds=cmds, keys=keys)


TERRAIN_TOKENS = ("call 0x6f771060", "0x6fbede64", "0x6fbee158")


def _terrain_hint(b):
    txt = " ".join("%s %s" % (g.mnemonic, g.op_str) for g in b["ins"])
    return ["本体:" + t for t in TERRAIN_TOKENS if t in txt]


def archived_disp(token):
    """在档 Ghidra 体文本里含 token 的函数地址（通道②；单遍扫 evidence/raw）。返回 [(地址, {文件名…})]。"""
    res = {}
    for fp in sorted(Z.RAW.glob("*.json")):
        try:
            d = json.loads(Path(fp).read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []) or []:
            if r.get("isError"):
                continue
            call = r.get("call") or {}
            args = call.get("args") or {}
            a = str(args.get("procedure") or args.get("address") or "")
            for c in (r.get("result") or {}).get("content", []) or []:
                try:
                    p = json.loads(c.get("text", ""))
                except Exception:
                    continue
                norm = p.get("normalized_result") if isinstance(p, dict) else None
                if isinstance(norm, str) and token in norm:
                    acc = []
                    Z._walk_pseudo(norm, acc)
                    for pa, text in acc:
                        if token in text:
                            res.setdefault(str(pa).lower(), set()).add(Path(fp).name)
                    if a and not acc:
                        res.setdefault(a.lower(), set()).add(Path(fp).name)
    return sorted(res.items())


# ---------------- H ----------------

def collect_asm(files):
    """在档 procedure_assembly（单遍）：{地址: [(文件名, sha, 文本)]}。"""
    out = {}
    for fp in files:
        try:
            d = json.loads(Path(fp).read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []) or []:
            if r.get("isError"):
                continue
            call = r.get("call") or {}
            if call.get("tool") != "procedure_assembly":
                continue
            key = str((call.get("args") or {}).get("procedure", "")).lower()
            if not key:
                continue
            for c in (r.get("result") or {}).get("content", []) or []:
                try:
                    p = json.loads(c.get("text", ""))
                except Exception:
                    continue
                norm = p.get("normalized_result") if isinstance(p, dict) else None
                if isinstance(norm, str) and norm.strip():
                    out.setdefault(key, []).append((Path(fp).name, Z.sha256_file(fp), norm))
    return out


def _is_pad_like(g):
    """对齐填充形（Ghidra 函数汇编省略不可达填充）：lea r,[r]／lea esp,[esp]／nop／int3／xchg 与 mov 的同寄存器形。"""
    same2 = re.fullmatch(r"(\w+), \1", g.op_str) is not None
    return ((g.mnemonic == "lea" and re.fullmatch(r"(\w+), \[\1\]", g.op_str) is not None)
            or g.mnemonic in ("nop", "int3") or (g.mnemonic in ("xchg", "mov") and same2))


def run_archived(img, out, entries):
    out("")
    out("== H1. 跨通道互证：在档 Ghidra procedure_assembly vs 本窗 capstone（地址边界集合＋归一后逐指令文本）==")
    asm = collect_asm(sorted(Z.RAW.glob("*.json")))
    res = []
    for va in entries:
        b = Z.body(img, va)
        by = {g.address: g for g in b["ins"]}
        for fn, sha, text in asm.get("0x%08x" % va, []):
            c = Z.compare_asm(b["ins"], text)
            pad_ext = (not c["same_set"]) and (not c["only_gh"]) and all(_is_pad_like(by[a]) for a in c["only_cap"])
            ok_ext = (c["same_set"] or c["truncated"] or pad_ext) and not c["diffs"]
            kinds = sorted(set((by[a].mnemonic + " " + by[a].op_str) for a in c["only_cap"] if a in by)) if pad_ext else []
            res.append((va, fn, c, ok_ext, pad_ext))
            out("0x%08x  %-46s raw_sha=%s  边界集合同=%s  capstone=%d 条 Ghidra=%d 条  共同地址归一后不同=%d%s%s%s" % (
                va, fn, sha[:12], c["same_set"], c["n_cap"], c["n_gh"], len(c["diffs"]),
                "  〔仅差对齐填充〕" if c["padding_only"] else "",
                "  〔仅差对齐填充·扩充形：%s〕" % "；".join(kinds) if (pad_ext and not c["padding_only"]) else "",
                "  〔capstone 函数末早于 Ghidra 末〕" if c["truncated"] else ""))
            for a, x, y in c["diffs"][:8]:
                out("    0x%08x  capstone[%s]  Ghidra[%s]" % (a, x, y))
    out("-- 比对 %d 份：边界全同且零差异 %d 份；仅差对齐填充（w44e 判据）%d 份；仅差对齐填充（扩充形，含 mov 同寄存器）%d 份；"
        "被 capstone 函数末截断 %d 份；扩充判据零差异 %d 份" % (
            len(res), sum(1 for r_ in res if r_[2]["same_set"] and not r_[2]["diffs"]),
            sum(1 for r_ in res if r_[2].get("padding_only")), sum(1 for r_ in res if r_[4] and not r_[2].get("padding_only")),
            sum(1 for r_ in res if r_[2]["truncated"]), sum(1 for r_ in res if r_[3])))
    return res


def archived_diff(img, rows, out):
    """H2 的「异」行：重算两侧直调集合并列出差集。返回 {地址: (仅 capstone, 仅在档)}。"""
    files = sorted(Z.RAW.glob("*.json"))
    res = {}
    out("  -- H2「异」行差集（在档体文本缺/多的直调；字节为准）")
    for va, kind, fn, same_seq, same_set, verdict in rows:
        if same_set:
            continue
        b = Z.body(img, va)
        cap, _nimp = FACTS._capstone_calls(img, Z, b)
        best = None
        for f2, _sha, k2, text in Z.ghidra_texts(files, va):
            if k2 == kind and Path(f2).name == fn and (best is None or len(text) > len(best)):
                best = text
        arc = FACTS._archived_calls(img, Z, va, b["end"], kind, best) if best else []
        only_cap, only_arc = sorted(set(cap) - set(arc)), sorted(set(arc) - set(cap))
        res[va] = (only_cap, only_arc)
        out("    0x%08x 形态=%s：仅 capstone=%s；仅在档=%s" % (va, kind, " ".join("0x%08x" % t for t in only_cap) or "无",
                                                       " ".join("0x%08x" % t for t in only_arc) or "无"))
    return res


# ---------------- I ----------------

def _lut_model(setting, a, b_, c_):
    """手写模型 LUT 字节串（模型吃 4 字节色元组；此处由 dword 的内存字节序给出）。"""
    cols = [struct.pack("<I", v & 0xFFFFFFFF) for v in (a, b_, c_)]
    return b"".join(v.to_bytes(4 if not setting else 2, "little")
                    for v in (M.lut_rgba if not setting else M.lut_u16)(*cols))


def fog_vectors(fog, out):
    """FogOfWar 配色→dword（FUN_6f701d50 真身、FUN_6f701fb0 替身供值）→四表 LUT（FUN_6f71f040 真身 vs 模型）。"""
    from unicorn import x86_const as xr
    r = S.rig()
    m = r.m
    calls = []

    def stub(mm, ab):
        sec = _cstr(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX))
        key = _cstr(mm, mm.mu.reg_read(xr.UC_X86_REG_EDX))
        i = mm.r32(ab)
        calls.append((sec, key, i))
        toks = [t.strip() for t in fog["vals"].get(key, "").split(",")]
        return (1, int(toks[i]) if i < len(toks) and toks[i].isdigit() else 0)
    r.hook(0x6F701FB0, 1, stub)
    colors, badc = {}, 0
    for key, kva in FOG_KEYS:
        outp = m.alloc(4)
        m.w32(outp, 0xDEADBEEF)
        calls.clear()
        esp_ok = m.call(0x6F701D50, args=(kva, 0), ecx=outp, edx=FOG_SECTION_VA)[1] == S.STACK_TOP - 0x100
        toks = [int(t) for t in fog["vals"][key].split(",")[:4]]
        # 字节 packing 以真身读数为准：第 1 个值落字节 3（α位）、第 4 个落字节 0 ⇒ dword=0xAARRGGBB，INI 元组序=(A,R,G,B)
        want = (toks[0] << 24) | (toks[1] << 16) | (toks[2] << 8) | toks[3]
        got = m.r32(outp)
        ok = got == want and esp_ok and calls == [("FogOfWar", key, i) for i in range(4)]
        badc += not ok
        colors[key] = got
    out("  配色读入 FUN_6f701d50 真身×10 键（FUN_6f701fb0 替身按 (节, 键, 序号) 供 MiscData 值；调用序＝键的序号 0..3）：不符=%d" % badc)
    for key, _ in FOG_KEYS:
        out("    %-24s dword=0x%08x（0xAARRGGBB；INI 元组序=(A,R,G,B)）" % (key, colors[key]))
    r2 = S.rig()
    tables = {}
    U = 0xFFFFFFFF                                                   # 表 0 起点色 [0x6fbeda0c]：BSS、无写方 ⇒ 真值按 0 另列，此处仅为向量参数
    for masked in ("Black", "Dark"):
        tv = [(0, (U, colors["FoggedTerrain"], colors[masked + "MaskedTerrain"])),
              (1, (colors["BoundaryTerrain"], colors["FoggedBoundaryTerrain"], colors[masked + "MaskedTerrain"])),
              (2, (0xFFFFFFFF, colors["FoggedObject"], colors[masked + "MaskedObject"])),
              (3, (colors["BoundaryObject"], colors["FoggedBoundaryObject"], colors[masked + "MaskedObject"]))]
        for cid, (a, b_, c_) in tv:
            for setting in (0, 1):
                res = S.run_lut(r2, setting, cid, a, b_, c_)
                data = res["rgba"] if not setting else res["u16"]
                model = _lut_model(setting, a, b_, c_)
                tables[(masked, cid, setting)] = (sha_bytes(data), data == model)
    for k in sorted(tables):
        out("    LUT 变体=%s 表=%d %s sha256=%s 真身==模型=%s" % (
            k[0], k[1], "16bpp" if k[2] else "32bpp", tables[k][0], tables[k][1]))
    okl = all(v[1] for v in tables.values())
    # 表 0 起点色真值按 BSS 0 的变体（表 0 仅起点色不同）
    t0 = {}
    for masked in ("Black", "Dark"):
        for setting in (0, 1):
            res = S.run_lut(r2, setting, 0, 0, colors["FoggedTerrain"], colors[masked + "MaskedTerrain"])
            data = res["rgba"] if not setting else res["u16"]
            model = _lut_model(setting, 0, colors["FoggedTerrain"], colors[masked + "MaskedTerrain"])
            t0[(masked, setting)] = (sha_bytes(data), data == model)
    for k in sorted(t0):
        out("    LUT 变体=%s 表=0 %s 起点色=0（BSS 初值）sha256=%s 真身==模型=%s" % (
            k[0], "16bpp" if k[1] else "32bpp", t0[k][0], t0[k][1]))
    return dict(colors=colors, badc=badc, tables=tables, t0=t0, lut_ok=okl and all(v[1] for v in t0.values()))


# ---------------- 自检 ----------------

def self_check(res, cmp_rows, corpus, out):
    bad = []

    def need(label, ok):
        out("  [%s] %s" % ("OK" if ok else "FAIL", label))
        if not ok:
            bad.append(label)
    out("")
    out("== 自检 ==")
    g = res["gates"]
    need("裙边门：全镜像 dword 出现点恰 1 处、全解析为读（cmp，宿主 FUN_6f736d50）、无写站无取址站",
         g["gate_unres"] == 0 and not g["gate_w"] and not any(k.startswith("A") for k in g["gate_cnt"])
         and g["gate_rows"] == [("R", 0x6F736D7F, 0x6F736D50, "cmp", "dword ptr [0x6fb6a5f0], 0")])
    need("裙边门盘面值=0（门关⇒裙边体恒早退）", g["gate_vals"][GATE_SKIRT] == 0)
    need("裙边门邻域 10 个静态开关：全 .text 写站=0、引用站 10 处全为读（9 址有引用，0x6fb6a628 两读、0x6fb6a5f4 无引用）、数据节零指针",
         not g["gate_writes"] and len(g["gate_refs"]) == 10 and all(x[3] in GATE_NEIGHBORS for x in g["gate_refs"])
         and g["gate_ptr_hits"] == 0 and g["gate_vals"][0x6FB6A5F4] == 1)
    w95 = [(e, imm) for e, _va, _t, w, _mn, imm in g["s95c"] if w]
    r95 = sorted(set(e for e, _va, _t, w, _mn, _imm in g["s95c"] if not w and TERRAIN_LO <= e < TERRAIN_HI))
    need("ctx+0x95c 全 .text 写站恰 1（构造写 −1）＋地形带读宿主 {FUN_6f736c20, FUN_6f7377b0}，且在档体文本通道同集",
         w95 == [(0x6F70BE00, 0xFFFFFFFF)] and r95 == [0x6F736C20, 0x6F7377B0] and sorted(g["arc95c"]) == ["0x6f736c20", "0x6f7377b0"])
    need("ctx+0x970：可达非构造写方的可置位掩码不含位 6/7/15、无掩码未知站",
         not (g["set_bits"] & {6, 7, 15}) and not g["unknown"])
    need("ctx+0x970：位 6/7/15 的写方只有构造（0x7d91 的位 7）与三个无引用体（FUN_6f770510 位 7、通用 xor FUN_6f76ca70 任意位）；运行期可达写方为空",
         g["bit_writers"] == {6: ["0x6f76ca70"], 7: ["0x6f70be00", "0x6f76ca70", "0x6f770510"], 15: ["0x6f76ca70"]}
         and g["bit_live"] == {6: [], 7: [], 15: []})
    need("ctx+0x970：13 个无引用判定函数两通道皆零",
         all(ns == 0 and nd == 0 for ns, nd in g["dead"].values()) and len(g["dead"]) == 13)
    need("ctx+0x970：对照的 8 个在用设置体与 termesh 处理函数皆有引用", all(ns + nd > 0 for ns, nd in g["live"].values()))
    hint150 = sorted(set(e for e, _va, _mn, _imm, r_, hint in g["w150"] if hint))
    need("ctx+0x150 地形带写站=%d；带地形单例线索（本体或一层调用方引用 getter／0x6fbede64／0x6fbee158）的写方只有构造与 FUN_6f73d8d0，"
         "后者唯一调用方＝termesh 处理函数 FUN_6f70a6c0，前者唯一调用方＝单例 getter FUN_6f771060" % len(g["w150"]),
         hint150 == [0x6F70BE00, 0x6F73D8D0] and g["callers"][0x6F73D8D0] == [0x6F70A6C0] and g["callers"][0x6F70BE00] == [0x6F771060])
    need("控制台命令表含 {'termesh' → 0x6f70a6c0}", g["cmds"].get("termesh") == 0x6F70A6C0)
    need("尾跳 thunk 三体＝55 8b ec 5d e9 rel32 直跳期望目标",
         [g["thunks"][a][1] for a, _t in THUNK_JMPS] == [t for _a, t in THUNK_JMPS]
         and all(g["thunks"][a][0].startswith("558bec5de9") for a, _t in THUNK_JMPS))
    need("勘正候选 4：0x6f727a69 的 call 目标=0x6f727660", g["call_tgt"] == CALL_6F727A69)
    t = res["tables"]
    need("图元模式表=[0,1,3,4,5,6,0]", t["prim"] == [0, 1, 3, 4, 5, 6, 0])
    need("初始化 thunk 真身执行值：DAT_6fbede6c=−256.0、DAT_6fbede94/98=256.0", t["thunk_f"] == [-256.0, 256.0, 256.0])
    need("FogOfWar 配色节 10 键齐", not t["fog_missing"])
    tabs = res["vt"]
    need("设备虚表槽钉：GL 11 槽、BASE 2 槽、D3D 2 槽",
         all(tabs["GL"][i] == v for i, v in GL_SLOT_PINS.items()) and all(tabs["BASE"][i] == v for i, v in BASE_SLOT_PINS.items())
         and all(tabs["D3D"][i] == v for i, v in D3D_SLOT_PINS.items()))
    a = res["archived_text"]
    diff = {k: (tuple(v[0]), tuple(v[1])) for k, v in res["archived_diff"].items()}
    need("在档体文本直调序列互证：%d 份（C 伪码＋汇编列表）对 capstone：集合同 %d 份；「异」仅 FUN_6f7178d0（在档伪码缺 1 个直调"
         " 0x6f771b16＝向量析构迭代器，字节为准）" % (len(a), sum(1 for r_ in a if r_[4])),
         sum(1 for r_ in a if r_[4]) == len(a) - 1 and diff == {0x6F7178D0: ((0x6F771B16,), ())})
    need("在档 procedure_assembly 互证：%d 份扩充判据（边界同／截断／仅差对齐填充含 mov 同寄存器）下共同地址零差异" % len(res["archived_asm"]),
         bool(res["archived_asm"]) and all(r_[3] for r_ in res["archived_asm"]))
    f = res["fog"]
    need("FogOfWar 配色读入 FUN_6f701d50 真身 10 键字节打包==INI 元组序（第 1 值落 α 位）", f["badc"] == 0)
    need("FogOfWar 配色四表 LUT（两掩码变体×两色深）真身==模型", f["lut_ok"])
    need("手写模型 × 真实字节执行对拍 %d 节全符" % len(cmp_rows), all(r_[1] for r_ in cmp_rows))
    for label in sorted(corpus):
        d = corpus[label]
        need("三图语料 %s：模型通道规范串==执行通道（门=1）；门=0 零事件；吸附后几何==w44f 在档钉值" % label,
             d["real"]["same"] and d["real"]["gate0"].get("events", 0) == 0 and d["geom_final_matches_pin"])
    out("-- 自检%s" % ("全过" if not bad else "不符 %d 项：%s" % (len(bad), bad)))
    return bad


def main():
    argv = sys.argv[1:]
    L = []
    out = collect(L)
    img = Z.load_img()
    import unicorn
    import numpy
    out("# e0300-w44g-cliffskirt-probe v1（世界渲染 w44⑦；E-0300 增补九）")
    out("# A. Game.dll size=%d sha256=%s；capstone %s；unicorn %s；numpy %s；.text va=0x%08x size=0x%x；INT3 锚点=%d" % (
        len(img.data), img.sha256, capstone.__version__, unicorn.__version__, numpy.__version__, img.tva, img.tn, len(img.anchors)))
    for nm in ("e0300-w44g-emu.py", "e0300-w44g-scenarios.py", "e0300-w44g-models.py", "e0300-w44g-compare.py",
               "e0300-w44g-compare2.py", "e0300-w44g-corpus.py", "uc_emu32.py", "e0300-w44e-zero.py",
               "e0300-w44e-probe-facts.py", "e0300-w44f-cliffband-probe.py", "e0300-w44d-model-probe.py",
               "probe_e0250e_cells.py", "probe_e0130_mpq_effective.py", "e0300-w44g-cliffskirt-probe.py"):
        out("# dep %s sha256=%s" % (nm, sha_bytes((HERE / nm).read_bytes())))
    res = {}
    res["entries"], _refs = run_bodies(img, out)
    W44D = CORPUS.W44F.W44D
    mpq = W44D.Mpq()
    fog = load_fog(mpq, W44D)
    res["tables"] = run_tables(img, out, fog)
    res["vt"] = run_vtables(img, out)
    res["gates"] = run_gates(img, out)
    out("")
    out("== G. 调用站（全 .text 字节级 E8/E9 rel32 一次扫描；站址须落在某锚点对齐扫描的指令边界上才计入）==")
    xr = Z.xref_index(img, set(XREF_KEY))
    for tgt in XREF_KEY:
        sites = xr.get(tgt, [])
        ents = {}
        for va, kind in sites:
            ent, _how = Z.site_entry(img, img.va2off(va))
            if ent is not None:
                ents.setdefault(ent, []).append(va)
        out("  FUN_%08x：%d 站；宿主入口 %s" % (tgt, len(sites), " ".join("0x%08x×%d" % (e, len(v)) for e, v in sorted(ents.items())) or "无"))
    res["archived_text"] = FACTS.section_archived(img, Z, GROUPS, out)
    res["archived_diff"] = archived_diff(img, res["archived_text"], out)
    res["archived_asm"] = run_archived(img, out, res["entries"])
    out("")
    out("== I1. FogOfWar 配色 → LUT 向量（真实字节执行；MiscData 值经替身供入）==")
    res["fog"] = fog_vectors(fog, out)
    out("")
    out("== I2. 手写模型 × 真实字节执行对拍（e0300-w44g-compare.py／compare2.py 全节）==")
    rows = []
    for mod, name in ((C1, "sec_skirt"), (C1, "sec_cliff_face"), (C1, "sec_alloc"), (C1, "sec_wire"), (C1, "sec_dirty"),
                      (C1, "sec_lut_rowconv"), (C1, "sec_quad_upload"), (C1, "sec_block_uv"), (C1, "sec_dispatch"),
                      (C2, "sec_fog_fill"), (C2, "sec_fallback"), (C2, "sec_fog_pass"), (C2, "sec_light"), (C2, "sec_gl"),
                      (C2, "sec_q6")):
        for label, ok, detail in getattr(mod, name)():
            rows.append((label, ok, detail))
            out("  [%s] %s ｜ %s" % ("OK" if ok else "FAIL", label, detail))
    out("")
    out("== I3. 三图裙边向量（e0300-w44g-corpus.py：模型通道 vs 真身执行；规范串 S/V/I 行取 sha256）==")
    src_slk, src_cslk, _sha_slk = mpq.read("TerrainArt" + W44D.BS + "CliffTypes.slk")
    cg = W44D.parse_slk(src_cslk)
    cys = sorted(set(y for (_x, y) in cg))
    cxs = sorted(set(x for (x, _y) in cg))
    chead = {x: cg.get((x, cys[0])) for x in cxs}
    ccol = {}
    for x in cxs:
        ccol.setdefault(chead[x], x)

    def cell(name, y):
        v = cg.get((ccol.get(name), y), "")
        return v.strip('"') if v.startswith('"') else v
    rows_slk = {}
    for y in cys[1:]:
        rows_slk[cell("cliffID", y)] = dict(cm=cell("cliffModelDir", y), rm=cell("rampModelDir", y),
                                            tex=cell("texDir", y) + W44D.BS + cell("texFile", y) + ".blp")
    out("# CliffTypes.slk effective=%s size=%d sha256=%s rows=%d" % (
        src_slk, len(src_cslk), sha_bytes(src_cslk), len(rows_slk)))
    srcs = {label: (kind, srcpath) for label, (kind, srcpath) in W44D.MAPS}
    corpus = CORPUS.run(mpq, rows_slk, srcs, W44F_SUMMARY.read_text(encoding="utf-8"))
    for label in sorted(corpus):
        d = corpus[label]
        mo, re_ = d["model"], d["real"]
        out("== %s ==" % label)
        out("块=%d 节点=%d 顶点=%d 裙边顶点/索引=%d 外扩 NaN/inf 顶点=%d Pending 法线节点=%d" % (
            d["blocks"], mo["st"]["nodes"], mo["st"]["verts"], mo["st"]["skirt_verts"], mo["st"]["nan"], mo["st"]["pending_nodes"]))
        out("geom_final_sha256=%s（==w44f 在档钉值：%s）" % (d["geom_final_sha"], d["geom_final_matches_pin"]))
        out("skirt_all  行数=%d sha256=%s" % (mo["lines"], mo["sha_all"]))
        out("skirt_pin  行数=%d sha256=%s（跳过 Pending 法线节点 %d）" % (mo["lines_pin"], mo["sha_pin"], mo["st_pin"]["skipped_nodes"]))
        out("执行通道 sha256=%s 与模型同=%s；门=0 调用 %d 次设备事件=%d 栈失衡=%d" % (
            re_["sha_all"], re_["same"], re_["st"]["calls"], re_["gate0"].get("events", 0), re_["st"]["esp_bad"] + re_["gate0"].get("esp_bad", 0)))
    bad = self_check(res, rows, corpus, out)
    text = "\n".join(L) + "\n"
    h = sha_bytes(text.encode("utf-8"))
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(text + "# probe_output_sha256=%s" % h)
    if "--write" in argv:
        if bad:
            print("REFUSED --write：自检不符 %d 项，摘要未改" % len(bad))
        else:
            SUMMARY.write_bytes((text + "# probe_output_sha256=%s\n" % h).encode("utf-8"))
            print("WROTE %s" % SUMMARY)
    if "--check" in argv:
        old = SUMMARY.read_text(encoding="utf-8").split("# probe_output_sha256=")[-1].strip() if SUMMARY.exists() else None
        same = old == h
        print("DOUBLE-RUN: %s" % ("ALL-MATCH" if same else "MISMATCH"))
        if not same:
            bad.append("double-run")
    return 3 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
