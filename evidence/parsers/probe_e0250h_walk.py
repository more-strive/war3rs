# probe_e0250h_walk.py -- 零桥「单位行走步进链」静态转录＋调用站＋调用图闭包（v1，2026-11-30 B5 取证窗，E-0250 增补六）
#   给定 Game.dll，输出四部分（全部只读盘面字节；定界/函数范围复用 probe_e0250e_cells / probe_e0250e_bodies）：
#     A 类与 vtable：本窗涉及的 17 个 vftable（RTTI 类名＋连续 .text 函数指针段的逐槽地址）
#     B 函数体转录：帧入口／簇更新／步进体／路径层／寻路核／provider／下单链／再施加族／放置链／软浮点三角
#     C 调用站：关键函数的直调站（站址、所在函数）与指针字（.rdata/.data 的 dword 出现点＝vtable 槽）
#     D 调用图闭包（过近似）：.text 内每个 E8/E9 rel32 字节型都算一条边。函数起点＝满足
#       「16 字节对齐 ∧（被引用〔E8 字节型目标，或任一非 .text 节的 dword〕∨ 其前 ≥2 个 int3）」的锚点：MSVC 以 int3
#       把函数衬到 16，而指令立即数里的单个 0xcc 字节会造出「对齐但无引用」的假锚点把函数劈成两桶（实测
#       FUN_6f6af9f0+0xc0）——对前向闭包是欠近似，故并入前一桶；其余不满足者并入前桶只会扩大闭包。
#         D1 帧更新 FUN_6f1071d0 的前向闭包：规模、分带直方图、是否含再施加族 11 成员、是否含全部行走链函数
#         D2 再施加核 FUN_6f6b6700 的反向闭包：规模、分带直方图、其中路径带函数数、其中行走链函数数
#         D3 行走链各类 vtable 条目 ∩ D2 反向闭包
#     E 字段写站：单位带 [0x6f5d0000,0x6f700000) 内对 +0x1dc/+0x1e0（订单门句柄对）的写站（只登记站址；对象类型未核）
#   自检（任一不满足即退出码 3）：
#     a) vtable 钉值：CLrPath/CPrCluster/CPoPosCl/CUnit/CMissileBounce 的类名与关键槽地址
#     b) 调用站钉值：FUN_6f6b6700 直调站恰为 4 且站址集合精确；FUN_6f116ee0 唯一直调方＝FUN_6f1189a0；
#        FUN_6f115650 唯一直调站＝0x6f1124c9；帧更新含 6 个链遍历调用站
#     c) 闭包钉值：D1 含全部行走链函数且再施加族命中数＝0；D2 路径带函数数＝0、行走链函数数＝0；D3 交集为空
#   不碰共享桥；不启动/不 attach 任何进程。输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
# 用法：python -I probe_e0250h_walk.py <Game.dll>
import bisect
import collections
import hashlib
import importlib.util
import re
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物的哈希跨机一致
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


C = _load("probe_e0250e_cells")
B = _load("probe_e0250e_bodies")

OUT = []


def W(s=""):
    OUT.append(s)


# ---- 本窗对象面（vftable 地址＝RTTI 完整对象定位器之后的首槽） ----
VTABLES = (
    ("NIpse::CLrPath 行走路径", 0x6F961300), ("NIpse::CPrCluster 行走簇", 0x6F960424),
    ("NIpse::CPrClusterGroup", 0x6F960358), ("NIpse::CPrClusterGen 下单尾站 this", 0x6F9614B4),
    ("NIpse::CPoPosCl 位置 provider", 0x6F96095C), ("SmartPosition 包装器", 0x6F995710), ("Position 包装器", 0x6F98B2EC),
    ("CBhPoProjectile", 0x6F960AF8), ("CPrBehavior", 0x6F9601E4), ("CBhPoBehavior", 0x6F960A98), ("CPoPosBh", 0x6F9609D4),
    ("CMissileBounce 弹跳弹道", 0x6F9EBE4C), ("CWidget 放置体基类", 0x6FA49F4C), ("CSelectable", 0x6FA4A118),
    ("CItem", 0x6FA4A2EC), ("CUnit", 0x6FA4A704), ("CDestructable", 0x6FA4FFBC),
)
PIN_VT = {  # (vft, 槽偏移) → 地址；类名另核
    (0x6F961300, 0x0C): 0x6F1127B0, (0x6F961300, 0x10): 0x6F112820, (0x6F961300, 0x24): 0x6F113ED0,
    (0x6F960424, 0x0C): 0x6F115F90, (0x6F960424, 0x10): 0x6F116110,
    (0x6F96095C, 0x0C): 0x6F11B1C0, (0x6F96095C, 0x50): 0x6F11D900,
    (0x6F995710, 0x18): 0x6F03F3E0, (0x6F995710, 0x08): 0x6F043E10,
    (0x6F9EBE4C, 0xBC): 0x6F6B2480, (0x6F9EBE4C, 0xC0): 0x6F6B57D0, (0x6F9EBE4C, 0xB4): 0x6F6AFB60, (0x6F9EBE4C, 0xA8): 0x6F6B35D0,
    (0x6FA4A704, 0xD8): 0x6F635DE0, (0x6FA4A704, 0xDC): 0x6F661D60, (0x6FA4A704, 0x158): 0x6F6687C0, (0x6FA4A704, 0x168): 0x6F656BC0,
    (0x6FA4A704, 0xAC): 0x6F672C20, (0x6FA4A704, 0xB8): 0x6F668DA0, (0x6FA4A704, 0xEC): 0x6F668670, (0x6FA4A704, 0xD0): 0x6F633E60,
    (0x6FA49F4C, 0xDC): 0x6F633EC0, (0x6FA49F4C, 0x158): 0x6F634E70, (0x6FA49F4C, 0xB8): 0x6F634E90,
}
PIN_VT_NAME = {0x6F961300: ".?AVCLrPath@NIpse@@", 0x6F960424: ".?AVCPrCluster@NIpse@@", 0x6F96095C: ".?AVCPoPosCl@NIpse@@",
               0x6F9EBE4C: ".?AVCMissileBounce@@", 0x6FA4A704: ".?AVCUnit@@", 0x6FA49F4C: ".?AVCWidget@@", 0x6F9614B4: ".?AVCPrClusterGen@NIpse@@"}

# ---- B 函数体转录清单（地址, 角色） ----
FUNCS = (
    (0x6F26B550, "帧消息分派（vtable 槽 .rdata:0x6f974914）"), (0x6F26B620, "帧消息体：调管理器更新 FUN_6f030850"),
    (0x6F030850, "管理器更新壳（取 [0x6fbc5fb0] → FUN_6f1071d0）"), (0x6F1071D0, "帧更新：五条链遍历"),
    (0x6F032600, "GameTick 门壳 → 时钟 walker"), (0x6F036FB0, "时钟 walker：carry=锚+dt；帧计数"),
    (0x6F1188A0, "簇逐帧更新（CPrCluster 无更新虚槽，由帧更新直调）"), (0x6F118720, "K+0x80 bit 0x1000 门"), (0x6F118360, "成员重同步门"),
    (0x6F117710, "簇状态字"), (0x6F119480, "簇→步进实参块"), (0x6F119560, "步进实参块→步进 dt"),
    (0x6F1189A0, "簇→逐记录步进 FUN_6f116ee0"), (0x6F116EE0, "★单成员每帧步进体（速度域→瞄点→装速）"),
    (0x6F11C320, "★步进主体：到点判定/转向门/速度积分/路径层取瞄点"), (0x6F11B060, "★到点判定（距离≤到达半径 ∧ 朝向）"),
    (0x6F11C4E0, "记录旗 0x200000 支的步进变体"), (0x6F114590, "瞄点工作拷贝初始化"),
    (0x6F112230, "路径层取瞄点入口（→FUN_6f1122b0/FUN_6f1123b0）"), (0x6F1122B0, "前视缓冲 B 维护"), (0x6F1123B0, "航点取用/推进"),
    (0x6F1137C0, "到航点距离判定/截断"), (0x6F112890, "航点推进＋方环扫"), (0x6F112660, "沿 A 前进"), (0x6F112460, "沿路径后退一支"),
    (0x6F114430, "A[idx] 取瞄点/触发重算"), (0x6F1144C0, "点槽读出器"), (0x6F1135E0, "周期重算路径（节流 FUN_6f115060）"),
    (0x6F115060, "重算节流"), (0x6F114C20, "搜索模式/上下文全局设置"), (0x6F114A60, "搜索调度表门（每移动类型并发额度）"),
    (0x6F1125F0, "入搜索等待队列"), (0x6F114DF0, "出队"), (0x6F115650, "「沿路径后退」中的搬移体（flag=0 写 provider，不通知）"),
    (0x6F115460, "路径上下文取用（[mgr+0x250]）"), (0x6F115320, "路径计时"), (0x6F115330, "[C+0xb4]=[P+0x90] 通行掩码"), (0x6F1152D0, "写目标"),
    (0x6F11BD80, "转向差→(diff, gate)"), (0x6F11CFD0, "★速度积分＋限速转向：gate∨|diff|≥[P+0xbc]→spd=0 否则 spd+=[P+0xb4]；facing+=sign·min(|diff|,[P+0xb8])"),
    (0x6F117D10, "簇内限速（T=min(T,spd)）"), (0x6F11C570, "★装速：[P+0xc0]=spd；vel=spd·(cos,sin)；再锚定"),
    (0x6F118CC0, "簇→逐记录装速"), (0x6F115DD0, "装速后处理"), (0x6F118C40, "到点后处理 A"), (0x6F118AE0, "受阻/到点后处理 B（→复位站）"),
    (0x6F118D20, "簇收尾：逐记录装速＋清路径"), (0x6F119C30, "复位站调用方 A"), (0x6F119C00, "复位站调用方 B（清簇）"), (0x6F116110, "CPrCluster vt+0x10 清"),
    (0x6F118970, "CPrClusterGroup 链遍历"), (0x6F11A940, "群组内簇处理"), (0x6F11CD10, "CPrClusterGen 链遍历"), (0x6F11CA40, "隔帧链遍历"),
    # provider
    (0x6F10BF30, "provider 速度增量施加（=再锚定＋delta）"), (0x6F10CB20, "provider 再锚定：base=pos(now)，锚=时钟头"),
    (0x6F10CE30, "provider vel+=delta；超上限交 FUN_6f10c3c0"), (0x6F10C3C0, "provider 超上限处理"), (0x6F10D790, "provider 同步时刻 syn"),
    (0x6F03EBF0, "provider 仿射外插现位 pos(v)={base+vel·v}"), (0x6F03D790, "GetUnitX/Y 核心：解句柄→provider→外插→×32＋[Agile]"),
    (0x6F03F020, "设置位置：世界→provider 增量→FUN_6f10bf00"), (0x6F10BF00, "provider 增量施加（flag→vt[0x54] 通知）"),
    (0x6F03F3E0, "SmartPosition vt+0x18 设速度：cap=accel=min(speed,[Agile+0x80])÷32"),
    (0x6F10C690, "[P+0x88]=cap"), (0x6F11D6B0, "[P+0xb4]=accel"), (0x6F11D7F0, "[P+0xb0]=到达半径"), (0x6F11DA90, "复位站（vt+0x50）：半径/增量/转向/角度门"),
    (0x6F11B1C0, "CPoPosCl 复位 vt+0x0c：0.8/0.75/0.4/1.2"), (0x6F11D1F0, "[P+0xa8] 惰建 CLrPath"), (0x6F11D6F0, "[P+0x9c/+0xa0]=簇句柄对"),
    (0x6F10C640, "[P+0x90]=通行分类"), (0x6F03F100, "单位通行分类设置壳"), (0x6F10D7E0, "provider 重新同步"), (0x6F108E40, "provider 锚帧拷贝"),
    (0x6F1072B0, "管理器格族构造（mgr+0x234..+0x250）"),
    # order
    (0x6F5DD3D0, "下单回调：建簇生成器＋CMoveReq"), (0x6F7732D0, "CMoveReq 绑定簇生成器"), (0x6F773630, "CMoveReq 设目标（世界→provider 域）"),
    (0x6F773230, "CMoveReq 登记成员"), (0x6F773750, "CMoveReq 激活成员槽"), (0x6F7737F0, "CMoveReq 分派"), (0x6F118440, "★下单尾站（this=簇生成器）：每占用槽建一个 CPrCluster"),
    (0x6F118500, "槽→簇创建"), (0x6F118740, "生成器门"), (0x6F1186C0, "群组位或"), (0x6F1187B0, "记录数组扩容"), (0x6F117F00, "成员登记＋散布"),
    (0x6F11A5A0, "簇提交（质心/目标/复位）"), (0x6F11A9A0, "簇提交辅助"), (0x6F03D3E0, "单位移动施加（半径/cap/accel→复位站→尾站）"),
    (0x6F11A280, "[P_g+0xe8/+0xec]=目标"), (0x6F115D70, "槽句柄对登记"), (0x6F119FA0, "槽条目激活"), (0x6F0FC3A0, "CPrCluster 构造器"),
    # re-apply family
    (0x6F6B6700, "再施加核＝弹道发射分派 FUN_6f773bf0"), (0x6F6B2480, "CMissileBounce vt+0xbc 弹跳节拍（四支门）"),
    (0x6F6B2C70, "发射体 A（登记 'lagl' 目标对）"), (0x6F6B2DD0, "发射体 B"), (0x6F6B57D0, "CMissileBounce vt+0xc0 点发射"), (0x6F6B5890, "发射请求拷贝"),
    (0x6F6B2F10, "弹道带内反向下达单位移动（0xd0198→FUN_6f03d3e0）"),
    # placement
    (0x6F635DE0, "放置体 vt+0xd8：钳制→邻位→碰撞→写 provider→终值写回"), (0x6F634EF0, "初始化器（放置体唯一实参装配站）"),
    (0x6F661D60, "CUnit vt+0xdc 邻位搜索包装：门/种子/静态请求记录→基类核"), (0x6F66EA60, "邻位门（创建旗 bit16）"),
    (0x6F633EC0, "邻位搜索基类核"), (0x6F672C20, "CUnit vt+0xac"), (0x6F6687C0, "CUnit vt+0x158→FUN_6f03da50"), (0x6F03DA50, "当前 CLrPath 槽号"),
    (0x6F656BC0, "CUnit vt+0x168→FUN_6f656b50"), (0x6F656B50, "槽种子→AU 表查槽形"), (0x6F668670, "CUnit vt+0xec=[unit+0x58]"),
    (0x6F633E60, "vt+0xd0 位置锁/解锁"), (0x6F636930, "默认邻位判据（同格测试）"), (0x6F03BAF0, "矩形→位置（单位支，11 参→FUN_6f11b410）"),
    (0x6F03BE10, "矩形→位置（非单位支：≤5 轮外扩×FUN_6f0f67b0）"), (0x6F0F67B0, "自由格查询（20 次尝试）"), (0x6F0F76B0, "候选点＝格心（小数部分夹到 [margin0,margin1]）"),
    (0x6F0F5AD0, "候选点→整格→扫描驱动"), (0x6F0F5A10, "扫描驱动：掩码=[槽位字]；按类别四选一"), (0x6F0F5BA0, "扫描图样 0（中心＋朝向两邻格）"),
    (0x6F0F5CC0, "扫描图样 1"), (0x6F0F5230, "试格：掩码/覆盖链/矩形"), (0x6F0543D0, "float 截断取整（位操作）"),
    (0x6F211780, "碰撞调整：世界坐标吸附到足迹图样的 64 单位格架"), (0x6F02F150, "地图域钳制（上界留 [0x6fbb8238]=32）"),
    (0x6F324B90, "类型记录取 'pPathingFootprint' 碰撞数据"), (0x6F327020, "按名字哈希查类型记录字段（数据驱动注册表）"),
    # pathfinder core
    (0x6F0F4860, "路径构建：直达判定→A*→回退"), (0x6F0F74B0, "搜索初始化/平凡可达判定"), (0x6F0F7170, "A* 起始（估值＋起节点入堆）"),
    (0x6F0F6C20, "A* 主循环（预算 [pf+0x68]）"), (0x6F0F7EC0, "8 邻域扩展"), (0x6F0F7FF0, "邻域探测（四方向）"), (0x6F0F6CC0, "单邻松弛"),
    (0x6F0F4390, "开表入堆"), (0x6F0F4250, "格→节点号缓存（搜索序号 [pf+0x20]）"), (0x6F0F9FF0, "写缓存项"), (0x6F0F4FB0, "覆盖链含对象测试"),
    (0x6F0F5100, "单格通行测试：格值&掩码 高字节≠0→阻"), (0x6F0F5540, "行段通行测试"), (0x6F0F5460, "环 8 邻位采样"), (0x6F0F4520, "路径压入（格心 +0.5）"),
    (0x6F0F70E0, "搜索器复位"), (0x6F0F6E70, "格覆盖链含对象测试（带上下文）"),
    # soft float / trig
    (0x6F0527E0, "软浮点乘"), (0x6F0529D0, "软浮点加"), (0x6F0528B0, "软浮点减"), (0x6F054290, "软开方"), (0x6F053FF0, "软倒数"),
    (0x6F053B90, "Float(int)"), (0x6F053A90, "f32→内部定点"), (0x6F052F30, "内部定点→int"), (0x6F1B6F70, "向量角度"), (0x6F052DB0, "acos 核"),
    (0x6F054090, "cos"), (0x6F0535A0, "sin"), (0x6F11FE70, "角度回卷 wrap(b−a)∈(−π,π]"),
)

# ---- C 调用站清单 ----
CALLSITES = (
    (0x6F6B6700, "再施加核"), (0x6F6B2480, "vt+0xbc 弹跳节拍"), (0x6F6B2C70, "发射体 A"), (0x6F6B2DD0, "发射体 B"), (0x6F6B57D0, "vt+0xc0 点发射"),
    (0x6F6AF9F0, "发射体 A 的调用方（仅指针字入口）"), (0x6F6AFB60, "发射体 B 的调用方（仅指针字入口；=CMissileBounce vt+0xb4）"),
    (0x6F773BF0, "弹道发射分派"), (0x6F773BB0, "弹道发射前置判定"), (0x6F11FBA0, "投射步进核"), (0x6F11FDE0, "投射步进核（到期）"),
    (0x6F116EE0, "单成员步进体"), (0x6F11C320, "步进主体"), (0x6F11C570, "装速"), (0x6F115650, "沿路径后退搬移体"), (0x6F112460, "沿路径后退"),
    (0x6F1071D0, "帧更新"), (0x6F118440, "下单尾站"), (0x6F1188A0, "簇逐帧更新"), (0x6F635DE0, "放置体"), (0x6F65A140, "创建核心"), (0x6F634EF0, "初始化器"),
    (0x6F661D60, "CUnit vt+0xdc"), (0x6F633EC0, "邻位搜索基类核"), (0x6F211780, "碰撞调整"), (0x6F03BE10, "矩形→位置（非单位支）"), (0x6F03BAF0, "矩形→位置（单位支）"),
    (0x6F11B410, "足迹放置搜索核"), (0x6F0F67B0, "自由格查询"), (0x6F0F4860, "路径构建"), (0x6F0F7170, "A* 起始"),
)

# ---- D 闭包对象 ----
REAPPLY_FAMILY = (0x6F6B6700, 0x6F6B2480, 0x6F6B2C70, 0x6F6B2DD0, 0x6F6B57D0, 0x6F773BF0, 0x6F773BB0, 0x6F11FBA0, 0x6F11FDE0, 0x6F6B2F10, 0x6F6B5890)
WALK_CHAIN = (
    0x6F1071D0, 0x6F118970, 0x6F11A940, 0x6F1188A0, 0x6F11CD10, 0x6F11CA40, 0x6F118720, 0x6F118360, 0x6F117710, 0x6F119480, 0x6F119560,
    0x6F1189A0, 0x6F118CC0, 0x6F115DD0, 0x6F118C40, 0x6F118AE0, 0x6F118D20, 0x6F116EE0, 0x6F11C320, 0x6F11B060, 0x6F11C4E0, 0x6F117D10,
    0x6F11C570, 0x6F112230, 0x6F1123B0, 0x6F1137C0, 0x6F1122B0, 0x6F112890, 0x6F114430, 0x6F1135E0, 0x6F115650, 0x6F112460,
)
WALK_VTABLES = (0x6F961300, 0x6F960424, 0x6F960358, 0x6F9614B4, 0x6F96095C, 0x6F995710, 0x6F98B2EC)
PATH_LO, PATH_HI = 0x6F112000, 0x6F11A200
EXPECTED_SITES_6B6700 = (0x6F6B2698, 0x6F6B2DBD, 0x6F6B2EE1, 0x6F6B5863)


def vtable_slots(img, vft):
    """vft 起的连续 .text 函数指针段（COL 指针/0/非 .text 值即段末）。"""
    out = []
    v = vft
    while img.va2off(v) is not None and img.in_text(img.words(v, 1)[0]):
        out.append(img.words(v, 1)[0])
        v += 4
    return out


def main():
    img = C.Img(sys.argv[1])
    band = None
    try:
        G = _load("probe_e0250g_agile")
        band = G.band_of
    except Exception as ex:  # 分带标注只是辅助；缺模块不致失败
        band = lambda va: "?（probe_e0250g_agile 不可用：%s）" % str(ex)[:40]
    ok = []

    def A(cond, msg):
        ok.append(bool(cond))
        if not cond:
            W("  自检失败：%s" % msg)

    W("probe_e0250h_walk v1（零桥 capstone %s；只读盘面文件；定界/函数范围同 probe_e0250e_cells）" % capstone.__version__)
    W("Game.dll sha256 %s" % img.sha256)
    # ---------------- A ----------------
    W("\n==== A 类与 vtable（RTTI 完整对象定位器 → 类名；连续 .text 函数指针段逐槽） ====")
    vt_slots = {}
    for label, vft in VTABLES:
        r = B.rtti(img, vft)
        slots = vtable_slots(img, vft)
        vt_slots[vft] = slots
        W("%s vft=0x%08x RTTI=%s 槽数=%d" % (label, vft, r["name"] if r else "无 COL", len(slots)))
        W("    " + " ".join("+%03x=%08x" % (i * 4, s) for i, s in enumerate(slots)))
        if vft in PIN_VT_NAME:
            A(r is not None and r["name"] == PIN_VT_NAME[vft], "类名钉值 vft=0x%08x 期望 %s 实得 %s" % (vft, PIN_VT_NAME[vft], r["name"] if r else None))
    for (vft, off), want in sorted(PIN_VT.items()):
        slots = vt_slots[vft]
        got = slots[off // 4] if off // 4 < len(slots) else None
        A(got == want, "vtable 槽钉值 vft=0x%08x +0x%x 期望 0x%08x 实得 %s" % (vft, off, want, "无" if got is None else "0x%08x" % got))
    A(len(vt_slots[0x6F961300]) == 17, "CLrPath 槽数期望 17 实得 %d" % len(vt_slots[0x6F961300]))
    A(len(vt_slots[0x6F960424]) == 17, "CPrCluster 槽数期望 17 实得 %d" % len(vt_slots[0x6F960424]))
    A(len(vt_slots[0x6F96095C]) == 24, "CPoPosCl 槽数期望 24 实得 %d" % len(vt_slots[0x6F96095C]))

    # ---------------- B ----------------
    W("\n==== B 函数体转录（call/jmp 目标注解；立即数为 vftable 者注 RTTI 类名） ====")
    for va, role in FUNCS:
        end = img.off2va(img.func_end_off(va))
        W("\n==== 函数体 0x%08x..0x%08x ［%s］ ====" % (va, end, role))
        n = 0
        for g in img.iter_func(va, 20000, detail=False):
            if g.address >= end:
                break
            note = ""
            if g.mnemonic in ("call", "jmp"):
                note = "   ; →%s" % img.call_target(g)
            imm = ""
            if g.mnemonic == "mov" and g.op_str.startswith("dword ptr [") and ", 0x" in g.op_str:
                try:
                    v = int(g.op_str.split(", 0x")[1], 16)
                    r = B.rtti(img, v)
                    if r:
                        imm = "   ; vftable %s" % r["name"]
                except ValueError:
                    pass
            W("0x%08x: %-6s %s%s%s" % (g.address, g.mnemonic, g.op_str, note, imm))
            n += 1
        W("-- %d 条" % n)
        A(n > 0, "函数体转录为空：0x%08x" % va)

    # ---------------- C ----------------
    W("\n==== C 调用站（直调站=call/jmp rel32 字节型；指针字=.rdata/.data/.rsrc 内的 dword 出现点） ====")
    tb0, tb1 = img.traw, img.traw + img.tn
    tb = img.data[tb0:tb1]
    sites = collections.defaultdict(list)      # 目标 VA → [(站 VA, call/jmp, 站文件偏移, 目标文件偏移)]
    for m in re.finditer(rb"(?=[\xe8\xe9](.{4}))", tb, re.S):
        off = m.start()
        rel = struct.unpack("<i", m.group(1))[0]
        toff = tb0 + off + 5 + rel
        if tb0 <= toff < tb1:
            sites[img.off2va(toff)].append((img.off2va(tb0 + off), "call" if tb[off] == 0xE8 else "jmp", tb0 + off, toff))
    ptrs = {}
    for va, label in CALLSITES:
        ss = sorted((s, k) for s, k, _o, _t in sites.get(va, []))
        pl = []
        for sec, off in img.find_dwords(va):
            v = img.off2va(off)
            if v is not None:
                pl.append((sec[0], v))
        ptrs[va] = pl
        W("\n-- 0x%08x ［%s］ 直调站=%d 指针字=%d" % (va, label, len(ss), len(pl)))
        for s, kind in ss:
            W("    %s@0x%08x  [%s]" % (kind, s, band(s)))
        for sec, v in sorted(pl):
            W("    指针字 %s:0x%08x" % (sec, v))
    got_sites = tuple(s for s, k in sorted((s, k) for s, k, _o, _t in sites.get(0x6F6B6700, [])))
    A(got_sites == EXPECTED_SITES_6B6700, "FUN_6f6b6700 直调站期望 %s 实得 %s" % (tuple("0x%08x" % x for x in EXPECTED_SITES_6B6700), tuple("0x%08x" % x for x in got_sites)))
    A(len(ptrs[0x6F6B6700]) == 0, "FUN_6f6b6700 指针字期望 0 实得 %d" % len(ptrs[0x6F6B6700]))
    ee0_sites = sorted(s for s, k, _o, _t in sites.get(0x6F116EE0, []))
    A(any(0x6F1189A0 <= s < 0x6F118AE0 for s in ee0_sites), "FUN_6f116ee0 须有直调站落在 FUN_6f1189a0 体内，实得 %s" % ["0x%08x" % x for x in ee0_sites])
    A(len(ptrs[0x6F116EE0]) == 0, "FUN_6f116ee0 指针字期望 0（非虚槽）实得 %d" % len(ptrs[0x6F116EE0]))
    A(len(sites.get(0x6F115650, [])) == 1 and sites[0x6F115650][0][0] == 0x6F1124C9, "FUN_6f115650 直调站期望恰为 0x6f1124c9 实得 %s" % (sites.get(0x6F115650, []),))
    frame_calls = sorted(t for t, ss in sites.items() for s, k, _o, _t in ss if 0x6F1071D0 <= s < 0x6F1072AB)
    for want in (0x6F113A60, 0x6F118970, 0x6F11A940, 0x6F1188A0, 0x6F11CD10, 0x6F11CA40):
        A(want in frame_calls, "帧更新缺调用站 →0x%08x" % want)
    W("\n帧更新 FUN_6f1071d0 的出向直调目标：%s" % " ".join("0x%08x" % t for t in frame_calls))

    # ---------------- D ----------------
    W("\n==== D 调用图闭包（过近似；函数起点=对齐 ∧〔被引用 ∨ 前 ≥2 个 int3〕） ====")
    # 「被引用」=是 E8 字节型的目标，或是任一非 .text 节里的 dword（vtable/函数指针表）。
    referenced = set()
    for s_, name, sva, vsize, raw, rsize, chars in ((x, x[0], x[1], x[2], x[3], x[4], x[5]) for x in img.secs):
        if name == ".text":
            continue
        for o in range(raw, raw + rsize - 3, 4):
            vo = img.va2off(struct.unpack_from("<I", img.data, o)[0])
            if vo is not None and img.in_text(img.off2va(vo)):
                referenced.add(vo)
    for m in re.finditer(rb"\xe8(.{4})", tb, re.S):
        toff = tb0 + m.start() + 5 + struct.unpack("<i", m.group(1))[0]
        if tb0 <= toff < tb1:
            referenced.add(toff)
    aligned = [a for a in img.anchors if img.off2va(a) % 16 == 0]
    two_cc = set(a for a in aligned if img.data[a - 1] == 0xCC and img.data[a - 2] == 0xCC)
    anchors = [a for a in aligned if a in referenced or a in two_cc]
    dropped = [a for a in aligned if not (a in referenced or a in two_cc)]
    W("锚点总数=%d  16 对齐=%d  其中函数起点=%d  并入前桶：非对齐 %d + 对齐但「无引用且前仅 1 个 int3」%d" % (
        len(img.anchors), len(aligned), len(anchors), len(img.anchors) - len(aligned), len(dropped)))
    W("对齐而被并入前桶的锚点（前 40 个）：%s" % " ".join("0x%08x" % img.off2va(a) for a in dropped[:40]))
    A(img.va2off(0x6F6AFAB0) not in anchors, "FUN_6f6af9f0 体内的假锚点 0x6f6afab0 须并入前桶")
    A(img.va2off(0x6F6AF9F0) in anchors, "FUN_6f6af9f0 须为函数起点")
    out = collections.defaultdict(set)
    rev = collections.defaultdict(set)
    npat = 0
    for tgt, ss in sites.items():
        for s, kind, soff, toff in ss:
            k = bisect.bisect_right(anchors, soff) - 1
            t = bisect.bisect_right(anchors, toff) - 1
            if k >= 0 and t >= 0:
                out[k].add(t)
                rev[t].add(k)
                npat += 1
    W(".text 内 E8/E9 字节型边数=%d  有出边的函数桶=%d" % (npat, len(out)))

    def kof(va):
        return bisect.bisect_right(anchors, img.va2off(va) + 1) - 1

    def closure(root, table):
        seen = {kof(root)}
        q = collections.deque(seen)
        while q:
            k = q.popleft()
            for t in table.get(k, ()):
                if t not in seen:
                    seen.add(t)
                    q.append(t)
        return seen

    def hist(seen):
        h = collections.Counter(band(img.off2va(anchors[k])) for k in seen)
        return "  ".join("%s=%d" % (b, n) for b, n in h.most_common(12))

    fwd = closure(0x6F1071D0, out)
    W("D1 帧更新 FUN_6f1071d0 前向闭包：%d 个函数桶；分带前列：%s" % (len(fwd), hist(fwd)))
    hit = [f for f in REAPPLY_FAMILY if kof(f) in fwd]
    miss = [w for w in WALK_CHAIN if kof(w) not in fwd]
    W("   再施加族 %d 成员中可达：%d %s" % (len(REAPPLY_FAMILY), len(hit), ["0x%08x" % f for f in hit]))
    W("   行走链 %d 函数中不在闭包：%d %s" % (len(WALK_CHAIN), len(miss), ["0x%08x" % w for w in miss]))
    A(not hit, "D1 再施加族可达数期望 0 实得 %d" % len(hit))
    A(not miss, "D1 行走链缺席数期望 0 实得 %d" % len(miss))
    bwd = closure(0x6F6B6700, rev)
    inpath = sorted(img.off2va(anchors[k]) for k in bwd if PATH_LO <= img.off2va(anchors[k]) < PATH_HI)
    wl = [w for w in WALK_CHAIN if kof(w) in bwd]
    W("D2 再施加核 FUN_6f6b6700 反向闭包：%d 个函数桶；分带前列：%s" % (len(bwd), hist(bwd)))
    W("   其中路径带 [%#x,%#x) 函数：%d %s" % (PATH_LO, PATH_HI, len(inpath), ["0x%08x" % x for x in inpath]))
    W("   其中行走链函数：%d %s" % (len(wl), ["0x%08x" % w for w in wl]))
    members = sorted(img.off2va(anchors[k]) for k in bwd)
    W("   反向闭包成员（直调可到达再施加核的全部函数）：%s" % " ".join("0x%08x" % x for x in members))
    A(not inpath, "D2 路径带函数数期望 0 实得 %d" % len(inpath))
    A(not wl, "D2 行走链函数数期望 0 实得 %d" % len(wl))
    inter = []
    for vft in WALK_VTABLES:
        for i, s in enumerate(vt_slots[vft]):
            if kof(s) in bwd:
                inter.append((vft, i * 4, s))
    W("D3 行走链 7 类 vtable 条目 ∩ D2 反向闭包：%d 项 %s" % (len(inter), ["(0x%08x,+0x%x)→0x%08x" % x for x in inter]))
    A(not inter, "D3 交集期望空实得 %d" % len(inter))
    for must in (0x6F6B2480, 0x6F6B2C70, 0x6F6B2DD0, 0x6F6B57D0, 0x6F6AF9F0, 0x6F6AFB60, 0x6F52D670):
        A(kof(must) in bwd, "D2 反向闭包应含 0x%08x" % must)

    # ---------------- E ----------------
    from capstone.x86 import X86_OP_MEM
    elo, ehi = 0x6F5D0000, 0x6F700000
    edisps = {0x1DC, 0x1E0}
    W("\n==== E 字段写站扫描：函数入口∈[0x%08x,0x%08x)，内存操作数位移∈{0x1dc,0x1e0}（基址≠ebp/esp、无变址；对象类型未核） ====" % (elo, ehi))
    lo_off, hi_off = img.va2off(elo), img.va2off(ehi)
    starts = sorted(x for x in img.anchors if lo_off <= x < hi_off)
    ecnt, esegs, eresync, k, pos_off = 0, 0, 0, 0, starts[0]
    esites = []
    while pos_off < hi_off:
        img.sweep(pos_off, hi_off)
        st = img.sweeps[pos_off]
        for va, size, mn, tgt in st["ins"]:
            if not (elo <= va < ehi):
                continue
            g = img.decode(va, 16)
            if g is None or g.size != size:
                continue
            for op in g.operands:
                if op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp in edisps \
                        and op.mem.base != 0 and g.reg_name(op.mem.base) not in ("ebp", "esp") \
                        and (op.access & capstone.CS_AC_WRITE):
                    W("  fn=0x%08x  0x%08x: %-6s %s" % (img.entry_label(pos_off, va), va, g.mnemonic, g.op_str))
                    esites.append(va)
                    ecnt += 1
        esegs += 1
        if not st["failed"]:
            break
        while k < len(starts) and starts[k] <= st["pos"]:
            k += 1
        if k >= len(starts):
            break
        pos_off = starts[k]
        eresync += 1
    W("-- 站点 %d 处（扫描段 %d，重同步 %d 次，带内锚点 %d 个）" % (ecnt, esegs, eresync, len(starts)))
    for want in (0x6F643998, 0x6F6439A2, 0x6F64F558, 0x6F64FB2E, 0x6F682F45, 0x6F682F4F):
        A(want in esites, "E 段缺已知写站 0x%08x" % want)

    W("\n==== 自检 ====")
    W("通过 %d／%d" % (sum(ok), len(ok)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(ok) else 3


if __name__ == "__main__":
    sys.exit(main())
