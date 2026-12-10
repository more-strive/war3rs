# probe_e0325h_scrollbar_ev.py v1 -- 菜单线纯取证（MENU-EV12，E-0325 增补六，2026-12-10）：
#   清账 e0325.md 消费注记七（MENU-CHAT-SCROLLBAR-W，R165）「未定位件」四项的可静态面：
#   ①增/减钮运行期定位站定谳：FUN_6f0ab630（CScrollBar ctor）两枚内建 CButtonFrame（+0x1fc/+0x200）
#     与定位站 FUN_6f0abbc0（清锚+按轴一次性 SetPoint：垂直 inc 顶(1)/dec 底(7)、水平 inc 右(5)/dec 左(3)）；
#     slot66（vt+0x108）CScrollBar=CSlider=FUN_6f0ab550 共享（只重排拇指，增补五事实⑬ 既档）；
#     apply[13] 轴写回后重跑定位站；轴 setter FUN_6f0954c0 同链。
#   ②按钮点击/滚轮/按住自动重复：注册原语四件（桶键硬编码 0x40090064/65/67/6b、首参=token）、
#     fire 体五件与静态事件件、槽14/15/16 相位门控（域B bit1=按下即触发、bit2=释放通知）、
#     token 写回 [事件+8]、CScrollBar slot3 接收站 FUN_6f0aba60、自动重复 FUN_6f0abd00/abd20/ab860
#     +slot11 泵 FUN_6f0abb20、滚轮=CTextArea slot3 事件号 0 臂（[+0x2c] delta，E-0322④ 既档）。
#   ③FUN_6f0b6430 次级臂体转录（＝内嵌滚动条 SetPosition(值−step, 通知1)＝下滚一行；
#     对称 FUN_6f0b6460＝+step 上滚；旁证 FUN_6f0b6490/64b0＝位取下限/上限）。
#   ④+0x1f8（E-0315③ step_size）：CSlider ctor 缺省 0.01f、apply[11] bit2 abs 施加、
#     聊天滚动条 CTextArea ctor 直写 1.0f（站 0x6f0b58ae；FUN_6f0ab3b0(1.0,1) 写的是 +0x1f4）；
#     FUN_6f0b64d0 既有沿留维持不展开。
#   通道：零桥 capstone 逐指令钉 + E8 全库直调普查 + imm32 全库普查。
#   零 REA job、零启动 War3.exe、零 attach、零视觉判读、确定性输出（摘要不含时间戳）。
# 用法：
#   python -I evidence/parsers/probe_e0325h_scrollbar_ev.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL/sha256；--write 全 PASS 时写 evidence/summaries/e0325h-scrollbar-ev.txt；
#   --check 与既有摘要逐字节比对。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325h-scrollbar-ev.txt"))

# ---- 身份与虚表
VT_SB = 0x6F95B5C8        # CScrollBar 主虚表
VT_SLIDER = 0x6F95B468    # CSlider 主虚表（E-0333）
VT_BTN = 0x6F95B318       # CButtonFrame 主虚表（E-0333）
VT_TA = 0x6F95C610        # CTextArea 主虚表（e0325e 既档）
# ---- 函数
VA_CTOR_SB = 0x6F0AB630       # CScrollBar ctor [.., 0x6f0ab7ef)
VA_CTOR_SLIDER = 0x6F0AAE90   # CSlider ctor（五槽初值站）
VA_CTOR_BTN = 0x6F0AAAC0      # CButtonFrame ctor（vt 0x6f95b318 + 自注册 0x40060064）
VA_PLACE = 0x6F0ABBC0         # 增/减钮定位站
VA_AXIS_SET = 0x6F0954C0      # 轴 setter（+0x1e4←arg → abbc0 → slot66）
VA_S3_SB = 0x6F0ABA60         # CScrollBar slot3（vt+0xc）接收站
VA_S3_SLIDER = 0x6F0AB260     # CSlider slot3（拇指拖拽 0x40090067，E-0315③）
VA_S3_TA = 0x6F0B6000         # CTextArea slot3＝全局事件槽（0x40100064/滚轮臂）
VA_S3_BTN = 0x6F0AAC60        # CButtonFrame slot3（键 0x40060064 Space/Enter、0x40090069）
VA_S59_BTN = 0x6F0AAC50       # CButtonFrame slot59 基座（ret 1 薄桩）
VA_DISARM = 0x6F0AB860        # 0x40110066 臂＝撤武装（tick(0)+清 +0x20c）
VA_ARM = 0x6F0ABD00           # 武装（+0x20c=1、+0x204=0）
VA_REPEAT = 0x6F0ABD20        # 自动重复体（dt 累计 +0x204 / 门限 +0x208=0.125f）
VA_S11_SB = 0x6F0ABB20        # CScrollBar slot11（vt+0x2c）＝每帧更新（泵）
VA_S11_SLIDER = 0x6F0AB2E0    # CSlider slot11 基座门（→FUN_6f0a3680 帧基座更新）
VA_WHEEL_FWD = 0x6F0BEEA0     # vt+0x4c 基座（→FUN_6f0be530 0x4009006b 转发）
VA_FWD_6B = 0x6F0BE530        # 0x4009006b 转发体（事件件 0x6fb66488、拷 ev+0x2c）
VA_REG_64 = 0x6F0BF020        # 注册原语（桶键硬编码 0x40090064）
VA_REG_65 = 0x6F0BF100        # 注册原语（桶键硬编码 0x40090065；域B(4) set/clear）
VA_REG_67 = 0x6F0BF060        # 注册原语（桶键硬编码 0x40090067；域B(8) set/clear）
VA_REG_6B = 0x6F0BF290        # 注册原语（0x4009006b；imm 站 0x6f0bf2a7/b4）
VA_FIRE_64 = 0x6F0BE3A0       # fire 0x40090064（事件件 0x6fb66424）
VA_FIRE_65 = 0x6F0BE470       # fire 0x40090065（事件件 0x6fb6643c）
VA_FIRE_67 = 0x6F0BE3E0       # fire 0x40090067（事件件 0x6fb66454，坐标 +0x24/0x28）
VA_S14 = 0x6F0BEC20           # CControl 槽14 命中按下（E-0244 既档）
VA_S15 = 0x6F0BEDF0           # CControl 槽15 抬起点击
VA_S16 = 0x6F0BEDB0           # CControl 槽16 按住跟踪（E-0244 既档）
VA_TESTB = 0x6F0BE380         # 域B 谓词（and+sete）
VA_SETPOINT = 0x6F0BD8A0      # SetPoint（e0325f 既档形状）
VA_CLEAR_ANCHOR = 0x6F0BCB50  # 清锚（增补五事实⑬ slot66 内既档）
VA_SETP = 0x6F0AB3B0          # SetPosition（钳 [+0x1ec,+0x1f0]→写 +0x1f4→slot66→通知）
VA_WHEEL_DN = 0x6F0B6430      # ③滚轮下滚臂（值−step）
VA_WHEEL_UP = 0x6F0B6460      # ③滚轮上滚臂（值+step）
VA_TO_MIN = 0x6F0B6499        # 位取下限（增补四事实⑤ 既档 FUN_6f0b6490；mov 站）
VA_TO_MAX = 0x6F0B64B9        # 位取上限（mov 站）
VA_APPLY13 = 0x6F093CA0       # SCROLLBAR apply[13]
VA_APPLY11 = 0x6F093A60       # SLIDER apply[11]
VA_WALKER = 0x6F095A50        # 子定义走查器（增补四事实⑥）
VA_SETW = 0x6F0BD960          # 宽因子 setter（增补四勘误正名）
VA_CLR_B = 0x6F0BF320         # 域B 清位
# ---- CTextArea ctor 内嵌滚动条段站址（④）
TA_SB_CTOR = 0x6F0B5815       # FUN_6f0ab630 调用站
TA_SB_AXIS = 0x6F0B582C       # [+0x1e4]=1
TA_SB_PLACE = 0x6F0B5836      # FUN_6f0abbc0
TA_SB_W = 0x6F0B5859          # FUN_6f0bd960(sb+0xb4, 0.03f)
TA_SB_MIN = 0x6F0B5866        # [+0x1ec]=0
TA_SB_MAX = 0x6F0B587E        # [+0x1f0]=1.0f
TA_SB_POS = 0x6F0B589E        # FUN_6f0ab3b0(sb, 1.0f, 1) → [+0x1f4]=1.0
TA_SB_STEP = 0x6F0B58AE       # [+0x1f8]=1.0f 直写站
TA_SB_CLRB = 0x6F0B58B8       # FUN_6f0bf320(0x200)（call 站）
TA_SB_CLRB_ARG = 0x6F0B58A9   # push 0x200 站
TA_SB_REG64 = 0x6F0B58C9      # FUN_6f0ab340(0x40100064, ta, 1)
TA_SB_REG6B = 0x6F0B58D9      # FUN_6f0bf290(0, ta, 1)
TA_SB_HIDE = 0x6F0B58E6       # vt+0xd0 隐藏
# ---- 钮 token 站（指令首址）
TK_A_REG = 0x6F0AB6D0         # ctor push 0x40110064
TK_B_REG = 0x6F0AB767         # ctor push 0x40110065
TK_R_REG_A = 0x6F0AB719       # ctor push 0x40110066（btn A）
TK_R_REG_B = 0x6F0AB7B0       # ctor push 0x40110066（btn B）
TK_A_CMP = 0x6F0ABA79         # slot3 cmp 0x40110064
TK_B_CMP = 0x6F0ABA6C         # slot3 cmp 0x40110065
TK_R_CMP = 0x6F0ABAF2         # slot3 cmp 0x40110066
# ---- fire/门控站
S14_FIRE = 0x6F0BED7A         # 槽14 域B bit1 即时 fire 0x40090064 站
S14_S59 = 0x6F0BED5B          # 槽14 vt+0xec 预钩站
S15_DRAG = 0x6F0BEE06         # 槽15 域B(8) 拖跟 fire 0x40090067 站
S15_FIRE65 = 0x6F0BEE34       # 槽15 域B bit2 → fire 0x40090065 站
S15_S59 = 0x6F0BEE76          # 槽15 vt+0xec 站
S15_FIRE64 = 0x6F0BEE85       # 槽15 捕获一致∧¬bit1 → fire 0x40090064 站
S16_FIRE67 = 0x6F0BEDD3       # 槽16 拖跟 fire 0x40090067 站
BTN_S3_FIRE64 = 0x6F0AAD2F    # 钮 slot3（键/0x40090069）→ fire 0x40090064 站
EV64 = 0x6FB66424             # 0x40090064 静态事件件
EV65 = 0x6FB6643C             # 0x40090065 静态事件件
EV67 = 0x6FB66454             # 0x40090067 静态事件件
EV6B = 0x6FB66488             # 0x4009006b 转发事件件
SLIDER_EV = 0x6FB66388        # 0x40100064 值事件件（增补五事实⑬ 既档）


def hx(v):
    return "0x%08x" % v


def pin(rep, dis, va, mn, sub, label):
    try:
        i = dis.at(va)
        ok = i.mnemonic == mn and (sub is None or sub in i.op_str)
        rep.check(ok, label, "got=%s %s" % (i.mnemonic, i.op_str))
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def pin_imm32(rep, dis, va, want, label):
    """push imm / cmp imm：读原字节里的立即数值（兼容无 0x 前缀小立即数）。"""
    try:
        i = dis.at(va)
        val = None
        if i.mnemonic == "push":
            try:
                val = int(i.op_str, 0)
            except ValueError:
                val = None
        elif i.mnemonic in ("cmp", "add"):
            try:
                val = int(i.op_str.rsplit(",", 1)[1].strip(), 0)
            except ValueError:
                val = None
        rep.check(i.mnemonic in ("push", "cmp", "add") and val == want, label,
                  "got=%s %s" % (i.mnemonic, i.op_str))
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def callers(pe, target):
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name == ".text":
            lo_va = pe.base + vaddr
            data = pe.raw[rawptr:rawptr + rawsize]
    out = []
    for off in range(len(data) - 5):
        if data[off] == 0xE8:
            rel = struct.unpack_from("<i", data, off + 1)[0]
            src = lo_va + off
            if (src + 5 + rel) & 0xFFFFFFFF == target:
                out.append(src)
    return out


def imm32_sites(pe, value):
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name == ".text":
            lo_va = pe.base + vaddr
            data = pe.raw[rawptr:rawptr + rawsize]
    out = []
    for off in range(len(data) - 4):
        if struct.unpack_from("<I", data, off)[0] == value:
            out.append(lo_va + off)
    return out


# ---------------------------------------------------------------- A. 身份与虚表槽位
def section_a(rep, pe, dis):
    rep.head("")
    rep.head("## A. 身份与四类虚表关键槽")
    rep.head("Game.dll sha256 %s（基准 e04d1716…0c3a）" % GAME_DLL_SHA256)
    rep.check(pe.u32(VT_SB + 8) == 0x6F056AF0, "A1 CScrollBar vt+8（槽2 注册）=FUN_6f056af0 共享",
              hx(pe.u32(VT_SB + 8)))
    rep.check(pe.u32(VT_SLIDER + 8) == 0x6F056AF0, "A2 CSlider vt+8 同上", hx(pe.u32(VT_SLIDER + 8)))
    rep.check(pe.u32(VT_BTN + 8) == 0x6F056AF0, "A3 CButtonFrame vt+8 同上", hx(pe.u32(VT_BTN + 8)))
    rep.check(pe.u32(VT_TA + 8) == 0x6F056AF0, "A4 CTextArea vt+8 同上", hx(pe.u32(VT_TA + 8)))
    rep.check(pe.u32(VT_SB + 0xC) == VA_S3_SB, "A5 CScrollBar slot3=FUN_6f0aba60（自有接收站）",
              hx(pe.u32(VT_SB + 0xC)))
    rep.check(pe.u32(VT_SLIDER + 0xC) == VA_S3_SLIDER, "A6 CSlider slot3=FUN_6f0ab260（拇指拖拽）",
              hx(pe.u32(VT_SLIDER + 0xC)))
    rep.check(pe.u32(VT_BTN + 0xC) == VA_S3_BTN, "A7 CButtonFrame slot3=FUN_6f0aac60", hx(pe.u32(VT_BTN + 0xC)))
    rep.check(pe.u32(VT_TA + 0xC) == VA_S3_TA, "A8 CTextArea slot3=FUN_6f0b6000（全局事件槽）",
              hx(pe.u32(VT_TA + 0xC)))
    rep.check(pe.u32(VT_SB + 0x4C) == VA_WHEEL_FWD and pe.u32(VT_SLIDER + 0x4C) == VA_WHEEL_FWD,
              "A9 vt+0x4c（槽19）基座=FUN_6f0beea0 两类共享（CMapList 覆写 0x6f297b00 归 E-0322④）",
              "%s/%s" % (hx(pe.u32(VT_SB + 0x4C)), hx(pe.u32(VT_SLIDER + 0x4C))))
    rep.check(pe.u32(VT_SB + 0x108) == 0x6F0AB550 and pe.u32(VT_SLIDER + 0x108) == 0x6F0AB550,
              "A10 vt+0x108（slot66）CScrollBar=CSlider=FUN_6f0ab550 共享（只重排拇指）",
              "%s/%s" % (hx(pe.u32(VT_SB + 0x108)), hx(pe.u32(VT_SLIDER + 0x108))))
    rep.check(pe.u32(VT_BTN + 0x108) == 0x6F0AADD0, "A11 CButtonFrame slot66=FUN_6f0aadd0（背板面）",
              hx(pe.u32(VT_BTN + 0x108)))
    rep.check(pe.u32(VT_BTN + 0xEC) == VA_S59_BTN, "A12 CButtonFrame vt+0xec（槽59）=ret1 薄桩",
              hx(pe.u32(VT_BTN + 0xEC)))
    ins = dis.at(VA_S59_BTN)
    rep.check(ins.mnemonic == "mov" and ins.op_str == "eax, 1", "A13 槽59 基座体=mov eax,1; ret 4",
              "%s %s" % (ins.mnemonic, ins.op_str))


# ---------------------------------------------------------------- B. CScrollBar ctor
def section_b(rep, pe, dis):
    rep.head("")
    rep.head("## B. FUN_6f0ab630（CScrollBar ctor）逐站")
    pin(rep, dis, 0x6F0AB662, "call", "0x6f0aae90", "B1 基座=CSlider ctor FUN_6f0aae90（传 [ebp+8/c/10] 三参）")
    pin(rep, dis, 0x6F0AB67C, "mov", "dword ptr [esi], 0x6f95b5c8", "B2 主虚表=0x6f95b5c8")
    pin(rep, dis, 0x6F0AB682, "mov", "dword ptr [esi + 0xb4], 0x6f95b6e4", "B3 布局副虚表=0x6f95b6e4")
    pin(rep, dis, 0x6F0AB68C, "mov", "dword ptr [esi + 0x204], 0", "B4 [+0x204]=0（重复累计器清零）")
    pin(rep, dis, 0x6F0AB696, "mov", "dword ptr [esi + 0x208], 0x3e000000", "B5 [+0x208]=0.125f（重复门限）")
    pin(rep, dis, 0x6F0AB6A0, "mov", "dword ptr [esi + 0x20c], 0", "B6 [+0x20c]=0（武装旗清零）")
    pin(rep, dis, 0x6F0AB66B, "push", "0x6f95b708", "B7 钮 A 分配：调试文件名 0x6f95b708")
    pin_imm32(rep, dis, 0x6F0AB669, 0x19, "B8 钮 A 分配行号 0x19=25（size 0x1e4）")
    pin(rep, dis, 0x6F0AB6C4, "call", "0x6f0aaac0", "B9 钮 A ctor=FUN_6f0aaac0（owner=esi）")
    pin(rep, dis, 0x6F0AB6DB, "mov", "dword ptr [esi + 0x1fc], eax", "B10 钮 A（inc）落 [+0x1fc]")
    pin_imm32(rep, dis, TK_A_REG, 0x40110064, "B11 钮 A 注册 token=0x40110064")
    pin(rep, dis, 0x6F0AB6E1, "call", "0x6f0bf020", "B12 钮 A 注册原语=FUN_6f0bf020（桶 0x40090064）")
    pin_imm32(rep, dis, 0x6F0AB6EC, 2, "B13 钮 A 域B |=2（bit1 按下即触发）")
    pin_imm32(rep, dis, 0x6F0AB6F9, 4, "B14 钮 A 域B |=4（bit2 释放通知观察者在挂）")
    pin_imm32(rep, dis, 0x6F0AB706, 0x80, "B15 钮 A 域B |=0x80")
    pin_imm32(rep, dis, TK_R_REG_A, 0x40110066, "B16 钮 A 第二注册 token=0x40110066")
    pin(rep, dis, 0x6F0AB71E, "call", "0x6f0bf100", "B17 钮 A 释放通知原语=FUN_6f0bf100（桶 0x40090065）")
    pin(rep, dis, 0x6F0AB72E, "call", "0x6f0bf290", "B18 钮 A FUN_6f0bf290（桶 0x4009006b）")
    pin_imm32(rep, dis, 0x6F0AB735, 0x21, "B19 钮 B 分配行号 0x21=33（size 0x1e4）")
    pin(rep, dis, 0x6F0AB772, "mov", "dword ptr [esi + 0x200], eax", "B20 钮 B（dec）落 [+0x200]")
    pin_imm32(rep, dis, TK_B_REG, 0x40110065, "B21 钮 B 注册 token=0x40110065")
    pin(rep, dis, 0x6F0AB778, "call", "0x6f0bf020", "B22 钮 B 注册原语=FUN_6f0bf020（同桶 0x40090064）")
    pin_imm32(rep, dis, TK_R_REG_B, 0x40110066, "B23 钮 B 释放通知 token=0x40110066（共用）")
    pin(rep, dis, 0x6F0AB7B5, "call", "0x6f0bf100", "B24 钮 B FUN_6f0bf100")
    pin(rep, dis, 0x6F0AB7C5, "call", "0x6f0bf290", "B25 钮 B FUN_6f0bf290")
    pin(rep, dis, 0x6F0AB7CC, "call", "0x6f0abbc0", "B26 ctor 尾站=定位站 FUN_6f0abbc0")
    pin_imm32(rep, dis, 0x6F0AB7D1, 0x200, "B27 尾 FUN_6f0bf320(this, 0x200)（域B bit9 清）")
    i = dis.at(VA_CTOR_BTN + 0x4B)
    rep.check(i.mnemonic == "mov" and "0x6f95b318" in i.op_str, "B28 钮 ctor 主虚表=0x6f95b318（E-0333）",
              "%s %s" % (i.mnemonic, i.op_str))
    pin(rep, dis, 0x6F0AAB1B, "call", "0x6f056af0", "B29 钮 ctor 自注册 vt+8(0x40060064, 0x40060064)（键盘）")


# ---------------------------------------------------------------- C. 定位站 FUN_6f0abbc0
def section_c(rep, pe, dis):
    rep.head("")
    rep.head("## C. FUN_6f0abbc0＝增/减钮定位站（①定谳）")
    pin(rep, dis, 0x6F0ABBD2, "call", "0x6f0bcb50", "C1 钮 A 清锚=FUN_6f0bcb50（对 [edi+0x1fc]+0xb4，旗 1）")
    pin(rep, dis, 0x6F0ABBE5, "call", "0x6f0bcb50", "C2 钮 B 清锚同体")
    pin(rep, dis, 0x6F0ABC01, "cmp", "dword ptr [edi + 0x1e4], 0", "C3 轴门读 [+0x1e4]（0=水平）")
    pin_imm32(rep, dis, 0x6F0ABC19, 5, "C4 水平：钮 A SetPoint(5 RIGHT←…")
    pin_imm32(rep, dis, 0x6F0ABC1C, 5, "C5 …scrollbar 5 RIGHT，x=0,y=0,旗1)（esi=[edi+0xb4]）")
    pin_imm32(rep, dis, 0x6F0ABC43, 3, "C6 水平：钮 B SetPoint(3 LEFT←3 LEFT，0,0,1)")
    pin_imm32(rep, dis, 0x6F0ABC50, 1, "C7 垂直：钮 A SetPoint(1 TOP←1 TOP，0,0,1)")
    pin_imm32(rep, dis, 0x6F0ABC7A, 7, "C8 垂直：钮 B SetPoint(7 BOTTOM←7 BOTTOM，0,0,1)")
    pin(rep, dis, 0x6F0ABC1E, "call", "0x6f0bd8a0", "C9 SetPoint 原语=FUN_6f0bd8a0（e0325f 既档形状）")
    pin(rep, dis, 0x6F0954C9, "mov", "dword ptr [esi + 0x1e4], eax", "C10 轴 setter FUN_6f0954c0：[+0x1e4]←arg")
    pin(rep, dis, 0x6F0954CF, "call", "0x6f0abbc0", "C11 轴 setter →定位站")
    pin(rep, dis, 0x6F0954D8, "call", None, "C12 轴 setter →slot66（vt+0x108 虚调）")
    cl = callers(pe, VA_PLACE)
    want = [0x6F093DD7, 0x6F0954CF, 0x6F0AB7CC, 0x6F0ACEC7, 0x6F0B4484, 0x6F0B5836]
    rep.check(sorted(cl) == sorted(want), "C13 全库直调恰 6=ctor/apply13/轴set/CTextArea ctor/0x6f0acec7/0x6f0b4484",
              ",".join(hx(x) for x in sorted(cl)))


# ---------------------------------------------------------------- D. apply[13]/apply[11]
def section_d(rep, pe, dis):
    rep.head("")
    rep.head("## D. apply[13]/apply[11] 施加带（定位站重跑与子定义走查）")
    pin(rep, dis, 0x6F093D51, "call", "0x6f0abce0", "D1 apply13：inc 名串站=FUN_6f0abce0（尾跳 [+0x1fc] vt+0x100）")
    pin(rep, dis, 0x6F0ABCE3, "mov", "ecx, dword ptr [ecx + 0x1fc]", "D2 inc 名串站目标=[+0x1fc]")
    pin(rep, dis, 0x6F0ABCCC, "jmp", "dword ptr [eax + 0x100]", "D3 名串站尾跳 vt+0x100（钮槽64）")
    pin(rep, dis, 0x6F093DC4, "call", "0x6f0abcc0", "D4 dec 名串站=FUN_6f0abcc0（[+0x200] 同形）")
    pin(rep, dis, 0x6F093DD1, "mov", "dword ptr [edi + 0x1e4], eax", "D5 apply13：[+0x1e4]←[def+0x1c0]（轴）")
    pin(rep, dis, 0x6F093DD7, "call", "0x6f0abbc0", "D6 apply13：重跑定位站 FUN_6f0abbc0")
    pin(rep, dis, 0x6F093DE0, "call", None, "D7 apply13：slot66 拇指重排")
    pin(rep, dis, 0x6F093DE6, "mov", "ecx, dword ptr [ebx + 0x1f8]", "D8 inc 子定义=[def+0x1f8]")
    pin(rep, dis, 0x6F093DF7, "push", "dword ptr [edi + 0x1fc]", "D9 走查目标=[+0x1fc]（钮 A）")
    pin(rep, dis, 0x6F093E02, "call", "0x6f095a50", "D10 走查器=FUN_6f095a50（增补四事实⑥）")
    pin(rep, dis, 0x6F093E07, "mov", "ecx, dword ptr [ebx + 0x1fc]", "D11 dec 子定义=[def+0x1fc]")
    pin(rep, dis, 0x6F093E12, "push", "dword ptr [edi + 0x200]", "D12 走查目标=[+0x200]（钮 B）")
    pin(rep, dis, 0x6F093AA2, "call", "0x6f092c50", "D13 apply11 基座=CONTROL apply FUN_6f092c50")
    pin(rep, dis, 0x6F093B34, "mov", "dword ptr [edi + 0x1ec], eax", "D14 apply11 bit0：[+0x1ec]←[def+0x1b0]（min）")
    pin(rep, dis, 0x6F093B53, "mov", "dword ptr [edi + 0x1f0], eax", "D15 apply11 bit1：[+0x1f0]←[def+0x1b4]（max）")
    pin(rep, dis, 0x6F093B88, "movss", "dword ptr [edi + 0x1f8], xmm1", "D16 apply11 bit2：[+0x1f8]←abs([def+0x1b8])")
    pin_imm32(rep, dis, 0x6F093B81, 0x200, "D17 apply11 bit2 附带 FUN_6f0bf320(0x200)")
    pin(rep, dis, 0x6F093BB0, "call", "0x6f0ab3b0", "D18 apply11 bit3：SetPosition([def+0x1bc], 1)（初值）")
    pin(rep, dis, 0x6F093BB5, "cmp", "dword ptr [esi + 0x2c], 0xb", "D19 apply11 型门 [def+0x2c]==0xb（SLIDER）才写轴")
    pin(rep, dis, 0x6F093BC3, "mov", "dword ptr [edi + 0x1e4], eax", "D20 apply11 型门内：[+0x1e4]←[def+0x1c0]")
    pin(rep, dis, 0x6F093BD1, "mov", "ecx, dword ptr [esi + 0x1a8]", "D21 apply11：thumb 子定义=[def+0x1a8]")
    pin(rep, dis, 0x6F093BE3, "push", "dword ptr [edi + 0x1e8]", "D22 走查目标=[+0x1e8]（拇指）")
    try:
        i = dis.at(0x6F093B7A)
        rep.check(i.mnemonic == "xorps" and "0x6f95a590" in i.op_str,
                  "D23 abs 翻转=XORPS 符号位掩码（step<0 时翻正）",
                  "%s %s" % (i.mnemonic, i.op_str))
        rep.check(int(struct.unpack("<I", pe.read(0x6F95A590, 4))[0]) == 0x80000000,
                  "D24 [0x6f95a590] 位型=0x80000000（符号位翻转掩码＝abs 实现）",
                  hx(struct.unpack("<I", pe.read(0x6F95A590, 4))[0]))
    except Exception as exc:
        rep.check(False, "D23/24 abs 翻转", "EXC %s" % type(exc).__name__)


# ---------------------------------------------------------------- E. 注册原语与 fire 体（②）
def section_e(rep, pe, dis):
    rep.head("")
    rep.head("## E. 注册原语（桶键硬编码，首参=token）与 fire 体")
    pin_imm32(rep, dis, 0x6F0BF036, 0x40090064, "E1 FUN_6f0bf020 正路径 vt+8(0x40090064, token, obs)——桶键硬编码")
    pin_imm32(rep, dis, 0x6F0BF043, 0x40090064, "E2 FUN_6f0bf020 负路径 FUN_6f056e00(0x40090064, obs)")
    pin_imm32(rep, dis, 0x6F0BF123, 0x40090065, "E3 FUN_6f0bf100 正路径 vt+8(0x40090065, token, obs)")
    pin_imm32(rep, dis, 0x6F0BF114, 4, "E4 FUN_6f0bf100 挂接前置域B|=4")
    pin_imm32(rep, dis, 0x6F0BF14C, 4, "E5 FUN_6f0bf100 摘尽清域B(4)（FUN_6f0bf320）")
    pin_imm32(rep, dis, 0x6F0BF083, 0x40090067, "E6 FUN_6f0bf060 正路径 vt+8(0x40090067, token, obs)")
    pin_imm32(rep, dis, 0x6F0BF074, 8, "E7 FUN_6f0bf060 挂接前置域B|=8")
    pin_imm32(rep, dis, 0x6F0BF0AC, 8, "E8 FUN_6f0bf060 摘尽清域B(8)")
    rep.check(struct.unpack_from("<I", pe.read(0x6F0BF2A7, 4), 0)[0] == 0x4009006B,
              "E9 FUN_6f0bf290 桶键 imm 站 0x6f0bf2a7=0x4009006b",
              hx(struct.unpack_from("<I", pe.read(0x6F0BF2A7, 4), 0)[0]))
    rep.check(struct.unpack_from("<I", pe.read(0x6F0BF2B4, 4), 0)[0] == 0x4009006B,
              "E10 FUN_6f0bf290 负路径 imm 站 0x6f0bf2b4",
              hx(struct.unpack_from("<I", pe.read(0x6F0BF2B4, 4), 0)[0]))
    pin(rep, dis, VA_FIRE_64 + 4, "push", "0x40090064", "E11 fire 0x40090064=FUN_6f0be3a0（查询 FUN_6f0566d0）")
    pin(rep, dis, 0x6F0BE3C4, "mov", "dword ptr [0x6fb6642c], 0x40090064", "E12 事件件写站 [0x6fb6642c]=0x40090064（=EV64+8）")
    pin(rep, dis, 0x6F0BE494, "mov", "dword ptr [0x6fb66444], 0x40090065", "E13 事件件写站 [0x6fb66444]=0x40090065（EV65+8）")
    pin(rep, dis, 0x6F0BE418, "mov", "dword ptr [0x6fb6645c], 0x40090067", "E14 事件件写站 [0x6fb6645c]=0x40090067（EV67+8）")
    pin(rep, dis, 0x6F0BE588, "mov", "dword ptr [0x6fb66490], 0x4009006b", "E15 转发件写站 [0x6fb66490]=0x4009006b（EV6B+8）")
    pin(rep, dis, 0x6F0BE580, "mov", "eax, dword ptr [edx + 0x2c]", "E16 FUN_6f0be530 拷 ev+0x2c（滚轮 delta 域）")
    pin(rep, dis, 0x6F0BE594, "call", None, "E17 FUN_6f0be530 尾 vt+0x10 派发（槽4 fire）")
    pin(rep, dis, 0x6F0BEEA6, "call", "0x6f0be530", "E18 vt+0x4c 基座 FUN_6f0beea0→转发体（ret 1）")
    cl = callers(pe, VA_FIRE_64)
    rep.check(sorted(cl) == sorted([0x6F0AAD2F, 0x6F0BED7A, 0x6F0BEE85]),
              "E19 fire 0x40090064 直调恰 3=钮slot3/槽14/槽15", ",".join(hx(x) for x in sorted(cl)))
    cl = callers(pe, VA_FIRE_65)
    rep.check(cl == [0x6F0BEE34], "E20 fire 0x40090065 直调恰 1=槽15", ",".join(hx(x) for x in cl))
    cl = callers(pe, VA_FIRE_67)
    rep.check(sorted(cl) == sorted([0x6F0BEDD3, 0x6F0BEE06]),
              "E21 fire 0x40090067 直调恰 2=槽16/槽15（拖跟起与拖跟收）", ",".join(hx(x) for x in sorted(cl)))
    cl = callers(pe, VA_FWD_6B)
    rep.check(cl == [0x6F0BEEA6], "E22 0x4009006b 转发体直调恰 1=vt+0x4c 基座", ",".join(hx(x) for x in cl))


# ---------------------------------------------------------------- F. 相位门控（槽14/15/16）
def section_f(rep, pe, dis):
    rep.head("")
    rep.head("## F. 槽14/15/16 相位门控（E-0244 既档＋本窗门控站补全）")
    pin(rep, dis, 0x6F0BEC24, "push", "8", "F1 槽14=FUN_6f0bec20 命中按下（E-0244 既档体；首测域B(8)）")
    pin(rep, dis, 0x6F0BED40, "test", "byte ptr [esi + 0x1cc], 2", "F2 槽14：域B bit1（mask 2）即时触发门")
    pin(rep, dis, S14_S59, "call", None, "F3 槽14 即时支 vt+0xec（槽59 预钩）站")
    pin(rep, dis, S14_FIRE, "call", "0x6f0be3a0", "F4 槽14 即时 fire 0x40090064 站（按下即触发）")
    pin(rep, dis, 0x6F0BEDF4, "push", "8", "F5 槽15=FUN_6f0bedf0 抬起点击（首测域B(8)）")
    pin(rep, dis, 0x6F0BEDF8, "call", "0x6f0be380", "F6 槽15 首测域B(8)（拖跟支）")
    pin(rep, dis, S15_DRAG, "call", "0x6f0be3e0", "F7 槽15 拖跟支 fire 0x40090067＋清域B(8)")
    pin(rep, dis, 0x6F0BEE23, "test", "byte ptr [esi + 0x1cc], 4", "F8 槽15：域B bit2（mask 4）→释放通知门")
    pin(rep, dis, S15_FIRE65, "call", "0x6f0be470", "F9 槽15 fire 0x40090065 站（释放通知）")
    pin(rep, dis, 0x6F0BEE3C, "cmp", "eax, dword ptr [esi + 0x1dc]", "F10 槽15：[事件+0x14]==[+0x1dc] 捕获一致门")
    pin(rep, dis, 0x6F0BEE44, "test", "byte ptr [esi + 0x1cc], 2", "F11 槽15：域B bit1 非置才走释放点击")
    pin(rep, dis, S15_S59, "call", None, "F12 槽15 vt+0xec（槽59）站")
    pin(rep, dis, S15_FIRE64, "call", "0x6f0be3a0", "F13 槽15 fire 0x40090064 站（常规抬起触发）")
    pin(rep, dis, S16_FIRE67, "call", "0x6f0be3e0", "F14 槽16=FUN_6f0bedb0 拖跟 fire 站（E-0244 既档）")
    pin(rep, dis, 0x6F0AACA4, "call", "0x6f09b470", "F15 钮 slot3 默认支=FUN_6f09b470（伴生面 E-0244）")
    pin_imm32(rep, dis, 0x6F0AAC91, 0x40060064, "F16 钮 slot3 键事件 0x40060064（Space 0x20/Enter 0x201）")
    pin_imm32(rep, dis, 0x6F0AAC99, 0x40090069, "F17 钮 slot3 激活事件 0x40090069")
    pin(rep, dis, BTN_S3_FIRE64, "call", "0x6f0be3a0", "F18 钮 slot3 键触发 fire 0x40090064 站")
    cl = callers(pe, VA_REPEAT)
    rep.check(sorted(cl) == sorted([0x6F0AB86B, 0x6F0ABB5C]),
              "F19 FUN_6f0abd20 直调恰 2=FUN_6f0ab860/slot11 泵", ",".join(hx(x) for x in sorted(cl)))
    cl = callers(pe, VA_ARM)
    rep.check(sorted(cl) == sorted([0x6F0ABAA1, 0x6F0ABAE3]),
              "F20 FUN_6f0abd00（武装）直调恰 2=slot3 两臂", ",".join(hx(x) for x in sorted(cl)))


# ---------------------------------------------------------------- G. slot3 接收站与自动重复（②）
def section_g(rep, pe, dis):
    rep.head("")
    rep.head("## G. CScrollBar slot3 接收站 FUN_6f0aba60 与自动重复站")
    pin_imm32(rep, dis, TK_B_CMP, 0x40110065, "G1 slot3 分派 cmp 0x40110065（→值−step 支）")
    pin(rep, dis, 0x6F0ABA69, "mov", "eax, dword ptr [ecx + 8]", "G2 slot3 读 [事件+8]（token 写回域）")
    pin_imm32(rep, dis, TK_A_CMP, 0x40110064, "G3 分派 cmp 0x40110064（→值+step 支）")
    pin(rep, dis, 0x6F0ABA75, "test", "eax, eax", "G4 事件号 0 支→自身 vt+0x4c")
    pin(rep, dis, 0x6F0ABAB5, "call", None, "G5 事件号 0 臂尾调 vt+0x4c（槽19）")
    pin_imm32(rep, dis, TK_R_CMP, 0x40110066, "G6 分派 cmp 0x40110066（→撤武装支）")
    pin(rep, dis, 0x6F0ABAFC, "call", "0x6f0ab260", "G7 默认支尾跳 FUN_6f0ab260（CSlider 拇指拖拽）")
    pin(rep, dis, 0x6F0ABA80, "movss", "xmm0, dword ptr [esi + 0x1f8]", "G8 +step 支读 [+0x1f8]（step_size）")
    pin(rep, dis, 0x6F0ABA88, "addss", "xmm0, dword ptr [esi + 0x1f4]", "G9 值+step")
    pin(rep, dis, 0x6F0ABA9A, "call", "0x6f0ab3b0", "G10 SetPosition(new, notify=1)（E-0315③ 同原语）")
    pin(rep, dis, 0x6F0ABACA, "subss", "xmm0, dword ptr [esi + 0x1f8]", "G11 −step 支值−step")
    pin(rep, dis, 0x6F0ABAA1, "call", "0x6f0abd00", "G12 +step 支尾武装 FUN_6f0abd00")
    pin(rep, dis, 0x6F0ABAE3, "call", "0x6f0abd00", "G13 −step 支尾武装同体")
    pin(rep, dis, 0x6F0ABB08, "call", "0x6f0ab860", "G14 0x40110066 臂=FUN_6f0ab860（撤武装）")
    pin(rep, dis, VA_ARM, "mov", "dword ptr [ecx + 0x20c], 1", "G15 FUN_6f0abd00：[+0x20c]=1（武装）")
    pin(rep, dis, 0x6F0ABD0A, "mov", "dword ptr [ecx + 0x204], 0", "G16 FUN_6f0abd00：[+0x204]=0（累计清零）")
    pin(rep, dis, 0x6F0ABD26, "cmp", "dword ptr [esi + 0x20c], 0", "G17 FUN_6f0abd20：未武装早退门")
    pin(rep, dis, 0x6F0ABD34, "addss", "xmm0, dword ptr [esi + 0x204]", "G18 acc=dt+[+0x204]")
    pin(rep, dis, 0x6F0ABD3C, "movss", "xmm1, dword ptr [esi + 0x208]", "G19 门限=[+0x208]（ctor 0.125f）")
    pin(rep, dis, 0x6F0ABD44, "comiss", "xmm0, xmm1", "G20 acc≤门限 早退")
    pin(rep, dis, 0x6F0ABD57, "subss", "xmm0, xmm1", "G21 acc−=门限（余数留存）")
    pin(rep, dis, 0x6F0ABD51, "mov", "ecx, dword ptr [esi + 0x1fc]", "G22 方向判=钮 A（inc）是否仍按住")
    pin_imm32(rep, dis, 0x6F0ABD5B, 4, "G23 谓词掩码 4（域A bit2=pressed，槽14 所置）")
    pin(rep, dis, 0x6F0ABD65, "call", "0x6f0be360", "G24 域A 谓词=FUN_6f0be360（E-0169 既档）")
    pin(rep, dis, 0x6F0ABD73, "movss", "xmm0, dword ptr [esi + 0x1f8]", "G25 按住支=值+step（inc）")
    pin(rep, dis, 0x6F0ABD92, "movss", "xmm0, dword ptr [esi + 0x1f4]", "G26 否则支=值−step（dec）")
    pin(rep, dis, 0x6F0ABD88, "call", "0x6f0ab3b0", "G27 重复步 SetPosition(new, notify=1)")
    pin(rep, dis, 0x6F0AB864, "mov", "dword ptr [esp], 0", "G28 FUN_6f0ab860：tick(dt=0.0)")
    pin(rep, dis, 0x6F0AB870, "mov", "dword ptr [esi + 0x20c], 0", "G29 撤武装 [+0x20c]=0")
    pin(rep, dis, 0x6F0ABB41, "call", "0x6f0ab2e0", "G30 slot11=基座 FUN_6f0ab2e0（真则进重复体）")
    pin(rep, dis, 0x6F0ABB5C, "call", "0x6f0abd20", "G31 slot11 →FUN_6f0abd20(dt)（每帧重复泵）")
    pin(rep, dis, 0x6F0AB2FE, "call", "0x6f0a3680", "G32 基座门=FUN_6f0a3680（帧基座更新，e0325f 既档）")


# ---------------------------------------------------------------- H. ③滚轮臂 FUN_6f0b6430
def section_h(rep, pe, dis):
    rep.head("")
    rep.head("## H. CTextArea 全局事件槽 FUN_6f0b6000 与滚轮臂 FUN_6f0b6430（③转录）")
    pin(rep, dis, 0x6F0B6006, "mov", "edx, dword ptr [eax + 8]", "H1 头：edx=[事件+8]")
    pin(rep, dis, 0x6F0B6009, "test", "edx, edx", "H2 事件号 0 分流（滚轮支）")
    pin_imm32(rep, dis, 0x6F0B600F, 0x40100064, "H3 非零支 cmp 0x40100064（滑条值通知）")
    pin(rep, dis, 0x6F0B6017, "mov", "dword ptr [ecx + 0x220], 1", "H4 0x40100064 臂→[+0x220]=1（重填标）")
    pin(rep, dis, 0x6F0B6025, "cmp", "dword ptr [eax + 0x2c], 0", "H5 滚轮支读 [事件+0x2c]（delta，E-0322④）")
    pin(rep, dis, 0x6F0B602B, "call", "0x6f0b6430", "H6 delta<0 →FUN_6f0b6430（下滚）")
    pin(rep, dis, 0x6F0B6036, "call", "0x6f0b6460", "H7 delta>=0 →FUN_6f0b6460（上滚）")
    pin(rep, dis, VA_WHEEL_DN, "mov", "ecx, dword ptr [ecx + 0x20c]", "H8 FUN_6f0b6430：目标=[+0x20c]（内嵌滚动条）")
    pin(rep, dis, 0x6F0B6439, "movss", "xmm0, dword ptr [ecx + 0x1f4]", "H9 读 [+0x1f4]（当前值）")
    pin(rep, dis, 0x6F0B6441, "subss", "xmm0, dword ptr [ecx + 0x1f8]", "H10 值−step（下滚一行）")
    pin_imm32(rep, dis, 0x6F0B6436, 1, "H11 SetPosition 通知=1")
    pin(rep, dis, 0x6F0B644E, "call", "0x6f0ab3b0", "H12 SetPosition=new 值（体 ret，无返回值）")
    pin(rep, dis, VA_WHEEL_UP, "mov", "ecx, dword ptr [ecx + 0x20c]", "H13 FUN_6f0b6460：同目标")
    pin(rep, dis, 0x6F0B6469, "movss", "xmm0, dword ptr [ecx + 0x1f8]", "H14 读 [+0x1f8]")
    pin(rep, dis, 0x6F0B6471, "addss", "xmm0, dword ptr [ecx + 0x1f4]", "H15 值+step（上滚一行）")
    pin(rep, dis, 0x6F0B6490, "mov", "dword ptr [ecx + 0x20c]", "H16 旁证 FUN_6f0b6490=位取下限（增补四⑤ 既档）")
    pin(rep, dis, 0x6F0B6499, "movss", "dword ptr [ecx + 0x1ec]", "H17 下限值读 [+0x1ec]")
    pin(rep, dis, 0x6F0B64B0, "mov", "dword ptr [ecx + 0x20c]", "H18 旁证 FUN_6f0b64b0=位取上限")
    pin(rep, dis, 0x6F0B64B9, "movss", "dword ptr [ecx + 0x1f0]", "H19 上限值读 [+0x1f0]")
    cl = callers(pe, VA_WHEEL_DN)
    rep.check(sorted(cl) == sorted([0x6F0B602B, 0x6F0B6098]),
              "H20 FUN_6f0b6430 直调恰 2=FUN_6f0b6000 delta<0 臂＋键盘 ↓ 臂", ",".join(hx(x) for x in sorted(cl)))
    cl = callers(pe, VA_WHEEL_UP)
    rep.check(sorted(cl) == sorted([0x6F0B6036, 0x6F0B608A]),
              "H21 FUN_6f0b6460 直调恰 2=FUN_6f0b6000 delta>=0 臂＋键盘 ↑ 臂", ",".join(hx(x) for x in sorted(cl)))
    cl = callers(pe, 0x6F0B6490)
    rep.check(cl == [0x6F0B60B4], "H22 FUN_6f0b6490 直调恰 1=键盘 End(0x20b) 臂", ",".join(hx(x) for x in cl))
    cl = callers(pe, 0x6F0B64B0)
    rep.check(sorted(cl) == sorted([0x6F0B60A6, 0x6F2B99F1, 0x6F2E8517, 0x6F3945F6, 0x6F394659]),
              "H23 FUN_6f0b64b0 直调恰 5=键盘 Home(0x20a) 臂＋4 屏带站（归属沿留）",
              ",".join(hx(x) for x in sorted(cl)))
    pin(rep, dis, 0x6F0B6070, "push", "ebp", "H24 键盘滚动臂 FUN_6f0b6070（slot3 邻带）")
    pin_imm32(rep, dis, 0x6F0B6079, 0xFFFFFDFB, "H25 键码换算 add -0x205（基键 0x205）")
    pin(rep, dis, 0x6F0B6083, "jmp", "dword ptr [eax*4 + 0x6f0b60e4]", "H26 跳表 0x6f0b60e4（九项）")
    for idx, want, label in [
        (0, 0x6F0B608A, "H27 跳表[0]=键 0x205(↑)→FUN_6f0b6460 上滚一行"),
        (2, 0x6F0B6098, "H28 跳表[2]=键 0x207(↓)→FUN_6f0b6430 下滚一行"),
        (5, 0x6F0B60A6, "H29 跳表[5]=键 0x20a(Home)→FUN_6f0b64b0 位取上限（顶/最旧）"),
        (6, 0x6F0B60B4, "H30 跳表[6]=键 0x20b(End)→FUN_6f0b6490 位取下限（底/最新）"),
        (7, 0x6F0B60C2, "H31 跳表[7]=键 0x20c(PgUp)→FUN_6f0b63f0 位+行框数"),
        (8, 0x6F0B60D0, "H32 跳表[8]=键 0x20d(PgDn)→FUN_6f0b63b0 位−行框数"),
        (1, 0x6F0B60DE, "H33 跳表[1]=键 0x206→默认 ret 0"),
        (3, 0x6F0B60DE, "H34 跳表[3]=键 0x208→默认 ret 0"),
        (4, 0x6F0B60DE, "H35 跳表[4]=键 0x209→默认 ret 0"),
    ]:
        got = struct.unpack_from("<I", pe.read(0x6F0B60E4 + 4 * idx, 4), 0)[0]
        rep.check(got == want, label, hx(got))


# ---------------------------------------------------------------- I. ④ +0x1f8 与 CTextArea ctor 段
def section_i(rep, pe, dis):
    rep.head("")
    rep.head("## I. ④+0x1f8（E-0315③ step_size）：ctor 缺省／apply／聊天滚动条直写 1.0f")
    pin(rep, dis, 0x6F0AAEEC, "mov", "dword ptr [esi + 0x1e4], 0", "I1 CSlider ctor：[+0x1e4]=0（水平缺省）")
    pin(rep, dis, 0x6F0AAEF6, "mov", "dword ptr [esi + 0x1ec], 0", "I2 [++0x1ec]=0（min）")
    rep.check(struct.unpack("<I", pe.read(0x6F0AAF06, 4))[0] == 0x3F800000,
              "I3 [+0x1f0]=1.0f（max）imm 位型", hx(struct.unpack("<I", pe.read(0x6F0AAF06, 4))[0]))
    rep.check(struct.unpack("<I", pe.read(0x6F0AAF1A, 4))[0] == 0x3C23D70A,
              "I4 [+0x1f8]=0x3c23d70a（0.01f 缺省步长，E-0315③ 既档）",
              hx(struct.unpack("<I", pe.read(0x6F0AAF1A, 4))[0]))
    pin_imm32(rep, dis, 0x6F0AAF60, 0x40090067, "I5 CSlider ctor 拇指注册 FUN_6f0bf060(0x40090067)（拖拽）")
    pin_imm32(rep, dis, 0x6F0AAF7A, 0x202, "I6 CSlider ctor 自身域B |=0x202")
    pin(rep, dis, TA_SB_CTOR, "call", "0x6f0ab630", "I7 CTextArea ctor：内嵌滚动条构造站")
    pin(rep, dis, 0x6F0B5820, "mov", "dword ptr [esi + 0x20c], edi", "I8 落 [+0x20c]")
    pin(rep, dis, TA_SB_AXIS, "mov", "dword ptr [edi + 0x1e4], 1", "I9 [+0x1e4]=1（垂直）")
    pin(rep, dis, TA_SB_PLACE, "call", "0x6f0abbc0", "I10 定位站（垂直：inc 顶/dec 底）")
    pin(rep, dis, 0x6F0B583F, "call", None, "I11 slot66 拇指重排")
    rep.check(struct.unpack("<I", pe.read(0x6F0B5855, 4))[0] == 0x3CF5C28F,
              "I12 FUN_6f0bd960(sb+0xb4, 0.03f)（宽因子 ctor 缺省，增补四勘误既档）",
              hx(struct.unpack("<I", pe.read(0x6F0B5855, 4))[0]))
    pin(rep, dis, TA_SB_MIN, "mov", "dword ptr [ecx + 0x1ec], 0", "I13 [+0x1ec]=0")
    pin(rep, dis, TA_SB_MAX, "mov", "dword ptr [ecx + 0x1f0], 0x3f800000", "I14 [+0x1f0]=1.0f")
    pin(rep, dis, TA_SB_POS, "call", "0x6f0ab3b0", "I15 FUN_6f0ab3b0(sb, 1.0f, 1)→[+0x1f4]=1.0（初值位）")
    pin(rep, dis, TA_SB_STEP, "mov", "dword ptr [ecx + 0x1f8], 0x3f800000",
        "I16 ★[+0x1f8]=1.0f 直写站 0x6f0b58ae（step_size=1 行/步）")
    pin_imm32(rep, dis, TA_SB_CLRB_ARG, 0x200, "I17 push 0x200 站→FUN_6f0bf320(sb, 0x200)")
    pin(rep, dis, TA_SB_CLRB, "call", "0x6f0bf320", "I17b call 站")
    pin_imm32(rep, dis, 0x6F0B58C4, 0x40100064, "I18 FUN_6f0ab340(0x40100064, ta, 1)（值通知注册）")
    pin(rep, dis, TA_SB_REG6B, "call", "0x6f0bf290", "I19 FUN_6f0bf290(0, ta, 1)（0x4009006b 转发桶，token=0）")
    pin(rep, dis, TA_SB_HIDE, "call", None, "I20 vt+0xd0 隐藏（构造即隐藏）")


# ---------------------------------------------------------------- J. token 写回普查与验收向量
def section_j(rep, pe, dis):
    rep.head("")
    rep.head("## J. 钮 token imm32 全库普查与验收向量（机械可核）")
    for va, want, label in [
        (TK_A_REG, 0x40110064, "J1 imm 0x40110064 站=ctor 注册"),
        (TK_A_CMP, 0x40110064, "J2 imm 0x40110064 站=slot3 比较"),
        (TK_B_REG, 0x40110065, "J3 imm 0x40110065 站=ctor 注册"),
        (TK_B_CMP, 0x40110065, "J4 imm 0x40110065 站=slot3 比较"),
        (TK_R_REG_A, 0x40110066, "J5 imm 0x40110066 站=ctor 注册（钮 A）"),
        (TK_R_REG_B, 0x40110066, "J6 imm 0x40110066 站=ctor 注册（钮 B）"),
        (TK_R_CMP, 0x40110066, "J7 imm 0x40110066 站=slot3 比较"),
    ]:
        try:
            i = dis.at(va)
            ok = i.mnemonic in ("push", "cmp") and ("0x%08x" % want) in i.op_str
            rep.check(ok, label, "got=%s %s" % (i.mnemonic, i.op_str))
        except Exception as exc:
            rep.check(False, label, "EXC %s" % type(exc).__name__)
    s = imm32_sites(pe, 0x40110064)
    rep.check(sorted(s) == sorted([0x6F0AB6D1, 0x6F0ABA7A]),
              "J8 全库 imm32 0x40110064 恰 2 站（fire 侧零写站→token 由桶表项写回 [事件+8]）",
              ",".join(hx(x) for x in sorted(s)))
    s = imm32_sites(pe, 0x40110065)
    rep.check(sorted(s) == sorted([0x6F0AB768, 0x6F0ABA6D]), "J9 全库 imm32 0x40110065 恰 2 站",
              ",".join(hx(x) for x in sorted(s)))
    s = imm32_sites(pe, 0x40110066)
    rep.check(sorted(s) == sorted([0x6F0AB71A, 0x6F0AB7B1, 0x6F0ABAF3]), "J10 全库 imm32 0x40110066 恰 3 站",
              ",".join(hx(x) for x in sorted(s)))
    rep.head("")
    rep.head("## K. 验收向量（交写码窗；期望全部源自本摘要字节钉，零运行期）")
    rep.head("  [V1] 垂直滚动条（+0x1e4=1）：inc 钮 [+0x1fc] SetPoint(1 TOP←1 TOP, 0, 0, 1)、"
             "dec 钮 [+0x200] SetPoint(7 BOTTOM←7 BOTTOM, 0, 0, 1)；每次 ctor/apply13/轴 set 后重跑定位站，"
             "slot66 只动拇指（FUN_6f0ab550）。")
    rep.head("  [V2] 水平滚动条（+0x1e4=0）：inc 钮 SetPoint(5 RIGHT←5 RIGHT, 0, 0, 1)、"
             "dec 钮 SetPoint(3 LEFT←3 LEFT, 0, 0, 1)。")
    rep.head("  [V3] 单击 inc（token 0x40110064）：SetPosition(值+step, notify=1)+武装([+0x20c]=1,[+0x204]=0)；"
             "单击 dec（0x40110065）值−step 同武装；通知即 0x40100064 fire→CTextArea [+0x220]=1。")
    rep.head("  [V4] 按住：slot11 每帧 FUN_6f0abd20(dt)，[+0x204] 累计至 >0.125f 减门限重发 ±step"
             "（方向=钮 A 域A bit2 仍按住?+：−）；释放（0x40110066）FUN_6f0ab860 tick(0)+撤武装。")
    rep.head("  [V5] 滚轮（事件号 0，[+0x2c] delta）：delta<0 →FUN_6f0b6430=SetPosition(值−step, 1)（下滚一行）；"
             "delta>=0 →FUN_6f0b6460=+step（上滚一行）；聊天滚动条 step=1.0f（I16 直写站）。")
    rep.head("  [V6] 相位：inc/dec 钮域B=2|4|0x80 →按下即 fire 0x40090064（槽14 域B bit1 支），"
             "释放只 fire 0x40090065（槽15 域B bit2 支）；常规钮（无 bit1）释放才 fire 0x40090064。")


def main():
    game = None
    write = check = False
    args = sys.argv[1:]
    i = 0
    while i < len(args):
        if args[i] == "--write":
            write = True
        elif args[i] == "--check":
            check = True
        else:
            game = args[i]
        i += 1
    if not game:
        print("usage: probe_e0325h_scrollbar_ev.py <Game.dll> [--write|--check]")
        return 2
    pe = PE(game)
    dis = Dis(pe)
    rep = Report()
    rep.head("# e0325h-scrollbar-ev.txt -- MENU-EV12 屏 11 ChatScrollBar 沿留四项清账（E-0325 增补六）")
    rep.head("# 生成：evidence/parsers/probe_e0325h_scrollbar_ev.py（确定性输出，零时间戳）")
    for fn in (section_a, section_b, section_c, section_d, section_e, section_f, section_g,
               section_h, section_i, section_j):
        rep.section(fn.__name__, lambda fn=fn: fn(rep, pe, dis))
    rep.head("")
    rep.head("PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    text = "\n".join(rep.lines) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(text, end="")
    print("sha256(all-text) = %s" % digest)
    if rep.failed:
        print("SELF-CHECK FAILED -- --write refused")
        return 1
    if write:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print("WROTE %s" % SUMMARY_OUT)
    if check:
        old = open(SUMMARY_OUT, "rb").read()
        if old != text.encode("utf-8"):
            print("CHECK MISMATCH")
            return 1
        print("CHECK OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
