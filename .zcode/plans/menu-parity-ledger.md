# 菜单还原对拍台账（menu-parity-ledger）

驱动窗专用：逐轮追加。DoD 判停标尺与领面规则见驱动窗提示词/AGENTS.md；
本档只记实况：每轮刀面、验证输出、未决项、DoD 复核、下一轮建议。

## 剩余面清单（三态：已证可写/待取证/待外部；随轮更新）

- E-0274 消费（render 域）：**已落码**（第 1 轮刀 A；未决①②写方沿留=后续取证面）。
- E-0277 消费（glue 域）：第 1 轮刀 B 进行中（TeamSetup/PlayerSlot/滚动泵/QR 模态/VR·LS 直切/CTitle 绘制序）。
- Options 控件初值（evtrt/prefs 域）：待消费评估（E-0120 e116b raw 在库；E-0272 未决①「偏好→控件初值装载」归偏好应用分发侧——开工先读 raw 定域）。
- E-0274 断点取证（段数组/趟记录写方+filter→blend 写方）：待取证（B 窗接口已留）。
- U-NAV-1/4/5+CLoading 槽3 执行面+LMLoad 槽55 对表：待取证→消费。
- C 类屏纵向（Credits 装载原语/Realm 子面）：待取证→消费。
- 角层/Logo 像素装配：依赖 E-0274 写方闭合（未决①②）。
- E-0272 余未决①③④⑤/E-0273 C 类残项/enabled·hover 残项：待取证或消费评估。
- 24 屏逐状态矩阵验证+menuflow 集成回归+重打包（D4）：待域面收口后统一轮。
- D6 验收材料包：待 D1..D5 收口后编制交用户。

## 第 1 轮（2026-11-18）

- 刀 A（render 域·写码窗）/E-0274/提交：见下「落库」段（本刀=首个落库，哈希填于提交后）。
  - 落码：`crates/war3/src/render/drawpass.rs`（段化提交 G1/G2/趟色算公式/双通道提交/q1·q2 比较器/批可合判/UV 双通道/菜单条目门+scale/菜单 8 模型装载投影）+`crates/war3/tests/drawpass_e0274.rs`（真档锚 5 测）。
  - 验证输出摘要：`war3rs.ps1 test` 261 套件 2634 passed/0 failed；`build` exit 0（5 告警=既有非本刀）。
  - 新登记未决项：无新 E-ID；E-0274 未决①②沿留（段/趟写方、filter→blend——B 窗接口）。
  - 坑实录：mklink 走 `\\` 转义→bash 吞反斜杠→主树造出残缺 junction `codeGameCodewar3rs-w23testdata`（已 rmdir 清除）；正确配方=双引号+单反斜杠（COLLABORATION.md 原文）。bash 内联 python 字符串含反引号→命令替换吞字（TRACKS 插行两处），修复=Write 工具写脚本再跑。
- 刀 B（glue 域·写码窗）/E-0277/提交：见下（哈希填于提交后）。
  - 落码：`glue/teamsetup.rs`+`glue/listscroll.rs`+`glue/qrmodal.rs` 三新模块+evtrt MM case0x08 接线+screens.rs 直切音频序盘点注记 E-0277⑥ 定谳收口+menuflow INTERNAL-SWITCH 注记精化+spritelayers CTitle 绘制序常量；测试 `tests/menu_de_consume_e0277.rs` 5 测+lib 单测 25。
  - 验证输出摘要：`war3rs.ps1 test` 262 套件 2657 passed/0 failed；`build` exit 0（5 告警=既有）。
  - 新登记未决项：无新 E-ID；E-0277 未决①③④⑥沿留（直切屏乐步序口径=写码窗建模归着注记级收口）。
  - 定谳消费：FUN_6f76ecd0=存档/回放 MPQ 槽重挂（E-0126①③「音频停」定性勘误）；VR/LS 直切体屏乐步=FUN_6f3225f0 tag 8/7（播放非停）。
- 刀 C（prefs 域·写码窗）/E-0272①/E-0120/提交：见下（哈希填于提交后）。
  - 落码：`glue/evtrt/opttabs.rs` 体级精化——同 tab 短路门（+0x16c）/核心前置三原语（FUN_6f7c0f10+6f7c0c20(0)+清挂起旗 0x6fb662e8）/首入直达支（+0x1e8==0→FUN_6f28c790(1) 直布防 tag 0x11，跳过淡出链）/淡出仅旧面板在场/case3 卸载支并入 select(3)/OK 差异检测 11 对表（E-0272 刀二 FUN_6f28c880：七对控件域↔偏好 id+四裸 id）；FUN_6f28c790 定性=timer 布防辅助体非初值装载（e114b raw）；接线测试首入语义同步修正。
  - 验证输出摘要：`war3rs.ps1 test` 263 套件 2665 passed/0 failed；`build` exit 0。
  - 新登记未决项：E-0272 未决①定性收窄（tab 核心面已尽；初值装载归偏好应用分发侧 E-0127/E-0184 域沿留）；③④⑤原样。
  - raw 直读零新 job：e116b（FUN_6f29cb60/FUN_6f29bdd0 全尸）+e114b（FUN_6f28c790 体级）——查库先行为负后按在库 raw 消费。

### DoD 复核（第 1 轮收口，三刀全落 main）

- D1 24 屏矩阵：红——TeamSetup/PlayerSlot handler 体已建模（teamsetup 模块+真档表锚）但 evtrt 屏 19/20 dispatch 接线未成面；C 类屏（Credits/Realm 子面）残项在档。
- D2 渲染一致面：**半绿**——几何段化/趟色算/双通道提交/q1·q2 排序/批可合判/菜单入口链=消费落码（drawpass+真档直方图 oracle 5 测）；**角层/Logo 像素装配待 E-0274 未决①②写方取证**（本轮不开取证窗）。
- D3 动态控件面：**半绿**——QR 模态（MM case8 四终态接线）/滚动泵链/TeamSetup·PlayerSlot setter 族/VR·LS 直切屏乐步定谳/CTitle 三层绘制序/Options tab 核心体级（同 tab 门+首入直达+OK 11 对）全落码；余：Options 偏好→控件初值装载域（归 E-0127/E-0184 域消费问题）、E-0272③④⑤。
- D4 menuflow 集成：红——未跑本轮（域面增量三刀均带回归，但 D4 专项=全屏导航 e2e+menu_preview 重打包 REPRO match，下轮专项）。
- D5 证据账目：**绿**——三刀两级制登记齐（e0274/e0277/e0272 消费注记+EVIDENCE 开发列三行联动+TRACKS TR-RENDER/TR-GLUE 挂号+台账）；evidence_index_format 回归绿。
- D6 验收材料包：待外部（不阻塞代码轮；最终宣告必须等回绿）。

### 第 1 轮坑实录（补充）

- CAS 三度竞速（w23 刀 A/w26 刀 B/刀 C 各一起：b865e266/d2906229/5e08e870 抢先）——配方=rebase+祖先先验+重试全部成功零事故；EVIDENCE.md 一处行级冲突（E-0277 行 vs E-0279..0281 三新行）手工并线。
- mklink `\` 转义被 bash 吞→主树残缺 junction（已清）；正确配方=双引号+单反斜杠。
- bash 内联 python 含反引号=命令替换吞字——共享文档编辑一律 Write 工具写脚本。
- rust 格式串坑两复发（{0..5}/{1,2,4,8} 字面量进 assert 消息）——双花括号转义。

### 下一轮建议领面（第 2 轮）

1. **E-0274 断点取证窗（render 域·优先）**：段数组 {mode,count}/趟记录 0x2c 写方（渲染对象属主=E-0265 U-A 同域：+0x104/+0x108 分配方/FUN_6f132ff0 注册带属主链/SIB 形扫描 89 8C/94/9C ?? CC 00 00 00 族）+filter→blend 写方（FUN_6f04f1e0 纹理对象族+槽38 绑定带）——写方闭合后 Q1/Q2/Q3 全自动+角层/Logo 像素装配消费解锁。
2. **D4 专项轮（menuflow 集成）**：24 屏逐状态矩阵验证+全屏导航 e2e 真档 headless+menu_preview 重打包 REPRO match（sha256 记台账）——消费本轮三刀增量。
3. **U-NAV-1/4/5+CLoading 槽3 执行面+LMLoad 槽55 对表取证窗（glue 域）**——D1 收口前置。
4. （并行可写）evtrt 屏 19/20 dispatch 接线成面（teamsetup 模型消费接线——刀 B 模型已备，接线+e2e 归 D4 面）。

## 第 2 轮（2026-11-18）

- 刀 B'（glue 域·写码窗）D1 收口+D4 专项/E-0277②/提交：见下（哈希填于提交后）。
  - 落码：`teamsetup.rs` 增 `TeamSetupRt` 运行时（域+行带+装载序+门读+子日志 `TeamSetupEvent` 14 变体；`fire_teamsetup`/`fire_playerslot` 全序）+evtrt dispatch 19/20 接线（表外 case→Recorded 登记）+`screenmgr/screens.rs` UNSUPPORTED_SCREENS 注记升级（17/18 模态重分类=非待证屏/16 待外部/19/20 已接线/21-23 待取证）。
  - **D4 REPRO**：`war3rs.ps1 package-milestone` 双跑 match——`da43f51d003cee858820d9f8f1fe99609f2d5e8fe8c7d26ecd3b0d662989ce94`（menu_preview.exe release+render,fontraster,win32）。
  - 验证输出摘要：`war3rs.ps1 test` 265 套件 2670 passed/0 failed；`build` exit 0。
  - 新登记未决项：无新 E-ID；PlayerSlot case2 zero_selected(+0x8f) 与 case4/5 观战门值=显式输入缺省承载注记。
- 刀 A（render 域·取证窗）E-0274 断点（段/趟写方+filter→blend）：进行中。
