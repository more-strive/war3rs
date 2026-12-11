# MENU-LOBBY-TEXTX 诊断窗任务记录（2026-12-10）

## 目标

用户报：屏 11（GameChatroom，DotA v6.83d 大厅）「按钮上的文字的 x 坐标不对」，三箭头＝行1 名字、行1 种族（红框）、The Scourge 势力标题。本窗＝机械定位偏差并定性根因；按纪律证据不闭合不改码。

## 用户参照图与本机渲染

- 用户截图 2541×1311（含粉色标注 (250,81,81) 红框三箭头），判定＝**原版游戏**渲染（蓝框边 (0,8,106)、势力标题字色精确 =wts 色码 FF0303/20C000、框几何逐值贴合生效 FDF）。
- 本机对照渲染＝R171 包离屏帧 `.local/pkg-r171-20261210/r171b.s11-empty.bgr`（800×600，Auto-select 首图即 DotA）。
- UI 域换算：FDF 1.0＝0.8 屏宽；用户图 x 尺度 3176.25 px/UI、y 尺度 2185 px/UI；本机帧 1000 px/UI。

## 证据 ID 与查库引用（零新 E-ID、零 REA job；零桥 capstone 直读两条新字节事实）

- E-0321（增补 TEAMSETUP-EV）：分组布局 FUN_6f2998f0、势力标题色 0xfffed312/悬停白/禁用灰、影 (+0.001,−0.001)、文本来=.w3i WEForceData 势力名（wts 展开）、PlayerSlot 行锚容器 TOPLEFT。
- E-0315（事实④⑤＋C4/C5）：CPopupMenu +0x1e4 标题帧 SetAllPoints、+0x1e8 箭头 RIGHT−PopupButtonInset、槽66 语义、标题 JustV=1（ctor 字节门）。
- E-0334（事实①②⑤⑥）：CTextButtonFrame ctor 习语、内建文字帧 SetAllPoints＋JustH0/JustV0 初值、槽66 测宽。
- E-0275（⑥）：**槽66 文字原点公式 `origin = (rt+0x20c, rt+0x208)×帧尺度 + (rt+0xf8, rt+0xfc)`**；FontShadowOffset＝整段文本原点位移对（名效倒挂）、FontJustificationOffset＝阴影拷贝位移对。
- E-0111（增补①③）：渲染链 FUN_6f0a9d70→槽66 FUN_6f0aa2d0→FUN_6f17f6e0（TEXTBLOCK 对齐位）→FUN_6f0d7e30；八名表 0x200=HIGHLIGHTONMOUSEOVER；|c 解析 FUN_6f0d8780。
- E-0130（生效链 War3Patch→War3xLocal→War3x→war3）；`UI\FrameDef\Glue\PlayerSlot.fdf` 生效档＝**War3xLocal.mpq**（explode，仓内 mpq::explode 直读）。

## 新字节事实（本窗零桥 capstone 直读，Game.dll sha256 e04d1716… 核符）

1. **生效 PlayerSlot.fdf（War3xLocal）**：NameMenu 宽 0.178125（SetPoint LEFT←DownloadValue RIGHT +0.0035）、RaceMenu/TeamButton 宽 **0.08**、ColorButton 0.04、**HandicapMenu 0.06**（war3.mpq 版无此帧、Race/Team 为 0.09——两版差异实读）。
2. **CTextFrame ctor `FUN_6f0a9000` 缺省写**（本窗直读）：`+0x208/+0x20c`（FontShadowOffset＝文字原点位移对）＝**(0.0, 0.0)**；`+0x210/+0x214`（JustificationOffset＝阴影拷贝对）＝**(+0.015, −0.015)**；`+0x200`=0xff000000（影色不透明黑）；`+0x220`=0（JustH LEFT）、`+0x21c`=0（JustV TOP）。**E-0275⑥/E-0315「ctor 缺省 ±1/64」猜测作废＝实为 (0,0)**（待登记勘正）。
3. **势力标题创建块（FUN_6f2998f0 内 0x6f299b3e..0x6f299c78 直读）**：CTextFrame 经 0x6f0a9560 创建；高度=INI「ChatroomHeaders」+0.003（0x6f02a2f0×2 站）；0x6f324ad0+SetFont(0x6f09ce60) 字体站；**JustV=1（0x6f0aa2b0）**；三色站（0xfffed312/0xffffffff/0xff666666）；旗标 0x200=HIGHLIGHTONMOUSEOVER＋0x8=FIXEDSIZE（0x6f0a93e0×2）；影色黑＋对 (0.001,−0.001)（0x6f0a9390）；**无 Width 写（自适应＝文宽）、无 JustH 写（保持 LEFT=0）**；SetPoint＝`own LEFT(0) ← [this+0xb4]（TeamSetup 宿主布局基）LEFT(0), (0.0, y)`（0x6f0bd8a0，三站同形）。
4. 推论链：字节面＝**势力标题文字基线原点＝容器左缘＋0**（与现有 emit 契约一致）；弹出标题同（E-0334⑥ SetAllPoints＋LEFT＋E-0275⑥ 原点对 0）。

## 机械实测（像素级，标注色 (250,81,81) 已逐点剥离）

原版（用户图，px/UI=3176.25）：
- 框几何全部贴合生效模板（名字框蓝边左 [127..129]≈130.2、底边至 697≈695.8、RaceMenu [696..950]、Team [950..1204]、色块 [1226..1266]、Handicap [1331..1521]）——**框无偏差**。
- 文字墨迹：名字「打开」首墨 ≈x115（框左缘 130.2 **−15px**）；种族「暗夜精灵」首墨 ≈686（框左缘 695.8 **−10px**）；队伍「队伍 1」首墨 ≈975（TeamButtonTitle FDF +0.01 预测 981.7 **−6..−8px**）；势力标题「The Sentinel/The Scourge」墨区 [35..182]（框锚预测 47.6 **−12.6px**；墨区中心 108.5≈框心 107.6，居中假说亦合）。
本机（r171 帧，px/UI=1000）：种族/队伍墨迹 ≈框左缘 +0..13px（与边框列合并读数，精度不足以分辨 +0 与居中）。

**矛盾定谳**：字节面（ctor(0,0)＋SetPoint x=0＋JustH LEFT）预测墨迹=框左缘+0；原版像素墨迹系统性 −10..−15px（≈−0.003~−0.005 UI）。缺口＝绘制执行器原点处理（FUN_6f17f6e0 对齐位解码/FUN_6f0d7e30 逐行执行器是否在 origin 上另有位移），在库无体级事实。

## 未决项（登记不领；下窗＝取证窗）

1. **文字绘制执行器原点规则**：FUN_6f17f6e0（TEXTBLOCK 装配）与 FUN_6f0d7e30/FUN_6f0da870 的首字形 x 相对 origin 的完整公式（含 JustH 位、阴影拷贝消费序、(int) 截断面）；对照 `crates/war3/src/font/textblock.rs`（E-0217 转录）逐值对拍，定位 −0.003~−0.005 UI 差的承载点。
2. 势力标题墨区「居中假说 vs LEFT−δ」二择一裁（需 1 的公式落地后回代）。
3. 行1 名字框：原版为禁用背板暗框（fill (55,55,55) vs 面板 (43,43,50)）、无亮边——本机 r171 同为暗框 ✓ 结构一致，仅文字 x 随 1。
4. 库内勘正候选：E-0275⑥/E-0315「ctor 缺省 ±1/64」→ 实为 **(0,0)＋(+0.015,−0.015)**（本窗字节直读）。

## 本窗产物

- `.local/menu_ev13_textdiag/`：extract_wts_forces.py（w3i 势力名 TRIGSTR 展开＝|c00ff0303The Sentinel|r / |c0020c000The Scourge|r）、sample_shot*.py、measure_boxes.py、read_s11*.py、dump_fdf_all.py、dump_gamechatroom.py、dumplocal/（Rust 一次性 War3xLocal FDF 抽取器）、probe_ctor_offset.py（ctor 字节直读）。
- 诊断中间件不入仓；探针晋升正式证据（含摘要）归取证窗按「查库→投 job→登记」循环办理。

## 验证结果

- 零 `crates/` 触碰、零 REA job、零 War3.exe 启动/attach、零运行期探针、全量未跑（多窗口令）。像素测量全部机械（PNG zlib 解码＋逐列分类），标注色 (250,81,81) 独立剥离，无视觉判读入证。

## 下一步（建议窗口切分）

取证窗：未决 1（执行器原点公式，capstone 零桥＋必要时 uc_emu32 对拍）→ 登记新事实 → 写码窗：按公式修 emit/textblock 承载点 → 定向套件（menu_text_emission_e0315 预期重基线＋新对拍锁）。


---

## 追加（同日续窗：宽屏复现＋根因改判）

用户追令「继续跑，很多文本和按钮感觉都差」→ 宽屏（非 4:3）系统偏差确认。新机械事实：

1. **原版用户截图坐标重判**：PNG 含 ~12.6px 窗框裁偏（窗口边条入图）。裁偏不变量（文字墨迹−自家控件模板位）复核：势力标题 +0±3、弹出标题 +0±3、队伍 +0.01（FDF 显式）✓——**原版文字＝帧左缘+0，与字节面（ctor (0,0)＋SetPoint x=0＋JustH LEFT）完全调和，先前 −10~−15px 系裁偏伪影**。原版 2541×1311＝真分轴布局（x=W/0.8=3176.25、y=H/0.6=2185；框宽 254px=0.08✓、行距 54.6✓、色块 [1226..1266]✓）。
2. **本机 R171 包 800×600 对照**：与原版内部关系逐项一致（无 4:3 下偏差）。
3. **本机宽屏复现（game_client，2541×1311，drive_ws.py）**：LAN 点击经会话链落入屏 19（引擎内 TeamSetup，产品 `UNSUPPORTED-SCREEN screen=19 name=TeamSetup`）＝半破损态；蓝色背板块实测 9 块、每行多出 ~38px 标题带（行距 108-110 vs 应 54.6）、行高 72px（=0.0225×x 尺度，轴混用）、行框越出容器底界。menu_preview 为固定 800×600 客户区（resize 后捕获=拉伸伪影，ws2541 一批作废）。
4. 鼠标 DPI 混标实证：SendMessage 物理客户坐标 (2171,569) → 产品日志 at=(4343,1138)＝×2（系统 200% DPI），命中仍正确（LAN 按钮）→ 输入链 DPI 感知✓但与渲染尺度不一致族并存。

## 根因改判

**非文字绘制规则差**（原版=帧左缘+0=现契约）；真根因＝**非 4:3 窗口下我们产品的宽屏适配缺失**：
- game_client LAN 流走会话链屏 19（UNSUPPORTED）而非菜单流屏 11 的真 PlayerSlot 布局；
- menu_preview 固定 800×600，无宽屏；
- 布局/文字管线在 (x≠y) 尺度下的轴混用（行高吃 x 尺度、每行标题带、框宽 ~×2）未逐点审计。

## 修复范围（写码窗）

1. 屏 19（会话链 TeamSetup）支持域裁定：产品 LAN 会话流的大厅应落菜单流屏 11 真布局或补屏 19 支持域（先取证会话链屏号映射）。
2. 分轴审计：composite_teamsetup/compute_teamsetup_layout_xy/emit 管线在 (3176,2185) 下的逐值对拍（预期矩形=模板×分轴，用 drive_ws.py+本记录测量法回归锁）。
3. menu_preview 尺寸策略沿用户实际窗口（或至少文档化 800×600 限制）。
4. 回归锚：drive_ws.py 2541×1311 捕获＋蓝色块簇测量（本记录数字为红基线）。
