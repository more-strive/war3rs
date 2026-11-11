#!/usr/bin/env python3
"""E-0106 桥侧产物解析（e106a..e106h 八 job raw → 自足摘要）。

逐 job 提取 normalized_result（content[].text 内 JSON），断言 subject
digest 前缀 = Game.dll e04d1716…，渲染伪码全文与关键结论摘录：
  - 子任务①：视口栈（实为 EGxRenderState 渲染状态脏队列）头体/枚举类型串/
    槽1 apply switch 全文；gamma 公开链（thunk/getter/重应用宿主）全文摘录；
  - 子任务②：CObserver 构造体 / AUGATEWAY 516B 布局（0x204 步长 + ENU@+0x104
    清零位）/ FUN_6f2b6d90 选择索引 / realms.ini 全库唯一引用链；
  - RENDER.md G1 五链节对表（在库 E-ID 映射，无新证据）。

输出：evidence/summaries/e0106-g1tail.txt（确定性，无时间戳，双跑同哈希）。
"""

import hashlib
import json
import sys
from pathlib import Path

RAW = Path(__file__).resolve().parents[1] / "raw"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0106-g1tail.txt"
EXPECT_PREFIX = "e04d1716603c075eb0c8e1e21cf1093a"

RAWS = [
    "out-20261111070728-e106a-g1tail-tjqf.json",
    "out-20261111071034-e106b-g1tail2-mupy.json",
    "out-20261111071158-e106c-g1tail3-6zcm.json",
    "out-20261111071258-e106d-g1tail4-j14m.json",
    "out-20261111071316-e106e-g1tail5-f4zh.json",
    "out-20261111071852-e106f-g1tail6-gsdo.json",
    "out-20261111071915-e106g-g1tail7-83hx.json",
    "out-20261111072105-e106h-g1tail8-wa65.json",
]

LINES = []
CACHE = {}


def emit(s=""):
    LINES.append(s)


def load(name):
    if name not in CACHE:
        p = RAW / name
        raw = p.read_bytes()
        CACHE[name] = (hashlib.sha256(raw).hexdigest(), json.loads(raw.decode("utf-8")))
    return CACHE[name]


def call(name, idx):
    _sha, doc = load(name)
    r = doc["results"][idx]
    body = json.loads("".join(c["text"] for c in r["result"]["content"]))
    subj = body["subject"]["digest"]["sha256"]
    assert subj.startswith(EXPECT_PREFIX), (name, idx, subj)
    return r["call"], body.get("normalized_result")


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")

    emit("# E-0106 桥侧产物解析（jobs e106a..e106h，8 job / 43 调用）")
    emit("# subject 断言：Game.dll sha256 前缀 %s（逐调用核验）" % EXPECT_PREFIX + "…")
    emit("# raw 清单与哈希：")
    for name in RAWS:
        sha, doc = load(name)
        emit("  %s sha256=%s (%d calls)"
             % (name, sha, len(doc["results"])))
    emit()

    # ── 子任务①：视口栈 = EGxRenderState 渲染状态脏队列 ──
    emit("== 子任务① 视口栈结构定案（E-0022 未决收口 + 标签订正）==")
    _, p5f30 = call(RAWS[0], 0)
    _, p4cc0 = call(RAWS[0], 1)
    emit("FUN_6f0e5f30（EGxRenderState 索引栈扩容：Ordinal_405 realloc / 401 alloc+拷贝+403")
    emit("free；类型串 s___AW4EGxRenderState___6fb7e3e8 = enum EGxRenderState）全文：")
    emit(p5f30.rstrip())
    emit()
    emit("FUN_6f0e4cc0(n)=向上取 2 的幂（>0x3f 直取 0x40 并写 this+0xc 粒度字段）全文：")
    emit(p4cc0.rstrip())
    emit()
    emit("在库伪码（evidence/summaries/e0022-tail-pseudo.txt）结构重读——")
    emit("FUN_6f0e5270：头 {+0x24 capacity, +0x28 count, +0x2c 索引数组指针, +0x30 粒度}")
    emit("（=FUN_6f0e5f30 的 {+0,+4,+8} 子对象 + FUN_6f0e4cc0 的 +0xc）；粒度 0→取 2 幂")
    emit("(5→8)；FUN_6f0e5f30(取整容量) 扩索引栈；count=5；初始化循环：")
    emit("  A 栈 this+0x52c（0x14 步长×5 槽）每槽 +0x10 脏标记=1；")
    emit("  B 栈 this+0x538（0xc 步长×5 槽）每槽 {d0,d1,d2} = ~A 槽 {+0,+4,+8}（按位取反，")
    emit("  保证首次重放必触发）。索引数组 idx[i]=i。")
    emit("FUN_6f0e54f0（脏队列 flush）：count this+0x28 LIFO 递减出栈 idx；")
    emit("  A[idx]+0x10 脏且 A[idx]{0,4,8} != B[idx]{0,4,8} → 虚调 (*this)[1](idx)；")
    emit("  然后 B=A 三 dword 同步、A[idx]+0x10=0；收尾 count=0。全文在库（同上文件）。")
    emit()
    _, p_app = call(RAWS[1], 0)
    emit("CGxDeviceOpenGl 槽1（vt+4）= FUN_6f0ea310 = 渲染状态逐态应用 switch 全文：")
    emit(p_app.rstrip())
    emit("槽位语义（switch 定案）：0=glPolygonOffset(f*-16.0,-1.0f)+GL_POLYGON_OFFSET_FILL")
    emit("  (0x8037) 使能/0=关；1=glMaterialfv(GL_FRONT_AND_BACK 0x408, 0x1602")
    emit("  GL_AMBIENT_AND_DIFFUSE, RGBA u32 逐字节×1/255)；2=同构 0x1600 GL_AMBIENT；")
    emit("  3=0xba1 GL_BLEND 使能开关；4=空转（default no-op）。")
    emit("**标签订正（E-0022 勘误）**：『视口/裁剪栈初始化（5 层）』『视口脏检查重放』")
    emit("  实为 EGxRenderState 渲染状态脏队列（5 态：polygonOffset/材质AD/材质A/Blend/")
    emit("  空），与视口 glViewport 无关。FUN_6f0e54f0 callers=0x6f0ea500(GL 初始态)/")
    emit("  0x6f0eaa30(场景刷新包装ead80+ac20+aa60+eb230+54f0)/0x6f0ef590(8灯装配)/")
    emit("  0x6f0ef910。A/B 两栈数组的分配点未逐函数定位（未决）。")
    emit()

    # ── 子任务①b gamma 公开链 ──
    emit("== 子任务①b gamma 换算源闭环（E-0056 事实②收口）==")
    _, p3310 = call(RAWS[6], 0)
    emit("FUN_6f0e3310 = gamma 公开 API thunk 全文（单例 vt+0x1c 直达派生槽7）：")
    emit(p3310.rstrip())
    emit()
    _, p5000 = call(RAWS[7], 0)
    emit("FUN_6f0e5000 = gamma 缓存 getter 全文：")
    emit(p5000.rstrip())
    emit("（this+0xd8 与 FUN_6f0e50a0 存值器同字段，E-0056 事实①对合）")
    emit()
    _, p7670 = call(RAWS[6], 1)
    emit("FUN_6f0e7670（显示模式切换失败重试+gamma 重应用）关键尾段摘录：")
    emit("  模式结构 in_ECX[0x25..0x2a] 暂存 → FUN_6f0e7910 释放 → FUN_6f0e5050/7980/78b0")
    emit("  重绑 → 失败两轮重试 → ChangeDisplaySettingsExA(0,0,0,0,0)+『Unable to set")
    emit("  graphics mode』Ordinal_463/461 错误框 → 成功尾：")
    emit("  (**(code **)(iVar1 + 0x1c))((float)FUN_6f0e5000(1))  ← vt+0x1c(gamma 重应用)")
    emit()
    _, pwnd = call(RAWS[6], 2)
    emit("FUN_6f0e7e50 主窗 wndproc WM_SETFOCUS(case 7) 摘录（E-0018 行为对合+订正）：")
    emit("  if (DAT_6fbc546c==0 && FUN_6f0e51f0()==0 && piVar1[0x160]==0) {")
    emit("    FUN_6f0e7980(piVar1+0x25); FUN_6f0e78b0();")
    emit("    (**(code **)(*piVar1 + 0x1c))((float)FUN_6f0e5000(1)); }  ← gamma 重应用")
    emit("  E-0018 原文『this[0]虚表+0x1c 渲染回调（FUN_6f0e5000(1) 时间源）』双标签订正：")
    emit("  槽7=gamma 应用（非渲染回调）；FUN_6f0e5000=gamma getter（非时间源）。")
    emit()
    _, ptab = call(RAWS[6], 6)
    emit("FUN_6f0ec940（BlizPlay 子窗 wndproc）TAB 分支摘录：")
    emit("  (param_2==0x105 WM_CHAR? && param_3==9 TAB) && DAT_6fb66c6c==7(WM_SETFOCUS 记录):")
    emit("    iVar1=piVar2[0x36]; (**(code **)(*piVar2 + 0x1c))(0x3f800000 /*1.0f*/, 1);")
    emit("    piVar2[0x36]=iVar1;  ← gamma 强制回 1.0（force=1）+ 字段暂存恢复")
    emit("  尾链 CallWindowProcA(DAT_6fbc5e98)。")
    emit()
    _, p590 = call(RAWS[6], 7)
    emit("FUN_6f0ef590（8 灯场景装配=脏队列消费+gamma）尾段摘录：")
    emit("  ... 8 灯循环（in_ECX+0xf0 区 0x24 步长，type==0 方向光归一化 sqrt(1/len²)）")
    emit("  ... FUN_6f0e5270(); FUN_6f0e54f0();   ← 脏队列初始化+flush")
    emit("  (**(code **)(*in_ECX + 0x1c))((float)FUN_6f0e5000(1));  ← gamma 重应用")
    emit("  （E-0022 的 8 灯源数据 this+0x3ac 步长 0x24 与本循环区段对合）")
    emit()
    emit("直调孤儿复核：procedure_callers(FUN_6f0ec0d0)=0（gamma 第二应用体，e106b raw）；")
    emit("E-0056 已证 FUN_6f0e7750 直调 0、xrefs(0x6f95d97c)=空（e106a raw xrefs=[]）。")
    emit("换算式字节定案（零桥）：见 evidence/summaries/e0106-gamma-chain.txt——")
    emit("  gamma_f=(100-pref)/100.0，状态5 case@0x6f0234af，pref=30→0.7。")
    emit("  E-0018『FUN_6f0e5000(1) 时间源』『0.4545454…≈1/2.2 BlizPlay 公式』与本链并存")
    emit("  不悖：BlizPlay 路径（FUN_6f0e9db0）是独立公式；设备路径=本链。")
    emit()

    # ── 子任务②：E-0021 残余 ──
    emit("== 子任务② E-0021 未决①③⑤⑥ ==")
    _, pobs = call(RAWS[0], 2)
    emit("① FUN_6f055c90 = CObserver 构造全文（Ghidra 符号直标 CObserver::vftable）：")
    emit(pobs.rstrip())
    emit("  定案：CObserver 对象=12B {vftable, +4=0, +8=0}。继承链 FUN_6f055c90(CObserver)")
    emit("  → FUN_6f097050(CLayer) → FUN_6f0a0b80(CFrame) → 屏幕类（E-0021/E-0055/E-0017")
    emit("  三面互证闭合）。E-0055 定名来源=CFadeTimer 父类 RTTI；本刀=函数体直标。")
    emit()
    _, palloc = call(RAWS[0], 4)
    emit("③ AUGATEWAY 516B 布局定案。FUN_6f2c63f0（池分配器）全文：")
    emit(palloc.rstrip())
    emit("  定案：元素步长 0x204=516B；分配时 *(obj+4)=0 与 *(obj+0x104)=0 两字节清零=")
    emit("  两个 256B 串缓冲的首字节。结合在库 FUN_6f2f0560 伪码（evidence/summaries/")
    emit("  e0019-pseudo.txt）：复制源=栈连续区 [ZONE dword][local_224[256]][local_124[256]]")
    emit("  （129 dword=516B），local_224=键 %d 的值（服务器地址），local_124=键 ENU 的值。")
    emit("  **AUGATEWAY = { i32 zone @+0x00; char address[256] @+0x04; char enu[256] @+0x104 }")
    emit("  = 0x204 = 516B；ENU 串落位 = +0x104**（E-0021 未决③闭合，E-0095 边界条目解除）。")
    emit("  附：池头 {+0 capacity, +1 count, +2 base, +3 粒度}（FUN_6f2f0560 的 local_23c[1..4]），")
    emit("  尾迁 FUN_6f2e47e0(count,base)→接收者+8 区、粒度落接收者+0x14。")
    emit()
    _, psel = call(RAWS[0], 3)
    emit("⑤ FUN_6f2b6d90 = 按 ENU 名定位当前网关索引 全文：")
    emit(psel.rstrip())
    emit("  定案：receiver {+4 count, +8 池基址}；Ordinal_509(=strnicmp, E-0058) 大小写")
    emit("  不敏感比较 AUGATEWAY[i].ENU(+0x104) 与 in_EDX 串（上限 0x7fffffff）；命中返回")
    emit("  序号 i，遍历尽返回 0xffffffff（未选择）。步长 0x204 与分配器互证。")
    emit("  FUN_6f2f0560 语境：param_1(EDX)=当前 ENU 名（选择恢复用）、param_2(CL)=装载源")
    emit("  标志（0=bnserver 走 VER 门+选择恢复；1=realms 跳过 VER 门直接列表装载）。")
    emit()
    _, ptrace = call(RAWS[0], 8)
    mt = ptrace["matches"]
    rf = ptrace["references"]
    emit("⑥ realms.ini 外部域路径定案。trace_feature『realms.ini』：")
    emit("  串匹配 %d 处：%s" % (len(mt), json.dumps(mt, ensure_ascii=False)))
    for r in rf:
        cp = r["containing_procedure"]["procedure"]
        emit("  引用 %d 处：0x%s ← 宿主 %s（body %s..%s）"
             % (len(rf), r["source_address"][2:], cp["name"], cp["body"]["ranges"][0]["start"],
                cp["body"]["ranges"][0]["end"]))
    emit("  定案：『realms.ini』字面串在 Game.dll 仅 1 处引用（CMainMenu 构造 FUN_6f2a7e20")
    emit("  内 0x6f2a806b，E-0015 锚），经 FUN_6f2f0810(x,1)→FUN_6f18b1d0（Ordinal_501 拷")
    emit("  260B 栈缓冲+_ismbcspace 裁尾，E-0026）→Ordinal_281(Storm 文件系统开)/280(关)。")
    emit("  **Game.dll 侧无任何路径拼接**——字面名原样交 Storm 域。Storm 域内根目录解析=")
    emit("  Storm.dll 内部体（E-0058 未决① 0x150226b0，Storm 桥面，本桥 Game.dll 不覆盖）")
    emit("  ——未决⑥收窄定案：Game.dll 侧闭合，剩余为 Storm.dll 面。")
    emit()

    # ── 子任务③指针 + G1 对表 ──
    emit("== 子任务③ COL TD/CHD 复核 ==")
    emit("  零桥字节定案见 evidence/summaries/e0106-col-vtable.txt：四案例（CGlueMgr 主表/")
    emit("  vt2、CAdManager、CGxDeviceOpenGl）TD/CHD 均 VA 形态；E-0004 无『存 RVA』记载")
    emit("  （引证落空）；连带发现表头-4 COL 布局链（E-0031 表尾读位差勘误建议）。")
    emit()
    emit("== 子任务④ RENDER.md G1 五链节对表（查库，无新投桥）==")
    rows = [
        ("窗口创建 RegisterClass/CreateWindowExA",
         "FUN_6f0e7d10 主窗（RegisterClassExA 'Warcraft III' style 0x20+光标"
         " BlizzardCursor.cur+CreateWindowExA 窗口/全屏双分支 wndproc=FUN_6f0e7e50）；"
         "FUN_6f0e9db0 BlizPlay 窗（RegisterClassA+CreateWindowExA）；上游=总装 FUN_6f0e74e0",
         "E-0012 结构面 + E-0018 语义面 + E-0078 产品化"),
        ("像素格式 ChoosePixelFormat/SetPixelFormat",
         "FUN_6f0ebeb0：PFD{nSize 0x28,ver 1,dwFlags 0x25,RGBA,cDepthBits=入参}"
         "→ChoosePixelFormat→DescribePixelFormat→SetPixelFormat",
         "E-0012（伪码在案）"),
        ("wgl 上下文 wglCreateContext/wglMakeCurrent",
         "FUN_6f0ebe20：GetDC→GetDeviceCaps(hdc,0xc) 深度 clamp[0x10,0x18]→wglCreateContext"
         "→ReleaseDC；FUN_6f0e78b0 GL 设备初始化：GetDC(this+0x578)→wglMakeCurrent→扩展探测"
         "→GL 初始态；wglMakeCurrent 另一调用点 0x6f0ebe90",
         "E-0012 + E-0018"),
        ("显示模式 ChangeDisplaySettings*/EnumDisplaySettings*",
         "FUN_6f0e7980 全屏切换（EnumDisplayDevicesA+EnumDisplaySettingsA+"
         "ChangeDisplaySettingsExA CDS_FULLSCREEN+SetWindowPos+ShowWindow(3)；NULL 入参恢复"
         "桌面）；FUN_6f0e8d40 初始化（EnumDisplaySettingsA 桌面基线+模式表 DAT_6fb66aa0"
         " 24 行+CDS_TEST 试探+CDS_FULLSCREEN 实切）",
         "E-0012 + E-0018"),
        ("帧呈现循环 SwapBuffers/wglSwapLayerBuffers",
         "FUN_6f0f0cc0 帧呈现（场景调度 FUN_6f0e65a0→this+0x504 位 0x20 ? "
         "wglSwapLayerBuffers(this+0x57c,1) : glFinish；截图分支 glReadBuffer/glReadPixels）；"
         "帧调度 FUN_6f0e65a0（帧计数/时间源/≤4 场景 pass 虚调）；引擎消息泵 FUN_6f148960"
         "（PeekMessageA PM_NOREMOVE→GetMessageA→FUN_6f14e350 分发）+第二泵"
         " DispatchMessageA@0x6f1533e3（前邻 TranslateMessageA）",
         "E-0012 + E-0018 + E-0056 事实④"),
    ]
    for i, (name, anchor, ev) in enumerate(rows, 1):
        emit("  %d. %s" % (i, name))
        emit("     锚：%s" % anchor)
        emit("     证据：%s" % ev)
    emit("  判定：五链节各自 REA 调用链与函数体伪码全部在库闭合 → **G1 门槛=满足**。")
    emit("  附注（不阻断门槛的证据尾巴，均已登记）：总装上游为虚表间接（持有者=引擎侧，")
    emit("  单例 DAT_6fbc5420 前端 thunk 带 0x6f0e2db0..0x6f0e3c50 已锚）；运行时时序未证；")
    emit("  GL 初始态/偏好 gamma 消费链/上游链（RENDER.md 依赖列三尾巴）已由 E-0022/E-0056/")
    emit("  E-0106 闭合。")
    emit()

    emit("== 适用范围 ==")
    emit("静态结构/调用形状（桥侧 Ghidra 12.1.4，game127.snapshot 热桥）；运行时时序未证。")
    emit()
    emit("== 未决汇总 ==")
    emit("① 渲染状态 A/B 栈数组分配点；状态机 FUN_6f023310 50 调用方归属与状态 5 arg2 装载；")
    emit("  ramp pow 指数 exp 实参；this+0x57c/0x580/0x584 对象化复核（E-0022 HDC/HGLRC/缓冲")
    emit("  标签 vs FUN_6f0ec0d0/FUN_6f0ec6b0 对象用法冲突——E-0022 该三字段记载需重读）。")
    emit("⑥ Storm.dll 281 内部体（E-0058 未决①，Storm 桥面）。")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8", newline="\n")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
