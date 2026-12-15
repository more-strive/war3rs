# 任务记录：BATTLE-MINIMAP-W2 对局小地图域 R365 沿留续取证窗（battle 台账 R381）

## 目标

消费 battle 台账 R380 沿留移交①「MINIMAP-NORMBOX-EV2 沿留（R366 起）六项零桥续」（原任务书面＝R365 沿留七项；班中对账＝①已由无限开发循环窗 R379/EV54＋R380/EV55 先落库闭＝本窗转对账＋余项六面 ②③④⑤⑥⑦），铺小地图/控制台锚点域取证面。纯取证零码。

## 现读基线与撞号对账

- 开工 HEAD＝e094320c（任务书所引 11f0fc0e 后菜单线两笔）；班中无限开发循环窗实时落库 R379（1af395f6）／R380（10fafd1a）→落库前 HEAD＝10fafd1a，台账真尾 R380→本窗顺延取号 **R381**（e0333 增补取 EV56）。落库前再核真尾，撞号＝先落库保号后到让号。
- 前身窗 sess_11c4c326（R365）ReadSession 核实＝idle 已收班（updatedAt 00:21Z）、R365 已落库零撞车＝接棒。

## 证据 ID 与资源依赖

- 在库消费：E-0140:36（FUN_6f0bd750 体级）/E-0143（求解瀑布）/e0313（走查 §D·slot46/47·FUN_6f78a2d0·§H.3）/e0333（MINIMAP-NORMBOX-EV2 增补·:722·:739·:774·EV54/EV55）/e0335:106/e0340 沿留⑧/E-0174（环队 push 面·WndProc）/E-0176（第二泵驱动 FUN_6f059b00）/E-0225④（FRAME[1] 工厂）/E-0193（CGameUI ctor 站）/E-0052（RTTI 型注册表）。
- 零桥新证：Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，certutil 实跑一致）capstone 只读探针六批＝.local/battle-minimap-w2/probe_r366{,b,c,d,e,f,g}.py（反汇编全文/普查清单/表 dump 同目录留盘不入仓）。
- 零 REA job（桥冷＝驱动未运行·队列 3·纪律不单开冷桥；查库先行＋零桥通道）。

## 实现范围（六面定谳＋①对合补强）

1. **①对合补强（R379 EV54 不翻原文）**：弹出真身入口＝FUN_6f1535a0（0x6f1535c0＝体内内点站·E8 census 零命中佐证）；勘正候选＝EV54「四 dword」漏计首字段——实读环五 dword 0x6fbdaa38..48（E-0174 push 面五字段对合）；泵 FUN_6f1532b0 三臂体级（WM_SIZE 门臂原始 int 合成/环队臂/空环 PeekMessage 臂·泵内零缩放）。
2. **②祖先链翻转位（+0xc bit3）＝链上全零**：CMinimap ctor +0xc 0→0x40／容器 +0xc=0x12／CGameUI +0xc=0x1（出生面）；imm 形 bit3 全 .text 唯一站 0x6f0a3c90＝CScrollFrame 专用 ctor 0x6f0a3c20（vt 0x6f95a9d4→COL 0x6fa6ebcc→TD .?AVCScrollFrame@@·装载体 248[06]）；寄存器形 CGameUI ctor 带内恰 2 站＝双容器 [+0x424]/[+0x41c]；裁定＝走查翻转支对链不触发→M(+0x72c) 直收屏幕 UI 域（R365 A4「无翻译时」支坐实）。
3. **③CGameUI 自身矩形写站＝ctor 链全负**：四体＋layout init FUN_6f0bc420 零矩形区写站；rect 初值 (0,0,0,0)·scale=1.0f·锚槽恰 9·布局 vt 基 0x6f95d3cc→覆写 0x6f98c4d4；承载＝通用求解缓存写回（E-0143 在库）；根帧供给方沿留收窄 E-0143 未决①③域。
4. **④FUN_6f0bd750 双锚默认逐句**＝E-0140:36 体级转写零新取证（双锚 (0,0)／FRAMENODE 0xf／param_2=1 立即失效·容器 fill 站语境）。
5. **⑤0.577 门＝归 wf 世界拾取域窗**（裁定面）：三档在库对合（e0333:722/e0313:967/e0335:106）＋R365 勘正①同源；操作数单位域窄沿留。
6. **⑥容器 [+0x41c] 业务名＝引擎侧不存在**：工厂三参全零无名（FUN_6f0a1760(ecx=CGameUI,edx=0,栈=0)→FUN_6f120628(0,0x168,0x6f95a878,0xe2)→FUN_6f0a0b80）＝匿名泛 FRAME[1]；兄弟容器 [+0x424] 同配方。
7. **⑦R353/R364 沿留照录**（原文转抄进移交）。

## 未决项（沿留移交 R382 起）

①248 表 06 条目 FDF 型名（e0333:739「身份逐型」沿留域）②0.577 门操作数 param_2 精确单位域③CGameUI 根帧矩形供给方（E-0143 未决①③域·全空锚推导行为）④运行期函数指针形 +0xc 写站⑤EV22 余项照录。

## 验证结果

- 纯取证零码刀：零 crates 触及＝cargo 门不适用；全量未跑（多窗口令 2026-12-05）。
- 零桥探针六批实际输出：probe_r366（弹出体 33 条/caller 0/三 ctor 70·697·1461 条/imm 形普查 1 站）→probe_r366b（基 ctor 97 条字段站 2·bit3 宿主假序言甄别·寄存器形普查 102·弹出宿主 0x6f1535a0 47 条 caller 2＝0x6f1532b0 带）→probe_r366c（0x6F0A3C90 验真 20 候选全 HIT·帧带过滤 43 站）→probe_r366d（泵 145 条·FUN_6f78a2d0 census 恰 14·基 ctor FUN_6f0c9bf0 63 条 or bit0）→probe_r366e（0x6f0a3020 非 .text 引用 0·泵 caller 恰 2＝0x6f059b48/77）→probe_r366f（泵 caller 宿主 0x6f059b00 64 条·0x6f0a3c90 最外层线性可达 0x6f0a17f0）→probe_r366g（FUN_6f0bc420 34 条·矩形区四体全零·装载体表 21 条 dump·FUN_6f0a1760 48 条）＋解跳/RTTI 两内联探针（248[06]→0x6f0a3c20→vt 0x6f95a9d4→TD .?AVCScrollFrame@@）。
- 落库方式＝三共享档 BLOBFILE 自落位前一刻 HEAD blob 纯 LF 重造＋显式基（window_stage commit「路径=blob文件」）；落库前重读台账真尾撞号复核。
